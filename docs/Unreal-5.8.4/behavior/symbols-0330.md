# Записи 329001–330000

[По модулям](README.md) · [Предыдущий том](symbols-0329.md) · [Следующий том](symbols-0331.md)

<a id="sym-329001"></a>

## UE::Subsonic::FSubsonicEventAction_DelayEvent::~FSubsonicEventAction_DelayEvent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_EventCore.h, строка 33 · prototype

```
UE::Subsonic::FSubsonicEventAction_DelayEvent::~FSubsonicEventAction_DelayEvent()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-329002"></a>

## UE::Subsonic::FSubsonicEventAction_DelayEvent::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_EventCore.h, строка 35 · prototype

```
void UE::Subsonic::FSubsonicEventAction_DelayEvent::Execute(const Core::FSubsonicExecutor & InExecutor,const Core::FActionHandle & InHandle) const
```

[Разбор связанной реализации](symbols-0329.md#sym-329000)

<a id="sym-329003"></a>

## UE::Subsonic::FSubsonicEventAction_GeneratorSourcePlay::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_GeneratorSource.cpp, строка 14 · function

```
void UE::Subsonic::FSubsonicEventAction_GeneratorSourcePlay::Execute(const Core::FSubsonicExecutor & InExecutor,const Core::FActionHandle & InHandle) const
```

AST · строки 14–44

```
16 Объявляет — using namespace UE::Subsonic::Core;
18 Если (Sound == nullptr)
20   Завершает вызов без значения
24 Объявляет — FSubsonicParameterStore MergedParams = Parameters;
25 Вызывает MergedParams.MergeFrom(InExecutor.GetParameters())
27 Объявляет — const FExecutorScopeKey ScopeKey(InExecutor);
28 Если (USubsonicGeneratorSourceSubscriber* GeneratorSourceSubscriber = FindDeviceSubsystem<USubsonicGeneratorSourceSubscriber>(ScopeKey))
30   Выбор ветви — switch (Scope)
32     Ветка ESubsonicExecutionScope::Global
33       Вызывает GeneratorSourceSubscriber->PlaySound(Name, *Sound, MergedParams)
34       Выходит из ближайшего цикла или switch — break;
36     Ветка ESubsonicExecutionScope::Executor
37       Вызывает GeneratorSourceSubscriber->PlaySound(ScopeKey, Name, *Sound, MergedParams)
38       Выходит из ближайшего цикла или switch — break;
40     Ветка default
41       Вызывает checkNoEntry()
```

<a id="sym-329004"></a>

## UE::Subsonic::FSubsonicEventAction_GeneratorSourcePlay::GetDisplayInfo

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_GeneratorSource.cpp, строка 47 · function

```
FText UE::Subsonic::FSubsonicEventAction_GeneratorSourcePlay::GetDisplayInfo() const
```

AST · строки 47–55

```
49 Если (!Name.IsNone())
51   Возвращает FText::FromName(Name)
54 Возвращает Super::GetDisplayInfo()
```

<a id="sym-329005"></a>

## UE::Subsonic::FSubsonicEventAction_GeneratorSourceStop::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_GeneratorSource.cpp, строка 58 · function

```
void UE::Subsonic::FSubsonicEventAction_GeneratorSourceStop::Execute(const Core::FSubsonicExecutor & InExecutor,const Core::FActionHandle & InHandle) const
```

AST · строки 58–79

```
60 Объявляет — using namespace UE::Subsonic::Core;
62 Объявляет — const FExecutorScopeKey ScopeKey(InExecutor);
63 Если (USubsonicGeneratorSourceSubscriber* GeneratorSourceSubscriber = FindDeviceSubsystem<USubsonicGeneratorSourceSubscriber>(ScopeKey))
65   Выбор ветви — switch (Scope)
67     Ветка ESubsonicExecutionScope::Global
68       Вызывает GeneratorSourceSubscriber->StopSound(Name)
69       Выходит из ближайшего цикла или switch — break;
71     Ветка ESubsonicExecutionScope::Executor
72       Вызывает GeneratorSourceSubscriber->StopSound(ScopeKey, Name)
73       Выходит из ближайшего цикла или switch — break;
75     Ветка default
76       Вызывает checkNoEntry()
```

<a id="sym-329006"></a>

## UE::Subsonic::FSubsonicEventAction_GeneratorSourceStop::GetDisplayInfo

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardActions/SubsonicAction_GeneratorSource.cpp, строка 82 · function

```
FText UE::Subsonic::FSubsonicEventAction_GeneratorSourceStop::GetDisplayInfo() const
```

AST · строки 82–90

```
84 Если (!Name.IsNone())
86   Возвращает FText::FromName(Name)
89 Возвращает Super::GetDisplayInfo()
```

<a id="sym-329007"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::GetActiveComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 30 · function

```
const TObjectPtr<UAudioComponent> UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::GetActiveComponent() const
```

AST · строки 30–33

```
32 Возвращает ActiveComponent
```

<a id="sym-329008"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::GetReleasedComponents

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 35 · function

```
const TArray<TObjectPtr<UAudioComponent>> UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::GetReleasedComponents() const
```

AST · строки 35–38

```
37 Возвращает ReleasedComponents
```

<a id="sym-329009"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::SetActiveComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 40 · function

```
void UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::SetActiveComponent(TObjectPtr<UAudioComponent> Component,FDelegateHandle && InOnFinishHandle)
```

AST · строки 40–44

```
42 Записывает в ActiveComponent значение Component
43 Записывает в OnFinishHandle значение MoveTemp(InOnFinishHandle)
```

<a id="sym-329010"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::AddReferencedObjects

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 46 · function

```
void UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 46–50

```
48 Вызывает Collector.AddReferencedObject(ActiveComponent)
49 Вызывает Collector.AddStableReferenceArray(&ReleasedComponents)
```

<a id="sym-329011"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::GetReferencerName

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 52 · function

```
FString UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::GetReferencerName() const
```

AST · строки 52–55

```
54 Возвращает "UE::Subsonic::InstanceAudioComponents"
```

<a id="sym-329012"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::OnComponentFinished

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 57 · function

```
void UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::OnComponentFinished(UAudioComponent * FinishingComponent)
```

AST · строки 57–76

```
59 Если (ActiveComponent.Get() == FinishingComponent)
61   Вызывает ActiveComponent.Get()->OnAudioFinishedNative.Remove(OnFinishHandle)
62   Записывает в ActiveComponent значение nullptr
63   Вызывает OnFinishHandle.Reset()
66 Цикл — for (int32 Index = ReleasedComponents.Num() - 1; Index >= 0; --Index)
68   Если (ReleasedComponents[Index].Get() == FinishingComponent)
70     Вызывает ReleasedComponents[Index]->OnAudioFinishedNative.Remove(OnReleaseOnFinishHandles[Index])
71     Вызывает ReleasedComponents.RemoveAtSwap(Index)
72     Вызывает OnReleaseOnFinishHandles.RemoveAtSwap(Index)
```

<a id="sym-329013"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::IsEmpty

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 78 · function

```
bool UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::IsEmpty() const
```

AST · строки 78–81

```
80 Возвращает !ActiveComponent.Get() && ReleasedComponents.IsEmpty()
```

<a id="sym-329014"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::ReleaseComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 83 · function

```
void UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::ReleaseComponent()
```

AST · строки 83–92

```
85 Если (ActiveComponent.Get() && ActiveComponent->IsPlaying())
87   Вызывает ReleasedComponents.Add(ActiveComponent)
88   Вызывает OnReleaseOnFinishHandles.Add(OnFinishHandle)
90 Вызывает OnFinishHandle.Reset()
91 Записывает в ActiveComponent значение nullptr
```

<a id="sym-329015"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::StopAll

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 94 · function

```
void UE::Subsonic::AudioComponentEventSubscriberPrivate::FInstanceAudioComponents::StopAll()
```

AST · строки 94–117

```
96 Если (UAudioComponent* Component = ActiveComponent.Get())
98   Вызывает Component->Stop()
99   Вызывает Component->OnAudioFinishedNative.Remove(OnFinishHandle)
102 Цикл — for (int32 Index = 0; Index < ReleasedComponents.Num(); ++Index)
104   Если (UAudioComponent* Component = ReleasedComponents[Index].Get())
106     Вызывает Component->Stop()
107     Вызывает Component->OnAudioFinishedNative.Remove(OnReleaseOnFinishHandles[Index])
111 Записывает в ActiveComponent значение nullptr
112 Вызывает OnFinishHandle.Reset()
114 Вызывает ReleasedComponents.Reset()
115 Вызывает OnReleaseOnFinishHandles.Reset()
```

<a id="sym-329016"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::CreateComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 128 · function

```
UAudioComponent * UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::CreateComponent(UObject & Parent,Audio::FDeviceId DeviceId,FName Name)
```

AST · строки 128–142

```
130 Объявляет — const FName ComponentName = MakeUniqueObjectName(&Parent, UAudioComponent::StaticClass(), Name);
131 Объявляет — UAudioComponent* NewComponent = NewObject<UAudioComponent>(&Parent, ComponentName);
133 Вызывает check(NewComponent)
134 Записывает в NewComponent->AudioDeviceID значение DeviceId
135 Записывает в NewComponent->bAutoDestroy значение true
136 Записывает в NewComponent->bIsUISound значение true
137 Записывает в NewComponent->bAllowSpatialization значение false
138 Записывает в NewComponent->bReverb значение false
139 Записывает в NewComponent->bCenterChannelOnly значение false
141 Возвращает NewComponent
```

<a id="sym-329017"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::ContainsCacheComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 145 · function

```
bool UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::ContainsCacheComponent(const TMap<KeyType,FAudioComponentsCache> & ScopeComponentMap,const KeyType & InKey,FName Name) const
```

AST · строки 145–156

```
147 Если (const FAudioComponentsCache* Cache = ScopeComponentMap.Find(InKey))
149   Если (const FInstanceAudioComponentsPtr* CacheComponentsPtr = Cache->Find(Name))
151     Возвращает CacheComponentsPtr->IsValid()
155 Возвращает false
```

<a id="sym-329018"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::Deinitialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 159 · function

```
void UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::Deinitialize()
```

AST · строки 159–169

```
161 Объявляет — auto StopAll = [](FName, FInstanceAudioComponentsPtr& InstanceComponents) { if (InstanceComponents.IsValid()) { InstanceComponents->StopAll(); } };
168 Вызывает ComponentsStore.Empty(StopAll)
```

<a id="sym-329019"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::Deinitialize::__anon2f6304d20102

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 162 · function

```
UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::Deinitialize::__anon2f6304d20102(FName, FInstanceAudioComponentsPtr& InstanceComponents)
```

Лямбда AST · строки 162–167

```
161 Захват лямбды — []
163 Если (InstanceComponents.IsValid())
165   Вызывает InstanceComponents->StopAll()
```

<a id="sym-329020"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::AddComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 171 · function

```
UAudioComponent * UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::AddComponent(UObject & Parent,Audio::FDeviceId DeviceId,FName Name,bool bReleaseExisting)
```

AST с фрагментами · строки 171–219

```
173 Объявляет — FInstanceAudioComponentsPtr& InstanceComponents = ComponentsStore.FindOrAdd(Name);
174 Если (!InstanceComponents.IsValid())
176   Записывает в InstanceComponents значение MakeUnique<FInstanceAudioComponents>()
179 Если (bReleaseExisting)
181   Объявляет — UAudioComponent* Component = InstanceComponents->GetActiveComponent();
182   Если (Component && Component->IsPlaying())
184     Если (USoundBase* Sound = Component->GetSound(); Sound && !Sound->IsOneShot())
186       Вызывает UE_LOGF(LogSubsonic, Warning, "Stopping released global sound with name '%ls': " "Sound is not one shot and continued play would result in leaked playback.", *Name.ToString()) Component->Stop()
194   Вызывает InstanceComponents->ReleaseComponent()
197 Объявляет — TObjectPtr<UAudioComponent> ActiveComponent = InstanceComponents->GetActiveComponent();
198 Если (!ActiveComponent)
200   Записывает в ActiveComponent значение CreateComponent(Parent, DeviceId, Name)
201   Объявляет — FDelegateHandle OnFinishedHandle = ActiveComponent->OnAudioFinishedNative.AddLambda([WeakImpl = AsWeak(), Name](UAudioComponent* FinishingComponent) { if (TSharedPtr<FSubscriberImpl> Impl = WeakImpl.Pin()) { if (FInstanceAudioComponentsPtr* ComponentsPtr = Impl->ComponentsStore.Find(Name)) { (*ComponentsPtr)->OnComponentFinished(FinishingComponent); if ((*ComponentsPtr)->IsEmpty()) { Impl->ComponentsStore.Remove(Name); } } } });
215   Вызывает InstanceComponents->SetActiveComponent(ActiveComponent, MoveTemp(OnFinishedHandle))
218 Возвращает ActiveComponent
```

<a id="sym-329021"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::AddComponent::__anon2f6304d20202

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 202 · function

```
UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::AddComponent::__anon2f6304d20202(UAudioComponent* FinishingComponent)
```

Лямбда AST · строки 202–214

```
201 Захват лямбды — [WeakImpl = AsWeak(), Name]
203 Если (TSharedPtr<FSubscriberImpl> Impl = WeakImpl.Pin())
205   Если (FInstanceAudioComponentsPtr* ComponentsPtr = Impl->ComponentsStore.Find(Name))
207     Вызывает (*ComponentsPtr)->OnComponentFinished(FinishingComponent)
208     Если ((*ComponentsPtr)->IsEmpty())
210       Вызывает Impl->ComponentsStore.Remove(Name)
```

<a id="sym-329022"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::AddComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 221 · function

```
UAudioComponent * UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::AddComponent(UObject & Parent,Audio::FDeviceId DeviceId,const Core::FExecutorScopeKey & InKey,FName Name,bool bReleaseExisting)
```

AST с фрагментами · строки 221–275

```
223 Объявляет — FInstanceAudioComponentsPtr& InstanceComponents = ComponentsStore.FindOrAdd(InKey, Name);
224 Если (InstanceComponents.IsValid())
226   Если (bReleaseExisting)
228     Объявляет — UAudioComponent* Component = InstanceComponents->GetActiveComponent();
229     Если (Component && Component->IsPlaying())
231       Если (USoundBase* Sound = Component->GetSound(); Sound && !Sound->IsOneShot())
233         Вызывает UE_LOGF(LogSubsonic, Warning, "Stopping released sound with handle '%ls': " "Sound is not one shot and continued play would result in leaked playback.", *InKey.ToString()) Component->Stop()
241     Вызывает InstanceComponents->ReleaseComponent()
243   Иначе
248 Иначе
250   Записывает в InstanceComponents значение MakeUnique<FInstanceAudioComponents>()
253 Объявляет — TObjectPtr<UAudioComponent> ActiveComponent = InstanceComponents->GetActiveComponent();
254 Если (!ActiveComponent)
256   Записывает в ActiveComponent значение CreateComponent(Parent, DeviceId, Name)
257   Объявляет — FDelegateHandle OnFinishedHandle = ActiveComponent->OnAudioFinishedNative.AddLambda([WeakImpl = AsWeak(), FinishKey = InKey, Name](UAudioComponent* FinishingComponent) { if (TSharedPtr<FSubscriberImpl> Impl = WeakImpl.Pin()) { if (FInstanceAudioComponentsPtr* ComponentsPtr = Impl->ComponentsStore.Find(FinishKey, Name)) { (*ComponentsPtr)->OnComponentFinished(FinishingComponent); if ((*ComponentsPtr)->IsEmpty()) { Impl->ComponentsStore.Remove(FinishKey, Name); } } } });
271   Вызывает InstanceComponents->SetActiveComponent(ActiveComponent, MoveTemp(OnFinishedHandle))
274 Возвращает ActiveComponent
```

<a id="sym-329023"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::AddComponent::__anon2f6304d20302

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 258 · function

```
UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::AddComponent::__anon2f6304d20302(UAudioComponent* FinishingComponent)
```

Лямбда AST · строки 258–270

```
257 Захват лямбды — [WeakImpl = AsWeak(), FinishKey = InKey, Name]
259 Если (TSharedPtr<FSubscriberImpl> Impl = WeakImpl.Pin())
261   Если (FInstanceAudioComponentsPtr* ComponentsPtr = Impl->ComponentsStore.Find(FinishKey, Name))
263     Вызывает (*ComponentsPtr)->OnComponentFinished(FinishingComponent)
264     Если ((*ComponentsPtr)->IsEmpty())
266       Вызывает Impl->ComponentsStore.Remove(FinishKey, Name)
```

<a id="sym-329024"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::FindComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 277 · function

```
UAudioComponent * UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::FindComponent(FName Name) const
```

AST · строки 277–286

```
279 Объявляет — const FInstanceAudioComponentsPtr* InstanceComponents = ComponentsStore.Find(Name);
280 Если (InstanceComponents && InstanceComponents->IsValid())
282   Возвращает (*InstanceComponents)->GetActiveComponent()
285 Возвращает nullptr
```

<a id="sym-329025"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::FindComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 288 · function

```
UAudioComponent * UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::FindComponent(const Core::FExecutorScopeKey & InKey,FName Name) const
```

AST · строки 288–296

```
290 Если (const FInstanceAudioComponentsPtr* ComponentsPtr = ComponentsStore.Find(InKey, Name))
292   Возвращает (*ComponentsPtr)->GetActiveComponent()
295 Возвращает nullptr
```

<a id="sym-329026"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::OnExecutorRegistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 298 · function

```
void UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::OnExecutorRegistered(const Core::FSubsonicExecutor & InExecutor)
```

AST · строки 298–300

```
299 Пустое тело функции.
```

<a id="sym-329027"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::OnExecutorUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 302 · function

```
void UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::OnExecutorUnregistered(const Core::FSubsonicExecutor & InExecutor)
```

AST · строки 302–311

```
304 Объявляет — const Core::FExecutorScopeKey Key(InExecutor);
305 Вызывает ComponentsStore.ForEach(Key, [this](FName, FInstanceAudioComponentsPtr& ComponentsPtr) { check(ComponentsPtr.IsValid()); ComponentsPtr->StopAll(); })
310 Вызывает ComponentsStore.Remove(Key)
```

<a id="sym-329028"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::OnExecutorUnregistered::__anon2f6304d20402

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 306 · function

```
UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::OnExecutorUnregistered::__anon2f6304d20402(FName, FInstanceAudioComponentsPtr& ComponentsPtr)
```

Лямбда AST · строки 306–309

```
305 Захват лямбды — [this]
307 Вызывает check(ComponentsPtr.IsValid())
308 Вызывает ComponentsPtr->StopAll()
```

<a id="sym-329029"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::RemoveComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 313 · function

```
void UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::RemoveComponent(FName Name)
```

AST · строки 313–321

```
315 Если (FInstanceAudioComponentsPtr* ComponentsPtr = ComponentsStore.Find(Name))
317   Вызывает check(ComponentsPtr->IsValid())
318   Вызывает (*ComponentsPtr)->StopAll()
319   Вызывает ComponentsStore.Remove(Name)
```

<a id="sym-329030"></a>

## UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::RemoveComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 323 · function

```
void UE::Subsonic::AudioComponentEventSubscriberPrivate::FSubscriberImpl::RemoveComponent(const Core::FExecutorScopeKey & InKey,FName Name)
```

AST · строки 323–331

```
325 Если (FInstanceAudioComponentsPtr* ComponentsPtr = ComponentsStore.Find(InKey, Name))
327   Вызывает check(ComponentsPtr->IsValid())
328   Вызывает (*ComponentsPtr)->StopAll()
329   Вызывает ComponentsStore.Remove(InKey, Name)
```

<a id="sym-329031"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::Initialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 335 · function

```
void UE::Subsonic::USubsonicAudioComponentSubscriber::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 335–339

```
337 Вызывает Super::Initialize(Collection)
338 Записывает в Impl значение MakeShared<AudioComponentEventSubscriberPrivate::FSubscriberImpl>()
```

<a id="sym-329032"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::Deinitialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 341 · function

```
void UE::Subsonic::USubsonicAudioComponentSubscriber::Deinitialize()
```

AST · строки 341–345

```
343 Вызывает Impl->Deinitialize()
344 Вызывает Super::Deinitialize()
```

<a id="sym-329033"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::AddComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 347 · function

```
UAudioComponent * UE::Subsonic::USubsonicAudioComponentSubscriber::AddComponent(FName Name,bool bReleaseExisting)
```

AST · строки 347–350

```
349 Возвращает Impl->AddComponent(*this, GetAudioDeviceId(), Name, bReleaseExisting)
```

<a id="sym-329034"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::AddComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 352 · function

```
UAudioComponent * UE::Subsonic::USubsonicAudioComponentSubscriber::AddComponent(const Core::FExecutorScopeKey & InKey,FName Name,bool bReleaseExisting)
```

AST · строки 352–355

```
354 Возвращает Impl->AddComponent(*this, GetAudioDeviceId(), InKey, Name, bReleaseExisting)
```

<a id="sym-329035"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::FindComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 357 · function

```
UAudioComponent * UE::Subsonic::USubsonicAudioComponentSubscriber::FindComponent(FName Name)
```

Возвращает результат Impl->FindComponent с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 357–360

```
359 Возвращает Impl->FindComponent(Name)
```

<a id="sym-329036"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::FindComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 362 · function

```
UAudioComponent * UE::Subsonic::USubsonicAudioComponentSubscriber::FindComponent(const Core::FExecutorScopeKey & InKey,FName Name)
```

Возвращает результат Impl->FindComponent с аргументами InKey, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 362–365

```
364 Возвращает Impl->FindComponent(InKey, Name)
```

<a id="sym-329037"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::RemoveComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 367 · function

```
void UE::Subsonic::USubsonicAudioComponentSubscriber::RemoveComponent(FName Name)
```

Возвращает результат Impl->RemoveComponent с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 367–370

```
369 Возвращает Impl->RemoveComponent(Name)
```

<a id="sym-329038"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::RemoveComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 372 · function

```
void UE::Subsonic::USubsonicAudioComponentSubscriber::RemoveComponent(const Core::FExecutorScopeKey & InKey,FName Name)
```

Возвращает результат Impl->RemoveComponent с аргументами InKey, Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 372–375

```
374 Возвращает Impl->RemoveComponent(InKey, Name)
```

<a id="sym-329039"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::OnExecutorRegistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 377 · function

```
void UE::Subsonic::USubsonicAudioComponentSubscriber::OnExecutorRegistered(const Core::FSubsonicExecutor & InExecutor)
```

Передаёт управление Impl->OnExecutorRegistered с аргументами InExecutor. Сам вызов записан как отдельная инструкция.

AST · строки 377–380

```
379 Вызывает Impl->OnExecutorRegistered(InExecutor)
```

<a id="sym-329040"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::OnExecutorUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.cpp, строка 382 · function

```
void UE::Subsonic::USubsonicAudioComponentSubscriber::OnExecutorUnregistered(const Core::FSubsonicExecutor & InExecutor)
```

Передаёт управление Impl->OnExecutorUnregistered с аргументами InExecutor. Сам вызов записан как отдельная инструкция.

AST · строки 382–385

```
384 Вызывает Impl->OnExecutorUnregistered(InExecutor)
```

<a id="sym-329041"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::Initialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.h, строка 37 · prototype

```
UE_API void UE::Subsonic::USubsonicAudioComponentSubscriber::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0330.md#sym-329031)

Комментарий исходника

```
~ Begin USubsonicEventSubscriberBase interface
```

<a id="sym-329042"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::Deinitialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.h, строка 38 · prototype

```
UE_API void UE::Subsonic::USubsonicAudioComponentSubscriber::Deinitialize()
```

[Разбор связанной реализации](symbols-0330.md#sym-329032)

<a id="sym-329043"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::OnExecutorRegistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.h, строка 41 · prototype

```
UE_INTERNAL void UE::Subsonic::USubsonicAudioComponentSubscriber::OnExecutorRegistered(const Core::FSubsonicExecutor & InExecutor)
```

Реализация для этой записи пока не установлена.

<a id="sym-329044"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::OnExecutorUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.h, строка 42 · prototype

```
UE_INTERNAL void UE::Subsonic::USubsonicAudioComponentSubscriber::OnExecutorUnregistered(const Core::FSubsonicExecutor & InExecutor)
```

Реализация для этой записи пока не установлена.

<a id="sym-329045"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::AddComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.h, строка 44 · prototype

```
UE_INTERNAL UAudioComponent * UE::Subsonic::USubsonicAudioComponentSubscriber::AddComponent(FName Name,bool bReleaseExisting=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-329046"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::AddComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.h, строка 45 · prototype

```
UE_INTERNAL UAudioComponent * UE::Subsonic::USubsonicAudioComponentSubscriber::AddComponent(const Core::FExecutorScopeKey & InKey,FName Name,bool bReleaseExisting=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-329047"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::FindComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.h, строка 47 · prototype

```
UE_INTERNAL UAudioComponent * UE::Subsonic::USubsonicAudioComponentSubscriber::FindComponent(FName Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-329048"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::FindComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.h, строка 48 · prototype

```
UE_INTERNAL UAudioComponent * UE::Subsonic::USubsonicAudioComponentSubscriber::FindComponent(const Core::FExecutorScopeKey & InKey,FName Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-329049"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::RemoveComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.h, строка 50 · prototype

```
UE_INTERNAL void UE::Subsonic::USubsonicAudioComponentSubscriber::RemoveComponent(FName Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-329050"></a>

## UE::Subsonic::USubsonicAudioComponentSubscriber::RemoveComponent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/AudioComponentEventSubscriber.h, строка 51 · prototype

```
UE_INTERNAL void UE::Subsonic::USubsonicAudioComponentSubscriber::RemoveComponent(const Core::FExecutorScopeKey & InKey,FName Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-329051"></a>

## UE::Subsonic::USubsonicEventSubscriberBase::Initialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicEventSubscriberBase.cpp, строка 7 · function

```
void UE::Subsonic::USubsonicEventSubscriberBase::Initialize(FSubsystemCollectionBase & Collection)
```

Передаёт управление Core::ISubsonicEventSubscriberInterface::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 7–10

```
9 Вызывает Core::ISubsonicEventSubscriberInterface::Register()
```

<a id="sym-329052"></a>

## UE::Subsonic::USubsonicEventSubscriberBase::Deinitialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicEventSubscriberBase.cpp, строка 12 · function

```
void UE::Subsonic::USubsonicEventSubscriberBase::Deinitialize()
```

Передаёт управление Core::ISubsonicEventSubscriberInterface::Unregister без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает Core::ISubsonicEventSubscriberInterface::Unregister()
```

<a id="sym-329053"></a>

## UE::Subsonic::FSubsonicGenerator::GetBuiltInParams

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 16 · function

```
const TMap<FName,FSubsonicGenerator::FBuiltInParamHandler> & UE::Subsonic::FSubsonicGenerator::GetBuiltInParams()
```

Границы Ctags · строки 16–26

```
18 Объявляет — static const TMap<FName, FBuiltInParamHandler> Map = { { BuiltInParameters::Volume, &FSubsonicGenerator::SetVolume }, { BuiltInParameters::PitchShift, &FSubsonicGenerator::SetPitchShift }, { BuiltInParameters::HighpassCutoff, &FSubsonicGenerator::SetHighpassCutoff }, { BuiltInParameters::LowpassCutoff, &FSubsonicGenerator::SetLowpassCutoff }, { BuiltInParameters::FadeOutTime, &FSubsonicGenerator::SetFadeOutTime }, };
25 Возвращает Map
```

<a id="sym-329054"></a>

## UE::Subsonic::FSubsonicGenerator::FSubsonicGenerator

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 28 · function

```
UE::Subsonic::FSubsonicGenerator::FSubsonicGenerator(TSharedRef<FWaveGenerator> InWave,float InSampleRate)
```

AST · строки 28–34

```
29 Инициализирует — : InnerGenerator(InWave) , bGraphReady(true) // Wave path: no graph to wait for. , SampleRate(InSampleRate)
33 Вызывает InitDSP()
```

<a id="sym-329055"></a>

## UE::Subsonic::FSubsonicGenerator::FSubsonicGenerator

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 36 · function

```
UE::Subsonic::FSubsonicGenerator::FSubsonicGenerator(ISoundGeneratorPtr InMetaSoundGenerator,float InSampleRate)
```

AST · строки 36–61

```
37 Инициализирует — : InnerGenerator(InMetaSoundGenerator) , bGraphReady(false) // Will be set true by the graph-set callback. , SampleRate(InSampleRate)
41 Объявляет — TSharedPtr<Metasound::FMetasoundGenerator, ESPMode::ThreadSafe> MSGen = StaticCastSharedPtr<Metasound::FMetasoundGenerator>(InMetaSoundGenerator);
43 Если (MSGen.IsValid())
45   Записывает в MetaSoundGeneratorWeak значение MSGen
49   Записывает в GraphSetCallbackHandle значение MSGen->AddGraphSetCallback( Metasound::FOnSetGraph::FDelegate::CreateLambda([this]() { bGraphReady.store(true, std::memory_order_release); }))
55 Иначе
57   Вызывает bGraphReady.store(true, std::memory_order_relaxed)
60 Вызывает InitDSP()
```

<a id="sym-329056"></a>

## UE::Subsonic::FSubsonicGenerator::FSubsonicGenerator::__anonfc2be7a40102

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 51 · function

```
UE::Subsonic::FSubsonicGenerator::FSubsonicGenerator::__anonfc2be7a40102()
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [this]
52 Вызывает bGraphReady.store(true, std::memory_order_release)
```

<a id="sym-329057"></a>

## UE::Subsonic::FSubsonicGenerator::~FSubsonicGenerator

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 63 · function

```
UE::Subsonic::FSubsonicGenerator::~FSubsonicGenerator()
```

AST · строки 63–72

```
65 Если (GraphSetCallbackHandle.IsValid())
67   Если (TSharedPtr<Metasound::FMetasoundGenerator, ESPMode::ThreadSafe> MSGen = MetaSoundGeneratorWeak.Pin())
69     Вызывает MSGen->RemoveGraphSetCallback(GraphSetCallbackHandle)
```

<a id="sym-329058"></a>

## UE::Subsonic::FSubsonicGenerator::InitDSP

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 74 · function

```
void UE::Subsonic::FSubsonicGenerator::InitDSP()
```

AST · строки 74–86

```
76 Объявляет — const int32 NumCh = InnerGenerator->GetNumChannels();
78 Вызывает HighpassFilter.Init(SampleRate, NumCh, Audio::EBiquadFilter::Highpass, 0.0f)
79 Вызывает HighpassFilter.SetEnabled(false)
81 Вызывает LowpassFilter.Init(SampleRate, NumCh, Audio::EBiquadFilter::Lowpass, SampleRate * 0.5f)
82 Вызывает LowpassFilter.SetEnabled(false)
84 Записывает в Resampler значение MakeUnique<Audio::FRuntimeResampler>(NumCh)
85 Вызывает Resampler->SetFrameRatio(1.0f)
```

<a id="sym-329059"></a>

## UE::Subsonic::FSubsonicGenerator::TryGetFloat

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 88 · function

```
bool UE::Subsonic::FSubsonicGenerator::TryGetFloat(const FSubsonicParameterStore & Store,const FPropertyBagPropertyDesc & Desc,float & OutValue)
```

AST · строки 88–109

```
90 Если (Desc.ValueType == EPropertyBagPropertyType::Float)
92   Объявляет — TValueOrError<float, EPropertyBagResult> Result = Store.Bag.GetValueFloat(Desc);
93   Если (Result.HasValue())
95     Записывает в OutValue значение Result.GetValue()
96     Возвращает true
99 Иначе
99   Если (Desc.ValueType == EPropertyBagPropertyType::Double)
101     Объявляет — TValueOrError<double, EPropertyBagResult> Result = Store.Bag.GetValueDouble(Desc);
102     Если (Result.HasValue())
104       Записывает в OutValue значение static_cast<float>(Result.GetValue())
105       Возвращает true
108 Возвращает false
```

<a id="sym-329060"></a>

## UE::Subsonic::FSubsonicGenerator::HasMetaSoundInput

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 111 · function

```
bool UE::Subsonic::FSubsonicGenerator::HasMetaSoundInput(FName Name) const
```

AST · строки 111–119

```
113 Объявляет — TSharedPtr<Metasound::FMetasoundGenerator, ESPMode::ThreadSafe> MSGen = MetaSoundGeneratorWeak.Pin();
114 Если (!MSGen.IsValid())
116   Возвращает false
118 Возвращает MSGen->GetInputWriteReference<float>(Name).IsSet()
```

<a id="sym-329061"></a>

## UE::Subsonic::FSubsonicGenerator::ForwardToMetaSound

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 121 · function

```
void UE::Subsonic::FSubsonicGenerator::ForwardToMetaSound(Metasound::FMetasoundGenerator & MSGen,const FSubsonicParameterStore & Store,const FPropertyBagPropertyDesc & Desc)
```

AST · строки 121–167

```
126 Выбор ветви — switch (Desc.ValueType)
128   Ветка EPropertyBagPropertyType::Float
130     Объявляет — TValueOrError<float, EPropertyBagResult> Result = Store.Bag.GetValueFloat(Desc);
131     Если (Result.HasValue())
133       Вызывает MSGen.SetInputValue<float>(Desc.Name, Result.GetValue())
135     Выходит из ближайшего цикла или switch — break;
137   Ветка EPropertyBagPropertyType::Double
139     Объявляет — TValueOrError<double, EPropertyBagResult> Result = Store.Bag.GetValueDouble(Desc);
140     Если (Result.HasValue())
142       Вызывает MSGen.SetInputValue<float>(Desc.Name, static_cast<float>(Result.GetValue()))
144     Выходит из ближайшего цикла или switch — break;
146   Ветка EPropertyBagPropertyType::Bool
148     Объявляет — TValueOrError<bool, EPropertyBagResult> Result = Store.Bag.GetValueBool(Desc);
149     Если (Result.HasValue())
151       Вызывает MSGen.SetInputValue<bool>(Desc.Name, Result.GetValue())
153     Выходит из ближайшего цикла или switch — break;
155   Ветка EPropertyBagPropertyType::Int32
157     Объявляет — TValueOrError<int32, EPropertyBagResult> Result = Store.Bag.GetValueInt32(Desc);
158     Если (Result.HasValue())
160       Вызывает MSGen.SetInputValue<int32>(Desc.Name, Result.GetValue())
162     Выходит из ближайшего цикла или switch — break;
164   Ветка default
165     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-329062"></a>

## UE::Subsonic::FSubsonicGenerator::ApplyParameters

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 169 · function

```
void UE::Subsonic::FSubsonicGenerator::ApplyParameters(const FSubsonicParameterStore & Store)
```

AST с фрагментами · строки 169–217

```
171 Объявляет — const UPropertyBag* BagStruct = Store.Bag.GetPropertyBagStruct();
172 Если (!BagStruct)
174   Завершает вызов без значения
178 Если (!bGraphReady.load(std::memory_order_acquire))
180   Записывает в DeferredParams значение MakeShared<FSubsonicParameterStore>(Store)
181   Завершает вызов без значения
184 Объявляет — TSharedPtr<Metasound::FMetasoundGenerator, ESPMode::ThreadSafe> MSGen = MetaSoundGeneratorWeak.Pin();
185 Объявляет — const TMap<FName, FBuiltInParamHandler>& BuiltInParams = GetBuiltInParams();
187 Перебор — for (const FPropertyBagPropertyDesc& Desc : BagStruct->GetPropertyDescs())
190   Объявляет — float FloatValue = 0.0f;
191   Если (!TryGetFloat(Store, Desc, FloatValue))
194     Если (MSGen.IsValid())
196       Вызывает ForwardToMetaSound(*MSGen, Store, Desc)
198     Переходит к следующей итерации — continue;
202   Если (MSGen.IsValid() && HasMetaSoundInput(Desc.Name))
204     Вызывает MSGen->SetInputValue<float>(Desc.Name, FloatValue)
205     Переходит к следующей итерации — continue;
209   Если (const FBuiltInParamHandler* Handler = BuiltInParams.Find(Desc.Name))
211     Вызывает (this->**Handler)(FloatValue)
212     Переходит к следующей итерации — continue;
```

<a id="sym-329063"></a>

## UE::Subsonic::FSubsonicGenerator::SetVolume

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 219 · function

```
void UE::Subsonic::FSubsonicGenerator::SetVolume(float dB)
```

AST · строки 219–222

```
221 Записывает в VolumeLinear значение Audio::ConvertToLinear(dB)
```

<a id="sym-329064"></a>

## UE::Subsonic::FSubsonicGenerator::SetPitchShift

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 224 · function

```
void UE::Subsonic::FSubsonicGenerator::SetPitchShift(float Semitones)
```

AST · строки 224–233

```
226 Объявляет — constexpr int32 PitchShiftInterpolationFrames = 64;
227 Объявляет — const float Ratio = FMath::Pow(2.0f, Semitones / 12.0f);
228 Вызывает Resampler->SetFrameRatio(Ratio, PitchShiftInterpolationFrames)
229 Если (!FMath::IsNearlyZero(Semitones))
231   Записывает в bPitchShiftActive значение true
```

<a id="sym-329065"></a>

## UE::Subsonic::FSubsonicGenerator::SetHighpassCutoff

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 235 · function

```
void UE::Subsonic::FSubsonicGenerator::SetHighpassCutoff(float FreqHz)
```

AST · строки 235–246

```
237 Если (FreqHz <= 0.0f)
239   Вызывает HighpassFilter.SetEnabled(false)
241 Иначе
243   Вызывает HighpassFilter.SetEnabled(true)
244   Вызывает HighpassFilter.SetFrequency(FreqHz)
```

<a id="sym-329066"></a>

## UE::Subsonic::FSubsonicGenerator::SetLowpassCutoff

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 248 · function

```
void UE::Subsonic::FSubsonicGenerator::SetLowpassCutoff(float FreqHz)
```

AST · строки 248–259

```
250 Если (FreqHz <= 0.0f || FreqHz >= SampleRate * 0.5f)
252   Вызывает LowpassFilter.SetEnabled(false)
254 Иначе
256   Вызывает LowpassFilter.SetEnabled(true)
257   Вызывает LowpassFilter.SetFrequency(FreqHz)
```

<a id="sym-329067"></a>

## UE::Subsonic::FSubsonicGenerator::SetFadeOutTime

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 261 · function

```
void UE::Subsonic::FSubsonicGenerator::SetFadeOutTime(float Seconds)
```

AST · строки 261–267

```
263 Если (FadeGainDelta == 0.0f)
265   Записывает в FadeOutTimeSec значение Seconds
```

<a id="sym-329068"></a>

## UE::Subsonic::FSubsonicGenerator::SetSource

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 269 · function

```
void UE::Subsonic::FSubsonicGenerator::SetSource(Audio::IAudioMixerGeneratorSource * InSource)
```

Выполняет присваивание Source из InSource. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 269–272

```
271 Записывает в Source значение InSource
```

<a id="sym-329069"></a>

## UE::Subsonic::FSubsonicGenerator::Play

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 274 · function

```
void UE::Subsonic::FSubsonicGenerator::Play()
```

AST · строки 274–280

```
276 Если (Source)
278   Вызывает Source->Play()
```

<a id="sym-329070"></a>

## UE::Subsonic::FSubsonicGenerator::Stop

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 282 · function

```
void UE::Subsonic::FSubsonicGenerator::Stop()
```

AST · строки 282–302

```
284 Если (FadeGainDelta != 0.0f)
286   Завершает вызов без значения
289 Если (FadeOutTimeSec > 0.0f)
292   Записывает в FadeGainDelta значение 1.0f / (FadeOutTimeSec * SampleRate)
293   Завершает вызов без значения
297 Если (Source)
299   Вызывает Source->Stop()
300   Записывает в Source значение nullptr
```

<a id="sym-329071"></a>

## UE::Subsonic::FSubsonicGenerator::GetSource

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 304 · function

```
Audio::IAudioMixerGeneratorSource * UE::Subsonic::FSubsonicGenerator::GetSource() const
```

AST · строки 304–307

```
306 Возвращает Source
```

<a id="sym-329072"></a>

## UE::Subsonic::FSubsonicGenerator::OnGenerateAudio

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 309 · function

```
int32 UE::Subsonic::FSubsonicGenerator::OnGenerateAudio(float * OutAudio,int32 InNumSamples)
```

AST · строки 309–395

```
312 Если (DeferredParams && bGraphReady.load(std::memory_order_acquire))
314   Вызывает ApplyParameters(*DeferredParams)
315   Вызывает DeferredParams.Reset()
318 Объявляет — const int32 NumChannels = InnerGenerator->GetNumChannels();
319 Объявляет — const int32 NumFrames = (NumChannels > 0) ? (InNumSamples / NumChannels) : InNumSamples;
321 Объявляет — int32 Result = 0;
324 Если (bPitchShiftActive)
327   Объявляет — const int32 NumInputFrames = Resampler->GetNumInputFramesNeededToProduceOutputFrames(NumFrames);
328   Объявляет — int32 NumInputSamples = NumInputFrames * NumChannels;
330   Объявляет — const int32 LeftoverSamples = ResampleInputBuffer.Num();
331   Вызывает ResampleInputBuffer.SetNumUninitialized(FMath::Max(LeftoverSamples, NumInputSamples))
332   Если (NumInputSamples > LeftoverSamples)
334     Записывает в NumInputSamples значение LeftoverSamples + InnerGenerator->OnGenerateAudio(ResampleInputBuffer.GetData() + LeftoverSamples, NumInputSamples - LeftoverSamples)
336   Иначе
338     Записывает в NumInputSamples значение LeftoverSamples
341   Объявляет — int32 InputFramesConsumed = 0;
342   Объявляет — int32 OutputFramesProduced = 0;
343   Вызывает Resampler->ProcessInterleaved( TArrayView<const float>(ResampleInputBuffer.GetData(), NumInputSamples), TArrayView<float>(OutAudio, InNumSamples), InputFramesConsumed, OutputFramesProduced)
349   Объявляет — const int32 ProducedSamples = OutputFramesProduced * NumChannels;
350   Записывает в Result значение ProducedSamples
353   Объявляет — const int32 InputSamplesConsumed = InputFramesConsumed * NumChannels;
354   Объявляет — const int32 NewLeftoverSamples = NumInputSamples - InputSamplesConsumed;
355   Если (NewLeftoverSamples > 0)
357     Вызывает FMemory::Memmove(ResampleInputBuffer.GetData(), ResampleInputBuffer.GetData() + InputSamplesConsumed, NewLeftoverSamples * sizeof(float))
359   Вызывает ResampleInputBuffer.SetNum(NewLeftoverSamples)
361 Иначе
363   Записывает в Result значение InnerGenerator->OnGenerateAudio(OutAudio, InNumSamples)
367 Вызывает HighpassFilter.ProcessAudio(OutAudio, InNumSamples, OutAudio)
368 Вызывает LowpassFilter.ProcessAudio(OutAudio, InNumSamples, OutAudio)
372 Объявляет — const float FadeStart = FadeGain;
373 Если (FadeGainDelta != 0.0f)
375   Записывает в FadeGain значение FMath::Max(0.0f, FadeGain - FadeGainDelta * NumFrames)
378 Объявляет — const float StartGain = VolumeLinear * FadeStart;
379 Объявляет — const float EndGain = VolumeLinear * FadeGain;
380 Если (StartGain != 1.0f || EndGain != 1.0f)
382   Вызывает Audio::ArrayFade(TArrayView<float>(OutAudio, InNumSamples), StartGain, EndGain)
388 Если (Source && IsFinished())
390   Вызывает Source->Stop()
391   Записывает в Source значение nullptr
394 Возвращает Result
```

<a id="sym-329073"></a>

## UE::Subsonic::FSubsonicGenerator::GetNumChannels

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 397 · function

```
int32 UE::Subsonic::FSubsonicGenerator::GetNumChannels() const
```

Возвращает результат InnerGenerator->GetNumChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 397–400

```
399 Возвращает InnerGenerator->GetNumChannels()
```

<a id="sym-329074"></a>

## UE::Subsonic::FSubsonicGenerator::IsFinished

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.cpp, строка 402 · function

```
bool UE::Subsonic::FSubsonicGenerator::IsFinished() const
```

AST · строки 402–405

```
404 Возвращает FadeGain <= 0.0f || InnerGenerator->IsFinished()
```

<a id="sym-329075"></a>

## UE::Subsonic::FSubsonicGenerator::FSubsonicGenerator

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 29 · prototype

```
UE::Subsonic::FSubsonicGenerator::FSubsonicGenerator(TSharedRef<FWaveGenerator> InWave,float InSampleRate)
```

[Разбор связанной реализации](symbols-0330.md#sym-329054)

Комментарий исходника

```
Wave path: inner generator is an FWaveGenerator (pure wave player).
```

<a id="sym-329076"></a>

## UE::Subsonic::FSubsonicGenerator::FSubsonicGenerator

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 32 · prototype

```
UE::Subsonic::FSubsonicGenerator::FSubsonicGenerator(ISoundGeneratorPtr InMetaSoundGenerator,float InSampleRate)
```

[Разбор связанной реализации](symbols-0330.md#sym-329055)

Комментарий исходника

```
MetaSound path: inner generator is an FMetasoundGenerator (returned by UMetaSoundSource).
```

<a id="sym-329077"></a>

## UE::Subsonic::FSubsonicGenerator::OnGenerateAudio

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 37 · prototype

```
int32 UE::Subsonic::FSubsonicGenerator::OnGenerateAudio(float * OutAudio,int32 InNumSamples)
```

[Разбор связанной реализации](symbols-0330.md#sym-329072)

Комментарий исходника

```
~ Begin ISoundGenerator
```

<a id="sym-329078"></a>

## UE::Subsonic::FSubsonicGenerator::GetNumChannels

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 38 · prototype

```
int32 UE::Subsonic::FSubsonicGenerator::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329073)

<a id="sym-329079"></a>

## UE::Subsonic::FSubsonicGenerator::IsFinished

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 39 · prototype

```
bool UE::Subsonic::FSubsonicGenerator::IsFinished() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329074)

<a id="sym-329080"></a>

## UE::Subsonic::FSubsonicGenerator::ApplyParameters

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 44 · prototype

```
void UE::Subsonic::FSubsonicGenerator::ApplyParameters(const FSubsonicParameterStore & Store)
```

[Разбор связанной реализации](symbols-0330.md#sym-329062)

Комментарий исходника

```
Audio render thread: apply named parameters from the store. Built-in parameters are
handled by dedicated DSP handlers, unless the MetasoundGenerator provides a matching input.
```

<a id="sym-329081"></a>

## UE::Subsonic::FSubsonicGenerator::SetSource

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 48 · prototype

```
void UE::Subsonic::FSubsonicGenerator::SetSource(Audio::IAudioMixerGeneratorSource * InSource)
```

[Разбор связанной реализации](symbols-0330.md#sym-329068)

Комментарий исходника

```
Associate a GeneratorSource with this generator, so the generator can be in charge of source state
(play, stop, pause, etc.)
```

<a id="sym-329082"></a>

## UE::Subsonic::FSubsonicGenerator::Play

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 51 · prototype

```
void UE::Subsonic::FSubsonicGenerator::Play()
```

[Разбор связанной реализации](symbols-0330.md#sym-329069)

Комментарий исходника

```
Start playback via the associated GeneratorSource.
```

<a id="sym-329083"></a>

## UE::Subsonic::FSubsonicGenerator::Stop

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 54 · prototype

```
void UE::Subsonic::FSubsonicGenerator::Stop()
```

[Разбор связанной реализации](symbols-0330.md#sym-329070)

Комментарий исходника

```
Stop playback. If FadeOutTime > 0, begins a fade; otherwise calls Source->Stop() immediately.
```

<a id="sym-329084"></a>

## UE::Subsonic::FSubsonicGenerator::GetSource

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 58 · prototype

```
Audio::IAudioMixerGeneratorSource * UE::Subsonic::FSubsonicGenerator::GetSource() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329071)

Комментарий исходника

```
Game thread: returns the bare source pointer. Null means the generator is done
and the subscriber can safely destroy the source.
```

<a id="sym-329085"></a>

## UE::Subsonic::FSubsonicGenerator::GetBuiltInParams

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 62 · prototype

```
const TMap<FName,FBuiltInParamHandler> & UE::Subsonic::FSubsonicGenerator::GetBuiltInParams()
```

Реализация для этой записи пока не установлена.

<a id="sym-329086"></a>

## UE::Subsonic::FSubsonicGenerator::TryGetFloat

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 65 · prototype

```
bool UE::Subsonic::FSubsonicGenerator::TryGetFloat(const FSubsonicParameterStore & Store,const FPropertyBagPropertyDesc & Desc,float & OutValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329059)

Комментарий исходника

```
Attempts to extract a float from a property bag descriptor (handles float and double types).
```

<a id="sym-329087"></a>

## UE::Subsonic::FSubsonicGenerator::HasMetaSoundInput

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 68 · prototype

```
bool UE::Subsonic::FSubsonicGenerator::HasMetaSoundInput(FName Name) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329060)

Комментарий исходника

```
Returns true if the pinned MetaSound generator has an input with the given name.
```

<a id="sym-329088"></a>

## UE::Subsonic::FSubsonicGenerator::ForwardToMetaSound

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 71 · prototype

```
void UE::Subsonic::FSubsonicGenerator::ForwardToMetaSound(Metasound::FMetasoundGenerator & MSGen,const FSubsonicParameterStore & Store,const FPropertyBagPropertyDesc & Desc)
```

[Разбор связанной реализации](symbols-0330.md#sym-329061)

Комментарий исходника

```
Forwards a non-float parameter to the pinned MetaSound generator.
```

<a id="sym-329089"></a>

## UE::Subsonic::FSubsonicGenerator::SetVolume

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 74 · prototype

```
void UE::Subsonic::FSubsonicGenerator::SetVolume(float dB)
```

[Разбор связанной реализации](symbols-0330.md#sym-329063)

Комментарий исходника

```
Built-in parameter handlers.
```

<a id="sym-329090"></a>

## UE::Subsonic::FSubsonicGenerator::SetPitchShift

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 75 · prototype

```
void UE::Subsonic::FSubsonicGenerator::SetPitchShift(float Semitones)
```

[Разбор связанной реализации](symbols-0330.md#sym-329064)

<a id="sym-329091"></a>

## UE::Subsonic::FSubsonicGenerator::SetHighpassCutoff

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 76 · prototype

```
void UE::Subsonic::FSubsonicGenerator::SetHighpassCutoff(float FreqHz)
```

[Разбор связанной реализации](symbols-0330.md#sym-329065)

<a id="sym-329092"></a>

## UE::Subsonic::FSubsonicGenerator::SetLowpassCutoff

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 77 · prototype

```
void UE::Subsonic::FSubsonicGenerator::SetLowpassCutoff(float FreqHz)
```

[Разбор связанной реализации](symbols-0330.md#sym-329066)

<a id="sym-329093"></a>

## UE::Subsonic::FSubsonicGenerator::SetFadeOutTime

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 78 · prototype

```
void UE::Subsonic::FSubsonicGenerator::SetFadeOutTime(float Seconds)
```

[Разбор связанной реализации](symbols-0330.md#sym-329067)

<a id="sym-329094"></a>

## UE::Subsonic::FSubsonicGenerator::InitDSP

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGenerator.h, строка 81 · prototype

```
void UE::Subsonic::FSubsonicGenerator::InitDSP()
```

[Разбор связанной реализации](symbols-0330.md#sym-329058)

Комментарий исходника

```
Initializes DSP state (filters, resampler) after InnerGenerator is set.
```

<a id="sym-329095"></a>

## UE::Subsonic::FInstanceSources::ApplyParameters

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 23 · function

```
void UE::Subsonic::FInstanceSources::ApplyParameters(FSubsonicRelay & Relay)
```

AST · строки 23–41

```
25 Если (!Generator)
27   Завершает вызов без значения
31 Объявляет — TSharedPtr<FSubsonicParameterStore> Merged = MakeShared<FSubsonicParameterStore>();
32 Вызывает Merged->MergeFrom(AuthoredParams)
33 Вызывает Merged->MergeFrom(RuntimeParams)
36 Объявляет — FRelayCommand Cmd;
37 Записывает в Cmd.Type значение FRelayCommand::EType::SetParameters
38 Записывает в Cmd.Params значение MoveTemp(Merged)
39 Записывает в Cmd.Target значение Generator
40 Вызывает Relay.EnqueueCommand(MoveTemp(Cmd))
```

<a id="sym-329096"></a>

## UE::Subsonic::SubscriberPrivate::CreateGenerator

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 47 · function

```
TSharedPtr<FSubsonicGenerator> UE::Subsonic::SubscriberPrivate::CreateGenerator(USoundWave & Sound,Audio::FMixerDevice & AudioDevice)
```

AST · строки 47–88

```
49 Объявляет — const float SampleRate = AudioDevice.GetSampleRate();
51 Если (UMetaSoundSource* MetaSound = Cast<UMetaSoundSource>(&Sound))
54   Вызывает MetaSound->InitResources()
56   Объявляет — FSoundGeneratorInitParams InitParams;
57   Записывает в InitParams.AudioDeviceID значение AudioDevice.DeviceID
58   Записывает в InitParams.SampleRate значение SampleRate
59   Записывает в InitParams.AudioMixerNumOutputFrames значение AudioDevice.GetNumOutputFrames()
60   Записывает в InitParams.NumChannels значение MetaSound->NumChannels
61   Записывает в InitParams.NumFramesPerCallback значение AudioDevice.GetNumOutputFrames()
62   Записывает в InitParams.AudioComponentId значение 0
63   Записывает в InitParams.InstanceID значение 0
64   Записывает в InitParams.bIsPreviewSound значение false
66   Объявляет — TArray<FAudioParameter> DefaultParams;
67   Вызывает MetaSound->InitParameters(DefaultParams, NAME_None)
68   Объявляет — ISoundGeneratorPtr MSGenPtr = MetaSound->CreateSoundGenerator(InitParams, MoveTemp(DefaultParams));
69   Если (!MSGenPtr.IsValid())
71     Возвращает nullptr
74   Возвращает MakeShared<FSubsonicGenerator>(MSGenPtr, SampleRate)
80 Если (!FApp::CanEverRenderAudio())
82   Возвращает nullptr
85 Объявляет — const TSharedRef<const FSoundWaveProxy> Proxy = Sound.GetSoundWaveProxy();
86 Объявляет — TSharedRef<FWaveGenerator> WaveGen = MakeShared<FWaveGenerator>(Proxy->GetSoundWaveDataRef(), &AudioDevice);
87 Возвращает MakeShared<FSubsonicGenerator>(WaveGen, SampleRate)
```

<a id="sym-329097"></a>

## UE::Subsonic::SubscriberPrivate::PlaySoundOnInstance

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 90 · function

```
void UE::Subsonic::SubscriberPrivate::PlaySoundOnInstance(USubsonicGeneratorSourceSubscriber & Subscriber,USoundWave & Sound,FInstanceSources & InstanceSources,FSubsonicRelay & Relay,const FSubsonicParameterStore & Params,bool bReleaseExisting)
```

AST · строки 90–130

```
98 Если (FAudioDeviceManager* AudioDeviceManager = FAudioDeviceManager::Get())
100   Если (Audio::FMixerDevice* AudioDevice = Subscriber.GetMutableMixerDevice())
102     Объявляет — TSharedPtr<FSubsonicGenerator> Generator = CreateGenerator(Sound, *AudioDevice);
103     Если (!Generator.IsValid())
105       Завершает вызов без значения
108     Объявляет — TUniquePtr<Audio::IAudioMixerGeneratorSource> NewSource = AudioDevice->CreateGeneratorSource(Generator.ToSharedRef());
109     Если (NewSource.IsValid())
111       Если (InstanceSources.ActiveSource != nullptr)
113         Объявляет — FReleasedSource Released;
114         Записывает в Released.Source значение MoveTemp(InstanceSources.ActiveSource)
115         Записывает в Released.Generator значение InstanceSources.Generator
116         Вызывает InstanceSources.ReleasedSources.Add(MoveTemp(Released))
119       Записывает в InstanceSources.Generator значение Generator
120       Записывает в InstanceSources.AuthoredParams значение Params
121       Вызывает InstanceSources.RuntimeParams.Reset()
122       Вызывает InstanceSources.ApplyParameters(Relay)
124       Вызывает Generator->SetSource(NewSource.Get())
125       Вызывает Relay.EnqueueCommand(FRelayCommand { FRelayCommand::EType::Play, nullptr, Generator })
126       Записывает в InstanceSources.ActiveSource значение MoveTemp(NewSource)
```

<a id="sym-329098"></a>

## UE::Subsonic::SubscriberPrivate::StopSoundOnInstance

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 132 · function

```
void UE::Subsonic::SubscriberPrivate::StopSoundOnInstance(FInstanceSources & Instances,FSubsonicRelay & Relay)
```

AST · строки 132–148

```
134 Если (Instances.ActiveSource != nullptr)
136   Объявляет — FReleasedSource Released;
137   Записывает в Released.Source значение MoveTemp(Instances.ActiveSource)
138   Записывает в Released.Generator значение Instances.Generator
139   Вызывает Instances.ReleasedSources.Add(MoveTemp(Released))
141   Вызывает Relay.EnqueueCommand(FRelayCommand { FRelayCommand::EType::Stop, nullptr, Instances.Generator })
146   Вызывает Instances.Generator.Reset()
```

<a id="sym-329099"></a>

## UE::Subsonic::SubscriberPrivate::StopAllOnInstance

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 150 · function

```
void UE::Subsonic::SubscriberPrivate::StopAllOnInstance(FInstanceSources & Instances,FSubsonicRelay & Relay)
```

AST · строки 150–174

```
152 Если (Instances.Generator)
154   Вызывает Relay.EnqueueCommand(FRelayCommand { FRelayCommand::EType::Stop, nullptr, Instances.Generator })
160 Перебор — for (FReleasedSource& Released : Instances.ReleasedSources)
162   Если (Released.Generator)
164     Вызывает Relay.EnqueueCommand(FRelayCommand { FRelayCommand::EType::Stop, nullptr, Released.Generator })
171 Вызывает Instances.ActiveSource.Reset()
172 Вызывает Instances.Generator.Reset()
173 Вызывает Instances.ReleasedSources.Empty()
```

<a id="sym-329100"></a>

## UE::Subsonic::SubscriberPrivate::ClearStaleSoundsOnInstance

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 177 · function

```
bool UE::Subsonic::SubscriberPrivate::ClearStaleSoundsOnInstance(FInstanceSources & Instances)
```

AST · строки 177–191

```
179 Вызывает Instances.ReleasedSources.RemoveAll([](const FReleasedSource& Released) { return !Released.Generator || Released.Generator->GetSource() == nullptr; })
184 Если (Instances.ActiveSource != nullptr && Instances.Generator && Instances.Generator->GetSource() == nullptr)
186   Вызывает Instances.ActiveSource.Reset()
187   Вызывает Instances.Generator.Reset()
190 Возвращает Instances.ActiveSource == nullptr && Instances.ReleasedSources.IsEmpty()
```

<a id="sym-329101"></a>

## UE::Subsonic::SubscriberPrivate::ClearStaleSoundsOnInstance::__anon4093a5c90102

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 180 · function

```
UE::Subsonic::SubscriberPrivate::ClearStaleSoundsOnInstance::__anon4093a5c90102(const FReleasedSource& Released)
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — []
181 Возвращает !Released.Generator || Released.Generator->GetSource() == nullptr
```

<a id="sym-329102"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::USubsonicGeneratorSourceSubscriber

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 194 · function

```
UE::Subsonic::USubsonicGeneratorSourceSubscriber::USubsonicGeneratorSourceSubscriber()
```

AST · строки 194–198

```
195 Инициализирует — : FTickableGameObject(ETickableTickType::Never) , Relay(MakeShared<FSubsonicRelay>())
197 Пустое тело функции.
```

<a id="sym-329103"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::Initialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 200 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 200–204

```
202 Вызывает Super::Initialize(Collection)
203 Вызывает SetTickableTickType(ETickableTickType::Always)
```

<a id="sym-329104"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::Deinitialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 206 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::Deinitialize()
```

AST · строки 206–217

```
208 Вызывает SetTickableTickType(ETickableTickType::Never)
210 Объявляет — auto StopAll = [this](FName, FInstanceSources& Instances) { SubscriberPrivate::StopAllOnInstance(Instances, *Relay); };
214 Вызывает SourcesDataStore.Empty(StopAll)
216 Вызывает Super::Deinitialize()
```

<a id="sym-329105"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::Deinitialize::__anon4093a5c90202

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 211 · function

```
UE::Subsonic::USubsonicGeneratorSourceSubscriber::Deinitialize::__anon4093a5c90202(FName, FInstanceSources& Instances)
```

Лямбда AST · строки 211–213

```
210 Захват лямбды — [this]
212 Вызывает SubscriberPrivate::StopAllOnInstance(Instances, *Relay)
```

<a id="sym-329106"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnCollectionRegistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 219 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnCollectionRegistered(const FCollectionHandle & InHandle)
```

AST · строки 219–221

```
220 Пустое тело функции.
```

<a id="sym-329107"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnCollectionUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 223 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnCollectionUnregistered(const FCollectionHandle & InHandle)
```

AST · строки 223–225

```
224 Пустое тело функции.
```

<a id="sym-329108"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnExecutorRegistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 227 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnExecutorRegistered(const Core::FSubsonicExecutor & InExecutor)
```

AST · строки 227–229

```
228 Пустое тело функции.
```

<a id="sym-329109"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnExecutorUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 231 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnExecutorUnregistered(const Core::FSubsonicExecutor & InExecutor)
```

AST · строки 231–239

```
233 Объявляет — const FExecutorScopeKey Key(InExecutor);
234 Вызывает SourcesDataStore.ForEach(Key, [this](FName, FInstanceSources& Instances) { SubscriberPrivate::StopAllOnInstance(Instances, *Relay); })
238 Вызывает SourcesDataStore.Remove(Key)
```

<a id="sym-329110"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnExecutorUnregistered::__anon4093a5c90302

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 235 · function

```
UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnExecutorUnregistered::__anon4093a5c90302(FName, FInstanceSources& Instances)
```

Лямбда AST · строки 235–237

```
234 Захват лямбды — [this]
236 Вызывает SubscriberPrivate::StopAllOnInstance(Instances, *Relay)
```

<a id="sym-329111"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::PlaySound

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 241 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::PlaySound(FName Name,USoundWave & Sound,const FSubsonicParameterStore & Params,bool bReleaseExisting)
```

AST · строки 241–245

```
243 Объявляет — FInstanceSources& Instances = SourcesDataStore.FindOrAdd(Name);
244 Вызывает SubscriberPrivate::PlaySoundOnInstance(*this, Sound, Instances, *Relay, Params, bReleaseExisting)
```

<a id="sym-329112"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::PlaySound

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 247 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::PlaySound(const FExecutorScopeKey & InKey,FName Name,USoundWave & Sound,const FSubsonicParameterStore & Params,bool bReleaseExisting)
```

AST · строки 247–251

```
249 Объявляет — FInstanceSources& Instances = SourcesDataStore.FindOrAdd(InKey, Name);
250 Вызывает SubscriberPrivate::PlaySoundOnInstance(*this, Sound, Instances, *Relay, Params, bReleaseExisting)
```

<a id="sym-329113"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::StopSound

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 253 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::StopSound(FName Name)
```

AST · строки 253–259

```
255 Если (FInstanceSources* Instances = SourcesDataStore.Find(Name))
257   Вызывает SubscriberPrivate::StopSoundOnInstance(*Instances, *Relay)
```

<a id="sym-329114"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::StopSound

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 261 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::StopSound(const FExecutorScopeKey & InKey,FName Name)
```

AST · строки 261–267

```
263 Если (FInstanceSources* Instances = SourcesDataStore.Find(InKey, Name))
265   Вызывает SubscriberPrivate::StopSoundOnInstance(*Instances, *Relay)
```

<a id="sym-329115"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetParameters

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 269 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetParameters(FName SourceName,const FSubsonicParameterStore & Params)
```

AST · строки 269–276

```
271 Если (FInstanceSources* Instances = SourcesDataStore.Find(SourceName))
273   Вызывает Instances->RuntimeParams.MergeFrom(Params)
274   Вызывает Instances->ApplyParameters(*Relay)
```

<a id="sym-329116"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetParameters

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 278 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetParameters(const FExecutorScopeKey & InKey,FName SourceName,const FSubsonicParameterStore & Params)
```

AST · строки 278–285

```
280 Если (FInstanceSources* Instances = SourcesDataStore.Find(InKey, SourceName))
282   Вызывает Instances->RuntimeParams.MergeFrom(Params)
283   Вызывает Instances->ApplyParameters(*Relay)
```

<a id="sym-329117"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetAuthoredParameters

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 287 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetAuthoredParameters(FName SourceName,FSubsonicParameterStore Params)
```

AST · строки 287–294

```
289 Если (FInstanceSources* Instances = SourcesDataStore.Find(SourceName))
291   Записывает в Instances->AuthoredParams значение MoveTemp(Params)
292   Вызывает Instances->ApplyParameters(*Relay)
```

<a id="sym-329118"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetAuthoredParameters

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 296 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetAuthoredParameters(const FExecutorScopeKey & InKey,FName SourceName,FSubsonicParameterStore Params)
```

AST · строки 296–303

```
298 Если (FInstanceSources* Instances = SourcesDataStore.Find(InKey, SourceName))
300   Записывает в Instances->AuthoredParams значение MoveTemp(Params)
301   Вызывает Instances->ApplyParameters(*Relay)
```

<a id="sym-329119"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::Tick

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 305 · function

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::Tick(float DeltaTime)
```

AST · строки 305–340

```
307 Если (Audio::FMixerDevice* MixerDevice = GetMutableMixerDevice())
309   Вызывает Relay->Tick(*MixerDevice)
313 Объявляет — TArray<FName> GlobalNamesToClear;
314 Вызывает SourcesDataStore.ForEach([&GlobalNamesToClear](FName Name, FInstanceSources& Instances) { if (SubscriberPrivate::ClearStaleSoundsOnInstance(Instances)) { GlobalNamesToClear.Add(Name); } })
321 Перебор — for (FName Name : GlobalNamesToClear)
323   Вызывает SourcesDataStore.Remove(Name)
327 Объявляет — TArray<TPair<FExecutorScopeKey, FName>> ToRemove;
328 Вызывает SourcesDataStore.ForEach([&ToRemove](const FExecutorScopeKey& Key, const FName& Name, FInstanceSources& Instances) { if (SubscriberPrivate::ClearStaleSoundsOnInstance(Instances)) { ToRemove.Emplace(Key, Name); } })
336 Перебор — for (const TPair<FExecutorScopeKey, FName>& Entry : ToRemove)
338   Вызывает SourcesDataStore.Remove(Entry.Key, Entry.Value)
```

<a id="sym-329120"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::Tick::__anon4093a5c90402

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 315 · function

```
UE::Subsonic::USubsonicGeneratorSourceSubscriber::Tick::__anon4093a5c90402(FName Name, FInstanceSources& Instances)
```

Лямбда AST · строки 315–320

```
314 Захват лямбды — [&GlobalNamesToClear]
316 Если (SubscriberPrivate::ClearStaleSoundsOnInstance(Instances))
318   Вызывает GlobalNamesToClear.Add(Name)
```

<a id="sym-329121"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::Tick::__anon4093a5c90502

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 329 · function

```
UE::Subsonic::USubsonicGeneratorSourceSubscriber::Tick::__anon4093a5c90502(const FExecutorScopeKey& Key, const FName& Name, FInstanceSources& Instances)
```

Лямбда AST · строки 329–334

```
328 Захват лямбды — [&ToRemove]
330 Если (SubscriberPrivate::ClearStaleSoundsOnInstance(Instances))
332   Вызывает ToRemove.Emplace(Key, Name)
```

<a id="sym-329122"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::GetStatId

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.cpp, строка 342 · function

```
TStatId UE::Subsonic::USubsonicGeneratorSourceSubscriber::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами USubsonicGeneratorSourceSubscriber, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 342–345

```
344 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(USubsonicGeneratorSourceSubscriber, STATGROUP_Tickables)
```

<a id="sym-329123"></a>

## UE::Subsonic::FSubsonicRelay::EnqueueCommand

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicRelay.cpp, строка 10 · function

```
void UE::Subsonic::FSubsonicRelay::EnqueueCommand(FRelayCommand && Cmd)
```

AST · строки 10–14

```
12 Объявляет — FScopeLock ScopeLock(&CommandLock);
13 Вызывает PendingCommands.Add(MoveTemp(Cmd))
```

<a id="sym-329124"></a>

## UE::Subsonic::FSubsonicRelay::Tick

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicRelay.cpp, строка 16 · function

```
void UE::Subsonic::FSubsonicRelay::Tick(Audio::FMixerDevice & MixerDevice)
```

AST · строки 16–56

```
18 Объявляет — TArray<FRelayCommand> Commands;
20 Объявляет — FScopeLock ScopeLock(&CommandLock);
21 Записывает в Commands значение MoveTemp(PendingCommands)
25 Если (Commands.IsEmpty())
27   Завершает вызов без значения
30 Вызывает MixerDevice.AudioRenderThreadCommand([Cmds = MoveTemp(Commands)]() { for (const FRelayCommand& Cmd : Cmds) { if (!Cmd.Target) { continue; } switch (Cmd.Type) { case FRelayCommand::EType::SetParameters: if (Cmd.Params) { Cmd.Target->ApplyParameters(*Cmd.Params); } break; case FRelayCommand::EType::Play: Cmd.Target->Play(); break; case FRelayCommand::EType::Stop: Cmd.Target->Stop(); break; } } })
```

<a id="sym-329125"></a>

## UE::Subsonic::FSubsonicRelay::Tick::__anon32b003ba0102

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicRelay.cpp, строка 31 · function

```
UE::Subsonic::FSubsonicRelay::Tick::__anon32b003ba0102()
```

Лямбда AST · строки 31–55

```
30 Захват лямбды — [Cmds = MoveTemp(Commands)]
32 Перебор — for (const FRelayCommand& Cmd : Cmds)
34   Если (!Cmd.Target)
36     Переходит к следующей итерации — continue;
39   Выбор ветви — switch (Cmd.Type)
41     Ветка FRelayCommand::EType::SetParameters
42       Если (Cmd.Params)
44         Вызывает Cmd.Target->ApplyParameters(*Cmd.Params)
46       Выходит из ближайшего цикла или switch — break;
47     Ветка FRelayCommand::EType::Play
48       Вызывает Cmd.Target->Play()
49       Выходит из ближайшего цикла или switch — break;
50     Ветка FRelayCommand::EType::Stop
51       Вызывает Cmd.Target->Stop()
52       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-329126"></a>

## UE::Subsonic::WaveGeneratorPrivate::Interleave

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicWaveGenerator.cpp, строка 15 · function

```
void UE::Subsonic::WaveGeneratorPrivate::Interleave(const Audio::FMultichannelBufferView & Input,float * Output,const int32 NumOutputSamples)
```

AST · строки 15–28

```
17 Вызывает check(Input.IsEmpty() || NumOutputSamples == Input.Num() * Input[0].Num())
18 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < Input.Num(); ++ChannelIndex)
20   Объявляет — float* OutputSample = Output + ChannelIndex;
21   Объявляет — TArrayView<float> InputChannel = Input[ChannelIndex];
22   Перебор — for (float Sample : InputChannel)
24     Записывает в *OutputSample значение Sample
25     Обновляет OutputSample операцией += с Input.Num()
```

<a id="sym-329127"></a>

## UE::Subsonic::FWaveGenerator::FWaveGenerator

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicWaveGenerator.cpp, строка 31 · function

```
UE::Subsonic::FWaveGenerator::FWaveGenerator(TSharedRef<const FSoundWaveData> SoundWaveData,Audio::FMixerDevice * MixerDevice)
```

AST · строки 31–37

```
33 Объявляет — const float SampleRate = MixerDevice->GetSampleRate();
34 Объявляет — FSoundWaveProxyPlayer::FSettings Settings(SampleRate, SoundWaveData->GetNumChannels());
35 Записывает в Player значение FSoundWaveProxyPlayer::Create(Settings)
36 Вызывает Player->SetSoundWave(SoundWaveData)
```

<a id="sym-329128"></a>

## UE::Subsonic::FWaveGenerator::~FWaveGenerator

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicWaveGenerator.cpp, строка 39 · function

```
UE::Subsonic::FWaveGenerator::~FWaveGenerator()
```

AST · строки 39–41

```
40 Пустое тело функции.
```

<a id="sym-329129"></a>

## UE::Subsonic::FWaveGenerator::OnGenerateAudio

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicWaveGenerator.cpp, строка 43 · function

```
int32 UE::Subsonic::FWaveGenerator::OnGenerateAudio(float * OutAudio,int32 InNumSamples)
```

AST · строки 43–62

```
45 Объявляет — const int32 NumChannels = GetNumChannels();
46 Вызывает check(InNumSamples >= 0 && NumChannels > 0 && InNumSamples % NumChannels == 0)
47 Объявляет — const int32 NumFrames = InNumSamples / NumChannels;
49 Объявляет — Audio::FMultichannelBuffer TempBuffer;
50 Цикл — for (int32 i = 0; i < NumChannels; ++i)
52   Объявляет — Audio::FAlignedFloatBuffer ChannelBuffer;
53   Вызывает ChannelBuffer.SetNumUninitialized(NumFrames)
54   Вызывает TempBuffer.Add(MoveTemp(ChannelBuffer))
57 Объявляет — Audio::FMultichannelBufferView TempBufferView = Audio::MakeMultichannelBufferView(TempBuffer);
58 Вызывает Player->RenderMultiChannelAudio(TempBufferView)
59 Вызывает WaveGeneratorPrivate::Interleave(TempBufferView, OutAudio, InNumSamples)
61 Возвращает InNumSamples
```

<a id="sym-329130"></a>

## UE::Subsonic::FWaveGenerator::GetNumChannels

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicWaveGenerator.cpp, строка 64 · function

```
int32 UE::Subsonic::FWaveGenerator::GetNumChannels() const
```

Возвращает результат Player->GetSourceNumChannels без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Player->GetSourceNumChannels()
```

<a id="sym-329131"></a>

## UE::Subsonic::FWaveGenerator::IsFinished

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicWaveGenerator.cpp, строка 69 · function

```
bool UE::Subsonic::FWaveGenerator::IsFinished() const
```

Возвращает результат Player->IsFinished без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–72

```
71 Возвращает Player->IsFinished()
```

<a id="sym-329132"></a>

## UE::Subsonic::FWaveGenerator::FWaveGenerator

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicWaveGenerator.h, строка 23 · prototype

```
UE::Subsonic::FWaveGenerator::FWaveGenerator(TSharedRef<const FSoundWaveData> SoundWaveData,Audio::FMixerDevice * MixerDevice)
```

[Разбор связанной реализации](symbols-0330.md#sym-329127)

<a id="sym-329133"></a>

## UE::Subsonic::FWaveGenerator::OnGenerateAudio

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicWaveGenerator.h, строка 27 · prototype

```
int32 UE::Subsonic::FWaveGenerator::OnGenerateAudio(float * OutAudio,int32 InNumSamples)
```

[Разбор связанной реализации](symbols-0330.md#sym-329129)

<a id="sym-329134"></a>

## UE::Subsonic::FWaveGenerator::GetNumChannels

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicWaveGenerator.h, строка 28 · prototype

```
int32 UE::Subsonic::FWaveGenerator::GetNumChannels() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329130)

<a id="sym-329135"></a>

## UE::Subsonic::FWaveGenerator::IsFinished

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/StandardEventSubscribers/SubsonicWaveGenerator.h, строка 29 · prototype

```
bool UE::Subsonic::FWaveGenerator::IsFinished() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329131)

<a id="sym-329136"></a>

## UE::Subsonic::FSubsonicEngineModule::StartupModule

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEngineModule.cpp, строка 10 · function

```
void UE::Subsonic::FSubsonicEngineModule::StartupModule()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-329137"></a>

## UE::Subsonic::FSubsonicEngineModule::ShutdownModule

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEngineModule.cpp, строка 14 · function

```
void UE::Subsonic::FSubsonicEngineModule::ShutdownModule()
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-329138"></a>

## UE::Subsonic::USubsonicEventCollection::GetDefinition

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 13 · function

```
const Core::FSubsonicEventCollectionDefinition & UE::Subsonic::USubsonicEventCollection::GetDefinition() const
```

Границы Ctags · строки 13–16

```
15 Возвращает CollectionDefinition
```

<a id="sym-329139"></a>

## UE::Subsonic::USubsonicEventCollection::GetDefinitionPropertyName

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 19 · function

```
FName UE::Subsonic::USubsonicEventCollection::GetDefinitionPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами USubsonicEventCollection, CollectionDefinition. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает GET_MEMBER_NAME_CHECKED(USubsonicEventCollection, CollectionDefinition)
```

<a id="sym-329140"></a>

## UE::Subsonic::USubsonicEventCollection::GetHandle

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 25 · function

```
Core::FCollectionHandle UE::Subsonic::USubsonicEventCollection::GetHandle() const
```

AST с фрагментами · строки 25–43

```
27 Ветка препроцессора — #if WITH_EDITORONLY_DATA
28   Объявляет — FName CollectionName;
29   Если (const UPackage* CollectionPackage = GetPackage())
31     Объявляет — const FTopLevelAssetPath AssetPath(CollectionPackage);
32     Записывает в CollectionName значение AssetPath.GetPackageName()
36 Возвращает Core::FCollectionHandle { #if WITH_EDITORONLY_DATA .CollectionName = CollectionName, #endif // WITH_EDITORONLY_DATA .CollectionId = CollectionDefinition.GetCollectionId(), }
```

<a id="sym-329141"></a>

## UE::Subsonic::USubsonicEventCollection::GetMutableDefinition

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 46 · function

```
Core::FSubsonicEventCollectionDefinition & UE::Subsonic::USubsonicEventCollection::GetMutableDefinition()
```

Границы Ctags · строки 46–49

```
48 Возвращает CollectionDefinition
```

<a id="sym-329142"></a>

## UE::Subsonic::USubsonicEventCollection::PostEditChangeChainProperty

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 51 · function

```
void UE::Subsonic::USubsonicEventCollection::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 51–72

```
53 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
55 Ветка препроцессора — #if WITH_EDITORONLY_DATA
56   Цикл — for (auto* Node = PropertyChangedEvent.PropertyChain.GetHead(); Node; Node = Node->GetNextNode())
58     Объявляет — const FName PropName = Node->GetValue()->GetFName();
59     Если (PropName == Core::FSubsonicEventCollectionDefinition::GetParametersPropertyName() || PropName == Core::FSubsonicEvent::GetParametersPropertyName() || PropName == Core::FSubsonicEventActionBase::GetBindingsParameterName())
63       Объявляет — const bool bBindingsRemoved = CollectionDefinition.RemoveStaleBindings(GetHandle(), true /* bPromptRemoval */);
64       Если (bBindingsRemoved)
66         Вызывает CollectionDefinition.BindAllParameters()
68       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-329143"></a>

## UE::Subsonic::USubsonicEventCollection::PostEditUndo

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 74 · function

```
void UE::Subsonic::USubsonicEventCollection::PostEditUndo()
```

AST · строки 74–80

```
76 Вызывает Super::PostEditUndo()
78 Вызывает CollectionDefinition.RemoveStaleBindings(GetHandle())
79 Вызывает CollectionDefinition.BindAllParameters()
```

<a id="sym-329144"></a>

## UE::Subsonic::USubsonicEventCollection::SetDefinition

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 84 · function

```
void UE::Subsonic::USubsonicEventCollection::SetDefinition(Core::FSubsonicEventCollectionDefinition && Definition)
```

AST · строки 84–87

```
86 Записывает в CollectionDefinition значение MoveTemp(Definition)
```

<a id="sym-329145"></a>

## UE::Subsonic::USubsonicEventCollection::PostInitProperties

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 89 · function

```
void UE::Subsonic::USubsonicEventCollection::PostInitProperties()
```

AST · строки 89–93

```
91 Вызывает Super::PostInitProperties()
92 Вызывает CollectionDefinition.AssignId()
```

<a id="sym-329146"></a>

## UE::Subsonic::USubsonicEventCollection::PostLoad

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 95 · function

```
void UE::Subsonic::USubsonicEventCollection::PostLoad()
```

AST · строки 95–111

```
97 Вызывает checkf(CollectionDefinition.IsValid(), TEXT("Definition should have an assigned Id by this point (via PostInitProperties)"))
99 Вызывает Super::PostLoad()
101 Объявляет — Audio::FDeviceId DeviceId = INDEX_NONE;
102 Если (const UWorld* World = GetWorld())
104   Если (const FAudioDevice* AudioDevice = World->GetAudioDeviceRaw())
106     Записывает в DeviceId значение AudioDevice->DeviceID
110 Вызывает CollectionDefinition.Register(GetHandle(), DeviceId)
```

<a id="sym-329147"></a>

## UE::Subsonic::USubsonicEventCollection::BeginDestroy

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 113 · function

```
void UE::Subsonic::USubsonicEventCollection::BeginDestroy()
```

AST · строки 113–117

```
115 Вызывает CollectionDefinition.Unregister()
116 Вызывает Super::BeginDestroy()
```

<a id="sym-329148"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::BeginDestroy

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 119 · function

```
void UE::Subsonic::USubsonicEventCollectionExecutor::BeginDestroy()
```

AST · строки 119–123

```
121 Вызывает Executor.Reset()
122 Вызывает Super::BeginDestroy()
```

<a id="sym-329149"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::Create

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 125 · function

```
USubsonicEventCollectionExecutor * UE::Subsonic::USubsonicEventCollectionExecutor::Create(UObject & Parent,FName Name,const USubsonicEventCollection & InCollection,Audio::FDeviceId DeviceId)
```

AST · строки 125–170

```
127 Если (USubsonicEventCollectionExecutor* NewExecutor = NewObject<USubsonicEventCollectionExecutor>(&Parent, Name, RF_Transient))
129   Операция — class FEventCollectionAccessor : public Core::FSubsonicExecutor::ICollectionAccessor { // Parent USubsonicEventExecutor contains strong ptr, so no need // to induce GC overhead by making this a strong pointer. TWeakObjectPtr<const USubsonicEventCollection> Collection; public: FEventCollectionAccessor(const USubsonicEventCollection& InCol) : Collection(TWeakObjectPtr<const USubsonicEventCollection>(&InCol)) { } virtual ~FEventCollectionAccessor() = default; const Core::FSubsonicEventCollectionDefinition* GetDefinition() const override final { if (Collection.IsValid()) { return &Collection->GetDefinition(); } return nullptr; } Core::FCollectionHandle GetHandle() const override final { if (Collection.IsValid()) { return Collection->GetHandle(); } return Core::FCollectionHandle(); } }
164   Записывает в NewExecutor->Collection значение &InCollection
165   Записывает в NewExecutor->Executor значение Core::FSubsonicExecutor::Create(DeviceId, MakeUnique<FEventCollectionAccessor>(InCollection))
166   Возвращает NewExecutor
169 Возвращает nullptr
```

<a id="sym-329150"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::Create::FEventCollectionAccessor::FEventCollectionAccessor

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 136 · function

```
UE::Subsonic::USubsonicEventCollectionExecutor::Create::FEventCollectionAccessor::FEventCollectionAccessor(const USubsonicEventCollection & InCol)
```

AST · строки 136–139

```
137 Инициализирует — : Collection(TWeakObjectPtr<const USubsonicEventCollection>(&InCol))
138 Пустое тело функции.
```

<a id="sym-329151"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::Create::FEventCollectionAccessor::~FEventCollectionAccessor

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 141 · prototype

```
UE::Subsonic::USubsonicEventCollectionExecutor::Create::FEventCollectionAccessor::~FEventCollectionAccessor()
```

Явное объявление · строки 141–141

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-329152"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::Create::FEventCollectionAccessor::GetDefinition

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 143 · function

```
const Core::FSubsonicEventCollectionDefinition * UE::Subsonic::USubsonicEventCollectionExecutor::Create::FEventCollectionAccessor::GetDefinition() const
```

AST · строки 143–151

```
145 Если (Collection.IsValid())
147   Возвращает &Collection->GetDefinition()
150 Возвращает nullptr
```

<a id="sym-329153"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::Create::FEventCollectionAccessor::GetHandle

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 153 · function

```
Core::FCollectionHandle UE::Subsonic::USubsonicEventCollectionExecutor::Create::FEventCollectionAccessor::GetHandle() const
```

AST · строки 153–161

```
155 Если (Collection.IsValid())
157   Возвращает Collection->GetHandle()
160 Возвращает Core::FCollectionHandle()
```

<a id="sym-329154"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::ExecuteEvent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 172 · function

```
void UE::Subsonic::USubsonicEventCollectionExecutor::ExecuteEvent(FGameplayTag EventTag,ESubsonicExecutionResult & OutResult)
```

AST · строки 172–176

```
174 Объявляет — const bool bExecuted = Executor.IsValid() && Executor->ExecuteEvent(EventTag.GetTagName());
175 Записывает в OutResult значение bExecuted ? ESubsonicExecutionResult::Succeeded : ESubsonicExecutionResult::Failed
```

<a id="sym-329155"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::GetCollectionChecked

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 178 · function

```
const USubsonicEventCollection & UE::Subsonic::USubsonicEventCollectionExecutor::GetCollectionChecked() const
```

Границы Ctags · строки 178–182

```
180 Вызывает check(Collection.Get())
181 Возвращает *Collection.Get()
```

<a id="sym-329156"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::GetCollection

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 184 · function

```
const USubsonicEventCollection * UE::Subsonic::USubsonicEventCollectionExecutor::GetCollection() const
```

Возвращает результат Collection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает Collection.Get()
```

<a id="sym-329157"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::GetExecutor

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 189 · function

```
const Core::FSubsonicExecutor & UE::Subsonic::USubsonicEventCollectionExecutor::GetExecutor() const
```

Границы Ctags · строки 189–193

```
191 Вызывает check(IsValid())
192 Возвращает *Executor.Get()
```

<a id="sym-329158"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::IsValid

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 195 · function

```
bool UE::Subsonic::USubsonicEventCollectionExecutor::IsValid() const
```

AST · строки 195–198

```
197 Возвращает Executor.IsValid() && Executor->IsValid() && GetCollection() != nullptr
```

<a id="sym-329159"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::Unregister

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicEventCollectionObjects.cpp, строка 200 · function

```
void UE::Subsonic::USubsonicEventCollectionExecutor::Unregister()
```

AST · строки 200–209

```
202 Если (Executor.IsValid())
204   Вызывает Executor->Unregister()
205   Вызывает Executor.Reset()
208 Записывает в Collection значение nullptr
```

<a id="sym-329160"></a>

## UE::Subsonic::SubsystemPrivate::TryGetDeviceIdFromWorldObject

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 20 · function

```
bool UE::Subsonic::SubsystemPrivate::TryGetDeviceIdFromWorldObject(const UObject * WorldContextObject,Audio::FDeviceId & OutDeviceId)
```

AST · строки 20–45

```
22 Записывает в OutDeviceId значение INDEX_NONE
23 Если (WorldContextObject)
25   Если (GEngine)
27     Если (UWorld* World = GEngine->GetWorldFromContextObject(WorldContextObject, EGetWorldErrorMode::LogAndReturnNull))
29       Записывает в OutDeviceId значение World->GetAudioDevice().GetDeviceID()
30       Возвращает true
34 Иначе
36   Если (FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
38     Записывает в OutDeviceId значение DeviceManager->GetActiveAudioDevice().GetDeviceID()
39     Возвращает true
44 Возвращает false
```

<a id="sym-329161"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::FSubsonicEventRegistry

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 50 · prototype

```
UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::FSubsonicEventRegistry()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-329162"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::~FSubsonicEventRegistry

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 52 · prototype

```
UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::~FSubsonicEventRegistry()
```

Явное объявление · строки 52–52

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-329163"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::IterateSubscribersMatchingDevice

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 55 · function

```
void UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::IterateSubscribersMatchingDevice(Audio::FDeviceId DeviceId,TFunctionRef<void (TScriptInterface<Core::ISubsonicEventSubscriberInterface> &)> Func)
```

AST · строки 55–82

```
57 Перебор — for (TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber : EventSubscribers)
59   Объявляет — TOptional<Audio::FDeviceId> SubscriberDeviceId;
60   Если (UObject* SubscriberObject = Subscriber.GetObject())
62     Если (const UAudioEngineSubsystem* Subsystem = Cast<UAudioEngineSubsystem>(SubscriberObject))
64       Если (DeviceId == Subsystem->GetAudioDeviceId())
66         Вызывает Func(Subscriber)
69     Иначе
71       Объявляет — Audio::FDeviceId WorldDeviceId = INDEX_NONE;
72       Если (TryGetDeviceIdFromWorldObject(Subscriber.GetObject(), WorldDeviceId))
74         Если (WorldDeviceId == DeviceId)
76           Вызывает Func(Subscriber)
```

<a id="sym-329164"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnCollectionRegistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 85 · function

```
void UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnCollectionRegistered(const Core::FCollectionHandle & InHandle,Audio::FDeviceId DeviceId)
```

AST · строки 85–91

```
87 Вызывает IterateSubscribersMatchingDevice(DeviceId, [&InHandle](TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber) { Subscriber->OnCollectionRegistered(InHandle); })
```

<a id="sym-329165"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnCollectionRegistered::__anon76d8e9230102

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 88 · function

```
UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnCollectionRegistered::__anon76d8e9230102(TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber)
```

Лямбда AST · строки 88–90

```
87 Захват лямбды — [&InHandle]
89 Вызывает Subscriber->OnCollectionRegistered(InHandle)
```

<a id="sym-329166"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnCollectionUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 93 · function

```
void UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnCollectionUnregistered(const Core::FCollectionHandle & InHandle,Audio::FDeviceId DeviceId)
```

AST · строки 93–99

```
95 Вызывает IterateSubscribersMatchingDevice(DeviceId, [&InHandle](TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber) { Subscriber->OnCollectionUnregistered(InHandle); })
```

<a id="sym-329167"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnCollectionUnregistered::__anon76d8e9230202

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 96 · function

```
UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnCollectionUnregistered::__anon76d8e9230202(TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber)
```

Лямбда AST · строки 96–98

```
95 Захват лямбды — [&InHandle]
97 Вызывает Subscriber->OnCollectionUnregistered(InHandle)
```

<a id="sym-329168"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnEventPreExecute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 101 · function

```
void UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnEventPreExecute(const Core::FSubsonicExecutor & InExecutor,const Core::FEventHandle & InEventHandle)
```

AST · строки 101–107

```
103 Вызывает IterateSubscribersMatchingDevice(InExecutor.GetDeviceId(), [&InExecutor, &InEventHandle](TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber) { Subscriber->OnEventPreExecute(InExecutor, InEventHandle); })
```

<a id="sym-329169"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnEventPreExecute::__anon76d8e9230302

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 104 · function

```
UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnEventPreExecute::__anon76d8e9230302(TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber)
```

Лямбда AST · строки 104–106

```
103 Захват лямбды — [&InExecutor, &InEventHandle]
105 Вызывает Subscriber->OnEventPreExecute(InExecutor, InEventHandle)
```

<a id="sym-329170"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnEventPostExecute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 109 · function

```
void UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnEventPostExecute(const Core::FSubsonicExecutor & InExecutor,const Core::FEventHandle & InEventHandle)
```

AST · строки 109–115

```
111 Вызывает IterateSubscribersMatchingDevice(InExecutor.GetDeviceId(), [&InExecutor, &InEventHandle](TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber) { Subscriber->OnEventPostExecute(InExecutor, InEventHandle); })
```

<a id="sym-329171"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnEventPostExecute::__anon76d8e9230402

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 112 · function

```
UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnEventPostExecute::__anon76d8e9230402(TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber)
```

Лямбда AST · строки 112–114

```
111 Захват лямбды — [&InExecutor, &InEventHandle]
113 Вызывает Subscriber->OnEventPostExecute(InExecutor, InEventHandle)
```

<a id="sym-329172"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnEventSubscriberRegistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 117 · function

```
void UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnEventSubscriberRegistered(Core::ISubsonicEventSubscriberInterface & EventSubscriber)
```

AST · строки 117–123

```
119 Объявляет — TScriptInterface<Core::ISubsonicEventSubscriberInterface> ScriptInterface;
120 Вызывает ScriptInterface.SetObject(Cast<UObject>(&EventSubscriber))
121 Вызывает ScriptInterface.SetInterface(&EventSubscriber)
122 Вызывает EventSubscribers.AddUnique(ScriptInterface)
```

<a id="sym-329173"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnEventSubscriberUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 125 · function

```
void UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnEventSubscriberUnregistered(Core::ISubsonicEventSubscriberInterface & EventSubscriber)
```

AST · строки 125–131

```
127 Объявляет — TScriptInterface<Core::ISubsonicEventSubscriberInterface> ScriptInterface;
128 Вызывает ScriptInterface.SetObject(Cast<UObject>(&EventSubscriber))
129 Вызывает ScriptInterface.SetInterface(&EventSubscriber)
130 Вызывает EventSubscribers.Remove(ScriptInterface)
```

<a id="sym-329174"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnExecutorRegistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 133 · function

```
void UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnExecutorRegistered(const Core::FSubsonicExecutor & InExecutor)
```

AST · строки 133–139

```
135 Вызывает IterateSubscribersMatchingDevice(InExecutor.GetDeviceId(), [&](TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber) { Subscriber->OnExecutorRegistered(InExecutor); })
```

<a id="sym-329175"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnExecutorRegistered::__anon76d8e9230502

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 136 · function

```
UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnExecutorRegistered::__anon76d8e9230502(TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber)
```

Лямбда AST · строки 136–138

```
135 Захват лямбды — [&]
137 Вызывает Subscriber->OnExecutorRegistered(InExecutor)
```

<a id="sym-329176"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnExecutorUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 141 · function

```
void UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnExecutorUnregistered(const Core::FSubsonicExecutor & InExecutor)
```

AST · строки 141–147

```
143 Вызывает IterateSubscribersMatchingDevice(InExecutor.GetDeviceId(), [&](TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber) { Subscriber->OnExecutorUnregistered(InExecutor); })
```

<a id="sym-329177"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnExecutorUnregistered::__anon76d8e9230602

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 144 · function

```
UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::OnExecutorUnregistered::__anon76d8e9230602(TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [&]
145 Вызывает Subscriber->OnExecutorUnregistered(InExecutor)
```

<a id="sym-329178"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::AddReferencedObjects

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 150 · function

```
void UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 150–158

```
152 Объявляет — TArray<TObjectPtr<UObject>> Objects;
153 Вызывает Algo::Transform(EventSubscribers, Objects, [](const TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber) { return TObjectPtr<UObject>(Subscriber.GetObject()); })
157 Вызывает Collector.AddReferencedObjects(Objects)
```

<a id="sym-329179"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::AddReferencedObjects::__anon76d8e9230702

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 154 · function

```
UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::AddReferencedObjects::__anon76d8e9230702(const TScriptInterface<Core::ISubsonicEventSubscriberInterface>& Subscriber)
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — []
155 Возвращает TObjectPtr<UObject>(Subscriber.GetObject())
```

<a id="sym-329180"></a>

## UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::GetReferencerName

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 160 · function

```
FString UE::Subsonic::SubsystemPrivate::FSubsonicEventRegistry::GetReferencerName() const
```

AST · строки 160–163

```
162 Возвращает "FSubsonicEventRegistry"
```

<a id="sym-329181"></a>

## UE::Subsonic::USubsonicSubsystem::Initialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 170 · function

```
void UE::Subsonic::USubsonicSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 170–175

```
172 Вызывает Super::Initialize(Collection)
174 Вызывает Core::ISubsonicEventRegistry::Initialize(TUniquePtr<Core::ISubsonicEventRegistry>(new SubsystemPrivate::FSubsonicEventRegistry()))
```

<a id="sym-329182"></a>

## UE::Subsonic::USubsonicSubsystem::Deinitialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 177 · function

```
void UE::Subsonic::USubsonicSubsystem::Deinitialize()
```

AST · строки 177–181

```
179 Вызывает Super::Deinitialize()
180 Вызывает Core::ISubsonicEventRegistry::Deinitialize()
```

<a id="sym-329183"></a>

## UE::Subsonic::USubsonicSubsystem::CreateExecutorBP

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Private/SubsonicSubsystem.cpp, строка 183 · function

```
USubsonicEventCollectionExecutor * UE::Subsonic::USubsonicSubsystem::CreateExecutorBP(UObject * WorldContextObject,FName Name,const USubsonicEventCollection * InCollection)
```

AST · строки 183–195

```
185 Если (InCollection && WorldContextObject)
187   Объявляет — Audio::FDeviceId DeviceId = INDEX_NONE;
188   Если (SubsystemPrivate::TryGetDeviceIdFromWorldObject(WorldContextObject, DeviceId))
190     Возвращает USubsonicEventCollectionExecutor::Create(*WorldContextObject, Name, *InCollection, DeviceId)
194 Возвращает nullptr
```

<a id="sym-329184"></a>

## UE::Subsonic::FSubsonicEventAction_GeneratorSourcePlay::~FSubsonicEventAction_GeneratorSourcePlay

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardActions/SubsonicAction_GeneratorSource.h, строка 19 · prototype

```
UE::Subsonic::FSubsonicEventAction_GeneratorSourcePlay::~FSubsonicEventAction_GeneratorSourcePlay()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-329185"></a>

## UE::Subsonic::FSubsonicEventAction_GeneratorSourcePlay::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardActions/SubsonicAction_GeneratorSource.h, строка 21 · prototype

```
void UE::Subsonic::FSubsonicEventAction_GeneratorSourcePlay::Execute(const Core::FSubsonicExecutor & InExecutor,const Core::FActionHandle & InHandle) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329003)

<a id="sym-329186"></a>

## UE::Subsonic::FSubsonicEventAction_GeneratorSourcePlay::GetDisplayInfo

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardActions/SubsonicAction_GeneratorSource.h, строка 24 · prototype

```
FText UE::Subsonic::FSubsonicEventAction_GeneratorSourcePlay::GetDisplayInfo() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329004)

<a id="sym-329187"></a>

## UE::Subsonic::FSubsonicEventAction_GeneratorSourceStop::~FSubsonicEventAction_GeneratorSourceStop

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardActions/SubsonicAction_GeneratorSource.h, строка 53 · prototype

```
UE::Subsonic::FSubsonicEventAction_GeneratorSourceStop::~FSubsonicEventAction_GeneratorSourceStop()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-329188"></a>

## UE::Subsonic::FSubsonicEventAction_GeneratorSourceStop::Execute

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardActions/SubsonicAction_GeneratorSource.h, строка 55 · prototype

```
void UE::Subsonic::FSubsonicEventAction_GeneratorSourceStop::Execute(const Core::FSubsonicExecutor & InExecutor,const Core::FActionHandle & InHandle) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329005)

<a id="sym-329189"></a>

## UE::Subsonic::FSubsonicEventAction_GeneratorSourceStop::GetDisplayInfo

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardActions/SubsonicAction_GeneratorSource.h, строка 58 · prototype

```
FText UE::Subsonic::FSubsonicEventAction_GeneratorSourceStop::GetDisplayInfo() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329006)

<a id="sym-329190"></a>

## UE::Subsonic::USubsonicEventSubscriberBase::Initialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicEventSubscriberBase.h, строка 23 · prototype

```
void UE::Subsonic::USubsonicEventSubscriberBase::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0330.md#sym-329051)

<a id="sym-329191"></a>

## UE::Subsonic::USubsonicEventSubscriberBase::Deinitialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicEventSubscriberBase.h, строка 24 · prototype

```
void UE::Subsonic::USubsonicEventSubscriberBase::Deinitialize()
```

[Разбор связанной реализации](symbols-0330.md#sym-329052)

<a id="sym-329192"></a>

## UE::Subsonic::FInstanceSources::ApplyParameters

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 46 · prototype

```
void UE::Subsonic::FInstanceSources::ApplyParameters(FSubsonicRelay & Relay)
```

[Разбор связанной реализации](symbols-0330.md#sym-329095)

Комментарий исходника

```
Merges all three layers (authored < trigger < runtime) and enqueues a
SetParameters command into the relay's global command queue.
```

<a id="sym-329193"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::USubsonicGeneratorSourceSubscriber

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 61 · prototype

```
UE::Subsonic::USubsonicGeneratorSourceSubscriber::USubsonicGeneratorSourceSubscriber()
```

[Разбор связанной реализации](symbols-0330.md#sym-329102)

<a id="sym-329194"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::Initialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 64 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0330.md#sym-329103)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-329195"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::Deinitialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 65 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::Deinitialize()
```

[Разбор связанной реализации](symbols-0330.md#sym-329104)

<a id="sym-329196"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnCollectionRegistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 68 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnCollectionRegistered(const FCollectionHandle & InEvent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329106)

<a id="sym-329197"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnCollectionUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 69 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnCollectionUnregistered(const FCollectionHandle & InEvent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329107)

<a id="sym-329198"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnExecutorRegistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 71 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnExecutorRegistered(const Core::FSubsonicExecutor & InExecutor)
```

[Разбор связанной реализации](symbols-0330.md#sym-329108)

<a id="sym-329199"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnExecutorUnregistered

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 72 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::OnExecutorUnregistered(const Core::FSubsonicExecutor & InExecutor)
```

[Разбор связанной реализации](symbols-0330.md#sym-329109)

<a id="sym-329200"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::PlaySound

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 74 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::PlaySound(FName Name,USoundWave & Sound,const FSubsonicParameterStore & Params,bool bReleaseExisting=true)
```

[Разбор связанной реализации](symbols-0330.md#sym-329111)

<a id="sym-329201"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::PlaySound

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 75 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::PlaySound(const FExecutorScopeKey & InKey,FName Name,USoundWave & Sound,const FSubsonicParameterStore & Params,bool bReleaseExisting=true)
```

[Разбор связанной реализации](symbols-0330.md#sym-329112)

<a id="sym-329202"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::StopSound

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 77 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::StopSound(FName Name)
```

[Разбор связанной реализации](symbols-0330.md#sym-329113)

<a id="sym-329203"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::StopSound

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 78 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::StopSound(const FExecutorScopeKey & InKey,FName Name)
```

[Разбор связанной реализации](symbols-0330.md#sym-329114)

<a id="sym-329204"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetParameters

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 80 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetParameters(FName SourceName,const FSubsonicParameterStore & Params)
```

[Разбор связанной реализации](symbols-0330.md#sym-329115)

<a id="sym-329205"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetParameters

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 81 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetParameters(const FExecutorScopeKey & InKey,FName SourceName,const FSubsonicParameterStore & Params)
```

[Разбор связанной реализации](symbols-0330.md#sym-329116)

<a id="sym-329206"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetAuthoredParameters

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 83 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetAuthoredParameters(FName SourceName,FSubsonicParameterStore Params)
```

[Разбор связанной реализации](symbols-0330.md#sym-329117)

<a id="sym-329207"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetAuthoredParameters

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 84 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::SetAuthoredParameters(const FExecutorScopeKey & InKey,FName SourceName,FSubsonicParameterStore Params)
```

[Разбор связанной реализации](symbols-0330.md#sym-329118)

<a id="sym-329208"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::Tick

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 87 · prototype

```
void UE::Subsonic::USubsonicGeneratorSourceSubscriber::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0330.md#sym-329119)

Комментарий исходника

```
FTickableGameObject interface
```

<a id="sym-329209"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::IsTickableInEditor

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 88 · function

```
bool UE::Subsonic::USubsonicGeneratorSourceSubscriber::IsTickableInEditor() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–88

```
88 Возвращает true
```

<a id="sym-329210"></a>

## UE::Subsonic::USubsonicGeneratorSourceSubscriber::GetStatId

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicGeneratorSourceSubscriber.h, строка 89 · prototype

```
TStatId UE::Subsonic::USubsonicGeneratorSourceSubscriber::GetStatId() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329122)

<a id="sym-329211"></a>

## UE::Subsonic::FSubsonicRelay::EnqueueCommand

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicRelay.h, строка 32 · prototype

```
void UE::Subsonic::FSubsonicRelay::EnqueueCommand(FRelayCommand && Cmd)
```

[Разбор связанной реализации](symbols-0330.md#sym-329123)

Комментарий исходника

```
Append a command to the pending queue (lock-protected).
```

<a id="sym-329212"></a>

## UE::Subsonic::FSubsonicRelay::Tick

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/StandardEventSubscribers/SubsonicRelay.h, строка 36 · prototype

```
void UE::Subsonic::FSubsonicRelay::Tick(Audio::FMixerDevice & MixerDevice)
```

[Разбор связанной реализации](symbols-0330.md#sym-329124)

Комментарий исходника

```
Game thread (called from subscriber Tick): flush pending commands into a single
AudioRenderThreadCommand lambda on the mixer device.
```

<a id="sym-329213"></a>

## UE::Subsonic::FindDeviceSubsystem

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicDeviceUtils.h, строка 13 · function

```
SubsystemType * UE::Subsonic::FindDeviceSubsystem(const Core::FExecutorScopeKey & InKey)
```

AST · строки 13–34

```
15 Объявляет — const FAudioDevice* AudioDevice = nullptr;
16 Если (const FAudioDeviceManager* DeviceManager = FAudioDeviceManager::Get())
18   Если (InKey.DeviceId == INDEX_NONE)
20     Записывает в AudioDevice значение DeviceManager->GetMainAudioDeviceRaw()
22   Иначе
24     Записывает в AudioDevice значение DeviceManager->GetAudioDeviceRaw(InKey.DeviceId)
28 Если (AudioDevice)
30   Возвращает AudioDevice->GetSubsystem<SubsystemType>()
33 Возвращает nullptr
```

<a id="sym-329214"></a>

## UE::Subsonic::USubsonicEventCollection::GetDefinition

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 21 · prototype

```
UE_API const Core::FSubsonicEventCollectionDefinition & UE::Subsonic::USubsonicEventCollection::GetDefinition() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329138)

<a id="sym-329215"></a>

## UE::Subsonic::USubsonicEventCollection::GetDefinitionPropertyName

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 24 · prototype

```
UE_API FName UE::Subsonic::USubsonicEventCollection::GetDefinitionPropertyName()
```

[Разбор связанной реализации](symbols-0330.md#sym-329139)

<a id="sym-329216"></a>

## UE::Subsonic::USubsonicEventCollection::GetHandle

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 27 · prototype

```
UE_API Core::FCollectionHandle UE::Subsonic::USubsonicEventCollection::GetHandle() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329140)

<a id="sym-329217"></a>

## UE::Subsonic::USubsonicEventCollection::GetMutableDefinition

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 30 · prototype

```
UE_API UE_INTERNAL Core::FSubsonicEventCollectionDefinition & UE::Subsonic::USubsonicEventCollection::GetMutableDefinition()
```

Реализация для этой записи пока не установлена.

<a id="sym-329218"></a>

## UE::Subsonic::USubsonicEventCollection::SetDefinition

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 33 · prototype

```
UE_API void UE::Subsonic::USubsonicEventCollection::SetDefinition(Core::FSubsonicEventCollectionDefinition && Definition)
```

[Разбор связанной реализации](symbols-0330.md#sym-329144)

<a id="sym-329219"></a>

## UE::Subsonic::USubsonicEventCollection::PostInitProperties

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 39 · prototype

```
void UE::Subsonic::USubsonicEventCollection::PostInitProperties()
```

[Разбор связанной реализации](symbols-0330.md#sym-329145)

<a id="sym-329220"></a>

## UE::Subsonic::USubsonicEventCollection::PostLoad

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 40 · prototype

```
void UE::Subsonic::USubsonicEventCollection::PostLoad()
```

[Разбор связанной реализации](symbols-0330.md#sym-329146)

<a id="sym-329221"></a>

## UE::Subsonic::USubsonicEventCollection::BeginDestroy

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 41 · prototype

```
void UE::Subsonic::USubsonicEventCollection::BeginDestroy()
```

[Разбор связанной реализации](symbols-0330.md#sym-329147)

<a id="sym-329222"></a>

## UE::Subsonic::USubsonicEventCollection::PostEditChangeChainProperty

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 44 · prototype

```
void UE::Subsonic::USubsonicEventCollection::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329142)

<a id="sym-329223"></a>

## UE::Subsonic::USubsonicEventCollection::PostEditUndo

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 45 · prototype

```
void UE::Subsonic::USubsonicEventCollection::PostEditUndo()
```

[Разбор связанной реализации](symbols-0330.md#sym-329143)

<a id="sym-329224"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::BeginDestroy

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 63 · prototype

```
void UE::Subsonic::USubsonicEventCollectionExecutor::BeginDestroy()
```

[Разбор связанной реализации](symbols-0330.md#sym-329148)

<a id="sym-329225"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::Create

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 66 · prototype

```
UE_API USubsonicEventCollectionExecutor * UE::Subsonic::USubsonicEventCollectionExecutor::Create(UObject & Parent,FName Name,const USubsonicEventCollection & InCollection,Audio::FDeviceId DeviceId)
```

[Разбор связанной реализации](symbols-0330.md#sym-329149)

Комментарий исходника

```
Creates a transient executor that is bound to the given collection.
```

<a id="sym-329226"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::ExecuteEvent

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 72 · prototype

```
UE_API void UE::Subsonic::USubsonicEventCollectionExecutor::ExecuteEvent(FGameplayTag EventTag,ESubsonicExecutionResult & OutResult)
```

[Разбор связанной реализации](symbols-0330.md#sym-329154)

Комментарий исходника

```
Executes an event with the given gameplay tag if it exists.
Sets OutResult to Succeeded if event was found and executed,
Failed if not (enum provided as execution expansion support).
```

<a id="sym-329227"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::GetCollection

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 75 · prototype

```
UE_API const USubsonicEventCollection * UE::Subsonic::USubsonicEventCollectionExecutor::GetCollection() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329156)

Комментарий исходника

```
Returns collection executor is bound to.
```

<a id="sym-329228"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::GetCollectionChecked

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 78 · prototype

```
UE_API const USubsonicEventCollection & UE::Subsonic::USubsonicEventCollectionExecutor::GetCollectionChecked() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329155)

Комментарий исходника

```
Returns collection executor is bound to and asserts if no collection is set.
```

<a id="sym-329229"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::GetExecutor

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 81 · prototype

```
UE_API const Core::FSubsonicExecutor & UE::Subsonic::USubsonicEventCollectionExecutor::GetExecutor() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329157)

Комментарий исходника

```
Returns underlying executor UObject wraps.
```

<a id="sym-329230"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::IsValid

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 84 · prototype

```
UE_API bool UE::Subsonic::USubsonicEventCollectionExecutor::IsValid() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329158)

Комментарий исходника

```
Returns whether this executor is valid (has a valid ID and is bound to an event collection)
```

<a id="sym-329231"></a>

## UE::Subsonic::USubsonicEventCollectionExecutor::Unregister

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicEventCollectionObjects.h, строка 89 · prototype

```
UE_API void UE::Subsonic::USubsonicEventCollectionExecutor::Unregister()
```

[Разбор связанной реализации](symbols-0330.md#sym-329159)

Комментарий исходника

```
Unregisters the underlying executor implementation, clearing
any state pertaining to the given executor managed by subscribers
and releasing association with the provided collection when created.
```

<a id="sym-329232"></a>

## UE::Subsonic::USubsonicSubsystem::Initialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicSubsystem.h, строка 25 · prototype

```
UE_API void UE::Subsonic::USubsonicSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0330.md#sym-329181)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-329233"></a>

## UE::Subsonic::USubsonicSubsystem::Deinitialize

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicSubsystem.h, строка 26 · prototype

```
UE_API void UE::Subsonic::USubsonicSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0330.md#sym-329182)

<a id="sym-329234"></a>

## UE::Subsonic::USubsonicSubsystem::CreateExecutorBP

Plugins/Experimental/Subsonic/Source/SubsonicEngine/Public/SubsonicSubsystem.h, строка 30 · prototype

```
UE_API USubsonicEventCollectionExecutor * UE::Subsonic::USubsonicSubsystem::CreateExecutorBP(UObject * WorldContextObject,FName Name,const USubsonicEventCollection * Collection)
```

[Разбор связанной реализации](symbols-0330.md#sym-329183)

<a id="sym-329235"></a>

## UE::Subsonic::Test::TestPrivate::CreateCollectionWithEvent

Plugins/Experimental/Subsonic/Source/SubsonicEngineTest/Private/SubsonicEventCollectionObjectsTest.cpp, строка 15 · function

```
USubsonicEventCollection * UE::Subsonic::Test::TestPrivate::CreateCollectionWithEvent(const FGameplayTag EventTag)
```

AST · строки 15–29

```
17 Объявляет — USubsonicEventCollection* Collection = NewObject<USubsonicEventCollection>(GetTransientPackage());
18 Если (!Collection)
20   Возвращает nullptr
23 Если (!Collection->GetMutableDefinition().AddEvent(EventTag))
25   Возвращает nullptr
28 Возвращает Collection
```

<a id="sym-329236"></a>

## UE::Subsonic::Test::TEST_METHOD

Plugins/Experimental/Subsonic/Source/SubsonicEngineTest/Private/SubsonicEventCollectionObjectsTest.cpp, строка 35 · function

```
UE::Subsonic::Test::TEST_METHOD(CreateCollectionWithNoOpEvent)
```

AST · строки 35–44

```
37 Объявляет — USubsonicEventCollection* Collection = TestPrivate::CreateCollectionWithEvent(Core::TAG_SubsonicCore_Event_Play);
38 Вызывает ASSERT_THAT(IsNotNull(Collection))
40 Если (Collection)
42   Вызывает ASSERT_THAT(IsTrue(Collection->GetDefinition().ContainsEvent(Core::TAG_SubsonicCore_Event_Play)))
```

<a id="sym-329237"></a>

## UE::Subsonic::Test::TEST_METHOD

Plugins/Experimental/Subsonic/Source/SubsonicEngineTest/Private/SubsonicEventCollectionObjectsTest.cpp, строка 46 · function

```
UE::Subsonic::Test::TEST_METHOD(CreateExecutorAndFireNoOpEvent)
```

AST · строки 46–68

```
48 Объявляет — USubsonicEventCollection* Collection = TestPrivate::CreateCollectionWithEvent(Core::TAG_SubsonicCore_Event_Play);
49 Вызывает ASSERT_THAT(IsNotNull(Collection))
51 Если (Collection)
53   Объявляет — USubsonicEventCollectionExecutor* Executor = USubsonicEventCollectionExecutor::Create( *GetTransientPackage(), FName("TestExecutor"), *Collection, INDEX_NONE);
55   Вызывает ASSERT_THAT(IsNotNull(Executor))
57   Если (Executor)
59     Вызывает ASSERT_THAT(IsTrue(Executor->IsValid()))
61     Если (Executor->IsValid())
63       Объявляет — const bool bExecuted = Executor->GetExecutor().ExecuteEvent(Core::TAG_SubsonicCore_Event_Play.GetTag().GetTagName());
64       Вызывает ASSERT_THAT(IsTrue(bExecuted))
```

<a id="sym-329238"></a>

## FSurfaceEffectsModule::StartupModule

Plugins/Experimental/SurfaceEffects/Source/SurfaceEffects/Private/SurfaceEffects.cpp, строка 7 · function

```
void FSurfaceEffectsModule::StartupModule()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-329239"></a>

## FSurfaceEffectsModule::ShutdownModule

Plugins/Experimental/SurfaceEffects/Source/SurfaceEffects/Private/SurfaceEffects.cpp, строка 11 · function

```
void FSurfaceEffectsModule::ShutdownModule()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-329240"></a>

## USurfaceEffectsSubsystem::Initialize

Plugins/Experimental/SurfaceEffects/Source/SurfaceEffects/Private/SurfaceEffectsSubsystem.cpp, строка 20 · function

```
void USurfaceEffectsSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 20–30

```
22 Вызывает Super::Initialize(Collection)
24 Объявляет — const USurfaceEffectsSettings* Settings = GetDefault<USurfaceEffectsSettings>();
26 Если (Settings)
28   Записывает в SurfaceEffectsData значение LoadObject<UDataTable>(nullptr, *Settings->SurfaceEffectsDataTable.ToString(), nullptr, LOAD_None, nullptr)
```

<a id="sym-329241"></a>

## USurfaceEffectsSubsystem::IsEnabled

Plugins/Experimental/SurfaceEffects/Source/SurfaceEffects/Private/SurfaceEffectsSubsystem.cpp, строка 32 · function

```
bool USurfaceEffectsSubsystem::IsEnabled()
```

Результат определяет оператор != для левого операнда SurfaceEffectConsoleVariables::bEnabled и правого операнда 0.

AST · строки 32–35

```
34 Возвращает SurfaceEffectConsoleVariables::bEnabled != 0
```

<a id="sym-329242"></a>

## FSurfaceEffectsModule::StartupModule

Plugins/Experimental/SurfaceEffects/Source/SurfaceEffects/Public/SurfaceEffects.h, строка 11 · prototype

```
void FSurfaceEffectsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0330.md#sym-329238)

Комментарий исходника

```
IModuleInterface implementation
```

<a id="sym-329243"></a>

## FSurfaceEffectsModule::ShutdownModule

Plugins/Experimental/SurfaceEffects/Source/SurfaceEffects/Public/SurfaceEffects.h, строка 12 · prototype

```
void FSurfaceEffectsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0330.md#sym-329239)

<a id="sym-329244"></a>

## FSurfaceEffectContextBase::FSurfaceEffectContextBase

Plugins/Experimental/SurfaceEffects/Source/SurfaceEffects/Public/SurfaceEffectsSubsystem.h, строка 18 · function

```
FSurfaceEffectContextBase::FSurfaceEffectContextBase(const EPhysicalSurface PhysicalSurface)
```

AST · строки 18–21

```
19 Инициализирует — : PhysicalSurface(PhysicalSurface)
20 Пустое тело функции.
```

<a id="sym-329245"></a>

## USurfaceEffectRule::GetSurface

Plugins/Experimental/SurfaceEffects/Source/SurfaceEffects/Public/SurfaceEffectsSubsystem.h, строка 54 · function

```
bool USurfaceEffectRule::GetSurface(uint8 & OutSurfaceValue,const FSurfaceEffectContextBase & Context)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 54–57

```
56 Возвращает false
```

<a id="sym-329246"></a>

## USurfaceEffectsSubsystem::Initialize

Plugins/Experimental/SurfaceEffects/Source/SurfaceEffects/Public/SurfaceEffectsSubsystem.h, строка 81 · prototype

```
void USurfaceEffectsSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0330.md#sym-329240)

<a id="sym-329247"></a>

## USurfaceEffectsSubsystem::GetSurface

Plugins/Experimental/SurfaceEffects/Source/SurfaceEffects/Public/SurfaceEffectsSubsystem.h, строка 84 · function

```
TSurfaceEffectResult<TEnum> USurfaceEffectsSubsystem::GetSurface(const FSurfaceEffectContextBase & Context)
```

AST · строки 84–109

```
86 Объявляет — TSurfaceEffectResult<TEnum> Result;
87 Если (IsEnabled() && SurfaceEffectsData)
89   Операция — static_assert(TIsEnum<TEnum>::Value, "Should only call this with enum types");
90   Объявляет — const UEnum* EnumClass = StaticEnum<TEnum>();
91   Если (EnumClass)
93     Объявляет — const FString ContextString(TEXT("USurfaceEffectsSubsystem::GetSurface"));
94     Объявляет — const FSurfaceEffectTableRow* Row = SurfaceEffectsData->FindRow<FSurfaceEffectTableRow>(EnumClass->GetFName(), ContextString);
95     Если (Row && Row->Rule)
97       Объявляет — const UEnum* Enum = StaticEnum<TEnum>();
98       Объявляет — uint8 OutSurfaceIndex;
99       Записывает в Result.bSuccess значение Row->Rule->GetSurface(OutSurfaceIndex, Context)
100       Обновляет Result.bSuccess операцией &= с OutSurfaceIndex < Enum->GetMaxEnumValue()
101       Если (Result.bSuccess)
103         Записывает в Result.OutSurface значение static_cast<TEnum>(OutSurfaceIndex)
108 Возвращает Result
```

<a id="sym-329248"></a>

## USurfaceEffectsSubsystem::IsEnabled

Plugins/Experimental/SurfaceEffects/Source/SurfaceEffects/Public/SurfaceEffectsSubsystem.h, строка 118 · prototype

```
bool USurfaceEffectsSubsystem::IsEnabled()
```

[Разбор связанной реализации](symbols-0330.md#sym-329241)

<a id="sym-329249"></a>

## UTargetDeviceServicesBPFunctionLibrary::UTargetDeviceServicesBPFunctionLibrary

Plugins/Experimental/TargetDeviceServicesScripting/Source/TargetDeviceServicesScripting/Private/TargetDeviceServicesBPFunctionLibrary.cpp, строка 10 · function

```
UTargetDeviceServicesBPFunctionLibrary::UTargetDeviceServicesBPFunctionLibrary(const FObjectInitializer & ObjectInitializer)
```

AST · строки 10–13

```
11 Инициализирует — : Super(ObjectInitializer)
12 Пустое тело функции.
```

<a id="sym-329250"></a>

## UTargetDeviceServicesBPFunctionLibrary::GetDeviceSnapshots

Plugins/Experimental/TargetDeviceServicesScripting/Source/TargetDeviceServicesScripting/Private/TargetDeviceServicesBPFunctionLibrary.cpp, строка 15 · function

```
TMap<FString,FDeviceSnapshots> UTargetDeviceServicesBPFunctionLibrary::GetDeviceSnapshots()
```

AST · строки 15–76

```
17 Объявляет — ITargetDeviceServicesModule& TargetDeviceServicesModule = FModuleManager::GetModuleChecked<ITargetDeviceServicesModule>("TargetDeviceServices");
18 Объявляет — TSharedRef<ITargetDeviceProxyManager> DeviceProxyManager = TargetDeviceServicesModule.GetDeviceProxyManager();
19 Объявляет — TSharedRef<ITargetDeviceServiceManager> DeviceServiceManager = TargetDeviceServicesModule.GetDeviceServiceManager();
21 Объявляет — TArray<ITargetDeviceServicePtr> DeviceServices;
22 Объявляет — const int32 DeviceServicesCount = DeviceServiceManager->GetServices(DeviceServices);
24 Объявляет — TMap<FString, FDeviceSnapshots> Snapshots;
25 Цикл — for (int32 CurrentDeviceServiceIndex = 0; CurrentDeviceServiceIndex < DeviceServicesCount; ++CurrentDeviceServiceIndex)
27   Объявляет — const ITargetDeviceServicePtr& DeviceService = DeviceServices[CurrentDeviceServiceIndex];
29   Если (DeviceService.IsValid())
32     Объявляет — ITargetDevicePtr DefaultDevice = DeviceService->GetDevice(NAME_None);
34     Если (DefaultDevice.IsValid())
36       Объявляет — const FString DefaultDeviceType = TargetDeviceTypes::ToString(DefaultDevice->GetDeviceType());
37       Объявляет — FString DefaultDeviceId = DefaultDevice->GetId().ToString();
38       Объявляет — TSharedPtr<ITargetDeviceProxy> DefaultDeviceProxy = DeviceProxyManager->FindProxyDeviceForTargetDevice(DefaultDeviceId);
41       Объявляет — FDeviceSnapshot DeviceSnapshot{ // Fills the Name field DeviceService->GetDeviceName(), // Fills the HostName field DefaultDeviceProxy.IsValid() ? DefaultDeviceProxy->GetHostName() : DefaultDevice->GetName(), // Fills the DeviceType field DefaultDeviceType, // fills the ModelId field DefaultDevice->GetModelId(), // fills the DeviceConnectionType; DefaultDeviceProxy.IsValid() ? DefaultDeviceProxy->GetConnectionType() : TEXT(""), // fills the DeviceId field MoveTemp(DefaultDeviceId), // fills the OperatingSystem field DeviceService->GetDevicePlatformDisplayName(), // fills the IsConnected field DefaultDevice->IsConnected() };
60       Объявляет — FDeviceSnapshots* DeviceSnapshotsOfCurrentDeviceTypePtr = Snapshots.Find(DefaultDeviceType);
61       Если (nullptr == DeviceSnapshotsOfCurrentDeviceTypePtr)
64         Объявляет — TArray<FDeviceSnapshot> Entries{MoveTemp(DeviceSnapshot)};
65         Вызывает Snapshots.Emplace(DefaultDeviceType, FDeviceSnapshots{MoveTemp(Entries)})
67       Иначе
69         Вызывает DeviceSnapshotsOfCurrentDeviceTypePtr->Entries.Emplace(MoveTemp(DeviceSnapshot))
75 Возвращает MoveTemp(Snapshots)
```

<a id="sym-329251"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/TargetDeviceServicesScripting/Source/TargetDeviceServicesScripting/Private/TargetDeviceServicesScriptingModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,TargetDeviceServicesScripting)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-329252"></a>

## UTargetDeviceServicesBPFunctionLibrary::GetDeviceSnapshots

Plugins/Experimental/TargetDeviceServicesScripting/Source/TargetDeviceServicesScripting/Public/TargetDeviceServicesBPFunctionLibrary.h, строка 86 · prototype

```
TMap<FString,FDeviceSnapshots> UTargetDeviceServicesBPFunctionLibrary::GetDeviceSnapshots()
```

[Разбор связанной реализации](symbols-0330.md#sym-329250)

Комментарий исходника

```
Fetches snapshots of devices that are available in the network.

@return A dictionary of devices' informational snapshots that are grouped by device type (device type string is used as a key).
```

<a id="sym-329253"></a>

## UTechAudioToolsFloatMapping::GetRange

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/TechAudioToolsFloatMapping.cpp, строка 7 · function

```
FFloatInterval UTechAudioToolsFloatMapping::GetRange(const ETechAudioToolsMappingEndpoint Endpoint) const
```

AST · строки 7–42

```
9 Выбор ветви — switch (MappingType)
11   Ветка ETechAudioToolsFloatMappingType::Default
12     Возвращает Range
14   Ветка ETechAudioToolsFloatMappingType::MapRange
15     Возвращает Endpoint == ETechAudioToolsMappingEndpoint::Display ? DisplayRange : SourceRange
17   Ветка ETechAudioToolsFloatMappingType::Volume
19     Объявляет — const FFloatInterval VolumeDisplayRange = DisplayVolumeUnits == ETechAudioToolsVolumeUnit::Decibels ? DisplayRange_Decibels : DisplayRange_LinearGain;
20     Если (Endpoint == ETechAudioToolsMappingEndpoint::Display || SourceVolumeUnits == DisplayVolumeUnits)
22       Возвращает VolumeDisplayRange
25     Возвращает TechAudioTools::ConvertRange<ETechAudioToolsVolumeUnit>(DisplayVolumeUnits, SourceVolumeUnits, VolumeDisplayRange)
28   Ветка ETechAudioToolsFloatMappingType::Pitch
30     Объявляет — const FFloatInterval PitchDisplayRange = DisplayPitchUnits == ETechAudioToolsPitchUnit::Semitones ? DisplayRange_Semitones : DisplayRange_FrequencyMultiplier;
31     Если (Endpoint == ETechAudioToolsMappingEndpoint::Display || SourcePitchUnits == DisplayPitchUnits)
33       Возвращает PitchDisplayRange
36     Возвращает TechAudioTools::ConvertRange<ETechAudioToolsPitchUnit>(DisplayPitchUnits, SourcePitchUnits, PitchDisplayRange)
40 Вызывает ensureMsgf(false, TEXT("Unhandled MappingType"))
41 Возвращает FFloatInterval(0.f, 1.f)
```

<a id="sym-329254"></a>

## UTechAudioToolsFloatMapping::GetUnits

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/TechAudioToolsFloatMapping.cpp, строка 44 · function

```
ETechAudioToolsFloatUnit UTechAudioToolsFloatMapping::GetUnits(const ETechAudioToolsMappingEndpoint Endpoint) const
```

AST · строки 44–69

```
46 Объявляет — using namespace TechAudioTools;
48 Выбор ветви — switch (MappingType)
50   Ветка ETechAudioToolsFloatMappingType::Default
51   Ветка ETechAudioToolsFloatMappingType::MapRange
52     Возвращает DisplayUnits
54   Ветка ETechAudioToolsFloatMappingType::Volume
56     Объявляет — const bool bShowDecibels = Endpoint == ETechAudioToolsMappingEndpoint::Display ? DisplayVolumeUnits == ETechAudioToolsVolumeUnit::Decibels : SourceVolumeUnits == ETechAudioToolsVolumeUnit::Decibels;
57     Возвращает bShowDecibels ? ETechAudioToolsFloatUnit::Decibels : ETechAudioToolsFloatUnit::Multiplier
60   Ветка ETechAudioToolsFloatMappingType::Pitch
62     Объявляет — const bool bShowSemitones = Endpoint == ETechAudioToolsMappingEndpoint::Display ? DisplayPitchUnits == ETechAudioToolsPitchUnit::Semitones : SourcePitchUnits == ETechAudioToolsPitchUnit::Semitones;
63     Возвращает bShowSemitones ? ETechAudioToolsFloatUnit::Semitones : ETechAudioToolsFloatUnit::Multiplier
67 Вызывает ensureMsgf(false, TEXT("Unhandled MappingType"))
68 Возвращает ETechAudioToolsFloatUnit::None
```

<a id="sym-329255"></a>

## UTechAudioToolsFloatMapping::SourceToDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/TechAudioToolsFloatMapping.cpp, строка 71 · function

```
float UTechAudioToolsFloatMapping::SourceToDisplay(const float InSource) const
```

AST · строки 71–93

```
73 Выбор ветви — switch (MappingType)
75   Ветка ETechAudioToolsFloatMappingType::Default
76     Возвращает InSource
78   Ветка ETechAudioToolsFloatMappingType::MapRange
80     Объявляет — const float Normalized = FMath::GetRangePct(GetSourceMin(), GetSourceMax(), InSource);
81     Возвращает FMath::Lerp(GetDisplayMin(), GetDisplayMax(), Normalized)
84   Ветка ETechAudioToolsFloatMappingType::Volume
85     Возвращает TechAudioTools::ConvertUnit(SourceVolumeUnits, DisplayVolumeUnits, InSource)
87   Ветка ETechAudioToolsFloatMappingType::Pitch
88     Возвращает TechAudioTools::ConvertUnit(SourcePitchUnits, DisplayPitchUnits, InSource)
91 Вызывает ensureMsgf(false, TEXT("Unhandled MappingType"))
92 Возвращает InSource
```

<a id="sym-329256"></a>

## UTechAudioToolsFloatMapping::DisplayToSource

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/TechAudioToolsFloatMapping.cpp, строка 95 · function

```
float UTechAudioToolsFloatMapping::DisplayToSource(const float InDisplay) const
```

AST · строки 95–117

```
97 Выбор ветви — switch (MappingType)
99   Ветка ETechAudioToolsFloatMappingType::Default
100     Возвращает InDisplay
102   Ветка ETechAudioToolsFloatMappingType::MapRange
104     Объявляет — const float Normalized = FMath::GetRangePct(GetDisplayMin(), GetDisplayMax(), InDisplay);
105     Возвращает FMath::Lerp(GetSourceMin(), GetSourceMax(), Normalized)
108   Ветка ETechAudioToolsFloatMappingType::Volume
109     Возвращает TechAudioTools::ConvertUnit(DisplayVolumeUnits, SourceVolumeUnits, InDisplay)
111   Ветка ETechAudioToolsFloatMappingType::Pitch
112     Возвращает TechAudioTools::ConvertUnit(DisplayPitchUnits, SourcePitchUnits, InDisplay)
115 Вызывает ensureMsgf(false, TEXT("Unhandled MappingType"))
116 Возвращает InDisplay
```

<a id="sym-329257"></a>

## UTechAudioToolsFloatMapping::SourceToNormalized

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/TechAudioToolsFloatMapping.cpp, строка 119 · function

```
float UTechAudioToolsFloatMapping::SourceToNormalized(const float InSource) const
```

AST · строки 119–122

```
121 Возвращает FMath::GetRangePct(GetSourceMin(), GetSourceMax(), InSource)
```

<a id="sym-329258"></a>

## UTechAudioToolsFloatMapping::NormalizedToSource

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/TechAudioToolsFloatMapping.cpp, строка 124 · function

```
float UTechAudioToolsFloatMapping::NormalizedToSource(const float InNormalized) const
```

AST · строки 124–127

```
126 Возвращает FMath::Lerp(GetSourceMin(), GetSourceMax(), InNormalized)
```

<a id="sym-329259"></a>

## UTechAudioToolsFloatMapping::DisplayToNormalized

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/TechAudioToolsFloatMapping.cpp, строка 129 · function

```
float UTechAudioToolsFloatMapping::DisplayToNormalized(const float InDisplay) const
```

AST · строки 129–132

```
131 Возвращает FMath::GetRangePct(GetDisplayMin(), GetDisplayMax(), InDisplay)
```

<a id="sym-329260"></a>

## UTechAudioToolsFloatMapping::NormalizedToDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/TechAudioToolsFloatMapping.cpp, строка 134 · function

```
float UTechAudioToolsFloatMapping::NormalizedToDisplay(const float InNormalized) const
```

AST · строки 134–137

```
136 Возвращает FMath::Lerp(GetDisplayMin(), GetDisplayMax(), InNormalized)
```

<a id="sym-329261"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/TechAudioToolsLog.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogTechAudioTools)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-329262"></a>

## UAudioComponentViewModel::SetAudioComponent

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/Viewmodels/AudioComponentViewModel.cpp, строка 7 · function

```
void UAudioComponentViewModel::SetAudioComponent(UAudioComponent * InAudioComponent)
```

AST · строки 7–32

```
9 Если (AudioComponent == InAudioComponent)
11   Завершает вызов без значения
14 Вызывает UnbindDelegates()
15 Записывает в AudioComponent значение InAudioComponent
17 Если (InAudioComponent)
19   Вызывает SetPlayState(InAudioComponent->GetPlayState())
20   Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsVirtualized, InAudioComponent->IsVirtualized())
21   Вызывает BindDelegates()
23 Иначе
25   Вызывает UE_MVVM_SET_PROPERTY_VALUE(PlayState, EAudioComponentPlayState::Stopped)
26   Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsPlaying, false)
27   Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsStopped, true)
28   Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsFadingIn, false)
29   Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsFadingOut, false)
30   Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsVirtualized, false)
```

<a id="sym-329263"></a>

## UAudioComponentViewModel::BeginDestroy

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/Viewmodels/AudioComponentViewModel.cpp, строка 34 · function

```
void UAudioComponentViewModel::BeginDestroy()
```

AST · строки 34–38

```
36 Вызывает Super::BeginDestroy()
37 Вызывает UnbindDelegates()
```

<a id="sym-329264"></a>

## UAudioComponentViewModel::BindDelegates

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/Viewmodels/AudioComponentViewModel.cpp, строка 40 · function

```
void UAudioComponentViewModel::BindDelegates()
```

AST · строки 40–48

```
42 Если (AudioComponent.IsValid())
44   Вызывает AudioComponent->OnAudioPlayStateChanged.AddUniqueDynamic(this, &ThisClass::SetPlayState)
45   Вызывает AudioComponent->OnAudioFinished.AddUniqueDynamic(this, &ThisClass::OnAudioFinished)
46   Вызывает AudioComponent->OnAudioVirtualizationChanged.AddUniqueDynamic(this, &ThisClass::OnVirtualizationChanged)
```

<a id="sym-329265"></a>

## UAudioComponentViewModel::UnbindDelegates

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/Viewmodels/AudioComponentViewModel.cpp, строка 50 · function

```
void UAudioComponentViewModel::UnbindDelegates()
```

AST · строки 50–58

```
52 Если (AudioComponent.IsValid())
54   Вызывает AudioComponent->OnAudioPlayStateChanged.RemoveDynamic(this, &ThisClass::SetPlayState)
55   Вызывает AudioComponent->OnAudioFinished.RemoveDynamic(this, &ThisClass::OnAudioFinished)
56   Вызывает AudioComponent->OnAudioVirtualizationChanged.RemoveDynamic(this, &ThisClass::OnVirtualizationChanged)
```

<a id="sym-329266"></a>

## UAudioComponentViewModel::OnAudioFinished

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/Viewmodels/AudioComponentViewModel.cpp, строка 60 · function

```
void UAudioComponentViewModel::OnAudioFinished()
```

AST · строки 60–70

```
62 Если (AudioComponent.IsValid() && AudioComponent->bAutoDestroy != 0)
64   Вызывает SetAudioComponent(nullptr)
66 Иначе
68   Вызывает SetPlayState(EAudioComponentPlayState::Stopped)
```

<a id="sym-329267"></a>

## UAudioComponentViewModel::OnVirtualizationChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/Viewmodels/AudioComponentViewModel.cpp, строка 72 · function

```
void UAudioComponentViewModel::OnVirtualizationChanged(const bool bInIsVirtualized)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами bIsVirtualized, bInIsVirtualized. Сам вызов записан как отдельная инструкция.

AST · строки 72–75

```
74 Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsVirtualized, bInIsVirtualized)
```

<a id="sym-329268"></a>

## UAudioComponentViewModel::SetPlayState

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Private/Viewmodels/AudioComponentViewModel.cpp, строка 77 · function

```
void UAudioComponentViewModel::SetPlayState(const EAudioComponentPlayState NewPlayState)
```

AST · строки 77–86

```
79 Если (UE_MVVM_SET_PROPERTY_VALUE(PlayState, NewPlayState))
81   Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsPlaying, NewPlayState == EAudioComponentPlayState::Playing)
82   Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsStopped, NewPlayState == EAudioComponentPlayState::Stopped)
83   Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsFadingIn, NewPlayState == EAudioComponentPlayState::FadingIn)
84   Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsFadingOut, NewPlayState == EAudioComponentPlayState::FadingOut)
```

<a id="sym-329269"></a>

## TechAudioTools::ConvertUnit

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 13 · function

```
float TechAudioTools::ConvertUnit(const ETechAudioToolsVolumeUnit FromUnits,const ETechAudioToolsVolumeUnit ToUnits,const float Value)
```

AST · строки 13–21

```
15 Если (FromUnits == ToUnits)
17   Возвращает Value
20 Возвращает ToUnits == ETechAudioToolsVolumeUnit::Decibels ? Audio::ConvertToDecibels(Value) : Audio::ConvertToLinear(Value)
```

<a id="sym-329270"></a>

## TechAudioTools::ConvertUnit

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 24 · function

```
float TechAudioTools::ConvertUnit(const ETechAudioToolsPitchUnit FromUnits,const ETechAudioToolsPitchUnit ToUnits,const float Value)
```

AST · строки 24–32

```
26 Если (FromUnits == ToUnits)
28   Возвращает Value
31 Возвращает ToUnits == ETechAudioToolsPitchUnit::Semitones ? Audio::GetSemitones(Value) : Audio::GetFrequencyMultiplier(Value)
```

<a id="sym-329271"></a>

## TechAudioTools::ConvertRange

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 35 · function

```
FFloatInterval TechAudioTools::ConvertRange(UnitT FromUnits,UnitT ToUnits,FFloatInterval InputRange)
```

AST · строки 35–51

```
37 Если (FromUnits == ToUnits)
39   Возвращает InputRange
42 Объявляет — float RangeMin = ConvertUnit(FromUnits, ToUnits, InputRange.Min);
43 Объявляет — float RangeMax = ConvertUnit(FromUnits, ToUnits, InputRange.Max);
45 Если (RangeMin > RangeMax)
47   Вызывает Swap(RangeMin, RangeMax)
50 Возвращает FFloatInterval(RangeMin, RangeMax)
```

<a id="sym-329272"></a>

## UTechAudioToolsFloatMapping::GetUnits

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 127 · prototype

```
ETechAudioToolsFloatUnit UTechAudioToolsFloatMapping::GetUnits(ETechAudioToolsMappingEndpoint Endpoint) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329254)

Комментарий исходника

```
Returns the units used by the Source or Display endpoints.
```

<a id="sym-329273"></a>

## UTechAudioToolsFloatMapping::GetSourceMin

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 131 · function

```
float UTechAudioToolsFloatMapping::GetSourceMin() const
```

AST · строки 131–131

```
131 Возвращает GetRange(ETechAudioToolsMappingEndpoint::Source).Min
```

<a id="sym-329274"></a>

## UTechAudioToolsFloatMapping::GetSourceMax

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 135 · function

```
float UTechAudioToolsFloatMapping::GetSourceMax() const
```

AST · строки 135–135

```
135 Возвращает GetRange(ETechAudioToolsMappingEndpoint::Source).Max
```

<a id="sym-329275"></a>

## UTechAudioToolsFloatMapping::GetDisplayMin

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 139 · function

```
float UTechAudioToolsFloatMapping::GetDisplayMin() const
```

AST · строки 139–139

```
139 Возвращает GetRange(ETechAudioToolsMappingEndpoint::Display).Min
```

<a id="sym-329276"></a>

## UTechAudioToolsFloatMapping::GetDisplayMax

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 143 · function

```
float UTechAudioToolsFloatMapping::GetDisplayMax() const
```

AST · строки 143–143

```
143 Возвращает GetRange(ETechAudioToolsMappingEndpoint::Display).Max
```

<a id="sym-329277"></a>

## UTechAudioToolsFloatMapping::SourceToDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 145 · prototype

```
float UTechAudioToolsFloatMapping::SourceToDisplay(float InSource) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329255)

<a id="sym-329278"></a>

## UTechAudioToolsFloatMapping::DisplayToSource

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 146 · prototype

```
float UTechAudioToolsFloatMapping::DisplayToSource(float InDisplay) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329256)

<a id="sym-329279"></a>

## UTechAudioToolsFloatMapping::NormalizedToSource

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 148 · prototype

```
float UTechAudioToolsFloatMapping::NormalizedToSource(float InNormalized) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329258)

<a id="sym-329280"></a>

## UTechAudioToolsFloatMapping::SourceToNormalized

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 149 · prototype

```
float UTechAudioToolsFloatMapping::SourceToNormalized(float InSource) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329257)

<a id="sym-329281"></a>

## UTechAudioToolsFloatMapping::NormalizedToDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 151 · prototype

```
float UTechAudioToolsFloatMapping::NormalizedToDisplay(float InNormalized) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329260)

<a id="sym-329282"></a>

## UTechAudioToolsFloatMapping::DisplayToNormalized

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 152 · prototype

```
float UTechAudioToolsFloatMapping::DisplayToNormalized(float InDisplay) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329259)

<a id="sym-329283"></a>

## UTechAudioToolsFloatMapping::GetRange

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsFloatMapping.h, строка 155 · prototype

```
FFloatInterval UTechAudioToolsFloatMapping::GetRange(const ETechAudioToolsMappingEndpoint Endpoint) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329253)

<a id="sym-329284"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/TechAudioToolsLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTechAudioTools,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-329285"></a>

## UAudioComponentViewModel::SetAudioComponent

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/Viewmodels/AudioComponentViewModel.h, строка 50 · prototype

```
void UAudioComponentViewModel::SetAudioComponent(UAudioComponent * InAudioComponent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329262)

Комментарий исходника

```
Sets the audio component this viewmodel should bind to.
```

<a id="sym-329286"></a>

## UAudioComponentViewModel::GetPlayState

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/Viewmodels/AudioComponentViewModel.h, строка 52 · function

```
EAudioComponentPlayState UAudioComponentViewModel::GetPlayState() const
```

AST · строки 52–52

```
52 Возвращает PlayState
```

<a id="sym-329287"></a>

## UAudioComponentViewModel::IsPlaying

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/Viewmodels/AudioComponentViewModel.h, строка 53 · function

```
bool UAudioComponentViewModel::IsPlaying() const
```

AST · строки 53–53

```
53 Возвращает bIsPlaying
```

<a id="sym-329288"></a>

## UAudioComponentViewModel::IsStopped

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/Viewmodels/AudioComponentViewModel.h, строка 54 · function

```
bool UAudioComponentViewModel::IsStopped() const
```

AST · строки 54–54

```
54 Возвращает bIsStopped
```

<a id="sym-329289"></a>

## UAudioComponentViewModel::IsFadingIn

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/Viewmodels/AudioComponentViewModel.h, строка 55 · function

```
bool UAudioComponentViewModel::IsFadingIn() const
```

AST · строки 55–55

```
55 Возвращает bIsFadingIn
```

<a id="sym-329290"></a>

## UAudioComponentViewModel::IsFadingOut

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/Viewmodels/AudioComponentViewModel.h, строка 56 · function

```
bool UAudioComponentViewModel::IsFadingOut() const
```

AST · строки 56–56

```
56 Возвращает bIsFadingOut
```

<a id="sym-329291"></a>

## UAudioComponentViewModel::IsVirtualized

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/Viewmodels/AudioComponentViewModel.h, строка 57 · function

```
bool UAudioComponentViewModel::IsVirtualized() const
```

AST · строки 57–57

```
57 Возвращает bIsVirtualized
```

<a id="sym-329292"></a>

## UAudioComponentViewModel::BeginDestroy

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/Viewmodels/AudioComponentViewModel.h, строка 59 · prototype

```
void UAudioComponentViewModel::BeginDestroy()
```

[Разбор связанной реализации](symbols-0330.md#sym-329263)

<a id="sym-329293"></a>

## UAudioComponentViewModel::BindDelegates

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/Viewmodels/AudioComponentViewModel.h, строка 62 · prototype

```
void UAudioComponentViewModel::BindDelegates()
```

[Разбор связанной реализации](symbols-0330.md#sym-329264)

<a id="sym-329294"></a>

## UAudioComponentViewModel::UnbindDelegates

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/Viewmodels/AudioComponentViewModel.h, строка 63 · prototype

```
void UAudioComponentViewModel::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0330.md#sym-329265)

<a id="sym-329295"></a>

## UAudioComponentViewModel::OnAudioFinished

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/Viewmodels/AudioComponentViewModel.h, строка 66 · prototype

```
void UAudioComponentViewModel::OnAudioFinished()
```

[Разбор связанной реализации](symbols-0330.md#sym-329266)

<a id="sym-329296"></a>

## UAudioComponentViewModel::OnVirtualizationChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/Viewmodels/AudioComponentViewModel.h, строка 69 · prototype

```
void UAudioComponentViewModel::OnVirtualizationChanged(bool bInIsVirtualized)
```

[Разбор связанной реализации](symbols-0330.md#sym-329267)

<a id="sym-329297"></a>

## UAudioComponentViewModel::SetPlayState

Plugins/Experimental/TechAudioTools/Source/TechAudioTools/Public/Viewmodels/AudioComponentViewModel.h, строка 73 · prototype

```
void UAudioComponentViewModel::SetPlayState(EAudioComponentPlayState NewPlayState)
```

[Разбор связанной реализации](symbols-0330.md#sym-329268)

<a id="sym-329298"></a>

## UMetaSoundLiteralViewModel_Boolean::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 9 · function

```
void UMetaSoundLiteralViewModel_Boolean::PostInitProperties()
```

AST · строки 9–13

```
11 Вызывает Super::PostInitProperties()
12 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-329299"></a>

## UMetaSoundLiteralViewModel_Boolean::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 15 · function

```
void UMetaSoundLiteralViewModel_Boolean::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 15–23

```
17 Если (UE_MVVM_SET_PROPERTY_VALUE(Literal, InLiteral))
19   Записывает в Literal значение InLiteral
20   Вызывает InLiteral.TryGet(SourceValue)
21   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
```

<a id="sym-329300"></a>

## UMetaSoundLiteralViewModel_Boolean::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 25 · function

```
void UMetaSoundLiteralViewModel_Boolean::SetSourceValue(const bool InSourceValue)
```

AST · строки 25–32

```
27 Если (UE_MVVM_SET_PROPERTY_VALUE(SourceValue, InSourceValue))
29   Вызывает Literal.Set(InSourceValue)
30   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
```

<a id="sym-329301"></a>

## UMetaSoundLiteralViewModel_Boolean::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 35 · function

```
void UMetaSoundLiteralViewModel_Boolean::PostEditUndo()
```

AST · строки 35–39

```
37 Вызывает Super::PostEditUndo()
38 Вызывает SetSourceValue(SourceValue)
```

<a id="sym-329302"></a>

## UMetaSoundLiteralViewModel_BooleanArray::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 42 · function

```
void UMetaSoundLiteralViewModel_BooleanArray::PostInitProperties()
```

AST · строки 42–46

```
44 Вызывает Super::PostInitProperties()
45 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-329303"></a>

## UMetaSoundLiteralViewModel_BooleanArray::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 48 · function

```
void UMetaSoundLiteralViewModel_BooleanArray::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 48–56

```
50 Если (UE_MVVM_SET_PROPERTY_VALUE(Literal, InLiteral))
52   Записывает в Literal значение InLiteral
53   Вызывает InLiteral.TryGet(SourceValue)
54   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
```

<a id="sym-329304"></a>

## UMetaSoundLiteralViewModel_BooleanArray::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 58 · function

```
void UMetaSoundLiteralViewModel_BooleanArray::SetSourceValue(const TArray<bool> & InSourceValue)
```

AST · строки 58–65

```
60 Если (UE_MVVM_SET_PROPERTY_VALUE(SourceValue, InSourceValue))
62   Вызывает Literal.Set(InSourceValue)
63   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
```

<a id="sym-329305"></a>

## UMetaSoundLiteralViewModel_BooleanArray::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 68 · function

```
void UMetaSoundLiteralViewModel_BooleanArray::PostEditUndo()
```

AST · строки 68–72

```
70 Вызывает Super::PostEditUndo()
71 Вызывает SetSourceValue(SourceValue)
```

<a id="sym-329306"></a>

## UMetaSoundLiteralViewModel_Integer::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 75 · function

```
void UMetaSoundLiteralViewModel_Integer::PostInitProperties()
```

AST · строки 75–79

```
77 Вызывает Super::PostInitProperties()
78 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-329307"></a>

## UMetaSoundLiteralViewModel_Integer::GetStepSize

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 81 · function

```
float UMetaSoundLiteralViewModel_Integer::GetStepSize() const
```

AST · строки 81–113

```
83 Если (!Range.HasLowerBound() || !Range.HasUpperBound())
85   Возвращает 1.f
88 Если (!Range.GetLowerBound().IsClosed() || !Range.GetUpperBound().IsClosed())
90   Возвращает 1.f
93 Объявляет — int32 RangeMin = Range.GetLowerBoundValue();
94 Объявляет — int32 RangeMax = Range.GetUpperBoundValue();
96 Если (Range.GetLowerBound().IsExclusive())
98   Обновляет RangeMin операцией += с 1
100 Если (Range.GetUpperBound().IsExclusive())
102   Обновляет RangeMax операцией -= с 1
105 Объявляет — const int32 Span = RangeMax - RangeMin;
106 Если (Span <= 0)
108   Возвращает 1.f
111 Объявляет — const float Step = 1.f / Span;
112 Возвращает FMath::Clamp(Step, 0.f, 1.f)
```

<a id="sym-329308"></a>

## UMetaSoundLiteralViewModel_Integer::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 115 · function

```
void UMetaSoundLiteralViewModel_Integer::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 115–145

```
117 Объявляет — const bool bInitializing = Literal.GetType() == EMetasoundFrontendLiteralType::None;
119 Если (!bIsUpdating)
121   Записывает в bIsUpdating значение true
122   Записывает в Literal значение InLiteral
123   Вызывает InLiteral.TryGet(SourceValue)
125   Если (!Range.HasLowerBound() || !Range.HasUpperBound())
127     Записывает в NormalizedValue значение SourceValue
129   Иначе
131     Объявляет — const float RangeMin = Range.GetLowerBoundValue();
132     Объявляет — const float RangeMax = Range.GetUpperBoundValue();
133     Записывает в NormalizedValue значение FMath::GetRangePct(RangeMin, RangeMax, SourceValue)
137   Если (!bInitializing)
139     Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
141   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
142   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(NormalizedValue)
143   Записывает в bIsUpdating значение false
```

<a id="sym-329309"></a>

## UMetaSoundLiteralViewModel_Integer::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 147 · function

```
void UMetaSoundLiteralViewModel_Integer::SetSourceValue(const int32 InSourceValue)
```

AST · строки 147–171

```
149 Если (!bIsUpdating)
151   Записывает в bIsUpdating значение true
152   Записывает в SourceValue значение InSourceValue
153   Вызывает Literal.Set(SourceValue)
155   Если (!Range.HasLowerBound() || !Range.HasUpperBound())
157     Записывает в NormalizedValue значение SourceValue
159   Иначе
161     Объявляет — const float RangeMin = Range.GetLowerBoundValue();
162     Объявляет — const float RangeMax = Range.GetUpperBoundValue();
163     Записывает в NormalizedValue значение FMath::GetRangePct(RangeMin, RangeMax, SourceValue)
166   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
167   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
168   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(NormalizedValue)
169   Записывает в bIsUpdating значение false
```

<a id="sym-329310"></a>

## UMetaSoundLiteralViewModel_Integer::SetNormalizedValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 173 · function

```
void UMetaSoundLiteralViewModel_Integer::SetNormalizedValue(const float InNormalizedValue)
```

AST · строки 173–208

```
175 Если (!bIsUpdating)
177   Записывает в bIsUpdating значение true
178   Записывает в NormalizedValue значение InNormalizedValue
180   Объявляет — int32 RangeMin = 0;
181   Объявляет — int32 RangeMax = 1;
182   Если (Range.HasLowerBound() && Range.HasUpperBound())
184     Записывает в RangeMin значение Range.GetLowerBoundValue()
185     Записывает в RangeMax значение Range.GetUpperBoundValue()
187     Если (Range.GetLowerBound().IsExclusive())
189       Обновляет RangeMin операцией += с 1
191     Если (Range.GetUpperBound().IsExclusive())
193       Обновляет RangeMax операцией -= с 1
197   Объявляет — const FVector2D NormalizedRange(0, 1);
198   Объявляет — const float UnmappedFloat = FMath::GetMappedRangeValueUnclamped(NormalizedRange, FVector2D(RangeMin, RangeMax), NormalizedValue);
199   Записывает в SourceValue значение FMath::RoundToInt(UnmappedFloat)
201   Вызывает Literal.Set(SourceValue)
203   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
204   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
205   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(NormalizedValue)
206   Записывает в bIsUpdating значение false
```

<a id="sym-329311"></a>

## UMetaSoundLiteralViewModel_Integer::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 211 · function

```
void UMetaSoundLiteralViewModel_Integer::PostEditUndo()
```

AST · строки 211–215

```
213 Вызывает Super::PostEditUndo()
214 Вызывает SetSourceValue(SourceValue)
```

<a id="sym-329312"></a>

## UMetaSoundLiteralViewModel_IntegerArray::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 218 · function

```
void UMetaSoundLiteralViewModel_IntegerArray::PostInitProperties()
```

AST · строки 218–222

```
220 Вызывает Super::PostInitProperties()
221 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-329313"></a>

## UMetaSoundLiteralViewModel_IntegerArray::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 224 · function

```
void UMetaSoundLiteralViewModel_IntegerArray::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 224–232

```
226 Если (UE_MVVM_SET_PROPERTY_VALUE(Literal, InLiteral))
228   Записывает в Literal значение InLiteral
229   Вызывает InLiteral.TryGet(SourceValue)
230   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
```

<a id="sym-329314"></a>

## UMetaSoundLiteralViewModel_IntegerArray::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 234 · function

```
void UMetaSoundLiteralViewModel_IntegerArray::SetSourceValue(const TArray<int32> & InSourceValue)
```

AST · строки 234–241

```
236 Если (UE_MVVM_SET_PROPERTY_VALUE(SourceValue, InSourceValue))
238   Вызывает Literal.Set(InSourceValue)
239   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
```

<a id="sym-329315"></a>

## UMetaSoundLiteralViewModel_IntegerArray::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 244 · function

```
void UMetaSoundLiteralViewModel_IntegerArray::PostEditUndo()
```

AST · строки 244–248

```
246 Вызывает Super::PostEditUndo()
247 Вызывает SetSourceValue(SourceValue)
```

<a id="sym-329316"></a>

## UMetaSoundLiteralViewModel_Float::GetSourceRangeMin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 251 · function

```
float UMetaSoundLiteralViewModel_Float::GetSourceRangeMin() const
```

AST · строки 251–254

```
253 Возвращает RangeValues ? RangeValues->GetSourceMin() : 0.f
```

<a id="sym-329317"></a>

## UMetaSoundLiteralViewModel_Float::GetSourceRangeMax

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 256 · function

```
float UMetaSoundLiteralViewModel_Float::GetSourceRangeMax() const
```

AST · строки 256–259

```
258 Возвращает RangeValues ? RangeValues->GetSourceMax() : 0.f
```

<a id="sym-329318"></a>

## UMetaSoundLiteralViewModel_Float::GetSourceUnits

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 261 · function

```
ETechAudioToolsFloatUnit UMetaSoundLiteralViewModel_Float::GetSourceUnits() const
```

AST · строки 261–264

```
263 Возвращает RangeValues ? RangeValues->GetUnits(ETechAudioToolsMappingEndpoint::Source) : ETechAudioToolsFloatUnit::None
```

<a id="sym-329319"></a>

## UMetaSoundLiteralViewModel_Float::GetDisplayRangeMin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 266 · function

```
float UMetaSoundLiteralViewModel_Float::GetDisplayRangeMin() const
```

AST · строки 266–269

```
268 Возвращает RangeValues ? RangeValues->GetDisplayMin() : 0.f
```

<a id="sym-329320"></a>

## UMetaSoundLiteralViewModel_Float::GetDisplayRangeMax

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 271 · function

```
float UMetaSoundLiteralViewModel_Float::GetDisplayRangeMax() const
```

AST · строки 271–274

```
273 Возвращает RangeValues ? RangeValues->GetDisplayMax() : 0.f
```

<a id="sym-329321"></a>

## UMetaSoundLiteralViewModel_Float::GetDisplayUnits

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 276 · function

```
ETechAudioToolsFloatUnit UMetaSoundLiteralViewModel_Float::GetDisplayUnits() const
```

AST · строки 276–279

```
278 Возвращает RangeValues ? RangeValues->GetUnits(ETechAudioToolsMappingEndpoint::Display) : ETechAudioToolsFloatUnit::None
```

<a id="sym-329322"></a>

## UMetaSoundLiteralViewModel_Float::UMetaSoundLiteralViewModel_Float

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 281 · function

```
UMetaSoundLiteralViewModel_Float::UMetaSoundLiteralViewModel_Float(const FObjectInitializer & ObjectInitializer)
```

AST · строки 281–284

```
283 Записывает в RangeValues значение ObjectInitializer.CreateDefaultSubobject<UTechAudioToolsFloatMapping>(this, TEXT("RangeValues"))
```

<a id="sym-329323"></a>

## UMetaSoundLiteralViewModel_Float::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 286 · function

```
void UMetaSoundLiteralViewModel_Float::PostInitProperties()
```

AST · строки 286–290

```
288 Вызывает Super::PostInitProperties()
289 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-329324"></a>

## UMetaSoundLiteralViewModel_Float::SetShowDisplayValues

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 292 · function

```
void UMetaSoundLiteralViewModel_Float::SetShowDisplayValues(const bool bInIsShowingDisplayValues)
```

AST · строки 292–303

```
294 Если (!bIsUpdating && RangeValues)
296   Записывает в bIsUpdating значение true
297   Записывает в bShowDisplayValues значение bInIsShowingDisplayValues
298   Записывает в NormalizedValue значение bShowDisplayValues ? RangeValues->DisplayToNormalized(DisplayValue) : RangeValues->SourceToNormalized(SourceValue)
299   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(NormalizedValue)
300   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(bShowDisplayValues)
301   Записывает в bIsUpdating значение false
```

<a id="sym-329325"></a>

## UMetaSoundLiteralViewModel_Float::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 305 · function

```
void UMetaSoundLiteralViewModel_Float::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 305–327

```
307 Объявляет — const bool bInitializing = Literal.GetType() == EMetasoundFrontendLiteralType::None;
309 Если (!bIsUpdating && RangeValues)
311   Записывает в bIsUpdating значение true
312   Записывает в Literal значение InLiteral
313   Вызывает InLiteral.TryGet(SourceValue)
314   Записывает в DisplayValue значение RangeValues->SourceToDisplay(SourceValue)
315   Записывает в NormalizedValue значение bShowDisplayValues ? RangeValues->DisplayToNormalized(DisplayValue) : RangeValues->SourceToNormalized(SourceValue)
318   Если (!bInitializing)
320     Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
322   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
323   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(NormalizedValue)
324   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(DisplayValue)
325   Записывает в bIsUpdating значение false
```

<a id="sym-329326"></a>

## UMetaSoundLiteralViewModel_Float::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 329 · function

```
void UMetaSoundLiteralViewModel_Float::SetSourceValue(const float InSourceValue)
```

AST · строки 329–345

```
331 Если (!bIsUpdating && RangeValues)
333   Записывает в bIsUpdating значение true
334   Записывает в SourceValue значение InSourceValue
335   Записывает в DisplayValue значение RangeValues->SourceToDisplay(SourceValue)
336   Записывает в NormalizedValue значение bShowDisplayValues ? RangeValues->DisplayToNormalized(DisplayValue) : RangeValues->SourceToNormalized(SourceValue)
337   Вызывает Literal.Set(SourceValue)
339   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
340   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
341   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(NormalizedValue)
342   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(DisplayValue)
343   Записывает в bIsUpdating значение false
```

<a id="sym-329327"></a>

## UMetaSoundLiteralViewModel_Float::SetNormalizedValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 347 · function

```
void UMetaSoundLiteralViewModel_Float::SetNormalizedValue(const float InNormalizedValue)
```

AST · строки 347–374

```
349 Если (!bIsUpdating && RangeValues)
351   Записывает в bIsUpdating значение true
352   Записывает в NormalizedValue значение InNormalizedValue
355   Если (bShowDisplayValues)
357     Записывает в DisplayValue значение RangeValues->NormalizedToDisplay(InNormalizedValue)
358     Записывает в SourceValue значение RangeValues->DisplayToSource(DisplayValue)
360   Иначе
362     Записывает в SourceValue значение RangeValues->NormalizedToSource(InNormalizedValue)
363     Записывает в DisplayValue значение RangeValues->SourceToDisplay(SourceValue)
366   Вызывает Literal.Set(SourceValue)
368   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
369   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
370   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(NormalizedValue)
371   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(DisplayValue)
372   Записывает в bIsUpdating значение false
```

<a id="sym-329328"></a>

## UMetaSoundLiteralViewModel_Float::SetDisplayValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 376 · function

```
void UMetaSoundLiteralViewModel_Float::SetDisplayValue(const float InDisplayValue)
```

AST · строки 376–392

```
378 Если (!bIsUpdating && RangeValues)
380   Записывает в bIsUpdating значение true
381   Записывает в DisplayValue значение InDisplayValue
382   Записывает в SourceValue значение RangeValues->DisplayToSource(InDisplayValue)
383   Записывает в NormalizedValue значение bShowDisplayValues ? RangeValues->DisplayToNormalized(DisplayValue) : RangeValues->SourceToNormalized(SourceValue)
384   Вызывает Literal.Set(SourceValue)
386   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
387   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
388   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(NormalizedValue)
389   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(DisplayValue)
390   Записывает в bIsUpdating значение false
```

<a id="sym-329329"></a>

## UMetaSoundLiteralViewModel_Float::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 395 · function

```
void UMetaSoundLiteralViewModel_Float::PostEditUndo()
```

AST · строки 395–399

```
397 Вызывает Super::PostEditUndo()
398 Вызывает SetSourceValue(SourceValue)
```

<a id="sym-329330"></a>

## UMetaSoundLiteralViewModel_FloatArray::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 402 · function

```
void UMetaSoundLiteralViewModel_FloatArray::PostInitProperties()
```

AST · строки 402–406

```
404 Вызывает Super::PostInitProperties()
405 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-329331"></a>

## UMetaSoundLiteralViewModel_FloatArray::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 408 · function

```
void UMetaSoundLiteralViewModel_FloatArray::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 408–416

```
410 Если (UE_MVVM_SET_PROPERTY_VALUE(Literal, InLiteral))
412   Записывает в Literal значение InLiteral
413   Вызывает InLiteral.TryGet(SourceValue)
414   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
```

<a id="sym-329332"></a>

## UMetaSoundLiteralViewModel_FloatArray::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 418 · function

```
void UMetaSoundLiteralViewModel_FloatArray::SetSourceValue(const TArray<float> & InSourceValue)
```

AST · строки 418–425

```
420 Если (UE_MVVM_SET_PROPERTY_VALUE(SourceValue, InSourceValue))
422   Вызывает Literal.Set(InSourceValue)
423   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
```

<a id="sym-329333"></a>

## UMetaSoundLiteralViewModel_FloatArray::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 428 · function

```
void UMetaSoundLiteralViewModel_FloatArray::PostEditUndo()
```

AST · строки 428–432

```
430 Вызывает Super::PostEditUndo()
431 Вызывает SetSourceValue(SourceValue)
```

<a id="sym-329334"></a>

## UMetaSoundLiteralViewModel_String::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 435 · function

```
void UMetaSoundLiteralViewModel_String::PostInitProperties()
```

AST · строки 435–439

```
437 Вызывает Super::PostInitProperties()
438 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-329335"></a>

## UMetaSoundLiteralViewModel_String::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 441 · function

```
void UMetaSoundLiteralViewModel_String::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 441–449

```
443 Если (UE_MVVM_SET_PROPERTY_VALUE(Literal, InLiteral))
445   Записывает в Literal значение InLiteral
446   Вызывает InLiteral.TryGet(SourceValue)
447   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
```

<a id="sym-329336"></a>

## UMetaSoundLiteralViewModel_String::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 451 · function

```
void UMetaSoundLiteralViewModel_String::SetSourceValue(const FString & InSourceValue)
```

AST · строки 451–458

```
453 Если (UE_MVVM_SET_PROPERTY_VALUE(SourceValue, InSourceValue))
455   Вызывает Literal.Set(InSourceValue)
456   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
```

<a id="sym-329337"></a>

## UMetaSoundLiteralViewModel_String::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 461 · function

```
void UMetaSoundLiteralViewModel_String::PostEditUndo()
```

AST · строки 461–465

```
463 Вызывает Super::PostEditUndo()
464 Вызывает SetSourceValue(SourceValue)
```

<a id="sym-329338"></a>

## UMetaSoundLiteralViewModel_StringArray::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 468 · function

```
void UMetaSoundLiteralViewModel_StringArray::PostInitProperties()
```

AST · строки 468–472

```
470 Вызывает Super::PostInitProperties()
471 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-329339"></a>

## UMetaSoundLiteralViewModel_StringArray::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 474 · function

```
void UMetaSoundLiteralViewModel_StringArray::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 474–482

```
476 Если (UE_MVVM_SET_PROPERTY_VALUE(Literal, InLiteral))
478   Записывает в Literal значение InLiteral
479   Вызывает InLiteral.TryGet(SourceValue)
480   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
```

<a id="sym-329340"></a>

## UMetaSoundLiteralViewModel_StringArray::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 484 · function

```
void UMetaSoundLiteralViewModel_StringArray::SetSourceValue(const TArray<FString> & InSourceValue)
```

AST · строки 484–491

```
486 Если (UE_MVVM_SET_PROPERTY_VALUE(SourceValue, InSourceValue))
488   Вызывает Literal.Set(InSourceValue)
489   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
```

<a id="sym-329341"></a>

## UMetaSoundLiteralViewModel_StringArray::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 494 · function

```
void UMetaSoundLiteralViewModel_StringArray::PostEditUndo()
```

AST · строки 494–498

```
496 Вызывает Super::PostEditUndo()
497 Вызывает SetSourceValue(SourceValue)
```

<a id="sym-329342"></a>

## UMetaSoundLiteralViewModel_Object::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 501 · function

```
void UMetaSoundLiteralViewModel_Object::PostInitProperties()
```

AST · строки 501–505

```
503 Вызывает Super::PostInitProperties()
504 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-329343"></a>

## UMetaSoundLiteralViewModel_Object::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 507 · function

```
void UMetaSoundLiteralViewModel_Object::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 507–517

```
509 Если (UE_MVVM_SET_PROPERTY_VALUE(Literal, InLiteral))
511   Записывает в Literal значение InLiteral
512   Объявляет — UObject* SourceValuePtr = nullptr;
513   Вызывает InLiteral.TryGet(SourceValuePtr)
514   Записывает в SourceValue значение SourceValuePtr
515   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
```

<a id="sym-329344"></a>

## UMetaSoundLiteralViewModel_Object::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 519 · function

```
void UMetaSoundLiteralViewModel_Object::SetSourceValue(UObject * InSourceValue)
```

AST · строки 519–526

```
521 Если (UE_MVVM_SET_PROPERTY_VALUE(SourceValue, InSourceValue))
523   Вызывает Literal.Set(InSourceValue)
524   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
```

<a id="sym-329345"></a>

## UMetaSoundLiteralViewModel_Object::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 529 · function

```
void UMetaSoundLiteralViewModel_Object::PostEditUndo()
```

AST · строки 529–533

```
531 Вызывает Super::PostEditUndo()
532 Вызывает SetSourceValue(SourceValue)
```

<a id="sym-329346"></a>

## UMetaSoundLiteralViewModel_ObjectArray::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 536 · function

```
void UMetaSoundLiteralViewModel_ObjectArray::PostInitProperties()
```

AST · строки 536–540

```
538 Вызывает Super::PostInitProperties()
539 Вызывает SetFlags(RF_Transactional)
```

<a id="sym-329347"></a>

## UMetaSoundLiteralViewModel_ObjectArray::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 542 · function

```
void UMetaSoundLiteralViewModel_ObjectArray::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 542–552

```
544 Если (UE_MVVM_SET_PROPERTY_VALUE(Literal, InLiteral))
546   Записывает в Literal значение InLiteral
547   Объявляет — TArray<UObject*> SourceValuePtr;
548   Вызывает InLiteral.TryGet(SourceValuePtr)
549   Записывает в SourceValue значение SourceValuePtr
550   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(SourceValue)
```

<a id="sym-329348"></a>

## UMetaSoundLiteralViewModel_ObjectArray::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 554 · function

```
void UMetaSoundLiteralViewModel_ObjectArray::SetSourceValue(const TArray<TObjectPtr<UObject>> & InSourceValue)
```

AST · строки 554–561

```
556 Если (UE_MVVM_SET_PROPERTY_VALUE(SourceValue, InSourceValue))
558   Вызывает Literal.Set(InSourceValue)
559   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(Literal)
```

<a id="sym-329349"></a>

## UMetaSoundLiteralViewModel_ObjectArray::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundLiteralViewModel.cpp, строка 564 · function

```
void UMetaSoundLiteralViewModel_ObjectArray::PostEditUndo()
```

AST · строки 564–568

```
566 Вызывает Super::PostEditUndo()
567 Вызывает SetSourceValue(SourceValue)
```

<a id="sym-329350"></a>

## UMetaSoundViewModel::GetInputViewModels

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 14 · function

```
TArray<UMetaSoundInputViewModel * > UMetaSoundViewModel::GetInputViewModels() const
```

AST · строки 14–19

```
16 Объявляет — TArray<TObjectPtr<UMetaSoundInputViewModel>> InputViewModelsArray;
17 Вызывает InputViewModels.GenerateValueArray(InputViewModelsArray)
18 Возвращает InputViewModelsArray
```

<a id="sym-329351"></a>

## UMetaSoundViewModel::FindInputViewModel

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 21 · function

```
UMetaSoundInputViewModel * UMetaSoundViewModel::FindInputViewModel(const FName InputViewModelName) const
```

Возвращает результат InputViewModels.FindRef с аргументами InputViewModelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–24

```
23 Возвращает InputViewModels.FindRef(InputViewModelName)
```

<a id="sym-329352"></a>

## UMetaSoundViewModel::GetOutputViewModels

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 26 · function

```
TArray<UMetaSoundOutputViewModel * > UMetaSoundViewModel::GetOutputViewModels() const
```

AST · строки 26–31

```
28 Объявляет — TArray<TObjectPtr<UMetaSoundOutputViewModel>> OutputViewModelsArray;
29 Вызывает OutputViewModels.GenerateValueArray(OutputViewModelsArray)
30 Возвращает OutputViewModelsArray
```

<a id="sym-329353"></a>

## UMetaSoundViewModel::FindOutputViewModel

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 33 · function

```
UMetaSoundOutputViewModel * UMetaSoundViewModel::FindOutputViewModel(const FName OutputViewModelName) const
```

Возвращает результат OutputViewModels.FindRef с аргументами OutputViewModelName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–36

```
35 Возвращает OutputViewModels.FindRef(OutputViewModelName)
```

<a id="sym-329354"></a>

## UMetaSoundViewModel::InitializeMetaSound

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 38 · function

```
void UMetaSoundViewModel::InitializeMetaSound(const TScriptInterface<IMetaSoundDocumentInterface> InMetaSound)
```

AST · строки 38–48

```
40 Если (!InMetaSound)
42   Вызывает Reset()
43   Завершает вызов без значения
46 Записывает в Builder значение Metasound::Engine::FDocumentBuilderRegistry::GetChecked().FindBuilderObject(InMetaSound)
47 Вызывает Initialize(Builder)
```

<a id="sym-329355"></a>

## UMetaSoundViewModel::Initialize

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 50 · function

```
void UMetaSoundViewModel::Initialize(UMetaSoundBuilderBase * InBuilder)
```

AST · строки 50–69

```
52 Объявляет — using namespace Metasound::Frontend;
54 Вызывает Reset()
56 Если (!InBuilder)
58   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Unable to initialize MetaSoundViewModel. Builder was null.")
59   Завершает вызов без значения
62 Записывает в Builder значение InBuilder
64 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocumentBuilder = InBuilder->GetConstBuilder();
65 Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsPreset, DocumentBuilder.IsDocumentConfiguredBy<FPresetTemplate>())
67 Вызывает CreateMemberViewModels()
68 Вызывает SetIsInitialized(true)
```

<a id="sym-329356"></a>

## UMetaSoundViewModel::Reset

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 71 · function

```
void UMetaSoundViewModel::Reset()
```

AST · строки 71–82

```
73 Вызывает SetIsInitialized(false)
74 Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsPreset, false)
75 Записывает в Builder значение nullptr
77 Вызывает InputViewModels.Empty()
78 Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(GetInputViewModels)
80 Вызывает OutputViewModels.Empty()
81 Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(GetOutputViewModels)
```

<a id="sym-329357"></a>

## UMetaSoundViewModel::SetIsInitialized

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 84 · function

```
void UMetaSoundViewModel::SetIsInitialized(const bool bInIsInitialized)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами bIsInitialized, bInIsInitialized. Сам вызов записан как отдельная инструкция.

AST · строки 84–87

```
86 Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsInitialized, bInIsInitialized)
```

<a id="sym-329358"></a>

## UMetaSoundViewModel::SetInputName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 89 · function

```
void UMetaSoundViewModel::SetInputName(const FName & OldName,const FName & NewName) const
```

AST · строки 89–113

```
91 Если (OldName == NewName)
93   Завершает вызов без значения
96 Если (InputViewModels.Contains(NewName))
98   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Cannot set input name '{NewName}'. An input already exists with that name.", NewName)
99   Завершает вызов без значения
102 Если (UMetaSoundViewModelConversionFunctions::IsInterfaceMember(NewName))
104   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Cannot set input name '{NewName}'. Name already belongs to an interface.", NewName)
105   Завершает вызов без значения
108 Если (Builder)
110   Объявляет — EMetaSoundBuilderResult Result;
111   Вызывает Builder->SetGraphInputName(OldName, NewName, Result)
```

<a id="sym-329359"></a>

## UMetaSoundViewModel::SetInputDataType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 115 · function

```
void UMetaSoundViewModel::SetInputDataType(const FName & InputName,const FName & DataType) const
```

AST · строки 115–128

```
117 Если (!Metasound::Frontend::IDataTypeRegistry::Get().IsRegistered(DataType))
119   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Failed to set data type for {InputName}. '{DataType}' is not a registered data type.", InputName, DataType)
120   Завершает вызов без значения
123 Если (Builder)
125   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
126   Вызывает DocumentBuilder.SetGraphInputDataType(InputName, DataType)
```

<a id="sym-329360"></a>

## UMetaSoundViewModel::SetInputDefaultLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 130 · function

```
void UMetaSoundViewModel::SetInputDefaultLiteral(const FName & InputName,const FMetasoundFrontendLiteral & DefaultLiteral) const
```

AST · строки 130–137

```
132 Если (Builder)
134   Объявляет — EMetaSoundBuilderResult Result;
135   Вызывает Builder->SetGraphInputDefault(InputName, DefaultLiteral, Result)
```

<a id="sym-329361"></a>

## UMetaSoundViewModel::SetInputOverridesDefault

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 139 · function

```
void UMetaSoundViewModel::SetInputOverridesDefault(const FName & InputName,const bool bOverridesDefault) const
```

AST · строки 139–155

```
141 Объявляет — using namespace Metasound::Frontend;
143 Если (Builder)
145   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
147   Если (const FMetasoundFrontendClassInput* Input = DocumentBuilder.FindGraphInput(InputName))
149     Если (FPresetVertexMetadata* PresetMetadata = DocumentBuilder.FindVertexMetadata<FPresetVertexMetadata>(Input->NodeID))
151       Записывает в PresetMetadata->bOverrideInheritedDefault значение bOverridesDefault
```

<a id="sym-329362"></a>

## UMetaSoundViewModel::SetInputIsConstructorPin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 157 · function

```
void UMetaSoundViewModel::SetInputIsConstructorPin(const FName & InputName,const bool bIsConstructorPin) const
```

AST · строки 157–175

```
159 Если (const UMetaSoundInputViewModel* InputViewModel = InputViewModels.FindRef(InputName))
161   Объявляет — const FName DataType = InputViewModel->GetDataType();
162   Если (!UMetaSoundViewModelConversionFunctions::IsConstructorType(DataType))
164     Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Failed to set bIsConstructorPin on {InputName}. Data type '{DataType}' cannot be a constructor pin.", InputName, DataType)
165     Завершает вызов без значения
169 Если (Builder)
171   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
172   Объявляет — const EMetasoundFrontendVertexAccessType AccessType = bIsConstructorPin ? EMetasoundFrontendVertexAccessType::Value : EMetasoundFrontendVertexAccessType::Reference;
173   Вызывает DocumentBuilder.SetGraphInputAccessType(InputName, AccessType)
```

<a id="sym-329363"></a>

## UMetaSoundViewModel::SetOutputName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 177 · function

```
void UMetaSoundViewModel::SetOutputName(const FName & OldName,const FName & NewName) const
```

AST · строки 177–201

```
179 Если (OldName == NewName)
181   Завершает вызов без значения
184 Если (OutputViewModels.Contains(NewName))
186   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Cannot set output name '{NewName}'. An output already exists with that name.", NewName)
187   Завершает вызов без значения
190 Если (UMetaSoundViewModelConversionFunctions::IsInterfaceMember(NewName))
192   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Cannot set output name '{NewName}'. Name already belongs to an interface.", NewName)
193   Завершает вызов без значения
196 Если (Builder)
198   Объявляет — EMetaSoundBuilderResult Result;
199   Вызывает Builder->SetGraphOutputName(OldName, NewName, Result)
```

<a id="sym-329364"></a>

## UMetaSoundViewModel::SetOutputDataType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 203 · function

```
void UMetaSoundViewModel::SetOutputDataType(const FName & OutputName,const FName & DataType) const
```

AST · строки 203–216

```
205 Если (!Metasound::Frontend::IDataTypeRegistry::Get().IsRegistered(DataType))
207   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Failed to set data type for {OutputName}. Data type '{DataType}' is not a registered data type.", OutputName, DataType)
208   Завершает вызов без значения
211 Если (Builder)
213   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
214   Вызывает DocumentBuilder.SetGraphOutputDataType(OutputName, DataType)
```

<a id="sym-329365"></a>

## UMetaSoundViewModel::SetOutputIsConstructorPin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 218 · function

```
void UMetaSoundViewModel::SetOutputIsConstructorPin(const FName & OutputName,const bool bIsConstructorPin) const
```

AST · строки 218–236

```
220 Если (const UMetaSoundOutputViewModel* OutputViewModel = OutputViewModels.FindRef(OutputName))
222   Объявляет — const FName DataType = OutputViewModel->GetDataType();
223   Если (!UMetaSoundViewModelConversionFunctions::IsConstructorType(DataType))
225     Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Failed to set bIsConstructorPin on {OutputName}. Data type '{DataType}' cannot be a constructor pin.", OutputName, DataType)
226     Завершает вызов без значения
230 Если (Builder)
232   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
233   Объявляет — const EMetasoundFrontendVertexAccessType AccessType = bIsConstructorPin ? EMetasoundFrontendVertexAccessType::Value : EMetasoundFrontendVertexAccessType::Reference;
234   Вызывает DocumentBuilder.SetGraphOutputAccessType(OutputName, AccessType)
```

<a id="sym-329366"></a>

## UMetaSoundViewModel::OnInputAdded

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 238 · function

```
void UMetaSoundViewModel::OnInputAdded(const FName VertexName,FName DataType)
```

AST · строки 238–257

```
240 Если (Builder && !InputViewModels.Contains(VertexName))
242   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetConstBuilder();
243   Объявляет — const FMetasoundFrontendDocument& FrontendDocument = DocumentBuilder.GetConstDocumentChecked();
244   Перебор — for (const FMetasoundFrontendClassInput& Input : FrontendDocument.RootGraph.GetDefaultInterface().Inputs)
246     Если (Input.Name == VertexName)
248       Если (UMetaSoundInputViewModel* InputViewModel = CreateInputViewModel(Input))
250         Вызывает InputViewModel->SetIsInitialized(true)
251         Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(GetInputViewModels)
253       Завершает вызов без значения
```

<a id="sym-329367"></a>

## UMetaSoundViewModel::OnInputRemoved

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 259 · function

```
void UMetaSoundViewModel::OnInputRemoved(const FName VertexName,FName DataType)
```

AST · строки 259–265

```
261 Если (InputViewModels.Remove(VertexName))
263   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(GetInputViewModels)
```

<a id="sym-329368"></a>

## UMetaSoundViewModel::OnInputNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 267 · function

```
void UMetaSoundViewModel::OnInputNameChanged(const FName OldName,const FName NewName)
```

AST · строки 267–274

```
269 Если (UMetaSoundInputViewModel* InputViewModel = Cast<UMetaSoundInputViewModel>(InputViewModels.FindAndRemoveChecked(OldName)))
271   Вызывает InputViewModels.Emplace(NewName, MoveTemp(InputViewModel))
272   Вызывает InputViewModel->OnInputNameChanged(NewName)
```

<a id="sym-329369"></a>

## UMetaSoundViewModel::OnInputDataTypeChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 276 · function

```
void UMetaSoundViewModel::OnInputDataTypeChanged(const FName VertexName,const FName DataType)
```

AST · строки 276–282

```
278 Если (UMetaSoundInputViewModel* InputViewModel = InputViewModels.FindRef(VertexName))
280   Вызывает InputViewModel->OnInputDataTypeChanged(DataType)
```

<a id="sym-329370"></a>

## UMetaSoundViewModel::OnInputDefaultChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 284 · function

```
void UMetaSoundViewModel::OnInputDefaultChanged(const FName VertexName,FMetasoundFrontendLiteral LiteralValue,const FName PageName,EMetaSoundLiteralChangeType ChangeType)
```

AST · строки 284–290

```
286 Если (UMetaSoundInputViewModel* InputViewModel = InputViewModels.FindRef(VertexName))
288   Вызывает InputViewModel->OnInputDefaultChanged(LiteralValue, PageName, ChangeType)
```

<a id="sym-329371"></a>

## UMetaSoundViewModel::OnInputInheritsDefaultChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 292 · function

```
void UMetaSoundViewModel::OnInputInheritsDefaultChanged(const FName VertexName,const bool bInheritsDefault)
```

AST · строки 292–298

```
294 Если (UMetaSoundInputViewModel* InputViewModel = InputViewModels.FindRef(VertexName))
296   Вызывает InputViewModel->OnInputInheritsDefaultChanged(bInheritsDefault)
```

<a id="sym-329372"></a>

## UMetaSoundViewModel::OnInputIsConstructorPinChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 300 · function

```
void UMetaSoundViewModel::OnInputIsConstructorPinChanged(const FName VertexName,const bool bIsConstructorPin)
```

AST · строки 300–306

```
302 Если (UMetaSoundInputViewModel* InputViewModel = InputViewModels.FindRef(VertexName))
304   Вызывает InputViewModel->OnInputIsConstructorPinChanged(bIsConstructorPin)
```

<a id="sym-329373"></a>

## UMetaSoundViewModel::OnOutputAdded

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 308 · function

```
void UMetaSoundViewModel::OnOutputAdded(const FName VertexName,FName DataType)
```

AST · строки 308–327

```
310 Если (Builder && !OutputViewModels.Contains(VertexName))
312   Объявляет — const FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetConstBuilder();
313   Объявляет — const FMetasoundFrontendDocument& FrontendDocument = DocumentBuilder.GetConstDocumentChecked();
314   Перебор — for (const FMetasoundFrontendClassOutput& Output : FrontendDocument.RootGraph.GetDefaultInterface().Outputs)
316     Если (Output.Name == VertexName)
318       Если (UMetaSoundOutputViewModel* OutputViewModel = CreateOutputViewModel(Output))
320         Вызывает OutputViewModel->SetIsInitialized(true)
321         Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(GetOutputViewModels)
323       Завершает вызов без значения
```

<a id="sym-329374"></a>

## UMetaSoundViewModel::OnOutputRemoved

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 329 · function

```
void UMetaSoundViewModel::OnOutputRemoved(const FName VertexName,FName DataType)
```

AST · строки 329–335

```
331 Если (OutputViewModels.Remove(VertexName))
333   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(GetOutputViewModels)
```

<a id="sym-329375"></a>

## UMetaSoundViewModel::OnOutputNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 337 · function

```
void UMetaSoundViewModel::OnOutputNameChanged(const FName OldName,const FName NewName)
```

AST · строки 337–344

```
339 Если (UMetaSoundOutputViewModel* OutputViewModel = OutputViewModels.FindAndRemoveChecked(OldName))
341   Вызывает OutputViewModels.Emplace(NewName, MoveTemp(OutputViewModel))
342   Вызывает OutputViewModel->OnOutputNameChanged(NewName)
```

<a id="sym-329376"></a>

## UMetaSoundViewModel::OnOutputDataTypeChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 346 · function

```
void UMetaSoundViewModel::OnOutputDataTypeChanged(const FName VertexName,const FName DataType)
```

AST · строки 346–352

```
348 Если (UMetaSoundOutputViewModel* OutputViewModel = OutputViewModels.FindRef(VertexName))
350   Вызывает OutputViewModel->OnOutputDataTypeChanged(DataType)
```

<a id="sym-329377"></a>

## UMetaSoundViewModel::OnOutputIsConstructorPinChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 354 · function

```
void UMetaSoundViewModel::OnOutputIsConstructorPinChanged(const FName VertexName,const bool bIsConstructorPin)
```

AST · строки 354–360

```
356 Если (UMetaSoundOutputViewModel* OutputViewModel = OutputViewModels.FindRef(VertexName))
358   Вызывает OutputViewModel->OnOutputIsConstructorPinChanged(bIsConstructorPin)
```

<a id="sym-329378"></a>

## UMetaSoundViewModel::CreateMemberViewModels

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 362 · function

```
void UMetaSoundViewModel::CreateMemberViewModels()
```

AST · строки 362–390

```
364 Если (!Builder)
366   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Failed to create member viewmodels. Builder was null.")
367   Завершает вызов без значения
370 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetConstBuilder();
371 Объявляет — const FMetasoundFrontendDocument& FrontendDocument = DocumentBuilder.GetConstDocumentChecked();
373 Перебор — for (const FMetasoundFrontendClassInput& Input : FrontendDocument.RootGraph.GetDefaultInterface().Inputs)
375   Если (UMetaSoundInputViewModel* InputViewModel = CreateInputViewModel(Input))
377     Вызывает InputViewModel->SetIsInitialized(true)
380 Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(GetInputViewModels)
382 Перебор — for (const FMetasoundFrontendClassOutput& Output : FrontendDocument.RootGraph.GetDefaultInterface().Outputs)
384   Если (UMetaSoundOutputViewModel* OutputViewModel = CreateOutputViewModel(Output))
386     Вызывает OutputViewModel->SetIsInitialized(true)
389 Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(GetOutputViewModels)
```

<a id="sym-329379"></a>

## UMetaSoundViewModel::CreateInputViewModel

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 392 · function

```
UMetaSoundInputViewModel * UMetaSoundViewModel::CreateInputViewModel(const FMetasoundFrontendClassInput & InInput)
```

AST · строки 392–434

```
394 Объявляет — using namespace Metasound::Frontend;
396 Если (UMetaSoundInputViewModel* InputViewModel = NewObject<UMetaSoundInputViewModel>(this, GetInputViewModelClass()))
398   Объявляет — FName PageName;
399   Объявляет — FMetasoundFrontendLiteral DefaultLiteral;
400   Если (const FMetasoundFrontendClassInputDefault* Default = Metasound::Frontend::FindPreferredPage(InInput.GetDefaults(), UMetaSoundSettings::GetPageOrder()))
402     Если (const UMetaSoundSettings* Settings = GetDefault<UMetaSoundSettings>())
404       Если (const FMetaSoundPageSettings* PageSettings = Settings->FindPageSettings(Default->PageID))
406         Записывает в PageName значение PageSettings->Name
410     Записывает в DefaultLiteral значение Default->Literal
413   Объявляет — bool bInheritsDefault = false;
414   Если (Builder)
416     Объявляет — const FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetConstBuilder();
417     Записывает в bInheritsDefault значение false
418     Если (const FPresetVertexMetadata* VertexMetadata = DocumentBuilder.FindConstVertexMetadata<FPresetVertexMetadata>(InInput.NodeID))
420       Записывает в bInheritsDefault значение !VertexMetadata->bOverrideInheritedDefault
424   Вызывает InputViewModel->OnInputNameChanged(InInput.Name)
425   Вызывает InputViewModel->OnInputDataTypeChanged(InInput.TypeName)
426   Вызывает InputViewModel->OnInputDefaultChanged(DefaultLiteral, PageName)
427   Вызывает InputViewModel->OnInputInheritsDefaultChanged(bInheritsDefault)
428   Вызывает InputViewModel->OnInputIsConstructorPinChanged(InInput.AccessType == EMetasoundFrontendVertexAccessType::Value)
430   Возвращает InputViewModels.Emplace(InInput.Name, InputViewModel)
433 Возвращает nullptr
```

<a id="sym-329380"></a>

## UMetaSoundViewModel::CreateOutputViewModel

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 436 · function

```
UMetaSoundOutputViewModel * UMetaSoundViewModel::CreateOutputViewModel(const FMetasoundFrontendClassOutput & InOutput)
```

AST · строки 436–448

```
438 Если (UMetaSoundOutputViewModel* OutputViewModel = NewObject<UMetaSoundOutputViewModel>(this, GetOutputViewModelClass()))
440   Вызывает OutputViewModel->OnOutputNameChanged(InOutput.Name)
441   Вызывает OutputViewModel->OnOutputDataTypeChanged(InOutput.TypeName)
442   Вызывает OutputViewModel->OnOutputIsConstructorPinChanged(InOutput.AccessType == EMetasoundFrontendVertexAccessType::Value)
444   Возвращает OutputViewModels.Emplace(InOutput.Name, OutputViewModel)
447 Возвращает nullptr
```

<a id="sym-329381"></a>

## UMetaSoundViewModel::GetInputViewModelClass

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 450 · function

```
TSubclassOf<UMetaSoundInputViewModel> UMetaSoundViewModel::GetInputViewModelClass() const
```

Возвращает результат UMetaSoundInputViewModel::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 450–453

```
452 Возвращает UMetaSoundInputViewModel::StaticClass()
```

<a id="sym-329382"></a>

## UMetaSoundViewModel::GetOutputViewModelClass

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 455 · function

```
TSubclassOf<UMetaSoundOutputViewModel> UMetaSoundViewModel::GetOutputViewModelClass() const
```

Возвращает результат UMetaSoundOutputViewModel::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 455–458

```
457 Возвращает UMetaSoundOutputViewModel::StaticClass()
```

<a id="sym-329383"></a>

## UMetaSoundInputViewModel::SetIsInitialized

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 460 · function

```
void UMetaSoundInputViewModel::SetIsInitialized(const bool bInIsInitialized)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами bIsInitialized, bInIsInitialized. Сам вызов записан как отдельная инструкция.

AST · строки 460–463

```
462 Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsInitialized, bInIsInitialized)
```

<a id="sym-329384"></a>

## UMetaSoundInputViewModel::SetInputName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 465 · function

```
void UMetaSoundInputViewModel::SetInputName(const FName & NewName)
```

AST · строки 465–472

```
467 Объявляет — const FName OldName = InputName;
468 Если (const UMetaSoundViewModel* MetaSoundViewModel = Cast<UMetaSoundViewModel>(GetOuter()))
470   Вызывает MetaSoundViewModel->SetInputName(OldName, NewName)
```

<a id="sym-329385"></a>

## UMetaSoundInputViewModel::SetDataType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 474 · function

```
void UMetaSoundInputViewModel::SetDataType(const FName & InDataType)
```

AST · строки 474–487

```
476 Если (!Metasound::Frontend::IDataTypeRegistry::Get().IsRegistered(InDataType))
478   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(DataType)
479   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Failed to set data type for {InputName}. '{InDataType}' is not a registered data type.", InputName, InDataType)
480   Завершает вызов без значения
483 Если (const UMetaSoundViewModel* MetaSoundViewModel = Cast<UMetaSoundViewModel>(GetOuter()))
485   Вызывает MetaSoundViewModel->SetInputDataType(InputName, InDataType)
```

<a id="sym-329386"></a>

## UMetaSoundInputViewModel::SetIsArray

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 489 · function

```
void UMetaSoundInputViewModel::SetIsArray(const bool bInIsArray)
```

AST · строки 489–495

```
491 Если (UMetaSoundViewModelConversionFunctions::IsArrayType(DataType))
493   Вызывает SetDataType(TechAudioTools::MetaSound::GetAdjustedDataType(DataType, bInIsArray))
```

<a id="sym-329387"></a>

## UMetaSoundInputViewModel::SetIsConstructorPin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 497 · function

```
void UMetaSoundInputViewModel::SetIsConstructorPin(const bool bInIsConstructorPin)
```

AST · строки 497–510

```
499 Если (!UMetaSoundViewModelConversionFunctions::IsConstructorType(DataType))
501   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(bIsConstructorPin)
502   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Failed to set bIsConstructorPin on {InputName}. Data type '{DataType}' cannot be a constructor pin.", InputName, DataType)
503   Завершает вызов без значения
506 Если (const UMetaSoundViewModel* MetaSoundViewModel = Cast<UMetaSoundViewModel>(GetOuter()))
508   Вызывает MetaSoundViewModel->SetInputIsConstructorPin(InputName, bInIsConstructorPin)
```

<a id="sym-329388"></a>

## UMetaSoundInputViewModel::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 512 · function

```
void UMetaSoundInputViewModel::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

AST · строки 512–518

```
514 Если (const UMetaSoundViewModel* MetaSoundViewModel = Cast<UMetaSoundViewModel>(GetOuter()))
516   Вызывает MetaSoundViewModel->SetInputDefaultLiteral(InputName, InLiteral)
```

<a id="sym-329389"></a>

## UMetaSoundInputViewModel::SetOverridesDefault

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 520 · function

```
void UMetaSoundInputViewModel::SetOverridesDefault(const bool bInOverridesDefaultValue)
```

AST · строки 520–526

```
522 Если (const UMetaSoundViewModel* MetaSoundViewModel = Cast<UMetaSoundViewModel>(GetOuter()))
524   Вызывает MetaSoundViewModel->SetInputOverridesDefault(InputName, bInOverridesDefaultValue)
```

<a id="sym-329390"></a>

## UMetaSoundInputViewModel::OnInputNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 528 · function

```
void UMetaSoundInputViewModel::OnInputNameChanged(const FName & NewName)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами InputName, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 528–531

```
530 Вызывает UE_MVVM_SET_PROPERTY_VALUE(InputName, NewName)
```

<a id="sym-329391"></a>

## UMetaSoundInputViewModel::OnInputDataTypeChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 533 · function

```
void UMetaSoundInputViewModel::OnInputDataTypeChanged(const FName & NewDataType)
```

AST · строки 533–540

```
535 Если (UE_MVVM_SET_PROPERTY_VALUE(DataType, NewDataType))
537   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(LiteralType)
538   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(bIsArray)
```

<a id="sym-329392"></a>

## UMetaSoundInputViewModel::OnInputDefaultChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 542 · function

```
void UMetaSoundInputViewModel::OnInputDefaultChanged(const FMetasoundFrontendLiteral & LiteralValue,const FName & PageName,EMetaSoundLiteralChangeType ChangeType)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами Literal, LiteralValue. Сам вызов записан как отдельная инструкция.

AST · строки 542–545

```
544 Вызывает UE_MVVM_SET_PROPERTY_VALUE(Literal, LiteralValue)
```

<a id="sym-329393"></a>

## UMetaSoundInputViewModel::OnInputInheritsDefaultChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 547 · function

```
void UMetaSoundInputViewModel::OnInputInheritsDefaultChanged(const bool bInheritsDefault)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами bOverridesDefault, !bInheritsDefault. Сам вызов записан как отдельная инструкция.

AST · строки 547–550

```
549 Вызывает UE_MVVM_SET_PROPERTY_VALUE(bOverridesDefault, !bInheritsDefault)
```

<a id="sym-329394"></a>

## UMetaSoundInputViewModel::OnInputIsConstructorPinChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 552 · function

```
void UMetaSoundInputViewModel::OnInputIsConstructorPinChanged(const bool bNewIsConstructorPin)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами bIsConstructorPin, bNewIsConstructorPin. Сам вызов записан как отдельная инструкция.

AST · строки 552–555

```
554 Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsConstructorPin, bNewIsConstructorPin)
```

<a id="sym-329395"></a>

## UMetaSoundOutputViewModel::SetIsInitialized

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 557 · function

```
void UMetaSoundOutputViewModel::SetIsInitialized(const bool bInIsInitialized)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами bIsInitialized, bInIsInitialized. Сам вызов записан как отдельная инструкция.

AST · строки 557–560

```
559 Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsInitialized, bInIsInitialized)
```

<a id="sym-329396"></a>

## UMetaSoundOutputViewModel::SetOutputName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 562 · function

```
void UMetaSoundOutputViewModel::SetOutputName(const FName & NewName) const
```

AST · строки 562–569

```
564 Объявляет — const FName OldName = OutputName;
565 Если (const UMetaSoundViewModel* MetaSoundViewModel = Cast<UMetaSoundViewModel>(GetOuter()))
567   Вызывает MetaSoundViewModel->SetOutputName(OldName, NewName)
```

<a id="sym-329397"></a>

## UMetaSoundOutputViewModel::SetDataType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 571 · function

```
void UMetaSoundOutputViewModel::SetDataType(const FName & InDataType)
```

AST · строки 571–584

```
573 Если (!Metasound::Frontend::IDataTypeRegistry::Get().IsRegistered(InDataType))
575   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(DataType)
576   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Failed to set data type for {OutputName}. '{InDataType}' is not a registered data type.", OutputName, InDataType)
577   Завершает вызов без значения
580 Если (const UMetaSoundViewModel* MetaSoundViewModel = Cast<UMetaSoundViewModel>(GetOuter()))
582   Вызывает MetaSoundViewModel->SetOutputDataType(OutputName, InDataType)
```

<a id="sym-329398"></a>

## UMetaSoundOutputViewModel::SetIsArray

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 586 · function

```
void UMetaSoundOutputViewModel::SetIsArray(const bool bInIsArray)
```

AST · строки 586–592

```
588 Если (UMetaSoundViewModelConversionFunctions::IsArrayType(DataType))
590   Вызывает SetDataType(TechAudioTools::MetaSound::GetAdjustedDataType(DataType, bInIsArray))
```

<a id="sym-329399"></a>

## UMetaSoundOutputViewModel::SetIsConstructorPin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 594 · function

```
void UMetaSoundOutputViewModel::SetIsConstructorPin(const bool bInIsConstructorPin)
```

AST · строки 594–607

```
596 Если (!UMetaSoundViewModelConversionFunctions::IsConstructorType(DataType))
598   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(bIsConstructorPin)
599   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Failed to set bIsConstructorPin on {OutputName}. '{DataType}' cannot be a constructor pin.", OutputName, DataType)
600   Завершает вызов без значения
603 Если (const UMetaSoundViewModel* MetaSoundViewModel = Cast<UMetaSoundViewModel>(GetOuter()))
605   Вызывает MetaSoundViewModel->SetOutputIsConstructorPin(OutputName, bInIsConstructorPin)
```

<a id="sym-329400"></a>

## UMetaSoundOutputViewModel::OnOutputNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 609 · function

```
void UMetaSoundOutputViewModel::OnOutputNameChanged(const FName & NewName)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами OutputName, NewName. Сам вызов записан как отдельная инструкция.

AST · строки 609–612

```
611 Вызывает UE_MVVM_SET_PROPERTY_VALUE(OutputName, NewName)
```

<a id="sym-329401"></a>

## UMetaSoundOutputViewModel::OnOutputDataTypeChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 614 · function

```
void UMetaSoundOutputViewModel::OnOutputDataTypeChanged(const FName & NewDataType)
```

AST · строки 614–620

```
616 Если (UE_MVVM_SET_PROPERTY_VALUE(DataType, NewDataType))
618   Вызывает UE_MVVM_BROADCAST_FIELD_VALUE_CHANGED(bIsArray)
```

<a id="sym-329402"></a>

## UMetaSoundOutputViewModel::OnOutputIsConstructorPinChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModel.cpp, строка 622 · function

```
void UMetaSoundOutputViewModel::OnOutputIsConstructorPinChanged(const bool bNewIsConstructorPin)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами bIsConstructorPin, bNewIsConstructorPin. Сам вызов записан как отдельная инструкция.

AST · строки 622–625

```
624 Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsConstructorPin, bNewIsConstructorPin)
```

<a id="sym-329403"></a>

## UMetaSoundViewModelConversionFunctions::FindInputViewModelByName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModelConversionFunctions.cpp, строка 12 · function

```
UMetaSoundInputViewModel * UMetaSoundViewModelConversionFunctions::FindInputViewModelByName(const TArray<UMetaSoundInputViewModel * > & MetaSoundInputViewModels,const FName InputName)
```

AST · строки 12–23

```
14 Перебор — for (UMetaSoundInputViewModel* InputViewModel : MetaSoundInputViewModels)
16   Если (InputViewModel->GetInputName() == InputName)
18     Возвращает InputViewModel
22 Возвращает nullptr
```

<a id="sym-329404"></a>

## UMetaSoundViewModelConversionFunctions::FindOutputViewModelByName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModelConversionFunctions.cpp, строка 25 · function

```
UMetaSoundOutputViewModel * UMetaSoundViewModelConversionFunctions::FindOutputViewModelByName(const TArray<UMetaSoundOutputViewModel * > & MetaSoundOutputViewModels,const FName OutputName)
```

AST · строки 25–36

```
27 Перебор — for (UMetaSoundOutputViewModel* OutputViewModel : MetaSoundOutputViewModels)
29   Если (OutputViewModel->GetOutputName() == OutputName)
31     Возвращает OutputViewModel
35 Возвращает nullptr
```

<a id="sym-329405"></a>

## UMetaSoundViewModelConversionFunctions::GetLiteralValueAsText

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModelConversionFunctions.cpp, строка 38 · function

```
FText UMetaSoundViewModelConversionFunctions::GetLiteralValueAsText(const FMetasoundFrontendLiteral & Literal)
```

AST · строки 38–41

```
40 Возвращает FText::FromString(Literal.ToString())
```

<a id="sym-329406"></a>

## UMetaSoundViewModelConversionFunctions::IsInterfaceMember

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModelConversionFunctions.cpp, строка 43 · function

```
bool UMetaSoundViewModelConversionFunctions::IsInterfaceMember(const FName & MemberName,const bool bInvert)
```

AST · строки 43–54

```
45 Объявляет — FName InterfaceNamespace;
46 Объявляет — FName ParamName;
47 Вызывает Audio::FParameterPath::SplitName(MemberName, InterfaceNamespace, ParamName)
49 Объявляет — FMetasoundFrontendVersion FoundInterface;
50 Объявляет — const bool bIsValidNamespace = Metasound::Frontend::ISearchEngine::Get().FindHighestInterfaceVersion(InterfaceNamespace, FoundInterface);
51 Объявляет — const bool bResult = !InterfaceNamespace.IsNone() && bIsValidNamespace;
53 Возвращает bInvert ? !bResult : bResult
```

<a id="sym-329407"></a>

## UMetaSoundViewModelConversionFunctions::IsArrayType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModelConversionFunctions.cpp, строка 56 · function

```
bool UMetaSoundViewModelConversionFunctions::IsArrayType(const FName & DataType,const bool bInvert)
```

AST · строки 56–61

```
58 Объявляет — const FName AdjustedDataType = TechAudioTools::MetaSound::GetAdjustedDataType(DataType, true);
59 Объявляет — const bool bIsValidDataType = Metasound::Frontend::IDataTypeRegistry::Get().IsRegistered(AdjustedDataType);
60 Возвращает bInvert ? !bIsValidDataType : bIsValidDataType
```

<a id="sym-329408"></a>

## UMetaSoundViewModelConversionFunctions::IsConstructorType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Private/ViewModels/MetaSoundViewModelConversionFunctions.cpp, строка 63 · function

```
bool UMetaSoundViewModelConversionFunctions::IsConstructorType(const FName & DataType,const bool bInvert)
```

AST · строки 63–75

```
65 Объявляет — using namespace Metasound::Frontend;
67 Объявляет — FDataTypeRegistryInfo Info;
68 Если (!IDataTypeRegistry::Get().GetDataTypeInfo(DataType, Info))
70   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "'{DataType}' is not a registered data type.", DataType)
71   Возвращает false
74 Возвращает bInvert ? !Info.bIsConstructorType : Info.bIsConstructorType
```

<a id="sym-329409"></a>

## IMetaSoundLiteralWidgetInterface::GetInputViewModelNames

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/Interfaces/MetaSoundLiteralInterface.h, строка 42 · prototype

```
UE_API TArray<FName> IMetaSoundLiteralWidgetInterface::GetInputViewModelNames() const
```

Явное объявление · строки 42–42

```
42 Событие IMetaSoundLiteralWidgetInterface::GetInputViewModelNames допускает переопределение в Blueprint. Нативная точка реализации — GetInputViewModelNames_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0330.md#sym-329410)

<a id="sym-329410"></a>

## IMetaSoundLiteralWidgetInterface::GetInputViewModelNames_Implementation

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/Interfaces/MetaSoundLiteralInterface.h, строка 43 · function

```
TArray<FName> IMetaSoundLiteralWidgetInterface::GetInputViewModelNames_Implementation() const
```

AST · строки 43–43

```
43 Возвращает TArray<FName>()
```

<a id="sym-329411"></a>

## IMetaSoundLiteralWidgetInterface::SetInputViewModels

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/Interfaces/MetaSoundLiteralInterface.h, строка 47 · prototype

```
UE_API void IMetaSoundLiteralWidgetInterface::SetInputViewModels(const TMap<FName,UMetaSoundInputViewModel * > & InputViewModels)
```

Явное объявление · строки 47–47

```
47 Событие IMetaSoundLiteralWidgetInterface::SetInputViewModels допускает переопределение в Blueprint. Нативная точка реализации — SetInputViewModels_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0330.md#sym-329412)

<a id="sym-329412"></a>

## IMetaSoundLiteralWidgetInterface::SetInputViewModels_Implementation

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/Interfaces/MetaSoundLiteralInterface.h, строка 48 · function

```
void IMetaSoundLiteralWidgetInterface::SetInputViewModels_Implementation(const TMap<FName,UMetaSoundInputViewModel * > & InputViewModels)
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-329413"></a>

## UMetaSoundLiteralViewModel_Boolean::GetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 34 · function

```
const FMetasoundFrontendLiteral & UMetaSoundLiteralViewModel_Boolean::GetLiteral() const
```

Границы Ctags · строки 34–34

```
34 Возвращает Literal
```

<a id="sym-329414"></a>

## UMetaSoundLiteralViewModel_Boolean::GetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 35 · function

```
bool UMetaSoundLiteralViewModel_Boolean::GetSourceValue() const
```

AST · строки 35–35

```
35 Возвращает SourceValue
```

<a id="sym-329415"></a>

## UMetaSoundLiteralViewModel_Boolean::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 37 · prototype

```
UE_API void UMetaSoundLiteralViewModel_Boolean::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0330.md#sym-329299)

<a id="sym-329416"></a>

## UMetaSoundLiteralViewModel_Boolean::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 38 · prototype

```
UE_API void UMetaSoundLiteralViewModel_Boolean::SetSourceValue(bool InSourceValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329300)

<a id="sym-329417"></a>

## UMetaSoundLiteralViewModel_Boolean::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 40 · prototype

```
void UMetaSoundLiteralViewModel_Boolean::PostInitProperties()
```

[Разбор связанной реализации](symbols-0330.md#sym-329298)

<a id="sym-329418"></a>

## UMetaSoundLiteralViewModel_Boolean::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 43 · prototype

```
void UMetaSoundLiteralViewModel_Boolean::PostEditUndo()
```

[Разбор связанной реализации](symbols-0330.md#sym-329301)

<a id="sym-329419"></a>

## UMetaSoundLiteralViewModel_BooleanArray::GetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 65 · function

```
const FMetasoundFrontendLiteral & UMetaSoundLiteralViewModel_BooleanArray::GetLiteral() const
```

Границы Ctags · строки 65–65

```
65 Возвращает Literal
```

<a id="sym-329420"></a>

## UMetaSoundLiteralViewModel_BooleanArray::GetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 66 · function

```
TArray<bool> UMetaSoundLiteralViewModel_BooleanArray::GetSourceValue() const
```

AST · строки 66–66

```
66 Возвращает SourceValue
```

<a id="sym-329421"></a>

## UMetaSoundLiteralViewModel_BooleanArray::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 68 · prototype

```
UE_API void UMetaSoundLiteralViewModel_BooleanArray::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0330.md#sym-329303)

<a id="sym-329422"></a>

## UMetaSoundLiteralViewModel_BooleanArray::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 69 · prototype

```
UE_API void UMetaSoundLiteralViewModel_BooleanArray::SetSourceValue(const TArray<bool> & InSourceValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329304)

<a id="sym-329423"></a>

## UMetaSoundLiteralViewModel_BooleanArray::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 71 · prototype

```
void UMetaSoundLiteralViewModel_BooleanArray::PostInitProperties()
```

[Разбор связанной реализации](symbols-0330.md#sym-329302)

<a id="sym-329424"></a>

## UMetaSoundLiteralViewModel_BooleanArray::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 74 · prototype

```
void UMetaSoundLiteralViewModel_BooleanArray::PostEditUndo()
```

[Разбор связанной реализации](symbols-0330.md#sym-329305)

<a id="sym-329425"></a>

## UMetaSoundLiteralViewModel_Integer::GetStepSize

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 105 · prototype

```
UE_API float UMetaSoundLiteralViewModel_Integer::GetStepSize() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329307)

<a id="sym-329426"></a>

## UMetaSoundLiteralViewModel_Integer::GetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 107 · function

```
const FMetasoundFrontendLiteral & UMetaSoundLiteralViewModel_Integer::GetLiteral() const
```

Границы Ctags · строки 107–107

```
107 Возвращает Literal
```

<a id="sym-329427"></a>

## UMetaSoundLiteralViewModel_Integer::GetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 108 · function

```
int32 UMetaSoundLiteralViewModel_Integer::GetSourceValue() const
```

AST · строки 108–108

```
108 Возвращает SourceValue
```

<a id="sym-329428"></a>

## UMetaSoundLiteralViewModel_Integer::GetNormalizedValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 109 · function

```
float UMetaSoundLiteralViewModel_Integer::GetNormalizedValue() const
```

AST · строки 109–109

```
109 Возвращает NormalizedValue
```

<a id="sym-329429"></a>

## UMetaSoundLiteralViewModel_Integer::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 111 · prototype

```
UE_API void UMetaSoundLiteralViewModel_Integer::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0330.md#sym-329308)

<a id="sym-329430"></a>

## UMetaSoundLiteralViewModel_Integer::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 112 · prototype

```
UE_API void UMetaSoundLiteralViewModel_Integer::SetSourceValue(int32 InSourceValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329309)

<a id="sym-329431"></a>

## UMetaSoundLiteralViewModel_Integer::SetNormalizedValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 113 · prototype

```
UE_API void UMetaSoundLiteralViewModel_Integer::SetNormalizedValue(float InNormalizedValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329310)

<a id="sym-329432"></a>

## UMetaSoundLiteralViewModel_Integer::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 115 · prototype

```
void UMetaSoundLiteralViewModel_Integer::PostInitProperties()
```

[Разбор связанной реализации](symbols-0330.md#sym-329306)

<a id="sym-329433"></a>

## UMetaSoundLiteralViewModel_Integer::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 118 · prototype

```
void UMetaSoundLiteralViewModel_Integer::PostEditUndo()
```

[Разбор связанной реализации](symbols-0330.md#sym-329311)

<a id="sym-329434"></a>

## UMetaSoundLiteralViewModel_IntegerArray::GetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 143 · function

```
const FMetasoundFrontendLiteral & UMetaSoundLiteralViewModel_IntegerArray::GetLiteral() const
```

Границы Ctags · строки 143–143

```
143 Возвращает Literal
```

<a id="sym-329435"></a>

## UMetaSoundLiteralViewModel_IntegerArray::GetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 144 · function

```
TArray<int32> UMetaSoundLiteralViewModel_IntegerArray::GetSourceValue() const
```

AST · строки 144–144

```
144 Возвращает SourceValue
```

<a id="sym-329436"></a>

## UMetaSoundLiteralViewModel_IntegerArray::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 146 · prototype

```
UE_API void UMetaSoundLiteralViewModel_IntegerArray::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0330.md#sym-329313)

<a id="sym-329437"></a>

## UMetaSoundLiteralViewModel_IntegerArray::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 147 · prototype

```
UE_API void UMetaSoundLiteralViewModel_IntegerArray::SetSourceValue(const TArray<int32> & InSourceValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329314)

<a id="sym-329438"></a>

## UMetaSoundLiteralViewModel_IntegerArray::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 149 · prototype

```
void UMetaSoundLiteralViewModel_IntegerArray::PostInitProperties()
```

[Разбор связанной реализации](symbols-0330.md#sym-329312)

<a id="sym-329439"></a>

## UMetaSoundLiteralViewModel_IntegerArray::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 152 · prototype

```
void UMetaSoundLiteralViewModel_IntegerArray::PostEditUndo()
```

[Разбор связанной реализации](symbols-0330.md#sym-329315)

<a id="sym-329440"></a>

## UMetaSoundLiteralViewModel_Float::GetSourceRangeMin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 208 · prototype

```
UE_API float UMetaSoundLiteralViewModel_Float::GetSourceRangeMin() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329316)

Комментарий исходника

```
Returns the range minimum of the SourceRange.
```

<a id="sym-329441"></a>

## UMetaSoundLiteralViewModel_Float::GetSourceRangeMax

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 212 · prototype

```
UE_API float UMetaSoundLiteralViewModel_Float::GetSourceRangeMax() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329317)

Комментарий исходника

```
Returns the range maximum of the SourceRange.
```

<a id="sym-329442"></a>

## UMetaSoundLiteralViewModel_Float::GetSourceUnits

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 216 · prototype

```
UE_API ETechAudioToolsFloatUnit UMetaSoundLiteralViewModel_Float::GetSourceUnits() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329318)

Комментарий исходника

```
Returns the units associated with the SourceValue.
```

<a id="sym-329443"></a>

## UMetaSoundLiteralViewModel_Float::GetDisplayRangeMin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 220 · prototype

```
UE_API float UMetaSoundLiteralViewModel_Float::GetDisplayRangeMin() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329319)

Комментарий исходника

```
Returns the range minimum of the DisplayRange.
```

<a id="sym-329444"></a>

## UMetaSoundLiteralViewModel_Float::GetDisplayRangeMax

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 224 · prototype

```
UE_API float UMetaSoundLiteralViewModel_Float::GetDisplayRangeMax() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329320)

Комментарий исходника

```
Returns the range maximum of the DisplayRange.
```

<a id="sym-329445"></a>

## UMetaSoundLiteralViewModel_Float::GetDisplayUnits

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 228 · prototype

```
UE_API ETechAudioToolsFloatUnit UMetaSoundLiteralViewModel_Float::GetDisplayUnits() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329321)

Комментарий исходника

```
Returns the units associated with the DisplayValue.
```

<a id="sym-329446"></a>

## UMetaSoundLiteralViewModel_Float::UMetaSoundLiteralViewModel_Float

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 230 · prototype

```
UE_API UMetaSoundLiteralViewModel_Float::UMetaSoundLiteralViewModel_Float(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0330.md#sym-329322)

<a id="sym-329447"></a>

## UMetaSoundLiteralViewModel_Float::IsShowingDisplayValues

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 232 · function

```
bool UMetaSoundLiteralViewModel_Float::IsShowingDisplayValues() const
```

AST · строки 232–232

```
232 Возвращает bShowDisplayValues
```

<a id="sym-329448"></a>

## UMetaSoundLiteralViewModel_Float::GetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 233 · function

```
const FMetasoundFrontendLiteral & UMetaSoundLiteralViewModel_Float::GetLiteral() const
```

Границы Ctags · строки 233–233

```
233 Возвращает Literal
```

<a id="sym-329449"></a>

## UMetaSoundLiteralViewModel_Float::GetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 234 · function

```
float UMetaSoundLiteralViewModel_Float::GetSourceValue() const
```

AST · строки 234–234

```
234 Возвращает SourceValue
```

<a id="sym-329450"></a>

## UMetaSoundLiteralViewModel_Float::GetNormalizedValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 235 · function

```
float UMetaSoundLiteralViewModel_Float::GetNormalizedValue() const
```

AST · строки 235–235

```
235 Возвращает NormalizedValue
```

<a id="sym-329451"></a>

## UMetaSoundLiteralViewModel_Float::GetDisplayValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 236 · function

```
float UMetaSoundLiteralViewModel_Float::GetDisplayValue() const
```

AST · строки 236–236

```
236 Возвращает DisplayValue
```

<a id="sym-329452"></a>

## UMetaSoundLiteralViewModel_Float::SetShowDisplayValues

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 238 · prototype

```
UE_API void UMetaSoundLiteralViewModel_Float::SetShowDisplayValues(bool bInIsShowingDisplayValues)
```

[Разбор связанной реализации](symbols-0330.md#sym-329324)

<a id="sym-329453"></a>

## UMetaSoundLiteralViewModel_Float::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 239 · prototype

```
UE_API void UMetaSoundLiteralViewModel_Float::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0330.md#sym-329325)

<a id="sym-329454"></a>

## UMetaSoundLiteralViewModel_Float::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 240 · prototype

```
UE_API void UMetaSoundLiteralViewModel_Float::SetSourceValue(float InSourceValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329326)

<a id="sym-329455"></a>

## UMetaSoundLiteralViewModel_Float::SetNormalizedValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 241 · prototype

```
UE_API void UMetaSoundLiteralViewModel_Float::SetNormalizedValue(float InNormalizedValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329327)

<a id="sym-329456"></a>

## UMetaSoundLiteralViewModel_Float::SetDisplayValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 242 · prototype

```
UE_API void UMetaSoundLiteralViewModel_Float::SetDisplayValue(float InDisplayValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329328)

<a id="sym-329457"></a>

## UMetaSoundLiteralViewModel_Float::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 244 · prototype

```
void UMetaSoundLiteralViewModel_Float::PostInitProperties()
```

[Разбор связанной реализации](symbols-0330.md#sym-329323)

<a id="sym-329458"></a>

## UMetaSoundLiteralViewModel_Float::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 247 · prototype

```
void UMetaSoundLiteralViewModel_Float::PostEditUndo()
```

[Разбор связанной реализации](symbols-0330.md#sym-329329)

<a id="sym-329459"></a>

## UMetaSoundLiteralViewModel_FloatArray::GetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 272 · function

```
const FMetasoundFrontendLiteral & UMetaSoundLiteralViewModel_FloatArray::GetLiteral() const
```

Границы Ctags · строки 272–272

```
272 Возвращает Literal
```

<a id="sym-329460"></a>

## UMetaSoundLiteralViewModel_FloatArray::GetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 273 · function

```
TArray<float> UMetaSoundLiteralViewModel_FloatArray::GetSourceValue() const
```

AST · строки 273–273

```
273 Возвращает SourceValue
```

<a id="sym-329461"></a>

## UMetaSoundLiteralViewModel_FloatArray::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 275 · prototype

```
UE_API void UMetaSoundLiteralViewModel_FloatArray::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0330.md#sym-329331)

<a id="sym-329462"></a>

## UMetaSoundLiteralViewModel_FloatArray::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 276 · prototype

```
UE_API void UMetaSoundLiteralViewModel_FloatArray::SetSourceValue(const TArray<float> & InSourceValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329332)

<a id="sym-329463"></a>

## UMetaSoundLiteralViewModel_FloatArray::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 278 · prototype

```
void UMetaSoundLiteralViewModel_FloatArray::PostInitProperties()
```

[Разбор связанной реализации](symbols-0330.md#sym-329330)

<a id="sym-329464"></a>

## UMetaSoundLiteralViewModel_FloatArray::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 281 · prototype

```
void UMetaSoundLiteralViewModel_FloatArray::PostEditUndo()
```

[Разбор связанной реализации](symbols-0330.md#sym-329333)

<a id="sym-329465"></a>

## UMetaSoundLiteralViewModel_String::GetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 303 · function

```
const FMetasoundFrontendLiteral & UMetaSoundLiteralViewModel_String::GetLiteral() const
```

Границы Ctags · строки 303–303

```
303 Возвращает Literal
```

<a id="sym-329466"></a>

## UMetaSoundLiteralViewModel_String::GetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 304 · function

```
FString UMetaSoundLiteralViewModel_String::GetSourceValue() const
```

AST · строки 304–304

```
304 Возвращает SourceValue
```

<a id="sym-329467"></a>

## UMetaSoundLiteralViewModel_String::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 306 · prototype

```
UE_API void UMetaSoundLiteralViewModel_String::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0330.md#sym-329335)

<a id="sym-329468"></a>

## UMetaSoundLiteralViewModel_String::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 307 · prototype

```
UE_API void UMetaSoundLiteralViewModel_String::SetSourceValue(const FString & InSourceValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329336)

<a id="sym-329469"></a>

## UMetaSoundLiteralViewModel_String::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 309 · prototype

```
void UMetaSoundLiteralViewModel_String::PostInitProperties()
```

[Разбор связанной реализации](symbols-0330.md#sym-329334)

<a id="sym-329470"></a>

## UMetaSoundLiteralViewModel_String::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 312 · prototype

```
void UMetaSoundLiteralViewModel_String::PostEditUndo()
```

[Разбор связанной реализации](symbols-0330.md#sym-329337)

<a id="sym-329471"></a>

## UMetaSoundLiteralViewModel_StringArray::GetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 334 · function

```
const FMetasoundFrontendLiteral & UMetaSoundLiteralViewModel_StringArray::GetLiteral() const
```

Границы Ctags · строки 334–334

```
334 Возвращает Literal
```

<a id="sym-329472"></a>

## UMetaSoundLiteralViewModel_StringArray::GetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 335 · function

```
TArray<FString> UMetaSoundLiteralViewModel_StringArray::GetSourceValue() const
```

AST · строки 335–335

```
335 Возвращает SourceValue
```

<a id="sym-329473"></a>

## UMetaSoundLiteralViewModel_StringArray::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 337 · prototype

```
UE_API void UMetaSoundLiteralViewModel_StringArray::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0330.md#sym-329339)

<a id="sym-329474"></a>

## UMetaSoundLiteralViewModel_StringArray::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 338 · prototype

```
UE_API void UMetaSoundLiteralViewModel_StringArray::SetSourceValue(const TArray<FString> & InSourceValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329340)

<a id="sym-329475"></a>

## UMetaSoundLiteralViewModel_StringArray::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 340 · prototype

```
void UMetaSoundLiteralViewModel_StringArray::PostInitProperties()
```

[Разбор связанной реализации](symbols-0330.md#sym-329338)

<a id="sym-329476"></a>

## UMetaSoundLiteralViewModel_StringArray::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 343 · prototype

```
void UMetaSoundLiteralViewModel_StringArray::PostEditUndo()
```

[Разбор связанной реализации](symbols-0330.md#sym-329341)

<a id="sym-329477"></a>

## UMetaSoundLiteralViewModel_Object::GetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 365 · function

```
const FMetasoundFrontendLiteral & UMetaSoundLiteralViewModel_Object::GetLiteral() const
```

Границы Ctags · строки 365–365

```
365 Возвращает Literal
```

<a id="sym-329478"></a>

## UMetaSoundLiteralViewModel_Object::GetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 366 · function

```
UObject * UMetaSoundLiteralViewModel_Object::GetSourceValue() const
```

Возвращает результат SourceValue.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 366–366

```
366 Возвращает SourceValue.Get()
```

<a id="sym-329479"></a>

## UMetaSoundLiteralViewModel_Object::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 368 · prototype

```
UE_API void UMetaSoundLiteralViewModel_Object::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0330.md#sym-329343)

<a id="sym-329480"></a>

## UMetaSoundLiteralViewModel_Object::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 369 · prototype

```
UE_API void UMetaSoundLiteralViewModel_Object::SetSourceValue(UObject * InSourceValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329344)

<a id="sym-329481"></a>

## UMetaSoundLiteralViewModel_Object::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 371 · prototype

```
void UMetaSoundLiteralViewModel_Object::PostInitProperties()
```

[Разбор связанной реализации](symbols-0330.md#sym-329342)

<a id="sym-329482"></a>

## UMetaSoundLiteralViewModel_Object::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 374 · prototype

```
void UMetaSoundLiteralViewModel_Object::PostEditUndo()
```

[Разбор связанной реализации](symbols-0330.md#sym-329345)

<a id="sym-329483"></a>

## UMetaSoundLiteralViewModel_ObjectArray::GetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 396 · function

```
const FMetasoundFrontendLiteral & UMetaSoundLiteralViewModel_ObjectArray::GetLiteral() const
```

Границы Ctags · строки 396–396

```
396 Возвращает Literal
```

<a id="sym-329484"></a>

## UMetaSoundLiteralViewModel_ObjectArray::GetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 397 · function

```
TArray<TObjectPtr<UObject>> UMetaSoundLiteralViewModel_ObjectArray::GetSourceValue() const
```

AST · строки 397–397

```
397 Возвращает SourceValue
```

<a id="sym-329485"></a>

## UMetaSoundLiteralViewModel_ObjectArray::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 399 · prototype

```
UE_API void UMetaSoundLiteralViewModel_ObjectArray::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0330.md#sym-329347)

<a id="sym-329486"></a>

## UMetaSoundLiteralViewModel_ObjectArray::SetSourceValue

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 400 · prototype

```
UE_API void UMetaSoundLiteralViewModel_ObjectArray::SetSourceValue(const TArray<TObjectPtr<UObject>> & InSourceValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329348)

<a id="sym-329487"></a>

## UMetaSoundLiteralViewModel_ObjectArray::PostInitProperties

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 402 · prototype

```
void UMetaSoundLiteralViewModel_ObjectArray::PostInitProperties()
```

[Разбор связанной реализации](symbols-0330.md#sym-329346)

<a id="sym-329488"></a>

## UMetaSoundLiteralViewModel_ObjectArray::PostEditUndo

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundLiteralViewModel.h, строка 405 · prototype

```
void UMetaSoundLiteralViewModel_ObjectArray::PostEditUndo()
```

[Разбор связанной реализации](symbols-0330.md#sym-329349)

<a id="sym-329489"></a>

## UMetaSoundViewModel::GetBuilderName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 39 · function

```
FString UMetaSoundViewModel::GetBuilderName() const
```

Возвращает результат Builder.GetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 39–39

```
39 Возвращает Builder.GetName()
```

<a id="sym-329490"></a>

## UMetaSoundViewModel::GetInputViewModels

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 43 · prototype

```
UE_API TArray<UMetaSoundInputViewModel * > UMetaSoundViewModel::GetInputViewModels() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329350)

Комментарий исходника

```
Contains MetaSound Input Viewmodels for each input of the initialized MetaSound.
```

<a id="sym-329491"></a>

## UMetaSoundViewModel::FindInputViewModel

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 47 · prototype

```
UE_API UMetaSoundInputViewModel * UMetaSoundViewModel::FindInputViewModel(const FName InputViewModelName) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329351)

Комментарий исходника

```
Returns the input viewmodel with the given name if it exists, else returns nullptr.
```

<a id="sym-329492"></a>

## UMetaSoundViewModel::GetOutputViewModels

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 51 · prototype

```
UE_API TArray<UMetaSoundOutputViewModel * > UMetaSoundViewModel::GetOutputViewModels() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329352)

Комментарий исходника

```
Contains MetaSound Output Viewmodels for each output of the initialized MetaSound.
```

<a id="sym-329493"></a>

## UMetaSoundViewModel::FindOutputViewModel

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 55 · prototype

```
UE_API UMetaSoundOutputViewModel * UMetaSoundViewModel::FindOutputViewModel(const FName OutputViewModelName) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329353)

Комментарий исходника

```
Returns the output viewmodel with the given name if it exists, else returns nullptr.
```

<a id="sym-329494"></a>

## UMetaSoundViewModel::InitializeMetaSound

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 59 · prototype

```
UE_API void UMetaSoundViewModel::InitializeMetaSound(const TScriptInterface<IMetaSoundDocumentInterface> InMetaSound)
```

[Разбор связанной реализации](symbols-0330.md#sym-329354)

Комментарий исходника

```
Initializes the viewmodel using the given MetaSound asset.
```

<a id="sym-329495"></a>

## UMetaSoundViewModel::Initialize

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 63 · prototype

```
UE_API void UMetaSoundViewModel::Initialize(UMetaSoundBuilderBase * InBuilder)
```

[Разбор связанной реализации](symbols-0330.md#sym-329355)

Комментарий исходника

```
Initializes the viewmodel using the given builder.
```

<a id="sym-329496"></a>

## UMetaSoundViewModel::Reset

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 67 · prototype

```
UE_API void UMetaSoundViewModel::Reset()
```

[Разбор связанной реализации](symbols-0330.md#sym-329356)

Комментарий исходника

```
Resets this MetaSoundViewModel instance to an uninitialized state.
```

<a id="sym-329497"></a>

## UMetaSoundViewModel::IsInitialized

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 69 · function

```
bool UMetaSoundViewModel::IsInitialized() const
```

AST · строки 69–69

```
69 Возвращает bIsInitialized
```

<a id="sym-329498"></a>

## UMetaSoundViewModel::IsPreset

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 70 · function

```
bool UMetaSoundViewModel::IsPreset() const
```

AST · строки 70–70

```
70 Возвращает bIsPreset
```

<a id="sym-329499"></a>

## UMetaSoundViewModel::SetIsInitialized

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 72 · prototype

```
UE_API void UMetaSoundViewModel::SetIsInitialized(const bool bInIsInitialized)
```

[Разбор связанной реализации](symbols-0330.md#sym-329357)

<a id="sym-329500"></a>

## UMetaSoundViewModel::SetInputName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 74 · prototype

```
UE_API void UMetaSoundViewModel::SetInputName(const FName & OldName,const FName & NewName) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329358)

<a id="sym-329501"></a>

## UMetaSoundViewModel::SetInputDataType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 75 · prototype

```
UE_API void UMetaSoundViewModel::SetInputDataType(const FName & InputName,const FName & DataType) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329359)

<a id="sym-329502"></a>

## UMetaSoundViewModel::SetInputDefaultLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 76 · prototype

```
UE_API void UMetaSoundViewModel::SetInputDefaultLiteral(const FName & InputName,const FMetasoundFrontendLiteral & DefaultLiteral) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329360)

<a id="sym-329503"></a>

## UMetaSoundViewModel::SetInputOverridesDefault

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 77 · prototype

```
UE_API void UMetaSoundViewModel::SetInputOverridesDefault(const FName & InputName,bool bOverridesDefault) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329361)

<a id="sym-329504"></a>

## UMetaSoundViewModel::SetInputIsConstructorPin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 78 · prototype

```
UE_API void UMetaSoundViewModel::SetInputIsConstructorPin(const FName & InputName,bool bIsConstructorPin) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329362)

<a id="sym-329505"></a>

## UMetaSoundViewModel::SetOutputName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 80 · prototype

```
UE_API void UMetaSoundViewModel::SetOutputName(const FName & OldName,const FName & NewName) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329363)

<a id="sym-329506"></a>

## UMetaSoundViewModel::SetOutputDataType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 81 · prototype

```
UE_API void UMetaSoundViewModel::SetOutputDataType(const FName & OutputName,const FName & DataType) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329364)

<a id="sym-329507"></a>

## UMetaSoundViewModel::SetOutputIsConstructorPin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 82 · prototype

```
UE_API void UMetaSoundViewModel::SetOutputIsConstructorPin(const FName & OutputName,bool bIsConstructorPin) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329365)

<a id="sym-329508"></a>

## UMetaSoundViewModel::OnInputAdded

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 85 · prototype

```
UE_API void UMetaSoundViewModel::OnInputAdded(FName VertexName,FName DataType)
```

[Разбор связанной реализации](symbols-0330.md#sym-329366)

<a id="sym-329509"></a>

## UMetaSoundViewModel::OnInputRemoved

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 87 · prototype

```
UE_API void UMetaSoundViewModel::OnInputRemoved(FName VertexName,FName DataType)
```

[Разбор связанной реализации](symbols-0330.md#sym-329367)

<a id="sym-329510"></a>

## UMetaSoundViewModel::OnInputNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 89 · prototype

```
UE_API void UMetaSoundViewModel::OnInputNameChanged(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-0330.md#sym-329368)

<a id="sym-329511"></a>

## UMetaSoundViewModel::OnInputDataTypeChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 91 · prototype

```
UE_API void UMetaSoundViewModel::OnInputDataTypeChanged(FName VertexName,FName DataType)
```

[Разбор связанной реализации](symbols-0330.md#sym-329369)

<a id="sym-329512"></a>

## UMetaSoundViewModel::OnInputDefaultChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 93 · prototype

```
UE_API void UMetaSoundViewModel::OnInputDefaultChanged(FName VertexName,FMetasoundFrontendLiteral LiteralValue,FName PageName,EMetaSoundLiteralChangeType ChangeType=EMetaSoundLiteralChangeType::Invalid)
```

[Разбор связанной реализации](symbols-0330.md#sym-329370)

<a id="sym-329513"></a>

## UMetaSoundViewModel::OnInputInheritsDefaultChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 95 · prototype

```
UE_API void UMetaSoundViewModel::OnInputInheritsDefaultChanged(FName VertexName,bool bInheritsDefault)
```

[Разбор связанной реализации](symbols-0330.md#sym-329371)

<a id="sym-329514"></a>

## UMetaSoundViewModel::OnInputIsConstructorPinChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 97 · prototype

```
UE_API void UMetaSoundViewModel::OnInputIsConstructorPinChanged(FName VertexName,bool bIsConstructorPin)
```

[Разбор связанной реализации](symbols-0330.md#sym-329372)

<a id="sym-329515"></a>

## UMetaSoundViewModel::OnOutputAdded

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 100 · prototype

```
UE_API void UMetaSoundViewModel::OnOutputAdded(FName VertexName,FName DataType)
```

[Разбор связанной реализации](symbols-0330.md#sym-329373)

<a id="sym-329516"></a>

## UMetaSoundViewModel::OnOutputRemoved

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 102 · prototype

```
UE_API void UMetaSoundViewModel::OnOutputRemoved(FName VertexName,FName DataType)
```

[Разбор связанной реализации](symbols-0330.md#sym-329374)

<a id="sym-329517"></a>

## UMetaSoundViewModel::OnOutputNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 104 · prototype

```
UE_API void UMetaSoundViewModel::OnOutputNameChanged(FName OldName,FName NewName)
```

[Разбор связанной реализации](symbols-0330.md#sym-329375)

<a id="sym-329518"></a>

## UMetaSoundViewModel::OnOutputDataTypeChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 106 · prototype

```
UE_API void UMetaSoundViewModel::OnOutputDataTypeChanged(FName VertexName,FName DataType)
```

[Разбор связанной реализации](symbols-0330.md#sym-329376)

<a id="sym-329519"></a>

## UMetaSoundViewModel::OnOutputIsConstructorPinChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 108 · prototype

```
UE_API void UMetaSoundViewModel::OnOutputIsConstructorPinChanged(FName VertexName,bool bIsConstructorPin)
```

[Разбор связанной реализации](symbols-0330.md#sym-329377)

<a id="sym-329520"></a>

## UMetaSoundViewModel::CreateMemberViewModels

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 111 · prototype

```
UE_API void UMetaSoundViewModel::CreateMemberViewModels()
```

[Разбор связанной реализации](symbols-0330.md#sym-329378)

<a id="sym-329521"></a>

## UMetaSoundViewModel::CreateInputViewModel

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 112 · prototype

```
UE_API UMetaSoundInputViewModel * UMetaSoundViewModel::CreateInputViewModel(const FMetasoundFrontendClassInput & InInput)
```

[Разбор связанной реализации](symbols-0330.md#sym-329379)

<a id="sym-329522"></a>

## UMetaSoundViewModel::CreateOutputViewModel

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 113 · prototype

```
UE_API UMetaSoundOutputViewModel * UMetaSoundViewModel::CreateOutputViewModel(const FMetasoundFrontendClassOutput & InOutput)
```

[Разбор связанной реализации](symbols-0330.md#sym-329380)

<a id="sym-329523"></a>

## UMetaSoundViewModel::GetInputViewModelClass

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 115 · prototype

```
TSubclassOf<UMetaSoundInputViewModel> UMetaSoundViewModel::GetInputViewModelClass() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329381)

<a id="sym-329524"></a>

## UMetaSoundViewModel::GetOutputViewModelClass

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 116 · prototype

```
TSubclassOf<UMetaSoundOutputViewModel> UMetaSoundViewModel::GetOutputViewModelClass() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329382)

<a id="sym-329525"></a>

## UMetaSoundInputViewModel::IsInitialized

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 171 · function

```
bool UMetaSoundInputViewModel::IsInitialized() const
```

AST · строки 171–171

```
171 Возвращает bIsInitialized
```

<a id="sym-329526"></a>

## UMetaSoundInputViewModel::GetInputName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 172 · function

```
FName UMetaSoundInputViewModel::GetInputName() const
```

AST · строки 172–172

```
172 Возвращает InputName
```

<a id="sym-329527"></a>

## UMetaSoundInputViewModel::GetDataType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 173 · function

```
FName UMetaSoundInputViewModel::GetDataType() const
```

AST · строки 173–173

```
173 Возвращает DataType
```

<a id="sym-329528"></a>

## UMetaSoundInputViewModel::IsArray

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 174 · function

```
bool UMetaSoundInputViewModel::IsArray() const
```

AST · строки 174–174

```
174 Возвращает DataType.ToString().EndsWith(METASOUND_DATA_TYPE_NAME_ARRAY_TYPE_SPECIFIER)
```

<a id="sym-329529"></a>

## UMetaSoundInputViewModel::IsConstructorPin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 175 · function

```
bool UMetaSoundInputViewModel::IsConstructorPin() const
```

AST · строки 175–175

```
175 Возвращает bIsConstructorPin
```

<a id="sym-329530"></a>

## UMetaSoundInputViewModel::GetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 176 · function

```
FMetasoundFrontendLiteral UMetaSoundInputViewModel::GetLiteral() const
```

AST · строки 176–176

```
176 Возвращает Literal
```

<a id="sym-329531"></a>

## UMetaSoundInputViewModel::GetLiteralType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 177 · function

```
EMetasoundFrontendLiteralType UMetaSoundInputViewModel::GetLiteralType() const
```

Возвращает результат Literal.GetType без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает Literal.GetType()
```

<a id="sym-329532"></a>

## UMetaSoundInputViewModel::OverridesDefault

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 178 · function

```
bool UMetaSoundInputViewModel::OverridesDefault() const
```

AST · строки 178–178

```
178 Возвращает bOverridesDefault
```

<a id="sym-329533"></a>

## UMetaSoundInputViewModel::SetIsInitialized

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 180 · prototype

```
UE_API void UMetaSoundInputViewModel::SetIsInitialized(const bool bInIsInitialized)
```

[Разбор связанной реализации](symbols-0330.md#sym-329383)

<a id="sym-329534"></a>

## UMetaSoundInputViewModel::SetInputName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 181 · prototype

```
UE_API void UMetaSoundInputViewModel::SetInputName(const FName & NewName)
```

[Разбор связанной реализации](symbols-0330.md#sym-329384)

<a id="sym-329535"></a>

## UMetaSoundInputViewModel::SetDataType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 182 · prototype

```
UE_API void UMetaSoundInputViewModel::SetDataType(const FName & InDataType)
```

[Разбор связанной реализации](symbols-0330.md#sym-329385)

<a id="sym-329536"></a>

## UMetaSoundInputViewModel::SetIsArray

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 183 · prototype

```
UE_API void UMetaSoundInputViewModel::SetIsArray(bool bInIsArray)
```

[Разбор связанной реализации](symbols-0330.md#sym-329386)

<a id="sym-329537"></a>

## UMetaSoundInputViewModel::SetIsConstructorPin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 184 · prototype

```
UE_API void UMetaSoundInputViewModel::SetIsConstructorPin(bool bInIsConstructorPin)
```

[Разбор связанной реализации](symbols-0330.md#sym-329387)

<a id="sym-329538"></a>

## UMetaSoundInputViewModel::SetLiteral

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 185 · prototype

```
UE_API void UMetaSoundInputViewModel::SetLiteral(const FMetasoundFrontendLiteral & InLiteral)
```

[Разбор связанной реализации](symbols-0330.md#sym-329388)

<a id="sym-329539"></a>

## UMetaSoundInputViewModel::SetOverridesDefault

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 186 · prototype

```
UE_API void UMetaSoundInputViewModel::SetOverridesDefault(bool bInOverridesDefaultValue)
```

[Разбор связанной реализации](symbols-0330.md#sym-329389)

<a id="sym-329540"></a>

## UMetaSoundInputViewModel::OnInputNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 188 · prototype

```
UE_API void UMetaSoundInputViewModel::OnInputNameChanged(const FName & NewName)
```

[Разбор связанной реализации](symbols-0330.md#sym-329390)

<a id="sym-329541"></a>

## UMetaSoundInputViewModel::OnInputDataTypeChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 189 · prototype

```
UE_API void UMetaSoundInputViewModel::OnInputDataTypeChanged(const FName & NewDataType)
```

[Разбор связанной реализации](symbols-0330.md#sym-329391)

<a id="sym-329542"></a>

## UMetaSoundInputViewModel::OnInputDefaultChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 190 · prototype

```
UE_API void UMetaSoundInputViewModel::OnInputDefaultChanged(const FMetasoundFrontendLiteral & LiteralValue,const FName & PageName,EMetaSoundLiteralChangeType ChangeType=EMetaSoundLiteralChangeType::Invalid)
```

[Разбор связанной реализации](symbols-0330.md#sym-329392)

<a id="sym-329543"></a>

## UMetaSoundInputViewModel::OnInputInheritsDefaultChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 191 · prototype

```
UE_API void UMetaSoundInputViewModel::OnInputInheritsDefaultChanged(const bool bInheritsDefault)
```

[Разбор связанной реализации](symbols-0330.md#sym-329393)

<a id="sym-329544"></a>

## UMetaSoundInputViewModel::OnInputIsConstructorPinChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 192 · prototype

```
UE_API void UMetaSoundInputViewModel::OnInputIsConstructorPinChanged(const bool bNewIsConstructorPin)
```

[Разбор связанной реализации](symbols-0330.md#sym-329394)

<a id="sym-329545"></a>

## UMetaSoundOutputViewModel::IsInitialized

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 226 · function

```
bool UMetaSoundOutputViewModel::IsInitialized() const
```

AST · строки 226–226

```
226 Возвращает bIsInitialized
```

<a id="sym-329546"></a>

## UMetaSoundOutputViewModel::GetOutputName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 227 · function

```
FName UMetaSoundOutputViewModel::GetOutputName() const
```

AST · строки 227–227

```
227 Возвращает OutputName
```

<a id="sym-329547"></a>

## UMetaSoundOutputViewModel::GetDataType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 228 · function

```
FName UMetaSoundOutputViewModel::GetDataType() const
```

AST · строки 228–228

```
228 Возвращает DataType
```

<a id="sym-329548"></a>

## UMetaSoundOutputViewModel::IsArray

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 229 · function

```
bool UMetaSoundOutputViewModel::IsArray() const
```

AST · строки 229–229

```
229 Возвращает DataType.ToString().EndsWith(METASOUND_DATA_TYPE_NAME_ARRAY_TYPE_SPECIFIER)
```

<a id="sym-329549"></a>

## UMetaSoundOutputViewModel::IsConstructorPin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 230 · function

```
bool UMetaSoundOutputViewModel::IsConstructorPin() const
```

AST · строки 230–230

```
230 Возвращает bIsConstructorPin
```

<a id="sym-329550"></a>

## UMetaSoundOutputViewModel::SetIsInitialized

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 232 · prototype

```
UE_API void UMetaSoundOutputViewModel::SetIsInitialized(const bool bInIsInitialized)
```

[Разбор связанной реализации](symbols-0330.md#sym-329395)

<a id="sym-329551"></a>

## UMetaSoundOutputViewModel::SetOutputName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 233 · prototype

```
UE_API void UMetaSoundOutputViewModel::SetOutputName(const FName & NewName) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329396)

<a id="sym-329552"></a>

## UMetaSoundOutputViewModel::SetDataType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 234 · prototype

```
UE_API void UMetaSoundOutputViewModel::SetDataType(const FName & InDataType)
```

[Разбор связанной реализации](symbols-0330.md#sym-329397)

<a id="sym-329553"></a>

## UMetaSoundOutputViewModel::SetIsArray

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 235 · prototype

```
UE_API void UMetaSoundOutputViewModel::SetIsArray(bool bInIsArray)
```

[Разбор связанной реализации](symbols-0330.md#sym-329398)

<a id="sym-329554"></a>

## UMetaSoundOutputViewModel::SetIsConstructorPin

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 236 · prototype

```
UE_API void UMetaSoundOutputViewModel::SetIsConstructorPin(bool bInIsConstructorPin)
```

[Разбор связанной реализации](symbols-0330.md#sym-329399)

<a id="sym-329555"></a>

## UMetaSoundOutputViewModel::OnOutputNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 238 · prototype

```
UE_API void UMetaSoundOutputViewModel::OnOutputNameChanged(const FName & NewName)
```

[Разбор связанной реализации](symbols-0330.md#sym-329400)

<a id="sym-329556"></a>

## UMetaSoundOutputViewModel::OnOutputDataTypeChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 239 · prototype

```
UE_API void UMetaSoundOutputViewModel::OnOutputDataTypeChanged(const FName & NewDataType)
```

[Разбор связанной реализации](symbols-0330.md#sym-329401)

<a id="sym-329557"></a>

## UMetaSoundOutputViewModel::OnOutputIsConstructorPinChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModel.h, строка 240 · prototype

```
UE_API void UMetaSoundOutputViewModel::OnOutputIsConstructorPinChanged(const bool bNewIsConstructorPin)
```

[Разбор связанной реализации](symbols-0330.md#sym-329402)

<a id="sym-329558"></a>

## TechAudioTools::MetaSound::GetAdjustedDataType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModelConversionFunctions.h, строка 17 · function

```
FName TechAudioTools::MetaSound::GetAdjustedDataType(const FName & DataType,const bool bIsArray)
```

AST · строки 17–37

```
19 Объявляет — const FString DataTypeString = DataType.ToString();
20 Если (bIsArray)
23   Если (!DataTypeString.EndsWith(METASOUND_DATA_TYPE_NAME_ARRAY_TYPE_SPECIFIER))
25     Возвращает FName(DataTypeString + METASOUND_DATA_TYPE_NAME_ARRAY_TYPE_SPECIFIER)
27   Возвращает DataType
29 Если (DataTypeString.EndsWith(METASOUND_DATA_TYPE_NAME_ARRAY_TYPE_SPECIFIER))
32   Объявляет — FString BaseDataType;
33   Вызывает DataTypeString.Split(TEXT(":"), &BaseDataType, nullptr)
34   Возвращает FName(BaseDataType)
36 Возвращает DataType
```

<a id="sym-329559"></a>

## UMetaSoundViewModelConversionFunctions::FindInputViewModelByName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModelConversionFunctions.h, строка 51 · prototype

```
UMetaSoundInputViewModel * UMetaSoundViewModelConversionFunctions::FindInputViewModelByName(const TArray<UMetaSoundInputViewModel * > & MetaSoundInputViewModels,const FName InputName)
```

[Разбор связанной реализации](symbols-0330.md#sym-329403)

Комментарий исходника

```
Searches the given array of MetaSoundInputViewModels for the specified input. Returns nullptr if unable to find a matching viewmodel.
```

<a id="sym-329560"></a>

## UMetaSoundViewModelConversionFunctions::FindOutputViewModelByName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModelConversionFunctions.h, строка 55 · prototype

```
UMetaSoundOutputViewModel * UMetaSoundViewModelConversionFunctions::FindOutputViewModelByName(const TArray<UMetaSoundOutputViewModel * > & MetaSoundOutputViewModels,const FName OutputName)
```

[Разбор связанной реализации](symbols-0330.md#sym-329404)

Комментарий исходника

```
Searches the given array of MetaSoundOutputViewModels for the specified output. Returns nullptr if unable to find a matching viewmodel.
```

<a id="sym-329561"></a>

## UMetaSoundViewModelConversionFunctions::GetLiteralValueAsText

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModelConversionFunctions.h, строка 59 · prototype

```
FText UMetaSoundViewModelConversionFunctions::GetLiteralValueAsText(const FMetasoundFrontendLiteral & Literal)
```

[Разбор связанной реализации](symbols-0330.md#sym-329405)

Комментарий исходника

```
Returns the value of the given MetaSound Literal as a text value.
```

<a id="sym-329562"></a>

## UMetaSoundViewModelConversionFunctions::IsInterfaceMember

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModelConversionFunctions.h, строка 63 · prototype

```
bool UMetaSoundViewModelConversionFunctions::IsInterfaceMember(const FName & MemberName,bool bInvert=false)
```

[Разбор связанной реализации](symbols-0330.md#sym-329406)

Комментарий исходника

```
Checks whether the given member name belongs to a registered MetaSound interface.
```

<a id="sym-329563"></a>

## UMetaSoundViewModelConversionFunctions::IsArrayType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModelConversionFunctions.h, строка 67 · prototype

```
bool UMetaSoundViewModelConversionFunctions::IsArrayType(const FName & DataType,bool bInvert=false)
```

[Разбор связанной реализации](symbols-0330.md#sym-329407)

Комментарий исходника

```
Returns true if the given MetaSound data type is registered and can be used as an array type.
```

<a id="sym-329564"></a>

## UMetaSoundViewModelConversionFunctions::IsConstructorType

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSound/Public/ViewModels/MetaSoundViewModelConversionFunctions.h, строка 71 · prototype

```
bool UMetaSoundViewModelConversionFunctions::IsConstructorType(const FName & DataType,bool bInvert=false)
```

[Разбор связанной реализации](symbols-0330.md#sym-329408)

Комментарий исходника

```
Returns true if the given MetaSound data type is registered and can be used for constructor pins.
```

<a id="sym-329565"></a>

## UMetaSoundEditorViewModel::InitializeMetaSound

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 18 · function

```
void UMetaSoundEditorViewModel::InitializeMetaSound(const TScriptInterface<IMetaSoundDocumentInterface> InMetaSound)
```

AST · строки 18–28

```
20 Если (!InMetaSound)
22   Вызывает Reset()
23   Завершает вызов без значения
26 Записывает в Builder значение &Metasound::Engine::FDocumentBuilderRegistry::GetChecked().FindOrBeginBuilding(*InMetaSound.GetObject(), true)
27 Вызывает Initialize(Builder)
```

<a id="sym-329566"></a>

## UMetaSoundEditorViewModel::Initialize

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 30 · function

```
void UMetaSoundEditorViewModel::Initialize(UMetaSoundBuilderBase * InBuilder)
```

AST · строки 30–52

```
32 Вызывает Reset()
34 Вызывает Super::Initialize(InBuilder)
36 Если (!InBuilder)
38   Завершает вызов без значения
41 Объявляет — const FMetaSoundFrontendDocumentBuilder& DocumentBuilder = InBuilder->GetConstBuilder();
42 Объявляет — const FMetasoundFrontendDocument& FrontendDocument = DocumentBuilder.GetConstDocumentChecked();
44 Вызывает OnDisplayNameChanged(FrontendDocument.RootGraph.Metadata.GetDisplayName())
45 Вызывает OnDescriptionChanged(FrontendDocument.RootGraph.Metadata.GetDescription())
46 Вызывает OnAuthorChanged(FrontendDocument.RootGraph.Metadata.GetAuthor())
47 Вызывает OnKeywordsChanged(FrontendDocument.RootGraph.Metadata.GetKeywords())
48 Вызывает OnCategoryHierarchyChanged(FrontendDocument.RootGraph.Metadata.GetCategoryHierarchy())
49 Вызывает OnIsDeprecatedChanged(EnumHasAllFlags(FrontendDocument.RootGraph.Metadata.GetAccessFlags(), EMetasoundFrontendClassAccessFlags::Deprecated))
51 Вызывает BindDelegates()
```

<a id="sym-329567"></a>

## UMetaSoundEditorViewModel::Reset

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 54 · function

```
void UMetaSoundEditorViewModel::Reset()
```

AST · строки 54–66

```
56 Вызывает Super::Reset()
58 Вызывает UE_MVVM_SET_PROPERTY_VALUE(DisplayName, FText())
59 Вызывает UE_MVVM_SET_PROPERTY_VALUE(Description, FText())
60 Вызывает UE_MVVM_SET_PROPERTY_VALUE(Author, FString())
61 Вызывает UE_MVVM_SET_PROPERTY_VALUE(Keywords, TArray<FText>())
62 Вызывает UE_MVVM_SET_PROPERTY_VALUE(CategoryHierarchy, TArray<FText>())
63 Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsDeprecated, false)
65 Вызывает UnbindDelegates()
```

<a id="sym-329568"></a>

## UMetaSoundEditorViewModel::SetMetaSoundDisplayName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 68 · function

```
void UMetaSoundEditorViewModel::SetMetaSoundDisplayName(const FText & InDisplayName)
```

AST · строки 68–75

```
70 Если (Builder && UE_MVVM_SET_PROPERTY_VALUE(DisplayName, InDisplayName))
72   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
73   Вызывает DocumentBuilder.SetDisplayName(InDisplayName)
```

<a id="sym-329569"></a>

## UMetaSoundEditorViewModel::SetMetaSoundDescription

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 77 · function

```
void UMetaSoundEditorViewModel::SetMetaSoundDescription(const FText & InDescription)
```

AST · строки 77–84

```
79 Если (Builder && UE_MVVM_SET_PROPERTY_VALUE(Description, InDescription))
81   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
82   Вызывает DocumentBuilder.SetDescription(InDescription)
```

<a id="sym-329570"></a>

## UMetaSoundEditorViewModel::SetAuthor

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 86 · function

```
void UMetaSoundEditorViewModel::SetAuthor(const FString & InAuthor)
```

AST · строки 86–93

```
88 Если (Builder && UE_MVVM_SET_PROPERTY_VALUE(Author, InAuthor))
90   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
91   Вызывает DocumentBuilder.SetAuthor(InAuthor)
```

<a id="sym-329571"></a>

## UMetaSoundEditorViewModel::SetKeywords

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 95 · function

```
void UMetaSoundEditorViewModel::SetKeywords(const TArray<FText> & InKeywords)
```

AST · строки 95–102

```
97 Если (Builder && UE_MVVM_SET_PROPERTY_VALUE(Keywords, InKeywords))
99   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
100   Вызывает DocumentBuilder.SetKeywords(InKeywords)
```

<a id="sym-329572"></a>

## UMetaSoundEditorViewModel::SetCategoryHierarchy

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 104 · function

```
void UMetaSoundEditorViewModel::SetCategoryHierarchy(const TArray<FText> & InCategoryHierarchy)
```

AST · строки 104–111

```
106 Если (Builder && UE_MVVM_SET_PROPERTY_VALUE(CategoryHierarchy, InCategoryHierarchy))
108   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
109   Вызывает DocumentBuilder.SetCategoryHierarchy(InCategoryHierarchy)
```

<a id="sym-329573"></a>

## UMetaSoundEditorViewModel::SetIsDeprecated

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 113 · function

```
void UMetaSoundEditorViewModel::SetIsDeprecated(const bool bInIsDeprecated)
```

AST · строки 113–127

```
115 Если (Builder && UE_MVVM_SET_PROPERTY_VALUE(bIsDeprecated, bInIsDeprecated))
117   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
118   Если (bInIsDeprecated)
120     Вызывает DocumentBuilder.AddAccessFlags(EMetasoundFrontendClassAccessFlags::Deprecated)
122   Иначе
124     Вызывает DocumentBuilder.RemoveAccessFlags(EMetasoundFrontendClassAccessFlags::Deprecated)
```

<a id="sym-329574"></a>

## UMetaSoundEditorViewModel::SetInputDisplayName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 129 · function

```
void UMetaSoundEditorViewModel::SetInputDisplayName(const FName & InputName,const FText & InDisplayName) const
```

AST · строки 129–136

```
131 Если (Builder)
133   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
134   Вызывает DocumentBuilder.SetGraphInputDisplayName(InputName, InDisplayName)
```

<a id="sym-329575"></a>

## UMetaSoundEditorViewModel::SetInputDescription

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 138 · function

```
void UMetaSoundEditorViewModel::SetInputDescription(const FName & InputName,const FText & InDescription) const
```

AST · строки 138–145

```
140 Если (Builder)
142   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
143   Вызывает DocumentBuilder.SetGraphInputDescription(InputName, InDescription)
```

<a id="sym-329576"></a>

## UMetaSoundEditorViewModel::SetInputSortOrderIndex

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 147 · function

```
void UMetaSoundEditorViewModel::SetInputSortOrderIndex(const FName & InputName,const int32 InSortOrderIndex) const
```

AST · строки 147–154

```
149 Если (Builder)
151   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
152   Вызывает DocumentBuilder.SetGraphInputSortOrderIndex(InputName, InSortOrderIndex)
```

<a id="sym-329577"></a>

## UMetaSoundEditorViewModel::SetInputIsAdvancedDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 156 · function

```
void UMetaSoundEditorViewModel::SetInputIsAdvancedDisplay(const FName & InputName,const bool bInIsAdvancedDisplay) const
```

AST · строки 156–163

```
158 Если (Builder)
160   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
161   Вызывает DocumentBuilder.SetGraphInputAdvancedDisplay(InputName, bInIsAdvancedDisplay)
```

<a id="sym-329578"></a>

## UMetaSoundEditorViewModel::SetOutputDisplayName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 165 · function

```
void UMetaSoundEditorViewModel::SetOutputDisplayName(const FName & OutputName,const FText & InDisplayName) const
```

AST · строки 165–172

```
167 Если (Builder)
169   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
170   Вызывает DocumentBuilder.SetGraphOutputDisplayName(OutputName, InDisplayName)
```

<a id="sym-329579"></a>

## UMetaSoundEditorViewModel::SetOutputDescription

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 174 · function

```
void UMetaSoundEditorViewModel::SetOutputDescription(const FName & OutputName,const FText & InDescription) const
```

AST · строки 174–181

```
176 Если (Builder)
178   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
179   Вызывает DocumentBuilder.SetGraphOutputDescription(OutputName, InDescription)
```

<a id="sym-329580"></a>

## UMetaSoundEditorViewModel::SetOutputSortOrderIndex

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 183 · function

```
void UMetaSoundEditorViewModel::SetOutputSortOrderIndex(const FName & OutputName,const int32 InSortOrderIndex) const
```

AST · строки 183–190

```
185 Если (Builder)
187   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
188   Вызывает DocumentBuilder.SetGraphOutputSortOrderIndex(OutputName, InSortOrderIndex)
```

<a id="sym-329581"></a>

## UMetaSoundEditorViewModel::SetOutputIsAdvancedDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 192 · function

```
void UMetaSoundEditorViewModel::SetOutputIsAdvancedDisplay(const FName & OutputName,const bool bInIsAdvancedDisplay) const
```

AST · строки 192–199

```
194 Если (Builder)
196   Объявляет — FMetaSoundFrontendDocumentBuilder& DocumentBuilder = Builder->GetBuilder();
197   Вызывает DocumentBuilder.SetGraphOutputAdvancedDisplay(OutputName, bInIsAdvancedDisplay)
```

<a id="sym-329582"></a>

## UMetaSoundEditorViewModel::OnGraphInputDefaultChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 201 · function

```
void UMetaSoundEditorViewModel::OnGraphInputDefaultChanged(const FGraphInputDefaultChangedArgs & Args)
```

AST · строки 201–207

```
203 Если (UMetaSoundInputViewModel* InputViewModel = InputViewModels.FindRef(Args.InputName))
205   Вызывает InputViewModel->OnInputDefaultChanged(Args.Literal, Args.PageName, Args.ChangeType)
```

<a id="sym-329583"></a>

## UMetaSoundEditorViewModel::OnInputDisplayNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 209 · function

```
void UMetaSoundEditorViewModel::OnInputDisplayNameChanged(const FName InputName,const FText InDisplayName)
```

AST · строки 209–215

```
211 Если (UMetaSoundInputEditorViewModel* InputEditorViewModel = Cast<UMetaSoundInputEditorViewModel>(InputViewModels.FindRef(InputName)))
213   Вызывает InputEditorViewModel->OnInputDisplayNameChanged(InDisplayName)
```

<a id="sym-329584"></a>

## UMetaSoundEditorViewModel::OnInputDescriptionChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 217 · function

```
void UMetaSoundEditorViewModel::OnInputDescriptionChanged(const FName InputName,FText InDescription)
```

AST · строки 217–223

```
219 Если (UMetaSoundInputEditorViewModel* InputEditorViewModel = Cast<UMetaSoundInputEditorViewModel>(InputViewModels.FindRef(InputName)))
221   Вызывает InputEditorViewModel->OnInputDescriptionChanged(InDescription)
```

<a id="sym-329585"></a>

## UMetaSoundEditorViewModel::OnInputSortOrderIndexChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 225 · function

```
void UMetaSoundEditorViewModel::OnInputSortOrderIndexChanged(const FName InputName,const int32 InSortOrderIndex)
```

AST · строки 225–231

```
227 Если (UMetaSoundInputEditorViewModel* InputEditorViewModel = Cast<UMetaSoundInputEditorViewModel>(InputViewModels.FindRef(InputName)))
229   Вызывает InputEditorViewModel->OnInputSortOrderIndexChanged(InSortOrderIndex)
```

<a id="sym-329586"></a>

## UMetaSoundEditorViewModel::OnInputIsAdvancedDisplayChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 233 · function

```
void UMetaSoundEditorViewModel::OnInputIsAdvancedDisplayChanged(const FName InputName,const bool bInIsAdvancedDisplay)
```

AST · строки 233–239

```
235 Если (UMetaSoundInputEditorViewModel* InputEditorViewModel = Cast<UMetaSoundInputEditorViewModel>(InputViewModels.FindRef(InputName)))
237   Вызывает InputEditorViewModel->OnInputIsAdvancedDisplayChanged(bInIsAdvancedDisplay)
```

<a id="sym-329587"></a>

## UMetaSoundEditorViewModel::OnOutputDisplayNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 241 · function

```
void UMetaSoundEditorViewModel::OnOutputDisplayNameChanged(const FName OutputName,const FText NewName)
```

AST · строки 241–247

```
243 Если (UMetaSoundOutputEditorViewModel* OutputEditorViewModel = Cast<UMetaSoundOutputEditorViewModel>(OutputViewModels.FindRef(OutputName)))
245   Вызывает OutputEditorViewModel->OnOutputDisplayNameChanged(NewName)
```

<a id="sym-329588"></a>

## UMetaSoundEditorViewModel::OnOutputDescriptionChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 249 · function

```
void UMetaSoundEditorViewModel::OnOutputDescriptionChanged(const FName OutputName,const FText InDescription)
```

AST · строки 249–255

```
251 Если (UMetaSoundOutputEditorViewModel* OutputEditorViewModel = Cast<UMetaSoundOutputEditorViewModel>(OutputViewModels.FindRef(OutputName)))
253   Вызывает OutputEditorViewModel->OnOutputDescriptionChanged(InDescription)
```

<a id="sym-329589"></a>

## UMetaSoundEditorViewModel::OnOutputSortOrderIndexChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 257 · function

```
void UMetaSoundEditorViewModel::OnOutputSortOrderIndexChanged(const FName OutputName,const int32 InSortOrderIndex)
```

AST · строки 257–263

```
259 Если (UMetaSoundOutputEditorViewModel* OutputEditorViewModel = Cast<UMetaSoundOutputEditorViewModel>(OutputViewModels.FindRef(OutputName)))
261   Вызывает OutputEditorViewModel->OnOutputSortOrderIndexChanged(InSortOrderIndex)
```

<a id="sym-329590"></a>

## UMetaSoundEditorViewModel::OnOutputIsAdvancedDisplayChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 265 · function

```
void UMetaSoundEditorViewModel::OnOutputIsAdvancedDisplayChanged(const FName OutputName,const bool bInIsAdvancedDisplay)
```

AST · строки 265–271

```
267 Если (UMetaSoundOutputEditorViewModel* OutputEditorViewModel = Cast<UMetaSoundOutputEditorViewModel>(OutputViewModels.FindRef(OutputName)))
269   Вызывает OutputEditorViewModel->OnOutputIsAdvancedDisplayChanged(bInIsAdvancedDisplay)
```

<a id="sym-329591"></a>

## UMetaSoundEditorViewModel::CreateInputViewModel

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 273 · function

```
UMetaSoundInputViewModel * UMetaSoundEditorViewModel::CreateInputViewModel(const FMetasoundFrontendClassInput & InInput)
```

AST · строки 273–286

```
275 Если (UMetaSoundInputEditorViewModel* InputEditorViewModel = Cast<UMetaSoundInputEditorViewModel>(Super::CreateInputViewModel(InInput)))
277   Вызывает InputEditorViewModel->OnInputDisplayNameChanged(InInput.Metadata.GetDisplayName())
278   Вызывает InputEditorViewModel->OnInputDescriptionChanged(InInput.Metadata.GetDescription())
279   Вызывает InputEditorViewModel->OnInputSortOrderIndexChanged(InInput.Metadata.SortOrderIndex)
280   Вызывает InputEditorViewModel->OnInputIsAdvancedDisplayChanged(InInput.Metadata.bIsAdvancedDisplay)
282   Возвращает InputEditorViewModel
285 Возвращает nullptr
```

<a id="sym-329592"></a>

## UMetaSoundEditorViewModel::CreateOutputViewModel

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 288 · function

```
UMetaSoundOutputViewModel * UMetaSoundEditorViewModel::CreateOutputViewModel(const FMetasoundFrontendClassOutput & InOutput)
```

AST · строки 288–301

```
290 Если (UMetaSoundOutputEditorViewModel* OutputEditorViewModel = Cast<UMetaSoundOutputEditorViewModel>(Super::CreateOutputViewModel(InOutput)))
292   Вызывает OutputEditorViewModel->OnOutputDisplayNameChanged(InOutput.Metadata.GetDisplayName())
293   Вызывает OutputEditorViewModel->OnOutputDescriptionChanged(InOutput.Metadata.GetDescription())
294   Вызывает OutputEditorViewModel->OnOutputSortOrderIndexChanged(InOutput.Metadata.SortOrderIndex)
295   Вызывает OutputEditorViewModel->OnOutputIsAdvancedDisplayChanged(InOutput.Metadata.bIsAdvancedDisplay)
297   Возвращает OutputEditorViewModel
300 Возвращает nullptr
```

<a id="sym-329593"></a>

## UMetaSoundEditorViewModel::GetInputViewModelClass

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 303 · function

```
TSubclassOf<UMetaSoundInputViewModel> UMetaSoundEditorViewModel::GetInputViewModelClass() const
```

Возвращает результат UMetaSoundInputEditorViewModel::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 303–306

```
305 Возвращает UMetaSoundInputEditorViewModel::StaticClass()
```

<a id="sym-329594"></a>

## UMetaSoundEditorViewModel::GetOutputViewModelClass

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 308 · function

```
TSubclassOf<UMetaSoundOutputViewModel> UMetaSoundEditorViewModel::GetOutputViewModelClass() const
```

Возвращает результат UMetaSoundOutputEditorViewModel::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 308–311

```
310 Возвращает UMetaSoundOutputEditorViewModel::StaticClass()
```

<a id="sym-329595"></a>

## UMetaSoundEditorViewModel::BindDelegates

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 313 · function

```
void UMetaSoundEditorViewModel::BindDelegates()
```

AST · строки 313–374

```
315 Если (!Builder)
317   Вызывает UE_LOGFMT(LogTechAudioTools, Log, "Could not bind MetaSoundViewModel delegates. Builder was null.")
318   Вызывает SetIsInitialized(false)
319   Завершает вызов без значения
322 Объявляет — UMetaSoundEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UMetaSoundEditorSubsystem>();
323 Если (!EditorSubsystem)
325   Вызывает UE_LOGFMT(LogTechAudioTools, Log, "Could not bind MetaSoundViewModel delegates. Unable to locate MetaSound Editor Subsystem.")
326   Вызывает SetIsInitialized(false)
327   Завершает вызов без значения
330 Объявляет — EMetaSoundBuilderResult Result;
331 Записывает в BuilderListener значение EditorSubsystem->AddBuilderDelegateListener(Builder, Result)
333 Если (Result != EMetaSoundBuilderResult::Succeeded)
335   Вызывает UE_LOGFMT(LogTechAudioTools, Warning, "Could not bind MetaSoundViewModel delegates. Failed to create BuilderListener.")
336   Вызывает SetIsInitialized(false)
337   Завершает вызов без значения
340 Если (BuilderListener)
342   Вызывает BuilderListener->OnGraphInputAddedDelegate.AddDynamic(this, &UMetaSoundViewModel::OnInputAdded)
343   Вызывает BuilderListener->OnRemovingGraphInputDelegate.AddDynamic(this, &UMetaSoundViewModel::OnInputRemoved)
344   Вызывает BuilderListener->OnGraphInputNameChangedDelegate.AddDynamic(this, &UMetaSoundViewModel::OnInputNameChanged)
345   Вызывает BuilderListener->OnGraphInputDataTypeChangedDelegate.AddDynamic(this, &UMetaSoundViewModel::OnInputDataTypeChanged)
346   Вызывает BuilderListener->OnGraphInputDefaultChangedWithArgsDelegate.AddDynamic(this, &ThisClass::OnGraphInputDefaultChanged)
347   Вызывает BuilderListener->OnGraphInputInheritsDefaultChangedDelegate.AddDynamic(this, &UMetaSoundViewModel::OnInputInheritsDefaultChanged)
348   Вызывает BuilderListener->OnGraphInputIsConstructorPinChangedDelegate.AddDynamic(this, &UMetaSoundViewModel::OnInputIsConstructorPinChanged)
350   Вызывает BuilderListener->OnGraphOutputAddedDelegate.AddDynamic(this, &UMetaSoundViewModel::OnOutputAdded)
351   Вызывает BuilderListener->OnRemovingGraphOutputDelegate.AddDynamic(this, &UMetaSoundViewModel::OnOutputRemoved)
352   Вызывает BuilderListener->OnGraphOutputNameChangedDelegate.AddDynamic(this, &UMetaSoundViewModel::OnOutputNameChanged)
353   Вызывает BuilderListener->OnGraphOutputDataTypeChangedDelegate.AddDynamic(this, &UMetaSoundViewModel::OnOutputDataTypeChanged)
354   Вызывает BuilderListener->OnGraphOutputIsConstructorPinChangedDelegate.AddDynamic(this, &UMetaSoundViewModel::OnOutputIsConstructorPinChanged)
357   Вызывает BuilderListener->OnDocumentDisplayNameChangedDelegate.AddDynamic(this, &ThisClass::OnDisplayNameChanged)
358   Вызывает BuilderListener->OnDocumentDescriptionChangedDelegate.AddDynamic(this, &ThisClass::OnDescriptionChanged)
359   Вызывает BuilderListener->OnDocumentAuthorChangedDelegate.AddDynamic(this, &ThisClass::OnAuthorChanged)
360   Вызывает BuilderListener->OnDocumentKeywordsChangedDelegate.AddDynamic(this, &ThisClass::OnKeywordsChanged)
361   Вызывает BuilderListener->OnDocumentCategoryHierarchyChangedDelegate.AddDynamic(this, &ThisClass::OnCategoryHierarchyChanged)
362   Вызывает BuilderListener->OnDocumentIsDeprecatedChangedDelegate.AddDynamic(this, &ThisClass::OnIsDeprecatedChanged)
364   Вызывает BuilderListener->OnGraphInputDisplayNameChangedDelegate.AddDynamic(this, &ThisClass::OnInputDisplayNameChanged)
365   Вызывает BuilderListener->OnGraphInputDescriptionChangedDelegate.AddDynamic(this, &ThisClass::OnInputDescriptionChanged)
366   Вызывает BuilderListener->OnGraphInputSortOrderIndexChangedDelegate.AddDynamic(this, &ThisClass::OnInputSortOrderIndexChanged)
367   Вызывает BuilderListener->OnGraphInputIsAdvancedDisplayChangedDelegate.AddDynamic(this, &ThisClass::OnInputIsAdvancedDisplayChanged)
369   Вызывает BuilderListener->OnGraphOutputDisplayNameChangedDelegate.AddDynamic(this, &ThisClass::OnOutputDisplayNameChanged)
370   Вызывает BuilderListener->OnGraphOutputDescriptionChangedDelegate.AddDynamic(this, &ThisClass::OnOutputDescriptionChanged)
371   Вызывает BuilderListener->OnGraphOutputSortOrderIndexChangedDelegate.AddDynamic(this, &ThisClass::OnOutputSortOrderIndexChanged)
372   Вызывает BuilderListener->OnGraphOutputIsAdvancedDisplayChangedDelegate.AddDynamic(this, &ThisClass::OnOutputIsAdvancedDisplayChanged)
```

<a id="sym-329596"></a>

## UMetaSoundEditorViewModel::UnbindDelegates

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 376 · function

```
void UMetaSoundEditorViewModel::UnbindDelegates()
```

AST · строки 376–383

```
378 Если (BuilderListener)
380   Вызывает BuilderListener->RemoveAllDelegates()
381   Записывает в BuilderListener значение nullptr
```

<a id="sym-329597"></a>

## UMetaSoundInputEditorViewModel::SetInputDisplayName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 385 · function

```
void UMetaSoundInputEditorViewModel::SetInputDisplayName(const FText & InDisplayName)
```

AST · строки 385–394

```
387 Если (UE_MVVM_SET_PROPERTY_VALUE(InputDisplayName, InDisplayName))
389   Если (const UMetaSoundEditorViewModel* MetaSoundEditorViewModel = Cast<UMetaSoundEditorViewModel>(GetOuter()))
391     Вызывает MetaSoundEditorViewModel->SetInputDisplayName(InputName, InDisplayName)
```

<a id="sym-329598"></a>

## UMetaSoundInputEditorViewModel::SetInputDescription

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 396 · function

```
void UMetaSoundInputEditorViewModel::SetInputDescription(const FText & InDescription)
```

AST · строки 396–405

```
398 Если (UE_MVVM_SET_PROPERTY_VALUE(InputDescription, InDescription))
400   Если (const UMetaSoundEditorViewModel* MetaSoundEditorViewModel = Cast<UMetaSoundEditorViewModel>(GetOuter()))
402     Вызывает MetaSoundEditorViewModel->SetInputDescription(InputName, InDescription)
```

<a id="sym-329599"></a>

## UMetaSoundInputEditorViewModel::SetSortOrderIndex

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 407 · function

```
void UMetaSoundInputEditorViewModel::SetSortOrderIndex(const int32 InSortOrderIndex)
```

AST · строки 407–416

```
409 Если (UE_MVVM_SET_PROPERTY_VALUE(SortOrderIndex, InSortOrderIndex))
411   Если (const UMetaSoundEditorViewModel* MetaSoundEditorViewModel = Cast<UMetaSoundEditorViewModel>(GetOuter()))
413     Вызывает MetaSoundEditorViewModel->SetInputSortOrderIndex(InputName, InSortOrderIndex)
```

<a id="sym-329600"></a>

## UMetaSoundInputEditorViewModel::SetIsAdvancedDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 418 · function

```
void UMetaSoundInputEditorViewModel::SetIsAdvancedDisplay(const bool bInIsAdvancedDisplay)
```

AST · строки 418–427

```
420 Если (UE_MVVM_SET_PROPERTY_VALUE(bIsAdvancedDisplay, bInIsAdvancedDisplay))
422   Если (const UMetaSoundEditorViewModel* MetaSoundEditorViewModel = Cast<UMetaSoundEditorViewModel>(GetOuter()))
424     Вызывает MetaSoundEditorViewModel->SetInputIsAdvancedDisplay(InputName, bInIsAdvancedDisplay)
```

<a id="sym-329601"></a>

## UMetaSoundOutputEditorViewModel::SetOutputDisplayName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 429 · function

```
void UMetaSoundOutputEditorViewModel::SetOutputDisplayName(const FText & InDisplayName)
```

AST · строки 429–438

```
431 Если (UE_MVVM_SET_PROPERTY_VALUE(OutputDisplayName, InDisplayName))
433   Если (const UMetaSoundEditorViewModel* MetaSoundEditorViewModel = Cast<UMetaSoundEditorViewModel>(GetOuter()))
435     Вызывает MetaSoundEditorViewModel->SetOutputDisplayName(OutputName, InDisplayName)
```

<a id="sym-329602"></a>

## UMetaSoundOutputEditorViewModel::SetOutputDescription

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 440 · function

```
void UMetaSoundOutputEditorViewModel::SetOutputDescription(const FText & InDescription)
```

AST · строки 440–449

```
442 Если (UE_MVVM_SET_PROPERTY_VALUE(OutputDescription, InDescription))
444   Если (const UMetaSoundEditorViewModel* MetaSoundEditorViewModel = Cast<UMetaSoundEditorViewModel>(GetOuter()))
446     Вызывает MetaSoundEditorViewModel->SetOutputDescription(OutputName, InDescription)
```

<a id="sym-329603"></a>

## UMetaSoundOutputEditorViewModel::SetSortOrderIndex

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 451 · function

```
void UMetaSoundOutputEditorViewModel::SetSortOrderIndex(const int32 InSortOrderIndex)
```

AST · строки 451–460

```
453 Если (UE_MVVM_SET_PROPERTY_VALUE(SortOrderIndex, InSortOrderIndex))
455   Если (const UMetaSoundEditorViewModel* MetaSoundEditorViewModel = Cast<UMetaSoundEditorViewModel>(GetOuter()))
457     Вызывает MetaSoundEditorViewModel->SetOutputSortOrderIndex(OutputName, InSortOrderIndex)
```

<a id="sym-329604"></a>

## UMetaSoundOutputEditorViewModel::SetIsAdvancedDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModel.cpp, строка 462 · function

```
void UMetaSoundOutputEditorViewModel::SetIsAdvancedDisplay(const bool bInIsAdvancedDisplay)
```

AST · строки 462–471

```
464 Если (UE_MVVM_SET_PROPERTY_VALUE(bIsAdvancedDisplay, bInIsAdvancedDisplay))
466   Если (const UMetaSoundEditorViewModel* MetaSoundEditorViewModel = Cast<UMetaSoundEditorViewModel>(GetOuter()))
468     Вызывает MetaSoundEditorViewModel->SetOutputIsAdvancedDisplay(OutputName, bInIsAdvancedDisplay)
```

<a id="sym-329605"></a>

## UMetaSoundEditorViewModelConversionFunctions::IsEditorOnly

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModelConversionFunctions.cpp, строка 15 · function

```
bool UMetaSoundEditorViewModelConversionFunctions::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 15–18

```
17 Возвращает true
```

<a id="sym-329606"></a>

## UMetaSoundEditorViewModelConversionFunctions::GetWorld

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModelConversionFunctions.cpp, строка 20 · function

```
UWorld * UMetaSoundEditorViewModelConversionFunctions::GetWorld() const
```

AST · строки 20–28

```
22 Если (HasAllFlags(RF_ClassDefaultObject))
24   Возвращает nullptr
27 Возвращает GEditor ? GEditor->GetEditorWorldContext(false).World() : nullptr
```

<a id="sym-329607"></a>

## UMetaSoundEditorViewModelConversionFunctions::GetMetaSoundDataTypePinColor

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Private/ViewModels/MetaSoundEditorViewModelConversionFunctions.cpp, строка 30 · function

```
FLinearColor UMetaSoundEditorViewModelConversionFunctions::GetMetaSoundDataTypePinColor(const FName & DataType)
```

AST · строки 30–44

```
32 Объявляет — using namespace Metasound::Editor;
34 Объявляет — IMetasoundEditorModule& MetaSoundEditorModule = FModuleManager::GetModuleChecked<IMetasoundEditorModule>(IMetasoundEditorModule::ModuleName);
35 Если (const FEdGraphPinType* PinType = MetaSoundEditorModule.GetGraphPanelPinFactory()->FindPinType(DataType))
37   Если (const UMetasoundEditorGraphSchema* Schema = GetDefault<UMetasoundEditorGraphSchema>())
39     Возвращает Schema->GetPinTypeColor(*PinType)
43 Возвращает FLinearColor::Black
```

<a id="sym-329608"></a>

## UMetaSoundEditorViewModel::IsEditorOnly

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 49 · function

```
bool UMetaSoundEditorViewModel::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 49–49

```
49 Возвращает true
```

<a id="sym-329609"></a>

## UMetaSoundEditorViewModel::InitializeMetaSound

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 51 · prototype

```
void UMetaSoundEditorViewModel::InitializeMetaSound(const TScriptInterface<IMetaSoundDocumentInterface> InMetaSound)
```

[Разбор связанной реализации](symbols-0330.md#sym-329565)

<a id="sym-329610"></a>

## UMetaSoundEditorViewModel::Initialize

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 52 · prototype

```
void UMetaSoundEditorViewModel::Initialize(UMetaSoundBuilderBase * InBuilder)
```

[Разбор связанной реализации](symbols-0330.md#sym-329566)

<a id="sym-329611"></a>

## UMetaSoundEditorViewModel::Reset

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 53 · prototype

```
void UMetaSoundEditorViewModel::Reset()
```

[Разбор связанной реализации](symbols-0330.md#sym-329567)

<a id="sym-329612"></a>

## UMetaSoundEditorViewModel::GetDisplayName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 55 · function

```
FText UMetaSoundEditorViewModel::GetDisplayName() const
```

AST · строки 55–55

```
55 Возвращает DisplayName
```

<a id="sym-329613"></a>

## UMetaSoundEditorViewModel::GetDescription

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 56 · function

```
FText UMetaSoundEditorViewModel::GetDescription() const
```

AST · строки 56–56

```
56 Возвращает Description
```

<a id="sym-329614"></a>

## UMetaSoundEditorViewModel::GetAuthor

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 57 · function

```
FString UMetaSoundEditorViewModel::GetAuthor() const
```

AST · строки 57–57

```
57 Возвращает Author
```

<a id="sym-329615"></a>

## UMetaSoundEditorViewModel::GetKeywords

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 58 · function

```
TArray<FText> UMetaSoundEditorViewModel::GetKeywords() const
```

AST · строки 58–58

```
58 Возвращает Keywords
```

<a id="sym-329616"></a>

## UMetaSoundEditorViewModel::GetCategoryHierarchy

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 59 · function

```
TArray<FText> UMetaSoundEditorViewModel::GetCategoryHierarchy() const
```

AST · строки 59–59

```
59 Возвращает CategoryHierarchy
```

<a id="sym-329617"></a>

## UMetaSoundEditorViewModel::IsDeprecated

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 60 · function

```
bool UMetaSoundEditorViewModel::IsDeprecated() const
```

AST · строки 60–60

```
60 Возвращает bIsDeprecated
```

<a id="sym-329618"></a>

## UMetaSoundEditorViewModel::SetMetaSoundDisplayName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 62 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetMetaSoundDisplayName(const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0330.md#sym-329568)

<a id="sym-329619"></a>

## UMetaSoundEditorViewModel::SetMetaSoundDescription

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 63 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetMetaSoundDescription(const FText & InDescription)
```

[Разбор связанной реализации](symbols-0330.md#sym-329569)

<a id="sym-329620"></a>

## UMetaSoundEditorViewModel::SetAuthor

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 64 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetAuthor(const FString & InAuthor)
```

[Разбор связанной реализации](symbols-0330.md#sym-329570)

<a id="sym-329621"></a>

## UMetaSoundEditorViewModel::SetKeywords

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 65 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetKeywords(const TArray<FText> & InKeywords)
```

[Разбор связанной реализации](symbols-0330.md#sym-329571)

<a id="sym-329622"></a>

## UMetaSoundEditorViewModel::SetCategoryHierarchy

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 66 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetCategoryHierarchy(const TArray<FText> & InCategoryHierarchy)
```

[Разбор связанной реализации](symbols-0330.md#sym-329572)

<a id="sym-329623"></a>

## UMetaSoundEditorViewModel::SetIsDeprecated

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 67 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetIsDeprecated(bool bInIsDeprecated)
```

[Разбор связанной реализации](symbols-0330.md#sym-329573)

<a id="sym-329624"></a>

## UMetaSoundEditorViewModel::SetInputDisplayName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 69 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetInputDisplayName(const FName & InputName,const FText & InDisplayName) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329574)

<a id="sym-329625"></a>

## UMetaSoundEditorViewModel::SetInputDescription

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 70 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetInputDescription(const FName & InputName,const FText & InDescription) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329575)

<a id="sym-329626"></a>

## UMetaSoundEditorViewModel::SetInputSortOrderIndex

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 71 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetInputSortOrderIndex(const FName & InputName,int32 InSortOrderIndex) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329576)

<a id="sym-329627"></a>

## UMetaSoundEditorViewModel::SetInputIsAdvancedDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 72 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetInputIsAdvancedDisplay(const FName & InputName,bool bInIsAdvancedDisplay) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329577)

<a id="sym-329628"></a>

## UMetaSoundEditorViewModel::SetOutputDisplayName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 74 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetOutputDisplayName(const FName & OutputName,const FText & InDisplayName) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329578)

<a id="sym-329629"></a>

## UMetaSoundEditorViewModel::SetOutputDescription

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 75 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetOutputDescription(const FName & OutputName,const FText & InDescription) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329579)

<a id="sym-329630"></a>

## UMetaSoundEditorViewModel::SetOutputSortOrderIndex

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 76 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetOutputSortOrderIndex(const FName & OutputName,int32 InSortOrderIndex) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329580)

<a id="sym-329631"></a>

## UMetaSoundEditorViewModel::SetOutputIsAdvancedDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 77 · prototype

```
UE_API void UMetaSoundEditorViewModel::SetOutputIsAdvancedDisplay(const FName & OutputName,bool bInIsAdvancedDisplay) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329581)

<a id="sym-329632"></a>

## UMetaSoundEditorViewModel::OnGraphInputDefaultChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 80 · prototype

```
void UMetaSoundEditorViewModel::OnGraphInputDefaultChanged(const FGraphInputDefaultChangedArgs & Args)
```

[Разбор связанной реализации](symbols-0330.md#sym-329582)

<a id="sym-329633"></a>

## UMetaSoundEditorViewModel::OnDisplayNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 83 · function

```
void UMetaSoundEditorViewModel::OnDisplayNameChanged(const FText NewDisplayName)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами DisplayName, NewDisplayName. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает UE_MVVM_SET_PROPERTY_VALUE(DisplayName, NewDisplayName)
```

<a id="sym-329634"></a>

## UMetaSoundEditorViewModel::OnDescriptionChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 85 · function

```
void UMetaSoundEditorViewModel::OnDescriptionChanged(const FText NewDescription)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами Description, NewDescription. Сам вызов записан как отдельная инструкция.

AST · строки 85–85

```
85 Вызывает UE_MVVM_SET_PROPERTY_VALUE(Description, NewDescription)
```

<a id="sym-329635"></a>

## UMetaSoundEditorViewModel::OnAuthorChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 87 · function

```
void UMetaSoundEditorViewModel::OnAuthorChanged(const FString NewAuthor)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами Author, NewAuthor. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает UE_MVVM_SET_PROPERTY_VALUE(Author, NewAuthor)
```

<a id="sym-329636"></a>

## UMetaSoundEditorViewModel::OnKeywordsChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 89 · function

```
void UMetaSoundEditorViewModel::OnKeywordsChanged(const TArray<FText> NewKeywords)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами Keywords, NewKeywords. Сам вызов записан как отдельная инструкция.

AST · строки 89–89

```
89 Вызывает UE_MVVM_SET_PROPERTY_VALUE(Keywords, NewKeywords)
```

<a id="sym-329637"></a>

## UMetaSoundEditorViewModel::OnCategoryHierarchyChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 91 · function

```
void UMetaSoundEditorViewModel::OnCategoryHierarchyChanged(const TArray<FText> NewCategoryHierarchy)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами CategoryHierarchy, NewCategoryHierarchy. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает UE_MVVM_SET_PROPERTY_VALUE(CategoryHierarchy, NewCategoryHierarchy)
```

<a id="sym-329638"></a>

## UMetaSoundEditorViewModel::OnIsDeprecatedChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 93 · function

```
void UMetaSoundEditorViewModel::OnIsDeprecatedChanged(const bool bNewIsDeprecated)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами bIsDeprecated, bNewIsDeprecated. Сам вызов записан как отдельная инструкция.

AST · строки 93–93

```
93 Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsDeprecated, bNewIsDeprecated)
```

<a id="sym-329639"></a>

## UMetaSoundEditorViewModel::OnInputDisplayNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 96 · prototype

```
void UMetaSoundEditorViewModel::OnInputDisplayNameChanged(FName InputName,FText InDisplayName)
```

[Разбор связанной реализации](symbols-0330.md#sym-329583)

<a id="sym-329640"></a>

## UMetaSoundEditorViewModel::OnInputDescriptionChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 98 · prototype

```
void UMetaSoundEditorViewModel::OnInputDescriptionChanged(FName InputName,FText InDescription)
```

[Разбор связанной реализации](symbols-0330.md#sym-329584)

<a id="sym-329641"></a>

## UMetaSoundEditorViewModel::OnInputSortOrderIndexChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 100 · prototype

```
void UMetaSoundEditorViewModel::OnInputSortOrderIndexChanged(FName InputName,int32 InSortOrderIndex)
```

[Разбор связанной реализации](symbols-0330.md#sym-329585)

<a id="sym-329642"></a>

## UMetaSoundEditorViewModel::OnInputIsAdvancedDisplayChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 102 · prototype

```
void UMetaSoundEditorViewModel::OnInputIsAdvancedDisplayChanged(FName InputName,bool bInIsAdvancedDisplay)
```

[Разбор связанной реализации](symbols-0330.md#sym-329586)

<a id="sym-329643"></a>

## UMetaSoundEditorViewModel::OnOutputDisplayNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 105 · prototype

```
void UMetaSoundEditorViewModel::OnOutputDisplayNameChanged(FName OutputName,const FText InDisplayName)
```

[Разбор связанной реализации](symbols-0330.md#sym-329587)

<a id="sym-329644"></a>

## UMetaSoundEditorViewModel::OnOutputDescriptionChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 107 · prototype

```
void UMetaSoundEditorViewModel::OnOutputDescriptionChanged(FName OutputName,const FText InDescription)
```

[Разбор связанной реализации](symbols-0330.md#sym-329588)

<a id="sym-329645"></a>

## UMetaSoundEditorViewModel::OnOutputSortOrderIndexChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 109 · prototype

```
void UMetaSoundEditorViewModel::OnOutputSortOrderIndexChanged(FName OutputName,int32 InSortOrderIndex)
```

[Разбор связанной реализации](symbols-0330.md#sym-329589)

<a id="sym-329646"></a>

## UMetaSoundEditorViewModel::OnOutputIsAdvancedDisplayChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 111 · prototype

```
void UMetaSoundEditorViewModel::OnOutputIsAdvancedDisplayChanged(FName OutputName,bool bInIsAdvancedDisplay)
```

[Разбор связанной реализации](symbols-0330.md#sym-329590)

<a id="sym-329647"></a>

## UMetaSoundEditorViewModel::CreateInputViewModel

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 117 · prototype

```
UMetaSoundInputViewModel * UMetaSoundEditorViewModel::CreateInputViewModel(const FMetasoundFrontendClassInput & InInput)
```

[Разбор связанной реализации](symbols-0330.md#sym-329591)

<a id="sym-329648"></a>

## UMetaSoundEditorViewModel::CreateOutputViewModel

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 118 · prototype

```
UMetaSoundOutputViewModel * UMetaSoundEditorViewModel::CreateOutputViewModel(const FMetasoundFrontendClassOutput & InOutput)
```

[Разбор связанной реализации](symbols-0330.md#sym-329592)

<a id="sym-329649"></a>

## UMetaSoundEditorViewModel::GetInputViewModelClass

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 120 · prototype

```
TSubclassOf<UMetaSoundInputViewModel> UMetaSoundEditorViewModel::GetInputViewModelClass() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329593)

<a id="sym-329650"></a>

## UMetaSoundEditorViewModel::GetOutputViewModelClass

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 121 · prototype

```
TSubclassOf<UMetaSoundOutputViewModel> UMetaSoundEditorViewModel::GetOutputViewModelClass() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329594)

<a id="sym-329651"></a>

## UMetaSoundEditorViewModel::BindDelegates

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 123 · prototype

```
void UMetaSoundEditorViewModel::BindDelegates()
```

[Разбор связанной реализации](symbols-0330.md#sym-329595)

<a id="sym-329652"></a>

## UMetaSoundEditorViewModel::UnbindDelegates

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 124 · prototype

```
void UMetaSoundEditorViewModel::UnbindDelegates()
```

[Разбор связанной реализации](symbols-0330.md#sym-329596)

<a id="sym-329653"></a>

## UMetaSoundInputEditorViewModel::IsEditorOnly

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 153 · function

```
bool UMetaSoundInputEditorViewModel::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 153–153

```
153 Возвращает true
```

<a id="sym-329654"></a>

## UMetaSoundInputEditorViewModel::GetInputDisplayName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 155 · function

```
FText UMetaSoundInputEditorViewModel::GetInputDisplayName() const
```

AST · строки 155–155

```
155 Возвращает InputDisplayName
```

<a id="sym-329655"></a>

## UMetaSoundInputEditorViewModel::GetInputDescription

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 156 · function

```
FText UMetaSoundInputEditorViewModel::GetInputDescription() const
```

AST · строки 156–156

```
156 Возвращает InputDescription
```

<a id="sym-329656"></a>

## UMetaSoundInputEditorViewModel::GetSortOrderIndex

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 157 · function

```
int32 UMetaSoundInputEditorViewModel::GetSortOrderIndex() const
```

AST · строки 157–157

```
157 Возвращает SortOrderIndex
```

<a id="sym-329657"></a>

## UMetaSoundInputEditorViewModel::IsAdvancedDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 158 · function

```
bool UMetaSoundInputEditorViewModel::IsAdvancedDisplay() const
```

AST · строки 158–158

```
158 Возвращает bIsAdvancedDisplay
```

<a id="sym-329658"></a>

## UMetaSoundInputEditorViewModel::SetInputDisplayName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 160 · prototype

```
UE_API void UMetaSoundInputEditorViewModel::SetInputDisplayName(const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0330.md#sym-329597)

<a id="sym-329659"></a>

## UMetaSoundInputEditorViewModel::SetInputDescription

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 161 · prototype

```
UE_API void UMetaSoundInputEditorViewModel::SetInputDescription(const FText & InDescription)
```

[Разбор связанной реализации](symbols-0330.md#sym-329598)

<a id="sym-329660"></a>

## UMetaSoundInputEditorViewModel::SetSortOrderIndex

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 162 · prototype

```
UE_API void UMetaSoundInputEditorViewModel::SetSortOrderIndex(int32 InSortOrderIndex)
```

[Разбор связанной реализации](symbols-0330.md#sym-329599)

<a id="sym-329661"></a>

## UMetaSoundInputEditorViewModel::SetIsAdvancedDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 163 · prototype

```
UE_API void UMetaSoundInputEditorViewModel::SetIsAdvancedDisplay(bool bInIsAdvancedDisplay)
```

[Разбор связанной реализации](symbols-0330.md#sym-329600)

<a id="sym-329662"></a>

## UMetaSoundInputEditorViewModel::OnInputDisplayNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 165 · function

```
void UMetaSoundInputEditorViewModel::OnInputDisplayNameChanged(const FText & NewDisplayName)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами InputDisplayName, NewDisplayName. Сам вызов записан как отдельная инструкция.

AST · строки 165–165

```
165 Вызывает UE_MVVM_SET_PROPERTY_VALUE(InputDisplayName, NewDisplayName)
```

<a id="sym-329663"></a>

## UMetaSoundInputEditorViewModel::OnInputDescriptionChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 166 · function

```
void UMetaSoundInputEditorViewModel::OnInputDescriptionChanged(const FText & NewDescription)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами InputDescription, NewDescription. Сам вызов записан как отдельная инструкция.

AST · строки 166–166

```
166 Вызывает UE_MVVM_SET_PROPERTY_VALUE(InputDescription, NewDescription)
```

<a id="sym-329664"></a>

## UMetaSoundInputEditorViewModel::OnInputSortOrderIndexChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 167 · function

```
void UMetaSoundInputEditorViewModel::OnInputSortOrderIndexChanged(const int32 NewSortOrderIndex)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами SortOrderIndex, NewSortOrderIndex. Сам вызов записан как отдельная инструкция.

AST · строки 167–167

```
167 Вызывает UE_MVVM_SET_PROPERTY_VALUE(SortOrderIndex, NewSortOrderIndex)
```

<a id="sym-329665"></a>

## UMetaSoundInputEditorViewModel::OnInputIsAdvancedDisplayChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 168 · function

```
void UMetaSoundInputEditorViewModel::OnInputIsAdvancedDisplayChanged(const bool bNewIsAdvancedDisplay)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами bIsAdvancedDisplay, bNewIsAdvancedDisplay. Сам вызов записан как отдельная инструкция.

AST · строки 168–168

```
168 Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsAdvancedDisplay, bNewIsAdvancedDisplay)
```

<a id="sym-329666"></a>

## UMetaSoundOutputEditorViewModel::IsEditorOnly

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 197 · function

```
bool UMetaSoundOutputEditorViewModel::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 197–197

```
197 Возвращает true
```

<a id="sym-329667"></a>

## UMetaSoundOutputEditorViewModel::GetOutputDisplayName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 199 · function

```
FText UMetaSoundOutputEditorViewModel::GetOutputDisplayName() const
```

AST · строки 199–199

```
199 Возвращает OutputDisplayName
```

<a id="sym-329668"></a>

## UMetaSoundOutputEditorViewModel::GetOutputDescription

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 200 · function

```
FText UMetaSoundOutputEditorViewModel::GetOutputDescription() const
```

AST · строки 200–200

```
200 Возвращает OutputDescription
```

<a id="sym-329669"></a>

## UMetaSoundOutputEditorViewModel::GetSortOrderIndex

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 201 · function

```
int32 UMetaSoundOutputEditorViewModel::GetSortOrderIndex() const
```

AST · строки 201–201

```
201 Возвращает SortOrderIndex
```

<a id="sym-329670"></a>

## UMetaSoundOutputEditorViewModel::IsAdvancedDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 202 · function

```
bool UMetaSoundOutputEditorViewModel::IsAdvancedDisplay() const
```

AST · строки 202–202

```
202 Возвращает bIsAdvancedDisplay
```

<a id="sym-329671"></a>

## UMetaSoundOutputEditorViewModel::SetOutputDisplayName

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 204 · prototype

```
UE_API void UMetaSoundOutputEditorViewModel::SetOutputDisplayName(const FText & InDisplayName)
```

[Разбор связанной реализации](symbols-0330.md#sym-329601)

<a id="sym-329672"></a>

## UMetaSoundOutputEditorViewModel::SetOutputDescription

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 205 · prototype

```
UE_API void UMetaSoundOutputEditorViewModel::SetOutputDescription(const FText & InDescription)
```

[Разбор связанной реализации](symbols-0330.md#sym-329602)

<a id="sym-329673"></a>

## UMetaSoundOutputEditorViewModel::SetSortOrderIndex

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 206 · prototype

```
UE_API void UMetaSoundOutputEditorViewModel::SetSortOrderIndex(int32 InSortOrderIndex)
```

[Разбор связанной реализации](symbols-0330.md#sym-329603)

<a id="sym-329674"></a>

## UMetaSoundOutputEditorViewModel::SetIsAdvancedDisplay

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 207 · prototype

```
UE_API void UMetaSoundOutputEditorViewModel::SetIsAdvancedDisplay(bool bInIsAdvancedDisplay)
```

[Разбор связанной реализации](symbols-0330.md#sym-329604)

<a id="sym-329675"></a>

## UMetaSoundOutputEditorViewModel::OnOutputDisplayNameChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 209 · function

```
void UMetaSoundOutputEditorViewModel::OnOutputDisplayNameChanged(const FText & NewDisplayName)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами OutputDisplayName, NewDisplayName. Сам вызов записан как отдельная инструкция.

AST · строки 209–209

```
209 Вызывает UE_MVVM_SET_PROPERTY_VALUE(OutputDisplayName, NewDisplayName)
```

<a id="sym-329676"></a>

## UMetaSoundOutputEditorViewModel::OnOutputDescriptionChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 210 · function

```
void UMetaSoundOutputEditorViewModel::OnOutputDescriptionChanged(const FText & NewDescription)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами OutputDescription, NewDescription. Сам вызов записан как отдельная инструкция.

AST · строки 210–210

```
210 Вызывает UE_MVVM_SET_PROPERTY_VALUE(OutputDescription, NewDescription)
```

<a id="sym-329677"></a>

## UMetaSoundOutputEditorViewModel::OnOutputSortOrderIndexChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 211 · function

```
void UMetaSoundOutputEditorViewModel::OnOutputSortOrderIndexChanged(const int32 NewSortOrderIndex)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами SortOrderIndex, NewSortOrderIndex. Сам вызов записан как отдельная инструкция.

AST · строки 211–211

```
211 Вызывает UE_MVVM_SET_PROPERTY_VALUE(SortOrderIndex, NewSortOrderIndex)
```

<a id="sym-329678"></a>

## UMetaSoundOutputEditorViewModel::OnOutputIsAdvancedDisplayChanged

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModel.h, строка 212 · function

```
void UMetaSoundOutputEditorViewModel::OnOutputIsAdvancedDisplayChanged(const bool NewIsAdvancedDisplay)
```

Передаёт управление UE_MVVM_SET_PROPERTY_VALUE с аргументами bIsAdvancedDisplay, NewIsAdvancedDisplay. Сам вызов записан как отдельная инструкция.

AST · строки 212–212

```
212 Вызывает UE_MVVM_SET_PROPERTY_VALUE(bIsAdvancedDisplay, NewIsAdvancedDisplay)
```

<a id="sym-329679"></a>

## UMetaSoundEditorViewModelConversionFunctions::IsEditorOnly

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModelConversionFunctions.h, строка 18 · prototype

```
bool UMetaSoundEditorViewModelConversionFunctions::IsEditorOnly() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329605)

<a id="sym-329680"></a>

## UMetaSoundEditorViewModelConversionFunctions::GetWorld

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModelConversionFunctions.h, строка 19 · prototype

```
UWorld * UMetaSoundEditorViewModelConversionFunctions::GetWorld() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329606)

<a id="sym-329681"></a>

## UMetaSoundEditorViewModelConversionFunctions::GetMetaSoundDataTypePinColor

Plugins/Experimental/TechAudioTools/Source/TechAudioToolsMetaSoundEditor/Public/ViewModels/MetaSoundEditorViewModelConversionFunctions.h, строка 23 · prototype

```
FLinearColor UMetaSoundEditorViewModelConversionFunctions::GetMetaSoundDataTypePinColor(const FName & DataType)
```

[Разбор связанной реализации](symbols-0330.md#sym-329607)

Комментарий исходника

```
Returns the pin color associated with the given data type.
```

<a id="sym-329682"></a>

## __anon565282250111::FConPTYAPI::~FConPTYAPI

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 32 · function

```
__anon565282250111::FConPTYAPI::~FConPTYAPI()
```

AST · строки 32–39

```
34 Если (BundledConPTYModule)
36   Вызывает FreeLibrary(BundledConPTYModule)
37   Записывает в BundledConPTYModule значение nullptr
```

<a id="sym-329683"></a>

## __anon565282250111::InitConPTYAPI

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 42 · function

```
FConPTYAPI __anon565282250111::InitConPTYAPI()
```

AST с фрагментами · строки 42–89

```
44 Объявляет — FConPTYAPI API;
47 Объявляет — HMODULE SourceModule = nullptr;
48 Объявляет — TSharedPtr<IPlugin> TerminalPlugin = IPluginManager::Get().FindPlugin(TEXT("Terminal"));
49 Если (TerminalPlugin.IsValid())
51   Объявляет — const FString BundledConPTYPath = FPaths::ConvertRelativePathToFull(FPaths::Combine( TerminalPlugin->GetBaseDir(), TEXT("Binaries"), FPlatformProcess::GetBinariesSubdirectory(), TEXT("conpty.dll")));
56   Если (FPaths::FileExists(BundledConPTYPath))
58     Записывает в SourceModule значение LoadLibraryExW(*BundledConPTYPath, nullptr, LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32)
59     Если (SourceModule)
61       Записывает в API.BundledConPTYModule значение SourceModule
62       Вызывает UE_LOGF(LogTerminal, Display, "Loaded bundled ConPTY: %ls", *BundledConPTYPath)
64     Иначе
66       Вызывает UE_LOGF(LogTerminal, Warning, "Failed to load bundled conpty.dll from %ls (error %d). Falling back to system ConPTY.", *BundledConPTYPath, GetLastError())
71 Если (!SourceModule)
73   Записывает в SourceModule значение GetModuleHandleW(L"kernel32.dll")
74   Вызывает UE_LOGF(LogTerminal, Display, "Using system ConPTY from kernel32.dll.")
77 Если (SourceModule)
79   Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS // Unsafe conversion from FARPROC to specific function pointer type. API.CreatePseudoConsole = reinterpret_cast<FConPTYAPI::CreatePseudoConsoleFunc>( GetProcAddress(SourceModule, "CreatePseudoConsole"));
82   Записывает в API.ResizePseudoConsole значение reinterpret_cast<FConPTYAPI::ResizePseudoConsoleFunc>( GetProcAddress(SourceModule, "ResizePseudoConsole"))
84   Записывает в API.ClosePseudoConsole значение reinterpret_cast<FConPTYAPI::ClosePseudoConsoleFunc>( GetProcAddress(SourceModule, "ClosePseudoConsole"))
86   Операция — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS
88 Возвращает API
```

<a id="sym-329684"></a>

## __anon565282250111::GetConPTYAPI

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 92 · function

```
FConPTYAPI & __anon565282250111::GetConPTYAPI()
```

Границы Ctags · строки 92–96

```
94 Объявляет — static FConPTYAPI API = InitConPTYAPI();
95 Возвращает API
```

<a id="sym-329685"></a>

## FConPTYSession::FConPTYSession

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 100 · function

```
FConPTYSession::FConPTYSession()
```

AST · строки 100–102

```
101 Пустое тело функции.
```

<a id="sym-329686"></a>

## FConPTYSession::~FConPTYSession

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 104 · function

```
FConPTYSession::~FConPTYSession()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–107

```
106 Вызывает Shutdown()
```

<a id="sym-329687"></a>

## FConPTYSession::IsConPTYAvailable

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 109 · function

```
bool FConPTYSession::IsConPTYAvailable()
```

AST · строки 109–113

```
111 Объявляет — const FConPTYAPI& API = GetConPTYAPI();
112 Возвращает API.CreatePseudoConsole && API.ResizePseudoConsole && API.ClosePseudoConsole
```

<a id="sym-329688"></a>

## FConPTYSession::Create

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 115 · function

```
bool FConPTYSession::Create(const FString & ShellPath,const FString & WorkingDirectory,int32 Columns,int32 Rows)
```

AST · строки 115–326

```
117 Объявляет — const FConPTYAPI& API = GetConPTYAPI();
118 Если (!API.CreatePseudoConsole)
120   Вызывает UE_LOGF(LogTerminal, Error, "ConPTY API is not available on this system.")
121   Возвращает false
125 Объявляет — HANDLE InputPipeReadHandle = INVALID_HANDLE_VALUE;
126 Объявляет — HANDLE InputPipeWriteHandle = INVALID_HANDLE_VALUE;
127 Объявляет — HANDLE OutputPipeReadHandle = INVALID_HANDLE_VALUE;
128 Объявляет — HANDLE OutputPipeWriteHandle = INVALID_HANDLE_VALUE;
130 Если (!CreatePipe(&InputPipeReadHandle, &InputPipeWriteHandle, nullptr, 0))
132   Вызывает UE_LOGF(LogTerminal, Error, "Failed to create input pipe.")
133   Возвращает false
135 Если (!CreatePipe(&OutputPipeReadHandle, &OutputPipeWriteHandle, nullptr, 0))
137   Вызывает UE_LOGF(LogTerminal, Error, "Failed to create output pipe.")
138   Вызывает CloseHandle(InputPipeReadHandle)
139   Вызывает CloseHandle(InputPipeWriteHandle)
140   Возвращает false
144 Объявляет — const int32 ClampedColumns = FMath::Clamp(Columns, 1, static_cast<int32>(SHRT_MAX));
145 Объявляет — const int32 ClampedRows = FMath::Clamp(Rows, 1, static_cast<int32>(SHRT_MAX));
146 Объявляет — COORD ConsoleSize = {};
147 Записывает в ConsoleSize.X значение static_cast<SHORT>(ClampedColumns)
148 Записывает в ConsoleSize.Y значение static_cast<SHORT>(ClampedRows)
150 Объявляет — void* PseudoConsole = nullptr;
151 Объявляет — HRESULT Result = API.CreatePseudoConsole(ConsoleSize, InputPipeReadHandle, OutputPipeWriteHandle, 0, &PseudoConsole);
152 Если (FAILED(Result))
154   Вызывает UE_LOGF(LogTerminal, Error, "CreatePseudoConsole failed with HRESULT 0x%08X.", Result)
155   Вызывает CloseHandle(InputPipeReadHandle)
156   Вызывает CloseHandle(InputPipeWriteHandle)
157   Вызывает CloseHandle(OutputPipeReadHandle)
158   Вызывает CloseHandle(OutputPipeWriteHandle)
159   Возвращает false
163 Объявляет — FString EffectiveShellPath = ShellPath;
164 Если (EffectiveShellPath.IsEmpty())
167   Объявляет — TCHAR ComSpec[MAX_PATH];
168   Если (GetEnvironmentVariableW(TEXT("COMSPEC"), ComSpec, MAX_PATH) > 0)
170     Записывает в EffectiveShellPath значение ComSpec
172   Иначе
174     Записывает в EffectiveShellPath значение TEXT("cmd.exe")
178 Вызывает UE_LOGF(LogTerminal, VeryVerbose, "Resolved shell path: %ls (requested: %ls). Console size: %dx%d.", *EffectiveShellPath, ShellPath.IsEmpty() ? TEXT("<default>") : *ShellPath, ClampedColumns, ClampedRows)
182 Объявляет — SIZE_T AttributeListSize = 0;
183 Операция — (void)InitializeProcThreadAttributeList(nullptr, 1, 0, &AttributeListSize)
184 Объявляет — TArray<uint8> AttributeListStorage;
185 Вызывает AttributeListStorage.SetNumZeroed(AttributeListSize)
186 Объявляет — LPPROC_THREAD_ATTRIBUTE_LIST AttributeList = reinterpret_cast<LPPROC_THREAD_ATTRIBUTE_LIST>(AttributeListStorage.GetData());
187 Если (!AttributeList)
189   Вызывает UE_LOGF(LogTerminal, Error, "Failed to allocate attribute list storage.")
190   Если (API.ClosePseudoConsole)
192     Вызывает API.ClosePseudoConsole(PseudoConsole)
194   Вызывает CloseHandle(InputPipeReadHandle)
195   Вызывает CloseHandle(InputPipeWriteHandle)
196   Вызывает CloseHandle(OutputPipeReadHandle)
197   Вызывает CloseHandle(OutputPipeWriteHandle)
198   Возвращает false
201 Если (!InitializeProcThreadAttributeList(AttributeList, 1, 0, &AttributeListSize))
203   Вызывает UE_LOGF(LogTerminal, Error, "InitializeProcThreadAttributeList failed.")
204   Если (API.ClosePseudoConsole)
206     Вызывает API.ClosePseudoConsole(PseudoConsole)
208   Вызывает CloseHandle(InputPipeReadHandle)
209   Вызывает CloseHandle(InputPipeWriteHandle)
210   Вызывает CloseHandle(OutputPipeReadHandle)
211   Вызывает CloseHandle(OutputPipeWriteHandle)
212   Возвращает false
216 Объявляет — static const DWORD PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE_VALUE = 0x00020016;
217 Если (!UpdateProcThreadAttribute( AttributeList, 0, PROC_THREAD_ATTRIBUTE_PSEUDOCONSOLE_VALUE, PseudoConsole, sizeof(void*), nullptr, nullptr))
223   Вызывает UE_LOGF(LogTerminal, Error, "UpdateProcThreadAttribute failed.")
224   Вызывает DeleteProcThreadAttributeList(AttributeList)
225   Если (API.ClosePseudoConsole)
227     Вызывает API.ClosePseudoConsole(PseudoConsole)
229   Вызывает CloseHandle(InputPipeReadHandle)
230   Вызывает CloseHandle(InputPipeWriteHandle)
231   Вызывает CloseHandle(OutputPipeReadHandle)
232   Вызывает CloseHandle(OutputPipeWriteHandle)
233   Возвращает false
236 Объявляет — STARTUPINFOEXW StartupInfoEx = {};
237 Записывает в StartupInfoEx.StartupInfo.cb значение sizeof(STARTUPINFOEXW)
238 Записывает в StartupInfoEx.lpAttributeList значение AttributeList
240 Объявляет — PROCESS_INFORMATION ProcessInfo = {};
243 Объявляет — const FString QuotedShellPath = FString::Printf(TEXT("\"%s\""), *EffectiveShellPath);
244 Объявляет — TArray<TCHAR> CommandLineBuffer;
245 Вызывает CommandLineBuffer.Append(*QuotedShellPath, QuotedShellPath.Len() + 1)
247 Объявляет — LPCWSTR WorkingDir = WorkingDirectory.IsEmpty() ? nullptr : *WorkingDirectory;
257 Объявляет — HANDLE SavedStdInput = GetStdHandle(STD_INPUT_HANDLE);
258 Объявляет — HANDLE SavedStdOutput = GetStdHandle(STD_OUTPUT_HANDLE);
259 Объявляет — HANDLE SavedStdError = GetStdHandle(STD_ERROR_HANDLE);
260 Если (!SetStdHandle(STD_INPUT_HANDLE, INVALID_HANDLE_VALUE) || !SetStdHandle(STD_OUTPUT_HANDLE, INVALID_HANDLE_VALUE) || !SetStdHandle(STD_ERROR_HANDLE, INVALID_HANDLE_VALUE))
264   Вызывает UE_LOGF(LogTerminal, Warning, "Failed to clear standard handles before CreateProcessW (error %u). Child may inherit parent handles.", GetLastError())
267 Объявляет — BOOL bSuccess = CreateProcessW( *EffectiveShellPath, CommandLineBuffer.GetData(), nullptr, nullptr, 0, EXTENDED_STARTUPINFO_PRESENT, nullptr, WorkingDir, &StartupInfoEx.StartupInfo, &ProcessInfo);
279 Если (!SetStdHandle(STD_INPUT_HANDLE, SavedStdInput) || !SetStdHandle(STD_OUTPUT_HANDLE, SavedStdOutput) || !SetStdHandle(STD_ERROR_HANDLE, SavedStdError))
283   Вызывает UE_LOGF(LogTerminal, Warning, "Failed to restore standard handles after CreateProcessW (error %u).", GetLastError())
286 Вызывает DeleteProcThreadAttributeList(AttributeList)
289 Вызывает CloseHandle(InputPipeReadHandle)
290 Вызывает CloseHandle(OutputPipeWriteHandle)
292 Если (!bSuccess)
294   Вызывает UE_LOGF(LogTerminal, Error, "CreateProcessW failed for shell: %ls (error %d).", *EffectiveShellPath, GetLastError())
295   Если (API.ClosePseudoConsole)
297     Вызывает API.ClosePseudoConsole(PseudoConsole)
299   Вызывает CloseHandle(InputPipeWriteHandle)
300   Вызывает CloseHandle(OutputPipeReadHandle)
301   Возвращает false
305 Записывает в PseudoConsoleHandle значение PseudoConsole
306 Записывает в InputPipeWrite значение InputPipeWriteHandle
307 Записывает в OutputPipeRead значение OutputPipeReadHandle
308 Записывает в ProcessHandle значение ProcessInfo.hProcess
309 Записывает в ThreadHandle значение ProcessInfo.hThread
310 Записывает в bAlive значение MakeShared<TAtomic<bool>>(true)
313 Записывает в ReaderRunnable значение MakeUnique<FReaderRunnable>(this)
314 Записывает в ReaderThread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create( ReaderRunnable.Get(), TEXT("TerminalReader"), 0, TPri_Normal))
317 Если (!ReaderThread)
319   Вызывает UE_LOGF(LogTerminal, Error, "Failed to create reader thread for shell: %ls", *EffectiveShellPath)
320   Вызывает Shutdown()
321   Возвращает false
324 Вызывает UE_LOGF(LogTerminal, Display, "Terminal session created with shell: %ls", *EffectiveShellPath)
325 Возвращает true
```

<a id="sym-329689"></a>

## FConPTYSession::Shutdown

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 328 · function

```
void FConPTYSession::Shutdown()
```

AST · строки 328–393

```
331 Если (bAlive)
333   Записывает в *bAlive значение false
337 Если (ReaderRunnable.IsValid())
339   Вызывает ReaderRunnable->Stop()
343 Если (PseudoConsoleHandle)
345   Объявляет — const FConPTYAPI& API = GetConPTYAPI();
346   Если (API.ClosePseudoConsole)
348     Вызывает API.ClosePseudoConsole(PseudoConsoleHandle)
350   Записывает в PseudoConsoleHandle значение nullptr
354 Если (ReaderThread.IsValid())
356   Вызывает ReaderThread->WaitForCompletion()
357   Вызывает ReaderThread.Reset()
359 Вызывает ReaderRunnable.Reset()
362 Если (ProcessHandle)
364   Объявляет — DWORD ExitCode = 0;
365   Если (GetExitCodeProcess(static_cast<HANDLE>(ProcessHandle), &ExitCode))
367     Если (ExitCode == STILL_ACTIVE)
369       Вызывает TerminateProcess(static_cast<HANDLE>(ProcessHandle), 0)
372   Вызывает CloseHandle(static_cast<HANDLE>(ProcessHandle))
373   Записывает в ProcessHandle значение nullptr
376 Если (ThreadHandle)
378   Вызывает CloseHandle(static_cast<HANDLE>(ThreadHandle))
379   Записывает в ThreadHandle значение nullptr
382 Если (InputPipeWrite)
384   Вызывает CloseHandle(static_cast<HANDLE>(InputPipeWrite))
385   Записывает в InputPipeWrite значение nullptr
388 Если (OutputPipeRead)
390   Вызывает CloseHandle(static_cast<HANDLE>(OutputPipeRead))
391   Записывает в OutputPipeRead значение nullptr
```

<a id="sym-329690"></a>

## FConPTYSession::WriteInput

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 395 · function

```
void FConPTYSession::WriteInput(TArrayView<const uint8> Data)
```

AST · строки 395–414

```
397 Если (!InputPipeWrite || Data.Num() == 0)
399   Завершает вызов без значения
402 Объявляет — int32 Offset = 0;
403 Цикл с условием — while (Offset < Data.Num())
405   Объявляет — DWORD BytesWritten = 0;
406   Если (!WriteFile(static_cast<HANDLE>(InputPipeWrite), Data.GetData() + Offset, Data.Num() - Offset, &BytesWritten, nullptr))
408     Вызывает UE_LOGF(LogTerminal, Warning, "WriteInput: WriteFile failed (error %d). Attempted %d bytes.", GetLastError(), Data.Num() - Offset)
409     Выходит из ближайшего цикла или switch — break;
411   Обновляет Offset операцией += с static_cast<int32>(BytesWritten)
413 Вызывает UE_LOGF(LogTerminal, VeryVerbose, "WriteInput: wrote %d/%d bytes to input pipe.", Offset, Data.Num())
```

<a id="sym-329691"></a>

## FConPTYSession::Resize

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 416 · function

```
void FConPTYSession::Resize(int32 Columns,int32 Rows)
```

AST · строки 416–431

```
418 Если (!PseudoConsoleHandle)
420   Завершает вызов без значения
423 Объявляет — const FConPTYAPI& API = GetConPTYAPI();
424 Если (API.ResizePseudoConsole)
426   Объявляет — COORD NewSize;
427   Записывает в NewSize.X значение static_cast<SHORT>(FMath::Clamp(Columns, 1, static_cast<int32>(SHRT_MAX)))
428   Записывает в NewSize.Y значение static_cast<SHORT>(FMath::Clamp(Rows, 1, static_cast<int32>(SHRT_MAX)))
429   Вызывает API.ResizePseudoConsole(PseudoConsoleHandle, NewSize)
```

<a id="sym-329692"></a>

## FConPTYSession::ConsumeOutput

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 433 · function

```
TArray<uint8> FConPTYSession::ConsumeOutput()
```

AST · строки 433–439

```
435 Объявляет — FScopeLock Lock(&StagingLock);
436 Объявляет — TArray<uint8> Output = MoveTemp(StagingBuffer);
437 Вызывает StagingBuffer.Reset()
438 Возвращает Output
```

<a id="sym-329693"></a>

## FConPTYSession::IsRunning

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 441 · function

```
bool FConPTYSession::IsRunning() const
```

AST · строки 441–454

```
443 Если (!ProcessHandle)
445   Возвращает false
448 Объявляет — DWORD ExitCode = 0;
449 Если (GetExitCodeProcess(static_cast<HANDLE>(ProcessHandle), &ExitCode))
451   Возвращает ExitCode == STILL_ACTIVE
453 Возвращает false
```

<a id="sym-329694"></a>

## FConPTYSession::FReaderRunnable::Run

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 456 · function

```
uint32 FConPTYSession::FReaderRunnable::Run()
```

Границы Ctags · строки 456–535

```
462 Объявляет — const HANDLE CachedOutputPipeRead = static_cast<HANDLE>(Owner->OutputPipeRead);
463 Если (!CachedOutputPipeRead || CachedOutputPipeRead == INVALID_HANDLE_VALUE)
465   Возвращает 0
468 Вызывает UE_LOGF(LogTerminal, VeryVerbose, "Reader thread started. Pipe handle: %p.", CachedOutputPipeRead)
470 Объявляет — constexpr int32 ReadBufferSize = 65536;
471 Объявляет — constexpr int32 MaxStagingBufferSize = 16 * 1024 * 1024;
472 Объявляет — TArray<uint8> ReadBuffer;
473 Вызывает ReadBuffer.SetNumUninitialized(ReadBufferSize)
474 Объявляет — int64 TotalBytesRead = 0;
476 Цикл с условием — while (!bStopRequested)
478   Объявляет — DWORD BytesRead = 0;
479   Объявляет — BOOL bSuccess = ReadFile( CachedOutputPipeRead, ReadBuffer.GetData(), ReadBufferSize, &BytesRead, nullptr);
486   Если (!bSuccess || BytesRead == 0)
488     Объявляет — const DWORD LastError = bSuccess ? 0 : GetLastError();
489     Вызывает UE_LOGF(LogTerminal, VeryVerbose, "Reader thread: ReadFile returned success=%d bytes=%d error=%d. Total bytes read: %lld.", bSuccess, BytesRead, LastError, TotalBytesRead)
490     Выходит из ближайшего цикла или switch — break;
493   Обновляет TotalBytesRead операцией += с BytesRead
494   Вызывает UE_LOGF(LogTerminal, VeryVerbose, "Reader thread: ReadFile returned %d bytes (total: %lld).", BytesRead, TotalBytesRead)
497   Объявляет — FScopeLock Lock(&Owner->StagingLock);
498   Объявляет — const int32 Remaining = MaxStagingBufferSize - Owner->StagingBuffer.Num();
499   Если (Remaining > 0)
501     Объявляет — const int32 BytesToAppend = FMath::Min(static_cast<int32>(BytesRead), Remaining);
502     Вызывает Owner->StagingBuffer.Append(ReadBuffer.GetData(), BytesToAppend)
503     Если (BytesToAppend < static_cast<int32>(BytesRead))
505       Вызывает UE_LOGF(LogTerminal, Warning, "Staging buffer backpressure: %d of %d bytes dropped (cap %d).", BytesRead - BytesToAppend, BytesRead, MaxStagingBufferSize)
509   Иначе
511     Вызывает UE_LOGF(LogTerminal, Warning, "Staging buffer full: %d bytes dropped (cap %d).", BytesRead, MaxStagingBufferSize)
516 Вызывает UE_LOGF(LogTerminal, VeryVerbose, "Reader thread exiting. Total bytes read: %lld. StopRequested: %d.", TotalBytesRead, bStopRequested ? 1 : 0)
519 Если (Owner->ProcessHandle)
521   Объявляет — DWORD ExitCode = 0;
522   Если (GetExitCodeProcess(static_cast<HANDLE>(Owner->ProcessHandle), &ExitCode) && ExitCode != STILL_ACTIVE)
524     Вызывает AsyncTask(ENamedThreads::GameThread, [Alive = Owner->bAlive, Delegate = Owner->OnProcessExited, ExitCode]() { if (Alive && *Alive) { Delegate.ExecuteIfBound(static_cast<int32>(ExitCode)); } })
534 Возвращает 0
```

<a id="sym-329695"></a>

## FConPTYSession::FReaderRunnable::Run::__anon565282250202

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 525 · function

```
FConPTYSession::FReaderRunnable::Run::__anon565282250202()
```

Лямбда AST · строки 525–530

```
524 Захват лямбды — [Alive = Owner->bAlive, Delegate = Owner->OnProcessExited, ExitCode]
526 Если (Alive && *Alive)
528   Вызывает Delegate.ExecuteIfBound(static_cast<int32>(ExitCode))
```

<a id="sym-329696"></a>

## FConPTYSession::FReaderRunnable::Stop

Plugins/Experimental/Terminal/Source/Terminal/Private/ConPTYSession.cpp, строка 537 · function

```
void FConPTYSession::FReaderRunnable::Stop()
```

Выполняет присваивание bStopRequested из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 537–540

```
539 Записывает в bStopRequested значение true
```

<a id="sym-329697"></a>

## ITerminalSession::CreateForCurrentPlatform

Plugins/Experimental/Terminal/Source/Terminal/Private/ITerminalSession.cpp, строка 11 · function

```
TSharedPtr<ITerminalSession> ITerminalSession::CreateForCurrentPlatform(FString & OutError)
```

AST · строки 11–26

```
13 Ветка препроцессора — #if PLATFORM_WINDOWS
14   Если (FConPTYSession::IsConPTYAvailable())
16     Возвращает MakeShared<FConPTYSession>()
18   Записывает в OutError значение TEXT("ConPTY API is not available on this system.")
19   Возвращает nullptr
20   Ветка препроцессора — #elif PLATFORM_UNIX || PLATFORM_MAC
21     Возвращает MakeShared<FPosixPTYSession>()
22     Ветка препроцессора — #else
23       Записывает в OutError значение TEXT("Terminal is not supported on this platform.")
24       Возвращает nullptr
```

<a id="sym-329698"></a>

## forkpty

Plugins/Experimental/Terminal/Source/Terminal/Private/PosixPTYSession.cpp, строка 21 · prototype

```
int forkpty(int *,char *,struct termios *,struct winsize *)
```

Комментарий исходника

```
Forward-declare forkpty to avoid including <util.h>, which transitively
pulls in <pwd.h>  - absent from some CI Apple SDK configurations.
```

<a id="sym-329699"></a>

## FPosixPTYSession::FPosixPTYSession

Plugins/Experimental/Terminal/Source/Terminal/Private/PosixPTYSession.cpp, строка 26 · function

```
FPosixPTYSession::FPosixPTYSession()
```

AST · строки 26–28

```
27 Пустое тело функции.
```

<a id="sym-329700"></a>

## FPosixPTYSession::~FPosixPTYSession

Plugins/Experimental/Terminal/Source/Terminal/Private/PosixPTYSession.cpp, строка 30 · function

```
FPosixPTYSession::~FPosixPTYSession()
```

Передаёт управление Shutdown без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 30–33

```
32 Вызывает Shutdown()
```

<a id="sym-329701"></a>

## FPosixPTYSession::Create

Plugins/Experimental/Terminal/Source/Terminal/Private/PosixPTYSession.cpp, строка 35 · function

```
bool FPosixPTYSession::Create(const FString & ShellPath,const FString & WorkingDirectory,int32 Columns,int32 Rows)
```

AST · строки 35–121

```
38 Объявляет — struct winsize WindowSize = {};
39 Записывает в WindowSize.ws_col значение static_cast<unsigned short>(FMath::Clamp(Columns, 1, 32767))
40 Записывает в WindowSize.ws_row значение static_cast<unsigned short>(FMath::Clamp(Rows, 1, 32767))
42 Объявляет — int MasterFD = -1;
43 Объявляет — pid_t ChildPid = forkpty(&MasterFD, nullptr, nullptr, &WindowSize);
45 Если (ChildPid < 0)
47   Вызывает UE_LOGF(LogTerminal, Error, "forkpty() failed with errno %d.", errno)
48   Возвращает false
51 Если (ChildPid == 0)
54   Объявляет — FString EffectiveShellPath = ShellPath;
55   Если (EffectiveShellPath.IsEmpty())
57     Объявляет — const char* ShellEnv = getenv("SHELL");
58     Если (ShellEnv && ShellEnv[0] != '\0')
60       Записывает в EffectiveShellPath значение UTF8_TO_TCHAR(ShellEnv)
62     Иначе
64       Записывает в EffectiveShellPath значение TEXT("/bin/bash")
68   Если (!WorkingDirectory.IsEmpty())
70     Объявляет — const FUtf8String DirectoryUtf8(WorkingDirectory);
71     Если (chdir(reinterpret_cast<const char*>(*DirectoryUtf8)) != 0)
79   Вызывает setenv("TERM", "xterm-256color", 1)
81   Объявляет — const FUtf8String ShellUtf8(EffectiveShellPath);
82   Объявляет — const char* ShellCStr = reinterpret_cast<const char*>(*ShellUtf8);
85   Объявляет — const char* ShellName = strrchr(ShellCStr, '/');
86   Записывает в ShellName значение ShellName ? ShellName + 1 : ShellCStr
89   Объявляет — char LoginShellName[256];
90   Вызывает snprintf(LoginShellName, sizeof(LoginShellName), "-%s", ShellName)
92   Объявляет — char* Argv[] = { LoginShellName, nullptr };
93   Вызывает execvp(ShellCStr, Argv)
96   Вызывает _exit(127)
100 Записывает в MasterFileDescriptor значение MasterFD
101 Записывает в ProcessId значение ChildPid
102 Записывает в bAlive значение MakeShared<TAtomic<bool>>(true)
104 Вызывает UE_LOGF(LogTerminal, VeryVerbose, "Resolved shell path: %ls (requested: %ls). Terminal size: %dx%d. PID: %d.", *ShellPath, ShellPath.IsEmpty() ? TEXT("<default>") : *ShellPath, Columns, Rows, static_cast<int32>(ProcessId))
108 Записывает в ReaderRunnable значение MakeUnique<FReaderRunnable>(this)
109 Записывает в ReaderThread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create( ReaderRunnable.Get(), TEXT("TerminalReader"), 0, TPri_Normal))
112 Если (!ReaderThread)
114   Вызывает UE_LOGF(LogTerminal, Error, "Failed to create reader thread for shell PID %d.", static_cast<int32>(ProcessId))
115   Вызывает Shutdown()
116   Возвращает false
119 Вызывает UE_LOGF(LogTerminal, Display, "Terminal session created with shell PID %d.", static_cast<int32>(ProcessId))
120 Возвращает true
```

<a id="sym-329702"></a>

## FPosixPTYSession::Shutdown

Plugins/Experimental/Terminal/Source/Terminal/Private/PosixPTYSession.cpp, строка 123 · function

```
void FPosixPTYSession::Shutdown()
```

AST · строки 123–185

```
126 Если (bAlive)
128   Записывает в *bAlive значение false
132 Если (ReaderRunnable.IsValid())
134   Вызывает ReaderRunnable->Stop()
138 Если (MasterFileDescriptor >= 0)
140   Вызывает close(MasterFileDescriptor)
141   Записывает в MasterFileDescriptor значение -1
145 Если (ReaderThread.IsValid())
147   Вызывает ReaderThread->WaitForCompletion()
148   Вызывает ReaderThread.Reset()
150 Вызывает ReaderRunnable.Reset()
153 Если (ProcessId > 0)
155   Объявляет — int Status = 0;
156   Объявляет — pid_t Result = waitpid(ProcessId, &Status, WNOHANG);
157   Если (Result < 0)
159     Вызывает UE_LOGF(LogTerminal, Warning, "Shutdown: waitpid(%d) failed (errno %d).", static_cast<int32>(ProcessId), errno)
161   Иначе
161     Если (Result == 0)
164       Если (kill(ProcessId, SIGHUP) != 0)
166         Вызывает UE_LOGF(LogTerminal, Warning, "Shutdown: kill(%d, SIGHUP) failed (errno %d).", static_cast<int32>(ProcessId), errno)
168       Вызывает usleep(100000)
169       Записывает в Result значение waitpid(ProcessId, &Status, WNOHANG)
170       Если (Result == 0)
172         Если (kill(ProcessId, SIGKILL) != 0)
174           Вызывает UE_LOGF(LogTerminal, Warning, "Shutdown: kill(%d, SIGKILL) failed (errno %d).", static_cast<int32>(ProcessId), errno)
176         Вызывает waitpid(ProcessId, &Status, 0)
178       Иначе
178         Если (Result < 0)
180           Вызывает UE_LOGF(LogTerminal, Warning, "Shutdown: waitpid(%d) after SIGHUP failed (errno %d).", static_cast<int32>(ProcessId), errno)
183   Записывает в ProcessId значение -1
```

<a id="sym-329703"></a>

## FPosixPTYSession::WriteInput

Plugins/Experimental/Terminal/Source/Terminal/Private/PosixPTYSession.cpp, строка 187 · function

```
void FPosixPTYSession::WriteInput(TArrayView<const uint8> Data)
```

AST · строки 187–210

```
189 Если (MasterFileDescriptor < 0 || Data.Num() == 0)
191   Завершает вызов без значения
194 Объявляет — int32 Offset = 0;
195 Цикл с условием — while (Offset < Data.Num())
197   Объявляет — ssize_t BytesWritten = write(MasterFileDescriptor, Data.GetData() + Offset, Data.Num() - Offset);
198   Если (BytesWritten <= 0)
200     Если (BytesWritten < 0 && errno == EINTR)
202       Переходит к следующей итерации — continue;
204     Вызывает UE_LOGF(LogTerminal, Warning, "WriteInput: write() returned %zd (errno %d). Attempted %d bytes.", BytesWritten, BytesWritten < 0 ? errno : 0, Data.Num() - Offset)
205     Выходит из ближайшего цикла или switch — break;
207   Обновляет Offset операцией += с static_cast<int32>(BytesWritten)
209 Вызывает UE_LOGF(LogTerminal, VeryVerbose, "WriteInput: wrote %d/%d bytes to master FD.", Offset, Data.Num())
```

<a id="sym-329704"></a>

## FPosixPTYSession::Resize

Plugins/Experimental/Terminal/Source/Terminal/Private/PosixPTYSession.cpp, строка 212 · function

```
void FPosixPTYSession::Resize(int32 Columns,int32 Rows)
```

AST · строки 212–226

```
214 Если (MasterFileDescriptor < 0)
216   Завершает вызов без значения
219 Объявляет — struct winsize WindowSize = {};
220 Записывает в WindowSize.ws_col значение static_cast<unsigned short>(FMath::Clamp(Columns, 1, 32767))
221 Записывает в WindowSize.ws_row значение static_cast<unsigned short>(FMath::Clamp(Rows, 1, 32767))
222 Если (ioctl(MasterFileDescriptor, TIOCSWINSZ, &WindowSize) != 0)
224   Вызывает UE_LOGF(LogTerminal, Warning, "Resize: ioctl(TIOCSWINSZ) failed (errno %d) for %dx%d.", errno, Columns, Rows)
```

<a id="sym-329705"></a>

## FPosixPTYSession::ConsumeOutput

Plugins/Experimental/Terminal/Source/Terminal/Private/PosixPTYSession.cpp, строка 228 · function

```
TArray<uint8> FPosixPTYSession::ConsumeOutput()
```

AST · строки 228–234

```
230 Объявляет — FScopeLock Lock(&StagingLock);
231 Объявляет — TArray<uint8> Output = MoveTemp(StagingBuffer);
232 Вызывает StagingBuffer.Reset()
233 Возвращает Output
```

<a id="sym-329706"></a>

## FPosixPTYSession::IsRunning

Plugins/Experimental/Terminal/Source/Terminal/Private/PosixPTYSession.cpp, строка 236 · function

```
bool FPosixPTYSession::IsRunning() const
```

AST · строки 236–246

```
238 Если (ProcessId <= 0)
240   Возвращает false
245 Возвращает kill(ProcessId, 0) == 0
```

<a id="sym-329707"></a>

## FPosixPTYSession::FReaderRunnable::Run

Plugins/Experimental/Terminal/Source/Terminal/Private/PosixPTYSession.cpp, строка 248 · function

```
uint32 FPosixPTYSession::FReaderRunnable::Run()
```

Границы Ctags · строки 248–323

```
250 Объявляет — const int CachedMasterFD = Owner->MasterFileDescriptor;
251 Если (CachedMasterFD < 0)
253   Возвращает 0
256 Вызывает UE_LOGF(LogTerminal, VeryVerbose, "Reader thread started. Master FD: %d.", CachedMasterFD)
258 Объявляет — constexpr int32 ReadBufferSize = 65536;
259 Объявляет — constexpr int32 MaxStagingBufferSize = 16 * 1024 * 1024;
260 Объявляет — TArray<uint8> ReadBuffer;
261 Вызывает ReadBuffer.SetNumUninitialized(ReadBufferSize)
262 Объявляет — int64 TotalBytesRead = 0;
264 Цикл с условием — while (!bStopRequested)
266   Объявляет — ssize_t BytesRead = read(CachedMasterFD, ReadBuffer.GetData(), ReadBufferSize);
268   Если (BytesRead <= 0)
270     Если (BytesRead < 0 && errno == EINTR)
272       Переходит к следующей итерации — continue;
274     Вызывает UE_LOGF(LogTerminal, VeryVerbose, "Reader thread: read() returned %zd (errno %d). Total bytes read: %lld.", BytesRead, BytesRead < 0 ? errno : 0, TotalBytesRead)
276     Выходит из ближайшего цикла или switch — break;
279   Обновляет TotalBytesRead операцией += с BytesRead
280   Вызывает UE_LOGF(LogTerminal, VeryVerbose, "Reader thread: read() returned %zd bytes (total: %lld).", BytesRead, TotalBytesRead)
283   Объявляет — FScopeLock Lock(&Owner->StagingLock);
284   Объявляет — const int32 Remaining = MaxStagingBufferSize - Owner->StagingBuffer.Num();
285   Если (Remaining > 0)
287     Объявляет — const int32 BytesToAppend = FMath::Min(static_cast<int32>(BytesRead), Remaining);
288     Вызывает Owner->StagingBuffer.Append(ReadBuffer.GetData(), BytesToAppend)
289     Если (BytesToAppend < static_cast<int32>(BytesRead))
291       Вызывает UE_LOGF(LogTerminal, Warning, "Staging buffer backpressure: %zd of %zd bytes dropped (cap %d).", BytesRead - BytesToAppend, BytesRead, MaxStagingBufferSize)
295   Иначе
297     Вызывает UE_LOGF(LogTerminal, Warning, "Staging buffer full: %zd bytes dropped (cap %d).", BytesRead, MaxStagingBufferSize)
302 Вызывает UE_LOGF(LogTerminal, VeryVerbose, "Reader thread exiting. Total bytes read: %lld. StopRequested: %d.", TotalBytesRead, bStopRequested ? 1 : 0)
305 Если (Owner->ProcessId > 0)
307   Объявляет — int Status = 0;
308   Объявляет — pid_t Result = waitpid(Owner->ProcessId, &Status, WNOHANG);
309   Если (Result > 0)
311     Объявляет — int32 ExitCode = WIFEXITED(Status) ? WEXITSTATUS(Status) : -1;
312     Вызывает AsyncTask(ENamedThreads::GameThread, [Alive = Owner->bAlive, Delegate = Owner->OnProcessExited, ExitCode]() { if (Alive && *Alive) { Delegate.ExecuteIfBound(ExitCode); } })
322 Возвращает 0
```

<a id="sym-329708"></a>

## FPosixPTYSession::FReaderRunnable::Run::__anon955cf9f80102

Plugins/Experimental/Terminal/Source/Terminal/Private/PosixPTYSession.cpp, строка 313 · function

```
FPosixPTYSession::FReaderRunnable::Run::__anon955cf9f80102()
```

Лямбда AST · строки 313–318

```
312 Захват лямбды — [Alive = Owner->bAlive, Delegate = Owner->OnProcessExited, ExitCode]
314 Если (Alive && *Alive)
316   Вызывает Delegate.ExecuteIfBound(ExitCode)
```

<a id="sym-329709"></a>

## FPosixPTYSession::FReaderRunnable::Stop

Plugins/Experimental/Terminal/Source/Terminal/Private/PosixPTYSession.cpp, строка 325 · function

```
void FPosixPTYSession::FReaderRunnable::Stop()
```

Выполняет присваивание bStopRequested из true. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 325–328

```
327 Записывает в bStopRequested значение true
```

<a id="sym-329710"></a>

## UE::Terminal::GetInstanceRegistry

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 27 · function

```
TArray<TWeakPtr<STerminal>> & UE::Terminal::GetInstanceRegistry()
```

Границы Ctags · строки 27–31

```
29 Объявляет — static TArray<TWeakPtr<STerminal>> Instances;
30 Возвращает Instances
```

<a id="sym-329711"></a>

## STerminal::GetAllInstances

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 34 · function

```
TArray<TSharedRef<STerminal>> STerminal::GetAllInstances()
```

AST · строки 34–52

```
36 Вызывает check(IsInGameThread())
37 Объявляет — TArray<TWeakPtr<STerminal>>& Registry = UE::Terminal::GetInstanceRegistry();
38 Объявляет — TArray<TSharedRef<STerminal>> Result;
39 Вызывает Result.Reserve(Registry.Num())
40 Цикл — for (int32 Index = Registry.Num() - 1; Index >= 0; --Index)
42   Если (TSharedPtr<STerminal> Pinned = Registry[Index].Pin())
44     Вызывает Result.Add(Pinned.ToSharedRef())
46   Иначе
48     Вызывает Registry.RemoveAtSwap(Index, EAllowShrinking::No)
51 Возвращает Result
```

<a id="sym-329712"></a>

## STerminal::Construct

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 54 · function

```
void STerminal::Construct(const FArguments & InArgs)
```

AST · строки 54–145

```
58 Объявляет — const UTerminalSettings* Settings = GetDefault<UTerminalSettings>();
59 Объявляет — const FString FontFamily = Settings ? Settings->FontFamily : TEXT("Consolas");
60 Объявляет — const int32 FontSize = Settings ? Settings->FontSize : 10;
63 Объявляет — FString FontFilePath = TerminalUtilities::ResolveSystemFontPath(FontFamily);
64 Если (FontFilePath.IsEmpty())
66   Перебор — for (const TCHAR* Fallback : TerminalUtilities::GetFallbackFontNames())
68     Если (FontFamily != Fallback)
70       Записывает в FontFilePath значение TerminalUtilities::ResolveSystemFontPath(Fallback)
71       Если (!FontFilePath.IsEmpty())
73         Выходит из ближайшего цикла или switch — break;
79 Если (FontFilePath.IsEmpty())
81   Вызывает UE_LOGF(LogTerminal, Warning, "No system monospace font found. Falling back to engine default.")
82   Записывает в FontFilePath значение TerminalUtilities::GetEngineFallbackFontPath()
85 Вызывает UE_LOGF(LogTerminal, Display, "Using terminal font: %ls", *FontFilePath)
87 Записывает в TerminalFont значение MakeShared<FStandaloneCompositeFont>(NAME_None, FontFilePath, EFontHinting::Default, EFontLoadingPolicy::LazyLoad)
92 Перебор — for (const TCHAR* SymbolFontName : TerminalUtilities::GetSymbolFontNames())
94   Объявляет — const FString SymbolFontPath = TerminalUtilities::ResolveSystemFontPath(SymbolFontName);
95   Если (!SymbolFontPath.IsEmpty())
97     Объявляет — FCompositeSubFont& SymbolSubFont = TerminalFont->SubTypefaces.AddDefaulted_GetRef();
100     Вызывает SymbolSubFont.CharacterRanges.Add(FInt32Range(FInt32Range::BoundsType::Inclusive(0x2000), FInt32Range::BoundsType::Inclusive(0x2BFF)))
102     Вызывает SymbolSubFont.CharacterRanges.Add(FInt32Range(FInt32Range::BoundsType::Inclusive(0x2E80), FInt32Range::BoundsType::Inclusive(0x2FFF)))
103     Вызывает SymbolSubFont.Typeface.AppendFont(TEXT("Regular"), SymbolFontPath, EFontHinting::Default, EFontLoadingPolicy::LazyLoad)
104     Выходит из ближайшего цикла или switch — break;
108 Перебор — for (const TCHAR* EmojiFontName : TerminalUtilities::GetEmojiFontNames())
110   Объявляет — const FString EmojiFontPath = TerminalUtilities::ResolveSystemFontPath(EmojiFontName);
111   Если (!EmojiFontPath.IsEmpty())
113     Объявляет — FCompositeSubFont& EmojiSubFont = TerminalFont->SubTypefaces.AddDefaulted_GetRef();
115     Вызывает EmojiSubFont.CharacterRanges.Add(FInt32Range(FInt32Range::BoundsType::Inclusive(0x1F300), FInt32Range::BoundsType::Inclusive(0x1FAFF)))
116     Вызывает EmojiSubFont.Typeface.AppendFont(TEXT("Regular"), EmojiFontPath, EFontHinting::Default, EFontLoadingPolicy::LazyLoad)
117     Выходит из ближайшего цикла или switch — break;
122 Записывает в FontInfo значение FSlateFontInfo(TerminalFont, static_cast<float>(FontSize))
123 Записывает в FontInfo.FontFallback значение EFontFallback::FF_Max
125 Вызывает MeasureCellSize()
127 Записывает в ScrollBar значение InArgs._ExternalScrollbar
128 Если (ScrollBar.IsValid())
130   Вызывает ScrollBar->SetOnUserScrolled(FOnUserScrolled::CreateSP(this, &STerminal::HandleScrollBarScrolled))
131   Вызывает ScrollBar->SetState(0.0f, 1.0f)
134 Вызывает UE_LOGF(LogTerminal, VeryVerbose, "STerminal::Construct complete. CellSize=%.1fx%.1f", CellWidth, CellHeight)
137 Вызывает RegisterActiveTimer(0.016f, FWidgetActiveTimerDelegate::CreateSP(this, &STerminal::OnTick))
140 Вызывает RegisterActiveTimer(0.530f, FWidgetActiveTimerDelegate::CreateSP(this, &STerminal::OnCursorBlink))
142 Объявляет — TArray<TWeakPtr<STerminal>>& Registry = UE::Terminal::GetInstanceRegistry();
143 Вызывает Registry.RemoveAll([](const TWeakPtr<STerminal>& Weak) { return !Weak.IsValid(); })
144 Вызывает Registry.Add(SharedThis(this))
```

<a id="sym-329713"></a>

## STerminal::Construct::__anon827b82930102

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 143 · function

```
STerminal::Construct::__anon827b82930102(const TWeakPtr<STerminal>& Weak)
```

Лямбда AST · строки 143–143

```
143 Захват лямбды — []
143 Возвращает !Weak.IsValid()
```

<a id="sym-329714"></a>

## STerminal::ExecuteCommand

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 147 · function

```
void STerminal::ExecuteCommand(const FString & Command)
```

AST · строки 147–156

```
149 Если (!Session.IsValid())
151   Завершает вызов без значения
154 Объявляет — const FUtf8String CommandUtf8(Command + TEXT("\r"));
155 Вызывает Session->WriteInput(MakeArrayView(reinterpret_cast<const uint8*>(*CommandUtf8), CommandUtf8.Len()))
```

<a id="sym-329715"></a>

## STerminal::IsSessionRunning

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 158 · function

```
bool STerminal::IsSessionRunning() const
```

AST · строки 158–161

```
160 Возвращает Session.IsValid() && Session->IsRunning()
```

<a id="sym-329716"></a>

## STerminal::~STerminal

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 163 · function

```
STerminal::~STerminal()
```

AST · строки 163–172

```
165 Вызывает UE_LOGF(LogTerminal, VeryVerbose, "~STerminal: total bytes consumed by parser: %lld. Cursor at (%d,%d). Initialized: %d.", TotalBytesConsumed, Buffer.Cursor.Column, Buffer.Cursor.Row, bInitialized ? 1 : 0)
167 Если (Session.IsValid())
169   Вызывает Session->Shutdown()
170   Вызывает Session.Reset()
```

<a id="sym-329717"></a>

## STerminal::ComputeDesiredSize

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 174 · function

```
FVector2D STerminal::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

Возвращает результат FVector2D с аргументами ViewportColumns * CellWidth, ViewportRows * CellHeight. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает FVector2D(ViewportColumns * CellWidth, ViewportRows * CellHeight)
```

<a id="sym-329718"></a>

## STerminal::OnPaint

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 179 · function

```
int32 STerminal::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 179–213

```
181 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STerminal::OnPaint)
189 Объявляет — const FVector2D CurrentSize = AllottedGeometry.GetLocalSize();
190 Если (!bInitialized || !CurrentSize.Equals(LastAllocatedSize, 1.0f))
192   Записывает в LastAllocatedSize значение CurrentSize
193   Вызывает const_cast<STerminal*>(this)->UpdateViewportDimensions(AllottedGeometry)
197 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor(Buffer.DefaultCell.Background))
205 Если (bInitialized)
207   Вызывает PaintBackground(AllottedGeometry, OutDrawElements, ++LayerId)
208   Вызывает PaintText(AllottedGeometry, OutDrawElements, ++LayerId)
209   Вызывает PaintForeground(AllottedGeometry, OutDrawElements, ++LayerId)
212 Возвращает LayerId
```

<a id="sym-329719"></a>

## STerminal::ComputeForegroundColor

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 215 · function

```
FColor STerminal::ComputeForegroundColor(const FTerminalCell & Cell)
```

AST · строки 215–237

```
217 Объявляет — FColor Color = Cell.Foreground;
218 Если (Cell.Attributes & ETerminalAttribute::Inverse)
220   Записывает в Color значение Cell.Background
223 Если (Cell.Attributes & ETerminalAttribute::Bold)
225   Записывает в Color.R значение static_cast<uint8>(FMath::Min(255, Color.R + 60))
226   Записывает в Color.G значение static_cast<uint8>(FMath::Min(255, Color.G + 60))
227   Записывает в Color.B значение static_cast<uint8>(FMath::Min(255, Color.B + 60))
229 Иначе
229   Если (Cell.Attributes & ETerminalAttribute::Dim)
231     Обновляет Color.R операцией /= с 2
232     Обновляет Color.G операцией /= с 2
233     Обновляет Color.B операцией /= с 2
236 Возвращает Color
```

<a id="sym-329720"></a>

## STerminal::PaintBackground

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 239 · function

```
void STerminal::PaintBackground(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 239–302

```
241 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STerminal::PaintBackground)
243 Объявляет — const FColor DefaultBackground = Buffer.DefaultCell.Background;
244 Объявляет — const int32 TotalRows = Buffer.GetTotalRows();
245 Объявляет — const int32 Columns = Buffer.GetColumns();
247 Цикл — for (int32 ViewportRow = 0; ViewportRow < ViewportRows; ++ViewportRow)
249   Объявляет — const int32 AbsoluteRow = Buffer.GetAbsoluteRow(ViewportRow, ScrollOffset);
250   Если (AbsoluteRow < 0 || AbsoluteRow >= TotalRows)
252     Переходит к следующей итерации — continue;
255   Объявляет — const float Y = ViewportRow * CellHeight;
256   Объявляет — int32 Col = 0;
257   Цикл с условием — while (Col < Columns)
259     Объявляет — const FTerminalCell& StartCell = Buffer.GetCell(AbsoluteRow, Col);
261     Объявляет — FColor BackgroundColor = StartCell.Background;
262     Если (StartCell.Attributes & ETerminalAttribute::Inverse)
264       Записывает в BackgroundColor значение StartCell.Foreground
268     Объявляет — int32 RunEnd = Col + 1;
269     Цикл с условием — while (RunEnd < Columns)
271       Объявляет — const FTerminalCell& NextCell = Buffer.GetCell(AbsoluteRow, RunEnd);
273       Объявляет — FColor NextBackground = NextCell.Background;
274       Если (NextCell.Attributes & ETerminalAttribute::Inverse)
276         Записывает в NextBackground значение NextCell.Foreground
279       Если (NextBackground != BackgroundColor)
281         Выходит из ближайшего цикла или switch — break;
283       Операция — RunEnd++
286     Если (BackgroundColor != DefaultBackground)
288       Объявляет — const float X = Col * CellWidth;
289       Объявляет — const float RunWidth = (RunEnd - Col) * CellWidth;
290       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(RunWidth, CellHeight), FSlateLayoutTransform(FVector2D(X, Y))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor(BackgroundColor))
299     Записывает в Col значение RunEnd
```

<a id="sym-329721"></a>

## STerminal::PaintText

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 304 · function

```
void STerminal::PaintText(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 304–443

```
306 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STerminal::PaintText)
308 Объявляет — const int32 TotalRows = Buffer.GetTotalRows();
309 Объявляет — const int32 Columns = Buffer.GetColumns();
311 Цикл — for (int32 ViewportRow = 0; ViewportRow < ViewportRows; ++ViewportRow)
313   Объявляет — const int32 AbsoluteRow = Buffer.GetAbsoluteRow(ViewportRow, ScrollOffset);
314   Если (AbsoluteRow < 0 || AbsoluteRow >= TotalRows)
316     Переходит к следующей итерации — continue;
319   Объявляет — const float Y = ViewportRow * CellHeight;
324   Объявляет — int32 Col = 0;
325   Цикл с условием — while (Col < Columns)
327     Объявляет — const FTerminalCell& StartCell = Buffer.GetCell(AbsoluteRow, Col);
328     Объявляет — const FColor ForegroundColor = ComputeForegroundColor(StartCell);
329     Объявляет — const bool bStartMonoSafe = TerminalUtilities::IsMonospaceSafe(StartCell.Character);
331     Если (bStartMonoSafe)
334       Объявляет — FString BatchText;
335       Вызывает BatchText.Reserve(Columns - Col)
336       Вызывает BatchText.AppendChar(StartCell.Character)
337       Объявляет — int32 RunEnd = Col + 1;
338       Цикл с условием — while (RunEnd < Columns)
340         Объявляет — const FTerminalCell& NextCell = Buffer.GetCell(AbsoluteRow, RunEnd);
341         Если (!TerminalUtilities::IsMonospaceSafe(NextCell.Character))
343           Выходит из ближайшего цикла или switch — break;
346         Объявляет — const FColor NextForeground = ComputeForegroundColor(NextCell);
347         Если (NextForeground != ForegroundColor || NextCell.Attributes != StartCell.Attributes)
349           Выходит из ближайшего цикла или switch — break;
351         Вызывает BatchText.AppendChar(NextCell.Character)
352         Операция — RunEnd++
355       Объявляет — const float X = Col * CellWidth;
356       Объявляет — const float RunWidth = (RunEnd - Col) * CellWidth;
357       Объявляет — const FLinearColor DrawColor(ForegroundColor);
358       Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(RunWidth, CellHeight), FSlateLayoutTransform(FVector2D(X, Y))), BatchText, FontInfo, ESlateDrawEffect::None, DrawColor)
368       Если (StartCell.Attributes & ETerminalAttribute::Underline)
370         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(RunWidth, 1.0f), FSlateLayoutTransform(FVector2D(X, Y + CellHeight - 1.0f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, DrawColor)
380       Если (StartCell.Attributes & ETerminalAttribute::Strikethrough)
382         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(RunWidth, 1.0f), FSlateLayoutTransform(FVector2D(X, Y + CellHeight * 0.5f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, DrawColor)
391       Записывает в Col значение RunEnd
393     Иначе
401       Объявляет — const float CharX = Col * CellWidth;
402       Объявляет — const FString CharString(1, &StartCell.Character);
403       Объявляет — const FLinearColor DrawColor(ForegroundColor);
405       Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry( FVector2D(CellWidth, CellHeight), FSlateLayoutTransform(FVector2D(CharX, Y))), CharString, FontInfo, ESlateDrawEffect::None, DrawColor)
416       Если (StartCell.Attributes & ETerminalAttribute::Underline)
418         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(CellWidth, 1.0f), FSlateLayoutTransform(FVector2D(CharX, Y + CellHeight - 1.0f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, DrawColor)
428       Если (StartCell.Attributes & ETerminalAttribute::Strikethrough)
430         Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(CellWidth, 1.0f), FSlateLayoutTransform(FVector2D(CharX, Y + CellHeight * 0.5f))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, DrawColor)
439       Операция — Col++
```

<a id="sym-329722"></a>

## STerminal::PaintForeground

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 445 · function

```
void STerminal::PaintForeground(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

AST · строки 445–561

```
447 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(STerminal::PaintForeground)
450 Если (bHasSelection || bSelecting)
452   Объявляет — const FLinearColor SelectionColor(SelectionHighlightColor.ReinterpretAsLinear() * FLinearColor(1.0f, 1.0f, 1.0f, 0.35f));
453   Объявляет — const int32 TotalRows = Buffer.GetTotalRows();
454   Объявляет — const int32 Columns = Buffer.GetColumns();
456   Цикл — for (int32 ViewportRow = 0; ViewportRow < ViewportRows; ++ViewportRow)
458     Объявляет — const int32 AbsoluteRow = Buffer.GetAbsoluteRow(ViewportRow, ScrollOffset);
459     Если (AbsoluteRow < 0 || AbsoluteRow >= TotalRows)
461       Переходит к следующей итерации — continue;
464     Объявляет — const float Y = ViewportRow * CellHeight;
465     Объявляет — int32 Col = 0;
466     Цикл с условием — while (Col < Columns)
468       Если (!IsCellSelected(AbsoluteRow, Col))
470         Операция — Col++
471         Переходит к следующей итерации — continue;
475       Объявляет — int32 RunEnd = Col + 1;
476       Цикл с условием — while (RunEnd < Columns && IsCellSelected(AbsoluteRow, RunEnd))
478         Операция — RunEnd++
481       Объявляет — const float X = Col * CellWidth;
482       Объявляет — const float RunWidth = (RunEnd - Col) * CellWidth;
483       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(RunWidth, CellHeight), FSlateLayoutTransform(FVector2D(X, Y))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, SelectionColor)
491       Записывает в Col значение RunEnd
497 Если (Parser.bCursorVisible && Buffer.Cursor.bBlinkOn && ScrollOffset == 0)
499   Объявляет — const float CursorX = Buffer.Cursor.Column * CellWidth;
500   Объявляет — const float CursorY = Buffer.Cursor.Row * CellHeight;
502   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, AllottedGeometry.ToPaintGeometry(FVector2D(CellWidth, CellHeight), FSlateLayoutTransform(FVector2D(CursorX, CursorY))), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, FLinearColor(CursorDisplayColor))
512 Если (CVarTerminalDebugGlyphs.GetValueOnGameThread())
514   Объявляет — const int32 TotalRows = Buffer.GetTotalRows();
515   Объявляет — const int32 Columns = Buffer.GetColumns();
517   Цикл — for (int32 ViewportRow = 0; ViewportRow < ViewportRows; ++ViewportRow)
519     Объявляет — const int32 AbsoluteRow = Buffer.GetAbsoluteRow(ViewportRow, ScrollOffset);
520     Если (AbsoluteRow < 0 || AbsoluteRow >= TotalRows)
522       Переходит к следующей итерации — continue;
525     Объявляет — const float Y = ViewportRow * CellHeight;
527     Цикл — for (int32 Col = 0; Col < Columns; ++Col)
529       Объявляет — const FTerminalCell& Cell = Buffer.GetCell(AbsoluteRow, Col);
530       Если (Cell.Character == TEXT(' '))
532         Переходит к следующей итерации — continue;
535       Объявляет — const FLinearColor GlyphColor = FLinearColor::MakeFromHSV8(static_cast<uint8>((Col * 47 + ViewportRow * 131) % 256), 200, 255).CopyWithNewOpacity(0.25f);
536       Объявляет — const FLinearColor GlyphBorderColor = GlyphColor.CopyWithNewOpacity(0.7f);
538       Объявляет — const FVector2D GlyphPosition(Col * CellWidth, Y);
539       Объявляет — const FVector2D GlyphSize(CellWidth, CellHeight);
542       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(GlyphSize, FSlateLayoutTransform(GlyphPosition)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, GlyphColor)
551       Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId + 1, AllottedGeometry.ToPaintGeometry(FVector2D(1.0f, CellHeight), FSlateLayoutTransform(GlyphPosition)), FAppStyle::GetBrush("WhiteBrush"), ESlateDrawEffect::None, GlyphBorderColor)
```

<a id="sym-329723"></a>

## STerminal::OnKeyChar

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 563 · function

```
FReply STerminal::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

AST · строки 563–588

```
565 Если (!Session.IsValid())
567   Возвращает FReply::Unhandled()
570 Объявляет — const TCHAR Character = InCharacterEvent.GetCharacter();
573 Если (Character < 0x20)
575   Возвращает FReply::Unhandled()
579 Объявляет — const FUtf8String CharUtf8(FString(1, &Character));
580 Вызывает UE_LOGF(LogTerminal, VeryVerbose, "OnKeyChar: U+%04X (%d bytes UTF-8).", static_cast<uint32>(Character), CharUtf8.Len())
581 Вызывает Session->WriteInput(MakeArrayView(reinterpret_cast<const uint8*>(*CharUtf8), CharUtf8.Len()))
584 Записывает в ScrollOffset значение 0
585 Вызывает UpdateScrollBar()
587 Возвращает FReply::Handled()
```

<a id="sym-329724"></a>

## STerminal::HandleShiftArrowSelection

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 590 · function

```
TOptional<FReply> STerminal::HandleShiftArrowSelection(const FKeyEvent & InKeyEvent)
```

AST · строки 590–673

```
592 Объявляет — const FKey Key = InKeyEvent.GetKey();
593 Объявляет — const bool bArrow = Key == EKeys::Up || Key == EKeys::Down || Key == EKeys::Left || Key == EKeys::Right;
594 Если (!bArrow || !InKeyEvent.IsShiftDown() || InKeyEvent.IsControlDown())
596   Возвращает {}
599 Если (!bHasSelection)
602   Объявляет — const int32 CursorAbsoluteRow = Buffer.GetAbsoluteRow(Buffer.Cursor.Row, 0);
603   Записывает в SelectionAnchor значение FIntPoint(Buffer.Cursor.Column, CursorAbsoluteRow)
604   Записывает в SelectionActive значение SelectionAnchor
605   Записывает в bHasSelection значение true
608 Если (Key == EKeys::Up)
610   Если (SelectionActive.Y > 0)
612     Обновляет SelectionActive.Y операцией -= с 1
613     Объявляет — const int32 TopVisibleRow = Buffer.GetAbsoluteRow(0, ScrollOffset);
614     Если (SelectionActive.Y < TopVisibleRow)
616       Записывает в ScrollOffset значение FMath::Min(ScrollOffset + 1, Buffer.GetScrollbackLength())
617       Вызывает UpdateScrollBar()
621 Иначе
621   Если (Key == EKeys::Down)
623     Если (SelectionActive.Y < Buffer.GetTotalRows() - 1)
625       Обновляет SelectionActive.Y операцией += с 1
626       Объявляет — const int32 BottomVisibleRow = Buffer.GetAbsoluteRow(ViewportRows - 1, ScrollOffset);
627       Если (SelectionActive.Y > BottomVisibleRow)
629         Записывает в ScrollOffset значение FMath::Max(ScrollOffset - 1, 0)
630         Вызывает UpdateScrollBar()
634   Иначе
634     Если (Key == EKeys::Left)
636       Если (SelectionActive.X > 0)
638         Обновляет SelectionActive.X операцией -= с 1
640       Иначе
640         Если (SelectionActive.Y > 0)
642           Обновляет SelectionActive.Y операцией -= с 1
643           Записывает в SelectionActive.X значение Buffer.GetColumns() - 1
644           Объявляет — const int32 TopVisibleRow = Buffer.GetAbsoluteRow(0, ScrollOffset);
645           Если (SelectionActive.Y < TopVisibleRow)
647             Записывает в ScrollOffset значение FMath::Min(ScrollOffset + 1, Buffer.GetScrollbackLength())
648             Вызывает UpdateScrollBar()
652     Иначе
654       Если (SelectionActive.X < Buffer.GetColumns() - 1)
656         Обновляет SelectionActive.X операцией += с 1
658       Иначе
658         Если (SelectionActive.Y < Buffer.GetTotalRows() - 1)
660           Обновляет SelectionActive.Y операцией += с 1
661           Записывает в SelectionActive.X значение 0
662           Объявляет — const int32 BottomVisibleRow = Buffer.GetAbsoluteRow(ViewportRows - 1, ScrollOffset);
663           Если (SelectionActive.Y > BottomVisibleRow)
665             Записывает в ScrollOffset значение FMath::Max(ScrollOffset - 1, 0)
666             Вызывает UpdateScrollBar()
671 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
672 Возвращает FReply::Handled()
```

<a id="sym-329725"></a>

## STerminal::HandleCopyShortcut

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 675 · function

```
TOptional<FReply> STerminal::HandleCopyShortcut(const FKeyEvent & InKeyEvent,bool bCopyPasteModifier)
```

AST · строки 675–691

```
679 Если (!bCopyPasteModifier || InKeyEvent.GetKey() != EKeys::C || !bHasSelection)
681   Возвращает {}
684 Объявляет — FString SelectedText = GetSelectedText();
685 Вызывает SelectedText.ReplaceInline(TEXT("\r\n"), TEXT("\n"))
686 Вызывает SelectedText.ReplaceInline(TEXT("\r"), TEXT("\n"))
687 Вызывает SelectedText.ReplaceInline(TEXT("\n"), LINE_TERMINATOR)
688 Вызывает FPlatformApplicationMisc::ClipboardCopy(*SelectedText)
689 Вызывает ClearSelection()
690 Возвращает FReply::Handled()
```

<a id="sym-329726"></a>

## STerminal::HandlePasteShortcut

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 693 · function

```
TOptional<FReply> STerminal::HandlePasteShortcut(const FKeyEvent & InKeyEvent,bool bCopyPasteModifier)
```

AST · строки 693–724

```
695 Если (!bCopyPasteModifier || InKeyEvent.GetKey() != EKeys::V)
697   Возвращает {}
700 Объявляет — FString ClipboardText;
701 Вызывает FPlatformApplicationMisc::ClipboardPaste(ClipboardText)
702 Если (!ClipboardText.IsEmpty())
704   Вызывает ClipboardText.ReplaceInline(TEXT("\r\n"), TEXT("\n"))
705   Вызывает ClipboardText.ReplaceInline(TEXT("\r"), TEXT("\n"))
706   Объявляет — const FUtf8String ClipboardUtf8(ClipboardText);
707   Объявляет — TArray<uint8> UTF8Data;
708   Если (Parser.bBracketedPaste)
710     Объявляет — static const uint8 BracketOpen[] = { 0x1B, '[', '2', '0', '0', '~' };
711     Вызывает UTF8Data.Append(BracketOpen, UE_ARRAY_COUNT(BracketOpen))
713   Вызывает UTF8Data.Append(reinterpret_cast<const uint8*>(*ClipboardUtf8), ClipboardUtf8.Len())
714   Если (Parser.bBracketedPaste)
716     Объявляет — static const uint8 BracketClose[] = { 0x1B, '[', '2', '0', '1', '~' };
717     Вызывает UTF8Data.Append(BracketClose, UE_ARRAY_COUNT(BracketClose))
719   Вызывает Session->WriteInput(UTF8Data)
720   Записывает в ScrollOffset значение 0
721   Вызывает UpdateScrollBar()
723 Возвращает FReply::Handled()
```

<a id="sym-329727"></a>

## STerminal::OnKeyDown

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 726 · function

```
FReply STerminal::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 726–773

```
729 Если (TOptional<FReply> SelectionReply = HandleShiftArrowSelection(InKeyEvent))
731   Возвращает *SelectionReply
734 Если (!Session.IsValid())
736   Возвращает FReply::Unhandled()
741 Ветка препроцессора — #if PLATFORM_MAC
742   Объявляет — const bool bCopyPasteModifier = InKeyEvent.IsCommandDown();
743   Ветка препроцессора — #else
744     Объявляет — const bool bCopyPasteModifier = InKeyEvent.IsControlDown();
747 Если (TOptional<FReply> CopyReply = HandleCopyShortcut(InKeyEvent, bCopyPasteModifier))
749   Возвращает *CopyReply
751 Если (TOptional<FReply> PasteReply = HandlePasteShortcut(InKeyEvent, bCopyPasteModifier))
753   Возвращает *PasteReply
756 Объявляет — UE::Terminal::FKeyTranslationOptions TranslationOptions;
757 Записывает в TranslationOptions.bApplicationCursorKeys значение Parser.bApplicationCursorKeys
758 Объявляет — const TArray<uint8> SequenceData = UE::Terminal::TranslateKeyToBytes(InKeyEvent, TranslationOptions);
760 Если (SequenceData.Num() > 0)
762   Вызывает UE_LOGF(LogTerminal, VeryVerbose, "OnKeyDown: %ls (%d bytes).", *InKeyEvent.GetKey().ToString(), SequenceData.Num())
763   Вызывает Session->WriteInput(SequenceData)
764   Записывает в ScrollOffset значение 0
765   Вызывает UpdateScrollBar()
772 Возвращает FReply::Handled()
```

<a id="sym-329728"></a>

## STerminal::OnMouseButtonDown

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 775 · function

```
FReply STerminal::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 775–867

```
778 Если (Parser.MouseTrackingMode != FVTParser::EMouseTrackingMode::None)
780   Если (Session.IsValid())
782     Объявляет — const FVector2D LocalPosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
783     Объявляет — const int32 Col = FMath::Clamp(FMath::FloorToInt32(static_cast<float>(LocalPosition.X) / CellWidth), 0, Buffer.GetColumns() - 1);
784     Объявляет — const int32 Row = FMath::Clamp(FMath::FloorToInt32(static_cast<float>(LocalPosition.Y) / CellHeight), 0, ViewportRows - 1);
785     Объявляет — int32 Button = 0;
786     Если (MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
786       Записывает в Button значение 1
787     Иначе
787       Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
787         Записывает в Button значение 2
788     Вызывает SendMouseEvent(Button, Col, Row, false)
790   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
793 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
795   Объявляет — const FIntPoint Cell = PixelToCell(MyGeometry, MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()));
796   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
799   Если (CurrentTime - LastClickTime < 0.4 && Cell == LastClickCell)
801     Операция — ClickCount++
803   Иначе
805     Записывает в ClickCount значение 1
807   Записывает в LastClickTime значение CurrentTime
808   Записывает в LastClickCell значение Cell
810   Если (ClickCount == 2)
813     Объявляет — const int32 AbsRow = Cell.Y;
814     Объявляет — int32 WordStart = Cell.X;
815     Объявляет — int32 WordEnd = Cell.X;
818     Цикл с условием — while (WordStart > 0)
820       Объявляет — const FTerminalCell& PrevCell = Buffer.GetCell(AbsRow, WordStart - 1);
821       Если (FChar::IsWhitespace(PrevCell.Character) || PrevCell.Character == TEXT('\0'))
823         Выходит из ближайшего цикла или switch — break;
825       Операция — WordStart--
828     Цикл с условием — while (WordEnd < Buffer.GetColumns() - 1)
830       Объявляет — const FTerminalCell& NextCell = Buffer.GetCell(AbsRow, WordEnd + 1);
831       Если (FChar::IsWhitespace(NextCell.Character) || NextCell.Character == TEXT('\0'))
833         Выходит из ближайшего цикла или switch — break;
835       Операция — WordEnd++
838     Записывает в SelectionAnchor значение FIntPoint(WordStart, AbsRow)
839     Записывает в SelectionActive значение FIntPoint(WordEnd, AbsRow)
840     Записывает в bHasSelection значение true
841     Записывает в bSelecting значение false
842     Вызывает Invalidate(EInvalidateWidgetReason::Paint)
843     Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
845   Иначе
845     Если (ClickCount >= 3)
848       Объявляет — const int32 AbsRow = Cell.Y;
849       Записывает в SelectionAnchor значение FIntPoint(0, AbsRow)
850       Записывает в SelectionActive значение FIntPoint(Buffer.GetColumns() - 1, AbsRow)
851       Записывает в bHasSelection значение true
852       Записывает в bSelecting значение false
853       Вызывает Invalidate(EInvalidateWidgetReason::Paint)
854       Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
858   Записывает в SelectionAnchor значение Cell
859   Записывает в SelectionActive значение Cell
860   Записывает в bSelecting значение true
861   Записывает в bHasSelection значение false
863   Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
866 Возвращает FReply::Unhandled()
```

<a id="sym-329729"></a>

## STerminal::OnMouseButtonUp

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 869 · function

```
FReply STerminal::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 869–904

```
872 Если (Parser.MouseTrackingMode != FVTParser::EMouseTrackingMode::None)
874   Если (Session.IsValid())
876     Объявляет — const FVector2D LocalPosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
877     Объявляет — const int32 Col = FMath::Clamp(FMath::FloorToInt32(static_cast<float>(LocalPosition.X) / CellWidth), 0, Buffer.GetColumns() - 1);
878     Объявляет — const int32 Row = FMath::Clamp(FMath::FloorToInt32(static_cast<float>(LocalPosition.Y) / CellHeight), 0, ViewportRows - 1);
879     Объявляет — int32 Button = 0;
880     Если (MouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton)
880       Записывает в Button значение 1
881     Иначе
881       Если (MouseEvent.GetEffectingButton() == EKeys::RightMouseButton)
881         Записывает в Button значение 2
882     Вызывает SendMouseEvent(Button, Col, Row, true)
884   Возвращает FReply::Handled().ReleaseMouseCapture()
887 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bSelecting)
889   Записывает в bSelecting значение false
890   Записывает в SelectionAutoScrollDirection значение 0
891   Если (SelectionAnchor != SelectionActive)
893     Записывает в bHasSelection значение true
895   Иначе
897     Записывает в bHasSelection значение false
899   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
900   Возвращает FReply::Handled().ReleaseMouseCapture()
903 Возвращает FReply::Handled().ReleaseMouseCapture()
```

<a id="sym-329730"></a>

## STerminal::OnMouseMove

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 906 · function

```
FReply STerminal::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 906–972

```
910 Если (Parser.MouseTrackingMode != FVTParser::EMouseTrackingMode::None)
913   Объявляет — int32 HeldButton = 3;
914   Если (MouseEvent.IsMouseButtonDown(EKeys::LeftMouseButton))
914     Записывает в HeldButton значение 0
915   Иначе
915     Если (MouseEvent.IsMouseButtonDown(EKeys::MiddleMouseButton))
915       Записывает в HeldButton значение 1
916     Иначе
916       Если (MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
916         Записывает в HeldButton значение 2
918   Если (Parser.MouseTrackingMode == FVTParser::EMouseTrackingMode::Any || (Parser.MouseTrackingMode == FVTParser::EMouseTrackingMode::ButtonEvent && HeldButton != 3))
921     Если (Session.IsValid())
923       Объявляет — const FVector2D LocalPosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
924       Объявляет — const int32 Col = FMath::Clamp(FMath::FloorToInt32(static_cast<float>(LocalPosition.X) / CellWidth), 0, Buffer.GetColumns() - 1);
925       Объявляет — const int32 Row = FMath::Clamp(FMath::FloorToInt32(static_cast<float>(LocalPosition.Y) / CellHeight), 0, ViewportRows - 1);
926       Объявляет — const int32 MotionButton = 32 + HeldButton;
927       Вызывает SendMouseEvent(MotionButton, Col, Row, false)
929     Возвращает FReply::Handled()
933 Если (bSelecting)
935   Объявляет — const FVector2D LocalPosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
936   Объявляет — const float ViewportHeight = ViewportRows * CellHeight;
937   Объявляет — const int32 Col = FMath::Clamp(FMath::FloorToInt32(static_cast<float>(LocalPosition.X) / CellWidth), 0, Buffer.GetColumns() - 1);
939   Если (LocalPosition.Y < 0.0f)
942     Объявляет — const int32 LinesToScroll = FMath::Clamp(FMath::CeilToInt32(-LocalPosition.Y / CellHeight), 1, 5);
943     Объявляет — const int32 MaxScrollback = Buffer.GetScrollbackLength();
944     Записывает в ScrollOffset значение FMath::Clamp(ScrollOffset + LinesToScroll, 0, MaxScrollback)
945     Записывает в SelectionActive значение FIntPoint(Col, Buffer.GetAbsoluteRow(0, ScrollOffset))
946     Записывает в SelectionAutoScrollDirection значение LinesToScroll
947     Записывает в SelectionAutoScrollAccumulator значение 0.0f
948     Вызывает UpdateScrollBar()
950   Иначе
950     Если (LocalPosition.Y >= ViewportHeight)
953       Объявляет — const int32 LinesToScroll = FMath::Clamp(FMath::CeilToInt32((LocalPosition.Y - ViewportHeight) / CellHeight), 1, 5);
954       Записывает в ScrollOffset значение FMath::Max(0, ScrollOffset - LinesToScroll)
955       Записывает в SelectionActive значение FIntPoint(Col, Buffer.GetAbsoluteRow(ViewportRows - 1, ScrollOffset))
956       Записывает в SelectionAutoScrollDirection значение -LinesToScroll
957       Записывает в SelectionAutoScrollAccumulator значение 0.0f
958       Вызывает UpdateScrollBar()
960     Иначе
963       Записывает в SelectionAutoScrollDirection значение 0
964       Записывает в SelectionActive значение PixelToCell(MyGeometry, LocalPosition)
967   Вызывает Invalidate(EInvalidateWidgetReason::Paint)
968   Возвращает FReply::Handled()
971 Возвращает FReply::Unhandled()
```

<a id="sym-329731"></a>

## STerminal::OnMouseWheel

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 974 · function

```
FReply STerminal::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 974–1018

```
976 Если (MouseEvent.IsControlDown())
978   Объявляет — UTerminalSettings* Settings = GetMutableDefault<UTerminalSettings>();
979   Объявляет — const int32 Delta = MouseEvent.GetWheelDelta() > 0 ? 1 : -1;
980   Записывает в Settings->FontSize значение FMath::Clamp(Settings->FontSize + Delta, 6, 72)
981   Вызывает Settings->SaveConfig()
982   Записывает в FontInfo значение FSlateFontInfo(TerminalFont, static_cast<float>(Settings->FontSize))
983   Записывает в FontInfo.FontFallback значение EFontFallback::FF_Max
984   Записывает в LastAllocatedSize значение FVector2D::ZeroVector
985   Вызывает Invalidate(EInvalidateWidgetReason::Layout)
986   Возвращает FReply::Handled()
990 Если (Parser.MouseTrackingMode != FVTParser::EMouseTrackingMode::None)
992   Если (Session.IsValid())
994     Объявляет — const FVector2D LocalPosition = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
995     Объявляет — const int32 Col = FMath::Clamp(FMath::FloorToInt32(static_cast<float>(LocalPosition.X) / CellWidth), 0, Buffer.GetColumns() - 1);
996     Объявляет — const int32 Row = FMath::Clamp(FMath::FloorToInt32(static_cast<float>(LocalPosition.Y) / CellHeight), 0, ViewportRows - 1);
997     Объявляет — const int32 WheelButton = MouseEvent.GetWheelDelta() > 0 ? 64 : 65;
998     Вызывает SendMouseEvent(WheelButton, Col, Row, false)
1000   Возвращает FReply::Handled()
1004 Если (Buffer.IsAlternateBufferActive())
1006   Возвращает FReply::Handled()
1009 Объявляет — const float Delta = MouseEvent.GetWheelDelta();
1010 Объявляет — const int32 LinesToScroll = FMath::Clamp(FMath::RoundToInt32(Delta) * 3, -ViewportRows, ViewportRows);
1012 Объявляет — const int32 MaxScrollback = Buffer.GetScrollbackLength();
1013 Записывает в ScrollOffset значение FMath::Clamp(ScrollOffset + LinesToScroll, 0, MaxScrollback)
1015 Вызывает UpdateScrollBar()
1016 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1017 Возвращает FReply::Handled()
```

<a id="sym-329732"></a>

## STerminal::OnMouseButtonDoubleClick

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1020 · function

```
FReply STerminal::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

Возвращает результат FReply::Handled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1020–1024

```
1023 Возвращает FReply::Handled()
```

<a id="sym-329733"></a>

## STerminal::OnFocusReceived

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1026 · function

```
FReply STerminal::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 1026–1032

```
1028 Записывает в bHasFocus значение true
1029 Записывает в Buffer.Cursor.bBlinkOn значение true
1030 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1031 Возвращает FReply::Handled()
```

<a id="sym-329734"></a>

## STerminal::OnFocusLost

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1034 · function

```
void STerminal::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 1034–1044

```
1036 Записывает в bHasFocus значение false
1037 Записывает в Buffer.Cursor.bBlinkOn значение true
1040 Записывает в bSelecting значение false
1041 Записывает в SelectionAutoScrollDirection значение 0
1043 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-329735"></a>

## STerminal::OnCursorQuery

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1046 · function

```
FCursorReply STerminal::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

Возвращает результат FCursorReply::Cursor с аргументами EMouseCursor::TextEditBeam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1046–1049

```
1048 Возвращает FCursorReply::Cursor(EMouseCursor::TextEditBeam)
```

<a id="sym-329736"></a>

## STerminal::OnTick

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1051 · function

```
EActiveTimerReturnType STerminal::OnTick(double InCurrentTime,float InDeltaTime)
```

AST · строки 1051–1155

```
1053 Если (!bInitialized || !Session.IsValid())
1055   Возвращает EActiveTimerReturnType::Continue
1059 Если (bSelecting && SelectionAutoScrollDirection != 0)
1061   Обновляет SelectionAutoScrollAccumulator операцией += с InDeltaTime
1062   Объявляет — static constexpr float AutoScrollInterval = 0.05f;
1063   Если (SelectionAutoScrollAccumulator >= AutoScrollInterval)
1065     Обновляет SelectionAutoScrollAccumulator операцией -= с AutoScrollInterval
1066     Объявляет — const int32 MaxScrollback = Buffer.GetScrollbackLength();
1067     Записывает в ScrollOffset значение FMath::Clamp(ScrollOffset + SelectionAutoScrollDirection, 0, MaxScrollback)
1069     Если (SelectionAutoScrollDirection > 0)
1072       Записывает в SelectionActive.Y значение Buffer.GetAbsoluteRow(0, ScrollOffset)
1074     Иначе
1077       Записывает в SelectionActive.Y значение Buffer.GetAbsoluteRow(ViewportRows - 1, ScrollOffset)
1080     Вызывает UpdateScrollBar()
1081     Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1086 Объявляет — TArray<uint8> Output = Session->ConsumeOutput();
1089 Если (PendingParseData.Num() > 0)
1091   Вызывает PendingParseData.Append(Output)
1092   Записывает в Output значение MoveTemp(PendingParseData)
1093   Вызывает PendingParseData.Reset()
1096 Если (Output.Num() > 0)
1098   Записывает в LastOutputTime значение InCurrentTime
1100   Если (!bReceivedFirstOutput)
1102     Записывает в bReceivedFirstOutput значение true
1103     Вызывает UE_LOGF(LogTerminal, VeryVerbose, "OnTick: first output consumed (%d bytes). Cursor at (%d,%d).", Output.Num(), Buffer.Cursor.Column, Buffer.Cursor.Row)
1106   Объявляет — const int32 BytesToParse = FMath::Min(Output.Num(), ParseBudgetPerTick);
1107   Вызывает Parser.Parse(Output.GetData(), BytesToParse)
1108   Обновляет TotalBytesConsumed операцией += с BytesToParse
1110   Вызывает UE_LOGF(LogTerminal, VeryVerbose, "OnTick: parsed %d bytes (total consumed: %lld). Cursor at (%d,%d). Parser state: %ls.", BytesToParse, TotalBytesConsumed, Buffer.Cursor.Column, Buffer.Cursor.Row, *Parser.GetDebugStateName())
1113   Если (TotalBytesConsumed <= 4096)
1115     Объявляет — FString HexDump;
1116     Вызывает HexDump.Reserve(BytesToParse * 3 + 1)
1117     Цикл — for (int32 i = 0; i < BytesToParse; ++i)
1119       Обновляет HexDump операцией += с FString::Printf(TEXT("%02X "), Output[i])
1121     Вызывает UE_LOGF(LogTerminal, VeryVerbose, "OnTick: raw hex [%d bytes]: %ls", BytesToParse, *HexDump)
1125   Если (BytesToParse < Output.Num())
1127     Вызывает PendingParseData.Append(Output.GetData() + BytesToParse, Output.Num() - BytesToParse)
1131   Если (Parser.ResponseBuffer.Num() > 0)
1133     Вызывает Session->WriteInput(Parser.ResponseBuffer)
1134     Вызывает Parser.ResponseBuffer.Reset()
1139   Если (!Parser.bSynchronizedOutput)
1141     Вызывает UpdateScrollBar()
1142     Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1145   Вызывает OnOutputReceived.Broadcast(BytesToParse)
1147 Иначе
1147   Если (LastOutputTime > 0.0 && InCurrentTime - LastHeartbeatLogTime >= 5.0)
1149     Записывает в LastHeartbeatLogTime значение InCurrentTime
1150     Объявляет — const double SilenceDuration = InCurrentTime - LastOutputTime;
1151     Вызывает UE_LOGF(LogTerminal, VeryVerbose, "OnTick: no output for %.1fs. Process running: %d. Total bytes consumed: %lld. HasFocus: %d.", SilenceDuration, Session->IsRunning() ? 1 : 0, TotalBytesConsumed, bHasFocus ? 1 : 0)
1154 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-329737"></a>

## STerminal::OnCursorBlink

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1157 · function

```
EActiveTimerReturnType STerminal::OnCursorBlink(double InCurrentTime,float InDeltaTime)
```

AST · строки 1157–1167

```
1159 Если (!bInitialized || !bHasFocus)
1161   Возвращает EActiveTimerReturnType::Continue
1164 Записывает в Buffer.Cursor.bBlinkOn значение !Buffer.Cursor.bBlinkOn
1165 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
1166 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-329738"></a>

## STerminal::MeasureCellSize

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1169 · function

```
void STerminal::MeasureCellSize(float LayoutScale)
```

AST · строки 1169–1181

```
1175 Объявляет — const TSharedRef<FSlateFontCache> FontCache = FSlateApplication::Get().GetRenderer()->GetFontCache();
1176 Объявляет — FCharacterList& CharacterList = FontCache->GetCharacterList(FontInfo, LayoutScale);
1177 Объявляет — const FCharacterEntry& Entry = CharacterList.GetCharacter(TEXT('M'), FontInfo.FontFallback);
1179 Записывает в CellWidth значение FMath::Max(1.0f, static_cast<float>(Entry.XAdvance) / LayoutScale)
1180 Записывает в CellHeight значение FMath::Max(1.0f, static_cast<float>(CharacterList.GetMaxHeight()) / LayoutScale)
```

<a id="sym-329739"></a>

## STerminal::InitializeTerminal

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1183 · function

```
void STerminal::InitializeTerminal()
```

AST · строки 1183–1244

```
1185 Объявляет — const UTerminalSettings* Settings = GetDefault<UTerminalSettings>();
1186 Объявляет — const int32 ScrollbackLimit = Settings ? Settings->ScrollbackLimit : 131072;
1188 Вызывает UE_LOGF(LogTerminal, VeryVerbose, "InitializeTerminal: %dx%d, scrollback=%d.", ViewportColumns, ViewportRows, ScrollbackLimit)
1190 Вызывает Buffer.Initialize(ViewportColumns, ViewportRows, ScrollbackLimit)
1191 Вызывает Parser.SetBuffer(&Buffer)
1194 Если (GEditor)
1196   Если (UTerminalSubsystem* Subsystem = GEditor->GetEditorSubsystem<UTerminalSubsystem>())
1198     Вызывает ApplyColorScheme(Subsystem->GetActiveColorScheme())
1203 Вызывает Parser.InitializeTabStops()
1206 Объявляет — FString SessionError;
1207 Записывает в Session значение ITerminalSession::CreateForCurrentPlatform(SessionError)
1209 Если (!Session.IsValid() && !SessionError.IsEmpty())
1211   Вызывает UE_LOGF(LogTerminal, Error, "%ls", *SessionError)
1213   Объявляет — const FUtf8String DisplayErrorUtf8(FString::Printf(TEXT("\r\nError: %s\r\n"), *SessionError));
1214   Вызывает Parser.Parse(reinterpret_cast<const uint8*>(*DisplayErrorUtf8), DisplayErrorUtf8.Len())
1217 Если (Session.IsValid())
1219   Объявляет — const FString ShellPath = Settings ? Settings->ShellExecutablePath : FString();
1220   Объявляет — const FString WorkingDirectory = FPaths::ConvertRelativePathToFull(FPaths::RootDir());
1221   Вызывает Session->OnProcessExited.BindSP(this, &STerminal::HandleProcessExited)
1222   Если (!Session->Create(ShellPath, WorkingDirectory, ViewportColumns, ViewportRows))
1224     Вызывает UE_LOGF(LogTerminal, Error, "Failed to create terminal session.")
1225     Вызывает Session.Reset()
1227     Объявляет — const FUtf8String ErrorUtf8(TEXT("\r\nError: Failed to create terminal session. Check the output log for details.\r\n"));
1228     Вызывает Parser.Parse(reinterpret_cast<const uint8*>(*ErrorUtf8), ErrorUtf8.Len())
1230   Иначе
1230     Если (Settings)
1232       Перебор — for (const FString& StartupCommand : Settings->StartupCommands)
1234         Если (!StartupCommand.IsEmpty())
1236           Вызывает ExecuteCommand(StartupCommand)
1242 Записывает в bInitialized значение true
1243 Вызывает UpdateScrollBar()
```

<a id="sym-329740"></a>

## STerminal::UpdateViewportDimensions

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1246 · function

```
void STerminal::UpdateViewportDimensions(const FGeometry & AllottedGeometry)
```

AST · строки 1246–1293

```
1249 Вызывает MeasureCellSize(AllottedGeometry.Scale)
1251 Объявляет — const FVector2D Size = AllottedGeometry.GetLocalSize();
1252 Объявляет — const int32 NewColumns = FMath::Max(1, FMath::FloorToInt32(static_cast<float>(Size.X) / CellWidth));
1253 Объявляет — const int32 NewRows = FMath::Max(1, FMath::FloorToInt32(static_cast<float>(Size.Y) / CellHeight));
1255 Если (!bInitialized)
1261   Объявляет — static constexpr int32 MinimumColumns = 2;
1262   Объявляет — static constexpr int32 MinimumRows = 1;
1263   Если (NewColumns < MinimumColumns || NewRows < MinimumRows)
1265     Вызывает UE_LOGF(LogTerminal, VeryVerbose, "Deferring initialization: geometry %dx%d below minimum %dx%d.", NewColumns, NewRows, MinimumColumns, MinimumRows)
1266     Завершает вызов без значения
1269   Вызывает UE_LOGF(LogTerminal, VeryVerbose, "First valid geometry received: %dx%d. Initializing terminal.", NewColumns, NewRows)
1270   Записывает в ViewportColumns значение NewColumns
1271   Записывает в ViewportRows значение NewRows
1272   Вызывает InitializeTerminal()
1273   Завершает вызов без значения
1276 Если (NewColumns != ViewportColumns || NewRows != ViewportRows)
1278   Вызывает UE_LOGF(LogTerminal, VeryVerbose, "Viewport resized: %dx%d -> %dx%d.", ViewportColumns, ViewportRows, NewColumns, NewRows)
1280   Записывает в ViewportColumns значение NewColumns
1281   Записывает в ViewportRows значение NewRows
1282   Вызывает Buffer.Resize(ViewportColumns, ViewportRows)
1284   Если (Session.IsValid())
1286     Вызывает Session->Resize(ViewportColumns, ViewportRows)
1290   Вызывает Parser.InitializeTabStops()
1291   Вызывает UpdateScrollBar()
```

<a id="sym-329741"></a>

## STerminal::PixelToCell

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1295 · function

```
FIntPoint STerminal::PixelToCell(const FGeometry & MyGeometry,const FVector2D & LocalPosition) const
```

AST · строки 1295–1306

```
1297 Если (Buffer.GetColumns() <= 0 || ViewportRows <= 0)
1299   Возвращает FIntPoint(0, 0)
1302 Объявляет — const int32 Col = FMath::Clamp(FMath::FloorToInt32(static_cast<float>(LocalPosition.X) / CellWidth), 0, Buffer.GetColumns() - 1);
1303 Объявляет — const int32 ViewportRow = FMath::Clamp(FMath::FloorToInt32(static_cast<float>(LocalPosition.Y) / CellHeight), 0, ViewportRows - 1);
1304 Объявляет — const int32 AbsoluteRow = Buffer.GetAbsoluteRow(ViewportRow, ScrollOffset);
1305 Возвращает FIntPoint(Col, AbsoluteRow)
```

<a id="sym-329742"></a>

## STerminal::IsCellSelected

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1308 · function

```
bool STerminal::IsCellSelected(int32 AbsoluteRow,int32 Column) const
```

AST · строки 1308–1344

```
1310 Если (!bHasSelection && !bSelecting)
1312   Возвращает false
1316 Объявляет — FIntPoint Start = SelectionAnchor;
1317 Объявляет — FIntPoint End = SelectionActive;
1318 Если (Start.Y > End.Y || (Start.Y == End.Y && Start.X > End.X))
1320   Вызывает Swap(Start, End)
1323 Если (AbsoluteRow < Start.Y || AbsoluteRow > End.Y)
1325   Возвращает false
1328 Если (AbsoluteRow == Start.Y && AbsoluteRow == End.Y)
1330   Возвращает Column >= Start.X && Column <= End.X
1333 Если (AbsoluteRow == Start.Y)
1335   Возвращает Column >= Start.X
1338 Если (AbsoluteRow == End.Y)
1340   Возвращает Column <= End.X
1343 Возвращает true
```

<a id="sym-329743"></a>

## STerminal::GetSelectedText

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1346 · function

```
FString STerminal::GetSelectedText() const
```

AST · строки 1346–1361

```
1348 Если (!bHasSelection)
1350   Возвращает FString()
1353 Объявляет — FIntPoint Start = SelectionAnchor;
1354 Объявляет — FIntPoint End = SelectionActive;
1355 Если (Start.Y > End.Y || (Start.Y == End.Y && Start.X > End.X))
1357   Вызывает Swap(Start, End)
1360 Возвращает Buffer.GetTextInRange(Start.Y, Start.X, End.Y, End.X)
```

<a id="sym-329744"></a>

## STerminal::ClearSelection

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1363 · function

```
void STerminal::ClearSelection()
```

AST · строки 1363–1371

```
1365 Записывает в bSelecting значение false
1366 Записывает в bHasSelection значение false
1367 Записывает в SelectionAutoScrollDirection значение 0
1368 Записывает в SelectionAnchor значение FIntPoint(-1, -1)
1369 Записывает в SelectionActive значение FIntPoint(-1, -1)
1370 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-329745"></a>

## STerminal::ApplyColorScheme

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1373 · function

```
void STerminal::ApplyColorScheme(const FTerminalColorScheme & Scheme)
```

AST · строки 1373–1390

```
1375 Записывает в Buffer.DefaultCell.Foreground значение Scheme.DefaultForeground.ToFColor(true)
1376 Записывает в Buffer.DefaultCell.Background значение Scheme.DefaultBackground.ToFColor(true)
1377 Записывает в Parser.CurrentForeground значение Buffer.DefaultCell.Foreground
1378 Записывает в Parser.CurrentBackground значение Buffer.DefaultCell.Background
1380 Записывает в SelectionHighlightColor значение Scheme.SelectionColor.ToFColor(true)
1381 Записывает в CursorDisplayColor значение Scheme.CursorColor.ToFColor(true)
1382 Записывает в CursorDisplayColor.A значение 180
1385 Объявляет — const int32 PaletteCount = FMath::Min(Scheme.Palette.Num(), 16);
1386 Цикл — for (int32 Index = 0; Index < PaletteCount; ++Index)
1388   Записывает в Parser.AnsiPalette[Index] значение Scheme.Palette[Index].ToFColor(true)
```

<a id="sym-329746"></a>

## STerminal::UpdateScrollBar

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1392 · function

```
void STerminal::UpdateScrollBar()
```

AST · строки 1392–1421

```
1394 Если (!ScrollBar.IsValid())
1396   Завершает вызов без значения
1400 Если (Buffer.IsAlternateBufferActive())
1402   Вызывает ScrollBar->SetVisibility(EVisibility::Collapsed)
1403   Завершает вызов без значения
1405 Вызывает ScrollBar->SetVisibility(EVisibility::Visible)
1407 Объявляет — const int32 ScrollbackLength = Buffer.GetScrollbackLength();
1408 Если (ScrollbackLength <= 0)
1410   Вызывает ScrollBar->SetState(0.0f, 1.0f)
1411   Завершает вызов без значения
1414 Объявляет — const float TotalLines = static_cast<float>(ScrollbackLength + ViewportRows);
1415 Объявляет — const float ThumbSize = static_cast<float>(ViewportRows) / TotalLines;
1418 Объявляет — const float ScrollFraction = static_cast<float>(ScrollOffset) / static_cast<float>(ScrollbackLength);
1419 Объявляет — const float ThumbOffset = (1.0f - ScrollFraction) * (1.0f - ThumbSize);
1420 Вызывает ScrollBar->SetState(ThumbOffset, ThumbSize)
```

<a id="sym-329747"></a>

## STerminal::HandleScrollBarScrolled

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1423 · function

```
void STerminal::HandleScrollBarScrolled(float InScrollOffsetFraction)
```

AST · строки 1423–1444

```
1425 Если (Buffer.IsAlternateBufferActive())
1427   Завершает вызов без значения
1430 Объявляет — const int32 ScrollbackLength = Buffer.GetScrollbackLength();
1431 Если (ScrollbackLength <= 0)
1433   Завершает вызов без значения
1436 Объявляет — const float TotalLines = static_cast<float>(ScrollbackLength + ViewportRows);
1437 Объявляет — const float ThumbSize = static_cast<float>(ViewportRows) / TotalLines;
1439 Объявляет — const float MaxOffset = FMath::Max(1.0f - ThumbSize, UE_SMALL_NUMBER);
1440 Объявляет — const float ScrollFraction = 1.0f - InScrollOffsetFraction / MaxOffset;
1441 Записывает в ScrollOffset значение FMath::Clamp(FMath::RoundToInt32(ScrollFraction * static_cast<float>(ScrollbackLength)), 0, ScrollbackLength)
1442 Вызывает UpdateScrollBar()
1443 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-329748"></a>

## STerminal::SendMouseEvent

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1446 · function

```
void STerminal::SendMouseEvent(int32 Button,int32 Column,int32 Row,bool bRelease)
```

AST · строки 1446–1474

```
1448 Если (!Session.IsValid())
1450   Завершает вызов без значения
1454 Объявляет — const int32 Col1 = Column + 1;
1455 Объявляет — const int32 Row1 = Row + 1;
1457 Если (Parser.bSGRMouseEncoding)
1460   Объявляет — const TCHAR Suffix = bRelease ? TEXT('m') : TEXT('M');
1461   Объявляет — const FString Sequence = FString::Printf(TEXT("\x1B[<%d;%d;%d%c"), Button, Col1, Row1, Suffix);
1462   Объявляет — const FTCHARToUTF8 Utf8(*Sequence);
1463   Вызывает Session->WriteInput(MakeArrayView(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length()))
1465 Иначе
1468   Объявляет — const uint8 Cb = static_cast<uint8>((bRelease ? 3 : Button) + 32);
1469   Объявляет — const uint8 Cx = static_cast<uint8>(FMath::Min(Col1 + 32, 255));
1470   Объявляет — const uint8 Cy = static_cast<uint8>(FMath::Min(Row1 + 32, 255));
1471   Объявляет — const uint8 Bytes[] = { 0x1B, '[', 'M', Cb, Cx, Cy };
1472   Вызывает Session->WriteInput(Bytes)
```

<a id="sym-329749"></a>

## STerminal::HandleProcessExited

Plugins/Experimental/Terminal/Source/Terminal/Private/STerminal.cpp, строка 1476 · function

```
void STerminal::HandleProcessExited(int32 ExitCode)
```

AST · строки 1476–1500

```
1478 Вызывает UE_LOGF(LogTerminal, Display, "Shell process exited with code %d.", ExitCode)
1483 Если (Session.IsValid())
1485   Объявляет — const TArray<uint8> RemainingOutput = Session->ConsumeOutput();
1486   Если (RemainingOutput.Num() > 0)
1488     Вызывает Parser.Parse(RemainingOutput.GetData(), RemainingOutput.Num())
1493 Объявляет — const FUtf8String ExitUtf8(FString::Printf(TEXT("\r\n[Process exited with code %d]\r\n"), ExitCode));
1494 Вызывает Parser.Parse(reinterpret_cast<const uint8*>(*ExitUtf8), ExitUtf8.Len())
1496 Записывает в bSessionDead значение true
1497 Вызывает Session.Reset()
1498 Вызывает UpdateScrollBar()
1499 Вызывает Invalidate(EInvalidateWidgetReason::Paint)
```

<a id="sym-329750"></a>

## FTerminalBuffer::FTerminalBuffer

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 5 · function

```
FTerminalBuffer::FTerminalBuffer()
```

AST · строки 5–7

```
6 Пустое тело функции.
```

<a id="sym-329751"></a>

## FTerminalBuffer::Initialize

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 9 · function

```
void FTerminalBuffer::Initialize(int32 InColumns,int32 InViewportRows,int32 InScrollbackLimit)
```

AST · строки 9–26

```
11 Записывает в Columns значение FMath::Max(1, InColumns)
12 Записывает в ViewportRows значение FMath::Max(1, InViewportRows)
13 Записывает в ScrollbackLimit значение FMath::Max(0, InScrollbackLimit)
15 Объявляет — const int32 MaxRows = ViewportRows + ScrollbackLimit;
16 Вызывает Rows.SetNum(MaxRows)
17 Записывает в RingStart значение 0
18 Записывает в TotalRowsWritten значение ViewportRows
20 Цикл — for (int32 Index = 0; Index < ViewportRows; ++Index)
22   Вызывает EnsureRow(Index)
25 Записывает в Cursor значение FTerminalCursor()
```

<a id="sym-329752"></a>

## FTerminalBuffer::Resize

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 28 · function

```
void FTerminalBuffer::Resize(int32 InColumns,int32 InViewportRows)
```

AST · строки 28–96

```
30 Если (InColumns == Columns && InViewportRows == ViewportRows)
32   Завершает вызов без значения
36 Объявляет — const int32 OldTotalRows = GetTotalRows();
37 Объявляет — TArray<TArray<FTerminalCell>> OldContent;
38 Вызывает OldContent.Reserve(OldTotalRows)
39 Цикл — for (int32 Index = 0; Index < OldTotalRows; ++Index)
41   Объявляет — const int32 RingIndex = GetRingIndex(Index);
42   Если (Rows.IsValidIndex(RingIndex) && Rows[RingIndex].Num() > 0)
44     Вызывает OldContent.Add(MoveTemp(Rows[RingIndex]))
46   Иначе
48     Объявляет — TArray<FTerminalCell> BlankRow;
49     Вызывает BlankRow.SetNum(Columns)
50     Перебор — for (FTerminalCell& Cell : BlankRow)
52       Записывает в Cell значение DefaultCell
54     Вызывает OldContent.Add(MoveTemp(BlankRow))
59 Записывает в Columns значение FMath::Max(1, InColumns)
60 Записывает в ViewportRows значение FMath::Max(1, InViewportRows)
62 Объявляет — const int32 MaxRows = ViewportRows + ScrollbackLimit;
63 Вызывает Rows.SetNum(MaxRows)
64 Записывает в RingStart значение 0
67 Объявляет — const int32 RowsToCopy = FMath::Min(OldContent.Num(), MaxRows);
68 Объявляет — const int32 StartOffset = FMath::Max(0, OldContent.Num() - RowsToCopy);
69 Записывает в TotalRowsWritten значение FMath::Max(RowsToCopy, ViewportRows)
71 Цикл — for (int32 Index = 0; Index < MaxRows; ++Index)
73   Объявляет — const int32 SourceIndex = StartOffset + Index;
74   Если (Index < RowsToCopy && SourceIndex < OldContent.Num())
76     Объявляет — TArray<FTerminalCell>& SourceRow = OldContent[SourceIndex];
77     Вызывает Rows[Index].SetNum(Columns)
78     Цикл — for (int32 Col = 0; Col < Columns; ++Col)
80       Записывает в Rows[Index][Col] значение (Col < SourceRow.Num()) ? SourceRow[Col] : DefaultCell
83   Иначе
85     Вызывает Rows[Index].SetNum(Columns)
86     Перебор — for (FTerminalCell& Cell : Rows[Index])
88       Записывает в Cell значение DefaultCell
94 Записывает в Cursor.Row значение FMath::Clamp(Cursor.Row, 0, ViewportRows - 1)
95 Записывает в Cursor.Column значение FMath::Clamp(Cursor.Column, 0, Columns - 1)
```

<a id="sym-329753"></a>

## FTerminalBuffer::GetCell

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 98 · function

```
const FTerminalCell & FTerminalBuffer::GetCell(int32 AbsoluteRow,int32 Column) const
```

Границы Ctags · строки 98–113

```
100 Объявляет — static const FTerminalCell EmptyCell;
102 Если (AbsoluteRow < 0 || AbsoluteRow >= GetTotalRows() || Column < 0 || Column >= Columns)
104   Возвращает EmptyCell
107 Объявляет — const int32 RingIndex = GetRingIndex(AbsoluteRow);
108 Если (Rows.IsValidIndex(RingIndex) && Rows[RingIndex].Num() > Column)
110   Возвращает Rows[RingIndex][Column]
112 Возвращает EmptyCell
```

<a id="sym-329754"></a>

## FTerminalBuffer::SetCell

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 115 · function

```
void FTerminalBuffer::SetCell(int32 AbsoluteRow,int32 Column,const FTerminalCell & Cell)
```

AST · строки 115–125

```
117 Если (AbsoluteRow < 0 || AbsoluteRow >= GetTotalRows() || Column < 0 || Column >= Columns)
119   Завершает вызов без значения
122 Объявляет — const int32 RingIndex = GetRingIndex(AbsoluteRow);
123 Вызывает EnsureRow(RingIndex)
124 Записывает в Rows[RingIndex][Column] значение Cell
```

<a id="sym-329755"></a>

## FTerminalBuffer::PushNewLine

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 127 · function

```
void FTerminalBuffer::PushNewLine()
```

AST · строки 127–153

```
129 Объявляет — const int32 MaxRows = ViewportRows + ScrollbackLimit;
131 Если (TotalRowsWritten < MaxRows)
133   Объявляет — const int32 RingIndex = GetRingIndex(TotalRowsWritten);
134   Вызывает EnsureRow(RingIndex)
136   Перебор — for (FTerminalCell& Cell : Rows[RingIndex])
138     Записывает в Cell значение DefaultCell
140   Операция — TotalRowsWritten++
142 Иначе
145   Объявляет — const int32 RingIndex = RingStart;
146   Вызывает EnsureRow(RingIndex)
147   Перебор — for (FTerminalCell& Cell : Rows[RingIndex])
149     Записывает в Cell значение DefaultCell
151   Записывает в RingStart значение (RingStart + 1) % MaxRows
```

<a id="sym-329756"></a>

## FTerminalBuffer::GetAbsoluteRow

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 155 · function

```
int32 FTerminalBuffer::GetAbsoluteRow(int32 ViewportRow,int32 ScrollOffset) const
```

AST · строки 155–160

```
157 Объявляет — const int32 ScrollbackLength = GetScrollbackLength();
158 Объявляет — const int32 BaseOffset = FMath::Clamp(ScrollOffset, 0, ScrollbackLength);
159 Возвращает (GetTotalRows() - ViewportRows - BaseOffset) + ViewportRow
```

<a id="sym-329757"></a>

## FTerminalBuffer::Clear

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 162 · function

```
void FTerminalBuffer::Clear()
```

AST · строки 162–178

```
164 Объявляет — const int32 MaxRows = ViewportRows + ScrollbackLimit;
165 Записывает в RingStart значение 0
166 Записывает в TotalRowsWritten значение ViewportRows
168 Цикл — for (int32 Index = 0; Index < ViewportRows; ++Index)
170   Вызывает EnsureRow(Index)
171   Перебор — for (FTerminalCell& Cell : Rows[Index])
173     Записывает в Cell значение DefaultCell
177 Записывает в Cursor значение FTerminalCursor()
```

<a id="sym-329758"></a>

## FTerminalBuffer::GetScrollbackLength

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 180 · function

```
int32 FTerminalBuffer::GetScrollbackLength() const
```

AST · строки 180–183

```
182 Возвращает FMath::Max(0, GetTotalRows() - ViewportRows)
```

<a id="sym-329759"></a>

## FTerminalBuffer::GetTotalRows

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 185 · function

```
int32 FTerminalBuffer::GetTotalRows() const
```

AST · строки 185–188

```
187 Возвращает TotalRowsWritten
```

<a id="sym-329760"></a>

## FTerminalBuffer::ScrollRegionUp

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 190 · function

```
void FTerminalBuffer::ScrollRegionUp(int32 TopRow,int32 BottomRow,int32 Count)
```

AST · строки 190–220

```
192 Если (Count <= 0 || TopRow >= BottomRow)
194   Завершает вызов без значения
197 Объявляет — const int32 ScrollbackLength = GetScrollbackLength();
199 Цикл — for (int32 Row = TopRow; Row <= BottomRow; ++Row)
201   Объявляет — const int32 SourceRow = Row + Count;
202   Объявляет — const int32 AbsoluteDestination = GetAbsoluteRow(Row, 0);
204   Если (SourceRow <= BottomRow)
206     Объявляет — const int32 AbsoluteSource = GetAbsoluteRow(SourceRow, 0);
207     Цикл — for (int32 Col = 0; Col < Columns; ++Col)
209       Вызывает SetCell(AbsoluteDestination, Col, GetCell(AbsoluteSource, Col))
212   Иначе
214     Цикл — for (int32 Col = 0; Col < Columns; ++Col)
216       Вызывает SetCell(AbsoluteDestination, Col, DefaultCell)
```

<a id="sym-329761"></a>

## FTerminalBuffer::ScrollRegionDown

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 222 · function

```
void FTerminalBuffer::ScrollRegionDown(int32 TopRow,int32 BottomRow,int32 Count)
```

AST · строки 222–250

```
224 Если (Count <= 0 || TopRow >= BottomRow)
226   Завершает вызов без значения
229 Цикл — for (int32 Row = BottomRow; Row >= TopRow; --Row)
231   Объявляет — const int32 SourceRow = Row - Count;
232   Объявляет — const int32 AbsoluteDestination = GetAbsoluteRow(Row, 0);
234   Если (SourceRow >= TopRow)
236     Объявляет — const int32 AbsoluteSource = GetAbsoluteRow(SourceRow, 0);
237     Цикл — for (int32 Col = 0; Col < Columns; ++Col)
239       Вызывает SetCell(AbsoluteDestination, Col, GetCell(AbsoluteSource, Col))
242   Иначе
244     Цикл — for (int32 Col = 0; Col < Columns; ++Col)
246       Вызывает SetCell(AbsoluteDestination, Col, DefaultCell)
```

<a id="sym-329762"></a>

## FTerminalBuffer::FillRegion

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 252 · function

```
void FTerminalBuffer::FillRegion(int32 AbsoluteRowStart,int32 ColumnStart,int32 AbsoluteRowEnd,int32 ColumnEnd,const FTerminalCell & Cell)
```

AST · строки 252–264

```
254 Цикл — for (int32 Row = AbsoluteRowStart; Row <= AbsoluteRowEnd; ++Row)
256   Объявляет — const int32 ColBegin = (Row == AbsoluteRowStart) ? ColumnStart : 0;
257   Объявляет — const int32 ColFinish = (Row == AbsoluteRowEnd) ? ColumnEnd : Columns - 1;
259   Цикл — for (int32 Col = ColBegin; Col <= ColFinish; ++Col)
261     Вызывает SetCell(Row, Col, Cell)
```

<a id="sym-329763"></a>

## FTerminalBuffer::GetTextInRange

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 266 · function

```
FString FTerminalBuffer::GetTextInRange(int32 StartRow,int32 StartColumn,int32 EndRow,int32 EndColumn) const
```

AST · строки 266–293

```
268 Объявляет — FString Result;
270 Цикл — for (int32 Row = StartRow; Row <= EndRow; ++Row)
272   Объявляет — const int32 ColBegin = (Row == StartRow) ? StartColumn : 0;
273   Объявляет — const int32 ColFinish = (Row == EndRow) ? EndColumn : Columns - 1;
275   Цикл — for (int32 Col = ColBegin; Col <= ColFinish; ++Col)
277     Объявляет — const FTerminalCell& Cell = GetCell(Row, Col);
278     Вызывает Result.AppendChar(Cell.Character)
281   Если (Row < EndRow)
284     Цикл с условием — while (Result.Len() > 0 && Result[Result.Len() - 1] == TEXT(' '))
286       Вызывает Result.LeftChopInline(1)
288     Вызывает Result.AppendChar(TEXT('\n'))
292 Возвращает Result
```

<a id="sym-329764"></a>

## FTerminalBuffer::ClearScrollback

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 295 · function

```
void FTerminalBuffer::ClearScrollback()
```

AST · строки 295–334

```
297 Если (GetScrollbackLength() == 0)
299   Завершает вызов без значения
303 Объявляет — TArray<TArray<FTerminalCell>> ViewportContent;
304 Вызывает ViewportContent.SetNum(ViewportRows)
305 Цикл — for (int32 Row = 0; Row < ViewportRows; ++Row)
307   Объявляет — const int32 AbsRow = GetAbsoluteRow(Row, 0);
308   Объявляет — const int32 RingIndex = GetRingIndex(AbsRow);
309   Если (Rows.IsValidIndex(RingIndex) && Rows[RingIndex].Num() > 0)
311     Записывает в ViewportContent[Row] значение Rows[RingIndex]
313   Иначе
315     Вызывает ViewportContent[Row].SetNum(Columns)
316     Перебор — for (FTerminalCell& Cell : ViewportContent[Row])
318       Записывает в Cell значение DefaultCell
324 Записывает в RingStart значение 0
325 Записывает в TotalRowsWritten значение ViewportRows
326 Цикл — for (int32 Index = 0; Index < ViewportRows; ++Index)
328   Записывает в Rows[Index] значение MoveTemp(ViewportContent[Index])
330 Цикл — for (int32 Index = ViewportRows; Index < Rows.Num(); ++Index)
332   Вызывает Rows[Index].Reset()
```

<a id="sym-329765"></a>

## FTerminalBuffer::ActivateAlternateBuffer

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 336 · function

```
void FTerminalBuffer::ActivateAlternateBuffer()
```

AST · строки 336–362

```
338 Если (bAlternateBufferActive)
340   Завершает вызов без значения
343 Записывает в bAlternateBufferActive значение true
344 Записывает в SavedMainRows значение MoveTemp(Rows)
345 Записывает в SavedRingStart значение RingStart
346 Записывает в SavedTotalRowsWritten значение TotalRowsWritten
347 Записывает в SavedCursor значение Cursor
350 Записывает в RingStart значение 0
351 Записывает в TotalRowsWritten значение ViewportRows
352 Вызывает Rows.SetNum(ViewportRows)
353 Цикл — for (int32 Index = 0; Index < ViewportRows; ++Index)
355   Вызывает EnsureRow(Index)
356   Перебор — for (FTerminalCell& Cell : Rows[Index])
358     Записывает в Cell значение DefaultCell
361 Записывает в Cursor значение FTerminalCursor()
```

<a id="sym-329766"></a>

## FTerminalBuffer::DeactivateAlternateBuffer

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 364 · function

```
void FTerminalBuffer::DeactivateAlternateBuffer()
```

AST · строки 364–376

```
366 Если (!bAlternateBufferActive)
368   Завершает вызов без значения
371 Записывает в bAlternateBufferActive значение false
372 Записывает в Rows значение MoveTemp(SavedMainRows)
373 Записывает в RingStart значение SavedRingStart
374 Записывает в TotalRowsWritten значение SavedTotalRowsWritten
375 Записывает в Cursor значение SavedCursor
```

<a id="sym-329767"></a>

## FTerminalBuffer::GetRingIndex

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 378 · function

```
int32 FTerminalBuffer::GetRingIndex(int32 AbsoluteRow) const
```

AST · строки 378–386

```
380 Объявляет — const int32 MaxRows = Rows.Num();
381 Если (MaxRows == 0)
383   Возвращает 0
385 Возвращает (RingStart + AbsoluteRow) % MaxRows
```

<a id="sym-329768"></a>

## FTerminalBuffer::EnsureRow

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalBuffer.cpp, строка 388 · function

```
void FTerminalBuffer::EnsureRow(int32 RingIndex)
```

AST · строки 388–408

```
390 Если (Rows.IsValidIndex(RingIndex) && Rows[RingIndex].Num() != Columns)
392   Вызывает Rows[RingIndex].SetNum(Columns)
393   Перебор — for (FTerminalCell& Cell : Rows[RingIndex])
395     Записывает в Cell значение DefaultCell
398 Иначе
398   Если (!Rows.IsValidIndex(RingIndex))
401     Вызывает Rows.SetNum(RingIndex + 1)
402     Вызывает Rows[RingIndex].SetNum(Columns)
403     Перебор — for (FTerminalCell& Cell : Rows[RingIndex])
405       Записывает в Cell значение DefaultCell
```

<a id="sym-329769"></a>

## FTerminalColorScheme::MakeDefault

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalColorScheme.cpp, строка 11 · function

```
FTerminalColorScheme FTerminalColorScheme::MakeDefault()
```

AST · строки 11–30

```
13 Объявляет — FTerminalColorScheme Scheme;
14 Записывает в Scheme.Name значение TEXT("Default")
15 Записывает в Scheme.DefaultForeground значение TerminalUtilities::ParseHexColor(TEXT("#D4D4D4"))
16 Записывает в Scheme.DefaultBackground значение TerminalUtilities::ParseHexColor(TEXT("#1E1E1E"))
17 Записывает в Scheme.CursorColor значение TerminalUtilities::ParseHexColor(TEXT("#AEAFAD"))
18 Записывает в Scheme.SelectionColor значение TerminalUtilities::ParseHexColor(TEXT("#264F78"))
19 Записывает в Scheme.Palette значение { TerminalUtilities::ParseHexColor(TEXT("#000000")), TerminalUtilities::ParseHexColor(TEXT("#CD3131")), TerminalUtilities::ParseHexColor(TEXT("#0DBC79")), TerminalUtilities::ParseHexColor(TEXT("#E5E510")), TerminalUtilities::ParseHexColor(TEXT("#2472C8")), TerminalUtilities::ParseHexColor(TEXT("#BC3FBC")), TerminalUtilities::ParseHexColor(TEXT("#11A8CD")), TerminalUtilities::ParseHexColor(TEXT("#E5E5E5")), TerminalUtilities::ParseHexColor(TEXT("#666666")), TerminalUtilities::ParseHexColor(TEXT("#F14C4C")), TerminalUtilities::ParseHexColor(TEXT("#23D18B")), TerminalUtilities::ParseHexColor(TEXT("#F5F543")), TerminalUtilities::ParseHexColor(TEXT("#3B8EEA")), TerminalUtilities::ParseHexColor(TEXT("#D670D6")), TerminalUtilities::ParseHexColor(TEXT("#29B8DB")), TerminalUtilities::ParseHexColor(TEXT("#FFFFFF")), }
29 Возвращает Scheme
```

<a id="sym-329770"></a>

## FTerminalColorScheme::FromJSON

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalColorScheme.cpp, строка 32 · function

```
bool FTerminalColorScheme::FromJSON(const FString & JSONString,FTerminalColorScheme & OutScheme)
```

AST · строки 32–90

```
34 Объявляет — TSharedPtr<FJsonObject> JsonObject;
35 Объявляет — TSharedRef<TJsonReader<>> Reader = TJsonReaderFactory<>::Create(JSONString);
36 Если (!FJsonSerializer::Deserialize(Reader, JsonObject) || !JsonObject.IsValid())
38   Возвращает false
41 Если (!JsonObject->HasField(TEXT("name")) || !JsonObject->HasField(TEXT("defaultForeground")) || !JsonObject->HasField(TEXT("defaultBackground")) || !JsonObject->HasField(TEXT("cursorColor")) || !JsonObject->HasField(TEXT("selectionColor")))
47   Возвращает false
50 Если (!JsonObject->TryGetStringField(TEXT("name"), OutScheme.Name))
52   Возвращает false
55 Объявляет — FString ForegroundHex, BackgroundHex, CursorHex, SelectionHex;
56 Если (!JsonObject->TryGetStringField(TEXT("defaultForeground"), ForegroundHex) || !JsonObject->TryGetStringField(TEXT("defaultBackground"), BackgroundHex) || !JsonObject->TryGetStringField(TEXT("cursorColor"), CursorHex) || !JsonObject->TryGetStringField(TEXT("selectionColor"), SelectionHex))
61   Возвращает false
64 Записывает в OutScheme.DefaultForeground значение TerminalUtilities::ParseHexColor(ForegroundHex)
65 Записывает в OutScheme.DefaultBackground значение TerminalUtilities::ParseHexColor(BackgroundHex)
66 Записывает в OutScheme.CursorColor значение TerminalUtilities::ParseHexColor(CursorHex)
67 Записывает в OutScheme.SelectionColor значение TerminalUtilities::ParseHexColor(SelectionHex)
69 Вызывает OutScheme.Palette.Reset()
70 Объявляет — const TArray<TSharedPtr<FJsonValue>>* PaletteArray = nullptr;
71 Если (JsonObject->TryGetArrayField(TEXT("palette"), PaletteArray) && PaletteArray)
73   Перебор — for (const TSharedPtr<FJsonValue>& Value : *PaletteArray)
75     Вызывает OutScheme.Palette.Add(TerminalUtilities::ParseHexColor(Value->AsString()))
80 Цикл с условием — while (OutScheme.Palette.Num() < 16)
82   Вызывает OutScheme.Palette.Add(FLinearColor::White)
84 Если (OutScheme.Palette.Num() > 16)
86   Вызывает OutScheme.Palette.SetNum(16)
89 Возвращает true
```

<a id="sym-329771"></a>

## UE::Terminal::__anon56a90a330111::IsAltGrDown

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 19 · function

```
bool UE::Terminal::__anon56a90a330111::IsAltGrDown(const FKeyEvent & KeyEvent)
```

AST · строки 19–22

```
21 Возвращает KeyEvent.IsLeftControlDown() && KeyEvent.IsRightAltDown()
```

<a id="sym-329772"></a>

## UE::Terminal::__anon56a90a330111::GetEffectiveModifiers

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 24 · function

```
FEffectiveModifiers UE::Terminal::__anon56a90a330111::GetEffectiveModifiers(const FKeyEvent & KeyEvent)
```

AST · строки 24–39

```
26 Объявляет — FEffectiveModifiers Modifiers;
27 Записывает в Modifiers.bShift значение KeyEvent.IsShiftDown()
28 Если (IsAltGrDown(KeyEvent))
30   Записывает в Modifiers.bCtrl значение false
31   Записывает в Modifiers.bAlt значение false
33 Иначе
35   Записывает в Modifiers.bCtrl значение KeyEvent.IsControlDown()
36   Записывает в Modifiers.bAlt значение KeyEvent.IsAltDown()
38 Возвращает Modifiers
```

<a id="sym-329773"></a>

## UE::Terminal::__anon56a90a330111::ComputeModifierParam

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 41 · function

```
uint8 UE::Terminal::__anon56a90a330111::ComputeModifierParam(const FEffectiveModifiers & Modifiers)
```

AST · строки 41–44

```
43 Возвращает static_cast<uint8>(1 + (Modifiers.bShift ? 1 : 0) + (Modifiers.bAlt ? 2 : 0) + (Modifiers.bCtrl ? 4 : 0))
```

<a id="sym-329774"></a>

## UE::Terminal::__anon56a90a330111::AppendAnsi

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 46 · function

```
void UE::Terminal::__anon56a90a330111::AppendAnsi(TArray<uint8> & Out,const char * Bytes)
```

AST · строки 46–52

```
48 Цикл — for (const char* It = Bytes; *It; ++It)
50   Вызывает Out.Add(static_cast<uint8>(*It))
```

<a id="sym-329775"></a>

## UE::Terminal::__anon56a90a330111::MakeCsiModified

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 57 · function

```
TArray<uint8> UE::Terminal::__anon56a90a330111::MakeCsiModified(const char * Prefix,uint8 ModParam,char Final)
```

AST · строки 57–77

```
59 Объявляет — TArray<uint8> Out;
60 Вызывает Out.Add(0x1B)
61 Вызывает Out.Add('[')
62 Если (Prefix && *Prefix)
64   Вызывает AppendAnsi(Out, Prefix)
66 Иначе
68   Вызывает Out.Add('1')
70 Если (ModParam > 1)
72   Вызывает Out.Add(';')
73   Вызывает Out.Add('0' + ModParam)
75 Вызывает Out.Add(static_cast<uint8>(Final))
76 Возвращает Out
```

<a id="sym-329776"></a>

## UE::Terminal::__anon56a90a330111::MakeCsiTildeModified

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 80 · function

```
TArray<uint8> UE::Terminal::__anon56a90a330111::MakeCsiTildeModified(const char * NumberPrefix,uint8 ModParam)
```

AST · строки 80–93

```
82 Объявляет — TArray<uint8> Out;
83 Вызывает Out.Add(0x1B)
84 Вызывает Out.Add('[')
85 Вызывает AppendAnsi(Out, NumberPrefix)
86 Если (ModParam > 1)
88   Вызывает Out.Add(';')
89   Вызывает Out.Add('0' + ModParam)
91 Вызывает Out.Add('~')
92 Возвращает Out
```

<a id="sym-329777"></a>

## UE::Terminal::__anon56a90a330111::MakeSs3

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 95 · function

```
TArray<uint8> UE::Terminal::__anon56a90a330111::MakeSs3(char Final)
```

AST · строки 95–98

```
97 Возвращает { 0x1B, 'O', static_cast<uint8>(Final) }
```

<a id="sym-329778"></a>

## UE::Terminal::__anon56a90a330111::TranslateCursorUnmodified

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 101 · function

```
TArray<uint8> UE::Terminal::__anon56a90a330111::TranslateCursorUnmodified(const FKey & Key,bool bApplicationCursorKeys)
```

AST · строки 101–117

```
103 Объявляет — char Final = 0;
104 Если (Key == EKeys::Up)
104   Записывает в Final значение 'A'
105 Иначе
105   Если (Key == EKeys::Down)
105     Записывает в Final значение 'B'
106   Иначе
106     Если (Key == EKeys::Right)
106       Записывает в Final значение 'C'
107     Иначе
107       Если (Key == EKeys::Left)
107         Записывает в Final значение 'D'
108       Иначе
108         Если (Key == EKeys::Home)
108           Записывает в Final значение 'H'
109         Иначе
109           Если (Key == EKeys::End)
109             Записывает в Final значение 'F'
110           Иначе
110             Возвращает {}
112 Если (bApplicationCursorKeys)
114   Возвращает MakeSs3(Final)
116 Возвращает { 0x1B, '[', static_cast<uint8>(Final) }
```

<a id="sym-329779"></a>

## UE::Terminal::__anon56a90a330111::CursorFinal

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 119 · function

```
char UE::Terminal::__anon56a90a330111::CursorFinal(const FKey & Key)
```

AST · строки 119–128

```
121 Если (Key == EKeys::Up)
121   Возвращает 'A'
122 Если (Key == EKeys::Down)
122   Возвращает 'B'
123 Если (Key == EKeys::Right)
123   Возвращает 'C'
124 Если (Key == EKeys::Left)
124   Возвращает 'D'
125 Если (Key == EKeys::Home)
125   Возвращает 'H'
126 Если (Key == EKeys::End)
126   Возвращает 'F'
127 Возвращает 0
```

<a id="sym-329780"></a>

## UE::Terminal::__anon56a90a330111::F1ToF4Final

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 130 · function

```
char UE::Terminal::__anon56a90a330111::F1ToF4Final(const FKey & Key)
```

AST · строки 130–137

```
132 Если (Key == EKeys::F1)
132   Возвращает 'P'
133 Если (Key == EKeys::F2)
133   Возвращает 'Q'
134 Если (Key == EKeys::F3)
134   Возвращает 'R'
135 Если (Key == EKeys::F4)
135   Возвращает 'S'
136 Возвращает 0
```

<a id="sym-329781"></a>

## UE::Terminal::__anon56a90a330111::F5ToF12Number

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 139 · function

```
const char * UE::Terminal::__anon56a90a330111::F5ToF12Number(const FKey & Key)
```

AST · строки 139–150

```
141 Если (Key == EKeys::F5)
141   Возвращает "15"
142 Если (Key == EKeys::F6)
142   Возвращает "17"
143 Если (Key == EKeys::F7)
143   Возвращает "18"
144 Если (Key == EKeys::F8)
144   Возвращает "19"
145 Если (Key == EKeys::F9)
145   Возвращает "20"
146 Если (Key == EKeys::F10)
146   Возвращает "21"
147 Если (Key == EKeys::F11)
147   Возвращает "23"
148 Если (Key == EKeys::F12)
148   Возвращает "24"
149 Возвращает nullptr
```

<a id="sym-329782"></a>

## UE::Terminal::__anon56a90a330111::LetterFromKey

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 153 · function

```
char UE::Terminal::__anon56a90a330111::LetterFromKey(const FKey & Key)
```

AST · строки 153–165

```
155 Объявляет — const FString Name = Key.ToString();
156 Если (Name.Len() == 1)
158   Объявляет — const TCHAR Character = Name[0];
159   Если (Character >= TEXT('A') && Character <= TEXT('Z'))
161     Возвращает static_cast<char>(Character)
164 Возвращает 0
```

<a id="sym-329783"></a>

## UE::Terminal::__anon56a90a330111::CtrlByteForKey

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 168 · function

```
int32 UE::Terminal::__anon56a90a330111::CtrlByteForKey(const FKey & Key,bool bShift)
```

AST · строки 168–197

```
170 Если (const char Letter = LetterFromKey(Key))
173   Возвращает Letter & 0x1F
175 Если (Key == EKeys::SpaceBar)
177   Возвращает 0x00
179 Если (Key == EKeys::LeftBracket)
181   Возвращает 0x1B
183 Если (Key == EKeys::Backslash)
185   Возвращает 0x1C
187 Если (Key == EKeys::RightBracket)
189   Возвращает 0x1D
191 Если (Key == EKeys::Slash)
194   Возвращает bShift ? 0x7F : 0x1F
196 Возвращает -1
```

<a id="sym-329784"></a>

## UE::Terminal::TranslateKeyToBytes

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalKeyTranslator.cpp, строка 200 · function

```
TArray<uint8> UE::Terminal::TranslateKeyToBytes(const FKeyEvent & KeyEvent,const FKeyTranslationOptions & Options)
```

AST · строки 200–318

```
202 Объявляет — const FKey Key = KeyEvent.GetKey();
203 Объявляет — const FEffectiveModifiers Modifiers = GetEffectiveModifiers(KeyEvent);
204 Объявляет — const uint8 ModParam = ComputeModifierParam(Modifiers);
205 Объявляет — const bool bModified = ModParam > 1;
208 Если (Key == EKeys::LeftShift || Key == EKeys::RightShift || Key == EKeys::LeftControl || Key == EKeys::RightControl || Key == EKeys::LeftAlt || Key == EKeys::RightAlt || Key == EKeys::LeftCommand || Key == EKeys::RightCommand)
213   Возвращает {}
217 Если (Key == EKeys::Up || Key == EKeys::Down || Key == EKeys::Left || Key == EKeys::Right || Key == EKeys::Home || Key == EKeys::End)
220   Если (!bModified)
222     Возвращает TranslateCursorUnmodified(Key, Options.bApplicationCursorKeys)
224   Возвращает MakeCsiModified(nullptr, ModParam, CursorFinal(Key))
227 Если (Key == EKeys::Insert)
229   Возвращает MakeCsiTildeModified("2", ModParam)
231 Если (Key == EKeys::Delete)
233   Возвращает MakeCsiTildeModified("3", ModParam)
235 Если (Key == EKeys::PageUp)
237   Возвращает MakeCsiTildeModified("5", ModParam)
239 Если (Key == EKeys::PageDown)
241   Возвращает MakeCsiTildeModified("6", ModParam)
245 Если (const char F1to4Final = F1ToF4Final(Key))
247   Если (!bModified)
249     Возвращает MakeSs3(F1to4Final)
251   Возвращает MakeCsiModified(nullptr, ModParam, F1to4Final)
253 Если (const char* F5to12Number = F5ToF12Number(Key))
255   Возвращает MakeCsiTildeModified(F5to12Number, ModParam)
259 Если (Key == EKeys::Tab)
261   Если (Modifiers.bShift && !Modifiers.bCtrl && !Modifiers.bAlt)
263     Возвращает { 0x1B, '[', 'Z' }
265   Возвращает { 0x09 }
268 Если (Key == EKeys::Enter)
270   Возвращает { 0x0D }
273 Если (Key == EKeys::Escape)
275   Возвращает { 0x1B }
278 Если (Key == EKeys::BackSpace)
280   Если (Modifiers.bCtrl && !Modifiers.bAlt)
282     Возвращает { 0x08 }
284   Если (Modifiers.bAlt && !Modifiers.bCtrl)
286     Возвращает { 0x1B, 0x7F }
288   Возвращает { 0x7F }
295 Объявляет — int32 InnerByte = -1;
296 Если (Modifiers.bCtrl)
298   Записывает в InnerByte значение CtrlByteForKey(Key, Modifiers.bShift)
300 Иначе
300   Если (Modifiers.bAlt)
302     Если (const char Letter = LetterFromKey(Key))
304       Записывает в InnerByte значение static_cast<uint8>(Letter - 'A' + 'a')
308 Если (InnerByte < 0)
310   Возвращает {}
313 Если (Modifiers.bAlt)
315   Возвращает { 0x1B, static_cast<uint8>(InnerByte) }
317 Возвращает { static_cast<uint8>(InnerByte) }
```

<a id="sym-329785"></a>

## DEFINE_LOG_CATEGORY

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalModule.cpp, строка 23 · prototype

```
DEFINE_LOG_CATEGORY(LogTerminal)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-329786"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalModule.cpp, строка 25 · prototype

```
IMPLEMENT_MODULE(FTerminalModule,Terminal) const
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-329787"></a>

## FTerminalModule::StartupModule

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalModule.cpp, строка 31 · function

```
void FTerminalModule::StartupModule()
```

AST · строки 31–49

```
33 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(TerminalTabName, FOnSpawnTab::CreateRaw(this, &FTerminalModule::SpawnTerminalTab)) .SetDisplayName(LOCTEXT("Terminal", "Terminal")) .SetGroup(WorkspaceMenu::GetMenuStructure().GetToolsCategory()) .SetReuseTabMethod(FOnFindTabToReuse::CreateLambda([](const FTabId&) { return TSharedPtr<SDockTab>(); }))
42 Если (!IsRunningCommandlet())
44   Если (IMainFrameModule* MainFrame = FModuleManager::LoadModulePtr<IMainFrameModule>("MainFrame"))
46     Записывает в CanCloseEditorHandle значение MainFrame->RegisterCanCloseEditor(IMainFrameModule::FMainFrameCanCloseEditor::CreateRaw(this, &FTerminalModule::HandleCanCloseEditor))
```

<a id="sym-329788"></a>

## FTerminalModule::StartupModule::__anon59996fe60102

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalModule.cpp, строка 37 · function

```
FTerminalModule::StartupModule::__anon59996fe60102(const FTabId&)
```

Лямбда AST · строки 37–39

```
36 Захват лямбды — []
38 Возвращает TSharedPtr<SDockTab>()
```

<a id="sym-329789"></a>

## FTerminalModule::ShutdownModule

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalModule.cpp, строка 51 · function

```
void FTerminalModule::ShutdownModule()
```

AST · строки 51–61

```
53 Если (CanCloseEditorHandle.IsValid() && FModuleManager::Get().IsModuleLoaded("MainFrame"))
55   Объявляет — IMainFrameModule& MainFrame = FModuleManager::GetModuleChecked<IMainFrameModule>("MainFrame");
56   Вызывает MainFrame.UnregisterCanCloseEditor(CanCloseEditorHandle)
58 Вызывает CanCloseEditorHandle.Reset()
60 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(TerminalTabName)
```

<a id="sym-329790"></a>

## FTerminalModule::SpawnTerminalTab

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalModule.cpp, строка 63 · function

```
TSharedRef<SDockTab> FTerminalModule::SpawnTerminalTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 63–110

```
65 Объявляет — TSharedRef<SScrollBar> Scrollbar = SNew(SScrollBar) .Orientation(Orient_Vertical) .AlwaysShowScrollbar(true) .Thickness(FVector2D(6.0f, 6.0f));
70 Объявляет — TSharedRef<STerminal> TerminalWidget = SNew(STerminal) .ExternalScrollbar(Scrollbar);
73 Объявляет — TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.0f) [ TerminalWidget ] + SHorizontalBox::Slot() .AutoWidth() [ Scrollbar ] ];
94 Объявляет — TWeakPtr<STerminal> WeakTerminal = TerminalWidget;
95 Вызывает DockTab->SetOnTabActivated(SDockTab::FOnTabActivatedCallback::CreateLambda( [WeakTerminal](TSharedRef<SDockTab>, ETabActivationCause ActivationCause) { if (ActivationCause != ETabActivationCause::UserClickedOnTab) { return; } if (TSharedPtr<STerminal> Terminal = WeakTerminal.Pin()) { FSlateApplication::Get().SetKeyboardFocus(Terminal); } }))
109 Возвращает DockTab
```

<a id="sym-329791"></a>

## FTerminalModule::SpawnTerminalTab::__anon59996fe60202

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalModule.cpp, строка 97 · function

```
FTerminalModule::SpawnTerminalTab::__anon59996fe60202(TSharedRef<SDockTab>, ETabActivationCause ActivationCause)
```

Лямбда AST · строки 97–107

```
96 Захват лямбды — [WeakTerminal]
98 Если (ActivationCause != ETabActivationCause::UserClickedOnTab)
100   Завершает вызов без значения
103 Если (TSharedPtr<STerminal> Terminal = WeakTerminal.Pin())
105   Вызывает FSlateApplication::Get().SetKeyboardFocus(Terminal)
```

<a id="sym-329792"></a>

## FTerminalModule::HandleCanCloseEditor

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalModule.cpp, строка 112 · function

```
bool FTerminalModule::HandleCanCloseEditor()
```

AST · строки 112–154

```
114 Объявляет — const UTerminalSettings* Settings = GetDefault<UTerminalSettings>();
115 Если (!Settings || !Settings->bPreventCloseDuringActivity)
117   Возвращает true
120 Объявляет — const double Now = FApp::GetCurrentTime();
121 Объявляет — const double Window = static_cast<double>(Settings->ActivityTimeoutSeconds);
122 Объявляет — int32 ActiveCount = 0;
124 Объявляет — const TArray<TSharedRef<STerminal>> Terminals = STerminal::GetAllInstances();
125 Перебор — for (const TSharedRef<STerminal>& Terminal : Terminals)
129   Объявляет — const double LastOutputTime = Terminal->GetLastOutputTime();
130   Если (LastOutputTime > 0.0 && (Now - LastOutputTime) < Window)
132     Операция — ++ActiveCount
136 Вызывает UE_LOGF(LogTerminal, Display, "HandleCanCloseEditor: Terminals=%d, Active=%d, Window=%.1fs.", Terminals.Num(), ActiveCount, Window)
138 Если (ActiveCount == 0)
140   Возвращает true
143 Объявляет — const FText Message = FText::Format( LOCTEXT("TerminalActivityCloseConfirm", "{0} {0}|plural(one=terminal is,other=terminals are) currently producing output. Close the editor anyway?"), FText::AsNumber(ActiveCount));
147 Объявляет — const EAppReturnType::Type Response = FMessageDialog::Open( EAppMsgCategory::Warning, EAppMsgType::YesNo, Message, LOCTEXT("TerminalActivityCloseTitle", "Terminal Activity"));
153 Возвращает Response == EAppReturnType::Yes
```

<a id="sym-329793"></a>

## UTerminalSubsystem::Initialize

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalSubsystem.cpp, строка 12 · function

```
void UTerminalSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 12–18

```
14 Вызывает Super::Initialize(Collection)
16 Записывает в DefaultScheme значение FTerminalColorScheme::MakeDefault()
17 Вызывает ReloadColorSchemes()
```

<a id="sym-329794"></a>

## UTerminalSubsystem::Deinitialize

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalSubsystem.cpp, строка 20 · function

```
void UTerminalSubsystem::Deinitialize()
```

AST · строки 20–25

```
22 Вызывает ColorSchemes.Empty()
24 Вызывает Super::Deinitialize()
```

<a id="sym-329795"></a>

## UTerminalSubsystem::GetActiveColorScheme

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalSubsystem.cpp, строка 27 · function

```
FTerminalColorScheme UTerminalSubsystem::GetActiveColorScheme() const
```

AST · строки 27–32

```
29 Объявляет — const UTerminalSettings* Settings = GetDefault<UTerminalSettings>();
30 Объявляет — const FString SchemeName = Settings ? Settings->ColorSchemeName : TEXT("Default");
31 Возвращает GetColorScheme(SchemeName)
```

<a id="sym-329796"></a>

## UTerminalSubsystem::GetColorScheme

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalSubsystem.cpp, строка 34 · function

```
FTerminalColorScheme UTerminalSubsystem::GetColorScheme(const FString & Name) const
```

AST · строки 34–43

```
36 Если (const FTerminalColorScheme* Found = ColorSchemes.Find(Name))
38   Возвращает *Found
41 Вызывает UE_LOGF(LogTerminal, Warning, "Color scheme '%ls' not found, using default.", *Name)
42 Возвращает DefaultScheme
```

<a id="sym-329797"></a>

## UTerminalSubsystem::ReloadColorSchemes

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalSubsystem.cpp, строка 45 · function

```
void UTerminalSubsystem::ReloadColorSchemes()
```

AST · строки 45–89

```
47 Вызывает ColorSchemes.Empty()
50 Вызывает ColorSchemes.Add(DefaultScheme.Name, DefaultScheme)
53 Объявляет — TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
54 Если (!Plugin.IsValid())
56   Завершает вызов без значения
59 Объявляет — const FString ColorSchemesDirectory = FPaths::Combine(Plugin->GetBaseDir(), TEXT("Config"), TEXT("ColorSchemes"));
60 Если (!FPaths::DirectoryExists(ColorSchemesDirectory))
62   Завершает вызов без значения
66 Объявляет — TArray<FString> JSONFiles;
67 Вызывает IFileManager::Get().FindFiles(JSONFiles, *FPaths::Combine(ColorSchemesDirectory, TEXT("*.json")), true, false)
69 Перебор — for (const FString& FileName : JSONFiles)
71   Объявляет — const FString FilePath = FPaths::Combine(ColorSchemesDirectory, FileName);
72   Объявляет — FString JSONContent;
73   Если (FFileHelper::LoadFileToString(JSONContent, *FilePath))
75     Объявляет — FTerminalColorScheme Scheme;
76     Если (FTerminalColorScheme::FromJSON(JSONContent, Scheme) && !Scheme.Name.IsEmpty())
78       Вызывает ColorSchemes.Add(Scheme.Name, Scheme)
79       Вызывает UE_LOGF(LogTerminal, Verbose, "Loaded color scheme: %ls", *Scheme.Name)
81     Иначе
83       Вызывает UE_LOGF(LogTerminal, Warning, "Failed to parse color scheme file: %ls", *FilePath)
88 Вызывает UE_LOGF(LogTerminal, Display, "Loaded %d terminal color scheme(s).", ColorSchemes.Num())
```

<a id="sym-329798"></a>

## TerminalUtilities::IsMonospaceSafe

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalUtilities.cpp, строка 8 · function

```
bool TerminalUtilities::IsMonospaceSafe(TCHAR Character)
```

AST · строки 8–11

```
10 Возвращает Character >= 0x20 && Character <= 0x7E
```

<a id="sym-329799"></a>

## TerminalUtilities::ResolveSystemFontPath

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalUtilities.cpp, строка 13 · function

```
FString TerminalUtilities::ResolveSystemFontPath(const FString & FontFamily)
```

AST · строки 13–114

```
17 Если (FontFamily.IsEmpty() || FontFamily.Contains(TEXT("/")) || FontFamily.Contains(TEXT("\\")) || FontFamily.Contains(TEXT("..")) || FontFamily.Contains(TEXT(":")))
23   Вызывает UE_LOGF(LogTerminal, Warning, "Rejecting font family name with invalid characters: '%ls'", *FontFamily)
24   Возвращает FString()
27 Ветка препроцессора — #if PLATFORM_WINDOWS
28   Объявляет — const FString WindowsFontsDirectory = FPlatformMisc::GetEnvironmentVariable(TEXT("WINDIR")) / TEXT("Fonts");
29   Объявляет — const FString FilePath = WindowsFontsDirectory / (FontFamily + TEXT(".ttf"));
30   Возвращает FPaths::FileExists(FilePath) ? FilePath : FString()
31   Ветка препроцессора — #elif PLATFORM_MAC
32     Объявляет — static const TCHAR* SearchDirectories[] = { TEXT("/System/Library/Fonts"), TEXT("/Library/Fonts"), };
38     Объявляет — const FString HomeDirectory = FPlatformMisc::GetEnvironmentVariable(TEXT("HOME"));
39     Объявляет — const FString UserFontsDirectory = HomeDirectory / TEXT("Library/Fonts");
41     Объявляет — TArray<const TCHAR*, TFixedAllocator<3>> AllDirectories;
42     Перебор — for (const TCHAR* Directory : SearchDirectories)
44       Вызывает AllDirectories.Add(Directory)
46     Если (!HomeDirectory.IsEmpty())
48       Вызывает AllDirectories.Add(*UserFontsDirectory)
51     Перебор — for (const TCHAR* Directory : AllDirectories)
53       Объявляет — const FString FilePath = FString(Directory) / (FontFamily + TEXT(".ttf"));
54       Если (FPaths::FileExists(FilePath))
56         Возвращает FilePath
59       Объявляет — const FString CollectionPath = FString(Directory) / (FontFamily + TEXT(".ttc"));
60       Если (FPaths::FileExists(CollectionPath))
62         Возвращает CollectionPath
65     Возвращает FString()
66     Ветка препроцессора — #elif PLATFORM_LINUX
70       Объявляет — const FString HomeDirectory = FPlatformMisc::GetEnvironmentVariable(TEXT("HOME"));
72       Объявляет — TArray<FString> SearchDirectories;
73       Вызывает SearchDirectories.Add(TEXT("/usr/share/fonts"))
74       Вызывает SearchDirectories.Add(TEXT("/usr/share/fonts/truetype"))
75       Вызывает SearchDirectories.Add(TEXT("/usr/local/share/fonts"))
76       Если (!HomeDirectory.IsEmpty())
78         Вызывает SearchDirectories.Add(HomeDirectory / TEXT(".local/share/fonts"))
81       Объявляет — const FString FamilyLower = FontFamily.ToLower();
83       Перебор — for (const FString& Directory : SearchDirectories)
85         Объявляет — const FString FilePath = Directory / (FontFamily + TEXT(".ttf"));
86         Если (FPaths::FileExists(FilePath))
88           Возвращает FilePath
93         Объявляет — static const TCHAR* SubDirectoryPatterns[] = { TEXT("truetype"), TEXT("TTF") };
94         Перебор — for (const TCHAR* SubDirectory : SubDirectoryPatterns)
96           Объявляет — const FString SubPath = Directory / SubDirectory / (FontFamily + TEXT(".ttf"));
97           Если (FPaths::FileExists(SubPath))
99             Возвращает SubPath
104         Объявляет — const FString FamilySubPath = Directory / FamilyLower / (FontFamily + TEXT(".ttf"));
105         Если (FPaths::FileExists(FamilySubPath))
107           Возвращает FamilySubPath
110       Возвращает FString()
111       Ветка препроцессора — #else
112         Возвращает FString()
```

<a id="sym-329800"></a>

## TerminalUtilities::GetFallbackFontNames

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalUtilities.cpp, строка 116 · function

```
TArrayView<const TCHAR * const> TerminalUtilities::GetFallbackFontNames()
```

AST · строки 116–126

```
118 Ветка препроцессора — #if PLATFORM_WINDOWS
119   Объявляет — static const TCHAR* Names[] = { TEXT("CascadiaMono"), TEXT("CascadiaCode"), TEXT("consola"), TEXT("cour") };
120   Ветка препроцессора — #elif PLATFORM_MAC
121     Объявляет — static const TCHAR* Names[] = { TEXT("SFMono-Regular"), TEXT("Menlo-Regular"), TEXT("Monaco") };
122     Ветка препроцессора — #else
123       Объявляет — static const TCHAR* Names[] = { TEXT("DejaVuSansMono"), TEXT("LiberationMono"), TEXT("UbuntuMono"), TEXT("DroidSansMono") };
125 Возвращает MakeArrayView(Names)
```

<a id="sym-329801"></a>

## TerminalUtilities::GetSymbolFontNames

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalUtilities.cpp, строка 128 · function

```
TArrayView<const TCHAR * const> TerminalUtilities::GetSymbolFontNames()
```

AST · строки 128–138

```
130 Ветка препроцессора — #if PLATFORM_WINDOWS
131   Объявляет — static const TCHAR* Names[] = { TEXT("seguisym") };
132   Ветка препроцессора — #elif PLATFORM_MAC
133     Объявляет — static const TCHAR* Names[] = { TEXT("Apple Symbols") };
134     Ветка препроцессора — #else
135       Объявляет — static const TCHAR* Names[] = { TEXT("DejaVuSans"), TEXT("NotoSansSymbols2-Regular") };
137 Возвращает MakeArrayView(Names)
```

<a id="sym-329802"></a>

## TerminalUtilities::GetEmojiFontNames

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalUtilities.cpp, строка 140 · function

```
TArrayView<const TCHAR * const> TerminalUtilities::GetEmojiFontNames()
```

AST · строки 140–150

```
142 Ветка препроцессора — #if PLATFORM_WINDOWS
143   Объявляет — static const TCHAR* Names[] = { TEXT("seguiemj") };
144   Ветка препроцессора — #elif PLATFORM_MAC
145     Объявляет — static const TCHAR* Names[] = { TEXT("Apple Color Emoji") };
146     Ветка препроцессора — #else
147       Объявляет — static const TCHAR* Names[] = { TEXT("NotoColorEmoji") };
149 Возвращает MakeArrayView(Names)
```

<a id="sym-329803"></a>

## TerminalUtilities::GetEngineFallbackFontPath

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalUtilities.cpp, строка 152 · function

```
FString TerminalUtilities::GetEngineFallbackFontPath()
```

AST · строки 152–155

```
154 Возвращает FPaths::EngineContentDir() / TEXT("Slate/Fonts/DroidSansMono.ttf")
```

<a id="sym-329804"></a>

## TerminalUtilities::ParseHexColor

Plugins/Experimental/Terminal/Source/Terminal/Private/TerminalUtilities.cpp, строка 157 · function

```
FLinearColor TerminalUtilities::ParseHexColor(const FString & HexString)
```

AST · строки 157–169

```
159 Объявляет — FColor Color = FColor::White;
160 Если (HexString.StartsWith(TEXT("#")) && HexString.Len() == 7)
162   Записывает в Color значение FColor::FromHex(HexString)
164 Иначе
164   Если (HexString.Len() == 6)
166     Записывает в Color значение FColor::FromHex(HexString)
168 Возвращает FLinearColor(Color)
```

<a id="sym-329805"></a>

## FVTParser::FVTParser

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 44 · function

```
FVTParser::FVTParser()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–47

```
46 Вызывает Reset()
```

<a id="sym-329806"></a>

## FVTParser::SetBuffer

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 49 · function

```
void FVTParser::SetBuffer(FTerminalBuffer * InBuffer)
```

Выполняет присваивание Buffer из InBuffer. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в Buffer значение InBuffer
```

<a id="sym-329807"></a>

## FVTParser::Reset

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 54 · function

```
void FVTParser::Reset()
```

AST · строки 54–75

```
56 Записывает в State значение EParserState::Ground
57 Записывает в CurrentForeground значение FColor(212, 212, 212)
58 Записывает в CurrentBackground значение FColor(30, 30, 30)
59 Записывает в CurrentAttributes значение ETerminalAttribute::None
60 Вызывает FMemory::Memcpy(AnsiPalette, DefaultAnsiPalette, sizeof(AnsiPalette))
61 Записывает в ScrollRegionTop значение -1
62 Записывает в ScrollRegionBottom значение -1
63 Записывает в bAutoWrap значение true
64 Записывает в bCursorVisible значение true
65 Записывает в bApplicationCursorKeys значение false
66 Записывает в bBracketedPaste значение false
67 Вызывает WindowTitle.Empty()
68 Вызывает ResponseBuffer.Reset()
69 Вызывает ClearSequenceState()
70 Вызывает EscapeIntermediateChars.Empty()
71 Вызывает OSCPayload.Empty()
72 Записывает в UTF8Codepoint значение 0
73 Записывает в UTF8Remaining значение 0
74 Вызывает InitializeTabStops()
```

<a id="sym-329808"></a>

## FVTParser::GetDebugStateName

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 77 · function

```
FString FVTParser::GetDebugStateName() const
```

AST · строки 77–97

```
79 Выбор ветви — switch (State)
81   Ветка EParserState::Ground
81     Возвращает TEXT("Ground")
82   Ветка EParserState::Escape
82     Возвращает TEXT("Escape")
83   Ветка EParserState::EscapeIntermediate
83     Возвращает TEXT("EscapeIntermediate")
84   Ветка EParserState::CSIEntry
84     Возвращает TEXT("CSIEntry")
85   Ветка EParserState::CSIParam
85     Возвращает TEXT("CSIParam")
86   Ветка EParserState::CSIIntermediate
86     Возвращает TEXT("CSIIntermediate")
87   Ветка EParserState::CSIIgnore
87     Возвращает TEXT("CSIIgnore")
88   Ветка EParserState::OSCString
88     Возвращает TEXT("OSCString")
89   Ветка EParserState::DCSEntry
89     Возвращает TEXT("DCSEntry")
90   Ветка EParserState::DCSParam
90     Возвращает TEXT("DCSParam")
91   Ветка EParserState::DCSIntermediate
91     Возвращает TEXT("DCSIntermediate")
92   Ветка EParserState::DCSPassthrough
92     Возвращает TEXT("DCSPassthrough")
93   Ветка EParserState::DCSIgnore
93     Возвращает TEXT("DCSIgnore")
94   Ветка EParserState::SOSPMAPCString
94     Возвращает TEXT("SOSPMAPCString")
95   Ветка default
95     Возвращает TEXT("Unknown")
```

<a id="sym-329809"></a>

## FVTParser::ClearSequenceState

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 99 · function

```
void FVTParser::ClearSequenceState()
```

AST · строки 99–105

```
101 Вызывает CSIParams.Reset()
102 Вызывает CSIIntermediateChars.Empty()
103 Вызывает CurrentParam.Empty()
104 Записывает в CSIPrivatePrefix значение 0
```

<a id="sym-329810"></a>

## FVTParser::TryExecuteC0

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 107 · function

```
bool FVTParser::TryExecuteC0(uint32 Codepoint)
```

AST · строки 107–154

```
112 Если (!Buffer)
114   Возвращает Codepoint < 0x20
117 Выбор ветви — switch (Codepoint)
119   Ветка 0x07
120     Возвращает true
121   Ветка 0x08
122     Если (Buffer->Cursor.Column > 0)
124       Операция — Buffer->Cursor.Column--
126     Возвращает true
127   Ветка 0x09
129     Объявляет — const int32 Columns = Buffer->GetColumns();
130     Объявляет — int32 NextTab = Buffer->Cursor.Column + 1;
131     Цикл с условием — while (NextTab < Columns)
133       Если (NextTab < TabStops.Num() && TabStops[NextTab])
135         Выходит из ближайшего цикла или switch — break;
137       Операция — NextTab++
139     Записывает в Buffer->Cursor.Column значение FMath::Min(NextTab, Columns - 1)
140     Возвращает true
142   Ветка 0x0A
143   Ветка 0x0B
144   Ветка 0x0C
145     Вызывает LineFeed()
146     Возвращает true
147   Ветка 0x0D
148     Записывает в Buffer->Cursor.Column значение 0
149     Возвращает true
150   Ветка default
152     Возвращает Codepoint < 0x20
```

<a id="sym-329811"></a>

## FVTParser::Parse

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 156 · function

```
void FVTParser::Parse(const uint8 * Data,int32 Length)
```

AST · строки 156–226

```
158 Если (!Buffer)
160   Завершает вызов без значения
163 Цикл — for (int32 Index = 0; Index < Length; ++Index)
165   Объявляет — const uint8 Byte = Data[Index];
168   Если (UTF8Remaining > 0)
170     Если ((Byte & 0xC0) == 0x80)
172       Записывает в UTF8Codepoint значение (UTF8Codepoint << 6) | (Byte & 0x3F)
173       Операция — UTF8Remaining--
174       Если (UTF8Remaining == 0)
177         Объявляет — const bool bOverlong = UTF8Codepoint < UTF8MinCodepoint;
178         Объявляет — const bool bSurrogate = UTF8Codepoint >= 0xD800 && UTF8Codepoint <= 0xDFFF;
179         Объявляет — const bool bOutOfRange = UTF8Codepoint > 0x10FFFF;
181         Если (!bOverlong && !bSurrogate && !bOutOfRange)
183           Вызывает ProcessCodepoint(UTF8Codepoint)
187     Иначе
190       Записывает в UTF8Remaining значение 0
191       Записывает в UTF8Codepoint значение 0
193       Переходит к метке — goto NewByte;
195     Переходит к следующей итерации — continue;
198   Операция — NewByte: if (Byte < 0x80) { ProcessCodepoint(Byte); } else if ((Byte & 0xE0) == 0xC0) { UTF8Codepoint = Byte & 0x1F; UTF8Remaining = 1; UTF8MinCodepoint = 0x80; } else if ((Byte & 0xF0) == 0xE0) { UTF8Codepoint = Byte & 0x0F; UTF8Remaining = 2; UTF8MinCodepoint = 0x800; } else if ((Byte & 0xF8) == 0xF0) { UTF8Codepoint = Byte & 0x07; UTF8Remaining = 3; UTF8MinCodepoint = 0x10000; } else { // Invalid byte - skip. }
```

<a id="sym-329812"></a>

## FVTParser::ProcessCodepoint

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 228 · function

```
void FVTParser::ProcessCodepoint(uint32 Codepoint)
```

AST · строки 228–300

```
232 Если (Codepoint == 0x1B)
234   Вызывает ClearSequenceState()
235   Вызывает EscapeIntermediateChars.Empty()
236   Записывает в State значение EParserState::Escape
237   Завершает вызов без значения
240 Если (Codepoint == 0x18 || Codepoint == 0x1A)
242   Вызывает ClearSequenceState()
243   Вызывает OSCPayload.Empty()
244   Записывает в State значение EParserState::Ground
245   Завершает вызов без значения
250 Если (Codepoint >= 0x80 && Codepoint <= 0x9F)
252   Выбор ветви — switch (Codepoint)
254     Ветка 0x90
255       Вызывает ClearSequenceState()
256       Записывает в State значение EParserState::DCSEntry
257       Завершает вызов без значения
258     Ветка 0x9B
259       Вызывает ClearSequenceState()
260       Записывает в State значение EParserState::CSIEntry
261       Завершает вызов без значения
262     Ветка 0x9D
263       Вызывает OSCPayload.Empty()
264       Записывает в State значение EParserState::OSCString
265       Завершает вызов без значения
266     Ветка 0x9C
267       Записывает в State значение EParserState::Ground
268       Завершает вызов без значения
269     Ветка 0x98
270     Ветка 0x9E
271     Ветка 0x9F
272       Записывает в State значение EParserState::SOSPMAPCString
273       Завершает вызов без значения
274     Ветка default
276       Записывает в State значение EParserState::Ground
277       Завершает вызов без значения
283 Выбор ветви — switch (State)
285   Ветка EParserState::Ground
285     Вызывает HandleGround(Codepoint)
285     Выходит из ближайшего цикла или switch — break;
286   Ветка EParserState::Escape
286     Вызывает HandleEscape(Codepoint)
286     Выходит из ближайшего цикла или switch — break;
287   Ветка EParserState::EscapeIntermediate
287     Вызывает HandleEscapeIntermediate(Codepoint)
287     Выходит из ближайшего цикла или switch — break;
288   Ветка EParserState::CSIEntry
288     Вызывает HandleCSIEntry(Codepoint)
288     Выходит из ближайшего цикла или switch — break;
289   Ветка EParserState::CSIParam
289     Вызывает HandleCSIParam(Codepoint)
289     Выходит из ближайшего цикла или switch — break;
290   Ветка EParserState::CSIIntermediate
290     Вызывает HandleCSIIntermediate(Codepoint)
290     Выходит из ближайшего цикла или switch — break;
291   Ветка EParserState::CSIIgnore
291     Вызывает HandleCSIIgnore(Codepoint)
291     Выходит из ближайшего цикла или switch — break;
292   Ветка EParserState::OSCString
292     Вызывает HandleOSCString(Codepoint)
292     Выходит из ближайшего цикла или switch — break;
293   Ветка EParserState::DCSEntry
293     Вызывает HandleDCSEntry(Codepoint)
293     Выходит из ближайшего цикла или switch — break;
294   Ветка EParserState::DCSParam
294     Вызывает HandleDCSParam(Codepoint)
294     Выходит из ближайшего цикла или switch — break;
295   Ветка EParserState::DCSIntermediate
295     Вызывает HandleDCSIntermediate(Codepoint)
295     Выходит из ближайшего цикла или switch — break;
296   Ветка EParserState::DCSPassthrough
296     Вызывает HandleDCSPassthrough(Codepoint)
296     Выходит из ближайшего цикла или switch — break;
297   Ветка EParserState::DCSIgnore
297     Вызывает HandleDCSIgnore(Codepoint)
297     Выходит из ближайшего цикла или switch — break;
298   Ветка EParserState::SOSPMAPCString
298     Вызывает HandleSOSPMAPCString(Codepoint)
298     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-329813"></a>

## FVTParser::HandleGround

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 304 · function

```
void FVTParser::HandleGround(uint32 Codepoint)
```

AST · строки 304–334

```
307 Если (Codepoint < 0x20)
309   Вызывает TryExecuteC0(Codepoint)
310   Завершает вызов без значения
314 Если (Codepoint == 0x7F)
316   Завершает вызов без значения
320 Если (IsZeroWidthCodepoint(Codepoint))
322   Завершает вызов без значения
326 Если (Codepoint > 0xFFFF)
328   Вызывает PutCharacter(static_cast<TCHAR>(0xFFFD))
330 Иначе
332   Вызывает PutCharacter(static_cast<TCHAR>(Codepoint))
```

<a id="sym-329814"></a>

## FVTParser::HandleEscape

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 338 · function

```
void FVTParser::HandleEscape(uint32 Codepoint)
```

AST · строки 338–448

```
341 Если (Codepoint < 0x20)
343   Вызывает TryExecuteC0(Codepoint)
344   Завершает вызов без значения
348 Если (Codepoint >= 0x20 && Codepoint <= 0x2F)
350   Вызывает EscapeIntermediateChars.Empty()
351   Вызывает EscapeIntermediateChars.AppendChar(static_cast<TCHAR>(Codepoint))
352   Записывает в State значение EParserState::EscapeIntermediate
353   Завершает вызов без значения
357 Если (Codepoint == 0x7F)
359   Завершает вызов без значения
363 Выбор ветви — switch (Codepoint)
365   Ветка '['
366     Вызывает ClearSequenceState()
367     Записывает в State значение EParserState::CSIEntry
368     Выходит из ближайшего цикла или switch — break;
369   Ветка ']'
370     Вызывает OSCPayload.Empty()
371     Записывает в State значение EParserState::OSCString
372     Выходит из ближайшего цикла или switch — break;
373   Ветка 'P'
374     Вызывает ClearSequenceState()
375     Записывает в State значение EParserState::DCSEntry
376     Выходит из ближайшего цикла или switch — break;
377   Ветка 'X'
378   Ветка '^'
379   Ветка '_'
380     Записывает в State значение EParserState::SOSPMAPCString
381     Выходит из ближайшего цикла или switch — break;
382   Ветка '7'
383     Записывает в Buffer->Cursor.SavedRow значение Buffer->Cursor.Row
384     Записывает в Buffer->Cursor.SavedColumn значение Buffer->Cursor.Column
385     Записывает в State значение EParserState::Ground
386     Выходит из ближайшего цикла или switch — break;
387   Ветка '8'
388     Записывает в Buffer->Cursor.Row значение Buffer->Cursor.SavedRow
389     Записывает в Buffer->Cursor.Column значение Buffer->Cursor.SavedColumn
390     Записывает в State значение EParserState::Ground
391     Выходит из ближайшего цикла или switch — break;
392   Ветка 'D'
393     Вызывает LineFeed()
394     Записывает в State значение EParserState::Ground
395     Выходит из ближайшего цикла или switch — break;
396   Ветка 'E'
397     Записывает в Buffer->Cursor.Column значение 0
398     Вызывает LineFeed()
399     Записывает в State значение EParserState::Ground
400     Выходит из ближайшего цикла или switch — break;
401   Ветка 'M'
403     Объявляет — const int32 Top = GetEffectiveScrollTop();
404     Если (Buffer->Cursor.Row == Top)
406       Вызывает Buffer->ScrollRegionDown(Top, GetEffectiveScrollBottom(), 1)
408     Иначе
408       Если (Buffer->Cursor.Row > 0)
410         Операция — Buffer->Cursor.Row--
412     Записывает в State значение EParserState::Ground
413     Выходит из ближайшего цикла или switch — break;
415   Ветка 'c'
416     Вызывает Reset()
417     Если (Buffer)
419       Вызывает Buffer->Clear()
421     Выходит из ближайшего цикла или switch — break;
422   Ветка 'H'
423     Если (Buffer->Cursor.Column < TabStops.Num())
425       Записывает в TabStops[Buffer->Cursor.Column] значение true
427     Записывает в State значение EParserState::Ground
428     Выходит из ближайшего цикла или switch — break;
429   Ветка '\\'
432     Если (!OSCPayload.IsEmpty())
434       Вызывает ExecuteOSC()
435       Вызывает OSCPayload.Empty()
437     Записывает в State значение EParserState::Ground
438     Выходит из ближайшего цикла или switch — break;
439   Ветка default
441     Если (Codepoint >= 0x30 && Codepoint <= 0x7E)
443       Вызывает ExecuteEscapeSequence(Codepoint)
445     Записывает в State значение EParserState::Ground
446     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-329815"></a>

## FVTParser::HandleEscapeIntermediate

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 452 · function

```
void FVTParser::HandleEscapeIntermediate(uint32 Codepoint)
```

AST · строки 452–483

```
455 Если (Codepoint < 0x20)
457   Вызывает TryExecuteC0(Codepoint)
458   Завершает вызов без значения
462 Если (Codepoint >= 0x20 && Codepoint <= 0x2F)
464   Если (EscapeIntermediateChars.Len() < MaxIntermediateChars)
466     Вызывает EscapeIntermediateChars.AppendChar(static_cast<TCHAR>(Codepoint))
468   Завершает вызов без значения
472 Если (Codepoint == 0x7F)
474   Завершает вызов без значения
478 Если (Codepoint >= 0x30 && Codepoint <= 0x7E)
480   Вызывает ExecuteEscapeSequence(Codepoint)
482 Записывает в State значение EParserState::Ground
```

<a id="sym-329816"></a>

## FVTParser::HandleCSIEntry

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 487 · function

```
void FVTParser::HandleCSIEntry(uint32 Codepoint)
```

AST · строки 487–544

```
490 Если (Codepoint < 0x20)
492   Вызывает TryExecuteC0(Codepoint)
493   Завершает вызов без значения
497 Если (Codepoint >= 0x20 && Codepoint <= 0x2F)
499   Если (CSIIntermediateChars.Len() < MaxIntermediateChars)
501     Вызывает CSIIntermediateChars.AppendChar(static_cast<TCHAR>(Codepoint))
503   Записывает в State значение EParserState::CSIIntermediate
504   Завершает вызов без значения
508 Если ((Codepoint >= 0x30 && Codepoint <= 0x39) || Codepoint == 0x3B)
510   Записывает в State значение EParserState::CSIParam
511   Вызывает HandleCSIParam(Codepoint)
512   Завершает вызов без значения
516 Если (Codepoint == 0x3A)
518   Записывает в State значение EParserState::CSIParam
519   Вызывает HandleCSIParam(Codepoint)
520   Завершает вызов без значения
524 Если (Codepoint >= 0x3C && Codepoint <= 0x3F)
526   Записывает в CSIPrivatePrefix значение static_cast<TCHAR>(Codepoint)
527   Записывает в State значение EParserState::CSIParam
528   Завершает вызов без значения
532 Если (Codepoint >= 0x40 && Codepoint <= 0x7E)
534   Вызывает ExecuteCSI(Codepoint)
535   Записывает в State значение EParserState::Ground
536   Завершает вызов без значения
540 Если (Codepoint == 0x7F)
542   Завершает вызов без значения
```

<a id="sym-329817"></a>

## FVTParser::HandleCSIParam

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 548 · function

```
void FVTParser::HandleCSIParam(uint32 Codepoint)
```

AST · строки 548–618

```
551 Если (Codepoint < 0x20)
553   Вызывает TryExecuteC0(Codepoint)
554   Завершает вызов без значения
558 Если (Codepoint >= 0x30 && Codepoint <= 0x39)
560   Если (CurrentParam.Len() < MaxCSIParamDigits)
562     Вызывает CurrentParam.AppendChar(static_cast<TCHAR>(Codepoint))
564   Завершает вызов без значения
570 Если (Codepoint == 0x3B || Codepoint == 0x3A)
572   Если (CSIParams.Num() < MaxCSIParamCount)
574     Вызывает CSIParams.Add(CurrentParam.IsEmpty() ? 0 : FCString::Atoi(*CurrentParam))
576   Вызывает CurrentParam.Empty()
577   Завершает вызов без значения
582 Если (Codepoint >= 0x3C && Codepoint <= 0x3F)
584   Записывает в State значение EParserState::CSIIgnore
585   Завершает вызов без значения
589 Если (Codepoint >= 0x20 && Codepoint <= 0x2F)
591   Если (CSIParams.Num() < MaxCSIParamCount)
593     Вызывает CSIParams.Add(CurrentParam.IsEmpty() ? 0 : FCString::Atoi(*CurrentParam))
595   Вызывает CurrentParam.Empty()
596   Если (CSIIntermediateChars.Len() < MaxIntermediateChars)
598     Вызывает CSIIntermediateChars.AppendChar(static_cast<TCHAR>(Codepoint))
600   Записывает в State значение EParserState::CSIIntermediate
601   Завершает вызов без значения
605 Если (Codepoint >= 0x40 && Codepoint <= 0x7E)
607   Если (CSIParams.Num() < MaxCSIParamCount)
609     Вызывает CSIParams.Add(CurrentParam.IsEmpty() ? 0 : FCString::Atoi(*CurrentParam))
611   Вызывает CurrentParam.Empty()
612   Вызывает ExecuteCSI(Codepoint)
613   Записывает в State значение EParserState::Ground
614   Завершает вызов без значения
```

<a id="sym-329818"></a>

## FVTParser::HandleCSIIntermediate

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 622 · function

```
void FVTParser::HandleCSIIntermediate(uint32 Codepoint)
```

AST · строки 622–657

```
625 Если (Codepoint < 0x20)
627   Вызывает TryExecuteC0(Codepoint)
628   Завершает вызов без значения
632 Если (Codepoint >= 0x20 && Codepoint <= 0x2F)
634   Если (CSIIntermediateChars.Len() < MaxIntermediateChars)
636     Вызывает CSIIntermediateChars.AppendChar(static_cast<TCHAR>(Codepoint))
638   Завершает вызов без значения
642 Если (Codepoint >= 0x30 && Codepoint <= 0x3F)
644   Записывает в State значение EParserState::CSIIgnore
645   Завершает вызов без значения
649 Если (Codepoint >= 0x40 && Codepoint <= 0x7E)
651   Вызывает ExecuteCSI(Codepoint)
652   Записывает в State значение EParserState::Ground
653   Завершает вызов без значения
```

<a id="sym-329819"></a>

## FVTParser::HandleCSIIgnore

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 661 · function

```
void FVTParser::HandleCSIIgnore(uint32 Codepoint)
```

AST · строки 661–684

```
664 Если (Codepoint < 0x20)
666   Вызывает TryExecuteC0(Codepoint)
667   Завершает вызов без значения
671 Если (Codepoint >= 0x20 && Codepoint <= 0x3F)
673   Завершает вызов без значения
677 Если (Codepoint >= 0x40 && Codepoint <= 0x7E)
679   Записывает в State значение EParserState::Ground
680   Завершает вызов без значения
```

<a id="sym-329820"></a>

## FVTParser::HandleOSCString

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 688 · function

```
void FVTParser::HandleOSCString(uint32 Codepoint)
```

AST · строки 688–719

```
691 Если (Codepoint == 0x07)
693   Вызывает ExecuteOSC()
694   Записывает в State значение EParserState::Ground
695   Завершает вызов без значения
699 Если (Codepoint < 0x20)
701   Завершает вызов без значения
705 Если (Codepoint == 0x7F)
707   Завершает вызов без значения
715 Если (OSCPayload.Len() < MaxOSCPayloadLength)
717   Вызывает OSCPayload.AppendChar(static_cast<TCHAR>(Codepoint))
```

<a id="sym-329821"></a>

## FVTParser::HandleDCSEntry

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 723 · function

```
void FVTParser::HandleDCSEntry(uint32 Codepoint)
```

AST · строки 723–773

```
726 Если (Codepoint < 0x20)
728   Завершает вызов без значения
732 Если (Codepoint >= 0x20 && Codepoint <= 0x2F)
734   Если (CSIIntermediateChars.Len() < MaxIntermediateChars)
736     Вызывает CSIIntermediateChars.AppendChar(static_cast<TCHAR>(Codepoint))
738   Записывает в State значение EParserState::DCSIntermediate
739   Завершает вызов без значения
743 Если ((Codepoint >= 0x30 && Codepoint <= 0x39) || Codepoint == 0x3B)
745   Записывает в State значение EParserState::DCSParam
746   Вызывает HandleDCSParam(Codepoint)
747   Завершает вызов без значения
751 Если (Codepoint == 0x3A)
753   Записывает в State значение EParserState::DCSIgnore
754   Завершает вызов без значения
758 Если (Codepoint >= 0x3C && Codepoint <= 0x3F)
760   Записывает в CSIPrivatePrefix значение static_cast<TCHAR>(Codepoint)
761   Записывает в State значение EParserState::DCSParam
762   Завершает вызов без значения
766 Если (Codepoint >= 0x40 && Codepoint <= 0x7E)
768   Записывает в State значение EParserState::DCSPassthrough
769   Завершает вызов без значения
```

<a id="sym-329822"></a>

## FVTParser::HandleDCSParam

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 777 · function

```
void FVTParser::HandleDCSParam(uint32 Codepoint)
```

AST · строки 777–849

```
780 Если (Codepoint < 0x20)
782   Завершает вызов без значения
786 Если (Codepoint >= 0x30 && Codepoint <= 0x39)
788   Если (CurrentParam.Len() < MaxCSIParamDigits)
790     Вызывает CurrentParam.AppendChar(static_cast<TCHAR>(Codepoint))
792   Завершает вызов без значения
796 Если (Codepoint == 0x3B)
798   Если (CSIParams.Num() < MaxCSIParamCount)
800     Вызывает CSIParams.Add(CurrentParam.IsEmpty() ? 0 : FCString::Atoi(*CurrentParam))
802   Вызывает CurrentParam.Empty()
803   Завершает вызов без значения
807 Если (Codepoint == 0x3A)
809   Записывает в State значение EParserState::DCSIgnore
810   Завершает вызов без значения
814 Если (Codepoint >= 0x3C && Codepoint <= 0x3F)
816   Записывает в State значение EParserState::DCSIgnore
817   Завершает вызов без значения
821 Если (Codepoint >= 0x20 && Codepoint <= 0x2F)
823   Если (CSIParams.Num() < MaxCSIParamCount)
825     Вызывает CSIParams.Add(CurrentParam.IsEmpty() ? 0 : FCString::Atoi(*CurrentParam))
827   Вызывает CurrentParam.Empty()
828   Если (CSIIntermediateChars.Len() < MaxIntermediateChars)
830     Вызывает CSIIntermediateChars.AppendChar(static_cast<TCHAR>(Codepoint))
832   Записывает в State значение EParserState::DCSIntermediate
833   Завершает вызов без значения
837 Если (Codepoint >= 0x40 && Codepoint <= 0x7E)
839   Если (CSIParams.Num() < MaxCSIParamCount)
841     Вызывает CSIParams.Add(CurrentParam.IsEmpty() ? 0 : FCString::Atoi(*CurrentParam))
843   Вызывает CurrentParam.Empty()
844   Записывает в State значение EParserState::DCSPassthrough
845   Завершает вызов без значения
```

<a id="sym-329823"></a>

## FVTParser::HandleDCSIntermediate

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 853 · function

```
void FVTParser::HandleDCSIntermediate(uint32 Codepoint)
```

AST · строки 853–886

```
856 Если (Codepoint < 0x20)
858   Завершает вызов без значения
862 Если (Codepoint >= 0x20 && Codepoint <= 0x2F)
864   Если (CSIIntermediateChars.Len() < MaxIntermediateChars)
866     Вызывает CSIIntermediateChars.AppendChar(static_cast<TCHAR>(Codepoint))
868   Завершает вызов без значения
872 Если (Codepoint >= 0x30 && Codepoint <= 0x3F)
874   Записывает в State значение EParserState::DCSIgnore
875   Завершает вызов без значения
879 Если (Codepoint >= 0x40 && Codepoint <= 0x7E)
881   Записывает в State значение EParserState::DCSPassthrough
882   Завершает вызов без значения
```

<a id="sym-329824"></a>

## FVTParser::HandleDCSPassthrough

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 890 · function

```
void FVTParser::HandleDCSPassthrough(uint32 Codepoint)
```

AST · строки 890–898

```
891 Пустое тело функции.
```

<a id="sym-329825"></a>

## FVTParser::HandleDCSIgnore

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 902 · function

```
void FVTParser::HandleDCSIgnore(uint32 Codepoint)
```

AST · строки 902–906

```
903 Пустое тело функции.
```

<a id="sym-329826"></a>

## FVTParser::HandleSOSPMAPCString

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 910 · function

```
void FVTParser::HandleSOSPMAPCString(uint32 Codepoint)
```

AST · строки 910–914

```
911 Пустое тело функции.
```

<a id="sym-329827"></a>

## FVTParser::ExecuteEscapeSequence

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 918 · function

```
void FVTParser::ExecuteEscapeSequence(uint32 FinalByte)
```

AST · строки 918–924

```
919 Пустое тело функции.
```

<a id="sym-329828"></a>

## FVTParser::ExecuteCSI

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 928 · function

```
void FVTParser::ExecuteCSI(uint32 FinalByte)
```

AST · строки 928–1239

```
930 Если (CSIPrivatePrefix != 0)
932   Вызывает ExecutePrivateMode(FinalByte)
933   Завершает вызов без значения
936 Выбор ветви — switch (FinalByte)
938   Ветка 'A'
940     Объявляет — const int32 Count = FMath::Max(1, GetCSIParam(0, 1));
941     Записывает в Buffer->Cursor.Row значение FMath::Max(GetEffectiveScrollTop(), Buffer->Cursor.Row - Count)
942     Выходит из ближайшего цикла или switch — break;
944   Ветка 'B'
946     Объявляет — const int32 Count = FMath::Max(1, GetCSIParam(0, 1));
947     Записывает в Buffer->Cursor.Row значение FMath::Min(GetEffectiveScrollBottom(), Buffer->Cursor.Row + Count)
948     Выходит из ближайшего цикла или switch — break;
950   Ветка 'C'
952     Объявляет — const int32 Count = FMath::Max(1, GetCSIParam(0, 1));
953     Записывает в Buffer->Cursor.Column значение FMath::Min(Buffer->GetColumns() - 1, Buffer->Cursor.Column + Count)
954     Выходит из ближайшего цикла или switch — break;
956   Ветка 'D'
958     Объявляет — const int32 Count = FMath::Max(1, GetCSIParam(0, 1));
959     Записывает в Buffer->Cursor.Column значение FMath::Max(0, Buffer->Cursor.Column - Count)
960     Выходит из ближайшего цикла или switch — break;
962   Ветка 'E'
964     Объявляет — const int32 Count = FMath::Max(1, GetCSIParam(0, 1));
965     Записывает в Buffer->Cursor.Row значение FMath::Min(GetEffectiveScrollBottom(), Buffer->Cursor.Row + Count)
966     Записывает в Buffer->Cursor.Column значение 0
967     Выходит из ближайшего цикла или switch — break;
969   Ветка 'F'
971     Объявляет — const int32 Count = FMath::Max(1, GetCSIParam(0, 1));
972     Записывает в Buffer->Cursor.Row значение FMath::Max(GetEffectiveScrollTop(), Buffer->Cursor.Row - Count)
973     Записывает в Buffer->Cursor.Column значение 0
974     Выходит из ближайшего цикла или switch — break;
976   Ветка 'H'
977   Ветка 'f'
979     Объявляет — const int32 Row = FMath::Max(1, GetCSIParam(0, 1)) - 1;
980     Объявляет — const int32 Col = FMath::Max(1, GetCSIParam(1, 1)) - 1;
981     Записывает в Buffer->Cursor.Row значение FMath::Clamp(Row, 0, Buffer->GetViewportRows() - 1)
982     Записывает в Buffer->Cursor.Column значение FMath::Clamp(Col, 0, Buffer->GetColumns() - 1)
983     Выходит из ближайшего цикла или switch — break;
985   Ветка 'J'
987     Объявляет — const int32 Mode = GetCSIParam(0, 0);
988     Объявляет — const int32 CursorAbsoluteRow = Buffer->GetAbsoluteRow(Buffer->Cursor.Row, 0);
989     Объявляет — FTerminalCell BlankCell = Buffer->DefaultCell;
990     Записывает в BlankCell.Foreground значение CurrentForeground
991     Записывает в BlankCell.Background значение CurrentBackground
993     Если (Mode == 0)
996       Цикл — for (int32 Col = Buffer->Cursor.Column; Col < Buffer->GetColumns(); ++Col)
998         Вызывает Buffer->SetCell(CursorAbsoluteRow, Col, BlankCell)
1001       Цикл — for (int32 Row = Buffer->Cursor.Row + 1; Row < Buffer->GetViewportRows(); ++Row)
1003         Объявляет — const int32 AbsRow = Buffer->GetAbsoluteRow(Row, 0);
1004         Цикл — for (int32 Col = 0; Col < Buffer->GetColumns(); ++Col)
1006           Вызывает Buffer->SetCell(AbsRow, Col, BlankCell)
1010     Иначе
1010       Если (Mode == 1)
1012         Цикл — for (int32 Row = 0; Row < Buffer->Cursor.Row; ++Row)
1014           Объявляет — const int32 AbsRow = Buffer->GetAbsoluteRow(Row, 0);
1015           Цикл — for (int32 Col = 0; Col < Buffer->GetColumns(); ++Col)
1017             Вызывает Buffer->SetCell(AbsRow, Col, BlankCell)
1020         Цикл — for (int32 Col = 0; Col <= Buffer->Cursor.Column; ++Col)
1022           Вызывает Buffer->SetCell(CursorAbsoluteRow, Col, BlankCell)
1025       Иначе
1025         Если (Mode == 2)
1027           Цикл — for (int32 Row = 0; Row < Buffer->GetViewportRows(); ++Row)
1029             Вызывает Buffer->PushNewLine()
1032         Иначе
1032           Если (Mode == 3)
1034             Вызывает Buffer->ClearScrollback()
1036     Выходит из ближайшего цикла или switch — break;
1038   Ветка 'K'
1040     Объявляет — const int32 Mode = GetCSIParam(0, 0);
1041     Объявляет — const int32 CursorAbsoluteRow = Buffer->GetAbsoluteRow(Buffer->Cursor.Row, 0);
1042     Объявляет — FTerminalCell BlankCell = Buffer->DefaultCell;
1043     Записывает в BlankCell.Foreground значение CurrentForeground
1044     Записывает в BlankCell.Background значение CurrentBackground
1046     Если (Mode == 0)
1048       Цикл — for (int32 Col = Buffer->Cursor.Column; Col < Buffer->GetColumns(); ++Col)
1050         Вызывает Buffer->SetCell(CursorAbsoluteRow, Col, BlankCell)
1053     Иначе
1053       Если (Mode == 1)
1055         Цикл — for (int32 Col = 0; Col <= Buffer->Cursor.Column; ++Col)
1057           Вызывает Buffer->SetCell(CursorAbsoluteRow, Col, BlankCell)
1060       Иначе
1060         Если (Mode == 2)
1062           Цикл — for (int32 Col = 0; Col < Buffer->GetColumns(); ++Col)
1064             Вызывает Buffer->SetCell(CursorAbsoluteRow, Col, BlankCell)
1067     Выходит из ближайшего цикла или switch — break;
1069   Ветка 'S'
1071     Объявляет — const int32 Count = FMath::Max(1, GetCSIParam(0, 1));
1072     Вызывает Buffer->ScrollRegionUp(GetEffectiveScrollTop(), GetEffectiveScrollBottom(), Count)
1073     Выходит из ближайшего цикла или switch — break;
1075   Ветка 'T'
1077     Объявляет — const int32 Count = FMath::Max(1, GetCSIParam(0, 1));
1078     Вызывает Buffer->ScrollRegionDown(GetEffectiveScrollTop(), GetEffectiveScrollBottom(), Count)
1079     Выходит из ближайшего цикла или switch — break;
1081   Ветка 'r'
1083     Объявляет — const int32 Top = FMath::Max(1, GetCSIParam(0, 1)) - 1;
1084     Объявляет — const int32 Bottom = FMath::Max(1, GetCSIParam(1, Buffer->GetViewportRows())) - 1;
1085     Если (Top < Bottom && Bottom < Buffer->GetViewportRows())
1087       Записывает в ScrollRegionTop значение Top
1088       Записывает в ScrollRegionBottom значение Bottom
1090     Иначе
1092       Записывает в ScrollRegionTop значение -1
1093       Записывает в ScrollRegionBottom значение -1
1096     Записывает в Buffer->Cursor.Row значение 0
1097     Записывает в Buffer->Cursor.Column значение 0
1098     Выходит из ближайшего цикла или switch — break;
1100   Ветка 'm'
1101     Вызывает ExecuteSGR()
1102     Выходит из ближайшего цикла или switch — break;
1103   Ветка 'G'
1104   Ветка '`'
1106     Объявляет — const int32 Col = FMath::Max(1, GetCSIParam(0, 1)) - 1;
1107     Записывает в Buffer->Cursor.Column значение FMath::Clamp(Col, 0, Buffer->GetColumns() - 1)
1108     Выходит из ближайшего цикла или switch — break;
1110   Ветка 'd'
1112     Объявляет — const int32 Row = FMath::Max(1, GetCSIParam(0, 1)) - 1;
1113     Записывает в Buffer->Cursor.Row значение FMath::Clamp(Row, 0, Buffer->GetViewportRows() - 1)
1114     Выходит из ближайшего цикла или switch — break;
1116   Ветка 'L'
1118     Объявляет — const int32 Count = FMath::Max(1, GetCSIParam(0, 1));
1119     Вызывает Buffer->ScrollRegionDown(Buffer->Cursor.Row, GetEffectiveScrollBottom(), Count)
1120     Выходит из ближайшего цикла или switch — break;
1122   Ветка 'M'
1124     Объявляет — const int32 Count = FMath::Max(1, GetCSIParam(0, 1));
1125     Вызывает Buffer->ScrollRegionUp(Buffer->Cursor.Row, GetEffectiveScrollBottom(), Count)
1126     Выходит из ближайшего цикла или switch — break;
1128   Ветка 'P'
1130     Объявляет — const int32 Count = FMath::Max(1, GetCSIParam(0, 1));
1131     Объявляет — const int32 AbsRow = Buffer->GetAbsoluteRow(Buffer->Cursor.Row, 0);
1132     Объявляет — const int32 Columns = Buffer->GetColumns();
1133     Цикл — for (int32 Col = Buffer->Cursor.Column; Col < Columns; ++Col)
1135       Объявляет — const int32 SourceCol = Col + Count;
1136       Если (SourceCol < Columns)
1138         Вызывает Buffer->SetCell(AbsRow, Col, Buffer->GetCell(AbsRow, SourceCol))
1140       Иначе
1142         Вызывает Buffer->SetCell(AbsRow, Col, Buffer->DefaultCell)
1145     Выходит из ближайшего цикла или switch — break;
1147   Ветка '@'
1149     Объявляет — const int32 Count = FMath::Max(1, GetCSIParam(0, 1));
1150     Объявляет — const int32 AbsRow = Buffer->GetAbsoluteRow(Buffer->Cursor.Row, 0);
1151     Объявляет — const int32 Columns = Buffer->GetColumns();
1152     Цикл — for (int32 Col = Columns - 1; Col >= Buffer->Cursor.Column; --Col)
1154       Объявляет — const int32 SourceCol = Col - Count;
1155       Если (SourceCol >= Buffer->Cursor.Column)
1157         Вызывает Buffer->SetCell(AbsRow, Col, Buffer->GetCell(AbsRow, SourceCol))
1159       Иначе
1161         Вызывает Buffer->SetCell(AbsRow, Col, Buffer->DefaultCell)
1164     Выходит из ближайшего цикла или switch — break;
1166   Ветка 'X'
1168     Объявляет — const int32 Count = FMath::Max(1, GetCSIParam(0, 1));
1169     Объявляет — const int32 AbsRow = Buffer->GetAbsoluteRow(Buffer->Cursor.Row, 0);
1170     Объявляет — FTerminalCell BlankCell = Buffer->DefaultCell;
1171     Записывает в BlankCell.Foreground значение CurrentForeground
1172     Записывает в BlankCell.Background значение CurrentBackground
1173     Цикл — for (int32 Index = 0; Index < Count && (Buffer->Cursor.Column + Index) < Buffer->GetColumns(); ++Index)
1175       Вызывает Buffer->SetCell(AbsRow, Buffer->Cursor.Column + Index, BlankCell)
1177     Выходит из ближайшего цикла или switch — break;
1179   Ветка 's'
1180     Записывает в Buffer->Cursor.SavedRow значение Buffer->Cursor.Row
1181     Записывает в Buffer->Cursor.SavedColumn значение Buffer->Cursor.Column
1182     Выходит из ближайшего цикла или switch — break;
1183   Ветка 'u'
1184     Записывает в Buffer->Cursor.Row значение Buffer->Cursor.SavedRow
1185     Записывает в Buffer->Cursor.Column значение Buffer->Cursor.SavedColumn
1186     Выходит из ближайшего цикла или switch — break;
1187   Ветка 'g'
1189     Объявляет — const int32 Mode = GetCSIParam(0, 0);
1190     Если (Mode == 0)
1192       Если (Buffer->Cursor.Column < TabStops.Num())
1194         Записывает в TabStops[Buffer->Cursor.Column] значение false
1197     Иначе
1197       Если (Mode == 3)
1199         Цикл — for (int32 Index = 0; Index < TabStops.Num(); ++Index)
1201           Записывает в TabStops[Index] значение false
1204     Выходит из ближайшего цикла или switch — break;
1206   Ветка 'n'
1208     Объявляет — const int32 Mode = GetCSIParam(0, 0);
1209     Если (Mode == 5)
1212       Объявляет — static const uint8 StatusOKResponse[] = { 0x1B, '[', '0', 'n' };
1213       Вызывает ResponseBuffer.Append(StatusOKResponse, UE_ARRAY_COUNT(StatusOKResponse))
1215     Иначе
1215       Если (Mode == 6 && Buffer)
1218         Объявляет — const FString Report = FString::Printf(TEXT("\x1B[%d;%dR"), Buffer->Cursor.Row + 1, Buffer->Cursor.Column + 1);
1219         Объявляет — FTCHARToUTF8 ReportUtf8(*Report);
1220         Вызывает ResponseBuffer.Append(reinterpret_cast<const uint8*>(ReportUtf8.Get()), ReportUtf8.Length())
1222     Выходит из ближайшего цикла или switch — break;
1224   Ветка 'c'
1227     Объявляет — static const uint8 DeviceAttributesResponse[] = { 0x1B, '[', '?', '1', ';', '0', 'c' };
1228     Вызывает ResponseBuffer.Append(DeviceAttributesResponse, UE_ARRAY_COUNT(DeviceAttributesResponse))
1229     Выходит из ближайшего цикла или switch — break;
1231   Ветка 't'
1232     Выходит из ближайшего цикла или switch — break;
1233   Ветка 'b'
1234     Выходит из ближайшего цикла или switch — break;
1235   Ветка default
1237     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-329829"></a>

## FVTParser::ExecuteSGR

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 1243 · function

```
void FVTParser::ExecuteSGR()
```

AST · строки 1243–1353

```
1245 Если (CSIParams.Num() == 0)
1247   Вызывает CSIParams.Add(0)
1250 Цикл — for (int32 Index = 0; Index < CSIParams.Num(); ++Index)
1252   Объявляет — const int32 Param = CSIParams[Index];
1254   Выбор ветви — switch (Param)
1256     Ветка 0
1257       Записывает в CurrentForeground значение Buffer ? Buffer->DefaultCell.Foreground : FColor(212, 212, 212)
1258       Записывает в CurrentBackground значение Buffer ? Buffer->DefaultCell.Background : FColor(30, 30, 30)
1259       Записывает в CurrentAttributes значение ETerminalAttribute::None
1260       Выходит из ближайшего цикла или switch — break;
1261     Ветка 1
1261       Обновляет CurrentAttributes операцией |= с ETerminalAttribute::Bold
1261       Выходит из ближайшего цикла или switch — break;
1262     Ветка 2
1262       Обновляет CurrentAttributes операцией |= с ETerminalAttribute::Dim
1262       Выходит из ближайшего цикла или switch — break;
1263     Ветка 3
1263       Обновляет CurrentAttributes операцией |= с ETerminalAttribute::Italic
1263       Выходит из ближайшего цикла или switch — break;
1264     Ветка 4
1264       Обновляет CurrentAttributes операцией |= с ETerminalAttribute::Underline
1264       Выходит из ближайшего цикла или switch — break;
1265     Ветка 7
1265       Обновляет CurrentAttributes операцией |= с ETerminalAttribute::Inverse
1265       Выходит из ближайшего цикла или switch — break;
1266     Ветка 9
1266       Обновляет CurrentAttributes операцией |= с ETerminalAttribute::Strikethrough
1266       Выходит из ближайшего цикла или switch — break;
1267     Ветка 22
1267       Обновляет CurrentAttributes операцией &= с ~(ETerminalAttribute::Bold | ETerminalAttribute::Dim)
1267       Выходит из ближайшего цикла или switch — break;
1268     Ветка 23
1268       Обновляет CurrentAttributes операцией &= с ~ETerminalAttribute::Italic
1268       Выходит из ближайшего цикла или switch — break;
1269     Ветка 24
1269       Обновляет CurrentAttributes операцией &= с ~ETerminalAttribute::Underline
1269       Выходит из ближайшего цикла или switch — break;
1270     Ветка 27
1270       Обновляет CurrentAttributes операцией &= с ~ETerminalAttribute::Inverse
1270       Выходит из ближайшего цикла или switch — break;
1271     Ветка 29
1271       Обновляет CurrentAttributes операцией &= с ~ETerminalAttribute::Strikethrough
1271       Выходит из ближайшего цикла или switch — break;
1274     Ветка 30
1274     Ветка 31
1274     Ветка 32
1274     Ветка 33
1275     Ветка 34
1275     Ветка 35
1275     Ветка 36
1275     Ветка 37
1276       Записывает в CurrentForeground значение AnsiPalette[Param - 30]
1277       Выходит из ближайшего цикла или switch — break;
1280     Ветка 38
1281       Если (Index + 1 < CSIParams.Num())
1283         Если (CSIParams[Index + 1] == 5 && Index + 2 < CSIParams.Num())
1286           Объявляет — const int32 ColorIndex = CSIParams[Index + 2];
1287           Записывает в CurrentForeground значение Get256Color(ColorIndex)
1288           Обновляет Index операцией += с 2
1290         Иначе
1290           Если (CSIParams[Index + 1] == 2 && Index + 4 < CSIParams.Num())
1293             Записывает в CurrentForeground значение FColor( FMath::Clamp(CSIParams[Index + 2], 0, 255), FMath::Clamp(CSIParams[Index + 3], 0, 255), FMath::Clamp(CSIParams[Index + 4], 0, 255))
1297             Обновляет Index операцией += с 4
1300       Выходит из ближайшего цикла или switch — break;
1302     Ветка 39
1303       Записывает в CurrentForeground значение Buffer ? Buffer->DefaultCell.Foreground : FColor(212, 212, 212)
1304       Выходит из ближайшего цикла или switch — break;
1307     Ветка 40
1307     Ветка 41
1307     Ветка 42
1307     Ветка 43
1308     Ветка 44
1308     Ветка 45
1308     Ветка 46
1308     Ветка 47
1309       Записывает в CurrentBackground значение AnsiPalette[Param - 40]
1310       Выходит из ближайшего цикла или switch — break;
1313     Ветка 48
1314       Если (Index + 1 < CSIParams.Num())
1316         Если (CSIParams[Index + 1] == 5 && Index + 2 < CSIParams.Num())
1318           Объявляет — const int32 ColorIndex = CSIParams[Index + 2];
1319           Записывает в CurrentBackground значение Get256Color(ColorIndex)
1320           Обновляет Index операцией += с 2
1322         Иначе
1322           Если (CSIParams[Index + 1] == 2 && Index + 4 < CSIParams.Num())
1324             Записывает в CurrentBackground значение FColor( FMath::Clamp(CSIParams[Index + 2], 0, 255), FMath::Clamp(CSIParams[Index + 3], 0, 255), FMath::Clamp(CSIParams[Index + 4], 0, 255))
1328             Обновляет Index операцией += с 4
1331       Выходит из ближайшего цикла или switch — break;
1333     Ветка 49
1334       Записывает в CurrentBackground значение Buffer ? Buffer->DefaultCell.Background : FColor(30, 30, 30)
1335       Выходит из ближайшего цикла или switch — break;
1338     Ветка 90
1338     Ветка 91
1338     Ветка 92
1338     Ветка 93
1339     Ветка 94
1339     Ветка 95
1339     Ветка 96
1339     Ветка 97
1340       Записывает в CurrentForeground значение AnsiPalette[Param - 90 + 8]
1341       Выходит из ближайшего цикла или switch — break;
1344     Ветка 100
1344     Ветка 101
1344     Ветка 102
1344     Ветка 103
1345     Ветка 104
1345     Ветка 105
1345     Ветка 106
1345     Ветка 107
1346       Записывает в CurrentBackground значение AnsiPalette[Param - 100 + 8]
1347       Выходит из ближайшего цикла или switch — break;
1349     Ветка default
1350       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-329830"></a>

## FVTParser::ExecutePrivateMode

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 1357 · function

```
void FVTParser::ExecutePrivateMode(uint32 FinalByte)
```

AST · строки 1357–1408

```
1361 Если (CSIPrivatePrefix != '?')
1363   Завершает вызов без значения
1366 Цикл — for (int32 Index = 0; Index < CSIParams.Num(); ++Index)
1368   Объявляет — const int32 Mode = CSIParams[Index];
1370   Выбор ветви — switch (FinalByte)
1372     Ветка 'h'
1373       Выбор ветви — switch (Mode)
1375         Ветка 1
1375           Записывает в bApplicationCursorKeys значение true
1375           Выходит из ближайшего цикла или switch — break;
1376         Ветка 7
1376           Записывает в bAutoWrap значение true
1376           Выходит из ближайшего цикла или switch — break;
1377         Ветка 25
1377           Записывает в bCursorVisible значение true
1377           Выходит из ближайшего цикла или switch — break;
1378         Ветка 1000
1378           Записывает в MouseTrackingMode значение EMouseTrackingMode::Normal
1378           Выходит из ближайшего цикла или switch — break;
1379         Ветка 1002
1379           Записывает в MouseTrackingMode значение EMouseTrackingMode::ButtonEvent
1379           Выходит из ближайшего цикла или switch — break;
1380         Ветка 1003
1380           Записывает в MouseTrackingMode значение EMouseTrackingMode::Any
1380           Выходит из ближайшего цикла или switch — break;
1381         Ветка 1006
1381           Записывает в bSGRMouseEncoding значение true
1381           Выходит из ближайшего цикла или switch — break;
1382         Ветка 1049
1383           Вызывает Buffer->ActivateAlternateBuffer()
1384           Выходит из ближайшего цикла или switch — break;
1385         Ветка 2004
1385           Записывает в bBracketedPaste значение true
1385           Выходит из ближайшего цикла или switch — break;
1386         Ветка 2026
1386           Записывает в bSynchronizedOutput значение true
1386           Выходит из ближайшего цикла или switch — break;
1388       Выходит из ближайшего цикла или switch — break;
1389     Ветка 'l'
1390       Выбор ветви — switch (Mode)
1392         Ветка 1
1392           Записывает в bApplicationCursorKeys значение false
1392           Выходит из ближайшего цикла или switch — break;
1393         Ветка 7
1393           Записывает в bAutoWrap значение false
1393           Выходит из ближайшего цикла или switch — break;
1394         Ветка 25
1394           Записывает в bCursorVisible значение false
1394           Выходит из ближайшего цикла или switch — break;
1395         Ветка 1000
1396         Ветка 1002
1397         Ветка 1003
1397           Записывает в MouseTrackingMode значение EMouseTrackingMode::None
1397           Выходит из ближайшего цикла или switch — break;
1398         Ветка 1006
1398           Записывает в bSGRMouseEncoding значение false
1398           Выходит из ближайшего цикла или switch — break;
1399         Ветка 1049
1400           Вызывает Buffer->DeactivateAlternateBuffer()
1401           Выходит из ближайшего цикла или switch — break;
1402         Ветка 2004
1402           Записывает в bBracketedPaste значение false
1402           Выходит из ближайшего цикла или switch — break;
1403         Ветка 2026
1403           Записывает в bSynchronizedOutput значение false
1403           Выходит из ближайшего цикла или switch — break;
1405       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-329831"></a>

## FVTParser::ExecuteOSC

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 1412 · function

```
void FVTParser::ExecuteOSC()
```

AST · строки 1412–1433

```
1415 Объявляет — int32 SemicolonIndex;
1416 Если (OSCPayload.FindChar(TEXT(';'), SemicolonIndex))
1418   Объявляет — const FString CommandStr = OSCPayload.Left(SemicolonIndex);
1419   Объявляет — const int32 Command = FCString::Atoi(*CommandStr);
1420   Объявляет — const FString Payload = OSCPayload.Mid(SemicolonIndex + 1);
1422   Выбор ветви — switch (Command)
1424     Ветка 0
1425     Ветка 2
1426       Записывает в WindowTitle значение Payload
1427       Выходит из ближайшего цикла или switch — break;
1428     Ветка default
1430       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-329832"></a>

## FVTParser::IsZeroWidthCodepoint

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 1437 · function

```
bool FVTParser::IsZeroWidthCodepoint(uint32 Codepoint)
```

AST · строки 1437–1458

```
1440 Если (Codepoint >= 0xFE00 && Codepoint <= 0xFE0F)
1440   Возвращает true
1442 Если (Codepoint >= 0x0300 && Codepoint <= 0x036F)
1442   Возвращает true
1444 Если (Codepoint >= 0x200B && Codepoint <= 0x200D)
1444   Возвращает true
1446 Если (Codepoint == 0xFEFF)
1446   Возвращает true
1448 Если (Codepoint >= 0x1AB0 && Codepoint <= 0x1AFF)
1448   Возвращает true
1450 Если (Codepoint >= 0x1DC0 && Codepoint <= 0x1DFF)
1450   Возвращает true
1452 Если (Codepoint >= 0x20D0 && Codepoint <= 0x20FF)
1452   Возвращает true
1454 Если (Codepoint >= 0xFE20 && Codepoint <= 0xFE2F)
1454   Возвращает true
1456 Если (Codepoint >= 0xE0100 && Codepoint <= 0xE01EF)
1456   Возвращает true
1457 Возвращает false
```

<a id="sym-329833"></a>

## FVTParser::PutCharacter

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 1460 · function

```
void FVTParser::PutCharacter(TCHAR Character)
```

AST · строки 1460–1493

```
1462 Если (!Buffer)
1464   Завершает вызов без значения
1467 Объявляет — const int32 Columns = Buffer->GetColumns();
1470 Если (Buffer->Cursor.Column >= Columns)
1472   Если (bAutoWrap)
1474     Записывает в Buffer->Cursor.Column значение 0
1475     Вызывает LineFeed()
1477   Иначе
1479     Записывает в Buffer->Cursor.Column значение Columns - 1
1483 Объявляет — const int32 AbsoluteRow = Buffer->GetAbsoluteRow(Buffer->Cursor.Row, 0);
1485 Объявляет — FTerminalCell Cell;
1486 Записывает в Cell.Character значение Character
1487 Записывает в Cell.Foreground значение CurrentForeground
1488 Записывает в Cell.Background значение CurrentBackground
1489 Записывает в Cell.Attributes значение CurrentAttributes
1491 Вызывает Buffer->SetCell(AbsoluteRow, Buffer->Cursor.Column, Cell)
1492 Операция — Buffer->Cursor.Column++
```

<a id="sym-329834"></a>

## FVTParser::LineFeed

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 1495 · function

```
void FVTParser::LineFeed()
```

AST · строки 1495–1523

```
1497 Если (!Buffer)
1499   Завершает вызов без значения
1502 Объявляет — const int32 Bottom = GetEffectiveScrollBottom();
1504 Если (Buffer->Cursor.Row == Bottom)
1507   Объявляет — const int32 Top = GetEffectiveScrollTop();
1508   Если (Top == 0 && Bottom == Buffer->GetViewportRows() - 1)
1511     Вызывает Buffer->PushNewLine()
1513   Иначе
1516     Вызывает Buffer->ScrollRegionUp(Top, Bottom, 1)
1519 Иначе
1519   Если (Buffer->Cursor.Row < Buffer->GetViewportRows() - 1)
1521     Операция — Buffer->Cursor.Row++
```

<a id="sym-329835"></a>

## FVTParser::GetEffectiveScrollTop

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 1525 · function

```
int32 FVTParser::GetEffectiveScrollTop() const
```

AST · строки 1525–1528

```
1527 Возвращает (ScrollRegionTop >= 0) ? ScrollRegionTop : 0
```

<a id="sym-329836"></a>

## FVTParser::GetEffectiveScrollBottom

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 1530 · function

```
int32 FVTParser::GetEffectiveScrollBottom() const
```

AST · строки 1530–1537

```
1532 Если (!Buffer)
1534   Возвращает 0
1536 Возвращает (ScrollRegionBottom >= 0) ? ScrollRegionBottom : (Buffer->GetViewportRows() - 1)
```

<a id="sym-329837"></a>

## FVTParser::InitializeTabStops

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 1539 · function

```
void FVTParser::InitializeTabStops()
```

AST · строки 1539–1547

```
1541 Объявляет — const int32 MaxColumns = Buffer ? Buffer->GetColumns() : 256;
1542 Вызывает TabStops.SetNum(MaxColumns)
1543 Цикл — for (int32 Index = 0; Index < MaxColumns; ++Index)
1545   Записывает в TabStops[Index] значение (Index % 8 == 0)
```

<a id="sym-329838"></a>

## FVTParser::GetCSIParam

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 1549 · function

```
int32 FVTParser::GetCSIParam(int32 Index,int32 Default) const
```

AST · строки 1549–1556

```
1551 Если (Index < CSIParams.Num() && CSIParams[Index] != 0)
1553   Возвращает CSIParams[Index]
1555 Возвращает Default
```

<a id="sym-329839"></a>

## FVTParser::Get256Color

Plugins/Experimental/Terminal/Source/Terminal/Private/VTParser.cpp, строка 1558 · function

```
FColor FVTParser::Get256Color(int32 Index) const
```

AST · строки 1558–1587

```
1561 Если (Index >= 0 && Index < 16)
1563   Возвращает AnsiPalette[Index]
1567 Если (Index >= 16 && Index < 232)
1569   Объявляет — const int32 CubeIndex = Index - 16;
1570   Объявляет — const int32 Red = CubeIndex / 36;
1571   Объявляет — const int32 Green = (CubeIndex / 6) % 6;
1572   Объявляет — const int32 Blue = CubeIndex % 6;
1573   Возвращает FColor( Red ? (Red * 40 + 55) : 0, Green ? (Green * 40 + 55) : 0, Blue ? (Blue * 40 + 55) : 0)
1580 Если (Index >= 232 && Index < 256)
1582   Объявляет — const int32 Gray = (Index - 232) * 10 + 8;
1583   Возвращает FColor(Gray, Gray, Gray)
1586 Возвращает FColor(255, 255, 255)
```

<a id="sym-329840"></a>

## FConPTYSession::FConPTYSession

Plugins/Experimental/Terminal/Source/Terminal/Public/ConPTYSession.h, строка 24 · prototype

```
FConPTYSession::FConPTYSession()
```

[Разбор связанной реализации](symbols-0330.md#sym-329685)

<a id="sym-329841"></a>

## FConPTYSession::FConPTYSession

Plugins/Experimental/Terminal/Source/Terminal/Public/ConPTYSession.h, строка 27 · prototype

```
FConPTYSession::FConPTYSession(const FConPTYSession &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-329842"></a>

## FConPTYSession::operator =

Plugins/Experimental/Terminal/Source/Terminal/Public/ConPTYSession.h, строка 28 · prototype

```
FConPTYSession & FConPTYSession::operator =(const FConPTYSession &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-329843"></a>

## FConPTYSession::IsConPTYAvailable

Plugins/Experimental/Terminal/Source/Terminal/Public/ConPTYSession.h, строка 31 · prototype

```
bool FConPTYSession::IsConPTYAvailable()
```

[Разбор связанной реализации](symbols-0330.md#sym-329687)

Комментарий исходника

```
Check if the ConPTY API is available on this system.
```

<a id="sym-329844"></a>

## FConPTYSession::Create

Plugins/Experimental/Terminal/Source/Terminal/Public/ConPTYSession.h, строка 33 · prototype

```
bool FConPTYSession::Create(const FString & ShellPath,const FString & WorkingDirectory,int32 Columns,int32 Rows)
```

[Разбор связанной реализации](symbols-0330.md#sym-329688)

<a id="sym-329845"></a>

## FConPTYSession::Shutdown

Plugins/Experimental/Terminal/Source/Terminal/Public/ConPTYSession.h, строка 34 · prototype

```
void FConPTYSession::Shutdown()
```

[Разбор связанной реализации](symbols-0330.md#sym-329689)

<a id="sym-329846"></a>

## FConPTYSession::WriteInput

Plugins/Experimental/Terminal/Source/Terminal/Public/ConPTYSession.h, строка 35 · prototype

```
void FConPTYSession::WriteInput(TArrayView<const uint8> Data)
```

[Разбор связанной реализации](symbols-0330.md#sym-329690)

<a id="sym-329847"></a>

## FConPTYSession::Resize

Plugins/Experimental/Terminal/Source/Terminal/Public/ConPTYSession.h, строка 36 · prototype

```
void FConPTYSession::Resize(int32 Columns,int32 Rows)
```

[Разбор связанной реализации](symbols-0330.md#sym-329691)

<a id="sym-329848"></a>

## FConPTYSession::ConsumeOutput

Plugins/Experimental/Terminal/Source/Terminal/Public/ConPTYSession.h, строка 37 · prototype

```
TArray<uint8> FConPTYSession::ConsumeOutput()
```

[Разбор связанной реализации](symbols-0330.md#sym-329692)

<a id="sym-329849"></a>

## FConPTYSession::IsRunning

Plugins/Experimental/Terminal/Source/Terminal/Public/ConPTYSession.h, строка 38 · prototype

```
bool FConPTYSession::IsRunning() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329693)

<a id="sym-329850"></a>

## FConPTYSession::FReaderRunnable::FReaderRunnable

Plugins/Experimental/Terminal/Source/Terminal/Public/ConPTYSession.h, строка 46 · function

```
FConPTYSession::FReaderRunnable::FReaderRunnable(FConPTYSession * InOwner)
```

AST · строки 46–46

```
46 Инициализирует — : Owner(InOwner)
46 Пустое тело функции.
```

<a id="sym-329851"></a>

## FConPTYSession::FReaderRunnable::Run

Plugins/Experimental/Terminal/Source/Terminal/Public/ConPTYSession.h, строка 47 · prototype

```
uint32 FConPTYSession::FReaderRunnable::Run()
```

[Разбор связанной реализации](symbols-0330.md#sym-329694)

<a id="sym-329852"></a>

## FConPTYSession::FReaderRunnable::Stop

Plugins/Experimental/Terminal/Source/Terminal/Public/ConPTYSession.h, строка 48 · prototype

```
void FConPTYSession::FReaderRunnable::Stop()
```

[Разбор связанной реализации](symbols-0330.md#sym-329696)

<a id="sym-329853"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Experimental/Terminal/Source/Terminal/Public/ITerminalSession.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogTerminal,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-329854"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Experimental/Terminal/Source/Terminal/Public/ITerminalSession.h, строка 9 · prototype

```
DECLARE_DELEGATE_OneParam(FOnTerminalProcessExited,int32)
```

Явное объявление · строки 9–9

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnTerminalProcessExited,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-329855"></a>

## ITerminalSession::~ITerminalSession

Plugins/Experimental/Terminal/Source/Terminal/Public/ITerminalSession.h, строка 22 · prototype

```
ITerminalSession::~ITerminalSession()
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-329856"></a>

## ITerminalSession::CreateForCurrentPlatform

Plugins/Experimental/Terminal/Source/Terminal/Public/ITerminalSession.h, строка 32 · prototype

```
TSharedPtr<ITerminalSession> ITerminalSession::CreateForCurrentPlatform(FString & OutError)
```

[Разбор связанной реализации](symbols-0330.md#sym-329697)

Комментарий исходника

```
Create a platform-appropriate session backend.

Returns nullptr with an error message if no backend is available (e.g.
ConPTY missing on older Windows, or unsupported platform).

@param OutError Receives a user-visible error string when nullptr is returned.
```

<a id="sym-329857"></a>

## ITerminalSession::Create

Plugins/Experimental/Terminal/Source/Terminal/Public/ITerminalSession.h, строка 43 · prototype

```
bool ITerminalSession::Create(const FString & ShellPath,const FString & WorkingDirectory,int32 Columns,int32 Rows)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-329858"></a>

## ITerminalSession::Shutdown

Plugins/Experimental/Terminal/Source/Terminal/Public/ITerminalSession.h, строка 46 · prototype

```
void ITerminalSession::Shutdown()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-329859"></a>

## ITerminalSession::WriteInput

Plugins/Experimental/Terminal/Source/Terminal/Public/ITerminalSession.h, строка 49 · prototype

```
void ITerminalSession::WriteInput(TArrayView<const uint8> Data)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-329860"></a>

## ITerminalSession::Resize

Plugins/Experimental/Terminal/Source/Terminal/Public/ITerminalSession.h, строка 52 · prototype

```
void ITerminalSession::Resize(int32 Columns,int32 Rows)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-329861"></a>

## ITerminalSession::ConsumeOutput

Plugins/Experimental/Terminal/Source/Terminal/Public/ITerminalSession.h, строка 55 · prototype

```
TArray<uint8> ITerminalSession::ConsumeOutput()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-329862"></a>

## ITerminalSession::IsRunning

Plugins/Experimental/Terminal/Source/Terminal/Public/ITerminalSession.h, строка 58 · prototype

```
bool ITerminalSession::IsRunning() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-329863"></a>

## FPosixPTYSession::FPosixPTYSession

Plugins/Experimental/Terminal/Source/Terminal/Public/PosixPTYSession.h, строка 24 · prototype

```
FPosixPTYSession::FPosixPTYSession()
```

[Разбор связанной реализации](symbols-0330.md#sym-329699)

<a id="sym-329864"></a>

## FPosixPTYSession::FPosixPTYSession

Plugins/Experimental/Terminal/Source/Terminal/Public/PosixPTYSession.h, строка 27 · prototype

```
FPosixPTYSession::FPosixPTYSession(const FPosixPTYSession &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-329865"></a>

## FPosixPTYSession::operator =

Plugins/Experimental/Terminal/Source/Terminal/Public/PosixPTYSession.h, строка 28 · prototype

```
FPosixPTYSession & FPosixPTYSession::operator =(const FPosixPTYSession &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-329866"></a>

## FPosixPTYSession::Create

Plugins/Experimental/Terminal/Source/Terminal/Public/PosixPTYSession.h, строка 30 · prototype

```
bool FPosixPTYSession::Create(const FString & ShellPath,const FString & WorkingDirectory,int32 Columns,int32 Rows)
```

[Разбор связанной реализации](symbols-0330.md#sym-329701)

<a id="sym-329867"></a>

## FPosixPTYSession::Shutdown

Plugins/Experimental/Terminal/Source/Terminal/Public/PosixPTYSession.h, строка 31 · prototype

```
void FPosixPTYSession::Shutdown()
```

[Разбор связанной реализации](symbols-0330.md#sym-329702)

<a id="sym-329868"></a>

## FPosixPTYSession::WriteInput

Plugins/Experimental/Terminal/Source/Terminal/Public/PosixPTYSession.h, строка 32 · prototype

```
void FPosixPTYSession::WriteInput(TArrayView<const uint8> Data)
```

[Разбор связанной реализации](symbols-0330.md#sym-329703)

<a id="sym-329869"></a>

## FPosixPTYSession::Resize

Plugins/Experimental/Terminal/Source/Terminal/Public/PosixPTYSession.h, строка 33 · prototype

```
void FPosixPTYSession::Resize(int32 Columns,int32 Rows)
```

[Разбор связанной реализации](symbols-0330.md#sym-329704)

<a id="sym-329870"></a>

## FPosixPTYSession::ConsumeOutput

Plugins/Experimental/Terminal/Source/Terminal/Public/PosixPTYSession.h, строка 34 · prototype

```
TArray<uint8> FPosixPTYSession::ConsumeOutput()
```

[Разбор связанной реализации](symbols-0330.md#sym-329705)

<a id="sym-329871"></a>

## FPosixPTYSession::IsRunning

Plugins/Experimental/Terminal/Source/Terminal/Public/PosixPTYSession.h, строка 35 · prototype

```
bool FPosixPTYSession::IsRunning() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329706)

<a id="sym-329872"></a>

## FPosixPTYSession::FReaderRunnable::FReaderRunnable

Plugins/Experimental/Terminal/Source/Terminal/Public/PosixPTYSession.h, строка 43 · function

```
FPosixPTYSession::FReaderRunnable::FReaderRunnable(FPosixPTYSession * InOwner)
```

AST · строки 43–43

```
43 Инициализирует — : Owner(InOwner)
43 Пустое тело функции.
```

<a id="sym-329873"></a>

## FPosixPTYSession::FReaderRunnable::Run

Plugins/Experimental/Terminal/Source/Terminal/Public/PosixPTYSession.h, строка 44 · prototype

```
uint32 FPosixPTYSession::FReaderRunnable::Run()
```

[Разбор связанной реализации](symbols-0330.md#sym-329707)

<a id="sym-329874"></a>

## FPosixPTYSession::FReaderRunnable::Stop

Plugins/Experimental/Terminal/Source/Terminal/Public/PosixPTYSession.h, строка 45 · prototype

```
void FPosixPTYSession::FReaderRunnable::Stop()
```

[Разбор связанной реализации](symbols-0330.md#sym-329709)

<a id="sym-329875"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 16 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnTerminalOutputReceived,int32)
```

Явное объявление · строки 16–16

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnTerminalOutputReceived,int32). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-329876"></a>

## STerminal::SLATE_BEGIN_ARGS

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 30 · function

```
STerminal::SLATE_BEGIN_ARGS(STerminal)
```

AST · строки 30–31

```
31 Пустое тело функции.
```

<a id="sym-329877"></a>

## STerminal::SLATE_ARGUMENT

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 32 · prototype

```
STerminal::SLATE_ARGUMENT(TSharedPtr<SScrollBar>,ExternalScrollbar)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-329878"></a>

## STerminal::ExecuteCommand

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 40 · prototype

```
void STerminal::ExecuteCommand(const FString & Command)
```

[Разбор связанной реализации](symbols-0330.md#sym-329714)

Комментарий исходника

```
Write a command string to the terminal session followed by a carriage return.
```

<a id="sym-329879"></a>

## STerminal::IsSessionRunning

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 43 · prototype

```
bool STerminal::IsSessionRunning() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329715)

Комментарий исходника

```
Returns true once the terminal session has been created and is running.
```

<a id="sym-329880"></a>

## STerminal::GetLastOutputTime

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 49 · function

```
double STerminal::GetLastOutputTime() const
```

AST · строки 49–49

```
49 Возвращает LastOutputTime
```

<a id="sym-329881"></a>

## STerminal::GetAllInstances

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 52 · prototype

```
TArray<TSharedRef<STerminal>> STerminal::GetAllInstances()
```

[Разбор связанной реализации](symbols-0330.md#sym-329711)

Комментарий исходника

```
Snapshot of every live STerminal (and subclass). Game thread only. Expired entries are pruned.
```

<a id="sym-329882"></a>

## STerminal::ComputeDesiredSize

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 55 · prototype

```
FVector2D STerminal::ComputeDesiredSize(float LayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329717)

Комментарий исходника

```
~ Begin SWidget interface
```

<a id="sym-329883"></a>

## STerminal::OnPaint

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 56 · prototype

```
int32 STerminal::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329718)

<a id="sym-329884"></a>

## STerminal::OnKeyChar

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 57 · prototype

```
FReply STerminal::OnKeyChar(const FGeometry & MyGeometry,const FCharacterEvent & InCharacterEvent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329723)

<a id="sym-329885"></a>

## STerminal::OnKeyDown

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 58 · prototype

```
FReply STerminal::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329727)

<a id="sym-329886"></a>

## STerminal::OnMouseButtonDown

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 59 · prototype

```
FReply STerminal::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329728)

<a id="sym-329887"></a>

## STerminal::OnMouseButtonUp

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 60 · prototype

```
FReply STerminal::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329729)

<a id="sym-329888"></a>

## STerminal::OnMouseMove

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 61 · prototype

```
FReply STerminal::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329730)

<a id="sym-329889"></a>

## STerminal::OnMouseWheel

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 62 · prototype

```
FReply STerminal::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329731)

<a id="sym-329890"></a>

## STerminal::OnMouseButtonDoubleClick

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 63 · prototype

```
FReply STerminal::OnMouseButtonDoubleClick(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329732)

<a id="sym-329891"></a>

## STerminal::SupportsKeyboardFocus

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 64 · function

```
bool STerminal::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 64–64

```
64 Возвращает true
```

<a id="sym-329892"></a>

## STerminal::OnFocusReceived

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 65 · prototype

```
FReply STerminal::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329733)

<a id="sym-329893"></a>

## STerminal::OnFocusLost

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 66 · prototype

```
void STerminal::OnFocusLost(const FFocusEvent & InFocusEvent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329734)

<a id="sym-329894"></a>

## STerminal::OnCursorQuery

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 67 · prototype

```
FCursorReply STerminal::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329735)

<a id="sym-329895"></a>

## STerminal::OnTick

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 73 · prototype

```
EActiveTimerReturnType STerminal::OnTick(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0330.md#sym-329736)

Комментарий исходника

```
Tick handler  - consumes session output and parses it.
```

<a id="sym-329896"></a>

## STerminal::OnCursorBlink

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 76 · prototype

```
EActiveTimerReturnType STerminal::OnCursorBlink(double InCurrentTime,float InDeltaTime)
```

[Разбор связанной реализации](symbols-0330.md#sym-329737)

Комментарий исходника

```
Cursor blink timer.
```

<a id="sym-329897"></a>

## STerminal::MeasureCellSize

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 79 · prototype

```
void STerminal::MeasureCellSize(float LayoutScale=1.0f)
```

[Разбор связанной реализации](symbols-0330.md#sym-329738)

Комментарий исходника

```
Measure the monospace cell dimensions from the current font at the given layout scale.
```

<a id="sym-329898"></a>

## STerminal::InitializeTerminal

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 82 · prototype

```
void STerminal::InitializeTerminal()
```

[Разбор связанной реализации](symbols-0330.md#sym-329739)

Комментарий исходника

```
Deferred initialization  - creates buffer and terminal session at correct dimensions.
```

<a id="sym-329899"></a>

## STerminal::UpdateViewportDimensions

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 85 · prototype

```
void STerminal::UpdateViewportDimensions(const FGeometry & AllottedGeometry)
```

[Разбор связанной реализации](symbols-0330.md#sym-329740)

Комментарий исходника

```
Recompute viewport rows and columns from the widget's allocated geometry.
```

<a id="sym-329900"></a>

## STerminal::UpdateScrollBar

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 88 · prototype

```
void STerminal::UpdateScrollBar()
```

[Разбор связанной реализации](symbols-0330.md#sym-329746)

Комментарий исходника

```
Update the external scrollbar thumb position and size to reflect current scroll state.
```

<a id="sym-329901"></a>

## STerminal::PixelToCell

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 91 · prototype

```
FIntPoint STerminal::PixelToCell(const FGeometry & MyGeometry,const FVector2D & LocalPosition) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329741)

Комментарий исходника

```
Convert a local pixel position to a buffer-absolute cell coordinate.
```

<a id="sym-329902"></a>

## STerminal::IsCellSelected

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 94 · prototype

```
bool STerminal::IsCellSelected(int32 AbsoluteRow,int32 Column) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329742)

Комментарий исходника

```
Check if a cell is within the current selection range.
```

<a id="sym-329903"></a>

## STerminal::GetSelectedText

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 97 · prototype

```
FString STerminal::GetSelectedText() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329743)

Комментарий исходника

```
Get the selected text as a string.
```

<a id="sym-329904"></a>

## STerminal::ClearSelection

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 100 · prototype

```
void STerminal::ClearSelection()
```

[Разбор связанной реализации](symbols-0330.md#sym-329744)

Комментарий исходника

```
Clear the current selection.
```

<a id="sym-329905"></a>

## STerminal::PaintBackground

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 103 · prototype

```
void STerminal::PaintBackground(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329720)

Комментарий исходника

```
Paint per-cell backgrounds (inverse-aware).
```

<a id="sym-329906"></a>

## STerminal::PaintText

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 106 · prototype

```
void STerminal::PaintText(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329721)

Комментарий исходника

```
Paint text with monospace-safe batching, underline, and strikethrough.
```

<a id="sym-329907"></a>

## STerminal::PaintForeground

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 109 · prototype

```
void STerminal::PaintForeground(const FGeometry & AllottedGeometry,FSlateWindowElementList & OutDrawElements,int32 LayerId) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329722)

Комментарий исходника

```
Paint foreground overlays (selection highlight, cursor).
```

<a id="sym-329908"></a>

## STerminal::ComputeForegroundColor

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 112 · prototype

```
FColor STerminal::ComputeForegroundColor(const FTerminalCell & Cell)
```

[Разбор связанной реализации](symbols-0330.md#sym-329719)

Комментарий исходника

```
Compute the effective foreground color for a cell, applying inverse, bold, and dim.
```

<a id="sym-329909"></a>

## STerminal::ApplyColorScheme

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 115 · prototype

```
void STerminal::ApplyColorScheme(const FTerminalColorScheme & Scheme)
```

[Разбор связанной реализации](symbols-0330.md#sym-329745)

Комментарий исходника

```
Apply a color scheme to default cell colors.
```

<a id="sym-329910"></a>

## STerminal::HandleProcessExited

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 118 · prototype

```
void STerminal::HandleProcessExited(int32 ExitCode)
```

[Разбор связанной реализации](symbols-0330.md#sym-329749)

Комментарий исходника

```
Called when the shell process exits.
```

<a id="sym-329911"></a>

## STerminal::HandleScrollBarScrolled

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 121 · prototype

```
void STerminal::HandleScrollBarScrolled(float InScrollOffsetFraction)
```

[Разбор связанной реализации](symbols-0330.md#sym-329747)

Комментарий исходника

```
Called when the user drags the external scrollbar.
```

<a id="sym-329912"></a>

## STerminal::SendMouseEvent

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 124 · prototype

```
void STerminal::SendMouseEvent(int32 Button,int32 Column,int32 Row,bool bRelease)
```

[Разбор связанной реализации](symbols-0330.md#sym-329748)

Комментарий исходника

```
Send a mouse event escape sequence to the session when mouse tracking is active.
```

<a id="sym-329913"></a>

## STerminal::HandleShiftArrowSelection

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 127 · prototype

```
TOptional<FReply> STerminal::HandleShiftArrowSelection(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0330.md#sym-329724)

Комментарий исходника

```
Shift+Arrow: start or extend the keyboard selection. Returns a handled reply when consumed.
```

<a id="sym-329914"></a>

## STerminal::HandleCopyShortcut

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 132 · prototype

```
TOptional<FReply> STerminal::HandleCopyShortcut(const FKeyEvent & InKeyEvent,bool bCopyPasteModifier)
```

[Разбор связанной реализации](symbols-0330.md#sym-329725)

Комментарий исходника

```
Copy the current selection to the OS clipboard on the platform's copy shortcut.
 Returns a handled reply when the selection was copied; empty otherwise so the caller can fall
 through (e.g. sending ETX on Ctrl+C without a selection).
```

<a id="sym-329915"></a>

## STerminal::HandlePasteShortcut

Plugins/Experimental/Terminal/Source/Terminal/Public/STerminal.h, строка 137 · prototype

```
TOptional<FReply> STerminal::HandlePasteShortcut(const FKeyEvent & InKeyEvent,bool bCopyPasteModifier)
```

[Разбор связанной реализации](symbols-0330.md#sym-329726)

Комментарий исходника

```
Paste the OS clipboard into the session on the platform's paste shortcut, wrapping in bracketed
 paste sequences when the parser is in bracketed-paste mode. Returns a handled reply when the
 event matched the paste shortcut; empty otherwise.
```

<a id="sym-329916"></a>

## FTerminalBuffer::FTerminalBuffer

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 54 · prototype

```
FTerminalBuffer::FTerminalBuffer()
```

[Разбор связанной реализации](symbols-0330.md#sym-329750)

<a id="sym-329917"></a>

## FTerminalBuffer::Initialize

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 56 · prototype

```
void FTerminalBuffer::Initialize(int32 InColumns,int32 InViewportRows,int32 InScrollbackLimit)
```

[Разбор связанной реализации](symbols-0330.md#sym-329751)

<a id="sym-329918"></a>

## FTerminalBuffer::Resize

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 58 · prototype

```
void FTerminalBuffer::Resize(int32 InColumns,int32 InViewportRows)
```

[Разбор связанной реализации](symbols-0330.md#sym-329752)

<a id="sym-329919"></a>

## FTerminalBuffer::GetCell

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 61 · prototype

```
const FTerminalCell & FTerminalBuffer::GetCell(int32 AbsoluteRow,int32 Column) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329753)

Комментарий исходника

```
Get a cell by absolute row index (0 = oldest scrollback row) and column.
```

<a id="sym-329920"></a>

## FTerminalBuffer::SetCell

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 64 · prototype

```
void FTerminalBuffer::SetCell(int32 AbsoluteRow,int32 Column,const FTerminalCell & Cell)
```

[Разбор связанной реализации](symbols-0330.md#sym-329754)

Комментарий исходника

```
Set a cell by absolute row index and column.
```

<a id="sym-329921"></a>

## FTerminalBuffer::PushNewLine

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 67 · prototype

```
void FTerminalBuffer::PushNewLine()
```

[Разбор связанной реализации](symbols-0330.md#sym-329755)

Комментарий исходника

```
Push a new blank line at the bottom, advancing the ring buffer.
```

<a id="sym-329922"></a>

## FTerminalBuffer::GetAbsoluteRow

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 70 · prototype

```
int32 FTerminalBuffer::GetAbsoluteRow(int32 ViewportRow,int32 ScrollOffset) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329756)

Комментарий исходника

```
Get the absolute row index for a given viewport row (0 = top of viewport) and scroll offset.
```

<a id="sym-329923"></a>

## FTerminalBuffer::Clear

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 73 · prototype

```
void FTerminalBuffer::Clear()
```

[Разбор связанной реализации](symbols-0330.md#sym-329757)

Комментарий исходника

```
Clear the entire buffer.
```

<a id="sym-329924"></a>

## FTerminalBuffer::GetScrollbackLength

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 76 · prototype

```
int32 FTerminalBuffer::GetScrollbackLength() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329758)

Комментарий исходника

```
Get the number of rows available for scrollback (above the viewport).
```

<a id="sym-329925"></a>

## FTerminalBuffer::GetTotalRows

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 79 · prototype

```
int32 FTerminalBuffer::GetTotalRows() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329759)

Комментарий исходника

```
Get the total number of rows written (viewport + scrollback).
```

<a id="sym-329926"></a>

## FTerminalBuffer::GetColumns

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 81 · function

```
int32 FTerminalBuffer::GetColumns() const
```

AST · строки 81–81

```
81 Возвращает Columns
```

<a id="sym-329927"></a>

## FTerminalBuffer::GetViewportRows

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 82 · function

```
int32 FTerminalBuffer::GetViewportRows() const
```

AST · строки 82–82

```
82 Возвращает ViewportRows
```

<a id="sym-329928"></a>

## FTerminalBuffer::ScrollRegionUp

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 85 · prototype

```
void FTerminalBuffer::ScrollRegionUp(int32 TopRow,int32 BottomRow,int32 Count)
```

[Разбор связанной реализации](symbols-0330.md#sym-329760)

Комментарий исходника

```
Scroll a region of viewport rows up by Count lines, filling new lines with blank cells.
```

<a id="sym-329929"></a>

## FTerminalBuffer::ScrollRegionDown

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 88 · prototype

```
void FTerminalBuffer::ScrollRegionDown(int32 TopRow,int32 BottomRow,int32 Count)
```

[Разбор связанной реализации](symbols-0330.md#sym-329761)

Комментарий исходника

```
Scroll a region of viewport rows down by Count lines, filling new lines with blank cells.
```

<a id="sym-329930"></a>

## FTerminalBuffer::FillRegion

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 91 · prototype

```
void FTerminalBuffer::FillRegion(int32 AbsoluteRowStart,int32 ColumnStart,int32 AbsoluteRowEnd,int32 ColumnEnd,const FTerminalCell & Cell)
```

[Разбор связанной реализации](symbols-0330.md#sym-329762)

Комментарий исходника

```
Fill a region of cells with a given cell value.
```

<a id="sym-329931"></a>

## FTerminalBuffer::GetTextInRange

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 94 · prototype

```
FString FTerminalBuffer::GetTextInRange(int32 StartRow,int32 StartColumn,int32 EndRow,int32 EndColumn) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329763)

Комментарий исходника

```
Get text content from a range of buffer-absolute rows.
```

<a id="sym-329932"></a>

## FTerminalBuffer::ClearScrollback

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 97 · prototype

```
void FTerminalBuffer::ClearScrollback()
```

[Разбор связанной реализации](symbols-0330.md#sym-329764)

Комментарий исходника

```
Clear all scrollback rows, keeping only the current viewport content.
```

<a id="sym-329933"></a>

## FTerminalBuffer::ActivateAlternateBuffer

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 105 · prototype

```
void FTerminalBuffer::ActivateAlternateBuffer()
```

[Разбор связанной реализации](symbols-0330.md#sym-329765)

Комментарий исходника

```
Alternate screen buffer support.
```

<a id="sym-329934"></a>

## FTerminalBuffer::DeactivateAlternateBuffer

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 106 · prototype

```
void FTerminalBuffer::DeactivateAlternateBuffer()
```

[Разбор связанной реализации](symbols-0330.md#sym-329766)

<a id="sym-329935"></a>

## FTerminalBuffer::IsAlternateBufferActive

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 107 · function

```
bool FTerminalBuffer::IsAlternateBufferActive() const
```

AST · строки 107–107

```
107 Возвращает bAlternateBufferActive
```

<a id="sym-329936"></a>

## FTerminalBuffer::GetRingIndex

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 112 · prototype

```
int32 FTerminalBuffer::GetRingIndex(int32 AbsoluteRow) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329767)

Комментарий исходника

```
Get the ring buffer index for an absolute row.
```

<a id="sym-329937"></a>

## FTerminalBuffer::EnsureRow

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalBuffer.h, строка 115 · prototype

```
void FTerminalBuffer::EnsureRow(int32 RingIndex)
```

[Разбор связанной реализации](symbols-0330.md#sym-329768)

Комментарий исходника

```
Ensure a row exists at the given ring index with correct column count.
```

<a id="sym-329938"></a>

## FTerminalColorScheme::MakeDefault

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalColorScheme.h, строка 23 · prototype

```
FTerminalColorScheme FTerminalColorScheme::MakeDefault()
```

[Разбор связанной реализации](symbols-0330.md#sym-329769)

Комментарий исходника

```
Create a default scheme.
```

<a id="sym-329939"></a>

## FTerminalColorScheme::FromJSON

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalColorScheme.h, строка 26 · prototype

```
bool FTerminalColorScheme::FromJSON(const FString & JSONString,FTerminalColorScheme & OutScheme)
```

[Разбор связанной реализации](symbols-0330.md#sym-329770)

Комментарий исходника

```
Parse a scheme from a JSON string. Returns true on success.
```

<a id="sym-329940"></a>

## UE::Terminal::TranslateKeyToBytes

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalKeyTranslator.h, строка 35 · prototype

```
TArray<uint8> UE::Terminal::TranslateKeyToBytes(const FKeyEvent & KeyEvent,const FKeyTranslationOptions & Options)
```

[Разбор связанной реализации](symbols-0330.md#sym-329784)

Комментарий исходника

```
Translate a Slate key event to the byte sequence a VT-compatible shell expects.

Covers:
 - Ctrl+A..Z via the `ch & 0x1F` bitmask.
 - Ctrl+Space / [ / \ / ] / / / ? control-byte mappings.
 - Enter, Tab (plus Shift+Tab = CSI Z), Escape, BackSpace (plus Ctrl/Alt variants).
 - Arrows, Home, End, Insert, Delete, PageUp, PageDown, F1..F12 with the xterm modifier parameter
   `1 + (Shift?1:0) + (Alt?2:0) + (Ctrl?4:0)`.
 - Alt+<printable> readline meta: `ESC <byte>`. Guarded against AltGr (LeftCtrl + RightAlt on Windows).

Returns an empty array when the key has no terminal meaning: pure modifier presses (Shift/Ctrl/Alt alone),
unmapped keys, and printable characters that belong to the OnKeyChar path.

Non-goals: Kitty keyboard protocol, DECKPAM (application keypad), C1 8-bit control sequences.
Add with concrete motivation.
```

<a id="sym-329941"></a>

## FTerminalModule::StartupModule

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalModule.h, строка 14 · prototype

```
void FTerminalModule::StartupModule()
```

[Разбор связанной реализации](symbols-0330.md#sym-329787)

<a id="sym-329942"></a>

## FTerminalModule::ShutdownModule

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalModule.h, строка 16 · prototype

```
void FTerminalModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0330.md#sym-329789)

<a id="sym-329943"></a>

## FTerminalModule::SpawnTerminalTab

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalModule.h, строка 20 · prototype

```
TSharedRef<SDockTab> FTerminalModule::SpawnTerminalTab(const FSpawnTabArgs & SpawnTabArgs)
```

[Разбор связанной реализации](symbols-0330.md#sym-329790)

<a id="sym-329944"></a>

## FTerminalModule::HandleCanCloseEditor

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalModule.h, строка 23 · prototype

```
bool FTerminalModule::HandleCanCloseEditor()
```

[Разбор связанной реализации](symbols-0330.md#sym-329792)

Комментарий исходника

```
Returns false (vetoes close) if any STerminal is producing output and the user declines to close.
```

<a id="sym-329945"></a>

## UTerminalSubsystem::Initialize

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalSubsystem.h, строка 21 · prototype

```
void UTerminalSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0330.md#sym-329793)

Комментарий исходника

```
~ Begin USubsystem interface
```

<a id="sym-329946"></a>

## UTerminalSubsystem::Deinitialize

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalSubsystem.h, строка 22 · prototype

```
void UTerminalSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0330.md#sym-329794)

<a id="sym-329947"></a>

## UTerminalSubsystem::GetActiveColorScheme

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalSubsystem.h, строка 26 · prototype

```
FTerminalColorScheme UTerminalSubsystem::GetActiveColorScheme() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329795)

Комментарий исходника

```
Get the active color scheme based on settings.
```

<a id="sym-329948"></a>

## UTerminalSubsystem::GetColorScheme

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalSubsystem.h, строка 29 · prototype

```
FTerminalColorScheme UTerminalSubsystem::GetColorScheme(const FString & Name) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329796)

Комментарий исходника

```
Get a color scheme by name. Returns the default if not found.
```

<a id="sym-329949"></a>

## UTerminalSubsystem::ReloadColorSchemes

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalSubsystem.h, строка 32 · prototype

```
void UTerminalSubsystem::ReloadColorSchemes()
```

[Разбор связанной реализации](symbols-0330.md#sym-329797)

Комментарий исходника

```
Reload color schemes from disk.
```

<a id="sym-329950"></a>

## TerminalUtilities::IsMonospaceSafe

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalUtilities.h, строка 11 · prototype

```
bool TerminalUtilities::IsMonospaceSafe(TCHAR Character)
```

[Разбор связанной реализации](symbols-0330.md#sym-329798)

Комментарий исходника

```
Returns true for characters that the primary monospace font will render with correct cell-width advance.
```

<a id="sym-329951"></a>

## TerminalUtilities::ResolveSystemFontPath

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalUtilities.h, строка 14 · prototype

```
FString TerminalUtilities::ResolveSystemFontPath(const FString & FontFamily)
```

[Разбор связанной реализации](symbols-0330.md#sym-329799)

Комментарий исходника

```
Resolve a font family name to an absolute .ttf path in the system Fonts directory. Returns empty if not found.
```

<a id="sym-329952"></a>

## TerminalUtilities::GetFallbackFontNames

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalUtilities.h, строка 17 · prototype

```
TArrayView<const TCHAR * const> TerminalUtilities::GetFallbackFontNames()
```

[Разбор связанной реализации](symbols-0330.md#sym-329800)

Комментарий исходника

```
Platform-appropriate monospace font fallback names, tried in order.
```

<a id="sym-329953"></a>

## TerminalUtilities::GetSymbolFontNames

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalUtilities.h, строка 20 · prototype

```
TArrayView<const TCHAR * const> TerminalUtilities::GetSymbolFontNames()
```

[Разбор связанной реализации](symbols-0330.md#sym-329801)

Комментарий исходника

```
Platform-appropriate symbol font names (box drawing, arrows, math, etc.), tried in order.
```

<a id="sym-329954"></a>

## TerminalUtilities::GetEmojiFontNames

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalUtilities.h, строка 23 · prototype

```
TArrayView<const TCHAR * const> TerminalUtilities::GetEmojiFontNames()
```

[Разбор связанной реализации](symbols-0330.md#sym-329802)

Комментарий исходника

```
Platform-appropriate emoji font names, tried in order.
```

<a id="sym-329955"></a>

## TerminalUtilities::GetEngineFallbackFontPath

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalUtilities.h, строка 26 · prototype

```
FString TerminalUtilities::GetEngineFallbackFontPath()
```

[Разбор связанной реализации](symbols-0330.md#sym-329803)

Комментарий исходника

```
Engine-bundled monospace font path, used as final fallback when no system font is found.
```

<a id="sym-329956"></a>

## TerminalUtilities::ParseHexColor

Plugins/Experimental/Terminal/Source/Terminal/Public/TerminalUtilities.h, строка 29 · prototype

```
FLinearColor TerminalUtilities::ParseHexColor(const FString & HexString)
```

[Разбор связанной реализации](symbols-0330.md#sym-329804)

Комментарий исходника

```
Parse a hex color string (with or without leading '#') into a linear color. Returns white on invalid input.
```

<a id="sym-329957"></a>

## FVTParser::FVTParser

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 22 · prototype

```
FVTParser::FVTParser()
```

[Разбор связанной реализации](symbols-0330.md#sym-329805)

<a id="sym-329958"></a>

## FVTParser::SetBuffer

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 25 · prototype

```
void FVTParser::SetBuffer(FTerminalBuffer * InBuffer)
```

[Разбор связанной реализации](symbols-0330.md#sym-329806)

Комментарий исходника

```
Bind the parser to a terminal buffer. Must be called before Parse().
```

<a id="sym-329959"></a>

## FVTParser::Parse

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 28 · prototype

```
void FVTParser::Parse(const uint8 * Data,int32 Length)
```

[Разбор связанной реализации](symbols-0330.md#sym-329811)

Комментарий исходника

```
Parse a chunk of UTF-8 bytes.
```

<a id="sym-329960"></a>

## FVTParser::Reset

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 31 · prototype

```
void FVTParser::Reset()
```

[Разбор связанной реализации](symbols-0330.md#sym-329807)

Комментарий исходника

```
Reset the parser and SGR state to defaults.
```

<a id="sym-329961"></a>

## FVTParser::GetDebugStateName

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 34 · prototype

```
FString FVTParser::GetDebugStateName() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329808)

Комментарий исходника

```
Get the current parser state as a debug string.
```

<a id="sym-329962"></a>

## FVTParser::InitializeTabStops

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 37 · prototype

```
void FVTParser::InitializeTabStops()
```

[Разбор связанной реализации](symbols-0330.md#sym-329837)

Комментарий исходника

```
Initialize default tab stops (every 8 columns).
```

<a id="sym-329963"></a>

## FVTParser::ProcessCodepoint

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 117 · prototype

```
void FVTParser::ProcessCodepoint(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329812)

Комментарий исходника

```
Process a single decoded Unicode codepoint.
```

<a id="sym-329964"></a>

## FVTParser::ClearSequenceState

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 120 · prototype

```
void FVTParser::ClearSequenceState()
```

[Разбор связанной реализации](symbols-0330.md#sym-329809)

Комментарий исходника

```
Reset CSI/DCS parameter accumulation state (the spec's "clear" action).
```

<a id="sym-329965"></a>

## FVTParser::TryExecuteC0

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 123 · prototype

```
bool FVTParser::TryExecuteC0(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329810)

Комментарий исходника

```
Execute a C0 control character in Ground context. Returns true if handled.
```

<a id="sym-329966"></a>

## FVTParser::HandleGround

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 126 · prototype

```
void FVTParser::HandleGround(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329813)

Комментарий исходника

```
State handlers.
```

<a id="sym-329967"></a>

## FVTParser::HandleEscape

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 127 · prototype

```
void FVTParser::HandleEscape(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329814)

<a id="sym-329968"></a>

## FVTParser::HandleEscapeIntermediate

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 128 · prototype

```
void FVTParser::HandleEscapeIntermediate(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329815)

<a id="sym-329969"></a>

## FVTParser::HandleCSIEntry

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 129 · prototype

```
void FVTParser::HandleCSIEntry(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329816)

<a id="sym-329970"></a>

## FVTParser::HandleCSIParam

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 130 · prototype

```
void FVTParser::HandleCSIParam(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329817)

<a id="sym-329971"></a>

## FVTParser::HandleCSIIntermediate

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 131 · prototype

```
void FVTParser::HandleCSIIntermediate(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329818)

<a id="sym-329972"></a>

## FVTParser::HandleCSIIgnore

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 132 · prototype

```
void FVTParser::HandleCSIIgnore(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329819)

<a id="sym-329973"></a>

## FVTParser::HandleOSCString

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 133 · prototype

```
void FVTParser::HandleOSCString(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329820)

<a id="sym-329974"></a>

## FVTParser::HandleDCSEntry

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 134 · prototype

```
void FVTParser::HandleDCSEntry(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329821)

<a id="sym-329975"></a>

## FVTParser::HandleDCSParam

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 135 · prototype

```
void FVTParser::HandleDCSParam(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329822)

<a id="sym-329976"></a>

## FVTParser::HandleDCSIntermediate

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 136 · prototype

```
void FVTParser::HandleDCSIntermediate(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329823)

<a id="sym-329977"></a>

## FVTParser::HandleDCSPassthrough

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 137 · prototype

```
void FVTParser::HandleDCSPassthrough(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329824)

<a id="sym-329978"></a>

## FVTParser::HandleDCSIgnore

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 138 · prototype

```
void FVTParser::HandleDCSIgnore(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329825)

<a id="sym-329979"></a>

## FVTParser::HandleSOSPMAPCString

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 139 · prototype

```
void FVTParser::HandleSOSPMAPCString(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329826)

<a id="sym-329980"></a>

## FVTParser::ExecuteCSI

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 142 · prototype

```
void FVTParser::ExecuteCSI(uint32 FinalByte)
```

[Разбор связанной реализации](symbols-0330.md#sym-329828)

Комментарий исходника

```
Execute a completed CSI sequence.
```

<a id="sym-329981"></a>

## FVTParser::ExecuteSGR

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 145 · prototype

```
void FVTParser::ExecuteSGR()
```

[Разбор связанной реализации](symbols-0330.md#sym-329829)

Комментарий исходника

```
Execute an SGR (Select Graphic Rendition) sequence.
```

<a id="sym-329982"></a>

## FVTParser::ExecutePrivateMode

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 148 · prototype

```
void FVTParser::ExecutePrivateMode(uint32 FinalByte)
```

[Разбор связанной реализации](symbols-0330.md#sym-329830)

Комментарий исходника

```
Execute a DECSET/DECRST private mode sequence.
```

<a id="sym-329983"></a>

## FVTParser::ExecuteEscapeSequence

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 151 · prototype

```
void FVTParser::ExecuteEscapeSequence(uint32 FinalByte)
```

[Разбор связанной реализации](symbols-0330.md#sym-329827)

Комментарий исходника

```
Execute a completed escape sequence with intermediates.
```

<a id="sym-329984"></a>

## FVTParser::ExecuteOSC

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 154 · prototype

```
void FVTParser::ExecuteOSC()
```

[Разбор связанной реализации](symbols-0330.md#sym-329831)

Комментарий исходника

```
Execute a completed OSC sequence.
```

<a id="sym-329985"></a>

## FVTParser::PutCharacter

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 157 · prototype

```
void FVTParser::PutCharacter(TCHAR Character)
```

[Разбор связанной реализации](symbols-0330.md#sym-329833)

Комментарий исходника

```
Write a printable character at the cursor position.
```

<a id="sym-329986"></a>

## FVTParser::IsZeroWidthCodepoint

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 160 · prototype

```
bool FVTParser::IsZeroWidthCodepoint(uint32 Codepoint)
```

[Разбор связанной реализации](symbols-0330.md#sym-329832)

Комментарий исходника

```
Check if a codepoint is zero-width (combining marks, variation selectors, etc.).
```

<a id="sym-329987"></a>

## FVTParser::LineFeed

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 163 · prototype

```
void FVTParser::LineFeed()
```

[Разбор связанной реализации](symbols-0330.md#sym-329834)

Комментарий исходника

```
Advance the cursor to the next line, scrolling if necessary.
```

<a id="sym-329988"></a>

## FVTParser::GetEffectiveScrollTop

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 166 · prototype

```
int32 FVTParser::GetEffectiveScrollTop() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329835)

Комментарий исходника

```
Get the effective scroll region boundaries.
```

<a id="sym-329989"></a>

## FVTParser::GetEffectiveScrollBottom

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 167 · prototype

```
int32 FVTParser::GetEffectiveScrollBottom() const
```

[Разбор связанной реализации](symbols-0330.md#sym-329836)

<a id="sym-329990"></a>

## FVTParser::GetCSIParam

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 170 · prototype

```
int32 FVTParser::GetCSIParam(int32 Index,int32 Default) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329838)

Комментарий исходника

```
Helper to get a CSI parameter with a default value.
```

<a id="sym-329991"></a>

## FVTParser::Get256Color

Plugins/Experimental/Terminal/Source/Terminal/Public/VTParser.h, строка 173 · prototype

```
FColor FVTParser::Get256Color(int32 Index) const
```

[Разбор связанной реализации](symbols-0330.md#sym-329839)

Комментарий исходника

```
Get a color from the 256-color palette. Indices 0-15 use AnsiPalette.
```

<a id="sym-329992"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/Terminal/Source/TerminalTests/Private/TerminalTestsModule.cpp, строка 9 · prototype

```
IMPLEMENT_MODULE(FTerminalTestsModule,TerminalTests)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-329993"></a>

## ParseTerminalString

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 20 · function

```
void ParseTerminalString(FVTParser & Parser,const FString & Text)
```

AST · строки 20–24

```
22 Объявляет — const FTCHARToUTF8 Utf8(*Text);
23 Вызывает Parser.Parse(reinterpret_cast<const uint8*>(Utf8.Get()), Utf8.Length())
```

<a id="sym-329994"></a>

## MakeKeyEvent

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 29 · function

```
FKeyEvent MakeKeyEvent(FKey Key,bool bShift=false,bool bCtrl=false,bool bAlt=false,bool bCmd=false)
```

AST · строки 29–33

```
31 Объявляет — FModifierKeysState Modifiers(bShift, false, bCtrl, false, bAlt, false, bCmd, false, false);
32 Возвращает FKeyEvent(Key, Modifiers, 0, false, 0, 0)
```

<a id="sym-329995"></a>

## MakeCopyPasteKeyEvent

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 36 · function

```
FKeyEvent MakeCopyPasteKeyEvent(FKey Key)
```

AST · строки 36–43

```
38 Ветка препроцессора — #if PLATFORM_MAC
39   Возвращает MakeKeyEvent(Key, /*bShift*/ false, /*bCtrl*/ false, /*bAlt*/ false, /*bCmd*/ true)
40   Ветка препроцессора — #else
41     Возвращает MakeKeyEvent(Key, /*bShift*/ false, /*bCtrl*/ true)
```

<a id="sym-329996"></a>

## FFakeTerminalSession::Create

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 51 · function

```
bool FFakeTerminalSession::Create(const FString &,const FString &,int32,int32)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-329997"></a>

## FFakeTerminalSession::Shutdown

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 52 · function

```
void FFakeTerminalSession::Shutdown()
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-329998"></a>

## FFakeTerminalSession::WriteInput

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 53 · function

```
void FFakeTerminalSession::WriteInput(TArrayView<const uint8> Data)
```

AST · строки 53–56

```
55 Вызывает WrittenBytes.Append(Data.GetData(), Data.Num())
```

<a id="sym-329999"></a>

## FFakeTerminalSession::Resize

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 57 · function

```
void FFakeTerminalSession::Resize(int32,int32)
```

AST · строки 57–57

```
57 Пустое тело функции.
```

<a id="sym-330000"></a>

## FFakeTerminalSession::ConsumeOutput

Plugins/Experimental/Terminal/Source/TerminalTests/Private/Tests/STerminalTests.cpp, строка 58 · function

```
TArray<uint8> FFakeTerminalSession::ConsumeOutput()
```

AST · строки 58–58

```
58 Возвращает {}
```

