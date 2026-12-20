# Записи 516001–517000

[По модулям](README.md) · [Предыдущий том](symbols-0516.md) · [Следующий том](symbols-0518.md)

<a id="sym-516001"></a>

## USequencerScriptingRangeExtensions::RemoveEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/SequencerScriptingRangeExtensions.cpp, строка 24 · function

```
void USequencerScriptingRangeExtensions::RemoveEnd(FSequencerScriptingRange & Range)
```

AST · строки 24–28

```
26 Записывает в Range.bHasEnd значение false
27 Записывает в Range.ExclusiveEnd значение TNumericLimits<int32>::Max()
```

<a id="sym-516002"></a>

## USequencerScriptingRangeExtensions::GetStartSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/SequencerScriptingRangeExtensions.cpp, строка 30 · function

```
float USequencerScriptingRangeExtensions::GetStartSeconds(const FSequencerScriptingRange & Range)
```

AST · строки 30–33

```
32 Возвращает FFrameTime(Range.InclusiveStart) / Range.InternalRate
```

<a id="sym-516003"></a>

## USequencerScriptingRangeExtensions::GetEndSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/SequencerScriptingRangeExtensions.cpp, строка 35 · function

```
float USequencerScriptingRangeExtensions::GetEndSeconds(const FSequencerScriptingRange & Range)
```

AST · строки 35–38

```
37 Возвращает FFrameTime(Range.ExclusiveEnd) / Range.InternalRate
```

<a id="sym-516004"></a>

## USequencerScriptingRangeExtensions::SetStartSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/SequencerScriptingRangeExtensions.cpp, строка 40 · function

```
void USequencerScriptingRangeExtensions::SetStartSeconds(FSequencerScriptingRange & InRange,float Start)
```

AST · строки 40–44

```
42 Записывает в InRange.bHasStart значение true
43 Записывает в InRange.InclusiveStart значение (Start * InRange.InternalRate).FloorToFrame().Value
```

<a id="sym-516005"></a>

## USequencerScriptingRangeExtensions::SetEndSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/SequencerScriptingRangeExtensions.cpp, строка 46 · function

```
void USequencerScriptingRangeExtensions::SetEndSeconds(FSequencerScriptingRange & InRange,float End)
```

AST · строки 46–50

```
48 Записывает в InRange.bHasEnd значение true
49 Записывает в InRange.ExclusiveEnd значение (End * InRange.InternalRate).CeilToFrame().Value
```

<a id="sym-516006"></a>

## USequencerScriptingRangeExtensions::GetStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/SequencerScriptingRangeExtensions.cpp, строка 52 · function

```
int32 USequencerScriptingRangeExtensions::GetStartFrame(const FSequencerScriptingRange & Range)
```

AST · строки 52–55

```
54 Возвращает Range.InclusiveStart
```

<a id="sym-516007"></a>

## USequencerScriptingRangeExtensions::GetEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/SequencerScriptingRangeExtensions.cpp, строка 57 · function

```
int32 USequencerScriptingRangeExtensions::GetEndFrame(const FSequencerScriptingRange & Range)
```

AST · строки 57–60

```
59 Возвращает Range.ExclusiveEnd
```

<a id="sym-516008"></a>

## USequencerScriptingRangeExtensions::SetStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/SequencerScriptingRangeExtensions.cpp, строка 62 · function

```
void USequencerScriptingRangeExtensions::SetStartFrame(FSequencerScriptingRange & Range,int32 Start)
```

AST · строки 62–66

```
64 Записывает в Range.bHasStart значение true
65 Записывает в Range.InclusiveStart значение Start
```

<a id="sym-516009"></a>

## USequencerScriptingRangeExtensions::SetEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/ExtensionLibraries/SequencerScriptingRangeExtensions.cpp, строка 68 · function

```
void USequencerScriptingRangeExtensions::SetEndFrame(FSequencerScriptingRange & Range,int32 End)
```

AST · строки 68–72

```
70 Записывает в Range.bHasEnd значение true
71 Записывает в Range.ExclusiveEnd значение End
```

<a id="sym-516010"></a>

## UMovieSceneScriptingActorReferenceKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingActorReference.h, строка 31 · function

```
FFrameTime UMovieSceneScriptingActorReferenceKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-516011"></a>

## UMovieSceneScriptingActorReferenceKey::SetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingActorReference.h, строка 40 · function

```
void UMovieSceneScriptingActorReferenceKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-516012"></a>

## UMovieSceneScriptingActorReferenceKey::GetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingActorReference.h, строка 47 · function

```
FMovieSceneObjectBindingID UMovieSceneScriptingActorReferenceKey::GetValue() const
```

AST · строки 47–51

```
49 Объявляет — FMovieSceneActorReferenceKey Value = GetValueFromChannel(KeyHandle);
50 Возвращает Value.Object
```

<a id="sym-516013"></a>

## UMovieSceneScriptingActorReferenceKey::SetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingActorReference.h, строка 58 · function

```
void UMovieSceneScriptingActorReferenceKey::SetValue(const FMovieSceneObjectBindingID & InNewValue)
```

AST · строки 58–62

```
60 Объявляет — FMovieSceneActorReferenceKey ReferenceKey = FMovieSceneActorReferenceKey(InNewValue);
61 Вызывает SetValueInChannel(KeyHandle, OwningSection, ReferenceKey)
```

<a id="sym-516014"></a>

## UMovieSceneScriptingActorReferenceChannel::AddKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingActorReference.h, строка 82 · function

```
UMovieSceneScriptingActorReferenceKey * UMovieSceneScriptingActorReferenceChannel::AddKey(const FFrameNumber InTime,FMovieSceneObjectBindingID NewValue,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

AST · строки 82–86

```
84 Объявляет — FMovieSceneActorReferenceKey ReferenceKey = FMovieSceneActorReferenceKey(NewValue);
85 Возвращает Impl::AddKeyInChannel(ChannelHandle, OwningSequence, OwningSection, InTime, ReferenceKey, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto)
```

<a id="sym-516015"></a>

## UMovieSceneScriptingActorReferenceChannel::RemoveKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingActorReference.h, строка 92 · function

```
void UMovieSceneScriptingActorReferenceChannel::RemoveKey(UMovieSceneScriptingKey * Key)
```

Передаёт управление Impl::RemoveKeyFromChannel с аргументами ChannelHandle, Key. Сам вызов записан как отдельная инструкция.

AST · строки 92–95

```
94 Вызывает Impl::RemoveKeyFromChannel(ChannelHandle, Key)
```

<a id="sym-516016"></a>

## UMovieSceneScriptingActorReferenceChannel::GetKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingActorReference.h, строка 103 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingActorReferenceChannel::GetKeys() const
```

Возвращает результат Impl::GetKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–106

```
105 Возвращает Impl::GetKeysInChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516017"></a>

## UMovieSceneScriptingActorReferenceChannel::GetKeysByIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingActorReference.h, строка 115 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingActorReferenceChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

Возвращает результат Impl::GetKeysInChannelByIndex с аргументами ChannelHandle, OwningSequence, OwningSection, Indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–118

```
117 Возвращает Impl::GetKeysInChannelByIndex(ChannelHandle, OwningSequence, OwningSection, Indices)
```

<a id="sym-516018"></a>

## UMovieSceneScriptingActorReferenceChannel::SetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingActorReference.h, строка 125 · function

```
void UMovieSceneScriptingActorReferenceChannel::SetDefault(FMovieSceneObjectBindingID InDefaultValue)
```

AST · строки 125–129

```
127 Объявляет — FMovieSceneActorReferenceKey ReferenceKey = FMovieSceneActorReferenceKey(InDefaultValue);
128 Вызывает Impl::SetDefaultInChannel(ChannelHandle, OwningSequence, OwningSection, ReferenceKey)
```

<a id="sym-516019"></a>

## UMovieSceneScriptingActorReferenceChannel::GetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingActorReference.h, строка 136 · function

```
FMovieSceneObjectBindingID UMovieSceneScriptingActorReferenceChannel::GetDefault() const
```

AST · строки 136–148

```
139 Объявляет — FMovieSceneActorReferenceChannel* Channel = ChannelHandle.Get();
140 Если (Channel)
142   Объявляет — FMovieSceneActorReferenceKey ReferenceKey = Channel->GetDefault();
143   Возвращает ReferenceKey.Object
146 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to get default value."), ELogVerbosity::Error)
147 Возвращает FMovieSceneObjectBindingID()
```

<a id="sym-516020"></a>

## UMovieSceneScriptingActorReferenceChannel::RemoveDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingActorReference.h, строка 154 · function

```
void UMovieSceneScriptingActorReferenceChannel::RemoveDefault()
```

AST · строки 154–179

```
156 Если (OwningSection.IsValid())
158   Вызывает OwningSection->Modify()
163 Объявляет — FMovieSceneActorReferenceChannel* Channel = ChannelHandle.Get();
164 Если (Channel)
166   Вызывает Channel->ClearDefault()
168   Ветка препроцессора — #if WITH_EDITOR
169     Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
170     Если (MetaData && OwningSection.IsValid() && OwningSequence.IsValid() && OwningSequence->GetMovieScene())
172       Объявляет — TArray<FFrameNumber> Frames;
173       Вызывает OwningSequence->GetMovieScene()->OnChannelChangedWithTime().Broadcast(Frames, MetaData, OwningSection.Get())
176   Завершает вызов без значения
178 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to remove default value."), ELogVerbosity::Error)
```

<a id="sym-516021"></a>

## UMovieSceneScriptingActorReferenceChannel::HasDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingActorReference.h, строка 185 · function

```
bool UMovieSceneScriptingActorReferenceChannel::HasDefault() const
```

AST · строки 185–188

```
187 Возвращает GetDefault() == FMovieSceneObjectBindingID()
```

<a id="sym-516022"></a>

## UMovieSceneScriptingActorReferenceChannel::Transform

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingActorReference.h, строка 200 · function

```
void UMovieSceneScriptingActorReferenceChannel::Transform(FFrameNumber OffsetFrame,double Scale,FFrameNumber PivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление Impl::TransformKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit. Сам вызов записан как отдельная инструкция.

AST · строки 200–203

```
202 Вызывает Impl::TransformKeysInChannel(ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
```

<a id="sym-516023"></a>

## UMovieSceneScriptingBoolKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 30 · function

```
FFrameTime UMovieSceneScriptingBoolKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-516024"></a>

## UMovieSceneScriptingBoolKey::SetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 39 · function

```
void UMovieSceneScriptingBoolKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-516025"></a>

## UMovieSceneScriptingBoolKey::GetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 46 · function

```
bool UMovieSceneScriptingBoolKey::GetValue() const
```

Возвращает результат GetValueFromChannel с аргументами KeyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–49

```
48 Возвращает GetValueFromChannel(KeyHandle)
```

<a id="sym-516026"></a>

## UMovieSceneScriptingBoolKey::SetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 56 · function

```
void UMovieSceneScriptingBoolKey::SetValue(bool InNewValue)
```

Передаёт управление SetValueInChannel с аргументами KeyHandle, OwningSection, InNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 56–59

```
58 Вызывает SetValueInChannel(KeyHandle, OwningSection, InNewValue)
```

<a id="sym-516027"></a>

## UMovieSceneScriptingBoolChannel::AddKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 79 · function

```
UMovieSceneScriptingBoolKey * UMovieSceneScriptingBoolChannel::AddKey(const FFrameNumber & InTime,bool NewValue,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Возвращает результат Impl::AddKeyInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Impl::AddKeyInChannel(ChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto)
```

<a id="sym-516028"></a>

## UMovieSceneScriptingBoolChannel::RemoveKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 88 · function

```
void UMovieSceneScriptingBoolChannel::RemoveKey(UMovieSceneScriptingKey * Key)
```

Передаёт управление Impl::RemoveKeyFromChannel с аргументами ChannelHandle, Key. Сам вызов записан как отдельная инструкция.

AST · строки 88–91

```
90 Вызывает Impl::RemoveKeyFromChannel(ChannelHandle, Key)
```

<a id="sym-516029"></a>

## UMovieSceneScriptingBoolChannel::GetKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 99 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingBoolChannel::GetKeys() const
```

Возвращает результат Impl::GetKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает Impl::GetKeysInChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516030"></a>

## UMovieSceneScriptingBoolChannel::GetKeysByIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 111 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingBoolChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

Возвращает результат Impl::GetKeysInChannelByIndex с аргументами ChannelHandle, OwningSequence, OwningSection, Indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает Impl::GetKeysInChannelByIndex(ChannelHandle, OwningSequence, OwningSection, Indices)
```

<a id="sym-516031"></a>

## UMovieSceneScriptingBoolChannel::GetNumKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 120 · function

```
int32 UMovieSceneScriptingBoolChannel::GetNumKeys() const
```

AST · строки 120–123

```
122 Возвращает ChannelHandle.Get() ? ChannelHandle.Get()->GetNumKeys() : 0
```

<a id="sym-516032"></a>

## UMovieSceneScriptingBoolChannel::EvaluateKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 131 · function

```
TArray<bool> UMovieSceneScriptingBoolChannel::EvaluateKeys(FSequencerScriptingRange Range,FFrameRate FrameRate) const
```

Возвращает результат Impl::EvaluateKeysInChannel с аргументами ChannelHandle, OwningSequence, Range, FrameRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает Impl::EvaluateKeysInChannel(ChannelHandle, OwningSequence, Range, FrameRate)
```

<a id="sym-516033"></a>

## UMovieSceneScriptingBoolChannel::ComputeEffectiveRange

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 142 · function

```
FSequencerScriptingRange UMovieSceneScriptingBoolChannel::ComputeEffectiveRange() const
```

Возвращает результат Impl::ComputeEffectiveRangeInChannel с аргументами ChannelHandle, OwningSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–145

```
144 Возвращает Impl::ComputeEffectiveRangeInChannel(ChannelHandle, OwningSequence)
```

<a id="sym-516034"></a>

## UMovieSceneScriptingBoolChannel::SetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 152 · function

```
void UMovieSceneScriptingBoolChannel::SetDefault(bool InDefaultValue)
```

Передаёт управление Impl::SetDefaultInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, InDefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает Impl::SetDefaultInChannel(ChannelHandle, OwningSequence, OwningSection, InDefaultValue)
```

<a id="sym-516035"></a>

## UMovieSceneScriptingBoolChannel::GetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 162 · function

```
bool UMovieSceneScriptingBoolChannel::GetDefault() const
```

AST · строки 162–166

```
164 Объявляет — TOptional<bool> DefaultValue = Impl::GetDefaultFromChannel(ChannelHandle);
165 Возвращает DefaultValue.IsSet() ? DefaultValue.GetValue() : false
```

<a id="sym-516036"></a>

## UMovieSceneScriptingBoolChannel::RemoveDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 172 · function

```
void UMovieSceneScriptingBoolChannel::RemoveDefault()
```

Передаёт управление Impl::RemoveDefaultFromChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает Impl::RemoveDefaultFromChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516037"></a>

## UMovieSceneScriptingBoolChannel::HasDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 181 · function

```
bool UMovieSceneScriptingBoolChannel::HasDefault() const
```

AST · строки 181–184

```
183 Возвращает Impl::GetDefaultFromChannel(ChannelHandle).IsSet()
```

<a id="sym-516038"></a>

## UMovieSceneScriptingBoolChannel::Transform

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingBool.h, строка 196 · function

```
void UMovieSceneScriptingBoolChannel::Transform(FFrameNumber OffsetFrame,double Scale,FFrameNumber PivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление Impl::TransformKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает Impl::TransformKeysInChannel(ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
```

<a id="sym-516039"></a>

## UMovieSceneScriptingByteKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingByte.h, строка 32 · function

```
FFrameTime UMovieSceneScriptingByteKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-516040"></a>

## UMovieSceneScriptingByteKey::SetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingByte.h, строка 41 · function

```
void UMovieSceneScriptingByteKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-516041"></a>

## UMovieSceneScriptingByteKey::GetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingByte.h, строка 48 · function

```
uint8 UMovieSceneScriptingByteKey::GetValue() const
```

Возвращает результат GetValueFromChannel с аргументами KeyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает GetValueFromChannel(KeyHandle)
```

<a id="sym-516042"></a>

## UMovieSceneScriptingByteKey::SetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingByte.h, строка 58 · function

```
void UMovieSceneScriptingByteKey::SetValue(uint8 InNewValue)
```

Передаёт управление SetValueInChannel с аргументами KeyHandle, OwningSection, InNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает SetValueInChannel(KeyHandle, OwningSection, InNewValue)
```

<a id="sym-516043"></a>

## UMovieSceneScriptingByteChannel::AddKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingByte.h, строка 82 · function

```
UMovieSceneScriptingByteKey * UMovieSceneScriptingByteChannel::AddKey(const FFrameNumber & InTime,uint8 NewValue,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,EMovieSceneKeyInterpolation InInterpolation=EMovieSceneKeyInterpolation::Auto)
```

Возвращает результат Impl::AddKeyInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, InInterpolation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает Impl::AddKeyInChannel(ChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, InInterpolation)
```

<a id="sym-516044"></a>

## UMovieSceneScriptingByteChannel::RemoveKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingByte.h, строка 91 · function

```
void UMovieSceneScriptingByteChannel::RemoveKey(UMovieSceneScriptingKey * Key)
```

Передаёт управление Impl::RemoveKeyFromChannel с аргументами ChannelHandle, Key. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает Impl::RemoveKeyFromChannel(ChannelHandle, Key)
```

<a id="sym-516045"></a>

## UMovieSceneScriptingByteChannel::GetKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingByte.h, строка 102 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingByteChannel::GetKeys() const
```

Возвращает результат Impl::GetKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает Impl::GetKeysInChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516046"></a>

## UMovieSceneScriptingByteChannel::GetKeysByIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingByte.h, строка 114 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingByteChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

Возвращает результат Impl::GetKeysInChannelByIndex с аргументами ChannelHandle, OwningSequence, OwningSection, Indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает Impl::GetKeysInChannelByIndex(ChannelHandle, OwningSequence, OwningSection, Indices)
```

<a id="sym-516047"></a>

## UMovieSceneScriptingByteChannel::SetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingByte.h, строка 124 · function

```
void UMovieSceneScriptingByteChannel::SetDefault(uint8 InDefaultValue)
```

Передаёт управление Impl::SetDefaultInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, InDefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 124–127

```
126 Вызывает Impl::SetDefaultInChannel(ChannelHandle, OwningSequence, OwningSection, InDefaultValue)
```

<a id="sym-516048"></a>

## UMovieSceneScriptingByteChannel::GetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingByte.h, строка 134 · function

```
uint8 UMovieSceneScriptingByteChannel::GetDefault() const
```

AST · строки 134–138

```
136 Объявляет — TOptional<uint8> DefaultValue = Impl::GetDefaultFromChannel(ChannelHandle);
137 Возвращает DefaultValue.IsSet() ? DefaultValue.GetValue() : 0
```

<a id="sym-516049"></a>

## UMovieSceneScriptingByteChannel::RemoveDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingByte.h, строка 144 · function

```
void UMovieSceneScriptingByteChannel::RemoveDefault()
```

Передаёт управление Impl::RemoveDefaultFromChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Сам вызов записан как отдельная инструкция.

AST · строки 144–147

```
146 Вызывает Impl::RemoveDefaultFromChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516050"></a>

## UMovieSceneScriptingByteChannel::HasDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingByte.h, строка 153 · function

```
bool UMovieSceneScriptingByteChannel::HasDefault() const
```

AST · строки 153–156

```
155 Возвращает Impl::GetDefaultFromChannel(ChannelHandle).IsSet()
```

<a id="sym-516051"></a>

## UMovieSceneScriptingByteChannel::Transform

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingByte.h, строка 168 · function

```
void UMovieSceneScriptingByteChannel::Transform(FFrameNumber OffsetFrame,double Scale,FFrameNumber PivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление Impl::TransformKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает Impl::TransformKeysInChannel(ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
```

<a id="sym-516052"></a>

## UMovieSceneScriptingDoubleKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 34 · function

```
FFrameTime UMovieSceneScriptingDoubleKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-516053"></a>

## UMovieSceneScriptingDoubleKey::SetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 43 · function

```
void UMovieSceneScriptingDoubleKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-516054"></a>

## UMovieSceneScriptingDoubleKey::GetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 50 · function

```
double UMovieSceneScriptingDoubleKey::GetValue() const
```

AST · строки 50–53

```
52 Возвращает GetValueFromChannel(KeyHandle).Value
```

<a id="sym-516055"></a>

## UMovieSceneScriptingDoubleKey::SetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 60 · function

```
void UMovieSceneScriptingDoubleKey::SetValue(double InNewValue)
```

AST · строки 60–65

```
62 Объявляет — FMovieSceneDoubleValue ExistValue = GetValueFromChannel(KeyHandle);
63 Записывает в ExistValue.Value значение InNewValue
64 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistValue)
```

<a id="sym-516056"></a>

## UMovieSceneScriptingDoubleKey::GetInterpolationMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 72 · function

```
ERichCurveInterpMode UMovieSceneScriptingDoubleKey::GetInterpolationMode() const
```

AST · строки 72–75

```
74 Возвращает GetValueFromChannel(KeyHandle).InterpMode
```

<a id="sym-516057"></a>

## UMovieSceneScriptingDoubleKey::SetInterpolationMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 82 · function

```
void UMovieSceneScriptingDoubleKey::SetInterpolationMode(ERichCurveInterpMode InNewValue)
```

AST · строки 82–87

```
84 Объявляет — FMovieSceneDoubleValue ExistValue = GetValueFromChannel(KeyHandle);
85 Записывает в ExistValue.InterpMode значение InNewValue
86 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistValue)
```

<a id="sym-516058"></a>

## UMovieSceneScriptingDoubleKey::GetTangentMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 94 · function

```
ERichCurveTangentMode UMovieSceneScriptingDoubleKey::GetTangentMode() const
```

AST · строки 94–97

```
96 Возвращает GetValueFromChannel(KeyHandle).TangentMode
```

<a id="sym-516059"></a>

## UMovieSceneScriptingDoubleKey::SetTangentMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 104 · function

```
void UMovieSceneScriptingDoubleKey::SetTangentMode(ERichCurveTangentMode InNewValue)
```

AST · строки 104–109

```
106 Объявляет — FMovieSceneDoubleValue ExistValue = GetValueFromChannel(KeyHandle);
107 Записывает в ExistValue.TangentMode значение InNewValue
108 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistValue)
```

<a id="sym-516060"></a>

## UMovieSceneScriptingDoubleKey::GetArriveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 116 · function

```
float UMovieSceneScriptingDoubleKey::GetArriveTangent() const
```

AST · строки 116–119

```
118 Возвращает GetValueFromChannel(KeyHandle).Tangent.ArriveTangent
```

<a id="sym-516061"></a>

## UMovieSceneScriptingDoubleKey::SetArriveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 126 · function

```
void UMovieSceneScriptingDoubleKey::SetArriveTangent(float InNewValue)
```

AST · строки 126–132

```
128 Объявляет — FMovieSceneDoubleValue ExistKeyValue = GetValueFromChannel(KeyHandle);
129 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
130 Записывает в ExistTangentData.ArriveTangent значение InNewValue
131 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516062"></a>

## UMovieSceneScriptingDoubleKey::GetLeaveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 139 · function

```
float UMovieSceneScriptingDoubleKey::GetLeaveTangent() const
```

AST · строки 139–142

```
141 Возвращает GetValueFromChannel(KeyHandle).Tangent.LeaveTangent
```

<a id="sym-516063"></a>

## UMovieSceneScriptingDoubleKey::SetLeaveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 149 · function

```
void UMovieSceneScriptingDoubleKey::SetLeaveTangent(float InNewValue)
```

AST · строки 149–155

```
151 Объявляет — FMovieSceneDoubleValue ExistKeyValue = GetValueFromChannel(KeyHandle);
152 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
153 Записывает в ExistTangentData.LeaveTangent значение InNewValue
154 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516064"></a>

## UMovieSceneScriptingDoubleKey::GetTangentWeightMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 162 · function

```
ERichCurveTangentWeightMode UMovieSceneScriptingDoubleKey::GetTangentWeightMode() const
```

AST · строки 162–165

```
164 Возвращает GetValueFromChannel(KeyHandle).Tangent.TangentWeightMode
```

<a id="sym-516065"></a>

## UMovieSceneScriptingDoubleKey::SetTangentWeightMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 172 · function

```
void UMovieSceneScriptingDoubleKey::SetTangentWeightMode(ERichCurveTangentWeightMode InNewValue)
```

AST · строки 172–178

```
174 Объявляет — FMovieSceneDoubleValue ExistKeyValue = GetValueFromChannel(KeyHandle);
175 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
176 Записывает в ExistTangentData.TangentWeightMode значение InNewValue
177 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516066"></a>

## UMovieSceneScriptingDoubleKey::GetArriveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 185 · function

```
float UMovieSceneScriptingDoubleKey::GetArriveTangentWeight() const
```

AST · строки 185–188

```
187 Возвращает GetValueFromChannel(KeyHandle).Tangent.ArriveTangentWeight
```

<a id="sym-516067"></a>

## UMovieSceneScriptingDoubleKey::SetArriveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 195 · function

```
void UMovieSceneScriptingDoubleKey::SetArriveTangentWeight(float InNewValue)
```

AST · строки 195–201

```
197 Объявляет — FMovieSceneDoubleValue ExistKeyValue = GetValueFromChannel(KeyHandle);
198 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
199 Записывает в ExistTangentData.ArriveTangentWeight значение InNewValue
200 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516068"></a>

## UMovieSceneScriptingDoubleKey::GetLeaveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 208 · function

```
float UMovieSceneScriptingDoubleKey::GetLeaveTangentWeight() const
```

AST · строки 208–211

```
210 Возвращает GetValueFromChannel(KeyHandle).Tangent.LeaveTangentWeight
```

<a id="sym-516069"></a>

## UMovieSceneScriptingDoubleKey::SetLeaveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 218 · function

```
void UMovieSceneScriptingDoubleKey::SetLeaveTangentWeight(float InNewValue)
```

AST · строки 218–224

```
220 Объявляет — FMovieSceneDoubleValue ExistKeyValue = GetValueFromChannel(KeyHandle);
221 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
222 Записывает в ExistTangentData.LeaveTangentWeight значение InNewValue
223 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516070"></a>

## UMovieSceneScriptingDoubleChannel::AddKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 245 · function

```
UMovieSceneScriptingDoubleKey * UMovieSceneScriptingDoubleChannel::AddKey(const FFrameNumber & InTime,double NewValue,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,EMovieSceneKeyInterpolation InInterpolation=EMovieSceneKeyInterpolation::Auto)
```

Возвращает результат Impl::AddKeyInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, InInterpolation. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает Impl::AddKeyInChannel(ChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, InInterpolation)
```

<a id="sym-516071"></a>

## UMovieSceneScriptingDoubleChannel::RemoveKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 254 · function

```
void UMovieSceneScriptingDoubleChannel::RemoveKey(UMovieSceneScriptingKey * Key)
```

Передаёт управление Impl::RemoveKeyFromChannel с аргументами ChannelHandle, Key. Сам вызов записан как отдельная инструкция.

AST · строки 254–257

```
256 Вызывает Impl::RemoveKeyFromChannel(ChannelHandle, Key)
```

<a id="sym-516072"></a>

## UMovieSceneScriptingDoubleChannel::GetKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 265 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingDoubleChannel::GetKeys() const
```

Возвращает результат Impl::GetKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 265–268

```
267 Возвращает Impl::GetKeysInChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516073"></a>

## UMovieSceneScriptingDoubleChannel::GetKeysByIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 277 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingDoubleChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

Возвращает результат Impl::GetKeysInChannelByIndex с аргументами ChannelHandle, OwningSequence, OwningSection, Indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 277–280

```
279 Возвращает Impl::GetKeysInChannelByIndex(ChannelHandle, OwningSequence, OwningSection, Indices)
```

<a id="sym-516074"></a>

## UMovieSceneScriptingDoubleChannel::GetNumKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 285 · function

```
int32 UMovieSceneScriptingDoubleChannel::GetNumKeys() const
```

AST · строки 285–288

```
287 Возвращает ChannelHandle.Get() ? ChannelHandle.Get()->GetNumKeys() : 0
```

<a id="sym-516075"></a>

## UMovieSceneScriptingDoubleChannel::EvaluateKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 296 · function

```
TArray<double> UMovieSceneScriptingDoubleChannel::EvaluateKeys(FSequencerScriptingRange Range,FFrameRate FrameRate) const
```

Возвращает результат Impl::EvaluateKeysInChannel с аргументами ChannelHandle, OwningSequence, Range, FrameRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 296–299

```
298 Возвращает Impl::EvaluateKeysInChannel(ChannelHandle, OwningSequence, Range, FrameRate)
```

<a id="sym-516076"></a>

## UMovieSceneScriptingDoubleChannel::ComputeEffectiveRange

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 307 · function

```
FSequencerScriptingRange UMovieSceneScriptingDoubleChannel::ComputeEffectiveRange() const
```

Возвращает результат Impl::ComputeEffectiveRangeInChannel с аргументами ChannelHandle, OwningSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 307–310

```
309 Возвращает Impl::ComputeEffectiveRangeInChannel(ChannelHandle, OwningSequence)
```

<a id="sym-516077"></a>

## UMovieSceneScriptingDoubleChannel::GetPreInfinityExtrapolation

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 316 · function

```
ERichCurveExtrapolation UMovieSceneScriptingDoubleChannel::GetPreInfinityExtrapolation() const
```

AST · строки 316–326

```
318 Объявляет — FMovieSceneDoubleChannel* Channel = ChannelHandle.Get();
319 Если (Channel)
321   Возвращает Channel->PreInfinityExtrap
324 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to get pre-infinity extrapolation."), ELogVerbosity::Error)
325 Возвращает ERichCurveExtrapolation::RCCE_None
```

<a id="sym-516078"></a>

## UMovieSceneScriptingDoubleChannel::SetPreInfinityExtrapolation

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 333 · function

```
void UMovieSceneScriptingDoubleChannel::SetPreInfinityExtrapolation(ERichCurveExtrapolation InExtrapolation)
```

AST · строки 333–343

```
335 Объявляет — FMovieSceneDoubleChannel* Channel = ChannelHandle.Get();
336 Если (Channel)
338   Записывает в Channel->PreInfinityExtrap значение InExtrapolation
339   Завершает вызов без значения
342 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to set pre-infinity extrapolation."), ELogVerbosity::Error)
```

<a id="sym-516079"></a>

## UMovieSceneScriptingDoubleChannel::GetPostInfinityExtrapolation

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 349 · function

```
ERichCurveExtrapolation UMovieSceneScriptingDoubleChannel::GetPostInfinityExtrapolation() const
```

AST · строки 349–359

```
351 Объявляет — FMovieSceneDoubleChannel* Channel = ChannelHandle.Get();
352 Если (Channel)
354   Возвращает Channel->PostInfinityExtrap
357 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to get post-infinity extrapolation."), ELogVerbosity::Error)
358 Возвращает ERichCurveExtrapolation::RCCE_None
```

<a id="sym-516080"></a>

## UMovieSceneScriptingDoubleChannel::SetPostInfinityExtrapolation

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 366 · function

```
void UMovieSceneScriptingDoubleChannel::SetPostInfinityExtrapolation(ERichCurveExtrapolation InExtrapolation)
```

AST · строки 366–376

```
368 Объявляет — FMovieSceneDoubleChannel* Channel = ChannelHandle.Get();
369 Если (Channel)
371   Записывает в Channel->PostInfinityExtrap значение InExtrapolation
372   Завершает вызов без значения
375 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to set post-infinity extrapolation."), ELogVerbosity::Error)
```

<a id="sym-516081"></a>

## UMovieSceneScriptingDoubleChannel::SetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 383 · function

```
void UMovieSceneScriptingDoubleChannel::SetDefault(double InDefaultValue)
```

Передаёт управление Impl::SetDefaultInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, InDefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 383–386

```
385 Вызывает Impl::SetDefaultInChannel(ChannelHandle, OwningSequence, OwningSection, InDefaultValue)
```

<a id="sym-516082"></a>

## UMovieSceneScriptingDoubleChannel::GetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 393 · function

```
double UMovieSceneScriptingDoubleChannel::GetDefault() const
```

AST · строки 393–397

```
395 Объявляет — TOptional<double> DefaultValue = Impl::GetDefaultFromChannel(ChannelHandle);
396 Возвращает DefaultValue.IsSet() ? DefaultValue.GetValue() : 0.f
```

<a id="sym-516083"></a>

## UMovieSceneScriptingDoubleChannel::RemoveDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 403 · function

```
void UMovieSceneScriptingDoubleChannel::RemoveDefault()
```

Передаёт управление Impl::RemoveDefaultFromChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Сам вызов записан как отдельная инструкция.

AST · строки 403–406

```
405 Вызывает Impl::RemoveDefaultFromChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516084"></a>

## UMovieSceneScriptingDoubleChannel::HasDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 412 · function

```
bool UMovieSceneScriptingDoubleChannel::HasDefault() const
```

AST · строки 412–415

```
414 Возвращает Impl::GetDefaultFromChannel(ChannelHandle).IsSet()
```

<a id="sym-516085"></a>

## UMovieSceneScriptingDoubleChannel::Transform

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingDouble.h, строка 427 · function

```
void UMovieSceneScriptingDoubleChannel::Transform(FFrameNumber OffsetFrame,double Scale,FFrameNumber PivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление Impl::TransformKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает Impl::TransformKeysInChannel(ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
```

<a id="sym-516086"></a>

## UMovieSceneScriptingEventKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingEvent.h, строка 27 · function

```
FFrameTime UMovieSceneScriptingEventKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–27

```
27 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-516087"></a>

## UMovieSceneScriptingEventKey::SetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingEvent.h, строка 36 · function

```
void UMovieSceneScriptingEventKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-516088"></a>

## UMovieSceneScriptingEventKey::GetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingEvent.h, строка 43 · function

```
FMovieSceneEvent UMovieSceneScriptingEventKey::GetValue() const
```

Возвращает результат GetValueFromChannel с аргументами KeyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–46

```
45 Возвращает GetValueFromChannel(KeyHandle)
```

<a id="sym-516089"></a>

## UMovieSceneScriptingEventKey::SetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingEvent.h, строка 53 · function

```
void UMovieSceneScriptingEventKey::SetValue(const FMovieSceneEvent & InNewValue)
```

Передаёт управление SetValueInChannel с аргументами KeyHandle, OwningSection, InNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает SetValueInChannel(KeyHandle, OwningSection, InNewValue)
```

<a id="sym-516090"></a>

## UMovieSceneScriptingEventChannel::AddKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingEvent.h, строка 76 · function

```
UMovieSceneScriptingEventKey * UMovieSceneScriptingEventChannel::AddKey(const FFrameNumber & InTime,FMovieSceneEvent NewValue,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Возвращает результат Impl::AddKeyInChannel с аргументами ChannelHandle, OwningSequence, OwningSection,InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 76–79

```
78 Возвращает Impl::AddKeyInChannel(ChannelHandle, OwningSequence, OwningSection,InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto)
```

<a id="sym-516091"></a>

## UMovieSceneScriptingEventChannel::RemoveKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingEvent.h, строка 85 · function

```
void UMovieSceneScriptingEventChannel::RemoveKey(UMovieSceneScriptingKey * Key)
```

Передаёт управление Impl::RemoveKeyFromChannel с аргументами ChannelHandle, Key. Сам вызов записан как отдельная инструкция.

AST · строки 85–88

```
87 Вызывает Impl::RemoveKeyFromChannel(ChannelHandle, Key)
```

<a id="sym-516092"></a>

## UMovieSceneScriptingEventChannel::GetKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingEvent.h, строка 96 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingEventChannel::GetKeys() const
```

Возвращает результат Impl::GetKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 96–99

```
98 Возвращает Impl::GetKeysInChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516093"></a>

## UMovieSceneScriptingEventChannel::GetKeysByIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingEvent.h, строка 108 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingEventChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

Возвращает результат Impl::GetKeysInChannelByIndex с аргументами ChannelHandle, OwningSequence, OwningSection, Indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–111

```
110 Возвращает Impl::GetKeysInChannelByIndex(ChannelHandle, OwningSequence, OwningSection, Indices)
```

<a id="sym-516094"></a>

## UMovieSceneScriptingEventChannel::Transform

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingEvent.h, строка 123 · function

```
void UMovieSceneScriptingEventChannel::Transform(FFrameNumber OffsetFrame,double Scale,FFrameNumber PivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление Impl::TransformKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает Impl::TransformKeysInChannel(ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
```

<a id="sym-516095"></a>

## UMovieSceneScriptingFloatKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 33 · prototype

```
FFrameTime UMovieSceneScriptingFloatKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Комментарий исходника

```
Gets the time for this key from the owning channel.
@param TimeUnit	Should the time be returned in Display Rate frames (possibly with a sub-frame value) or in Tick Resolution with no sub-frame values?
@return			The time of this key which combines both the frame number and the sub-frame it is on. Sub-frame will be zero if you request Tick Resolution.
```

<a id="sym-516096"></a>

## UMovieSceneScriptingFloatKey::SetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 42 · prototype

```
void UMovieSceneScriptingFloatKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Явное объявление · строки 42–42

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516097"></a>

## UMovieSceneScriptingFloatKey::GetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 49 · prototype

```
float UMovieSceneScriptingFloatKey::GetValue() const
```

Явное объявление · строки 49–49

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516098"></a>

## UMovieSceneScriptingFloatKey::SetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 56 · prototype

```
void UMovieSceneScriptingFloatKey::SetValue(float InNewValue)
```

Явное объявление · строки 56–56

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516099"></a>

## UMovieSceneScriptingFloatKey::GetInterpolationMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 63 · prototype

```
ERichCurveInterpMode UMovieSceneScriptingFloatKey::GetInterpolationMode() const
```

Явное объявление · строки 63–63

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516100"></a>

## UMovieSceneScriptingFloatKey::SetInterpolationMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 70 · prototype

```
void UMovieSceneScriptingFloatKey::SetInterpolationMode(ERichCurveInterpMode InNewValue)
```

Явное объявление · строки 70–70

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516101"></a>

## UMovieSceneScriptingFloatKey::GetTangentMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 77 · prototype

```
ERichCurveTangentMode UMovieSceneScriptingFloatKey::GetTangentMode() const
```

Явное объявление · строки 77–77

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516102"></a>

## UMovieSceneScriptingFloatKey::SetTangentMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 84 · prototype

```
void UMovieSceneScriptingFloatKey::SetTangentMode(ERichCurveTangentMode InNewValue)
```

Явное объявление · строки 84–84

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516103"></a>

## UMovieSceneScriptingFloatKey::GetArriveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 91 · prototype

```
float UMovieSceneScriptingFloatKey::GetArriveTangent() const
```

Явное объявление · строки 91–91

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516104"></a>

## UMovieSceneScriptingFloatKey::SetArriveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 98 · prototype

```
void UMovieSceneScriptingFloatKey::SetArriveTangent(float InNewValue)
```

Явное объявление · строки 98–98

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516105"></a>

## UMovieSceneScriptingFloatKey::GetLeaveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 105 · prototype

```
float UMovieSceneScriptingFloatKey::GetLeaveTangent() const
```

Явное объявление · строки 105–105

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516106"></a>

## UMovieSceneScriptingFloatKey::SetLeaveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 112 · prototype

```
void UMovieSceneScriptingFloatKey::SetLeaveTangent(float InNewValue)
```

Явное объявление · строки 112–112

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516107"></a>

## UMovieSceneScriptingFloatKey::GetTangentWeightMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 119 · prototype

```
ERichCurveTangentWeightMode UMovieSceneScriptingFloatKey::GetTangentWeightMode() const
```

Явное объявление · строки 119–119

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516108"></a>

## UMovieSceneScriptingFloatKey::SetTangentWeightMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 126 · prototype

```
void UMovieSceneScriptingFloatKey::SetTangentWeightMode(ERichCurveTangentWeightMode InNewValue)
```

Явное объявление · строки 126–126

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516109"></a>

## UMovieSceneScriptingFloatKey::GetArriveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 133 · prototype

```
float UMovieSceneScriptingFloatKey::GetArriveTangentWeight() const
```

Явное объявление · строки 133–133

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516110"></a>

## UMovieSceneScriptingFloatKey::SetArriveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 140 · prototype

```
void UMovieSceneScriptingFloatKey::SetArriveTangentWeight(float InNewValue)
```

Явное объявление · строки 140–140

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516111"></a>

## UMovieSceneScriptingFloatKey::GetLeaveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 147 · prototype

```
float UMovieSceneScriptingFloatKey::GetLeaveTangentWeight() const
```

Явное объявление · строки 147–147

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516112"></a>

## UMovieSceneScriptingFloatKey::SetLeaveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 154 · prototype

```
void UMovieSceneScriptingFloatKey::SetLeaveTangentWeight(float InNewValue)
```

Явное объявление · строки 154–154

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516113"></a>

## UMovieSceneScriptingActualFloatKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 162 · function

```
FFrameTime UMovieSceneScriptingActualFloatKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–165

```
164 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-516114"></a>

## UMovieSceneScriptingActualFloatKey::SetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 166 · function

```
void UMovieSceneScriptingActualFloatKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-516115"></a>

## UMovieSceneScriptingActualFloatKey::GetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 170 · function

```
float UMovieSceneScriptingActualFloatKey::GetValue() const
```

AST · строки 170–173

```
172 Возвращает GetValueFromChannel(KeyHandle).Value
```

<a id="sym-516116"></a>

## UMovieSceneScriptingActualFloatKey::SetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 174 · function

```
void UMovieSceneScriptingActualFloatKey::SetValue(float InNewValue)
```

AST · строки 174–179

```
176 Объявляет — FMovieSceneFloatValue ExistValue = GetValueFromChannel(KeyHandle);
177 Записывает в ExistValue.Value значение InNewValue
178 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistValue)
```

<a id="sym-516117"></a>

## UMovieSceneScriptingActualFloatKey::GetInterpolationMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 180 · function

```
ERichCurveInterpMode UMovieSceneScriptingActualFloatKey::GetInterpolationMode() const
```

AST · строки 180–183

```
182 Возвращает GetValueFromChannel(KeyHandle).InterpMode
```

<a id="sym-516118"></a>

## UMovieSceneScriptingActualFloatKey::SetInterpolationMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 184 · function

```
void UMovieSceneScriptingActualFloatKey::SetInterpolationMode(ERichCurveInterpMode InNewValue)
```

AST · строки 184–189

```
186 Объявляет — FMovieSceneFloatValue ExistValue = GetValueFromChannel(KeyHandle);
187 Записывает в ExistValue.InterpMode значение InNewValue
188 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistValue)
```

<a id="sym-516119"></a>

## UMovieSceneScriptingActualFloatKey::GetTangentMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 190 · function

```
ERichCurveTangentMode UMovieSceneScriptingActualFloatKey::GetTangentMode() const
```

AST · строки 190–193

```
192 Возвращает GetValueFromChannel(KeyHandle).TangentMode
```

<a id="sym-516120"></a>

## UMovieSceneScriptingActualFloatKey::SetTangentMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 194 · function

```
void UMovieSceneScriptingActualFloatKey::SetTangentMode(ERichCurveTangentMode InNewValue)
```

AST · строки 194–199

```
196 Объявляет — FMovieSceneFloatValue ExistValue = GetValueFromChannel(KeyHandle);
197 Записывает в ExistValue.TangentMode значение InNewValue
198 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistValue)
```

<a id="sym-516121"></a>

## UMovieSceneScriptingActualFloatKey::GetArriveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 200 · function

```
float UMovieSceneScriptingActualFloatKey::GetArriveTangent() const
```

AST · строки 200–203

```
202 Возвращает GetValueFromChannel(KeyHandle).Tangent.ArriveTangent
```

<a id="sym-516122"></a>

## UMovieSceneScriptingActualFloatKey::SetArriveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 204 · function

```
void UMovieSceneScriptingActualFloatKey::SetArriveTangent(float InNewValue)
```

AST · строки 204–210

```
206 Объявляет — FMovieSceneFloatValue ExistKeyValue = GetValueFromChannel(KeyHandle);
207 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
208 Записывает в ExistTangentData.ArriveTangent значение InNewValue
209 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516123"></a>

## UMovieSceneScriptingActualFloatKey::GetLeaveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 211 · function

```
float UMovieSceneScriptingActualFloatKey::GetLeaveTangent() const
```

AST · строки 211–214

```
213 Возвращает GetValueFromChannel(KeyHandle).Tangent.LeaveTangent
```

<a id="sym-516124"></a>

## UMovieSceneScriptingActualFloatKey::SetLeaveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 215 · function

```
void UMovieSceneScriptingActualFloatKey::SetLeaveTangent(float InNewValue)
```

AST · строки 215–221

```
217 Объявляет — FMovieSceneFloatValue ExistKeyValue = GetValueFromChannel(KeyHandle);
218 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
219 Записывает в ExistTangentData.LeaveTangent значение InNewValue
220 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516125"></a>

## UMovieSceneScriptingActualFloatKey::GetTangentWeightMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 222 · function

```
ERichCurveTangentWeightMode UMovieSceneScriptingActualFloatKey::GetTangentWeightMode() const
```

AST · строки 222–225

```
224 Возвращает GetValueFromChannel(KeyHandle).Tangent.TangentWeightMode
```

<a id="sym-516126"></a>

## UMovieSceneScriptingActualFloatKey::SetTangentWeightMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 226 · function

```
void UMovieSceneScriptingActualFloatKey::SetTangentWeightMode(ERichCurveTangentWeightMode InNewValue)
```

AST · строки 226–232

```
228 Объявляет — FMovieSceneFloatValue ExistKeyValue = GetValueFromChannel(KeyHandle);
229 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
230 Записывает в ExistTangentData.TangentWeightMode значение InNewValue
231 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516127"></a>

## UMovieSceneScriptingActualFloatKey::GetArriveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 233 · function

```
float UMovieSceneScriptingActualFloatKey::GetArriveTangentWeight() const
```

AST · строки 233–236

```
235 Возвращает GetValueFromChannel(KeyHandle).Tangent.ArriveTangentWeight
```

<a id="sym-516128"></a>

## UMovieSceneScriptingActualFloatKey::SetArriveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 237 · function

```
void UMovieSceneScriptingActualFloatKey::SetArriveTangentWeight(float InNewValue)
```

AST · строки 237–243

```
239 Объявляет — FMovieSceneFloatValue ExistKeyValue = GetValueFromChannel(KeyHandle);
240 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
241 Записывает в ExistTangentData.ArriveTangentWeight значение InNewValue
242 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516129"></a>

## UMovieSceneScriptingActualFloatKey::GetLeaveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 244 · function

```
float UMovieSceneScriptingActualFloatKey::GetLeaveTangentWeight() const
```

AST · строки 244–247

```
246 Возвращает GetValueFromChannel(KeyHandle).Tangent.LeaveTangentWeight
```

<a id="sym-516130"></a>

## UMovieSceneScriptingActualFloatKey::SetLeaveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 248 · function

```
void UMovieSceneScriptingActualFloatKey::SetLeaveTangentWeight(float InNewValue)
```

AST · строки 248–254

```
250 Объявляет — FMovieSceneFloatValue ExistKeyValue = GetValueFromChannel(KeyHandle);
251 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
252 Записывает в ExistTangentData.LeaveTangentWeight значение InNewValue
253 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516131"></a>

## UMovieSceneScriptingDoubleAsFloatKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 262 · function

```
FFrameTime UMovieSceneScriptingDoubleAsFloatKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 262–265

```
264 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-516132"></a>

## UMovieSceneScriptingDoubleAsFloatKey::SetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 266 · function

```
void UMovieSceneScriptingDoubleAsFloatKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 266–269

```
268 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-516133"></a>

## UMovieSceneScriptingDoubleAsFloatKey::GetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 270 · function

```
float UMovieSceneScriptingDoubleAsFloatKey::GetValue() const
```

AST · строки 270–273

```
272 Возвращает (float)GetValueFromChannel(KeyHandle).Value
```

<a id="sym-516134"></a>

## UMovieSceneScriptingDoubleAsFloatKey::SetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 274 · function

```
void UMovieSceneScriptingDoubleAsFloatKey::SetValue(float InNewValue)
```

AST · строки 274–279

```
276 Объявляет — FMovieSceneDoubleValue ExistValue = GetValueFromChannel(KeyHandle);
277 Записывает в ExistValue.Value значение (double)InNewValue
278 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistValue)
```

<a id="sym-516135"></a>

## UMovieSceneScriptingDoubleAsFloatKey::GetInterpolationMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 280 · function

```
ERichCurveInterpMode UMovieSceneScriptingDoubleAsFloatKey::GetInterpolationMode() const
```

AST · строки 280–283

```
282 Возвращает GetValueFromChannel(KeyHandle).InterpMode
```

<a id="sym-516136"></a>

## UMovieSceneScriptingDoubleAsFloatKey::SetInterpolationMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 284 · function

```
void UMovieSceneScriptingDoubleAsFloatKey::SetInterpolationMode(ERichCurveInterpMode InNewValue)
```

AST · строки 284–289

```
286 Объявляет — FMovieSceneDoubleValue ExistValue = GetValueFromChannel(KeyHandle);
287 Записывает в ExistValue.InterpMode значение InNewValue
288 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistValue)
```

<a id="sym-516137"></a>

## UMovieSceneScriptingDoubleAsFloatKey::GetTangentMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 290 · function

```
ERichCurveTangentMode UMovieSceneScriptingDoubleAsFloatKey::GetTangentMode() const
```

AST · строки 290–293

```
292 Возвращает GetValueFromChannel(KeyHandle).TangentMode
```

<a id="sym-516138"></a>

## UMovieSceneScriptingDoubleAsFloatKey::SetTangentMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 294 · function

```
void UMovieSceneScriptingDoubleAsFloatKey::SetTangentMode(ERichCurveTangentMode InNewValue)
```

AST · строки 294–299

```
296 Объявляет — FMovieSceneDoubleValue ExistValue = GetValueFromChannel(KeyHandle);
297 Записывает в ExistValue.TangentMode значение InNewValue
298 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistValue)
```

<a id="sym-516139"></a>

## UMovieSceneScriptingDoubleAsFloatKey::GetArriveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 300 · function

```
float UMovieSceneScriptingDoubleAsFloatKey::GetArriveTangent() const
```

AST · строки 300–303

```
302 Возвращает GetValueFromChannel(KeyHandle).Tangent.ArriveTangent
```

<a id="sym-516140"></a>

## UMovieSceneScriptingDoubleAsFloatKey::SetArriveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 304 · function

```
void UMovieSceneScriptingDoubleAsFloatKey::SetArriveTangent(float InNewValue)
```

AST · строки 304–310

```
306 Объявляет — FMovieSceneDoubleValue ExistKeyValue = GetValueFromChannel(KeyHandle);
307 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
308 Записывает в ExistTangentData.ArriveTangent значение InNewValue
309 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516141"></a>

## UMovieSceneScriptingDoubleAsFloatKey::GetLeaveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 311 · function

```
float UMovieSceneScriptingDoubleAsFloatKey::GetLeaveTangent() const
```

AST · строки 311–314

```
313 Возвращает GetValueFromChannel(KeyHandle).Tangent.LeaveTangent
```

<a id="sym-516142"></a>

## UMovieSceneScriptingDoubleAsFloatKey::SetLeaveTangent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 315 · function

```
void UMovieSceneScriptingDoubleAsFloatKey::SetLeaveTangent(float InNewValue)
```

AST · строки 315–321

```
317 Объявляет — FMovieSceneDoubleValue ExistKeyValue = GetValueFromChannel(KeyHandle);
318 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
319 Записывает в ExistTangentData.LeaveTangent значение InNewValue
320 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516143"></a>

## UMovieSceneScriptingDoubleAsFloatKey::GetTangentWeightMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 322 · function

```
ERichCurveTangentWeightMode UMovieSceneScriptingDoubleAsFloatKey::GetTangentWeightMode() const
```

AST · строки 322–325

```
324 Возвращает GetValueFromChannel(KeyHandle).Tangent.TangentWeightMode
```

<a id="sym-516144"></a>

## UMovieSceneScriptingDoubleAsFloatKey::SetTangentWeightMode

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 326 · function

```
void UMovieSceneScriptingDoubleAsFloatKey::SetTangentWeightMode(ERichCurveTangentWeightMode InNewValue)
```

AST · строки 326–332

```
328 Объявляет — FMovieSceneDoubleValue ExistKeyValue = GetValueFromChannel(KeyHandle);
329 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
330 Записывает в ExistTangentData.TangentWeightMode значение InNewValue
331 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516145"></a>

## UMovieSceneScriptingDoubleAsFloatKey::GetArriveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 333 · function

```
float UMovieSceneScriptingDoubleAsFloatKey::GetArriveTangentWeight() const
```

AST · строки 333–336

```
335 Возвращает GetValueFromChannel(KeyHandle).Tangent.ArriveTangentWeight
```

<a id="sym-516146"></a>

## UMovieSceneScriptingDoubleAsFloatKey::SetArriveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 337 · function

```
void UMovieSceneScriptingDoubleAsFloatKey::SetArriveTangentWeight(float InNewValue)
```

AST · строки 337–343

```
339 Объявляет — FMovieSceneDoubleValue ExistKeyValue = GetValueFromChannel(KeyHandle);
340 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
341 Записывает в ExistTangentData.ArriveTangentWeight значение InNewValue
342 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516147"></a>

## UMovieSceneScriptingDoubleAsFloatKey::GetLeaveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 344 · function

```
float UMovieSceneScriptingDoubleAsFloatKey::GetLeaveTangentWeight() const
```

AST · строки 344–347

```
346 Возвращает GetValueFromChannel(KeyHandle).Tangent.LeaveTangentWeight
```

<a id="sym-516148"></a>

## UMovieSceneScriptingDoubleAsFloatKey::SetLeaveTangentWeight

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 348 · function

```
void UMovieSceneScriptingDoubleAsFloatKey::SetLeaveTangentWeight(float InNewValue)
```

AST · строки 348–354

```
350 Объявляет — FMovieSceneDoubleValue ExistKeyValue = GetValueFromChannel(KeyHandle);
351 Объявляет — FMovieSceneTangentData& ExistTangentData = ExistKeyValue.Tangent;
352 Записывает в ExistTangentData.LeaveTangentWeight значение InNewValue
353 Вызывает SetValueInChannel(KeyHandle, OwningSection, ExistKeyValue)
```

<a id="sym-516149"></a>

## UMovieSceneScriptingFloatChannel::AddKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 376 · function

```
UMovieSceneScriptingFloatKey * UMovieSceneScriptingFloatChannel::AddKey(const FFrameNumber & InTime,float NewValue,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate,EMovieSceneKeyInterpolation InInterpolation=EMovieSceneKeyInterpolation::Auto)
```

AST · строки 376–387

```
378 Если (FloatChannelHandle.Get())
380   Возвращает FloatImpl::AddKeyInChannel(FloatChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, InInterpolation)
382 Иначе
384   Объявляет — double DoubleNewValue(NewValue);
385   Возвращает DoubleImpl::AddKeyInChannel(DoubleChannelHandle, OwningSequence, OwningSection, InTime, DoubleNewValue, SubFrame, TimeUnit, InInterpolation)
```

<a id="sym-516150"></a>

## UMovieSceneScriptingFloatChannel::RemoveKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 393 · function

```
void UMovieSceneScriptingFloatChannel::RemoveKey(UMovieSceneScriptingKey * Key)
```

AST · строки 393–403

```
395 Если (FloatChannelHandle.Get())
397   Вызывает FloatImpl::RemoveKeyFromChannel(FloatChannelHandle, Key)
399 Иначе
401   Вызывает DoubleImpl::RemoveKeyFromChannel(DoubleChannelHandle, Key)
```

<a id="sym-516151"></a>

## UMovieSceneScriptingFloatChannel::GetKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 411 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingFloatChannel::GetKeys() const
```

AST · строки 411–421

```
413 Если (FloatChannelHandle.Get())
415   Возвращает FloatImpl::GetKeysInChannel(FloatChannelHandle, OwningSequence, OwningSection)
417 Иначе
419   Возвращает DoubleImpl::GetKeysInChannel(DoubleChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516152"></a>

## UMovieSceneScriptingFloatChannel::GetKeysByIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 430 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingFloatChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

AST · строки 430–440

```
432 Если (FloatChannelHandle.Get())
434   Возвращает FloatImpl::GetKeysInChannelByIndex(FloatChannelHandle, OwningSequence, OwningSection, Indices)
436 Иначе
438   Возвращает DoubleImpl::GetKeysInChannelByIndex(DoubleChannelHandle, OwningSequence, OwningSection, Indices)
```

<a id="sym-516153"></a>

## UMovieSceneScriptingFloatChannel::GetNumKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 446 · function

```
int32 UMovieSceneScriptingFloatChannel::GetNumKeys() const
```

AST · строки 446–460

```
448 Если (FloatChannelHandle.Get())
450   Возвращает FloatChannelHandle.Get()->GetNumKeys()
452 Иначе
452   Если (DoubleChannelHandle.Get())
454     Возвращает DoubleChannelHandle.Get()->GetNumKeys()
456   Иначе
458     Возвращает 0
```

<a id="sym-516154"></a>

## UMovieSceneScriptingFloatChannel::EvaluateKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 468 · function

```
TArray<float> UMovieSceneScriptingFloatChannel::EvaluateKeys(FSequencerScriptingRange Range,FFrameRate FrameRate) const
```

AST · строки 468–482

```
470 Если (FloatChannelHandle.Get())
472   Возвращает FloatImpl::EvaluateKeysInChannel(FloatChannelHandle, OwningSequence, Range, FrameRate)
474 Иначе
476   Объявляет — TArray<double> DoubleValues = DoubleImpl::EvaluateKeysInChannel(DoubleChannelHandle, OwningSequence, Range, FrameRate);
478   Объявляет — TArray<float> FloatValues;
479   Вызывает Algo::Transform(DoubleValues, FloatValues, [](double Value) { return (float)Value; })
480   Возвращает FloatValues
```

<a id="sym-516155"></a>

## UMovieSceneScriptingFloatChannel::EvaluateKeys::__anonb2b7382e0102

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 479 · function

```
UMovieSceneScriptingFloatChannel::EvaluateKeys::__anonb2b7382e0102(double Value)
```

Лямбда AST · строки 479–479

```
479 Захват лямбды — []
479 Возвращает (float)Value
```

<a id="sym-516156"></a>

## UMovieSceneScriptingFloatChannel::ComputeEffectiveRange

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 490 · function

```
FSequencerScriptingRange UMovieSceneScriptingFloatChannel::ComputeEffectiveRange() const
```

AST · строки 490–500

```
492 Если (FloatChannelHandle.Get())
494   Возвращает FloatImpl::ComputeEffectiveRangeInChannel(FloatChannelHandle, OwningSequence)
496 Иначе
498   Возвращает DoubleImpl::ComputeEffectiveRangeInChannel(DoubleChannelHandle, OwningSequence)
```

<a id="sym-516157"></a>

## UMovieSceneScriptingFloatChannel::GetPreInfinityExtrapolation

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 506 · function

```
ERichCurveExtrapolation UMovieSceneScriptingFloatChannel::GetPreInfinityExtrapolation() const
```

AST · строки 506–522

```
508 Объявляет — FMovieSceneFloatChannel* FloatChannel = FloatChannelHandle.Get();
509 Если (FloatChannel)
511   Возвращает FloatChannel->PreInfinityExtrap
514 Объявляет — FMovieSceneDoubleChannel* DoubleChannel = DoubleChannelHandle.Get();
515 Если (DoubleChannel)
517   Возвращает DoubleChannel->PreInfinityExtrap
520 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to get pre-infinity extrapolation."), ELogVerbosity::Error)
521 Возвращает ERichCurveExtrapolation::RCCE_None
```

<a id="sym-516158"></a>

## UMovieSceneScriptingFloatChannel::SetPreInfinityExtrapolation

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 529 · function

```
void UMovieSceneScriptingFloatChannel::SetPreInfinityExtrapolation(ERichCurveExtrapolation InExtrapolation)
```

AST · строки 529–546

```
531 Объявляет — FMovieSceneFloatChannel* FloatChannel = FloatChannelHandle.Get();
532 Если (FloatChannel)
534   Записывает в FloatChannel->PreInfinityExtrap значение InExtrapolation
535   Завершает вызов без значения
538 Объявляет — FMovieSceneDoubleChannel* DoubleChannel = DoubleChannelHandle.Get();
539 Если (DoubleChannel)
541   Записывает в DoubleChannel->PreInfinityExtrap значение InExtrapolation
542   Завершает вызов без значения
545 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to set pre-infinity extrapolation."), ELogVerbosity::Error)
```

<a id="sym-516159"></a>

## UMovieSceneScriptingFloatChannel::GetPostInfinityExtrapolation

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 552 · function

```
ERichCurveExtrapolation UMovieSceneScriptingFloatChannel::GetPostInfinityExtrapolation() const
```

AST · строки 552–568

```
554 Объявляет — FMovieSceneFloatChannel* FloatChannel = FloatChannelHandle.Get();
555 Если (FloatChannel)
557   Возвращает FloatChannel->PostInfinityExtrap
560 Объявляет — FMovieSceneDoubleChannel* DoubleChannel = DoubleChannelHandle.Get();
561 Если (DoubleChannel)
563   Возвращает DoubleChannel->PostInfinityExtrap
566 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to get post-infinity extrapolation."), ELogVerbosity::Error)
567 Возвращает ERichCurveExtrapolation::RCCE_None
```

<a id="sym-516160"></a>

## UMovieSceneScriptingFloatChannel::SetPostInfinityExtrapolation

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 575 · function

```
void UMovieSceneScriptingFloatChannel::SetPostInfinityExtrapolation(ERichCurveExtrapolation InExtrapolation)
```

AST · строки 575–592

```
577 Объявляет — FMovieSceneFloatChannel* FloatChannel = FloatChannelHandle.Get();
578 Если (FloatChannel)
580   Записывает в FloatChannel->PostInfinityExtrap значение InExtrapolation
581   Завершает вызов без значения
584 Объявляет — FMovieSceneDoubleChannel* DoubleChannel = DoubleChannelHandle.Get();
585 Если (DoubleChannel)
587   Записывает в DoubleChannel->PostInfinityExtrap значение InExtrapolation
588   Завершает вызов без значения
591 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to set post-infinity extrapolation."), ELogVerbosity::Error)
```

<a id="sym-516161"></a>

## UMovieSceneScriptingFloatChannel::SetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 599 · function

```
void UMovieSceneScriptingFloatChannel::SetDefault(float InDefaultValue)
```

AST · строки 599–610

```
601 Если (FloatChannelHandle.Get())
603   Вызывает FloatImpl::SetDefaultInChannel(FloatChannelHandle, OwningSequence, OwningSection, InDefaultValue)
605 Иначе
607   Объявляет — double DoubleDefaultValue(InDefaultValue);
608   Вызывает DoubleImpl::SetDefaultInChannel(DoubleChannelHandle, OwningSequence, OwningSection, DoubleDefaultValue)
```

<a id="sym-516162"></a>

## UMovieSceneScriptingFloatChannel::GetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 617 · function

```
float UMovieSceneScriptingFloatChannel::GetDefault() const
```

AST · строки 617–629

```
619 Если (FloatChannelHandle.Get())
621   Объявляет — TOptional<float> DefaultValue = FloatImpl::GetDefaultFromChannel(FloatChannelHandle);
622   Возвращает DefaultValue.IsSet() ? DefaultValue.GetValue() : 0.f
624 Иначе
626   Объявляет — TOptional<double> DefaultValue = DoubleImpl::GetDefaultFromChannel(DoubleChannelHandle);
627   Возвращает DefaultValue.IsSet() ? (float)DefaultValue.GetValue() : 0.f
```

<a id="sym-516163"></a>

## UMovieSceneScriptingFloatChannel::RemoveDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 635 · function

```
void UMovieSceneScriptingFloatChannel::RemoveDefault()
```

AST · строки 635–645

```
637 Если (FloatChannelHandle.Get())
639   Вызывает FloatImpl::RemoveDefaultFromChannel(FloatChannelHandle, OwningSequence, OwningSection)
641 Иначе
643   Вызывает DoubleImpl::RemoveDefaultFromChannel(DoubleChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516164"></a>

## UMovieSceneScriptingFloatChannel::HasDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 651 · function

```
bool UMovieSceneScriptingFloatChannel::HasDefault() const
```

AST · строки 651–661

```
653 Если (FloatChannelHandle.Get())
655   Возвращает FloatImpl::GetDefaultFromChannel(FloatChannelHandle).IsSet()
657 Иначе
659   Возвращает DoubleImpl::GetDefaultFromChannel(DoubleChannelHandle).IsSet()
```

<a id="sym-516165"></a>

## UMovieSceneScriptingFloatChannel::Transform

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingFloat.h, строка 673 · function

```
void UMovieSceneScriptingFloatChannel::Transform(FFrameNumber OffsetFrame,double Scale,FFrameNumber PivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

AST · строки 673–683

```
675 Если (FloatChannelHandle.Get())
677   Вызывает FloatImpl::TransformKeysInChannel(FloatChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
679 Иначе
681   Вызывает DoubleImpl::TransformKeysInChannel(DoubleChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
```

<a id="sym-516166"></a>

## UMovieSceneScriptingIntegerKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 32 · function

```
FFrameTime UMovieSceneScriptingIntegerKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-516167"></a>

## UMovieSceneScriptingIntegerKey::SetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 41 · function

```
void UMovieSceneScriptingIntegerKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-516168"></a>

## UMovieSceneScriptingIntegerKey::GetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 48 · function

```
int32 UMovieSceneScriptingIntegerKey::GetValue() const
```

Возвращает результат GetValueFromChannel с аргументами KeyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает GetValueFromChannel(KeyHandle)
```

<a id="sym-516169"></a>

## UMovieSceneScriptingIntegerKey::SetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 58 · function

```
void UMovieSceneScriptingIntegerKey::SetValue(int32 InNewValue)
```

Передаёт управление SetValueInChannel с аргументами KeyHandle, OwningSection, InNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 58–61

```
60 Вызывает SetValueInChannel(KeyHandle, OwningSection, InNewValue)
```

<a id="sym-516170"></a>

## UMovieSceneScriptingIntegerChannel::AddKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 81 · function

```
UMovieSceneScriptingIntegerKey * UMovieSceneScriptingIntegerChannel::AddKey(const FFrameNumber & InTime,int32 NewValue,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Возвращает результат Impl::AddKeyInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает Impl::AddKeyInChannel(ChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto)
```

<a id="sym-516171"></a>

## UMovieSceneScriptingIntegerChannel::RemoveKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 90 · function

```
void UMovieSceneScriptingIntegerChannel::RemoveKey(UMovieSceneScriptingKey * Key)
```

Передаёт управление Impl::RemoveKeyFromChannel с аргументами ChannelHandle, Key. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Impl::RemoveKeyFromChannel(ChannelHandle, Key)
```

<a id="sym-516172"></a>

## UMovieSceneScriptingIntegerChannel::GetKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 101 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingIntegerChannel::GetKeys() const
```

Возвращает результат Impl::GetKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает Impl::GetKeysInChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516173"></a>

## UMovieSceneScriptingIntegerChannel::GetKeysByIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 113 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingIntegerChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

Возвращает результат Impl::GetKeysInChannelByIndex с аргументами ChannelHandle, OwningSequence, OwningSection, Indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает Impl::GetKeysInChannelByIndex(ChannelHandle, OwningSequence, OwningSection, Indices)
```

<a id="sym-516174"></a>

## UMovieSceneScriptingIntegerChannel::GetNumKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 122 · function

```
int32 UMovieSceneScriptingIntegerChannel::GetNumKeys() const
```

AST · строки 122–125

```
124 Возвращает ChannelHandle.Get() ? ChannelHandle.Get()->GetNumKeys() : 0
```

<a id="sym-516175"></a>

## UMovieSceneScriptingIntegerChannel::EvaluateKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 133 · function

```
TArray<int32> UMovieSceneScriptingIntegerChannel::EvaluateKeys(FSequencerScriptingRange Range,FFrameRate FrameRate) const
```

Возвращает результат Impl::EvaluateKeysInChannel с аргументами ChannelHandle, OwningSequence, Range, FrameRate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–136

```
135 Возвращает Impl::EvaluateKeysInChannel(ChannelHandle, OwningSequence, Range, FrameRate)
```

<a id="sym-516176"></a>

## UMovieSceneScriptingIntegerChannel::SetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 143 · function

```
void UMovieSceneScriptingIntegerChannel::SetDefault(int32 InDefaultValue)
```

Передаёт управление Impl::SetDefaultInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, InDefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает Impl::SetDefaultInChannel(ChannelHandle, OwningSequence, OwningSection, InDefaultValue)
```

<a id="sym-516177"></a>

## UMovieSceneScriptingIntegerChannel::GetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 153 · function

```
int32 UMovieSceneScriptingIntegerChannel::GetDefault() const
```

AST · строки 153–157

```
155 Объявляет — TOptional<int32> DefaultValue = Impl::GetDefaultFromChannel(ChannelHandle);
156 Возвращает DefaultValue.IsSet() ? DefaultValue.GetValue() : 0
```

<a id="sym-516178"></a>

## UMovieSceneScriptingIntegerChannel::RemoveDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 163 · function

```
void UMovieSceneScriptingIntegerChannel::RemoveDefault()
```

Передаёт управление Impl::RemoveDefaultFromChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Сам вызов записан как отдельная инструкция.

AST · строки 163–166

```
165 Вызывает Impl::RemoveDefaultFromChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516179"></a>

## UMovieSceneScriptingIntegerChannel::HasDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 172 · function

```
bool UMovieSceneScriptingIntegerChannel::HasDefault() const
```

AST · строки 172–175

```
174 Возвращает Impl::GetDefaultFromChannel(ChannelHandle).IsSet()
```

<a id="sym-516180"></a>

## UMovieSceneScriptingIntegerChannel::SetInterpolateLinearKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 181 · function

```
void UMovieSceneScriptingIntegerChannel::SetInterpolateLinearKeys(bool bInInterpolateLinearKeys)
```

AST · строки 181–184

```
183 Записывает в ChannelHandle.Get()->bInterpolateLinearKeys значение bInInterpolateLinearKeys
```

<a id="sym-516181"></a>

## UMovieSceneScriptingIntegerChannel::GetInterpolateLinearKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 190 · function

```
bool UMovieSceneScriptingIntegerChannel::GetInterpolateLinearKeys() const
```

AST · строки 190–193

```
192 Возвращает ChannelHandle.Get()->bInterpolateLinearKeys
```

<a id="sym-516182"></a>

## UMovieSceneScriptingIntegerChannel::Transform

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingInteger.h, строка 205 · function

```
void UMovieSceneScriptingIntegerChannel::Transform(FFrameNumber OffsetFrame,double Scale,FFrameNumber PivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление Impl::TransformKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает Impl::TransformKeysInChannel(ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
```

<a id="sym-516183"></a>

## UMovieSceneScriptingObjectPathKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingObjectPath.h, строка 32 · function

```
FFrameTime UMovieSceneScriptingObjectPathKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-516184"></a>

## UMovieSceneScriptingObjectPathKey::SetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingObjectPath.h, строка 41 · function

```
void UMovieSceneScriptingObjectPathKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-516185"></a>

## UMovieSceneScriptingObjectPathKey::GetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingObjectPath.h, строка 48 · function

```
UObject * UMovieSceneScriptingObjectPathKey::GetValue() const
```

AST · строки 48–52

```
50 Объявляет — FMovieSceneObjectPathChannelKeyValue Value = GetValueFromChannel(KeyHandle);
51 Возвращает Value.Get()
```

<a id="sym-516186"></a>

## UMovieSceneScriptingObjectPathKey::SetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingObjectPath.h, строка 59 · function

```
void UMovieSceneScriptingObjectPathKey::SetValue(UObject * InNewValue)
```

AST · строки 59–63

```
61 Объявляет — FMovieSceneObjectPathChannelKeyValue ReferenceKey = FMovieSceneObjectPathChannelKeyValue(InNewValue);
62 Вызывает SetValueInChannel(KeyHandle, OwningSection, ReferenceKey)
```

<a id="sym-516187"></a>

## UMovieSceneScriptingObjectPathChannel::AddKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingObjectPath.h, строка 83 · function

```
UMovieSceneScriptingObjectPathKey * UMovieSceneScriptingObjectPathChannel::AddKey(const FFrameNumber InTime,UObject * NewValue,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

AST · строки 83–87

```
85 Объявляет — FMovieSceneObjectPathChannelKeyValue ReferenceKey = FMovieSceneObjectPathChannelKeyValue(NewValue);
86 Возвращает Impl::AddKeyInChannel(ChannelHandle, OwningSequence, OwningSection,InTime, ReferenceKey, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto)
```

<a id="sym-516188"></a>

## UMovieSceneScriptingObjectPathChannel::RemoveKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingObjectPath.h, строка 93 · function

```
void UMovieSceneScriptingObjectPathChannel::RemoveKey(UMovieSceneScriptingKey * Key)
```

Передаёт управление Impl::RemoveKeyFromChannel с аргументами ChannelHandle, Key. Сам вызов записан как отдельная инструкция.

AST · строки 93–96

```
95 Вызывает Impl::RemoveKeyFromChannel(ChannelHandle, Key)
```

<a id="sym-516189"></a>

## UMovieSceneScriptingObjectPathChannel::GetKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingObjectPath.h, строка 104 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingObjectPathChannel::GetKeys() const
```

Возвращает результат Impl::GetKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Impl::GetKeysInChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516190"></a>

## UMovieSceneScriptingObjectPathChannel::GetKeysByIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingObjectPath.h, строка 116 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingObjectPathChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

Возвращает результат Impl::GetKeysInChannelByIndex с аргументами ChannelHandle, OwningSequence, OwningSection, Indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает Impl::GetKeysInChannelByIndex(ChannelHandle, OwningSequence, OwningSection, Indices)
```

<a id="sym-516191"></a>

## UMovieSceneScriptingObjectPathChannel::SetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingObjectPath.h, строка 126 · function

```
void UMovieSceneScriptingObjectPathChannel::SetDefault(UObject * InDefaultValue)
```

AST · строки 126–146

```
128 Объявляет — FMovieSceneObjectPathChannel* Channel = ChannelHandle.Get();
129 Если (Channel)
131   Вызывает Channel->SetDefault(InDefaultValue)
133   Ветка препроцессора — #if WITH_EDITOR
134     Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
135     Если (MetaData && OwningSection.IsValid() && OwningSequence.IsValid() && OwningSequence->GetMovieScene())
137       Вызывает OwningSection.Get()->MarkAsChanged()
138       Объявляет — TArray<FFrameNumber> Frames;
139       Вызывает OwningSequence->GetMovieScene()->OnChannelChangedWithTime().Broadcast(Frames, MetaData, OwningSection.Get())
142   Завершает вызов без значения
145 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to set default value."), ELogVerbosity::Error)
```

<a id="sym-516192"></a>

## UMovieSceneScriptingObjectPathChannel::GetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingObjectPath.h, строка 153 · function

```
UObject * UMovieSceneScriptingObjectPathChannel::GetDefault() const
```

AST · строки 153–165

```
156 Объявляет — FMovieSceneObjectPathChannel* Channel = ChannelHandle.Get();
157 Если (Channel)
159   Объявляет — FMovieSceneObjectPathChannelKeyValue ReferenceKey = Channel->GetDefault();
160   Возвращает ReferenceKey.Get()
163 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to get default value."), ELogVerbosity::Error)
164 Возвращает nullptr
```

<a id="sym-516193"></a>

## UMovieSceneScriptingObjectPathChannel::RemoveDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingObjectPath.h, строка 171 · function

```
void UMovieSceneScriptingObjectPathChannel::RemoveDefault()
```

AST · строки 171–196

```
173 Если (OwningSection.IsValid())
175   Вызывает OwningSection->Modify()
180 Объявляет — FMovieSceneObjectPathChannel* Channel = ChannelHandle.Get();
181 Если (Channel)
183   Вызывает Channel->ClearDefault()
185   Ветка препроцессора — #if WITH_EDITOR
186     Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
187     Если (MetaData && OwningSection.IsValid() && OwningSequence.IsValid() && OwningSequence->GetMovieScene())
189       Объявляет — TArray<FFrameNumber> Frames;
190       Вызывает OwningSequence->GetMovieScene()->OnChannelChangedWithTime().Broadcast(Frames, MetaData, OwningSection.Get())
193   Завершает вызов без значения
195 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to remove default value."), ELogVerbosity::Error)
```

<a id="sym-516194"></a>

## UMovieSceneScriptingObjectPathChannel::HasDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingObjectPath.h, строка 202 · function

```
bool UMovieSceneScriptingObjectPathChannel::HasDefault() const
```

AST · строки 202–205

```
204 Возвращает GetDefault() != nullptr
```

<a id="sym-516195"></a>

## UMovieSceneScriptingObjectPathChannel::Transform

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingObjectPath.h, строка 217 · function

```
void UMovieSceneScriptingObjectPathChannel::Transform(FFrameNumber OffsetFrame,double Scale,FFrameNumber PivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление Impl::TransformKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit. Сам вызов записан как отдельная инструкция.

AST · строки 217–220

```
219 Вызывает Impl::TransformKeysInChannel(ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
```

<a id="sym-516196"></a>

## UMovieSceneScriptingParticleKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 31 · function

```
FFrameTime UMovieSceneScriptingParticleKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-516197"></a>

## UMovieSceneScriptingParticleKey::SetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 40 · function

```
void UMovieSceneScriptingParticleKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-516198"></a>

## UMovieSceneScriptingParticleKey::GetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 47 · function

```
EParticleKey UMovieSceneScriptingParticleKey::GetValue() const
```

AST · строки 47–50

```
49 Возвращает (EParticleKey)GetValueFromChannel(KeyHandle)
```

<a id="sym-516199"></a>

## UMovieSceneScriptingParticleKey::SetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 57 · function

```
void UMovieSceneScriptingParticleKey::SetValue(EParticleKey InNewValue)
```

AST · строки 57–61

```
59 Объявляет — uint8 NewValue = (uint8)InNewValue;
60 Вызывает SetValueInChannel(KeyHandle, OwningSection, NewValue)
```

<a id="sym-516200"></a>

## UMovieSceneScriptingParticleChannel::AddKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 81 · function

```
UMovieSceneScriptingParticleKey * UMovieSceneScriptingParticleChannel::AddKey(const FFrameNumber & InTime,EParticleKey NewParticleValue,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

AST · строки 81–85

```
83 Объявляет — uint8 NewValue = (uint8)NewParticleValue;
84 Возвращает Impl::AddKeyInChannel(ChannelHandle, OwningSequence, OwningSection, InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto)
```

<a id="sym-516201"></a>

## UMovieSceneScriptingParticleChannel::RemoveKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 91 · function

```
void UMovieSceneScriptingParticleChannel::RemoveKey(UMovieSceneScriptingKey * Key)
```

Передаёт управление Impl::RemoveKeyFromChannel с аргументами ChannelHandle, Key. Сам вызов записан как отдельная инструкция.

AST · строки 91–94

```
93 Вызывает Impl::RemoveKeyFromChannel(ChannelHandle, Key)
```

<a id="sym-516202"></a>

## UMovieSceneScriptingParticleChannel::GetKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 102 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingParticleChannel::GetKeys() const
```

Возвращает результат Impl::GetKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 102–105

```
104 Возвращает Impl::GetKeysInChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516203"></a>

## UMovieSceneScriptingParticleChannel::GetKeysByIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 114 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingParticleChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

Возвращает результат Impl::GetKeysInChannelByIndex с аргументами ChannelHandle, OwningSequence, OwningSection, Indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 114–117

```
116 Возвращает Impl::GetKeysInChannelByIndex(ChannelHandle, OwningSequence, OwningSection, Indices)
```

<a id="sym-516204"></a>

## UMovieSceneScriptingParticleChannel::GetNumKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 123 · function

```
int32 UMovieSceneScriptingParticleChannel::GetNumKeys() const
```

AST · строки 123–126

```
125 Возвращает ChannelHandle.Get() ? ChannelHandle.Get()->GetNumKeys() : 0
```

<a id="sym-516205"></a>

## UMovieSceneScriptingParticleChannel::EvaluateKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 134 · function

```
TArray<EParticleKey> UMovieSceneScriptingParticleChannel::EvaluateKeys(FSequencerScriptingRange Range,FFrameRate FrameRate) const
```

AST · строки 134–144

```
136 Объявляет — TArray<uint8> EvaluatedKeys = Impl::EvaluateKeysInChannel(ChannelHandle, OwningSequence, Range, FrameRate);
137 Объявляет — TArray<EParticleKey> EvaluatedParticleKeys;
138 Вызывает EvaluatedParticleKeys.SetNum(EvaluatedKeys.Num())
139 Цикл — for (int32 Index = 0; Index < EvaluatedKeys.Num(); ++Index)
141   Записывает в EvaluatedParticleKeys[Index] значение (EParticleKey)EvaluatedKeys[Index]
143 Возвращает EvaluatedParticleKeys
```

<a id="sym-516206"></a>

## UMovieSceneScriptingParticleChannel::ComputeEffectiveRange

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 152 · function

```
FSequencerScriptingRange UMovieSceneScriptingParticleChannel::ComputeEffectiveRange() const
```

Возвращает результат Impl::ComputeEffectiveRangeInChannel с аргументами ChannelHandle, OwningSequence. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает Impl::ComputeEffectiveRangeInChannel(ChannelHandle, OwningSequence)
```

<a id="sym-516207"></a>

## UMovieSceneScriptingParticleChannel::SetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 162 · function

```
void UMovieSceneScriptingParticleChannel::SetDefault(EParticleKey InDefaultValue)
```

AST · строки 162–166

```
164 Объявляет — uint8 DefaultValue = (uint8)InDefaultValue;
165 Вызывает Impl::SetDefaultInChannel(ChannelHandle, OwningSequence, OwningSection, DefaultValue)
```

<a id="sym-516208"></a>

## UMovieSceneScriptingParticleChannel::GetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 173 · function

```
EParticleKey UMovieSceneScriptingParticleChannel::GetDefault() const
```

AST · строки 173–177

```
175 Объявляет — TOptional<uint8> DefaultValue = Impl::GetDefaultFromChannel(ChannelHandle);
176 Возвращает DefaultValue.IsSet() ? (EParticleKey)DefaultValue.GetValue() : EParticleKey::Activate
```

<a id="sym-516209"></a>

## UMovieSceneScriptingParticleChannel::RemoveDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 183 · function

```
void UMovieSceneScriptingParticleChannel::RemoveDefault()
```

Передаёт управление Impl::RemoveDefaultFromChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Сам вызов записан как отдельная инструкция.

AST · строки 183–186

```
185 Вызывает Impl::RemoveDefaultFromChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516210"></a>

## UMovieSceneScriptingParticleChannel::HasDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 192 · function

```
bool UMovieSceneScriptingParticleChannel::HasDefault() const
```

AST · строки 192–195

```
194 Возвращает Impl::GetDefaultFromChannel(ChannelHandle).IsSet()
```

<a id="sym-516211"></a>

## UMovieSceneScriptingParticleChannel::Transform

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingParticle.h, строка 207 · function

```
void UMovieSceneScriptingParticleChannel::Transform(FFrameNumber OffsetFrame,double Scale,FFrameNumber PivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление Impl::TransformKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit. Сам вызов записан как отдельная инструкция.

AST · строки 207–210

```
209 Вызывает Impl::TransformKeysInChannel(ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
```

<a id="sym-516212"></a>

## UMovieSceneScriptingStringKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingString.h, строка 31 · function

```
FFrameTime UMovieSceneScriptingStringKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-516213"></a>

## UMovieSceneScriptingStringKey::SetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingString.h, строка 40 · function

```
void UMovieSceneScriptingStringKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-516214"></a>

## UMovieSceneScriptingStringKey::GetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingString.h, строка 47 · function

```
FString UMovieSceneScriptingStringKey::GetValue() const
```

Возвращает результат GetValueFromChannel с аргументами KeyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает GetValueFromChannel(KeyHandle)
```

<a id="sym-516215"></a>

## UMovieSceneScriptingStringKey::SetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingString.h, строка 57 · function

```
void UMovieSceneScriptingStringKey::SetValue(const FString & InNewValue)
```

Передаёт управление SetValueInChannel с аргументами KeyHandle, OwningSection, InNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает SetValueInChannel(KeyHandle, OwningSection, InNewValue)
```

<a id="sym-516216"></a>

## UMovieSceneScriptingStringChannel::AddKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingString.h, строка 81 · function

```
UMovieSceneScriptingStringKey * UMovieSceneScriptingStringChannel::AddKey(const FFrameNumber & InTime,FString NewValue,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Возвращает результат Impl::AddKeyInChannel с аргументами ChannelHandle, OwningSequence, OwningSection,InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает Impl::AddKeyInChannel(ChannelHandle, OwningSequence, OwningSection,InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto)
```

<a id="sym-516217"></a>

## UMovieSceneScriptingStringChannel::RemoveKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingString.h, строка 90 · function

```
void UMovieSceneScriptingStringChannel::RemoveKey(UMovieSceneScriptingKey * Key)
```

Передаёт управление Impl::RemoveKeyFromChannel с аргументами ChannelHandle, Key. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает Impl::RemoveKeyFromChannel(ChannelHandle, Key)
```

<a id="sym-516218"></a>

## UMovieSceneScriptingStringChannel::GetKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingString.h, строка 101 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingStringChannel::GetKeys() const
```

Возвращает результат Impl::GetKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает Impl::GetKeysInChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516219"></a>

## UMovieSceneScriptingStringChannel::GetKeysByIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingString.h, строка 113 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingStringChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

Возвращает результат Impl::GetKeysInChannelByIndex с аргументами ChannelHandle, OwningSequence, OwningSection, Indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–116

```
115 Возвращает Impl::GetKeysInChannelByIndex(ChannelHandle, OwningSequence, OwningSection, Indices)
```

<a id="sym-516220"></a>

## UMovieSceneScriptingStringChannel::SetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingString.h, строка 123 · function

```
void UMovieSceneScriptingStringChannel::SetDefault(FString InDefaultValue)
```

Передаёт управление Impl::SetDefaultInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, InDefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 123–126

```
125 Вызывает Impl::SetDefaultInChannel(ChannelHandle, OwningSequence, OwningSection, InDefaultValue)
```

<a id="sym-516221"></a>

## UMovieSceneScriptingStringChannel::GetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingString.h, строка 133 · function

```
FString UMovieSceneScriptingStringChannel::GetDefault() const
```

AST · строки 133–137

```
135 Объявляет — TOptional<FString> DefaultValue = Impl::GetDefaultFromChannel(ChannelHandle);
136 Возвращает DefaultValue.IsSet() ? DefaultValue.GetValue() : FString()
```

<a id="sym-516222"></a>

## UMovieSceneScriptingStringChannel::RemoveDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingString.h, строка 143 · function

```
void UMovieSceneScriptingStringChannel::RemoveDefault()
```

Передаёт управление Impl::RemoveDefaultFromChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает Impl::RemoveDefaultFromChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516223"></a>

## UMovieSceneScriptingStringChannel::HasDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingString.h, строка 152 · function

```
bool UMovieSceneScriptingStringChannel::HasDefault() const
```

AST · строки 152–155

```
154 Возвращает Impl::GetDefaultFromChannel(ChannelHandle).IsSet()
```

<a id="sym-516224"></a>

## UMovieSceneScriptingStringChannel::Transform

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingString.h, строка 167 · function

```
void UMovieSceneScriptingStringChannel::Transform(FFrameNumber OffsetFrame,double Scale,FFrameNumber PivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление Impl::TransformKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает Impl::TransformKeysInChannel(ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
```

<a id="sym-516225"></a>

## UMovieSceneScriptingTextKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingText.h, строка 31 · function

```
FFrameTime UMovieSceneScriptingTextKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Возвращает результат GetTimeFromChannel с аргументами KeyHandle, OwningSequence, TimeUnit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает GetTimeFromChannel(KeyHandle, OwningSequence, TimeUnit)
```

<a id="sym-516226"></a>

## UMovieSceneScriptingTextKey::SetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingText.h, строка 43 · function

```
void UMovieSceneScriptingTextKey::SetTime(const FFrameNumber & NewFrameNumber,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление SetTimeInChannel с аргументами KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает SetTimeInChannel(KeyHandle, OwningSequence, OwningSection, NewFrameNumber, TimeUnit, SubFrame)
```

<a id="sym-516227"></a>

## UMovieSceneScriptingTextKey::GetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingText.h, строка 53 · function

```
FText UMovieSceneScriptingTextKey::GetValue() const
```

Возвращает результат GetValueFromChannel с аргументами KeyHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает GetValueFromChannel(KeyHandle)
```

<a id="sym-516228"></a>

## UMovieSceneScriptingTextKey::SetValue

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingText.h, строка 63 · function

```
void UMovieSceneScriptingTextKey::SetValue(const FText & InNewValue)
```

Передаёт управление SetValueInChannel с аргументами KeyHandle, OwningSection, InNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 63–66

```
65 Вызывает SetValueInChannel(KeyHandle, OwningSection, InNewValue)
```

<a id="sym-516229"></a>

## UMovieSceneScriptingTextChannel::AddKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingText.h, строка 86 · function

```
UMovieSceneScriptingTextKey * UMovieSceneScriptingTextChannel::AddKey(const FFrameNumber & InTime,FText NewValue,float SubFrame=0.f,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Возвращает результат Impl::AddKeyInChannel с аргументами ChannelHandle, OwningSequence, OwningSection,InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает Impl::AddKeyInChannel(ChannelHandle, OwningSequence, OwningSection,InTime, NewValue, SubFrame, TimeUnit, EMovieSceneKeyInterpolation::Auto)
```

<a id="sym-516230"></a>

## UMovieSceneScriptingTextChannel::RemoveKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingText.h, строка 95 · function

```
void UMovieSceneScriptingTextChannel::RemoveKey(UMovieSceneScriptingKey * Key)
```

Передаёт управление Impl::RemoveKeyFromChannel с аргументами ChannelHandle, Key. Сам вызов записан как отдельная инструкция.

AST · строки 95–98

```
97 Вызывает Impl::RemoveKeyFromChannel(ChannelHandle, Key)
```

<a id="sym-516231"></a>

## UMovieSceneScriptingTextChannel::GetKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingText.h, строка 106 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingTextChannel::GetKeys() const
```

Возвращает результат Impl::GetKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–109

```
108 Возвращает Impl::GetKeysInChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516232"></a>

## UMovieSceneScriptingTextChannel::GetKeysByIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingText.h, строка 118 · function

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingTextChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

Возвращает результат Impl::GetKeysInChannelByIndex с аргументами ChannelHandle, OwningSequence, OwningSection, Indices. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает Impl::GetKeysInChannelByIndex(ChannelHandle, OwningSequence, OwningSection, Indices)
```

<a id="sym-516233"></a>

## UMovieSceneScriptingTextChannel::SetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingText.h, строка 128 · function

```
void UMovieSceneScriptingTextChannel::SetDefault(FText InDefaultValue)
```

Передаёт управление Impl::SetDefaultInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, InDefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 128–131

```
130 Вызывает Impl::SetDefaultInChannel(ChannelHandle, OwningSequence, OwningSection, InDefaultValue)
```

<a id="sym-516234"></a>

## UMovieSceneScriptingTextChannel::GetDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingText.h, строка 138 · function

```
FText UMovieSceneScriptingTextChannel::GetDefault() const
```

AST · строки 138–142

```
140 Объявляет — TOptional<FText> DefaultValue = Impl::GetDefaultFromChannel(ChannelHandle);
141 Возвращает DefaultValue.IsSet() ? DefaultValue.GetValue() : FText()
```

<a id="sym-516235"></a>

## UMovieSceneScriptingTextChannel::RemoveDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingText.h, строка 148 · function

```
void UMovieSceneScriptingTextChannel::RemoveDefault()
```

Передаёт управление Impl::RemoveDefaultFromChannel с аргументами ChannelHandle, OwningSequence, OwningSection. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает Impl::RemoveDefaultFromChannel(ChannelHandle, OwningSequence, OwningSection)
```

<a id="sym-516236"></a>

## UMovieSceneScriptingTextChannel::HasDefault

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingText.h, строка 157 · function

```
bool UMovieSceneScriptingTextChannel::HasDefault() const
```

AST · строки 157–160

```
159 Возвращает Impl::GetDefaultFromChannel(ChannelHandle).IsSet()
```

<a id="sym-516237"></a>

## UMovieSceneScriptingTextChannel::Transform

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/KeysAndChannels/MovieSceneScriptingText.h, строка 172 · function

```
void UMovieSceneScriptingTextChannel::Transform(FFrameNumber OffsetFrame,double Scale,FFrameNumber PivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

Передаёт управление Impl::TransformKeysInChannel с аргументами ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit. Сам вызов записан как отдельная инструкция.

AST · строки 172–175

```
174 Вызывает Impl::TransformKeysInChannel(ChannelHandle, OwningSequence, OwningSection, OffsetFrame, Scale, PivotFrame, ScriptingRange, TimeUnit)
```

<a id="sym-516238"></a>

## FSequencerScriptingModule::StartupModule

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/SequencerScripting.cpp, строка 8 · function

```
void FSequencerScriptingModule::StartupModule()
```

AST · строки 8–9

```
9 Пустое тело функции.
```

<a id="sym-516239"></a>

## FSequencerScriptingModule::ShutdownModule

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Private/SequencerScripting.cpp, строка 11 · function

```
void FSequencerScriptingModule::ShutdownModule()
```

AST · строки 11–12

```
12 Пустое тело функции.
```

<a id="sym-516240"></a>

## UMovieSceneBindingExtensions::IsValid

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 27 · prototype

```
UE_API bool UMovieSceneBindingExtensions::IsValid(const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515807)

Комментарий исходника

```
Check whether the specified binding is valid
```

<a id="sym-516241"></a>

## UMovieSceneBindingExtensions::EqualEqual_MovieSceneBindingProxy

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 31 · prototype

```
UE_API bool UMovieSceneBindingExtensions::EqualEqual_MovieSceneBindingProxy(FMovieSceneBindingProxy A,FMovieSceneBindingProxy B)
```

[Разбор связанной реализации](symbols-0516.md#sym-515808)

Комментарий исходника

```
Returns true if the values are equal (A == B)
```

<a id="sym-516242"></a>

## UMovieSceneBindingExtensions::NotEqual_MovieSceneBindingProxy

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 35 · prototype

```
UE_API bool UMovieSceneBindingExtensions::NotEqual_MovieSceneBindingProxy(FMovieSceneBindingProxy A,FMovieSceneBindingProxy B)
```

[Разбор связанной реализации](symbols-0516.md#sym-515809)

Комментарий исходника

```
Returns true if the values are not equal (A != B)
```

<a id="sym-516243"></a>

## UMovieSceneBindingExtensions::GetId

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 44 · prototype

```
UE_API FGuid UMovieSceneBindingExtensions::GetId(const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515810)

Комментарий исходника

```
Get this binding's ID

@param InBinding     The binding to get the ID of
@return The guid that uniquely represents this binding
```

<a id="sym-516244"></a>

## UMovieSceneBindingExtensions::GetDisplayName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 53 · prototype

```
UE_API FText UMovieSceneBindingExtensions::GetDisplayName(const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515811)

Комментарий исходника

```
Get this binding's name

@param InBinding     The binding to get the name of
@return The display name of the binding
```

<a id="sym-516245"></a>

## UMovieSceneBindingExtensions::SetDisplayName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 62 · prototype

```
UE_API void UMovieSceneBindingExtensions::SetDisplayName(const FMovieSceneBindingProxy & InBinding,const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0516.md#sym-515812)

Комментарий исходника

```
Set this binding's name

@param InBinding     The binding to get the name of
@param InName The display name of the binding
```

<a id="sym-516246"></a>

## UMovieSceneBindingExtensions::GetName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 71 · prototype

```
UE_API FString UMovieSceneBindingExtensions::GetName(const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515813)

Комментарий исходника

```
Get this binding's object non-display name

@param InBinding     The binding to get the name of
@return The name of the binding
```

<a id="sym-516247"></a>

## UMovieSceneBindingExtensions::SetName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 80 · prototype

```
UE_API void UMovieSceneBindingExtensions::SetName(const FMovieSceneBindingProxy & InBinding,const FString & InName)
```

[Разбор связанной реализации](symbols-0516.md#sym-515814)

Комментарий исходника

```
Set this binding's object non-display name

@param InBinding     The binding to get the name of
@param InName The name of the binding
```

<a id="sym-516248"></a>

## UMovieSceneBindingExtensions::GetSortingOrder

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 89 · prototype

```
UE_API int32 UMovieSceneBindingExtensions::GetSortingOrder(const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515815)

Комментарий исходника

```
Get the sorting order for this binding

@param InBinding        The binding to get the sorting order from
@return The sorting order of the requested binding
```

<a id="sym-516249"></a>

## UMovieSceneBindingExtensions::SetSortingOrder

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 98 · prototype

```
UE_API void UMovieSceneBindingExtensions::SetSortingOrder(const FMovieSceneBindingProxy & InBinding,int32 SortingOrder)
```

[Разбор связанной реализации](symbols-0516.md#sym-515816)

Комментарий исходника

```
Set the sorting order for this binding

@param InBinding        The binding to get the sorting order from
@param SortingOrder The sorting order to set
```

<a id="sym-516250"></a>

## UMovieSceneBindingExtensions::GetTracks

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 107 · prototype

```
UE_API TArray<UMovieSceneTrack * > UMovieSceneBindingExtensions::GetTracks(const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515817)

Комментарий исходника

```
Get all the tracks stored within this binding

@param InBinding     The binding to find tracks in
@return An array containing all the binding's tracks
```

<a id="sym-516251"></a>

## UMovieSceneBindingExtensions::FindTracksByType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 117 · prototype

```
UE_API TArray<UMovieSceneTrack * > UMovieSceneBindingExtensions::FindTracksByType(const FMovieSceneBindingProxy & InBinding,TSubclassOf<UMovieSceneTrack> TrackType)
```

[Разбор связанной реализации](symbols-0516.md#sym-515820)

Комментарий исходника

```
Find all tracks within a given binding of the specified type

@param InBinding     The binding to find tracks in
@param TrackType     A UMovieSceneTrack class type specifying which types of track to return
@return An array containing any tracks that match the type specified
```

<a id="sym-516252"></a>

## UMovieSceneBindingExtensions::FindTracksByExactType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 127 · prototype

```
UE_API TArray<UMovieSceneTrack * > UMovieSceneBindingExtensions::FindTracksByExactType(const FMovieSceneBindingProxy & InBinding,TSubclassOf<UMovieSceneTrack> TrackType)
```

[Разбор связанной реализации](symbols-0516.md#sym-515821)

Комментарий исходника

```
Find all tracks within a given binding of the specified type, not allowing sub-classed types

@param InBinding     The binding to find tracks in
@param TrackType     A UMovieSceneTrack class type specifying the exact types of track to return
@return An array containing any tracks that are exactly the same as the type specified
```

<a id="sym-516253"></a>

## UMovieSceneBindingExtensions::RemoveTrack

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 136 · prototype

```
UE_API void UMovieSceneBindingExtensions::RemoveTrack(const FMovieSceneBindingProxy & InBinding,UMovieSceneTrack * TrackToRemove)
```

[Разбор связанной реализации](symbols-0516.md#sym-515818)

Комментарий исходника

```
Remove the specified track from this binding

@param InBinding     The binding to remove the track from
@param TrackToRemove The track to remove
```

<a id="sym-516254"></a>

## UMovieSceneBindingExtensions::Remove

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 144 · prototype

```
UE_API void UMovieSceneBindingExtensions::Remove(const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515819)

Комментарий исходника

```
Remove the specified binding

@param InBinding     The binding to remove the track from
```

<a id="sym-516255"></a>

## UMovieSceneBindingExtensions::AddTrack

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 154 · prototype

```
UE_API UMovieSceneTrack * UMovieSceneBindingExtensions::AddTrack(const FMovieSceneBindingProxy & InBinding,TSubclassOf<UMovieSceneTrack> TrackType)
```

[Разбор связанной реализации](symbols-0516.md#sym-515822)

Комментарий исходника

```
Add a new track to the specified binding

@param InBinding     The binding to add tracks to
@param TrackType     A UMovieSceneTrack class type specifying the type of track to create
@return The newly created track, if successful
```

<a id="sym-516256"></a>

## UMovieSceneBindingExtensions::GetChildPossessables

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 163 · prototype

```
UE_API TArray<FMovieSceneBindingProxy> UMovieSceneBindingExtensions::GetChildPossessables(const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515823)

Комментарий исходника

```
Get all the children of this binding

@param InBinding     The binding to to get children of
@return An array containing all the binding's children
```

<a id="sym-516257"></a>

## UMovieSceneBindingExtensions::GetObjectTemplate

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 172 · prototype

```
UE_API UObject * UMovieSceneBindingExtensions::GetObjectTemplate(const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515824)

Комментарий исходника

```
Get this binding's object template

@param InBinding     The binding to get the object template of
@return The object template of the binding
```

<a id="sym-516258"></a>

## UMovieSceneBindingExtensions::GetPossessedObjectClass

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 181 · prototype

```
UE_API UClass * UMovieSceneBindingExtensions::GetPossessedObjectClass(const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515825)

Комментарий исходника

```
Get this binding's possessed object class

@param InBinding     The binding to get the possessed object class of
@return The possessed object class of the binding
```

<a id="sym-516259"></a>

## UMovieSceneBindingExtensions::GetParent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 190 · prototype

```
UE_API FMovieSceneBindingProxy UMovieSceneBindingExtensions::GetParent(const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515826)

Комментарий исходника

```
Get the parent of this binding

@param InBinding     The binding to get the parent of
@return The binding's parent
```

<a id="sym-516260"></a>

## UMovieSceneBindingExtensions::SetParent

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 199 · prototype

```
UE_API void UMovieSceneBindingExtensions::SetParent(const FMovieSceneBindingProxy & InBinding,const FMovieSceneBindingProxy & InParentBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515827)

Комментарий исходника

```
Set the parent to this binding

@param InBinding     The binding to set 
@param InParentBinding     The parent to set the InBinding to
```

<a id="sym-516261"></a>

## UMovieSceneBindingExtensions::MoveBindingContents

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 208 · prototype

```
UE_API void UMovieSceneBindingExtensions::MoveBindingContents(const FMovieSceneBindingProxy & SourceBindingId,const FMovieSceneBindingProxy & DestinationBindingId)
```

[Разбор связанной реализации](symbols-0516.md#sym-515828)

Комментарий исходника

```
Move all the contents (tracks, child bindings) of the specified binding ID onto another

@param SourceBindingId The identifier of the binding ID to move all tracks and children from
@param DestinationBindingId The identifier of the binding ID to move the contents to
```

<a id="sym-516262"></a>

## UMovieSceneBindingExtensions::SetSpawnableBindingID

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingExtensions.h, строка 217 · prototype

```
UE_API void UMovieSceneBindingExtensions::SetSpawnableBindingID(const FMovieSceneBindingProxy & InBinding,const FMovieSceneObjectBindingID & SpawnableBindingID)
```

[Разбор связанной реализации](symbols-0516.md#sym-515829)

Комментарий исходника

```
Set the spawnable id that the possessable binding should possess

@param InBinding     The binding to set
@param SpawnableBindingID The spawnable's binding id
```

<a id="sym-516263"></a>

## UMovieSceneBindingTagExtensions::GetAllBindingTags

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingTagExtensions.h, строка 32 · prototype

```
UE_API TArray<FName> UMovieSceneBindingTagExtensions::GetAllBindingTags(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515830)

Комментарий исходника

```
Get every tag name registered on the sequence's MovieScene.
```

<a id="sym-516264"></a>

## UMovieSceneBindingTagExtensions::GetBindingTags

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingTagExtensions.h, строка 36 · prototype

```
UE_API TArray<FName> UMovieSceneBindingTagExtensions::GetBindingTags(const FMovieSceneBindingProxy & Binding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515831)

Комментарий исходника

```
Get every tag currently attached to this specific binding.
```

<a id="sym-516265"></a>

## UMovieSceneBindingTagExtensions::TagBinding

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingTagExtensions.h, строка 43 · prototype

```
UE_API void UMovieSceneBindingTagExtensions::TagBinding(const FMovieSceneBindingProxy & Binding,FName TagName)
```

[Разбор связанной реализации](symbols-0516.md#sym-515832)

Комментарий исходника

```
Attach a tag to the given binding. If the tag name has not been seen
before, it is registered in the MovieScene's tag list automatically.
```

<a id="sym-516266"></a>

## UMovieSceneBindingTagExtensions::UntagBinding

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingTagExtensions.h, строка 47 · prototype

```
UE_API void UMovieSceneBindingTagExtensions::UntagBinding(const FMovieSceneBindingProxy & Binding,FName TagName)
```

[Разбор связанной реализации](symbols-0516.md#sym-515833)

Комментарий исходника

```
Remove a tag from the given binding. No-op if the binding lacks the tag.
```

<a id="sym-516267"></a>

## UMovieSceneBindingTagExtensions::RemoveBindingTag

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneBindingTagExtensions.h, строка 54 · prototype

```
UE_API void UMovieSceneBindingTagExtensions::RemoveBindingTag(UMovieSceneSequence * Sequence,FName TagName)
```

[Разбор связанной реализации](symbols-0516.md#sym-515834)

Комментарий исходника

```
Remove a tag entirely from the sequence. Clears the tag from every
binding that had it, and removes the registration.
```

<a id="sym-516268"></a>

## UMovieSceneConditionExtensions::GetSectionCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneConditionExtensions.h, строка 25 · prototype

```
UE_API UMovieSceneCondition * UMovieSceneConditionExtensions::GetSectionCondition(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515835)

Комментарий исходника

```
Get the condition on this section, or nullptr if none is set
```

<a id="sym-516269"></a>

## UMovieSceneConditionExtensions::SetSectionCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneConditionExtensions.h, строка 30 · prototype

```
UE_API void UMovieSceneConditionExtensions::SetSectionCondition(UMovieSceneSection * Section,TSubclassOf<UMovieSceneCondition> ConditionClass)
```

[Разбор связанной реализации](symbols-0516.md#sym-515836)

Комментарий исходника

```
Set a condition on this section by creating a new instance of the given class.
Pass nullptr to clear the condition.
```

<a id="sym-516270"></a>

## UMovieSceneConditionExtensions::ClearSectionCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneConditionExtensions.h, строка 34 · prototype

```
UE_API void UMovieSceneConditionExtensions::ClearSectionCondition(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515837)

Комментарий исходника

```
Remove the condition from this section
```

<a id="sym-516271"></a>

## UMovieSceneConditionExtensions::GetTrackCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneConditionExtensions.h, строка 38 · prototype

```
UE_API UMovieSceneCondition * UMovieSceneConditionExtensions::GetTrackCondition(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515838)

Комментарий исходника

```
Get the track-level condition, or nullptr if none is set
```

<a id="sym-516272"></a>

## UMovieSceneConditionExtensions::SetTrackCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneConditionExtensions.h, строка 43 · prototype

```
UE_API void UMovieSceneConditionExtensions::SetTrackCondition(UMovieSceneTrack * Track,TSubclassOf<UMovieSceneCondition> ConditionClass)
```

[Разбор связанной реализации](symbols-0516.md#sym-515839)

Комментарий исходника

```
Set a track-level condition by creating a new instance of the given class.
Pass nullptr to clear the condition.
```

<a id="sym-516273"></a>

## UMovieSceneConditionExtensions::ClearTrackCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneConditionExtensions.h, строка 47 · prototype

```
UE_API void UMovieSceneConditionExtensions::ClearTrackCondition(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515840)

Комментарий исходника

```
Remove the track-level condition
```

<a id="sym-516274"></a>

## UMovieSceneConditionExtensions::GetTrackRowCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneConditionExtensions.h, строка 51 · prototype

```
UE_API UMovieSceneCondition * UMovieSceneConditionExtensions::GetTrackRowCondition(UMovieSceneTrack * Track,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0516.md#sym-515841)

Комментарий исходника

```
Get the condition on a specific track row, or nullptr if none is set
```

<a id="sym-516275"></a>

## UMovieSceneConditionExtensions::SetTrackRowCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneConditionExtensions.h, строка 56 · prototype

```
UE_API void UMovieSceneConditionExtensions::SetTrackRowCondition(UMovieSceneTrack * Track,int32 RowIndex,TSubclassOf<UMovieSceneCondition> ConditionClass)
```

[Разбор связанной реализации](symbols-0516.md#sym-515842)

Комментарий исходника

```
Set a condition on a specific track row by creating a new instance of the given class.
Pass nullptr to clear the row condition.
```

<a id="sym-516276"></a>

## UMovieSceneConditionExtensions::ClearTrackRowCondition

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneConditionExtensions.h, строка 60 · prototype

```
UE_API void UMovieSceneConditionExtensions::ClearTrackRowCondition(UMovieSceneTrack * Track,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0516.md#sym-515843)

Комментарий исходника

```
Remove the condition from a specific track row
```

<a id="sym-516277"></a>

## UMovieSceneEventTrackExtensions::AddEventRepeaterSection

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneEventTrackExtensions.h, строка 33 · prototype

```
UE_API UMovieSceneEventRepeaterSection * UMovieSceneEventTrackExtensions::AddEventRepeaterSection(UMovieSceneEventTrack * InTrack)
```

[Разбор связанной реализации](symbols-0516.md#sym-515844)

Комментарий исходника

```
Create a new event repeater section for the given track

@param Track        The event track to add the new event repeater section to
@return The newly created event repeater section
```

<a id="sym-516278"></a>

## UMovieSceneEventTrackExtensions::AddEventTriggerSection

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneEventTrackExtensions.h, строка 42 · prototype

```
UE_API UMovieSceneEventTriggerSection * UMovieSceneEventTrackExtensions::AddEventTriggerSection(UMovieSceneEventTrack * InTrack)
```

[Разбор связанной реализации](symbols-0516.md#sym-515845)

Комментарий исходника

```
Create a new event trigger section for the given track

@param Track        The event track to add the new event trigger section to
@return The newly created event trigger section
```

<a id="sym-516279"></a>

## UMovieSceneEventTrackExtensions::GetBoundObjectPropertyClass

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneEventTrackExtensions.h, строка 51 · function

```
UClass * UMovieSceneEventTrackExtensions::GetBoundObjectPropertyClass(const FMovieSceneEvent & EventKey)
```

Возвращает результат EventKey.GetBoundObjectPropertyClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает EventKey.GetBoundObjectPropertyClass()
```

<a id="sym-516280"></a>

## UMovieSceneFolderExtensions::GetFolderName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneFolderExtensions.h, строка 32 · prototype

```
UE_API FName UMovieSceneFolderExtensions::GetFolderName(UMovieSceneFolder * Folder)
```

[Разбор связанной реализации](symbols-0516.md#sym-515846)

Комментарий исходника

```
Get the given folder's display name

@param Folder	The folder to use
@return The target folder's name
```

<a id="sym-516281"></a>

## UMovieSceneFolderExtensions::SetFolderName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneFolderExtensions.h, строка 42 · prototype

```
UE_API bool UMovieSceneFolderExtensions::SetFolderName(UMovieSceneFolder * Folder,FName InFolderName)
```

[Разбор связанной реализации](symbols-0516.md#sym-515847)

Комментарий исходника

```
Set the name of the given folder

@param Folder		The folder to set the name of
@param InFolderName	The new name for the folder
@return True if the setting of the folder name succeeds
```

<a id="sym-516282"></a>

## UMovieSceneFolderExtensions::GetFolderColor

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneFolderExtensions.h, строка 51 · prototype

```
UE_API FColor UMovieSceneFolderExtensions::GetFolderColor(UMovieSceneFolder * Folder)
```

[Разбор связанной реализации](symbols-0516.md#sym-515848)

Комментарий исходника

```
Get the display color of the given folder

@param Folder	The folder to get the display color of
@return The display color of the given folder
```

<a id="sym-516283"></a>

## UMovieSceneFolderExtensions::SetFolderColor

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneFolderExtensions.h, строка 61 · prototype

```
UE_API bool UMovieSceneFolderExtensions::SetFolderColor(UMovieSceneFolder * Folder,FColor InFolderColor)
```

[Разбор связанной реализации](symbols-0516.md#sym-515849)

Комментарий исходника

```
Set the display color of the given folder

@param Folder			The folder to set the display color of
@param InFolderColor		The new display color for the folder
@return True if the folder's display color is set successfully
```

<a id="sym-516284"></a>

## UMovieSceneFolderExtensions::GetChildFolders

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneFolderExtensions.h, строка 70 · prototype

```
UE_API TArray<UMovieSceneFolder * > UMovieSceneFolderExtensions::GetChildFolders(UMovieSceneFolder * Folder)
```

[Разбор связанной реализации](symbols-0516.md#sym-515850)

Комментарий исходника

```
Get the child folders of a given folder

@param Folder	The folder to get the child folders of
@return The child folders associated with the given folder
```

<a id="sym-516285"></a>

## UMovieSceneFolderExtensions::AddChildFolder

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneFolderExtensions.h, строка 80 · prototype

```
UE_API bool UMovieSceneFolderExtensions::AddChildFolder(UMovieSceneFolder * TargetFolder,UMovieSceneFolder * FolderToAdd)
```

[Разбор связанной реализации](symbols-0516.md#sym-515851)

Комментарий исходника

```
Add a child folder to the target folder

@param TargetFolder	The folder to add a child folder to
@param FolderToAdd	The child folder to be added
@return True if the addition is successful
```

<a id="sym-516286"></a>

## UMovieSceneFolderExtensions::RemoveChildFolder

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneFolderExtensions.h, строка 90 · prototype

```
UE_API bool UMovieSceneFolderExtensions::RemoveChildFolder(UMovieSceneFolder * TargetFolder,UMovieSceneFolder * FolderToRemove)
```

[Разбор связанной реализации](symbols-0516.md#sym-515852)

Комментарий исходника

```
Remove a child folder from the given folder

@param TargetFolder		The folder from which to remove a child folder
@param FolderToRemove	The child folder to be removed
@return True if the removal succeeds
```

<a id="sym-516287"></a>

## UMovieSceneFolderExtensions::GetChildTracks

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneFolderExtensions.h, строка 99 · prototype

```
UE_API TArray<UMovieSceneTrack * > UMovieSceneFolderExtensions::GetChildTracks(UMovieSceneFolder * Folder)
```

[Разбор связанной реализации](symbols-0516.md#sym-515853)

Комментарий исходника

```
Get the tracks contained by this folder

@param Folder	The folder to get the tracks of
@return The tracks under the given folder
```

<a id="sym-516288"></a>

## UMovieSceneFolderExtensions::AddChildTrack

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneFolderExtensions.h, строка 109 · prototype

```
UE_API bool UMovieSceneFolderExtensions::AddChildTrack(UMovieSceneFolder * Folder,UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-0516.md#sym-515854)

Комментарий исходника

```
Add a track to this folder

@param Folder			The folder to add a child track to
@param InTrack		    The track to add to the folder
@return True if the addition is successful
```

<a id="sym-516289"></a>

## UMovieSceneFolderExtensions::RemoveChildTrack

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneFolderExtensions.h, строка 119 · prototype

```
UE_API bool UMovieSceneFolderExtensions::RemoveChildTrack(UMovieSceneFolder * Folder,UMovieSceneTrack * InTrack)
```

[Разбор связанной реализации](symbols-0516.md#sym-515855)

Комментарий исходника

```
Remove a track from the given folder

@param Folder			The folder from which to remove a track
@param InTrack		    The track to remove
@return True if the removal succeeds
```

<a id="sym-516290"></a>

## UMovieSceneFolderExtensions::GetChildObjectBindings

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneFolderExtensions.h, строка 128 · prototype

```
UE_API TArray<FMovieSceneBindingProxy> UMovieSceneFolderExtensions::GetChildObjectBindings(UMovieSceneFolder * Folder)
```

[Разбор связанной реализации](symbols-0516.md#sym-515856)

Комментарий исходника

```
Get the object bindings contained by this folder

@param Folder	The folder to get the bindings of
@return The object bindings under the given folder
```

<a id="sym-516291"></a>

## UMovieSceneFolderExtensions::AddChildObjectBinding

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneFolderExtensions.h, строка 138 · prototype

```
UE_API bool UMovieSceneFolderExtensions::AddChildObjectBinding(UMovieSceneFolder * Folder,FMovieSceneBindingProxy InObjectBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515857)

Комментарий исходника

```
Add a guid for an object binding to this folder 

@param Folder			The folder to add a child object to
@param InObjectBinding	The binding to add to the folder
@return True if the addition is successful
```

<a id="sym-516292"></a>

## UMovieSceneFolderExtensions::RemoveChildObjectBinding

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneFolderExtensions.h, строка 148 · prototype

```
UE_API bool UMovieSceneFolderExtensions::RemoveChildObjectBinding(UMovieSceneFolder * Folder,const FMovieSceneBindingProxy InObjectBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515858)

Комментарий исходника

```
Remove an object binding from the given folder

@param Folder			The folder from which to remove an object binding
@param InObjectBinding	The object binding to remove
@return True if the operation succeeds
```

<a id="sym-516293"></a>

## UMovieSceneMaterialTrackExtensions::SetMaterialIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneMaterialTrackExtensions.h, строка 34 · prototype

```
void UMovieSceneMaterialTrackExtensions::SetMaterialIndex(UMovieSceneComponentMaterialTrack * Track,const int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0516.md#sym-515859)

Комментарий исходника

```
Set material index of the component that is animated by the material track.
@param Track The track to use
@param MaterialIndex The desired material index to animate. Values of < 0 or >= NumMaterials will be silently ignored and evaluation will fail.
```

<a id="sym-516294"></a>

## UMovieSceneMaterialTrackExtensions::GetMaterialIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneMaterialTrackExtensions.h, строка 43 · prototype

```
int32 UMovieSceneMaterialTrackExtensions::GetMaterialIndex(UMovieSceneComponentMaterialTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515860)

Комментарий исходника

```
Get material index of the component that is animated by the material track.
@param Track The track to use
@return The material index.
```

<a id="sym-516295"></a>

## UMovieSceneMaterialTrackExtensions::SetMaterialInfo

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneMaterialTrackExtensions.h, строка 51 · prototype

```
UE_API void UMovieSceneMaterialTrackExtensions::SetMaterialInfo(UMovieSceneComponentMaterialTrack * Track,const FComponentMaterialInfo & MaterialInfo)
```

[Разбор связанной реализации](symbols-0516.md#sym-515861)

Комментарий исходника

```
Set material info of the component that is animated by the material track.
@param Track The track to use
@param MaterialInfo The desired material info to animate.
```

<a id="sym-516296"></a>

## UMovieSceneMaterialTrackExtensions::GetMaterialInfo

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneMaterialTrackExtensions.h, строка 59 · prototype

```
UE_API FComponentMaterialInfo UMovieSceneMaterialTrackExtensions::GetMaterialInfo(UMovieSceneComponentMaterialTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515862)

Комментарий исходника

```
Get material info of the component that is animated by the material track.
@param Track The track to use
@return The material info.
```

<a id="sym-516297"></a>

## UMovieScenePrimitiveMaterialTrackExtensions::SetMaterialIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieScenePrimitiveMaterialTrackExtensions.h, строка 30 · prototype

```
void UMovieScenePrimitiveMaterialTrackExtensions::SetMaterialIndex(UMovieScenePrimitiveMaterialTrack * Track,const int32 MaterialIndex)
```

[Разбор связанной реализации](symbols-0516.md#sym-515863)

Комментарий исходника

```
Set material index of the element that is animated by the primitive material track.
@param Track The track to use
@param MaterialIndex The desired material index to animate. Values of < 0 or >= NumMaterials will be silently ignored and evaluation will fail.
```

<a id="sym-516298"></a>

## UMovieScenePrimitiveMaterialTrackExtensions::GetMaterialIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieScenePrimitiveMaterialTrackExtensions.h, строка 39 · prototype

```
int32 UMovieScenePrimitiveMaterialTrackExtensions::GetMaterialIndex(UMovieScenePrimitiveMaterialTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515864)

Комментарий исходника

```
Get material index of the element that is animated by the primitive material track.
@param Track The track to use
@return The material index.
```

<a id="sym-516299"></a>

## UMovieScenePrimitiveMaterialTrackExtensions::SetMaterialInfo

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieScenePrimitiveMaterialTrackExtensions.h, строка 47 · prototype

```
UE_API void UMovieScenePrimitiveMaterialTrackExtensions::SetMaterialInfo(UMovieScenePrimitiveMaterialTrack * Track,const FComponentMaterialInfo & MaterialInfo)
```

[Разбор связанной реализации](symbols-0516.md#sym-515865)

Комментарий исходника

```
Set material info of the component that is animated by the material track.
@param Track The track to use
@param MaterialInfo The desired material info to animate.
```

<a id="sym-516300"></a>

## UMovieScenePrimitiveMaterialTrackExtensions::GetMaterialInfo

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieScenePrimitiveMaterialTrackExtensions.h, строка 55 · prototype

```
UE_API FComponentMaterialInfo UMovieScenePrimitiveMaterialTrackExtensions::GetMaterialInfo(UMovieScenePrimitiveMaterialTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515866)

Комментарий исходника

```
Get material info of the component that is animated by the material track.
@param Track The track to use
@return The material info.
```

<a id="sym-516301"></a>

## UMovieScenePropertyTrackExtensions::SetPropertyNameAndPath

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieScenePropertyTrackExtensions.h, строка 33 · prototype

```
UE_API void UMovieScenePropertyTrackExtensions::SetPropertyNameAndPath(UMovieScenePropertyTrack * Track,const FName & InPropertyName,const FString & InPropertyPath)
```

[Разбор связанной реализации](symbols-0516.md#sym-515867)

Комментарий исходника

```
Set this track's property name and path

@param Track        The track to use
@param InPropertyName The property name
@param InPropertyPath The property path
```

<a id="sym-516302"></a>

## UMovieScenePropertyTrackExtensions::GetPropertyName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieScenePropertyTrackExtensions.h, строка 42 · prototype

```
UE_API FName UMovieScenePropertyTrackExtensions::GetPropertyName(UMovieScenePropertyTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515868)

Комментарий исходника

```
Get this track's property name

@param Track        The track to use
@return This track's property name
```

<a id="sym-516303"></a>

## UMovieScenePropertyTrackExtensions::GetPropertyPath

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieScenePropertyTrackExtensions.h, строка 51 · prototype

```
UE_API FString UMovieScenePropertyTrackExtensions::GetPropertyPath(UMovieScenePropertyTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515869)

Комментарий исходника

```
Get this track's property path

@param Track        The track to use
@return This track's property path
```

<a id="sym-516304"></a>

## UMovieScenePropertyTrackExtensions::GetUniqueTrackName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieScenePropertyTrackExtensions.h, строка 60 · prototype

```
UE_API FName UMovieScenePropertyTrackExtensions::GetUniqueTrackName(UMovieScenePropertyTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515870)

Комментарий исходника

```
Get this track's unique name

@param Track        The track to use
@return This track's unique name
```

<a id="sym-516305"></a>

## UMovieScenePropertyTrackExtensions::SetObjectPropertyClass

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieScenePropertyTrackExtensions.h, строка 70 · prototype

```
UE_API void UMovieScenePropertyTrackExtensions::SetObjectPropertyClass(UMovieSceneObjectPropertyTrack * Track,UClass * PropertyClass,bool bInClassProperty=false)
```

[Разбор связанной реализации](symbols-0516.md#sym-515871)

Комментарий исходника

```
Set this object property track's property class

@param Track        The track to use
@param PropertyClass The property class to set
@param bInClassProperty Whether the property class is a class property or not, which determines whether a class property chooser should be used instead of an object property chooser
```

<a id="sym-516306"></a>

## UMovieScenePropertyTrackExtensions::GetObjectPropertyClass

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieScenePropertyTrackExtensions.h, строка 79 · prototype

```
UE_API UClass * UMovieScenePropertyTrackExtensions::GetObjectPropertyClass(UMovieSceneObjectPropertyTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515872)

Комментарий исходника

```
Get this object property track's property class

@param Track        The track to use
@return The property class for this object property track
```

<a id="sym-516307"></a>

## UMovieScenePropertyTrackExtensions::SetByteTrackEnum

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieScenePropertyTrackExtensions.h, строка 88 · prototype

```
UE_API void UMovieScenePropertyTrackExtensions::SetByteTrackEnum(UMovieSceneByteTrack * Track,UEnum * InEnum)
```

[Разбор связанной реализации](symbols-0516.md#sym-515873)

Комментарий исходника

```
Set this byte track's enum

@param Track        The track to use
@param InEnum The enum to set
```

<a id="sym-516308"></a>

## UMovieScenePropertyTrackExtensions::GetByteTrackEnum

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieScenePropertyTrackExtensions.h, строка 97 · prototype

```
UE_API UEnum * UMovieScenePropertyTrackExtensions::GetByteTrackEnum(UMovieSceneByteTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515874)

Комментарий исходника

```
Get this byte track's enum

@param Track        The track to use
@return The enum for this byte track
```

<a id="sym-516309"></a>

## UMovieSceneSectionEasingExtensions::GetEaseInDuration

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionEasingExtensions.h, строка 23 · prototype

```
UE_API int32 UMovieSceneSectionEasingExtensions::GetEaseInDuration(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515875)

Комментарий исходника

```
Get the effective ease-in duration in frames, considering manual override
```

<a id="sym-516310"></a>

## UMovieSceneSectionEasingExtensions::GetEaseOutDuration

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionEasingExtensions.h, строка 27 · prototype

```
UE_API int32 UMovieSceneSectionEasingExtensions::GetEaseOutDuration(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515876)

Комментарий исходника

```
Get the effective ease-out duration in frames, considering manual override
```

<a id="sym-516311"></a>

## UMovieSceneSectionEasingExtensions::SetEaseInDuration

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionEasingExtensions.h, строка 31 · prototype

```
UE_API void UMovieSceneSectionEasingExtensions::SetEaseInDuration(UMovieSceneSection * Section,int32 InDuration)
```

[Разбор связанной реализации](symbols-0516.md#sym-515877)

Комментарий исходника

```
Set manual ease-in duration in frames, enabling the manual override
```

<a id="sym-516312"></a>

## UMovieSceneSectionEasingExtensions::SetEaseOutDuration

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionEasingExtensions.h, строка 35 · prototype

```
UE_API void UMovieSceneSectionEasingExtensions::SetEaseOutDuration(UMovieSceneSection * Section,int32 InDuration)
```

[Разбор связанной реализации](symbols-0516.md#sym-515878)

Комментарий исходника

```
Set manual ease-out duration in frames, enabling the manual override
```

<a id="sym-516313"></a>

## UMovieSceneSectionExtensions::HasStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 36 · prototype

```
UE_API bool UMovieSceneSectionExtensions::HasStartFrame(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515879)

Комментарий исходника

```
Has start frame

@param Section        The section being queried
@return Whether this section has a valid start frame (else infinite)
```

<a id="sym-516314"></a>

## UMovieSceneSectionExtensions::GetStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 45 · prototype

```
UE_API int32 UMovieSceneSectionExtensions::GetStartFrame(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515880)

Комментарий исходника

```
Get start frame. Will throw an exception if section has no start frame, use HasStartFrame to check first.

@param Section        The section within which to get the start frame
@return Start frame of this section
```

<a id="sym-516315"></a>

## UMovieSceneSectionExtensions::GetStartFrameSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 54 · prototype

```
UE_API float UMovieSceneSectionExtensions::GetStartFrameSeconds(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515881)

Комментарий исходника

```
Get start time in seconds. Will throw an exception if section has no start frame, use HasStartFrame to check first.

@param Section        The section within which to get the start time
@return Start time of this section
```

<a id="sym-516316"></a>

## UMovieSceneSectionExtensions::HasEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 63 · prototype

```
UE_API bool UMovieSceneSectionExtensions::HasEndFrame(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515882)

Комментарий исходника

```
Has end frame

@param Section        The section being queried
@return Whether this section has a valid end frame (else infinite)
```

<a id="sym-516317"></a>

## UMovieSceneSectionExtensions::GetEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 72 · prototype

```
UE_API int32 UMovieSceneSectionExtensions::GetEndFrame(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515883)

Комментарий исходника

```
Get end frame. Will throw an exception if section has no end frame, use HasEndFrame to check first.

@param Section        The section within which to get the end frame
@return End frame of this section
```

<a id="sym-516318"></a>

## UMovieSceneSectionExtensions::GetEndFrameSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 81 · prototype

```
UE_API float UMovieSceneSectionExtensions::GetEndFrameSeconds(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515884)

Комментарий исходника

```
Get end time in seconds. Will throw an exception if section has no end frame, use HasEndFrame to check first.

@param Section        The section within which to get the end time
@return End time of this section
```

<a id="sym-516319"></a>

## UMovieSceneSectionExtensions::GetAutoSizeHasStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 90 · prototype

```
UE_API bool UMovieSceneSectionExtensions::GetAutoSizeHasStartFrame(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515885)

Комментарий исходника

```
Checks to see if this section has an AutoSize implementation, and if so, if that implementation has a start frame.

@param Section        The section being queried
@return Whether this section has a valid autosize range, and a valid start frame
```

<a id="sym-516320"></a>

## UMovieSceneSectionExtensions::GetAutoSizeStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 99 · prototype

```
UE_API int32 UMovieSceneSectionExtensions::GetAutoSizeStartFrame(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515886)

Комментарий исходника

```
Get start frame of the AutoSize. Will throw an exception if section has no start frame, use GetAutoSizeHasStartFrame to check first.

@param Section        The section being queried
@return The start frame of the AutoSize data.
```

<a id="sym-516321"></a>

## UMovieSceneSectionExtensions::GetAutoSizeStartFrameSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 108 · prototype

```
UE_API float UMovieSceneSectionExtensions::GetAutoSizeStartFrameSeconds(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515887)

Комментарий исходника

```
Get start time of the AutoSize in seconds. Will throw an exception if section has no start frame, use GetAutoSizeHasStartFrame to check first.

@param Section        The section being queried
@return The start frame of the AutoSize data in seconds.
```

<a id="sym-516322"></a>

## UMovieSceneSectionExtensions::GetAutoSizeHasEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 117 · prototype

```
UE_API bool UMovieSceneSectionExtensions::GetAutoSizeHasEndFrame(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515888)

Комментарий исходника

```
Checks to see if this section has an AutoSize implementation, and if so, if that implementation has a end frame.

@param Section        The section being queried
@return Whether this section has a valid autosize range, and a valid end frame
```

<a id="sym-516323"></a>

## UMovieSceneSectionExtensions::GetAutoSizeEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 126 · prototype

```
UE_API int32 UMovieSceneSectionExtensions::GetAutoSizeEndFrame(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515889)

Комментарий исходника

```
Get end frame of the AutoSize. Will throw an exception if section has no end frame, use GetAutoSizeHasEndFrame to check first.

@param Section        The section being queried
@return The end frame of the AutoSize data.
```

<a id="sym-516324"></a>

## UMovieSceneSectionExtensions::GetAutoSizeEndFrameSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 135 · prototype

```
UE_API float UMovieSceneSectionExtensions::GetAutoSizeEndFrameSeconds(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515890)

Комментарий исходника

```
Get end time of the AutoSize seconds. Will throw an exception if section has no end frame, use GetAutoSizeHasEndFrame to check first.

@param Section        The section being queried
@return The end frame of the AutoSize data in seconds.
```

<a id="sym-516325"></a>

## UMovieSceneSectionExtensions::SetRange

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 145 · prototype

```
UE_API void UMovieSceneSectionExtensions::SetRange(UMovieSceneSection * Section,int32 StartFrame,int32 EndFrame)
```

[Разбор связанной реализации](symbols-0516.md#sym-515891)

Комментарий исходника

```
Set range

@param Section        The section within which to set the range
@param StartFrame The desired start frame for this section
@param EndFrame The desired end frame for this section
```

<a id="sym-516326"></a>

## UMovieSceneSectionExtensions::SetRangeSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 155 · prototype

```
UE_API void UMovieSceneSectionExtensions::SetRangeSeconds(UMovieSceneSection * Section,float StartTime,float EndTime)
```

[Разбор связанной реализации](symbols-0516.md#sym-515892)

Комментарий исходника

```
Set range in seconds

@param Section        The section within which to set the range
@param StartTime The desired start frame for this section
@param EndTime The desired end frame for this section
```

<a id="sym-516327"></a>

## UMovieSceneSectionExtensions::SetStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 164 · prototype

```
UE_API void UMovieSceneSectionExtensions::SetStartFrame(UMovieSceneSection * Section,int32 StartFrame)
```

[Разбор связанной реализации](symbols-0516.md#sym-515893)

Комментарий исходника

```
Set start frame

@param Section        The section within which to set the start frame
@param StartFrame The desired start frame for this section
```

<a id="sym-516328"></a>

## UMovieSceneSectionExtensions::SetStartFrameSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 173 · prototype

```
UE_API void UMovieSceneSectionExtensions::SetStartFrameSeconds(UMovieSceneSection * Section,float StartTime)
```

[Разбор связанной реализации](symbols-0516.md#sym-515894)

Комментарий исходника

```
Set start time in seconds

@param Section        The section within which to set the start time
@param StartTime The desired start time for this section
```

<a id="sym-516329"></a>

## UMovieSceneSectionExtensions::SetStartFrameBounded

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 182 · prototype

```
UE_API void UMovieSceneSectionExtensions::SetStartFrameBounded(UMovieSceneSection * Section,bool bIsBounded)
```

[Разбор связанной реализации](symbols-0516.md#sym-515895)

Комментарий исходника

```
Set start frame bounded

@param Section        The section to set whether the start frame is bounded or not
@param IsBounded The desired bounded state of the start frame
```

<a id="sym-516330"></a>

## UMovieSceneSectionExtensions::SetEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 191 · prototype

```
UE_API void UMovieSceneSectionExtensions::SetEndFrame(UMovieSceneSection * Section,int32 EndFrame)
```

[Разбор связанной реализации](symbols-0516.md#sym-515896)

Комментарий исходника

```
Set end frame

@param Section        The section within which to set the end frame
@param EndFrame The desired start frame for this section
```

<a id="sym-516331"></a>

## UMovieSceneSectionExtensions::SetEndFrameSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 200 · prototype

```
UE_API void UMovieSceneSectionExtensions::SetEndFrameSeconds(UMovieSceneSection * Section,float EndTime)
```

[Разбор связанной реализации](symbols-0516.md#sym-515897)

Комментарий исходника

```
Set end time in seconds

@param Section        The section within which to set the end time
@param EndTime The desired end time for this section
```

<a id="sym-516332"></a>

## UMovieSceneSectionExtensions::SetEndFrameBounded

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 209 · prototype

```
UE_API void UMovieSceneSectionExtensions::SetEndFrameBounded(UMovieSceneSection * Section,bool bIsBounded)
```

[Разбор связанной реализации](symbols-0516.md#sym-515898)

Комментарий исходника

```
Set end frame bounded

@param Section        The section to set whether the end frame is bounded or not
@param IsBounded The desired bounded state of the end frame
```

<a id="sym-516333"></a>

## UMovieSceneSectionExtensions::GetAllChannels

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 220 · prototype

```
UE_API TArray<UMovieSceneScriptingChannel * > UMovieSceneSectionExtensions::GetAllChannels(UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515903)

Комментарий исходника

```
Find all channels that belong to the specified UMovieSceneSection. Some sections have many channels (such as
Transforms containing 9 double channels to represent Translation/Rotation/Scale), and a section may have mixed
channel types.

@param Section       The section to use.
@return An array containing any key channels that match the type specified
```

<a id="sym-516334"></a>

## UMovieSceneSectionExtensions::GetChannelsByType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 231 · prototype

```
UE_API TArray<UMovieSceneScriptingChannel * > UMovieSceneSectionExtensions::GetChannelsByType(UMovieSceneSection * Section,TSubclassOf<UMovieSceneScriptingChannel> ChannelType)
```

[Разбор связанной реализации](symbols-0516.md#sym-515904)

Комментарий исходника

```
Find all channels that belong to the specified UMovieSceneSection that match the specific type. This will filter out any children who do not inherit
from the specified type for you.

@param Section        The section to use.
@param ChannelType	The class type to look for.
@return An array containing any key channels that match the type specified
```

<a id="sym-516335"></a>

## UMovieSceneSectionExtensions::GetChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 243 · prototype

```
UE_API UMovieSceneScriptingChannel * UMovieSceneSectionExtensions::GetChannel(UMovieSceneSection * Section,const FName & ChannelName)
```

[Разбор связанной реализации](symbols-0516.md#sym-515905)

Комментарий исходника

```
Get channel from specified section and channel name

@param Section        The section to use.
@param ChannelName	The name of the channel.
@return The channel if it exists
```

<a id="sym-516336"></a>

## UMovieSceneSectionExtensions::GetParentSequenceFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 255 · prototype

```
UE_API int32 UMovieSceneSectionExtensions::GetParentSequenceFrame(UMovieSceneSubSection * Section,int32 InFrame,UMovieSceneSequence * ParentSequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515907)

Комментарий исходника

```
Get the frame in the space of its parent sequence

@param Section        The section that the InFrame is local to
@param InFrame The desired local frame
@param ParentSequence The parent sequence to traverse from
@return The frame at the parent sequence
```

<a id="sym-516337"></a>

## UMovieSceneSectionExtensions::GetMovieSceneChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 261 · prototype

```
UE_API FMovieSceneChannel * UMovieSceneSectionExtensions::GetMovieSceneChannel(UMovieSceneSection * InSection,const FName & InName)
```

[Разбор связанной реализации](symbols-0516.md#sym-515908)

Комментарий исходника

```
Utility function to get channel from a section and a name
```

<a id="sym-516338"></a>

## UMovieSceneSectionExtensions::SetGetCustomChannelsFunction

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 268 · prototype

```
UE_API FGuid UMovieSceneSectionExtensions::SetGetCustomChannelsFunction(TFunction<bool (UMovieSceneSection * Section,TSubclassOf<UMovieSceneScriptingChannel> ChannelType,TArray<UMovieSceneScriptingChannel * > & OutChannels)> CustommFunc)
```

[Разбор связанной реализации](symbols-0516.md#sym-515901)

Комментарий исходника

```
Function to add a channel type for a section
@param CustommFunc function to get called when asking for custom channels
@return the Guid used to remove it later
```

<a id="sym-516339"></a>

## UMovieSceneSectionExtensions::RemoveGetCustomChannelsFunction

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 274 · prototype

```
UE_API void UMovieSceneSectionExtensions::RemoveGetCustomChannelsFunction(const FGuid & InGuid)
```

[Разбор связанной реализации](symbols-0516.md#sym-515902)

Комментарий исходника

```
Function to remove custom channels function
@param InGuid guid to remove that was returned with SetGetCustomChannelsFunction
```

<a id="sym-516340"></a>

## SetScriptingChannelHandle

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 287 · function

```
void SetScriptingChannelHandle(ScriptingChannelType * ScriptingChannel,FMovieSceneChannelProxy & ChannelProxy,int32 ChannelIndex)
```

AST · строки 287–290

```
289 Записывает в ScriptingChannel->ChannelHandle значение ChannelProxy.MakeHandle<ChannelType>(ChannelIndex)
```

<a id="sym-516341"></a>

## GetScriptingChannelsForChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 293 · function

```
void GetScriptingChannelsForChannel(FMovieSceneChannelProxy & ChannelProxy,TWeakObjectPtr<UMovieSceneSequence> Sequence,TWeakObjectPtr<UMovieSceneSection> Section,TArray<UMovieSceneScriptingChannel * > & OutChannels)
```

AST · строки 293–317

```
295 Объявляет — const FMovieSceneChannelEntry* Entry = ChannelProxy.FindEntry(ChannelType::StaticStruct()->GetFName());
296 Если (Entry)
298   Ветка препроцессора — #if WITH_EDITORONLY_DATA
299     Объявляет — TArrayView<const FMovieSceneChannelMetaData> MetaData = Entry->GetMetaData();
300     Цикл — for (int32 Index = 0; Index < MetaData.Num(); ++Index)
302       Если (MetaData[Index].bEnabled)
304         Объявляет — const FName ChannelName = MetaData[Index].Name;
305         Объявляет — FName UniqueChannelName = MakeUniqueObjectName(GetTransientPackage(), ScriptingChannelType::StaticClass(), ChannelName);
306         Объявляет — ScriptingChannelType* ScriptingChannel = NewObject<ScriptingChannelType>(GetTransientPackage(), UniqueChannelName);
307         Вызывает SetScriptingChannelHandle<ChannelType, ScriptingChannelType>(ScriptingChannel, ChannelProxy, Index)
308         Записывает в ScriptingChannel->OwningSection значение Section
309         Записывает в ScriptingChannel->OwningSequence значение Sequence
310         Записывает в ScriptingChannel->ChannelName значение ChannelName
312         Вызывает OutChannels.Add(ScriptingChannel)
```

<a id="sym-516342"></a>

## GetScriptingChannelForChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSectionExtensions.h, строка 320 · function

```
UMovieSceneScriptingChannel * GetScriptingChannelForChannel(const FMovieSceneChannel * MovieSceneChannel,FMovieSceneChannelProxy & ChannelProxy,const FMovieSceneChannelHandle & ChanneHandle,TWeakObjectPtr<UMovieSceneSequence> Sequence,TWeakObjectPtr<UMovieSceneSection> Section,const FName & ChannelName)
```

AST · строки 320–330

```
322 Объявляет — FName UniqueChannelName = MakeUniqueObjectName(GetTransientPackage(), ScriptingChannelType::StaticClass(), ChannelName);
323 Объявляет — ScriptingChannelType* ScriptingChannel = NewObject<ScriptingChannelType>(GetTransientPackage(), UniqueChannelName);
324 Объявляет — int32 Index = ChannelProxy.FindIndex(ChanneHandle.GetChannelTypeName(), MovieSceneChannel);
325 Вызывает SetScriptingChannelHandle<ChannelType, ScriptingChannelType>(ScriptingChannel, ChannelProxy, Index)
326 Записывает в ScriptingChannel->OwningSection значение Section
327 Записывает в ScriptingChannel->OwningSequence значение Sequence
328 Записывает в ScriptingChannel->ChannelName значение ChannelName
329 Возвращает ScriptingChannel
```

<a id="sym-516343"></a>

## UMovieSceneSequenceExtensions::GetMovieScene

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 40 · prototype

```
UE_API UMovieScene * UMovieSceneSequenceExtensions::GetMovieScene(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515910)

Комментарий исходника

```
Get this sequence's movie scene data

@param Sequence        The sequence to use
@return This sequence's movie scene data object
```

<a id="sym-516344"></a>

## UMovieSceneSequenceExtensions::GetTracks

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 49 · prototype

```
UE_API TArray<UMovieSceneTrack * > UMovieSceneSequenceExtensions::GetTracks(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515911)

Комментарий исходника

```
Get all tracks

@param Sequence        The sequence to use
@return An array containing all tracks in this sequence
```

<a id="sym-516345"></a>

## UMovieSceneSequenceExtensions::FindTracksByType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 59 · prototype

```
UE_API TArray<UMovieSceneTrack * > UMovieSceneSequenceExtensions::FindTracksByType(UMovieSceneSequence * Sequence,TSubclassOf<UMovieSceneTrack> TrackType)
```

[Разбор связанной реализации](symbols-0516.md#sym-515912)

Комментарий исходника

```
Find all tracks of the specified type

@param Sequence        The sequence to use
@param TrackType     A UMovieSceneTrack class type specifying which types of track to return
@return An array containing any tracks that match the type specified
```

<a id="sym-516346"></a>

## UMovieSceneSequenceExtensions::FindTracksByExactType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 69 · prototype

```
UE_API TArray<UMovieSceneTrack * > UMovieSceneSequenceExtensions::FindTracksByExactType(UMovieSceneSequence * Sequence,TSubclassOf<UMovieSceneTrack> TrackType)
```

[Разбор связанной реализации](symbols-0516.md#sym-515913)

Комментарий исходника

```
Find all tracks of the specified type, not allowing sub-classed types

@param Sequence        The sequence to use
@param TrackType     A UMovieSceneTrack class type specifying the exact types of track to return
@return An array containing any tracks that are exactly the same as the type specified
```

<a id="sym-516347"></a>

## UMovieSceneSequenceExtensions::AddTrack

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 79 · prototype

```
UE_API UMovieSceneTrack * UMovieSceneSequenceExtensions::AddTrack(UMovieSceneSequence * Sequence,TSubclassOf<UMovieSceneTrack> TrackType)
```

[Разбор связанной реализации](symbols-0516.md#sym-515914)

Комментарий исходника

```
Add a new track of the specified type

@param Sequence        The sequence to use
@param TrackType     A UMovieSceneTrack class type to create
@return The newly created track, if successful
```

<a id="sym-516348"></a>

## UMovieSceneSequenceExtensions::RemoveTrack

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 89 · prototype

```
UE_API bool UMovieSceneSequenceExtensions::RemoveTrack(UMovieSceneSequence * Sequence,UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515915)

Комментарий исходника

```
Removes a track

@param Sequence        The sequence to use
@param Track           The track to remove
@return Whether the track was successfully removed
```

<a id="sym-516349"></a>

## UMovieSceneSequenceExtensions::GetDisplayRate

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 98 · prototype

```
UE_API FFrameRate UMovieSceneSequenceExtensions::GetDisplayRate(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515916)

Комментарий исходника

```
Gets this sequence's display rate

@param Sequence        The sequence to use
@return The display rate that this sequence is displayed as
```

<a id="sym-516350"></a>

## UMovieSceneSequenceExtensions::SetDisplayRate

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 107 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetDisplayRate(UMovieSceneSequence * Sequence,FFrameRate DisplayRate)
```

[Разбор связанной реализации](symbols-0516.md#sym-515917)

Комментарий исходника

```
Sets this sequence's display rate

@param Sequence        The sequence to use
@param DisplayRate The display rate that this sequence is displayed as
```

<a id="sym-516351"></a>

## UMovieSceneSequenceExtensions::GetTickResolution

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 116 · prototype

```
UE_API FFrameRate UMovieSceneSequenceExtensions::GetTickResolution(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515918)

Комментарий исходника

```
Gets this sequence's tick resolution

@param Sequence        The sequence to use
@return The tick resolution of the sequence, defining the smallest unit of time representable on this sequence
```

<a id="sym-516352"></a>

## UMovieSceneSequenceExtensions::SetTickResolution

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 125 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetTickResolution(UMovieSceneSequence * Sequence,FFrameRate TickResolution)
```

[Разбор связанной реализации](symbols-0516.md#sym-515919)

Комментарий исходника

```
Sets this sequence's tick resolution and migrates frame times

@param Sequence        The sequence to use
@param TickResolution The tick resolution of the sequence, defining the smallest unit of time representable on this sequence
```

<a id="sym-516353"></a>

## UMovieSceneSequenceExtensions::SetTickResolutionDirectly

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 134 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetTickResolutionDirectly(UMovieSceneSequence * Sequence,FFrameRate TickResolution)
```

[Разбор связанной реализации](symbols-0516.md#sym-515920)

Комментарий исходника

```
Sets this sequence's tick resolution directly without migrating frame times

@param Sequence        The sequence to use
@param TickResolution The tick resolution of the sequence, defining the smallest unit of time representable on this sequence
```

<a id="sym-516354"></a>

## UMovieSceneSequenceExtensions::MakeRange

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 145 · prototype

```
UE_API FSequencerScriptingRange UMovieSceneSequenceExtensions::MakeRange(UMovieSceneSequence * Sequence,int32 StartFrame,int32 Duration)
```

[Разбор связанной реализации](symbols-0516.md#sym-515921)

Комментарий исходника

```
Make a new range for this sequence in its display rate

@param Sequence        The sequence within which to find the binding
@param StartFrame      The frame at which to start the range
@param Duration        The length of the range
@return Specified sequencer range
```

<a id="sym-516355"></a>

## UMovieSceneSequenceExtensions::MakeRangeSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 156 · prototype

```
UE_API FSequencerScriptingRange UMovieSceneSequenceExtensions::MakeRangeSeconds(UMovieSceneSequence * Sequence,float StartTime,float Duration)
```

[Разбор связанной реализации](symbols-0516.md#sym-515922)

Комментарий исходника

```
Make a new range for this sequence in seconds

@param Sequence        The sequence within which to find the binding
@param StartTime       The time in seconds at which to start the range
@param Duration        The length of the range in seconds
@return Specified sequencer range
```

<a id="sym-516356"></a>

## UMovieSceneSequenceExtensions::GetPlaybackRange

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 165 · prototype

```
UE_API FSequencerScriptingRange UMovieSceneSequenceExtensions::GetPlaybackRange(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515923)

Комментарий исходника

```
Get playback range of this sequence in display rate resolution

@param Sequence        The sequence within which to get the playback range
@return Playback range of this sequence
```

<a id="sym-516357"></a>

## UMovieSceneSequenceExtensions::GetPlaybackStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 174 · prototype

```
UE_API int32 UMovieSceneSequenceExtensions::GetPlaybackStart(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515924)

Комментарий исходника

```
Get playback start of this sequence in display rate resolution

@param Sequence        The sequence within which to get the playback start
@return Playback start of this sequence
```

<a id="sym-516358"></a>

## UMovieSceneSequenceExtensions::GetPlaybackStartSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 183 · prototype

```
UE_API float UMovieSceneSequenceExtensions::GetPlaybackStartSeconds(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515925)

Комментарий исходника

```
Get playback start of this sequence in seconds

@param Sequence        The sequence within which to get the playback start
@return Playback start of this sequence
```

<a id="sym-516359"></a>

## UMovieSceneSequenceExtensions::GetPlaybackEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 192 · prototype

```
UE_API int32 UMovieSceneSequenceExtensions::GetPlaybackEnd(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515926)

Комментарий исходника

```
Get playback end of this sequence in display rate resolution

@param Sequence        The sequence within which to get the playback end
@return Playback end of this sequence
```

<a id="sym-516360"></a>

## UMovieSceneSequenceExtensions::GetPlaybackEndSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 201 · prototype

```
UE_API float UMovieSceneSequenceExtensions::GetPlaybackEndSeconds(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515927)

Комментарий исходника

```
Get playback end of this sequence in seconds

@param Sequence        The sequence within which to get the playback end
@return Playback end of this sequence
```

<a id="sym-516361"></a>

## UMovieSceneSequenceExtensions::SetPlaybackStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 210 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetPlaybackStart(UMovieSceneSequence * Sequence,int32 StartFrame)
```

[Разбор связанной реализации](symbols-0516.md#sym-515928)

Комментарий исходника

```
Set playback start of this sequence

@param Sequence        The sequence within which to set the playback start
@param StartFrame      The desired start frame for this sequence
```

<a id="sym-516362"></a>

## UMovieSceneSequenceExtensions::SetPlaybackStartSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 219 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetPlaybackStartSeconds(UMovieSceneSequence * Sequence,float StartTime)
```

[Разбор связанной реализации](symbols-0516.md#sym-515929)

Комментарий исходника

```
Set playback start of this sequence in seconds

@param Sequence        The sequence within which to set the playback start
@param StartTime       The desired start time in seconds for this sequence
```

<a id="sym-516363"></a>

## UMovieSceneSequenceExtensions::SetPlaybackEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 228 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetPlaybackEnd(UMovieSceneSequence * Sequence,int32 EndFrame)
```

[Разбор связанной реализации](symbols-0516.md#sym-515930)

Комментарий исходника

```
Set playback end of this sequence

@param Sequence        The sequence within which to set the playback end
@param EndFrame        The desired end frame for this sequence
```

<a id="sym-516364"></a>

## UMovieSceneSequenceExtensions::SetPlaybackEndSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 237 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetPlaybackEndSeconds(UMovieSceneSequence * Sequence,float EndTime)
```

[Разбор связанной реализации](symbols-0516.md#sym-515931)

Комментарий исходника

```
Set playback end of this sequence in seconds

@param Sequence        The sequence within which to set the playback end
@param EndTime         The desired end time in seconds for this sequence
```

<a id="sym-516365"></a>

## UMovieSceneSequenceExtensions::SetViewRangeStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 246 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetViewRangeStart(UMovieSceneSequence * InSequence,double StartTimeInSeconds)
```

[Разбор связанной реализации](symbols-0516.md#sym-515932)

Комментарий исходника

```
Set the sequence view range start in seconds

@param Sequence The sequence within which to set the view range start
@param StartTimeInSeconds The desired view range start time in seconds for this sequence
```

<a id="sym-516366"></a>

## UMovieSceneSequenceExtensions::GetViewRangeStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 255 · prototype

```
UE_API double UMovieSceneSequenceExtensions::GetViewRangeStart(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515933)

Комментарий исходника

```
Get the sequence view range start in seconds

@param Sequence The sequence within which to get the view range start
@return The view range start time in seconds for this sequence
```

<a id="sym-516367"></a>

## UMovieSceneSequenceExtensions::SetViewRangeEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 264 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetViewRangeEnd(UMovieSceneSequence * InSequence,double EndTimeInSeconds)
```

[Разбор связанной реализации](symbols-0516.md#sym-515934)

Комментарий исходника

```
Set the sequence view range end in seconds

@param Sequence The sequence within which to set the view range end
@param StartTimeInSeconds The desired view range end time in seconds for this sequence
```

<a id="sym-516368"></a>

## UMovieSceneSequenceExtensions::GetViewRangeEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 273 · prototype

```
UE_API double UMovieSceneSequenceExtensions::GetViewRangeEnd(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515935)

Комментарий исходника

```
Get the sequence view range end in seconds

@param Sequence The sequence within which to get the view range end
@return The view range end time in seconds for this sequence
```

<a id="sym-516369"></a>

## UMovieSceneSequenceExtensions::SetWorkRangeStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 282 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetWorkRangeStart(UMovieSceneSequence * InSequence,double StartTimeInSeconds)
```

[Разбор связанной реализации](symbols-0516.md#sym-515936)

Комментарий исходника

```
Set the sequence work range start in seconds

@param Sequence The sequence within which to set the work range start
@param StartTimeInSeconds The desired work range start time in seconds for this sequence
```

<a id="sym-516370"></a>

## UMovieSceneSequenceExtensions::GetWorkRangeStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 291 · prototype

```
UE_API double UMovieSceneSequenceExtensions::GetWorkRangeStart(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515937)

Комментарий исходника

```
Get the sequence work range start in seconds

@param Sequence The sequence within which to get the work range start
@return The work range start time in seconds for this sequence
```

<a id="sym-516371"></a>

## UMovieSceneSequenceExtensions::SetWorkRangeEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 300 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetWorkRangeEnd(UMovieSceneSequence * InSequence,double EndTimeInSeconds)
```

[Разбор связанной реализации](symbols-0516.md#sym-515938)

Комментарий исходника

```
Set the sequence work range end in seconds

@param Sequence The sequence within which to set the work range end
@param StartTimeInSeconds The desired work range end time in seconds for this sequence
```

<a id="sym-516372"></a>

## UMovieSceneSequenceExtensions::GetWorkRangeEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 309 · prototype

```
UE_API double UMovieSceneSequenceExtensions::GetWorkRangeEnd(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515939)

Комментарий исходника

```
Get the sequence work range end in seconds

@param Sequence The sequence within which to get the work range end
@return The work range end time in seconds for this sequence
```

<a id="sym-516373"></a>

## UMovieSceneSequenceExtensions::SetEvaluationType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 318 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetEvaluationType(UMovieSceneSequence * InSequence,EMovieSceneEvaluationType InEvaluationType)
```

[Разбор связанной реализации](symbols-0516.md#sym-515940)

Комментарий исходника

```
Set the evaluation type for this sequence

@param Sequence The sequence within which to set the evaluation type
@param InEvaluationType The evaluation type to set for this sequence
```

<a id="sym-516374"></a>

## UMovieSceneSequenceExtensions::GetEvaluationType

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 327 · prototype

```
UE_API EMovieSceneEvaluationType UMovieSceneSequenceExtensions::GetEvaluationType(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515941)

Комментарий исходника

```
Get the evaluation type for this sequence

@param Sequence The sequence within which to get the evaluation type
@return The evaluation type for this sequence
```

<a id="sym-516375"></a>

## UMovieSceneSequenceExtensions::SetClockSource

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 336 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetClockSource(UMovieSceneSequence * InSequence,EUpdateClockSource InClockSource)
```

[Разбор связанной реализации](symbols-0516.md#sym-515942)

Комментарий исходника

```
Set the clock source for this sequence

@param Sequence The sequence within which to set the clock source
@param InClockSource The clock source to set for this sequence
```

<a id="sym-516376"></a>

## UMovieSceneSequenceExtensions::GetClockSource

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 345 · prototype

```
UE_API EUpdateClockSource UMovieSceneSequenceExtensions::GetClockSource(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515943)

Комментарий исходника

```
Get the clock source for this sequence

@param Sequence The sequence within which to get the clock source
@return The clock source for this sequence
```

<a id="sym-516377"></a>

## UMovieSceneSequenceExtensions::GetCustomClock

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 354 · prototype

```
UE_API UMovieSceneClock * UMovieSceneSequenceExtensions::GetCustomClock(UMovieSceneSequence * InSequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515944)

Комментарий исходника

```
Get the custom clock for this sequence

@param Sequence The Sequence within which to get the custom clock
@return The MovieSceneClock for this sequence
```

<a id="sym-516378"></a>

## UMovieSceneSequenceExtensions::FindBindingByName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 364 · prototype

```
UE_API FMovieSceneBindingProxy UMovieSceneSequenceExtensions::FindBindingByName(UMovieSceneSequence * Sequence,FString Name)
```

[Разбор связанной реализации](symbols-0516.md#sym-515945)

Комментарий исходника

```
Attempt to locate a binding in this sequence by its name

@param Sequence        The sequence within which to find the binding
@param Name            The display name of the binding to look up
@return A unique identifier for the binding, or invalid
```

<a id="sym-516379"></a>

## UMovieSceneSequenceExtensions::FindBindingById

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 374 · prototype

```
UE_API FMovieSceneBindingProxy UMovieSceneSequenceExtensions::FindBindingById(UMovieSceneSequence * Sequence,FGuid BindingId)
```

[Разбор связанной реализации](symbols-0516.md#sym-515946)

Комментарий исходника

```
Attempt to locate a binding in this sequence by its Id

@param Sequence        The sequence within which to find the binding
@param BindingId       The binding Id to look up
@return A unique identifier for the binding, or invalid
```

<a id="sym-516380"></a>

## UMovieSceneSequenceExtensions::GetBindings

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 383 · prototype

```
UE_API TArray<FMovieSceneBindingProxy> UMovieSceneSequenceExtensions::GetBindings(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515947)

Комментарий исходника

```
Get all the bindings in this sequence

@param Sequence        The sequence to get bindings for
@return An array of unique identifiers for all the bindings in this sequence
```

<a id="sym-516381"></a>

## UMovieSceneSequenceExtensions::GetSpawnables

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 392 · prototype

```
UE_API TArray<FMovieSceneBindingProxy> UMovieSceneSequenceExtensions::GetSpawnables(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515948)

Комментарий исходника

```
Get all the spawnables in this sequence. For Level Sequences, this includes bindings with binding type UMovieSceneSpawnableActorBinding.

@param Sequence        The sequence to get spawnables for
@return Spawnables in this sequence
```

<a id="sym-516382"></a>

## UMovieSceneSequenceExtensions::GetPossessables

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 401 · prototype

```
UE_API TArray<FMovieSceneBindingProxy> UMovieSceneSequenceExtensions::GetPossessables(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515949)

Комментарий исходника

```
Get all the possessables in this sequence. It is understood for the purpose of this function that this means the bindings are not custom.

@param Sequence        The sequence to get possessables for
@return Possessables in this sequence
```

<a id="sym-516383"></a>

## UMovieSceneSequenceExtensions::AddPossessable

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 411 · prototype

```
UE_API FMovieSceneBindingProxy UMovieSceneSequenceExtensions::AddPossessable(UMovieSceneSequence * Sequence,UObject * ObjectToPossess)
```

[Разбор связанной реализации](symbols-0516.md#sym-515950)

Комментарий исходника

```
Add a new binding to this sequence that will possess the specified object

@param Sequence        The sequence to add a possessable to
@param ObjectToPossess The object that this sequence should possess when evaluating
@return A unique identifier for the new binding
```

<a id="sym-516384"></a>

## UMovieSceneSequenceExtensions::AddSpawnableFromInstance

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 423 · prototype

```
FMovieSceneBindingProxy UMovieSceneSequenceExtensions::AddSpawnableFromInstance(UMovieSceneSequence * Sequence,UObject * ObjectToSpawn)
```

[Разбор связанной реализации](symbols-0516.md#sym-515951)

Комментарий исходника

```
Add a new binding to this sequence that will spawn the specified object.
For level sequences this will make a custom binding of type UMovieSceneSpawnableActorBinding.

@param Sequence        The sequence to add to
@param ObjectToSpawn   An object instance to use as a template for spawning
@return A unique identifier for the new binding
```

<a id="sym-516385"></a>

## UMovieSceneSequenceExtensions::AddSpawnableFromClass

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 435 · prototype

```
FMovieSceneBindingProxy UMovieSceneSequenceExtensions::AddSpawnableFromClass(UMovieSceneSequence * Sequence,UClass * ClassToSpawn)
```

[Разбор связанной реализации](symbols-0516.md#sym-515952)

Комментарий исходника

```
Add a new binding to this sequence that will spawn the specified object
For level sequences this will make a custom binding of type UMovieSceneSpawnableActorBinding.

@param Sequence        The sequence to add to
@param ClassToSpawn    A class or blueprint type to spawn for this binding
@return A unique identifier for the new binding
```

<a id="sym-516386"></a>

## UMovieSceneSequenceExtensions::LocateBoundObjects

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 446 · prototype

```
UE_API TArray<UObject * > UMovieSceneSequenceExtensions::LocateBoundObjects(UMovieSceneSequence * Sequence,const FMovieSceneBindingProxy & InBinding,UObject * Context)
```

[Разбор связанной реализации](symbols-0516.md#sym-515953)

Комментарий исходника

```
Locate all the objects that correspond to the specified object ID, using the specified context

@param Sequence   The sequence to locate bound objects for
@param InBinding  The object binding
@param Context    Optional context to use to find the required object
@return An array of all bound objects
```

<a id="sym-516387"></a>

## UMovieSceneSequenceExtensions::GetBindingID

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 457 · prototype

```
UE_API FMovieSceneObjectBindingID UMovieSceneSequenceExtensions::GetBindingID(UMovieSceneSequence * Sequence,const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515954)

Комментарий исходника

```
Get the binding ID for a binding within a sequence.
@note: The resulting binding is only valid when applied to properties within the same sequence as this binding. Use GetPortableBindingID for bindings which live in different sub-sequences.

@param Binding The binding proxy to generate the binding id from
@return The binding's id
```

<a id="sym-516388"></a>

## UMovieSceneSequenceExtensions::GetPortableBindingID

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 471 · prototype

```
UE_API FMovieSceneObjectBindingID UMovieSceneSequenceExtensions::GetPortableBindingID(UMovieSceneSequence * RootSequence,UMovieSceneSequence * DestinationSequence,const FMovieSceneBindingProxy & InBinding)
```

[Разбор связанной реализации](symbols-0516.md#sym-515955)

Комментарий исходника

```
Get a portable binding ID for a binding that resides in a different sequence to the one where this binding will be resolved.
@note: This function must be used over GetBindingID when the target binding resides in different shots or sub-sequences.
@note: Only unique instances of sequences within a root sequences are supported

@param RootSequence The root sequence that contains both the destination sequence (that will resolve the binding ID) and the target sequence that contains the actual binding
@param DestinationSequence The sequence that will own or resolve the resulting binding ID. For example, if the binding ID will be applied to a camera cut section pass the sequence that contains the camera cut track to this parameter.
@param Binding The target binding to create the ID from
@return The binding's id
```

<a id="sym-516389"></a>

## UMovieSceneSequenceExtensions::ResolveBindingID

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 481 · prototype

```
UE_API FMovieSceneBindingProxy UMovieSceneSequenceExtensions::ResolveBindingID(UMovieSceneSequence * RootSequence,FMovieSceneObjectBindingID InObjectBindingID)
```

[Разбор связанной реализации](symbols-0516.md#sym-515956)

Комментарий исходника

```
Make a binding for the given binding ID

@param RootSequence  The root sequence that contains the sequence
@param ObjectBindingID The object binding id that has the guid and the sequence id
@return The new binding proxy
```

<a id="sym-516390"></a>

## UMovieSceneSequenceExtensions::GetRootFoldersInSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 491 · prototype

```
UE_API TArray<UMovieSceneFolder * > UMovieSceneSequenceExtensions::GetRootFoldersInSequence(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515957)

Комментарий исходника

```
Get the root folders in the provided sequence

@param Sequence	The sequence to retrieve folders from
@return The folders contained within the given sequence
```

<a id="sym-516391"></a>

## UMovieSceneSequenceExtensions::AddRootFolderToSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 501 · prototype

```
UE_API UMovieSceneFolder * UMovieSceneSequenceExtensions::AddRootFolderToSequence(UMovieSceneSequence * Sequence,FString NewFolderName)
```

[Разбор связанной реализации](symbols-0516.md#sym-515958)

Комментарий исходника

```
Add a root folder to the given sequence

@param Sequence			The sequence to add a folder to
@param NewFolderName		The name to give the added folder
@return The newly created folder
```

<a id="sym-516392"></a>

## UMovieSceneSequenceExtensions::RemoveRootFolderFromSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 510 · prototype

```
UE_API void UMovieSceneSequenceExtensions::RemoveRootFolderFromSequence(UMovieSceneSequence * Sequence,UMovieSceneFolder * Folder)
```

[Разбор связанной реализации](symbols-0516.md#sym-515959)

Комментарий исходника

```
Remove a root folder from the given sequence. Will throw an exception if the specified folder is not valid or not a root folder.

@param Sequence			The sequence That the folder belongs to
@param Folder			The folder to remove
```

<a id="sym-516393"></a>

## UMovieSceneSequenceExtensions::FilterTracks

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 522 · prototype

```
UE_API TArray<UMovieSceneTrack * > UMovieSceneSequenceExtensions::FilterTracks(TArrayView<UMovieSceneTrack * const> InTracks,UClass * DesiredClass,bool bExactMatch)
```

[Разбор связанной реализации](symbols-0516.md#sym-515909)

Комментарий исходника

```
Filter the specified array of tracks by class, optionally only matching exact classes

@param InTracks       The array of tracks to filter
@param DesiredClass   The class to match against
@param bExactMatch    Whether to match sub classes or not
@return A filtered array of tracks
```

<a id="sym-516394"></a>

## UMovieSceneSequenceExtensions::GetMarkedFramesFromSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 532 · prototype

```
UE_API TArray<FMovieSceneMarkedFrame> UMovieSceneSequenceExtensions::GetMarkedFramesFromSequence(UMovieSceneSequence * Sequence,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0516.md#sym-515960)

Комментарий исходника

```
Get the marked frames for this sequence

@return Return the user marked frames
```

<a id="sym-516395"></a>

## UMovieSceneSequenceExtensions::GetMarkedFrames

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 536 · function

```
TArray<FMovieSceneMarkedFrame> UMovieSceneSequenceExtensions::GetMarkedFrames(UMovieSceneSequence * Sequence)
```

Возвращает результат GetMarkedFramesFromSequence с аргументами Sequence, EMovieSceneTimeUnit::TickResolution. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–536

```
536 Возвращает GetMarkedFramesFromSequence(Sequence, EMovieSceneTimeUnit::TickResolution)
```

<a id="sym-516396"></a>

## UMovieSceneSequenceExtensions::AddMarkedFrameToSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 546 · prototype

```
UE_API int32 UMovieSceneSequenceExtensions::AddMarkedFrameToSequence(UMovieSceneSequence * Sequence,const FMovieSceneMarkedFrame & InMarkedFrame,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0516.md#sym-515961)

Комментарий исходника

```
Add a given user marked frame.
A unique label will be generated if the marked frame label is empty

@InMarkedFrame The given user marked frame to add
@return The index to the newly added marked frame
```

<a id="sym-516397"></a>

## UMovieSceneSequenceExtensions::AddMarkedFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 550 · function

```
int32 UMovieSceneSequenceExtensions::AddMarkedFrame(UMovieSceneSequence * Sequence,const FMovieSceneMarkedFrame & InMarkedFrame)
```

Возвращает результат AddMarkedFrameToSequence с аргументами Sequence, InMarkedFrame, EMovieSceneTimeUnit::TickResolution. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 550–550

```
550 Возвращает AddMarkedFrameToSequence(Sequence, InMarkedFrame, EMovieSceneTimeUnit::TickResolution)
```

<a id="sym-516398"></a>

## UMovieSceneSequenceExtensions::SetMarkedFrameInSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 559 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetMarkedFrameInSequence(UMovieSceneSequence * Sequence,int32 InMarkIndex,FFrameNumber InFrameNumber,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0516.md#sym-515962)

Комментарий исходника

```
Sets the frame number for the given marked frame index. Does not maintain sort. Call SortMarkedFrames

@InMarkIndex The given user marked frame index to edit
@InFrameNumber The frame number to set
```

<a id="sym-516399"></a>

## UMovieSceneSequenceExtensions::SetMarkedFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 563 · function

```
void UMovieSceneSequenceExtensions::SetMarkedFrame(UMovieSceneSequence * Sequence,int32 InMarkIndex,FFrameNumber InFrameNumber)
```

Передаёт управление SetMarkedFrameInSequence с аргументами Sequence, InMarkIndex, InFrameNumber, EMovieSceneTimeUnit::TickResolution. Сам вызов записан как отдельная инструкция.

AST · строки 563–563

```
563 Вызывает SetMarkedFrameInSequence(Sequence, InMarkIndex, InFrameNumber, EMovieSceneTimeUnit::TickResolution)
```

<a id="sym-516400"></a>

## UMovieSceneSequenceExtensions::DeleteMarkedFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 571 · prototype

```
UE_API void UMovieSceneSequenceExtensions::DeleteMarkedFrame(UMovieSceneSequence * Sequence,int32 DeleteIndex)
```

[Разбор связанной реализации](symbols-0516.md#sym-515963)

Комментарий исходника

```
Delete the user marked frame by index.

@DeleteIndex The index to the user marked frame to delete
```

<a id="sym-516401"></a>

## UMovieSceneSequenceExtensions::DeleteMarkedFrames

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 577 · prototype

```
UE_API void UMovieSceneSequenceExtensions::DeleteMarkedFrames(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515964)

Комментарий исходника

```
Delete all user marked frames
```

<a id="sym-516402"></a>

## UMovieSceneSequenceExtensions::SortMarkedFrames

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 583 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SortMarkedFrames(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515965)

Комментарий исходника

```
Sort the marked frames in chronological order
```

<a id="sym-516403"></a>

## UMovieSceneSequenceExtensions::FindMarkedFrameByLabel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 591 · prototype

```
UE_API int32 UMovieSceneSequenceExtensions::FindMarkedFrameByLabel(UMovieSceneSequence * Sequence,const FString & InLabel)
```

[Разбор связанной реализации](symbols-0516.md#sym-515966)

Комментарий исходника

```
Find the user marked frame by label

@InLabel The label to the user marked frame to find
```

<a id="sym-516404"></a>

## UMovieSceneSequenceExtensions::FindMarkedFrameByFrameNumberInSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 599 · prototype

```
UE_API int32 UMovieSceneSequenceExtensions::FindMarkedFrameByFrameNumberInSequence(UMovieSceneSequence * Sequence,FFrameNumber InFrameNumber,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0516.md#sym-515967)

Комментарий исходника

```
Find the user marked frame by frame number

@InFrameNumber The frame number of the user marked frame to find
```

<a id="sym-516405"></a>

## UMovieSceneSequenceExtensions::FindMarkedFrameByFrameNumber

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 603 · function

```
int32 UMovieSceneSequenceExtensions::FindMarkedFrameByFrameNumber(UMovieSceneSequence * Sequence,FFrameNumber InFrameNumber)
```

Возвращает результат FindMarkedFrameByFrameNumberInSequence с аргументами Sequence, InFrameNumber, EMovieSceneTimeUnit::TickResolution. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 603–603

```
603 Возвращает FindMarkedFrameByFrameNumberInSequence(Sequence, InFrameNumber, EMovieSceneTimeUnit::TickResolution)
```

<a id="sym-516406"></a>

## UMovieSceneSequenceExtensions::FindNextMarkedFrameInSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 612 · prototype

```
UE_API int32 UMovieSceneSequenceExtensions::FindNextMarkedFrameInSequence(UMovieSceneSequence * Sequence,FFrameNumber InFrameNumber,bool bForward,EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate)
```

[Разбор связанной реализации](symbols-0516.md#sym-515968)

Комментарий исходника

```
Find the next/previous user marked frame from the given frame number

@InFrameNumber The frame number to find the next/previous user marked frame from
@bForward Find forward from the given frame number.
```

<a id="sym-516407"></a>

## UMovieSceneSequenceExtensions::FindNextMarkedFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 616 · function

```
int32 UMovieSceneSequenceExtensions::FindNextMarkedFrame(UMovieSceneSequence * Sequence,FFrameNumber InFrameNumber,bool bForward)
```

Возвращает результат FindNextMarkedFrameInSequence с аргументами Sequence, InFrameNumber, bForward, EMovieSceneTimeUnit::TickResolution. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 616–616

```
616 Возвращает FindNextMarkedFrameInSequence(Sequence, InFrameNumber, bForward, EMovieSceneTimeUnit::TickResolution)
```

<a id="sym-516408"></a>

## UMovieSceneSequenceExtensions::SetReadOnly

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 624 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetReadOnly(UMovieSceneSequence * Sequence,bool bInReadOnly)
```

[Разбор связанной реализации](symbols-0516.md#sym-515969)

Комментарий исходника

```
Set read only

@bInReadOnly Whether the movie scene should be read only or not
```

<a id="sym-516409"></a>

## UMovieSceneSequenceExtensions::IsReadOnly

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 632 · prototype

```
UE_API bool UMovieSceneSequenceExtensions::IsReadOnly(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515970)

Комментарий исходника

```
Is read only

@return Whether the movie scene is read only or not
```

<a id="sym-516410"></a>

## UMovieSceneSequenceExtensions::SetPlaybackRangeLocked

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 640 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetPlaybackRangeLocked(UMovieSceneSequence * Sequence,bool bInLocked)
```

[Разбор связанной реализации](symbols-0516.md#sym-515971)

Комментарий исходника

```
Set playback range locked

@bInLocked Whether the movie scene playback range should be locked
```

<a id="sym-516411"></a>

## UMovieSceneSequenceExtensions::IsPlaybackRangeLocked

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 648 · prototype

```
UE_API bool UMovieSceneSequenceExtensions::IsPlaybackRangeLocked(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515972)

Комментарий исходника

```
Is playback ranged locked

@return Whether the movie scene playback range is locked
```

<a id="sym-516412"></a>

## UMovieSceneSequenceExtensions::SetMarkedFramesLocked

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 656 · prototype

```
UE_API void UMovieSceneSequenceExtensions::SetMarkedFramesLocked(UMovieSceneSequence * Sequence,bool bInLocked)
```

[Разбор связанной реализации](symbols-0516.md#sym-515973)

Комментарий исходника

```
Set marked frames locked

@bInLocked Whether the movie scene marked frames should be locked
```

<a id="sym-516413"></a>

## UMovieSceneSequenceExtensions::AreMarkedFramesLocked

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneSequenceExtensions.h, строка 664 · prototype

```
UE_API bool UMovieSceneSequenceExtensions::AreMarkedFramesLocked(UMovieSceneSequence * Sequence)
```

[Разбор связанной реализации](symbols-0516.md#sym-515974)

Комментарий исходника

```
Are marked frames locked

@return Whether the movie scene marked frames are locked
```

<a id="sym-516414"></a>

## UMovieSceneTimeWarpExtensions::Conv_TimeWarpVariantToPlayRate

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTimeWarpExtensions.h, строка 26 · prototype

```
UE_API double UMovieSceneTimeWarpExtensions::Conv_TimeWarpVariantToPlayRate(const FMovieSceneTimeWarpVariant & TimeWarp)
```

[Разбор связанной реализации](symbols-0516.md#sym-515975)

Комментарий исходника

```
Converts a timewarp variant struct to a constant play rate
```

<a id="sym-516415"></a>

## UMovieSceneTimeWarpExtensions::Conv_PlayRateToTimeWarpVariant

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTimeWarpExtensions.h, строка 32 · prototype

```
UE_API FMovieSceneTimeWarpVariant UMovieSceneTimeWarpExtensions::Conv_PlayRateToTimeWarpVariant(double ConstantPlayRate)
```

[Разбор связанной реализации](symbols-0516.md#sym-515976)

Комментарий исходника

```
Converts a constant playrate to a timewarp variant
```

<a id="sym-516416"></a>

## UMovieSceneTimeWarpExtensions::ToFixedPlayRate

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTimeWarpExtensions.h, строка 38 · prototype

```
UE_API double UMovieSceneTimeWarpExtensions::ToFixedPlayRate(const FMovieSceneTimeWarpVariant & TimeWarp)
```

[Разбор связанной реализации](symbols-0516.md#sym-515977)

Комментарий исходника

```
Retrieve this timewarp's constant play rate. Will throw an error if the timewarp is not a constant play rate.
```

<a id="sym-516417"></a>

## UMovieSceneTimeWarpExtensions::SetFixedPlayRate

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTimeWarpExtensions.h, строка 44 · prototype

```
UE_API void UMovieSceneTimeWarpExtensions::SetFixedPlayRate(FMovieSceneTimeWarpVariant & TimeWarp,double FixedPlayRate)
```

[Разбор связанной реализации](symbols-0516.md#sym-515978)

Комментарий исходника

```
Assign a constant playrate to this timewarp, overwriting any existing timewarp implementation.
```

<a id="sym-516418"></a>

## UMovieSceneTimeWarpExtensions::BreakTimeWarp

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTimeWarpExtensions.h, строка 49 · prototype

```
UE_API void UMovieSceneTimeWarpExtensions::BreakTimeWarp(const FMovieSceneTimeWarpVariant & TimeWarp,double & FixedPlayRate)
```

[Разбор связанной реализации](symbols-0516.md#sym-515979)

<a id="sym-516419"></a>

## UMovieSceneTimeWarpExtensions::MakeTimeWarp

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTimeWarpExtensions.h, строка 52 · prototype

```
UE_API FMovieSceneTimeWarpVariant UMovieSceneTimeWarpExtensions::MakeTimeWarp(double FixedPlayRate)
```

[Разбор связанной реализации](symbols-0516.md#sym-515980)

<a id="sym-516420"></a>

## UMovieSceneTrackExtensions::SetDisplayName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTrackExtensions.h, строка 33 · prototype

```
UE_API void UMovieSceneTrackExtensions::SetDisplayName(UMovieSceneTrack * Track,const FText & InName)
```

[Разбор связанной реализации](symbols-0516.md#sym-515981)

Комментарий исходника

```
Set this track's display name

@param Track        The track to use
@param InName The name for this track
```

<a id="sym-516421"></a>

## UMovieSceneTrackExtensions::GetDisplayName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTrackExtensions.h, строка 42 · prototype

```
UE_API FText UMovieSceneTrackExtensions::GetDisplayName(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515982)

Комментарий исходника

```
Get this track's display name

@param Track        The track to use
@return This track's display name
```

<a id="sym-516422"></a>

## UMovieSceneTrackExtensions::SetTrackRowDisplayName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTrackExtensions.h, строка 52 · prototype

```
UE_API void UMovieSceneTrackExtensions::SetTrackRowDisplayName(UMovieSceneTrack * Track,const FText & InName,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0516.md#sym-515983)

Комментарий исходника

```
Set this track row's display name

@param Track        The track to use
@param InName The name for this track
@param RowIndex The row index for the track
```

<a id="sym-516423"></a>

## UMovieSceneTrackExtensions::GetTrackRowDisplayName

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTrackExtensions.h, строка 63 · prototype

```
UE_API FText UMovieSceneTrackExtensions::GetTrackRowDisplayName(UMovieSceneTrack * Track,int32 RowIndex)
```

[Разбор связанной реализации](symbols-0516.md#sym-515984)

Комментарий исходника

```
Get this track row's display name

@param Track        The track to use
@param RowIndex The row index for the track
@return This track's display name
```

<a id="sym-516424"></a>

## UMovieSceneTrackExtensions::AddSection

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTrackExtensions.h, строка 72 · prototype

```
UE_API UMovieSceneSection * UMovieSceneTrackExtensions::AddSection(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515985)

Комментарий исходника

```
Add a new section to this track

@param Track        The track to use
@return The newly create section if successful
```

<a id="sym-516425"></a>

## UMovieSceneTrackExtensions::GetSections

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTrackExtensions.h, строка 81 · prototype

```
UE_API TArray<UMovieSceneSection * > UMovieSceneTrackExtensions::GetSections(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515986)

Комментарий исходника

```
Access all this track's sections

@param Track        The track to use
@return An array of this track's sections
```

<a id="sym-516426"></a>

## UMovieSceneTrackExtensions::RemoveSection

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTrackExtensions.h, строка 90 · prototype

```
UE_API void UMovieSceneTrackExtensions::RemoveSection(UMovieSceneTrack * Track,UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515987)

Комментарий исходника

```
Remove the specified section

@param Track        The track to remove the section from, if present
@param Section      The section to remove
```

<a id="sym-516427"></a>

## UMovieSceneTrackExtensions::GetSortingOrder

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTrackExtensions.h, строка 99 · prototype

```
UE_API int32 UMovieSceneTrackExtensions::GetSortingOrder(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515988)

Комментарий исходника

```
Get the sorting order for this track

@param Track        The track to get the sorting order from
@return The sorting order of the requested track
```

<a id="sym-516428"></a>

## UMovieSceneTrackExtensions::SetSortingOrder

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTrackExtensions.h, строка 108 · prototype

```
UE_API void UMovieSceneTrackExtensions::SetSortingOrder(UMovieSceneTrack * Track,int32 SortingOrder)
```

[Разбор связанной реализации](symbols-0516.md#sym-515989)

Комментарий исходника

```
Set the sorting order for this track

@param Track        The track to get the sorting order from
@param SortingOrder The sorting order to set
```

<a id="sym-516429"></a>

## UMovieSceneTrackExtensions::GetColorTint

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTrackExtensions.h, строка 117 · prototype

```
UE_API FColor UMovieSceneTrackExtensions::GetColorTint(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515990)

Комментарий исходника

```
Get the color tint for this track

@param Track        The track to get the color tint from
@return The color tint of the requested track
```

<a id="sym-516430"></a>

## UMovieSceneTrackExtensions::SetColorTint

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTrackExtensions.h, строка 126 · prototype

```
UE_API void UMovieSceneTrackExtensions::SetColorTint(UMovieSceneTrack * Track,const FColor & ColorTint)
```

[Разбор связанной реализации](symbols-0516.md#sym-515991)

Комментарий исходника

```
Set the color tint for this track

@param Track        The track to set the color tint for
@param ColorTint The color tint to set
```

<a id="sym-516431"></a>

## UMovieSceneTrackExtensions::GetSectionToKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTrackExtensions.h, строка 135 · prototype

```
UE_API UMovieSceneSection * UMovieSceneTrackExtensions::GetSectionToKey(UMovieSceneTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515992)

Комментарий исходника

```
Get the section to key for this track

@param Track        The track to get the section to key for
@return The section to key for the requested track
```

<a id="sym-516432"></a>

## UMovieSceneTrackExtensions::SetSectionToKey

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneTrackExtensions.h, строка 146 · prototype

```
UE_API void UMovieSceneTrackExtensions::SetSectionToKey(UMovieSceneTrack * Track,UMovieSceneSection * Section)
```

[Разбор связанной реализации](symbols-0516.md#sym-515993)

Комментарий исходника

```
Set the section to key for this track. When properties for this section are modified externally, 
this section will receive those modifications and act accordingly (add/update keys). This is 
especially useful when there are multiple overlapping sections.

@param Track        The track to set the section to key for
@param Section      The section to key for this track
```

<a id="sym-516433"></a>

## UMovieSceneFloatVectorTrackExtensions::SetNumChannelsUsed

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneVectorTrackExtensions.h, строка 31 · prototype

```
UE_API void UMovieSceneFloatVectorTrackExtensions::SetNumChannelsUsed(UMovieSceneFloatVectorTrack * Track,int32 InNumChannelsUsed)
```

[Разбор связанной реализации](symbols-0516.md#sym-515994)

Комментарий исходника

```
Set the number of channels used for this track

@param Track        The track to set
@param InNumChannelsUsed The number of channels to use for this track
```

<a id="sym-516434"></a>

## UMovieSceneFloatVectorTrackExtensions::GetNumChannelsUsed

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneVectorTrackExtensions.h, строка 40 · prototype

```
UE_API int32 UMovieSceneFloatVectorTrackExtensions::GetNumChannelsUsed(UMovieSceneFloatVectorTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515995)

Комментарий исходника

```
Get the number of channels used for this track

@param Track        The track to query for the number of channels used
@return The number of channels used for this track
```

<a id="sym-516435"></a>

## UMovieSceneDoubleVectorTrackExtensions::SetNumChannelsUsed

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneVectorTrackExtensions.h, строка 60 · prototype

```
UE_API void UMovieSceneDoubleVectorTrackExtensions::SetNumChannelsUsed(UMovieSceneDoubleVectorTrack * Track,int32 InNumChannelsUsed)
```

[Разбор связанной реализации](symbols-0516.md#sym-515996)

Комментарий исходника

```
Set the number of channels used for this track

@param Track        The track to set
@param InNumChannelsUsed The number of channels to use for this track
```

<a id="sym-516436"></a>

## UMovieSceneDoubleVectorTrackExtensions::GetNumChannelsUsed

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/MovieSceneVectorTrackExtensions.h, строка 69 · prototype

```
UE_API int32 UMovieSceneDoubleVectorTrackExtensions::GetNumChannelsUsed(UMovieSceneDoubleVectorTrack * Track)
```

[Разбор связанной реализации](symbols-0516.md#sym-515997)

Комментарий исходника

```
Get the number of channels used for this track

@param Track        The track to query for the number of channels used
@return The number of channels used for this track
```

<a id="sym-516437"></a>

## USequencerScriptingRangeExtensions::HasStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/SequencerScriptingRangeExtensions.h, строка 27 · prototype

```
UE_API bool USequencerScriptingRangeExtensions::HasStart(const FSequencerScriptingRange & Range)
```

[Разбор связанной реализации](symbols-0516.md#sym-515998)

Комментарий исходника

```
Check whether this range has a start

@param Range       The range to check
```

<a id="sym-516438"></a>

## USequencerScriptingRangeExtensions::HasEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/SequencerScriptingRangeExtensions.h, строка 35 · prototype

```
UE_API bool USequencerScriptingRangeExtensions::HasEnd(const FSequencerScriptingRange & Range)
```

[Разбор связанной реализации](symbols-0516.md#sym-515999)

Комментарий исходника

```
Check whether this range has an end

@param Range       The range to check
```

<a id="sym-516439"></a>

## USequencerScriptingRangeExtensions::RemoveStart

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/SequencerScriptingRangeExtensions.h, строка 43 · prototype

```
UE_API void USequencerScriptingRangeExtensions::RemoveStart(FSequencerScriptingRange & Range)
```

[Разбор связанной реализации](symbols-0516.md#sym-516000)

Комментарий исходника

```
Remove the start from this range, making it infinite

@param Range       The range to remove the start from
```

<a id="sym-516440"></a>

## USequencerScriptingRangeExtensions::RemoveEnd

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/SequencerScriptingRangeExtensions.h, строка 51 · prototype

```
UE_API void USequencerScriptingRangeExtensions::RemoveEnd(FSequencerScriptingRange & Range)
```

[Разбор связанной реализации](symbols-0517.md#sym-516001)

Комментарий исходника

```
Remove the end from this range, making it infinite

@param Range       The range to remove the end from
```

<a id="sym-516441"></a>

## USequencerScriptingRangeExtensions::GetStartSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/SequencerScriptingRangeExtensions.h, строка 59 · prototype

```
UE_API float USequencerScriptingRangeExtensions::GetStartSeconds(const FSequencerScriptingRange & Range)
```

[Разбор связанной реализации](symbols-0517.md#sym-516002)

Комментарий исходника

```
Get the starting time for the specified range in seconds, if it has one. Defined as the first valid time that is inside the range.

@param Range       The range to get the start from
```

<a id="sym-516442"></a>

## USequencerScriptingRangeExtensions::GetEndSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/SequencerScriptingRangeExtensions.h, строка 67 · prototype

```
UE_API float USequencerScriptingRangeExtensions::GetEndSeconds(const FSequencerScriptingRange & Range)
```

[Разбор связанной реализации](symbols-0517.md#sym-516003)

Комментарий исходника

```
Get the ending time for the specified range in seconds, if it has one. Defined as the first time that is outside of the range.

@param Range       The range to get the end from
```

<a id="sym-516443"></a>

## USequencerScriptingRangeExtensions::SetStartSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/SequencerScriptingRangeExtensions.h, строка 75 · prototype

```
UE_API void USequencerScriptingRangeExtensions::SetStartSeconds(FSequencerScriptingRange & Range,float Start)
```

[Разбор связанной реализации](symbols-0517.md#sym-516004)

Комментарий исходника

```
Set the starting time for the specified range in seconds. Interpreted as the first valid time that is inside the range.

@param Range       The range to set the start on
```

<a id="sym-516444"></a>

## USequencerScriptingRangeExtensions::SetEndSeconds

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/SequencerScriptingRangeExtensions.h, строка 83 · prototype

```
UE_API void USequencerScriptingRangeExtensions::SetEndSeconds(FSequencerScriptingRange & Range,float End)
```

[Разбор связанной реализации](symbols-0517.md#sym-516005)

Комментарий исходника

```
Set the ending time for the specified range in seconds. Interpreted as the first time that is outside of the range.

@param Range       The range to set the end on
```

<a id="sym-516445"></a>

## USequencerScriptingRangeExtensions::GetStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/SequencerScriptingRangeExtensions.h, строка 91 · prototype

```
UE_API int32 USequencerScriptingRangeExtensions::GetStartFrame(const FSequencerScriptingRange & Range)
```

[Разбор связанной реализации](symbols-0517.md#sym-516006)

Комментарий исходника

```
Get the starting frame for the specified range, if it has one. Defined as the first valid frame that is inside the range.

@param Range       The range to get the start from
```

<a id="sym-516446"></a>

## USequencerScriptingRangeExtensions::GetEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/SequencerScriptingRangeExtensions.h, строка 99 · prototype

```
UE_API int32 USequencerScriptingRangeExtensions::GetEndFrame(const FSequencerScriptingRange & Range)
```

[Разбор связанной реализации](symbols-0517.md#sym-516007)

Комментарий исходника

```
Get the ending frame for the specified range, if it has one. Defined as the first subsequent frame that is outside of the range.

@param Range       The range to get the end from
```

<a id="sym-516447"></a>

## USequencerScriptingRangeExtensions::SetStartFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/SequencerScriptingRangeExtensions.h, строка 107 · prototype

```
UE_API void USequencerScriptingRangeExtensions::SetStartFrame(FSequencerScriptingRange & Range,int32 Start)
```

[Разбор связанной реализации](symbols-0517.md#sym-516008)

Комментарий исходника

```
Set the starting frame for the specified range. Interpreted as the first valid frame that is inside the range.

@param Range       The range to set the start on
```

<a id="sym-516448"></a>

## USequencerScriptingRangeExtensions::SetEndFrame

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/ExtensionLibraries/SequencerScriptingRangeExtensions.h, строка 115 · prototype

```
UE_API void USequencerScriptingRangeExtensions::SetEndFrame(FSequencerScriptingRange & Range,int32 End)
```

[Разбор связанной реализации](symbols-0517.md#sym-516009)

Комментарий исходника

```
Set the ending frame for the specified range. Interpreted as the first subsequent frame that is outside of the range.

@param Range       The range to set the end on
```

<a id="sym-516449"></a>

## UMovieSceneScriptingKey::GetTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 30 · prototype

```
FFrameTime UMovieSceneScriptingKey::GetTime(EMovieSceneTimeUnit TimeUnit=EMovieSceneTimeUnit::DisplayRate) const
```

Явное объявление · строки 30–30

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516450"></a>

## UMovieSceneScriptingChannel::GetKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 49 · prototype

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingChannel::GetKeys() const
```

Явное объявление · строки 49–49

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516451"></a>

## UMovieSceneScriptingChannel::GetKeysByIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 57 · prototype

```
TArray<UMovieSceneScriptingKey * > UMovieSceneScriptingChannel::GetKeysByIndex(const TArray<int32> & Indices) const
```

Явное объявление · строки 57–57

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-516452"></a>

## TMovieSceneScriptingChannel::AddKeyInChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 67 · function

```
ScriptingKeyType * TMovieSceneScriptingChannel::AddKeyInChannel(TMovieSceneChannelHandle<ChannelType> ChannelHandle,TWeakObjectPtr<UMovieSceneSequence> Sequence,TWeakObjectPtr<UMovieSceneSection> Section,const FFrameNumber InTime,ScriptingKeyValueType & NewValue,float SubFrame,EMovieSceneTimeUnit TimeUnit,EMovieSceneKeyInterpolation Interpolation)
```

AST · строки 67–118

```
70 Объявляет — ChannelType* Channel = ChannelHandle.Get();
71 Если (Channel)
73   Объявляет — ScriptingKeyType* Key = NewObject<ScriptingKeyType>();
76   Записывает в SubFrame значение FMath::Clamp(SubFrame, 0.f, FFrameTime::MaxSubframe)
79   Если (TimeUnit == EMovieSceneTimeUnit::TickResolution && SubFrame > 0.f)
81     Вызывает FFrame::KismetExecutionMessage(TEXT("SetTime called with a SubFrame specified for a Tick Resolution type time! SubFrames are only allowed for Display Rate types, ignoring..."), ELogVerbosity::Warning)
82     Записывает в SubFrame значение 0.f
86   Объявляет — FFrameNumber KeyTime = InTime;
87   Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
89     Записывает в KeyTime значение FFrameRate::TransformTime(FFrameTime(KeyTime, SubFrame), UMovieSceneSequenceExtensions::GetDisplayRate(Sequence.Get()), UMovieSceneSequenceExtensions::GetTickResolution(Sequence.Get())).RoundToFrame()
92   Если (Section.IsValid())
94     Вызывает Section->Modify()
97   Объявляет — using namespace UE::MovieScene;
98   Записывает в Key->KeyHandle значение AddKeyToChannel(Channel, KeyTime, NewValue, Interpolation)
99   Записывает в Key->ChannelHandle значение ChannelHandle
100   Записывает в Key->OwningSection значение Section
101   Записывает в Key->OwningSequence значение Sequence
103   Ветка препроцессора — #if WITH_EDITOR
104     Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
105     Если (MetaData && Section.IsValid() && Sequence.IsValid() && Sequence->GetMovieScene())
107       Объявляет — TArray<FFrameNumber> Frames;
108       Вызывает Frames.Add(KeyTime)
109       Вызывает Sequence->GetMovieScene()->OnChannelChangedWithTime().Broadcast(Frames, MetaData, Section.Get())
113   Возвращает Key
116 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to add key."), ELogVerbosity::Error)
117 Возвращает nullptr
```

<a id="sym-516453"></a>

## TMovieSceneScriptingChannel::RemoveKeyFromChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 120 · function

```
void TMovieSceneScriptingChannel::RemoveKeyFromChannel(TMovieSceneChannelHandle<ChannelType> ChannelHandle,UMovieSceneScriptingKey * Key)
```

AST · строки 120–152

```
122 Если (!Key)
124   Завершает вызов без значения
127 Объявляет — ChannelType* Channel = ChannelHandle.Get();
128 Если (Channel)
130   Если (Key->OwningSection.IsValid())
132     Вызывает Key->OwningSection->Modify()
135   Объявляет — FFrameTime CurrentTime = Key->GetTime(EMovieSceneTimeUnit::TickResolution);
137   Объявляет — TArrayView<FKeyHandle, int> KeyArray = TArrayView<FKeyHandle, int>(&Key->KeyHandle, 1);
138   Вызывает Channel->DeleteKeys(KeyArray)
139   Ветка препроцессора — #if WITH_EDITOR
140     Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
141     Если (MetaData && Key->OwningSection.IsValid() && Key->OwningSequence.IsValid() && Key->OwningSequence->GetMovieScene())
143       Объявляет — TArray<FFrameNumber> Frames;
144       Вызывает Frames.Add(CurrentTime.GetFrame())
145       Вызывает Key->OwningSequence->GetMovieScene()->OnChannelChangedWithTime().Broadcast(Frames, MetaData, Key->OwningSection.Get())
148   Завершает вызов без значения
151 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to remove key."), ELogVerbosity::Error)
```

<a id="sym-516454"></a>

## TMovieSceneScriptingChannel::GetKeysInChannelByIndex

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 154 · function

```
TArray<UMovieSceneScriptingKey * > TMovieSceneScriptingChannel::GetKeysInChannelByIndex(TMovieSceneChannelHandle<ChannelType> ChannelHandle,TWeakObjectPtr<UMovieSceneSequence> Sequence,TWeakObjectPtr<UMovieSceneSection> Section,const TArray<int32> & Indices)
```

AST · строки 154–188

```
157 Объявляет — TArray<UMovieSceneScriptingKey*> OutScriptingKeys;
158 Объявляет — ChannelType* Channel = ChannelHandle.Get();
159 Если (Channel)
161   Объявляет — TArray<FFrameNumber> OutTimes;
162   Объявляет — TArray<FKeyHandle> OutKeys;
163   Вызывает Channel->GetKeys(TRange<FFrameNumber>(), &OutTimes, &OutKeys)
165   Перебор — for (int32 Index: Indices)
167     Если (Index >= 0 && Index < OutTimes.Num())
169       Объявляет — ScriptingKeyType * Key = NewObject<ScriptingKeyType>();
170       Записывает в Key->KeyHandle значение OutKeys[Index]
171       Записывает в Key->ChannelHandle значение ChannelHandle
172       Записывает в Key->OwningSequence значение Sequence
173       Записывает в Key->OwningSection значение Section
174       Вызывает OutScriptingKeys.Add(Key)
176     Иначе
178       Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid index for MovieSceneScriptingChannel, failed to get keys by index."), ELogVerbosity::Error)
182 Иначе
184   Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to get keys."), ELogVerbosity::Error)
187 Возвращает OutScriptingKeys
```

<a id="sym-516455"></a>

## TMovieSceneScriptingChannel::GetKeysInChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 190 · function

```
TArray<UMovieSceneScriptingKey * > TMovieSceneScriptingChannel::GetKeysInChannel(TMovieSceneChannelHandle<ChannelType> ChannelHandle,TWeakObjectPtr<UMovieSceneSequence> Sequence,TWeakObjectPtr<UMovieSceneSection> Section)
```

AST · строки 190–216

```
192 Объявляет — TArray<UMovieSceneScriptingKey*> OutScriptingKeys;
193 Объявляет — ChannelType* Channel = ChannelHandle.Get();
194 Если (Channel)
196   Объявляет — TArray<FFrameNumber> OutTimes;
197   Объявляет — TArray<FKeyHandle> OutKeys;
198   Вызывает Channel->GetKeys(TRange<FFrameNumber>(), &OutTimes, &OutKeys)
200   Цикл — for (int32 i = 0; i < OutTimes.Num(); i++)
202     Объявляет — ScriptingKeyType* Key = NewObject<ScriptingKeyType>();
203     Записывает в Key->KeyHandle значение OutKeys[i]
204     Записывает в Key->ChannelHandle значение ChannelHandle
205     Записывает в Key->OwningSequence значение Sequence
206     Записывает в Key->OwningSection значение Section
207     Вызывает OutScriptingKeys.Add(Key)
210 Иначе
212   Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to get keys."), ELogVerbosity::Error)
215 Возвращает OutScriptingKeys
```

<a id="sym-516456"></a>

## TMovieSceneScriptingChannel::EvaluateKeysInChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 218 · function

```
TArray<ScriptingKeyValueType> TMovieSceneScriptingChannel::EvaluateKeysInChannel(TMovieSceneChannelHandle<ChannelType> ChannelHandle,TWeakObjectPtr<UMovieSceneSequence> Sequence,FSequencerScriptingRange ScriptingRange,FFrameRate FrameRate)
```

AST · строки 218–249

```
220 Объявляет — TArray<ScriptingKeyValueType> OutValues;
221 Объявляет — ChannelType* Channel = ChannelHandle.Get();
222 Если (Channel)
224   Объявляет — UMovieSceneSequence* MovieSceneSequence = Sequence.Get();
225   Объявляет — FFrameRate Resolution = UMovieSceneSequenceExtensions::GetTickResolution(MovieSceneSequence);
226   Объявляет — TRange<FFrameNumber> SpecifiedRange = ScriptingRange.ToNative(Resolution);
227   Если (SpecifiedRange.HasLowerBound() && SpecifiedRange.HasUpperBound())
229     Объявляет — FFrameTime Interval = FFrameRate::TransformTime(1, FrameRate, Resolution);
230     Объявляет — FFrameNumber InFrame = UE::MovieScene::DiscreteInclusiveLower(SpecifiedRange);
231     Объявляет — FFrameNumber OutFrame = UE::MovieScene::DiscreteExclusiveUpper(SpecifiedRange);
232     Цикл — for (FFrameTime EvalTime = InFrame; EvalTime < OutFrame; EvalTime += Interval)
234       Объявляет — FFrameNumber KeyTime = FFrameRate::Snap(EvalTime, Resolution, FrameRate).FloorToFrame();
235       Вызывает Channel->Evaluate(KeyTime, OutValues.Emplace_GetRef())
238   Иначе
240     Вызывает FFrame::KismetExecutionMessage(TEXT("Unbounded range passed to evaluate keys."), ELogVerbosity::Error)
243 Иначе
245   Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to evaluate keys."), ELogVerbosity::Error)
248 Возвращает OutValues
```

<a id="sym-516457"></a>

## TMovieSceneScriptingChannel::ComputeEffectiveRangeInChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 251 · function

```
FSequencerScriptingRange TMovieSceneScriptingChannel::ComputeEffectiveRangeInChannel(TMovieSceneChannelHandle<ChannelType> ChannelHandle,TWeakObjectPtr<UMovieSceneSequence> Sequence)
```

AST · строки 251–265

```
253 Объявляет — FSequencerScriptingRange ScriptingRange;
254 Объявляет — ChannelType* Channel = ChannelHandle.Get();
255 Если (Channel)
257   Записывает в ScriptingRange значение FSequencerScriptingRange::FromNative(Channel->ComputeEffectiveRange(), UMovieSceneSequenceExtensions::GetTickResolution(Sequence.Get()))
259 Иначе
261   Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to get effective range."), ELogVerbosity::Error)
264 Возвращает ScriptingRange
```

<a id="sym-516458"></a>

## TMovieSceneScriptingChannel::SetDefaultInChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 267 · function

```
void TMovieSceneScriptingChannel::SetDefaultInChannel(TMovieSceneChannelHandle<ChannelType> ChannelHandle,TWeakObjectPtr<UMovieSceneSequence> Sequence,TWeakObjectPtr<UMovieSceneSection> Section,ScriptingKeyValueType & InDefaultValue)
```

AST · строки 267–291

```
269 Объявляет — ChannelType* Channel = ChannelHandle.Get();
270 Если (Channel)
272   Если (Section.IsValid())
274     Вызывает Section->Modify()
277   Объявляет — using namespace UE::MovieScene;
278   Вызывает SetChannelDefault(Channel, InDefaultValue)
280   Ветка препроцессора — #if WITH_EDITOR
281     Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
282     Если (MetaData && Section.IsValid() && Sequence.IsValid() && Sequence->GetMovieScene())
284       Объявляет — TArray<FFrameNumber> Frames;
285       Вызывает Sequence->GetMovieScene()->OnChannelChangedWithTime().Broadcast(Frames, MetaData, Section.Get())
288   Завершает вызов без значения
290 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to set default value."), ELogVerbosity::Error)
```

<a id="sym-516459"></a>

## TMovieSceneScriptingChannel::RemoveDefaultFromChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 293 · function

```
void TMovieSceneScriptingChannel::RemoveDefaultFromChannel(TMovieSceneChannelHandle<ChannelType> ChannelHandle,TWeakObjectPtr<UMovieSceneSequence> Sequence,TWeakObjectPtr<UMovieSceneSection> Section)
```

AST · строки 293–317

```
295 Объявляет — ChannelType* Channel = ChannelHandle.Get();
296 Если (Channel)
298   Если (Section.IsValid())
300     Вызывает Section->Modify()
303   Объявляет — using namespace UE::MovieScene;
304   Вызывает RemoveChannelDefault(Channel)
306   Ветка препроцессора — #if WITH_EDITOR
307     Объявляет — const FMovieSceneChannelMetaData* MetaData = ChannelHandle.GetMetaData();
308     Если (MetaData && Section.IsValid() && Sequence.IsValid() && Sequence->GetMovieScene())
310       Объявляет — TArray<FFrameNumber> Frames;
311       Вызывает Sequence->GetMovieScene()->OnChannelChangedWithTime().Broadcast(Frames, MetaData, Section.Get())
314   Завершает вызов без значения
316 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to remove default value."), ELogVerbosity::Error)
```

<a id="sym-516460"></a>

## TMovieSceneScriptingChannel::GetDefaultFromChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 319 · function

```
TOptional<ScriptingKeyValueType> TMovieSceneScriptingChannel::GetDefaultFromChannel(TMovieSceneChannelHandle<ChannelType> ChannelHandle)
```

AST · строки 319–337

```
321 Объявляет — ChannelType* Channel = ChannelHandle.Get();
322 Если (Channel)
324   Объявляет — ScriptingKeyValueType Ret;
326   Объявляет — using namespace UE::MovieScene;
327   Если (GetChannelDefault(Channel, Ret))
329     Возвращает TOptional<ScriptingKeyValueType>(Ret)
332   Возвращает TOptional<ScriptingKeyValueType>()
335 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to get default value."), ELogVerbosity::Error)
336 Возвращает TOptional<ScriptingKeyValueType>()
```

<a id="sym-516461"></a>

## TMovieSceneScriptingChannel::FTransformRetiming::FTransformRetiming

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 341 · function

```
TMovieSceneScriptingChannel::FTransformRetiming::FTransformRetiming(FFrameNumber InOffsetFrame,double InScale,FFrameNumber InPivotFrame,const TRange<FFrameNumber> & InRange)
```

AST · строки 341–345

```
342 Инициализирует — : OffsetFrame(InOffsetFrame) , Scale(InScale) , PivotFrame(InPivotFrame) , Range(InRange)
345 Пустое тело функции.
```

<a id="sym-516462"></a>

## TMovieSceneScriptingChannel::FTransformRetiming::RemapTime

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 347 · function

```
FFrameTime TMovieSceneScriptingChannel::FTransformRetiming::RemapTime(FFrameTime InTime) const
```

AST · строки 347–360

```
349 Объявляет — FFrameNumber FrameNumber = InTime.RoundToFrame();
351 Если (Range.Contains(FrameNumber))
353   Если (Scale != 0.0)
355     Записывает в FrameNumber значение (FrameNumber - PivotFrame) * Scale + PivotFrame
357   Возвращает FrameNumber + OffsetFrame
359 Возвращает InTime
```

<a id="sym-516463"></a>

## TMovieSceneScriptingChannel::FTransformRetiming::GetScale

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 362 · function

```
double TMovieSceneScriptingChannel::FTransformRetiming::GetScale() const
```

AST · строки 362–362

```
362 Возвращает 1.0
```

<a id="sym-516464"></a>

## TMovieSceneScriptingChannel::FTransformRetiming::RecurseInto

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 363 · function

```
TUniquePtr<IRetimingInterface> TMovieSceneScriptingChannel::FTransformRetiming::RecurseInto(UMovieScene * InMovieScene) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 363–363

```
363 Возвращает nullptr
```

<a id="sym-516465"></a>

## TMovieSceneScriptingChannel::FTransformRetiming::Begin

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 364 · function

```
void TMovieSceneScriptingChannel::FTransformRetiming::Begin(UMovieScene * InMovieScene) const
```

AST · строки 364–364

```
364 Пустое тело функции.
```

<a id="sym-516466"></a>

## TMovieSceneScriptingChannel::FTransformRetiming::End

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 365 · function

```
void TMovieSceneScriptingChannel::FTransformRetiming::End(UMovieScene * InMovieScene) const
```

AST · строки 365–365

```
365 Пустое тело функции.
```

<a id="sym-516467"></a>

## TMovieSceneScriptingChannel::TransformKeysInChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 373 · function

```
void TMovieSceneScriptingChannel::TransformKeysInChannel(TMovieSceneChannelHandle<ChannelType> ChannelHandle,TWeakObjectPtr<UMovieSceneSequence> Sequence,TWeakObjectPtr<UMovieSceneSection> Section,FFrameNumber InOffsetFrame,double InScale,FFrameNumber InPivotFrame,FSequencerScriptingRange ScriptingRange,EMovieSceneTimeUnit TimeUnit)
```

AST · строки 373–414

```
376 Объявляет — FFrameNumber OffsetFrame = InOffsetFrame;
377 Объявляет — FFrameNumber PivotFrame = InPivotFrame;
379 Объявляет — UMovieSceneSequence* MovieSceneSequence = Sequence.Get();
380 Объявляет — FFrameRate Resolution = UMovieSceneSequenceExtensions::GetTickResolution(MovieSceneSequence);
381 Объявляет — TRange<FFrameNumber> Range = ScriptingRange.ToNative(Resolution);
383 Если (Range.IsEmpty())
385   Записывает в Range значение TRange<FFrameNumber>::All()
388 Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
390   Объявляет — FFrameRate DisplayRate = UMovieSceneSequenceExtensions::GetDisplayRate(Sequence.Get());
391   Объявляет — FFrameRate TickResolution = UMovieSceneSequenceExtensions::GetTickResolution(Sequence.Get());
393   Записывает в OffsetFrame значение FFrameRate::TransformTime(OffsetFrame, DisplayRate, TickResolution).RoundToFrame()
394   Записывает в PivotFrame значение FFrameRate::TransformTime(PivotFrame, DisplayRate, TickResolution).RoundToFrame()
396   Записывает в ScriptingRange.InternalRate значение DisplayRate
397   Записывает в Range значение ScriptingRange.ToNative(Resolution)
400 Если (Section.IsValid())
402   Вызывает Section->Modify()
405 Объявляет — ChannelType* Channel = ChannelHandle.Get();
406 Если (Channel)
408   Объявляет — FTransformRetiming Retimer(OffsetFrame, InScale, PivotFrame, Range);
409   Вызывает Channel->RemapTimes(Retimer)
410   Завершает вызов без значения
413 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingChannel, failed to transform keys in channel."), ELogVerbosity::Error)
```

<a id="sym-516468"></a>

## TMovieSceneScriptingKey::GetTimeFromChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 424 · function

```
FFrameTime TMovieSceneScriptingKey::GetTimeFromChannel(FKeyHandle KeyHandle,TWeakObjectPtr<UMovieSceneSequence> Sequence,EMovieSceneTimeUnit TimeUnit) const
```

AST · строки 424–451

```
426 Если (!Sequence.IsValid())
428   Вызывает FFrame::KismetExecutionMessage(TEXT("GetTime called with an invalid owning sequence."), ELogVerbosity::Error)
429   Возвращает FFrameNumber(0)
432 Объявляет — ChannelType* Channel = ChannelHandle.Get();
433 Если (Channel)
435   Объявляет — FFrameNumber KeyTime;
436   Вызывает Channel->GetKeyTime(KeyHandle, KeyTime)
439   Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
441     Объявляет — FFrameTime DisplayRateTime = FFrameRate::TransformTime(KeyTime, UMovieSceneSequenceExtensions::GetTickResolution(Sequence.Get()), UMovieSceneSequenceExtensions::GetDisplayRate(Sequence.Get()));
442     Возвращает DisplayRateTime
446   Возвращает FFrameTime(KeyTime, 0.f)
449 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingKey, failed to retrieve Time."), ELogVerbosity::Error)
450 Возвращает FFrameTime()
```

<a id="sym-516469"></a>

## TMovieSceneScriptingKey::SetTimeInChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 453 · function

```
void TMovieSceneScriptingKey::SetTimeInChannel(FKeyHandle KeyHandle,TWeakObjectPtr<UMovieSceneSequence> Sequence,TWeakObjectPtr<UMovieSceneSection> Section,const FFrameNumber NewFrameNumber,EMovieSceneTimeUnit TimeUnit,float SubFrame)
```

AST · строки 453–492

```
455 Если (!Sequence.IsValid())
457   Вызывает FFrame::KismetExecutionMessage(TEXT("SetTime called with an invalid owning sequence."), ELogVerbosity::Error)
458   Завершает вызов без значения
462 Записывает в SubFrame значение FMath::Clamp(SubFrame, 0.f, FFrameTime::MaxSubframe)
465 Если (TimeUnit == EMovieSceneTimeUnit::TickResolution && SubFrame > 0.f)
467   Вызывает FFrame::KismetExecutionMessage(TEXT("SetTime called with a SubFrame specified for a Tick Resolution type time! SubFrames are only allowed for Display Rate types, ignoring..."), ELogVerbosity::Warning)
468   Записывает в SubFrame значение 0.f
471 Объявляет — FFrameNumber KeyFrameNumber = NewFrameNumber;
474 Если (TimeUnit == EMovieSceneTimeUnit::DisplayRate)
476   Записывает в KeyFrameNumber значение FFrameRate::TransformTime(FFrameTime(NewFrameNumber, SubFrame), UMovieSceneSequenceExtensions::GetDisplayRate(Sequence.Get()), UMovieSceneSequenceExtensions::GetTickResolution(Sequence.Get())).RoundToFrame()
479 Объявляет — ChannelType* Channel = ChannelHandle.Get();
480 Если (Channel)
482   Если (Section.IsValid())
484     Вызывает Section->Modify()
487   Вызывает Channel->SetKeyTime(KeyHandle, KeyFrameNumber)
488   Завершает вызов без значения
491 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingKey, failed to set Time."), ELogVerbosity::Error)
```

<a id="sym-516470"></a>

## TMovieSceneScriptingKey::GetValueFromChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 494 · function

```
ChannelDataType TMovieSceneScriptingKey::GetValueFromChannel(FKeyHandle KeyHandle) const
```

AST · строки 494–513

```
496 Объявляет — ChannelDataType Value = ChannelDataType();
498 Объявляет — ChannelType* Channel = ChannelHandle.Get();
499 Если (Channel)
501   Объявляет — using namespace UE::MovieScene;
502   Если (!GetKeyValue(Channel, KeyHandle, Value))
504     Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid KeyIndex for MovieSceneScriptingKey, failed to get value. Did you forget to create the key through the channel?"), ELogVerbosity::Error)
505     Возвращает Value
508   Возвращает Value
511 Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingKey, failed to get value. Did you forget to create the key through the channel?"), ELogVerbosity::Error)
512 Возвращает Value
```

<a id="sym-516471"></a>

## TMovieSceneScriptingKey::SetValueInChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/MovieSceneScriptingChannel.h, строка 515 · function

```
void TMovieSceneScriptingKey::SetValueInChannel(FKeyHandle KeyHandle,TWeakObjectPtr<UMovieSceneSection> Section,ChannelDataType InNewValue)
```

AST · строки 515–536

```
517 Объявляет — ChannelType* Channel = ChannelHandle.Get();
518 Если (Channel)
520   Если (Section.IsValid())
522     Вызывает Section->Modify()
525   Объявляет — using namespace UE::MovieScene;
526   Если (!AssignValue(Channel, KeyHandle, InNewValue))
528     Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid KeyIndex for MovieSceneScriptingKey, failed to set value. Did you forget to create the key through the channel?"), ELogVerbosity::Error)
529     Завершает вызов без значения
532 Иначе
534   Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid ChannelHandle for MovieSceneScriptingKey, failed to set value. Did you forget to create the key through the channel?"), ELogVerbosity::Error)
```

<a id="sym-516472"></a>

## FSequencerScriptingModule::StartupModule

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/SequencerScripting.h, строка 12 · prototype

```
void FSequencerScriptingModule::StartupModule()
```

[Разбор связанной реализации](symbols-0517.md#sym-516238)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-516473"></a>

## FSequencerScriptingModule::ShutdownModule

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/SequencerScripting.h, строка 13 · prototype

```
void FSequencerScriptingModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0517.md#sym-516239)

<a id="sym-516474"></a>

## FSequencerScriptingRange::FSequencerScriptingRange

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/SequencerScriptingRange.h, строка 19 · function

```
FSequencerScriptingRange::FSequencerScriptingRange()
```

AST · строки 19–21

```
20 Инициализирует — : bHasStart(0), bHasEnd(0), InclusiveStart(0), ExclusiveEnd(0)
21 Пустое тело функции.
```

<a id="sym-516475"></a>

## FSequencerScriptingRange::FromNative

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/SequencerScriptingRange.h, строка 23 · function

```
FSequencerScriptingRange FSequencerScriptingRange::FromNative(const TRange<FFrameNumber> & InRange,FFrameRate InputRate)
```

AST · строки 23–41

```
25 Объявляет — FSequencerScriptingRange NewRange;
26 Записывает в NewRange.InternalRate значение InputRate
27 Записывает в NewRange.bHasStart значение InRange.GetLowerBound().IsClosed()
28 Записывает в NewRange.bHasEnd значение InRange.GetUpperBound().IsClosed()
30 Если (NewRange.bHasStart)
32   Записывает в NewRange.InclusiveStart значение UE::MovieScene::DiscreteInclusiveLower(InRange).Value
35 Если (NewRange.bHasEnd)
37   Записывает в NewRange.ExclusiveEnd значение UE::MovieScene::DiscreteExclusiveUpper(InRange).Value
40 Возвращает NewRange
```

<a id="sym-516476"></a>

## FSequencerScriptingRange::FromNative

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/SequencerScriptingRange.h, строка 43 · function

```
FSequencerScriptingRange FSequencerScriptingRange::FromNative(const TRange<FFrameNumber> & InRange,FFrameRate InputRate,FFrameRate InOutputRate)
```

AST · строки 43–61

```
45 Объявляет — FSequencerScriptingRange NewRange;
46 Записывает в NewRange.InternalRate значение InOutputRate
47 Записывает в NewRange.bHasStart значение InRange.GetLowerBound().IsClosed()
48 Записывает в NewRange.bHasEnd значение InRange.GetUpperBound().IsClosed()
50 Если (NewRange.bHasStart)
52   Записывает в NewRange.InclusiveStart значение ConvertFrameTime(UE::MovieScene::DiscreteInclusiveLower(InRange), InputRate, InOutputRate).FloorToFrame().Value
55 Если (NewRange.bHasEnd)
57   Записывает в NewRange.ExclusiveEnd значение ConvertFrameTime(UE::MovieScene::DiscreteExclusiveUpper(InRange), InputRate, InOutputRate).FloorToFrame().Value
60 Возвращает NewRange
```

<a id="sym-516477"></a>

## FSequencerScriptingRange::ToNative

Plugins/MovieScene/SequencerScripting/Source/SequencerScripting/Public/SequencerScriptingRange.h, строка 64 · function

```
TRange<FFrameNumber> FSequencerScriptingRange::ToNative(FFrameRate OutputRate) const
```

AST · строки 64–81

```
66 Объявляет — TRange<FFrameNumber> Result;
68 Если (bHasStart)
70   Объявляет — const FFrameNumber FrameNumber = ConvertFrameTime(InclusiveStart, InternalRate, OutputRate).FloorToFrame();
71   Вызывает Result.SetLowerBound(TRangeBound<FFrameNumber>::Inclusive(FrameNumber))
74 Если (bHasEnd)
76   Объявляет — const FFrameNumber FrameNumber = ConvertFrameTime(ExclusiveEnd, InternalRate, OutputRate).FloorToFrame();
77   Вызывает Result.SetUpperBound(TRangeBound<FFrameNumber>::Exclusive(FrameNumber))
80 Возвращает Result
```

<a id="sym-516478"></a>

## USequencerCurveEditorObject::GetCurveEditor

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 30 · function

```
TSharedPtr<FCurveEditor> USequencerCurveEditorObject::GetCurveEditor()
```

AST · строки 30–42

```
32 Объявляет — using namespace UE::Sequencer;
33 Если (CurrentSequencer.IsValid())
35   Объявляет — const TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = CurrentSequencer.Pin()->GetViewModel();
36   Если (FCurveEditorExtension* CurveEditorExtension = SequencerViewModel->CastDynamic<FCurveEditorExtension>())
38     Возвращает (CurveEditorExtension->GetCurveEditor())
41 Возвращает nullptr
```

<a id="sym-516479"></a>

## USequencerCurveEditorObject::OpenCurveEditor

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 44 · function

```
void USequencerCurveEditorObject::OpenCurveEditor()
```

AST · строки 44–55

```
46 Объявляет — using namespace UE::Sequencer;
47 Если (CurrentSequencer.IsValid())
49   Объявляет — const TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = CurrentSequencer.Pin()->GetViewModel();
50   Если (FCurveEditorExtension* CurveEditorExtension = SequencerViewModel->CastDynamic<FCurveEditorExtension>())
52     Вызывает CurveEditorExtension->OpenCurveEditor()
```

<a id="sym-516480"></a>

## USequencerCurveEditorObject::IsCurveEditorOpen

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 57 · function

```
bool USequencerCurveEditorObject::IsCurveEditorOpen()
```

AST · строки 57–69

```
59 Объявляет — using namespace UE::Sequencer;
60 Если (CurrentSequencer.IsValid())
62   Объявляет — const TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = CurrentSequencer.Pin()->GetViewModel();
63   Если (const FCurveEditorExtension* CurveEditorExtension = SequencerViewModel->CastDynamic<FCurveEditorExtension>())
65     Возвращает CurveEditorExtension->IsCurveEditorOpen()
68 Возвращает false
```

<a id="sym-516481"></a>

## USequencerCurveEditorObject::CloseCurveEditor

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 71 · function

```
void USequencerCurveEditorObject::CloseCurveEditor()
```

AST · строки 71–82

```
73 Объявляет — using namespace UE::Sequencer;
74 Если (CurrentSequencer.IsValid())
76   Объявляет — const TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = CurrentSequencer.Pin()->GetViewModel();
77   Если (FCurveEditorExtension* CurveEditorExtension = SequencerViewModel->CastDynamic<FCurveEditorExtension>())
79     Вызывает CurveEditorExtension->CloseCurveEditor()
```

<a id="sym-516482"></a>

## USequencerCurveEditorObject::GetChannelsWithSelectedKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 84 · function

```
TArray<FSequencerChannelProxy> USequencerCurveEditorObject::GetChannelsWithSelectedKeys()
```

AST · строки 84–107

```
86 Объявляет — TArray<FSequencerChannelProxy> OutSelectedChannels;
87 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditor();
88 Если (CurrentSequencer.IsValid() && CurveEditor.IsValid())
90   Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& SelectionKeyMap = CurveEditor->Selection.GetAll();
92   Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : SelectionKeyMap)
94     Если (const FCurveModel* Curve = CurveEditor->FindCurve(Pair.Key))
96       Если (UMovieSceneSection* Section = Curve->GetOwningObjectOrOuter<UMovieSceneSection>())
98         Объявляет — FName ChannelName = Curve->GetChannelName();
99         Объявляет — FSequencerChannelProxy ChannelProxy(ChannelName,Section);
100         Вызывает OutSelectedChannels.Add(ChannelProxy)
106 Возвращает OutSelectedChannels
```

<a id="sym-516483"></a>

## USequencerCurveEditorObject::GetSelectedKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 109 · function

```
TArray<int32> USequencerCurveEditorObject::GetSelectedKeys(const FSequencerChannelProxy & ChannelProxy)
```

AST · строки 109–143

```
111 Объявляет — TArray<int32> SelectedKeys;
112 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditor();
113 Если (CurrentSequencer.IsValid() && CurveEditor.IsValid())
115   Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& SelectionKeyMap = CurveEditor->Selection.GetAll();
117   Перебор — for (const TPair<FCurveModelID, FKeyHandleSet>& Pair : SelectionKeyMap)
119     Если (const FCurveModel* Curve = CurveEditor->FindCurve(Pair.Key))
121       Если (UMovieSceneSection* Section = Curve->GetOwningObjectOrOuter<UMovieSceneSection>())
123         Если (Section == ChannelProxy.Section)
125           Если (FMovieSceneChannel* MovieSceneChannel = UMovieSceneSectionExtensions::GetMovieSceneChannel(Section, ChannelProxy.ChannelName))
127             Объявляет — TArrayView<const FKeyHandle> HandleArray = Pair.Value.AsArray();
128             Перебор — for (FKeyHandle Key : HandleArray)
130               Объявляет — int32 Index = MovieSceneChannel->GetIndex(Key);
131               Если (Index != INDEX_NONE)
133                 Вызывает SelectedKeys.Add(Index)
142 Возвращает SelectedKeys
```

<a id="sym-516484"></a>

## USequencerCurveEditorObject::EmptySelection

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 145 · function

```
void USequencerCurveEditorObject::EmptySelection()
```

AST · строки 145–152

```
147 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditor();
148 Если (CurrentSequencer.IsValid() && CurveEditor.IsValid())
150   Вызывает CurveEditor->Selection.Clear()
```

<a id="sym-516485"></a>

## USequencerCurveEditorObject::ShowCurve

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 154 · function

```
void USequencerCurveEditorObject::ShowCurve(const FSequencerChannelProxy & ChannelProxy,bool bShowCurve)
```

AST · строки 154–198

```
156 Объявляет — using namespace UE::Sequencer;
157 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditor();
158 Если (CurrentSequencer.IsValid() && CurveEditor.IsValid())
160   Если (IsCurveShown(ChannelProxy) != bShowCurve)
162     Объявляет — const TSharedPtr<FSequencerEditorViewModel> SequencerViewModel = CurrentSequencer.Pin()->GetViewModel();
163     Объявляет — const FCurveEditorExtension* CurveEditorExtension = SequencerViewModel->CastDynamic<FCurveEditorExtension>();
164     Вызывает check(CurveEditorExtension)
165     Объявляет — TSharedPtr<SCurveEditorTree> CurveEditorTreeView = CurveEditorExtension->GetCurveEditorTreeView();
166     Объявляет — TSharedPtr<FOutlinerViewModel> OutlinerViewModel = SequencerViewModel->GetOutliner();
167     Объявляет — bool bIsSelected = false;
168     Объявляет — TParentFirstChildIterator<IOutlinerExtension> OutlinerExtenstionIt = OutlinerViewModel->GetRootItem()->GetDescendantsOfType<IOutlinerExtension>();
169     Цикл — for (; OutlinerExtenstionIt; ++OutlinerExtenstionIt)
171       Если (TViewModelPtr<ITrackExtension> TrackModel = OutlinerExtenstionIt.GetCurrentItem()->FindAncestorOfType<ITrackExtension>())
173         Если (UMovieSceneTrack* Track = TrackModel->GetTrack())
175           Если (TViewModelPtr<FChannelGroupOutlinerModel> ChannelModel = CastViewModel<FChannelGroupOutlinerModel>(OutlinerExtenstionIt.GetCurrentItem()))
177             Если (TSharedPtr<FChannelModel> ChannelPtr = ChannelModel->GetChannel(ChannelProxy.Section))
179               Если (ChannelPtr->GetChannelName() == ChannelProxy.ChannelName)
181                 Если (TViewModelPtr<ICurveEditorTreeItemExtension> CurveEditorItem = OutlinerExtenstionIt.GetCurrentItem().ImplicitCast())
183                   Объявляет — FCurveEditorTreeItemID CurveEditorTreeItem = CurveEditorItem->GetCurveEditorItemID();
184                   Если (CurveEditorTreeItem != FCurveEditorTreeItemID::Invalid())
186                     Вызывает CurveEditorTreeView->SetItemSelection(CurveEditorTreeItem, bShowCurve)
187                     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-516486"></a>

## USequencerCurveEditorObject::IsCurveShown

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 200 · function

```
bool USequencerCurveEditorObject::IsCurveShown(const FSequencerChannelProxy & ChannelProxy)
```

AST · строки 200–208

```
202 Объявляет — TOptional<FCurveModelID> CurveModelID;
203 Если (UMovieSceneSection* Section = ChannelProxy.Section)
205   Записывает в CurveModelID значение USequencerCurveEditorObject::GetCurve(Section, ChannelProxy.ChannelName)
207 Возвращает CurveModelID.IsSet()
```

<a id="sym-516487"></a>

## USequencerCurveEditorObject::GetCurve

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 210 · function

```
TOptional<FCurveModelID> USequencerCurveEditorObject::GetCurve(UMovieSceneSection * InSection,const FName & InName)
```

AST · строки 210–227

```
212 Объявляет — TOptional<FCurveModelID> OptCurveModel;
213 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditor();
214 Если (CurrentSequencer.IsValid() && CurveEditor.IsValid())
216   Объявляет — const TMap<FCurveModelID, TUniquePtr<FCurveModel>>& Curves = CurveEditor->GetCurves();
217   Перебор — for (const TPair <FCurveModelID, TUniquePtr<FCurveModel>>& Pair : Curves)
219     Если (Pair.Value.IsValid() && Pair.Value->GetOwningObject() == InSection && Pair.Value->GetChannelName() == InName)
221       Записывает в OptCurveModel значение Pair.Key
222       Выходит из ближайшего цикла или switch — break;
226 Возвращает OptCurveModel
```

<a id="sym-516488"></a>

## USequencerCurveEditorObject::SelectKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 229 · function

```
void USequencerCurveEditorObject::SelectKeys(const FSequencerChannelProxy & ChannelProxy,const TArray<int32> & Indices)
```

AST · строки 229–255

```
231 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditor();
232 Если (CurrentSequencer.IsValid() && CurveEditor.IsValid())
234   Если (UMovieSceneSection* Section = ChannelProxy.Section)
236     Объявляет — TOptional<FCurveModelID> CurveModelID = USequencerCurveEditorObject::GetCurve(Section, ChannelProxy.ChannelName);
237     Если (CurveModelID.IsSet())
239       Если (FMovieSceneChannel* MovieSceneChannel = UMovieSceneSectionExtensions::GetMovieSceneChannel(Section, ChannelProxy.ChannelName))
241         Объявляет — TArray<FKeyHandle> Handles;
242         Перебор — for (int32 Index : Indices)
244           Объявляет — FKeyHandle Handle = MovieSceneChannel->GetHandle(Index);
245           Если (Handle != FKeyHandle::Invalid())
247             Вызывает Handles.Add(Handle)
250         Вызывает CurveEditor->Selection.Add(CurveModelID.GetValue(), ECurvePointType::Key, Handles)
```

<a id="sym-516489"></a>

## USequencerCurveEditorObject::SetSequencer

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 257 · function

```
void USequencerCurveEditorObject::SetSequencer(TSharedPtr<ISequencer> & InSequencer)
```

AST · строки 257–261

```
259 Объявляет — using namespace UE::Sequencer;
260 Записывает в CurrentSequencer значение TWeakPtr<ISequencer>(InSequencer)
```

<a id="sym-516490"></a>

## USequencerCurveEditorObject::HasCustomColorForChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 263 · function

```
bool USequencerCurveEditorObject::HasCustomColorForChannel(UClass * Class,const FString & Identifier)
```

AST · строки 263–272

```
265 Объявляет — const UCurveEditorSettings* Settings = GetDefault<UCurveEditorSettings>();
266 Если (Settings)
268   Объявляет — TOptional<FLinearColor> OptColor = Settings->GetCustomColor(Class, Identifier);
269   Возвращает OptColor.IsSet()
271 Возвращает false
```

<a id="sym-516491"></a>

## USequencerCurveEditorObject::GetCustomColorForChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 274 · function

```
FLinearColor USequencerCurveEditorObject::GetCustomColorForChannel(UClass * Class,const FString & Identifier)
```

AST · строки 274–287

```
276 Объявляет — FLinearColor Color(FColor::White);
277 Объявляет — const UCurveEditorSettings* Settings = GetDefault<UCurveEditorSettings>();
278 Если (Settings)
280   Объявляет — TOptional<FLinearColor> OptColor = Settings->GetCustomColor(Class, Identifier);
281   Если (OptColor.IsSet())
283     Возвращает OptColor.GetValue()
286 Возвращает Color
```

<a id="sym-516492"></a>

## USequencerCurveEditorObject::SetCustomColorForChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 289 · function

```
void USequencerCurveEditorObject::SetCustomColorForChannel(UClass * Class,const FString & Identifier,const FLinearColor & NewColor)
```

AST · строки 289–296

```
291 Объявляет — UCurveEditorSettings* Settings = GetMutableDefault<UCurveEditorSettings>();
292 Если (Settings)
294   Вызывает Settings->SetCustomColor(Class, Identifier, NewColor)
```

<a id="sym-516493"></a>

## USequencerCurveEditorObject::SetCustomColorForChannels

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 298 · function

```
void USequencerCurveEditorObject::SetCustomColorForChannels(UClass * Class,const TArray<FString> & Identifiers,const TArray<FLinearColor> & NewColors)
```

AST · строки 298–314

```
300 Если (Identifiers.Num() != NewColors.Num())
302   Завершает вызов без значения
304 Объявляет — UCurveEditorSettings* Settings = GetMutableDefault<UCurveEditorSettings>();
305 Если (Settings)
307   Цикл — for (int32 Index = 0; Index < Identifiers.Num(); ++Index)
309     Объявляет — const FString& Identifier = Identifiers[Index];
310     Объявляет — const FLinearColor& NewColor = NewColors[Index];
311     Вызывает Settings->SetCustomColor(Class, Identifier, NewColor)
```

<a id="sym-516494"></a>

## USequencerCurveEditorObject::DeleteColorForChannels

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 316 · function

```
void USequencerCurveEditorObject::DeleteColorForChannels(UClass * Class,FString & Identifier)
```

AST · строки 316–323

```
318 Объявляет — UCurveEditorSettings* Settings = GetMutableDefault<UCurveEditorSettings>();
319 Если (Settings)
321   Вызывает Settings->DeleteCustomColor(Class, Identifier)
```

<a id="sym-516495"></a>

## USequencerCurveEditorObject::SetRandomColorForChannels

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 325 · function

```
void USequencerCurveEditorObject::SetRandomColorForChannels(UClass * Class,const TArray<FString> & Identifiers)
```

AST · строки 325–337

```
327 Объявляет — UCurveEditorSettings* Settings = GetMutableDefault<UCurveEditorSettings>();
328 Если (Settings)
330   Цикл — for (int32 Index = 0; Index < Identifiers.Num(); ++Index)
332     Объявляет — const FString& Identifier = Identifiers[Index];
333     Объявляет — FLinearColor NewColor = UCurveEditorSettings::GetNextRandomColor();
334     Вызывает Settings->SetCustomColor(Class, Identifier, NewColor)
```

<a id="sym-516496"></a>

## USequencerCurveEditorObject::ApplyFilter

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerCurveEditorObject.cpp, строка 339 · function

```
void USequencerCurveEditorObject::ApplyFilter(UCurveEditorFilterBase * Filter)
```

AST · строки 339–393

```
341 Объявляет — using namespace UE::CurveEditor;
343 Объявляет — TSharedPtr<FCurveEditor> CurveEditor = GetCurveEditor();
345 Если (!Filter || !CurveEditor.IsValid())
347   Завершает вызов без значения
350 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>& SelectedKeys = CurveEditor->GetSelection().GetAll();
353 Объявляет — TMap<FCurveModelID, FKeyHandleSet> AllCurveKeys;
354 Объявляет — const TMap<FCurveModelID, FKeyHandleSet>* KeysToOperateOn = &SelectedKeys;
355 Объявляет — const bool bSelectionEmpty = SelectedKeys.IsEmpty();
356 Если (bSelectionEmpty)
358   Перебор — for (const TTuple<FCurveModelID, TUniquePtr<FCurveModel>>& CurvePair : CurveEditor->GetCurves())
360     Объявляет — FKeyHandleSet& HandleSet = AllCurveKeys.Add(CurvePair.Key);
361     Перебор — for (const FKeyHandle& Handle : CurvePair.Value->GetAllKeys())
363       Вызывает HandleSet.Add(Handle, ECurvePointType::Key)
366   Записывает в KeysToOperateOn значение &AllCurveKeys
369 Объявляет — const int32 SelectionCount = CurveEditor->GetSelection().Count();
370 Объявляет — const FText TransactionText = SelectionCount > 0 ? FText::Format(NSLOCTEXT("CurveEditorFilterApply", "Filter Curves", "Filtered {0}|plural(one=Curve, other=Curves)"), SelectionCount) : NSLOCTEXT("CurveEditorFilterApply", "Filter All Visible Curves", "Filtered All Visible Curves");
374 Объявляет — const FScopedTransaction Transaction(TransactionText);
376 Вызывает Filter->InitializeFilter(CurveEditor.ToSharedRef())
377 Объявляет — TMap<FCurveModelID, FKeyHandleSet> OutKeysToSelect;
379 Объявляет — const FScopedCurveChange KeyChange(FCurvesSnapshotBuilder(CurveEditor, *KeysToOperateOn));
380 Вызывает Filter->ApplyFilter(CurveEditor.ToSharedRef(), *KeysToOperateOn, OutKeysToSelect)
383 Если (bSelectionEmpty == false)
385   Объявляет — const FScopedSelectionChange SelectionTransaction(CurveEditor);
387   Вызывает CurveEditor->GetSelection().Clear()
388   Перебор — for (const TTuple<FCurveModelID, FKeyHandleSet>& OutSet : OutKeysToSelect)
390     Вызывает CurveEditor->GetSelection().Add(OutSet.Key, ECurvePointType::Key, OutSet.Value.AsArray())
```

<a id="sym-516497"></a>

## FSequencerScriptingEditorModule::StartupModule

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerScriptingEditor.cpp, строка 8 · function

```
void FSequencerScriptingEditorModule::StartupModule()
```

AST · строки 8–9

```
9 Пустое тело функции.
```

<a id="sym-516498"></a>

## FSequencerScriptingEditorModule::ShutdownModule

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerScriptingEditor.cpp, строка 11 · function

```
void FSequencerScriptingEditorModule::ShutdownModule()
```

AST · строки 11–12

```
12 Пустое тело функции.
```

<a id="sym-516499"></a>

## DECLARE_LOG_CATEGORY_CLASS

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 44 · prototype

```
DECLARE_LOG_CATEGORY_CLASS(LogSequencerTools,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-327)

<a id="sym-516500"></a>

## SequencerToolsPrivate::WaitUntil

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 51 · function

```
void SequencerToolsPrivate::WaitUntil(const FCheckCanCompleteDelegate Condition,const TFunction<void ()> Callback,const UWorld * World,const float Interval=0.1f)
```

AST · строки 51–81

```
53 Если (!Condition.IsBound() || !Callback.IsSet() || !World)
55   Вызывает UE_LOGF(LogSequencerTools, Error, "WaitUntil() - One of the parameters is invalid.")
56   Завершает вызов без значения
60 Вызывает DelegateObjectsTempStrongRefs.AddUnique(TStrongObjectPtr<const UObject>(Condition.GetUObject()))
62 Если (Condition.Execute())
64   Вызывает Callback()
65   Вызывает DelegateObjectsTempStrongRefs.Remove(TStrongObjectPtr<const UObject>(Condition.GetUObject()))
66   Завершает вызов без значения
69 Объявляет — FTimerDelegate WaitDelegate = FTimerDelegate::CreateLambda([Condition, Callback, World, Interval]() { SequencerToolsPrivate::WaitUntil(Condition, Callback, World, Interval); });
70 Объявляет — FTimerManager& TimerManager = World->GetTimerManager();
72 Если (Interval == 0.f)
74   Вызывает TimerManager.SetTimerForNextTick(WaitDelegate)
76 Иначе
78   Объявляет — FTimerHandle Handle;
79   Вызывает TimerManager.SetTimer(Handle, WaitDelegate, Interval, false)
```

<a id="sym-516501"></a>

## SequencerToolsPrivate::WaitUntil::__anonabb6262b0102

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 69 · function

```
SequencerToolsPrivate::WaitUntil::__anonabb6262b0102()
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — [Condition, Callback, World, Interval]
69 Вызывает SequencerToolsPrivate::WaitUntil(Condition, Callback, World, Interval)
```

<a id="sym-516502"></a>

## USequencerToolsFunctionLibrary::RenderMovie

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 85 · function

```
bool USequencerToolsFunctionLibrary::RenderMovie(UMovieSceneCapture * InCaptureSettings,FOnRenderMovieStopped OnFinishedCallback)
```

AST с фрагментами · строки 85–153

```
87 Объявляет — IMovieSceneCaptureDialogModule& MovieSceneCaptureModule = FModuleManager::Get().LoadModuleChecked<IMovieSceneCaptureDialogModule>("MovieSceneCaptureDialog");
90 Если (!InCaptureSettings)
92   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot start Render Sequence to Movie with null capture settings."), ELogVerbosity::Error)
93   Возвращает false
96 Вложенное определение — PRAGMA_DISABLE_DEPRECATION_WARNINGS
102 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // If they're capturing a level sequence we'll do some additional checking as there are more parameters on the Automated Level Sequence capture. UAutomatedLevelSequenceCapture* LevelSequenceCapture = Cast<UAutomatedLevelSequenceCapture>(InCaptureSettings);
106 Если (LevelSequenceCapture)
108   Если (!LevelSequenceCapture->LevelSequenceAsset.IsValid())
111     Вызывает FFrame::KismetExecutionMessage(TEXT("No Level Sequence Asset specified in UAutomatedLevelSequenceCapture."), ELogVerbosity::Error)
112     Возвращает false
115   Если (!LevelSequenceCapture->bUseCustomStartFrame && !LevelSequenceCapture->bUseCustomEndFrame)
118     Объявляет — ULevelSequence* LevelSequence = Cast<ULevelSequence>(LevelSequenceCapture->LevelSequenceAsset.TryLoad());
119     Если (!LevelSequence)
121       Объявляет — const FString ErrorMessage = FString::Printf(TEXT("Specified Level Sequence Asset failed to load. Specified Asset Path: %s"), *LevelSequenceCapture->LevelSequenceAsset.GetAssetPathString());
122       Вызывает FFrame::KismetExecutionMessage(*ErrorMessage, ELogVerbosity::Error)
123       Возвращает false
126     Объявляет — FFrameRate DisplayRate = LevelSequence->GetMovieScene()->GetDisplayRate();
127     Объявляет — FFrameRate TickResolution = LevelSequence->GetMovieScene()->GetTickResolution();
129     Записывает в LevelSequenceCapture->Settings.CustomFrameRate значение DisplayRate
130     Записывает в LevelSequenceCapture->Settings.bUseCustomFrameRate значение true
131     Записывает в LevelSequenceCapture->Settings.bUseRelativeFrameNumbers значение false
132     Объявляет — TRange<FFrameNumber> Range = LevelSequence->GetMovieScene()->GetPlaybackRange();
134     Объявляет — FFrameNumber StartFrame = UE::MovieScene::DiscreteInclusiveLower(Range);
135     Объявляет — FFrameNumber EndFrame = UE::MovieScene::DiscreteExclusiveUpper(Range);
137     Объявляет — FFrameNumber RoundedStartFrame = FFrameRate::TransformTime(StartFrame, TickResolution, DisplayRate).CeilToFrame();
138     Объявляет — FFrameNumber RoundedEndFrame = FFrameRate::TransformTime(EndFrame, TickResolution, DisplayRate).CeilToFrame();
140     Записывает в LevelSequenceCapture->CustomStartFrame значение RoundedStartFrame
141     Записывает в LevelSequenceCapture->CustomEndFrame значение RoundedEndFrame
145 Объявляет — auto LocalCaptureStoppedCallback = [OnFinishedCallback](bool bSuccess) { OnFinishedCallback.ExecuteIfBound(bSuccess); };
150 Вызывает MovieSceneCaptureModule.StartCapture(InCaptureSettings)
151 Вызывает MovieSceneCaptureModule.GetCurrentCapture()->CaptureStoppedDelegate.AddLambda(LocalCaptureStoppedCallback)
152 Возвращает true
```

<a id="sym-516503"></a>

## USequencerToolsFunctionLibrary::RenderMovie::__anonabb6262b0202

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 146 · function

```
USequencerToolsFunctionLibrary::RenderMovie::__anonabb6262b0202(bool bSuccess)
```

Лямбда AST · строки 146–148

```
145 Захват лямбды — [OnFinishedCallback]
147 Вызывает OnFinishedCallback.ExecuteIfBound(bSuccess)
```

<a id="sym-516504"></a>

## USequencerToolsFunctionLibrary::CancelMovieRender

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 155 · function

```
void USequencerToolsFunctionLibrary::CancelMovieRender()
```

AST · строки 155–166

```
157 Объявляет — IMovieSceneCaptureDialogModule& MovieSceneCaptureModule = FModuleManager::Get().LoadModuleChecked<IMovieSceneCaptureDialogModule>("MovieSceneCaptureDialog");
158 Объявляет — TSharedPtr<FMovieSceneCaptureBase> CurrentCapture = MovieSceneCaptureModule.GetCurrentCapture();
159 Если (CurrentCapture.IsValid())
164   Вызывает CurrentCapture->Cancel()
```

<a id="sym-516505"></a>

## USequencerToolsFunctionLibrary::GetBoundObjects

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 168 · function

```
TArray<FSequencerBoundObjects> USequencerToolsFunctionLibrary::GetBoundObjects(UWorld * InWorld,ULevelSequence * InSequence,const TArray<FMovieSceneBindingProxy> & InBindings,const FSequencerScriptingRange & InRange)
```

AST · строки 168–193

```
170 Объявляет — ALevelSequenceActor* OutActor;
171 Объявляет — FMovieSceneSequencePlaybackSettings Settings;
172 Объявляет — FLevelSequenceCameraSettings CameraSettings;
174 Объявляет — ULevelSequencePlayer* Player = ULevelSequencePlayer::CreateLevelSequencePlayer(InWorld, InSequence, Settings, OutActor);
177 Объявляет — FFrameRate Resolution = InSequence->GetMovieScene()->GetTickResolution();
178 Объявляет — TRange<FFrameNumber> SpecifiedRange = InRange.ToNative(Resolution);
179 Вызывает Player->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(SpecifiedRange.GetLowerBoundValue().Value, EUpdatePositionMethod::Play))
181 Объявляет — FMovieSceneSequenceID SequenceId = Player->GetEvaluationState()->FindSequenceId(InSequence);
183 Объявляет — TArray<FSequencerBoundObjects> BoundObjects;
184 Перебор — for (FMovieSceneBindingProxy Binding : InBindings)
186   Объявляет — FMovieSceneObjectBindingID ObjectBinding = UE::MovieScene::FFixedObjectBindingID(Binding.BindingID, SequenceId);
187   Вызывает BoundObjects.Add(FSequencerBoundObjects(Binding, Player->GetBoundObjects(ObjectBinding)))
190 Вызывает Player->Stop()
191 Вызывает InWorld->DestroyActor(OutActor)
192 Возвращает BoundObjects
```

<a id="sym-516506"></a>

## USequencerToolsFunctionLibrary::GetObjectBindings

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 196 · function

```
TArray<FSequencerBoundObjects> USequencerToolsFunctionLibrary::GetObjectBindings(UWorld * InWorld,ULevelSequence * InSequence,const TArray<UObject * > & InObjects,const FSequencerScriptingRange & InRange)
```

AST · строки 196–224

```
198 Объявляет — ALevelSequenceActor* OutActor;
199 Объявляет — FMovieSceneSequencePlaybackSettings Settings;
200 Объявляет — FLevelSequenceCameraSettings CameraSettings;
202 Объявляет — ULevelSequencePlayer* Player = ULevelSequencePlayer::CreateLevelSequencePlayer(InWorld, InSequence, Settings, OutActor);
204 Объявляет — FFrameRate Resolution = InSequence->GetMovieScene()->GetTickResolution();
205 Объявляет — TRange<FFrameNumber> SpecifiedRange = InRange.ToNative(Resolution);
206 Вызывает Player->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(SpecifiedRange.GetLowerBoundValue().Value, EUpdatePositionMethod::Play))
208 Объявляет — TArray<FSequencerBoundObjects> BoundObjects;
210 Перебор — for (UObject* Object : InObjects)
212   Объявляет — TArray<FMovieSceneObjectBindingID> ObjectBindings = Player->GetObjectBindings(Object);
213   Перебор — for (FMovieSceneObjectBindingID ObjectBinding : ObjectBindings)
215     Объявляет — FMovieSceneSequenceID SequenceID = ObjectBinding.ResolveSequenceID(MovieSceneSequenceID::Root, *Player);
216     Объявляет — FMovieSceneBindingProxy Binding(ObjectBinding.GetGuid(), Player->GetEvaluationState()->FindSequence(SequenceID));
217     Вызывает BoundObjects.Add(FSequencerBoundObjects(Binding, TArray<UObject*>({ Object })))
221 Вызывает Player->Stop()
222 Вызывает InWorld->DestroyActor(OutActor)
223 Возвращает BoundObjects
```

<a id="sym-516507"></a>

## GatherDescendantBindings

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 226 · function

```
void GatherDescendantBindings(const FMovieSceneBindingProxy & Binding,UMovieSceneSequence * Sequence,TArray<FMovieSceneBindingProxy> & AllBindings)
```

AST · строки 226–240

```
228 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
230 Цикл — for (int32 Index = 0; Index < MovieScene->GetPossessableCount(); ++Index)
232   Объявляет — FMovieScenePossessable& Possessable = MovieScene->GetPossessable(Index);
233   Если (Possessable.GetParent() == Binding.BindingID)
235     Объявляет — FMovieSceneBindingProxy ChildBinding(Possessable.GetGuid(), Sequence);
236     Вызывает AllBindings.Add(ChildBinding)
237     Вызывает GatherDescendantBindings(ChildBinding, Sequence, AllBindings)
```

<a id="sym-516508"></a>

## ExportFBXInternal

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 242 · function

```
bool ExportFBXInternal(const FSequencerExportFBXParams & InParams,UMovieSceneSequencePlayer * Player)
```

AST · строки 242–327

```
244 Объявляет — UWorld* World = InParams.World;
245 Объявляет — UMovieSceneSequence* Sequence = InParams.Sequence;
246 Объявляет — UMovieSceneSequence* RootSequence = InParams.RootSequence;
247 Объявляет — TArray<FMovieSceneBindingProxy> BindingProxies = InParams.Bindings;
248 Объявляет — TArray<UMovieSceneTrack*> Tracks = InParams.Tracks;
249 Объявляет — UFbxExportOption* OverrideOptions = InParams.OverrideOptions;
250 Объявляет — FString FBXFileName = InParams.FBXFileName;
252 Если (!RootSequence)
254   Записывает в RootSequence значение Sequence
257 Если (!RootSequence)
259   Возвращает false
262 Объявляет — UnFbx::FFbxExporter* Exporter = UnFbx::FFbxExporter::GetInstance();
264 Вызывает Exporter->SetExportOptionsOverride(OverrideOptions)
266 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
268 Объявляет — TArray<FMovieSceneBindingProxy> AllBindings;
269 Перебор — for (const FMovieSceneBindingProxy& Binding : BindingProxies)
271   Вызывает AllBindings.Add(Binding)
273   Вызывает GatherDescendantBindings(Binding, Sequence, AllBindings)
276 Объявляет — TArray<FGuid> Bindings;
277 Перебор — for (const FMovieSceneBindingProxy& Proxy : AllBindings)
279   Если (Proxy.Sequence == Sequence)
281     Вызывает Bindings.Add(Proxy.BindingID)
285 Объявляет — FMovieSceneEvaluationState* State = Player->GetEvaluationState();
286 Вызывает State->AssignSequence(MovieSceneSequenceID::Root, *RootSequence, *Player)
287 Объявляет — FMovieSceneSequenceIDRef Template = State->FindSequenceId(Sequence);
288 Объявляет — UnFbx::FFbxExporter::FLevelSequenceNodeNameAdapter NodeNameAdapter(MovieScene, Player, Template);
290 Объявляет — FMovieSceneSequenceHierarchy Hierarchy = FMovieSceneSequenceHierarchy();
291 Вызывает UMovieSceneCompiledDataManager::CompileHierarchy(RootSequence, &Hierarchy, EMovieSceneServerClientMask::All)
293 Объявляет — const FMovieSceneSubSequenceData* SubSequenceData = Hierarchy.FindSubData(Template);
294 Объявляет — FMovieSceneSequenceTransform RootToLocalTransform;
296 Объявляет — FFrameTime StartTime = FFrameRate::TransformTime(UE::MovieScene::DiscreteInclusiveLower(MovieScene->GetPlaybackRange()).Value, MovieScene->GetTickResolution(), MovieScene->GetDisplayRate());
298 Если (SubSequenceData)
300   Записывает в RootToLocalTransform значение SubSequenceData->RootToSequenceTransform
301   Записывает в StartTime значение RootToLocalTransform.Inverse().TryTransformTime(UE::MovieScene::DiscreteInclusiveLower(SubSequenceData->PlayRange.Value)).Get(StartTime)
304 Объявляет — bool bDidExport = false;
307 Объявляет — FAllSpawnableRestoreState SpawnableRestoreState(Player->GetSharedPlaybackState().ToSharedPtr(), MovieScene);
309 Если (SpawnableRestoreState.bWasChanged)
312   Вызывает Player->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(StartTime, EUpdatePositionMethod::Play))
315 Объявляет — FAnimExportSequenceParameters AESP;
316 Записывает в AESP.Player значение Player
317 Записывает в AESP.RootToLocalTransform значение RootToLocalTransform
318 Записывает в AESP.MovieSceneSequence значение Sequence
319 Записывает в AESP.RootMovieSceneSequence значение RootSequence
320 Записывает в bDidExport значение MovieSceneToolHelpers::ExportFBX(World, AESP, Bindings, Tracks, NodeNameAdapter, Template, FBXFileName)
323 Вызывает Player->Stop()
324 Вызывает Exporter->SetExportOptionsOverride(nullptr)
326 Возвращает bDidExport
```

<a id="sym-516509"></a>

## USequencerToolsFunctionLibrary::ExportLevelSequenceFBX

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 329 · function

```
bool USequencerToolsFunctionLibrary::ExportLevelSequenceFBX(const FSequencerExportFBXParams & InParams)
```

AST · строки 329–353

```
331 Объявляет — ALevelSequenceActor* OutActor;
332 Объявляет — FMovieSceneSequencePlaybackSettings Settings;
333 Объявляет — FLevelSequenceCameraSettings CameraSettings;
335 Объявляет — ULevelSequence* RootSequence = InParams.RootSequence;
336 Если (!RootSequence)
338   Записывает в RootSequence значение InParams.Sequence
341 Если (!RootSequence)
343   Вызывает FFrame::KismetExecutionMessage(TEXT("Cannot export level sequence. Sequence is invalid."), ELogVerbosity::Error)
344   Возвращает false
347 Объявляет — ULevelSequencePlayer* Player = ULevelSequencePlayer::CreateLevelSequencePlayer(InParams.World, RootSequence, Settings, OutActor);
349 Объявляет — bool bSuccess = ExportFBXInternal(InParams, Player);
350 Вызывает InParams.World->DestroyActor(OutActor)
352 Возвращает bSuccess
```

<a id="sym-516510"></a>

## GetSkelMeshComponent

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 355 · function

```
USkeletalMeshComponent * GetSkelMeshComponent(IMovieScenePlayer * Player,const FMovieSceneBindingProxy & Binding)
```

AST · строки 355–380

```
357 Объявляет — FMovieSceneSequenceIDRef Template = MovieSceneSequenceID::Root;
358 Перебор — for (TWeakObjectPtr<UObject> RuntimeObject : Player->FindBoundObjects(Binding.BindingID, Template))
361   Если (AActor* Actor = Cast<AActor>(RuntimeObject.Get()))
363     Перебор — for (UActorComponent* Component : Actor->GetComponents())
365       Если (USkeletalMeshComponent* SkeletalMeshComp = Cast<USkeletalMeshComponent>(Component))
367         Возвращает SkeletalMeshComp
371   Иначе
371     Если (USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(RuntimeObject.Get()))
373       Если (SkeletalMeshComponent->GetSkeletalMeshAsset())
375         Возвращает SkeletalMeshComponent
379 Возвращает nullptr
```

<a id="sym-516511"></a>

## USequencerToolsFunctionLibrary::ExportAnimSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 382 · function

```
bool USequencerToolsFunctionLibrary::ExportAnimSequence(UWorld * World,ULevelSequence * Sequence,UAnimSequence * AnimSequence,UAnimSeqExportOption * ExportOptions,const FMovieSceneBindingProxy & Binding,bool bCreateLink)
```

AST · строки 382–386

```
384 Объявляет — FCheckCanCompleteDelegate EmptyDelegate;
385 Возвращает ExportAnimSequenceWaitForDelegate(World, Sequence, AnimSequence, ExportOptions, Binding, bCreateLink, EmptyDelegate)
```

<a id="sym-516512"></a>

## USequencerToolsFunctionLibrary::ExportAnimSequenceWaitForDelegate

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 388 · function

```
bool USequencerToolsFunctionLibrary::ExportAnimSequenceWaitForDelegate(UWorld * World,ULevelSequence * Sequence,UAnimSequence * AnimSequence,UAnimSeqExportOption * ExportOptions,const FMovieSceneBindingProxy & Binding,bool bCreateLink,const FCheckCanCompleteDelegate Delegate)
```

AST · строки 388–467

```
390 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
391 Если (Binding.Sequence != Sequence || !AnimSequence)
393   Возвращает false
396 Объявляет — ALevelSequenceActor* OutActor;
397 Объявляет — FMovieSceneSequencePlaybackSettings Settings;
398 Объявляет — FLevelSequenceCameraSettings CameraSettings;
399 Объявляет — FMovieSceneSequenceIDRef Template = MovieSceneSequenceID::Root;
400 Объявляет — FMovieSceneSequenceTransform RootToLocalTransform;
401 Объявляет — ULevelSequencePlayer* Player = ULevelSequencePlayer::CreateLevelSequencePlayer(World, Sequence, Settings, OutActor);
403 Объявляет — bool bResult = false;
405 Объявляет — FAllSpawnableRestoreState SpawnableRestoreState(Player->GetSharedPlaybackState().ToSharedPtr(), MovieScene);
407 Если (SpawnableRestoreState.bWasChanged)
410   Объявляет — FFrameTime StartTime = FFrameRate::TransformTime(UE::MovieScene::DiscreteInclusiveLower(MovieScene->GetPlaybackRange()).Value, MovieScene->GetTickResolution(), MovieScene->GetDisplayRate());
411   Вызывает Player->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(StartTime, EUpdatePositionMethod::Play))
414   Записывает в ExportOptions->bTransactRecording значение false
417 Объявляет — auto CompleteExport = [Player, Binding, AnimSequence, RootToLocalTransform, Sequence, ExportOptions, World, OutActor, bCreateLink]() { bool bResult = false; if (Player && AnimSequence && Sequence && ExportOptions && World) { USkeletalMeshComponent* SkeletalMeshComp = GetSkelMeshComponent(Player, Binding); if (SkeletalMeshComp && SkeletalMeshComp->GetSkeletalMeshAsset() && SkeletalMeshComp->GetSkeletalMeshAsset()->GetSkeleton()) { AnimSequence->SetSkeleton(SkeletalMeshComp->GetSkeletalMeshAsset()->GetSkeleton()); FAnimExportSequenceParameters AESQ; AESQ.Player = Player; AESQ.RootToLocalTransform = RootToLocalTransform; AESQ.MovieSceneSequence = Sequence; AESQ.RootMovieSceneSequence = Sequence; bResult = MovieSceneToolHelpers::ExportToAnimSequence(AnimSequence, ExportOptions, AESQ, SkeletalMeshComp); } else { UE_LOGF(LogSequencerTools, Warning, "USequencerToolsFunctionLibrary::ExportAnimSequence: No skel mesh found in Sequencer"); bResult = false; } Player->Stop(); World->DestroyActor(OutActor); } else { UE_LOGF(LogSequencerTools, Warning, "USequencerToolsFunctionLibrary::ExportAnimSequence: One or more of the completion lambda's captured parameters are invalid."); bResult = false; } // create the link to the anim sequence if (bResult && bCreateLink) { return LinkAnimSequence(Sequence, AnimSequence, ExportOptions, Binding); } return bResult; };
458 Если (Delegate.IsBound())
460   Вызывает SequencerToolsPrivate::WaitUntil(Delegate, CompleteExport, World)
461   Возвращает true
463 Иначе
465   Возвращает CompleteExport()
```

<a id="sym-516513"></a>

## USequencerToolsFunctionLibrary::ExportAnimSequenceWaitForDelegate::__anonabb6262b0302

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 418 · function

```
USequencerToolsFunctionLibrary::ExportAnimSequenceWaitForDelegate::__anonabb6262b0302()
```

Лямбда AST · строки 418–456

```
417 Захват лямбды — [Player, Binding, AnimSequence, RootToLocalTransform, Sequence, ExportOptions, World, OutActor, bCreateLink]
419 Объявляет — bool bResult = false;
421 Если (Player && AnimSequence && Sequence && ExportOptions && World)
423   Объявляет — USkeletalMeshComponent* SkeletalMeshComp = GetSkelMeshComponent(Player, Binding);
424   Если (SkeletalMeshComp && SkeletalMeshComp->GetSkeletalMeshAsset() && SkeletalMeshComp->GetSkeletalMeshAsset()->GetSkeleton())
426     Вызывает AnimSequence->SetSkeleton(SkeletalMeshComp->GetSkeletalMeshAsset()->GetSkeleton())
427     Объявляет — FAnimExportSequenceParameters AESQ;
428     Записывает в AESQ.Player значение Player
429     Записывает в AESQ.RootToLocalTransform значение RootToLocalTransform
430     Записывает в AESQ.MovieSceneSequence значение Sequence
431     Записывает в AESQ.RootMovieSceneSequence значение Sequence
432     Записывает в bResult значение MovieSceneToolHelpers::ExportToAnimSequence(AnimSequence, ExportOptions, AESQ, SkeletalMeshComp)
434   Иначе
436     Вызывает UE_LOGF(LogSequencerTools, Warning, "USequencerToolsFunctionLibrary::ExportAnimSequence: No skel mesh found in Sequencer")
437     Записывает в bResult значение false
440   Вызывает Player->Stop()
441   Вызывает World->DestroyActor(OutActor)
443 Иначе
445   Вызывает UE_LOGF(LogSequencerTools, Warning, "USequencerToolsFunctionLibrary::ExportAnimSequence: One or more of the completion lambda's captured parameters are invalid.")
446   Записывает в bResult значение false
450 Если (bResult && bCreateLink)
452   Возвращает LinkAnimSequence(Sequence, AnimSequence, ExportOptions, Binding)
455 Возвращает bResult
```

<a id="sym-516514"></a>

## USequencerToolsFunctionLibrary::ClearLinkedAnimSequences

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 469 · function

```
void USequencerToolsFunctionLibrary::ClearLinkedAnimSequences(ULevelSequence * LevelSequence)
```

AST · строки 469–501

```
471 Если (LevelSequence)
473   Если (IInterface_AssetUserData* LevelSequenceUserDataInterface = Cast< IInterface_AssetUserData >(LevelSequence))
475     Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = LevelSequenceUserDataInterface->GetAssetUserData< ULevelSequenceAnimSequenceLink >();
476     Если (LevelAnimLink)
478       Цикл — for (int32 Index = 0; Index < LevelAnimLink->AnimSequenceLinks.Num(); ++Index)
480         Объявляет — FLevelSequenceAnimSequenceLinkItem& LevelAnimLinkItem = LevelAnimLink->AnimSequenceLinks[Index];
481         Если (UAnimSequence* AnimSequence = LevelAnimLinkItem.ResolveAnimSequence())
483           Если (IInterface_AssetUserData* AnimAssetUserData = Cast< IInterface_AssetUserData >(AnimSequence))
485             Объявляет — UAnimSequenceLevelSequenceLink* AnimLevelLink = AnimAssetUserData->GetAssetUserData< UAnimSequenceLevelSequenceLink >();
486             Если (AnimLevelLink)
488               Объявляет — ULevelSequence* AnimLevelSequence = AnimLevelLink->ResolveLevelSequence();
489               Если (AnimLevelSequence && AnimLevelSequence == LevelSequence)
491                 Вызывает AnimAssetUserData->RemoveUserDataOfClass(UAnimSequenceLevelSequenceLink::StaticClass())
497       Вызывает LevelSequenceUserDataInterface->RemoveUserDataOfClass(ULevelSequenceAnimSequenceLink::StaticClass())
```

<a id="sym-516515"></a>

## USequencerToolsFunctionLibrary::LinkAnimSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 503 · function

```
bool USequencerToolsFunctionLibrary::LinkAnimSequence(ULevelSequence * Sequence,UAnimSequence * AnimSequence,const UAnimSeqExportOption * ExportOptions,const FMovieSceneBindingProxy & Binding)
```

AST · строки 503–621

```
505 Если (!Sequence || !AnimSequence || !ExportOptions || Binding.Sequence != Sequence)
507   Возвращает false
510 Если (Sequence && Sequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()) && AnimSequence->GetClass()->ImplementsInterface(UInterface_AssetUserData::StaticClass()))
513   Вызывает Sequence->Modify()
514   Вызывает AnimSequence->Modify()
515   Если (IInterface_AssetUserData* AnimAssetUserData = Cast< IInterface_AssetUserData >(AnimSequence))
517     Объявляет — UAnimSequenceLevelSequenceLink* AnimLevelLink = AnimAssetUserData->GetAssetUserData< UAnimSequenceLevelSequenceLink >();
518     Если (!AnimLevelLink)
520       Записывает в AnimLevelLink значение NewObject<UAnimSequenceLevelSequenceLink>(AnimSequence, NAME_None, RF_Public | RF_Transactional)
521       Вызывает AnimAssetUserData->AddAssetUserData(AnimLevelLink)
524     Вызывает AnimLevelLink->SetLevelSequence(Sequence)
525     Записывает в AnimLevelLink->SkelTrackGuid значение Binding.BindingID
527   Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(Sequence))
529     Объявляет — bool bAddItem = true;
530     Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData< ULevelSequenceAnimSequenceLink >();
531     Если (LevelAnimLink)
533       Перебор — for (FLevelSequenceAnimSequenceLinkItem& LevelAnimLinkItem : LevelAnimLink->AnimSequenceLinks)
535         Если (LevelAnimLinkItem.IsEqual(Binding.BindingID, ExportOptions->bUseCustomTimeRange, ExportOptions->CustomStartFrame, ExportOptions->CustomEndFrame, ExportOptions->CustomDisplayRate, ExportOptions->bUseCustomFrameRate, ExportOptions->CustomFrameRate))
539           Записывает в bAddItem значение false
540           Объявляет — UAnimSequence* OtherAnimSequence = LevelAnimLinkItem.ResolveAnimSequence();
542           Если (OtherAnimSequence != AnimSequence)
544             Если (IInterface_AssetUserData* OtherAnimAssetUserData = Cast< IInterface_AssetUserData >(OtherAnimSequence))
546               Объявляет — UAnimSequenceLevelSequenceLink* OtherAnimLevelLink = OtherAnimAssetUserData->GetAssetUserData< UAnimSequenceLevelSequenceLink >();
547               Если (OtherAnimLevelLink)
549                 Вызывает OtherAnimSequence->Modify()
550                 Вызывает OtherAnimAssetUserData->RemoveUserDataOfClass(UAnimSequenceLevelSequenceLink::StaticClass())
554           Записывает в LevelAnimLinkItem.PathToAnimSequence значение FSoftObjectPath(AnimSequence)
555           Записывает в LevelAnimLinkItem.bSetRetargetSourceAsset значение ExportOptions->bSetRetargetSourceAsset
556           Записывает в LevelAnimLinkItem.bExportMorphTargets значение ExportOptions->bExportMorphTargets
557           Записывает в LevelAnimLinkItem.bExportAttributeCurves значение ExportOptions->bExportAttributeCurves
558           Записывает в LevelAnimLinkItem.bExportMaterialCurves значение ExportOptions->bExportMaterialCurves
559           Записывает в LevelAnimLinkItem.bSkipCurvesWithZeroValue значение ExportOptions->bSkipCurvesWithZeroValue
560           Записывает в LevelAnimLinkItem.bExportTransforms значение ExportOptions->bExportTransforms
561           Записывает в LevelAnimLinkItem.Interpolation значение ExportOptions->Interpolation
562           Записывает в LevelAnimLinkItem.CurveInterpolation значение ExportOptions->CurveInterpolation
563           Записывает в LevelAnimLinkItem.bRecordInWorldSpace значение ExportOptions->bRecordInWorldSpace
564           Записывает в LevelAnimLinkItem.bEvaluateAllSkeletalMeshComponents значение ExportOptions->bEvaluateAllSkeletalMeshComponents
566           Записывает в LevelAnimLinkItem.IncludeAnimationNames значение ExportOptions->IncludeAnimationNames
567           Записывает в LevelAnimLinkItem.ExcludeAnimationNames значение ExportOptions->ExcludeAnimationNames
568           Записывает в LevelAnimLinkItem.bRemoveExcludedCurves значение ExportOptions->bRemoveExcludedCurves
569           Записывает в LevelAnimLinkItem.WarmUpFrames значение ExportOptions->WarmUpFrames
570           Записывает в LevelAnimLinkItem.DelayBeforeStart значение ExportOptions->DelayBeforeStart
571           Записывает в LevelAnimLinkItem.bUseCustomTimeRange значение ExportOptions->bUseCustomTimeRange
572           Записывает в LevelAnimLinkItem.CustomStartFrame значение ExportOptions->CustomStartFrame
573           Записывает в LevelAnimLinkItem.CustomEndFrame значение ExportOptions->CustomEndFrame
574           Записывает в LevelAnimLinkItem.CustomDisplayRate значение ExportOptions->CustomDisplayRate
575           Записывает в LevelAnimLinkItem.bUseCustomFrameRate значение ExportOptions->bUseCustomFrameRate
576           Записывает в LevelAnimLinkItem.CustomFrameRate значение ExportOptions->CustomFrameRate
579           Выходит из ближайшего цикла или switch — break;
583     Иначе
585       Записывает в LevelAnimLink значение NewObject<ULevelSequenceAnimSequenceLink>(Sequence, NAME_None, RF_Public | RF_Transactional)
587     Если (bAddItem == true)
589       Объявляет — FLevelSequenceAnimSequenceLinkItem LevelAnimLinkItem;
590       Записывает в LevelAnimLinkItem.SkelTrackGuid значение Binding.BindingID
591       Записывает в LevelAnimLinkItem.PathToAnimSequence значение FSoftObjectPath(AnimSequence)
592       Записывает в LevelAnimLinkItem.bSetRetargetSourceAsset значение ExportOptions->bSetRetargetSourceAsset
593       Записывает в LevelAnimLinkItem.bExportMorphTargets значение ExportOptions->bExportMorphTargets
594       Записывает в LevelAnimLinkItem.bExportAttributeCurves значение ExportOptions->bExportAttributeCurves
595       Записывает в LevelAnimLinkItem.Interpolation значение ExportOptions->Interpolation
596       Записывает в LevelAnimLinkItem.CurveInterpolation значение ExportOptions->CurveInterpolation
597       Записывает в LevelAnimLinkItem.bExportMaterialCurves значение ExportOptions->bExportMaterialCurves
598       Записывает в LevelAnimLinkItem.bSkipCurvesWithZeroValue значение ExportOptions->bSkipCurvesWithZeroValue
599       Записывает в LevelAnimLinkItem.bExportTransforms значение ExportOptions->bExportTransforms
600       Записывает в LevelAnimLinkItem.bRecordInWorldSpace значение ExportOptions->bRecordInWorldSpace
601       Записывает в LevelAnimLinkItem.bEvaluateAllSkeletalMeshComponents значение ExportOptions->bEvaluateAllSkeletalMeshComponents
603       Записывает в LevelAnimLinkItem.IncludeAnimationNames значение ExportOptions->IncludeAnimationNames
604       Записывает в LevelAnimLinkItem.ExcludeAnimationNames значение ExportOptions->ExcludeAnimationNames
605       Записывает в LevelAnimLinkItem.bRemoveExcludedCurves значение ExportOptions->bRemoveExcludedCurves
606       Записывает в LevelAnimLinkItem.WarmUpFrames значение ExportOptions->WarmUpFrames
607       Записывает в LevelAnimLinkItem.DelayBeforeStart значение ExportOptions->DelayBeforeStart
608       Записывает в LevelAnimLinkItem.bUseCustomTimeRange значение ExportOptions->bUseCustomTimeRange
609       Записывает в LevelAnimLinkItem.CustomStartFrame значение ExportOptions->CustomStartFrame
610       Записывает в LevelAnimLinkItem.CustomEndFrame значение ExportOptions->CustomEndFrame
611       Записывает в LevelAnimLinkItem.CustomDisplayRate значение ExportOptions->CustomDisplayRate
612       Записывает в LevelAnimLinkItem.bUseCustomFrameRate значение ExportOptions->bUseCustomFrameRate
613       Записывает в LevelAnimLinkItem.CustomFrameRate значение ExportOptions->CustomFrameRate
615       Вызывает LevelAnimLink->AnimSequenceLinks.Add(LevelAnimLinkItem)
616       Вызывает AssetUserDataInterface->AddAssetUserData(LevelAnimLink)
620 Возвращает true
```

<a id="sym-516516"></a>

## USequencerToolsFunctionLibrary::GetLevelSequenceLinkFromAnimSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 623 · function

```
UAnimSequenceLevelSequenceLink * USequencerToolsFunctionLibrary::GetLevelSequenceLinkFromAnimSequence(UAnimSequence * InAnimSequence)
```

AST · строки 623–631

```
625 Если (IInterface_AssetUserData* AnimAssetUserData = Cast< IInterface_AssetUserData >(InAnimSequence))
627   Объявляет — UAnimSequenceLevelSequenceLink* AnimLevelLink = AnimAssetUserData->GetAssetUserData< UAnimSequenceLevelSequenceLink >();
628   Возвращает AnimLevelLink
630 Возвращает nullptr
```

<a id="sym-516517"></a>

## USequencerToolsFunctionLibrary::GetAnimSequenceLinkFromLevelSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 633 · function

```
ULevelSequenceAnimSequenceLink * USequencerToolsFunctionLibrary::GetAnimSequenceLinkFromLevelSequence(ULevelSequence * InLevelSequence)
```

AST · строки 633–641

```
635 Если (IInterface_AssetUserData* AssetUserDataInterface = Cast< IInterface_AssetUserData >(InLevelSequence))
637   Объявляет — ULevelSequenceAnimSequenceLink* LevelAnimLink = AssetUserDataInterface->GetAssetUserData< ULevelSequenceAnimSequenceLink >();
638   Возвращает LevelAnimLink
640 Возвращает nullptr
```

<a id="sym-516518"></a>

## AddActors

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 643 · function

```
TArray<FGuid> AddActors(UWorld * World,UMovieSceneSequence * InSequence,UMovieScene * InMovieScene,IMovieScenePlayer * Player,FMovieSceneSequenceIDRef TemplateID,const TArray<TWeakObjectPtr<AActor>> & InActors)
```

AST · строки 643–675

```
645 Объявляет — TArray<FGuid> PossessableGuids;
647 Если (InMovieScene->IsReadOnly())
649   Возвращает PossessableGuids
652 Перебор — for (TWeakObjectPtr<AActor> WeakActor : InActors)
654   Если (AActor* Actor = WeakActor.Get())
656     Объявляет — FGuid ExistingGuid = Player->FindObjectId(*Actor, TemplateID);
657     Если (!ExistingGuid.IsValid())
659       Вызывает InMovieScene->Modify()
660       Объявляет — const FGuid PossessableGuid = InMovieScene->AddPossessable(Actor->GetActorLabel(), Actor->GetClass());
661       Вызывает PossessableGuids.Add(PossessableGuid)
662       Вызывает InSequence->BindPossessableObject(PossessableGuid, *Actor, World)
663       Вызывает InMovieScene->FindPossessable(PossessableGuid)->FixupPossessedObjectClass(InSequence, World)
667       Если (Actor->IsA<ACameraActor>())
669         Вызывает MovieSceneToolHelpers::CreateCameraCutSectionForCamera(InMovieScene, PossessableGuid, 0)
674 Возвращает PossessableGuids
```

<a id="sym-516519"></a>

## ImportFBXCamera

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 678 · function

```
void ImportFBXCamera(UnFbx::FFbxImporter * FbxImporter,UWorld * World,UMovieSceneSequence * Sequence,UMovieScene * InMovieScene,IMovieScenePlayer * Player,FMovieSceneSequenceIDRef TemplateID,TMap<FGuid,FString> & InObjectBindingMap,bool bMatchByNameOnly,bool bCreateCameras)
```

AST · строки 678–759

```
680 Если (bCreateCameras)
682   Объявляет — TArray<FbxCamera*> AllCameras;
683   Вызывает MovieSceneToolHelpers::GetCameras(FbxImporter->Scene->GetRootNode(), AllCameras)
686   Объявляет — TArray<FbxCamera*> UnmatchedCameras;
687   Перебор — for (auto Camera : AllCameras)
689     Объявляет — FString NodeName = MovieSceneToolHelpers::GetCameraName(Camera);
691     Объявляет — bool bMatched = false;
692     Перебор — for (auto InObjectBinding : InObjectBindingMap)
694       Объявляет — FString ObjectName = InObjectBinding.Value;
695       Если (ObjectName == NodeName)
698         Объявляет — bool bFoundBoundObject = false;
699         Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = Player->FindBoundObjects(InObjectBinding.Key, TemplateID);
700         Перебор — for (auto BoundObject : BoundObjects)
702           Если (BoundObject.IsValid())
704             Записывает в bFoundBoundObject значение true
705             Выходит из ближайшего цикла или switch — break;
711     Если (!bMatched)
713       Вызывает UnmatchedCameras.Add(Camera)
718   Если (UnmatchedCameras.Num() != 0)
720     Вызывает InObjectBindingMap.Reset()
721     Записывает в bMatchByNameOnly значение true
725   Перебор — for (auto UnmatchedCamera : UnmatchedCameras)
727     Объявляет — FString CameraName = MovieSceneToolHelpers::GetCameraName(UnmatchedCamera);
729     Объявляет — AActor* NewCamera = nullptr;
730     Если (UnmatchedCamera->GetApertureMode() == FbxCamera::eFocalLength)
732       Объявляет — FActorSpawnParameters SpawnParams;
733       Записывает в NewCamera значение World->SpawnActor<ACineCameraActor>(SpawnParams)
734       Вызывает NewCamera->SetActorLabel(*CameraName)
736     Иначе
738       Объявляет — FActorSpawnParameters SpawnParams;
739       Записывает в NewCamera значение World->SpawnActor<ACameraActor>(SpawnParams)
740       Вызывает NewCamera->SetActorLabel(*CameraName)
744     Вызывает MovieSceneToolHelpers::CopyCameraProperties(UnmatchedCamera, NewCamera)
746     Объявляет — TArray<TWeakObjectPtr<AActor> > NewCameras;
747     Вызывает NewCameras.Add(NewCamera)
748     Объявляет — TArray<FGuid> NewCameraGuids = AddActors(World, Sequence,InMovieScene, Player, TemplateID,NewCameras);
750     Если (NewCameraGuids.Num())
752       Вызывает InObjectBindingMap.Add(NewCameraGuids[0])
753       Записывает в InObjectBindingMap[NewCameraGuids[0]] значение CameraName
758 Вызывает MovieSceneToolHelpers::ImportFBXCameraToExisting(FbxImporter, Sequence, Player, TemplateID, InObjectBindingMap, bMatchByNameOnly, true)
```

<a id="sym-516520"></a>

## ImportFBXInternal

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 761 · function

```
bool ImportFBXInternal(UWorld * World,UMovieSceneSequence * Sequence,const TArray<FMovieSceneBindingProxy> & InBindings,UMovieSceneUserImportFBXSettings * ImportFBXSettings,const FString & ImportFilename,UMovieSceneSequencePlayer * Player)
```

AST · строки 761–813

```
763 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
764 Если (!MovieScene || MovieScene->IsReadOnly())
766   Возвращает false
769 Объявляет — TArray<FMovieSceneBindingProxy> AllBindings;
770 Перебор — for (const FMovieSceneBindingProxy& Binding : InBindings)
772   Вызывает AllBindings.Add(Binding)
774   Вызывает GatherDescendantBindings(Binding, Sequence, AllBindings)
777 Объявляет — TMap<FGuid, FString> ObjectBindingMap;
778 Перебор — for (const FMovieSceneBindingProxy& Binding : AllBindings)
780   Объявляет — FString Name = MovieScene->GetObjectDisplayName(Binding.BindingID).ToString();
781   Вызывает ObjectBindingMap.Add(Binding.BindingID, Name)
784 Объявляет — FFBXInOutParameters InOutParams;
785 Если (!MovieSceneToolHelpers::ReadyFBXForImport(ImportFilename, ImportFBXSettings, InOutParams))
787   Возвращает false
790 Объявляет — const bool bMatchByNameOnly = ImportFBXSettings->bMatchByNameOnly;
792 Объявляет — UnFbx::FFbxImporter* FbxImporter = UnFbx::FFbxImporter::GetInstance();
794 Объявляет — bool bResult = false;
795 Объявляет — FScopedTransaction ImportFBXTransaction(NSLOCTEXT("Sequencer", "ImportFBX", "Import FBX"));
797 Объявляет — FAllSpawnableRestoreState SpawnableRestoreState(Player->GetSharedPlaybackState().ToSharedPtr(), MovieScene);
799 Если (SpawnableRestoreState.bWasChanged)
802   Объявляет — FFrameTime StartTime = FFrameRate::TransformTime(UE::MovieScene::DiscreteInclusiveLower(MovieScene->GetPlaybackRange()).Value, MovieScene->GetTickResolution(), MovieScene->GetDisplayRate());
803   Вызывает Player->SetPlaybackPosition(FMovieSceneSequencePlaybackParams(StartTime, EUpdatePositionMethod::Play))
806 Вызывает ImportFBXCamera(FbxImporter, World, Sequence, MovieScene, Player, MovieSceneSequenceID::Root, ObjectBindingMap, bMatchByNameOnly, ImportFBXSettings->bCreateCameras)
808 Записывает в bResult значение MovieSceneToolHelpers::ImportFBXIfReady(World, Sequence, Player, MovieSceneSequenceID::Root, ObjectBindingMap, ImportFBXSettings, InOutParams)
811 Вызывает Player->Stop()
812 Возвращает bResult
```

<a id="sym-516521"></a>

## USequencerToolsFunctionLibrary::ImportLevelSequenceFBX

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 815 · function

```
bool USequencerToolsFunctionLibrary::ImportLevelSequenceFBX(UWorld * World,ULevelSequence * Sequence,const TArray<FMovieSceneBindingProxy> & InBindings,UMovieSceneUserImportFBXSettings * ImportFBXSettings,const FString & ImportFilename,ALevelSequenceActor * ActorContext)
```

AST · строки 815–829

```
817 Объявляет — ALevelSequenceActor* OutActor = nullptr;
818 Объявляет — FMovieSceneSequencePlaybackSettings Settings;
819 Объявляет — FLevelSequenceCameraSettings CameraSettings;
820 Объявляет — ULevelSequencePlayer* Player = ActorContext ? ActorContext->GetSequencePlayer() : ULevelSequencePlayer::CreateLevelSequencePlayer(World, Sequence, Settings, OutActor);
822 Объявляет — bool bSuccess = ImportFBXInternal(World, Sequence, InBindings, ImportFBXSettings, ImportFilename, Player);
823 Если (OutActor)
825   Вызывает World->DestroyActor(OutActor)
828 Возвращает bSuccess
```

<a id="sym-516522"></a>

## USequencerToolsFunctionLibrary::ImportFBXToControlRig

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 831 · function

```
bool USequencerToolsFunctionLibrary::ImportFBXToControlRig(UWorld * World,ULevelSequence * Sequence,const FString & ControlRigTrackName,const TArray<FString> & ControlRigNames,UMovieSceneUserImportFBXControlRigSettings * ImportFBXControlRigSettings,const FString & ImportFilename)
```

AST · строки 831–888

```
835 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
836 Если (!MovieScene || MovieScene->IsReadOnly())
838   Возвращает false
841 Объявляет — bool bValid = false;
843 Объявляет — const TArray<FMovieSceneBinding>& Bindings = ((const UMovieScene*)MovieScene)->GetBindings();
847 Перебор — for (const FMovieSceneBinding& Binding : Bindings)
849   Если (MovieScene->GetObjectDisplayName(Binding.GetObjectGuid()).ToString() == ControlRigTrackName)
852     Объявляет — ALevelSequenceActor* OutActor;
853     Объявляет — FMovieSceneSequencePlaybackSettings Settings;
854     Объявляет — FLevelSequenceCameraSettings CameraSettings;
855     Объявляет — ULevelSequencePlayer* Player = ULevelSequencePlayer::CreateLevelSequencePlayer(World, Sequence, Settings, OutActor);
857     Объявляет — const TArray<UMovieSceneTrack*>& Tracks = Binding.GetTracks();
858     Объявляет — TArray<FName> SelectedControls;
859     Перебор — for (UMovieSceneTrack* Track : Tracks)
861       Объявляет — INodeAndChannelMappings* ChannelMapping = Cast<INodeAndChannelMappings>(Track);
862       Если (ChannelMapping)
864         Объявляет — TArray<FRigControlFBXNodeAndChannels>* NodeAndChannels = ChannelMapping->GetNodeAndChannelMappings(nullptr);
866         Перебор — for (const FString& StringName : ControlRigNames)
868           Объявляет — FName Name(*StringName);
869           Вызывает SelectedControls.Add(Name)
872         Записывает в bValid значение MovieSceneToolHelpers::ImportFBXIntoControlRigChannels(MovieScene,ImportFilename, ImportFBXControlRigSettings, NodeAndChannels, SelectedControls, MovieScene->GetTickResolution())
875         Если (NodeAndChannels)
877           Операция — delete NodeAndChannels
881     Возвращает bValid
885 Возвращает false
```

<a id="sym-516523"></a>

## USequencerToolsFunctionLibrary::ExportFBXFromControlRig

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 890 · function

```
bool USequencerToolsFunctionLibrary::ExportFBXFromControlRig(ULevelSequence * Sequence,const FString & ActorWithControlRigTrack,const UMovieSceneUserExportFBXControlRigSettings * ExportFBXControlRigSettings)
```

AST · строки 890–933

```
894 Объявляет — bool bValid = false;
896 Если (!Sequence || !ExportFBXControlRigSettings)
898   Возвращает false
901 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
902 Если (!MovieScene || MovieScene->IsReadOnly())
904   Возвращает false
907 Объявляет — const TArray<FMovieSceneBinding>& Bindings = ((const UMovieScene*)MovieScene)->GetBindings();
908 Перебор — for (const FMovieSceneBinding& Binding : Bindings)
910   Если (MovieScene->GetObjectDisplayName(Binding.GetObjectGuid()).ToString() != ActorWithControlRigTrack)
912     Переходит к следующей итерации — continue;
915   Перебор — for (UMovieSceneTrack* Track : Binding.GetTracks())
917     Объявляет — INodeAndChannelMappings* ChannelMapping = Cast<INodeAndChannelMappings>(Track);
918     Объявляет — const UMovieSceneSection* Section = Track->GetSectionToKey();
919     Если (!ChannelMapping || !Section)
921       Переходит к следующей итерации — continue;
924     Объявляет — TArray<FName> SelectedControls;
925     Вызывает ChannelMapping->GetSelectedNodes(SelectedControls)
927     Объявляет — const FMovieSceneSequenceTransform RootToLocalTransform;
928     Возвращает MovieSceneToolHelpers::ExportFBXFromControlRigChannels(Section, ExportFBXControlRigSettings, SelectedControls, RootToLocalTransform)
932 Возвращает false
```

<a id="sym-516524"></a>

## USequencerToolsFunctionLibrary::CreateEvent

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 936 · function

```
FMovieSceneEvent USequencerToolsFunctionLibrary::CreateEvent(UMovieSceneSequence * InSequence,UMovieSceneEventSectionBase * InSection,const FSequencerQuickBindingResult & InEndpoint,const TArray<FString> & InPayload)
```

AST · строки 936–983

```
938 Объявляет — FMovieSceneEvent Event;
940 Если (InEndpoint.EventEndpoint == nullptr)
942   Вызывает FFrame::KismetExecutionMessage(TEXT("Invalid endpoint, event will not be initialized"), ELogVerbosity::Warning)
943   Возвращает Event
946 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
947 Объявляет — FGuid ObjectBindingID;
948 Вызывает MovieScene->FindTrackBinding(*InSection->GetTypedOuter<UMovieSceneTrack>(), ObjectBindingID)
949 Объявляет — UClass* BoundObjectPinClass = nullptr;
950 Если (FMovieScenePossessable* Possessable = MovieScene->FindPossessable(ObjectBindingID))
952   Записывает в BoundObjectPinClass значение const_cast<UClass*>(Possessable->GetPossessedObjectClass())
954 Иначе
954   Если (FMovieSceneSpawnable* Spawnable = MovieScene->FindSpawnable(ObjectBindingID))
956     Записывает в BoundObjectPinClass значение Spawnable->GetObjectTemplate()->GetClass()
959 Вызывает InSection->Modify()
960 Вызывает FMovieSceneEventUtils::BindEventSectionToBlueprint(InSection, InEndpoint.EventEndpoint->GetBlueprint())
962 Объявляет — UEdGraphPin* BoundObjectPin = FMovieSceneDirectorBlueprintUtils::FindCallTargetPin(InEndpoint.EventEndpoint, BoundObjectPinClass);
963 Вызывает FMovieSceneEventUtils::SetEndpoint(&Event, InSection, InEndpoint.EventEndpoint, BoundObjectPin)
965 Если (InEndpoint.PayloadNames.Num() != InPayload.Num())
967   Объявляет — const FString Message = FString::Printf(TEXT("Wrong number of payload values, expecting %i got %i"), InEndpoint.PayloadNames.Num(), InPayload.Num());
968   Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Warning)
969   Возвращает Event
972 Цикл — for (int32 Index = 0; Index < InEndpoint.PayloadNames.Num(); Index++)
974   Объявляет — const FName PayloadName = FName(InEndpoint.PayloadNames[Index]);
975   Если (!Event.PayloadVariables.Contains(PayloadName))
977     Вызывает Event.PayloadVariables.Add(PayloadName)
978     Записывает в Event.PayloadVariables[PayloadName].Value значение InPayload[Index]
982 Возвращает Event
```

<a id="sym-516525"></a>

## USequencerToolsFunctionLibrary::IsEventEndpointValid

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 986 · function

```
bool USequencerToolsFunctionLibrary::IsEventEndpointValid(const FSequencerQuickBindingResult & InEndpoint)
```

Результат определяет оператор != для левого операнда InEndpoint.EventEndpoint и правого операнда nullptr.

AST · строки 986–989

```
988 Возвращает InEndpoint.EventEndpoint != nullptr
```

<a id="sym-516526"></a>

## USequencerToolsFunctionLibrary::CreateQuickBinding

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Private/SequencerTools.cpp, строка 992 · function

```
FSequencerQuickBindingResult USequencerToolsFunctionLibrary::CreateQuickBinding(UMovieSceneSequence * InSequence,UObject * InObject,const FString & InFunctionName,bool bCallInEditor)
```

AST · строки 992–1070

```
994 Объявляет — FSequencerQuickBindingResult Result;
996 Объявляет — FMovieSceneSequenceEditor* SequenceEditor = FMovieSceneSequenceEditor::Find(InSequence);
997 Если (!SequenceEditor)
999   Возвращает Result
1002 Объявляет — UBlueprint* Blueprint = SequenceEditor->GetOrCreateDirectorBlueprint(InSequence);
1003 Если (!Blueprint)
1005   Возвращает Result
1008 Объявляет — UMovieScene* MovieScene = InSequence->GetMovieScene();
1010 Объявляет — FMovieSceneDirectorBlueprintEndpointDefinition EndpointDefinition;
1011 Записывает в EndpointDefinition.EndpointType значение EMovieSceneDirectorBlueprintEndpointType::Event
1012 Записывает в EndpointDefinition.EndpointName значение InFunctionName
1013 Записывает в EndpointDefinition.PossibleCallTargetClass значение InObject->GetClass()
1014 Вызывает EndpointDefinition.AddExtraOutputPin(InObject->GetName(), UEdGraphSchema_K2::PC_Object, InObject->GetClass())
1015 Объявляет — UFunction* Function = InObject->GetClass()->FindFunctionByName(FName(InFunctionName));
1016 Если (Function == nullptr)
1018   Объявляет — const FString Message = FString::Printf(TEXT("Cannot find function %s in class %s"), *(InFunctionName), *(InObject->GetClass()->GetName()));
1019   Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Warning)
1020   Возвращает Result
1023 Объявляет — UBlueprintFunctionNodeSpawner* BlueprintFunctionNodeSpawner = UBlueprintFunctionNodeSpawner::Create(Function);
1024 Объявляет — FBlueprintActionMenuItem Action(BlueprintFunctionNodeSpawner);
1026 Объявляет — UK2Node_CustomEvent* NewEventEndpoint = FMovieSceneDirectorBlueprintUtils::CreateEventEndpoint(Blueprint, EndpointDefinition);
1027 Записывает в NewEventEndpoint->bCallInEditor значение bCallInEditor
1028 Записывает в Result.EventEndpoint значение NewEventEndpoint
1030 Объявляет — UEdGraphPin* ThenPin = NewEventEndpoint->FindPin(UEdGraphSchema_K2::PN_Then, EGPD_Output);
1031 Объявляет — UEdGraphPin* BoundObjectPin = FMovieSceneDirectorBlueprintUtils::FindCallTargetPin(NewEventEndpoint, EndpointDefinition.PossibleCallTargetClass);
1033 Объявляет — FVector2f NodePosition(NewEventEndpoint->NodePosX + 400.f, NewEventEndpoint->NodePosY);
1034 Объявляет — UEdGraphNode* NewNode = Action.PerformAction(NewEventEndpoint->GetGraph(), BoundObjectPin ? BoundObjectPin : ThenPin, NodePosition);
1036 Если (NewNode == nullptr)
1038   Объявляет — const FString Message = FString::Printf(TEXT("Failed creating blueprint event node for function %s"), *InFunctionName);
1039   Вызывает FFrame::KismetExecutionMessage(*Message, ELogVerbosity::Warning)
1040   Возвращает Result
1044 Объявляет — UEdGraphPin* ExecPin = NewNode->FindPin(UEdGraphSchema_K2::PN_Execute, EGPD_Input);
1045 Если (ensure(ThenPin && ExecPin))
1047   Вызывает ThenPin->MakeLinkTo(ExecPin)
1051 Объявляет — UK2Node_EditablePinBase* EditableNode = Cast<UK2Node_EditablePinBase>(NewEventEndpoint);
1052 Если (EditableNode)
1054   Перебор — for (UEdGraphPin* PayloadPin : NewNode->Pins)
1056     Если (PayloadPin != BoundObjectPin && PayloadPin->Direction == EGPD_Input && PayloadPin->PinType.PinCategory != UEdGraphSchema_K2::PC_Exec && PayloadPin->LinkedTo.Num() == 0)
1058       Вызывает Result.PayloadNames.Add(PayloadPin->PinName.ToString())
1060       Объявляет — UEdGraphPin* NewPin = EditableNode->CreateUserDefinedPin(PayloadPin->PinName, PayloadPin->PinType, EGPD_Output);
1061       Если (NewNode != NewEventEndpoint && NewPin)
1063         Вызывает NewPin->MakeLinkTo(PayloadPin)
1069 Возвращает Result
```

<a id="sym-516527"></a>

## FSequencerChannelProxy::FSequencerChannelProxy

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 24 · function

```
FSequencerChannelProxy::FSequencerChannelProxy()
```

AST · строки 24–26

```
25 Инициализирует — : Section(nullptr)
26 Пустое тело функции.
```

<a id="sym-516528"></a>

## FSequencerChannelProxy::FSequencerChannelProxy

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 28 · function

```
FSequencerChannelProxy::FSequencerChannelProxy(const FName & InChannelName,UMovieSceneSection * InSection)
```

AST · строки 28–31

```
29 Инициализирует — : ChannelName(InChannelName) , Section(InSection)
31 Пустое тело функции.
```

<a id="sym-516529"></a>

## USequencerCurveEditorObject::OpenCurveEditor

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 54 · prototype

```
UE_API void USequencerCurveEditorObject::OpenCurveEditor()
```

[Разбор связанной реализации](symbols-0517.md#sym-516479)

Комментарий исходника

```
Open curve editor
```

<a id="sym-516530"></a>

## USequencerCurveEditorObject::IsCurveEditorOpen

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 58 · prototype

```
UE_API bool USequencerCurveEditorObject::IsCurveEditorOpen()
```

[Разбор связанной реализации](symbols-0517.md#sym-516480)

Комментарий исходника

```
Is curve editor open
```

<a id="sym-516531"></a>

## USequencerCurveEditorObject::CloseCurveEditor

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 62 · prototype

```
UE_API void USequencerCurveEditorObject::CloseCurveEditor()
```

[Разбор связанной реализации](symbols-0517.md#sym-516481)

Комментарий исходника

```
Close curve editor
```

<a id="sym-516532"></a>

## USequencerCurveEditorObject::ApplyFilter

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 65 · prototype

```
UE_API void USequencerCurveEditorObject::ApplyFilter(UCurveEditorFilterBase * Filter)
```

[Разбор связанной реализации](symbols-0517.md#sym-516496)

<a id="sym-516533"></a>

## USequencerCurveEditorObject::GetChannelsWithSelectedKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 71 · prototype

```
UE_API TArray<FSequencerChannelProxy> USequencerCurveEditorObject::GetChannelsWithSelectedKeys()
```

[Разбор связанной реализации](symbols-0517.md#sym-516482)

Комментарий исходника

```
Gets the channel with selected keys
```

<a id="sym-516534"></a>

## USequencerCurveEditorObject::GetSelectedKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 75 · prototype

```
UE_API TArray<int32> USequencerCurveEditorObject::GetSelectedKeys(const FSequencerChannelProxy & ChannelProxy)
```

[Разбор связанной реализации](symbols-0517.md#sym-516483)

Комментарий исходника

```
Gets the selected keys with this channel
```

<a id="sym-516535"></a>

## USequencerCurveEditorObject::ShowCurve

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 79 · prototype

```
UE_API void USequencerCurveEditorObject::ShowCurve(const FSequencerChannelProxy & Channel,bool bShowCurve)
```

[Разбор связанной реализации](symbols-0517.md#sym-516485)

Комментарий исходника

```
Show curve
```

<a id="sym-516536"></a>

## USequencerCurveEditorObject::IsCurveShown

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 83 · prototype

```
UE_API bool USequencerCurveEditorObject::IsCurveShown(const FSequencerChannelProxy & Channel)
```

[Разбор связанной реализации](symbols-0517.md#sym-516486)

Комментарий исходника

```
Is the curve displayed
```

<a id="sym-516537"></a>

## USequencerCurveEditorObject::SelectKeys

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 87 · prototype

```
UE_API void USequencerCurveEditorObject::SelectKeys(const FSequencerChannelProxy & Channel,const TArray<int32> & Indices)
```

[Разбор связанной реализации](symbols-0517.md#sym-516488)

Комментарий исходника

```
Select keys
```

<a id="sym-516538"></a>

## USequencerCurveEditorObject::EmptySelection

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 91 · prototype

```
UE_API void USequencerCurveEditorObject::EmptySelection()
```

[Разбор связанной реализации](symbols-0517.md#sym-516484)

Комментарий исходника

```
Empties the current selection.
```

<a id="sym-516539"></a>

## USequencerCurveEditorObject::HasCustomColorForChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 97 · prototype

```
UE_API bool USequencerCurveEditorObject::HasCustomColorForChannel(UClass * Class,const FString & Identifier)
```

[Разбор связанной реализации](symbols-0517.md#sym-516490)

Комментарий исходника

```
Get if a custom color for specified channel idendified by it's class and identifier exists
```

<a id="sym-516540"></a>

## USequencerCurveEditorObject::GetCustomColorForChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 101 · prototype

```
UE_API FLinearColor USequencerCurveEditorObject::GetCustomColorForChannel(UClass * Class,const FString & Identifier)
```

[Разбор связанной реализации](symbols-0517.md#sym-516491)

Комментарий исходника

```
Get custom color for specified channel idendified by it's class and identifier,if none exists will return white
```

<a id="sym-516541"></a>

## USequencerCurveEditorObject::SetCustomColorForChannel

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 105 · prototype

```
UE_API void USequencerCurveEditorObject::SetCustomColorForChannel(UClass * Class,const FString & Identifier,const FLinearColor & NewColor)
```

[Разбор связанной реализации](symbols-0517.md#sym-516492)

Комментарий исходника

```
Set Custom Color for specified channel idendified by it's class and identifier. This will be stored in editor user preferences.
```

<a id="sym-516542"></a>

## USequencerCurveEditorObject::SetCustomColorForChannels

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 109 · prototype

```
UE_API void USequencerCurveEditorObject::SetCustomColorForChannels(UClass * Class,const TArray<FString> & Identifiers,const TArray<FLinearColor> & NewColors)
```

[Разбор связанной реализации](symbols-0517.md#sym-516493)

Комментарий исходника

```
Set Custom Color for specified channels idendified by it's class and identifiers. This will be stored in editor user preferences.
```

<a id="sym-516543"></a>

## USequencerCurveEditorObject::SetRandomColorForChannels

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 113 · prototype

```
UE_API void USequencerCurveEditorObject::SetRandomColorForChannels(UClass * Class,const TArray<FString> & Identifiers)
```

[Разбор связанной реализации](symbols-0517.md#sym-516495)

Комментарий исходника

```
Set Random Colors for specified channels idendified by it's class and identifiers. This will be stored in editor user preferences.
```

<a id="sym-516544"></a>

## USequencerCurveEditorObject::DeleteColorForChannels

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 117 · prototype

```
UE_API void USequencerCurveEditorObject::DeleteColorForChannels(UClass * Class,FString & Identifier)
```

[Разбор связанной реализации](symbols-0517.md#sym-516494)

Комментарий исходника

```
Delete for specified channel idendified by it's class and identifier.
```

<a id="sym-516545"></a>

## USequencerCurveEditorObject::SetSequencer

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 125 · prototype

```
UE_API void USequencerCurveEditorObject::SetSequencer(TSharedPtr<ISequencer> & InSequencer)
```

[Разбор связанной реализации](symbols-0517.md#sym-516489)

Комментарий исходника

```
Function to assign a sequencer singleton.
NOTE: Only to be called by ULevelSequenceBlueprintLibrary::SetSequencer.
```

<a id="sym-516546"></a>

## USequencerCurveEditorObject::GetCurve

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 132 · prototype

```
UE_API TOptional<FCurveModelID> USequencerCurveEditorObject::GetCurve(UMovieSceneSection * InSection,const FName & InName)
```

[Разбор связанной реализации](symbols-0517.md#sym-516487)

Комментарий исходника

```
Utility function to get curve, if it exists,  from a section and a name
```

<a id="sym-516547"></a>

## USequencerCurveEditorObject::GetCurveEditor

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerCurveEditorObject.h, строка 137 · prototype

```
UE_API TSharedPtr<FCurveEditor> USequencerCurveEditorObject::GetCurveEditor()
```

[Разбор связанной реализации](symbols-0517.md#sym-516478)

Комментарий исходника

```
Utility function to get curve editor
```

<a id="sym-516548"></a>

## FSequencerScriptingEditorModule::StartupModule

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerScriptingEditor.h, строка 12 · prototype

```
void FSequencerScriptingEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0517.md#sym-516497)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-516549"></a>

## FSequencerScriptingEditorModule::ShutdownModule

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerScriptingEditor.h, строка 13 · prototype

```
void FSequencerScriptingEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0517.md#sym-516498)

<a id="sym-516550"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 34 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FOnRenderMovieStopped,bool,bSuccess)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRenderMovieStopped,bool,bSuccess). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-516551"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 35 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal(bool,FCheckCanCompleteDelegate)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FCheckCanCompleteDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:44  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-516552"></a>

## FSequencerBoundObjects::FSequencerBoundObjects

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 43 · function

```
FSequencerBoundObjects::FSequencerBoundObjects()
```

AST · строки 43–44

```
44 Пустое тело функции.
```

<a id="sym-516553"></a>

## FSequencerBoundObjects::FSequencerBoundObjects

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 46 · function

```
FSequencerBoundObjects::FSequencerBoundObjects(FMovieSceneBindingProxy InBindingProxy,const TArray<UObject * > & InBoundObjects)
```

AST · строки 46–49

```
47 Инициализирует — : BindingProxy(InBindingProxy) , BoundObjects(InBoundObjects)
49 Пустое тело функции.
```

<a id="sym-516554"></a>

## FSequencerQuickBindingResult::FSequencerQuickBindingResult

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 64 · function

```
FSequencerQuickBindingResult::FSequencerQuickBindingResult()
```

AST · строки 64–64

```
64 Инициализирует — : EventEndpoint(nullptr)
64 Пустое тело функции.
```

<a id="sym-516555"></a>

## FSequencerExportFBXParams::FSequencerExportFBXParams

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 81 · function

```
FSequencerExportFBXParams::FSequencerExportFBXParams()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-516556"></a>

## FSequencerExportFBXParams::FSequencerExportFBXParams

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 82 · function

```
FSequencerExportFBXParams::FSequencerExportFBXParams(UWorld * InWorld,ULevelSequence * InSequence,ULevelSequence * InRootSequence,const TArray<FMovieSceneBindingProxy> & InBindings,const TArray<UMovieSceneTrack * > & InTracks,UFbxExportOption * InOverrideOptions,const FString & InFBXFileName)
```

AST · строки 82–89

```
83 Инициализирует — : World(InWorld) , Sequence(InSequence) , RootSequence(InRootSequence) , Bindings(InBindings) , Tracks(InTracks) , OverrideOptions(InOverrideOptions) , FBXFileName(InFBXFileName)
89 Пустое тело функции.
```

<a id="sym-516557"></a>

## USequencerToolsFunctionLibrary::RenderMovie

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 130 · prototype

```
UE_API bool USequencerToolsFunctionLibrary::RenderMovie(class UMovieSceneCapture * InCaptureSettings,FOnRenderMovieStopped OnFinishedCallback)
```

[Разбор связанной реализации](symbols-0517.md#sym-516502)

Комментарий исходника

```
Attempts to render a sequence to movie based on the specified settings. This will automatically detect
if we're rendering via a PIE instance or a new process based on the passed in settings. Will return false
if the state is not valid (ie: null or missing required parameters, capture in progress, etc.), true otherwise.
```

<a id="sym-516558"></a>

## USequencerToolsFunctionLibrary::IsRenderingMovie

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 137 · function

```
bool USequencerToolsFunctionLibrary::IsRenderingMovie()
```

AST · строки 137–141

```
139 Объявляет — IMovieSceneCaptureDialogModule& MovieSceneCaptureModule = FModuleManager::Get().LoadModuleChecked<IMovieSceneCaptureDialogModule>("MovieSceneCaptureDialog");
140 Возвращает MovieSceneCaptureModule.GetCurrentCapture().IsValid()
```

<a id="sym-516559"></a>

## USequencerToolsFunctionLibrary::CancelMovieRender

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 148 · prototype

```
UE_API void USequencerToolsFunctionLibrary::CancelMovieRender()
```

[Разбор связанной реализации](symbols-0517.md#sym-516504)

Комментарий исходника

```
Attempts to cancel an in-progress Render to Movie. Does nothing if there is no render in progress.
```

<a id="sym-516560"></a>

## USequencerToolsFunctionLibrary::GetBoundObjects

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 158 · prototype

```
UE_API TArray<FSequencerBoundObjects> USequencerToolsFunctionLibrary::GetBoundObjects(UWorld * InWorld,ULevelSequence * InSequence,const TArray<FMovieSceneBindingProxy> & InBindings,const FSequencerScriptingRange & InRange)
```

[Разбор связанной реализации](symbols-0517.md#sym-516505)

Комментарий исходника

```
Retrieve all objects currently bound to the specified binding identifiers. The sequence will be evaluated in lower bound of the specified range, 
which allows for retrieving spawnables in that period of time.
```

<a id="sym-516561"></a>

## USequencerToolsFunctionLibrary::GetObjectBindings

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 166 · prototype

```
UE_API TArray<FSequencerBoundObjects> USequencerToolsFunctionLibrary::GetObjectBindings(UWorld * InWorld,ULevelSequence * InSequence,const TArray<UObject * > & InObject,const FSequencerScriptingRange & InRange)
```

[Разбор связанной реализации](symbols-0517.md#sym-516506)

Комментарий исходника

```
Get the object bindings for the requested object. The sequence will be evaluated in lower bound of the specified range, 
which allows for retrieving spawnables in that period of time.
```

<a id="sym-516562"></a>

## USequencerToolsFunctionLibrary::ExportLevelSequenceFBX

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 174 · prototype

```
UE_API bool USequencerToolsFunctionLibrary::ExportLevelSequenceFBX(const FSequencerExportFBXParams & InParams)
```

[Разбор связанной реализации](symbols-0517.md#sym-516509)

Комментарий исходника

```
Export Passed in Bindings and Tracks to FBX
```

<a id="sym-516563"></a>

## USequencerToolsFunctionLibrary::ExportAnimSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 190 · prototype

```
UE_API bool USequencerToolsFunctionLibrary::ExportAnimSequence(UWorld * World,ULevelSequence * Sequence,UAnimSequence * AnimSequence,UAnimSeqExportOption * ExportOptions,const FMovieSceneBindingProxy & Binding,bool bCreateLink)
```

[Разбор связанной реализации](symbols-0517.md#sym-516511)

Комментарий исходника

```
Export Passed in Binding as an Anim Sequence. Note use this when you want to export without an open Level Sequence in Sequencer, and
know that all spawnables that may be dynamically created and destroyed will be valid. If the spawnable won't be fully created and you have
an open Sequencer use UControlRigSequencerEditorLibrary::ExportAnimSequenceFromSequencer instead.

@InWorld World to export
@InSequence Sequence to export
@AnimSequence The AnimSequence to save into.
@ExportOption The export options for the sequence.
@InBinding Binding to export that has a skelmesh component on it
@InAnimSequenceFilename File to create
@bCreateLink If true will create a link between the animation sequence and the level sequence
```

<a id="sym-516564"></a>

## USequencerToolsFunctionLibrary::ExportAnimSequenceWaitForDelegate

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 196 · prototype

```
UE_API bool USequencerToolsFunctionLibrary::ExportAnimSequenceWaitForDelegate(UWorld * World,ULevelSequence * Sequence,UAnimSequence * AnimSequence,UAnimSeqExportOption * ExportOptions,const FMovieSceneBindingProxy & Binding,bool bCreateLink,const FCheckCanCompleteDelegate Delegate)
```

[Разбор связанной реализации](symbols-0517.md#sym-516512)

Комментарий исходника

```
Version of ExportAnimSequence, which will spawn in all actors in the sequence and then wait for the provided Delegate to return true before exporting.
```

<a id="sym-516565"></a>

## USequencerToolsFunctionLibrary::LinkAnimSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 207 · prototype

```
UE_API bool USequencerToolsFunctionLibrary::LinkAnimSequence(ULevelSequence * Sequence,UAnimSequence * AnimSequence,const UAnimSeqExportOption * ExportOptions,const FMovieSceneBindingProxy & Binding)
```

[Разбор связанной реализации](symbols-0517.md#sym-516515)

Комментарий исходника

```
Links a LevelSequence's SkeletalMesh binding to an existing anim sequence.

@InSequence Sequence to link from
@AnimSequence The AnimSequence to link to.
@ExportOption The export options that should be used when baking the LevelSequence.
@InBinding Binding that has a skelmesh component on it
```

<a id="sym-516566"></a>

## USequencerToolsFunctionLibrary::ClearLinkedAnimSequences

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 215 · prototype

```
UE_API void USequencerToolsFunctionLibrary::ClearLinkedAnimSequences(ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-0517.md#sym-516514)

Комментарий исходника

```
Clear all linked anim sequences between this level sequence and any linked anim sequences

@InLevelSequence LevelSequence to clean links for
```

<a id="sym-516567"></a>

## USequencerToolsFunctionLibrary::GetLevelSequenceLinkFromAnimSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 224 · prototype

```
UE_API UAnimSequenceLevelSequenceLink * USequencerToolsFunctionLibrary::GetLevelSequenceLinkFromAnimSequence(UAnimSequence * InAnimSequence)
```

[Разбор связанной реализации](symbols-0517.md#sym-516516)

Комментарий исходника

```
Get the link to the level sequence if it exists on this anim sequence

@InAnimSequence AnimSequence to get links from
@return Returns the link object if it exists, nullptr if it doesn't
```

<a id="sym-516568"></a>

## USequencerToolsFunctionLibrary::GetAnimSequenceLinkFromLevelSequence

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 233 · prototype

```
UE_API ULevelSequenceAnimSequenceLink * USequencerToolsFunctionLibrary::GetAnimSequenceLinkFromLevelSequence(ULevelSequence * InLevelSequence)
```

[Разбор связанной реализации](symbols-0517.md#sym-516517)

Комментарий исходника

```
Get the links to the anim sequences if they exist on this level sequence

@InLevelSequence LevelSequence to get links from
@return Returns the link object if it exists, nullptr if it doesn't
```

<a id="sym-516569"></a>

## USequencerToolsFunctionLibrary::ImportLevelSequenceFBX

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 246 · prototype

```
UE_API bool USequencerToolsFunctionLibrary::ImportLevelSequenceFBX(UWorld * InWorld,ULevelSequence * InSequence,const TArray<FMovieSceneBindingProxy> & InBindings,UMovieSceneUserImportFBXSettings * InImportFBXSettings,const FString & InImportFilename,ALevelSequenceActor * ActorContext=nullptr)
```

[Разбор связанной реализации](symbols-0517.md#sym-516521)

Комментарий исходника

```
Import FBX onto Passed in Bindings

@InWorld World to import to
@InSequence InSequence to import
@InBindings InBindings to import
@InImportFBXSettings Settings to control import.
@InImportFileName Path to fbx file to import from
@InPlayer Player to bind to
```

<a id="sym-516570"></a>

## USequencerToolsFunctionLibrary::CreateEvent

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 260 · prototype

```
UE_API FMovieSceneEvent USequencerToolsFunctionLibrary::CreateEvent(UMovieSceneSequence * InSequence,UMovieSceneEventSectionBase * InSection,const FSequencerQuickBindingResult & InEndpoint,const TArray<FString> & InPayload)
```

[Разбор связанной реализации](symbols-0517.md#sym-516524)

Комментарий исходника

```
Create an event from a previously created blueprint endpoint and a payload. The resulting event should be added only
to a channel of the section that was given as a parameter.
@param InSequence Main level sequence that holds the event track and to which the resulting event should be added.
@param InSection Section of the event track of the main sequence.
@param InEndpoint Previously created endpoint.
@param InPayload Values passed as payload to event, count must match the numbers of payload variable names in @InEndpoint.
@return The created movie event.
@see CreateQuickBinding
```

<a id="sym-516571"></a>

## USequencerToolsFunctionLibrary::IsEventEndpointValid

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 267 · prototype

```
UE_API bool USequencerToolsFunctionLibrary::IsEventEndpointValid(const FSequencerQuickBindingResult & InEndpoint)
```

[Разбор связанной реализации](symbols-0517.md#sym-516525)

Комментарий исходника

```
Check if an endpoint is valid and can be used to create movie scene event.
@param InEndpoint Endpoint to check.
```

<a id="sym-516572"></a>

## USequencerToolsFunctionLibrary::CreateQuickBinding

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 277 · prototype

```
UE_API FSequencerQuickBindingResult USequencerToolsFunctionLibrary::CreateQuickBinding(UMovieSceneSequence * InSequence,UObject * InObject,const FString & InFunctionName,bool bCallInEditor)
```

[Разбор связанной реализации](symbols-0517.md#sym-516526)

Комментарий исходника

```
Create a quick binding to an actor's member method to be used in an event sequence.
@param InActor Actor that will be bound
@param InFunctionName Name of the method, as it is displayed in the Blueprint Editor. eg. "Set Actor Scale 3D"
@param bCallInEditor Should the event be callable in editor.
@return The created binding.
```

<a id="sym-516573"></a>

## USequencerToolsFunctionLibrary::ImportFBXToControlRig

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 290 · prototype

```
UE_API bool USequencerToolsFunctionLibrary::ImportFBXToControlRig(UWorld * World,ULevelSequence * InSequence,const FString & ActorWithControlRigTrack,const TArray<FString> & SelectedControlRigNames,UMovieSceneUserImportFBXControlRigSettings * ImportFBXControlRigSettings,const FString & ImportFilename)
```

[Разбор связанной реализации](symbols-0517.md#sym-516522)

Комментарий исходника

```
Import FBX onto a control rig with the specified track name

@InWorld World to import to
@InSequence InSequence to import
@ActorWithControlRigTrack ActorWithControlRigTrack The name of the actor with the control rig track we are importing onto
@SelectedControlRigNames  List of selected control rig names. Will use them if  ImportFBXControlRigSettings->bImportOntoSelectedControls is true
@ImportFBXControlRigSettings Settings to control import.
@InImportFileName Path to fbx file to create
```

<a id="sym-516574"></a>

## USequencerToolsFunctionLibrary::ExportFBXFromControlRig

Plugins/MovieScene/SequencerScripting/Source/SequencerScriptingEditor/Public/SequencerTools.h, строка 296 · prototype

```
UE_API bool USequencerToolsFunctionLibrary::ExportFBXFromControlRig(ULevelSequence * Sequence,const FString & ActorWithControlRigTrack,const UMovieSceneUserExportFBXControlRigSettings * ExportFBXControlRigSettings)
```

[Разбор связанной реализации](symbols-0517.md#sym-516523)

Комментарий исходника

```
Exports an FBX from the section to key of the control rig track of the actor with the given name.
```

<a id="sym-516575"></a>

## UCameraAnimationSequence::UCameraAnimationSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequence.cpp, строка 7 · function

```
UCameraAnimationSequence::UCameraAnimationSequence(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–11

```
8 Инициализирует — : UTemplateSequence(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-516576"></a>

## UCameraAnimationSequence::GetDisplayName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequence.cpp, строка 14 · function

```
FText UCameraAnimationSequence::GetDisplayName() const
```

Возвращает результат UMovieSceneSequence::GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает UMovieSceneSequence::GetDisplayName()
```

<a id="sym-516577"></a>

## UE::MovieScene::GetCameraStandInTransform

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 27 · function

```
FIntermediate3DTransform UE::MovieScene::GetCameraStandInTransform(const UObject * Object)
```

AST · строки 27–33

```
29 Объявляет — const UCameraAnimationSequenceCameraStandIn* CameraStandIn = CastChecked<const UCameraAnimationSequenceCameraStandIn>(Object);
30 Объявляет — FIntermediate3DTransform Result;
31 Вызывает ConvertOperationalProperty(CameraStandIn->GetTransform(), Result)
32 Возвращает Result
```

<a id="sym-516578"></a>

## UE::MovieScene::SetCameraStandInTransform

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 35 · function

```
void UE::MovieScene::SetCameraStandInTransform(UObject * Object,const FIntermediate3DTransform & InTransform)
```

AST · строки 35–41

```
37 Объявляет — UCameraAnimationSequenceCameraStandIn* CameraStandIn = CastChecked<UCameraAnimationSequenceCameraStandIn>(Object);
38 Объявляет — FTransform Result;
39 Вызывает ConvertOperationalProperty(InTransform, Result)
40 Вызывает CameraStandIn->SetTransform(Result)
```

<a id="sym-516579"></a>

## UE::MovieScene::TUpdateInitialPropertyValuesImpl::Update

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 49 · function

```
void UE::MovieScene::TUpdateInitialPropertyValuesImpl::Update(UMovieSceneEntitySystemLinker * Linker,const TPropertyComponents<PropertyTraits> & PropertyComponents)
```

AST · строки 49–65

```
51 Объявляет — const FBuiltInComponentTypes* const BuiltInComponents = FBuiltInComponentTypes::Get();
53 Объявляет — const FPropertyDefinition& PropertyDefinition = BuiltInComponents->PropertyRegistry.GetDefinition(PropertyComponents.CompositeID);
55 Объявляет — TGetPropertyValues<PropertyTraits> GetProperties(&PropertyComponents.PropertyTraits, PropertyDefinition.CustomPropertyRegistration);
57 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->BoundObject) .ReadOneOf(BuiltInComponents->CustomPropertyIndex, BuiltInComponents->FastPropertyOffset, BuiltInComponents->SlowProperty) .ReadAllOf(PropertyComponents.MetaDataComponents) .Write(PropertyComponents.InitialValue) .FilterAll({ PropertyComponents.PropertyTag }) .SetDesiredThread(Linker->EntityManager.GetGatherThread()) .RunInline_PerAllocation(&Linker->EntityManager, GetProperties)
```

<a id="sym-516580"></a>

## UE::MovieScene::UpdateInitialPropertyValues

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 69 · function

```
void UE::MovieScene::UpdateInitialPropertyValues(UMovieSceneEntitySystemLinker * Linker,const TPropertyComponents<PropertyTraits> & PropertyComponents)
```

AST · строки 69–73

```
71 Вызывает TUpdateInitialPropertyValuesImpl<PropertyTraits, TMakeIntegerSequence<int, PropertyTraits::MetaDataType::Num>>() .Update(Linker, PropertyComponents)
```

<a id="sym-516581"></a>

## UCameraAnimationSequenceCameraStandIn::bRegistered

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 78 · prototype

```
bool UCameraAnimationSequenceCameraStandIn::bRegistered(false)
```

Реализация для этой записи пока не установлена.

<a id="sym-516582"></a>

## UCameraAnimationSequenceCameraStandIn::UCameraAnimationSequenceCameraStandIn

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 80 · function

```
UCameraAnimationSequenceCameraStandIn::UCameraAnimationSequenceCameraStandIn(const FObjectInitializer & ObjInit)
```

AST · строки 80–83

```
81 Инициализирует — : Super(ObjInit)
82 Пустое тело функции.
```

<a id="sym-516583"></a>

## UCameraAnimationSequenceCameraStandIn::Initialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 85 · function

```
void UCameraAnimationSequenceCameraStandIn::Initialize(UTemplateSequence * TemplateSequence)
```

AST · строки 85–144

```
87 Объявляет — AActor* CameraTemplate = nullptr;
88 Объявляет — UMovieScene* MovieScene = TemplateSequence->GetMovieScene();
89 Объявляет — const FGuid RootObjectBindingID = TemplateSequence->GetRootObjectBindingID();
90 Если (MovieScene && RootObjectBindingID.IsValid())
92   Если (FMovieSceneSpawnable* RootObjectSpawnable = MovieScene->FindSpawnable(RootObjectBindingID))
94     Записывает в CameraTemplate значение Cast<AActor>(RootObjectSpawnable->GetObjectTemplate())
98 Записывает в bIsCineCamera значение false
99 Объявляет — bool bGotInitialValues = false;
101 Если (CameraTemplate)
103   Если (UCineCameraComponent* CineCameraComponent = CameraTemplate->FindComponentByClass<UCineCameraComponent>())
105     Записывает в bIsCineCamera значение true
106     Записывает в bGotInitialValues значение true
108     Записывает в FieldOfView значение CineCameraComponent->FieldOfView
109     Записывает в AspectRatio значение CineCameraComponent->AspectRatio
110     Записывает в PostProcessSettings значение CineCameraComponent->PostProcessSettings
111     Записывает в PostProcessBlendWeight значение CineCameraComponent->PostProcessBlendWeight
113     Записывает в Filmback значение CineCameraComponent->Filmback
114     Записывает в LensSettings значение CineCameraComponent->LensSettings
115     Записывает в FocusSettings значение CineCameraComponent->FocusSettings
116     Записывает в CurrentFocalLength значение CineCameraComponent->CurrentFocalLength
117     Записывает в CurrentAperture значение CineCameraComponent->CurrentAperture
118     Записывает в CurrentFocusDistance значение CineCameraComponent->CurrentFocusDistance
121     Объявляет — UWorld const* const World = GetWorld();
122     Объявляет — AWorldSettings const* const WorldSettings = World ? World->GetWorldSettings() : nullptr;
123     Записывает в WorldToMeters значение WorldSettings ? WorldSettings->WorldToMeters : 100.f
125   Иначе
125     Если (UCameraComponent* CameraComponent = CameraTemplate->FindComponentByClass<UCameraComponent>())
127       Записывает в bGotInitialValues значение true
129       Записывает в FieldOfView значение CameraComponent->FieldOfView
130       Записывает в AspectRatio значение CameraComponent->AspectRatio
131       Записывает в PostProcessSettings значение CameraComponent->PostProcessSettings
132       Записывает в PostProcessBlendWeight значение CameraComponent->PostProcessBlendWeight
138   Записывает в Transform значение FTransform::Identity
141 Вызывает ensureMsgf( bGotInitialValues, TEXT("Couldn't initialize sequence camera shake: the given sequence may not be animating a camera!"))
```

<a id="sym-516584"></a>

## UCameraAnimationSequenceCameraStandIn::Reset

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 146 · function

```
void UCameraAnimationSequenceCameraStandIn::Reset(const FMinimalViewInfo & ViewInfo,UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 146–155

```
149 Вызывает ResetDefaultValues(ViewInfo)
154 Вызывает UpdateInitialPropertyValues(Linker)
```

<a id="sym-516585"></a>

## UCameraAnimationSequenceCameraStandIn::ResetDefaultValues

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 157 · function

```
void UCameraAnimationSequenceCameraStandIn::ResetDefaultValues(const FMinimalViewInfo & ViewInfo)
```

AST · строки 157–172

```
162 Записывает в bConstrainAspectRatio значение ViewInfo.bConstrainAspectRatio
163 Записывает в AspectRatio значение ViewInfo.AspectRatio
164 Записывает в FieldOfView значение ViewInfo.FOV
165 Записывает в PostProcessSettings значение ViewInfo.PostProcessSettings
166 Записывает в PostProcessBlendWeight значение ViewInfo.PostProcessBlendWeight
169 Записывает в CurrentFocalLength значение (Filmback.SensorWidth / 2.f) / FMath::Tan(FMath::DegreesToRadians(FieldOfView / 2.f))
171 Вызывает RecalcDerivedData()
```

<a id="sym-516586"></a>

## UCameraAnimationSequenceCameraStandIn::UpdateInitialPropertyValues

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 174 · function

```
void UCameraAnimationSequenceCameraStandIn::UpdateInitialPropertyValues(UMovieSceneEntitySystemLinker * Linker)
```

AST · строки 174–184

```
176 Объявляет — using namespace UE::MovieScene;
178 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
179 Объявляет — FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
181 Вызывает check(Linker)
182 Вызывает UE::MovieScene::UpdateInitialPropertyValues(Linker, TrackComponents->Float)
```

<a id="sym-516587"></a>

## UCameraAnimationSequenceCameraStandIn::RecalcDerivedData

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 186 · function

```
void UCameraAnimationSequenceCameraStandIn::RecalcDerivedData()
```

AST · строки 186–203

```
188 Если (bIsCineCamera)
190   Записывает в CurrentFocalLength значение FMath::Clamp(CurrentFocalLength, LensSettings.MinFocalLength, LensSettings.MaxFocalLength)
191   Записывает в CurrentAperture значение FMath::Clamp(CurrentAperture, LensSettings.MinFStop, LensSettings.MaxFStop)
193   Объявляет — float const MinFocusDistInWorldUnits = LensSettings.MinimumFocusDistance * (WorldToMeters / 1000.f);
194   Записывает в FocusSettings.ManualFocusDistance значение FMath::Max(FocusSettings.ManualFocusDistance, MinFocusDistInWorldUnits)
196   Объявляет — float const HorizontalFieldOfView = (CurrentFocalLength > 0.f) ? FMath::RadiansToDegrees(2.f * FMath::Atan(Filmback.SensorWidth / (2.f * CurrentFocalLength))) : 0.f;
199   Записывает в FieldOfView значение HorizontalFieldOfView
200   Записывает в Filmback.SensorAspectRatio значение (Filmback.SensorHeight > 0.f) ? (Filmback.SensorWidth / Filmback.SensorHeight) : 0.f
201   Записывает в AspectRatio значение Filmback.SensorAspectRatio
```

<a id="sym-516588"></a>

## UCameraAnimationSequenceCameraStandIn::RegisterCameraStandIn

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 205 · function

```
void UCameraAnimationSequenceCameraStandIn::RegisterCameraStandIn()
```

AST · строки 205–216

```
207 Объявляет — using namespace UE::MovieScene;
209 Если (ensure(!bRegistered))
211   Объявляет — FMovieSceneTracksComponentTypes* TracksComponentTypes = FMovieSceneTracksComponentTypes::Get();
212   Вызывает TracksComponentTypes->Accessors.ComponentTransform.Add(UCameraAnimationSequenceCameraStandIn::StaticClass(), TEXT("Transform"), &GetCameraStandInTransform, &SetCameraStandInTransform)
214   Записывает в bRegistered значение true
```

<a id="sym-516589"></a>

## UCameraAnimationSequenceCameraStandIn::UnregisterCameraStandIn

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 218 · function

```
void UCameraAnimationSequenceCameraStandIn::UnregisterCameraStandIn()
```

AST · строки 218–229

```
220 Объявляет — using namespace UE::MovieScene;
222 Если (ensure(bRegistered) && UObjectInitialized())
224   Объявляет — FMovieSceneTracksComponentTypes* TracksComponentTypes = FMovieSceneTracksComponentTypes::Get();
225   Вызывает TracksComponentTypes->Accessors.ComponentTransform.RemoveAll(UCameraAnimationSequenceCameraStandIn::StaticClass())
227   Записывает в bRegistered значение false
```

<a id="sym-516590"></a>

## UCameraAnimationSequencePlayer::UCameraAnimationSequencePlayer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 231 · function

```
UCameraAnimationSequencePlayer::UCameraAnimationSequencePlayer(const FObjectInitializer & ObjInit)
```

AST · строки 231–237

```
232 Инициализирует — : Super(ObjInit) , StartFrame(0) , Status(EMovieScenePlayerStatus::Stopped)
236 Вызывает PlayPosition.Reset(FFrameTime(0))
```

<a id="sym-516591"></a>

## UCameraAnimationSequencePlayer::~UCameraAnimationSequencePlayer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 239 · function

```
UCameraAnimationSequencePlayer::~UCameraAnimationSequencePlayer()
```

AST · строки 239–241

```
240 Пустое тело функции.
```

<a id="sym-516592"></a>

## UCameraAnimationSequencePlayer::BeginDestroy

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 243 · function

```
void UCameraAnimationSequencePlayer::BeginDestroy()
```

AST · строки 243–248

```
245 Вызывает RootTemplateInstance.TearDown()
247 Вызывает Super::BeginDestroy()
```

<a id="sym-516593"></a>

## UCameraAnimationSequencePlayer::ConstructEntitySystemLinker

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 250 · function

```
UMovieSceneEntitySystemLinker * UCameraAnimationSequencePlayer::ConstructEntitySystemLinker()
```

AST · строки 250–263

```
252 Объявляет — UCameraAnimationSequenceSubsystem* Subsystem = UCameraAnimationSequenceSubsystem::GetCameraAnimationSequenceSubsystem(GetWorld());
253 Если (ensure(Subsystem))
255   Объявляет — UMovieSceneEntitySystemLinker* Linker = Subsystem->GetLinker();
256   Если (ensure(Linker))
258     Возвращает Linker
261 Объявляет — UMovieSceneEntitySystemLinker* NewLinker = UCameraAnimationSequenceSubsystem::CreateLinker(GetTransientPackage(), TEXT("StandaloneCameraAnimationLinker"));
262 Возвращает NewLinker
```

<a id="sym-516594"></a>

## UCameraAnimationSequencePlayer::GetPlaybackStatus

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 265 · function

```
EMovieScenePlayerStatus::Type UCameraAnimationSequencePlayer::GetPlaybackStatus() const
```

AST · строки 265–268

```
267 Возвращает Status
```

<a id="sym-516595"></a>

## UCameraAnimationSequencePlayer::ResolveBoundObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 270 · function

```
void UCameraAnimationSequencePlayer::ResolveBoundObjects(UE::UniversalObjectLocator::FResolveParams & ResolveParams,const FGuid & InBindingId,FMovieSceneSequenceID SequenceID,UMovieSceneSequence & InSequence,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 270–276

```
272 Если (BoundObjectOverride)
274   Вызывает OutObjects.Add(BoundObjectOverride)
```

<a id="sym-516596"></a>

## UCameraAnimationSequencePlayer::SetBoundObjectOverride

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 278 · function

```
void UCameraAnimationSequencePlayer::SetBoundObjectOverride(UObject * InObject)
```

AST · строки 278–283

```
280 Записывает в BoundObjectOverride значение InObject
282 Вызывает SpawnRegister.SetSpawnedObject(InObject)
```

<a id="sym-516597"></a>

## UCameraAnimationSequencePlayer::GetDuration

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 285 · function

```
FFrameTime UCameraAnimationSequencePlayer::GetDuration() const
```

AST · строки 285–288

```
287 Возвращает DurationFrames
```

<a id="sym-516598"></a>

## UCameraAnimationSequencePlayer::GetCurrentPosition

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 290 · function

```
FFrameTime UCameraAnimationSequencePlayer::GetCurrentPosition() const
```

Возвращает результат PlayPosition.GetCurrentPosition без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 290–293

```
292 Возвращает PlayPosition.GetCurrentPosition()
```

<a id="sym-516599"></a>

## UCameraAnimationSequencePlayer::Initialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 295 · function

```
void UCameraAnimationSequencePlayer::Initialize(UMovieSceneSequence * InSequence,int32 StartOffset,float DurationOverride)
```

AST · строки 295–375

```
297 Вызывает checkf(InSequence, TEXT("Invalid sequence given to player"))
299 Если (Sequence)
301   Вызывает Stop()
303   Если (UMovieSceneEntitySystemLinker* Linker = RootTemplateInstance.GetEntitySystemLinker())
305     Вызывает Linker->Events.AbandonLinker.RemoveAll(this)
309 Записывает в Sequence значение InSequence
311 Объявляет — UMovieScene* MovieScene = Sequence->GetMovieScene();
312 Если (ensure(MovieScene))
314   Объявляет — const FFrameRate DisplayRate = MovieScene->GetDisplayRate();
315   Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
316   Объявляет — const EMovieSceneEvaluationType EvaluationType = MovieScene->GetEvaluationType();
318   Вызывает PlayPosition.SetTimeBase(DisplayRate, TickResolution, EvaluationType)
320   Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
322   Объявляет — const FFrameNumber StartTick = UE::MovieScene::DiscreteInclusiveLower(PlaybackRange);
323   Объявляет — const FFrameTime StartTime = ConvertFrameTime(StartTick, TickResolution, DisplayRate);
325   Объявляет — const FFrameNumber EndTick = UE::MovieScene::DiscreteExclusiveUpper(PlaybackRange);
326   Объявляет — const FFrameTime EndTime = ConvertFrameTime(EndTick, TickResolution, DisplayRate);
329   Если (StartOffset > 0)
331     Записывает в StartFrame значение StartTime.FloorToFrame() + StartOffset
333   Иначе
335     Записывает в StartFrame значение StartTime.FloorToFrame()
338   Записывает в DurationFrames значение (EndTime - StartFrame)
339   Записывает в TotalDurationFrames значение DurationFrames
340   Записывает в bDurationRequiresLooping значение false
342   Если (DurationOverride > 0.f)
344     Объявляет — const FFrameTime DurationOverrideFrames = DurationOverride * DisplayRate;
345     Если (DurationOverrideFrames > DurationFrames)
347       Записывает в TotalDurationFrames значение DurationOverrideFrames
348       Записывает в bDurationRequiresLooping значение true
350     Иначе
352       Записывает в DurationFrames значение DurationOverrideFrames
356 Иначе
358   Записывает в StartFrame значение FFrameNumber(0)
359   Записывает в DurationFrames значение FFrameTime(0)
360   Записывает в TotalDurationFrames значение DurationFrames
361   Записывает в bDurationRequiresLooping значение false
364 Вызывает PlayPosition.Reset(StartFrame)
365 Записывает в LoopsPlayed значение 0
367 Объявляет — UCameraAnimationSequenceSubsystem* Subsystem = UCameraAnimationSequenceSubsystem::GetCameraAnimationSequenceSubsystem(GetWorld());
368 Вызывает ensureMsgf(Subsystem, TEXT("Unable to locate a valid camera animation sub-system. Camera anim sequences will not play."))
369 Вызывает RootTemplateInstance.Initialize(*Sequence, *this, nullptr)
371 Если (UMovieSceneEntitySystemLinker* Linker = RootTemplateInstance.GetEntitySystemLinker())
373   Вызывает Linker->Events.AbandonLinker.AddUObject(this, &UCameraAnimationSequencePlayer::OnAbandonLinker)
```

<a id="sym-516600"></a>

## UCameraAnimationSequencePlayer::OnAbandonLinker

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 377 · function

```
void UCameraAnimationSequencePlayer::OnAbandonLinker(UMovieSceneEntitySystemLinker * InLinker)
```

Передаёт управление RootTemplateInstance.TearDown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 377–382

```
381 Вызывает RootTemplateInstance.TearDown()
```

<a id="sym-516601"></a>

## UCameraAnimationSequencePlayer::IsValid

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 384 · function

```
bool UCameraAnimationSequencePlayer::IsValid() const
```

Возвращает результат RootTemplateInstance.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 384–387

```
386 Возвращает RootTemplateInstance.IsValid()
```

<a id="sym-516602"></a>

## UCameraAnimationSequencePlayer::Play

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 389 · function

```
void UCameraAnimationSequencePlayer::Play(bool bLoop,bool bRandomStartTime)
```

AST · строки 389–408

```
391 Вызывает checkf(Sequence, TEXT("No sequence is set on this player, did you forget to call Initialize?"))
392 Вызывает checkf(RootTemplateInstance.IsValid(), TEXT("No evaluation template was created, did you forget to call Initialize?"))
393 Вызывает checkf(Status == EMovieScenePlayerStatus::Stopped, TEXT("This player must be stopped before it can play"))
396 Если (bRandomStartTime)
398   Объявляет — const int32 RandomStartFrameOffset = FMath::RandHelper(DurationFrames.FrameNumber.Value);
399   Вызывает PlayPosition.Reset(StartFrame + RandomStartFrameOffset)
403 Записывает в bIsLooping значение bLoop
404 Записывает в Status значение EMovieScenePlayerStatus::Playing
```

<a id="sym-516603"></a>

## UCameraAnimationSequencePlayer::Update

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 410 · function

```
void UCameraAnimationSequencePlayer::Update(FFrameTime NewPosition)
```

AST · строки 410–469

```
412 Вызывает check(Status == EMovieScenePlayerStatus::Playing)
413 Вызывает check(RootTemplateInstance.IsValid())
415 Объявляет — bool bShouldStop = false;
417 Если (bIsLooping || bDurationRequiresLooping)
426   Цикл с условием — while (NewPosition >= StartFrame + DurationFrames)
428     Обновляет NewPosition операцией -= с DurationFrames
429     Вызывает PlayPosition.Reset(StartFrame)
430     Операция — ++LoopsPlayed
433 Иначе
436   Если (NewPosition >= StartFrame + DurationFrames)
438     Записывает в NewPosition значение FFrameTime(StartFrame + DurationFrames)
439     Записывает в bShouldStop значение true
443 Если (bDurationRequiresLooping)
447   Объявляет — const FFrameTime ElapsedPlayedFrames = (LoopsPlayed * DurationFrames) + NewPosition;
448   Если (ElapsedPlayedFrames >= TotalDurationFrames)
450     Записывает в bShouldStop значение true
454 Если (TSharedPtr<FMovieSceneEntitySystemRunner> Runner = RootTemplateInstance.GetRunner())
456   Объявляет — const FMovieSceneEvaluationRange Range = PlayPosition.PlayTo(NewPosition);
457   Объявляет — const FMovieSceneContext Context(Range, Status);
459   Вызывает Runner->QueueUpdate(Context, RootTemplateInstance.GetRootInstanceHandle())
462   Вызывает Runner->Flush()
465 Если (bShouldStop)
467   Вызывает Stop()
```

<a id="sym-516604"></a>

## UCameraAnimationSequencePlayer::Jump

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 471 · function

```
void UCameraAnimationSequencePlayer::Jump(FFrameTime NewPosition)
```

Передаёт управление PlayPosition.JumpTo с аргументами NewPosition. Сам вызов записан как отдельная инструкция.

AST · строки 471–474

```
473 Вызывает PlayPosition.JumpTo(NewPosition)
```

<a id="sym-516605"></a>

## UCameraAnimationSequencePlayer::Stop

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequencePlayer.cpp, строка 476 · function

```
void UCameraAnimationSequencePlayer::Stop()
```

AST · строки 476–493

```
478 Если (Status != EMovieScenePlayerStatus::Stopped)
480   Записывает в Status значение EMovieScenePlayerStatus::Stopped
482   Вызывает PlayPosition.Reset(StartFrame)
484   Если (TSharedPtr<FMovieSceneEntitySystemRunner> Runner = RootTemplateInstance.GetRunner())
486     Если (Runner->QueueFinalUpdate(RootTemplateInstance.GetRootInstanceHandle()))
489       Вызывает Runner->Flush()
```

<a id="sym-516606"></a>

## UE::MovieScene::FCameraAnimationInstantiationMutation::FCameraAnimationInstantiationMutation

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 29 · function

```
UE::MovieScene::FCameraAnimationInstantiationMutation::FCameraAnimationInstantiationMutation(FInstanceRegistry & InInstanceRegistry)
```

AST · строки 29–33

```
30 Инициализирует — : InstanceRegistry(InInstanceRegistry)
32 Записывает в BuiltInComponents значение FBuiltInComponentTypes::Get()
```

<a id="sym-516607"></a>

## UE::MovieScene::FCameraAnimationInstantiationMutation::CreateMutation

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 34 · function

```
void UE::MovieScene::FCameraAnimationInstantiationMutation::CreateMutation(FEntityManager * EntityManager,FComponentMask * InOutEntityComponentTypes) const
```

Передаёт управление InOutEntityComponentTypes->Set с аргументами BuiltInComponents->BoundObject. Сам вызов записан как отдельная инструкция.

AST · строки 34–38

```
37 Вызывает InOutEntityComponentTypes->Set(BuiltInComponents->BoundObject)
```

<a id="sym-516608"></a>

## UE::MovieScene::FCameraAnimationInstantiationMutation::InitializeAllocation

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 39 · function

```
void UE::MovieScene::FCameraAnimationInstantiationMutation::InitializeAllocation(FEntityAllocation * Allocation,const FComponentMask & AllocationType) const
```

AST · строки 39–58

```
41 Объявляет — const int32 Num = Allocation->Num();
42 Объявляет — FEntityAllocationWriteContext WriteContext = FEntityAllocationWriteContext::NewAllocation();
43 Объявляет — TComponentReader<FInstanceHandle> InstanceHandles = Allocation->ReadComponents(BuiltInComponents->InstanceHandle);
44 Объявляет — TComponentWriter<UObject*> OutBoundObjects = Allocation->WriteComponents(BuiltInComponents->BoundObject, WriteContext);
46 Если (AllocationType.Contains(BuiltInComponents->GenericObjectBinding))
49   Объявляет — TComponentReader<FGuid> ObjectBindings = Allocation->ReadComponents(BuiltInComponents->GenericObjectBinding);
50   Цикл — for (int32 Index = 0; Index < Num; ++Index)
52     Вызывает BindObjectImpl(InstanceHandles[Index], ObjectBindings[Index], OutBoundObjects[Index])
```

<a id="sym-516609"></a>

## UE::MovieScene::FCameraAnimationInstantiationMutation::BindObjectImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 60 · function

```
void UE::MovieScene::FCameraAnimationInstantiationMutation::BindObjectImpl(const FInstanceHandle & InstanceHandle,const FGuid & ObjectBinding,UObject * & OutBoundObject) const
```

AST · строки 60–72

```
62 Объявляет — const FSequenceInstance& Instance = InstanceRegistry.GetInstance(InstanceHandle);
63 Объявляет — TSharedRef<const FSharedPlaybackState> SharedPlaybackState = Instance.GetSharedPlaybackState();
64 Объявляет — TArrayView<TWeakObjectPtr<>> BoundObjects = SharedPlaybackState->FindBoundObjects(ObjectBinding, Instance.GetSequenceID());
65 Если (ensure(BoundObjects.Num() > 0))
70   Записывает в OutBoundObject значение BoundObjects[0].Get()
```

<a id="sym-516610"></a>

## UCameraAnimationSpawnableSystem::UCameraAnimationSpawnableSystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 78 · function

```
UCameraAnimationSpawnableSystem::UCameraAnimationSpawnableSystem(const FObjectInitializer & ObjInit)
```

AST · строки 78–85

```
79 Инициализирует — : Super(ObjInit)
81 Объявляет — using namespace UE::MovieScene;
83 Записывает в Phase значение ESystemPhase::Spawn
84 Записывает в SystemCategories значение UCameraAnimationSequenceSubsystem::GetCameraAnimationSystemCategory()
```

<a id="sym-516611"></a>

## UCameraAnimationSpawnableSystem::IsRelevantImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 87 · function

```
bool UCameraAnimationSpawnableSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 87–91

```
89 Объявляет — using namespace UE::MovieScene;
90 Возвращает InLinker->GetLinkerRole() == EEntitySystemLinkerRole::CameraAnimations
```

<a id="sym-516612"></a>

## UCameraAnimationSpawnableSystem::OnRun

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 93 · function

```
void UCameraAnimationSpawnableSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 93–116

```
95 Объявляет — using namespace UE::MovieScene;
97 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
98 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
100 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->SpawnableBinding) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .Iterate_PerEntity(&Linker->EntityManager, [InstanceRegistry](const FInstanceHandle& InstanceHandle, const FGuid& SpawnableBinding) { // We won't actually be spawning anything, because our player's spawn register will simply // return the fake camera "stand-in" object. const FSequenceInstance& Instance = InstanceRegistry->GetInstance(InstanceHandle); TSharedRef<const FSharedPlaybackState> SharedPlaybackState = Instance.GetSharedPlaybackState(); const UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(Instance.GetSequenceID()); FMovieSceneSpawnRegister* SpawnRegister = SharedPlaybackState->FindCapability<FMovieSceneSpawnRegister>(); UObject* SpawnedObject = SpawnRegister->SpawnObject( SpawnableBinding, *Sequence->GetMovieScene(), Instance.GetSequenceID(), SharedPlaybackState); ensure(SpawnedObject); })
```

<a id="sym-516613"></a>

## UCameraAnimationSpawnableSystem::OnRun::__anon3c0bb8270102

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 105 · function

```
UCameraAnimationSpawnableSystem::OnRun::__anon3c0bb8270102(const FInstanceHandle& InstanceHandle, const FGuid& SpawnableBinding)
```

Лямбда AST · строки 105–115

```
104 Захват лямбды — [InstanceRegistry]
108 Объявляет — const FSequenceInstance& Instance = InstanceRegistry->GetInstance(InstanceHandle);
109 Объявляет — TSharedRef<const FSharedPlaybackState> SharedPlaybackState = Instance.GetSharedPlaybackState();
110 Объявляет — const UMovieSceneSequence* Sequence = SharedPlaybackState->GetSequence(Instance.GetSequenceID());
111 Объявляет — FMovieSceneSpawnRegister* SpawnRegister = SharedPlaybackState->FindCapability<FMovieSceneSpawnRegister>();
112 Объявляет — UObject* SpawnedObject = SpawnRegister->SpawnObject( SpawnableBinding, *Sequence->GetMovieScene(), Instance.GetSequenceID(), SharedPlaybackState);
114 Вызывает ensure(SpawnedObject)
```

<a id="sym-516614"></a>

## UCameraAnimationBoundObjectInstantiator::UCameraAnimationBoundObjectInstantiator

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 118 · function

```
UCameraAnimationBoundObjectInstantiator::UCameraAnimationBoundObjectInstantiator(const FObjectInitializer & ObjInit)
```

AST · строки 118–131

```
119 Инициализирует — : Super(ObjInit)
121 Объявляет — using namespace UE::MovieScene;
123 Записывает в Phase значение ESystemPhase::Instantiation
124 Записывает в SystemCategories значение UCameraAnimationSequenceSubsystem::GetCameraAnimationSystemCategory()
126 Если (HasAnyFlags(RF_ClassDefaultObject))
128   Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
129   Вызывает DefineComponentProducer(GetClass(), BuiltInComponents->BoundObject)
```

<a id="sym-516615"></a>

## UCameraAnimationBoundObjectInstantiator::IsRelevantImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 133 · function

```
bool UCameraAnimationBoundObjectInstantiator::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 133–137

```
135 Объявляет — using namespace UE::MovieScene;
136 Возвращает InLinker->GetLinkerRole() == EEntitySystemLinkerRole::CameraAnimations
```

<a id="sym-516616"></a>

## UCameraAnimationBoundObjectInstantiator::OnRun

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 139 · function

```
void UCameraAnimationBoundObjectInstantiator::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 139–152

```
141 Объявляет — using namespace UE::MovieScene;
143 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
146 Объявляет — FCameraAnimationInstantiationMutation Mutation(*Linker->GetInstanceRegistry());
147 Объявляет — FEntityComponentFilter Filter = FEntityComponentFilter() .Any({ BuiltInComponents->GenericObjectBinding }) .All({ BuiltInComponents->InstanceHandle, BuiltInComponents->Tags.NeedsLink }) .None({ BuiltInComponents->Tags.NeedsUnlink });
151 Вызывает Linker->EntityManager.MutateAll(Filter, Mutation, EMutuallyInclusiveComponentType::All)
```

<a id="sym-516617"></a>

## UCameraAnimationEntitySystemLinker::UCameraAnimationEntitySystemLinker

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 154 · function

```
UCameraAnimationEntitySystemLinker::UCameraAnimationEntitySystemLinker(const FObjectInitializer & ObjInit)
```

AST · строки 154–178

```
155 Инициализирует — : Super(ObjInit)
157 Объявляет — using namespace UE::MovieScene;
159 Вызывает SetLinkerRole(EEntitySystemLinkerRole::CameraAnimations)
160 Вызывает GetSystemFilter().SetAllowedCategories( // Eval time system, hierarchical bias systems, etc. EEntitySystemCategory::Core | // Systems to evaluate, blend, and set properties on bound objects EEntitySystemCategory::ChannelEvaluators | EEntitySystemCategory::BlenderSystems | EEntitySystemCategory::PropertySystems | // Our custom systems that avoid all the bound object instantiation that duplicates entities UCameraAnimationSequenceSubsystem::GetCameraAnimationSystemCategory())
170 Вызывает GetSystemFilter().AllowSystem(UMovieScenePropertyInstantiatorSystem::StaticClass())
```

<a id="sym-516618"></a>

## UCameraAnimationSequenceSubsystem::GetCameraAnimationSequenceSubsystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 180 · function

```
UCameraAnimationSequenceSubsystem * UCameraAnimationSequenceSubsystem::GetCameraAnimationSequenceSubsystem(const UWorld * InWorld)
```

AST · строки 180–188

```
182 Если (InWorld)
184   Возвращает InWorld->GetSubsystem<UCameraAnimationSequenceSubsystem>()
187 Возвращает nullptr
```

<a id="sym-516619"></a>

## UCameraAnimationSequenceSubsystem::CreateLinker

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 190 · function

```
UMovieSceneEntitySystemLinker * UCameraAnimationSequenceSubsystem::CreateLinker(UObject * Outer,FName Name)
```

AST · строки 190–193

```
192 Возвращает NewObject<UCameraAnimationEntitySystemLinker>(Outer, Name)
```

<a id="sym-516620"></a>

## UCameraAnimationSequenceSubsystem::GetCameraAnimationSystemCategory

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 195 · function

```
UE::MovieScene::EEntitySystemCategory UCameraAnimationSequenceSubsystem::GetCameraAnimationSystemCategory()
```

AST · строки 195–200

```
197 Объявляет — using namespace UE::MovieScene;
198 Объявляет — static EEntitySystemCategory CameraAnimationCategory = UMovieSceneEntitySystem::RegisterCustomSystemCategory();
199 Возвращает CameraAnimationCategory
```

<a id="sym-516621"></a>

## UCameraAnimationSequenceSubsystem::UCameraAnimationSequenceSubsystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 202 · function

```
UCameraAnimationSequenceSubsystem::UCameraAnimationSequenceSubsystem()
```

AST · строки 202–204

```
203 Пустое тело функции.
```

<a id="sym-516622"></a>

## UCameraAnimationSequenceSubsystem::~UCameraAnimationSequenceSubsystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 206 · function

```
UCameraAnimationSequenceSubsystem::~UCameraAnimationSequenceSubsystem()
```

AST · строки 206–208

```
207 Пустое тело функции.
```

<a id="sym-516623"></a>

## UCameraAnimationSequenceSubsystem::Initialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 210 · function

```
void UCameraAnimationSequenceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 210–212

```
211 Пустое тело функции.
```

<a id="sym-516624"></a>

## UCameraAnimationSequenceSubsystem::Deinitialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 214 · function

```
void UCameraAnimationSequenceSubsystem::Deinitialize()
```

AST · строки 214–220

```
216 Записывает в Runner значение nullptr
217 Записывает в Linker значение nullptr
219 Вызывает Super::Deinitialize()
```

<a id="sym-516625"></a>

## UCameraAnimationSequenceSubsystem::GetLinker

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 222 · function

```
UMovieSceneEntitySystemLinker * UCameraAnimationSequenceSubsystem::GetLinker(bool bAutoCreate)
```

AST · строки 222–230

```
224 Если (!Linker && bAutoCreate)
226   Записывает в Linker значение CreateLinker(this, TEXT("CameraAnimationSequenceSubsystemLinker"))
227   Записывает в Runner значение Linker->GetRunner()
229 Возвращает Linker
```

<a id="sym-516626"></a>

## UCameraAnimationSequenceSubsystem::GetRunner

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/CameraAnimationSequenceSubsystem.cpp, строка 232 · function

```
TSharedPtr<FMovieSceneEntitySystemRunner> UCameraAnimationSequenceSubsystem::GetRunner() const
```

AST · строки 232–235

```
234 Возвращает Runner
```

<a id="sym-516627"></a>

## UTemplateSequenceSection::UTemplateSequenceSection

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Section/TemplateSequenceSection.cpp, строка 18 · function

```
UTemplateSequenceSection::UTemplateSequenceSection(const FObjectInitializer & ObjInitializer)
```

AST · строки 18–22

```
19 Инициализирует — : Super(ObjInitializer)
21 Вызывает SetBlendType(EMovieSceneBlendType::Absolute)
```

<a id="sym-516628"></a>

## UTemplateSequenceSection::PostInitProperties

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Section/TemplateSequenceSection.cpp, строка 24 · function

```
void UTemplateSequenceSection::PostInitProperties()
```

AST · строки 24–31

```
28 Записывает в Parameters.HierarchicalBias значение 0
30 Вызывает Super::PostInitProperties()
```

<a id="sym-516629"></a>

## UTemplateSequenceSection::AddPropertyScale

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Section/TemplateSequenceSection.cpp, строка 33 · function

```
void UTemplateSequenceSection::AddPropertyScale(const FTemplateSectionPropertyScale & InPropertyScale)
```

AST · строки 33–37

```
35 Вызывает PropertyScales.Add(InPropertyScale)
36 Записывает в ChannelProxy значение nullptr
```

<a id="sym-516630"></a>

## UTemplateSequenceSection::RemovePropertyScale

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Section/TemplateSequenceSection.cpp, строка 39 · function

```
void UTemplateSequenceSection::RemovePropertyScale(int32 InIndex)
```

AST · строки 39–46

```
41 Если (ensure(PropertyScales.IsValidIndex(InIndex)))
43   Вызывает PropertyScales.RemoveAt(InIndex)
44   Записывает в ChannelProxy значение nullptr
```

<a id="sym-516631"></a>

## UTemplateSequenceSection::ShowCurveForChannel

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Section/TemplateSequenceSection.cpp, строка 48 · function

```
bool UTemplateSequenceSection::ShowCurveForChannel(const void * ChannelPtr) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 48–51

```
50 Возвращает true
```

<a id="sym-516632"></a>

## UTemplateSequenceSection::OnDilated

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Section/TemplateSequenceSection.cpp, строка 53 · function

```
void UTemplateSequenceSection::OnDilated(float DilationFactor,FFrameNumber Origin)
```

Передаёт управление Parameters.TimeScale.ScaleBy с аргументами 1.f / DilationFactor. Сам вызов записан как отдельная инструкция.

AST · строки 53–57

```
56 Вызывает Parameters.TimeScale.ScaleBy(1.f / DilationFactor)
```

<a id="sym-516633"></a>

## UTemplateSequenceSection::CacheChannelProxy

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Section/TemplateSequenceSection.cpp, строка 59 · function

```
EMovieSceneChannelProxyType UTemplateSequenceSection::CacheChannelProxy()
```

AST · строки 59–95

```
61 Объявляет — FMovieSceneChannelProxyData Channels;
63 Перебор — for (FTemplateSectionPropertyScale& PropertyScale : PropertyScales)
65   Ветка препроцессора — #if WITH_EDITOR
66     Объявляет — FName ChannelName = PropertyScale.PropertyBinding.PropertyPath;
67     Выбор ветви — switch (PropertyScale.PropertyScaleType)
69       Ветка ETemplateSectionPropertyScaleType::TransformPropertyLocationOnly
70         Записывает в ChannelName значение FName(*FString::Format(TEXT("{0}[Location]"), { ChannelName.ToString() }))
71         Выходит из ближайшего цикла или switch — break;
72       Ветка ETemplateSectionPropertyScaleType::TransformPropertyRotationOnly
73         Записывает в ChannelName значение FName(*FString::Format(TEXT("{0}[Rotation]"), { ChannelName.ToString() }))
74         Выходит из ближайшего цикла или switch — break;
75       Ветка default
76         Выходит из ближайшего цикла или switch — break;
79     Объявляет — FMovieSceneChannelMetaData ChannelMetaData;
80     Записывает в ChannelMetaData.Name значение ChannelName
81     Записывает в ChannelMetaData.bCanCollapseToTrack значение false
82     Записывает в ChannelMetaData.DisplayText значение FText::Format(LOCTEXT("PropertyScaleDisplayText", "{0} Multiplier"), FText::FromName(ChannelName))
83     Вызывает Channels.Add(PropertyScale.FloatChannel, ChannelMetaData, TMovieSceneExternalValue<float>())
85     Ветка препроцессора — #else
87       Вызывает Channels.Add(PropertyScale.FloatChannel)
92 Записывает в ChannelProxy значение MakeShared<FMovieSceneChannelProxy>(MoveTemp(Channels))
94 Возвращает EMovieSceneChannelProxyType::Dynamic
```

<a id="sym-516634"></a>

## UTemplateSequenceSection::PopulateEvaluationFieldImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Section/TemplateSequenceSection.cpp, строка 97 · function

```
bool UTemplateSequenceSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

AST · строки 97–113

```
99 Объявляет — const int32 EntityIndex = OutFieldBuilder->FindOrAddEntity(this, 0);
100 Объявляет — const int32 MetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
101 Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, EntityIndex, MetaDataIndex)
104 Цикл — for (int32 Index = 0; Index < PropertyScales.Num(); ++Index)
106   Объявляет — const FTemplateSectionPropertyScale& PropertyScale(PropertyScales[Index]);
107   Объявляет — const int32 PropertyScaleEntityIndex = OutFieldBuilder->FindOrAddEntity(this, Index + 1);
108   Объявляет — const int32 PropertyScaleMetaDataIndex = OutFieldBuilder->AddMetaData(InMetaData);
109   Вызывает OutFieldBuilder->AddPersistentEntity(EffectiveRange, PropertyScaleEntityIndex, PropertyScaleMetaDataIndex)
112 Возвращает true
```

<a id="sym-516635"></a>

## UTemplateSequenceSection::ImportEntityImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Section/TemplateSequenceSection.cpp, строка 115 · function

```
void UTemplateSequenceSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

AST · строки 115–179

```
117 Объявляет — using namespace UE::MovieScene;
119 Объявляет — UTemplateSequence* TemplateSubSequence = Cast<UTemplateSequence>(GetSequence());
120 Если (!TemplateSubSequence)
122   Завершает вызов без значения
125 Если (!EntityLinker->GetInstanceRegistry()->IsHandleValid(Params.Sequence.InstanceHandle))
127   Завершает вызов без значения
130 Объявляет — const FSubSequencePath PathToRoot = EntityLinker->GetInstanceRegistry()->GetInstance(Params.Sequence.InstanceHandle).GetSubSequencePath();
131 Объявляет — const FMovieSceneSequenceID ResolvedSequenceID = PathToRoot.ResolveChildSequenceID(GetSequenceID());
133 Если (Params.EntityID == 0)
138   Объявляет — FTemplateSequenceComponentData ComponentData;
139   Записывает в ComponentData.InnerOperand значение FMovieSceneEvaluationOperand(ResolvedSequenceID, TemplateSubSequence->GetRootObjectBindingID())
141   Объявляет — const FGuid ObjectBindingID = Params.GetObjectBindingID();
143   Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .AddConditional(FBuiltInComponentTypes::Get()->GenericObjectBinding, ObjectBindingID, ObjectBindingID.IsValid()) .Add(FTemplateSequenceComponentTypes::Get()->TemplateSequence, ComponentData) )
149   Вызывает BuildDefaultSubSectionComponents(EntityLinker, Params, OutImportedEntity)
151 Иначе
151   Если (ensure(PropertyScales.IsValidIndex(Params.EntityID - 1)))
154     Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
155     Объявляет — const FTemplateSequenceComponentTypes* TemplateSequenceComponents = FTemplateSequenceComponentTypes::Get();
157     Объявляет — const FTemplateSectionPropertyScale& PropertyScale(PropertyScales[Params.EntityID - 1]);
158     Объявляет — const bool bHasScale = ( PropertyScale.FloatChannel.GetNumKeys() > 0 || PropertyScale.FloatChannel.GetDefault().Get(1.f) != 1.f);
160     Если (bHasScale)
162       Вызывает OutImportedEntity->AddBuilder( FEntityBuilder() .Add( TemplateSequenceComponents->PropertyScale, FTemplateSequencePropertyScaleComponentData { ResolvedSequenceID, PropertyScale.ObjectBinding, PropertyScale.PropertyBinding, PropertyScale.PropertyScaleType }) .Add( BuiltInComponents->FloatChannel[0], FSourceFloatChannel(&PropertyScale.FloatChannel)) .AddMutualComponents())
```

<a id="sym-516636"></a>

## USequenceCameraShakePattern::USequenceCameraShakePattern

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/SequenceCameraShake.cpp, строка 13 · function

```
USequenceCameraShakePattern::USequenceCameraShakePattern(const FObjectInitializer & ObjInit)
```

AST · строки 13–24

```
14 Инициализирует — : Super(ObjInit) , PlayRate(1.f) , Scale(1.f) , BlendInTime(0.2f) , BlendOutTime(0.4f) , RandomSegmentDuration(0.f) , bRandomSegment(false)
22 Записывает в CameraStandIn значение CreateDefaultSubobject<UCameraAnimationSequenceCameraStandIn>(TEXT("CameraStandIn"), true)
23 Записывает в Player значение CreateDefaultSubobject<UCameraAnimationSequencePlayer>(TEXT("CameraShakePlayer"), true)
```

<a id="sym-516637"></a>

## USequenceCameraShakePattern::GetShakePatternInfoImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/SequenceCameraShake.cpp, строка 26 · function

```
void USequenceCameraShakePattern::GetShakePatternInfoImpl(FCameraShakeInfo & OutInfo) const
```

AST · строки 26–50

```
28 Если (Sequence != nullptr)
30   Если (UMovieScene* MovieScene = Sequence->GetMovieScene())
32     Объявляет — const float ActualPlayRate = (PlayRate > 0.f) ? PlayRate : 1.f;
34     Если (bRandomSegment)
36       Записывает в OutInfo.Duration значение FCameraShakeDuration(RandomSegmentDuration / ActualPlayRate)
38     Иначе
40       Объявляет — const FFrameRate TickResolution = MovieScene->GetTickResolution();
41       Объявляет — const TRange<FFrameNumber> PlaybackRange = MovieScene->GetPlaybackRange();
42       Объявляет — const float Duration = TickResolution.AsSeconds(PlaybackRange.Size<FFrameNumber>());
43       Записывает в OutInfo.Duration значение FCameraShakeDuration(Duration / ActualPlayRate)
46     Записывает в OutInfo.BlendIn значение BlendInTime
47     Записывает в OutInfo.BlendOut значение BlendOutTime
```

<a id="sym-516638"></a>

## USequenceCameraShakePattern::StartShakePatternImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/SequenceCameraShake.cpp, строка 52 · function

```
void USequenceCameraShakePattern::StartShakePatternImpl(const FCameraShakePatternStartParams & Params)
```

AST · строки 52–78

```
54 Объявляет — using namespace UE::MovieScene;
56 Если (!ensure(Sequence))
58   Завершает вызов без значения
62 Вызывает CameraStandIn->Initialize(Sequence)
65 Вызывает Player->SetBoundObjectOverride(CameraStandIn)
68 Объявляет — float DurationOverride = 0.f;
69 Если (Params.bOverrideDuration)
71   Записывает в DurationOverride значение Params.DurationOverride
73 Вызывает Player->Initialize(Sequence, 0, DurationOverride)
74 Вызывает Player->Play(bRandomSegment, bRandomSegment)
77 Вызывает State.Start(this, Params)
```

<a id="sym-516639"></a>

## USequenceCameraShakePattern::UpdateShakePatternImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/SequenceCameraShake.cpp, строка 80 · function

```
void USequenceCameraShakePattern::UpdateShakePatternImpl(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 80–101

```
82 Объявляет — const float BlendWeight = State.Update(Params.DeltaTime);
83 Если (State.IsPlaying())
85   Объявляет — const FFrameRate DisplayRate = Player->GetInputRate();
86   Объявляет — const FFrameTime CurrentPosition = Player->GetCurrentPosition();
88   Объявляет — const FFrameTime NewPosition = CurrentPosition + Params.DeltaTime * PlayRate * DisplayRate;
89   Вызывает UpdateCamera(NewPosition, Params.POV, OutResult)
91   Вызывает OutResult.ApplyScale(BlendWeight)
93 Иначе
98   Вызывает check(Player)
99   Вызывает Player->Stop()
```

<a id="sym-516640"></a>

## USequenceCameraShakePattern::ScrubShakePatternImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/SequenceCameraShake.cpp, строка 103 · function

```
void USequenceCameraShakePattern::ScrubShakePatternImpl(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 103–125

```
105 Объявляет — const float BlendWeight = State.Scrub(Params.AbsoluteTime);
106 Если (State.IsPlaying())
108   Если (Player->GetPlaybackStatus() != EMovieScenePlayerStatus::Playing)
110     Вызывает Player->Play(bRandomSegment, bRandomSegment)
113   Объявляет — const FFrameRate InputRate = Player->GetInputRate();
114   Объявляет — const FFrameTime NewPosition = Params.AbsoluteTime * PlayRate * InputRate;
115   Вызывает UpdateCamera(NewPosition, Params.POV, OutResult)
117   Вызывает OutResult.ApplyScale(BlendWeight)
119 Иначе
122   Вызывает check(Player)
123   Вызывает Player->Stop()
```

<a id="sym-516641"></a>

## USequenceCameraShakePattern::IsFinishedImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/SequenceCameraShake.cpp, строка 127 · function

```
bool USequenceCameraShakePattern::IsFinishedImpl() const
```

AST · строки 127–130

```
129 Возвращает (Player == nullptr || Player->GetPlaybackStatus() == EMovieScenePlayerStatus::Stopped)
```

<a id="sym-516642"></a>

## USequenceCameraShakePattern::StopShakePatternImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/SequenceCameraShake.cpp, строка 132 · function

```
void USequenceCameraShakePattern::StopShakePatternImpl(const FCameraShakePatternStopParams & Params)
```

AST · строки 132–148

```
134 Объявляет — using namespace UE::MovieScene;
136 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
137 Если (ensure(Player != nullptr && MovieScene != nullptr))
139   Если (Params.bImmediately)
142     Вызывает Player->Stop()
146   Вызывает State.Stop(Params.bImmediately)
```

<a id="sym-516643"></a>

## USequenceCameraShakePattern::TeardownShakePatternImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/SequenceCameraShake.cpp, строка 150 · function

```
void USequenceCameraShakePattern::TeardownShakePatternImpl()
```

AST · строки 150–160

```
152 Объявляет — using namespace UE::MovieScene;
156 Вызывает Player->Stop()
159 Записывает в State значение FCameraShakeState()
```

<a id="sym-516644"></a>

## USequenceCameraShakePattern::UpdateCamera

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/SequenceCameraShake.cpp, строка 162 · function

```
void USequenceCameraShakePattern::UpdateCamera(FFrameTime NewPosition,const FMinimalViewInfo & InPOV,FCameraShakePatternUpdateResult & OutResult)
```

AST · строки 162–206

```
164 Если (!ensure(Sequence))
166   Завершает вызов без значения
169 Если (!ensure(Player) || !Player->IsValid())
171   Завершает вызов без значения
174 Объявляет — using namespace UE::MovieScene;
176 Вызывает check(CameraStandIn)
178 Объявляет — UMovieSceneEntitySystemLinker* Linker = Player->GetEvaluationTemplate().GetEntitySystemLinker();
179 Вызывает CameraStandIn->Reset(InPOV, Linker)
182 Объявляет — const float OriginalFieldOfView = CameraStandIn->FieldOfView;
185 Вызывает Player->Update(NewPosition)
188 Вызывает CameraStandIn->RecalcDerivedData()
193 Объявляет — const FTransform ShakenTransform = CameraStandIn->GetTransform();
194 Записывает в OutResult.Location значение ShakenTransform.GetLocation() * Scale
195 Записывает в OutResult.Rotation значение ShakenTransform.GetRotation().Rotator() * Scale
199 Объявляет — const float ShakenFieldOfView = CameraStandIn->FieldOfView;
200 Объявляет — const float DeltaFieldOfView = ShakenFieldOfView - OriginalFieldOfView;
201 Записывает в OutResult.FOV значение DeltaFieldOfView * Scale
204 Записывает в OutResult.PostProcessSettings значение CameraStandIn->PostProcessSettings
205 Записывает в OutResult.PostProcessBlendWeight значение CameraStandIn->PostProcessBlendWeight
```

<a id="sym-516645"></a>

## UTemplateSequenceSystem::UTemplateSequenceSystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 25 · function

```
UTemplateSequenceSystem::UTemplateSequenceSystem(const FObjectInitializer & ObjInit)
```

AST · строки 25–44

```
26 Инициализирует — : UMovieSceneEntitySystem(ObjInit)
28 Объявляет — using namespace UE::MovieScene;
30 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
31 Объявляет — FTemplateSequenceComponentTypes* TemplateSequenceComponents = FTemplateSequenceComponentTypes::Get();
33 Записывает в Phase значение UE::MovieScene::ESystemPhase::Spawn
34 Записывает в RelevantComponent значение TemplateSequenceComponents->TemplateSequence
36 Если (HasAnyFlags(RF_ClassDefaultObject))
38   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneSpawnablesSystem::StaticClass())
42 Вызывает ApplicableFilter.Filter.All({ TemplateSequenceComponents->TemplateSequence })
43 Вызывает ApplicableFilter.Filter.Any({ BuiltInComponents->Tags.NeedsLink, BuiltInComponents->Tags.NeedsUnlink })
```

<a id="sym-516646"></a>

## UTemplateSequenceSystem::OnRun

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 46 · function

```
void UTemplateSequenceSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 46–101

```
48 Объявляет — using namespace UE::MovieScene;
51 Если (!ApplicableFilter.Matches(Linker->EntityManager))
53   Завершает вызов без значения
56 Объявляет — FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
57 Объявляет — FTemplateSequenceComponentTypes* TemplateSequenceComponents = FTemplateSequenceComponentTypes::Get();
59 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
61 Объявляет — auto SetupTeardownBindingOverrides = [BuiltInComponents, InstanceRegistry]( FEntityAllocationIteratorItem AllocationItem, TRead<FInstanceHandle> InstanceHandles, TRead<FGuid> ObjectBindingIDs, TRead<FTemplateSequenceComponentData> TemplateSequenceDatas) { const FComponentMask& Mask = AllocationItem.GetAllocationType(); const bool bHasNeedsLink = Mask.Contains(BuiltInComponents->Tags.NeedsLink); const bool bHasNeedsUnlink = Mask.Contains(BuiltInComponents->Tags.NeedsUnlink); const int32 Num = AllocationItem.GetAllocation()->Num(); for (int32 Index = 0; Index < Num; ++Index) { const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandles[Index]); const FGuid& ObjectBindingID = ObjectBindingIDs[Index]; const FTemplateSequenceComponentData& TemplateSequenceData = TemplateSequenceDatas[Index]; IStaticBindingOverridesPlaybackCapability* StaticOverrides = SequenceInstance.GetSharedPlaybackState()->FindCapability<IStaticBindingOverridesPlaybackCapability>(); if (ensure(StaticOverrides)) { if (bHasNeedsLink) { const FMovieSceneSequenceID SequenceID = SequenceInstance.GetSequenceID(); const FMovieSceneEvaluationOperand OuterOperand(SequenceID, ObjectBindingID); StaticOverrides->AddBindingOverride(TemplateSequenceData.InnerOperand, OuterOperand); } else if (bHasNeedsUnlink) { StaticOverrides->RemoveBindingOverride(TemplateSequenceData.InnerOperand); } } } };
95 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->InstanceHandle) .Read(BuiltInComponents->GenericObjectBinding) .Read(TemplateSequenceComponents->TemplateSequence) .FilterAny({ BuiltInComponents->Tags.NeedsLink, BuiltInComponents->Tags.NeedsUnlink }) .Iterate_PerAllocation(&Linker->EntityManager, SetupTeardownBindingOverrides)
```

<a id="sym-516647"></a>

## UTemplateSequenceSystem::OnRun::__anon2fe523370102

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 66 · function

```
UTemplateSequenceSystem::OnRun::__anon2fe523370102( FEntityAllocationIteratorItem AllocationItem, TRead<FInstanceHandle> InstanceHandles, TRead<FGuid> ObjectBindingIDs, TRead<FTemplateSequenceComponentData> TemplateSequenceDatas)
```

Лямбда AST · строки 66–93

```
61 Захват лямбды — [BuiltInComponents, InstanceRegistry]
67 Объявляет — const FComponentMask& Mask = AllocationItem.GetAllocationType();
68 Объявляет — const bool bHasNeedsLink = Mask.Contains(BuiltInComponents->Tags.NeedsLink);
69 Объявляет — const bool bHasNeedsUnlink = Mask.Contains(BuiltInComponents->Tags.NeedsUnlink);
71 Объявляет — const int32 Num = AllocationItem.GetAllocation()->Num();
72 Цикл — for (int32 Index = 0; Index < Num; ++Index)
74   Объявляет — const FSequenceInstance& SequenceInstance = InstanceRegistry->GetInstance(InstanceHandles[Index]);
75   Объявляет — const FGuid& ObjectBindingID = ObjectBindingIDs[Index];
76   Объявляет — const FTemplateSequenceComponentData& TemplateSequenceData = TemplateSequenceDatas[Index];
78   Объявляет — IStaticBindingOverridesPlaybackCapability* StaticOverrides = SequenceInstance.GetSharedPlaybackState()->FindCapability<IStaticBindingOverridesPlaybackCapability>();
79   Если (ensure(StaticOverrides))
81     Если (bHasNeedsLink)
83       Объявляет — const FMovieSceneSequenceID SequenceID = SequenceInstance.GetSequenceID();
84       Объявляет — const FMovieSceneEvaluationOperand OuterOperand(SequenceID, ObjectBindingID);
85       Вызывает StaticOverrides->AddBindingOverride(TemplateSequenceData.InnerOperand, OuterOperand)
87     Иначе
87       Если (bHasNeedsUnlink)
89         Вызывает StaticOverrides->RemoveBindingOverride(TemplateSequenceData.InnerOperand)
```

<a id="sym-516648"></a>

## UTemplateSequencePropertyScalingInstantiatorSystem::UTemplateSequencePropertyScalingInstantiatorSystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 103 · function

```
UTemplateSequencePropertyScalingInstantiatorSystem::UTemplateSequencePropertyScalingInstantiatorSystem(const FObjectInitializer & ObjInit)
```

AST · строки 103–120

```
104 Инициализирует — : Super(ObjInit)
106 Объявляет — using namespace UE::MovieScene;
108 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
109 Объявляет — const FTemplateSequenceComponentTypes* TemplateSequenceComponents = FTemplateSequenceComponentTypes::Get();
112 Записывает в Phase значение ESystemPhase::Instantiation
113 Записывает в RelevantComponent значение TemplateSequenceComponents->PropertyScale
115 Если (HasAnyFlags(RF_ClassDefaultObject))
118   Вызывает DefineComponentConsumer(GetClass(), BuiltInComponents->BoundObject)
```

<a id="sym-516649"></a>

## UTemplateSequencePropertyScalingInstantiatorSystem::OnRun

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 122 · function

```
void UTemplateSequencePropertyScalingInstantiatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 122–249

```
124 Объявляет — using namespace UE::MovieScene;
126 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
127 Объявляет — const FTemplateSequenceComponentTypes* TemplateSequenceComponents = FTemplateSequenceComponentTypes::Get();
129 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
132 Объявляет — auto GatherNewPropertyScaledInstances = [this, InstanceRegistry]( const FMovieSceneEntityID EntityID, const FRootInstanceHandle RootInstanceHandle, const FTemplateSequencePropertyScaleComponentData& PropertyScale) { FPropertyScaledInstanceKey Key(RootInstanceHandle, PropertyScale.SubSequenceID); FPropertyScaleEntityIDs& PropertyScaleEntities = PropertyScaledInstances.FindOrAdd(Key); if (!PropertyScaleEntities.Contains(EntityID)) { PropertyScaleEntities.Add(EntityID); switch (PropertyScale.PropertyScaleType) { case ETemplateSectionPropertyScaleType::FloatProperty: ++FloatScaleUseCount; break; case ETemplateSectionPropertyScaleType::TransformPropertyLocationOnly: case ETemplateSectionPropertyScaleType::TransformPropertyRotationOnly: ++TransformScaleUseCount; break; } } };
157 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->RootInstanceHandle) .Read(TemplateSequenceComponents->PropertyScale) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .Iterate_PerEntity(&Linker->EntityManager, GatherNewPropertyScaledInstances)
165 Объявляет — auto RemoveOldPropertyScaledInstances = [this, InstanceRegistry]( const FMovieSceneEntityID EntityID, const FRootInstanceHandle RootInstanceHandle, const FTemplateSequencePropertyScaleComponentData& PropertyScale) { FPropertyScaledInstanceKey Key(RootInstanceHandle, PropertyScale.SubSequenceID); if (FPropertyScaleEntityIDs* PropertyScaleEntities = PropertyScaledInstances.Find(Key)) { if (PropertyScaleEntities->Remove(EntityID) > 0) { switch (PropertyScale.PropertyScaleType) { case ETemplateSectionPropertyScaleType::FloatProperty: --FloatScaleUseCount; break; case ETemplateSectionPropertyScaleType::TransformPropertyLocationOnly: case ETemplateSectionPropertyScaleType::TransformPropertyRotationOnly: --TransformScaleUseCount; break; } } if (PropertyScaleEntities->Num() == 0) { PropertyScaledInstances.Remove(Key); } } };
194 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->RootInstanceHandle) .Read(TemplateSequenceComponents->PropertyScale) .FilterAll({ BuiltInComponents->Tags.NeedsUnlink, TemplateSequenceComponents->PropertyScale }) .Iterate_PerEntity(&Linker->EntityManager, RemoveOldPropertyScaledInstances)
204 Объявляет — TArray<TTuple<FMovieSceneEntityID, FGuid>> PropertyScaledEntities;
206 Объявляет — auto ComputeReverseLookupBinding = [this, BuiltInComponents, &PropertyScaledEntities]( const FMovieSceneEntityID EntityID, const FRootInstanceHandle RootInstanceHandle, const FMovieSceneSequenceID* OptSequenceID, const FMovieSceneEntityID ParentEntity, UObject* const BoundObject) { FMovieSceneSequenceID SequenceID = OptSequenceID ? *OptSequenceID : MovieSceneSequenceID::Root; if (!PropertyScaledInstances.Contains(FPropertyScaledInstanceKey(RootInstanceHandle, SequenceID))) { return; } if (ParentEntity.IsValid()) { TOptionalComponentReader<FGuid> Reader = Linker->EntityManager.ReadComponent(ParentEntity, BuiltInComponents->GenericObjectBinding); if (ensure(Reader.IsValid())) { const FGuid ObjectBindingID = *Reader.ComponentAtIndex(0); PropertyScaledEntities.Emplace(EntityID, ObjectBindingID); } } };
230 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->RootInstanceHandle) .ReadOptional(BuiltInComponents->SequenceID) .Read(BuiltInComponents->ParentEntity) .Read(BuiltInComponents->BoundObject) .FilterAll({ BuiltInComponents->Tags.NeedsLink }) .Iterate_PerEntity(&Linker->EntityManager, ComputeReverseLookupBinding)
241 Перебор — for (const TTuple<FMovieSceneEntityID, FGuid>& Pair : PropertyScaledEntities)
243   Вызывает FEntityBuilder() .Add(TemplateSequenceComponents->PropertyScaleReverseBindingLookup, Pair.Get<1>()) // Stop constants from being optimized since we need them to be re-computed every frame to remove the scale .AddTag(BuiltInComponents->Tags.DontOptimizeConstants) .MutateExisting(&Linker->EntityManager, Pair.Get<0>())
```

<a id="sym-516650"></a>

## UTemplateSequencePropertyScalingInstantiatorSystem::OnRun::__anon2fe523370202

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 136 · function

```
UTemplateSequencePropertyScalingInstantiatorSystem::OnRun::__anon2fe523370202( const FMovieSceneEntityID EntityID, const FRootInstanceHandle RootInstanceHandle, const FTemplateSequencePropertyScaleComponentData& PropertyScale)
```

Лямбда AST · строки 136–155

```
132 Захват лямбды — [this, InstanceRegistry]
137 Объявляет — FPropertyScaledInstanceKey Key(RootInstanceHandle, PropertyScale.SubSequenceID);
139 Объявляет — FPropertyScaleEntityIDs& PropertyScaleEntities = PropertyScaledInstances.FindOrAdd(Key);
140 Если (!PropertyScaleEntities.Contains(EntityID))
142   Вызывает PropertyScaleEntities.Add(EntityID)
144   Выбор ветви — switch (PropertyScale.PropertyScaleType)
146     Ветка ETemplateSectionPropertyScaleType::FloatProperty
147       Операция — ++FloatScaleUseCount
148       Выходит из ближайшего цикла или switch — break;
149     Ветка ETemplateSectionPropertyScaleType::TransformPropertyLocationOnly
150     Ветка ETemplateSectionPropertyScaleType::TransformPropertyRotationOnly
151       Операция — ++TransformScaleUseCount
152       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-516651"></a>

## UTemplateSequencePropertyScalingInstantiatorSystem::OnRun::__anon2fe523370302

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 169 · function

```
UTemplateSequencePropertyScalingInstantiatorSystem::OnRun::__anon2fe523370302( const FMovieSceneEntityID EntityID, const FRootInstanceHandle RootInstanceHandle, const FTemplateSequencePropertyScaleComponentData& PropertyScale)
```

Лямбда AST · строки 169–192

```
165 Захват лямбды — [this, InstanceRegistry]
170 Объявляет — FPropertyScaledInstanceKey Key(RootInstanceHandle, PropertyScale.SubSequenceID);
172 Если (FPropertyScaleEntityIDs* PropertyScaleEntities = PropertyScaledInstances.Find(Key))
174   Если (PropertyScaleEntities->Remove(EntityID) > 0)
176     Выбор ветви — switch (PropertyScale.PropertyScaleType)
178       Ветка ETemplateSectionPropertyScaleType::FloatProperty
179         Операция — --FloatScaleUseCount
180         Выходит из ближайшего цикла или switch — break;
181       Ветка ETemplateSectionPropertyScaleType::TransformPropertyLocationOnly
182       Ветка ETemplateSectionPropertyScaleType::TransformPropertyRotationOnly
183         Операция — --TransformScaleUseCount
184         Выходит из ближайшего цикла или switch — break;
187   Если (PropertyScaleEntities->Num() == 0)
189     Вызывает PropertyScaledInstances.Remove(Key)
```

<a id="sym-516652"></a>

## UTemplateSequencePropertyScalingInstantiatorSystem::OnRun::__anon2fe523370402

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 212 · function

```
UTemplateSequencePropertyScalingInstantiatorSystem::OnRun::__anon2fe523370402( const FMovieSceneEntityID EntityID, const FRootInstanceHandle RootInstanceHandle, const FMovieSceneSequenceID* OptSequenceID, const FMovieSceneEntityID ParentEntity, UObject* const BoundObject)
```

Лямбда AST · строки 212–228

```
206 Захват лямбды — [this, BuiltInComponents, &PropertyScaledEntities]
213 Объявляет — FMovieSceneSequenceID SequenceID = OptSequenceID ? *OptSequenceID : MovieSceneSequenceID::Root;
214 Если (!PropertyScaledInstances.Contains(FPropertyScaledInstanceKey(RootInstanceHandle, SequenceID)))
216   Завершает вызов без значения
219 Если (ParentEntity.IsValid())
221   Объявляет — TOptionalComponentReader<FGuid> Reader = Linker->EntityManager.ReadComponent(ParentEntity, BuiltInComponents->GenericObjectBinding);
222   Если (ensure(Reader.IsValid()))
224     Объявляет — const FGuid ObjectBindingID = *Reader.ComponentAtIndex(0);
225     Вызывает PropertyScaledEntities.Emplace(EntityID, ObjectBindingID)
```

<a id="sym-516653"></a>

## UTemplateSequencePropertyScalingEvaluatorSystem::UTemplateSequencePropertyScalingEvaluatorSystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 251 · function

```
UTemplateSequencePropertyScalingEvaluatorSystem::UTemplateSequencePropertyScalingEvaluatorSystem(const FObjectInitializer & ObjInit)
```

AST · строки 251–279

```
252 Инициализирует — : UMovieSceneEntitySystem(ObjInit)
254 Объявляет — using namespace UE::MovieScene;
256 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
257 Объявляет — const FTemplateSequenceComponentTypes* TemplateSequenceComponents = FTemplateSequenceComponentTypes::Get();
259 Записывает в Phase значение ESystemPhase::Scheduling
260 Записывает в RelevantComponent значение TemplateSequenceComponents->PropertyScale
262 Если (HasAnyFlags(RF_ClassDefaultObject))
266   Вызывает DefineImplicitPrerequisite(UFloatChannelEvaluatorSystem::StaticClass(), GetClass())
267   Вызывает DefineImplicitPrerequisite(UDoubleChannelEvaluatorSystem::StaticClass(), GetClass())
268   Вызывает DefineImplicitPrerequisite(UMovieSceneBaseValueEvaluatorSystem::StaticClass(), GetClass())
270   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieScenePiecewiseDoubleBlenderSystem::StaticClass())
273   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneFloatPropertySystem::StaticClass())
274   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieSceneComponentTransformSystem::StaticClass())
275   Вызывает DefineImplicitPrerequisite(GetClass(), UMovieScene3DTransformPropertySystem::StaticClass())
277   Вызывает DefineComponentConsumer(GetClass(), BuiltInComponents->BoundObject)
```

<a id="sym-516654"></a>

## UTemplateSequencePropertyScalingEvaluatorSystem::ResetPropertyScales

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 281 · function

```
void UTemplateSequencePropertyScalingEvaluatorSystem::ResetPropertyScales()
```

Передаёт управление PropertyScales.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 281–284

```
283 Вызывает PropertyScales.Reset()
```

<a id="sym-516655"></a>

## UTemplateSequencePropertyScalingEvaluatorSystem::AddPropertyScale

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 286 · function

```
void UTemplateSequencePropertyScalingEvaluatorSystem::AddPropertyScale(const FPropertyScaleKey & Key,const FPropertyScaleValue & Value)
```

AST · строки 286–296

```
288 Объявляет — FMultiPropertyScaleValue& MultiValue = PropertyScales.FindOrAdd(Key);
292 Если (ensure(MultiValue.Values.Num() < 2))
294   Вызывает MultiValue.Values.Add(Value)
```

<a id="sym-516656"></a>

## UTemplateSequencePropertyScalingEvaluatorSystem::FindPropertyScales

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 298 · function

```
void UTemplateSequencePropertyScalingEvaluatorSystem::FindPropertyScales(const FPropertyScaleKey & Key,FPropertyScaleValueArray & OutValues) const
```

AST · строки 298–305

```
300 Если (const FMultiPropertyScaleValue* MultiValue = PropertyScales.Find(Key))
302   Вызывает ensure(MultiValue->Values.Num() <= 2)
303   Вызывает OutValues.Append(MultiValue->Values)
```

<a id="sym-516657"></a>

## UE::MovieScene::ScalePropertyValue

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 313 · function

```
void UE::MovieScene::ScalePropertyValue(float InScale,TReadOptional<ValueType> InBaseValues,WriteAccessor InOutValues,int32 Index)
```

AST · строки 313–327

```
315 Если (InOutValues)
317   Если (InBaseValues)
319     Объявляет — const float BaseValue = InBaseValues[Index];
320     Записывает в InOutValues[Index] значение (InOutValues[Index] - BaseValue) * InScale + BaseValue
322   Иначе
324     Обновляет InOutValues[Index] операцией *= с InScale
```

<a id="sym-516658"></a>

## UE::MovieScene::FGatherPropertyScales::FGatherPropertyScales

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 336 · function

```
UE::MovieScene::FGatherPropertyScales::FGatherPropertyScales(UEvaluatorSystem * InEvaluatorSystem)
```

AST · строки 336–341

```
337 Инициализирует — : EvaluatorSystem(InEvaluatorSystem)
339 Вызывает check(InEvaluatorSystem)
340 Записывает в InstanceRegistry значение InEvaluatorSystem->GetLinker()->GetInstanceRegistry()
```

<a id="sym-516659"></a>

## UE::MovieScene::FGatherPropertyScales::PreTask

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 343 · function

```
void UE::MovieScene::FGatherPropertyScales::PreTask()
```

Передаёт управление EvaluatorSystem->ResetPropertyScales без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 343–347

```
346 Вызывает EvaluatorSystem->ResetPropertyScales()
```

<a id="sym-516660"></a>

## UE::MovieScene::FGatherPropertyScales::ForEachEntity

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 349 · function

```
void UE::MovieScene::FGatherPropertyScales::ForEachEntity(const FRootInstanceHandle & RootInstanceHandle,const FTemplateSequencePropertyScaleComponentData & PropertyScale,float ScaleFactor) const
```

Передаёт управление EvaluatorSystem->AddPropertyScale с аргументами  UEvaluatorSystem::FPropertyScaleKey { RootInstanceHandle, PropertyScale.SubSequenceID, PropertyScale.ObjectBinding, PropertyScale.PropertyBinding.PropertyPath }, UEvaluatorSystem::FPropertyScaleValue { PropertyScale.PropertyScaleType, ScaleFactor }. Сам вызов записан как отдельная инструкция.

AST · строки 349–358

```
355 Вызывает EvaluatorSystem->AddPropertyScale( UEvaluatorSystem::FPropertyScaleKey { RootInstanceHandle, PropertyScale.SubSequenceID, PropertyScale.ObjectBinding, PropertyScale.PropertyBinding.PropertyPath }, UEvaluatorSystem::FPropertyScaleValue { PropertyScale.PropertyScaleType, ScaleFactor })
```

<a id="sym-516661"></a>

## UE::MovieScene::FScaleTransformProperties::FScaleTransformProperties

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 367 · function

```
UE::MovieScene::FScaleTransformProperties::FScaleTransformProperties(const UEvaluatorSystem * InEvaluatorSystem)
```

AST · строки 367–371

```
368 Инициализирует — : EvaluatorSystem(InEvaluatorSystem)
370 Вызывает check(InEvaluatorSystem)
```

<a id="sym-516662"></a>

## UE::MovieScene::FScaleTransformProperties::ForEachAllocation

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 373 · function

```
void UE::MovieScene::FScaleTransformProperties::ForEachAllocation(FEntityAllocation * Allocation,TRead<FRootInstanceHandle> RootInstanceHandles,TReadOptional<FMovieSceneSequenceID> SequenceIDs,TRead<FMovieScenePropertyBinding> PropertyBindings,TRead<FGuid> ReverseBindingLookups,TReadOptional<double> BaseLocationXs,TReadOptional<double> BaseLocationYs,TReadOptional<double> BaseLocationZs,TReadOptional<double> BaseRotationXs,TReadOptional<double> BaseRotationYs,TReadOptional<double> BaseRotationZs,TWriteOptional<double> LocationXs,TWriteOptional<double> LocationYs,TWriteOptional<double> LocationZs,TWriteOptional<double> RotationXs,TWriteOptional<double> RotationYs,TWriteOptional<double> RotationZs) const
```

AST · строки 373–425

```
388 Цикл — for (int32 Index = 0; Index < Allocation->Num(); ++Index)
390   Объявляет — const FRootInstanceHandle InstanceHandle = RootInstanceHandles[Index];
391   Объявляет — const FMovieScenePropertyBinding& PropertyBinding = PropertyBindings[Index];
392   Объявляет — const FGuid ObjectBindingID = ReverseBindingLookups[Index];
393   Объявляет — const FMovieSceneSequenceID SequenceID = SequenceIDs ? SequenceIDs[Index] : MovieSceneSequenceID::Root;
395   Вызывает ensure(ObjectBindingID.IsValid())
397   Объявляет — UEvaluatorSystem::FPropertyScaleValueArray TransformScales;
398   Вызывает EvaluatorSystem->FindPropertyScales( UEvaluatorSystem::FPropertyScaleKey { InstanceHandle, SequenceID, ObjectBindingID, PropertyBinding.PropertyPath }, TransformScales)
401   Перебор — for (const UEvaluatorSystem::FPropertyScaleValue& TransformScale : TransformScales)
403     Объявляет — const float ScaleFactor = TransformScale.Get<1>();
405     Выбор ветви — switch (TransformScale.Get<0>())
407       Ветка ETemplateSectionPropertyScaleType::TransformPropertyLocationOnly
408         Вызывает ScalePropertyValue(ScaleFactor, BaseLocationXs, LocationXs, Index)
409         Вызывает ScalePropertyValue(ScaleFactor, BaseLocationYs, LocationYs, Index)
410         Вызывает ScalePropertyValue(ScaleFactor, BaseLocationZs, LocationZs, Index)
411         Выходит из ближайшего цикла или switch — break;
413       Ветка ETemplateSectionPropertyScaleType::TransformPropertyRotationOnly
414         Вызывает ScalePropertyValue(ScaleFactor, BaseRotationXs, RotationXs, Index)
415         Вызывает ScalePropertyValue(ScaleFactor, BaseRotationYs, RotationYs, Index)
416         Вызывает ScalePropertyValue(ScaleFactor, BaseRotationZs, RotationZs, Index)
417         Выходит из ближайшего цикла или switch — break;
419       Ветка default
420         Вызывает ensureMsgf(false, TEXT("Unsupported or invalid transform property scale type."))
421         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-516663"></a>

## UE::MovieScene::FScaleFloatProperties::FScaleFloatProperties

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 434 · function

```
UE::MovieScene::FScaleFloatProperties::FScaleFloatProperties(const UEvaluatorSystem * InEvaluatorSystem)
```

AST · строки 434–438

```
435 Инициализирует — : EvaluatorSystem(InEvaluatorSystem)
437 Вызывает check(InEvaluatorSystem)
```

<a id="sym-516664"></a>

## UE::MovieScene::FScaleFloatProperties::ForEachAllocation

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 440 · function

```
void UE::MovieScene::FScaleFloatProperties::ForEachAllocation(FEntityAllocation * Allocation,TRead<FRootInstanceHandle> RootInstanceHandles,TReadOptional<FMovieSceneSequenceID> SequenceIDs,TRead<FMovieScenePropertyBinding> PropertyBindings,TRead<FGuid> ReverseBindingLookups,TReadOptional<double> BasePropertyValues,TWrite<double> PropertyValues) const
```

AST · строки 440–475

```
449 Цикл — for (int32 Index = 0; Index < Allocation->Num(); ++Index)
451   Объявляет — const FRootInstanceHandle InstanceHandle = RootInstanceHandles[Index];
452   Объявляет — const FMovieScenePropertyBinding& PropertyBinding = PropertyBindings[Index];
453   Объявляет — const FGuid ObjectBindingID = ReverseBindingLookups[Index];
454   Объявляет — const FMovieSceneSequenceID SequenceID = SequenceIDs ? SequenceIDs[Index] : MovieSceneSequenceID::Root;
455   Вызывает ensure(ObjectBindingID.IsValid())
457   Объявляет — UEvaluatorSystem::FPropertyScaleValueArray PropertyScales;
458   Вызывает EvaluatorSystem->FindPropertyScales( UEvaluatorSystem::FPropertyScaleKey { InstanceHandle, SequenceID, ObjectBindingID, PropertyBinding.PropertyPath }, PropertyScales)
461   Перебор — for (const UEvaluatorSystem::FPropertyScaleValue& PropertyScale : PropertyScales)
463     Объявляет — const float ScaleFactor = PropertyScale.Get<1>();
464     Выбор ветви — switch (PropertyScale.Get<0>())
466       Ветка ETemplateSectionPropertyScaleType::FloatProperty
467         Вызывает ScalePropertyValue(ScaleFactor, BasePropertyValues, PropertyValues, Index)
468         Выходит из ближайшего цикла или switch — break;
469       Ветка default
470         Вызывает ensureMsgf(false, TEXT("Unsupported or invalid float property scale type."))
471         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-516665"></a>

## UTemplateSequencePropertyScalingEvaluatorSystem::OnSchedulePersistentTasks

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 481 · function

```
void UTemplateSequencePropertyScalingEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

AST · строки 481–546

```
483 Объявляет — using namespace UE::MovieScene;
485 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
486 Объявляет — const FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
487 Объявляет — const FTemplateSequenceComponentTypes* TemplateSequenceComponents = FTemplateSequenceComponentTypes::Get();
489 Объявляет — const FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
490 Объявляет — const UTemplateSequencePropertyScalingInstantiatorSystem* InstantiatorSystem = Linker->FindSystem<UTemplateSequencePropertyScalingInstantiatorSystem>();
497 Объявляет — FTaskID GatherTask = FEntityTaskBuilder() .Read(BuiltInComponents->RootInstanceHandle) .Read(TemplateSequenceComponents->PropertyScale) .Read(BuiltInComponents->DoubleResult[0]) .Schedule_PerEntity<FGatherPropertyScales>(&Linker->EntityManager, TaskScheduler, this);
506 Если (ensure(InstantiatorSystem) && InstantiatorSystem->HasAnyTransformScales())
508   Объявляет — FTaskID ScaleTransformTask = FEntityTaskBuilder() .Read(BuiltInComponents->RootInstanceHandle) .ReadOptional(BuiltInComponents->SequenceID) .Read(BuiltInComponents->PropertyBinding) .Read(TemplateSequenceComponents->PropertyScaleReverseBindingLookup) .ReadOptional(BuiltInComponents->BaseDouble[0]) .ReadOptional(BuiltInComponents->BaseDouble[1]) .ReadOptional(BuiltInComponents->BaseDouble[2]) .ReadOptional(BuiltInComponents->BaseDouble[3]) .ReadOptional(BuiltInComponents->BaseDouble[4]) .ReadOptional(BuiltInComponents->BaseDouble[5]) .WriteOptional(BuiltInComponents->DoubleResult[0]) .WriteOptional(BuiltInComponents->DoubleResult[1]) .WriteOptional(BuiltInComponents->DoubleResult[2]) .WriteOptional(BuiltInComponents->DoubleResult[3]) .WriteOptional(BuiltInComponents->DoubleResult[4]) .WriteOptional(BuiltInComponents->DoubleResult[5]) .FilterAny({ TrackComponents->ComponentTransform.PropertyTag, TrackComponents->Transform.PropertyTag }) .Fork_PerAllocation<FScaleTransformProperties>(&Linker->EntityManager, TaskScheduler, this);
528   Вызывает TaskScheduler->AddPrerequisite(GatherTask, ScaleTransformTask)
532 Если (ensure(InstantiatorSystem) && InstantiatorSystem->HasAnyFloatScales())
534   Объявляет — FTaskID ScaleFloatTask = FEntityTaskBuilder() .Read(BuiltInComponents->RootInstanceHandle) .ReadOptional(BuiltInComponents->SequenceID) .Read(BuiltInComponents->PropertyBinding) .Read(TemplateSequenceComponents->PropertyScaleReverseBindingLookup) .ReadOptional(BuiltInComponents->BaseDouble[0]) .Write(BuiltInComponents->DoubleResult[0]) .FilterAll({ TrackComponents->Float.PropertyTag }) .Fork_PerAllocation<FScaleFloatProperties>(&Linker->EntityManager, TaskScheduler, this);
544   Вызывает TaskScheduler->AddPrerequisite(GatherTask, ScaleFloatTask)
```

<a id="sym-516666"></a>

## UTemplateSequencePropertyScalingEvaluatorSystem::OnRun

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.cpp, строка 548 · function

```
void UTemplateSequencePropertyScalingEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 548–615

```
550 Объявляет — using namespace UE::MovieScene;
552 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
553 Объявляет — const FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
554 Объявляет — const FTemplateSequenceComponentTypes* TemplateSequenceComponents = FTemplateSequenceComponentTypes::Get();
556 Объявляет — const FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
557 Объявляет — const UTemplateSequencePropertyScalingInstantiatorSystem* InstantiatorSystem = Linker->FindSystem<UTemplateSequencePropertyScalingInstantiatorSystem>();
560 Вызывает PropertyScales.Reset()
567 Объявляет — FGraphEventRef GatherTask = FEntityTaskBuilder() .Read(BuiltInComponents->RootInstanceHandle) .Read(TemplateSequenceComponents->PropertyScale) .Read(BuiltInComponents->DoubleResult[0]) .Dispatch_PerEntity<FGatherPropertyScales>(&Linker->EntityManager, InPrerequisites, &Subsequents, this);
572 Если (GatherTask)
574   Вызывает InPrerequisites.AddRootTask(GatherTask)
579 Если (ensure(InstantiatorSystem) && InstantiatorSystem->HasAnyTransformScales())
581   Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->RootInstanceHandle) .ReadOptional(BuiltInComponents->SequenceID) .Read(BuiltInComponents->PropertyBinding) .Read(TemplateSequenceComponents->PropertyScaleReverseBindingLookup) .ReadOptional(BuiltInComponents->BaseDouble[0]) .ReadOptional(BuiltInComponents->BaseDouble[1]) .ReadOptional(BuiltInComponents->BaseDouble[2]) .ReadOptional(BuiltInComponents->BaseDouble[3]) .ReadOptional(BuiltInComponents->BaseDouble[4]) .ReadOptional(BuiltInComponents->BaseDouble[5]) .WriteOptional(BuiltInComponents->DoubleResult[0]) .WriteOptional(BuiltInComponents->DoubleResult[1]) .WriteOptional(BuiltInComponents->DoubleResult[2]) .WriteOptional(BuiltInComponents->DoubleResult[3]) .WriteOptional(BuiltInComponents->DoubleResult[4]) .WriteOptional(BuiltInComponents->DoubleResult[5]) .FilterAny({ TrackComponents->ComponentTransform.PropertyTag, TrackComponents->Transform.PropertyTag }) .Dispatch_PerAllocation<FScaleTransformProperties>(&Linker->EntityManager, InPrerequisites, &Subsequents, this)
603 Если (ensure(InstantiatorSystem) && InstantiatorSystem->HasAnyFloatScales())
605   Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->RootInstanceHandle) .ReadOptional(BuiltInComponents->SequenceID) .Read(BuiltInComponents->PropertyBinding) .Read(TemplateSequenceComponents->PropertyScaleReverseBindingLookup) .ReadOptional(BuiltInComponents->BaseDouble[0]) .Write(BuiltInComponents->DoubleResult[0]) .FilterAll({ TrackComponents->Float.PropertyTag }) .Dispatch_PerAllocation<FScaleFloatProperties>(&Linker->EntityManager, InPrerequisites, &Subsequents, this)
```

<a id="sym-516667"></a>

## UTemplateSequenceSystem::UTemplateSequenceSystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.h, строка 18 · prototype

```
UTemplateSequenceSystem::UTemplateSequenceSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0517.md#sym-516645)

<a id="sym-516668"></a>

## UTemplateSequenceSystem::OnRun

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.h, строка 21 · prototype

```
void UTemplateSequenceSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0517.md#sym-516646)

<a id="sym-516669"></a>

## UTemplateSequencePropertyScalingInstantiatorSystem::UTemplateSequencePropertyScalingInstantiatorSystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.h, строка 34 · prototype

```
UTemplateSequencePropertyScalingInstantiatorSystem::UTemplateSequencePropertyScalingInstantiatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0517.md#sym-516648)

<a id="sym-516670"></a>

## UTemplateSequencePropertyScalingInstantiatorSystem::HasAnyFloatScales

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.h, строка 36 · function

```
bool UTemplateSequencePropertyScalingInstantiatorSystem::HasAnyFloatScales() const
```

Результат определяет оператор > для левого операнда FloatScaleUseCount и правого операнда 0.

AST · строки 36–36

```
36 Возвращает FloatScaleUseCount > 0
```

<a id="sym-516671"></a>

## UTemplateSequencePropertyScalingInstantiatorSystem::HasAnyTransformScales

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.h, строка 37 · function

```
bool UTemplateSequencePropertyScalingInstantiatorSystem::HasAnyTransformScales() const
```

Результат определяет оператор > для левого операнда TransformScaleUseCount и правого операнда 0.

AST · строки 37–37

```
37 Возвращает TransformScaleUseCount > 0
```

<a id="sym-516672"></a>

## UTemplateSequencePropertyScalingInstantiatorSystem::OnRun

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.h, строка 41 · prototype

```
void UTemplateSequencePropertyScalingInstantiatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0517.md#sym-516649)

<a id="sym-516673"></a>

## UTemplateSequencePropertyScalingEvaluatorSystem::UTemplateSequencePropertyScalingEvaluatorSystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.h, строка 61 · prototype

```
UTemplateSequencePropertyScalingEvaluatorSystem::UTemplateSequencePropertyScalingEvaluatorSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0517.md#sym-516653)

<a id="sym-516674"></a>

## UTemplateSequencePropertyScalingEvaluatorSystem::ResetPropertyScales

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.h, строка 68 · prototype

```
void UTemplateSequencePropertyScalingEvaluatorSystem::ResetPropertyScales()
```

[Разбор связанной реализации](symbols-0517.md#sym-516654)

<a id="sym-516675"></a>

## UTemplateSequencePropertyScalingEvaluatorSystem::AddPropertyScale

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.h, строка 69 · prototype

```
void UTemplateSequencePropertyScalingEvaluatorSystem::AddPropertyScale(const FPropertyScaleKey & Key,const FPropertyScaleValue & Value)
```

[Разбор связанной реализации](symbols-0517.md#sym-516655)

<a id="sym-516676"></a>

## UTemplateSequencePropertyScalingEvaluatorSystem::FindPropertyScales

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.h, строка 70 · prototype

```
void UTemplateSequencePropertyScalingEvaluatorSystem::FindPropertyScales(const FPropertyScaleKey & Key,FPropertyScaleValueArray & OutValues) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516656)

<a id="sym-516677"></a>

## UTemplateSequencePropertyScalingEvaluatorSystem::OnSchedulePersistentTasks

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.h, строка 74 · prototype

```
void UTemplateSequencePropertyScalingEvaluatorSystem::OnSchedulePersistentTasks(UE::MovieScene::IEntitySystemScheduler * TaskScheduler)
```

[Разбор связанной реализации](symbols-0517.md#sym-516665)

<a id="sym-516678"></a>

## UTemplateSequencePropertyScalingEvaluatorSystem::OnRun

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Systems/TemplateSequenceSystem.h, строка 75 · prototype

```
void UTemplateSequencePropertyScalingEvaluatorSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0517.md#sym-516666)

<a id="sym-516679"></a>

## DEFINE_LOG_CATEGORY

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 21 · prototype

```
DEFINE_LOG_CATEGORY(LogTemplateSequence)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-516680"></a>

## UTemplateSequence::UTemplateSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 23 · function

```
UTemplateSequence::UTemplateSequence(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–28

```
24 Инициализирует — : Super(ObjectInitializer) , MovieScene(nullptr)
27 Записывает в bParentContextsAreSignificant значение true
```

<a id="sym-516681"></a>

## UTemplateSequence::Initialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 30 · function

```
void UTemplateSequence::Initialize()
```

AST · строки 30–41

```
32 Записывает в MovieScene значение NewObject<UMovieScene>(this, NAME_None, RF_Transactional)
34 Вызывает MovieScene->SetEvaluationType(EMovieSceneEvaluationType::WithSubFrames)
36 Объявляет — FFrameRate TickResolution(24000, 1);
37 Вызывает MovieScene->SetTickResolutionDirectly(TickResolution)
39 Объявляет — FFrameRate DisplayRate(30, 1);
40 Вызывает MovieScene->SetDisplayRate(DisplayRate)
```

<a id="sym-516682"></a>

## UTemplateSequence::GetRootObjectBindingID

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 43 · function

```
FGuid UTemplateSequence::GetRootObjectBindingID() const
```

AST · строки 43–52

```
45 Если (MovieScene != nullptr && MovieScene->GetSpawnableCount() > 0)
47   Объявляет — const FMovieSceneSpawnable& FirstSpawnable = MovieScene->GetSpawnable(0);
48   Возвращает FirstSpawnable.GetGuid()
51 Возвращает FGuid()
```

<a id="sym-516683"></a>

## UTemplateSequence::GetRootObjectSpawnableTemplate

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 54 · function

```
const UObject * UTemplateSequence::GetRootObjectSpawnableTemplate() const
```

AST · строки 54–62

```
56 Если (MovieScene != nullptr && MovieScene->GetSpawnableCount() > 0)
58   Объявляет — const FMovieSceneSpawnable& FirstSpawnable = MovieScene->GetSpawnable(0);
59   Возвращает FirstSpawnable.GetObjectTemplate()
61 Возвращает nullptr
```

<a id="sym-516684"></a>

## UTemplateSequence::BindPossessableObject

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 64 · function

```
void UTemplateSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

AST · строки 64–71

```
66 Если (UActorComponent* Component = Cast<UActorComponent>(&PossessedObject))
68   Объявляет — const FName ComponentName = Component->GetFName();
69   Вызывает BoundActorComponents.Add(ObjectId, ComponentName)
```

<a id="sym-516685"></a>

## UTemplateSequence::CanPossessObject

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 73 · function

```
bool UTemplateSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

AST · строки 73–94

```
75 Объявляет — UClass* ExpectedActorClass = BoundActorClass.Get();
76 Если (!ExpectedActorClass)
78   Возвращает false
81 Объявляет — UActorComponent* Component = Cast<UActorComponent>(&Object);
82 Если (!Component)
84   Возвращает false
87 Объявляет — AActor* Owner = Component->GetOwner();
88 Если (!Owner || !Owner->IsA(ExpectedActorClass))
90   Возвращает false
93 Возвращает true
```

<a id="sym-516686"></a>

## UTemplateSequence::LocateBoundObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 96 · function

```
void UTemplateSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 96–114

```
98 Объявляет — AActor* Actor = Cast<AActor>(Context);
99 Если (Actor == nullptr)
101   Завершает вызов без значения
104 Объявляет — const FName* ComponentName = BoundActorComponents.Find(ObjectId);
105 Если (ComponentName == nullptr)
107   Завершает вызов без значения
110 Если (UActorComponent* FoundComponent = FindObject<UActorComponent>(Actor, *ComponentName->ToString(), EFindObjectFlags::None))
112   Вызывает OutObjects.Add(FoundComponent)
```

<a id="sym-516687"></a>

## UTemplateSequence::GetMovieScene

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 116 · function

```
UMovieScene * UTemplateSequence::GetMovieScene() const
```

AST · строки 116–119

```
118 Возвращает MovieScene
```

<a id="sym-516688"></a>

## UTemplateSequence::GetParentObject

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 121 · function

```
UObject * UTemplateSequence::GetParentObject(UObject * Object) const
```

AST · строки 121–129

```
123 Если (UActorComponent* Component = Cast<UActorComponent>(Object))
125   Возвращает Component->GetOwner()
128 Возвращает nullptr
```

<a id="sym-516689"></a>

## UTemplateSequence::UnbindPossessableObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 131 · function

```
void UTemplateSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

Передаёт управление BoundActorComponents.Remove с аргументами ObjectId. Сам вызов записан как отдельная инструкция.

AST · строки 131–134

```
133 Вызывает BoundActorComponents.Remove(ObjectId)
```

<a id="sym-516690"></a>

## UTemplateSequence::UnbindObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 136 · function

```
void UTemplateSequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * Context)
```

Передаёт управление BoundActorComponents.Remove с аргументами ObjectId. Сам вызов записан как отдельная инструкция.

AST · строки 136–139

```
138 Вызывает BoundActorComponents.Remove(ObjectId)
```

<a id="sym-516691"></a>

## UTemplateSequence::UnbindInvalidObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 141 · function

```
void UTemplateSequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * Context)
```

Передаёт управление BoundActorComponents.Remove с аргументами ObjectId. Сам вызов записан как отдельная инструкция.

AST · строки 141–144

```
143 Вызывает BoundActorComponents.Remove(ObjectId)
```

<a id="sym-516692"></a>

## UTemplateSequence::FindOrAddBinding

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 146 · function

```
FGuid UTemplateSequence::FindOrAddBinding(UObject * InObject)
```

AST · строки 146–230

```
148 Объявляет — UObject* ParentObject = GetParentObject(InObject);
149 Объявляет — FGuid ParentGuid = ParentObject ? FindOrAddBinding(ParentObject) : FGuid();
151 Если (ParentObject && !ParentGuid.IsValid())
153   Вызывает UE_LOGF(LogTemplateSequence, Error, "Unable to possess object '%ls' because it's parent could not be bound.", *InObject->GetName())
154   Возвращает FGuid()
158 Объявляет — UWorld* World = InObject->GetWorld();
159 Вызывает ensure(World)
161 Объявляет — ATemplateSequenceActor* OutActor = nullptr;
162 Объявляет — UTemplateSequencePlayer* Player = UTemplateSequencePlayer::CreateTemplateSequencePlayer(World, this, FMovieSceneSequencePlaybackSettings(), OutActor);
163 Вызывает ensure(Player)
166 Записывает в OutActor->BindingOverride.bOverridesDefault значение false
168 Вызывает Player->Initialize(this, World, FMovieSceneSequencePlaybackSettings())
169 Вызывает Player->GetEvaluationState()->AssignSequence(MovieSceneSequenceID::Root, *this, *Player)
170 Вызывает Player->PlayTo(FMovieSceneSequencePlaybackParams(MovieScene->GetPlaybackRange().GetLowerBoundValue(), EUpdatePositionMethod::Play), FMovieSceneSequencePlayToParams())
172 Объявляет — FGuid FoundBinding;
173 Цикл — for (int32 BindingIndex = 0; !FoundBinding.IsValid() && BindingIndex < ((const UMovieScene*)MovieScene)->GetBindings().Num(); ++BindingIndex)
175   Перебор — for (TWeakObjectPtr<UObject> BoundObject : Player->FindBoundObjects(((const UMovieScene*)MovieScene)->GetBindings()[BindingIndex].GetObjectGuid(), MovieSceneSequenceID::Root))
177     Если (BoundObject.IsValid() && BoundObject.Get()->GetClass() == InObject->GetClass())
179       Если (!ParentObject || BoundObject.Get()->GetName() == InObject->GetName())
181         Записывает в FoundBinding значение ((const UMovieScene*)MovieScene)->GetBindings()[BindingIndex].GetObjectGuid()
182         Выходит из ближайшего цикла или switch — break;
188 Если (!FoundBinding.IsValid())
190   Объявляет — FGuid ExistingID = Player->FindObjectId(*InObject, MovieSceneSequenceID::Root);
191   Если (ExistingID.IsValid())
193     Записывает в FoundBinding значение ExistingID
197 Вызывает Player->Stop()
198 Если (OutActor)
200   Вызывает World->DestroyActor(OutActor)
203 Если (FoundBinding.IsValid())
205   Возвращает FoundBinding
209 Объявляет — const FGuid NewGuid = MovieScene->AddPossessable(InObject->GetName(), InObject->GetClass());
212 Если (ParentGuid.IsValid())
214   Объявляет — FMovieScenePossessable* ChildPossessable = MovieScene->FindPossessable(NewGuid);
215   Если (ensure(ChildPossessable))
217     Вызывает ChildPossessable->SetParent(ParentGuid, MovieScene)
220   Объявляет — FMovieSceneSpawnable* ParentSpawnable = MovieScene->FindSpawnable(ParentGuid);
221   Если (ParentSpawnable)
223     Вызывает ParentSpawnable->AddChildPossessable(NewGuid)
227 Вызывает BindPossessableObject(NewGuid, *InObject, ParentObject)
229 Возвращает NewGuid
```

<a id="sym-516693"></a>

## UTemplateSequence::CreatePossessable

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 232 · function

```
FGuid UTemplateSequence::CreatePossessable(UObject * ObjectToPossess)
```

Возвращает результат FindOrAddBinding с аргументами ObjectToPossess. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает FindOrAddBinding(ObjectToPossess)
```

<a id="sym-516694"></a>

## UTemplateSequence::AllowsSpawnableObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 237 · function

```
bool UTemplateSequence::AllowsSpawnableObjects() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 237–240

```
239 Возвращает true
```

<a id="sym-516695"></a>

## UTemplateSequence::MakeSpawnableTemplateFromInstance

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 242 · function

```
UObject * UTemplateSequence::MakeSpawnableTemplateFromInstance(UObject & InSourceObject,FName ObjectName)
```

Возвращает результат MovieSceneHelpers::MakeSpawnableTemplateFromInstance с аргументами InSourceObject, MovieScene, ObjectName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 242–245

```
244 Возвращает MovieSceneHelpers::MakeSpawnableTemplateFromInstance(InSourceObject, MovieScene, ObjectName)
```

<a id="sym-516696"></a>

## UTemplateSequence::GetAssetRegistryTags

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 247 · function

```
void UTemplateSequence::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 247–252

```
249 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
250 Вызывает Super::GetAssetRegistryTags(OutTags)
251 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-516697"></a>

## UTemplateSequence::GetAssetRegistryTags

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 254 · function

```
void UTemplateSequence::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 254–267

```
256 Вызывает Super::GetAssetRegistryTags(Context)
258 Если (BoundActorClass.IsValid())
260   Объявляет — FAssetRegistryTag Tag("BoundActorClass", BoundActorClass->GetPathName(), FAssetRegistryTag::TT_Alphabetical);
261   Вызывает Context.AddTag(Tag)
263 Иначе
265   Вызывает Context.AddTag(FAssetRegistryTag("BoundActorClass", "(None)", FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-516698"></a>

## UTemplateSequence::ThreadedPostLoadAssetRegistryTagsOverride

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 271 · function

```
void UTemplateSequence::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

AST · строки 271–285

```
273 Вызывает Super::ThreadedPostLoadAssetRegistryTagsOverride(Context)
275 Объявляет — static const FName BoundActorClassTagName(TEXT("BoundActorClass"));
276 Объявляет — FString BoundActorClassTagValue = Context.GetAssetData().GetTagValueRef<FString>(BoundActorClassTagName);
277 Если (!BoundActorClassTagValue.IsEmpty() && FPackageName::IsShortPackageName(BoundActorClassTagValue))
279   Объявляет — FTopLevelAssetPath BoundActorClassPathName = UClass::TryConvertShortTypeNameToPathName<UStruct>(BoundActorClassTagValue, ELogVerbosity::Warning, TEXT("UTemplateSequence::ThreadedPostLoadAssetRegistryTagsOverride"));
280   Если (!BoundActorClassPathName.IsNull())
282     Вызывает Context.AddTagToUpdate(FAssetRegistryTag(BoundActorClassTagName, BoundActorClassPathName.ToString(), FAssetRegistryTag::TT_Alphabetical))
```

<a id="sym-516699"></a>

## UTemplateSequence::GetDisplayName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 287 · function

```
FText UTemplateSequence::GetDisplayName() const
```

Возвращает результат UMovieSceneSequence::GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает UMovieSceneSequence::GetDisplayName()
```

<a id="sym-516700"></a>

## UTemplateSequence::IsTrackSupportedImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 292 · function

```
ETrackSupport UTemplateSequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

AST · строки 292–301

```
294 Если (InTrackClass == UMovieSceneSkeletalAnimationTrack::StaticClass() || InTrackClass == UMovieSceneSpawnTrack::StaticClass())
297   Возвращает ETrackSupport::Supported
300 Возвращает Super::IsTrackSupportedImpl(InTrackClass)
```

<a id="sym-516701"></a>

## UTemplateSequence::GetAssetRegistryTagMetadata

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequence.cpp, строка 303 · function

```
void UTemplateSequence::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

AST · строки 303–313

```
305 Вызывает Super::GetAssetRegistryTagMetadata(OutMetadata)
307 Вызывает OutMetadata.Add( "BoundActorClass", FAssetRegistryTagMetadata() .SetDisplayName(NSLOCTEXT("TemplateSequence", "BoundActorClass_Label", "Bound Actor Class")) .SetTooltip(NSLOCTEXT("TemplateSequence", "BoundActorClass_Tooltip", "The type of actor bound to this template sequence")) )
```

<a id="sym-516702"></a>

## ATemplateSequenceActor::ATemplateSequenceActor

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 11 · function

```
ATemplateSequenceActor::ATemplateSequenceActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–21

```
12 Инициализирует — : Super(ObjectInitializer)
14 Объявляет — USceneComponent* SceneComponent = CreateDefaultSubobject<USceneComponent>(TEXT("SceneComp"));
15 Записывает в RootComponent значение SceneComponent
17 Записывает в SequencePlayer значение ObjectInitializer.CreateDefaultSubobject<UTemplateSequencePlayer>(this, "AnimationPlayer")
```

<a id="sym-516703"></a>

## ATemplateSequenceActor::PostInitProperties

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 23 · function

```
void ATemplateSequenceActor::PostInitProperties()
```

AST · строки 23–30

```
25 Вызывает Super::PostInitProperties()
29 Вызывает SequencePlayer->SetPlaybackClient(this)
```

<a id="sym-516704"></a>

## ATemplateSequenceActor::PostLoad

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 32 · function

```
void ATemplateSequenceActor::PostLoad()
```

Передаёт управление Super::PostLoad без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–36

```
34 Вызывает Super::PostLoad()
```

<a id="sym-516705"></a>

## ATemplateSequenceActor::GetLifetimeReplicatedProps

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 38 · function

```
void ATemplateSequenceActor::GetLifetimeReplicatedProps(TArray<FLifetimeProperty> & OutLifetimeProps) const
```

AST · строки 38–43

```
40 Вызывает Super::GetLifetimeReplicatedProps(OutLifetimeProps)
42 Вызывает DOREPLIFETIME(ATemplateSequenceActor, SequencePlayer)
```

<a id="sym-516706"></a>

## ATemplateSequenceActor::GetSequencePlayer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 45 · function

```
UTemplateSequencePlayer * ATemplateSequenceActor::GetSequencePlayer() const
```

AST · строки 45–48

```
47 Возвращает SequencePlayer && SequencePlayer->GetSequence() ? SequencePlayer : nullptr
```

<a id="sym-516707"></a>

## ATemplateSequenceActor::PostInitializeComponents

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 50 · function

```
void ATemplateSequenceActor::PostInitializeComponents()
```

AST · строки 50–57

```
52 Вызывает Super::PostInitializeComponents()
54 Вызывает SequencePlayer->InitializeForTick(this)
56 Вызывает InitializePlayer()
```

<a id="sym-516708"></a>

## ATemplateSequenceActor::BeginPlay

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 59 · function

```
void ATemplateSequenceActor::BeginPlay()
```

AST · строки 59–67

```
61 Вызывает Super::BeginPlay()
63 Если (PlaybackSettings.bAutoPlay)
65   Вызывает SequencePlayer->Play()
```

<a id="sym-516709"></a>

## ATemplateSequenceActor::EndPlay

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 69 · function

```
void ATemplateSequenceActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 69–79

```
71 Если (SequencePlayer)
74   Вызывает SequencePlayer->Stop()
75   Вызывает SequencePlayer->TearDown()
78 Вызывает Super::EndPlay(EndPlayReason)
```

<a id="sym-516710"></a>

## ATemplateSequenceActor::GetSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 81 · function

```
UTemplateSequence * ATemplateSequenceActor::GetSequence() const
```

AST · строки 81–84

```
83 Возвращает Cast<UTemplateSequence>(TemplateSequence.ResolveObject())
```

<a id="sym-516711"></a>

## ATemplateSequenceActor::LoadSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 86 · function

```
UTemplateSequence * ATemplateSequenceActor::LoadSequence() const
```

AST · строки 86–89

```
88 Возвращает Cast<UTemplateSequence>(TemplateSequence.TryLoad())
```

<a id="sym-516712"></a>

## ATemplateSequenceActor::SetSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 91 · function

```
void ATemplateSequenceActor::SetSequence(UTemplateSequence * InSequence)
```

AST · строки 91–102

```
93 Если (!SequencePlayer->IsPlaying())
95   Записывает в TemplateSequence значение InSequence
97   Если (InSequence)
99     Вызывает SequencePlayer->Initialize(InSequence, GetWorld(), PlaybackSettings)
```

<a id="sym-516713"></a>

## ATemplateSequenceActor::InitializePlayer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 104 · function

```
void ATemplateSequenceActor::InitializePlayer()
```

AST · строки 104–131

```
106 Если (TemplateSequence.IsValid() && GetWorld()->IsGameWorld())
109   Объявляет — UTemplateSequence* TemplateSequenceAsset = GetSequence();
110   Если (TemplateSequenceAsset)
113     Если (TemplateSequenceAsset != SequencePlayer->GetSequence())
115       Вызывает SequencePlayer->Initialize(TemplateSequenceAsset, GetWorld(), PlaybackSettings)
118   Иначе
118     Если (!IsAsyncLoading())
120       Записывает в TemplateSequenceAsset значение LoadSequence()
121       Если (TemplateSequenceAsset != SequencePlayer->GetSequence())
123         Вызывает SequencePlayer->Initialize(TemplateSequenceAsset, GetWorld(), PlaybackSettings)
126     Иначе
128       Вызывает LoadPackageAsync(TemplateSequence.GetLongPackageName(), FLoadPackageAsyncDelegate::CreateUObject(this, &ATemplateSequenceActor::OnSequenceLoaded))
```

<a id="sym-516714"></a>

## ATemplateSequenceActor::OnSequenceLoaded

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 133 · function

```
void ATemplateSequenceActor::OnSequenceLoaded(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result)
```

AST · строки 133–143

```
135 Если (Result == EAsyncLoadingResult::Succeeded)
137   Объявляет — UTemplateSequence* TemplateSequenceAsset = GetSequence();
138   Если (SequencePlayer && SequencePlayer->GetSequence() != TemplateSequenceAsset)
140     Вызывает SequencePlayer->Initialize(TemplateSequenceAsset, GetWorld(), PlaybackSettings)
```

<a id="sym-516715"></a>

## ATemplateSequenceActor::RetrieveBindingOverrides

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 145 · function

```
bool ATemplateSequenceActor::RetrieveBindingOverrides(const FGuid & InBindingId,FMovieSceneSequenceID InSequenceID,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

AST · строки 145–171

```
149 Объявляет — UTemplateSequence* TemplateSequenceObject = GetSequence();
150 Если (!TemplateSequenceObject)
152   Возвращает true
155 Объявляет — const FGuid RootBindingID = TemplateSequenceObject->GetRootObjectBindingID();
156 Если (!RootBindingID.IsValid())
158   Возвращает true
160 Если (RootBindingID != InBindingId)
162   Возвращает true
165 Если (UObject* Object = BindingOverride.Object.Get())
167   Вызывает OutObjects.Add(Object)
170 Возвращает !BindingOverride.bOverridesDefault
```

<a id="sym-516716"></a>

## ATemplateSequenceActor::GetInstanceData

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 173 · function

```
UObject * ATemplateSequenceActor::GetInstanceData() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 173–176

```
175 Возвращает nullptr
```

<a id="sym-516717"></a>

## ATemplateSequenceActor::SetBinding

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 178 · function

```
void ATemplateSequenceActor::SetBinding(AActor * Actor,bool bOverridesDefault)
```

AST · строки 178–193

```
180 Записывает в BindingOverride.Object значение Actor
181 Записывает в BindingOverride.bOverridesDefault значение bOverridesDefault
184 Объявляет — UTemplateSequence* TemplateSequenceObject = GetSequence();
185 Если (SequencePlayer && TemplateSequenceObject)
187   Объявляет — const FGuid RootBindingID = TemplateSequenceObject->GetRootObjectBindingID();
188   Если (RootBindingID.IsValid())
190     Вызывает SequencePlayer->GetEvaluationState()->Invalidate(RootBindingID, MovieSceneSequenceID::Root)
```

<a id="sym-516718"></a>

## ATemplateSequenceActor::GetReferencedContentObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceActor.cpp, строка 197 · function

```
bool ATemplateSequenceActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

AST · строки 197–209

```
199 Объявляет — UTemplateSequence* TemplateSequenceAsset = LoadSequence();
201 Если (TemplateSequenceAsset)
203   Вызывает Objects.Add(TemplateSequenceAsset)
206 Вызывает Super::GetReferencedContentObjects(Objects)
208 Возвращает true
```

<a id="sym-516719"></a>

## UE::MovieScene::FTemplateSequenceComponentTypes::Get

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceComponentTypes.cpp, строка 12 · function

```
FTemplateSequenceComponentTypes * UE::MovieScene::FTemplateSequenceComponentTypes::Get()
```

AST · строки 12–20

```
14 Объявляет — static TUniquePtr<FTemplateSequenceComponentTypes> GTemplateSequenceComponentTypes;
15 Если (!GTemplateSequenceComponentTypes.IsValid())
17   Вызывает GTemplateSequenceComponentTypes.Reset(new FTemplateSequenceComponentTypes)
19 Возвращает GTemplateSequenceComponentTypes.Get()
```

<a id="sym-516720"></a>

## UE::MovieScene::FTemplateSequenceComponentTypes::FTemplateSequenceComponentTypes

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceComponentTypes.cpp, строка 22 · function

```
UE::MovieScene::FTemplateSequenceComponentTypes::FTemplateSequenceComponentTypes()
```

AST · строки 22–36

```
24 Объявляет — using namespace UE::MovieScene;
26 Объявляет — FComponentRegistry* ComponentRegistry = UMovieSceneEntitySystemLinker::GetComponents();
28 Вызывает ComponentRegistry->NewComponentType(&TemplateSequence, TEXT("Template Sequence"))
29 Вызывает ComponentRegistry->NewComponentType(&PropertyScale, TEXT("Template Sequence Property Scale"))
30 Вызывает ComponentRegistry->NewComponentType(&PropertyScaleReverseBindingLookup, TEXT("Property Scale Reverse Binding Lookup"))
32 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(TemplateSequence)
33 Вызывает ComponentRegistry->Factories.DuplicateChildComponent(PropertyScale)
35 Записывает в Tags.IsPropertyScaled значение ComponentRegistry->NewTag(TEXT("Is Property Scaled"))
```

<a id="sym-516721"></a>

## FTemplateSequenceModule::StartupModule

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceModule.cpp, строка 10 · function

```
void FTemplateSequenceModule::StartupModule()
```

Передаёт управление UCameraAnimationSequenceCameraStandIn::RegisterCameraStandIn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает UCameraAnimationSequenceCameraStandIn::RegisterCameraStandIn()
```

<a id="sym-516722"></a>

## FTemplateSequenceModule::ShutdownModule

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceModule.cpp, строка 15 · function

```
void FTemplateSequenceModule::ShutdownModule()
```

Передаёт управление UCameraAnimationSequenceCameraStandIn::UnregisterCameraStandIn без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 15–18

```
17 Вызывает UCameraAnimationSequenceCameraStandIn::UnregisterCameraStandIn()
```

<a id="sym-516723"></a>

## IMPLEMENT_MODULE

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceModule.cpp, строка 21 · prototype

```
IMPLEMENT_MODULE(FTemplateSequenceModule,TemplateSequence)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-516724"></a>

## UTemplateSequencePlayer::UTemplateSequencePlayer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequencePlayer.cpp, строка 11 · function

```
UTemplateSequencePlayer::UTemplateSequencePlayer(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-516725"></a>

## UTemplateSequencePlayer::CreateTemplateSequencePlayer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequencePlayer.cpp, строка 16 · function

```
UTemplateSequencePlayer * UTemplateSequencePlayer::CreateTemplateSequencePlayer(UObject * WorldContextObject,UTemplateSequence * TemplateSequence,FMovieSceneSequencePlaybackSettings Settings,ATemplateSequenceActor * & OutActor)
```

AST · строки 16–49

```
18 Если (TemplateSequence == nullptr)
20   Возвращает nullptr
23 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull);
24 Если (World == nullptr)
26   Возвращает nullptr
29 Объявляет — FActorSpawnParameters SpawnParams;
30 Записывает в SpawnParams.SpawnCollisionHandlingOverride значение ESpawnActorCollisionHandlingMethod::AlwaysSpawn
31 Обновляет SpawnParams.ObjectFlags операцией |= с RF_Transient
32 Записывает в SpawnParams.bAllowDuringConstructionScript значение true
35 Записывает в SpawnParams.bDeferConstruction значение true
37 Объявляет — ATemplateSequenceActor* Actor = World->SpawnActor<ATemplateSequenceActor>(SpawnParams);
39 Записывает в Actor->PlaybackSettings значение Settings
40 Записывает в Actor->TemplateSequence значение TemplateSequence
42 Вызывает Actor->InitializePlayer()
43 Записывает в OutActor значение Actor
45 Объявляет — FTransform DefaultTransform;
46 Вызывает Actor->FinishSpawning(DefaultTransform)
48 Возвращает Actor->SequencePlayer
```

<a id="sym-516726"></a>

## UTemplateSequencePlayer::Initialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequencePlayer.cpp, строка 51 · function

```
void UTemplateSequencePlayer::Initialize(UMovieSceneSequence * InSequence,UWorld * InWorld,const FMovieSceneSequencePlaybackSettings & InSettings)
```

AST · строки 51–58

```
53 Записывает в SpawnRegister значение MakeShareable(new FTemplateSequenceSpawnRegister())
55 Записывает в World значение InWorld
57 Вызывает Super::Initialize(InSequence, InSettings)
```

<a id="sym-516727"></a>

## UTemplateSequencePlayer::GetPlaybackContext

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequencePlayer.cpp, строка 60 · function

```
UObject * UTemplateSequencePlayer::GetPlaybackContext() const
```

Возвращает результат World.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает World.Get()
```

<a id="sym-516728"></a>

## FTemplateSequenceSpawnRegister::FTemplateSequenceSpawnRegister

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/TemplateSequenceSpawnRegister.cpp, строка 5 · function

```
FTemplateSequenceSpawnRegister::FTemplateSequenceSpawnRegister()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-516729"></a>

## USequenceCameraShakeTestUtil::GetCameraCachePOV

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Tests/SequenceCameraShakeTestUtil.cpp, строка 8 · function

```
FMinimalViewInfo USequenceCameraShakeTestUtil::GetCameraCachePOV(APlayerController * PlayerController)
```

Возвращает результат PlayerController->PlayerCameraManager->GetCameraCacheView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает PlayerController->PlayerCameraManager->GetCameraCacheView()
```

<a id="sym-516730"></a>

## USequenceCameraShakeTestUtil::GetLastFrameCameraCachePOV

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Tests/SequenceCameraShakeTestUtil.cpp, строка 13 · function

```
FMinimalViewInfo USequenceCameraShakeTestUtil::GetLastFrameCameraCachePOV(APlayerController * PlayerController)
```

Возвращает результат PlayerController->PlayerCameraManager->GetLastFrameCameraCacheView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает PlayerController->PlayerCameraManager->GetLastFrameCameraCacheView()
```

<a id="sym-516731"></a>

## USequenceCameraShakeTestUtil::GetPostProcessBlendCache

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Tests/SequenceCameraShakeTestUtil.cpp, строка 18 · function

```
bool USequenceCameraShakeTestUtil::GetPostProcessBlendCache(APlayerController * PlayerController,int32 PPIndex,FPostProcessSettings & OutPPSettings,float & OutPPBlendWeight)
```

AST · строки 18–30

```
20 Объявляет — const TArray<FPostProcessSettings>* PPSettings;
21 Объявляет — const TArray<float>* PPBlendWeights;
22 Вызывает PlayerController->PlayerCameraManager->GetCachedPostProcessBlends(PPSettings, PPBlendWeights)
23 Если (ensure(PPSettings && PPSettings->Num() > PPIndex && PPBlendWeights && PPBlendWeights->Num() > PPIndex))
25   Записывает в OutPPSettings значение (*PPSettings)[0]
26   Записывает в OutPPBlendWeight значение (*PPBlendWeights)[0]
27   Возвращает true
29 Возвращает false
```

<a id="sym-516732"></a>

## USequenceCameraShakeTestUtil::GetCameraCachePOV

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Tests/SequenceCameraShakeTestUtil.h, строка 18 · prototype

```
FMinimalViewInfo USequenceCameraShakeTestUtil::GetCameraCachePOV(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0517.md#sym-516729)

<a id="sym-516733"></a>

## USequenceCameraShakeTestUtil::GetLastFrameCameraCachePOV

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Tests/SequenceCameraShakeTestUtil.h, строка 21 · prototype

```
FMinimalViewInfo USequenceCameraShakeTestUtil::GetLastFrameCameraCachePOV(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0517.md#sym-516730)

<a id="sym-516734"></a>

## USequenceCameraShakeTestUtil::GetPostProcessBlendCache

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Tests/SequenceCameraShakeTestUtil.h, строка 24 · prototype

```
bool USequenceCameraShakeTestUtil::GetPostProcessBlendCache(APlayerController * PlayerController,int32 PPIndex,FPostProcessSettings & OutPPSettings,float & OutPPBlendWeight)
```

[Разбор связанной реализации](symbols-0517.md#sym-516731)

<a id="sym-516735"></a>

## UTemplateSequenceTrack::UTemplateSequenceTrack

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Tracks/TemplateSequenceTrack.cpp, строка 13 · function

```
UTemplateSequenceTrack::UTemplateSequenceTrack(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–17

```
14 Инициализирует — : Super(ObjectInitializer)
16 Вызывает SupportedBlendTypes.Add(EMovieSceneBlendType::Absolute)
```

<a id="sym-516736"></a>

## UTemplateSequenceTrack::SupportsType

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Tracks/TemplateSequenceTrack.cpp, строка 19 · function

```
bool UTemplateSequenceTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

AST · строки 19–22

```
21 Возвращает SectionClass == UTemplateSequenceSection::StaticClass()
```

<a id="sym-516737"></a>

## UTemplateSequenceTrack::CreateNewSection

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Tracks/TemplateSequenceTrack.cpp, строка 24 · function

```
UMovieSceneSection * UTemplateSequenceTrack::CreateNewSection()
```

AST · строки 24–27

```
26 Возвращает NewObject<UTemplateSequenceSection>(this, NAME_None, RF_Transactional)
```

<a id="sym-516738"></a>

## UTemplateSequenceTrack::AddNewTemplateSequenceSection

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Tracks/TemplateSequenceTrack.cpp, строка 29 · function

```
UMovieSceneSection * UTemplateSequenceTrack::AddNewTemplateSequenceSection(FFrameNumber KeyTime,UTemplateSequence * InSequence)
```

AST · строки 29–46

```
31 Объявляет — UTemplateSequenceSection* NewSection = Cast<UTemplateSequenceSection>(CreateNewSection());
33 Объявляет — UMovieScene* OuterMovieScene = GetTypedOuter<UMovieScene>();
34 Объявляет — UMovieScene* InnerMovieScene = InSequence->GetMovieScene();
36 Объявляет — int32 InnerSequenceLength = UE::MovieScene::DiscreteSize(InnerMovieScene->GetPlaybackRange());
37 Объявляет — FFrameTime OuterSequenceLength = ConvertFrameTime(InnerSequenceLength, InnerMovieScene->GetTickResolution(), OuterMovieScene->GetTickResolution());
39 Вызывает NewSection->InitialPlacement(Sections, KeyTime, OuterSequenceLength.FrameNumber.Value, SupportsMultipleRows())
40 Вызывает NewSection->SetSequence(InSequence)
43 Вызывает AddSection(*NewSection)
45 Возвращает NewSection
```

<a id="sym-516739"></a>

## UTemplateSequenceTrack::GetDisplayName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Private/Tracks/TemplateSequenceTrack.cpp, строка 50 · function

```
FText UTemplateSequenceTrack::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "TrackName", "Template Animation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–53

```
52 Возвращает LOCTEXT("TrackName", "Template Animation")
```

<a id="sym-516740"></a>

## UCameraAnimationSequence::UCameraAnimationSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequence.h, строка 19 · prototype

```
UE_API UCameraAnimationSequence::UCameraAnimationSequence(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0517.md#sym-516575)

<a id="sym-516741"></a>

## UCameraAnimationSequence::GetDisplayName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequence.h, строка 22 · prototype

```
UE_API FText UCameraAnimationSequence::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516576)

<a id="sym-516742"></a>

## UCameraAnimationSequenceCameraStandIn::UCameraAnimationSequenceCameraStandIn

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 23 · prototype

```
UE_API UCameraAnimationSequenceCameraStandIn::UCameraAnimationSequenceCameraStandIn(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0517.md#sym-516582)

<a id="sym-516743"></a>

## UCameraAnimationSequenceCameraStandIn::GetTransform

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 32 · function

```
const FTransform & UCameraAnimationSequenceCameraStandIn::GetTransform() const
```

Границы Ctags · строки 32–32

```
32 Возвращает Transform
```

<a id="sym-516744"></a>

## UCameraAnimationSequenceCameraStandIn::SetTransform

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 33 · function

```
void UCameraAnimationSequenceCameraStandIn::SetTransform(const FTransform & InTransform)
```

Выполняет присваивание Transform из InTransform. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 33–33

```
33 Записывает в Transform значение InTransform
```

<a id="sym-516745"></a>

## UCameraAnimationSequenceCameraStandIn::Initialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 72 · prototype

```
UE_API void UCameraAnimationSequenceCameraStandIn::Initialize(UTemplateSequence * TemplateSequence)
```

[Разбор связанной реализации](symbols-0517.md#sym-516583)

Комментарий исходника

```
Initialize this object's properties based on the given sequence's root object template
```

<a id="sym-516746"></a>

## UCameraAnimationSequenceCameraStandIn::Reset

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 75 · prototype

```
UE_API void UCameraAnimationSequenceCameraStandIn::Reset(const FMinimalViewInfo & ViewInfo,UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-0517.md#sym-516584)

Комментарий исходника

```
Reset the properties of the stand-in every frame before animation
```

<a id="sym-516747"></a>

## UCameraAnimationSequenceCameraStandIn::RecalcDerivedData

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 78 · prototype

```
UE_API void UCameraAnimationSequenceCameraStandIn::RecalcDerivedData()
```

[Разбор связанной реализации](symbols-0517.md#sym-516587)

Комментарий исходника

```
Recompute camera and lens settings after each frame
```

<a id="sym-516748"></a>

## UCameraAnimationSequenceCameraStandIn::ResetDefaultValues

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 81 · prototype

```
UE_API void UCameraAnimationSequenceCameraStandIn::ResetDefaultValues(const FMinimalViewInfo & ViewInfo)
```

[Разбор связанной реализации](symbols-0517.md#sym-516585)

<a id="sym-516749"></a>

## UCameraAnimationSequenceCameraStandIn::UpdateInitialPropertyValues

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 82 · prototype

```
UE_API void UCameraAnimationSequenceCameraStandIn::UpdateInitialPropertyValues(UMovieSceneEntitySystemLinker * Linker)
```

[Разбор связанной реализации](symbols-0517.md#sym-516586)

<a id="sym-516750"></a>

## UCameraAnimationSequenceCameraStandIn::RegisterCameraStandIn

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 85 · prototype

```
UE_API void UCameraAnimationSequenceCameraStandIn::RegisterCameraStandIn()
```

[Разбор связанной реализации](symbols-0517.md#sym-516588)

Комментарий исходника

```
Register the stand-in class with the sequencer ECS component registry
```

<a id="sym-516751"></a>

## UCameraAnimationSequenceCameraStandIn::UnregisterCameraStandIn

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 87 · prototype

```
UE_API void UCameraAnimationSequenceCameraStandIn::UnregisterCameraStandIn()
```

[Разбор связанной реализации](symbols-0517.md#sym-516589)

Комментарий исходника

```
Unregister the stand-in class with the sequencer ECS component registry
```

<a id="sym-516752"></a>

## UCameraAnimationSequencePlayer::UCameraAnimationSequencePlayer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 111 · prototype

```
UE_API UCameraAnimationSequencePlayer::UCameraAnimationSequencePlayer(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0517.md#sym-516590)

<a id="sym-516753"></a>

## UCameraAnimationSequencePlayer::~UCameraAnimationSequencePlayer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 112 · prototype

```
UE_API UCameraAnimationSequencePlayer::~UCameraAnimationSequencePlayer()
```

[Разбор связанной реализации](symbols-0517.md#sym-516591)

<a id="sym-516754"></a>

## UCameraAnimationSequencePlayer::Initialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 121 · prototype

```
UE_API void UCameraAnimationSequencePlayer::Initialize(UMovieSceneSequence * InSequence,int32 StartOffset=0,float DurationOverride=0.f)
```

[Разбор связанной реализации](symbols-0517.md#sym-516599)

Комментарий исходника

```
Initializes this player with the given sequence

@param InSequence    The sequence to play
@param StartOffset   The offset to start at, in frames (display rate)
@param DurationOverride  A duration to use instead of the natural duration of the sequence
```

<a id="sym-516755"></a>

## UCameraAnimationSequencePlayer::IsValid

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 127 · prototype

```
UE_API bool UCameraAnimationSequencePlayer::IsValid() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516601)

Комментарий исходника

```
Returns whether this player is still valid. It could be forcibly torn-down if the camera
animation subsystem was destroyed with the world.
```

<a id="sym-516756"></a>

## UCameraAnimationSequencePlayer::Play

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 138 · prototype

```
UE_API void UCameraAnimationSequencePlayer::Play(bool bLoop=false,bool bRandomStartTime=false)
```

[Разбор связанной реализации](symbols-0517.md#sym-516602)

Комментарий исходника

```
Start playing the sequence

@param bLoop              Whether to loop playback
@param bRandomStartTime   Whether to start at a random time inside the playback range

Note that if StartOffset was set, the random start time will be chosen within
the reduced (offset) playback range.
```

<a id="sym-516757"></a>

## UCameraAnimationSequencePlayer::Update

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 145 · prototype

```
UE_API void UCameraAnimationSequencePlayer::Update(FFrameTime NewPosition)
```

[Разбор связанной реализации](symbols-0517.md#sym-516603)

Комментарий исходника

```
Advance play to the given time

@param NewPosition   The time to advance to, in ticks
```

<a id="sym-516758"></a>

## UCameraAnimationSequencePlayer::Jump

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 152 · prototype

```
UE_API void UCameraAnimationSequencePlayer::Jump(FFrameTime NewPosition)
```

[Разбор связанной реализации](symbols-0517.md#sym-516604)

Комментарий исходника

```
Jumps to the given time, in ticks

@param New Position   The time to jump to, in ticks
```

<a id="sym-516759"></a>

## UCameraAnimationSequencePlayer::Stop

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 155 · prototype

```
UE_API void UCameraAnimationSequencePlayer::Stop()
```

[Разбор связанной реализации](symbols-0517.md#sym-516605)

Комментарий исходника

```
Stop playing the sequence
```

<a id="sym-516760"></a>

## UCameraAnimationSequencePlayer::GetIsLooping

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 158 · function

```
bool UCameraAnimationSequencePlayer::GetIsLooping() const
```

AST · строки 158–158

```
158 Возвращает bIsLooping
```

<a id="sym-516761"></a>

## UCameraAnimationSequencePlayer::GetInputRate

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 160 · function

```
FFrameRate UCameraAnimationSequencePlayer::GetInputRate() const
```

Возвращает результат PlayPosition.GetInputRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает PlayPosition.GetInputRate()
```

<a id="sym-516762"></a>

## UCameraAnimationSequencePlayer::GetOutputRate

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 162 · function

```
FFrameRate UCameraAnimationSequencePlayer::GetOutputRate() const
```

Возвращает результат PlayPosition.GetOutputRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает PlayPosition.GetOutputRate()
```

<a id="sym-516763"></a>

## UCameraAnimationSequencePlayer::GetStartFrame

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 164 · function

```
FFrameNumber UCameraAnimationSequencePlayer::GetStartFrame() const
```

AST · строки 164–164

```
164 Возвращает StartFrame
```

<a id="sym-516764"></a>

## UCameraAnimationSequencePlayer::GetDuration

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 166 · prototype

```
UE_API FFrameTime UCameraAnimationSequencePlayer::GetDuration() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516597)

Комментарий исходника

```
Get the duration of the current sequence in frames (display rate)
```

<a id="sym-516765"></a>

## UCameraAnimationSequencePlayer::GetCurrentPosition

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 168 · prototype

```
UE_API FFrameTime UCameraAnimationSequencePlayer::GetCurrentPosition() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516598)

Комментарий исходника

```
Gets the current play position in frames (display rate)
```

<a id="sym-516766"></a>

## UCameraAnimationSequencePlayer::SetBoundObjectOverride

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 171 · prototype

```
UE_API void UCameraAnimationSequencePlayer::SetBoundObjectOverride(UObject * InObject)
```

[Разбор связанной реализации](symbols-0517.md#sym-516596)

Комментарий исходника

```
Sets an object that can be used to bind everything in the sequence
```

<a id="sym-516767"></a>

## UCameraAnimationSequencePlayer::GetEvaluationTemplate

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 176 · function

```
FMovieSceneRootEvaluationTemplateInstance & UCameraAnimationSequencePlayer::GetEvaluationTemplate()
```

Границы Ctags · строки 176–176

```
176 Возвращает RootTemplateInstance
```

<a id="sym-516768"></a>

## UCameraAnimationSequencePlayer::ConstructEntitySystemLinker

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 177 · prototype

```
UE_API UMovieSceneEntitySystemLinker * UCameraAnimationSequencePlayer::ConstructEntitySystemLinker()
```

[Разбор связанной реализации](symbols-0517.md#sym-516593)

<a id="sym-516769"></a>

## UCameraAnimationSequencePlayer::GetPlaybackStatus

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 178 · prototype

```
UE_API EMovieScenePlayerStatus::Type UCameraAnimationSequencePlayer::GetPlaybackStatus() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516594)

<a id="sym-516770"></a>

## UCameraAnimationSequencePlayer::AsUObject

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 179 · function

```
UObject * UCameraAnimationSequencePlayer::AsUObject()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 179–179

```
179 Возвращает this
```

<a id="sym-516771"></a>

## UCameraAnimationSequencePlayer::GetSpawnRegister

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 180 · function

```
FMovieSceneSpawnRegister & UCameraAnimationSequencePlayer::GetSpawnRegister()
```

Границы Ctags · строки 180–180

```
180 Возвращает SpawnRegister
```

<a id="sym-516772"></a>

## UCameraAnimationSequencePlayer::SetPlaybackStatus

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 182 · function

```
void UCameraAnimationSequencePlayer::SetPlaybackStatus(EMovieScenePlayerStatus::Type InPlaybackStatus)
```

AST · строки 182–182

```
182 Пустое тело функции.
```

<a id="sym-516773"></a>

## UCameraAnimationSequencePlayer::SetViewportSettings

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 183 · function

```
void UCameraAnimationSequencePlayer::SetViewportSettings(const TMap<FViewportClient *,EMovieSceneViewportParams> & ViewportParamsMap)
```

AST · строки 183–183

```
183 Пустое тело функции.
```

<a id="sym-516774"></a>

## UCameraAnimationSequencePlayer::GetViewportSettings

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 184 · function

```
void UCameraAnimationSequencePlayer::GetViewportSettings(TMap<FViewportClient *,EMovieSceneViewportParams> & ViewportParamsMap) const
```

AST · строки 184–184

```
184 Пустое тело функции.
```

<a id="sym-516775"></a>

## UCameraAnimationSequencePlayer::CanUpdateCameraCut

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 185 · function

```
bool UCameraAnimationSequencePlayer::CanUpdateCameraCut() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 185–185

```
185 Возвращает false
```

<a id="sym-516776"></a>

## UCameraAnimationSequencePlayer::UpdateCameraCut

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 186 · function

```
void UCameraAnimationSequencePlayer::UpdateCameraCut(UObject * CameraObject,const EMovieSceneCameraCutParams & CameraCutParams)
```

AST · строки 186–186

```
186 Пустое тело функции.
```

<a id="sym-516777"></a>

## UCameraAnimationSequencePlayer::BeginDestroy

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 189 · prototype

```
UE_API void UCameraAnimationSequencePlayer::BeginDestroy()
```

[Разбор связанной реализации](symbols-0517.md#sym-516592)

Комментарий исходника

```
UObject interface
```

<a id="sym-516778"></a>

## UCameraAnimationSequencePlayer::ResolveBoundObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 193 · prototype

```
UE_API void UCameraAnimationSequencePlayer::ResolveBoundObjects(UE::UniversalObjectLocator::FResolveParams & ResolveParams,const FGuid & InBindingId,FMovieSceneSequenceID SequenceID,UMovieSceneSequence & Sequence,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516595)

<a id="sym-516779"></a>

## UCameraAnimationSequencePlayer::OnAbandonLinker

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequencePlayer.h, строка 195 · prototype

```
UE_API void UCameraAnimationSequencePlayer::OnAbandonLinker(UMovieSceneEntitySystemLinker * InLinker)
```

[Разбор связанной реализации](symbols-0517.md#sym-516600)

<a id="sym-516780"></a>

## UCameraAnimationSpawnableSystem::UCameraAnimationSpawnableSystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 19 · prototype

```
UCameraAnimationSpawnableSystem::UCameraAnimationSpawnableSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0517.md#sym-516610)

<a id="sym-516781"></a>

## UCameraAnimationSpawnableSystem::OnRun

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 21 · prototype

```
void UCameraAnimationSpawnableSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0517.md#sym-516612)

<a id="sym-516782"></a>

## UCameraAnimationSpawnableSystem::IsRelevantImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 24 · prototype

```
bool UCameraAnimationSpawnableSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516611)

<a id="sym-516783"></a>

## UCameraAnimationBoundObjectInstantiator::UCameraAnimationBoundObjectInstantiator

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 33 · prototype

```
UCameraAnimationBoundObjectInstantiator::UCameraAnimationBoundObjectInstantiator(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0517.md#sym-516614)

<a id="sym-516784"></a>

## UCameraAnimationBoundObjectInstantiator::OnRun

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 35 · prototype

```
void UCameraAnimationBoundObjectInstantiator::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

[Разбор связанной реализации](symbols-0517.md#sym-516616)

<a id="sym-516785"></a>

## UCameraAnimationBoundObjectInstantiator::IsRelevantImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 38 · prototype

```
bool UCameraAnimationBoundObjectInstantiator::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516615)

<a id="sym-516786"></a>

## UCameraAnimationEntitySystemLinker::UCameraAnimationEntitySystemLinker

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 47 · prototype

```
UCameraAnimationEntitySystemLinker::UCameraAnimationEntitySystemLinker(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0517.md#sym-516617)

<a id="sym-516787"></a>

## UCameraAnimationSequenceSubsystem::GetCameraAnimationSequenceSubsystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 60 · prototype

```
UCameraAnimationSequenceSubsystem * UCameraAnimationSequenceSubsystem::GetCameraAnimationSequenceSubsystem(const UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0517.md#sym-516618)

Комментарий исходника

```
Get the camera animation sequence subsystem for the given world
```

<a id="sym-516788"></a>

## UCameraAnimationSequenceSubsystem::CreateLinker

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 63 · prototype

```
UMovieSceneEntitySystemLinker * UCameraAnimationSequenceSubsystem::CreateLinker(UObject * Outer,FName Name)
```

[Разбор связанной реализации](symbols-0517.md#sym-516619)

Комментарий исходника

```
Create a new linker setup for handling camera animation sequences
```

<a id="sym-516789"></a>

## UCameraAnimationSequenceSubsystem::GetCameraAnimationSystemCategory

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 66 · prototype

```
UE::MovieScene::EEntitySystemCategory UCameraAnimationSequenceSubsystem::GetCameraAnimationSystemCategory()
```

[Разбор связанной реализации](symbols-0517.md#sym-516620)

Комментарий исходника

```
Gets the system category for camera animation specific systems
```

<a id="sym-516790"></a>

## UCameraAnimationSequenceSubsystem::UCameraAnimationSequenceSubsystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 69 · prototype

```
UCameraAnimationSequenceSubsystem::UCameraAnimationSequenceSubsystem()
```

[Разбор связанной реализации](symbols-0517.md#sym-516621)

Комментарий исходника

```
Construct a new camera animation sequence subsystem
```

<a id="sym-516791"></a>

## UCameraAnimationSequenceSubsystem::~UCameraAnimationSequenceSubsystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 71 · prototype

```
UCameraAnimationSequenceSubsystem::~UCameraAnimationSequenceSubsystem()
```

[Разбор связанной реализации](symbols-0517.md#sym-516622)

Комментарий исходника

```
Destroy the camera animation sequence subsystem
```

<a id="sym-516792"></a>

## UCameraAnimationSequenceSubsystem::GetLinker

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 74 · prototype

```
UMovieSceneEntitySystemLinker * UCameraAnimationSequenceSubsystem::GetLinker(bool bAutoCreate=true)
```

[Разбор связанной реализации](symbols-0517.md#sym-516625)

Комментарий исходника

```
Gets the Sequencer linker owned by this sybsystem
```

<a id="sym-516793"></a>

## UCameraAnimationSequenceSubsystem::GetRunner

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 77 · prototype

```
TSharedPtr<FMovieSceneEntitySystemRunner> UCameraAnimationSequenceSubsystem::GetRunner() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516626)

Комментарий исходника

```
Get's this subsystem's camera anim runner
```

<a id="sym-516794"></a>

## UCameraAnimationSequenceSubsystem::Initialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 81 · prototype

```
void UCameraAnimationSequenceSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0517.md#sym-516623)

Комментарий исходника

```
Begin USubsystem
```

<a id="sym-516795"></a>

## UCameraAnimationSequenceSubsystem::Deinitialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/CameraAnimationSequenceSubsystem.h, строка 82 · prototype

```
void UCameraAnimationSequenceSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0517.md#sym-516624)

<a id="sym-516796"></a>

## UTemplateSequenceSection::UTemplateSequenceSection

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Sections/TemplateSequenceSection.h, строка 60 · prototype

```
UE_API UTemplateSequenceSection::UTemplateSequenceSection(const FObjectInitializer & ObjInitializer)
```

[Разбор связанной реализации](symbols-0517.md#sym-516627)

<a id="sym-516797"></a>

## UTemplateSequenceSection::AddPropertyScale

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Sections/TemplateSequenceSection.h, строка 62 · prototype

```
UE_API void UTemplateSequenceSection::AddPropertyScale(const FTemplateSectionPropertyScale & InPropertyScale)
```

[Разбор связанной реализации](symbols-0517.md#sym-516629)

<a id="sym-516798"></a>

## UTemplateSequenceSection::RemovePropertyScale

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Sections/TemplateSequenceSection.h, строка 63 · prototype

```
UE_API void UTemplateSequenceSection::RemovePropertyScale(int32 InIndex)
```

[Разбор связанной реализации](symbols-0517.md#sym-516630)

<a id="sym-516799"></a>

## UTemplateSequenceSection::ShowCurveForChannel

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Sections/TemplateSequenceSection.h, строка 66 · prototype

```
UE_API bool UTemplateSequenceSection::ShowCurveForChannel(const void * Channel) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516631)

Комментарий исходника

```
UMovieSceneSection interface
```

<a id="sym-516800"></a>

## UTemplateSequenceSection::OnDilated

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Sections/TemplateSequenceSection.h, строка 67 · prototype

```
UE_API void UTemplateSequenceSection::OnDilated(float DilationFactor,FFrameNumber Origin)
```

[Разбор связанной реализации](symbols-0517.md#sym-516632)

<a id="sym-516801"></a>

## UTemplateSequenceSection::CacheChannelProxy

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Sections/TemplateSequenceSection.h, строка 71 · prototype

```
UE_API EMovieSceneChannelProxyType UTemplateSequenceSection::CacheChannelProxy()
```

[Разбор связанной реализации](symbols-0517.md#sym-516633)

<a id="sym-516802"></a>

## UTemplateSequenceSection::PopulateEvaluationFieldImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Sections/TemplateSequenceSection.h, строка 73 · prototype

```
UE_API bool UTemplateSequenceSection::PopulateEvaluationFieldImpl(const TRange<FFrameNumber> & EffectiveRange,const FMovieSceneEvaluationFieldEntityMetaData & InMetaData,FMovieSceneEntityComponentFieldBuilder * OutFieldBuilder)
```

[Разбор связанной реализации](symbols-0517.md#sym-516634)

<a id="sym-516803"></a>

## UTemplateSequenceSection::ImportEntityImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Sections/TemplateSequenceSection.h, строка 74 · prototype

```
UE_API void UTemplateSequenceSection::ImportEntityImpl(UMovieSceneEntitySystemLinker * EntityLinker,const UE::MovieScene::FEntityImportParams & Params,UE::MovieScene::FImportedEntity * OutImportedEntity)
```

[Разбор связанной реализации](symbols-0517.md#sym-516635)

<a id="sym-516804"></a>

## UTemplateSequenceSection::PostInitProperties

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Sections/TemplateSequenceSection.h, строка 77 · prototype

```
UE_API void UTemplateSequenceSection::PostInitProperties()
```

[Разбор связанной реализации](symbols-0517.md#sym-516628)

Комментарий исходника

```
~ UObject implementation
```

<a id="sym-516805"></a>

## USequenceCameraShakePattern::USequenceCameraShakePattern

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/SequenceCameraShake.h, строка 27 · prototype

```
UE_API USequenceCameraShakePattern::USequenceCameraShakePattern(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0517.md#sym-516636)

<a id="sym-516806"></a>

## USequenceCameraShakePattern::GetShakePatternInfoImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/SequenceCameraShake.h, строка 67 · prototype

```
UE_API void USequenceCameraShakePattern::GetShakePatternInfoImpl(FCameraShakeInfo & OutInfo) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516637)

Комментарий исходника

```
UCameraShakeBase interface
```

<a id="sym-516807"></a>

## USequenceCameraShakePattern::StartShakePatternImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/SequenceCameraShake.h, строка 68 · prototype

```
UE_API void USequenceCameraShakePattern::StartShakePatternImpl(const FCameraShakePatternStartParams & Params)
```

[Разбор связанной реализации](symbols-0517.md#sym-516638)

<a id="sym-516808"></a>

## USequenceCameraShakePattern::UpdateShakePatternImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/SequenceCameraShake.h, строка 69 · prototype

```
UE_API void USequenceCameraShakePattern::UpdateShakePatternImpl(const FCameraShakePatternUpdateParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0517.md#sym-516639)

<a id="sym-516809"></a>

## USequenceCameraShakePattern::ScrubShakePatternImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/SequenceCameraShake.h, строка 70 · prototype

```
UE_API void USequenceCameraShakePattern::ScrubShakePatternImpl(const FCameraShakePatternScrubParams & Params,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0517.md#sym-516640)

<a id="sym-516810"></a>

## USequenceCameraShakePattern::IsFinishedImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/SequenceCameraShake.h, строка 71 · prototype

```
UE_API bool USequenceCameraShakePattern::IsFinishedImpl() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516641)

<a id="sym-516811"></a>

## USequenceCameraShakePattern::StopShakePatternImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/SequenceCameraShake.h, строка 72 · prototype

```
UE_API void USequenceCameraShakePattern::StopShakePatternImpl(const FCameraShakePatternStopParams & Params)
```

[Разбор связанной реализации](symbols-0517.md#sym-516642)

<a id="sym-516812"></a>

## USequenceCameraShakePattern::TeardownShakePatternImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/SequenceCameraShake.h, строка 73 · prototype

```
UE_API void USequenceCameraShakePattern::TeardownShakePatternImpl()
```

[Разбор связанной реализации](symbols-0517.md#sym-516643)

<a id="sym-516813"></a>

## USequenceCameraShakePattern::UpdateCamera

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/SequenceCameraShake.h, строка 75 · prototype

```
void USequenceCameraShakePattern::UpdateCamera(FFrameTime NewPosition,const FMinimalViewInfo & InPOV,FCameraShakePatternUpdateResult & OutResult)
```

[Разбор связанной реализации](symbols-0517.md#sym-516644)

<a id="sym-516814"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTemplateSequence,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-516815"></a>

## UTemplateSequence::UTemplateSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 22 · prototype

```
UE_API UTemplateSequence::UTemplateSequence(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0517.md#sym-516680)

<a id="sym-516816"></a>

## UTemplateSequence::Initialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 24 · prototype

```
UE_API void UTemplateSequence::Initialize()
```

[Разбор связанной реализации](symbols-0517.md#sym-516681)

<a id="sym-516817"></a>

## UTemplateSequence::GetRootObjectBindingID

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 27 · prototype

```
UE_API FGuid UTemplateSequence::GetRootObjectBindingID() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516682)

Комментарий исходника

```
Gets the object binding that corresponds to the root spawnable that serves as the template.
```

<a id="sym-516818"></a>

## UTemplateSequence::GetRootObjectSpawnableTemplate

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 30 · prototype

```
UE_API const UObject * UTemplateSequence::GetRootObjectSpawnableTemplate() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516683)

Комментарий исходника

```
Gets the root spawnable object template.
```

<a id="sym-516819"></a>

## UTemplateSequence::BindPossessableObject

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 33 · prototype

```
UE_API void UTemplateSequence::BindPossessableObject(const FGuid & ObjectId,UObject & PossessedObject,UObject * Context)
```

[Разбор связанной реализации](symbols-0517.md#sym-516684)

Комментарий исходника

```
~ UMovieSceneSequence interface
```

<a id="sym-516820"></a>

## UTemplateSequence::CanPossessObject

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 34 · prototype

```
UE_API bool UTemplateSequence::CanPossessObject(UObject & Object,UObject * InPlaybackContext) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516685)

<a id="sym-516821"></a>

## UTemplateSequence::LocateBoundObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 35 · prototype

```
UE_API void UTemplateSequence::LocateBoundObjects(const FGuid & ObjectId,UObject * Context,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516686)

<a id="sym-516822"></a>

## UTemplateSequence::GetMovieScene

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 36 · prototype

```
UE_API UMovieScene * UTemplateSequence::GetMovieScene() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516687)

<a id="sym-516823"></a>

## UTemplateSequence::GetParentObject

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 37 · prototype

```
UE_API UObject * UTemplateSequence::GetParentObject(UObject * Object) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516688)

<a id="sym-516824"></a>

## UTemplateSequence::UnbindPossessableObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 38 · prototype

```
UE_API void UTemplateSequence::UnbindPossessableObjects(const FGuid & ObjectId)
```

[Разбор связанной реализации](symbols-0517.md#sym-516689)

<a id="sym-516825"></a>

## UTemplateSequence::UnbindObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 39 · prototype

```
UE_API void UTemplateSequence::UnbindObjects(const FGuid & ObjectId,const TArray<UObject * > & InObjects,UObject * Context)
```

[Разбор связанной реализации](symbols-0517.md#sym-516690)

<a id="sym-516826"></a>

## UTemplateSequence::UnbindInvalidObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 40 · prototype

```
UE_API void UTemplateSequence::UnbindInvalidObjects(const FGuid & ObjectId,UObject * Context)
```

[Разбор связанной реализации](symbols-0517.md#sym-516691)

<a id="sym-516827"></a>

## UTemplateSequence::CreatePossessable

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 42 · prototype

```
UE_API FGuid UTemplateSequence::CreatePossessable(UObject * ObjectToPossess)
```

[Разбор связанной реализации](symbols-0517.md#sym-516693)

<a id="sym-516828"></a>

## UTemplateSequence::AllowsSpawnableObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 43 · prototype

```
UE_API bool UTemplateSequence::AllowsSpawnableObjects() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516694)

<a id="sym-516829"></a>

## UTemplateSequence::MakeSpawnableTemplateFromInstance

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 45 · prototype

```
UE_API UObject * UTemplateSequence::MakeSpawnableTemplateFromInstance(UObject & InSourceObject,FName ObjectName)
```

[Разбор связанной реализации](symbols-0517.md#sym-516695)

<a id="sym-516830"></a>

## UTemplateSequence::GetAssetRegistryTags

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 47 · prototype

```
UE_API void UTemplateSequence::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516697)

<a id="sym-516831"></a>

## UTemplateSequence::GetAssetRegistryTags

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 49 · prototype

```
UE_API void UTemplateSequence::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516696)

<a id="sym-516832"></a>

## UTemplateSequence::GetDisplayName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 52 · prototype

```
UE_API FText UTemplateSequence::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516699)

<a id="sym-516833"></a>

## UTemplateSequence::IsTrackSupportedImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 54 · prototype

```
UE_API ETrackSupport UTemplateSequence::IsTrackSupportedImpl(TSubclassOf<class UMovieSceneTrack> InTrackClass) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516700)

<a id="sym-516834"></a>

## UTemplateSequence::GetAssetRegistryTagMetadata

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 55 · prototype

```
UE_API void UTemplateSequence::GetAssetRegistryTagMetadata(TMap<FName,FAssetRegistryTagMetadata> & OutMetadata) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516701)

<a id="sym-516835"></a>

## UTemplateSequence::ThreadedPostLoadAssetRegistryTagsOverride

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 57 · prototype

```
UE_API void UTemplateSequence::ThreadedPostLoadAssetRegistryTagsOverride(FPostLoadAssetRegistryTagsContext & Context) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516698)

<a id="sym-516836"></a>

## UTemplateSequence::FindOrAddBinding

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequence.h, строка 62 · prototype

```
FGuid UTemplateSequence::FindOrAddBinding(UObject * ObjectToPossess)
```

[Разбор связанной реализации](symbols-0517.md#sym-516692)

<a id="sym-516837"></a>

## FTemplateSequenceBindingOverrideData::FTemplateSequenceBindingOverrideData

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 28 · function

```
FTemplateSequenceBindingOverrideData::FTemplateSequenceBindingOverrideData()
```

AST · строки 28–31

```
29 Инициализирует — : bOverridesDefault(true)
30 Пустое тело функции.
```

<a id="sym-516838"></a>

## ATemplateSequenceActor::ATemplateSequenceActor

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 54 · prototype

```
UE_API ATemplateSequenceActor::ATemplateSequenceActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0517.md#sym-516702)

<a id="sym-516839"></a>

## ATemplateSequenceActor::GetSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 79 · prototype

```
UE_API UTemplateSequence * ATemplateSequenceActor::GetSequence() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516710)

Комментарий исходника

```
Get the template sequence being played by this actor.

@return the template sequence, or nullptr if it is not assigned or cannot be loaded
```

<a id="sym-516840"></a>

## ATemplateSequenceActor::LoadSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 87 · prototype

```
UE_API UTemplateSequence * ATemplateSequenceActor::LoadSequence() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516711)

Комментарий исходника

```
Get the template sequence being played by this actor.

@return the template sequence, or nullptr if it is not assigned or cannot be loaded
```

<a id="sym-516841"></a>

## ATemplateSequenceActor::SetSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 93 · prototype

```
UE_API void ATemplateSequenceActor::SetSequence(UTemplateSequence * InSequence)
```

[Разбор связанной реализации](symbols-0517.md#sym-516712)

Комментарий исходника

```
Set the template sequence being played by this actor.
```

<a id="sym-516842"></a>

## ATemplateSequenceActor::GetSequencePlayer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 99 · prototype

```
UE_API UTemplateSequencePlayer * ATemplateSequenceActor::GetSequencePlayer() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516706)

Комментарий исходника

```
Get the actor's sequence player, or nullptr if it not yet initialized.
```

<a id="sym-516843"></a>

## ATemplateSequenceActor::SetBinding

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 106 · prototype

```
UE_API void ATemplateSequenceActor::SetBinding(AActor * Actor,bool bOverridesDefault=true)
```

[Разбор связанной реализации](symbols-0517.md#sym-516717)

Комментарий исходника

```
Set the actor to play the template sequence onto, by setting up an override for the template
sequence's root object binding.
```

<a id="sym-516844"></a>

## ATemplateSequenceActor::RetrieveBindingOverrides

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 111 · prototype

```
UE_API bool ATemplateSequenceActor::RetrieveBindingOverrides(const FGuid & InBindingId,FMovieSceneSequenceID InSequenceID,TArray<UObject *,TInlineAllocator<1>> & OutObjects) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516715)

Комментарий исходника

```
~ Begin IMovieScenePlaybackClient interface
```

<a id="sym-516845"></a>

## ATemplateSequenceActor::GetInstanceData

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 112 · prototype

```
UE_API UObject * ATemplateSequenceActor::GetInstanceData() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516716)

<a id="sym-516846"></a>

## ATemplateSequenceActor::PostInitializeComponents

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 116 · prototype

```
UE_API void ATemplateSequenceActor::PostInitializeComponents()
```

[Разбор связанной реализации](symbols-0517.md#sym-516707)

Комментарий исходника

```
~ Begin AActor interface
```

<a id="sym-516847"></a>

## ATemplateSequenceActor::BeginPlay

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 117 · prototype

```
UE_API void ATemplateSequenceActor::BeginPlay()
```

[Разбор связанной реализации](symbols-0517.md#sym-516708)

<a id="sym-516848"></a>

## ATemplateSequenceActor::EndPlay

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 118 · prototype

```
UE_API void ATemplateSequenceActor::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-0517.md#sym-516709)

<a id="sym-516849"></a>

## ATemplateSequenceActor::PostInitProperties

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 122 · prototype

```
UE_API void ATemplateSequenceActor::PostInitProperties()
```

[Разбор связанной реализации](symbols-0517.md#sym-516703)

Комментарий исходника

```
~ Begin UObject interface
```

<a id="sym-516850"></a>

## ATemplateSequenceActor::PostLoad

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 123 · prototype

```
UE_API void ATemplateSequenceActor::PostLoad()
```

[Разбор связанной реализации](symbols-0517.md#sym-516704)

<a id="sym-516851"></a>

## ATemplateSequenceActor::InitializePlayer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 128 · prototype

```
UE_API void ATemplateSequenceActor::InitializePlayer()
```

[Разбор связанной реализации](symbols-0517.md#sym-516713)

<a id="sym-516852"></a>

## ATemplateSequenceActor::GetReferencedContentObjects

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 131 · prototype

```
UE_API bool ATemplateSequenceActor::GetReferencedContentObjects(TArray<UObject * > & Objects) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516718)

<a id="sym-516853"></a>

## ATemplateSequenceActor::OnSequenceLoaded

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceActor.h, строка 136 · prototype

```
void ATemplateSequenceActor::OnSequenceLoaded(const FName & PackageName,UPackage * Package,EAsyncLoadingResult::Type Result)
```

[Разбор связанной реализации](symbols-0517.md#sym-516714)

<a id="sym-516854"></a>

## UE::MovieScene::FTemplateSequenceComponentTypes::Get

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceComponentTypes.h, строка 40 · prototype

```
FTemplateSequenceComponentTypes * UE::MovieScene::FTemplateSequenceComponentTypes::Get()
```

[Разбор связанной реализации](symbols-0517.md#sym-516719)

<a id="sym-516855"></a>

## UE::MovieScene::FTemplateSequenceComponentTypes::FTemplateSequenceComponentTypes

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceComponentTypes.h, строка 52 · prototype

```
UE::MovieScene::FTemplateSequenceComponentTypes::FTemplateSequenceComponentTypes()
```

[Разбор связанной реализации](symbols-0517.md#sym-516720)

<a id="sym-516856"></a>

## UTemplateSequencePlayer::UTemplateSequencePlayer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequencePlayer.h, строка 23 · prototype

```
UE_API UTemplateSequencePlayer::UTemplateSequencePlayer(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-0517.md#sym-516724)

<a id="sym-516857"></a>

## UTemplateSequencePlayer::CreateTemplateSequencePlayer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequencePlayer.h, строка 28 · prototype

```
UE_API UTemplateSequencePlayer * UTemplateSequencePlayer::CreateTemplateSequencePlayer(UObject * WorldContextObject,UTemplateSequence * TemplateSequence,FMovieSceneSequencePlaybackSettings Settings,ATemplateSequenceActor * & OutActor)
```

[Разбор связанной реализации](symbols-0517.md#sym-516725)

<a id="sym-516858"></a>

## UTemplateSequencePlayer::Initialize

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequencePlayer.h, строка 32 · prototype

```
UE_API void UTemplateSequencePlayer::Initialize(UMovieSceneSequence * InSequence,UWorld * InWorld,const FMovieSceneSequencePlaybackSettings & InSettings)
```

[Разбор связанной реализации](symbols-0517.md#sym-516726)

<a id="sym-516859"></a>

## UTemplateSequencePlayer::GetPlaybackContext

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequencePlayer.h, строка 35 · prototype

```
UE_API UObject * UTemplateSequencePlayer::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516727)

Комментарий исходника

```
IMovieScenePlayer interface
```

<a id="sym-516860"></a>

## FSequenceCameraShakeSpawnRegister::SetSpawnedObject

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequencePlayer.h, строка 49 · function

```
void FSequenceCameraShakeSpawnRegister::SetSpawnedObject(UObject * InObject)
```

Выполняет присваивание SpawnedObject из InObject. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–49

```
49 Записывает в SpawnedObject значение InObject
```

<a id="sym-516861"></a>

## FSequenceCameraShakeSpawnRegister::SpawnObject

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequencePlayer.h, строка 51 · function

```
UObject * FSequenceCameraShakeSpawnRegister::SpawnObject(FMovieSceneSpawnable &,FMovieSceneSequenceIDRef,TSharedRef<const UE::MovieScene::FSharedPlaybackState>)
```

Возвращает результат SpawnedObject.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 51–51

```
51 Возвращает SpawnedObject.Get()
```

<a id="sym-516862"></a>

## FSequenceCameraShakeSpawnRegister::DestroySpawnedObject

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequencePlayer.h, строка 52 · function

```
void FSequenceCameraShakeSpawnRegister::DestroySpawnedObject(UObject &,UMovieSceneSpawnableBindingBase * CustomSpawnableBinding)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-516863"></a>

## FSequenceCameraShakeSpawnRegister::CanSpawnObject

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequencePlayer.h, строка 55 · function

```
bool FSequenceCameraShakeSpawnRegister::CanSpawnObject(UClass * InClass) const
```

AST · строки 55–55

```
55 Возвращает SpawnedObject.IsValid() && SpawnedObject.Get()->GetClass()->IsChildOf(InClass)
```

<a id="sym-516864"></a>

## FTemplateSequenceSpawnRegister::FTemplateSequenceSpawnRegister

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/TemplateSequenceSpawnRegister.h, строка 14 · prototype

```
UE_API FTemplateSequenceSpawnRegister::FTemplateSequenceSpawnRegister()
```

[Разбор связанной реализации](symbols-0517.md#sym-516728)

<a id="sym-516865"></a>

## UTemplateSequenceTrack::UTemplateSequenceTrack

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Tracks/TemplateSequenceTrack.h, строка 19 · prototype

```
UTemplateSequenceTrack::UTemplateSequenceTrack(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0517.md#sym-516735)

<a id="sym-516866"></a>

## UTemplateSequenceTrack::AddNewTemplateSequenceSection

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Tracks/TemplateSequenceTrack.h, строка 21 · prototype

```
UMovieSceneSection * UTemplateSequenceTrack::AddNewTemplateSequenceSection(FFrameNumber KeyTime,UTemplateSequence * InSequence)
```

[Разбор связанной реализации](symbols-0517.md#sym-516738)

<a id="sym-516867"></a>

## UTemplateSequenceTrack::SupportsType

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Tracks/TemplateSequenceTrack.h, строка 24 · prototype

```
bool UTemplateSequenceTrack::SupportsType(TSubclassOf<UMovieSceneSection> SectionClass) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516736)

Комментарий исходника

```
UMovieSceneTrack interface
```

<a id="sym-516868"></a>

## UTemplateSequenceTrack::CreateNewSection

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Tracks/TemplateSequenceTrack.h, строка 25 · prototype

```
UMovieSceneSection * UTemplateSequenceTrack::CreateNewSection()
```

[Разбор связанной реализации](symbols-0517.md#sym-516737)

<a id="sym-516869"></a>

## UTemplateSequenceTrack::GetDisplayName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Tracks/TemplateSequenceTrack.h, строка 28 · prototype

```
FText UTemplateSequenceTrack::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516739)

<a id="sym-516870"></a>

## UTemplateSequenceTrack::GetEvaluationPriority

Plugins/MovieScene/TemplateSequence/Source/TemplateSequence/Public/Tracks/TemplateSequenceTrack.h, строка 32 · function

```
uint16 UTemplateSequenceTrack::GetEvaluationPriority()
```

Возвращает результат uint16 с аргументами 0x1000. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает uint16(0x1000)
```

<a id="sym-516871"></a>

## UAssetDefinition_CameraAnimationSequence::InitializeToolkitParams

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/AssetTools/AssetDefinition_CameraAnimationSequence.cpp, строка 10 · function

```
void UAssetDefinition_CameraAnimationSequence::InitializeToolkitParams(FTemplateSequenceToolkitParams & ToolkitParams) const
```

AST · строки 10–15

```
12 Вызывает UAssetDefinition_TemplateSequence::InitializeToolkitParams(ToolkitParams)
14 Записывает в ToolkitParams.bCanChangeBinding значение false
```

<a id="sym-516872"></a>

## UAssetDefinition_CameraAnimationSequence::GetAssetDisplayName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/AssetTools/AssetDefinition_CameraAnimationSequence.h, строка 20 · function

```
FText UAssetDefinition_CameraAnimationSequence::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_CameraAnimationSequence", "Camera Animation Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_CameraAnimationSequence", "Camera Animation Sequence")
```

<a id="sym-516873"></a>

## UAssetDefinition_CameraAnimationSequence::GetAssetClass

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/AssetTools/AssetDefinition_CameraAnimationSequence.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_CameraAnimationSequence::GetAssetClass() const
```

Возвращает результат UCameraAnimationSequence::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UCameraAnimationSequence::StaticClass()
```

<a id="sym-516874"></a>

## UAssetDefinition_CameraAnimationSequence::InitializeToolkitParams

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/AssetTools/AssetDefinition_CameraAnimationSequence.h, строка 26 · prototype

```
void UAssetDefinition_CameraAnimationSequence::InitializeToolkitParams(FTemplateSequenceToolkitParams & ToolkitParams) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516871)

<a id="sym-516875"></a>

## UAssetDefinition_TemplateSequence::GetAssetOpenSupport

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/AssetTools/AssetDefinition_TemplateSequence.cpp, строка 11 · function

```
FAssetOpenSupport UAssetDefinition_TemplateSequence::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

Возвращает результат FAssetOpenSupport с аргументами OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::WorldCentric. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает FAssetOpenSupport(OpenSupportArgs.OpenMethod,OpenSupportArgs.OpenMethod == EAssetOpenMethod::Edit, EToolkitMode::WorldCentric)
```

<a id="sym-516876"></a>

## UAssetDefinition_TemplateSequence::OpenAssets

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/AssetTools/AssetDefinition_TemplateSequence.cpp, строка 16 · function

```
EAssetCommandResult UAssetDefinition_TemplateSequence::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

AST · строки 16–42

```
18 Объявляет — UWorld* WorldContext = nullptr;
19 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
21   Если (Context.WorldType == EWorldType::Editor)
23     Записывает в WorldContext значение Context.World()
24     Выходит из ближайшего цикла или switch — break;
28 Если (!ensure(WorldContext))
30   Возвращает EAssetCommandResult::Handled
33 Перебор — for (UTemplateSequence* TemplateSequence : OpenArgs.LoadObjects<UTemplateSequence>())
35   Объявляет — TSharedRef<FTemplateSequenceEditorToolkit> Toolkit = MakeShareable(new FTemplateSequenceEditorToolkit(FTemplateSequenceEditorStyle::Get()));
36   Объявляет — FTemplateSequenceToolkitParams ToolkitParams;
37   Вызывает InitializeToolkitParams(ToolkitParams)
38   Вызывает Toolkit->Initialize(OpenArgs.GetToolkitMode(), OpenArgs.ToolkitHost, TemplateSequence, ToolkitParams)
41 Возвращает EAssetCommandResult::Handled
```

<a id="sym-516877"></a>

## UAssetDefinition_TemplateSequence::GetAssetDisplayName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/AssetTools/AssetDefinition_TemplateSequence.h, строка 19 · function

```
FText UAssetDefinition_TemplateSequence::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_TemplateSequence", "Template Sequence". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–19

```
19 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_TemplateSequence", "Template Sequence")
```

<a id="sym-516878"></a>

## UAssetDefinition_TemplateSequence::GetAssetColor

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/AssetTools/AssetDefinition_TemplateSequence.h, строка 20 · function

```
FLinearColor UAssetDefinition_TemplateSequence::GetAssetColor() const
```

AST · строки 20–20

```
20 Возвращает FLinearColor(FColor(200, 80, 80))
```

<a id="sym-516879"></a>

## UAssetDefinition_TemplateSequence::GetAssetClass

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/AssetTools/AssetDefinition_TemplateSequence.h, строка 21 · function

```
TSoftClassPtr<UObject> UAssetDefinition_TemplateSequence::GetAssetClass() const
```

Возвращает результат UTemplateSequence::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает UTemplateSequence::StaticClass()
```

<a id="sym-516880"></a>

## UAssetDefinition_TemplateSequence::GetAssetCategories

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/AssetTools/AssetDefinition_TemplateSequence.h, строка 22 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_TemplateSequence::GetAssetCategories() const
```

AST · строки 22–26

```
24 Объявляет — static const auto Categories = { EAssetCategoryPaths::Cinematics };
25 Возвращает Categories
```

<a id="sym-516881"></a>

## UAssetDefinition_TemplateSequence::GetAssetOpenSupport

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/AssetTools/AssetDefinition_TemplateSequence.h, строка 27 · prototype

```
FAssetOpenSupport UAssetDefinition_TemplateSequence::GetAssetOpenSupport(const FAssetOpenSupportArgs & OpenSupportArgs) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516875)

<a id="sym-516882"></a>

## UAssetDefinition_TemplateSequence::OpenAssets

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/AssetTools/AssetDefinition_TemplateSequence.h, строка 28 · prototype

```
EAssetCommandResult UAssetDefinition_TemplateSequence::OpenAssets(const FAssetOpenArgs & OpenArgs) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516876)

<a id="sym-516883"></a>

## UAssetDefinition_TemplateSequence::InitializeToolkitParams

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/AssetTools/AssetDefinition_TemplateSequence.h, строка 33 · function

```
void UAssetDefinition_TemplateSequence::InitializeToolkitParams(FTemplateSequenceToolkitParams & ToolkitParams) const
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-516884"></a>

## FCameraAnimationSequenceCustomization::RegisterSequencerCustomization

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 13 · function

```
void FCameraAnimationSequenceCustomization::RegisterSequencerCustomization(FSequencerCustomizationBuilder & Builder)
```

AST · строки 13–34

```
15 Вызывает FTemplateSequenceCustomizationBase::RegisterSequencerCustomization(Builder)
17 Записывает в CameraActorClasses значение { ACameraActor::StaticClass(), ACineCameraActor::StaticClass() }
19 Объявляет — FSequencerCustomizationInfo Customization;
21 Объявляет — TSharedRef<FExtender> ToolbarExtender = MakeShared<FExtender>();
22 Вызывает ToolbarExtender->AddToolBarExtension("BaseCommands", EExtensionHook::After, nullptr, FToolBarExtensionDelegate::CreateRaw(this, &FCameraAnimationSequenceCustomization::ExtendToolbar))
23 Записывает в Customization.ToolbarExtender значение ToolbarExtender
25 Объявляет — TSharedRef<FExtender> ViewMenuExtender = MakeShared<FExtender>();
26 Вызывает ViewMenuExtender->AddMenuExtension("SequencerSettings", EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateRaw(this, &FCameraAnimationSequenceCustomization::ExtendViewMenu))
27 Записывает в Customization.ViewMenuExtender значение ViewMenuExtender
29 Вызывает Customization.OnAssetsDrop.BindLambda([](const TArray<UObject*>&, const FAssetDragDropOp&) -> ESequencerDropResult { return ESequencerDropResult::DropDenied; })
30 Вызывает Customization.OnClassesDrop.BindLambda([](const TArray<TWeakObjectPtr<UClass>>&, const FClassDragDropOp&) -> ESequencerDropResult { return ESequencerDropResult::DropDenied; })
31 Вызывает Customization.OnActorsDrop.BindLambda([](const TArray<TWeakObjectPtr<AActor>>&, const FActorDragDropOp&) -> ESequencerDropResult { return ESequencerDropResult::DropDenied; })
33 Вызывает Builder.AddCustomization(Customization)
```

<a id="sym-516885"></a>

## FCameraAnimationSequenceCustomization::RegisterSequencerCustomization::__anond93146730102

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 29 · function

```
ESequencerDropResult FCameraAnimationSequenceCustomization::RegisterSequencerCustomization::__anond93146730102(const TArray<UObject*>&, const FAssetDragDropOp&)
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — []
29 Возвращает ESequencerDropResult::DropDenied
```

<a id="sym-516886"></a>

## FCameraAnimationSequenceCustomization::RegisterSequencerCustomization::__anond93146730202

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 30 · function

```
ESequencerDropResult FCameraAnimationSequenceCustomization::RegisterSequencerCustomization::__anond93146730202(const TArray<TWeakObjectPtr<UClass>>&, const FClassDragDropOp&)
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — []
30 Возвращает ESequencerDropResult::DropDenied
```

<a id="sym-516887"></a>

## FCameraAnimationSequenceCustomization::RegisterSequencerCustomization::__anond93146730302

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 31 · function

```
ESequencerDropResult FCameraAnimationSequenceCustomization::RegisterSequencerCustomization::__anond93146730302(const TArray<TWeakObjectPtr<AActor>>&, const FActorDragDropOp&)
```

Лямбда AST · строки 31–31

```
31 Захват лямбды — []
31 Возвращает ESequencerDropResult::DropDenied
```

<a id="sym-516888"></a>

## FCameraAnimationSequenceCustomization::UnregisterSequencerCustomization

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 36 · function

```
void FCameraAnimationSequenceCustomization::UnregisterSequencerCustomization()
```

Передаёт управление FTemplateSequenceCustomizationBase::UnregisterSequencerCustomization без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает FTemplateSequenceCustomizationBase::UnregisterSequencerCustomization()
```

<a id="sym-516889"></a>

## FCameraAnimationSequenceCustomization::ExtendViewMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 41 · function

```
void FCameraAnimationSequenceCustomization::ExtendViewMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 41–57

```
43 Вызывает MenuBuilder.BeginSection("CameraAnimations", LOCTEXT("CameraAnimations", "Camera Animations"))
45 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("CameraAdditiveToViewport", "Base Cameras on Viewport"), LOCTEXT("CameraAdditiveToViewportToolTip", "Play additive camera sections on top of viewport position"), FSlateIcon(), FUIAction( FExecuteAction::CreateRaw(this, &FCameraAnimationSequenceCustomization::ToggleCameraInitiallyAdditiveToViewport), FCanExecuteAction(), FIsActionChecked::CreateRaw(this, &FCameraAnimationSequenceCustomization::IsCameraInitiallyAdditiveToViewport)), NAME_None, EUserInterfaceActionType::ToggleButton)
56 Вызывает MenuBuilder.EndSection()
```

<a id="sym-516890"></a>

## FCameraAnimationSequenceCustomization::ExtendToolbar

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 59 · function

```
void FCameraAnimationSequenceCustomization::ExtendToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 59–82

```
61 Вызывает ToolbarBuilder.BeginStyleOverride("SequencerToolBar")
62 Вызывает ToolbarBuilder.BeginSection("CameraAnimations", true)
64 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateRaw(this, &FCameraAnimationSequenceCustomization::GetBoundCameraClassMenuContent), LOCTEXT("CameraTypePicker", "Camera Type"), LOCTEXT("CameraTypePickerTooltip", "Change the base camera actor type that this template sequence can bind to"), FSlateIcon(FTemplateSequenceEditorStyle::Get()->GetStyleSetName(), "TemplateSequenceEditor.Chain"))
71 Вызывает ToolbarBuilder.AddToolBarButton( FUIAction( FExecuteAction::CreateRaw(this, &FCameraAnimationSequenceCustomization::SetCameraAdditiveToViewportOffset), FCanExecuteAction::CreateRaw(this, &FCameraAnimationSequenceCustomization::CanSetCameraAdditiveToViewportOffset)), NAME_None, FText::GetEmpty(), LOCTEXT("SetCameraAdditiveToViewportOffsetToolTip", "Base Cameras to Current Viewport Transform"), FSlateIcon(FTemplateSequenceEditorStyle::Get()->GetStyleSetName(), "SetViewportPreviewOffset"))
80 Вызывает ToolbarBuilder.EndSection()
81 Вызывает ToolbarBuilder.EndStyleOverride()
```

<a id="sym-516891"></a>

## FCameraAnimationSequenceCustomization::GetBoundCameraClassMenuContent

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 84 · function

```
TSharedRef<SWidget> FCameraAnimationSequenceCustomization::GetBoundCameraClassMenuContent()
```

AST · строки 84–109

```
86 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
88 Перебор — for (UClass* CameraActorClass : CameraActorClasses)
90   Вызывает MenuBuilder.AddMenuEntry( FText::FromString(CameraActorClass->GetName()), LOCTEXT("CameraTypeChoice", "Choose this type of camera as the type this template sequence can bind to"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this, CameraActorClass]() { OnBoundActorClassPicked(CameraActorClass); }), FCanExecuteAction(), FGetActionCheckState::CreateLambda([this, CameraActorClass]() { return IsBoundToActorClass(CameraActorClass) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) ), NAME_None, EUserInterfaceActionType::RadioButton )
108 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-516892"></a>

## FCameraAnimationSequenceCustomization::GetBoundCameraClassMenuContent::__anond93146730402

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 95 · function

```
FCameraAnimationSequenceCustomization::GetBoundCameraClassMenuContent::__anond93146730402()
```

Лямбда AST · строки 95–97

```
95 Захват лямбды — [this, CameraActorClass]
96 Вызывает OnBoundActorClassPicked(CameraActorClass)
```

<a id="sym-516893"></a>

## FCameraAnimationSequenceCustomization::GetBoundCameraClassMenuContent::__anond93146730502

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 99 · function

```
FCameraAnimationSequenceCustomization::GetBoundCameraClassMenuContent::__anond93146730502()
```

Лямбда AST · строки 99–101

```
99 Захват лямбды — [this, CameraActorClass]
100 Возвращает IsBoundToActorClass(CameraActorClass) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-516894"></a>

## FCameraAnimationSequenceCustomization::IsBoundToActorClass

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 111 · function

```
bool FCameraAnimationSequenceCustomization::IsBoundToActorClass(UClass * InClass)
```

AST · строки 111–115

```
113 Объявляет — UClass* BoundActorClass = GetBoundActorClass();
114 Возвращает BoundActorClass == InClass
```

<a id="sym-516895"></a>

## FCameraAnimationSequenceCustomization::ToggleCameraInitiallyAdditiveToViewport

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 117 · function

```
void FCameraAnimationSequenceCustomization::ToggleCameraInitiallyAdditiveToViewport()
```

AST · строки 117–128

```
119 Объявляет — UTemplateSequenceEditorSettings* Settings = GetMutableDefault<UTemplateSequenceEditorSettings>();
120 Записывает в Settings->bCameraInitiallyAdditiveToViewport значение !Settings->bCameraInitiallyAdditiveToViewport
121 Вызывает Settings->SaveConfig()
123 Вызывает UTemplateSequenceCameraPreviewSystem::DisableNextFrame()
124 Если (TSharedPtr<ISequencer> SequencerPtr = GetSequencer())
126   Вызывает SequencerPtr->ForceEvaluate()
```

<a id="sym-516896"></a>

## FCameraAnimationSequenceCustomization::IsCameraInitiallyAdditiveToViewport

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 130 · function

```
bool FCameraAnimationSequenceCustomization::IsCameraInitiallyAdditiveToViewport()
```

AST · строки 130–134

```
132 Объявляет — UTemplateSequenceEditorSettings* Settings = GetMutableDefault<UTemplateSequenceEditorSettings>();
133 Возвращает Settings->bCameraInitiallyAdditiveToViewport
```

<a id="sym-516897"></a>

## FCameraAnimationSequenceCustomization::SetCameraAdditiveToViewportOffset

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 136 · function

```
void FCameraAnimationSequenceCustomization::SetCameraAdditiveToViewportOffset()
```

AST · строки 136–143

```
138 Вызывает UTemplateSequenceCameraPreviewSystem::EnableNextFrame()
139 Если (TSharedPtr<ISequencer> SequencerPtr = GetSequencer())
141   Вызывает SequencerPtr->ForceEvaluate()
```

<a id="sym-516898"></a>

## FCameraAnimationSequenceCustomization::CanSetCameraAdditiveToViewportOffset

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.cpp, строка 145 · function

```
bool FCameraAnimationSequenceCustomization::CanSetCameraAdditiveToViewportOffset()
```

Возвращает результат IsCameraInitiallyAdditiveToViewport без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–148

```
147 Возвращает IsCameraInitiallyAdditiveToViewport()
```

<a id="sym-516899"></a>

## FCameraAnimationSequenceCustomization::RegisterSequencerCustomization

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.h, строка 18 · prototype

```
void FCameraAnimationSequenceCustomization::RegisterSequencerCustomization(FSequencerCustomizationBuilder & Builder)
```

[Разбор связанной реализации](symbols-0517.md#sym-516884)

<a id="sym-516900"></a>

## FCameraAnimationSequenceCustomization::UnregisterSequencerCustomization

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.h, строка 19 · prototype

```
void FCameraAnimationSequenceCustomization::UnregisterSequencerCustomization()
```

[Разбор связанной реализации](symbols-0517.md#sym-516888)

<a id="sym-516901"></a>

## FCameraAnimationSequenceCustomization::ExtendViewMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.h, строка 21 · prototype

```
void FCameraAnimationSequenceCustomization::ExtendViewMenu(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0517.md#sym-516889)

<a id="sym-516902"></a>

## FCameraAnimationSequenceCustomization::ExtendToolbar

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.h, строка 22 · prototype

```
void FCameraAnimationSequenceCustomization::ExtendToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0517.md#sym-516890)

<a id="sym-516903"></a>

## FCameraAnimationSequenceCustomization::GetBoundCameraClassMenuContent

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.h, строка 24 · prototype

```
TSharedRef<SWidget> FCameraAnimationSequenceCustomization::GetBoundCameraClassMenuContent()
```

[Разбор связанной реализации](symbols-0517.md#sym-516891)

<a id="sym-516904"></a>

## FCameraAnimationSequenceCustomization::IsBoundToActorClass

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.h, строка 25 · prototype

```
bool FCameraAnimationSequenceCustomization::IsBoundToActorClass(UClass * InClass)
```

[Разбор связанной реализации](symbols-0517.md#sym-516894)

<a id="sym-516905"></a>

## FCameraAnimationSequenceCustomization::ToggleCameraInitiallyAdditiveToViewport

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.h, строка 27 · prototype

```
void FCameraAnimationSequenceCustomization::ToggleCameraInitiallyAdditiveToViewport()
```

[Разбор связанной реализации](symbols-0517.md#sym-516895)

<a id="sym-516906"></a>

## FCameraAnimationSequenceCustomization::IsCameraInitiallyAdditiveToViewport

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.h, строка 28 · prototype

```
bool FCameraAnimationSequenceCustomization::IsCameraInitiallyAdditiveToViewport()
```

[Разбор связанной реализации](symbols-0517.md#sym-516896)

<a id="sym-516907"></a>

## FCameraAnimationSequenceCustomization::SetCameraAdditiveToViewportOffset

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.h, строка 30 · prototype

```
void FCameraAnimationSequenceCustomization::SetCameraAdditiveToViewportOffset()
```

[Разбор связанной реализации](symbols-0517.md#sym-516897)

<a id="sym-516908"></a>

## FCameraAnimationSequenceCustomization::CanSetCameraAdditiveToViewportOffset

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/CameraAnimationSequenceCustomization.h, строка 31 · prototype

```
bool FCameraAnimationSequenceCustomization::CanSetCameraAdditiveToViewportOffset()
```

[Разбор связанной реализации](symbols-0517.md#sym-516898)

<a id="sym-516909"></a>

## FTemplateSequenceCustomization::RegisterSequencerCustomization

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.cpp, строка 15 · function

```
void FTemplateSequenceCustomization::RegisterSequencerCustomization(FSequencerCustomizationBuilder & Builder)
```

AST · строки 15–30

```
17 Вызывает FTemplateSequenceCustomizationBase::RegisterSequencerCustomization(Builder)
19 Объявляет — FSequencerCustomizationInfo Customization;
21 Объявляет — TSharedRef<FExtender> ToolbarExtender = MakeShared<FExtender>();
22 Вызывает ToolbarExtender->AddToolBarExtension("BaseCommands", EExtensionHook::After, nullptr, FToolBarExtensionDelegate::CreateRaw(this, &FTemplateSequenceCustomization::ExtendSequencerToolbar))
23 Записывает в Customization.ToolbarExtender значение ToolbarExtender
25 Вызывает Customization.OnAssetsDrop.BindRaw(this, &FTemplateSequenceCustomization::OnSequencerAssetsDrop)
26 Вызывает Customization.OnClassesDrop.BindRaw(this, &FTemplateSequenceCustomization::OnSequencerClassesDrop)
27 Вызывает Customization.OnActorsDrop.BindRaw(this, &FTemplateSequenceCustomization::OnSequencerActorsDrop)
29 Вызывает Builder.AddCustomization(Customization)
```

<a id="sym-516910"></a>

## FTemplateSequenceCustomization::UnregisterSequencerCustomization

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.cpp, строка 32 · function

```
void FTemplateSequenceCustomization::UnregisterSequencerCustomization()
```

Передаёт управление FTemplateSequenceCustomizationBase::UnregisterSequencerCustomization без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает FTemplateSequenceCustomizationBase::UnregisterSequencerCustomization()
```

<a id="sym-516911"></a>

## FTemplateSequenceCustomization::ExtendSequencerToolbar

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.cpp, строка 37 · function

```
void FTemplateSequenceCustomization::ExtendSequencerToolbar(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 37–51

```
39 Вызывает ToolbarBuilder.BeginStyleOverride("SequencerToolBar")
40 Вызывает ToolbarBuilder.BeginSection("TemplateSequence", true)
42 Вызывает ToolbarBuilder.AddComboButton( FUIAction(), FOnGetContent::CreateRaw(this, &FTemplateSequenceCustomization::GetBoundActorClassMenuContent), LOCTEXT("BoundActorClassPicker", "Bound Actor Class"), LOCTEXT("BoundActorClassPickerTooltip", "Change the base actor type that this template sequence can bind to"), FSlateIcon(FTemplateSequenceEditorStyle::Get()->GetStyleSetName(), "TemplateSequenceEditor.Chain"))
49 Вызывает ToolbarBuilder.EndSection()
50 Вызывает ToolbarBuilder.EndStyleOverride()
```

<a id="sym-516912"></a>

## FTemplateSequenceCustomization::GetBoundActorClassMenuContent

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.cpp, строка 53 · function

```
TSharedRef<SWidget> FTemplateSequenceCustomization::GetBoundActorClassMenuContent()
```

AST · строки 53–77

```
55 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
57 Объявляет — FClassViewerInitializationOptions Options;
58 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
59 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::TreeView
60 Записывает в Options.bShowObjectRootClass значение true
61 Записывает в Options.bIsActorsOnly значение true
62 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::Dynamic
64 Объявляет — TSharedRef<SWidget> ClassPicker = ClassViewerModule.CreateClassViewer(Options, FOnClassPicked::CreateRaw(this, &FTemplateSequenceCustomization::OnBoundActorClassPicked));
66 Возвращает SNew(SBox) .WidthOverride(350.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .MaxHeight(400.0f) .AutoHeight() [ ClassPicker ] ]
```

<a id="sym-516913"></a>

## FTemplateSequenceCustomization::OnSequencerReceivedDragOver

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.cpp, строка 79 · function

```
bool FTemplateSequenceCustomization::OnSequencerReceivedDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent,FReply & OutReply)
```

AST · строки 79–94

```
81 Объявляет — bool bIsDragSupported = false;
83 Объявляет — TSharedPtr<FDragDropOperation> Operation = DragDropEvent.GetOperation();
84 Если (Operation.IsValid() && ( (Operation->IsOfType<FAssetDragDropOp>() && StaticCastSharedPtr<FAssetDragDropOp>(Operation)->GetAssetPaths().Num() <= 1) || (Operation->IsOfType<FClassDragDropOp>() && StaticCastSharedPtr<FClassDragDropOp>(Operation)->ClassesToDrop.Num() <= 1) || (Operation->IsOfType<FActorDragDropOp>() && StaticCastSharedPtr<FActorDragDropOp>(Operation)->Actors.Num() <= 1)))
89   Записывает в bIsDragSupported значение true
92 Записывает в OutReply значение (bIsDragSupported ? FReply::Handled() : FReply::Unhandled())
93 Возвращает true
```

<a id="sym-516914"></a>

## FTemplateSequenceCustomization::OnSequencerAssetsDrop

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.cpp, строка 96 · function

```
ESequencerDropResult FTemplateSequenceCustomization::OnSequencerAssetsDrop(const TArray<UObject * > & Assets,const FAssetDragDropOp & DragDropOp)
```

AST · строки 96–111

```
98 Если (Assets.Num() > 0)
101   Объявляет — UObject* CurObject = Assets[0];
105   Вызывает ChangeActorBinding(CurObject, DragDropOp.GetActorFactory())
107   Возвращает ESequencerDropResult::DropHandled
110 Возвращает ESequencerDropResult::Unhandled
```

<a id="sym-516915"></a>

## FTemplateSequenceCustomization::OnSequencerClassesDrop

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.cpp, строка 113 · function

```
ESequencerDropResult FTemplateSequenceCustomization::OnSequencerClassesDrop(const TArray<TWeakObjectPtr<UClass>> & Classes,const FClassDragDropOp & DragDropOp)
```

AST · строки 113–125

```
115 Если (Classes.Num() > 0 && Classes[0].IsValid())
118   Объявляет — UClass* CurClass = Classes[0].Get();
120   Вызывает ChangeActorBinding(CurClass)
122   Возвращает ESequencerDropResult::DropHandled
124 Возвращает ESequencerDropResult::Unhandled
```

<a id="sym-516916"></a>

## FTemplateSequenceCustomization::OnSequencerActorsDrop

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.cpp, строка 127 · function

```
ESequencerDropResult FTemplateSequenceCustomization::OnSequencerActorsDrop(const TArray<TWeakObjectPtr<AActor>> & Actors,const FActorDragDropOp & DragDropOp)
```

AST · строки 127–130

```
129 Возвращает ESequencerDropResult::Unhandled
```

<a id="sym-516917"></a>

## FTemplateSequenceCustomization::RegisterSequencerCustomization

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.h, строка 19 · prototype

```
void FTemplateSequenceCustomization::RegisterSequencerCustomization(FSequencerCustomizationBuilder & Builder)
```

[Разбор связанной реализации](symbols-0517.md#sym-516909)

<a id="sym-516918"></a>

## FTemplateSequenceCustomization::UnregisterSequencerCustomization

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.h, строка 20 · prototype

```
void FTemplateSequenceCustomization::UnregisterSequencerCustomization()
```

[Разбор связанной реализации](symbols-0517.md#sym-516910)

<a id="sym-516919"></a>

## FTemplateSequenceCustomization::ExtendSequencerToolbar

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.h, строка 22 · prototype

```
void FTemplateSequenceCustomization::ExtendSequencerToolbar(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0517.md#sym-516911)

<a id="sym-516920"></a>

## FTemplateSequenceCustomization::OnSequencerReceivedDragOver

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.h, строка 24 · prototype

```
bool FTemplateSequenceCustomization::OnSequencerReceivedDragOver(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent,FReply & OutReply)
```

[Разбор связанной реализации](symbols-0517.md#sym-516913)

<a id="sym-516921"></a>

## FTemplateSequenceCustomization::OnSequencerAssetsDrop

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.h, строка 25 · prototype

```
ESequencerDropResult FTemplateSequenceCustomization::OnSequencerAssetsDrop(const TArray<UObject * > & Assets,const FAssetDragDropOp & DragDropOp)
```

[Разбор связанной реализации](symbols-0517.md#sym-516914)

<a id="sym-516922"></a>

## FTemplateSequenceCustomization::OnSequencerClassesDrop

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.h, строка 26 · prototype

```
ESequencerDropResult FTemplateSequenceCustomization::OnSequencerClassesDrop(const TArray<TWeakObjectPtr<UClass>> & Classes,const FClassDragDropOp & DragDropOp)
```

[Разбор связанной реализации](symbols-0517.md#sym-516915)

<a id="sym-516923"></a>

## FTemplateSequenceCustomization::OnSequencerActorsDrop

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.h, строка 27 · prototype

```
ESequencerDropResult FTemplateSequenceCustomization::OnSequencerActorsDrop(const TArray<TWeakObjectPtr<AActor>> & Actors,const FActorDragDropOp & DragDropOp)
```

[Разбор связанной реализации](symbols-0517.md#sym-516916)

<a id="sym-516924"></a>

## FTemplateSequenceCustomization::GetBoundActorClassMenuContent

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomization.h, строка 28 · prototype

```
TSharedRef<SWidget> FTemplateSequenceCustomization::GetBoundActorClassMenuContent()
```

[Разбор связанной реализации](symbols-0517.md#sym-516912)

<a id="sym-516925"></a>

## FTemplateSequenceCustomizationBase::RegisterSequencerCustomization

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 22 · function

```
void FTemplateSequenceCustomizationBase::RegisterSequencerCustomization(FSequencerCustomizationBuilder & Builder)
```

AST · строки 22–36

```
24 Записывает в WeakSequencer значение Builder.GetSequencer().AsShared()
25 Записывает в TemplateSequence значение Cast<UTemplateSequence>(&Builder.GetFocusedSequence())
27 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
29 Вызывает Sequencer->OnCloseEvent().AddRaw(this, &FTemplateSequenceCustomizationBase::OnSequencerClosed)
30 Вызывает Sequencer->OnMovieSceneDataChanged().AddRaw(this, &FTemplateSequenceCustomizationBase::OnMovieSceneDataChanged)
32 Объявляет — FSequencerCustomizationInfo BaseInfo;
33 Вызывает BaseInfo.OnPaste.BindRaw(this, &FTemplateSequenceCustomizationBase::OnPaste)
34 Записывает в BaseInfo.OnBuildObjectBindingContextMenu значение FOnGetSequencerMenuExtender::CreateRaw(this, &FTemplateSequenceCustomizationBase::CreateObjectBindingContextMenuExtender)
35 Вызывает Builder.AddCustomization(BaseInfo)
```

<a id="sym-516926"></a>

## FTemplateSequenceCustomizationBase::UnregisterSequencerCustomization

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 38 · function

```
void FTemplateSequenceCustomizationBase::UnregisterSequencerCustomization()
```

AST · строки 38–50

```
40 Если (WeakSequencer.IsValid())
42   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
44   Вызывает Sequencer->OnCloseEvent().RemoveAll(this)
45   Вызывает Sequencer->OnMovieSceneDataChanged().RemoveAll(this)
48 Записывает в WeakSequencer значение nullptr
49 Записывает в TemplateSequence значение nullptr
```

<a id="sym-516927"></a>

## FTemplateSequenceCustomizationBase::GetBoundActorClass

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 52 · function

```
UClass * FTemplateSequenceCustomizationBase::GetBoundActorClass() const
```

AST · строки 52–55

```
54 Возвращает TemplateSequence ? TemplateSequence->BoundActorClass.Get() : nullptr
```

<a id="sym-516928"></a>

## FTemplateSequenceCustomizationBase::GetBoundActorClassName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 57 · function

```
FText FTemplateSequenceCustomizationBase::GetBoundActorClassName() const
```

AST · строки 57–61

```
59 Объявляет — const UClass* BoundActorClass = GetBoundActorClass();
60 Возвращает BoundActorClass ? BoundActorClass->GetDisplayNameText() : FText::FromName(NAME_None)
```

<a id="sym-516929"></a>

## FTemplateSequenceCustomizationBase::OnBoundActorClassPicked

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 63 · function

```
void FTemplateSequenceCustomizationBase::OnBoundActorClassPicked(UClass * ChosenClass)
```

AST · строки 63–74

```
65 Вызывает FSlateApplication::Get().DismissAllMenus()
67 Если (TemplateSequence != nullptr)
69   Вызывает ChangeActorBinding(ChosenClass)
71   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
72   Вызывает Sequencer->NotifyMovieSceneDataChanged(EMovieSceneDataChangeType::MovieSceneStructureItemAdded)
```

<a id="sym-516930"></a>

## FTemplateSequenceCustomizationBase::ChangeActorBinding

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 76 · function

```
void FTemplateSequenceCustomizationBase::ChangeActorBinding(UObject * Object,UActorFactory * ActorFactory,bool bSetupDefaults)
```

AST · строки 76–84

```
78 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeActorBinding", "Change Template Sequence Actor Binding"));
80 Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
82 Объявляет — FTemplateSequenceEditorUtil Util(TemplateSequence, *Sequencer);
83 Вызывает Util.ChangeActorBinding(Object, ActorFactory, bSetupDefaults)
```

<a id="sym-516931"></a>

## FTemplateSequenceCustomizationBase::OnPaste

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 86 · function

```
ESequencerPasteSupport FTemplateSequenceCustomizationBase::OnPaste()
```

AST · строки 86–90

```
89 Возвращает ESequencerPasteSupport::Tracks | ESequencerPasteSupport::Sections
```

<a id="sym-516932"></a>

## FTemplateSequenceCustomizationBase::CreateObjectBindingContextMenuExtender

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 92 · function

```
TSharedPtr<FExtender> FTemplateSequenceCustomizationBase::CreateObjectBindingContextMenuExtender(UE::Sequencer::FViewModelPtr InViewModel)
```

AST · строки 92–102

```
94 Объявляет — using namespace UE::Sequencer;
96 Объявляет — TSharedRef<FExtender> Extender = MakeShared<FExtender>();
97 Объявляет — TSharedPtr<FObjectBindingModel> ObjectBindingModel = InViewModel->CastThisShared<FObjectBindingModel>();
98 Вызывает Extender->AddMenuExtension( "ObjectBindingActions", EExtensionHook::Before, nullptr, FMenuExtensionDelegate::CreateRaw(this, &FTemplateSequenceCustomizationBase::ExtendObjectBindingContextMenu, ObjectBindingModel))
101 Возвращает Extender.ToSharedPtr()
```

<a id="sym-516933"></a>

## FTemplateSequenceCustomizationBase::ExtendObjectBindingContextMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 104 · function

```
void FTemplateSequenceCustomizationBase::ExtendObjectBindingContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<UE::Sequencer::FObjectBindingModel> ObjectBindingModel)
```

AST · строки 104–195

```
106 Объявляет — using namespace UE::Sequencer;
108 Вызывает MenuBuilder.BeginSection("Import/Export", LOCTEXT("ImportExportMenuSectionName", "Import/Export"))
110 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("BakeTransform", "Bake Transform"), LOCTEXT("BakeTransformTooltip", "Bake transform in world space, removing any existing transform and attach tracks"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer.IsValid()) { return; } UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence(); UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr; if (!MovieScene) { return; } TArray<FGuid> ObjectBindings; Sequencer->GetSelectedObjects(ObjectBindings); TArray<FMovieSceneBindingProxy> BindingProxies; for (FGuid Guid : ObjectBindings) { BindingProxies.Add(FMovieSceneBindingProxy(Guid, Sequence)); } static FBakingAnimationKeySettings Settings; //reuse the settings except for the range Settings.StartFrame = UE::MovieScene::DiscreteInclusiveLower(MovieScene->GetPlaybackRange()); Settings.EndFrame = UE::MovieScene::DiscreteExclusiveUpper(MovieScene->GetPlaybackRange()); TSharedRef<SLevelSequenceBakeTransform> BakeWidget = SNew(SLevelSequenceBakeTransform) .Settings(Settings) .Sequencer(Sequencer.Get()) .OnBake_Lambda([this, &BindingProxies, Sequencer](FBakingAnimationKeySettings InSettings) { if (FSequencerUtilities::BakeTransform(Sequencer.ToSharedRef(), BindingProxies, InSettings)) { Settings = InSettings; } return FReply::Handled(); }); BakeWidget->OpenDialog(true); }) ))
160 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ImportFBX", "Import..."), LOCTEXT("ImportFBXTooltip", "Import FBX animation to this object"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer.IsValid()) { return; } FLevelSequenceFBXInterop Interop(Sequencer.ToSharedRef()); Interop.ImportFBXOntoSelectedNodes(); }) ))
177 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("ExportFBX", "Export..."), LOCTEXT("ExportFBXTooltip", "Export FBX animation from this object"), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this] { const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin(); if (!Sequencer.IsValid()) { return; } FLevelSequenceFBXInterop Interop(Sequencer.ToSharedRef()); Interop.ExportFBX(); }) ))
194 Вызывает MenuBuilder.EndSection()
```

<a id="sym-516934"></a>

## FTemplateSequenceCustomizationBase::ExtendObjectBindingContextMenu::__anona1ab0d610102

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 115 · function

```
FTemplateSequenceCustomizationBase::ExtendObjectBindingContextMenu::__anona1ab0d610102
```

Лямбда AST · строки 115–157

```
115 Захват лямбды — [this]
116 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
117 Если (!Sequencer.IsValid())
119   Завершает вызов без значения
122 Объявляет — UMovieSceneSequence* Sequence = Sequencer->GetFocusedMovieSceneSequence();
123 Объявляет — UMovieScene* MovieScene = Sequence ? Sequence->GetMovieScene() : nullptr;
124 Если (!MovieScene)
126   Завершает вызов без значения
129 Объявляет — TArray<FGuid> ObjectBindings;
130 Вызывает Sequencer->GetSelectedObjects(ObjectBindings)
132 Объявляет — TArray<FMovieSceneBindingProxy> BindingProxies;
133 Перебор — for (FGuid Guid : ObjectBindings)
135   Вызывает BindingProxies.Add(FMovieSceneBindingProxy(Guid, Sequence))
138 Объявляет — static FBakingAnimationKeySettings Settings;
139 Записывает в Settings.StartFrame значение UE::MovieScene::DiscreteInclusiveLower(MovieScene->GetPlaybackRange())
140 Записывает в Settings.EndFrame значение UE::MovieScene::DiscreteExclusiveUpper(MovieScene->GetPlaybackRange())
142 Объявляет — TSharedRef<SLevelSequenceBakeTransform> BakeWidget = SNew(SLevelSequenceBakeTransform) .Settings(Settings) .Sequencer(Sequencer.Get()) .OnBake_Lambda([this, &BindingProxies, Sequencer](FBakingAnimationKeySettings InSettings) { if (FSequencerUtilities::BakeTransform(Sequencer.ToSharedRef(), BindingProxies, InSettings)) { Settings = InSettings; } return FReply::Handled(); });
156 Вызывает BakeWidget->OpenDialog(true)
```

<a id="sym-516935"></a>

## FTemplateSequenceCustomizationBase::ExtendObjectBindingContextMenu::__anona1ab0d610102::__anona1ab0d610202

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 147 · function

```
FTemplateSequenceCustomizationBase::ExtendObjectBindingContextMenu::__anona1ab0d610102::__anona1ab0d610202(FBakingAnimationKeySettings InSettings)
```

Лямбда AST · строки 147–154

```
146 Захват лямбды — [this, &BindingProxies, Sequencer]
148 Если (FSequencerUtilities::BakeTransform(Sequencer.ToSharedRef(), BindingProxies, InSettings))
150   Записывает в Settings значение InSettings
153 Возвращает FReply::Handled()
```

<a id="sym-516936"></a>

## FTemplateSequenceCustomizationBase::ExtendObjectBindingContextMenu::__anona1ab0d610302

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 165 · function

```
FTemplateSequenceCustomizationBase::ExtendObjectBindingContextMenu::__anona1ab0d610302
```

Лямбда AST · строки 165–174

```
165 Захват лямбды — [this]
166 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
167 Если (!Sequencer.IsValid())
169   Завершает вызов без значения
172 Объявляет — FLevelSequenceFBXInterop Interop(Sequencer.ToSharedRef());
173 Вызывает Interop.ImportFBXOntoSelectedNodes()
```

<a id="sym-516937"></a>

## FTemplateSequenceCustomizationBase::ExtendObjectBindingContextMenu::__anona1ab0d610402

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 182 · function

```
FTemplateSequenceCustomizationBase::ExtendObjectBindingContextMenu::__anona1ab0d610402
```

Лямбда AST · строки 182–191

```
182 Захват лямбды — [this]
183 Объявляет — const TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
184 Если (!Sequencer.IsValid())
186   Завершает вызов без значения
189 Объявляет — FLevelSequenceFBXInterop Interop(Sequencer.ToSharedRef());
190 Вызывает Interop.ExportFBX()
```

<a id="sym-516938"></a>

## FTemplateSequenceCustomizationBase::OnMovieSceneDataChanged

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 197 · function

```
void FTemplateSequenceCustomizationBase::OnMovieSceneDataChanged(EMovieSceneDataChangeType ChangeType)
```

AST · строки 197–224

```
199 Если (ChangeType == EMovieSceneDataChangeType::TrackValueChanged || ChangeType == EMovieSceneDataChangeType::TrackValueChangedRefreshImmediately)
201   Завершает вызов без значения
207 Объявляет — const UObject* RootSpawnableTemplate = TemplateSequence->GetRootObjectSpawnableTemplate();
208 Объявляет — const UClass* RootObjectClass = Cast<const UClass>(RootSpawnableTemplate);
209 Если (RootSpawnableTemplate && !RootObjectClass)
211   Записывает в RootObjectClass значение RootSpawnableTemplate->GetClass()
214 Если (TemplateSequence->BoundActorClass != RootObjectClass)
216   Объявляет — FProperty* BoundActorClassProperty = FindFProperty<FProperty>(UTemplateSequence::StaticClass(), GET_MEMBER_NAME_CHECKED(UTemplateSequence, BoundActorClass));
217   Вызывает TemplateSequence->PreEditChange(BoundActorClassProperty)
219   Записывает в TemplateSequence->BoundActorClass значение RootObjectClass
221   Объявляет — FPropertyChangedEvent PropertyEvent(BoundActorClassProperty, EPropertyChangeType::ValueSet);
222   Вызывает TemplateSequence->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-516939"></a>

## FTemplateSequenceCustomizationBase::OnSequencerClosed

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.cpp, строка 226 · function

```
void FTemplateSequenceCustomizationBase::OnSequencerClosed(TSharedRef<ISequencer> InSequencer)
```

AST · строки 226–240

```
228 Если (WeakSequencer.IsValid())
230   Объявляет — TSharedPtr<ISequencer> Sequencer = WeakSequencer.Pin();
232   Если (InSequencer == Sequencer)
234     Вызывает Sequencer->OnCloseEvent().RemoveAll(this)
235     Вызывает Sequencer->OnMovieSceneDataChanged().RemoveAll(this)
238   Записывает в WeakSequencer значение nullptr
```

<a id="sym-516940"></a>

## FTemplateSequenceCustomizationBase::RegisterSequencerCustomization

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.h, строка 20 · prototype

```
void FTemplateSequenceCustomizationBase::RegisterSequencerCustomization(FSequencerCustomizationBuilder & Builder)
```

[Разбор связанной реализации](symbols-0517.md#sym-516925)

<a id="sym-516941"></a>

## FTemplateSequenceCustomizationBase::UnregisterSequencerCustomization

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.h, строка 21 · prototype

```
void FTemplateSequenceCustomizationBase::UnregisterSequencerCustomization()
```

[Разбор связанной реализации](symbols-0517.md#sym-516926)

<a id="sym-516942"></a>

## FTemplateSequenceCustomizationBase::GetBoundActorClass

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.h, строка 23 · prototype

```
UClass * FTemplateSequenceCustomizationBase::GetBoundActorClass() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516927)

<a id="sym-516943"></a>

## FTemplateSequenceCustomizationBase::GetBoundActorClassName

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.h, строка 24 · prototype

```
FText FTemplateSequenceCustomizationBase::GetBoundActorClassName() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516928)

<a id="sym-516944"></a>

## FTemplateSequenceCustomizationBase::OnBoundActorClassPicked

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.h, строка 25 · prototype

```
void FTemplateSequenceCustomizationBase::OnBoundActorClassPicked(UClass * ChosenClass)
```

[Разбор связанной реализации](symbols-0517.md#sym-516929)

<a id="sym-516945"></a>

## FTemplateSequenceCustomizationBase::ChangeActorBinding

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.h, строка 26 · prototype

```
void FTemplateSequenceCustomizationBase::ChangeActorBinding(UObject * Object,UActorFactory * ActorFactory=nullptr,bool bSetupDefaults=true)
```

[Разбор связанной реализации](symbols-0517.md#sym-516930)

<a id="sym-516946"></a>

## FTemplateSequenceCustomizationBase::GetSequencer

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.h, строка 28 · function

```
TSharedPtr<ISequencer> FTemplateSequenceCustomizationBase::GetSequencer() const
```

Возвращает результат WeakSequencer.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–28

```
28 Возвращает WeakSequencer.Pin()
```

<a id="sym-516947"></a>

## FTemplateSequenceCustomizationBase::GetTemplateSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.h, строка 29 · function

```
UTemplateSequence * FTemplateSequenceCustomizationBase::GetTemplateSequence() const
```

AST · строки 29–29

```
29 Возвращает TemplateSequence
```

<a id="sym-516948"></a>

## FTemplateSequenceCustomizationBase::CreateObjectBindingContextMenuExtender

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.h, строка 31 · prototype

```
TSharedPtr<FExtender> FTemplateSequenceCustomizationBase::CreateObjectBindingContextMenuExtender(UE::Sequencer::FViewModelPtr InViewModel)
```

[Разбор связанной реализации](symbols-0517.md#sym-516932)

<a id="sym-516949"></a>

## FTemplateSequenceCustomizationBase::ExtendObjectBindingContextMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.h, строка 32 · prototype

```
void FTemplateSequenceCustomizationBase::ExtendObjectBindingContextMenu(FMenuBuilder & MenuBuilder,TSharedPtr<UE::Sequencer::FObjectBindingModel> ObjectBindingModel)
```

[Разбор связанной реализации](symbols-0517.md#sym-516933)

<a id="sym-516950"></a>

## FTemplateSequenceCustomizationBase::OnPaste

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.h, строка 35 · prototype

```
ESequencerPasteSupport FTemplateSequenceCustomizationBase::OnPaste()
```

[Разбор связанной реализации](symbols-0517.md#sym-516931)

<a id="sym-516951"></a>

## FTemplateSequenceCustomizationBase::OnMovieSceneDataChanged

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.h, строка 36 · prototype

```
void FTemplateSequenceCustomizationBase::OnMovieSceneDataChanged(EMovieSceneDataChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0517.md#sym-516938)

<a id="sym-516952"></a>

## FTemplateSequenceCustomizationBase::OnSequencerClosed

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Customizations/TemplateSequenceCustomizationBase.h, строка 37 · prototype

```
void FTemplateSequenceCustomizationBase::OnSequencerClosed(TSharedRef<ISequencer> InSequencer)
```

[Разбор связанной реализации](symbols-0517.md#sym-516939)

<a id="sym-516953"></a>

## UCameraAnimationSequenceFactoryNew::UCameraAnimationSequenceFactoryNew

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/CameraAnimationSequenceFactoryNew.cpp, строка 10 · function

```
UCameraAnimationSequenceFactoryNew::UCameraAnimationSequenceFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–16

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в bCreateNew значение true
14 Записывает в bEditAfterNew значение true
15 Записывает в SupportedClass значение UCameraAnimationSequence::StaticClass()
```

<a id="sym-516954"></a>

## UCameraAnimationSequenceFactoryNew::FactoryCreateNew

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/CameraAnimationSequenceFactoryNew.cpp, строка 18 · function

```
UObject * UCameraAnimationSequenceFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 18–21

```
20 Возвращает FTemplateSequenceFactoryUtil::CreateTemplateSequence(InParent, Name, Flags, UCameraAnimationSequence::StaticClass(), ACineCameraActor::StaticClass())
```

<a id="sym-516955"></a>

## UCameraAnimationSequenceFactoryNew::ShouldShowInNewMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/CameraAnimationSequenceFactoryNew.cpp, строка 23 · function

```
bool UCameraAnimationSequenceFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 23–26

```
25 Возвращает true
```

<a id="sym-516956"></a>

## UCameraAnimationSequenceFactoryNew::FactoryCreateNew

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/CameraAnimationSequenceFactoryNew.h, строка 18 · prototype

```
UObject * UCameraAnimationSequenceFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0517.md#sym-516954)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-516957"></a>

## UCameraAnimationSequenceFactoryNew::ShouldShowInNewMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/CameraAnimationSequenceFactoryNew.h, строка 19 · prototype

```
bool UCameraAnimationSequenceFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516955)

<a id="sym-516958"></a>

## UTemplateSequenceFactoryNew::UTemplateSequenceFactoryNew

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/TemplateSequenceFactoryNew.cpp, строка 13 · function

```
UTemplateSequenceFactoryNew::UTemplateSequenceFactoryNew(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
14 Инициализирует — : Super(ObjectInitializer)
16 Записывает в bCreateNew значение true
17 Записывает в bEditAfterNew значение true
18 Записывает в SupportedClass значение UTemplateSequence::StaticClass()
```

<a id="sym-516959"></a>

## UTemplateSequenceFactoryNew::FactoryCreateNew

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/TemplateSequenceFactoryNew.cpp, строка 21 · function

```
UObject * UTemplateSequenceFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 21–24

```
23 Возвращает FTemplateSequenceFactoryUtil::CreateTemplateSequence(InParent, Name, Flags, UTemplateSequence::StaticClass(), BoundActorClass)
```

<a id="sym-516960"></a>

## UTemplateSequenceFactoryNew::ConfigureProperties

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/TemplateSequenceFactoryNew.cpp, строка 26 · function

```
bool UTemplateSequenceFactoryNew::ConfigureProperties()
```

AST · строки 26–44

```
28 Объявляет — FClassViewerInitializationOptions Options;
29 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
30 Записывает в Options.DisplayMode значение EClassViewerDisplayMode::TreeView
31 Записывает в Options.bShowObjectRootClass значение true
32 Записывает в Options.bIsActorsOnly значение true
33 Записывает в Options.NameTypeToDisplay значение EClassViewerNameTypeToDisplay::Dynamic
35 Объявляет — const FText TitleText = LOCTEXT("CreateTemplateSequenceOptions", "Pick Root Object Binding Class");
36 Объявляет — UClass* ChosenClass = nullptr;
37 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, AActor::StaticClass());
38 Если (bPressedOk)
40   Записывает в BoundActorClass значение ChosenClass
43 Возвращает bPressedOk
```

<a id="sym-516961"></a>

## UTemplateSequenceFactoryNew::ShouldShowInNewMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/TemplateSequenceFactoryNew.cpp, строка 46 · function

```
bool UTemplateSequenceFactoryNew::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 46–49

```
48 Возвращает true
```

<a id="sym-516962"></a>

## UTemplateSequenceFactoryNew::FactoryCreateNew

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/TemplateSequenceFactoryNew.h, строка 19 · prototype

```
UObject * UTemplateSequenceFactoryNew::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

[Разбор связанной реализации](symbols-0517.md#sym-516959)

Комментарий исходника

```
UFactory Interface
```

<a id="sym-516963"></a>

## UTemplateSequenceFactoryNew::ConfigureProperties

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/TemplateSequenceFactoryNew.h, строка 20 · prototype

```
bool UTemplateSequenceFactoryNew::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0517.md#sym-516960)

<a id="sym-516964"></a>

## UTemplateSequenceFactoryNew::ShouldShowInNewMenu

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/TemplateSequenceFactoryNew.h, строка 21 · prototype

```
bool UTemplateSequenceFactoryNew::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516961)

<a id="sym-516965"></a>

## FTemplateSequenceFactoryUtil::CreateTemplateSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/TemplateSequenceFactoryUtil.cpp, строка 17 · function

```
UTemplateSequence * FTemplateSequenceFactoryUtil::CreateTemplateSequence(UObject * InParent,FName InName,EObjectFlags InFlags,TSubclassOf<UTemplateSequence> InSequenceClass,TSubclassOf<UObject> InObjectTemplateClass)
```

AST · строки 17–36

```
19 Объявляет — UTemplateSequence* NewTemplateSequence = NewObject<UTemplateSequence>(InParent, InSequenceClass, InName, InFlags | RF_Transactional);
20 Вызывает NewTemplateSequence->Initialize()
23 Объявляет — const UMovieSceneToolsProjectSettings* ProjectSettings = GetDefault<UMovieSceneToolsProjectSettings>();
25 Объявляет — FFrameRate TickResolution = NewTemplateSequence->GetMovieScene()->GetTickResolution();
26 Вызывает NewTemplateSequence->GetMovieScene()->SetPlaybackRange((ProjectSettings->DefaultStartTime*TickResolution).FloorToFrame(), (ProjectSettings->DefaultDuration*TickResolution).FloorToFrame().Value)
28 Если (InObjectTemplateClass)
30   Записывает в NewTemplateSequence->BoundActorClass значение InObjectTemplateClass
32   Вызывает InitializeSpawnable(NewTemplateSequence, InObjectTemplateClass)
35 Возвращает NewTemplateSequence
```

<a id="sym-516966"></a>

## FTemplateSequenceFactoryUtil::InitializeSpawnable

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/TemplateSequenceFactoryUtil.cpp, строка 38 · function

```
void FTemplateSequenceFactoryUtil::InitializeSpawnable(UMovieSceneSequence * InTemplateSequence,TSubclassOf<UObject> InObjectTemplateClass)
```

AST · строки 38–88

```
41 Объявляет — TArray<TSharedRef<IMovieSceneObjectSpawner>> ObjectSpawners;
42 Объявляет — ILevelSequenceModule& LevelSequenceModule = FModuleManager::LoadModuleChecked<ILevelSequenceModule>("LevelSequence");
43 Вызывает LevelSequenceModule.GenerateObjectSpawners(ObjectSpawners)
46 Объявляет — UMovieScene* MovieScene = InTemplateSequence->GetMovieScene();
47 Вызывает check(MovieScene)
49 Объявляет — TValueOrError<FNewSpawnable, FText> Result = MakeError(LOCTEXT("NoSpawnerFound", "No spawner found to create new spawnable type"));
51 Перебор — for (TSharedRef<IMovieSceneObjectSpawner> Spawner : ObjectSpawners)
53   Объявляет — TValueOrError<FNewSpawnable, FText> CurResult = Spawner->CreateNewSpawnableType(*InObjectTemplateClass.Get(), *MovieScene, nullptr);
54   Если (CurResult.IsValid())
56     Записывает в Result значение CurResult
57     Выходит из ближайшего цикла или switch — break;
62 Если (!Result.IsValid())
64   Объявляет — FNotificationInfo Info(Result.GetError());
65   Записывает в Info.ExpireDuration значение 3.0f
66   Вызывает FSlateNotificationManager::Get().AddNotification(Info)
68   Завершает вызов без значения
72 Объявляет — FNewSpawnable& NewSpawnable = Result.GetValue();
74 Записывает в NewSpawnable.Name значение MovieSceneHelpers::MakeUniqueSpawnableName(MovieScene, NewSpawnable.Name)
76 Объявляет — const FGuid NewGuid = MovieScene->AddSpawnable(NewSpawnable.Name, *NewSpawnable.ObjectTemplate);
79 Если (ensure(NewGuid.IsValid()))
81   Объявляет — UMovieSceneSpawnTrack* NewSpawnTrack = Cast<UMovieSceneSpawnTrack>(MovieScene->AddTrack(UMovieSceneSpawnTrack::StaticClass(), NewGuid));
82   Объявляет — UMovieSceneBoolSection* NewSpawnSection = Cast<UMovieSceneBoolSection>(NewSpawnTrack->CreateNewSection());
83   Вызывает NewSpawnSection->GetChannel().SetDefault(true)
84   Вызывает NewSpawnSection->SetRange(TRange<FFrameNumber>::All())
85   Вызывает NewSpawnTrack->AddSection(*NewSpawnSection)
86   Вызывает NewSpawnTrack->SetObjectId(NewGuid)
```

<a id="sym-516967"></a>

## FTemplateSequenceFactoryUtil::CreateTemplateSequence

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/TemplateSequenceFactoryUtil.h, строка 21 · prototype

```
UTemplateSequence * FTemplateSequenceFactoryUtil::CreateTemplateSequence(UObject * InParent,FName InName,EObjectFlags Flags,TSubclassOf<UTemplateSequence> InSequenceClass,TSubclassOf<UObject> InObjectTemplateClass)
```

[Разбор связанной реализации](symbols-0517.md#sym-516965)

Комментарий исходника

```
Create a new template sequence
```

<a id="sym-516968"></a>

## FTemplateSequenceFactoryUtil::InitializeSpawnable

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Factories/TemplateSequenceFactoryUtil.h, строка 26 · prototype

```
void FTemplateSequenceFactoryUtil::InitializeSpawnable(UMovieSceneSequence * InTemplateSequence,TSubclassOf<UObject> InObjectTemplateClass)
```

[Разбор связанной реализации](symbols-0517.md#sym-516966)

Комментарий исходника

```
Create a new spawnable for the chosen root object class.
```

<a id="sym-516969"></a>

## FTemplateSequenceEditorPlaybackContext::GetPlaybackContext

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Misc/TemplateSequenceEditorPlaybackContext.cpp, строка 8 · function

```
UObject * FTemplateSequenceEditorPlaybackContext::GetPlaybackContext() const
```

AST · строки 8–20

```
10 Объявляет — UWorld* Context = WeakCurrentContext.Get();
11 Если (Context)
13   Возвращает Context
16 Записывает в Context значение ComputePlaybackContext()
17 Вызывает check(Context)
18 Записывает в WeakCurrentContext значение Context
19 Возвращает Context
```

<a id="sym-516970"></a>

## FTemplateSequenceEditorPlaybackContext::ComputePlaybackContext

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Misc/TemplateSequenceEditorPlaybackContext.cpp, строка 22 · function

```
UWorld * FTemplateSequenceEditorPlaybackContext::ComputePlaybackContext()
```

AST · строки 22–47

```
24 Объявляет — const bool bIsSimulatingInEditor = GEditor && GEditor->bIsSimulatingInEditor;
26 Объявляет — UWorld* EditorWorld = nullptr;
28 Перебор — for (const FWorldContext& Context : GEngine->GetWorldContexts())
30   Если (Context.WorldType == EWorldType::PIE)
32     Объявляет — UWorld* ThisWorld = Context.World();
33     Если (ThisWorld)
35       Записывает в EditorWorld значение ThisWorld
36       Выходит из ближайшего цикла или switch — break;
39   Иначе
39     Если (Context.WorldType == EWorldType::Editor)
41       Записывает в EditorWorld значение Context.World()
45 Вызывает check(EditorWorld)
46 Возвращает EditorWorld
```

<a id="sym-516971"></a>

## FTemplateSequenceEditorPlaybackContext::GetPlaybackContext

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Misc/TemplateSequenceEditorPlaybackContext.h, строка 16 · prototype

```
UObject * FTemplateSequenceEditorPlaybackContext::GetPlaybackContext() const
```

[Разбор связанной реализации](symbols-0517.md#sym-516969)

<a id="sym-516972"></a>

## FTemplateSequenceEditorPlaybackContext::ComputePlaybackContext

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Misc/TemplateSequenceEditorPlaybackContext.h, строка 20 · prototype

```
UWorld * FTemplateSequenceEditorPlaybackContext::ComputePlaybackContext()
```

[Разбор связанной реализации](symbols-0517.md#sym-516970)

<a id="sym-516973"></a>

## UTemplateSequenceEditorSettings::UTemplateSequenceEditorSettings

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Misc/TemplateSequenceEditorSettings.cpp, строка 7 · function

```
UTemplateSequenceEditorSettings::UTemplateSequenceEditorSettings(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-516974"></a>

## UTemplateSequenceEditorSettings::UTemplateSequenceEditorSettings

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Misc/TemplateSequenceEditorSettings.h, строка 18 · prototype

```
UTemplateSequenceEditorSettings::UTemplateSequenceEditorSettings(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0517.md#sym-516973)

<a id="sym-516975"></a>

## FTemplateSequenceEditorSpawnRegister::CanConvertSpawnableToPossessable

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Misc/TemplateSequenceEditorSpawnRegister.cpp, строка 7 · function

```
bool FTemplateSequenceEditorSpawnRegister::CanConvertSpawnableToPossessable(FMovieSceneSpawnable & Spawnable) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 7–10

```
9 Возвращает false
```

<a id="sym-516976"></a>

## FTemplateSequenceEditorSpawnRegister::CanConvertSpawnableToPossessable

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Misc/TemplateSequenceEditorSpawnRegister.h, строка 11 · prototype

```
bool FTemplateSequenceEditorSpawnRegister::CanConvertSpawnableToPossessable(FMovieSceneSpawnable & Spawnable) const
```

[Разбор связанной реализации](symbols-0517.md#sym-516975)

<a id="sym-516977"></a>

## FTemplateSequenceEditorUtil::FTemplateSequenceEditorUtil

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Misc/TemplateSequenceEditorUtil.cpp, строка 9 · function

```
FTemplateSequenceEditorUtil::FTemplateSequenceEditorUtil(UTemplateSequence * InTemplateSequence,ISequencer & InSequencer)
```

AST · строки 9–14

```
10 Инициализирует — : TemplateSequence(InTemplateSequence) , Sequencer(InSequencer)
13 Вызывает check(InTemplateSequence != nullptr)
```

<a id="sym-516978"></a>

## FTemplateSequenceEditorUtil::ChangeActorBinding

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Misc/TemplateSequenceEditorUtil.cpp, строка 16 · function

```
void FTemplateSequenceEditorUtil::ChangeActorBinding(UObject * Object,UActorFactory * ActorFactory,bool bSetupDefaults)
```

AST · строки 16–98

```
18 Если (!ensure(Object != nullptr))
20   Завершает вызов без значения
25 Объявляет — UMovieSceneSequence* FocusedSequence = Sequencer.GetFocusedMovieSceneSequence();
26 Если (!ensure(FocusedSequence))
28   Завершает вызов без значения
31 Объявляет — UTemplateSequence* FocusedTemplateSequence = Cast<UTemplateSequence>(FocusedSequence);
32 Если (!FocusedTemplateSequence)
34   Завершает вызов без значения
38 Если (UClass* ChosenClass = Cast<UClass>(Object))
40   Если (ChosenClass == FocusedTemplateSequence->BoundActorClass)
42     Завершает вызов без значения
46 Объявляет — UMovieScene* MovieScene = FocusedTemplateSequence->GetMovieScene();
47 Вызывает check(MovieScene != nullptr)
50 Объявляет — FGuid PreviousSpawnableGuid;
51 Если (MovieScene->GetSpawnableCount() > 0)
53   Записывает в PreviousSpawnableGuid значение MovieScene->GetSpawnable(0).GetGuid()
57 Объявляет — FGuid NewSpawnableGuid = Sequencer.MakeNewSpawnable(*Object);
58 Объявляет — FMovieSceneSpawnable* NewSpawnable = MovieScene->FindSpawnable(NewSpawnableGuid);
59 Если (!NewSpawnable)
61   Завершает вызов без значения
65 Объявляет — FProperty* BoundActorClassProperty = FindFProperty<FProperty>(UTemplateSequence::StaticClass(), GET_MEMBER_NAME_CHECKED(UTemplateSequence, BoundActorClass));
66 Вызывает FocusedTemplateSequence->PreEditChange(BoundActorClassProperty)
69 Если (Object->IsA<UClass>())
71   Объявляет — UClass* ChosenClass = StaticCast<UClass*>(Object);
72   Записывает в FocusedTemplateSequence->BoundActorClass значение ChosenClass
74 Иначе
76   Объявляет — const UObject* SpawnableTemplate = NewSpawnable->GetObjectTemplate();
77   Если (ensure(SpawnableTemplate != nullptr))
79     Записывает в FocusedTemplateSequence->BoundActorClass значение SpawnableTemplate->GetClass()
84 Если (PreviousSpawnableGuid.IsValid())
86   Вызывает MovieScene->MoveBindingContents(PreviousSpawnableGuid, NewSpawnableGuid)
88   Если (MovieScene->RemoveSpawnable(PreviousSpawnableGuid))
90     Объявляет — FMovieSceneSpawnRegister& SpawnRegister = Sequencer.GetSpawnRegister();
91     Вызывает SpawnRegister.DestroySpawnedObject(PreviousSpawnableGuid, Sequencer.GetFocusedTemplateID(), Sequencer)
96 Объявляет — FPropertyChangedEvent PropertyEvent(BoundActorClassProperty, EPropertyChangeType::ValueSet);
97 Вызывает FocusedTemplateSequence->PostEditChangeProperty(PropertyEvent)
```

<a id="sym-516979"></a>

## FTemplateSequenceEditorUtil::FTemplateSequenceEditorUtil

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Misc/TemplateSequenceEditorUtil.h, строка 15 · prototype

```
FTemplateSequenceEditorUtil::FTemplateSequenceEditorUtil(UTemplateSequence * InTemplateSequence,ISequencer & InSequencer)
```

[Разбор связанной реализации](symbols-0517.md#sym-516977)

<a id="sym-516980"></a>

## FTemplateSequenceEditorUtil::ChangeActorBinding

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Misc/TemplateSequenceEditorUtil.h, строка 17 · prototype

```
void FTemplateSequenceEditorUtil::ChangeActorBinding(UObject * Object,UActorFactory * ActorFactory=nullptr,bool bSetupDefaults=true)
```

[Разбор связанной реализации](symbols-0517.md#sym-516978)

<a id="sym-516981"></a>

## FTemplateSequenceEditorStyle::FTemplateSequenceEditorStyle

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Styles/TemplateSequenceEditorStyle.cpp, строка 12 · function

```
FTemplateSequenceEditorStyle::FTemplateSequenceEditorStyle()
```

AST · строки 12–36

```
13 Инициализирует — : FSlateStyleSet("TemplateSequenceEditorStyle")
15 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
16 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
17 Объявляет — const FVector2D Icon48x48(48.0f, 48.0f);
18 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
20 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("MovieScene/TemplateSequence/Content"))
23 Вызывает Set("TemplateSequenceEditor.Tabs.Sequencer", new IMAGE_BRUSH("icon_tab_sequencer_16x", Icon16x16))
26 Вызывает Set("ClassThumbnail.TemplateSequence", new IMAGE_BRUSH("TemplateSequence_16x", Icon16x16))
27 Вызывает Set("ClassThumbnail.TemplateSequence", new IMAGE_BRUSH("TemplateSequence_64x", Icon64x64))
30 Вызывает Set("TemplateSequenceEditor.Chain", new IMAGE_BRUSH("Chain_24x", Icon24x24))
31 Вызывает Set("TemplateSequenceEditor.Chain.Small", new IMAGE_BRUSH("Chain_16x", Icon16x16))
32 Вызывает Set("SetViewportPreviewOffset", new IMAGE_BRUSH_SVG("SetViewportPreviewOffset", Icon24x24))
33 Вызывает Set("SetViewportPreviewOffset.Small", new IMAGE_BRUSH_SVG("SetViewportPreviewOffset", Icon16x16))
35 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-516982"></a>

## FTemplateSequenceEditorStyle::~FTemplateSequenceEditorStyle

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Styles/TemplateSequenceEditorStyle.cpp, строка 38 · function

```
FTemplateSequenceEditorStyle::~FTemplateSequenceEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 38–41

```
40 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-516983"></a>

## FTemplateSequenceEditorStyle::Get

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Styles/TemplateSequenceEditorStyle.cpp, строка 43 · function

```
TSharedRef<FTemplateSequenceEditorStyle> FTemplateSequenceEditorStyle::Get()
```

AST · строки 43–50

```
45 Если (!Singleton.IsValid())
47   Записывает в Singleton значение MakeShareable(new FTemplateSequenceEditorStyle)
49 Возвращает Singleton.ToSharedRef()
```

<a id="sym-516984"></a>

## FTemplateSequenceEditorStyle::FTemplateSequenceEditorStyle

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Styles/TemplateSequenceEditorStyle.h, строка 14 · prototype

```
FTemplateSequenceEditorStyle::FTemplateSequenceEditorStyle()
```

[Разбор связанной реализации](symbols-0517.md#sym-516981)

<a id="sym-516985"></a>

## FTemplateSequenceEditorStyle::~FTemplateSequenceEditorStyle

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Styles/TemplateSequenceEditorStyle.h, строка 15 · prototype

```
FTemplateSequenceEditorStyle::~FTemplateSequenceEditorStyle()
```

[Разбор связанной реализации](symbols-0517.md#sym-516982)

<a id="sym-516986"></a>

## FTemplateSequenceEditorStyle::Get

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Styles/TemplateSequenceEditorStyle.h, строка 17 · prototype

```
TSharedRef<FTemplateSequenceEditorStyle> FTemplateSequenceEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0517.md#sym-516983)

<a id="sym-516987"></a>

## UE::MovieScene::FSetInitialTransformValues::ForEachAllocation

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.cpp, строка 34 · function

```
void UE::MovieScene::FSetInitialTransformValues::ForEachAllocation(const FEntityAllocation * Allocation,FReadEntityIDs EntityIDs,TWrite<FIntermediate3DTransform> InitialTransforms) const
```

AST · строки 34–57

```
39 Если (!TransformToSet.IsSet())
41   Завершает вызов без значения
44 Объявляет — const int32 Num = Allocation->Num();
45 Цикл — for (int32 Index = 0; Index < Num; ++Index)
47   Объявляет — FMovieSceneEntityID EntityID = EntityIDs[Index];
48   Если (Entities.Contains(EntityID))
50     Объявляет — FIntermediate3DTransform& InitialTransform = InitialTransforms[Index];
51     Записывает в InitialTransform значение FIntermediate3DTransform( TransformToSet->GetLocation(), TransformToSet->GetRotation().Rotator(), TransformToSet->GetScale3D())
```

<a id="sym-516988"></a>

## UE::MovieScene::FSetInitialTransformToViewport::FSetInitialTransformToViewport

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.cpp, строка 62 · function

```
UE::MovieScene::FSetInitialTransformToViewport::FSetInitialTransformToViewport(const TArray<FMovieSceneEntityID> InEntities)
```

Выполняет присваивание Entities из InEntities. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в Entities значение InEntities
```

<a id="sym-516989"></a>

## UE::MovieScene::FSetInitialTransformToViewport::PreTask

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.cpp, строка 67 · function

```
void UE::MovieScene::FSetInitialTransformToViewport::PreTask()
```

AST · строки 67–86

```
69 Вызывает TransformToSet.Reset()
70 Если (GEditor)
72   Перебор — for (FLevelEditorViewportClient* ViewportClient : GEditor->GetLevelViewportClients())
74     Если (ViewportClient && ViewportClient->IsPerspective() && ViewportClient->GetViewMode() != VMI_Unknown && ViewportClient->AllowsCinematicControl())
79       Вызывает TransformToSet.Emplace(FTransform::Identity)
80       Вызывает TransformToSet->SetLocation(ViewportClient->GetViewLocation())
81       Вызывает TransformToSet->SetRotation(ViewportClient->GetViewRotation().Quaternion())
82       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-516990"></a>

## UE::MovieScene::FSetInitialTransformToOrigin::FSetInitialTransformToOrigin

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.cpp, строка 91 · function

```
UE::MovieScene::FSetInitialTransformToOrigin::FSetInitialTransformToOrigin(const TArray<FMovieSceneEntityID> InEntities)
```

AST · строки 91–95

```
93 Записывает в Entities значение InEntities
94 Записывает в TransformToSet значение FTransform::Identity
```

<a id="sym-516991"></a>

## UTemplateSequenceCameraPreviewSystem::EnableNextFrame

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.cpp, строка 103 · function

```
void UTemplateSequenceCameraPreviewSystem::EnableNextFrame()
```

Выполняет присваивание bEnableNextFrame из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 103–106

```
105 Записывает в bEnableNextFrame значение true
```

<a id="sym-516992"></a>

## UTemplateSequenceCameraPreviewSystem::DisableNextFrame

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.cpp, строка 108 · function

```
void UTemplateSequenceCameraPreviewSystem::DisableNextFrame()
```

Выполняет присваивание bDisableNextFrame из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–111

```
110 Записывает в bDisableNextFrame значение true
```

<a id="sym-516993"></a>

## UTemplateSequenceCameraPreviewSystem::UTemplateSequenceCameraPreviewSystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.cpp, строка 113 · function

```
UTemplateSequenceCameraPreviewSystem::UTemplateSequenceCameraPreviewSystem(const FObjectInitializer & ObjInit)
```

AST · строки 113–119

```
114 Инициализирует — : Super(ObjInit)
116 Объявляет — using namespace UE::MovieScene;
118 Записывает в Phase значение ESystemPhase::Evaluation
```

<a id="sym-516994"></a>

## UTemplateSequenceCameraPreviewSystem::IsRelevantImpl

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.cpp, строка 121 · function

```
bool UTemplateSequenceCameraPreviewSystem::IsRelevantImpl(UMovieSceneEntitySystemLinker * InLinker) const
```

AST · строки 121–124

```
123 Возвращает bEnableNextFrame || bDisableNextFrame
```

<a id="sym-516995"></a>

## UTemplateSequenceCameraPreviewSystem::OnRun

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.cpp, строка 126 · function

```
void UTemplateSequenceCameraPreviewSystem::OnRun(FSystemTaskPrerequisites & InPrerequisites,FSystemSubsequentTasks & Subsequents)
```

AST · строки 126–273

```
128 Объявляет — using namespace UE::MovieScene;
130 Если (!(bEnableNextFrame || bDisableNextFrame))
132   Завершает вызов без значения
135 Объявляет — const FBuiltInComponentTypes* BuiltInComponents = FBuiltInComponentTypes::Get();
136 Объявляет — const FMovieSceneTracksComponentTypes* TrackComponents = FMovieSceneTracksComponentTypes::Get();
138 Объявляет — FInstanceRegistry* InstanceRegistry = Linker->GetInstanceRegistry();
141 Объявляет — TArray<FGuid> CameraBindingIDs;
142 Цикл — for (auto It = InstanceRegistry->GetSparseInstances().CreateConstIterator(); It; ++It)
144   Объявляет — const FSequenceInstance& Instance = (*It);
145   Если (!Instance.IsRootSequence())
147     Переходит к следующей итерации — continue;
150   Объявляет — TSharedRef<FSharedPlaybackState> SharedPlaybackState = Instance.GetSharedPlaybackState();
151   Объявляет — UTemplateSequence* RootSequence = Cast<UTemplateSequence>(SharedPlaybackState->GetRootSequence());
152   Если (!RootSequence)
154     Переходит к следующей итерации — continue;
157   Объявляет — const UObject* RootObjectTemplate = RootSequence->GetRootObjectSpawnableTemplate();
158   Если (!RootObjectTemplate || !RootObjectTemplate->IsA<ACameraActor>())
160     Переходит к следующей итерации — continue;
163   Объявляет — UMovieScene* MovieScene = RootSequence->GetMovieScene();
164   Если (!MovieScene || MovieScene->GetSpawnableCount() == 0)
166     Переходит к следующей итерации — continue;
169   Объявляет — const FMovieSceneSpawnable& FirstSpawnable = MovieScene->GetSpawnable(0);
170   Вызывает CameraBindingIDs.Add(FirstSpawnable.GetGuid())
174 Объявляет — TArray<FMovieSceneEntityID> ParentsOfEntitiesToTag;
176 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->GenericObjectBinding) .FilterAll({ BuiltInComponents->Tags.ImportedEntity }) .Iterate_PerEntity(&Linker->EntityManager, [&CameraBindingIDs, &ParentsOfEntitiesToTag](FMovieSceneEntityID EntityID, FGuid ObjectBindingID) { if (CameraBindingIDs.Contains(ObjectBindingID)) { ParentsOfEntitiesToTag.Add(EntityID); } })
198 Объявляет — TArray<FMovieSceneEntityID> EntitiesToTag;
201 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->ParentEntity) .FilterAll({ TrackComponents->ComponentTransform.PropertyTag, TrackComponents->ComponentTransform.InitialValue }) .FilterNone({ BuiltInComponents->BlendChannelInput }) .Iterate_PerEntity(&Linker->EntityManager, [&ParentsOfEntitiesToTag, &EntitiesToTag]( FMovieSceneEntityID EntityID, FMovieSceneEntityID ParentEntityID) { if (ParentsOfEntitiesToTag.Contains(ParentEntityID)) { EntitiesToTag.Add(EntityID); } })
219 Объявляет — TArray<FMovieSceneBlendChannelID> BlendChannelsToTag;
221 Вызывает FEntityTaskBuilder() .Read(BuiltInComponents->ParentEntity) .Read(BuiltInComponents->BlendChannelInput) .Iterate_PerEntity(&Linker->EntityManager, [&ParentsOfEntitiesToTag, &BlendChannelsToTag]( FMovieSceneEntityID ParentEntityID, FMovieSceneBlendChannelID BlendChannelID) { if (ParentsOfEntitiesToTag.Contains(ParentEntityID)) { BlendChannelsToTag.Add(BlendChannelID); } })
234 Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Read(BuiltInComponents->BlendChannelOutput) .FilterAll({ TrackComponents->ComponentTransform.PropertyTag, TrackComponents->ComponentTransform.InitialValue }) .Iterate_PerEntity(&Linker->EntityManager, [&BlendChannelsToTag, &EntitiesToTag](FMovieSceneEntityID EntityID, FMovieSceneBlendChannelID BlendChannelID) { if (BlendChannelsToTag.Contains(BlendChannelID)) { EntitiesToTag.Add(EntityID); } })
249 Если (bEnableNextFrame)
251   Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Write(TrackComponents->ComponentTransform.InitialValue) .FilterAll({ TrackComponents->ComponentTransform.PropertyTag }) .Dispatch_PerAllocation<FSetInitialTransformToViewport>( &Linker->EntityManager, InPrerequisites, &Subsequents, EntitiesToTag)
258 Иначе
258   Если (bDisableNextFrame)
260     Вызывает FEntityTaskBuilder() .ReadEntityIDs() .Write(TrackComponents->ComponentTransform.InitialValue) .FilterAll({ TrackComponents->ComponentTransform.PropertyTag }) .Dispatch_PerAllocation<FSetInitialTransformToOrigin>( &Linker->EntityManager, InPrerequisites, &Subsequents, EntitiesToTag)
268 Если (!Linker->FindExtension<IInterrogationExtension>())
270   Записывает в bEnableNextFrame значение false
271   Записывает в bDisableNextFrame значение false
```

<a id="sym-516996"></a>

## UTemplateSequenceCameraPreviewSystem::OnRun::__anonb2dc1b090102

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.cpp, строка 182 · function

```
UTemplateSequenceCameraPreviewSystem::OnRun::__anonb2dc1b090102(FMovieSceneEntityID EntityID, FGuid ObjectBindingID)
```

Лямбда AST · строки 182–187

```
181 Захват лямбды — [&CameraBindingIDs, &ParentsOfEntitiesToTag]
183 Если (CameraBindingIDs.Contains(ObjectBindingID))
185   Вызывает ParentsOfEntitiesToTag.Add(EntityID)
```

<a id="sym-516997"></a>

## UTemplateSequenceCameraPreviewSystem::OnRun::__anonb2dc1b090202

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.cpp, строка 211 · function

```
UTemplateSequenceCameraPreviewSystem::OnRun::__anonb2dc1b090202( FMovieSceneEntityID EntityID, FMovieSceneEntityID ParentEntityID)
```

Лямбда AST · строки 211–216

```
209 Захват лямбды — [&ParentsOfEntitiesToTag, &EntitiesToTag]
212 Если (ParentsOfEntitiesToTag.Contains(ParentEntityID))
214   Вызывает EntitiesToTag.Add(EntityID)
```

<a id="sym-516998"></a>

## UTemplateSequenceCameraPreviewSystem::OnRun::__anonb2dc1b090302

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.cpp, строка 227 · function

```
UTemplateSequenceCameraPreviewSystem::OnRun::__anonb2dc1b090302( FMovieSceneEntityID ParentEntityID, FMovieSceneBlendChannelID BlendChannelID)
```

Лямбда AST · строки 227–232

```
225 Захват лямбды — [&ParentsOfEntitiesToTag, &BlendChannelsToTag]
228 Если (ParentsOfEntitiesToTag.Contains(ParentEntityID))
230   Вызывает BlendChannelsToTag.Add(BlendChannelID)
```

<a id="sym-516999"></a>

## UTemplateSequenceCameraPreviewSystem::OnRun::__anonb2dc1b090402

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.cpp, строка 242 · function

```
UTemplateSequenceCameraPreviewSystem::OnRun::__anonb2dc1b090402(FMovieSceneEntityID EntityID, FMovieSceneBlendChannelID BlendChannelID)
```

Лямбда AST · строки 242–247

```
241 Захват лямбды — [&BlendChannelsToTag, &EntitiesToTag]
243 Если (BlendChannelsToTag.Contains(BlendChannelID))
245   Вызывает EntitiesToTag.Add(EntityID)
```

<a id="sym-517000"></a>

## UTemplateSequenceCameraPreviewSystem::UTemplateSequenceCameraPreviewSystem

Plugins/MovieScene/TemplateSequence/Source/TemplateSequenceEditor/Private/Systems/TemplateSequenceCameraPreviewSystem.h, строка 21 · prototype

```
UTemplateSequenceCameraPreviewSystem::UTemplateSequenceCameraPreviewSystem(const FObjectInitializer & ObjInit)
```

[Разбор связанной реализации](symbols-0517.md#sym-516993)

