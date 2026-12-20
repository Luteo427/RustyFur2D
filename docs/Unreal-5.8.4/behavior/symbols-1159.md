# Записи 1158001–1159000

[По модулям](README.md) · [Предыдущий том](symbols-1158.md) · [Следующий том](symbols-1160.md)

<a id="sym-1158001"></a>

## UAIPerceptionSystem::IsSenseInstantiated

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 87 · function

```
bool UAIPerceptionSystem::IsSenseInstantiated(const FAISenseID & SenseID) const
```

AST · строки 87–87

```
87 Возвращает SenseID.IsValid() && Senses.IsValidIndex(SenseID) && Senses[SenseID] != nullptr
```

<a id="sym-1158002"></a>

## UAIPerceptionSystem::UpdateListener

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 90 · prototype

```
void UAIPerceptionSystem::UpdateListener(UAIPerceptionComponent & Listener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160570)

Комментарий исходника

```
Registers listener if not registered
```

<a id="sym-1158003"></a>

## UAIPerceptionSystem::UnregisterListener

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 91 · prototype

```
void UAIPerceptionSystem::UnregisterListener(UAIPerceptionComponent & Listener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160572)

<a id="sym-1158004"></a>

## UAIPerceptionSystem::OnEvent

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 94 · function

```
void UAIPerceptionSystem::OnEvent(const FEventClass & Event)
```

AST · строки 94–102

```
96 Объявляет — const FAISenseID SenseID = UAISense::GetSenseID<FSenseClass>();
97 Если (Senses.IsValidIndex(SenseID) && Senses[SenseID] != nullptr)
99   Вызывает ((FSenseClass*)Senses[SenseID])->RegisterEvent(Event)
```

<a id="sym-1158005"></a>

## UAIPerceptionSystem::OnEventsBatch

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 105 · function

```
void UAIPerceptionSystem::OnEventsBatch(const TArray<FEventClass> & Events)
```

AST · строки 105–116

```
107 Если (Events.Num() > 0)
109   Объявляет — const FAISenseID SenseID = UAISense::GetSenseID<FSenseClass>();
110   Если (Senses.IsValidIndex(SenseID) && Senses[SenseID] != nullptr)
112     Вызывает ((FSenseClass*)Senses[SenseID])->RegisterEventsBatch(Events)
```

<a id="sym-1158006"></a>

## UAIPerceptionSystem::OnEvent

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 119 · function

```
void UAIPerceptionSystem::OnEvent(UWorld * World,const FEventClass & Event)
```

AST · строки 119–126

```
121 Объявляет — UAIPerceptionSystem* PerceptionSys = GetCurrent(World);
122 Если (PerceptionSys != NULL)
124   Вызывает PerceptionSys->OnEvent<FEventClass, FSenseClass>(Event)
```

<a id="sym-1158007"></a>

## UAIPerceptionSystem::ReportEvent

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 129 · prototype

```
void UAIPerceptionSystem::ReportEvent(UAISenseEvent * PerceptionEvent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160589)

<a id="sym-1158008"></a>

## UAIPerceptionSystem::ReportPerceptionEvent

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 132 · prototype

```
void UAIPerceptionSystem::ReportPerceptionEvent(UObject * WorldContextObject,UAISenseEvent * PerceptionEvent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160590)

<a id="sym-1158009"></a>

## UAIPerceptionSystem::RegisterSource

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 136 · prototype

```
void UAIPerceptionSystem::RegisterSource(AActor & SourceActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160582)

Комментарий исходника

```
Registers a source of given sense's stimuli
```

<a id="sym-1158010"></a>

## UAIPerceptionSystem::RegisterSource

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 139 · prototype

```
void UAIPerceptionSystem::RegisterSource(AActor & SourceActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160582)

Комментарий исходника

```
Registers given actor as a source for all registered senses
```

<a id="sym-1158011"></a>

## UAIPerceptionSystem::RegisterSourceForSenseClass

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 141 · prototype

```
void UAIPerceptionSystem::RegisterSourceForSenseClass(TSubclassOf<UAISense> Sense,AActor & Target)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160586)

<a id="sym-1158012"></a>

## UAIPerceptionSystem::UnregisterSource

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 147 · prototype

```
void UAIPerceptionSystem::UnregisterSource(AActor & SourceActor,const TSubclassOf<UAISense> Sense={})
```

[Разбор связанной реализации](symbols-1161.md#sym-1160573)

Комментарий исходника

```
unregisters given actor from the list of active stimuli sources
@param Sense if null will result in removing SourceActor from all the senses
```

<a id="sym-1158013"></a>

## UAIPerceptionSystem::OnListenerForgetsActor

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 149 · prototype

```
void UAIPerceptionSystem::OnListenerForgetsActor(const UAIPerceptionComponent & Listener,AActor & ActorToForget)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160575)

<a id="sym-1158014"></a>

## UAIPerceptionSystem::OnListenerForgetsAll

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 150 · prototype

```
void UAIPerceptionSystem::OnListenerForgetsAll(const UAIPerceptionComponent & Listener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160576)

<a id="sym-1158015"></a>

## UAIPerceptionSystem::OnListenerConfigUpdated

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 151 · prototype

```
void UAIPerceptionSystem::OnListenerConfigUpdated(FAISenseID SenseID,const UAIPerceptionComponent & Listener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160571)

<a id="sym-1158016"></a>

## UAIPerceptionSystem::RegisterDelayedStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 153 · prototype

```
void UAIPerceptionSystem::RegisterDelayedStimulus(FPerceptionListenerID ListenerId,float Delay,AActor * Instigator,const FAIStimulus & Stimulus)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160577)

<a id="sym-1158017"></a>

## UAIPerceptionSystem::GetCurrent

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 155 · prototype

```
UAIPerceptionSystem * UAIPerceptionSystem::GetCurrent(UObject * WorldContextObject)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160568)

<a id="sym-1158018"></a>

## UAIPerceptionSystem::GetCurrent

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 156 · prototype

```
UAIPerceptionSystem * UAIPerceptionSystem::GetCurrent(UWorld & World)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160569)

<a id="sym-1158019"></a>

## UAIPerceptionSystem::MakeNoiseImpl

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 158 · prototype

```
void UAIPerceptionSystem::MakeNoiseImpl(AActor * NoiseMaker,float Loudness,APawn * NoiseInstigator,const FVector & NoiseLocation,float MaxRange,FName Tag)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160580)

<a id="sym-1158020"></a>

## UAIPerceptionSystem::RegisterPerceptionStimuliSource

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 161 · prototype

```
bool UAIPerceptionSystem::RegisterPerceptionStimuliSource(UObject * WorldContextObject,TSubclassOf<UAISense> Sense,AActor * Target)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160585)

<a id="sym-1158021"></a>

## UAIPerceptionSystem::RegisterSenseClass

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 163 · prototype

```
FAISenseID UAIPerceptionSystem::RegisterSenseClass(TSubclassOf<UAISense> SenseClass)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160560)

<a id="sym-1158022"></a>

## UAIPerceptionSystem::GetSenseClassForStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 166 · prototype

```
TSubclassOf<UAISense> UAIPerceptionSystem::GetSenseClassForStimulus(UObject * WorldContextObject,const FAIStimulus & Stimulus)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160588)

<a id="sym-1158023"></a>

## UAIPerceptionSystem::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 169 · prototype

```
void UAIPerceptionSystem::DescribeSelfToGameplayDebugger(FGameplayDebuggerCategory & DebuggerCategory) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160591)

<a id="sym-1158024"></a>

## UAIPerceptionSystem::OnPerceptionStimuliSourceEndPlay

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 175 · prototype

```
void UAIPerceptionSystem::OnPerceptionStimuliSourceEndPlay(AActor * Actor,EEndPlayReason::Type EndPlayReason)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160587)

<a id="sym-1158025"></a>

## UAIPerceptionSystem::RegisterSource

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 178 · prototype

```
void UAIPerceptionSystem::RegisterSource(FAISenseID SenseID,AActor & SourceActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160562)

Комментарий исходника

```
requests registration of a given actor as a perception data source for specified sense
```

<a id="sym-1158026"></a>

## UAIPerceptionSystem::RegisterAllPawnsAsSourcesForSense

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 182 · prototype

```
void UAIPerceptionSystem::RegisterAllPawnsAsSourcesForSense(FAISenseID SenseID)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160584)

Комментарий исходника

```
iterates over all pawns and registeres them as a source for sense indicated by SenseID. Note that this will 
 be performed only for senses that request that (see UAISense.bAutoRegisterAllPawnsAsSources).
```

<a id="sym-1158027"></a>

## UAIPerceptionSystem::DeliverDelayedStimuli

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 191 · prototype

```
bool UAIPerceptionSystem::DeliverDelayedStimuli(EDelayedStimulusSorting Sorting)
```

Комментарий исходника

```
sorts DelayedStimuli and delivers all the ones that are no longer "in the future"
@return true if any stimuli has become "current" stimuli (meaning being no longer in future)
```

<a id="sym-1158028"></a>

## UAIPerceptionSystem::OnNewListener

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 192 · prototype

```
void UAIPerceptionSystem::OnNewListener(const FPerceptionListener & NewListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160564)

<a id="sym-1158029"></a>

## UAIPerceptionSystem::OnListenerUpdate

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 193 · prototype

```
void UAIPerceptionSystem::OnListenerUpdate(const FPerceptionListener & UpdatedListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160565)

<a id="sym-1158030"></a>

## UAIPerceptionSystem::OnListenerRemoved

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 194 · prototype

```
void UAIPerceptionSystem::OnListenerRemoved(const FPerceptionListener & UpdatedListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160574)

<a id="sym-1158031"></a>

## UAIPerceptionSystem::PerformSourceRegistration

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 195 · prototype

```
void UAIPerceptionSystem::PerformSourceRegistration()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160563)

<a id="sym-1158032"></a>

## UAIPerceptionSystem::AgeStimuli

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 199 · prototype

```
bool UAIPerceptionSystem::AgeStimuli(const float Amount)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160567)

Комментарий исходника

```
Returns true if aging resulted in tagging any of the listeners to process 
its stimuli (@see MarkForStimulusProcessing)
```

<a id="sym-1158033"></a>

## UAIPerceptionSystem::GetListenersMap

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 202 · function

```
AIPerception::FListenerMap & UAIPerceptionSystem::GetListenersMap()
```

Границы Ctags · строки 202–202

```
202 Возвращает ListenerContainer
```

<a id="sym-1158034"></a>

## UAIPerceptionSystem::OnNewPawn

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 205 · prototype

```
void UAIPerceptionSystem::OnNewPawn(APawn & Pawn)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160581)

<a id="sym-1158035"></a>

## UAIPerceptionSystem::StartPlay

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 206 · prototype

```
void UAIPerceptionSystem::StartPlay()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160583)

<a id="sym-1158036"></a>

## UAIPerceptionSystem::RegisterSource

Source/Runtime/AIModule/Classes/Perception/AIPerceptionSystem.h, строка 217 · function

```
void UAIPerceptionSystem::RegisterSource(AActor & SourceActor)
```

AST · строки 217–227

```
219 Объявляет — FAISenseID SenseID = UAISense::GetSenseID<FSenseClass>();
220 Если (IsSenseInstantiated(SenseID) == false)
222   Вызывает RegisterSenseClass(FSenseClass::StaticClass())
223   Записывает в SenseID значение UAISense::GetSenseID<FSenseClass>()
224   Вызывает check(SenseID.IsValid())
226 Вызывает RegisterSource(SenseID, SourceActor)
```

<a id="sym-1158037"></a>

## FPerceptionChannelAllowList::FPerceptionChannelAllowList

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 42 · function

```
FPerceptionChannelAllowList::FPerceptionChannelAllowList()
```

AST · строки 42–43

```
42 Инициализирует — : AcceptedChannelsMask()
43 Пустое тело функции.
```

<a id="sym-1158038"></a>

## FPerceptionChannelAllowList::Clear

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 45 · function

```
void FPerceptionChannelAllowList::Clear()
```

Выполняет присваивание AcceptedChannelsMask из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в AcceptedChannelsMask значение 0
```

<a id="sym-1158039"></a>

## FPerceptionChannelAllowList::IsEmpty

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 50 · function

```
bool FPerceptionChannelAllowList::IsEmpty() const
```

AST · строки 50–53

```
52 Возвращает (AcceptedChannelsMask == 0)
```

<a id="sym-1158040"></a>

## FPerceptionChannelAllowList::FilterOutChannel

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 55 · function

```
FPerceptionChannelAllowList & FPerceptionChannelAllowList::FilterOutChannel(FAISenseID Channel)
```

Границы Ctags · строки 55–59

```
57 Обновляет AcceptedChannelsMask операцией &= с ~(1 << Channel)
58 Возвращает *this
```

<a id="sym-1158041"></a>

## FPerceptionChannelAllowList::AcceptChannel

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 61 · function

```
FPerceptionChannelAllowList & FPerceptionChannelAllowList::AcceptChannel(FAISenseID Channel)
```

Границы Ctags · строки 61–65

```
63 Обновляет AcceptedChannelsMask операцией |= с (1 << Channel)
64 Возвращает *this
```

<a id="sym-1158042"></a>

## FPerceptionChannelAllowList::ShouldRespondToChannel

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 67 · function

```
bool FPerceptionChannelAllowList::ShouldRespondToChannel(FAISenseID Channel) const
```

AST · строки 67–70

```
69 Возвращает (AcceptedChannelsMask & (1 << Channel)) != 0
```

<a id="sym-1158043"></a>

## FPerceptionChannelAllowList::MergeFilterIn

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 72 · function

```
FPerceptionChannelAllowList & FPerceptionChannelAllowList::MergeFilterIn(const FPerceptionChannelAllowList & OtherFilter)
```

Границы Ctags · строки 72–76

```
74 Обновляет AcceptedChannelsMask операцией |= с OtherFilter.AcceptedChannelsMask
75 Возвращает *this
```

<a id="sym-1158044"></a>

## FPerceptionChannelAllowList::GetAcceptedChannelsMask

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 78 · function

```
FFlagsContainer FPerceptionChannelAllowList::GetAcceptedChannelsMask() const
```

AST · строки 78–81

```
80 Возвращает AcceptedChannelsMask
```

<a id="sym-1158045"></a>

## FPerceptionChannelAllowList::FConstIterator::FConstIterator

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 91 · function

```
FPerceptionChannelAllowList::FConstIterator::FConstIterator(const FPerceptionChannelAllowList & InAllowList)
```

AST · строки 91–97

```
92 Инициализирует — : RemainingChannelsToTest((FFlagsContainer)-1) , AllowList(InAllowList) , CurrentIndex(INDEX_NONE)
96 Вызывает FindNextAcceptedChannel()
```

<a id="sym-1158046"></a>

## FPerceptionChannelAllowList::FConstIterator::FindNextAcceptedChannel

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 99 · function

```
void FPerceptionChannelAllowList::FConstIterator::FindNextAcceptedChannel()
```

AST · строки 99–107

```
101 Объявляет — const FFlagsContainer& Flags = AllowList.GetAcceptedChannelsMask();
103 Цикл с условием — while ((RemainingChannelsToTest & Flags) != 0 && ((1 << ++CurrentIndex) | Flags) == 0)
105   Обновляет RemainingChannelsToTest операцией &= с ~(1 << CurrentIndex)
```

<a id="sym-1158047"></a>

## FPerceptionChannelAllowList::FConstIterator::operator bool

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 109 · function

```
FPerceptionChannelAllowList::FConstIterator::operator bool() const
```

Границы Ctags · строки 109–112

```
111 Возвращает (RemainingChannelsToTest & AllowList.GetAcceptedChannelsMask()) != 0
```

<a id="sym-1158048"></a>

## FPerceptionChannelAllowList::FConstIterator::operator *

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 114 · function

```
int32 FPerceptionChannelAllowList::FConstIterator::operator *() const
```

AST · строки 114–117

```
116 Возвращает CurrentIndex
```

<a id="sym-1158049"></a>

## FPerceptionChannelAllowList::FConstIterator::operator ++

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 119 · function

```
void FPerceptionChannelAllowList::FConstIterator::operator ++()
```

AST · строки 119–124

```
122 Обновляет RemainingChannelsToTest операцией &= с ~(1 << CurrentIndex)
123 Вызывает FindNextAcceptedChannel()
```

<a id="sym-1158050"></a>

## FAIStimulus::GENERATED_USTRUCT_BODY

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 131 · prototype

```
FAIStimulus::GENERATED_USTRUCT_BODY() const
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1158051"></a>

## FAIStimulus::FAIStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 172 · prototype

```
FAIStimulus::FAIStimulus(const UAISense & Sense,float StimulusStrength,const FVector & InStimulusLocation,const FVector & InReceiverLocation,FResult Result=SensingSucceeded,FName InStimulusTag=NAME_None)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160592)

Комментарий исходника

```
this is the recommended constructor. Use others if you know what you're doing.
```

<a id="sym-1158052"></a>

## FAIStimulus::FAIStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 175 · function

```
FAIStimulus::FAIStimulus()
```

AST · строки 175–179

```
176 Инициализирует — : Age(NeverHappenedAge), ExpirationAge(NeverHappenedAge), Strength(-1.f), StimulusLocation(FAISystem::InvalidLocation) , ReceiverLocation(FAISystem::InvalidLocation), Tag(NAME_None), Type(FAISenseID::InvalidID()), bWantsToNotifyOnlyOnValueChange(false) , bSuccessfullySensed(false), bExpired(false)
179 Пустое тело функции.
```

<a id="sym-1158053"></a>

## FAIStimulus::SetExpirationAge

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 181 · function

```
FAIStimulus & FAIStimulus::SetExpirationAge(float InExpirationAge)
```

Границы Ctags · строки 181–181

```
181 Записывает в ExpirationAge значение InExpirationAge
181 Возвращает *this
```

<a id="sym-1158054"></a>

## FAIStimulus::SetStimulusAge

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 182 · function

```
FAIStimulus & FAIStimulus::SetStimulusAge(float StimulusAge)
```

Границы Ctags · строки 182–182

```
182 Записывает в Age значение StimulusAge
182 Возвращает *this
```

<a id="sym-1158055"></a>

## FAIStimulus::SetWantsNotifyOnlyOnValueChange

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 183 · function

```
FAIStimulus & FAIStimulus::SetWantsNotifyOnlyOnValueChange(bool InEnable)
```

Границы Ctags · строки 183–183

```
183 Записывает в bWantsToNotifyOnlyOnValueChange значение InEnable
183 Возвращает *this
```

<a id="sym-1158056"></a>

## FAIStimulus::GetAge

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 185 · function

```
float FAIStimulus::GetAge() const
```

AST · строки 185–185

```
185 Возвращает Strength > 0 ? Age : NeverHappenedAge
```

<a id="sym-1158057"></a>

## FAIStimulus::AgeStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 187 · function

```
bool FAIStimulus::AgeStimulus(float ConstPerceptionAgingRate)
```

AST · строки 187–191

```
189 Обновляет Age операцией += с ConstPerceptionAgingRate
190 Возвращает Age < ExpirationAge
```

<a id="sym-1158058"></a>

## FAIStimulus::WasSuccessfullySensed

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 192 · function

```
bool FAIStimulus::WasSuccessfullySensed() const
```

AST · строки 192–192

```
192 Возвращает bSuccessfullySensed
```

<a id="sym-1158059"></a>

## FAIStimulus::IsExpired

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 193 · function

```
bool FAIStimulus::IsExpired() const
```

AST · строки 193–193

```
193 Возвращает bExpired
```

<a id="sym-1158060"></a>

## FAIStimulus::MarkNoLongerSensed

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 194 · function

```
void FAIStimulus::MarkNoLongerSensed()
```

Выполняет присваивание bSuccessfullySensed из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 194–194

```
194 Записывает в bSuccessfullySensed значение false
```

<a id="sym-1158061"></a>

## FAIStimulus::MarkExpired

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 195 · function

```
void FAIStimulus::MarkExpired()
```

AST · строки 195–195

```
195 Записывает в bExpired значение true
195 Вызывает MarkNoLongerSensed()
```

<a id="sym-1158062"></a>

## FAIStimulus::IsActive

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 196 · function

```
bool FAIStimulus::IsActive() const
```

AST · строки 196–196

```
196 Возвращает WasSuccessfullySensed() == true && IsValid()
```

<a id="sym-1158063"></a>

## FAIStimulus::WantsToNotifyOnlyOnPerceptionChange

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 197 · function

```
bool FAIStimulus::WantsToNotifyOnlyOnPerceptionChange() const
```

AST · строки 197–197

```
197 Возвращает bWantsToNotifyOnlyOnValueChange
```

<a id="sym-1158064"></a>

## FAIStimulus::IsValid

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 198 · function

```
bool FAIStimulus::IsValid() const
```

AST · строки 198–198

```
198 Возвращает Type != FAISenseID::InvalidID() && GetAge() < NeverHappenedAge
```

<a id="sym-1158065"></a>

## FAIStimulus::GetDebugDescription

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 201 · prototype

```
FString FAIStimulus::GetDebugDescription() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160593)

<a id="sym-1158066"></a>

## FAISenseAffiliationFilter::FAISenseAffiliationFilter

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 210 · prototype

```
GENERATED_USTRUCT_BODY () FAISenseAffiliationFilter::FAISenseAffiliationFilter()
```

Явное объявление · строки 210–210

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1158067"></a>

## FAISenseAffiliationFilter::FAISenseAffiliationFilter

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 212 · function

```
FAISenseAffiliationFilter::FAISenseAffiliationFilter(bool bInDetectEnemies,bool bInDetectNeutrals,bool bInDetectFriendlies)
```

AST · строки 212–215

```
213 Инициализирует — : bDetectEnemies(bInDetectEnemies) , bDetectNeutrals(bInDetectNeutrals) , bDetectFriendlies(bInDetectFriendlies)
215 Пустое тело функции.
```

<a id="sym-1158068"></a>

## FAISenseAffiliationFilter::GetAsFlags

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 226 · function

```
uint8 FAISenseAffiliationFilter::GetAsFlags() const
```

AST · строки 226–226

```
226 Возвращает IntCastChecked<uint8>((bDetectEnemies << ETeamAttitude::Hostile) | (bDetectNeutrals << ETeamAttitude::Neutral) | (bDetectFriendlies << ETeamAttitude::Friendly))
```

<a id="sym-1158069"></a>

## FAISenseAffiliationFilter::ShouldDetectAll

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 227 · function

```
bool FAISenseAffiliationFilter::ShouldDetectAll() const
```

AST · строки 227–227

```
227 Возвращает (bDetectEnemies && bDetectNeutrals && bDetectFriendlies)
```

<a id="sym-1158070"></a>

## FAISenseAffiliationFilter::DetectAllFlags

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 229 · function

```
uint8 FAISenseAffiliationFilter::DetectAllFlags()
```

AST · строки 229–229

```
229 Возвращает (1 << ETeamAttitude::Hostile) | (1 << ETeamAttitude::Neutral) | (1 << ETeamAttitude::Friendly)
```

<a id="sym-1158071"></a>

## FAISenseAffiliationFilter::ShouldSenseTeam

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 231 · function

```
bool FAISenseAffiliationFilter::ShouldSenseTeam(FGenericTeamId TeamA,FGenericTeamId TeamB,uint8 AffiliationFlags)
```

AST · строки 231–235

```
233 Объявляет — static const uint8 AllFlags = DetectAllFlags();
234 Возвращает AffiliationFlags == AllFlags || ((1 << FGenericTeamId::GetAttitude(TeamA, TeamB)) & AffiliationFlags)
```

<a id="sym-1158072"></a>

## FAISenseAffiliationFilter::ShouldSenseTeam

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 237 · function

```
bool FAISenseAffiliationFilter::ShouldSenseTeam(const IGenericTeamAgentInterface * TeamAgent,const AActor & TargetActor,uint8 AffiliationFlags)
```

AST · строки 237–242

```
239 Объявляет — static const uint8 AllFlags = DetectAllFlags();
240 Возвращает AffiliationFlags == AllFlags || (TeamAgent == nullptr ? (AffiliationFlags & (1 << ETeamAttitude::Neutral)) : ((1 << TeamAgent->GetTeamAttitudeTowards(TargetActor)) & AffiliationFlags))
```

<a id="sym-1158073"></a>

## FPerceptionListener::FPerceptionListener

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 262 · prototype

```
FPerceptionListener::FPerceptionListener()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160594)

<a id="sym-1158074"></a>

## FPerceptionListener::FPerceptionListener

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 264 · prototype

```
FPerceptionListener::FPerceptionListener(UAIPerceptionComponent & InListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160595)

<a id="sym-1158075"></a>

## FPerceptionListener::UpdateListenerProperties

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 266 · prototype

```
void FPerceptionListener::UpdateListenerProperties(UAIPerceptionComponent & Listener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160597)

<a id="sym-1158076"></a>

## FPerceptionListener::operator ==

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 268 · function

```
bool FPerceptionListener::operator ==(const UAIPerceptionComponent * Other) const
```

AST · строки 268–268

```
268 Возвращает Listener.Get() == Other
```

<a id="sym-1158077"></a>

## FPerceptionListener::operator ==

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 269 · function

```
bool FPerceptionListener::operator ==(const FPerceptionListener & Other) const
```

Результат определяет оператор == для левого операнда Listener и правого операнда Other.Listener.

AST · строки 269–269

```
269 Возвращает Listener == Other.Listener
```

<a id="sym-1158078"></a>

## FPerceptionListener::CacheLocation

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 271 · prototype

```
void FPerceptionListener::CacheLocation()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160596)

<a id="sym-1158079"></a>

## FPerceptionListener::RegisterStimulus

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 273 · prototype

```
void FPerceptionListener::RegisterStimulus(AActor * Source,const FAIStimulus & Stimulus)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160598)

<a id="sym-1158080"></a>

## FPerceptionListener::HasAnyNewStimuli

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 275 · function

```
bool FPerceptionListener::HasAnyNewStimuli() const
```

AST · строки 275–275

```
275 Возвращает bHasStimulusToProcess
```

<a id="sym-1158081"></a>

## FPerceptionListener::ProcessStimuli

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 276 · prototype

```
void FPerceptionListener::ProcessStimuli()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160599)

<a id="sym-1158082"></a>

## FPerceptionListener::HasSense

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 278 · function

```
bool FPerceptionListener::HasSense(FAISenseID SenseID) const
```

Возвращает результат Filter.ShouldRespondToChannel с аргументами SenseID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 278–278

```
278 Возвращает Filter.ShouldRespondToChannel(SenseID)
```

<a id="sym-1158083"></a>

## FPerceptionListener::GetListenerID

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 283 · function

```
FPerceptionListenerID FPerceptionListener::GetListenerID() const
```

AST · строки 283–283

```
283 Возвращает ListenerID
```

<a id="sym-1158084"></a>

## FPerceptionListener::GetBodyActorName

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 285 · prototype

```
FName FPerceptionListener::GetBodyActorName() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160600)

<a id="sym-1158085"></a>

## FPerceptionListener::GetBodyActorUniqueID

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 286 · prototype

```
uint32 FPerceptionListener::GetBodyActorUniqueID() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160601)

<a id="sym-1158086"></a>

## FPerceptionListener::GetBodyActor

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 289 · prototype

```
const AActor * FPerceptionListener::GetBodyActor() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160602)

Комментарий исходника

```
Returns pointer to the actor representing this listener's physical body
```

<a id="sym-1158087"></a>

## FPerceptionListener::GetTeamAgent

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 291 · prototype

```
const IGenericTeamAgentInterface * FPerceptionListener::GetTeamAgent() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160603)

<a id="sym-1158088"></a>

## FPerceptionListener::SetListenerID

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 295 · function

```
void FPerceptionListener::SetListenerID(FPerceptionListenerID InListenerID)
```

Выполняет присваивание ListenerID из InListenerID. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 295–295

```
295 Записывает в ListenerID значение InListenerID
```

<a id="sym-1158089"></a>

## FPerceptionListener::MarkForStimulusProcessing

Source/Runtime/AIModule/Classes/Perception/AIPerceptionTypes.h, строка 296 · function

```
void FPerceptionListener::MarkForStimulusProcessing()
```

Выполняет присваивание bHasStimulusToProcess из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 296–296

```
296 Записывает в bHasStimulusToProcess значение true
```

<a id="sym-1158090"></a>

## DECLARE_DELEGATE_OneParam

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 17 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPerceptionListenerUpdateDelegate,const FPerceptionListener &)
```

Явное объявление · строки 17–17

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPerceptionListenerUpdateDelegate,const FPerceptionListener &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-1158091"></a>

## UAISense::GetWorld

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 64 · prototype

```
UWorld * UAISense::GetWorld() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160605)

<a id="sym-1158092"></a>

## UAISense::HardcodeSenseID

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 67 · prototype

```
void UAISense::HardcodeSenseID(TSubclassOf<UAISense> SenseClass,FAISenseID HardcodedID)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160606)

Комментарий исходника

```
use with caution! Needs to be called before any senses get instantiated or listeners registered. DOES NOT update any perceptions system instances
```

<a id="sym-1158093"></a>

## UAISense::GetSenseID

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 69 · function

```
FAISenseID UAISense::GetSenseID(const TSubclassOf<UAISense> SenseClass)
```

AST · строки 69–69

```
69 Возвращает SenseClass ? ((const UAISense*)SenseClass->GetDefaultObject())->SenseID : FAISenseID::InvalidID()
```

<a id="sym-1158094"></a>

## UAISense::GetSenseID

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 71 · function

```
FAISenseID UAISense::GetSenseID()
```

AST · строки 71–74

```
73 Возвращает GetDefault<TSense>()->GetSenseID()
```

<a id="sym-1158095"></a>

## UAISense::GetSenseID

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 75 · function

```
FAISenseID UAISense::GetSenseID() const
```

AST · строки 75–75

```
75 Возвращает SenseID
```

<a id="sym-1158096"></a>

## UAISense::WantsUpdateOnlyOnPerceptionValueChange

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 77 · function

```
bool UAISense::WantsUpdateOnlyOnPerceptionValueChange() const
```

AST · строки 77–77

```
77 Возвращает (NotifyType == EAISenseNotifyType::OnPerceptionChange)
```

<a id="sym-1158097"></a>

## UAISense::PostInitProperties

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 79 · prototype

```
void UAISense::PostInitProperties()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160607)

<a id="sym-1158098"></a>

## UAISense::ProgressTime

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 84 · function

```
bool UAISense::ProgressTime(float DeltaSeconds)
```

AST · строки 84–88

```
86 Обновляет TimeUntilNextUpdate операцией -= с DeltaSeconds
87 Возвращает TimeUntilNextUpdate <= 0.f
```

<a id="sym-1158099"></a>

## UAISense::Tick

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 90 · function

```
void UAISense::Tick()
```

AST · строки 90–96

```
92 Если (TimeUntilNextUpdate <= 0.f)
94   Записывает в TimeUntilNextUpdate значение Update()
```

<a id="sym-1158100"></a>

## UAISense::RegisterSource

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 99 · function

```
void UAISense::RegisterSource(AActor & SourceActors)
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1158101"></a>

## UAISense::UnregisterSource

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 100 · function

```
void UAISense::UnregisterSource(AActor & SourceActors)
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-1158102"></a>

## UAISense::RegisterWrappedEvent

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 102 · prototype

```
void UAISense::RegisterWrappedEvent(UAISenseEvent & PerceptionEvent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160613)

<a id="sym-1158103"></a>

## UAISense::UpdateSenseID

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 103 · prototype

```
FAISenseID UAISense::UpdateSenseID()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160612)

<a id="sym-1158104"></a>

## UAISense::NeedsNotificationOnForgetting

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 105 · function

```
bool UAISense::NeedsNotificationOnForgetting() const
```

AST · строки 105–105

```
105 Возвращает bNeedsForgettingNotification
```

<a id="sym-1158105"></a>

## UAISense::OnListenerForgetsActor

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 106 · function

```
void UAISense::OnListenerForgetsActor(const FPerceptionListener & Listener,AActor & ActorToForget)
```

AST · строки 106–106

```
106 Пустое тело функции.
```

<a id="sym-1158106"></a>

## UAISense::OnListenerForgetsAll

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 107 · function

```
void UAISense::OnListenerForgetsAll(const FPerceptionListener & Listener)
```

AST · строки 107–107

```
107 Пустое тело функции.
```

<a id="sym-1158107"></a>

## UAISense::OnNewListener

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 109 · function

```
void UAISense::OnNewListener(const FPerceptionListener & NewListener)
```

Передаёт управление OnNewListenerDelegate.ExecuteIfBound с аргументами NewListener. Сам вызов записан как отдельная инструкция.

AST · строки 109–109

```
109 Вызывает OnNewListenerDelegate.ExecuteIfBound(NewListener)
```

<a id="sym-1158108"></a>

## UAISense::OnListenerUpdate

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 110 · function

```
void UAISense::OnListenerUpdate(const FPerceptionListener & UpdatedListener)
```

Передаёт управление OnListenerUpdateDelegate.ExecuteIfBound с аргументами UpdatedListener. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает OnListenerUpdateDelegate.ExecuteIfBound(UpdatedListener)
```

<a id="sym-1158109"></a>

## UAISense::OnListenerRemoved

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 111 · function

```
void UAISense::OnListenerRemoved(const FPerceptionListener & RemovedListener)
```

Передаёт управление OnListenerRemovedDelegate.ExecuteIfBound с аргументами RemovedListener. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает OnListenerRemovedDelegate.ExecuteIfBound(RemovedListener)
```

<a id="sym-1158110"></a>

## UAISense::OnListenerConfigUpdated

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 112 · function

```
void UAISense::OnListenerConfigUpdated(const FPerceptionListener & UpdatedListener)
```

Передаёт управление OnListenerUpdate с аргументами UpdatedListener. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает OnListenerUpdate(UpdatedListener)
```

<a id="sym-1158111"></a>

## UAISense::WantsNewPawnNotification

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 114 · function

```
bool UAISense::WantsNewPawnNotification() const
```

AST · строки 114–114

```
114 Возвращает bWantsNewPawnNotification
```

<a id="sym-1158112"></a>

## UAISense::ShouldAutoRegisterAllPawnsAsSources

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 115 · function

```
bool UAISense::ShouldAutoRegisterAllPawnsAsSources() const
```

AST · строки 115–115

```
115 Возвращает bAutoRegisterAllPawnsAsSources
```

<a id="sym-1158113"></a>

## UAISense::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 118 · prototype

```
void UAISense::DescribeSelfToGameplayDebugger(const UAIPerceptionSystem & PerceptionSystem,FGameplayDebuggerCategory & DebuggerCategory) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160614)

<a id="sym-1158114"></a>

## UAISense::OnNewPawn

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 125 · prototype

```
void UAISense::OnNewPawn(APawn & NewPawn)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160609)

Комментарий исходника

```
gets called when perception system gets notified about new spawned pawn. 
@Note: do not call super implementation. It's used to detect when subclasses don't override it
```

<a id="sym-1158115"></a>

## UAISense::Update

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 128 · function

```
float UAISense::Update()
```

AST · строки 128–128

```
128 Возвращает FLT_MAX
```

<a id="sym-1158116"></a>

## UAISense::RequestImmediateUpdate

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 131 · function

```
void UAISense::RequestImmediateUpdate()
```

AST · строки 131–131

```
131 Записывает в TimeUntilNextUpdate значение 0.f
```

<a id="sym-1158117"></a>

## UAISense::RequestUpdateInSeconds

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 134 · function

```
void UAISense::RequestUpdateInSeconds(float UpdateInSeconds)
```

Выполняет присваивание TimeUntilNextUpdate из UpdateInSeconds. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 134–134

```
134 Записывает в TimeUntilNextUpdate значение UpdateInSeconds
```

<a id="sym-1158118"></a>

## UAISense::GetPerceptionSystem

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 136 · function

```
UAIPerceptionSystem * UAISense::GetPerceptionSystem()
```

AST · строки 136–136

```
136 Возвращает PerceptionSystemInstance
```

<a id="sym-1158119"></a>

## UAISense::SetSenseID

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 138 · prototype

```
void UAISense::SetSenseID(FAISenseID Index)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160610)

<a id="sym-1158120"></a>

## UAISense::GetListeners

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 142 · prototype

```
AIPerception::FListenerMap * UAISense::GetListeners()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160608)

Комментарий исходника

```
returning pointer rather then a reference to prevent users from
accidentally creating copies by creating non-reference local vars
```

<a id="sym-1158121"></a>

## UAISense::ForceSenseID

Source/Runtime/AIModule/Classes/Perception/AISense.h, строка 145 · prototype

```
void UAISense::ForceSenseID(FAISenseID SenseID)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160611)

Комментарий исходника

```
To be called only for BP-generated classes
```

<a id="sym-1158122"></a>

## UAISenseConfig::UAISenseConfig

Source/Runtime/AIModule/Classes/Perception/AISenseConfig.h, строка 41 · prototype

```
UAISenseConfig::UAISenseConfig(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1161.md#sym-1160615)

<a id="sym-1158123"></a>

## UAISenseConfig::GetSenseImplementation

Source/Runtime/AIModule/Classes/Perception/AISenseConfig.h, строка 43 · prototype

```
TSubclassOf<UAISense> UAISenseConfig::GetSenseImplementation() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160616)

<a id="sym-1158124"></a>

## UAISenseConfig::GetSenseID

Source/Runtime/AIModule/Classes/Perception/AISenseConfig.h, строка 45 · prototype

```
FAISenseID UAISenseConfig::GetSenseID() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160558)

<a id="sym-1158125"></a>

## UAISenseConfig::GetSenseName

Source/Runtime/AIModule/Classes/Perception/AISenseConfig.h, строка 46 · prototype

```
FString UAISenseConfig::GetSenseName() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160617)

<a id="sym-1158126"></a>

## UAISenseConfig::GetDebugColor

Source/Runtime/AIModule/Classes/Perception/AISenseConfig.h, строка 47 · function

```
FColor UAISenseConfig::GetDebugColor() const
```

AST · строки 47–47

```
47 Возвращает DebugColor
```

<a id="sym-1158127"></a>

## UAISenseConfig::SetMaxAge

Source/Runtime/AIModule/Classes/Perception/AISenseConfig.h, строка 48 · function

```
void UAISenseConfig::SetMaxAge(const float NewMaxAge)
```

Выполняет присваивание MaxAge из NewMaxAge. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 48–48

```
48 Записывает в MaxAge значение NewMaxAge
```

<a id="sym-1158128"></a>

## UAISenseConfig::GetMaxAge

Source/Runtime/AIModule/Classes/Perception/AISenseConfig.h, строка 49 · function

```
float UAISenseConfig::GetMaxAge() const
```

AST · строки 49–49

```
49 Возвращает MaxAge == 0.f ? FAIStimulus::NeverHappenedAge : MaxAge
```

<a id="sym-1158129"></a>

## UAISenseConfig::IsEnabled

Source/Runtime/AIModule/Classes/Perception/AISenseConfig.h, строка 52 · function

```
bool UAISenseConfig::IsEnabled() const
```

AST · строки 52–52

```
52 Возвращает bStartsEnabled
```

<a id="sym-1158130"></a>

## UAISenseConfig::GetStartsEnabled

Source/Runtime/AIModule/Classes/Perception/AISenseConfig.h, строка 54 · function

```
bool UAISenseConfig::GetStartsEnabled() const
```

AST · строки 54–54

```
54 Возвращает bStartsEnabled
```

<a id="sym-1158131"></a>

## UAISenseConfig::SetStartsEnabled

Source/Runtime/AIModule/Classes/Perception/AISenseConfig.h, строка 58 · function

```
void UAISenseConfig::SetStartsEnabled(bool bEnabled)
```

Выполняет присваивание bStartsEnabled из bEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 58–58

```
58 Записывает в bStartsEnabled значение bEnabled
```

<a id="sym-1158132"></a>

## UAISenseConfig::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Classes/Perception/AISenseConfig.h, строка 61 · prototype

```
void UAISenseConfig::DescribeSelfToGameplayDebugger(const UAIPerceptionComponent * PerceptionComponent,FGameplayDebuggerCategory * DebuggerCategory) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160619)

<a id="sym-1158133"></a>

## UAISenseConfig_Blueprint::GetSenseImplementation

Source/Runtime/AIModule/Classes/Perception/AISenseConfig_Blueprint.h, строка 23 · prototype

```
TSubclassOf<UAISense> UAISenseConfig_Blueprint::GetSenseImplementation() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160630)

<a id="sym-1158134"></a>

## UAISenseConfig_Damage::GetSenseImplementation

Source/Runtime/AIModule/Classes/Perception/AISenseConfig_Damage.h, строка 22 · prototype

```
TSubclassOf<UAISense> UAISenseConfig_Damage::GetSenseImplementation() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160635)

<a id="sym-1158135"></a>

## UAISenseConfig_Hearing::GetSenseImplementation

Source/Runtime/AIModule/Classes/Perception/AISenseConfig_Hearing.h, строка 40 · prototype

```
TSubclassOf<UAISense> UAISenseConfig_Hearing::GetSenseImplementation() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160625)

<a id="sym-1158136"></a>

## UAISenseConfig_Hearing::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Classes/Perception/AISenseConfig_Hearing.h, строка 43 · prototype

```
void UAISenseConfig_Hearing::DescribeSelfToGameplayDebugger(const UAIPerceptionComponent * PerceptionComponent,FGameplayDebuggerCategory * DebuggerCategory) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160626)

<a id="sym-1158137"></a>

## UAISenseConfig_Prediction::GetSenseImplementation

Source/Runtime/AIModule/Classes/Perception/AISenseConfig_Prediction.h, строка 17 · prototype

```
TSubclassOf<UAISense> UAISenseConfig_Prediction::GetSenseImplementation() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160628)

<a id="sym-1158138"></a>

## UAISenseConfig_Sight::GetSenseImplementation

Source/Runtime/AIModule/Classes/Perception/AISenseConfig_Sight.h, строка 55 · prototype

```
TSubclassOf<UAISense> UAISenseConfig_Sight::GetSenseImplementation() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160621)

<a id="sym-1158139"></a>

## UAISenseConfig_Sight::PostEditChangeChainProperty

Source/Runtime/AIModule/Classes/Perception/AISenseConfig_Sight.h, строка 58 · prototype

```
void UAISenseConfig_Sight::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160622)

<a id="sym-1158140"></a>

## UAISenseConfig_Sight::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Classes/Perception/AISenseConfig_Sight.h, строка 62 · prototype

```
void UAISenseConfig_Sight::DescribeSelfToGameplayDebugger(const UAIPerceptionComponent * PerceptionComponent,FGameplayDebuggerCategory * DebuggerCategory) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160623)

<a id="sym-1158141"></a>

## UAISenseConfig_Team::GetSenseImplementation

Source/Runtime/AIModule/Classes/Perception/AISenseConfig_Team.h, строка 18 · function

```
TSubclassOf<UAISense> UAISenseConfig_Team::GetSenseImplementation() const
```

Возвращает результат UAISense_Team::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–18

```
18 Возвращает UAISense_Team::StaticClass()
```

<a id="sym-1158142"></a>

## UAISenseConfig_Touch::GetSenseImplementation

Source/Runtime/AIModule/Classes/Perception/AISenseConfig_Touch.h, строка 21 · prototype

```
TSubclassOf<UAISense> UAISenseConfig_Touch::GetSenseImplementation() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160633)

<a id="sym-1158143"></a>

## UAISenseEvent::GetSenseID

Source/Runtime/AIModule/Classes/Perception/AISenseEvent.h, строка 18 · prototype

```
FAISenseID UAISenseEvent::GetSenseID() const
```

Явное объявление · строки 18–18

```
Объявление использует PURE_VIRTUAL. При CHECK_PUREVIRTUALS макрос разворачивается в = 0. В другой конфигурации базовое тело вызывает LowLevelFatalError и содержит переданные дополнительные выражения. Определения — Source/Runtime/Core/Public/Misc/CoreMiscDefines.h:99–103.
```

<a id="sym-1158144"></a>

## UAISenseEvent::DrawToVLog

Source/Runtime/AIModule/Classes/Perception/AISenseEvent.h, строка 21 · function

```
void UAISenseEvent::DrawToVLog(UObject & LogOwner) const
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-1158145"></a>

## UAISenseEvent::DrawToVLog

Source/Runtime/AIModule/Classes/Perception/AISenseEvent.h, строка 23 · function

```
void UAISenseEvent::DrawToVLog(UObject & LogOwner) const
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1158146"></a>

## UAISenseEvent_Damage::GetSenseID

Source/Runtime/AIModule/Classes/Perception/AISenseEvent_Damage.h, строка 20 · prototype

```
FAISenseID UAISenseEvent_Damage::GetSenseID() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160638)

<a id="sym-1158147"></a>

## UAISenseEvent_Damage::GetDamageEvent

Source/Runtime/AIModule/Classes/Perception/AISenseEvent_Damage.h, строка 22 · function

```
FAIDamageEvent UAISenseEvent_Damage::GetDamageEvent()
```

AST · строки 22–26

```
24 Вызывает Event.Compile()
25 Возвращает Event
```

<a id="sym-1158148"></a>

## UAISenseEvent_Hearing::UAISenseEvent_Hearing

Source/Runtime/AIModule/Classes/Perception/AISenseEvent_Hearing.h, строка 22 · prototype

```
UAISenseEvent_Hearing::UAISenseEvent_Hearing(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1161.md#sym-1160636)

<a id="sym-1158149"></a>

## UAISenseEvent_Hearing::GetSenseID

Source/Runtime/AIModule/Classes/Perception/AISenseEvent_Hearing.h, строка 23 · prototype

```
FAISenseID UAISenseEvent_Hearing::GetSenseID() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160637)

<a id="sym-1158150"></a>

## UAISenseEvent_Hearing::GetNoiseEvent

Source/Runtime/AIModule/Classes/Perception/AISenseEvent_Hearing.h, строка 25 · function

```
FAINoiseEvent UAISenseEvent_Hearing::GetNoiseEvent()
```

AST · строки 25–29

```
27 Вызывает Event.Compile()
28 Возвращает Event
```

<a id="sym-1158151"></a>

## UAISense_Blueprint::UAISense_Blueprint

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 33 · prototype

```
UAISense_Blueprint::UAISense_Blueprint(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1161.md#sym-1160639)

<a id="sym-1158152"></a>

## UAISense_Blueprint::OnUpdate

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 40 · prototype

```
float UAISense_Blueprint::OnUpdate(const TArray<UAISenseEvent * > & EventsToProcess)
```

Явное объявление · строки 40–40

```
40 Объявляет событие UAISense_Blueprint::OnUpdate для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1158153"></a>

## UAISense_Blueprint::OnListenerRegistered

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 46 · prototype

```
void UAISense_Blueprint::OnListenerRegistered(AActor * ActorListener,UAIPerceptionComponent * PerceptionComponent)
```

Явное объявление · строки 46–46

```
46 Объявляет событие UAISense_Blueprint::OnListenerRegistered для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1158154"></a>

## UAISense_Blueprint::OnListenerUpdated

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 52 · prototype

```
void UAISense_Blueprint::OnListenerUpdated(AActor * ActorListener,UAIPerceptionComponent * PerceptionComponent)
```

Явное объявление · строки 52–52

```
52 Объявляет событие UAISense_Blueprint::OnListenerUpdated для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1158155"></a>

## UAISense_Blueprint::OnListenerUnregistered

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 58 · prototype

```
void UAISense_Blueprint::OnListenerUnregistered(AActor * ActorListener,UAIPerceptionComponent * PerceptionComponent)
```

Явное объявление · строки 58–58

```
58 Объявляет событие UAISense_Blueprint::OnListenerUnregistered для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1158156"></a>

## UAISense_Blueprint::GetAllListenerActors

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 61 · prototype

```
void UAISense_Blueprint::GetAllListenerActors(TArray<AActor * > & ListenerActors) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160647)

<a id="sym-1158157"></a>

## UAISense_Blueprint::GetAllListenerComponents

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 64 · prototype

```
void UAISense_Blueprint::GetAllListenerComponents(TArray<UAIPerceptionComponent * > & ListenerComponents) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160648)

<a id="sym-1158158"></a>

## UAISense_Blueprint::K2_OnNewPawn

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 68 · prototype

```
void UAISense_Blueprint::K2_OnNewPawn(APawn * NewPawn)
```

Явное объявление · строки 68–68

```
68 Объявляет событие UAISense_Blueprint::K2_OnNewPawn для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-1158159"></a>

## UAISense_Blueprint::UpdateSenseID

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 70 · prototype

```
FAISenseID UAISense_Blueprint::UpdateSenseID()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160646)

<a id="sym-1158160"></a>

## UAISense_Blueprint::RegisterWrappedEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 71 · prototype

```
void UAISense_Blueprint::RegisterWrappedEvent(UAISenseEvent & PerceptionEvent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160643)

<a id="sym-1158161"></a>

## UAISense_Blueprint::OnNewPawn

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 74 · prototype

```
void UAISense_Blueprint::OnNewPawn(APawn & NewPawn)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160644)

<a id="sym-1158162"></a>

## UAISense_Blueprint::Update

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 75 · prototype

```
float UAISense_Blueprint::Update()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160645)

<a id="sym-1158163"></a>

## UAISense_Blueprint::OnNewListenerImpl

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 77 · prototype

```
void UAISense_Blueprint::OnNewListenerImpl(const FPerceptionListener & NewListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160640)

<a id="sym-1158164"></a>

## UAISense_Blueprint::OnListenerUpdateImpl

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 78 · prototype

```
void UAISense_Blueprint::OnListenerUpdateImpl(const FPerceptionListener & UpdatedListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160641)

<a id="sym-1158165"></a>

## UAISense_Blueprint::OnListenerRemovedImpl

Source/Runtime/AIModule/Classes/Perception/AISense_Blueprint.h, строка 79 · prototype

```
void UAISense_Blueprint::OnListenerRemovedImpl(const FPerceptionListener & UpdatedListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160642)

<a id="sym-1158166"></a>

## FAIDamageEvent::FAIDamageEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Damage.h, строка 47 · prototype

```
FAIDamageEvent::FAIDamageEvent()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160649)

<a id="sym-1158167"></a>

## FAIDamageEvent::FAIDamageEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Damage.h, строка 48 · prototype

```
FAIDamageEvent::FAIDamageEvent(AActor * InDamagedActor,AActor * InInstigator,float DamageAmount,const FVector & EventLocation,const FVector & InHitLocation=FAISystem::InvalidLocation,FName InTag=NAME_None)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160650)

<a id="sym-1158168"></a>

## FAIDamageEvent::Compile

Source/Runtime/AIModule/Classes/Perception/AISense_Damage.h, строка 49 · prototype

```
void FAIDamageEvent::Compile()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160651)

<a id="sym-1158169"></a>

## FAIDamageEvent::IsValid

Source/Runtime/AIModule/Classes/Perception/AISense_Damage.h, строка 51 · function

```
bool FAIDamageEvent::IsValid() const
```

Результат определяет оператор != для левого операнда DamagedActor и правого операнда nullptr.

AST · строки 51–54

```
53 Возвращает DamagedActor != nullptr
```

<a id="sym-1158170"></a>

## FAIDamageEvent::GetDamagedActorAsPerceptionListener

Source/Runtime/AIModule/Classes/Perception/AISense_Damage.h, строка 56 · prototype

```
IAIPerceptionListenerInterface * FAIDamageEvent::GetDamagedActorAsPerceptionListener() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160652)

<a id="sym-1158171"></a>

## UAISense_Damage::RegisterEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Damage.h, строка 68 · prototype

```
void UAISense_Damage::RegisterEvent(const FAIDamageEvent & Event)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160655)

<a id="sym-1158172"></a>

## UAISense_Damage::RegisterWrappedEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Damage.h, строка 69 · prototype

```
void UAISense_Damage::RegisterWrappedEvent(UAISenseEvent & PerceptionEvent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160656)

<a id="sym-1158173"></a>

## UAISense_Damage::ReportDamageEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Damage.h, строка 73 · prototype

```
void UAISense_Damage::ReportDamageEvent(UObject * WorldContextObject,AActor * DamagedActor,AActor * Instigator,float DamageAmount,FVector EventLocation,FVector HitLocation,FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160657)

Комментарий исходника

```
EventLocation will be reported as Instigator's location at the moment of event happening
```

<a id="sym-1158174"></a>

## UAISense_Damage::Update

Source/Runtime/AIModule/Classes/Perception/AISense_Damage.h, строка 76 · prototype

```
float UAISense_Damage::Update()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160654)

<a id="sym-1158175"></a>

## FAINoiseEvent::FAINoiseEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 56 · prototype

```
FAINoiseEvent::FAINoiseEvent()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160658)

<a id="sym-1158176"></a>

## FAINoiseEvent::FAINoiseEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 57 · prototype

```
FAINoiseEvent::FAINoiseEvent(AActor * InInstigator,const FVector & InNoiseLocation,float InLoudness=1.f,float InMaxRange=0.f,FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160659)

<a id="sym-1158177"></a>

## FAINoiseEvent::Compile

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 60 · prototype

```
void FAINoiseEvent::Compile()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160660)

Комментарий исходника

```
Verifies and calculates derived data
```

<a id="sym-1158178"></a>

## UAISense_Hearing::FDigestedHearingProperties::FDigestedHearingProperties

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 82 · prototype

```
UAISense_Hearing::FDigestedHearingProperties::FDigestedHearingProperties(const UAISenseConfig_Hearing & SenseConfig)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160661)

<a id="sym-1158179"></a>

## UAISense_Hearing::FDigestedHearingProperties::FDigestedHearingProperties

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 83 · prototype

```
UAISense_Hearing::FDigestedHearingProperties::FDigestedHearingProperties()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160662)

<a id="sym-1158180"></a>

## UAISense_Hearing::RegisterEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 88 · prototype

```
void UAISense_Hearing::RegisterEvent(const FAINoiseEvent & Event)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160671)

<a id="sym-1158181"></a>

## UAISense_Hearing::RegisterEventsBatch

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 89 · prototype

```
void UAISense_Hearing::RegisterEventsBatch(const TArray<FAINoiseEvent> & Events)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160672)

<a id="sym-1158182"></a>

## UAISense_Hearing::PostInitProperties

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 91 · prototype

```
void UAISense_Hearing::PostInitProperties()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160664)

<a id="sym-1158183"></a>

## UAISense_Hearing::RegisterWrappedEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 94 · prototype

```
void UAISense_Hearing::RegisterWrappedEvent(UAISenseEvent & PerceptionEvent)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160673)

Комментарий исходника

```
part of BP interface. Translates PerceptionEvent to FAINoiseEvent and call RegisterEvent(const FAINoiseEvent& Event)
```

<a id="sym-1158184"></a>

## UAISense_Hearing::ReportNoiseEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 106 · prototype

```
void UAISense_Hearing::ReportNoiseEvent(UObject * WorldContextObject,FVector NoiseLocation,float Loudness=1.f,AActor * Instigator=nullptr,float MaxRange=0.f,FName Tag=NAME_None)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160666)

Комментарий исходника

```
Report a noise event.

@param NoiseLocation Location of the noise.
@param Loudness Loudness of the noise. If MaxRange is non-zero, modifies MaxRange, otherwise modifies the squared distance of the sensor's range.
@param Instigator Actor that triggered the noise.
@param MaxRange Max range at which the sound can be heard, multiplied by Loudness. Values <= 0 mean no limit (still limited by listener's range however).
@param Tag Identifier for the event.
```

<a id="sym-1158185"></a>

## UAISense_Hearing::Update

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 109 · prototype

```
float UAISense_Hearing::Update()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160670)

<a id="sym-1158186"></a>

## UAISense_Hearing::RegisterMakeNoiseDelegate

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 110 · prototype

```
void UAISense_Hearing::RegisterMakeNoiseDelegate()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160665)

<a id="sym-1158187"></a>

## UAISense_Hearing::OnNewListenerImpl

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 112 · prototype

```
void UAISense_Hearing::OnNewListenerImpl(const FPerceptionListener & NewListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160667)

<a id="sym-1158188"></a>

## UAISense_Hearing::OnListenerUpdateImpl

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 113 · prototype

```
void UAISense_Hearing::OnListenerUpdateImpl(const FPerceptionListener & UpdatedListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160668)

<a id="sym-1158189"></a>

## UAISense_Hearing::OnListenerRemovedImpl

Source/Runtime/AIModule/Classes/Perception/AISense_Hearing.h, строка 114 · prototype

```
void UAISense_Hearing::OnListenerRemovedImpl(const FPerceptionListener & RemovedListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160669)

<a id="sym-1158190"></a>

## FAIPredictionEvent::FAIPredictionEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Prediction.h, строка 29 · function

```
FAIPredictionEvent::FAIPredictionEvent()
```

AST · строки 29–29

```
29 Инициализирует — : Requestor(nullptr), PredictedActor(nullptr)
29 Пустое тело функции.
```

<a id="sym-1158191"></a>

## FAIPredictionEvent::FAIPredictionEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Prediction.h, строка 31 · function

```
FAIPredictionEvent::FAIPredictionEvent(AActor * InRequestor,AActor * InPredictedActor,float PredictionTime)
```

AST · строки 31–34

```
32 Инициализирует — : Requestor(InRequestor), PredictedActor(InPredictedActor), TimeToPredict(PredictionTime)
33 Пустое тело функции.
```

<a id="sym-1158192"></a>

## UAISense_Prediction::RegisterEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Prediction.h, строка 46 · prototype

```
void UAISense_Prediction::RegisterEvent(const FAIPredictionEvent & Event)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160676)

<a id="sym-1158193"></a>

## UAISense_Prediction::RequestControllerPredictionEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Prediction.h, строка 51 · prototype

```
void UAISense_Prediction::RequestControllerPredictionEvent(AAIController * Requestor,AActor * PredictedActor,float PredictionTime)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160677)

Комментарий исходника

```
Asks perception system to supply Requestor with PredictedActor's predicted location in PredictionTime seconds
Location is being predicted based on PredicterActor's current location and velocity
```

<a id="sym-1158194"></a>

## UAISense_Prediction::RequestPawnPredictionEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Prediction.h, строка 56 · prototype

```
void UAISense_Prediction::RequestPawnPredictionEvent(APawn * Requestor,AActor * PredictedActor,float PredictionTime)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160678)

Комментарий исходника

```
Asks perception system to supply Requestor with PredictedActor's predicted location in PredictionTime seconds
Location is being predicted based on PredicterActor's current location and velocity
```

<a id="sym-1158195"></a>

## UAISense_Prediction::Update

Source/Runtime/AIModule/Classes/Perception/AISense_Prediction.h, строка 59 · prototype

```
float UAISense_Prediction::Update()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160675)

<a id="sym-1158196"></a>

## FAISightEvent::FAISightEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 43 · function

```
FAISightEvent::FAISightEvent()
```

AST · строки 43–43

```
43 Инициализирует — : SeenActor(nullptr), Observer(nullptr)
43 Пустое тело функции.
```

<a id="sym-1158197"></a>

## FAISightEvent::FAISightEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 45 · function

```
FAISightEvent::FAISightEvent(AActor * InSeenActor,AActor * InObserver,ESightPerceptionEventName::Type InEventType)
```

AST · строки 45–48

```
46 Инициализирует — : Age(0.f), EventType(InEventType), SeenActor(InSeenActor), Observer(InObserver)
47 Пустое тело функции.
```

<a id="sym-1158198"></a>

## FAISightTarget::FAISightTarget

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 64 · prototype

```
FAISightTarget::FAISightTarget(AActor * InTarget=NULL,FGenericTeamId InTeamId=FGenericTeamId::NoTeam)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160681)

<a id="sym-1158199"></a>

## FAISightTarget::GetLocationSimple

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 66 · function

```
FVector FAISightTarget::GetLocationSimple() const
```

AST · строки 66–70

```
68 Объявляет — const AActor* TargetPtr = Target.Get();
69 Возвращает TargetPtr ? TargetPtr->GetActorLocation() : FVector::ZeroVector
```

<a id="sym-1158200"></a>

## FAISightTarget::GetTargetActor

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 72 · function

```
const AActor * FAISightTarget::GetTargetActor() const
```

Возвращает результат Target.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает Target.Get()
```

<a id="sym-1158201"></a>

## FAISightQuery::FAISightQuery

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 118 · function

```
FAISightQuery::FAISightQuery(FPerceptionListenerID ListenerId=FPerceptionListenerID::InvalidID (),FAISightTarget::FTargetId Target=FAISightTarget::InvalidTargetId)
```

AST · строки 118–123

```
119 Инициализирует — : ObserverId(ListenerId), TargetId(Target), Score(0), Importance(0), LastSeenLocation(FAISystem::InvalidLocation), UserData(0)
121 Записывает в FrameInfo.bLastResult значение false
122 Записывает в FrameInfo.LastProcessedFrameNumber значение GFrameCounter
```

<a id="sym-1158202"></a>

## FAISightQuery::GetAge

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 128 · function

```
float FAISightQuery::GetAge() const
```

AST · строки 128–131

```
130 Возвращает (float)(GFrameCounter - FrameInfo.LastProcessedFrameNumber)
```

<a id="sym-1158203"></a>

## FAISightQuery::RecalcScore

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 136 · function

```
void FAISightQuery::RecalcScore()
```

AST · строки 136–139

```
138 Записывает в Score значение GetAge() + Importance
```

<a id="sym-1158204"></a>

## FAISightQuery::OnProcessed

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 141 · function

```
void FAISightQuery::OnProcessed()
```

Выполняет присваивание FrameInfo.LastProcessedFrameNumber из GFrameCounter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 141–144

```
143 Записывает в FrameInfo.LastProcessedFrameNumber значение GFrameCounter
```

<a id="sym-1158205"></a>

## FAISightQuery::ForgetPreviousResult

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 146 · function

```
void FAISightQuery::ForgetPreviousResult()
```

AST · строки 146–150

```
148 Записывает в LastSeenLocation значение FAISystem::InvalidLocation
149 Вызывает SetLastResult(false)
```

<a id="sym-1158206"></a>

## FAISightQuery::GetLastResult

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 152 · function

```
bool FAISightQuery::GetLastResult() const
```

AST · строки 152–155

```
154 Возвращает FrameInfo.bLastResult
```

<a id="sym-1158207"></a>

## FAISightQuery::SetLastResult

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 157 · function

```
void FAISightQuery::SetLastResult(const bool bValue)
```

Выполняет присваивание FrameInfo.bLastResult из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 157–160

```
159 Записывает в FrameInfo.bLastResult значение bValue
```

<a id="sym-1158208"></a>

## FAISightQuery::SetTraceInfo

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 165 · function

```
void FAISightQuery::SetTraceInfo(const FTraceHandle & TraceHandle)
```

AST · строки 165–170

```
167 Вызывает check((TraceHandle._Data.Index & (static_cast<uint32>(1) << 31)) == 0)
168 Записывает в TraceInfo.Index значение TraceHandle._Data.Index
169 Записывает в TraceInfo.FrameNumber значение TraceHandle._Data.FrameNumber
```

<a id="sym-1158209"></a>

## FAISightQuery::FSortPredicate::FSortPredicate

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 175 · function

```
FAISightQuery::FSortPredicate::FSortPredicate()
```

AST · строки 175–176

```
176 Пустое тело функции.
```

<a id="sym-1158210"></a>

## FAISightQuery::FSortPredicate::operator ()

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 178 · function

```
bool FAISightQuery::FSortPredicate::operator ()(const FAISightQuery & A,const FAISightQuery & B) const
```

Результат определяет оператор > для левого операнда A.Score и правого операнда B.Score.

AST · строки 178–181

```
180 Возвращает A.Score > B.Score
```

<a id="sym-1158211"></a>

## FAISightQueryID::FAISightQueryID

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 190 · function

```
FAISightQueryID::FAISightQueryID(FPerceptionListenerID ListenerId=FPerceptionListenerID::InvalidID (),FAISightTarget::FTargetId Target=FAISightTarget::InvalidTargetId)
```

AST · строки 190–193

```
191 Инициализирует — : ObserverId(ListenerId), TargetId(Target)
192 Пустое тело функции.
```

<a id="sym-1158212"></a>

## FAISightQueryID::FAISightQueryID

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 195 · function

```
FAISightQueryID::FAISightQueryID(const FAISightQuery & Query)
```

AST · строки 195–198

```
196 Инициализирует — : ObserverId(Query.ObserverId), TargetId(Query.TargetId)
197 Пустое тело функции.
```

<a id="sym-1158213"></a>

## DECLARE_DELEGATE_FiveParams

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 201 · prototype

```
DECLARE_DELEGATE_FiveParams(FOnPendingVisibilityQueryProcessedDelegate,const FAISightQueryID &,const bool,const float,const FVector &,const TOptional<int32> &)
```

Явное объявление · строки 201–201

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPendingVisibilityQueryProcessedDelegate,const FAISightQueryID &,const bool,const float,const FVector &,const TOptional<int32> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:84  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type, Param4Type, Param5Type))
```

<a id="sym-1158214"></a>

## UAISense_Sight::FDigestedSightProperties::FDigestedSightProperties

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 219 · prototype

```
UAISense_Sight::FDigestedSightProperties::FDigestedSightProperties()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160683)

<a id="sym-1158215"></a>

## UAISense_Sight::FDigestedSightProperties::FDigestedSightProperties

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 220 · prototype

```
UAISense_Sight::FDigestedSightProperties::FDigestedSightProperties(const UAISenseConfig_Sight & SenseConfig)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160682)

<a id="sym-1158216"></a>

## UAISense_Sight::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 284 · prototype

```
UAISense_Sight::UE_MT_DECLARE_TS_RW_ACCESS_DETECTOR(QueriesListAccessDetector)
```

[Одноимённые определения макроса](macros.md#macro-1951)

<a id="sym-1158217"></a>

## UAISense_Sight::PostInitProperties

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 288 · prototype

```
void UAISense_Sight::PostInitProperties()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160686)

<a id="sym-1158218"></a>

## UAISense_Sight::RegisterEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 290 · prototype

```
void UAISense_Sight::RegisterEvent(const FAISightEvent & Event)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160706)

<a id="sym-1158219"></a>

## UAISense_Sight::RegisterSource

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 292 · prototype

```
void UAISense_Sight::RegisterSource(AActor & SourceActors)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160707)

<a id="sym-1158220"></a>

## UAISense_Sight::UnregisterSource

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 293 · prototype

```
void UAISense_Sight::UnregisterSource(AActor & SourceActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160708)

<a id="sym-1158221"></a>

## UAISense_Sight::OnListenerForgetsActor

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 295 · prototype

```
void UAISense_Sight::OnListenerForgetsActor(const FPerceptionListener & Listener,AActor & ActorToForget)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160726)

<a id="sym-1158222"></a>

## UAISense_Sight::OnListenerForgetsAll

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 296 · prototype

```
void UAISense_Sight::OnListenerForgetsAll(const FPerceptionListener & Listener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160728)

<a id="sym-1158223"></a>

## UAISense_Sight::DescribeSelfToGameplayDebugger

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 299 · prototype

```
void UAISense_Sight::DescribeSelfToGameplayDebugger(const UAIPerceptionSystem & PerceptionSystem,FGameplayDebuggerCategory & DebuggerCategory) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160730)

<a id="sym-1158224"></a>

## UAISense_Sight::Update

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 303 · prototype

```
float UAISense_Sight::Update()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160694)

<a id="sym-1158225"></a>

## UAISense_Sight::ComputeVisibility

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 305 · prototype

```
EVisibilityResult UAISense_Sight::ComputeVisibility(UWorld * World,FAISightQuery & SightQuery,FPerceptionListener & Listener,const AActor * ListenerActor,FAISightTarget & Target,AActor * TargetActor,const FDigestedSightProperties & PropDigest,float & OutStimulusStrength,FVector & OutSeenLocation,int32 & OutNumberOfLoSChecksPerformed,int32 & OutNumberOfAsyncLosCheckRequested) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160698)

<a id="sym-1158226"></a>

## UAISense_Sight::ShouldAutomaticallySeeTarget

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 306 · prototype

```
bool UAISense_Sight::ShouldAutomaticallySeeTarget(const FDigestedSightProperties & PropDigest,FAISightQuery * SightQuery,FPerceptionListener & Listener,AActor * TargetActor,float & OutStimulusStrength) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160687)

<a id="sym-1158227"></a>

## UAISense_Sight::UpdateQueryVisibilityStatus

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 309 · prototype

```
void UAISense_Sight::UpdateQueryVisibilityStatus(FAISightQuery & SightQuery,FPerceptionListener & Listener,const bool bIsVisible,const FVector & SeenLocation,const float StimulusStrength,AActor * TargetActor,const FVector & TargetLocation) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160699)

<a id="sym-1158228"></a>

## UAISense_Sight::UpdateQueryVisibilityStatus

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 310 · prototype

```
void UAISense_Sight::UpdateQueryVisibilityStatus(FAISightQuery & SightQuery,FPerceptionListener & Listener,const bool bIsVisible,const FVector & SeenLocation,const float StimulusStrength,AActor & TargetActor,const FVector & TargetLocation) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160700)

<a id="sym-1158229"></a>

## UAISense_Sight::OnPendingCanBeSeenQueryProcessed

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 312 · prototype

```
void UAISense_Sight::OnPendingCanBeSeenQueryProcessed(const FAISightQueryID & QueryID,const bool bIsVisible,const float StimulusStrength,const FVector & SeenLocation,const TOptional<int32> & UserData)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160701)

<a id="sym-1158230"></a>

## UAISense_Sight::OnPendingTraceQueryProcessed

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 313 · prototype

```
void UAISense_Sight::OnPendingTraceQueryProcessed(const FTraceHandle & TraceHandle,FTraceDatum & TraceDatum)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160703)

<a id="sym-1158231"></a>

## UAISense_Sight::OnPendingQueryProcessed

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 314 · prototype

```
void UAISense_Sight::OnPendingQueryProcessed(const int32 SightQueryIndex,const bool bIsVisible,const float StimulusStrength,const FVector & SeenLocation,const TOptional<int32> & UserData,const TOptional<AActor * > InTargetActor=NullOpt)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160705)

<a id="sym-1158232"></a>

## UAISense_Sight::OnNewListenerImpl

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 316 · prototype

```
void UAISense_Sight::OnNewListenerImpl(const FPerceptionListener & NewListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160711)

<a id="sym-1158233"></a>

## UAISense_Sight::OnListenerUpdateImpl

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 317 · prototype

```
void UAISense_Sight::OnListenerUpdateImpl(const FPerceptionListener & UpdatedListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160714)

<a id="sym-1158234"></a>

## UAISense_Sight::OnListenerRemovedImpl

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 318 · prototype

```
void UAISense_Sight::OnListenerRemovedImpl(const FPerceptionListener & RemovedListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160720)

<a id="sym-1158235"></a>

## UAISense_Sight::OnListenerConfigUpdated

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 319 · prototype

```
void UAISense_Sight::OnListenerConfigUpdated(const FPerceptionListener & UpdatedListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160719)

<a id="sym-1158236"></a>

## UAISense_Sight::GenerateQueriesForListener

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 321 · prototype

```
void UAISense_Sight::GenerateQueriesForListener(const FPerceptionListener & Listener,const FDigestedSightProperties & PropertyDigest,const TFunction<void (FAISightQuery &)> & OnAddedFunc=nullptr)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160712)

<a id="sym-1158237"></a>

## UAISense_Sight::RemoveAllQueriesByListener

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 323 · prototype

```
void UAISense_Sight::RemoveAllQueriesByListener(const FPerceptionListener & Listener,const TFunction<void (const FAISightQuery &)> & OnRemoveFunc=nullptr)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160721)

<a id="sym-1158238"></a>

## UAISense_Sight::RemoveAllQueriesToTarget

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 324 · prototype

```
void UAISense_Sight::RemoveAllQueriesToTarget(const FAISightTarget::FTargetId & TargetId,const TFunction<void (const FAISightQuery &)> & OnRemoveFunc=nullptr)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160723)

<a id="sym-1158239"></a>

## UAISense_Sight::RemoveAllQueriesToTarget_Internal

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 326 · prototype

```
void UAISense_Sight::RemoveAllQueriesToTarget_Internal(const FAISightTarget::FTargetId & TargetId,const TFunction<void (const FAISightQuery &)> & OnRemoveFunc=nullptr)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160724)

Комментарий исходника

```
RemoveAllQueriesToTarget version that need to already have a write access on QueriesListAccessDetector
```

<a id="sym-1158240"></a>

## UAISense_Sight::RegisterTarget

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 329 · prototype

```
bool UAISense_Sight::RegisterTarget(AActor & TargetActor,const TFunction<void (FAISightQuery &)> & OnAddedFunc=nullptr)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160710)

Комментарий исходника

```
returns information whether new LoS queries have been added
```

<a id="sym-1158241"></a>

## UAISense_Sight::CalcQueryImportance

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 331 · prototype

```
float UAISense_Sight::CalcQueryImportance(const FPerceptionListener & Listener,const FVector & TargetLocation,const float SightRadiusSq) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160685)

<a id="sym-1158242"></a>

## UAISense_Sight::RegisterNewQuery

Source/Runtime/AIModule/Classes/Perception/AISense_Sight.h, строка 332 · prototype

```
bool UAISense_Sight::RegisterNewQuery(const FPerceptionListener & Listener,const IGenericTeamAgentInterface * ListenersTeamAgent,const AActor & TargetActor,const FAISightTarget::FTargetId & TargetId,const FVector & TargetLocation,const FDigestedSightProperties & PropDigest,const TFunction<void (FAISightQuery &)> & OnAddedFunc)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160713)

<a id="sym-1158243"></a>

## FAITeamStimulusEvent::FAITeamStimulusEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Team.h, строка 35 · function

```
FAITeamStimulusEvent::FAITeamStimulusEvent()
```

AST · строки 35–35

```
35 Инициализирует — : Broadcaster(nullptr), Enemy(nullptr)
35 Пустое тело функции.
```

<a id="sym-1158244"></a>

## FAITeamStimulusEvent::FAITeamStimulusEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Team.h, строка 36 · prototype

```
FAITeamStimulusEvent::FAITeamStimulusEvent(AActor * InBroadcaster,AActor * InEnemy,const FVector & InLastKnowLocation,float EventRange,float PassedInfoAge=0.f,float InStrength=1.f)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160731)

<a id="sym-1158245"></a>

## FAITeamStimulusEvent::CacheBroadcastLocation

Source/Runtime/AIModule/Classes/Perception/AISense_Team.h, строка 38 · function

```
void FAITeamStimulusEvent::CacheBroadcastLocation()
```

AST · строки 38–41

```
40 Записывает в BroadcastLocation значение Broadcaster ? Broadcaster->GetActorLocation() : FAISystem::InvalidLocation
```

<a id="sym-1158246"></a>

## FAITeamStimulusEvent::GetBroadcastLocation

Source/Runtime/AIModule/Classes/Perception/AISense_Team.h, строка 43 · function

```
const FVector & FAITeamStimulusEvent::GetBroadcastLocation() const
```

Границы Ctags · строки 43–46

```
45 Возвращает BroadcastLocation
```

<a id="sym-1158247"></a>

## UAISense_Team::RegisterEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Team.h, строка 58 · prototype

```
void UAISense_Team::RegisterEvent(const FAITeamStimulusEvent & Event)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160734)

<a id="sym-1158248"></a>

## UAISense_Team::Update

Source/Runtime/AIModule/Classes/Perception/AISense_Team.h, строка 61 · prototype

```
float UAISense_Team::Update()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160733)

<a id="sym-1158249"></a>

## FAITouchEvent::FAITouchEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Touch.h, строка 31 · prototype

```
FAITouchEvent::FAITouchEvent()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1158250"></a>

## FAITouchEvent::FAITouchEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Touch.h, строка 33 · function

```
FAITouchEvent::FAITouchEvent(AActor * InTouchReceiver,AActor * InOtherActor,const FVector & EventLocation)
```

AST · строки 33–37

```
34 Инициализирует — : Location(EventLocation), TouchReceiver(InTouchReceiver), OtherActor(InOtherActor)
36 Записывает в TeamIdentifier значение FGenericTeamId::GetTeamIdentifier(InOtherActor)
```

<a id="sym-1158251"></a>

## FAITouchEvent::GetTouchedActorAsPerceptionListener

Source/Runtime/AIModule/Classes/Perception/AISense_Touch.h, строка 39 · prototype

```
IAIPerceptionListenerInterface * FAITouchEvent::GetTouchedActorAsPerceptionListener() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160735)

<a id="sym-1158252"></a>

## UAISense_Touch::RegisterEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Touch.h, строка 51 · prototype

```
void UAISense_Touch::RegisterEvent(const FAITouchEvent & Event)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160743)

<a id="sym-1158253"></a>

## UAISense_Touch::ReportTouchEvent

Source/Runtime/AIModule/Classes/Perception/AISense_Touch.h, строка 54 · prototype

```
void UAISense_Touch::ReportTouchEvent(UObject * WorldContextObject,AActor * TouchReceiver,AActor * OtherActor,FVector Location)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160744)

<a id="sym-1158254"></a>

## UAISense_Touch::FDigestedTouchProperties::FDigestedTouchProperties

Source/Runtime/AIModule/Classes/Perception/AISense_Touch.h, строка 62 · prototype

```
UAISense_Touch::FDigestedTouchProperties::FDigestedTouchProperties(const UAISenseConfig_Touch & SenseConfig)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160736)

<a id="sym-1158255"></a>

## UAISense_Touch::FDigestedTouchProperties::FDigestedTouchProperties

Source/Runtime/AIModule/Classes/Perception/AISense_Touch.h, строка 63 · prototype

```
UAISense_Touch::FDigestedTouchProperties::FDigestedTouchProperties()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160737)

<a id="sym-1158256"></a>

## UAISense_Touch::Update

Source/Runtime/AIModule/Classes/Perception/AISense_Touch.h, строка 68 · prototype

```
float UAISense_Touch::Update()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160742)

<a id="sym-1158257"></a>

## UAISense_Touch::OnNewListenerImpl

Source/Runtime/AIModule/Classes/Perception/AISense_Touch.h, строка 70 · prototype

```
void UAISense_Touch::OnNewListenerImpl(const FPerceptionListener & NewListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160739)

<a id="sym-1158258"></a>

## UAISense_Touch::OnListenerUpdateImpl

Source/Runtime/AIModule/Classes/Perception/AISense_Touch.h, строка 71 · prototype

```
void UAISense_Touch::OnListenerUpdateImpl(const FPerceptionListener & UpdatedListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160740)

<a id="sym-1158259"></a>

## UAISense_Touch::OnListenerRemovedImpl

Source/Runtime/AIModule/Classes/Perception/AISense_Touch.h, строка 72 · prototype

```
void UAISense_Touch::OnListenerRemovedImpl(const FPerceptionListener & RemovedListener)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160741)

<a id="sym-1158260"></a>

## IAISightTargetInterface::GENERATED_IINTERFACE_BODY

Source/Runtime/AIModule/Classes/Perception/AISightTargetInterface.h, строка 33 · function

```
IAISightTargetInterface::GENERATED_IINTERFACE_BODY()
```

Границы Ctags с фрагментами · строки 33–54

```
49 Записывает в OutNumberOfAsyncLosCheckRequested значение 0
50 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bCanBeSeenFrom = CanBeSeenFrom(Context.ObserverLocation, OutSeenLocation, OutNumberOfLoSChecksPerformed, OutSightStrength, Context.IgnoreActor, Context.bWasVisible, UserData);
52 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS return bCanBeSeenFrom ? UAISense_Sight::EVisibilityResult::Visible : UAISense_Sight::EVisibilityResult::NotVisible;
```

<a id="sym-1158261"></a>

## IAISightTargetInterface::CanBeSeenFrom

Source/Runtime/AIModule/Classes/Perception/AISightTargetInterface.h, строка 67 · function

```
bool IAISightTargetInterface::CanBeSeenFrom(const FVector & ObserverLocation,FVector & OutSeenLocation,int32 & NumberOfLoSChecksPerformed,float & OutSightStrength,const AActor * IgnoreActor=nullptr,const bool * bWasVisible=nullptr,int32 * UserData=nullptr) const
```

AST · строки 67–72

```
69 Записывает в NumberOfLoSChecksPerformed значение 0
70 Записывает в OutSightStrength значение 0
71 Возвращает false
```

<a id="sym-1158262"></a>

## UPawnSensingComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 26 · prototype

```
UPawnSensingComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FSeePawnDelegate,APawn *,Pawn)
```

Явное объявление · строки 26–26

```
Объявляет многоадресный делегат. Аргументы объявления — (FSeePawnDelegate,APawn *,Pawn). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-1158263"></a>

## UPawnSensingComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 27 · prototype

```
UPawnSensingComponent::DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FHearNoiseDelegate,APawn *,Instigator,const FVector &,Location,float,Volume)
```

Явное объявление · строки 27–27

```
Объявляет многоадресный делегат. Аргументы объявления — (FHearNoiseDelegate,APawn *,Instigator,const FVector &,Location,float,Volume). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-1158264"></a>

## UPawnSensingComponent::SetSensingInterval

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 57 · prototype

```
void UPawnSensingComponent::SetSensingInterval(const float NewSensingInterval)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160751)

Комментарий исходника

```
Changes the SensingInterval.
If we are currently waiting for an interval, this can either extend or shorten that interval.
A value <= 0 prevents any updates.
```

<a id="sym-1158265"></a>

## UPawnSensingComponent::SetSensingUpdatesEnabled

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 61 · prototype

```
void UPawnSensingComponent::SetSensingUpdatesEnabled(const bool bEnabled)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160749)

Комментарий исходника

```
Enables or disables sensing updates. The timer is reset in either case.
```

<a id="sym-1158266"></a>

## UPawnSensingComponent::SetPeripheralVisionAngle

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 65 · prototype

```
void UPawnSensingComponent::SetPeripheralVisionAngle(const float NewPeripheralVisionAngle)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160747)

Комментарий исходника

```
Sets PeripheralVisionAngle. Calculates PeripheralVisionCosine from PeripheralVisionAngle
```

<a id="sym-1158267"></a>

## UPawnSensingComponent::GetPeripheralVisionAngle

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 68 · prototype

```
float UPawnSensingComponent::GetPeripheralVisionAngle() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158289)

<a id="sym-1158268"></a>

## UPawnSensingComponent::GetPeripheralVisionCosine

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 71 · prototype

```
float UPawnSensingComponent::GetPeripheralVisionCosine() const
```

[Разбор связанной реализации](symbols-1159.md#sym-1158290)

<a id="sym-1158269"></a>

## UPawnSensingComponent::IsSensorActor

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 93 · prototype

```
bool UPawnSensingComponent::IsSensorActor(const AActor * Actor) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160755)

Комментарий исходника

```
Is the given actor our owner? Used to ensure that we are not trying to sense our self / our owner.
```

<a id="sym-1158270"></a>

## UPawnSensingComponent::CanSenseAnything

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 96 · prototype

```
bool UPawnSensingComponent::CanSenseAnything() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160757)

Комментарий исходника

```
Are we capable of sensing anything (and do we have any callbacks that care about sensing)? If so UpdateAISensing() will be called every sensing interval.
```

<a id="sym-1158271"></a>

## UPawnSensingComponent::ShouldCheckVisibilityOf

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 99 · prototype

```
bool UPawnSensingComponent::ShouldCheckVisibilityOf(APawn * Pawn) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160768)

Комментарий исходника

```
Returns true if we should check whether the given Pawn is visible (because we can see things, the Pawn is not hidden, and if the Pawn is a player and we only see players)
```

<a id="sym-1158272"></a>

## UPawnSensingComponent::CouldSeePawn

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 106 · prototype

```
bool UPawnSensingComponent::CouldSeePawn(const APawn * Other,bool bMaySkipChecks=false) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160763)

Комментарий исходника

```
Chance of seeing other pawn decreases with increasing distance or angle in peripheral vision
@param bMaySkipChecks if true allows checks to be sometimes skipped if target is far away (used by periodic automatic visibility checks)
@return true if the specified pawn Other is potentially visible (within peripheral vision, etc.) - still need to do LineOfSightTo() check to see if actually visible.
```

<a id="sym-1158273"></a>

## UPawnSensingComponent::ShouldCheckAudibilityOf

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 109 · prototype

```
bool UPawnSensingComponent::ShouldCheckAudibilityOf(APawn * Pawn) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160769)

Комментарий исходника

```
Returns true if we should check whether we can hear the given Pawn (because we are able to hear, and the Pawn has the correct team relationship to us)
```

<a id="sym-1158274"></a>

## UPawnSensingComponent::HasLineOfSightTo

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 117 · prototype

```
bool UPawnSensingComponent::HasLineOfSightTo(const AActor * Other) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160756)

Комментарий исходника

```
Check line to other actor.
@param Other is the actor whose visibility is being checked.
@param ViewPoint is eye position visibility is being checked from.
@return true if controller's pawn can see Other actor.
```

<a id="sym-1158275"></a>

## UPawnSensingComponent::IsNoiseRelevant

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 123 · prototype

```
bool UPawnSensingComponent::IsNoiseRelevant(const APawn & Pawn,const UPawnNoiseEmitterComponent & NoiseEmitterComponent,bool bSourceWithinNoiseEmitter) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160764)

Комментарий исходника

```
Test whether the noise is loud enough and recent enough to care about.  bSourceWithinNoiseEmitter is true iff the 
noise was made by the pawn itself or within close proximity (its collision volume).  Otherwise the noise was made
at significant distance from the pawn.
```

<a id="sym-1158276"></a>

## UPawnSensingComponent::CanHear

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 126 · prototype

```
bool UPawnSensingComponent::CanHear(const FVector & NoiseLoc,float Loudness,bool bFailedLOS) const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160767)

Комментарий исходника

```
@Returns true if sensor can hear this noise. Only executed if the noise has been determined to be relevant (via IsNoiseRelevant)
```

<a id="sym-1158277"></a>

## UPawnSensingComponent::InitializeComponent

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 129 · prototype

```
void UPawnSensingComponent::InitializeComponent()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160748)

Комментарий исходника

```
~ Begin UActorComponent Interface.
```

<a id="sym-1158278"></a>

## UPawnSensingComponent::GetSensorLocation

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 133 · prototype

```
FVector UPawnSensingComponent::GetSensorLocation() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160765)

Комментарий исходника

```
Get position where hearing/seeing occurs (i.e. ear/eye position).  If we ever need different positions for hearing/seeing, we'll deal with that then!
```

<a id="sym-1158279"></a>

## UPawnSensingComponent::GetSensorRotation

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 136 · prototype

```
FRotator UPawnSensingComponent::GetSensorRotation() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160766)

Комментарий исходника

```
Get the rotation of this sensor. We need this for the sight component
```

<a id="sym-1158280"></a>

## UPawnSensingComponent::SensePawn

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 141 · prototype

```
void UPawnSensingComponent::SensePawn(APawn & Pawn)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160759)

Комментарий исходника

```
See if there are interesting sounds and sights that we want to detect, and respond to them if so.
```

<a id="sym-1158281"></a>

## UPawnSensingComponent::OnTimer

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 144 · prototype

```
void UPawnSensingComponent::OnTimer()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160752)

Комментарий исходника

```
Update function called on timer intervals.
```

<a id="sym-1158282"></a>

## UPawnSensingComponent::SetTimer

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 150 · prototype

```
void UPawnSensingComponent::SetTimer(const float TimeDelay)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160750)

Комментарий исходника

```
Modify the timer to fire in TimeDelay seconds. A value <= 0 disables the timer.
```

<a id="sym-1158283"></a>

## UPawnSensingComponent::UpdateAISensing

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 153 · prototype

```
void UPawnSensingComponent::UpdateAISensing()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160758)

Комментарий исходника

```
Calls SensePawn on any Pawns that we are allowed to sense.
```

<a id="sym-1158284"></a>

## UPawnSensingComponent::GetSensorActor

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 155 · prototype

```
AActor * UPawnSensingComponent::GetSensorActor() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160753)

<a id="sym-1158285"></a>

## UPawnSensingComponent::GetSensorController

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 156 · prototype

```
AController * UPawnSensingComponent::GetSensorController() const
```

[Разбор связанной реализации](symbols-1161.md#sym-1160754)

<a id="sym-1158286"></a>

## UPawnSensingComponent::BroadcastOnSeePawn

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 170 · prototype

```
void UPawnSensingComponent::BroadcastOnSeePawn(APawn & Pawn)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160760)

Комментарий исходника

```
Broadcasts notification that our sensor sees a Pawn, using the OnSeePawn delegates.
```

<a id="sym-1158287"></a>

## UPawnSensingComponent::BroadcastOnHearLocalNoise

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 173 · prototype

```
void UPawnSensingComponent::BroadcastOnHearLocalNoise(APawn & Instigator,const FVector & Location,float Volume)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160761)

Комментарий исходника

```
Broadcasts notification that our sensor hears a noise made local to a Pawn's position, using the OnHearNoise delegates.
```

<a id="sym-1158288"></a>

## UPawnSensingComponent::BroadcastOnHearRemoteNoise

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 176 · prototype

```
void UPawnSensingComponent::BroadcastOnHearRemoteNoise(APawn & Instigator,const FVector & Location,float Volume)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160762)

Комментарий исходника

```
Broadcasts notification that our sensor hears a noise made remotely from a Pawn's position, using the OnHearNoise delegates.
```

<a id="sym-1158289"></a>

## UPawnSensingComponent::GetPeripheralVisionAngle

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 189 · function

```
float UPawnSensingComponent::GetPeripheralVisionAngle() const
```

AST · строки 189–192

```
191 Возвращает PeripheralVisionAngle
```

<a id="sym-1158290"></a>

## UPawnSensingComponent::GetPeripheralVisionCosine

Source/Runtime/AIModule/Classes/Perception/PawnSensingComponent.h, строка 194 · function

```
float UPawnSensingComponent::GetPeripheralVisionCosine() const
```

AST · строки 194–197

```
196 Возвращает PeripheralVisionCosine
```

<a id="sym-1158291"></a>

## UAITask::Activate

Source/Runtime/AIModule/Classes/Tasks/AITask.h, строка 32 · prototype

```
void UAITask::Activate()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160772)

<a id="sym-1158292"></a>

## UAITask::UAITask

Source/Runtime/AIModule/Classes/Tasks/AITask.h, строка 35 · prototype

```
UAITask::UAITask(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160770)

<a id="sym-1158293"></a>

## UAITask::GetAIControllerForActor

Source/Runtime/AIModule/Classes/Tasks/AITask.h, строка 37 · prototype

```
AAIController * UAITask::GetAIControllerForActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160771)

<a id="sym-1158294"></a>

## UAITask::GetAIController

Source/Runtime/AIModule/Classes/Tasks/AITask.h, строка 38 · function

```
AAIController * UAITask::GetAIController() const
```

AST · строки 38–38

```
38 Возвращает OwnerController
```

<a id="sym-1158295"></a>

## UAITask::InitAITask

Source/Runtime/AIModule/Classes/Tasks/AITask.h, строка 40 · prototype

```
void UAITask::InitAITask(AAIController & AIOwner,IGameplayTaskOwnerInterface & InTaskOwner,uint8 InPriority)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160773)

<a id="sym-1158296"></a>

## UAITask::InitAITask

Source/Runtime/AIModule/Classes/Tasks/AITask.h, строка 41 · prototype

```
void UAITask::InitAITask(AAIController & AIOwner,IGameplayTaskOwnerInterface & InTaskOwner)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160774)

<a id="sym-1158297"></a>

## UAITask::RequestAILogicLocking

Source/Runtime/AIModule/Classes/Tasks/AITask.h, строка 44 · prototype

```
void UAITask::RequestAILogicLocking()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160775)

Комментарий исходника

```
effectively adds UAIResource_Logic to the set of Claimed resources
```

<a id="sym-1158298"></a>

## UAITask::NewAITask

Source/Runtime/AIModule/Classes/Tasks/AITask.h, строка 47 · function

```
T * UAITask::NewAITask(AAIController & AIOwner,IGameplayTaskOwnerInterface & InTaskOwner,FName InstanceName=FName ())
```

AST · строки 47–50

```
49 Возвращает NewAITask<T>(*T::StaticClass(), AIOwner, InTaskOwner, InstanceName)
```

<a id="sym-1158299"></a>

## UAITask::NewAITask

Source/Runtime/AIModule/Classes/Tasks/AITask.h, строка 53 · function

```
T * UAITask::NewAITask(AAIController & AIOwner,IGameplayTaskOwnerInterface & InTaskOwner,EAITaskPriority InPriority,FName InstanceName=FName ())
```

AST · строки 53–56

```
55 Возвращает NewAITask<T>(*T::StaticClass(), AIOwner, InTaskOwner, InPriority, InstanceName)
```

<a id="sym-1158300"></a>

## UAITask::NewAITask

Source/Runtime/AIModule/Classes/Tasks/AITask.h, строка 59 · function

```
T * UAITask::NewAITask(AAIController & AIOwner,FName InstanceName=FName ())
```

AST · строки 59–62

```
61 Возвращает NewAITask<T>(*T::StaticClass(), AIOwner, AIOwner, InstanceName)
```

<a id="sym-1158301"></a>

## UAITask::NewAITask

Source/Runtime/AIModule/Classes/Tasks/AITask.h, строка 65 · function

```
T * UAITask::NewAITask(AAIController & AIOwner,EAITaskPriority InPriority,FName InstanceName=FName ())
```

AST · строки 65–68

```
67 Возвращает NewAITask<T>(*T::StaticClass(), AIOwner, AIOwner, InPriority, InstanceName)
```

<a id="sym-1158302"></a>

## UAITask::NewAITask

Source/Runtime/AIModule/Classes/Tasks/AITask.h, строка 71 · function

```
T * UAITask::NewAITask(const UClass & Class,AAIController & AIOwner,IGameplayTaskOwnerInterface & InTaskOwner,FName InstanceName=FName ())
```

AST · строки 71–77

```
73 Объявляет — T* TaskInstance = NewObject<T>(GetTransientPackage(), &Class);
74 Записывает в TaskInstance->InstanceName значение InstanceName
75 Вызывает TaskInstance->InitAITask(AIOwner, InTaskOwner)
76 Возвращает TaskInstance
```

<a id="sym-1158303"></a>

## UAITask::NewAITask

Source/Runtime/AIModule/Classes/Tasks/AITask.h, строка 80 · function

```
T * UAITask::NewAITask(const UClass & Class,AAIController & AIOwner,IGameplayTaskOwnerInterface & InTaskOwner,EAITaskPriority InPriority,FName InstanceName=FName ())
```

AST · строки 80–86

```
82 Объявляет — T* TaskInstance = NewObject<T>(GetTransientPackage(), &Class);
83 Записывает в TaskInstance->InstanceName значение InstanceName
84 Вызывает TaskInstance->InitAITask(AIOwner, InTaskOwner, (uint8)InPriority)
85 Возвращает TaskInstance
```

<a id="sym-1158304"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 14 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_TwoParams(FMoveTaskCompletedSignature,TEnumAsByte<EPathFollowingResult::Type>,Result,AAIController *,AIController)
```

Явное объявление · строки 14–14

```
Объявляет многоадресный делегат. Аргументы объявления — (FMoveTaskCompletedSignature,TEnumAsByte<EPathFollowingResult::Type>,Result,AAIController *,AIController). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:62  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-1158305"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 15 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FMoveTaskFinishedSignature,TEnumAsByte<EPathFollowingResult::Type>,AAIController *)
```

Явное объявление · строки 15–15

```
Объявляет многоадресный делегат. Аргументы объявления — (FMoveTaskFinishedSignature,TEnumAsByte<EPathFollowingResult::Type>,AAIController *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-1158306"></a>

## UAITask_MoveTo::UAITask_MoveTo

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 23 · prototype

```
UAITask_MoveTo::UAITask_MoveTo(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160777)

<a id="sym-1158307"></a>

## UAITask_MoveTo::ConditionalPerformMove

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 26 · prototype

```
void UAITask_MoveTo::ConditionalPerformMove()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160783)

Комментарий исходника

```
tries to start move request and handles retry timer
```

<a id="sym-1158308"></a>

## UAITask_MoveTo::SetUp

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 29 · prototype

```
void UAITask_MoveTo::SetUp(AAIController * Controller,const FAIMoveRequest & InMoveRequest)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160779)

Комментарий исходника

```
prepare move task for activation
```

<a id="sym-1158309"></a>

## UAITask_MoveTo::GetMoveResult

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 31 · function

```
EPathFollowingResult::Type UAITask_MoveTo::GetMoveResult() const
```

AST · строки 31–31

```
31 Возвращает MoveResult
```

<a id="sym-1158310"></a>

## UAITask_MoveTo::WasMoveSuccessful

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 32 · function

```
bool UAITask_MoveTo::WasMoveSuccessful() const
```

Результат определяет оператор == для левого операнда MoveResult и правого операнда EPathFollowingResult::Success.

AST · строки 32–32

```
32 Возвращает MoveResult == EPathFollowingResult::Success
```

<a id="sym-1158311"></a>

## UAITask_MoveTo::WasMovePartial

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 33 · function

```
bool UAITask_MoveTo::WasMovePartial() const
```

AST · строки 33–33

```
33 Возвращает Path.IsValid() && Path->IsPartial()
```

<a id="sym-1158312"></a>

## UAITask_MoveTo::AIMoveTo

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 41 · prototype

```
UAITask_MoveTo * UAITask_MoveTo::AIMoveTo(AAIController * Controller,FVector GoalLocation,AActor * GoalActor=nullptr,float AcceptanceRadius=-1.f,EAIOptionFlag::Type StopOnOverlap=EAIOptionFlag::Default,EAIOptionFlag::Type AcceptPartialPath=EAIOptionFlag::Default,bool bUsePathfinding=true,bool bLockAILogic=true,bool bUseContinuousGoalTracking=false,EAIOptionFlag::Type ProjectGoalOnNavigation=EAIOptionFlag::Default,EAIOptionFlag::Type RequireNavigableEndLocation=EAIOptionFlag::Default)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160778)

Комментарий исходника

```
Move to a location or an actor
@param ProjectGoalOnNavigation Try to move the goal to the navigation surface before requesting the move, fails if it can't.
@param RequireNavigableEndLocation Set to No to allow pursuing the request even if no navigation surface is found at the goal location.
```

<a id="sym-1158313"></a>

## UAITask_MoveTo::GetMoveRequestRef

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 48 · function

```
FAIMoveRequest & UAITask_MoveTo::GetMoveRequestRef()
```

Границы Ctags · строки 48–48

```
48 Возвращает MoveRequest
```

<a id="sym-1158314"></a>

## UAITask_MoveTo::SetContinuousGoalTracking

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 51 · prototype

```
void UAITask_MoveTo::SetContinuousGoalTracking(bool bEnable)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160780)

Комментарий исходника

```
Switch task into continuous tracking mode: keep restarting move toward goal actor. Only pathfinding failure or external cancel will be able to stop this task.
```

<a id="sym-1158315"></a>

## UAITask_MoveTo::Activate

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 86 · prototype

```
void UAITask_MoveTo::Activate()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160782)

<a id="sym-1158316"></a>

## UAITask_MoveTo::OnDestroy

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 87 · prototype

```
void UAITask_MoveTo::OnDestroy(bool bOwnerFinished)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160790)

<a id="sym-1158317"></a>

## UAITask_MoveTo::Pause

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 89 · prototype

```
void UAITask_MoveTo::Pause()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160785)

<a id="sym-1158318"></a>

## UAITask_MoveTo::Resume

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 90 · prototype

```
void UAITask_MoveTo::Resume()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160786)

<a id="sym-1158319"></a>

## UAITask_MoveTo::FinishMoveTask

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 93 · prototype

```
void UAITask_MoveTo::FinishMoveTask(EPathFollowingResult::Type InResult)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160781)

Комментарий исходника

```
finish task
```

<a id="sym-1158320"></a>

## UAITask_MoveTo::SetObservedPath

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 96 · prototype

```
void UAITask_MoveTo::SetObservedPath(FNavPathSharedPtr InPath)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160787)

Комментарий исходника

```
stores path and starts observing its events
```

<a id="sym-1158321"></a>

## UAITask_MoveTo::ResetObservers

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 99 · prototype

```
void UAITask_MoveTo::ResetObservers()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160788)

Комментарий исходника

```
remove all delegates
```

<a id="sym-1158322"></a>

## UAITask_MoveTo::ResetTimers

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 102 · prototype

```
void UAITask_MoveTo::ResetTimers()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160789)

Комментарий исходника

```
remove all timers
```

<a id="sym-1158323"></a>

## UAITask_MoveTo::ConditionalUpdatePath

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 105 · prototype

```
void UAITask_MoveTo::ConditionalUpdatePath()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160793)

Комментарий исходника

```
tries to update invalidated path and handles retry timer
```

<a id="sym-1158324"></a>

## UAITask_MoveTo::PerformMove

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 108 · prototype

```
void UAITask_MoveTo::PerformMove()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160784)

Комментарий исходника

```
start move request
```

<a id="sym-1158325"></a>

## UAITask_MoveTo::OnPathEvent

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 111 · prototype

```
void UAITask_MoveTo::OnPathEvent(FNavigationPath * InPath,ENavPathEvent::Type Event)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160792)

Комментарий исходника

```
event from followed path
```

<a id="sym-1158326"></a>

## UAITask_MoveTo::OnRequestFinished

Source/Runtime/AIModule/Classes/Tasks/AITask_MoveTo.h, строка 114 · prototype

```
void UAITask_MoveTo::OnRequestFinished(FAIRequestID RequestID,const FPathFollowingResult & Result)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160791)

Комментарий исходника

```
event from path following
```

<a id="sym-1158327"></a>

## UAITask_RunEQS::UAITask_RunEQS

Source/Runtime/AIModule/Classes/Tasks/AITask_RunEQS.h, строка 20 · prototype

```
UAITask_RunEQS::UAITask_RunEQS(const FObjectInitializer & ObjectInitializer=FObjectInitializer::Get ())
```

[Разбор связанной реализации](symbols-1161.md#sym-1160794)

<a id="sym-1158328"></a>

## UAITask_RunEQS::RunEQS

Source/Runtime/AIModule/Classes/Tasks/AITask_RunEQS.h, строка 23 · prototype

```
UAITask_RunEQS * UAITask_RunEQS::RunEQS(AAIController * Controller,UEnvQuery * QueryTemplate)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160795)

<a id="sym-1158329"></a>

## UAITask_RunEQS::SetQueryTemplate

Source/Runtime/AIModule/Classes/Tasks/AITask_RunEQS.h, строка 25 · function

```
void UAITask_RunEQS::SetQueryTemplate(UEnvQuery & InQueryTemplate)
```

AST · строки 25–25

```
25 Записывает в EQSRequest.QueryTemplate значение &InQueryTemplate
```

<a id="sym-1158330"></a>

## UAITask_RunEQS::SetNotificationDelegate

Source/Runtime/AIModule/Classes/Tasks/AITask_RunEQS.h, строка 26 · function

```
void UAITask_RunEQS::SetNotificationDelegate(const FQueryFinishedSignature & InNotificationDelegate)
```

Выполняет присваивание NotificationDelegate из InNotificationDelegate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 26–26

```
26 Записывает в NotificationDelegate значение InNotificationDelegate
```

<a id="sym-1158331"></a>

## UAITask_RunEQS::Activate

Source/Runtime/AIModule/Classes/Tasks/AITask_RunEQS.h, строка 29 · prototype

```
void UAITask_RunEQS::Activate()
```

[Разбор связанной реализации](symbols-1161.md#sym-1160796)

<a id="sym-1158332"></a>

## UAITask_RunEQS::OnEQSRequestFinished

Source/Runtime/AIModule/Classes/Tasks/AITask_RunEQS.h, строка 31 · prototype

```
void UAITask_RunEQS::OnEQSRequestFinished(TSharedPtr<FEnvQueryResult> Result)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160797)

<a id="sym-1158333"></a>

## FVisualLoggerExtension::ResetData

Source/Runtime/AIModule/Classes/VisualLoggerExtension.h, строка 29 · prototype

```
void FVisualLoggerExtension::ResetData(IVisualLoggerEditorInterface * EdInterface)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160799)

<a id="sym-1158334"></a>

## FVisualLoggerExtension::DrawData

Source/Runtime/AIModule/Classes/VisualLoggerExtension.h, строка 30 · prototype

```
void FVisualLoggerExtension::DrawData(IVisualLoggerEditorInterface * EdInterface,UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160802)

<a id="sym-1158335"></a>

## FVisualLoggerExtension::OnItemsSelectionChanged

Source/Runtime/AIModule/Classes/VisualLoggerExtension.h, строка 31 · prototype

```
void FVisualLoggerExtension::OnItemsSelectionChanged(IVisualLoggerEditorInterface * EdInterface)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160800)

<a id="sym-1158336"></a>

## FVisualLoggerExtension::OnLogLineSelectionChanged

Source/Runtime/AIModule/Classes/VisualLoggerExtension.h, строка 32 · prototype

```
void FVisualLoggerExtension::OnLogLineSelectionChanged(IVisualLoggerEditorInterface * EdInterface,TSharedPtr<struct FLogEntryItem> SelectedItem,int64 UserData)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160801)

<a id="sym-1158337"></a>

## FVisualLoggerExtension::DrawData

Source/Runtime/AIModule/Classes/VisualLoggerExtension.h, строка 35 · prototype

```
void FVisualLoggerExtension::DrawData(UWorld * InWorld,class UEQSRenderingComponent * EQSRenderingComponent,UCanvas * Canvas,AActor * HelperActor,const FName & TagName,const FVisualLogDataBlock & DataBlock,double Timestamp)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160803)

<a id="sym-1158338"></a>

## FVisualLoggerExtension::DisableEQSRendering

Source/Runtime/AIModule/Classes/VisualLoggerExtension.h, строка 36 · prototype

```
void FVisualLoggerExtension::DisableEQSRendering(AActor * HelperActor)
```

[Разбор связанной реализации](symbols-1161.md#sym-1160798)

<a id="sym-1158339"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AIModule/Private/AIController.cpp, строка 38 · prototype

```
DEFINE_LOG_CATEGORY(LogAINavigation)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1158340"></a>

## AAIController::AAIController

Source/Runtime/AIModule/Private/AIController.cpp, строка 40 · function

```
AAIController::AAIController(const FObjectInitializer & ObjectInitializer)
```

AST · строки 40–56

```
41 Инициализирует — : Super(ObjectInitializer)
43 Записывает в bSetControlRotationFromPawnOrientation значение true
44 Записывает в PathFollowingComponent значение CreateOptionalDefaultSubobject<UPathFollowingComponent>(TEXT("PathFollowingComponent"))
45 Если (PathFollowingComponent)
47   Вызывает PathFollowingComponent->OnRequestFinished.AddUObject(this, &AAIController::OnMoveCompleted)
50 Записывает в bSkipExtraLOSChecks значение true
51 Записывает в bWantsPlayerState значение false
52 Записывает в TeamID значение FGenericTeamId::NoTeam
54 Записывает в bStartAILogicOnPossess значение false
55 Записывает в bStopAILogicOnUnposses значение true
```

<a id="sym-1158341"></a>

## AAIController::Tick

Source/Runtime/AIModule/Private/AIController.cpp, строка 58 · function

```
void AAIController::Tick(float DeltaTime)
```

AST · строки 58–63

```
60 Вызывает Super::Tick(DeltaTime)
62 Вызывает UpdateControlRotation(DeltaTime)
```

<a id="sym-1158342"></a>

## AAIController::PostInitializeComponents

Source/Runtime/AIModule/Private/AIController.cpp, строка 65 · function

```
void AAIController::PostInitializeComponents()
```

AST · строки 65–92

```
67 Вызывает Super::PostInitializeComponents()
69 Если (bWantsPlayerState && IsValidChecked(this) && (GetNetMode() != NM_Client))
71   Вызывает InitPlayerState()
74 Если (BrainComponent == nullptr)
76   Записывает в BrainComponent значение FindComponentByClass<UBrainComponent>()
78 Если (Blackboard == nullptr)
80   Записывает в Blackboard значение FindComponentByClass<UBlackboardComponent>()
83 Ветка препроцессора — #if ENABLE_VISUAL_LOG
84   Перебор — for (UActorComponent* Component : GetComponents())
86     Если (Component)
88       Вызывает REDIRECT_OBJECT_TO_VLOG(Component, this)
```

<a id="sym-1158343"></a>

## AAIController::PostRegisterAllComponents

Source/Runtime/AIModule/Private/AIController.cpp, строка 94 · function

```
void AAIController::PostRegisterAllComponents()
```

AST · строки 94–104

```
96 Вызывает Super::PostRegisterAllComponents()
100 Если (!IsValid(PerceptionComponent))
102   Записывает в PerceptionComponent значение FindComponentByClass<UAIPerceptionComponent>()
```

<a id="sym-1158344"></a>

## AAIController::Reset

Source/Runtime/AIModule/Private/AIController.cpp, строка 106 · function

```
void AAIController::Reset()
```

AST · строки 106–114

```
108 Вызывает Super::Reset()
110 Если (PathFollowingComponent)
112   Вызывает PathFollowingComponent->AbortMove(*this, FPathFollowingResultFlags::OwnerFinished | FPathFollowingResultFlags::ForcedScript)
```

<a id="sym-1158345"></a>

## AAIController::DisplayDebug

Source/Runtime/AIModule/Private/AIController.cpp, строка 116 · function

```
void AAIController::DisplayDebug(UCanvas * Canvas,const FDebugDisplayInfo & DebugDisplay,float & YL,float & YPos)
```

AST · строки 116–134

```
118 Вызывает Super::DisplayDebug(Canvas, DebugDisplay, YL, YPos)
120 Если (DebugDisplay.IsDisplayOn(NAME_AI))
122   Если (PathFollowingComponent)
124     Вызывает PathFollowingComponent->DisplayDebug(Canvas, DebugDisplay, YL, YPos)
127   Объявляет — AActor* FocusActor = GetFocusActor();
128   Если (FocusActor)
130     Объявляет — FDisplayDebugManager& DisplayDebugManager = Canvas->DisplayDebugManager;
131     Вызывает DisplayDebugManager.DrawString(FString::Printf(TEXT("      Focus %s"), *FocusActor->GetName()))
```

<a id="sym-1158346"></a>

## AAIController::GrabDebugSnapshot

Source/Runtime/AIModule/Private/AIController.cpp, строка 138 · function

```
void AAIController::GrabDebugSnapshot(FVisualLogEntry * Snapshot) const
```

AST · строки 138–171

```
140 Объявляет — FVisualLogStatusCategory MyCategory;
141 Записывает в MyCategory.Category значение TEXT("AI Controller")
142 Вызывает MyCategory.Add(TEXT("Pawn"), GetNameSafe(GetPawn()))
143 Объявляет — AActor* FocusActor = GetFocusActor();
144 Вызывает MyCategory.Add(TEXT("Focus"), GetDebugName(FocusActor))
146 Если (FocusActor == nullptr)
148   Вызывает MyCategory.Add(TEXT("Focus Location"), TEXT_AI_LOCATION(GetFocalPoint()))
150 Вызывает Snapshot->Status.Add(MyCategory)
152 Если (GetPawn())
154   Записывает в Snapshot->Location значение GetPawn()->GetActorLocation()
157 Если (PathFollowingComponent)
159   Вызывает PathFollowingComponent->DescribeSelfToVisLog(Snapshot)
162 Если (BrainComponent != nullptr)
164   Вызывает BrainComponent->DescribeSelfToVisLog(Snapshot)
167 Если (PerceptionComponent != nullptr)
169   Вызывает PerceptionComponent->DescribeSelfToVisLog(Snapshot)
```

<a id="sym-1158347"></a>

## AAIController::SetFocalPoint

Source/Runtime/AIModule/Private/AIController.cpp, строка 174 · function

```
void AAIController::SetFocalPoint(FVector NewFocus,EAIFocusPriority::Type InPriority)
```

AST · строки 174–187

```
177 Вызывает ClearFocus(InPriority)
180 Если (InPriority >= FocusInformation.Priorities.Num())
182   Вызывает FocusInformation.Priorities.SetNum(InPriority + 1)
185 Объявляет — FFocusKnowledge::FFocusItem& FocusItem = FocusInformation.Priorities[InPriority];
186 Записывает в FocusItem.Position значение NewFocus
```

<a id="sym-1158348"></a>

## AAIController::GetFocalPointForPriority

Source/Runtime/AIModule/Private/AIController.cpp, строка 189 · function

```
FVector AAIController::GetFocalPointForPriority(EAIFocusPriority::Type InPriority) const
```

AST · строки 189–209

```
191 Объявляет — FVector Result = FAISystem::InvalidLocation;
193 Если (InPriority < FocusInformation.Priorities.Num())
195   Объявляет — const FFocusKnowledge::FFocusItem& FocusItem = FocusInformation.Priorities[InPriority];
197   Объявляет — AActor* FocusActor = FocusItem.Actor.Get();
198   Если (FocusActor)
200     Записывает в Result значение GetFocalPointOnActor(FocusActor)
202   Иначе
204     Записывает в Result значение FocusItem.Position
208 Возвращает Result
```

<a id="sym-1158349"></a>

## AAIController::GetFocalPoint

Source/Runtime/AIModule/Private/AIController.cpp, строка 211 · function

```
FVector AAIController::GetFocalPoint() const
```

AST · строки 211–233

```
213 Объявляет — FVector Result = FAISystem::InvalidLocation;
216 Цикл — for (int32 Index = FocusInformation.Priorities.Num() - 1; Index >= 0; --Index)
218   Объявляет — const FFocusKnowledge::FFocusItem& FocusItem = FocusInformation.Priorities[Index];
219   Объявляет — AActor* FocusActor = FocusItem.Actor.Get();
220   Если (FocusActor)
222     Записывает в Result значение GetFocalPointOnActor(FocusActor)
223     Выходит из ближайшего цикла или switch — break;
225   Иначе
225     Если (FAISystem::IsValidLocation(FocusItem.Position))
227       Записывает в Result значение FocusItem.Position
228       Выходит из ближайшего цикла или switch — break;
232 Возвращает Result
```

<a id="sym-1158350"></a>

## AAIController::GetFocusActor

Source/Runtime/AIModule/Private/AIController.cpp, строка 235 · function

```
AActor * AAIController::GetFocusActor() const
```

AST · строки 235–253

```
237 Объявляет — AActor* FocusActor = nullptr;
238 Цикл — for (int32 Index = FocusInformation.Priorities.Num() - 1; Index >= 0; --Index)
240   Объявляет — const FFocusKnowledge::FFocusItem& FocusItem = FocusInformation.Priorities[Index];
241   Записывает в FocusActor значение FocusItem.Actor.Get()
242   Если (FocusActor)
244     Выходит из ближайшего цикла или switch — break;
246   Иначе
246     Если (FAISystem::IsValidLocation(FocusItem.Position))
248       Выходит из ближайшего цикла или switch — break;
252 Возвращает FocusActor
```

<a id="sym-1158351"></a>

## AAIController::GetFocalPointOnActor

Source/Runtime/AIModule/Private/AIController.cpp, строка 255 · function

```
FVector AAIController::GetFocalPointOnActor(const AActor * Actor) const
```

AST · строки 255–258

```
257 Возвращает Actor != nullptr ? Actor->GetActorLocation() : FAISystem::InvalidLocation
```

<a id="sym-1158352"></a>

## AAIController::K2_SetFocus

Source/Runtime/AIModule/Private/AIController.cpp, строка 260 · function

```
void AAIController::K2_SetFocus(AActor * NewFocus)
```

Передаёт управление SetFocus с аргументами NewFocus, EAIFocusPriority::Gameplay. Сам вызов записан как отдельная инструкция.

AST · строки 260–263

```
262 Вызывает SetFocus(NewFocus, EAIFocusPriority::Gameplay)
```

<a id="sym-1158353"></a>

## AAIController::K2_SetFocalPoint

Source/Runtime/AIModule/Private/AIController.cpp, строка 265 · function

```
void AAIController::K2_SetFocalPoint(FVector NewFocus)
```

Передаёт управление SetFocalPoint с аргументами NewFocus, EAIFocusPriority::Gameplay. Сам вызов записан как отдельная инструкция.

AST · строки 265–268

```
267 Вызывает SetFocalPoint(NewFocus, EAIFocusPriority::Gameplay)
```

<a id="sym-1158354"></a>

## AAIController::K2_ClearFocus

Source/Runtime/AIModule/Private/AIController.cpp, строка 270 · function

```
void AAIController::K2_ClearFocus()
```

Передаёт управление ClearFocus с аргументами EAIFocusPriority::Gameplay. Сам вызов записан как отдельная инструкция.

AST · строки 270–273

```
272 Вызывает ClearFocus(EAIFocusPriority::Gameplay)
```

<a id="sym-1158355"></a>

## AAIController::SetFocus

Source/Runtime/AIModule/Private/AIController.cpp, строка 275 · function

```
void AAIController::SetFocus(AActor * NewFocus,EAIFocusPriority::Type InPriority)
```

AST · строки 275–289

```
278 Вызывает ClearFocus(InPriority)
281 Если (NewFocus)
283   Если (InPriority >= FocusInformation.Priorities.Num())
285     Вызывает FocusInformation.Priorities.SetNum(InPriority + 1)
287   Записывает в FocusInformation.Priorities[InPriority].Actor значение NewFocus
```

<a id="sym-1158356"></a>

## AAIController::ClearFocus

Source/Runtime/AIModule/Private/AIController.cpp, строка 291 · function

```
void AAIController::ClearFocus(EAIFocusPriority::Type InPriority)
```

AST · строки 291–298

```
293 Если (InPriority < FocusInformation.Priorities.Num())
295   Записывает в FocusInformation.Priorities[InPriority].Actor значение nullptr
296   Записывает в FocusInformation.Priorities[InPriority].Position значение FAISystem::InvalidLocation
```

<a id="sym-1158357"></a>

## AAIController::SetPerceptionComponent

Source/Runtime/AIModule/Private/AIController.cpp, строка 300 · function

```
void AAIController::SetPerceptionComponent(UAIPerceptionComponent & InPerceptionComponent)
```

AST · строки 300–307

```
302 Если (PerceptionComponent != nullptr)
304   Вызывает UE_VLOG(this, LogAIPerception, Warning, TEXT("Setting perception component while AIController already has one!"))
306 Записывает в PerceptionComponent значение &InPerceptionComponent
```

<a id="sym-1158358"></a>

## AAIController::LineOfSightTo

Source/Runtime/AIModule/Private/AIController.cpp, строка 309 · function

```
bool AAIController::LineOfSightTo(const AActor * Other,FVector ViewPoint,bool bAlternateChecks) const
```

AST · строки 309–417

```
311 Если (Other == nullptr)
313   Возвращает false
316 Если (ViewPoint.IsZero())
318   Объявляет — FRotator ViewRotation;
319   Вызывает GetActorEyesViewPoint(ViewPoint, ViewRotation)
322   Если (ViewPoint.IsZero())
324     Возвращает false
328 Объявляет — FVector TargetLocation = Other->GetTargetLocation(GetPawn());
330 Объявляет — FCollisionQueryParams CollisionParams(SCENE_QUERY_STAT(LineOfSight), true, this->GetPawn());
331 Вызывает CollisionParams.AddIgnoredActor(Other)
333 Объявляет — bool bHit = GetWorld()->LineTraceTestByChannel(ViewPoint, TargetLocation, ECC_Visibility, CollisionParams);
334 Если (!bHit)
336   Возвращает true
341 Объявляет — const APawn * OtherPawn = Cast<const APawn>(Other);
342 Если (!OtherPawn && Cast<UCapsuleComponent>(Other->GetRootComponent()) == NULL)
344   Возвращает false
347 Объявляет — const FVector OtherActorLocation = Other->GetActorLocation();
348 Объявляет — const FVector::FReal DistSq = (OtherActorLocation - ViewPoint).SizeSquared();
349 Если (DistSq > FARSIGHTTHRESHOLDSQUARED)
351   Возвращает false
354 Если (!OtherPawn && (DistSq > NEARSIGHTTHRESHOLDSQUARED))
356   Возвращает false
359 Объявляет — float OtherRadius, OtherHeight;
360 Вызывает Other->GetSimpleCollisionCylinder(OtherRadius, OtherHeight)
362 Если (!bAlternateChecks || !bLOSflag)
365   Записывает в bHit значение GetWorld()->LineTraceTestByChannel(ViewPoint, OtherActorLocation + FVector(0.f, 0.f, OtherHeight), ECC_Visibility, CollisionParams)
366   Если (!bHit)
368     Возвращает true
372 Если (!bSkipExtraLOSChecks && (!bAlternateChecks || bLOSflag))
375   Если (OtherRadius * OtherRadius / (OtherActorLocation - ViewPoint).SizeSquared() < 0.0001f)
377     Возвращает false
380   Объявляет — FVector Points[4];
381   Записывает в Points[0] значение OtherActorLocation - FVector(OtherRadius, -1 * OtherRadius, 0)
382   Записывает в Points[1] значение OtherActorLocation + FVector(OtherRadius, OtherRadius, 0)
383   Записывает в Points[2] значение OtherActorLocation - FVector(OtherRadius, OtherRadius, 0)
384   Записывает в Points[3] значение OtherActorLocation + FVector(OtherRadius, -1 * OtherRadius, 0)
385   Объявляет — int32 IndexMin = 0;
386   Объявляет — int32 IndexMax = 0;
387   Объявляет — FVector::FReal CurrentMax = (Points[0] - ViewPoint).SizeSquared();
388   Объявляет — FVector::FReal CurrentMin = CurrentMax;
389   Цикл — for (int32 PointIndex = 1; PointIndex<4; PointIndex++)
391     Объявляет — const FVector::FReal NextSize = (Points[PointIndex] - ViewPoint).SizeSquared();
392     Если (NextSize > CurrentMin)
394       Записывает в CurrentMin значение NextSize
395       Записывает в IndexMax значение PointIndex
397     Иначе
397       Если (NextSize < CurrentMax)
399         Записывает в CurrentMax значение NextSize
400         Записывает в IndexMin значение PointIndex
404   Цикл — for (int32 PointIndex = 0; PointIndex<4; PointIndex++)
406     Если ((PointIndex != IndexMin) && (PointIndex != IndexMax))
408       Записывает в bHit значение GetWorld()->LineTraceTestByChannel(ViewPoint, Points[PointIndex], ECC_Visibility, CollisionParams)
409       Если (!bHit)
411         Возвращает true
416 Возвращает false
```

<a id="sym-1158359"></a>

## AAIController::ActorsPerceptionUpdated

Source/Runtime/AIModule/Private/AIController.cpp, строка 419 · function

```
void AAIController::ActorsPerceptionUpdated(const TArray<AActor * > & UpdatedActors)
```

AST · строки 419–422

```
420 Пустое тело функции.
```

<a id="sym-1158360"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AIModule/Private/AIController.cpp, строка 424 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogTestAI,All,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1158361"></a>

## AAIController::SetControlRotation

Source/Runtime/AIModule/Private/AIController.cpp, строка 426 · function

```
void AAIController::SetControlRotation(const FRotator & NewRotation)
```

AST · строки 426–443

```
428 Если (!IsValidControlRotation(NewRotation))
430   Вызывает logOrEnsureNanError(TEXT("AAIController::SetControlRotation attempted to apply NaN-containing or NaN-causing rotation! (%s)"), *NewRotation.ToString())
431   Завершает вызов без значения
434 Если (!ControlRotation.Equals(NewRotation, 1e-3f))
436   Записывает в ControlRotation значение NewRotation
438   Если (!bSkipRootComponentUpdate && RootComponent && RootComponent->IsUsingAbsoluteRotation())
440     Вызывает RootComponent->SetWorldRotation(GetControlRotation())
```

<a id="sym-1158362"></a>

## AAIController::UpdateControlRotation

Source/Runtime/AIModule/Private/AIController.cpp, строка 445 · function

```
void AAIController::UpdateControlRotation(float DeltaTime,bool bUpdatePawn)
```

AST · строки 445–481

```
447 Объявляет — APawn* const MyPawn = GetPawn();
448 Если (MyPawn)
450   Объявляет — FRotator NewControlRotation = GetControlRotation();
453   Объявляет — const FVector FocalPoint = GetFocalPoint();
454   Если (FAISystem::IsValidLocation(FocalPoint))
456     Записывает в NewControlRotation значение (FocalPoint - MyPawn->GetPawnViewLocation()).Rotation()
458   Иначе
458     Если (bSetControlRotationFromPawnOrientation)
460       Записывает в NewControlRotation значение MyPawn->GetActorRotation()
464   Если (NewControlRotation.Pitch != 0 && Cast<APawn>(GetFocusActor()) == nullptr)
466     Записывает в NewControlRotation.Pitch значение 0.f
469   Вызывает SetControlRotation(NewControlRotation)
471   Если (bUpdatePawn)
473     Объявляет — const FRotator CurrentPawnRotation = MyPawn->GetActorRotation();
475     Если (CurrentPawnRotation.Equals(NewControlRotation, 1e-3f) == false)
477       Вызывает MyPawn->FaceRotation(NewControlRotation, DeltaTime)
```

<a id="sym-1158363"></a>

## AAIController::OnPossess

Source/Runtime/AIModule/Private/AIController.cpp, строка 484 · function

```
void AAIController::OnPossess(APawn * InPawn)
```

AST · строки 484–539

```
487 Если (InPawn != nullptr && !IsValid(InPawn))
489   Завершает вызов без значения
492 Вызывает Super::OnPossess(InPawn)
494 Если (GetPawn() == nullptr || InPawn == nullptr)
496   Завершает вызов без значения
502 Если (PathFollowingComponent)
504   Вызывает PathFollowingComponent->Initialize()
507 Если (bWantsPlayerState)
509   Вызывает ChangeState(NAME_Playing)
514 Если (CachedGameplayTasksComponent == nullptr)
516   Объявляет — UGameplayTasksComponent* GTComp = InPawn->FindComponentByClass<UGameplayTasksComponent>();
517   Если (GTComp == nullptr)
519     Записывает в GTComp значение NewObject<UGameplayTasksComponent>(InPawn, TEXT("GameplayTasksComponent"))
520     Вызывает GTComp->RegisterComponent()
522   Записывает в CachedGameplayTasksComponent значение GTComp
525 Если (CachedGameplayTasksComponent && !CachedGameplayTasksComponent->OnClaimedResourcesChange.Contains(this, GET_FUNCTION_NAME_CHECKED(AAIController, OnGameplayTaskResourcesClaimed)))
527   Вызывает CachedGameplayTasksComponent->OnClaimedResourcesChange.AddDynamic(this, &AAIController::OnGameplayTaskResourcesClaimed)
530 Если (Blackboard && Blackboard->GetBlackboardAsset())
532   Вызывает InitializeBlackboard(*Blackboard, *Blackboard->GetBlackboardAsset())
535 Если (bStartAILogicOnPossess && BrainComponent)
537   Вызывает BrainComponent->StartLogic()
```

<a id="sym-1158364"></a>

## AAIController::OnUnPossess

Source/Runtime/AIModule/Private/AIController.cpp, строка 541 · function

```
void AAIController::OnUnPossess()
```

AST · строки 541–572

```
543 Объявляет — const bool bGameplayTaskCleanupRequired = (CachedGameplayTasksComponent && (CachedGameplayTasksComponent->GetOwner() == GetPawn()));
549 Если (bGameplayTaskCleanupRequired)
551   Вызывает CachedGameplayTasksComponent->EndAllResourceConsumingTasksOwnedBy(*this)
554 Вызывает Super::OnUnPossess()
556 Если (PathFollowingComponent)
558   Вызывает PathFollowingComponent->Cleanup()
561 Если (bStopAILogicOnUnposses)
563   Вызывает CleanupBrainComponent()
567 Если (bGameplayTaskCleanupRequired)
569   Вызывает CachedGameplayTasksComponent->OnClaimedResourcesChange.RemoveDynamic(this, &AAIController::OnGameplayTaskResourcesClaimed)
570   Записывает в CachedGameplayTasksComponent значение nullptr
```

<a id="sym-1158365"></a>

## AAIController::SetPawn

Source/Runtime/AIModule/Private/AIController.cpp, строка 574 · function

```
void AAIController::SetPawn(APawn * InPawn)
```

AST · строки 574–590

```
576 Вызывает Super::SetPawn(InPawn)
578 Если (Blackboard)
580   Объявляет — const UBlackboardData* BBAsset = Blackboard->GetBlackboardAsset();
581   Если (BBAsset)
583     Объявляет — const FBlackboard::FKey SelfKey = BBAsset->GetKeyID(FBlackboard::KeySelf);
584     Если (SelfKey != FBlackboard::InvalidKey)
586       Вызывает Blackboard->SetValue<UBlackboardKeyType_Object>(SelfKey, GetPawn())
```

<a id="sym-1158366"></a>

## AAIController::MoveToActor

Source/Runtime/AIModule/Private/AIController.cpp, строка 592 · function

```
EPathFollowingRequestResult::Type AAIController::MoveToActor(AActor * Goal,float AcceptanceRadius,bool bStopOnOverlap,bool bUsePathfinding,bool bCanStrafe,TSubclassOf<UNavigationQueryFilter> FilterClass,bool bAllowPartialPaths)
```

AST · строки 592–610

```
595 Если (PathFollowingComponent && PathFollowingComponent->GetStatus() != EPathFollowingStatus::Idle)
597   Вызывает PathFollowingComponent->AbortMove(*this, FPathFollowingResultFlags::ForcedScript | FPathFollowingResultFlags::NewRequest , FAIRequestID::CurrentRequest, EPathFollowingVelocityMode::Keep)
601 Объявляет — FAIMoveRequest MoveReq(Goal);
602 Вызывает MoveReq.SetUsePathfinding(bUsePathfinding)
603 Вызывает MoveReq.SetAllowPartialPath(bAllowPartialPaths)
604 Вызывает MoveReq.SetNavigationFilter(*FilterClass ? FilterClass : DefaultNavigationFilterClass)
605 Вызывает MoveReq.SetAcceptanceRadius(AcceptanceRadius)
606 Вызывает MoveReq.SetReachTestIncludesAgentRadius(bStopOnOverlap)
607 Вызывает MoveReq.SetCanStrafe(bCanStrafe)
609 Возвращает MoveTo(MoveReq)
```

<a id="sym-1158367"></a>

## AAIController::MoveToLocation

Source/Runtime/AIModule/Private/AIController.cpp, строка 612 · function

```
EPathFollowingRequestResult::Type AAIController::MoveToLocation(const FVector & Dest,float AcceptanceRadius,bool bStopOnOverlap,bool bUsePathfinding,bool bProjectDestinationToNavigation,bool bCanStrafe,TSubclassOf<UNavigationQueryFilter> FilterClass,bool bAllowPartialPaths)
```

AST · строки 612–631

```
615 Если (PathFollowingComponent && PathFollowingComponent->GetStatus() != EPathFollowingStatus::Idle)
617   Вызывает PathFollowingComponent->AbortMove(*this, FPathFollowingResultFlags::ForcedScript | FPathFollowingResultFlags::NewRequest , FAIRequestID::CurrentRequest, EPathFollowingVelocityMode::Keep)
621 Объявляет — FAIMoveRequest MoveReq(Dest);
622 Вызывает MoveReq.SetUsePathfinding(bUsePathfinding)
623 Вызывает MoveReq.SetAllowPartialPath(bAllowPartialPaths)
624 Вызывает MoveReq.SetProjectGoalLocation(bProjectDestinationToNavigation)
625 Вызывает MoveReq.SetNavigationFilter(*FilterClass ? FilterClass : DefaultNavigationFilterClass)
626 Вызывает MoveReq.SetAcceptanceRadius(AcceptanceRadius)
627 Вызывает MoveReq.SetReachTestIncludesAgentRadius(bStopOnOverlap)
628 Вызывает MoveReq.SetCanStrafe(bCanStrafe)
630 Возвращает MoveTo(MoveReq)
```

<a id="sym-1158368"></a>

## AAIController::MergePaths

Source/Runtime/AIModule/Private/AIController.cpp, строка 633 · function

```
void AAIController::MergePaths(const FNavPathSharedPtr & InitialPath,FNavPathSharedPtr & InOutMergedPath) const
```

AST · строки 633–662

```
635 Если (!InitialPath.IsValid() || !InitialPath->IsValid())
637   Вызывает UE_VLOG_UELOG(this, LogAINavigation, Error, TEXT("%hs: InitialPath is Invalid"), __FUNCTION__)
638   Завершает вызов без значения
641 Если (!InOutMergedPath.IsValid() || !InOutMergedPath->IsValid())
643   Вызывает UE_VLOG_UELOG(this, LogAINavigation, Error, TEXT("%hs: InOutMergedPath is Invalid"), __FUNCTION__)
644   Завершает вызов без значения
647 Объявляет — const TArray<FNavPathPoint>& InitialPathPoints = InitialPath->GetPathPoints();
648 Объявляет — TArray<FNavPathPoint>& InOutPathPoints = InOutMergedPath->GetPathPoints();
650 Если (!InitialPathPoints.Last().Location.Equals(InOutPathPoints[0].Location))
652   Вызывает UE_VLOG_UELOG(this, LogAINavigation, Error, TEXT("%hs: last %s and first %s points don't match."), __FUNCTION__, *InitialPathPoints.Last().Location.ToString(), *InOutPathPoints[0].Location.ToString())
653   Завершает вызов без значения
657 Объявляет — const int32 StartingPointIndex = PathFollowingComponent ? PathFollowingComponent->GetCurrentPathIndex() : 0;
658 Если (StartingPointIndex < InitialPathPoints.Num())
660   Вызывает InOutPathPoints.Insert(&InitialPathPoints[StartingPointIndex], InitialPathPoints.Num() - StartingPointIndex - 1, 0)
```

<a id="sym-1158369"></a>

## AAIController::MoveTo

Source/Runtime/AIModule/Private/AIController.cpp, строка 664 · function

```
FPathFollowingRequestResult AAIController::MoveTo(const FAIMoveRequest & MoveRequest,FNavPathSharedPtr * OutPath)
```

AST · строки 664–784

```
669 Вызывает SCOPE_CYCLE_COUNTER(STAT_MoveTo)
670 Вызывает UE_VLOG(this, LogAINavigation, Log, TEXT("MoveTo: %s"), *MoveRequest.ToString())
672 Объявляет — FPathFollowingRequestResult ResultData;
673 Записывает в ResultData.Code значение EPathFollowingRequestResult::Failed
675 Если (MoveRequest.IsValid() == false)
677   Вызывает UE_VLOG(this, LogAINavigation, Error, TEXT("MoveTo request failed due MoveRequest not being valid. Most probably desired Goal Actor not longer exists. MoveRequest: '%s'"), *MoveRequest.ToString())
678   Возвращает ResultData
681 Если (PathFollowingComponent == nullptr)
683   Вызывает UE_VLOG(this, LogAINavigation, Error, TEXT("MoveTo request failed due missing PathFollowingComponent"))
684   Возвращает ResultData
687 Объявляет — bool bCanRequestMove = true;
688 Объявляет — bool bAlreadyAtGoal = false;
690 Если (!MoveRequest.IsMoveToActorRequest())
692   Если (MoveRequest.GetGoalLocation().ContainsNaN() || FAISystem::IsValidLocation(MoveRequest.GetGoalLocation()) == false)
694     Вызывает UE_VLOG(this, LogAINavigation, Error, TEXT("AAIController::MoveTo: Destination is not valid! Goal(%s)"), TEXT_AI_LOCATION(MoveRequest.GetGoalLocation()))
695     Записывает в bCanRequestMove значение false
699   Если (bCanRequestMove && MoveRequest.IsProjectingGoal())
701     Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
702     Объявляет — const FNavAgentProperties& AgentProps = GetNavAgentPropertiesRef();
703     Объявляет — FNavLocation ProjectedLocation;
705     Если (NavSys && !NavSys->ProjectPointToNavigation(MoveRequest.GetGoalLocation(), ProjectedLocation, INVALID_NAVEXTENT, &AgentProps))
707       Если (MoveRequest.IsUsingPathfinding())
709         Вызывает UE_VLOG_LOCATION(this, LogAINavigation, Error, MoveRequest.GetGoalLocation(), 30.f, FColor::Red, TEXT("AAIController::MoveTo failed to project destination location to navmesh"))
711       Иначе
713         Вызывает UE_VLOG_LOCATION(this, LogAINavigation, Error, MoveRequest.GetGoalLocation(), 30.f, FColor::Red, TEXT("AAIController::MoveTo failed to project destination location to navmesh, path finding is disabled perhaps disable goal projection ?"))
716       Записывает в bCanRequestMove значение false
719     Вызывает MoveRequest.UpdateGoalLocation(ProjectedLocation.Location)
722   Записывает в bAlreadyAtGoal значение bCanRequestMove && PathFollowingComponent->HasReached(MoveRequest)
724 Иначе
726   Записывает в bAlreadyAtGoal значение bCanRequestMove && PathFollowingComponent->HasReached(MoveRequest)
729 Если (bAlreadyAtGoal)
731   Вызывает UE_VLOG(this, LogAINavigation, Log, TEXT("MoveTo: already at goal!"))
732   Записывает в ResultData.MoveId значение PathFollowingComponent->RequestMoveWithImmediateFinish(EPathFollowingResult::Success)
733   Записывает в ResultData.Code значение EPathFollowingRequestResult::AlreadyAtGoal
735 Иначе
735   Если (bCanRequestMove)
737     Объявляет — FPathFindingQuery PFQuery;
739     Объявляет — bool bShouldMergePaths = false;
740     Объявляет — FVector StartLocation = GetNavAgentLocation();
741     Если (MoveRequest.ShouldStartFromPreviousPath())
743       Объявляет — FNavPathSharedPtr CurrentPath = PathFollowingComponent->GetPath();
744       Если (CurrentPath.IsValid() && CurrentPath->IsValid() && CurrentPath->GetPathPoints().Num() > 0)
746         Записывает в StartLocation значение CurrentPath->GetPathPoints().Last()
747         Записывает в bShouldMergePaths значение true
751     Объявляет — const bool bValidQuery = BuildPathfindingQuery(MoveRequest, StartLocation, PFQuery);
752     Если (bValidQuery)
754       Объявляет — FNavPathSharedPtr Path;
755       Вызывает FindPathForMoveRequest(MoveRequest, PFQuery, Path)
757       Если (bShouldMergePaths && Path.IsValid())
760         Вызывает MergePaths(PathFollowingComponent->GetPath(), Path)
763       Объявляет — const FAIRequestID RequestID = Path.IsValid() ? RequestMove(MoveRequest, Path) : FAIRequestID::InvalidRequest;
764       Если (RequestID.IsValid())
766         Записывает в bAllowStrafe значение MoveRequest.CanStrafe()
767         Записывает в ResultData.MoveId значение RequestID
768         Записывает в ResultData.Code значение EPathFollowingRequestResult::RequestSuccessful
770         Если (OutPath)
772           Записывает в *OutPath значение Path
778 Если (ResultData.Code == EPathFollowingRequestResult::Failed)
780   Записывает в ResultData.MoveId значение PathFollowingComponent->RequestMoveWithImmediateFinish(EPathFollowingResult::Invalid)
783 Возвращает ResultData
```

<a id="sym-1158370"></a>

## AAIController::RequestMove

Source/Runtime/AIModule/Private/AIController.cpp, строка 786 · function

```
FAIRequestID AAIController::RequestMove(const FAIMoveRequest & MoveRequest,FNavPathSharedPtr Path)
```

AST · строки 786–795

```
788 Объявляет — uint32 RequestID = FAIRequestID::InvalidRequest;
789 Если (PathFollowingComponent)
791   Записывает в RequestID значение PathFollowingComponent->RequestMove(MoveRequest, Path)
794 Возвращает RequestID
```

<a id="sym-1158371"></a>

## AAIController::PauseMove

Source/Runtime/AIModule/Private/AIController.cpp, строка 797 · function

```
bool AAIController::PauseMove(FAIRequestID RequestToPause)
```

AST · строки 797–805

```
799 Если (PathFollowingComponent != NULL && RequestToPause.IsEquivalent(PathFollowingComponent->GetCurrentRequestId()))
801   Вызывает PathFollowingComponent->PauseMove(RequestToPause, EPathFollowingVelocityMode::Reset)
802   Возвращает true
804 Возвращает false
```

<a id="sym-1158372"></a>

## AAIController::ResumeMove

Source/Runtime/AIModule/Private/AIController.cpp, строка 807 · function

```
bool AAIController::ResumeMove(FAIRequestID RequestToResume)
```

AST · строки 807–815

```
809 Если (PathFollowingComponent != NULL && RequestToResume.IsEquivalent(PathFollowingComponent->GetCurrentRequestId()))
811   Вызывает PathFollowingComponent->ResumeMove(RequestToResume)
812   Возвращает true
814 Возвращает false
```

<a id="sym-1158373"></a>

## AAIController::StopMovement

Source/Runtime/AIModule/Private/AIController.cpp, строка 817 · function

```
void AAIController::StopMovement()
```

AST · строки 817–825

```
821 Если (PathFollowingComponent)
823   Вызывает PathFollowingComponent->AbortMove(*this, FPathFollowingResultFlags::MovementStop | FPathFollowingResultFlags::ForcedScript)
```

<a id="sym-1158374"></a>

## AAIController::ShouldPostponePathUpdates

Source/Runtime/AIModule/Private/AIController.cpp, строка 827 · function

```
bool AAIController::ShouldPostponePathUpdates() const
```

AST · строки 827–834

```
829 Если (PathFollowingComponent && PathFollowingComponent->HasStartedNavLinkMove())
831   Возвращает true
833 Возвращает Super::ShouldPostponePathUpdates()
```

<a id="sym-1158375"></a>

## AAIController::BuildPathfindingQuery

Source/Runtime/AIModule/Private/AIController.cpp, строка 836 · function

```
bool AAIController::BuildPathfindingQuery(const FAIMoveRequest & MoveRequest,FPathFindingQuery & OutQuery) const
```

AST · строки 836–839

```
838 Возвращает BuildPathfindingQuery(MoveRequest, GetNavAgentLocation(), OutQuery)
```

<a id="sym-1158376"></a>

## AAIController::BuildPathfindingQuery

Source/Runtime/AIModule/Private/AIController.cpp, строка 841 · function

```
bool AAIController::BuildPathfindingQuery(const FAIMoveRequest & MoveRequest,const FVector & StartLocation,FPathFindingQuery & OutQuery) const
```

AST · строки 841–897

```
843 Объявляет — bool bResult = false;
845 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
846 Объявляет — const ANavigationData* NavData = (NavSys == nullptr) ? nullptr : MoveRequest.IsUsingPathfinding() ? NavSys->GetNavDataForProps(GetNavAgentPropertiesRef(), GetNavAgentLocation()) : NavSys->GetAbstractNavData();
850 Если (NavData)
852   Объявляет — FVector GoalLocation = MoveRequest.GetGoalLocation();
853   Если (MoveRequest.IsMoveToActorRequest())
855     Объявляет — const INavAgentInterface* NavGoal = Cast<const INavAgentInterface>(MoveRequest.GetGoalActor());
856     Если (NavGoal)
858       Объявляет — const FVector Offset = NavGoal->GetMoveGoalOffset(this);
859       Записывает в GoalLocation значение FQuatRotationTranslationMatrix(MoveRequest.GetGoalActor()->GetActorQuat(), NavGoal->GetNavAgentLocation()).TransformPosition(Offset)
861     Иначе
863       Записывает в GoalLocation значение MoveRequest.GetGoalActor()->GetActorLocation()
867   Объявляет — FSharedConstNavQueryFilter NavFilter = UNavigationQueryFilter::GetQueryFilter(*NavData, this, MoveRequest.GetNavigationFilter());
868   Записывает в OutQuery значение FPathFindingQuery(*this, *NavData, StartLocation, GoalLocation, NavFilter)
869   Вызывает OutQuery.SetAllowPartialPaths(MoveRequest.IsUsingPartialPaths())
870   Вызывает OutQuery.SetRequireNavigableEndLocation(MoveRequest.IsNavigableEndLocationRequired())
871   Если (MoveRequest.IsApplyingCostLimitFromHeuristic())
873     Объявляет — const float HeuristicScale = NavFilter->GetHeuristicScale();
874     Записывает в OutQuery.CostLimit значение FPathFindingQuery::ComputeCostLimitFromHeuristic(OutQuery.StartLocation, OutQuery.EndLocation, HeuristicScale, MoveRequest.GetCostLimitFactor(), MoveRequest.GetMinimumCostLimit())
877   Если (PathFollowingComponent)
879     Вызывает PathFollowingComponent->OnPathfindingQuery(OutQuery)
882   Записывает в bResult значение true
884 Иначе
886   Если (NavSys == nullptr)
888     Вызывает UE_VLOG(this, LogAINavigation, Warning, TEXT("Unable AAIController::BuildPathfindingQuery due to no NavigationSystem present. Note that even pathfinding-less movement requires presence of NavigationSystem."))
890   Иначе
892     Вызывает UE_VLOG(this, LogAINavigation, Warning, TEXT("Unable to find NavigationData instance while calling AAIController::BuildPathfindingQuery"))
896 Возвращает bResult
```

<a id="sym-1158377"></a>

## AAIController::FindPathForMoveRequest

Source/Runtime/AIModule/Private/AIController.cpp, строка 899 · function

```
void AAIController::FindPathForMoveRequest(const FAIMoveRequest & MoveRequest,FPathFindingQuery & Query,FNavPathSharedPtr & OutPath) const
```

AST · строки 899–928

```
901 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Overall)
903 Объявляет — UNavigationSystemV1* NavSys = FNavigationSystem::GetCurrent<UNavigationSystemV1>(GetWorld());
904 Если (NavSys)
906   Объявляет — FPathFindingResult PathResult = NavSys->FindPathSync(Query);
907   Если (PathResult.Result != ENavigationQueryResult::Error)
909     Если (PathResult.IsSuccessful() && PathResult.Path.IsValid())
911       Если (MoveRequest.IsMoveToActorRequest())
913         Вызывает PathResult.Path->SetGoalActorObservation(*MoveRequest.GetGoalActor(), 100.0f)
916       Вызывает PathResult.Path->EnableRecalculationOnInvalidation(true)
917       Записывает в OutPath значение PathResult.Path
920   Иначе
922     Вызывает UE_VLOG(this, LogAINavigation, Error, TEXT("Trying to find path to %s resulted in Error") , MoveRequest.IsMoveToActorRequest() ? *GetNameSafe(MoveRequest.GetGoalActor()) : *MoveRequest.GetGoalLocation().ToString())
924     Вызывает UE_VLOG_SEGMENT(this, LogAINavigation, Error, GetPawn() ? GetPawn()->GetActorLocation() : FAISystem::InvalidLocation , MoveRequest.GetGoalLocation(), FColor::Red, TEXT("Failed move to %s"), *GetNameSafe(MoveRequest.GetGoalActor()))
```

<a id="sym-1158378"></a>

## AAIController::PreparePathfinding

Source/Runtime/AIModule/Private/AIController.cpp, строка 931 · function

```
bool AAIController::PreparePathfinding(const FAIMoveRequest & MoveRequest,FPathFindingQuery & Query)
```

Возвращает результат BuildPathfindingQuery с аргументами MoveRequest, Query. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 931–934

```
933 Возвращает BuildPathfindingQuery(MoveRequest, Query)
```

<a id="sym-1158379"></a>

## AAIController::RequestPathAndMove

Source/Runtime/AIModule/Private/AIController.cpp, строка 937 · function

```
FAIRequestID AAIController::RequestPathAndMove(const FAIMoveRequest & MoveRequest,FPathFindingQuery & Query)
```

AST · строки 937–950

```
939 Объявляет — FAIRequestID MoveId = FAIRequestID::InvalidRequest;
941 Объявляет — FNavPathSharedPtr FoundPath;
942 Вызывает FindPathForMoveRequest(MoveRequest, Query, FoundPath)
944 Если (FoundPath.IsValid())
946   Записывает в MoveId значение RequestMove(MoveRequest, FoundPath)
949 Возвращает MoveId
```

<a id="sym-1158380"></a>

## AAIController::GetMoveStatus

Source/Runtime/AIModule/Private/AIController.cpp, строка 952 · function

```
EPathFollowingStatus::Type AAIController::GetMoveStatus() const
```

AST · строки 952–955

```
954 Возвращает (PathFollowingComponent) ? PathFollowingComponent->GetStatus() : EPathFollowingStatus::Idle
```

<a id="sym-1158381"></a>

## AAIController::HasPartialPath

Source/Runtime/AIModule/Private/AIController.cpp, строка 957 · function

```
bool AAIController::HasPartialPath() const
```

AST · строки 957–960

```
959 Возвращает (PathFollowingComponent != NULL) && (PathFollowingComponent->HasPartialPath())
```

<a id="sym-1158382"></a>

## AAIController::IsFollowingAPath

Source/Runtime/AIModule/Private/AIController.cpp, строка 962 · function

```
bool AAIController::IsFollowingAPath() const
```

AST · строки 962–965

```
964 Возвращает (PathFollowingComponent != nullptr) && (PathFollowingComponent->GetStatus() != EPathFollowingStatus::Idle)
```

<a id="sym-1158383"></a>

## AAIController::GetPathFollowingAgent

Source/Runtime/AIModule/Private/AIController.cpp, строка 967 · function

```
IPathFollowingAgentInterface * AAIController::GetPathFollowingAgent() const
```

AST · строки 967–970

```
969 Возвращает PathFollowingComponent
```

<a id="sym-1158384"></a>

## AAIController::GetImmediateMoveDestination

Source/Runtime/AIModule/Private/AIController.cpp, строка 972 · function

```
FVector AAIController::GetImmediateMoveDestination() const
```

AST · строки 972–975

```
974 Возвращает (PathFollowingComponent) ? PathFollowingComponent->GetCurrentTargetLocation() : FVector::ZeroVector
```

<a id="sym-1158385"></a>

## AAIController::SetMoveBlockDetection

Source/Runtime/AIModule/Private/AIController.cpp, строка 977 · function

```
void AAIController::SetMoveBlockDetection(bool bEnable)
```

AST · строки 977–983

```
979 Если (PathFollowingComponent)
981   Вызывает PathFollowingComponent->SetBlockDetectionState(bEnable)
```

<a id="sym-1158386"></a>

## AAIController::OnMoveCompleted

Source/Runtime/AIModule/Private/AIController.cpp, строка 985 · function

```
void AAIController::OnMoveCompleted(FAIRequestID RequestID,const FPathFollowingResult & Result)
```

AST · строки 985–989

```
987 Вызывает ReceiveMoveCompleted.Broadcast(RequestID, Result.Code)
988 Вызывает OnMoveCompleted(RequestID, Result.Code)
```

<a id="sym-1158387"></a>

## AAIController::OnMoveCompleted

Source/Runtime/AIModule/Private/AIController.cpp, строка 991 · function

```
void AAIController::OnMoveCompleted(FAIRequestID RequestID,EPathFollowingResult::Type Result)
```

AST · строки 991–994

```
992 Пустое тело функции.
```

<a id="sym-1158388"></a>

## AAIController::GetCurrentMoveRequestID

Source/Runtime/AIModule/Private/AIController.cpp, строка 996 · function

```
FAIRequestID AAIController::GetCurrentMoveRequestID() const
```

AST · строки 996–999

```
998 Возвращает GetPathFollowingComponent() ? GetPathFollowingComponent()->GetCurrentRequestId() : FAIRequestID::InvalidRequest
```

<a id="sym-1158389"></a>

## AAIController::RunBehaviorTree

Source/Runtime/AIModule/Private/AIController.cpp, строка 1001 · function

```
bool AAIController::RunBehaviorTree(UBehaviorTree * BTAsset)
```

AST · строки 1001–1043

```
1008 Если (BTAsset == NULL)
1010   Вызывает UE_VLOG(this, LogBehaviorTree, Warning, TEXT("RunBehaviorTree: Unable to run NULL behavior tree"))
1011   Возвращает false
1014 Объявляет — bool bSuccess = true;
1017 Объявляет — UBlackboardComponent* BlackboardComp = Blackboard;
1018 Если (BTAsset->BlackboardAsset && (Blackboard == nullptr || Blackboard->IsCompatibleWith(BTAsset->BlackboardAsset) == false))
1020   Записывает в bSuccess значение UseBlackboard(BTAsset->BlackboardAsset, BlackboardComp)
1023 Если (bSuccess)
1025   Объявляет — UBehaviorTreeComponent* BTComp = Cast<UBehaviorTreeComponent>(BrainComponent);
1026   Если (BTComp == NULL)
1028     Вызывает UE_VLOG(this, LogBehaviorTree, Log, TEXT("RunBehaviorTree: spawning BehaviorTreeComponent.."))
1030     Записывает в BTComp значение NewObject<UBehaviorTreeComponent>(this)
1031     Вызывает BTComp->RegisterComponent()
1032     Вызывает REDIRECT_OBJECT_TO_VLOG(BTComp, this)
1036   Записывает в BrainComponent значение BTComp
1038   Вызывает check(BTComp != NULL)
1039   Вызывает BTComp->StartTree(*BTAsset, EBTExecutionMode::Looped)
1042 Возвращает bSuccess
```

<a id="sym-1158390"></a>

## AAIController::CleanupBrainComponent

Source/Runtime/AIModule/Private/AIController.cpp, строка 1045 · function

```
void AAIController::CleanupBrainComponent()
```

AST · строки 1045–1051

```
1047 Если (BrainComponent)
1049   Вызывает BrainComponent->Cleanup()
```

<a id="sym-1158391"></a>

## AAIController::ClaimTaskResource

Source/Runtime/AIModule/Private/AIController.cpp, строка 1053 · function

```
void AAIController::ClaimTaskResource(TSubclassOf<UGameplayTaskResource> ResourceClass)
```

AST · строки 1053–1073

```
1055 Если (CachedGameplayTasksComponent)
1057   Объявляет — const uint8 ResourceID = UGameplayTaskResource::GetResourceID(ResourceClass);
1058   Если (ScriptClaimedResources.HasID(ResourceID) == false)
1060     Вызывает ScriptClaimedResources.AddID(ResourceID)
1062     Вызывает UE_VLOG(this, LogGameplayTasks, Log, TEXT("ClaimTaskResource %s"), *GetNameSafe(*ResourceClass))
1064     Объявляет — IGameplayTaskOwnerInterface& AsTaskOwner = *this;
1065     Объявляет — UGameplayTask_ClaimResource* ResourceTask = UGameplayTask_ClaimResource::ClaimResource(AsTaskOwner, ResourceClass, uint8(EAITaskPriority::High), ResourceClass->GetFName());
1066     Если (ResourceTask)
1068       Вызывает CachedGameplayTasksComponent->AddTaskReadyForActivation(*ResourceTask)
1070     Вызывает UE_CVLOG(ResourceTask == nullptr, this, LogGameplayTasks, Warning, TEXT("ClaimTaskResource failed to create UGameplayTask_ClaimResource instance"))
```

<a id="sym-1158392"></a>

## AAIController::UnclaimTaskResource

Source/Runtime/AIModule/Private/AIController.cpp, строка 1075 · function

```
void AAIController::UnclaimTaskResource(TSubclassOf<UGameplayTaskResource> ResourceClass)
```

AST · строки 1075–1094

```
1077 Если (CachedGameplayTasksComponent)
1079   Объявляет — const uint8 ResourceID = UGameplayTaskResource::GetResourceID(ResourceClass);
1080   Если (ScriptClaimedResources.HasID(ResourceID) == true)
1082     Вызывает ScriptClaimedResources.RemoveID(ResourceID)
1084     Вызывает UE_VLOG(this, LogGameplayTasks, Log, TEXT("UnclaimTaskResource %s"), *GetNameSafe(*ResourceClass))
1086     Объявляет — UGameplayTask* ResourceTask = CachedGameplayTasksComponent->FindResourceConsumingTaskByName(ResourceClass->GetFName());
1087     Если (ResourceTask)
1089       Вызывает ResourceTask->EndTask()
1091     Вызывает UE_CVLOG(ResourceTask == nullptr, this, LogGameplayTasks, Warning, TEXT("UnclaimTaskResource failed to find UGameplayTask_ClaimResource instance"))
```

<a id="sym-1158393"></a>

## AAIController::InitializeBlackboard

Source/Runtime/AIModule/Private/AIController.cpp, строка 1096 · function

```
bool AAIController::InitializeBlackboard(UBlackboardComponent & BlackboardComp,UBlackboardData & BlackboardAsset)
```

AST · строки 1096–1113

```
1098 Вызывает check(BlackboardComp.GetOwner() == this)
1100 Если (BlackboardComp.InitializeBlackboard(BlackboardAsset))
1103   Объявляет — const FBlackboard::FKey SelfKey = BlackboardAsset.GetKeyID(FBlackboard::KeySelf);
1104   Если (SelfKey != FBlackboard::InvalidKey)
1106     Вызывает BlackboardComp.SetValue<UBlackboardKeyType_Object>(SelfKey, GetPawn())
1109   Вызывает OnUsingBlackBoard(&BlackboardComp, &BlackboardAsset)
1110   Возвращает true
1112 Возвращает false
```

<a id="sym-1158394"></a>

## AAIController::UseBlackboard

Source/Runtime/AIModule/Private/AIController.cpp, строка 1115 · function

```
bool AAIController::UseBlackboard(UBlackboardData * BlackboardAsset,UBlackboardComponent * & BlackboardComponent)
```

AST · строки 1115–1151

```
1117 Если (BlackboardAsset == nullptr)
1119   Вызывает UE_VLOG(this, LogBehaviorTree, Log, TEXT("UseBlackboard: trying to use NULL Blackboard asset. Ignoring"))
1120   Возвращает false
1123 Объявляет — bool bSuccess = true;
1124 Записывает в Blackboard значение FindComponentByClass<UBlackboardComponent>()
1126 Если (Blackboard == nullptr)
1128   Записывает в Blackboard значение NewObject<UBlackboardComponent>(this, TEXT("BlackboardComponent"))
1129   Вызывает REDIRECT_OBJECT_TO_VLOG(Blackboard, this)
1130   Если (Blackboard != nullptr)
1132     Записывает в bSuccess значение InitializeBlackboard(*Blackboard, *BlackboardAsset)
1133     Вызывает Blackboard->RegisterComponent()
1136 Иначе
1136   Если (Blackboard->GetBlackboardAsset() == nullptr)
1138     Записывает в bSuccess значение InitializeBlackboard(*Blackboard, *BlackboardAsset)
1140   Иначе
1140     Если (Blackboard->GetBlackboardAsset() != BlackboardAsset)
1143       Вызывает UE_VLOG(this, LogBehaviorTree, Log, TEXT("UseBlackboard: requested blackboard %s while already has %s instantiated. Forcing new BB.") , *GetNameSafe(BlackboardAsset), *GetNameSafe(Blackboard->GetBlackboardAsset()))
1145       Записывает в bSuccess значение InitializeBlackboard(*Blackboard, *BlackboardAsset)
1148 Записывает в BlackboardComponent значение Blackboard
1150 Возвращает bSuccess
```

<a id="sym-1158395"></a>

## AAIController::ShouldSyncBlackboardWith

Source/Runtime/AIModule/Private/AIController.cpp, строка 1153 · function

```
bool AAIController::ShouldSyncBlackboardWith(const UBlackboardComponent & OtherBlackboardComponent) const
```

AST · строки 1153–1159

```
1155 Возвращает Blackboard != nullptr && Blackboard->GetBlackboardAsset() != nullptr && OtherBlackboardComponent.GetBlackboardAsset() != nullptr && Blackboard->GetBlackboardAsset()->IsRelatedTo(*OtherBlackboardComponent.GetBlackboardAsset())
```

<a id="sym-1158396"></a>

## AAIController::SuggestTossVelocity

Source/Runtime/AIModule/Private/AIController.cpp, строка 1161 · function

```
bool AAIController::SuggestTossVelocity(FVector & OutTossVelocity,FVector Start,FVector End,float TossSpeed,bool bPreferHighArc,float CollisionRadius,bool bOnlyTraceUp)
```

AST · строки 1161–1175

```
1164 Объявляет — APhysicsVolume const* const PhysicsVolume = GetPawn() ? GetPawn()->GetPhysicsVolume() : nullptr;
1165 Объявляет — float const GravityOverride = PhysicsVolume ? PhysicsVolume->GetGravityZ() : 0.f;
1166 Объявляет — ESuggestProjVelocityTraceOption::Type const TraceOption = bOnlyTraceUp ? ESuggestProjVelocityTraceOption::OnlyTraceWhileAscending : ESuggestProjVelocityTraceOption::TraceFullPath;
1168 Объявляет — UGameplayStatics::FSuggestProjectileVelocityParameters VelocityParams = UGameplayStatics::FSuggestProjectileVelocityParameters(this, Start, End, TossSpeed);
1169 Записывает в VelocityParams.bFavorHighArc значение bPreferHighArc
1170 Записывает в VelocityParams.CollisionRadius значение CollisionRadius
1171 Записывает в VelocityParams.OverrideGravityZ значение GravityOverride
1172 Записывает в VelocityParams.TraceOption значение TraceOption
1174 Возвращает UGameplayStatics::SuggestProjectileVelocity(VelocityParams, OutTossVelocity)
```

<a id="sym-1158397"></a>

## AAIController::GetDebugIcon

Source/Runtime/AIModule/Private/AIController.cpp, строка 1177 · function

```
FString AAIController::GetDebugIcon() const
```

AST · строки 1177–1185

```
1179 Если (BrainComponent == NULL || BrainComponent->IsRunning() == false)
1181   Возвращает TEXT("/Engine/EngineResources/AICON-Red.AICON-Red")
1184 Возвращает TEXT("/Engine/EngineResources/AICON-Green.AICON-Green")
```

<a id="sym-1158398"></a>

## AAIController::OnGameplayTaskResourcesClaimed

Source/Runtime/AIModule/Private/AIController.cpp, строка 1187 · function

```
void AAIController::OnGameplayTaskResourcesClaimed(FGameplayResourceSet NewlyClaimed,FGameplayResourceSet FreshlyReleased)
```

AST · строки 1187–1201

```
1189 Если (BrainComponent)
1191   Объявляет — const uint8 LogicID = UGameplayTaskResource::GetResourceID<UAIResource_Logic>();
1192   Если (NewlyClaimed.HasID(LogicID))
1194     Вызывает BrainComponent->LockResource(EAIRequestPriority::Logic)
1196   Иначе
1196     Если (FreshlyReleased.HasID(LogicID))
1198       Вызывает BrainComponent->ClearResourceLock(EAIRequestPriority::Logic)
```

<a id="sym-1158399"></a>

## AAIController::SetPathFollowingComponent

Source/Runtime/AIModule/Private/AIController.cpp, строка 1203 · function

```
void AAIController::SetPathFollowingComponent(UPathFollowingComponent * NewPFComponent)
```

AST · строки 1203–1212

```
1205 Записывает в PathFollowingComponent значение NewPFComponent
1206 Ветка препроцессора — #if ENABLE_VISUAL_LOG
1207   Если (NewPFComponent)
1209     Вызывает REDIRECT_OBJECT_TO_VLOG(NewPFComponent, this)
```

<a id="sym-1158400"></a>

## AAIController::SetGenericTeamId

Source/Runtime/AIModule/Private/AIController.cpp, строка 1217 · function

```
void AAIController::SetGenericTeamId(const FGenericTeamId & NewTeamID)
```

AST · строки 1217–1224

```
1219 Если (TeamID != NewTeamID)
1221   Записывает в TeamID значение NewTeamID
```

<a id="sym-1158401"></a>

## FAISystem::FindClosestLocation

Source/Runtime/AIModule/Private/AIHelpers.cpp, строка 8 · function

```
FVector FAISystem::FindClosestLocation(const FVector & Origin,const TArray<FVector> & Locations)
```

AST · строки 8–24

```
10 Объявляет — FVector BestLocation = FAISystem::InvalidLocation;
11 Объявляет — FVector::FReal BestDistanceSq = TNumericLimits<FVector::FReal>::Max();
13 Перебор — for (const FVector& Candidate : Locations)
15   Объявляет — const FVector::FReal CurrentDistanceSq = FVector::DistSquared(Origin, Candidate);
16   Если (CurrentDistanceSq < BestDistanceSq)
18     Записывает в BestDistanceSq значение CurrentDistanceSq
19     Записывает в BestLocation значение Candidate
23 Возвращает BestLocation
```

<a id="sym-1158402"></a>

## FAISystem::CheckIsTargetInSightCone

Source/Runtime/AIModule/Private/AIHelpers.cpp, строка 57 · function

```
bool FAISystem::CheckIsTargetInSightCone(const FVector & StartLocation,const FVector & ConeDirectionNormal,float PeripheralVisionAngleCos,float ConeDirectionBackwardOffset,float NearClippingRadiusSq,float const FarClippingRadiusSq,const FVector & TargetLocation)
```

AST · строки 57–78

```
60 Объявляет — const FVector BaseLocation = FMath::IsNearlyZero(ConeDirectionBackwardOffset) ? StartLocation : StartLocation - ConeDirectionNormal * ConeDirectionBackwardOffset;
61 Объявляет — const FVector ActorToTarget = TargetLocation - BaseLocation;
62 Объявляет — const FVector::FReal DistToTargetSq = ActorToTarget.SizeSquared();
63 Если (DistToTargetSq <= FarClippingRadiusSq && DistToTargetSq >= NearClippingRadiusSq)
66   Если (DistToTargetSq < SMALL_NUMBER)
68     Возвращает true
72   Объявляет — const FVector DirectionToTargetNormal = ActorToTarget * FMath::InvSqrt(DistToTargetSq);
74   Возвращает FVector::DotProduct(DirectionToTargetNormal, ConeDirectionNormal) > PeripheralVisionAngleCos
77 Возвращает false
```

<a id="sym-1158403"></a>

## UE::AI::GetYawFromVector

Source/Runtime/AIModule/Private/AIHelpers.cpp, строка 84 · function

```
TOptional<float> UE::AI::GetYawFromVector(const FVector & Vector)
```

AST · строки 84–101

```
86 Объявляет — const FVector2D Vector2D(Vector);
87 Объявляет — const FVector::FReal SizeSquared = Vector2D.SizeSquared();
88 Если (SizeSquared <= SMALL_NUMBER)
90   Возвращает TOptional<float>()
93 Объявляет — const FVector2D ForwardVector(1., 0.);
94 Объявляет — const FVector2D NormVector2D = Vector2D * FMath::InvSqrt(SizeSquared);
95 Объявляет — const FVector::FReal DotVal = ForwardVector | NormVector2D;
96 Объявляет — const FVector::FReal ClampedDot = FMath::Clamp(DotVal, -1., 1.);
97 Объявляет — const FVector::FReal Direction = ForwardVector ^ NormVector2D;
98 Объявляет — const FVector::FReal Sign = Direction < 0. ? -1. : 1.;
99 Объявляет — const FVector::FReal Yaw = Sign * FMath::Acos(ClampedDot);
100 Возвращает static_cast<float>(Yaw)
```

<a id="sym-1158404"></a>

## UE::AI::GetYawFromRotator

Source/Runtime/AIModule/Private/AIHelpers.cpp, строка 103 · function

```
TOptional<float> UE::AI::GetYawFromRotator(const FRotator & Rotator)
```

AST с фрагментами · строки 103–108

```
105 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetYawFromVector(Rotator.Vector());
107 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1158405"></a>

## UE::AI::GetYawFromQuaternion

Source/Runtime/AIModule/Private/AIHelpers.cpp, строка 110 · function

```
TOptional<float> UE::AI::GetYawFromQuaternion(const FQuat & Quaternion)
```

AST с фрагментами · строки 110–115

```
112 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return GetYawFromVector(Quaternion.Vector());
114 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1158406"></a>

## UE::AI::GetActorClassDefaultComponents

Source/Runtime/AIModule/Private/AIHelpers.cpp, строка 117 · function

```
void UE::AI::GetActorClassDefaultComponents(const TSubclassOf<AActor> & ActorClass,TArray<UActorComponent * > & OutComponents,const TSubclassOf<UActorComponent> & InComponentClass)
```

AST · строки 117–125

```
119 Вызывает OutComponents.Reset()
120 Вызывает AActor::ForEachComponentOfActorClassDefault(ActorClass, InComponentClass, [&OutComponents](const UActorComponent* TemplateComponent) { OutComponents.Add(const_cast<UActorComponent*>(TemplateComponent)); return true; })
```

<a id="sym-1158407"></a>

## UE::AI::GetActorClassDefaultComponents::__anon6e3d5e0f0102

Source/Runtime/AIModule/Private/AIHelpers.cpp, строка 121 · function

```
UE::AI::GetActorClassDefaultComponents::__anon6e3d5e0f0102(const UActorComponent* TemplateComponent)
```

Лямбда AST · строки 121–124

```
120 Захват лямбды — [&OutComponents]
122 Вызывает OutComponents.Add(const_cast<UActorComponent*>(TemplateComponent))
123 Возвращает true
```

<a id="sym-1158408"></a>

## UAIResourceInterface::UAIResourceInterface

Source/Runtime/AIModule/Private/AIInterfaces.cpp, строка 7 · function

```
UAIResourceInterface::UAIResourceInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–10

```
8 Инициализирует — : Super(ObjectInitializer)
9 Пустое тело функции.
```

<a id="sym-1158409"></a>

## FGenericTeamId::NoTeam

Source/Runtime/AIModule/Private/AIInterfaces.cpp, строка 12 · prototype

```
const FGenericTeamId FGenericTeamId::NoTeam(FGenericTeamId::NoTeamId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1158410"></a>

## FGenericTeamId::GetTeamIdentifier

Source/Runtime/AIModule/Private/AIInterfaces.cpp, строка 14 · function

```
FGenericTeamId FGenericTeamId::GetTeamIdentifier(const AActor * TeamMember)
```

AST · строки 14–23

```
16 Объявляет — const IGenericTeamAgentInterface* TeamAgent = Cast<const IGenericTeamAgentInterface>(TeamMember);
17 Если (TeamAgent)
19   Возвращает TeamAgent->GetGenericTeamId()
22 Возвращает FGenericTeamId::NoTeam
```

<a id="sym-1158411"></a>

## __anon3d8754a00111::DefaultTeamAttitudeSolver

Source/Runtime/AIModule/Private/AIInterfaces.cpp, строка 30 · function

```
ETeamAttitude::Type __anon3d8754a00111::DefaultTeamAttitudeSolver(FGenericTeamId A,FGenericTeamId B)
```

AST · строки 30–33

```
32 Возвращает A != B ? ETeamAttitude::Hostile : ETeamAttitude::Friendly
```

<a id="sym-1158412"></a>

## FGenericTeamId::GetAttitude

Source/Runtime/AIModule/Private/AIInterfaces.cpp, строка 38 · function

```
ETeamAttitude::Type FGenericTeamId::GetAttitude(const AActor * A,const AActor * B)
```

AST · строки 38–43

```
40 Объявляет — const IGenericTeamAgentInterface* TeamAgentA = Cast<const IGenericTeamAgentInterface>(A);
42 Возвращает TeamAgentA == NULL || B == NULL ? ETeamAttitude::Neutral : TeamAgentA->GetTeamAttitudeTowards(*B)
```

<a id="sym-1158413"></a>

## FGenericTeamId::SetAttitudeSolver

Source/Runtime/AIModule/Private/AIInterfaces.cpp, строка 45 · function

```
void FGenericTeamId::SetAttitudeSolver(const FGenericTeamId::FAttitudeSolverFunction & Solver)
```

Выполняет присваивание AttitudeSolverImpl из Solver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 45–48

```
47 Записывает в AttitudeSolverImpl значение Solver
```

<a id="sym-1158414"></a>

## FGenericTeamId::ResetAttitudeSolver

Source/Runtime/AIModule/Private/AIInterfaces.cpp, строка 50 · function

```
void FGenericTeamId::ResetAttitudeSolver()
```

AST · строки 50–53

```
52 Записывает в AttitudeSolverImpl значение &DefaultTeamAttitudeSolver
```

<a id="sym-1158415"></a>

## UGenericTeamAgentInterface::UGenericTeamAgentInterface

Source/Runtime/AIModule/Private/AIInterfaces.cpp, строка 58 · function

```
UGenericTeamAgentInterface::UGenericTeamAgentInterface(const FObjectInitializer & ObjectInitializer)
```

AST · строки 58–61

```
59 Инициализирует — : Super(ObjectInitializer)
60 Пустое тело функции.
```

<a id="sym-1158416"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AIModule/Private/AIModule.cpp, строка 34 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAIModule,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1158417"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AIModule/Private/AIModule.cpp, строка 35 · prototype

```
DEFINE_LOG_CATEGORY(LogManagerInstanceTracker)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1158418"></a>

## FAIModule::StartupModule

Source/Runtime/AIModule/Private/AIModule.cpp, строка 40 · prototype

```
void FAIModule::StartupModule()
```

Комментарий исходника

```
Begin IModuleInterface
```

<a id="sym-1158419"></a>

## FAIModule::ShutdownModule

Source/Runtime/AIModule/Private/AIModule.cpp, строка 41 · prototype

```
void FAIModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-1159.md#sym-1158423)

<a id="sym-1158420"></a>

## FAIModule::CreateAISystemInstance

Source/Runtime/AIModule/Private/AIModule.cpp, строка 43 · prototype

```
UAISystemBase * FAIModule::CreateAISystemInstance(UWorld * World)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158424)

<a id="sym-1158421"></a>

## FAIModule::GetAIAssetCategoryBit

Source/Runtime/AIModule/Private/AIModule.cpp, строка 46 · function

```
EAssetTypeCategories::Type FAIModule::GetAIAssetCategoryBit() const
```

AST · строки 46–46

```
46 Возвращает AIAssetCategoryBit
```

<a id="sym-1158422"></a>

## IMPLEMENT_MODULE

Source/Runtime/AIModule/Private/AIModule.cpp, строка 55 · function

```
IMPLEMENT_MODULE(FAIModule,AIModule)
```

Границы Ctags · строки 55–88

```
59 Вызывает FModuleManager::LoadModulePtr< IModuleInterface >("NavigationSystem")
60 Ветка препроцессора — #if WITH_EDITOR
61   Вызывает FModuleManager::LoadModulePtr< IModuleInterface >("AITestSuite")
63   Если (GIsEditor)
66     Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
69     Записывает в AIAssetCategoryBit значение AssetTools.RegisterAdvancedAssetCategory(FName("Artificial Intelligence"), LOCTEXT("AIAssetCategory", "Artificial Intelligence"))
73 Ветка препроцессора — #if WITH_EDITOR && ENABLE_VISUAL_LOG
74   Вызывает FVisualLogger::Get().RegisterExtension(*EVisLogTags::TAG_EQS, &VisualLoggerExtension)
77 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
78   Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
79   Вызывает GameplayDebuggerModule.RegisterCategory("AI", IGameplayDebugger::FOnGetCategory::CreateStatic(&FGameplayDebuggerCategory_AI::MakeInstance), EGameplayDebuggerCategoryState::EnabledInGameAndSimulate, 1)
80   Вызывает GameplayDebuggerModule.RegisterCategory("BehaviorTree", IGameplayDebugger::FOnGetCategory::CreateStatic(&FGameplayDebuggerCategory_BehaviorTree::MakeInstance), EGameplayDebuggerCategoryState::EnabledInGame, 2)
81   Вызывает GameplayDebuggerModule.RegisterCategory("EQS", IGameplayDebugger::FOnGetCategory::CreateStatic(&FGameplayDebuggerCategory_EQS::MakeInstance))
82   Вызывает GameplayDebuggerModule.RegisterCategory("Navmesh", IGameplayDebugger::FOnGetCategory::CreateStatic(&FGameplayDebuggerCategory_Navmesh::MakeInstance), EGameplayDebuggerCategoryState::Disabled, 0)
83   Вызывает GameplayDebuggerModule.RegisterCategory("Perception", IGameplayDebugger::FOnGetCategory::CreateStatic(&FGameplayDebuggerCategory_Perception::MakeInstance))
84   Вызывает GameplayDebuggerModule.RegisterCategory("PerceptionSystem", IGameplayDebugger::FOnGetCategory::CreateStatic(&FGameplayDebuggerCategory_PerceptionSystem::MakeInstance))
85   Вызывает GameplayDebuggerModule.RegisterCategory("NavGrid", IGameplayDebugger::FOnGetCategory::CreateStatic(&FGameplayDebuggerCategory_NavLocalGrid::MakeInstance), EGameplayDebuggerCategoryState::Hidden)
86   Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
```

<a id="sym-1158423"></a>

## FAIModule::ShutdownModule

Source/Runtime/AIModule/Private/AIModule.cpp, строка 90 · function

```
void FAIModule::ShutdownModule()
```

AST · строки 90–111

```
94 Ветка препроцессора — #if WITH_EDITOR && ENABLE_VISUAL_LOG
95   Вызывает FVisualLogger::Get().UnregisterExtension(*EVisLogTags::TAG_EQS, &VisualLoggerExtension)
98 Ветка препроцессора — #if WITH_GAMEPLAY_DEBUGGER
99   Если (IGameplayDebugger::IsAvailable())
101     Объявляет — IGameplayDebugger& GameplayDebuggerModule = IGameplayDebugger::Get();
102     Вызывает GameplayDebuggerModule.UnregisterCategory("AI")
103     Вызывает GameplayDebuggerModule.UnregisterCategory("BehaviorTree")
104     Вызывает GameplayDebuggerModule.UnregisterCategory("EQS")
105     Вызывает GameplayDebuggerModule.UnregisterCategory("Navmesh")
106     Вызывает GameplayDebuggerModule.UnregisterCategory("Perception")
107     Вызывает GameplayDebuggerModule.UnregisterCategory("NavGrid")
108     Вызывает GameplayDebuggerModule.NotifyCategoriesChanged()
```

<a id="sym-1158424"></a>

## FAIModule::CreateAISystemInstance

Source/Runtime/AIModule/Private/AIModule.cpp, строка 113 · function

```
UAISystemBase * FAIModule::CreateAISystemInstance(UWorld * World)
```

AST · строки 113–141

```
115 Вызывает UE_LOGF(LogAIModule, Verbose, "Creating AISystem for world %ls", *GetNameSafe(World))
117 Объявляет — FSoftClassPath AISystemClassName = UAISystemBase::GetAISystemClassName();
119 Если (World)
121   Объявляет — AWorldSettings* WorldSettings = World->GetWorldSettings();
122   Если (WorldSettings)
124     Записывает в AISystemClassName значение WorldSettings->GetAISystemClassName()
128 Объявляет — UAISystemBase* AISystemInstance = nullptr;
129 Если (AISystemClassName.IsValid())
131   Объявляет — TSubclassOf<UAISystemBase> AISystemClass = LoadClass<UAISystemBase>(nullptr, *AISystemClassName.ToString(), nullptr, LOAD_None, nullptr);
133   Записывает в AISystemInstance значение AISystemClass ? NewObject<UAISystemBase>(World, AISystemClass) : nullptr
134   Если (AISystemInstance == nullptr)
136     Вызывает UE_LOGF(LogAIModule, Error, "Failed to create AISystem instance of class %ls!", *AISystemClassName.ToString())
140 Возвращает AISystemInstance
```

<a id="sym-1158425"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AIModule/Private/AIModuleLog.h, строка 24 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAINavigation,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1158426"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AIModule/Private/AIModuleLog.h, строка 25 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogCrowdFollowing,Warning,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1158427"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/AIModule/Private/AIModuleLog.h, строка 26 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAIModuleGameplayDebugger,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1158428"></a>

## UAIResource_Movement::GenerateDebugDescription

Source/Runtime/AIModule/Private/AIResources.cpp, строка 7 · function

```
FString UAIResource_Movement::GenerateDebugDescription() const
```

Возвращает результат TEXT с аргументами "Move". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7–10

```
9 Возвращает TEXT("Move")
```

<a id="sym-1158429"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/AIModule/Private/AISubsystem.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAISub,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1158430"></a>

## UAISubsystem::UAISubsystem

Source/Runtime/AIModule/Private/AISubsystem.cpp, строка 12 · function

```
UAISubsystem::UAISubsystem(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–39

```
13 Инициализирует — : Super(ObjectInitializer)
15 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
17   Записывает в AISystem значение Cast<UAISystem>(GetOuter())
21   Если (AISystem == nullptr)
23     Записывает в AISystem значение UAISystem::GetCurrentSafe(GetWorld())
26   Вызывает UE_CLOGF(AISystem == nullptr, LogAISub, Error, "%ls is an invalid outer for UAISubsystem instance %ls" , *GetName(), *GetNameSafe(GetOuter()))
28   Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
29     Если (AISystem == nullptr && GetOuter() && (IsRunningCommandlet() || (GIsEditor && GetWorld() && GetWorld()->WorldType == EWorldType::Editor)))
35       Вызывает GetOuter()->MarkPackageDirty()
```

<a id="sym-1158431"></a>

## UAISubsystem::GetWorld

Source/Runtime/AIModule/Private/AISubsystem.cpp, строка 41 · function

```
UWorld * UAISubsystem::GetWorld() const
```

Возвращает результат GetWorldFast без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает GetWorldFast()
```

<a id="sym-1158432"></a>

## UAISubsystem::BeginDestroy

Source/Runtime/AIModule/Private/AISubsystem.cpp, строка 46 · function

```
void UAISubsystem::BeginDestroy()
```

AST · строки 46–52

```
48 Вызывает Super::BeginDestroy()
51 Вызывает SetTickableTickType(ETickableTickType::Never)
```

<a id="sym-1158433"></a>

## UAISubsystem::GetTickableTickType

Source/Runtime/AIModule/Private/AISubsystem.cpp, строка 54 · function

```
ETickableTickType UAISubsystem::GetTickableTickType() const
```

AST · строки 54–59

```
56 Возвращает (HasAnyFlags(RF_ClassDefaultObject) || AISystem == nullptr) ? ETickableTickType::Never : ETickableTickType::Always
```

<a id="sym-1158434"></a>

## UAISubsystem::GetStatId

Source/Runtime/AIModule/Private/AISubsystem.cpp, строка 61 · function

```
TStatId UAISubsystem::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами UAISubsystem, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(UAISubsystem, STATGROUP_Tickables)
```

<a id="sym-1158435"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/AISystem.cpp, строка 19 · prototype

```
DEFINE_STAT(STAT_AI_Overall)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1158436"></a>

## UAISystem::UAISystem

Source/Runtime/AIModule/Private/AISystem.cpp, строка 23 · function

```
UAISystem::UAISystem(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–45

```
24 Инициализирует — : Super(ObjectInitializer)
27 Записывает в AcceptanceRadius значение 5.f
28 Записывает в bFinishMoveOnGoalOverlap значение true
29 Записывает в bAcceptPartialPaths значение true
30 Записывает в bAllowStrafing значение false
31 Записывает в DefaultSightCollisionChannel значение ECC_Visibility
33 Если (HasAnyFlags(RF_ClassDefaultObject))
36   Если (FParse::Param(FCommandLine::Get(), TEXT("FixedSeed")) == false)
41     Объявляет — const int32 Seed = ((int32)(FDateTime::Now().GetTicks() % (int64)MAX_int32));
42     Вызывает RandomStream.Initialize(Seed)
```

<a id="sym-1158437"></a>

## UAISystem::BeginDestroy

Source/Runtime/AIModule/Private/AISystem.cpp, строка 47 · function

```
void UAISystem::BeginDestroy()
```

AST · строки 47–51

```
49 Вызывает CleanupWorld(true, true)
50 Вызывает Super::BeginDestroy()
```

<a id="sym-1158438"></a>

## UAISystem::PostInitProperties

Source/Runtime/AIModule/Private/AISystem.cpp, строка 53 · function

```
void UAISystem::PostInitProperties()
```

AST · строки 53–95

```
55 Вызывает Super::PostInitProperties()
57 Если (HasAnyFlags(RF_ClassDefaultObject) == false)
59   Объявляет — UWorld* WorldOuter = GetOuterWorld();
61   Записывает в BehaviorTreeManager значение NewObject<UBehaviorTreeManager>(this)
62   Вызывает ensure(BehaviorTreeManager != nullptr)
63   Записывает в NavLocalGrids значение NewObject<UNavLocalGridManager>(this)
64   Вызывает ensure(NavLocalGrids != nullptr)
66   Объявляет — TSubclassOf<UAIHotSpotManager> HotSpotManagerClass = HotSpotManagerClassName.IsValid() ? LoadClass<UAIHotSpotManager>(NULL, *HotSpotManagerClassName.ToString(), NULL, LOAD_None, NULL) : nullptr;
67   Если (HotSpotManagerClass)
69     Записывает в HotSpotManager значение NewObject<UAIHotSpotManager>(this, HotSpotManagerClass, TEXT("HotSpotManager"))
72   Объявляет — TSubclassOf<UAIPerceptionSystem> PerceptionSystemClass = PerceptionSystemClassName.IsValid() ? LoadClass<UAIPerceptionSystem>(NULL, *PerceptionSystemClassName.ToString(), NULL, LOAD_None, NULL) : nullptr;
73   Если (PerceptionSystemClass)
75     Записывает в PerceptionSystem значение NewObject<UAIPerceptionSystem>(this, PerceptionSystemClass, TEXT("PerceptionSystem"))
78   Объявляет — TSubclassOf<UEnvQueryManager> EnvQueryManagerClass = EnvQueryManagerClassName.IsValid() ? LoadClass<UEnvQueryManager>(NULL, *EnvQueryManagerClassName.ToString(), NULL, LOAD_None, NULL) : UEnvQueryManager::StaticClass();
79   Если (EnvQueryManagerClass)
81     Записывает в EnvironmentQueryManager значение NewObject<UEnvQueryManager>(this, EnvQueryManagerClass, TEXT("EnvironmentQueryManager"))
83   Вызывает ensure(EnvironmentQueryManager != nullptr)
85   Если (WorldOuter)
87     Объявляет — const FOnActorSpawned::FDelegate ActorSpawnedDelegate = FOnActorSpawned::FDelegate::CreateUObject(this, &UAISystem::OnActorSpawned);
88     Записывает в ActorSpawnedDelegateHandle значение WorldOuter->AddOnActorSpawnedHandler(ActorSpawnedDelegate)
91   Записывает в PawnBeginPlayDelegateHandle значение APawn::OnPawnBeginPlay.AddUObject(this, &UAISystem::OnPawnBeginPlay)
93   Вызывает ConditionalLoadDebuggerPlugin()
```

<a id="sym-1158439"></a>

## UAISystem::StartPlay

Source/Runtime/AIModule/Private/AISystem.cpp, строка 97 · function

```
void UAISystem::StartPlay()
```

AST · строки 97–105

```
99 Вызывает Super::StartPlay()
101 Если (PerceptionSystem)
103   Вызывает PerceptionSystem->StartPlay()
```

<a id="sym-1158440"></a>

## UAISystem::OnActorSpawned

Source/Runtime/AIModule/Private/AISystem.cpp, строка 107 · function

```
void UAISystem::OnActorSpawned(AActor * SpawnedActor)
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-1158441"></a>

## UAISystem::OnPawnBeginPlay

Source/Runtime/AIModule/Private/AISystem.cpp, строка 111 · function

```
void UAISystem::OnPawnBeginPlay(APawn * Pawn)
```

AST · строки 111–127

```
113 Вызывает check(Pawn)
115 Если (PerceptionSystem == nullptr || PerceptionSystem->bHandlePawnNotification == false)
117   Завершает вызов без значения
120 Объявляет — const UWorld* const PawnWorld = Pawn->GetWorld();
121 Вызывает check(PawnWorld)
123 Если (PawnWorld == GetWorld())
125   Вызывает PerceptionSystem->OnNewPawn(*Pawn)
```

<a id="sym-1158442"></a>

## UAISystem::InitializeActorsForPlay

Source/Runtime/AIModule/Private/AISystem.cpp, строка 129 · function

```
void UAISystem::InitializeActorsForPlay(bool bTimeGotReset)
```

AST · строки 129–132

```
130 Пустое тело функции.
```

<a id="sym-1158443"></a>

## UAISystem::WorldOriginLocationChanged

Source/Runtime/AIModule/Private/AISystem.cpp, строка 134 · function

```
void UAISystem::WorldOriginLocationChanged(FIntVector OldOriginLocation,FIntVector NewOriginLocation)
```

AST · строки 134–137

```
135 Пустое тело функции.
```

<a id="sym-1158444"></a>

## UAISystem::CleanupWorld

Source/Runtime/AIModule/Private/AISystem.cpp, строка 139 · function

```
void UAISystem::CleanupWorld(bool bSessionEnded,bool bCleanupResources,UWorld * NewWorld)
```

Передаёт управление CleanupWorld с аргументами bSessionEnded, bCleanupResources. Сам вызов записан как отдельная инструкция.

AST · строки 139–142

```
141 Вызывает CleanupWorld(bSessionEnded, bCleanupResources)
```

<a id="sym-1158445"></a>

## UAISystem::CleanupWorld

Source/Runtime/AIModule/Private/AISystem.cpp, строка 144 · function

```
void UAISystem::CleanupWorld(bool bSessionEnded,bool bCleanupResources)
```

AST · строки 144–163

```
146 Вызывает Super::CleanupWorld(bSessionEnded, bCleanupResources)
148 Если (bCleanupResources)
150   Если (EnvironmentQueryManager)
152     Вызывает EnvironmentQueryManager->OnWorldCleanup()
153     Записывает в EnvironmentQueryManager значение nullptr
157 Объявляет — const UWorld* const WorldOuter = GetOuterWorld();
158 Если (WorldOuter)
160   Вызывает WorldOuter->RemoveOnActorSpawnedHandler(ActorSpawnedDelegateHandle)
162 Вызывает APawn::OnPawnBeginPlay.Remove(PawnBeginPlayDelegateHandle)
```

<a id="sym-1158446"></a>

## UAISystem::AIIgnorePlayers

Source/Runtime/AIModule/Private/AISystem.cpp, строка 165 · function

```
void UAISystem::AIIgnorePlayers()
```

Передаёт управление AAIController::ToggleAIIgnorePlayers без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает AAIController::ToggleAIIgnorePlayers()
```

<a id="sym-1158447"></a>

## UAISystem::AILoggingVerbose

Source/Runtime/AIModule/Private/AISystem.cpp, строка 170 · function

```
void UAISystem::AILoggingVerbose()
```

AST · строки 170–181

```
172 Объявляет — UWorld* OuterWorld = GetOuterWorld();
173 Если (OuterWorld && OuterWorld->GetGameInstance())
175   Объявляет — APlayerController* PC = OuterWorld->GetGameInstance()->GetFirstLocalPlayerController();
176   Если (PC)
178     Вызывает PC->ConsoleCommand(TEXT("log lognavigation verbose | log logpathfollowing verbose | log LogCharacter verbose | log LogBehaviorTree verbose"))
```

<a id="sym-1158448"></a>

## UAISystem::RunEQS

Source/Runtime/AIModule/Private/AISystem.cpp, строка 183 · function

```
void UAISystem::RunEQS(const FString & QueryName,UObject * Target)
```

AST · строки 183–213

```
185 Ветка препроцессора — #if !UE_BUILD_SHIPPING
186   Объявляет — UWorld* OuterWorld = GetOuterWorld();
187   Если (OuterWorld == NULL || OuterWorld->GetGameInstance() == NULL)
189     Завершает вызов без значения
192   Объявляет — APlayerController* MyPC = OuterWorld->GetGameInstance()->GetFirstLocalPlayerController();
193   Объявляет — UEnvQueryManager* EQS = GetEnvironmentQueryManager();
195   Если (Target && MyPC && EQS)
197     Объявляет — const UEnvQuery* QueryTemplate = EQS->FindQueryTemplate(QueryName);
199     Если (QueryTemplate)
201       Вызывает EQS->RunInstantQuery(FEnvQueryRequest(QueryTemplate, Target), EEnvQueryRunMode::AllMatching)
203     Иначе
205       Вызывает MyPC->ClientMessage(FString::Printf(TEXT("Unable to fing query template \'%s\'"), *QueryName))
208   Иначе
210     Вызывает MyPC->ClientMessage(TEXT("No debugging target"))
```

<a id="sym-1158449"></a>

## UAISystem::FBlackboardDataToComponentsIterator::FBlackboardDataToComponentsIterator

Source/Runtime/AIModule/Private/AISystem.cpp, строка 215 · function

```
UAISystem::FBlackboardDataToComponentsIterator::FBlackboardDataToComponentsIterator(FBlackboardDataToComponentsMap & InBlackboardDataToComponentsMap,UBlackboardData * BlackboardAsset)
```

Границы Ctags · строки 215–236

```
220 Объявляет — int32 NumBlackboardAssets = 0;
221 Цикл — for (UBlackboardData* BlackboardAssetIt = BlackboardAsset; BlackboardAssetIt; BlackboardAssetIt = BlackboardAssetIt->Parent)
223   Операция — ++NumBlackboardAssets
225 Вызывает IteratorKeysForReference.Reserve(NumBlackboardAssets)
227 Цикл с условием — while (BlackboardAsset)
231   Объявляет — TWeakObjectPtr<UBlackboardData>& WeakBlackboardAssetRef = IteratorKeysForReference.Add_GetRef(BlackboardAsset);
232   Вызывает Iterators.Add(InBlackboardDataToComponentsMap.CreateConstKeyIterator(WeakBlackboardAssetRef))
233   Записывает в BlackboardAsset значение BlackboardAsset->Parent
235 Вызывает TryMoveIteratorToParentBlackboard()
```

<a id="sym-1158450"></a>

## UAISystem::RegisterBlackboardComponent

Source/Runtime/AIModule/Private/AISystem.cpp, строка 238 · function

```
void UAISystem::RegisterBlackboardComponent(UBlackboardData & BlackboardData,UBlackboardComponent & BlackboardComp)
```

AST · строки 238–248

```
241 Вызывает ensure(BlackboardDataToComponentsMap.FindPair(&BlackboardData, &BlackboardComp) == nullptr)
243 Вызывает BlackboardDataToComponentsMap.Add(&BlackboardData, &BlackboardComp)
244 Если (BlackboardData.Parent)
246   Вызывает RegisterBlackboardComponent(*BlackboardData.Parent, BlackboardComp)
```

<a id="sym-1158451"></a>

## UAISystem::UnregisterBlackboardComponent

Source/Runtime/AIModule/Private/AISystem.cpp, строка 250 · function

```
void UAISystem::UnregisterBlackboardComponent(UBlackboardData & BlackboardData,UBlackboardComponent & BlackboardComp)
```

AST · строки 250–265

```
255 Вызывает ensure(BlackboardDataToComponentsMap.FindPair(&BlackboardData, &BlackboardComp) != nullptr)
257 Если (BlackboardData.Parent)
259   Вызывает UnregisterBlackboardComponent(*BlackboardData.Parent, BlackboardComp)
261 Вызывает BlackboardDataToComponentsMap.RemoveSingle(&BlackboardData, &BlackboardComp)
264 Вызывает check(BlackboardDataToComponentsMap.FindPair(&BlackboardData, &BlackboardComp) == nullptr)
```

<a id="sym-1158452"></a>

## UAISystem::CreateBlackboardDataToComponentsIterator

Source/Runtime/AIModule/Private/AISystem.cpp, строка 267 · function

```
UAISystem::FBlackboardDataToComponentsIterator UAISystem::CreateBlackboardDataToComponentsIterator(UBlackboardData & BlackboardAsset)
```

Возвращает результат UAISystem::FBlackboardDataToComponentsIterator с аргументами BlackboardDataToComponentsMap, &BlackboardAsset. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 267–270

```
269 Возвращает UAISystem::FBlackboardDataToComponentsIterator(BlackboardDataToComponentsMap, &BlackboardAsset)
```

<a id="sym-1158453"></a>

## UAISystem::ConditionalLoadDebuggerPlugin

Source/Runtime/AIModule/Private/AISystem.cpp, строка 272 · function

```
void UAISystem::ConditionalLoadDebuggerPlugin()
```

AST · строки 272–280

```
274 Ветка препроцессора — #if defined(ENABLED_GAMEPLAY_DEBUGGER) && ENABLED_GAMEPLAY_DEBUGGER
275   Если (bEnableDebuggerPlugin)
277     Вызывает LoadDebuggerPlugin()
```

<a id="sym-1158454"></a>

## UAISystem::LoadDebuggerPlugin

Source/Runtime/AIModule/Private/AISystem.cpp, строка 282 · function

```
void UAISystem::LoadDebuggerPlugin()
```

AST · строки 282–285

```
284 Вызывает FModuleManager::LoadModulePtr< IModuleInterface >("GameplayDebugger")
```

<a id="sym-1158455"></a>

## FAISystemExec::FAISystemExec

Source/Runtime/AIModule/Private/AISystemExec.cpp, строка 11 · function

```
FAISystemExec::FAISystemExec()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1158456"></a>

## FAISystemExec::Exec_Dev

Source/Runtime/AIModule/Private/AISystemExec.cpp, строка 17 · prototype

```
bool FAISystemExec::Exec_Dev(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

[Разбор связанной реализации](symbols-1159.md#sym-1158457)

Комментарий исходника

```
Begin FExec Interface
```

<a id="sym-1158457"></a>

## FAISystemExec::Exec_Dev

Source/Runtime/AIModule/Private/AISystemExec.cpp, строка 23 · function

```
bool FAISystemExec::Exec_Dev(UWorld * Inworld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 23–56

```
25 Если (Inworld == NULL)
27   Возвращает false
30 Объявляет — UAISystem* AISys = UAISystem::GetCurrent(*Inworld);
31 Объявляет — bool bHandled = false;
33 Если (AISys != NULL)
35   Если (FParse::Command(&Cmd, TEXT("AIIgnorePlayers")))
37     Вызывает AISys->AIIgnorePlayers()
38     Записывает в bHandled значение true
40   Иначе
40     Если (FParse::Command(&Cmd, TEXT("AILoggingVerbose")))
42       Вызывает AISys->AILoggingVerbose()
43       Записывает в bHandled значение true
45     Иначе
45       Если (FParse::Command(&Cmd, TEXT("DumpBTUsageStats")))
47         Если (AISys->GetBehaviorTreeManager())
49           Вызывает AISys->GetBehaviorTreeManager()->DumpUsageStats()
50           Записывает в bHandled значение true
55 Возвращает bHandled
```

<a id="sym-1158458"></a>

## FAIResourceLock::FAIResourceLock

Source/Runtime/AIModule/Private/AITypes.cpp, строка 17 · function

```
FAIResourceLock::FAIResourceLock()
```

AST · строки 17–21

```
19 Записывает в Locks значение 0
20 Записывает в bUseResourceLockCount значение false
```

<a id="sym-1158459"></a>

## FAIResourceLock::SetLock

Source/Runtime/AIModule/Private/AITypes.cpp, строка 23 · function

```
void FAIResourceLock::SetLock(EAIRequestPriority::Type LockPriority)
```

AST · строки 23–32

```
25 Если (bUseResourceLockCount)
27   Объявляет — const uint8 ResourceLockCountIndex = static_cast<uint8>(LockPriority);
28   Обновляет ResourceLockCount[ResourceLockCountIndex] операцией += с 1
31 Обновляет Locks операцией |= с (1 << LockPriority)
```

<a id="sym-1158460"></a>

## FAIResourceLock::ClearLock

Source/Runtime/AIModule/Private/AITypes.cpp, строка 34 · function

```
void FAIResourceLock::ClearLock(EAIRequestPriority::Type LockPriority)
```

AST · строки 34–52

```
36 Если (bUseResourceLockCount)
38   Объявляет — const uint8 ResourceLockCountIndex = static_cast<uint8>(LockPriority);
40   Вызывает ensure(ResourceLockCount[ResourceLockCountIndex] > 0)
41   Обновляет ResourceLockCount[ResourceLockCountIndex] операцией -= с 1
43   Если (ResourceLockCount[ResourceLockCountIndex] == 0)
45     Обновляет Locks операцией &= с ~(1 << LockPriority)
48 Иначе
50   Обновляет Locks операцией &= с ~(1 << LockPriority)
```

<a id="sym-1158461"></a>

## FAIResourceLock::SetUseResourceLockCount

Source/Runtime/AIModule/Private/AITypes.cpp, строка 54 · function

```
void FAIResourceLock::SetUseResourceLockCount(bool inUseResourceLockCount)
```

AST · строки 54–59

```
56 Записывает в bUseResourceLockCount значение inUseResourceLockCount
57 Вызывает ForceClearAllLocks()
```

<a id="sym-1158462"></a>

## FAIResourceLock::ForceClearAllLocks

Source/Runtime/AIModule/Private/AITypes.cpp, строка 61 · function

```
void FAIResourceLock::ForceClearAllLocks()
```

AST · строки 61–70

```
63 Вызывает FMemory::Memzero(Locks)
65 Вызывает ResourceLockCount.Reset()
66 Если (bUseResourceLockCount)
68   Вызывает ResourceLockCount.AddZeroed(sizeof(FAIResourceLock::FLockFlags) * 8)
```

<a id="sym-1158463"></a>

## FAIResourceLock::GetLockPriorityName

Source/Runtime/AIModule/Private/AITypes.cpp, строка 72 · function

```
FString FAIResourceLock::GetLockPriorityName() const
```

AST · строки 72–87

```
74 Объявляет — const static UEnum* SourceEnum = StaticEnum<EAIRequestPriority::Type>();
76 Объявляет — FString LockNames;
78 Цикл — for (int32 LockLevel = 0; LockLevel < int32(EAIRequestPriority::MAX); ++LockLevel)
80   Если (IsLocked() && IsLockedBy(EAIRequestPriority::Type(LockLevel)))
82     Обновляет LockNames операцией += с FString::Printf(TEXT("%s, "), *SourceEnum->GetNameStringByValue(LockLevel))
86 Возвращает LockNames
```

<a id="sym-1158464"></a>

## FAIResources::RegisterResource

Source/Runtime/AIModule/Private/AITypes.cpp, строка 104 · function

```
void FAIResources::RegisterResource(const FAIResourceID & Resource)
```

AST · строки 104–111

```
106 Если (FAIResourceID::GetSize() > static_cast<uint32>(FAIResources::ResourceIDs.Num()))
108   Вызывает ResourceIDs.AddZeroed(FAIResourceID::GetSize() - FAIResources::ResourceIDs.Num())
110 Записывает в ResourceIDs[Resource.Index] значение Resource
```

<a id="sym-1158465"></a>

## FAIResources::GetResource

Source/Runtime/AIModule/Private/AITypes.cpp, строка 113 · function

```
const FAIResourceID & FAIResources::GetResource(int32 ResourceIndex)
```

Границы Ctags · строки 113–116

```
115 Возвращает ResourceIDs.IsValidIndex(ResourceIndex) ? ResourceIDs[ResourceIndex] : InvalidResource
```

<a id="sym-1158466"></a>

## FAIResources::GetResourcesCount

Source/Runtime/AIModule/Private/AITypes.cpp, строка 118 · function

```
int32 FAIResources::GetResourcesCount()
```

Возвращает результат ResourceIDs.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–121

```
120 Возвращает ResourceIDs.Num()
```

<a id="sym-1158467"></a>

## FAIResources::GetSetDescription

Source/Runtime/AIModule/Private/AITypes.cpp, строка 123 · function

```
FString FAIResources::GetSetDescription(FAIResourcesSet ResourceSet)
```

AST · строки 123–142

```
125 Если (ResourceSet.IsEmpty() == false)
127   Объявляет — FString Description;
129   Цикл — for (uint8 Index = 0; Index < uint8(ResourceIDs.Num()); ++Index)
131     Если (ResourceSet.ContainsResourceIndex(Index))
133       Обновляет Description операцией += с ResourceIDs[Index].Name.ToString()
134       Обновляет Description операцией += с TEXT(", ")
138   Возвращает Description
141 Возвращает TEXT("(empty)")
```

<a id="sym-1158468"></a>

## FAIResourceSetup::FAIResourceSetup

Source/Runtime/AIModule/Private/AITypes.cpp, строка 147 · function

```
FAIResourceSetup::FAIResourceSetup()
```

AST · строки 147–152

```
149 Вызывает FAIResources::RegisterResource(FAIResources::Movement)
150 Вызывает FAIResources::RegisterResource(FAIResources::Logic)
151 Вызывает FAIResources::RegisterResource(FAIResources::Perception)
```

<a id="sym-1158469"></a>

## FAIRequestID::InvalidRequest

Source/Runtime/AIModule/Private/AITypes.cpp, строка 158 · prototype

```
const FAIRequestID FAIRequestID::InvalidRequest(FAIRequestID::InvalidRequestID)
```

Комментарий исходника

```
----------------------------------------------------------------------//
FAIRequestID
----------------------------------------------------------------------//
```

<a id="sym-1158470"></a>

## FAIRequestID::AnyRequest

Source/Runtime/AIModule/Private/AITypes.cpp, строка 159 · prototype

```
const FAIRequestID FAIRequestID::AnyRequest(FAIRequestID::AnyRequestID)
```

Реализация для этой записи пока не установлена.

<a id="sym-1158471"></a>

## FAIRequestID::CurrentRequest

Source/Runtime/AIModule/Private/AITypes.cpp, строка 161 · prototype

```
const FAIRequestID FAIRequestID::CurrentRequest(FAIRequestID::AnyRequestID)
```

Комментарий исходника

```
same as AnyRequest on purpose. Just a readability thing
```

<a id="sym-1158472"></a>

## FAIMoveRequest::FAIMoveRequest

Source/Runtime/AIModule/Private/AITypes.cpp, строка 167 · function

```
FAIMoveRequest::FAIMoveRequest()
```

AST · строки 167–175

```
167 Инициализирует — : GoalActor(nullptr), GoalLocation(FAISystem::InvalidLocation), FilterClass(nullptr), bInitialized(false), bMoveToActor(false), bUsePathfinding(true), bAllowPartialPath(true), bRequireNavigableEndLocation(true), bApplyCostLimitFromHeuristic(false), bProjectGoalOnNavigation(true), bStartFromPreviousPath(false), bReachTestIncludesAgentRadius(true), bReachTestIncludesGoalRadius(true), bCanStrafe(false), AcceptanceRadius(UPathFollowingComponent::DefaultAcceptanceRadius), CostLimitFactor(FLT_MAX), MinimumCostLimit(0.f), UserFlags(0)
174 Пустое тело функции.
```

<a id="sym-1158473"></a>

## FAIMoveRequest::FAIMoveRequest

Source/Runtime/AIModule/Private/AITypes.cpp, строка 177 · function

```
FAIMoveRequest::FAIMoveRequest(const AActor * InGoalActor)
```

AST · строки 177–185

```
177 Инициализирует — : GoalActor(const_cast<AActor*>(InGoalActor)), GoalLocation(FAISystem::InvalidLocation), FilterClass(nullptr), bInitialized(true), bMoveToActor(true), bUsePathfinding(true), bAllowPartialPath(true), bRequireNavigableEndLocation(true), bApplyCostLimitFromHeuristic(false), bProjectGoalOnNavigation(true), bStartFromPreviousPath(false), bReachTestIncludesAgentRadius(true), bReachTestIncludesGoalRadius(true), bCanStrafe(false), AcceptanceRadius(UPathFollowingComponent::DefaultAcceptanceRadius), CostLimitFactor(FLT_MAX), MinimumCostLimit(0.f), UserFlags(0)
184 Пустое тело функции.
```

<a id="sym-1158474"></a>

## FAIMoveRequest::FAIMoveRequest

Source/Runtime/AIModule/Private/AITypes.cpp, строка 187 · function

```
FAIMoveRequest::FAIMoveRequest(const FVector & InGoalLocation)
```

AST · строки 187–195

```
187 Инициализирует — : GoalActor(nullptr), GoalLocation(InGoalLocation), FilterClass(nullptr), bInitialized(true), bMoveToActor(false), bUsePathfinding(true), bAllowPartialPath(true), bRequireNavigableEndLocation(true), bApplyCostLimitFromHeuristic(false), bProjectGoalOnNavigation(true), bStartFromPreviousPath(false), bReachTestIncludesAgentRadius(true), bReachTestIncludesGoalRadius(true), bCanStrafe(false), AcceptanceRadius(UPathFollowingComponent::DefaultAcceptanceRadius), CostLimitFactor(FLT_MAX), MinimumCostLimit(0.f), UserFlags(0)
194 Пустое тело функции.
```

<a id="sym-1158475"></a>

## FAIMoveRequest::SetGoalActor

Source/Runtime/AIModule/Private/AITypes.cpp, строка 197 · function

```
void FAIMoveRequest::SetGoalActor(const AActor * InGoalActor)
```

AST · строки 197–205

```
199 Если (!bInitialized)
201   Записывает в GoalActor значение (AActor*)InGoalActor
202   Записывает в bMoveToActor значение true
203   Записывает в bInitialized значение true
```

<a id="sym-1158476"></a>

## FAIMoveRequest::SetGoalLocation

Source/Runtime/AIModule/Private/AITypes.cpp, строка 207 · function

```
void FAIMoveRequest::SetGoalLocation(const FVector & InGoalLocation)
```

AST · строки 207–214

```
209 Если (!bInitialized)
211   Записывает в GoalLocation значение InGoalLocation
212   Записывает в bInitialized значение true
```

<a id="sym-1158477"></a>

## FAIMoveRequest::GetDestination

Source/Runtime/AIModule/Private/AITypes.cpp, строка 216 · function

```
FVector FAIMoveRequest::GetDestination() const
```

AST · строки 216–219

```
218 Возвращает bMoveToActor ? (GoalActor.IsValid() ? GoalActor->GetActorLocation() : FAISystem::InvalidLocation) : GoalLocation
```

<a id="sym-1158478"></a>

## FAIMoveRequest::UpdateGoalLocation

Source/Runtime/AIModule/Private/AITypes.cpp, строка 221 · function

```
bool FAIMoveRequest::UpdateGoalLocation(const FVector & NewLocation) const
```

AST · строки 221–230

```
223 Если (!bMoveToActor)
225   Записывает в GoalLocation значение NewLocation
226   Возвращает true
229 Возвращает false
```

<a id="sym-1158479"></a>

## FAIMoveRequest::ToString

Source/Runtime/AIModule/Private/AITypes.cpp, строка 232 · function

```
FString FAIMoveRequest::ToString() const
```

AST · строки 232–241

```
234 Возвращает FString::Printf(TEXT("%s(%s) Mode(%s) Filter(%s) AcceptanceRadius(%.1f%s) StartsFromPreviousPath(%s))"), bMoveToActor ? TEXT("Actor") : TEXT("Location"), bMoveToActor ? *GetNameSafe(GoalActor.Get()) : *GoalLocation.ToString(), bUsePathfinding ? (bAllowPartialPath ? TEXT("partial path") : TEXT("complete path")) : TEXT("direct"), *GetNameSafe(FilterClass), AcceptanceRadius, bReachTestIncludesAgentRadius || (bMoveToActor && bReachTestIncludesGoalRadius) ? TEXT(" + overlap") : TEXT(""), bStartFromPreviousPath ? TEXT("Yes") : TEXT("No") )
```

<a id="sym-1158480"></a>

## UBTAuxiliaryNode::UBTAuxiliaryNode

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 10 · function

```
UBTAuxiliaryNode::UBTAuxiliaryNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–17

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в bNotifyBecomeRelevant значение false
13 Записывает в bNotifyCeaseRelevant значение false
14 Записывает в bNotifyTick значение false
15 Записывает в bTickIntervals значение false
16 Записывает в ChildIndex значение BTSpecialChild::OwnedByComposite
```

<a id="sym-1158481"></a>

## UBTAuxiliaryNode::WrappedOnBecomeRelevant

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 19 · function

```
void UBTAuxiliaryNode::WrappedOnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 19–30

```
21 Если (bNotifyBecomeRelevant)
23   Объявляет — const UBTNode* NodeOb = HasInstance() ? GetNodeInstance(OwnerComp, NodeMemory) : this;
24   Если (NodeOb)
26     Вызывает UE_VLOG(&OwnerComp, LogBehaviorTree, Verbose, TEXT("OnBecomeRelevant: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(NodeOb))
27     Вызывает ((UBTAuxiliaryNode*)NodeOb)->OnBecomeRelevant(OwnerComp, NodeMemory)
```

<a id="sym-1158482"></a>

## UBTAuxiliaryNode::WrappedOnCeaseRelevant

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 32 · function

```
void UBTAuxiliaryNode::WrappedOnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 32–43

```
34 Если (bNotifyCeaseRelevant)
36   Объявляет — const UBTNode* NodeOb = HasInstance() ? GetNodeInstance(OwnerComp, NodeMemory) : this;
37   Если (NodeOb)
39     Вызывает UE_VLOG(&OwnerComp, LogBehaviorTree, Verbose, TEXT("OnCeaseRelevant: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(NodeOb))
40     Вызывает ((UBTAuxiliaryNode*)NodeOb)->OnCeaseRelevant(OwnerComp, NodeMemory)
```

<a id="sym-1158483"></a>

## UBTAuxiliaryNode::WrappedTickNode

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 45 · function

```
bool UBTAuxiliaryNode::WrappedTickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds,float & NextNeededDeltaTime) const
```

AST · строки 45–93

```
47 Если (bNotifyTick || HasInstance())
49   Объявляет — const UBTAuxiliaryNode* NodeOb = HasInstance() ? static_cast<UBTAuxiliaryNode*>(GetNodeInstance(OwnerComp, NodeMemory)) : this;
51   Вызывает ensure(NodeOb)
53   Если (NodeOb != nullptr && NodeOb->bNotifyTick)
55     Объявляет — float UseDeltaTime = DeltaSeconds;
57     Если (NodeOb->bTickIntervals)
59       Объявляет — FBTAuxiliaryMemory* AuxMemory = GetSpecialNodeMemory<FBTAuxiliaryMemory>(NodeMemory);
60       Обновляет AuxMemory->NextTickRemainingTime операцией -= с DeltaSeconds
61       Обновляет AuxMemory->AccumulatedDeltaTime операцией += с DeltaSeconds
63       Объявляет — const bool bTick = AuxMemory->NextTickRemainingTime <= 0.0f;
64       Если (bTick)
66         Записывает в UseDeltaTime значение AuxMemory->AccumulatedDeltaTime
67         Записывает в AuxMemory->AccumulatedDeltaTime значение 0.0f
69         Записывает в AuxMemory->NextTickRemainingTime значение 0.0f
71         Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Ticking aux node: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(this))
72         Вызывает const_cast<UBTAuxiliaryNode*>(NodeOb)->TickNode(OwnerComp, NodeMemory, UseDeltaTime)
75       Если (AuxMemory->NextTickRemainingTime < NextNeededDeltaTime)
77         Записывает в NextNeededDeltaTime значение AuxMemory->NextTickRemainingTime
79       Возвращает bTick
81     Иначе
83       Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Ticking aux node: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(this))
85       Вызывает const_cast<UBTAuxiliaryNode*>(NodeOb)->TickNode(OwnerComp, NodeMemory, UseDeltaTime)
86       Записывает в NextNeededDeltaTime значение 0.0f
87       Возвращает true
92 Возвращает false
```

<a id="sym-1158484"></a>

## UBTAuxiliaryNode::SetNextTickTime

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 95 · function

```
void UBTAuxiliaryNode::SetNextTickTime(uint8 * NodeMemory,float RemainingTime) const
```

AST · строки 95–102

```
97 Если (bTickIntervals)
99   Объявляет — FBTAuxiliaryMemory* AuxMemory = GetSpecialNodeMemory<FBTAuxiliaryMemory>(NodeMemory);
100   Записывает в AuxMemory->NextTickRemainingTime значение RemainingTime
```

<a id="sym-1158485"></a>

## UBTAuxiliaryNode::GetNextTickRemainingTime

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 104 · function

```
float UBTAuxiliaryNode::GetNextTickRemainingTime(uint8 * NodeMemory) const
```

AST · строки 104–113

```
106 Если (bTickIntervals)
108   Объявляет — FBTAuxiliaryMemory* AuxMemory = GetSpecialNodeMemory<FBTAuxiliaryMemory>(NodeMemory);
109   Возвращает FMath::Max(0.0f, AuxMemory->NextTickRemainingTime)
112 Возвращает 0.0f
```

<a id="sym-1158486"></a>

## UBTAuxiliaryNode::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 115 · function

```
void UBTAuxiliaryNode::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 115–124

```
117 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
119 Если (Verbosity == EBTDescriptionVerbosity::Detailed && bTickIntervals)
121   Объявляет — FBTAuxiliaryMemory* AuxMemory = GetSpecialNodeMemory<FBTAuxiliaryMemory>(NodeMemory);
122   Вызывает Values.Add(FString::Printf(TEXT("next tick: %ss"), *FString::SanitizeFloat(AuxMemory->NextTickRemainingTime)))
```

<a id="sym-1158487"></a>

## UBTAuxiliaryNode::OnBecomeRelevant

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 126 · function

```
void UBTAuxiliaryNode::OnBecomeRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 126–129

```
127 Пустое тело функции.
```

<a id="sym-1158488"></a>

## UBTAuxiliaryNode::OnCeaseRelevant

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 131 · function

```
void UBTAuxiliaryNode::OnCeaseRelevant(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 131–134

```
132 Пустое тело функции.
```

<a id="sym-1158489"></a>

## UBTAuxiliaryNode::TickNode

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 136 · function

```
void UBTAuxiliaryNode::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 136–139

```
137 Пустое тело функции.
```

<a id="sym-1158490"></a>

## UBTAuxiliaryNode::GetSpecialMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 141 · function

```
uint16 UBTAuxiliaryNode::GetSpecialMemorySize() const
```

AST · строки 141–144

```
143 Возвращает bTickIntervals ? sizeof(FBTAuxiliaryMemory) : Super::GetSpecialMemorySize()
```

<a id="sym-1158491"></a>

## UBTAuxiliaryNode::InitializeParentLink

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 146 · function

```
void UBTAuxiliaryNode::InitializeParentLink(uint8 MyChildIndex)
```

Выполняет присваивание ChildIndex из MyChildIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в ChildIndex значение MyChildIndex
```

<a id="sym-1158492"></a>

## UBTAuxiliaryNode::GetMyNode

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 151 · function

```
const UBTNode * UBTAuxiliaryNode::GetMyNode() const
```

AST · строки 151–154

```
153 Возвращает (ChildIndex == BTSpecialChild::OwnedByComposite) ? GetParentNode() : (GetParentNode() ? GetParentNode()->GetChildNode(ChildIndex) : nullptr)
```

<a id="sym-1158493"></a>

## UBTAuxiliaryNode::GetNextNeededDeltaTime

Source/Runtime/AIModule/Private/BehaviorTree/BTAuxiliaryNode.cpp, строка 156 · function

```
float UBTAuxiliaryNode::GetNextNeededDeltaTime(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 156–176

```
158 Если (bNotifyTick || HasInstance())
160   Объявляет — const UBTAuxiliaryNode* NodeOb = HasInstance() ? static_cast<UBTAuxiliaryNode*>(GetNodeInstance(OwnerComp, NodeMemory)) : this;
162   Если (NodeOb != nullptr && NodeOb->bNotifyTick)
164     Если (bTickIntervals)
166       Объявляет — FBTAuxiliaryMemory* AuxMemory = GetSpecialNodeMemory<FBTAuxiliaryMemory>(NodeMemory);
167       Возвращает AuxMemory->NextTickRemainingTime
169     Иначе
171       Возвращает 0.0f
175 Возвращает FLT_MAX
```

<a id="sym-1158494"></a>

## UBTCompositeNode::UBTCompositeNode

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 12 · function

```
UBTCompositeNode::UBTCompositeNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–22

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в NodeName значение "UnknownComposite"
15 Записывает в bApplyDecoratorScope значение false
16 Записывает в bUseChildExecutionNotify значение false
17 Записывает в bUseNodeActivationNotify значение false
18 Записывает в bUseNodeDeactivationNotify значение false
19 Записывает в bUseDecoratorsActivationCheck значение false
20 Записывает в bUseDecoratorsDeactivationCheck значение false
21 Записывает в bUseDecoratorsFailedActivationCheck значение false
```

<a id="sym-1158495"></a>

## UBTCompositeNode::~UBTCompositeNode

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 25 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS UBTCompositeNode::~UBTCompositeNode()
```

AST · строки 25–27

```
26 Пустое тело функции.
```

<a id="sym-1158496"></a>

## UBTCompositeNode::InitializeComposite

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 30 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UBTCompositeNode::InitializeComposite(uint16 InLastExecutionIndex)
```

Выполняет присваивание LastExecutionIndex из InLastExecutionIndex. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в LastExecutionIndex значение InLastExecutionIndex
```

<a id="sym-1158497"></a>

## UBTCompositeNode::FindChildToExecute

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 35 · function

```
int32 UBTCompositeNode::FindChildToExecute(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & LastResult) const
```

AST · строки 35–68

```
37 Объявляет — FBTCompositeMemory* NodeMemory = GetNodeMemory<FBTCompositeMemory>(SearchData);
38 Объявляет — int32 RetIdx = BTSpecialChild::ReturnToParent;
40 Если (Children.Num())
42   Объявляет — int32 ChildIdx = GetNextChild(SearchData, NodeMemory->CurrentChild, LastResult);
43   Цикл с условием — while (Children.IsValidIndex(ChildIdx) && !SearchData.bPostponeSearch)
46     Если (DoDecoratorsAllowExecution(SearchData.OwnerComp, SearchData.OwnerComp.ActiveInstanceIdx, ChildIdx))
48       Вызывает OnChildActivation(SearchData, ChildIdx)
49       Записывает в RetIdx значение ChildIdx
50       Выходит из ближайшего цикла или switch — break;
52     Иначе
54       Записывает в LastResult значение EBTNodeResult::Failed
56       Объявляет — const bool bCanNotify = !bUseDecoratorsFailedActivationCheck || CanNotifyDecoratorsOnFailedActivation(SearchData, ChildIdx, LastResult);
57       Если (bCanNotify)
59         Вызывает NotifyDecoratorsOnFailedActivation(SearchData, ChildIdx, LastResult)
63     Записывает в ChildIdx значение GetNextChild(SearchData, ChildIdx, LastResult)
67 Возвращает RetIdx
```

<a id="sym-1158498"></a>

## UBTCompositeNode::GetChildIndex

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 70 · function

```
int32 UBTCompositeNode::GetChildIndex(FBehaviorTreeSearchData & SearchData,const UBTNode & ChildNode) const
```

AST · строки 70–79

```
72 Если (ChildNode.GetParentNode() != this)
74   Объявляет — FBTCompositeMemory* NodeMemory = GetNodeMemory<FBTCompositeMemory>(SearchData);
75   Возвращает NodeMemory->CurrentChild
78 Возвращает GetChildIndex(ChildNode)
```

<a id="sym-1158499"></a>

## UBTCompositeNode::GetChildIndex

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 81 · function

```
int32 UBTCompositeNode::GetChildIndex(const UBTNode & ChildNode) const
```

AST · строки 81–93

```
83 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++)
85   Если (Children[ChildIndex].ChildComposite == &ChildNode || Children[ChildIndex].ChildTask == &ChildNode)
88     Возвращает ChildIndex
92 Возвращает BTSpecialChild::ReturnToParent
```

<a id="sym-1158500"></a>

## UBTCompositeNode::OnChildActivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 95 · function

```
void UBTCompositeNode::OnChildActivation(FBehaviorTreeSearchData & SearchData,const UBTNode & ChildNode) const
```

AST · строки 95–98

```
97 Вызывает OnChildActivation(SearchData, GetChildIndex(SearchData, ChildNode))
```

<a id="sym-1158501"></a>

## UBTCompositeNode::OnChildActivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 100 · function

```
void UBTCompositeNode::OnChildActivation(FBehaviorTreeSearchData & SearchData,int32 ChildIndex) const
```

AST · строки 100–124

```
102 Объявляет — const FBTCompositeChild& ChildInfo = Children[ChildIndex];
103 Объявляет — FBTCompositeMemory* NodeMemory = GetNodeMemory<FBTCompositeMemory>(SearchData);
107 Объявляет — const bool bCanNotify = !bUseDecoratorsActivationCheck || CanNotifyDecoratorsOnActivation(SearchData, ChildIndex);
108 Если (bCanNotify)
110   Вызывает NotifyDecoratorsOnActivation(SearchData, ChildIndex)
117 Если (ChildInfo.ChildComposite)
119   Вызывает ChildInfo.ChildComposite->OnNodeActivation(SearchData)
123 Записывает в NodeMemory->CurrentChild значение IntCastChecked<int8>(ChildIndex)
```

<a id="sym-1158502"></a>

## UBTCompositeNode::OnChildDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 126 · function

```
void UBTCompositeNode::OnChildDeactivation(FBehaviorTreeSearchData & SearchData,const UBTNode & ChildNode,EBTNodeResult::Type & NodeResult,const bool bRequestedFromValidInstance) const
```

AST · строки 126–129

```
128 Вызывает OnChildDeactivation(SearchData, GetChildIndex(SearchData, ChildNode), NodeResult, bRequestedFromValidInstance)
```

<a id="sym-1158503"></a>

## UBTCompositeNode::OnChildDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 131 · function

```
void UBTCompositeNode::OnChildDeactivation(FBehaviorTreeSearchData & SearchData,int32 ChildIndex,EBTNodeResult::Type & NodeResult,const bool bRequestedFromValidInstance) const
```

AST · строки 131–156

```
133 Объявляет — const FBTCompositeChild& ChildInfo = Children[ChildIndex];
136 Если (ChildInfo.ChildTask)
138   Цикл — for (int32 ServiceIndex = 0; ServiceIndex < ChildInfo.ChildTask->Services.Num(); ServiceIndex++)
140     Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(ChildInfo.ChildTask->Services[ServiceIndex], SearchData.OwnerComp.GetActiveInstanceIdx(), EBTNodeUpdateMode::Remove))
144 Иначе
144   Если (ChildInfo.ChildComposite)
146     Вызывает ChildInfo.ChildComposite->OnNodeDeactivation(SearchData, NodeResult)
151 Объявляет — const bool bCanNotify = !bUseDecoratorsDeactivationCheck || CanNotifyDecoratorsOnDeactivation(SearchData, ChildIndex, NodeResult);
152 Если (bCanNotify)
154   Вызывает NotifyDecoratorsOnDeactivation(SearchData, ChildIndex, NodeResult, bRequestedFromValidInstance)
```

<a id="sym-1158504"></a>

## UBTCompositeNode::OnNodeActivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 158 · function

```
void UBTCompositeNode::OnNodeActivation(FBehaviorTreeSearchData & SearchData) const
```

AST · строки 158–175

```
160 Вызывает OnNodeRestart(SearchData)
162 Если (bUseNodeActivationNotify)
164   Вызывает NotifyNodeActivation(SearchData)
167 Цикл — for (int32 ServiceIndex = 0; ServiceIndex < Services.Num(); ServiceIndex++)
170   Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(Services[ServiceIndex], SearchData.OwnerComp.GetActiveInstanceIdx(), EBTNodeUpdateMode::Add))
173   Вызывает Services[ServiceIndex]->NotifyParentActivation(SearchData)
```

<a id="sym-1158505"></a>

## UBTCompositeNode::OnNodeDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 177 · function

```
void UBTCompositeNode::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult) const
```

AST · строки 177–218

```
179 Если (bUseNodeDeactivationNotify)
181   Вызывает NotifyNodeDeactivation(SearchData, NodeResult)
185 Цикл — for (int32 ServiceIndex = 0; ServiceIndex < Services.Num(); ServiceIndex++)
187   Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(Services[ServiceIndex], SearchData.OwnerComp.GetActiveInstanceIdx(), EBTNodeUpdateMode::Remove))
191 Если (bApplyDecoratorScope)
193   Объявляет — const uint16 InstanceIdx = SearchData.OwnerComp.GetActiveInstanceIdx();
194   Объявляет — const FBTNodeIndex FromIndex(InstanceIdx, GetExecutionIndex());
195   Объявляет — const FBTNodeIndex ToIndex(InstanceIdx, GetLastExecutionIndex());
197   Вызывает SearchData.OwnerComp.UnregisterAuxNodesInRange(FromIndex, ToIndex)
200   Цикл — for (int32 Idx = SearchData.PendingUpdates.Num() - 1; Idx >= 0; Idx--)
202     Объявляет — const FBehaviorTreeSearchUpdate& UpdateInfo = SearchData.PendingUpdates[Idx];
203     Если (UpdateInfo.Mode == EBTNodeUpdateMode::Add)
205       Объявляет — const uint16 UpdateNodeIdx = UpdateInfo.AuxNode ? UpdateInfo.AuxNode->GetExecutionIndex() : UpdateInfo.TaskNode->GetExecutionIndex();
206       Объявляет — const FBTNodeIndex UpdateIdx(UpdateInfo.InstanceIndex, UpdateNodeIdx);
208       Если (FromIndex.TakesPriorityOver(UpdateIdx) && UpdateIdx.TakesPriorityOver(ToIndex))
210         Вызывает UE_VLOG(SearchData.OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Search node update[canceled]: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(UpdateInfo.AuxNode ? (UBTNode*)UpdateInfo.AuxNode : (UBTNode*)UpdateInfo.TaskNode))
213         Вызывает SearchData.PendingUpdates.RemoveAt(Idx)
```

<a id="sym-1158506"></a>

## UBTCompositeNode::OnNodeRestart

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 220 · function

```
void UBTCompositeNode::OnNodeRestart(FBehaviorTreeSearchData & SearchData) const
```

AST · строки 220–225

```
222 Объявляет — FBTCompositeMemory* NodeMemory = GetNodeMemory<FBTCompositeMemory>(SearchData);
223 Записывает в NodeMemory->CurrentChild значение BTSpecialChild::NotInitialized
224 Записывает в NodeMemory->OverrideChild значение BTSpecialChild::NotInitialized
```

<a id="sym-1158507"></a>

## UBTCompositeNode::NotifyDecoratorsOnActivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 227 · function

```
void UBTCompositeNode::NotifyDecoratorsOnActivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx) const
```

AST · строки 227–250

```
229 Объявляет — const FBTCompositeChild& ChildInfo = Children[ChildIdx];
230 Цикл — for (int32 DecoratorIndex = 0; DecoratorIndex < ChildInfo.Decorators.Num(); DecoratorIndex++)
232   Объявляет — const UBTDecorator* DecoratorOb = ChildInfo.Decorators[DecoratorIndex];
233   Вызывает DecoratorOb->WrappedOnNodeActivation(SearchData)
235   Выбор ветви — switch (DecoratorOb->GetFlowAbortMode())
237     Ветка EBTFlowAbortMode::LowerPriority
238       Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(DecoratorOb, SearchData.OwnerComp.GetActiveInstanceIdx(), EBTNodeUpdateMode::Remove))
239       Выходит из ближайшего цикла или switch — break;
241     Ветка EBTFlowAbortMode::Self
242     Ветка EBTFlowAbortMode::Both
243       Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(DecoratorOb, SearchData.OwnerComp.GetActiveInstanceIdx(), EBTNodeUpdateMode::Add))
244       Выходит из ближайшего цикла или switch — break;
246     Ветка default
247       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1158508"></a>

## UBTCompositeNode::NotifyDecoratorsOnDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 252 · function

```
void UBTCompositeNode::NotifyDecoratorsOnDeactivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx,EBTNodeResult::Type & NodeResult,const bool bRequestedFromValidInstance) const
```

AST · строки 252–295

```
254 Объявляет — const FBTCompositeChild& ChildInfo = Children[ChildIdx];
255 Если (NodeResult == EBTNodeResult::Aborted)
260   Цикл — for (int32 DecoratorIndex = 0; DecoratorIndex < ChildInfo.Decorators.Num(); DecoratorIndex++)
262     Объявляет — const UBTDecorator* DecoratorOb = ChildInfo.Decorators[DecoratorIndex];
263     Вызывает DecoratorOb->WrappedOnNodeDeactivation(SearchData, NodeResult)
266 Иначе
269   Цикл — for (int32 DecoratorIndex = 0; DecoratorIndex < ChildInfo.Decorators.Num(); DecoratorIndex++)
271     Объявляет — const UBTDecorator* DecoratorOb = ChildInfo.Decorators[DecoratorIndex];
272     Вызывает DecoratorOb->WrappedOnNodeProcessed(SearchData, NodeResult)
273     Вызывает DecoratorOb->WrappedOnNodeDeactivation(SearchData, NodeResult)
275     Если (!bRequestedFromValidInstance)
277       Вызывает UE_VLOG(SearchData.OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Removing decorator(%s) as request is not in active instance"), *UBehaviorTreeTypes::DescribeNodeHelper(this))
278       Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(DecoratorOb, SearchData.OwnerComp.GetActiveInstanceIdx(), EBTNodeUpdateMode::Remove))
281     Иначе
281       Если (DecoratorOb->GetFlowAbortMode() == EBTFlowAbortMode::Self)
283         Вызывает UE_VLOG(SearchData.OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Removing out of scope decorator(%s) because of self abort type"), *UBehaviorTreeTypes::DescribeNodeHelper(this))
285         Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(DecoratorOb, SearchData.OwnerComp.GetActiveInstanceIdx(), EBTNodeUpdateMode::Remove))
287       Иначе
287         Если (DecoratorOb->GetFlowAbortMode() == EBTFlowAbortMode::LowerPriority)
289           Вызывает UE_VLOG(SearchData.OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Reactivating decorator(%s) because of lower priority abort type"), *UBehaviorTreeTypes::DescribeNodeHelper(this))
291           Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(DecoratorOb, SearchData.OwnerComp.GetActiveInstanceIdx(), EBTNodeUpdateMode::Add))
```

<a id="sym-1158509"></a>

## UBTCompositeNode::NotifyDecoratorsOnFailedActivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 297 · function

```
void UBTCompositeNode::NotifyDecoratorsOnFailedActivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx,EBTNodeResult::Type & NodeResult) const
```

AST · строки 297–315

```
299 Объявляет — const FBTCompositeChild& ChildInfo = Children[ChildIdx];
300 Объявляет — const uint16 ActiveInstanceIdx = SearchData.OwnerComp.GetActiveInstanceIdx();
302 Цикл — for (int32 DecoratorIndex = 0; DecoratorIndex < ChildInfo.Decorators.Num(); DecoratorIndex++)
304   Объявляет — const UBTDecorator* DecoratorOb = ChildInfo.Decorators[DecoratorIndex];
305   Вызывает DecoratorOb->WrappedOnNodeProcessed(SearchData, NodeResult)
307   Если (DecoratorOb->GetFlowAbortMode() == EBTFlowAbortMode::LowerPriority || DecoratorOb->GetFlowAbortMode() == EBTFlowAbortMode::Both)
310     Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(DecoratorOb, ActiveInstanceIdx, EBTNodeUpdateMode::Add))
314 Вызывает SearchData.OwnerComp.StoreDebuggerSearchStep(GetChildNode(ChildIdx), ActiveInstanceIdx, NodeResult)
```

<a id="sym-1158510"></a>

## UBTCompositeNode::NotifyChildExecution

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 317 · function

```
void UBTCompositeNode::NotifyChildExecution(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,int32 ChildIdx,EBTNodeResult::Type & NodeResult) const
```

AST · строки 317–319

```
318 Пустое тело функции.
```

<a id="sym-1158511"></a>

## UBTCompositeNode::NotifyNodeActivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 321 · function

```
void UBTCompositeNode::NotifyNodeActivation(FBehaviorTreeSearchData & SearchData) const
```

AST · строки 321–323

```
322 Пустое тело функции.
```

<a id="sym-1158512"></a>

## UBTCompositeNode::NotifyNodeDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 325 · function

```
void UBTCompositeNode::NotifyNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult) const
```

AST · строки 325–327

```
326 Пустое тело функции.
```

<a id="sym-1158513"></a>

## UBTCompositeNode::ConditionalNotifyChildExecution

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 329 · function

```
void UBTCompositeNode::ConditionalNotifyChildExecution(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,const UBTNode & ChildNode,EBTNodeResult::Type & NodeResult) const
```

AST · строки 329–342

```
331 Если (bUseChildExecutionNotify)
333   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++)
335     Если (Children[ChildIndex].ChildComposite == &ChildNode || Children[ChildIndex].ChildTask == &ChildNode)
337       Вызывает NotifyChildExecution(OwnerComp, NodeMemory, ChildIndex, NodeResult)
338       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1158514"></a>

## IsLogicOp

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 344 · function

```
bool IsLogicOp(const FBTDecoratorLogic & Info)
```

AST · строки 344–347

```
346 Возвращает (Info.Operation != EBTDecoratorLogic::Test) && (Info.Operation != EBTDecoratorLogic::Invalid)
```

<a id="sym-1158515"></a>

## DescribeLogicOp

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 349 · function

```
FString DescribeLogicOp(const TEnumAsByte<EBTDecoratorLogic::Type> & Op)
```

AST · строки 349–353

```
351 Объявляет — static FString LogicDesc[] = { TEXT("Invalid"), TEXT("Test"), TEXT("AND"), TEXT("OR"), TEXT("NOT") };
352 Возвращает LogicDesc[Op]
```

<a id="sym-1158516"></a>

## FOperationStackInfo::FOperationStackInfo

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 362 · function

```
FOperationStackInfo::FOperationStackInfo()
```

AST · строки 362–362

```
362 Пустое тело функции.
```

<a id="sym-1158517"></a>

## FOperationStackInfo::FOperationStackInfo

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 363 · function

```
FOperationStackInfo::FOperationStackInfo(const FBTDecoratorLogic & DecoratorOp)
```

AST · строки 363–364

```
363 Инициализирует — : NumLeft(DecoratorOp.Number), Op(DecoratorOp.Operation), bHasForcedResult(0)
364 Пустое тело функции.
```

<a id="sym-1158518"></a>

## UpdateOperationStack

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 367 · function

```
bool UpdateOperationStack(const UBehaviorTreeComponent & OwnerComp,FString & Indent,TArray<FOperationStackInfo> & Stack,bool bTestResult,int32 & FailedDecoratorIdx,int32 & NodeDecoratorIdx,bool & bShouldStoreNodeIndex)
```

AST · строки 367–430

```
371 Если (Stack.Num() == 0)
373   Возвращает bTestResult
376 Объявляет — FOperationStackInfo& CurrentOp = Stack.Last();
377 Операция — CurrentOp.NumLeft--
379 Если (CurrentOp.Op == EBTDecoratorLogic::And)
381   Если (!CurrentOp.bHasForcedResult && !bTestResult)
383     Записывает в CurrentOp.bHasForcedResult значение true
384     Записывает в CurrentOp.bForcedResult значение bTestResult
387 Иначе
387   Если (CurrentOp.Op == EBTDecoratorLogic::Or)
389     Если (!CurrentOp.bHasForcedResult && bTestResult)
391       Записывает в CurrentOp.bHasForcedResult значение true
392       Записывает в CurrentOp.bForcedResult значение bTestResult
395   Иначе
395     Если (CurrentOp.Op == EBTDecoratorLogic::Not)
397       Записывает в bTestResult значение !bTestResult
401 Если (Stack.Num() == 1)
404   Записывает в bShouldStoreNodeIndex значение true
407   Если (!bTestResult && FailedDecoratorIdx == INDEX_NONE)
409     Записывает в FailedDecoratorIdx значение NodeDecoratorIdx
413 Если (CurrentOp.bHasForcedResult)
415   Записывает в bTestResult значение CurrentOp.bForcedResult
418 Если (CurrentOp.NumLeft == 0)
420   Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("%s%s finished: %s"), *Indent, *DescribeLogicOp(CurrentOp.Op), bTestResult ? TEXT("allowed") : TEXT("forbidden"))
423   Вызывает Indent.LeftChopInline(2, EAllowShrinking::No)
425   Вызывает Stack.RemoveAt(Stack.Num() - 1)
426   Возвращает UpdateOperationStack(OwnerComp, Indent, Stack, bTestResult, FailedDecoratorIdx, NodeDecoratorIdx, bShouldStoreNodeIndex)
429 Возвращает bTestResult
```

<a id="sym-1158519"></a>

## UBTCompositeNode::DoDecoratorsAllowExecution

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 432 · function

```
bool UBTCompositeNode::DoDecoratorsAllowExecution(UBehaviorTreeComponent & OwnerComp,const int32 InstanceIdx,const int32 ChildIdx) const
```

AST · строки 432–540

```
434 Вызывает ensure(Children.IsValidIndex(ChildIdx))
435 Если (Children.IsValidIndex(ChildIdx) == false)
437   Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Error, TEXT("%s: DoDecoratorsAllowExecution called with ChildIdx = %d which is not a valid child index") , *UBehaviorTreeTypes::DescribeNodeHelper(this), ChildIdx)
439   Возвращает false
442 Объявляет — const FBTCompositeChild& ChildInfo = Children[ChildIdx];
443 Объявляет — bool bResult = true;
445 Если (ChildInfo.Decorators.Num() == 0)
447   Возвращает bResult
450 Объявляет — FBehaviorTreeInstance& MyInstance = OwnerComp.InstanceStack[InstanceIdx];
452 Объявляет — const uint16 InstanceIdxUint16 = IntCastChecked<uint16>(InstanceIdx);
454 Если (ChildInfo.DecoratorOps.Num() == 0)
457   Цикл — for (int32 DecoratorIndex = 0; DecoratorIndex < ChildInfo.Decorators.Num(); DecoratorIndex++)
459     Объявляет — const UBTDecorator* TestDecorator = ChildInfo.Decorators[DecoratorIndex];
460     Объявляет — const bool bIsAllowed = TestDecorator ? TestDecorator->WrappedCanExecute(OwnerComp, TestDecorator->GetNodeMemory<uint8>(MyInstance)) : false;
461     Вызывает OwnerComp.StoreDebuggerSearchStep(TestDecorator, InstanceIdxUint16, bIsAllowed)
463     Объявляет — const UBTNode* ChildNode = GetChildNode(ChildIdx);
465     Если (!bIsAllowed)
467       Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Child[%d] \"%s\" execution forbidden by %s"), ChildIdx, *UBehaviorTreeTypes::DescribeNodeHelper(ChildNode), *UBehaviorTreeTypes::DescribeNodeHelper(TestDecorator))
470       Записывает в bResult значение false
471       Выходит из ближайшего цикла или switch — break;
473     Иначе
475       Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Child[%d] \"%s\" execution allowed by %s"), ChildIdx, *UBehaviorTreeTypes::DescribeNodeHelper(ChildNode), *UBehaviorTreeTypes::DescribeNodeHelper(TestDecorator))
480 Иначе
483   Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Child[%d] execution test with logic operations"), ChildIdx)
485   Объявляет — TArray<FOperationStackInfo> OperationStack;
486   Объявляет — FString Indent;
493   Объявляет — int32 NodeDecoratorIdx = INDEX_NONE;
494   Объявляет — int32 FailedDecoratorIdx = INDEX_NONE;
495   Объявляет — bool bShouldStoreNodeIndex = true;
497   Цикл — for (int32 OperationIndex = 0; OperationIndex < ChildInfo.DecoratorOps.Num(); OperationIndex++)
499     Объявляет — const FBTDecoratorLogic& DecoratorOp = ChildInfo.DecoratorOps[OperationIndex];
500     Если (IsLogicOp(DecoratorOp))
502       Вызывает OperationStack.Add(FOperationStackInfo(DecoratorOp))
503       Обновляет Indent операцией += с TEXT("  ")
504       Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("%spushed %s:%d"), *Indent, *DescribeLogicOp(DecoratorOp.Operation), DecoratorOp.Number)
507     Иначе
507       Если (DecoratorOp.Operation == EBTDecoratorLogic::Test)
509         Объявляет — const bool bHasOverride = OperationStack.Num() ? OperationStack.Last().bHasForcedResult : false;
510         Объявляет — const bool bCurrentOverride = OperationStack.Num() ? OperationStack.Last().bForcedResult : false;
513         Если (bShouldStoreNodeIndex)
515           Записывает в bShouldStoreNodeIndex значение false
516           Записывает в NodeDecoratorIdx значение DecoratorOp.Number
519         Объявляет — UBTDecorator* TestDecorator = ChildInfo.Decorators[DecoratorOp.Number];
520         Объявляет — const bool bIsAllowed = bHasOverride ? bCurrentOverride : TestDecorator->WrappedCanExecute(OwnerComp, TestDecorator->GetNodeMemory<uint8>(MyInstance));
521         Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("%s%s %s: %s"), *Indent, bHasOverride ? TEXT("skipping") : TEXT("testing"), *UBehaviorTreeTypes::DescribeNodeHelper(TestDecorator), bIsAllowed ? TEXT("allowed") : TEXT("forbidden"))
526         Записывает в bResult значение UpdateOperationStack(OwnerComp, Indent, OperationStack, bIsAllowed, FailedDecoratorIdx, NodeDecoratorIdx, bShouldStoreNodeIndex)
527         Если (OperationStack.Num() == 0)
529           Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("finished execution test: %s"), bResult ? TEXT("allowed") : TEXT("forbidden"))
532           Вызывает OwnerComp.StoreDebuggerSearchStep(ChildInfo.Decorators[FMath::Max(0, FailedDecoratorIdx)], InstanceIdxUint16, bResult)
533           Выходит из ближайшего цикла или switch — break;
539 Возвращает bResult
```

<a id="sym-1158520"></a>

## UBTCompositeNode::GetMatchingChildIndex

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 542 · function

```
int32 UBTCompositeNode::GetMatchingChildIndex(int32 ActiveInstanceIdx,FBTNodeIndex & NodeIdx) const
```

AST · строки 542–572

```
544 Объявляет — const int32 OutsideRange = BTSpecialChild::ReturnToParent;
545 Объявляет — const int32 UnlimitedRange = Children.Num() - 1;
548 Если (ActiveInstanceIdx == NodeIdx.InstanceIndex)
551   Если (GetExecutionIndex() > NodeIdx.ExecutionIndex)
553     Возвращает OutsideRange
557   Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++)
559     Объявляет — const uint16 FirstIndexInBranch = GetChildExecutionIndex(ChildIndex, EBTChildIndex::FirstNode);
560     Если (FirstIndexInBranch > NodeIdx.ExecutionIndex)
562       Возвращает ChildIndex ? (ChildIndex - 1) : 0
566   Возвращает UnlimitedRange
571 Возвращает (ActiveInstanceIdx > NodeIdx.InstanceIndex) ? UnlimitedRange : OutsideRange
```

<a id="sym-1158521"></a>

## UBTCompositeNode::GetBranchExecutionIndex

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 574 · function

```
uint16 UBTCompositeNode::GetBranchExecutionIndex(uint16 NodeInBranchIdx) const
```

AST · строки 574–589

```
576 Объявляет — uint16 PrevBranchStartIdx = GetExecutionIndex();
577 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++)
579   Объявляет — const uint16 BranchStartIdx = GetChildExecutionIndex(ChildIndex, EBTChildIndex::FirstNode);
580   Если (BranchStartIdx > NodeInBranchIdx)
582     Выходит из ближайшего цикла или switch — break;
585   Записывает в PrevBranchStartIdx значение BranchStartIdx
588 Возвращает PrevBranchStartIdx
```

<a id="sym-1158522"></a>

## UBTCompositeNode::GetNextChild

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 591 · function

```
int32 UBTCompositeNode::GetNextChild(FBehaviorTreeSearchData & SearchData,int32 LastChildIdx,EBTNodeResult::Type LastResult) const
```

AST · строки 591–615

```
593 Объявляет — FBTCompositeMemory* NodeMemory = GetNodeMemory<FBTCompositeMemory>(SearchData);
594 Объявляет — int32 NextChildIndex = BTSpecialChild::ReturnToParent;
595 Объявляет — uint16 ActiveInstanceIdx = SearchData.OwnerComp.GetActiveInstanceIdx();
598 Если (LastChildIdx == BTSpecialChild::NotInitialized && SearchData.SearchStart.IsSet() && FBTNodeIndex(ActiveInstanceIdx, GetExecutionIndex()).TakesPriorityOver(SearchData.SearchStart))
601   Записывает в NextChildIndex значение GetMatchingChildIndex(ActiveInstanceIdx, SearchData.SearchStart)
603 Иначе
603   Если (NodeMemory->OverrideChild != BTSpecialChild::NotInitialized && !SearchData.OwnerComp.IsRestartPending())
605     Записывает в NextChildIndex значение NodeMemory->OverrideChild
606     Записывает в NodeMemory->OverrideChild значение BTSpecialChild::NotInitialized
609   Иначе
611     Записывает в NextChildIndex значение GetNextChildHandler(SearchData, LastChildIdx, LastResult)
614 Возвращает NextChildIndex
```

<a id="sym-1158523"></a>

## UBTCompositeNode::SetChildOverride

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 617 · function

```
void UBTCompositeNode::SetChildOverride(FBehaviorTreeSearchData & SearchData,int8 Index) const
```

AST · строки 617–624

```
619 Если (Children.IsValidIndex(Index) || Index == BTSpecialChild::ReturnToParent)
621   Объявляет — FBTCompositeMemory* MyMemory = GetNodeMemory<FBTCompositeMemory>(SearchData);
622   Записывает в MyMemory->OverrideChild значение Index
```

<a id="sym-1158524"></a>

## UBTCompositeNode::RequestDelayedExecution

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 626 · function

```
void UBTCompositeNode::RequestDelayedExecution(UBehaviorTreeComponent & OwnerComp,EBTNodeResult::Type LastResult) const
```

Передаёт управление OwnerComp.RequestExecution с аргументами LastResult. Сам вызов записан как отдельная инструкция.

AST · строки 626–629

```
628 Вызывает OwnerComp.RequestExecution(LastResult)
```

<a id="sym-1158525"></a>

## UBTCompositeNode::GetChildExecutionIndex

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 631 · function

```
uint16 UBTCompositeNode::GetChildExecutionIndex(int32 Index,EBTChildIndex ChildMode) const
```

AST · строки 631–654

```
633 Объявляет — const UBTNode* ChildNode = GetChildNode(Index);
634 Если (ChildNode)
636   Объявляет — int32 Offset = 0;
639   Если (ChildMode == EBTChildIndex::FirstNode)
641     Обновляет Offset операцией += с Children[Index].Decorators.Num()
644     Если (UBTTaskNode* ChildTask = Children[Index].ChildTask)
646       Обновляет Offset операцией += с ChildTask->Services.Num()
650   Возвращает IntCastChecked<uint16>(ChildNode->GetExecutionIndex() - Offset)
653 Возвращает (LastExecutionIndex + 1)
```

<a id="sym-1158526"></a>

## UBTCompositeNode::CanPushSubtree

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 656 · function

```
bool UBTCompositeNode::CanPushSubtree(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,int32 ChildIdx) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 656–659

```
658 Возвращает true
```

<a id="sym-1158527"></a>

## UBTCompositeNode::CanNotifyDecoratorsOnActivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 661 · function

```
bool UBTCompositeNode::CanNotifyDecoratorsOnActivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 661–664

```
663 Возвращает true
```

<a id="sym-1158528"></a>

## UBTCompositeNode::CanNotifyDecoratorsOnDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 666 · function

```
bool UBTCompositeNode::CanNotifyDecoratorsOnDeactivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx,EBTNodeResult::Type & NodeResult) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 666–669

```
668 Возвращает true
```

<a id="sym-1158529"></a>

## UBTCompositeNode::CanNotifyDecoratorsOnFailedActivation

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 671 · function

```
bool UBTCompositeNode::CanNotifyDecoratorsOnFailedActivation(FBehaviorTreeSearchData & SearchData,int32 ChildIdx,EBTNodeResult::Type & NodeResult) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 671–674

```
673 Возвращает true
```

<a id="sym-1158530"></a>

## UBTCompositeNode::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 676 · function

```
void UBTCompositeNode::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 676–686

```
678 Вызывает Super::DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, Values)
680 Если (Verbosity == EBTDescriptionVerbosity::Detailed)
682   Объявляет — FBTCompositeMemory* MyMemory = (FBTCompositeMemory*)NodeMemory;
683   Вызывает Values.Add(FString::Printf(TEXT("current child: %d"), MyMemory->CurrentChild))
684   Вызывает Values.Add(FString::Printf(TEXT("override child: %d"), MyMemory->OverrideChild))
```

<a id="sym-1158531"></a>

## UBTCompositeNode::CanAbortSelf

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 690 · function

```
bool UBTCompositeNode::CanAbortSelf() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 690–693

```
692 Возвращает true
```

<a id="sym-1158532"></a>

## UBTCompositeNode::CanAbortLowerPriority

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 695 · function

```
bool UBTCompositeNode::CanAbortLowerPriority() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 695–698

```
697 Возвращает true
```

<a id="sym-1158533"></a>

## UBTCompositeNode::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 702 · function

```
uint16 UBTCompositeNode::GetInstanceMemorySize() const
```

Возвращает результат sizeof с аргументами FBTCompositeMemory. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 702–705

```
704 Возвращает sizeof(FBTCompositeMemory)
```

<a id="sym-1158534"></a>

## UBTCompositeNode::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 707 · function

```
void UBTCompositeNode::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 707–710

```
709 Вызывает InitializeNodeMemory<FBTCompositeMemory>(NodeMemory, InitType)
```

<a id="sym-1158535"></a>

## UBTCompositeNode::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/BTCompositeNode.cpp, строка 712 · function

```
void UBTCompositeNode::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 712–715

```
714 Вызывает CleanupNodeMemory<FBTCompositeMemory>(NodeMemory, CleanupType)
```

<a id="sym-1158536"></a>

## UBTDecorator::UBTDecorator

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 10 · function

```
UBTDecorator::UBTDecorator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–22

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в FlowAbortMode значение EBTFlowAbortMode::None
13 Записывает в bAllowAbortNone значение true
14 Записывает в bAllowAbortLowerPri значение true
15 Записывает в bAllowAbortChildNodes значение true
16 Записывает в bNotifyActivation значение false
17 Записывает в bNotifyDeactivation значение false
18 Записывает в bNotifyProcessed значение false
20 Записывает в bShowInverseConditionDesc значение true
21 Записывает в bInverseCondition значение false
```

<a id="sym-1158537"></a>

## UBTDecorator::CalculateRawConditionValue

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 24 · function

```
bool UBTDecorator::CalculateRawConditionValue(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-1158538"></a>

## UBTDecorator::SetIsInversed

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 29 · function

```
void UBTDecorator::SetIsInversed(bool bShouldBeInversed)
```

Выполняет присваивание bInverseCondition из bShouldBeInversed. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 29–32

```
31 Записывает в bInverseCondition значение bShouldBeInversed
```

<a id="sym-1158539"></a>

## UBTDecorator::OnNodeActivation

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 34 · function

```
void UBTDecorator::OnNodeActivation(FBehaviorTreeSearchData & SearchData)
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-1158540"></a>

## UBTDecorator::OnNodeDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 38 · function

```
void UBTDecorator::OnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult)
```

AST · строки 38–40

```
39 Пустое тело функции.
```

<a id="sym-1158541"></a>

## UBTDecorator::OnNodeProcessed

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 42 · function

```
void UBTDecorator::OnNodeProcessed(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult)
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-1158542"></a>

## UBTDecorator::WrappedCanExecute

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 46 · function

```
bool UBTDecorator::WrappedCanExecute(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 46–50

```
48 Объявляет — const UBTDecorator* NodeOb = bCreateNodeInstance ? (const UBTDecorator*)GetNodeInstance(OwnerComp, NodeMemory) : this;
49 Возвращает NodeOb ? (IsInversed() != NodeOb->CalculateRawConditionValue(OwnerComp, NodeMemory)) : false
```

<a id="sym-1158543"></a>

## UBTDecorator::WrappedOnNodeActivation

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 52 · function

```
void UBTDecorator::WrappedOnNodeActivation(FBehaviorTreeSearchData & SearchData) const
```

AST · строки 52–62

```
54 Если (bNotifyActivation)
56   Объявляет — const UBTNode* NodeOb = bCreateNodeInstance ? GetNodeInstance(SearchData) : this;
57   Если (NodeOb)
59     Вызывает ((UBTDecorator*)NodeOb)->OnNodeActivation(SearchData)
```

<a id="sym-1158544"></a>

## UBTDecorator::WrappedOnNodeDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 64 · function

```
void UBTDecorator::WrappedOnNodeDeactivation(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type NodeResult) const
```

AST · строки 64–74

```
66 Если (bNotifyDeactivation)
68   Объявляет — const UBTNode* NodeOb = bCreateNodeInstance ? GetNodeInstance(SearchData) : this;
69   Если (NodeOb)
71     Вызывает ((UBTDecorator*)NodeOb)->OnNodeDeactivation(SearchData, NodeResult)
```

<a id="sym-1158545"></a>

## UBTDecorator::WrappedOnNodeProcessed

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 76 · function

```
void UBTDecorator::WrappedOnNodeProcessed(FBehaviorTreeSearchData & SearchData,EBTNodeResult::Type & NodeResult) const
```

AST · строки 76–86

```
78 Если (bNotifyProcessed)
80   Объявляет — const UBTNode* NodeOb = bCreateNodeInstance ? GetNodeInstance(SearchData) : this;
81   Если (NodeOb)
83     Вызывает ((UBTDecorator*)NodeOb)->OnNodeProcessed(SearchData, NodeResult)
```

<a id="sym-1158546"></a>

## UBTDecorator::ConditionalFlowAbort

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 88 · function

```
void UBTDecorator::ConditionalFlowAbort(UBehaviorTreeComponent & OwnerComp,EBTDecoratorAbortRequest RequestMode) const
```

AST · строки 88–120

```
90 Если (FlowAbortMode == EBTFlowAbortMode::None)
92   Завершает вызов без значения
95 Объявляет — const int32 InstanceIdx = OwnerComp.FindInstanceContainingNode(GetParentNode());
96 Если (InstanceIdx == INDEX_NONE)
98   Завершает вызов без значения
101 Объявляет — uint8* NodeMemory = OwnerComp.GetNodeMemory((UBTNode*)this, InstanceIdx);
103 Объявляет — const bool bPass = WrappedCanExecute(OwnerComp, NodeMemory);
104 Объявляет — const bool bAlwaysRequestWhenPassing = (RequestMode == EBTDecoratorAbortRequest::ConditionPassing);
106 Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("%s, ConditionalFlowAbort(%s) pass:%s"), *UBehaviorTreeTypes::DescribeNodeHelper(this), bAlwaysRequestWhenPassing ? TEXT("always when passing") : TEXT("on change"), *LexToString(bPass))
112 Если (!bPass)
114   Вызывает OwnerComp.RequestBranchDeactivation(*this)
116 Иначе
118   Вызывает OwnerComp.RequestBranchActivation(*this, bAlwaysRequestWhenPassing)
```

<a id="sym-1158547"></a>

## UBTDecorator::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 122 · function

```
FString UBTDecorator::GetStaticDescription() const
```

AST · строки 122–145

```
124 Объявляет — FString FlowAbortDesc;
125 Если (FlowAbortMode != EBTFlowAbortMode::None)
127   Записывает в FlowAbortDesc значение FString::Printf(TEXT("aborts %s"), *UBehaviorTreeTypes::DescribeFlowAbortMode(FlowAbortMode).ToLower())
130 Объявляет — FString InversedDesc;
131 Если (bShowInverseConditionDesc && IsInversed())
133   Записывает в InversedDesc значение TEXT("inversed")
136 Объявляет — FString AdditionalDesc;
137 Если (FlowAbortDesc.Len() || InversedDesc.Len())
139   Записывает в AdditionalDesc значение FString::Printf(TEXT("( %s%s%s )\n"), *FlowAbortDesc, (FlowAbortDesc.Len() > 0) && (InversedDesc.Len() > 0) ? TEXT(", ") : TEXT(""), *InversedDesc)
144 Возвращает FString::Printf(TEXT("%s%s"), *AdditionalDesc, *UBehaviorTreeTypes::GetShortTypeName(this))
```

<a id="sym-1158548"></a>

## UBTDecorator::IsFlowAbortModeValid

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 147 · function

```
bool UBTDecorator::IsFlowAbortModeValid() const
```

AST · строки 147–168

```
149 Ветка препроцессора — #if WITH_EDITOR
150   Если (GetParentNode() == NULL || (GetParentNode()->CanAbortLowerPriority() == false && GetParentNode()->CanAbortSelf() == false))
153     Возвращает (FlowAbortMode == EBTFlowAbortMode::None)
156   Если (GetParentNode()->CanAbortLowerPriority() == false)
158     Возвращает (FlowAbortMode == EBTFlowAbortMode::None || FlowAbortMode == EBTFlowAbortMode::Self)
161   Если (GetParentNode()->CanAbortSelf() == false)
163     Возвращает (FlowAbortMode == EBTFlowAbortMode::None || FlowAbortMode == EBTFlowAbortMode::LowerPriority)
167 Возвращает true
```

<a id="sym-1158549"></a>

## UBTDecorator::UpdateFlowAbortMode

Source/Runtime/AIModule/Private/BehaviorTree/BTDecorator.cpp, строка 170 · function

```
void UBTDecorator::UpdateFlowAbortMode()
```

AST · строки 170–203

```
172 Ветка препроцессора — #if WITH_EDITOR
173   Если (GetParentNode() == NULL)
175     Записывает в FlowAbortMode значение EBTFlowAbortMode::None
176     Завершает вызов без значения
179   Если (GetParentNode()->CanAbortLowerPriority() == false)
181     Если (FlowAbortMode == EBTFlowAbortMode::Both)
183       Записывает в FlowAbortMode значение GetParentNode()->CanAbortSelf() ? EBTFlowAbortMode::Self : EBTFlowAbortMode::None
185     Иначе
185       Если (FlowAbortMode == EBTFlowAbortMode::LowerPriority)
187         Записывает в FlowAbortMode значение EBTFlowAbortMode::None
191   Если (GetParentNode()->CanAbortSelf() == false)
193     Если (FlowAbortMode == EBTFlowAbortMode::Both)
195       Записывает в FlowAbortMode значение GetParentNode()->CanAbortLowerPriority() ? EBTFlowAbortMode::LowerPriority : EBTFlowAbortMode::None
197     Иначе
197       Если (FlowAbortMode == EBTFlowAbortMode::Self)
199         Записывает в FlowAbortMode значение EBTFlowAbortMode::None
```

<a id="sym-1158550"></a>

## FBTNodeBPImplementationHelper::CheckEventImplementationVersion

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 28 · function

```
int32 FBTNodeBPImplementationHelper::CheckEventImplementationVersion(FName GenericEventName,FName AIEventName,const UObject & Object,const UClass & StopAtClass)
```

AST · строки 28–34

```
30 Объявляет — const bool bGeneric = BlueprintNodeHelpers::HasBlueprintFunction(GenericEventName, Object, StopAtClass);
31 Объявляет — const bool bAI = BlueprintNodeHelpers::HasBlueprintFunction(AIEventName, Object, StopAtClass);
33 Возвращает (bGeneric ? Generic : NoImplementation) | (bAI ? AISpecific : NoImplementation)
```

<a id="sym-1158551"></a>

## UBTFunctionLibrary::GetOwnerComponent

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 41 · function

```
UBehaviorTreeComponent * UBTFunctionLibrary::GetOwnerComponent(UBTNode * NodeOwner)
```

AST · строки 41–49

```
43 Вызывает ensureAsRuntimeWarning((NodeOwner != nullptr) && (NodeOwner->GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint)))
45 Объявляет — UBehaviorTreeComponent* OwnerComp = NodeOwner ? Cast<UBehaviorTreeComponent>(NodeOwner->GetOuter()) : nullptr;
46 Вызывает ensureAsRuntimeWarning(OwnerComp != nullptr)
48 Возвращает OwnerComp
```

<a id="sym-1158552"></a>

## UBTFunctionLibrary::GetOwnersBlackboard

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 51 · function

```
UBlackboardComponent * UBTFunctionLibrary::GetOwnersBlackboard(UBTNode * NodeOwner)
```

AST · строки 51–59

```
53 Объявляет — UBehaviorTreeComponent* BTComponent = GetOwnerComponent(NodeOwner);
54 Если (ensureAsRuntimeWarning(BTComponent != nullptr))
56   Возвращает BTComponent->GetBlackboardComponent()
58 Возвращает nullptr
```

<a id="sym-1158553"></a>

## UBTFunctionLibrary::GetBlackboardValueAsObject

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 61 · function

```
UObject * UBTFunctionLibrary::GetBlackboardValueAsObject(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 61–65

```
63 Объявляет — UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner);
64 Возвращает BlackboardComp ? BlackboardComp->GetValueAsObject(Key.SelectedKeyName) : nullptr
```

<a id="sym-1158554"></a>

## UBTFunctionLibrary::GetBlackboardValueAsActor

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 67 · function

```
AActor * UBTFunctionLibrary::GetBlackboardValueAsActor(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 67–70

```
69 Возвращает Cast<AActor>(GetBlackboardValueAsObject(NodeOwner, Key))
```

<a id="sym-1158555"></a>

## UBTFunctionLibrary::GetBlackboardValueAsClass

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 72 · function

```
UClass * UBTFunctionLibrary::GetBlackboardValueAsClass(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 72–76

```
74 Объявляет — UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner);
75 Возвращает BlackboardComp ? BlackboardComp->GetValueAsClass(Key.SelectedKeyName) : nullptr
```

<a id="sym-1158556"></a>

## UBTFunctionLibrary::GetBlackboardValueAsEnum

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 78 · function

```
uint8 UBTFunctionLibrary::GetBlackboardValueAsEnum(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 78–82

```
80 Объявляет — UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner);
81 Возвращает BlackboardComp ? BlackboardComp->GetValueAsEnum(Key.SelectedKeyName) : 0
```

<a id="sym-1158557"></a>

## UBTFunctionLibrary::GetBlackboardValueAsInt

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 84 · function

```
int32 UBTFunctionLibrary::GetBlackboardValueAsInt(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 84–88

```
86 Объявляет — UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner);
87 Возвращает BlackboardComp ? BlackboardComp->GetValueAsInt(Key.SelectedKeyName) : 0
```

<a id="sym-1158558"></a>

## UBTFunctionLibrary::GetBlackboardValueAsFloat

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 90 · function

```
float UBTFunctionLibrary::GetBlackboardValueAsFloat(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 90–94

```
92 Объявляет — UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner);
93 Возвращает BlackboardComp ? BlackboardComp->GetValueAsFloat(Key.SelectedKeyName) : 0.0f
```

<a id="sym-1158559"></a>

## UBTFunctionLibrary::GetBlackboardValueAsBool

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 96 · function

```
bool UBTFunctionLibrary::GetBlackboardValueAsBool(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 96–100

```
98 Объявляет — UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner);
99 Возвращает BlackboardComp ? BlackboardComp->GetValueAsBool(Key.SelectedKeyName) : false
```

<a id="sym-1158560"></a>

## UBTFunctionLibrary::GetBlackboardValueAsString

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 102 · function

```
FString UBTFunctionLibrary::GetBlackboardValueAsString(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 102–106

```
104 Объявляет — UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner);
105 Возвращает BlackboardComp ? BlackboardComp->GetValueAsString(Key.SelectedKeyName) : FString()
```

<a id="sym-1158561"></a>

## UBTFunctionLibrary::GetBlackboardValueAsName

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 108 · function

```
FName UBTFunctionLibrary::GetBlackboardValueAsName(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 108–112

```
110 Объявляет — UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner);
111 Возвращает BlackboardComp ? BlackboardComp->GetValueAsName(Key.SelectedKeyName) : NAME_None
```

<a id="sym-1158562"></a>

## UBTFunctionLibrary::GetBlackboardValueAsVector

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 114 · function

```
FVector UBTFunctionLibrary::GetBlackboardValueAsVector(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 114–118

```
116 Объявляет — UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner);
117 Возвращает BlackboardComp ? BlackboardComp->GetValueAsVector(Key.SelectedKeyName) : FVector::ZeroVector
```

<a id="sym-1158563"></a>

## UBTFunctionLibrary::GetBlackboardValueAsRotator

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 120 · function

```
FRotator UBTFunctionLibrary::GetBlackboardValueAsRotator(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 120–124

```
122 Объявляет — UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner);
123 Возвращает BlackboardComp ? BlackboardComp->GetValueAsRotator(Key.SelectedKeyName) : FRotator::ZeroRotator
```

<a id="sym-1158564"></a>

## UBTFunctionLibrary::SetBlackboardValueAsObject

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 126 · function

```
void UBTFunctionLibrary::SetBlackboardValueAsObject(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,UObject * Value)
```

AST · строки 126–132

```
128 Если (UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner))
130   Вызывает BlackboardComp->SetValue<UBlackboardKeyType_Object>(Key.SelectedKeyName, Value)
```

<a id="sym-1158565"></a>

## UBTFunctionLibrary::SetBlackboardValueAsClass

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 134 · function

```
void UBTFunctionLibrary::SetBlackboardValueAsClass(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,UClass * Value)
```

AST · строки 134–140

```
136 Если (UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner))
138   Вызывает BlackboardComp->SetValue<UBlackboardKeyType_Class>(Key.SelectedKeyName, Value)
```

<a id="sym-1158566"></a>

## UBTFunctionLibrary::SetBlackboardValueAsEnum

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 142 · function

```
void UBTFunctionLibrary::SetBlackboardValueAsEnum(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,uint8 Value)
```

AST · строки 142–148

```
144 Если (UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner))
146   Вызывает BlackboardComp->SetValue<UBlackboardKeyType_Enum>(Key.SelectedKeyName, Value)
```

<a id="sym-1158567"></a>

## UBTFunctionLibrary::SetBlackboardValueAsInt

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 150 · function

```
void UBTFunctionLibrary::SetBlackboardValueAsInt(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,int32 Value)
```

AST · строки 150–156

```
152 Если (UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner))
154   Вызывает BlackboardComp->SetValue<UBlackboardKeyType_Int>(Key.SelectedKeyName, Value)
```

<a id="sym-1158568"></a>

## UBTFunctionLibrary::SetBlackboardValueAsFloat

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 158 · function

```
void UBTFunctionLibrary::SetBlackboardValueAsFloat(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,float Value)
```

AST · строки 158–164

```
160 Если (UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner))
162   Вызывает BlackboardComp->SetValue<UBlackboardKeyType_Float>(Key.SelectedKeyName, Value)
```

<a id="sym-1158569"></a>

## UBTFunctionLibrary::SetBlackboardValueAsBool

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 166 · function

```
void UBTFunctionLibrary::SetBlackboardValueAsBool(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,bool Value)
```

AST · строки 166–172

```
168 Если (UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner))
170   Вызывает BlackboardComp->SetValue<UBlackboardKeyType_Bool>(Key.SelectedKeyName, Value)
```

<a id="sym-1158570"></a>

## UBTFunctionLibrary::SetBlackboardValueAsString

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 174 · function

```
void UBTFunctionLibrary::SetBlackboardValueAsString(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,FString Value)
```

AST · строки 174–180

```
176 Если (UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner))
178   Вызывает BlackboardComp->SetValue<UBlackboardKeyType_String>(Key.SelectedKeyName, Value)
```

<a id="sym-1158571"></a>

## UBTFunctionLibrary::SetBlackboardValueAsName

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 182 · function

```
void UBTFunctionLibrary::SetBlackboardValueAsName(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,FName Value)
```

AST · строки 182–188

```
184 Если (UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner))
186   Вызывает BlackboardComp->SetValue<UBlackboardKeyType_Name>(Key.SelectedKeyName, Value)
```

<a id="sym-1158572"></a>

## UBTFunctionLibrary::SetBlackboardValueAsVector

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 190 · function

```
void UBTFunctionLibrary::SetBlackboardValueAsVector(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,FVector Value)
```

AST · строки 190–196

```
192 Если (UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner))
194   Вызывает BlackboardComp->SetValue<UBlackboardKeyType_Vector>(Key.SelectedKeyName, Value)
```

<a id="sym-1158573"></a>

## UBTFunctionLibrary::ClearBlackboardValueAsVector

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 198 · function

```
void UBTFunctionLibrary::ClearBlackboardValueAsVector(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 198–204

```
200 Если (UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner))
202   Вызывает BlackboardComp->ClearValue(Key.SelectedKeyName)
```

<a id="sym-1158574"></a>

## UBTFunctionLibrary::SetBlackboardValueAsRotator

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 206 · function

```
void UBTFunctionLibrary::SetBlackboardValueAsRotator(UBTNode * NodeOwner,const FBlackboardKeySelector & Key,FRotator Value)
```

AST · строки 206–212

```
208 Если (UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner))
210   Вызывает BlackboardComp->SetValue<UBlackboardKeyType_Rotator>(Key.SelectedKeyName, Value)
```

<a id="sym-1158575"></a>

## UBTFunctionLibrary::ClearBlackboardValue

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 214 · function

```
void UBTFunctionLibrary::ClearBlackboardValue(UBTNode * NodeOwner,const FBlackboardKeySelector & Key)
```

AST · строки 214–220

```
216 Если (UBlackboardComponent* BlackboardComp = GetOwnersBlackboard(NodeOwner))
218   Вызывает BlackboardComp->ClearValue(Key.SelectedKeyName)
```

<a id="sym-1158576"></a>

## UBTFunctionLibrary::StartUsingExternalEvent

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 222 · function

```
void UBTFunctionLibrary::StartUsingExternalEvent(UBTNode * NodeOwner,AActor * OwningActor)
```

AST · строки 222–225

```
223 Пустое тело функции.
```

<a id="sym-1158577"></a>

## UBTFunctionLibrary::StopUsingExternalEvent

Source/Runtime/AIModule/Private/BehaviorTree/BTFunctionLibrary.cpp, строка 227 · function

```
void UBTFunctionLibrary::StopUsingExternalEvent(UBTNode * NodeOwner)
```

AST · строки 227–230

```
228 Пустое тело функции.
```

<a id="sym-1158578"></a>

## UBTNode::UBTNode

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 20 · function

```
UBTNode::UBTNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–34

```
20 Инициализирует — : Super(ObjectInitializer)
22 Записывает в ParentNode значение NULL
23 Записывает в TreeAsset значение NULL
24 Записывает в ExecutionIndex значение 0
25 Записывает в MemoryOffset значение 0
26 Записывает в TreeDepth значение 0
27 Записывает в bCreateNodeInstance значение false
28 Записывает в bIsInstanced значение false
29 Записывает в bIsInjected значение false
31 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
32   Записывает в NextExecutionNode значение NULL
```

<a id="sym-1158579"></a>

## UBTNode::GetWorld

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 36 · function

```
UWorld * UBTNode::GetWorld() const
```

AST · строки 36–52

```
38 Если (GetOuter() == nullptr)
40   Возвращает nullptr
44 Если (Cast<UPackage>(GetOuter()) != nullptr)
47   Возвращает Cast<UWorld>(GetOuter()->GetOuter())
51 Возвращает GetOuter()->GetWorld()
```

<a id="sym-1158580"></a>

## UBTNode::InitializeNode

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 54 · function

```
void UBTNode::InitializeNode(UBTCompositeNode * InParentNode,uint16 InExecutionIndex,uint16 InMemoryOffset,uint8 InTreeDepth)
```

AST · строки 54–60

```
56 Записывает в ParentNode значение InParentNode
57 Записывает в ExecutionIndex значение InExecutionIndex
58 Записывает в MemoryOffset значение InMemoryOffset
59 Записывает в TreeDepth значение InTreeDepth
```

<a id="sym-1158581"></a>

## UBTNode::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 62 · function

```
void UBTNode::InitializeMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryInit::Type InitType) const
```

AST · строки 62–65

```
63 Пустое тело функции.
```

<a id="sym-1158582"></a>

## UBTNode::CleanupMemory

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 67 · function

```
void UBTNode::CleanupMemory(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 67–70

```
68 Пустое тело функции.
```

<a id="sym-1158583"></a>

## UBTNode::OnInstanceCreated

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 72 · function

```
void UBTNode::OnInstanceCreated(UBehaviorTreeComponent & OwnerComp)
```

AST · строки 72–75

```
73 Пустое тело функции.
```

<a id="sym-1158584"></a>

## UBTNode::OnInstanceDestroyed

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 77 · function

```
void UBTNode::OnInstanceDestroyed(UBehaviorTreeComponent & OwnerComp)
```

AST · строки 77–80

```
78 Пустое тело функции.
```

<a id="sym-1158585"></a>

## UBTNode::InitializeInSubtree

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 82 · function

```
void UBTNode::InitializeInSubtree(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,int32 & NextInstancedIndex,EBTMemoryInit::Type InitType) const
```

AST · строки 82–123

```
84 Объявляет — FBTInstancedNodeMemory* SpecialMemory = GetSpecialNodeMemory<FBTInstancedNodeMemory>(NodeMemory);
85 Если (SpecialMemory)
87   Записывает в SpecialMemory->NodeIdx значение INDEX_NONE
90 Если (bCreateNodeInstance)
93   Вызывает check(IsA(UBTCompositeNode::StaticClass()) == false)
95   Объявляет — UBTNode* NodeInstance = OwnerComp.NodeInstances.IsValidIndex(NextInstancedIndex) ? ToRawPtr(OwnerComp.NodeInstances[NextInstancedIndex]) : NULL;
96   Если (NodeInstance == NULL)
98     Записывает в NodeInstance значение (UBTNode*)StaticDuplicateObject(this, &OwnerComp)
99     Вызывает NodeInstance->InitializeNode(GetParentNode(), GetExecutionIndex(), GetMemoryOffset(), GetTreeDepth())
100     Записывает в NodeInstance->bIsInstanced значение true
102     Вызывает OwnerComp.NodeInstances.Add(NodeInstance)
105   Вызывает check(NodeInstance)
106   Вызывает check(SpecialMemory)
108   Записывает в SpecialMemory->NodeIdx значение NextInstancedIndex
110   Вызывает NodeInstance->SetOwner(OwnerComp.GetOwner())
111   Вызывает NodeInstance->InitializeMemory(OwnerComp, NodeMemory, InitType)
112   Вызывает check(TreeAsset)
114   Объявляет — FScopedBTLoggingContext LogContext(NodeInstance);
115   Вызывает NodeInstance->InitializeFromAsset(*TreeAsset)
116   Вызывает NodeInstance->OnInstanceCreated(OwnerComp)
117   Операция — NextInstancedIndex++
119 Иначе
121   Вызывает InitializeMemory(OwnerComp, NodeMemory, InitType)
```

<a id="sym-1158586"></a>

## UBTNode::CleanupInSubtree

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 125 · function

```
void UBTNode::CleanupInSubtree(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTMemoryClear::Type CleanupType) const
```

AST · строки 125–132

```
127 Объявляет — const UBTNode* NodeOb = bCreateNodeInstance ? GetNodeInstance(OwnerComp, NodeMemory) : this;
128 Если (NodeOb)
130   Вызывает NodeOb->CleanupMemory(OwnerComp, NodeMemory, CleanupType)
```

<a id="sym-1158587"></a>

## UBTNode::InitializeExecutionOrder

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 135 · function

```
void UBTNode::InitializeExecutionOrder(UBTNode * NextNode)
```

Выполняет присваивание NextExecutionNode из NextNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 135–138

```
137 Записывает в NextExecutionNode значение NextNode
```

<a id="sym-1158588"></a>

## UBTNode::InitializeFromAsset

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 141 · function

```
void UBTNode::InitializeFromAsset(UBehaviorTree & Asset)
```

AST · строки 141–144

```
143 Записывает в TreeAsset значение &Asset
```

<a id="sym-1158589"></a>

## UBTNode::GetBlackboardAsset

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 146 · function

```
UBlackboardData * UBTNode::GetBlackboardAsset() const
```

Выбирает возвращаемое выражение по условию TreeAsset. При истинном условии вычисляется TreeAsset->BlackboardAsset, при ложном — NULL.

AST · строки 146–149

```
148 Возвращает TreeAsset ? TreeAsset->BlackboardAsset : NULL
```

<a id="sym-1158590"></a>

## UBTNode::GetInstanceMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 151 · function

```
uint16 UBTNode::GetInstanceMemorySize() const
```

AST · строки 151–154

```
153 Возвращает 0
```

<a id="sym-1158591"></a>

## UBTNode::GetSpecialMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 156 · function

```
uint16 UBTNode::GetSpecialMemorySize() const
```

AST · строки 156–159

```
158 Возвращает bCreateNodeInstance ? sizeof(FBTInstancedNodeMemory) : 0
```

<a id="sym-1158592"></a>

## UBTNode::GetNodeInstance

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 161 · function

```
UBTNode * UBTNode::GetNodeInstance(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 161–166

```
163 Объявляет — FBTInstancedNodeMemory* MyMemory = GetSpecialNodeMemory<FBTInstancedNodeMemory>(NodeMemory);
164 Возвращает MyMemory && OwnerComp.NodeInstances.IsValidIndex(MyMemory->NodeIdx) ? OwnerComp.NodeInstances[MyMemory->NodeIdx] : NULL
```

<a id="sym-1158593"></a>

## UBTNode::GetNodeInstance

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 168 · function

```
UBTNode * UBTNode::GetNodeInstance(FBehaviorTreeSearchData & SearchData) const
```

AST · строки 168–171

```
170 Возвращает GetNodeInstance(SearchData.OwnerComp, GetNodeMemory<uint8>(SearchData))
```

<a id="sym-1158594"></a>

## UBTNode::GetNodeName

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 173 · function

```
FString UBTNode::GetNodeName() const
```

AST · строки 173–176

```
175 Возвращает NodeName.Len() ? NodeName : UBehaviorTreeTypes::GetShortTypeName(this)
```

<a id="sym-1158595"></a>

## UBTNode::GetRuntimeDescription

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 178 · function

```
FString UBTNode::GetRuntimeDescription(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity) const
```

AST · строки 178–196

```
180 Объявляет — FString Description = NodeName.Len() ? FString::Printf(TEXT("%d. %s [%s]"), ExecutionIndex, *NodeName, *GetStaticDescription()) : GetStaticDescription();
181 Объявляет — TArray<FString> RuntimeValues;
183 Объявляет — const UBTNode* NodeOb = bCreateNodeInstance ? GetNodeInstance(OwnerComp, NodeMemory) : this;
184 Если (NodeOb)
186   Вызывает NodeOb->DescribeRuntimeValues(OwnerComp, NodeMemory, Verbosity, RuntimeValues)
189 Цикл — for (int32 ValueIndex = 0; ValueIndex < RuntimeValues.Num(); ValueIndex++)
191   Обновляет Description операцией += с TEXT(", ")
192   Обновляет Description операцией += с RuntimeValues[ValueIndex]
195 Возвращает Description
```

<a id="sym-1158596"></a>

## UBTNode::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 198 · function

```
FString UBTNode::GetStaticDescription() const
```

Возвращает результат UBehaviorTreeTypes::GetShortTypeName с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–202

```
201 Возвращает UBehaviorTreeTypes::GetShortTypeName(this)
```

<a id="sym-1158597"></a>

## UBTNode::DescribeRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 204 · function

```
void UBTNode::DescribeRuntimeValues(const UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTDescriptionVerbosity::Type Verbosity,TArray<FString> & Values) const
```

AST · строки 204–207

```
205 Пустое тело функции.
```

<a id="sym-1158598"></a>

## UBTNode::GetNodeIconStyleSet

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 211 · function

```
const ISlateStyle & UBTNode::GetNodeIconStyleSet() const
```

Возвращает результат FAppStyle::Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 211–214

```
213 Возвращает FAppStyle::Get()
```

<a id="sym-1158599"></a>

## UBTNode::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 216 · function

```
FName UBTNode::GetNodeIconName() const
```

AST · строки 216–219

```
218 Возвращает NAME_None
```

<a id="sym-1158600"></a>

## UBTNode::UsesBlueprint

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 221 · function

```
bool UBTNode::UsesBlueprint() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 221–224

```
223 Возвращает false
```

<a id="sym-1158601"></a>

## UBTNode::GetErrorMessage

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 226 · function

```
FString UBTNode::GetErrorMessage() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 226–229

```
228 Возвращает FString()
```

<a id="sym-1158602"></a>

## UBTNode::PreSave

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 231 · function

```
void UBTNode::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 231–255

```
233 Если (const UBlackboardData* Blackboard = GetBlackboardAsset())
235   Цикл — for (TFieldIterator<FStructProperty> StructPropIt(GetClass()); StructPropIt; ++StructPropIt)
237     Если (StructPropIt->Struct && StructPropIt->Struct->IsChildOf(FValueOrBlackboardKeyBase::StaticStruct()))
239       Если (FValueOrBlackboardKeyBase* ValueOrBBKey = StructPropIt->ContainerPtrToValuePtr<FValueOrBlackboardKeyBase>(this))
241         Вызывает ValueOrBBKey->PreSave(this, *Blackboard, StructPropIt->GetFName())
244     Иначе
244       Если (StructPropIt->Struct && StructPropIt->Struct->IsChildOf(FBlackboardKeySelector::StaticStruct()))
246         Если (FBlackboardKeySelector* KeySelector = StructPropIt->ContainerPtrToValuePtr<FBlackboardKeySelector>(this))
248           Вызывает KeySelector->PreSave(this, *Blackboard, StructPropIt->GetFName())
254 Вызывает Super::PreSave(SaveContext)
```

<a id="sym-1158603"></a>

## UBTNode::GetAssociatedAsset

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 257 · function

```
const UObject * UBTNode::GetAssociatedAsset(TOptional<FBehaviorTreeNodeDebugContext> DebugContext) const
```

AST · строки 257–261

```
260 Возвращает UBlueprint::GetBlueprintFromClass(GetClass())
```

<a id="sym-1158604"></a>

## UBTNode::GetGameplayTasksComponent

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 265 · function

```
UGameplayTasksComponent * UBTNode::GetGameplayTasksComponent(const UGameplayTask & Task) const
```

AST · строки 265–269

```
267 Объявляет — const UAITask* AITask = Cast<const UAITask>(&Task);
268 Возвращает (AITask && AITask->GetAIController()) ? AITask->GetAIController()->GetGameplayTasksComponent(Task) : Task.GetGameplayTasksComponent()
```

<a id="sym-1158605"></a>

## UBTNode::GetGameplayTaskOwner

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 271 · function

```
AActor * UBTNode::GetGameplayTaskOwner(const UGameplayTask * Task) const
```

AST · строки 271–297

```
273 Если (Task == nullptr)
275   Если (IsInstanced())
277     Объявляет — const UBehaviorTreeComponent* BTComponent = Cast<const UBehaviorTreeComponent>(GetOuter());
279     Вызывает check(BTComponent)
280     Возвращает BTComponent->GetAIOwner()
282   Иначе
284     Вызывает UE_LOGF(LogBehaviorTree, Warning, "%ls: Unable to determine default GameplayTaskOwner!", *GetName())
285     Возвращает nullptr
289 Объявляет — const UAITask* AITask = Cast<const UAITask>(Task);
290 Если (AITask)
292   Возвращает AITask->GetAIController()
295 Объявляет — const UGameplayTasksComponent* TasksComponent = Task->GetGameplayTasksComponent();
296 Возвращает TasksComponent ? TasksComponent->GetGameplayTaskOwner(Task) : nullptr
```

<a id="sym-1158606"></a>

## UBTNode::GetGameplayTaskAvatar

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 299 · function

```
AActor * UBTNode::GetGameplayTaskAvatar(const UGameplayTask * Task) const
```

AST · строки 299–325

```
301 Если (Task == nullptr)
303   Если (IsInstanced())
305     Объявляет — const UBehaviorTreeComponent* BTComponent = Cast<const UBehaviorTreeComponent>(GetOuter());
307     Вызывает check(BTComponent)
308     Возвращает BTComponent->GetAIOwner()
310   Иначе
312     Вызывает UE_LOGF(LogBehaviorTree, Warning, "%ls: Unable to determine default GameplayTaskAvatar!", *GetName())
313     Возвращает nullptr
317 Объявляет — const UAITask* AITask = Cast<const UAITask>(Task);
318 Если (AITask)
320   Возвращает AITask->GetAIController() ? AITask->GetAIController()->GetPawn() : nullptr
323 Объявляет — const UGameplayTasksComponent* TasksComponent = Task->GetGameplayTasksComponent();
324 Возвращает TasksComponent ? TasksComponent->GetGameplayTaskAvatar(Task) : nullptr
```

<a id="sym-1158607"></a>

## UBTNode::GetGameplayTaskDefaultPriority

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 327 · function

```
uint8 UBTNode::GetGameplayTaskDefaultPriority() const
```

AST · строки 327–330

```
329 Возвращает static_cast<uint8>(EAITaskPriority::AutonomousAI)
```

<a id="sym-1158608"></a>

## UBTNode::OnGameplayTaskInitialized

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 332 · function

```
void UBTNode::OnGameplayTaskInitialized(UGameplayTask & Task)
```

AST · строки 332–342

```
334 Объявляет — const UAITask* AITask = Cast<const UAITask>(&Task);
335 Если (AITask && (AITask->GetAIController() == nullptr))
340   Вызывает UE_LOGF(LogBehaviorTree, Error, "Missing AIController in AITask %ls", *AITask->GetName())
```

<a id="sym-1158609"></a>

## UBTNode::GetBTComponentForTask

Source/Runtime/AIModule/Private/BehaviorTree/BTNode.cpp, строка 344 · function

```
UBehaviorTreeComponent * UBTNode::GetBTComponentForTask(UGameplayTask & Task) const
```

AST · строки 344–348

```
346 Объявляет — UAITask* AITask = Cast<UAITask>(&Task);
347 Возвращает (AITask && AITask->GetAIController()) ? Cast<UBehaviorTreeComponent>(AITask->GetAIController()->BrainComponent) : nullptr
```

<a id="sym-1158610"></a>

## UBTService::UBTService

Source/Runtime/AIModule/Private/BehaviorTree/BTService.cpp, строка 9 · function

```
UBTService::UBTService(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–22

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в bNotifyTick значение true
12 Записывает в bNotifyOnSearch значение true
13 Записывает в bTickIntervals значение true
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15   Записывает в bCanTickOnSearchStartBeExposed значение true
17 Записывает в bCallTickOnSearchStart значение false
18 Записывает в bRestartTimerOnEachActivation значение false
20 Записывает в Interval значение 0.5f
21 Записывает в RandomDeviation значение 0.1f
```

<a id="sym-1158611"></a>

## UBTService::TickNode

Source/Runtime/AIModule/Private/BehaviorTree/BTService.cpp, строка 24 · function

```
void UBTService::TickNode(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

Передаёт управление ScheduleNextTick с аргументами OwnerComp, NodeMemory. Сам вызов записан как отдельная инструкция.

AST · строки 24–27

```
26 Вызывает ScheduleNextTick(OwnerComp, NodeMemory)
```

<a id="sym-1158612"></a>

## UBTService::OnSearchStart

Source/Runtime/AIModule/Private/BehaviorTree/BTService.cpp, строка 29 · function

```
void UBTService::OnSearchStart(FBehaviorTreeSearchData & SearchData)
```

AST · строки 29–32

```
30 Пустое тело функции.
```

<a id="sym-1158613"></a>

## UBTService::NotifyParentActivation

Source/Runtime/AIModule/Private/BehaviorTree/BTService.cpp, строка 34 · function

```
void UBTService::NotifyParentActivation(FBehaviorTreeSearchData & SearchData)
```

AST · строки 34–66

```
36 Если (bNotifyOnSearch || bNotifyTick)
38   Объявляет — UBTNode* NodeOb = bCreateNodeInstance ? GetNodeInstance(SearchData) : this;
39   Если (NodeOb)
41     Объявляет — UBTService* ServiceNodeOb = (UBTService*)NodeOb;
42     Объявляет — uint8* NodeMemory = GetNodeMemory<uint8>(SearchData);
44     Если (bNotifyTick)
46       Объявляет — const float RemainingTime = bRestartTimerOnEachActivation ? 0.0f : GetNextTickRemainingTime(NodeMemory);
47       Если (RemainingTime <= 0.0f)
49         Вызывает ServiceNodeOb->ScheduleNextTick(SearchData.OwnerComp, NodeMemory)
53     Если (bNotifyOnSearch)
55       Вызывает UE_VLOG(SearchData.OwnerComp.GetOwner(), LogBehaviorTree, VeryVerbose, TEXT("OnSearchStart: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(ServiceNodeOb))
56       Вызывает ServiceNodeOb->OnSearchStart(SearchData)
59     Если (bCallTickOnSearchStart)
61       Вызывает UE_VLOG(SearchData.OwnerComp.GetOwner(), LogBehaviorTree, VeryVerbose, TEXT("TickNode (bCallTickOnSearchStart): %s"), *UBehaviorTreeTypes::DescribeNodeHelper(ServiceNodeOb))
62       Вызывает ServiceNodeOb->TickNode(SearchData.OwnerComp, NodeMemory, 0.0f)
```

<a id="sym-1158614"></a>

## UBTService::GetStaticTickIntervalDescription

Source/Runtime/AIModule/Private/BehaviorTree/BTService.cpp, строка 68 · function

```
FString UBTService::GetStaticTickIntervalDescription() const
```

AST · строки 68–84

```
70 Если (bNotifyTick)
72   Объявляет — FString IntervalDesc("frame");
73   Если (bTickIntervals)
75     Записывает в IntervalDesc значение (RandomDeviation > 0.0f) ? FString::Printf(TEXT("%.2fs..%.2fs"), FMath::Max(0.0f, Interval - RandomDeviation), (Interval + RandomDeviation)) : FString::Printf(TEXT("%.2fs"), Interval)
80   Возвращает FString::Printf(TEXT("tick every %s"), *IntervalDesc)
83 Возвращает TEXT("never ticks")
```

<a id="sym-1158615"></a>

## UBTService::GetStaticServiceDescription

Source/Runtime/AIModule/Private/BehaviorTree/BTService.cpp, строка 86 · function

```
FString UBTService::GetStaticServiceDescription() const
```

Возвращает результат GetStaticTickIntervalDescription без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 86–89

```
88 Возвращает GetStaticTickIntervalDescription()
```

<a id="sym-1158616"></a>

## UBTService::GetStaticDescription

Source/Runtime/AIModule/Private/BehaviorTree/BTService.cpp, строка 91 · function

```
FString UBTService::GetStaticDescription() const
```

AST · строки 91–94

```
93 Возвращает FString::Printf(TEXT("%s: %s"), *UBehaviorTreeTypes::GetShortTypeName(this), *GetStaticServiceDescription())
```

<a id="sym-1158617"></a>

## UBTService::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/BTService.cpp, строка 98 · function

```
FName UBTService::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Service.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 98–101

```
100 Возвращает FName("BTEditor.Graph.BTNode.Service.Icon")
```

<a id="sym-1158618"></a>

## UBTService::ScheduleNextTick

Source/Runtime/AIModule/Private/BehaviorTree/BTService.cpp, строка 105 · function

```
void UBTService::ScheduleNextTick(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 105–109

```
107 Объявляет — const float NextTickTime = FMath::FRandRange(FMath::Max(0.0f, Interval - RandomDeviation), (Interval + RandomDeviation));
108 Вызывает SetNextTickTime(NodeMemory, NextTickTime)
```

<a id="sym-1158619"></a>

## UBTTaskNode::UBTTaskNode

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 10 · function

```
UBTTaskNode::UBTTaskNode(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–16

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в bNotifyTick значение false
13 Записывает в bNotifyTaskFinished значение false
14 Записывает в bIgnoreRestartSelf значение false
15 Записывает в bTickIntervals значение false
```

<a id="sym-1158620"></a>

## UBTTaskNode::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 18 · function

```
EBTNodeResult::Type UBTTaskNode::ExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 18–21

```
20 Возвращает EBTNodeResult::Succeeded
```

<a id="sym-1158621"></a>

## UBTTaskNode::AbortTask

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 23 · function

```
EBTNodeResult::Type UBTTaskNode::AbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory)
```

AST · строки 23–26

```
25 Возвращает EBTNodeResult::Aborted
```

<a id="sym-1158622"></a>

## UBTTaskNode::SetNextTickTime

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 28 · function

```
void UBTTaskNode::SetNextTickTime(uint8 * NodeMemory,float RemainingTime) const
```

AST · строки 28–35

```
30 Если (bTickIntervals)
32   Объявляет — FBTTaskMemory* TaskMemory = GetSpecialNodeMemory<FBTTaskMemory>(NodeMemory);
33   Записывает в TaskMemory->NextTickRemainingTime значение RemainingTime
```

<a id="sym-1158623"></a>

## UBTTaskNode::WrappedExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 37 · function

```
EBTNodeResult::Type UBTTaskNode::WrappedExecuteTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 37–62

```
39 Объявляет — EBTNodeResult::Type Result = EBTNodeResult::Failed;
41 Если (const UBTNode* NodeOb = bCreateNodeInstance ? GetNodeInstance(OwnerComp, NodeMemory) : this)
43   Записывает в Result значение ((UBTTaskNode*)NodeOb)->ExecuteTask(OwnerComp, NodeMemory)
48   Если (bTickIntervals)
50     Объявляет — const float AccumulatedDeltaTime = OwnerComp.GetAccumulatedTickDeltaTime();
51     Объявляет — FBTTaskMemory* TaskMemory = GetSpecialNodeMemory<FBTTaskMemory>(NodeMemory);
54     Обновляет TaskMemory->NextTickRemainingTime операцией += с AccumulatedDeltaTime
57     Записывает в TaskMemory->AccumulatedDeltaTime значение -AccumulatedDeltaTime
61 Возвращает Result
```

<a id="sym-1158624"></a>

## UBTTaskNode::WrappedAbortTask

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 64 · function

```
EBTNodeResult::Type UBTTaskNode::WrappedAbortTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory) const
```

AST · строки 64–71

```
66 Объявляет — UBTNode* NodeOb = const_cast<UBTNode*>(bCreateNodeInstance ? GetNodeInstance(OwnerComp, NodeMemory) : this);
67 Объявляет — UBTTaskNode* TaskNodeOb = static_cast<UBTTaskNode*>(NodeOb);
68 Объявляет — EBTNodeResult::Type Result = TaskNodeOb ? TaskNodeOb->AbortTask(OwnerComp, NodeMemory) : EBTNodeResult::Aborted;
70 Возвращает Result
```

<a id="sym-1158625"></a>

## UBTTaskNode::WrappedTickTask

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 73 · function

```
bool UBTTaskNode::WrappedTickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds,float & NextNeededDeltaTime) const
```

AST · строки 73–114

```
75 Если (bNotifyTick)
77   Объявляет — const UBTTaskNode* NodeOb = bCreateNodeInstance ? static_cast<UBTTaskNode*>(GetNodeInstance(OwnerComp, NodeMemory)) : this;
78   Если (NodeOb)
80     Если (NodeOb->bTickIntervals)
82       Объявляет — FBTTaskMemory* TaskMemory = GetSpecialNodeMemory<FBTTaskMemory>(NodeMemory);
83       Обновляет TaskMemory->NextTickRemainingTime операцией -= с DeltaSeconds
84       Обновляет TaskMemory->AccumulatedDeltaTime операцией += с DeltaSeconds
86       Объявляет — const bool bTick = TaskMemory->NextTickRemainingTime <= 0.0f;
87       Если (bTick)
89         Объявляет — const float UseDeltaTime = TaskMemory->AccumulatedDeltaTime;
90         Записывает в TaskMemory->AccumulatedDeltaTime значение 0.0f
91         Записывает в TaskMemory->NextTickRemainingTime значение 0.0f
93         Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Ticking aux node: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(this))
95         Вызывает const_cast<UBTTaskNode*>(NodeOb)->TickTask(OwnerComp, NodeMemory, UseDeltaTime)
98       Если (TaskMemory->NextTickRemainingTime < NextNeededDeltaTime)
100         Записывает в NextNeededDeltaTime значение TaskMemory->NextTickRemainingTime
103       Возвращает bTick
105     Иначе
107       Вызывает const_cast<UBTTaskNode*>(NodeOb)->TickTask(OwnerComp, NodeMemory, DeltaSeconds)
108       Записывает в NextNeededDeltaTime значение 0.0f
109       Возвращает true
113 Возвращает false
```

<a id="sym-1158626"></a>

## UBTTaskNode::WrappedOnTaskFinished

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 116 · function

```
void UBTTaskNode::WrappedOnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult) const
```

AST · строки 116–137

```
118 Объявляет — UBTNode* NodeOb = const_cast<UBTNode*>(bCreateNodeInstance ? GetNodeInstance(OwnerComp, NodeMemory) : this);
120 Если (NodeOb)
122   Объявляет — UBTTaskNode* TaskNodeOb = static_cast<UBTTaskNode*>(NodeOb);
123   Если (TaskNodeOb->bNotifyTaskFinished)
125     Вызывает TaskNodeOb->OnTaskFinished(OwnerComp, NodeMemory, TaskResult)
128   Если (TaskNodeOb->bOwnsGameplayTasks && OwnerComp.GetAIOwner())
130     Объявляет — UGameplayTasksComponent* GTComp = OwnerComp.GetAIOwner()->GetGameplayTasksComponent();
131     Если (GTComp)
133       Вызывает GTComp->EndAllResourceConsumingTasksOwnedBy(*TaskNodeOb)
```

<a id="sym-1158627"></a>

## UBTTaskNode::ReceivedMessage

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 139 · function

```
void UBTTaskNode::ReceivedMessage(UBrainComponent * BrainComp,const FAIMessage & Message)
```

AST · строки 139–155

```
141 Объявляет — UBehaviorTreeComponent* OwnerComp = static_cast<UBehaviorTreeComponent*>(BrainComp);
142 Вызывает check(OwnerComp)
144 Объявляет — const int32 InstanceIdx = OwnerComp->FindInstanceContainingNode(this);
145 Если (OwnerComp->InstanceStack.IsValidIndex(InstanceIdx))
147   Объявляет — uint8* NodeMemory = GetNodeMemory<uint8>(OwnerComp->InstanceStack[InstanceIdx]);
148   Вызывает OnMessage(*OwnerComp, NodeMemory, Message.MessageName, Message.RequestID, Message.Status == FAIMessage::Success)
150 Иначе
152   Вызывает UE_VLOG(OwnerComp->GetOwner(), LogBehaviorTree, Warning, TEXT("UBTTaskNode::ReceivedMessage called while %s node no longer in active BT") , *GetNodeName())
```

<a id="sym-1158628"></a>

## UBTTaskNode::TickTask

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 157 · function

```
void UBTTaskNode::TickTask(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,float DeltaSeconds)
```

AST · строки 157–160

```
158 Пустое тело функции.
```

<a id="sym-1158629"></a>

## UBTTaskNode::OnTaskFinished

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 162 · function

```
void UBTTaskNode::OnTaskFinished(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,EBTNodeResult::Type TaskResult)
```

AST · строки 162–165

```
163 Пустое тело функции.
```

<a id="sym-1158630"></a>

## UBTTaskNode::OnMessage

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 167 · function

```
void UBTTaskNode::OnMessage(UBehaviorTreeComponent & OwnerComp,uint8 * NodeMemory,FName Message,int32 RequestID,bool bSuccess)
```

AST · строки 167–178

```
169 Объявляет — const EBTTaskStatus::Type Status = OwnerComp.GetTaskStatus(this);
170 Если (Status == EBTTaskStatus::Active)
172   Вызывает FinishLatentTask(OwnerComp, bSuccess ? EBTNodeResult::Succeeded : EBTNodeResult::Failed)
174 Иначе
174   Если (Status == EBTTaskStatus::Aborting)
176     Вызывает FinishLatentAbort(OwnerComp)
```

<a id="sym-1158631"></a>

## UBTTaskNode::FinishLatentTask

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 180 · function

```
void UBTTaskNode::FinishLatentTask(UBehaviorTreeComponent & OwnerComp,EBTNodeResult::Type TaskResult) const
```

AST · строки 180–185

```
183 Объявляет — UBTTaskNode* TemplateNode = (UBTTaskNode*)OwnerComp.FindTemplateNode(this);
184 Вызывает OwnerComp.OnTaskFinished(TemplateNode, TaskResult)
```

<a id="sym-1158632"></a>

## UBTTaskNode::FinishLatentAbort

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 187 · function

```
void UBTTaskNode::FinishLatentAbort(UBehaviorTreeComponent & OwnerComp) const
```

AST · строки 187–192

```
190 Объявляет — UBTTaskNode* TemplateNode = (UBTTaskNode*)OwnerComp.FindTemplateNode(this);
191 Вызывает OwnerComp.OnTaskFinished(TemplateNode, EBTNodeResult::Aborted)
```

<a id="sym-1158633"></a>

## UBTTaskNode::WaitForMessage

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 194 · function

```
void UBTTaskNode::WaitForMessage(UBehaviorTreeComponent & OwnerComp,FName MessageType) const
```

Передаёт управление OwnerComp.RegisterMessageObserver с аргументами this, MessageType. Сам вызов записан как отдельная инструкция.

AST · строки 194–198

```
197 Вызывает OwnerComp.RegisterMessageObserver(this, MessageType)
```

<a id="sym-1158634"></a>

## UBTTaskNode::WaitForMessage

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 200 · function

```
void UBTTaskNode::WaitForMessage(UBehaviorTreeComponent & OwnerComp,FName MessageType,int32 RequestID) const
```

Передаёт управление OwnerComp.RegisterMessageObserver с аргументами this, MessageType, RequestID. Сам вызов записан как отдельная инструкция.

AST · строки 200–204

```
203 Вызывает OwnerComp.RegisterMessageObserver(this, MessageType, RequestID)
```

<a id="sym-1158635"></a>

## UBTTaskNode::StopWaitingForMessages

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 206 · function

```
void UBTTaskNode::StopWaitingForMessages(UBehaviorTreeComponent & OwnerComp) const
```

Передаёт управление OwnerComp.UnregisterMessageObserversFrom с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 206–210

```
209 Вызывает OwnerComp.UnregisterMessageObserversFrom(this)
```

<a id="sym-1158636"></a>

## UBTTaskNode::GetSpecialMemorySize

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 212 · function

```
uint16 UBTTaskNode::GetSpecialMemorySize() const
```

AST · строки 212–215

```
214 Возвращает bTickIntervals ? sizeof(FBTTaskMemory) : Super::GetSpecialMemorySize()
```

<a id="sym-1158637"></a>

## UBTTaskNode::GetNodeIconName

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 219 · function

```
FName UBTTaskNode::GetNodeIconName() const
```

Возвращает результат FName с аргументами "BTEditor.Graph.BTNode.Task.Icon". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 219–222

```
221 Возвращает FName("BTEditor.Graph.BTNode.Task.Icon")
```

<a id="sym-1158638"></a>

## UBTTaskNode::OnGameplayTaskDeactivated

Source/Runtime/AIModule/Private/BehaviorTree/BTTaskNode.cpp, строка 226 · function

```
void UBTTaskNode::OnGameplayTaskDeactivated(UGameplayTask & Task)
```

AST · строки 226–238

```
228 Вызывает ensure(Task.GetTaskOwner() == this)
230 Объявляет — UBehaviorTreeComponent* BTComp = GetBTComponentForTask(Task);
231 Если (BTComp)
235   Объявляет — const EBTTaskStatus::Type Status = BTComp->GetTaskStatus(this);
236   Вызывает FinishLatentTask(*BTComp, Status == EBTTaskStatus::Aborting ? EBTNodeResult::Aborted : EBTNodeResult::Succeeded)
```

<a id="sym-1158639"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTree.cpp, строка 7 · prototype

```
DEFINE_LOG_CATEGORY(LogBehaviorTree)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1158640"></a>

## UBehaviorTree::UBehaviorTree

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTree.cpp, строка 9 · function

```
UBehaviorTree::UBehaviorTree(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–11

```
9 Инициализирует — : Super(ObjectInitializer)
10 Пустое тело функции.
```

<a id="sym-1158641"></a>

## UBehaviorTree::GetBlackboardAsset

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTree.cpp, строка 13 · function

```
UBlackboardData * UBehaviorTree::GetBlackboardAsset() const
```

AST · строки 13–16

```
15 Возвращает BlackboardAsset
```

<a id="sym-1158642"></a>

## UBehaviorTreeComponent::UBehaviorTreeComponent

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 61 · function

```
UBehaviorTreeComponent::UBehaviorTreeComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 61–83

```
62 Инициализирует — : Super(ObjectInitializer) , SearchData(*this)
65 Записывает в ActiveInstanceIdx значение 0
66 Записывает в bLoopExecution значение false
67 Записывает в bWaitingForLatentAborts значение false
68 Записывает в bRequestedFlowUpdate значение false
69 Записывает в bAutoActivate значение true
70 Записывает в bWantsInitializeComponent значение true
71 Записывает в bIsRunning значение false
72 Записывает в bIsPaused значение false
73 Записывает в SuspendedBranchActions значение EBTBranchAction::None
76 Ветка препроцессора — #if !UE_BUILD_SHIPPING
77   Если (!bAddedEndFrameCallback)
79     Записывает в bAddedEndFrameCallback значение true
80     Вызывает FCoreDelegates::OnEndFrame.AddStatic(&UBehaviorTreeComponent::EndFrame)
```

<a id="sym-1158643"></a>

## UBehaviorTreeComponent::UBehaviorTreeComponent

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 85 · function

```
UBehaviorTreeComponent::UBehaviorTreeComponent(FVTableHelper & Helper)
```

AST · строки 85–90

```
86 Инициализирует — : Super(Helper) , SearchData(*this)
88 Пустое тело функции.
```

<a id="sym-1158644"></a>

## UBehaviorTreeComponent::UninitializeComponent

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 92 · function

```
void UBehaviorTreeComponent::UninitializeComponent()
```

AST · строки 92–110

```
94 Объявляет — UBehaviorTreeManager* BTManager = UBehaviorTreeManager::GetCurrent(GetWorld());
95 Если (BTManager)
97   Вызывает BTManager->RemoveActiveComponent(*this)
100 Если ((SuspendedBranchActions & EBTBranchAction::UninitializeComponent) != EBTBranchAction::None)
102   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("UninitializeComponent queued up"))
103   Вызывает PendingBranchActionRequests.Emplace(nullptr, EBTBranchAction::UninitializeComponent)
105 Иначе
107   Вызывает RemoveAllInstances()
109 Вызывает Super::UninitializeComponent()
```

<a id="sym-1158645"></a>

## UBehaviorTreeComponent::RegisterComponentTickFunctions

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 112 · function

```
void UBehaviorTreeComponent::RegisterComponentTickFunctions(bool bRegister)
```

AST · строки 112–119

```
114 Если (bRegister)
116   Вызывает ScheduleNextTick(0.0f)
118 Вызывает Super::RegisterComponentTickFunctions(bRegister)
```

<a id="sym-1158646"></a>

## UBehaviorTreeComponent::SetComponentTickEnabled

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 121 · function

```
void UBehaviorTreeComponent::SetComponentTickEnabled(bool bEnabled)
```

AST · строки 121–133

```
123 Объявляет — bool bWasEnabled = IsComponentTickEnabled();
124 Вызывает Super::SetComponentTickEnabled(bEnabled)
128 Если (!bWasEnabled && IsComponentTickEnabled())
130   Записывает в bTickedOnce значение false
131   Вызывает ScheduleNextTick(0.0f)
```

<a id="sym-1158647"></a>

## UBehaviorTreeComponent::StartLogic

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 135 · function

```
void UBehaviorTreeComponent::StartLogic()
```

AST · строки 135–159

```
137 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("%s"), ANSI_TO_TCHAR(__FUNCTION__))
139 Если (TreeHasBeenStarted())
141   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("%s: Skipping, logic already started."), ANSI_TO_TCHAR(__FUNCTION__))
142   Завершает вызов без значения
145 Если (TreeStartInfo.IsSet() == false)
147   Записывает в TreeStartInfo.Asset значение DefaultBehaviorTreeAsset
150 Если (TreeStartInfo.IsSet())
152   Записывает в TreeStartInfo.bPendingInitialize значение true
153   Вызывает ProcessPendingInitialize()
155 Иначе
157   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("%s: Could not find BehaviorTree asset to run."), ANSI_TO_TCHAR(__FUNCTION__))
```

<a id="sym-1158648"></a>

## UBehaviorTreeComponent::RestartLogic

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 161 · function

```
void UBehaviorTreeComponent::RestartLogic()
```

AST · строки 161–165

```
163 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("%s"), ANSI_TO_TCHAR(__FUNCTION__))
164 Вызывает RestartTree()
```

<a id="sym-1158649"></a>

## UBehaviorTreeComponent::StopLogic

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 167 · function

```
void UBehaviorTreeComponent::StopLogic(const FString & Reason)
```

AST · строки 167–171

```
169 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Stopping BT, reason: \'%s\'"), *Reason)
170 Вызывает StopTree(EBTStopMode::Safe)
```

<a id="sym-1158650"></a>

## UBehaviorTreeComponent::PauseLogic

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 173 · function

```
void UBehaviorTreeComponent::PauseLogic(const FString & Reason)
```

AST · строки 173–185

```
175 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Execution updates: PAUSED (%s)"), *Reason)
176 Записывает в bIsPaused значение true
178 Если (BlackboardComp)
180   Вызывает BlackboardComp->PauseObserverNotifications()
184 Вызывает StoreDebuggerExecutionStep(EBTExecutionSnap::Regular)
```

<a id="sym-1158651"></a>

## UBehaviorTreeComponent::ResumeLogic

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 187 · function

```
EAILogicResuming::Type UBehaviorTreeComponent::ResumeLogic(const FString & Reason)
```

AST · строки 187–223

```
189 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Execution updates: RESUMED (%s)"), *Reason)
190 Объявляет — const EAILogicResuming::Type SuperResumeResult = Super::ResumeLogic(Reason);
191 Если (!!bIsPaused)
193   Записывает в bIsPaused значение false
194   Вызывает ScheduleNextTick(0.0f)
196   Если (SuperResumeResult == EAILogicResuming::Continue)
198     Если (BlackboardComp)
201       Вызывает BlackboardComp->ResumeObserverNotifications(true)
204     Объявляет — const bool bOutOfNodesPending = PendingExecution.IsSet() && PendingExecution.bOutOfNodes;
205     Если (ExecutionRequest.ExecuteNode || bOutOfNodesPending)
207       Вызывает ScheduleExecutionUpdate()
210     Возвращает EAILogicResuming::Continue
212   Иначе
212     Если (SuperResumeResult == EAILogicResuming::RestartedInstead)
214       Если (BlackboardComp)
217         Вызывает BlackboardComp->ResumeObserverNotifications(false)
222 Возвращает SuperResumeResult
```

<a id="sym-1158652"></a>

## UBehaviorTreeComponent::TreeHasBeenStarted

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 225 · function

```
bool UBehaviorTreeComponent::TreeHasBeenStarted() const
```

AST · строки 225–228

```
227 Возвращает bIsRunning && InstanceStack.Num()
```

<a id="sym-1158653"></a>

## UBehaviorTreeComponent::IsRunning

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 230 · function

```
bool UBehaviorTreeComponent::IsRunning() const
```

AST · строки 230–233

```
232 Возвращает bIsPaused == false && TreeHasBeenStarted() == true
```

<a id="sym-1158654"></a>

## UBehaviorTreeComponent::IsPaused

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 235 · function

```
bool UBehaviorTreeComponent::IsPaused() const
```

AST · строки 235–238

```
237 Возвращает bIsPaused
```

<a id="sym-1158655"></a>

## UBehaviorTreeComponent::StartTree

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 240 · function

```
void UBehaviorTreeComponent::StartTree(UBehaviorTree & Asset,EBTExecutionMode::Type ExecuteMode)
```

AST · строки 240–263

```
243 Объявляет — UBehaviorTree* CurrentRoot = GetRootTree();
245 Если (CurrentRoot == &Asset && TreeHasBeenStarted())
247   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Skipping behavior start request - it's already running"))
248   Завершает вызов без значения
250 Иначе
250   Если (CurrentRoot)
252     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Abandoning behavior %s to start new one (%s)"), *GetNameSafe(CurrentRoot), *Asset.GetName())
256 Вызывает StopTree(EBTStopMode::Safe)
258 Записывает в TreeStartInfo.Asset значение &Asset
259 Записывает в TreeStartInfo.ExecuteMode значение ExecuteMode
260 Записывает в TreeStartInfo.bPendingInitialize значение true
262 Вызывает ProcessPendingInitialize()
```

<a id="sym-1158656"></a>

## UBehaviorTreeComponent::ProcessPendingInitialize

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 265 · function

```
void UBehaviorTreeComponent::ProcessPendingInitialize()
```

AST · строки 265–299

```
267 Если ((SuspendedBranchActions & EBTBranchAction::ProcessPendingInitialize) != EBTBranchAction::None)
269   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("ProcessPendingInitialize(%s) queued up"), *GetNameSafe(TreeStartInfo.Asset))
270   Вызывает PendingBranchActionRequests.Emplace(nullptr, EBTBranchAction::ProcessPendingInitialize)
271   Завершает вызов без значения
274 Вызывает StopTree(EBTStopMode::Safe)
275 Если (bWaitingForLatentAborts)
277   Завершает вызов без значения
281 Вызывает RemoveAllInstances()
283 Записывает в bLoopExecution значение (TreeStartInfo.ExecuteMode == EBTExecutionMode::Looped)
284 Записывает в bIsRunning значение true
286 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
287   Вызывает DebuggerSteps.Reset()
290 Объявляет — UBehaviorTreeManager* BTManager = UBehaviorTreeManager::GetCurrent(GetWorld());
291 Если (BTManager)
293   Вызывает BTManager->AddActiveComponent(*this)
297 Объявляет — const bool bPushed = PushInstance(*TreeStartInfo.Asset);
298 Записывает в TreeStartInfo.bPendingInitialize значение false
```

<a id="sym-1158657"></a>

## UBehaviorTreeComponent::StopTree

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 301 · function

```
void UBehaviorTreeComponent::StopTree(EBTStopMode::Type StopMode)
```

AST · строки 301–446

```
303 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_BehaviorTree_StopTree)
305 Объявляет — const bool bForcedStop = StopMode == EBTStopMode::Forced;
306 Если ((SuspendedBranchActions & EBTBranchAction::StopTree) != EBTBranchAction::None)
308   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Stop tree(%s) queued up"), bForcedStop ? TEXT("Forced") : TEXT("Safe"))
309   Вызывает PendingBranchActionRequests.Emplace(bForcedStop ? EBTBranchAction::StopTree_Forced : EBTBranchAction::StopTree_Safe)
310   Завершает вызов без значения
313 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("StopTree %s, mode:%s"), *GetNameSafe(GetRootTree()), bForcedStop ? TEXT("Forced") : TEXT("Safe"))
314 Объявляет — FBTSuspendBranchActionsScoped ScopedSuspend(*this, EBTBranchAction::All);
315 Если (!bRequestedStop)
317   Записывает в bRequestedStop значение true
319   Цикл — for (int32 InstanceIndex = InstanceStack.Num() - 1; InstanceIndex >= 0; InstanceIndex--)
321     Объявляет — FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
325     Вызывает InstanceInfo.ExecuteOnEachAuxNode([&InstanceInfo, this](const UBTAuxiliaryNode& AuxNode) { uint8* NodeMemory = AuxNode.GetNodeMemory<uint8>(InstanceInfo); AuxNode.WrappedOnCeaseRelevant(*this, NodeMemory); })
331     Вызывает InstanceInfo.ResetActiveAuxNodes()
338     Вызывает InstanceInfo.ExecuteOnEachParallelTask([&InstanceInfo, this](const FBehaviorTreeParallelTask& ParallelTaskInfo, const int32 ParallelIndex) { if (ParallelTaskInfo.Status != EBTTaskStatus::Active) { return; } const UBTTaskNode* CachedTaskNode = ParallelTaskInfo.TaskNode; if (IsValid(CachedTaskNode) == false) { return; } // remove all message observers added by task execution, so they won't interfere with Abort call UnregisterMessageObserversFrom(CachedTaskNode); uint8* NodeMemory = CachedTaskNode->GetNodeMemory<uint8>(InstanceInfo); EBTNodeResult::Type NodeResult = CachedTaskNode->WrappedAbortTask(*this, NodeMemory); UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Parallel task aborted: %s (%s)"), *UBehaviorTreeTypes::DescribeNodeHelper(CachedTaskNode), (NodeResult == EBTNodeResult::InProgress) ? TEXT("in progress") : TEXT("instant")); // mark as pending abort if (NodeResult == EBTNodeResult::InProgress) { const bool bIsValidForStatus = InstanceInfo.IsValidParallelTaskIndex(ParallelIndex) && (ParallelTaskInfo.TaskNode == CachedTaskNode); if (bIsValidForStatus) { InstanceInfo.MarkParallelTaskAsAbortingAt(ParallelIndex); bWaitingForLatentAborts = true; } else { UE_VLOG(GetOwner(), LogBehaviorTree, Warning, TEXT("Parallel task %s was unregistered before completing Abort state!"), *UBehaviorTreeTypes::DescribeNodeHelper(CachedTaskNode)); } } OnTaskFinished(CachedTaskNode, NodeResult); })
381     Если (InstanceInfo.ActiveNodeType == EBTActiveNode::ActiveTask)
383       Объявляет — const UBTTaskNode* TaskNode = Cast<const UBTTaskNode>(InstanceInfo.ActiveNode);
384       Вызывает check(TaskNode != NULL)
387       Вызывает UnregisterMessageObserversFrom(TaskNode)
388       Записывает в InstanceInfo.ActiveNodeType значение EBTActiveNode::AbortingTask
390       Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Abort task: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(TaskNode))
393       Объявляет — uint8* NodeMemory = TaskNode->GetNodeMemory<uint8>(InstanceInfo);
394       Объявляет — EBTNodeResult::Type TaskResult = TaskNode->WrappedAbortTask(*this, NodeMemory);
397       Если (InstanceInfo.ActiveNodeType == EBTActiveNode::AbortingTask)
399         Вызывает OnTaskFinished(TaskNode, TaskResult)
405 Если (bWaitingForLatentAborts)
407   Если (!bForcedStop)
409     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("StopTree is waiting for aborting tasks to finish..."))
410     Завершает вызов без значения
413   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Warning, TEXT("StopTree was forced while waiting for tasks to finish aborting!"))
417 Если (InstanceStack.Num())
419   Объявляет — int32 DeactivatedChildIndex = INDEX_NONE;
420   Объявляет — EBTNodeResult::Type AbortedResult = EBTNodeResult::Aborted;
421   Вызывает DeactivateUpTo(InstanceStack[0].RootNode, 0, AbortedResult, DeactivatedChildIndex)
425 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
427   Объявляет — FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
428   Вызывает InstanceStack[InstanceIndex].Cleanup(*this, EBTMemoryClear::Destroy)
431 Вызывает InstanceStack.Reset()
432 Вызывает TaskMessageObservers.Reset()
433 Вызывает SearchData.Reset()
434 Записывает в ExecutionRequest значение FBTNodeExecutionInfo()
435 Записывает в PendingExecution значение FBTPendingExecutionInfo()
436 Записывает в ActiveInstanceIdx значение 0
439 Записывает в bRequestedFlowUpdate значение false
440 Записывает в bRequestedStop значение false
441 Записывает в bIsRunning значение false
442 Записывает в bWaitingForLatentAborts значение false
445 Вызывает ScheduleNextTick(UE::BehaviorTree::DisableTick)
```

<a id="sym-1158658"></a>

## UBehaviorTreeComponent::StopTree::__anon0a89e3340102

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 326 · function

```
UBehaviorTreeComponent::StopTree::__anon0a89e3340102(const UBTAuxiliaryNode& AuxNode)
```

Лямбда AST · строки 326–329

```
325 Захват лямбды — [&InstanceInfo, this]
327 Объявляет — uint8* NodeMemory = AuxNode.GetNodeMemory<uint8>(InstanceInfo);
328 Вызывает AuxNode.WrappedOnCeaseRelevant(*this, NodeMemory)
```

<a id="sym-1158659"></a>

## UBehaviorTreeComponent::StopTree::__anon0a89e3340202

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 339 · function

```
UBehaviorTreeComponent::StopTree::__anon0a89e3340202(const FBehaviorTreeParallelTask& ParallelTaskInfo, const int32 ParallelIndex)
```

Лямбда AST · строки 339–378

```
338 Захват лямбды — [&InstanceInfo, this]
340 Если (ParallelTaskInfo.Status != EBTTaskStatus::Active)
342   Завершает вызов без значения
345 Объявляет — const UBTTaskNode* CachedTaskNode = ParallelTaskInfo.TaskNode;
346 Если (IsValid(CachedTaskNode) == false)
348   Завершает вызов без значения
352 Вызывает UnregisterMessageObserversFrom(CachedTaskNode)
354 Объявляет — uint8* NodeMemory = CachedTaskNode->GetNodeMemory<uint8>(InstanceInfo);
355 Объявляет — EBTNodeResult::Type NodeResult = CachedTaskNode->WrappedAbortTask(*this, NodeMemory);
357 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Parallel task aborted: %s (%s)"), *UBehaviorTreeTypes::DescribeNodeHelper(CachedTaskNode), (NodeResult == EBTNodeResult::InProgress) ? TEXT("in progress") : TEXT("instant"))
362 Если (NodeResult == EBTNodeResult::InProgress)
364   Объявляет — const bool bIsValidForStatus = InstanceInfo.IsValidParallelTaskIndex(ParallelIndex) && (ParallelTaskInfo.TaskNode == CachedTaskNode);
365   Если (bIsValidForStatus)
367     Вызывает InstanceInfo.MarkParallelTaskAsAbortingAt(ParallelIndex)
368     Записывает в bWaitingForLatentAborts значение true
370   Иначе
372     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Warning, TEXT("Parallel task %s was unregistered before completing Abort state!"), *UBehaviorTreeTypes::DescribeNodeHelper(CachedTaskNode))
377 Вызывает OnTaskFinished(CachedTaskNode, NodeResult)
```

<a id="sym-1158660"></a>

## UBehaviorTreeComponent::RestartTree

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 448 · function

```
void UBehaviorTreeComponent::RestartTree(EBTRestartMode RestartMode)
```

AST · строки 448–490

```
450 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("%s"), ANSI_TO_TCHAR(__FUNCTION__))
452 Если (!bIsRunning)
454   Если (TreeStartInfo.IsSet())
456     Записывает в TreeStartInfo.bPendingInitialize значение true
457     Вызывает ProcessPendingInitialize()
459   Иначе
461     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Warning, TEXT("\tFailed to restart tree logic since it has never been started and it\'s not possible to say which BT asset to use."))
464 Иначе
464   Если (bRequestedStop)
466     Записывает в TreeStartInfo.bPendingInitialize значение true
468   Иначе
468     Если (InstanceStack.Num())
470       Выбор ветви — switch(RestartMode)
472         Ветка EBTRestartMode::ForceReevaluateRootNode
474           Объявляет — FBehaviorTreeInstance& TopInstance = InstanceStack[0];
475           Вызывает RequestExecution(TopInstance.RootNode, 0, TopInstance.RootNode, -1, EBTNodeResult::Aborted)
476           Выходит из ближайшего цикла или switch — break;
478         Ветка EBTRestartMode::CompleteRestart
480           Записывает в TreeStartInfo.Asset значение GetRootTree()
481           Записывает в TreeStartInfo.ExecuteMode значение bLoopExecution ? EBTExecutionMode::Looped : EBTExecutionMode::SingleRun
482           Записывает в TreeStartInfo.bPendingInitialize значение true
483           Вызывает ProcessPendingInitialize()
485           Вызывает StopTree(EBTStopMode::Safe)
486           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1158661"></a>

## UBehaviorTreeComponent::Cleanup

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 492 · function

```
void UBehaviorTreeComponent::Cleanup()
```

AST · строки 492–509

```
494 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_BehaviorTree_Cleanup)
496 Если ((SuspendedBranchActions & EBTBranchAction::Cleanup) != EBTBranchAction::None)
498   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Cleanup queued up"))
499   Вызывает PendingBranchActionRequests.Emplace(nullptr, EBTBranchAction::Cleanup)
500   Завершает вызов без значения
503 Вызывает StopTree(EBTStopMode::Forced)
504 Вызывает RemoveAllInstances()
506 Вызывает KnownInstances.Reset()
507 Вызывает InstanceStack.Reset()
508 Вызывает NodeInstances.Reset()
```

<a id="sym-1158662"></a>

## UBehaviorTreeComponent::HandleMessage

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 511 · function

```
void UBehaviorTreeComponent::HandleMessage(const FAIMessage & Message)
```

AST · строки 511–515

```
513 Вызывает Super::HandleMessage(Message)
514 Вызывает ScheduleNextTick(0.0f)
```

<a id="sym-1158663"></a>

## UBehaviorTreeComponent::OnTaskFinished

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 517 · function

```
void UBehaviorTreeComponent::OnTaskFinished(const UBTTaskNode * TaskNode,EBTNodeResult::Type TaskResult)
```

AST · строки 517–583

```
519 Если (TaskNode == NULL || InstanceStack.Num() == 0 || !IsValidChecked(this))
521   Завершает вызов без значения
524 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Task %s finished: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(TaskNode), *UBehaviorTreeTypes::DescribeNodeResult(TaskResult))
528 Объявляет — UBTCompositeNode* ParentNode = TaskNode->GetParentNode();
529 Объявляет — const int32 TaskInstanceIdx = FindInstanceContainingNode(TaskNode);
530 Если (!InstanceStack.IsValidIndex(TaskInstanceIdx))
532   Завершает вызов без значения
535 Объявляет — uint8* ParentMemory = ParentNode->GetNodeMemory<uint8>(InstanceStack[TaskInstanceIdx]);
537 Вызывает ParentNode->ConditionalNotifyChildExecution(*this, ParentMemory, *TaskNode, TaskResult)
539 Если (TaskResult != EBTNodeResult::InProgress)
541   Вызывает StoreDebuggerSearchStep(TaskNode, IntCastChecked<uint16>(TaskInstanceIdx), TaskResult)
544   Вызывает UnregisterMessageObserversFrom(TaskNode)
547   Объявляет — uint8* TaskMemory = TaskNode->GetNodeMemory<uint8>(InstanceStack[TaskInstanceIdx]);
548   Вызывает TaskNode->WrappedOnTaskFinished(*this, TaskMemory, TaskResult)
551   Если (InstanceStack.IsValidIndex(ActiveInstanceIdx) && InstanceStack[ActiveInstanceIdx].ActiveNode == TaskNode)
553     Объявляет — FBehaviorTreeInstance& ActiveInstance = InstanceStack[ActiveInstanceIdx];
554     Объявляет — const bool bWasAborting = (ActiveInstance.ActiveNodeType == EBTActiveNode::AbortingTask);
555     Записывает в ActiveInstance.ActiveNodeType значение EBTActiveNode::InactiveTask
558     Если (!bWasAborting)
560       Вызывает RequestExecution(TaskResult)
563     Иначе
563       Если (PendingExecution.IsSet())
565         Вызывает ScheduleExecutionUpdate()
568   Иначе
568     Если (TaskResult == EBTNodeResult::Aborted && InstanceStack.IsValidIndex(TaskInstanceIdx) && InstanceStack[TaskInstanceIdx].ActiveNode == TaskNode)
573       Записывает в InstanceStack[TaskInstanceIdx].ActiveNodeType значение EBTActiveNode::InactiveTask
577 Вызывает TrackNewLatentAborts()
579 Если (TreeStartInfo.HasPendingInitialize())
581   Вызывает ProcessPendingInitialize()
```

<a id="sym-1158664"></a>

## UBehaviorTreeComponent::OnTreeFinished

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 585 · function

```
void UBehaviorTreeComponent::OnTreeFinished()
```

AST · строки 585–613

```
587 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Ran out of nodes to check, %s tree."), bLoopExecution ? TEXT("looping") : TEXT("stopping"))
590 Записывает в ActiveInstanceIdx значение 0
591 Вызывает StoreDebuggerExecutionStep(EBTExecutionSnap::OutOfNodes)
593 Если (bLoopExecution && InstanceStack.Num())
597   Объявляет — FBehaviorTreeInstance& TopInstance = InstanceStack[0];
598   Записывает в TopInstance.ActiveNode значение NULL
599   Записывает в TopInstance.ActiveNodeType значение EBTActiveNode::Composite
603   Вызывает UnregisterAuxNodesUpTo(FBTNodeIndex(0, 0))
607   Вызывает RequestExecution(TopInstance.RootNode, 0, TopInstance.RootNode, 0, EBTNodeResult::InProgress)
609 Иначе
611   Вызывает StopTree(EBTStopMode::Safe)
```

<a id="sym-1158665"></a>

## UBehaviorTreeComponent::IsExecutingBranch

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 615 · function

```
bool UBehaviorTreeComponent::IsExecutingBranch(const UBTNode * Node,int32 ChildIndex) const
```

AST · строки 615–634

```
617 Объявляет — const int32 TestInstanceIdx = FindInstanceContainingNode(Node);
618 Если (!InstanceStack.IsValidIndex(TestInstanceIdx) || InstanceStack[TestInstanceIdx].ActiveNode == NULL)
620   Возвращает false
624 Объявляет — const FBehaviorTreeInstance& TestInstance = InstanceStack[TestInstanceIdx];
625 Если (Node == TestInstance.RootNode || Node == TestInstance.ActiveNode)
627   Возвращает true
631 Объявляет — const uint16 ActiveExecutionIndex = TestInstance.ActiveNode->GetExecutionIndex();
632 Объявляет — const uint16 NextChildExecutionIndex = Node->GetParentNode()->GetChildExecutionIndex(ChildIndex + 1);
633 Возвращает (ActiveExecutionIndex >= Node->GetExecutionIndex()) && (ActiveExecutionIndex < NextChildExecutionIndex)
```

<a id="sym-1158666"></a>

## UBehaviorTreeComponent::IsAuxNodeActive

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 636 · function

```
bool UBehaviorTreeComponent::IsAuxNodeActive(const UBTAuxiliaryNode * AuxNode) const
```

AST · строки 636–671

```
638 Если (AuxNode == NULL)
640   Возвращает false
643 Объявляет — const uint16 AuxExecutionIndex = AuxNode->GetExecutionIndex();
644 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
646   Объявляет — const FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
647   Перебор — for (const UBTAuxiliaryNode* TestAuxNode : InstanceInfo.GetActiveAuxNodes())
650     Если (TestAuxNode == AuxNode)
652       Возвращает true
656     Вызывает CA_SUPPRESS(6011)
657     Если (AuxNode->IsInstanced() && TestAuxNode && TestAuxNode->GetExecutionIndex() == AuxExecutionIndex)
659       Объявляет — const uint8* NodeMemory = TestAuxNode->GetNodeMemory<uint8>(InstanceInfo);
660       Объявляет — UBTNode* NodeInstance = TestAuxNode->GetNodeInstance(*this, (uint8*)NodeMemory);
662       Если (NodeInstance == AuxNode)
664         Возвращает true
670 Возвращает false
```

<a id="sym-1158667"></a>

## UBehaviorTreeComponent::IsAuxNodeActive

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 673 · function

```
bool UBehaviorTreeComponent::IsAuxNodeActive(const UBTAuxiliaryNode * AuxNodeTemplate,int32 InstanceIdx) const
```

AST · строки 673–676

```
675 Возвращает InstanceStack.IsValidIndex(InstanceIdx) && InstanceStack[InstanceIdx].GetActiveAuxNodes().Contains(AuxNodeTemplate)
```

<a id="sym-1158668"></a>

## UBehaviorTreeComponent::GetTaskStatus

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 678 · function

```
EBTTaskStatus::Type UBehaviorTreeComponent::GetTaskStatus(const UBTTaskNode * TaskNode) const
```

AST · строки 678–713

```
680 Объявляет — EBTTaskStatus::Type Status = EBTTaskStatus::Inactive;
681 Объявляет — const int32 InstanceIdx = FindInstanceContainingNode(TaskNode);
683 Если (InstanceStack.IsValidIndex(InstanceIdx))
685   Объявляет — const uint16 ExecutionIndex = TaskNode->GetExecutionIndex();
686   Объявляет — const FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIdx];
689   Перебор — for (const FBehaviorTreeParallelTask& ParallelInfo : InstanceInfo.GetParallelTasks())
691     Если (ParallelInfo.TaskNode == TaskNode || (TaskNode->IsInstanced() && ParallelInfo.TaskNode && ParallelInfo.TaskNode->GetExecutionIndex() == ExecutionIndex))
694       Записывает в Status значение ParallelInfo.Status
695       Выходит из ближайшего цикла или switch — break;
699   Если (Status == EBTTaskStatus::Inactive)
701     Если (InstanceInfo.ActiveNode == TaskNode || (TaskNode->IsInstanced() && InstanceInfo.ActiveNode && InstanceInfo.ActiveNode->GetExecutionIndex() == ExecutionIndex))
704       Записывает в Status значение (InstanceInfo.ActiveNodeType == EBTActiveNode::ActiveTask) ? EBTTaskStatus::Active : (InstanceInfo.ActiveNodeType == EBTActiveNode::AbortingTask) ? EBTTaskStatus::Aborting : EBTTaskStatus::Inactive
712 Возвращает Status
```

<a id="sym-1158669"></a>

## UBehaviorTreeComponent::RequestUnregisterAuxNodesInBranch

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 715 · function

```
void UBehaviorTreeComponent::RequestUnregisterAuxNodesInBranch(const UBTCompositeNode * Node)
```

AST · строки 715–730

```
717 Если (!Node)
719   Завершает вызов без значения
722 Если ((SuspendedBranchActions & EBTBranchAction::UnregisterAuxNodes) != EBTBranchAction::None)
724   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("%s, unregister aux nodes in branch queued up"), *UBehaviorTreeTypes::DescribeNodeHelper(Node))
725   Вызывает PendingBranchActionRequests.Emplace(Node, EBTBranchAction::UnregisterAuxNodes)
726   Завершает вызов без значения
729 Вызывает UnregisterAuxNodesInBranch(Node, true/*bApplyImmediately*/)
```

<a id="sym-1158670"></a>

## UBehaviorTreeComponent::DeactivateBranch

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 732 · function

```
void UBehaviorTreeComponent::DeactivateBranch(const UBTDecorator & RequestedBy)
```

AST · строки 732–770

```
734 Если (IsExecutingBranch(&RequestedBy, RequestedBy.GetChildIndex()))
736   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("%s, Branch deactivation resulted in an evaluate branch"), *UBehaviorTreeTypes::DescribeNodeHelper(&RequestedBy))
737   Вызывает EvaluateBranch(RequestedBy)
739 Иначе
739   Если (ensureMsgf(RequestedBy.GetParentNode() && RequestedBy.GetParentNode()->Children.IsValidIndex(RequestedBy.GetChildIndex()), TEXT("The decorator %s does not have a parent or is not a valid child."), *UBehaviorTreeTypes::DescribeNodeHelper(&RequestedBy)))
742     Объявляет — const bool bAbortPending = IsAbortPending();
743     Если (bAbortPending)
747       Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("%s, Branch deactivation resulted in a reevaluation of the parent composite node because the abort was pending"), *UBehaviorTreeTypes::DescribeNodeHelper(&RequestedBy))
748       Объявляет — const int32 InstanceIdx = FindInstanceContainingNode(&RequestedBy);
749       Вызывает RequestExecution(RequestedBy.GetParentNode(), InstanceIdx, &RequestedBy, -1, EBTNodeResult::Aborted)
752     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("%s, Branch deactivation resulted in aux nodes unregistration"), *UBehaviorTreeTypes::DescribeNodeHelper(&RequestedBy))
753     Если (const UBTCompositeNode* BranchRoot = RequestedBy.GetParentNode()->Children[RequestedBy.GetChildIndex()].ChildComposite)
755       Если ((SuspendedBranchActions & EBTBranchAction::UnregisterAuxNodes) != EBTBranchAction::None)
757         Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("%s, unregister aux nodes in branch queued up"), *UBehaviorTreeTypes::DescribeNodeHelper(&RequestedBy))
758         Вызывает PendingBranchActionRequests.Emplace(BranchRoot, EBTBranchAction::UnregisterAuxNodes)
760       Иначе
762         Вызывает UnregisterAuxNodesInBranch(BranchRoot, true/*bApplyImmediately*/)
766   Иначе
768     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Error, TEXT("The decorator %s does not have a parent or is not a valid child."), *UBehaviorTreeTypes::DescribeNodeHelper(&RequestedBy))
```

<a id="sym-1158671"></a>

## UBehaviorTreeComponent::RequestBranchDeactivation

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 772 · function

```
void UBehaviorTreeComponent::RequestBranchDeactivation(const UBTDecorator & RequestedBy)
```

AST · строки 772–782

```
774 Если ((SuspendedBranchActions & EBTBranchAction::DecoratorDeactivate) != EBTBranchAction::None)
776   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("%s, Branch deactivation queued up"), *UBehaviorTreeTypes::DescribeNodeHelper(&RequestedBy))
777   Вызывает PendingBranchActionRequests.Emplace(&RequestedBy, EBTBranchAction::DecoratorDeactivate)
778   Завершает вызов без значения
781 Вызывает DeactivateBranch(RequestedBy)
```

<a id="sym-1158672"></a>

## UBehaviorTreeComponent::SuspendBranchActions

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 784 · function

```
void UBehaviorTreeComponent::SuspendBranchActions(EBTBranchAction BranchActions)
```

AST · строки 784–789

```
786 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, VeryVerbose, TEXT("Suspending branch actions."))
787 Вызывает checkf(SuspendedBranchActions == EBTBranchAction::None, TEXT("This logic does not support re-entrance"))
788 Записывает в SuspendedBranchActions значение BranchActions
```

<a id="sym-1158673"></a>

## UBehaviorTreeComponent::ResumeBranchActions

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 791 · function

```
void UBehaviorTreeComponent::ResumeBranchActions()
```

AST · строки 791–908

```
793 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, VeryVerbose, TEXT("Resuming branch actions."))
794 Вызывает checkf(SuspendedBranchActions != EBTBranchAction::None, TEXT("Expecting SuspendBranchActions() be called before calling resume"))
795 Записывает в SuspendedBranchActions значение EBTBranchAction::None
798 Цикл с условием — while (PendingBranchActionRequests.Num() > 0)
800   Объявляет — TArray<FBranchActionInfo> PendingBranchActionRequestsToProcess(MoveTemp(PendingBranchActionRequests));
801   Вызывает PendingBranchActionRequests.Reset()
802   Перебор — for (const FBranchActionInfo& Info : PendingBranchActionRequestsToProcess)
804     Выбор ветви — switch (Info.Action)
806       Ветка EBTBranchAction::DecoratorEvaluate
808         Объявляет — const UBTDecorator* RequestedBy = CastChecked<UBTDecorator>(Info.Node);
811         Если (!IsAuxNodeActive(RequestedBy))
813           Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Request deactivation skipped because decorator(%s) is not active anymore"), *UBehaviorTreeTypes::DescribeNodeHelper(RequestedBy))
814           Выходит из ближайшего цикла или switch — break;
817         Вызывает EvaluateBranch(*RequestedBy)
818         Выходит из ближайшего цикла или switch — break;
821       Ветка EBTBranchAction::DecoratorActivate_IfNotExecuting
822       Ветка EBTBranchAction::DecoratorActivate_EvenIfExecuting
824         Объявляет — const UBTDecorator* RequestedBy = CastChecked<UBTDecorator>(Info.Node);
827         Если (!IsAuxNodeActive(RequestedBy))
829           Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Request deactivation skipped because decorator(%s) is not active anymore"), *UBehaviorTreeTypes::DescribeNodeHelper(RequestedBy))
830           Выходит из ближайшего цикла или switch — break;
833         Вызывает ActivateBranch(*RequestedBy, Info.Action == EBTBranchAction::DecoratorActivate_EvenIfExecuting /*bForceRequestEvenIfExecuting*/)
834         Выходит из ближайшего цикла или switch — break;
836       Ветка EBTBranchAction::DecoratorDeactivate
838         Объявляет — const UBTDecorator* RequestedBy = CastChecked<UBTDecorator>(Info.Node);
841         Если (!IsAuxNodeActive(RequestedBy))
843           Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Request deactivation skipped because decorator(%s) is not active anymore"), *UBehaviorTreeTypes::DescribeNodeHelper(RequestedBy))
844           Выходит из ближайшего цикла или switch — break;
847         Вызывает DeactivateBranch(*RequestedBy)
848         Выходит из ближайшего цикла или switch — break;
850       Ветка EBTBranchAction::UnregisterAuxNodes
852         Объявляет — const UBTCompositeNode* BranchRoot = CastChecked<UBTCompositeNode>(Info.Node);
853         Вызывает UnregisterAuxNodesInBranch(BranchRoot, true/*bApplyImmediately*/)
854         Выходит из ближайшего цикла или switch — break;
856       Ветка EBTBranchAction::StopTree_Safe
857       Ветка EBTBranchAction::StopTree_Forced
859         Вызывает StopTree(Info.Action == EBTBranchAction::StopTree_Forced ? EBTStopMode::Forced : EBTStopMode::Safe)
860         Выходит из ближайшего цикла или switch — break;
862       Ветка EBTBranchAction::ActiveNodeEvaluate
864         Объявляет — const UBTNode* ActiveNode = GetActiveNode();
865         Если (ActiveNode != Info.Node)
867           Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Request evaluation skipped because node(%s) is not active anymore"), *UBehaviorTreeTypes::DescribeNodeHelper(ActiveNode), *UEnum::GetValueAsString(Info.ContinueWithResult))
868           Выходит из ближайшего цикла или switch — break;
871         Вызывает EvaluateBranch(Info.ContinueWithResult)
872         Выходит из ближайшего цикла или switch — break;
874       Ветка EBTBranchAction::SubTreeEvaluate
876         Объявляет — const UBTCompositeNode* BranchRoot = CastChecked<UBTCompositeNode>(Info.Node);
878         Объявляет — const UBTNode* RootNode = InstanceStack.Num() ? InstanceStack[ActiveInstanceIdx].RootNode : nullptr;
879         Если (RootNode != BranchRoot)
881           Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Sub tree evaluation skipped because node(%s) is not active anymore"), *UBehaviorTreeTypes::DescribeNodeHelper(BranchRoot))
882           Выходит из ближайшего цикла или switch — break;
885         Вызывает RequestExecution(BranchRoot, ActiveInstanceIdx, BranchRoot, 0, EBTNodeResult::InProgress)
886         Выходит из ближайшего цикла или switch — break;
888       Ветка EBTBranchAction::ProcessPendingInitialize
890         Вызывает ProcessPendingInitialize()
891         Выходит из ближайшего цикла или switch — break;
893       Ветка EBTBranchAction::Cleanup
895         Вызывает Cleanup()
896         Выходит из ближайшего цикла или switch — break;
898       Ветка EBTBranchAction::UninitializeComponent
902         Вызывает RemoveAllInstances()
903         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1158674"></a>

## UBehaviorTreeComponent::RequestBranchEvaluation

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 910 · function

```
void UBehaviorTreeComponent::RequestBranchEvaluation(const UBTDecorator & RequestedBy)
```

AST · строки 910–920

```
912 Если ((SuspendedBranchActions & EBTBranchAction::DecoratorEvaluate) != EBTBranchAction::None)
914   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("%s, Branch evaluation queued up"), *UBehaviorTreeTypes::DescribeNodeHelper(&RequestedBy))
915   Вызывает PendingBranchActionRequests.Emplace(&RequestedBy, EBTBranchAction::DecoratorEvaluate)
916   Завершает вызов без значения
919 Вызывает EvaluateBranch(RequestedBy)
```

<a id="sym-1158675"></a>

## UBehaviorTreeComponent::EvaluateBranch

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 922 · function

```
void UBehaviorTreeComponent::EvaluateBranch(const UBTDecorator & RequestedBy)
```

AST · строки 922–974

```
933 Объявляет — EBTFlowAbortMode::Type AbortMode = RequestedBy.GetFlowAbortMode();
934 Если (AbortMode == EBTFlowAbortMode::None)
936   Завершает вызов без значения
939 Объявляет — const int32 InstanceIdx = FindInstanceContainingNode(RequestedBy.GetParentNode());
940 Если (InstanceIdx == INDEX_NONE)
942   Завершает вызов без значения
945 Ветка препроцессора — #if ENABLE_VISUAL_LOG || DO_ENSURE
946   Объявляет — const FBehaviorTreeInstance& ActiveInstance = InstanceStack.Last();
947   Если (ActiveInstance.ActiveNodeType == EBTActiveNode::ActiveTask)
949     Объявляет — EBTNodeRelativePriority RelativePriority = CalculateRelativePriority(&RequestedBy, ActiveInstance.ActiveNode);
951     Если (RelativePriority < EBTNodeRelativePriority::Same)
953       Объявляет — const FString ErrorMsg(FString::Printf(TEXT("%s: decorator %s requesting restart has lower priority than Current Task %s"), ANSI_TO_TCHAR(__FUNCTION__), *UBehaviorTreeTypes::DescribeNodeHelper(&RequestedBy), *UBehaviorTreeTypes::DescribeNodeHelper(ActiveInstance.ActiveNode)));
958       Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Error, TEXT("%s"), *ErrorMsg)
959       Вызывает ensureMsgf(false, TEXT("%s"), *ErrorMsg)
964 Если (AbortMode == EBTFlowAbortMode::Both)
966   Объявляет — const bool bIsExecutingChildNodes = IsExecutingBranch(&RequestedBy, RequestedBy.GetChildIndex());
967   Записывает в AbortMode значение bIsExecutingChildNodes ? EBTFlowAbortMode::Self : EBTFlowAbortMode::LowerPriority
970 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("%s, EvaluateBranch requested a new execution"), *UBehaviorTreeTypes::DescribeNodeHelper(&RequestedBy))
972 Объявляет — EBTNodeResult::Type ContinueResult = (AbortMode == EBTFlowAbortMode::Self) ? EBTNodeResult::Failed : EBTNodeResult::Aborted;
973 Вызывает RequestExecution(RequestedBy.GetParentNode(), InstanceIdx, &RequestedBy, RequestedBy.GetChildIndex(), ContinueResult)
```

<a id="sym-1158676"></a>

## UBehaviorTreeComponent::RequestBranchActivation

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 977 · function

```
void UBehaviorTreeComponent::RequestBranchActivation(const UBTDecorator & RequestedBy,const bool bRequestEvenIfExecuting)
```

AST · строки 977–987

```
979 Если ((SuspendedBranchActions & EBTBranchAction::DecoratorActivate) != EBTBranchAction::None)
981   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("%s, Branch activation queued up"), *UBehaviorTreeTypes::DescribeNodeHelper(&RequestedBy))
982   Вызывает PendingBranchActionRequests.Emplace(&RequestedBy, bRequestEvenIfExecuting ? EBTBranchAction::DecoratorActivate_EvenIfExecuting : EBTBranchAction::DecoratorActivate_IfNotExecuting)
983   Завершает вызов без значения
986 Вызывает ActivateBranch(RequestedBy, bRequestEvenIfExecuting)
```

<a id="sym-1158677"></a>

## UBehaviorTreeComponent::ActivateBranch

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 990 · function

```
void UBehaviorTreeComponent::ActivateBranch(const UBTDecorator & RequestedBy,const bool bForceResquestEvenIfExecuting)
```

AST · строки 990–1023

```
992 Объявляет — const int32 InstanceIdx = FindInstanceContainingNode(&RequestedBy);
993 Если (InstanceIdx == INDEX_NONE)
995   Завершает вызов без значения
998 Объявляет — const bool bIsExecutingBranch = IsExecutingBranch(&RequestedBy, RequestedBy.GetChildIndex());
999 Объявляет — const bool bAbortPending = IsAbortPending();
1001 Вызывает checkf(InstanceIdx != FBTNodeIndex::InvalidIndex, TEXT("Index has used the InvalidIndex value!"))
1002 Объявляет — const bool bIsDeactivatingBranchRoot = ExecutionRequest.ContinueWithResult == EBTNodeResult::Failed && ExecutionRequest.SearchStart == FBTNodeIndex(IntCastChecked<uint16>(InstanceIdx), RequestedBy.GetExecutionIndex());
1004 Объявляет — const bool bLogRequestExecution = !bIsExecutingBranch || (bForceResquestEvenIfExecuting || bAbortPending || bIsDeactivatingBranchRoot);
1005 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("%s, ActivateBranch(%s) executingBranch:%d abortPending:%d deactivatingBranchRoot:%d => %s"), *UBehaviorTreeTypes::DescribeNodeHelper(&RequestedBy), bForceResquestEvenIfExecuting ? TEXT("request even if executing") : TEXT("request if not executing"), bIsExecutingBranch ? 1 : 0, bAbortPending ? 1 : 0, bIsDeactivatingBranchRoot ? 1 : 0, bLogRequestExecution ? TEXT("request execution") : TEXT("skip"))
1013 Если (!bIsExecutingBranch)
1016   Вызывает EvaluateBranch(RequestedBy)
1018 Иначе
1018   Если (bForceResquestEvenIfExecuting || bAbortPending || bIsDeactivatingBranchRoot)
1021     Вызывает RequestExecution(RequestedBy.GetParentNode(), InstanceIdx, &RequestedBy, RequestedBy.GetChildIndex(), EBTNodeResult::Aborted)
```

<a id="sym-1158678"></a>

## UBehaviorTreeComponent::CalculateRelativePriority

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1025 · function

```
EBTNodeRelativePriority UBehaviorTreeComponent::CalculateRelativePriority(const UBTNode * NodeA,const UBTNode * NodeB) const
```

AST · строки 1025–1045

```
1027 Объявляет — EBTNodeRelativePriority RelativePriority = EBTNodeRelativePriority::Same;
1029 Если (NodeA != NodeB)
1031   Объявляет — const int32 InstanceIndexA = FindInstanceContainingNode(NodeA);
1032   Объявляет — const int32 InstanceIndexB = FindInstanceContainingNode(NodeB);
1033   Если (InstanceIndexA == InstanceIndexB)
1035     Записывает в RelativePriority значение NodeA->GetExecutionIndex() < NodeB->GetExecutionIndex() ? EBTNodeRelativePriority::Higher : EBTNodeRelativePriority::Lower
1037   Иначе
1039     Записывает в RelativePriority значение (InstanceIndexA != INDEX_NONE && InstanceIndexB != INDEX_NONE) ? (InstanceIndexA < InstanceIndexB ? EBTNodeRelativePriority::Higher : EBTNodeRelativePriority::Lower) : (InstanceIndexA != INDEX_NONE ? EBTNodeRelativePriority::Higher : EBTNodeRelativePriority::Lower)
1044 Возвращает RelativePriority
```

<a id="sym-1158679"></a>

## UBehaviorTreeComponent::RequestBranchEvaluation

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1047 · function

```
void UBehaviorTreeComponent::RequestBranchEvaluation(EBTNodeResult::Type ContinueWithResult)
```

AST · строки 1047–1065

```
1051 Если (ContinueWithResult == EBTNodeResult::Aborted || ContinueWithResult == EBTNodeResult::InProgress)
1053   Завершает вызов без значения
1056 Если ((SuspendedBranchActions & EBTBranchAction::ActiveNodeEvaluate) != EBTBranchAction::None)
1058   Объявляет — const UBTNode* ActiveNode = GetActiveNode();
1059   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Request evaluation queued up for node(%s) with result(%s)"), *UBehaviorTreeTypes::DescribeNodeHelper(ActiveNode), *UEnum::GetValueAsString(ContinueWithResult))
1060   Вызывает PendingBranchActionRequests.Emplace(ActiveNode, ContinueWithResult, EBTBranchAction::ActiveNodeEvaluate)
1061   Завершает вызов без значения
1064 Вызывает EvaluateBranch(ContinueWithResult)
```

<a id="sym-1158680"></a>

## UBehaviorTreeComponent::EvaluateBranch

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1067 · function

```
void UBehaviorTreeComponent::EvaluateBranch(EBTNodeResult::Type ContinueWithResult)
```

AST · строки 1067–1080

```
1069 Если (InstanceStack.IsValidIndex(ActiveInstanceIdx))
1071   Объявляет — const FBehaviorTreeInstance& ActiveInstance = InstanceStack[ActiveInstanceIdx];
1072   Объявляет — UBTCompositeNode* ExecuteParent = (ActiveInstance.ActiveNode == NULL) ? ActiveInstance.RootNode.Get() : (ActiveInstance.ActiveNodeType == EBTActiveNode::Composite) ? (UBTCompositeNode*)ActiveInstance.ActiveNode.Get() : ActiveInstance.ActiveNode->GetParentNode();
1076   Вызывает RequestExecution(ExecuteParent, InstanceStack.Num() - 1, ActiveInstance.ActiveNode ? ActiveInstance.ActiveNode : ActiveInstance.RootNode, -1, ContinueWithResult, false)
```

<a id="sym-1158681"></a>

## FindCommonParent

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1082 · function

```
void FindCommonParent(const TArray<FBehaviorTreeInstance> & Instances,const TArray<FBehaviorTreeInstanceId> & KnownInstances,const UBTCompositeNode * InNodeA,uint16 InstanceIdxA,const UBTCompositeNode * InNodeB,uint16 InstanceIdxB,const UBTCompositeNode * & CommonParentNode,uint16 & CommonInstanceIdx)
```

AST · строки 1082–1142

```
1088 Записывает в CommonInstanceIdx значение (InstanceIdxA <= InstanceIdxB) ? InstanceIdxA : InstanceIdxB
1090 Объявляет — const UBTCompositeNode* NodeA = (CommonInstanceIdx == InstanceIdxA) ? InNodeA : Instances[CommonInstanceIdx].ActiveNode->GetParentNode();
1091 Объявляет — const UBTCompositeNode* NodeB = (CommonInstanceIdx == InstanceIdxB) ? InNodeB : Instances[CommonInstanceIdx].ActiveNode->GetParentNode();
1094 Если (!NodeA && CommonInstanceIdx != InstanceIdxA)
1096   Записывает в NodeA значение Instances[CommonInstanceIdx].RootNode
1098 Если (!NodeB && CommonInstanceIdx != InstanceIdxB)
1100   Записывает в NodeB значение Instances[CommonInstanceIdx].RootNode
1104 Если (!NodeA || !NodeB)
1106   Объявляет — FString AssetAName = Instances.IsValidIndex(InstanceIdxA) && KnownInstances.IsValidIndex(Instances[InstanceIdxA].InstanceIdIndex) ? GetNameSafe(KnownInstances[Instances[InstanceIdxA].InstanceIdIndex].TreeAsset) : TEXT("unknown");
1107   Объявляет — FString AssetBName = Instances.IsValidIndex(InstanceIdxB) && KnownInstances.IsValidIndex(Instances[InstanceIdxB].InstanceIdIndex) ? GetNameSafe(KnownInstances[Instances[InstanceIdxB].InstanceIdIndex].TreeAsset) : TEXT("unknown");
1108   Объявляет — FString AssetCName = Instances.IsValidIndex(CommonInstanceIdx) && KnownInstances.IsValidIndex(Instances[CommonInstanceIdx].InstanceIdIndex) ? GetNameSafe(KnownInstances[Instances[CommonInstanceIdx].InstanceIdIndex].TreeAsset) : TEXT("unknown");
1110   Вызывает UE_LOGF(LogBehaviorTree, Fatal, "Fatal error in FindCommonParent() call.\nInNodeA: %ls, InstanceIdxA: %d (%ls), NodeA: %ls\nInNodeB: %ls, InstanceIdxB: %d (%ls), NodeB: %ls\nCommonInstanceIdx: %d (%ls), ActiveNode: %ls%ls", *UBehaviorTreeTypes::DescribeNodeHelper(InNodeA), InstanceIdxA, *AssetAName, *UBehaviorTreeTypes::DescribeNodeHelper(NodeA), *UBehaviorTreeTypes::DescribeNodeHelper(InNodeB), InstanceIdxB, *AssetBName, *UBehaviorTreeTypes::DescribeNodeHelper(NodeB), CommonInstanceIdx, *AssetCName, *UBehaviorTreeTypes::DescribeNodeHelper(Instances[CommonInstanceIdx].ActiveNode), (Instances[CommonInstanceIdx].ActiveNode == Instances[CommonInstanceIdx].RootNode) ? TEXT(" (root)") : TEXT(""))
1116   Завершает вызов без значения
1120 Объявляет — int32 NodeADepth = NodeA->GetTreeDepth();
1121 Объявляет — int32 NodeBDepth = NodeB->GetTreeDepth();
1123 Цикл с условием — while (NodeADepth > NodeBDepth)
1125   Записывает в NodeA значение NodeA->GetParentNode()
1126   Записывает в NodeADepth значение NodeA->GetTreeDepth()
1129 Цикл с условием — while (NodeBDepth > NodeADepth)
1131   Записывает в NodeB значение NodeB->GetParentNode()
1132   Записывает в NodeBDepth значение NodeB->GetTreeDepth()
1135 Цикл с условием — while (NodeA != NodeB)
1137   Записывает в NodeA значение NodeA->GetParentNode()
1138   Записывает в NodeB значение NodeB->GetParentNode()
1141 Записывает в CommonParentNode значение NodeA
```

<a id="sym-1158682"></a>

## UBehaviorTreeComponent::ScheduleExecutionUpdate

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1144 · function

```
void UBehaviorTreeComponent::ScheduleExecutionUpdate()
```

AST · строки 1144–1150

```
1146 Вызывает ScheduleNextTick(0.0f)
1148 Вызывает ensureMsgf(!UE::BehaviorTree::bEnsureOnScheduleExecutionUpdateWithInvalidExecutionRequest || PendingExecution.IsSet() || ExecutionRequest.ExecuteNode, TEXT("Expecting either a pending execution or an execution node in the request."))
1149 Записывает в bRequestedFlowUpdate значение true
```

<a id="sym-1158683"></a>

## UBehaviorTreeComponent::RequestExecution

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1152 · function

```
void UBehaviorTreeComponent::RequestExecution(const UBTCompositeNode * RequestedOn,const int32 InstanceIdx,const UBTNode * RequestedBy,const int32 RequestedByChildIndex,const EBTNodeResult::Type ContinueWithResult,const bool bStoreForDebugger)
```

AST · строки 1152–1455

```
1155 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_BehaviorTree_SearchTime)
1156 Ветка препроцессора — #if !UE_BUILD_SHIPPING // Disable in shipping builds
1158   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(BehaviorTreeSearch)
1160   Объявляет — FScopedSwitchedCountedDurationTimer ScopedSwitchedCountedDurationTimer(FrameSearchTime, NumSearchTimeCalls, CVarBTRecordFrameSearchTimes.GetValueOnGameThread() != 0);
1163 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Execution request by %s (result: %s)"), *UBehaviorTreeTypes::DescribeNodeHelper(RequestedBy), *UBehaviorTreeTypes::DescribeNodeResult(ContinueWithResult))
1167 Если (!bIsRunning || !InstanceStack.IsValidIndex(ActiveInstanceIdx) || (GetOwner() && GetOwner()->IsPendingKillPending()))
1169   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> skip: tree is not running"))
1170   Завершает вызов без значения
1173 Объявляет — const bool bOutOfNodesPending = PendingExecution.IsSet() && PendingExecution.bOutOfNodes;
1174 Если (bOutOfNodesPending)
1176   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> skip: tree ran out of nodes on previous restart and needs to process it first"))
1177   Завершает вызов без значения
1180 Вызывает checkf(InstanceIdx != FBTNodeIndex::InvalidIndex, TEXT("Index has used the InvalidIndex value!"))
1181 Объявляет — const uint16 InstanceIdxUint16 = IntCastChecked<uint16>(InstanceIdx);
1183 Объявляет — const bool bSwitchToHigherPriority = (ContinueWithResult == EBTNodeResult::Aborted);
1184 Объявляет — const bool bAlreadyHasRequest = (ExecutionRequest.ExecuteNode != NULL);
1185 Объявляет — const UBTNode* DebuggerNode = bStoreForDebugger ? RequestedBy : NULL;
1187 Объявляет — FBTNodeIndex ExecutionIdx;
1188 Записывает в ExecutionIdx.InstanceIndex значение InstanceIdxUint16
1189 Записывает в ExecutionIdx.ExecutionIndex значение RequestedBy->GetExecutionIndex()
1190 Объявляет — uint16 LastExecutionIndex = MAX_uint16;
1193 Если (SuspendedBranchActions != EBTBranchAction::None)
1195   Если ((SuspendedBranchActions & ~(EBTBranchAction::Changing_Topology_Actions)) != EBTBranchAction::None)
1197     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Warning, TEXT("Caller should be converted to new Evaluate/Activate/DeactivateBranch API instead of using this RequestExecution directly"))
1200   Перебор — for (const FBranchActionInfo& Info : PendingBranchActionRequests)
1202     Объявляет — const UBTCompositeNode* BranchRoot = nullptr;
1203     Выбор ветви — switch (Info.Action)
1205       Ветка EBTBranchAction::DecoratorDeactivate
1206         Если (const UBTDecorator* Decorator = Cast<UBTDecorator>(Info.Node))
1209           Если (Decorator->GetParentNode() && Decorator->GetParentNode()->Children.IsValidIndex(Decorator->GetChildIndex()))
1211             Записывает в BranchRoot значение Decorator->GetParentNode()->Children[Decorator->GetChildIndex()].ChildComposite
1214         Выходит из ближайшего цикла или switch — break;
1215       Ветка EBTBranchAction::UnregisterAuxNodes
1216         Если (const UBTCompositeNode* CompNode = Cast<UBTCompositeNode>(Info.Node))
1218           Записывает в BranchRoot значение CompNode
1220         Выходит из ближайшего цикла или switch — break;
1223     Если (BranchRoot)
1225       Объявляет — const int32 BranchRootInstanceIdx = FindInstanceContainingNode(BranchRoot);
1226       Если (BranchRootInstanceIdx != INDEX_NONE)
1228         Вызывает checkf(BranchRootInstanceIdx != FBTNodeIndex::InvalidIndex, TEXT("Index has used the InvalidIndex value!"))
1229         Объявляет — const uint16 BranchRootInstanceIdxUint16 = IntCastChecked<uint16>(BranchRootInstanceIdx);
1231         Объявляет — FBTNodeIndexRange Range( FBTNodeIndex(BranchRootInstanceIdxUint16, BranchRoot->GetExecutionIndex()), FBTNodeIndex(BranchRootInstanceIdxUint16, BranchRoot->GetLastExecutionIndex()));
1232         Если (Range.Contains(ExecutionIdx))
1234           Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> skip: request by %s(%s) is in deactivated branch %s(%s) and was deactivated by %s"), *UBehaviorTreeTypes::DescribeNodeHelper(RequestedBy), *ExecutionIdx.Describe(), *UBehaviorTreeTypes::DescribeNodeHelper(BranchRoot), *Range.Describe(), *UBehaviorTreeTypes::DescribeNodeHelper(Info.Node))
1235           Завершает вызов без значения
1241 Иначе
1243   Вызывает checkf(PendingBranchActionRequests.Num() == 0, TEXT("All pending branches should have been flushed before requesting an execution"))
1246 Если (bSwitchToHigherPriority && RequestedByChildIndex >= 0)
1248   Записывает в ExecutionIdx.ExecutionIndex значение RequestedOn->GetChildExecutionIndex(RequestedByChildIndex, EBTChildIndex::FirstNode)
1251   Записывает в LastExecutionIndex значение RequestedOn->GetChildExecutionIndex(RequestedByChildIndex + 1, EBTChildIndex::FirstNode)
1254 Объявляет — const FBTNodeIndex SearchEnd(InstanceIdxUint16, LastExecutionIndex);
1257 Если (bAlreadyHasRequest && ExecutionRequest.SearchStart.TakesPriorityOver(ExecutionIdx))
1259   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> skip: already has request with higher priority"))
1260   Вызывает StoreDebuggerRestart(DebuggerNode, InstanceIdxUint16, true)
1263   Если (bSwitchToHigherPriority)
1265     Если (ExecutionRequest.SearchEnd.IsSet() && ExecutionRequest.SearchEnd.TakesPriorityOver(SearchEnd))
1267       Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> expanding end of search range!"))
1268       Записывает в ExecutionRequest.SearchEnd значение SearchEnd
1271   Иначе
1273     Если (ExecutionRequest.SearchEnd.IsSet())
1275       Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> removing limit from end of search range!"))
1276       Записывает в ExecutionRequest.SearchEnd значение FBTNodeIndex()
1280   Завершает вызов без значения
1285 Если (SearchData.bFilterOutRequestFromDeactivatedBranch || bWaitingForLatentAborts)
1288   Если (SearchData.SearchRootNode != ExecutionIdx && SearchData.SearchRootNode.TakesPriorityOver(ExecutionIdx) && SearchData.DeactivatedBranchStart.IsSet())
1290     Вызывает ensureMsgf(SearchData.DeactivatedBranchStart.InstanceIndex == SearchData.DeactivatedBranchEnd.InstanceIndex, TEXT("Deactivated branch should always be in the same instance."))
1291     Если (ExecutionIdx.InstanceIndex > SearchData.DeactivatedBranchStart.InstanceIndex)
1293       Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> skip: node index %s in a deactivated instance [%s..%s[ (applying search data for %s)"), *ExecutionIdx.Describe(), *SearchData.DeactivatedBranchStart.Describe(), *SearchData.DeactivatedBranchEnd.Describe(), *SearchData.SearchRootNode.Describe())
1295       Вызывает StoreDebuggerRestart(DebuggerNode, InstanceIdxUint16, false)
1296       Завершает вызов без значения
1298     Иначе
1298       Если (ExecutionIdx.InstanceIndex == SearchData.DeactivatedBranchStart.InstanceIndex && ExecutionIdx.ExecutionIndex >= SearchData.DeactivatedBranchStart.ExecutionIndex && ExecutionIdx.ExecutionIndex < SearchData.DeactivatedBranchEnd.ExecutionIndex)
1302         Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> skip: node index %s in a deactivated branch [%s..%s[ (applying search data for %s)"), *ExecutionIdx.Describe(), *SearchData.DeactivatedBranchStart.Describe(), *SearchData.DeactivatedBranchEnd.Describe(), *SearchData.SearchRootNode.Describe())
1304         Вызывает StoreDebuggerRestart(DebuggerNode, InstanceIdxUint16, false)
1305         Завершает вызов без значения
1311 Если (bSwitchToHigherPriority)
1315   Объявляет — const bool bShouldCheckDecorators = (RequestedByChildIndex >= 0) && !IsExecutingBranch(RequestedBy, RequestedByChildIndex);
1316   Объявляет — const bool bCanExecute = !bShouldCheckDecorators || RequestedOn->DoDecoratorsAllowExecution(*this, InstanceIdx, RequestedByChildIndex);
1317   Если (!bCanExecute)
1319     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> skip: decorators are not allowing execution"))
1320     Вызывает StoreDebuggerRestart(DebuggerNode, InstanceIdxUint16, false)
1321     Завершает вызов без значения
1325   Объявляет — const UBTCompositeNode* CurrentNode = ExecutionRequest.ExecuteNode;
1326   Объявляет — uint16 CurrentInstanceIdx = ExecutionRequest.ExecuteInstanceIdx;
1327   Если (ExecutionRequest.ExecuteNode == NULL)
1329     Объявляет — FBehaviorTreeInstance& ActiveInstance = InstanceStack[ActiveInstanceIdx];
1330     Записывает в CurrentNode значение (ActiveInstance.ActiveNode == NULL) ? ActiveInstance.RootNode.Get() : (ActiveInstance.ActiveNodeType == EBTActiveNode::Composite) ? (UBTCompositeNode*)ActiveInstance.ActiveNode.Get() : ActiveInstance.ActiveNode->GetParentNode()
1334     Записывает в CurrentInstanceIdx значение ActiveInstanceIdx
1337   Если (ExecutionRequest.ExecuteNode != RequestedOn)
1339     Объявляет — const UBTCompositeNode* CommonParent = NULL;
1340     Объявляет — uint16 CommonInstanceIdx = MAX_uint16;
1342     Вызывает FindCommonParent(InstanceStack, KnownInstances, RequestedOn, InstanceIdxUint16, CurrentNode, CurrentInstanceIdx, CommonParent, CommonInstanceIdx)
1345     Объявляет — int32 ItInstanceIdx = InstanceIdx;
1346     Цикл — for (const UBTCompositeNode* It = RequestedOn; It && It != CommonParent;)
1348       Объявляет — const UBTCompositeNode* ParentNode = It->GetParentNode();
1349       Объявляет — int32 ChildIdx = INDEX_NONE;
1351       Если (ParentNode == nullptr)
1354         Если (ItInstanceIdx > 0)
1356           Операция — ItInstanceIdx--
1357           Объявляет — UBTNode* SubtreeTaskNode = InstanceStack[ItInstanceIdx].ActiveNode;
1358           Записывает в ParentNode значение SubtreeTaskNode->GetParentNode()
1359           Записывает в ChildIdx значение ParentNode->GetChildIndex(*SubtreeTaskNode)
1361         Иначе
1364           Выходит из ближайшего цикла или switch — break;
1367       Иначе
1369         Записывает в ChildIdx значение ParentNode->GetChildIndex(*It)
1372       Объявляет — const bool bCanExecuteTest = ParentNode->DoDecoratorsAllowExecution(*this, ItInstanceIdx, ChildIdx);
1373       Если (!bCanExecuteTest)
1375         Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> skip: decorators are not allowing execution"))
1376         Вызывает StoreDebuggerRestart(DebuggerNode, InstanceIdxUint16, false)
1377         Завершает вызов без значения
1380       Записывает в It значение ParentNode
1383     Записывает в ExecutionRequest.ExecuteNode значение CommonParent
1384     Записывает в ExecutionRequest.ExecuteInstanceIdx значение CommonInstanceIdx
1387 Иначе
1390   Объявляет — const bool bShouldCheckDecorators = RequestedOn->Children.IsValidIndex(RequestedByChildIndex) && (RequestedOn->Children[RequestedByChildIndex].DecoratorOps.Num() > 0) && RequestedBy->IsA(UBTDecorator::StaticClass());
1394   Объявляет — const bool bCanExecute = bShouldCheckDecorators && RequestedOn->DoDecoratorsAllowExecution(*this, InstanceIdx, RequestedByChildIndex);
1395   Если (bCanExecute)
1397     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> skip: decorators are still allowing execution"))
1398     Вызывает StoreDebuggerRestart(DebuggerNode, InstanceIdxUint16, false)
1399     Завершает вызов без значения
1402   Записывает в ExecutionRequest.ExecuteNode значение RequestedOn
1403   Записывает в ExecutionRequest.ExecuteInstanceIdx значение InstanceIdxUint16
1407 Вызывает StoreDebuggerRestart(DebuggerNode, InstanceIdxUint16, true)
1411 Если ((!bAlreadyHasRequest && bSwitchToHigherPriority) || (ExecutionRequest.SearchEnd.IsSet() && ExecutionRequest.SearchEnd.TakesPriorityOver(SearchEnd)))
1414   Вызывает UE_CVLOG(bAlreadyHasRequest, GetOwner(), LogBehaviorTree, Log, TEXT("%s"), (SearchEnd.ExecutionIndex < MAX_uint16) ? TEXT("> expanding end of search range!") : TEXT("> removing limit from end of search range!"))
1415   Записывает в ExecutionRequest.SearchEnd значение SearchEnd
1418 Записывает в ExecutionRequest.SearchStart значение ExecutionIdx
1419 Записывает в ExecutionRequest.ContinueWithResult значение ContinueWithResult
1420 Записывает в ExecutionRequest.bTryNextChild значение !bSwitchToHigherPriority
1421 Записывает в ExecutionRequest.bIsRestart значение (RequestedBy != GetActiveNode())
1422 Вызывает PendingExecution.Lock()
1426 Если (SearchData.bSearchInProgress)
1428   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> aborting current task search!"))
1429   Записывает в SearchData.bPostponeSearch значение true
1435 Объявляет — const bool bIsActiveNodeAborting = InstanceStack.Num() && InstanceStack.Last().ActiveNodeType == EBTActiveNode::AbortingTask;
1436 Объявляет — const bool bInvalidateCurrentSearch = bWaitingForLatentAborts || bIsActiveNodeAborting;
1437 Объявляет — const bool bScheduleNewSearch = !bWaitingForLatentAborts;
1439 Если (bInvalidateCurrentSearch)
1443   Если (ExecutionRequest.SearchEnd.IsSet())
1445     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> removing limit from end of search range because of request during task abortion!"))
1446     Записывает в ExecutionRequest.SearchEnd значение FBTNodeIndex()
1448   Вызывает RollbackSearchChanges()
1451 Если (bScheduleNewSearch)
1453   Вызывает ScheduleExecutionUpdate()
```

<a id="sym-1158684"></a>

## UBehaviorTreeComponent::ApplySearchUpdatesImpl

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1457 · function

```
void UBehaviorTreeComponent::ApplySearchUpdatesImpl(const TArray<FBehaviorTreeSearchUpdate> & UpdateList,int32 NewNodeExecutionIndex,bool bPostUpdate,bool bAllowTaskUpdates)
```

AST · строки 1457–1582

```
1459 Цикл — for (int32 Index = 0; Index < UpdateList.Num(); Index++)
1461   Объявляет — const FBehaviorTreeSearchUpdate& UpdateInfo = UpdateList[Index];
1463   Если (UpdateInfo.bPostUpdate != bPostUpdate)
1465     Переходит к следующей итерации — continue;
1468   Если (!InstanceStack.IsValidIndex(UpdateInfo.InstanceIndex))
1470     Переходит к следующей итерации — continue;
1475   Объявляет — TGuardValue GuardActiveInstanceIndex(ActiveInstanceIdx, UpdateInfo.InstanceIndex);
1477   Объявляет — FBehaviorTreeInstance& UpdateInstance = InstanceStack[UpdateInfo.InstanceIndex];
1478   Объявляет — int32 ParallelTaskIdx = INDEX_NONE;
1479   Объявляет — bool bIsComponentActive = false;
1481   Если (UpdateInfo.AuxNode)
1483     Записывает в bIsComponentActive значение UpdateInstance.GetActiveAuxNodes().Contains(UpdateInfo.AuxNode)
1485   Иначе
1485     Если (bAllowTaskUpdates && UpdateInfo.TaskNode)
1487       Записывает в ParallelTaskIdx значение UpdateInstance.GetParallelTasks().IndexOfByKey(UpdateInfo.TaskNode)
1488       Записывает в bIsComponentActive значение (ParallelTaskIdx != INDEX_NONE && UpdateInstance.GetParallelTasks()[ParallelTaskIdx].Status == EBTTaskStatus::Active)
1490     Иначе
1492       Переходит к следующей итерации — continue;
1495   Объявляет — const UBTNode* UpdateNode = UpdateInfo.AuxNode ? (const UBTNode*)UpdateInfo.AuxNode : (const UBTNode*)UpdateInfo.TaskNode;
1496   Вызывает checkSlow(UpdateNode)
1498   Если ((UpdateInfo.Mode == EBTNodeUpdateMode::Remove && !bIsComponentActive) || (UpdateInfo.Mode == EBTNodeUpdateMode::Add && (bIsComponentActive || UpdateNode->GetExecutionIndex() > NewNodeExecutionIndex)))
1501     Записывает в UpdateInfo.bApplySkipped значение true
1502     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Skipping: %s for %s: %s (already in the right state)"), *UBehaviorTreeTypes::DescribeNodeUpdateMode(UpdateInfo.Mode), UpdateInfo.AuxNode ? TEXT("auxiliary node") : TEXT("parallel's main task"), *UBehaviorTreeTypes::DescribeNodeHelper(UpdateNode))
1507     Переходит к следующей итерации — continue;
1510   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Applying: %s for %s: %s"), *UBehaviorTreeTypes::DescribeNodeUpdateMode(UpdateInfo.Mode), UpdateInfo.AuxNode ? TEXT("auxiliary node") : TEXT("parallel's main task"), *UBehaviorTreeTypes::DescribeNodeHelper(UpdateNode))
1515   Если (UpdateInfo.AuxNode)
1519     Если (bLoopExecution && UpdateInfo.AuxNode->GetMyNode() == InstanceStack[0].RootNode && UpdateInfo.AuxNode->IsA(UBTService::StaticClass()))
1522       Если (UpdateInfo.Mode == EBTNodeUpdateMode::Remove || InstanceStack[0].GetActiveAuxNodes().Contains(UpdateInfo.AuxNode))
1525         Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("> skip [looped execution]"))
1526         Переходит к следующей итерации — continue;
1530     Объявляет — uint8* NodeMemory = (uint8*)UpdateNode->GetNodeMemory<uint8>(UpdateInstance);
1531     Если (UpdateInfo.Mode == EBTNodeUpdateMode::Remove)
1533       Вызывает UpdateInstance.RemoveFromActiveAuxNodes(*this, UpdateInfo.AuxNode)
1534       Вызывает UpdateInfo.AuxNode->WrappedOnCeaseRelevant(*this, NodeMemory)
1536     Иначе
1538       Вызывает UpdateInstance.AddToActiveAuxNodes(*this, UpdateInfo.AuxNode)
1539       Вызывает UpdateInfo.AuxNode->WrappedOnBecomeRelevant(*this, NodeMemory)
1542   Иначе
1542     Если (UpdateInfo.TaskNode)
1544       Если (UpdateInfo.Mode == EBTNodeUpdateMode::Remove)
1547         Вызывает UnregisterMessageObserversFrom(UpdateInfo.TaskNode)
1549         Объявляет — uint8* NodeMemory = (uint8*)UpdateNode->GetNodeMemory<uint8>(UpdateInstance);
1550         Объявляет — EBTNodeResult::Type NodeResult = UpdateInfo.TaskNode->WrappedAbortTask(*this, NodeMemory);
1552         Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Parallel task aborted: %s (%s)"), *UBehaviorTreeTypes::DescribeNodeHelper(UpdateInfo.TaskNode), (NodeResult == EBTNodeResult::InProgress) ? TEXT("in progress") : TEXT("instant"))
1557         Объявляет — const bool bStillValid = InstanceStack.IsValidIndex(UpdateInfo.InstanceIndex) && InstanceStack[UpdateInfo.InstanceIndex].GetParallelTasks().IsValidIndex(ParallelTaskIdx) && InstanceStack[UpdateInfo.InstanceIndex].GetParallelTasks()[ParallelTaskIdx] == UpdateInfo.TaskNode;
1561         Если (bStillValid)
1564           Если (NodeResult == EBTNodeResult::InProgress)
1566             Вызывает UpdateInstance.MarkParallelTaskAsAbortingAt(ParallelTaskIdx)
1567             Записывает в bWaitingForLatentAborts значение true
1570           Вызывает OnTaskFinished(UpdateInfo.TaskNode, NodeResult)
1573       Иначе
1575         Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Parallel task: %s added to active list"), *UBehaviorTreeTypes::DescribeNodeHelper(UpdateInfo.TaskNode))
1578         Вызывает UpdateInstance.AddToParallelTasks(FBehaviorTreeParallelTask(UpdateInfo.TaskNode, EBTTaskStatus::Active))
```

<a id="sym-1158685"></a>

## UBehaviorTreeComponent::ApplySearchUpdates

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1584 · function

```
void UBehaviorTreeComponent::ApplySearchUpdates(const TArray<FBehaviorTreeSearchUpdate> & UpdateList,int32 NewNodeExecutionIndex,bool bPostUpdate)
```

Передаёт управление ApplySearchUpdatesImpl с аргументами UpdateList, NewNodeExecutionIndex, bPostUpdate, true. Сам вызов записан как отдельная инструкция.

AST · строки 1584–1587

```
1586 Вызывает ApplySearchUpdatesImpl(UpdateList, NewNodeExecutionIndex, bPostUpdate, true)
```

<a id="sym-1158686"></a>

## UBehaviorTreeComponent::ApplyAllSearchUpdates

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1589 · function

```
void UBehaviorTreeComponent::ApplyAllSearchUpdates(const TArray<FBehaviorTreeSearchUpdate> & UpdateList,int32 NewNodeExecutionIndex,bool bDoPostUpdate,bool bAllowTaskUpdates)
```

AST · строки 1589–1617

```
1591 Объявляет — const int32 NumIterations = bDoPostUpdate ? 2 : 1;
1592 Объявляет — constexpr int32 PostUpdateIter = 1;
1594 Цикл — for (int32 UpdateIter = 0; UpdateIter < NumIterations; ++UpdateIter)
1596   Объявляет — const bool bPostUpdate = UpdateIter == PostUpdateIter;
1598   Вызывает ApplySearchUpdatesImpl(UpdateList, NewNodeExecutionIndex, bPostUpdate, bAllowTaskUpdates)
1601 Ветка препроцессора — #if ENABLE_VISUAL_LOG
1602   Объявляет — auto LogAuxNodes = [this]() { UE_VLOG(GetOwner(), LogBehaviorTree, VeryVerbose, TEXT("Logging All Aux Nodes")); for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++) { FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex]; InstanceInfo.ExecuteOnEachAuxNode([this](const UBTAuxiliaryNode& AuxNode) { UE_VLOG(GetOwner(), LogBehaviorTree, VeryVerbose, TEXT("%s"), *UBehaviorTreeTypes::DescribeNodeHelper(&AuxNode)); }); } };
1615   Вызывает UE_IFVLOG(LogAuxNodes())
```

<a id="sym-1158687"></a>

## UBehaviorTreeComponent::ApplyAllSearchUpdates::__anon0a89e3340302

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1603 · function

```
UBehaviorTreeComponent::ApplyAllSearchUpdates::__anon0a89e3340302()
```

Лямбда AST · строки 1603–1613

```
1602 Захват лямбды — [this]
1604 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, VeryVerbose, TEXT("Logging All Aux Nodes"))
1605 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
1607   Объявляет — FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
1608   Вызывает InstanceInfo.ExecuteOnEachAuxNode([this](const UBTAuxiliaryNode& AuxNode) { UE_VLOG(GetOwner(), LogBehaviorTree, VeryVerbose, TEXT("%s"), *UBehaviorTreeTypes::DescribeNodeHelper(&AuxNode)); })
```

<a id="sym-1158688"></a>

## UBehaviorTreeComponent::ApplyAllSearchUpdates::__anon0a89e3340302::__anon0a89e3340402

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1609 · function

```
UBehaviorTreeComponent::ApplyAllSearchUpdates::__anon0a89e3340302::__anon0a89e3340402(const UBTAuxiliaryNode& AuxNode)
```

Лямбда AST · строки 1609–1611

```
1608 Захват лямбды — [this]
1610 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, VeryVerbose, TEXT("%s"), *UBehaviorTreeTypes::DescribeNodeHelper(&AuxNode))
```

<a id="sym-1158689"></a>

## UBehaviorTreeComponent::TickNewlyAddedAuxNodesHelper

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1619 · function

```
void UBehaviorTreeComponent::TickNewlyAddedAuxNodesHelper()
```

AST · строки 1619–1633

```
1621 Перебор — for (const FBehaviorTreeSearchUpdate& UpdateInfo : SearchData.PendingUpdates)
1623   Если (!UpdateInfo.bApplySkipped && UpdateInfo.Mode == EBTNodeUpdateMode::Add && UpdateInfo.AuxNode && InstanceStack.IsValidIndex(UpdateInfo.InstanceIndex))
1625     Объявляет — FBehaviorTreeInstance& InstanceInfo = InstanceStack[UpdateInfo.InstanceIndex];
1626     Объявляет — uint8* NodeMemory = UpdateInfo.AuxNode->GetNodeMemory<uint8>(InstanceInfo);
1629     Объявляет — float NextNeededDeltaTime = 0.0f;
1630     Вызывает UpdateInfo.AuxNode->WrappedTickNode(*this, NodeMemory, CurrentFrameDeltaTime, NextNeededDeltaTime)
```

<a id="sym-1158690"></a>

## UBehaviorTreeComponent::ApplySearchData

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1635 · function

```
void UBehaviorTreeComponent::ApplySearchData(UBTNode * NewActiveNode)
```

AST · строки 1635–1670

```
1638 Записывает в SearchData.RollbackInstanceIdx значение INDEX_NONE
1639 Записывает в SearchData.RollbackDeactivatedBranchStart значение FBTNodeIndex()
1640 Записывает в SearchData.RollbackDeactivatedBranchEnd значение FBTNodeIndex()
1643 Цикл — for (int32 Idx = 0; Idx < SearchData.PendingNotifies.Num(); Idx++)
1645   Объявляет — const FBehaviorTreeSearchUpdateNotify& NotifyInfo = SearchData.PendingNotifies[Idx];
1646   Если (InstanceStack.IsValidIndex(NotifyInfo.InstanceIndex))
1648     Вызывает InstanceStack[NotifyInfo.InstanceIndex].DeactivationNotify.ExecuteIfBound(*this, NotifyInfo.NodeResult)
1653 Объявляет — const int32 NewNodeExecutionIndex = NewActiveNode ? NewActiveNode->GetExecutionIndex() : 0;
1655 Записывает в SearchData.bFilterOutRequestFromDeactivatedBranch значение true
1657 Вызывает ApplyAllSearchUpdates(SearchData.PendingUpdates, NewNodeExecutionIndex)
1659 Записывает в SearchData.bFilterOutRequestFromDeactivatedBranch значение false
1662 Вызывает TickNewlyAddedAuxNodesHelper()
1666 Вызывает SearchData.PendingUpdates.Reset()
1667 Вызывает SearchData.PendingNotifies.Reset()
1668 Записывает в SearchData.DeactivatedBranchStart значение FBTNodeIndex()
1669 Записывает в SearchData.DeactivatedBranchEnd значение FBTNodeIndex()
```

<a id="sym-1158691"></a>

## UBehaviorTreeComponent::ApplyDiscardedSearch

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1672 · function

```
void UBehaviorTreeComponent::ApplyDiscardedSearch()
```

AST · строки 1672–1696

```
1674 Если (UE::BehaviorTree::bApplyAuxNodesFromFailedSearches)
1677   Объявляет — int32 NewNodeExecutionIdx = 0;
1679   Если (InstanceStack.IsValidIndex(ActiveInstanceIdx))
1681     Объявляет — FBehaviorTreeInstance& BTInstance = InstanceStack[ActiveInstanceIdx];
1683     Записывает в NewNodeExecutionIdx значение BTInstance.ActiveNode ? BTInstance.ActiveNode->GetExecutionIndex() : 0
1686   Вызывает ApplyAllSearchUpdates(/*UpdateList*/ SearchData.PendingUpdates, /*NewNodeExecutionIndex*/ NewNodeExecutionIdx, /*bDoPostUpdate*/ true, /*bAllowTaskUpdates*/ false)
1689   Вызывает TickNewlyAddedAuxNodesHelper()
1692 Вызывает SearchData.PendingUpdates.Reset()
1695 Вызывает SearchData.PendingNotifies.Reset()
```

<a id="sym-1158692"></a>

## UBehaviorTreeComponent::TickComponent

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1698 · function

```
void UBehaviorTreeComponent::TickComponent(float DeltaTime,const ELevelTick TickType,FActorComponentTickFunction * ThisTickFunction)
```

AST с фрагментами · строки 1698–1921

```
1700 Вызывает ensureMsgf(bIsRunning || NextTickDeltaTime != UE::BehaviorTree::DisableTick, TEXT("Tree should never be ticked if it is no longer running"))
1704 Объявляет — const UWorld* World = GetWorld();
1705 Объявляет — const bool bUseWorldDTForCurrentFrame = (ThisTickFunction != nullptr && World != nullptr);
1707 Записывает в CurrentFrameDeltaTime значение bUseWorldDTForCurrentFrame ? World->GetDeltaSeconds() : DeltaTime
1710 Если (bTickedOnce && NextTickDeltaTime == 0.0f && bUseWorldDTForCurrentFrame)
1712   Объявляет — const double CurrentGameTime = World->GetTimeSeconds();
1713   Если (CurrentGameTime - LastRequestedDeltaTimeGameTime - CurrentFrameDeltaTime > KINDA_SMALL_NUMBER)
1715     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Error, TEXT("BT(%llu) expected to be tick next frame, current deltatime(%f) and calculated deltatime(%f)."), GFrameCounter, CurrentFrameDeltaTime, CurrentGameTime - LastRequestedDeltaTimeGameTime)
1721 Обновляет NextTickDeltaTime операцией -= с DeltaTime
1722 Если (NextTickDeltaTime > 0.0f)
1725   Если (ThisTickFunction != nullptr && NextTickDeltaTime > KINDA_SMALL_NUMBER)
1727     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Error, TEXT("BT(%i) did not need to be tick, ask deltatime of %fs got %fs with a diff of %fs."), GFrameCounter, NextTickDeltaTime + AccumulatedTickDeltaTime + DeltaTime, DeltaTime + AccumulatedTickDeltaTime, NextTickDeltaTime)
1729   Обновляет AccumulatedTickDeltaTime операцией += с DeltaTime
1730   Вызывает ScheduleNextTick(NextTickDeltaTime)
1731   Завершает вызов без значения
1734 Обновляет AccumulatedTickDeltaTime операцией += с DeltaTime
1735 Операция — ON_SCOPE_EXIT { AccumulatedTickDeltaTime = 0.0f; }
1740 Записывает в DeltaTime значение AccumulatedTickDeltaTime
1742 Объявляет — const bool bWasTickedOnce = bTickedOnce;
1743 Записывает в bTickedOnce значение true
1745 Объявляет — bool bDoneSomething = MessagesToProcess.Num() > 0;
1746 Вызывает Super::TickComponent(DeltaTime, TickType, ThisTickFunction)
1747 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_Overall)
1748 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_BehaviorTree_Tick)
1749 Ветка препроцессора — #if CSV_PROFILER_STATS
1751   Объявляет — FScopedCsvStatExclusive _ScopedCsvStatExclusive_BehaviorTreeTick(CSVTickStatName);
1754 Вызывает check(IsValidChecked(this))
1755 Объявляет — float NextNeededDeltaTime = UE::BehaviorTree::DisableTick;
1757 Вызывает checkf(PendingBranchActionRequests.Num() == 0, TEXT("Pending branches action requests should always be flushed immediately with the new system"))
1763 Объявляет — FBTSuspendBranchActionsScoped ScopedSuspend(*this, EBTBranchAction::Changing_Topology_Actions);
1764 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
1766   Объявляет — FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
1767   Вызывает InstanceInfo.ExecuteOnEachAuxNode([&InstanceInfo, this, &bDoneSomething, DeltaTime, &NextNeededDeltaTime](const UBTAuxiliaryNode& AuxNode) { uint8* NodeMemory = AuxNode.GetNodeMemory<uint8>(InstanceInfo); SCOPE_CYCLE_UOBJECT(AuxNode, &AuxNode); bDoneSomething |= AuxNode.WrappedTickNode(*this, NodeMemory, DeltaTime, NextNeededDeltaTime); })
1777 Объявляет — const bool bJustFinishedLatentAborts = TrackPendingLatentAborts();
1778 Если (bJustFinishedLatentAborts)
1780   Если (bRequestedStop)
1782     Вызывает StopTree(EBTStopMode::Safe)
1784   Иначе
1787     Если (ExecutionRequest.ExecuteNode)
1789       Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> found valid ExecutionRequest, locking PendingExecution data to force new search!"))
1790       Вызывает PendingExecution.Lock()
1792       Если (ExecutionRequest.SearchEnd.IsSet())
1794         Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("> removing limit from end of search range! [abort done]"))
1795         Записывает в ExecutionRequest.SearchEnd значение FBTNodeIndex()
1799     Вызывает ScheduleExecutionUpdate()
1803 Объявляет — bool bActiveAuxiliaryNodeDTDirty = false;
1804 Если (bRequestedFlowUpdate)
1806   Вызывает ProcessExecutionRequest()
1807   Записывает в bDoneSomething значение true
1810   Записывает в bActiveAuxiliaryNodeDTDirty значение true
1811   Записывает в NextNeededDeltaTime значение UE::BehaviorTree::DisableTick
1814 Если (InstanceStack.Num() > 0 && bIsRunning && !bIsPaused)
1816   Объявляет — FBTSuspendBranchActionsScoped ScopedSuspend(*this, EBTBranchAction::Changing_Topology_Actions);
1819   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
1821     Объявляет — FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
1822     Вызывает InstanceInfo.ExecuteOnEachParallelTask([&InstanceInfo, &bDoneSomething, this, DeltaTime, &NextNeededDeltaTime](const FBehaviorTreeParallelTask& ParallelTaskInfo, const int32 Index) { const UBTTaskNode* ParallelTask = ParallelTaskInfo.TaskNode; SCOPE_CYCLE_UOBJECT(ParallelTask, ParallelTask); uint8* NodeMemory = ParallelTask->GetNodeMemory<uint8>(InstanceInfo); bDoneSomething |= ParallelTask->WrappedTickTask(*this, NodeMemory, DeltaTime, NextNeededDeltaTime); })
1832   Если (InstanceStack.IsValidIndex(ActiveInstanceIdx))
1834     Объявляет — FBehaviorTreeInstance& ActiveInstance = InstanceStack[ActiveInstanceIdx];
1835     Если (ActiveInstance.ActiveNodeType == EBTActiveNode::ActiveTask || ActiveInstance.ActiveNodeType == EBTActiveNode::AbortingTask)
1838       Объявляет — UBTTaskNode* ActiveTask = (UBTTaskNode*)ActiveInstance.ActiveNode;
1839       Объявляет — uint8* NodeMemory = ActiveTask->GetNodeMemory<uint8>(ActiveInstance);
1840       Вызывает SCOPE_CYCLE_UOBJECT(ActiveTask, ActiveTask)
1841       Обновляет bDoneSomething операцией |= с ActiveTask->WrappedTickTask(*this, NodeMemory, DeltaTime, NextNeededDeltaTime)
1846   Если (InstanceStack.IsValidIndex(ActiveInstanceIdx + 1))
1848     Объявляет — FBehaviorTreeInstance& LastInstance = InstanceStack.Last();
1849     Если (LastInstance.ActiveNodeType == EBTActiveNode::AbortingTask)
1851       Объявляет — UBTTaskNode* ActiveTask = (UBTTaskNode*)LastInstance.ActiveNode;
1852       Объявляет — uint8* NodeMemory = ActiveTask->GetNodeMemory<uint8>(LastInstance);
1853       Вызывает SCOPE_CYCLE_UOBJECT(ActiveTask, ActiveTask)
1854       Обновляет bDoneSomething операцией |= с ActiveTask->WrappedTickTask(*this, NodeMemory, DeltaTime, NextNeededDeltaTime)
1860 Если (bActiveAuxiliaryNodeDTDirty)
1862   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num() && NextNeededDeltaTime > 0.0f; InstanceIndex++)
1864     Объявляет — FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
1865     Перебор — for (const UBTAuxiliaryNode* AuxNode : InstanceInfo.GetActiveAuxNodes())
1867       Объявляет — uint8* NodeMemory = AuxNode->GetNodeMemory<uint8>(InstanceInfo);
1868       Объявляет — const float NextNodeNeededDeltaTime = AuxNode->GetNextNeededDeltaTime(*this, NodeMemory);
1869       Если (NextNeededDeltaTime > NextNodeNeededDeltaTime)
1871         Записывает в NextNeededDeltaTime значение NextNodeNeededDeltaTime
1877 Если (bWasTickedOnce && !bDoneSomething)
1879   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Error, TEXT("BT(%i) planned to do something but actually did not."), GFrameCounter)
1881 Вызывает ScheduleNextTick(NextNeededDeltaTime)
1883 Ветка препроцессора — #if DO_ENSURE
1886   Объявляет — static bool bWarnOnce = false;
1887   Если (!bWarnOnce)
1889     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
1891       Объявляет — const FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
1892       Если (!InstanceInfo.ActiveNode)
1894         Выходит из ближайшего цикла или switch — break;
1897       Объявляет — const uint16 ActiveExecutionIdx = InstanceInfo.ActiveNode->GetExecutionIndex();
1898       Перебор — for (const UBTAuxiliaryNode* ActiveAuxNode : InstanceInfo.GetActiveAuxNodes())
1900         Если (ActiveAuxNode->GetExecutionIndex() >= ActiveExecutionIdx)
1902           Объявляет — FString ErrorMsg(FString::Printf(TEXT("%s: leaving the tick of behavior tree with a lower priority active node %s, Current Tasks : "), ANSI_TO_TCHAR(__FUNCTION__), *UBehaviorTreeTypes::DescribeNodeHelper(ActiveAuxNode)));
1906           Цикл — for (int32 ParentInstanceIndex = 0; ParentInstanceIndex <= InstanceIndex; ++ParentInstanceIndex)
1908             Обновляет ErrorMsg операцией += с *UBehaviorTreeTypes::DescribeNodeHelper(InstanceStack[ParentInstanceIndex].ActiveNode)
1909             Обновляет ErrorMsg операцией += с TEXT("\\")
1912           Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Error, TEXT("%s"), *ErrorMsg)
1913           Вызывает ensureMsgf(false, TEXT("%s"), *ErrorMsg)
1914           Записывает в bWarnOnce значение true
1915           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1158693"></a>

## UBehaviorTreeComponent::TickComponent::__anon0a89e3340502

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1768 · function

```
UBehaviorTreeComponent::TickComponent::__anon0a89e3340502(const UBTAuxiliaryNode& AuxNode)
```

Лямбда AST · строки 1768–1772

```
1767 Захват лямбды — [&InstanceInfo, this, &bDoneSomething, DeltaTime, &NextNeededDeltaTime]
1769 Объявляет — uint8* NodeMemory = AuxNode.GetNodeMemory<uint8>(InstanceInfo);
1770 Вызывает SCOPE_CYCLE_UOBJECT(AuxNode, &AuxNode)
1771 Обновляет bDoneSomething операцией |= с AuxNode.WrappedTickNode(*this, NodeMemory, DeltaTime, NextNeededDeltaTime)
```

<a id="sym-1158694"></a>

## UBehaviorTreeComponent::TickComponent::__anon0a89e3340602

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1823 · function

```
UBehaviorTreeComponent::TickComponent::__anon0a89e3340602(const FBehaviorTreeParallelTask& ParallelTaskInfo, const int32 Index)
```

Лямбда AST · строки 1823–1828

```
1822 Захват лямбды — [&InstanceInfo, &bDoneSomething, this, DeltaTime, &NextNeededDeltaTime]
1824 Объявляет — const UBTTaskNode* ParallelTask = ParallelTaskInfo.TaskNode;
1825 Вызывает SCOPE_CYCLE_UOBJECT(ParallelTask, ParallelTask)
1826 Объявляет — uint8* NodeMemory = ParallelTask->GetNodeMemory<uint8>(InstanceInfo);
1827 Обновляет bDoneSomething операцией |= с ParallelTask->WrappedTickTask(*this, NodeMemory, DeltaTime, NextNeededDeltaTime)
```

<a id="sym-1158695"></a>

## UBehaviorTreeComponent::ScheduleNextTick

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1923 · function

```
void UBehaviorTreeComponent::ScheduleNextTick(const float NextNeededDeltaTime)
```

AST · строки 1923–1951

```
1925 Записывает в NextTickDeltaTime значение NextNeededDeltaTime
1926 Если (bRequestedFlowUpdate)
1928   Записывает в NextTickDeltaTime значение 0.0f
1931 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, VeryVerbose, TEXT("BT(%i) schedule next tick %f, asked %f."), GFrameCounter, NextTickDeltaTime, NextNeededDeltaTime)
1932 Если (NextTickDeltaTime == UE::BehaviorTree::DisableTick)
1934   Если (IsComponentTickEnabled())
1936     Вызывает SetComponentTickEnabled(false)
1939 Иначе
1941   Если (!IsComponentTickEnabled())
1943     Вызывает SetComponentTickEnabled(true)
1946   Объявляет — const float FORCE_TICK_INTERVAL_DT = KINDA_SMALL_NUMBER;
1947   Вызывает SetComponentTickIntervalAndCooldown(!bTickedOnce && NextTickDeltaTime < FORCE_TICK_INTERVAL_DT ? FORCE_TICK_INTERVAL_DT : NextTickDeltaTime)
1949 Объявляет — UWorld* MyWorld = GetWorld();
1950 Записывает в LastRequestedDeltaTimeGameTime значение MyWorld ? MyWorld->GetTimeSeconds() : 0.
```

<a id="sym-1158696"></a>

## UBehaviorTreeComponent::ProcessExecutionRequest

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 1953 · function

```
void UBehaviorTreeComponent::ProcessExecutionRequest()
```

AST · строки 1953–2230

```
1955 Записывает в bRequestedFlowUpdate значение false
1956 Если (!IsRegistered() || !InstanceStack.IsValidIndex(ActiveInstanceIdx))
1959   Завершает вызов без значения
1962 Если (bIsPaused)
1964   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Ignoring ProcessExecutionRequest call due to BTComponent still being paused"))
1965   Завершает вызов без значения
1968 Если (bWaitingForLatentAborts)
1970   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Ignoring ProcessExecutionRequest call, aborting task must finish first"))
1971   Завершает вызов без значения
1974 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, VeryVerbose, TEXT("%hs Active Node %s"), __FUNCTION__, *UBehaviorTreeTypes::DescribeNodeHelper(InstanceStack[ActiveInstanceIdx].ActiveNode))
1976 Если (PendingExecution.IsSet())
1978   Вызывает ProcessPendingExecution()
1979   Завершает вызов без значения
1982 Если (ExecutionRequest.ExecuteNode == nullptr)
1984   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Display, TEXT("Ignoring ProcessExecutionRequest call, node to be executed is not set."))
1985   Завершает вызов без значения
1988 Объявляет — bool bIsSearchValid = true;
1989 Записывает в SearchData.RollbackInstanceIdx значение ActiveInstanceIdx
1990 Записывает в SearchData.RollbackDeactivatedBranchStart значение SearchData.DeactivatedBranchStart
1991 Записывает в SearchData.RollbackDeactivatedBranchEnd значение SearchData.DeactivatedBranchEnd
1994 Записывает в SearchData.SearchRootNode значение FBTNodeIndex(ExecutionRequest.ExecuteInstanceIdx, ExecutionRequest.ExecuteNode->GetExecutionIndex())
1996 Объявляет — EBTNodeResult::Type NodeResult = ExecutionRequest.ContinueWithResult;
1997 Объявляет — UBTTaskNode* NextTask = NULL;
2000 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_BehaviorTree_SearchTime)
2002 Ветка препроцессора — #if !UE_BUILD_SHIPPING
2004   Вызывает CSV_SCOPED_TIMING_STAT_EXCLUSIVE(BehaviorTreeSearch)
2006   Объявляет — FScopedSwitchedCountedDurationTimer ScopedSwitchedCountedDurationTimer(FrameSearchTime, NumSearchTimeCalls, CVarBTRecordFrameSearchTimes.GetValueOnGameThread() != 0);
2010 Вызывает CopyInstanceMemoryToPersistent()
2013 Если (InstanceStack[ActiveInstanceIdx].ActiveNode != ExecutionRequest.ExecuteNode)
2015   Объявляет — int32 LastDeactivatedChildIndex = INDEX_NONE;
2016   Объявляет — const bool bDeactivated = DeactivateUpTo(ExecutionRequest.ExecuteNode, ExecutionRequest.ExecuteInstanceIdx, NodeResult, LastDeactivatedChildIndex);
2017   Если (!bDeactivated)
2022     Вызывает BT_SEARCHLOG(SearchData, Error, TEXT("Unable to deactivate up to %s. Active node is %s. All pending updates will be lost!"), *UBehaviorTreeTypes::DescribeNodeHelper(ExecutionRequest.ExecuteNode), *UBehaviorTreeTypes::DescribeNodeHelper(InstanceStack[ActiveInstanceIdx].ActiveNode))
2025     Вызывает SearchData.PendingUpdates.Reset()
2027     Завершает вызов без значения
2029   Иначе
2029     Если (LastDeactivatedChildIndex != INDEX_NONE)
2032       Объявляет — FBTNodeIndex NewDeactivatedBranchStart(ExecutionRequest.ExecuteInstanceIdx, ExecutionRequest.ExecuteNode->GetChildExecutionIndex(LastDeactivatedChildIndex, EBTChildIndex::FirstNode));
2033       Объявляет — FBTNodeIndex NewDeactivatedBranchEnd(ExecutionRequest.ExecuteInstanceIdx, ExecutionRequest.ExecuteNode->GetChildExecutionIndex(LastDeactivatedChildIndex + 1, EBTChildIndex::FirstNode));
2035       Вызывает ensureMsgf(!SearchData.DeactivatedBranchStart.IsSet(), TEXT("There should not have more than one deactivated branch. (Previous start:%s, New start:%s"), *SearchData.DeactivatedBranchStart.Describe(), *NewDeactivatedBranchStart.Describe())
2036       Записывает в SearchData.DeactivatedBranchStart значение NewDeactivatedBranchStart
2037       Вызывает ensureMsgf(!SearchData.DeactivatedBranchEnd.IsSet(), TEXT("There should not have more than one deactivated branch. (Previous end:%s, New end:%s"), *SearchData.DeactivatedBranchEnd.Describe(), *NewDeactivatedBranchEnd.Describe())
2038       Записывает в SearchData.DeactivatedBranchEnd значение NewDeactivatedBranchEnd
2042 Объявляет — FBehaviorTreeInstance& ActiveInstance = InstanceStack[ActiveInstanceIdx];
2043 Объявляет — const UBTCompositeNode* TestNode = ExecutionRequest.ExecuteNode;
2044 Вызывает SearchData.AssignSearchId()
2045 Записывает в SearchData.bPostponeSearch значение false
2046 Записывает в SearchData.bSearchInProgress значение true
2049 Если (ActiveInstance.ActiveNode == NULL)
2051   Записывает в ActiveInstance.ActiveNode значение InstanceStack[ActiveInstanceIdx].RootNode
2052   Вызывает ActiveInstance.RootNode->OnNodeActivation(SearchData)
2053   Вызывает BT_SEARCHLOG(SearchData, Verbose, TEXT("Activated root node: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(ActiveInstance.RootNode))
2057 Если (!ExecutionRequest.bTryNextChild)
2060   Объявляет — const FBTNodeIndex DeactivateIdx(ExecutionRequest.SearchStart.InstanceIndex, ExecutionRequest.SearchStart.ExecutionIndex - 1);
2061   Вызывает UnregisterAuxNodesUpTo(ExecutionRequest.SearchStart.ExecutionIndex ? DeactivateIdx : ExecutionRequest.SearchStart)
2064   Вызывает BT_SEARCHLOG(SearchData, Verbose, TEXT("Reactivate node: %s [restart]"), *UBehaviorTreeTypes::DescribeNodeHelper(TestNode))
2065   Вызывает ExecutionRequest.ExecuteNode->OnNodeRestart(SearchData)
2067   Записывает в SearchData.SearchStart значение ExecutionRequest.SearchStart
2068   Записывает в SearchData.SearchEnd значение ExecutionRequest.SearchEnd
2070   Вызывает BT_SEARCHLOG(SearchData, Verbose, TEXT("Clamping search range: %s .. %s"), *SearchData.SearchStart.Describe(), *SearchData.SearchEnd.Describe())
2073 Иначе
2077   Если (ExecutionRequest.ContinueWithResult == EBTNodeResult::Failed)
2079     Вызывает BT_SEARCHLOG(SearchData, Verbose, TEXT("Unregistering aux nodes up to %s"), *ExecutionRequest.SearchStart.Describe())
2080     Вызывает UnregisterAuxNodesUpTo(ExecutionRequest.SearchStart)
2084   Записывает в SearchData.SearchStart значение FBTNodeIndex()
2085   Записывает в SearchData.SearchEnd значение FBTNodeIndex()
2089 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
2090   Вызывает StoreDebuggerBlackboard(SearchStartBlackboard)
2094 Цикл с условием — while (TestNode && NextTask == NULL)
2096   Вызывает BT_SEARCHLOG(SearchData, Verbose, TEXT("Testing node: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(TestNode))
2097   Объявляет — const int32 ChildBranchIdx = TestNode->FindChildToExecute(SearchData, NodeResult);
2098   Объявляет — const UBTNode* StoreNode = TestNode;
2100   Если (SearchData.bPostponeSearch)
2103     Записывает в TestNode значение NULL
2104     Записывает в bIsSearchValid значение false
2106   Иначе
2106     Если (ChildBranchIdx == BTSpecialChild::ReturnToParent)
2108       Объявляет — const UBTNode* ChildNode = TestNode;
2109       Объявляет — const UBTCompositeNode* PrevTestNode = TestNode;
2110       Записывает в TestNode значение TestNode->GetParentNode()
2113       Если (TestNode == NULL)
2116         Вызывает PrevTestNode->OnNodeDeactivation(SearchData, NodeResult)
2119         Если (ActiveInstanceIdx > 0)
2121           Вызывает StoreDebuggerSearchStep(InstanceStack[ActiveInstanceIdx].ActiveNode, ActiveInstanceIdx, NodeResult)
2122           Вызывает StoreDebuggerRemovedInstance(ActiveInstanceIdx)
2123           Вызывает InstanceStack[ActiveInstanceIdx].DeactivateNodes(SearchData, ActiveInstanceIdx)
2126           Вызывает SearchData.PendingNotifies.Add(FBehaviorTreeSearchUpdateNotify(ActiveInstanceIdx, NodeResult))
2129           Операция — ActiveInstanceIdx--
2131           Вызывает StoreDebuggerSearchStep(InstanceStack[ActiveInstanceIdx].ActiveNode, ActiveInstanceIdx, NodeResult)
2132           Записывает в ChildNode значение InstanceStack[ActiveInstanceIdx].ActiveNode
2133           Записывает в TestNode значение ChildNode->GetParentNode()
2137       Если (TestNode)
2139         Объявляет — const bool bRequestedFromValidInstance = ActiveInstanceIdx <= ExecutionRequest.ExecuteInstanceIdx;
2140         Вызывает TestNode->OnChildDeactivation(SearchData, *ChildNode, NodeResult, bRequestedFromValidInstance)
2143     Иначе
2143       Если (TestNode->Children.IsValidIndex(ChildBranchIdx))
2146         Записывает в NextTask значение TestNode->Children[ChildBranchIdx].ChildTask
2149         Записывает в TestNode значение TestNode->Children[ChildBranchIdx].ChildComposite
2153   Вызывает StoreDebuggerSearchStep(StoreNode, ActiveInstanceIdx, NodeResult)
2157 Если (NextTask)
2159   Объявляет — const FBTNodeIndex NextTaskIdx(ActiveInstanceIdx, NextTask->GetExecutionIndex());
2160   Записывает в bIsSearchValid значение NextTaskIdx.TakesPriorityOver(ExecutionRequest.SearchEnd)
2164   Если (bIsSearchValid && NextTask->ShouldIgnoreRestartSelf())
2166     Объявляет — const bool bIsTaskRunning = InstanceStack[ActiveInstanceIdx].HasActiveNode(NextTaskIdx.ExecutionIndex);
2167     Если (bIsTaskRunning)
2169       Вызывает BT_SEARCHLOG(SearchData, Verbose, TEXT("Task doesn't allow restart and it's already running! Discarding search."))
2170       Записывает в bIsSearchValid значение false
2181 Если (!bIsSearchValid || SearchData.bPostponeSearch)
2183   Вызывает RollbackSearchChanges()
2185   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Search %s, reverted all changes."), !bIsSearchValid ? TEXT("is not valid") : TEXT("will be retried"))
2188 Записывает в SearchData.bSearchInProgress значение false
2192 Если (!SearchData.bPostponeSearch)
2195   Записывает в ExecutionRequest значение FBTNodeExecutionInfo()
2198   Вызывает PendingExecution.Unlock()
2200   Если (bIsSearchValid)
2203     Если (InstanceStack.Last().ActiveNodeType == EBTActiveNode::ActiveTask)
2207       Записывает в SearchData.bFilterOutRequestFromDeactivatedBranch значение true
2209       Вызывает AbortCurrentTask()
2211       Записывает в SearchData.bFilterOutRequestFromDeactivatedBranch значение false
2215     Если (!PendingExecution.IsLocked())
2217       Записывает в PendingExecution.NextTask значение NextTask
2218       Записывает в PendingExecution.bOutOfNodes значение (NextTask == NULL)
2222   Вызывает ProcessPendingExecution()
2224 Иначе
2228   Вызывает ScheduleExecutionUpdate()
```

<a id="sym-1158697"></a>

## UBehaviorTreeComponent::ProcessPendingExecution

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2232 · function

```
void UBehaviorTreeComponent::ProcessPendingExecution()
```

AST · строки 2232–2279

```
2234 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, VeryVerbose, TEXT("%hs"), __FUNCTION__)
2237 Если (bWaitingForLatentAborts || !PendingExecution.IsSet())
2239   Завершает вызов без значения
2242 Объявляет — FBTPendingExecutionInfo SavedInfo = PendingExecution;
2243 Записывает в PendingExecution значение FBTPendingExecutionInfo()
2247 Объявляет — const FBTNodeIndex NextTaskIdx = SavedInfo.NextTask ? FBTNodeIndex(ActiveInstanceIdx, SavedInfo.NextTask->GetExecutionIndex()) : FBTNodeIndex(0, 0);
2248 Вызывает UnregisterAuxNodesUpTo(NextTaskIdx)
2251 Вызывает SuspendBranchActions(EBTBranchAction::All)
2254 Вызывает ApplySearchData(SavedInfo.NextTask)
2257 Если (InstanceStack.Num() > (ActiveInstanceIdx + 1))
2259   Цикл — for (int32 InstanceIndex = ActiveInstanceIdx + 1; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
2261     Вызывает InstanceStack[InstanceIndex].Cleanup(*this, EBTMemoryClear::StoreSubtree)
2264   Вызывает InstanceStack.SetNum(ActiveInstanceIdx + 1)
2269 Если (SavedInfo.NextTask && InstanceStack.IsValidIndex(ActiveInstanceIdx))
2272   Вызывает ExecuteTask(SavedInfo.NextTask)
2274 Иначе
2276   Вызывает ResumeBranchActions()
2277   Вызывает OnTreeFinished()
```

<a id="sym-1158698"></a>

## UBehaviorTreeComponent::RollbackSearchChanges

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2281 · function

```
void UBehaviorTreeComponent::RollbackSearchChanges()
```

AST · строки 2281–2322

```
2283 Если (SearchData.RollbackInstanceIdx >= 0)
2285   Вызывает checkf(SearchData.RollbackInstanceIdx != FBTNodeIndex::InvalidIndex, TEXT("Index has used the InvalidIndex value!"))
2286   Записывает в ActiveInstanceIdx значение IntCastChecked<uint16>(SearchData.RollbackInstanceIdx)
2287   Записывает в SearchData.DeactivatedBranchStart значение SearchData.RollbackDeactivatedBranchStart
2288   Записывает в SearchData.DeactivatedBranchEnd значение SearchData.RollbackDeactivatedBranchEnd
2290   Записывает в SearchData.RollbackInstanceIdx значение INDEX_NONE
2291   Записывает в SearchData.RollbackDeactivatedBranchStart значение FBTNodeIndex()
2292   Записывает в SearchData.RollbackDeactivatedBranchEnd значение FBTNodeIndex()
2294   Если (SearchData.bPreserveActiveNodeMemoryOnRollback)
2296     Цикл — for (int32 Idx = 0; Idx < InstanceStack.Num(); Idx++)
2298       Объявляет — FBehaviorTreeInstance& InstanceData = InstanceStack[Idx];
2299       Объявляет — FBehaviorTreeInstanceId& InstanceInfo = KnownInstances[InstanceData.InstanceIdIndex];
2301       Объявляет — const uint16 NodeMemorySize = InstanceData.ActiveNode ? InstanceData.ActiveNode->GetInstanceMemorySize() : 0;
2302       Если (NodeMemorySize)
2305         Объявляет — const uint8* NodeMemory = InstanceData.ActiveNode->GetNodeMemory<uint8>(InstanceData);
2306         Объявляет — uint8* DestMemory = InstanceInfo.InstanceMemory.GetData() + InstanceData.ActiveNode->GetMemoryOffset();
2308         Вызывает FMemory::Memcpy(DestMemory, NodeMemory, NodeMemorySize)
2311       Вызывает InstanceData.SetInstanceMemory(InstanceInfo.InstanceMemory)
2314   Иначе
2316     Вызывает CopyInstanceMemoryFromPersistent()
2320   Вызывает ApplyDiscardedSearch()
```

<a id="sym-1158699"></a>

## UBehaviorTreeComponent::DeactivateUpTo

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2324 · function

```
bool UBehaviorTreeComponent::DeactivateUpTo(const UBTCompositeNode * Node,uint16 NodeInstanceIdx,EBTNodeResult::Type & NodeResult,int32 & OutLastDeactivatedChildIndex)
```

AST · строки 2324–2388

```
2326 Объявляет — const UBTNode* DeactivatedChild = InstanceStack[ActiveInstanceIdx].ActiveNode;
2327 Объявляет — bool bDeactivateRoot = true;
2329 Если (DeactivatedChild == NULL && ActiveInstanceIdx > NodeInstanceIdx)
2332   Записывает в DeactivatedChild значение InstanceStack[ActiveInstanceIdx].RootNode
2333   Записывает в bDeactivateRoot значение false
2336 Цикл с условием — while (DeactivatedChild)
2338   Объявляет — const UBTCompositeNode* NotifyParent = DeactivatedChild->GetParentNode();
2339   Если (NotifyParent)
2341     Записывает в OutLastDeactivatedChildIndex значение NotifyParent->GetChildIndex(SearchData, *DeactivatedChild)
2342     Объявляет — const bool bRequestedFromValidInstance = ActiveInstanceIdx <= NodeInstanceIdx;
2343     Вызывает NotifyParent->OnChildDeactivation(SearchData, OutLastDeactivatedChildIndex, NodeResult, bRequestedFromValidInstance)
2345     Вызывает BT_SEARCHLOG(SearchData, Verbose, TEXT("Deactivate node: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(DeactivatedChild))
2346     Вызывает StoreDebuggerSearchStep(DeactivatedChild, ActiveInstanceIdx, NodeResult)
2347     Записывает в DeactivatedChild значение NotifyParent
2349   Иначе
2352     Если (bDeactivateRoot)
2354       Вызывает InstanceStack[ActiveInstanceIdx].RootNode->OnNodeDeactivation(SearchData, NodeResult)
2357     Вызывает BT_SEARCHLOG(SearchData, Verbose, TEXT("%s node: %s [leave subtree]"), bDeactivateRoot ? TEXT("Deactivate") : TEXT("Skip over"), *UBehaviorTreeTypes::DescribeNodeHelper(InstanceStack[ActiveInstanceIdx].RootNode))
2362     Записывает в bDeactivateRoot значение true
2365     Если (ActiveInstanceIdx == 0)
2367       Вызывает BT_SEARCHLOG(SearchData, Error, TEXT("Execution path does NOT contain common parent node, restarting tree! AI:%s"), *GetNameSafe(SearchData.OwnerComp.GetOwner()))
2370       Вызывает RestartTree()
2371       Возвращает false
2375     Вызывает SearchData.PendingNotifies.Add(FBehaviorTreeSearchUpdateNotify(ActiveInstanceIdx, NodeResult))
2377     Операция — ActiveInstanceIdx--
2378     Записывает в DeactivatedChild значение InstanceStack[ActiveInstanceIdx].ActiveNode
2381   Если (DeactivatedChild == Node)
2383     Выходит из ближайшего цикла или switch — break;
2387 Возвращает true
```

<a id="sym-1158700"></a>

## UBehaviorTreeComponent::UnregisterAuxNodesUpTo

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2390 · function

```
void UBehaviorTreeComponent::UnregisterAuxNodesUpTo(const FBTNodeIndex & Index)
```

AST · строки 2390–2406

```
2392 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
2394   Объявляет — FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
2395   Перебор — for (const UBTAuxiliaryNode* AuxNode : InstanceInfo.GetActiveAuxNodes())
2398     Объявляет — const uint16 InstanceIndexUint16 = IntCastChecked<uint16>(InstanceIndex);
2399     Объявляет — FBTNodeIndex AuxIdx(InstanceIndexUint16, AuxNode->GetExecutionIndex());
2400     Если (Index.TakesPriorityOver(AuxIdx))
2402       Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(AuxNode, InstanceIndexUint16, EBTNodeUpdateMode::Remove))
```

<a id="sym-1158701"></a>

## UBehaviorTreeComponent::UnregisterAuxNodesInRange

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2408 · function

```
void UBehaviorTreeComponent::UnregisterAuxNodesInRange(const FBTNodeIndex & FromIndex,const FBTNodeIndex & ToIndex)
```

AST · строки 2408–2424

```
2410 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
2412   Объявляет — FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
2413   Перебор — for (const UBTAuxiliaryNode* AuxNode : InstanceInfo.GetActiveAuxNodes())
2416     Объявляет — const uint16 InstanceIndexUint16 = IntCastChecked<uint16>(InstanceIndex);
2417     Объявляет — FBTNodeIndex AuxIdx(InstanceIndexUint16, AuxNode->GetExecutionIndex());
2418     Если (FromIndex.TakesPriorityOver(AuxIdx) && AuxIdx.TakesPriorityOver(ToIndex))
2420       Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(AuxNode, InstanceIndexUint16, EBTNodeUpdateMode::Remove))
```

<a id="sym-1158702"></a>

## UBehaviorTreeComponent::UnregisterAuxNodesInBranch

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2426 · function

```
void UBehaviorTreeComponent::UnregisterAuxNodesInBranch(const UBTCompositeNode * Node,bool bApplyImmediately)
```

AST · строки 2426–2454

```
2428 Объявляет — const int32 InstanceIdx = FindInstanceContainingNode(Node);
2429 Если (InstanceIdx != INDEX_NONE)
2431   Вызывает check(Node)
2433   Вызывает checkf(InstanceIdx != FBTNodeIndex::InvalidIndex, TEXT("Index has used the InvalidIndex value!"))
2434   Объявляет — const uint16 InstanceIdxUint16 = IntCastChecked<uint16>(InstanceIdx);
2436   Объявляет — TArray<FBehaviorTreeSearchUpdate> UpdateListCopy;
2437   Если (bApplyImmediately)
2439     Записывает в UpdateListCopy значение SearchData.PendingUpdates
2440     Вызывает SearchData.PendingUpdates.Reset()
2443   Объявляет — const FBTNodeIndex FromIndex(InstanceIdxUint16, Node->GetExecutionIndex());
2444   Объявляет — const FBTNodeIndex ToIndex(InstanceIdxUint16, Node->GetLastExecutionIndex());
2445   Вызывает UnregisterAuxNodesInRange(FromIndex, ToIndex)
2447   Если (bApplyImmediately)
2449     Объявляет — FBTSuspendBranchActionsScoped ScopedSuspend(*this, EBTBranchAction::All);
2450     Вызывает ApplyAllSearchUpdates(/*UpdateList*/ SearchData.PendingUpdates, /*NewNodeExecutionIndex*/ 0, /*bDoPostUpdate*/ false)
2451     Записывает в SearchData.PendingUpdates значение UpdateListCopy
```

<a id="sym-1158703"></a>

## UBehaviorTreeComponent::ExecuteTask

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2456 · function

```
void UBehaviorTreeComponent::ExecuteTask(UBTTaskNode * TaskNode)
```

AST · строки 2456–2520

```
2458 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_BehaviorTree_ExecutionTime)
2461 Если (!ensure(InstanceStack.IsValidIndex(ActiveInstanceIdx)))
2463   Завершает вызов без значения
2466 Объявляет — FBehaviorTreeInstance& ActiveInstance = InstanceStack[ActiveInstanceIdx];
2469 Перебор — for (UBTService* ServiceNode : TaskNode->Services)
2471   Объявляет — uint8* NodeMemory = (uint8*)ServiceNode->GetNodeMemory<uint8>(ActiveInstance);
2473   Вызывает ActiveInstance.AddToActiveAuxNodes(*this, ServiceNode)
2475   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Activating task service: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(ServiceNode))
2476   Вызывает ServiceNode->WrappedOnBecomeRelevant(*this, NodeMemory)
2480 Перебор — for (UBTService* ServiceNode : TaskNode->Services)
2482   Объявляет — uint8* NodeMemory = (uint8*)ServiceNode->GetNodeMemory<uint8>(ActiveInstance);
2485   Объявляет — float NextNeededDeltaTime = 0.0f;
2486   Вызывает ServiceNode->WrappedTickNode(*this, NodeMemory, CurrentFrameDeltaTime, NextNeededDeltaTime)
2489 Записывает в ActiveInstance.ActiveNode значение TaskNode
2490 Записывает в ActiveInstance.ActiveNodeType значение EBTActiveNode::ActiveTask
2493 Вызывает StoreDebuggerExecutionStep(EBTExecutionSnap::Regular)
2495 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Execute task: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(TaskNode))
2498 Объявляет — uint16 InstanceIdx = ActiveInstanceIdx;
2500 Объявляет — EBTNodeResult::Type TaskResult;
2502 Вызывает SCOPE_CYCLE_UOBJECT(TaskNode, TaskNode)
2503 Объявляет — uint8* NodeMemory = (uint8*)(TaskNode->GetNodeMemory<uint8>(ActiveInstance));
2504 Записывает в TaskResult значение TaskNode->WrappedExecuteTask(*this, NodeMemory)
2508 Объявляет — const UBTNode* ActiveNodeAfterExecution = GetActiveNode();
2509 Если (ActiveNodeAfterExecution == TaskNode)
2512   Вызывает UpdateDebuggerAfterExecution(TaskNode, InstanceIdx)
2514   Вызывает OnTaskFinished(TaskNode, TaskResult)
2519 Вызывает ResumeBranchActions()
```

<a id="sym-1158704"></a>

## UBehaviorTreeComponent::AbortCurrentTask

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2522 · function

```
void UBehaviorTreeComponent::AbortCurrentTask()
```

AST · строки 2522–2551

```
2524 Объявляет — const int32 CurrentInstanceIdx = InstanceStack.Num() - 1;
2525 Объявляет — FBehaviorTreeInstance& CurrentInstance = InstanceStack[CurrentInstanceIdx];
2526 Записывает в CurrentInstance.ActiveNodeType значение EBTActiveNode::AbortingTask
2528 Объявляет — UBTTaskNode* CurrentTask = (UBTTaskNode*)CurrentInstance.ActiveNode;
2531 Вызывает UnregisterMessageObserversFrom(CurrentTask)
2537 Записывает в SearchData.bPreserveActiveNodeMemoryOnRollback значение true
2539 Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Abort task: %s"), *UBehaviorTreeTypes::DescribeNodeHelper(CurrentTask))
2542 Объявляет — uint8* NodeMemory = (uint8*)(CurrentTask->GetNodeMemory<uint8>(CurrentInstance));
2543 Объявляет — EBTNodeResult::Type TaskResult = CurrentTask->WrappedAbortTask(*this, NodeMemory);
2546 Если (CurrentInstance.ActiveNodeType == EBTActiveNode::AbortingTask && CurrentInstanceIdx == (InstanceStack.Num() - 1))
2549   Вызывает OnTaskFinished(CurrentTask, TaskResult)
```

<a id="sym-1158705"></a>

## UBehaviorTreeComponent::RegisterMessageObserver

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2553 · function

```
void UBehaviorTreeComponent::RegisterMessageObserver(const UBTTaskNode * TaskNode,FName MessageType)
```

AST · строки 2553–2570

```
2555 Если (TaskNode)
2557   Объявляет — FBTNodeIndex NodeIdx;
2558   Записывает в NodeIdx.ExecutionIndex значение TaskNode->GetExecutionIndex()
2560   Объявляет — const int32 InstanceIndex = InstanceStack.Num() - 1;
2561   Записывает в NodeIdx.InstanceIndex значение IntCastChecked<uint16>(InstanceIndex)
2563   Вызывает TaskMessageObservers.Add(NodeIdx, FAIMessageObserver::Create(this, MessageType, FOnAIMessage::CreateUObject(const_cast<UBTTaskNode*>(TaskNode), &UBTTaskNode::ReceivedMessage)) )
2567   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Message[%s] observer added for %s"), *MessageType.ToString(), *UBehaviorTreeTypes::DescribeNodeHelper(TaskNode))
```

<a id="sym-1158706"></a>

## UBehaviorTreeComponent::RegisterMessageObserver

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2572 · function

```
void UBehaviorTreeComponent::RegisterMessageObserver(const UBTTaskNode * TaskNode,FName MessageType,FAIRequestID RequestID)
```

AST · строки 2572–2589

```
2574 Если (TaskNode)
2576   Объявляет — FBTNodeIndex NodeIdx;
2577   Записывает в NodeIdx.ExecutionIndex значение TaskNode->GetExecutionIndex()
2579   Объявляет — const int32 InstanceIndex = InstanceStack.Num() - 1;
2580   Записывает в NodeIdx.InstanceIndex значение IntCastChecked<uint16>(InstanceIndex)
2582   Вызывает TaskMessageObservers.Add(NodeIdx, FAIMessageObserver::Create(this, MessageType, RequestID, FOnAIMessage::CreateUObject(const_cast<UBTTaskNode*>(TaskNode), &UBTTaskNode::ReceivedMessage)) )
2586   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Message[%s:%d] observer added for %s"), *MessageType.ToString(), RequestID.GetID(), *UBehaviorTreeTypes::DescribeNodeHelper(TaskNode))
```

<a id="sym-1158707"></a>

## UBehaviorTreeComponent::UnregisterMessageObserversFrom

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2591 · function

```
void UBehaviorTreeComponent::UnregisterMessageObserversFrom(const FBTNodeIndex & TaskIdx)
```

AST · строки 2591–2599

```
2593 Объявляет — const int32 NumRemoved = TaskMessageObservers.Remove(TaskIdx);
2594 Если (NumRemoved)
2596   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Message observers removed for task[%d:%d] (num:%d)"), TaskIdx.InstanceIndex, TaskIdx.ExecutionIndex, NumRemoved)
```

<a id="sym-1158708"></a>

## UBehaviorTreeComponent::UnregisterMessageObserversFrom

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2601 · function

```
void UBehaviorTreeComponent::UnregisterMessageObserversFrom(const UBTTaskNode * TaskNode)
```

AST · строки 2601–2620

```
2603 Если (TaskNode && InstanceStack.Num())
2605   Объявляет — const FBehaviorTreeInstance& ActiveInstance = InstanceStack.Last();
2607   Объявляет — FBTNodeIndex NodeIdx;
2608   Записывает в NodeIdx.ExecutionIndex значение TaskNode->GetExecutionIndex()
2610   Объявляет — const int32 InstanceContainingNodeIdx = FindInstanceContainingNode(TaskNode);
2613   Вызывает checkf(InstanceContainingNodeIdx != FBTNodeIndex::InvalidIndex, TEXT("Index has used the InvalidIndex value!"))
2614   Вызывает checkf(InstanceContainingNodeIdx <= MAX_uint16, TEXT("Narrowing conversion causing loss of data"))
2616   Записывает в NodeIdx.InstanceIndex значение static_cast<uint16>(InstanceContainingNodeIdx)
2618   Вызывает UnregisterMessageObserversFrom(NodeIdx)
```

<a id="sym-1158709"></a>

## UBehaviorTreeComponent::RegisterParallelTask

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2622 · function

```
void UBehaviorTreeComponent::RegisterParallelTask(const UBTTaskNode * TaskNode)
```

AST · строки 2622–2638

```
2624 Если (InstanceStack.IsValidIndex(ActiveInstanceIdx))
2626   Объявляет — FBehaviorTreeInstance& InstanceInfo = InstanceStack[ActiveInstanceIdx];
2627   Вызывает InstanceInfo.AddToParallelTasks(FBehaviorTreeParallelTask(TaskNode, EBTTaskStatus::Active))
2629   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Parallel task: %s added to active list"), *UBehaviorTreeTypes::DescribeNodeHelper(TaskNode))
2632   Если (InstanceInfo.ActiveNode == TaskNode)
2635     Записывает в InstanceInfo.ActiveNodeType значение EBTActiveNode::InactiveTask
```

<a id="sym-1158710"></a>

## UBehaviorTreeComponent::UnregisterParallelTask

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2640 · function

```
void UBehaviorTreeComponent::UnregisterParallelTask(const UBTTaskNode * TaskNode,uint16 InstanceIdx)
```

AST · строки 2640–2659

```
2642 Объявляет — bool bShouldUpdate = false;
2643 Если (InstanceStack.IsValidIndex(InstanceIdx))
2645   Объявляет — FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIdx];
2646   Цикл — for (int32 TaskIndex = InstanceInfo.GetParallelTasks().Num() - 1; TaskIndex >= 0; TaskIndex--)
2648     Если (InstanceInfo.GetParallelTasks()[TaskIndex].TaskNode == TaskNode)
2650       Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Parallel task: %s removed from active list"), *UBehaviorTreeTypes::DescribeNodeHelper(TaskNode))
2653       Вызывает InstanceInfo.RemoveParallelTaskAt(TaskIndex)
2654       Записывает в bShouldUpdate значение true
2655       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1158711"></a>

## UBehaviorTreeComponent::TrackPendingLatentAborts

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2661 · function

```
bool UBehaviorTreeComponent::TrackPendingLatentAborts()
```

AST · строки 2661–2674

```
2664 Если (!bWaitingForLatentAborts)
2666   Возвращает false
2670 Записывает в bWaitingForLatentAborts значение HasActiveLatentAborts()
2673 Возвращает !bWaitingForLatentAborts
```

<a id="sym-1158712"></a>

## UBehaviorTreeComponent::TrackNewLatentAborts

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2676 · function

```
void UBehaviorTreeComponent::TrackNewLatentAborts()
```

AST · строки 2676–2685

```
2679 Если (bWaitingForLatentAborts)
2681   Завершает вызов без значения
2684 Записывает в bWaitingForLatentAborts значение HasActiveLatentAborts()
```

<a id="sym-1158713"></a>

## UBehaviorTreeComponent::HasActiveLatentAborts

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2687 · function

```
bool UBehaviorTreeComponent::HasActiveLatentAborts() const
```

AST · строки 2687–2705

```
2689 Объявляет — bool bHasActiveLatentAborts = InstanceStack.Num() ? (InstanceStack.Last().ActiveNodeType == EBTActiveNode::AbortingTask) : false;
2691 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num() && !bHasActiveLatentAborts; InstanceIndex++)
2693   Объявляет — const FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
2694   Перебор — for (const FBehaviorTreeParallelTask& ParallelInfo : InstanceInfo.GetParallelTasks())
2696     Если (ParallelInfo.Status == EBTTaskStatus::Aborting)
2698       Записывает в bHasActiveLatentAborts значение true
2699       Выходит из ближайшего цикла или switch — break;
2704 Возвращает bHasActiveLatentAborts
```

<a id="sym-1158714"></a>

## UBehaviorTreeComponent::PushInstance

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2707 · function

```
bool UBehaviorTreeComponent::PushInstance(UBehaviorTree & TreeAsset)
```

AST · строки 2707–2799

```
2710 Если (TreeAsset.BlackboardAsset && BlackboardComp && !BlackboardComp->IsCompatibleWith(TreeAsset.BlackboardAsset))
2712   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Warning, TEXT("Failed to execute tree %s: blackboard %s is not compatibile with current: %s!"), *TreeAsset.GetName(), *GetNameSafe(TreeAsset.BlackboardAsset), *GetNameSafe(BlackboardComp->GetBlackboardAsset()))
2715   Возвращает false
2718 Объявляет — UBehaviorTreeManager* BTManager = UBehaviorTreeManager::GetCurrent(GetWorld());
2719 Если (BTManager == NULL)
2721   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Warning, TEXT("Failed to execute tree %s: behavior tree manager not found!"), *TreeAsset.GetName())
2722   Возвращает false
2726 Объявляет — const UBTNode* ActiveNode = GetActiveNode();
2727 Объявляет — const UBTCompositeNode* ActiveParent = ActiveNode ? ActiveNode->GetParentNode() : NULL;
2728 Если (ActiveParent)
2730   Объявляет — uint8* ParentMemory = GetNodeMemory((UBTNode*)ActiveParent, InstanceStack.Num() - 1);
2731   Объявляет — int32 ChildIdx = ActiveNode ? ActiveParent->GetChildIndex(*ActiveNode) : INDEX_NONE;
2733   Объявляет — const bool bIsAllowed = ActiveParent->CanPushSubtree(*this, ParentMemory, ChildIdx);
2734   Если (!bIsAllowed)
2736     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Warning, TEXT("Failed to execute tree %s: parent of active node does not allow it! (%s)"), *TreeAsset.GetName(), *UBehaviorTreeTypes::DescribeNodeHelper(ActiveParent))
2738     Возвращает false
2742 Объявляет — UBTCompositeNode* RootNode = NULL;
2743 Объявляет — uint16 InstanceMemorySize = 0;
2745 Объявляет — const bool bLoaded = BTManager->LoadTree(TreeAsset, RootNode, InstanceMemorySize);
2746 Если (bLoaded)
2748   Объявляет — FBehaviorTreeInstance& NewInstance = InstanceStack.AddDefaulted_GetRef();
2749   Записывает в NewInstance.InstanceIdIndex значение UpdateInstanceId(&TreeAsset, ActiveNode, InstanceStack.Num() - 1)
2750   Записывает в NewInstance.RootNode значение RootNode
2751   Записывает в NewInstance.ActiveNode значение NULL
2752   Записывает в NewInstance.ActiveNodeType значение EBTActiveNode::Composite
2755   Объявляет — FBehaviorTreeInstanceId& InstanceInfo = KnownInstances[NewInstance.InstanceIdIndex];
2756   Объявляет — int32 NodeInstanceIndex = InstanceInfo.FirstNodeInstance;
2757   Объявляет — const bool bFirstTime = (InstanceInfo.InstanceMemory.Num() != InstanceMemorySize);
2758   Если (bFirstTime)
2760     Вызывает InstanceInfo.InstanceMemory.AddZeroed(InstanceMemorySize)
2761     Записывает в InstanceInfo.RootNode значение RootNode
2764   Вызывает NewInstance.SetInstanceMemory(InstanceInfo.InstanceMemory)
2765   Вызывает NewInstance.Initialize(*this, *RootNode, NodeInstanceIndex, bFirstTime ? EBTMemoryInit::Initialize : EBTMemoryInit::RestoreSubtree)
2768   Объявляет — const int32 InstanceIndex = InstanceStack.Num() - 1;
2769   Записывает в ActiveInstanceIdx значение IntCastChecked<uint16>(InstanceIndex)
2772   Цикл — for (int32 ServiceIndex = 0; ServiceIndex < RootNode->Services.Num(); ServiceIndex++)
2774     Объявляет — UBTService* ServiceNode = RootNode->Services[ServiceIndex];
2775     Объявляет — uint8* NodeMemory = (uint8*)ServiceNode->GetNodeMemory<uint8>(InstanceStack[ActiveInstanceIdx]);
2778     Вызывает ServiceNode->NotifyParentActivation(SearchData)
2780     Вызывает InstanceStack[ActiveInstanceIdx].AddToActiveAuxNodes(*this,ServiceNode)
2781     Вызывает ServiceNode->WrappedOnBecomeRelevant(*this, NodeMemory)
2784   Вызывает FBehaviorTreeDelegates::OnTreeStarted.Broadcast(*this, TreeAsset)
2786   Если ((SuspendedBranchActions & EBTBranchAction::SubTreeEvaluate) != EBTBranchAction::None)
2788     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Verbose, TEXT("Evaluate sub tree(%s) root(%s) queued up"), *TreeAsset.GetName(), *UBehaviorTreeTypes::DescribeNodeHelper(RootNode))
2789     Вызывает PendingBranchActionRequests.Emplace(RootNode, EBTBranchAction::SubTreeEvaluate)
2790     Возвращает true
2794   Вызывает RequestExecution(RootNode, ActiveInstanceIdx, RootNode, 0, EBTNodeResult::InProgress)
2795   Возвращает true
2798 Возвращает false
```

<a id="sym-1158715"></a>

## UBehaviorTreeComponent::UpdateInstanceId

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2801 · function

```
uint8 UBehaviorTreeComponent::UpdateInstanceId(UBehaviorTree * TreeAsset,const UBTNode * OriginNode,int32 OriginInstanceIdx)
```

AST · строки 2801–2832

```
2803 Объявляет — FBehaviorTreeInstanceId InstanceId;
2804 Записывает в InstanceId.TreeAsset значение TreeAsset
2808 Объявляет — const uint16 ExecutionIndex = OriginNode ? OriginNode->GetExecutionIndex() : MAX_uint16;
2809 Вызывает InstanceId.Path.Add(ExecutionIndex)
2812 Цикл — for (int32 InstanceIndex = OriginInstanceIdx - 1; InstanceIndex >= 0; InstanceIndex--)
2814   Объявляет — const uint16 ExecutionIndex = InstanceStack[InstanceIndex].ActiveNode ? InstanceStack[InstanceIndex].ActiveNode->GetExecutionIndex() : MAX_uint16;
2815   Вызывает InstanceId.Path.Add(ExecutionIndex)
2819 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < KnownInstances.Num(); InstanceIndex++)
2821   Если (KnownInstances[InstanceIndex] == InstanceId)
2823     Возвращает IntCastChecked<uint8>(InstanceIndex)
2828 Записывает в InstanceId.FirstNodeInstance значение NodeInstances.Num()
2830 Объявляет — const int32 NewIndex = KnownInstances.Add(InstanceId);
2831 Возвращает IntCastChecked<uint8>(NewIndex)
```

<a id="sym-1158716"></a>

## UBehaviorTreeComponent::FindInstanceContainingNode

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2834 · function

```
int32 UBehaviorTreeComponent::FindInstanceContainingNode(const UBTNode * Node) const
```

AST · строки 2834–2865

```
2836 Объявляет — int32 InstanceIdx = INDEX_NONE;
2838 Объявляет — const UBTNode* TemplateNode = FindTemplateNode(Node);
2839 Если (TemplateNode && InstanceStack.Num())
2841   Если (InstanceStack[ActiveInstanceIdx].ActiveNode != TemplateNode)
2843     Объявляет — const UBTNode* RootNode = TemplateNode;
2844     Цикл с условием — while (RootNode->GetParentNode())
2846       Записывает в RootNode значение RootNode->GetParentNode()
2849     Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
2851       Если (InstanceStack[InstanceIndex].RootNode == RootNode)
2853         Записывает в InstanceIdx значение InstanceIndex
2854         Выходит из ближайшего цикла или switch — break;
2858   Иначе
2860     Записывает в InstanceIdx значение ActiveInstanceIdx
2864 Возвращает InstanceIdx
```

<a id="sym-1158717"></a>

## UBehaviorTreeComponent::FindTemplateNode

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2867 · function

```
UBTNode * UBehaviorTreeComponent::FindTemplateNode(const UBTNode * Node) const
```

AST · строки 2867–2913

```
2869 Если (Node == NULL || !Node->IsInstanced() || Node->GetParentNode() == NULL)
2871   Возвращает (UBTNode*)Node
2874 Объявляет — UBTCompositeNode* ParentNode = Node->GetParentNode();
2875 Цикл — for (int32 ChildIndex = 0; ChildIndex < ParentNode->Children.Num(); ChildIndex++)
2877   Объявляет — FBTCompositeChild& ChildInfo = ParentNode->Children[ChildIndex];
2879   Если (ChildInfo.ChildTask)
2881     Если (ChildInfo.ChildTask->GetExecutionIndex() == Node->GetExecutionIndex())
2883       Возвращает ChildInfo.ChildTask
2886     Цикл — for (int32 ServiceIndex = 0; ServiceIndex < ChildInfo.ChildTask->Services.Num(); ServiceIndex++)
2888       Если (ChildInfo.ChildTask->Services[ServiceIndex]->GetExecutionIndex() == Node->GetExecutionIndex())
2890         Возвращает ChildInfo.ChildTask->Services[ServiceIndex]
2895   Цикл — for (int32 DecoratorIndex = 0; DecoratorIndex < ChildInfo.Decorators.Num(); DecoratorIndex++)
2897     Если (ChildInfo.Decorators[DecoratorIndex]->GetExecutionIndex() == Node->GetExecutionIndex())
2899       Возвращает ChildInfo.Decorators[DecoratorIndex]
2904 Цикл — for (int32 ServiceIndex = 0; ServiceIndex < ParentNode->Services.Num(); ServiceIndex++)
2906   Если (ParentNode->Services[ServiceIndex]->GetExecutionIndex() == Node->GetExecutionIndex())
2908     Возвращает ParentNode->Services[ServiceIndex]
2912 Возвращает NULL
```

<a id="sym-1158718"></a>

## UBehaviorTreeComponent::GetNodeMemory

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2915 · function

```
uint8 * UBehaviorTreeComponent::GetNodeMemory(const UBTNode * Node,int32 InstanceIdx) const
```

AST · строки 2915–2919

```
2917 Объявляет — uint8* NodeMemory = InstanceStack.IsValidIndex(InstanceIdx) ? (uint8*)Node->GetNodeMemory<uint8>(InstanceStack[InstanceIdx]) : nullptr;
2918 Возвращает NodeMemory ? NodeMemory : GetNodeMemoryAux(Node, InstanceIdx)
```

<a id="sym-1158719"></a>

## UBehaviorTreeComponent::GetNodeMemoryAux

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2921 · function

```
uint8 * UBehaviorTreeComponent::GetNodeMemoryAux(const UBTNode * Node,int32 InstanceIdx) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2921–2924

```
2923 Возвращает nullptr
```

<a id="sym-1158720"></a>

## UBehaviorTreeComponent::RemoveAllInstances

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2926 · function

```
void UBehaviorTreeComponent::RemoveAllInstances()
```

AST · строки 2926–2958

```
2928 Вызывает ensureMsgf(SuspendedBranchActions == EBTBranchAction::None, TEXT("Cannot remove all instances if some branch actions are suspended!"))
2930 Если (InstanceStack.Num())
2932   Вызывает StopTree(EBTStopMode::Forced)
2935 Если (!ensureMsgf(InstanceStack.Num() == 0, TEXT("Queued stop could not cleanup the instance stack, CurrentRoot(%s), AssetToStart(%s)"), *GetNameSafe(GetRootTree()), *GetNameSafe(TreeStartInfo.Asset)))
2937   Вызывает InstanceStack.Reset()
2940 Объявляет — FBehaviorTreeInstance DummyInstance;
2941 Цикл — for (int32 Idx = 0; Idx < KnownInstances.Num(); Idx++)
2943   Объявляет — const FBehaviorTreeInstanceId& Info = KnownInstances[Idx];
2944   Если (Info.InstanceMemory.Num())
2948     Вызывает DummyInstance.SetInstanceMemory(Info.InstanceMemory)
2949     Записывает в DummyInstance.InstanceIdIndex значение IntCastChecked<uint8>(Idx)
2950     Записывает в DummyInstance.RootNode значение Info.RootNode
2952     Вызывает DummyInstance.Cleanup(*this, EBTMemoryClear::Destroy)
2956 Вызывает KnownInstances.Reset()
2957 Вызывает NodeInstances.Reset()
```

<a id="sym-1158721"></a>

## UBehaviorTreeComponent::CopyInstanceMemoryToPersistent

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2960 · function

```
void UBehaviorTreeComponent::CopyInstanceMemoryToPersistent()
```

AST · строки 2960–2969

```
2962 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
2964   Объявляет — const FBehaviorTreeInstance& InstanceData = InstanceStack[InstanceIndex];
2965   Объявляет — FBehaviorTreeInstanceId& InstanceInfo = KnownInstances[InstanceData.InstanceIdIndex];
2967   Записывает в InstanceInfo.InstanceMemory значение InstanceData.GetInstanceMemory()
```

<a id="sym-1158722"></a>

## UBehaviorTreeComponent::CopyInstanceMemoryFromPersistent

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2971 · function

```
void UBehaviorTreeComponent::CopyInstanceMemoryFromPersistent()
```

AST · строки 2971–2980

```
2973 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
2975   Объявляет — FBehaviorTreeInstance& InstanceData = InstanceStack[InstanceIndex];
2976   Объявляет — const FBehaviorTreeInstanceId& InstanceInfo = KnownInstances[InstanceData.InstanceIdIndex];
2978   Вызывает InstanceData.SetInstanceMemory(InstanceInfo.InstanceMemory)
```

<a id="sym-1158723"></a>

## UBehaviorTreeComponent::GetDebugInfoString

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 2982 · function

```
FString UBehaviorTreeComponent::GetDebugInfoString() const
```

AST · строки 2982–3005

```
2984 Объявляет — FString DebugInfo;
2985 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
2987   Объявляет — const FBehaviorTreeInstance& InstanceData = InstanceStack[InstanceIndex];
2988   Объявляет — const FBehaviorTreeInstanceId& InstanceInfo = KnownInstances[InstanceData.InstanceIdIndex];
2989   Обновляет DebugInfo операцией += с FString::Printf(TEXT("Behavior tree: %s\n"), *GetNameSafe(InstanceInfo.TreeAsset))
2991   Объявляет — UBTNode* Node = InstanceData.ActiveNode;
2992   Объявляет — FString NodeTrace;
2994   Цикл с условием — while (Node)
2996     Объявляет — uint8* NodeMemory = (uint8*)(Node->GetNodeMemory<uint8>(InstanceData));
2997     Записывает в NodeTrace значение FString::Printf(TEXT("  %s\n"), *Node->GetRuntimeDescription(*this, NodeMemory, EBTDescriptionVerbosity::Basic)) + NodeTrace
2998     Записывает в Node значение Node->GetParentNode()
3001   Обновляет DebugInfo операцией += с NodeTrace
3004 Возвращает DebugInfo
```

<a id="sym-1158724"></a>

## UBehaviorTreeComponent::DescribeActiveTasks

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3007 · function

```
FString UBehaviorTreeComponent::DescribeActiveTasks() const
```

AST · строки 3007–3041

```
3009 Объявляет — FString ActiveTask("None");
3010 Если (InstanceStack.Num())
3012   Объявляет — const FBehaviorTreeInstance& LastInstance = InstanceStack.Last();
3013   Если (LastInstance.ActiveNodeType == EBTActiveNode::ActiveTask)
3015     Записывает в ActiveTask значение UBehaviorTreeTypes::DescribeNodeHelper(LastInstance.ActiveNode)
3019 Объявляет — FString ParallelTasks;
3020 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
3022   Объявляет — const FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
3023   Перебор — for (const FBehaviorTreeParallelTask& ParallelInfo : InstanceInfo.GetParallelTasks())
3025     Если (ParallelInfo.Status == EBTTaskStatus::Active)
3027       Обновляет ParallelTasks операцией += с UBehaviorTreeTypes::DescribeNodeHelper(ParallelInfo.TaskNode)
3028       Обновляет ParallelTasks операцией += с TEXT(", ")
3033 Если (ParallelTasks.Len() > 0)
3035   Обновляет ActiveTask операцией += с TEXT(" (")
3036   Обновляет ActiveTask операцией += с ParallelTasks.LeftChop(2)
3037   Обновляет ActiveTask операцией += с TEXT(')')
3040 Возвращает ActiveTask
```

<a id="sym-1158725"></a>

## UBehaviorTreeComponent::DescribeActiveTrees

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3043 · function

```
FString UBehaviorTreeComponent::DescribeActiveTrees() const
```

AST · строки 3043–3054

```
3045 Объявляет — FString Assets;
3046 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
3048   Объявляет — const FBehaviorTreeInstanceId& InstanceInfo = KnownInstances[InstanceStack[InstanceIndex].InstanceIdIndex];
3049   Обновляет Assets операцией += с InstanceInfo.TreeAsset->GetName()
3050   Обновляет Assets операцией += с TEXT(", ")
3053 Возвращает Assets.Len() ? Assets.LeftChop(2) : TEXT("None")
```

<a id="sym-1158726"></a>

## UBehaviorTreeComponent::GetTagCooldownEndTime

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3056 · function

```
double UBehaviorTreeComponent::GetTagCooldownEndTime(FGameplayTag CooldownTag) const
```

AST · строки 3056–3060

```
3058 Объявляет — const double CooldownEndTime = CooldownTagsMap.FindRef(CooldownTag);
3059 Возвращает CooldownEndTime
```

<a id="sym-1158727"></a>

## UBehaviorTreeComponent::AddCooldownTagDuration

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3062 · function

```
void UBehaviorTreeComponent::AddCooldownTagDuration(FGameplayTag CooldownTag,float CooldownDuration,bool bAddToExistingDuration)
```

AST · строки 3062–3078

```
3064 Если (CooldownTag.IsValid())
3066   Объявляет — double* CurrentEndTime = CooldownTagsMap.Find(CooldownTag);
3069   Если (bAddToExistingDuration && (CurrentEndTime != nullptr))
3071     Обновляет *CurrentEndTime операцией += с CooldownDuration
3073   Иначе
3075     Вызывает CooldownTagsMap.Add(CooldownTag, (GetWorld()->GetTimeSeconds() + CooldownDuration))
```

<a id="sym-1158728"></a>

## UBehaviorTreeComponent::SetDynamicSubtree

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3080 · function

```
void UBehaviorTreeComponent::SetDynamicSubtree(FGameplayTag InjectTag,UBehaviorTree * BehaviorAsset)
```

Передаёт управление SetDynamicSubtree с аргументами InjectTag, BehaviorAsset, nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 3080–3083

```
3082 Вызывает SetDynamicSubtree(InjectTag, BehaviorAsset, nullptr)
```

<a id="sym-1158729"></a>

## UBehaviorTreeComponent::SetDynamicSubtree

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3085 · function

```
void UBehaviorTreeComponent::SetDynamicSubtree(FGameplayTag InjectTag,UBehaviorTree * BehaviorAsset,UBTCompositeNode * OptionalStartingNode)
```

AST · строки 3085–3126

```
3087 Объявляет — bool bInjected = false;
3088 Объявляет — auto ReplaceInjectedBehaviorInTask = [InjectTag, BehaviorAsset, this, &bInjected](UBTTaskNode& TaskNode, const FBehaviorTreeInstance& InstanceInfo, int32 InstanceIndex) { UBTTask_RunBehaviorDynamic* SubtreeTask = Cast<UBTTask_RunBehaviorDynamic>(&TaskNode); if (SubtreeTask && SubtreeTask->HasMatchingTag(InjectTag)) { const uint8* NodeMemory = SubtreeTask->GetNodeMemory<uint8>(InstanceInfo); if (UBTTask_RunBehaviorDynamic* InstancedNode = Cast<UBTTask_RunBehaviorDynamic>(SubtreeTask->GetNodeInstance(*this, (uint8*)NodeMemory))) { const bool bAssetChanged = InstancedNode->SetBehaviorAsset(BehaviorAsset); if (bAssetChanged) { UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Replaced subtree in %s with %s (tag: %s)"), *UBehaviorTreeTypes::DescribeNodeHelper(SubtreeTask), *GetNameSafe(BehaviorAsset), *InjectTag.ToString()); bInjected = true; if (InstanceInfo.ActiveNodeType == EBTActiveNode::ActiveTask && SubtreeTask == InstanceInfo.ActiveNode) { UBTCompositeNode* RestartNode = SubtreeTask->GetParentNode(); int32 RestartChildIdx = RestartNode->GetChildIndex(*SubtreeTask); RequestExecution(RestartNode, InstanceIndex, SubtreeTask, RestartChildIdx, EBTNodeResult::Aborted); } } } } };
3113 Если (OptionalStartingNode)
3115   Вызывает ForEachChildTask(*OptionalStartingNode, FindInstanceContainingNode(OptionalStartingNode), ReplaceInjectedBehaviorInTask)
3117 Иначе
3119   Вызывает ForEachChildTask(ReplaceInjectedBehaviorInTask)
3122 Если (!bInjected)
3124   Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Failed to inject subtree %s at tag %s"), *GetNameSafe(BehaviorAsset), *InjectTag.ToString())
```

<a id="sym-1158730"></a>

## UBehaviorTreeComponent::SetDynamicSubtree::__anon0a89e3340702

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3089 · function

```
UBehaviorTreeComponent::SetDynamicSubtree::__anon0a89e3340702(UBTTaskNode& TaskNode, const FBehaviorTreeInstance& InstanceInfo, int32 InstanceIndex)
```

Лямбда AST · строки 3089–3111

```
3088 Захват лямбды — [InjectTag, BehaviorAsset, this, &bInjected]
3090 Объявляет — UBTTask_RunBehaviorDynamic* SubtreeTask = Cast<UBTTask_RunBehaviorDynamic>(&TaskNode);
3091 Если (SubtreeTask && SubtreeTask->HasMatchingTag(InjectTag))
3093   Объявляет — const uint8* NodeMemory = SubtreeTask->GetNodeMemory<uint8>(InstanceInfo);
3094   Если (UBTTask_RunBehaviorDynamic* InstancedNode = Cast<UBTTask_RunBehaviorDynamic>(SubtreeTask->GetNodeInstance(*this, (uint8*)NodeMemory)))
3096     Объявляет — const bool bAssetChanged = InstancedNode->SetBehaviorAsset(BehaviorAsset);
3097     Если (bAssetChanged)
3099       Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Log, TEXT("Replaced subtree in %s with %s (tag: %s)"), *UBehaviorTreeTypes::DescribeNodeHelper(SubtreeTask), *GetNameSafe(BehaviorAsset), *InjectTag.ToString())
3101       Записывает в bInjected значение true
3102       Если (InstanceInfo.ActiveNodeType == EBTActiveNode::ActiveTask && SubtreeTask == InstanceInfo.ActiveNode)
3104         Объявляет — UBTCompositeNode* RestartNode = SubtreeTask->GetParentNode();
3105         Объявляет — int32 RestartChildIdx = RestartNode->GetChildIndex(*SubtreeTask);
3106         Вызывает RequestExecution(RestartNode, InstanceIndex, SubtreeTask, RestartChildIdx, EBTNodeResult::Aborted)
```

<a id="sym-1158731"></a>

## UBehaviorTreeComponent::ForEachChildTask

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3128 · function

```
void UBehaviorTreeComponent::ForEachChildTask(TFunctionRef<void (class UBTTaskNode &,const FBehaviorTreeInstance &,int32 InstanceIndex)> Functor)
```

AST · строки 3128–3135

```
3130 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
3132   Объявляет — const FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
3133   Вызывает ForEachChildTask(*InstanceInfo.RootNode, InstanceIndex, Functor)
```

<a id="sym-1158732"></a>

## UBehaviorTreeComponent::ForEachChildTask

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3137 · function

```
void UBehaviorTreeComponent::ForEachChildTask(UBTCompositeNode & StartNode,int32 InstanceIndex,TFunctionRef<void (UBTTaskNode &,const FBehaviorTreeInstance &,int32 InstanceIndex)> Functor)
```

AST · строки 3137–3159

```
3139 Если (!InstanceStack.IsValidIndex(InstanceIndex))
3141   Завершает вызов без значения
3144 Цикл — for (int32 Idx = 0; Idx < StartNode.Children.Num(); Idx++)
3146   Объявляет — const FBTCompositeChild& ChildInfo = StartNode.Children[Idx];
3147   Если (ChildInfo.ChildComposite)
3149     Вызывает ForEachChildTask(*ChildInfo.ChildComposite, InstanceIndex, Functor)
3151   Иначе
3153     Если (ChildInfo.ChildTask)
3155       Вызывает Functor(*ChildInfo.ChildTask, InstanceStack[InstanceIndex], InstanceIndex)
```

<a id="sym-1158733"></a>

## UBehaviorTreeComponent::DescribeSelfToVisLog

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3162 · function

```
void UBehaviorTreeComponent::DescribeSelfToVisLog(FVisualLogEntry * Snapshot) const
```

AST · строки 3162–3236

```
3164 Если (!IsValidChecked(this))
3166   Завершает вызов без значения
3169 Вызывает Super::DescribeSelfToVisLog(Snapshot)
3171 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
3173   Объявляет — const FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIndex];
3174   Объявляет — const FBehaviorTreeInstanceId& InstanceId = KnownInstances[InstanceInfo.InstanceIdIndex];
3176   Объявляет — FVisualLogStatusCategory StatusCategory;
3177   Записывает в StatusCategory.Category значение FString::Printf(TEXT("BehaviorTree %d (asset: %s)"), InstanceIndex, *GetNameSafe(InstanceId.TreeAsset))
3179   Если (InstanceInfo.GetActiveAuxNodes().Num() > 0)
3181     Объявляет — FString ObserversDesc;
3182     Перебор — for (const UBTAuxiliaryNode* AuxNode : InstanceInfo.GetActiveAuxNodes())
3184       Обновляет ObserversDesc операцией += с FString::Printf(TEXT("%d. %s: %s\n"), AuxNode->GetExecutionIndex(), *AuxNode->GetNodeName(), *AuxNode->GetStaticDescription())
3186     Вызывает StatusCategory.Add(TEXT("Observers"), ObserversDesc)
3189   Объявляет — TArray<FString> Descriptions;
3190   Объявляет — UBTNode* Node = InstanceInfo.ActiveNode;
3191   Цикл с условием — while (Node)
3193     Объявляет — uint8* NodeMemory = (uint8*)(Node->GetNodeMemory<uint8>(InstanceInfo));
3194     Вызывает Descriptions.Add(Node->GetRuntimeDescription(*this, NodeMemory, EBTDescriptionVerbosity::Detailed))
3196     Записывает в Node значение Node->GetParentNode()
3199   Цикл — for (int32 DescriptionIndex = Descriptions.Num() - 1; DescriptionIndex >= 0; DescriptionIndex--)
3201     Объявляет — int32 SplitIdx = INDEX_NONE;
3202     Если (Descriptions[DescriptionIndex].FindChar(TEXT(','), SplitIdx))
3204       Объявляет — const FString KeyDesc = Descriptions[DescriptionIndex].Left(SplitIdx);
3205       Объявляет — const FString ValueDesc = Descriptions[DescriptionIndex].Mid(SplitIdx + 1).TrimStart();
3207       Вызывает StatusCategory.Add(KeyDesc, ValueDesc)
3209     Иначе
3211       Вызывает StatusCategory.Add(Descriptions[DescriptionIndex], TEXT(""))
3215   Если (StatusCategory.Data.Num() == 0)
3217     Вызывает StatusCategory.Add(TEXT("root"), TEXT("not initialized"))
3220   Вызывает Snapshot->Status.Add(StatusCategory)
3223 Если (CooldownTagsMap.Num() > 0)
3225   Объявляет — FVisualLogStatusCategory StatusCategory;
3226   Записывает в StatusCategory.Category значение TEXT("Cooldown Tags")
3228   Перебор — for (const auto& CooldownTagPair : CooldownTagsMap)
3230     Объявляет — const FString TimeStr = FString::Printf(TEXT("%.2fs"), CooldownTagPair.Value);
3231     Вызывает StatusCategory.Add(CooldownTagPair.Key.ToString(), TimeStr)
3234   Вызывает Snapshot->Status.Add(StatusCategory)
```

<a id="sym-1158734"></a>

## UBehaviorTreeComponent::AddReferencedObjects

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3240 · function

```
void UBehaviorTreeComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 3240–3270

```
3242 Объявляет — UBehaviorTreeComponent* This = CastChecked<UBehaviorTreeComponent>(InThis);
3243 Перебор — for (FBehaviorTreeInstance& ActiveInstance : This->InstanceStack)
3245   Вызывает Collector.AddReferencedObject(ActiveInstance.RootNode)
3246   Вызывает Collector.AddReferencedObject(ActiveInstance.ActiveNode)
3247   Вызывает Collector.AddReferencedObjects(ActiveInstance.ActiveAuxNodes)
3248   Перебор — for (FBehaviorTreeParallelTask& ParallelTask : ActiveInstance.ParallelTasks)
3250     Вызывает Collector.AddReferencedObject(ParallelTask.TaskNode)
3254 Перебор — for (FBehaviorTreeSearchUpdate& PendingUpdate : This->SearchData.PendingUpdates)
3256   Вызывает Collector.AddReferencedObject(PendingUpdate.TaskNode)
3257   Вызывает Collector.AddReferencedObject(PendingUpdate.AuxNode)
3260 Вызывает Collector.AddReferencedObject(This->ExecutionRequest.ExecuteNode)
3261 Вызывает Collector.AddReferencedObject(This->PendingExecution.NextTask)
3263 Перебор — for (FBranchActionInfo& PendingBranchActionRequest : This->PendingBranchActionRequests)
3265   Вызывает Collector.AddReferencedObject(PendingBranchActionRequest.Node)
3269 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-1158735"></a>

## UBehaviorTreeComponent::StoreDebuggerExecutionStep

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3272 · function

```
void UBehaviorTreeComponent::StoreDebuggerExecutionStep(EBTExecutionSnap::Type SnapType)
```

AST · строки 3272–3311

```
3274 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
3275   Если (!IsDebuggerActive())
3277     Завершает вызов без значения
3280   Объявляет — FBehaviorTreeExecutionStep CurrentStep;
3281   Записывает в CurrentStep.bIsExecutionPaused значение bIsPaused
3282   Записывает в CurrentStep.ExecutionStepId значение DebuggerSteps.Num() ? DebuggerSteps.Last().ExecutionStepId + 1 : 0
3283   Записывает в CurrentStep.TimeStamp значение GetWorld()->GetTimeSeconds()
3284   Записывает в CurrentStep.BlackboardValues значение SearchStartBlackboard
3286   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < InstanceStack.Num(); InstanceIndex++)
3288     Объявляет — const FBehaviorTreeInstance& ActiveInstance = InstanceStack[InstanceIndex];
3290     Объявляет — FBehaviorTreeDebuggerInstance StoreInfo;
3291     Вызывает StoreDebuggerInstance(StoreInfo, IntCastChecked<uint16>(InstanceIndex), SnapType)
3292     Вызывает CurrentStep.InstanceStack.Add(StoreInfo)
3295   Цикл — for (int32 InstanceIndex = RemovedInstances.Num() - 1; InstanceIndex >= 0; InstanceIndex--)
3297     Вызывает CurrentStep.InstanceStack.Add(RemovedInstances[InstanceIndex])
3300   Вызывает CurrentSearchFlow.Reset()
3301   Вызывает CurrentRestarts.Reset()
3302   Вызывает RemovedInstances.Reset()
3304   Объявляет — UBehaviorTreeManager* ManagerCDO = (UBehaviorTreeManager*)UBehaviorTreeManager::StaticClass()->GetDefaultObject();
3305   Цикл с условием — while (DebuggerSteps.Num() >= ManagerCDO->MaxDebuggerSteps)
3307     Вызывает DebuggerSteps.RemoveAt(0, /*Count=*/1, EAllowShrinking::No)
3309   Вызывает DebuggerSteps.Add(CurrentStep)
```

<a id="sym-1158736"></a>

## UBehaviorTreeComponent::StoreDebuggerInstance

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3313 · function

```
void UBehaviorTreeComponent::StoreDebuggerInstance(FBehaviorTreeDebuggerInstance & InstanceInfo,uint16 InstanceIdx,EBTExecutionSnap::Type SnapType) const
```

AST · строки 3313–3370

```
3315 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
3316   Если (!InstanceStack.IsValidIndex(InstanceIdx))
3318     Завершает вызов без значения
3321   Объявляет — const FBehaviorTreeInstance& ActiveInstance = InstanceStack[InstanceIdx];
3322   Объявляет — const FBehaviorTreeInstanceId& ActiveInstanceInfo = KnownInstances[ActiveInstance.InstanceIdIndex];
3323   Записывает в InstanceInfo.TreeAsset значение ActiveInstanceInfo.TreeAsset
3324   Записывает в InstanceInfo.RootNode значение ActiveInstance.RootNode
3326   Если (SnapType == EBTExecutionSnap::Regular)
3329     Объявляет — UBTNode* StoreNode = ActiveInstance.ActiveNode ? ActiveInstance.ActiveNode : ActiveInstance.RootNode;
3330     Цикл с условием — while (StoreNode)
3332       Вызывает InstanceInfo.ActivePath.Add(StoreNode->GetExecutionIndex())
3333       Записывает в StoreNode значение StoreNode->GetParentNode()
3337     Перебор — for (const UBTAuxiliaryNode* AuxNode : ActiveInstance.GetActiveAuxNodes())
3339       Вызывает InstanceInfo.AdditionalActiveNodes.Add(AuxNode->GetExecutionIndex())
3343     Перебор — for (const FBehaviorTreeParallelTask& TaskInfo : ActiveInstance.GetParallelTasks())
3345       Вызывает InstanceInfo.AdditionalActiveNodes.Add(TaskInfo.TaskNode->GetExecutionIndex())
3349     Вызывает StoreDebuggerRuntimeValues(InstanceInfo.RuntimeDesc, ActiveInstance.RootNode, InstanceIdx)
3353   Если (CurrentRestarts.IsValidIndex(InstanceIdx))
3355     Записывает в InstanceInfo.PathFromPrevious значение CurrentRestarts[InstanceIdx]
3359   Если (CurrentSearchFlow.IsValidIndex(InstanceIdx))
3361     Цикл — for (int32 FlowIndex = 0; FlowIndex < CurrentSearchFlow[InstanceIdx].Num(); FlowIndex++)
3363       Если (!InstanceInfo.ActivePath.Contains(CurrentSearchFlow[InstanceIdx][FlowIndex].ExecutionIndex))
3365         Вызывает InstanceInfo.PathFromPrevious.Add(CurrentSearchFlow[InstanceIdx][FlowIndex])
```

<a id="sym-1158737"></a>

## UBehaviorTreeComponent::StoreDebuggerRemovedInstance

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3372 · function

```
void UBehaviorTreeComponent::StoreDebuggerRemovedInstance(uint16 InstanceIdx) const
```

AST · строки 3372–3385

```
3374 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
3375   Если (!IsDebuggerActive())
3377     Завершает вызов без значения
3380   Объявляет — FBehaviorTreeDebuggerInstance StoreInfo;
3381   Вызывает StoreDebuggerInstance(StoreInfo, InstanceIdx, EBTExecutionSnap::OutOfNodes)
3383   Вызывает RemovedInstances.Add(StoreInfo)
```

<a id="sym-1158738"></a>

## UBehaviorTreeComponent::StoreDebuggerSearchStep

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3387 · function

```
void UBehaviorTreeComponent::StoreDebuggerSearchStep(const UBTNode * Node,uint16 InstanceIdx,EBTNodeResult::Type NodeResult) const
```

AST · строки 3387–3412

```
3389 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
3390   Если (!IsDebuggerActive())
3392     Завершает вызов без значения
3395   Если (Node && NodeResult != EBTNodeResult::InProgress && NodeResult != EBTNodeResult::Aborted)
3397     Объявляет — FBehaviorTreeDebuggerInstance::FNodeFlowData FlowInfo;
3398     Записывает в FlowInfo.ExecutionIndex значение Node->GetExecutionIndex()
3399     Записывает в FlowInfo.bPassed значение (NodeResult == EBTNodeResult::Succeeded)
3401     Если (CurrentSearchFlow.Num() < (InstanceIdx + 1))
3403       Вызывает CurrentSearchFlow.SetNum(InstanceIdx + 1)
3406     Если (CurrentSearchFlow[InstanceIdx].Num() == 0 || CurrentSearchFlow[InstanceIdx].Last().ExecutionIndex != FlowInfo.ExecutionIndex)
3408       Вызывает CurrentSearchFlow[InstanceIdx].Add(FlowInfo)
```

<a id="sym-1158739"></a>

## UBehaviorTreeComponent::StoreDebuggerSearchStep

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3414 · function

```
void UBehaviorTreeComponent::StoreDebuggerSearchStep(const UBTNode * Node,uint16 InstanceIdx,bool bPassed) const
```

AST · строки 3414–3436

```
3416 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
3417   Если (!IsDebuggerActive())
3419     Завершает вызов без значения
3422   Если (Node && !bPassed)
3424     Объявляет — FBehaviorTreeDebuggerInstance::FNodeFlowData FlowInfo;
3425     Записывает в FlowInfo.ExecutionIndex значение Node->GetExecutionIndex()
3426     Записывает в FlowInfo.bPassed значение bPassed
3428     Если (CurrentSearchFlow.Num() < (InstanceIdx + 1))
3430       Вызывает CurrentSearchFlow.SetNum(InstanceIdx + 1)
3433     Вызывает CurrentSearchFlow[InstanceIdx].Add(FlowInfo)
```

<a id="sym-1158740"></a>

## UBehaviorTreeComponent::StoreDebuggerRestart

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3438 · function

```
void UBehaviorTreeComponent::StoreDebuggerRestart(const UBTNode * Node,uint16 InstanceIdx,bool bAllowed)
```

AST · строки 3438–3461

```
3440 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
3441   Если (!IsDebuggerActive())
3443     Завершает вызов без значения
3446   Если (Node)
3448     Объявляет — FBehaviorTreeDebuggerInstance::FNodeFlowData FlowInfo;
3449     Записывает в FlowInfo.ExecutionIndex значение Node->GetExecutionIndex()
3450     Записывает в FlowInfo.bTrigger значение bAllowed
3451     Записывает в FlowInfo.bDiscardedTrigger значение !bAllowed
3453     Если (CurrentRestarts.Num() < (InstanceIdx + 1))
3455       Вызывает CurrentRestarts.SetNum(InstanceIdx + 1)
3458     Вызывает CurrentRestarts[InstanceIdx].Add(FlowInfo)
```

<a id="sym-1158741"></a>

## UBehaviorTreeComponent::StoreDebuggerRuntimeValues

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3463 · function

```
void UBehaviorTreeComponent::StoreDebuggerRuntimeValues(TArray<FString> & RuntimeDescriptions,UBTNode * RootNode,uint16 InstanceIdx) const
```

AST · строки 3463–3508

```
3465 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
3466   Если (!InstanceStack.IsValidIndex(InstanceIdx))
3468     Завершает вызов без значения
3471   Объявляет — const FBehaviorTreeInstance& InstanceInfo = InstanceStack[InstanceIdx];
3473   Объявляет — TArray<FString> RuntimeValues;
3474   Цикл — for (UBTNode* Node = RootNode; Node; Node = Node->GetNextNode())
3476     Объявляет — uint8* NodeMemory = (uint8*)Node->GetNodeMemory<uint8>(InstanceInfo);
3478     Вызывает RuntimeValues.Reset()
3480     Объявляет — constexpr EBTDescriptionVerbosity::Type DescriptionVerbosity = EBTDescriptionVerbosity::Basic;
3481     Если (Node->HasInstance())
3483       Если (UBTNode* NodeInstance = Node->GetNodeInstance(*this, NodeMemory))
3485         Вызывает NodeInstance->DescribeRuntimeValues(*this, NodeMemory, DescriptionVerbosity, RuntimeValues)
3488     Иначе
3490       Вызывает Node->DescribeRuntimeValues(*this, NodeMemory, DescriptionVerbosity, RuntimeValues)
3493     Объявляет — FString ComposedDesc;
3494     Цикл — for (int32 ValueIndex = 0; ValueIndex < RuntimeValues.Num(); ValueIndex++)
3496       Если (ComposedDesc.Len())
3498         Вызывает ComposedDesc.AppendChar(TEXT('\n'))
3501       Обновляет ComposedDesc операцией += с RuntimeValues[ValueIndex]
3504     Вызывает RuntimeDescriptions.SetNum(Node->GetExecutionIndex() + 1)
3505     Записывает в RuntimeDescriptions[Node->GetExecutionIndex()] значение ComposedDesc
```

<a id="sym-1158742"></a>

## UBehaviorTreeComponent::UpdateDebuggerAfterExecution

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3510 · function

```
void UBehaviorTreeComponent::UpdateDebuggerAfterExecution(const UBTTaskNode * TaskNode,uint16 InstanceIdx) const
```

AST · строки 3510–3549

```
3512 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
3513   Если (!IsDebuggerActive() || !InstanceStack.IsValidIndex(InstanceIdx))
3515     Завершает вызов без значения
3518   Объявляет — FBehaviorTreeExecutionStep& CurrentStep = DebuggerSteps.Last();
3521   Объявляет — TArray<FString> RuntimeValues;
3522   Объявляет — const FBehaviorTreeInstance& InstanceToUpdate = InstanceStack[InstanceIdx];
3523   Объявляет — uint8* NodeMemory = (uint8*)TaskNode->GetNodeMemory<uint8>(InstanceToUpdate);
3524   Вызывает TaskNode->DescribeRuntimeValues(*this, NodeMemory, EBTDescriptionVerbosity::Basic, RuntimeValues)
3526   Объявляет — FString ComposedDesc;
3527   Цикл — for (int32 ValueIndex = 0; ValueIndex < RuntimeValues.Num(); ValueIndex++)
3529     Если (ComposedDesc.Len())
3531       Вызывает ComposedDesc.AppendChar(TEXT('\n'))
3534     Обновляет ComposedDesc операцией += с RuntimeValues[ValueIndex]
3538   Объявляет — const uint16& ExecutionIndex = TaskNode->GetExecutionIndex();
3539   Если (CurrentStep.InstanceStack[InstanceIdx].RuntimeDesc.IsValidIndex(ExecutionIndex))
3541     Записывает в CurrentStep.InstanceStack[InstanceIdx].RuntimeDesc[ExecutionIndex] значение ComposedDesc
3543   Иначе
3545     Вызывает UE_VLOG(GetOwner(), LogBehaviorTree, Error, TEXT("Incomplete debugger data! No runtime description for executed task, instance %d has only %d entries!"), InstanceIdx, CurrentStep.InstanceStack[InstanceIdx].RuntimeDesc.Num())
```

<a id="sym-1158743"></a>

## UBehaviorTreeComponent::StoreDebuggerBlackboard

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3551 · function

```
void UBehaviorTreeComponent::StoreDebuggerBlackboard(TMap<FName,FString> & BlackboardValueDesc) const
```

AST · строки 3551–3578

```
3553 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
3554   Если (!IsDebuggerActive())
3556     Завершает вызов без значения
3559   Если (BlackboardComp && BlackboardComp->HasValidAsset())
3561     Объявляет — const int32 NumKeys = BlackboardComp->GetNumKeys();
3562     Вызывает BlackboardValueDesc.Empty(NumKeys)
3564     Цикл — for (int32 KeyIndex = 0; KeyIndex < NumKeys; KeyIndex++)
3566       Объявляет — const FBlackboard::FKey Key = FBlackboard::FKey(KeyIndex);
3568       Объявляет — FString Value = BlackboardComp->DescribeKeyValue(Key, EBlackboardDescription::OnlyValue);
3569       Если (Value.Len() == 0)
3571         Записывает в Value значение TEXT("n/a")
3574       Вызывает BlackboardValueDesc.Add(BlackboardComp->GetKeyName(Key), Value)
```

<a id="sym-1158744"></a>

## UBehaviorTreeComponent::EndFrame

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3582 · function

```
void UBehaviorTreeComponent::EndFrame()
```

AST · строки 3582–3599

```
3584 Если (CVarBTRecordFrameSearchTimes.GetValueOnGameThread() != 0)
3586   Объявляет — const double FrameSearchTimeMilliSecsDouble = FrameSearchTime * 1000.;
3587   Объявляет — const double AvFrameSearchTimeMilliSecsDouble = (NumSearchTimeCalls > 0) ? FrameSearchTimeMilliSecsDouble / static_cast<double>(NumSearchTimeCalls) : 0.;
3588   Объявляет — const float FrameSearchTimeMilliSecsFloat = static_cast<float>(FrameSearchTimeMilliSecsDouble);
3589   Объявляет — const float NumSearchTimeCallsFloat = static_cast<float>(NumSearchTimeCalls);
3590   Объявляет — const float AvFrameSearchTimeMilliSecsFloat = static_cast<float>(AvFrameSearchTimeMilliSecsDouble);
3592   Вызывает FPlatformMisc::CustomNamedStat("BehaviorTreeSearchTimeFrameMs", FrameSearchTimeMilliSecsFloat, "BehaviorTree", "MilliSecs")
3593   Вызывает FPlatformMisc::CustomNamedStat("BehaviorTreeSearchCallsFrame", NumSearchTimeCallsFloat, "BehaviorTree", "Count")
3594   Вызывает FPlatformMisc::CustomNamedStat("BehaviorTreeSearchTimeFrameAvMs", AvFrameSearchTimeMilliSecsFloat, "BehaviorTree", "MilliSecs")
3596   Записывает в FrameSearchTime значение 0.
3597   Записывает в NumSearchTimeCalls значение 0
```

<a id="sym-1158745"></a>

## UBehaviorTreeComponent::IsDebuggerActive

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeComponent.cpp, строка 3602 · function

```
bool UBehaviorTreeComponent::IsDebuggerActive()
```

AST · строки 3602–3623

```
3604 Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
3605   Если (ActiveDebuggerCounter <= 0)
3607     Объявляет — static bool bAlwaysGatherData = false;
3608     Объявляет — static uint64 PrevFrameCounter = 0;
3610     Если (GFrameCounter != PrevFrameCounter)
3612       Вызывает GConfig->GetBool(TEXT("/Script/UnrealEd.EditorPerProjectUserSettings"), TEXT("bAlwaysGatherBehaviorTreeDebuggerData"), bAlwaysGatherData, GEditorPerProjectIni)
3613       Записывает в PrevFrameCounter значение GFrameCounter
3616     Возвращает bAlwaysGatherData
3619   Возвращает true
3620   Ветка препроцессора — #else
3621     Возвращает false
```

<a id="sym-1158746"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 26 · prototype

```
DEFINE_STAT(STAT_AI_BehaviorTree_Tick)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1158747"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 27 · prototype

```
DEFINE_STAT(STAT_AI_BehaviorTree_LoadTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1158748"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 28 · prototype

```
DEFINE_STAT(STAT_AI_BehaviorTree_SearchTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1158749"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 29 · prototype

```
DEFINE_STAT(STAT_AI_BehaviorTree_ExecutionTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1158750"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 30 · prototype

```
DEFINE_STAT(STAT_AI_BehaviorTree_AuxUpdateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1158751"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 31 · prototype

```
DEFINE_STAT(STAT_AI_BehaviorTree_Cleanup)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1158752"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 32 · prototype

```
DEFINE_STAT(STAT_AI_BehaviorTree_StopTree)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1158753"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 33 · prototype

```
DEFINE_STAT(STAT_AI_BehaviorTree_NumTemplates)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1158754"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 34 · prototype

```
DEFINE_STAT(STAT_AI_BehaviorTree_NumInstances)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1158755"></a>

## DEFINE_STAT

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 35 · prototype

```
DEFINE_STAT(STAT_AI_BehaviorTree_InstanceMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1158756"></a>

## UBehaviorTreeManager::UBehaviorTreeManager

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 37 · function

```
UBehaviorTreeManager::UBehaviorTreeManager(const FObjectInitializer & ObjectInitializer)
```

AST · строки 37–40

```
37 Инициализирует — : Super(ObjectInitializer)
39 Записывает в MaxDebuggerSteps значение 100
```

<a id="sym-1158757"></a>

## UBehaviorTreeManager::FinishDestroy

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 42 · function

```
void UBehaviorTreeManager::FinishDestroy()
```

AST · строки 42–56

```
44 Вызывает SET_DWORD_STAT(STAT_AI_BehaviorTree_NumTemplates, 0)
46 Цикл — for (int32 Idx = 0; Idx < ActiveComponents.Num(); Idx++)
48   Если (ActiveComponents[Idx] && !ActiveComponents[Idx]->HasAnyFlags(RF_BeginDestroyed))
50     Вызывает ActiveComponents[Idx]->Cleanup()
54 Вызывает ActiveComponents.Reset()
55 Вызывает Super::FinishDestroy()
```

<a id="sym-1158758"></a>

## UBehaviorTreeManager::GetAlignedDataSize

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 58 · function

```
uint16 UBehaviorTreeManager::GetAlignedDataSize(uint16 Size)
```

AST · строки 58–62

```
61 Возвращает ((Size + 3) & ~3)
```

<a id="sym-1158759"></a>

## MergeDecoratorOpsHelper

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 64 · function

```
void MergeDecoratorOpsHelper(TArray<FBTDecoratorLogic> & LinkOps,const TArray<FBTDecoratorLogic> & InjectedOps,const int32 NumOriginalDecorators,const int32 NumInjectedDecorators)
```

AST · строки 64–114

```
66 Если (LinkOps.Num() == 0 && InjectedOps.Num() == 0)
68   Завершает вызов без значения
71 Объявляет — const int32 NumOriginalOps = LinkOps.Num();
72 Если (NumOriginalDecorators > 0)
75   Объявляет — FBTDecoratorLogic MainAndOp(EBTDecoratorLogic::And, LinkOps.Num() ? 2 : IntCastChecked<uint16>(NumOriginalDecorators + 1));
76   Вызывает LinkOps.Insert(MainAndOp, 0)
78   Если (NumOriginalOps == 0)
81     Цикл — for (int32 Idx = 0; Idx < NumOriginalDecorators; Idx++)
83       Объявляет — FBTDecoratorLogic TestOp(EBTDecoratorLogic::Test, IntCastChecked<uint16>(Idx));
84       Вызывает LinkOps.Add(TestOp)
90 Если (InjectedOps.Num() == 0)
92   Объявляет — FBTDecoratorLogic InjectedAndOp(EBTDecoratorLogic::And, IntCastChecked<uint16>(NumInjectedDecorators));
93   Вызывает LinkOps.Add(InjectedAndOp)
95   Цикл — for (int32 Idx = 0; Idx < NumInjectedDecorators; Idx++)
97     Объявляет — FBTDecoratorLogic TestOp(EBTDecoratorLogic::Test, IntCastChecked<uint16>(NumOriginalDecorators + Idx));
98     Вызывает LinkOps.Add(TestOp)
101 Иначе
103   Цикл — for (int32 Idx = 0; Idx < InjectedOps.Num(); Idx++)
105     Объявляет — FBTDecoratorLogic InjectedOpCopy = InjectedOps[Idx];
106     Если (InjectedOpCopy.Operation == EBTDecoratorLogic::Test)
108       Записывает в InjectedOpCopy.Number значение IntCastChecked<uint16>((int32)InjectedOpCopy.Number + NumOriginalDecorators)
111     Вызывает LinkOps.Add(InjectedOpCopy)
```

<a id="sym-1158760"></a>

## InitializeNodeHelper

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 116 · function

```
void InitializeNodeHelper(UBTCompositeNode * ParentNode,UBTNode * NodeOb,uint8 TreeDepth,uint16 & ExecutionIndex,TArray<FBehaviorTreeNodeInitializationData> & InitList,UBehaviorTree & TreeAsset,UObject * NodeOuter)
```

AST · строки 116–261

```
120 Вызывает InitList.Add(FBehaviorTreeNodeInitializationData(NodeOb, ParentNode, ExecutionIndex, TreeDepth, NodeOb->GetInstanceMemorySize(), NodeOb->GetSpecialMemorySize()))
122 Объявляет — FScopedBTLoggingContext LogContext(NodeOb);
123 Вызывает NodeOb->InitializeFromAsset(TreeAsset)
125 Операция — ExecutionIndex++
127 Объявляет — UBTCompositeNode* CompositeOb = Cast<UBTCompositeNode>(NodeOb);
128 Если (CompositeOb)
130   Цикл — for (int32 ServiceIndex = 0; ServiceIndex < CompositeOb->Services.Num(); ServiceIndex++)
132     Если (CompositeOb->Services[ServiceIndex] == NULL)
134       Вызывает UE_LOGF(LogBehaviorTree, Warning, "%ls has missing service node! (parent: %ls)", *TreeAsset.GetName(), *UBehaviorTreeTypes::DescribeNodeHelper(CompositeOb))
137       Вызывает CompositeOb->Services.RemoveAt(ServiceIndex, EAllowShrinking::No)
138       Операция — ServiceIndex--
139       Переходит к следующей итерации — continue;
142     Объявляет — UBTService* Service = Cast<UBTService>(StaticDuplicateObject(CompositeOb->Services[ServiceIndex], NodeOuter));
142     Операция — ;
143     Записывает в CompositeOb->Services[ServiceIndex] значение Service
145     Вызывает InitList.Add(FBehaviorTreeNodeInitializationData(Service, CompositeOb, ExecutionIndex, TreeDepth, Service->GetInstanceMemorySize(), Service->GetSpecialMemorySize()))
148     Объявляет — FScopedBTLoggingContext LogContext(Service);
149     Вызывает Service->InitializeFromAsset(TreeAsset)
151     Операция — ExecutionIndex++
154   Цикл — for (int32 ChildIndex = 0; ChildIndex < CompositeOb->Children.Num(); ChildIndex++)
156     Объявляет — FBTCompositeChild& ChildInfo = CompositeOb->Children[ChildIndex];
157     Цикл — for (int32 DecoratorIndex = 0; DecoratorIndex < ChildInfo.Decorators.Num(); DecoratorIndex++)
159       Если (ChildInfo.Decorators[DecoratorIndex] == NULL)
161         Вызывает UE_LOGF(LogBehaviorTree, Warning, "%ls has missing decorator node! (parent: %ls, branch: %d)", *TreeAsset.GetName(), *UBehaviorTreeTypes::DescribeNodeHelper(CompositeOb), ChildIndex)
164         Вызывает ChildInfo.Decorators.RemoveAt(DecoratorIndex, EAllowShrinking::No)
165         Операция — DecoratorIndex--
166         Переходит к следующей итерации — continue;
169       Объявляет — UBTDecorator* Decorator = Cast<UBTDecorator>(StaticDuplicateObject(ChildInfo.Decorators[DecoratorIndex], NodeOuter));
170       Записывает в ChildInfo.Decorators[DecoratorIndex] значение Decorator
172       Вызывает InitList.Add(FBehaviorTreeNodeInitializationData(Decorator, CompositeOb, ExecutionIndex, TreeDepth, Decorator->GetInstanceMemorySize(), Decorator->GetSpecialMemorySize()))
175       Объявляет — FScopedBTLoggingContext LogContext(Decorator);
176       Вызывает Decorator->InitializeFromAsset(TreeAsset)
177       Вызывает Decorator->InitializeParentLink(IntCastChecked<uint8>(ChildIndex))
178       Операция — ExecutionIndex++
182     Объявляет — UBTTask_RunBehavior* SubtreeTask = Cast<UBTTask_RunBehavior>(ChildInfo.ChildTask);
183     Если (SubtreeTask && SubtreeTask->GetSubtreeAsset() && SubtreeTask->GetSubtreeAsset()->RootDecorators.Num())
185       Объявляет — UBehaviorTree& SubtreeAsset = *SubtreeTask->GetSubtreeAsset();
186       Объявляет — const int32 NumOrgDecorators = ChildInfo.Decorators.Num();
188       Цикл — for (int32 DecoratorIndex = 0; DecoratorIndex < SubtreeAsset.RootDecorators.Num(); DecoratorIndex++)
190         Если (SubtreeAsset.RootDecorators[DecoratorIndex] == NULL)
192           Вызывает UE_LOGF(LogBehaviorTree, Warning, "%ls can't inject decorator from %ls! (parent: %ls, branch: %d)", *TreeAsset.GetName(), *SubtreeAsset.GetName(), *UBehaviorTreeTypes::DescribeNodeHelper(CompositeOb), ChildIndex)
195           Переходит к следующей итерации — continue;
198         Объявляет — UBTDecorator* Decorator = Cast<UBTDecorator>(StaticDuplicateObject(SubtreeAsset.RootDecorators[DecoratorIndex], NodeOuter));
199         Вызывает ChildInfo.Decorators.Add(Decorator)
201         Вызывает InitList.Add(FBehaviorTreeNodeInitializationData(Decorator, CompositeOb, ExecutionIndex, TreeDepth, Decorator->GetInstanceMemorySize(), Decorator->GetSpecialMemorySize()))
205         Вызывает Decorator->MarkInjectedNode()
206         Объявляет — FScopedBTLoggingContext LogContext(Decorator);
207         Вызывает Decorator->InitializeFromAsset(TreeAsset)
208         Вызывает Decorator->InitializeParentLink(IntCastChecked<uint8>(ChildIndex))
209         Операция — ExecutionIndex++
212       Объявляет — const int32 NumInjectedDecorators = ChildInfo.Decorators.Num() - NumOrgDecorators;
213       Вызывает MergeDecoratorOpsHelper(ChildInfo.DecoratorOps, SubtreeAsset.RootDecoratorOps, NumOrgDecorators, NumInjectedDecorators)
216     Объявляет — UBTNode* ChildNode = NULL;
218     Если (ChildInfo.ChildComposite)
220       Записывает в ChildInfo.ChildComposite значение Cast<UBTCompositeNode>(StaticDuplicateObject(ChildInfo.ChildComposite, NodeOuter))
221       Записывает в ChildNode значение ChildInfo.ChildComposite
223     Иначе
223       Если (ChildInfo.ChildTask)
225         Записывает в ChildInfo.ChildTask значение Cast<UBTTaskNode>(StaticDuplicateObject(ChildInfo.ChildTask, NodeOuter))
226         Записывает в ChildNode значение ChildInfo.ChildTask
228         Цикл — for (int32 ServiceIndex = 0; ServiceIndex < ChildInfo.ChildTask->Services.Num(); ServiceIndex++)
230           Если (ChildInfo.ChildTask->Services[ServiceIndex] == NULL)
232             Вызывает UE_LOGF(LogBehaviorTree, Warning, "%ls has missing service node! (parent: %ls)", *TreeAsset.GetName(), *UBehaviorTreeTypes::DescribeNodeHelper(ChildInfo.ChildTask))
235             Вызывает ChildInfo.ChildTask->Services.RemoveAt(ServiceIndex, EAllowShrinking::No)
236             Операция — ServiceIndex--
237             Переходит к следующей итерации — continue;
240           Объявляет — UBTService* Service = Cast<UBTService>(StaticDuplicateObject(ChildInfo.ChildTask->Services[ServiceIndex], NodeOuter));
241           Записывает в ChildInfo.ChildTask->Services[ServiceIndex] значение Service
243           Вызывает InitList.Add(FBehaviorTreeNodeInitializationData(Service, CompositeOb, ExecutionIndex, TreeDepth, Service->GetInstanceMemorySize(), Service->GetSpecialMemorySize()))
246           Объявляет — FScopedBTLoggingContext LogContext(Service);
247           Вызывает Service->InitializeFromAsset(TreeAsset)
248           Вызывает Service->InitializeParentLink(IntCastChecked<uint8>(ChildIndex))
249           Операция — ExecutionIndex++
253     Если (ChildNode)
255       Вызывает InitializeNodeHelper(CompositeOb, ChildNode, TreeDepth + 1, ExecutionIndex, InitList, TreeAsset, NodeOuter)
259   Вызывает CompositeOb->InitializeComposite(ExecutionIndex - 1)
```

<a id="sym-1158761"></a>

## UBehaviorTreeManager::LoadTree

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 263 · function

```
bool UBehaviorTreeManager::LoadTree(UBehaviorTree & Asset,UBTCompositeNode * & Root,uint16 & InstanceMemorySize)
```

AST · строки 263–317

```
265 Вызывает SCOPE_CYCLE_COUNTER(STAT_AI_BehaviorTree_LoadTime)
267 Цикл — for (int32 TemplateIndex = 0; TemplateIndex < LoadedTemplates.Num(); TemplateIndex++)
269   Объявляет — FBehaviorTreeTemplateInfo& TemplateInfo = LoadedTemplates[TemplateIndex];
270   Если (TemplateInfo.Asset == &Asset)
272     Записывает в Root значение TemplateInfo.Template
273     Записывает в InstanceMemorySize значение TemplateInfo.InstanceMemorySize
274     Возвращает true
278 Если (Asset.RootNode)
280   Объявляет — FBehaviorTreeTemplateInfo TemplateInfo;
281   Записывает в TemplateInfo.Asset значение &Asset
282   Записывает в TemplateInfo.Template значение Cast<UBTCompositeNode>(StaticDuplicateObject(Asset.RootNode, this))
284   Объявляет — TArray<FBehaviorTreeNodeInitializationData> InitList;
285   Объявляет — uint16 ExecutionIndex = 0;
286   Вызывает InitializeNodeHelper(NULL, TemplateInfo.Template, 0, ExecutionIndex, InitList, Asset, this)
288   Ветка препроцессора — #if USE_BEHAVIORTREE_DEBUGGER
290     Цикл — for (int32 Index = 0; Index < InitList.Num() - 1; Index++)
292       Вызывает InitList[Index].Node->InitializeExecutionOrder(InitList[Index + 1].Node)
299   Вызывает InitList.Sort(FBehaviorTreeNodeInitializationData::FMemorySort())
300   Объявляет — uint16 MemoryOffset = 0;
301   Цикл — for (int32 Index = 0; Index < InitList.Num(); Index++)
303     Вызывает InitList[Index].Node->InitializeNode(InitList[Index].ParentNode, InitList[Index].ExecutionIndex, InitList[Index].SpecialDataSize + MemoryOffset, InitList[Index].TreeDepth)
304     Обновляет MemoryOffset операцией += с InitList[Index].DataSize
307   Записывает в TemplateInfo.InstanceMemorySize значение MemoryOffset
309   Вызывает INC_DWORD_STAT(STAT_AI_BehaviorTree_NumTemplates)
310   Вызывает LoadedTemplates.Add(TemplateInfo)
311   Записывает в Root значение TemplateInfo.Template
312   Записывает в InstanceMemorySize значение TemplateInfo.InstanceMemorySize
313   Возвращает true
316 Возвращает false
```

<a id="sym-1158762"></a>

## UBehaviorTreeManager::InitializeMemoryHelper

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 319 · function

```
void UBehaviorTreeManager::InitializeMemoryHelper(const TArray<UBTDecorator * > & Nodes,TArray<uint16> & MemoryOffsets,int32 & MemorySize,bool bForceInstancing)
```

AST · строки 319–352

```
321 Объявляет — TArray<FBehaviorTreeNodeInitializationData> InitList;
322 Цикл — for (int32 NodeIndex = 0; NodeIndex < Nodes.Num(); NodeIndex++)
324   Объявляет — UBTNode* Node = Nodes[NodeIndex];
326   Объявляет — const bool bUsesInstancing = Node->HasInstance();
327   Если (bForceInstancing)
329     Вызывает Node->ForceInstancing(true)
332   Вызывает InitList.Add(FBehaviorTreeNodeInitializationData(Nodes[NodeIndex], NULL, 0, 0, Nodes[NodeIndex]->GetInstanceMemorySize(), Nodes[NodeIndex]->GetSpecialMemorySize()))
334   Если (bForceInstancing && !bUsesInstancing)
336     Вызывает Node->ForceInstancing(false)
340 Вызывает InitList.Sort(FBehaviorTreeNodeInitializationData::FMemorySort())
342 Объявляет — uint16 MemoryOffset = 0;
343 Вызывает MemoryOffsets.AddZeroed(Nodes.Num())
345 Цикл — for (int32 Index = 0; Index < InitList.Num(); Index++)
347   Записывает в MemoryOffsets[Index] значение InitList[Index].SpecialDataSize + MemoryOffset
348   Обновляет MemoryOffset операцией += с InitList[Index].DataSize
351 Записывает в MemorySize значение MemoryOffset
```

<a id="sym-1158763"></a>

## FNodeClassCounter::FNodeClassCounter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 361 · function

```
FNodeClassCounter::FNodeClassCounter()
```

AST · строки 361–362

```
362 Пустое тело функции.
```

<a id="sym-1158764"></a>

## FNodeClassCounter::Declare

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 364 · function

```
void FNodeClassCounter::Declare(UClass * NodeClass)
```

Передаёт управление NodeClassUsage.FindOrAdd с аргументами NodeClass. Сам вызов записан как отдельная инструкция.

AST · строки 364–367

```
366 Вызывает NodeClassUsage.FindOrAdd(NodeClass)
```

<a id="sym-1158765"></a>

## FNodeClassCounter::CountNode

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 369 · function

```
void FNodeClassCounter::CountNode(UBTNode * Node)
```

AST · строки 369–373

```
371 Объявляет — uint32& Count = NodeClassUsage.FindOrAdd(Node->GetClass());
372 Операция — ++Count
```

<a id="sym-1158766"></a>

## FNodeClassCounter::Append

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 375 · function

```
void FNodeClassCounter::Append(const FNodeClassCounter & Other)
```

AST · строки 375–382

```
377 Перебор — for (auto Iterator : Other.NodeClassUsage)
379   Объявляет — uint32& Count = NodeClassUsage.FindOrAdd(Iterator.Key);
380   Обновляет Count операцией += с Iterator.Value
```

<a id="sym-1158767"></a>

## FNodeClassCounter::Print

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 384 · function

```
void FNodeClassCounter::Print(const TCHAR * Separator=TEXT (" "))
```

AST · строки 384–396

```
386 Перебор — for (auto Iterator : NodeClassUsage)
388   Вызывает UE_LOGF(LogBehaviorTree, Display, "%ls%ls%ls(%ls)%ls%d" , Separator , *Iterator.Key->GetName() , Separator , Iterator.Key->HasAnyClassFlags(CLASS_CompiledFromBlueprint) ? TEXT("BP") : TEXT("C++") , Separator , Iterator.Value)
```

<a id="sym-1158768"></a>

## StatNodeUsage

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 399 · function

```
void StatNodeUsage(UBTNode * Node,FNodeClassCounter & NodeCounter)
```

AST · строки 399–445

```
401 Вызывает NodeCounter.CountNode(Node)
403 Объявляет — UBTCompositeNode* CompositeOb = Cast<UBTCompositeNode>(Node);
404 Если (CompositeOb)
406   Цикл — for (int32 ServiceIndex = 0; ServiceIndex < CompositeOb->Services.Num(); ServiceIndex++)
408     Если (CompositeOb->Services[ServiceIndex])
410       Вызывает NodeCounter.CountNode(CompositeOb->Services[ServiceIndex])
414   Цикл — for (int32 ChildIndex = 0; ChildIndex < CompositeOb->Children.Num(); ChildIndex++)
416     Объявляет — FBTCompositeChild& ChildInfo = CompositeOb->Children[ChildIndex];
417     Цикл — for (int32 DecoratorIndex = 0; DecoratorIndex < ChildInfo.Decorators.Num(); DecoratorIndex++)
419       Если (ChildInfo.Decorators[DecoratorIndex])
421         Вызывает NodeCounter.CountNode(ChildInfo.Decorators[DecoratorIndex])
425     Объявляет — UBTNode* ChildNode = NULL;
427     Если (ChildInfo.ChildComposite)
429       Вызывает StatNodeUsage(ChildInfo.ChildComposite, NodeCounter)
431     Иначе
431       Если (ChildInfo.ChildTask)
433         Цикл — for (int32 ServiceIndex = 0; ServiceIndex < ChildInfo.ChildTask->Services.Num(); ServiceIndex++)
435           Если (ChildInfo.ChildTask->Services[ServiceIndex])
437             Вызывает NodeCounter.CountNode(ChildInfo.ChildTask->Services[ServiceIndex])
441         Вызывает NodeCounter.CountNode(ChildInfo.ChildTask)
```

<a id="sym-1158769"></a>

## UBehaviorTreeManager::DumpUsageStats

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 447 · function

```
void UBehaviorTreeManager::DumpUsageStats() const
```

AST с фрагментами · строки 447–480

```
449 Объявляет — FNodeClassCounter AllNodesCounter;
451 Цикл — for (TObjectIterator<UClass> It; It; ++It)
453   Если (It->IsChildOf(UBTNode::StaticClass()) && It->HasAnyClassFlags(CLASS_Abstract) == false #if WITH_EDITOR && !(FKismetEditorUtilities::IsClassABlueprintSkeleton(*It) || It->HasAnyClassFlags(CLASS_NewerVersionExists)) #endif )
461     Вызывает AllNodesCounter.Declare(*It)
465 Вызывает UE_LOGF(LogBehaviorTree, Display, "----------------------UBehaviorTreeManager::DumpUsageStats----------------------\nBehavior Trees:")
469 Цикл — for (TObjectIterator<UBehaviorTree> It; It; ++It)
471   Объявляет — FNodeClassCounter TreeNodeCounter;
472   Вызывает UE_LOGF(LogBehaviorTree, Display, "--- %ls ---", *(It->GetName()))
473   Вызывает StatNodeUsage(It->RootNode, TreeNodeCounter)
474   Вызывает TreeNodeCounter.Print()
475   Вызывает AllNodesCounter.Append(TreeNodeCounter)
478 Вызывает UE_LOGF(LogBehaviorTree, Display, "--- Total Nodes usage:")
479 Вызывает AllNodesCounter.Print(TEXT(","))
```

<a id="sym-1158770"></a>

## UBehaviorTreeManager::AddActiveComponent

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 482 · function

```
void UBehaviorTreeManager::AddActiveComponent(UBehaviorTreeComponent & Component)
```

Передаёт управление ActiveComponents.AddUnique с аргументами &Component. Сам вызов записан как отдельная инструкция.

AST · строки 482–485

```
484 Вызывает ActiveComponents.AddUnique(&Component)
```

<a id="sym-1158771"></a>

## UBehaviorTreeManager::RemoveActiveComponent

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 487 · function

```
void UBehaviorTreeManager::RemoveActiveComponent(UBehaviorTreeComponent & Component)
```

Передаёт управление ActiveComponents.Remove с аргументами &Component. Сам вызов записан как отдельная инструкция.

AST · строки 487–490

```
489 Вызывает ActiveComponents.Remove(&Component)
```

<a id="sym-1158772"></a>

## UBehaviorTreeManager::GetCurrent

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 492 · function

```
UBehaviorTreeManager * UBehaviorTreeManager::GetCurrent(UWorld * World)
```

AST · строки 492–496

```
494 Объявляет — UAISystem* AISys = UAISystem::GetCurrentSafe(World);
495 Возвращает AISys ? AISys->GetBehaviorTreeManager() : nullptr
```

<a id="sym-1158773"></a>

## UBehaviorTreeManager::GetCurrent

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeManager.cpp, строка 498 · function

```
UBehaviorTreeManager * UBehaviorTreeManager::GetCurrent(UObject * WorldContextObject)
```

AST · строки 498–503

```
500 Объявляет — UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::ReturnNull);
501 Объявляет — UAISystem* AISys = UAISystem::GetCurrentSafe(World);
502 Возвращает AISys ? AISys->GetBehaviorTreeManager() : nullptr
```

<a id="sym-1158774"></a>

## FBehaviorTreeInstance::Initialize

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 34 · function

```
void FBehaviorTreeInstance::Initialize(UBehaviorTreeComponent & OwnerComp,UBTCompositeNode & Node,int32 & InstancedIndex,EBTMemoryInit::Type InitType)
```

AST · строки 34–89

```
36 Цикл — for (int32 ServiceIndex = 0; ServiceIndex < Node.Services.Num(); ServiceIndex++)
38   Вызывает Node.Services[ServiceIndex]->InitializeInSubtree(OwnerComp, Node.Services[ServiceIndex]->GetNodeMemory<uint8>(*this), InstancedIndex, InitType)
41 Объявляет — uint8* NodeMemory = Node.GetNodeMemory<uint8>(*this);
42 Вызывает Node.InitializeInSubtree(OwnerComp, NodeMemory, InstancedIndex, InitType)
44 Объявляет — UBTCompositeNode* InstancedComposite = Cast<UBTCompositeNode>(Node.GetNodeInstance(OwnerComp, NodeMemory));
45 Если (InstancedComposite)
47   Вызывает InstancedComposite->InitializeComposite(Node.GetLastExecutionIndex())
50 Цикл — for (int32 ChildIndex = 0; ChildIndex < Node.Children.Num(); ChildIndex++)
52   Объявляет — FBTCompositeChild& ChildInfo = Node.Children[ChildIndex];
54   Цикл — for (int32 DecoratorIndex = 0; DecoratorIndex < ChildInfo.Decorators.Num(); DecoratorIndex++)
56     Объявляет — UBTDecorator* DecoratorOb = ChildInfo.Decorators[DecoratorIndex];
57     Объявляет — uint8* DecoratorMemory = DecoratorOb->GetNodeMemory<uint8>(*this);
58     Вызывает DecoratorOb->InitializeInSubtree(OwnerComp, DecoratorMemory, InstancedIndex, InitType)
60     Объявляет — UBTDecorator* InstancedDecoratorOb = Cast<UBTDecorator>(DecoratorOb->GetNodeInstance(OwnerComp, DecoratorMemory));
61     Если (InstancedDecoratorOb)
63       Вызывает InstancedDecoratorOb->InitializeParentLink(DecoratorOb->GetChildIndex())
67   Если (ChildInfo.ChildComposite)
69     Вызывает Initialize(OwnerComp, *(ChildInfo.ChildComposite), InstancedIndex, InitType)
71   Иначе
71     Если (ChildInfo.ChildTask)
73       Цикл — for (int32 ServiceIndex = 0; ServiceIndex < ChildInfo.ChildTask->Services.Num(); ServiceIndex++)
75         Объявляет — UBTService* ServiceOb = ChildInfo.ChildTask->Services[ServiceIndex];
76         Объявляет — uint8* ServiceMemory = ServiceOb->GetNodeMemory<uint8>(*this);
77         Вызывает ServiceOb->InitializeInSubtree(OwnerComp, ServiceMemory, InstancedIndex, InitType)
79         Объявляет — UBTService* InstancedServiceOb = Cast<UBTService>(ServiceOb->GetNodeInstance(OwnerComp, ServiceMemory));
80         Если (InstancedServiceOb)
82           Вызывает InstancedServiceOb->InitializeParentLink(ServiceOb->GetChildIndex())
86       Вызывает ChildInfo.ChildTask->InitializeInSubtree(OwnerComp, ChildInfo.ChildTask->GetNodeMemory<uint8>(*this), InstancedIndex, InitType)
```

<a id="sym-1158775"></a>

## FBehaviorTreeInstance::Cleanup

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 91 · function

```
void FBehaviorTreeInstance::Cleanup(UBehaviorTreeComponent & OwnerComp,EBTMemoryClear::Type CleanupType)
```

AST · строки 91–123

```
93 Если (!ensureMsgf(OwnerComp.KnownInstances.IsValidIndex(InstanceIdIndex), TEXT("Expected InstanceIdIndex to be in known instances (Root:%s, Num:%i, Index:%i)"), *GetNameSafe(RootNode->GetTreeAsset()), OwnerComp.KnownInstances.Num(), InstanceIdIndex))
95   Завершает вызов без значения
98 Объявляет — FBehaviorTreeInstanceId& Info = OwnerComp.KnownInstances[InstanceIdIndex];
99 Если (Info.FirstNodeInstance >= 0)
101   Объявляет — const int32 MaxAllowedIdx = OwnerComp.NodeInstances.Num();
102   Объявляет — const int32 LastNodeIdx = OwnerComp.KnownInstances.IsValidIndex(InstanceIdIndex + 1) ? FMath::Min(OwnerComp.KnownInstances[InstanceIdIndex + 1].FirstNodeInstance, MaxAllowedIdx) : MaxAllowedIdx;
106   Цикл — for (int32 Idx = Info.FirstNodeInstance; Idx < LastNodeIdx; Idx++)
108     Вызывает OwnerComp.NodeInstances[Idx]->OnInstanceDestroyed(OwnerComp)
112 Вызывает CleanupNodes(OwnerComp, *RootNode, CleanupType)
115 Если (CleanupType == EBTMemoryClear::Destroy)
117   Вызывает Info.InstanceMemory.Empty()
119 Иначе
121   Записывает в Info.InstanceMemory значение InstanceMemory
```

<a id="sym-1158776"></a>

## FBehaviorTreeInstance::CleanupNodes

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 125 · function

```
void FBehaviorTreeInstance::CleanupNodes(UBehaviorTreeComponent & OwnerComp,UBTCompositeNode & Node,EBTMemoryClear::Type CleanupType)
```

AST · строки 125–157

```
127 Цикл — for (int32 ServiceIndex = 0; ServiceIndex < Node.Services.Num(); ServiceIndex++)
129   Вызывает Node.Services[ServiceIndex]->CleanupInSubtree(OwnerComp, Node.Services[ServiceIndex]->GetNodeMemory<uint8>(*this), CleanupType)
132 Вызывает Node.CleanupInSubtree(OwnerComp, Node.GetNodeMemory<uint8>(*this), CleanupType)
134 Цикл — for (int32 ChildIndex = 0; ChildIndex < Node.Children.Num(); ChildIndex++)
136   Объявляет — FBTCompositeChild& ChildInfo = Node.Children[ChildIndex];
138   Цикл — for (int32 DecoratorIndex = 0; DecoratorIndex < ChildInfo.Decorators.Num(); DecoratorIndex++)
140     Вызывает ChildInfo.Decorators[DecoratorIndex]->CleanupInSubtree(OwnerComp, ChildInfo.Decorators[DecoratorIndex]->GetNodeMemory<uint8>(*this), CleanupType)
143   Если (ChildInfo.ChildComposite)
145     Вызывает CleanupNodes(OwnerComp, *(ChildInfo.ChildComposite), CleanupType)
147   Иначе
147     Если (ChildInfo.ChildTask)
149       Цикл — for (int32 ServiceIndex = 0; ServiceIndex < ChildInfo.ChildTask->Services.Num(); ServiceIndex++)
151         Вызывает ChildInfo.ChildTask->Services[ServiceIndex]->CleanupInSubtree(OwnerComp, ChildInfo.ChildTask->Services[ServiceIndex]->GetNodeMemory<uint8>(*this), CleanupType)
154       Вызывает ChildInfo.ChildTask->CleanupInSubtree(OwnerComp, ChildInfo.ChildTask->GetNodeMemory<uint8>(*this), CleanupType)
```

<a id="sym-1158777"></a>

## FBehaviorTreeInstance::IncMemoryStats

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 161 · function

```
void FBehaviorTreeInstance::IncMemoryStats() const
```

AST · строки 161–164

```
163 Вызывает INC_MEMORY_STAT_BY(STAT_AI_BehaviorTree_InstanceMemory, GetAllocatedSize())
```

<a id="sym-1158778"></a>

## FBehaviorTreeInstance::DecMemoryStats

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 166 · function

```
void FBehaviorTreeInstance::DecMemoryStats() const
```

AST · строки 166–169

```
168 Вызывает DEC_MEMORY_STAT_BY(STAT_AI_BehaviorTree_InstanceMemory, GetAllocatedSize())
```

<a id="sym-1158779"></a>

## FBehaviorTreeInstance::GetAllocatedSize

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 171 · function

```
uint32 FBehaviorTreeInstance::GetAllocatedSize() const
```

AST · строки 171–174

```
173 Возвращает sizeof(*this) + ActiveAuxNodes.GetAllocatedSize() + ParallelTasks.GetAllocatedSize() + InstanceMemory.GetAllocatedSize()
```

<a id="sym-1158780"></a>

## FBehaviorTreeInstance::FBehaviorTreeInstance

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 187 · function

```
FBehaviorTreeInstance::FBehaviorTreeInstance()
```

AST · строки 187–191

```
189 Вызывает IncMemoryStats()
190 Вызывает INC_DWORD_STAT(STAT_AI_BehaviorTree_NumInstances)
```

<a id="sym-1158781"></a>

## FBehaviorTreeInstance::FBehaviorTreeInstance

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 193 · function

```
FBehaviorTreeInstance::FBehaviorTreeInstance(const FBehaviorTreeInstance & Other)
```

AST · строки 193–211

```
194 Инициализирует — : RootNode(Other.RootNode) , ActiveNode(Other.ActiveNode) , InstanceIdIndex(Other.InstanceIdIndex) , ActiveNodeType(Other.ActiveNodeType) , DeactivationNotify(Other.DeactivationNotify)
200 Записывает в ActiveAuxNodes значение Other.ActiveAuxNodes
201 Записывает в ParallelTasks значение Other.ParallelTasks
202 Записывает в InstanceMemory значение Other.InstanceMemory
204 Ветка препроцессора — #if DO_ENSURE
205   Записывает в bIteratingNodes значение Other.bIteratingNodes
206   Записывает в ParallelTaskIndex значение Other.ParallelTaskIndex
209 Вызывает IncMemoryStats()
210 Вызывает INC_DWORD_STAT(STAT_AI_BehaviorTree_NumInstances)
```

<a id="sym-1158782"></a>

## FBehaviorTreeInstance::FBehaviorTreeInstance

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 213 · function

```
FBehaviorTreeInstance::FBehaviorTreeInstance(int32 MemorySize)
```

AST · строки 213–218

```
215 Вызывает InstanceMemory.AddZeroed(MemorySize)
216 Вызывает IncMemoryStats()
217 Вызывает INC_DWORD_STAT(STAT_AI_BehaviorTree_NumInstances)
```

<a id="sym-1158783"></a>

## FBehaviorTreeInstance::FBehaviorTreeInstance

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 220 · function

```
FBehaviorTreeInstance::FBehaviorTreeInstance(FBehaviorTreeInstance && Other)
```

AST · строки 220–238

```
221 Инициализирует — : RootNode(Other.RootNode) , ActiveNode(Other.ActiveNode) , InstanceIdIndex(Other.InstanceIdIndex) , ActiveNodeType(Other.ActiveNodeType) , DeactivationNotify(Other.DeactivationNotify)
227 Записывает в ActiveAuxNodes значение MoveTemp(Other.ActiveAuxNodes)
228 Записывает в ParallelTasks значение MoveTemp(Other.ParallelTasks)
229 Записывает в InstanceMemory значение MoveTemp(Other.InstanceMemory)
231 Ветка препроцессора — #if DO_ENSURE
232   Записывает в bIteratingNodes значение Other.bIteratingNodes
233   Записывает в ParallelTaskIndex значение Other.ParallelTaskIndex
236 Вызывает IncMemoryStats()
237 Вызывает INC_DWORD_STAT(STAT_AI_BehaviorTree_NumInstances)
```

<a id="sym-1158784"></a>

## FBehaviorTreeInstance::operator =

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 240 · function

```
FBehaviorTreeInstance & FBehaviorTreeInstance::operator =(FBehaviorTreeInstance && Other)
```

Границы Ctags · строки 240–261

```
242 Записывает в RootNode значение Other.RootNode
243 Записывает в ActiveNode значение Other.ActiveNode
244 Записывает в InstanceIdIndex значение Other.InstanceIdIndex
245 Записывает в ActiveNodeType значение Other.ActiveNodeType
246 Записывает в DeactivationNotify значение Other.DeactivationNotify
248 Записывает в ActiveAuxNodes значение MoveTemp(Other.ActiveAuxNodes)
249 Записывает в ParallelTasks значение MoveTemp(Other.ParallelTasks)
250 Записывает в InstanceMemory значение MoveTemp(Other.InstanceMemory)
252 Ветка препроцессора — #if DO_ENSURE
253   Записывает в bIteratingNodes значение Other.bIteratingNodes
254   Записывает в ParallelTaskIndex значение Other.ParallelTaskIndex
257 Вызывает IncMemoryStats()
258 Вызывает INC_DWORD_STAT(STAT_AI_BehaviorTree_NumInstances)
260 Возвращает *this
```

<a id="sym-1158785"></a>

## FBehaviorTreeInstance::~FBehaviorTreeInstance

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 263 · function

```
FBehaviorTreeInstance::~FBehaviorTreeInstance()
```

AST · строки 263–267

```
265 Вызывает DecMemoryStats()
266 Вызывает DEC_DWORD_STAT(STAT_AI_BehaviorTree_NumInstances)
```

<a id="sym-1158786"></a>

## FBehaviorTreeInstance::AddToActiveAuxNodes

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 269 · function

```
void FBehaviorTreeInstance::AddToActiveAuxNodes(UBTAuxiliaryNode * AuxNode)
```

Передаёт управление AddToActiveAuxNodesImpl с аргументами AuxNode. Сам вызов записан как отдельная инструкция.

AST · строки 269–272

```
271 Вызывает AddToActiveAuxNodesImpl(AuxNode)
```

<a id="sym-1158787"></a>

## FBehaviorTreeInstance::AddToActiveAuxNodesImpl

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 274 · function

```
void FBehaviorTreeInstance::AddToActiveAuxNodesImpl(UBTAuxiliaryNode * AuxNode)
```

AST · строки 274–281

```
276 Ветка препроцессора — #if DO_ENSURE
277   Вызывает ensureAlwaysMsgf(bIteratingNodes == false, TEXT("Adding aux node while iterating through them is not allowed."))
280 Вызывает MEM_STAT_UPDATE_WRAPPER(ActiveAuxNodes.Add(AuxNode))
```

<a id="sym-1158788"></a>

## FBehaviorTreeInstance::AddToActiveAuxNodes

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 283 · function

```
void FBehaviorTreeInstance::AddToActiveAuxNodes(UBehaviorTreeComponent & OwnerComp,UBTAuxiliaryNode * AuxNode)
```

AST · строки 283–290

```
285 Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("%hs %s") , __FUNCTION__ , *UBehaviorTreeTypes::DescribeNodeHelper(AuxNode))
289 Вызывает AddToActiveAuxNodesImpl(AuxNode)
```

<a id="sym-1158789"></a>

## FBehaviorTreeInstance::RemoveFromActiveAuxNodes

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 292 · function

```
void FBehaviorTreeInstance::RemoveFromActiveAuxNodes(UBTAuxiliaryNode * AuxNode)
```

Передаёт управление RemoveFromActiveAuxNodesImpl с аргументами AuxNode. Сам вызов записан как отдельная инструкция.

AST · строки 292–295

```
294 Вызывает RemoveFromActiveAuxNodesImpl(AuxNode)
```

<a id="sym-1158790"></a>

## FBehaviorTreeInstance::RemoveFromActiveAuxNodesImpl

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 297 · function

```
void FBehaviorTreeInstance::RemoveFromActiveAuxNodesImpl(UBTAuxiliaryNode * AuxNode)
```

AST · строки 297–304

```
299 Ветка препроцессора — #if DO_ENSURE
300   Вызывает ensureAlwaysMsgf(bIteratingNodes == false, TEXT("Removing aux node while iterating through them is not allowed."))
303 Вызывает MEM_STAT_UPDATE_WRAPPER(ActiveAuxNodes.RemoveSingleSwap(AuxNode))
```

<a id="sym-1158791"></a>

## FBehaviorTreeInstance::RemoveFromActiveAuxNodes

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 306 · function

```
void FBehaviorTreeInstance::RemoveFromActiveAuxNodes(UBehaviorTreeComponent & OwnerComp,UBTAuxiliaryNode * AuxNode)
```

AST · строки 306–313

```
308 Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("%hs %s") , __FUNCTION__ , *UBehaviorTreeTypes::DescribeNodeHelper(AuxNode))
312 Вызывает RemoveFromActiveAuxNodesImpl(AuxNode)
```

<a id="sym-1158792"></a>

## FBehaviorTreeInstance::ResetActiveAuxNodes

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 315 · function

```
void FBehaviorTreeInstance::ResetActiveAuxNodes()
```

AST · строки 315–321

```
317 Ветка препроцессора — #if DO_ENSURE
318   Вызывает ensureAlwaysMsgf(bIteratingNodes == false, TEXT("Resetting aux node list while iterating through them is not allowed."))
320 Вызывает MEM_STAT_UPDATE_WRAPPER(ActiveAuxNodes.Reset())
```

<a id="sym-1158793"></a>

## FBehaviorTreeInstance::AddToParallelTasks

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 323 · function

```
void FBehaviorTreeInstance::AddToParallelTasks(FBehaviorTreeParallelTask && ParallelTask)
```

AST · строки 323–329

```
325 Ветка препроцессора — #if DO_ENSURE
326   Вызывает ensureMsgf(ParallelTaskIndex == INDEX_NONE, TEXT("Adding to the the list of parallel tasks from ExecuteOnEachParallelTask is not allowed."))
328 Вызывает MEM_STAT_UPDATE_WRAPPER(ParallelTasks.Add(ParallelTask))
```

<a id="sym-1158794"></a>

## FBehaviorTreeInstance::RemoveParallelTaskAt

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 331 · function

```
void FBehaviorTreeInstance::RemoveParallelTaskAt(int32 TaskIndex)
```

AST · строки 331–340

```
333 Вызывает check(ParallelTasks.IsValidIndex(TaskIndex))
334 Ветка препроцессора — #if DO_ENSURE
335   Вызывает ensureMsgf(ParallelTaskIndex == INDEX_NONE || ParallelTaskIndex == TaskIndex, TEXT("Removing from the list of parallel tasks from ExecuteOnEachParallelTask is only supported for the current task. Otherwise the iteration is broken."))
339 Вызывает MEM_STAT_UPDATE_WRAPPER(ParallelTasks.RemoveAt(TaskIndex, /*Count=*/1, EAllowShrinking::No))
```

<a id="sym-1158795"></a>

## FBehaviorTreeInstance::MarkParallelTaskAsAbortingAt

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 342 · function

```
void FBehaviorTreeInstance::MarkParallelTaskAsAbortingAt(int32 TaskIndex)
```

AST · строки 342–346

```
344 Вызывает check(ParallelTasks.IsValidIndex(TaskIndex))
345 Записывает в ParallelTasks[TaskIndex].Status значение EBTTaskStatus::Aborting
```

<a id="sym-1158796"></a>

## FBehaviorTreeInstance::SetInstanceMemory

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 348 · function

```
void FBehaviorTreeInstance::SetInstanceMemory(const TArray<uint8> & Memory)
```

Передаёт управление MEM_STAT_UPDATE_WRAPPER с аргументами InstanceMemory = Memory. Сам вызов записан как отдельная инструкция.

AST · строки 348–351

```
350 Вызывает MEM_STAT_UPDATE_WRAPPER(InstanceMemory = Memory)
```

<a id="sym-1158797"></a>

## FBehaviorTreeInstance::ExecuteOnEachAuxNode

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 355 · function

```
void FBehaviorTreeInstance::ExecuteOnEachAuxNode(TFunctionRef<void (const UBTAuxiliaryNode &)> ExecFunc)
```

AST · строки 355–366

```
357 Ветка препроцессора — #if DO_ENSURE
358   Объявляет — TGuardValue<bool> IteratingGuard(bIteratingNodes, true);
361 Перебор — for (const UBTAuxiliaryNode* AuxNode : ActiveAuxNodes)
363   Вызывает check(AuxNode != NULL)
364   Вызывает ExecFunc(*AuxNode)
```

<a id="sym-1158798"></a>

## FBehaviorTreeInstance::ExecuteOnEachParallelTask

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 368 · function

```
void FBehaviorTreeInstance::ExecuteOnEachParallelTask(TFunctionRef<void (const FBehaviorTreeParallelTask &,const int32)> ExecFunc)
```

AST · строки 368–391

```
371 Цикл — for (int32 Index = 0; Index < ParallelTasks.Num(); ++Index)
373   Объявляет — const FBehaviorTreeParallelTask& ParallelTaskInfo = ParallelTasks[Index];
374   Объявляет — const UBTTaskNode* CachedParallelTask = ParallelTaskInfo.TaskNode;
375   Объявляет — const int32 CachedNumTasks = ParallelTasks.Num();
377   Ветка препроцессора — #if DO_ENSURE
378     Вызывает ensureAlways(ParallelTaskIndex == INDEX_NONE)
379     Объявляет — TGuardValue<int32> IndexGuard(ParallelTaskIndex, Index);
382   Вызывает ExecFunc(ParallelTaskInfo, Index)
384   Объявляет — const bool bIsStillValid = ParallelTasks.IsValidIndex(Index) && (ParallelTaskInfo.TaskNode == CachedParallelTask);
385   Если (!bIsStillValid)
388     Операция — Index--
```

<a id="sym-1158799"></a>

## FBehaviorTreeInstance::HasActiveNode

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 393 · function

```
bool FBehaviorTreeInstance::HasActiveNode(uint16 TestExecutionIndex) const
```

AST · строки 393–418

```
395 Если (ActiveNode && ActiveNode->GetExecutionIndex() == TestExecutionIndex)
397   Возвращает (ActiveNodeType == EBTActiveNode::ActiveTask)
400 Цикл — for (int32 Idx = 0; Idx < ParallelTasks.Num(); Idx++)
402   Объявляет — const FBehaviorTreeParallelTask& ParallelTask = ParallelTasks[Idx];
403   Если (ParallelTask.TaskNode && ParallelTask.TaskNode->GetExecutionIndex() == TestExecutionIndex)
405     Возвращает (ParallelTask.Status == EBTTaskStatus::Active)
409 Цикл — for (int32 Idx = 0; Idx < ActiveAuxNodes.Num(); Idx++)
411   Если (ActiveAuxNodes[Idx] && ActiveAuxNodes[Idx]->GetExecutionIndex() == TestExecutionIndex)
413     Возвращает true
417 Возвращает false
```

<a id="sym-1158800"></a>

## FBehaviorTreeInstance::DeactivateNodes

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 420 · function

```
void FBehaviorTreeInstance::DeactivateNodes(FBehaviorTreeSearchData & SearchData,uint16 InstanceIndex)
```

AST · строки 420–451

```
422 Цикл — for (int32 Idx = SearchData.PendingUpdates.Num() - 1; Idx >= 0; Idx--)
424   Объявляет — FBehaviorTreeSearchUpdate& UpdateInfo = SearchData.PendingUpdates[Idx];
425   Если (UpdateInfo.InstanceIndex == InstanceIndex && UpdateInfo.Mode == EBTNodeUpdateMode::Add)
427     Вызывает UE_VLOG(SearchData.OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Search node update[%s]: %s"), *UBehaviorTreeTypes::DescribeNodeUpdateMode(EBTNodeUpdateMode::Remove), *UBehaviorTreeTypes::DescribeNodeHelper(UpdateInfo.AuxNode ? (UBTNode*)UpdateInfo.AuxNode : (UBTNode*)UpdateInfo.TaskNode))
431     Вызывает SearchData.PendingUpdates.RemoveAt(Idx, EAllowShrinking::No)
435 Цикл — for (int32 Idx = 0; Idx < ParallelTasks.Num(); Idx++)
437   Объявляет — const FBehaviorTreeParallelTask& ParallelTask = ParallelTasks[Idx];
438   Если (ParallelTask.TaskNode && ParallelTask.Status == EBTTaskStatus::Active)
440     Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(ParallelTask.TaskNode, InstanceIndex, EBTNodeUpdateMode::Remove))
444 Цикл — for (int32 Idx = 0; Idx < ActiveAuxNodes.Num(); Idx++)
446   Если (ActiveAuxNodes[Idx])
448     Вызывает SearchData.AddUniqueUpdate(FBehaviorTreeSearchUpdate(ActiveAuxNodes[Idx], InstanceIndex, EBTNodeUpdateMode::Remove))
```

<a id="sym-1158801"></a>

## FBTNodeIndex::TakesPriorityOver

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 458 · function

```
bool FBTNodeIndex::TakesPriorityOver(const FBTNodeIndex & Other) const
```

AST · строки 458–468

```
461 Если (InstanceIndex != Other.InstanceIndex)
463   Возвращает InstanceIndex < Other.InstanceIndex
467 Возвращает ExecutionIndex < Other.ExecutionIndex
```

<a id="sym-1158802"></a>

## FBehaviorTreeSearchData::AddUniqueUpdate

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 476 · function

```
void FBehaviorTreeSearchData::AddUniqueUpdate(const FBehaviorTreeSearchUpdate & UpdateInfo)
```

AST · строки 476–518

```
478 Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT("Search node update[%s]: %s"), *UBehaviorTreeTypes::DescribeNodeUpdateMode(UpdateInfo.Mode), *UBehaviorTreeTypes::DescribeNodeHelper(UpdateInfo.AuxNode ? (UBTNode*)UpdateInfo.AuxNode : (UBTNode*)UpdateInfo.TaskNode))
482 Объявляет — bool bSkipAdding = false;
483 Цикл — for (int32 UpdateIndex = 0; UpdateIndex < PendingUpdates.Num(); UpdateIndex++)
485   Объявляет — const FBehaviorTreeSearchUpdate& Info = PendingUpdates[UpdateIndex];
486   Если (Info.AuxNode == UpdateInfo.AuxNode && Info.TaskNode == UpdateInfo.TaskNode)
489     Если (Info.Mode == UpdateInfo.Mode)
491       Вызывает UE_VLOG(OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT(">> skipped: duplicated operation"))
492       Записывает в bSkipAdding значение true
493       Выходит из ближайшего цикла или switch — break;
497     Записывает в bSkipAdding значение (Info.Mode == EBTNodeUpdateMode::Remove) || (UpdateInfo.Mode == EBTNodeUpdateMode::Remove)
498     Вызывает UE_CVLOG(bSkipAdding, OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT(">> skipped: paired add/remove"))
500     Вызывает PendingUpdates.RemoveAt(UpdateIndex, EAllowShrinking::No)
506 Если (!bSkipAdding && UpdateInfo.Mode == EBTNodeUpdateMode::Remove && UpdateInfo.AuxNode)
508   Объявляет — const bool bIsActive = OwnerComp.IsAuxNodeActive(UpdateInfo.AuxNode, UpdateInfo.InstanceIndex);
509   Записывает в bSkipAdding значение !bIsActive
510   Вызывает UE_CVLOG(bSkipAdding, OwnerComp.GetOwner(), LogBehaviorTree, Verbose, TEXT(">> skipped: did not push a remove to PendingUpdates due to inactive aux node"))
513 Если (!bSkipAdding)
515   Объявляет — const int32 Idx = PendingUpdates.Add(UpdateInfo);
516   Записывает в PendingUpdates[Idx].bPostUpdate значение (UpdateInfo.Mode == EBTNodeUpdateMode::Add) && (Cast<UBTService>(UpdateInfo.AuxNode) != NULL)
```

<a id="sym-1158803"></a>

## FBehaviorTreeSearchData::AssignSearchId

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 520 · function

```
void FBehaviorTreeSearchData::AssignSearchId()
```

AST · строки 520–524

```
522 Записывает в SearchId значение NextSearchId
523 Операция — NextSearchId++
```

<a id="sym-1158804"></a>

## FBehaviorTreeSearchData::Reset

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 526 · function

```
void FBehaviorTreeSearchData::Reset()
```

AST · строки 526–540

```
528 Вызывает PendingUpdates.Reset()
529 Вызывает PendingNotifies.Reset()
530 Записывает в SearchRootNode значение FBTNodeIndex()
531 Записывает в SearchStart значение FBTNodeIndex()
532 Записывает в SearchEnd значение FBTNodeIndex()
533 Записывает в RollbackInstanceIdx значение INDEX_NONE
534 Записывает в DeactivatedBranchStart значение FBTNodeIndex()
535 Записывает в DeactivatedBranchEnd значение FBTNodeIndex()
536 Записывает в bFilterOutRequestFromDeactivatedBranch значение false
537 Записывает в bSearchInProgress значение false
538 Записывает в bPostponeSearch значение false
539 Записывает в bPreserveActiveNodeMemoryOnRollback значение false
```

<a id="sym-1158805"></a>

## FBlackboardKeySelector::ResolveSelectedKey

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 545 · function

```
void FBlackboardKeySelector::ResolveSelectedKey(const UBlackboardData & BlackboardAsset)
```

AST · строки 545–563

```
547 Если (SelectedKeyName.IsNone() == false || !bNoneIsAllowedValue)
549   Если (SelectedKeyName.IsNone() && !bNoneIsAllowedValue)
551     Вызывает InitSelection(BlackboardAsset)
554   Записывает в SelectedKeyID значение BlackboardAsset.GetKeyID(SelectedKeyName)
555   Записывает в SelectedKeyType значение BlackboardAsset.GetKeyType(FBlackboard::FKey(IntCastChecked<uint16>(SelectedKeyID)))
556   Вызывает UE_CLOGF(IsSet() == false, LogBehaviorTree, Warning , "%ls> Failed to find key \'%ls\' in BB asset %ls. BB Key Selector will be set to \'Invalid\'" , *UBehaviorTreeTypes::GetBTLoggingContext() , *SelectedKeyName.ToString() , *BlackboardAsset.GetFullName() )
```

<a id="sym-1158806"></a>

## FBlackboardKeySelector::InitSelection

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 565 · function

```
void FBlackboardKeySelector::InitSelection(const UBlackboardData & BlackboardAsset)
```

AST · строки 565–596

```
567 Цикл — for (const UBlackboardData* It = &BlackboardAsset; It; It = It->Parent)
569   Цикл — for (int32 KeyIndex = 0; KeyIndex < It->Keys.Num(); KeyIndex++)
571     Объявляет — const FBlackboardEntry& EntryInfo = It->Keys[KeyIndex];
572     Если (EntryInfo.KeyType)
574       Объявляет — bool bFilterPassed = true;
575       Если (AllowedTypes.Num())
577         Записывает в bFilterPassed значение false
578         Цикл — for (int32 FilterIndex = 0; FilterIndex < AllowedTypes.Num(); FilterIndex++)
580           Если (EntryInfo.KeyType->IsAllowedByFilter(AllowedTypes[FilterIndex]))
582             Записывает в bFilterPassed значение true
583             Выходит из ближайшего цикла или switch — break;
588       Если (bFilterPassed)
590         Записывает в SelectedKeyName значение EntryInfo.EntryName
591         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1158807"></a>

## UE::BlackboardKeySelector::CreateFilter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 601 · function

```
TNotNull<T * > UE::BlackboardKeySelector::CreateFilter(const FName PropertyName)
```

AST · строки 601–607

```
603 Возвращает static_cast<T*>(NewObject<T>( GetTransientPackage() , MakeUniqueObjectName(GetTransientPackage(), T::StaticClass(), *FString::Printf(TEXT("%s_%s"), *PropertyName.ToString(), *T::StaticClass()->GetName())) , RF_Public))
```

<a id="sym-1158808"></a>

## FBlackboardKeySelector::AddObjectFilter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 610 · function

```
void FBlackboardKeySelector::AddObjectFilter(UObject *,const FName PropertyName,TSubclassOf<UObject> AllowedClass)
```

AST · строки 610–615

```
612 Объявляет — UBlackboardKeyType_Object* FilterOb = UE::BlackboardKeySelector::CreateFilter<UBlackboardKeyType_Object>(PropertyName);
613 Записывает в FilterOb->BaseClass значение AllowedClass
614 Вызывает AllowedTypes.Add(FilterOb)
```

<a id="sym-1158809"></a>

## FBlackboardKeySelector::AddClassFilter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 617 · function

```
void FBlackboardKeySelector::AddClassFilter(UObject *,const FName PropertyName,TSubclassOf<UObject> AllowedClass)
```

AST · строки 617–622

```
619 Объявляет — UBlackboardKeyType_Class* FilterOb = UE::BlackboardKeySelector::CreateFilter<UBlackboardKeyType_Class>(PropertyName);
620 Записывает в FilterOb->BaseClass значение AllowedClass
621 Вызывает AllowedTypes.Add(FilterOb)
```

<a id="sym-1158810"></a>

## FBlackboardKeySelector::AddEnumFilter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 624 · function

```
void FBlackboardKeySelector::AddEnumFilter(UObject *,const FName PropertyName,UEnum * AllowedEnum)
```

AST · строки 624–629

```
626 Объявляет — UBlackboardKeyType_Enum* FilterOb = UE::BlackboardKeySelector::CreateFilter<UBlackboardKeyType_Enum>(PropertyName);
627 Записывает в FilterOb->EnumType значение AllowedEnum
628 Вызывает AllowedTypes.Add(FilterOb)
```

<a id="sym-1158811"></a>

## FBlackboardKeySelector::AddNativeEnumFilter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 631 · function

```
void FBlackboardKeySelector::AddNativeEnumFilter(UObject *,const FName PropertyName,const FString & AllowedEnumName)
```

AST · строки 631–636

```
633 Объявляет — UBlackboardKeyType_NativeEnum* FilterOb = UE::BlackboardKeySelector::CreateFilter<UBlackboardKeyType_NativeEnum>(PropertyName);
634 Записывает в FilterOb->EnumName значение AllowedEnumName
635 Вызывает AllowedTypes.Add(FilterOb)
```

<a id="sym-1158812"></a>

## FBlackboardKeySelector::AddIntFilter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 638 · function

```
void FBlackboardKeySelector::AddIntFilter(UObject *,const FName PropertyName)
```

AST · строки 638–641

```
640 Вызывает AllowedTypes.Add(UE::BlackboardKeySelector::CreateFilter<UBlackboardKeyType_Int>(PropertyName))
```

<a id="sym-1158813"></a>

## FBlackboardKeySelector::AddFloatFilter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 643 · function

```
void FBlackboardKeySelector::AddFloatFilter(UObject *,const FName PropertyName)
```

AST · строки 643–646

```
645 Вызывает AllowedTypes.Add(UE::BlackboardKeySelector::CreateFilter<UBlackboardKeyType_Float>(PropertyName))
```

<a id="sym-1158814"></a>

## FBlackboardKeySelector::AddBoolFilter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 648 · function

```
void FBlackboardKeySelector::AddBoolFilter(UObject *,const FName PropertyName)
```

AST · строки 648–651

```
650 Вызывает AllowedTypes.Add(UE::BlackboardKeySelector::CreateFilter<UBlackboardKeyType_Bool>(PropertyName))
```

<a id="sym-1158815"></a>

## FBlackboardKeySelector::AddVectorFilter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 653 · function

```
void FBlackboardKeySelector::AddVectorFilter(UObject *,const FName PropertyName)
```

AST · строки 653–656

```
655 Вызывает AllowedTypes.Add(UE::BlackboardKeySelector::CreateFilter<UBlackboardKeyType_Vector>(PropertyName))
```

<a id="sym-1158816"></a>

## FBlackboardKeySelector::AddRotatorFilter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 658 · function

```
void FBlackboardKeySelector::AddRotatorFilter(UObject *,const FName PropertyName)
```

AST · строки 658–661

```
660 Вызывает AllowedTypes.Add(UE::BlackboardKeySelector::CreateFilter<UBlackboardKeyType_Rotator>(PropertyName))
```

<a id="sym-1158817"></a>

## FBlackboardKeySelector::AddStringFilter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 663 · function

```
void FBlackboardKeySelector::AddStringFilter(UObject *,const FName PropertyName)
```

AST · строки 663–666

```
665 Вызывает AllowedTypes.Add(UE::BlackboardKeySelector::CreateFilter<UBlackboardKeyType_String>(PropertyName))
```

<a id="sym-1158818"></a>

## FBlackboardKeySelector::AddNameFilter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 668 · function

```
void FBlackboardKeySelector::AddNameFilter(UObject *,const FName PropertyName)
```

AST · строки 668–671

```
670 Вызывает AllowedTypes.Add(UE::BlackboardKeySelector::CreateFilter<UBlackboardKeyType_Name>(PropertyName))
```

<a id="sym-1158819"></a>

## FBlackboardKeySelector::AddStructFilter

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 673 · function

```
void FBlackboardKeySelector::AddStructFilter(UObject *,const FName PropertyName,const UScriptStruct * AllowedStruct)
```

AST · строки 673–678

```
675 Объявляет — UBlackboardKeyType_Struct* FilterOb = UE::BlackboardKeySelector::CreateFilter<UBlackboardKeyType_Struct>(PropertyName);
676 Вызывает FilterOb->DefaultValue.InitializeAs(AllowedStruct)
677 Вызывает AllowedTypes.Add(FilterOb)
```

<a id="sym-1158820"></a>

## FBlackboardKeySelector::PreSave

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 681 · function

```
void FBlackboardKeySelector::PreSave(const UObject * Outer,const UBlackboardData & Blackboard,FName PropertyName)
```

AST · строки 681–726

```
683 Если (!SelectedKeyName.IsNone())
685   Объявляет — const TCHAR* ResetValueMessage = bNoneIsAllowedValue ? TEXT("Resetting selected key to none.") : TEXT("Setting the key to first matching key.");
686   Объявляет — const FBlackboard::FKey Id = Blackboard.GetKeyID(SelectedKeyName);
687   Если (Id != FBlackboard::InvalidKey)
689     Если (const FBlackboardEntry* BlackboardEntry = Blackboard.GetKey(Id))
691       Если (AllowedTypes.Num() > 0)
693         Перебор — for (UBlackboardKeyType* AllowedType : AllowedTypes)
695           Если (BlackboardEntry->KeyType->IsAllowedByFilter(AllowedType))
697             Завершает вызов без значения
701       Иначе
703         Завершает вызов без значения
705       Вызывает UE_LOGF(LogBehaviorTree, Warning, "%ls in node %ls in bt %ls is bound to key %ls in blackboard %ls but the key type isn't allowed. %ls", *PropertyName.ToString(), *GetNameSafe(Outer), Outer ? *GetNameSafe(Outer->GetTypedOuter<UBehaviorTree>()) : TEXT("None"), *SelectedKeyName.ToString(), *Blackboard.GetFullName(), ResetValueMessage)
707     Иначе
709       Вызывает UE_LOGF(LogBehaviorTree, Warning, "%ls in node %ls in bt %ls is bound to key %ls in blackboard %ls but the key doesn't exist. %ls", *PropertyName.ToString(), *GetNameSafe(Outer), Outer ? *GetNameSafe(Outer->GetTypedOuter<UBehaviorTree>()) : TEXT("None"), *SelectedKeyName.ToString(), *Blackboard.GetFullName(), ResetValueMessage)
712   Иначе
714     Вызывает UE_LOGF(LogBehaviorTree, Warning, "%ls in node %ls in bt %ls is bound to key %ls in blackboard %ls but the key doesn't exist. %ls", *PropertyName.ToString(), *GetNameSafe(Outer), Outer ? *GetNameSafe(Outer->GetTypedOuter<UBehaviorTree>()) : TEXT("None"), *SelectedKeyName.ToString(), *Blackboard.GetFullName(), ResetValueMessage)
717   Если (bNoneIsAllowedValue)
719     Вызывает InitSelection(Blackboard)
721   Иначе
723     Записывает в SelectedKeyName значение NAME_None
```

<a id="sym-1158821"></a>

## UBehaviorTreeTypes::DescribeNodeResult

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 734 · function

```
FString UBehaviorTreeTypes::DescribeNodeResult(EBTNodeResult::Type NodeResult)
```

AST · строки 734–738

```
736 Объявляет — static FString ResultDesc[] = { TEXT("Succeeded"), TEXT("Failed"), TEXT("Aborted"), TEXT("InProgress") };
737 Возвращает (NodeResult < UE_ARRAY_COUNT(ResultDesc)) ? ResultDesc[NodeResult] : FString()
```

<a id="sym-1158822"></a>

## UBehaviorTreeTypes::DescribeFlowAbortMode

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 740 · function

```
FString UBehaviorTreeTypes::DescribeFlowAbortMode(EBTFlowAbortMode::Type AbortMode)
```

AST · строки 740–744

```
742 Объявляет — static FString AbortModeDesc[] = { TEXT("None"), TEXT("Lower Priority"), TEXT("Self"), TEXT("Both") };
743 Возвращает (AbortMode < UE_ARRAY_COUNT(AbortModeDesc)) ? AbortModeDesc[AbortMode] : FString()
```

<a id="sym-1158823"></a>

## UBehaviorTreeTypes::DescribeActiveNode

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 746 · function

```
FString UBehaviorTreeTypes::DescribeActiveNode(EBTActiveNode::Type ActiveNodeType)
```

AST · строки 746–750

```
748 Объявляет — static FString ActiveDesc[] = { TEXT("Composite"), TEXT("ActiveTask"), TEXT("AbortingTask"), TEXT("InactiveTask") };
749 Возвращает (ActiveNodeType < UE_ARRAY_COUNT(ActiveDesc)) ? ActiveDesc[ActiveNodeType] : FString()
```

<a id="sym-1158824"></a>

## UBehaviorTreeTypes::DescribeTaskStatus

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 752 · function

```
FString UBehaviorTreeTypes::DescribeTaskStatus(EBTTaskStatus::Type TaskStatus)
```

AST · строки 752–756

```
754 Объявляет — static FString TaskStatusDesc[] = { TEXT("Active"), TEXT("Aborting"), TEXT("Inactive") };
755 Возвращает (TaskStatus < UE_ARRAY_COUNT(TaskStatusDesc)) ? TaskStatusDesc[TaskStatus] : FString()
```

<a id="sym-1158825"></a>

## UBehaviorTreeTypes::DescribeNodeUpdateMode

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 758 · function

```
FString UBehaviorTreeTypes::DescribeNodeUpdateMode(EBTNodeUpdateMode::Type UpdateMode)
```

AST · строки 758–762

```
760 Объявляет — static FString UpdateModeDesc[] = { TEXT("Unknown"), TEXT("Add"), TEXT("Remove") };
761 Возвращает (UpdateMode < UE_ARRAY_COUNT(UpdateModeDesc)) ? UpdateModeDesc[UpdateMode] : FString()
```

<a id="sym-1158826"></a>

## UBehaviorTreeTypes::DescribeNodeHelper

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 764 · function

```
FString UBehaviorTreeTypes::DescribeNodeHelper(const UBTNode * Node)
```

AST · строки 764–767

```
766 Возвращает Node ? FString::Printf(TEXT("%s::%s[%d]"), *GetNameSafe(Node->GetTreeAsset()), *Node->GetNodeName(), Node->GetExecutionIndex()) : FString()
```

<a id="sym-1158827"></a>

## UBehaviorTreeTypes::GetShortTypeName

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 769 · function

```
FString UBehaviorTreeTypes::GetShortTypeName(const UObject * Ob)
```

AST · строки 769–789

```
771 Если ((Ob == nullptr) || (Ob->GetClass() == nullptr))
773   Возвращает TEXT("None")
776 Если (Ob->GetClass()->HasAnyClassFlags(CLASS_CompiledFromBlueprint))
778   Возвращает Ob->GetClass()->GetName().LeftChop(2)
781 Объявляет — FString TypeDesc = Ob->GetClass()->GetName();
782 Объявляет — const int32 ShortNameIdx = TypeDesc.Find(TEXT("_"), ESearchCase::CaseSensitive);
783 Если (ShortNameIdx != INDEX_NONE)
785   Вызывает TypeDesc.MidInline(ShortNameIdx + 1, MAX_int32, EAllowShrinking::No)
788 Возвращает TypeDesc
```

<a id="sym-1158828"></a>

## UBehaviorTreeTypes::SetBTLoggingContext

Source/Runtime/AIModule/Private/BehaviorTree/BehaviorTreeTypes.cpp, строка 791 · function

```
void UBehaviorTreeTypes::SetBTLoggingContext(const UBTNode * NewBTLoggingContext)
```

AST · строки 791–794

```
793 Записывает в BTLoggingContext значение DescribeNodeHelper(NewBTLoggingContext)
```

<a id="sym-1158829"></a>

## UBlackboardKeyType::UBlackboardKeyType

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 8 · function

```
UBlackboardKeyType::UBlackboardKeyType(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–14

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в ValueSize значение 0
11 Записывает в SupportedOp значение EBlackboardKeyOperation::Basic
12 Записывает в bCreateKeyInstance значение false
13 Записывает в bIsInstanced значение false
```

<a id="sym-1158830"></a>

## UBlackboardKeyType::PreInitialize

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 16 · function

```
void UBlackboardKeyType::PreInitialize(UBlackboardComponent & OwnerComp)
```

AST · строки 16–19

```
17 Пустое тело функции.
```

<a id="sym-1158831"></a>

## UBlackboardKeyType::InitializeKey

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 21 · function

```
void UBlackboardKeyType::InitializeKey(UBlackboardComponent & OwnerComp,FBlackboard::FKey KeyID)
```

AST · строки 21–40

```
23 Объявляет — uint8* RawData = OwnerComp.GetKeyRawData(KeyID);
25 Если (bCreateKeyInstance)
27   Объявляет — FBlackboardInstancedKeyMemory* MyMemory = (FBlackboardInstancedKeyMemory*)RawData;
28   Объявляет — UBlackboardKeyType* KeyInstance = DuplicateObject<UBlackboardKeyType>(this, &OwnerComp);
29   Записывает в KeyInstance->bIsInstanced значение true
30   Записывает в MyMemory->KeyIdx значение KeyID
31   Записывает в OwnerComp.KeyInstances[KeyID] значение KeyInstance
33   Объявляет — uint8* InstanceMemoryBlock = RawData + sizeof(FBlackboardInstancedKeyMemory);
34   Вызывает KeyInstance->InitializeMemory(OwnerComp, InstanceMemoryBlock)
36 Иначе
38   Вызывает InitializeMemory(OwnerComp, RawData)
```

<a id="sym-1158832"></a>

## UBlackboardKeyType::GetKeyInstance

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 42 · function

```
UBlackboardKeyType * UBlackboardKeyType::GetKeyInstance(UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

AST · строки 42–47

```
44 Объявляет — FBlackboardInstancedKeyMemory* MyMemory = (FBlackboardInstancedKeyMemory*)MemoryBlock;
45 Возвращает MyMemory && OwnerComp.KeyInstances.IsValidIndex(MyMemory->KeyIdx) ? OwnerComp.KeyInstances[MyMemory->KeyIdx] : NULL
```

<a id="sym-1158833"></a>

## UBlackboardKeyType::GetKeyInstance

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 49 · function

```
const UBlackboardKeyType * UBlackboardKeyType::GetKeyInstance(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

AST · строки 49–54

```
51 Объявляет — FBlackboardInstancedKeyMemory* MyMemory = (FBlackboardInstancedKeyMemory*)MemoryBlock;
52 Возвращает MyMemory && OwnerComp.KeyInstances.IsValidIndex(MyMemory->KeyIdx) ? OwnerComp.KeyInstances[MyMemory->KeyIdx] : NULL
```

<a id="sym-1158834"></a>

## UBlackboardKeyType::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 56 · function

```
void UBlackboardKeyType::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

AST · строки 56–59

```
57 Пустое тело функции.
```

<a id="sym-1158835"></a>

## UBlackboardKeyType::WrappedFree

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 61 · function

```
void UBlackboardKeyType::WrappedFree(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

AST · строки 61–71

```
63 Если (HasInstance())
65   Объявляет — UBlackboardKeyType* InstancedKey = GetKeyInstance(OwnerComp, MemoryBlock);
66   Объявляет — uint8* InstanceMemoryBlock = MemoryBlock + sizeof(FBlackboardInstancedKeyMemory);
67   Возвращает InstancedKey->FreeMemory(OwnerComp, InstanceMemoryBlock)
70 Возвращает FreeMemory(OwnerComp, MemoryBlock)
```

<a id="sym-1158836"></a>

## UBlackboardKeyType::FreeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 73 · function

```
void UBlackboardKeyType::FreeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

AST · строки 73–76

```
74 Пустое тело функции.
```

<a id="sym-1158837"></a>

## UBlackboardKeyType::WrappedGetLocation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 78 · function

```
bool UBlackboardKeyType::WrappedGetLocation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,FVector & Location) const
```

AST · строки 78–88

```
80 Если (HasInstance())
82   Объявляет — const UBlackboardKeyType* InstancedKey = GetKeyInstance(OwnerComp, MemoryBlock);
83   Объявляет — const uint8* InstanceMemoryBlock = MemoryBlock + sizeof(FBlackboardInstancedKeyMemory);
84   Возвращает InstancedKey->GetLocation(OwnerComp, InstanceMemoryBlock, Location)
87 Возвращает GetLocation(OwnerComp, MemoryBlock, Location)
```

<a id="sym-1158838"></a>

## UBlackboardKeyType::GetLocation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 90 · function

```
bool UBlackboardKeyType::GetLocation(const UBlackboardComponent & OwnerComp,const uint8 * RawData,FVector & Location) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 90–93

```
92 Возвращает false
```

<a id="sym-1158839"></a>

## UBlackboardKeyType::WrappedGetRotation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 95 · function

```
bool UBlackboardKeyType::WrappedGetRotation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,FRotator & Rotation) const
```

AST · строки 95–105

```
97 Если (HasInstance())
99   Объявляет — const UBlackboardKeyType* InstancedKey = GetKeyInstance(OwnerComp, MemoryBlock);
100   Объявляет — const uint8* InstanceMemoryBlock = MemoryBlock + sizeof(FBlackboardInstancedKeyMemory);
101   Возвращает InstancedKey->GetRotation(OwnerComp, InstanceMemoryBlock, Rotation)
104 Возвращает GetRotation(OwnerComp, MemoryBlock, Rotation)
```

<a id="sym-1158840"></a>

## UBlackboardKeyType::GetRotation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 107 · function

```
bool UBlackboardKeyType::GetRotation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,FRotator & Rotation) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 107–110

```
109 Возвращает false
```

<a id="sym-1158841"></a>

## UBlackboardKeyType::WrappedClear

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 112 · function

```
void UBlackboardKeyType::WrappedClear(const UBlackboardComponent & OwnerComp,uint8 * MemoryBlock) const
```

AST · строки 112–126

```
114 Объявляет — UBlackboardComponent& MutableOwner = (UBlackboardComponent&)OwnerComp;
115 Если (HasInstance())
117   Объявляет — UBlackboardKeyType* InstancedKey = GetKeyInstance(MutableOwner, MemoryBlock);
118   Объявляет — uint8* InstanceMemoryBlock = MemoryBlock + sizeof(FBlackboardInstancedKeyMemory);
119   Вызывает InstancedKey->Clear(MutableOwner, InstanceMemoryBlock)
121 Иначе
123   Объявляет — UBlackboardKeyType* MutableKey = (UBlackboardKeyType*)this;
124   Вызывает MutableKey->Clear(MutableOwner, MemoryBlock)
```

<a id="sym-1158842"></a>

## UBlackboardKeyType::Clear

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 128 · function

```
void UBlackboardKeyType::Clear(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

AST · строки 128–131

```
130 Вызывает FMemory::Memzero(MemoryBlock, GetValueSize())
```

<a id="sym-1158843"></a>

## UBlackboardKeyType::WrappedIsEmpty

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 133 · function

```
bool UBlackboardKeyType::WrappedIsEmpty(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

AST · строки 133–143

```
135 Если (HasInstance())
137   Объявляет — const UBlackboardKeyType* InstancedKey = GetKeyInstance(OwnerComp, MemoryBlock);
138   Объявляет — const uint8* InstanceMemoryBlock = MemoryBlock + sizeof(FBlackboardInstancedKeyMemory);
139   Возвращает InstancedKey->IsEmpty(OwnerComp, InstanceMemoryBlock)
142 Возвращает IsEmpty(OwnerComp, MemoryBlock)
```

<a id="sym-1158844"></a>

## UBlackboardKeyType::IsEmpty

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 145 · function

```
bool UBlackboardKeyType::IsEmpty(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

AST · строки 145–156

```
147 Цикл — for (int32 ByteIndex = 0; ByteIndex < GetValueSize(); ++ByteIndex)
149   Если (MemoryBlock[ByteIndex] != uint8(0))
151     Возвращает false
155 Возвращает true
```

<a id="sym-1158845"></a>

## UBlackboardKeyType::WrappedTestBasicOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 158 · function

```
bool UBlackboardKeyType::WrappedTestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

AST · строки 158–168

```
160 Если (HasInstance())
162   Объявляет — const UBlackboardKeyType* InstancedKey = GetKeyInstance(OwnerComp, MemoryBlock);
163   Объявляет — const uint8* InstanceMemoryBlock = MemoryBlock + sizeof(FBlackboardInstancedKeyMemory);
164   Возвращает InstancedKey->TestBasicOperation(OwnerComp, InstanceMemoryBlock, Op)
167 Возвращает TestBasicOperation(OwnerComp, MemoryBlock, Op)
```

<a id="sym-1158846"></a>

## UBlackboardKeyType::TestBasicOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 170 · function

```
bool UBlackboardKeyType::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–173

```
172 Возвращает false
```

<a id="sym-1158847"></a>

## UBlackboardKeyType::WrappedTestArithmeticOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 175 · function

```
bool UBlackboardKeyType::WrappedTestArithmeticOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EArithmeticKeyOperation::Type Op,int32 OtherIntValue,float OtherFloatValue) const
```

AST · строки 175–185

```
177 Если (HasInstance())
179   Объявляет — const UBlackboardKeyType* InstancedKey = GetKeyInstance(OwnerComp, MemoryBlock);
180   Объявляет — const uint8* InstanceMemoryBlock = MemoryBlock + sizeof(FBlackboardInstancedKeyMemory);
181   Возвращает InstancedKey->TestArithmeticOperation(OwnerComp, InstanceMemoryBlock, Op, OtherIntValue, OtherFloatValue)
184 Возвращает TestArithmeticOperation(OwnerComp, MemoryBlock, Op, OtherIntValue, OtherFloatValue)
```

<a id="sym-1158848"></a>

## UBlackboardKeyType::TestArithmeticOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 187 · function

```
bool UBlackboardKeyType::TestArithmeticOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EArithmeticKeyOperation::Type Op,int32 OtherIntValue,float OtherFloatValue) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 187–190

```
189 Возвращает false
```

<a id="sym-1158849"></a>

## UBlackboardKeyType::WrappedTestTextOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 192 · function

```
bool UBlackboardKeyType::WrappedTestTextOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,ETextKeyOperation::Type Op,const FString & OtherString) const
```

AST · строки 192–202

```
194 Если (HasInstance())
196   Объявляет — const UBlackboardKeyType* InstancedKey = GetKeyInstance(OwnerComp, MemoryBlock);
197   Объявляет — const uint8* InstanceMemoryBlock = MemoryBlock + sizeof(FBlackboardInstancedKeyMemory);
198   Возвращает InstancedKey->TestTextOperation(OwnerComp, InstanceMemoryBlock, Op, OtherString)
201 Возвращает TestTextOperation(OwnerComp, MemoryBlock, Op, OtherString)
```

<a id="sym-1158850"></a>

## UBlackboardKeyType::TestTextOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 204 · function

```
bool UBlackboardKeyType::TestTextOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,ETextKeyOperation::Type Op,const FString & OtherString) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 204–207

```
206 Возвращает false
```

<a id="sym-1158851"></a>

## UBlackboardKeyType::WrappedDescribeValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 209 · function

```
FString UBlackboardKeyType::WrappedDescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

AST · строки 209–219

```
211 Если (HasInstance())
213   Объявляет — const UBlackboardKeyType* InstancedKey = GetKeyInstance(OwnerComp, MemoryBlock);
214   Объявляет — const uint8* InstanceMemoryBlock = MemoryBlock + sizeof(FBlackboardInstancedKeyMemory);
215   Возвращает InstancedKey->DescribeValue(OwnerComp, InstanceMemoryBlock)
218 Возвращает DescribeValue(OwnerComp, MemoryBlock)
```

<a id="sym-1158852"></a>

## UBlackboardKeyType::DescribeValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 221 · function

```
FString UBlackboardKeyType::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 221–230

```
223 Объявляет — FString DescBytes;
224 Цикл — for (int32 ValueIndex = 0; ValueIndex < ValueSize; ValueIndex++)
226   Обновляет DescBytes операцией += с FString::Printf(TEXT("%X"), RawData[ValueIndex])
229 Возвращает DescBytes.Len() ? (FString("0x") + DescBytes) : FString("empty")
```

<a id="sym-1158853"></a>

## UBlackboardKeyType::CompareValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 232 · function

```
EBlackboardCompare::Type UBlackboardKeyType::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 232–237

```
235 Объявляет — const int32 MemCmp = FMemory::Memcmp(MemoryBlock, OtherMemoryBlock, GetValueSize());
236 Возвращает MemCmp ? EBlackboardCompare::NotEqual : EBlackboardCompare::Equal
```

<a id="sym-1158854"></a>

## UBlackboardKeyType::CopyValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 239 · function

```
void UBlackboardKeyType::CopyValues(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock,const UBlackboardKeyType * SourceKeyOb,const uint8 * SourceBlock)
```

AST · строки 239–242

```
241 Вызывает FMemory::Memcpy(MemoryBlock, SourceBlock, GetValueSize())
```

<a id="sym-1158855"></a>

## UBlackboardKeyType::IsAllowedByFilter

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 244 · function

```
bool UBlackboardKeyType::IsAllowedByFilter(UBlackboardKeyType * FilterOb) const
```

AST · строки 244–247

```
246 Возвращает GetClass() == (FilterOb ? FilterOb->GetClass() : NULL)
```

<a id="sym-1158856"></a>

## UBlackboardKeyType::DescribeSelf

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 249 · function

```
FString UBlackboardKeyType::DescribeSelf() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 249–252

```
251 Возвращает FString()
```

<a id="sym-1158857"></a>

## UBlackboardKeyType::DescribeArithmeticParam

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 254 · function

```
FString UBlackboardKeyType::DescribeArithmeticParam(int32 IntValue,float FloatValue) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 254–257

```
256 Возвращает FString()
```

<a id="sym-1158858"></a>

## UBlackboardKeyType::UpdateDeprecatedKey

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType.cpp, строка 262 · function

```
UBlackboardKeyType * UBlackboardKeyType::UpdateDeprecatedKey()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 262–265

```
264 Возвращает nullptr
```

<a id="sym-1158859"></a>

## UBlackboardKeyType_Bool::UBlackboardKeyType_Bool

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Bool.cpp, строка 9 · function

```
UBlackboardKeyType_Bool::UBlackboardKeyType_Bool(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в ValueSize значение sizeof(uint8)
12 Записывает в SupportedOp значение EBlackboardKeyOperation::Basic
```

<a id="sym-1158860"></a>

## UBlackboardKeyType_Bool::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Bool.cpp, строка 15 · function

```
bool UBlackboardKeyType_Bool::GetValue(const UBlackboardKeyType_Bool * KeyOb,const uint8 * RawData)
```

AST · строки 15–18

```
17 Возвращает GetValueFromMemory<uint8>(RawData) != 0
```

<a id="sym-1158861"></a>

## UBlackboardKeyType_Bool::SetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Bool.cpp, строка 20 · function

```
bool UBlackboardKeyType_Bool::SetValue(UBlackboardKeyType_Bool * KeyOb,uint8 * RawData,bool bValue)
```

AST · строки 20–23

```
22 Возвращает SetValueInMemory<uint8>(RawData, bValue)
```

<a id="sym-1158862"></a>

## UBlackboardKeyType_Bool::CompareValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Bool.cpp, строка 25 · function

```
EBlackboardCompare::Type UBlackboardKeyType_Bool::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 25–32

```
28 Объявляет — const bool MyValue = GetValue(this, MemoryBlock);
29 Объявляет — const bool OtherValue = GetValue((UBlackboardKeyType_Bool*)OtherKeyOb, OtherMemoryBlock);
31 Возвращает (MyValue == OtherValue) ? EBlackboardCompare::Equal : EBlackboardCompare::NotEqual
```

<a id="sym-1158863"></a>

## UBlackboardKeyType_Bool::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Bool.cpp, строка 34 · function

```
void UBlackboardKeyType_Bool::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

Передаёт управление SetValue с аргументами this, MemoryBlock, bDefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает SetValue(this, MemoryBlock, bDefaultValue)
```

<a id="sym-1158864"></a>

## UBlackboardKeyType_Bool::DescribeValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Bool.cpp, строка 39 · function

```
FString UBlackboardKeyType_Bool::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 39–42

```
41 Возвращает GetValue(this, RawData) ? TEXT("true") : TEXT("false")
```

<a id="sym-1158865"></a>

## UBlackboardKeyType_Bool::TestBasicOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Bool.cpp, строка 44 · function

```
bool UBlackboardKeyType_Bool::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

AST · строки 44–48

```
46 Объявляет — const bool Value = GetValue(this, MemoryBlock);
47 Возвращает (Op == EBasicKeyOperation::Set) ? Value : !Value
```

<a id="sym-1158866"></a>

## UBlackboardKeyType_Class::UBlackboardKeyType_Class

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Class.cpp, строка 11 · function

```
UBlackboardKeyType_Class::UBlackboardKeyType_Class(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–16

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ValueSize значение sizeof(TWeakObjectPtr<UClass>)
14 Записывает в BaseClass значение UObject::StaticClass()
15 Записывает в SupportedOp значение EBlackboardKeyOperation::Basic
```

<a id="sym-1158867"></a>

## UBlackboardKeyType_Class::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Class.cpp, строка 18 · function

```
UClass * UBlackboardKeyType_Class::GetValue(const UBlackboardKeyType_Class * KeyOb,const uint8 * RawData)
```

AST · строки 18–22

```
20 Объявляет — TWeakObjectPtr<UClass> WeakObjPtr = GetValueFromMemory< TWeakObjectPtr<UClass> >(RawData);
21 Возвращает WeakObjPtr.Get()
```

<a id="sym-1158868"></a>

## UBlackboardKeyType_Class::SetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Class.cpp, строка 24 · function

```
bool UBlackboardKeyType_Class::SetValue(UBlackboardKeyType_Class * KeyOb,uint8 * RawData,UClass * Value)
```

AST · строки 24–28

```
26 Объявляет — TWeakObjectPtr<UClass> WeakObjPtr(Value);
27 Возвращает SetWeakObjectInMemory<UClass>(RawData, WeakObjPtr)
```

<a id="sym-1158869"></a>

## UBlackboardKeyType_Class::CompareValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Class.cpp, строка 30 · function

```
EBlackboardCompare::Type UBlackboardKeyType_Class::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 30–37

```
33 Объявляет — const UClass* MyValue = GetValue(this, MemoryBlock);
34 Объявляет — const UClass* OtherValue = GetValue((UBlackboardKeyType_Class*)OtherKeyOb, OtherMemoryBlock);
36 Возвращает (MyValue == OtherValue) ? EBlackboardCompare::Equal : EBlackboardCompare::NotEqual
```

<a id="sym-1158870"></a>

## UBlackboardKeyType_Class::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Class.cpp, строка 39 · function

```
void UBlackboardKeyType_Class::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

Передаёт управление SetValue с аргументами this, MemoryBlock, DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает SetValue(this, MemoryBlock, DefaultValue)
```

<a id="sym-1158871"></a>

## UBlackboardKeyType_Class::DescribeValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Class.cpp, строка 44 · function

```
FString UBlackboardKeyType_Class::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 44–47

```
46 Возвращает *GetNameSafe(GetValue(this, RawData))
```

<a id="sym-1158872"></a>

## UBlackboardKeyType_Class::DescribeSelf

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Class.cpp, строка 49 · function

```
FString UBlackboardKeyType_Class::DescribeSelf() const
```

AST · строки 49–52

```
51 Возвращает *GetNameSafe(BaseClass)
```

<a id="sym-1158873"></a>

## UBlackboardKeyType_Class::IsAllowedByFilter

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Class.cpp, строка 54 · function

```
bool UBlackboardKeyType_Class::IsAllowedByFilter(UBlackboardKeyType * FilterOb) const
```

AST · строки 54–58

```
56 Объявляет — UBlackboardKeyType_Class* FilterClass = Cast<UBlackboardKeyType_Class>(FilterOb);
57 Возвращает (FilterClass && (FilterClass->BaseClass == BaseClass || BaseClass->IsChildOf(FilterClass->BaseClass)))
```

<a id="sym-1158874"></a>

## UBlackboardKeyType_Class::TestBasicOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Class.cpp, строка 60 · function

```
bool UBlackboardKeyType_Class::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

AST · строки 60–64

```
62 Объявляет — TWeakObjectPtr<UClass> WeakObjPtr = GetValueFromMemory< TWeakObjectPtr<UClass> >(MemoryBlock);
63 Возвращает (Op == EBasicKeyOperation::Set) ? WeakObjPtr.IsValid() : !WeakObjPtr.IsValid()
```

<a id="sym-1158875"></a>

## UBlackboardKeyType_Enum::UBlackboardKeyType_Enum

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Enum.cpp, строка 16 · function

```
UBlackboardKeyType_Enum::UBlackboardKeyType_Enum(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–20

```
16 Инициализирует — : Super(ObjectInitializer)
18 Записывает в ValueSize значение sizeof(FDataType)
19 Записывает в SupportedOp значение EBlackboardKeyOperation::Arithmetic
```

<a id="sym-1158876"></a>

## UBlackboardKeyType_Enum::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Enum.cpp, строка 22 · function

```
UBlackboardKeyType_Enum::FDataType UBlackboardKeyType_Enum::GetValue(const UBlackboardKeyType_Enum * KeyOb,const uint8 * RawData)
```

AST · строки 22–25

```
24 Возвращает GetValueFromMemory<FDataType>(RawData)
```

<a id="sym-1158877"></a>

## UBlackboardKeyType_Enum::SetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Enum.cpp, строка 27 · function

```
bool UBlackboardKeyType_Enum::SetValue(UBlackboardKeyType_Enum * KeyOb,uint8 * RawData,const FDataType Value)
```

AST · строки 27–30

```
29 Возвращает SetValueInMemory<FDataType>(RawData, Value)
```

<a id="sym-1158878"></a>

## UBlackboardKeyType_Enum::CompareValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Enum.cpp, строка 32 · function

```
EBlackboardCompare::Type UBlackboardKeyType_Enum::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 32–41

```
35 Объявляет — const FDataType MyValue = GetValue(this, MemoryBlock);
36 Объявляет — const FDataType OtherValue = GetValue((UBlackboardKeyType_Enum*)OtherKeyOb, OtherMemoryBlock);
38 Возвращает (MyValue > OtherValue) ? EBlackboardCompare::Greater : (MyValue < OtherValue) ? EBlackboardCompare::Less : EBlackboardCompare::Equal
```

<a id="sym-1158879"></a>

## UBlackboardKeyType_Enum::DescribeValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Enum.cpp, строка 43 · function

```
FString UBlackboardKeyType_Enum::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 43–46

```
45 Возвращает EnumType ? EnumType->GetDisplayNameTextByValue(GetValue(this, RawData)).ToString() : FString("UNKNOWN!")
```

<a id="sym-1158880"></a>

## UBlackboardKeyType_Enum::DescribeSelf

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Enum.cpp, строка 48 · function

```
FString UBlackboardKeyType_Enum::DescribeSelf() const
```

AST · строки 48–51

```
50 Возвращает *GetNameSafe(EnumType)
```

<a id="sym-1158881"></a>

## UBlackboardKeyType_Enum::IsAllowedByFilter

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Enum.cpp, строка 53 · function

```
bool UBlackboardKeyType_Enum::IsAllowedByFilter(UBlackboardKeyType * FilterOb) const
```

AST · строки 53–57

```
55 Объявляет — UBlackboardKeyType_Enum* FilterEnum = Cast<UBlackboardKeyType_Enum>(FilterOb);
56 Возвращает (FilterEnum && FilterEnum->EnumType == EnumType)
```

<a id="sym-1158882"></a>

## UBlackboardKeyType_Enum::TestArithmeticOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Enum.cpp, строка 59 · function

```
bool UBlackboardKeyType_Enum::TestArithmeticOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EArithmeticKeyOperation::Type Op,int32 OtherIntValue,float OtherFloatValue) const
```

AST · строки 59–74

```
61 Объявляет — const FDataType Value = GetValue(this, MemoryBlock);
62 Выбор ветви — switch (Op)
64   Ветка EArithmeticKeyOperation::Equal
64     Возвращает (Value == OtherIntValue)
65   Ветка EArithmeticKeyOperation::NotEqual
65     Возвращает (Value != OtherIntValue)
66   Ветка EArithmeticKeyOperation::Less
66     Возвращает (Value < OtherIntValue)
67   Ветка EArithmeticKeyOperation::LessOrEqual
67     Возвращает (Value <= OtherIntValue)
68   Ветка EArithmeticKeyOperation::Greater
68     Возвращает (Value > OtherIntValue)
69   Ветка EArithmeticKeyOperation::GreaterOrEqual
69     Возвращает (Value >= OtherIntValue)
70   Ветка default
70     Выходит из ближайшего цикла или switch — break;
73 Возвращает false
```

<a id="sym-1158883"></a>

## UBlackboardKeyType_Enum::DescribeArithmeticParam

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Enum.cpp, строка 76 · function

```
FString UBlackboardKeyType_Enum::DescribeArithmeticParam(int32 IntValue,float FloatValue) const
```

AST · строки 76–79

```
78 Возвращает EnumType ? EnumType->GetDisplayNameTextByValue(IntValue).ToString() : FString("UNKNOWN!")
```

<a id="sym-1158884"></a>

## UBlackboardKeyType_Enum::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Enum.cpp, строка 81 · function

```
void UBlackboardKeyType_Enum::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

Передаёт управление SetValue с аргументами this, MemoryBlock, DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 81–84

```
83 Вызывает SetValue(this, MemoryBlock, DefaultValue)
```

<a id="sym-1158885"></a>

## UBlackboardKeyType_Enum::PostEditChangeProperty

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Enum.cpp, строка 87 · function

```
void UBlackboardKeyType_Enum::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 87–103

```
89 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
91 Если (PropertyChangedEvent.Property && PropertyChangedEvent.Property->GetFName() == GET_MEMBER_NAME_CHECKED(UBlackboardKeyType_Enum, EnumName))
94   Записывает в EnumType значение UClass::TryFindTypeSlow<UEnum>(EnumName, EFindFirstObjectOptions::ExactClass)
96   Если (EnumType != nullptr && !ValidateEnum(*EnumType))
98     Записывает в EnumType значение nullptr
102 Записывает в bIsEnumNameValid значение EnumType && !EnumName.IsEmpty()
```

<a id="sym-1158886"></a>

## UBlackboardKeyType_Enum::ValidateEnum

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Enum.cpp, строка 105 · function

```
bool UBlackboardKeyType_Enum::ValidateEnum(const UEnum & EnumType)
```

AST с фрагментами · строки 105–132

```
107 Объявляет — bool bAllValid = true;
110 Объявляет — const int32 NumEnums = EnumType.ContainsExistingMax() ? EnumType.NumEnums() - 1 : EnumType.NumEnums();
111 Цикл — for (int32 i = 0; i < NumEnums; i++)
113   Объявляет — const int64 Value = EnumType.GetValueByIndex(i);
114   Если (Value < std::numeric_limits<FDataType>::min() || Value > std::numeric_limits<FDataType>::max())
116     Вызывает UE_LOG(LogBehaviorTree, Error, TEXT("'%s' value %" INT64_FMT " is outside the range of supported key values for enum [%d, %d].") , *EnumType.GenerateFullEnumName(*EnumType.GetDisplayNameTextByIndex(i).ToString()) , Value, std::numeric_limits<FDataType>::min(), std::numeric_limits<FDataType>::max())
119     Записывает в bAllValid значение false
123 Если (!bAllValid)
125   Вызывает FMessageDialog::Open(EAppMsgType::Ok, NSLOCTEXT("BehaviorTree" , "Unsupported enumeration" , "Specified enumeration contains one or more values outside supported value range for enum keys and can not be used in the Blackboard. See log for details."))
131 Возвращает bAllValid
```

<a id="sym-1158887"></a>

## UBlackboardKeyType_Float::UBlackboardKeyType_Float

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Float.cpp, строка 9 · function

```
UBlackboardKeyType_Float::UBlackboardKeyType_Float(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в ValueSize значение sizeof(float)
12 Записывает в SupportedOp значение EBlackboardKeyOperation::Arithmetic
```

<a id="sym-1158888"></a>

## UBlackboardKeyType_Float::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Float.cpp, строка 15 · function

```
float UBlackboardKeyType_Float::GetValue(const UBlackboardKeyType_Float * KeyOb,const uint8 * RawData)
```

AST · строки 15–18

```
17 Возвращает GetValueFromMemory<float>(RawData)
```

<a id="sym-1158889"></a>

## UBlackboardKeyType_Float::SetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Float.cpp, строка 20 · function

```
bool UBlackboardKeyType_Float::SetValue(UBlackboardKeyType_Float * KeyOb,uint8 * RawData,float Value)
```

AST · строки 20–23

```
22 Возвращает SetValueInMemory<float>(RawData, Value)
```

<a id="sym-1158890"></a>

## UBlackboardKeyType_Float::CompareValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Float.cpp, строка 25 · function

```
EBlackboardCompare::Type UBlackboardKeyType_Float::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 25–34

```
28 Объявляет — const float MyValue = GetValue(this, MemoryBlock);
29 Объявляет — const float OtherValue = GetValue((UBlackboardKeyType_Float*)OtherKeyOb, OtherMemoryBlock);
31 Возвращает (FMath::Abs(MyValue - OtherValue) < KINDA_SMALL_NUMBER) ? EBlackboardCompare::Equal : (MyValue > OtherValue) ? EBlackboardCompare::Greater : EBlackboardCompare::Less
```

<a id="sym-1158891"></a>

## UBlackboardKeyType_Float::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Float.cpp, строка 36 · function

```
void UBlackboardKeyType_Float::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

Передаёт управление SetValue с аргументами this, MemoryBlock, DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает SetValue(this, MemoryBlock, DefaultValue)
```

<a id="sym-1158892"></a>

## UBlackboardKeyType_Float::DescribeValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Float.cpp, строка 41 · function

```
FString UBlackboardKeyType_Float::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 41–44

```
43 Возвращает FString::Printf(TEXT("%f"), GetValue(this, RawData))
```

<a id="sym-1158893"></a>

## UBlackboardKeyType_Float::TestArithmeticOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Float.cpp, строка 46 · function

```
bool UBlackboardKeyType_Float::TestArithmeticOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EArithmeticKeyOperation::Type Op,int32 OtherIntValue,float OtherFloatValue) const
```

AST · строки 46–61

```
48 Объявляет — const float Value = GetValue(this, MemoryBlock);
49 Выбор ветви — switch (Op)
51   Ветка EArithmeticKeyOperation::Equal
51     Возвращает (Value == OtherFloatValue)
52   Ветка EArithmeticKeyOperation::NotEqual
52     Возвращает (Value != OtherFloatValue)
53   Ветка EArithmeticKeyOperation::Less
53     Возвращает (Value < OtherFloatValue)
54   Ветка EArithmeticKeyOperation::LessOrEqual
54     Возвращает (Value <= OtherFloatValue)
55   Ветка EArithmeticKeyOperation::Greater
55     Возвращает (Value > OtherFloatValue)
56   Ветка EArithmeticKeyOperation::GreaterOrEqual
56     Возвращает (Value >= OtherFloatValue)
57   Ветка default
57     Выходит из ближайшего цикла или switch — break;
60 Возвращает false
```

<a id="sym-1158894"></a>

## UBlackboardKeyType_Float::DescribeArithmeticParam

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Float.cpp, строка 63 · function

```
FString UBlackboardKeyType_Float::DescribeArithmeticParam(int32 IntValue,float FloatValue) const
```

AST · строки 63–66

```
65 Возвращает FString::Printf(TEXT("%f"), FloatValue)
```

<a id="sym-1158895"></a>

## UBlackboardKeyType_Int::UBlackboardKeyType_Int

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Int.cpp, строка 9 · function

```
UBlackboardKeyType_Int::UBlackboardKeyType_Int(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в ValueSize значение sizeof(int32)
12 Записывает в SupportedOp значение EBlackboardKeyOperation::Arithmetic
```

<a id="sym-1158896"></a>

## UBlackboardKeyType_Int::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Int.cpp, строка 15 · function

```
int32 UBlackboardKeyType_Int::GetValue(const UBlackboardKeyType_Int * KeyOb,const uint8 * RawData)
```

AST · строки 15–18

```
17 Возвращает GetValueFromMemory<int32>(RawData)
```

<a id="sym-1158897"></a>

## UBlackboardKeyType_Int::SetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Int.cpp, строка 20 · function

```
bool UBlackboardKeyType_Int::SetValue(UBlackboardKeyType_Int * KeyOb,uint8 * RawData,int32 Value)
```

AST · строки 20–23

```
22 Возвращает SetValueInMemory<int32>(RawData, Value)
```

<a id="sym-1158898"></a>

## UBlackboardKeyType_Int::CompareValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Int.cpp, строка 25 · function

```
EBlackboardCompare::Type UBlackboardKeyType_Int::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 25–34

```
28 Объявляет — const int32 MyValue = GetValue(this, MemoryBlock);
29 Объявляет — const int32 OtherValue = GetValue((UBlackboardKeyType_Int*)OtherKeyOb, OtherMemoryBlock);
31 Возвращает (MyValue > OtherValue) ? EBlackboardCompare::Greater : (MyValue < OtherValue) ? EBlackboardCompare::Less : EBlackboardCompare::Equal
```

<a id="sym-1158899"></a>

## UBlackboardKeyType_Int::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Int.cpp, строка 36 · function

```
void UBlackboardKeyType_Int::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

Передаёт управление SetValue с аргументами this, MemoryBlock, DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает SetValue(this, MemoryBlock, DefaultValue)
```

<a id="sym-1158900"></a>

## UBlackboardKeyType_Int::DescribeValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Int.cpp, строка 41 · function

```
FString UBlackboardKeyType_Int::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 41–44

```
43 Возвращает FString::Printf(TEXT("%d"), GetValue(this, RawData))
```

<a id="sym-1158901"></a>

## UBlackboardKeyType_Int::TestArithmeticOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Int.cpp, строка 46 · function

```
bool UBlackboardKeyType_Int::TestArithmeticOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EArithmeticKeyOperation::Type Op,int32 OtherIntValue,float OtherFloatValue) const
```

AST · строки 46–61

```
48 Объявляет — const int32 Value = GetValue(this, MemoryBlock);
49 Выбор ветви — switch (Op)
51   Ветка EArithmeticKeyOperation::Equal
51     Возвращает (Value == OtherIntValue)
52   Ветка EArithmeticKeyOperation::NotEqual
52     Возвращает (Value != OtherIntValue)
53   Ветка EArithmeticKeyOperation::Less
53     Возвращает (Value < OtherIntValue)
54   Ветка EArithmeticKeyOperation::LessOrEqual
54     Возвращает (Value <= OtherIntValue)
55   Ветка EArithmeticKeyOperation::Greater
55     Возвращает (Value > OtherIntValue)
56   Ветка EArithmeticKeyOperation::GreaterOrEqual
56     Возвращает (Value >= OtherIntValue)
57   Ветка default
57     Выходит из ближайшего цикла или switch — break;
60 Возвращает false
```

<a id="sym-1158902"></a>

## UBlackboardKeyType_Int::DescribeArithmeticParam

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Int.cpp, строка 63 · function

```
FString UBlackboardKeyType_Int::DescribeArithmeticParam(int32 IntValue,float FloatValue) const
```

AST · строки 63–66

```
65 Возвращает FString::Printf(TEXT("%d"), IntValue)
```

<a id="sym-1158903"></a>

## UBlackboardKeyType_Name::UBlackboardKeyType_Name

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Name.cpp, строка 9 · function

```
UBlackboardKeyType_Name::UBlackboardKeyType_Name(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–13

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в ValueSize значение sizeof(FName)
12 Записывает в SupportedOp значение EBlackboardKeyOperation::Text
```

<a id="sym-1158904"></a>

## UBlackboardKeyType_Name::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Name.cpp, строка 15 · function

```
FName UBlackboardKeyType_Name::GetValue(const UBlackboardKeyType_Name * KeyOb,const uint8 * RawData)
```

AST · строки 15–18

```
17 Возвращает GetValueFromMemory<FName>(RawData)
```

<a id="sym-1158905"></a>

## UBlackboardKeyType_Name::SetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Name.cpp, строка 20 · function

```
bool UBlackboardKeyType_Name::SetValue(UBlackboardKeyType_Name * KeyOb,uint8 * RawData,const FName & Value)
```

AST · строки 20–23

```
22 Возвращает SetValueInMemory<FName>(RawData, Value)
```

<a id="sym-1158906"></a>

## UBlackboardKeyType_Name::CompareValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Name.cpp, строка 25 · function

```
EBlackboardCompare::Type UBlackboardKeyType_Name::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 25–32

```
28 Объявляет — const FName MyValue = GetValue(this, MemoryBlock);
29 Объявляет — const FName OtherValue = GetValue((UBlackboardKeyType_Name*)OtherKeyOb, OtherMemoryBlock);
31 Возвращает (MyValue == OtherValue) ? EBlackboardCompare::Equal : EBlackboardCompare::NotEqual
```

<a id="sym-1158907"></a>

## UBlackboardKeyType_Name::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Name.cpp, строка 34 · function

```
void UBlackboardKeyType_Name::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

Передаёт управление SetValue с аргументами this, MemoryBlock, DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает SetValue(this, MemoryBlock, DefaultValue)
```

<a id="sym-1158908"></a>

## UBlackboardKeyType_Name::DescribeValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Name.cpp, строка 39 · function

```
FString UBlackboardKeyType_Name::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 39–42

```
41 Возвращает GetValue(this, RawData).ToString()
```

<a id="sym-1158909"></a>

## UBlackboardKeyType_Name::TestTextOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Name.cpp, строка 44 · function

```
bool UBlackboardKeyType_Name::TestTextOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,ETextKeyOperation::Type Op,const FString & OtherString) const
```

AST · строки 44–57

```
46 Объявляет — const FString Value = GetValue(this, MemoryBlock).ToString();
47 Выбор ветви — switch (Op)
49   Ветка ETextKeyOperation::Equal
49     Возвращает (Value == OtherString)
50   Ветка ETextKeyOperation::NotEqual
50     Возвращает (Value != OtherString)
51   Ветка ETextKeyOperation::Contain
51     Возвращает (Value.Contains(OtherString) == true)
52   Ветка ETextKeyOperation::NotContain
52     Возвращает (Value.Contains(OtherString) == false)
53   Ветка default
53     Выходит из ближайшего цикла или switch — break;
56 Возвращает false
```

<a id="sym-1158910"></a>

## UBlackboardKeyType_NativeEnum::UBlackboardKeyType_NativeEnum

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_NativeEnum.cpp, строка 10 · function

```
UBlackboardKeyType_NativeEnum::UBlackboardKeyType_NativeEnum(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–12

```
10 Инициализирует — : Super(ObjectInitializer)
11 Пустое тело функции.
```

<a id="sym-1158911"></a>

## UBlackboardKeyType_NativeEnum::UpdateDeprecatedKey

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_NativeEnum.cpp, строка 14 · function

```
UBlackboardKeyType * UBlackboardKeyType_NativeEnum::UpdateDeprecatedKey()
```

AST · строки 14–22

```
16 Объявляет — UBlackboardKeyType_Enum* KeyOb = NewObject<UBlackboardKeyType_Enum>(GetOuter());
17 Записывает в KeyOb->EnumName значение EnumName
18 Записывает в KeyOb->EnumType значение EnumType
19 Записывает в KeyOb->bIsEnumNameValid значение EnumType && !EnumName.IsEmpty()
21 Возвращает KeyOb
```

<a id="sym-1158912"></a>

## UBlackboardKeyType_NativeEnum::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_NativeEnum.cpp, строка 24 · function

```
uint8 UBlackboardKeyType_NativeEnum::GetValue(const UBlackboardKeyType_NativeEnum * KeyOb,const uint8 * RawData)
```

AST · строки 24–27

```
26 Возвращает GetValueFromMemory<uint8>(RawData)
```

<a id="sym-1158913"></a>

## UBlackboardKeyType_NativeEnum::SetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_NativeEnum.cpp, строка 29 · function

```
bool UBlackboardKeyType_NativeEnum::SetValue(UBlackboardKeyType_NativeEnum * KeyOb,uint8 * RawData,uint8 Value)
```

AST · строки 29–32

```
31 Возвращает SetValueInMemory<uint8>(RawData, Value)
```

<a id="sym-1158914"></a>

## UBlackboardKeyType_Object::UBlackboardKeyType_Object

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Object.cpp, строка 11 · function

```
UBlackboardKeyType_Object::UBlackboardKeyType_Object(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–16

```
11 Инициализирует — : Super(ObjectInitializer)
13 Записывает в ValueSize значение sizeof(FWeakObjectPtr)
14 Записывает в BaseClass значение UObject::StaticClass()
15 Записывает в SupportedOp значение EBlackboardKeyOperation::Basic
```

<a id="sym-1158915"></a>

## UBlackboardKeyType_Object::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Object.cpp, строка 18 · function

```
UObject * UBlackboardKeyType_Object::GetValue(const UBlackboardKeyType_Object * KeyOb,const uint8 * RawData)
```

AST · строки 18–31

```
24 Если (RawData == NULL)
26   Возвращает NULL
29 Объявляет — FWeakObjectPtr WeakObjPtr = GetValueFromMemory<FWeakObjectPtr>(RawData);
30 Возвращает WeakObjPtr.Get()
```

<a id="sym-1158916"></a>

## UBlackboardKeyType_Object::SetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Object.cpp, строка 33 · function

```
bool UBlackboardKeyType_Object::SetValue(UBlackboardKeyType_Object * KeyOb,uint8 * RawData,UObject * Value)
```

AST · строки 33–37

```
35 Объявляет — TWeakObjectPtr<UObject> WeakObjPtr(Value);
36 Возвращает SetWeakObjectInMemory<UObject>(RawData, WeakObjPtr)
```

<a id="sym-1158917"></a>

## UBlackboardKeyType_Object::CompareValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Object.cpp, строка 39 · function

```
EBlackboardCompare::Type UBlackboardKeyType_Object::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 39–46

```
42 Объявляет — const UObject* MyValue = GetValue(this, MemoryBlock);
43 Объявляет — const UObject* OtherValue = GetValue((UBlackboardKeyType_Object*)OtherKeyOb, OtherMemoryBlock);
45 Возвращает (MyValue == OtherValue) ? EBlackboardCompare::Equal : EBlackboardCompare::NotEqual
```

<a id="sym-1158918"></a>

## UBlackboardKeyType_Object::DescribeValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Object.cpp, строка 48 · function

```
FString UBlackboardKeyType_Object::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 48–51

```
50 Возвращает *GetNameSafe(GetValue(this, RawData))
```

<a id="sym-1158919"></a>

## UBlackboardKeyType_Object::DescribeSelf

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Object.cpp, строка 53 · function

```
FString UBlackboardKeyType_Object::DescribeSelf() const
```

AST · строки 53–56

```
55 Возвращает *GetNameSafe(BaseClass)
```

<a id="sym-1158920"></a>

## UBlackboardKeyType_Object::IsAllowedByFilter

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Object.cpp, строка 58 · function

```
bool UBlackboardKeyType_Object::IsAllowedByFilter(UBlackboardKeyType * FilterOb) const
```

AST · строки 58–63

```
60 Объявляет — UBlackboardKeyType_Object* FilterObject = Cast<UBlackboardKeyType_Object>(FilterOb);
61 Вызывает UE_CLOGF(BaseClass == nullptr, LogBlackboard, Warning, "Cannot assign %ls to a Blackboard Key with null base class. Should the base class be changed?", FilterObject ? *FilterObject->DescribeSelf() : TEXT("NULL"))
62 Возвращает (FilterObject && (FilterObject->BaseClass == BaseClass || (BaseClass != nullptr && BaseClass->IsChildOf(FilterObject->BaseClass))))
```

<a id="sym-1158921"></a>

## UBlackboardKeyType_Object::GetLocation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Object.cpp, строка 65 · function

```
bool UBlackboardKeyType_Object::GetLocation(const UBlackboardComponent & OwnerComp,const uint8 * RawData,FVector & Location) const
```

AST · строки 65–75

```
67 Объявляет — AActor* MyActor = Cast<AActor>(GetValue(this, RawData));
68 Если (MyActor)
70   Записывает в Location значение MyActor->GetActorLocation()
71   Возвращает true
74 Возвращает false
```

<a id="sym-1158922"></a>

## UBlackboardKeyType_Object::GetRotation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Object.cpp, строка 77 · function

```
bool UBlackboardKeyType_Object::GetRotation(const UBlackboardComponent & OwnerComp,const uint8 * RawData,FRotator & Rotation) const
```

AST · строки 77–87

```
79 Объявляет — AActor* MyActor = Cast<AActor>(GetValue(this, RawData));
80 Если (MyActor)
82   Записывает в Rotation значение MyActor->GetActorRotation()
83   Возвращает true
86 Возвращает false
```

<a id="sym-1158923"></a>

## UBlackboardKeyType_Object::TestBasicOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Object.cpp, строка 89 · function

```
bool UBlackboardKeyType_Object::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

AST · строки 89–98

```
91 Если (MemoryBlock == NULL)
93   Возвращает false
96 Объявляет — FWeakObjectPtr WeakObjPtr = GetValueFromMemory<FWeakObjectPtr>(MemoryBlock);
97 Возвращает (Op == EBasicKeyOperation::Set) ? WeakObjPtr.IsValid() : !WeakObjPtr.IsValid()
```

<a id="sym-1158924"></a>

## UBlackboardKeyType_Object::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Object.cpp, строка 100 · function

```
void UBlackboardKeyType_Object::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

Передаёт управление SetValue с аргументами this, MemoryBlock, DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает SetValue(this, MemoryBlock, DefaultValue)
```

<a id="sym-1158925"></a>

## UBlackboardKeyType_Rotator::UBlackboardKeyType_Rotator

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.cpp, строка 10 · function

```
UBlackboardKeyType_Rotator::UBlackboardKeyType_Rotator(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в ValueSize значение sizeof(FRotator)
13 Записывает в SupportedOp значение EBlackboardKeyOperation::Basic
```

<a id="sym-1158926"></a>

## UBlackboardKeyType_Rotator::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.cpp, строка 16 · function

```
FRotator UBlackboardKeyType_Rotator::GetValue(const UBlackboardKeyType_Rotator * KeyOb,const uint8 * RawData)
```

AST · строки 16–19

```
18 Возвращает GetValueFromMemory<FRotator>(RawData)
```

<a id="sym-1158927"></a>

## UBlackboardKeyType_Rotator::SetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.cpp, строка 21 · function

```
bool UBlackboardKeyType_Rotator::SetValue(UBlackboardKeyType_Rotator * KeyOb,uint8 * RawData,const FRotator & Value)
```

AST · строки 21–24

```
23 Возвращает SetValueInMemory<FRotator>(RawData, Value)
```

<a id="sym-1158928"></a>

## UBlackboardKeyType_Rotator::CompareValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.cpp, строка 26 · function

```
EBlackboardCompare::Type UBlackboardKeyType_Rotator::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 26–33

```
29 Объявляет — const FRotator MyValue = GetValue(this, MemoryBlock);
30 Объявляет — const FRotator OtherValue = GetValue((UBlackboardKeyType_Rotator*)OtherKeyOb, OtherMemoryBlock);
32 Возвращает MyValue.Equals(OtherValue) ? EBlackboardCompare::Equal : EBlackboardCompare::NotEqual
```

<a id="sym-1158929"></a>

## UBlackboardKeyType_Rotator::Clear

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.cpp, строка 35 · function

```
void UBlackboardKeyType_Rotator::Clear(UBlackboardComponent & OwnerComp,uint8 * RawData)
```

AST · строки 35–38

```
37 Вызывает SetValueInMemory<FRotator>(RawData, FAISystem::InvalidRotation)
```

<a id="sym-1158930"></a>

## UBlackboardKeyType_Rotator::IsEmpty

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.cpp, строка 40 · function

```
bool UBlackboardKeyType_Rotator::IsEmpty(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 40–44

```
42 Объявляет — const FRotator Rotation = GetValue(this, RawData);
43 Возвращает !FAISystem::IsValidRotation(Rotation)
```

<a id="sym-1158931"></a>

## UBlackboardKeyType_Rotator::DescribeValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.cpp, строка 46 · function

```
FString UBlackboardKeyType_Rotator::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 46–50

```
48 Объявляет — const FRotator Rotation = GetValue(this, RawData);
49 Возвращает FAISystem::IsValidRotation(Rotation) ? Rotation.ToString() : TEXT("(invalid)")
```

<a id="sym-1158932"></a>

## UBlackboardKeyType_Rotator::GetRotation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.cpp, строка 52 · function

```
bool UBlackboardKeyType_Rotator::GetRotation(const UBlackboardComponent & OwnerComp,const uint8 * RawData,FRotator & Rotation) const
```

AST · строки 52–56

```
54 Записывает в Rotation значение GetValue(this, RawData)
55 Возвращает FAISystem::IsValidRotation(Rotation)
```

<a id="sym-1158933"></a>

## UBlackboardKeyType_Rotator::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.cpp, строка 58 · function

```
void UBlackboardKeyType_Rotator::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * RawData)
```

AST · строки 58–68

```
60 Если (bUseDefaultValue)
62   Вызывает SetValue(this, RawData, DefaultValue)
64 Иначе
66   Вызывает SetValue(this,RawData, InvalidValue)
```

<a id="sym-1158934"></a>

## UBlackboardKeyType_Rotator::TestBasicOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Rotator.cpp, строка 70 · function

```
bool UBlackboardKeyType_Rotator::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

AST · строки 70–74

```
72 Объявляет — const FRotator Rotation = GetValue(this, MemoryBlock);
73 Возвращает (Op == EBasicKeyOperation::Set) ? FAISystem::IsValidRotation(Rotation) : !FAISystem::IsValidRotation(Rotation)
```

<a id="sym-1158935"></a>

## UBlackboardKeyType_String::UBlackboardKeyType_String

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_String.cpp, строка 9 · function

```
UBlackboardKeyType_String::UBlackboardKeyType_String(const FObjectInitializer & ObjectInitializer)
```

AST · строки 9–15

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в ValueSize значение 0
12 Записывает в bCreateKeyInstance значение true
14 Записывает в SupportedOp значение EBlackboardKeyOperation::Text
```

<a id="sym-1158936"></a>

## UBlackboardKeyType_String::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_String.cpp, строка 17 · function

```
FString UBlackboardKeyType_String::GetValue(const UBlackboardKeyType_String * KeyOb,const uint8 * RawData)
```

AST · строки 17–20

```
19 Возвращает KeyOb->StringValue
```

<a id="sym-1158937"></a>

## UBlackboardKeyType_String::SetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_String.cpp, строка 22 · function

```
bool UBlackboardKeyType_String::SetValue(UBlackboardKeyType_String * KeyOb,uint8 * RawData,const FString & Value)
```

AST · строки 22–27

```
24 Объявляет — const bool bChanged = !KeyOb->StringValue.Equals(Value);
25 Записывает в KeyOb->StringValue значение Value
26 Возвращает bChanged
```

<a id="sym-1158938"></a>

## UBlackboardKeyType_String::CompareValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_String.cpp, строка 29 · function

```
EBlackboardCompare::Type UBlackboardKeyType_String::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 29–36

```
32 Объявляет — const FString MyValue = GetValue(this, MemoryBlock);
33 Объявляет — const FString OtherValue = GetValue((UBlackboardKeyType_String*)OtherKeyOb, OtherMemoryBlock);
35 Возвращает MyValue.Equals(OtherValue) ? EBlackboardCompare::Equal : EBlackboardCompare::NotEqual
```

<a id="sym-1158939"></a>

## UBlackboardKeyType_String::CopyValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_String.cpp, строка 38 · function

```
void UBlackboardKeyType_String::CopyValues(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock,const UBlackboardKeyType * SourceKeyOb,const uint8 * SourceBlock)
```

AST · строки 38–41

```
40 Записывает в StringValue значение ((UBlackboardKeyType_String*)SourceKeyOb)->StringValue
```

<a id="sym-1158940"></a>

## UBlackboardKeyType_String::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_String.cpp, строка 43 · function

```
void UBlackboardKeyType_String::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

Передаёт управление SetValue с аргументами this, MemoryBlock, DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 43–46

```
45 Вызывает SetValue(this, MemoryBlock, DefaultValue)
```

<a id="sym-1158941"></a>

## UBlackboardKeyType_String::DescribeValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_String.cpp, строка 48 · function

```
FString UBlackboardKeyType_String::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 48–51

```
50 Возвращает StringValue
```

<a id="sym-1158942"></a>

## UBlackboardKeyType_String::TestTextOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_String.cpp, строка 53 · function

```
bool UBlackboardKeyType_String::TestTextOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,ETextKeyOperation::Type Op,const FString & OtherString) const
```

AST · строки 53–65

```
55 Выбор ветви — switch (Op)
57   Ветка ETextKeyOperation::Equal
57     Возвращает (StringValue == OtherString)
58   Ветка ETextKeyOperation::NotEqual
58     Возвращает (StringValue != OtherString)
59   Ветка ETextKeyOperation::Contain
59     Возвращает (StringValue.Contains(OtherString) == true)
60   Ветка ETextKeyOperation::NotContain
60     Возвращает (StringValue.Contains(OtherString) == false)
61   Ветка default
61     Выходит из ближайшего цикла или switch — break;
64 Возвращает false
```

<a id="sym-1158943"></a>

## UBlackboardKeyType_String::Clear

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_String.cpp, строка 67 · function

```
void UBlackboardKeyType_String::Clear(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

Передаёт управление StringValue.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает StringValue.Empty()
```

<a id="sym-1158944"></a>

## UBlackboardKeyType_String::IsEmpty

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_String.cpp, строка 72 · function

```
bool UBlackboardKeyType_String::IsEmpty(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock) const
```

Возвращает результат StringValue.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает StringValue.IsEmpty()
```

<a id="sym-1158945"></a>

## UBlackboardKeyType_Struct::UBlackboardKeyType_Struct

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 11 · function

```
UBlackboardKeyType_Struct::UBlackboardKeyType_Struct(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–16

```
12 Инициализирует — : Super(ObjectInitializer)
14 Записывает в bCreateKeyInstance значение false
15 Записывает в SupportedOp значение EBlackboardKeyOperation::Basic
```

<a id="sym-1158946"></a>

## UBlackboardKeyType_Struct::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 18 · function

```
FConstStructView UBlackboardKeyType_Struct::GetValue(UBlackboardKeyType_Struct * KeyOb,const uint8 * RawData)
```

AST · строки 18–28

```
20 Если (KeyOb->bIsInstanced)
22   Возвращает FConstStructView(KeyOb->Value)
24 Иначе
26   Возвращает FConstStructView(KeyOb->DefaultValue.GetScriptStruct(), RawData)
```

<a id="sym-1158947"></a>

## UBlackboardKeyType_Struct::SetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 30 · function

```
bool UBlackboardKeyType_Struct::SetValue(UBlackboardKeyType_Struct * KeyOb,uint8 * RawData,FConstStructView NewValue)
```

AST · строки 30–52

```
32 Если (KeyOb->bIsInstanced)
34   Если (NewValue.GetScriptStruct() == KeyOb->DefaultValue.GetScriptStruct())
36     Записывает в KeyOb->Value значение NewValue
37     Возвращает true
40 Иначе
42   Если (const UScriptStruct* ScriptStruct = KeyOb->DefaultValue.GetScriptStruct())
44     Если (NewValue.GetScriptStruct() == ScriptStruct)
46       Вызывает ScriptStruct->CopyScriptStruct(RawData, NewValue.GetMemory())
47       Возвращает true
51 Возвращает false
```

<a id="sym-1158948"></a>

## UBlackboardKeyType_Struct::CompareValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 54 · function

```
EBlackboardCompare::Type UBlackboardKeyType_Struct::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 54–75

```
57 Если (const UBlackboardKeyType_Struct* OtherKey = Cast<UBlackboardKeyType_Struct>(OtherKeyOb))
59   Если (DefaultValue.GetScriptStruct() == OtherKey->DefaultValue.GetScriptStruct())
61     Если (bIsInstanced)
63       Возвращает Value == OtherKey->Value ? EBlackboardCompare::Equal : EBlackboardCompare::NotEqual
65     Иначе
67       Если (const UScriptStruct* ScriptStruct = DefaultValue.GetScriptStruct())
69         Возвращает ScriptStruct->CompareScriptStruct(MemoryBlock, OtherMemoryBlock, PPF_None) ? EBlackboardCompare::Equal : EBlackboardCompare::NotEqual
74 Возвращает EBlackboardCompare::NotEqual
```

<a id="sym-1158949"></a>

## UBlackboardKeyType_Struct::CopyValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 77 · function

```
void UBlackboardKeyType_Struct::CopyValues(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock,const UBlackboardKeyType * SourceKeyOb,const uint8 * SourceBlock)
```

AST · строки 77–96

```
79 Если (const UBlackboardKeyType_Struct* SourceKey = Cast<UBlackboardKeyType_Struct>(SourceKeyOb))
81   Если (DefaultValue.GetScriptStruct() == SourceKey->DefaultValue.GetScriptStruct())
83     Если (bIsInstanced)
85       Записывает в Value значение SourceKey->Value
87     Иначе
89       Если (const UScriptStruct* ScriptStruct = DefaultValue.GetScriptStruct())
91         Вызывает ScriptStruct->CopyScriptStruct(MemoryBlock, SourceBlock)
```

<a id="sym-1158950"></a>

## UBlackboardKeyType_Struct::UpdateNeedsInstance

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 98 · function

```
void UBlackboardKeyType_Struct::UpdateNeedsInstance()
```

AST · строки 98–123

```
100 Если (const UScriptStruct* ScriptStruct = DefaultValue.GetScriptStruct())
102   Цикл — for (const FProperty* PropertyLink = ScriptStruct->PropertyLink; PropertyLink; PropertyLink = PropertyLink->PropertyLinkNext)
106     Объявляет — TArray<const FStructProperty*> EncounteredStructProps;
107     Если (PropertyLink->ContainsObjectReference(EncounteredStructProps, EPropertyObjectReferenceType::Strong))
109       Записывает в bCreateKeyInstance значение true
110       Записывает в ValueSize значение 0
111       Завершает вызов без значения
115   Записывает в bCreateKeyInstance значение false
116   Записывает в ValueSize значение ScriptStruct->GetStructureSize()
118 Иначе
120   Записывает в bCreateKeyInstance значение false
121   Записывает в ValueSize значение 0
```

<a id="sym-1158951"></a>

## UBlackboardKeyType_Struct::DescribeValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 125 · function

```
FString UBlackboardKeyType_Struct::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 125–147

```
127 Объявляет — const UScriptStruct* ScriptStruct = nullptr;
128 Объявляет — const uint8* ValuePtr = nullptr;
129 Если (bIsInstanced)
131   Записывает в ScriptStruct значение Value.GetScriptStruct()
132   Записывает в ValuePtr значение Value.GetMemory()
134 Иначе
136   Записывает в ScriptStruct значение DefaultValue.GetScriptStruct()
137   Записывает в ValuePtr значение RawData
140 Если (ScriptStruct && ValuePtr)
142   Объявляет — FString ExportedValue;
143   Вызывает ScriptStruct->ExportText(ExportedValue, ValuePtr, nullptr, const_cast<UBlackboardKeyType_Struct*>(this), PPF_None, nullptr)
144   Возвращает ExportedValue
146 Возвращает DescribeSelf()
```

<a id="sym-1158952"></a>

## UBlackboardKeyType_Struct::DescribeSelf

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 149 · function

```
FString UBlackboardKeyType_Struct::DescribeSelf() const
```

AST · строки 149–152

```
151 Возвращает *GetNameSafe(DefaultValue.GetScriptStruct())
```

<a id="sym-1158953"></a>

## UBlackboardKeyType_Struct::IsAllowedByFilter

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 154 · function

```
bool UBlackboardKeyType_Struct::IsAllowedByFilter(UBlackboardKeyType * FilterOb) const
```

AST · строки 154–158

```
156 Объявляет — const UBlackboardKeyType_Struct* FilterClass = Cast<UBlackboardKeyType_Struct>(FilterOb);
157 Возвращает FilterClass && (FilterClass->DefaultValue.GetScriptStruct() == DefaultValue.GetScriptStruct())
```

<a id="sym-1158954"></a>

## UBlackboardKeyType_Struct::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 160 · function

```
void UBlackboardKeyType_Struct::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

Передаёт управление SetValue с аргументами this, MemoryBlock, DefaultValue. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает SetValue(this, MemoryBlock, DefaultValue)
```

<a id="sym-1158955"></a>

## UBlackboardKeyType_Struct::FreeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 165 · function

```
void UBlackboardKeyType_Struct::FreeMemory(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

AST · строки 165–175

```
168 Если (!bIsInstanced)
170   Если (const UScriptStruct* ScriptStruct = DefaultValue.GetScriptStruct())
172     Вызывает ScriptStruct->DestroyStruct(MemoryBlock)
```

<a id="sym-1158956"></a>

## UBlackboardKeyType_Struct::Clear

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 177 · function

```
void UBlackboardKeyType_Struct::Clear(UBlackboardComponent & OwnerComp,uint8 * MemoryBlock)
```

Передаёт управление InitializeMemory с аргументами OwnerComp, MemoryBlock. Сам вызов записан как отдельная инструкция.

AST · строки 177–180

```
179 Вызывает InitializeMemory(OwnerComp, MemoryBlock)
```

<a id="sym-1158957"></a>

## UBlackboardKeyType_Struct::PostLoad

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 182 · function

```
void UBlackboardKeyType_Struct::PostLoad()
```

AST · строки 182–187

```
184 Вызывает Super::PostLoad()
186 Вызывает UpdateNeedsInstance()
```

<a id="sym-1158958"></a>

## UBlackboardKeyType_Struct::PostEditChangeProperty

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 190 · function

```
void UBlackboardKeyType_Struct::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 190–195

```
192 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
194 Вызывает UpdateNeedsInstance()
```

<a id="sym-1158959"></a>

## UBlackboardKeyType_Struct::TestBasicOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Struct.cpp, строка 198 · function

```
bool UBlackboardKeyType_Struct::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

AST · строки 198–213

```
200 Если (bIsInstanced)
202   Возвращает (Op == EBasicKeyOperation::Set) ? Value != DefaultValue : Value == DefaultValue
204 Иначе
206   Если (const UScriptStruct* ScriptStruct = DefaultValue.GetScriptStruct())
208     Объявляет — const bool Identical = ScriptStruct->CompareScriptStruct(MemoryBlock, DefaultValue.GetMemory(), PPF_None);
209     Возвращает Op == EBasicKeyOperation::Set ? !Identical : Identical
212 Возвращает Op == EBasicKeyOperation::NotSet
```

<a id="sym-1158960"></a>

## UBlackboardKeyType_Vector::UBlackboardKeyType_Vector

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Vector.cpp, строка 10 · function

```
UBlackboardKeyType_Vector::UBlackboardKeyType_Vector(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–14

```
10 Инициализирует — : Super(ObjectInitializer)
12 Записывает в ValueSize значение sizeof(FVector)
13 Записывает в SupportedOp значение EBlackboardKeyOperation::Basic
```

<a id="sym-1158961"></a>

## UBlackboardKeyType_Vector::GetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Vector.cpp, строка 16 · function

```
FVector UBlackboardKeyType_Vector::GetValue(const UBlackboardKeyType_Vector * KeyOb,const uint8 * RawData)
```

AST · строки 16–19

```
18 Возвращает GetValueFromMemory<FVector>(RawData)
```

<a id="sym-1158962"></a>

## UBlackboardKeyType_Vector::SetValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Vector.cpp, строка 21 · function

```
bool UBlackboardKeyType_Vector::SetValue(UBlackboardKeyType_Vector * KeyOb,uint8 * RawData,const FVector & Value)
```

AST · строки 21–24

```
23 Возвращает SetValueInMemory<FVector>(RawData, Value)
```

<a id="sym-1158963"></a>

## UBlackboardKeyType_Vector::CompareValues

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Vector.cpp, строка 26 · function

```
EBlackboardCompare::Type UBlackboardKeyType_Vector::CompareValues(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,const UBlackboardKeyType * OtherKeyOb,const uint8 * OtherMemoryBlock) const
```

AST · строки 26–33

```
29 Объявляет — const FVector MyValue = GetValue(this, MemoryBlock);
30 Объявляет — const FVector OtherValue = GetValue((UBlackboardKeyType_Vector*)OtherKeyOb, OtherMemoryBlock);
32 Возвращает MyValue.Equals(OtherValue) ? EBlackboardCompare::Equal : EBlackboardCompare::NotEqual
```

<a id="sym-1158964"></a>

## UBlackboardKeyType_Vector::Clear

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Vector.cpp, строка 35 · function

```
void UBlackboardKeyType_Vector::Clear(UBlackboardComponent & OwnerComp,uint8 * RawData)
```

AST · строки 35–38

```
37 Вызывает SetValueInMemory<FVector>(RawData, FAISystem::InvalidLocation)
```

<a id="sym-1158965"></a>

## UBlackboardKeyType_Vector::IsEmpty

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Vector.cpp, строка 40 · function

```
bool UBlackboardKeyType_Vector::IsEmpty(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 40–44

```
42 Объявляет — const FVector Location = GetValue(this, RawData);
43 Возвращает !FAISystem::IsValidLocation(Location)
```

<a id="sym-1158966"></a>

## UBlackboardKeyType_Vector::DescribeValue

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Vector.cpp, строка 46 · function

```
FString UBlackboardKeyType_Vector::DescribeValue(const UBlackboardComponent & OwnerComp,const uint8 * RawData) const
```

AST · строки 46–50

```
48 Объявляет — const FVector Location = GetValue(this, RawData);
49 Возвращает FAISystem::IsValidLocation(Location) ? Location.ToString() : TEXT("(invalid)")
```

<a id="sym-1158967"></a>

## UBlackboardKeyType_Vector::GetLocation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Vector.cpp, строка 52 · function

```
bool UBlackboardKeyType_Vector::GetLocation(const UBlackboardComponent & OwnerComp,const uint8 * RawData,FVector & Location) const
```

AST · строки 52–56

```
54 Записывает в Location значение GetValue(this, RawData)
55 Возвращает FAISystem::IsValidLocation(Location)
```

<a id="sym-1158968"></a>

## UBlackboardKeyType_Vector::InitializeMemory

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Vector.cpp, строка 58 · function

```
void UBlackboardKeyType_Vector::InitializeMemory(UBlackboardComponent & OwnerComp,uint8 * RawData)
```

AST · строки 58–68

```
60 Если (bUseDefaultValue)
62   Вызывает SetValue(this, RawData, DefaultValue)
64 Иначе
66   Вызывает SetValue(this, RawData, InvalidValue)
```

<a id="sym-1158969"></a>

## UBlackboardKeyType_Vector::TestBasicOperation

Source/Runtime/AIModule/Private/BehaviorTree/Blackboard/BlackboardKeyType_Vector.cpp, строка 70 · function

```
bool UBlackboardKeyType_Vector::TestBasicOperation(const UBlackboardComponent & OwnerComp,const uint8 * MemoryBlock,EBasicKeyOperation::Type Op) const
```

AST · строки 70–74

```
72 Объявляет — const FVector Location = GetValue(this, MemoryBlock);
73 Возвращает (Op == EBasicKeyOperation::Set) ? FAISystem::IsValidLocation(Location) : !FAISystem::IsValidLocation(Location)
```

<a id="sym-1158970"></a>

## UBlackboardAssetProvider::UBlackboardAssetProvider

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardAssetProvider.cpp, строка 16 · function

```
UBlackboardAssetProvider::UBlackboardAssetProvider(const FObjectInitializer & ObjectInitializer)
```

AST · строки 16–19

```
17 Инициализирует — : Super(ObjectInitializer)
18 Пустое тело функции.
```

<a id="sym-1158971"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY(LogBlackboard)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1158972"></a>

## UBlackboardComponent::UBlackboardComponent

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 24 · function

```
UBlackboardComponent::UBlackboardComponent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 24–30

```
24 Инициализирует — : Super(ObjectInitializer)
26 Записывает в PrimaryComponentTick.bCanEverTick значение false
27 Записывает в bWantsInitializeComponent значение true
28 Записывает в bPausedNotifies значение false
29 Записывает в bSynchronizedKeyPopulated значение false
```

<a id="sym-1158973"></a>

## UBlackboardComponent::InitializeComponent

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 32 · function

```
void UBlackboardComponent::InitializeComponent()
```

AST · строки 32–57

```
34 Вызывает Super::InitializeComponent()
38 Объявляет — AActor* Owner = GetOwner();
39 Если (Owner)
41   Записывает в BrainComp значение GetOwner()->FindComponentByClass<UBrainComponent>()
42   Если (BrainComp)
44     Вызывает BrainComp->CacheBlackboardComponent(this)
48 Если (!BlackboardAsset && DefaultBlackboardAsset)
50   Вызывает InitializeBlackboard(*DefaultBlackboardAsset)
52 Иначе
54   Вызывает UE_CVLOG(BlackboardAsset, this, LogBlackboard, Log, TEXT("InitializeComponent called while BlackboardAsset is not null (set to %s). Assuming it's been set via InitializeBlackboard prior to RegisterComponent call. Ignoring DefaultBlackboardAsset %s") , *GetNameSafe(BlackboardAsset), *GetNameSafe(DefaultBlackboardAsset))
```

<a id="sym-1158974"></a>

## UBlackboardComponent::UninitializeComponent

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 59 · function

```
void UBlackboardComponent::UninitializeComponent()
```

AST · строки 59–72

```
61 Если (BlackboardAsset && BlackboardAsset->HasSynchronizedKeys())
63   Объявляет — UAISystem* AISystem = UAISystem::GetCurrentSafe(GetWorld());
64   Если (AISystem)
66     Вызывает AISystem->UnregisterBlackboardComponent(*BlackboardAsset, *this)
70 Вызывает DestroyValues()
71 Вызывает Super::UninitializeComponent()
```

<a id="sym-1158975"></a>

## UBlackboardComponent::CacheBrainComponent

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 74 · function

```
void UBlackboardComponent::CacheBrainComponent(UBrainComponent & BrainComponent)
```

AST · строки 74–80

```
76 Если (&BrainComponent != BrainComp)
78   Записывает в BrainComp значение &BrainComponent
```

<a id="sym-1158976"></a>

## FBlackboardInitializationData::FBlackboardInitializationData

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 87 · function

```
FBlackboardInitializationData::FBlackboardInitializationData()
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-1158977"></a>

## FBlackboardInitializationData::FBlackboardInitializationData

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 88 · function

```
FBlackboardInitializationData::FBlackboardInitializationData(FBlackboard::FKey InKeyID,uint16 InDataSize)
```

AST · строки 88–91

```
88 Инициализирует — : KeyID(InKeyID)
90 Записывает в DataSize значение (InDataSize <= 2) ? InDataSize : ((InDataSize + 3) & ~3)
```

<a id="sym-1158978"></a>

## FBlackboardInitializationData::FMemorySort::operator ()

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 95 · function

```
bool FBlackboardInitializationData::FMemorySort::operator ()(const FBlackboardInitializationData & A,const FBlackboardInitializationData & B) const
```

Результат определяет оператор > для левого операнда A.DataSize и правого операнда B.DataSize.

AST · строки 95–98

```
97 Возвращает A.DataSize > B.DataSize
```

<a id="sym-1158979"></a>

## UBlackboardComponent::InitializeParentChain

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 102 · function

```
void UBlackboardComponent::InitializeParentChain(UBlackboardData * NewAsset)
```

AST · строки 102–109

```
104 Если (NewAsset)
106   Вызывает InitializeParentChain(NewAsset->Parent)
107   Вызывает NewAsset->UpdateKeyIDs()
```

<a id="sym-1158980"></a>

## UBlackboardComponent::InitializeBlackboard

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 111 · function

```
bool UBlackboardComponent::InitializeBlackboard(UBlackboardData & NewAsset)
```

AST · строки 111–203

```
115 Если (&NewAsset == BlackboardAsset)
117   Возвращает true
120 Объявляет — UAISystem* AISystem = UAISystem::GetCurrentSafe(GetWorld());
121 Если (AISystem == nullptr)
123   Возвращает false
126 Если (BlackboardAsset && BlackboardAsset->HasSynchronizedKeys())
128   Вызывает AISystem->UnregisterBlackboardComponent(*BlackboardAsset, *this)
129   Вызывает DestroyValues()
132 Записывает в BlackboardAsset значение &NewAsset
133 Вызывает ValueMemory.Reset()
134 Вызывает ValueOffsets.Reset()
135 Записывает в bBlackboardMemoryInitialized значение false
136 Записывает в bSynchronizedKeyPopulated значение false
138 Если (BlackboardAsset->IsValid())
140   Вызывает InitializeParentChain(BlackboardAsset)
142   Объявляет — TArray<FBlackboardInitializationData> InitList;
143   Объявляет — const int32 NumKeys = BlackboardAsset->GetNumKeys();
144   Вызывает InitList.Reserve(NumKeys)
145   Вызывает ValueOffsets.AddZeroed(NumKeys)
147   Цикл — for (UBlackboardData* It = BlackboardAsset; It; It = It->Parent)
149     Цикл — for (int32 KeyIndex = 0; KeyIndex < It->Keys.Num(); KeyIndex++)
151       Объявляет — UBlackboardKeyType* KeyType = It->Keys[KeyIndex].KeyType;
152       Если (KeyType)
154         Вызывает KeyType->PreInitialize(*this)
156         Объявляет — const uint16 KeyMemory = KeyType->GetValueSize() + (KeyType->HasInstance() ? sizeof(FBlackboardInstancedKeyMemory) : 0);
157         Объявляет — const int32 OffsetKey = KeyIndex + (int32)It->GetFirstKeyID();
158         Вызывает check(FBlackboard::FKey(OffsetKey) != FBlackboard::InvalidKey)
160         Вызывает InitList.Add(FBlackboardInitializationData(FBlackboard::FKey(OffsetKey), KeyMemory))
168   Вызывает InitList.Sort(FBlackboardInitializationData::FMemorySort())
169   Объявляет — uint16 MemoryOffset = 0;
170   Цикл — for (int32 Index = 0; Index < InitList.Num(); Index++)
172     Записывает в ValueOffsets[InitList[Index].KeyID] значение MemoryOffset
173     Обновляет MemoryOffset операцией += с InitList[Index].DataSize
176   Вызывает ValueMemory.AddZeroed(MemoryOffset)
179   Вызывает KeyInstances.AddZeroed(InitList.Num())
180   Цикл — for (int32 Index = 0; Index < InitList.Num(); Index++)
182     Объявляет — const FBlackboardEntry* KeyData = BlackboardAsset->GetKey(InitList[Index].KeyID);
183     Если (ensureMsgf(KeyData && KeyData->KeyType, TEXT("Too many elements in blackboard %s (%u)"),*GetNameSafe(BlackboardAsset), InitList.Num()))
185       Вызывает KeyData->KeyType->InitializeKey(*this, InitList[Index].KeyID)
190   Если (BlackboardAsset->HasSynchronizedKeys())
192     Вызывает PopulateSynchronizedKeys()
195   Записывает в bBlackboardMemoryInitialized значение true
197 Иначе
199   Вызывает UE_LOGF(LogBlackboard, Error, "Blackboard asset (%ls) has errors and can't be used!", *GetNameSafe(BlackboardAsset))
202 Возвращает bBlackboardMemoryInitialized
```

<a id="sym-1158981"></a>

## UBlackboardComponent::DestroyValues

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 205 · function

```
void UBlackboardComponent::DestroyValues()
```

AST · строки 205–241

```
207 Если (!bBlackboardMemoryInitialized || !ensureMsgf(ValueMemory.Num() > 0 && ValueOffsets.Num() > 0, TEXT("The Blackboard is initialized but no memory was allocated to store values for Blackboard asset: %s"), *GetNameSafe(BlackboardAsset)))
210   Завершает вызов без значения
213 Цикл — for (UBlackboardData* It = BlackboardAsset; It; It = It->Parent)
215   Цикл — for (int32 KeyIndex = 0; KeyIndex < It->Keys.Num(); KeyIndex++)
217     Если (UBlackboardKeyType* KeyType = It->Keys[KeyIndex].KeyType)
219       Объявляет — const int32 OffsetKey = KeyIndex + static_cast<int32>(It->GetFirstKeyID());
220       Вызывает check(FBlackboard::FKey(OffsetKey) != FBlackboard::InvalidKey)
222       Объявляет — uint8* KeyMemory = GetKeyRawData(FBlackboard::FKey(OffsetKey));
223       Если (KeyMemory)
225         Вызывает KeyType->WrappedFree(*this, KeyMemory)
227       Иначе
229         Вызывает UE_LOGF(LogBlackboard, Warning, "DestroyValues skipping key '%ls' - no memory allocated. Blackboard asset (%ls) may have failed initialization.", *It->Keys[KeyIndex].EntryName.ToString(), *GetNameSafe(BlackboardAsset))
237 Вызывает ValueOffsets.Reset()
238 Вызывает ValueMemory.Reset()
240 Записывает в bBlackboardMemoryInitialized значение false
```

<a id="sym-1158982"></a>

## UBlackboardComponent::PopulateSynchronizedKeys

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 243 · function

```
void UBlackboardComponent::PopulateSynchronizedKeys()
```

AST · строки 243–287

```
245 Вызывает ensure(bSynchronizedKeyPopulated == false)
247 Объявляет — UAISystem* AISystem = UAISystem::GetCurrentSafe(GetWorld());
248 Вызывает check(AISystem)
249 Вызывает AISystem->RegisterBlackboardComponent(*BlackboardAsset, *this)
251 Цикл — for (auto Iter = AISystem->CreateBlackboardDataToComponentsIterator(*BlackboardAsset); Iter; ++Iter)
253   Объявляет — UBlackboardComponent* OtherBlackboard = Iter.Value();
254   Если (OtherBlackboard != nullptr && ShouldSyncWithBlackboard(*OtherBlackboard))
256     Перебор — for (const FBlackboardEntry& Key : BlackboardAsset->Keys)
258       Если (Key.bInstanceSynced)
260         Объявляет — UBlackboardData* const OtherBlackboardAsset = OtherBlackboard->GetBlackboardAsset();
261         Объявляет — const FBlackboard::FKey OtherKeyID = OtherBlackboardAsset ? OtherBlackboardAsset->GetKeyID(Key.EntryName) : FBlackboard::InvalidKey;
262         Если (OtherKeyID != FBlackboard::InvalidKey)
264           Объявляет — const FBlackboardEntry* const OtherKey = OtherBlackboard->GetBlackboardAsset()->GetKey(OtherKeyID);
265           Вызывает check(Key.EntryName == OtherKey->EntryName)
266           Вызывает check(Key.KeyType && OtherKey->KeyType && Key.KeyType->GetClass() == OtherKey->KeyType->GetClass())
268           Объявляет — const bool bKeyHasInstance = Key.KeyType->HasInstance();
269           Объявляет — const uint16 DataOffset = bKeyHasInstance ? sizeof(FBlackboardInstancedKeyMemory) : 0;
271           Объявляет — const FBlackboard::FKey KeyID = BlackboardAsset->GetKeyID(Key.EntryName);
272           Объявляет — uint8* RawData = GetKeyRawData(KeyID) + DataOffset;
273           Объявляет — uint8* RawSource = OtherBlackboard->GetKeyRawData(OtherKeyID) + DataOffset;
275           Объявляет — UBlackboardKeyType* KeyOb = bKeyHasInstance ? ToRawPtr(KeyInstances[KeyID]) : ToRawPtr(Key.KeyType);
276           Объявляет — const UBlackboardKeyType* SourceKeyOb = bKeyHasInstance ? ToRawPtr(OtherBlackboard->KeyInstances[OtherKeyID]) : ToRawPtr(Key.KeyType);
278           Вызывает KeyOb->CopyValues(*this, RawData, SourceKeyOb, RawSource)
282     Выходит из ближайшего цикла или switch — break;
286 Записывает в bSynchronizedKeyPopulated значение true
```

<a id="sym-1158983"></a>

## UBlackboardComponent::ShouldSyncWithBlackboard

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 289 · function

```
bool UBlackboardComponent::ShouldSyncWithBlackboard(UBlackboardComponent & OtherBlackboardComponent) const
```

AST · строки 289–294

```
291 Возвращает &OtherBlackboardComponent != this && ( (BrainComp == nullptr || (BrainComp->GetAIOwner() != nullptr && BrainComp->GetAIOwner()->ShouldSyncBlackboardWith(OtherBlackboardComponent) == true)) || (OtherBlackboardComponent.BrainComp == nullptr || (OtherBlackboardComponent.BrainComp->GetAIOwner() != nullptr && OtherBlackboardComponent.BrainComp->GetAIOwner()->ShouldSyncBlackboardWith(*this) == true)))
```

<a id="sym-1158984"></a>

## UBlackboardComponent::GetBrainComponent

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 296 · function

```
UBrainComponent * UBlackboardComponent::GetBrainComponent() const
```

AST · строки 296–299

```
298 Возвращает BrainComp
```

<a id="sym-1158985"></a>

## UBlackboardComponent::GetBlackboardAsset

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 301 · function

```
UBlackboardData * UBlackboardComponent::GetBlackboardAsset() const
```

AST · строки 301–304

```
303 Возвращает BlackboardAsset
```

<a id="sym-1158986"></a>

## UBlackboardComponent::GetKeyName

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 306 · function

```
FName UBlackboardComponent::GetKeyName(FBlackboard::FKey KeyID) const
```

AST · строки 306–309

```
308 Возвращает BlackboardAsset ? BlackboardAsset->GetKeyName(KeyID) : NAME_None
```

<a id="sym-1158987"></a>

## UBlackboardComponent::GetKeyID

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 311 · function

```
FBlackboard::FKey UBlackboardComponent::GetKeyID(const FName & KeyName) const
```

AST · строки 311–314

```
313 Возвращает BlackboardAsset ? BlackboardAsset->GetKeyID(KeyName) : FBlackboard::InvalidKey
```

<a id="sym-1158988"></a>

## UBlackboardComponent::GetKeyType

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 316 · function

```
TSubclassOf<UBlackboardKeyType> UBlackboardComponent::GetKeyType(FBlackboard::FKey KeyID) const
```

AST · строки 316–319

```
318 Возвращает BlackboardAsset ? BlackboardAsset->GetKeyType(KeyID) : nullptr
```

<a id="sym-1158989"></a>

## UBlackboardComponent::IsKeyInstanceSynced

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 321 · function

```
bool UBlackboardComponent::IsKeyInstanceSynced(FBlackboard::FKey KeyID) const
```

AST · строки 321–324

```
323 Возвращает BlackboardAsset ? BlackboardAsset->IsKeyInstanceSynced(KeyID) : false
```

<a id="sym-1158990"></a>

## UBlackboardComponent::GetNumKeys

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 326 · function

```
int32 UBlackboardComponent::GetNumKeys() const
```

AST · строки 326–329

```
328 Возвращает BlackboardAsset ? BlackboardAsset->GetNumKeys() : 0
```

<a id="sym-1158991"></a>

## UBlackboardComponent::RegisterObserver

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 331 · function

```
FDelegateHandle UBlackboardComponent::RegisterObserver(FBlackboard::FKey KeyID,const UObject * NotifyOwner,FOnBlackboardChangeNotification ObserverDelegate)
```

AST · строки 331–346

```
333 Цикл — for (auto It = Observers.CreateConstKeyIterator(KeyID); It; ++It)
336   Если (It.Value().GetHandle() == ObserverDelegate.GetHandle())
338     Возвращает It.Value().GetHandle()
342 Объявляет — FDelegateHandle Handle = Observers.Add(KeyID, ObserverDelegate).GetHandle();
343 Вызывает ObserverHandles.Add(NotifyOwner, Handle)
345 Возвращает Handle
```

<a id="sym-1158992"></a>

## UBlackboardComponent::UnregisterObserver

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 348 · function

```
void UBlackboardComponent::UnregisterObserver(FBlackboard::FKey KeyID,FDelegateHandle ObserverHandle)
```

AST · строки 348–376

```
350 Цикл — for (auto It = Observers.CreateKeyIterator(KeyID); It; ++It)
352   Если (It.Value().GetHandle() == ObserverHandle)
354     Цикл — for (auto HandleIt = ObserverHandles.CreateIterator(); HandleIt; ++HandleIt)
356       Если (HandleIt.Value() == ObserverHandle)
358         Вызывает HandleIt.RemoveCurrent()
359         Выходит из ближайшего цикла или switch — break;
364     Если (NotifyObserversRecursionCount == 0)
366       Вызывает It.RemoveCurrent()
368     Иначе
368       Если (!It.Value().bToBeRemoved)
370         Записывает в It.Value().bToBeRemoved значение true
371         Операция — ++ObserversToRemoveCount
373     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1158993"></a>

## UBlackboardComponent::UnregisterObserversFrom

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 378 · function

```
void UBlackboardComponent::UnregisterObserversFrom(const UObject * NotifyOwner)
```

AST · строки 378–403

```
380 Цикл — for (auto It = ObserverHandles.CreateKeyIterator(NotifyOwner); It; ++It)
382   Цикл — for (auto ObsIt = Observers.CreateIterator(); ObsIt; ++ObsIt)
384     Если (ObsIt.Value().GetHandle() == It.Value())
387       Если (NotifyObserversRecursionCount == 0)
389         Вызывает ObsIt.RemoveCurrent()
391       Иначе
391         Если (!ObsIt.Value().bToBeRemoved)
393           Записывает в ObsIt.Value().bToBeRemoved значение true
394           Операция — ++ObserversToRemoveCount
396       Выходит из ближайшего цикла или switch — break;
400   Вызывает It.RemoveCurrent()
```

<a id="sym-1158994"></a>

## UBlackboardComponent::PauseObserverNotifications

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 405 · function

```
void UBlackboardComponent::PauseObserverNotifications()
```

Выполняет присваивание bPausedNotifies из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 405–408

```
407 Записывает в bPausedNotifies значение true
```

<a id="sym-1158995"></a>

## UBlackboardComponent::ResumeObserverNotifications

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 411 · function

```
void UBlackboardComponent::ResumeObserverNotifications(bool bSendQueuedObserverNotifications)
```

AST · строки 411–424

```
413 Записывает в bPausedNotifies значение false
415 Если (bSendQueuedObserverNotifications)
417   Цикл — for (int32 UpdateIndex = 0; UpdateIndex < QueuedUpdates.Num(); UpdateIndex++)
419     Вызывает NotifyObservers(QueuedUpdates[UpdateIndex])
423 Вызывает QueuedUpdates.Empty()
```

<a id="sym-1158996"></a>

## UBlackboardComponent::NotifyObservers

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 426 · function

```
void UBlackboardComponent::NotifyObservers(FBlackboard::FKey KeyID) const
```

AST · строки 426–504

```
428 Объявляет — TMultiMap<FBlackboard::FKey, FOnBlackboardChangeNotificationInfo>::TKeyIterator KeyIt(Observers, KeyID);
433 Если (KeyIt)
435   Если (bPausedNotifies)
437     Вызывает QueuedUpdates.AddUnique(KeyID)
439   Иначе
441     Операция — ++NotifyObserversRecursionCount
442     Цикл — for (; KeyIt; ++KeyIt)
444       Объявляет — FOnBlackboardChangeNotificationInfo& ObserverDelegateInfo = KeyIt.Value();
445       Если (ObserverDelegateInfo.bToBeRemoved)
447         Переходит к следующей итерации — continue;
450       Объявляет — const FOnBlackboardChangeNotification& ObserverDelegate = ObserverDelegateInfo.DelegateHandle;
451       Объявляет — const bool bWantsToContinueObserving = ObserverDelegate.IsBound() && (ObserverDelegate.Execute(*this, KeyID) == EBlackboardNotificationResult::ContinueObserving);
453       Если (bWantsToContinueObserving == false)
456         Если (!ObserverDelegateInfo.bToBeRemoved)
458           Цикл — for (auto HandleIt = ObserverHandles.CreateIterator(); HandleIt; ++HandleIt)
460             Если (HandleIt.Value() == ObserverDelegate.GetHandle())
462               Вызывает HandleIt.RemoveCurrent()
463               Выходит из ближайшего цикла или switch — break;
468         Если (NotifyObserversRecursionCount == 1)
470           Вызывает KeyIt.RemoveCurrent()
473           Если (ObserverDelegateInfo.bToBeRemoved)
475             Операция — --ObserversToRemoveCount
478         Иначе
478           Если (!ObserverDelegateInfo.bToBeRemoved)
480             Записывает в ObserverDelegateInfo.bToBeRemoved значение true
481             Операция — ++ObserversToRemoveCount
485     Операция — --NotifyObserversRecursionCount
487     Если (NotifyObserversRecursionCount == 0 && ObserversToRemoveCount > 0)
489       Цикл — for (auto ObsIt = Observers.CreateIterator(); ObsIt; ++ObsIt)
491         Если (ObsIt.Value().bToBeRemoved)
493           Вызывает ObsIt.RemoveCurrent()
494           Если (--ObserversToRemoveCount == 0)
496             Выходит из ближайшего цикла или switch — break;
500       Записывает в ObserversToRemoveCount значение 0
```

<a id="sym-1158997"></a>

## UBlackboardComponent::IsCompatibleWith

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 506 · function

```
bool UBlackboardComponent::IsCompatibleWith(const UBlackboardData * TestAsset) const
```

AST · строки 506–522

```
508 Цикл — for (UBlackboardData* It = BlackboardAsset; It; It = It->Parent)
510   Если (It == TestAsset)
512     Возвращает true
515   Если (It->Keys == TestAsset->Keys)
517     Возвращает true
521 Возвращает false
```

<a id="sym-1158998"></a>

## UBlackboardComponent::CompareKeyValues

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 524 · function

```
EBlackboardCompare::Type UBlackboardComponent::CompareKeyValues(TSubclassOf<UBlackboardKeyType> KeyType,FBlackboard::FKey KeyA,FBlackboard::FKey KeyB) const
```

AST · строки 524–531

```
526 Объявляет — const uint8* KeyAMemory = GetKeyRawData(KeyA) + (KeyInstances[KeyA] ? sizeof(FBlackboardInstancedKeyMemory) : 0);
527 Объявляет — const uint8* KeyBMemory = GetKeyRawData(KeyB) + (KeyInstances[KeyB] ? sizeof(FBlackboardInstancedKeyMemory) : 0);
529 Объявляет — const UBlackboardKeyType* KeyAOb = KeyInstances[KeyA] ? ToRawPtr(KeyInstances[KeyA]) : KeyType->GetDefaultObject<UBlackboardKeyType>();
530 Возвращает KeyAOb->CompareValues(*this, KeyAMemory, KeyInstances[KeyB], KeyBMemory)
```

<a id="sym-1158999"></a>

## UBlackboardComponent::GetDebugInfoString

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 533 · function

```
FString UBlackboardComponent::GetDebugInfoString(EBlackboardDescription::Type Mode) const
```

AST · строки 533–581

```
535 Объявляет — FString DebugString = FString::Printf(TEXT("Blackboard (asset: %s)\n"), *GetNameSafe(BlackboardAsset));
537 Объявляет — TArray<FString> KeyDesc;
538 Объявляет — int32 Offset = 0;
539 Цикл — for (UBlackboardData* It = BlackboardAsset; It; It = It->Parent)
541   Цикл — for (int32 KeyIndex = 0; KeyIndex < It->Keys.Num(); KeyIndex++)
543     Объявляет — const int32 OffsetKey = KeyIndex + Offset;
544     Вызывает check(FBlackboard::FKey(OffsetKey) != FBlackboard::InvalidKey)
546     Вызывает KeyDesc.Add(DescribeKeyValue(FBlackboard::FKey(OffsetKey), Mode))
548   Обновляет Offset операцией += с It->Keys.Num()
551 Вызывает KeyDesc.Sort()
552 Цикл — for (int32 KeyDescIndex = 0; KeyDescIndex < KeyDesc.Num(); KeyDescIndex++)
554   Обновляет DebugString операцией += с TEXT("  ")
555   Обновляет DebugString операцией += с KeyDesc[KeyDescIndex]
556   Обновляет DebugString операцией += с TEXT('\n')
559 Если (Mode == EBlackboardDescription::Full && BlackboardAsset)
561   Обновляет DebugString операцией += с TEXT("Observed Keys:\n")
563   Объявляет — TArray<FBlackboard::FKey> ObserversKeys;
564   Если (Observers.Num() > 0)
566     Вызывает Observers.GetKeys(ObserversKeys)
568     Перебор — for (FBlackboard::FKey KeyID : ObserversKeys)
571       Обновляет DebugString операцией += с FString::Printf(TEXT("  %s:\n"), *BlackboardAsset->GetKeyName(KeyID).ToString())
574   Иначе
576     Обновляет DebugString операцией += с TEXT("  NONE\n")
580 Возвращает DebugString
```

<a id="sym-1159000"></a>

## UBlackboardComponent::DescribeKeyValue

Source/Runtime/AIModule/Private/BehaviorTree/BlackboardComponent.cpp, строка 583 · function

```
FString UBlackboardComponent::DescribeKeyValue(const FName & KeyName,EBlackboardDescription::Type Mode) const
```

AST · строки 583–586

```
585 Возвращает DescribeKeyValue(GetKeyID(KeyName), Mode)
```

