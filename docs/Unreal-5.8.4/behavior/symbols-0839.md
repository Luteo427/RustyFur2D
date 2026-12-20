# Записи 838001–839000

[По модулям](README.md) · [Предыдущий том](symbols-0838.md) · [Следующий том](symbols-0840.md)

<a id="sym-838001"></a>

## UAvaPlayable::UpdateRemoteControlCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 115 · prototype

```
EAvaPlayableCommandResult UAvaPlayable::UpdateRemoteControlCommand(const TSharedRef<FAvaPlayableRemoteControlValues> & InRemoteControlValues,EAvaPlayableRCUpdateFlags InFlags=EAvaPlayableRCUpdateFlags::None)
```

[Разбор связанной реализации](symbols-0836.md#sym-835470)

<a id="sym-838002"></a>

## UAvaPlayable::IsRemoteProxy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 116 · function

```
bool UAvaPlayable::IsRemoteProxy() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 116–116

```
116 Возвращает false
```

<a id="sym-838003"></a>

## UAvaPlayable::GetShouldBeVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 117 · function

```
bool UAvaPlayable::GetShouldBeVisible() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 117–117

```
117 Возвращает true
```

<a id="sym-838004"></a>

## UAvaPlayable::SetShouldBeVisible

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 118 · function

```
void UAvaPlayable::SetShouldBeVisible(bool bInShouldBeVisible)
```

AST · строки 118–118

```
118 Пустое тело функции.
```

<a id="sym-838005"></a>

## UAvaPlayable::SetupView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 119 · function

```
void UAvaPlayable::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

AST · строки 119–119

```
119 Пустое тело функции.
```

<a id="sym-838006"></a>

## UAvaPlayable::IsReadyToPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 125 · function

```
bool UAvaPlayable::IsReadyToPlay() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 125–128

```
127 Возвращает true
```

<a id="sym-838007"></a>

## UAvaPlayable::BeginPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 135 · prototype

```
void UAvaPlayable::BeginPlay(const FAvaInstancePlaySettings & InWorldPlaySettings)
```

[Разбор связанной реализации](symbols-0836.md#sym-835471)

Комментарий исходника

```
@brief Ensures the given asset is playing (visible) with the given parameters.
@param InWorldPlaySettings World settings (render target) to render this asset with.
@remark This doesn't trigger the animations.
```

<a id="sym-838008"></a>

## UAvaPlayable::EndPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 140 · prototype

```
void UAvaPlayable::EndPlay(EAvaPlayableEndPlayOptions InOptions)
```

[Разбор связанной реализации](symbols-0836.md#sym-835472)

Комментарий исходника

```
@brief Make this asset not play anymore (will end up hidden)
```

<a id="sym-838009"></a>

## UAvaPlayable::IsPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 142 · function

```
bool UAvaPlayable::IsPlaying() const
```

AST · строки 142–142

```
142 Возвращает bIsPlaying
```

<a id="sym-838010"></a>

## UAvaPlayable::GetPlayableGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 144 · function

```
UAvaPlayableGroup * UAvaPlayable::GetPlayableGroup() const
```

AST · строки 144–144

```
144 Возвращает PlayableGroup
```

<a id="sym-838011"></a>

## UAvaPlayable::GetPlayWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 146 · function

```
UWorld * UAvaPlayable::GetPlayWorld() const
```

AST · строки 146–146

```
146 Возвращает PlayableGroup ? PlayableGroup->GetPlayWorld() : nullptr
```

<a id="sym-838012"></a>

## UAvaPlayable::HasSequence

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 148 · prototype

```
bool UAvaPlayable::HasSequence(const UAvaSequence * InSequence) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835473)

<a id="sym-838013"></a>

## UAvaPlayable::SetInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 150 · function

```
void UAvaPlayable::SetInstanceId(const FGuid & InInstanceId)
```

Выполняет присваивание InstanceId из InInstanceId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 150–150

```
150 Записывает в InstanceId значение InInstanceId
```

<a id="sym-838014"></a>

## UAvaPlayable::GetInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 151 · function

```
const FGuid & UAvaPlayable::GetInstanceId() const
```

Границы Ctags · строки 151–151

```
151 Возвращает InstanceId
```

<a id="sym-838015"></a>

## UAvaPlayable::SetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 153 · function

```
void UAvaPlayable::SetUserData(const FString & InUserData)
```

Выполняет присваивание UserData из InUserData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 153–153

```
153 Записывает в UserData значение InUserData
```

<a id="sym-838016"></a>

## UAvaPlayable::GetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 154 · function

```
const FString & UAvaPlayable::GetUserData() const
```

Границы Ctags · строки 154–154

```
154 Возвращает UserData
```

<a id="sym-838017"></a>

## UAvaPlayable::GetLatestRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 156 · function

```
TSharedPtr<FAvaPlayableRemoteControlValues> UAvaPlayable::GetLatestRemoteControlValues() const
```

AST · строки 156–159

```
158 Возвращает LatestRemoteControlValues
```

<a id="sym-838018"></a>

## UAvaPlayable::InitPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 168 · prototype

```
bool UAvaPlayable::InitPlayable(const FPlayableCreationInfo & InPlayableInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835474)

Комментарий исходника

```
@brief Performs derived initialization of the playable. Does not load the asset.
@remark Playable Group is setup by the derived classes.
@param InPlayableInfo Necessary information to setup the playable.
@return true if the playable group and derived initialization was successful.
```

<a id="sym-838019"></a>

## UAvaPlayable::OnPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 171 · function

```
void UAvaPlayable::OnPlay()
```

AST · строки 171–171

```
171 Пустое тело функции.
```

<a id="sym-838020"></a>

## UAvaPlayable::OnEndPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 174 · function

```
void UAvaPlayable::OnEndPlay()
```

AST · строки 174–174

```
174 Пустое тело функции.
```

<a id="sym-838021"></a>

## UAvaPlayable::OnRemoteControlValuesApplied

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 177 · function

```
void UAvaPlayable::OnRemoteControlValuesApplied()
```

AST · строки 177–177

```
177 Пустое тело функции.
```

<a id="sym-838022"></a>

## UAvaPlayable::HandleOnSequenceStarted

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 179 · prototype

```
void UAvaPlayable::HandleOnSequenceStarted(UAvaSequencePlayer * InSequencePlayer,UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0836.md#sym-835475)

<a id="sym-838023"></a>

## UAvaPlayable::HandleOnSequencePaused

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 180 · prototype

```
void UAvaPlayable::HandleOnSequencePaused(UAvaSequencePlayer * InSequencePlayer,UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0836.md#sym-835476)

<a id="sym-838024"></a>

## UAvaPlayable::HandleOnSequenceFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 181 · prototype

```
void UAvaPlayable::HandleOnSequenceFinished(UAvaSequencePlayer * InSequencePlayer,UAvaSequence * InSequence)
```

[Разбор связанной реализации](symbols-0836.md#sym-835477)

<a id="sym-838025"></a>

## UAvaPlayable::CreateLocalPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 183 · prototype

```
UAvaPlayable * UAvaPlayable::CreateLocalPlayable(UObject * InOuter,const FPlayableCreationInfo & InPlayableInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835478)

<a id="sym-838026"></a>

## UAvaPlayable::CreateRemoteProxyPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayable.h, строка 184 · prototype

```
UAvaPlayable * UAvaPlayable::CreateRemoteProxyPlayable(UObject * InOuter,const FPlayableCreationInfo & InPlayableInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835479)

<a id="sym-838027"></a>

## UAvaPlayableGroup::MakePlayableGroup

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 66 · prototype

```
UAvaPlayableGroup * UAvaPlayableGroup::MakePlayableGroup(UObject * InOuter,const FPlayableGroupCreationInfo & InPlayableGroupInfo)
```

[Разбор связанной реализации](symbols-0836.md#sym-835484)

<a id="sym-838028"></a>

## UAvaPlayableGroup::RegisterPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 69 · prototype

```
void UAvaPlayableGroup::RegisterPlayable(UAvaPlayable * InPlayable)
```

[Разбор связанной реализации](symbols-0836.md#sym-835485)

Комментарий исходника

```
Register a playable to this group when it is created.
```

<a id="sym-838029"></a>

## UAvaPlayableGroup::UnregisterPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 72 · prototype

```
void UAvaPlayableGroup::UnregisterPlayable(UAvaPlayable * InPlayable)
```

[Разбор связанной реализации](symbols-0836.md#sym-835486)

Комментарий исходника

```
Unregister a playable when it is about to be deleted.
```

<a id="sym-838030"></a>

## UAvaPlayableGroup::HasPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 75 · prototype

```
bool UAvaPlayableGroup::HasPlayables() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835487)

Комментарий исходника

```
Returns true if there are any valid registered playables.
```

<a id="sym-838031"></a>

## UAvaPlayableGroup::HasPlayingPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 78 · prototype

```
bool UAvaPlayableGroup::HasPlayingPlayables() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835488)

Комментарий исходника

```
Returns true if there are any valid registered playables that are currently playing.
```

<a id="sym-838032"></a>

## UAvaPlayableGroup::FindPlayablesBySourceAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 81 · prototype

```
void UAvaPlayableGroup::FindPlayablesBySourceAssetPath(const FSoftObjectPath & InSourceAssetPath,TArray<UAvaPlayable * > & OutFoundPlayables) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835489)

Комментарий исходника

```
Finds all the playables that are instances of the given source asset.
```

<a id="sym-838033"></a>

## UAvaPlayableGroup::RegisterPlayableTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 83 · prototype

```
void UAvaPlayableGroup::RegisterPlayableTransition(UAvaPlayableTransition * InPlayableTransition)
```

[Разбор связанной реализации](symbols-0836.md#sym-835490)

<a id="sym-838034"></a>

## UAvaPlayableGroup::UnregisterPlayableTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 85 · prototype

```
void UAvaPlayableGroup::UnregisterPlayableTransition(UAvaPlayableTransition * InPlayableTransition)
```

[Разбор связанной реализации](symbols-0836.md#sym-835491)

<a id="sym-838035"></a>

## UAvaPlayableGroup::TickTransitions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 88 · prototype

```
void UAvaPlayableGroup::TickTransitions(double InDeltaSeconds)
```

[Разбор связанной реализации](symbols-0836.md#sym-835492)

Комментарий исходника

```
Tick transitions that have been registered. Returns the number of transitions that where ticked.
```

<a id="sym-838036"></a>

## UAvaPlayableGroup::HasTransitions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 90 · prototype

```
bool UAvaPlayableGroup::HasTransitions() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835493)

<a id="sym-838037"></a>

## UAvaPlayableGroup::PushSynchronizedEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 92 · prototype

```
void UAvaPlayableGroup::PushSynchronizedEvent(FString && InEventSignature,TUniqueFunction<void ()> InFunction)
```

[Разбор связанной реализации](symbols-0836.md#sym-835494)

<a id="sym-838038"></a>

## UAvaPlayableGroup::IsSynchronizedEventPushed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 94 · prototype

```
bool UAvaPlayableGroup::IsSynchronizedEventPushed(const FString & InEventSignature) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835495)

<a id="sym-838039"></a>

## UAvaPlayableGroup::ConditionalCreateWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 100 · function

```
bool UAvaPlayableGroup::ConditionalCreateWorld()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 100–100

```
100 Возвращает true
```

<a id="sym-838040"></a>

## UAvaPlayableGroup::ConditionalBeginPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 106 · function

```
bool UAvaPlayableGroup::ConditionalBeginPlay(const FAvaInstancePlaySettings & InWorldPlaySettings)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 106–106

```
106 Возвращает false
```

<a id="sym-838041"></a>

## UAvaPlayableGroup::RequestEndPlayWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 108 · function

```
void UAvaPlayableGroup::RequestEndPlayWorld(bool bInForceImmediate)
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-838042"></a>

## UAvaPlayableGroup::SetLastAppliedCameraPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 111 · prototype

```
void UAvaPlayableGroup::SetLastAppliedCameraPlayable(UAvaPlayable * InPlayable)
```

[Разбор связанной реализации](symbols-0836.md#sym-835496)

Комментарий исходника

```
Keep track of the last playable that applied it's camera in the viewport/controller.
```

<a id="sym-838043"></a>

## UAvaPlayableGroup::IsWorldPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 113 · function

```
bool UAvaPlayableGroup::IsWorldPlaying() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 113–113

```
113 Возвращает true
```

<a id="sym-838044"></a>

## UAvaPlayableGroup::IsRenderTargetReady

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 115 · function

```
bool UAvaPlayableGroup::IsRenderTargetReady() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–115

```
115 Возвращает true
```

<a id="sym-838045"></a>

## UAvaPlayableGroup::GetRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 120 · prototype

```
UTextureRenderTarget2D * UAvaPlayableGroup::GetRenderTarget() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835497)

Комментарий исходника

```
Current logic for the render target: use the game instance's if present, fallback to internal one if not.
```

<a id="sym-838046"></a>

## UAvaPlayableGroup::GetManagedRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 125 · prototype

```
UTextureRenderTarget2D * UAvaPlayableGroup::GetManagedRenderTarget() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835498)

Комментарий исходника

```
Returns the currently managed render target.
```

<a id="sym-838047"></a>

## UAvaPlayableGroup::SetManagedRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 135 · prototype

```
void UAvaPlayableGroup::SetManagedRenderTarget(UTextureRenderTarget2D * InManageRenderTarget)
```

[Разбор связанной реализации](symbols-0836.md#sym-835499)

Комментарий исходника

```
The playback graph determines if this playable group will render in a broadcast channel's
render target or an offscreen one. In the later case, the playable group keeps
track of that render target.

@remark The playable group does not automatically render in the current "managed" render target.
The render target this group will render into is determined by the arguments of ConditionalBeginPlay.
```

<a id="sym-838048"></a>

## UAvaPlayableGroup::GetGameInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 140 · function

```
UGameInstance * UAvaPlayableGroup::GetGameInstance() const
```

AST · строки 140–140

```
140 Возвращает GameInstance
```

<a id="sym-838049"></a>

## UAvaPlayableGroup::GetPlayWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 145 · prototype

```
UWorld * UAvaPlayableGroup::GetPlayWorld() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835500)

Комментарий исходника

```
Returns this group's play world, if it has one.
```

<a id="sym-838050"></a>

## UAvaPlayableGroup::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 150 · prototype

```
FName UAvaPlayableGroup::GetChannelName() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835501)

Комментарий исходника

```
Returns the broadcast channel name this playable group is part of.
```

<a id="sym-838051"></a>

## UAvaPlayableGroup::ConditionalRequestUnloadWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 156 · function

```
bool UAvaPlayableGroup::ConditionalRequestUnloadWorld(bool bForceImmediate)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 156–156

```
156 Возвращает true
```

<a id="sym-838052"></a>

## UAvaPlayableGroup::NotifyLevelStreaming

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 162 · prototype

```
void UAvaPlayableGroup::NotifyLevelStreaming(UAvaPlayable * InPlayable)
```

[Разбор связанной реализации](symbols-0836.md#sym-835502)

Комментарий исходника

```
@brief Notify the playable group that a playable is loading an asset.
@param InPlayable Source of the event.
```

<a id="sym-838053"></a>

## UAvaPlayableGroup::GetPlayableGroupManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 164 · function

```
UAvaPlayableGroupManager * UAvaPlayableGroup::GetPlayableGroupManager() const
```

Возвращает результат ParentPlayableGroupManagerWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает ParentPlayableGroupManagerWeak.Get()
```

<a id="sym-838054"></a>

## UAvaPlayableGroup::RegisterVisibilityConstraint

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 166 · prototype

```
void UAvaPlayableGroup::RegisterVisibilityConstraint(const TWeakInterfacePtr<IAvaPlayableVisibilityConstraint> & InVisibilityConstraint)
```

[Разбор связанной реализации](symbols-0836.md#sym-835504)

<a id="sym-838055"></a>

## UAvaPlayableGroup::UnregisterVisibilityConstraint

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 167 · prototype

```
void UAvaPlayableGroup::UnregisterVisibilityConstraint(const IAvaPlayableVisibilityConstraint * InVisibilityConstraint)
```

[Разбор связанной реализации](symbols-0836.md#sym-835506)

<a id="sym-838056"></a>

## UAvaPlayableGroup::RequestSetVisibility

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 169 · prototype

```
void UAvaPlayableGroup::RequestSetVisibility(UAvaPlayable * InPlayable,bool bInShouldBeVisible)
```

[Разбор связанной реализации](symbols-0836.md#sym-835508)

<a id="sym-838057"></a>

## UAvaPlayableGroup::SetupView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 171 · prototype

```
void UAvaPlayableGroup::SetupView(FSceneViewFamily & InViewFamily,FSceneView & InView)
```

[Разбор связанной реализации](symbols-0836.md#sym-835509)

<a id="sym-838058"></a>

## UAvaPlayableGroup::ForEachPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 173 · prototype

```
void UAvaPlayableGroup::ForEachPlayable(TFunctionRef<bool (UAvaPlayable *)> InFunction)
```

[Разбор связанной реализации](symbols-0836.md#sym-835511)

<a id="sym-838059"></a>

## UAvaPlayableGroup::ForEachPlayableTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 175 · prototype

```
void UAvaPlayableGroup::ForEachPlayableTransition(TFunctionRef<bool (UAvaPlayableTransition *)> InFunction)
```

[Разбор связанной реализации](symbols-0836.md#sym-835512)

<a id="sym-838060"></a>

## UAvaPlayableGroup::FindPlayableGroupForWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 182 · prototype

```
UAvaPlayableGroup * UAvaPlayableGroup::FindPlayableGroupForWorld(const UWorld * InWorld,bool bInFallbackToGlobalSearch=true)
```

[Разбор связанной реализации](symbols-0836.md#sym-835513)

Комментарий исходника

```
Search for the first playable group associated to the given world.
@param InWorld	Play world to search the playable group of.
@param bInFallbackToGlobalSearch If the direct link from world to the playable group is not found, fallback to a global search of the whole system.
```

<a id="sym-838061"></a>

## UAvaPlayableGroup::IsVisibilityConstrained

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 185 · prototype

```
bool UAvaPlayableGroup::IsVisibilityConstrained(const UAvaPlayable * InPlayable) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835510)

<a id="sym-838062"></a>

## UAvaPlayableGroup::OnPlayableStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 187 · prototype

```
void UAvaPlayableGroup::OnPlayableStatusChanged(UAvaPlayable * InPlayable)
```

[Разбор связанной реализации](symbols-0836.md#sym-835514)

<a id="sym-838063"></a>

## UAvaPlayableGroup::ConditionalRegisterWorldDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 189 · prototype

```
void UAvaPlayableGroup::ConditionalRegisterWorldDelegates(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0836.md#sym-835515)

<a id="sym-838064"></a>

## UAvaPlayableGroup::UnregisterWorldDelegates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 190 · prototype

```
void UAvaPlayableGroup::UnregisterWorldDelegates(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0836.md#sym-835519)

<a id="sym-838065"></a>

## UAvaPlayableGroup::DisplayLoadedAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 192 · prototype

```
bool UAvaPlayableGroup::DisplayLoadedAssets(FText & OutText,FLinearColor & OutColor)
```

[Разбор связанной реализации](symbols-0836.md#sym-835520)

<a id="sym-838066"></a>

## UAvaPlayableGroup::DisplayPlayingAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 193 · prototype

```
bool UAvaPlayableGroup::DisplayPlayingAssets(FText & OutText,FLinearColor & OutColor)
```

[Разбор связанной реализации](symbols-0836.md#sym-835521)

<a id="sym-838067"></a>

## UAvaPlayableGroup::DisplayTransitions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 194 · prototype

```
bool UAvaPlayableGroup::DisplayTransitions(FText & OutText,FLinearColor & OutColor)
```

[Разбор связанной реализации](symbols-0836.md#sym-835522)

<a id="sym-838068"></a>

## UAvaPlayableGroup::HidePawnsForView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 196 · prototype

```
void UAvaPlayableGroup::HidePawnsForView(const UWorld * InPlayWorld,FSceneView & InView) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835523)

<a id="sym-838069"></a>

## UAvaPlayableGroup::FVisibilityRequest::Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableGroup.h, строка 247 · prototype

```
void UAvaPlayableGroup::FVisibilityRequest::Execute(const UAvaPlayableGroup * InPlayableGroup) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835503)

<a id="sym-838070"></a>

## UAvaPlayableLibrary::GetPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableLibrary.h, строка 18 · prototype

```
UAvaPlayable * UAvaPlayableLibrary::GetPlayable(const UObject * InWorldContextObject)
```

[Разбор связанной реализации](symbols-0836.md#sym-835583)

Комментарий исходника

```
Returns the playable corresponding to that world object.
```

<a id="sym-838071"></a>

## UAvaPlayableLibrary::GetPlayableTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableLibrary.h, строка 21 · prototype

```
UAvaPlayableTransition * UAvaPlayableLibrary::GetPlayableTransition(const UAvaPlayable * InPlayable)
```

[Разбор связанной реализации](symbols-0836.md#sym-835584)

Комментарий исходника

```
Returns the transition this playable is part of.
```

<a id="sym-838072"></a>

## UAvaPlayableLibrary::UpdatePlayableRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableLibrary.h, строка 30 · prototype

```
bool UAvaPlayableLibrary::UpdatePlayableRemoteControlValues(const UObject * InWorldContextObject)
```

[Разбор связанной реализации](symbols-0836.md#sym-835586)

Комментарий исходника

```
Injects the remote control values from current transition for the current playable.
@remark This does nothing if there is no current transition the current playable is part of or if
	the current level is not managed by a playable.
@return true if the values have been injected, false otherwise.
```

<a id="sym-838073"></a>

## UAvaPlayableLibrary::IsPlayableHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableLibrary.h, строка 38 · prototype

```
bool UAvaPlayableLibrary::IsPlayableHidden(const UObject * InWorldContextObject)
```

[Разбор связанной реализации](symbols-0836.md#sym-835587)

Комментарий исходника

```
Returns the current hidden state of this playable.
@remark This only works if current level is managed by a playable (i.e. in a rundown or playback graph).
@return true if the hidden state is set, false otherwise or if not managed by a playable.
```

<a id="sym-838074"></a>

## UAvaPlayableLibrary::SetPlayableHidden

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableLibrary.h, строка 46 · prototype

```
bool UAvaPlayableLibrary::SetPlayableHidden(const UObject * InWorldContextObject,bool bInShouldBeHidden)
```

[Разбор связанной реализации](symbols-0836.md#sym-835588)

Комментарий исходника

```
Sets the hidden state of all primitives under this playable. Hidden primitives will not be rendered.
@remark This only works if current level is managed by a playable (i.e. in a rundown or playback graph).
@return true if the value was set, false otherwise (if not managed by a playable).
```

<a id="sym-838075"></a>

## UAvaPlayableLibrary::PlayableSyncEventLatent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableLibrary.h, строка 58 · prototype

```
void UAvaPlayableLibrary::PlayableSyncEventLatent(const UObject * InWorldContextObject,FLatentActionInfo InLatentInfo,const FString & InEventSignature,bool & bInSuccess)
```

[Разбор связанной реализации](symbols-0836.md#sym-835594)

Комментарий исходника

```
Push a playable sync event with the given signature on the cluster.
The action will complete when the event has occured on all nodes of the cluster.
The event signature includes the playable id as well. Therefore, the given signature need only be
unique in terms of any sequence of synchronized events for the given playable.

@param InEventSignature Event signature, must be unique in terms of sequence of events for the given playable. 
@param bInSuccess If true upon completion, the event has been synchronized successfully.
```

<a id="sym-838076"></a>

## FAvaPlayableRemoteControlPresetInfo::FAvaPlayableRemoteControlPresetInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlPresetInfo.h, строка 32 · prototype

```
FAvaPlayableRemoteControlPresetInfo::FAvaPlayableRemoteControlPresetInfo()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838077"></a>

## FAvaPlayableRemoteControlPresetInfo::Refresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlPresetInfo.h, строка 38 · prototype

```
void FAvaPlayableRemoteControlPresetInfo::Refresh(const URemoteControlPreset * InRemoteControlPreset)
```

[Разбор связанной реализации](symbols-0836.md#sym-835614)

Комментарий исходника

```
Refreshes from given remote control preset.
@remark will reset bDirty flag.
```

<a id="sym-838078"></a>

## FAvaPlayableRemoteControlPresetInfo::MarkDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlPresetInfo.h, строка 44 · function

```
void FAvaPlayableRemoteControlPresetInfo::MarkDirty()
```

Выполняет присваивание bDirty из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 44–47

```
46 Записывает в bDirty значение true
```

<a id="sym-838079"></a>

## FAvaPlayableRemoteControlPresetInfo::IsDirty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlPresetInfo.h, строка 50 · function

```
bool FAvaPlayableRemoteControlPresetInfo::IsDirty() const
```

AST · строки 50–53

```
52 Возвращает bDirty
```

<a id="sym-838080"></a>

## FAvaPlayableRemoteControlPresetInfo::IsControllerOverlapping

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlPresetInfo.h, строка 60 · function

```
bool FAvaPlayableRemoteControlPresetInfo::IsControllerOverlapping(const FGuid & InControllerId) const
```

Возвращает результат OverlappingControllers.Contains с аргументами InControllerId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает OverlappingControllers.Contains(InControllerId)
```

<a id="sym-838081"></a>

## IAvaPlayableRemoteControlPresetInfoCache::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlPresetInfo.h, строка 92 · prototype

```
IAvaPlayableRemoteControlPresetInfoCache & IAvaPlayableRemoteControlPresetInfoCache::Get()
```

[Разбор связанной реализации](symbols-0836.md#sym-835615)

<a id="sym-838082"></a>

## IAvaPlayableRemoteControlPresetInfoCache::GetRemoteControlPresetInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlPresetInfo.h, строка 98 · prototype

```
TSharedPtr<FAvaPlayableRemoteControlPresetInfo> IAvaPlayableRemoteControlPresetInfoCache::GetRemoteControlPresetInfo(const FSoftObjectPath & InAssetPath,const URemoteControlPreset * InRemoteControlPreset)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838083"></a>

## IAvaPlayableRemoteControlPresetInfoCache::Flush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlPresetInfo.h, строка 103 · prototype

```
void IAvaPlayableRemoteControlPresetInfoCache::Flush(const FSoftObjectPath & InAssetPath)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838084"></a>

## IAvaPlayableRemoteControlPresetInfoCache::Flush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlPresetInfo.h, строка 108 · prototype

```
void IAvaPlayableRemoteControlPresetInfoCache::Flush()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838085"></a>

## IAvaPlayableRemoteControlPresetInfoCache::~IAvaPlayableRemoteControlPresetInfoCache

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlPresetInfo.h, строка 111 · prototype

```
IAvaPlayableRemoteControlPresetInfoCache::~IAvaPlayableRemoteControlPresetInfoCache()
```

Явное объявление · строки 111–111

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838086"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 22 · prototype

```
ENUM_CLASS_FLAGS(EAvaPlayableRemoteControlChanges)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-838087"></a>

## FAvaPlayableRemoteControlValue::FAvaPlayableRemoteControlValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 29 · prototype

```
FAvaPlayableRemoteControlValue::FAvaPlayableRemoteControlValue()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838088"></a>

## FAvaPlayableRemoteControlValue::FAvaPlayableRemoteControlValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 31 · function

```
FAvaPlayableRemoteControlValue::FAvaPlayableRemoteControlValue(const FString & InValue,bool bInIsDefault=false)
```

AST · строки 31–32

```
32 Инициализирует — : Value(InValue), bIsDefault(bInIsDefault)
32 Пустое тело функции.
```

<a id="sym-838089"></a>

## FAvaPlayableRemoteControlValue::SetValueFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 34 · function

```
void FAvaPlayableRemoteControlValue::SetValueFrom(const FAvaPlayableRemoteControlValue & InOther)
```

Выполняет присваивание Value из InOther.Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–37

```
36 Записывает в Value значение InOther.Value
```

<a id="sym-838090"></a>

## FAvaPlayableRemoteControlValue::IsSameValueAs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 40 · function

```
bool FAvaPlayableRemoteControlValue::IsSameValueAs(const FAvaPlayableRemoteControlValue & InOther) const
```

Возвращает результат Value.Equals с аргументами InOther.Value, ESearchCase::CaseSensitive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает Value.Equals(InOther.Value, ESearchCase::CaseSensitive)
```

<a id="sym-838091"></a>

## FAvaPlayableRemoteControlValue::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 45 · prototype

```
bool FAvaPlayableRemoteControlValue::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0836.md#sym-835649)

<a id="sym-838092"></a>

## FAvaPlayableRemoteControlValues::FAvaPlayableRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 79 · prototype

```
FAvaPlayableRemoteControlValues::FAvaPlayableRemoteControlValues()
```

Явное объявление · строки 79–79

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838093"></a>

## FAvaPlayableRemoteControlValues::CopyFrom

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 90 · prototype

```
void FAvaPlayableRemoteControlValues::CopyFrom(const URemoteControlPreset * InRemoteControlPreset,bool bInIsDefault)
```

[Разбор связанной реализации](symbols-0836.md#sym-835650)

Комментарий исходника

```
Copies the values (properties and controllers) from the given RemoteControlPreset.
```

<a id="sym-838094"></a>

## FAvaPlayableRemoteControlValues::HasSameEntityValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 96 · prototype

```
bool FAvaPlayableRemoteControlValues::HasSameEntityValues(const FAvaPlayableRemoteControlValues & InOther) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835651)

Комментарий исходника

```
Compares the remote control EntityValues with another instance
@return true if the other instance has the exact same EntityValues (count and value), false otherwise
```

<a id="sym-838095"></a>

## FAvaPlayableRemoteControlValues::HasSameControllerValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 102 · prototype

```
bool FAvaPlayableRemoteControlValues::HasSameControllerValues(const FAvaPlayableRemoteControlValues & InOther) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835652)

Комментарий исходника

```
Compares the remote control ControllerValues with another instance
@return true if the other instance has the exact same ControllerValues (count and value), false otherwise
```

<a id="sym-838096"></a>

## FAvaPlayableRemoteControlValues::PruneRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 108 · prototype

```
EAvaPlayableRemoteControlChanges FAvaPlayableRemoteControlValues::PruneRemoteControlValues(const FAvaPlayableRemoteControlValues & InReferenceValues)
```

[Разбор связанной реализации](symbols-0836.md#sym-835653)

Комментарий исходника

```
Removes the extra values compared to the given reference values.
@return flags indicating what changed.
```

<a id="sym-838097"></a>

## FAvaPlayableRemoteControlValues::UpdateRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 118 · prototype

```
EAvaPlayableRemoteControlChanges FAvaPlayableRemoteControlValues::UpdateRemoteControlValues(const FAvaPlayableRemoteControlValues & InReferenceValues,bool bInUpdateDefaults)
```

[Разбор связанной реализации](symbols-0836.md#sym-835654)

Комментарий исходника

```
Update the property/controller values (i.e. add missing, remove extras) from the given reference values.
If bInUpdateDefaults is true, the existing values flagged as "default" will be updated, i.e. the reference values will be applied.
Otherwise, the existing values are not modified.
Also, when adding the missing values from reference default values, the default flag is also set in the destination value. 
For a full copy of all properties and controllers, use CopyFrom instead.
@return flags indicating what changed.
```

<a id="sym-838098"></a>

## FAvaPlayableRemoteControlValues::ResetRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 126 · prototype

```
EAvaPlayableRemoteControlChanges FAvaPlayableRemoteControlValues::ResetRemoteControlValues(const FAvaPlayableRemoteControlValues & InReferenceValues,bool bInIsDefaults)
```

[Разбор связанной реализации](symbols-0836.md#sym-835655)

Комментарий исходника

```
Reset the values to the reference.
@param InReferenceValues Values to be reset to.
@param bInIsDefaults If true, consider all values as "default". Otherwise, preserves the "default" status from reference.
@return
```

<a id="sym-838099"></a>

## FAvaPlayableRemoteControlValues::ResetRemoteControlControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 134 · prototype

```
EAvaPlayableRemoteControlChanges FAvaPlayableRemoteControlValues::ResetRemoteControlControllerValue(const FGuid & InId,const FAvaPlayableRemoteControlValue & InReferenceValue,bool bInIsDefaults)
```

[Разбор связанной реализации](symbols-0836.md#sym-835657)

Комментарий исходника

```
Reset the controller value to the reference.
@param InReferenceValue Value to be reset to.
@param bInIsDefaults If true, consider all values as "default". Otherwise, preserves the "default" status from reference.
@return
```

<a id="sym-838100"></a>

## FAvaPlayableRemoteControlValues::ResetRemoteControlEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 143 · prototype

```
EAvaPlayableRemoteControlChanges FAvaPlayableRemoteControlValues::ResetRemoteControlEntityValue(const FGuid & InId,const FAvaPlayableRemoteControlValue & InReferenceValue,bool bInIsDefaults)
```

[Разбор связанной реализации](symbols-0836.md#sym-835656)

Комментарий исходника

```
Reset the entity value to the reference.
@param InReferenceValue Value to be reset to.
@param bInIsDefaults If true, consider all values as "default". Otherwise, preserves the "default" status from reference.
@return
```

<a id="sym-838101"></a>

## FAvaPlayableRemoteControlValues::SetEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 150 · prototype

```
bool FAvaPlayableRemoteControlValues::SetEntityValue(const FGuid & InId,const URemoteControlPreset * InRemoteControlPreset,bool bInIsDefault)
```

[Разбор связанной реализации](symbols-0836.md#sym-835658)

Комментарий исходника

```
Set the entity value from the given preset.
@return true if the value was set.
```

<a id="sym-838102"></a>

## FAvaPlayableRemoteControlValues::HasEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 151 · function

```
bool FAvaPlayableRemoteControlValues::HasEntityValue(const FGuid & InId) const
```

Возвращает результат EntityValues.Contains с аргументами InId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает EntityValues.Contains(InId)
```

<a id="sym-838103"></a>

## FAvaPlayableRemoteControlValues::GetEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 152 · function

```
const FAvaPlayableRemoteControlValue * FAvaPlayableRemoteControlValues::GetEntityValue(const FGuid & InId) const
```

Возвращает результат EntityValues.Find с аргументами InId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает EntityValues.Find(InId)
```

<a id="sym-838104"></a>

## FAvaPlayableRemoteControlValues::SetEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 153 · function

```
void FAvaPlayableRemoteControlValues::SetEntityValue(const FGuid & InId,const FAvaPlayableRemoteControlValue & InValue)
```

Передаёт управление EntityValues.Add с аргументами InId, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 153–153

```
153 Вызывает EntityValues.Add(InId, InValue)
```

<a id="sym-838105"></a>

## FAvaPlayableRemoteControlValues::SetControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 155 · prototype

```
bool FAvaPlayableRemoteControlValues::SetControllerValue(const FGuid & InId,const URemoteControlPreset * InRemoteControlPreset,bool bInIsDefault)
```

[Разбор связанной реализации](symbols-0836.md#sym-835659)

<a id="sym-838106"></a>

## FAvaPlayableRemoteControlValues::HasControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 156 · function

```
bool FAvaPlayableRemoteControlValues::HasControllerValue(const FGuid & InId) const
```

Возвращает результат ControllerValues.Contains с аргументами InId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает ControllerValues.Contains(InId)
```

<a id="sym-838107"></a>

## FAvaPlayableRemoteControlValues::GetControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 157 · function

```
const FAvaPlayableRemoteControlValue * FAvaPlayableRemoteControlValues::GetControllerValue(const FGuid & InId) const
```

Возвращает результат ControllerValues.Find с аргументами InId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает ControllerValues.Find(InId)
```

<a id="sym-838108"></a>

## FAvaPlayableRemoteControlValues::SetControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 158 · function

```
void FAvaPlayableRemoteControlValues::SetControllerValue(const FGuid & InId,const FAvaPlayableRemoteControlValue & InValue)
```

Передаёт управление ControllerValues.Add с аргументами InId, InValue. Сам вызов записан как отдельная инструкция.

AST · строки 158–158

```
158 Вызывает ControllerValues.Add(InId, InValue)
```

<a id="sym-838109"></a>

## FAvaPlayableRemoteControlValues::ApplyEntityValuesToRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 165 · prototype

```
void FAvaPlayableRemoteControlValues::ApplyEntityValuesToRemoteControlPreset(URemoteControlPreset * InRemoteControlPreset,const TSet<FGuid> & InSkipEntities=TSet<FGuid> ()) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835660)

Комментарий исходника

```
Apply the entity values to the given remote control preset.
@param InRemoteControlPreset RemoteControlPreset
@param InSkipEntities set of entities to skip (will not be updated)
```

<a id="sym-838110"></a>

## FAvaPlayableRemoteControlValues::ApplyControllerValuesToRemoteControlPreset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 171 · prototype

```
void FAvaPlayableRemoteControlValues::ApplyControllerValuesToRemoteControlPreset(URemoteControlPreset * InRemoteControlPreset,bool bInForceDisableBehaviors=false) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835661)

Комментарий исходника

```
Apply the controller values to the given remote control preset.
Remark: controller actions are executed by this operation.
```

<a id="sym-838111"></a>

## FAvaPlayableRemoteControlValues::HasIdCollisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 177 · prototype

```
bool FAvaPlayableRemoteControlValues::HasIdCollisions(const FAvaPlayableRemoteControlValues & InOtherValues) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835662)

Комментарий исходника

```
Return true if there are key collisions with the other set of values.
```

<a id="sym-838112"></a>

## FAvaPlayableRemoteControlValues::Merge

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 184 · prototype

```
bool FAvaPlayableRemoteControlValues::Merge(const FAvaPlayableRemoteControlValues & InOtherValues)
```

[Разбор связанной реализации](symbols-0836.md#sym-835663)

Комментарий исходника

```
@brief Merge the other values with current ones, combining the keys.
@param InOtherValues Other values to merge with.
@return true if the merge was clean with no collisions. false indicate there was some key collisions and information is lost.
```

<a id="sym-838113"></a>

## FAvaPlayableRemoteControlValues::HasIdCollisions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 187 · prototype

```
bool FAvaPlayableRemoteControlValues::HasIdCollisions(const TMap<FGuid,FAvaPlayableRemoteControlValue> & InValues,const TMap<FGuid,FAvaPlayableRemoteControlValue> & InOtherValues)
```

[Разбор связанной реализации](symbols-0836.md#sym-835664)

Комментарий исходника

```
Returns true if the given maps have id collisions.
```

<a id="sym-838114"></a>

## FAvaPlayableRemoteControlValues::GetDefaultEmpty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 189 · prototype

```
const FAvaPlayableRemoteControlValues & FAvaPlayableRemoteControlValues::GetDefaultEmpty()
```

[Разбор связанной реализации](symbols-0836.md#sym-835665)

<a id="sym-838115"></a>

## FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 194 · prototype

```
void FAvaPlayableRemoteControlValues::CollectReferencedAssetPaths(const TMap<FGuid,FAvaPlayableRemoteControlValue> & InValues,TSet<FSoftObjectPath> & OutReferencedPaths)
```

[Разбор связанной реализации](symbols-0836.md#sym-835666)

Комментарий исходника

```
Collect the referenced asset paths from the given values.
```

<a id="sym-838116"></a>

## FAvaPlayableRemoteControlValues::ShouldIgnoreController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 201 · prototype

```
bool FAvaPlayableRemoteControlValues::ShouldIgnoreController(const URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0836.md#sym-835667)

Комментарий исходника

```
Utility function to determine if a controller should be ignored by the playable management layer.
@param InController Controller
@return true if the controller should be ignored.
```

<a id="sym-838117"></a>

## FAvaPlayableRemoteControlValues::IsRuntimeEventController

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/AvaPlayableRemoteControlValues.h, строка 207 · prototype

```
bool FAvaPlayableRemoteControlValues::IsRuntimeEventController(const URCVirtualPropertyBase * InController)
```

[Разбор связанной реализации](symbols-0836.md#sym-835668)

Комментарий исходника

```
Utility function to determine if a controller is considered an "event" controller, i.e.
it doesn't carry a value to be used to set or restore state, but rather is runtime event based.
```

<a id="sym-838118"></a>

## IAvaPlayableVisibilityConstraint::IsVisibilityConstrained

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/IAvaPlayableVisibilityConstraint.h, строка 32 · prototype

```
bool IAvaPlayableVisibilityConstraint::IsVisibilityConstrained(const UAvaPlayable * InPlayable) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838119"></a>

## UAvaPlayableTransition::Start

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 33 · prototype

```
bool UAvaPlayableTransition::Start()
```

[Разбор связанной реализации](symbols-0836.md#sym-835920)

<a id="sym-838120"></a>

## UAvaPlayableTransition::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 34 · prototype

```
void UAvaPlayableTransition::Stop()
```

[Разбор связанной реализации](symbols-0836.md#sym-835922)

<a id="sym-838121"></a>

## UAvaPlayableTransition::IsRunning

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 35 · function

```
bool UAvaPlayableTransition::IsRunning() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-838122"></a>

## UAvaPlayableTransition::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 36 · function

```
void UAvaPlayableTransition::Tick(double InDeltaSeconds)
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-838123"></a>

## UAvaPlayableTransition::SetTransitionId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 38 · prototype

```
void UAvaPlayableTransition::SetTransitionId(const FGuid & InTransitionId)
```

[Разбор связанной реализации](symbols-0836.md#sym-835923)

<a id="sym-838124"></a>

## UAvaPlayableTransition::SetTransitionFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 39 · prototype

```
void UAvaPlayableTransition::SetTransitionFlags(EAvaPlayableTransitionFlags InFlags)
```

[Разбор связанной реализации](symbols-0836.md#sym-835924)

<a id="sym-838125"></a>

## UAvaPlayableTransition::SetEnterPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 40 · prototype

```
void UAvaPlayableTransition::SetEnterPlayables(TArray<TWeakObjectPtr<UAvaPlayable>> && InPlayablesWeak)
```

[Разбор связанной реализации](symbols-0836.md#sym-835925)

<a id="sym-838126"></a>

## UAvaPlayableTransition::SetPlayingPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 41 · prototype

```
void UAvaPlayableTransition::SetPlayingPlayables(TArray<TWeakObjectPtr<UAvaPlayable>> && InPlayablesWeak)
```

[Разбор связанной реализации](symbols-0836.md#sym-835926)

<a id="sym-838127"></a>

## UAvaPlayableTransition::SetExitPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 42 · prototype

```
void UAvaPlayableTransition::SetExitPlayables(TArray<TWeakObjectPtr<UAvaPlayable>> && InPlayablesWeak)
```

[Разбор связанной реализации](symbols-0836.md#sym-835927)

<a id="sym-838128"></a>

## UAvaPlayableTransition::IsEnterPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 44 · prototype

```
bool UAvaPlayableTransition::IsEnterPlayable(const UAvaPlayable * InPlayable) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835928)

<a id="sym-838129"></a>

## UAvaPlayableTransition::IsPlayingPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 45 · prototype

```
bool UAvaPlayableTransition::IsPlayingPlayable(const UAvaPlayable * InPlayable) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835929)

<a id="sym-838130"></a>

## UAvaPlayableTransition::IsExitPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 46 · prototype

```
bool UAvaPlayableTransition::IsExitPlayable(const UAvaPlayable * InPlayable) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835930)

<a id="sym-838131"></a>

## UAvaPlayableTransition::SetEnterPlayableValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 48 · prototype

```
void UAvaPlayableTransition::SetEnterPlayableValues(TArray<TSharedPtr<FAvaPlayableRemoteControlValues>> && InPlayableValues)
```

[Разбор связанной реализации](symbols-0836.md#sym-835931)

<a id="sym-838132"></a>

## UAvaPlayableTransition::GetValuesForPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 56 · prototype

```
TSharedPtr<FAvaPlayableRemoteControlValues> UAvaPlayableTransition::GetValuesForPlayable(const UAvaPlayable * InPlayable,bool bInIsEnterPlayable)
```

[Разбор связанной реализации](symbols-0836.md#sym-835932)

Комментарий исходника

```
Finds the stored values for a given playable
@param InPlayable the playable to look for
@param bInIsEnterPlayable whether to look for the Enter Playable Values
@return the remote control values for the playable if found. null otherwise
```

<a id="sym-838133"></a>

## UAvaPlayableTransition::MarkPlayableAsDiscard

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 59 · prototype

```
void UAvaPlayableTransition::MarkPlayableAsDiscard(UAvaPlayable * InPlayable)
```

[Разбор связанной реализации](symbols-0836.md#sym-835933)

Комментарий исходника

```
This is called during the transition evaluation to indicate discarded playables.
```

<a id="sym-838134"></a>

## UAvaPlayableTransition::GetPrettyInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 62 · prototype

```
FString UAvaPlayableTransition::GetPrettyInfo() const
```

[Разбор связанной реализации](symbols-0836.md#sym-835934)

Комментарий исходника

```
Returns information on this transition suitable for logging.
```

<a id="sym-838135"></a>

## UAvaPlayableTransition::GetTransitionFlags

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 64 · function

```
EAvaPlayableTransitionFlags UAvaPlayableTransition::GetTransitionFlags() const
```

AST · строки 64–64

```
64 Возвращает TransitionFlags
```

<a id="sym-838136"></a>

## UAvaPlayableTransition::GetTransitionId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 66 · function

```
const FGuid & UAvaPlayableTransition::GetTransitionId() const
```

Границы Ctags · строки 66–66

```
66 Возвращает TransitionId
```

<a id="sym-838137"></a>

## UAvaPlayableTransition::FindPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 69 · prototype

```
UAvaPlayable * UAvaPlayableTransition::FindPlayable(const FGuid & InstanceId) const
```

[Разбор связанной реализации](symbols-0836.md#sym-835936)

<a id="sym-838138"></a>

## FAvaPlayableTransitionBuilder::FAvaPlayableTransitionBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 93 · prototype

```
FAvaPlayableTransitionBuilder::FAvaPlayableTransitionBuilder()
```

Вхождение вызова · строки 93–93

```
93 В теле другой функции вызывается FAvaPlayableTransitionBuilder(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-838139"></a>

## FAvaPlayableTransitionBuilder::AddEnterPlayableValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 95 · prototype

```
void FAvaPlayableTransitionBuilder::AddEnterPlayableValues(const TSharedPtr<FAvaPlayableRemoteControlValues> & InValues)
```

[Разбор связанной реализации](symbols-0836.md#sym-835939)

<a id="sym-838140"></a>

## FAvaPlayableTransitionBuilder::AddEnterPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 97 · prototype

```
bool FAvaPlayableTransitionBuilder::AddEnterPlayable(UAvaPlayable * InPlayable,bool bInAllowMultipleAdd=false)
```

[Разбор связанной реализации](symbols-0836.md#sym-835940)

<a id="sym-838141"></a>

## FAvaPlayableTransitionBuilder::AddPlayingPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 98 · prototype

```
bool FAvaPlayableTransitionBuilder::AddPlayingPlayable(UAvaPlayable * InPlayable,bool bInAllowMultipleAdd=false)
```

[Разбор связанной реализации](symbols-0836.md#sym-835941)

<a id="sym-838142"></a>

## FAvaPlayableTransitionBuilder::AddExitPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 99 · prototype

```
bool FAvaPlayableTransitionBuilder::AddExitPlayable(UAvaPlayable * InPlayable,bool bInAllowMultipleAdd=false)
```

[Разбор связанной реализации](symbols-0836.md#sym-835942)

<a id="sym-838143"></a>

## FAvaPlayableTransitionBuilder::AddPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 101 · function

```
bool FAvaPlayableTransitionBuilder::AddPlayable(UAvaPlayable * InPlayable,EAvaPlayableTransitionEntryRole InPlayableRole,bool bInAllowMultipleAdd=false)
```

AST · строки 101–113

```
103 Выбор ветви — switch (InPlayableRole)
105   Ветка EAvaPlayableTransitionEntryRole::Enter
106     Возвращает AddEnterPlayable(InPlayable, bInAllowMultipleAdd)
107   Ветка EAvaPlayableTransitionEntryRole::Playing
108     Возвращает AddPlayingPlayable(InPlayable, bInAllowMultipleAdd)
109   Ветка EAvaPlayableTransitionEntryRole::Exit
110     Возвращает AddExitPlayable(InPlayable, bInAllowMultipleAdd)
112 Возвращает false
```

<a id="sym-838144"></a>

## FAvaPlayableTransitionBuilder::MakeTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playable/Transition/AvaPlayableTransition.h, строка 115 · prototype

```
UAvaPlayableTransition * FAvaPlayableTransitionBuilder::MakeTransition(UObject * InOuter,const FGuid & InTransitionId=FGuid ())
```

[Разбор связанной реализации](symbols-0836.md#sym-835943)

<a id="sym-838145"></a>

## UE::AvaPlaybackClient::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackClientDelegates.h, строка 73 · prototype

```
UE::AvaPlaybackClient::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnConnectionEvent,IAvaPlaybackClient &,const FConnectionEventArgs &)
```

Явное объявление · строки 73–73

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnConnectionEvent,IAvaPlaybackClient &,const FConnectionEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-838146"></a>

## UE::AvaPlaybackClient::Delegates::GetOnConnectionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackClientDelegates.h, строка 74 · prototype

```
FOnConnectionEvent & UE::AvaPlaybackClient::Delegates::GetOnConnectionEvent()
```

[Разбор связанной реализации](symbols-0837.md#sym-836187)

<a id="sym-838147"></a>

## UE::AvaPlaybackClient::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackClientDelegates.h, строка 79 · prototype

```
UE::AvaPlaybackClient::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPlaybackStatusChanged,IAvaPlaybackClient &,const FPlaybackStatusChangedArgs &)
```

Явное объявление · строки 79–79

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlaybackStatusChanged,IAvaPlaybackClient &,const FPlaybackStatusChangedArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-838148"></a>

## UE::AvaPlaybackClient::Delegates::GetOnPlaybackStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackClientDelegates.h, строка 80 · prototype

```
FOnPlaybackStatusChanged & UE::AvaPlaybackClient::Delegates::GetOnPlaybackStatusChanged()
```

[Разбор связанной реализации](symbols-0837.md#sym-836188)

<a id="sym-838149"></a>

## UE::AvaPlaybackClient::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackClientDelegates.h, строка 85 · prototype

```
UE::AvaPlaybackClient::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPlaybackAssetStatusChanged,IAvaPlaybackClient &,const FPlaybackAssetStatusChangedArgs &)
```

Явное объявление · строки 85–85

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlaybackAssetStatusChanged,IAvaPlaybackClient &,const FPlaybackAssetStatusChangedArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-838150"></a>

## UE::AvaPlaybackClient::Delegates::GetOnPlaybackAssetStatusChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackClientDelegates.h, строка 86 · prototype

```
FOnPlaybackAssetStatusChanged & UE::AvaPlaybackClient::Delegates::GetOnPlaybackAssetStatusChanged()
```

[Разбор связанной реализации](symbols-0837.md#sym-836189)

<a id="sym-838151"></a>

## UE::AvaPlaybackClient::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackClientDelegates.h, строка 91 · prototype

```
UE::AvaPlaybackClient::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPlaybackSequenceEvent,IAvaPlaybackClient &,const FPlaybackSequenceEventArgs &)
```

Явное объявление · строки 91–91

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlaybackSequenceEvent,IAvaPlaybackClient &,const FPlaybackSequenceEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-838152"></a>

## UE::AvaPlaybackClient::Delegates::GetOnPlaybackSequenceEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackClientDelegates.h, строка 92 · prototype

```
FOnPlaybackSequenceEvent & UE::AvaPlaybackClient::Delegates::GetOnPlaybackSequenceEvent()
```

[Разбор связанной реализации](symbols-0837.md#sym-836190)

<a id="sym-838153"></a>

## UE::AvaPlaybackClient::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackClientDelegates.h, строка 97 · prototype

```
UE::AvaPlaybackClient::Delegates::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPlaybackTransitionEvent,IAvaPlaybackClient &,const FPlaybackTransitionEventArgs &)
```

Явное объявление · строки 97–97

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlaybackTransitionEvent,IAvaPlaybackClient &,const FPlaybackTransitionEventArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-838154"></a>

## UE::AvaPlaybackClient::Delegates::GetOnPlaybackTransitionEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackClientDelegates.h, строка 98 · prototype

```
FOnPlaybackTransitionEvent & UE::AvaPlaybackClient::Delegates::GetOnPlaybackTransitionEvent()
```

[Разбор связанной реализации](symbols-0837.md#sym-836191)

<a id="sym-838155"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaPlayback,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-838156"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 51 · prototype

```
ENUM_CLASS_FLAGS(EAvaPlaybackStopOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-838157"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 69 · prototype

```
ENUM_CLASS_FLAGS(EAvaPlaybackUnloadOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-838158"></a>

## FAvaPlaybackPlayableGroup::FindPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 86 · function

```
UAvaPlayable * FAvaPlaybackPlayableGroup::FindPlayable(const FSoftObjectPath & InSourceAssetPath) const
```

AST · строки 86–90

```
88 Объявляет — const TObjectPtr<UAvaPlayable>* Playable = Playables.Find(InSourceAssetPath);
89 Возвращает Playable ? *Playable : nullptr
```

<a id="sym-838159"></a>

## FAvaPlaybackPlayableGroup::HasPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 92 · function

```
bool FAvaPlaybackPlayableGroup::HasPlayable(const UAvaPlayable * InPlayable) const
```

AST · строки 92–102

```
94 Перебор — for (const TPair<FSoftObjectPath, TObjectPtr<UAvaPlayable>>& Playable : Playables)
96   Если (Playable.Value == InPlayable)
98     Возвращает true
101 Возвращает false
```

<a id="sym-838160"></a>

## FAvaPlaybackPlayableGroup::GetFirstPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 104 · function

```
UAvaPlayable * FAvaPlaybackPlayableGroup::GetFirstPlayable() const
```

AST · строки 104–114

```
106 Перебор — for (const TPair<FSoftObjectPath, TObjectPtr<UAvaPlayable>>& Playable : Playables)
108   Если (Playable.Value)
110     Возвращает Playable.Value
113 Возвращает nullptr
```

<a id="sym-838161"></a>

## FAvaPlaybackPlayableGroup::GetAllPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 116 · function

```
void FAvaPlaybackPlayableGroup::GetAllPlayables(TArray<UAvaPlayable * > & OutPlayables) const
```

AST · строки 116–125

```
118 Перебор — for (const TPair<FSoftObjectPath, TObjectPtr<UAvaPlayable>>& Playable : Playables)
120   Если (Playable.Value)
122     Вызывает OutPlayables.Add(Playable.Value)
```

<a id="sym-838162"></a>

## FAvaPlaybackPlayableGroup::ForEachPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 127 · function

```
void FAvaPlaybackPlayableGroup::ForEachPlayable(TFunctionRef<void (const UAvaPlayable *)> InFunction) const
```

AST · строки 127–136

```
129 Перебор — for (const TPair<FSoftObjectPath, TObjectPtr<UAvaPlayable>>& Playable : Playables)
131   Если (Playable.Value)
133     Вызывает InFunction(Playable.Value)
```

<a id="sym-838163"></a>

## UAvaPlaybackGraph::Play

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 154 · prototype

```
void UAvaPlaybackGraph::Play()
```

[Разбор связанной реализации](symbols-0837.md#sym-836222)

<a id="sym-838164"></a>

## UAvaPlaybackGraph::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 157 · prototype

```
void UAvaPlaybackGraph::Stop(EAvaPlaybackStopOptions InStopOptions)
```

[Разбор связанной реализации](symbols-0837.md#sym-836225)

<a id="sym-838165"></a>

## UAvaPlaybackGraph::LoadInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 160 · prototype

```
void UAvaPlaybackGraph::LoadInstances()
```

[Разбор связанной реализации](symbols-0837.md#sym-836223)

<a id="sym-838166"></a>

## UAvaPlaybackGraph::UnloadInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 164 · prototype

```
void UAvaPlaybackGraph::UnloadInstances(EAvaPlaybackUnloadOptions InUnloadOptions)
```

[Разбор связанной реализации](symbols-0837.md#sym-836224)

Комментарий исходника

```
Unload all game instance's worlds from this playback.
```

<a id="sym-838167"></a>

## UAvaPlaybackGraph::IsPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 167 · function

```
bool UAvaPlaybackGraph::IsPlaying() const
```

AST · строки 167–167

```
167 Возвращает bIsPlaying
```

<a id="sym-838168"></a>

## UAvaPlaybackGraph::SetPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 172 · prototype

```
void UAvaPlaybackGraph::SetPlaybackManager(const TSharedPtr<FAvaPlaybackManager> & InPlaybackManager)
```

[Разбор связанной реализации](symbols-0837.md#sym-836226)

Комментарий исходника

```
Sets the parent playback manager that will handle ticking.
```

<a id="sym-838169"></a>

## UAvaPlaybackGraph::IsManaged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 174 · function

```
bool UAvaPlaybackGraph::IsManaged() const
```

Возвращает результат PlaybackManagerWeak.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–174

```
174 Возвращает PlaybackManagerWeak.IsValid()
```

<a id="sym-838170"></a>

## UAvaPlaybackGraph::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 176 · prototype

```
UAvaPlaybackGraph::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPlaybackStateChanged,bool)
```

Явное объявление · строки 176–176

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlaybackStateChanged,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-838171"></a>

## UAvaPlaybackGraph::GetFirstPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 180 · prototype

```
UAvaPlayable * UAvaPlaybackGraph::GetFirstPlayable() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836227)

Комментарий исходника

```
Quick access to the first playable in the playback graph.
```

<a id="sym-838172"></a>

## UAvaPlaybackGraph::GetAllPlayables

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 182 · prototype

```
void UAvaPlaybackGraph::GetAllPlayables(TArray<UAvaPlayable * > & OutPlayables) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836228)

<a id="sym-838173"></a>

## UAvaPlaybackGraph::ForEachPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 184 · prototype

```
void UAvaPlaybackGraph::ForEachPlayable(TFunctionRef<void (const UAvaPlayable *)> InFunction) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836229)

<a id="sym-838174"></a>

## UAvaPlaybackGraph::HasPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 187 · prototype

```
bool UAvaPlaybackGraph::HasPlayable(const UAvaPlayable * InPlayable) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836230)

Комментарий исходника

```
Returns true if the given playable is part of this playback graph.
```

<a id="sym-838175"></a>

## UAvaPlaybackGraph::FindPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 189 · prototype

```
UAvaPlayable * UAvaPlaybackGraph::FindPlayable(const FSoftObjectPath & InSourceAssetPath,const FName & InChannelName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836231)

<a id="sym-838176"></a>

## UAvaPlaybackGraph::FindOrLoadPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 190 · prototype

```
UAvaPlayable * UAvaPlaybackGraph::FindOrLoadPlayable(const FAvaSoftAssetPtr & InSourceAsset,const FName & InChannelName,const FString & InLoadOptions=FString ())
```

[Разбор связанной реализации](symbols-0837.md#sym-836232)

<a id="sym-838177"></a>

## UAvaPlaybackGraph::RemovePlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 191 · prototype

```
void UAvaPlaybackGraph::RemovePlayable(const FSoftObjectPath & InSourceAssetPath,const FName & InChannelName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836233)

<a id="sym-838178"></a>

## UAvaPlaybackGraph::UnloadAndRemovePlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 192 · prototype

```
bool UAvaPlaybackGraph::UnloadAndRemovePlayable(UAvaPlayable * InPlayable,const FSoftObjectPath & InSourceAssetPath,const FName & InChannelName,bool bInForceImmediate)
```

[Разбор связанной реализации](symbols-0837.md#sym-836234)

<a id="sym-838179"></a>

## UAvaPlaybackGraph::UnloadAndRemovePlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 193 · prototype

```
bool UAvaPlaybackGraph::UnloadAndRemovePlayable(const FSoftObjectPath & InSourceAssetPath,const FName & InChannelName,bool bInForceImmediate)
```

[Разбор связанной реализации](symbols-0837.md#sym-836235)

<a id="sym-838180"></a>

## UAvaPlaybackGraph::GetActiveGameInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 195 · prototype

```
TArray<UAvaGameInstance * > UAvaPlaybackGraph::GetActiveGameInstances() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836236)

<a id="sym-838181"></a>

## UAvaPlaybackGraph::HasPlayerNodeForSourceAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 201 · prototype

```
bool UAvaPlaybackGraph::HasPlayerNodeForSourceAsset(const FSoftObjectPath & InSourceAssetPath) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836237)

Комментарий исходника

```
Determines if the graph contains a node with the given source Motion Design Asset.
This works even if the Motion Design asset running.
```

<a id="sym-838182"></a>

## UAvaPlaybackGraph::SetPlayableGroupManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 203 · prototype

```
void UAvaPlaybackGraph::SetPlayableGroupManager(UAvaPlayableGroupManager * InPlayableGroupManager)
```

[Разбор связанной реализации](symbols-0837.md#sym-836238)

<a id="sym-838183"></a>

## UAvaPlaybackGraph::GetPlayableGroupManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 205 · function

```
UAvaPlayableGroupManager * UAvaPlaybackGraph::GetPlayableGroupManager() const
```

AST · строки 205–208

```
207 Возвращает PlayableGroupManager ? PlayableGroupManager.Get() : GetGlobalPlayableGroupManager()
```

<a id="sym-838184"></a>

## UAvaPlaybackGraph::GetGlobalPlayableGroupManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 210 · prototype

```
UAvaPlayableGroupManager * UAvaPlaybackGraph::GetGlobalPlayableGroupManager()
```

[Разбор связанной реализации](symbols-0837.md#sym-836239)

<a id="sym-838185"></a>

## UAvaPlaybackGraph::ResolveChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 213 · function

```
FName UAvaPlaybackGraph::ResolveChannelName(const FName InPlaybackChannelName) const
```

AST · строки 213–218

```
217 Возвращает IsPreviewOnly() ? GetPreviewChannelName() : InPlaybackChannelName
```

<a id="sym-838186"></a>

## UAvaPlaybackGraph::IsDryRunningGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 221 · function

```
bool UAvaPlaybackGraph::IsDryRunningGraph() const
```

AST · строки 221–221

```
221 Возвращает bIsDryRunningGraph
```

<a id="sym-838187"></a>

## UAvaPlaybackGraph::DryRunGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 222 · prototype

```
void UAvaPlaybackGraph::DryRunGraph(bool bDeferredExecution=false)
```

[Разбор связанной реализации](symbols-0837.md#sym-836240)

<a id="sym-838188"></a>

## UAvaPlaybackGraph::SetPreviewChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 231 · function

```
void UAvaPlaybackGraph::SetPreviewChannelName(const FName & InPreviewChannelName)
```

Выполняет присваивание PreviewChannelName из InPreviewChannelName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 231–231

```
231 Записывает в PreviewChannelName значение InPreviewChannelName
```

<a id="sym-838189"></a>

## UAvaPlaybackGraph::GetPreviewChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 233 · function

```
FName UAvaPlaybackGraph::GetPreviewChannelName() const
```

AST · строки 233–233

```
233 Возвращает PreviewChannelName
```

<a id="sym-838190"></a>

## UAvaPlaybackGraph::IsPreviewOnly

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 238 · function

```
bool UAvaPlaybackGraph::IsPreviewOnly() const
```

AST · строки 238–238

```
238 Возвращает !PreviewChannelName.IsNone()
```

<a id="sym-838191"></a>

## UAvaPlaybackGraph::GetChannelNamesForIndices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 244 · prototype

```
TArray<FName> UAvaPlaybackGraph::GetChannelNamesForIndices(const TArray<int32> & InChannelIndices) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836242)

Комментарий исходника

```
Helper function to implement some of the event nodes logic.
It will return the list of channel names that correspond this the indices.
```

<a id="sym-838192"></a>

## UAvaPlaybackGraph::DryRunGraphInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 247 · prototype

```
void UAvaPlaybackGraph::DryRunGraphInternal()
```

[Разбор связанной реализации](symbols-0837.md#sym-836243)

<a id="sym-838193"></a>

## UAvaPlaybackGraph::RegisterTickDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 248 · prototype

```
void UAvaPlaybackGraph::RegisterTickDelegate()
```

[Разбор связанной реализации](symbols-0837.md#sym-836245)

<a id="sym-838194"></a>

## UAvaPlaybackGraph::UnregisterTickDelegate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 249 · prototype

```
void UAvaPlaybackGraph::UnregisterTickDelegate()
```

[Разбор связанной реализации](symbols-0837.md#sym-836246)

<a id="sym-838195"></a>

## UAvaPlaybackGraph::OnEndFrameTick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 250 · prototype

```
void UAvaPlaybackGraph::OnEndFrameTick()
```

[Разбор связанной реализации](symbols-0837.md#sym-836247)

<a id="sym-838196"></a>

## UAvaPlaybackGraph::ConditionalResolvePlaybackSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 251 · prototype

```
void UAvaPlaybackGraph::ConditionalResolvePlaybackSettings()
```

[Разбор связанной реализации](symbols-0837.md#sym-836248)

<a id="sym-838197"></a>

## UAvaPlaybackGraph::SetRootNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 254 · prototype

```
void UAvaPlaybackGraph::SetRootNode(UAvaPlaybackNodeRoot * InRoot)
```

[Разбор связанной реализации](symbols-0837.md#sym-836249)

<a id="sym-838198"></a>

## UAvaPlaybackGraph::AddPlayerNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 255 · prototype

```
void UAvaPlaybackGraph::AddPlayerNode(UAvaPlaybackNodePlayer * InPlayer)
```

[Разбор связанной реализации](symbols-0837.md#sym-836250)

<a id="sym-838199"></a>

## UAvaPlaybackGraph::GetRootNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 257 · prototype

```
UAvaPlaybackNodeRoot * UAvaPlaybackGraph::GetRootNode() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836251)

<a id="sym-838200"></a>

## UAvaPlaybackGraph::AddPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 259 · prototype

```
void UAvaPlaybackGraph::AddPlaybackNode(UAvaPlaybackNode * Node)
```

[Разбор связанной реализации](symbols-0837.md#sym-836252)

<a id="sym-838201"></a>

## UAvaPlaybackGraph::RemovePlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 260 · prototype

```
void UAvaPlaybackGraph::RemovePlaybackNode(UAvaPlaybackNode * Node)
```

[Разбор связанной реализации](symbols-0837.md#sym-836253)

<a id="sym-838202"></a>

## UAvaPlaybackGraph::StopPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 265 · prototype

```
void UAvaPlaybackGraph::StopPlayable(const FSoftObjectPath & InSourceAssetPath,const FName & InChannelName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836254)

Комментарий исходника

```
Stops the playable corresponding to the given asset in the given channel.
```

<a id="sym-838203"></a>

## UAvaPlaybackGraph::LoadAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 270 · prototype

```
void UAvaPlaybackGraph::LoadAsset(const FAvaSoftAssetPtr & InSourceAsset,const FName & InChannelName,const FString & InLoadOptions)
```

[Разбор связанной реализации](symbols-0837.md#sym-836255)

Комментарий исходника

```
Start streaming the asset in a game instance.
```

<a id="sym-838204"></a>

## UAvaPlaybackGraph::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 272 · prototype

```
void UAvaPlaybackGraph::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0837.md#sym-836256)

<a id="sym-838205"></a>

## UAvaPlaybackGraph::PushAnimationCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 274 · prototype

```
void UAvaPlaybackGraph::PushAnimationCommand(const FSoftObjectPath & InSourceAssetPath,const FString & InChannelName,EAvaPlaybackAnimAction InAnimAction,const FAvaPlaybackAnimPlaySettings & InAnimSettings)
```

[Разбор связанной реализации](symbols-0837.md#sym-836258)

<a id="sym-838206"></a>

## UAvaPlaybackGraph::PushRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 275 · prototype

```
void UAvaPlaybackGraph::PushRemoteControlValues(const FSoftObjectPath & InSourceAssetPath,const FString & InChannelName,const TSharedRef<FAvaPlayableRemoteControlValues> & InRemoteControlValues,EAvaPlayableRCUpdateFlags InFlags=EAvaPlayableRCUpdateFlags::None)
```

[Разбор связанной реализации](symbols-0837.md#sym-836259)

<a id="sym-838207"></a>

## UAvaPlaybackGraph::SetupPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 277 · prototype

```
void UAvaPlaybackGraph::SetupPlaybackNode(UAvaPlaybackNode * InPlaybackNode,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0837.md#sym-836260)

<a id="sym-838208"></a>

## UAvaPlaybackGraph::GetPlaybackNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 280 · prototype

```
const TArray<TObjectPtr<UAvaPlaybackNode>> & UAvaPlaybackGraph::GetPlaybackNodes() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836261)

<a id="sym-838209"></a>

## UAvaPlaybackGraph::CreateGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 283 · prototype

```
void UAvaPlaybackGraph::CreateGraph()
```

[Разбор связанной реализации](symbols-0837.md#sym-836262)

Комментарий исходника

```
Create the basic sound graph
```

<a id="sym-838210"></a>

## UAvaPlaybackGraph::ClearGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 286 · prototype

```
void UAvaPlaybackGraph::ClearGraph()
```

[Разбор связанной реализации](symbols-0837.md#sym-836263)

Комментарий исходника

```
Clears all nodes from the graph
```

<a id="sym-838211"></a>

## UAvaPlaybackGraph::RefreshPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 288 · prototype

```
void UAvaPlaybackGraph::RefreshPlaybackNode(UAvaPlaybackNode * InPlaybackNode)
```

[Разбор связанной реализации](symbols-0837.md#sym-836264)

<a id="sym-838212"></a>

## UAvaPlaybackGraph::CompilePlaybackNodesFromGraphNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 290 · prototype

```
void UAvaPlaybackGraph::CompilePlaybackNodesFromGraphNodes()
```

[Разбор связанной реализации](symbols-0837.md#sym-836265)

<a id="sym-838213"></a>

## UAvaPlaybackGraph::GetGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 293 · prototype

```
UEdGraph * UAvaPlaybackGraph::GetGraph()
```

[Разбор связанной реализации](symbols-0837.md#sym-836266)

Комментарий исходника

```
Get the Playback EdGraph
```

<a id="sym-838214"></a>

## UAvaPlaybackGraph::ResetGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 296 · prototype

```
void UAvaPlaybackGraph::ResetGraph()
```

[Разбор связанной реализации](symbols-0837.md#sym-836267)

Комментарий исходника

```
Resets all graph data and nodes
```

<a id="sym-838215"></a>

## UAvaPlaybackGraph::SetGraphEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 298 · prototype

```
void UAvaPlaybackGraph::SetGraphEditor(TSharedPtr<IAvaPlaybackGraphEditor> InGraphEditor)
```

[Разбор связанной реализации](symbols-0837.md#sym-836268)

<a id="sym-838216"></a>

## UAvaPlaybackGraph::GetGraphEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 300 · prototype

```
TSharedPtr<IAvaPlaybackGraphEditor> UAvaPlaybackGraph::GetGraphEditor() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836269)

<a id="sym-838217"></a>

## UAvaPlaybackGraph::ConstructPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 304 · function

```
InPlaybackNodeType * UAvaPlaybackGraph::ConstructPlaybackNode(TSubclassOf<InPlaybackNodeType> NodeClass=nullptr,bool bSelectNewNode=true)
```

AST · строки 304–332

```
307 Если (!NodeClass)
309   Записывает в NodeClass значение InPlaybackNodeType::StaticClass()
312 Если (!NodeClass->IsChildOf(UAvaPlaybackNodeRoot::StaticClass()) || !IsValid(RootNode))
315   Объявляет — InPlaybackNodeType* const PlaybackNode = NewObject<InPlaybackNodeType>(this , NodeClass , NAME_None , RF_Transactional);
320   Ветка препроцессора — #if WITH_EDITOR
321     Вызывает PlaybackNodes.Add(PlaybackNode)
324   Вызывает PlaybackNode->PostAllocateNode()
325   Вызывает SetupPlaybackNode(PlaybackNode, bSelectNewNode)
327   Возвращает PlaybackNode
330 Вызывает checkf(0, TEXT("Root Node has already been created!"))
331 Возвращает nullptr
```

<a id="sym-838218"></a>

## UAvaPlaybackGraph::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 335 · prototype

```
UAvaPlaybackGraph::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPlayableCreated,UAvaPlaybackGraph *,UAvaPlayable *)
```

Явное объявление · строки 335–335

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlayableCreated,UAvaPlaybackGraph *,UAvaPlayable *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-838219"></a>

## UAvaPlaybackGraph::ExecutePendingAnimationCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 339 · prototype

```
void UAvaPlaybackGraph::ExecutePendingAnimationCommands()
```

[Разбор связанной реализации](symbols-0837.md#sym-836270)

<a id="sym-838220"></a>

## UAvaPlaybackGraph::ExecutePendingRemoteControlCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 340 · prototype

```
void UAvaPlaybackGraph::ExecutePendingRemoteControlCommands()
```

[Разбор связанной реализации](symbols-0837.md#sym-836271)

<a id="sym-838221"></a>

## UAvaPlaybackGraph::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 342 · prototype

```
void UAvaPlaybackGraph::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

[Разбор связанной реализации](symbols-0837.md#sym-836272)

<a id="sym-838222"></a>

## UAvaPlaybackGraph::OnChannelBroadcastStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 343 · prototype

```
void UAvaPlaybackGraph::OnChannelBroadcastStateChanged(const FAvaBroadcastOutputChannel & InChannel)
```

[Разбор связанной реализации](symbols-0837.md#sym-836274)

<a id="sym-838223"></a>

## UAvaPlaybackGraph::SetIsPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 345 · prototype

```
void UAvaPlaybackGraph::SetIsPlaying(bool bInIsPlaying)
```

[Разбор связанной реализации](symbols-0837.md#sym-836275)

<a id="sym-838224"></a>

## UAvaPlaybackGraph::CanRefreshPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 347 · prototype

```
bool UAvaPlaybackGraph::CanRefreshPlayback(const FAvaSoftAssetPtr & InSourceAsset,const FAvaBroadcastOutputChannel & InChannel) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836276)

<a id="sym-838225"></a>

## UAvaPlaybackGraph::RefreshPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 349 · prototype

```
bool UAvaPlaybackGraph::RefreshPlayback(const FAvaSoftAssetPtr & InSourceAsset,const FString & InLoadOptions,FAvaBroadcastOutputChannel & InChannel,const FName & InChannelName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836277)

<a id="sym-838226"></a>

## UAvaPlaybackGraph::CanRefreshPreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 351 · prototype

```
bool UAvaPlaybackGraph::CanRefreshPreview(const FAvaSoftAssetPtr & InSourceAsset) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836278)

<a id="sym-838227"></a>

## UAvaPlaybackGraph::RefreshPreview

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 353 · prototype

```
bool UAvaPlaybackGraph::RefreshPreview(const FAvaSoftAssetPtr & InSourceAsset,const FString & InLoadOptions,FAvaBroadcastOutputChannel & InChannel,const FName & InChannelName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836279)

<a id="sym-838228"></a>

## UAvaPlaybackGraph::UpdatePlaybackRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 355 · prototype

```
UTextureRenderTarget2D * UAvaPlaybackGraph::UpdatePlaybackRenderTarget(const UAvaPlayable * InPlayable,const FAvaBroadcastOutputChannel & InChannel)
```

[Разбор связанной реализации](symbols-0837.md#sym-836280)

<a id="sym-838229"></a>

## UAvaPlaybackGraph::FPlaybackCommand::HasTimedOut

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 430 · function

```
bool UAvaPlaybackGraph::FPlaybackCommand::HasTimedOut(const FDateTime & InNow) const
```

Результат определяет оператор > для левого операнда InNow и правого операнда Timeout.

AST · строки 430–433

```
432 Возвращает InNow > Timeout
```

<a id="sym-838230"></a>

## FAvaPlaybackGraphBuilder::FAvaPlaybackGraphBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 456 · prototype

```
FAvaPlaybackGraphBuilder::FAvaPlaybackGraphBuilder(UAvaPlayableGroupManager * InPlayableGroupManager)
```

[Разбор связанной реализации](symbols-0837.md#sym-836281)

<a id="sym-838231"></a>

## FAvaPlaybackGraphBuilder::~FAvaPlaybackGraphBuilder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 457 · prototype

```
FAvaPlaybackGraphBuilder::~FAvaPlaybackGraphBuilder()
```

[Разбор связанной реализации](symbols-0837.md#sym-836282)

<a id="sym-838232"></a>

## FAvaPlaybackGraphBuilder::ConnectToRoot

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 464 · prototype

```
bool FAvaPlaybackGraphBuilder::ConnectToRoot(const FString & InChannelName,UAvaPlaybackNode * InNodeToConnect)
```

[Разбор связанной реализации](symbols-0837.md#sym-836283)

Комментарий исходника

```
@brief Connect the given node to the root node's pin corresponding to the given channel name.
@param InChannelName Channel name to connect to.
@param InNodeToConnect Node (already constructed) to connect.
```

<a id="sym-838233"></a>

## FAvaPlaybackGraphBuilder::GetPinIndexForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 466 · prototype

```
int32 FAvaPlaybackGraphBuilder::GetPinIndexForChannel(const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836284)

<a id="sym-838234"></a>

## FAvaPlaybackGraphBuilder::FinishBuilding

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 468 · prototype

```
UAvaPlaybackGraph * FAvaPlaybackGraphBuilder::FinishBuilding()
```

[Разбор связанной реализации](symbols-0837.md#sym-836285)

<a id="sym-838235"></a>

## FAvaPlaybackGraphBuilder::ConstructPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackGraph.h, строка 472 · function

```
InPlaybackNodeType * FAvaPlaybackGraphBuilder::ConstructPlaybackNode(TSubclassOf<InPlaybackNodeType> InNodeClass=nullptr,bool bInSelectNewNode=true)
```

AST · строки 472–481

```
474 Если (Playback)
476   Записывает в bFinished значение false
477   Возвращает Playback->ConstructPlaybackNode<InPlaybackNodeType>(InNodeClass, bInSelectNewNode)
479 Вызывает checkf(0, TEXT("Playback object is not created."))
480 Возвращает nullptr
```

<a id="sym-838236"></a>

## FAvaPlaybackInstance::FAvaPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 21 · prototype

```
FAvaPlaybackInstance::FAvaPlaybackInstance()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838237"></a>

## FAvaPlaybackInstance::FAvaPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 22 · prototype

```
FAvaPlaybackInstance::FAvaPlaybackInstance(const FGuid & InInstanceId,const FSoftObjectPath & InSourcePath,const FString & InChannelName,UAvaPlaybackGraph * InPlayback)
```

[Разбор связанной реализации](symbols-0837.md#sym-836331)

<a id="sym-838238"></a>

## FAvaPlaybackInstance::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 26 · prototype

```
void FAvaPlaybackInstance::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0837.md#sym-836333)

Комментарий исходника

```
~ Begin FGCObject
```

<a id="sym-838239"></a>

## FAvaPlaybackInstance::GetReferencerName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 27 · prototype

```
FString FAvaPlaybackInstance::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836334)

<a id="sym-838240"></a>

## FAvaPlaybackInstance::SetInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 34 · prototype

```
void FAvaPlaybackInstance::SetInstanceId(const FGuid & InInstanceId)
```

[Разбор связанной реализации](symbols-0837.md#sym-836335)

Комментарий исходника

```
This is used by the server to track the client's id.
It can also be used when reconciling the client state from the server.
```

<a id="sym-838241"></a>

## FAvaPlaybackInstance::SetInstanceUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 40 · prototype

```
void FAvaPlaybackInstance::SetInstanceUserData(const FString & InUserData)
```

[Разбор связанной реализации](symbols-0837.md#sym-836336)

Комментарий исходника

```
Set the instance's user data. This is propagate to the server and can be
used when reconciling the client state.
```

<a id="sym-838242"></a>

## FAvaPlaybackInstance::GetInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 42 · function

```
const FGuid & FAvaPlaybackInstance::GetInstanceId() const
```

Границы Ctags · строки 42–42

```
42 Возвращает InstanceId
```

<a id="sym-838243"></a>

## FAvaPlaybackInstance::GetInstanceUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 43 · function

```
const FString & FAvaPlaybackInstance::GetInstanceUserData() const
```

Границы Ctags · строки 43–43

```
43 Возвращает InstanceUserData
```

<a id="sym-838244"></a>

## FAvaPlaybackInstance::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 44 · function

```
const FString & FAvaPlaybackInstance::GetChannelName() const
```

Границы Ctags · строки 44–44

```
44 Возвращает ChannelName
```

<a id="sym-838245"></a>

## FAvaPlaybackInstance::GetChannelFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 45 · function

```
const FName & FAvaPlaybackInstance::GetChannelFName() const
```

Границы Ctags · строки 45–45

```
45 Возвращает ChannelFName
```

<a id="sym-838246"></a>

## FAvaPlaybackInstance::GetSourcePath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 46 · function

```
const FSoftObjectPath & FAvaPlaybackInstance::GetSourcePath() const
```

Границы Ctags · строки 46–46

```
46 Возвращает SourcePath
```

<a id="sym-838247"></a>

## FAvaPlaybackInstance::GetPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 47 · function

```
UAvaPlaybackGraph * FAvaPlaybackInstance::GetPlayback() const
```

AST · строки 47–47

```
47 Возвращает Playback
```

<a id="sym-838248"></a>

## FAvaPlaybackInstance::GetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 48 · function

```
EAvaPlaybackStatus FAvaPlaybackInstance::GetStatus() const
```

AST · строки 48–48

```
48 Возвращает Status
```

<a id="sym-838249"></a>

## FAvaPlaybackInstance::IsPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 49 · function

```
bool FAvaPlaybackInstance::IsPlaying() const
```

AST · строки 49–49

```
49 Возвращает Playback ? Playback->IsPlaying() : false
```

<a id="sym-838250"></a>

## FAvaPlaybackInstance::UpdateStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 51 · prototype

```
bool FAvaPlaybackInstance::UpdateStatus()
```

[Разбор связанной реализации](symbols-0837.md#sym-836337)

<a id="sym-838251"></a>

## FAvaPlaybackInstance::SetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 52 · function

```
void FAvaPlaybackInstance::SetStatus(EAvaPlaybackStatus InStatus)
```

Выполняет присваивание Status из InStatus. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 52–52

```
52 Записывает в Status значение InStatus
```

<a id="sym-838252"></a>

## FAvaPlaybackInstance::Unload

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 54 · prototype

```
void FAvaPlaybackInstance::Unload()
```

[Разбор связанной реализации](symbols-0837.md#sym-836338)

<a id="sym-838253"></a>

## FAvaPlaybackInstance::Recycle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 55 · prototype

```
void FAvaPlaybackInstance::Recycle()
```

[Разбор связанной реализации](symbols-0837.md#sym-836339)

<a id="sym-838254"></a>

## FAvaPlaybackInstance::GetManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 57 · prototype

```
TSharedPtr<FAvaPlaybackManager> FAvaPlaybackInstance::GetManager() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836340)

<a id="sym-838255"></a>

## FAvaPlaybackInstance::OnPlayableCreated

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 60 · prototype

```
void FAvaPlaybackInstance::OnPlayableCreated(UAvaPlaybackGraph * InPlayback,UAvaPlayable * InPlayable)
```

[Разбор связанной реализации](symbols-0837.md#sym-836341)

<a id="sym-838256"></a>

## FAvaPlaybackSourceAssetEntry::FAvaPlaybackSourceAssetEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 84 · function

```
FAvaPlaybackSourceAssetEntry::FAvaPlaybackSourceAssetEntry(const TSharedPtr<FAvaPlaybackManager> & InParentManager)
```

AST · строки 84–84

```
84 Инициализирует — : ParentManagerWeak(InParentManager.ToWeakPtr())
84 Пустое тело функции.
```

<a id="sym-838257"></a>

## FAvaPlaybackSourceAssetEntry::~FAvaPlaybackSourceAssetEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 85 · prototype

```
FAvaPlaybackSourceAssetEntry::~FAvaPlaybackSourceAssetEntry()
```

Явное объявление · строки 85–85

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838258"></a>

## FAvaPlaybackSourceAssetEntry::AcquirePlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 87 · function

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackSourceAssetEntry::AcquirePlaybackInstance(const FString & InChannelName)
```

AST · строки 87–102

```
89 Объявляет — TSharedPtr<FAvaPlaybackInstance> AcquiredInstance;
90 Объявляет — const int32 InstanceIndex = AvailableInstances.IndexOfByPredicate([InChannelName](const TSharedPtr<FAvaPlaybackInstance>& InInstance) { return InInstance && InInstance->GetChannelName() == InChannelName; });
95 Если (InstanceIndex != INDEX_NONE)
97   Записывает в AcquiredInstance значение AvailableInstances[InstanceIndex]
98   Вызывает AvailableInstances.RemoveAtSwap(InstanceIndex, 1)
99   Вызывает UsedInstances.Add(AcquiredInstance.ToWeakPtr())
101 Возвращает AcquiredInstance
```

<a id="sym-838259"></a>

## FAvaPlaybackSourceAssetEntry::AcquirePlaybackInstance::__anonce5066ab0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 91 · function

```
FAvaPlaybackSourceAssetEntry::AcquirePlaybackInstance::__anonce5066ab0102(const TSharedPtr<FAvaPlaybackInstance>& InInstance)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — [InChannelName]
92 Возвращает InInstance && InInstance->GetChannelName() == InChannelName
```

<a id="sym-838260"></a>

## FAvaPlaybackSourceAssetEntry::FindPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 104 · prototype

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackSourceAssetEntry::FindPlaybackInstance(const FGuid & InInstanceId,bool bInAvailableInstances=true,bool bInUsedInstances=true) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836342)

<a id="sym-838261"></a>

## FAvaPlaybackSourceAssetEntry::FindPlaybackInstanceForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 107 · prototype

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackSourceAssetEntry::FindPlaybackInstanceForChannel(const FString & InChannelName,bool bInAvailableInstances=true,bool bInUsedInstances=true) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836344)

<a id="sym-838262"></a>

## FAvaPlaybackSourceAssetEntry::FindPlaybackInstanceByPredicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 110 · prototype

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackSourceAssetEntry::FindPlaybackInstanceByPredicate(TFunctionRef<bool (const FAvaPlaybackInstance &)> InPredicate,bool bInAvailableInstances=true,bool bInUsedInstances=true) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836346)

<a id="sym-838263"></a>

## FAvaPlaybackSourceAssetEntry::ForAllPlaybackInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 113 · prototype

```
void FAvaPlaybackSourceAssetEntry::ForAllPlaybackInstances(TFunctionRef<void (FAvaPlaybackInstance &)> InFunction,bool bInAvailableInstances=true,bool bInUsedInstances=true)
```

[Разбор связанной реализации](symbols-0837.md#sym-836347)

<a id="sym-838264"></a>

## FAvaPlaybackSourceAssetEntry::GetManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 116 · function

```
TSharedPtr<FAvaPlaybackManager> FAvaPlaybackSourceAssetEntry::GetManager() const
```

Возвращает результат ParentManagerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–116

```
116 Возвращает ParentManagerWeak.Pin()
```

<a id="sym-838265"></a>

## FAvaPlaybackSourceAssetEntry::DiscardInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 118 · prototype

```
void FAvaPlaybackSourceAssetEntry::DiscardInstance(FAvaPlaybackInstance * InInstanceToRemove)
```

[Разбор связанной реализации](symbols-0837.md#sym-836348)

<a id="sym-838266"></a>

## FAvaPlaybackSourceAssetEntry::RecycleInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 119 · prototype

```
void FAvaPlaybackSourceAssetEntry::RecycleInstance(FAvaPlaybackInstance * InInstanceToRecycle)
```

[Разбор связанной реализации](symbols-0837.md#sym-836351)

<a id="sym-838267"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 141 · prototype

```
ENUM_CLASS_FLAGS(EAvaPlaybackPackageEventFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-838268"></a>

## FAvaPlaybackManager::FAvaPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 146 · prototype

```
FAvaPlaybackManager::FAvaPlaybackManager()
```

[Разбор связанной реализации](symbols-0837.md#sym-836294)

<a id="sym-838269"></a>

## FAvaPlaybackManager::~FAvaPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 147 · prototype

```
FAvaPlaybackManager::~FAvaPlaybackManager()
```

[Разбор связанной реализации](symbols-0837.md#sym-836295)

<a id="sym-838270"></a>

## FAvaPlaybackManager::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 149 · prototype

```
void FAvaPlaybackManager::Tick()
```

[Разбор связанной реализации](symbols-0837.md#sym-836296)

<a id="sym-838271"></a>

## FAvaPlaybackManager::SetEnablePlaybackCommandsBuffering

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 151 · function

```
void FAvaPlaybackManager::SetEnablePlaybackCommandsBuffering(bool bInEnable)
```

Выполняет присваивание bEnablePlaybackCommandsBuffering из bInEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 151–151

```
151 Записывает в bEnablePlaybackCommandsBuffering значение bInEnable
```

<a id="sym-838272"></a>

## FAvaPlaybackManager::GetPlayableGroupManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 153 · function

```
UAvaPlayableGroupManager * FAvaPlaybackManager::GetPlayableGroupManager() const
```

Возвращает результат PlayableGroupManager.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает PlayableGroupManager.Get()
```

<a id="sym-838273"></a>

## FAvaPlaybackManager::AcquirePlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 160 · prototype

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackManager::AcquirePlaybackInstance(const FSoftObjectPath & InAssetPath,const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836298)

Комментарий исходника

```
Acquire (recycle) a cached playback instance. Will return null if none available in the cache.
@param InAssetPath Soft object path to the asset to load. This can either be a playback graph itself or a playable asset.
@param InChannelName For a playable asset, specifying the channel name will indicate where to connect the player node in the playback graph
```

<a id="sym-838274"></a>

## FAvaPlaybackManager::LoadPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 169 · prototype

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackManager::LoadPlaybackInstance(const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InLoadOptions=FString ())
```

[Разбор связанной реализации](symbols-0837.md#sym-836299)

Комментарий исходника

```
Load a new (recyclable) playback instance for the given asset in the given channel.
@remark This function only loads (or creates) the playback graph. The playable assets should be loaded only once the graph is playing.
@param InAssetPath Soft object path to the asset to load. This can either be a playback graph itself or a playable asset.
@param InChannelName For a playable asset, specifying the channel name will indicate where to connect the player node in the playback graph
@param InLoadOptions Optional parameters to be used when loading the playable.
```

<a id="sym-838275"></a>

## FAvaPlaybackManager::AcquireOrLoadPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 179 · prototype

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackManager::AcquireOrLoadPlaybackInstance(const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InLoadOptions=FString ())
```

[Разбор связанной реализации](symbols-0837.md#sym-836300)

Комментарий исходника

```
Attempts to acquire (recycle) an existing playback instance. If none available, will load a new one.
@param InAssetPath Soft object path to the asset to load. This can either be a playback graph itself or a playable asset.
@param InChannelName For a playable asset, specifying the channel name will indicate where to connect the player node in the playback graph
@param InLoadOptions Optional parameters to be used when loading the playable.
@remark Load options will not be applied for recycled instances. (todo)
@see LoadPlaybackInstance, AcquirePlaybackInstance
```

<a id="sym-838276"></a>

## FAvaPlaybackManager::FindPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 185 · prototype

```
TSharedPtr<FAvaPlaybackInstance> FAvaPlaybackManager::FindPlaybackInstance(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836301)

Комментарий исходника

```
Finds an existing (either available or used) playback instance.
This will not acquire it (i.e. if available, it will remain so).
```

<a id="sym-838277"></a>

## FAvaPlaybackManager::UnloadPlaybackInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 191 · prototype

```
bool FAvaPlaybackManager::UnloadPlaybackInstances(const FSoftObjectPath & InAssetPath,const FString & InChannelName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836302)

Комментарий исходника

```
Unload and discard any available (i.e. not used) instances for this asset/channel entry.
If specified channel name is empty, it will discard all instances of the asset.
```

<a id="sym-838278"></a>

## FAvaPlaybackManager::ForAllPlaybackInstances

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 193 · prototype

```
void FAvaPlaybackManager::ForAllPlaybackInstances(TFunctionRef<void (FAvaPlaybackInstance &)> InFunction)
```

[Разбор связанной реализации](symbols-0837.md#sym-836303)

<a id="sym-838279"></a>

## FAvaPlaybackManager::GetLocalAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 198 · prototype

```
EAvaPlaybackAssetStatus FAvaPlaybackManager::GetLocalAssetStatus(const FName & InPackageName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836304)

Комментарий исходника

```
Determines the local status of the given asset on this local instance of the playback manager.
```

<a id="sym-838280"></a>

## FAvaPlaybackManager::InvalidateCachedLocalAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 203 · prototype

```
void FAvaPlaybackManager::InvalidateCachedLocalAssetStatus(const FName & InPackageName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836305)

Комментарий исходника

```
Invalidates the cached local asset status.
```

<a id="sym-838281"></a>

## FAvaPlaybackManager::IsLocalAssetAvailable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 211 · function

```
bool FAvaPlaybackManager::IsLocalAssetAvailable(const FName & InPackageName)
```

AST · строки 211–215

```
213 Объявляет — const EAvaPlaybackAssetStatus LocalAssetStatus = GetLocalAssetStatus(InPackageName);
214 Возвращает (LocalAssetStatus == EAvaPlaybackAssetStatus::Available || LocalAssetStatus == EAvaPlaybackAssetStatus::MissingDependencies)
```

<a id="sym-838282"></a>

## FAvaPlaybackManager::IsLocalAssetAvailable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 217 · function

```
bool FAvaPlaybackManager::IsLocalAssetAvailable(const FSoftObjectPath & InAssetPath)
```

AST · строки 217–220

```
219 Возвращает IsLocalAssetAvailable(InAssetPath.GetLongPackageFName())
```

<a id="sym-838283"></a>

## FAvaPlaybackManager::GetUnloadedPlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 223 · function

```
EAvaPlaybackStatus FAvaPlaybackManager::GetUnloadedPlaybackStatus(const FSoftObjectPath & InAssetPath)
```

AST · строки 223–228

```
227 Возвращает IsLocalAssetAvailable(InAssetPath) ? EAvaPlaybackStatus::Available : EAvaPlaybackStatus::Missing
```

<a id="sym-838284"></a>

## FAvaPlaybackManager::InvalidatePlaybackAssetEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 233 · prototype

```
void FAvaPlaybackManager::InvalidatePlaybackAssetEntry(const FSoftObjectPath & InAssetPath)
```

[Разбор связанной реализации](symbols-0837.md#sym-836306)

Комментарий исходника

```
Invalidate the asset entry. All cached instances will be invalidated along with it.
```

<a id="sym-838285"></a>

## FAvaPlaybackManager::LoadPlaybackObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 243 · prototype

```
UAvaPlaybackGraph * FAvaPlaybackManager::LoadPlaybackObject(const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InLoadOptions=FString ()) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836308)

Комментарий исходника

```
Loads a new playback graph for the given asset with the given channel as context.
@remark The playback graph is either loaded or created. The referenced assets (playables) are not loaded yet.
@param InAssetPath Soft object path to the asset to load. This can either be a playback graph itself or a playable asset.
@param InChannelName For a playable asset, specifying the channel name will indicate where to connect the player node in the playback graph
@param InLoadOptions Optional parameters to be used when loading the playable.
@remark Direct loading of playback graphs is not fully supported yet. Experimental use only.
```

<a id="sym-838286"></a>

## FAvaPlaybackManager::BuildPlaybackFromWorld

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 251 · prototype

```
UAvaPlaybackGraph * FAvaPlaybackManager::BuildPlaybackFromWorld(const TSoftObjectPtr<UWorld> & InWorld,const FString & InChannelName,const FString & InLoadOptions=FString ()) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836309)

Комментарий исходника

```
Utility function to create a new playback graph instance for the given world asset with the given channel as context.
@param InWorld Soft object path to the world asset to load.
@param InChannelName For a playable asset, specifying the channel name will indicate where to connect the player node in the playback graph
@param InLoadOptions Optional parameters to be used when loading the playable.
```

<a id="sym-838287"></a>

## FAvaPlaybackManager::StopAllPlaybacks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 258 · prototype

```
TArray<FSoftObjectPath> FAvaPlaybackManager::StopAllPlaybacks(bool bInUnload)
```

[Разбор связанной реализации](symbols-0837.md#sym-836310)

Комментарий исходника

```
Stops all currently playing playback objects.
@param bInUnload if true, will also unload the objects.
@return Returns the list of all source assets that were stopped.
```

<a id="sym-838288"></a>

## FAvaPlaybackManager::PushAnimationCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 260 · prototype

```
bool FAvaPlaybackManager::PushAnimationCommand(const FGuid & InInstanceId,const FSoftObjectPath & InSourcePath,const FString & InChannelName,EAvaPlaybackAnimAction InAction,const FAvaPlaybackAnimPlaySettings & InAnimSettings)
```

[Разбор связанной реализации](symbols-0837.md#sym-836312)

<a id="sym-838289"></a>

## FAvaPlaybackManager::PushRemoteControlCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 261 · prototype

```
bool FAvaPlaybackManager::PushRemoteControlCommand(const FGuid & InInstanceId,const FSoftObjectPath & InSourcePath,const FString & InChannelName,const TSharedRef<FAvaPlayableRemoteControlValues> & InRemoteControlValues,EAvaPlayableRCUpdateFlags InFlags=EAvaPlayableRCUpdateFlags::None)
```

[Разбор связанной реализации](symbols-0837.md#sym-836314)

<a id="sym-838290"></a>

## FAvaPlaybackManager::PushPlaybackTransitionStartCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 262 · prototype

```
bool FAvaPlaybackManager::PushPlaybackTransitionStartCommand(UAvaPlaybackTransition * InTransitionToStart)
```

[Разбор связанной реализации](symbols-0837.md#sym-836316)

<a id="sym-838291"></a>

## FAvaPlaybackManager::ApplyPendingCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 265 · prototype

```
void FAvaPlaybackManager::ApplyPendingCommands(UAvaPlaybackGraph * InPlaybackObject,const FGuid & InInstanceId,const FSoftObjectPath & InSourcePath,const FString & InChannelName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836317)

Комментарий исходника

```
This is used on the playback server to apply any pending commands to a playback instance.
```

<a id="sym-838292"></a>

## FAvaPlaybackManager::StartShuttingDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 270 · function

```
void FAvaPlaybackManager::StartShuttingDown()
```

Выполняет присваивание bIsShuttingDown из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 270–270

```
270 Записывает в bIsShuttingDown значение true
```

<a id="sym-838293"></a>

## FAvaPlaybackManager::IsShuttingDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 272 · function

```
bool FAvaPlaybackManager::IsShuttingDown() const
```

AST · строки 272–272

```
272 Возвращает bIsShuttingDown
```

<a id="sym-838294"></a>

## FAvaPlaybackManager::GetPlaybackStopOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 274 · function

```
EAvaPlaybackStopOptions FAvaPlaybackManager::GetPlaybackStopOptions(bool bInUnload) const
```

AST · строки 274–279

```
276 Объявляет — EAvaPlaybackStopOptions Options = bIsShuttingDown ? EAvaPlaybackStopOptions::ForceImmediate : EAvaPlaybackStopOptions::None;
277 Обновляет Options операцией |= с (bInUnload || bIsShuttingDown) ? EAvaPlaybackStopOptions::Unload : EAvaPlaybackStopOptions::None
278 Возвращает Options
```

<a id="sym-838295"></a>

## FAvaPlaybackManager::GetPlaybackUnloadOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 281 · function

```
EAvaPlaybackUnloadOptions FAvaPlaybackManager::GetPlaybackUnloadOptions() const
```

Выбирает возвращаемое выражение по условию bIsShuttingDown. При истинном условии вычисляется EAvaPlaybackUnloadOptions::ForceImmediate, при ложном — EAvaPlaybackUnloadOptions::None.

AST · строки 281–284

```
283 Возвращает bIsShuttingDown ? EAvaPlaybackUnloadOptions::ForceImmediate : EAvaPlaybackUnloadOptions::None
```

<a id="sym-838296"></a>

## FAvaPlaybackManager::OnPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 287 · prototype

```
void FAvaPlaybackManager::OnPackageModified(const FName & InPackageName,EAvaPlaybackPackageEventFlags InFlags=EAvaPlaybackPackageEventFlags::None)
```

[Разбор связанной реализации](symbols-0837.md#sym-836318)

Комментарий исходника

```
Let the Playback manager know that a package has been modified.
```

<a id="sym-838297"></a>

## FAvaPlaybackManager::OnParentWorldBeginTearDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 298 · prototype

```
void FAvaPlaybackManager::OnParentWorldBeginTearDown()
```

[Разбор связанной реализации](symbols-0837.md#sym-836321)

Комментарий исходника

```
TearDown the whole Motion Design Playback system.

When Motion Design Playback is used within a game, we need to tear down everything
as the parent world is being teared down. The game tear down process will forcibly
mark as garbage (and GCs) all the GameInstances, including those held by the playback objects,
despite playback objects holding strong references to them. To avoid issues we preemptively
destroy all the playback objects.
```

<a id="sym-838298"></a>

## FAvaPlaybackManager::HandleStatCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 304 · prototype

```
bool FAvaPlaybackManager::HandleStatCommand(const TArray<FString> & InArgs)
```

[Разбор связанной реализации](symbols-0837.md#sym-836323)

Комментарий исходника

```
Implements a similar command to Engine::HandleStatCommand, except it
will fetch Motion Design's game viewport client if everything else fails.
```

<a id="sym-838299"></a>

## FAvaPlaybackManager::IsPlaybackAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 307 · prototype

```
bool FAvaPlaybackManager::IsPlaybackAsset(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0837.md#sym-836325)

Комментарий исходника

```
Returns true if the given asset is a playback asset, i.e. either a "playable" asset or a playback graph.
```

<a id="sym-838300"></a>

## FAvaPlaybackManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 309 · prototype

```
FAvaPlaybackManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPlaybackInstanceInvalidated,const FAvaPlaybackInstance &)
```

Явное объявление · строки 309–309

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlaybackInstanceInvalidated,const FAvaPlaybackInstance &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-838301"></a>

## FAvaPlaybackManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 312 · prototype

```
FAvaPlaybackManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnPlaybackInstanceStatusChanged,const FAvaPlaybackInstance &)
```

Явное объявление · строки 312–312

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlaybackInstanceStatusChanged,const FAvaPlaybackInstance &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-838302"></a>

## FAvaPlaybackManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 315 · prototype

```
FAvaPlaybackManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnLocalPlaybackAssetRemoved,const FSoftObjectPath &)
```

Явное объявление · строки 315–315

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnLocalPlaybackAssetRemoved,const FSoftObjectPath &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-838303"></a>

## FAvaPlaybackManager::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 318 · prototype

```
FAvaPlaybackManager::DECLARE_MULTICAST_DELEGATE_OneParam(FOnBeginTick,float)
```

Явное объявление · строки 318–318

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnBeginTick,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-838304"></a>

## FAvaPlaybackManager::FAvaPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 323 · prototype

```
FAvaPlaybackManager::FAvaPlaybackManager(const FAvaPlaybackManager &)
```

Явное объявление · строки 323–323

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-838305"></a>

## FAvaPlaybackManager::operator =

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 324 · prototype

```
FAvaPlaybackManager & FAvaPlaybackManager::operator =(const FAvaPlaybackManager &)
```

Явное объявление · строки 324–324

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-838306"></a>

## FAvaPlaybackManager::OnPackageSaved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 326 · prototype

```
void FAvaPlaybackManager::OnPackageSaved(const FString & InPackageFileName,UPackage * InPackage,FObjectPostSaveContext InObjectSaveContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836326)

<a id="sym-838307"></a>

## FAvaPlaybackManager::OnAvaSyncPackageModified

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 327 · prototype

```
void FAvaPlaybackManager::OnAvaSyncPackageModified(IAvaMediaSyncProvider * InAvaMediaSyncProvider,const FName & InPackageName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836327)

<a id="sym-838308"></a>

## FAvaPlaybackManager::OnAssetRemoved

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 328 · prototype

```
void FAvaPlaybackManager::OnAssetRemoved(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0837.md#sym-836328)

<a id="sym-838309"></a>

## FAvaPlaybackManager::FindPlaybackAssetEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 330 · function

```
TSharedPtr<FAvaPlaybackSourceAssetEntry> FAvaPlaybackManager::FindPlaybackAssetEntry(const FSoftObjectPath & InAssetPath) const
```

AST · строки 330–334

```
332 Объявляет — const TSharedPtr<FAvaPlaybackSourceAssetEntry>* Existing = PlaybackAssetEntries.Find(InAssetPath);
333 Возвращает Existing ? *Existing : TSharedPtr<FAvaPlaybackSourceAssetEntry>()
```

<a id="sym-838310"></a>

## FAvaPlaybackManager::GetPlaybackAssetEntry

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 336 · function

```
TSharedPtr<FAvaPlaybackSourceAssetEntry> FAvaPlaybackManager::GetPlaybackAssetEntry(const FSoftObjectPath & InAssetPath)
```

AST · строки 336–348

```
338 Объявляет — TSharedPtr<FAvaPlaybackSourceAssetEntry>* Existing = PlaybackAssetEntries.Find(InAssetPath);
339 Если (Existing)
341   Возвращает *Existing
344 Объявляет — TSharedPtr<FAvaPlaybackSourceAssetEntry> NewAssetEntry = MakeShared<FAvaPlaybackSourceAssetEntry>(SharedThis(this));
346 Вызывает PlaybackAssetEntries.Add(InAssetPath, NewAssetEntry)
347 Возвращает NewAssetEntry
```

<a id="sym-838311"></a>

## FAvaPlaybackManager::MakeCommandBufferKey

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 393 · function

```
FString FAvaPlaybackManager::MakeCommandBufferKey(const FSoftObjectPath & InAssetPath,const FString & InChannelName) const
```

AST · строки 393–401

```
395 Объявляет — FString CommandBufferKey = InAssetPath.ToString();
396 Если (!InChannelName.IsEmpty())
398   Обновляет CommandBufferKey операцией += с TEXT("_") + InChannelName
400 Возвращает CommandBufferKey
```

<a id="sym-838312"></a>

## FAvaPlaybackManager::MakeCommandBufferKey

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 403 · function

```
FString FAvaPlaybackManager::MakeCommandBufferKey(const FGuid & InInstanceId) const
```

Возвращает результат InInstanceId.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 403–406

```
405 Возвращает InInstanceId.ToString()
```

<a id="sym-838313"></a>

## FAvaPlaybackManager::MakeCommandBufferKey

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 408 · function

```
FString FAvaPlaybackManager::MakeCommandBufferKey(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName) const
```

AST · строки 408–411

```
410 Возвращает InInstanceId.IsValid() ? MakeCommandBufferKey(InInstanceId) : MakeCommandBufferKey(InAssetPath, InChannelName)
```

<a id="sym-838314"></a>

## FAvaPlaybackManager::GetOrCreatePlaybackCommandBuffers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 413 · prototype

```
FPlaybackObjectCommandBuffers & FAvaPlaybackManager::GetOrCreatePlaybackCommandBuffers(FString && InCommandBufferKey)
```

[Разбор связанной реализации](symbols-0837.md#sym-836329)

<a id="sym-838315"></a>

## FAvaPlaybackManager::GetPlaybackCommandBuffers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/AvaPlaybackManager.h, строка 414 · prototype

```
const FPlaybackObjectCommandBuffers * FAvaPlaybackManager::GetPlaybackCommandBuffers(const FString & InCommandBufferKey) const
```

Реализация для этой записи пока не установлена.

<a id="sym-838316"></a>

## IAvaPlaybackClient::IAvaPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 17 · prototype

```
IAvaPlaybackClient::IAvaPlaybackClient()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838317"></a>

## IAvaPlaybackClient::~IAvaPlaybackClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 18 · prototype

```
IAvaPlaybackClient::~IAvaPlaybackClient()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838318"></a>

## IAvaPlaybackClient::GetNumConnectedServers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 20 · prototype

```
int32 IAvaPlaybackClient::GetNumConnectedServers() const
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838319"></a>

## IAvaPlaybackClient::GetServerNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 22 · prototype

```
TArray<FString> IAvaPlaybackClient::GetServerNames() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838320"></a>

## IAvaPlaybackClient::GetServerAddress

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 25 · prototype

```
FMessageAddress IAvaPlaybackClient::GetServerAddress(const FString & InServerName) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838321"></a>

## IAvaPlaybackClient::HasServerUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 28 · prototype

```
bool IAvaPlaybackClient::HasServerUserData(const FString & InServerName,const FString & InUserDataKey) const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838322"></a>

## IAvaPlaybackClient::GetServerUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 31 · prototype

```
const FString & IAvaPlaybackClient::GetServerUserData(const FString & InServerName,const FString & InUserDataKey) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838323"></a>

## IAvaPlaybackClient::HasUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 34 · prototype

```
bool IAvaPlaybackClient::HasUserData(const FString & InKey) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838324"></a>

## IAvaPlaybackClient::GetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 37 · prototype

```
const FString & IAvaPlaybackClient::GetUserData(const FString & InKey) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838325"></a>

## IAvaPlaybackClient::SetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 40 · prototype

```
void IAvaPlaybackClient::SetUserData(const FString & InKey,const FString & InData)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838326"></a>

## IAvaPlaybackClient::RemoveUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 43 · prototype

```
void IAvaPlaybackClient::RemoveUserData(const FString & InKey)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838327"></a>

## IAvaPlaybackClient::BroadcastStatCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 46 · prototype

```
void IAvaPlaybackClient::BroadcastStatCommand(const FString & InCommand,bool bInBroadcastLocalState)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838328"></a>

## IAvaPlaybackClient::RequestPlaybackAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 48 · prototype

```
void IAvaPlaybackClient::RequestPlaybackAssetStatus(const FSoftObjectPath & InAssetPath,const FString & InChannelOrServerName,bool bInForceRefresh)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838329"></a>

## IAvaPlaybackClient::RequestPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 49 · prototype

```
void IAvaPlaybackClient::RequestPlayback(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,EAvaPlaybackAction InAction,const FString & InArguments=FString ())
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838330"></a>

## IAvaPlaybackClient::RequestAnimPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 50 · prototype

```
void IAvaPlaybackClient::RequestAnimPlayback(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FAvaPlaybackAnimPlaySettings & InAnimSettings)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838331"></a>

## IAvaPlaybackClient::RequestAnimAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 51 · prototype

```
void IAvaPlaybackClient::RequestAnimAction(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InAnimationName,EAvaPlaybackAnimAction InAction)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838332"></a>

## IAvaPlaybackClient::RequestRemoteControlUpdate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 52 · prototype

```
void IAvaPlaybackClient::RequestRemoteControlUpdate(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FAvaPlayableRemoteControlValues & InRemoteControlValues,EAvaPlayableRCUpdateFlags InFlags=EAvaPlayableRCUpdateFlags::None)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838333"></a>

## IAvaPlaybackClient::RequestPlayableTransitionStart

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 53 · prototype

```
void IAvaPlaybackClient::RequestPlayableTransitionStart(const FGuid & InTransitionId,TArray<FGuid> && InEnterInstanceIds,TArray<FGuid> && InPlayingInstanceIds,TArray<FGuid> && InExitInstanceIds,TArray<FAvaPlayableRemoteControlValues> && InEnterValues,const FName & InChannelName,EAvaPlayableTransitionFlags InTransitionFlags)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838334"></a>

## IAvaPlaybackClient::RequestPlayableTransitionStop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 54 · prototype

```
void IAvaPlaybackClient::RequestPlayableTransitionStop(const FGuid & InTransitionId,const FName & InChannelName)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838335"></a>

## IAvaPlaybackClient::RequestBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 55 · prototype

```
void IAvaPlaybackClient::RequestBroadcast(const FString & InProfile,const FName & InChannel,const TArray<UMediaOutput * > & InRemoteMediaOutputs,EAvaBroadcastAction InAction,const FString & InServerName=FString ())
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838336"></a>

## IAvaPlaybackClient::IsMediaOutputRemoteFallback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 60 · prototype

```
bool IAvaPlaybackClient::IsMediaOutputRemoteFallback(const UMediaOutput * InMediaOutput)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838337"></a>

## IAvaPlaybackClient::GetMediaOutputIssueSeverity

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 61 · prototype

```
EAvaBroadcastIssueSeverity IAvaPlaybackClient::GetMediaOutputIssueSeverity(const FString & InServerName,const FString & InChannelName,const FGuid & InOutputGuid) const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838338"></a>

## IAvaPlaybackClient::GetMediaOutputIssueMessages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 62 · prototype

```
const TArray<FString> & IAvaPlaybackClient::GetMediaOutputIssueMessages(const FString & InServerName,const FString & InChannelName,const FGuid & InOutputGuid) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838339"></a>

## IAvaPlaybackClient::GetMediaOutputState

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 63 · prototype

```
EAvaBroadcastOutputState IAvaPlaybackClient::GetMediaOutputState(const FString & InServerName,const FString & InChannelName,const FGuid & InOutputGuid) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838340"></a>

## IAvaPlaybackClient::HasAnyServerOnlineForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 70 · prototype

```
bool IAvaPlaybackClient::HasAnyServerOnlineForChannel(const FName & InChannelName) const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838341"></a>

## IAvaPlaybackClient::GetOnlineServersForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 75 · prototype

```
TArray<FString> IAvaPlaybackClient::GetOnlineServersForChannel(const FName & InChannelName) const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838342"></a>

## IAvaPlaybackClient::GetRemotePlaybackStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 92 · prototype

```
TOptional<EAvaPlaybackStatus> IAvaPlaybackClient::GetRemotePlaybackStatus(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InServerName=FString ()) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838343"></a>

## IAvaPlaybackClient::GetRemotePlaybackUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 102 · prototype

```
const FString * IAvaPlaybackClient::GetRemotePlaybackUserData(const FGuid & InInstanceId,const FSoftObjectPath & InAssetPath,const FString & InChannelName,const FString & InServerName=FString ()) const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838344"></a>

## IAvaPlaybackClient::GetRemotePlaybackAssetStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackClient.h, строка 112 · prototype

```
TOptional<EAvaPlaybackAssetStatus> IAvaPlaybackClient::GetRemotePlaybackAssetStatus(const FSoftObjectPath & InAssetPath,const FString & InServerName) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838345"></a>

## IAvaPlaybackGraphEditor::~IAvaPlaybackGraphEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackGraphEditor.h, строка 20 · prototype

```
IAvaPlaybackGraphEditor::~IAvaPlaybackGraphEditor()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838346"></a>

## IAvaPlaybackGraphEditor::CreatePlaybackGraph

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackGraphEditor.h, строка 22 · prototype

```
UEdGraph * IAvaPlaybackGraphEditor::CreatePlaybackGraph(UAvaPlaybackGraph * InPlayback)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838347"></a>

## IAvaPlaybackGraphEditor::SetupPlaybackNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackGraphEditor.h, строка 24 · prototype

```
void IAvaPlaybackGraphEditor::SetupPlaybackNode(UEdGraph * InGraph,UAvaPlaybackNode * InPlaybackNode,bool bSelectNewNode)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838348"></a>

## IAvaPlaybackGraphEditor::CompilePlaybackNodesFromGraphNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackGraphEditor.h, строка 27 · prototype

```
void IAvaPlaybackGraphEditor::CompilePlaybackNodesFromGraphNodes(UAvaPlaybackGraph * InPlayback)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838349"></a>

## IAvaPlaybackGraphEditor::CreateInputPin

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackGraphEditor.h, строка 29 · prototype

```
void IAvaPlaybackGraphEditor::CreateInputPin(UEdGraphNode * InGraphNode)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838350"></a>

## IAvaPlaybackGraphEditor::RefreshNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackGraphEditor.h, строка 31 · prototype

```
void IAvaPlaybackGraphEditor::RefreshNode(UEdGraphNode & InGraphNode)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838351"></a>

## IAvaPlaybackGraphEditor::GetBoundsForSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackGraphEditor.h, строка 40 · prototype

```
bool IAvaPlaybackGraphEditor::GetBoundsForSelectedNodes(FSlateRect & Rect,float Padding)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838352"></a>

## IAvaPlaybackGraphEditor::GetSelectedNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackGraphEditor.h, строка 42 · prototype

```
TSet<UObject * > IAvaPlaybackGraphEditor::GetSelectedNodes() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838353"></a>

## IAvaPlaybackGraphEditor::CanPasteNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackGraphEditor.h, строка 44 · prototype

```
bool IAvaPlaybackGraphEditor::CanPasteNodes() const
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838354"></a>

## IAvaPlaybackGraphEditor::PasteNodesHere

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackGraphEditor.h, строка 45 · prototype

```
void IAvaPlaybackGraphEditor::PasteNodesHere(const FVector2D & Location)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838355"></a>

## IAvaPlaybackServer::StopPlaybacks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 23 · prototype

```
TArray<FPlaybackInstanceReference> IAvaPlaybackServer::StopPlaybacks(const FString & InChannelName=FString (),const FSoftObjectPath & InAssetPath=FSoftObjectPath (),bool bInUnload=true)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838356"></a>

## IAvaPlaybackServer::StartPlaybacks

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 24 · prototype

```
TArray<FPlaybackInstanceReference> IAvaPlaybackServer::StartPlaybacks()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838357"></a>

## IAvaPlaybackServer::StartBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 26 · prototype

```
void IAvaPlaybackServer::StartBroadcast()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838358"></a>

## IAvaPlaybackServer::StopBroadcast

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 27 · prototype

```
void IAvaPlaybackServer::StopBroadcast()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838359"></a>

## IAvaPlaybackServer::GetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 30 · prototype

```
const FString & IAvaPlaybackServer::GetName() const
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838360"></a>

## IAvaPlaybackServer::HasUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 32 · prototype

```
bool IAvaPlaybackServer::HasUserData(const FString & InKey) const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838361"></a>

## IAvaPlaybackServer::GetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 34 · prototype

```
const FString & IAvaPlaybackServer::GetUserData(const FString & InKey) const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838362"></a>

## IAvaPlaybackServer::SetUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 37 · prototype

```
void IAvaPlaybackServer::SetUserData(const FString & InKey,const FString & InData)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838363"></a>

## IAvaPlaybackServer::RemoveUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 40 · prototype

```
void IAvaPlaybackServer::RemoveUserData(const FString & InKey)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838364"></a>

## IAvaPlaybackServer::GetClientNames

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 43 · prototype

```
TArray<FString> IAvaPlaybackServer::GetClientNames() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838365"></a>

## IAvaPlaybackServer::GetClientAddress

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 46 · prototype

```
FMessageAddress IAvaPlaybackServer::GetClientAddress(const FString & InClientName) const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838366"></a>

## IAvaPlaybackServer::HasClientUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 49 · prototype

```
bool IAvaPlaybackServer::HasClientUserData(const FString & InClientName,const FString & InKey) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838367"></a>

## IAvaPlaybackServer::GetClientUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 55 · prototype

```
const FString & IAvaPlaybackServer::GetClientUserData(const FString & InClientName,const FString & InKey) const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838368"></a>

## IAvaPlaybackServer::GetBroadcastSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 61 · prototype

```
const IAvaBroadcastSettings * IAvaPlaybackServer::GetBroadcastSettings() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838369"></a>

## IAvaPlaybackServer::GetAvaInstanceSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 67 · prototype

```
const FAvaInstanceSettings * IAvaPlaybackServer::GetAvaInstanceSettings() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838370"></a>

## IAvaPlaybackServer::GetPlayableSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 73 · prototype

```
const FAvaPlayableSettings * IAvaPlaybackServer::GetPlayableSettings() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838371"></a>

## IAvaPlaybackServer::GetPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 76 · prototype

```
const FAvaPlaybackManager & IAvaPlaybackServer::GetPlaybackManager() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838372"></a>

## IAvaPlaybackServer::GetPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 77 · prototype

```
FAvaPlaybackManager & IAvaPlaybackServer::GetPlaybackManager()
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838373"></a>

## IAvaPlaybackServer::~IAvaPlaybackServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/IAvaPlaybackServer.h, строка 80 · prototype

```
IAvaPlaybackServer::~IAvaPlaybackServer()
```

Явное объявление · строки 80–80

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838374"></a>

## UAvaPlaybackNode::PostAllocateNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 41 · prototype

```
void UAvaPlaybackNode::PostAllocateNode()
```

[Разбор связанной реализации](symbols-0837.md#sym-836698)

Комментарий исходника

```
Called either when the Node has been Constructed (new node) or from Post Load
```

<a id="sym-838375"></a>

## UAvaPlaybackNode::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 43 · prototype

```
void UAvaPlaybackNode::BeginDestroy()
```

[Разбор связанной реализации](symbols-0837.md#sym-836699)

<a id="sym-838376"></a>

## UAvaPlaybackNode::GetPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 45 · prototype

```
UAvaPlaybackGraph * UAvaPlaybackNode::GetPlayback() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836700)

<a id="sym-838377"></a>

## UAvaPlaybackNode::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 50 · prototype

```
FText UAvaPlaybackNode::GetNodeDisplayNameText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836701)

Комментарий исходника

```
Gets the Display Name of the Node
```

<a id="sym-838378"></a>

## UAvaPlaybackNode::GetNodeCategoryText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 55 · prototype

```
FText UAvaPlaybackNode::GetNodeCategoryText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836702)

Комментарий исходника

```
Gets the Display Category of the Node
```

<a id="sym-838379"></a>

## UAvaPlaybackNode::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 61 · prototype

```
FText UAvaPlaybackNode::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836703)

Комментарий исходника

```
Gets the ToolTip of the Node
```

<a id="sym-838380"></a>

## UAvaPlaybackNode::NotifyPlaybackStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 67 · function

```
void UAvaPlaybackNode::NotifyPlaybackStateChanged(bool bPlaying)
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-838381"></a>

## UAvaPlaybackNode::GetLastTimeTicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 69 · prototype

```
double UAvaPlaybackNode::GetLastTimeTicked() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836704)

<a id="sym-838382"></a>

## UAvaPlaybackNode::GetChildLastTimeTicked

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 70 · prototype

```
double UAvaPlaybackNode::GetChildLastTimeTicked(int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836705)

<a id="sym-838383"></a>

## UAvaPlaybackNode::DryRunNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 77 · prototype

```
void UAvaPlaybackNode::DryRunNode(TArray<UAvaPlaybackNode * > & InAncestors)
```

[Разбор связанной реализации](symbols-0837.md#sym-836706)

Комментарий исходника

```
Handles the 'Dry' run of the Node.
This is called when Compiling the Graph.
@param  InAncestors A list showing the Ancestors of this Node in order from Root to Parent (e.g. [Root, Grandparent, Parent] )
```

<a id="sym-838384"></a>

## UAvaPlaybackNode::PreDryRun

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 80 · function

```
void UAvaPlaybackNode::PreDryRun()
```

AST · строки 80–80

```
80 Пустое тело функции.
```

<a id="sym-838385"></a>

## UAvaPlaybackNode::DryRun

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 83 · function

```
void UAvaPlaybackNode::DryRun(const TArray<UAvaPlaybackNode * > & InAncestors)
```

AST · строки 83–83

```
83 Пустое тело функции.
```

<a id="sym-838386"></a>

## UAvaPlaybackNode::PostDryRun

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 86 · function

```
void UAvaPlaybackNode::PostDryRun()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-838387"></a>

## UAvaPlaybackNode::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 95 · prototype

```
void UAvaPlaybackNode::Tick(float DeltaTime,FAvaPlaybackChannelParameters & ChannelParameters)
```

[Разбор связанной реализации](symbols-0837.md#sym-836709)

Комментарий исходника

```
Handles the 'Raw' ticking of the Node.
This shouldn't be called directly for ChildNodes. Instead 'TickChild' should be called
to feed in extra information about the Tick
@param  DeltaTime         Delta Time, in Seconds
@param  ChannelParameters The aggregate group of parameters that the child nodes and this node set for Playback
```

<a id="sym-838388"></a>

## UAvaPlaybackNode::TickChild

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 104 · prototype

```
void UAvaPlaybackNode::TickChild(float DeltaTime,int32 ChildIndex,FAvaPlaybackChannelParameters & ChannelParameters)
```

[Разбор связанной реализации](symbols-0837.md#sym-836708)

Комментарий исходника

```
Ticks Childs as well as checking if the Child actually made connection to a Player Node
If the Ticking results in valid Channel Parameters, then it calls 'NotifyChildNodeSucceeded'
@param  DeltaTime         Delta Time, in Seconds
@param  ChildIndex        The Index of the Child Node to Tick
@param  ChannelParameters The aggregate group of parameters that the child nodes set for Playback
```

<a id="sym-838389"></a>

## UAvaPlaybackNode::NotifyChildNodeSucceeded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 111 · prototype

```
void UAvaPlaybackNode::NotifyChildNodeSucceeded(int32 ChildIndex)
```

[Разбор связанной реализации](symbols-0837.md#sym-836707)

Комментарий исходника

```
Called when the Child at ChildIndex, made a connection to a Player Node successfully
This updates the Last Ticked Times and stores them both in This Node and the Child Node that caused the connection
@param ChildIndex The Index of the Child Node that succeeded
```

<a id="sym-838390"></a>

## UAvaPlaybackNode::GetAllNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 116 · prototype

```
void UAvaPlaybackNode::GetAllNodes(TArray<UAvaPlaybackNode * > & OutPlaybackNodes)
```

[Разбор связанной реализации](symbols-0837.md#sym-836710)

Комментарий исходника

```
Recursive call to get all the Nodes connected to this Node (inclusive)
```

<a id="sym-838391"></a>

## UAvaPlaybackNode::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 119 · prototype

```
void UAvaPlaybackNode::PostLoad()
```

[Разбор связанной реализации](symbols-0837.md#sym-836711)

Комментарий исходника

```
UObject interface
```

<a id="sym-838392"></a>

## UAvaPlaybackNode::AddReferencedObjects

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 122 · prototype

```
void UAvaPlaybackNode::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0837.md#sym-836712)

<a id="sym-838393"></a>

## UAvaPlaybackNode::PostEditChangeProperty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 123 · prototype

```
void UAvaPlaybackNode::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0837.md#sym-836713)

<a id="sym-838394"></a>

## UAvaPlaybackNode::Serialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 126 · prototype

```
void UAvaPlaybackNode::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0837.md#sym-836714)

<a id="sym-838395"></a>

## UAvaPlaybackNode::CanBeClusterRoot

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 127 · function

```
bool UAvaPlaybackNode::CanBeClusterRoot() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 127–127

```
127 Возвращает false
```

<a id="sym-838396"></a>

## UAvaPlaybackNode::CanBeInCluster

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 128 · function

```
bool UAvaPlaybackNode::CanBeInCluster() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–128

```
128 Возвращает false
```

<a id="sym-838397"></a>

## UAvaPlaybackNode::SetGraphNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 132 · prototype

```
void UAvaPlaybackNode::SetGraphNode(UEdGraphNode * InGraphNode)
```

[Разбор связанной реализации](symbols-0837.md#sym-836715)

<a id="sym-838398"></a>

## UAvaPlaybackNode::GetGraphNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 133 · prototype

```
UEdGraphNode * UAvaPlaybackNode::GetGraphNode() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836716)

<a id="sym-838399"></a>

## UAvaPlaybackNode::EditorDryRunGraphOnNodeRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 137 · function

```
bool UAvaPlaybackNode::EditorDryRunGraphOnNodeRefresh(FPropertyChangedEvent & PropertyChangedEvent) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 137–137

```
137 Возвращает false
```

<a id="sym-838400"></a>

## UAvaPlaybackNode::SetChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 140 · prototype

```
void UAvaPlaybackNode::SetChildNodes(TArray<UAvaPlaybackNode * > && InChildNodes)
```

[Разбор связанной реализации](symbols-0837.md#sym-836717)

<a id="sym-838401"></a>

## UAvaPlaybackNode::ReconstructNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 142 · prototype

```
void UAvaPlaybackNode::ReconstructNode()
```

[Разбор связанной реализации](symbols-0837.md#sym-836718)

<a id="sym-838402"></a>

## UAvaPlaybackNode::RefreshNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 143 · prototype

```
void UAvaPlaybackNode::RefreshNode(bool bDryRunGraph=false)
```

[Разбор связанной реализации](symbols-0837.md#sym-836719)

<a id="sym-838403"></a>

## UAvaPlaybackNode::GetChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 145 · prototype

```
const TArray<TObjectPtr<UAvaPlaybackNode>> & UAvaPlaybackNode::GetChildNodes() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836720)

<a id="sym-838404"></a>

## UAvaPlaybackNode::CreateStartingConnectors

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 147 · prototype

```
void UAvaPlaybackNode::CreateStartingConnectors()
```

[Разбор связанной реализации](symbols-0837.md#sym-836721)

<a id="sym-838405"></a>

## UAvaPlaybackNode::InsertChildNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 148 · prototype

```
void UAvaPlaybackNode::InsertChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-0837.md#sym-836722)

<a id="sym-838406"></a>

## UAvaPlaybackNode::RemoveChildNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 149 · prototype

```
void UAvaPlaybackNode::RemoveChildNode(int32 Index)
```

[Разбор связанной реализации](symbols-0837.md#sym-836723)

<a id="sym-838407"></a>

## UAvaPlaybackNode::GetMinChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 151 · function

```
int32 UAvaPlaybackNode::GetMinChildNodes() const
```

AST · строки 151–151

```
151 Возвращает 0
```

<a id="sym-838408"></a>

## UAvaPlaybackNode::GetMaxChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 152 · function

```
int32 UAvaPlaybackNode::GetMaxChildNodes() const
```

AST · строки 152–152

```
152 Возвращает 1
```

<a id="sym-838409"></a>

## UAvaPlaybackNode::GetInputPinName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNode.h, строка 155 · prototype

```
FName UAvaPlaybackNode::GetInputPinName(int32 InputPinIndex) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836724)

<a id="sym-838410"></a>

## UAvaPlaybackNodePlayer::UAvaPlaybackNodePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 21 · prototype

```
UAvaPlaybackNodePlayer::UAvaPlaybackNodePlayer()
```

Вхождение вызова · строки 21–21

```
21 В теле другой функции вызывается UAvaPlaybackNodePlayer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-838411"></a>

## UAvaPlaybackNodePlayer::PostAllocateNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 23 · prototype

```
void UAvaPlaybackNodePlayer::PostAllocateNode()
```

[Разбор связанной реализации](symbols-0837.md#sym-836742)

<a id="sym-838412"></a>

## UAvaPlaybackNodePlayer::GetMinChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 25 · function

```
int32 UAvaPlaybackNodePlayer::GetMinChildNodes() const
```

AST · строки 25–25

```
25 Возвращает 1
```

<a id="sym-838413"></a>

## UAvaPlaybackNodePlayer::GetMaxChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 26 · function

```
int32 UAvaPlaybackNodePlayer::GetMaxChildNodes() const
```

AST · строки 26–26

```
26 Возвращает MaxAllowedChildNodes
```

<a id="sym-838414"></a>

## UAvaPlaybackNodePlayer::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 29 · prototype

```
void UAvaPlaybackNodePlayer::Tick(float DeltaTime,FAvaPlaybackChannelParameters & ChannelParameters)
```

[Разбор связанной реализации](symbols-0837.md#sym-836743)

Комментарий исходника

```
Channel Ticking
```

<a id="sym-838415"></a>

## UAvaPlaybackNodePlayer::TickEventFeed

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 32 · prototype

```
void UAvaPlaybackNodePlayer::TickEventFeed(float DeltaTime)
```

[Разбор связанной реализации](symbols-0837.md#sym-836745)

Комментарий исходника

```
Event Ticking
```

<a id="sym-838416"></a>

## UAvaPlaybackNodePlayer::ResetEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 33 · prototype

```
void UAvaPlaybackNodePlayer::ResetEvents()
```

[Разбор связанной реализации](symbols-0837.md#sym-836746)

<a id="sym-838417"></a>

## UAvaPlaybackNodePlayer::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 35 · prototype

```
FText UAvaPlaybackNodePlayer::GetNodeDisplayNameText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836747)

<a id="sym-838418"></a>

## UAvaPlaybackNodePlayer::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 36 · prototype

```
FText UAvaPlaybackNodePlayer::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836748)

<a id="sym-838419"></a>

## UAvaPlaybackNodePlayer::GetPreviewRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 39 · prototype

```
UTextureRenderTarget2D * UAvaPlaybackNodePlayer::GetPreviewRenderTarget() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836749)

<a id="sym-838420"></a>

## UAvaPlaybackNodePlayer::EditorDryRunGraphOnNodeRefresh

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 42 · function

```
bool UAvaPlaybackNodePlayer::EditorDryRunGraphOnNodeRefresh(FPropertyChangedEvent & PropertyChangedEvent) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-838421"></a>

## UAvaPlaybackNodePlayer::GetAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 45 · prototype

```
const FSoftObjectPath & UAvaPlaybackNodePlayer::GetAssetPath() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836750)

<a id="sym-838422"></a>

## UAvaPlaybackNodePlayer::GetAssetPtr

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 47 · function

```
FAvaSoftAssetPtr UAvaPlaybackNodePlayer::GetAssetPtr() const
```

Возвращает результат FAvaSoftAssetPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает FAvaSoftAssetPtr()
```

<a id="sym-838423"></a>

## UAvaPlaybackNodePlayer::GetLoadOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 49 · function

```
const FString & UAvaPlaybackNodePlayer::GetLoadOptions() const
```

Границы Ctags · строки 49–49

```
49 Возвращает LoadOptions
```

<a id="sym-838424"></a>

## UAvaPlaybackNodePlayer::GetLastTickChannelIndices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 52 · function

```
const TArray<int32> & UAvaPlaybackNodePlayer::GetLastTickChannelIndices() const
```

Границы Ctags · строки 52–52

```
52 Возвращает LastTickChannelIndices
```

<a id="sym-838425"></a>

## UAvaPlaybackNodePlayer::SetLoadOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodePlayer.h, строка 55 · prototype

```
void UAvaPlaybackNodePlayer::SetLoadOptions(const FString & InLoadOptions)
```

[Разбор связанной реализации](symbols-0837.md#sym-836751)

Комментарий исходника

```
Set current load options for the asset.
```

<a id="sym-838426"></a>

## UAvaPlaybackNodeRoot::PostAllocateNode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodeRoot.h, строка 19 · prototype

```
void UAvaPlaybackNodeRoot::PostAllocateNode()
```

[Разбор связанной реализации](symbols-0837.md#sym-836752)

<a id="sym-838427"></a>

## UAvaPlaybackNodeRoot::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodeRoot.h, строка 20 · prototype

```
void UAvaPlaybackNodeRoot::BeginDestroy()
```

[Разбор связанной реализации](symbols-0837.md#sym-836753)

<a id="sym-838428"></a>

## UAvaPlaybackNodeRoot::TickRoot

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodeRoot.h, строка 22 · prototype

```
void UAvaPlaybackNodeRoot::TickRoot(float InDeltaTime,TMap<FName,FAvaPlaybackChannelParameters> & OutPlaybackSettings)
```

[Разбор связанной реализации](symbols-0837.md#sym-836754)

<a id="sym-838429"></a>

## UAvaPlaybackNodeRoot::GetNodeDisplayNameText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodeRoot.h, строка 24 · prototype

```
FText UAvaPlaybackNodeRoot::GetNodeDisplayNameText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836755)

<a id="sym-838430"></a>

## UAvaPlaybackNodeRoot::GetNodeTooltipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodeRoot.h, строка 25 · prototype

```
FText UAvaPlaybackNodeRoot::GetNodeTooltipText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836756)

<a id="sym-838431"></a>

## UAvaPlaybackNodeRoot::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodeRoot.h, строка 27 · prototype

```
void UAvaPlaybackNodeRoot::OnBroadcastChanged(EAvaBroadcastChange InChange)
```

[Разбор связанной реализации](symbols-0837.md#sym-836757)

<a id="sym-838432"></a>

## UAvaPlaybackNodeRoot::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodeRoot.h, строка 28 · prototype

```
void UAvaPlaybackNodeRoot::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

[Разбор связанной реализации](symbols-0837.md#sym-836758)

<a id="sym-838433"></a>

## UAvaPlaybackNodeRoot::GetMinChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodeRoot.h, строка 30 · prototype

```
int32 UAvaPlaybackNodeRoot::GetMinChildNodes() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836759)

<a id="sym-838434"></a>

## UAvaPlaybackNodeRoot::GetMaxChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodeRoot.h, строка 31 · prototype

```
int32 UAvaPlaybackNodeRoot::GetMaxChildNodes() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836760)

<a id="sym-838435"></a>

## UAvaPlaybackNodeRoot::GetInputPinName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodeRoot.h, строка 34 · prototype

```
FName UAvaPlaybackNodeRoot::GetInputPinName(int32 InputPinIndex) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836761)

<a id="sym-838436"></a>

## UAvaPlaybackNodeRoot::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/AvaPlaybackNodeRoot.h, строка 37 · prototype

```
FName UAvaPlaybackNodeRoot::GetChannelName(int32 InChannelNameIndex) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836762)

<a id="sym-838437"></a>

## FAvaPlaybackAnimPlaySettings::FAvaPlaybackAnimPlaySettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/Actions/AvaPlaybackAnimations.h, строка 16 · function

```
FAvaPlaybackAnimPlaySettings::FAvaPlaybackAnimPlaySettings()
```

AST · строки 16–16

```
16 Инициализирует — : FAvaPlaybackAnimPlaySettings(NAME_None)
16 Пустое тело функции.
```

<a id="sym-838438"></a>

## FAvaPlaybackAnimPlaySettings::FAvaPlaybackAnimPlaySettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/Actions/AvaPlaybackAnimations.h, строка 17 · function

```
FAvaPlaybackAnimPlaySettings::FAvaPlaybackAnimPlaySettings(FName InAnimationName)
```

AST · строки 17–17

```
17 Инициализирует — : AnimationName(InAnimationName)
17 Пустое тело функции.
```

<a id="sym-838439"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/Actions/AvaPlaybackAnimations.h, строка 40 · function

```
uint32 GetTypeHash(const FAvaPlaybackAnimPlaySettings & InPlaySettings)
```

Возвращает результат GetTypeHash с аргументами InPlaySettings.AnimationName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–43

```
42 Возвращает GetTypeHash(InPlaySettings.AnimationName)
```

<a id="sym-838440"></a>

## FAvaPlaybackAnimPlaySettings::operator ==

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/Actions/AvaPlaybackAnimations.h, строка 45 · function

```
bool FAvaPlaybackAnimPlaySettings::operator ==(const FAvaPlaybackAnimPlaySettings & Other) const
```

Результат определяет оператор == для левого операнда AnimationName и правого операнда Other.AnimationName.

AST · строки 45–48

```
47 Возвращает AnimationName == Other.AnimationName
```

<a id="sym-838441"></a>

## FAvaPlaybackAnimPlaySettings::AsPlayParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/Actions/AvaPlaybackAnimations.h, строка 50 · function

```
FAvaSequencePlayParams FAvaPlaybackAnimPlaySettings::AsPlayParams() const
```

AST · строки 50–62

```
52 Объявляет — FAvaSequencePlayParams PlayParams;
54 Записывает в PlayParams.Start значение FAvaSequenceTime(StartAtTime)
55 Записывает в PlayParams.PlayMode значение PlayMode
57 Записывает в PlayParams.AdvancedSettings.PlaybackSpeed значение PlaybackSpeed
58 Записывает в PlayParams.AdvancedSettings.LoopCount значение LoopCount
59 Записывает в PlayParams.AdvancedSettings.bRestoreState значение bRestoreState
61 Возвращает PlayParams
```

<a id="sym-838442"></a>

## UAvaPlaybackNodeAction::GetNodeCategoryText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeAction.h, строка 19 · prototype

```
FText UAvaPlaybackNodeAction::GetNodeCategoryText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836792)

<a id="sym-838443"></a>

## UAvaPlaybackNodeAction::GetMinChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeAction.h, строка 21 · function

```
int32 UAvaPlaybackNodeAction::GetMinChildNodes() const
```

AST · строки 21–21

```
21 Возвращает 1
```

<a id="sym-838444"></a>

## UAvaPlaybackNodeAction::GetMaxChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeAction.h, строка 22 · function

```
int32 UAvaPlaybackNodeAction::GetMaxChildNodes() const
```

AST · строки 22–22

```
22 Возвращает 1
```

<a id="sym-838445"></a>

## UAvaPlaybackNodeEvent::Tick

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeEvent.h, строка 21 · function

```
void UAvaPlaybackNodeEvent::Tick(float DeltaTime,FAvaPlaybackChannelParameters & ChannelParameters)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-838446"></a>

## UAvaPlaybackNodeEvent::TickEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeEvent.h, строка 24 · prototype

```
void UAvaPlaybackNodeEvent::TickEvent(float DeltaTime,FAvaPlaybackEventParameters & OutEventParameters)
```

[Разбор связанной реализации](symbols-0837.md#sym-836793)

<a id="sym-838447"></a>

## UAvaPlaybackNodeEvent::OnEventTriggered

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeEvent.h, строка 25 · function

```
void UAvaPlaybackNodeEvent::OnEventTriggered(const FAvaPlaybackEventParameters & InEventParameters)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-838448"></a>

## UAvaPlaybackNodeEvent::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeEvent.h, строка 26 · function

```
void UAvaPlaybackNodeEvent::Reset()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-838449"></a>

## UAvaPlaybackNodeFlow::GetNodeCategoryText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeFlow.h, строка 19 · prototype

```
FText UAvaPlaybackNodeFlow::GetNodeCategoryText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836794)

<a id="sym-838450"></a>

## UAvaPlaybackNodeFlow::GetMinChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeFlow.h, строка 21 · function

```
int32 UAvaPlaybackNodeFlow::GetMinChildNodes() const
```

AST · строки 21–21

```
21 Возвращает 1
```

<a id="sym-838451"></a>

## UAvaPlaybackNodeFlow::GetMaxChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeFlow.h, строка 22 · function

```
int32 UAvaPlaybackNodeFlow::GetMaxChildNodes() const
```

AST · строки 22–22

```
22 Возвращает 1
```

<a id="sym-838452"></a>

## UAvaPlaybackNodeTrigger::GetNodeCategoryText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeTrigger.h, строка 20 · prototype

```
FText UAvaPlaybackNodeTrigger::GetNodeCategoryText() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836795)

<a id="sym-838453"></a>

## UAvaPlaybackNodeTrigger::GetMinChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeTrigger.h, строка 22 · function

```
int32 UAvaPlaybackNodeTrigger::GetMinChildNodes() const
```

AST · строки 22–22

```
22 Возвращает 0
```

<a id="sym-838454"></a>

## UAvaPlaybackNodeTrigger::GetMaxChildNodes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeTrigger.h, строка 23 · function

```
int32 UAvaPlaybackNodeTrigger::GetMaxChildNodes() const
```

AST · строки 23–23

```
23 Возвращает 0
```

<a id="sym-838455"></a>

## UAvaPlaybackNodeTrigger::TriggerEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeTrigger.h, строка 25 · prototype

```
void UAvaPlaybackNodeTrigger::TriggerEvent()
```

[Разбор связанной реализации](symbols-0837.md#sym-836796)

<a id="sym-838456"></a>

## UAvaPlaybackNodeTrigger::Reset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeTrigger.h, строка 26 · prototype

```
void UAvaPlaybackNodeTrigger::Reset()
```

[Разбор связанной реализации](symbols-0837.md#sym-836797)

<a id="sym-838457"></a>

## UAvaPlaybackNodeTrigger::TickEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Playback/Nodes/Events/AvaPlaybackNodeTrigger.h, строка 27 · prototype

```
void UAvaPlaybackNodeTrigger::TickEvent(float DeltaTime,FAvaPlaybackEventParameters & OutEventParameters)
```

[Разбор связанной реализации](symbols-0837.md#sym-836798)

<a id="sym-838458"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 11 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogAvaRundown,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-838459"></a>

## FAvaRundownPageInsertPosition::FAvaRundownPageInsertPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 36 · function

```
FAvaRundownPageInsertPosition::FAvaRundownPageInsertPosition(int32 InAdjacentId=FAvaRundownPage::InvalidPageId,bool bInAddBelow=true)
```

AST · строки 36–36

```
36 Инициализирует — : AdjacentId(InAdjacentId), bAddBelow(bInAddBelow)
36 Пустое тело функции.
```

<a id="sym-838460"></a>

## FAvaRundownPageInsertPosition::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 38 · function

```
bool FAvaRundownPageInsertPosition::IsValid() const
```

Результат определяет оператор != для левого операнда AdjacentId и правого операнда FAvaRundownPage::InvalidPageId.

AST · строки 38–38

```
38 Возвращает AdjacentId != FAvaRundownPage::InvalidPageId
```

<a id="sym-838461"></a>

## FAvaRundownPageInsertPosition::IsAddAbove

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 40 · function

```
bool FAvaRundownPageInsertPosition::IsAddAbove() const
```

Возвращает результат применения оператора ! к bAddBelow.

AST · строки 40–40

```
40 Возвращает !bAddBelow
```

<a id="sym-838462"></a>

## FAvaRundownPageInsertPosition::IsAddBelow

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 42 · function

```
bool FAvaRundownPageInsertPosition::IsAddBelow() const
```

AST · строки 42–42

```
42 Возвращает bAddBelow
```

<a id="sym-838463"></a>

## FAvaRundownPageInsertPosition::ConditionalUpdateAdjacentId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 45 · function

```
void FAvaRundownPageInsertPosition::ConditionalUpdateAdjacentId(int32 InNewAdjacentId)
```

AST · строки 45–51

```
47 Если (IsValid())
49   Записывает в AdjacentId значение InNewAdjacentId
```

<a id="sym-838464"></a>

## FAvaRundownPageIdGeneratorParams::FAvaRundownPageIdGeneratorParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 71 · function

```
FAvaRundownPageIdGeneratorParams::FAvaRundownPageIdGeneratorParams(int32 InReferenceId=FAvaRundownPage::InvalidPageId,int32 InIncrement=1)
```

AST · строки 71–72

```
72 Инициализирует — : ReferenceId(InReferenceId), Increment(InIncrement)
72 Пустое тело функции.
```

<a id="sym-838465"></a>

## FAvaRundownPageIdGeneratorParams::FromInsertPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 75 · function

```
FAvaRundownPageIdGeneratorParams FAvaRundownPageIdGeneratorParams::FromInsertPosition(const FAvaRundownPageInsertPosition & InInsertPosition)
```

Возвращает результат FAvaRundownPageIdGeneratorParams с аргументами  InInsertPosition.AdjacentId, InInsertPosition.bAddBelow ? 1 : -1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–80

```
79 Возвращает FAvaRundownPageIdGeneratorParams( InInsertPosition.AdjacentId, InInsertPosition.bAddBelow ? 1 : -1)
```

<a id="sym-838466"></a>

## FAvaRundownPageIdGeneratorParams::FromInsertPositionOrSourceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 83 · function

```
FAvaRundownPageIdGeneratorParams FAvaRundownPageIdGeneratorParams::FromInsertPositionOrSourceId(int32 InSourceId,const FAvaRundownPageInsertPosition & InInsertPosition)
```

AST · строки 83–86

```
85 Возвращает InInsertPosition.IsValid() ? FromInsertPosition(InInsertPosition) : FAvaRundownPageIdGeneratorParams(InSourceId)
```

<a id="sym-838467"></a>

## FAvaRundownPageCollection::GetPageIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 111 · function

```
int32 FAvaRundownPageCollection::GetPageIndex(const int32 InPageId) const
```

AST · строки 111–119

```
113 Если (InPageId != FAvaRundownPage::InvalidPageId)
115   Объявляет — const int32* PageIndex = PageIndices.Find(InPageId);
116   Возвращает PageIndex ? *PageIndex : INDEX_NONE
118 Возвращает INDEX_NONE
```

<a id="sym-838468"></a>

## FAvaRundownPageCollection::Empty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 121 · prototype

```
void FAvaRundownPageCollection::Empty(UAvaRundown * InRundown,const FAvaRundownPageListReference & InPageListReference)
```

[Разбор связанной реализации](symbols-0837.md#sym-836904)

<a id="sym-838469"></a>

## FAvaRundownPageCollection::RefreshPageIndices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 124 · function

```
void FAvaRundownPageCollection::RefreshPageIndices()
```

AST · строки 124–131

```
126 Вызывает PageIndices.Empty(Pages.Num())
127 Цикл — for (int32 Index = 0; Index < Pages.Num(); ++Index)
129   Вызывает PageIndices.Add(Pages[Index].GetPageId(), Index)
```

<a id="sym-838470"></a>

## FAvaRundownPageCollection::PostInsertRefreshPageIndices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 134 · function

```
void FAvaRundownPageCollection::PostInsertRefreshPageIndices(const int32 InStartAtIndex)
```

AST · строки 134–140

```
136 Цикл — for (int32 Index = InStartAtIndex; Index < Pages.Num(); ++Index)
138   Вызывает PageIndices.Add(Pages[Index].GetPageId(), Index)
```

<a id="sym-838471"></a>

## FAvaRundownSubList::IsValid

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 159 · function

```
bool FAvaRundownSubList::IsValid() const
```

Возвращает результат Id.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 159–162

```
161 Возвращает Id.IsValid()
```

<a id="sym-838472"></a>

## UE::AvaRundown::IsPreviewPlayType

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 167 · function

```
bool UE::AvaRundown::IsPreviewPlayType(EAvaRundownPagePlayType InPlayType)
```

AST · строки 167–170

```
169 Возвращает InPlayType == EAvaRundownPagePlayType::PreviewFromStart || InPlayType == EAvaRundownPagePlayType::PreviewFromFrame
```

<a id="sym-838473"></a>

## FAvaRundownPageListPlaybackContextCollection::GetContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 196 · function

```
TSharedPtr<FAvaRundownPageListPlaybackContext> FAvaRundownPageListPlaybackContextCollection::GetContext(bool bInIsPreview,const FName & InPreviewChannelName) const
```

AST · строки 196–204

```
198 Если (bInIsPreview)
200   Объявляет — const TSharedPtr<FAvaRundownPageListPlaybackContext>* FoundContext = PreviewContexts.Find(InPreviewChannelName);
201   Возвращает FoundContext ? *FoundContext : TSharedPtr<FAvaRundownPageListPlaybackContext>()
203 Возвращает ProgramContext
```

<a id="sym-838474"></a>

## FAvaRundownPageListPlaybackContextCollection::GetOrCreateContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 206 · function

```
FAvaRundownPageListPlaybackContext & FAvaRundownPageListPlaybackContextCollection::GetOrCreateContext(bool bInIsPreview,const FName & InPreviewChannelName)
```

Границы Ctags · строки 206–210

```
208 Объявляет — const TSharedPtr<FAvaRundownPageListPlaybackContext> ExistingContext = GetContext(bInIsPreview, InPreviewChannelName);
209 Возвращает ExistingContext ? *ExistingContext : *CreateContext(bInIsPreview, InPreviewChannelName)
```

<a id="sym-838475"></a>

## FAvaRundownPageListPlaybackContextCollection::CreateContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 213 · function

```
TSharedPtr<FAvaRundownPageListPlaybackContext> FAvaRundownPageListPlaybackContextCollection::CreateContext(bool bInIsPreview,const FName & InPreviewChannelName)
```

AST · строки 213–223

```
215 Если (bInIsPreview)
217   Объявляет — TSharedPtr<FAvaRundownPageListPlaybackContext> NewPreviewContext = MakeShared<FAvaRundownPageListPlaybackContext>();
218   Вызывает PreviewContexts.Add(InPreviewChannelName, NewPreviewContext)
219   Возвращает NewPreviewContext
221 Записывает в ProgramContext значение MakeShared<FAvaRundownPageListPlaybackContext>()
222 Возвращает ProgramContext
```

<a id="sym-838476"></a>

## ENUM_CLASS_FLAGS

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 245 · prototype

```
ENUM_CLASS_FLAGS(EAvaRundownPageStopOptions)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-838477"></a>

## IAvaRundownPageLoadingManager::IAvaRundownPageLoadingManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 253 · prototype

```
IAvaRundownPageLoadingManager::IAvaRundownPageLoadingManager()
```

Явное объявление · строки 253–253

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838478"></a>

## IAvaRundownPageLoadingManager::~IAvaRundownPageLoadingManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 254 · prototype

```
IAvaRundownPageLoadingManager::~IAvaRundownPageLoadingManager()
```

Явное объявление · строки 254–254

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838479"></a>

## IAvaRundownPageLoadingManager::RequestLoadPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 256 · prototype

```
bool IAvaRundownPageLoadingManager::RequestLoadPage(int32 InPageId,bool bInIsPreview,const FName & InPreviewChannelName)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838480"></a>

## UAvaRundown::UAvaRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 301 · prototype

```
UAvaRundown::UAvaRundown()
```

[Разбор связанной реализации](symbols-0837.md#sym-836906)

<a id="sym-838481"></a>

## UAvaRundown::CreateSubListReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 308 · function

```
FAvaRundownPageListReference UAvaRundown::CreateSubListReference(const FGuid & InSubListId)
```

AST · строки 308–311

```
310 Возвращает {EAvaRundownPageListType::View, InSubListId}
```

<a id="sym-838482"></a>

## UAvaRundown::CreateSubListReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 313 · function

```
FAvaRundownPageListReference UAvaRundown::CreateSubListReference(const FAvaRundownSubList & InSubList)
```

Возвращает результат CreateSubListReference с аргументами InSubList.Id. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 313–316

```
315 Возвращает CreateSubListReference(InSubList.Id)
```

<a id="sym-838483"></a>

## UAvaRundown::IsPageIdUnique

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 319 · function

```
bool UAvaRundown::IsPageIdUnique(int32 InPageId) const
```

AST · строки 319–319

```
319 Возвращает !TemplatePages.PageIndices.Contains(InPageId) && !InstancedPages.PageIndices.Contains(InPageId)
```

<a id="sym-838484"></a>

## UAvaRundown::GenerateUniquePageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 320 · prototype

```
int32 UAvaRundown::GenerateUniquePageId(int32 InReferencePageId=FAvaRundownPage::InvalidPageId,int32 InIncrement=1) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836908)

<a id="sym-838485"></a>

## UAvaRundown::GenerateUniquePageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 321 · prototype

```
int32 UAvaRundown::GenerateUniquePageId(const FAvaRundownPageIdGeneratorParams & InParams) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836909)

<a id="sym-838486"></a>

## UAvaRundown::RefreshPageIndices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 324 · prototype

```
void UAvaRundown::RefreshPageIndices()
```

[Разбор связанной реализации](symbols-0837.md#sym-836910)

Комментарий исходника

```
Caches the Page's Id to its Index in the Pages Array
```

<a id="sym-838487"></a>

## UAvaRundown::RefreshSubListIndices

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 326 · prototype

```
void UAvaRundown::RefreshSubListIndices()
```

[Разбор связанной реализации](symbols-0837.md#sym-836911)

<a id="sym-838488"></a>

## UAvaRundown::BeginDestroy

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 333 · prototype

```
void UAvaRundown::BeginDestroy()
```

[Разбор связанной реализации](symbols-0837.md#sym-836914)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-838489"></a>

## UAvaRundown::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 334 · prototype

```
void UAvaRundown::PostLoad()
```

[Разбор связанной реализации](symbols-0837.md#sym-836915)

<a id="sym-838490"></a>

## UAvaRundown::PreEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 336 · prototype

```
void UAvaRundown::PreEditUndo()
```

[Разбор связанной реализации](symbols-0837.md#sym-836918)

<a id="sym-838491"></a>

## UAvaRundown::PostEditUndo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 337 · prototype

```
void UAvaRundown::PostEditUndo()
```

[Разбор связанной реализации](symbols-0837.md#sym-836919)

<a id="sym-838492"></a>

## UAvaRundown::OnCookEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 338 · prototype

```
void UAvaRundown::OnCookEvent(UE::Cook::ECookEvent InCookEvent,UE::Cook::FCookEventContext & InCookContext)
```

[Разбор связанной реализации](symbols-0837.md#sym-836920)

<a id="sym-838493"></a>

## UAvaRundown::IsEmpty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 343 · prototype

```
bool UAvaRundown::IsEmpty() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836922)

Комментарий исходника

```
Returns true if the rundown is empty, i.e. no pages and no templates.
```

<a id="sym-838494"></a>

## UAvaRundown::Empty

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 349 · prototype

```
bool UAvaRundown::Empty()
```

[Разбор связанной реализации](symbols-0837.md#sym-836923)

Комментарий исходника

```
Clear the rundown of all it's content.
@remark Will be prevented if the rundown is playing.
```

<a id="sym-838495"></a>

## UAvaRundown::AddTemplateInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 351 · prototype

```
int32 UAvaRundown::AddTemplateInternal(const FAvaRundownPageIdGeneratorParams & InIdGeneratorParams,const TFunctionRef<bool (FAvaRundownPage &)> InSetupTemplateFunction)
```

[Разбор связанной реализации](symbols-0837.md#sym-836924)

<a id="sym-838496"></a>

## UAvaRundown::AddTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 354 · prototype

```
int32 UAvaRundown::AddTemplate(const FAvaRundownPageIdGeneratorParams & InIdGeneratorParams=FAvaRundownPageIdGeneratorParams ())
```

[Разбор связанной реализации](symbols-0837.md#sym-836925)

Комментарий исходника

```
Add empty template.
```

<a id="sym-838497"></a>

## UAvaRundown::AddComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 360 · prototype

```
int32 UAvaRundown::AddComboTemplate(const TArray<int32> & InTemplateIds,const FAvaRundownPageIdGeneratorParams & InIdGeneratorParams=FAvaRundownPageIdGeneratorParams ())
```

[Разбор связанной реализации](symbols-0837.md#sym-836927)

Комментарий исходника

```
Creates a combination template which combines other templates.
@remark This function does not validate the templates, use ValidateTemplateIdsForComboTemplate independently.
```

<a id="sym-838498"></a>

## UAvaRundown::ValidateTemplateIdsForComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 372 · prototype

```
TArray<int32> UAvaRundown::ValidateTemplateIdsForComboTemplate(const TArray<int32> & InTemplateIds,FOutputDevice & InErrorLog)
```

[Разбор связанной реализации](symbols-0837.md#sym-836929)

Комментарий исходника

```
Combo Templates have specific requirement for the sub-templates.
This function validates a given list of templates to use as sub-templates for a combo template.
A combination template can only be created using transition logic templates that are on different
transition layers.

@param InTemplateIds Templates to validate.
@param InErrorLog Used to log the reasons for invalid templates. 
@return validated template Ids.
```

<a id="sym-838499"></a>

## UAvaRundown::AddTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 383 · prototype

```
TArray<int32> UAvaRundown::AddTemplates(const TArray<FAvaRundownPage> & InSourceTemplates)
```

[Разбор связанной реализации](symbols-0837.md#sym-836930)

Комментарий исходника

```
@brief Add templates from existing source.
@param InSourceTemplates Source template to add.
@return The new template Ids created.

For the id generation, it will attempt to reuse the source ids, but
in case of collision, new ids are generated with the positive increment
sequence search method.
```

<a id="sym-838500"></a>

## UAvaRundown::AddPagesFromTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 390 · prototype

```
TArray<int32> UAvaRundown::AddPagesFromTemplates(const TArray<int32> & InTemplateIds)
```

[Разбор связанной реализации](symbols-0837.md#sym-836931)

Комментарий исходника

```
@brief Create new pages in the page list for teh given template Ids.
@param InTemplateIds Templates to use for each page. A new page is created for each entry in that array.
@return The new page Ids created.
```

<a id="sym-838501"></a>

## UAvaRundown::AddPageFromTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 399 · prototype

```
int32 UAvaRundown::AddPageFromTemplate(int32 InTemplateId,const FAvaRundownPageIdGeneratorParams & InIdGeneratorParams=FAvaRundownPageIdGeneratorParams (),const FAvaRundownPageInsertPosition & InInsertAt=FAvaRundownPageInsertPosition ())
```

[Разбор связанной реализации](symbols-0837.md#sym-836932)

Комментарий исходника

```
@brief Creates a new page in the page list using the given template.
@param InTemplateId Reference to the template to use for that page.
@param InIdGeneratorParams Defines how the page id is going to be generated.
@param InInsertAt Specifies the insertion location in the page list (i.e. the index in the page list).
@return Returns the page Id of the created page.
```

<a id="sym-838502"></a>

## UAvaRundown::CanAddPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 401 · prototype

```
bool UAvaRundown::CanAddPage() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836933)

<a id="sym-838503"></a>

## UAvaRundown::CanChangePageOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 403 · prototype

```
bool UAvaRundown::CanChangePageOrder() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836934)

<a id="sym-838504"></a>

## UAvaRundown::ChangePageOrder

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 405 · prototype

```
bool UAvaRundown::ChangePageOrder(const FAvaRundownPageListReference & InPageListReference,const TArray<int32> & InPageIndices)
```

[Разбор связанной реализации](symbols-0837.md#sym-836935)

Комментарий исходника

```
Reorders the pages, swapping the old indices for the new ones.
```

<a id="sym-838505"></a>

## UAvaRundown::RemovePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 407 · prototype

```
bool UAvaRundown::RemovePage(int32 InPageId)
```

[Разбор связанной реализации](symbols-0837.md#sym-836936)

<a id="sym-838506"></a>

## UAvaRundown::CanRemovePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 408 · prototype

```
bool UAvaRundown::CanRemovePage(int32 InPageId) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836937)

<a id="sym-838507"></a>

## UAvaRundown::RemovePages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 411 · prototype

```
int32 UAvaRundown::RemovePages(const TArray<int32> & InPageIds)
```

[Разбор связанной реализации](symbols-0837.md#sym-836938)

Комментарий исходника

```
Remove all the Pages in the Array. Returns the number of Pages removed.
```

<a id="sym-838508"></a>

## UAvaRundown::CanRemovePages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 412 · prototype

```
bool UAvaRundown::CanRemovePages(const TArray<int32> & InPageIds) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836939)

<a id="sym-838509"></a>

## UAvaRundown::RenumberPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 414 · prototype

```
bool UAvaRundown::RenumberPageIds(const TArray<int32> & InPageIds,const FAvaRundownPageIdGeneratorParams & InIdParams)
```

[Разбор связанной реализации](symbols-0837.md#sym-836940)

<a id="sym-838510"></a>

## UAvaRundown::RenumberPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 415 · prototype

```
bool UAvaRundown::RenumberPageId(int32 InPageId,int32 InNewPageId)
```

[Разбор связанной реализации](symbols-0837.md#sym-836941)

<a id="sym-838511"></a>

## UAvaRundown::CanRenumberPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 416 · prototype

```
bool UAvaRundown::CanRenumberPageId(int32 InPageId) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836942)

<a id="sym-838512"></a>

## UAvaRundown::CanRenumberPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 417 · prototype

```
bool UAvaRundown::CanRenumberPageId(int32 InPageId,int32 InNewPageId) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836943)

<a id="sym-838513"></a>

## UAvaRundown::SetRemoteControlEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 419 · prototype

```
bool UAvaRundown::SetRemoteControlEntityValue(int32 InPageId,const FGuid & InId,const FAvaPlayableRemoteControlValue & InValue)
```

[Разбор связанной реализации](symbols-0837.md#sym-836944)

<a id="sym-838514"></a>

## UAvaRundown::SetRemoteControlControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 420 · prototype

```
bool UAvaRundown::SetRemoteControlControllerValue(int32 InPageId,const FGuid & InId,const FAvaPlayableRemoteControlValue & InValue)
```

[Разбор связанной реализации](symbols-0837.md#sym-836945)

<a id="sym-838515"></a>

## UAvaRundown::UpdateRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 421 · prototype

```
EAvaPlayableRemoteControlChanges UAvaRundown::UpdateRemoteControlValues(int32 InPageId,const FAvaPlayableRemoteControlValues & InRemoteControlValues,bool bInUpdateDefaults)
```

[Разбор связанной реализации](symbols-0837.md#sym-836946)

<a id="sym-838516"></a>

## UAvaRundown::ResetRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 423 · prototype

```
EAvaPlayableRemoteControlChanges UAvaRundown::ResetRemoteControlValues(int32 InPageId,bool bInUseTemplateValues,bool bInIsDefault)
```

[Разбор связанной реализации](symbols-0837.md#sym-836947)

<a id="sym-838517"></a>

## UAvaRundown::ResetRemoteControlControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 424 · prototype

```
EAvaPlayableRemoteControlChanges UAvaRundown::ResetRemoteControlControllerValue(int32 InPageId,const FGuid & InControllerId,bool bInUseTemplateValues,bool bInIsDefault)
```

[Разбор связанной реализации](symbols-0837.md#sym-836948)

<a id="sym-838518"></a>

## UAvaRundown::ResetRemoteControlEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 425 · prototype

```
EAvaPlayableRemoteControlChanges UAvaRundown::ResetRemoteControlEntityValue(int32 InPageId,const FGuid & InEntityId,bool bInUseTemplateValues,bool bInIsDefault)
```

[Разбор связанной реализации](symbols-0837.md#sym-836949)

<a id="sym-838519"></a>

## UAvaRundown::InvalidateManagedInstanceCacheForPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 427 · prototype

```
void UAvaRundown::InvalidateManagedInstanceCacheForPages(const TArray<int32> & InPageIds) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836950)

<a id="sym-838520"></a>

## UAvaRundown::UpdateAssetForPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 429 · prototype

```
void UAvaRundown::UpdateAssetForPages(const TArray<int32> & InPageIds,bool bInReimportPage)
```

[Разбор связанной реализации](symbols-0837.md#sym-836951)

<a id="sym-838521"></a>

## UAvaRundown::GetPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 431 · prototype

```
const FAvaRundownPage & UAvaRundown::GetPage(int32 InPageId) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836952)

<a id="sym-838522"></a>

## UAvaRundown::GetPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 432 · prototype

```
FAvaRundownPage & UAvaRundown::GetPage(int32 InPageId)
```

[Разбор связанной реализации](symbols-0837.md#sym-836953)

<a id="sym-838523"></a>

## UAvaRundown::GetTemplatePages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 433 · function

```
const FAvaRundownPageCollection & UAvaRundown::GetTemplatePages() const
```

Границы Ctags · строки 433–433

```
433 Возвращает TemplatePages
```

<a id="sym-838524"></a>

## UAvaRundown::GetInstancedPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 434 · function

```
const FAvaRundownPageCollection & UAvaRundown::GetInstancedPages() const
```

Границы Ctags · строки 434–434

```
434 Возвращает InstancedPages
```

<a id="sym-838525"></a>

## UAvaRundown::GetPageSafe

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 435 · function

```
const FAvaRundownPage & UAvaRundown::GetPageSafe(const UAvaRundown * InRundown,int32 InPageId)
```

Границы Ctags · строки 435–438

```
437 Возвращает InRundown ? InRundown->GetPage(InPageId) : FAvaRundownPage::NullPage
```

<a id="sym-838526"></a>

## UAvaRundown::GetNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 443 · prototype

```
const FAvaRundownPage & UAvaRundown::GetNextPage(int32 InPageId,const FAvaRundownPageListReference & InPageListReference) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836954)

Комментарий исходника

```
Gets the page following the page with the given page id in the given page list.
If the given page is not in the given list, the returned page is invalid.
```

<a id="sym-838527"></a>

## UAvaRundown::GetNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 449 · prototype

```
FAvaRundownPage & UAvaRundown::GetNextPage(int32 InPageId,const FAvaRundownPageListReference & InPageListReference)
```

[Разбор связанной реализации](symbols-0837.md#sym-836955)

Комментарий исходника

```
Gets the page following the page with the given page id in the given page list.
If the given page is not in the given list, the returned page is invalid.
```

<a id="sym-838528"></a>

## UAvaRundown::GetNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 452 · function

```
const FAvaRundownPage & UAvaRundown::GetNextPage(int32 InPageId) const
```

Возвращает результат GetNextPage с аргументами InPageId, ActivePageList. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 452–452

```
452 Возвращает GetNextPage(InPageId, ActivePageList)
```

<a id="sym-838529"></a>

## UAvaRundown::GetNextPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 455 · function

```
FAvaRundownPage & UAvaRundown::GetNextPage(int32 InPageId)
```

Возвращает результат GetNextPage с аргументами InPageId, ActivePageList. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 455–455

```
455 Возвращает GetNextPage(InPageId, ActivePageList)
```

<a id="sym-838530"></a>

## UAvaRundown::GetOnPageListChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 457 · function

```
FOnAvaRundownPageListChanged & UAvaRundown::GetOnPageListChanged()
```

Границы Ctags · строки 457–457

```
457 Возвращает OnPageListChanged
```

<a id="sym-838531"></a>

## UAvaRundown::GetOnPagesChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 458 · function

```
FOnAvaRundownPagesChanged & UAvaRundown::GetOnPagesChanged()
```

Границы Ctags · строки 458–458

```
458 Возвращает OnPagesChanged
```

<a id="sym-838532"></a>

## UAvaRundown::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 461 · prototype

```
UAvaRundown::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnCanClosePlaybackContext,const UAvaRundown *,bool &)
```

Явное объявление · строки 461–461

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnCanClosePlaybackContext,const UAvaRundown *,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-838533"></a>

## UAvaRundown::GetOnCanClosePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 462 · function

```
FOnCanClosePlaybackContext::RegistrationType & UAvaRundown::GetOnCanClosePlaybackContext() const
```

Границы Ctags · строки 462–462

```
462 Возвращает OnCanClosePlaybackContext
```

<a id="sym-838534"></a>

## UAvaRundown::InitializePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 470 · prototype

```
void UAvaRundown::InitializePlaybackContext()
```

[Разбор связанной реализации](symbols-0837.md#sym-836956)

Комментарий исходника

```
Since the playback context is part of the asset for now, there is an explicit call to initialize it.
This would be done by the editor (or server).
A future refactor will extract the rundown "player" functionality in another class and it will
be possible to create multiple instance of a rundown player for the same rundown.
```

<a id="sym-838535"></a>

## UAvaRundown::CanClosePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 475 · prototype

```
bool UAvaRundown::CanClosePlaybackContext() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836957)

Комментарий исходника

```
Determines if the playback context can be closed.
```

<a id="sym-838536"></a>

## UAvaRundown::ClosePlaybackContext

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 481 · prototype

```
void UAvaRundown::ClosePlaybackContext(bool bInStopAllPages)
```

[Разбор связанной реализации](symbols-0837.md#sym-836958)

Комментарий исходника

```
Similarly, when the editor is done, it can close the playback context. 
This will clean up the internal structures for playback and optionally stop all the pages.
```

<a id="sym-838537"></a>

## UAvaRundown::IsPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 486 · prototype

```
bool UAvaRundown::IsPlaying() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836959)

Комментарий исходника

```
Returns true if the any page is either playing or previewing.
```

<a id="sym-838538"></a>

## UAvaRundown::IsPagePreviewing

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 489 · prototype

```
bool UAvaRundown::IsPagePreviewing(int32 InPageId) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836960)

Комментарий исходника

```
Returns true if the page with the given page Id is being previewed (in any preview channel).
```

<a id="sym-838539"></a>

## UAvaRundown::IsPagePlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 492 · prototype

```
bool UAvaRundown::IsPagePlaying(int32 InPageId) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836962)

Комментарий исходника

```
Returns true if the page is playing in it's assigned program channel.
```

<a id="sym-838540"></a>

## UAvaRundown::IsPagePlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 494 · function

```
bool UAvaRundown::IsPagePlaying(const FAvaRundownPage & InPage) const
```

AST · строки 494–494

```
494 Возвращает IsPagePlaying(InPage.GetPageId())
```

<a id="sym-838541"></a>

## UAvaRundown::IsPagePlayingOrPreviewing

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 496 · prototype

```
bool UAvaRundown::IsPagePlayingOrPreviewing(int32 InPageId) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836964)

<a id="sym-838542"></a>

## UAvaRundown::UnloadPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 498 · prototype

```
bool UAvaRundown::UnloadPage(int32 InPageId,const FString & InChannelName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836966)

<a id="sym-838543"></a>

## UAvaRundown::LoadPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 510 · prototype

```
TArray<FLoadedInstanceInfo> UAvaRundown::LoadPage(int32 InPageId,bool bInPreview,const FName & InPreviewChannelName)
```

Комментарий исходника

```
@brief Preload the given page so it has an asset ready for playback.
@return UUIDs (and asset paths) of the playback instances that where loaded (or are scheduled for loading).
```

<a id="sym-838544"></a>

## UAvaRundown::PlayPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 520 · prototype

```
TArray<int32> UAvaRundown::PlayPages(const TArray<int32> & InPageIds,EAvaRundownPagePlayType InPlayType,EAvaRundownPagePlaySource InSource=EAvaRundownPagePlaySource::Default)
```

[Разбор связанной реализации](symbols-0837.md#sym-836970)

Комментарий исходника

```
@brief Start the playback of the asset defined in the given pages.
@remark If the play type is a preview, the default preview channel is used.
@param InPageIds Rundown's pages to play out.
@param InPlayType Either play on program or preview
@param InSource the source that requested to play pages
@return page Ids that where started.
```

<a id="sym-838545"></a>

## UAvaRundown::PlayPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 531 · prototype

```
TArray<int32> UAvaRundown::PlayPages(const TArray<int32> & InPageIds,EAvaRundownPagePlayType InPlayType,const FName & InPreviewChannelName,EAvaRundownPagePlaySource InSource=EAvaRundownPagePlaySource::Default)
```

[Разбор связанной реализации](symbols-0837.md#sym-836971)

Комментарий исходника

```
@brief Start the playback of the asset defined in the given pages.
@remark If the play type is a preview, the given preview channel is used.
@param InPageIds Rundown's pages to play out.
@param InPlayType Either play on program or preview
@param InPreviewChannelName Channel to use for preview. Only used if play type is preview.
@param InSource the source that requested to play pages
@return page Ids that where started.
```

<a id="sym-838546"></a>

## UAvaRundown::PlayPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 533 · prototype

```
bool UAvaRundown::PlayPage(int32 InPageId,EAvaRundownPagePlayType InPlayType,EAvaRundownPagePlaySource InSource=EAvaRundownPagePlaySource::Default)
```

[Разбор связанной реализации](symbols-0837.md#sym-836972)

<a id="sym-838547"></a>

## UAvaRundown::PlayPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 534 · prototype

```
bool UAvaRundown::PlayPage(int32 InPageId,EAvaRundownPagePlayType InPlayType,const FName & InPreviewChannelName,EAvaRundownPagePlaySource InSource=EAvaRundownPagePlaySource::Default)
```

[Разбор связанной реализации](symbols-0837.md#sym-836973)

<a id="sym-838548"></a>

## UAvaRundown::CanPlayPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 536 · prototype

```
bool UAvaRundown::CanPlayPage(int32 InPageId,bool bInPreview) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836976)

<a id="sym-838549"></a>

## UAvaRundown::CanPlayPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 537 · prototype

```
bool UAvaRundown::CanPlayPage(int32 InPageId,bool bInPreview,const FName & InPreviewChannelName,FString * OutFailureReason) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836977)

<a id="sym-838550"></a>

## UAvaRundown::StopPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 539 · prototype

```
TArray<int32> UAvaRundown::StopPages(const TArray<int32> & InPageIds,EAvaRundownPageStopOptions InOptions,bool bInPreview)
```

[Разбор связанной реализации](symbols-0837.md#sym-836979)

<a id="sym-838551"></a>

## UAvaRundown::StopPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 540 · prototype

```
TArray<int32> UAvaRundown::StopPages(const TArray<int32> & InPageIds,EAvaRundownPageStopOptions InOptions,bool bInPreview,const FName & InPreviewChannelName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836980)

<a id="sym-838552"></a>

## UAvaRundown::StopPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 542 · function

```
bool UAvaRundown::StopPage(int32 InPageId,EAvaRundownPageStopOptions InOptions,bool bInPreview)
```

AST · строки 542–542

```
542 Возвращает !StopPages({InPageId}, InOptions, bInPreview).IsEmpty()
```

<a id="sym-838553"></a>

## UAvaRundown::StopPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 543 · function

```
bool UAvaRundown::StopPage(int32 InPageId,EAvaRundownPageStopOptions InOptions,bool bInPreview,const FName & InPreviewChannelName)
```

AST · строки 543–543

```
543 Возвращает !StopPages({InPageId}, InOptions, bInPreview, InPreviewChannelName).IsEmpty()
```

<a id="sym-838554"></a>

## UAvaRundown::CanStopPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 545 · prototype

```
bool UAvaRundown::CanStopPage(int32 InPageId,EAvaRundownPageStopOptions InOptions,bool bInPreview) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836981)

<a id="sym-838555"></a>

## UAvaRundown::CanStopPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 546 · prototype

```
bool UAvaRundown::CanStopPage(int32 InPageId,EAvaRundownPageStopOptions InOptions,bool bInPreview,const FName & InPreviewChannelName,FString * OutFailureReason) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836982)

<a id="sym-838556"></a>

## UAvaRundown::StopLayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 554 · prototype

```
TArray<int32> UAvaRundown::StopLayers(FName InChannelName,const TArray<FAvaTagHandle> & InLayers,EAvaRundownPageStopOptions InOptions)
```

[Разбор связанной реализации](symbols-0837.md#sym-836983)

Комментарий исходника

```
Stop the layers of a given channel.
If using transition, it will produce a special transition that has only kick out layers.

returns the pages that will be affected (totally or partially stopped).
```

<a id="sym-838557"></a>

## UAvaRundown::CanStopLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 557 · prototype

```
bool UAvaRundown::CanStopLayer(FName InChannelName,const FAvaTagHandle & InLayer) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836985)

Комментарий исходника

```
Determines if a given layer has something playing that can be stopped.
```

<a id="sym-838558"></a>

## UAvaRundown::StopChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 559 · prototype

```
bool UAvaRundown::StopChannel(const FString & InChannelName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836987)

<a id="sym-838559"></a>

## UAvaRundown::CanStopChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 560 · prototype

```
bool UAvaRundown::CanStopChannel(const FString & InChannelName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836988)

<a id="sym-838560"></a>

## UAvaRundown::ContinuePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 562 · prototype

```
bool UAvaRundown::ContinuePage(int32 InPageId,bool bInPreview)
```

[Разбор связанной реализации](symbols-0837.md#sym-836989)

<a id="sym-838561"></a>

## UAvaRundown::ContinuePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 563 · prototype

```
bool UAvaRundown::ContinuePage(int32 InPageId,bool bInPreview,const FName & InPreviewChannelName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836990)

<a id="sym-838562"></a>

## UAvaRundown::CanContinuePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 565 · prototype

```
bool UAvaRundown::CanContinuePage(int32 InPageId,bool bInPreview) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836991)

<a id="sym-838563"></a>

## UAvaRundown::CanContinuePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 566 · prototype

```
bool UAvaRundown::CanContinuePage(int32 InPageId,bool bInPreview,const FName & InPreviewChannelName) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836992)

<a id="sym-838564"></a>

## UAvaRundown::RestorePlaySubPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 569 · prototype

```
bool UAvaRundown::RestorePlaySubPage(int32 InPageId,int32 InSubPageIndex,const FGuid & InExistingInstanceId,bool bInIsPreview,const FName & InPreviewChannelName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836974)

Комментарий исходника

```
Used to reconcile playing state with a remote playback if connection was lost.
```

<a id="sym-838565"></a>

## UAvaRundown::AddSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 571 · prototype

```
FAvaRundownPageListReference UAvaRundown::AddSubList()
```

[Разбор связанной реализации](symbols-0837.md#sym-836993)

<a id="sym-838566"></a>

## UAvaRundown::RemoveSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 573 · prototype

```
bool UAvaRundown::RemoveSubList(const FAvaRundownPageListReference & InPageListReference)
```

[Разбор связанной реализации](symbols-0837.md#sym-836994)

<a id="sym-838567"></a>

## UAvaRundown::RenameSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 575 · prototype

```
bool UAvaRundown::RenameSubList(const FAvaRundownPageListReference & InPageListReference,const FText & InNewName)
```

[Разбор связанной реализации](symbols-0837.md#sym-836995)

<a id="sym-838568"></a>

## UAvaRundown::GetPlayingPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 581 · prototype

```
TArray<int32> UAvaRundown::GetPlayingPageIds(const FName InProgramChannelName=NAME_None) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836996)

Комментарий исходника

```
Return the current playing Page Ids on the specified program channel.
If program channel is none, returns all playing pages on all program channels.
```

<a id="sym-838569"></a>

## UAvaRundown::GetPreviewingPageIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 587 · prototype

```
TArray<int32> UAvaRundown::GetPreviewingPageIds(const FName InPreviewChannelName=NAME_None) const
```

[Разбор связанной реализации](symbols-0837.md#sym-836997)

Комментарий исходника

```
Return the current previewing Page Ids on the specified preview channel.
If preview channel is none, returns all previewing pages on all channels.
```

<a id="sym-838570"></a>

## UAvaRundown::GetActivePageListReference

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 589 · function

```
const FAvaRundownPageListReference & UAvaRundown::GetActivePageListReference() const
```

Границы Ctags · строки 589–589

```
589 Возвращает ActivePageList
```

<a id="sym-838571"></a>

## UAvaRundown::SetActivePageList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 591 · prototype

```
bool UAvaRundown::SetActivePageList(const FAvaRundownPageListReference & InPageListReference)
```

[Разбор связанной реализации](symbols-0837.md#sym-836998)

<a id="sym-838572"></a>

## UAvaRundown::HasActiveSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 594 · prototype

```
bool UAvaRundown::HasActiveSubList() const
```

[Разбор связанной реализации](symbols-0837.md#sym-836999)

Комментарий исходника

```
Returns true only if a sub list, not the main list, is active.
```

<a id="sym-838573"></a>

## UAvaRundown::GetActiveSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 596 · function

```
const FAvaRundownSubList & UAvaRundown::GetActiveSubList() const
```

Возвращает результат GetSubList с аргументами ActivePageList.SubListId. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 596–596

```
596 Возвращает GetSubList(ActivePageList.SubListId)
```

<a id="sym-838574"></a>

## UAvaRundown::GetActiveSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 597 · function

```
FAvaRundownSubList & UAvaRundown::GetActiveSubList()
```

Возвращает результат GetSubList с аргументами ActivePageList.SubListId. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 597–597

```
597 Возвращает GetSubList(ActivePageList.SubListId)
```

<a id="sym-838575"></a>

## UAvaRundown::GetSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 599 · prototype

```
const FAvaRundownSubList & UAvaRundown::GetSubList(int32 InSubListIndex) const
```

[Разбор связанной реализации](symbols-0837.md#sym-837000)

<a id="sym-838576"></a>

## UAvaRundown::GetSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 600 · prototype

```
FAvaRundownSubList & UAvaRundown::GetSubList(int32 InSubListIndex)
```

[Разбор связанной реализации](symbols-0838.md#sym-837001)

<a id="sym-838577"></a>

## UAvaRundown::GetSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 602 · prototype

```
const FAvaRundownSubList & UAvaRundown::GetSubList(const FGuid & InSubListId) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837002)

<a id="sym-838578"></a>

## UAvaRundown::GetSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 603 · prototype

```
FAvaRundownSubList & UAvaRundown::GetSubList(const FGuid & InSubListId)
```

[Разбор связанной реализации](symbols-0838.md#sym-837003)

<a id="sym-838579"></a>

## UAvaRundown::GetSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 605 · function

```
const FAvaRundownSubList & UAvaRundown::GetSubList(const FAvaRundownPageListReference & InPageListReference) const
```

Границы Ctags · строки 605–608

```
607 Возвращает InPageListReference.Type == EAvaRundownPageListType::View ? GetSubList(InPageListReference.SubListId) : InvalidSubList
```

<a id="sym-838580"></a>

## UAvaRundown::GetSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 610 · function

```
FAvaRundownSubList & UAvaRundown::GetSubList(const FAvaRundownPageListReference & InPageListReference)
```

Границы Ctags · строки 610–613

```
612 Возвращает InPageListReference.Type == EAvaRundownPageListType::View ? GetSubList(InPageListReference.SubListId) : InvalidSubListMutable
```

<a id="sym-838581"></a>

## UAvaRundown::GetSubListIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 615 · prototype

```
int32 UAvaRundown::GetSubListIndex(const FAvaRundownSubList & InSubList) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837004)

<a id="sym-838582"></a>

## UAvaRundown::IsValidSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 617 · prototype

```
bool UAvaRundown::IsValidSubList(const FAvaRundownPageListReference & InPageListReference) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837005)

<a id="sym-838583"></a>

## UAvaRundown::GetSubLists

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 619 · function

```
const TArray<FAvaRundownSubList> & UAvaRundown::GetSubLists() const
```

Границы Ctags · строки 619–619

```
619 Возвращает SubLists
```

<a id="sym-838584"></a>

## UAvaRundown::AddPageToSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 621 · prototype

```
bool UAvaRundown::AddPageToSubList(const FAvaRundownPageListReference & InPageListReference,int32 InPageId,const FAvaRundownPageInsertPosition & InInsertPosition=FAvaRundownPageInsertPosition ())
```

[Разбор связанной реализации](symbols-0838.md#sym-837006)

<a id="sym-838585"></a>

## UAvaRundown::AddPagesToSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 622 · prototype

```
bool UAvaRundown::AddPagesToSubList(const FAvaRundownPageListReference & InPageListReference,const TArray<int32> & InPages)
```

[Разбор связанной реализации](symbols-0838.md#sym-837007)

<a id="sym-838586"></a>

## UAvaRundown::RemovePagesFromSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 624 · prototype

```
int32 UAvaRundown::RemovePagesFromSubList(const FAvaRundownPageListReference & InPageListReference,const TArray<int32> & InPages)
```

[Разбор связанной реализации](symbols-0838.md#sym-837008)

<a id="sym-838587"></a>

## UAvaRundown::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 626 · function

```
UAvaRundown::DECLARE_MULTICAST_DELEGATE(FOnActiveListChanged)
```

Границы Ctags · строки 626–627

```
627 Возвращает OnActiveListChanged
```

<a id="sym-838588"></a>

## UAvaRundown::GetPreviewRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 629 · function

```
UTextureRenderTarget2D * UAvaRundown::GetPreviewRenderTarget() const
```

AST · строки 629–629

```
629 Возвращает GetPreviewRenderTarget(GetDefaultPreviewChannelName())
```

<a id="sym-838589"></a>

## UAvaRundown::GetPreviewRenderTarget

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 630 · prototype

```
UTextureRenderTarget2D * UAvaRundown::GetPreviewRenderTarget(const FName & InPreviewChannel) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837011)

<a id="sym-838590"></a>

## UAvaRundown::GetDefaultPreviewChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 633 · prototype

```
FName UAvaRundown::GetDefaultPreviewChannelName()
```

[Разбор связанной реализации](symbols-0838.md#sym-837012)

Комментарий исходника

```
Returns the currently selected preview channel (from the settings).
```

<a id="sym-838591"></a>

## UAvaRundown::OnParentWordBeginTearDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 636 · prototype

```
void UAvaRundown::OnParentWordBeginTearDown()
```

[Разбор связанной реализации](symbols-0838.md#sym-837013)

Комментарий исходника

```
Clean up playing status on a system tear down.
```

<a id="sym-838592"></a>

## UAvaRundown::PushRuntimeRemoteControlEvents

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 649 · prototype

```
bool UAvaRundown::PushRuntimeRemoteControlEvents(TConstArrayView<FGuid> InControllerIds,int32 InPageId,bool bInPushToProgram,bool bInPushToPreview,FName InPreviewChannelName=NAME_None)
```

[Разбор связанной реализации](symbols-0838.md#sym-837015)

Комментарий исходника

```
Push an RC event on the given controllers for the given page.
The propagation to channels in determined by rundown settings.

@param InControllerIds List of rc controller ids that should be triggered.
@param InPageId Page id these events apply to.
@param bInPushToProgram if true, the command will be pushed to page's program channel (if currently playing).
@param bInPushToPreview if true, the command will be pushed to preview channel(s).
@param InPreviewChannelName Allow to specify a specific preview channel to push to. If left none, will push to all preview channel this page is playing in.
@return true if the event command was pushed to the corresponding playback instance.
```

<a id="sym-838593"></a>

## UAvaRundown::PushRuntimeRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 655 · prototype

```
bool UAvaRundown::PushRuntimeRemoteControlValues(int32 InPageId,bool bInIsPreview,const FName & InPreviewChannelName=NAME_None) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837016)

Комментарий исходника

```
Push the page's RC values to the runtime playback instances.
@remark If updating preview, will update all preview channels by default.
```

<a id="sym-838594"></a>

## UAvaRundown::NotifyPageRemoteControlValueChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 657 · prototype

```
void UAvaRundown::NotifyPageRemoteControlValueChanged(int32 InPageId,EAvaPlayableRemoteControlChanges InRemoteControlChanges)
```

[Разбор связанной реализации](symbols-0838.md#sym-837017)

<a id="sym-838595"></a>

## UAvaRundown::NotifyPageStopped

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 659 · function

```
void UAvaRundown::NotifyPageStopped(int32 InPageId) const
```

AST · строки 659–662

```
661 Вызывает OnPagesChanged.Broadcast(this, GetPage(InPageId), EAvaRundownPageChanges::Status)
```

<a id="sym-838596"></a>

## UAvaRundown::NotifyPageSequenceFinished

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 664 · function

```
void UAvaRundown::NotifyPageSequenceFinished(int32 InPageId)
```

AST · строки 664–667

```
666 Вызывает OnPagesChanged.Broadcast(this, GetPage(InPageId), EAvaRundownPageChanges::Status)
```

<a id="sym-838597"></a>

## UAvaRundown::NotifyPIEEnded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 670 · prototype

```
void UAvaRundown::NotifyPIEEnded(const bool)
```

[Разбор связанной реализации](symbols-0838.md#sym-837018)

<a id="sym-838598"></a>

## UAvaRundown::GetPlaybackManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 673 · prototype

```
FAvaPlaybackManager & UAvaRundown::GetPlaybackManager() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837019)

<a id="sym-838599"></a>

## UAvaRundown::GetPageLoadingManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 676 · function

```
IAvaRundownPageLoadingManager & UAvaRundown::GetPageLoadingManager()
```

Границы Ctags · строки 676–679

```
678 Возвращает PageLoadingManager ? *PageLoadingManager : MakePageLoadingManager()
```

<a id="sym-838600"></a>

## UAvaRundown::AddPageFromTemplateInternal

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 682 · prototype

```
int32 UAvaRundown::AddPageFromTemplateInternal(int32 InTemplateId,const FAvaRundownPageIdGeneratorParams & InIdGeneratorParams=FAvaRundownPageIdGeneratorParams (),const FAvaRundownPageInsertPosition & InInsertAt=FAvaRundownPageInsertPosition ())
```

[Разбор связанной реализации](symbols-0838.md#sym-837020)

<a id="sym-838601"></a>

## UAvaRundown::InitializePage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 684 · prototype

```
void UAvaRundown::InitializePage(FAvaRundownPage & InOutPage,int32 InPageId,int32 InTemplateId) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837021)

<a id="sym-838602"></a>

## UAvaRundown::IsChannelTypeCompatibleForRequest

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 690 · prototype

```
bool UAvaRundown::IsChannelTypeCompatibleForRequest(const FAvaRundownPage & InSelectedPage,bool bInIsPreview,const FName & InPreviewChannelName,FString * OutFailureReason) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837022)

Комментарий исходника

```
Returns true if the selected page can play on the given channel.
This enforces that the channel type (program or preview) is compatible with the requested operation.
```

<a id="sym-838603"></a>

## UAvaRundown::OnPlayPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 693 · prototype

```
void UAvaRundown::OnPlayPages(const TArray<int32> & InPlayedPageIds,EAvaRundownPagePlayType InPlayType,FName InPreviewChannelName,EAvaRundownPagePlaySource InSource)
```

[Разбор связанной реализации](symbols-0838.md#sym-837023)

<a id="sym-838604"></a>

## UAvaRundown::MakePageLoadingManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 695 · prototype

```
IAvaRundownPageLoadingManager & UAvaRundown::MakePageLoadingManager()
```

[Разбор связанной реализации](symbols-0838.md#sym-837027)

<a id="sym-838605"></a>

## UAvaRundown::PlayPageWithTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 697 · prototype

```
bool UAvaRundown::PlayPageWithTransition(FAvaRundownPageTransitionBuilder & InBuilder,const FAvaRundownPage & InPage,EAvaRundownPagePlayType InPlayType,bool bInIsPreview,const FName & InPreviewChannelName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837031)

<a id="sym-838606"></a>

## UAvaRundown::StopPageNoTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 698 · prototype

```
bool UAvaRundown::StopPageNoTransition(const FAvaRundownPage & InPage,bool bInPreview,const FName & InPreviewChannelName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837033)

<a id="sym-838607"></a>

## UAvaRundown::StopPageWithTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 699 · prototype

```
bool UAvaRundown::StopPageWithTransition(FAvaRundownPageTransitionBuilder & InBuilder,const FAvaRundownPage & InPage,bool bInPreview,const FName & InPreviewChannelName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837034)

<a id="sym-838608"></a>

## UAvaRundown::GetNextFromPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 701 · prototype

```
const FAvaRundownPage & UAvaRundown::GetNextFromPages(const TArray<FAvaRundownPage> & InPages,int32 InStartingIndex) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837035)

<a id="sym-838609"></a>

## UAvaRundown::GetNextFromPages

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 702 · prototype

```
FAvaRundownPage & UAvaRundown::GetNextFromPages(TArray<FAvaRundownPage> & InPages,int32 InStartingIndex) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837036)

<a id="sym-838610"></a>

## UAvaRundown::GetNextFromSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 704 · prototype

```
const FAvaRundownPage & UAvaRundown::GetNextFromSubList(const TArray<int32> & InSubListIds,int32 InStartingIndex) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837037)

<a id="sym-838611"></a>

## UAvaRundown::GetNextFromSubList

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 705 · prototype

```
FAvaRundownPage & UAvaRundown::GetNextFromSubList(const TArray<int32> & InSubListIds,int32 InStartingIndex)
```

[Разбор связанной реализации](symbols-0838.md#sym-837038)

<a id="sym-838612"></a>

## UAvaRundown::AddPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 748 · prototype

```
void UAvaRundown::AddPagePlayer(UAvaRundownPagePlayer * InPagePlayer)
```

[Разбор связанной реализации](symbols-0838.md#sym-837026)

<a id="sym-838613"></a>

## UAvaRundown::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 751 · prototype

```
UAvaRundown::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPagePlayerEvent,UAvaRundown *,UAvaRundownPagePlayer *)
```

Явное объявление · строки 751–751

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPagePlayerEvent,UAvaRundown *,UAvaRundownPagePlayer *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-838614"></a>

## UAvaRundown::GetOnPagePlayerAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 763 · function

```
FOnPagePlayerEvent & UAvaRundown::GetOnPagePlayerAdded()
```

Границы Ctags · строки 763–763

```
763 Возвращает OnPagePlayerAdded
```

<a id="sym-838615"></a>

## UAvaRundown::GetOnPagePlayerRemoving

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 764 · function

```
FOnPagePlayerEvent & UAvaRundown::GetOnPagePlayerRemoving()
```

Границы Ctags · строки 764–764

```
764 Возвращает OnPagePlayerRemoving
```

<a id="sym-838616"></a>

## UAvaRundown::DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 766 · prototype

```
UAvaRundown::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnPageTransitionEvent,UAvaRundown *,UAvaRundownPageTransition *)
```

Явное объявление · строки 766–766

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPageTransitionEvent,UAvaRundown *,UAvaRundownPageTransition *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-838617"></a>

## UAvaRundown::GetOnPageTransitionAdded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 778 · function

```
FOnPageTransitionEvent & UAvaRundown::GetOnPageTransitionAdded()
```

Границы Ctags · строки 778–778

```
778 Возвращает OnPageTransitionAdded
```

<a id="sym-838618"></a>

## UAvaRundown::GetOnPageTransitionRemoving

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 779 · function

```
FOnPageTransitionEvent & UAvaRundown::GetOnPageTransitionRemoving()
```

Границы Ctags · строки 779–779

```
779 Возвращает OnPageTransitionRemoving
```

<a id="sym-838619"></a>

## UAvaRundown::AddPageTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 781 · function

```
void UAvaRundown::AddPageTransition(UAvaRundownPageTransition * InPageTransition)
```

AST · строки 781–785

```
783 Вызывает PageTransitions.Add(InPageTransition)
784 Вызывает OnPageTransitionAdded.Broadcast(this, InPageTransition)
```

<a id="sym-838620"></a>

## UAvaRundown::RemovePageTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 787 · function

```
void UAvaRundown::RemovePageTransition(UAvaRundownPageTransition * InPageTransition)
```

AST · строки 787–791

```
789 Вызывает OnPageTransitionRemoving.Broadcast(this, InPageTransition)
790 Вызывает PageTransitions.Remove(InPageTransition)
```

<a id="sym-838621"></a>

## UAvaRundown::GetPageTransition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 793 · prototype

```
UAvaRundownPageTransition * UAvaRundown::GetPageTransition(const FGuid & InTransitionId) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837039)

<a id="sym-838622"></a>

## UAvaRundown::CanStartTransitionForPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 795 · prototype

```
bool UAvaRundown::CanStartTransitionForPage(const FAvaRundownPage & InPage,bool bInIsPreview,const FName & InPreviewChannelName,FString * OutFailureReason) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837040)

<a id="sym-838623"></a>

## UAvaRundown::StopPageTransitionsForPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 801 · prototype

```
int32 UAvaRundown::StopPageTransitionsForPage(const FAvaRundownPage & InPage,bool bInIsPreview,const FName & InPreviewChannelName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837041)

Комментарий исходника

```
Stop transitions involving the given page playing in the specified channel.
@return number of transitions stopped.
```

<a id="sym-838624"></a>

## UAvaRundown::StopPageTransitionsForChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 807 · prototype

```
int32 UAvaRundown::StopPageTransitionsForChannel(const FName InChannelName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837042)

Комментарий исходника

```
Stop all current transitions in the specified channel.
@return number of transitions stopped.
```

<a id="sym-838625"></a>

## UAvaRundown::StopPageTransitionsByPredicate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 813 · prototype

```
int32 UAvaRundown::StopPageTransitionsByPredicate(TFunctionRef<bool (UAvaRundownPageTransition *)> InPredicate)
```

[Разбор связанной реализации](symbols-0838.md#sym-837044)

Комментарий исходника

```
Stop transitions that return true for the given predicate.
@return number of transitions stopped.
```

<a id="sym-838626"></a>

## UAvaRundown::GetPagePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 815 · function

```
const TArray<TObjectPtr<UAvaRundownPagePlayer>> & UAvaRundown::GetPagePlayers() const
```

Границы Ctags · строки 815–815

```
815 Возвращает PagePlayers
```

<a id="sym-838627"></a>

## UAvaRundown::FindPlayerForProgramPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 817 · prototype

```
UAvaRundownPagePlayer * UAvaRundown::FindPlayerForProgramPage(int32 InPageId) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837045)

<a id="sym-838628"></a>

## UAvaRundown::FindPlayerForPreviewPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 819 · prototype

```
UAvaRundownPagePlayer * UAvaRundown::FindPlayerForPreviewPage(int32 InPageId,const FName & InPreviewChannelFName) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837047)

<a id="sym-838629"></a>

## UAvaRundown::FindPlayerForPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 821 · function

```
UAvaRundownPagePlayer * UAvaRundown::FindPlayerForPage(int32 InPageId,bool bInIsPreview,const FName & InPreviewChannelName) const
```

AST · строки 821–824

```
823 Возвращает bInIsPreview ? FindPlayerForPreviewPage(InPageId, InPreviewChannelName) : FindPlayerForProgramPage(InPageId)
```

<a id="sym-838630"></a>

## UAvaRundown::FindPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 827 · prototype

```
UAvaRundownPagePlayer * UAvaRundown::FindPagePlayer(int32 InPageId,FName InChannelName) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837049)

Комментарий исходника

```
Finds the page player for the given pageId and channel name.
```

<a id="sym-838631"></a>

## UAvaRundown::RemoveStoppedPagePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 829 · prototype

```
void UAvaRundown::RemoveStoppedPagePlayers()
```

[Разбор связанной реализации](symbols-0838.md#sym-837051)

<a id="sym-838632"></a>

## UAvaRundown::GetPageListPlaybackContextCollection

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 831 · function

```
FAvaRundownPageListPlaybackContextCollection * UAvaRundown::GetPageListPlaybackContextCollection() const
```

Возвращает результат PageListPlaybackContextCollection.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 831–834

```
833 Возвращает PageListPlaybackContextCollection.Get()
```

<a id="sym-838633"></a>

## UAvaRundown::GetOrCreatePageListPlaybackContextCollection

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundown.h, строка 836 · function

```
FAvaRundownPageListPlaybackContextCollection & UAvaRundown::GetOrCreatePageListPlaybackContextCollection()
```

Границы Ctags · строки 836–844

```
838 Если (!PageListPlaybackContextCollection.IsValid())
840   Записывает в PageListPlaybackContextCollection значение MakeUnique<FAvaRundownPageListPlaybackContextCollection>()
842 Вызывает check(PageListPlaybackContextCollection.IsValid())
843 Возвращает *PageListPlaybackContextCollection
```

<a id="sym-838634"></a>

## UAvaRundownMacroCollection::HasBindingFor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownMacroCollection.h, строка 52 · prototype

```
bool UAvaRundownMacroCollection::HasBindingFor(const FInputChord & InInputChord) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837069)

<a id="sym-838635"></a>

## UAvaRundownMacroCollection::ForEachBinding

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownMacroCollection.h, строка 54 · prototype

```
int32 UAvaRundownMacroCollection::ForEachBinding(const FInputChord & InInputChord,TFunctionRef<bool (const FAvaRundownMacroKeyBinding &)> InCallback) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837070)

<a id="sym-838636"></a>

## UAvaRundownMacroCollection::ForEachCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownMacroCollection.h, строка 55 · prototype

```
int32 UAvaRundownMacroCollection::ForEachCommand(const FInputChord & InInputChord,TFunctionRef<bool (const FAvaRundownMacroCommand &)> InCallback) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837071)

<a id="sym-838637"></a>

## FAvaRundownPage::StatusesContainsStatus

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 84 · function

```
bool FAvaRundownPage::StatusesContainsStatus(const TArray<FAvaRundownChannelPageStatus> & InStatuses,const TArray<EAvaRundownPageStatus> & InStatusEnums)
```

AST · строки 84–95

```
86 Перебор — for (const FAvaRundownChannelPageStatus& Status : InStatuses)
88   Если (InStatusEnums.Contains(Status.Status))
90     Возвращает true
94 Возвращает false
```

<a id="sym-838638"></a>

## FAvaRundownPage::FAvaRundownPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 97 · prototype

```
FAvaRundownPage::FAvaRundownPage(int32 InPageId=InvalidPageId,int32 InTemplateId=InvalidPageId)
```

[Разбор связанной реализации](symbols-0838.md#sym-837142)

<a id="sym-838639"></a>

## FAvaRundownPage::IsValidPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 99 · prototype

```
bool FAvaRundownPage::IsValidPage() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837143)

<a id="sym-838640"></a>

## FAvaRundownPage::Rename

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 101 · prototype

```
void FAvaRundownPage::Rename(const FString & InNewName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837144)

<a id="sym-838641"></a>

## FAvaRundownPage::RenameFriendlyName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 102 · prototype

```
void FAvaRundownPage::RenameFriendlyName(const FString & InNewName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837145)

<a id="sym-838642"></a>

## FAvaRundownPage::GetPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 104 · function

```
int32 FAvaRundownPage::GetPageId() const
```

AST · строки 104–104

```
104 Возвращает PageId
```

<a id="sym-838643"></a>

## FAvaRundownPage::SetPageId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 105 · function

```
void FAvaRundownPage::SetPageId(int32 InPageId)
```

Выполняет присваивание PageId из InPageId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 105–105

```
105 Записывает в PageId значение InPageId
```

<a id="sym-838644"></a>

## FAvaRundownPage::GetTemplateId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 107 · function

```
int32 FAvaRundownPage::GetTemplateId() const
```

AST · строки 107–107

```
107 Возвращает TemplateId
```

<a id="sym-838645"></a>

## FAvaRundownPage::SetTemplateId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 108 · function

```
void FAvaRundownPage::SetTemplateId(int32 InTemplateId)
```

Выполняет присваивание TemplateId из InTemplateId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 108–108

```
108 Записывает в TemplateId значение InTemplateId
```

<a id="sym-838646"></a>

## FAvaRundownPage::IsTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 109 · function

```
bool FAvaRundownPage::IsTemplate() const
```

Результат определяет оператор == для левого операнда TemplateId и правого операнда InvalidPageId.

AST · строки 109–109

```
109 Возвращает TemplateId == InvalidPageId
```

<a id="sym-838647"></a>

## FAvaRundownPage::GetCombinedTemplateIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 111 · function

```
const TArray<int32> & FAvaRundownPage::GetCombinedTemplateIds() const
```

Границы Ctags · строки 111–111

```
111 Возвращает CombinedTemplateIds
```

<a id="sym-838648"></a>

## FAvaRundownPage::IsComboTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 112 · function

```
bool FAvaRundownPage::IsComboTemplate() const
```

AST · строки 112–112

```
112 Возвращает IsTemplate() && !CombinedTemplateIds.IsEmpty()
```

<a id="sym-838649"></a>

## FAvaRundownPage::GetInstancedIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 114 · function

```
const TSet<int32> & FAvaRundownPage::GetInstancedIds() const
```

Границы Ctags · строки 114–114

```
114 Возвращает Instances
```

<a id="sym-838650"></a>

## FAvaRundownPage::ResetInstancedIds

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 116 · function

```
void FAvaRundownPage::ResetInstancedIds()
```

Передаёт управление Instances.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает Instances.Reset()
```

<a id="sym-838651"></a>

## FAvaRundownPage::GetPageName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 118 · function

```
const FString & FAvaRundownPage::GetPageName() const
```

Границы Ctags · строки 118–118

```
118 Возвращает PageName
```

<a id="sym-838652"></a>

## FAvaRundownPage::SetPageName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 119 · function

```
void FAvaRundownPage::SetPageName(const FString & InPageName)
```

Выполняет присваивание PageName из InPageName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 119–119

```
119 Записывает в PageName значение InPageName
```

<a id="sym-838653"></a>

## FAvaRundownPage::HasPageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 121 · function

```
bool FAvaRundownPage::HasPageSummary() const
```

AST · строки 121–121

```
121 Возвращает !PageSummary.IsEmptyOrWhitespace()
```

<a id="sym-838654"></a>

## FAvaRundownPage::GetPageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 122 · function

```
FText FAvaRundownPage::GetPageSummary() const
```

AST · строки 122–122

```
122 Возвращает PageSummary
```

<a id="sym-838655"></a>

## FAvaRundownPage::HasPageFriendlyName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 124 · function

```
bool FAvaRundownPage::HasPageFriendlyName() const
```

AST · строки 124–124

```
124 Возвращает !FriendlyName.IsEmptyOrWhitespace()
```

<a id="sym-838656"></a>

## FAvaRundownPage::SetPageFriendlyName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 125 · function

```
void FAvaRundownPage::SetPageFriendlyName(const FText & InPageFriendlyName)
```

Выполняет присваивание FriendlyName из InPageFriendlyName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 125–125

```
125 Записывает в FriendlyName значение InPageFriendlyName
```

<a id="sym-838657"></a>

## FAvaRundownPage::GetPageFriendlyName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 126 · function

```
FText FAvaRundownPage::GetPageFriendlyName() const
```

AST · строки 126–126

```
126 Возвращает FriendlyName
```

<a id="sym-838658"></a>

## FAvaRundownPage::GetPageDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 128 · prototype

```
FText FAvaRundownPage::GetPageDescription() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837149)

<a id="sym-838659"></a>

## FAvaRundownPage::UpdatePageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 135 · prototype

```
bool FAvaRundownPage::UpdatePageSummary(const UAvaRundown * InRundown)
```

[Разбор связанной реализации](symbols-0838.md#sym-837150)

Комментарий исходника

```
@brief Update the page summary (only if summary is empty)
@param InRundown Owning rundown.
@return true if the summary was generated, false otherwise (either because of an error or it was not needed).
```

<a id="sym-838660"></a>

## FAvaRundownPage::UpdatePageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 138 · prototype

```
bool FAvaRundownPage::UpdatePageSummary(const TArray<const URemoteControlPreset * > & InPresets,bool bInIsPresetChanged=false)
```

[Разбор связанной реализации](symbols-0838.md#sym-837151)

<a id="sym-838661"></a>

## FAvaRundownPage::UpdatePageSummary

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 147 · prototype

```
bool FAvaRundownPage::UpdatePageSummary(const UAvaRundown * InRundown,const TArray<const URemoteControlPreset * > & InPresets,bool bInForceUpdate=false)
```

[Разбор связанной реализации](symbols-0838.md#sym-837152)

Комментарий исходника

```
@brief Update the page summary from controller values or commands.
@param InRundown Owning rundown. Necessary to resolve templates.
@param InPresets Input presets to get the value from.
@param bInForceUpdate Forces the update of the summary even if there is already one. If false, summary is generated only if empty. 
@return true if the summary was generated, false otherwise (either because of an error or it was not needed).
```

<a id="sym-838662"></a>

## FAvaRundownPage::UpdateTransitionLogic

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 149 · prototype

```
bool FAvaRundownPage::UpdateTransitionLogic()
```

[Разбор связанной реализации](symbols-0838.md#sym-837154)

<a id="sym-838663"></a>

## FAvaRundownPage::HasTransitionLogic

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 150 · prototype

```
bool FAvaRundownPage::HasTransitionLogic(const UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837155)

<a id="sym-838664"></a>

## FAvaRundownPage::GetTransitionLayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 152 · prototype

```
FAvaTagHandle FAvaRundownPage::GetTransitionLayer(const UAvaRundown * InRundown,int32 InTemplateIndex=0) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837156)

<a id="sym-838665"></a>

## FAvaRundownPage::GetTransitionLayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 153 · prototype

```
TArray<FAvaTagHandle> FAvaRundownPage::GetTransitionLayers(const UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837157)

<a id="sym-838666"></a>

## FAvaRundownPage::GetTransitionMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 155 · prototype

```
EAvaTransitionInstancingMode FAvaRundownPage::GetTransitionMode(const UAvaRundown * InRundown,int32 InTemplateIndex=0) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837158)

<a id="sym-838667"></a>

## FAvaRundownPage::GetTransitionModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 156 · prototype

```
TArray<EAvaTransitionInstancingMode> FAvaRundownPage::GetTransitionModes(const UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837159)

<a id="sym-838668"></a>

## FAvaRundownPage::AppendPageProgramStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 165 · prototype

```
int32 FAvaRundownPage::AppendPageProgramStatuses(const UAvaRundown * InParentRundown,TArray<FAvaRundownChannelPageStatus> & OutPageStatuses) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837160)

Комментарий исходника

```
Appends the page's program status(es).
Supports multiple statuses per page for forked channels (one status per server including local).
The order of the statuses is the same as the outputs (but only once per server) in the channel.
@remark Nothing is added if the page is a template.
@return The number of program statuses added.
```

<a id="sym-838669"></a>

## FAvaRundownPage::AppendPagePreviewStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 174 · prototype

```
int32 FAvaRundownPage::AppendPagePreviewStatuses(const UAvaRundown * InParentRundown,const FName & InPreviewChannelName,TArray<FAvaRundownChannelPageStatus> & OutPageStatuses) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837162)

Комментарий исходника

```
Appends the page's preview status(es) for the given preview channel.
Remote channels are not yet supported for preview channels, only local for now.
@remark If the preview channel is not specified, it will use the rundown's default preview channel.
@remark this api is intended to query extra preview channels (for rundown server).
@return The number of preview statuses added.
```

<a id="sym-838670"></a>

## FAvaRundownPage::GetPageStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 182 · prototype

```
TArray<FAvaRundownChannelPageStatus> FAvaRundownPage::GetPageStatuses(const UAvaRundown * InParentRundown) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837163)

Комментарий исходника

```
Returns all the page's "standard" (program and preview) playback statuses. 
The order of the status is the same as the outputs in the channel
and the preview status is always last.
Template pages only have the preview status added.
```

<a id="sym-838671"></a>

## FAvaRundownPage::GetPageContextualStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 188 · prototype

```
TArray<FAvaRundownChannelPageStatus> FAvaRundownPage::GetPageContextualStatuses(const UAvaRundown * InParentRundown) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837164)

Комментарий исходника

```
Returns either the program statuses or preview statuses only depending if the page is instanced (has a program channel),
or a template respectively.
```

<a id="sym-838672"></a>

## FAvaRundownPage::GetPageProgramStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 194 · prototype

```
TArray<FAvaRundownChannelPageStatus> FAvaRundownPage::GetPageProgramStatuses(const UAvaRundown * InParentRundown) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837165)

Комментарий исходника

```
Returns the page's program statuses.
Returns nothing for template pages.
```

<a id="sym-838673"></a>

## FAvaRundownPage::GetPagePreviewStatuses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 200 · prototype

```
TArray<FAvaRundownChannelPageStatus> FAvaRundownPage::GetPagePreviewStatuses(const UAvaRundown * InParentRundown,const FName & InPreviewChannelName=NAME_None) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837166)

Комментарий исходника

```
Returns the page's preview statuses for the given preview channel.
If the preview channel is not specified, it will use the rundown's default preview channel.
```

<a id="sym-838674"></a>

## FAvaRundownPage::IsEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 202 · function

```
bool FAvaRundownPage::IsEnabled() const
```

AST · строки 202–202

```
202 Возвращает bEnabled
```

<a id="sym-838675"></a>

## FAvaRundownPage::SetEnabled

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 203 · function

```
void FAvaRundownPage::SetEnabled(bool bInEnabled)
```

Выполняет присваивание bEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–203

```
203 Записывает в bEnabled значение bInEnabled
```

<a id="sym-838676"></a>

## FAvaRundownPage::GetAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 205 · prototype

```
FSoftObjectPath FAvaRundownPage::GetAssetPath(const UAvaRundown * InRundown,int32 InTemplateIndex=0) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837167)

<a id="sym-838677"></a>

## FAvaRundownPage::GetAssetPaths

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 206 · prototype

```
TArray<FSoftObjectPath> FAvaRundownPage::GetAssetPaths(const UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837168)

<a id="sym-838678"></a>

## FAvaRundownPage::GetAssetPathDirect

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 207 · function

```
FSoftObjectPath FAvaRundownPage::GetAssetPathDirect() const
```

AST · строки 207–207

```
207 Возвращает AssetPath
```

<a id="sym-838679"></a>

## FAvaRundownPage::HasAssets

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 210 · prototype

```
bool FAvaRundownPage::HasAssets(const UAvaRundown & InRundown) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837169)

Комментарий исходника

```
Returns true if the page has some valid assets.
```

<a id="sym-838680"></a>

## FAvaRundownPage::UpdateAsset

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 212 · prototype

```
bool FAvaRundownPage::UpdateAsset(const FSoftObjectPath & InAssetPath,bool bInReimportPage=false)
```

[Разбор связанной реализации](symbols-0838.md#sym-837170)

<a id="sym-838681"></a>

## FAvaRundownPage::HasCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 215 · prototype

```
bool FAvaRundownPage::HasCommands(const UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837171)

Комментарий исходника

```
Returns true if the page (or it's template(s)) has commands.
```

<a id="sym-838682"></a>

## FAvaRundownPage::GetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 217 · prototype

```
FName FAvaRundownPage::GetChannelName() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837173)

<a id="sym-838683"></a>

## FAvaRundownPage::GetChannelIndex

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 218 · function

```
int32 FAvaRundownPage::GetChannelIndex() const
```

AST · строки 218–218

```
218 Возвращает OutputChannel
```

<a id="sym-838684"></a>

## FAvaRundownPage::SetChannelName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 219 · prototype

```
void FAvaRundownPage::SetChannelName(FName InChannelName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837174)

<a id="sym-838685"></a>

## FAvaRundownPage::PruneRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 221 · prototype

```
EAvaPlayableRemoteControlChanges FAvaRundownPage::PruneRemoteControlValues(const FAvaPlayableRemoteControlValues & InRemoteControlValues)
```

[Разбор связанной реализации](symbols-0838.md#sym-837175)

<a id="sym-838686"></a>

## FAvaRundownPage::UpdateRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 222 · prototype

```
EAvaPlayableRemoteControlChanges FAvaRundownPage::UpdateRemoteControlValues(const FAvaPlayableRemoteControlValues & InRemoteControlValues,bool bInUpdateDefaults)
```

[Разбор связанной реализации](symbols-0838.md#sym-837176)

<a id="sym-838687"></a>

## FAvaRundownPage::HasRemoteControlEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 224 · function

```
bool FAvaRundownPage::HasRemoteControlEntityValue(const FGuid & InId) const
```

Возвращает результат RemoteControlValues.HasEntityValue с аргументами InId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 224–224

```
224 Возвращает RemoteControlValues.HasEntityValue(InId)
```

<a id="sym-838688"></a>

## FAvaRundownPage::GetRemoteControlEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 225 · function

```
const FAvaPlayableRemoteControlValue * FAvaRundownPage::GetRemoteControlEntityValue(const FGuid & InId) const
```

Возвращает результат RemoteControlValues.GetEntityValue с аргументами InId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 225–225

```
225 Возвращает RemoteControlValues.GetEntityValue(InId)
```

<a id="sym-838689"></a>

## FAvaRundownPage::SetRemoteControlEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 226 · prototype

```
void FAvaRundownPage::SetRemoteControlEntityValue(const FGuid & InId,const FAvaPlayableRemoteControlValue & InValue)
```

[Разбор связанной реализации](symbols-0838.md#sym-837177)

<a id="sym-838690"></a>

## FAvaRundownPage::HasRemoteControlControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 228 · function

```
bool FAvaRundownPage::HasRemoteControlControllerValue(const FGuid & InId) const
```

Возвращает результат RemoteControlValues.HasControllerValue с аргументами InId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 228–228

```
228 Возвращает RemoteControlValues.HasControllerValue(InId)
```

<a id="sym-838691"></a>

## FAvaRundownPage::GetRemoteControlControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 229 · function

```
const FAvaPlayableRemoteControlValue * FAvaRundownPage::GetRemoteControlControllerValue(const FGuid & InId) const
```

Возвращает результат RemoteControlValues.GetControllerValue с аргументами InId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 229–229

```
229 Возвращает RemoteControlValues.GetControllerValue(InId)
```

<a id="sym-838692"></a>

## FAvaRundownPage::SetRemoteControlControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 230 · prototype

```
void FAvaRundownPage::SetRemoteControlControllerValue(const FGuid & InId,const FAvaPlayableRemoteControlValue & InValue)
```

[Разбор связанной реализации](symbols-0838.md#sym-837178)

<a id="sym-838693"></a>

## FAvaRundownPage::GetRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 232 · function

```
const FAvaPlayableRemoteControlValues & FAvaRundownPage::GetRemoteControlValues() const
```

Границы Ctags · строки 232–232

```
232 Возвращает RemoteControlValues
```

<a id="sym-838694"></a>

## FAvaRundownPage::GetDefaultRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 233 · prototype

```
bool FAvaRundownPage::GetDefaultRemoteControlValues(const UAvaRundown * InRundown,bool bInUseTemplateValues,FAvaPlayableRemoteControlValues & OutValues) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837179)

<a id="sym-838695"></a>

## FAvaRundownPage::GetDefaultEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 234 · prototype

```
bool FAvaRundownPage::GetDefaultEntityValue(const UAvaRundown * InRundown,const FGuid & InId,bool bInUseTemplateValues,FAvaPlayableRemoteControlValue & OutValue) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837180)

<a id="sym-838696"></a>

## FAvaRundownPage::GetDefaultControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 235 · prototype

```
bool FAvaRundownPage::GetDefaultControllerValue(const UAvaRundown * InRundown,const FGuid & InId,bool bInUseTemplateValues,FAvaPlayableRemoteControlValue & OutValue) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837181)

<a id="sym-838697"></a>

## FAvaRundownPage::IsDefaultEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 237 · prototype

```
bool FAvaRundownPage::IsDefaultEntityValue(const UAvaRundown * InRundown,const FGuid & InId,bool bInUseTemplateValues) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837182)

<a id="sym-838698"></a>

## FAvaRundownPage::IsDefaultControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 238 · prototype

```
bool FAvaRundownPage::IsDefaultControllerValue(const UAvaRundown * InRundown,const FGuid & InId,bool bInUseTemplateValues) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837183)

<a id="sym-838699"></a>

## FAvaRundownPage::ResetRemoteControlValues

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 240 · prototype

```
EAvaPlayableRemoteControlChanges FAvaRundownPage::ResetRemoteControlValues(const UAvaRundown * InRundown,bool bInUseTemplateValues,bool bInIsDefault)
```

[Разбор связанной реализации](symbols-0838.md#sym-837184)

<a id="sym-838700"></a>

## FAvaRundownPage::ResetRemoteControlEntityValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 241 · prototype

```
EAvaPlayableRemoteControlChanges FAvaRundownPage::ResetRemoteControlEntityValue(const UAvaRundown * InRundown,const FGuid & InId,bool bInUseTemplateValues,bool bInIsDefault)
```

[Разбор связанной реализации](symbols-0838.md#sym-837185)

<a id="sym-838701"></a>

## FAvaRundownPage::ResetRemoteControlControllerValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 242 · prototype

```
EAvaPlayableRemoteControlChanges FAvaRundownPage::ResetRemoteControlControllerValue(const UAvaRundown * InRundown,const FGuid & InId,bool bInUseTemplateValues,bool bInIsDefault)
```

[Разбор связанной реализации](symbols-0838.md#sym-837186)

<a id="sym-838702"></a>

## GetTypeHash

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 244 · function

```
uint32 GetTypeHash(const FAvaRundownPage & InPage)
```

Возвращает результат GetTypeHash с аргументами InPage.PageId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 244–247

```
246 Возвращает GetTypeHash(InPage.PageId)
```

<a id="sym-838703"></a>

## FAvaRundownPage::operator <

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 249 · function

```
bool FAvaRundownPage::operator <(const FAvaRundownPage & InOther) const
```

Результат определяет оператор < для левого операнда this->PageId и правого операнда InOther.PageId.

AST · строки 249–252

```
251 Возвращает this->PageId < InOther.PageId
```

<a id="sym-838704"></a>

## FAvaRundownPage::PostLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 254 · prototype

```
void FAvaRundownPage::PostLoad()
```

[Разбор связанной реализации](symbols-0838.md#sym-837187)

<a id="sym-838705"></a>

## FAvaRundownPage::GetNumTemplates

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 257 · prototype

```
int32 FAvaRundownPage::GetNumTemplates(const UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837188)

Комментарий исходника

```
Returns the number of templates this page/combo template has.
```

<a id="sym-838706"></a>

## FAvaRundownPage::GetTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 263 · prototype

```
const FAvaRundownPage & FAvaRundownPage::GetTemplate(const UAvaRundown * InRundown,int32 InIndex) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837189)

Комментарий исходника

```
Returns the template at given index.
This will first resolve the direct template, then lookup combined templates.
```

<a id="sym-838707"></a>

## FAvaRundownPage::ResolveTemplate

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 270 · prototype

```
const FAvaRundownPage & FAvaRundownPage::ResolveTemplate(const UAvaRundown * InRundown) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837190)

Комментарий исходника

```
Resolves a page's templates.
For a page, it returns its (direct) template.
For a template, it returns itself.
```

<a id="sym-838708"></a>

## FAvaRundownPage::IsTemplateMatchingByValue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 277 · prototype

```
bool FAvaRundownPage::IsTemplateMatchingByValue(const FAvaRundownPage & InTemplatePage) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837191)

Комментарий исходника

```
@brief Compare the values from another template and determines if there is a match.
@param InTemplatePage Other template page to compare to.
@return true if the templates are matching (ignores ids).
```

<a id="sym-838709"></a>

## FAvaRundownPage::LoadInstancedCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 283 · prototype

```
void FAvaRundownPage::LoadInstancedCommands(const TArray<FAvaRundownPageCommandData> & InCommands)
```

[Разбор связанной реализации](symbols-0838.md#sym-837192)

Комментарий исходника

```
Load the instanced commands from the given command data (from web api).
@todo Needed until all json serializer can support FInstancedStruct.
```

<a id="sym-838710"></a>

## FAvaRundownPage::SaveInstancedCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 289 · prototype

```
TArray<FAvaRundownPageCommandData> FAvaRundownPage::SaveInstancedCommands() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837193)

Комментарий исходника

```
Save the instanced commands to command data (suitable for web api).
@todo Needed until all json serializer can support FInstancedStruct.
```

<a id="sym-838711"></a>

## FAvaRundownPage::GetInstancedCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 295 · function

```
const TArray<FInstancedStruct> & FAvaRundownPage::GetInstancedCommands() const
```

Границы Ctags · строки 295–298

```
297 Возвращает InstancedCommands
```

<a id="sym-838712"></a>

## FAvaRundownPage::SetInstancedCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 304 · prototype

```
void FAvaRundownPage::SetInstancedCommands(const TArray<FInstancedStruct> & InInstancedCommands)
```

[Разбор связанной реализации](symbols-0838.md#sym-837194)

Комментарий исходника

```
@brief Set the instanced commands.
@param InInstancedCommands new instance commands to copy in the page.
```

<a id="sym-838713"></a>

## FAvaRundownPage::ForEachInstancedCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPage.h, строка 312 · prototype

```
void FAvaRundownPage::ForEachInstancedCommands(TFunctionRef<void (const FAvaRundownPageCommand &,const FAvaRundownPage &)> InFunction,const UAvaRundown * InRundown,bool bInDirectOnly) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837195)

Комментарий исходника

```
@brief Calls the given function for each commands in the page.
@param InFunction Function to call for each command. The Page parameter is the direct page the command is on, i.e. may be the template.
@param InRundown Owning rundown (used to resolve templates)
@param bInDirectOnly If true, only the current page's command is traversed, otherwise, the templates commands are included as well.
```

<a id="sym-838714"></a>

## FAvaRundownPageCommand::~FAvaRundownPageCommand

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPageCommand.h, строка 32 · prototype

```
FAvaRundownPageCommand::~FAvaRundownPageCommand()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838715"></a>

## FAvaRundownPageCommand::GetDescription

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPageCommand.h, строка 35 · function

```
FText FAvaRundownPageCommand::GetDescription() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FText()
```

<a id="sym-838716"></a>

## FAvaRundownPageCommand::HasTransitionLogic

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPageCommand.h, строка 38 · function

```
bool FAvaRundownPageCommand::HasTransitionLogic() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 38–38

```
38 Возвращает false
```

<a id="sym-838717"></a>

## FAvaRundownPageCommand::GetTransitionLayerString

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPageCommand.h, строка 41 · function

```
FString FAvaRundownPageCommand::GetTransitionLayerString(const FString & InSeparator) const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает FString()
```

<a id="sym-838718"></a>

## FAvaRundownPageCommand::CanExecuteOnPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPageCommand.h, строка 44 · function

```
bool FAvaRundownPageCommand::CanExecuteOnPlay(FAvaRundownPageCommandContext & InContext,FString * OutFailureReason) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 44–44

```
44 Возвращает false
```

<a id="sym-838719"></a>

## FAvaRundownPageCommand::ExecuteOnPlay

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPageCommand.h, строка 47 · function

```
bool FAvaRundownPageCommand::ExecuteOnPlay(FAvaRundownPageTransitionBuilder & InTransitionBuilder,FAvaRundownPageCommandContext & InContext) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-838720"></a>

## FAvaRundownPageCommand::CanExecuteOnLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPageCommand.h, строка 50 · function

```
bool FAvaRundownPageCommand::CanExecuteOnLoad(FAvaRundownPageCommandContext & InContext,FString * OutFailureReason) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 50–50

```
50 Возвращает false
```

<a id="sym-838721"></a>

## FAvaRundownPageCommand::ExecuteOnLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPageCommand.h, строка 53 · function

```
bool FAvaRundownPageCommand::ExecuteOnLoad(FAvaRundownPageCommandContext & InContext,FString & OutLoadOptions) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 53–53

```
53 Возвращает false
```

<a id="sym-838722"></a>

## UAvaRundownPlaybackInstancePlayer::UAvaRundownPlaybackInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 28 · prototype

```
UAvaRundownPlaybackInstancePlayer::UAvaRundownPlaybackInstancePlayer()
```

Вхождение вызова · строки 28–28

```
28 В теле другой функции вызывается UAvaRundownPlaybackInstancePlayer(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-838723"></a>

## UAvaRundownPlaybackInstancePlayer::Load

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 31 · prototype

```
bool UAvaRundownPlaybackInstancePlayer::Load(const UAvaRundownPagePlayer & InPagePlayer,const UAvaRundown * InRundown,const FAvaRundownPage & InPage,int32 InSubPageIndex,const FGuid & InInstanceId)
```

[Разбор связанной реализации](symbols-0838.md#sym-837223)

<a id="sym-838724"></a>

## UAvaRundownPlaybackInstancePlayer::IsLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 32 · prototype

```
bool UAvaRundownPlaybackInstancePlayer::IsLoaded() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837225)

<a id="sym-838725"></a>

## UAvaRundownPlaybackInstancePlayer::Play

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 35 · function

```
void UAvaRundownPlaybackInstancePlayer::Play(const UAvaRundownPagePlayer & InPagePlayer,const UAvaRundown * InRundown,EAvaRundownPagePlayType InPlayType,bool bInIsUsingTransitionLogic)
```

Передаёт управление Play с аргументами InPagePlayer, InRundown, InPlayType. Сам вызов записан как отдельная инструкция.

AST · строки 35–38

```
37 Вызывает Play(InPagePlayer, InRundown, InPlayType)
```

<a id="sym-838726"></a>

## UAvaRundownPlaybackInstancePlayer::Play

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 40 · prototype

```
void UAvaRundownPlaybackInstancePlayer::Play(const UAvaRundownPagePlayer & InPagePlayer,const UAvaRundown * InRundown,EAvaRundownPagePlayType InPlayType)
```

[Разбор связанной реализации](symbols-0838.md#sym-837226)

<a id="sym-838727"></a>

## UAvaRundownPlaybackInstancePlayer::IsPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 41 · prototype

```
bool UAvaRundownPlaybackInstancePlayer::IsPlaying() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837227)

<a id="sym-838728"></a>

## UAvaRundownPlaybackInstancePlayer::Continue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 43 · prototype

```
bool UAvaRundownPlaybackInstancePlayer::Continue(const FString & InChannelName)
```

[Разбор связанной реализации](symbols-0838.md#sym-837228)

<a id="sym-838729"></a>

## UAvaRundownPlaybackInstancePlayer::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 44 · prototype

```
bool UAvaRundownPlaybackInstancePlayer::Stop()
```

[Разбор связанной реализации](symbols-0838.md#sym-837229)

<a id="sym-838730"></a>

## UAvaRundownPlaybackInstancePlayer::GetPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 46 · function

```
FAvaPlaybackInstance * UAvaRundownPlaybackInstancePlayer::GetPlaybackInstance() const
```

AST · строки 46–46

```
46 Возвращает PlaybackInstance ? PlaybackInstance.Get() : nullptr
```

<a id="sym-838731"></a>

## UAvaRundownPlaybackInstancePlayer::GetPlaybackInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 48 · function

```
FGuid UAvaRundownPlaybackInstancePlayer::GetPlaybackInstanceId() const
```

AST · строки 48–48

```
48 Возвращает PlaybackInstance ? PlaybackInstance->GetInstanceId() : FGuid()
```

<a id="sym-838732"></a>

## UAvaRundownPlaybackInstancePlayer::HasPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 50 · prototype

```
bool UAvaRundownPlaybackInstancePlayer::HasPlayable(const UAvaPlayable * InPlayable) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837230)

<a id="sym-838733"></a>

## UAvaRundownPlaybackInstancePlayer::GetFirstPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 52 · prototype

```
UAvaPlayable * UAvaRundownPlaybackInstancePlayer::GetFirstPlayable() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837231)

<a id="sym-838734"></a>

## UAvaRundownPlaybackInstancePlayer::GetPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 54 · prototype

```
UAvaRundownPagePlayer * UAvaRundownPlaybackInstancePlayer::GetPagePlayer() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837232)

<a id="sym-838735"></a>

## UAvaRundownPlaybackInstancePlayer::SetPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 56 · prototype

```
void UAvaRundownPlaybackInstancePlayer::SetPagePlayer(UAvaRundownPagePlayer * InPagePlayer)
```

[Разбор связанной реализации](symbols-0838.md#sym-837233)

<a id="sym-838736"></a>

## UAvaRundownPagePlayer::UAvaRundownPagePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 79 · prototype

```
UAvaRundownPagePlayer::UAvaRundownPagePlayer()
```

[Разбор связанной реализации](symbols-0838.md#sym-837234)

<a id="sym-838737"></a>

## UAvaRundownPagePlayer::Initialize

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 83 · prototype

```
bool UAvaRundownPagePlayer::Initialize(UAvaRundown * InRundown,const FAvaRundownPage & InPage,bool bInIsPreview,const FName & InPreviewChannel)
```

[Разбор связанной реализации](symbols-0838.md#sym-837236)

Комментарий исходника

```
Initialize Page player without loading any playback instances.
```

<a id="sym-838738"></a>

## UAvaRundownPagePlayer::InitializeAndLoad

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 86 · prototype

```
bool UAvaRundownPagePlayer::InitializeAndLoad(UAvaRundown * InRundown,const FAvaRundownPage & InPage,bool bInIsPreview,const FName & InPreviewChannel)
```

[Разбор связанной реализации](symbols-0838.md#sym-837237)

Комментарий исходника

```
Initialize the Page player and loads all playback instances.
```

<a id="sym-838739"></a>

## UAvaRundownPagePlayer::LoadInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 92 · prototype

```
UAvaRundownPlaybackInstancePlayer * UAvaRundownPagePlayer::LoadInstancePlayer(int32 InSubPageIndex,const FGuid & InInstanceId)
```

[Разбор связанной реализации](symbols-0838.md#sym-837238)

Комментарий исходника

```
Load an instance player for the "sub page" at the given index.
The index is the template index in the combo template.
```

<a id="sym-838740"></a>

## UAvaRundownPagePlayer::AddInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 95 · prototype

```
void UAvaRundownPagePlayer::AddInstancePlayer(UAvaRundownPlaybackInstancePlayer * InExistingInstancePlayer)
```

[Разбор связанной реализации](symbols-0838.md#sym-837239)

Комментарий исходника

```
Add a pre-existing instance player to this page player.
```

<a id="sym-838741"></a>

## UAvaRundownPagePlayer::IsLoaded

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 98 · prototype

```
bool UAvaRundownPagePlayer::IsLoaded() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837240)

Комментарий исходника

```
Returns true if at least one of the instance player is loaded, false otherwise.
```

<a id="sym-838742"></a>

## UAvaRundownPagePlayer::Play

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 101 · function

```
bool UAvaRundownPagePlayer::Play(EAvaRundownPagePlayType InPlayType,bool bInIsUsingTransitionLogic)
```

Возвращает результат Play с аргументами InPlayType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 101–104

```
103 Возвращает Play(InPlayType)
```

<a id="sym-838743"></a>

## UAvaRundownPagePlayer::Play

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 110 · prototype

```
bool UAvaRundownPagePlayer::Play(EAvaRundownPagePlayType InPlayType)
```

[Разбор связанной реализации](symbols-0838.md#sym-837241)

Комментарий исходника

```
Ensure all the playback instances are playing.
Returns true if at least one playback instance is playing, false otherwise.
```

<a id="sym-838744"></a>

## UAvaRundownPagePlayer::IsPlaying

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 113 · prototype

```
bool UAvaRundownPagePlayer::IsPlaying() const
```

[Разбор связанной реализации](symbols-0838.md#sym-837242)

Комментарий исходника

```
Returns true if at least one of the instance player is playing, false otherwise.
```

<a id="sym-838745"></a>

## UAvaRundownPagePlayer::Continue

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 115 · prototype

```
bool UAvaRundownPagePlayer::Continue()
```

[Разбор связанной реализации](symbols-0838.md#sym-837243)

<a id="sym-838746"></a>

## UAvaRundownPagePlayer::Stop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 116 · prototype

```
bool UAvaRundownPagePlayer::Stop()
```

[Разбор связанной реализации](symbols-0838.md#sym-837244)

<a id="sym-838747"></a>

## UAvaRundownPagePlayer::GetNumInstancePlayers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 118 · function

```
int32 UAvaRundownPagePlayer::GetNumInstancePlayers() const
```

Возвращает результат InstancePlayers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 118–118

```
118 Возвращает InstancePlayers.Num()
```

<a id="sym-838748"></a>

## UAvaRundownPagePlayer::GetPlaybackInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 120 · function

```
FAvaPlaybackInstance * UAvaRundownPagePlayer::GetPlaybackInstance(int32 InIndex=0) const
```

AST · строки 120–123

```
122 Возвращает InstancePlayers.IsValidIndex(InIndex) && IsValid(InstancePlayers[InIndex]) ? InstancePlayers[InIndex]->GetPlaybackInstance() : nullptr
```

<a id="sym-838749"></a>

## UAvaRundownPagePlayer::GetPlaybackInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 125 · function

```
FGuid UAvaRundownPagePlayer::GetPlaybackInstanceId(int32 InIndex=0) const
```

AST · строки 125–128

```
127 Возвращает InstancePlayers.IsValidIndex(InIndex) && IsValid(InstancePlayers[InIndex]) ? InstancePlayers[InIndex]->GetPlaybackInstanceId() : FGuid()
```

<a id="sym-838750"></a>

## UAvaRundownPagePlayer::GetPlayback

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 130 · function

```
UAvaPlaybackGraph * UAvaRundownPagePlayer::GetPlayback(int32 InIndex=0) const
```

AST · строки 130–133

```
132 Возвращает InstancePlayers.IsValidIndex(InIndex) && IsValid(InstancePlayers[InIndex]) ? InstancePlayers[InIndex]->Playback : nullptr
```

<a id="sym-838751"></a>

## UAvaRundownPagePlayer::GetSourceAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 135 · function

```
FSoftObjectPath UAvaRundownPagePlayer::GetSourceAssetPath(int32 InIndex=0) const
```

AST · строки 135–138

```
137 Возвращает InstancePlayers.IsValidIndex(InIndex) && IsValid(InstancePlayers[InIndex]) ? InstancePlayers[InIndex]->SourceAssetPath : FSoftObjectPath()
```

<a id="sym-838752"></a>

## UAvaRundownPagePlayer::GetInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 140 · function

```
UAvaRundownPlaybackInstancePlayer * UAvaRundownPagePlayer::GetInstancePlayer(int32 InIndex) const
```

AST · строки 140–143

```
142 Возвращает InstancePlayers.IsValidIndex(InIndex)? InstancePlayers[InIndex] : nullptr
```

<a id="sym-838753"></a>

## UAvaRundownPagePlayer::ForEachInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 145 · function

```
void UAvaRundownPagePlayer::ForEachInstancePlayer(TFunctionRef<void (UAvaRundownPlaybackInstancePlayer *)> InFunction)
```

AST · строки 145–151

```
147 Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : InstancePlayers)
149   Вызывает InFunction(InstancePlayer.Get())
```

<a id="sym-838754"></a>

## UAvaRundownPagePlayer::ForEachInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 153 · function

```
void UAvaRundownPagePlayer::ForEachInstancePlayer(TFunctionRef<void (const UAvaRundownPlaybackInstancePlayer *)> InFunction) const
```

AST · строки 153–159

```
155 Перебор — for (const TObjectPtr<UAvaRundownPlaybackInstancePlayer>& InstancePlayer : InstancePlayers)
157   Вызывает InFunction(InstancePlayer.Get())
```

<a id="sym-838755"></a>

## UAvaRundownPagePlayer::GetRundown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 161 · function

```
UAvaRundown * UAvaRundownPagePlayer::GetRundown() const
```

Возвращает результат RundownWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает RundownWeak.Get()
```

<a id="sym-838756"></a>

## UAvaRundownPagePlayer::GetPageIdFromInstanceUserData

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 163 · prototype

```
int32 UAvaRundownPagePlayer::GetPageIdFromInstanceUserData(const FString & InUserData)
```

[Разбор связанной реализации](symbols-0838.md#sym-837245)

<a id="sym-838757"></a>

## UAvaRundownPagePlayer::SetInstanceUserDataFromPage

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 165 · prototype

```
void UAvaRundownPagePlayer::SetInstanceUserDataFromPage(FAvaPlaybackInstance & InPlaybackInstance,const FAvaRundownPage & InPage)
```

[Разбор связанной реализации](symbols-0838.md#sym-837246)

<a id="sym-838758"></a>

## UAvaRundownPagePlayer::HasPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 167 · prototype

```
bool UAvaRundownPagePlayer::HasPlayable(const UAvaPlayable * InPlayable) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837247)

<a id="sym-838759"></a>

## UAvaRundownPagePlayer::FindInstancePlayerForPlayable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 169 · prototype

```
UAvaRundownPlaybackInstancePlayer * UAvaRundownPagePlayer::FindInstancePlayerForPlayable(const UAvaPlayable * InPlayable) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837248)

<a id="sym-838760"></a>

## UAvaRundownPagePlayer::FindInstancePlayerByInstanceId

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 171 · prototype

```
UAvaRundownPlaybackInstancePlayer * UAvaRundownPagePlayer::FindInstancePlayerByInstanceId(const FGuid & InInstanceId) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837249)

<a id="sym-838761"></a>

## UAvaRundownPagePlayer::FindInstancePlayerByAssetPath

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 173 · prototype

```
UAvaRundownPlaybackInstancePlayer * UAvaRundownPagePlayer::FindInstancePlayerByAssetPath(const FSoftObjectPath & InAssetPath) const
```

[Разбор связанной реализации](symbols-0838.md#sym-837250)

<a id="sym-838762"></a>

## UAvaRundownPagePlayer::CreateAndLoadInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 176 · prototype

```
UAvaRundownPlaybackInstancePlayer * UAvaRundownPagePlayer::CreateAndLoadInstancePlayer(UAvaRundown * InRundown,const FAvaRundownPage & InPage,int32 InSubPageIndex,const FGuid & InInstanceId)
```

[Разбор связанной реализации](symbols-0838.md#sym-837251)

<a id="sym-838763"></a>

## UAvaRundownPagePlayer::RemoveInstancePlayer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 178 · prototype

```
void UAvaRundownPagePlayer::RemoveInstancePlayer(UAvaRundownPlaybackInstancePlayer * InInstancePlayer)
```

[Разбор связанной реализации](symbols-0838.md#sym-837252)

<a id="sym-838764"></a>

## UAvaRundownPagePlayer::HandleOnPlayableSequenceEvent

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/AvaRundownPagePlayer.h, строка 180 · prototype

```
void UAvaRundownPagePlayer::HandleOnPlayableSequenceEvent(UAvaPlayable * InPlayable,FName InSequenceLabel,EAvaPlayableSequenceEventType InEventType)
```

[Разбор связанной реализации](symbols-0838.md#sym-837253)

<a id="sym-838765"></a>

## IAvaRundownServer::~IAvaRundownServer

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/IAvaRundownServer.h, строка 10 · prototype

```
IAvaRundownServer::~IAvaRundownServer()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838766"></a>

## IAvaRundownServer::GetName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/IAvaRundownServer.h, строка 13 · prototype

```
const FString & IAvaRundownServer::GetName() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838767"></a>

## IAvaRundownServer::GetMessageAddress

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/IAvaRundownServer.h, строка 16 · prototype

```
const FMessageAddress & IAvaRundownServer::GetMessageAddress() const
```

Явное объявление · строки 16–16

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838768"></a>

## IAvaRundownServer::GetClientAddresses

Plugins/VirtualProduction/Avalanche/Source/AvalancheMedia/Public/Rundown/IAvaRundownServer.h, строка 19 · prototype

```
TArray<FMessageAddress> IAvaRundownServer::GetClientAddresses() const
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-838769"></a>

## UAssetDefinition_AvaBroadcastDisplayMediaOutput::GetAssetDisplayName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AssetDefinition/AssetDefinition_AvaBroadcastDisplayMediaOutput.h, строка 14 · function

```
FText UAssetDefinition_AvaBroadcastDisplayMediaOutput::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_AvaBroadcastDisplayMediaOutput", "Motion Design Broadcast Display Media Output". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_AvaBroadcastDisplayMediaOutput", "Motion Design Broadcast Display Media Output")
```

<a id="sym-838770"></a>

## UAssetDefinition_AvaBroadcastDisplayMediaOutput::GetAssetClass

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AssetDefinition/AssetDefinition_AvaBroadcastDisplayMediaOutput.h, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AvaBroadcastDisplayMediaOutput::GetAssetClass() const
```

Возвращает результат UAvaBroadcastDisplayMediaOutput::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает UAvaBroadcastDisplayMediaOutput::StaticClass()
```

<a id="sym-838771"></a>

## UAssetDefinition_AvaBroadcastDisplayMediaOutput::GetAssetCategories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AssetDefinition/AssetDefinition_AvaBroadcastDisplayMediaOutput.h, строка 16 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_AvaBroadcastDisplayMediaOutput::GetAssetCategories() const
```

AST · строки 16–20

```
18 Объявляет — static const auto Categories = { FAssetCategoryPath(EAssetCategoryPaths::Media, NSLOCTEXT("AssetDefinition", "AssetDefinition_AvaBroadcastDisplayMediaOutputSubMenu", "Media Sources + Outputs"), ECategoryMenuType::Section) };
19 Возвращает Categories
```

<a id="sym-838772"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 45 · prototype

```
DEFINE_LOG_CATEGORY(LogAvaMediaEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-838773"></a>

## UE::AvaMediaEditorModule::Private::GetEditorViewportClient

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 55 · function

```
void UE::AvaMediaEditorModule::Private::GetEditorViewportClient(FCommonViewportClient ** OutViewportClient)
```

AST · строки 55–68

```
58 Объявляет — FCommonViewportClient* ViewportClient = nullptr;
59 Если (!GStatProcessingViewportClient && (!GEngine->GameViewport || GEngine->GameViewport->IsSimulateInEditorViewport() ))
61   Записывает в ViewportClient значение GLastKeyLevelEditingViewportClient ? GLastKeyLevelEditingViewportClient : GCurrentLevelEditingViewportClient
64 Если (ViewportClient)
66   Записывает в *OutViewportClient значение ViewportClient
```

<a id="sym-838774"></a>

## FAvaMediaEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 71 · function

```
void FAvaMediaEditorModule::StartupModule()
```

AST · строки 71–103

```
73 Объявляет — using namespace UE::AvaMediaEditorModule::Private;
75 Вызывает InitExtensibilityManagers()
77 Вызывает FAvaPlaybackCommands::Register()
78 Вызывает FAvaRundownCommands::Register()
80 Если (FSlateApplication::IsInitialized())
82   Вызывает AddEditorToolbarButtons()
86 Записывает в PlaybackConnectionFactory значение MakeShared<FAvaPlaybackConnectionDrawingPolicyFactory>()
87 Вызывает FEdGraphUtilities::RegisterVisualPinConnectionFactory(PlaybackConnectionFactory)
92 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.AddRaw(this, &FAvaMediaEditorModule::RegisterCustomizations)
93 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FAvaMediaEditorModule::PostEngineInit)
96 Объявляет — FLevelEditorModule& LevelEditor = FModuleManager::LoadModuleChecked<FLevelEditorModule>("LevelEditor");
97 Вызывает LevelEditor.OnMapChanged().AddRaw(this, &FAvaMediaEditorModule::HandleMapChanged)
99 Вызывает IAvaMediaModule::Get().GetEditorViewportClientDelegate().BindStatic(&GetEditorViewportClient)
101 Вызывает RegisterRundownFilterExpressionFactories()
102 Вызывает RegisterRundownFilterSuggestionFactories()
```

<a id="sym-838775"></a>

## FAvaMediaEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 105 · function

```
void FAvaMediaEditorModule::ShutdownModule()
```

AST · строки 105–134

```
107 Вызывает FCoreDelegates::OnAllModuleLoadingPhasesComplete.RemoveAll(this)
108 Вызывает FCoreDelegates::GetOnPostEngineInit().RemoveAll(this)
111 Если (FLevelEditorModule* LevelEditor = FModuleManager::GetModulePtr<FLevelEditorModule>("LevelEditor"))
113   Вызывает LevelEditor->OnMapChanged().RemoveAll(this)
116 Вызывает ResetExtensibilityManagers()
117 Если (FSlateApplication::IsInitialized())
119   Вызывает RemoveEditorToolbarButtons()
121 Если (UObjectInitialized() && !IsEngineExitRequested())
123   Вызывает UnregisterCustomizations()
126 Вызывает FAvaPlaybackCommands::Unregister()
127 Вызывает FAvaRundownCommands::Unregister()
129 Если (PlaybackConnectionFactory.IsValid())
131   Вызывает FEdGraphUtilities::UnregisterVisualPinConnectionFactory(PlaybackConnectionFactory)
132   Вызывает PlaybackConnectionFactory.Reset()
```

<a id="sym-838776"></a>

## FAvaMediaEditorModule::GetBroadcastToolBarExtensibilityManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 136 · function

```
TSharedPtr<FExtensibilityManager> FAvaMediaEditorModule::GetBroadcastToolBarExtensibilityManager()
```

AST · строки 136–139

```
138 Возвращает BroadcastToolBarExtensibility
```

<a id="sym-838777"></a>

## FAvaMediaEditorModule::GetPlaybackToolBarExtensibilityManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 141 · function

```
TSharedPtr<FExtensibilityManager> FAvaMediaEditorModule::GetPlaybackToolBarExtensibilityManager()
```

AST · строки 141–144

```
143 Возвращает PlaybackToolBarExtensibility
```

<a id="sym-838778"></a>

## FAvaMediaEditorModule::GetRundownToolBarExtensibilityManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 146 · function

```
TSharedPtr<FExtensibilityManager> FAvaMediaEditorModule::GetRundownToolBarExtensibilityManager()
```

AST · строки 146–149

```
148 Возвращает RundownToolBarExtensibility
```

<a id="sym-838779"></a>

## FAvaMediaEditorModule::GetRundownMenuExtensibilityManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 151 · function

```
TSharedPtr<FExtensibilityManager> FAvaMediaEditorModule::GetRundownMenuExtensibilityManager()
```

AST · строки 151–154

```
153 Возвращает RundownMenuExtensibility
```

<a id="sym-838780"></a>

## FAvaMediaEditorModule::GetToolbarBroadcastButtonIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 156 · function

```
FSlateIcon FAvaMediaEditorModule::GetToolbarBroadcastButtonIcon() const
```

AST · строки 156–169

```
158 Объявляет — const IAvaMediaModule& MediaModule = IAvaMediaModule::Get();
160 Если (MediaModule.IsPlaybackClientStarted())
162   Возвращает FSlateIcon(FAvaMediaEditorStyle::Get().GetStyleSetName(), "AvaMediaEditor.BroadcastClient", "AvaMediaEditor.BroadcastClient.Small")
164 Иначе
164   Если (MediaModule.IsPlaybackServerStarted())
166     Возвращает FSlateIcon(FAvaMediaEditorStyle::Get().GetStyleSetName(), "AvaMediaEditor.BroadcastServer", "AvaMediaEditor.BroadcastServer.Small")
168 Возвращает FSlateIcon(FAvaMediaEditorStyle::Get().GetStyleSetName(), "AvaMediaEditor.BroadcastIcon")
```

<a id="sym-838781"></a>

## FAvaMediaEditorModule::CanFilterSupportComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 171 · function

```
bool FAvaMediaEditorModule::CanFilterSupportComparisonOperation(const FName & InFilterKey,ETextFilterComparisonOperation InOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

AST · строки 171–178

```
173 Если (const TSharedPtr<IAvaRundownFilterExpressionFactory>* FilterExpressionFactory = FilterExpressionFactories.Find(InFilterKey))
175   Возвращает FilterExpressionFactory->Get()->SupportsComparisonOperation(InOperation, InRundownSearchListType)
177 Возвращает false
```

<a id="sym-838782"></a>

## FAvaMediaEditorModule::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 180 · function

```
bool FAvaMediaEditorModule::FilterExpression(const FName & InFilterKey,const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

AST · строки 180–187

```
182 Если (const TSharedPtr<IAvaRundownFilterExpressionFactory>* FilterExpressionFactory = FilterExpressionFactories.Find(InFilterKey))
184   Возвращает FilterExpressionFactory->Get()->FilterExpression(InItem, InArgs)
186 Возвращает false
```

<a id="sym-838783"></a>

## FAvaMediaEditorModule::GetSimpleSuggestions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 189 · function

```
TArray<TSharedPtr<IAvaRundownFilterSuggestionFactory>> FAvaMediaEditorModule::GetSimpleSuggestions(EAvaRundownSearchListType InSuggestionType) const
```

AST · строки 189–202

```
191 Объявляет — TArray<TSharedPtr<IAvaRundownFilterSuggestionFactory>> OutArray;
193 Перебор — for (const TPair<FName, TSharedPtr<IAvaRundownFilterSuggestionFactory>>& Suggestion : FilterSuggestionFactories)
195   Если (Suggestion.Value->SupportSuggestionType(InSuggestionType) && Suggestion.Value->IsSimpleSuggestion())
197     Вызывает OutArray.Add(Suggestion.Value)
201 Возвращает OutArray
```

<a id="sym-838784"></a>

## FAvaMediaEditorModule::GetComplexSuggestions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 204 · function

```
TArray<TSharedPtr<IAvaRundownFilterSuggestionFactory>> FAvaMediaEditorModule::GetComplexSuggestions(EAvaRundownSearchListType InSuggestionType) const
```

AST · строки 204–217

```
206 Объявляет — TArray<TSharedPtr<IAvaRundownFilterSuggestionFactory>> OutArray;
208 Перебор — for (const TPair<FName, TSharedPtr<IAvaRundownFilterSuggestionFactory>>& Suggestion : FilterSuggestionFactories)
210   Если (Suggestion.Value->SupportSuggestionType(InSuggestionType) && !Suggestion.Value->IsSimpleSuggestion())
212     Вызывает OutArray.Add(Suggestion.Value)
216 Возвращает OutArray
```

<a id="sym-838785"></a>

## FAvaMediaEditorModule::AddEditorToolbarButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 219 · function

```
void FAvaMediaEditorModule::AddEditorToolbarButtons()
```

AST · строки 219–236

```
221 Объявляет — using namespace UE::AvaMediaEditorModule::Private;
223 Объявляет — FToolMenuEntry OpenBroadcastButtonEntry = FToolMenuEntry::InitToolBarButton(TEXT("OpenBroadcastToolbarButton") , FExecuteAction::CreateStatic(&FAvaBroadcastEditor::OpenBroadcastEditor) , LOCTEXT("OpenBroadcast_Title", "Broadcast") , LOCTEXT("OpenBroadcast_Tooltip", "Opens the Motion Design Broadcast Editor Window") , TAttribute<FSlateIcon>::Create([]() { return IAvaMediaEditorModule::Get().GetToolbarBroadcastButtonIcon(); }) );
229 Записывает в OpenBroadcastButtonEntry.StyleNameOverride значение TEXT("CalloutToolbar")
231 Если (UToolMenu* const Menu = UToolMenus::Get()->ExtendMenu(BroadcastEditorEntry::MenuName))
233   Объявляет — FToolMenuSection& Section = Menu->FindOrAddSection(BroadcastEditorEntry::SectionName);
234   Вызывает Section.AddEntry(OpenBroadcastButtonEntry)
```

<a id="sym-838786"></a>

## FAvaMediaEditorModule::AddEditorToolbarButtons::__anon7579d4de0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 227 · function

```
FAvaMediaEditorModule::AddEditorToolbarButtons::__anon7579d4de0102()
```

Лямбда AST · строки 227–227

```
227 Захват лямбды — []
227 Возвращает IAvaMediaEditorModule::Get().GetToolbarBroadcastButtonIcon()
```

<a id="sym-838787"></a>

## FAvaMediaEditorModule::RemoveEditorToolbarButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 238 · function

```
void FAvaMediaEditorModule::RemoveEditorToolbarButtons()
```

AST · строки 238–246

```
240 Объявляет — using namespace UE::AvaMediaEditorModule::Private;
242 Если (GIsEditor && UObjectInitialized())
244   Вызывает UToolMenus::Get()->RemoveSection(BroadcastEditorEntry::MenuName, BroadcastEditorEntry::SectionName)
```

<a id="sym-838788"></a>

## FAvaMediaEditorModule::OpenBroadcastEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 248 · function

```
void FAvaMediaEditorModule::OpenBroadcastEditor(const TArray<FString> & InArguments)
```

Передаёт управление FAvaBroadcastEditor::OpenBroadcastEditor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 248–251

```
250 Вызывает FAvaBroadcastEditor::OpenBroadcastEditor()
```

<a id="sym-838789"></a>

## FAvaMediaEditorModule::InitExtensibilityManagers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 253 · function

```
void FAvaMediaEditorModule::InitExtensibilityManagers()
```

AST · строки 253–259

```
255 Записывает в BroadcastToolBarExtensibility значение MakeShared<FExtensibilityManager>()
256 Записывает в PlaybackToolBarExtensibility значение MakeShared<FExtensibilityManager>()
257 Записывает в RundownToolBarExtensibility значение MakeShared<FExtensibilityManager>()
258 Записывает в RundownMenuExtensibility значение MakeShared<FExtensibilityManager>()
```

<a id="sym-838790"></a>

## FAvaMediaEditorModule::ResetExtensibilityManagers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 261 · function

```
void FAvaMediaEditorModule::ResetExtensibilityManagers()
```

AST · строки 261–267

```
263 Записывает в BroadcastToolBarExtensibility значение nullptr
264 Записывает в PlaybackToolBarExtensibility значение nullptr
265 Записывает в RundownToolBarExtensibility значение nullptr
266 Записывает в RundownMenuExtensibility значение nullptr
```

<a id="sym-838791"></a>

## FAvaMediaEditorModule::RegisterCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 269 · function

```
void FAvaMediaEditorModule::RegisterCustomizations() const
```

AST · строки 269–277

```
271 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
272 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FMediaIOOutputConfiguration::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAvaBroadcastMediaIOOutputConfigurationCustomization::MakeInstance))
273 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FAvaRundownMacroCommand::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAvaRundownMacroCommandCustomization::MakeInstance))
274 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FAvaRundownMacroKeyBinding::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAvaRundownMacroKeyBindingCustomization::MakeInstance))
275 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FAvaSynchronizedEventsFeatureSelection::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAvaSynchronizedEventsFeatureSelectionCustomization::MakeInstance))
276 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FAvaPlaybackServerLoggingEntry::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FAvaPlaybackServerLoggingEntryCustomization::MakeInstance))
```

<a id="sym-838792"></a>

## FAvaMediaEditorModule::UnregisterCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 279 · function

```
void FAvaMediaEditorModule::UnregisterCustomizations() const
```

AST · строки 279–287

```
281 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
282 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FMediaIOOutputConfiguration::StaticStruct()->GetFName())
283 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FAvaRundownMacroCommand::StaticStruct()->GetFName())
284 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FAvaRundownMacroKeyBinding::StaticStruct()->GetFName())
285 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FAvaSynchronizedEventsFeatureSelection::StaticStruct()->GetFName())
286 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(FAvaPlaybackServerLoggingEntry::StaticStruct()->GetFName())
```

<a id="sym-838793"></a>

## FAvaMediaEditorModule::PostEngineInit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 289 · function

```
void FAvaMediaEditorModule::PostEngineInit()
```

AST · строки 289–303

```
291 Объявляет — using namespace UE::AvaMediaEditorModule::Private;
293 Объявляет — const UAvaRundownEditorSettings* Settings = UAvaRundownEditorSettings::Get();
295 Если (Settings && Settings->bAutoStartRundownServer)
297   Объявляет — IAvaMediaModule& AvaModule = IAvaMediaModule::Get();
298   Если (!AvaModule.IsRundownServerStarted())
300     Вызывает AvaModule.StartRundownServer(Settings->RundownServerName)
```

<a id="sym-838794"></a>

## FAvaMediaEditorModule::HandleMapChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 305 · function

```
void FAvaMediaEditorModule::HandleMapChanged(UWorld * InWorld,EMapChangeType InMapChangeType)
```

AST · строки 305–333

```
307 Объявляет — EAvaMediaMapChangeType EventType;
308 Выбор ветви — switch (InMapChangeType)
310   Ветка EMapChangeType::LoadMap
311     Записывает в EventType значение EAvaMediaMapChangeType::LoadMap
312     Выходит из ближайшего цикла или switch — break;
314   Ветка EMapChangeType::SaveMap
315     Записывает в EventType значение EAvaMediaMapChangeType::SaveMap
316     Выходит из ближайшего цикла или switch — break;
318   Ветка EMapChangeType::NewMap
319     Записывает в EventType значение EAvaMediaMapChangeType::NewMap
320     Выходит из ближайшего цикла или switch — break;
322   Ветка EMapChangeType::TearDownWorld
323     Записывает в EventType значение EAvaMediaMapChangeType::TearDownWorld
324     Выходит из ближайшего цикла или switch — break;
326   Ветка default
327     Записывает в EventType значение EAvaMediaMapChangeType::None
328     Выходит из ближайшего цикла или switch — break;
332 Вызывает IAvaMediaModule::Get().NotifyMapChangedEvent(InWorld, EventType)
```

<a id="sym-838795"></a>

## FAvaMediaEditorModule::RegisterRundownFilterExpressionFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 340 · function

```
void FAvaMediaEditorModule::RegisterRundownFilterExpressionFactory(InArgsType &&...InArgs)
```

AST · строки 340–349

```
342 Объявляет — const TSharedRef<IAvaRundownFilterExpressionFactory> FilterExpressionFactory = IAvaRundownFilterExpressionFactory::MakeInstance<InRundownFilterExpressionFactoryType>(Forward<InArgsType>(InArgs)...);
345 Если (!FilterExpressionFactories.Contains(FilterExpressionFactory->GetFilterIdentifier()))
347   Вызывает FilterExpressionFactories.Add(FilterExpressionFactory->GetFilterIdentifier(), FilterExpressionFactory)
```

<a id="sym-838796"></a>

## FAvaMediaEditorModule::RegisterRundownFilterSuggestionFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 356 · function

```
void FAvaMediaEditorModule::RegisterRundownFilterSuggestionFactory(InArgsType &&...InArgs)
```

AST · строки 356–365

```
358 Объявляет — const TSharedRef<IAvaRundownFilterSuggestionFactory> FilterSuggestionFactory = IAvaRundownFilterSuggestionFactory::MakeInstance<InRundownSuggestionFactoryType>(Forward<InArgsType>(InArgs)...);
361 Если (!FilterSuggestionFactories.Contains(FilterSuggestionFactory->GetSuggestionIdentifier()))
363   Вызывает FilterSuggestionFactories.Add(FilterSuggestionFactory->GetSuggestionIdentifier(), FilterSuggestionFactory)
```

<a id="sym-838797"></a>

## FAvaMediaEditorModule::RegisterRundownFilterExpressionFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 367 · function

```
void FAvaMediaEditorModule::RegisterRundownFilterExpressionFactories()
```

AST · строки 367–376

```
369 Вызывает RegisterRundownFilterExpressionFactory<FAvaRundownFilterChannelExpressionFactory>()
370 Вызывает RegisterRundownFilterExpressionFactory<FAvaRundownFilterComboPageExpressionFactory>()
371 Вызывает RegisterRundownFilterExpressionFactory<FAvaRundownFilterIdExpressionFactory>()
372 Вызывает RegisterRundownFilterExpressionFactory<FAvaRundownFilterNameExpressionFactory>()
373 Вызывает RegisterRundownFilterExpressionFactory<FAvaRundownFilterPathExpressionFactory>()
374 Вызывает RegisterRundownFilterExpressionFactory<FAvaRundownFilterStatusExpressionFactory>()
375 Вызывает RegisterRundownFilterExpressionFactory<FAvaRundownFilterTransitionLayerExpressionFactory>()
```

<a id="sym-838798"></a>

## FAvaMediaEditorModule::RegisterRundownFilterSuggestionFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.cpp, строка 378 · function

```
void FAvaMediaEditorModule::RegisterRundownFilterSuggestionFactories()
```

AST · строки 378–387

```
380 Вызывает RegisterRundownFilterSuggestionFactory<FAvaRundownFilterChannelSuggestionFactory>()
381 Вызывает RegisterRundownFilterSuggestionFactory<FAvaRundownFilterComboPageSuggestionFactory>()
382 Вызывает RegisterRundownFilterSuggestionFactory<FAvaRundownFilterIdSuggestionFactory>()
383 Вызывает RegisterRundownFilterSuggestionFactory<FAvaRundownFilterNameSuggestionFactory>()
384 Вызывает RegisterRundownFilterSuggestionFactory<FAvaRundownFilterPathSuggestionFactory>()
385 Вызывает RegisterRundownFilterSuggestionFactory<FAvaRundownFilterStatusSuggestionFactory>()
386 Вызывает RegisterRundownFilterSuggestionFactory<FAvaRundownFilterTransitionLayerSuggestionFactory>()
```

<a id="sym-838799"></a>

## FAvaMediaEditorModule::StartupModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 21 · prototype

```
void FAvaMediaEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0839.md#sym-838774)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-838800"></a>

## FAvaMediaEditorModule::ShutdownModule

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 22 · prototype

```
void FAvaMediaEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0839.md#sym-838775)

<a id="sym-838801"></a>

## FAvaMediaEditorModule::GetBroadcastToolBarExtensibilityManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 26 · prototype

```
TSharedPtr<FExtensibilityManager> FAvaMediaEditorModule::GetBroadcastToolBarExtensibilityManager()
```

[Разбор связанной реализации](symbols-0839.md#sym-838776)

Комментарий исходника

```
IAvaMediaEditorModule
```

<a id="sym-838802"></a>

## FAvaMediaEditorModule::GetPlaybackToolBarExtensibilityManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 27 · prototype

```
TSharedPtr<FExtensibilityManager> FAvaMediaEditorModule::GetPlaybackToolBarExtensibilityManager()
```

[Разбор связанной реализации](symbols-0839.md#sym-838777)

<a id="sym-838803"></a>

## FAvaMediaEditorModule::GetRundownToolBarExtensibilityManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 28 · prototype

```
TSharedPtr<FExtensibilityManager> FAvaMediaEditorModule::GetRundownToolBarExtensibilityManager()
```

[Разбор связанной реализации](symbols-0839.md#sym-838778)

<a id="sym-838804"></a>

## FAvaMediaEditorModule::GetRundownMenuExtensibilityManager

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 29 · prototype

```
TSharedPtr<FExtensibilityManager> FAvaMediaEditorModule::GetRundownMenuExtensibilityManager()
```

[Разбор связанной реализации](symbols-0839.md#sym-838779)

<a id="sym-838805"></a>

## FAvaMediaEditorModule::CanFilterSupportComparisonOperation

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 30 · prototype

```
bool FAvaMediaEditorModule::CanFilterSupportComparisonOperation(const FName & InFilterKey,ETextFilterComparisonOperation InOperation,EAvaRundownSearchListType InRundownSearchListType) const
```

[Разбор связанной реализации](symbols-0839.md#sym-838781)

<a id="sym-838806"></a>

## FAvaMediaEditorModule::FilterExpression

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 31 · prototype

```
bool FAvaMediaEditorModule::FilterExpression(const FName & InFilterKey,const FAvaRundownPage & InItem,const FAvaRundownTextFilterArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0839.md#sym-838782)

<a id="sym-838807"></a>

## FAvaMediaEditorModule::GetSimpleSuggestions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 32 · prototype

```
TArray<TSharedPtr<IAvaRundownFilterSuggestionFactory>> FAvaMediaEditorModule::GetSimpleSuggestions(EAvaRundownSearchListType InSuggestionType) const
```

[Разбор связанной реализации](symbols-0839.md#sym-838783)

<a id="sym-838808"></a>

## FAvaMediaEditorModule::GetComplexSuggestions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 33 · prototype

```
TArray<TSharedPtr<IAvaRundownFilterSuggestionFactory>> FAvaMediaEditorModule::GetComplexSuggestions(EAvaRundownSearchListType InSuggestionType) const
```

[Разбор связанной реализации](symbols-0839.md#sym-838784)

<a id="sym-838809"></a>

## FAvaMediaEditorModule::AddEditorToolbarButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 36 · prototype

```
void FAvaMediaEditorModule::AddEditorToolbarButtons()
```

[Разбор связанной реализации](symbols-0839.md#sym-838785)

<a id="sym-838810"></a>

## FAvaMediaEditorModule::RemoveEditorToolbarButtons

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 37 · prototype

```
void FAvaMediaEditorModule::RemoveEditorToolbarButtons()
```

[Разбор связанной реализации](symbols-0839.md#sym-838787)

<a id="sym-838811"></a>

## FAvaMediaEditorModule::GetToolbarBroadcastButtonIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 38 · prototype

```
FSlateIcon FAvaMediaEditorModule::GetToolbarBroadcastButtonIcon() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838780)

<a id="sym-838812"></a>

## FAvaMediaEditorModule::OpenBroadcastEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 40 · prototype

```
void FAvaMediaEditorModule::OpenBroadcastEditor(const TArray<FString> & InArguments)
```

[Разбор связанной реализации](symbols-0839.md#sym-838788)

<a id="sym-838813"></a>

## FAvaMediaEditorModule::InitExtensibilityManagers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 43 · prototype

```
void FAvaMediaEditorModule::InitExtensibilityManagers()
```

[Разбор связанной реализации](symbols-0839.md#sym-838789)

<a id="sym-838814"></a>

## FAvaMediaEditorModule::ResetExtensibilityManagers

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 44 · prototype

```
void FAvaMediaEditorModule::ResetExtensibilityManagers()
```

[Разбор связанной реализации](symbols-0839.md#sym-838790)

<a id="sym-838815"></a>

## FAvaMediaEditorModule::RegisterCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 47 · prototype

```
void FAvaMediaEditorModule::RegisterCustomizations() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838791)

Комментарий исходника

```
Register details view customizations.
```

<a id="sym-838816"></a>

## FAvaMediaEditorModule::UnregisterCustomizations

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 50 · prototype

```
void FAvaMediaEditorModule::UnregisterCustomizations() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838792)

Комментарий исходника

```
Unregister details view customizations.
```

<a id="sym-838817"></a>

## FAvaMediaEditorModule::PostEngineInit

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 53 · prototype

```
void FAvaMediaEditorModule::PostEngineInit()
```

[Разбор связанной реализации](symbols-0839.md#sym-838793)

<a id="sym-838818"></a>

## FAvaMediaEditorModule::HandleMapChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 54 · prototype

```
void FAvaMediaEditorModule::HandleMapChanged(UWorld * InWorld,EMapChangeType InMapChangeType)
```

[Разбор связанной реализации](symbols-0839.md#sym-838794)

<a id="sym-838819"></a>

## FAvaMediaEditorModule::RegisterRundownFilterExpressionFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 61 · prototype

```
void FAvaMediaEditorModule::RegisterRundownFilterExpressionFactory(InArgsType &&...InArgs)
```

[Разбор связанной реализации](symbols-0839.md#sym-838795)

<a id="sym-838820"></a>

## FAvaMediaEditorModule::RegisterRundownFilterSuggestionFactory

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 68 · prototype

```
void FAvaMediaEditorModule::RegisterRundownFilterSuggestionFactory(InArgsType &&...InArgs)
```

[Разбор связанной реализации](symbols-0839.md#sym-838796)

<a id="sym-838821"></a>

## FAvaMediaEditorModule::RegisterRundownFilterExpressionFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 70 · prototype

```
void FAvaMediaEditorModule::RegisterRundownFilterExpressionFactories()
```

[Разбор связанной реализации](symbols-0839.md#sym-838797)

<a id="sym-838822"></a>

## FAvaMediaEditorModule::RegisterRundownFilterSuggestionFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorModule.h, строка 72 · prototype

```
void FAvaMediaEditorModule::RegisterRundownFilterSuggestionFactories()
```

[Разбор связанной реализации](symbols-0839.md#sym-838798)

<a id="sym-838823"></a>

## UAvaMediaEditorSettings::UAvaMediaEditorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorSettings.cpp, строка 5 · function

```
UAvaMediaEditorSettings::UAvaMediaEditorSettings()
```

AST · строки 5–15

```
7 Записывает в CategoryName значение TEXT("Motion Design")
8 Записывает в SectionName значение TEXT("Playback & Broadcast")
10 Записывает в PlaybackDefaultNodeColor значение FLinearColor(1.f, 1.f, 1.f, 1.f)
11 Записывает в PlaybackChannelsNodeColor значение FLinearColor(1.f, 0.1f, 0.f, 1.f)
12 Записывает в PlaybackPlayerNodeColor значение FLinearColor(0.f, 1.f, 0.f, 1.f)
13 Записывает в PlaybackEventNodeColor значение FLinearColor(1.f, 0.f, 0.f, 1.f)
14 Записывает в PlaybackActionNodeColor значение FLinearColor(0.190525f, 0.583898f, 1.0f, 1.0f)
```

<a id="sym-838824"></a>

## UAvaMediaEditorSettings::GetSingletonInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorSettings.cpp, строка 17 · function

```
UAvaMediaEditorSettings * UAvaMediaEditorSettings::GetSingletonInstance()
```

AST · строки 17–27

```
19 Объявляет — UAvaMediaEditorSettings* const DefaultSettings = GetMutableDefault<UAvaMediaEditorSettings>();
20 Объявляет — static bool bInitialized = false;
21 Если (!bInitialized)
23   Записывает в bInitialized значение true
24   Вызывает DefaultSettings->SetFlags(RF_Transactional)
26 Возвращает DefaultSettings
```

<a id="sym-838825"></a>

## UAvaMediaEditorSettings::UAvaMediaEditorSettings

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorSettings.h, строка 14 · prototype

```
UAvaMediaEditorSettings::UAvaMediaEditorSettings()
```

[Разбор связанной реализации](symbols-0839.md#sym-838823)

<a id="sym-838826"></a>

## UAvaMediaEditorSettings::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorSettings.h, строка 16 · function

```
const UAvaMediaEditorSettings & UAvaMediaEditorSettings::Get()
```

Границы Ctags · строки 16–16

```
16 Возвращает *GetSingletonInstance()
```

<a id="sym-838827"></a>

## UAvaMediaEditorSettings::GetMutable

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorSettings.h, строка 17 · function

```
UAvaMediaEditorSettings & UAvaMediaEditorSettings::GetMutable()
```

Границы Ctags · строки 17–17

```
17 Возвращает *GetSingletonInstance()
```

<a id="sym-838828"></a>

## UAvaMediaEditorSettings::GetSingletonInstance

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorSettings.h, строка 50 · prototype

```
UAvaMediaEditorSettings * UAvaMediaEditorSettings::GetSingletonInstance()
```

[Разбор связанной реализации](symbols-0839.md#sym-838824)

<a id="sym-838829"></a>

## FAvaMediaEditorStyle::FAvaMediaEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorStyle.cpp, строка 17 · function

```
FAvaMediaEditorStyle::FAvaMediaEditorStyle()
```

AST · строки 17–151

```
18 Инициализирует — : FSlateStyleSet(TEXT("AvaMediaEditor"))
20 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
22 Объявляет — const FVector2D Icon12x12(12.0f, 12.0f);
23 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
24 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
25 Объявляет — const FVector2D Icon64x64(64.0f, 64.0f);
27 Объявляет — const TSharedPtr<IPlugin> Plugin = IPluginManager::Get().FindPlugin(UE_PLUGIN_NAME);
28 Вызывает check(Plugin.IsValid())
30 Вызывает SetContentRoot(Plugin->GetBaseDir() / TEXT("Resources"))
33 Вызывает Set("ClassIcon.AvaPlaybackGraph", new IMAGE_BRUSH("Icons/MediaIcons/AvaPlaybackIcon_16x" , Icon16x16))
34 Вызывает Set("ClassThumbnail.AvaPlaybackGraph", new IMAGE_BRUSH("Icons/MediaIcons/AvaPlaybackIcon_64x", Icon64x64))
35 Вызывает Set("ClassIcon.AvaRundown", new IMAGE_BRUSH("Icons/MediaIcons/AvaRundownIcon_16x" , Icon16x16))
36 Вызывает Set("ClassThumbnail.AvaRundown", new IMAGE_BRUSH("Icons/MediaIcons/AvaRundownIcon_64x", Icon64x64))
37 Вызывает Set("ClassIcon.AvaRundownMacroCollection", new IMAGE_BRUSH("Icons/MediaIcons/AvaRundownMacroCollectionIcon_16x" , Icon16x16))
38 Вызывает Set("ClassThumbnail.AvaRundownMacroCollection", new IMAGE_BRUSH("Icons/MediaIcons/AvaRundownMacroCollectionIcon_64x", Icon64x64))
41 Вызывает Set("AvaRundown.AddPage" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/AddPage" , Icon16x16))
42 Вызывает Set("AvaRundown.AddTemplate" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/AddPage" , Icon16x16))
43 Вызывает Set("AvaRundown.CreatePageInstanceFromTemplate" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/AddPage" , Icon16x16))
44 Вызывает Set("AvaRundown.CreateComboTemplate", new IMAGE_BRUSH_SVG("Icons/MediaIcons/AddPage" , Icon16x16))
45 Вызывает Set("AvaRundown.RemovePage" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/RemovePage" , Icon16x16))
46 Вызывает Set("AvaRundown.RenumberPage" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/RenumberPage" , Icon16x16))
47 Вызывает Set("AvaRundown.ReimportPage" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/ReimportPage" , Icon16x16))
48 Вызывает Set("AvaRundown.EditPageSource" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/OpenAsset" , Icon16x16))
49 Вызывает Set("AvaRundown.Play" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/Play" , Icon16x16))
50 Вызывает Set("AvaRundown.UpdateValues" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/UpdateValues" , Icon16x16))
51 Вызывает Set("AvaRundown.Stop" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/Stop" , Icon16x16))
52 Вызывает Set("AvaRundown.ForceStop" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/Stop" , Icon16x16))
53 Вызывает Set("AvaRundown.Continue" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/Continue" , Icon16x16))
54 Вызывает Set("AvaRundown.PlayNext" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/PlayNext" , Icon16x16))
55 Вызывает Set("AvaRundown.PreviewFrame" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/PreviewFrame" , Icon16x16))
56 Вызывает Set("AvaRundown.PreviewPlay" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/Play" , Icon16x16))
57 Вызывает Set("AvaRundown.PreviewStop" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/Stop" , Icon16x16))
58 Вызывает Set("AvaRundown.PreviewForceStop", new IMAGE_BRUSH_SVG("Icons/MediaIcons/Stop" , Icon16x16))
59 Вызывает Set("AvaRundown.PreviewContinue" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/Continue" , Icon16x16))
60 Вызывает Set("AvaRundown.PreviewPlayNext" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/PlayNext" , Icon16x16))
61 Вызывает Set("AvaRundown.TakeToProgram" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/Play" , Icon16x16))
64 Вызывает Set("AvaRundown.LoadAllPages" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/LoadPage", Icon16x16))
65 Вызывает Set("AvaRundown.LoadNextPages" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/LoadPage", Icon16x16))
66 Вызывает Set("AvaRundown.LoadSelectedPages", new IMAGE_BRUSH_SVG("Icons/MediaIcons/LoadPage", Icon16x16))
69 Вызывает Set("AvaMediaEditor.OutputIcon" , new IMAGE_BRUSH("Icons/MediaIcons/MediaOutput" , Icon20x20))
70 Вызывает Set("AvaMediaEditor.BroadcastIcon" , new IMAGE_BRUSH("Icons/MediaIcons/MediaOutput" , Icon20x20))
71 Вызывает Set("AvaMediaEditor.BroadcastClient" , new IMAGE_BRUSH("Icons/MediaIcons/BroadcastClient" , Icon64x64))
72 Вызывает Set("AvaMediaEditor.BroadcastServer" , new IMAGE_BRUSH("Icons/MediaIcons/BroadcastServer" , Icon64x64))
73 Вызывает Set("AvaMediaEditor.BroadcastClient.Small", new IMAGE_BRUSH("Icons/MediaIcons/BroadcastClient" , Icon20x20))
74 Вызывает Set("AvaMediaEditor.BroadcastServer.Small", new IMAGE_BRUSH("Icons/MediaIcons/BroadcastServer" , Icon20x20))
75 Вызывает Set("AvaMediaEditor.BroadcastOffline" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/BroadcastOffline" , Icon16x16))
76 Вызывает Set("AvaMediaEditor.BroadcastError" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/BroadcastError" , Icon16x16))
77 Вызывает Set("AvaMediaEditor.BroadcastWarning" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/BroadcastWarning" , Icon16x16))
78 Вызывает Set("AvaMediaEditor.BroadcastLive" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/BroadcastLive" , Icon16x16))
79 Вызывает Set("AvaMediaEditor.BroadcastIdle" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/BroadcastIdle" , Icon16x16))
82 Вызывает Set("AvaMediaEditor.ChannelTypeProgram" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/ChannelTypeProgram" , Icon16x16))
83 Вызывает Set("AvaMediaEditor.ChannelTypePreview" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/ChannelTypePreview" , Icon16x16))
92 Вызывает Set("AvaMediaEditor.MediaAssetStatus", new IMAGE_BRUSH("Icons/MediaIcons/MediaStatus", Icon16x16))
93 Вызывает Set("AvaMediaEditor.MediaSyncStatus", new IMAGE_BRUSH("Icons/MediaIcons/MediaSyncStatus", Icon16x16))
94 Вызывает Set("AvaMediaEditor.MediaPreviewing", new IMAGE_BRUSH("Icons/MediaIcons/MediaPreviewing", Icon16x16))
95 Вызывает Set("AvaMediaEditor.MediaPlaying", new IMAGE_BRUSH("Icons/MediaIcons/MediaPlaying", Icon16x16))
98 Вызывает Set("AvaMediaEditor.MediaOutputOffline" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/MediaOutputOffline" , Icon16x16))
99 Вызывает Set("AvaMediaEditor.MediaOutputIdle" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/MediaOutputIdle" , Icon16x16))
100 Вызывает Set("AvaMediaEditor.MediaOutputPreparing" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/MediaOutputPreparing", Icon16x16))
101 Вызывает Set("AvaMediaEditor.MediaOutputLive" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/MediaOutputLive" , Icon16x16))
102 Вызывает Set("AvaMediaEditor.MediaOutputLiveWarn" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/MediaOutputLiveWarn" , Icon16x16))
103 Вызывает Set("AvaMediaEditor.MediaOutputError" , new IMAGE_BRUSH_SVG("Icons/MediaIcons/MediaOutputError" , Icon16x16))
106 Вызывает Set("AvaMediaEditor.TransitionModeReuse", new IMAGE_BRUSH_SVG("Icons/MediaIcons/Recycling", Icon16x16))
109 Вызывает Set("AvaMediaEditor.Checkerboard" , new IMAGE_BRUSH("Images/AvaPreviewCheckerboard", Icon16x16, FLinearColor::White, ESlateBrushTileType::Both))
112 Объявляет — const FButtonStyle& AppStyle_SimpleButton = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("SimpleButton");
114 Вызывает Set("AvaMediaEditor.BorderlessButton", FButtonStyle(AppStyle_SimpleButton))
116 Объявляет — const FButtonStyle& MenuButtonStyleGreen = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("FlatButton.Success");
117 Вызывает Set("AvaMediaEditor.ButtonGreen", MenuButtonStyleGreen)
118 Объявляет — const FButtonStyle& MenuButtonStyleRed = FAppStyle::Get().GetWidgetStyle<FButtonStyle>("FlatButton.Danger");
119 Вызывает Set("AvaMediaEditor.ButtonRed", MenuButtonStyleRed)
121 Объявляет — const FToolBarStyle& SlimToolbarStyle = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar");
122 Вызывает Set("AvaMediaEditor.ToolBar", SlimToolbarStyle)
123 Объявляет — const FButtonStyle& MenuButtonStyle = SlimToolbarStyle.ButtonStyle;
125 Объявляет — FToolBarStyle SlimToolbarStyleOverrideRedButton = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar");
126 Вызывает SlimToolbarStyleOverrideRedButton.SetButtonStyle(GetWidgetStyle<FButtonStyle>("AvaMediaEditor.ButtonRed"))
127 Вызывает SlimToolbarStyleOverrideRedButton.ButtonStyle.SetDisabled(MenuButtonStyle.Disabled)
128 Вызывает Set("AvaMediaEditor.ToolBarRedButtonOverride", SlimToolbarStyleOverrideRedButton)
130 Объявляет — FToolBarStyle SlimToolbarStyleOverrideGreenButton = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("SlimToolBar");
131 Вызывает SlimToolbarStyleOverrideGreenButton.SetButtonStyle(GetWidgetStyle<FButtonStyle>("AvaMediaEditor.ButtonGreen"))
132 Вызывает SlimToolbarStyleOverrideGreenButton.ButtonStyle.SetDisabled(MenuButtonStyle.Disabled)
133 Вызывает Set("AvaMediaEditor.ToolBarGreenButtonOverride", SlimToolbarStyleOverrideGreenButton)
135 Объявляет — const FToolBarStyle& CalloutToolbarStyleOverride = FAppStyle::Get().GetWidgetStyle<FToolBarStyle>("CalloutToolbar");
136 Вызывает Set("AvaMediaEditor.CalloutToolbar", CalloutToolbarStyleOverride)
138 Вызывает Set("TableView.ActivePageBrush", new FSlateColorBrush(FLinearColor(0.05f, 0.1f, 0.05f, 0.5f)))
139 Вызывает Set("TableView.Hovered.ActivePageBrush", new FSlateColorBrush(FLinearColor(0.05f, 0.2f, 0.05f, 0.5f)))
140 Вызывает Set("TableView.Selected.ActivePageBrush", new FSlateColorBrush(FLinearColor(0.05f, 0.3f, 0.05f, 0.5f)))
141 Вызывает Set("TableView.DisabledPageBrush", new FSlateColorBrush(FLinearColor(0.1f, 0.05f, 0.05f, 0.5f)))
142 Вызывает Set("TableView.Hovered.DisabledPageBrush", new FSlateColorBrush(FLinearColor(0.2f, 0.05f, 0.05f, 0.5f)))
143 Вызывает Set("TableView.Selected.DisabledPageBrush", new FSlateColorBrush(FLinearColor(0.3f, 0.05f, 0.05f, 0.5f)))
146 Вызывает Set("AvaMediaEditor.AssetColors.Rundown", FLinearColor::MakeFromHSV8(36, 221, 170))
147 Вызывает Set("AvaMediaEditor.AssetColors.RundownMacroCollection", FLinearColor::MakeFromHSV8(36, 221, 124))
148 Вызывает Set("AvaMediaEditor.AssetColors.Playback", FLinearColor::MakeFromHSV8(36, 221, 105))
150 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-838830"></a>

## FAvaMediaEditorStyle::~FAvaMediaEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorStyle.cpp, строка 153 · function

```
FAvaMediaEditorStyle::~FAvaMediaEditorStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 153–156

```
155 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-838831"></a>

## FAvaMediaEditorStyle::Get

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorStyle.h, строка 10 · function

```
FAvaMediaEditorStyle & FAvaMediaEditorStyle::Get()
```

Границы Ctags · строки 10–14

```
12 Объявляет — static FAvaMediaEditorStyle Instance;
13 Возвращает Instance
```

<a id="sym-838832"></a>

## FAvaMediaEditorStyle::FAvaMediaEditorStyle

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorStyle.h, строка 16 · prototype

```
FAvaMediaEditorStyle::FAvaMediaEditorStyle()
```

[Разбор связанной реализации](symbols-0839.md#sym-838829)

<a id="sym-838833"></a>

## FAvaMediaEditorUtils::GetChannelStatusBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorUtils.cpp, строка 5 · function

```
const FSlateBrush * FAvaMediaEditorUtils::GetChannelStatusBrush(EAvaBroadcastChannelState InChannelState,EAvaBroadcastIssueSeverity InChannelIssueSeverity)
```

AST · строки 5–29

```
7 Если (InChannelState == EAvaBroadcastChannelState::Live)
9   Выбор ветви — switch (InChannelIssueSeverity)
11     Ветка EAvaBroadcastIssueSeverity::None
12       Возвращает FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.BroadcastLive")
13     Ветка EAvaBroadcastIssueSeverity::Warnings
14       Возвращает FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.BroadcastWarning")
15     Ветка EAvaBroadcastIssueSeverity::Errors
16       Возвращает FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.BroadcastError")
19 Иначе
19   Если (InChannelState == EAvaBroadcastChannelState::Idle)
21     Возвращает FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.BroadcastIdle")
23   Иначе
25     Возвращает FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.BroadcastOffline")
28 Возвращает FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.BroadcastIdle")
```

<a id="sym-838834"></a>

## FAvaMediaEditorUtils::GetChannelStatusText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorUtils.cpp, строка 31 · function

```
FText FAvaMediaEditorUtils::GetChannelStatusText(EAvaBroadcastChannelState InChannelState,EAvaBroadcastIssueSeverity InChannelIssueSeverity)
```

AST · строки 31–35

```
34 Возвращает StaticEnum<EAvaBroadcastChannelState>()->GetDisplayNameTextByIndex(static_cast<int32>(InChannelState))
```

<a id="sym-838835"></a>

## FAvaMediaEditorUtils::GetChannelStatusBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorUtils.h, строка 11 · prototype

```
const FSlateBrush * FAvaMediaEditorUtils::GetChannelStatusBrush(EAvaBroadcastChannelState InChannelState,EAvaBroadcastIssueSeverity InChannelIssueSeverity)
```

[Разбор связанной реализации](symbols-0839.md#sym-838833)

<a id="sym-838836"></a>

## FAvaMediaEditorUtils::GetChannelStatusText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/AvaMediaEditorUtils.h, строка 12 · prototype

```
FText FAvaMediaEditorUtils::GetChannelStatusText(EAvaBroadcastChannelState InChannelState,EAvaBroadcastIssueSeverity InChannelIssueSeverity)
```

[Разбор связанной реализации](symbols-0839.md#sym-838834)

<a id="sym-838837"></a>

## FAvaBroadcastAppMode::FAvaBroadcastAppMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AppModes/AvaBroadcastAppMode.cpp, строка 11 · function

```
FAvaBroadcastAppMode::FAvaBroadcastAppMode(const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor,const FName & InModeName)
```

AST · строки 11–15

```
12 Инициализирует — : FApplicationMode(InModeName, FAvaBroadcastAppMode::GetLocalizedMode) , BroadcastEditorWeak(InBroadcastEditor)
14 Пустое тело функции.
```

<a id="sym-838838"></a>

## FAvaBroadcastAppMode::RegisterTabFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AppModes/AvaBroadcastAppMode.cpp, строка 17 · function

```
void FAvaBroadcastAppMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

AST · строки 17–21

```
19 Объявляет — TSharedPtr<FAvaBroadcastEditor> BroadcastEditor = BroadcastEditorWeak.Pin();
20 Вызывает BroadcastEditor->PushTabFactories(TabFactories)
```

<a id="sym-838839"></a>

## FAvaBroadcastAppMode::GetLocalizedMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AppModes/AvaBroadcastAppMode.cpp, строка 23 · function

```
FText FAvaBroadcastAppMode::GetLocalizedMode(const FName InMode)
```

AST · строки 23–37

```
25 Объявляет — static TMap<FName, FText> LocModes;
27 Если (LocModes.Num() == 0)
29   Вызывает LocModes.Add(DefaultMode, LOCTEXT("Broadcast_DefaultMode", "Default"))
32 Вызывает check(InMode != NAME_None)
33 Объявляет — const FText* OutDesc = LocModes.Find(InMode);
34 Вызывает check(OutDesc)
36 Возвращает *OutDesc
```

<a id="sym-838840"></a>

## FAvaBroadcastAppMode::FAvaBroadcastAppMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AppModes/AvaBroadcastAppMode.h, строка 18 · prototype

```
FAvaBroadcastAppMode::FAvaBroadcastAppMode(const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor,const FName & InModeName)
```

[Разбор связанной реализации](symbols-0839.md#sym-838837)

<a id="sym-838841"></a>

## FAvaBroadcastAppMode::RegisterTabFactories

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AppModes/AvaBroadcastAppMode.h, строка 19 · prototype

```
void FAvaBroadcastAppMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0839.md#sym-838838)

<a id="sym-838842"></a>

## FAvaBroadcastAppMode::GetLocalizedMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AppModes/AvaBroadcastAppMode.h, строка 23 · prototype

```
FText FAvaBroadcastAppMode::GetLocalizedMode(const FName InMode)
```

[Разбор связанной реализации](symbols-0839.md#sym-838839)

<a id="sym-838843"></a>

## FAvaBroadcastDefaultMode::FAvaBroadcastDefaultMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AppModes/AvaBroadcastDefaultMode.cpp, строка 13 · function

```
FAvaBroadcastDefaultMode::FAvaBroadcastDefaultMode(const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

AST · строки 13–67

```
14 Инициализирует — : FAvaBroadcastAppMode(InBroadcastEditor, FAvaBroadcastAppMode::DefaultMode)
16 Записывает в WorkspaceMenuCategory значение FWorkspaceItem::NewGroup(LOCTEXT("WorkspaceMenu_AvaBroadcast", "Motion Design Broadcast"))
18 Вызывает check(InBroadcastEditor.IsValid())
19 Записывает в TabLayout значение FTabManager::NewLayout("MotionDesignBroadcastEditor_Default_Layout_V1") ->AddArea ( FTabManager::NewPrimaryArea() ->SetOrientation(Orient_Vertical) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Horizontal) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.75f) ->AddTab(FAvaBroadcastChannelsTabFactory::TabID, ETabState::OpenedTab) ->SetForegroundTab(FAvaBroadcastChannelsTabFactory::TabID) ->SetHideTabWell(true) ) ->Split ( FTabManager::NewSplitter() ->SetOrientation(Orient_Vertical) ->SetSizeCoefficient(0.25f) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(FAvaBroadcastOutputsTabFactory::TabID, ETabState::OpenedTab) ->SetForegroundTab(FAvaBroadcastOutputsTabFactory::TabID) ) ->Split ( FTabManager::NewStack() ->SetSizeCoefficient(0.5f) ->AddTab(FAvaBroadcastDetailsTabFactory::TabID, ETabState::OpenedTab) ->SetForegroundTab(FAvaBroadcastDetailsTabFactory::TabID) ) ) ) )
59 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaBroadcastChannelsTabFactory>(InBroadcastEditor))
60 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaBroadcastOutputsTabFactory>(InBroadcastEditor))
61 Вызывает TabFactories.RegisterFactory(MakeShared<FAvaBroadcastDetailsTabFactory>(InBroadcastEditor))
64 Объявляет — IAvaMediaEditorModule& AvaMediaEditorModule = IAvaMediaEditorModule::Get();
65 Записывает в ToolbarExtender значение AvaMediaEditorModule.GetBroadcastToolBarExtensibilityManager()->GetAllExtenders()
66 Вызывает InBroadcastEditor->ExtendToolBar(ToolbarExtender)
```

<a id="sym-838844"></a>

## FAvaBroadcastDefaultMode::FAvaBroadcastDefaultMode

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AppModes/AvaBroadcastDefaultMode.h, строка 10 · prototype

```
FAvaBroadcastDefaultMode::FAvaBroadcastDefaultMode(const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

[Разбор связанной реализации](symbols-0839.md#sym-838843)

<a id="sym-838845"></a>

## FAvaBroadcastEditor::~FAvaBroadcastEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 33 · function

```
FAvaBroadcastEditor::~FAvaBroadcastEditor()
```

AST · строки 33–45

```
35 Если (UObjectInitialized())
37   Объявляет — UAvaMediaSettings& AvaMediaSettings = UAvaMediaSettings::GetMutable();
38   Вызывает AvaMediaSettings.OnSettingChanged().RemoveAll(this)
41 Если (BroadcastWeak.IsValid())
43   Вызывает BroadcastWeak->RemoveChangeListener(this)
```

<a id="sym-838846"></a>

## FAvaBroadcastEditor::OpenBroadcastEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 47 · function

```
void FAvaBroadcastEditor::OpenBroadcastEditor()
```

AST · строки 47–59

```
49 Если (BroadcastEditor.IsValid() && BroadcastEditor->IsHosted())
51   Вызывает BroadcastEditor->BringToolkitToFront()
53 Иначе
55   Вызывает BroadcastEditor.Reset()
56   Записывает в BroadcastEditor значение MakeShared<FAvaBroadcastEditor>(FPrivateToken())
57   Вызывает BroadcastEditor->InitBroadcastEditor(&UAvaBroadcast::Get())
```

<a id="sym-838847"></a>

## FAvaBroadcastEditor::SelectOutputTile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 61 · function

```
void FAvaBroadcastEditor::SelectOutputTile(const TSharedPtr<FAvaBroadcastOutputTileItem> & InOutputTile)
```

AST · строки 61–68

```
63 Если (SelectedOutputTileWeak != InOutputTile)
65   Записывает в SelectedOutputTileWeak значение InOutputTile
66   Вызывает OnOutputTileSelectionChanged.Broadcast(InOutputTile)
```

<a id="sym-838848"></a>

## FAvaBroadcastEditor::GetSelectedOutputTile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 70 · function

```
TSharedPtr<FAvaBroadcastOutputTileItem> FAvaBroadcastEditor::GetSelectedOutputTile() const
```

Возвращает результат SelectedOutputTileWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–73

```
72 Возвращает SelectedOutputTileWeak.Pin()
```

<a id="sym-838849"></a>

## FAvaBroadcastEditor::OnClose

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 75 · function

```
void FAvaBroadcastEditor::OnClose()
```

AST · строки 75–82

```
77 Вызывает FWorkflowCentricApplication::OnClose()
78 Если (BroadcastEditor.IsValid() && this == BroadcastEditor.Get())
80   Вызывает BroadcastEditor.Reset()
```

<a id="sym-838850"></a>

## FAvaBroadcastEditor::InitBroadcastEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 84 · function

```
void FAvaBroadcastEditor::InitBroadcastEditor(UAvaBroadcast * InBroadcast)
```

AST · строки 84–112

```
86 Записывает в BroadcastWeak значение InBroadcast
88 Если (InBroadcast)
90   Вызывает InBroadcast->AddChangeListener(FOnAvaBroadcastChanged::FDelegate::CreateSP(this , &FAvaBroadcastEditor::OnBroadcastChanged))
94 Объявляет — UAvaMediaSettings& AvaMediaSettings = UAvaMediaSettings::GetMutable();
95 Вызывает AvaMediaSettings.OnSettingChanged().AddRaw(this, &FAvaBroadcastEditor::OnAvaMediaSettingsChanged)
97 Вызывает CreateDefaultCommands()
99 Объявляет — const FName BroadcastEditorAppName(TEXT("MotionDesignBroadcastEditorApp"));
100 Объявляет — constexpr bool bCreateDefaultStandaloneMenu = true;
101 Объявляет — constexpr bool bCreateDefaultToolbar = true;
103 Вызывает InitAssetEditor(EToolkitMode::Standalone , nullptr , BroadcastEditorAppName , FTabManager::FLayout::NullLayout , bCreateDefaultStandaloneMenu , bCreateDefaultToolbar , InBroadcast)
111 Вызывает RegisterApplicationModes()
```

<a id="sym-838851"></a>

## FAvaBroadcastEditor::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 114 · function

```
void FAvaBroadcastEditor::OnBroadcastChanged(EAvaBroadcastChange ChangedEvent)
```

AST · строки 114–122

```
116 Если (EnumHasAnyFlags(ChangedEvent, EAvaBroadcastChange::CurrentProfile))
118   Объявляет — TSharedPtr<FAvaBroadcastOutputTileItem> NullItem;
119   Записывает в SelectedOutputTileWeak значение NullItem
120   Вызывает OnOutputTileSelectionChanged.Broadcast(NullItem)
```

<a id="sym-838852"></a>

## FAvaBroadcastEditor::OnAvaMediaSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 124 · function

```
void FAvaBroadcastEditor::OnAvaMediaSettingsChanged(UObject *,FPropertyChangedEvent &)
```

AST · строки 124–130

```
126 Если (BroadcastWeak.IsValid())
128   Вызывает BroadcastWeak->GetCurrentProfile().UpdateChannels(true)
```

<a id="sym-838853"></a>

## FAvaBroadcastEditor::SaveAsset_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 132 · function

```
void FAvaBroadcastEditor::SaveAsset_Execute()
```

AST · строки 132–139

```
134 Вызывает FWorkflowCentricApplication::SaveAsset_Execute()
135 Если (BroadcastWeak.IsValid())
137   Вызывает BroadcastWeak->SaveBroadcast()
```

<a id="sym-838854"></a>

## FAvaBroadcastEditor::GetToolkitFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 141 · function

```
FName FAvaBroadcastEditor::GetToolkitFName() const
```

Возвращает результат TEXT с аргументами "AvaBroadcastEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает TEXT("AvaBroadcastEditor")
```

<a id="sym-838855"></a>

## FAvaBroadcastEditor::GetBaseToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 146 · function

```
FText FAvaBroadcastEditor::GetBaseToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "BroadcastAppLabel", "Motion Design Broadcast Editor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 146–149

```
148 Возвращает LOCTEXT("BroadcastAppLabel", "Motion Design Broadcast Editor")
```

<a id="sym-838856"></a>

## FAvaBroadcastEditor::GetToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 151 · function

```
FText FAvaBroadcastEditor::GetToolkitName() const
```

Возвращает результат LOCTEXT с аргументами "BroadcastAppName", "Broadcast". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–154

```
153 Возвращает LOCTEXT("BroadcastAppName", "Broadcast")
```

<a id="sym-838857"></a>

## FAvaBroadcastEditor::GetToolkitToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 156 · function

```
FText FAvaBroadcastEditor::GetToolkitToolTipText() const
```

AST · строки 156–167

```
158 Если (IAvaMediaModule::Get().IsPlaybackServerStarted())
160   Возвращает LOCTEXT("BroadcastServerAppToolTip", "Motion Design Broadcast: Playback Server running")
162 Иначе
162   Если (IAvaMediaModule::Get().IsPlaybackClientStarted())
164     Возвращает LOCTEXT("BroadcastClientAppToolTip", "Motion Design Broadcast: Playback Client running")
166 Возвращает LOCTEXT("BroadcastAppToolTip", "Motion Design Broadcast")
```

<a id="sym-838858"></a>

## FAvaBroadcastEditor::GetWorldCentricTabPrefix

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 169 · function

```
FString FAvaBroadcastEditor::GetWorldCentricTabPrefix() const
```

AST · строки 169–172

```
171 Возвращает LOCTEXT("BroadcastScriptPrefix", "Script ").ToString()
```

<a id="sym-838859"></a>

## FAvaBroadcastEditor::GetWorldCentricTabColorScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 174 · function

```
FLinearColor FAvaBroadcastEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FLinearColor с аргументами 0.0f, 0.0f, 0.3f, 0.5f. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 174–177

```
176 Возвращает FLinearColor(0.0f, 0.0f, 0.3f, 0.5f)
```

<a id="sym-838860"></a>

## FAvaBroadcastEditor::GetDefaultTabIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 179 · function

```
const FSlateBrush * FAvaBroadcastEditor::GetDefaultTabIcon() const
```

AST · строки 179–182

```
181 Возвращает IAvaMediaEditorModule::Get().GetToolbarBroadcastButtonIcon().GetIcon()
```

<a id="sym-838861"></a>

## FAvaBroadcastEditor::GetBroadcastObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 184 · function

```
UAvaBroadcast * FAvaBroadcastEditor::GetBroadcastObject() const
```

Возвращает результат BroadcastWeak.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–187

```
186 Возвращает BroadcastWeak.Get()
```

<a id="sym-838862"></a>

## FAvaBroadcastEditor::ExtendToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 189 · function

```
void FAvaBroadcastEditor::ExtendToolBar(TSharedPtr<FExtender> Extender)
```

AST · строки 189–195

```
191 Вызывает Extender->AddToolBarExtension("Asset" , EExtensionHook::After , ToolkitCommands , FToolBarExtensionDelegate::CreateSP(this, &FAvaBroadcastEditor::FillPlayToolBar))
```

<a id="sym-838863"></a>

## FAvaBroadcastEditor::FillPlayToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 197 · function

```
void FAvaBroadcastEditor::FillPlayToolBar(FToolBarBuilder & ToolBarBuilder)
```

AST · строки 197–388

```
199 Объявляет — TWeakObjectPtr<UAvaBroadcast> Broadcast = GetBroadcastObject();
202 Вызывает ToolBarBuilder.BeginSection(TEXT("Player"))
204 Вызывает ToolBarBuilder.AddToolBarButton( FUIAction(FExecuteAction::CreateSP(this, &FAvaBroadcastEditor::AddChannel) , FCanExecuteAction::CreateSP(this, &FAvaBroadcastEditor::CanAddChannel)) , NAME_None , LOCTEXT("NewChannel_Label", "New Channel") , LOCTEXT("NewChannel_ToolTip", "New Channel") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Plus") )
213 Вызывает ToolBarBuilder.AddToolBarButton(FUIAction(FExecuteAction::CreateLambda([Broadcast] { Broadcast->StartBroadcast(); }), FCanExecuteAction::CreateLambda([Broadcast] { return Broadcast.IsValid() && !Broadcast->IsBroadcastingAllChannels(); })) , NAME_None , LOCTEXT("Play_Label", "Start All Channels") , LOCTEXT("Play_ToolTip", "Starts Broadcast on all Idle Channels") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Play") )
227 Вызывает ToolBarBuilder.AddToolBarButton(FUIAction(FExecuteAction::CreateLambda([Broadcast] { Broadcast->StopBroadcast(); }), FCanExecuteAction::CreateLambda([Broadcast] { return Broadcast.IsValid() && Broadcast->IsBroadcastingAnyChannel(); })) , NAME_None , LOCTEXT("Stop_Label", "Stop All Channels") , LOCTEXT("Stop_ToolTip", "Stops Broadcast on all Live Channels") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Stop") )
242 Вызывает ToolBarBuilder.EndSection()
243 Вызывает ToolBarBuilder.AddSeparator()
245 Вызывает ToolBarBuilder.BeginSection(TEXT("Preview"))
247 Вызывает ToolBarBuilder.AddToolBarButton(FUIAction(FExecuteAction::CreateLambda([Broadcast] { Broadcast->SetCanShowPreview(!Broadcast->CanShowPreview()); }), FCanExecuteAction::CreateLambda([Broadcast] { return Broadcast.IsValid(); }), FIsActionChecked::CreateLambda([Broadcast] { return Broadcast.IsValid() && Broadcast->CanShowPreview(); })) , NAME_None , LOCTEXT("Preview_Label", "Show Channel Preview") , LOCTEXT("Preview_ToolTip", "Show Channel Preview") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "StaticMeshEditor.SetRealtimePreview") , EUserInterfaceActionType::RadioButton )
266 Вызывает ToolBarBuilder.EndSection()
267 Вызывает ToolBarBuilder.AddSeparator()
269 Вызывает MakeProfilesToolbar(ToolBarBuilder)
271 Вызывает ToolBarBuilder.BeginSection(TEXT("PlaybackServices"))
274 Вызывает ToolBarBuilder.AddToolBarButton(FUIAction(FExecuteAction::CreateLambda([] { StartPlaybackClientAction(); }) , FCanExecuteAction::CreateLambda([] { return !IAvaMediaModule::Get().IsPlaybackClientStarted(); }) , FGetActionCheckState() , FIsActionButtonVisible::CreateLambda([] { return !IAvaMediaModule::Get().IsPlaybackClientStarted(); }) ) , NAME_None , LOCTEXT("PlaybackClientStart_Label", "Start Client") , LOCTEXT("PlaybackClientStart_ToolTip", "Start Playback Client") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Play") )
295 Вызывает ToolBarBuilder.AddToolBarButton(FUIAction(FExecuteAction::CreateLambda([] { IAvaMediaModule::Get().StopPlaybackClient(); }) , FCanExecuteAction::CreateLambda([] { return IAvaMediaModule::Get().IsPlaybackClientStarted(); }) , FGetActionCheckState() , FIsActionButtonVisible::CreateLambda([] { return IAvaMediaModule::Get().IsPlaybackClientStarted(); }) ) , NAME_None , LOCTEXT("PlaybackClientStop_Label", "Stop Client") , TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&FAvaBroadcastEditor::GetStopPlaybackClientTooltip)) , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Stop") )
315 Вызывает ToolBarBuilder.AddToolBarButton(FUIAction(FExecuteAction::CreateLambda([] { IAvaMediaModule::Get().LaunchGameModeLocalPlaybackServer(); }) , FCanExecuteAction::CreateLambda([] { const IAvaMediaModule& AvaMediaModule = IAvaMediaModule::Get(); return AvaMediaModule.IsPlaybackClientStarted() && !AvaMediaModule.IsGameModeLocalPlaybackServerLaunched(); }) , FGetActionCheckState() , FIsActionButtonVisible::CreateLambda([] { return !IAvaMediaModule::Get().IsGameModeLocalPlaybackServerLaunched(); }) ) , NAME_None , LOCTEXT("LaunchLocalServer_Label", "Launch Local Server") , TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&FAvaBroadcastEditor::GetLaunchLocalServerTooltip)) , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Play") )
336 Вызывает ToolBarBuilder.AddToolBarButton(FUIAction(FExecuteAction::CreateLambda([] { IAvaMediaModule::Get().StopGameModeLocalPlaybackServer(); }) , FCanExecuteAction::CreateLambda([] { return IAvaMediaModule::Get().IsGameModeLocalPlaybackServerLaunched(); }) , FGetActionCheckState() , FIsActionButtonVisible::CreateLambda([] { return IAvaMediaModule::Get().IsGameModeLocalPlaybackServerLaunched(); }) ) , NAME_None , LOCTEXT("StopLocalServer_Label", "Stop Local Server") , LOCTEXT("StopLocalServer_ToolTip", "Stops Game Mode Local Server Process") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Stop") )
360 Вызывает ToolBarBuilder.AddToolBarButton(FUIAction(FExecuteAction::CreateLambda([] { IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient(); // Stop all transitions. PlaybackClient.RequestPlayableTransitionStop(FGuid(), NAME_None); // Stop and unload all playbacks. PlaybackClient.RequestPlayback(FGuid(), FSoftObjectPath(), FString(), EAvaPlaybackAction::Unload); // Stop all broadcast channels. PlaybackClient.RequestBroadcast(TEXT(""), FName(), TArray<UMediaOutput*>(), EAvaBroadcastAction::Stop); }) , FCanExecuteAction::CreateLambda([] { IAvaMediaModule& MediaModule = IAvaMediaModule::Get(); return MediaModule.IsPlaybackClientStarted() && MediaModule.GetPlaybackClient().GetNumConnectedServers() > 0; }) , FGetActionCheckState() , FIsActionButtonVisible() ) , NAME_None , LOCTEXT("PlaybackClientResetServers_Label", "Reset Server(s)") , LOCTEXT("PlaybackClientResetServers_ToolTip", "Reset (i.e. stop and unload) all playback instances and broadcast channels on all connected servers.") , FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.Toolbar.Stop") )
384 Вызывает ToolBarBuilder.EndSection()
385 Вызывает ToolBarBuilder.AddSeparator()
387 Вызывает ToolBarBuilder.MakeWidget()
```

<a id="sym-838864"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 214 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0102
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [Broadcast]
215 Вызывает Broadcast->StartBroadcast()
```

<a id="sym-838865"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 218 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0202
```

Лямбда AST · строки 218–220

```
217 Захват лямбды — [Broadcast]
219 Возвращает Broadcast.IsValid() && !Broadcast->IsBroadcastingAllChannels()
```

<a id="sym-838866"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 228 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0302
```

Лямбда AST · строки 228–230

```
227 Захват лямбды — [Broadcast]
229 Вызывает Broadcast->StopBroadcast()
```

<a id="sym-838867"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 232 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0402
```

Лямбда AST · строки 232–234

```
231 Захват лямбды — [Broadcast]
233 Возвращает Broadcast.IsValid() && Broadcast->IsBroadcastingAnyChannel()
```

<a id="sym-838868"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 248 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0502
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [Broadcast]
249 Вызывает Broadcast->SetCanShowPreview(!Broadcast->CanShowPreview())
```

<a id="sym-838869"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 252 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0602
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [Broadcast]
253 Возвращает Broadcast.IsValid()
```

<a id="sym-838870"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 256 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0702
```

Лямбда AST · строки 256–258

```
255 Захват лямбды — [Broadcast]
257 Возвращает Broadcast.IsValid() && Broadcast->CanShowPreview()
```

<a id="sym-838871"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0802

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 275 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0802
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — []
276 Вызывает StartPlaybackClientAction()
```

<a id="sym-838872"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0902

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 279 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0902
```

Лямбда AST · строки 279–281

```
278 Захват лямбды — []
280 Возвращает !IAvaMediaModule::Get().IsPlaybackClientStarted()
```

<a id="sym-838873"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0a02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 284 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0a02
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — []
285 Возвращает !IAvaMediaModule::Get().IsPlaybackClientStarted()
```

<a id="sym-838874"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0b02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 296 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0b02
```

Лямбда AST · строки 296–298

```
295 Захват лямбды — []
297 Вызывает IAvaMediaModule::Get().StopPlaybackClient()
```

<a id="sym-838875"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0c02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 300 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0c02
```

Лямбда AST · строки 300–302

```
299 Захват лямбды — []
301 Возвращает IAvaMediaModule::Get().IsPlaybackClientStarted()
```

<a id="sym-838876"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0d02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 305 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0d02
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — []
306 Возвращает IAvaMediaModule::Get().IsPlaybackClientStarted()
```

<a id="sym-838877"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0e02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 316 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0e02
```

Лямбда AST · строки 316–318

```
315 Захват лямбды — []
317 Вызывает IAvaMediaModule::Get().LaunchGameModeLocalPlaybackServer()
```

<a id="sym-838878"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0f02

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 320 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad0f02
```

Лямбда AST · строки 320–323

```
319 Захват лямбды — []
321 Объявляет — const IAvaMediaModule& AvaMediaModule = IAvaMediaModule::Get();
322 Возвращает AvaMediaModule.IsPlaybackClientStarted() && !AvaMediaModule.IsGameModeLocalPlaybackServerLaunched()
```

<a id="sym-838879"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad1002

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 326 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad1002
```

Лямбда AST · строки 326–328

```
325 Захват лямбды — []
327 Возвращает !IAvaMediaModule::Get().IsGameModeLocalPlaybackServerLaunched()
```

<a id="sym-838880"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad1102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 337 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad1102
```

Лямбда AST · строки 337–339

```
336 Захват лямбды — []
338 Вызывает IAvaMediaModule::Get().StopGameModeLocalPlaybackServer()
```

<a id="sym-838881"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad1202

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 341 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad1202
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — []
342 Возвращает IAvaMediaModule::Get().IsGameModeLocalPlaybackServerLaunched()
```

<a id="sym-838882"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad1302

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 346 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad1302
```

Лямбда AST · строки 346–348

```
345 Захват лямбды — []
347 Возвращает IAvaMediaModule::Get().IsGameModeLocalPlaybackServerLaunched()
```

<a id="sym-838883"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad1402

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 361 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad1402
```

Лямбда AST · строки 361–369

```
360 Захват лямбды — []
362 Объявляет — IAvaPlaybackClient& PlaybackClient = IAvaMediaModule::Get().GetPlaybackClient();
364 Вызывает PlaybackClient.RequestPlayableTransitionStop(FGuid(), NAME_None)
366 Вызывает PlaybackClient.RequestPlayback(FGuid(), FSoftObjectPath(), FString(), EAvaPlaybackAction::Unload)
368 Вызывает PlaybackClient.RequestBroadcast(TEXT(""), FName(), TArray<UMediaOutput*>(), EAvaBroadcastAction::Stop)
```

<a id="sym-838884"></a>

## FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad1502

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 371 · function

```
FAvaBroadcastEditor::FillPlayToolBar::__anon11ef51ad1502
```

Лямбда AST · строки 371–374

```
370 Захват лямбды — []
372 Объявляет — IAvaMediaModule& MediaModule = IAvaMediaModule::Get();
373 Возвращает MediaModule.IsPlaybackClientStarted() && MediaModule.GetPlaybackClient().GetNumConnectedServers() > 0
```

<a id="sym-838885"></a>

## FAvaBroadcastEditor::GetCurrentProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 390 · function

```
FText FAvaBroadcastEditor::GetCurrentProfileName() const
```

AST · строки 390–393

```
392 Возвращает FText::FromName(UAvaBroadcast::Get().GetCurrentProfileName())
```

<a id="sym-838886"></a>

## FAvaBroadcastEditor::MakeProfilesToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 395 · function

```
void FAvaBroadcastEditor::MakeProfilesToolbar(FToolBarBuilder & ToolBarBuilder)
```

AST · строки 395–432

```
397 Вызывает ToolBarBuilder.BeginSection(TEXT("Profiles"))
399 Объявляет — static const FCanExecuteAction DefaultCanExecuteAction(FCanExecuteAction::CreateLambda([]() { return !UAvaBroadcast::Get().IsBroadcastingAnyChannel(); }));
404 Вызывает ToolBarBuilder.AddComboButton(FUIAction(FExecuteAction(), DefaultCanExecuteAction) , FOnGetContent::CreateSP(this, &FAvaBroadcastEditor::MakeProfileComboButton) , TAttribute<FText>(this, &FAvaBroadcastEditor::GetCurrentProfileName) , LOCTEXT("Profile_ToolTip", "Pick between different Profiles") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), "LevelEditor.Profile") , false)
411 Вызывает ToolBarBuilder.SetLabelVisibility(EVisibility::Collapsed)
412 Вызывает ToolBarBuilder.AddToolBarButton(FUIAction(FExecuteAction::CreateLambda([]() { FScopedTransaction Transaction(LOCTEXT("DuplicateProfile", "Duplicate Profile")); UAvaBroadcast& Broadcast = UAvaBroadcast::Get(); Broadcast.Modify(); const bool bResult = Broadcast.DuplicateCurrentProfile(); if (!bResult) { Transaction.Cancel(); } }) , DefaultCanExecuteAction) , NAME_None , TAttribute<FText>() , LOCTEXT("BroadcastDuplicateProfile_ToolTip", "Duplicate Profile") , FSlateIcon(FAppStyle::Get().GetStyleSetName(), "GenericCommands.Duplicate"))
428 Вызывает ToolBarBuilder.SetLabelVisibility(EVisibility::Visible)
430 Вызывает ToolBarBuilder.EndSection()
431 Вызывает ToolBarBuilder.AddSeparator()
```

<a id="sym-838887"></a>

## FAvaBroadcastEditor::MakeProfilesToolbar::__anon11ef51ad1602

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 400 · function

```
FAvaBroadcastEditor::MakeProfilesToolbar::__anon11ef51ad1602()
```

Лямбда AST · строки 400–402

```
399 Захват лямбды — []
401 Возвращает !UAvaBroadcast::Get().IsBroadcastingAnyChannel()
```

<a id="sym-838888"></a>

## FAvaBroadcastEditor::MakeProfilesToolbar::__anon11ef51ad1702

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 413 · function

```
FAvaBroadcastEditor::MakeProfilesToolbar::__anon11ef51ad1702()
```

Лямбда AST · строки 413–422

```
412 Захват лямбды — []
414 Объявляет — FScopedTransaction Transaction(LOCTEXT("DuplicateProfile", "Duplicate Profile"));
415 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
416 Вызывает Broadcast.Modify()
417 Объявляет — const bool bResult = Broadcast.DuplicateCurrentProfile();
418 Если (!bResult)
420   Вызывает Transaction.Cancel()
```

<a id="sym-838889"></a>

## FAvaBroadcastEditor::MakeProfileComboButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 434 · function

```
TSharedRef<SWidget> FAvaBroadcastEditor::MakeProfileComboButton()
```

AST · строки 434–463

```
436 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
438 Вызывает MenuBuilder.BeginSection(TEXT("Profiles"), LOCTEXT("Profiles_Title", "Profiles"))
440 Объявляет — TArray<FName> ProfileNames = UAvaBroadcast::Get().GetProfileNames();
441 Перебор — for (const FName& ProfileName : ProfileNames)
443   Вызывает MenuBuilder.AddWidget(SNew(SAvaBroadcastProfileEntry, ProfileName) .OnProfileEntrySelected(this, &FAvaBroadcastEditor::OnProfileSelected) , FText::GetEmpty() , false , true)
450 Вызывает MenuBuilder.EndSection()
451 Вызывает MenuBuilder.AddSeparator()
453 Вызывает MenuBuilder.BeginSection(TEXT("AddProfile"))
455 Вызывает MenuBuilder.AddMenuEntry(LOCTEXT("AddProfile_Label", "New Profile...") , FText::GetEmpty() , FSlateIcon() , FUIAction(FExecuteAction::CreateSP(this, &FAvaBroadcastEditor::CreateNewProfile)))
460 Вызывает MenuBuilder.EndSection()
462 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-838890"></a>

## FAvaBroadcastEditor::CreateNewProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 465 · function

```
void FAvaBroadcastEditor::CreateNewProfile()
```

AST · строки 465–473

```
467 Если (UAvaBroadcast* const Broadcast = BroadcastWeak.Get())
469   Объявляет — FScopedTransaction Transaction(LOCTEXT("CreateProfile", "Create Profile"));
470   Вызывает Broadcast->Modify()
471   Вызывает Broadcast->CreateProfile(NAME_None)
```

<a id="sym-838891"></a>

## FAvaBroadcastEditor::OnProfileSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 475 · function

```
FReply FAvaBroadcastEditor::OnProfileSelected(FName InProfileName)
```

AST · строки 475–493

```
477 Вызывает FSlateApplication::Get().DismissAllMenus()
479 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetCurrentProfile", "Set Current Profile"));
481 Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
482 Вызывает Broadcast.Modify()
484 Если (Broadcast.SetCurrentProfile(InProfileName))
486   Возвращает FReply::Handled()
488 Иначе
490   Вызывает Transaction.Cancel()
491   Возвращает FReply::Unhandled()
```

<a id="sym-838892"></a>

## FAvaBroadcastEditor::RegisterApplicationModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 495 · function

```
void FAvaBroadcastEditor::RegisterApplicationModes()
```

AST · строки 495–509

```
497 Объявляет — TArray<TSharedRef<FApplicationMode>> ApplicationModes;
498 Объявляет — TSharedPtr<FAvaBroadcastEditor> This = SharedThis(this);
500 Вызывает ApplicationModes.Add(MakeShared<FAvaBroadcastDefaultMode>(This))
503 Перебор — for (const TSharedRef<FApplicationMode>& AppMode : ApplicationModes)
505   Вызывает AddApplicationMode(AppMode->GetModeName(), AppMode)
508 Вызывает SetCurrentMode(FAvaBroadcastAppMode::DefaultMode)
```

<a id="sym-838893"></a>

## FAvaBroadcastEditor::CreateDefaultCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 511 · function

```
void FAvaBroadcastEditor::CreateDefaultCommands()
```

AST · строки 511–513

```
512 Пустое тело функции.
```

<a id="sym-838894"></a>

## FAvaBroadcastEditor::GetStopPlaybackClientTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 515 · function

```
FText FAvaBroadcastEditor::GetStopPlaybackClientTooltip()
```

AST · строки 515–522

```
517 Если (UAvaMediaSettings::Get().bAutoStartPlaybackClient)
519   Возвращает LOCTEXT("PlaybackClientStopAuto_ToolTip", "Stop Playback Client (auto started)")
521 Возвращает LOCTEXT("PlaybackClientStopManual_ToolTip", "Stop Playback Client (manually started)")
```

<a id="sym-838895"></a>

## FAvaBroadcastEditor::StartPlaybackClientAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 524 · function

```
void FAvaBroadcastEditor::StartPlaybackClientAction()
```

AST · строки 524–543

```
526 Объявляет — IAvaMediaModule& AvaMediaModule = IAvaMediaModule::Get();
531 Если (AvaMediaModule.IsPlaybackServerStarted())
533   Объявляет — const EAppReturnType::Type Reply = FMessageDialog::Open(EAppMsgType::YesNo , LOCTEXT("PlaybackServerStop_Message", "This action will stop the playback server, continue anyway?"));
536   Если (Reply != EAppReturnType::Type::Yes)
538     Завершает вызов без значения
542 Вызывает AvaMediaModule.StartPlaybackClient()
```

<a id="sym-838896"></a>

## FAvaBroadcastEditor::GetLaunchLocalServerTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 545 · function

```
FText FAvaBroadcastEditor::GetLaunchLocalServerTooltip()
```

AST · строки 545–552

```
547 Если (IAvaMediaModule::Get().IsPlaybackClientStarted())
549   Возвращает LOCTEXT("LaunchLocalServerAuto_ToolTip", "Launches Game Mode Local Server Process")
551 Возвращает LOCTEXT("LaunchLocalServerManual_ToolTip", "Launches Game Mode Local Server Process (disabled, start client first)")
```

<a id="sym-838897"></a>

## FAvaBroadcastEditor::CanAddChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 554 · function

```
bool FAvaBroadcastEditor::CanAddChannel()
```

AST · строки 554–562

```
556 Объявляет — const int32 ChannelCount = UAvaBroadcast::Get().GetCurrentProfile().GetChannels().Num();
558 Объявляет — const UAvaMediaEditorSettings& MediaSettings = UAvaMediaEditorSettings::Get();
560 Возвращает !MediaSettings.bBroadcastEnforceMaxChannelCount || ChannelCount < MediaSettings.BroadcastMaxChannelCount
```

<a id="sym-838898"></a>

## FAvaBroadcastEditor::AddChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.cpp, строка 564 · function

```
void FAvaBroadcastEditor::AddChannel()
```

AST · строки 564–572

```
566 Если (UAvaBroadcast* const Broadcast = BroadcastWeak.Get())
568   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddChannel", "Add Channel"));
569   Вызывает Broadcast->Modify()
570   Вызывает Broadcast->GetCurrentProfile().AddChannel()
```

<a id="sym-838899"></a>

## FAvaBroadcastEditor::FPrivateToken::FPrivateToken

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 25 · prototype

```
FAvaBroadcastEditor::FPrivateToken::FPrivateToken()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-838900"></a>

## FAvaBroadcastEditor::FAvaBroadcastEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 28 · function

```
FAvaBroadcastEditor::FAvaBroadcastEditor(FPrivateToken)
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-838901"></a>

## FAvaBroadcastEditor::OpenBroadcastEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 32 · prototype

```
void FAvaBroadcastEditor::OpenBroadcastEditor()
```

[Разбор связанной реализации](symbols-0839.md#sym-838846)

<a id="sym-838902"></a>

## FAvaBroadcastEditor::SelectOutputTile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 34 · prototype

```
void FAvaBroadcastEditor::SelectOutputTile(const TSharedPtr<FAvaBroadcastOutputTileItem> & InOutputTile)
```

[Разбор связанной реализации](symbols-0839.md#sym-838847)

<a id="sym-838903"></a>

## FAvaBroadcastEditor::GetSelectedOutputTile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 35 · prototype

```
TSharedPtr<FAvaBroadcastOutputTileItem> FAvaBroadcastEditor::GetSelectedOutputTile() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838848)

<a id="sym-838904"></a>

## FAvaBroadcastEditor::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 37 · prototype

```
FAvaBroadcastEditor::DECLARE_MULTICAST_DELEGATE_OneParam(FOnOutputItemSelectionChanged,const TSharedPtr<FAvaBroadcastOutputTileItem> &)
```

Явное объявление · строки 37–37

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnOutputItemSelectionChanged,const TSharedPtr<FAvaBroadcastOutputTileItem> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-838905"></a>

## FAvaBroadcastEditor::InitBroadcastEditor

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 41 · prototype

```
void FAvaBroadcastEditor::InitBroadcastEditor(UAvaBroadcast * InBroadcast)
```

[Разбор связанной реализации](symbols-0839.md#sym-838850)

<a id="sym-838906"></a>

## FAvaBroadcastEditor::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 43 · prototype

```
void FAvaBroadcastEditor::OnBroadcastChanged(EAvaBroadcastChange ChangedEvent)
```

[Разбор связанной реализации](symbols-0839.md#sym-838851)

<a id="sym-838907"></a>

## FAvaBroadcastEditor::OnAvaMediaSettingsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 44 · prototype

```
void FAvaBroadcastEditor::OnAvaMediaSettingsChanged(UObject *,FPropertyChangedEvent &)
```

[Разбор связанной реализации](symbols-0839.md#sym-838852)

<a id="sym-838908"></a>

## FAvaBroadcastEditor::SaveAsset_Execute

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 46 · prototype

```
void FAvaBroadcastEditor::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0839.md#sym-838853)

<a id="sym-838909"></a>

## FAvaBroadcastEditor::CanSaveAssetAs

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 47 · function

```
bool FAvaBroadcastEditor::CanSaveAssetAs() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 47–47

```
47 Возвращает false
```

<a id="sym-838910"></a>

## FAvaBroadcastEditor::CanFindInContentBrowser

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 48 · function

```
bool FAvaBroadcastEditor::CanFindInContentBrowser() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-838911"></a>

## FAvaBroadcastEditor::OnClose

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 50 · prototype

```
void FAvaBroadcastEditor::OnClose()
```

[Разбор связанной реализации](symbols-0839.md#sym-838849)

<a id="sym-838912"></a>

## FAvaBroadcastEditor::GetToolkitFName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 53 · prototype

```
FName FAvaBroadcastEditor::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838854)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-838913"></a>

## FAvaBroadcastEditor::GetBaseToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 54 · prototype

```
FText FAvaBroadcastEditor::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838855)

<a id="sym-838914"></a>

## FAvaBroadcastEditor::GetToolkitName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 55 · prototype

```
FText FAvaBroadcastEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838856)

<a id="sym-838915"></a>

## FAvaBroadcastEditor::GetToolkitToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 56 · prototype

```
FText FAvaBroadcastEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838857)

<a id="sym-838916"></a>

## FAvaBroadcastEditor::GetWorldCentricTabPrefix

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 57 · prototype

```
FString FAvaBroadcastEditor::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838858)

<a id="sym-838917"></a>

## FAvaBroadcastEditor::GetWorldCentricTabColorScale

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 58 · prototype

```
FLinearColor FAvaBroadcastEditor::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838859)

<a id="sym-838918"></a>

## FAvaBroadcastEditor::GetDefaultTabIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 62 · prototype

```
const FSlateBrush * FAvaBroadcastEditor::GetDefaultTabIcon() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838860)

Комментарий исходника

```
~ Begin FAssetEditorToolkit Interface
```

<a id="sym-838919"></a>

## FAvaBroadcastEditor::GetBroadcastObject

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 66 · prototype

```
UAvaBroadcast * FAvaBroadcastEditor::GetBroadcastObject() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838861)

<a id="sym-838920"></a>

## FAvaBroadcastEditor::ExtendToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 68 · prototype

```
void FAvaBroadcastEditor::ExtendToolBar(TSharedPtr<FExtender> Extender)
```

[Разбор связанной реализации](symbols-0839.md#sym-838862)

<a id="sym-838921"></a>

## FAvaBroadcastEditor::FillPlayToolBar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 69 · prototype

```
void FAvaBroadcastEditor::FillPlayToolBar(FToolBarBuilder & ToolBarBuilder)
```

[Разбор связанной реализации](symbols-0839.md#sym-838863)

<a id="sym-838922"></a>

## FAvaBroadcastEditor::GetCurrentProfileName

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 71 · prototype

```
FText FAvaBroadcastEditor::GetCurrentProfileName() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838885)

<a id="sym-838923"></a>

## FAvaBroadcastEditor::MakeProfilesToolbar

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 72 · prototype

```
void FAvaBroadcastEditor::MakeProfilesToolbar(FToolBarBuilder & ToolBarBuilder)
```

[Разбор связанной реализации](symbols-0839.md#sym-838886)

<a id="sym-838924"></a>

## FAvaBroadcastEditor::MakeProfileComboButton

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 73 · prototype

```
TSharedRef<SWidget> FAvaBroadcastEditor::MakeProfileComboButton()
```

[Разбор связанной реализации](symbols-0839.md#sym-838889)

<a id="sym-838925"></a>

## FAvaBroadcastEditor::CreateNewProfile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 75 · prototype

```
void FAvaBroadcastEditor::CreateNewProfile()
```

[Разбор связанной реализации](symbols-0839.md#sym-838890)

<a id="sym-838926"></a>

## FAvaBroadcastEditor::OnProfileSelected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 76 · prototype

```
FReply FAvaBroadcastEditor::OnProfileSelected(FName InProfileName)
```

[Разбор связанной реализации](symbols-0839.md#sym-838891)

<a id="sym-838927"></a>

## FAvaBroadcastEditor::CanAddChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 78 · prototype

```
bool FAvaBroadcastEditor::CanAddChannel()
```

[Разбор связанной реализации](symbols-0839.md#sym-838897)

<a id="sym-838928"></a>

## FAvaBroadcastEditor::AddChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 79 · prototype

```
void FAvaBroadcastEditor::AddChannel()
```

[Разбор связанной реализации](symbols-0839.md#sym-838898)

<a id="sym-838929"></a>

## FAvaBroadcastEditor::RegisterApplicationModes

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 82 · prototype

```
void FAvaBroadcastEditor::RegisterApplicationModes()
```

[Разбор связанной реализации](symbols-0839.md#sym-838892)

<a id="sym-838930"></a>

## FAvaBroadcastEditor::CreateDefaultCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 83 · prototype

```
void FAvaBroadcastEditor::CreateDefaultCommands()
```

[Разбор связанной реализации](symbols-0839.md#sym-838893)

<a id="sym-838931"></a>

## FAvaBroadcastEditor::GetStopPlaybackClientTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 85 · prototype

```
FText FAvaBroadcastEditor::GetStopPlaybackClientTooltip()
```

[Разбор связанной реализации](symbols-0839.md#sym-838894)

<a id="sym-838932"></a>

## FAvaBroadcastEditor::GetLaunchLocalServerTooltip

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 86 · prototype

```
FText FAvaBroadcastEditor::GetLaunchLocalServerTooltip()
```

[Разбор связанной реализации](symbols-0839.md#sym-838896)

<a id="sym-838933"></a>

## FAvaBroadcastEditor::StartPlaybackClientAction

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/AvaBroadcastEditor.h, строка 87 · prototype

```
void FAvaBroadcastEditor::StartPlaybackClientAction()
```

[Разбор связанной реализации](symbols-0839.md#sym-838895)

<a id="sym-838934"></a>

## FAvaBroadcastOutputTileItem::FAvaBroadcastOutputTileItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 25 · function

```
FAvaBroadcastOutputTileItem::FAvaBroadcastOutputTileItem(FName InChannelName,UMediaOutput * InMediaOutput)
```

AST · строки 25–36

```
26 Инициализирует — : ChannelName(InChannelName) , MediaOutput(InMediaOutput)
29 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.AddRaw(this, &FAvaBroadcastOutputTileItem::OnMediaOutputPropertyChanged)
30 Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().AddRaw(this, &FAvaBroadcastOutputTileItem::OnChannelChanged)
31 Вызывает FAvaBroadcastOutputChannel::GetOnMediaOutputStateChanged().AddRaw(this, &FAvaBroadcastOutputTileItem::OnMediaOutputStateChanged)
32 Записывает в BroadcastChangedHandle значение UAvaBroadcast::Get().AddChangeListener( FOnAvaBroadcastChanged::FDelegate::CreateRaw(this, &FAvaBroadcastOutputTileItem::OnBroadcastChanged))
35 Вызывает UpdateInfo()
```

<a id="sym-838935"></a>

## FAvaBroadcastOutputTileItem::~FAvaBroadcastOutputTileItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 38 · function

```
FAvaBroadcastOutputTileItem::~FAvaBroadcastOutputTileItem()
```

AST · строки 38–44

```
40 Вызывает FCoreUObjectDelegates::OnObjectPropertyChanged.RemoveAll(this)
41 Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().RemoveAll(this)
42 Вызывает FAvaBroadcastOutputChannel::GetOnMediaOutputStateChanged().RemoveAll(this)
43 Вызывает UAvaBroadcast::Get().RemoveChangeListener(BroadcastChangedHandle)
```

<a id="sym-838936"></a>

## FAvaBroadcastOutputTileItem::GetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 46 · function

```
const FAvaBroadcastOutputChannel & FAvaBroadcastOutputTileItem::GetChannel() const
```

Границы Ctags · строки 46–49

```
48 Возвращает UAvaBroadcast::Get().GetCurrentProfile().GetChannel(ChannelName)
```

<a id="sym-838937"></a>

## FAvaBroadcastOutputTileItem::GetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 51 · function

```
FAvaBroadcastOutputChannel & FAvaBroadcastOutputTileItem::GetChannel()
```

Границы Ctags · строки 51–54

```
53 Возвращает UAvaBroadcast::Get().GetCurrentProfile().GetChannelMutable(ChannelName)
```

<a id="sym-838938"></a>

## FAvaBroadcastOutputTileItem::GenerateTile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 56 · function

```
TSharedRef<SWidget> FAvaBroadcastOutputTileItem::GenerateTile() const
```

AST · строки 56–121

```
59 Если (!MediaOutput.IsValid())
61   Вызывает UE_LOGF(LogAvaBroadcast, Error, "Broadcast Output Tile generated with invalid output.")
64 Возвращает SNew(SHorizontalBox) .ToolTipText(this, &FAvaBroadcastOutputTileItem::GetToolTipText) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .Image(GetMediaOutputIcon()) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.f, 0.f, 0.f, 0.f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.75f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SScaleBox) .Stretch(EStretch::UserSpecified) .UserSpecifiedScale(1.25f) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Text(this, &FAvaBroadcastOutputTileItem::GetDisplayText) .Justification(ETextJustify::Center) ] ] + SVerticalBox::Slot() .FillHeight(0.25f) .HAlign(EHorizontalAlignment::HAlign_Fill) .VAlign(EVerticalAlignment::VAlign_Fill) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFitY) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(SImage) .Image(this, &FAvaBroadcastOutputTileItem::GetMediaOutputStatusBrush) ] +SHorizontalBox::Slot() .Padding(2.f, 0.f, 0.f, 0.f) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &FAvaBroadcastOutputTileItem::GetMediaOutputStatusText) ] ] ] ]
```

<a id="sym-838939"></a>

## FAvaBroadcastOutputTileItem::GetDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 123 · function

```
FText FAvaBroadcastOutputTileItem::GetDisplayText() const
```

AST · строки 123–126

```
125 Возвращает MediaOutputDisplayText
```

<a id="sym-838940"></a>

## FAvaBroadcastOutputTileItem::GetMediaOutputStatusText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 128 · function

```
FText FAvaBroadcastOutputTileItem::GetMediaOutputStatusText() const
```

AST · строки 128–131

```
130 Возвращает MediaOutputStatusText
```

<a id="sym-838941"></a>

## FAvaBroadcastOutputTileItem::GetToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 133 · function

```
FText FAvaBroadcastOutputTileItem::GetToolTipText() const
```

AST · строки 133–136

```
135 Возвращает MediaOutputToolTipText
```

<a id="sym-838942"></a>

## FAvaBroadcastOutputTileItem::GetMediaOutputIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 138 · function

```
const FSlateBrush * FAvaBroadcastOutputTileItem::GetMediaOutputIcon() const
```

AST · строки 138–142

```
140 Объявляет — const UClass* MediaOutputClass = MediaOutput.IsValid() ? MediaOutput->GetClass() : UMediaOutput::StaticClass();
141 Возвращает FClassIconFinder::FindThumbnailForClass(MediaOutputClass)
```

<a id="sym-838943"></a>

## FAvaBroadcastOutputTileItem::GetMediaOutputStatusBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 144 · function

```
const FSlateBrush * FAvaBroadcastOutputTileItem::GetMediaOutputStatusBrush() const
```

AST · строки 144–147

```
146 Возвращает MediaOutputStatusBrush
```

<a id="sym-838944"></a>

## FAvaBroadcastOutputTileItem::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 149 · function

```
FReply FAvaBroadcastOutputTileItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 149–161

```
151 Если (!UAvaBroadcast::Get().IsBroadcastingAnyChannel())
153   Объявляет — const bool bShouldDuplicate = MouseEvent.IsAltDown();
155   Объявляет — const TSharedRef<FAvaBroadcastOutputTileItemDragDropOp> DragDropOp = FAvaBroadcastOutputTileItemDragDropOp::New(SharedThis(this) , bShouldDuplicate);
158   Возвращает FReply::Handled().BeginDragDrop(DragDropOp)
160 Возвращает FReply::Unhandled()
```

<a id="sym-838945"></a>

## FAvaBroadcastOutputTileItem::OnMediaOutputPropertyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 163 · function

```
void FAvaBroadcastOutputTileItem::OnMediaOutputPropertyChanged(UObject * InObject,FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 163–169

```
165 Если (MediaOutput.IsValid() && InObject == MediaOutput)
167   Вызывает UpdateInfo()
```

<a id="sym-838946"></a>

## FAvaBroadcastOutputTileItem::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 171 · function

```
void FAvaBroadcastOutputTileItem::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

AST · строки 171–179

```
173 Если (EnumHasAnyFlags(InChange, EAvaBroadcastChannelChange::State) && InChannel.IsValidChannel() && InChannel.GetChannelName() == ChannelName)
177   Вызывает UpdateInfo()
```

<a id="sym-838947"></a>

## FAvaBroadcastOutputTileItem::OnMediaOutputStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 181 · function

```
void FAvaBroadcastOutputTileItem::OnMediaOutputStateChanged(const FAvaBroadcastOutputChannel & InChannel,const UMediaOutput * InMediaOutput)
```

AST · строки 181–187

```
183 Если (InChannel.IsValidChannel() && InChannel.GetChannelName() == ChannelName)
185   Вызывает UpdateInfo()
```

<a id="sym-838948"></a>

## FAvaBroadcastOutputTileItem::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 189 · function

```
void FAvaBroadcastOutputTileItem::OnBroadcastChanged(EAvaBroadcastChange InChange)
```

AST · строки 189–196

```
192 Если (EnumHasAnyFlags(InChange, EAvaBroadcastChange::OutputDevices))
194   Вызывает UpdateInfo()
```

<a id="sym-838949"></a>

## FAvaBroadcastOutputTileItem::UpdateInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 199 · function

```
void FAvaBroadcastOutputTileItem::UpdateInfo()
```

AST · строки 199–302

```
202 Если (!MediaOutput.IsValid())
204   Записывает в MediaOutputStatusText значение LOCTEXT("MediaOutputStatus_Invalid", "Invalid")
205   Записывает в MediaOutputStatusBrush значение FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.MediaOutputOffline")
208   Если (MediaOutputDisplayText.IsEmpty())
210     Записывает в MediaOutputDisplayText значение LOCTEXT("MediaOutputDisplayName_Invalid", "Invalid Output")
212   Завершает вызов без значения
215 Записывает в MediaOutputDisplayText значение FindLatestDisplayText()
217 Объявляет — const FAvaBroadcastOutputChannel& Channel = GetChannel();
218 Объявляет — const EAvaBroadcastOutputState OutputState = Channel.GetMediaOutputState(MediaOutput.Get());
219 Объявляет — const EAvaBroadcastIssueSeverity Severity = Channel.GetMediaOutputIssueSeverity(OutputState, MediaOutput.Get());
220 Выбор ветви — switch(OutputState)
222   Ветка EAvaBroadcastOutputState::Offline
223     Записывает в MediaOutputStatusText значение LOCTEXT("MediaOutput_Offline", "Offline")
224     Записывает в MediaOutputStatusBrush значение FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.MediaOutputOffline")
225     Выходит из ближайшего цикла или switch — break;
226   Ветка EAvaBroadcastOutputState::Idle
227     Записывает в MediaOutputStatusText значение LOCTEXT("MediaOutput_Idle", "Idle")
228     Записывает в MediaOutputStatusBrush значение FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.MediaOutputIdle")
229     Выходит из ближайшего цикла или switch — break;
230   Ветка EAvaBroadcastOutputState::Preparing
231     Записывает в MediaOutputStatusText значение LOCTEXT("MediaOutput_Preparing", "Preparing")
232     Записывает в MediaOutputStatusBrush значение FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.MediaOutputPreparing")
233     Выходит из ближайшего цикла или switch — break;
234   Ветка EAvaBroadcastOutputState::Live
235     Записывает в MediaOutputStatusText значение LOCTEXT("MediaOutput_Live", "Live")
236     Если (Severity == EAvaBroadcastIssueSeverity::Errors || Severity == EAvaBroadcastIssueSeverity::Warnings)
240       Записывает в MediaOutputStatusBrush значение FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.MediaOutputLiveWarn")
242     Иначе
244       Записывает в MediaOutputStatusBrush значение FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.MediaOutputLive")
246     Выходит из ближайшего цикла или switch — break;
247   Ветка EAvaBroadcastOutputState::Error
248   Ветка default
249     Записывает в MediaOutputStatusText значение LOCTEXT("MediaOutput_Errors", "Error(s)")
250     Записывает в MediaOutputStatusBrush значение FAvaMediaEditorStyle::Get().GetBrush("AvaMediaEditor.MediaOutputError")
251     Выходит из ближайшего цикла или switch — break;
254 Объявляет — FString AllMessages;
257 Объявляет — const FAvaBroadcastMediaOutputInfo& OutputInfo = Channel.GetMediaOutputInfo(MediaOutput.Get());
258 Если (OutputInfo.IsValid())
260   Если (OutputInfo.IsRemote())
262     Вызывает AllMessages.Append(FString::Printf(TEXT("Remote Output on server \"%s\".\n"), *OutputInfo.ServerName))
264   Иначе
266     Вызывает AllMessages.Append(TEXT("Local Output.\n"))
269 Иначе
271   Вызывает AllMessages.Append(TEXT("Invalid Output Info.\n"))
275 Выбор ветви — switch(Severity)
277   Ветка EAvaBroadcastIssueSeverity::Errors
278     Вызывает AllMessages.Append("Errors: \n")
279     Выходит из ближайшего цикла или switch — break;
280   Ветка EAvaBroadcastIssueSeverity::Warnings
281     Вызывает AllMessages.Append(TEXT("Warning: \n"))
282     Выходит из ближайшего цикла или switch — break;
283   Ветка default
284     Если (OutputState == EAvaBroadcastOutputState::Offline)
286       Вызывает AllMessages.Append(TEXT("Offline\n"))
288     Иначе
290       Вызывает AllMessages.Append(TEXT("Healthy\n"))
292     Выходит из ближайшего цикла или switch — break;
295 Объявляет — const TArray<FString>& Messages = GetChannel().GetMediaOutputIssueMessages(MediaOutput.Get());
296 Перебор — for (const FString& Message : Messages)
298   Вызывает AllMessages.Append(Message)
299   Вызывает AllMessages.Append(TEXT("\n"))
301 Записывает в MediaOutputToolTipText значение FText::FromString(AllMessages)
```

<a id="sym-838950"></a>

## FAvaBroadcastOutputTileItem::FindLatestDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.cpp, строка 304 · function

```
FText FAvaBroadcastOutputTileItem::FindLatestDisplayText() const
```

AST · строки 304–328

```
306 Вызывает check(MediaOutput.IsValid())
308 Объявляет — FString ServerName;
310 Объявляет — const FAvaBroadcastOutputChannel& Channel = GetChannel();
311 Если (Channel.IsValidChannel())
313   Объявляет — const FAvaBroadcastMediaOutputInfo& OutputInfo = Channel.GetMediaOutputInfo(MediaOutput.Get());
314   Если (OutputInfo.IsValid() && OutputInfo.IsRemote())
316     Записывает в ServerName значение OutputInfo.ServerName + TEXT(": ")
320 Объявляет — FString DeviceName = UE::AvaBroadcastOutputUtils::GetDeviceName(MediaOutput.Get());
322 Если (DeviceName.IsEmpty())
324   Записывает в DeviceName значение MediaOutput->GetFName().ToString()
327 Возвращает ServerName.IsEmpty() ? FText::FromString(DeviceName) : FText::FromString(ServerName + DeviceName)
```

<a id="sym-838951"></a>

## FAvaBroadcastOutputTileItem::FAvaBroadcastOutputTileItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 29 · prototype

```
FAvaBroadcastOutputTileItem::FAvaBroadcastOutputTileItem(FName InChannelName,UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0839.md#sym-838934)

<a id="sym-838952"></a>

## FAvaBroadcastOutputTileItem::~FAvaBroadcastOutputTileItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 30 · prototype

```
FAvaBroadcastOutputTileItem::~FAvaBroadcastOutputTileItem()
```

[Разбор связанной реализации](symbols-0839.md#sym-838935)

<a id="sym-838953"></a>

## FAvaBroadcastOutputTileItem::GetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 32 · prototype

```
const FAvaBroadcastOutputChannel & FAvaBroadcastOutputTileItem::GetChannel() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838936)

<a id="sym-838954"></a>

## FAvaBroadcastOutputTileItem::GetChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 33 · prototype

```
FAvaBroadcastOutputChannel & FAvaBroadcastOutputTileItem::GetChannel()
```

[Разбор связанной реализации](symbols-0839.md#sym-838937)

<a id="sym-838955"></a>

## FAvaBroadcastOutputTileItem::GetMediaOutput

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 35 · function

```
UMediaOutput * FAvaBroadcastOutputTileItem::GetMediaOutput() const
```

Возвращает результат MediaOutput.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает MediaOutput.Get()
```

<a id="sym-838956"></a>

## FAvaBroadcastOutputTileItem::GenerateTile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 37 · prototype

```
TSharedRef<SWidget> FAvaBroadcastOutputTileItem::GenerateTile() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838938)

<a id="sym-838957"></a>

## FAvaBroadcastOutputTileItem::GetDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 39 · prototype

```
FText FAvaBroadcastOutputTileItem::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838939)

<a id="sym-838958"></a>

## FAvaBroadcastOutputTileItem::GetMediaOutputStatusText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 40 · prototype

```
FText FAvaBroadcastOutputTileItem::GetMediaOutputStatusText() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838940)

<a id="sym-838959"></a>

## FAvaBroadcastOutputTileItem::GetToolTipText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 41 · prototype

```
FText FAvaBroadcastOutputTileItem::GetToolTipText() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838941)

<a id="sym-838960"></a>

## FAvaBroadcastOutputTileItem::GetMediaOutputIcon

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 43 · prototype

```
const FSlateBrush * FAvaBroadcastOutputTileItem::GetMediaOutputIcon() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838942)

<a id="sym-838961"></a>

## FAvaBroadcastOutputTileItem::GetMediaOutputStatusBrush

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 44 · prototype

```
const FSlateBrush * FAvaBroadcastOutputTileItem::GetMediaOutputStatusBrush() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838943)

<a id="sym-838962"></a>

## FAvaBroadcastOutputTileItem::OnDragDetected

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 46 · prototype

```
FReply FAvaBroadcastOutputTileItem::OnDragDetected(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0839.md#sym-838944)

<a id="sym-838963"></a>

## FAvaBroadcastOutputTileItem::OnMediaOutputPropertyChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 49 · prototype

```
void FAvaBroadcastOutputTileItem::OnMediaOutputPropertyChanged(UObject * InObject,FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0839.md#sym-838945)

<a id="sym-838964"></a>

## FAvaBroadcastOutputTileItem::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 50 · prototype

```
void FAvaBroadcastOutputTileItem::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

[Разбор связанной реализации](symbols-0839.md#sym-838946)

<a id="sym-838965"></a>

## FAvaBroadcastOutputTileItem::OnMediaOutputStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 51 · prototype

```
void FAvaBroadcastOutputTileItem::OnMediaOutputStateChanged(const FAvaBroadcastOutputChannel & InChannel,const UMediaOutput * InMediaOutput)
```

[Разбор связанной реализации](symbols-0839.md#sym-838947)

<a id="sym-838966"></a>

## FAvaBroadcastOutputTileItem::OnBroadcastChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 52 · prototype

```
void FAvaBroadcastOutputTileItem::OnBroadcastChanged(EAvaBroadcastChange InChange)
```

[Разбор связанной реализации](symbols-0839.md#sym-838948)

<a id="sym-838967"></a>

## FAvaBroadcastOutputTileItem::UpdateInfo

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 54 · prototype

```
void FAvaBroadcastOutputTileItem::UpdateInfo()
```

[Разбор связанной реализации](symbols-0839.md#sym-838949)

<a id="sym-838968"></a>

## FAvaBroadcastOutputTileItem::FindLatestDisplayText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/AvaBroadcastOutputTileItem.h, строка 56 · prototype

```
FText FAvaBroadcastOutputTileItem::FindLatestDisplayText() const
```

[Разбор связанной реализации](symbols-0839.md#sym-838950)

<a id="sym-838969"></a>

## FAvaBroadcastOutputTileItemDragDropOp::New

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/DragDropOps/AvaBroadcastOutputTileItemDragDropOp.cpp, строка 12 · function

```
TSharedRef<FAvaBroadcastOutputTileItemDragDropOp> FAvaBroadcastOutputTileItemDragDropOp::New(const FAvaBroadcastOutputTileItemPtr & InOutputClassItem,bool bInIsDuplicating)
```

AST · строки 12–17

```
14 Объявляет — TSharedRef<FAvaBroadcastOutputTileItemDragDropOp> DragDropOp = MakeShared<FAvaBroadcastOutputTileItemDragDropOp>();
15 Вызывает DragDropOp->Init(InOutputClassItem, bInIsDuplicating)
16 Возвращает DragDropOp
```

<a id="sym-838970"></a>

## FAvaBroadcastOutputTileItemDragDropOp::IsValidToDropInChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/DragDropOps/AvaBroadcastOutputTileItemDragDropOp.cpp, строка 19 · function

```
bool FAvaBroadcastOutputTileItemDragDropOp::IsValidToDropInChannel(FName InTargetChannelName) const
```

AST · строки 19–35

```
21 Если (!OutputTileItem.IsValid())
23   Возвращает false
27 Если (UAvaBroadcast::Get().GetChannelType(InTargetChannelName) == EAvaBroadcastChannelType::Preview && OutputTileItem->GetChannel().IsMediaOutputRemote(OutputTileItem->GetMediaOutput()))
30   Возвращает false
34 Возвращает (bIsDuplicating || OutputTileItem->GetChannel().GetChannelName() != InTargetChannelName)
```

<a id="sym-838971"></a>

## FAvaBroadcastOutputTileItemDragDropOp::OnChannelDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/DragDropOps/AvaBroadcastOutputTileItemDragDropOp.cpp, строка 37 · function

```
FReply FAvaBroadcastOutputTileItemDragDropOp::OnChannelDrop(FName InTargetChannelName)
```

AST · строки 37–84

```
39 Если (TSharedPtr<FAvaBroadcastOutputTileItem> Tile = GetOutputTileItem())
41   Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
43   Объявляет — FScopedTransaction Transaction(LOCTEXT("OnChannelDrop", "Drop Media Output"));
44   Вызывает Broadcast.Modify()
46   Объявляет — UMediaOutput* const SourceMediaOutput = Tile->GetMediaOutput();
48   Если (!IsValid(SourceMediaOutput))
50     Вызывает Transaction.Cancel()
51     Возвращает FReply::Unhandled()
54   Объявляет — FAvaBroadcastOutputChannel& TargetChannel = Broadcast.GetCurrentProfile().GetChannelMutable(InTargetChannelName);
55   Объявляет — FAvaBroadcastOutputChannel& SourceChannel = Tile->GetChannel();
56   Объявляет — FAvaBroadcastMediaOutputInfo MediaOutputInfo = SourceChannel.GetMediaOutputInfo(SourceMediaOutput);
59   Если (Broadcast.GetChannelType(InTargetChannelName) == EAvaBroadcastChannelType::Preview && MediaOutputInfo.IsRemote())
61     Вызывает Transaction.Cancel()
62     Возвращает FReply::Unhandled()
65   Если (bIsDuplicating)
67     Объявляет — UMediaOutput* const NewMediaOutput = DuplicateObject<UMediaOutput>(SourceMediaOutput , SourceMediaOutput->GetOuter() , NAME_None);
71     Вызывает check(NewMediaOutput)
72     Записывает в MediaOutputInfo.Guid значение FGuid::NewGuid()
73     Вызывает TargetChannel.AddMediaOutput(NewMediaOutput, MediaOutputInfo)
75   Иначе
77     Вызывает SourceChannel.RemoveMediaOutput(SourceMediaOutput)
78     Вызывает TargetChannel.AddMediaOutput(SourceMediaOutput, MediaOutputInfo)
81   Возвращает FReply::Handled()
83 Возвращает FReply::Unhandled()
```

<a id="sym-838972"></a>

## FAvaBroadcastOutputTileItemDragDropOp::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/DragDropOps/AvaBroadcastOutputTileItemDragDropOp.cpp, строка 87 · function

```
void FAvaBroadcastOutputTileItemDragDropOp::Init(const FAvaBroadcastOutputTileItemPtr & InOutputTileItem,bool bInIsDuplicating)
```

AST · строки 87–100

```
89 Записывает в OutputTileItem значение InOutputTileItem
90 Записывает в bIsDuplicating значение bInIsDuplicating
92 Записывает в CurrentHoverText значение InOutputTileItem->GetDisplayText()
93 Записывает в CurrentIconBrush значение InOutputTileItem->GetMediaOutputIcon()
95 Записывает в CurrentIconColorAndOpacity значение FSlateColor::UseForeground()
96 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
98 Вызывает SetupDefaults()
99 Вызывает Construct()
```

<a id="sym-838973"></a>

## FAvaBroadcastOutputTileItemDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/DragDropOps/AvaBroadcastOutputTileItemDragDropOp.h, строка 14 · prototype

```
FAvaBroadcastOutputTileItemDragDropOp::DRAG_DROP_OPERATOR_TYPE(FAvaOutputTileDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-838974"></a>

## FAvaBroadcastOutputTileItemDragDropOp::IsValidToDropInChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/DragDropOps/AvaBroadcastOutputTileItemDragDropOp.h, строка 18 · prototype

```
bool FAvaBroadcastOutputTileItemDragDropOp::IsValidToDropInChannel(FName InTargetChannelName) const
```

[Разбор связанной реализации](symbols-0839.md#sym-838970)

<a id="sym-838975"></a>

## FAvaBroadcastOutputTileItemDragDropOp::GetOutputTileItem

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/DragDropOps/AvaBroadcastOutputTileItemDragDropOp.h, строка 20 · function

```
FAvaBroadcastOutputTileItemPtr FAvaBroadcastOutputTileItemDragDropOp::GetOutputTileItem() const
```

AST · строки 20–20

```
20 Возвращает OutputTileItem
```

<a id="sym-838976"></a>

## FAvaBroadcastOutputTileItemDragDropOp::OnChannelDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/DragDropOps/AvaBroadcastOutputTileItemDragDropOp.h, строка 22 · prototype

```
FReply FAvaBroadcastOutputTileItemDragDropOp::OnChannelDrop(FName InTargetChannelName)
```

[Разбор связанной реализации](symbols-0839.md#sym-838971)

<a id="sym-838977"></a>

## FAvaBroadcastOutputTileItemDragDropOp::Init

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/DragDropOps/AvaBroadcastOutputTileItemDragDropOp.h, строка 25 · prototype

```
void FAvaBroadcastOutputTileItemDragDropOp::Init(const FAvaBroadcastOutputTileItemPtr & InOutputTileItem,bool bInIsDuplicating)
```

[Разбор связанной реализации](symbols-0839.md#sym-838972)

<a id="sym-838978"></a>

## SAvaBroadcastChannel::Construct

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 46 · function

```
void SAvaBroadcastChannel::Construct(const FArguments & InArgs,const TSharedPtr<FAvaBroadcastEditor> & InBroadcastEditor)
```

AST · строки 46–211

```
48 Записывает в BroadcastEditorWeak значение InBroadcastEditor
49 Записывает в ChannelName значение InArgs._ChannelName
50 Записывает в CanMaximize значение InArgs._CanMaximize
51 Записывает в OnMaximizeClicked значение InArgs._OnMaximizeClicked
53 Вызывает RegisterCommands()
55 Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().AddRaw(this, &SAvaBroadcastChannel::OnChannelChanged)
56 Вызывает InBroadcastEditor->OnOutputTileSelectionChanged.AddRaw(this, &SAvaBroadcastChannel::OnOutputTileSelectionChanged)
58 Объявляет — FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannelMutable(ChannelName);
59 Записывает в QualitySettingsStruct значение MakeShared<FStructOnScope>(FAvaBroadcastOutputChannel::StaticStruct(), reinterpret_cast<uint8*>(&Channel))
61 Вызывает CreateQualitySettingsDetails()
63 Объявляет — const FMargin ButtonPadding = FMargin(2.f);
65 Операция — ChildSlot [ SNew(SOverlay) .Clipping(EWidgetClipping::ClipToBounds) + SOverlay::Slot() [ SNew(SBorder) .BorderImage(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>(TEXT("SceneOutliner.TableViewRow")).DropIndicator_Onto) .Visibility(this, &SAvaBroadcastChannel::GetChannelDragVisibility) ] + SOverlay::Slot() .Padding(2.0f) [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.WidgetBorder")) [ MakeChannelVerticalBox() ] ] //Min/Maximize and X button + SOverlay::Slot() .VAlign(EVerticalAlignment::VAlign_Top) .HAlign(EHorizontalAlignment::HAlign_Right) .Padding(0.0f, 5.f, 5.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SComboButton) .ToolTipText(LOCTEXT("ChannelSettingToolTip", "Open the channel viewport quality settings")) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(ButtonPadding) .HasDownArrow(false) .MenuPlacement(MenuPlacement_BelowAnchor) .OnGetMenuContent(this, &SAvaBroadcastChannel::GetQualitySettingsDetails) .ButtonContent() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Settings")) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(ButtonPadding) .OnClicked(this, &SAvaBroadcastChannel::OnChannelPinButtonClicked) .ToolTipText(LOCTEXT("ChannelPinToolTip", "Pin the channel across all profiles.")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SAvaBroadcastChannel::GetChannelPinBrush) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(ButtonPadding) .OnClicked(this, &SAvaBroadcastChannel::OnChannelMaximizeButtonClicked) .ToolTipText(this, &SAvaBroadcastChannel::GetChannelMaximizeRestoreTooltipText) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SAvaBroadcastChannel::GetChannelMaximizeRestoreBrush) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(ButtonPadding) .OnClicked(this, &SAvaBroadcastChannel::OnChannelRemoveButtonClicked) .IsEnabled(this, &SAvaBroadcastChannel::CanEditChanges) .ToolTipText(LOCTEXT("ChannelRemoveToolTip", "Remove this channel.")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.X")) ] ] ] //Status Button + SOverlay::Slot() .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Top) .Padding(5.f, 5.f, 0.f, 0.f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(ButtonPadding) .OnClicked(this, &SAvaBroadcastChannel::OnChannelStatusButtonClicked) .ToolTipText(LOCTEXT("ChannelStatusChangeToolTip", "Change the status of this channel.")) [ SAssignNew(ChannelStatusOptions, SMenuAnchor) .OnGetMenuContent(this, &SAvaBroadcastChannel::GetChannelStatusOptions) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SAvaBroadcastChannel::GetChannelStatusBrush) ] ] ] + SHorizontalBox::Slot() .Padding(2.f, 0.f, 0.f, 0.f) .HAlign(EHorizontalAlignment::HAlign_Left) .VAlign(EVerticalAlignment::VAlign_Center) .AutoWidth() [ SNew(STextBlock) .Text(this, &SAvaBroadcastChannel::GetChannelStatusText) .ToolTipText_Lambda([this]() { return FText::Format(LOCTEXT("ChannelStatusToolTip", "Current Channel Status: {0}"), GetChannelStatusText()); }) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ContentPadding(ButtonPadding) .OnClicked(this, &SAvaBroadcastChannel::OnChannelTypeToggleButtonClicked) .ToolTipText(LOCTEXT("ChannelTypeToggleToolTip", "Toggles between \"Program\" or \"Preview\" channel type.")) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SAvaBroadcastChannel::GetChannelTypeBrush) ] ] ] ]
207 Вызывает OutputTileListView->SetStyle(nullptr)
209 Вызывает OnChannelBroadcastStateChanged(Channel)
210 Вызывает OnChannelMediaOutputsChanged(Channel)
```

<a id="sym-838979"></a>

## SAvaBroadcastChannel::Construct::__anon2114dec80102

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 186 · function

```
SAvaBroadcastChannel::Construct::__anon2114dec80102()
```

Лямбда AST · строки 186–188

```
185 Захват лямбды — [this]
187 Возвращает FText::Format(LOCTEXT("ChannelStatusToolTip", "Current Channel Status: {0}"), GetChannelStatusText())
```

<a id="sym-838980"></a>

## SAvaBroadcastChannel::~SAvaBroadcastChannel

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 213 · function

```
SAvaBroadcastChannel::~SAvaBroadcastChannel()
```

AST · строки 213–220

```
215 Вызывает FAvaBroadcastOutputChannel::GetOnChannelChanged().RemoveAll(this)
216 Если (TSharedPtr<FAvaBroadcastEditor> BroadcastEditor = BroadcastEditorWeak.Pin())
218   Вызывает BroadcastEditor->OnOutputTileSelectionChanged.RemoveAll(this)
```

<a id="sym-838981"></a>

## SAvaBroadcastChannel::RegisterCommands

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 222 · function

```
void SAvaBroadcastChannel::RegisterCommands()
```

AST · строки 222–229

```
224 Записывает в MediaOutputCommandList значение MakeShared<FUICommandList>()
226 Вызывает MediaOutputCommandList->MapAction(FGenericCommands::Get().Delete , FExecuteAction::CreateSP(this, &SAvaBroadcastChannel::DeleteSelectedOutputTiles) , FCanExecuteAction::CreateSP(this, &SAvaBroadcastChannel::CanEditChanges))
```

<a id="sym-838982"></a>

## SAvaBroadcastChannel::SetPosition

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 231 · function

```
void SAvaBroadcastChannel::SetPosition(int32 InColumnIndex,int32 InRowIndex)
```

AST · строки 231–235

```
233 Записывает в ColumnIndex значение InColumnIndex
234 Записывает в RowIndex значение InRowIndex
```

<a id="sym-838983"></a>

## SAvaBroadcastChannel::OnChannelChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 237 · function

```
void SAvaBroadcastChannel::OnChannelChanged(const FAvaBroadcastOutputChannel & InChannel,EAvaBroadcastChannelChange InChange)
```

AST · строки 237–251

```
239 Если (EnumHasAnyFlags(InChange, EAvaBroadcastChannelChange::State))
241   Вызывает OnChannelBroadcastStateChanged(InChannel)
243 Если (EnumHasAnyFlags(InChange, EAvaBroadcastChannelChange::RenderTarget))
245   Вызывает OnChannelRenderTargetChanged(InChannel)
247 Если (EnumHasAnyFlags(InChange, EAvaBroadcastChannelChange::MediaOutputs))
249   Вызывает OnChannelMediaOutputsChanged(InChannel)
```

<a id="sym-838984"></a>

## SAvaBroadcastChannel::OnChannelBroadcastStateChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 253 · function

```
void SAvaBroadcastChannel::OnChannelBroadcastStateChanged(const FAvaBroadcastOutputChannel & InChannel)
```

AST · строки 253–269

```
255 Если (InChannel.IsValidChannel() && InChannel.GetChannelName() == ChannelName)
257   Записывает в ChannelState значение InChannel.GetState()
258   Записывает в ChannelStateText значение FAvaMediaEditorUtils::GetChannelStatusText(ChannelState, InChannel.GetIssueSeverity())
259   Записывает в ChannelStatusBrush значение FAvaMediaEditorUtils::GetChannelStatusBrush(ChannelState, InChannel.GetIssueSeverity())
261   Если (ChannelState != EAvaBroadcastChannelState::Live)
263     Вызывает ChannelPreviewBrush.Reset()
267   Вызывает OnChannelRenderTargetChanged(InChannel)
```

<a id="sym-838985"></a>

## SAvaBroadcastChannel::OnChannelRenderTargetChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 271 · function

```
void SAvaBroadcastChannel::OnChannelRenderTargetChanged(const FAvaBroadcastOutputChannel & InChannel)
```

AST · строки 271–297

```
273 Если (InChannel.IsValidChannel() && InChannel.GetChannelName() == ChannelName)
275   Объявляет — UTextureRenderTarget2D* const RenderTarget = InChannel.GetCurrentRenderTarget(true);
279   Записывает в bShouldInvertAlpha значение InChannel.GetPlaceholderRenderTarget() != RenderTarget
281   Если (RenderTarget)
283     Объявляет — const FVector2D RenderTargetSize(RenderTarget->SizeX, RenderTarget->SizeY);
286     Если (!ChannelPreviewBrush.IsValid() || ChannelPreviewBrush->GetResourceObject() != RenderTarget)
288       Записывает в ChannelPreviewBrush значение MakeShared<FSlateImageBrush>(RenderTarget, RenderTargetSize)
291     Иначе
291       Если (ChannelPreviewBrush->GetImageSize() != RenderTargetSize)
293         Вызывает ChannelPreviewBrush->SetImageSize(RenderTargetSize)
```

<a id="sym-838986"></a>

## SAvaBroadcastChannel::OnChannelMediaOutputsChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 299 · function

```
void SAvaBroadcastChannel::OnChannelMediaOutputsChanged(const FAvaBroadcastOutputChannel & InChannel)
```

AST · строки 299–348

```
301 Если (InChannel.IsValidChannel() && InChannel.GetChannelName() == ChannelName)
303   Объявляет — TSet<UMediaOutput*> CurrentMediaOutputs(InChannel.GetMediaOutputs());
305   Объявляет — TSet<UMediaOutput*> SeenMediaOutputs;
306   Вызывает SeenMediaOutputs.Reserve(OutputTileItems.Num())
309   Цикл — for (TArray<FAvaBroadcastOutputTileItemPtr>::TIterator Iter = OutputTileItems.CreateIterator(); Iter; ++Iter)
311     Объявляет — const FAvaBroadcastOutputTileItemPtr& Item = *Iter;
314     Если (!Item.IsValid())
316       Вызывает Iter.RemoveCurrent()
317       Переходит к следующей итерации — continue;
320     Объявляет — UMediaOutput* const MediaOutput = Item->GetMediaOutput();
321     Если (!IsValid(MediaOutput) || !CurrentMediaOutputs.Contains(MediaOutput))
323       Вызывает Iter.RemoveCurrent()
325     Иначе
327       Вызывает SeenMediaOutputs.Add(MediaOutput)
333   Объявляет — TArray<UMediaOutput*> NewMediaOutputs = CurrentMediaOutputs.Difference(SeenMediaOutputs).Array();
334   Вызывает OutputTileItems.Reserve(OutputTileItems.Num() + NewMediaOutputs.Num())
336   Перебор — for (UMediaOutput* const MediaOutput : NewMediaOutputs)
338     Объявляет — TSharedPtr<FAvaBroadcastOutputTileItem> Item = MakeShared<FAvaBroadcastOutputTileItem>(ChannelName, MediaOutput);
339     Вызывает OutputTileItems.Add(Item)
343   Если (OutputTileListView.IsValid())
345     Вызывает OutputTileListView->RequestListRefresh()
```

<a id="sym-838987"></a>

## SAvaBroadcastChannel::OnOutputTileSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 350 · function

```
void SAvaBroadcastChannel::OnOutputTileSelectionChanged(const TSharedPtr<FAvaBroadcastOutputTileItem> & Item)
```

AST · строки 350–357

```
352 Если (OutputTileListView.IsValid() && !OutputTileItems.Contains(Item))
355   Вызывает OutputTileListView->Private_ClearSelection()
```

<a id="sym-838988"></a>

## SAvaBroadcastChannel::DeleteSelectedOutputTiles

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 359 · function

```
void SAvaBroadcastChannel::DeleteSelectedOutputTiles()
```

AST · строки 359–387

```
361 Если (OutputTileListView.IsValid() && OutputTileListView->GetNumItemsSelected() > 0)
363   Объявляет — TArray<FAvaBroadcastOutputTileItemPtr> SelectedTiles = OutputTileListView->GetSelectedItems();
364   Объявляет — TArray<UMediaOutput*> MediaOutputs;
365   Вызывает MediaOutputs.Reserve(SelectedTiles.Num())
367   Перебор — for (const FAvaBroadcastOutputTileItemPtr& SelectedTile : SelectedTiles)
369     Если (SelectedTile.IsValid())
371       Вызывает MediaOutputs.Add(SelectedTile->GetMediaOutput())
375   Объявляет — FScopedTransaction Transaction(LOCTEXT("RemoveMediaOutputs", "Remove Media Outputs"));
377   Объявляет — UAvaBroadcast& Broadcast = UAvaBroadcast::Get();
378   Вызывает Broadcast.Modify()
380   Объявляет — const int32 RemovedCount = Broadcast.GetCurrentProfile().RemoveChannelMediaOutputs(ChannelName, MediaOutputs);
382   Если (RemovedCount == 0)
384     Вызывает Transaction.Cancel()
```

<a id="sym-838989"></a>

## SAvaBroadcastChannel::GetChannelStatusText

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 389 · function

```
FText SAvaBroadcastChannel::GetChannelStatusText() const
```

AST · строки 389–392

```
391 Возвращает ChannelStateText
```

<a id="sym-838990"></a>

## SAvaBroadcastChannel::GetChannelStatusOptions

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 394 · function

```
TSharedRef<SWidget> SAvaBroadcastChannel::GetChannelStatusOptions()
```

AST · строки 394–422

```
396 Объявляет — FMenuBuilder Builder(true, nullptr);
398 Вызывает Builder.BeginSection("Status", LOCTEXT("BroadcastStatus", "Broadcast Status"))
400 Объявляет — const FAvaBroadcastOutputChannel& Channel = UAvaBroadcast::Get().GetCurrentProfile().GetChannel(ChannelName);
402 Если (Channel.GetState() != EAvaBroadcastChannelState::Offline)
404   Цикл — for (uint8 Index = 0; Index < static_cast<uint8>(EAvaBroadcastChannelState::Max); ++Index)
406     Объявляет — const EAvaBroadcastChannelState State = static_cast<EAvaBroadcastChannelState>(Index);
409     Если (Channel.GetState() != State && State != EAvaBroadcastChannelState::Offline)
411       Вызывает Builder.AddMenuEntry(StaticEnum<EAvaBroadcastChannelState>()->GetDisplayNameTextByIndex(Index) , FText::GetEmpty() , FSlateIcon() , FUIAction(FExecuteAction::CreateSP(this, &SAvaBroadcastChannel::OnChannelStatusSelected, State)))
419 Вызывает Builder.EndSection()
421 Возвращает Builder.MakeWidget()
```

<a id="sym-838991"></a>

## SAvaBroadcastChannel::MakeChannelVerticalBox

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 424 · function

```
TSharedRef<SWidget> SAvaBroadcastChannel::MakeChannelVerticalBox()
```

AST · строки 424–493

```
426 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(0.1f) .Padding(0.f, 2.f, 0.f, 2.f) .VAlign(EVerticalAlignment::VAlign_Fill) .HAlign(EHorizontalAlignment::HAlign_Fill) .MaxHeight(30.f) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFitY) [ SAssignNew(ChannelNameTextBlock, SInlineEditableTextBlock) .Text(this, &SAvaBroadcastChannel::GetChannelNameText) .OnVerifyTextChanged(this, &SAvaBroadcastChannel::OnVerifyChannelNameTextChanged) .OnTextCommitted(this, &SAvaBroadcastChannel::OnChannelNameTextCommitted) .IsReadOnly(this, &SAvaBroadcastChannel::IsReadOnly) .Justification(ETextJustify::Center) ] ] + SVerticalBox::Slot() .FillHeight(0.15f) .MaxHeight(50.f) .VAlign(EVerticalAlignment::VAlign_Fill) .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFitY) [ MakeMediaOutputsTileView() ] ] + SOverlay::Slot() .HAlign(EHorizontalAlignment::HAlign_Center) .VAlign(EVerticalAlignment::VAlign_Center) [ SNew(STextBlock) .Visibility(this, &SAvaBroadcastChannel::GetMediaOutputEmptyTextVisibility) .Text(LOCTEXT("NoMediaOutputsFound", "No Media Outputs. Drag and Drop from the Output Devices List.")) .TextStyle(FAppStyle::Get(), "HintText") ] ] + SVerticalBox::Slot() .FillHeight(0.75f) .VAlign(EVerticalAlignment::VAlign_Fill) .HAlign(EHorizontalAlignment::HAlign_Fill) [ SNew(SBorder) .Visibility(this, &SAvaBroadcastChannel::GetChannelPreviewVisibility) [ SNew(SScaleBox) .Stretch(EStretch::ScaleToFit) .VAlign(EVerticalAlignment::VAlign_Center) .HAlign(EHorizontalAlignment::HAlign_Center) [ SNew(SAvaBroadcastCaptureImage) .ImageArgs(SImage::FArguments() .Image(this, &SAvaBroadcastChannel::GetChannelPreviewBrush)) .ShouldInvertAlpha(this, &SAvaBroadcastChannel::ShouldInvertAlpha) .EnableGammaCorrection(false) .EnableBlending(false) ] ] ]
```

<a id="sym-838992"></a>

## SAvaBroadcastChannel::MakeMediaOutputsTileView

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 495 · function

```
TSharedRef<SWidget> SAvaBroadcastChannel::MakeMediaOutputsTileView()
```

AST · строки 495–506

```
497 Возвращает SAssignNew(OutputTileListView, SListView<FAvaBroadcastOutputTileItemPtr>) .Orientation(EOrientation::Orient_Horizontal) .ScrollbarVisibility(EVisibility::Collapsed) .SelectionMode(ESelectionMode::Single) .ListItemsSource(&OutputTileItems) .OnGenerateRow(this, &SAvaBroadcastChannel::OnGenerateMediaOutputTile) .OnSelectionChanged(this, &SAvaBroadcastChannel::OnMediaOutputTileSelectionChanged) .OnContextMenuOpening(this, &SAvaBroadcastChannel::OnMediaOutputTileContextMenuOpening)
```

<a id="sym-838993"></a>

## SAvaBroadcastChannel::OnGenerateMediaOutputTile

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 508 · function

```
TSharedRef<ITableRow> SAvaBroadcastChannel::OnGenerateMediaOutputTile(FAvaBroadcastOutputTileItemPtr Item,const TSharedRef<STableViewBase> & InOwnerTable) const
```

AST · строки 508–517

```
510 Вызывает check(Item.IsValid())
511 Возвращает SNew(STableRow<FAvaBroadcastOutputTileItemPtr>, InOwnerTable) .Padding(FMargin(5.f, 5.f)) .OnDragDetected(Item.ToSharedRef(), &FAvaBroadcastOutputTileItem::OnDragDetected) [ Item->GenerateTile() ]
```

<a id="sym-838994"></a>

## SAvaBroadcastChannel::OnMediaOutputTileSelectionChanged

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 519 · function

```
void SAvaBroadcastChannel::OnMediaOutputTileSelectionChanged(FAvaBroadcastOutputTileItemPtr Item,ESelectInfo::Type SelectInfo)
```

AST · строки 519–525

```
521 Если (TSharedPtr<FAvaBroadcastEditor> BroadcastEditor = BroadcastEditorWeak.Pin())
523   Вызывает BroadcastEditor->SelectOutputTile(Item)
```

<a id="sym-838995"></a>

## SAvaBroadcastChannel::OnMediaOutputTileContextMenuOpening

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 527 · function

```
TSharedPtr<SWidget> SAvaBroadcastChannel::OnMediaOutputTileContextMenuOpening() const
```

AST · строки 527–536

```
529 Объявляет — FMenuBuilder MenuBuilder(true, MediaOutputCommandList);
530 Вызывает MenuBuilder.BeginSection("Edit", LOCTEXT("Edit", "Edit"))
532 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete)
534 Вызывает MenuBuilder.EndSection()
535 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-838996"></a>

## SAvaBroadcastChannel::OnDragEnter

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 538 · function

```
void SAvaBroadcastChannel::OnDragEnter(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 538–558

```
540 Вызывает SetDragging(false)
541 Если (CanEditChanges())
543   Если (const TSharedPtr<FAvaBroadcastOutputTreeItemDragDropOp> OutputClassDragDropOp = DragDropEvent.GetOperationAs<FAvaBroadcastOutputTreeItemDragDropOp>())
545     Если (OutputClassDragDropOp->IsValidToDropInChannel(ChannelName))
547       Вызывает SetDragging(true)
550   Иначе
550     Если (const TSharedPtr<FAvaBroadcastOutputTileItemDragDropOp> OutputTileDragDropOp = DragDropEvent.GetOperationAs<FAvaBroadcastOutputTileItemDragDropOp>())
552       Если (OutputTileDragDropOp->IsValidToDropInChannel(ChannelName))
554         Вызывает SetDragging(true)
```

<a id="sym-838997"></a>

## SAvaBroadcastChannel::OnDragLeave

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 560 · function

```
void SAvaBroadcastChannel::OnDragLeave(const FDragDropEvent & DragDropEvent)
```

Передаёт управление SetDragging с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 560–563

```
562 Вызывает SetDragging(false)
```

<a id="sym-838998"></a>

## SAvaBroadcastChannel::OnDrop

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 565 · function

```
FReply SAvaBroadcastChannel::OnDrop(const FGeometry & MyGeometry,const FDragDropEvent & DragDropEvent)
```

AST · строки 565–580

```
567 Вызывает SetDragging(false)
568 Если (CanEditChanges())
570   Если (const TSharedPtr<FAvaBroadcastOutputTreeItemDragDropOp> OutputItemDragDropOp = DragDropEvent.GetOperationAs<FAvaBroadcastOutputTreeItemDragDropOp>())
572     Вызывает OutputItemDragDropOp->OnChannelDrop(ChannelName)
574   Иначе
574     Если (const TSharedPtr<FAvaBroadcastOutputTileItemDragDropOp> OutputTileDragDropOp = DragDropEvent.GetOperationAs<FAvaBroadcastOutputTileItemDragDropOp>())
576       Вызывает OutputTileDragDropOp->OnChannelDrop(ChannelName)
579 Возвращает FReply::Unhandled()
```

<a id="sym-838999"></a>

## SAvaBroadcastChannel::OnKeyDown

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 582 · function

```
FReply SAvaBroadcastChannel::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 582–589

```
584 Если (MediaOutputCommandList.IsValid() && MediaOutputCommandList->ProcessCommandBindings(InKeyEvent))
586   Возвращает FReply::Handled()
588 Возвращает FReply::Unhandled()
```

<a id="sym-839000"></a>

## SAvaBroadcastChannel::SetDragging

Plugins/VirtualProduction/Avalanche/Source/AvalancheMediaEditor/Private/Broadcast/ChannelGrid/Slate/SAvaBroadcastChannel.cpp, строка 591 · function

```
void SAvaBroadcastChannel::SetDragging(bool bIsDragging)
```

AST · строки 591–596

```
593 Записывает в DragVisibility значение bIsDragging ? EVisibility::SelfHitTestInvisible : EVisibility::Hidden
```

