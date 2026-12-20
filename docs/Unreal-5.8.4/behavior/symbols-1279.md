# Записи 1278001–1279000

[По модулям](README.md) · [Предыдущий том](symbols-1278.md) · [Следующий том](symbols-1280.md)

<a id="sym-1278001"></a>

## FDatasmithVisibilityAnimationElementImpl::GetCurveInterpMode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 131 · function

```
EDatasmithCurveInterpMode FDatasmithVisibilityAnimationElementImpl::GetCurveInterpMode() const
```

AST · строки 131–134

```
133 Возвращает CurveInterpMode
```

<a id="sym-1278002"></a>

## FDatasmithVisibilityAnimationElementImpl::GetFrame

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 136 · function

```
const FDatasmithVisibilityFrameInfo & FDatasmithVisibilityAnimationElementImpl::GetFrame(int32 Index) const
```

Границы Ctags · строки 136–139

```
138 Возвращает Frames.IsValidIndex(Index) ? Frames[Index] : FDatasmithVisibilityFrameInfo::InvalidFrameInfo
```

<a id="sym-1278003"></a>

## FDatasmithVisibilityAnimationElementImpl::RemoveFrame

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 141 · function

```
void FDatasmithVisibilityAnimationElementImpl::RemoveFrame(int32 Index)
```

AST · строки 141–147

```
143 Если (Frames.IsValidIndex(Index))
145   Вызывает Frames.RemoveAt(Index)
```

<a id="sym-1278004"></a>

## FDatasmithVisibilityAnimationElementImpl::SetPropagateToChildren

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 149 · function

```
void FDatasmithVisibilityAnimationElementImpl::SetPropagateToChildren(bool bInPropagate)
```

Выполняет присваивание bPropagate из bInPropagate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 149–152

```
151 Записывает в bPropagate значение bInPropagate
```

<a id="sym-1278005"></a>

## FDatasmithVisibilityAnimationElementImpl::GetPropagateToChildren

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 154 · function

```
bool FDatasmithVisibilityAnimationElementImpl::GetPropagateToChildren() const
```

AST · строки 154–157

```
156 Возвращает bPropagate
```

<a id="sym-1278006"></a>

## FDatasmithSubsequenceAnimationElementImpl::FDatasmithSubsequenceAnimationElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 168 · prototype

```
FDatasmithSubsequenceAnimationElementImpl::FDatasmithSubsequenceAnimationElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1278.md#sym-1277971)

<a id="sym-1278007"></a>

## FDatasmithSubsequenceAnimationElementImpl::GetStartTime

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 170 · function

```
FFrameNumber FDatasmithSubsequenceAnimationElementImpl::GetStartTime() const
```

AST · строки 170–173

```
172 Возвращает StartTime
```

<a id="sym-1278008"></a>

## FDatasmithSubsequenceAnimationElementImpl::SetStartTime

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 175 · function

```
void FDatasmithSubsequenceAnimationElementImpl::SetStartTime(FFrameNumber InStartTime)
```

Выполняет присваивание StartTime из InStartTime. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 175–178

```
177 Записывает в StartTime значение InStartTime
```

<a id="sym-1278009"></a>

## FDatasmithSubsequenceAnimationElementImpl::GetDuration

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 180 · function

```
int32 FDatasmithSubsequenceAnimationElementImpl::GetDuration() const
```

AST · строки 180–183

```
182 Возвращает Duration
```

<a id="sym-1278010"></a>

## FDatasmithSubsequenceAnimationElementImpl::SetDuration

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 185 · function

```
void FDatasmithSubsequenceAnimationElementImpl::SetDuration(int32 InDuration)
```

Выполняет присваивание Duration из InDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 185–188

```
187 Записывает в Duration значение InDuration
```

<a id="sym-1278011"></a>

## FDatasmithSubsequenceAnimationElementImpl::GetTimeScale

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 190 · function

```
float FDatasmithSubsequenceAnimationElementImpl::GetTimeScale() const
```

AST · строки 190–193

```
192 Возвращает TimeScale
```

<a id="sym-1278012"></a>

## FDatasmithSubsequenceAnimationElementImpl::SetTimeScale

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 195 · function

```
void FDatasmithSubsequenceAnimationElementImpl::SetTimeScale(float InTimeScale)
```

Выполняет присваивание TimeScale из InTimeScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 195–198

```
197 Записывает в TimeScale значение InTimeScale
```

<a id="sym-1278013"></a>

## FDatasmithSubsequenceAnimationElementImpl::GetSubsequence

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 200 · function

```
TWeakPtr<IDatasmithLevelSequenceElement> FDatasmithSubsequenceAnimationElementImpl::GetSubsequence() const
```

AST · строки 200–203

```
202 Возвращает Subsequence
```

<a id="sym-1278014"></a>

## FDatasmithSubsequenceAnimationElementImpl::SetSubsequence

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationElementsImpl.h, строка 205 · function

```
void FDatasmithSubsequenceAnimationElementImpl::SetSubsequence(TWeakPtr<IDatasmithLevelSequenceElement> InSubsequence)
```

Выполняет присваивание Subsequence из InSubsequence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–208

```
207 Записывает в Subsequence значение InSubsequence
```

<a id="sym-1278015"></a>

## DatasmithAnimationJsonSerializerImpl::SerializeTransformFrame

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 43 · function

```
TSharedRef<FJsonObject> DatasmithAnimationJsonSerializerImpl::SerializeTransformFrame(const FDatasmithTransformFrameInfo & FrameInfo,FDatasmithTransformFrameInfo & PreviousFrame,const FDatasmithTransformFrameInfo & NextFrame,ETransformChannelComponents EnabledComponents)
```

AST · строки 43–72

```
45 Объявляет — TSharedRef<FJsonObject> Frame = MakeShared<FJsonObject>();
46 Вызывает Frame->SetNumberField(DSANIM_FRAME_NUMBER, FrameInfo.FrameNumber)
49 Если (EnumHasAnyFlags(EnabledComponents, ETransformChannelComponents::X) && (!FMath::IsNearlyEqual(FrameInfo.X, PreviousFrame.X, DOUBLE_KINDA_SMALL_NUMBER) || (NextFrame.IsValid() && !FMath::IsNearlyEqual(FrameInfo.X, NextFrame.X, DOUBLE_KINDA_SMALL_NUMBER))))
53   Вызывает Frame->SetNumberField(DSANIM_TRANSFORM_X, FrameInfo.X)
54   Записывает в PreviousFrame.X значение FrameInfo.X
56 Если (EnumHasAnyFlags(EnabledComponents, ETransformChannelComponents::Y) && (!FMath::IsNearlyEqual(FrameInfo.Y, PreviousFrame.Y, DOUBLE_KINDA_SMALL_NUMBER) || (NextFrame.IsValid() && !FMath::IsNearlyEqual(FrameInfo.Y, NextFrame.Y, DOUBLE_KINDA_SMALL_NUMBER))))
60   Вызывает Frame->SetNumberField(DSANIM_TRANSFORM_Y, FrameInfo.Y)
61   Записывает в PreviousFrame.Y значение FrameInfo.Y
63 Если (EnumHasAnyFlags(EnabledComponents, ETransformChannelComponents::Z) && (!FMath::IsNearlyEqual(FrameInfo.Z, PreviousFrame.Z, DOUBLE_KINDA_SMALL_NUMBER) || (NextFrame.IsValid() && !FMath::IsNearlyEqual(FrameInfo.Z, NextFrame.Z, DOUBLE_KINDA_SMALL_NUMBER))))
67   Вызывает Frame->SetNumberField(DSANIM_TRANSFORM_Z, FrameInfo.Z)
68   Записывает в PreviousFrame.Z значение FrameInfo.Z
71 Возвращает Frame
```

<a id="sym-1278016"></a>

## DatasmithAnimationJsonSerializerImpl::SerializeVisibilityFrame

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 74 · function

```
TSharedRef<FJsonObject> DatasmithAnimationJsonSerializerImpl::SerializeVisibilityFrame(const FDatasmithVisibilityFrameInfo & FrameInfo,FDatasmithVisibilityFrameInfo & PreviousFrame,const FDatasmithVisibilityFrameInfo & NextFrame)
```

AST · строки 74–87

```
76 Объявляет — TSharedRef<FJsonObject> Frame = MakeShared<FJsonObject>();
77 Вызывает Frame->SetNumberField( DSANIM_FRAME_NUMBER, FrameInfo.FrameNumber )
80 Если ( FrameInfo.bVisible != PreviousFrame.bVisible || ( NextFrame.IsValid() && FrameInfo.bVisible != NextFrame.bVisible ) )
82   Вызывает Frame->SetBoolField( DSANIM_VISIBILITY, FrameInfo.bVisible )
83   Записывает в PreviousFrame.bVisible значение FrameInfo.bVisible
86 Возвращает Frame
```

<a id="sym-1278017"></a>

## DatasmithAnimationJsonSerializerImpl::DeserializeTransformFrame

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 89 · function

```
ETransformChannelComponents DatasmithAnimationJsonSerializerImpl::DeserializeTransformFrame(const TSharedRef<FJsonObject> & Frame,FDatasmithTransformFrameInfo & FrameInfo)
```

AST · строки 89–121

```
91 Объявляет — int32 FrameNumber;
92 Если (!Frame->TryGetNumberField(DSANIM_FRAME_NUMBER, FrameNumber))
94   Записывает в FrameInfo значение FDatasmithTransformFrameInfo::InvalidFrameInfo
97 Записывает в FrameInfo.FrameNumber значение FrameNumber
99 Объявляет — ETransformChannelComponents ChannelsWithData = ETransformChannelComponents::None;
101 Объявляет — double Value;
102 Если (Frame->TryGetNumberField(DSANIM_TRANSFORM_X, Value))
104   Обновляет ChannelsWithData операцией |= с ETransformChannelComponents::X
105   Записывает в FrameInfo.X значение Value
108 Если (Frame->TryGetNumberField(DSANIM_TRANSFORM_Y, Value))
110   Обновляет ChannelsWithData операцией |= с ETransformChannelComponents::Y
111   Записывает в FrameInfo.Y значение Value
114 Если (Frame->TryGetNumberField(DSANIM_TRANSFORM_Z, Value))
116   Обновляет ChannelsWithData операцией |= с ETransformChannelComponents::Z
117   Записывает в FrameInfo.Z значение Value
120 Возвращает ChannelsWithData
```

<a id="sym-1278018"></a>

## DatasmithAnimationJsonSerializerImpl::DeserializeVisibilityFrame

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 123 · function

```
bool DatasmithAnimationJsonSerializerImpl::DeserializeVisibilityFrame(const TSharedRef<FJsonObject> & Frame,FDatasmithVisibilityFrameInfo & FrameInfo)
```

AST · строки 123–143

```
125 Объявляет — int32 FrameNumber;
126 Если ( !Frame->TryGetNumberField( DSANIM_FRAME_NUMBER, FrameNumber ) )
128   Записывает в FrameInfo значение FDatasmithVisibilityFrameInfo::InvalidFrameInfo
131 Записывает в FrameInfo.FrameNumber значение FrameNumber
133 Объявляет — bool bHasData = false;
135 Объявляет — bool Value;
136 Если ( Frame->TryGetBoolField( DSANIM_VISIBILITY, Value ) )
138   Записывает в bHasData значение true
139   Записывает в FrameInfo.bVisible значение Value
142 Возвращает bHasData
```

<a id="sym-1278019"></a>

## DatasmithAnimationJsonSerializerImpl::SerializeTransformFrames

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 145 · function

```
TArray<TSharedPtr<FJsonValue>> DatasmithAnimationJsonSerializerImpl::SerializeTransformFrames(TSharedPtr<IDatasmithTransformAnimationElement> AnimationElement,EDatasmithTransformType TransformType,EDatasmithTransformChannels EnabledChannels)
```

AST · строки 145–173

```
147 Объявляет — TArray<TSharedPtr<FJsonValue>> Frames;
148 Объявляет — int32 NumFrames = AnimationElement->GetFramesCount(TransformType);
149 Если (NumFrames > 0)
151   Объявляет — ETransformChannelComponents EnabledComponents = FDatasmithAnimationUtils::GetChannelTypeComponents(EnabledChannels, TransformType);
152   Если (EnabledComponents != ETransformChannelComponents::None)
154     Объявляет — FDatasmithTransformFrameInfo PreviousFrame(MAX_uint32, MAX_flt, MAX_flt, MAX_flt);
155     Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex)
157       Объявляет — const FDatasmithTransformFrameInfo& FrameInfo = AnimationElement->GetFrame(TransformType, FrameIndex);
158       Если (FrameInfo.IsValid())
160         Объявляет — const FDatasmithTransformFrameInfo& NextFrameInfo = FrameIndex < NumFrames - 1 ? AnimationElement->GetFrame(TransformType, FrameIndex + 1) : FDatasmithTransformFrameInfo::InvalidFrameInfo;
161         Объявляет — TSharedRef<FJsonObject> Frame = SerializeTransformFrame(FrameInfo, PreviousFrame, NextFrameInfo, EnabledComponents);
164         Если (Frame->HasField(DSANIM_TRANSFORM_X) || Frame->HasField(DSANIM_TRANSFORM_Y) || Frame->HasField(DSANIM_TRANSFORM_Z))
166           Вызывает Frames.Add(MakeShared<FJsonValueObject>(Frame))
172 Возвращает Frames
```

<a id="sym-1278020"></a>

## DatasmithAnimationJsonSerializerImpl::SerializeVisibilityFrames

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 175 · function

```
TArray<TSharedPtr<FJsonValue>> DatasmithAnimationJsonSerializerImpl::SerializeVisibilityFrames(TSharedPtr<IDatasmithVisibilityAnimationElement> AnimationElement)
```

AST · строки 175–199

```
177 Объявляет — TArray<TSharedPtr<FJsonValue>> Frames;
178 Объявляет — int32 NumFrames = AnimationElement->GetFramesCount();
179 Если ( NumFrames > 0 )
181   Объявляет — FDatasmithVisibilityFrameInfo PreviousFrame( MAX_uint32, false );
182   Цикл — for ( int32 FrameIndex = 0; FrameIndex < NumFrames; ++FrameIndex )
184     Объявляет — const FDatasmithVisibilityFrameInfo& FrameInfo = AnimationElement->GetFrame( FrameIndex );
185     Если ( FrameInfo.IsValid() )
187       Объявляет — const FDatasmithVisibilityFrameInfo& NextFrameInfo = FrameIndex < NumFrames - 1 ? AnimationElement->GetFrame( FrameIndex + 1 ) : FDatasmithVisibilityFrameInfo::InvalidFrameInfo;
188       Объявляет — TSharedRef<FJsonObject> Frame = SerializeVisibilityFrame( FrameInfo, PreviousFrame, NextFrameInfo );
191       Если ( Frame->HasField( DSANIM_VISIBILITY ) )
193         Вызывает Frames.Add( MakeShared<FJsonValueObject>( Frame ) )
198 Возвращает Frames
```

<a id="sym-1278021"></a>

## DatasmithAnimationJsonSerializerImpl::DeserializeTransformFrames

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 201 · function

```
ETransformChannelComponents DatasmithAnimationJsonSerializerImpl::DeserializeTransformFrames(const TSharedRef<IDatasmithTransformAnimationElement> & AnimationElement,EDatasmithTransformType TransformType,const TArray<TSharedPtr<FJsonValue>> & Frames)
```

AST · строки 201–216

```
203 Объявляет — ETransformChannelComponents ChannelsWithData = ETransformChannelComponents::None;
204 Объявляет — FDatasmithTransformFrameInfo FrameInfo(FDatasmithTransformFrameInfo::InvalidFrameInfo);
206 Перебор — for (const TSharedPtr<FJsonValue>& Frame : Frames)
208   Объявляет — ETransformChannelComponents ChannelsWidthDataInFrame = DeserializeTransformFrame(Frame->AsObject().ToSharedRef(), FrameInfo);
209   Если (FrameInfo.IsValid())
211     Вызывает AnimationElement->AddFrame(TransformType, FrameInfo)
212     Обновляет ChannelsWithData операцией |= с ChannelsWidthDataInFrame
215 Возвращает ChannelsWithData
```

<a id="sym-1278022"></a>

## DatasmithAnimationJsonSerializerImpl::DeserializeVisibilityFrames

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 218 · function

```
bool DatasmithAnimationJsonSerializerImpl::DeserializeVisibilityFrames(const TSharedRef<IDatasmithVisibilityAnimationElement> & AnimationElement,const TArray<TSharedPtr<FJsonValue>> & Frames)
```

AST · строки 218–233

```
220 Объявляет — FDatasmithVisibilityFrameInfo FrameInfo( FDatasmithVisibilityFrameInfo::InvalidFrameInfo );
222 Объявляет — bool bHasData = false;
223 Перебор — for ( const TSharedPtr<FJsonValue>& Frame : Frames )
225   Объявляет — bool bFrameHasData = DeserializeVisibilityFrame( Frame->AsObject().ToSharedRef(), FrameInfo );
226   Если ( FrameInfo.IsValid() )
228     Вызывает AnimationElement->AddFrame( FrameInfo )
229     Обновляет bHasData операцией |= с bFrameHasData
232 Возвращает bHasData
```

<a id="sym-1278023"></a>

## DatasmithAnimationJsonSerializerImpl::SerializeAnimation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 235 · function

```
TSharedRef<FJsonObject> DatasmithAnimationJsonSerializerImpl::SerializeAnimation(const TSharedRef<IDatasmithBaseAnimationElement> & AnimationElement)
```

AST · строки 235–282

```
237 Объявляет — TSharedRef<FJsonObject> Animation = MakeShared<FJsonObject>();
238 Объявляет — FString ActorName = AnimationElement->GetName();
239 Вызывает Animation->SetStringField(DSANIM_ACTORNAME, ActorName)
241 Если (AnimationElement->IsSubType(EDatasmithElementAnimationSubType::TransformAnimation))
243   Вызывает Animation->SetStringField(DSANIM_ANIMTYPE, DSANIM_ANIMTYPE_TRANSFORM)
245   Объявляет — const TSharedRef< IDatasmithTransformAnimationElement > TransformAnimation = StaticCastSharedRef<IDatasmithTransformAnimationElement>(AnimationElement);
246   Объявляет — EDatasmithTransformChannels EnabledChannels = TransformAnimation->GetEnabledTransformChannels();
248   Объявляет — TArray<TSharedPtr<FJsonValue>> Frames = SerializeTransformFrames(TransformAnimation, EDatasmithTransformType::Translation, EnabledChannels);
249   Если (Frames.Num() > 0)
251     Вызывает Animation->SetArrayField(DSANIM_TRANSLATION, Frames)
254   Записывает в Frames значение SerializeTransformFrames(TransformAnimation, EDatasmithTransformType::Rotation, EnabledChannels)
255   Если (Frames.Num() > 0)
257     Вызывает Animation->SetArrayField(DSANIM_ROTATION, Frames)
260   Записывает в Frames значение SerializeTransformFrames(TransformAnimation, EDatasmithTransformType::Scale, EnabledChannels)
261   Если (Frames.Num() > 0)
263     Вызывает Animation->SetArrayField(DSANIM_SCALE, Frames)
266 Иначе
266   Если ( AnimationElement->IsSubType( EDatasmithElementAnimationSubType::VisibilityAnimation ) )
268     Вызывает Animation->SetStringField( DSANIM_ANIMTYPE, DSANIM_ANIMTYPE_VISIBILITY )
270     Объявляет — const TSharedRef< IDatasmithVisibilityAnimationElement > Element = StaticCastSharedRef<IDatasmithVisibilityAnimationElement>( AnimationElement );
272     Объявляет — TArray<TSharedPtr<FJsonValue>> Frames = SerializeVisibilityFrames( Element );
273     Если ( Frames.Num() > 0 )
275       Вызывает Animation->SetArrayField( DSANIM_VISIBILITY, Frames )
278     Вызывает Animation->SetBoolField( DSANIM_PROPAGATE, Element->GetPropagateToChildren() )
281 Возвращает Animation
```

<a id="sym-1278024"></a>

## DatasmithAnimationJsonSerializerImpl::DeserializeAnimation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 284 · function

```
bool DatasmithAnimationJsonSerializerImpl::DeserializeAnimation(const TSharedRef<IDatasmithLevelSequenceElement> & LevelSequence,const TSharedPtr<FJsonObject> & Animation)
```

AST · строки 284–358

```
286 Объявляет — FString AnimType;
287 Если (!Animation->TryGetStringField(DSANIM_ANIMTYPE, AnimType))
289   Возвращает false
292 Объявляет — FString ActorName;
293 Если (!Animation->TryGetStringField(DSANIM_ACTORNAME, ActorName))
295   Возвращает false
298 Если (AnimType == DSANIM_ANIMTYPE_TRANSFORM)
300   Объявляет — EDatasmithTransformChannels TransformChannels = EDatasmithTransformChannels::None;
302   Объявляет — const TSharedRef< IDatasmithTransformAnimationElement > TransformAnimation = FDatasmithSceneFactory::CreateTransformAnimation(*ActorName);
303   Объявляет — ETransformChannelComponents Components = ETransformChannelComponents::None;
305   Объявляет — const TArray<TSharedPtr<FJsonValue>>* Frames;
306   Если (Animation->TryGetArrayField(DSANIM_TRANSLATION, Frames))
308     Записывает в Components значение DeserializeTransformFrames(TransformAnimation, EDatasmithTransformType::Translation, *Frames)
309     Обновляет TransformChannels операцией |= с FDatasmithAnimationUtils::SetChannelTypeComponents(Components, EDatasmithTransformType::Translation)
312   Если (Animation->TryGetArrayField(DSANIM_ROTATION, Frames))
314     Записывает в Components значение DeserializeTransformFrames(TransformAnimation, EDatasmithTransformType::Rotation, *Frames)
315     Обновляет TransformChannels операцией |= с FDatasmithAnimationUtils::SetChannelTypeComponents(Components, EDatasmithTransformType::Rotation)
318   Если (Animation->TryGetArrayField(DSANIM_SCALE, Frames))
320     Записывает в Components значение DeserializeTransformFrames(TransformAnimation, EDatasmithTransformType::Scale, *Frames)
321     Обновляет TransformChannels операцией |= с FDatasmithAnimationUtils::SetChannelTypeComponents(Components, EDatasmithTransformType::Scale)
324   Если (TransformChannels != EDatasmithTransformChannels::None)
326     Вызывает TransformAnimation->SetEnabledTransformChannels(TransformChannels)
327     Вызывает LevelSequence->AddAnimation(TransformAnimation)
330   Возвращает TransformChannels != EDatasmithTransformChannels::None
332 Иначе
332   Если ( AnimType == DSANIM_ANIMTYPE_VISIBILITY )
334     Объявляет — bool bHasData = false;
335     Объявляет — const TSharedRef< IDatasmithVisibilityAnimationElement > Element = FDatasmithSceneFactory::CreateVisibilityAnimation( *ActorName );
337     Объявляет — const TArray<TSharedPtr<FJsonValue>>* Frames;
338     Если ( Animation->TryGetArrayField( DSANIM_VISIBILITY, Frames ) )
340       Записывает в bHasData значение DeserializeVisibilityFrames( Element, *Frames )
343     Объявляет — bool bPropagate = false;
344     Если ( Animation->TryGetBoolField( DSANIM_PROPAGATE, bPropagate ) )
346       Вызывает Element->SetPropagateToChildren( bPropagate )
349     Если ( bHasData )
351       Вызывает LevelSequence->AddAnimation( Element )
354     Возвращает bHasData
357 Возвращает false
```

<a id="sym-1278025"></a>

## DatasmithAnimationJsonSerializerImpl::SerializeLevelSequence

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 360 · function

```
bool DatasmithAnimationJsonSerializerImpl::SerializeLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> & LevelSequence,const TCHAR * FilePath,bool bDebugFormat)
```

AST · строки 360–405

```
362 Объявляет — TSharedRef<FJsonObject> DatasmithAnimation = MakeShareable(new FJsonObject);
365 Вызывает DatasmithAnimation->SetStringField(DSANIM_VERSION, DSANIM_VERSION_NUMBER)
366 Вызывает DatasmithAnimation->SetNumberField(DSANIM_FRAMERATE, LevelSequence->GetFrameRate())
369 Объявляет — TArray<TSharedPtr<FJsonValue>> Animations;
370 Объявляет — int32 NumAnims = LevelSequence->GetAnimationsCount();
371 Цикл — for (int32 AnimIndex = 0; AnimIndex < NumAnims; ++AnimIndex)
373   Объявляет — const TSharedPtr<IDatasmithBaseAnimationElement>& AnimationElement = LevelSequence->GetAnimation(AnimIndex);
374   Если (AnimationElement.IsValid())
376     Объявляет — TSharedRef<FJsonObject> Animation = SerializeAnimation(AnimationElement.ToSharedRef());
378     Вызывает Animations.Add(MakeShareable(new FJsonValueObject(Animation)))
382 Вызывает DatasmithAnimation->SetArrayField(DSANIM_ANIMATIONS, Animations)
384 Объявляет — bool bSuccess = false;
385 Объявляет — FString JsonString;
386 Если (bDebugFormat)
389   Объявляет — auto Writer = TJsonWriterFactory<>::Create(&JsonString);
390   Записывает в bSuccess значение FJsonSerializer::Serialize(DatasmithAnimation, Writer)
392 Иначе
395   Объявляет — auto Writer = TJsonWriterFactory<TCHAR, TCondensedJsonPrintPolicy<TCHAR>>::Create(&JsonString);
396   Записывает в bSuccess значение FJsonSerializer::Serialize(DatasmithAnimation, Writer)
399 Если (bSuccess)
402   Записывает в bSuccess значение FFileHelper::SaveStringToFile(JsonString, FilePath, FFileHelper::EEncodingOptions::ForceUTF8WithoutBOM)
404 Возвращает bSuccess
```

<a id="sym-1278026"></a>

## DatasmithAnimationJsonSerializerImpl::DeserializeLevelSequence

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 407 · function

```
bool DatasmithAnimationJsonSerializerImpl::DeserializeLevelSequence(const TSharedRef<IDatasmithLevelSequenceElement> & LevelSequence,const TCHAR * FilePath)
```

AST · строки 407–445

```
409 Объявляет — FString JSonString;
410 Если (!FFileHelper::LoadFileToString(JSonString, FilePath))
412   Возвращает false
415 Объявляет — auto Reader = TJsonReaderFactory<>::Create(JSonString);
416 Объявляет — TSharedPtr<FJsonObject> JsonLevelSequence = MakeShared<FJsonObject>();
417 Если (!FJsonSerializer::Deserialize(Reader, JsonLevelSequence))
419   Возвращает false
423 Объявляет — FString Version;
424 Если (!JsonLevelSequence->TryGetStringField(DSANIM_VERSION, Version))
426   Возвращает false
429 Объявляет — double FrameRate = 0.f;
430 Если (JsonLevelSequence->TryGetNumberField(DSANIM_FRAMERATE, FrameRate))
432   Вызывает LevelSequence->SetFrameRate(FrameRate)
435 Объявляет — const TArray<TSharedPtr<FJsonValue>>* Animations;
436 Если (JsonLevelSequence->TryGetArrayField(DSANIM_ANIMATIONS, Animations))
438   Перебор — for (TSharedPtr<FJsonValue> JsonAnimation : *Animations)
440     Вызывает DeserializeAnimation(LevelSequence, JsonAnimation->AsObject())
444 Возвращает LevelSequence->GetAnimationsCount() > 0
```

<a id="sym-1278027"></a>

## FDatasmithAnimationSerializer::Serialize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 448 · function

```
bool FDatasmithAnimationSerializer::Serialize(const TSharedRef<IDatasmithLevelSequenceElement> & LevelSequence,const TCHAR * FilePath,bool bDebugFormat)
```

AST · строки 448–452

```
450 Объявляет — FDatasmithLocaleScope LocaleScope;
451 Возвращает DatasmithAnimationJsonSerializerImpl::SerializeLevelSequence(LevelSequence, FilePath, bDebugFormat)
```

<a id="sym-1278028"></a>

## FDatasmithAnimationSerializer::Deserialize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithAnimationSerializer.cpp, строка 454 · function

```
bool FDatasmithAnimationSerializer::Deserialize(const TSharedRef<IDatasmithLevelSequenceElement> & LevelSequence,const TCHAR * FilePath)
```

AST · строки 454–458

```
456 Объявляет — FDatasmithLocaleScope LocaleScope;
457 Возвращает DatasmithAnimationJsonSerializerImpl::DeserializeLevelSequence(LevelSequence, FilePath)
```

<a id="sym-1278029"></a>

## FDatasmithClothSerializationVersion::FDatasmithClothSerializationVersion

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithCloth.cpp, строка 26 · prototype

```
FDatasmithClothSerializationVersion::FDatasmithClothSerializationVersion()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1278030"></a>

## operator <<

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithCloth.cpp, строка 38 · function

```
FArchive & operator <<(FArchive & Ar,FParameterData & ParameterData)
```

Границы Ctags · строки 38–50

```
40 Вызывает Ar.UsingCustomVersion(FDatasmithClothSerializationVersion::GUID)
42 Операция — static_assert(TVariantSize_V<decltype(ParameterData.Data)> == 2, "Serialization code not synced with structure");
43 Операция — static_assert(decltype(ParameterData.Data)::IndexOfType<TArray<float>>() == 0, "Serialization relies on this specific order");
44 Операция — static_assert(decltype(ParameterData.Data)::IndexOfType<TArray<double>>() == 1, "Serialization relies on this specific order");
46 Операция — Ar << ParameterData.Target
47 Операция — Ar << ParameterData.Data
49 Возвращает Ar
```

<a id="sym-1278031"></a>

## operator <<

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithCloth.cpp, строка 53 · function

```
FArchive & operator <<(FArchive & Ar,FDatasmithClothPattern & Pattern)
```

Границы Ctags · строки 53–68

```
55 Вызывает Ar.UsingCustomVersion(FDatasmithClothSerializationVersion::GUID)
56 Объявляет — const int32 ClothSerialVersion = Ar.CustomVer(FDatasmithClothSerializationVersion::GUID);
58 Операция — Ar << Pattern.SimPosition
59 Операция — Ar << Pattern.SimRestPosition
60 Операция — Ar << Pattern.SimTriangleIndices
62 Если (ClothSerialVersion >= EDCSV_WithPatternParameters)
64   Операция — Ar << Pattern.Parameters
67 Возвращает Ar
```

<a id="sym-1278032"></a>

## operator <<

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithCloth.cpp, строка 71 · function

```
FArchive & operator <<(FArchive & Ar,FDatasmithClothSewingInfo & Sewing)
```

Границы Ctags · строки 71–81

```
73 Вызывает Ar.UsingCustomVersion(FDatasmithClothSerializationVersion::GUID)
75 Операция — Ar << Sewing.Seam0MeshIndices
76 Операция — Ar << Sewing.Seam1MeshIndices
77 Операция — Ar << Sewing.Seam0PanelIndex
78 Операция — Ar << Sewing.Seam1PanelIndex
80 Возвращает Ar
```

<a id="sym-1278033"></a>

## operator <<

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithCloth.cpp, строка 84 · function

```
FArchive & operator <<(FArchive & Ar,FDatasmithClothPresetProperty & Property)
```

Границы Ctags · строки 84–92

```
86 Вызывает Ar.UsingCustomVersion(FDatasmithClothSerializationVersion::GUID)
88 Операция — Ar << Property.Name
89 Операция — Ar << Property.Value
91 Возвращает Ar
```

<a id="sym-1278034"></a>

## operator <<

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithCloth.cpp, строка 95 · function

```
FArchive & operator <<(FArchive & Ar,FDatasmithClothPresetPropertySet & PropertySet)
```

Границы Ctags · строки 95–103

```
97 Вызывает Ar.UsingCustomVersion(FDatasmithClothSerializationVersion::GUID)
99 Операция — Ar << PropertySet.SetName
100 Операция — Ar << PropertySet.Properties
102 Возвращает Ar
```

<a id="sym-1278035"></a>

## operator <<

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithCloth.cpp, строка 106 · function

```
FArchive & operator <<(FArchive & Ar,FDatasmithCloth & Cloth)
```

Границы Ctags · строки 106–120

```
108 Вызывает Ar.UsingCustomVersion(FDatasmithClothSerializationVersion::GUID)
109 Объявляет — const int32 ClothSerialVersion = Ar.CustomVer(FDatasmithClothSerializationVersion::GUID);
111 Операция — Ar << Cloth.Patterns
112 Операция — Ar << Cloth.PropertySets
114 Если (ClothSerialVersion >= EDCSV_WithSewingInfo)
116   Операция — Ar << Cloth.Sewing
119 Возвращает Ar
```

<a id="sym-1278036"></a>

## IMPLEMENT_MODULE

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithCore.cpp, строка 13 · prototype

```
IMPLEMENT_MODULE(FDatasmithCoreModule,DatasmithCore)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1278037"></a>

## FDatasmithLocaleScope::FDatasmithLocaleScope

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithLocaleScope.cpp, строка 10 · function

```
FDatasmithLocaleScope::FDatasmithLocaleScope(const TCHAR * InScopedLocale)
```

AST · строки 10–17

```
12 Если (const char* saved = std::setlocale(LC_ALL, nullptr))
14   Записывает в SavedLocale значение ANSI_TO_TCHAR(saved)
16 Записывает в ScopedLocale значение ANSI_TO_TCHAR(std::setlocale(LC_ALL, TCHAR_TO_ANSI(InScopedLocale)))
```

<a id="sym-1278038"></a>

## FDatasmithLocaleScope::~FDatasmithLocaleScope

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithLocaleScope.cpp, строка 19 · function

```
FDatasmithLocaleScope::~FDatasmithLocaleScope()
```

AST · строки 19–22

```
21 Вызывает std::setlocale(LC_ALL, TCHAR_TO_ANSI(*SavedLocale))
```

<a id="sym-1278039"></a>

## FDatasmithLocaleScope::FDatasmithLocaleScope

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithLocaleScope.h, строка 14 · prototype

```
FDatasmithLocaleScope::FDatasmithLocaleScope(const TCHAR * InScopedLocale=TEXT ("C"))
```

[Разбор связанной реализации](symbols-1279.md#sym-1278037)

Комментарий исходника

```
Set a custom locale within this object scope
```

<a id="sym-1278040"></a>

## FDatasmithLocaleScope::~FDatasmithLocaleScope

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithLocaleScope.h, строка 17 · prototype

```
FDatasmithLocaleScope::~FDatasmithLocaleScope()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278038)

Комментарий исходника

```
restore the captured Locale
```

<a id="sym-1278041"></a>

## FDatasmithExpressionInputImpl::FDatasmithExpressionInputImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 6 · function

```
FDatasmithExpressionInputImpl::FDatasmithExpressionInputImpl(const TCHAR * InInputName)
```

AST · строки 6–14

```
7 Инициализирует — : FDatasmithElementImpl< IDatasmithExpressionInput >( InInputName, EDatasmithElementType::MaterialExpressionInput ) , Expression() , OutputIndex( 0 )
11 Вызывает RegisterReferenceProxy( Expression, "Expression" )
13 Вызывает Store.RegisterParameter( OutputIndex, "OutputIndex" )
```

<a id="sym-1278042"></a>

## FDatasmithExpressionInputImpl::SetExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 16 · function

```
void FDatasmithExpressionInputImpl::SetExpression(IDatasmithMaterialExpression * InExpression)
```

AST · строки 16–60

```
18 Если ( InExpression )
20   Выбор ветви — switch ( InExpression->GetExpressionType() )
22     Ветка EDatasmithMaterialExpressionType::ConstantBool
23       Записывает в Expression.Edit() значение static_cast<FDatasmithMaterialExpressionBoolImpl*>(InExpression)->AsShared()
24       Выходит из ближайшего цикла или switch — break;
25     Ветка EDatasmithMaterialExpressionType::ConstantColor
26       Записывает в Expression.Edit() значение static_cast<FDatasmithMaterialExpressionColorImpl*>(InExpression)->AsShared()
27       Выходит из ближайшего цикла или switch — break;
28     Ветка EDatasmithMaterialExpressionType::ConstantScalar
29       Записывает в Expression.Edit() значение static_cast<FDatasmithMaterialExpressionScalarImpl*>(InExpression)->AsShared()
30       Выходит из ближайшего цикла или switch — break;
31     Ветка EDatasmithMaterialExpressionType::FlattenNormal
32       Записывает в Expression.Edit() значение static_cast<FDatasmithMaterialExpressionFlattenNormalImpl*>(InExpression)->AsShared()
33       Выходит из ближайшего цикла или switch — break;
34     Ветка EDatasmithMaterialExpressionType::FunctionCall
35       Записывает в Expression.Edit() значение static_cast<FDatasmithMaterialExpressionFunctionCallImpl*>(InExpression)->AsShared()
36       Выходит из ближайшего цикла или switch — break;
37     Ветка EDatasmithMaterialExpressionType::Generic
38       Записывает в Expression.Edit() значение static_cast<FDatasmithMaterialExpressionGenericImpl*>(InExpression)->AsShared()
39       Выходит из ближайшего цикла или switch — break;
40     Ветка EDatasmithMaterialExpressionType::Texture
41       Записывает в Expression.Edit() значение static_cast<FDatasmithMaterialExpressionTextureImpl*>(InExpression)->AsShared()
42       Выходит из ближайшего цикла или switch — break;
43     Ветка EDatasmithMaterialExpressionType::TextureCoordinate
44       Записывает в Expression.Edit() значение static_cast<FDatasmithMaterialExpressionTextureCoordinateImpl*>(InExpression)->AsShared()
45       Выходит из ближайшего цикла или switch — break;
46     Ветка EDatasmithMaterialExpressionType::Custom
47       Записывает в Expression.Edit() значение static_cast<FDatasmithMaterialExpressionCustomImpl*>(InExpression)->AsShared()
48       Выходит из ближайшего цикла или switch — break;
49     Ветка EDatasmithMaterialExpressionType::None
50     Ветка default
51       Вызывает check( false )
52       Выходит из ближайшего цикла или switch — break;
55 Иначе
57   Записывает в Expression.Edit() значение nullptr
58   Записывает в OutputIndex значение 0
```

<a id="sym-1278043"></a>

## FDatasmithExpressionInputImpl::CustomSerialize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 62 · function

```
void FDatasmithExpressionInputImpl::CustomSerialize(DirectLink::FSnapshotProxy & Ar)
```

AST · строки 62–75

```
65 Если (Ar.IsSaving())
71   Объявляет — const EDatasmithMaterialExpressionType ExpressionTypeEnum = Expression.View().IsValid() ? Expression.View()->GetExpressionType() : EDatasmithMaterialExpressionType::None;
72   Объявляет — int32 ExpressionType = int32(ExpressionTypeEnum);
73   Вызывает Ar.TagSerialize("ExpressionType", ExpressionType)
```

<a id="sym-1278044"></a>

## FDatasmithMaterialExpressionBoolImpl::FDatasmithMaterialExpressionBoolImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 78 · function

```
FDatasmithMaterialExpressionBoolImpl::FDatasmithMaterialExpressionBoolImpl()
```

AST · строки 78–84

```
79 Инициализирует — : FDatasmithExpressionParameterImpl( EDatasmithMaterialExpressionType::ConstantBool )
81 Вызывает Store.RegisterParameter( bValue, "bValue" )
83 Вызывает Outputs.Add( MakeShared< FDatasmithExpressionOutputImpl >( TEXT( "Out" ) ) )
```

<a id="sym-1278045"></a>

## FDatasmithMaterialExpressionColorImpl::FDatasmithMaterialExpressionColorImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 86 · function

```
FDatasmithMaterialExpressionColorImpl::FDatasmithMaterialExpressionColorImpl()
```

AST · строки 86–96

```
87 Инициализирует — : FDatasmithExpressionParameterImpl( EDatasmithMaterialExpressionType::ConstantColor )
89 Вызывает Store.RegisterParameter( LinearColor, "LinearColor" )
91 Вызывает Outputs.Add( MakeShared< FDatasmithExpressionOutputImpl >( TEXT( "RGB" ) ) )
92 Вызывает Outputs.Add( MakeShared< FDatasmithExpressionOutputImpl >( TEXT( "R" ) ) )
93 Вызывает Outputs.Add( MakeShared< FDatasmithExpressionOutputImpl >( TEXT( "G" ) ) )
94 Вызывает Outputs.Add( MakeShared< FDatasmithExpressionOutputImpl >( TEXT( "B" ) ) )
95 Вызывает Outputs.Add( MakeShared< FDatasmithExpressionOutputImpl >( TEXT( "A" ) ) )
```

<a id="sym-1278046"></a>

## FDatasmithMaterialExpressionScalarImpl::FDatasmithMaterialExpressionScalarImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 98 · function

```
FDatasmithMaterialExpressionScalarImpl::FDatasmithMaterialExpressionScalarImpl()
```

AST · строки 98–104

```
99 Инициализирует — : FDatasmithExpressionParameterImpl( EDatasmithMaterialExpressionType::ConstantScalar )
101 Вызывает Store.RegisterParameter( Scalar, "Scalar" )
103 Вызывает Outputs.Add( MakeShared< FDatasmithExpressionOutputImpl >( TEXT( "Out" ) ) )
```

<a id="sym-1278047"></a>

## FDatasmithMaterialExpressionTextureImpl::FDatasmithMaterialExpressionTextureImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 106 · function

```
FDatasmithMaterialExpressionTextureImpl::FDatasmithMaterialExpressionTextureImpl()
```

AST · строки 106–118

```
107 Инициализирует — : FDatasmithExpressionParameterImpl( EDatasmithMaterialExpressionType::Texture ) , TextureCoordinate( MakeShared< FDatasmithExpressionInputImpl >( TEXT("Coordinates") ) )
110 Вызывает Store.RegisterParameter( TexturePathName, "TexturePathName" )
111 Вызывает RegisterReferenceProxy( TextureCoordinate, "TextureCoordinate" )
113 Вызывает Outputs.Add( MakeShared< FDatasmithExpressionOutputImpl >( TEXT( "RGB" ) ) )
114 Вызывает Outputs.Add( MakeShared< FDatasmithExpressionOutputImpl >( TEXT( "R" ) ) )
115 Вызывает Outputs.Add( MakeShared< FDatasmithExpressionOutputImpl >( TEXT( "G" ) ) )
116 Вызывает Outputs.Add( MakeShared< FDatasmithExpressionOutputImpl >( TEXT( "B" ) ) )
117 Вызывает Outputs.Add( MakeShared< FDatasmithExpressionOutputImpl >( TEXT( "A" ) ) )
```

<a id="sym-1278048"></a>

## FDatasmithMaterialExpressionTextureCoordinateImpl::FDatasmithMaterialExpressionTextureCoordinateImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 120 · function

```
FDatasmithMaterialExpressionTextureCoordinateImpl::FDatasmithMaterialExpressionTextureCoordinateImpl()
```

AST · строки 120–129

```
121 Инициализирует — : FDatasmithMaterialExpressionImpl( EDatasmithMaterialExpressionType::TextureCoordinate ) , CoordinateIndex( 0 ) , UTiling( 1.f ) , VTiling( 1.f )
126 Вызывает Store.RegisterParameter( CoordinateIndex, "CoordinateIndex" )
127 Вызывает Store.RegisterParameter( UTiling, "UTiling" )
128 Вызывает Store.RegisterParameter( VTiling, "VTiling" )
```

<a id="sym-1278049"></a>

## FDatasmithMaterialExpressionFlattenNormalImpl::FDatasmithMaterialExpressionFlattenNormalImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 131 · function

```
FDatasmithMaterialExpressionFlattenNormalImpl::FDatasmithMaterialExpressionFlattenNormalImpl()
```

AST · строки 131–140

```
132 Инициализирует — : FDatasmithMaterialExpressionImpl( EDatasmithMaterialExpressionType::FlattenNormal ) , Normal( MakeShared< FDatasmithExpressionInputImpl >( TEXT("Normal") ) ) , Flatness( MakeShared< FDatasmithExpressionInputImpl >( TEXT("Flatness") ) )
136 Вызывает RegisterReferenceProxy( Normal, "Normal" )
137 Вызывает RegisterReferenceProxy( Flatness, "Flatness" )
139 Вызывает Outputs.Add( MakeShared<FDatasmithExpressionOutputImpl>( TEXT( "RGB" ) ) )
```

<a id="sym-1278050"></a>

## FDatasmithMaterialExpressionGenericImpl::GetProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 144 · function

```
const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMaterialExpressionGenericImpl::GetProperty(int32 InIndex) const
```

Границы Ctags · строки 144–152

```
146 Если ( Properties.IsValidIndex( InIndex ) )
148   Возвращает Properties[InIndex]
151 Возвращает NullPropertyPtr
```

<a id="sym-1278051"></a>

## FDatasmithMaterialExpressionGenericImpl::GetProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 154 · function

```
TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMaterialExpressionGenericImpl::GetProperty(int32 InIndex)
```

Границы Ctags · строки 154–162

```
156 Если ( Properties.IsValidIndex( InIndex ) )
158   Возвращает Properties[InIndex]
161 Возвращает NullPropertyPtr
```

<a id="sym-1278052"></a>

## FDatasmithMaterialExpressionGenericImpl::GetPropertyByName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 164 · function

```
const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMaterialExpressionGenericImpl::GetPropertyByName(const TCHAR * InName) const
```

Границы Ctags · строки 164–172

```
166 Объявляет — const TSharedPtr< IDatasmithKeyValueProperty >* FindResult = Properties.View().FindByPredicate( [&InName]( const TSharedPtr<IDatasmithKeyValueProperty>& CurrentKeyValue ) { return FCString::Strcmp( CurrentKeyValue->GetName(), InName ) == 0; });
171 Возвращает FindResult ? *FindResult : NullPropertyPtr
```

<a id="sym-1278053"></a>

## FDatasmithMaterialExpressionGenericImpl::GetPropertyByName::__anon9234d4b50102

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 167 · function

```
FDatasmithMaterialExpressionGenericImpl::GetPropertyByName::__anon9234d4b50102( const TSharedPtr<IDatasmithKeyValueProperty>& CurrentKeyValue )
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [&InName]
168 Возвращает FCString::Strcmp( CurrentKeyValue->GetName(), InName ) == 0
```

<a id="sym-1278054"></a>

## FDatasmithMaterialExpressionGenericImpl::GetPropertyByName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 174 · function

```
TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMaterialExpressionGenericImpl::GetPropertyByName(const TCHAR * InName)
```

Границы Ctags · строки 174–182

```
176 Объявляет — TSharedPtr< IDatasmithKeyValueProperty >* FindResult = Properties.Edit().FindByPredicate( [&InName]( const TSharedPtr<IDatasmithKeyValueProperty>& CurrentKeyValue ) { return FCString::Strcmp( CurrentKeyValue->GetName(), InName ) == 0; } );
181 Возвращает FindResult ? *FindResult : NullPropertyPtr
```

<a id="sym-1278055"></a>

## FDatasmithMaterialExpressionGenericImpl::GetPropertyByName::__anon9234d4b50202

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 177 · function

```
FDatasmithMaterialExpressionGenericImpl::GetPropertyByName::__anon9234d4b50202( const TSharedPtr<IDatasmithKeyValueProperty>& CurrentKeyValue )
```

Лямбда AST · строки 177–179

```
176 Захват лямбды — [&InName]
178 Возвращает FCString::Strcmp( CurrentKeyValue->GetName(), InName ) == 0
```

<a id="sym-1278056"></a>

## FDatasmithMaterialExpressionGenericImpl::AddProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 184 · function

```
void FDatasmithMaterialExpressionGenericImpl::AddProperty(const TSharedPtr<IDatasmithKeyValueProperty> & InProperty)
```

AST · строки 184–190

```
186 Если ( !GetPropertyByName( InProperty->GetName() ) )
188   Вызывает Properties.Add( InProperty )
```

<a id="sym-1278057"></a>

## FDatasmithUEPbrMaterialElementImpl::FDatasmithUEPbrMaterialElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 192 · function

```
FDatasmithUEPbrMaterialElementImpl::FDatasmithUEPbrMaterialElementImpl(const TCHAR * InName)
```

AST · строки 192–243

```
193 Инициализирует — : FDatasmithBaseMaterialElementImpl( InName, EDatasmithElementType::UEPbrMaterial ) , BaseColor( MakeShared< FDatasmithExpressionInputImpl >( TEXT("BaseColor") ) ) , Metallic( MakeShared< FDatasmithExpressionInputImpl >( TEXT("Metallic") ) ) , Specular( MakeShared< FDatasmithExpressionInputImpl >( TEXT("Specular") ) ) , Roughness( MakeShared< FDatasmithExpressionInputImpl >( TEXT("Roughness") ) ) , EmissiveColor( MakeShared< FDatasmithExpressionInputImpl >( TEXT("EmissiveColor") ) ) , Opacity( MakeShared< FDatasmithExpressionInputImpl >( TEXT("Opacity") ) ) , Normal( MakeShared< FDatasmithExpressionInputImpl >( TEXT("Normal") ) ) , WorldDisplacement( MakeShared< FDatasmithExpressionInputImpl >( TEXT("WorldDisplacement") ) ) , Refraction( MakeShared< FDatasmithExpressionInputImpl >( TEXT("Refraction") ) ) , AmbientOcclusion( MakeShared< FDatasmithExpressionInputImpl >( TEXT("AmbientOcclusion") ) ) , ClearCoat( MakeShared< FDatasmithExpressionInputImpl >( TEXT("ClearCoat") ) ) , ClearCoatRoughness( MakeShared< FDatasmithExpressionInputImpl >( TEXT("ClearCoatRoughness") ) ) , WorldPositionOffset( MakeShared< FDatasmithExpressionInputImpl >( TEXT("WorldPositionOffset") ) ) , MaterialAttributes( MakeShared< FDatasmithExpressionInputImpl >( TEXT("MaterialAttributes") ) ) , BlendMode(0) , bTwoSided( false ) , bIsThinSurface(false) , bUseMaterialAttributes( false ) , bMaterialFunctionOnly ( false ) , OpacityMaskClipValue( 0.3333f ) , TranslucencyLightingMode( 0 ) , ShadingModel( EDatasmithShadingModel::DefaultLit )
217 Вызывает RegisterReferenceProxy( BaseColor, "BaseColor" )
218 Вызывает RegisterReferenceProxy( Metallic, "Metallic" )
219 Вызывает RegisterReferenceProxy( Specular, "Specular" )
220 Вызывает RegisterReferenceProxy( Roughness, "Roughness" )
221 Вызывает RegisterReferenceProxy( EmissiveColor, "EmissiveColor" )
222 Вызывает RegisterReferenceProxy( Opacity, "Opacity" )
223 Вызывает RegisterReferenceProxy( Normal, "Normal" )
224 Вызывает RegisterReferenceProxy( WorldDisplacement, "WorldDisplacement" )
225 Вызывает RegisterReferenceProxy( Refraction, "Refraction" )
226 Вызывает RegisterReferenceProxy( AmbientOcclusion, "AmbientOcclusion" )
227 Вызывает RegisterReferenceProxy( ClearCoat, "ClearCoat" )
228 Вызывает RegisterReferenceProxy( ClearCoatRoughness, "ClearCoatRoughness" )
229 Вызывает RegisterReferenceProxy( WorldPositionOffset, "WorldPositionOffset" )
230 Вызывает RegisterReferenceProxy( MaterialAttributes, "MaterialAttributes" )
232 Вызывает RegisterReferenceProxy( Expressions, "Expressions" )
234 Вызывает Store.RegisterParameter( BlendMode, "BlendMode" )
235 Вызывает Store.RegisterParameter( bTwoSided, "bTwoSided" )
236 Вызывает Store.RegisterParameter( bIsThinSurface, "bIsThinSurface")
237 Вызывает Store.RegisterParameter( bUseMaterialAttributes, "bUseMaterialAttributes" )
238 Вызывает Store.RegisterParameter( bMaterialFunctionOnly, "bMaterialFunctionOnly" )
239 Вызывает Store.RegisterParameter( OpacityMaskClipValue, "OpacityMaskClipValue" )
241 Вызывает Store.RegisterParameter( ParentLabel, "ParentLabel" )
242 Вызывает Store.RegisterParameter( ShadingModel, "ShadingModel" )
```

<a id="sym-1278058"></a>

## FDatasmithUEPbrMaterialElementImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 245 · function

```
FMD5Hash FDatasmithUEPbrMaterialElementImpl::CalculateElementHash(bool bForce)
```

AST · строки 245–290

```
247 Если (ElementHash.IsValid() && !bForce)
249   Возвращает ElementHash
252 Объявляет — FMD5 MD5;
253 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&BlendMode), sizeof(BlendMode))
254 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&bTwoSided), sizeof(bTwoSided))
255 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&bIsThinSurface), sizeof(bIsThinSurface))
256 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&bUseMaterialAttributes), sizeof(bUseMaterialAttributes))
257 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&bMaterialFunctionOnly), sizeof(bMaterialFunctionOnly))
258 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&OpacityMaskClipValue), sizeof(OpacityMaskClipValue))
259 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&ShadingModel), sizeof(ShadingModel))
261 Объявляет — const FString& NativeParentLabel = ParentLabel;
262 Если (!NativeParentLabel.IsEmpty())
264   Вызывает MD5.Update(reinterpret_cast<const uint8*>(*NativeParentLabel), NativeParentLabel.Len() * sizeof(TCHAR))
267 Объявляет — TFunction<void(FDatasmithExpressionInputImpl&)> UpdateMD5 = [&](FDatasmithExpressionInputImpl& Input) -> void { const FMD5Hash& InputHashValue = Input.CalculateElementHash(bForce); MD5.Update(InputHashValue.GetBytes(), InputHashValue.GetSize()); };
273 Вызывает UpdateMD5(*BaseColor.Edit())
274 Вызывает UpdateMD5(*Metallic.Edit())
275 Вызывает UpdateMD5(*Specular.Edit())
276 Вызывает UpdateMD5(*Roughness.Edit())
277 Вызывает UpdateMD5(*EmissiveColor.Edit())
278 Вызывает UpdateMD5(*Opacity.Edit())
279 Вызывает UpdateMD5(*Normal.Edit())
280 Вызывает UpdateMD5(*WorldDisplacement.Edit())
281 Вызывает UpdateMD5(*Refraction.Edit())
282 Вызывает UpdateMD5(*AmbientOcclusion.Edit())
283 Вызывает UpdateMD5(*ClearCoat.Edit())
284 Вызывает UpdateMD5(*ClearCoatRoughness.Edit())
285 Вызывает UpdateMD5(*WorldPositionOffset.Edit())
286 Вызывает UpdateMD5(*MaterialAttributes.Edit())
288 Вызывает ElementHash.Set(MD5)
289 Возвращает ElementHash
```

<a id="sym-1278059"></a>

## FDatasmithUEPbrMaterialElementImpl::CalculateElementHash::__anon9234d4b50302

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 268 · function

```
void FDatasmithUEPbrMaterialElementImpl::CalculateElementHash::__anon9234d4b50302(FDatasmithExpressionInputImpl& Input)
```

Лямбда AST · строки 268–271

```
267 Захват лямбды — [&]
269 Объявляет — const FMD5Hash& InputHashValue = Input.CalculateElementHash(bForce);
270 Вызывает MD5.Update(InputHashValue.GetBytes(), InputHashValue.GetSize())
```

<a id="sym-1278060"></a>

## FDatasmithUEPbrMaterialElementImpl::GetExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 292 · function

```
IDatasmithMaterialExpression * FDatasmithUEPbrMaterialElementImpl::GetExpression(int32 Index)
```

AST · строки 292–295

```
294 Возвращает Expressions.IsValidIndex( Index ) ? Expressions[Index].Get() : nullptr
```

<a id="sym-1278061"></a>

## FDatasmithUEPbrMaterialElementImpl::GetExpressionIndex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 297 · function

```
int32 FDatasmithUEPbrMaterialElementImpl::GetExpressionIndex(const IDatasmithMaterialExpression * Expression) const
```

AST · строки 297–312

```
299 Объявляет — int32 ExpressionIndex = INDEX_NONE;
301 Цикл — for ( int32 Index = 0; Index < Expressions.Num(); ++Index )
303   Объявляет — IDatasmithMaterialExpression* CurrentElement = Expressions[Index].Get();
304   Если ( Expression == CurrentElement)
306     Записывает в ExpressionIndex значение Index
307     Выходит из ближайшего цикла или switch — break;
311 Возвращает ExpressionIndex
```

<a id="sym-1278062"></a>

## FDatasmithUEPbrMaterialElementImpl::AddMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 314 · function

```
IDatasmithMaterialExpression * FDatasmithUEPbrMaterialElementImpl::AddMaterialExpression(const EDatasmithMaterialExpressionType ExpressionType)
```

AST · строки 314–355

```
316 Объявляет — TSharedPtr<IDatasmithMaterialExpression> Expression = nullptr;
318 Выбор ветви — switch ( ExpressionType )
320   Ветка EDatasmithMaterialExpressionType::ConstantBool
321     Записывает в Expression значение MakeShared< FDatasmithMaterialExpressionBoolImpl >()
322     Выходит из ближайшего цикла или switch — break;
323   Ветка EDatasmithMaterialExpressionType::ConstantColor
324     Записывает в Expression значение MakeShared< FDatasmithMaterialExpressionColorImpl >()
325     Выходит из ближайшего цикла или switch — break;
326   Ветка EDatasmithMaterialExpressionType::ConstantScalar
327     Записывает в Expression значение MakeShared< FDatasmithMaterialExpressionScalarImpl >()
328     Выходит из ближайшего цикла или switch — break;
329   Ветка EDatasmithMaterialExpressionType::FlattenNormal
330     Записывает в Expression значение MakeShared< FDatasmithMaterialExpressionFlattenNormalImpl >()
331     Выходит из ближайшего цикла или switch — break;
332   Ветка EDatasmithMaterialExpressionType::FunctionCall
333     Записывает в Expression значение MakeShared< FDatasmithMaterialExpressionFunctionCallImpl >()
334     Выходит из ближайшего цикла или switch — break;
335   Ветка EDatasmithMaterialExpressionType::Generic
336     Записывает в Expression значение MakeShared< FDatasmithMaterialExpressionGenericImpl >()
337     Выходит из ближайшего цикла или switch — break;
338   Ветка EDatasmithMaterialExpressionType::Texture
339     Записывает в Expression значение MakeShared< FDatasmithMaterialExpressionTextureImpl >()
340     Выходит из ближайшего цикла или switch — break;
341   Ветка EDatasmithMaterialExpressionType::TextureCoordinate
342     Записывает в Expression значение MakeShared< FDatasmithMaterialExpressionTextureCoordinateImpl >()
343     Выходит из ближайшего цикла или switch — break;
344   Ветка EDatasmithMaterialExpressionType::Custom
345     Записывает в Expression значение MakeShared < FDatasmithMaterialExpressionCustomImpl>()
346     Выходит из ближайшего цикла или switch — break;
347   Ветка default
348     Вызывает check( false )
349     Выходит из ближайшего цикла или switch — break;
352 Вызывает Expressions.Add( Expression )
354 Возвращает Expression.Get()
```

<a id="sym-1278063"></a>

## FDatasmithUEPbrMaterialElementImpl::ResetExpressionGraph

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 357 · function

```
void FDatasmithUEPbrMaterialElementImpl::ResetExpressionGraph(bool bRemoveAllExpressions)
```

AST · строки 357–386

```
359 Если (bRemoveAllExpressions)
361   Вызывает Expressions.Edit().Reset()
363 Иначе
365   Перебор — for ( const TSharedPtr<IDatasmithMaterialExpression>& MaterialExpression : Expressions.View() )
367     Вызывает MaterialExpression->ResetExpression()
372 Вызывает BaseColor.Edit()->SetExpression(nullptr)
373 Вызывает Metallic.Edit()->SetExpression(nullptr)
374 Вызывает Specular.Edit()->SetExpression(nullptr)
375 Вызывает Roughness.Edit()->SetExpression(nullptr)
376 Вызывает EmissiveColor.Edit()->SetExpression(nullptr)
377 Вызывает Opacity.Edit()->SetExpression(nullptr)
378 Вызывает Normal.Edit()->SetExpression(nullptr)
379 Вызывает WorldDisplacement.Edit()->SetExpression(nullptr)
380 Вызывает Refraction.Edit()->SetExpression(nullptr)
381 Вызывает AmbientOcclusion.Edit()->SetExpression(nullptr)
382 Вызывает ClearCoat.Edit()->SetExpression(nullptr)
383 Вызывает ClearCoatRoughness.Edit()->SetExpression(nullptr)
384 Вызывает WorldPositionOffset.Edit()->SetExpression(nullptr)
385 Вызывает MaterialAttributes.Edit()->SetExpression(nullptr)
```

<a id="sym-1278064"></a>

## FDatasmithUEPbrMaterialElementImpl::GetParentLabel

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 388 · function

```
const TCHAR * FDatasmithUEPbrMaterialElementImpl::GetParentLabel() const
```

AST · строки 388–391

```
390 Возвращает ParentLabel.Get().IsEmpty() ? GetLabel() : *ParentLabel.Get()
```

<a id="sym-1278065"></a>

## FDatasmithUEPbrMaterialElementImpl::CustomSerialize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 394 · function

```
void FDatasmithUEPbrMaterialElementImpl::CustomSerialize(class DirectLink::FSnapshotProxy & Ar)
```

AST · строки 394–411

```
397 Если (Ar.IsSaving())
403   Объявляет — TArray<int32> ExpressionTypes;
404   Перебор — for (const TSharedPtr<IDatasmithMaterialExpression>& Expression : Expressions.View() )
406     Объявляет — EDatasmithMaterialExpressionType ExpressionType = Expression.IsValid() ? Expression->GetExpressionType() : EDatasmithMaterialExpressionType::None;
407     Вызывает ExpressionTypes.Add(int32(ExpressionType))
409   Вызывает Ar.TagSerialize("ExpressionTypes", ExpressionTypes)
```

<a id="sym-1278066"></a>

## FDatasmithMaterialExpressionCustomImpl::FDatasmithMaterialExpressionCustomImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 414 · function

```
FDatasmithMaterialExpressionCustomImpl::FDatasmithMaterialExpressionCustomImpl()
```

AST · строки 414–423

```
414 Инициализирует — : FDatasmithMaterialExpressionImpl< IDatasmithMaterialExpressionCustom >(EDatasmithMaterialExpressionType::Custom)
416 Вызывает RegisterReferenceProxy(Inputs, "Inputs")
417 Вызывает Store.RegisterParameter(Code, "Code")
418 Вызывает Store.RegisterParameter(Description, "Description")
419 Вызывает Store.RegisterParameter(OutputType, "OutputType")
420 Вызывает Store.RegisterParameter(IncludeFilePaths, "IncludeFilePaths")
421 Вызывает Store.RegisterParameter(Defines, "Defines")
422 Вызывает Store.RegisterParameter(ArgNames, "ArgNames")
```

<a id="sym-1278067"></a>

## FDatasmithMaterialExpressionCustomImpl::GetInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 426 · function

```
IDatasmithExpressionInput * FDatasmithMaterialExpressionCustomImpl::GetInput(int32 Index)
```

AST · строки 426–439

```
428 Если (!ensure(Index >= 0))
430   Возвращает nullptr
433 Цикл с условием — while (!Inputs.IsValidIndex(Index))
435   Вызывает Inputs.Add(MakeShared< FDatasmithExpressionInputImpl >(*FString::FromInt(Inputs.Num())))
438 Возвращает Inputs[Index].Get()
```

<a id="sym-1278068"></a>

## FDatasmithMaterialExpressionCustomImpl::SetArgumentName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.cpp, строка 442 · function

```
void FDatasmithMaterialExpressionCustomImpl::SetArgumentName(int32 ArgIndex,const TCHAR * ArgName)
```

AST · строки 442–456

```
444 Если (!ensure(ArgIndex >= 0))
446   Завершает вызов без значения
449 Объявляет — TArray<FString>& Names = ArgNames;
450 Цикл с условием — while (!Names.IsValidIndex(ArgIndex))
452   Объявляет — int32 CurrentIndex = Names.Num();
453   Вызывает Names.Add(FString::Printf(TEXT("Arg%d"), CurrentIndex))
455 Записывает в Names[ArgIndex] значение ArgName
```

<a id="sym-1278069"></a>

## FDatasmithExpressionUtils::UpdateHashWithString

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 16 · function

```
void FDatasmithExpressionUtils::UpdateHashWithString(FMD5 & MD5,const FString & String)
```

AST · строки 16–22

```
18 Если (!String.IsEmpty())
20   Вызывает MD5.Update(reinterpret_cast<const uint8*>(*String), String.Len() * sizeof(TCHAR))
```

<a id="sym-1278070"></a>

## FDatasmithExpressionUtils::UpdateHashWithStrings

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 24 · function

```
void FDatasmithExpressionUtils::UpdateHashWithStrings(FMD5 & MD5,const TArray<FString> & Strings)
```

AST · строки 24–30

```
26 Перебор — for (const FString& String : Strings)
28   Вызывает UpdateHashWithString(MD5, String)
```

<a id="sym-1278071"></a>

## FDatasmithExpressionUtils::UpdateHashWithReference

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 33 · function

```
void FDatasmithExpressionUtils::UpdateHashWithReference(FMD5 & MD5,TDatasmithReferenceProxy<ReferenceType> & Reference)
```

AST · строки 33–40

```
35 Если (Reference.View())
37   Объявляет — FMD5Hash ReferenceHash = Reference.Edit()->CalculateElementHash(true);
38   Вызывает MD5.Update(ReferenceHash.GetBytes(), ReferenceHash.GetSize())
```

<a id="sym-1278072"></a>

## FDatasmithExpressionUtils::UpdateHashWithArray

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 43 · function

```
void FDatasmithExpressionUtils::UpdateHashWithArray(FMD5 & MD5,TDatasmithReferenceArrayProxy<ClassType> & Array)
```

AST · строки 43–50

```
45 Перебор — for (TSharedPtr<ClassType>& Object : Array.Edit())
47   Объявляет — FMD5Hash ObjectHash = Object->CalculateElementHash(true);
48   Вызывает MD5.Update(ObjectHash.GetBytes(), ObjectHash.GetSize())
```

<a id="sym-1278073"></a>

## FDatasmithExpressionInputImpl::FDatasmithExpressionInputImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 56 · prototype

```
FDatasmithExpressionInputImpl::FDatasmithExpressionInputImpl(const TCHAR * InInputName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278041)

<a id="sym-1278074"></a>

## FDatasmithExpressionInputImpl::~FDatasmithExpressionInputImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 57 · prototype

```
FDatasmithExpressionInputImpl::~FDatasmithExpressionInputImpl()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1278075"></a>

## FDatasmithExpressionInputImpl::GetExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 59 · function

```
IDatasmithMaterialExpression * FDatasmithExpressionInputImpl::GetExpression()
```

AST · строки 59–59

```
59 Возвращает Expression.Edit().Get()
```

<a id="sym-1278076"></a>

## FDatasmithExpressionInputImpl::GetExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 60 · function

```
const IDatasmithMaterialExpression * FDatasmithExpressionInputImpl::GetExpression() const
```

AST · строки 60–60

```
60 Возвращает Expression.View().Get()
```

<a id="sym-1278077"></a>

## FDatasmithExpressionInputImpl::SetExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 61 · prototype

```
void FDatasmithExpressionInputImpl::SetExpression(IDatasmithMaterialExpression * InExpression)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278042)

<a id="sym-1278078"></a>

## FDatasmithExpressionInputImpl::GetOutputIndex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 63 · function

```
int32 FDatasmithExpressionInputImpl::GetOutputIndex() const
```

AST · строки 63–63

```
63 Возвращает OutputIndex
```

<a id="sym-1278079"></a>

## FDatasmithExpressionInputImpl::SetOutputIndex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 64 · function

```
void FDatasmithExpressionInputImpl::SetOutputIndex(int32 InOutputIndex)
```

Выполняет присваивание OutputIndex из InOutputIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 64–64

```
64 Записывает в OutputIndex значение InOutputIndex
```

<a id="sym-1278080"></a>

## FDatasmithExpressionInputImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 66 · function

```
FMD5Hash FDatasmithExpressionInputImpl::CalculateElementHash(bool bForce)
```

AST · строки 66–80

```
68 Если (ElementHash.IsValid() && !bForce)
70   Возвращает ElementHash
73 Объявляет — FMD5 MD5;
75 Вызывает FDatasmithExpressionUtils::UpdateHashWithReference(MD5, Expression)
76 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&OutputIndex), sizeof(OutputIndex))
78 Вызывает ElementHash.Set(MD5)
79 Возвращает ElementHash
```

<a id="sym-1278081"></a>

## FDatasmithExpressionInputImpl::CustomSerialize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 82 · prototype

```
void FDatasmithExpressionInputImpl::CustomSerialize(class DirectLink::FSnapshotProxy & Ar)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278043)

<a id="sym-1278082"></a>

## FDatasmithExpressionOutputImpl::FDatasmithExpressionOutputImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 92 · function

```
FDatasmithExpressionOutputImpl::FDatasmithExpressionOutputImpl(const TCHAR * InOutputName)
```

AST · строки 92–94

```
93 Инициализирует — : FDatasmithElementImpl< IDatasmithExpressionOutput >( InOutputName, EDatasmithElementType::MaterialExpressionOutput )
94 Пустое тело функции.
```

<a id="sym-1278083"></a>

## FDatasmithExpressionOutputImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 96 · function

```
FMD5Hash FDatasmithExpressionOutputImpl::CalculateElementHash(bool bForce)
```

AST · строки 96–109

```
98 Если (ElementHash.IsValid() && !bForce)
100   Возвращает ElementHash
103 Объявляет — FMD5 MD5;
105 Вызывает FDatasmithExpressionUtils::UpdateHashWithString(MD5, Name)
107 Вызывает ElementHash.Set(MD5)
108 Возвращает ElementHash
```

<a id="sym-1278084"></a>

## FDatasmithMaterialExpressionImpl::FDatasmithMaterialExpressionImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 118 · prototype

```
FDatasmithMaterialExpressionImpl::FDatasmithMaterialExpressionImpl(EDatasmithMaterialExpressionType InSubType)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278230)

<a id="sym-1278085"></a>

## FDatasmithMaterialExpressionImpl::~FDatasmithMaterialExpressionImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 120 · prototype

```
FDatasmithMaterialExpressionImpl::~FDatasmithMaterialExpressionImpl()
```

Явное объявление · строки 120–120

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1278086"></a>

## FDatasmithMaterialExpressionImpl::GetExpressionType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 122 · function

```
EDatasmithMaterialExpressionType FDatasmithMaterialExpressionImpl::GetExpressionType() const
```

AST · строки 122–122

```
122 Возвращает static_cast<EDatasmithMaterialExpressionType>(this->Subtype.Get())
```

<a id="sym-1278087"></a>

## FDatasmithMaterialExpressionImpl::IsSubType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 124 · function

```
bool FDatasmithMaterialExpressionImpl::IsSubType(const EDatasmithMaterialExpressionType ExpressionType) const
```

AST · строки 124–125

```
125 Возвращает this->IsSubTypeInternal( (uint64)ExpressionType )
```

<a id="sym-1278088"></a>

## FDatasmithMaterialExpressionImpl::IsSubTypeInternal

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 127 · function

```
bool FDatasmithMaterialExpressionImpl::IsSubTypeInternal(uint64 InSubType) const
```

AST · строки 127–127

```
127 Возвращает InSubType == this->GetSubType()
```

<a id="sym-1278089"></a>

## FDatasmithMaterialExpressionImpl::ConnectExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 129 · function

```
void FDatasmithMaterialExpressionImpl::ConnectExpression(IDatasmithExpressionInput & ExpressionInput)
```

AST · строки 129–132

```
131 Вызывает ConnectExpression( ExpressionInput, GetDefaultOutputIndex() )
```

<a id="sym-1278090"></a>

## FDatasmithMaterialExpressionImpl::ConnectExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 134 · prototype

```
void FDatasmithMaterialExpressionImpl::ConnectExpression(IDatasmithExpressionInput & ExpressionInput,int32 OutputIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278231)

<a id="sym-1278091"></a>

## FDatasmithMaterialExpressionImpl::GetInputCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 136 · function

```
int32 FDatasmithMaterialExpressionImpl::GetInputCount() const
```

AST · строки 136–136

```
136 Возвращает 0
```

<a id="sym-1278092"></a>

## FDatasmithMaterialExpressionImpl::GetInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 137 · function

```
IDatasmithExpressionInput * FDatasmithMaterialExpressionImpl::GetInput(int32 Index)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 137–137

```
137 Возвращает nullptr
```

<a id="sym-1278093"></a>

## FDatasmithMaterialExpressionImpl::GetInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 138 · function

```
const IDatasmithExpressionInput * FDatasmithMaterialExpressionImpl::GetInput(int32 Index) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 138–138

```
138 Возвращает nullptr
```

<a id="sym-1278094"></a>

## FDatasmithMaterialExpressionImpl::GetDefaultOutputIndex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 140 · function

```
int32 FDatasmithMaterialExpressionImpl::GetDefaultOutputIndex() const
```

AST · строки 140–140

```
140 Возвращает DefaultOutputIndex
```

<a id="sym-1278095"></a>

## FDatasmithMaterialExpressionImpl::SetDefaultOutputIndex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 141 · function

```
void FDatasmithMaterialExpressionImpl::SetDefaultOutputIndex(int32 InDefaultOutputIndex)
```

Выполняет присваивание DefaultOutputIndex из InDefaultOutputIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–141

```
141 Записывает в DefaultOutputIndex значение InDefaultOutputIndex
```

<a id="sym-1278096"></a>

## FDatasmithMaterialExpressionImpl::ResetExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 143 · prototype

```
void FDatasmithMaterialExpressionImpl::ResetExpression()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278232)

<a id="sym-1278097"></a>

## FDatasmithMaterialExpressionImpl::ResetExpressionImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 145 · prototype

```
void FDatasmithMaterialExpressionImpl::ResetExpressionImpl()
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1278098"></a>

## FDatasmithMaterialExpressionImpl::ComputeHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 148 · function

```
FMD5Hash FDatasmithMaterialExpressionImpl::ComputeHash()
```

AST · строки 148–159

```
150 Объявляет — FMD5 MD5;
152 Вызывает FDatasmithExpressionUtils::UpdateHashWithArray(MD5, Outputs)
153 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&DefaultOutputIndex), sizeof(DefaultOutputIndex))
155 Объявляет — FMD5Hash MD5Hash;
156 Вызывает MD5Hash.Set(MD5)
158 Возвращает MD5Hash
```

<a id="sym-1278099"></a>

## FDatasmithExpressionParameterImpl::FDatasmithExpressionParameterImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 173 · function

```
FDatasmithExpressionParameterImpl::FDatasmithExpressionParameterImpl(EDatasmithMaterialExpressionType InSubType)
```

AST · строки 173–177

```
174 Инициализирует — : FDatasmithMaterialExpressionImpl< InterfaceType >( InSubType )
176 Вызывает this->Store.RegisterParameter( GroupName, "GroupName" )
```

<a id="sym-1278100"></a>

## FDatasmithExpressionParameterImpl::GetGroupName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 179 · function

```
const TCHAR * FDatasmithExpressionParameterImpl::GetGroupName() const
```

AST · строки 179–179

```
179 Возвращает *GroupName.Get()
```

<a id="sym-1278101"></a>

## FDatasmithExpressionParameterImpl::SetGroupName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 180 · function

```
void FDatasmithExpressionParameterImpl::SetGroupName(const TCHAR * InGroupName)
```

Выполняет присваивание GroupName из InGroupName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 180–180

```
180 Записывает в GroupName значение InGroupName
```

<a id="sym-1278102"></a>

## FDatasmithExpressionParameterImpl::ComputeHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 183 · function

```
FMD5Hash FDatasmithExpressionParameterImpl::ComputeHash()
```

AST · строки 183–196

```
185 Объявляет — FMD5 MD5;
187 Объявляет — FMD5Hash BaseHash = TBaseExpression::ComputeHash();
188 Вызывает MD5.Update(BaseHash.GetBytes(), BaseHash.GetSize())
190 Вызывает FDatasmithExpressionUtils::UpdateHashWithString(MD5, GroupName)
192 Объявляет — FMD5Hash MD5Hash;
193 Вызывает MD5Hash.Set(MD5)
195 Возвращает MD5Hash
```

<a id="sym-1278103"></a>

## FDatasmithMaterialExpressionBoolImpl::FDatasmithMaterialExpressionBoolImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 205 · prototype

```
FDatasmithMaterialExpressionBoolImpl::FDatasmithMaterialExpressionBoolImpl()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278044)

<a id="sym-1278104"></a>

## FDatasmithMaterialExpressionBoolImpl::GetBool

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 207 · function

```
bool & FDatasmithMaterialExpressionBoolImpl::GetBool()
```

Границы Ctags · строки 207–207

```
207 Возвращает bValue
```

<a id="sym-1278105"></a>

## FDatasmithMaterialExpressionBoolImpl::GetBool

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 208 · function

```
const bool & FDatasmithMaterialExpressionBoolImpl::GetBool() const
```

Границы Ctags · строки 208–208

```
208 Возвращает bValue
```

<a id="sym-1278106"></a>

## FDatasmithMaterialExpressionBoolImpl::ResetExpressionImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 210 · function

```
void FDatasmithMaterialExpressionBoolImpl::ResetExpressionImpl()
```

AST · строки 210–214

```
212 Записывает в GroupName значение FString()
213 Записывает в bValue значение false
```

<a id="sym-1278107"></a>

## FDatasmithMaterialExpressionBoolImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 216 · function

```
FMD5Hash FDatasmithMaterialExpressionBoolImpl::CalculateElementHash(bool bForce)
```

AST · строки 216–232

```
218 Если (ElementHash.IsValid() && !bForce)
220   Возвращает ElementHash
223 Объявляет — FMD5 MD5;
225 Объявляет — FMD5Hash BaseHash = ComputeHash();
226 Вызывает MD5.Update(BaseHash.GetBytes(), BaseHash.GetSize())
228 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&bValue), sizeof(bValue))
230 Вызывает ElementHash.Set(MD5)
231 Возвращает ElementHash
```

<a id="sym-1278108"></a>

## FDatasmithMaterialExpressionColorImpl::FDatasmithMaterialExpressionColorImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 241 · prototype

```
FDatasmithMaterialExpressionColorImpl::FDatasmithMaterialExpressionColorImpl()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278045)

<a id="sym-1278109"></a>

## FDatasmithMaterialExpressionColorImpl::GetColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 243 · function

```
FLinearColor & FDatasmithMaterialExpressionColorImpl::GetColor()
```

Границы Ctags · строки 243–243

```
243 Возвращает LinearColor
```

<a id="sym-1278110"></a>

## FDatasmithMaterialExpressionColorImpl::GetColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 244 · function

```
const FLinearColor & FDatasmithMaterialExpressionColorImpl::GetColor() const
```

Границы Ctags · строки 244–244

```
244 Возвращает LinearColor
```

<a id="sym-1278111"></a>

## FDatasmithMaterialExpressionColorImpl::ResetExpressionImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 246 · function

```
void FDatasmithMaterialExpressionColorImpl::ResetExpressionImpl()
```

AST · строки 246–250

```
248 Записывает в GroupName значение FString()
249 Записывает в LinearColor значение FLinearColor()
```

<a id="sym-1278112"></a>

## FDatasmithMaterialExpressionColorImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 252 · function

```
FMD5Hash FDatasmithMaterialExpressionColorImpl::CalculateElementHash(bool bForce)
```

AST · строки 252–268

```
254 Если (ElementHash.IsValid() && !bForce)
256   Возвращает ElementHash
259 Объявляет — FMD5 MD5;
261 Объявляет — FMD5Hash BaseHash = ComputeHash();
262 Вызывает MD5.Update(BaseHash.GetBytes(), BaseHash.GetSize())
264 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&LinearColor), sizeof(LinearColor))
266 Вызывает ElementHash.Set(MD5)
267 Возвращает ElementHash
```

<a id="sym-1278113"></a>

## FDatasmithMaterialExpressionScalarImpl::FDatasmithMaterialExpressionScalarImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 277 · prototype

```
FDatasmithMaterialExpressionScalarImpl::FDatasmithMaterialExpressionScalarImpl()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278046)

<a id="sym-1278114"></a>

## FDatasmithMaterialExpressionScalarImpl::GetScalar

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 279 · function

```
float & FDatasmithMaterialExpressionScalarImpl::GetScalar()
```

Границы Ctags · строки 279–279

```
279 Возвращает Scalar
```

<a id="sym-1278115"></a>

## FDatasmithMaterialExpressionScalarImpl::GetScalar

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 280 · function

```
const float & FDatasmithMaterialExpressionScalarImpl::GetScalar() const
```

Границы Ctags · строки 280–280

```
280 Возвращает Scalar
```

<a id="sym-1278116"></a>

## FDatasmithMaterialExpressionScalarImpl::ResetExpressionImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 282 · function

```
void FDatasmithMaterialExpressionScalarImpl::ResetExpressionImpl()
```

AST · строки 282–286

```
284 Записывает в GroupName значение FString()
285 Записывает в Scalar значение 0
```

<a id="sym-1278117"></a>

## FDatasmithMaterialExpressionScalarImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 288 · function

```
FMD5Hash FDatasmithMaterialExpressionScalarImpl::CalculateElementHash(bool bForce)
```

AST · строки 288–304

```
290 Если (ElementHash.IsValid() && !bForce)
292   Возвращает ElementHash
295 Объявляет — FMD5 MD5;
297 Объявляет — FMD5Hash BaseHash = ComputeHash();
298 Вызывает MD5.Update(BaseHash.GetBytes(), BaseHash.GetSize())
300 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&Scalar), sizeof(Scalar))
302 Вызывает ElementHash.Set(MD5)
303 Возвращает ElementHash
```

<a id="sym-1278118"></a>

## FDatasmithMaterialExpressionTextureImpl::FDatasmithMaterialExpressionTextureImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 313 · prototype

```
FDatasmithMaterialExpressionTextureImpl::FDatasmithMaterialExpressionTextureImpl()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278047)

<a id="sym-1278119"></a>

## FDatasmithMaterialExpressionTextureImpl::GetTexturePathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 315 · function

```
const TCHAR * FDatasmithMaterialExpressionTextureImpl::GetTexturePathName() const
```

AST · строки 315–315

```
315 Возвращает *TexturePathName.Get()
```

<a id="sym-1278120"></a>

## FDatasmithMaterialExpressionTextureImpl::SetTexturePathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 316 · function

```
void FDatasmithMaterialExpressionTextureImpl::SetTexturePathName(const TCHAR * InTexturePathName)
```

Выполняет присваивание TexturePathName из InTexturePathName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 316–316

```
316 Записывает в TexturePathName значение InTexturePathName
```

<a id="sym-1278121"></a>

## FDatasmithMaterialExpressionTextureImpl::GetInputCoordinate

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 321 · function

```
IDatasmithExpressionInput & FDatasmithMaterialExpressionTextureImpl::GetInputCoordinate()
```

Границы Ctags · строки 321–321

```
321 Возвращает *TextureCoordinate.Edit()
```

<a id="sym-1278122"></a>

## FDatasmithMaterialExpressionTextureImpl::GetInputCoordinate

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 322 · function

```
const IDatasmithExpressionInput & FDatasmithMaterialExpressionTextureImpl::GetInputCoordinate() const
```

Границы Ctags · строки 322–322

```
322 Возвращает *TextureCoordinate.View()
```

<a id="sym-1278123"></a>

## FDatasmithMaterialExpressionTextureImpl::GetInputCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 324 · function

```
int32 FDatasmithMaterialExpressionTextureImpl::GetInputCount() const
```

AST · строки 324–324

```
324 Возвращает 1
```

<a id="sym-1278124"></a>

## FDatasmithMaterialExpressionTextureImpl::GetInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 325 · function

```
IDatasmithExpressionInput * FDatasmithMaterialExpressionTextureImpl::GetInput(int32 Index)
```

AST · строки 325–325

```
325 Возвращает TextureCoordinate.Edit().Get()
```

<a id="sym-1278125"></a>

## FDatasmithMaterialExpressionTextureImpl::GetInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 326 · function

```
const IDatasmithExpressionInput * FDatasmithMaterialExpressionTextureImpl::GetInput(int32 Index) const
```

AST · строки 326–326

```
326 Возвращает TextureCoordinate.View().Get()
```

<a id="sym-1278126"></a>

## FDatasmithMaterialExpressionTextureImpl::ResetExpressionImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 328 · function

```
void FDatasmithMaterialExpressionTextureImpl::ResetExpressionImpl()
```

AST · строки 328–332

```
330 Записывает в GroupName значение FString()
331 Записывает в TexturePathName значение FString()
```

<a id="sym-1278127"></a>

## FDatasmithMaterialExpressionTextureImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 334 · function

```
FMD5Hash FDatasmithMaterialExpressionTextureImpl::CalculateElementHash(bool bForce)
```

AST · строки 334–352

```
336 Если (ElementHash.IsValid() && !bForce)
338   Возвращает ElementHash
341 Объявляет — FMD5 MD5;
343 Объявляет — FMD5Hash BaseHash = ComputeHash();
344 Вызывает MD5.Update(BaseHash.GetBytes(), BaseHash.GetSize())
346 Вызывает FDatasmithExpressionUtils::UpdateHashWithString(MD5, TexturePathName)
348 Вызывает FDatasmithExpressionUtils::UpdateHashWithReference(MD5, TextureCoordinate)
350 Вызывает ElementHash.Set(MD5)
351 Возвращает ElementHash
```

<a id="sym-1278128"></a>

## FDatasmithMaterialExpressionTextureCoordinateImpl::FDatasmithMaterialExpressionTextureCoordinateImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 372 · prototype

```
FDatasmithMaterialExpressionTextureCoordinateImpl::FDatasmithMaterialExpressionTextureCoordinateImpl()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278048)

<a id="sym-1278129"></a>

## FDatasmithMaterialExpressionTextureCoordinateImpl::GetCoordinateIndex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 374 · function

```
int32 FDatasmithMaterialExpressionTextureCoordinateImpl::GetCoordinateIndex() const
```

AST · строки 374–374

```
374 Возвращает CoordinateIndex
```

<a id="sym-1278130"></a>

## FDatasmithMaterialExpressionTextureCoordinateImpl::SetCoordinateIndex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 375 · function

```
void FDatasmithMaterialExpressionTextureCoordinateImpl::SetCoordinateIndex(int32 InCoordinateIndex)
```

Выполняет присваивание CoordinateIndex из InCoordinateIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 375–375

```
375 Записывает в CoordinateIndex значение InCoordinateIndex
```

<a id="sym-1278131"></a>

## FDatasmithMaterialExpressionTextureCoordinateImpl::GetUTiling

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 377 · function

```
float FDatasmithMaterialExpressionTextureCoordinateImpl::GetUTiling() const
```

AST · строки 377–377

```
377 Возвращает UTiling
```

<a id="sym-1278132"></a>

## FDatasmithMaterialExpressionTextureCoordinateImpl::SetUTiling

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 378 · function

```
void FDatasmithMaterialExpressionTextureCoordinateImpl::SetUTiling(float InUTiling)
```

Выполняет присваивание UTiling из InUTiling. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 378–378

```
378 Записывает в UTiling значение InUTiling
```

<a id="sym-1278133"></a>

## FDatasmithMaterialExpressionTextureCoordinateImpl::GetVTiling

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 380 · function

```
float FDatasmithMaterialExpressionTextureCoordinateImpl::GetVTiling() const
```

AST · строки 380–380

```
380 Возвращает VTiling
```

<a id="sym-1278134"></a>

## FDatasmithMaterialExpressionTextureCoordinateImpl::SetVTiling

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 381 · function

```
void FDatasmithMaterialExpressionTextureCoordinateImpl::SetVTiling(float InVTiling)
```

Выполняет присваивание VTiling из InVTiling. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 381–381

```
381 Записывает в VTiling значение InVTiling
```

<a id="sym-1278135"></a>

## FDatasmithMaterialExpressionTextureCoordinateImpl::ResetExpressionImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 383 · function

```
void FDatasmithMaterialExpressionTextureCoordinateImpl::ResetExpressionImpl()
```

AST · строки 383–388

```
385 Записывает в CoordinateIndex значение 0
386 Записывает в UTiling значение 1
387 Записывает в VTiling значение 1
```

<a id="sym-1278136"></a>

## FDatasmithMaterialExpressionTextureCoordinateImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 390 · function

```
FMD5Hash FDatasmithMaterialExpressionTextureCoordinateImpl::CalculateElementHash(bool bForce)
```

AST · строки 390–408

```
392 Если (ElementHash.IsValid() && !bForce)
394   Возвращает ElementHash
397 Объявляет — FMD5 MD5;
399 Объявляет — FMD5Hash BaseHash = ComputeHash();
400 Вызывает MD5.Update(BaseHash.GetBytes(), BaseHash.GetSize())
402 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&CoordinateIndex), sizeof(CoordinateIndex))
403 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&UTiling), sizeof(UTiling))
404 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&VTiling), sizeof(VTiling))
406 Вызывает ElementHash.Set(MD5)
407 Возвращает ElementHash
```

<a id="sym-1278137"></a>

## FDatasmithMaterialExpressionFlattenNormalImpl::FDatasmithMaterialExpressionFlattenNormalImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 419 · prototype

```
FDatasmithMaterialExpressionFlattenNormalImpl::FDatasmithMaterialExpressionFlattenNormalImpl()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278049)

<a id="sym-1278138"></a>

## FDatasmithMaterialExpressionFlattenNormalImpl::GetNormal

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 421 · function

```
IDatasmithExpressionInput & FDatasmithMaterialExpressionFlattenNormalImpl::GetNormal()
```

Границы Ctags · строки 421–421

```
421 Возвращает *Normal.Edit()
```

<a id="sym-1278139"></a>

## FDatasmithMaterialExpressionFlattenNormalImpl::GetNormal

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 422 · function

```
const IDatasmithExpressionInput & FDatasmithMaterialExpressionFlattenNormalImpl::GetNormal() const
```

Границы Ctags · строки 422–422

```
422 Возвращает *Normal.View()
```

<a id="sym-1278140"></a>

## FDatasmithMaterialExpressionFlattenNormalImpl::GetFlatness

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 424 · function

```
IDatasmithExpressionInput & FDatasmithMaterialExpressionFlattenNormalImpl::GetFlatness()
```

Границы Ctags · строки 424–424

```
424 Возвращает *Flatness.Edit()
```

<a id="sym-1278141"></a>

## FDatasmithMaterialExpressionFlattenNormalImpl::GetFlatness

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 425 · function

```
const IDatasmithExpressionInput & FDatasmithMaterialExpressionFlattenNormalImpl::GetFlatness() const
```

Границы Ctags · строки 425–425

```
425 Возвращает *Flatness.View()
```

<a id="sym-1278142"></a>

## FDatasmithMaterialExpressionFlattenNormalImpl::GetInputCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 427 · function

```
int32 FDatasmithMaterialExpressionFlattenNormalImpl::GetInputCount() const
```

AST · строки 427–427

```
427 Возвращает 2
```

<a id="sym-1278143"></a>

## FDatasmithMaterialExpressionFlattenNormalImpl::GetInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 428 · function

```
IDatasmithExpressionInput * FDatasmithMaterialExpressionFlattenNormalImpl::GetInput(int32 Index)
```

AST · строки 428–428

```
428 Возвращает Index == 0 ? Normal.Edit().Get() : Flatness.Edit().Get()
```

<a id="sym-1278144"></a>

## FDatasmithMaterialExpressionFlattenNormalImpl::GetInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 429 · function

```
const IDatasmithExpressionInput * FDatasmithMaterialExpressionFlattenNormalImpl::GetInput(int32 Index) const
```

AST · строки 429–429

```
429 Возвращает Index == 0 ? Normal.View().Get() : Flatness.View().Get()
```

<a id="sym-1278145"></a>

## FDatasmithMaterialExpressionFlattenNormalImpl::ResetExpressionImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 431 · function

```
void FDatasmithMaterialExpressionFlattenNormalImpl::ResetExpressionImpl()
```

AST · строки 431–431

```
431 Пустое тело функции.
```

<a id="sym-1278146"></a>

## FDatasmithMaterialExpressionFlattenNormalImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 433 · function

```
FMD5Hash FDatasmithMaterialExpressionFlattenNormalImpl::CalculateElementHash(bool bForce)
```

AST · строки 433–450

```
435 Если (ElementHash.IsValid() && !bForce)
437   Возвращает ElementHash
440 Объявляет — FMD5 MD5;
442 Объявляет — FMD5Hash BaseHash = ComputeHash();
443 Вызывает MD5.Update(BaseHash.GetBytes(), BaseHash.GetSize())
445 Вызывает FDatasmithExpressionUtils::UpdateHashWithReference(MD5, Normal)
446 Вызывает FDatasmithExpressionUtils::UpdateHashWithReference(MD5, Flatness)
448 Вызывает ElementHash.Set(MD5)
449 Возвращает ElementHash
```

<a id="sym-1278147"></a>

## FDatasmithMaterialExpressionGenericImpl::FDatasmithMaterialExpressionGenericImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 462 · function

```
FDatasmithMaterialExpressionGenericImpl::FDatasmithMaterialExpressionGenericImpl()
```

AST · строки 462–468

```
463 Инициализирует — : FDatasmithMaterialExpressionImpl< IDatasmithMaterialExpressionGeneric >( EDatasmithMaterialExpressionType::Generic )
465 Вызывает RegisterReferenceProxy( Inputs, "Inputs" )
466 Вызывает RegisterReferenceProxy( Properties, "Properties" )
467 Вызывает Store.RegisterParameter( ExpressionName, "ExpressionName" )
```

<a id="sym-1278148"></a>

## FDatasmithMaterialExpressionGenericImpl::SetExpressionName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 471 · function

```
void FDatasmithMaterialExpressionGenericImpl::SetExpressionName(const TCHAR * InExpressionName)
```

Выполняет присваивание ExpressionName из InExpressionName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 471–471

```
471 Записывает в ExpressionName значение InExpressionName
```

<a id="sym-1278149"></a>

## FDatasmithMaterialExpressionGenericImpl::GetExpressionName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 472 · function

```
const TCHAR * FDatasmithMaterialExpressionGenericImpl::GetExpressionName() const
```

AST · строки 472–472

```
472 Возвращает *ExpressionName.Get()
```

<a id="sym-1278150"></a>

## FDatasmithMaterialExpressionGenericImpl::GetPropertiesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 474 · function

```
int32 FDatasmithMaterialExpressionGenericImpl::GetPropertiesCount() const
```

Возвращает результат Properties.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 474–474

```
474 Возвращает Properties.Num()
```

<a id="sym-1278151"></a>

## FDatasmithMaterialExpressionGenericImpl::GetProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 476 · prototype

```
const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMaterialExpressionGenericImpl::GetProperty(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278050)

<a id="sym-1278152"></a>

## FDatasmithMaterialExpressionGenericImpl::GetProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 477 · prototype

```
TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMaterialExpressionGenericImpl::GetProperty(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278051)

<a id="sym-1278153"></a>

## FDatasmithMaterialExpressionGenericImpl::GetPropertyByName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 479 · prototype

```
const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMaterialExpressionGenericImpl::GetPropertyByName(const TCHAR * InName) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278052)

<a id="sym-1278154"></a>

## FDatasmithMaterialExpressionGenericImpl::GetPropertyByName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 480 · prototype

```
TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMaterialExpressionGenericImpl::GetPropertyByName(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278054)

<a id="sym-1278155"></a>

## FDatasmithMaterialExpressionGenericImpl::AddProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 482 · prototype

```
void FDatasmithMaterialExpressionGenericImpl::AddProperty(const TSharedPtr<IDatasmithKeyValueProperty> & InProperty)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278056)

<a id="sym-1278156"></a>

## FDatasmithMaterialExpressionGenericImpl::GetInputCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 484 · function

```
int32 FDatasmithMaterialExpressionGenericImpl::GetInputCount() const
```

Возвращает результат Inputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 484–484

```
484 Возвращает Inputs.Num()
```

<a id="sym-1278157"></a>

## FDatasmithMaterialExpressionGenericImpl::GetInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 485 · function

```
IDatasmithExpressionInput * FDatasmithMaterialExpressionGenericImpl::GetInput(int32 Index)
```

AST · строки 485–493

```
487 Цикл с условием — while ( !Inputs.IsValidIndex( Index ) )
489   Вызывает Inputs.Add( MakeShared< FDatasmithExpressionInputImpl >( *FString::FromInt( Inputs.Num() ) ) )
492 Возвращает Inputs[Index].Get()
```

<a id="sym-1278158"></a>

## FDatasmithMaterialExpressionGenericImpl::GetInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 495 · function

```
const IDatasmithExpressionInput * FDatasmithMaterialExpressionGenericImpl::GetInput(int32 Index) const
```

AST · строки 495–495

```
495 Возвращает Inputs.IsValidIndex( Index ) ? Inputs[Index].Get() : nullptr
```

<a id="sym-1278159"></a>

## FDatasmithMaterialExpressionGenericImpl::ResetExpressionImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 497 · function

```
void FDatasmithMaterialExpressionGenericImpl::ResetExpressionImpl()
```

AST · строки 497–502

```
499 Вызывает Inputs.Empty()
500 Записывает в ExpressionName значение FString()
501 Вызывает Properties.Empty()
```

<a id="sym-1278160"></a>

## FDatasmithMaterialExpressionGenericImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 504 · function

```
FMD5Hash FDatasmithMaterialExpressionGenericImpl::CalculateElementHash(bool bForce)
```

AST · строки 504–522

```
506 Если (ElementHash.IsValid() && !bForce)
508   Возвращает ElementHash
511 Объявляет — FMD5 MD5;
513 Объявляет — FMD5Hash BaseHash = ComputeHash();
514 Вызывает MD5.Update(BaseHash.GetBytes(), BaseHash.GetSize())
516 Вызывает FDatasmithExpressionUtils::UpdateHashWithArray(MD5, Inputs)
517 Вызывает FDatasmithExpressionUtils::UpdateHashWithString(MD5, ExpressionName)
518 Вызывает FDatasmithExpressionUtils::UpdateHashWithArray(MD5, Properties)
520 Вызывает ElementHash.Set(MD5)
521 Возвращает ElementHash
```

<a id="sym-1278161"></a>

## FDatasmithMaterialExpressionFunctionCallImpl::FDatasmithMaterialExpressionFunctionCallImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 534 · function

```
FDatasmithMaterialExpressionFunctionCallImpl::FDatasmithMaterialExpressionFunctionCallImpl()
```

AST · строки 534–539

```
535 Инициализирует — : FDatasmithMaterialExpressionImpl< IDatasmithMaterialExpressionFunctionCall >( EDatasmithMaterialExpressionType::FunctionCall )
537 Вызывает RegisterReferenceProxy( Inputs, "Inputs" )
538 Вызывает Store.RegisterParameter( FunctionPathName, "FunctionPathName" )
```

<a id="sym-1278162"></a>

## FDatasmithMaterialExpressionFunctionCallImpl::SetFunctionPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 541 · function

```
void FDatasmithMaterialExpressionFunctionCallImpl::SetFunctionPathName(const TCHAR * InFunctionPathName)
```

Выполняет присваивание FunctionPathName из InFunctionPathName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 541–541

```
541 Записывает в FunctionPathName значение InFunctionPathName
```

<a id="sym-1278163"></a>

## FDatasmithMaterialExpressionFunctionCallImpl::GetFunctionPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 542 · function

```
const TCHAR * FDatasmithMaterialExpressionFunctionCallImpl::GetFunctionPathName() const
```

AST · строки 542–542

```
542 Возвращает *FunctionPathName.Get()
```

<a id="sym-1278164"></a>

## FDatasmithMaterialExpressionFunctionCallImpl::GetInputCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 544 · function

```
int32 FDatasmithMaterialExpressionFunctionCallImpl::GetInputCount() const
```

Возвращает результат Inputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 544–544

```
544 Возвращает Inputs.Num()
```

<a id="sym-1278165"></a>

## FDatasmithMaterialExpressionFunctionCallImpl::GetInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 545 · function

```
IDatasmithExpressionInput * FDatasmithMaterialExpressionFunctionCallImpl::GetInput(int32 Index)
```

AST · строки 545–553

```
547 Цикл с условием — while (!Inputs.IsValidIndex( Index ))
549   Вызывает Inputs.Add( MakeShared< FDatasmithExpressionInputImpl >( *FString::FromInt( Inputs.Num() ) ) )
552 Возвращает Inputs[Index].Get()
```

<a id="sym-1278166"></a>

## FDatasmithMaterialExpressionFunctionCallImpl::GetInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 555 · function

```
const IDatasmithExpressionInput * FDatasmithMaterialExpressionFunctionCallImpl::GetInput(int32 Index) const
```

AST · строки 555–555

```
555 Возвращает Inputs.IsValidIndex( Index ) ? Inputs[Index].Get() : nullptr
```

<a id="sym-1278167"></a>

## FDatasmithMaterialExpressionFunctionCallImpl::ResetExpressionImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 557 · function

```
void FDatasmithMaterialExpressionFunctionCallImpl::ResetExpressionImpl()
```

AST · строки 557–561

```
559 Вызывает Inputs.Empty()
560 Записывает в FunctionPathName значение FString()
```

<a id="sym-1278168"></a>

## FDatasmithMaterialExpressionFunctionCallImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 563 · function

```
FMD5Hash FDatasmithMaterialExpressionFunctionCallImpl::CalculateElementHash(bool bForce)
```

AST · строки 563–580

```
565 Если (ElementHash.IsValid() && !bForce)
567   Возвращает ElementHash
570 Объявляет — FMD5 MD5;
572 Объявляет — FMD5Hash BaseHash = ComputeHash();
573 Вызывает MD5.Update(BaseHash.GetBytes(), BaseHash.GetSize())
575 Вызывает FDatasmithExpressionUtils::UpdateHashWithArray(MD5, Inputs)
576 Вызывает FDatasmithExpressionUtils::UpdateHashWithString(MD5, FunctionPathName)
578 Вызывает ElementHash.Set(MD5)
579 Возвращает ElementHash
```

<a id="sym-1278169"></a>

## FDatasmithMaterialExpressionCustomImpl::FDatasmithMaterialExpressionCustomImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 590 · prototype

```
FDatasmithMaterialExpressionCustomImpl::FDatasmithMaterialExpressionCustomImpl()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278066)

<a id="sym-1278170"></a>

## FDatasmithMaterialExpressionCustomImpl::GetInputCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 592 · function

```
int32 FDatasmithMaterialExpressionCustomImpl::GetInputCount() const
```

Возвращает результат Inputs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 592–592

```
592 Возвращает Inputs.Num()
```

<a id="sym-1278171"></a>

## FDatasmithMaterialExpressionCustomImpl::GetInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 593 · prototype

```
IDatasmithExpressionInput * FDatasmithMaterialExpressionCustomImpl::GetInput(int32 Index)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278067)

<a id="sym-1278172"></a>

## FDatasmithMaterialExpressionCustomImpl::GetInput

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 594 · function

```
const IDatasmithExpressionInput * FDatasmithMaterialExpressionCustomImpl::GetInput(int32 Index) const
```

AST · строки 594–594

```
594 Возвращает Inputs.IsValidIndex( Index ) ? Inputs[Index].Get() : nullptr
```

<a id="sym-1278173"></a>

## FDatasmithMaterialExpressionCustomImpl::SetCode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 596 · function

```
void FDatasmithMaterialExpressionCustomImpl::SetCode(const TCHAR * InCode)
```

Выполняет присваивание Code из InCode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 596–596

```
596 Записывает в Code значение InCode
```

<a id="sym-1278174"></a>

## FDatasmithMaterialExpressionCustomImpl::GetCode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 597 · function

```
const TCHAR * FDatasmithMaterialExpressionCustomImpl::GetCode() const
```

AST · строки 597–597

```
597 Возвращает *Code.Get()
```

<a id="sym-1278175"></a>

## FDatasmithMaterialExpressionCustomImpl::SetDescription

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 599 · function

```
void FDatasmithMaterialExpressionCustomImpl::SetDescription(const TCHAR * InDescription)
```

Выполняет присваивание Description из InDescription. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 599–599

```
599 Записывает в Description значение InDescription
```

<a id="sym-1278176"></a>

## FDatasmithMaterialExpressionCustomImpl::GetDescription

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 600 · function

```
const TCHAR * FDatasmithMaterialExpressionCustomImpl::GetDescription() const
```

AST · строки 600–600

```
600 Возвращает *Description.Get()
```

<a id="sym-1278177"></a>

## FDatasmithMaterialExpressionCustomImpl::SetOutputType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 602 · function

```
void FDatasmithMaterialExpressionCustomImpl::SetOutputType(EDatasmithShaderDataType InOutputType)
```

Выполняет присваивание OutputType из InOutputType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 602–602

```
602 Записывает в OutputType значение InOutputType
```

<a id="sym-1278178"></a>

## FDatasmithMaterialExpressionCustomImpl::GetOutputType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 603 · function

```
EDatasmithShaderDataType FDatasmithMaterialExpressionCustomImpl::GetOutputType() const
```

AST · строки 603–603

```
603 Возвращает OutputType
```

<a id="sym-1278179"></a>

## FDatasmithMaterialExpressionCustomImpl::GetIncludeFilePathCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 605 · function

```
int32 FDatasmithMaterialExpressionCustomImpl::GetIncludeFilePathCount() const
```

AST · строки 605–605

```
605 Возвращает IncludeFilePaths.Get().Num()
```

<a id="sym-1278180"></a>

## FDatasmithMaterialExpressionCustomImpl::AddIncludeFilePath

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 606 · function

```
void FDatasmithMaterialExpressionCustomImpl::AddIncludeFilePath(const TCHAR * Path)
```

AST · строки 606–606

```
606 Вызывает IncludeFilePaths.Get().Add(Path)
```

<a id="sym-1278181"></a>

## FDatasmithMaterialExpressionCustomImpl::GetIncludeFilePath

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 607 · function

```
const TCHAR * FDatasmithMaterialExpressionCustomImpl::GetIncludeFilePath(int32 Index) const
```

AST · строки 607–607

```
607 Возвращает IncludeFilePaths.Get().IsValidIndex(Index) ? *IncludeFilePaths.Get()[Index] : TEXT("")
```

<a id="sym-1278182"></a>

## FDatasmithMaterialExpressionCustomImpl::GetAdditionalDefineCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 609 · function

```
int32 FDatasmithMaterialExpressionCustomImpl::GetAdditionalDefineCount() const
```

AST · строки 609–609

```
609 Возвращает Defines.Get().Num()
```

<a id="sym-1278183"></a>

## FDatasmithMaterialExpressionCustomImpl::AddAdditionalDefine

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 610 · function

```
void FDatasmithMaterialExpressionCustomImpl::AddAdditionalDefine(const TCHAR * Define)
```

AST · строки 610–610

```
610 Вызывает Defines.Get().Add(Define)
```

<a id="sym-1278184"></a>

## FDatasmithMaterialExpressionCustomImpl::GetAdditionalDefine

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 611 · function

```
const TCHAR * FDatasmithMaterialExpressionCustomImpl::GetAdditionalDefine(int32 Index) const
```

AST · строки 611–611

```
611 Возвращает Defines.Get().IsValidIndex(Index) ? *Defines.Get()[Index] : TEXT("")
```

<a id="sym-1278185"></a>

## FDatasmithMaterialExpressionCustomImpl::GetArgumentNameCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 613 · function

```
int32 FDatasmithMaterialExpressionCustomImpl::GetArgumentNameCount() const
```

AST · строки 613–613

```
613 Возвращает ArgNames.Get().Num()
```

<a id="sym-1278186"></a>

## FDatasmithMaterialExpressionCustomImpl::SetArgumentName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 614 · prototype

```
void FDatasmithMaterialExpressionCustomImpl::SetArgumentName(int32 ArgIndex,const TCHAR * ArgName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278068)

<a id="sym-1278187"></a>

## FDatasmithMaterialExpressionCustomImpl::GetArgumentName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 615 · function

```
const TCHAR * FDatasmithMaterialExpressionCustomImpl::GetArgumentName(int32 Index) const
```

AST · строки 615–615

```
615 Возвращает ArgNames.Get().IsValidIndex(Index) ? *ArgNames.Get()[Index] : TEXT("")
```

<a id="sym-1278188"></a>

## FDatasmithMaterialExpressionCustomImpl::ResetExpressionImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 617 · function

```
void FDatasmithMaterialExpressionCustomImpl::ResetExpressionImpl()
```

AST · строки 617–626

```
619 Записывает в Code значение FString()
620 Записывает в Description значение FString()
621 Записывает в OutputType значение EDatasmithShaderDataType::Float1
622 Вызывает IncludeFilePaths.Get().Empty()
623 Вызывает Defines.Get().Empty()
624 Вызывает ArgNames.Get().Empty()
625 Вызывает Inputs.Empty()
```

<a id="sym-1278189"></a>

## FDatasmithMaterialExpressionCustomImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 628 · function

```
FMD5Hash FDatasmithMaterialExpressionCustomImpl::CalculateElementHash(bool bForce)
```

AST · строки 628–650

```
630 Если (ElementHash.IsValid() && !bForce)
632   Возвращает ElementHash
635 Объявляет — FMD5 MD5;
637 Объявляет — FMD5Hash BaseHash = ComputeHash();
638 Вызывает MD5.Update(BaseHash.GetBytes(), BaseHash.GetSize())
640 Вызывает FDatasmithExpressionUtils::UpdateHashWithString(MD5, Code)
641 Вызывает FDatasmithExpressionUtils::UpdateHashWithString(MD5, Description)
642 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&OutputType), sizeof(OutputType))
643 Вызывает FDatasmithExpressionUtils::UpdateHashWithStrings(MD5, IncludeFilePaths)
644 Вызывает FDatasmithExpressionUtils::UpdateHashWithStrings(MD5, Defines)
645 Вызывает FDatasmithExpressionUtils::UpdateHashWithStrings(MD5, ArgNames)
646 Вызывает FDatasmithExpressionUtils::UpdateHashWithArray(MD5, Inputs)
648 Вызывает ElementHash.Set(MD5)
649 Возвращает ElementHash
```

<a id="sym-1278190"></a>

## FDatasmithUEPbrMaterialElementImpl::FDatasmithUEPbrMaterialElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 665 · prototype

```
UE_API FDatasmithUEPbrMaterialElementImpl::FDatasmithUEPbrMaterialElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278057)

<a id="sym-1278191"></a>

## FDatasmithUEPbrMaterialElementImpl::~FDatasmithUEPbrMaterialElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 666 · prototype

```
FDatasmithUEPbrMaterialElementImpl::~FDatasmithUEPbrMaterialElementImpl()
```

Явное объявление · строки 666–666

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1278192"></a>

## FDatasmithUEPbrMaterialElementImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 668 · prototype

```
UE_API FMD5Hash FDatasmithUEPbrMaterialElementImpl::CalculateElementHash(bool bForce)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278058)

<a id="sym-1278193"></a>

## FDatasmithUEPbrMaterialElementImpl::GetBaseColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 670 · function

```
IDatasmithExpressionInput & FDatasmithUEPbrMaterialElementImpl::GetBaseColor()
```

Границы Ctags · строки 670–670

```
670 Возвращает *BaseColor.Edit()
```

<a id="sym-1278194"></a>

## FDatasmithUEPbrMaterialElementImpl::GetMetallic

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 671 · function

```
IDatasmithExpressionInput & FDatasmithUEPbrMaterialElementImpl::GetMetallic()
```

Границы Ctags · строки 671–671

```
671 Возвращает *Metallic.Edit()
```

<a id="sym-1278195"></a>

## FDatasmithUEPbrMaterialElementImpl::GetSpecular

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 672 · function

```
IDatasmithExpressionInput & FDatasmithUEPbrMaterialElementImpl::GetSpecular()
```

Границы Ctags · строки 672–672

```
672 Возвращает *Specular.Edit()
```

<a id="sym-1278196"></a>

## FDatasmithUEPbrMaterialElementImpl::GetRoughness

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 673 · function

```
IDatasmithExpressionInput & FDatasmithUEPbrMaterialElementImpl::GetRoughness()
```

Границы Ctags · строки 673–673

```
673 Возвращает *Roughness.Edit()
```

<a id="sym-1278197"></a>

## FDatasmithUEPbrMaterialElementImpl::GetEmissiveColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 674 · function

```
IDatasmithExpressionInput & FDatasmithUEPbrMaterialElementImpl::GetEmissiveColor()
```

Границы Ctags · строки 674–674

```
674 Возвращает *EmissiveColor.Edit()
```

<a id="sym-1278198"></a>

## FDatasmithUEPbrMaterialElementImpl::GetOpacity

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 675 · function

```
IDatasmithExpressionInput & FDatasmithUEPbrMaterialElementImpl::GetOpacity()
```

Границы Ctags · строки 675–675

```
675 Возвращает *Opacity.Edit()
```

<a id="sym-1278199"></a>

## FDatasmithUEPbrMaterialElementImpl::GetNormal

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 676 · function

```
IDatasmithExpressionInput & FDatasmithUEPbrMaterialElementImpl::GetNormal()
```

Границы Ctags · строки 676–676

```
676 Возвращает *Normal.Edit()
```

<a id="sym-1278200"></a>

## FDatasmithUEPbrMaterialElementImpl::GetRefraction

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 677 · function

```
IDatasmithExpressionInput & FDatasmithUEPbrMaterialElementImpl::GetRefraction()
```

Границы Ctags · строки 677–677

```
677 Возвращает *Refraction.Edit()
```

<a id="sym-1278201"></a>

## FDatasmithUEPbrMaterialElementImpl::GetAmbientOcclusion

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 678 · function

```
IDatasmithExpressionInput & FDatasmithUEPbrMaterialElementImpl::GetAmbientOcclusion()
```

Границы Ctags · строки 678–678

```
678 Возвращает *AmbientOcclusion.Edit()
```

<a id="sym-1278202"></a>

## FDatasmithUEPbrMaterialElementImpl::GetClearCoat

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 679 · function

```
IDatasmithExpressionInput & FDatasmithUEPbrMaterialElementImpl::GetClearCoat()
```

Границы Ctags · строки 679–679

```
679 Возвращает *ClearCoat.Edit()
```

<a id="sym-1278203"></a>

## FDatasmithUEPbrMaterialElementImpl::GetClearCoatRoughness

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 680 · function

```
IDatasmithExpressionInput & FDatasmithUEPbrMaterialElementImpl::GetClearCoatRoughness()
```

Границы Ctags · строки 680–680

```
680 Возвращает *ClearCoatRoughness.Edit()
```

<a id="sym-1278204"></a>

## FDatasmithUEPbrMaterialElementImpl::GetWorldPositionOffset

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 681 · function

```
IDatasmithExpressionInput & FDatasmithUEPbrMaterialElementImpl::GetWorldPositionOffset()
```

Границы Ctags · строки 681–681

```
681 Возвращает *WorldPositionOffset.Edit()
```

<a id="sym-1278205"></a>

## FDatasmithUEPbrMaterialElementImpl::GetMaterialAttributes

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 682 · function

```
IDatasmithExpressionInput & FDatasmithUEPbrMaterialElementImpl::GetMaterialAttributes()
```

Границы Ctags · строки 682–682

```
682 Возвращает *MaterialAttributes.Edit()
```

<a id="sym-1278206"></a>

## FDatasmithUEPbrMaterialElementImpl::GetBlendMode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 684 · function

```
int FDatasmithUEPbrMaterialElementImpl::GetBlendMode() const
```

AST · строки 684–684

```
684 Возвращает BlendMode
```

<a id="sym-1278207"></a>

## FDatasmithUEPbrMaterialElementImpl::SetBlendMode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 685 · function

```
void FDatasmithUEPbrMaterialElementImpl::SetBlendMode(int InBlendMode)
```

Выполняет присваивание BlendMode из InBlendMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 685–685

```
685 Записывает в BlendMode значение InBlendMode
```

<a id="sym-1278208"></a>

## FDatasmithUEPbrMaterialElementImpl::GetTwoSided

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 687 · function

```
bool FDatasmithUEPbrMaterialElementImpl::GetTwoSided() const
```

AST · строки 687–687

```
687 Возвращает bTwoSided
```

<a id="sym-1278209"></a>

## FDatasmithUEPbrMaterialElementImpl::SetTwoSided

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 688 · function

```
void FDatasmithUEPbrMaterialElementImpl::SetTwoSided(bool bInTwoSided)
```

Выполняет присваивание bTwoSided из bInTwoSided. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 688–688

```
688 Записывает в bTwoSided значение bInTwoSided
```

<a id="sym-1278210"></a>

## FDatasmithUEPbrMaterialElementImpl::GetIsThinSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 690 · function

```
bool FDatasmithUEPbrMaterialElementImpl::GetIsThinSurface() const
```

AST · строки 690–690

```
690 Возвращает bIsThinSurface
```

<a id="sym-1278211"></a>

## FDatasmithUEPbrMaterialElementImpl::SetIsThinSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 691 · function

```
void FDatasmithUEPbrMaterialElementImpl::SetIsThinSurface(bool bInIsThinSurface)
```

Выполняет присваивание bIsThinSurface из bInIsThinSurface. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 691–691

```
691 Записывает в bIsThinSurface значение bInIsThinSurface
```

<a id="sym-1278212"></a>

## FDatasmithUEPbrMaterialElementImpl::GetUseMaterialAttributes

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 693 · function

```
bool FDatasmithUEPbrMaterialElementImpl::GetUseMaterialAttributes() const
```

AST · строки 693–693

```
693 Возвращает bUseMaterialAttributes
```

<a id="sym-1278213"></a>

## FDatasmithUEPbrMaterialElementImpl::SetUseMaterialAttributes

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 694 · function

```
void FDatasmithUEPbrMaterialElementImpl::SetUseMaterialAttributes(bool bInUseMaterialAttributes)
```

Выполняет присваивание bUseMaterialAttributes из bInUseMaterialAttributes. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 694–694

```
694 Записывает в bUseMaterialAttributes значение bInUseMaterialAttributes
```

<a id="sym-1278214"></a>

## FDatasmithUEPbrMaterialElementImpl::GetMaterialFunctionOnly

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 696 · function

```
bool FDatasmithUEPbrMaterialElementImpl::GetMaterialFunctionOnly() const
```

AST · строки 696–696

```
696 Возвращает bMaterialFunctionOnly
```

<a id="sym-1278215"></a>

## FDatasmithUEPbrMaterialElementImpl::SetMaterialFunctionOnly

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 697 · function

```
void FDatasmithUEPbrMaterialElementImpl::SetMaterialFunctionOnly(bool bInMaterialFunctionOnly)
```

Выполняет присваивание bMaterialFunctionOnly из bInMaterialFunctionOnly. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 697–697

```
697 Записывает в bMaterialFunctionOnly значение bInMaterialFunctionOnly
```

<a id="sym-1278216"></a>

## FDatasmithUEPbrMaterialElementImpl::GetOpacityMaskClipValue

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 699 · function

```
float FDatasmithUEPbrMaterialElementImpl::GetOpacityMaskClipValue() const
```

AST · строки 699–699

```
699 Возвращает OpacityMaskClipValue
```

<a id="sym-1278217"></a>

## FDatasmithUEPbrMaterialElementImpl::SetOpacityMaskClipValue

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 700 · function

```
void FDatasmithUEPbrMaterialElementImpl::SetOpacityMaskClipValue(float InClipValue)
```

Выполняет присваивание OpacityMaskClipValue из InClipValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 700–700

```
700 Записывает в OpacityMaskClipValue значение InClipValue
```

<a id="sym-1278218"></a>

## FDatasmithUEPbrMaterialElementImpl::GetTranslucencyLightingMode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 702 · function

```
int FDatasmithUEPbrMaterialElementImpl::GetTranslucencyLightingMode() const
```

AST · строки 702–702

```
702 Возвращает TranslucencyLightingMode
```

<a id="sym-1278219"></a>

## FDatasmithUEPbrMaterialElementImpl::SetTranslucencyLightingMode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 703 · function

```
void FDatasmithUEPbrMaterialElementImpl::SetTranslucencyLightingMode(int InMode)
```

Выполняет присваивание TranslucencyLightingMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 703–703

```
703 Записывает в TranslucencyLightingMode значение InMode
```

<a id="sym-1278220"></a>

## FDatasmithUEPbrMaterialElementImpl::GetExpressionsCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 705 · function

```
int32 FDatasmithUEPbrMaterialElementImpl::GetExpressionsCount() const
```

AST · строки 705–705

```
705 Возвращает Expressions.View().Num()
```

<a id="sym-1278221"></a>

## FDatasmithUEPbrMaterialElementImpl::GetExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 706 · prototype

```
UE_API IDatasmithMaterialExpression * FDatasmithUEPbrMaterialElementImpl::GetExpression(int32 Index)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278060)

<a id="sym-1278222"></a>

## FDatasmithUEPbrMaterialElementImpl::GetExpressionIndex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 707 · prototype

```
UE_API int32 FDatasmithUEPbrMaterialElementImpl::GetExpressionIndex(const IDatasmithMaterialExpression * Expression) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278061)

<a id="sym-1278223"></a>

## FDatasmithUEPbrMaterialElementImpl::AddMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 709 · prototype

```
UE_API IDatasmithMaterialExpression * FDatasmithUEPbrMaterialElementImpl::AddMaterialExpression(const EDatasmithMaterialExpressionType ExpressionType)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278062)

<a id="sym-1278224"></a>

## FDatasmithUEPbrMaterialElementImpl::ResetExpressionGraph

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 711 · prototype

```
UE_API void FDatasmithUEPbrMaterialElementImpl::ResetExpressionGraph(bool bRemoveAllExpressions)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278063)

<a id="sym-1278225"></a>

## FDatasmithUEPbrMaterialElementImpl::SetParentLabel

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 713 · function

```
void FDatasmithUEPbrMaterialElementImpl::SetParentLabel(const TCHAR * InParentLabel)
```

Выполняет присваивание ParentLabel из InParentLabel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 713–713

```
713 Записывает в ParentLabel значение InParentLabel
```

<a id="sym-1278226"></a>

## FDatasmithUEPbrMaterialElementImpl::GetParentLabel

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 714 · prototype

```
UE_API const TCHAR * FDatasmithUEPbrMaterialElementImpl::GetParentLabel() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278064)

<a id="sym-1278227"></a>

## FDatasmithUEPbrMaterialElementImpl::SetShadingModel

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 716 · function

```
void FDatasmithUEPbrMaterialElementImpl::SetShadingModel(const EDatasmithShadingModel InShadingModel)
```

Выполняет присваивание ShadingModel из InShadingModel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 716–716

```
716 Записывает в ShadingModel значение InShadingModel
```

<a id="sym-1278228"></a>

## FDatasmithUEPbrMaterialElementImpl::GetShadingModel

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 717 · function

```
EDatasmithShadingModel FDatasmithUEPbrMaterialElementImpl::GetShadingModel() const
```

AST · строки 717–717

```
717 Возвращает ShadingModel
```

<a id="sym-1278229"></a>

## FDatasmithUEPbrMaterialElementImpl::CustomSerialize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 719 · prototype

```
UE_API void FDatasmithUEPbrMaterialElementImpl::CustomSerialize(class DirectLink::FSnapshotProxy & Ar)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278065)

<a id="sym-1278230"></a>

## FDatasmithMaterialExpressionImpl::FDatasmithMaterialExpressionImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 752 · function

```
FDatasmithMaterialExpressionImpl::FDatasmithMaterialExpressionImpl(EDatasmithMaterialExpressionType InSubType)
```

AST · строки 752–758

```
753 Инициализирует — : FDatasmithElementImpl< InterfaceType >( nullptr, EDatasmithElementType::MaterialExpression, (uint64)InSubType ) , DefaultOutputIndex( 0 )
756 Вызывает this->RegisterReferenceProxy( Outputs, "Outputs" )
757 Вызывает this->Store.RegisterParameter( DefaultOutputIndex, "DefaultOutputIndex" )
```

<a id="sym-1278231"></a>

## FDatasmithMaterialExpressionImpl::ConnectExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 761 · function

```
void FDatasmithMaterialExpressionImpl::ConnectExpression(IDatasmithExpressionInput & ExpressionInput,int32 InOutputIndex)
```

AST · строки 761–775

```
763 Цикл с условием — while ( !Outputs.IsValidIndex( InOutputIndex ) && InOutputIndex >= 0 )
765   Вызывает Outputs.Add( MakeShared<FDatasmithExpressionOutputImpl>( TEXT( "Ouput" ) ) )
768 Объявляет — int32 OutputIndex = Outputs.IsValidIndex( InOutputIndex ) ? InOutputIndex : INDEX_NONE;
770 Если ( OutputIndex != INDEX_NONE )
772   Вызывает ExpressionInput.SetExpression( this )
773   Вызывает ExpressionInput.SetOutputIndex( OutputIndex )
```

<a id="sym-1278232"></a>

## FDatasmithMaterialExpressionImpl::ResetExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialElementsImpl.h, строка 778 · function

```
void FDatasmithMaterialExpressionImpl::ResetExpression()
```

AST · строки 778–791

```
781 Вызывает ResetExpressionImpl()
783 Записывает в this->Label значение FString()
784 Записывает в this->ElementHash значение FMD5Hash()
786 Цикл — for ( int InputIndex = 0; InputIndex < GetInputCount(); ++InputIndex )
788   Объявляет — IDatasmithExpressionInput* Input = GetInput( InputIndex );
789   Вызывает Input->SetExpression( nullptr )
```

<a id="sym-1278233"></a>

## DatasmithMaterialsUtilsInternal::SetupUVEdit

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialsUtils.cpp, строка 9 · function

```
void DatasmithMaterialsUtilsInternal::SetupUVEdit(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,IDatasmithExpressionInput & UVCoordinatesInput,const DatasmithMaterialsUtils::FUVEditParameters & UVParameters)
```

AST · строки 9–96

```
11 Объявляет — IDatasmithMaterialExpressionTextureCoordinate* TextureCoordinateExpression = nullptr;
12 Если ( UVParameters.ChannelIndex != 0)
14   Записывает в TextureCoordinateExpression значение MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionTextureCoordinate >()
15   Вызывает TextureCoordinateExpression->SetCoordinateIndex( UVParameters.ChannelIndex )
19 Объявляет — float WRotation = UVParameters.RotationAngle / 360.f;
21 Объявляет — IDatasmithMaterialExpressionFunctionCall* UVEditExpression = nullptr;
22 Если ( !UVParameters.UVTiling.Equals( FVector2D::UnitVector ) || !UVParameters.UVOffset.IsNearlyZero() || !FMath::IsNearlyZero( WRotation ) || UVParameters.bMirrorU || UVParameters.bMirrorV )
24   Записывает в UVEditExpression значение MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionFunctionCall >()
25   Вызывает UVEditExpression->SetFunctionPathName( TEXT("/DatasmithContent/Materials/UVEdit.UVEdit") )
27   Вызывает UVEditExpression->ConnectExpression( UVCoordinatesInput )
30   Объявляет — IDatasmithMaterialExpressionBool* MirrorUFlag = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionBool >();
31   Вызывает MirrorUFlag->SetName( TEXT("Mirror U") )
32   Записывает в MirrorUFlag->GetBool() значение ( UVParameters.bMirrorU )
34   Вызывает MirrorUFlag->ConnectExpression( *UVEditExpression->GetInput(3) )
36   Объявляет — IDatasmithMaterialExpressionBool* MirrorVFlag = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionBool >();
37   Вызывает MirrorVFlag->SetName( TEXT("Mirror V") )
38   Записывает в MirrorVFlag->GetBool() значение ( UVParameters.bMirrorV )
40   Вызывает MirrorVFlag->ConnectExpression( *UVEditExpression->GetInput(4) )
43   Объявляет — IDatasmithMaterialExpressionColor* TilingValue = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionColor >();
44   Вызывает TilingValue->SetName( TEXT("UV Tiling") )
45   Записывает в TilingValue->GetColor() значение FLinearColor( UVParameters.UVTiling.X, UVParameters.UVTiling.Y, 0.f )
47   Вызывает TilingValue->ConnectExpression( *UVEditExpression->GetInput(2) )
49   Объявляет — IDatasmithMaterialExpressionColor* OffsetValue = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionColor >();
50   Вызывает OffsetValue->SetName( TEXT("UV Offset") )
51   Записывает в OffsetValue->GetColor() значение FLinearColor( UVParameters.UVOffset.X, UVParameters.UVOffset.Y, 0.f )
53   Вызывает OffsetValue->ConnectExpression( *UVEditExpression->GetInput(7) )
55   Объявляет — IDatasmithMaterialExpressionColor* TilingPivot = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionColor >();
56   Вызывает TilingPivot->SetName( TEXT("Tiling Pivot") )
57   Записывает в TilingPivot->GetColor() значение UVParameters.bIsUsingRealWorldScale && !MirrorUFlag->GetBool() ? FLinearColor( 0.5f, 0.5f, 0.f ) : FLinearColor( 0.f, 0.5f, 0.f )
59   Вызывает TilingPivot->ConnectExpression( *UVEditExpression->GetInput(1) )
62   Если ( !FMath::IsNearlyZero( WRotation ) )
64     Объявляет — IDatasmithMaterialExpressionScalar* RotationValue = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionScalar >();
65     Вызывает RotationValue->SetName( TEXT("W Rotation") )
66     Записывает в RotationValue->GetScalar() значение WRotation
68     Вызывает RotationValue->ConnectExpression( *UVEditExpression->GetInput(6) )
70     Объявляет — IDatasmithMaterialExpressionColor* RotationPivot = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionColor >();
71     Вызывает RotationPivot->SetName( TEXT("Rotation Pivot") )
72     Записывает в RotationPivot->GetColor() значение UVParameters.bIsUsingRealWorldScale ? FLinearColor( 0.5f, 0.5f, 0.f ) : FLinearColor( UVParameters.RotationPivot )
74     Вызывает RotationPivot->ConnectExpression( *UVEditExpression->GetInput(5) )
78   Если ( !TextureCoordinateExpression )
80     Записывает в TextureCoordinateExpression значение MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionTextureCoordinate >()
81     Вызывает TextureCoordinateExpression->SetCoordinateIndex( 0 )
85 Если ( TextureCoordinateExpression )
87   Если ( UVEditExpression )
89     Вызывает TextureCoordinateExpression->ConnectExpression( *UVEditExpression->GetInput( 0 ) )
91   Иначе
93     Вызывает TextureCoordinateExpression->ConnectExpression( UVCoordinatesInput )
```

<a id="sym-1278234"></a>

## DatasmithMaterialsUtils::CreateTextureExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialsUtils.cpp, строка 99 · function

```
IDatasmithMaterialExpressionTexture * DatasmithMaterialsUtils::CreateTextureExpression(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const TCHAR * ParameterName,const TCHAR * TextureMapPath,const FUVEditParameters & UVParameters)
```

AST · строки 99–113

```
101 Объявляет — IDatasmithMaterialExpressionTexture* Expression = nullptr;
102 Если ( TextureMapPath )
104   Записывает в Expression значение MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionTexture >()
105   Вызывает Expression->SetName( ParameterName )
107   Объявляет — IDatasmithMaterialExpressionTexture* Texture = static_cast< IDatasmithMaterialExpressionTexture* >( Expression );
108   Вызывает Texture->SetTexturePathName( TextureMapPath )
110   Вызывает DatasmithMaterialsUtilsInternal::SetupUVEdit( MaterialElement, Texture->GetInputCoordinate(), UVParameters )
112 Возвращает Expression
```

<a id="sym-1278235"></a>

## DatasmithMaterialsUtils::CreateWeightedMaterialExpression

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialsUtils.cpp, строка 115 · function

```
IDatasmithMaterialExpression * DatasmithMaterialsUtils::CreateWeightedMaterialExpression(const TSharedRef<IDatasmithUEPbrMaterialElement> & MaterialElement,const TCHAR * ParameterName,TOptional<FLinearColor> Color,TOptional<float> Scalar,IDatasmithMaterialExpression * Expression,float Weight,EDatasmithTextureMode TextureMode)
```

AST · строки 115–201

```
117 Если ( !Expression || !FMath::IsNearlyEqual( Weight, 1.f ) )
119   Если ( Expression )
121     Если ( TextureMode == EDatasmithTextureMode::Bump || TextureMode == EDatasmithTextureMode::Normal )
123       Объявляет — IDatasmithMaterialExpressionFunctionCall* FlattenNormal = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionFunctionCall >();
124       Вызывает FlattenNormal->SetFunctionPathName( TEXT("/Engine/Functions/Engine_MaterialFunctions01/Texturing/FlattenNormal") )
126       Вызывает Expression->ConnectExpression( *FlattenNormal->GetInput(0) )
128       Объявляет — IDatasmithMaterialExpressionScalar* Flatness = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionScalar >();
129       Вызывает Flatness->SetName( TEXT("Normal Flatness") )
130       Записывает в Flatness->GetScalar() значение 1.f - Weight
132       Вызывает Flatness->ConnectExpression( *FlattenNormal->GetInput(1) )
134       Записывает в Expression значение FlattenNormal
136     Иначе
138       Объявляет — IDatasmithMaterialExpression* ValueExpression = nullptr;
140       Если ( Color )
142         Объявляет — IDatasmithMaterialExpressionColor* ColorExpression = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionColor >();
143         Вызывает ColorExpression->SetName( ParameterName )
144         Записывает в ColorExpression->GetColor() значение Color.GetValue()
146         Записывает в ValueExpression значение ColorExpression
148       Иначе
148         Если ( Scalar )
150           Объявляет — IDatasmithMaterialExpressionScalar* ScalarExpression = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionScalar >();
151           Вызывает ScalarExpression->SetName( ParameterName )
152           Записывает в ScalarExpression->GetScalar() значение Scalar.GetValue()
154           Записывает в ValueExpression значение ScalarExpression
157       Объявляет — IDatasmithMaterialExpressionGeneric* MapWeightLerp = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionGeneric >();
158       Вызывает MapWeightLerp->SetExpressionName( TEXT("LinearInterpolate") )
160       Объявляет — IDatasmithMaterialExpressionScalar* MapWeight = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionScalar >();
161       Вызывает MapWeight->SetName( TEXT("Map Weight") )
162       Записывает в MapWeight->GetScalar() значение Weight
164       Если ( ValueExpression )
166         Вызывает ValueExpression->ConnectExpression( *MapWeightLerp->GetInput(0) )
169       Вызывает Expression->ConnectExpression( *MapWeightLerp->GetInput(1) )
170       Вызывает MapWeight->ConnectExpression( *MapWeightLerp->GetInput(2) )
172       Записывает в Expression значение MapWeightLerp
175   Иначе
177     Объявляет — IDatasmithMaterialExpression* ValueExpression = nullptr;
179     Если ( Color )
181       Объявляет — IDatasmithMaterialExpressionColor* ColorExpression = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionColor >();
182       Вызывает ColorExpression->SetName( ParameterName )
183       Записывает в ColorExpression->GetColor() значение Color.GetValue()
185       Записывает в ValueExpression значение ColorExpression
187     Иначе
187       Если ( Scalar )
189         Объявляет — IDatasmithMaterialExpressionScalar* ScalarExpression = MaterialElement->AddMaterialExpression< IDatasmithMaterialExpressionScalar >();
190         Вызывает ScalarExpression->SetName( ParameterName )
191         Записывает в ScalarExpression->GetScalar() значение Scalar.GetValue()
193         Записывает в ValueExpression значение ScalarExpression
196     Записывает в Expression значение ValueExpression
200 Возвращает Expression
```

<a id="sym-1278236"></a>

## DatasmithMaterialsUtils::TemperatureToColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMaterialsUtils.cpp, строка 203 · function

```
FLinearColor DatasmithMaterialsUtils::TemperatureToColor(float Kelvin)
```

AST · строки 203–240

```
205 Объявляет — float Temp = Kelvin / 100.0f;
206 Объявляет — float Red;
207 Объявляет — float Green;
208 Объявляет — float Blue;
210 Если (Temp <= 66.0f)
212   Записывает в Red значение 255.0f
213   Записывает в Green значение Temp
214   Записывает в Green значение 99.4708025861f * FMath::Loge(Green) - 161.1195681661f
215   Если (Temp <= 19.0f)
217     Записывает в Blue значение 0.0f
219   Иначе
221     Записывает в Blue значение Temp - 10.0f
222     Записывает в Blue значение 138.5177312231f * FMath::Loge(Blue) - 305.0447927307f
225 Иначе
227   Записывает в Red значение Temp - 60.0f
228   Записывает в Red значение 329.698727446f * FMath::Pow(Red, -0.1332047592f)
229   Записывает в Green значение Temp - 60.f
230   Записывает в Green значение 288.1221695283f * FMath::Pow(Green, -0.0755148492f)
231   Записывает в Blue значение 255.0f
234 Объявляет — FLinearColor Color;
235 Записывает в Color.R значение Red / 255.0f
236 Записывает в Color.G значение Green / 255.0f
237 Записывает в Color.B значение Blue / 255.0f
239 Возвращает Color
```

<a id="sym-1278237"></a>

## DatasmithMeshImpl::UpdateMD5SimpleType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 14 · function

```
void DatasmithMeshImpl::UpdateMD5SimpleType(FMD5 & MD5,const T & Value)
```

AST · строки 14–18

```
16 Операция — static_assert(TIsPODType<T>::Value, "Simple type required");
17 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&Value), sizeof(Value))
```

<a id="sym-1278238"></a>

## DatasmithMeshImpl::UpdateMD5Array

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 21 · function

```
void DatasmithMeshImpl::UpdateMD5Array(FMD5 & MD5,TArray<T> Value)
```

AST · строки 21–29

```
23 Операция — static_assert(TIsPODType<T>::Value, "This function requires POD array");
24 Вызывает UpdateMD5SimpleType(MD5, Value.Num())
25 Если (!Value.IsEmpty())
27   Вызывает MD5.Update(reinterpret_cast<const uint8*>(Value.GetData()), Value.GetTypeSize()*Value.Num())
```

<a id="sym-1278239"></a>

## FDatasmithMesh::FDatasmithMeshImpl::FDatasmithMeshImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 37 · prototype

```
FDatasmithMesh::FDatasmithMeshImpl::FDatasmithMeshImpl()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278244)

<a id="sym-1278240"></a>

## FDatasmithMesh::FDatasmithMeshImpl::SetIdInUse

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 39 · prototype

```
void FDatasmithMesh::FDatasmithMeshImpl::SetIdInUse(int32 Id)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278245)

<a id="sym-1278241"></a>

## FDatasmithMesh::FDatasmithMeshImpl::GetIdInUse

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 40 · prototype

```
bool FDatasmithMesh::FDatasmithMeshImpl::GetIdInUse(int32 Id) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278246)

<a id="sym-1278242"></a>

## FDatasmithMesh::FDatasmithMeshImpl::GetMaterialsCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 41 · function

```
int32 FDatasmithMesh::FDatasmithMeshImpl::GetMaterialsCount() const
```

Возвращает результат IdsInUse.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает IdsInUse.Num()
```

<a id="sym-1278243"></a>

## FDatasmithMesh::FDatasmithMeshImpl::CalculateHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 43 · prototype

```
FMD5Hash FDatasmithMesh::FDatasmithMeshImpl::CalculateHash() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278247)

<a id="sym-1278244"></a>

## FDatasmithMesh::FDatasmithMeshImpl::FDatasmithMeshImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 70 · function

```
FDatasmithMesh::FDatasmithMeshImpl::FDatasmithMeshImpl()
```

Границы Ctags · строки 70–74

```
73 Пустое тело функции.
```

<a id="sym-1278245"></a>

## FDatasmithMesh::FDatasmithMeshImpl::SetIdInUse

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 76 · function

```
void FDatasmithMesh::FDatasmithMeshImpl::SetIdInUse(int32 Id)
```

Передаёт управление IdsInUse.Add с аргументами  Id . Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 76–79

```
78 Вызывает IdsInUse.Add( Id )
```

<a id="sym-1278246"></a>

## FDatasmithMesh::FDatasmithMeshImpl::GetIdInUse

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 81 · function

```
bool FDatasmithMesh::FDatasmithMeshImpl::GetIdInUse(int32 Id) const
```

Возвращает результат IdsInUse.Contains с аргументами Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 81–84

```
83 Возвращает IdsInUse.Contains(Id)
```

<a id="sym-1278247"></a>

## FDatasmithMesh::FDatasmithMeshImpl::CalculateHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 86 · function

```
FMD5Hash FDatasmithMesh::FDatasmithMeshImpl::CalculateHash() const
```

Границы Ctags · строки 86–130

```
88 Объявляет — FMD5 MD5;
90 Объявляет — using namespace DatasmithMeshImpl;
92 Вызывает UpdateMD5Array(MD5, Vertices)
93 Вызывает UpdateMD5Array(MD5, Indices)
95 Вызывает UpdateMD5Array(MD5, Normals)
96 Вызывает UpdateMD5Array(MD5, MaterialIndices)
98 Объявляет — int32 UVChannelCount = UVs.Num();
99 Вызывает UpdateMD5SimpleType(MD5, UVChannelCount)
100 Перебор — for (const TArray<FVector2D>& UVChannel: UVs)
102   Вызывает UpdateMD5Array(MD5, UVChannel)
105 Вызывает check(UVChannelCount == UVIndices.Num())
106 Перебор — for (const TArray<int32>& UVChannelIndices: UVIndices)
108   Вызывает UpdateMD5Array(MD5, UVChannelIndices)
111 Вызывает UpdateMD5Array(MD5, FaceSmoothingMasks)
112 Вызывает UpdateMD5Array(MD5, IndicesColor)
113 Вызывает UpdateMD5SimpleType(MD5, LightmapUVChannel)
115 Объявляет — TArray<int32> IdsInUseArray = IdsInUse.Array();
116 Вызывает IdsInUseArray.Sort()
117 Вызывает UpdateMD5Array(MD5, IdsInUseArray)
119 Объявляет — int32 LODCount = LODs.Num();
120 Вызывает UpdateMD5SimpleType(MD5, LODCount)
121 Перебор — for (const FDatasmithMesh& LODMesh : LODs)
123   Объявляет — FMD5Hash LODHash = LODMesh.CalculateHash();
124   Вызывает MD5.Update(LODHash.GetBytes(), LODHash.GetSize())
127 Объявляет — FMD5Hash Hash;
128 Вызывает Hash.Set(MD5)
129 Возвращает Hash
```

<a id="sym-1278248"></a>

## FDatasmithMesh::FDatasmithMesh

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 132 · function

```
FDatasmithMesh::FDatasmithMesh()
```

AST · строки 132–135

```
133 Инициализирует — : Impl( new FDatasmithMeshImpl() )
134 Пустое тело функции.
```

<a id="sym-1278249"></a>

## FDatasmithMesh::~FDatasmithMesh

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 137 · function

```
FDatasmithMesh::~FDatasmithMesh()
```

AST · строки 137–140

```
139 Операция — delete Impl
```

<a id="sym-1278250"></a>

## FDatasmithMesh::FDatasmithMesh

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 142 · function

```
FDatasmithMesh::FDatasmithMesh(const FDatasmithMesh & Other)
```

AST · строки 142–145

```
143 Инициализирует — : Impl( new FDatasmithMeshImpl( *Other.Impl ) )
144 Пустое тело функции.
```

<a id="sym-1278251"></a>

## FDatasmithMesh::FDatasmithMesh

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 147 · function

```
FDatasmithMesh::FDatasmithMesh(FDatasmithMesh && Other)
```

AST · строки 147–151

```
149 Записывает в Impl значение Other.Impl
150 Записывает в Other.Impl значение nullptr
```

<a id="sym-1278252"></a>

## FDatasmithMesh::operator =

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 153 · function

```
FDatasmithMesh & FDatasmithMesh::operator =(const FDatasmithMesh & Other)
```

Границы Ctags · строки 153–159

```
155 Операция — delete Impl
156 Записывает в Impl значение new FDatasmithMeshImpl( *Other.Impl )
158 Возвращает *this
```

<a id="sym-1278253"></a>

## FDatasmithMesh::operator =

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 161 · function

```
FDatasmithMesh & FDatasmithMesh::operator =(FDatasmithMesh && Other)
```

Границы Ctags · строки 161–168

```
163 Операция — delete Impl
164 Записывает в Impl значение Other.Impl
165 Записывает в Other.Impl значение nullptr
167 Возвращает *this
```

<a id="sym-1278254"></a>

## FDatasmithMesh::CalculateHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 170 · function

```
FMD5Hash FDatasmithMesh::CalculateHash() const
```

Возвращает результат Impl->CalculateHash без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–173

```
172 Возвращает Impl->CalculateHash()
```

<a id="sym-1278255"></a>

## FDatasmithMesh::SetName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 176 · function

```
void FDatasmithMesh::SetName(const TCHAR * InName)
```

Выполняет присваивание Impl->Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–179

```
178 Записывает в Impl->Name значение InName
```

<a id="sym-1278256"></a>

## FDatasmithMesh::GetName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 181 · function

```
const TCHAR * FDatasmithMesh::GetName() const
```

AST · строки 181–184

```
183 Возвращает *Impl->Name
```

<a id="sym-1278257"></a>

## FDatasmithMesh::SetFacesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 186 · function

```
void FDatasmithMesh::SetFacesCount(int32 NumFaces)
```

AST · строки 186–205

```
188 Вызывает Impl->Indices.Empty(NumFaces * 3)
189 Вызывает Impl->Indices.Init(0, NumFaces * 3)
191 Вызывает Impl->MaterialIndices.Empty(NumFaces)
192 Вызывает Impl->MaterialIndices.Init(0, NumFaces)
194 Вызывает Impl->Normals.Empty(NumFaces * 3)
195 Вызывает Impl->Normals.Init( FVector3f::ZeroVector, NumFaces * 3 )
197 Вызывает Impl->FaceSmoothingMasks.Empty( NumFaces )
198 Вызывает Impl->FaceSmoothingMasks.AddZeroed( NumFaces )
200 Перебор — for ( TArray< int32 >& UVIndices : Impl->UVIndices )
202   Вызывает UVIndices.Empty( GetFacesCount() * 3 )
203   Вызывает UVIndices.AddZeroed( GetFacesCount() * 3 )
```

<a id="sym-1278258"></a>

## FDatasmithMesh::GetFacesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 207 · function

```
int32 FDatasmithMesh::GetFacesCount() const
```

AST · строки 207–210

```
209 Возвращает Impl->Indices.Num() / 3
```

<a id="sym-1278259"></a>

## FDatasmithMesh::SetFace

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 212 · function

```
void FDatasmithMesh::SetFace(int32 Index,int32 Vertex1,int32 Vertex2,int32 Vertex3,int32 MaterialId)
```

AST · строки 212–225

```
214 Объявляет — const int32 IndicesOffset = Index * 3;
216 Если ( Impl->Indices.IsValidIndex( IndicesOffset ) )
218   Записывает в Impl->Indices[IndicesOffset + 0] значение Vertex1
219   Записывает в Impl->Indices[IndicesOffset + 1] значение Vertex2
220   Записывает в Impl->Indices[IndicesOffset + 2] значение Vertex3
221   Записывает в Impl->MaterialIndices[Index] значение MaterialId
223   Вызывает Impl->SetIdInUse(MaterialId)
```

<a id="sym-1278260"></a>

## FDatasmithMesh::GetFace

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 227 · function

```
void FDatasmithMesh::GetFace(int32 Index,int32 & Vertex1,int32 & Vertex2,int32 & Vertex3,int32 & MaterialId) const
```

AST · строки 227–238

```
229 Объявляет — const int32 IndicesOffset = Index * 3;
231 Если ( Impl->Indices.IsValidIndex( IndicesOffset ) )
233   Записывает в Vertex1 значение Impl->Indices[IndicesOffset + 0]
234   Записывает в Vertex2 значение Impl->Indices[IndicesOffset + 1]
235   Записывает в Vertex3 значение Impl->Indices[IndicesOffset + 2]
236   Записывает в MaterialId значение Impl->MaterialIndices[Index]
```

<a id="sym-1278261"></a>

## FDatasmithMesh::GetMaterialsCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 240 · function

```
int32 FDatasmithMesh::GetMaterialsCount() const
```

Возвращает результат Impl->GetMaterialsCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–243

```
242 Возвращает Impl->GetMaterialsCount()
```

<a id="sym-1278262"></a>

## FDatasmithMesh::IsMaterialIdUsed

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 245 · function

```
bool FDatasmithMesh::IsMaterialIdUsed(int32 MaterialId) const
```

Возвращает результат Impl->GetIdInUse с аргументами  MaterialId . Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 245–248

```
247 Возвращает Impl->GetIdInUse( MaterialId )
```

<a id="sym-1278263"></a>

## FDatasmithMesh::SetVerticesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 250 · function

```
void FDatasmithMesh::SetVerticesCount(int32 NumVerts)
```

AST · строки 250–254

```
252 Вызывает Impl->Vertices.Empty(NumVerts)
253 Вызывает Impl->Vertices.Init( FVector3f::ZeroVector, NumVerts )
```

<a id="sym-1278264"></a>

## FDatasmithMesh::GetVerticesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 256 · function

```
int32 FDatasmithMesh::GetVerticesCount() const
```

Возвращает результат Impl->Vertices.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 256–259

```
258 Возвращает Impl->Vertices.Num()
```

<a id="sym-1278265"></a>

## FDatasmithMesh::SetVertex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 261 · function

```
void FDatasmithMesh::SetVertex(int32 Index,float X,float Y,float Z)
```

AST · строки 261–271

```
263 Если ( Impl->Vertices.IsValidIndex( Index ) )
265   Объявляет — FVector3f Vertex(X, Y, Z);
267   Записывает в Impl->Vertices[Index] значение Vertex
269   Обновляет Impl->Extents операцией += с Vertex
```

<a id="sym-1278266"></a>

## FDatasmithMesh::GetVertex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 273 · function

```
FVector3f FDatasmithMesh::GetVertex(int32 Index) const
```

AST · строки 273–283

```
275 Если ( Impl->Vertices.IsValidIndex( Index ) )
277   Возвращает Impl->Vertices[Index]
279 Иначе
281   Возвращает FVector3f::ZeroVector
```

<a id="sym-1278267"></a>

## FDatasmithMesh::SetNormal

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 285 · function

```
void FDatasmithMesh::SetNormal(int32 Index,float X,float Y,float Z)
```

AST · строки 285–291

```
287 Если ( Impl->Normals.IsValidIndex( Index ) )
289   Записывает в Impl->Normals[Index] значение FVector3f(X, Y, Z).GetSafeNormal()
```

<a id="sym-1278268"></a>

## FDatasmithMesh::GetNormal

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 293 · function

```
FVector3f FDatasmithMesh::GetNormal(int32 Index) const
```

AST · строки 293–303

```
295 Если ( Impl->Normals.IsValidIndex( Index ) )
297   Возвращает Impl->Normals[Index]
299 Иначе
301   Возвращает FVector3f::ZeroVector
```

<a id="sym-1278269"></a>

## FDatasmithMesh::SetUVChannelsCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 305 · function

```
void FDatasmithMesh::SetUVChannelsCount(int32 ChannelCount)
```

AST · строки 305–317

```
307 Вызывает Impl->UVs.Empty( ChannelCount )
308 Вызывает Impl->UVs.AddDefaulted( ChannelCount )
310 Вызывает Impl->UVIndices.Empty( ChannelCount )
311 Вызывает Impl->UVIndices.AddDefaulted( ChannelCount )
313 Перебор — for ( TArray< int32 >& UVIndices : Impl->UVIndices )
315   Вызывает UVIndices.AddZeroed( GetFacesCount() * 3 )
```

<a id="sym-1278270"></a>

## FDatasmithMesh::AddUVChannel

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 319 · function

```
void FDatasmithMesh::AddUVChannel()
```

AST · строки 319–325

```
321 Вызывает Impl->UVs.AddDefaulted()
322 Вызывает Impl->UVIndices.AddDefaulted()
324 Вызывает Impl->UVIndices.Last().AddZeroed( GetFacesCount() * 3 )
```

<a id="sym-1278271"></a>

## FDatasmithMesh::RemoveUVChannel

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 327 · function

```
void FDatasmithMesh::RemoveUVChannel()
```

AST · строки 327–333

```
329 Объявляет — const int32 Index = Impl->UVs.Num() - 1;
330 Вызывает Impl->UVs.RemoveAt( Index, EAllowShrinking::No)
331 Вызывает Impl->UVIndices.RemoveAt( Index, EAllowShrinking::No)
```

<a id="sym-1278272"></a>

## FDatasmithMesh::GetUVChannelsCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 335 · function

```
int32 FDatasmithMesh::GetUVChannelsCount() const
```

Возвращает результат Impl->UVs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 335–338

```
337 Возвращает Impl->UVs.Num()
```

<a id="sym-1278273"></a>

## FDatasmithMesh::SetUVCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 340 · function

```
void FDatasmithMesh::SetUVCount(int32 Channel,int32 NumVerts)
```

AST · строки 340–347

```
342 Если ( Impl->UVs.IsValidIndex( Channel ) )
344   Вызывает Impl->UVs[ Channel ].Empty( NumVerts )
345   Вызывает Impl->UVs[ Channel ].AddDefaulted( NumVerts )
```

<a id="sym-1278274"></a>

## FDatasmithMesh::GetUVCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 349 · function

```
int32 FDatasmithMesh::GetUVCount(int32 Channel) const
```

AST · строки 349–359

```
351 Если ( Impl->UVs.IsValidIndex( Channel ) )
353   Возвращает Impl->UVs[ Channel ].Num()
355 Иначе
357   Возвращает 0
```

<a id="sym-1278275"></a>

## FDatasmithMesh::SetUV

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 361 · function

```
void FDatasmithMesh::SetUV(int32 Channel,int32 Index,double U,double V)
```

AST · строки 361–372

```
363 Если ( Impl->UVs.IsValidIndex( Channel ) )
365   Объявляет — TArray< FVector2D >& UVChannel = Impl->UVs[ Channel ];
367   Если ( UVChannel.IsValidIndex( Index ) )
369     Вызывает UVChannel[ Index ].Set(U, V)
```

<a id="sym-1278276"></a>

## FDatasmithMesh::GetHashForUVChannel

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 374 · function

```
uint32 FDatasmithMesh::GetHashForUVChannel(int32 Channel) const
```

AST · строки 374–393

```
376 Если ( Impl->UVs.IsValidIndex( Channel ) && Impl->UVIndices.IsValidIndex( Channel ) )
378   Объявляет — const TArray< FVector2D >& UVChannel = Impl->UVs[Channel];
379   Объявляет — uint32 Hash = GetTypeHash( UVChannel.Num() );
380   Объявляет — const TArray< int32 >& UVIndices = Impl->UVIndices[Channel];
382   Записывает в Hash значение HashCombine( Hash, GetTypeHash( UVIndices.Num() ) )
385   Перебор — for ( const int32& Index : UVIndices )
387     Записывает в Hash значение HashCombine( Hash, GetTypeHash( UVChannel[Index] ) )
390   Возвращает Hash
392 Возвращает 0
```

<a id="sym-1278277"></a>

## FDatasmithMesh::GetUV

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 395 · function

```
FVector2D FDatasmithMesh::GetUV(int32 Channel,int32 Index) const
```

AST · строки 395–408

```
397 Если ( Impl->UVs.IsValidIndex( Channel ) )
399   Объявляет — const TArray< FVector2D >& UVChannel = Impl->UVs[ Channel ];
401   Если ( UVChannel.IsValidIndex( Index ) )
403     Возвращает UVChannel[ Index ]
407 Возвращает FVector2D(ForceInit)
```

<a id="sym-1278278"></a>

## FDatasmithMesh::SetFaceUV

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 410 · function

```
void FDatasmithMesh::SetFaceUV(int32 Index,int32 Channel,int32 Vertex1,int32 Vertex2,int32 Vertex3)
```

AST · строки 410–420

```
412 Объявляет — const int32 IndicesOffset = Index * 3;
414 Если ( Impl->UVIndices.IsValidIndex( Channel ) )
416   Записывает в Impl->UVIndices[Channel][ IndicesOffset + 0 ] значение Vertex1
417   Записывает в Impl->UVIndices[Channel][ IndicesOffset + 1 ] значение Vertex2
418   Записывает в Impl->UVIndices[Channel][ IndicesOffset + 2 ] значение Vertex3
```

<a id="sym-1278279"></a>

## FDatasmithMesh::GetFaceUV

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 422 · function

```
void FDatasmithMesh::GetFaceUV(int32 Index,int32 Channel,int32 & Vertex1,int32 & Vertex2,int32 & Vertex3) const
```

AST · строки 422–432

```
424 Объявляет — const int32 IndicesOffset = Index * 3;
426 Если ( Impl->UVIndices.IsValidIndex( Channel ) && Impl->UVIndices[Channel].IsValidIndex( IndicesOffset ) )
428   Записывает в Vertex1 значение Impl->UVIndices[Channel][ IndicesOffset + 0 ]
429   Записывает в Vertex2 значение Impl->UVIndices[Channel][ IndicesOffset + 1 ]
430   Записывает в Vertex3 значение Impl->UVIndices[Channel][ IndicesOffset + 2 ]
```

<a id="sym-1278280"></a>

## FDatasmithMesh::GetVertexColorCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 434 · function

```
int32 FDatasmithMesh::GetVertexColorCount() const
```

Возвращает результат Impl->IndicesColor.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 434–437

```
436 Возвращает Impl->IndicesColor.Num()
```

<a id="sym-1278281"></a>

## FDatasmithMesh::SetVertexColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 439 · function

```
void FDatasmithMesh::SetVertexColor(int32 Index,const FColor & Color)
```

AST · строки 439–452

```
441 Если (Impl->IndicesColor.Num() == 0)
443   Объявляет — const int32 NumVertexColor = Impl->Indices.Num();
444   Вызывает Impl->IndicesColor.Empty(NumVertexColor)
445   Вызывает Impl->IndicesColor.AddZeroed(NumVertexColor)
448 Если ( Impl->IndicesColor.IsValidIndex( Index ) )
450   Записывает в Impl->IndicesColor[Index] значение Color
```

<a id="sym-1278282"></a>

## FDatasmithMesh::GetVertexColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 454 · function

```
FColor FDatasmithMesh::GetVertexColor(int32 Index) const
```

AST · строки 454–462

```
456 Если ( Impl->IndicesColor.IsValidIndex( Index ) )
458   Возвращает Impl->IndicesColor[ Index ]
461 Возвращает FColor::White
```

<a id="sym-1278283"></a>

## FDatasmithMesh::SetFaceSmoothingMask

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 464 · function

```
void FDatasmithMesh::SetFaceSmoothingMask(int32 Index,uint32 SmoothingMask)
```

AST · строки 464–470

```
466 Если ( Impl->FaceSmoothingMasks.IsValidIndex( Index ) )
468   Записывает в Impl->FaceSmoothingMasks[ Index ] значение SmoothingMask
```

<a id="sym-1278284"></a>

## FDatasmithMesh::GetFaceSmoothingMask

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 472 · function

```
uint32 FDatasmithMesh::GetFaceSmoothingMask(int32 Index) const
```

AST · строки 472–480

```
474 Если ( Impl->FaceSmoothingMasks.IsValidIndex( Index ) )
476   Возвращает Impl->FaceSmoothingMasks[ Index ]
479 Возвращает 0
```

<a id="sym-1278285"></a>

## FDatasmithMesh::AddLOD

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 482 · function

```
void FDatasmithMesh::AddLOD(const FDatasmithMesh & InLODMesh)
```

AST · строки 482–485

```
484 Вызывает Impl->LODs.Add( new FDatasmithMesh( InLODMesh ) )
```

<a id="sym-1278286"></a>

## FDatasmithMesh::AddLOD

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 487 · function

```
void FDatasmithMesh::AddLOD(FDatasmithMesh && InLODMesh)
```

AST · строки 487–490

```
489 Вызывает Impl->LODs.Add( new FDatasmithMesh( MoveTemp( InLODMesh ) ) )
```

<a id="sym-1278287"></a>

## FDatasmithMesh::GetLODsCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 492 · function

```
int32 FDatasmithMesh::GetLODsCount() const
```

Возвращает результат Impl->LODs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 492–495

```
494 Возвращает Impl->LODs.Num()
```

<a id="sym-1278288"></a>

## FDatasmithMesh::GetLOD

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 497 · function

```
FDatasmithMesh * FDatasmithMesh::GetLOD(int32 Index)
```

AST · строки 497–505

```
499 Если (Impl->LODs.IsValidIndex(Index))
501   Возвращает &Impl->LODs[Index]
504 Возвращает nullptr
```

<a id="sym-1278289"></a>

## FDatasmithMesh::GetLOD

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 507 · function

```
const FDatasmithMesh * FDatasmithMesh::GetLOD(int32 Index) const
```

AST · строки 507–515

```
509 Если (Impl->LODs.IsValidIndex(Index))
511   Возвращает &Impl->LODs[Index]
514 Возвращает nullptr
```

<a id="sym-1278290"></a>

## FDatasmithMesh::SetLightmapSourceUVChannel

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 517 · function

```
void FDatasmithMesh::SetLightmapSourceUVChannel(int32 Channel)
```

Выполняет присваивание Impl->LightmapUVChannel из Channel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 517–520

```
519 Записывает в Impl->LightmapUVChannel значение Channel
```

<a id="sym-1278291"></a>

## FDatasmithMesh::GetLightmapSourceUVChannel

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 522 · function

```
int32 FDatasmithMesh::GetLightmapSourceUVChannel() const
```

AST · строки 522–525

```
524 Возвращает Impl->LightmapUVChannel
```

<a id="sym-1278292"></a>

## FDatasmithMesh::ComputeArea

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 527 · function

```
float FDatasmithMesh::ComputeArea() const
```

AST · строки 527–542

```
529 Объявляет — int32 NumFaces = Impl->Indices.Num() / 3;
531 Объявляет — float Area = 0.f;
533 Цикл — for (int32 i = 0; i < NumFaces; i++)
535   Обновляет Area операцией += с FDatasmithUtils::AreaTriangle3D( Impl->Vertices[ Impl->Indices[3 * i + 0] ], Impl->Vertices[ Impl->Indices[3 * i + 1] ], Impl->Vertices[ Impl->Indices[3 * i + 2] ])
541 Возвращает Area
```

<a id="sym-1278293"></a>

## FDatasmithMesh::GetExtents

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMesh.cpp, строка 544 · function

```
FBox3f FDatasmithMesh::GetExtents() const
```

AST · строки 544–547

```
546 Возвращает Impl->Extents
```

<a id="sym-1278294"></a>

## operator <<

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMeshSerialization.cpp, строка 15 · function

```
FArchive & operator <<(FArchive & Ar,FDatasmithMeshModels & Models)
```

Границы Ctags · строки 15–22

```
17 Операция — Ar << Models.MeshName
18 Операция — Ar << Models.bIsCollisionMesh
19 Операция — Ar << Models.SourceModels
21 Возвращает Ar
```

<a id="sym-1278295"></a>

## operator <<

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMeshSerialization.cpp, строка 26 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FArchive & operator <<(FArchive & Ar,FDatasmithClothInfo & Info)
```

Границы Ctags · строки 26–34

```
28 Объявляет — uint8 Version = 0;
29 Операция — Ar << Version
31 Операция — Ar << Info.Cloth
33 Возвращает Ar
```

<a id="sym-1278296"></a>

## DatasmithMeshSerializationImpl::GetMethodName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMeshSerialization.cpp, строка 51 · function

```
FName DatasmithMeshSerializationImpl::GetMethodName(ECompressionMethod MethodCode)
```

AST · строки 51–61

```
53 Выбор ветви — switch (MethodCode)
55   Ветка ECompressionMethod::ECM_ZLib
55     Возвращает NAME_Zlib
56   Ветка ECompressionMethod::ECM_Gzip
56     Возвращает NAME_Gzip
57   Ветка ECompressionMethod::ECM_LZ4
57     Возвращает NAME_LZ4
58   Ветка ECompressionMethod::ECM_Oodle
58     Возвращает NAME_Oodle
59   Ветка default
59     Вызывает ensure(0)
59     Возвращает NAME_None
```

<a id="sym-1278297"></a>

## DatasmithMeshSerializationImpl::CompressInline

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMeshSerialization.cpp, строка 63 · function

```
bool DatasmithMeshSerializationImpl::CompressInline(TArray<uint8> & UncompressedData,ECompressionMethod Method)
```

AST · строки 63–110

```
65 Объявляет — int32 UncompressedSize = UncompressedData.Num();
66 Объявляет — FName MethodName = GetMethodName(Method);
67 Объявляет — int32 CompressedSize = (Method != ECompressionMethod::ECM_Oodle) ? FCompression::CompressMemoryBound(MethodName, UncompressedSize) : FOodleDataCompression::CompressedBufferSizeNeeded(UncompressedSize);
71 Объявляет — TArray<uint8> CompressedData;
72 Объявляет — int32 HeaderSize = 5;
73 Вызывает CompressedData.AddUninitialized(CompressedSize + HeaderSize)
77 Объявляет — FMemoryWriter Ar(CompressedData);
78 Объявляет — uint8 MethodCode = uint8(Method);
79 Операция — Ar << MethodCode
80 Операция — Ar << UncompressedSize
81 Вызывает check(HeaderSize == Ar.Tell())
84 Если (Method == ECompressionMethod::ECM_Oodle)
86   Объявляет — auto Compressor = FOodleDataCompression::ECompressor::Kraken;
87   Объявляет — auto Level = FOodleDataCompression::ECompressionLevel::VeryFast;
88   Если (int64 ActualCompressedSize = FOodleDataCompression::CompressParallel(CompressedData.GetData() + HeaderSize, CompressedSize, UncompressedData.GetData(), UncompressedSize, Compressor, Level))
90     Вызывает CompressedData.SetNum(ActualCompressedSize + HeaderSize, EAllowShrinking::Yes)
91     Записывает в UncompressedData значение MoveTemp(CompressedData)
93     Возвращает true
96 Иначе
98   Если (FCompression::CompressMemory(MethodName, CompressedData.GetData() + HeaderSize, CompressedSize, UncompressedData.GetData(), UncompressedSize))
101     Вызывает CompressedData.SetNum(CompressedSize + HeaderSize, EAllowShrinking::Yes)
102     Записывает в UncompressedData значение MoveTemp(CompressedData)
104     Возвращает true
108 Вызывает UE_LOGF(LogDatasmith, Warning, "Compression failed")
109 Возвращает false
```

<a id="sym-1278298"></a>

## DatasmithMeshSerializationImpl::DecompressInline

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMeshSerialization.cpp, строка 112 · function

```
bool DatasmithMeshSerializationImpl::DecompressInline(TArray<uint8> & CompressedData)
```

AST · строки 112–153

```
114 Объявляет — ECompressionMethod Method;
115 Объявляет — uint8* BufferStart = nullptr;
116 Объявляет — int32 UncompressedSize = -1;
117 Объявляет — int32 CompressedSize = CompressedData.Num();
118 Объявляет — int32 HeaderSize = 0;
120 Объявляет — FMemoryReader Ar(CompressedData);
121 Объявляет — uint8 MethodCode = 0;
122 Операция — Ar << MethodCode
123 Записывает в Method значение ECompressionMethod(MethodCode)
124 Операция — Ar << UncompressedSize
125 Записывает в HeaderSize значение Ar.Tell()
128 Объявляет — FName MethodName = GetMethodName(Method);
129 Если (MethodName == NAME_Oodle)
131   Объявляет — TArray<uint8> UncompressedData;
132   Вызывает UncompressedData.SetNumUninitialized(UncompressedSize)
133   Объявляет — bool Ok = FOodleDataCompression::Decompress(UncompressedData.GetData(), UncompressedSize, CompressedData.GetData() + HeaderSize, CompressedData.Num() - HeaderSize);
134   Если (Ok)
136     Записывает в CompressedData значение MoveTemp(UncompressedData)
137     Возвращает true
140 Иначе
140   Если (MethodName != NAME_None)
142     Объявляет — TArray<uint8> UncompressedData;
143     Вызывает UncompressedData.SetNumUninitialized(UncompressedSize)
144     Объявляет — bool Ok = FCompression::UncompressMemory(MethodName, UncompressedData.GetData(), UncompressedData.Num(), CompressedData.GetData() + HeaderSize, CompressedData.Num() - HeaderSize);
145     Если (Ok)
147       Записывает в CompressedData значение MoveTemp(UncompressedData)
148       Возвращает true
151 Вызывает UE_LOGF(LogDatasmith, Warning, "Decompression failed")
152 Возвращает false
```

<a id="sym-1278299"></a>

## FDatasmithPackedMeshes::Serialize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMeshSerialization.cpp, строка 158 · function

```
FMD5Hash FDatasmithPackedMeshes::Serialize(FArchive & Ar,bool bCompressed)
```

AST · строки 158–247

```
160 Объявляет — using namespace DatasmithMeshSerializationImpl;
171 Объявляет — const TCHAR* StaticGuard = TEXT("FDatasmithPackedMeshes");
172 Объявляет — FString Guard = Ar.IsLoading() ? TEXT("") : StaticGuard;
173 Операция — Ar << Guard
174 Если (!ensure(Guard == StaticGuard))
176   Вызывает Ar.SetError()
177   Возвращает {}
180 Объявляет — uint32 SerialVersion = 1;
181 Операция — Ar << SerialVersion
183 Операция — enum EBufferType{ RawMeshDescription, CompressedMeshDescription }
184 Объявляет — uint8 BufferType = bCompressed ? CompressedMeshDescription : RawMeshDescription;
185 Операция — Ar << BufferType
187 Объявляет — FMD5Hash OutHash;
188 Если (Ar.IsLoading())
191   Если (SerialVersion >= 1)
193     Объявляет — FPackageFileVersion LoadingUEVer;
194     Операция — Ar << LoadingUEVer
195     Вызывает Ar.SetUEVer(LoadingUEVer)
197     Объявляет — int32 LoadingLicenseeUEVer = 0;
198     Операция — Ar << LoadingLicenseeUEVer
199     Вызывает Ar.SetLicenseeUEVer(LoadingLicenseeUEVer)
201   Объявляет — FCustomVersionContainer CustomVersions;
202   Вызывает CustomVersions.Serialize(Ar)
205   Объявляет — TArray<uint8> Bytes;
206   Операция — Ar << Bytes
207   Если (BufferType == CompressedMeshDescription)
209     Вызывает DecompressInline(Bytes)
212   Объявляет — FMemoryReader BytesReader(Bytes, true);
213   Вызывает BytesReader.SetLicenseeUEVer(Ar.LicenseeUEVer())
214   Вызывает BytesReader.SetUEVer(Ar.UEVer())
215   Вызывает BytesReader.SetCustomVersions(CustomVersions)
216   Операция — BytesReader << Meshes
218 Иначе
220   Если (SerialVersion >= 1)
222     Объявляет — FPackageFileVersion SavingUEVer = Ar.UEVer();
223     Операция — Ar << SavingUEVer
225     Объявляет — int32 SavingLicenseeUEVer = Ar.LicenseeUEVer();
226     Операция — Ar << SavingLicenseeUEVer
229   Объявляет — TArray<uint8> Bytes;
230   Объявляет — FMemoryWriter BytesWriter(Bytes, true);
231   Операция — BytesWriter << Meshes
232   Если (BufferType == CompressedMeshDescription)
234     Вызывает CompressInline(Bytes, ECompressionMethod::ECM_Default)
238   Объявляет — FCustomVersionContainer MeshesCustomVersions = BytesWriter.GetCustomVersions();
239   Вызывает MeshesCustomVersions.Serialize(Ar)
241   Операция — Ar << Bytes
242   Объявляет — FMD5 Md5;
243   Вызывает Md5.Update(Bytes.GetData(), Bytes.Num())
244   Вызывает OutHash.Set(Md5)
246 Возвращает OutHash
```

<a id="sym-1278300"></a>

## ExtractToMeshDescription

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMeshSerialization.cpp, строка 249 · function

```
TOptional<FMeshDescription> ExtractToMeshDescription(FDatasmithMeshSourceModel & SourceModel)
```

AST · строки 249–294

```
251 Объявляет — FRawMesh RawMesh;
252 Вызывает SourceModel.RawMeshBulkData.LoadRawMesh( RawMesh )
254 Если ( !RawMesh.IsValid() )
256   Возвращает {}
260 Объявляет — TMap<int32, FName> GroupNamePerGroupIndex;
268 Объявляет — TSet<int32> MaterialIdentifiers;
269 Перебор — for (int32& MatIdentifier : RawMesh.FaceMaterialIndices)
271   Объявляет — bool bAlreadyIn = false;
272   Объявляет — int32 IndexOfIdentifier = MaterialIdentifiers.Add(MatIdentifier, &bAlreadyIn).AsInteger();
275   Если (!bAlreadyIn)
277     Объявляет — FName MaterialSlotName = *FString::FromInt(MatIdentifier);
278     Вызывает GroupNamePerGroupIndex.Add(IndexOfIdentifier, MaterialSlotName)
282   Записывает в MatIdentifier значение IndexOfIdentifier
285 Объявляет — FMeshDescription MeshDescription;
286 Вызывает FStaticMeshAttributes(MeshDescription).Register()
291 Объявляет — const bool bSkipNormalsAndTangents = true;
292 Вызывает FStaticMeshOperations::ConvertFromRawMesh(RawMesh, MeshDescription, GroupNamePerGroupIndex, bSkipNormalsAndTangents)
293 Возвращает MeshDescription
```

<a id="sym-1278301"></a>

## GetDatasmithMeshFromMeshPath_Legacy

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMeshSerialization.cpp, строка 297 · function

```
TArray<FDatasmithMeshModels> GetDatasmithMeshFromMeshPath_Legacy(FArchive * Archive,int32 LeagacyNumMeshesCount)
```

AST · строки 297–338

```
299 Объявляет — TArray< FDatasmithMeshModels > Result;
301 Объявляет — UDatasmithMesh* DatasmithMesh = nullptr;
304 Объявляет — FGCScopeGuard GCGuard;
307 Записывает в DatasmithMesh значение NewObject< UDatasmithMesh >(GetTransientPackage(), NAME_None, RF_Standalone)
311 Цикл с условием — while ( LeagacyNumMeshesCount-- > 0)
313   Объявляет — TArray< uint8 > Bytes;
314   Операция — *Archive << Bytes
316   Объявляет — FMemoryReader MemoryReader( Bytes, true );
317   Записывает в MemoryReader.ArIgnoreClassRef значение false
318   Записывает в MemoryReader.ArIgnoreArchetypeRef значение false
319   Вызывает MemoryReader.SetWantBinaryPropertySerialization(true)
320   Вызывает MemoryReader.SetUEVer(FPackageFileVersion::CreateUE4Version(EUnrealEngineObjectUE4Version::VER_UE4_AUTOMATIC_VERSION))
321   Вызывает DatasmithMesh->Serialize( MemoryReader )
323   Объявляет — FDatasmithMeshModels& MeshInternal = Result.AddDefaulted_GetRef();
324   Записывает в MeshInternal.bIsCollisionMesh значение DatasmithMesh->bIsCollisionMesh
325   Перебор — for (FDatasmithMeshSourceModel& SourceModel : DatasmithMesh->SourceModels)
327     Если (TOptional<FMeshDescription> OptionalMesh = ExtractToMeshDescription(SourceModel))
329       Вызывает MeshInternal.SourceModels.Add(MoveTemp(*OptionalMesh))
335 Вызывает DatasmithMesh->ClearInternalFlags(EInternalObjectFlags::Async)
336 Вызывает DatasmithMesh->ClearFlags(RF_Standalone)
337 Возвращает Result
```

<a id="sym-1278302"></a>

## GetDatasmithMeshFromFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMeshSerialization.cpp, строка 340 · function

```
FDatasmithPackedMeshes GetDatasmithMeshFromFile(const FString & MeshPath)
```

AST · строки 340–370

```
342 Объявляет — FDatasmithPackedMeshes Result;
344 Объявляет — TUniquePtr<FArchive> Archive( IFileManager::Get().CreateFileReader(*MeshPath) );
345 Если ( !Archive.IsValid() )
347   Вызывает UE_LOGF(LogDatasmith, Warning, "Cannot read file %ls", *MeshPath)
348   Возвращает Result
351 Объявляет — int32 LeagacyNumMeshesCount = 0;
352 Операция — *Archive << LeagacyNumMeshesCount
354 Если (LeagacyNumMeshesCount > 0)
356   Записывает в Result.Meshes значение GetDatasmithMeshFromMeshPath_Legacy(Archive.Get(), LeagacyNumMeshesCount)
358 Иначе
360   Вызывает Result.Serialize(*Archive)
362   Если (Archive->IsError())
364     Записывает в Result значение FDatasmithPackedMeshes{}
365     Вызывает UE_LOGF(LogDatasmith, Warning, "Failed to read meshes from %ls", *MeshPath)
369 Возвращает Result
```

<a id="sym-1278303"></a>

## FDatasmithPackedCloths::Serialize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMeshSerialization.cpp, строка 372 · function

```
FMD5Hash FDatasmithPackedCloths::Serialize(FArchive & Ar,bool bSaveCompressed)
```

AST · строки 372–456

```
374 Объявляет — using namespace DatasmithMeshSerializationImpl;
383 Объявляет — const TCHAR* StaticGuard = TEXT("FDatasmithPackedCloths");
384 Объявляет — FString Guard = Ar.IsLoading() ? TEXT("") : StaticGuard;
385 Операция — Ar << Guard
386 Если (!ensure(Guard == StaticGuard))
388   Вызывает Ar.SetError()
389   Возвращает {}
392 Объявляет — uint32 SerialVersion = 0;
393 Операция — Ar << SerialVersion
395 Операция — enum EBufferType{ Cloths, CompressedCloth }
396 Объявляет — uint8 BufferType = bSaveCompressed ? CompressedCloth : Cloths;
397 Операция — Ar << BufferType
399 Объявляет — FMD5Hash OutHash;
400 Если (Ar.IsLoading())
402   Объявляет — FPackageFileVersion LoadingUEVer;
403   Операция — Ar << LoadingUEVer
404   Вызывает Ar.SetUEVer(LoadingUEVer)
406   Объявляет — int32 LoadingLicenseeUEVer = 0;
407   Операция — Ar << LoadingLicenseeUEVer
408   Вызывает Ar.SetLicenseeUEVer(LoadingLicenseeUEVer)
410   Объявляет — FCustomVersionContainer CustomVersions;
411   Вызывает CustomVersions.Serialize(Ar)
414   Объявляет — TArray<uint8> Bytes;
415   Операция — Ar << Bytes
416   Если (BufferType == CompressedCloth)
418     Вызывает DecompressInline(Bytes)
421   Объявляет — FMemoryReader BytesReader(Bytes, true);
422   Вызывает BytesReader.SetLicenseeUEVer(Ar.LicenseeUEVer())
423   Вызывает BytesReader.SetUEVer(Ar.UEVer())
424   Вызывает BytesReader.SetCustomVersions(CustomVersions)
425   Операция — BytesReader << ClothInfos
427 Иначе
429   Объявляет — FPackageFileVersion SavingUEVer = Ar.UEVer();
430   Операция — Ar << SavingUEVer
432   Объявляет — int32 SavingLicenseeUEVer = Ar.LicenseeUEVer();
433   Операция — Ar << SavingLicenseeUEVer
436   Объявляет — TArray<uint8> Bytes;
437   Объявляет — FMemoryWriter BytesWriter(Bytes, true);
438   Операция — BytesWriter << ClothInfos
439   Если (BufferType == CompressedCloth)
441     Вызывает CompressInline(Bytes, ECompressionMethod::ECM_Default)
444   Объявляет — FCustomVersionContainer MeshesCustomVersions = BytesWriter.GetCustomVersions();
445   Вызывает MeshesCustomVersions.Serialize(Ar)
447   Операция — Ar << Bytes
449   Объявляет — FMD5 Md5;
450   Вызывает Md5.Update(Bytes.GetData(), Bytes.Num())
451   Вызывает OutHash.Set(Md5)
455 Возвращает OutHash
```

<a id="sym-1278304"></a>

## GetDatasmithClothFromFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMeshSerialization.cpp, строка 460 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS FDatasmithPackedCloths GetDatasmithClothFromFile(const FString & Path)
```

AST · строки 460–479

```
462 Объявляет — TUniquePtr<FArchive> Archive(IFileManager::Get().CreateFileReader(*Path));
463 Если ( !Archive.IsValid() )
465   Вызывает UE_LOGF(LogDatasmith, Warning, "Cannot read file %ls", *Path)
466   Возвращает {}
469 Объявляет — FDatasmithPackedCloths Result;
470 Вызывает Result.Serialize(*Archive)
472 Если (Archive->IsError())
474   Вызывает UE_LOGF(LogDatasmith, Warning, "Failed to read cloth from %ls", *Path)
475   Возвращает {}
478 Возвращает Result
```

<a id="sym-1278305"></a>

## FDatasmithMeshSourceModel::SerializeBulkData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMeshUObject.cpp, строка 7 · function

```
void FDatasmithMeshSourceModel::SerializeBulkData(FArchive & Ar,UObject * Owner)
```

Передаёт управление RawMeshBulkData.Serialize с аргументами  Ar, Owner . Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает RawMeshBulkData.Serialize( Ar, Owner )
```

<a id="sym-1278306"></a>

## UDatasmithMesh::Serialize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithMeshUObject.cpp, строка 12 · function

```
void UDatasmithMesh::Serialize(FArchive & Ar)
```

AST · строки 12–20

```
14 Вызывает Super::Serialize( Ar )
16 Перебор — for ( FDatasmithMeshSourceModel& SourceModel : SourceModels )
18   Вызывает SourceModel.SerializeBulkData( Ar, this )
```

<a id="sym-1278307"></a>

## FDatasmithMeshElementImpl::FDatasmithMeshElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 12 · function

```
FDatasmithMeshElementImpl::FDatasmithMeshElementImpl(const TCHAR * InName)
```

AST · строки 12–33

```
13 Инициализирует — : FDatasmithElementImpl(InName, EDatasmithElementType::StaticMesh) , Area(0.f) , Width(0.f) , Height(0.f) , Depth(0.f) , LODCount(1) , LightmapCoordinateIndex(-1) , LightmapSourceUV(-1)
22 Вызывает RegisterReferenceProxy(MaterialSlots, "MaterialSlots")
24 Вызывает Store.RegisterParameter(File, "File" )
25 Вызывает Store.RegisterParameter(FileHash, "FileHash" )
26 Вызывает Store.RegisterParameter(Area, "Area" )
27 Вызывает Store.RegisterParameter(Width, "Width" )
28 Вызывает Store.RegisterParameter(Height, "Height" )
29 Вызывает Store.RegisterParameter(Depth, "Depth" )
30 Вызывает Store.RegisterParameter(LODCount, "LODCount" )
31 Вызывает Store.RegisterParameter(LightmapCoordinateIndex, "LightmapCoordinateIndex" )
32 Вызывает Store.RegisterParameter(LightmapSourceUV, "LightmapSourceUV" )
```

<a id="sym-1278308"></a>

## FDatasmithMeshElementImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 35 · function

```
FMD5Hash FDatasmithMeshElementImpl::CalculateElementHash(bool bForce)
```

AST · строки 35–55

```
37 Если (ElementHash.IsValid() && !bForce)
39   Возвращает ElementHash
41 Объявляет — FMD5 MD5;
42 Объявляет — const FMD5Hash& FileHashValue = FileHash;
43 Вызывает MD5.Update(FileHashValue.GetBytes(), FileHashValue.GetSize())
44 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&LightmapSourceUV), sizeof(LightmapSourceUV))
45 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&LightmapCoordinateIndex), sizeof(LightmapCoordinateIndex))
47 Перебор — for (const TSharedPtr<IDatasmithMaterialIDElement>& MatID : MaterialSlots.View())
49   Объявляет — int32 ThisMaterialId = MatID->GetId();
50   Вызывает MD5.Update(reinterpret_cast<const uint8*>(&ThisMaterialId), sizeof(ThisMaterialId))
51   Вызывает MD5.Update(reinterpret_cast<const uint8*>(MatID->GetName()), TCString<TCHAR>::Strlen(MatID->GetName()) * sizeof(TCHAR))
53 Вызывает ElementHash.Set(MD5)
54 Возвращает ElementHash
```

<a id="sym-1278309"></a>

## FDatasmithMeshElementImpl::SetMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 57 · function

```
void FDatasmithMeshElementImpl::SetMaterial(const TCHAR * MaterialPathName,int32 SlotId)
```

AST · строки 57–70

```
59 Перебор — for (const TSharedPtr<IDatasmithMaterialIDElement>& Slot : MaterialSlots.View())
61   Если (Slot->GetId() == SlotId)
63     Вызывает Slot->SetName(MaterialPathName)
64     Завершает вызов без значения
67 Объявляет — TSharedPtr< IDatasmithMaterialIDElement > MaterialIDElement = FDatasmithSceneFactory::CreateMaterialId(MaterialPathName);
68 Вызывает MaterialIDElement->SetId(SlotId)
69 Вызывает MaterialSlots.Add(MoveTemp(MaterialIDElement))
```

<a id="sym-1278310"></a>

## FDatasmithMeshElementImpl::GetMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 72 · function

```
const TCHAR * FDatasmithMeshElementImpl::GetMaterial(int32 SlotId) const
```

AST · строки 72–82

```
74 Перебор — for (const TSharedPtr<IDatasmithMaterialIDElement>& Slot : MaterialSlots.View())
76   Если (Slot->GetId() == SlotId)
78     Возвращает Slot->GetName()
81 Возвращает nullptr
```

<a id="sym-1278311"></a>

## FDatasmithMeshElementImpl::GetMaterialSlotCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 84 · function

```
int32 FDatasmithMeshElementImpl::GetMaterialSlotCount() const
```

Возвращает результат MaterialSlots.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 84–87

```
86 Возвращает MaterialSlots.Num()
```

<a id="sym-1278312"></a>

## FDatasmithMeshElementImpl::GetMaterialSlotAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 89 · function

```
TSharedPtr<const IDatasmithMaterialIDElement> FDatasmithMeshElementImpl::GetMaterialSlotAt(int32 Index) const
```

AST · строки 89–97

```
91 Если (MaterialSlots.IsValidIndex(Index))
93   Возвращает MaterialSlots[Index]
95 Объявляет — const TSharedPtr<IDatasmithMaterialIDElement> InvalidMaterialID;
96 Возвращает InvalidMaterialID
```

<a id="sym-1278313"></a>

## FDatasmithMeshElementImpl::GetMaterialSlotAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 99 · function

```
TSharedPtr<IDatasmithMaterialIDElement> FDatasmithMeshElementImpl::GetMaterialSlotAt(int32 Index)
```

AST · строки 99–107

```
101 Если (MaterialSlots.IsValidIndex(Index))
103   Возвращает MaterialSlots[Index]
105 Объявляет — const TSharedPtr<IDatasmithMaterialIDElement> InvalidMaterialID;
106 Возвращает InvalidMaterialID
```

<a id="sym-1278314"></a>

## FDatasmithClothElementImpl::FDatasmithClothElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 109 · function

```
FDatasmithClothElementImpl::FDatasmithClothElementImpl(const TCHAR * InName)
```

AST · строки 109–115

```
111 Инициализирует — : FDatasmithElementImpl(InName, EDatasmithElementType::Cloth)
114 Вызывает Store.RegisterParameter(File, "File")
```

<a id="sym-1278315"></a>

## FDatasmithKeyValuePropertyImpl::FDatasmithKeyValuePropertyImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 119 · function

```
FDatasmithKeyValuePropertyImpl::FDatasmithKeyValuePropertyImpl(const TCHAR * InName)
```

AST · строки 119–126

```
120 Инициализирует — : FDatasmithElementImpl(InName, EDatasmithElementType::KeyValueProperty) , PropertyType(EDatasmithKeyValuePropertyType::String)
123 Вызывает FDatasmithKeyValuePropertyImpl::SetName(InName)
124 Вызывает Store.RegisterParameter(Value, "Value")
125 Вызывает Store.RegisterParameter(PropertyType, "PropertyType")
```

<a id="sym-1278316"></a>

## FDatasmithKeyValuePropertyImpl::SetPropertyType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 128 · function

```
void FDatasmithKeyValuePropertyImpl::SetPropertyType(EDatasmithKeyValuePropertyType InType)
```

AST · строки 128–132

```
130 Записывает в PropertyType значение InType
131 Вызывает FormatValue()
```

<a id="sym-1278317"></a>

## FDatasmithKeyValuePropertyImpl::SetValue

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 134 · function

```
void FDatasmithKeyValuePropertyImpl::SetValue(const TCHAR * InValue)
```

AST · строки 134–138

```
136 Записывает в Value значение InValue
137 Вызывает FormatValue()
```

<a id="sym-1278318"></a>

## FDatasmithKeyValuePropertyImpl::FormatValue

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 140 · function

```
void FDatasmithKeyValuePropertyImpl::FormatValue()
```

AST · строки 140–160

```
142 Объявляет — FString Tmp = Value;
143 Если ( Tmp.Len() > 0 && ( GetPropertyType() == EDatasmithKeyValuePropertyType::Vector || GetPropertyType() == EDatasmithKeyValuePropertyType::Color ) )
147   Если ( Tmp[0] != TEXT('(') )
149     Вызывает Tmp.InsertAt( 0, TEXT("(") )
152   Если ( Tmp[ Tmp.Len() - 1 ] != TEXT(')') )
154     Обновляет Tmp операцией += с TEXT(")")
157   Вызывает Tmp.ReplaceInline( TEXT(" "), TEXT(",") )
159 Записывает в Value значение Tmp
```

<a id="sym-1278319"></a>

## FDatasmithMaterialIDElementImpl::FDatasmithMaterialIDElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 162 · function

```
FDatasmithMaterialIDElementImpl::FDatasmithMaterialIDElementImpl(const TCHAR * InName)
```

AST · строки 162–168

```
163 Инициализирует — : FDatasmithElementImpl( InName, EDatasmithElementType::MaterialId ) , Id( 0 )
166 Вызывает FDatasmithMaterialIDElementImpl::SetName(InName)
167 Вызывает Store.RegisterParameter(Id, "Id")
```

<a id="sym-1278320"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::FDatasmithHierarchicalInstancedStaticMeshActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 170 · function

```
FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::FDatasmithHierarchicalInstancedStaticMeshActorElementImpl(const TCHAR * InName)
```

AST · строки 170–174

```
171 Инициализирует — : FDatasmithMeshActorElementImpl< IDatasmithHierarchicalInstancedStaticMeshActorElement >(InName, EDatasmithElementType::HierarchicalInstanceStaticMesh)
173 Вызывает Store.RegisterParameter(Instances, "Instaces")
```

<a id="sym-1278321"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::~FDatasmithHierarchicalInstancedStaticMeshActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 176 · function

```
FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::~FDatasmithHierarchicalInstancedStaticMeshActorElementImpl()
```

AST · строки 176–178

```
177 Пустое тело функции.
```

<a id="sym-1278322"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::GetInstancesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 180 · function

```
int32 FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::GetInstancesCount() const
```

AST · строки 180–183

```
182 Возвращает Instances.Get().Num()
```

<a id="sym-1278323"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::ReserveSpaceForInstances

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 185 · function

```
void FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::ReserveSpaceForInstances(int32 NumIntances)
```

AST · строки 185–188

```
187 Вызывает Instances.Get().Reserve(NumIntances)
```

<a id="sym-1278324"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::AddInstance

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 190 · function

```
int32 FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::AddInstance(const FTransform & Transform)
```

AST · строки 190–194

```
192 Вызывает Instances.Get().Add(Transform)
193 Возвращает Instances.Get().Num() - 1
```

<a id="sym-1278325"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::GetInstance

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 196 · function

```
FTransform FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::GetInstance(int32 InstanceIndex) const
```

AST · строки 196–203

```
198 Если (Instances.Get().IsValidIndex(InstanceIndex))
200   Возвращает Instances.Get()[InstanceIndex]
202 Возвращает FTransform()
```

<a id="sym-1278326"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::RemoveInstance

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 205 · function

```
void FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::RemoveInstance(int32 InstanceIndex)
```

AST · строки 205–211

```
207 Если (Instances.Get().IsValidIndex(InstanceIndex))
209   Вызывает Instances.Get().RemoveAtSwap(InstanceIndex)
```

<a id="sym-1278327"></a>

## FDatasmithPostProcessElementImpl::FDatasmithPostProcessElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 213 · function

```
FDatasmithPostProcessElementImpl::FDatasmithPostProcessElementImpl()
```

AST · строки 213–234

```
214 Инициализирует — : FDatasmithElementImpl( TEXT("unnamed"), EDatasmithElementType::PostProcess ) , Temperature(6500.0f) , ColorFilter(FVector3f::ZeroVector) , Vignette(0.0f) , Dof(0.0f) , MotionBlur(0.0f) , Saturation(1.0f) , CameraISO(-1.f) // Negative means don't override , CameraShutterSpeed(-1.f) , Fstop(-1.f)
225 Вызывает Store.RegisterParameter(Temperature, "Temperature" )
226 Вызывает Store.RegisterParameter(Vignette, "Vignette" )
227 Вызывает Store.RegisterParameter(Dof, "Dof" )
228 Вызывает Store.RegisterParameter(MotionBlur, "MotionBlur" )
229 Вызывает Store.RegisterParameter(Saturation, "Saturation" )
230 Вызывает Store.RegisterParameter(ColorFilter, "ColorFilter" )
231 Вызывает Store.RegisterParameter(CameraISO, "CameraISO" )
232 Вызывает Store.RegisterParameter(CameraShutterSpeed, "CameraShutterSpeed" )
233 Вызывает Store.RegisterParameter(Fstop, "Fstop" )
```

<a id="sym-1278328"></a>

## FDatasmithPostProcessVolumeElementImpl::FDatasmithPostProcessVolumeElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 236 · function

```
FDatasmithPostProcessVolumeElementImpl::FDatasmithPostProcessVolumeElementImpl(const TCHAR * InName)
```

AST · строки 236–246

```
237 Инициализирует — : FDatasmithActorElementImpl( InName, EDatasmithElementType::PostProcessVolume ) , Settings(MakeShared<FDatasmithPostProcessElementImpl>()) , bEnabled(true) , bUnbound(true)
242 Вызывает RegisterReferenceProxy(Settings, "Settings" )
244 Вызывает Store.RegisterParameter(bEnabled, "bEnabled" )
245 Вызывает Store.RegisterParameter(bUnbound, "bUnbound" )
```

<a id="sym-1278329"></a>

## FDatasmithCameraActorElementImpl::FDatasmithCameraActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 248 · function

```
FDatasmithCameraActorElementImpl::FDatasmithCameraActorElementImpl(const TCHAR * InName)
```

AST · строки 248–272

```
249 Инициализирует — : FDatasmithActorElementImpl(InName, EDatasmithElementType::Camera) , PostProcess(MakeShared<FDatasmithPostProcessElementImpl>()) , SensorWidth(36.0f) , SensorAspectRatio(1.7777777f) , bEnableDepthOfField(true) , FocusDistance(1000.0f) , FStop(5.6f) , FocalLength(35.0f) , ActorName() , bLookAtAllowRoll(false)
260 Вызывает RegisterReferenceProxy(PostProcess, "PostProcess")
262 Вызывает Store.RegisterParameter(SensorWidth, "SensorWidth" )
263 Вызывает Store.RegisterParameter(SensorAspectRatio, "SensorAspectRatio" )
264 Вызывает Store.RegisterParameter(bEnableDepthOfField, "bEnableDepthOfField")
265 Вызывает Store.RegisterParameter(FocusDistance, "FocusDistance" )
266 Вызывает Store.RegisterParameter(FStop, "FStop" )
267 Вызывает Store.RegisterParameter(FocalLength, "FocalLength" )
268 Вызывает Store.RegisterParameter(ActorName, "ActorName" )
269 Вызывает Store.RegisterParameter(bLookAtAllowRoll, "bLookAtAllowRoll" )
271 Вызывает SetMobility(EDatasmithActorMobilityType::Movable)
```

<a id="sym-1278330"></a>

## FDatasmithCameraActorElementImpl::GetSensorWidth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 274 · function

```
float FDatasmithCameraActorElementImpl::GetSensorWidth() const
```

AST · строки 274–277

```
276 Возвращает SensorWidth
```

<a id="sym-1278331"></a>

## FDatasmithCameraActorElementImpl::SetSensorWidth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 279 · function

```
void FDatasmithCameraActorElementImpl::SetSensorWidth(float InSensorWidth)
```

Выполняет присваивание SensorWidth из InSensorWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 279–282

```
281 Записывает в SensorWidth значение InSensorWidth
```

<a id="sym-1278332"></a>

## FDatasmithCameraActorElementImpl::GetSensorAspectRatio

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 284 · function

```
float FDatasmithCameraActorElementImpl::GetSensorAspectRatio() const
```

AST · строки 284–287

```
286 Возвращает SensorAspectRatio
```

<a id="sym-1278333"></a>

## FDatasmithCameraActorElementImpl::SetSensorAspectRatio

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 289 · function

```
void FDatasmithCameraActorElementImpl::SetSensorAspectRatio(float InSensorAspectRatio)
```

Выполняет присваивание SensorAspectRatio из InSensorAspectRatio. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 289–292

```
291 Записывает в SensorAspectRatio значение InSensorAspectRatio
```

<a id="sym-1278334"></a>

## FDatasmithCameraActorElementImpl::GetFocusDistance

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 294 · function

```
float FDatasmithCameraActorElementImpl::GetFocusDistance() const
```

AST · строки 294–297

```
296 Возвращает FocusDistance
```

<a id="sym-1278335"></a>

## FDatasmithCameraActorElementImpl::SetFocusDistance

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 299 · function

```
void FDatasmithCameraActorElementImpl::SetFocusDistance(float InFocusDistance)
```

Выполняет присваивание FocusDistance из InFocusDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 299–302

```
301 Записывает в FocusDistance значение InFocusDistance
```

<a id="sym-1278336"></a>

## FDatasmithCameraActorElementImpl::GetFStop

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 304 · function

```
float FDatasmithCameraActorElementImpl::GetFStop() const
```

AST · строки 304–307

```
306 Возвращает FStop
```

<a id="sym-1278337"></a>

## FDatasmithCameraActorElementImpl::SetFStop

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 309 · function

```
void FDatasmithCameraActorElementImpl::SetFStop(float InFStop)
```

Выполняет присваивание FStop из InFStop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 309–312

```
311 Записывает в FStop значение InFStop
```

<a id="sym-1278338"></a>

## FDatasmithCameraActorElementImpl::GetFocalLength

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 314 · function

```
float FDatasmithCameraActorElementImpl::GetFocalLength() const
```

AST · строки 314–317

```
316 Возвращает FocalLength
```

<a id="sym-1278339"></a>

## FDatasmithCameraActorElementImpl::SetFocalLength

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 319 · function

```
void FDatasmithCameraActorElementImpl::SetFocalLength(float InFocalLength)
```

Выполняет присваивание FocalLength из InFocalLength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 319–322

```
321 Записывает в FocalLength значение InFocalLength
```

<a id="sym-1278340"></a>

## FDatasmithCameraActorElementImpl::GetPostProcess

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 324 · function

```
TSharedPtr<IDatasmithPostProcessElement> & FDatasmithCameraActorElementImpl::GetPostProcess()
```

Границы Ctags · строки 324–327

```
326 Возвращает PostProcess.Inner
```

<a id="sym-1278341"></a>

## FDatasmithCameraActorElementImpl::GetPostProcess

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 329 · function

```
const TSharedPtr<IDatasmithPostProcessElement> & FDatasmithCameraActorElementImpl::GetPostProcess() const
```

Границы Ctags · строки 329–332

```
331 Возвращает PostProcess.Inner
```

<a id="sym-1278342"></a>

## FDatasmithCameraActorElementImpl::SetPostProcess

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 334 · function

```
void FDatasmithCameraActorElementImpl::SetPostProcess(const TSharedPtr<IDatasmithPostProcessElement> & InPostProcess)
```

Выполняет присваивание PostProcess.Inner из InPostProcess. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 334–337

```
336 Записывает в PostProcess.Inner значение InPostProcess
```

<a id="sym-1278343"></a>

## FDatasmithMaterialElementImpl::FDatasmithMaterialElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 339 · function

```
FDatasmithMaterialElementImpl::FDatasmithMaterialElementImpl(const TCHAR * InName)
```

AST · строки 339–342

```
340 Инициализирует — : FDatasmithBaseMaterialElementImpl(InName, EDatasmithElementType::Material)
341 Пустое тело функции.
```

<a id="sym-1278344"></a>

## FDatasmithMaterialElementImpl::IsSingleShaderMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 344 · function

```
bool FDatasmithMaterialElementImpl::IsSingleShaderMaterial() const
```

AST · строки 344–347

```
346 Возвращает GetShadersCount() == 1
```

<a id="sym-1278345"></a>

## FDatasmithMaterialElementImpl::IsClearCoatMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 349 · function

```
bool FDatasmithMaterialElementImpl::IsClearCoatMaterial() const
```

AST · строки 349–362

```
351 Если (GetShadersCount() != 2)
353   Возвращает false
356 Если (GetShader(0)->GetBlendMode() != EDatasmithBlendMode::ClearCoat)
358   Возвращает false
361 Возвращает true
```

<a id="sym-1278346"></a>

## FDatasmithMaterialElementImpl::AddShader

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 364 · function

```
void FDatasmithMaterialElementImpl::AddShader(const TSharedPtr<IDatasmithShaderElement> & InShader)
```

Передаёт управление Shaders.Add с аргументами InShader. Сам вызов записан как отдельная инструкция.

AST · строки 364–367

```
366 Вызывает Shaders.Add(InShader)
```

<a id="sym-1278347"></a>

## FDatasmithMaterialElementImpl::GetShadersCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 369 · function

```
int32 FDatasmithMaterialElementImpl::GetShadersCount() const
```

AST · строки 369–372

```
371 Возвращает (int32)Shaders.Num()
```

<a id="sym-1278348"></a>

## FDatasmithMaterialElementImpl::GetShader

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 374 · function

```
TSharedPtr<IDatasmithShaderElement> & FDatasmithMaterialElementImpl::GetShader(int32 InIndex)
```

Возвращает результат индексирования Shaders значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Shaders.

Границы Ctags · строки 374–377

```
376 Возвращает Shaders[InIndex]
```

<a id="sym-1278349"></a>

## FDatasmithMaterialElementImpl::GetShader

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 379 · function

```
const TSharedPtr<IDatasmithShaderElement> & FDatasmithMaterialElementImpl::GetShader(int32 InIndex) const
```

Возвращает результат индексирования Shaders значением InIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Shaders.

Границы Ctags · строки 379–382

```
381 Возвращает Shaders[InIndex]
```

<a id="sym-1278350"></a>

## FDatasmithMaterialIntanceElementImpl::FDatasmithMaterialIntanceElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 384 · function

```
FDatasmithMaterialIntanceElementImpl::FDatasmithMaterialIntanceElementImpl(const TCHAR * InName)
```

AST · строки 384–394

```
385 Инициализирует — : FDatasmithBaseMaterialElementImpl(InName, EDatasmithElementType::MaterialInstance) , MaterialType( EDatasmithReferenceMaterialType::Auto ) , Quality( EDatasmithReferenceMaterialQuality::High )
389 Вызывает RegisterReferenceProxy(Properties, "Properties")
391 Вызывает Store.RegisterParameter(MaterialType, "MaterialType" )
392 Вызывает Store.RegisterParameter(Quality, "Quality" )
393 Вызывает Store.RegisterParameter(CustomMaterialPathName, "CustomMaterialPathName")
```

<a id="sym-1278351"></a>

## FDatasmithMaterialIntanceElementImpl::GetProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 396 · function

```
const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMaterialIntanceElementImpl::GetProperty(int32 InIndex) const
```

Границы Ctags · строки 396–399

```
398 Возвращает Properties.IsValidIndex( InIndex ) ? Properties[InIndex] : FDatasmithKeyValuePropertyImpl::NullPropertyPtr
```

<a id="sym-1278352"></a>

## FDatasmithMaterialIntanceElementImpl::GetPropertyByName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 401 · function

```
const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMaterialIntanceElementImpl::GetPropertyByName(const TCHAR * InName) const
```

Границы Ctags · строки 401–407

```
403 Объявляет — int32 Index = Properties.View().IndexOfByPredicate([InName](const TSharedPtr<IDatasmithKeyValueProperty>& Property){ return Property.IsValid() && FCString::Stricmp(Property->GetName(), InName) == 0; });
406 Возвращает GetProperty(Index)
```

<a id="sym-1278353"></a>

## FDatasmithMaterialIntanceElementImpl::GetPropertyByName::__anon096378940102

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 403 · function

```
FDatasmithMaterialIntanceElementImpl::GetPropertyByName::__anon096378940102(const TSharedPtr<IDatasmithKeyValueProperty>& Property)
```

Лямбда AST · строки 403–405

```
403 Захват лямбды — [InName]
404 Возвращает Property.IsValid() && FCString::Stricmp(Property->GetName(), InName) == 0
```

<a id="sym-1278354"></a>

## FDatasmithMaterialIntanceElementImpl::AddProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 409 · function

```
void FDatasmithMaterialIntanceElementImpl::AddProperty(const TSharedPtr<IDatasmithKeyValueProperty> & InProperty)
```

AST · строки 409–425

```
411 Если (!InProperty.IsValid())
413   Завершает вызов без значения
416 Объявляет — const TCHAR* InName = InProperty->GetName();
417 Объявляет — auto elt = Properties.View().FindByPredicate([InName](const TSharedPtr<IDatasmithKeyValueProperty>& Property){ return Property.IsValid() && FCString::Stricmp(Property->GetName(), InName) == 0; });
421 Если ( elt == nullptr )
423   Вызывает Properties.Add( InProperty )
```

<a id="sym-1278355"></a>

## FDatasmithMaterialIntanceElementImpl::AddProperty::__anon096378940202

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 417 · function

```
FDatasmithMaterialIntanceElementImpl::AddProperty::__anon096378940202(const TSharedPtr<IDatasmithKeyValueProperty>& Property)
```

Лямбда AST · строки 417–419

```
417 Захват лямбды — [InName]
418 Возвращает Property.IsValid() && FCString::Stricmp(Property->GetName(), InName) == 0
```

<a id="sym-1278356"></a>

## FDatasmithMaterialIntanceElementImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 427 · function

```
FMD5Hash FDatasmithMaterialIntanceElementImpl::CalculateElementHash(bool bForce)
```

AST · строки 427–456

```
429 Если (ElementHash.IsValid() && !bForce)
431   Возвращает ElementHash
434 Объявляет — FMD5 MD5;
435 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&MaterialType), sizeof(MaterialType))
436 Вызывает MD5.Update(reinterpret_cast<const uint8*>(&Quality), sizeof(Quality))
438 Объявляет — const FString& CustomName = CustomMaterialPathName;
439 Если (!CustomName.IsEmpty())
441   Вызывает MD5.Update(reinterpret_cast<const uint8*>(*CustomName), CustomName.Len() * sizeof(TCHAR))
444 Перебор — for (const TSharedPtr<IDatasmithKeyValueProperty>& Property : Properties.View())
446   Объявляет — const TCHAR* PropertyName = Property->GetName();
447   Вызывает MD5.Update(reinterpret_cast<const uint8*>(PropertyName), TCString<TCHAR>::Strlen(PropertyName) * sizeof(TCHAR))
448   Объявляет — const TCHAR* PropertyValue = Property->GetValue();
449   Вызывает MD5.Update(reinterpret_cast<const uint8*>(PropertyValue), TCString<TCHAR>::Strlen(PropertyValue) * sizeof(TCHAR))
450   Объявляет — EDatasmithKeyValuePropertyType PropertyType = Property->GetPropertyType();
451   Вызывает MD5.Update(reinterpret_cast<const uint8*>(&PropertyType), sizeof(PropertyType))
454 Вызывает ElementHash.Set(MD5)
455 Возвращает ElementHash
```

<a id="sym-1278357"></a>

## FDatasmithEnvironmentElementImpl::FDatasmithEnvironmentElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 458 · function

```
FDatasmithEnvironmentElementImpl::FDatasmithEnvironmentElementImpl(const TCHAR * InName)
```

AST · строки 458–464

```
459 Инициализирует — : FDatasmithLightActorElementImpl(InName, EDatasmithElementType::EnvironmentLight) , EnvironmentComp( MakeShared<FDatasmithCompositeTextureImpl>() ) , bIsIlluminationMap(false)
463 Вызывает Store.RegisterParameter(bIsIlluminationMap, "bIsIlluminationMap" )
```

<a id="sym-1278358"></a>

## FDatasmithEnvironmentElementImpl::GetEnvironmentComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 466 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithEnvironmentElementImpl::GetEnvironmentComp()
```

Границы Ctags · строки 466–469

```
468 Возвращает EnvironmentComp
```

<a id="sym-1278359"></a>

## FDatasmithEnvironmentElementImpl::GetEnvironmentComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 471 · function

```
const TSharedPtr<IDatasmithCompositeTexture> & FDatasmithEnvironmentElementImpl::GetEnvironmentComp() const
```

Границы Ctags · строки 471–474

```
473 Возвращает EnvironmentComp
```

<a id="sym-1278360"></a>

## FDatasmithEnvironmentElementImpl::SetEnvironmentComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 476 · function

```
void FDatasmithEnvironmentElementImpl::SetEnvironmentComp(const TSharedPtr<IDatasmithCompositeTexture> & InEnvironmentComp)
```

Выполняет присваивание EnvironmentComp из InEnvironmentComp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 476–479

```
478 Записывает в EnvironmentComp значение InEnvironmentComp
```

<a id="sym-1278361"></a>

## FDatasmithEnvironmentElementImpl::GetIsIlluminationMap

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 481 · function

```
bool FDatasmithEnvironmentElementImpl::GetIsIlluminationMap() const
```

AST · строки 481–484

```
483 Возвращает bIsIlluminationMap
```

<a id="sym-1278362"></a>

## FDatasmithEnvironmentElementImpl::SetIsIlluminationMap

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 486 · function

```
void FDatasmithEnvironmentElementImpl::SetIsIlluminationMap(bool bInIsIlluminationMap)
```

Выполняет присваивание bIsIlluminationMap из bInIsIlluminationMap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 486–489

```
488 Записывает в bIsIlluminationMap значение bInIsIlluminationMap
```

<a id="sym-1278363"></a>

## FDatasmithTextureElementImpl::FDatasmithTextureElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 491 · function

```
FDatasmithTextureElementImpl::FDatasmithTextureElementImpl(const TCHAR * InName)
```

AST · строки 491–516

```
492 Инициализирует — : FDatasmithElementImpl( InName, EDatasmithElementType::Texture )
494 Записывает в TextureMode значение EDatasmithTextureMode::Other
495 Записывает в TextureFilter значение EDatasmithTextureFilter::Default
496 Записывает в TextureAddressX значение EDatasmithTextureAddress::Wrap
497 Записывает в TextureAddressY значение EDatasmithTextureAddress::Wrap
498 Записывает в bAllowResize значение true
499 Записывает в RGBCurve значение -1.0
500 Записывает в ColorSpace значение EDatasmithColorSpace::Default
502 Записывает в Data значение nullptr
503 Записывает в DataSize значение 0
505 Вызывает Store.RegisterParameter(File, "File" )
506 Вызывает Store.RegisterParameter(FileHash, "FileHash" )
507 Вызывает Store.RegisterParameter(RGBCurve, "RGBCurve" )
508 Вызывает Store.RegisterParameter(ColorSpace, "ColorSpace" )
509 Вызывает Store.RegisterParameter(TextureMode, "TextureMode" )
510 Вызывает Store.RegisterParameter(TextureFilter, "TextureFilter" )
511 Вызывает Store.RegisterParameter(TextureAddressX, "TextureAddressX")
512 Вызывает Store.RegisterParameter(TextureAddressY, "TextureAddressY")
513 Вызывает Store.RegisterParameter(bAllowResize, "bAllowResize" )
515 Вызывает Store.RegisterParameter(TextureFormat, "TextureFormat" )
```

<a id="sym-1278364"></a>

## FDatasmithTextureElementImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 518 · function

```
FMD5Hash FDatasmithTextureElementImpl::CalculateElementHash(bool bForce)
```

AST · строки 518–545

```
520 Если (ElementHash.IsValid() && !bForce)
522   Возвращает ElementHash
524 Объявляет — FMD5 MD5;
526 Если (!FileHash.Get().IsValid() && GetFile() != nullptr && FCString::Strlen(GetFile()) > 0)
528   Записывает в FileHash значение FMD5Hash::HashFile(GetFile())
530 Объявляет — const FMD5Hash& FileHashValue = FileHash.Get();
531 Вызывает MD5.Update(FileHashValue.GetBytes(), FileHashValue.GetSize())
532 Вызывает MD5.Update(reinterpret_cast<uint8*>(&RGBCurve), sizeof(RGBCurve))
533 Вызывает MD5.Update(reinterpret_cast<uint8*>(&TextureMode), sizeof(TextureMode))
534 Вызывает MD5.Update(reinterpret_cast<uint8*>(&TextureFilter), sizeof(TextureFilter))
535 Вызывает MD5.Update(reinterpret_cast<uint8*>(&TextureAddressX), sizeof(TextureAddressX))
536 Вызывает MD5.Update(reinterpret_cast<uint8*>(&TextureAddressY), sizeof(TextureAddressY))
538 Если (DataSize > 0 && Data != nullptr)
540   Вызывает MD5.Update(Data, DataSize)
543 Вызывает ElementHash.Set(MD5)
544 Возвращает ElementHash
```

<a id="sym-1278365"></a>

## FDatasmithTextureElementImpl::GetFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 547 · function

```
const TCHAR * FDatasmithTextureElementImpl::GetFile() const
```

AST · строки 547–550

```
549 Возвращает *(FString&)File
```

<a id="sym-1278366"></a>

## FDatasmithTextureElementImpl::SetFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 552 · function

```
void FDatasmithTextureElementImpl::SetFile(const TCHAR * InFile)
```

Выполняет присваивание File из InFile. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 552–555

```
554 Записывает в File значение InFile
```

<a id="sym-1278367"></a>

## FDatasmithTextureElementImpl::GetTextureMode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 557 · function

```
EDatasmithTextureMode FDatasmithTextureElementImpl::GetTextureMode() const
```

AST · строки 557–560

```
559 Возвращает TextureMode
```

<a id="sym-1278368"></a>

## FDatasmithTextureElementImpl::SetData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 562 · function

```
void FDatasmithTextureElementImpl::SetData(const uint8 * InData,uint32 InDataSize,EDatasmithTextureFormat InFormat)
```

AST · строки 562–567

```
564 Записывает в Data значение InData
565 Записывает в DataSize значение InDataSize
566 Записывает в TextureFormat значение InFormat
```

<a id="sym-1278369"></a>

## FDatasmithTextureElementImpl::GetData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 569 · function

```
const uint8 * FDatasmithTextureElementImpl::GetData(uint32 & OutDataSize,EDatasmithTextureFormat & OutFormat) const
```

AST · строки 569–574

```
571 Записывает в OutDataSize значение DataSize
572 Записывает в OutFormat значение TextureFormat
573 Возвращает Data
```

<a id="sym-1278370"></a>

## FDatasmithTextureElementImpl::SetTextureMode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 576 · function

```
void FDatasmithTextureElementImpl::SetTextureMode(EDatasmithTextureMode InMode)
```

Выполняет присваивание TextureMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 576–579

```
578 Записывает в TextureMode значение InMode
```

<a id="sym-1278371"></a>

## FDatasmithTextureElementImpl::GetTextureFilter

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 581 · function

```
EDatasmithTextureFilter FDatasmithTextureElementImpl::GetTextureFilter() const
```

AST · строки 581–584

```
583 Возвращает TextureFilter
```

<a id="sym-1278372"></a>

## FDatasmithTextureElementImpl::SetTextureFilter

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 586 · function

```
void FDatasmithTextureElementImpl::SetTextureFilter(EDatasmithTextureFilter InFilter)
```

Выполняет присваивание TextureFilter из InFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 586–589

```
588 Записывает в TextureFilter значение InFilter
```

<a id="sym-1278373"></a>

## FDatasmithTextureElementImpl::GetTextureAddressX

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 591 · function

```
EDatasmithTextureAddress FDatasmithTextureElementImpl::GetTextureAddressX() const
```

AST · строки 591–594

```
593 Возвращает TextureAddressX
```

<a id="sym-1278374"></a>

## FDatasmithTextureElementImpl::SetTextureAddressX

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 596 · function

```
void FDatasmithTextureElementImpl::SetTextureAddressX(EDatasmithTextureAddress InMode)
```

Выполняет присваивание TextureAddressX из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 596–599

```
598 Записывает в TextureAddressX значение InMode
```

<a id="sym-1278375"></a>

## FDatasmithTextureElementImpl::GetTextureAddressY

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 601 · function

```
EDatasmithTextureAddress FDatasmithTextureElementImpl::GetTextureAddressY() const
```

AST · строки 601–604

```
603 Возвращает TextureAddressY
```

<a id="sym-1278376"></a>

## FDatasmithTextureElementImpl::SetTextureAddressY

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 606 · function

```
void FDatasmithTextureElementImpl::SetTextureAddressY(EDatasmithTextureAddress InMode)
```

Выполняет присваивание TextureAddressY из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 606–609

```
608 Записывает в TextureAddressY значение InMode
```

<a id="sym-1278377"></a>

## FDatasmithTextureElementImpl::GetAllowResize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 611 · function

```
bool FDatasmithTextureElementImpl::GetAllowResize() const
```

AST · строки 611–614

```
613 Возвращает bAllowResize
```

<a id="sym-1278378"></a>

## FDatasmithTextureElementImpl::SetAllowResize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 616 · function

```
void FDatasmithTextureElementImpl::SetAllowResize(bool bInAllowResize)
```

Выполняет присваивание bAllowResize из bInAllowResize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 616–619

```
618 Записывает в bAllowResize значение bInAllowResize
```

<a id="sym-1278379"></a>

## FDatasmithTextureElementImpl::GetRGBCurve

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 621 · function

```
float FDatasmithTextureElementImpl::GetRGBCurve() const
```

AST · строки 621–624

```
623 Возвращает RGBCurve
```

<a id="sym-1278380"></a>

## FDatasmithTextureElementImpl::SetRGBCurve

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 626 · function

```
void FDatasmithTextureElementImpl::SetRGBCurve(float InRGBCurve)
```

Выполняет присваивание RGBCurve из InRGBCurve. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 626–629

```
628 Записывает в RGBCurve значение InRGBCurve
```

<a id="sym-1278381"></a>

## FDatasmithTextureElementImpl::GetSRGB

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 631 · function

```
EDatasmithColorSpace FDatasmithTextureElementImpl::GetSRGB() const
```

AST · строки 631–634

```
633 Возвращает ColorSpace
```

<a id="sym-1278382"></a>

## FDatasmithTextureElementImpl::SetSRGB

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 636 · function

```
void FDatasmithTextureElementImpl::SetSRGB(EDatasmithColorSpace Option)
```

Выполняет присваивание ColorSpace из Option. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 636–639

```
638 Записывает в ColorSpace значение Option
```

<a id="sym-1278383"></a>

## FDatasmithShaderElementImpl::FDatasmithShaderElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 641 · function

```
FDatasmithShaderElementImpl::FDatasmithShaderElementImpl(const TCHAR * InName)
```

AST · строки 641–687

```
642 Инициализирует — : FDatasmithElementImpl( InName, EDatasmithElementType::Shader ) , IOR(0.0) , IORk(0.0) , IORRefra(0.0) , BumpAmount(1.0) , bTwoSided(false) , DiffuseColor(FLinearColor(0.f, 0.f, 0.f)) , DiffuseComp( new FDatasmithCompositeTextureImpl() ) , ReflectanceColor(FLinearColor(0.f, 0.f, 0.f)) , RefleComp( new FDatasmithCompositeTextureImpl() ) , Roughness(0.01) , RoughnessComp( new FDatasmithCompositeTextureImpl() ) , NormalComp( new FDatasmithCompositeTextureImpl() ) , BumpComp( new FDatasmithCompositeTextureImpl() ) , TransparencyColor(FLinearColor(0.f, 0.f, 0.f)) , TransComp( new FDatasmithCompositeTextureImpl() ) , MaskComp( new FDatasmithCompositeTextureImpl() ) , Displace(0.0) , DisplaceSubDivision(0) , DisplaceComp( new FDatasmithCompositeTextureImpl() ) , Metal(0.0) , MetalComp(new FDatasmithCompositeTextureImpl()) , EmitColor(FLinearColor(0.f, 0.f, 0.f)) , EmitTemperature(0) , EmitPower(0) , EmitComp( new FDatasmithCompositeTextureImpl() ) , bLightOnly(false) , WeightColor(FLinearColor(0.f, 0.f, 0.f)) , WeightComp(new FDatasmithCompositeTextureImpl()) , WeightValue(1.0) , BlendMode(EDatasmithBlendMode::Alpha) , bIsStackedLayer(false) , ShaderUsage(EDatasmithShaderUsage::Surface) , bUseEmissiveForDynamicAreaLighting(false)
677 Вызывает FDatasmithShaderElementImpl::GetDiffuseComp()->SetBaseNames(DATASMITH_DIFFUSETEXNAME, DATASMITH_DIFFUSECOLNAME, TEXT("unsupported"), DATASMITH_DIFFUSECOMPNAME)
678 Вызывает FDatasmithShaderElementImpl::GetRefleComp()->SetBaseNames(DATASMITH_REFLETEXNAME, DATASMITH_REFLECOLNAME, TEXT("unsupported"), DATASMITH_REFLECOMPNAME)
679 Вызывает FDatasmithShaderElementImpl::GetRoughnessComp()->SetBaseNames(DATASMITH_ROUGHNESSTEXNAME, TEXT("unsupported"), DATASMITH_ROUGHNESSVALUENAME, DATASMITH_ROUGHNESSCOMPNAME)
680 Вызывает FDatasmithShaderElementImpl::GetNormalComp()->SetBaseNames(DATASMITH_NORMALTEXNAME, TEXT("unsupported"), DATASMITH_BUMPVALUENAME, DATASMITH_NORMALCOMPNAME)
681 Вызывает FDatasmithShaderElementImpl::GetBumpComp()->SetBaseNames(DATASMITH_BUMPTEXNAME, TEXT("unsupported"), DATASMITH_BUMPVALUENAME, DATASMITH_BUMPCOMPNAME)
682 Вызывает FDatasmithShaderElementImpl::GetTransComp()->SetBaseNames(DATASMITH_TRANSPTEXNAME, DATASMITH_TRANSPCOLNAME, TEXT("unsupported"), DATASMITH_TRANSPCOMPNAME)
683 Вызывает FDatasmithShaderElementImpl::GetMaskComp()->SetBaseNames(DATASMITH_CLIPTEXNAME, TEXT("unsupported"), TEXT("unsupported"), DATASMITH_CLIPCOMPNAME)
684 Вызывает FDatasmithShaderElementImpl::GetMetalComp()->SetBaseNames(DATASMITH_METALTEXNAME, TEXT("unsupported"), DATASMITH_METALVALUENAME, DATASMITH_METALCOMPNAME)
685 Вызывает FDatasmithShaderElementImpl::GetEmitComp()->SetBaseNames(DATASMITH_EMITTEXNAME, DATASMITH_EMITCOLNAME, TEXT("unsupported"), DATASMITH_EMITCOMPNAME)
686 Вызывает FDatasmithShaderElementImpl::GetWeightComp()->SetBaseNames(DATASMITH_WEIGHTTEXNAME, DATASMITH_WEIGHTCOLNAME, DATASMITH_WEIGHTVALUENAME, DATASMITH_WEIGHTCOMPNAME)
```

<a id="sym-1278384"></a>

## FDatasmithCompositeSurface::FDatasmithCompositeSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 689 · function

```
FDatasmithCompositeSurface::FDatasmithCompositeSurface(const TSharedPtr<IDatasmithCompositeTexture> & SubComp)
```

AST · строки 689–696

```
691 Записывает в ParamTextures значение TEXT("")
692 Записывает в ParamSampler значение FDatasmithTextureSampler()
693 Записывает в ParamSubComposite значение SubComp
694 Записывает в ParamColor значение FLinearColor()
695 Записывает в bParamUseTexture значение true
```

<a id="sym-1278385"></a>

## FDatasmithCompositeSurface::FDatasmithCompositeSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 698 · function

```
FDatasmithCompositeSurface::FDatasmithCompositeSurface(const TCHAR * InTexture,FDatasmithTextureSampler InTexUV)
```

AST · строки 698–705

```
700 Записывает в ParamTextures значение FDatasmithUtils::SanitizeObjectName(InTexture)
701 Записывает в ParamSampler значение InTexUV
702 Записывает в ParamSubComposite значение FDatasmithSceneFactory::CreateCompositeTexture()
703 Записывает в ParamColor значение FLinearColor()
704 Записывает в bParamUseTexture значение true
```

<a id="sym-1278386"></a>

## FDatasmithCompositeSurface::FDatasmithCompositeSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 707 · function

```
FDatasmithCompositeSurface::FDatasmithCompositeSurface(const FLinearColor & InColor)
```

AST · строки 707–714

```
709 Записывает в ParamTextures значение TEXT("")
710 Записывает в ParamSampler значение FDatasmithTextureSampler()
711 Записывает в ParamSubComposite значение FDatasmithSceneFactory::CreateCompositeTexture()
712 Записывает в ParamColor значение InColor
713 Записывает в bParamUseTexture значение false
```

<a id="sym-1278387"></a>

## FDatasmithCompositeSurface::GetUseTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 716 · function

```
bool FDatasmithCompositeSurface::GetUseTexture() const
```

AST · строки 716–719

```
718 Возвращает (bParamUseTexture == true && !ParamSubComposite->IsValid())
```

<a id="sym-1278388"></a>

## FDatasmithCompositeSurface::GetUseComposite

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 721 · function

```
bool FDatasmithCompositeSurface::GetUseComposite() const
```

AST · строки 721–724

```
723 Возвращает (bParamUseTexture == true && ParamSubComposite->IsValid())
```

<a id="sym-1278389"></a>

## FDatasmithCompositeSurface::GetUseColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 726 · function

```
bool FDatasmithCompositeSurface::GetUseColor() const
```

Возвращает результат применения оператора ! к bParamUseTexture.

AST · строки 726–729

```
728 Возвращает !bParamUseTexture
```

<a id="sym-1278390"></a>

## FDatasmithCompositeSurface::GetParamTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 731 · function

```
FDatasmithTextureSampler & FDatasmithCompositeSurface::GetParamTextureSampler()
```

Границы Ctags · строки 731–734

```
733 Возвращает ParamSampler
```

<a id="sym-1278391"></a>

## FDatasmithCompositeSurface::GetParamTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 736 · function

```
const TCHAR * FDatasmithCompositeSurface::GetParamTexture() const
```

AST · строки 736–739

```
738 Возвращает *ParamTextures
```

<a id="sym-1278392"></a>

## FDatasmithCompositeSurface::SetParamTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 741 · function

```
void FDatasmithCompositeSurface::SetParamTexture(const TCHAR * InTexture)
```

AST · строки 741–744

```
743 Записывает в ParamTextures значение FDatasmithUtils::SanitizeObjectName(InTexture)
```

<a id="sym-1278393"></a>

## FDatasmithCompositeSurface::GetParamColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 746 · function

```
const FLinearColor & FDatasmithCompositeSurface::GetParamColor() const
```

Границы Ctags · строки 746–749

```
748 Возвращает ParamColor
```

<a id="sym-1278394"></a>

## FDatasmithCompositeSurface::GetParamSubComposite

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 751 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithCompositeSurface::GetParamSubComposite()
```

Границы Ctags · строки 751–754

```
753 Возвращает ParamSubComposite
```

<a id="sym-1278395"></a>

## FDatasmithCompositeTextureImpl::FDatasmithCompositeTextureImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 756 · function

```
FDatasmithCompositeTextureImpl::FDatasmithCompositeTextureImpl()
```

AST · строки 756–764

```
758 Записывает в CompMode значение EDatasmithCompMode::Regular
760 Записывает в BaseTexName значение DATASMITH_TEXTURENAME
761 Записывает в BaseColName значение DATASMITH_COLORNAME
762 Записывает в BaseValName значение DATASMITH_VALUE1NAME
763 Записывает в BaseCompName значение DATASMITH_TEXTURECOMPNAME
```

<a id="sym-1278396"></a>

## FDatasmithCompositeTextureImpl::IsValid

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 766 · function

```
bool FDatasmithCompositeTextureImpl::IsValid() const
```

AST · строки 766–769

```
768 Возвращает ( ParamSurfaces.Num() != 0 || ParamVal1.Num() != 0 )
```

<a id="sym-1278397"></a>

## FDatasmithCompositeTextureImpl::GetUseTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 771 · function

```
bool FDatasmithCompositeTextureImpl::GetUseTexture(int32 InIndex)
```

AST · строки 771–780

```
773 Вызывает ensure( ParamSurfaces.IsValidIndex( InIndex ) )
774 Если ( !ParamSurfaces.IsValidIndex( InIndex ) )
776   Возвращает false
779 Возвращает ParamSurfaces[InIndex].GetUseTexture()
```

<a id="sym-1278398"></a>

## FDatasmithCompositeTextureImpl::GetParamTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 782 · function

```
const TCHAR * FDatasmithCompositeTextureImpl::GetParamTexture(int32 InIndex)
```

AST · строки 782–791

```
784 Вызывает ensure( ParamSurfaces.IsValidIndex( InIndex ) )
785 Если ( !ParamSurfaces.IsValidIndex( InIndex ) )
787   Возвращает TEXT("")
790 Возвращает ParamSurfaces[InIndex].GetParamTexture()
```

<a id="sym-1278399"></a>

## FDatasmithCompositeTextureImpl::SetParamTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 793 · function

```
void FDatasmithCompositeTextureImpl::SetParamTexture(int32 InIndex,const TCHAR * InTexture)
```

AST · строки 793–799

```
795 Если (ParamSurfaces.IsValidIndex(InIndex) )
797   Вызывает ParamSurfaces[InIndex].SetParamTexture(InTexture)
```

<a id="sym-1278400"></a>

## FDatasmithCompositeTextureImpl::GetParamTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 803 · function

```
FDatasmithTextureSampler & FDatasmithCompositeTextureImpl::GetParamTextureSampler(int32 InIndex)
```

Границы Ctags · строки 803–812

```
805 Вызывает ensure(ParamSurfaces.IsValidIndex( InIndex ) )
806 Если ( !ParamSurfaces.IsValidIndex( InIndex ) )
808   Возвращает DefaultTextureSampler
811 Возвращает ParamSurfaces[InIndex].GetParamTextureSampler()
```

<a id="sym-1278401"></a>

## FDatasmithCompositeTextureImpl::GetUseColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 814 · function

```
bool FDatasmithCompositeTextureImpl::GetUseColor(int32 InIndex)
```

AST · строки 814–823

```
816 Вызывает ensure(ParamSurfaces.IsValidIndex( InIndex ) )
817 Если ( !ParamSurfaces.IsValidIndex( InIndex ) )
819   Возвращает true
822 Возвращает ParamSurfaces[InIndex].GetUseColor()
```

<a id="sym-1278402"></a>

## FDatasmithCompositeTextureImpl::GetParamColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 825 · function

```
const FLinearColor & FDatasmithCompositeTextureImpl::GetParamColor(int32 InIndex)
```

Границы Ctags · строки 825–834

```
827 Вызывает ensure(ParamSurfaces.IsValidIndex( InIndex ) )
828 Если ( !ParamSurfaces.IsValidIndex( InIndex ) )
830   Возвращает FLinearColor::Black
833 Возвращает ParamSurfaces[InIndex].GetParamColor()
```

<a id="sym-1278403"></a>

## FDatasmithCompositeTextureImpl::GetUseComposite

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 836 · function

```
bool FDatasmithCompositeTextureImpl::GetUseComposite(int32 InIndex)
```

AST · строки 836–845

```
838 Вызывает ensure(ParamSurfaces.IsValidIndex( InIndex ))
839 Если ( !ParamSurfaces.IsValidIndex( InIndex ))
841   Возвращает false
844 Возвращает (ParamSurfaces[InIndex].GetUseComposite())
```

<a id="sym-1278404"></a>

## FDatasmithCompositeTextureImpl::GetParamVal1

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 847 · function

```
IDatasmithCompositeTexture::ParamVal FDatasmithCompositeTextureImpl::GetParamVal1(int32 InIndex) const
```

AST · строки 847–856

```
849 Вызывает ensure( ParamVal1.IsValidIndex( InIndex ) )
850 Если ( !ParamVal1.IsValidIndex( InIndex ) )
852   Возвращает ParamVal( 0, TEXT("") )
855 Возвращает ParamVal( ParamVal1[InIndex].Key, *ParamVal1[InIndex].Value )
```

<a id="sym-1278405"></a>

## FDatasmithCompositeTextureImpl::GetParamVal2

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 858 · function

```
IDatasmithCompositeTexture::ParamVal FDatasmithCompositeTextureImpl::GetParamVal2(int32 InIndex) const
```

AST · строки 858–867

```
860 Вызывает ensure( ParamVal2.IsValidIndex( InIndex ) )
861 Если ( !ParamVal2.IsValidIndex( InIndex ) )
863   Возвращает ParamVal( 0, TEXT("") )
866 Возвращает ParamVal( ParamVal2[InIndex].Key, *ParamVal2[InIndex].Value )
```

<a id="sym-1278406"></a>

## FDatasmithCompositeTextureImpl::GetParamMask

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 869 · function

```
const TCHAR * FDatasmithCompositeTextureImpl::GetParamMask(int32 InIndex)
```

AST · строки 869–878

```
871 Вызывает ensure(ParamMaskSurfaces.IsValidIndex(InIndex))
872 Если (!ParamMaskSurfaces.IsValidIndex(InIndex))
874   Возвращает TEXT("")
877 Возвращает ParamMaskSurfaces[InIndex].GetParamTexture()
```

<a id="sym-1278407"></a>

## FDatasmithCompositeTextureImpl::GetParamMaskColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 880 · function

```
const FLinearColor & FDatasmithCompositeTextureImpl::GetParamMaskColor(int32 InIndex) const
```

Границы Ctags · строки 880–889

```
882 Вызывает ensure(ParamMaskSurfaces.IsValidIndex(InIndex))
883 Если (!ParamMaskSurfaces.IsValidIndex(InIndex))
885   Возвращает FLinearColor::Black
888 Возвращает ParamMaskSurfaces[InIndex].GetParamColor()
```

<a id="sym-1278408"></a>

## FDatasmithCompositeTextureImpl::GetMaskUseComposite

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 891 · function

```
bool FDatasmithCompositeTextureImpl::GetMaskUseComposite(int32 InIndex) const
```

AST · строки 891–900

```
893 Вызывает ensure(ParamMaskSurfaces.IsValidIndex( InIndex ) )
894 Если ( !ParamMaskSurfaces.IsValidIndex( InIndex ) )
896   Возвращает false
899 Возвращает ParamMaskSurfaces[InIndex].GetUseComposite()
```

<a id="sym-1278409"></a>

## FDatasmithCompositeTextureImpl::GetParamMaskTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 902 · function

```
FDatasmithTextureSampler FDatasmithCompositeTextureImpl::GetParamMaskTextureSampler(int32 InIndex)
```

AST · строки 902–911

```
904 Вызывает ensure(ParamMaskSurfaces.IsValidIndex( InIndex ) )
905 Если ( !ParamMaskSurfaces.IsValidIndex( InIndex ) )
907   Возвращает FDatasmithTextureSampler()
910 Возвращает ParamMaskSurfaces[InIndex].GetParamTextureSampler()
```

<a id="sym-1278410"></a>

## FDatasmithCompositeTextureImpl::GetParamSubComposite

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 915 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithCompositeTextureImpl::GetParamSubComposite(int32 InIndex)
```

Границы Ctags · строки 915–924

```
917 Вызывает ensure(ParamSurfaces.IsValidIndex( InIndex ) )
918 Если ( !ParamSurfaces.IsValidIndex( InIndex ) )
920   Возвращает InvalidCompositeTexture
923 Возвращает ParamSurfaces[InIndex].GetParamSubComposite()
```

<a id="sym-1278411"></a>

## FDatasmithCompositeTextureImpl::GetParamMaskSubComposite

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 926 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithCompositeTextureImpl::GetParamMaskSubComposite(int32 InIndex)
```

Границы Ctags · строки 926–935

```
928 Вызывает ensure(ParamMaskSurfaces.IsValidIndex( InIndex ) )
929 Если ( !ParamMaskSurfaces.IsValidIndex( InIndex ) )
931   Возвращает InvalidCompositeTexture
934 Возвращает ParamMaskSurfaces[InIndex].GetParamSubComposite()
```

<a id="sym-1278412"></a>

## FDatasmithCompositeTextureImpl::SetBaseNames

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 937 · function

```
void FDatasmithCompositeTextureImpl::SetBaseNames(const TCHAR * InTextureName,const TCHAR * InColorName,const TCHAR * InValueName,const TCHAR * InCompName)
```

AST · строки 937–943

```
939 Записывает в BaseTexName значение InTextureName
940 Записывает в BaseColName значение InColorName
941 Записывает в BaseValName значение InValueName
942 Записывает в BaseCompName значение InCompName
```

<a id="sym-1278413"></a>

## FDatasmithMetaDataElementImpl::FDatasmithMetaDataElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 945 · function

```
FDatasmithMetaDataElementImpl::FDatasmithMetaDataElementImpl(const TCHAR * InName)
```

AST · строки 945–950

```
946 Инициализирует — : FDatasmithElementImpl(InName, EDatasmithElementType::MetaData)
948 Вызывает RegisterReferenceProxy(AssociatedElement, "AssociatedElement")
949 Вызывает RegisterReferenceProxy(Properties, "Properties")
```

<a id="sym-1278414"></a>

## FDatasmithMetaDataElementImpl::GetProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 952 · function

```
const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMetaDataElementImpl::GetProperty(int32 Index) const
```

Границы Ctags · строки 952–955

```
954 Возвращает Properties.IsValidIndex(Index) ? Properties[Index] : FDatasmithKeyValuePropertyImpl::NullPropertyPtr
```

<a id="sym-1278415"></a>

## FDatasmithMetaDataElementImpl::GetPropertyByName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 957 · function

```
const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMetaDataElementImpl::GetPropertyByName(const TCHAR * InName) const
```

Границы Ctags · строки 957–963

```
959 Объявляет — int32 Index = Properties.View().IndexOfByPredicate([InName](const TSharedPtr<IDatasmithKeyValueProperty>& Property){ return Property.IsValid() && FCString::Stricmp(Property->GetName(), InName) == 0; });
962 Возвращает GetProperty(Index)
```

<a id="sym-1278416"></a>

## FDatasmithMetaDataElementImpl::GetPropertyByName::__anon096378940302

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 959 · function

```
FDatasmithMetaDataElementImpl::GetPropertyByName::__anon096378940302(const TSharedPtr<IDatasmithKeyValueProperty>& Property)
```

Лямбда AST · строки 959–961

```
959 Захват лямбды — [InName]
960 Возвращает Property.IsValid() && FCString::Stricmp(Property->GetName(), InName) == 0
```

<a id="sym-1278417"></a>

## FDatasmithMetaDataElementImpl::AddProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 965 · function

```
void FDatasmithMetaDataElementImpl::AddProperty(const TSharedPtr<IDatasmithKeyValueProperty> & InProperty)
```

AST · строки 965–980

```
967 Если (!InProperty.IsValid())
969   Завершает вызов без значения
971 Объявляет — const TCHAR* InName = InProperty->GetName();
972 Объявляет — auto elt = Properties.View().FindByPredicate([InName](const TSharedPtr<IDatasmithKeyValueProperty>& Property){ return Property.IsValid() && FCString::Stricmp(Property->GetName(), InName) == 0; });
976 Если ( elt == nullptr )
978   Вызывает Properties.Add( InProperty )
```

<a id="sym-1278418"></a>

## FDatasmithMetaDataElementImpl::AddProperty::__anon096378940402

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 972 · function

```
FDatasmithMetaDataElementImpl::AddProperty::__anon096378940402(const TSharedPtr<IDatasmithKeyValueProperty>& Property)
```

Лямбда AST · строки 972–974

```
972 Захват лямбды — [InName]
973 Возвращает Property.IsValid() && FCString::Stricmp(Property->GetName(), InName) == 0
```

<a id="sym-1278419"></a>

## FDatasmithMetaDataElementImpl::RemoveProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 982 · function

```
void FDatasmithMetaDataElementImpl::RemoveProperty(const TSharedPtr<IDatasmithKeyValueProperty> & Property)
```

AST · строки 982–985

```
984 Вызывает Properties.Edit().Remove( Property )
```

<a id="sym-1278420"></a>

## FDatasmithMetaDataElementImpl::ResetProperties

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 987 · function

```
void FDatasmithMetaDataElementImpl::ResetProperties()
```

AST · строки 987–990

```
989 Вызывает Properties.Edit().Reset()
```

<a id="sym-1278421"></a>

## FDatasmithDecalActorElementImpl::FDatasmithDecalActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 992 · function

```
FDatasmithDecalActorElementImpl::FDatasmithDecalActorElementImpl(const TCHAR * InName)
```

AST · строки 992–1004

```
993 Инициализирует — : FDatasmithCustomActorElementImpl( InName, EDatasmithElementType::Decal )
995 Вызывает SetClassOrPathName(TEXT("DecalActor"))
997 Объявляет — const TCHAR* SortOrderPropertyName = TEXT("DECAL_SORT_ORDER_PROP");
998 Объявляет — const TCHAR* DimensionsPropertyName = TEXT("DECAL_DIMENSIONS_PROP");
999 Объявляет — const TCHAR* MaterialPropertyName = TEXT("DECAL_MATERIAL_PROP");
1001 Записывает в SortOrderPropertyIndex значение AddPropertyInternal( SortOrderPropertyName, EDatasmithKeyValuePropertyType::Integer, TEXT("0") )
1002 Записывает в DimensionsPropertyIndex значение AddPropertyInternal( DimensionsPropertyName, EDatasmithKeyValuePropertyType::Vector, *FVector::ZeroVector.ToString() )
1003 Записывает в MaterialPropertyIndex значение AddPropertyInternal( MaterialPropertyName, EDatasmithKeyValuePropertyType::String, TEXT("") )
```

<a id="sym-1278422"></a>

## FDatasmithDecalActorElementImpl::GetDimensions

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1006 · function

```
FVector FDatasmithDecalActorElementImpl::GetDimensions() const
```

AST · строки 1006–1014

```
1008 Вызывает ensure(GetProperty( DimensionsPropertyIndex).IsValid() )
1010 Объявляет — FVector Dimensions;
1011 Вызывает Dimensions.InitFromString( GetProperty( DimensionsPropertyIndex )->GetValue() )
1013 Возвращает Dimensions
```

<a id="sym-1278423"></a>

## FDatasmithDecalActorElementImpl::SetDimensions

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1016 · function

```
void FDatasmithDecalActorElementImpl::SetDimensions(const FVector & InDimensions)
```

AST · строки 1016–1020

```
1018 Вызывает ensure( GetProperty( DimensionsPropertyIndex ).IsValid() )
1019 Вызывает GetProperty(DimensionsPropertyIndex)->SetValue( *InDimensions.ToString() )
```

<a id="sym-1278424"></a>

## FDatasmithDecalActorElementImpl::GetSortOrder

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1022 · function

```
int32 FDatasmithDecalActorElementImpl::GetSortOrder() const
```

AST · строки 1022–1026

```
1024 Вызывает ensure( GetProperty( SortOrderPropertyIndex ).IsValid() )
1025 Возвращает FCString::Atoi( GetProperty( SortOrderPropertyIndex )->GetValue() )
```

<a id="sym-1278425"></a>

## FDatasmithDecalActorElementImpl::SetSortOrder

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1028 · function

```
void FDatasmithDecalActorElementImpl::SetSortOrder(int32 InSortOrder)
```

AST · строки 1028–1032

```
1030 Вызывает ensure( GetProperty( SortOrderPropertyIndex ).IsValid() )
1031 Вызывает GetProperty( SortOrderPropertyIndex )->SetValue( *FString::FromInt( InSortOrder ) )
```

<a id="sym-1278426"></a>

## FDatasmithDecalActorElementImpl::GetDecalMaterialPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1034 · function

```
const TCHAR * FDatasmithDecalActorElementImpl::GetDecalMaterialPathName() const
```

AST · строки 1034–1038

```
1036 Вызывает ensure( GetProperty( MaterialPropertyIndex ).IsValid() )
1037 Возвращает GetProperty( MaterialPropertyIndex )->GetValue()
```

<a id="sym-1278427"></a>

## FDatasmithDecalActorElementImpl::SetDecalMaterialPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1040 · function

```
void FDatasmithDecalActorElementImpl::SetDecalMaterialPathName(const TCHAR * InMaterialPathName)
```

AST · строки 1040–1044

```
1042 Вызывает ensure( GetProperty( MaterialPropertyIndex ).IsValid() )
1043 Вызывает GetProperty( MaterialPropertyIndex )->SetValue( InMaterialPathName )
```

<a id="sym-1278428"></a>

## FDatasmithSceneImpl::FDatasmithSceneImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1046 · function

```
FDatasmithSceneImpl::FDatasmithSceneImpl(const TCHAR * InName)
```

AST · строки 1046–1071

```
1047 Инициализирует — : FDatasmithElementImpl(InName, EDatasmithElementType::Scene)
1049 Вызывает RegisterReferenceProxy(Actors, "Actors" )
1050 Вызывает RegisterReferenceProxy(Meshes, "Meshes" )
1051 Вызывает RegisterReferenceProxy(Materials, "Materials" )
1052 Вызывает RegisterReferenceProxy(Textures, "Textures" )
1053 Вызывает RegisterReferenceProxy(MetaData, "MetaData" )
1054 Вызывает RegisterReferenceProxy(LevelSequences, "LevelSequences" )
1055 Вызывает RegisterReferenceProxy(LevelVariantSets, "LevelVariantSets" )
1056 Вызывает RegisterReferenceProxy(PostProcess, "PostProcess" )
1058 Вызывает Store.RegisterParameter(Hostname, "Hostname" )
1059 Вызывает Store.RegisterParameter(ExporterVersion, "ExporterVersion" )
1060 Вызывает Store.RegisterParameter(ExporterSDKVersion, "ExporterSDKVersion" )
1061 Вызывает Store.RegisterParameter(ResourcePath, "ResourcePath" )
1062 Вызывает Store.RegisterParameter(Vendor, "Vendor" )
1063 Вызывает Store.RegisterParameter(ProductName, "ProductName" )
1064 Вызывает Store.RegisterParameter(ProductVersion, "ProductVersion" )
1065 Вызывает Store.RegisterParameter(UserID, "UserID" )
1066 Вызывает Store.RegisterParameter(UserOS, "UserOS" )
1067 Вызывает Store.RegisterParameter(Geolocation, "Geolocation" )
1068 Вызывает Store.RegisterParameter(ExportDuration, "ExportDuration" )
1069 Вызывает Store.RegisterParameter(bUseSky, "bUseSky" )
1070 Вызывает FDatasmithSceneImpl::Reset()
```

<a id="sym-1278429"></a>

## FDatasmithSceneImpl::Reset

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1073 · function

```
void FDatasmithSceneImpl::Reset()
```

AST · строки 1073–1099

```
1075 Вызывает Actors.Empty()
1076 Вызывает Meshes.Empty()
1077 Вызывает Materials.Empty()
1078 Вызывает Textures.Empty()
1079 Вызывает MetaData.Empty()
1080 Вызывает LevelSequences.Empty()
1081 Вызывает LevelVariantSets.Empty()
1082 Вызывает PostProcess.Inner.Reset()
1083 Вызывает ElementToMetaDataMap.Empty()
1085 Записывает в Hostname значение TEXT("")
1086 Записывает в ExporterVersion значение FDatasmithUtils::GetDatasmithFormatVersionAsString()
1087 Записывает в ExporterSDKVersion значение FDatasmithUtils::GetEnterpriseVersionAsString()
1088 Записывает в Vendor значение TEXT("")
1089 Записывает в ProductName значение TEXT("")
1090 Записывает в ProductVersion значение TEXT("")
1091 Записывает в UserID значение TEXT("")
1092 Записывает в UserOS значение TEXT("")
1093 Записывает в Geolocation значение FVector(TNumericLimits<double>::Max(), TNumericLimits<double>::Max(), TNumericLimits<double>::Max())
1094 Записывает в ResourcePath значение TEXT("")
1096 Записывает в ExportDuration значение 0
1098 Записывает в bUseSky значение false
```

<a id="sym-1278430"></a>

## FDatasmithSceneImpl::GetHost

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1101 · function

```
const TCHAR * FDatasmithSceneImpl::GetHost() const
```

AST · строки 1101–1104

```
1103 Возвращает *Hostname.Get()
```

<a id="sym-1278431"></a>

## FDatasmithSceneImpl::SetHost

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1106 · function

```
void FDatasmithSceneImpl::SetHost(const TCHAR * InHostname)
```

Выполняет присваивание Hostname из InHostname. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1106–1109

```
1108 Записывает в Hostname значение InHostname
```

<a id="sym-1278432"></a>

## FDatasmithSceneImpl::GetMesh

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1112 · function

```
TSharedPtr<IDatasmithMeshElement> FDatasmithSceneImpl::GetMesh(int32 InIndex)
```

AST · строки 1112–1122

```
1114 Если ( Meshes.IsValidIndex( InIndex ) )
1116   Возвращает Meshes[InIndex]
1118 Иначе
1120   Возвращает TSharedPtr< IDatasmithMeshElement >()
```

<a id="sym-1278433"></a>

## FDatasmithSceneImpl::GetMesh

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1124 · function

```
const TSharedPtr<IDatasmithMeshElement> & FDatasmithSceneImpl::GetMesh(int32 InIndex) const
```

Границы Ctags · строки 1124–1135

```
1126 Если ( Meshes.IsValidIndex( InIndex ) )
1128   Возвращает Meshes[InIndex]
1130 Иначе
1132   Объявляет — static const TSharedPtr< IDatasmithMeshElement > InvalidMeshElement;
1133   Возвращает InvalidMeshElement
```

<a id="sym-1278434"></a>

## FDatasmithSceneImpl::RemoveMeshAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1137 · function

```
void FDatasmithSceneImpl::RemoveMeshAt(int32 InIndex)
```

AST · строки 1137–1143

```
1139 Если (Meshes.IsValidIndex(InIndex))
1141   Вызывает Meshes.RemoveAt(InIndex)
```

<a id="sym-1278435"></a>

## FDatasmithSceneImpl::AddCloth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1146 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS void FDatasmithSceneImpl::AddCloth(const TSharedPtr<IDatasmithClothElement> & InElement)
```

Передаёт управление Clothes.Add с аргументами InElement. Сам вызов записан как отдельная инструкция.

AST · строки 1146–1149

```
1148 Вызывает Clothes.Add(InElement)
```

<a id="sym-1278436"></a>

## FDatasmithSceneImpl::GetClothesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1151 · function

```
int32 FDatasmithSceneImpl::GetClothesCount() const
```

Возвращает результат Clothes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1151–1154

```
1153 Возвращает Clothes.Num()
```

<a id="sym-1278437"></a>

## FDatasmithSceneImpl::GetCloth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1156 · function

```
TSharedPtr<IDatasmithClothElement> FDatasmithSceneImpl::GetCloth(int32 InIndex)
```

AST · строки 1156–1163

```
1158 Если ( Clothes.IsValidIndex( InIndex ) )
1160   Возвращает Clothes[InIndex]
1162 Возвращает {}
```

<a id="sym-1278438"></a>

## FDatasmithSceneImpl::GetCloth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1165 · function

```
const TSharedPtr<IDatasmithClothElement> & FDatasmithSceneImpl::GetCloth(int32 InIndex) const
```

Границы Ctags · строки 1165–1173

```
1167 Если ( Clothes.IsValidIndex( InIndex ) )
1169   Возвращает Clothes[InIndex]
1171 Объявляет — static TSharedPtr< IDatasmithClothElement > NullCloth;
1172 Возвращает NullCloth
```

<a id="sym-1278439"></a>

## FDatasmithSceneImpl::RemoveCloth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1175 · function

```
void FDatasmithSceneImpl::RemoveCloth(const TSharedPtr<IDatasmithClothElement> & InElement)
```

Передаёт управление Clothes.Remove с аргументами InElement. Сам вызов записан как отдельная инструкция.

AST · строки 1175–1178

```
1177 Вызывает Clothes.Remove(InElement)
```

<a id="sym-1278440"></a>

## FDatasmithSceneImpl::RemoveClothAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1180 · function

```
void FDatasmithSceneImpl::RemoveClothAt(int32 InIndex)
```

AST · строки 1180–1186

```
1182 Если (Clothes.IsValidIndex(InIndex))
1184   Вызывает Clothes.RemoveAt(InIndex)
```

<a id="sym-1278441"></a>

## FDatasmithSceneImpl::EmptyClothes

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1188 · function

```
void FDatasmithSceneImpl::EmptyClothes()
```

Передаёт управление Clothes.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1188–1191

```
1190 Вызывает Clothes.Empty()
```

<a id="sym-1278442"></a>

## FDatasmithSceneImpl::GetMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1196 · function

```
TSharedPtr<IDatasmithMetaDataElement> FDatasmithSceneImpl::GetMetaData(int32 InIndex)
```

AST · строки 1196–1206

```
1198 Если ( MetaData.IsValidIndex( InIndex ) )
1200   Возвращает MetaData[ InIndex ]
1202 Иначе
1204   Возвращает TSharedPtr< IDatasmithMetaDataElement >()
```

<a id="sym-1278443"></a>

## FDatasmithSceneImpl::GetMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1208 · function

```
const TSharedPtr<IDatasmithMetaDataElement> & FDatasmithSceneImpl::GetMetaData(int32 InIndex) const
```

Границы Ctags · строки 1208–1218

```
1210 Если ( MetaData.IsValidIndex( InIndex ) )
1212   Возвращает MetaData[ InIndex ]
1214 Иначе
1216   Возвращает InvalidMetaData
```

<a id="sym-1278444"></a>

## FDatasmithSceneImpl::GetMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1220 · function

```
TSharedPtr<IDatasmithMetaDataElement> FDatasmithSceneImpl::GetMetaData(const TSharedPtr<IDatasmithElement> & Element)
```

AST · строки 1220–1230

```
1222 Если (TSharedPtr< IDatasmithMetaDataElement >* MetaDataElement = GetElementToMetaDataCache().Find(Element))
1224   Возвращает *MetaDataElement
1226 Иначе
1228   Возвращает TSharedPtr< IDatasmithMetaDataElement >()
```

<a id="sym-1278445"></a>

## FDatasmithSceneImpl::GetMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1232 · function

```
const TSharedPtr<IDatasmithMetaDataElement> & FDatasmithSceneImpl::GetMetaData(const TSharedPtr<IDatasmithElement> & Element) const
```

Границы Ctags · строки 1232–1242

```
1234 Если (const TSharedPtr< IDatasmithMetaDataElement >* MetaDataElement = GetElementToMetaDataCache().Find(Element))
1236   Возвращает *MetaDataElement
1238 Иначе
1240   Возвращает InvalidMetaData
```

<a id="sym-1278446"></a>

## FDatasmithSceneImpl::RemoveMetaData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1244 · function

```
void FDatasmithSceneImpl::RemoveMetaData(const TSharedPtr<IDatasmithMetaDataElement> & Element)
```

AST · строки 1244–1251

```
1246 Если ( Element )
1248   Вызывает GetElementToMetaDataCache().Remove( Element->GetAssociatedElement() )
1249   Вызывает MetaData.Remove( Element )
```

<a id="sym-1278447"></a>

## FDatasmithSceneImpl::RemoveMetaDataAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1253 · function

```
void FDatasmithSceneImpl::RemoveMetaDataAt(int32 InIndex)
```

AST · строки 1253–1256

```
1255 Вызывает RemoveMetaData(GetMetaData(InIndex))
```

<a id="sym-1278448"></a>

## FDatasmithSceneImpl::GetElementToMetaDataCache

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1258 · function

```
TMap<TSharedPtr<IDatasmithElement>,TSharedPtr<IDatasmithMetaDataElement>> & FDatasmithSceneImpl::GetElementToMetaDataCache() const
```

Границы Ctags · строки 1258–1269

```
1260 Если (ElementToMetaDataMap.Num() == 0)
1262   Перебор — for (const TSharedPtr<IDatasmithMetaDataElement>& MetaDataElement : MetaData.View())
1264     Вызывает ElementToMetaDataMap.Add(MetaDataElement->GetAssociatedElement(), MetaDataElement)
1268 Возвращает ElementToMetaDataMap
```

<a id="sym-1278449"></a>

## FDatasmithSceneImpl::GetLevelSequence

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1271 · function

```
TSharedPtr<IDatasmithLevelSequenceElement> FDatasmithSceneImpl::GetLevelSequence(int32 InIndex)
```

AST · строки 1271–1274

```
1273 Возвращает LevelSequences.IsValidIndex(InIndex) ? LevelSequences[InIndex] : nullptr
```

<a id="sym-1278450"></a>

## FDatasmithSceneImpl::GetLevelSequence

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1276 · function

```
const TSharedPtr<IDatasmithLevelSequenceElement> & FDatasmithSceneImpl::GetLevelSequence(int32 InIndex) const
```

Границы Ctags · строки 1276–1280

```
1278 Объявляет — static TSharedPtr<IDatasmithLevelSequenceElement> InvalidLevelSequence;
1279 Возвращает LevelSequences.IsValidIndex(InIndex) ? LevelSequences[InIndex] : InvalidLevelSequence
```

<a id="sym-1278451"></a>

## FDatasmithSceneImpl::RemoveLevelSequenceAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1282 · function

```
void FDatasmithSceneImpl::RemoveLevelSequenceAt(int32 InIndex)
```

AST · строки 1282–1288

```
1284 Если (LevelSequences.IsValidIndex(InIndex))
1286   Вызывает LevelSequences.RemoveAt(InIndex)
```

<a id="sym-1278452"></a>

## FDatasmithSceneImpl::GetLevelVariantSets

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1290 · function

```
TSharedPtr<IDatasmithLevelVariantSetsElement> FDatasmithSceneImpl::GetLevelVariantSets(int32 InIndex)
```

AST · строки 1290–1293

```
1292 Возвращает LevelVariantSets.IsValidIndex(InIndex) ? LevelVariantSets[InIndex] : nullptr
```

<a id="sym-1278453"></a>

## FDatasmithSceneImpl::GetLevelVariantSets

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1295 · function

```
const TSharedPtr<IDatasmithLevelVariantSetsElement> & FDatasmithSceneImpl::GetLevelVariantSets(int32 InIndex) const
```

Границы Ctags · строки 1295–1299

```
1297 Объявляет — static TSharedPtr<IDatasmithLevelVariantSetsElement> InvalidLevelVariantSets;
1298 Возвращает LevelVariantSets.IsValidIndex(InIndex) ? LevelVariantSets[InIndex] : InvalidLevelVariantSets
```

<a id="sym-1278454"></a>

## FDatasmithSceneImpl::RemoveLevelVariantSetsAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1301 · function

```
void FDatasmithSceneImpl::RemoveLevelVariantSetsAt(int32 InIndex)
```

AST · строки 1301–1307

```
1303 Если (LevelVariantSets.IsValidIndex(InIndex))
1305   Вызывает LevelVariantSets.RemoveAt(InIndex)
```

<a id="sym-1278455"></a>

## DatasmithSceneImplInternal::RemoveActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1312 · function

```
void DatasmithSceneImplInternal::RemoveActor(FDatasmithSceneImpl * SceneImpl,ContainerType & ActorContainer,SharedPtrElementType & InActor,EDatasmithActorRemovalRule RemoveRule)
```

AST · строки 1312–1365

```
1314 Объявляет — FDatasmithSceneUtils::TActorHierarchy FoundHierarchy;
1315 Объявляет — bool bFound = FDatasmithSceneUtils::FindActorHierarchy(SceneImpl, InActor, FoundHierarchy);
1316 Если (bFound)
1320   Если (FoundHierarchy.Num() == 1)
1323     Если (RemoveRule == EDatasmithActorRemovalRule::KeepChildrenAndKeepRelativeTransform)
1325       Цикл — for (int32 ChildIndex = InActor->GetChildrenCount() - 1; ChildIndex >= 0; --ChildIndex)
1327         Объявляет — const TSharedPtr< IDatasmithActorElement > Child = InActor->GetChild(ChildIndex);
1328         Если (!Child->IsAComponent())
1330           Вызывает InActor->RemoveChild(Child)
1331           Вызывает SceneImpl->AddActor(Child)
1335     Иначе
1337       Вызывает check(RemoveRule == EDatasmithActorRemovalRule::RemoveChildren)
1340     Вызывает ActorContainer.Remove(InActor)
1342   Иначе
1345     Если (RemoveRule == EDatasmithActorRemovalRule::KeepChildrenAndKeepRelativeTransform)
1347       Цикл — for (int32 ChildIndex = InActor->GetChildrenCount() - 1; ChildIndex >= 0; --ChildIndex)
1349         Объявляет — const TSharedPtr< IDatasmithActorElement > Child = InActor->GetChild(ChildIndex);
1350         Если (!Child->IsAComponent())
1352           Вызывает InActor->RemoveChild(Child)
1353           Вызывает FoundHierarchy.Last()->AddChild(Child)
1357     Иначе
1359       Вызывает check(RemoveRule == EDatasmithActorRemovalRule::RemoveChildren)
1362     Вызывает FoundHierarchy.Last()->RemoveChild(InActor)
```

<a id="sym-1278456"></a>

## FDatasmithSceneImpl::GetActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1368 · function

```
TSharedPtr<IDatasmithActorElement> FDatasmithSceneImpl::GetActor(int32 InIndex)
```

AST · строки 1368–1371

```
1370 Возвращает Actors.IsValidIndex(InIndex) ? Actors[InIndex] : nullptr
```

<a id="sym-1278457"></a>

## FDatasmithSceneImpl::GetActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1373 · function

```
const TSharedPtr<IDatasmithActorElement> & FDatasmithSceneImpl::GetActor(int32 InIndex) const
```

Границы Ctags · строки 1373–1377

```
1375 Объявляет — static TSharedPtr<IDatasmithActorElement> InvalidActor;
1376 Возвращает Actors.IsValidIndex(InIndex) ? Actors[InIndex] : InvalidActor
```

<a id="sym-1278458"></a>

## FDatasmithSceneImpl::RemoveActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1379 · function

```
void FDatasmithSceneImpl::RemoveActor(const TSharedPtr<IDatasmithActorElement> & InActor,EDatasmithActorRemovalRule RemoveRule)
```

Передаёт управление DatasmithSceneImplInternal::RemoveActor с аргументами this, Actors, InActor, RemoveRule. Сам вызов записан как отдельная инструкция.

AST · строки 1379–1382

```
1381 Вызывает DatasmithSceneImplInternal::RemoveActor(this, Actors, InActor, RemoveRule)
```

<a id="sym-1278459"></a>

## FDatasmithSceneImpl::RemoveActorAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1384 · function

```
void FDatasmithSceneImpl::RemoveActorAt(int32 InIndex,EDatasmithActorRemovalRule RemoveRule)
```

AST · строки 1384–1390

```
1386 Если (Actors.IsValidIndex(InIndex))
1388   Вызывает RemoveActor(Actors[InIndex], RemoveRule)
```

<a id="sym-1278460"></a>

## FDatasmithSceneImpl::GetMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1392 · function

```
TSharedPtr<IDatasmithBaseMaterialElement> FDatasmithSceneImpl::GetMaterial(int32 InIndex)
```

AST · строки 1392–1395

```
1394 Возвращает Materials.IsValidIndex(InIndex) ? Materials[InIndex] : nullptr
```

<a id="sym-1278461"></a>

## FDatasmithSceneImpl::GetMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1397 · function

```
const TSharedPtr<IDatasmithBaseMaterialElement> & FDatasmithSceneImpl::GetMaterial(int32 InIndex) const
```

Границы Ctags · строки 1397–1401

```
1399 Объявляет — static TSharedPtr<IDatasmithBaseMaterialElement> InvalidBaseMaterial;
1400 Возвращает Materials.IsValidIndex(InIndex) ? Materials[InIndex] : InvalidBaseMaterial
```

<a id="sym-1278462"></a>

## FDatasmithSceneImpl::RemoveMaterialAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1403 · function

```
void FDatasmithSceneImpl::RemoveMaterialAt(int32 InIndex)
```

AST · строки 1403–1409

```
1405 Если (Materials.IsValidIndex(InIndex))
1407   Вызывает Materials.RemoveAt(InIndex)
```

<a id="sym-1278463"></a>

## FDatasmithSceneImpl::GetTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1411 · function

```
TSharedPtr<IDatasmithTextureElement> FDatasmithSceneImpl::GetTexture(int32 InIndex)
```

AST · строки 1411–1414

```
1413 Возвращает Textures.IsValidIndex(InIndex) ? Textures[InIndex] : nullptr
```

<a id="sym-1278464"></a>

## FDatasmithSceneImpl::GetTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1416 · function

```
const TSharedPtr<IDatasmithTextureElement> & FDatasmithSceneImpl::GetTexture(int32 InIndex) const
```

Границы Ctags · строки 1416–1420

```
1418 Объявляет — static TSharedPtr<IDatasmithTextureElement> InvalidTexture;
1419 Возвращает Textures.IsValidIndex(InIndex) ? Textures[InIndex] : InvalidTexture
```

<a id="sym-1278465"></a>

## FDatasmithSceneImpl::RemoveTextureAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1422 · function

```
void FDatasmithSceneImpl::RemoveTextureAt(int32 InIndex)
```

AST · строки 1422–1428

```
1424 Если (Textures.IsValidIndex(InIndex))
1426   Вызывает Textures.RemoveAt(InIndex)
```

<a id="sym-1278466"></a>

## DatasmithSceneImplInternal::AttachActorToSceneRoot

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1432 · function

```
void DatasmithSceneImplInternal::AttachActorToSceneRoot(FDatasmithSceneImpl * SceneImpl,const TSharedPtr<IDatasmithActorElement> & Child,EDatasmithActorAttachmentRule AttachmentRule,const FDatasmithSceneUtils::TActorHierarchy & FoundChildHierarchy)
```

AST · строки 1432–1454

```
1435 Если (FoundChildHierarchy.Num() != 0)
1437   Если ( AttachmentRule == EDatasmithActorAttachmentRule::KeepRelativeTransform )
1439     Объявляет — TSharedPtr< IDatasmithActorElement > DirectParent = FoundChildHierarchy.Last();
1441     Объявляет — FTransform ChildWorldTransform( Child->GetRotation(), Child->GetTranslation(), Child->GetScale() );
1442     Объявляет — FTransform ParentWorldTransform( DirectParent->GetRotation(), DirectParent->GetTranslation(), DirectParent->GetScale() );
1444     Объявляет — FTransform ChildRelativeTransform = ChildWorldTransform.GetRelativeTransform( ParentWorldTransform );
1446     Вызывает Child->SetRotation( ChildRelativeTransform.GetRotation() )
1447     Вызывает Child->SetTranslation( ChildRelativeTransform.GetTranslation() )
1448     Вызывает Child->SetScale( ChildRelativeTransform.GetScale3D() )
1451   Вызывает FoundChildHierarchy.Last()->RemoveChild(Child)
1452   Вызывает SceneImpl->AddActor(Child)
```

<a id="sym-1278467"></a>

## FDatasmithSceneImpl::AttachActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1457 · function

```
void FDatasmithSceneImpl::AttachActor(const TSharedPtr<IDatasmithActorElement> & NewParent,const TSharedPtr<IDatasmithActorElement> & Child,EDatasmithActorAttachmentRule AttachmentRule)
```

AST · строки 1457–1508

```
1459 Объявляет — FDatasmithSceneUtils::TActorHierarchy FoundParentHierarchy;
1460 Объявляет — bool bNewParentFound = FDatasmithSceneUtils::FindActorHierarchy(this, NewParent, FoundParentHierarchy);
1461 Объявляет — FDatasmithSceneUtils::TActorHierarchy FoundChildHierarchy;
1462 Объявляет — bool bChildFound = FDatasmithSceneUtils::FindActorHierarchy(this, Child, FoundChildHierarchy);
1464 Если (!bNewParentFound)
1466   Если (bChildFound)
1469     Вызывает DatasmithSceneImplInternal::AttachActorToSceneRoot(this, Child, AttachmentRule, FoundChildHierarchy)
1471   Завершает вызов без значения
1474 Если (!bChildFound)
1477   Завершает вызов без значения
1480 Если (AttachmentRule == EDatasmithActorAttachmentRule::KeepRelativeTransform)
1483   Если ( FoundChildHierarchy.Num() > 0 )
1485     Объявляет — TSharedPtr< IDatasmithActorElement > DirectParent = FoundChildHierarchy.Last();
1487     Объявляет — FTransform ChildWorldTransform( Child->GetRotation(), Child->GetTranslation(), Child->GetScale() );
1488     Объявляет — FTransform ParentWorldTransform( DirectParent->GetRotation(), DirectParent->GetTranslation(), DirectParent->GetScale() );
1490     Объявляет — FTransform ChildRelativeTransform = ChildWorldTransform.GetRelativeTransform( ParentWorldTransform );
1490     Операция — ;
1492     Вызывает Child->SetRotation( ChildRelativeTransform.GetRotation() )
1493     Вызывает Child->SetTranslation( ChildRelativeTransform.GetTranslation() )
1494     Вызывает Child->SetScale( ChildRelativeTransform.GetScale3D() )
1498 Если (FoundChildHierarchy.Num() == 0)
1500   Вызывает RemoveActor(Child, EDatasmithActorRemovalRule::RemoveChildren)
1502 Иначе
1504   Вызывает FoundChildHierarchy.Last()->RemoveChild(Child)
1507 Вызывает NewParent->AddChild(Child, AttachmentRule)
```

<a id="sym-1278468"></a>

## FDatasmithSceneImpl::AttachActorToSceneRoot

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1510 · function

```
void FDatasmithSceneImpl::AttachActorToSceneRoot(const TSharedPtr<IDatasmithActorElement> & Child,EDatasmithActorAttachmentRule AttachmentRule)
```

AST · строки 1510–1519

```
1512 Объявляет — FDatasmithSceneUtils::TActorHierarchy FoundChildHierarchy;
1513 Объявляет — bool bChildFound = FDatasmithSceneUtils::FindActorHierarchy(this, Child, FoundChildHierarchy);
1515 Если (bChildFound)
1517   Вызывает DatasmithSceneImplInternal::AttachActorToSceneRoot(this, Child, AttachmentRule, FoundChildHierarchy)
```

<a id="sym-1278469"></a>

## FDatasmithClothActorElementImpl::FDatasmithClothActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.cpp, строка 1521 · function

```
FDatasmithClothActorElementImpl::FDatasmithClothActorElementImpl(const TCHAR * InName)
```

AST · строки 1521–1527

```
1523 Инициализирует — : FDatasmithActorElementImpl<IDatasmithClothActorElement>(InName, EDatasmithElementType::ClothActor)
1526 Вызывает Store.RegisterParameter(Cloth, "Cloth")
```

<a id="sym-1278470"></a>

## FDatasmithElementImpl::FDatasmithElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 27 · prototype

```
FDatasmithElementImpl::FDatasmithElementImpl(const TCHAR * InName,EDatasmithElementType InType,uint64 InSubType=0)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278484)

<a id="sym-1278471"></a>

## FDatasmithElementImpl::~FDatasmithElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 28 · function

```
FDatasmithElementImpl::~FDatasmithElementImpl()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1278472"></a>

## FDatasmithElementImpl::IsA

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 30 · function

```
bool FDatasmithElementImpl::IsA(EDatasmithElementType InType) const
```

AST · строки 30–30

```
30 Возвращает EnumHasAnyFlags( GetElementType(), InType)
```

<a id="sym-1278473"></a>

## FDatasmithElementImpl::GetName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 32 · function

```
const TCHAR * FDatasmithElementImpl::GetName() const
```

AST · строки 32–32

```
32 Возвращает *Name.Get()
```

<a id="sym-1278474"></a>

## FDatasmithElementImpl::SetName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 33 · function

```
void FDatasmithElementImpl::SetName(const TCHAR * InName)
```

AST · строки 33–33

```
33 Записывает в Name значение FDatasmithUtils::SanitizeObjectName(InName)
```

<a id="sym-1278475"></a>

## FDatasmithElementImpl::GetLabel

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 35 · function

```
const TCHAR * FDatasmithElementImpl::GetLabel() const
```

AST · строки 35–35

```
35 Объявляет — const FString& Tmp = Label.Get();
35 Возвращает Tmp.IsEmpty() ? GetName() : *Tmp
```

<a id="sym-1278476"></a>

## FDatasmithElementImpl::SetLabel

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 36 · function

```
void FDatasmithElementImpl::SetLabel(const TCHAR * InLabel)
```

AST · строки 36–36

```
36 Записывает в Label значение FDatasmithUtils::SanitizeObjectName(InLabel)
```

<a id="sym-1278477"></a>

## FDatasmithElementImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 38 · function

```
FMD5Hash FDatasmithElementImpl::CalculateElementHash(bool)
```

AST · строки 38–38

```
38 Возвращает ElementHash
```

<a id="sym-1278478"></a>

## FDatasmithElementImpl::MakeSharedState

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 41 · function

```
TSharedPtr<DirectLink::FSceneGraphSharedState> FDatasmithElementImpl::MakeSharedState() const
```

AST · строки 41–41

```
41 Возвращает MakeShared<FDatasmithSceneGraphSharedState>()
```

<a id="sym-1278479"></a>

## FDatasmithElementImpl::GetStore

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 42 · function

```
const DirectLink::FParameterStore & FDatasmithElementImpl::GetStore() const
```

Границы Ctags · строки 42–42

```
42 Возвращает Store
```

<a id="sym-1278480"></a>

## FDatasmithElementImpl::GetStore

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 43 · function

```
DirectLink::FParameterStore & FDatasmithElementImpl::GetStore()
```

Границы Ctags · строки 43–43

```
43 Возвращает Store
```

<a id="sym-1278481"></a>

## FDatasmithElementImpl::IsSubTypeInternal

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 46 · function

```
bool FDatasmithElementImpl::IsSubTypeInternal(uint64 InSubType) const
```

AST · строки 46–46

```
46 Возвращает ( InSubType & GetSubType() ) != 0
```

<a id="sym-1278482"></a>

## FDatasmithElementImpl::GetElementType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 47 · function

```
EDatasmithElementType FDatasmithElementImpl::GetElementType() const
```

Возвращает результат Type.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает Type.Get()
```

<a id="sym-1278483"></a>

## FDatasmithElementImpl::GetSubType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 48 · function

```
uint64 FDatasmithElementImpl::GetSubType() const
```

Возвращает результат Subtype.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает Subtype.Get()
```

<a id="sym-1278484"></a>

## FDatasmithElementImpl::FDatasmithElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 62 · function

```
FDatasmithElementImpl::FDatasmithElementImpl(const TCHAR * InName,EDatasmithElementType InType,uint64 InSubType)
```

AST · строки 62–71

```
63 Инициализирует — : Type(InType) , Subtype(InSubType)
66 Вызывает FDatasmithElementImpl< InterfaceType >::SetName(InName)
67 Вызывает Store.RegisterParameter(Type, "Type")
68 Вызывает Store.RegisterParameter(Subtype, "Subtype")
69 Вызывает Store.RegisterParameter(Name, "Name")
70 Вызывает Store.RegisterParameter(Label, "Label")
```

<a id="sym-1278485"></a>

## FDatasmithKeyValuePropertyImpl::FDatasmithKeyValuePropertyImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 76 · prototype

```
FDatasmithKeyValuePropertyImpl::FDatasmithKeyValuePropertyImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278315)

<a id="sym-1278486"></a>

## FDatasmithKeyValuePropertyImpl::SetName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 77 · function

```
void FDatasmithKeyValuePropertyImpl::SetName(const TCHAR * InName)
```

Выполняет присваивание Name из InName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 77–77

```
77 Записывает в Name значение InName
```

<a id="sym-1278487"></a>

## FDatasmithKeyValuePropertyImpl::GetPropertyType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 79 · function

```
EDatasmithKeyValuePropertyType FDatasmithKeyValuePropertyImpl::GetPropertyType() const
```

AST · строки 79–79

```
79 Возвращает PropertyType
```

<a id="sym-1278488"></a>

## FDatasmithKeyValuePropertyImpl::SetPropertyType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 80 · prototype

```
void FDatasmithKeyValuePropertyImpl::SetPropertyType(EDatasmithKeyValuePropertyType InType)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278316)

<a id="sym-1278489"></a>

## FDatasmithKeyValuePropertyImpl::GetValue

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 82 · function

```
const TCHAR * FDatasmithKeyValuePropertyImpl::GetValue() const
```

AST · строки 82–82

```
82 Возвращает *Value.Get()
```

<a id="sym-1278490"></a>

## FDatasmithKeyValuePropertyImpl::SetValue

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 83 · prototype

```
void FDatasmithKeyValuePropertyImpl::SetValue(const TCHAR * InValue)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278317)

<a id="sym-1278491"></a>

## FDatasmithKeyValuePropertyImpl::FormatValue

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 88 · prototype

```
void FDatasmithKeyValuePropertyImpl::FormatValue()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278318)

<a id="sym-1278492"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 102 · prototype

```
ENUM_CLASS_FLAGS(EActorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1278493"></a>

## FDatasmithActorElementImpl::FDatasmithActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 111 · prototype

```
FDatasmithActorElementImpl::FDatasmithActorElementImpl(const TCHAR * InName,EDatasmithElementType InType)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278529)

<a id="sym-1278494"></a>

## FDatasmithActorElementImpl::GetTranslation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 113 · function

```
FVector FDatasmithActorElementImpl::GetTranslation() const
```

Возвращает результат Translation.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает Translation.Get()
```

<a id="sym-1278495"></a>

## FDatasmithActorElementImpl::SetTranslation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 114 · function

```
void FDatasmithActorElementImpl::SetTranslation(double InX,double InY,double InZ,bool bKeepChildrenRelative)
```

AST · строки 114–114

```
114 Вызывает SetTranslation( FVector( InX, InY, InZ ), bKeepChildrenRelative )
```

<a id="sym-1278496"></a>

## FDatasmithActorElementImpl::SetTranslation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 115 · function

```
void FDatasmithActorElementImpl::SetTranslation(const FVector & Value,bool bKeepChildrenRelative)
```

AST · строки 115–126

```
117 Если (bKeepChildrenRelative)
119   Вызывает ConvertChildsToRelative()
121 Вызывает SetInternalTranslation(Value)
122 Если (bKeepChildrenRelative)
124   Вызывает ConvertChildsToWorld()
```

<a id="sym-1278497"></a>

## FDatasmithActorElementImpl::GetScale

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 128 · function

```
FVector FDatasmithActorElementImpl::GetScale() const
```

Возвращает результат Scale.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 128–128

```
128 Возвращает Scale.Get()
```

<a id="sym-1278498"></a>

## FDatasmithActorElementImpl::SetScale

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 129 · function

```
void FDatasmithActorElementImpl::SetScale(double InX,double InY,double InZ,bool bKeepChildrenRelative)
```

AST · строки 129–129

```
129 Вызывает SetScale( FVector( InX, InY, InZ ), bKeepChildrenRelative )
```

<a id="sym-1278499"></a>

## FDatasmithActorElementImpl::SetScale

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 130 · function

```
void FDatasmithActorElementImpl::SetScale(const FVector & Value,bool bKeepChildrenRelative)
```

AST · строки 130–141

```
132 Если (bKeepChildrenRelative)
134   Вызывает ConvertChildsToRelative()
136 Вызывает SetInternalScale(Value)
137 Если (bKeepChildrenRelative)
139   Вызывает ConvertChildsToWorld()
```

<a id="sym-1278500"></a>

## FDatasmithActorElementImpl::GetRotation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 143 · function

```
FQuat FDatasmithActorElementImpl::GetRotation() const
```

AST · строки 143–143

```
143 Возвращает Rotation
```

<a id="sym-1278501"></a>

## FDatasmithActorElementImpl::SetRotation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 144 · function

```
void FDatasmithActorElementImpl::SetRotation(double InX,double InY,double InZ,double InW,bool bKeepChildrenRelative)
```

AST · строки 144–144

```
144 Вызывает SetRotation( FQuat( InX, InY, InZ, InW ), bKeepChildrenRelative )
```

<a id="sym-1278502"></a>

## FDatasmithActorElementImpl::SetRotation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 145 · function

```
void FDatasmithActorElementImpl::SetRotation(const FQuat & Value,bool bKeepChildrenRelative)
```

AST · строки 145–156

```
147 Если (bKeepChildrenRelative)
149   Вызывает ConvertChildsToRelative()
151 Вызывает SetInternalRotation(Value)
152 Если (bKeepChildrenRelative)
154   Вызывает ConvertChildsToWorld()
```

<a id="sym-1278503"></a>

## FDatasmithActorElementImpl::GetRelativeTransform

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 158 · prototype

```
FTransform FDatasmithActorElementImpl::GetRelativeTransform() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278530)

<a id="sym-1278504"></a>

## FDatasmithActorElementImpl::GetLayer

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 160 · function

```
const TCHAR * FDatasmithActorElementImpl::GetLayer() const
```

AST · строки 160–160

```
160 Возвращает *(FString&)Layer
```

<a id="sym-1278505"></a>

## FDatasmithActorElementImpl::SetLayer

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 161 · function

```
void FDatasmithActorElementImpl::SetLayer(const TCHAR * InLayer)
```

Выполняет присваивание Layer из InLayer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 161–161

```
161 Записывает в Layer значение InLayer
```

<a id="sym-1278506"></a>

## FDatasmithActorElementImpl::AddTag

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 163 · function

```
void FDatasmithActorElementImpl::AddTag(const TCHAR * InTag)
```

AST · строки 163–163

```
163 Вызывает Tags.Get().Add(InTag)
```

<a id="sym-1278507"></a>

## FDatasmithActorElementImpl::ResetTags

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 164 · function

```
void FDatasmithActorElementImpl::ResetTags()
```

AST · строки 164–164

```
164 Вызывает Tags.Get().Reset()
```

<a id="sym-1278508"></a>

## FDatasmithActorElementImpl::GetTagsCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 165 · function

```
int32 FDatasmithActorElementImpl::GetTagsCount() const
```

AST · строки 165–165

```
165 Возвращает Tags.Get().Num()
```

<a id="sym-1278509"></a>

## FDatasmithActorElementImpl::GetTag

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 166 · function

```
const TCHAR * FDatasmithActorElementImpl::GetTag(int32 TagIndex) const
```

AST · строки 166–166

```
166 Возвращает Tags.Get().IsValidIndex(TagIndex) ? *Tags.Get()[TagIndex] : nullptr
```

<a id="sym-1278510"></a>

## FDatasmithActorElementImpl::AddChild

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 168 · prototype

```
void FDatasmithActorElementImpl::AddChild(const TSharedPtr<IDatasmithActorElement> & InChild,EDatasmithActorAttachmentRule AttachementRule=EDatasmithActorAttachmentRule::KeepWorldTransform)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278531)

<a id="sym-1278511"></a>

## FDatasmithActorElementImpl::GetChildrenCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 169 · function

```
int32 FDatasmithActorElementImpl::GetChildrenCount() const
```

Возвращает результат Children.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает Children.Num()
```

<a id="sym-1278512"></a>

## FDatasmithActorElementImpl::GetChild

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 175 · function

```
TSharedPtr<IDatasmithActorElement> FDatasmithActorElementImpl::GetChild(int32 InIndex)
```

AST · строки 175–178

```
177 Возвращает Children.IsValidIndex(InIndex) ? Children[InIndex] : NullActorPtr
```

<a id="sym-1278513"></a>

## FDatasmithActorElementImpl::GetChild

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 180 · function

```
const TSharedPtr<IDatasmithActorElement> & FDatasmithActorElementImpl::GetChild(int32 InIndex) const
```

Границы Ctags · строки 180–183

```
182 Возвращает Children.IsValidIndex(InIndex) ? Children[InIndex] : NullActorPtr
```

<a id="sym-1278514"></a>

## FDatasmithActorElementImpl::RemoveChild

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 185 · function

```
void FDatasmithActorElementImpl::RemoveChild(const TSharedPtr<IDatasmithActorElement> & InChild)
```

AST · строки 185–189

```
187 Вызывает Children.Edit().Remove(InChild)
188 Вызывает static_cast< FDatasmithActorElementImpl* >( InChild.Get() )->Parent.Edit().Reset()
```

<a id="sym-1278515"></a>

## FDatasmithActorElementImpl::GetParentActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 191 · function

```
const TSharedPtr<IDatasmithActorElement> & FDatasmithActorElementImpl::GetParentActor() const
```

Возвращает результат Parent.View без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 191–194

```
193 Возвращает Parent.View()
```

<a id="sym-1278516"></a>

## FDatasmithActorElementImpl::SetIsAComponent

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 196 · function

```
void FDatasmithActorElementImpl::SetIsAComponent(bool Value)
```

Передаёт управление UPDATE_BITFLAGS с аргументами Flags, Value, EActorFlags::IsAComponent. Сам вызов записан как отдельная инструкция.

AST · строки 196–196

```
196 Вызывает UPDATE_BITFLAGS(Flags, Value, EActorFlags::IsAComponent)
```

<a id="sym-1278517"></a>

## FDatasmithActorElementImpl::IsAComponent

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 197 · function

```
bool FDatasmithActorElementImpl::IsAComponent() const
```

AST · строки 197–197

```
197 Возвращает !!(Flags & EActorFlags::IsAComponent)
```

<a id="sym-1278518"></a>

## FDatasmithActorElementImpl::SetVisibility

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 199 · function

```
void FDatasmithActorElementImpl::SetVisibility(bool bInVisibility)
```

Передаёт управление UPDATE_BITFLAGS с аргументами Flags, bInVisibility, EActorFlags::IsVisible. Сам вызов записан как отдельная инструкция.

AST · строки 199–199

```
199 Вызывает UPDATE_BITFLAGS(Flags, bInVisibility, EActorFlags::IsVisible)
```

<a id="sym-1278519"></a>

## FDatasmithActorElementImpl::GetVisibility

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 200 · function

```
bool FDatasmithActorElementImpl::GetVisibility() const
```

AST · строки 200–200

```
200 Возвращает !!(Flags & EActorFlags::IsVisible)
```

<a id="sym-1278520"></a>

## FDatasmithActorElementImpl::SetCastShadow

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 202 · function

```
void FDatasmithActorElementImpl::SetCastShadow(bool bInCastShadow)
```

Выполняет присваивание bCastShadow из bInCastShadow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–202

```
202 Записывает в bCastShadow значение bInCastShadow
```

<a id="sym-1278521"></a>

## FDatasmithActorElementImpl::GetCastShadow

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 203 · function

```
bool FDatasmithActorElementImpl::GetCastShadow() const
```

AST · строки 203–203

```
203 Возвращает bCastShadow
```

<a id="sym-1278522"></a>

## FDatasmithActorElementImpl::SetMobility

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 205 · function

```
void FDatasmithActorElementImpl::SetMobility(EDatasmithActorMobilityType InMobility)
```

Выполняет присваивание Mobility из InMobility. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–205

```
205 Записывает в Mobility значение InMobility
```

<a id="sym-1278523"></a>

## FDatasmithActorElementImpl::GetMobility

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 206 · function

```
EDatasmithActorMobilityType FDatasmithActorElementImpl::GetMobility() const
```

AST · строки 206–206

```
206 Возвращает Mobility
```

<a id="sym-1278524"></a>

## FDatasmithActorElementImpl::ConvertChildsToRelative

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 210 · prototype

```
void FDatasmithActorElementImpl::ConvertChildsToRelative()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278532)

Комментарий исходника

```
Converts all children's transforms to relative
```

<a id="sym-1278525"></a>

## FDatasmithActorElementImpl::ConvertChildsToWorld

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 213 · prototype

```
void FDatasmithActorElementImpl::ConvertChildsToWorld()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278533)

Комментарий исходника

```
Converts all children's transforms to world
```

<a id="sym-1278526"></a>

## FDatasmithActorElementImpl::SetInternalRotation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 215 · function

```
void FDatasmithActorElementImpl::SetInternalRotation(const FQuat & Value)
```

Выполняет присваивание Rotation из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 215–215

```
215 Записывает в Rotation значение Value
```

<a id="sym-1278527"></a>

## FDatasmithActorElementImpl::SetInternalScale

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 216 · function

```
void FDatasmithActorElementImpl::SetInternalScale(const FVector & Value)
```

Выполняет присваивание Scale из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 216–216

```
216 Записывает в Scale значение Value
```

<a id="sym-1278528"></a>

## FDatasmithActorElementImpl::SetInternalTranslation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 217 · function

```
void FDatasmithActorElementImpl::SetInternalTranslation(const FVector & Value)
```

Выполняет присваивание Translation из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 217–217

```
217 Записывает в Translation значение Value
```

<a id="sym-1278529"></a>

## FDatasmithActorElementImpl::FDatasmithActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 242 · function

```
FDatasmithActorElementImpl::FDatasmithActorElementImpl(const TCHAR * InName,EDatasmithElementType ChildType)
```

AST · строки 242–262

```
243 Инициализирует — : FDatasmithElementImpl<T>(InName, EDatasmithElementType::Actor | ChildType) , Translation(FVector::ZeroVector) , Scale(FVector::OneVector) , Rotation(FQuat::Identity) , Flags(EActorFlags::IsVisible) , bCastShadow(true) , Mobility(EDatasmithActorMobilityType::Static)
251 Вызывает this->RegisterReferenceProxy(Children, "Children")
252 Вызывает this->RegisterReferenceProxy(Parent, "Parent" )
254 Вызывает Store.RegisterParameter(Translation, "Translation" )
255 Вызывает Store.RegisterParameter(Scale, "Scale" )
256 Вызывает Store.RegisterParameter(Rotation, "Rotation" )
257 Вызывает Store.RegisterParameter(Layer, "Layer" )
258 Вызывает Store.RegisterParameter(Tags, "Tags" )
259 Вызывает Store.RegisterParameter(Flags, "Flags" )
260 Вызывает Store.RegisterParameter(bCastShadow, "CastShadow" )
261 Вызывает Store.RegisterParameter(Mobility, "Mobility" )
```

<a id="sym-1278530"></a>

## FDatasmithActorElementImpl::GetRelativeTransform

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 265 · function

```
FTransform FDatasmithActorElementImpl::GetRelativeTransform() const
```

AST · строки 265–277

```
267 Объявляет — FTransform ActorTransform( GetRotation(), GetTranslation(), GetScale() );
269 Если ( Parent.Inner.IsValid() )
271   Объявляет — FTransform ParentTransform( Parent.Inner->GetRotation(), Parent.Inner->GetTranslation(), Parent.Inner->GetScale() );
273   Возвращает ActorTransform.GetRelativeTransform( ParentTransform )
276 Возвращает ActorTransform
```

<a id="sym-1278531"></a>

## FDatasmithActorElementImpl::AddChild

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 280 · function

```
void FDatasmithActorElementImpl::AddChild(const TSharedPtr<IDatasmithActorElement> & InChild,EDatasmithActorAttachmentRule AttachementRule)
```

AST · строки 280–296

```
282 Если ( AttachementRule == EDatasmithActorAttachmentRule::KeepRelativeTransform )
284   Объявляет — FTransform RelativeTransform( InChild->GetRotation(), InChild->GetTranslation(), InChild->GetScale() );
285   Объявляет — FTransform ParentTransform( GetRotation(), GetTranslation(), GetScale() );
287   Объявляет — FTransform WorldTransform = RelativeTransform * ParentTransform;
289   Вызывает InChild->SetRotation( WorldTransform.GetRotation() )
290   Вызывает InChild->SetTranslation( WorldTransform.GetTranslation() )
291   Вызывает InChild->SetScale( WorldTransform.GetScale3D() )
294 Вызывает Children.Add(InChild)
295 Записывает в static_cast< FDatasmithActorElementImpl* >( InChild.Get() )->Parent.Inner значение this->AsShared()
```

<a id="sym-1278532"></a>

## FDatasmithActorElementImpl::ConvertChildsToRelative

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 299 · function

```
void FDatasmithActorElementImpl::ConvertChildsToRelative()
```

AST · строки 299–320

```
301 Объявляет — FTransform ThisWorldTransform( GetRotation(), GetTranslation(), GetScale() );
303 Перебор — for ( const TSharedPtr< IDatasmithActorElement >& Child : Children.View() )
305   Если ( !Child.IsValid() )
307     Переходит к следующей итерации — continue;
310   Объявляет — FDatasmithActorElementImpl* ChildImpl = static_cast< FDatasmithActorElementImpl* >( Child.Get() );
311   Вызывает ChildImpl->ConvertChildsToRelative()
313   Объявляет — FTransform ChildWorldTransform( Child->GetRotation(), Child->GetTranslation(), Child->GetScale() );
315   Объявляет — FTransform ChildRelativeTransform = ChildWorldTransform.GetRelativeTransform( ThisWorldTransform );
316   Вызывает ChildImpl->SetInternalRotation(ChildRelativeTransform.GetRotation())
317   Вызывает ChildImpl->SetInternalTranslation(ChildRelativeTransform.GetTranslation())
318   Вызывает ChildImpl->SetInternalScale(ChildRelativeTransform.GetScale3D())
```

<a id="sym-1278533"></a>

## FDatasmithActorElementImpl::ConvertChildsToWorld

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 323 · function

```
void FDatasmithActorElementImpl::ConvertChildsToWorld()
```

AST · строки 323–345

```
325 Объявляет — FTransform ThisWorldTransform( GetRotation(), GetTranslation(), GetScale() );
327 Перебор — for ( const TSharedPtr< IDatasmithActorElement >& Child : Children.View() )
329   Если ( !Child.IsValid() )
331     Переходит к следующей итерации — continue;
334   Объявляет — FDatasmithActorElementImpl* ChildImpl = static_cast< FDatasmithActorElementImpl* >( Child.Get() );
336   Объявляет — FTransform ChildRelativeTransform( Child->GetRotation(), Child->GetTranslation(), Child->GetScale() );
338   Объявляет — FTransform ChildWorldTransform = ChildRelativeTransform * ThisWorldTransform;
339   Вызывает ChildImpl->SetInternalRotation(ChildWorldTransform.GetRotation())
340   Вызывает ChildImpl->SetInternalTranslation(ChildWorldTransform.GetTranslation())
341   Вызывает ChildImpl->SetInternalScale(ChildWorldTransform.GetScale3D())
343   Вызывает ChildImpl->ConvertChildsToWorld()
```

<a id="sym-1278534"></a>

## FDatasmithMeshElementImpl::FDatasmithMeshElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 350 · prototype

```
FDatasmithMeshElementImpl::FDatasmithMeshElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278307)

<a id="sym-1278535"></a>

## FDatasmithMeshElementImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 352 · prototype

```
FMD5Hash FDatasmithMeshElementImpl::CalculateElementHash(bool bForce)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278308)

<a id="sym-1278536"></a>

## FDatasmithMeshElementImpl::GetFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 354 · function

```
const TCHAR * FDatasmithMeshElementImpl::GetFile() const
```

AST · строки 354–354

```
354 Возвращает *(FString&)File
```

<a id="sym-1278537"></a>

## FDatasmithMeshElementImpl::SetFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 355 · function

```
void FDatasmithMeshElementImpl::SetFile(const TCHAR * InFile)
```

Выполняет присваивание File из InFile. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 355–355

```
355 Записывает в File значение InFile
```

<a id="sym-1278538"></a>

## FDatasmithMeshElementImpl::GetFileHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 357 · function

```
FMD5Hash FDatasmithMeshElementImpl::GetFileHash() const
```

AST · строки 357–357

```
357 Возвращает FileHash
```

<a id="sym-1278539"></a>

## FDatasmithMeshElementImpl::SetFileHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 358 · function

```
void FDatasmithMeshElementImpl::SetFileHash(FMD5Hash Hash)
```

Выполняет присваивание FileHash из Hash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 358–358

```
358 Записывает в FileHash значение Hash
```

<a id="sym-1278540"></a>

## FDatasmithMeshElementImpl::SetDimensions

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 360 · function

```
void FDatasmithMeshElementImpl::SetDimensions(float InArea,float InWidth,float InHeight,float InDepth)
```

AST · строки 360–360

```
360 Записывает в Area значение InArea
360 Записывает в Width значение InWidth
360 Записывает в Height значение InHeight
360 Записывает в Depth значение InDepth
```

<a id="sym-1278541"></a>

## FDatasmithMeshElementImpl::GetDimensions

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 361 · function

```
FVector3f FDatasmithMeshElementImpl::GetDimensions() const
```

AST · строки 361–361

```
361 Возвращает { Width, Height, Depth }
```

<a id="sym-1278542"></a>

## FDatasmithMeshElementImpl::GetArea

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 363 · function

```
float FDatasmithMeshElementImpl::GetArea() const
```

AST · строки 363–363

```
363 Возвращает Area
```

<a id="sym-1278543"></a>

## FDatasmithMeshElementImpl::GetWidth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 364 · function

```
float FDatasmithMeshElementImpl::GetWidth() const
```

AST · строки 364–364

```
364 Возвращает Width
```

<a id="sym-1278544"></a>

## FDatasmithMeshElementImpl::GetHeight

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 365 · function

```
float FDatasmithMeshElementImpl::GetHeight() const
```

AST · строки 365–365

```
365 Возвращает Height
```

<a id="sym-1278545"></a>

## FDatasmithMeshElementImpl::GetDepth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 366 · function

```
float FDatasmithMeshElementImpl::GetDepth() const
```

AST · строки 366–366

```
366 Возвращает Depth
```

<a id="sym-1278546"></a>

## FDatasmithMeshElementImpl::GetLightmapCoordinateIndex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 368 · function

```
int32 FDatasmithMeshElementImpl::GetLightmapCoordinateIndex() const
```

AST · строки 368–368

```
368 Возвращает LightmapCoordinateIndex
```

<a id="sym-1278547"></a>

## FDatasmithMeshElementImpl::SetLightmapCoordinateIndex

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 369 · function

```
void FDatasmithMeshElementImpl::SetLightmapCoordinateIndex(int32 UVChannel)
```

Выполняет присваивание LightmapCoordinateIndex из UVChannel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 369–369

```
369 Записывает в LightmapCoordinateIndex значение UVChannel
```

<a id="sym-1278548"></a>

## FDatasmithMeshElementImpl::GetLightmapSourceUV

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 371 · function

```
int32 FDatasmithMeshElementImpl::GetLightmapSourceUV() const
```

AST · строки 371–371

```
371 Возвращает LightmapSourceUV
```

<a id="sym-1278549"></a>

## FDatasmithMeshElementImpl::SetLightmapSourceUV

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 372 · function

```
void FDatasmithMeshElementImpl::SetLightmapSourceUV(int32 UVChannel)
```

Выполняет присваивание LightmapSourceUV из UVChannel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 372–372

```
372 Записывает в LightmapSourceUV значение UVChannel
```

<a id="sym-1278550"></a>

## FDatasmithMeshElementImpl::SetMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 374 · prototype

```
void FDatasmithMeshElementImpl::SetMaterial(const TCHAR * MaterialPathName,int32 SlotId)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278309)

<a id="sym-1278551"></a>

## FDatasmithMeshElementImpl::GetMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 375 · prototype

```
const TCHAR * FDatasmithMeshElementImpl::GetMaterial(int32 SlotId) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278310)

<a id="sym-1278552"></a>

## FDatasmithMeshElementImpl::GetMaterialSlotCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 377 · prototype

```
int32 FDatasmithMeshElementImpl::GetMaterialSlotCount() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278311)

<a id="sym-1278553"></a>

## FDatasmithMeshElementImpl::GetMaterialSlotAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 378 · prototype

```
TSharedPtr<const IDatasmithMaterialIDElement> FDatasmithMeshElementImpl::GetMaterialSlotAt(int32 Index) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278312)

<a id="sym-1278554"></a>

## FDatasmithMeshElementImpl::GetMaterialSlotAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 379 · prototype

```
TSharedPtr<IDatasmithMaterialIDElement> FDatasmithMeshElementImpl::GetMaterialSlotAt(int32 Index)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278313)

<a id="sym-1278555"></a>

## FDatasmithMeshElementImpl::GetLODCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 382 · function

```
int32 FDatasmithMeshElementImpl::GetLODCount() const
```

AST · строки 382–382

```
382 Возвращает LODCount
```

<a id="sym-1278556"></a>

## FDatasmithMeshElementImpl::SetLODCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 383 · function

```
void FDatasmithMeshElementImpl::SetLODCount(int32 Count)
```

Выполняет присваивание LODCount из Count. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 383–383

```
383 Записывает в LODCount значение Count
```

<a id="sym-1278557"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::FDatasmithClothElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 407 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS::FDatasmithClothElementImpl(const TCHAR * InName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1278558"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 410 · function

```
const TCHAR * PRAGMA_DISABLE_DEPRECATION_WARNINGS::GetFile() const
```

AST · строки 410–410

```
410 Возвращает *(FString&)File
```

<a id="sym-1278559"></a>

## PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 411 · function

```
void PRAGMA_DISABLE_DEPRECATION_WARNINGS::SetFile(const TCHAR * InFile)
```

Выполняет присваивание File из InFile. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 411–411

```
411 Записывает в File значение InFile
```

<a id="sym-1278560"></a>

## FDatasmithMaterialIDElementImpl::FDatasmithMaterialIDElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 421 · prototype

```
FDatasmithMaterialIDElementImpl::FDatasmithMaterialIDElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278319)

<a id="sym-1278561"></a>

## FDatasmithMaterialIDElementImpl::SetName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 422 · function

```
void FDatasmithMaterialIDElementImpl::SetName(const TCHAR * InName)
```

AST · строки 422–426

```
424 Объявляет — FString Unsanitized = InName;
425 Записывает в Name значение FPackageName::IsValidObjectPath(Unsanitized) ? Unsanitized : FDatasmithUtils::SanitizeObjectName(Unsanitized)
```

<a id="sym-1278562"></a>

## FDatasmithMaterialIDElementImpl::GetId

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 427 · function

```
int32 FDatasmithMaterialIDElementImpl::GetId() const
```

AST · строки 427–427

```
427 Возвращает Id
```

<a id="sym-1278563"></a>

## FDatasmithMaterialIDElementImpl::SetId

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 428 · function

```
void FDatasmithMaterialIDElementImpl::SetId(int32 InId)
```

Выполняет присваивание Id из InId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 428–428

```
428 Записывает в Id значение InId
```

<a id="sym-1278564"></a>

## FDatasmithMeshActorElementImpl::FDatasmithMeshActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 440 · prototype

```
FDatasmithMeshActorElementImpl::FDatasmithMeshActorElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278575)

<a id="sym-1278565"></a>

## FDatasmithMeshActorElementImpl::AddMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 442 · prototype

```
void FDatasmithMeshActorElementImpl::AddMaterialOverride(const TCHAR * InMaterialName,int32 Id)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278577)

<a id="sym-1278566"></a>

## FDatasmithMeshActorElementImpl::AddMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 443 · prototype

```
void FDatasmithMeshActorElementImpl::AddMaterialOverride(const TSharedPtr<IDatasmithMaterialIDElement> & Material)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278578)

<a id="sym-1278567"></a>

## FDatasmithMeshActorElementImpl::GetMaterialOverridesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 445 · prototype

```
int32 FDatasmithMeshActorElementImpl::GetMaterialOverridesCount() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278579)

<a id="sym-1278568"></a>

## FDatasmithMeshActorElementImpl::GetMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 446 · prototype

```
TSharedPtr<IDatasmithMaterialIDElement> FDatasmithMeshActorElementImpl::GetMaterialOverride(int32 i)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278580)

<a id="sym-1278569"></a>

## FDatasmithMeshActorElementImpl::GetMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 447 · prototype

```
TSharedPtr<const IDatasmithMaterialIDElement> FDatasmithMeshActorElementImpl::GetMaterialOverride(int32 i) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278581)

<a id="sym-1278570"></a>

## FDatasmithMeshActorElementImpl::RemoveMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 448 · prototype

```
void FDatasmithMeshActorElementImpl::RemoveMaterialOverride(const TSharedPtr<IDatasmithMaterialIDElement> & Material)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278582)

<a id="sym-1278571"></a>

## FDatasmithMeshActorElementImpl::ResetMaterialOverrides

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 449 · prototype

```
void FDatasmithMeshActorElementImpl::ResetMaterialOverrides()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278583)

<a id="sym-1278572"></a>

## FDatasmithMeshActorElementImpl::GetStaticMeshPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 451 · prototype

```
const TCHAR * FDatasmithMeshActorElementImpl::GetStaticMeshPathName() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278584)

<a id="sym-1278573"></a>

## FDatasmithMeshActorElementImpl::SetStaticMeshPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 452 · prototype

```
void FDatasmithMeshActorElementImpl::SetStaticMeshPathName(const TCHAR * InStaticMeshName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278585)

<a id="sym-1278574"></a>

## FDatasmithMeshActorElementImpl::FDatasmithMeshActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 455 · prototype

```
FDatasmithMeshActorElementImpl::FDatasmithMeshActorElementImpl(const TCHAR * InName,EDatasmithElementType ElementType)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278576)

<a id="sym-1278575"></a>

## FDatasmithMeshActorElementImpl::FDatasmithMeshActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 463 · function

```
FDatasmithMeshActorElementImpl::FDatasmithMeshActorElementImpl(const TCHAR * InName)
```

AST · строки 463–465

```
464 Инициализирует — : FDatasmithMeshActorElementImpl< InterfaceType >(InName, EDatasmithElementType::None)
465 Пустое тело функции.
```

<a id="sym-1278576"></a>

## FDatasmithMeshActorElementImpl::FDatasmithMeshActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 468 · function

```
FDatasmithMeshActorElementImpl::FDatasmithMeshActorElementImpl(const TCHAR * InName,EDatasmithElementType ElementType)
```

AST · строки 468–473

```
469 Инициализирует — : FDatasmithActorElementImpl< InterfaceType >(InName, EDatasmithElementType::StaticMeshActor | ElementType)
471 Вызывает this->RegisterReferenceProxy(Materials, "Materials")
472 Вызывает Store.RegisterParameter(StaticMeshPathName, "StaticMeshPathName")
```

<a id="sym-1278577"></a>

## FDatasmithMeshActorElementImpl::AddMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 476 · function

```
void FDatasmithMeshActorElementImpl::AddMaterialOverride(const TCHAR * InMaterialName,int32 Id)
```

AST · строки 476–491

```
478 Объявляет — FString MaterialName = FDatasmithUtils::SanitizeObjectName(InMaterialName);
480 Перебор — for (const TSharedPtr< IDatasmithMaterialIDElement >& Material : Materials.View())
482   Если (FString(Material->GetName()) == MaterialName && Material->GetId() == Id)
484     Завершает вызов без значения
488 Объявляет — TSharedPtr< IDatasmithMaterialIDElement > MaterialIDElement = FDatasmithSceneFactory::CreateMaterialId(*MaterialName);
489 Вызывает MaterialIDElement->SetId(Id)
490 Вызывает Materials.Add(MaterialIDElement)
```

<a id="sym-1278578"></a>

## FDatasmithMeshActorElementImpl::AddMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 494 · function

```
void FDatasmithMeshActorElementImpl::AddMaterialOverride(const TSharedPtr<IDatasmithMaterialIDElement> & Material)
```

Передаёт управление Materials.Add с аргументами Material. Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает Materials.Add(Material)
```

<a id="sym-1278579"></a>

## FDatasmithMeshActorElementImpl::GetMaterialOverridesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 500 · function

```
int32 FDatasmithMeshActorElementImpl::GetMaterialOverridesCount() const
```

AST · строки 500–503

```
502 Возвращает (int32)Materials.Num()
```

<a id="sym-1278580"></a>

## FDatasmithMeshActorElementImpl::GetMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 506 · function

```
TSharedPtr<IDatasmithMaterialIDElement> FDatasmithMeshActorElementImpl::GetMaterialOverride(int32 i)
```

AST · строки 506–514

```
508 Если (Materials.IsValidIndex(i))
510   Возвращает Materials[i]
512 Объявляет — const TSharedPtr<IDatasmithMaterialIDElement> InvalidMaterialID;
513 Возвращает InvalidMaterialID
```

<a id="sym-1278581"></a>

## FDatasmithMeshActorElementImpl::GetMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 517 · function

```
TSharedPtr<const IDatasmithMaterialIDElement> FDatasmithMeshActorElementImpl::GetMaterialOverride(int32 i) const
```

AST · строки 517–525

```
519 Если (Materials.IsValidIndex(i))
521   Возвращает Materials[i]
523 Объявляет — const TSharedPtr<IDatasmithMaterialIDElement> InvalidMaterialID;
524 Возвращает InvalidMaterialID
```

<a id="sym-1278582"></a>

## FDatasmithMeshActorElementImpl::RemoveMaterialOverride

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 528 · function

```
void FDatasmithMeshActorElementImpl::RemoveMaterialOverride(const TSharedPtr<IDatasmithMaterialIDElement> & Material)
```

Передаёт управление Materials.Remove с аргументами Material. Сам вызов записан как отдельная инструкция.

AST · строки 528–531

```
530 Вызывает Materials.Remove(Material)
```

<a id="sym-1278583"></a>

## FDatasmithMeshActorElementImpl::ResetMaterialOverrides

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 534 · function

```
void FDatasmithMeshActorElementImpl::ResetMaterialOverrides()
```

AST · строки 534–537

```
536 Вызывает Materials.Edit().Reset()
```

<a id="sym-1278584"></a>

## FDatasmithMeshActorElementImpl::GetStaticMeshPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 540 · function

```
const TCHAR * FDatasmithMeshActorElementImpl::GetStaticMeshPathName() const
```

AST · строки 540–543

```
542 Возвращает *(FString&)StaticMeshPathName
```

<a id="sym-1278585"></a>

## FDatasmithMeshActorElementImpl::SetStaticMeshPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 546 · function

```
void FDatasmithMeshActorElementImpl::SetStaticMeshPathName(const TCHAR * InStaticMeshName)
```

Выполняет присваивание StaticMeshPathName из InStaticMeshName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 546–549

```
548 Записывает в StaticMeshPathName значение InStaticMeshName
```

<a id="sym-1278586"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::FDatasmithHierarchicalInstancedStaticMeshActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 554 · prototype

```
FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::FDatasmithHierarchicalInstancedStaticMeshActorElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278320)

<a id="sym-1278587"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::~FDatasmithHierarchicalInstancedStaticMeshActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 556 · prototype

```
FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::~FDatasmithHierarchicalInstancedStaticMeshActorElementImpl()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278321)

<a id="sym-1278588"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::GetInstancesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 558 · prototype

```
int32 FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::GetInstancesCount() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278322)

<a id="sym-1278589"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::ReserveSpaceForInstances

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 559 · prototype

```
void FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::ReserveSpaceForInstances(int32 NumIntances)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278323)

<a id="sym-1278590"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::AddInstance

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 560 · prototype

```
int32 FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::AddInstance(const FTransform & Transform)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278324)

<a id="sym-1278591"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::GetInstance

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 561 · prototype

```
FTransform FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::GetInstance(int32 InstanceIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278325)

<a id="sym-1278592"></a>

## FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::RemoveInstance

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 562 · prototype

```
void FDatasmithHierarchicalInstancedStaticMeshActorElementImpl::RemoveInstance(int32 InstanceIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278326)

<a id="sym-1278593"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 576 · prototype

```
ENUM_CLASS_FLAGS(LightActorFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1278594"></a>

## FDatasmithLightActorElementImpl::IsEnabled

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 583 · function

```
bool FDatasmithLightActorElementImpl::IsEnabled() const
```

AST · строки 583–583

```
583 Возвращает !!(LightFLags & LightActorFlags::LightEnabled)
```

<a id="sym-1278595"></a>

## FDatasmithLightActorElementImpl::SetEnabled

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 584 · function

```
void FDatasmithLightActorElementImpl::SetEnabled(bool bInIsEnabled)
```

Передаёт управление UPDATE_BITFLAGS с аргументами  LightFLags, bInIsEnabled, LightActorFlags::LightEnabled. Сам вызов записан как отдельная инструкция.

AST · строки 584–584

```
584 Вызывает UPDATE_BITFLAGS( LightFLags, bInIsEnabled, LightActorFlags::LightEnabled)
```

<a id="sym-1278596"></a>

## FDatasmithLightActorElementImpl::GetIntensity

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 586 · function

```
double FDatasmithLightActorElementImpl::GetIntensity() const
```

AST · строки 586–586

```
586 Возвращает Intensity
```

<a id="sym-1278597"></a>

## FDatasmithLightActorElementImpl::SetIntensity

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 587 · function

```
void FDatasmithLightActorElementImpl::SetIntensity(double InIntensity)
```

Выполняет присваивание Intensity из InIntensity. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 587–587

```
587 Записывает в Intensity значение InIntensity
```

<a id="sym-1278598"></a>

## FDatasmithLightActorElementImpl::GetColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 589 · function

```
FLinearColor FDatasmithLightActorElementImpl::GetColor() const
```

Возвращает результат FLinearColor с аргументами Color. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 589–589

```
589 Возвращает FLinearColor(Color)
```

<a id="sym-1278599"></a>

## FDatasmithLightActorElementImpl::SetColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 590 · function

```
void FDatasmithLightActorElementImpl::SetColor(FLinearColor InColor)
```

AST · строки 590–590

```
590 Записывает в Color значение FVector(InColor.R, InColor.G, InColor.B)
```

<a id="sym-1278600"></a>

## FDatasmithLightActorElementImpl::GetTemperature

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 592 · function

```
double FDatasmithLightActorElementImpl::GetTemperature() const
```

AST · строки 592–592

```
592 Возвращает Temperature
```

<a id="sym-1278601"></a>

## FDatasmithLightActorElementImpl::SetTemperature

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 593 · function

```
void FDatasmithLightActorElementImpl::SetTemperature(double InTemperature)
```

Выполняет присваивание Temperature из InTemperature. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 593–593

```
593 Записывает в Temperature значение InTemperature
```

<a id="sym-1278602"></a>

## FDatasmithLightActorElementImpl::GetUseTemperature

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 595 · function

```
bool FDatasmithLightActorElementImpl::GetUseTemperature() const
```

AST · строки 595–595

```
595 Возвращает !!(LightFLags & LightActorFlags::LightUseTemperature)
```

<a id="sym-1278603"></a>

## FDatasmithLightActorElementImpl::SetUseTemperature

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 596 · function

```
void FDatasmithLightActorElementImpl::SetUseTemperature(bool bInUseTemperature)
```

Передаёт управление UPDATE_BITFLAGS с аргументами  LightFLags, bInUseTemperature, LightActorFlags::LightUseTemperature. Сам вызов записан как отдельная инструкция.

AST · строки 596–596

```
596 Вызывает UPDATE_BITFLAGS( LightFLags, bInUseTemperature, LightActorFlags::LightUseTemperature)
```

<a id="sym-1278604"></a>

## FDatasmithLightActorElementImpl::GetIesFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 598 · function

```
const TCHAR * FDatasmithLightActorElementImpl::GetIesFile() const
```

AST · строки 598–598

```
598 Возвращает *(FString&)IesFile
```

<a id="sym-1278605"></a>

## FDatasmithLightActorElementImpl::SetIesFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 599 · function

```
void FDatasmithLightActorElementImpl::SetIesFile(const TCHAR * InIesFile)
```

Выполняет присваивание IesFile из InIesFile. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 599–599

```
599 Записывает в IesFile значение InIesFile
```

<a id="sym-1278606"></a>

## FDatasmithLightActorElementImpl::GetUseIes

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 601 · function

```
bool FDatasmithLightActorElementImpl::GetUseIes() const
```

AST · строки 601–601

```
601 Возвращает !!(LightFLags & LightActorFlags::LightUseIes)
```

<a id="sym-1278607"></a>

## FDatasmithLightActorElementImpl::SetUseIes

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 602 · function

```
void FDatasmithLightActorElementImpl::SetUseIes(bool bInUseIes)
```

Передаёт управление UPDATE_BITFLAGS с аргументами  LightFLags, bInUseIes, LightActorFlags::LightUseIes. Сам вызов записан как отдельная инструкция.

AST · строки 602–602

```
602 Вызывает UPDATE_BITFLAGS( LightFLags, bInUseIes, LightActorFlags::LightUseIes)
```

<a id="sym-1278608"></a>

## FDatasmithLightActorElementImpl::GetIesBrightnessScale

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 604 · function

```
double FDatasmithLightActorElementImpl::GetIesBrightnessScale() const
```

AST · строки 604–604

```
604 Возвращает IesBrightnessScale
```

<a id="sym-1278609"></a>

## FDatasmithLightActorElementImpl::SetIesBrightnessScale

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 605 · function

```
void FDatasmithLightActorElementImpl::SetIesBrightnessScale(double InIesBrightnessScale)
```

Выполняет присваивание IesBrightnessScale из InIesBrightnessScale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 605–605

```
605 Записывает в IesBrightnessScale значение InIesBrightnessScale
```

<a id="sym-1278610"></a>

## FDatasmithLightActorElementImpl::GetUseIesBrightness

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 607 · function

```
bool FDatasmithLightActorElementImpl::GetUseIesBrightness() const
```

AST · строки 607–607

```
607 Возвращает !!(LightFLags & LightActorFlags::LightUseIesBrightness)
```

<a id="sym-1278611"></a>

## FDatasmithLightActorElementImpl::SetUseIesBrightness

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 608 · function

```
void FDatasmithLightActorElementImpl::SetUseIesBrightness(bool bInUseIesBrightness)
```

Передаёт управление UPDATE_BITFLAGS с аргументами  LightFLags, bInUseIesBrightness, LightActorFlags::LightUseIesBrightness. Сам вызов записан как отдельная инструкция.

AST · строки 608–608

```
608 Вызывает UPDATE_BITFLAGS( LightFLags, bInUseIesBrightness, LightActorFlags::LightUseIesBrightness)
```

<a id="sym-1278612"></a>

## FDatasmithLightActorElementImpl::GetIesRotation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 610 · function

```
FQuat FDatasmithLightActorElementImpl::GetIesRotation() const
```

AST · строки 610–610

```
610 Возвращает IesRotation
```

<a id="sym-1278613"></a>

## FDatasmithLightActorElementImpl::SetIesRotation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 611 · function

```
void FDatasmithLightActorElementImpl::SetIesRotation(const FQuat & InIesRotation)
```

Выполняет присваивание IesRotation из InIesRotation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 611–611

```
611 Записывает в IesRotation значение InIesRotation
```

<a id="sym-1278614"></a>

## FDatasmithLightActorElementImpl::GetLightFunctionMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 613 · function

```
TSharedPtr<IDatasmithMaterialIDElement> & FDatasmithLightActorElementImpl::GetLightFunctionMaterial()
```

Границы Ctags · строки 613–613

```
613 Возвращает LightFunctionMaterial.Inner
```

<a id="sym-1278615"></a>

## FDatasmithLightActorElementImpl::SetLightFunctionMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 615 · function

```
void FDatasmithLightActorElementImpl::SetLightFunctionMaterial(const TSharedPtr<IDatasmithMaterialIDElement> & InMaterial)
```

Выполняет присваивание LightFunctionMaterial из InMaterial. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 615–615

```
615 Записывает в LightFunctionMaterial значение InMaterial
```

<a id="sym-1278616"></a>

## FDatasmithLightActorElementImpl::SetLightFunctionMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 617 · function

```
void FDatasmithLightActorElementImpl::SetLightFunctionMaterial(const TCHAR * InMaterialName)
```

AST · строки 617–621

```
619 Объявляет — FString MaterialName = FDatasmithUtils::SanitizeObjectName(InMaterialName);
620 Записывает в LightFunctionMaterial.Inner значение FDatasmithSceneFactory::CreateMaterialId(*MaterialName)
```

<a id="sym-1278617"></a>

## FDatasmithLightActorElementImpl::GetIesTexturePathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 623 · function

```
const TCHAR * FDatasmithLightActorElementImpl::GetIesTexturePathName() const
```

AST · строки 623–623

```
623 Возвращает *(FString&)IesTexturePathName
```

<a id="sym-1278618"></a>

## FDatasmithLightActorElementImpl::SetIesTexturePathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 624 · function

```
void FDatasmithLightActorElementImpl::SetIesTexturePathName(const TCHAR * InTextureName)
```

Выполняет присваивание IesTexturePathName из InTextureName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 624–624

```
624 Записывает в IesTexturePathName значение InTextureName
```

<a id="sym-1278619"></a>

## FDatasmithLightActorElementImpl::FDatasmithLightActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 627 · prototype

```
FDatasmithLightActorElementImpl::FDatasmithLightActorElementImpl(const TCHAR * InName,EDatasmithElementType ChildType)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278620)

<a id="sym-1278620"></a>

## FDatasmithLightActorElementImpl::FDatasmithLightActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 650 · function

```
FDatasmithLightActorElementImpl::FDatasmithLightActorElementImpl(const TCHAR * InName,EDatasmithElementType ChildType)
```

AST · строки 650–669

```
651 Инициализирует — : FDatasmithActorElementImpl< InterfaceType >( InName, EDatasmithElementType::Light | ChildType ) , Intensity(1.0) , Color(FVector::OneVector) , Temperature(6500.0) , IesBrightnessScale(1.0) , IesRotation(FQuat::Identity) , LightFLags(LightActorFlags::LightEnabled)
659 Вызывает this->RegisterReferenceProxy(LightFunctionMaterial, "LightFunctionMaterial" )
661 Вызывает Store.RegisterParameter(Intensity, "Intensity" )
662 Вызывает Store.RegisterParameter(Color, "Color" )
663 Вызывает Store.RegisterParameter(Temperature, "Temperature" )
664 Вызывает Store.RegisterParameter(IesFile, "IesFile" )
665 Вызывает Store.RegisterParameter(IesTexturePathName, "IesTexturePathName" )
666 Вызывает Store.RegisterParameter(IesBrightnessScale, "IesBrightnessScale" )
667 Вызывает Store.RegisterParameter(IesRotation, "IesRotation" )
668 Вызывает Store.RegisterParameter(LightFLags, "LightFLags" )
```

<a id="sym-1278621"></a>

## FDatasmithPointLightElementImpl::FDatasmithPointLightElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 677 · function

```
FDatasmithPointLightElementImpl::FDatasmithPointLightElementImpl(const TCHAR * InName)
```

AST · строки 677–680

```
678 Инициализирует — : FDatasmithPointLightElementImpl( InName, EDatasmithElementType::None )
679 Пустое тело функции.
```

<a id="sym-1278622"></a>

## FDatasmithPointLightElementImpl::SetIntensityUnits

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 682 · function

```
void FDatasmithPointLightElementImpl::SetIntensityUnits(EDatasmithLightUnits InUnits)
```

Выполняет присваивание Units из InUnits. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 682–682

```
682 Записывает в Units значение InUnits
```

<a id="sym-1278623"></a>

## FDatasmithPointLightElementImpl::GetIntensityUnits

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 683 · function

```
EDatasmithLightUnits FDatasmithPointLightElementImpl::GetIntensityUnits() const
```

AST · строки 683–683

```
683 Возвращает (EDatasmithLightUnits)Units
```

<a id="sym-1278624"></a>

## FDatasmithPointLightElementImpl::GetSourceRadius

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 685 · function

```
float FDatasmithPointLightElementImpl::GetSourceRadius() const
```

AST · строки 685–685

```
685 Возвращает SourceRadius
```

<a id="sym-1278625"></a>

## FDatasmithPointLightElementImpl::SetSourceRadius

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 686 · function

```
void FDatasmithPointLightElementImpl::SetSourceRadius(float InSourceRadius)
```

Выполняет присваивание SourceRadius из InSourceRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 686–686

```
686 Записывает в SourceRadius значение InSourceRadius
```

<a id="sym-1278626"></a>

## FDatasmithPointLightElementImpl::GetSourceLength

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 688 · function

```
float FDatasmithPointLightElementImpl::GetSourceLength() const
```

AST · строки 688–688

```
688 Возвращает SourceLength
```

<a id="sym-1278627"></a>

## FDatasmithPointLightElementImpl::SetSourceLength

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 689 · function

```
void FDatasmithPointLightElementImpl::SetSourceLength(float InSourceLength)
```

Выполняет присваивание SourceLength из InSourceLength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 689–689

```
689 Записывает в SourceLength значение InSourceLength
```

<a id="sym-1278628"></a>

## FDatasmithPointLightElementImpl::GetAttenuationRadius

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 691 · function

```
float FDatasmithPointLightElementImpl::GetAttenuationRadius() const
```

AST · строки 691–691

```
691 Возвращает AttenuationRadius
```

<a id="sym-1278629"></a>

## FDatasmithPointLightElementImpl::SetAttenuationRadius

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 692 · function

```
void FDatasmithPointLightElementImpl::SetAttenuationRadius(float InAttenuationRadius)
```

Выполняет присваивание AttenuationRadius из InAttenuationRadius. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 692–692

```
692 Записывает в AttenuationRadius значение InAttenuationRadius
```

<a id="sym-1278630"></a>

## FDatasmithPointLightElementImpl::FDatasmithPointLightElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 695 · function

```
FDatasmithPointLightElementImpl::FDatasmithPointLightElementImpl(const TCHAR * InName,EDatasmithElementType ChildType)
```

AST · строки 695–706

```
696 Инициализирует — : FDatasmithLightActorElementImpl< InterfaceType >( InName, EDatasmithElementType::PointLight | ChildType ) , Units(EDatasmithLightUnits::Unitless) , SourceRadius(-1) , SourceLength(-1) , AttenuationRadius(-1)
702 Вызывает Store.RegisterParameter(Units, "Units" )
703 Вызывает Store.RegisterParameter(SourceRadius, "SourceRadius" )
704 Вызывает Store.RegisterParameter(SourceLength, "SourceLength" )
705 Вызывает Store.RegisterParameter(AttenuationRadius, "AttenuationRadius" )
```

<a id="sym-1278631"></a>

## FDatasmithSpotLightElementImpl::FDatasmithSpotLightElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 720 · function

```
FDatasmithSpotLightElementImpl::FDatasmithSpotLightElementImpl(const TCHAR * InName)
```

AST · строки 720–723

```
721 Инициализирует — : FDatasmithSpotLightElementImpl( InName, EDatasmithElementType::None )
722 Пустое тело функции.
```

<a id="sym-1278632"></a>

## FDatasmithSpotLightElementImpl::GetInnerConeAngle

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 725 · function

```
float FDatasmithSpotLightElementImpl::GetInnerConeAngle() const
```

AST · строки 725–728

```
727 Возвращает InnerConeAngle
```

<a id="sym-1278633"></a>

## FDatasmithSpotLightElementImpl::SetInnerConeAngle

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 730 · function

```
void FDatasmithSpotLightElementImpl::SetInnerConeAngle(float InInnerConeAngle)
```

Выполняет присваивание InnerConeAngle из InInnerConeAngle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 730–733

```
732 Записывает в InnerConeAngle значение InInnerConeAngle
```

<a id="sym-1278634"></a>

## FDatasmithSpotLightElementImpl::GetOuterConeAngle

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 735 · function

```
float FDatasmithSpotLightElementImpl::GetOuterConeAngle() const
```

AST · строки 735–738

```
737 Возвращает OuterConeAngle
```

<a id="sym-1278635"></a>

## FDatasmithSpotLightElementImpl::SetOuterConeAngle

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 740 · function

```
void FDatasmithSpotLightElementImpl::SetOuterConeAngle(float InOuterConeAngle)
```

Выполняет присваивание OuterConeAngle из InOuterConeAngle. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 740–743

```
742 Записывает в OuterConeAngle значение InOuterConeAngle
```

<a id="sym-1278636"></a>

## FDatasmithSpotLightElementImpl::FDatasmithSpotLightElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 746 · function

```
FDatasmithSpotLightElementImpl::FDatasmithSpotLightElementImpl(const TCHAR * InName,EDatasmithElementType ChildType)
```

AST · строки 746–753

```
747 Инициализирует — : FDatasmithPointLightElementImpl< InterfaceType >( InName, EDatasmithElementType::SpotLight | ChildType ) , InnerConeAngle(45.f) , OuterConeAngle(60.f)
751 Вызывает Store.RegisterParameter(InnerConeAngle, "InnerConeAngle" )
752 Вызывает Store.RegisterParameter(OuterConeAngle, "OuterConeAngle" )
```

<a id="sym-1278637"></a>

## FDatasmithDirectionalLightElementImpl::FDatasmithDirectionalLightElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 763 · function

```
FDatasmithDirectionalLightElementImpl::FDatasmithDirectionalLightElementImpl(const TCHAR * InName)
```

AST · строки 763–766

```
764 Инициализирует — : FDatasmithLightActorElementImpl< IDatasmithDirectionalLightElement >( InName, EDatasmithElementType::DirectionalLight )
765 Пустое тело функции.
```

<a id="sym-1278638"></a>

## FDatasmithAreaLightElementImpl::FDatasmithAreaLightElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 772 · function

```
FDatasmithAreaLightElementImpl::FDatasmithAreaLightElementImpl(const TCHAR * InName)
```

AST · строки 772–783

```
773 Инициализирует — : FDatasmithSpotLightElementImpl< IDatasmithAreaLightElement >( InName, EDatasmithElementType::AreaLight ) , LightShape( EDatasmithLightShape::Rectangle ) , LightType( EDatasmithAreaLightType::Point ) , Width( 0.f ) , Length( 0.f )
779 Вызывает Store.RegisterParameter(LightShape, "LightShape" )
780 Вызывает Store.RegisterParameter(LightType, "LightType" )
781 Вызывает Store.RegisterParameter(Width, "Width" )
782 Вызывает Store.RegisterParameter(Length, "Length" )
```

<a id="sym-1278639"></a>

## FDatasmithAreaLightElementImpl::GetLightShape

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 785 · function

```
EDatasmithLightShape FDatasmithAreaLightElementImpl::GetLightShape() const
```

AST · строки 785–785

```
785 Возвращает LightShape
```

<a id="sym-1278640"></a>

## FDatasmithAreaLightElementImpl::SetLightShape

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 786 · function

```
void FDatasmithAreaLightElementImpl::SetLightShape(EDatasmithLightShape InShape)
```

Выполняет присваивание LightShape из InShape. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 786–786

```
786 Записывает в LightShape значение InShape
```

<a id="sym-1278641"></a>

## FDatasmithAreaLightElementImpl::GetLightType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 788 · function

```
EDatasmithAreaLightType FDatasmithAreaLightElementImpl::GetLightType() const
```

AST · строки 788–788

```
788 Возвращает LightType
```

<a id="sym-1278642"></a>

## FDatasmithAreaLightElementImpl::SetLightType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 789 · function

```
void FDatasmithAreaLightElementImpl::SetLightType(EDatasmithAreaLightType InLightType)
```

Выполняет присваивание LightType из InLightType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 789–789

```
789 Записывает в LightType значение InLightType
```

<a id="sym-1278643"></a>

## FDatasmithAreaLightElementImpl::SetWidth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 791 · function

```
void FDatasmithAreaLightElementImpl::SetWidth(float InWidth)
```

Выполняет присваивание Width из InWidth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 791–791

```
791 Записывает в Width значение InWidth
```

<a id="sym-1278644"></a>

## FDatasmithAreaLightElementImpl::GetWidth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 792 · function

```
float FDatasmithAreaLightElementImpl::GetWidth() const
```

AST · строки 792–792

```
792 Возвращает Width
```

<a id="sym-1278645"></a>

## FDatasmithAreaLightElementImpl::SetLength

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 794 · function

```
void FDatasmithAreaLightElementImpl::SetLength(float InLength)
```

Выполняет присваивание Length из InLength. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 794–794

```
794 Записывает в Length значение InLength
```

<a id="sym-1278646"></a>

## FDatasmithAreaLightElementImpl::GetLength

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 795 · function

```
float FDatasmithAreaLightElementImpl::GetLength() const
```

AST · строки 795–795

```
795 Возвращает Length
```

<a id="sym-1278647"></a>

## FDatasmithLightmassPortalElementImpl::FDatasmithLightmassPortalElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 807 · function

```
FDatasmithLightmassPortalElementImpl::FDatasmithLightmassPortalElementImpl(const TCHAR * InName)
```

AST · строки 807–810

```
808 Инициализирует — : FDatasmithPointLightElementImpl< IDatasmithLightmassPortalElement >( InName, EDatasmithElementType::LightmassPortal )
809 Пустое тело функции.
```

<a id="sym-1278648"></a>

## FDatasmithPostProcessElementImpl::FDatasmithPostProcessElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 816 · prototype

```
FDatasmithPostProcessElementImpl::FDatasmithPostProcessElementImpl()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278327)

<a id="sym-1278649"></a>

## FDatasmithPostProcessElementImpl::GetTemperature

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 818 · function

```
float FDatasmithPostProcessElementImpl::GetTemperature() const
```

AST · строки 818–818

```
818 Возвращает Temperature
```

<a id="sym-1278650"></a>

## FDatasmithPostProcessElementImpl::SetTemperature

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 819 · function

```
void FDatasmithPostProcessElementImpl::SetTemperature(float InTemperature)
```

Выполняет присваивание Temperature из InTemperature. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 819–819

```
819 Записывает в Temperature значение InTemperature
```

<a id="sym-1278651"></a>

## FDatasmithPostProcessElementImpl::GetColorFilter

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 821 · function

```
FLinearColor FDatasmithPostProcessElementImpl::GetColorFilter() const
```

AST · строки 821–821

```
821 Возвращает ColorFilter
```

<a id="sym-1278652"></a>

## FDatasmithPostProcessElementImpl::SetColorFilter

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 822 · function

```
void FDatasmithPostProcessElementImpl::SetColorFilter(FLinearColor InColorFilter)
```

Выполняет присваивание ColorFilter из InColorFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 822–822

```
822 Записывает в ColorFilter значение InColorFilter
```

<a id="sym-1278653"></a>

## FDatasmithPostProcessElementImpl::GetVignette

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 824 · function

```
float FDatasmithPostProcessElementImpl::GetVignette() const
```

AST · строки 824–824

```
824 Возвращает Vignette
```

<a id="sym-1278654"></a>

## FDatasmithPostProcessElementImpl::SetVignette

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 825 · function

```
void FDatasmithPostProcessElementImpl::SetVignette(float InVignette)
```

Выполняет присваивание Vignette из InVignette. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 825–825

```
825 Записывает в Vignette значение InVignette
```

<a id="sym-1278655"></a>

## FDatasmithPostProcessElementImpl::GetDof

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 827 · function

```
float FDatasmithPostProcessElementImpl::GetDof() const
```

AST · строки 827–827

```
827 Возвращает Dof
```

<a id="sym-1278656"></a>

## FDatasmithPostProcessElementImpl::SetDof

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 828 · function

```
void FDatasmithPostProcessElementImpl::SetDof(float InDof)
```

Выполняет присваивание Dof из InDof. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 828–828

```
828 Записывает в Dof значение InDof
```

<a id="sym-1278657"></a>

## FDatasmithPostProcessElementImpl::GetMotionBlur

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 830 · function

```
float FDatasmithPostProcessElementImpl::GetMotionBlur() const
```

AST · строки 830–830

```
830 Возвращает MotionBlur
```

<a id="sym-1278658"></a>

## FDatasmithPostProcessElementImpl::SetMotionBlur

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 831 · function

```
void FDatasmithPostProcessElementImpl::SetMotionBlur(float InMotionBlur)
```

Выполняет присваивание MotionBlur из InMotionBlur. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 831–831

```
831 Записывает в MotionBlur значение InMotionBlur
```

<a id="sym-1278659"></a>

## FDatasmithPostProcessElementImpl::GetSaturation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 833 · function

```
float FDatasmithPostProcessElementImpl::GetSaturation() const
```

AST · строки 833–833

```
833 Возвращает Saturation
```

<a id="sym-1278660"></a>

## FDatasmithPostProcessElementImpl::SetSaturation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 834 · function

```
void FDatasmithPostProcessElementImpl::SetSaturation(float InSaturation)
```

Выполняет присваивание Saturation из InSaturation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 834–834

```
834 Записывает в Saturation значение InSaturation
```

<a id="sym-1278661"></a>

## FDatasmithPostProcessElementImpl::GetCameraISO

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 836 · function

```
float FDatasmithPostProcessElementImpl::GetCameraISO() const
```

AST · строки 836–836

```
836 Возвращает CameraISO
```

<a id="sym-1278662"></a>

## FDatasmithPostProcessElementImpl::SetCameraISO

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 837 · function

```
void FDatasmithPostProcessElementImpl::SetCameraISO(float InCameraISO)
```

Выполняет присваивание CameraISO из InCameraISO. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 837–837

```
837 Записывает в CameraISO значение InCameraISO
```

<a id="sym-1278663"></a>

## FDatasmithPostProcessElementImpl::GetCameraShutterSpeed

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 839 · function

```
float FDatasmithPostProcessElementImpl::GetCameraShutterSpeed() const
```

AST · строки 839–839

```
839 Возвращает CameraShutterSpeed
```

<a id="sym-1278664"></a>

## FDatasmithPostProcessElementImpl::SetCameraShutterSpeed

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 840 · function

```
void FDatasmithPostProcessElementImpl::SetCameraShutterSpeed(float InCameraShutterSpeed)
```

Выполняет присваивание CameraShutterSpeed из InCameraShutterSpeed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 840–840

```
840 Записывает в CameraShutterSpeed значение InCameraShutterSpeed
```

<a id="sym-1278665"></a>

## FDatasmithPostProcessElementImpl::GetDepthOfFieldFstop

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 842 · function

```
float FDatasmithPostProcessElementImpl::GetDepthOfFieldFstop() const
```

AST · строки 842–842

```
842 Возвращает Fstop
```

<a id="sym-1278666"></a>

## FDatasmithPostProcessElementImpl::SetDepthOfFieldFstop

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 843 · function

```
void FDatasmithPostProcessElementImpl::SetDepthOfFieldFstop(float InFstop)
```

Выполняет присваивание Fstop из InFstop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 843–843

```
843 Записывает в Fstop значение InFstop
```

<a id="sym-1278667"></a>

## FDatasmithPostProcessVolumeElementImpl::FDatasmithPostProcessVolumeElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 860 · prototype

```
FDatasmithPostProcessVolumeElementImpl::FDatasmithPostProcessVolumeElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278328)

<a id="sym-1278668"></a>

## FDatasmithPostProcessVolumeElementImpl::GetSettings

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 862 · function

```
TSharedRef<IDatasmithPostProcessElement> FDatasmithPostProcessVolumeElementImpl::GetSettings() const
```

Возвращает результат Settings.Inner.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 862–862

```
862 Возвращает Settings.Inner.ToSharedRef()
```

<a id="sym-1278669"></a>

## FDatasmithPostProcessVolumeElementImpl::SetSettings

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 863 · function

```
void FDatasmithPostProcessVolumeElementImpl::SetSettings(const TSharedRef<IDatasmithPostProcessElement> & InSettings)
```

Выполняет присваивание Settings.Inner из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 863–863

```
863 Записывает в Settings.Inner значение InSettings
```

<a id="sym-1278670"></a>

## FDatasmithPostProcessVolumeElementImpl::GetEnabled

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 865 · function

```
bool FDatasmithPostProcessVolumeElementImpl::GetEnabled() const
```

AST · строки 865–865

```
865 Возвращает bEnabled
```

<a id="sym-1278671"></a>

## FDatasmithPostProcessVolumeElementImpl::SetEnabled

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 866 · function

```
void FDatasmithPostProcessVolumeElementImpl::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 866–866

```
866 Записывает в bEnabled значение bInEnabled
```

<a id="sym-1278672"></a>

## FDatasmithPostProcessVolumeElementImpl::GetUnbound

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 868 · function

```
bool FDatasmithPostProcessVolumeElementImpl::GetUnbound() const
```

AST · строки 868–868

```
868 Возвращает bUnbound
```

<a id="sym-1278673"></a>

## FDatasmithPostProcessVolumeElementImpl::SetUnbound

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 869 · function

```
void FDatasmithPostProcessVolumeElementImpl::SetUnbound(bool bInUnbound)
```

Выполняет присваивание bUnbound из bInUnbound. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 869–869

```
869 Записывает в bUnbound значение bInUnbound
```

<a id="sym-1278674"></a>

## FDatasmithCameraActorElementImpl::FDatasmithCameraActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 881 · prototype

```
FDatasmithCameraActorElementImpl::FDatasmithCameraActorElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278329)

<a id="sym-1278675"></a>

## FDatasmithCameraActorElementImpl::GetSensorWidth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 883 · prototype

```
float FDatasmithCameraActorElementImpl::GetSensorWidth() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278330)

<a id="sym-1278676"></a>

## FDatasmithCameraActorElementImpl::SetSensorWidth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 884 · prototype

```
void FDatasmithCameraActorElementImpl::SetSensorWidth(float InSensorWidth)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278331)

<a id="sym-1278677"></a>

## FDatasmithCameraActorElementImpl::GetSensorAspectRatio

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 886 · prototype

```
float FDatasmithCameraActorElementImpl::GetSensorAspectRatio() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278332)

<a id="sym-1278678"></a>

## FDatasmithCameraActorElementImpl::SetSensorAspectRatio

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 887 · prototype

```
void FDatasmithCameraActorElementImpl::SetSensorAspectRatio(float InSensorAspectRatio)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278333)

<a id="sym-1278679"></a>

## FDatasmithCameraActorElementImpl::GetEnableDepthOfField

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 889 · function

```
bool FDatasmithCameraActorElementImpl::GetEnableDepthOfField() const
```

AST · строки 889–889

```
889 Возвращает bEnableDepthOfField
```

<a id="sym-1278680"></a>

## FDatasmithCameraActorElementImpl::SetEnableDepthOfField

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 890 · function

```
void FDatasmithCameraActorElementImpl::SetEnableDepthOfField(bool bInEnableDepthOfField)
```

Выполняет присваивание bEnableDepthOfField из bInEnableDepthOfField. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 890–890

```
890 Записывает в bEnableDepthOfField значение bInEnableDepthOfField
```

<a id="sym-1278681"></a>

## FDatasmithCameraActorElementImpl::GetFocusDistance

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 892 · prototype

```
float FDatasmithCameraActorElementImpl::GetFocusDistance() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278334)

<a id="sym-1278682"></a>

## FDatasmithCameraActorElementImpl::SetFocusDistance

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 893 · prototype

```
void FDatasmithCameraActorElementImpl::SetFocusDistance(float InFocusDistance)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278335)

<a id="sym-1278683"></a>

## FDatasmithCameraActorElementImpl::GetFStop

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 895 · prototype

```
float FDatasmithCameraActorElementImpl::GetFStop() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278336)

<a id="sym-1278684"></a>

## FDatasmithCameraActorElementImpl::SetFStop

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 896 · prototype

```
void FDatasmithCameraActorElementImpl::SetFStop(float InFStop)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278337)

<a id="sym-1278685"></a>

## FDatasmithCameraActorElementImpl::GetFocalLength

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 898 · prototype

```
float FDatasmithCameraActorElementImpl::GetFocalLength() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278338)

<a id="sym-1278686"></a>

## FDatasmithCameraActorElementImpl::SetFocalLength

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 899 · prototype

```
void FDatasmithCameraActorElementImpl::SetFocalLength(float InFocalLength)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278339)

<a id="sym-1278687"></a>

## FDatasmithCameraActorElementImpl::GetPostProcess

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 901 · prototype

```
TSharedPtr<IDatasmithPostProcessElement> & FDatasmithCameraActorElementImpl::GetPostProcess()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278340)

<a id="sym-1278688"></a>

## FDatasmithCameraActorElementImpl::GetPostProcess

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 902 · prototype

```
const TSharedPtr<IDatasmithPostProcessElement> & FDatasmithCameraActorElementImpl::GetPostProcess() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278341)

<a id="sym-1278689"></a>

## FDatasmithCameraActorElementImpl::SetPostProcess

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 903 · prototype

```
void FDatasmithCameraActorElementImpl::SetPostProcess(const TSharedPtr<IDatasmithPostProcessElement> & InPostProcess)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278342)

<a id="sym-1278690"></a>

## FDatasmithCameraActorElementImpl::GetLookAtActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 905 · function

```
const TCHAR * FDatasmithCameraActorElementImpl::GetLookAtActor() const
```

AST · строки 905–905

```
905 Возвращает *(FString&)ActorName
```

<a id="sym-1278691"></a>

## FDatasmithCameraActorElementImpl::SetLookAtActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 906 · function

```
void FDatasmithCameraActorElementImpl::SetLookAtActor(const TCHAR * InActorName)
```

Выполняет присваивание ActorName из InActorName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 906–906

```
906 Записывает в ActorName значение InActorName
```

<a id="sym-1278692"></a>

## FDatasmithCameraActorElementImpl::GetLookAtAllowRoll

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 908 · function

```
bool FDatasmithCameraActorElementImpl::GetLookAtAllowRoll() const
```

AST · строки 908–908

```
908 Возвращает bLookAtAllowRoll
```

<a id="sym-1278693"></a>

## FDatasmithCameraActorElementImpl::SetLookAtAllowRoll

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 909 · function

```
void FDatasmithCameraActorElementImpl::SetLookAtAllowRoll(bool bAllow)
```

Выполняет присваивание bLookAtAllowRoll из bAllow. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 909–909

```
909 Записывает в bLookAtAllowRoll значение bAllow
```

<a id="sym-1278694"></a>

## FDatasmithCustomActorElementImpl::FDatasmithCustomActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 930 · function

```
FDatasmithCustomActorElementImpl::FDatasmithCustomActorElementImpl(const TCHAR * InName,EDatasmithElementType InChildType=EDatasmithElementType::None)
```

AST · строки 930–935

```
931 Инициализирует — : FDatasmithActorElementImpl< InterfaceType >(InName, EDatasmithElementType::CustomActor | InChildType)
933 Вызывает this->RegisterReferenceProxy(Properties, "Properties")
934 Вызывает Store.RegisterParameter(ClassOrPathName, "ClassOrPathName")
```

<a id="sym-1278695"></a>

## FDatasmithCustomActorElementImpl::GetClassOrPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 938 · function

```
const TCHAR * FDatasmithCustomActorElementImpl::GetClassOrPathName() const
```

AST · строки 938–938

```
938 Возвращает *(FString&)ClassOrPathName
```

<a id="sym-1278696"></a>

## FDatasmithCustomActorElementImpl::SetClassOrPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 939 · function

```
void FDatasmithCustomActorElementImpl::SetClassOrPathName(const TCHAR * InClassOrPathName)
```

Выполняет присваивание ClassOrPathName из InClassOrPathName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 939–939

```
939 Записывает в ClassOrPathName значение InClassOrPathName
```

<a id="sym-1278697"></a>

## FDatasmithCustomActorElementImpl::GetPropertiesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 942 · function

```
int32 FDatasmithCustomActorElementImpl::GetPropertiesCount() const
```

Возвращает результат Properties.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 942–942

```
942 Возвращает Properties.Num()
```

<a id="sym-1278698"></a>

## FDatasmithCustomActorElementImpl::GetProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 945 · function

```
const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithCustomActorElementImpl::GetProperty(int32 Index) const
```

Границы Ctags · строки 945–948

```
947 Возвращает Properties.IsValidIndex(Index) ? Properties[Index] : FDatasmithKeyValuePropertyImpl::NullPropertyPtr
```

<a id="sym-1278699"></a>

## FDatasmithCustomActorElementImpl::GetPropertyByName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 951 · function

```
const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithCustomActorElementImpl::GetPropertyByName(const TCHAR * InName) const
```

Границы Ctags · строки 951–957

```
953 Объявляет — const int32 Index = Properties.View().IndexOfByPredicate([InName](const TSharedPtr<IDatasmithKeyValueProperty>& Property){ return Property.IsValid() && FCString::Stricmp(Property->GetName(), InName) == 0; });
956 Возвращает GetProperty(Index)
```

<a id="sym-1278700"></a>

## FDatasmithCustomActorElementImpl::GetPropertyByName::__anon1e556cb90102

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 953 · function

```
FDatasmithCustomActorElementImpl::GetPropertyByName::__anon1e556cb90102(const TSharedPtr<IDatasmithKeyValueProperty>& Property)
```

Лямбда AST · строки 953–955

```
953 Захват лямбды — [InName]
954 Возвращает Property.IsValid() && FCString::Stricmp(Property->GetName(), InName) == 0
```

<a id="sym-1278701"></a>

## FDatasmithCustomActorElementImpl::AddProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 960 · function

```
void FDatasmithCustomActorElementImpl::AddProperty(const TSharedPtr<IDatasmithKeyValueProperty> & InProperty)
```

AST · строки 960–976

```
962 Если (!InProperty.IsValid())
964   Завершает вызов без значения
967 Объявляет — const TCHAR* InName = InProperty->GetName();
968 Объявляет — const int32 Index = Properties.View().IndexOfByPredicate([InName](const TSharedPtr<IDatasmithKeyValueProperty>& Property){ return Property.IsValid() && FCString::Stricmp(Property->GetName(), InName) == 0; });
972 Если (Index == INDEX_NONE)
974   Вызывает Properties.Add(InProperty)
```

<a id="sym-1278702"></a>

## FDatasmithCustomActorElementImpl::AddProperty::__anon1e556cb90202

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 968 · function

```
FDatasmithCustomActorElementImpl::AddProperty::__anon1e556cb90202(const TSharedPtr<IDatasmithKeyValueProperty>& Property)
```

Лямбда AST · строки 968–970

```
968 Захват лямбды — [InName]
969 Возвращает Property.IsValid() && FCString::Stricmp(Property->GetName(), InName) == 0
```

<a id="sym-1278703"></a>

## FDatasmithCustomActorElementImpl::RemoveProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 979 · function

```
void FDatasmithCustomActorElementImpl::RemoveProperty(const TSharedPtr<IDatasmithKeyValueProperty> & Property)
```

AST · строки 979–979

```
979 Вызывает Properties.Edit().RemoveSingleSwap( Property )
```

<a id="sym-1278704"></a>

## FDatasmithCustomActorElementImpl::AddPropertyInternal

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 983 · function

```
int32 FDatasmithCustomActorElementImpl::AddPropertyInternal(const TCHAR * InKey,EDatasmithKeyValuePropertyType InType,const TCHAR * InValue)
```

AST · строки 983–999

```
985 Объявляет — const int32 Index = Properties.View().IndexOfByPredicate([InKey](const TSharedPtr<IDatasmithKeyValueProperty>& Property){ return Property.IsValid() && FCString::Stricmp(Property->GetName(), InKey) == 0; });
989 Если (Index == INDEX_NONE)
991   Объявляет — TSharedPtr<IDatasmithKeyValueProperty> Property = MakeShared<FDatasmithKeyValuePropertyImpl>(InKey);
992   Вызывает Property->SetPropertyType(InType)
993   Вызывает Property->SetValue(InValue)
995   Возвращает Properties.Add( Property )
998 Возвращает INDEX_NONE
```

<a id="sym-1278705"></a>

## FDatasmithCustomActorElementImpl::AddPropertyInternal::__anon1e556cb90302

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 985 · function

```
FDatasmithCustomActorElementImpl::AddPropertyInternal::__anon1e556cb90302(const TSharedPtr<IDatasmithKeyValueProperty>& Property)
```

Лямбда AST · строки 985–987

```
985 Захват лямбды — [InKey]
986 Возвращает Property.IsValid() && FCString::Stricmp(Property->GetName(), InKey) == 0
```

<a id="sym-1278706"></a>

## FDatasmithLandscapeElementImpl::FDatasmithLandscapeElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1010 · function

```
FDatasmithLandscapeElementImpl::FDatasmithLandscapeElementImpl(const TCHAR * InName)
```

AST · строки 1010–1020

```
1011 Инициализирует — : FDatasmithActorElementImpl(InName, EDatasmithElementType::Landscape)
1013 Вызывает SetScale( 100.f, 100.f, 100.f, true )
1015 Вызывает RegisterReferenceProxy(Material, "Material" )
1016 Вызывает RegisterReferenceProxy(Heightmap, "Heightmap" )
1018 Вызывает Store.RegisterParameter(HeightmapFilePath, "HeightmapFilePath" )
1019 Вызывает Store.RegisterParameter(MaterialPathName, "MaterialPathName" )
```

<a id="sym-1278707"></a>

## FDatasmithLandscapeElementImpl::SetHeightmap

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1022 · function

```
void FDatasmithLandscapeElementImpl::SetHeightmap(const TCHAR * InFilePath)
```

Выполняет присваивание HeightmapFilePath из InFilePath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1022–1022

```
1022 Записывает в HeightmapFilePath значение InFilePath
```

<a id="sym-1278708"></a>

## FDatasmithLandscapeElementImpl::GetHeightmap

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1023 · function

```
const TCHAR * FDatasmithLandscapeElementImpl::GetHeightmap() const
```

AST · строки 1023–1023

```
1023 Возвращает *(FString&)HeightmapFilePath
```

<a id="sym-1278709"></a>

## FDatasmithLandscapeElementImpl::SetMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1025 · function

```
void FDatasmithLandscapeElementImpl::SetMaterial(const TCHAR * InMaterialPathName)
```

Выполняет присваивание MaterialPathName из InMaterialPathName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1025–1025

```
1025 Записывает в MaterialPathName значение InMaterialPathName
```

<a id="sym-1278710"></a>

## FDatasmithLandscapeElementImpl::GetMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1026 · function

```
const TCHAR * FDatasmithLandscapeElementImpl::GetMaterial() const
```

AST · строки 1026–1026

```
1026 Возвращает *(FString&)MaterialPathName
```

<a id="sym-1278711"></a>

## FDatasmithClothActorElementImpl::FDatasmithClothActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1042 · prototype

```
FDatasmithClothActorElementImpl::FDatasmithClothActorElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278469)

<a id="sym-1278712"></a>

## FDatasmithClothActorElementImpl::SetCloth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1044 · function

```
void FDatasmithClothActorElementImpl::SetCloth(const TCHAR * InCloth)
```

Выполняет присваивание Cloth из InCloth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1044–1044

```
1044 Записывает в Cloth значение InCloth
```

<a id="sym-1278713"></a>

## FDatasmithClothActorElementImpl::GetCloth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1045 · function

```
const TCHAR * FDatasmithClothActorElementImpl::GetCloth() const
```

AST · строки 1045–1045

```
1045 Возвращает *(FString&)Cloth
```

<a id="sym-1278714"></a>

## FDatasmithEnvironmentElementImpl::FDatasmithEnvironmentElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1056 · prototype

```
FDatasmithEnvironmentElementImpl::FDatasmithEnvironmentElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278357)

<a id="sym-1278715"></a>

## FDatasmithEnvironmentElementImpl::GetEnvironmentComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1058 · prototype

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithEnvironmentElementImpl::GetEnvironmentComp()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278358)

<a id="sym-1278716"></a>

## FDatasmithEnvironmentElementImpl::GetEnvironmentComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1059 · prototype

```
const TSharedPtr<IDatasmithCompositeTexture> & FDatasmithEnvironmentElementImpl::GetEnvironmentComp() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278359)

<a id="sym-1278717"></a>

## FDatasmithEnvironmentElementImpl::SetEnvironmentComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1061 · prototype

```
void FDatasmithEnvironmentElementImpl::SetEnvironmentComp(const TSharedPtr<IDatasmithCompositeTexture> & InEnvironmentComp)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278360)

<a id="sym-1278718"></a>

## FDatasmithEnvironmentElementImpl::GetIsIlluminationMap

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1062 · prototype

```
bool FDatasmithEnvironmentElementImpl::GetIsIlluminationMap() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278361)

<a id="sym-1278719"></a>

## FDatasmithEnvironmentElementImpl::SetIsIlluminationMap

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1063 · prototype

```
void FDatasmithEnvironmentElementImpl::SetIsIlluminationMap(bool bInIsIlluminationMap)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278362)

<a id="sym-1278720"></a>

## FDatasmithTextureElementImpl::FDatasmithTextureElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1073 · prototype

```
FDatasmithTextureElementImpl::FDatasmithTextureElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278363)

<a id="sym-1278721"></a>

## FDatasmithTextureElementImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1075 · prototype

```
FMD5Hash FDatasmithTextureElementImpl::CalculateElementHash(bool bForce)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278364)

<a id="sym-1278722"></a>

## FDatasmithTextureElementImpl::GetFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1077 · prototype

```
const TCHAR * FDatasmithTextureElementImpl::GetFile() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278365)

<a id="sym-1278723"></a>

## FDatasmithTextureElementImpl::SetFile

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1078 · prototype

```
void FDatasmithTextureElementImpl::SetFile(const TCHAR * InFile)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278366)

<a id="sym-1278724"></a>

## FDatasmithTextureElementImpl::SetData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1080 · prototype

```
void FDatasmithTextureElementImpl::SetData(const uint8 * InData,uint32 InDataSize,EDatasmithTextureFormat InFormat)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278368)

<a id="sym-1278725"></a>

## FDatasmithTextureElementImpl::GetData

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1081 · prototype

```
const uint8 * FDatasmithTextureElementImpl::GetData(uint32 & OutDataSize,EDatasmithTextureFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278369)

<a id="sym-1278726"></a>

## FDatasmithTextureElementImpl::GetFileHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1083 · function

```
FMD5Hash FDatasmithTextureElementImpl::GetFileHash() const
```

AST · строки 1083–1083

```
1083 Возвращает FileHash
```

<a id="sym-1278727"></a>

## FDatasmithTextureElementImpl::SetFileHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1084 · function

```
void FDatasmithTextureElementImpl::SetFileHash(FMD5Hash Hash)
```

Выполняет присваивание FileHash из Hash. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1084–1084

```
1084 Записывает в FileHash значение Hash
```

<a id="sym-1278728"></a>

## FDatasmithTextureElementImpl::GetTextureMode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1086 · prototype

```
EDatasmithTextureMode FDatasmithTextureElementImpl::GetTextureMode() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278367)

<a id="sym-1278729"></a>

## FDatasmithTextureElementImpl::SetTextureMode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1087 · prototype

```
void FDatasmithTextureElementImpl::SetTextureMode(EDatasmithTextureMode InMode)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278370)

<a id="sym-1278730"></a>

## FDatasmithTextureElementImpl::GetTextureFilter

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1089 · prototype

```
EDatasmithTextureFilter FDatasmithTextureElementImpl::GetTextureFilter() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278371)

<a id="sym-1278731"></a>

## FDatasmithTextureElementImpl::SetTextureFilter

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1090 · prototype

```
void FDatasmithTextureElementImpl::SetTextureFilter(EDatasmithTextureFilter InFilter)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278372)

<a id="sym-1278732"></a>

## FDatasmithTextureElementImpl::GetTextureAddressX

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1092 · prototype

```
EDatasmithTextureAddress FDatasmithTextureElementImpl::GetTextureAddressX() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278373)

<a id="sym-1278733"></a>

## FDatasmithTextureElementImpl::SetTextureAddressX

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1093 · prototype

```
void FDatasmithTextureElementImpl::SetTextureAddressX(EDatasmithTextureAddress InMode)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278374)

<a id="sym-1278734"></a>

## FDatasmithTextureElementImpl::GetTextureAddressY

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1095 · prototype

```
EDatasmithTextureAddress FDatasmithTextureElementImpl::GetTextureAddressY() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278375)

<a id="sym-1278735"></a>

## FDatasmithTextureElementImpl::SetTextureAddressY

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1096 · prototype

```
void FDatasmithTextureElementImpl::SetTextureAddressY(EDatasmithTextureAddress InMode)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278376)

<a id="sym-1278736"></a>

## FDatasmithTextureElementImpl::GetAllowResize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1098 · prototype

```
bool FDatasmithTextureElementImpl::GetAllowResize() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278377)

<a id="sym-1278737"></a>

## FDatasmithTextureElementImpl::SetAllowResize

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1099 · prototype

```
void FDatasmithTextureElementImpl::SetAllowResize(bool bInAllowResize)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278378)

<a id="sym-1278738"></a>

## FDatasmithTextureElementImpl::GetRGBCurve

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1101 · prototype

```
float FDatasmithTextureElementImpl::GetRGBCurve() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278379)

<a id="sym-1278739"></a>

## FDatasmithTextureElementImpl::SetRGBCurve

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1102 · prototype

```
void FDatasmithTextureElementImpl::SetRGBCurve(float InRGBCurve)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278380)

<a id="sym-1278740"></a>

## FDatasmithTextureElementImpl::GetSRGB

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1104 · prototype

```
EDatasmithColorSpace FDatasmithTextureElementImpl::GetSRGB() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278381)

<a id="sym-1278741"></a>

## FDatasmithTextureElementImpl::SetSRGB

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1105 · prototype

```
void FDatasmithTextureElementImpl::SetSRGB(EDatasmithColorSpace Option)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278382)

<a id="sym-1278742"></a>

## FDatasmithShaderElementImpl::FDatasmithShaderElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1128 · prototype

```
FDatasmithShaderElementImpl::FDatasmithShaderElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278383)

<a id="sym-1278743"></a>

## FDatasmithShaderElementImpl::GetIOR

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1130 · function

```
double FDatasmithShaderElementImpl::GetIOR() const
```

AST · строки 1130–1130

```
1130 Возвращает IOR
```

<a id="sym-1278744"></a>

## FDatasmithShaderElementImpl::SetIOR

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1131 · function

```
void FDatasmithShaderElementImpl::SetIOR(double InValue)
```

Выполняет присваивание IOR из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1131–1131

```
1131 Записывает в IOR значение InValue
```

<a id="sym-1278745"></a>

## FDatasmithShaderElementImpl::GetIORk

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1133 · function

```
double FDatasmithShaderElementImpl::GetIORk() const
```

AST · строки 1133–1133

```
1133 Возвращает IORk
```

<a id="sym-1278746"></a>

## FDatasmithShaderElementImpl::SetIORk

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1134 · function

```
void FDatasmithShaderElementImpl::SetIORk(double InValue)
```

Выполняет присваивание IORk из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1134–1134

```
1134 Записывает в IORk значение InValue
```

<a id="sym-1278747"></a>

## FDatasmithShaderElementImpl::GetIORRefra

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1136 · function

```
double FDatasmithShaderElementImpl::GetIORRefra() const
```

AST · строки 1136–1136

```
1136 Возвращает IORRefra
```

<a id="sym-1278748"></a>

## FDatasmithShaderElementImpl::SetIORRefra

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1137 · function

```
void FDatasmithShaderElementImpl::SetIORRefra(double Value)
```

Выполняет присваивание IORRefra из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1137–1137

```
1137 Записывает в IORRefra значение Value
```

<a id="sym-1278749"></a>

## FDatasmithShaderElementImpl::GetBumpAmount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1139 · function

```
double FDatasmithShaderElementImpl::GetBumpAmount() const
```

AST · строки 1139–1139

```
1139 Возвращает BumpAmount
```

<a id="sym-1278750"></a>

## FDatasmithShaderElementImpl::SetBumpAmount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1140 · function

```
void FDatasmithShaderElementImpl::SetBumpAmount(double InValue)
```

Выполняет присваивание BumpAmount из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1140–1140

```
1140 Записывает в BumpAmount значение InValue
```

<a id="sym-1278751"></a>

## FDatasmithShaderElementImpl::GetTwoSided

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1142 · function

```
bool FDatasmithShaderElementImpl::GetTwoSided() const
```

AST · строки 1142–1142

```
1142 Возвращает bTwoSided
```

<a id="sym-1278752"></a>

## FDatasmithShaderElementImpl::SetTwoSided

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1143 · function

```
void FDatasmithShaderElementImpl::SetTwoSided(bool InValue)
```

Выполняет присваивание bTwoSided из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1143–1143

```
1143 Записывает в bTwoSided значение InValue
```

<a id="sym-1278753"></a>

## FDatasmithShaderElementImpl::GetDiffuseColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1145 · function

```
FLinearColor FDatasmithShaderElementImpl::GetDiffuseColor() const
```

AST · строки 1145–1145

```
1145 Возвращает DiffuseColor
```

<a id="sym-1278754"></a>

## FDatasmithShaderElementImpl::SetDiffuseColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1146 · function

```
void FDatasmithShaderElementImpl::SetDiffuseColor(FLinearColor InValue)
```

Выполняет присваивание DiffuseColor из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1146–1146

```
1146 Записывает в DiffuseColor значение InValue
```

<a id="sym-1278755"></a>

## FDatasmithShaderElementImpl::GetDiffuseTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1148 · function

```
const TCHAR * FDatasmithShaderElementImpl::GetDiffuseTexture() const
```

AST · строки 1148–1148

```
1148 Возвращает *DiffuseTexture
```

<a id="sym-1278756"></a>

## FDatasmithShaderElementImpl::SetDiffuseTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1149 · function

```
void FDatasmithShaderElementImpl::SetDiffuseTexture(const TCHAR * InValue)
```

Выполняет присваивание DiffuseTexture из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1149–1149

```
1149 Записывает в DiffuseTexture значение InValue
```

<a id="sym-1278757"></a>

## FDatasmithShaderElementImpl::GetDiffTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1151 · function

```
FDatasmithTextureSampler FDatasmithShaderElementImpl::GetDiffTextureSampler() const
```

AST · строки 1151–1151

```
1151 Возвращает DiffSampler
```

<a id="sym-1278758"></a>

## FDatasmithShaderElementImpl::SetDiffTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1152 · function

```
void FDatasmithShaderElementImpl::SetDiffTextureSampler(FDatasmithTextureSampler InValue)
```

Выполняет присваивание DiffSampler из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1152–1152

```
1152 Записывает в DiffSampler значение InValue
```

<a id="sym-1278759"></a>

## FDatasmithShaderElementImpl::GetDiffuseComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1154 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetDiffuseComp()
```

Границы Ctags · строки 1154–1154

```
1154 Возвращает DiffuseComp
```

<a id="sym-1278760"></a>

## FDatasmithShaderElementImpl::GetDiffuseComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1155 · function

```
const TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetDiffuseComp() const
```

Границы Ctags · строки 1155–1155

```
1155 Возвращает DiffuseComp
```

<a id="sym-1278761"></a>

## FDatasmithShaderElementImpl::SetDiffuseComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1156 · function

```
void FDatasmithShaderElementImpl::SetDiffuseComp(const TSharedPtr<IDatasmithCompositeTexture> & InValue)
```

Выполняет присваивание DiffuseComp из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1156–1156

```
1156 Записывает в DiffuseComp значение InValue
```

<a id="sym-1278762"></a>

## FDatasmithShaderElementImpl::GetReflectanceColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1158 · function

```
FLinearColor FDatasmithShaderElementImpl::GetReflectanceColor() const
```

AST · строки 1158–1158

```
1158 Возвращает ReflectanceColor
```

<a id="sym-1278763"></a>

## FDatasmithShaderElementImpl::SetReflectanceColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1159 · function

```
void FDatasmithShaderElementImpl::SetReflectanceColor(FLinearColor InValue)
```

Выполняет присваивание ReflectanceColor из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1159–1159

```
1159 Записывает в ReflectanceColor значение InValue
```

<a id="sym-1278764"></a>

## FDatasmithShaderElementImpl::GetReflectanceTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1161 · function

```
const TCHAR * FDatasmithShaderElementImpl::GetReflectanceTexture() const
```

AST · строки 1161–1161

```
1161 Возвращает *ReflectanceTexture
```

<a id="sym-1278765"></a>

## FDatasmithShaderElementImpl::SetReflectanceTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1162 · function

```
void FDatasmithShaderElementImpl::SetReflectanceTexture(const TCHAR * InValue)
```

Выполняет присваивание ReflectanceTexture из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1162–1162

```
1162 Записывает в ReflectanceTexture значение InValue
```

<a id="sym-1278766"></a>

## FDatasmithShaderElementImpl::GetRefleTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1164 · function

```
FDatasmithTextureSampler FDatasmithShaderElementImpl::GetRefleTextureSampler() const
```

AST · строки 1164–1164

```
1164 Возвращает RefleSampler
```

<a id="sym-1278767"></a>

## FDatasmithShaderElementImpl::SetRefleTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1165 · function

```
void FDatasmithShaderElementImpl::SetRefleTextureSampler(FDatasmithTextureSampler InValue)
```

Выполняет присваивание RefleSampler из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1165–1165

```
1165 Записывает в RefleSampler значение InValue
```

<a id="sym-1278768"></a>

## FDatasmithShaderElementImpl::GetRefleComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1167 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetRefleComp()
```

Границы Ctags · строки 1167–1167

```
1167 Возвращает RefleComp
```

<a id="sym-1278769"></a>

## FDatasmithShaderElementImpl::GetRefleComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1168 · function

```
const TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetRefleComp() const
```

Границы Ctags · строки 1168–1168

```
1168 Возвращает RefleComp
```

<a id="sym-1278770"></a>

## FDatasmithShaderElementImpl::SetRefleComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1169 · function

```
void FDatasmithShaderElementImpl::SetRefleComp(const TSharedPtr<IDatasmithCompositeTexture> & InValue)
```

Выполняет присваивание RefleComp из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1169–1169

```
1169 Записывает в RefleComp значение InValue
```

<a id="sym-1278771"></a>

## FDatasmithShaderElementImpl::GetRoughness

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1171 · function

```
double FDatasmithShaderElementImpl::GetRoughness() const
```

AST · строки 1171–1171

```
1171 Возвращает Roughness
```

<a id="sym-1278772"></a>

## FDatasmithShaderElementImpl::SetRoughness

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1172 · function

```
void FDatasmithShaderElementImpl::SetRoughness(double InValue)
```

Выполняет присваивание Roughness из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1172–1172

```
1172 Записывает в Roughness значение InValue
```

<a id="sym-1278773"></a>

## FDatasmithShaderElementImpl::GetRoughnessTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1174 · function

```
const TCHAR * FDatasmithShaderElementImpl::GetRoughnessTexture() const
```

AST · строки 1174–1174

```
1174 Возвращает *RoughnessTexture
```

<a id="sym-1278774"></a>

## FDatasmithShaderElementImpl::SetRoughnessTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1175 · function

```
void FDatasmithShaderElementImpl::SetRoughnessTexture(const TCHAR * InValue)
```

Выполняет присваивание RoughnessTexture из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1175–1175

```
1175 Записывает в RoughnessTexture значение InValue
```

<a id="sym-1278775"></a>

## FDatasmithShaderElementImpl::GetRoughnessComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1177 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetRoughnessComp()
```

Границы Ctags · строки 1177–1177

```
1177 Возвращает RoughnessComp
```

<a id="sym-1278776"></a>

## FDatasmithShaderElementImpl::GetRoughnessComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1178 · function

```
const TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetRoughnessComp() const
```

Границы Ctags · строки 1178–1178

```
1178 Возвращает RoughnessComp
```

<a id="sym-1278777"></a>

## FDatasmithShaderElementImpl::SetRoughnessComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1179 · function

```
void FDatasmithShaderElementImpl::SetRoughnessComp(const TSharedPtr<IDatasmithCompositeTexture> & InValue)
```

Выполняет присваивание RoughnessComp из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1179–1179

```
1179 Записывает в RoughnessComp значение InValue
```

<a id="sym-1278778"></a>

## FDatasmithShaderElementImpl::GetRoughTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1181 · function

```
FDatasmithTextureSampler FDatasmithShaderElementImpl::GetRoughTextureSampler() const
```

AST · строки 1181–1181

```
1181 Возвращает RoughSampler
```

<a id="sym-1278779"></a>

## FDatasmithShaderElementImpl::SetRoughTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1182 · function

```
void FDatasmithShaderElementImpl::SetRoughTextureSampler(FDatasmithTextureSampler InValue)
```

Выполняет присваивание RoughSampler из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1182–1182

```
1182 Записывает в RoughSampler значение InValue
```

<a id="sym-1278780"></a>

## FDatasmithShaderElementImpl::GetNormalTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1184 · function

```
const TCHAR * FDatasmithShaderElementImpl::GetNormalTexture() const
```

AST · строки 1184–1184

```
1184 Возвращает *NormalTexture
```

<a id="sym-1278781"></a>

## FDatasmithShaderElementImpl::SetNormalTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1185 · function

```
void FDatasmithShaderElementImpl::SetNormalTexture(const TCHAR * InValue)
```

Выполняет присваивание NormalTexture из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1185–1185

```
1185 Записывает в NormalTexture значение InValue
```

<a id="sym-1278782"></a>

## FDatasmithShaderElementImpl::GetNormalTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1187 · function

```
FDatasmithTextureSampler FDatasmithShaderElementImpl::GetNormalTextureSampler() const
```

AST · строки 1187–1187

```
1187 Возвращает NormalSampler
```

<a id="sym-1278783"></a>

## FDatasmithShaderElementImpl::SetNormalTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1188 · function

```
void FDatasmithShaderElementImpl::SetNormalTextureSampler(FDatasmithTextureSampler InValue)
```

Выполняет присваивание NormalSampler из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1188–1188

```
1188 Записывает в NormalSampler значение InValue
```

<a id="sym-1278784"></a>

## FDatasmithShaderElementImpl::GetNormalComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1190 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetNormalComp()
```

Границы Ctags · строки 1190–1190

```
1190 Возвращает NormalComp
```

<a id="sym-1278785"></a>

## FDatasmithShaderElementImpl::GetNormalComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1191 · function

```
const TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetNormalComp() const
```

Границы Ctags · строки 1191–1191

```
1191 Возвращает NormalComp
```

<a id="sym-1278786"></a>

## FDatasmithShaderElementImpl::SetNormalComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1192 · function

```
void FDatasmithShaderElementImpl::SetNormalComp(const TSharedPtr<IDatasmithCompositeTexture> & InValue)
```

Выполняет присваивание NormalComp из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1192–1192

```
1192 Записывает в NormalComp значение InValue
```

<a id="sym-1278787"></a>

## FDatasmithShaderElementImpl::GetBumpTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1194 · function

```
const TCHAR * FDatasmithShaderElementImpl::GetBumpTexture() const
```

AST · строки 1194–1194

```
1194 Возвращает *BumpTexture
```

<a id="sym-1278788"></a>

## FDatasmithShaderElementImpl::SetBumpTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1195 · function

```
void FDatasmithShaderElementImpl::SetBumpTexture(const TCHAR * Value)
```

Выполняет присваивание BumpTexture из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1195–1195

```
1195 Записывает в BumpTexture значение Value
```

<a id="sym-1278789"></a>

## FDatasmithShaderElementImpl::GetBumpTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1197 · function

```
FDatasmithTextureSampler FDatasmithShaderElementImpl::GetBumpTextureSampler() const
```

AST · строки 1197–1197

```
1197 Возвращает BumpSampler
```

<a id="sym-1278790"></a>

## FDatasmithShaderElementImpl::SetBumpTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1198 · function

```
void FDatasmithShaderElementImpl::SetBumpTextureSampler(FDatasmithTextureSampler InValue)
```

Выполняет присваивание BumpSampler из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1198–1198

```
1198 Записывает в BumpSampler значение InValue
```

<a id="sym-1278791"></a>

## FDatasmithShaderElementImpl::GetBumpComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1200 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetBumpComp()
```

Границы Ctags · строки 1200–1200

```
1200 Возвращает BumpComp
```

<a id="sym-1278792"></a>

## FDatasmithShaderElementImpl::GetBumpComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1201 · function

```
const TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetBumpComp() const
```

Границы Ctags · строки 1201–1201

```
1201 Возвращает BumpComp
```

<a id="sym-1278793"></a>

## FDatasmithShaderElementImpl::SetBumpComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1202 · function

```
void FDatasmithShaderElementImpl::SetBumpComp(const TSharedPtr<IDatasmithCompositeTexture> & InValue)
```

Выполняет присваивание BumpComp из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1202–1202

```
1202 Записывает в BumpComp значение InValue
```

<a id="sym-1278794"></a>

## FDatasmithShaderElementImpl::GetTransparencyColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1204 · function

```
FLinearColor FDatasmithShaderElementImpl::GetTransparencyColor() const
```

AST · строки 1204–1204

```
1204 Возвращает TransparencyColor
```

<a id="sym-1278795"></a>

## FDatasmithShaderElementImpl::SetTransparencyColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1205 · function

```
void FDatasmithShaderElementImpl::SetTransparencyColor(FLinearColor InValue)
```

Выполняет присваивание TransparencyColor из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1205–1205

```
1205 Записывает в TransparencyColor значение InValue
```

<a id="sym-1278796"></a>

## FDatasmithShaderElementImpl::GetTransparencyTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1207 · function

```
const TCHAR * FDatasmithShaderElementImpl::GetTransparencyTexture() const
```

AST · строки 1207–1207

```
1207 Возвращает *TransparencyTexture
```

<a id="sym-1278797"></a>

## FDatasmithShaderElementImpl::SetTransparencyTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1208 · function

```
void FDatasmithShaderElementImpl::SetTransparencyTexture(const TCHAR * InValue)
```

Выполняет присваивание TransparencyTexture из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1208–1208

```
1208 Записывает в TransparencyTexture значение InValue
```

<a id="sym-1278798"></a>

## FDatasmithShaderElementImpl::GetTransTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1210 · function

```
FDatasmithTextureSampler FDatasmithShaderElementImpl::GetTransTextureSampler() const
```

AST · строки 1210–1210

```
1210 Возвращает TransSampler
```

<a id="sym-1278799"></a>

## FDatasmithShaderElementImpl::SetTransTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1211 · function

```
void FDatasmithShaderElementImpl::SetTransTextureSampler(FDatasmithTextureSampler InValue)
```

Выполняет присваивание TransSampler из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1211–1211

```
1211 Записывает в TransSampler значение InValue
```

<a id="sym-1278800"></a>

## FDatasmithShaderElementImpl::GetTransComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1213 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetTransComp()
```

Границы Ctags · строки 1213–1213

```
1213 Возвращает TransComp
```

<a id="sym-1278801"></a>

## FDatasmithShaderElementImpl::GetTransComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1214 · function

```
const TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetTransComp() const
```

Границы Ctags · строки 1214–1214

```
1214 Возвращает TransComp
```

<a id="sym-1278802"></a>

## FDatasmithShaderElementImpl::SetTransComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1215 · function

```
void FDatasmithShaderElementImpl::SetTransComp(const TSharedPtr<IDatasmithCompositeTexture> & InValue)
```

Выполняет присваивание TransComp из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1215–1215

```
1215 Записывает в TransComp значение InValue
```

<a id="sym-1278803"></a>

## FDatasmithShaderElementImpl::GetMaskTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1217 · function

```
const TCHAR * FDatasmithShaderElementImpl::GetMaskTexture() const
```

AST · строки 1217–1217

```
1217 Возвращает *MaskTexture
```

<a id="sym-1278804"></a>

## FDatasmithShaderElementImpl::SetMaskTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1218 · function

```
void FDatasmithShaderElementImpl::SetMaskTexture(const TCHAR * InValue)
```

Выполняет присваивание MaskTexture из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1218–1218

```
1218 Записывает в MaskTexture значение InValue
```

<a id="sym-1278805"></a>

## FDatasmithShaderElementImpl::GetMaskTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1220 · function

```
FDatasmithTextureSampler FDatasmithShaderElementImpl::GetMaskTextureSampler() const
```

AST · строки 1220–1220

```
1220 Возвращает MaskSampler
```

<a id="sym-1278806"></a>

## FDatasmithShaderElementImpl::SetMaskTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1221 · function

```
void FDatasmithShaderElementImpl::SetMaskTextureSampler(FDatasmithTextureSampler InValue)
```

Выполняет присваивание MaskSampler из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1221–1221

```
1221 Записывает в MaskSampler значение InValue
```

<a id="sym-1278807"></a>

## FDatasmithShaderElementImpl::GetMaskComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1223 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetMaskComp()
```

Границы Ctags · строки 1223–1223

```
1223 Возвращает MaskComp
```

<a id="sym-1278808"></a>

## FDatasmithShaderElementImpl::GetMaskComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1224 · function

```
const TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetMaskComp() const
```

Границы Ctags · строки 1224–1224

```
1224 Возвращает MaskComp
```

<a id="sym-1278809"></a>

## FDatasmithShaderElementImpl::SetMaskComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1225 · function

```
void FDatasmithShaderElementImpl::SetMaskComp(const TSharedPtr<IDatasmithCompositeTexture> & InValue)
```

Выполняет присваивание MaskComp из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1225–1225

```
1225 Записывает в MaskComp значение InValue
```

<a id="sym-1278810"></a>

## FDatasmithShaderElementImpl::GetMetal

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1227 · function

```
double FDatasmithShaderElementImpl::GetMetal() const
```

AST · строки 1227–1227

```
1227 Возвращает Metal
```

<a id="sym-1278811"></a>

## FDatasmithShaderElementImpl::SetMetal

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1228 · function

```
void FDatasmithShaderElementImpl::SetMetal(double InValue)
```

Выполняет присваивание Metal из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1228–1228

```
1228 Записывает в Metal значение InValue
```

<a id="sym-1278812"></a>

## FDatasmithShaderElementImpl::GetMetalTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1230 · function

```
const TCHAR * FDatasmithShaderElementImpl::GetMetalTexture() const
```

AST · строки 1230–1230

```
1230 Возвращает *MetalTexture
```

<a id="sym-1278813"></a>

## FDatasmithShaderElementImpl::SetMetalTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1231 · function

```
void FDatasmithShaderElementImpl::SetMetalTexture(const TCHAR * InValue)
```

Выполняет присваивание MetalTexture из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1231–1231

```
1231 Записывает в MetalTexture значение InValue
```

<a id="sym-1278814"></a>

## FDatasmithShaderElementImpl::GetMetalTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1233 · function

```
FDatasmithTextureSampler FDatasmithShaderElementImpl::GetMetalTextureSampler() const
```

AST · строки 1233–1233

```
1233 Возвращает MetalSampler
```

<a id="sym-1278815"></a>

## FDatasmithShaderElementImpl::SetMetalTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1234 · function

```
void FDatasmithShaderElementImpl::SetMetalTextureSampler(FDatasmithTextureSampler InValue)
```

Выполняет присваивание MetalSampler из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1234–1234

```
1234 Записывает в MetalSampler значение InValue
```

<a id="sym-1278816"></a>

## FDatasmithShaderElementImpl::GetMetalComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1236 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetMetalComp()
```

Границы Ctags · строки 1236–1236

```
1236 Возвращает MetalComp
```

<a id="sym-1278817"></a>

## FDatasmithShaderElementImpl::GetMetalComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1237 · function

```
const TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetMetalComp() const
```

Границы Ctags · строки 1237–1237

```
1237 Возвращает MetalComp
```

<a id="sym-1278818"></a>

## FDatasmithShaderElementImpl::SetMetalComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1238 · function

```
void FDatasmithShaderElementImpl::SetMetalComp(const TSharedPtr<IDatasmithCompositeTexture> & Value)
```

Выполняет присваивание MetalComp из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1238–1238

```
1238 Записывает в MetalComp значение Value
```

<a id="sym-1278819"></a>

## FDatasmithShaderElementImpl::GetEmitTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1240 · function

```
const TCHAR * FDatasmithShaderElementImpl::GetEmitTexture() const
```

AST · строки 1240–1240

```
1240 Возвращает *EmitTexture
```

<a id="sym-1278820"></a>

## FDatasmithShaderElementImpl::SetEmitTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1241 · function

```
void FDatasmithShaderElementImpl::SetEmitTexture(const TCHAR * InValue)
```

Выполняет присваивание EmitTexture из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1241–1241

```
1241 Записывает в EmitTexture значение InValue
```

<a id="sym-1278821"></a>

## FDatasmithShaderElementImpl::GetEmitTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1243 · function

```
FDatasmithTextureSampler FDatasmithShaderElementImpl::GetEmitTextureSampler() const
```

AST · строки 1243–1243

```
1243 Возвращает EmitSampler
```

<a id="sym-1278822"></a>

## FDatasmithShaderElementImpl::SetEmitTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1244 · function

```
void FDatasmithShaderElementImpl::SetEmitTextureSampler(FDatasmithTextureSampler InValue)
```

Выполняет присваивание EmitSampler из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1244–1244

```
1244 Записывает в EmitSampler значение InValue
```

<a id="sym-1278823"></a>

## FDatasmithShaderElementImpl::GetEmitColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1246 · function

```
FLinearColor FDatasmithShaderElementImpl::GetEmitColor() const
```

AST · строки 1246–1246

```
1246 Возвращает EmitColor
```

<a id="sym-1278824"></a>

## FDatasmithShaderElementImpl::SetEmitColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1247 · function

```
void FDatasmithShaderElementImpl::SetEmitColor(FLinearColor InValue)
```

Выполняет присваивание EmitColor из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1247–1247

```
1247 Записывает в EmitColor значение InValue
```

<a id="sym-1278825"></a>

## FDatasmithShaderElementImpl::GetEmitTemperature

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1249 · function

```
double FDatasmithShaderElementImpl::GetEmitTemperature() const
```

AST · строки 1249–1249

```
1249 Возвращает EmitTemperature
```

<a id="sym-1278826"></a>

## FDatasmithShaderElementImpl::SetEmitTemperature

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1250 · function

```
void FDatasmithShaderElementImpl::SetEmitTemperature(double InValue)
```

Выполняет присваивание EmitTemperature из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1250–1250

```
1250 Записывает в EmitTemperature значение InValue
```

<a id="sym-1278827"></a>

## FDatasmithShaderElementImpl::GetEmitPower

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1252 · function

```
double FDatasmithShaderElementImpl::GetEmitPower() const
```

AST · строки 1252–1252

```
1252 Возвращает EmitPower
```

<a id="sym-1278828"></a>

## FDatasmithShaderElementImpl::SetEmitPower

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1253 · function

```
void FDatasmithShaderElementImpl::SetEmitPower(double InValue)
```

Выполняет присваивание EmitPower из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1253–1253

```
1253 Записывает в EmitPower значение InValue
```

<a id="sym-1278829"></a>

## FDatasmithShaderElementImpl::GetEmitComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1255 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetEmitComp()
```

Границы Ctags · строки 1255–1255

```
1255 Возвращает EmitComp
```

<a id="sym-1278830"></a>

## FDatasmithShaderElementImpl::GetEmitComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1256 · function

```
const TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetEmitComp() const
```

Границы Ctags · строки 1256–1256

```
1256 Возвращает EmitComp
```

<a id="sym-1278831"></a>

## FDatasmithShaderElementImpl::SetEmitComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1257 · function

```
void FDatasmithShaderElementImpl::SetEmitComp(const TSharedPtr<IDatasmithCompositeTexture> & InValue)
```

Выполняет присваивание EmitComp из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1257–1257

```
1257 Записывает в EmitComp значение InValue
```

<a id="sym-1278832"></a>

## FDatasmithShaderElementImpl::GetLightOnly

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1259 · function

```
bool FDatasmithShaderElementImpl::GetLightOnly() const
```

AST · строки 1259–1259

```
1259 Возвращает bLightOnly
```

<a id="sym-1278833"></a>

## FDatasmithShaderElementImpl::SetLightOnly

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1260 · function

```
void FDatasmithShaderElementImpl::SetLightOnly(bool InValue)
```

Выполняет присваивание bLightOnly из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1260–1260

```
1260 Записывает в bLightOnly значение InValue
```

<a id="sym-1278834"></a>

## FDatasmithShaderElementImpl::GetWeightColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1262 · function

```
FLinearColor FDatasmithShaderElementImpl::GetWeightColor() const
```

AST · строки 1262–1262

```
1262 Возвращает WeightColor
```

<a id="sym-1278835"></a>

## FDatasmithShaderElementImpl::SetWeightColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1263 · function

```
void FDatasmithShaderElementImpl::SetWeightColor(FLinearColor InValue)
```

Выполняет присваивание WeightColor из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1263–1263

```
1263 Записывает в WeightColor значение InValue
```

<a id="sym-1278836"></a>

## FDatasmithShaderElementImpl::GetWeightTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1265 · function

```
const TCHAR * FDatasmithShaderElementImpl::GetWeightTexture() const
```

AST · строки 1265–1265

```
1265 Возвращает *WeightTexture
```

<a id="sym-1278837"></a>

## FDatasmithShaderElementImpl::SetWeightTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1266 · function

```
void FDatasmithShaderElementImpl::SetWeightTexture(const TCHAR * InValue)
```

Выполняет присваивание WeightTexture из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1266–1266

```
1266 Записывает в WeightTexture значение InValue
```

<a id="sym-1278838"></a>

## FDatasmithShaderElementImpl::GetWeightTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1268 · function

```
FDatasmithTextureSampler FDatasmithShaderElementImpl::GetWeightTextureSampler() const
```

AST · строки 1268–1268

```
1268 Возвращает WeightSampler
```

<a id="sym-1278839"></a>

## FDatasmithShaderElementImpl::SetWeightTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1269 · function

```
void FDatasmithShaderElementImpl::SetWeightTextureSampler(FDatasmithTextureSampler InValue)
```

Выполняет присваивание WeightSampler из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1269–1269

```
1269 Записывает в WeightSampler значение InValue
```

<a id="sym-1278840"></a>

## FDatasmithShaderElementImpl::GetWeightComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1271 · function

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetWeightComp()
```

Границы Ctags · строки 1271–1271

```
1271 Возвращает WeightComp
```

<a id="sym-1278841"></a>

## FDatasmithShaderElementImpl::GetWeightComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1272 · function

```
const TSharedPtr<IDatasmithCompositeTexture> & FDatasmithShaderElementImpl::GetWeightComp() const
```

Границы Ctags · строки 1272–1272

```
1272 Возвращает WeightComp
```

<a id="sym-1278842"></a>

## FDatasmithShaderElementImpl::SetWeightComp

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1273 · function

```
void FDatasmithShaderElementImpl::SetWeightComp(const TSharedPtr<IDatasmithCompositeTexture> & InValue)
```

Выполняет присваивание WeightComp из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1273–1273

```
1273 Записывает в WeightComp значение InValue
```

<a id="sym-1278843"></a>

## FDatasmithShaderElementImpl::GetWeightValue

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1275 · function

```
double FDatasmithShaderElementImpl::GetWeightValue() const
```

AST · строки 1275–1275

```
1275 Возвращает WeightValue
```

<a id="sym-1278844"></a>

## FDatasmithShaderElementImpl::SetWeightValue

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1276 · function

```
void FDatasmithShaderElementImpl::SetWeightValue(double InValue)
```

Выполняет присваивание WeightValue из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1276–1276

```
1276 Записывает в WeightValue значение InValue
```

<a id="sym-1278845"></a>

## FDatasmithShaderElementImpl::GetBlendMode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1278 · function

```
EDatasmithBlendMode FDatasmithShaderElementImpl::GetBlendMode() const
```

AST · строки 1278–1278

```
1278 Возвращает BlendMode
```

<a id="sym-1278846"></a>

## FDatasmithShaderElementImpl::SetBlendMode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1279 · function

```
void FDatasmithShaderElementImpl::SetBlendMode(EDatasmithBlendMode InValue)
```

Выполняет присваивание BlendMode из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1279–1279

```
1279 Записывает в BlendMode значение InValue
```

<a id="sym-1278847"></a>

## FDatasmithShaderElementImpl::GetIsStackedLayer

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1281 · function

```
bool FDatasmithShaderElementImpl::GetIsStackedLayer() const
```

AST · строки 1281–1281

```
1281 Возвращает bIsStackedLayer
```

<a id="sym-1278848"></a>

## FDatasmithShaderElementImpl::SetIsStackedLayer

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1282 · function

```
void FDatasmithShaderElementImpl::SetIsStackedLayer(bool InValue)
```

Выполняет присваивание bIsStackedLayer из InValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1282–1282

```
1282 Записывает в bIsStackedLayer значение InValue
```

<a id="sym-1278849"></a>

## FDatasmithShaderElementImpl::GetShaderUsage

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1284 · function

```
const EDatasmithShaderUsage FDatasmithShaderElementImpl::GetShaderUsage() const
```

AST · строки 1284–1284

```
1284 Возвращает ShaderUsage
```

<a id="sym-1278850"></a>

## FDatasmithShaderElementImpl::SetShaderUsage

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1285 · function

```
void FDatasmithShaderElementImpl::SetShaderUsage(EDatasmithShaderUsage InShaderUsage)
```

Выполняет присваивание ShaderUsage из InShaderUsage. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1285–1285

```
1285 Записывает в ShaderUsage значение InShaderUsage
```

<a id="sym-1278851"></a>

## FDatasmithShaderElementImpl::GetUseEmissiveForDynamicAreaLighting

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1287 · function

```
const bool FDatasmithShaderElementImpl::GetUseEmissiveForDynamicAreaLighting() const
```

AST · строки 1287–1287

```
1287 Возвращает bUseEmissiveForDynamicAreaLighting
```

<a id="sym-1278852"></a>

## FDatasmithShaderElementImpl::SetUseEmissiveForDynamicAreaLighting

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1288 · function

```
void FDatasmithShaderElementImpl::SetUseEmissiveForDynamicAreaLighting(bool InUseEmissiveForDynamicAreaLighting)
```

Выполняет присваивание bUseEmissiveForDynamicAreaLighting из InUseEmissiveForDynamicAreaLighting. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1288–1288

```
1288 Записывает в bUseEmissiveForDynamicAreaLighting значение InUseEmissiveForDynamicAreaLighting
```

<a id="sym-1278853"></a>

## FDatasmithBaseMaterialElementImpl::FDatasmithBaseMaterialElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1367 · prototype

```
FDatasmithBaseMaterialElementImpl::FDatasmithBaseMaterialElementImpl(const TCHAR * InName,EDatasmithElementType ChildType)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278854)

<a id="sym-1278854"></a>

## FDatasmithBaseMaterialElementImpl::FDatasmithBaseMaterialElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1371 · function

```
FDatasmithBaseMaterialElementImpl::FDatasmithBaseMaterialElementImpl(const TCHAR * InName,EDatasmithElementType ChildType)
```

AST · строки 1371–1374

```
1372 Инициализирует — : FDatasmithElementImpl<T>(InName, EDatasmithElementType::BaseMaterial | ChildType)
1373 Пустое тело функции.
```

<a id="sym-1278855"></a>

## FDatasmithMaterialElementImpl::FDatasmithMaterialElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1379 · prototype

```
FDatasmithMaterialElementImpl::FDatasmithMaterialElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278343)

<a id="sym-1278856"></a>

## FDatasmithMaterialElementImpl::IsSingleShaderMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1381 · prototype

```
bool FDatasmithMaterialElementImpl::IsSingleShaderMaterial() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278344)

<a id="sym-1278857"></a>

## FDatasmithMaterialElementImpl::IsClearCoatMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1382 · prototype

```
bool FDatasmithMaterialElementImpl::IsClearCoatMaterial() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278345)

<a id="sym-1278858"></a>

## FDatasmithMaterialElementImpl::AddShader

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1384 · prototype

```
void FDatasmithMaterialElementImpl::AddShader(const TSharedPtr<IDatasmithShaderElement> & InShader)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278346)

<a id="sym-1278859"></a>

## FDatasmithMaterialElementImpl::GetShadersCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1386 · prototype

```
int32 FDatasmithMaterialElementImpl::GetShadersCount() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278347)

<a id="sym-1278860"></a>

## FDatasmithMaterialElementImpl::GetShader

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1387 · prototype

```
TSharedPtr<IDatasmithShaderElement> & FDatasmithMaterialElementImpl::GetShader(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278348)

<a id="sym-1278861"></a>

## FDatasmithMaterialElementImpl::GetShader

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1388 · prototype

```
const TSharedPtr<IDatasmithShaderElement> & FDatasmithMaterialElementImpl::GetShader(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278349)

<a id="sym-1278862"></a>

## FDatasmithMaterialIntanceElementImpl::FDatasmithMaterialIntanceElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1397 · prototype

```
FDatasmithMaterialIntanceElementImpl::FDatasmithMaterialIntanceElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278350)

<a id="sym-1278863"></a>

## FDatasmithMaterialIntanceElementImpl::GetMaterialType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1399 · function

```
EDatasmithReferenceMaterialType FDatasmithMaterialIntanceElementImpl::GetMaterialType() const
```

AST · строки 1399–1399

```
1399 Возвращает MaterialType
```

<a id="sym-1278864"></a>

## FDatasmithMaterialIntanceElementImpl::SetMaterialType

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1400 · function

```
void FDatasmithMaterialIntanceElementImpl::SetMaterialType(EDatasmithReferenceMaterialType InType)
```

Выполняет присваивание MaterialType из InType. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1400–1400

```
1400 Записывает в MaterialType значение InType
```

<a id="sym-1278865"></a>

## FDatasmithMaterialIntanceElementImpl::GetQuality

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1402 · function

```
EDatasmithReferenceMaterialQuality FDatasmithMaterialIntanceElementImpl::GetQuality() const
```

AST · строки 1402–1402

```
1402 Возвращает Quality
```

<a id="sym-1278866"></a>

## FDatasmithMaterialIntanceElementImpl::SetQuality

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1403 · function

```
void FDatasmithMaterialIntanceElementImpl::SetQuality(EDatasmithReferenceMaterialQuality InQuality)
```

Выполняет присваивание Quality из InQuality. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1403–1403

```
1403 Записывает в Quality значение InQuality
```

<a id="sym-1278867"></a>

## FDatasmithMaterialIntanceElementImpl::GetCustomMaterialPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1405 · function

```
const TCHAR * FDatasmithMaterialIntanceElementImpl::GetCustomMaterialPathName() const
```

AST · строки 1405–1405

```
1405 Возвращает *(FString&)CustomMaterialPathName
```

<a id="sym-1278868"></a>

## FDatasmithMaterialIntanceElementImpl::SetCustomMaterialPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1406 · function

```
void FDatasmithMaterialIntanceElementImpl::SetCustomMaterialPathName(const TCHAR * InPathName)
```

Выполняет присваивание CustomMaterialPathName из InPathName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1406–1406

```
1406 Записывает в CustomMaterialPathName значение InPathName
```

<a id="sym-1278869"></a>

## FDatasmithMaterialIntanceElementImpl::GetPropertiesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1408 · function

```
int32 FDatasmithMaterialIntanceElementImpl::GetPropertiesCount() const
```

Возвращает результат Properties.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1408–1408

```
1408 Возвращает Properties.Num()
```

<a id="sym-1278870"></a>

## FDatasmithMaterialIntanceElementImpl::GetProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1409 · prototype

```
const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMaterialIntanceElementImpl::GetProperty(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278351)

<a id="sym-1278871"></a>

## FDatasmithMaterialIntanceElementImpl::GetPropertyByName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1410 · prototype

```
const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMaterialIntanceElementImpl::GetPropertyByName(const TCHAR * InName) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278352)

<a id="sym-1278872"></a>

## FDatasmithMaterialIntanceElementImpl::AddProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1411 · prototype

```
void FDatasmithMaterialIntanceElementImpl::AddProperty(const TSharedPtr<IDatasmithKeyValueProperty> & InProperty)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278354)

<a id="sym-1278873"></a>

## FDatasmithMaterialIntanceElementImpl::CalculateElementHash

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1413 · prototype

```
FMD5Hash FDatasmithMaterialIntanceElementImpl::CalculateElementHash(bool bForce)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278356)

<a id="sym-1278874"></a>

## FDatasmithDecalMaterialElementImpl::FDatasmithDecalMaterialElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1427 · function

```
FDatasmithDecalMaterialElementImpl::FDatasmithDecalMaterialElementImpl(const TCHAR * InName)
```

AST · строки 1427–1432

```
1428 Инициализирует — : FDatasmithBaseMaterialElementImpl(InName, EDatasmithElementType::DecalMaterial)
1430 Вызывает Store.RegisterParameter(DiffuseTexturePathName, "DiffuseTexturePathName")
1431 Вызывает Store.RegisterParameter(NormalTexturePathName, "NormalTexturePathName")
```

<a id="sym-1278875"></a>

## FDatasmithDecalMaterialElementImpl::GetDiffuseTexturePathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1434 · function

```
const TCHAR * FDatasmithDecalMaterialElementImpl::GetDiffuseTexturePathName() const
```

AST · строки 1434–1434

```
1434 Возвращает *(FString&)DiffuseTexturePathName
```

<a id="sym-1278876"></a>

## FDatasmithDecalMaterialElementImpl::SetDiffuseTexturePathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1435 · function

```
void FDatasmithDecalMaterialElementImpl::SetDiffuseTexturePathName(const TCHAR * InPathName)
```

Выполняет присваивание DiffuseTexturePathName из InPathName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1435–1435

```
1435 Записывает в DiffuseTexturePathName значение InPathName
```

<a id="sym-1278877"></a>

## FDatasmithDecalMaterialElementImpl::GetNormalTexturePathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1437 · function

```
const TCHAR * FDatasmithDecalMaterialElementImpl::GetNormalTexturePathName() const
```

AST · строки 1437–1437

```
1437 Возвращает *(FString&)NormalTexturePathName
```

<a id="sym-1278878"></a>

## FDatasmithDecalMaterialElementImpl::SetNormalTexturePathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1438 · function

```
void FDatasmithDecalMaterialElementImpl::SetNormalTexturePathName(const TCHAR * InPathName)
```

Выполняет присваивание NormalTexturePathName из InPathName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1438–1438

```
1438 Записывает в NormalTexturePathName значение InPathName
```

<a id="sym-1278879"></a>

## FDatasmithCompositeSurface::FDatasmithCompositeSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1448 · prototype

```
FDatasmithCompositeSurface::FDatasmithCompositeSurface(const TSharedPtr<IDatasmithCompositeTexture> & SubComp)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278384)

<a id="sym-1278880"></a>

## FDatasmithCompositeSurface::FDatasmithCompositeSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1449 · prototype

```
FDatasmithCompositeSurface::FDatasmithCompositeSurface(const TCHAR * InTexture,FDatasmithTextureSampler InTexUV)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278385)

<a id="sym-1278881"></a>

## FDatasmithCompositeSurface::FDatasmithCompositeSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1450 · prototype

```
FDatasmithCompositeSurface::FDatasmithCompositeSurface(const FLinearColor & InColor)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278386)

<a id="sym-1278882"></a>

## FDatasmithCompositeSurface::GetUseTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1452 · prototype

```
bool FDatasmithCompositeSurface::GetUseTexture() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278387)

<a id="sym-1278883"></a>

## FDatasmithCompositeSurface::GetUseColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1453 · prototype

```
bool FDatasmithCompositeSurface::GetUseColor() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278389)

<a id="sym-1278884"></a>

## FDatasmithCompositeSurface::GetUseComposite

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1454 · prototype

```
bool FDatasmithCompositeSurface::GetUseComposite() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278388)

<a id="sym-1278885"></a>

## FDatasmithCompositeSurface::GetParamTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1456 · prototype

```
FDatasmithTextureSampler & FDatasmithCompositeSurface::GetParamTextureSampler()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278390)

<a id="sym-1278886"></a>

## FDatasmithCompositeSurface::GetParamTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1457 · prototype

```
const TCHAR * FDatasmithCompositeSurface::GetParamTexture() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278391)

<a id="sym-1278887"></a>

## FDatasmithCompositeSurface::SetParamTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1458 · prototype

```
void FDatasmithCompositeSurface::SetParamTexture(const TCHAR * InTexture)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278392)

<a id="sym-1278888"></a>

## FDatasmithCompositeSurface::GetParamColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1459 · prototype

```
const FLinearColor & FDatasmithCompositeSurface::GetParamColor() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278393)

<a id="sym-1278889"></a>

## FDatasmithCompositeSurface::GetParamSubComposite

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1460 · prototype

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithCompositeSurface::GetParamSubComposite()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278394)

<a id="sym-1278890"></a>

## FDatasmithCompositeTextureImpl::FDatasmithCompositeTextureImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1473 · prototype

```
FDatasmithCompositeTextureImpl::FDatasmithCompositeTextureImpl()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278395)

<a id="sym-1278891"></a>

## FDatasmithCompositeTextureImpl::IsValid

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1475 · prototype

```
bool FDatasmithCompositeTextureImpl::IsValid() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278396)

<a id="sym-1278892"></a>

## FDatasmithCompositeTextureImpl::GetMode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1477 · function

```
EDatasmithCompMode FDatasmithCompositeTextureImpl::GetMode() const
```

AST · строки 1477–1477

```
1477 Возвращает CompMode
```

<a id="sym-1278893"></a>

## FDatasmithCompositeTextureImpl::SetMode

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1478 · function

```
void FDatasmithCompositeTextureImpl::SetMode(EDatasmithCompMode InMode)
```

Выполняет присваивание CompMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1478–1478

```
1478 Записывает в CompMode значение InMode
```

<a id="sym-1278894"></a>

## FDatasmithCompositeTextureImpl::GetParamSurfacesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1479 · function

```
int32 FDatasmithCompositeTextureImpl::GetParamSurfacesCount() const
```

Возвращает результат ParamSurfaces.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1479–1479

```
1479 Возвращает ParamSurfaces.Num()
```

<a id="sym-1278895"></a>

## FDatasmithCompositeTextureImpl::GetUseTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1481 · prototype

```
bool FDatasmithCompositeTextureImpl::GetUseTexture(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278397)

<a id="sym-1278896"></a>

## FDatasmithCompositeTextureImpl::GetParamTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1483 · prototype

```
const TCHAR * FDatasmithCompositeTextureImpl::GetParamTexture(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278398)

<a id="sym-1278897"></a>

## FDatasmithCompositeTextureImpl::SetParamTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1484 · prototype

```
void FDatasmithCompositeTextureImpl::SetParamTexture(int32 InIndex,const TCHAR * InTexture)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278399)

<a id="sym-1278898"></a>

## FDatasmithCompositeTextureImpl::GetParamTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1486 · prototype

```
FDatasmithTextureSampler & FDatasmithCompositeTextureImpl::GetParamTextureSampler(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278400)

<a id="sym-1278899"></a>

## FDatasmithCompositeTextureImpl::GetUseColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1488 · prototype

```
bool FDatasmithCompositeTextureImpl::GetUseColor(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278401)

<a id="sym-1278900"></a>

## FDatasmithCompositeTextureImpl::GetParamColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1489 · prototype

```
const FLinearColor & FDatasmithCompositeTextureImpl::GetParamColor(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278402)

<a id="sym-1278901"></a>

## FDatasmithCompositeTextureImpl::GetUseComposite

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1491 · prototype

```
bool FDatasmithCompositeTextureImpl::GetUseComposite(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278403)

<a id="sym-1278902"></a>

## FDatasmithCompositeTextureImpl::GetParamVal1Count

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1493 · function

```
int32 FDatasmithCompositeTextureImpl::GetParamVal1Count() const
```

Возвращает результат ParamVal1.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1493–1493

```
1493 Возвращает ParamVal1.Num()
```

<a id="sym-1278903"></a>

## FDatasmithCompositeTextureImpl::GetParamVal1

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1494 · prototype

```
ParamVal FDatasmithCompositeTextureImpl::GetParamVal1(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278404)

<a id="sym-1278904"></a>

## FDatasmithCompositeTextureImpl::AddParamVal1

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1495 · function

```
void FDatasmithCompositeTextureImpl::AddParamVal1(ParamVal InParamVal)
```

AST · строки 1495–1495

```
1495 Вызывает ParamVal1.Add( ParamValImpl( InParamVal.Key, InParamVal.Value ) )
```

<a id="sym-1278905"></a>

## FDatasmithCompositeTextureImpl::GetParamVal2Count

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1497 · function

```
int32 FDatasmithCompositeTextureImpl::GetParamVal2Count() const
```

Возвращает результат ParamVal2.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1497–1497

```
1497 Возвращает ParamVal2.Num()
```

<a id="sym-1278906"></a>

## FDatasmithCompositeTextureImpl::GetParamVal2

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1498 · prototype

```
ParamVal FDatasmithCompositeTextureImpl::GetParamVal2(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278405)

<a id="sym-1278907"></a>

## FDatasmithCompositeTextureImpl::AddParamVal2

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1499 · function

```
void FDatasmithCompositeTextureImpl::AddParamVal2(ParamVal InParamVal)
```

AST · строки 1499–1499

```
1499 Вызывает ParamVal2.Add( ParamValImpl( InParamVal.Key, InParamVal.Value ) )
```

<a id="sym-1278908"></a>

## FDatasmithCompositeTextureImpl::GetParamMaskSurfacesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1501 · function

```
int32 FDatasmithCompositeTextureImpl::GetParamMaskSurfacesCount() const
```

Возвращает результат ParamMaskSurfaces.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1501–1501

```
1501 Возвращает ParamMaskSurfaces.Num()
```

<a id="sym-1278909"></a>

## FDatasmithCompositeTextureImpl::GetParamMask

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1502 · prototype

```
const TCHAR * FDatasmithCompositeTextureImpl::GetParamMask(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278406)

<a id="sym-1278910"></a>

## FDatasmithCompositeTextureImpl::GetParamMaskColor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1503 · prototype

```
const FLinearColor & FDatasmithCompositeTextureImpl::GetParamMaskColor(int32 i) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278407)

<a id="sym-1278911"></a>

## FDatasmithCompositeTextureImpl::GetMaskUseComposite

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1504 · prototype

```
bool FDatasmithCompositeTextureImpl::GetMaskUseComposite(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278408)

<a id="sym-1278912"></a>

## FDatasmithCompositeTextureImpl::AddMaskSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1505 · function

```
void FDatasmithCompositeTextureImpl::AddMaskSurface(const TCHAR * InMask,const FDatasmithTextureSampler InMaskSampler)
```

AST · строки 1505–1505

```
1505 Вызывает ParamMaskSurfaces.Add( FDatasmithCompositeSurface( InMask, InMaskSampler ))
```

<a id="sym-1278913"></a>

## FDatasmithCompositeTextureImpl::AddMaskSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1506 · function

```
void FDatasmithCompositeTextureImpl::AddMaskSurface(const FLinearColor & InColor)
```

AST · строки 1506–1506

```
1506 Вызывает ParamMaskSurfaces.Add( FDatasmithCompositeSurface( InColor ) )
```

<a id="sym-1278914"></a>

## FDatasmithCompositeTextureImpl::GetParamMaskTextureSampler

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1508 · prototype

```
FDatasmithTextureSampler FDatasmithCompositeTextureImpl::GetParamMaskTextureSampler(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278409)

<a id="sym-1278915"></a>

## FDatasmithCompositeTextureImpl::GetParamSubComposite

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1510 · prototype

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithCompositeTextureImpl::GetParamSubComposite(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278410)

<a id="sym-1278916"></a>

## FDatasmithCompositeTextureImpl::AddSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1511 · function

```
void FDatasmithCompositeTextureImpl::AddSurface(const TSharedPtr<IDatasmithCompositeTexture> & SubComp)
```

AST · строки 1511–1511

```
1511 Вызывает ParamSurfaces.Add( FDatasmithCompositeSurface( SubComp ) )
```

<a id="sym-1278917"></a>

## FDatasmithCompositeTextureImpl::GetParamMaskSubComposite

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1513 · prototype

```
TSharedPtr<IDatasmithCompositeTexture> & FDatasmithCompositeTextureImpl::GetParamMaskSubComposite(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278411)

<a id="sym-1278918"></a>

## FDatasmithCompositeTextureImpl::AddMaskSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1514 · function

```
void FDatasmithCompositeTextureImpl::AddMaskSurface(const TSharedPtr<IDatasmithCompositeTexture> & InMaskSubComp)
```

AST · строки 1514–1514

```
1514 Вызывает ParamMaskSurfaces.Add( FDatasmithCompositeSurface( InMaskSubComp ) )
```

<a id="sym-1278919"></a>

## FDatasmithCompositeTextureImpl::GetBaseTextureName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1516 · function

```
const TCHAR * FDatasmithCompositeTextureImpl::GetBaseTextureName() const
```

AST · строки 1516–1516

```
1516 Возвращает *BaseTexName
```

<a id="sym-1278920"></a>

## FDatasmithCompositeTextureImpl::GetBaseColName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1517 · function

```
const TCHAR * FDatasmithCompositeTextureImpl::GetBaseColName() const
```

AST · строки 1517–1517

```
1517 Возвращает *BaseColName
```

<a id="sym-1278921"></a>

## FDatasmithCompositeTextureImpl::GetBaseValName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1518 · function

```
const TCHAR * FDatasmithCompositeTextureImpl::GetBaseValName() const
```

AST · строки 1518–1518

```
1518 Возвращает *BaseValName
```

<a id="sym-1278922"></a>

## FDatasmithCompositeTextureImpl::GetBaseCompName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1519 · function

```
const TCHAR * FDatasmithCompositeTextureImpl::GetBaseCompName() const
```

AST · строки 1519–1519

```
1519 Возвращает *BaseCompName
```

<a id="sym-1278923"></a>

## FDatasmithCompositeTextureImpl::SetBaseNames

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1521 · prototype

```
void FDatasmithCompositeTextureImpl::SetBaseNames(const TCHAR * InTextureName,const TCHAR * InColorName,const TCHAR * InValueName,const TCHAR * InCompName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278412)

<a id="sym-1278924"></a>

## FDatasmithCompositeTextureImpl::AddSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1523 · function

```
void FDatasmithCompositeTextureImpl::AddSurface(const TCHAR * InTexture,FDatasmithTextureSampler InTexUV)
```

AST · строки 1523–1523

```
1523 Вызывает ParamSurfaces.Add( FDatasmithCompositeSurface( InTexture, InTexUV ))
```

<a id="sym-1278925"></a>

## FDatasmithCompositeTextureImpl::AddSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1524 · function

```
void FDatasmithCompositeTextureImpl::AddSurface(const FLinearColor & InColor)
```

AST · строки 1524–1524

```
1524 Вызывает ParamSurfaces.Add( FDatasmithCompositeSurface( InColor ))
```

<a id="sym-1278926"></a>

## FDatasmithCompositeTextureImpl::ClearSurface

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1525 · function

```
void FDatasmithCompositeTextureImpl::ClearSurface()
```

Передаёт управление ParamSurfaces.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1525–1528

```
1527 Вызывает ParamSurfaces.Empty()
```

<a id="sym-1278927"></a>

## FDatasmithMetaDataElementImpl::FDatasmithMetaDataElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1550 · prototype

```
UE_API FDatasmithMetaDataElementImpl::FDatasmithMetaDataElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278413)

<a id="sym-1278928"></a>

## FDatasmithMetaDataElementImpl::GetAssociatedElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1552 · function

```
const TSharedPtr<IDatasmithElement> & FDatasmithMetaDataElementImpl::GetAssociatedElement() const
```

Границы Ctags · строки 1552–1552

```
1552 Возвращает AssociatedElement.Inner
```

<a id="sym-1278929"></a>

## FDatasmithMetaDataElementImpl::SetAssociatedElement

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1553 · function

```
void FDatasmithMetaDataElementImpl::SetAssociatedElement(const TSharedPtr<IDatasmithElement> & Element)
```

Выполняет присваивание AssociatedElement.Inner из Element. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1553–1553

```
1553 Записывает в AssociatedElement.Inner значение Element
```

<a id="sym-1278930"></a>

## FDatasmithMetaDataElementImpl::GetPropertiesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1555 · function

```
int32 FDatasmithMetaDataElementImpl::GetPropertiesCount() const
```

Возвращает результат Properties.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1555–1555

```
1555 Возвращает Properties.Num()
```

<a id="sym-1278931"></a>

## FDatasmithMetaDataElementImpl::GetProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1557 · prototype

```
UE_API const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMetaDataElementImpl::GetProperty(int32 i) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278414)

<a id="sym-1278932"></a>

## FDatasmithMetaDataElementImpl::GetPropertyByName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1559 · prototype

```
UE_API const TSharedPtr<IDatasmithKeyValueProperty> & FDatasmithMetaDataElementImpl::GetPropertyByName(const TCHAR * InName) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278415)

<a id="sym-1278933"></a>

## FDatasmithMetaDataElementImpl::AddProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1561 · prototype

```
UE_API void FDatasmithMetaDataElementImpl::AddProperty(const TSharedPtr<IDatasmithKeyValueProperty> & Property)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278417)

<a id="sym-1278934"></a>

## FDatasmithMetaDataElementImpl::RemoveProperty

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1563 · prototype

```
UE_API void FDatasmithMetaDataElementImpl::RemoveProperty(const TSharedPtr<IDatasmithKeyValueProperty> & Property)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278419)

<a id="sym-1278935"></a>

## FDatasmithMetaDataElementImpl::ResetProperties

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1565 · prototype

```
UE_API void FDatasmithMetaDataElementImpl::ResetProperties()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278420)

<a id="sym-1278936"></a>

## FDatasmithDecalActorElementImpl::FDatasmithDecalActorElementImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1575 · prototype

```
UE_API FDatasmithDecalActorElementImpl::FDatasmithDecalActorElementImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278421)

<a id="sym-1278937"></a>

## FDatasmithDecalActorElementImpl::GetDimensions

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1577 · prototype

```
UE_API FVector FDatasmithDecalActorElementImpl::GetDimensions() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278422)

<a id="sym-1278938"></a>

## FDatasmithDecalActorElementImpl::SetDimensions

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1578 · prototype

```
UE_API void FDatasmithDecalActorElementImpl::SetDimensions(const FVector & InDimensions)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278423)

<a id="sym-1278939"></a>

## FDatasmithDecalActorElementImpl::GetDecalMaterialPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1580 · prototype

```
UE_API const TCHAR * FDatasmithDecalActorElementImpl::GetDecalMaterialPathName() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278426)

<a id="sym-1278940"></a>

## FDatasmithDecalActorElementImpl::SetDecalMaterialPathName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1581 · prototype

```
UE_API void FDatasmithDecalActorElementImpl::SetDecalMaterialPathName(const TCHAR * InMaterialPathName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278427)

<a id="sym-1278941"></a>

## FDatasmithDecalActorElementImpl::GetSortOrder

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1583 · prototype

```
UE_API int32 FDatasmithDecalActorElementImpl::GetSortOrder() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278424)

<a id="sym-1278942"></a>

## FDatasmithDecalActorElementImpl::SetSortOrder

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1584 · prototype

```
UE_API void FDatasmithDecalActorElementImpl::SetSortOrder(int32 InSortOrder)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278425)

<a id="sym-1278943"></a>

## FDatasmithSceneImpl::FDatasmithSceneImpl

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1597 · prototype

```
UE_API FDatasmithSceneImpl::FDatasmithSceneImpl(const TCHAR * InName)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278428)

<a id="sym-1278944"></a>

## FDatasmithSceneImpl::Reset

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1599 · prototype

```
UE_API void FDatasmithSceneImpl::Reset()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278429)

<a id="sym-1278945"></a>

## FDatasmithSceneImpl::GetHost

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1601 · prototype

```
UE_API const TCHAR * FDatasmithSceneImpl::GetHost() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278430)

<a id="sym-1278946"></a>

## FDatasmithSceneImpl::SetHost

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1602 · prototype

```
UE_API void FDatasmithSceneImpl::SetHost(const TCHAR * InHostname)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278431)

<a id="sym-1278947"></a>

## FDatasmithSceneImpl::GetExporterVersion

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1604 · function

```
const TCHAR * FDatasmithSceneImpl::GetExporterVersion() const
```

AST · строки 1604–1604

```
1604 Возвращает *(FString&)ExporterVersion
```

<a id="sym-1278948"></a>

## FDatasmithSceneImpl::SetExporterVersion

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1605 · function

```
void FDatasmithSceneImpl::SetExporterVersion(const TCHAR * InVersion)
```

Выполняет присваивание ExporterVersion из InVersion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1605–1605

```
1605 Записывает в ExporterVersion значение InVersion
```

<a id="sym-1278949"></a>

## FDatasmithSceneImpl::GetExporterSDKVersion

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1607 · function

```
const TCHAR * FDatasmithSceneImpl::GetExporterSDKVersion() const
```

AST · строки 1607–1607

```
1607 Возвращает *(FString&)ExporterSDKVersion
```

<a id="sym-1278950"></a>

## FDatasmithSceneImpl::SetExporterSDKVersion

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1608 · function

```
void FDatasmithSceneImpl::SetExporterSDKVersion(const TCHAR * InVersion)
```

Выполняет присваивание ExporterSDKVersion из InVersion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1608–1608

```
1608 Записывает в ExporterSDKVersion значение InVersion
```

<a id="sym-1278951"></a>

## FDatasmithSceneImpl::GetVendor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1610 · function

```
const TCHAR * FDatasmithSceneImpl::GetVendor() const
```

AST · строки 1610–1610

```
1610 Возвращает *(FString&)Vendor
```

<a id="sym-1278952"></a>

## FDatasmithSceneImpl::SetVendor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1611 · function

```
void FDatasmithSceneImpl::SetVendor(const TCHAR * InVendor)
```

Выполняет присваивание Vendor из InVendor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1611–1611

```
1611 Записывает в Vendor значение InVendor
```

<a id="sym-1278953"></a>

## FDatasmithSceneImpl::GetProductName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1613 · function

```
const TCHAR * FDatasmithSceneImpl::GetProductName() const
```

AST · строки 1613–1613

```
1613 Возвращает *(FString&)ProductName
```

<a id="sym-1278954"></a>

## FDatasmithSceneImpl::SetProductName

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1614 · function

```
void FDatasmithSceneImpl::SetProductName(const TCHAR * InProductName)
```

Выполняет присваивание ProductName из InProductName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1614–1614

```
1614 Записывает в ProductName значение InProductName
```

<a id="sym-1278955"></a>

## FDatasmithSceneImpl::GetProductVersion

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1616 · function

```
const TCHAR * FDatasmithSceneImpl::GetProductVersion() const
```

AST · строки 1616–1616

```
1616 Возвращает *(FString&)ProductVersion
```

<a id="sym-1278956"></a>

## FDatasmithSceneImpl::SetProductVersion

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1617 · function

```
void FDatasmithSceneImpl::SetProductVersion(const TCHAR * InProductVersion)
```

Выполняет присваивание ProductVersion из InProductVersion. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1617–1617

```
1617 Записывает в ProductVersion значение InProductVersion
```

<a id="sym-1278957"></a>

## FDatasmithSceneImpl::GetResourcePath

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1619 · function

```
const TCHAR * FDatasmithSceneImpl::GetResourcePath() const
```

AST · строки 1619–1619

```
1619 Возвращает *(FString&)ResourcePath
```

<a id="sym-1278958"></a>

## FDatasmithSceneImpl::SetResourcePath

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1620 · function

```
void FDatasmithSceneImpl::SetResourcePath(const TCHAR * InResourcePath)
```

Выполняет присваивание ResourcePath из InResourcePath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1620–1620

```
1620 Записывает в ResourcePath значение InResourcePath
```

<a id="sym-1278959"></a>

## FDatasmithSceneImpl::GetUserID

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1622 · function

```
const TCHAR * FDatasmithSceneImpl::GetUserID() const
```

AST · строки 1622–1622

```
1622 Возвращает *(FString&)UserID
```

<a id="sym-1278960"></a>

## FDatasmithSceneImpl::SetUserID

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1623 · function

```
void FDatasmithSceneImpl::SetUserID(const TCHAR * InUserID)
```

Выполняет присваивание UserID из InUserID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1623–1623

```
1623 Записывает в UserID значение InUserID
```

<a id="sym-1278961"></a>

## FDatasmithSceneImpl::GetUserOS

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1625 · function

```
const TCHAR * FDatasmithSceneImpl::GetUserOS() const
```

AST · строки 1625–1625

```
1625 Возвращает *(FString&)UserOS
```

<a id="sym-1278962"></a>

## FDatasmithSceneImpl::SetUserOS

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1626 · function

```
void FDatasmithSceneImpl::SetUserOS(const TCHAR * InUserOS)
```

Выполняет присваивание UserOS из InUserOS. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1626–1626

```
1626 Записывает в UserOS значение InUserOS
```

<a id="sym-1278963"></a>

## FDatasmithSceneImpl::GetGeolocation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1628 · function

```
FVector FDatasmithSceneImpl::GetGeolocation() const
```

AST · строки 1628–1628

```
1628 Возвращает Geolocation
```

<a id="sym-1278964"></a>

## FDatasmithSceneImpl::SetGeolocationLatitude

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1629 · function

```
void FDatasmithSceneImpl::SetGeolocationLatitude(double InLatitude)
```

AST · строки 1629–1629

```
1629 Записывает в Geolocation.Get().X значение InLatitude
```

<a id="sym-1278965"></a>

## FDatasmithSceneImpl::SetGeolocationLongitude

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1630 · function

```
void FDatasmithSceneImpl::SetGeolocationLongitude(double InLongitude)
```

AST · строки 1630–1630

```
1630 Записывает в Geolocation.Get().Y значение InLongitude
```

<a id="sym-1278966"></a>

## FDatasmithSceneImpl::SetGeolocationElevation

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1631 · function

```
void FDatasmithSceneImpl::SetGeolocationElevation(double InElevation)
```

AST · строки 1631–1631

```
1631 Записывает в Geolocation.Get().Z значение InElevation
```

<a id="sym-1278967"></a>

## FDatasmithSceneImpl::GetExportDuration

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1633 · function

```
int32 FDatasmithSceneImpl::GetExportDuration() const
```

AST · строки 1633–1633

```
1633 Возвращает ExportDuration
```

<a id="sym-1278968"></a>

## FDatasmithSceneImpl::SetExportDuration

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1634 · function

```
void FDatasmithSceneImpl::SetExportDuration(int32 InExportDuration)
```

Выполняет присваивание ExportDuration из InExportDuration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1634–1634

```
1634 Записывает в ExportDuration значение InExportDuration
```

<a id="sym-1278969"></a>

## FDatasmithSceneImpl::AddMesh

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1636 · function

```
void FDatasmithSceneImpl::AddMesh(const TSharedPtr<IDatasmithMeshElement> & InMesh)
```

Передаёт управление Meshes.Add с аргументами InMesh. Сам вызов записан как отдельная инструкция.

AST · строки 1636–1636

```
1636 Вызывает Meshes.Add(InMesh)
```

<a id="sym-1278970"></a>

## FDatasmithSceneImpl::GetMeshesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1637 · function

```
int32 FDatasmithSceneImpl::GetMeshesCount() const
```

Возвращает результат Meshes.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1637–1637

```
1637 Возвращает Meshes.Num()
```

<a id="sym-1278971"></a>

## FDatasmithSceneImpl::GetMesh

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1638 · prototype

```
UE_API TSharedPtr<IDatasmithMeshElement> FDatasmithSceneImpl::GetMesh(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278432)

<a id="sym-1278972"></a>

## FDatasmithSceneImpl::GetMesh

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1639 · prototype

```
UE_API const TSharedPtr<IDatasmithMeshElement> & FDatasmithSceneImpl::GetMesh(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278433)

<a id="sym-1278973"></a>

## FDatasmithSceneImpl::RemoveMesh

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1640 · function

```
void FDatasmithSceneImpl::RemoveMesh(const TSharedPtr<IDatasmithMeshElement> & InMesh)
```

Передаёт управление Meshes.Remove с аргументами InMesh. Сам вызов записан как отдельная инструкция.

AST · строки 1640–1640

```
1640 Вызывает Meshes.Remove(InMesh)
```

<a id="sym-1278974"></a>

## FDatasmithSceneImpl::RemoveMeshAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1641 · prototype

```
UE_API void FDatasmithSceneImpl::RemoveMeshAt(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278434)

<a id="sym-1278975"></a>

## FDatasmithSceneImpl::EmptyMeshes

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1642 · function

```
void FDatasmithSceneImpl::EmptyMeshes()
```

Передаёт управление Meshes.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1642–1642

```
1642 Вызывает Meshes.Empty()
```

<a id="sym-1278976"></a>

## FDatasmithSceneImpl::AddCloth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1646 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UE_API void FDatasmithSceneImpl::AddCloth(const TSharedPtr<IDatasmithClothElement> & InElement)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278435)

<a id="sym-1278977"></a>

## FDatasmithSceneImpl::GetClothesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1648 · prototype

```
UE_API int32 FDatasmithSceneImpl::GetClothesCount() const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278436)

<a id="sym-1278978"></a>

## FDatasmithSceneImpl::GetCloth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1650 · prototype

```
UE_API TSharedPtr<IDatasmithClothElement> FDatasmithSceneImpl::GetCloth(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278437)

<a id="sym-1278979"></a>

## FDatasmithSceneImpl::GetCloth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1652 · prototype

```
UE_API const TSharedPtr<IDatasmithClothElement> & FDatasmithSceneImpl::GetCloth(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278438)

<a id="sym-1278980"></a>

## FDatasmithSceneImpl::RemoveCloth

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1654 · prototype

```
UE_API void FDatasmithSceneImpl::RemoveCloth(const TSharedPtr<IDatasmithClothElement> & InElement)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278439)

<a id="sym-1278981"></a>

## FDatasmithSceneImpl::RemoveClothAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1656 · prototype

```
UE_API void FDatasmithSceneImpl::RemoveClothAt(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278440)

<a id="sym-1278982"></a>

## FDatasmithSceneImpl::EmptyClothes

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1658 · prototype

```
UE_API void FDatasmithSceneImpl::EmptyClothes()
```

[Разбор связанной реализации](symbols-1279.md#sym-1278441)

<a id="sym-1278983"></a>

## FDatasmithSceneImpl::AddActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1661 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void FDatasmithSceneImpl::AddActor(const TSharedPtr<IDatasmithActorElement> & InActor)
```

Передаёт управление Actors.Add с аргументами InActor. Сам вызов записан как отдельная инструкция.

AST · строки 1661–1661

```
1661 Вызывает Actors.Add(InActor)
```

<a id="sym-1278984"></a>

## FDatasmithSceneImpl::GetActorsCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1662 · function

```
int32 FDatasmithSceneImpl::GetActorsCount() const
```

Возвращает результат Actors.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1662–1662

```
1662 Возвращает Actors.Num()
```

<a id="sym-1278985"></a>

## FDatasmithSceneImpl::GetActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1663 · prototype

```
UE_API TSharedPtr<IDatasmithActorElement> FDatasmithSceneImpl::GetActor(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278456)

<a id="sym-1278986"></a>

## FDatasmithSceneImpl::GetActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1664 · prototype

```
UE_API const TSharedPtr<IDatasmithActorElement> & FDatasmithSceneImpl::GetActor(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278457)

<a id="sym-1278987"></a>

## FDatasmithSceneImpl::RemoveActor

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1665 · prototype

```
UE_API void FDatasmithSceneImpl::RemoveActor(const TSharedPtr<IDatasmithActorElement> & InActor,EDatasmithActorRemovalRule RemoveRule)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278458)

<a id="sym-1278988"></a>

## FDatasmithSceneImpl::RemoveActorAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1666 · prototype

```
UE_API void FDatasmithSceneImpl::RemoveActorAt(int32 InIndex,EDatasmithActorRemovalRule RemoveRule)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278459)

<a id="sym-1278989"></a>

## FDatasmithSceneImpl::AddMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1668 · function

```
void FDatasmithSceneImpl::AddMaterial(const TSharedPtr<IDatasmithBaseMaterialElement> & InMaterial)
```

Передаёт управление Materials.Add с аргументами InMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 1668–1668

```
1668 Вызывает Materials.Add(InMaterial)
```

<a id="sym-1278990"></a>

## FDatasmithSceneImpl::GetMaterialsCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1669 · function

```
int32 FDatasmithSceneImpl::GetMaterialsCount() const
```

Возвращает результат Materials.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1669–1669

```
1669 Возвращает Materials.Num()
```

<a id="sym-1278991"></a>

## FDatasmithSceneImpl::GetMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1670 · prototype

```
UE_API TSharedPtr<IDatasmithBaseMaterialElement> FDatasmithSceneImpl::GetMaterial(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278460)

<a id="sym-1278992"></a>

## FDatasmithSceneImpl::GetMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1671 · prototype

```
UE_API const TSharedPtr<IDatasmithBaseMaterialElement> & FDatasmithSceneImpl::GetMaterial(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278461)

<a id="sym-1278993"></a>

## FDatasmithSceneImpl::RemoveMaterial

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1672 · function

```
void FDatasmithSceneImpl::RemoveMaterial(const TSharedPtr<IDatasmithBaseMaterialElement> & InMaterial)
```

Передаёт управление Materials.Remove с аргументами InMaterial. Сам вызов записан как отдельная инструкция.

AST · строки 1672–1672

```
1672 Вызывает Materials.Remove(InMaterial)
```

<a id="sym-1278994"></a>

## FDatasmithSceneImpl::RemoveMaterialAt

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1673 · prototype

```
UE_API void FDatasmithSceneImpl::RemoveMaterialAt(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278462)

<a id="sym-1278995"></a>

## FDatasmithSceneImpl::EmptyMaterials

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1674 · function

```
void FDatasmithSceneImpl::EmptyMaterials()
```

Передаёт управление Materials.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1674–1674

```
1674 Вызывает Materials.Empty()
```

<a id="sym-1278996"></a>

## FDatasmithSceneImpl::AddTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1676 · function

```
void FDatasmithSceneImpl::AddTexture(const TSharedPtr<IDatasmithTextureElement> & InTexture)
```

Передаёт управление Textures.Add с аргументами InTexture. Сам вызов записан как отдельная инструкция.

AST · строки 1676–1676

```
1676 Вызывает Textures.Add(InTexture)
```

<a id="sym-1278997"></a>

## FDatasmithSceneImpl::GetTexturesCount

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1677 · function

```
int32 FDatasmithSceneImpl::GetTexturesCount() const
```

Возвращает результат Textures.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1677–1677

```
1677 Возвращает Textures.Num()
```

<a id="sym-1278998"></a>

## FDatasmithSceneImpl::GetTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1678 · prototype

```
UE_API TSharedPtr<IDatasmithTextureElement> FDatasmithSceneImpl::GetTexture(int32 InIndex)
```

[Разбор связанной реализации](symbols-1279.md#sym-1278463)

<a id="sym-1278999"></a>

## FDatasmithSceneImpl::GetTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1679 · prototype

```
UE_API const TSharedPtr<IDatasmithTextureElement> & FDatasmithSceneImpl::GetTexture(int32 InIndex) const
```

[Разбор связанной реализации](symbols-1279.md#sym-1278464)

<a id="sym-1279000"></a>

## FDatasmithSceneImpl::RemoveTexture

Source/Runtime/Datasmith/DatasmithCore/Private/DatasmithSceneElementsImpl.h, строка 1680 · function

```
void FDatasmithSceneImpl::RemoveTexture(const TSharedPtr<IDatasmithTextureElement> & InTexture)
```

Передаёт управление Textures.Remove с аргументами InTexture. Сам вызов записан как отдельная инструкция.

AST · строки 1680–1680

```
1680 Вызывает Textures.Remove(InTexture)
```

