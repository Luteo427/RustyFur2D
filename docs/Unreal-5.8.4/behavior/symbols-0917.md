# Записи 916001–917000

[По модулям](README.md) · [Предыдущий том](symbols-0916.md) · [Следующий том](symbols-0918.md)

<a id="sym-916001"></a>

## UE::VCamCore::FGameViewportSystem::ReleaseViewTarget::__anon5c01b2f70502

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/GameViewportSystem.cpp, строка 232 · function

```
UE::VCamCore::FGameViewportSystem::ReleaseViewTarget::__anon5c01b2f70502(TWeakObjectPtr<APlayerController> PC)
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает PC.Get()
```

<a id="sym-916002"></a>

## UE::VCamCore::FGameViewportSystem::GetActorLock

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/GameViewportSystem.h, строка 22 · prototype

```
TWeakObjectPtr<AActor> UE::VCamCore::FGameViewportSystem::GetActorLock(EVCamTargetViewportID ViewportID) const
```

[Разбор связанной реализации](symbols-0916.md#sym-915988)

Комментарий исходника

```
~ Begin IViewportLocker Interface
```

<a id="sym-916003"></a>

## UE::VCamCore::FGameViewportSystem::GetCinematicActorLock

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/GameViewportSystem.h, строка 23 · function

```
TWeakObjectPtr<AActor> UE::VCamCore::FGameViewportSystem::GetCinematicActorLock(EVCamTargetViewportID ViewportID) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 23–23

```
23 Возвращает nullptr
```

<a id="sym-916004"></a>

## UE::VCamCore::FGameViewportSystem::IsViewportLocked

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/GameViewportSystem.h, строка 24 · prototype

```
bool UE::VCamCore::FGameViewportSystem::IsViewportLocked(EVCamTargetViewportID ViewportID) const
```

[Разбор связанной реализации](symbols-0916.md#sym-915989)

<a id="sym-916005"></a>

## UE::VCamCore::FGameViewportSystem::SetActorLock

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/GameViewportSystem.h, строка 25 · prototype

```
void UE::VCamCore::FGameViewportSystem::SetActorLock(EVCamTargetViewportID ViewportID,const FActorLockContext & Context)
```

[Разбор связанной реализации](symbols-0916.md#sym-915990)

<a id="sym-916006"></a>

## UE::VCamCore::FGameViewportSystem::ApplyOverrideResolutionForViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/GameViewportSystem.h, строка 29 · prototype

```
void UE::VCamCore::FGameViewportSystem::ApplyOverrideResolutionForViewport(EVCamTargetViewportID ViewportID,uint32 NewViewportSizeX,uint32 NewViewportSizeY)
```

[Разбор связанной реализации](symbols-0916.md#sym-915991)

Комментарий исходника

```
~ Begin IViewportResolutionChanger Interface
```

<a id="sym-916007"></a>

## UE::VCamCore::FGameViewportSystem::RestoreOverrideResolutionForViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/GameViewportSystem.h, строка 30 · prototype

```
void UE::VCamCore::FGameViewportSystem::RestoreOverrideResolutionForViewport(EVCamTargetViewportID ViewportID)
```

[Разбор связанной реализации](symbols-0916.md#sym-915992)

<a id="sym-916008"></a>

## UE::VCamCore::FGameViewportSystem::GetSceneViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/GameViewportSystem.h, строка 34 · prototype

```
TSharedPtr<FSceneViewport> UE::VCamCore::FGameViewportSystem::GetSceneViewport(EVCamTargetViewportID ViewportID) const
```

[Разбор связанной реализации](symbols-0916.md#sym-915993)

Комментарий исходника

```
~ Begin IViewportGetter Interface
```

<a id="sym-916009"></a>

## UE::VCamCore::FGameViewportSystem::GetInputWindow

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/GameViewportSystem.h, строка 35 · prototype

```
TWeakPtr<SWindow> UE::VCamCore::FGameViewportSystem::GetInputWindow(EVCamTargetViewportID ViewportID) const
```

[Разбор связанной реализации](symbols-0916.md#sym-915994)

<a id="sym-916010"></a>

## UE::VCamCore::FGameViewportSystem::TakeActorLock

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/GameViewportSystem.h, строка 48 · prototype

```
void UE::VCamCore::FGameViewportSystem::TakeActorLock(EVCamTargetViewportID ViewportID,const FActorLockContext & Context)
```

[Разбор связанной реализации](symbols-0916.md#sym-915995)

<a id="sym-916011"></a>

## UE::VCamCore::FGameViewportSystem::ReleaseViewTarget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/GameViewportSystem.h, строка 49 · prototype

```
void UE::VCamCore::FGameViewportSystem::ReleaseViewTarget(EVCamTargetViewportID ViewportID)
```

[Разбор связанной реализации](symbols-0916.md#sym-915999)

<a id="sym-916012"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetActorLock

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 31 · function

```
TWeakObjectPtr<AActor> UE::VCamCore::FViewportSystemSwitcher::GetActorLock(EVCamTargetViewportID ViewportID) const
```

AST · строки 31–31

```
31 Возвращает GetViewportLocker().GetActorLock(ViewportID)
```

<a id="sym-916013"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetCinematicActorLock

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 32 · function

```
TWeakObjectPtr<AActor> UE::VCamCore::FViewportSystemSwitcher::GetCinematicActorLock(EVCamTargetViewportID ViewportID) const
```

AST · строки 32–32

```
32 Возвращает GetViewportLocker().GetCinematicActorLock(ViewportID)
```

<a id="sym-916014"></a>

## UE::VCamCore::FViewportSystemSwitcher::IsViewportLocked

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 33 · function

```
bool UE::VCamCore::FViewportSystemSwitcher::IsViewportLocked(EVCamTargetViewportID ViewportID) const
```

AST · строки 33–33

```
33 Возвращает GetViewportLocker().IsViewportLocked(ViewportID)
```

<a id="sym-916015"></a>

## UE::VCamCore::FViewportSystemSwitcher::SetActorLock

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 34 · function

```
void UE::VCamCore::FViewportSystemSwitcher::SetActorLock(EVCamTargetViewportID ViewportID,const FActorLockContext & LockInfo)
```

AST · строки 34–34

```
34 Возвращает GetViewportLocker().SetActorLock(ViewportID, LockInfo)
```

<a id="sym-916016"></a>

## UE::VCamCore::FViewportSystemSwitcher::ApplyOverrideResolutionForViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 38 · function

```
void UE::VCamCore::FViewportSystemSwitcher::ApplyOverrideResolutionForViewport(EVCamTargetViewportID ViewportID,uint32 NewViewportSizeX,uint32 NewViewportSizeY)
```

AST · строки 38–38

```
38 Вызывает GetResolutionChanger().ApplyOverrideResolutionForViewport(ViewportID, NewViewportSizeX, NewViewportSizeY)
```

<a id="sym-916017"></a>

## UE::VCamCore::FViewportSystemSwitcher::RestoreOverrideResolutionForViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 39 · function

```
void UE::VCamCore::FViewportSystemSwitcher::RestoreOverrideResolutionForViewport(EVCamTargetViewportID ViewportID)
```

AST · строки 39–39

```
39 Вызывает GetResolutionChanger().RestoreOverrideResolutionForViewport(ViewportID)
```

<a id="sym-916018"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetSceneViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 43 · function

```
TSharedPtr<FSceneViewport> UE::VCamCore::FViewportSystemSwitcher::GetSceneViewport(EVCamTargetViewportID ViewportID) const
```

AST · строки 43–43

```
43 Возвращает GetViewportGetter().GetSceneViewport(ViewportID)
```

<a id="sym-916019"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetInputWindow

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 44 · function

```
TWeakPtr<SWindow> UE::VCamCore::FViewportSystemSwitcher::GetInputWindow(EVCamTargetViewportID ViewportID) const
```

AST · строки 44–44

```
44 Возвращает GetViewportGetter().GetInputWindow(ViewportID)
```

<a id="sym-916020"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetEditorViewportClient

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 46 · function

```
FLevelEditorViewportClient * UE::VCamCore::FViewportSystemSwitcher::GetEditorViewportClient(EVCamTargetViewportID ViewportID) const
```

AST · строки 46–46

```
46 Возвращает GetViewportGetter().GetEditorViewportClient(ViewportID)
```

<a id="sym-916021"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetViewportLocker

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 57 · function

```
const IViewportLocker & UE::VCamCore::FViewportSystemSwitcher::GetViewportLocker() const
```

Границы Ctags · строки 57–57

```
57 Возвращает GetInterface<IViewportLocker>()
```

<a id="sym-916022"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetViewportLocker

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 58 · function

```
IViewportLocker & UE::VCamCore::FViewportSystemSwitcher::GetViewportLocker()
```

Границы Ctags · строки 58–58

```
58 Возвращает GetInterface<IViewportLocker>()
```

<a id="sym-916023"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetResolutionChanger

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 59 · function

```
const IViewportResolutionChanger & UE::VCamCore::FViewportSystemSwitcher::GetResolutionChanger() const
```

Границы Ctags · строки 59–59

```
59 Возвращает GetInterface<IViewportResolutionChanger>()
```

<a id="sym-916024"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetResolutionChanger

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 60 · function

```
IViewportResolutionChanger & UE::VCamCore::FViewportSystemSwitcher::GetResolutionChanger()
```

Границы Ctags · строки 60–60

```
60 Возвращает GetInterface<IViewportResolutionChanger>()
```

<a id="sym-916025"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetViewportGetter

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 61 · function

```
const IViewportGetter & UE::VCamCore::FViewportSystemSwitcher::GetViewportGetter() const
```

Границы Ctags · строки 61–61

```
61 Возвращает GetInterface<IViewportGetter>()
```

<a id="sym-916026"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetViewportGetter

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 62 · function

```
IViewportGetter & UE::VCamCore::FViewportSystemSwitcher::GetViewportGetter()
```

Границы Ctags · строки 62–62

```
62 Возвращает GetInterface<IViewportGetter>()
```

<a id="sym-916027"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetInterface

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 65 · function

```
const T & UE::VCamCore::FViewportSystemSwitcher::GetInterface() const
```

Границы Ctags · строки 65–68

```
67 Возвращает const_cast<FViewportSystemSwitcher*>(this)->GetInterface<T>()
```

<a id="sym-916028"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetInterface

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 71 · function

```
T & UE::VCamCore::FViewportSystemSwitcher::GetInterface()
```

Границы Ctags · строки 71–89

```
73 Ветка препроцессора — #if WITH_EDITOR
75   Если (Cast<UGameEngine>(GEngine))
77     Возвращает GameSystem
80   Объявляет — bool bIsGameWorld = Algo::AnyOf(GEngine->GetWorldContexts(), [](const FWorldContext& Context) { return Context.WorldType == EWorldType::Game || Context.WorldType == EWorldType::PIE || Context.WorldType == EWorldType::GamePreview; });
85   Возвращает bIsGameWorld ? static_cast<T&>(GameSystem) : EditorSystem
86   Ветка препроцессора — #else
87     Возвращает GameSystem
```

<a id="sym-916029"></a>

## UE::VCamCore::FViewportSystemSwitcher::GetInterface::__anonb08913ab0102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/Systems/ViewportSystemSwitcher.h, строка 81 · function

```
UE::VCamCore::FViewportSystemSwitcher::GetInterface::__anonb08913ab0102(const FWorldContext& Context)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — []
82 Возвращает Context.WorldType == EWorldType::Game || Context.WorldType == EWorldType::PIE || Context.WorldType == EWorldType::GamePreview
```

<a id="sym-916030"></a>

## UE::VCamCore::FViewportLockManager::FViewportLockManager

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.cpp, строка 12 · function

```
UE::VCamCore::FViewportLockManager::FViewportLockManager(IViewportLocker & ViewportLocker,FHasViewportOwnership HasViewportOwnershipDelegate)
```

AST · строки 12–15

```
13 Инициализирует — : ViewportLocker(ViewportLocker) , HasViewportOwnershipDelegate(MoveTemp(HasViewportOwnershipDelegate))
15 Пустое тело функции.
```

<a id="sym-916031"></a>

## UE::VCamCore::FViewportLockManager::GetLockState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.cpp, строка 17 · function

```
FViewportLockManager::FViewportLockState & UE::VCamCore::FViewportLockManager::GetLockState(EVCamTargetViewportID ViewportID)
```

Границы Ctags · строки 17–21

```
19 Операция — static_assert(static_cast<int32>(EVCamTargetViewportID::Viewport1) == 0, "Update this location");
20 Возвращает LockState[static_cast<int32>(ViewportID)]
```

<a id="sym-916032"></a>

## UE::VCamCore::FViewportLockManager::UpdateViewportLockState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.cpp, строка 23 · function

```
void UE::VCamCore::FViewportLockManager::UpdateViewportLockState(TConstArrayView<TWeakObjectPtr<UVCamComponent>> RegisteredVCams)
```

AST · строки 23–29

```
25 Вызывает UpdateViewport(RegisteredVCams, EVCamTargetViewportID::Viewport1)
26 Вызывает UpdateViewport(RegisteredVCams, EVCamTargetViewportID::Viewport2)
27 Вызывает UpdateViewport(RegisteredVCams, EVCamTargetViewportID::Viewport3)
28 Вызывает UpdateViewport(RegisteredVCams, EVCamTargetViewportID::Viewport4)
```

<a id="sym-916033"></a>

## UE::VCamCore::FViewportLockManager::WantsToLockViewportTo

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.cpp, строка 31 · function

```
bool UE::VCamCore::FViewportLockManager::WantsToLockViewportTo(const UVCamOutputProviderBase & OutputProvider) const
```

AST · строки 31–45

```
33 Объявляет — const EVCamTargetViewportID TargetViewportID = OutputProvider.GetTargetViewport();
34 Объявляет — const TWeakObjectPtr<AActor> ActorLock = ViewportLocker.GetActorLock(TargetViewportID);
35 Объявляет — const TWeakObjectPtr<AActor> CinematicActorLock = ViewportLocker.GetCinematicActorLock(TargetViewportID);
37 Объявляет — AActor* OwningActor = OutputProvider.GetTypedOuter<AActor>();
38 Объявляет — const bool bIsExternalLockInPlace = ViewportLocker.IsViewportLocked(TargetViewportID) && ((ActorLock != nullptr && ActorLock != OwningActor) || CinematicActorLock != nullptr);
41 Объявляет — UVCamComponent* Component = OutputProvider.GetVCamComponent();
42 Объявляет — const bool bWantsLock = HasViewportOwnershipDelegate.Execute(OutputProvider) && Component && Component->GetViewportLockState().ShouldLock(TargetViewportID);
44 Возвращает ensure(OwningActor) && !bIsExternalLockInPlace && bWantsLock
```

<a id="sym-916034"></a>

## UE::VCamCore::FViewportLockManager::UpdateViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.cpp, строка 47 · function

```
void UE::VCamCore::FViewportLockManager::UpdateViewport(TConstArrayView<TWeakObjectPtr<UVCamComponent>> RegisteredVCams,EVCamTargetViewportID ViewportID)
```

AST · строки 47–83

```
49 Объявляет — FViewportLockState& LockInfo = GetLockState(ViewportID);
50 Объявляет — const TWeakObjectPtr<const UVCamOutputProviderBase>& WeakLockReason = LockInfo.LockReason;
51 Объявляет — const UVCamOutputProviderBase* LockReason = WeakLockReason.Get();
52 Объявляет — const bool bWasLockReasonInvalidated = LockReason && (!HasViewportOwnershipDelegate.Execute(*LockReason) || LockReason->GetTargetViewport() != ViewportID);
55 Если (bWasLockReasonInvalidated || WeakLockReason.IsStale())
57   Вызывает ClearActorLock(ViewportID, LockInfo)
60 Перебор — for (const TWeakObjectPtr<UVCamComponent>& WeakVCamComponent : RegisteredVCams)
62   Объявляет — UVCamComponent* VCamComponent = WeakVCamComponent.Get();
63   Если (!VCamComponent)
65     Переходит к следующей итерации — continue;
68   Перебор — for (UVCamOutputProviderBase* OutputProvider : VCamComponent->GetOutputProviders())
70     Если (!OutputProvider)
72       Переходит к следующей итерации — continue;
75     Объявляет — const EVCamTargetViewportID TargetViewportID = OutputProvider->GetTargetViewport();
76     Если (WantsToLockViewportTo(*OutputProvider))
78       Вызывает ViewportLocker.SetActorLock(TargetViewportID, FActorLockContext{ OutputProvider })
79       Вызывает GetLockState(TargetViewportID).SetLockReason(*OutputProvider, *OutputProvider->GetTypedOuter<AActor>())
```

<a id="sym-916035"></a>

## UE::VCamCore::FViewportLockManager::ClearActorLock

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.cpp, строка 85 · function

```
void UE::VCamCore::FViewportLockManager::ClearActorLock(EVCamTargetViewportID ViewportID,FViewportLockState & LockInfo)
```

AST · строки 85–98

```
87 Объявляет — const TWeakObjectPtr<AActor> WeakCurrentLock = ViewportLocker.GetActorLock(ViewportID);
88 Объявляет — const AActor* CurrentLock = WeakCurrentLock.Get();
89 Объявляет — const bool bHasLockedActorChanged = CurrentLock && LockInfo.OwningActor != CurrentLock;
92 Если (!bHasLockedActorChanged)
94   Вызывает ViewportLocker.SetActorLock(ViewportID, FActorLockContext{ nullptr })
97 Вызывает LockInfo.Reset()
```

<a id="sym-916036"></a>

## UE::VCamCore::FViewportLockManager::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.h, строка 28 · prototype

```
UE::VCamCore::FViewportLockManager::DECLARE_DELEGATE_RetVal_OneParam(bool,FHasViewportOwnership,const UVCamOutputProviderBase &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FHasViewportOwnership,const UVCamOutputProviderBase &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-916037"></a>

## UE::VCamCore::FViewportLockManager::FViewportLockManager

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.h, строка 29 · prototype

```
UE::VCamCore::FViewportLockManager::FViewportLockManager(IViewportLocker & ViewportLocker UE_LIFETIMEBOUND,FHasViewportOwnership HasViewportOwnershipDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-916038"></a>

## UE::VCamCore::FViewportLockManager::UpdateViewportLockState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.h, строка 35 · prototype

```
void UE::VCamCore::FViewportLockManager::UpdateViewportLockState(TConstArrayView<TWeakObjectPtr<UVCamComponent>> RegisteredVCams)
```

[Разбор связанной реализации](symbols-0917.md#sym-916032)

Комментарий исходника

```
Checks which of the output providers in the given VCam array should lock the viewport.
```

<a id="sym-916039"></a>

## UE::VCamCore::FViewportLockManager::WantsToLockViewportTo

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.h, строка 38 · prototype

```
bool UE::VCamCore::FViewportLockManager::WantsToLockViewportTo(const UVCamOutputProviderBase & OutputProvider) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916033)

Комментарий исходника

```
@return Whether the viewport should be locked to this OutputProvider.
```

<a id="sym-916040"></a>

## UE::VCamCore::FViewportLockManager::FViewportLockState::SetLockReason

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.h, строка 57 · function

```
void UE::VCamCore::FViewportLockManager::FViewportLockState::SetLockReason(const UVCamOutputProviderBase & InLockReason,const AActor & InOwningActor)
```

AST · строки 57–62

```
59 Вызывает check(InLockReason.IsIn(&InOwningActor))
60 Записывает в LockReason значение &InLockReason
61 Записывает в OwningActor значение &InOwningActor
```

<a id="sym-916041"></a>

## UE::VCamCore::FViewportLockManager::FViewportLockState::Reset

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.h, строка 64 · function

```
void UE::VCamCore::FViewportLockManager::FViewportLockState::Reset()
```

AST · строки 64–68

```
66 Вызывает LockReason.Reset()
67 Вызывает OwningActor.Reset()
```

<a id="sym-916042"></a>

## UE::VCamCore::FViewportLockManager::GetLockState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.h, строка 71 · prototype

```
FViewportLockState & UE::VCamCore::FViewportLockManager::GetLockState(EVCamTargetViewportID ViewportID)
```

[Разбор связанной реализации](symbols-0917.md#sym-916031)

<a id="sym-916043"></a>

## UE::VCamCore::FViewportLockManager::UpdateViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.h, строка 74 · prototype

```
void UE::VCamCore::FViewportLockManager::UpdateViewport(TConstArrayView<TWeakObjectPtr<UVCamComponent>> RegisteredVCams,EVCamTargetViewportID ViewportID)
```

[Разбор связанной реализации](symbols-0917.md#sym-916034)

Комментарий исходника

```
Updates the viewport lock given the registered VCams.
```

<a id="sym-916044"></a>

## UE::VCamCore::FViewportLockManager::ClearActorLock

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportLockManager.h, строка 76 · prototype

```
void UE::VCamCore::FViewportLockManager::ClearActorLock(EVCamTargetViewportID ViewportID,FViewportLockState & LockInfo)
```

[Разбор связанной реализации](symbols-0917.md#sym-916035)

Комментарий исходника

```
Takes away the viewport from an output provider assigned to ViewportID.
```

<a id="sym-916045"></a>

## UE::VCamCore::FViewportManagerBase::FViewportManagerBase

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 13 · function

```
UE::VCamCore::FViewportManagerBase::FViewportManagerBase(IViewportLocker & ViewportLocker,IViewportResolutionChanger & ResolutionChanger,FOverrideShouldHaveOwnership OverrideShouldHaveOwnership)
```

AST · строки 13–35

```
18 Инициализирует — : ViewportLocker(ViewportLocker) , ResolutionChanger(ResolutionChanger) , OverrideShouldHaveOwnership(MoveTemp(OverrideShouldHaveOwnership)) , LockManager( ViewportLocker, FViewportLockManager::FHasViewportOwnership::CreateRaw(this, &FViewportManagerBase::HasViewportOwnership) ) , ResolutionManager( ResolutionChanger, FViewportLockManager::FHasViewportOwnership::CreateRaw(this, &FViewportManagerBase::HasViewportOwnership) )
30 Вызывает FCoreDelegates::OnEndFrame.AddRaw(this, &FViewportManagerBase::OnEndOfFrame)
31 Вызывает ViewportOwnership.OnOwnershipChanged().AddLambda([this](auto, auto) { RequestLockRefresh(); })
```

<a id="sym-916046"></a>

## UE::VCamCore::FViewportManagerBase::FViewportManagerBase::__anonac84058c0102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 32 · function

```
UE::VCamCore::FViewportManagerBase::FViewportManagerBase::__anonac84058c0102(auto, auto)
```

Лямбда AST · строки 32–34

```
31 Захват лямбды — [this]
33 Вызывает RequestLockRefresh()
```

<a id="sym-916047"></a>

## UE::VCamCore::FViewportManagerBase::~FViewportManagerBase

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 37 · function

```
UE::VCamCore::FViewportManagerBase::~FViewportManagerBase()
```

Передаёт управление FCoreDelegates::OnEndFrame.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 37–40

```
39 Вызывает FCoreDelegates::OnEndFrame.RemoveAll(this)
```

<a id="sym-916048"></a>

## UE::VCamCore::FViewportManagerBase::RegisterVCamComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 42 · function

```
void UE::VCamCore::FViewportManagerBase::RegisterVCamComponent(UVCamComponent & Component)
```

AST · строки 42–49

```
44 Если (!RegisteredVCams.Contains(&Component))
46   Вызывает RegisteredVCams.Add(&Component)
47   Вызывает RequestLockRefresh()
```

<a id="sym-916049"></a>

## UE::VCamCore::FViewportManagerBase::UnregisterVCamComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 51 · function

```
void UE::VCamCore::FViewportManagerBase::UnregisterVCamComponent(UVCamComponent & Component)
```

AST · строки 51–58

```
53 Если (RegisteredVCams.Contains(&Component))
55   Вызывает RegisteredVCams.Remove(&Component)
56   Вызывает RemoveOwnership(Component)
```

<a id="sym-916050"></a>

## UE::VCamCore::FViewportManagerBase::OnEndOfFrame

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 60 · function

```
void UE::VCamCore::FViewportManagerBase::OnEndOfFrame()
```

AST · строки 60–92

```
63 Объявляет — const TInlineComponentArray<TWeakObjectPtr<UVCamComponent>> RemovedThisTick = CleanseRegisteredVCams();
65 Вызывает UpdateAllOwnership(RemovedThisTick)
67 Вызывает UpdatePilotState()
69 Обновляет bHasRequestedResolutionRefresh операцией |= с bHasRequestedLockRefresh
70 Если (!bHasRequestedLockRefresh && !bHasRequestedResolutionRefresh)
72   Завершает вызов без значения
74 Вызывает UE_LOGF(LogVCamCore, Verbose, "Refreshing viewport locks: bHasRequestedLockRefresh=%d, bHasRequestedResolutionRefresh=%d", bHasRequestedLockRefresh, bHasRequestedResolutionRefresh )
79 Если (bHasRequestedLockRefresh)
81   Записывает в bHasRequestedLockRefresh значение false
82   Вызывает LockManager.UpdateViewportLockState(RegisteredVCams)
85   Вызывает UpdatePilotStateNoRefresh()
87 Если (bHasRequestedResolutionRefresh)
89   Записывает в bHasRequestedResolutionRefresh значение false
90   Вызывает ResolutionManager.UpdateViewportLockState(RegisteredVCams)
```

<a id="sym-916051"></a>

## UE::VCamCore::FViewportManagerBase::CleanseRegisteredVCams

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 94 · function

```
TInlineComponentArray<TWeakObjectPtr<UVCamComponent>> UE::VCamCore::FViewportManagerBase::CleanseRegisteredVCams()
```

AST · строки 94–107

```
96 Объявляет — TInlineComponentArray<TWeakObjectPtr<UVCamComponent>> Removed;
97 Цикл — for (auto It = RegisteredVCams.CreateIterator(); It; ++It)
99   Если (!It->IsValid())
101     Вызывает Removed.Add(*It)
102     Вызывает RequestLockRefresh()
103     Вызывает It.RemoveCurrent()
106 Возвращает Removed
```

<a id="sym-916052"></a>

## UE::VCamCore::FViewportManagerBase::UpdatePilotState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 109 · function

```
void UE::VCamCore::FViewportManagerBase::UpdatePilotState(bool bAllowRefresh)
```

AST · строки 109–139

```
111 Объявляет — const bool bViewport1 = ViewportLocker.IsViewportLocked(EVCamTargetViewportID::Viewport1);
112 Объявляет — const bool bViewport2 = ViewportLocker.IsViewportLocked(EVCamTargetViewportID::Viewport2);
113 Объявляет — const bool bViewport3 = ViewportLocker.IsViewportLocked(EVCamTargetViewportID::Viewport3);
114 Объявляет — const bool bViewport4 = ViewportLocker.IsViewportLocked(EVCamTargetViewportID::Viewport4);
116 Объявляет — const auto HasViewportChanged = [this](int32 Index) { EVCamTargetViewportID ViewportId = static_cast<EVCamTargetViewportID>(Index); const bool bIsLocked = ViewportLocker.IsViewportLocked(ViewportId); const TWeakObjectPtr<const UVCamOutputProviderBase>* PossibleOwner = ViewportOwnership.GetOwner(ViewportId); const UVCamOutputProviderBase* Owner = PossibleOwner ? PossibleOwner->Get() : nullptr; const bool bIsViewportReadyForVCam = Owner && !bIsLocked && LockManager.WantsToLockViewportTo(*Owner); const bool bHasPilotStateChanged = bIsLocked != ViewportShouldPilotStates[Index]; const bool bHasChanged = bHasPilotStateChanged || bIsViewportReadyForVCam; return bHasChanged; };
129 Объявляет — const bool bHasChanged = HasViewportChanged(0) || HasViewportChanged(1) || HasViewportChanged(2) || HasViewportChanged(3);
130 Если (bAllowRefresh && bHasChanged)
132   Вызывает RequestLockRefresh()
135 Записывает в ViewportShouldPilotStates[0] значение bViewport1
136 Записывает в ViewportShouldPilotStates[1] значение bViewport2
137 Записывает в ViewportShouldPilotStates[2] значение bViewport3
138 Записывает в ViewportShouldPilotStates[3] значение bViewport4
```

<a id="sym-916053"></a>

## UE::VCamCore::FViewportManagerBase::UpdatePilotState::__anonac84058c0202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 117 · function

```
UE::VCamCore::FViewportManagerBase::UpdatePilotState::__anonac84058c0202(int32 Index)
```

Лямбда AST · строки 117–128

```
116 Захват лямбды — [this]
118 Объявляет — EVCamTargetViewportID ViewportId = static_cast<EVCamTargetViewportID>(Index);
119 Объявляет — const bool bIsLocked = ViewportLocker.IsViewportLocked(ViewportId);
121 Объявляет — const TWeakObjectPtr<const UVCamOutputProviderBase>* PossibleOwner = ViewportOwnership.GetOwner(ViewportId);
122 Объявляет — const UVCamOutputProviderBase* Owner = PossibleOwner ? PossibleOwner->Get() : nullptr;
123 Объявляет — const bool bIsViewportReadyForVCam = Owner && !bIsLocked && LockManager.WantsToLockViewportTo(*Owner);
124 Объявляет — const bool bHasPilotStateChanged = bIsLocked != ViewportShouldPilotStates[Index];
126 Объявляет — const bool bHasChanged = bHasPilotStateChanged || bIsViewportReadyForVCam;
127 Возвращает bHasChanged
```

<a id="sym-916054"></a>

## UE::VCamCore::FViewportManagerBase::UpdateAllOwnership

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 141 · function

```
void UE::VCamCore::FViewportManagerBase::UpdateAllOwnership(const TInlineComponentArray<TWeakObjectPtr<UVCamComponent>> & RemovedThisTick)
```

AST · строки 141–177

```
144 Объявляет — const auto CleanUpOwnership = [this, &RemovedThisTick](EVCamTargetViewportID Viewport) { ViewportOwnership.RemovePotentialOwnerIf(Viewport, [&RemovedThisTick, Viewport](const TWeakObjectPtr<const UVCamOutputProviderBase>& WeakOutputProvider) { const UVCamOutputProviderBase* OutputProvider = WeakOutputProvider.Get(); return !OutputProvider // Undo & redo will leave the output provider UObject valid but the VCamComponent will be marked pending destroy // TWeakObjectPtr::IsValid nor IsValid it detect its destruction correctly in that case ... so we'll ask the passed in array instead. || RemovedThisTick.Contains(OutputProvider->GetVCamComponent()) // Output provider has changed target since? || OutputProvider->GetTargetViewport() != Viewport; }); };
157 Вызывает CleanUpOwnership(EVCamTargetViewportID::Viewport1)
158 Вызывает CleanUpOwnership(EVCamTargetViewportID::Viewport2)
159 Вызывает CleanUpOwnership(EVCamTargetViewportID::Viewport3)
160 Вызывает CleanUpOwnership(EVCamTargetViewportID::Viewport4)
163 Перебор — for (const TWeakObjectPtr<UVCamComponent>& WeakVCam : RegisteredVCams)
165   Объявляет — UVCamComponent* VCam = WeakVCam.Get();
166   Вызывает checkf(VCam, TEXT("CleanseRegisteredVCams was supposed to have run before."))
168   Объявляет — const FVCamViewportLocker& LockState = VCam->GetViewportLockState();
169   Перебор — for (UVCamOutputProviderBase* OutputProvider : VCam->GetOutputProviders())
171     Если (OutputProvider)
173       Вызывает UpdateOwnershipFor(LockState, *OutputProvider)
```

<a id="sym-916055"></a>

## UE::VCamCore::FViewportManagerBase::UpdateAllOwnership::__anonac84058c0302

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 145 · function

```
UE::VCamCore::FViewportManagerBase::UpdateAllOwnership::__anonac84058c0302(EVCamTargetViewportID Viewport)
```

Лямбда AST · строки 145–156

```
144 Захват лямбды — [this, &RemovedThisTick]
146 Вызывает ViewportOwnership.RemovePotentialOwnerIf(Viewport, [&RemovedThisTick, Viewport](const TWeakObjectPtr<const UVCamOutputProviderBase>& WeakOutputProvider) { const UVCamOutputProviderBase* OutputProvider = WeakOutputProvider.Get(); return !OutputProvider // Undo & redo will leave the output provider UObject valid but the VCamComponent will be marked pending destroy // TWeakObjectPtr::IsValid nor IsValid it detect its destruction correctly in that case ... so we'll ask the passed in array instead. || RemovedThisTick.Contains(OutputProvider->GetVCamComponent()) // Output provider has changed target since? || OutputProvider->GetTargetViewport() != Viewport; })
```

<a id="sym-916056"></a>

## UE::VCamCore::FViewportManagerBase::UpdateAllOwnership::__anonac84058c0302::__anonac84058c0402

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 147 · function

```
UE::VCamCore::FViewportManagerBase::UpdateAllOwnership::__anonac84058c0302::__anonac84058c0402(const TWeakObjectPtr<const UVCamOutputProviderBase>& WeakOutputProvider)
```

Лямбда AST · строки 147–155

```
146 Захват лямбды — [&RemovedThisTick, Viewport]
148 Объявляет — const UVCamOutputProviderBase* OutputProvider = WeakOutputProvider.Get();
149 Возвращает !OutputProvider // Undo & redo will leave the output provider UObject valid but the VCamComponent will be marked pending destroy // TWeakObjectPtr::IsValid nor IsValid it detect its destruction correctly in that case ... so we'll ask the passed in array instead. || RemovedThisTick.Contains(OutputProvider->GetVCamComponent()) // Output provider has changed target since? || OutputProvider->GetTargetViewport() != Viewport
```

<a id="sym-916057"></a>

## UE::VCamCore::FViewportManagerBase::UpdateOwnershipFor

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 179 · function

```
void UE::VCamCore::FViewportManagerBase::UpdateOwnershipFor(const FVCamViewportLocker & OwnerLockState,const UVCamOutputProviderBase & OutputProvider)
```

AST · строки 179–190

```
181 Если (DetermineOwnershipFor(OutputProvider, OwnerLockState))
183   Объявляет — const EVCamTargetViewportID TargetViewportID = OutputProvider.GetTargetViewport();
184   Вызывает ViewportOwnership.TryTakeOwnership(&OutputProvider, TargetViewportID)
186 Иначе
188   Вызывает ViewportOwnership.ReleaseOwnership(&OutputProvider)
```

<a id="sym-916058"></a>

## UE::VCamCore::FViewportManagerBase::DetermineOwnershipFor

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 192 · function

```
bool UE::VCamCore::FViewportManagerBase::DetermineOwnershipFor(const UVCamOutputProviderBase & OutputProvider,const FVCamViewportLocker & OwnerLockState) const
```

AST · строки 192–204

```
194 Объявляет — const TOptional<bool> OverrideOwnershipOptional = OverrideShouldHaveOwnership.IsBound() ? OverrideShouldHaveOwnership.Execute(OutputProvider) : TOptional<bool>{};
195 Если (OverrideOwnershipOptional)
197   Возвращает *OverrideOwnershipOptional
200 Объявляет — const EVCamTargetViewportID TargetViewportID = OutputProvider.GetTargetViewport();
201 Объявляет — const bool bShouldHaveOwnership = OutputProvider.IsOutputting() && (OutputProvider.NeedsForceLockToViewport() || OwnerLockState.ShouldLock(TargetViewportID));
203 Возвращает bShouldHaveOwnership
```

<a id="sym-916059"></a>

## UE::VCamCore::FViewportManagerBase::RemoveOwnership

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 206 · function

```
void UE::VCamCore::FViewportManagerBase::RemoveOwnership(const UVCamComponent & Component)
```

AST · строки 206–220

```
208 Объявляет — const auto CleanseOwnership = [&Component](const TWeakObjectPtr<const UVCamOutputProviderBase>& WeakOutputProvider) { const UVCamOutputProviderBase* OutputProvider = WeakOutputProvider.Get(); // IsIn handles edge cases more gracefully (e.g. this finds objects that are not in the OutputProviders array) return !OutputProvider || OutputProvider->IsIn(&Component); };
214 Вызывает ViewportOwnership.RemovePotentialOwnerIf(EVCamTargetViewportID::Viewport1, CleanseOwnership)
215 Вызывает ViewportOwnership.RemovePotentialOwnerIf(EVCamTargetViewportID::Viewport2, CleanseOwnership)
216 Вызывает ViewportOwnership.RemovePotentialOwnerIf(EVCamTargetViewportID::Viewport3, CleanseOwnership)
217 Вызывает ViewportOwnership.RemovePotentialOwnerIf(EVCamTargetViewportID::Viewport4, CleanseOwnership)
219 Вызывает RequestLockRefresh()
```

<a id="sym-916060"></a>

## UE::VCamCore::FViewportManagerBase::RemoveOwnership::__anonac84058c0502

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 209 · function

```
UE::VCamCore::FViewportManagerBase::RemoveOwnership::__anonac84058c0502(const TWeakObjectPtr<const UVCamOutputProviderBase>& WeakOutputProvider)
```

Лямбда AST · строки 209–213

```
208 Захват лямбды — [&Component]
210 Объявляет — const UVCamOutputProviderBase* OutputProvider = WeakOutputProvider.Get();
212 Возвращает !OutputProvider || OutputProvider->IsIn(&Component)
```

<a id="sym-916061"></a>

## UE::VCamCore::FViewportManagerBase::HasViewportOwnership

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.cpp, строка 222 · function

```
bool UE::VCamCore::FViewportManagerBase::HasViewportOwnership(const UVCamOutputProviderBase & OutputProvider) const
```

AST · строки 222–225

```
224 Возвращает ViewportOwnership.IsOwnedBy(OutputProvider.GetTargetViewport(), &OutputProvider)
```

<a id="sym-916062"></a>

## UE::VCamCore::FViewportManagerBase::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 36 · prototype

```
UE::VCamCore::FViewportManagerBase::DECLARE_DELEGATE_RetVal_OneParam(TOptional<bool>,FOverrideShouldHaveOwnership,const UVCamOutputProviderBase &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (TOptional<bool>,FOverrideShouldHaveOwnership,const UVCamOutputProviderBase &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-916063"></a>

## UE::VCamCore::FViewportManagerBase::FViewportManagerBase

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 43 · prototype

```
UE::VCamCore::FViewportManagerBase::FViewportManagerBase(IViewportLocker & ViewportLocker UE_LIFETIMEBOUND,IViewportResolutionChanger & ResolutionChanger UE_LIFETIMEBOUND,FOverrideShouldHaveOwnership OverrideShouldHaveOwnership={} )
```

Комментарий исходника

```
@param ViewportLocker Implementation for locking viewports. Outlives the constructed object. 
@param ResolutionChanger Implementation for changing viewport resolution. Outlives the constructed object. 
@param OverrideShouldHaveOwnership Optional callback for overriding whether an object should have ownership. Useful for unit tests.
```

<a id="sym-916064"></a>

## UE::VCamCore::FViewportManagerBase::~FViewportManagerBase

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 48 · prototype

```
UE::VCamCore::FViewportManagerBase::~FViewportManagerBase()
```

[Разбор связанной реализации](symbols-0917.md#sym-916047)

<a id="sym-916065"></a>

## UE::VCamCore::FViewportManagerBase::RegisterVCamComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 54 · prototype

```
void UE::VCamCore::FViewportManagerBase::RegisterVCamComponent(UVCamComponent & Component)
```

[Разбор связанной реализации](symbols-0917.md#sym-916048)

Комментарий исходника

```
Registers Component, so it is now considered for locking the viewport.
A viewport will only be locked if one of its output providers has acquired ownership.
```

<a id="sym-916066"></a>

## UE::VCamCore::FViewportManagerBase::UnregisterVCamComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 56 · prototype

```
void UE::VCamCore::FViewportManagerBase::UnregisterVCamComponent(UVCamComponent & Component)
```

[Разбор связанной реализации](symbols-0917.md#sym-916049)

Комментарий исходника

```
Component will no longer be considered for viewport locking anymore.
```

<a id="sym-916067"></a>

## UE::VCamCore::FViewportManagerBase::RequestLockRefresh

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 59 · function

```
void UE::VCamCore::FViewportManagerBase::RequestLockRefresh()
```

Выполняет присваивание bHasRequestedLockRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–59

```
59 Записывает в bHasRequestedLockRefresh значение true
```

<a id="sym-916068"></a>

## UE::VCamCore::FViewportManagerBase::RequestResolutionRefresh

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 61 · function

```
void UE::VCamCore::FViewportManagerBase::RequestResolutionRefresh()
```

Выполняет присваивание bHasRequestedResolutionRefresh из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в bHasRequestedResolutionRefresh значение true
```

<a id="sym-916069"></a>

## UE::VCamCore::FViewportManagerBase::OnEndOfFrame

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 98 · prototype

```
void UE::VCamCore::FViewportManagerBase::OnEndOfFrame()
```

[Разбор связанной реализации](symbols-0917.md#sym-916050)

Комментарий исходника

```
Processes changes made to registered VCams for the purpose updating ownership and then proceeds updating the viewports.
```

<a id="sym-916070"></a>

## UE::VCamCore::FViewportManagerBase::CleanseRegisteredVCams

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 101 · prototype

```
TInlineComponentArray<TWeakObjectPtr<UVCamComponent>> UE::VCamCore::FViewportManagerBase::CleanseRegisteredVCams()
```

[Разбор связанной реализации](symbols-0917.md#sym-916051)

Комментарий исходника

```
Removes dead registered VCams
```

<a id="sym-916071"></a>

## UE::VCamCore::FViewportManagerBase::UpdatePilotState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 103 · prototype

```
void UE::VCamCore::FViewportManagerBase::UpdatePilotState(bool bAllowRefresh=true)
```

[Разбор связанной реализации](symbols-0917.md#sym-916052)

Комментарий исходника

```
Updates ViewportShouldPilotStates and sets bHasRequestedLockRefresh if it has changed.
```

<a id="sym-916072"></a>

## UE::VCamCore::FViewportManagerBase::UpdatePilotStateNoRefresh

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 104 · function

```
void UE::VCamCore::FViewportManagerBase::UpdatePilotStateNoRefresh()
```

Передаёт управление UpdatePilotState с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 104–104

```
104 Вызывает UpdatePilotState(false)
```

<a id="sym-916073"></a>

## UE::VCamCore::FViewportManagerBase::UpdateAllOwnership

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 107 · prototype

```
void UE::VCamCore::FViewportManagerBase::UpdateAllOwnership(const TInlineComponentArray<TWeakObjectPtr<UVCamComponent>> & RemovedThisTick)
```

[Разбор связанной реализации](symbols-0917.md#sym-916054)

Комментарий исходника

```
Process changes that have occured in this frame and updates ViewportOwnership. Returns whether any changes have been made.
```

<a id="sym-916074"></a>

## UE::VCamCore::FViewportManagerBase::UpdateOwnershipFor

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 109 · prototype

```
void UE::VCamCore::FViewportManagerBase::UpdateOwnershipFor(const FVCamViewportLocker & OwnerLockState,const UVCamOutputProviderBase & OutputProvider)
```

[Разбор связанной реализации](symbols-0917.md#sym-916057)

Комментарий исходника

```
Updates ownership for a single OutputProvider.
```

<a id="sym-916075"></a>

## UE::VCamCore::FViewportManagerBase::DetermineOwnershipFor

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 110 · prototype

```
bool UE::VCamCore::FViewportManagerBase::DetermineOwnershipFor(const UVCamOutputProviderBase & OutputProvider,const FVCamViewportLocker & OwnerLockState) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916058)

<a id="sym-916076"></a>

## UE::VCamCore::FViewportManagerBase::RemoveOwnership

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 113 · prototype

```
void UE::VCamCore::FViewportManagerBase::RemoveOwnership(const UVCamComponent & Component)
```

[Разбор связанной реализации](symbols-0917.md#sym-916059)

Комментарий исходника

```
Removes the VCam's output providers from the ownership model.
```

<a id="sym-916077"></a>

## UE::VCamCore::FViewportManagerBase::HasViewportOwnership

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 116 · prototype

```
bool UE::VCamCore::FViewportManagerBase::HasViewportOwnership(const UVCamOutputProviderBase & OutputProvider) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916061)

Комментарий исходника

```
Callback passed to LockManager and ResolutionManager for deciding whether a given output provider has ownership over a viewport.
```

<a id="sym-916078"></a>

## UE::VCamCore::FViewportManager::FViewportManager

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 127 · function

```
UE::VCamCore::FViewportManager::FViewportManager()
```

AST · строки 127–127

```
127 Инициализирует — : Implementation(ViewportSystemSwitcher, ViewportSystemSwitcher)
127 Пустое тело функции.
```

<a id="sym-916079"></a>

## UE::VCamCore::FViewportManager::RegisterVCamComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 133 · function

```
void UE::VCamCore::FViewportManager::RegisterVCamComponent(UVCamComponent & Component)
```

Передаёт управление Implementation.RegisterVCamComponent с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 133–133

```
133 Вызывает Implementation.RegisterVCamComponent(Component)
```

<a id="sym-916080"></a>

## UE::VCamCore::FViewportManager::UnregisterVCamComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 135 · function

```
void UE::VCamCore::FViewportManager::UnregisterVCamComponent(UVCamComponent & Component)
```

Передаёт управление Implementation.UnregisterVCamComponent с аргументами Component. Сам вызов записан как отдельная инструкция.

AST · строки 135–135

```
135 Вызывает Implementation.UnregisterVCamComponent(Component)
```

<a id="sym-916081"></a>

## UE::VCamCore::FViewportManager::RequestLockRefresh

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 138 · function

```
void UE::VCamCore::FViewportManager::RequestLockRefresh()
```

Передаёт управление Implementation.RequestLockRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 138–138

```
138 Вызывает Implementation.RequestLockRefresh()
```

<a id="sym-916082"></a>

## UE::VCamCore::FViewportManager::RequestResolutionRefresh

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 140 · function

```
void UE::VCamCore::FViewportManager::RequestResolutionRefresh()
```

Передаёт управление Implementation.RequestResolutionRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 140–140

```
140 Вызывает Implementation.RequestResolutionRefresh()
```

<a id="sym-916083"></a>

## UE::VCamCore::FViewportManager::GetSceneViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 143 · function

```
TSharedPtr<FSceneViewport> UE::VCamCore::FViewportManager::GetSceneViewport(EVCamTargetViewportID ViewportID) const
```

Возвращает результат ViewportSystemSwitcher.GetSceneViewport с аргументами ViewportID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–143

```
143 Возвращает ViewportSystemSwitcher.GetSceneViewport(ViewportID)
```

<a id="sym-916084"></a>

## UE::VCamCore::FViewportManager::GetInputWindow

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 145 · function

```
TWeakPtr<SWindow> UE::VCamCore::FViewportManager::GetInputWindow(EVCamTargetViewportID ViewportID) const
```

Возвращает результат ViewportSystemSwitcher.GetInputWindow с аргументами ViewportID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 145–145

```
145 Возвращает ViewportSystemSwitcher.GetInputWindow(ViewportID)
```

<a id="sym-916085"></a>

## UE::VCamCore::FViewportManager::GetEditorViewportClient

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportManager.h, строка 157 · function

```
FLevelEditorViewportClient * UE::VCamCore::FViewportManager::GetEditorViewportClient(EVCamTargetViewportID ViewportID) const
```

Возвращает результат ViewportSystemSwitcher.GetEditorViewportClient с аргументами ViewportID. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 157–157

```
157 Возвращает ViewportSystemSwitcher.GetEditorViewportClient(ViewportID)
```

<a id="sym-916086"></a>

## UE::VCamCore::FViewportResolutionManager::FViewportResolutionManager

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportResolutionManager.cpp, строка 12 · function

```
UE::VCamCore::FViewportResolutionManager::FViewportResolutionManager(IViewportResolutionChanger & ResolutionChanger,FHasViewportOwnership HasViewportOwnershipDelegate)
```

AST · строки 12–15

```
13 Инициализирует — : ResolutionChanger(ResolutionChanger) , HasViewportOwnershipDelegate(MoveTemp(HasViewportOwnershipDelegate))
15 Пустое тело функции.
```

<a id="sym-916087"></a>

## UE::VCamCore::FViewportResolutionManager::UpdateViewportLockState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportResolutionManager.cpp, строка 17 · function

```
void UE::VCamCore::FViewportResolutionManager::UpdateViewportLockState(TConstArrayView<TWeakObjectPtr<UVCamComponent>> RegisteredVCams)
```

AST · строки 17–23

```
19 Вызывает UpdateViewport(RegisteredVCams, EVCamTargetViewportID::Viewport1)
20 Вызывает UpdateViewport(RegisteredVCams, EVCamTargetViewportID::Viewport2)
21 Вызывает UpdateViewport(RegisteredVCams, EVCamTargetViewportID::Viewport3)
22 Вызывает UpdateViewport(RegisteredVCams, EVCamTargetViewportID::Viewport4)
```

<a id="sym-916088"></a>

## UE::VCamCore::FViewportResolutionManager::GetViewportData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportResolutionManager.cpp, строка 25 · function

```
FViewportResolutionManager::FViewportData & UE::VCamCore::FViewportResolutionManager::GetViewportData(EVCamTargetViewportID ViewportID)
```

Границы Ctags · строки 25–29

```
27 Операция — static_assert(static_cast<int32>(EVCamTargetViewportID::Viewport1) == 0, "Update this location");
28 Возвращает ViewportData[static_cast<int32>(ViewportID)]
```

<a id="sym-916089"></a>

## UE::VCamCore::FViewportResolutionManager::UpdateViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportResolutionManager.cpp, строка 31 · function

```
void UE::VCamCore::FViewportResolutionManager::UpdateViewport(TConstArrayView<TWeakObjectPtr<UVCamComponent>> RegisteredVCams,EVCamTargetViewportID ViewportID)
```

AST · строки 31–63

```
33 Перебор — for (const TWeakObjectPtr<UVCamComponent>& WeakVCamComponent : RegisteredVCams)
35   Объявляет — UVCamComponent* VCamComponent = WeakVCamComponent.Get();
36   Если (!VCamComponent)
38     Переходит к следующей итерации — continue;
41   Перебор — for (UVCamOutputProviderBase* OutputProvider : VCamComponent->GetOutputProviders())
43     Если (OutputProvider && OutputProvider->GetTargetViewport() == ViewportID && HasViewportOwnershipDelegate.Execute(*OutputProvider))
47       Вызывает UpdateResolutionFor(*OutputProvider)
48       Завершает вызов без значения
53 Объявляет — FViewportData& Data = GetViewportData(ViewportID);
54 Объявляет — const TWeakObjectPtr<const UVCamOutputProviderBase>& WeakOutput = GetViewportData(ViewportID).CurrentOutputProvider;
55 Объявляет — const UVCamOutputProviderBase* CurrentResolutionSource = GetViewportData(ViewportID).CurrentOutputProvider.Get();
56 Объявляет — const bool bHasBecomeInvalidated = CurrentResolutionSource && (!HasViewportOwnershipDelegate.Execute(*CurrentResolutionSource) || CurrentResolutionSource->GetTargetViewport() != ViewportID);
57 Если (bHasBecomeInvalidated || WeakOutput.IsStale())
59   Вызывает ResolutionChanger.RestoreOverrideResolutionForViewport(ViewportID)
60   Записывает в Data.CurrentOutputProvider значение nullptr
61   Вызывает Data.OverrideResolution.Reset()
```

<a id="sym-916090"></a>

## UE::VCamCore::FViewportResolutionManager::UpdateResolutionFor

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportResolutionManager.cpp, строка 65 · function

```
void UE::VCamCore::FViewportResolutionManager::UpdateResolutionFor(const UVCamOutputProviderBase & OutputProvider)
```

AST · строки 65–85

```
67 Объявляет — const EVCamTargetViewportID TargetViewportID = OutputProvider.GetTargetViewport();
68 Объявляет — const bool bWantsOverride = OutputProvider.bUseOverrideResolution;
69 Объявляет — const FIntPoint& TargetResolution = OutputProvider.OverrideResolution;
71 Объявляет — FViewportData& Data = GetViewportData(TargetViewportID);
72 Объявляет — const bool bHasChangedOutputProviders = Data.CurrentOutputProvider != &OutputProvider;
73 Если (!bWantsOverride && (Data.HasOverriddenResolution() || bHasChangedOutputProviders))
75   Вызывает ResolutionChanger.RestoreOverrideResolutionForViewport(TargetViewportID)
76   Записывает в Data.CurrentOutputProvider значение nullptr
77   Вызывает Data.OverrideResolution.Reset()
79 Иначе
79   Если (bWantsOverride && (!Data.HasOverriddenResolution() || bHasChangedOutputProviders || *Data.OverrideResolution != TargetResolution))
81     Вызывает ResolutionChanger.ApplyOverrideResolutionForViewport(TargetViewportID, TargetResolution.X, TargetResolution.Y)
82     Записывает в Data.CurrentOutputProvider значение &OutputProvider
83     Записывает в Data.OverrideResolution значение TargetResolution
```

<a id="sym-916091"></a>

## UE::VCamCore::FViewportResolutionManager::DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportResolutionManager.h, строка 27 · prototype

```
UE::VCamCore::FViewportResolutionManager::DECLARE_DELEGATE_RetVal_OneParam(bool,FHasViewportOwnership,const UVCamOutputProviderBase &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FHasViewportOwnership,const UVCamOutputProviderBase &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-916092"></a>

## UE::VCamCore::FViewportResolutionManager::FViewportResolutionManager

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportResolutionManager.h, строка 28 · prototype

```
UE::VCamCore::FViewportResolutionManager::FViewportResolutionManager(IViewportResolutionChanger & ResolutionChanger UE_LIFETIMEBOUND,FHasViewportOwnership HasViewportOwnershipDelegate)
```

Реализация для этой записи пока не установлена.

<a id="sym-916093"></a>

## UE::VCamCore::FViewportResolutionManager::UpdateViewportLockState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportResolutionManager.h, строка 34 · prototype

```
void UE::VCamCore::FViewportResolutionManager::UpdateViewportLockState(TConstArrayView<TWeakObjectPtr<UVCamComponent>> RegisteredVCams)
```

[Разбор связанной реализации](symbols-0917.md#sym-916087)

Комментарий исходника

```
Checks which of the output providers in the given VCam array should lock the viewport.
```

<a id="sym-916094"></a>

## UE::VCamCore::FViewportResolutionManager::FViewportData::HasOverriddenResolution

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportResolutionManager.h, строка 50 · function

```
bool UE::VCamCore::FViewportResolutionManager::FViewportData::HasOverriddenResolution() const
```

Возвращает результат OverrideResolution.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает OverrideResolution.IsSet()
```

<a id="sym-916095"></a>

## UE::VCamCore::FViewportResolutionManager::GetViewportData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportResolutionManager.h, строка 53 · prototype

```
FViewportData & UE::VCamCore::FViewportResolutionManager::GetViewportData(EVCamTargetViewportID ViewportID)
```

[Разбор связанной реализации](symbols-0917.md#sym-916088)

<a id="sym-916096"></a>

## UE::VCamCore::FViewportResolutionManager::UpdateViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportResolutionManager.h, строка 55 · prototype

```
void UE::VCamCore::FViewportResolutionManager::UpdateViewport(TConstArrayView<TWeakObjectPtr<UVCamComponent>> RegisteredVCams,EVCamTargetViewportID ViewportID)
```

[Разбор связанной реализации](symbols-0917.md#sym-916089)

<a id="sym-916097"></a>

## UE::VCamCore::FViewportResolutionManager::UpdateResolutionFor

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/Viewport/ViewportResolutionManager.h, строка 56 · prototype

```
void UE::VCamCore::FViewportResolutionManager::UpdateResolutionFor(const UVCamOutputProviderBase & OutputProvider)
```

[Разбор связанной реализации](symbols-0917.md#sym-916090)

<a id="sym-916098"></a>

## FChildWidgetReference::ResolveWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetReference.cpp, строка 10 · function

```
UWidget * FChildWidgetReference::ResolveWidget(UUserWidget & OwnerWidget) const
```

AST · строки 10–34

```
12 Объявляет — UWidget* ResolvedTemplate = Template.LoadSynchronous();
13 Если (!ResolvedTemplate)
15   Возвращает nullptr
18 Объявляет — UWidgetTree* WidgetTree = OwnerWidget.WidgetTree;
19 Ветка препроцессора — #if WITH_EDITOR
20   Если (!WidgetTree && OwnerWidget.HasAnyFlags(RF_ClassDefaultObject))
22     Записывает в WidgetTree значение UE::VCamCore::GetWidgetTreeThroughBlueprintAsset(OwnerWidget)
26 Объявляет — const bool bCanFindWidget = WidgetTree != nullptr;
26 Операция — ;
27 Вызывает UE_CLOGF(!bCanFindWidget, LogVCamCore, Warning, "Failed to get tree for widget %ls", *OwnerWidget.GetPathName())
28 Вызывает ensureMsgf(ResolvedTemplate->GetTypedOuter<UWidgetTree>() && ResolvedTemplate->GetTypedOuter<UWidgetTree>()->HasAnyFlags(RF_DefaultSubObject), TEXT("Template does not point to any template widget!"))
30 Объявляет — const FName WidgetName = ResolvedTemplate->GetFName();
31 Возвращает bCanFindWidget ? WidgetTree->FindWidget<UWidget>(WidgetName) : nullptr
```

<a id="sym-916099"></a>

## UE::VCamCore::WidgetSnapshotUtils::FWidgetSnapshotSettings::IsClassAllowed

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.cpp, строка 17 · function

```
bool UE::VCamCore::WidgetSnapshotUtils::FWidgetSnapshotSettings::IsClassAllowed(TSubclassOf<UWidget> Widget) const
```

AST · строки 17–27

```
19 Цикл — for (UClass* Current = Widget; Current && Current != UWidget::StaticClass(); Current = Current->GetSuperClass())
21   Если (AllowedWidgetClasses.Contains(Current))
23     Возвращает true
26 Возвращает false
```

<a id="sym-916100"></a>

## UE::VCamCore::WidgetSnapshotUtils::TakeTreeHierarchySnapshot

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.cpp, строка 29 · function

```
FWidgetTreeSnapshot UE::VCamCore::WidgetSnapshotUtils::TakeTreeHierarchySnapshot(UUserWidget & Widget,const FWidgetSnapshotSettings & SnapshotSettings)
```

AST · строки 29–53

```
31 Если (!Widget.WidgetTree)
33   Возвращает {}
36 Объявляет — FWidgetTreeSnapshot Result;
37 Вызывает UE::VCamCore::ForEachWidgetToConsiderForVCam(Widget, [&Result, &SnapshotSettings](UWidget* Widget) { if (Widget && SnapshotSettings.IsClassAllowed(Widget->GetClass())) { Result.WidgetSnapshots.Add(Widget->GetFName(), TakeWidgetSnapshot(*Widget, SnapshotSettings.AllowedProperties)); } })
46 Объявляет — const FName RootWidgetName = Widget.GetFName();
47 Если (Result.WidgetSnapshots.Contains(RootWidgetName))
49   Записывает в Result.RootWidget значение RootWidgetName
52 Возвращает Result
```

<a id="sym-916101"></a>

## UE::VCamCore::WidgetSnapshotUtils::TakeTreeHierarchySnapshot::__anon4ec068c70102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.cpp, строка 38 · function

```
UE::VCamCore::WidgetSnapshotUtils::TakeTreeHierarchySnapshot::__anon4ec068c70102(UWidget* Widget)
```

Лямбда AST · строки 38–43

```
37 Захват лямбды — [&Result, &SnapshotSettings]
39 Если (Widget && SnapshotSettings.IsClassAllowed(Widget->GetClass()))
41   Вызывает Result.WidgetSnapshots.Add(Widget->GetFName(), TakeWidgetSnapshot(*Widget, SnapshotSettings.AllowedProperties))
```

<a id="sym-916102"></a>

## UE::VCamCore::WidgetSnapshotUtils::ApplyTreeHierarchySnapshot

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.cpp, строка 55 · function

```
bool UE::VCamCore::WidgetSnapshotUtils::ApplyTreeHierarchySnapshot(const FWidgetTreeSnapshot & Snapshot,UUserWidget & Widget)
```

AST · строки 55–86

```
57 Если (!Widget.WidgetTree)
59   Возвращает false
62 Вызывает UE::VCamCore::ForEachWidgetToConsiderForVCam(Widget,[&Snapshot](UWidget* Widget) { if (const FWidgetSnapshot* WidgetSnapshot = Snapshot.WidgetSnapshots.Find(Widget->GetFName())) { ApplyWidgetSnapshot(*WidgetSnapshot, *Widget); } })
71 Объявляет — const FName RootWidgetName = Widget.GetFName();
72 Если (!Snapshot.WidgetSnapshots.Contains(RootWidgetName))
74   Объявляет — const FWidgetSnapshot* RootWidgetSnapshot = Snapshot.WidgetSnapshots.Find(Snapshot.RootWidget);
75   Если (RootWidgetSnapshot && RootWidgetSnapshot->WidgetClass == Widget.GetClass())
77     Вызывает ApplyWidgetSnapshot(*RootWidgetSnapshot, Widget)
79   Иначе
81     Вызывает UE_LOGF(LogVCamCore, Warning, "Failed to apply snapshot to root widget")
85 Возвращает true
```

<a id="sym-916103"></a>

## UE::VCamCore::WidgetSnapshotUtils::ApplyTreeHierarchySnapshot::__anon4ec068c70202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.cpp, строка 63 · function

```
UE::VCamCore::WidgetSnapshotUtils::ApplyTreeHierarchySnapshot::__anon4ec068c70202(UWidget* Widget)
```

Лямбда AST · строки 63–68

```
62 Захват лямбды — [&Snapshot]
64 Если (const FWidgetSnapshot* WidgetSnapshot = Snapshot.WidgetSnapshots.Find(Widget->GetFName()))
66   Вызывает ApplyWidgetSnapshot(*WidgetSnapshot, *Widget)
```

<a id="sym-916104"></a>

## UE::VCamCore::WidgetSnapshotUtils::RetakeSnapshotForWidgetInHierarchy

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.cpp, строка 88 · function

```
void UE::VCamCore::WidgetSnapshotUtils::RetakeSnapshotForWidgetInHierarchy(FWidgetTreeSnapshot & WidgetTreeSnapshot,UWidget & Widget,const FWidgetSnapshotSettings & SnapshotSettings)
```

AST · строки 88–104

```
90 Если (FWidgetSnapshot* Snapshot = WidgetTreeSnapshot.WidgetSnapshots.Find(Widget.GetFName()))
92   Записывает в *Snapshot значение TakeWidgetSnapshot(Widget, SnapshotSettings.AllowedProperties)
93   Завершает вызов без значения
96 Объявляет — FWidgetSnapshot* RootSnapshot = WidgetTreeSnapshot.WidgetSnapshots.Find(WidgetTreeSnapshot.RootWidget);
97 Если (RootSnapshot && RootSnapshot->WidgetClass == Widget.GetClass())
99   Записывает в *RootSnapshot значение TakeWidgetSnapshot(Widget, SnapshotSettings.AllowedProperties)
100   Завершает вызов без значения
103 Вызывает UE_LOGF(LogVCamCore, Warning, "Failed to retake snapshot of widget %ls", *Widget.GetPathName())
```

<a id="sym-916105"></a>

## UE::VCamCore::WidgetSnapshotUtils::FTakeWidgetSnapshotArchive::CheckIsDangerousProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.cpp, строка 110 · function

```
bool UE::VCamCore::WidgetSnapshotUtils::FTakeWidgetSnapshotArchive::CheckIsDangerousProperty(const FProperty * InProperty,bool bLogWarnings)
```

AST · строки 110–127

```
113 Если (InProperty->HasAnyPropertyFlags(CPF_BlueprintAssignable))
115   Возвращает true
120 Если (InProperty->HasAnyPropertyFlags(CPF_InstancedReference | CPF_ContainsInstancedReference | CPF_PersistentInstance))
122   Вызывает UE_CLOGF(bLogWarnings, LogVCamCore, Warning, "Property %ls was skipped because it could possibly bloat the snapshot!", *InProperty->GetName())
123   Возвращает true
126 Возвращает false
```

<a id="sym-916106"></a>

## UE::VCamCore::WidgetSnapshotUtils::FTakeWidgetSnapshotArchive::FTakeWidgetSnapshotArchive

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.cpp, строка 130 · function

```
UE::VCamCore::WidgetSnapshotUtils::FTakeWidgetSnapshotArchive::FTakeWidgetSnapshotArchive(const TSet<const FProperty * > & AllowedProperties,TArray<uint8> & InBytes)
```

AST · строки 130–136

```
131 Инициализирует — : FObjectWriter(InBytes) , AllowedProperties(AllowedProperties)
134 Вызывает SetIsPersistent(true)
135 Вызывает SetIsSaving(true)
```

<a id="sym-916107"></a>

## UE::VCamCore::WidgetSnapshotUtils::FTakeWidgetSnapshotArchive::ShouldSkipProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.cpp, строка 138 · function

```
bool UE::VCamCore::WidgetSnapshotUtils::FTakeWidgetSnapshotArchive::ShouldSkipProperty(const FProperty * InProperty) const
```

AST · строки 138–168

```
140 Если (AllowedProperties.Contains(InProperty))
143   Возвращает CheckIsDangerousProperty(InProperty, true)
146 Если (CheckIsDangerousProperty(InProperty, false))
148   Возвращает true
151 Объявляет — const FArchiveSerializedPropertyChain* PropertyChain = GetSerializedPropertyChain();
152 Если (!PropertyChain)
154   Возвращает true
157 Цикл — for (int32 i = 0; PropertyChain->GetNumProperties(); ++i)
160   Если (AllowedProperties.Contains(PropertyChain->GetPropertyFromRoot(i)))
163     Возвращает false
167 Возвращает true
```

<a id="sym-916108"></a>

## UE::VCamCore::WidgetSnapshotUtils::TakeWidgetSnapshot

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.cpp, строка 171 · function

```
FWidgetSnapshot UE::VCamCore::WidgetSnapshotUtils::TakeWidgetSnapshot(UWidget & Widget,const TSet<const FProperty * > & AllowedProperties)
```

AST · строки 171–180

```
173 Объявляет — FWidgetSnapshot Result;
174 Записывает в Result.WidgetClass значение Widget.GetClass()
175 Объявляет — FTakeWidgetSnapshotArchive Archive(AllowedProperties, Result.SavedBinaryData);
176 Объявляет — FObjectAndNameAsStringProxyArchive Proxy(Archive, false);
178 Вызывает Widget.Serialize(Proxy)
179 Возвращает Result
```

<a id="sym-916109"></a>

## UE::VCamCore::WidgetSnapshotUtils::ApplyWidgetSnapshot

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.cpp, строка 182 · function

```
void UE::VCamCore::WidgetSnapshotUtils::ApplyWidgetSnapshot(const FWidgetSnapshot & Snapshot,UWidget & Widget)
```

AST · строки 182–188

```
184 Объявляет — FMemoryReader Reader(Snapshot.SavedBinaryData, true);
185 Объявляет — FObjectAndNameAsStringProxyArchive Proxy(Reader, false);
187 Вызывает Widget.Serialize(Proxy)
```

<a id="sym-916110"></a>

## UE::VCamCore::WidgetSnapshotUtils::FWidgetSnapshotSettings::IsClassAllowed

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.h, строка 18 · prototype

```
bool UE::VCamCore::WidgetSnapshotUtils::FWidgetSnapshotSettings::IsClassAllowed(TSubclassOf<UWidget> Widget) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916099)

<a id="sym-916111"></a>

## UE::VCamCore::WidgetSnapshotUtils::TakeTreeHierarchySnapshot

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.h, строка 22 · prototype

```
FWidgetTreeSnapshot UE::VCamCore::WidgetSnapshotUtils::TakeTreeHierarchySnapshot(UUserWidget & Widget,const FWidgetSnapshotSettings & SnapshotSettings=VCamCore::FVCamCoreModule::Get ().GetSnapshotSettings ())
```

[Разбор связанной реализации](symbols-0917.md#sym-916100)

Комментарий исходника

```
Saves the state of the widget
```

<a id="sym-916112"></a>

## UE::VCamCore::WidgetSnapshotUtils::ApplyTreeHierarchySnapshot

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.h, строка 24 · prototype

```
bool UE::VCamCore::WidgetSnapshotUtils::ApplyTreeHierarchySnapshot(const FWidgetTreeSnapshot & Snapshot,UUserWidget & Widget)
```

[Разбор связанной реализации](symbols-0917.md#sym-916102)

Комментарий исходника

```
Applies the data saved in Snapshot to Widget
```

<a id="sym-916113"></a>

## UE::VCamCore::WidgetSnapshotUtils::RetakeSnapshotForWidgetInHierarchy

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.h, строка 27 · prototype

```
void UE::VCamCore::WidgetSnapshotUtils::RetakeSnapshotForWidgetInHierarchy(FWidgetTreeSnapshot & WidgetTreeSnapshot,UWidget & Widget,const FWidgetSnapshotSettings & SnapshotSettings=VCamCore::FVCamCoreModule::Get ().GetSnapshotSettings ())
```

[Разбор связанной реализации](symbols-0917.md#sym-916104)

Комментарий исходника

```
Updates the snapshot only for this widget in the hierarchy if a matching snapshot exists (otherwise does not add it).
```

<a id="sym-916114"></a>

## UE::VCamCore::WidgetSnapshotUtils::TakeWidgetSnapshot

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.h, строка 29 · prototype

```
FWidgetSnapshot UE::VCamCore::WidgetSnapshotUtils::TakeWidgetSnapshot(UWidget & Widget,const TSet<const FProperty * > & AllowedProperties)
```

[Разбор связанной реализации](symbols-0917.md#sym-916108)

<a id="sym-916115"></a>

## UE::VCamCore::WidgetSnapshotUtils::ApplyWidgetSnapshot

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetSnapshotUtils.h, строка 30 · prototype

```
void UE::VCamCore::WidgetSnapshotUtils::ApplyWidgetSnapshot(const FWidgetSnapshot & Snapshot,UWidget & Widget)
```

[Разбор связанной реализации](symbols-0917.md#sym-916109)

<a id="sym-916116"></a>

## UE::VCamCore::ForEachWidgetToConsiderForVCam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetTreeUtils.cpp, строка 15 · function

```
void UE::VCamCore::ForEachWidgetToConsiderForVCam(UUserWidget & Widget,TFunctionRef<void (UWidget * Widget)> Callback)
```

AST · строки 15–38

```
17 Если (!Widget.WidgetTree)
19   Завершает вызов без значения
22 Вызывает Callback(&Widget)
24 Объявляет — TQueue<UWidgetTree*> SearchQueue;
25 Вызывает SearchQueue.Enqueue(Widget.WidgetTree)
26 Объявляет — UWidgetTree* CurrentTree;
27 Цикл с условием — while (SearchQueue.Dequeue(CurrentTree))
29   Вызывает CurrentTree->ForEachWidget([&SearchQueue, Callback](UWidget* Widget) { Callback(Widget); if (UUserWidget* UserWidget = Cast<UUserWidget>(Widget); UserWidget && UserWidget->WidgetTree) { SearchQueue.Enqueue(UserWidget->WidgetTree); } })
```

<a id="sym-916117"></a>

## UE::VCamCore::ForEachWidgetToConsiderForVCam::__anonbc0ec6670102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetTreeUtils.cpp, строка 30 · function

```
UE::VCamCore::ForEachWidgetToConsiderForVCam::__anonbc0ec6670102(UWidget* Widget)
```

Лямбда AST · строки 30–36

```
29 Захват лямбды — [&SearchQueue, Callback]
31 Вызывает Callback(Widget)
32 Если (UUserWidget* UserWidget = Cast<UUserWidget>(Widget); UserWidget && UserWidget->WidgetTree)
34   Вызывает SearchQueue.Enqueue(UserWidget->WidgetTree)
```

<a id="sym-916118"></a>

## UE::VCamCore::GetWidgetTreeThroughBlueprintAsset

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/Util/WidgetTreeUtils.cpp, строка 41 · function

```
UWidgetTree * UE::VCamCore::GetWidgetTreeThroughBlueprintAsset(UUserWidget & Widget)
```

AST · строки 41–48

```
43 Объявляет — UObject* Blueprint = Widget.GetClass()->ClassGeneratedBy;
44 Объявляет — UBaseWidgetBlueprint* WidgetBlueprint = Cast<UBaseWidgetBlueprint>(Blueprint);
45 Возвращает WidgetBlueprint ? WidgetBlueprint->WidgetTree : nullptr
```

<a id="sym-916119"></a>

## AVCamBaseActor::AVCamBaseActor

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamBaseActor.cpp, строка 7 · function

```
AVCamBaseActor::AVCamBaseActor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 7–12

```
8 Инициализирует — : Super(ObjectInitializer)
10 Записывает в VCamComponent значение ObjectInitializer.CreateDefaultSubobject<UVCamComponent>(this, TEXT("VCam"))
11 Вызывает VCamComponent->SetupAttachment(GetCameraComponent())
```

<a id="sym-916120"></a>

## UVCamBlueprintAssetUserData::PostEditUndo

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamBlueprintAssetUserData.cpp, строка 8 · function

```
void UVCamBlueprintAssetUserData::PostEditUndo()
```

AST · строки 8–11

```
10 Вызывает GetOuterUVCamComponent()->OnAssetUserDataPostEditUndo()
```

<a id="sym-916121"></a>

## UVCamBlueprintAssetUserData::PostEditUndo

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamBlueprintAssetUserData.h, строка 25 · prototype

```
void UVCamBlueprintAssetUserData::PostEditUndo()
```

[Разбор связанной реализации](symbols-0917.md#sym-916120)

<a id="sym-916122"></a>

## DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 49 · prototype

```
DEFINE_LOG_CATEGORY(LogVCamComponent)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-916123"></a>

## UE::VCamCore::ReparentSubobjectToVCam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 54 · function

```
void UE::VCamCore::ReparentSubobjectToVCam(UVCamComponent * NewOuter,TObjectType * Subobject)
```

AST · строки 54–74

```
56 Если (!Subobject)
58   Завершает вызов без значения
61 Объявляет — TObjectType* ExistingOutputProvider = FindObject<TObjectType>(NewOuter, *Subobject->GetName());
62 Если (ExistingOutputProvider && ExistingOutputProvider != Subobject)
64   Объявляет — UClass* Class = ExistingOutputProvider->GetClass();
65   Объявляет — const FString BaseName = FString::Printf(TEXT("TRASH_%s_%s"), *Class->GetName(), *ExistingOutputProvider->GetName());
66   Объявляет — const FName NewTrashName = MakeUniqueObjectName(NewOuter, Class, *BaseName);
67   Вызывает ExistingOutputProvider->Rename(*NewTrashName.ToString())
70 Если (Subobject->GetOuter() != NewOuter)
72   Вызывает Subobject->Rename(nullptr, NewOuter)
```

<a id="sym-916124"></a>

## UE::VCamCore::ModifyAndMarkTransactional

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 76 · function

```
void UE::VCamCore::ModifyAndMarkTransactional(UObject * Subobject)
```

AST · строки 76–84

```
79 Если (!Subobject->HasAnyFlags(RF_Transactional))
81   Вызывает Subobject->SetFlags(RF_Transactional)
82   Вызывает Subobject->Modify()
```

<a id="sym-916125"></a>

## UE::VCamCore::IsBlueprintCreated

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 86 · function

```
bool UE::VCamCore::IsBlueprintCreated(UVCamComponent * Component)
```

AST · строки 86–90

```
88 Возвращает Component->CreationMethod == EComponentCreationMethod::SimpleConstructionScript || Component->CreationMethod == EComponentCreationMethod::UserConstructionScript
```

<a id="sym-916126"></a>

## UE::VCamCore::ExecuteNextTick

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 92 · function

```
void UE::VCamCore::ExecuteNextTick(UVCamComponent * Component,TFunction<void ()> Callback)
```

AST · строки 92–102

```
94 Вызывает Component->GetWorld()->GetTimerManager().SetTimerForNextTick( FTimerDelegate::CreateLambda([WeakThis = TWeakObjectPtr(Component), Callback = MoveTemp(Callback)] { if (LIKELY(WeakThis.IsValid())) { Callback(); } }))
```

<a id="sym-916127"></a>

## UE::VCamCore::ExecuteNextTick::__anon1b181f0f0102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 96 · function

```
UE::VCamCore::ExecuteNextTick::__anon1b181f0f0102
```

Лямбда AST · строки 96–101

```
95 Захват лямбды — [WeakThis = TWeakObjectPtr(Component), Callback = MoveTemp(Callback)]
97 Если (LIKELY(WeakThis.IsValid()))
99   Вызывает Callback()
```

<a id="sym-916128"></a>

## UVCamComponent::OnComponentCreated

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 105 · function

```
void UVCamComponent::OnComponentCreated()
```

AST с фрагментами · строки 105–149

```
107 Вызывает Super::OnComponentCreated()
110 Объявляет — const UVCamInputSettings* VCamInputSettings = GetDefault<UVCamInputSettings>();
111 Объявляет — const FVCamInputProfile* NewInputProfile = VCamInputSettings ? VCamInputSettings->InputProfiles.Find(VCamInputSettings->DefaultInputProfile) : nullptr;
112 Если (NewInputProfile)
114   Записывает в InputProfile значение *NewInputProfile
118 Объявляет — const bool bIsBlueprintCreatedComponent = UE::VCamCore::IsBlueprintCreated(this);
119 Если (!bIsBlueprintCreatedComponent || !GIsReconstructingBlueprintInstances)
121   Вызывает SetupVCamSystemsIfNeeded()
128   Ветка препроцессора — #if WITH_EDITOR
129     Если (GUndo)
131       Вызывает EnsureInitializedIfAllowed()
133     Фрагмент с неоднозначным синтаксисом — else
136   Вызывает UE::VCamCore::ExecuteNextTick(this, [this]{ EnsureInitializedIfAllowed(); })
140 Ветка препроцессора — #if WITH_EDITOR
141   Если (GUndo)
146     Вызывает AddAssetUserDataConditionally()
```

<a id="sym-916129"></a>

## UVCamComponent::OnComponentCreated::__anon1b181f0f0202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 136 · function

```
UVCamComponent::OnComponentCreated::__anon1b181f0f0202
```

Лямбда AST · строки 136–136

```
136 Захват лямбды — [this]
136 Вызывает EnsureInitializedIfAllowed()
```

<a id="sym-916130"></a>

## UVCamComponent::OnComponentDestroyed

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 151 · function

```
void UVCamComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

AST · строки 151–171

```
153 Вызывает CleanupRegisteredDelegates()
157 Объявляет — const bool bIsBlueprintCreatedComponent = UE::VCamCore::IsBlueprintCreated(this);
158 Если (bIsBlueprintCreatedComponent && GIsReconstructingBlueprintInstances)
161   Вызывает OutputProviders.Empty()
162   Вызывает ModifierStack.Empty()
164 Иначе
167   Вызывает Deinitialize()
170 Вызывает Super::OnComponentDestroyed(bDestroyingHierarchy)
```

<a id="sym-916131"></a>

## UVCamComponent::OnRegister

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 173 · function

```
void UVCamComponent::OnRegister()
```

AST · строки 173–177

```
175 Вызывает Super::OnRegister()
176 Вызывает SetupVCamSystemsIfNeeded()
```

<a id="sym-916132"></a>

## UVCamComponent::BeginDestroy

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 179 · function

```
void UVCamComponent::BeginDestroy()
```

AST · строки 179–184

```
181 Вызывает CleanupRegisteredDelegates()
182 Вызывает Deinitialize()
183 Вызывает Super::BeginDestroy()
```

<a id="sym-916133"></a>

## UVCamComponent::EndPlay

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 186 · function

```
void UVCamComponent::EndPlay(EEndPlayReason::Type Reason)
```

AST · строки 186–191

```
188 Вызывает CleanupRegisteredDelegates()
189 Вызывает Deinitialize()
190 Вызывает Super::EndPlay(Reason)
```

<a id="sym-916134"></a>

## UVCamComponent::GetComponentInstanceData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 193 · function

```
TStructOnScope<FActorComponentInstanceData> UVCamComponent::GetComponentInstanceData() const
```

AST · строки 193–196

```
195 Возвращает MakeStructOnScope<FActorComponentInstanceData, FVCamComponentInstanceData>(this)
```

<a id="sym-916135"></a>

## UVCamComponent::ApplyComponentInstanceData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 198 · function

```
void UVCamComponent::ApplyComponentInstanceData(FVCamComponentInstanceData & ComponentInstanceData,ECacheApplyPhase CacheApplyPhase)
```

AST с фрагментами · строки 198–251

```
200 Если (CacheApplyPhase != ECacheApplyPhase::PostUserConstructionScript)
202   Завершает вызов без значения
207 Перебор — for (UVCamOutputProviderBase* StoredOutputProvider : ComponentInstanceData.StolenOutputProviders)
209   Вызывает UE::VCamCore::ReparentSubobjectToVCam(this, StoredOutputProvider)
211 Перебор — for (const FModifierStackEntry& Entry : ComponentInstanceData.StolenModifiers)
213   Вызывает UE::VCamCore::ReparentSubobjectToVCam(this, Entry.GeneratedModifier.Get())
216 Записывает в OutputProviders значение ComponentInstanceData.StolenOutputProviders
217 Записывает в ModifierStack значение ComponentInstanceData.StolenModifiers
218 Записывает в LiveLinkSubject значение ComponentInstanceData.LiveLinkSubject
220 Записывает в bIsInitialized значение ComponentInstanceData.bWasInitialized
221 Записывает в bHasInitedModifiers значение ComponentInstanceData.bWereModifiersInitialized
222 Записывает в bHasInitedOutputProviders значение ComponentInstanceData.bWereOutputProvidersInitialized
225 Если (UE::VCamCore::CanInitVCamInstance(this))
227   Завершает вызов без значения
234 Вызывает ReinitializeInput(ComponentInstanceData.AppliedInputContexts)
241 Ветка препроцессора — #if WITH_EDITOR
242   Если (GUndo)
244     Вызывает EnsureInitializedIfAllowed()
246   Фрагмент с неоднозначным синтаксисом — else
249 Вызывает UE::VCamCore::ExecuteNextTick(this, [this]{ RefreshInitializationState(); })
```

<a id="sym-916136"></a>

## UVCamComponent::ApplyComponentInstanceData::__anon1b181f0f0302

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 249 · function

```
UVCamComponent::ApplyComponentInstanceData::__anon1b181f0f0302
```

Лямбда AST · строки 249–249

```
249 Захват лямбды — [this]
249 Вызывает RefreshInitializationState()
```

<a id="sym-916137"></a>

## UVCamComponent::CanUpdate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 253 · function

```
bool UVCamComponent::CanUpdate() const
```

AST с фрагментами · строки 253–271

```
255 Объявляет — const bool bShouldUpdate = bEnabled #if WITH_EDITOR // No updating if we're in PIE or ending the transition from PIE to editor && PIEMode == EPIEState::Normal #endif ;
263 Объявляет — constexpr int ValidWorldTypes = EWorldType::Game | EWorldType::PIE | EWorldType::Editor;
264 Объявляет — UWorld* World = GetWorld();
265 Объявляет — const bool bIsSupportedWorld = World && (World->WorldType & ValidWorldTypes) != EWorldType::None;
268 Объявляет — const bool bHasValidComponent = GetTargetCamera() != nullptr;
270 Возвращает bShouldUpdate && bIsSupportedWorld && bHasValidComponent
```

<a id="sym-916138"></a>

## UVCamComponent::LateInitForBlueprintCreatedVCam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 273 · function

```
void UVCamComponent::LateInitForBlueprintCreatedVCam()
```

AST с фрагментами · строки 273–296

```
275 Объявляет — const auto Init = [this] { InitModifiers(); InitOutputProviders(); };
286 Ветка препроцессора — #if WITH_EDITOR
287   Если (GUndo)
289     Вызывает Init()
291   Фрагмент с неоднозначным синтаксисом — else
294 Вызывает UE::VCamCore::ExecuteNextTick(this, Init)
```

<a id="sym-916139"></a>

## UVCamComponent::LateInitForBlueprintCreatedVCam::__anon1b181f0f0402

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 276 · function

```
UVCamComponent::LateInitForBlueprintCreatedVCam::__anon1b181f0f0402
```

Лямбда AST · строки 276–279

```
275 Захват лямбды — [this]
277 Вызывает InitModifiers()
278 Вызывает InitOutputProviders()
```

<a id="sym-916140"></a>

## UVCamComponent::OnAttachmentChanged

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 298 · function

```
void UVCamComponent::OnAttachmentChanged()
```

AST · строки 298–333

```
300 Вызывает Super::OnAttachmentChanged()
303 Если (GetAttachParent() == nullptr)
305   Завершает вызов без значения
308 Объявляет — UCineCameraComponent* TargetCamera = GetTargetCamera();
310 Если (TargetCamera)
312   Записывает в TargetCamera->bConstrainAspectRatio значение false
315 Если (IsInitialized())
319   Вызывает LateInitForBlueprintCreatedVCam()
321   Перебор — for (UVCamOutputProviderBase* Provider : OutputProviders)
323     Если (Provider && Provider->IsInitialized())
325       Вызывает Provider->OnSetTargetCamera(TargetCamera)
330 Ветка препроцессора — #if WITH_EDITOR
331   Вызывает CheckForErrors()
```

<a id="sym-916141"></a>

## UVCamComponent::Serialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 335 · function

```
void UVCamComponent::Serialize(FArchive & Ar)
```

AST · строки 335–345

```
337 Объявляет — using namespace UE::VCamCore;
338 Вызывает Super::Serialize(Ar)
339 Вызывает Ar.UsingCustomVersion(FVCamCoreCustomVersion::GUID)
341 Если (Ar.IsLoading() && Ar.CustomVer(FVCamCoreCustomVersion::GUID) < FVCamCoreCustomVersion::MoveTargetViewportFromComponentToOutput)
343   Вызывает Algo::ForEach(ViewportLocker.Locks, [this](TPair<EVCamTargetViewportID, FVCamViewportLockState>& Pair){ Pair.Value.bLockViewportToCamera = bLockViewportToCamera_DEPRECATED; })
```

<a id="sym-916142"></a>

## UVCamComponent::Serialize::__anon1b181f0f0502

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 343 · function

```
UVCamComponent::Serialize::__anon1b181f0f0502(TPair<EVCamTargetViewportID, FVCamViewportLockState>& Pair)
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — [this]
343 Записывает в Pair.Value.bLockViewportToCamera значение bLockViewportToCamera_DEPRECATED
```

<a id="sym-916143"></a>

## UVCamComponent::PostLoad

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 347 · function

```
void UVCamComponent::PostLoad()
```

AST · строки 347–353

```
349 Вызывает Super::PostLoad()
352 Вызывает SetupVCamSystemsIfNeeded()
```

<a id="sym-916144"></a>

## UVCamComponent::AddReferencedObjects

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 355 · function

```
void UVCamComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

AST · строки 355–360

```
357 Объявляет — UVCamComponent* This = CastChecked<UVCamComponent>(InThis);
358 Вызывает This->SubsystemCollection.AddReferencedObjects(This, Collector)
359 Вызывает Super::AddReferencedObjects(InThis, Collector)
```

<a id="sym-916145"></a>

## UVCamComponent::PreSave

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 364 · function

```
void UVCamComponent::PreSave(FObjectPreSaveContext SaveContext)
```

AST · строки 364–376

```
366 Вызывает Super::PreSave(SaveContext)
369 Если (SaveContext.IsCooking() && !HasAnyFlags(RF_ArchetypeObject | RF_ClassDefaultObject))
371   Объявляет — using namespace UE::VCamCore::CookingUtils;
372   Вызывает RemoveUnsupportedOutputProviders(OutputProviders, SaveContext)
373   Вызывает RemoveUnsupportedModifiers(ModifierStack, SaveContext)
```

<a id="sym-916146"></a>

## UVCamComponent::CheckForErrors

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 378 · function

```
void UVCamComponent::CheckForErrors()
```

AST · строки 378–389

```
380 Вызывает Super::CheckForErrors()
382 Если (!HasAnyFlags(RF_BeginDestroyed|RF_FinishDestroyed))
384   Если (!GetTargetCamera())
386     Вызывает UE_LOGF(LogVCamComponent, Error, "Attached Parent should be a CineCamera derived component.")
```

<a id="sym-916147"></a>

## UVCamComponent::PreEditChange

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 391 · function

```
void UVCamComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

Передаёт управление Super::PreEditChange с аргументами PropertyAboutToChange. Сам вызов записан как отдельная инструкция.

AST · строки 391–395

```
394 Вызывает Super::PreEditChange(PropertyAboutToChange)
```

<a id="sym-916148"></a>

## UVCamComponent::PreEditChange

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 397 · function

```
void UVCamComponent::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

AST · строки 397–421

```
399 Объявляет — FProperty* MemberProperty = PropertyAboutToChange.GetActiveMemberNode()->GetValue();
402 Если (MemberProperty)
404   Объявляет — static FName NAME_OutputProviders = GET_MEMBER_NAME_CHECKED(UVCamComponent, OutputProviders);
405   Объявляет — static FName NAME_ModifierStack = GET_MEMBER_NAME_CHECKED(UVCamComponent, ModifierStack);
407   Объявляет — const FName MemberPropertyName = MemberProperty->GetFName();
409   Если (MemberPropertyName == NAME_OutputProviders)
411     Вызывает SavedOutputProviders.Empty()
412     Записывает в SavedOutputProviders значение OutputProviders
414   Иначе
414     Если (MemberPropertyName == NAME_ModifierStack)
416       Записывает в SavedModifierStack значение ModifierStack
420 Вызывает UObject::PreEditChange(PropertyAboutToChange)
```

<a id="sym-916149"></a>

## UVCamComponent::PostEditChangeProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 423 · function

```
void UVCamComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 423–462

```
426 Если (UE::VCamCore::CanInitVCamInstance(this))
428   Объявляет — FProperty* Property = PropertyChangedEvent.MemberProperty;
429   Если (Property && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
431     Объявляет — const FName PropertyName = Property->GetFName();
433     Если (PropertyName == GET_MEMBER_NAME_CHECKED(UVCamComponent, ModifierStack))
435       Вызывает ValidateModifierStack()
436       Вызывает SavedModifierStack.Empty()
438     Иначе
438       Если (PropertyName == GET_MEMBER_NAME_CHECKED(UVCamComponent, InputDeviceSettings))
440         Вызывает SetInputDeviceSettings(InputDeviceSettings)
443     Перебор — for (UVCamOutputProviderBase* OutputProvider : OutputProviders)
445       Если (IsValid(OutputProvider))
447         Вызывает OutputProvider->NotifyAboutComponentChange()
453   Вызывает SetupVCamSystemsIfNeeded()
454   Вызывает ApplyInputProfile()
458   Вызывает RefreshInitializationState()
461 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
```

<a id="sym-916150"></a>

## UVCamComponent::PostEditChangeChainProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 464 · function

```
void UVCamComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 464–489

```
466 Объявляет — FProperty* Property = PropertyChangedEvent.PropertyChain.GetActiveNode()->GetValue();
467 Если (UE::VCamCore::CanInitVCamInstance(this) // No initialization flows when editing in Blueprint && Property && PropertyChangedEvent.ChangeType != EPropertyChangeType::Interactive)
470   Объявляет — static FName NAME_OutputProviders = GET_MEMBER_NAME_CHECKED(UVCamComponent, OutputProviders);
471   Объявляет — static FName NAME_TargetViewport = UVCamOutputProviderBase::GetTargetViewportPropertyName();
473   Если (Property->GetFName() == NAME_OutputProviders)
475     Объявляет — FProperty* ActualProperty = PropertyChangedEvent.PropertyChain.GetActiveNode()->GetNextNode() ? PropertyChangedEvent.PropertyChain.GetActiveNode()->GetNextNode()->GetValue() : nullptr;
478     Если (ActualProperty == nullptr)
480       Вызывает OnOutputProvidersEdited(PropertyChangedEvent)
484     Вызывает SavedOutputProviders.Empty()
488 Вызывает Super::PostEditChangeChainProperty(PropertyChangedEvent)
```

<a id="sym-916151"></a>

## UVCamComponent::OnOutputProvidersEdited

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 491 · function

```
void UVCamComponent::OnOutputProvidersEdited(FPropertyChangedChainEvent & PropertyChangedEvent)
```

AST · строки 491–530

```
493 Объявляет — const int32 ChangedIndex = PropertyChangedEvent.GetArrayIndex(PropertyChangedEvent.GetPropertyName().ToString());
494 Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ValueSet)
496   Если (OutputProviders.IsValidIndex(ChangedIndex))
498     Объявляет — UVCamOutputProviderBase* ChangedProvider = OutputProviders[ChangedIndex];
501     Если (SavedOutputProviders.IsValidIndex(ChangedIndex) && (SavedOutputProviders[ChangedIndex] != ChangedProvider))
503       Вызывает DestroyOutputProvider(SavedOutputProviders[ChangedIndex])
509     Если (ChangedProvider && ShouldUpdateOutputProviders())
511       Вызывает ChangedProvider->OnSetTargetCamera(GetTargetCamera())
512       Вызывает ChangedProvider->Initialize()
516 Иначе
516   Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayRemove)
518     Если (SavedOutputProviders.IsValidIndex(ChangedIndex))
520       Вызывает DestroyOutputProvider(SavedOutputProviders[ChangedIndex])
523   Иначе
523     Если (PropertyChangedEvent.ChangeType == EPropertyChangeType::ArrayClear)
525       Перебор — for (UVCamOutputProviderBase* ClearedProvider : SavedOutputProviders)
527         Вызывает DestroyOutputProvider(ClearedProvider)
```

<a id="sym-916152"></a>

## UVCamComponent::AddInputMappingContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 534 · function

```
void UVCamComponent::AddInputMappingContext(const UVCamModifier * Modifier)
```

AST · строки 534–550

```
536 Если (IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetInputVCamSubsystem())
538   Объявляет — const int32 InputPriority = Modifier->InputContextPriority;
539   Объявляет — UInputMappingContext* IMC = Modifier->InputMappingContext;
540   Если (IsValid(IMC))
542     Если (!EnhancedInputSubsystemInterface->HasMappingContext(IMC))
544       Вызывает EnhancedInputSubsystemInterface->AddMappingContext(IMC, InputPriority)
547     Вызывает AppliedInputContexts.AddUnique(IMC)
```

<a id="sym-916153"></a>

## UVCamComponent::RemoveInputMappingContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 552 · function

```
void UVCamComponent::RemoveInputMappingContext(const UVCamModifier * Modifier)
```

AST · строки 552–563

```
554 Если (IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetInputVCamSubsystem())
556   Объявляет — UInputMappingContext* IMC = Modifier->InputMappingContext;
557   Если (IsValid(IMC))
559     Вызывает EnhancedInputSubsystemInterface->RemoveMappingContext(IMC)
560     Вызывает AppliedInputContexts.Remove(IMC)
```

<a id="sym-916154"></a>

## UVCamComponent::AddInputMappingContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 565 · function

```
void UVCamComponent::AddInputMappingContext(UInputMappingContext * Context,int32 Priority)
```

AST · строки 565–575

```
567 Если (IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetInputVCamSubsystem())
569   Если (IsValid(Context))
571     Вызывает EnhancedInputSubsystemInterface->AddMappingContext(Context, Priority)
572     Вызывает AppliedInputContexts.AddUnique(Context)
```

<a id="sym-916155"></a>

## UVCamComponent::RemoveInputMappingContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 577 · function

```
void UVCamComponent::RemoveInputMappingContext(UInputMappingContext * Context)
```

AST · строки 577–587

```
579 Если (IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetInputVCamSubsystem())
581   Если (IsValid(Context))
583     Вызывает EnhancedInputSubsystemInterface->RemoveMappingContext(Context)
584     Вызывает AppliedInputContexts.Remove(Context)
```

<a id="sym-916156"></a>

## UVCamComponent::SetInputProfileFromName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 589 · function

```
bool UVCamComponent::SetInputProfileFromName(const FName ProfileName)
```

AST · строки 589–600

```
591 Если (const UVCamInputSettings* VCamInputSettings = UVCamInputSettings::GetVCamInputSettings())
593   Если (const FVCamInputProfile* NewInputProfile = VCamInputSettings->InputProfiles.Find(ProfileName))
595     Записывает в InputProfile значение *NewInputProfile
596     Вызывает ApplyInputProfile()
599 Возвращает false
```

<a id="sym-916157"></a>

## UVCamComponent::AddInputProfileWithCurrentlyActiveMappings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 602 · function

```
bool UVCamComponent::AddInputProfileWithCurrentlyActiveMappings(const FName ProfileName,bool bUpdateIfProfileAlreadyExists)
```

AST с фрагментами · строки 602–677

```
604 Объявляет — UVCamInputSettings* VCamInputSettings = GetMutableDefault<UVCamInputSettings>();
607 Если (!VCamInputSettings)
609   Возвращает false
612 Объявляет — FVCamInputProfile* TargetInputProfile = VCamInputSettings->InputProfiles.Find(ProfileName);
615 Если (TargetInputProfile)
617   Если (!bUpdateIfProfileAlreadyExists)
619     Возвращает false
622 Иначе
624   Записывает в TargetInputProfile значение &VCamInputSettings->InputProfiles.Add(ProfileName)
627 Если (const IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetInputVCamSubsystem())
629   Объявляет — TArray<FEnhancedActionKeyMapping> PlayerMappableActionKeyMappings;
630   Перебор — for (const UInputMappingContext* MappingContext : AppliedInputContexts)
632     Если (!IsValid(MappingContext))
634       Переходит к следующей итерации — continue;
636     Перебор — for (const FEnhancedActionKeyMapping& Mapping : MappingContext->GetMappings())
638       Если (Mapping.IsPlayerMappable())
640         Объявляет — const FName MappingName = Mapping.GetMappingName();
643         Объявляет — FKey CurrentKey = EKeys::Invalid;
645         Если (const UEnhancedInputUserSettings* Settings = EnhancedInputSubsystemInterface->GetUserSettings())
647           Если (const UEnhancedPlayerMappableKeyProfile* KeyProfile = Settings->GetActiveKeyProfile())
649             Объявляет — FPlayerMappableKeyQueryOptions Opts = {};
650             Записывает в Opts.MappingName значение MappingName
652             Объявляет — TArray<FKey> Keys;
653             Вызывает KeyProfile->QueryPlayerMappedKeys(Opts, OUT Keys)
654             Если (!Keys.IsEmpty())
656               Записывает в CurrentKey значение Keys[0]
661         Если (!CurrentKey.IsValid())
663           Записывает в CurrentKey значение Mapping.Key
666         Если (!TargetInputProfile->MappableKeyOverrides.Contains(MappingName))
668           Вызывает TargetInputProfile->MappableKeyOverrides.Add(MappingName, CurrentKey)
675 Вызывает VCamInputSettings->SaveConfig()
676 Возвращает true
```

<a id="sym-916158"></a>

## UVCamComponent::SaveCurrentInputProfileToSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 679 · function

```
bool UVCamComponent::SaveCurrentInputProfileToSettings(const FName ProfileName) const
```

AST · строки 679–694

```
681 Объявляет — UVCamInputSettings* VCamInputSettings = GetMutableDefault<UVCamInputSettings>();
684 Если (!VCamInputSettings)
686   Возвращает false
689 Объявляет — FVCamInputProfile& SettingsInputProfile = VCamInputSettings->InputProfiles.FindOrAdd(ProfileName);
690 Записывает в SettingsInputProfile значение InputProfile
691 Вызывает VCamInputSettings->SaveConfig()
693 Возвращает true
```

<a id="sym-916159"></a>

## UVCamComponent::GetAllPlayerMappableActionKeyMappings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 696 · function

```
TArray<FEnhancedActionKeyMapping> UVCamComponent::GetAllPlayerMappableActionKeyMappings() const
```

AST · строки 696–703

```
698 Если (const IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetInputVCamSubsystem())
700   Возвращает EnhancedInputSubsystemInterface->GetAllPlayerMappableActionKeyMappings()
702 Возвращает TArray<FEnhancedActionKeyMapping>()
```

<a id="sym-916160"></a>

## UVCamComponent::GetPlayerMappedKey

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 705 · function

```
FKey UVCamComponent::GetPlayerMappedKey(const FName MappingName) const
```

AST с фрагментами · строки 705–727

```
707 Если (const IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetInputVCamSubsystem())
709   Если (const UEnhancedInputUserSettings* Settings = EnhancedInputSubsystemInterface->GetUserSettings())
711     Если (const UEnhancedPlayerMappableKeyProfile* KeyProfile = Settings->GetActiveKeyProfile())
713       Объявляет — FPlayerMappableKeyQueryOptions Opts = {};
714       Записывает в Opts.MappingName значение MappingName
716       Объявляет — TArray<FKey> Keys;
717       Вызывает KeyProfile->QueryPlayerMappedKeys(Opts, OUT Keys)
719       Если (!Keys.IsEmpty())
721         Возвращает Keys[0]
726 Возвращает EKeys::Invalid
```

<a id="sym-916161"></a>

## UVCamComponent::Update

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 729 · function

```
void UVCamComponent::Update()
```

AST · строки 729–779

```
731 Если (!CanUpdate())
733   Завершает вызов без значения
737 Если (bDisableComponentWhenSpawnedBySequencer)
739   Объявляет — static const FName SequencerActorTag(TEXT("SequencerActor"));
740   Объявляет — AActor* OwningActor = GetOwner();
741   Если (OwningActor && OwningActor->ActorHasTag(SequencerActorTag))
743     Вызывает UE_LOGF(LogVCamComponent, Warning, "%ls was spawned by Sequencer. Disabling the component because \"Disable Component When Spawned By Sequencer\" was true.", *GetFullName(OwningActor->GetOuter()))
744     Вызывает SetEnabled(false)
745     Завершает вызов без значения
749 Вызывает EnsureInitializedIfAllowed()
750 Ветка препроцессора — #if WITH_EDITOR
752   Вызывает SyncInputSettings()
755 Объявляет — const float DeltaTime = GetDeltaTime();
756 Если (ShouldEvaluateModifierStack())
760   Объявляет — UE::VCamCore::FViewportManager& ViewportManager = UE::VCamCore::FVCamCoreModule::Get().GetViewportManager();
761   Вызывает ViewportManager.RegisterVCamComponent(*this)
763   Объявляет — FLiveLinkCameraBlueprintData InitialLiveLinkData;
764   Если (GetLiveLinkDataForCurrentFrame(InitialLiveLinkData))
766     Вызывает CopyLiveLinkDataToCamera(InitialLiveLinkData, GetTargetCamera())
769   Вызывает TickModifierStack(DeltaTime)
770   Вызывает SendCameraDataViaMultiUser()
773 Если (ShouldUpdateOutputProviders())
775   Вызывает TickOutputProviders(DeltaTime)
778 Вызывает TickSubsystems(DeltaTime)
```

<a id="sym-916162"></a>

## UVCamComponent::SetEnabled

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 781 · function

```
void UVCamComponent::SetEnabled(bool bNewEnabled)
```

AST · строки 781–798

```
785 Если (!bNewEnabled)
787   Вызывает Deinitialize()
790 Записывает в bEnabled значение bNewEnabled
794 Если (bNewEnabled)
796   Вызывает Initialize()
```

<a id="sym-916163"></a>

## UVCamComponent::GetTargetCamera

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 800 · function

```
UCineCameraComponent * UVCamComponent::GetTargetCamera() const
```

AST · строки 800–803

```
802 Возвращает Cast<UCineCameraComponent>(GetAttachParent())
```

<a id="sym-916164"></a>

## UVCamComponent::AddModifier

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 805 · function

```
bool UVCamComponent::AddModifier(const FName Name,const TSubclassOf<UVCamModifier> ModifierClass,UVCamModifier * & CreatedModifier)
```

AST · строки 805–820

```
807 Записывает в CreatedModifier значение nullptr
809 Если (GetModifierByName(Name))
811   Вызывает UE_LOGF(LogVCamComponent, Warning, "Unable to add Modifier to Stack as another Modifier with the name \"%ls\" exists", *Name.ToString())
812   Возвращает false
815 Вызывает ModifierStack.Emplace(Name, ModifierClass, this)
816 Объявляет — FModifierStackEntry& NewModifierEntry = ModifierStack.Last();
817 Записывает в CreatedModifier значение NewModifierEntry.GeneratedModifier
819 Возвращает CreatedModifier != nullptr
```

<a id="sym-916165"></a>

## UVCamComponent::InsertModifier

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 822 · function

```
bool UVCamComponent::InsertModifier(const FName Name,int32 Index,const TSubclassOf<UVCamModifier> ModifierClass,UVCamModifier * & CreatedModifier)
```

AST · строки 822–843

```
824 Записывает в CreatedModifier значение nullptr
826 Если (GetModifierByName(Name))
828   Вызывает UE_LOGF(LogVCamComponent, Warning, "Unable to add Modifier to Stack as another Modifier with the name \"%ls\" exists", *Name.ToString())
829   Возвращает false
832 Если (Index < 0 || Index > ModifierStack.Num())
834   Вызывает UE_LOGF(LogVCamComponent, Warning, "Insert Modifier failed with invalid index %d for stack of size %d.", Index, ModifierStack.Num())
835   Возвращает false
838 Вызывает ModifierStack.EmplaceAt(Index, Name, ModifierClass, this)
839 Объявляет — FModifierStackEntry& NewModifierEntry = ModifierStack[Index];
840 Записывает в CreatedModifier значение NewModifierEntry.GeneratedModifier
842 Возвращает CreatedModifier != nullptr
```

<a id="sym-916166"></a>

## UVCamComponent::SetModifierIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 845 · function

```
bool UVCamComponent::SetModifierIndex(int32 OriginalIndex,int32 NewIndex)
```

AST · строки 845–864

```
847 Если (!ModifierStack.IsValidIndex(OriginalIndex))
849   Вызывает UE_LOGF(LogVCamComponent, Warning, "Set Modifier Index failed as the Original Index, %d, was out of range for stack of size %d", OriginalIndex, ModifierStack.Num())
850   Возвращает false
853 Если (!ModifierStack.IsValidIndex(NewIndex))
855   Вызывает UE_LOGF(LogVCamComponent, Warning, "Set Modifier Index failed as the New Index, %d, was out of range for stack of size %d", NewIndex, ModifierStack.Num())
856   Возвращает false
859 Объявляет — FModifierStackEntry StackEntry = ModifierStack[OriginalIndex];
860 Вызывает ModifierStack.RemoveAtSwap(OriginalIndex)
861 Вызывает ModifierStack.Insert(StackEntry, NewIndex)
863 Возвращает true
```

<a id="sym-916167"></a>

## UVCamComponent::RemoveAllModifiers

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 866 · function

```
void UVCamComponent::RemoveAllModifiers()
```

Передаёт управление ModifierStack.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 866–869

```
868 Вызывает ModifierStack.Empty()
```

<a id="sym-916168"></a>

## UVCamComponent::RemoveModifier

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 871 · function

```
bool UVCamComponent::RemoveModifier(const UVCamModifier * Modifier)
```

AST · строки 871–879

```
873 Объявляет — const int32 RemovedCount = ModifierStack.RemoveAll([Modifier](const FModifierStackEntry& StackEntry) { return StackEntry.GeneratedModifier && StackEntry.GeneratedModifier == Modifier; });
878 Возвращает RemovedCount > 0
```

<a id="sym-916169"></a>

## UVCamComponent::RemoveModifier::__anon1b181f0f0602

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 874 · function

```
UVCamComponent::RemoveModifier::__anon1b181f0f0602(const FModifierStackEntry& StackEntry)
```

Лямбда AST · строки 874–876

```
873 Захват лямбды — [Modifier]
875 Возвращает StackEntry.GeneratedModifier && StackEntry.GeneratedModifier == Modifier
```

<a id="sym-916170"></a>

## UVCamComponent::RemoveModifierByIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 881 · function

```
bool UVCamComponent::RemoveModifierByIndex(const int ModifierIndex)
```

AST · строки 881–889

```
883 Если (ModifierStack.IsValidIndex(ModifierIndex))
885   Вызывает ModifierStack.RemoveAt(ModifierIndex)
886   Возвращает true
888 Возвращает false
```

<a id="sym-916171"></a>

## UVCamComponent::RemoveModifierByName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 891 · function

```
bool UVCamComponent::RemoveModifierByName(const FName Name)
```

AST · строки 891–899

```
893 Объявляет — const int32 RemovedCount = ModifierStack.RemoveAll([Name](const FModifierStackEntry& StackEntry) { return StackEntry.Name.IsEqual(Name); });
898 Возвращает RemovedCount > 0
```

<a id="sym-916172"></a>

## UVCamComponent::RemoveModifierByName::__anon1b181f0f0702

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 894 · function

```
UVCamComponent::RemoveModifierByName::__anon1b181f0f0702(const FModifierStackEntry& StackEntry)
```

Лямбда AST · строки 894–896

```
893 Захват лямбды — [Name]
895 Возвращает StackEntry.Name.IsEqual(Name)
```

<a id="sym-916173"></a>

## UVCamComponent::GetNumberOfModifiers

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 901 · function

```
int32 UVCamComponent::GetNumberOfModifiers() const
```

Возвращает результат ModifierStack.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 901–904

```
903 Возвращает ModifierStack.Num()
```

<a id="sym-916174"></a>

## UVCamComponent::GetAllModifiers

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 906 · function

```
void UVCamComponent::GetAllModifiers(TArray<UVCamModifier * > & Modifiers) const
```

AST · строки 906–914

```
908 Вызывает Modifiers.Empty()
910 Перебор — for (const FModifierStackEntry& StackEntry : ModifierStack)
912   Вызывает Modifiers.Add(StackEntry.GeneratedModifier)
```

<a id="sym-916175"></a>

## UVCamComponent::GetAllModifierNames

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 916 · function

```
TArray<FName> UVCamComponent::GetAllModifierNames() const
```

AST · строки 916–921

```
918 Объявляет — TArray<FName> ModifierNames;
919 Вызывает Algo::Transform(ModifierStack, ModifierNames, [](const FModifierStackEntry& StackEntry){ return StackEntry.Name; })
920 Возвращает ModifierNames
```

<a id="sym-916176"></a>

## UVCamComponent::GetAllModifierNames::__anon1b181f0f0802

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 919 · function

```
UVCamComponent::GetAllModifierNames::__anon1b181f0f0802(const FModifierStackEntry& StackEntry)
```

Лямбда AST · строки 919–919

```
919 Захват лямбды — []
919 Возвращает StackEntry.Name
```

<a id="sym-916177"></a>

## UVCamComponent::GetModifierByIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 923 · function

```
UVCamModifier * UVCamComponent::GetModifierByIndex(const int32 Index) const
```

AST · строки 923–931

```
925 Если (ModifierStack.IsValidIndex(Index))
927   Возвращает ModifierStack[Index].GeneratedModifier
930 Возвращает nullptr
```

<a id="sym-916178"></a>

## UVCamComponent::GetModifierByName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 933 · function

```
UVCamModifier * UVCamComponent::GetModifierByName(const FName Name) const
```

AST · строки 933–945

```
935 Объявляет — const FModifierStackEntry* StackEntry = ModifierStack.FindByPredicate([Name](const FModifierStackEntry& StackEntry) { return StackEntry.Name.IsEqual(Name); });
940 Если (StackEntry)
942   Возвращает StackEntry->GeneratedModifier
944 Возвращает nullptr
```

<a id="sym-916179"></a>

## UVCamComponent::GetModifierByName::__anon1b181f0f0902

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 936 · function

```
UVCamComponent::GetModifierByName::__anon1b181f0f0902(const FModifierStackEntry& StackEntry)
```

Лямбда AST · строки 936–938

```
935 Захват лямбды — [Name]
937 Возвращает StackEntry.Name.IsEqual(Name)
```

<a id="sym-916180"></a>

## UVCamComponent::GetModifiersByClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 947 · function

```
void UVCamComponent::GetModifiersByClass(TSubclassOf<UVCamModifier> ModifierClass,TArray<UVCamModifier * > & FoundModifiers) const
```

AST · строки 947–959

```
950 Вызывает FoundModifiers.Empty()
952 Перебор — for (const FModifierStackEntry& StackEntry : ModifierStack)
954   Если (StackEntry.GeneratedModifier && StackEntry.GeneratedModifier->IsA(ModifierClass))
956     Вызывает FoundModifiers.Add(StackEntry.GeneratedModifier)
```

<a id="sym-916181"></a>

## UVCamComponent::GetModifiersByInterface

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 961 · function

```
void UVCamComponent::GetModifiersByInterface(TSubclassOf<UInterface> InterfaceClass,TArray<UVCamModifier * > & FoundModifiers) const
```

AST · строки 961–972

```
963 Вызывает FoundModifiers.Empty()
965 Перебор — for (const FModifierStackEntry& StackEntry : ModifierStack)
967   Если (StackEntry.GeneratedModifier && StackEntry.GeneratedModifier->GetClass()->ImplementsInterface(InterfaceClass))
969     Вызывает FoundModifiers.Add(StackEntry.GeneratedModifier)
```

<a id="sym-916182"></a>

## UVCamComponent::SetModifierContextClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 974 · function

```
void UVCamComponent::SetModifierContextClass(TSubclassOf<UVCamModifierContext> ContextClass,UVCamModifierContext * & CreatedContext)
```

AST · строки 974–991

```
976 Если (ContextClass)
978   Если (ContextClass != ModifierContext->StaticClass())
981     Записывает в ModifierContext значение NewObject<UVCamModifierContext>(this, ContextClass.Get())
984 Иначе
987   Записывает в ModifierContext значение nullptr
990 Записывает в CreatedContext значение ModifierContext
```

<a id="sym-916183"></a>

## UVCamComponent::GetModifierContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 993 · function

```
UVCamModifierContext * UVCamComponent::GetModifierContext() const
```

AST · строки 993–996

```
995 Возвращает ModifierContext
```

<a id="sym-916184"></a>

## UVCamComponent::AddOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 998 · function

```
bool UVCamComponent::AddOutputProvider(TSubclassOf<UVCamOutputProviderBase> ProviderClass,UVCamOutputProviderBase * & CreatedProvider)
```

AST · строки 998–1009

```
1000 Записывает в CreatedProvider значение nullptr
1002 Если (ProviderClass)
1004   Объявляет — int NewItemIndex = OutputProviders.Emplace(NewObject<UVCamOutputProviderBase>(this, ProviderClass.Get()));
1005   Записывает в CreatedProvider значение OutputProviders[NewItemIndex]
1008 Возвращает CreatedProvider != nullptr
```

<a id="sym-916185"></a>

## UVCamComponent::InsertOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1011 · function

```
bool UVCamComponent::InsertOutputProvider(int32 Index,TSubclassOf<UVCamOutputProviderBase> ProviderClass,UVCamOutputProviderBase * & CreatedProvider)
```

AST · строки 1011–1028

```
1013 Записывает в CreatedProvider значение nullptr
1015 Если (Index < 0 || Index > OutputProviders.Num())
1017   Вызывает UE_LOGF(LogVCamComponent, Warning, "Insert Output Provider failed with invalid index %d for stack of size %d.", Index, OutputProviders.Num())
1018   Возвращает false
1021 Если (ProviderClass)
1023   Вызывает OutputProviders.EmplaceAt(Index, NewObject<UVCamOutputProviderBase>(this, ProviderClass.Get()))
1024   Записывает в CreatedProvider значение OutputProviders[Index]
1027 Возвращает CreatedProvider != nullptr
```

<a id="sym-916186"></a>

## UVCamComponent::SetOutputProviderIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1030 · function

```
bool UVCamComponent::SetOutputProviderIndex(int32 OriginalIndex,int32 NewIndex)
```

AST · строки 1030–1049

```
1032 Если (!OutputProviders.IsValidIndex(OriginalIndex))
1034   Вызывает UE_LOGF(LogVCamComponent, Warning, "Set Output Provider Index failed as the Original Index, %d, was out of range for stack of size %d", OriginalIndex, OutputProviders.Num())
1035   Возвращает false
1038 Если (!OutputProviders.IsValidIndex(NewIndex))
1040   Вызывает UE_LOGF(LogVCamComponent, Warning, "Set Output Provider Index failed as the New Index, %d, was out of range for stack of size %d", NewIndex, OutputProviders.Num())
1041   Возвращает false
1044 Объявляет — UVCamOutputProviderBase* Provider = OutputProviders[OriginalIndex];
1045 Вызывает OutputProviders.RemoveAtSwap(OriginalIndex)
1046 Вызывает OutputProviders.Insert(Provider, NewIndex)
1048 Возвращает true
```

<a id="sym-916187"></a>

## UVCamComponent::RemoveAllOutputProviders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1051 · function

```
void UVCamComponent::RemoveAllOutputProviders()
```

Передаёт управление OutputProviders.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1051–1054

```
1053 Вызывает OutputProviders.Empty()
```

<a id="sym-916188"></a>

## UVCamComponent::RemoveOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1056 · function

```
bool UVCamComponent::RemoveOutputProvider(const UVCamOutputProviderBase * Provider)
```

AST · строки 1056–1060

```
1058 Объявляет — int32 NumRemoved = OutputProviders.RemoveAll([Provider](const UVCamOutputProviderBase* ProviderInArray) { return ProviderInArray == Provider; });
1059 Возвращает NumRemoved > 0
```

<a id="sym-916189"></a>

## UVCamComponent::RemoveOutputProvider::__anon1b181f0f0a02

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1058 · function

```
UVCamComponent::RemoveOutputProvider::__anon1b181f0f0a02(const UVCamOutputProviderBase* ProviderInArray)
```

Лямбда AST · строки 1058–1058

```
1058 Захват лямбды — [Provider]
1058 Возвращает ProviderInArray == Provider
```

<a id="sym-916190"></a>

## UVCamComponent::RemoveOutputProviderByIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1062 · function

```
bool UVCamComponent::RemoveOutputProviderByIndex(const int32 ProviderIndex)
```

AST · строки 1062–1070

```
1064 Если (OutputProviders.IsValidIndex(ProviderIndex))
1066   Вызывает OutputProviders.RemoveAt(ProviderIndex)
1067   Возвращает true
1069 Возвращает false
```

<a id="sym-916191"></a>

## UVCamComponent::GetNumberOfOutputProviders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1072 · function

```
int32 UVCamComponent::GetNumberOfOutputProviders() const
```

Возвращает результат OutputProviders.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1072–1075

```
1074 Возвращает OutputProviders.Num()
```

<a id="sym-916192"></a>

## UVCamComponent::GetAllOutputProviders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1077 · function

```
void UVCamComponent::GetAllOutputProviders(TArray<UVCamOutputProviderBase * > & Providers) const
```

Выполняет присваивание Providers из OutputProviders. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1077–1080

```
1079 Записывает в Providers значение OutputProviders
```

<a id="sym-916193"></a>

## UVCamComponent::GetOutputProviderByIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1082 · function

```
UVCamOutputProviderBase * UVCamComponent::GetOutputProviderByIndex(const int32 ProviderIndex) const
```

AST · строки 1082–1089

```
1084 Если (OutputProviders.IsValidIndex(ProviderIndex))
1086   Возвращает OutputProviders[ProviderIndex]
1088 Возвращает nullptr
```

<a id="sym-916194"></a>

## UVCamComponent::GetOutputProvidersByClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1091 · function

```
void UVCamComponent::GetOutputProvidersByClass(TSubclassOf<UVCamOutputProviderBase> ProviderClass,TArray<UVCamOutputProviderBase * > & FoundProviders) const
```

AST · строки 1091–1099

```
1093 Вызывает FoundProviders.Empty()
1095 Если (ProviderClass)
1097   Записывает в FoundProviders значение OutputProviders.FilterByPredicate([ProviderClass](const UVCamOutputProviderBase* ProviderInArray) { return ProviderInArray && ProviderInArray->IsA(ProviderClass); })
```

<a id="sym-916195"></a>

## UVCamComponent::GetOutputProvidersByClass::__anon1b181f0f0b02

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1097 · function

```
UVCamComponent::GetOutputProvidersByClass::__anon1b181f0f0b02(const UVCamOutputProviderBase* ProviderInArray)
```

Лямбда AST · строки 1097–1097

```
1097 Захват лямбды — [ProviderClass]
1097 Возвращает ProviderInArray && ProviderInArray->IsA(ProviderClass)
```

<a id="sym-916196"></a>

## UVCamComponent::SetInputProfile

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1101 · function

```
void UVCamComponent::SetInputProfile(const FVCamInputProfile & NewInputProfile)
```

AST · строки 1101–1105

```
1103 Записывает в InputProfile значение NewInputProfile
1104 Вызывает ApplyInputProfile()
```

<a id="sym-916197"></a>

## UVCamComponent::GetInputDeviceSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1107 · function

```
const FVCamInputDeviceConfig & UVCamComponent::GetInputDeviceSettings() const
```

Границы Ctags · строки 1107–1117

```
1111 Если (UInputVCamSubsystem* InputSubsystem = GetInputVCamSubsystem())
1113   Возвращает InputSubsystem->GetInputSettings()
1116 Возвращает InputDeviceSettings
```

<a id="sym-916198"></a>

## UVCamComponent::SetInputDeviceSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1119 · function

```
void UVCamComponent::SetInputDeviceSettings(const FVCamInputDeviceConfig & NewInputProfile)
```

AST · строки 1119–1126

```
1121 Записывает в InputDeviceSettings значение NewInputProfile
1122 Если (UInputVCamSubsystem* EnhancedInputSubsystemInterface = GetInputVCamSubsystem())
1124   Вызывает EnhancedInputSubsystemInterface->SetInputSettings(InputDeviceSettings)
```

<a id="sym-916199"></a>

## UVCamComponent::GetSubsystemArray

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1128 · function

```
TArray<UVCamSubsystem * > UVCamComponent::GetSubsystemArray(const TSubclassOf<UVCamSubsystem> & Class) const
```

AST · строки 1128–1131

```
1130 Возвращает SubsystemCollection.GetSubsystemArrayCopy<UVCamSubsystem>(Class)
```

<a id="sym-916200"></a>

## UVCamComponent::GetInputVCamSubsystem

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1133 · function

```
UInputVCamSubsystem * UVCamComponent::GetInputVCamSubsystem() const
```

AST · строки 1133–1136

```
1135 Возвращает SubsystemCollection.GetSubsystem<UInputVCamSubsystem>(UInputVCamSubsystem::StaticClass())
```

<a id="sym-916201"></a>

## UVCamComponent::SetViewportLockState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1138 · function

```
void UVCamComponent::SetViewportLockState(const FVCamViewportLocker & NewLockState)
```

AST · строки 1138–1144

```
1140 Если (ViewportLocker != NewLockState)
1142   Записывает в ViewportLocker значение NewLockState
```

<a id="sym-916202"></a>

## UVCamComponent::GetLiveLinkDataForCurrentFrame

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1146 · function

```
bool UVCamComponent::GetLiveLinkDataForCurrentFrame(FLiveLinkCameraBlueprintData & LiveLinkData)
```

AST · строки 1146–1182

```
1148 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
1149 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
1151   Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
1152   Объявляет — FLiveLinkSubjectFrameData EvaluatedFrame;
1155   Объявляет — const bool bIncludeDisabledSubjects = false;
1156   Объявляет — const bool bIncludeVirtualSubjects = true;
1157   Объявляет — TArray<FLiveLinkSubjectKey> AllEnabledSubjectKeys = LiveLinkClient.GetSubjects(bIncludeDisabledSubjects, bIncludeVirtualSubjects);
1158   Объявляет — const FLiveLinkSubjectKey* FoundSubjectKey = AllEnabledSubjectKeys.FindByPredicate([this](FLiveLinkSubjectKey& InSubjectKey) { return InSubjectKey.SubjectName == LiveLinkSubject; } );
1160   Если (FoundSubjectKey)
1162     Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(*FoundSubjectKey, ULiveLinkCameraRole::StaticClass()))
1164       Если (LiveLinkClient.EvaluateFrame_AnyThread(LiveLinkSubject, ULiveLinkCameraRole::StaticClass(), EvaluatedFrame))
1166         Объявляет — FLiveLinkBlueprintDataStruct WrappedBlueprintData(FLiveLinkCameraBlueprintData::StaticStruct(), &LiveLinkData);
1167         Возвращает GetDefault<ULiveLinkCameraRole>()->InitializeBlueprintData(EvaluatedFrame, WrappedBlueprintData)
1170     Иначе
1170       Если (LiveLinkClient.DoesSubjectSupportsRole_AnyThread(*FoundSubjectKey, ULiveLinkTransformRole::StaticClass()))
1172         Если (LiveLinkClient.EvaluateFrame_AnyThread(LiveLinkSubject, ULiveLinkTransformRole::StaticClass(), EvaluatedFrame))
1174           Записывает в LiveLinkData.FrameData.Transform значение EvaluatedFrame.FrameData.Cast<FLiveLinkTransformFrameData>()->Transform
1175           Возвращает true
1181 Возвращает false
```

<a id="sym-916203"></a>

## UVCamComponent::GetLiveLinkDataForCurrentFrame::__anon1b181f0f0c02

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1158 · function

```
UVCamComponent::GetLiveLinkDataForCurrentFrame::__anon1b181f0f0c02(FLiveLinkSubjectKey& InSubjectKey)
```

Лямбда AST · строки 1158–1158

```
1158 Захват лямбды — [this]
1158 Возвращает InSubjectKey.SubjectName == LiveLinkSubject
```

<a id="sym-916204"></a>

## UVCamComponent::RegisterObjectForInput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1184 · function

```
void UVCamComponent::RegisterObjectForInput(UObject * Object)
```

AST · строки 1184–1191

```
1186 Если (IsValid(InputComponent) && IsValid(Object))
1188   Вызывает InputComponent->ClearBindingsForObject(Object)
1189   Вызывает UInputDelegateBinding::BindInputDelegates(Object->GetClass(), InputComponent, Object)
```

<a id="sym-916205"></a>

## UVCamComponent::UnregisterObjectForInput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1193 · function

```
void UVCamComponent::UnregisterObjectForInput(UObject * Object) const
```

AST · строки 1193–1199

```
1195 Если (IsValid(InputComponent) && Object)
1197   Вызывает InputComponent->ClearBindingsForObject(Object)
```

<a id="sym-916206"></a>

## UVCamComponent::GetPlayerMappableKeys

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1202 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FEnhancedActionKeyMapping> UVCamComponent::GetPlayerMappableKeys() const
```

AST · строки 1202–1209

```
1204 Если (const IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetInputVCamSubsystem())
1206   Возвращает EnhancedInputSubsystemInterface->GetAllPlayerMappableActionKeyMappings()
1208 Возвращает {}
```

<a id="sym-916207"></a>

## UVCamComponent::InjectInputForAction

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1212 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UVCamComponent::InjectInputForAction(const UInputAction * Action,FInputActionValue RawValue,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

AST · строки 1212–1218

```
1214 Если (IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetInputVCamSubsystem())
1216   Вызывает EnhancedInputSubsystemInterface->InjectInputForAction( Action, RawValue, Modifiers, Triggers)
```

<a id="sym-916208"></a>

## UVCamComponent::InjectInputVectorForAction

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1220 · function

```
void UVCamComponent::InjectInputVectorForAction(const UInputAction * Action,FVector Value,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

AST · строки 1220–1226

```
1222 Если (IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetInputVCamSubsystem())
1224   Вызывает EnhancedInputSubsystemInterface->InjectInputVectorForAction(Action, Value, Modifiers, Triggers)
```

<a id="sym-916209"></a>

## UVCamComponent::ApplyInputProfile

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1228 · function

```
void UVCamComponent::ApplyInputProfile()
```

AST с фрагментами · строки 1228–1297

```
1230 Объявляет — IEnhancedInputSubsystemInterface* EnhancedInputSubsystemInterface = GetInputVCamSubsystem();
1231 Объявляет — UEnhancedInputUserSettings* Settings = EnhancedInputSubsystemInterface ? EnhancedInputSubsystemInterface->GetUserSettings() : nullptr;
1232 Объявляет — UEnhancedPlayerMappableKeyProfile* KeyProfile = Settings ? Settings->GetActiveKeyProfile() : nullptr;
1233 Если (!Settings || !KeyProfile)
1235   Завершает вызов без значения
1238 Ветка препроцессора — #if WITH_EDITOR
1241   Объявляет — ITransaction* UndoState = GUndo;
1242   Записывает в GUndo значение nullptr
1243   Операция — ON_SCOPE_EXIT{ GUndo = UndoState; }
1248 Объявляет — const TSet<TObjectPtr<const UInputMappingContext>> CopyOfRegisteredInputs = Settings->GetRegisteredInputMappingContexts();
1249 Вызывает Algo::ForEach(CopyOfRegisteredInputs, [Settings](const TObjectPtr<const UInputMappingContext>& Context){ Settings->UnregisterInputMappingContext(Context.Get()); })
1250 Вызывает Algo::ForEach(AppliedInputContexts, [Settings](const TObjectPtr<const UInputMappingContext>& Context){ Settings->RegisterInputMappingContext(Context.Get()); })
1253 Объявляет — FGameplayTagContainer FailureReason;
1254 Вызывает Settings->ResetKeyProfileIdToDefault(Settings->GetActiveKeyProfileId(), FailureReason)
1257 Перебор — for (const TPair<FName, FKey>& MappableKeyOverride : InputProfile.MappableKeyOverrides)
1259   Объявляет — const FName& MappingName = MappableKeyOverride.Key;
1260   Объявляет — const FKey& NewKey = MappableKeyOverride.Value;
1263   Если (MappingName == NAME_None)
1265     Переходит к следующей итерации — continue;
1268   Объявляет — FMapPlayerKeyArgs Args {};
1269   Записывает в Args.MappingName значение MappingName
1270   Записывает в Args.NewKey значение NewKey
1271   Записывает в Args.Slot значение EPlayerMappableKeySlot::First
1273   Объявляет — const FPlayerKeyMapping* Mapping = KeyProfile->FindKeyMapping(Args);
1274   Объявляет — const bool bResetToDefault = Mapping && Mapping->GetDefaultKey() == NewKey;
1276   Вызывает FailureReason.Reset()
1277   Если (bResetToDefault)
1279     Вызывает Settings->UnMapPlayerKey(Args, FailureReason)
1281   Иначе
1283     Вызывает Settings->MapPlayerKey(Args, FailureReason)
1286   Вызывает UE_CLOGF(!FailureReason.IsEmpty(), LogVCamComponent, Warning, "Failed to map %ls. Possible Reasons: " "1. The input action is currently not registered: check whether your modifier has registered your input action." "2. Settings class is incorrectly specified for the input action. Go into the InputMappingContext, set SettingBehavior to OverrideSettings, specify a PlayerMappableKeySettings, and set the Name to the entry.", *MappingName.ToString() )
1293 Объявляет — FModifyContextOptions Options;
1294 Записывает в Options.bForceImmediately значение true
1296 Вызывает EnhancedInputSubsystemInterface->RequestRebuildControlMappings(Options, EInputMappingRebuildType::RebuildWithFlush)
```

<a id="sym-916210"></a>

## UVCamComponent::ApplyInputProfile::__anon1b181f0f0d02

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1249 · function

```
UVCamComponent::ApplyInputProfile::__anon1b181f0f0d02(const TObjectPtr<const UInputMappingContext>& Context)
```

Лямбда AST · строки 1249–1249

```
1249 Захват лямбды — [Settings]
1249 Вызывает Settings->UnregisterInputMappingContext(Context.Get())
```

<a id="sym-916211"></a>

## UVCamComponent::ApplyInputProfile::__anon1b181f0f0e02

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1250 · function

```
UVCamComponent::ApplyInputProfile::__anon1b181f0f0e02(const TObjectPtr<const UInputMappingContext>& Context)
```

Лямбда AST · строки 1250–1250

```
1250 Захват лямбды — [Settings]
1250 Вызывает Settings->RegisterInputMappingContext(Context.Get())
```

<a id="sym-916212"></a>

## UVCamComponent::SetupVCamSystemsIfNeeded

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1299 · function

```
void UVCamComponent::SetupVCamSystemsIfNeeded()
```

AST · строки 1299–1366

```
1301 Если (UE::VCamCore::CanInitVCamInstance(this))
1303   Если (!InputComponent)
1305     Объявляет — UClass* InputComponentClass = UInputSettings::GetDefaultInputComponentClass();
1310     Записывает в InputComponent значение FindObject<UInputComponent>(this, TEXT("VCamInput0"))
1311     Если (!InputComponent)
1313       Записывает в InputComponent значение Cast<UInputComponent>(NewObject<UInputComponent>(this, InputComponentClass, TEXT("VCamInput0"), RF_Transient))
1318   Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
1320   Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
1322     Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
1323     Если (!LiveLinkClient.OnLiveLinkTicked().IsBoundToObject(this))
1325       Вызывает LiveLinkClient.OnLiveLinkTicked().AddUObject(this, &UVCamComponent::Update)
1328   Иначе
1330     Вызывает UE_LOGF(LogVCamComponent, Error, "LiveLink is not available. Some VCamCore features may not work as expected")
1333   Ветка препроцессора — #if WITH_EDITOR
1335     Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")) ; LevelEditorModule && !LevelEditorModule->OnMapChanged().IsBoundToObject(this))
1338       Вызывает LevelEditorModule->OnMapChanged().AddUObject(this, &UVCamComponent::OnMapChanged)
1342     Если (!FEditorDelegates::BeginPIE.IsBoundToObject(this))
1344       Вызывает FEditorDelegates::BeginPIE.AddUObject(this, &UVCamComponent::OnBeginPIE)
1346     Если (!FEditorDelegates::EndPIE.IsBoundToObject(this))
1348       Вызывает FEditorDelegates::EndPIE.AddUObject(this, &UVCamComponent::OnEndPIE)
1350     Если (!FEditorDelegates::PreSaveWorldWithContext.IsBoundToObject(this))
1352       Вызывает FEditorDelegates::PreSaveWorldWithContext.AddUObject(this, &UVCamComponent::OnPreSaveWorld)
1354     Если (!FEditorDelegates::PostSaveWorldWithContext.IsBoundToObject(this))
1356       Вызывает FEditorDelegates::PostSaveWorldWithContext.AddUObject(this, &UVCamComponent::OnPostSaveWorld)
1359     Вызывает MultiUserStartup()
1360     Если (!FCoreUObjectDelegates::OnObjectsReplaced.IsBoundToObject(this))
1362       Вызывает FCoreUObjectDelegates::OnObjectsReplaced.AddUObject(this, &UVCamComponent::HandleObjectReplaced)
```

<a id="sym-916213"></a>

## UVCamComponent::CleanupRegisteredDelegates

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1368 · function

```
void UVCamComponent::CleanupRegisteredDelegates()
```

AST · строки 1368–1392

```
1370 Объявляет — IModularFeatures& ModularFeatures = IModularFeatures::Get();
1371 Если (ModularFeatures.IsModularFeatureAvailable(ILiveLinkClient::ModularFeatureName))
1373   Объявляет — ILiveLinkClient& LiveLinkClient = ModularFeatures.GetModularFeature<ILiveLinkClient>(ILiveLinkClient::ModularFeatureName);
1374   Вызывает LiveLinkClient.OnLiveLinkTicked().RemoveAll(this)
1377 Ветка препроцессора — #if WITH_EDITOR
1379   Если (FLevelEditorModule* LevelEditorModule = FModuleManager::GetModulePtr<FLevelEditorModule>(TEXT("LevelEditor")))
1381     Вызывает LevelEditorModule->OnMapChanged().RemoveAll(this)
1384   Вызывает FEditorDelegates::BeginPIE.RemoveAll(this)
1385   Вызывает FEditorDelegates::EndPIE.RemoveAll(this)
1386   Вызывает FEditorDelegates::PreSaveWorldWithContext.RemoveAll(this)
1387   Вызывает FEditorDelegates::PostSaveWorldWithContext.RemoveAll(this)
1389   Вызывает MultiUserShutdown()
1390   Вызывает FCoreUObjectDelegates::OnObjectsReplaced.RemoveAll(this)
```

<a id="sym-916214"></a>

## UVCamComponent::EnsureInitializedIfAllowed

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1394 · function

```
void UVCamComponent::EnsureInitializedIfAllowed()
```

AST · строки 1394–1400

```
1396 Если (!IsInitialized() && bEnabled)
1398   Вызывает Initialize()
```

<a id="sym-916215"></a>

## UVCamComponent::Initialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1402 · function

```
void UVCamComponent::Initialize()
```

AST · строки 1402–1428

```
1404 Если (!UE::VCamCore::CanInitVCamInstance(this))
1406   Завершает вызов без значения
1409 Записывает в bIsInitialized значение true
1412 Вызывает SubsystemCollection.Initialize(this)
1413 Вызывает RegisterInputComponent()
1416 Объявляет — UE::VCamCore::FVCamCoreModule& VCamModule = UE::VCamCore::FVCamCoreModule::Get();
1418 Вызывает VCamModule.GetViewportManager().RegisterVCamComponent(*this)
1420 Вызывает VCamModule.GetDeferredCleanup().OnInitializeVCam(*this)
1423 Вызывает InitModifiers()
1425 Вызывает ApplyInputProfile()
1427 Вызывает InitOutputProviders()
```

<a id="sym-916216"></a>

## UVCamComponent::InitModifiers

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1430 · function

```
void UVCamComponent::InitModifiers()
```

AST с фрагментами · строки 1430–1457

```
1432 Если (bHasInitedModifiers || !ShouldEvaluateModifierStack() || !CanUpdate())
1434   Завершает вызов без значения
1439 Объявляет — const bool bIsRunningConstructionScript = GetWorld()->bIsRunningConstructionScript;
1440 Записывает в GetWorld()->bIsRunningConstructionScript значение false
1441 Операция — ON_SCOPE_EXIT{ GetWorld()->bIsRunningConstructionScript = bIsRunningConstructionScript; }
1443 Записывает в bHasInitedModifiers значение true
1444 Перебор — for (FModifierStackEntry& ModifierStackEntry : ModifierStack)
1446   Если (UVCamModifier* Modifier = ModifierStackEntry.GeneratedModifier ; IsValid(Modifier) && ModifierStackEntry.bEnabled && !Modifier->IsInitialized())
1451     Вызывает UE::VCamCore::ModifyAndMarkTransactional(Modifier)
1453     Вызывает Modifier->Initialize(ModifierContext, InputComponent)
1454     Вызывает AddInputMappingContext(Modifier)
```

<a id="sym-916217"></a>

## UVCamComponent::InitOutputProviders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1459 · function

```
void UVCamComponent::InitOutputProviders()
```

AST · строки 1459–1478

```
1461 Если (bHasInitedOutputProviders || !ShouldEvaluateModifierStack() || !CanUpdate() || !ShouldUpdateOutputProviders())
1463   Завершает вызов без значения
1466 Записывает в bHasInitedOutputProviders значение true
1467 Перебор — for (UVCamOutputProviderBase* Provider : OutputProviders)
1469   Если (IsValid(Provider))
1473     Вызывает UE::VCamCore::ModifyAndMarkTransactional(Provider)
1475     Вызывает Provider->Initialize()
```

<a id="sym-916218"></a>

## UVCamComponent::Deinitialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1480 · function

```
void UVCamComponent::Deinitialize()
```

AST · строки 1480–1515

```
1482 Если (!IsInitialized())
1484   Завершает вызов без значения
1486 Записывает в bIsInitialized значение false
1487 Записывает в bHasInitedModifiers значение false
1488 Записывает в bHasInitedOutputProviders значение false
1490 Перебор — for (UVCamOutputProviderBase* Provider : OutputProviders)
1492   Если (IsValid(Provider) && Provider->IsInitialized())
1494     Вызывает Provider->Deinitialize()
1498 Перебор — for (FModifierStackEntry& ModifierEntry : ModifierStack)
1500   Объявляет — UVCamModifier* Modifier = ModifierEntry.GeneratedModifier;
1501   Если (IsValid(Modifier) && Modifier->IsInitialized())
1503     Вызывает Modifier->Deinitialize()
1507 Объявляет — UE::VCamCore::FVCamCoreModule& VCamModule = UE::VCamCore::FVCamCoreModule::Get();
1509 Вызывает VCamModule.GetViewportManager().UnregisterVCamComponent(*this)
1511 Вызывает VCamModule.GetDeferredCleanup().OnDeinitializeVCam(*this)
1513 Вызывает UnregisterInputComponent()
1514 Вызывает SubsystemCollection.Deinitialize()
```

<a id="sym-916219"></a>

## UVCamComponent::ReinitializeInput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1517 · function

```
void UVCamComponent::ReinitializeInput(TArray<TObjectPtr<UInputMappingContext>> InputContextsToReapply)
```

AST · строки 1517–1536

```
1520 Вызывает checkfSlow(GIsReconstructingBlueprintInstances, TEXT("This function was designed to be run for re-applying component instance data!"))
1524 Если (bIsInitialized && UE::VCamCore::CanInitVCamInstance(this))
1527   Вызывает SubsystemCollection.Deinitialize()
1529   Вызывает SubsystemCollection.Initialize(this)
1530   Вызывает RegisterInputComponent()
1533   Записывает в AppliedInputContexts значение MoveTemp(InputContextsToReapply)
1534   Вызывает ApplyInputProfile()
```

<a id="sym-916220"></a>

## UVCamComponent::SyncInputSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1538 · function

```
void UVCamComponent::SyncInputSettings()
```

AST · строки 1538–1544

```
1540 Если (UInputVCamSubsystem* InputSubsystem = GetInputVCamSubsystem())
1542   Вызывает SetInputDeviceSettings(InputDeviceSettings)
```

<a id="sym-916221"></a>

## UVCamComponent::TickModifierStack

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1546 · function

```
void UVCamComponent::TickModifierStack(const float DeltaTime)
```

AST · строки 1546–1572

```
1548 Объявляет — UCineCameraComponent* CameraComponent = GetTargetCamera();
1549 Вызывает check(CameraComponent)
1551 Перебор — for (FModifierStackEntry& ModifierStackEntry : ModifierStack)
1553   Если (UVCamModifier* Modifier = ModifierStackEntry.GeneratedModifier; IsValid(Modifier))
1555     Если (ModifierStackEntry.bEnabled)
1557       Если (!Modifier->IsInitialized())
1559         Вызывает Modifier->Initialize(ModifierContext, InputComponent)
1560         Вызывает AddInputMappingContext(Modifier)
1563       Вызывает Modifier->Apply(ModifierContext, CameraComponent, DeltaTime)
1565     Иначе
1565       Если (Modifier->IsInitialized())
1568         Вызывает Modifier->Deinitialize()
```

<a id="sym-916222"></a>

## UVCamComponent::TickOutputProviders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1574 · function

```
void UVCamComponent::TickOutputProviders(float DeltaTime)
```

AST · строки 1574–1589

```
1576 Перебор — for (UVCamOutputProviderBase* Provider : OutputProviders)
1578   Если (Provider)
1581     Если (!Provider->IsInitialized())
1583       Вызывает Provider->Initialize()
1586     Вызывает Provider->Tick(DeltaTime)
```

<a id="sym-916223"></a>

## UVCamComponent::TickSubsystems

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1591 · function

```
void UVCamComponent::TickSubsystems(float DeltaTime)
```

AST · строки 1591–1596

```
1593 Вызывает SubsystemCollection.ForEachSubsystem([DeltaTime](UVCamSubsystem* Subsystem){ Subsystem->OnUpdate(DeltaTime); })
```

<a id="sym-916224"></a>

## UVCamComponent::TickSubsystems::__anon1b181f0f0f02

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1593 · function

```
UVCamComponent::TickSubsystems::__anon1b181f0f0f02(UVCamSubsystem* Subsystem)
```

Лямбда AST · строки 1593–1595

```
1593 Захват лямбды — [DeltaTime]
1594 Вызывает Subsystem->OnUpdate(DeltaTime)
```

<a id="sym-916225"></a>

## UVCamComponent::CopyLiveLinkDataToCamera

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1598 · function

```
void UVCamComponent::CopyLiveLinkDataToCamera(const FLiveLinkCameraBlueprintData & LiveLinkData,UCineCameraComponent * CameraComponent)
```

AST · строки 1598–1618

```
1600 Объявляет — const FLiveLinkCameraStaticData& StaticData = LiveLinkData.StaticData;
1601 Объявляет — const FLiveLinkCameraFrameData& FrameData = LiveLinkData.FrameData;
1603 Если (CameraComponent)
1605   Если (StaticData.bIsFieldOfViewSupported)
1605     Вызывает CameraComponent->SetFieldOfView(FrameData.FieldOfView)
1606   Если (StaticData.bIsAspectRatioSupported)
1606     Вызывает CameraComponent->SetAspectRatio(FrameData.AspectRatio)
1607   Если (StaticData.bIsProjectionModeSupported)
1607     Вызывает CameraComponent->SetProjectionMode(FrameData.ProjectionMode == ELiveLinkCameraProjectionMode::Perspective ? ECameraProjectionMode::Perspective : ECameraProjectionMode::Orthographic)
1609   Если (StaticData.bIsFocalLengthSupported)
1609     Записывает в CameraComponent->CurrentFocalLength значение FrameData.FocalLength
1610   Если (StaticData.bIsApertureSupported)
1610     Записывает в CameraComponent->CurrentAperture значение FrameData.Aperture
1611   Если (StaticData.FilmBackWidth > 0.0f)
1611     Записывает в CameraComponent->Filmback.SensorWidth значение StaticData.FilmBackWidth
1612   Если (StaticData.FilmBackHeight > 0.0f)
1612     Записывает в CameraComponent->Filmback.SensorHeight значение StaticData.FilmBackHeight
1613   Если (StaticData.bIsFocusDistanceSupported)
1613     Записывает в CameraComponent->FocusSettings.ManualFocusDistance значение FrameData.FocusDistance
1616   Вызывает CameraComponent->SetRelativeTransform(FrameData.Transform)
```

<a id="sym-916226"></a>

## UVCamComponent::GetDeltaTime

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1620 · function

```
float UVCamComponent::GetDeltaTime()
```

AST · строки 1620–1632

```
1622 Объявляет — float DeltaTime = 0.f;
1623 Объявляет — const double CurrentEvaluationTime = FPlatformTime::Seconds();
1625 Если (LastEvaluationTime >= 0.0)
1627   Записывает в DeltaTime значение CurrentEvaluationTime - LastEvaluationTime
1630 Записывает в LastEvaluationTime значение CurrentEvaluationTime
1631 Возвращает DeltaTime
```

<a id="sym-916227"></a>

## UVCamComponent::DestroyOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1634 · function

```
void UVCamComponent::DestroyOutputProvider(UVCamOutputProviderBase * Provider)
```

AST · строки 1634–1640

```
1636 Если (Provider)
1638   Вызывает Provider->Deinitialize()
```

<a id="sym-916228"></a>

## UVCamComponent::ValidateModifierStack

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1642 · function

```
void UVCamComponent::ValidateModifierStack(const FString BaseName)
```

AST · строки 1642–1711

```
1644 Объявляет — int32 ModifiedStackIndex;
1645 Объявляет — bool bIsNewEntry;
1647 Вызывает FindModifiedStackEntry(ModifiedStackIndex, bIsNewEntry)
1650 Если (ModifiedStackIndex == INDEX_NONE)
1652   Завершает вызов без значения
1656 Если (bIsNewEntry)
1659   Объявляет — int32 DuplicatedCount = 1;
1660   Объявляет — FString UniqueName = BaseName;
1662   Цикл с условием — while (DoesNameExistInSavedStack(FName(*UniqueName)))
1664     Записывает в UniqueName значение BaseName + FString::FromInt(DuplicatedCount++)
1667   Записывает в ModifierStack[ModifiedStackIndex].Name значение FName(*UniqueName)
1670 Иначе
1672   Объявляет — FName NewModifierName = ModifierStack[ModifiedStackIndex].Name;
1675   Объявляет — bool bIsDuplicate = false;
1676   Цикл — for (int32 ModifierIndex = 0; ModifierIndex < ModifierStack.Num(); ++ModifierIndex)
1679     Если (ModifierIndex == ModifiedStackIndex)
1681       Переходит к следующей итерации — continue;
1684     Если (ModifierStack[ModifierIndex].Name.IsEqual(NewModifierName))
1686       Записывает в bIsDuplicate значение true
1687       Выходит из ближайшего цикла или switch — break;
1692   Если (bIsDuplicate)
1694     Записывает в ModifierStack[ModifiedStackIndex].Name значение SavedModifierStack[ModifiedStackIndex].Name
1697     Вызывает UE_LOGF(LogVCamComponent, Warning, "Unable to set Modifier Name to \"%ls\" as it is already in use. Resetting Name to previous value \"%ls\"", *NewModifierName.ToString(), *SavedModifierStack[ModifiedStackIndex].Name.ToString())
1703   Объявляет — UVCamModifier* OldModifier = SavedModifierStack[ModifiedStackIndex].GeneratedModifier;
1704   Объявляет — const UVCamModifier* NewModifier = ModifierStack[ModifiedStackIndex].GeneratedModifier;
1705   Если (OldModifier != NewModifier && IsValid(OldModifier))
1707     Вызывает OldModifier->Deinitialize()
```

<a id="sym-916229"></a>

## UVCamComponent::DoesNameExistInSavedStack

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1713 · function

```
bool UVCamComponent::DoesNameExistInSavedStack(const FName InName) const
```

AST · строки 1713–1720

```
1715 Возвращает SavedModifierStack.ContainsByPredicate([InName](const FModifierStackEntry& StackEntry) { return StackEntry.Name.IsEqual(InName); } )
```

<a id="sym-916230"></a>

## UVCamComponent::DoesNameExistInSavedStack::__anon1b181f0f1002

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1716 · function

```
UVCamComponent::DoesNameExistInSavedStack::__anon1b181f0f1002(const FModifierStackEntry& StackEntry)
```

Лямбда AST · строки 1716–1718

```
1715 Захват лямбды — [InName]
1717 Возвращает StackEntry.Name.IsEqual(InName)
```

<a id="sym-916231"></a>

## UVCamComponent::FindModifiedStackEntry

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1722 · function

```
void UVCamComponent::FindModifiedStackEntry(int32 & ModifiedStackIndex,bool & bIsNewEntry) const
```

AST · строки 1722–1755

```
1724 Записывает в ModifiedStackIndex значение INDEX_NONE
1725 Записывает в bIsNewEntry значение false
1728 Если (ModifierStack.Num() < SavedModifierStack.Num())
1731   Завершает вызов без значения
1734 Иначе
1734   Если (ModifierStack.Num() > SavedModifierStack.Num())
1736     Записывает в bIsNewEntry значение true
1740 Цикл — for (int32 i = 0; i < SavedModifierStack.Num(); i++)
1742   Если (SavedModifierStack[i] != ModifierStack[i])
1744     Записывает в ModifiedStackIndex значение i
1745     Выходит из ближайшего цикла или switch — break;
1750 Если (ModifiedStackIndex == INDEX_NONE)
1752   Записывает в ModifiedStackIndex значение ModifierStack.Num() - 1
```

<a id="sym-916232"></a>

## UVCamComponent::OnMapChanged

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1759 · function

```
void UVCamComponent::OnMapChanged(UWorld * World,EMapChangeType ChangeType)
```

AST · строки 1759–1766

```
1761 Объявляет — UWorld* ComponentWorld = GetWorld();
1762 Если (World == ComponentWorld && ChangeType == EMapChangeType::TearDownWorld)
1764   Вызывает OnComponentDestroyed(true)
```

<a id="sym-916233"></a>

## UVCamComponent::OnBeginPIE

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1768 · function

```
void UVCamComponent::OnBeginPIE(const bool bInIsSimulating)
```

AST · строки 1768–1783

```
1770 Объявляет — UWorld* World = GetWorld();
1771 Если (World && World->WorldType == EWorldType::Editor && IsInitialized())
1773   Записывает в PIEMode значение IsInitialized() ? EPIEState::WasInitializedBeforePIE : EPIEState::WasNotInitializedBeforePIE
1781   Вызывает Deinitialize()
```

<a id="sym-916234"></a>

## UVCamComponent::OnEndPIE

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1785 · function

```
void UVCamComponent::OnEndPIE(const bool bInIsSimulating)
```

AST · строки 1785–1815

```
1787 Объявляет — UWorld* World = GetWorld();
1788 Если (!World)
1790   Завершает вызов без значения
1794 Если (World->WorldType != EWorldType::Editor)
1796   Завершает вызов без значения
1800 Если (PIEMode == EPIEState::WasInitializedBeforePIE)
1804   Вызывает UE::VCamCore::ExecuteNextTick(this, [this] { // The flag is updated next tick because otherwise OnUpdate might call EnsureInitialized too early PIEMode = EPIEState::Normal; Initialize(); })
1811 Иначе
1813   Записывает в PIEMode значение EPIEState::Normal
```

<a id="sym-916235"></a>

## UVCamComponent::OnEndPIE::__anon1b181f0f1102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1805 · function

```
UVCamComponent::OnEndPIE::__anon1b181f0f1102
```

Лямбда AST · строки 1805–1809

```
1804 Захват лямбды — [this]
1807 Записывает в PIEMode значение EPIEState::Normal
1808 Вызывает Initialize()
```

<a id="sym-916236"></a>

## UVCamComponent::SessionStartup

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1817 · function

```
void UVCamComponent::SessionStartup(TSharedRef<IConcertClientSession> InSession)
```

AST · строки 1817–1823

```
1819 Записывает в WeakSession значение InSession
1821 Вызывает InSession->RegisterCustomEventHandler<FMultiUserVCamCameraComponentEvent>(this, &UVCamComponent::HandleCameraComponentEventData)
1822 Записывает в PreviousUpdateTime значение FPlatformTime::Seconds()
```

<a id="sym-916237"></a>

## UVCamComponent::SessionShutdown

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1825 · function

```
void UVCamComponent::SessionShutdown(TSharedRef<IConcertClientSession>)
```

AST · строки 1825–1841

```
1827 Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
1828 Если (Session.IsValid())
1830   Вызывает Session->UnregisterCustomEventHandler<FMultiUserVCamCameraComponentEvent>(this)
1831   Перебор — for (UVCamOutputProviderBase* Provider : OutputProviders)
1833     Если (IsValid(Provider))
1835       Вызывает Provider->RestoreOutput()
1840 Вызывает WeakSession.Reset()
```

<a id="sym-916238"></a>

## UVCamComponent::GetNameForMultiUser

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1843 · function

```
FString UVCamComponent::GetNameForMultiUser() const
```

AST · строки 1843–1846

```
1845 Возвращает GetOwner()->GetPathName()
```

<a id="sym-916239"></a>

## UVCamComponent::HandleCameraComponentEventData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1848 · function

```
void UVCamComponent::HandleCameraComponentEventData(const FConcertSessionContext & InEventContext,const FMultiUserVCamCameraComponentEvent & InEvent)
```

AST · строки 1848–1870

```
1850 Если (InEvent.TrackingName == GetNameForMultiUser())
1855   Если (!IsCameraInVPRole())
1857     Вызывает InEvent.CameraData.ApplyTo(GetOwner(), GetTargetCamera())
1858     Если (bDisableOutputOnMultiUserReceiver)
1860       Перебор — for (UVCamOutputProviderBase* Provider : OutputProviders)
1862         Если (IsValid(Provider))
1864           Вызывает Provider->SuspendOutput()
```

<a id="sym-916240"></a>

## UVCamComponent::MultiUserStartup

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1872 · function

```
void UVCamComponent::MultiUserStartup()
```

AST · строки 1872–1894

```
1874 Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
1876   Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
1879   Если (!OnSessionStartupHandle.IsValid())
1881     Записывает в OnSessionStartupHandle значение ConcertClient->OnSessionStartup().AddUObject(this, &UVCamComponent::SessionStartup)
1883   Если (!OnSessionShutdownHandle.IsValid())
1885     Записывает в OnSessionShutdownHandle значение ConcertClient->OnSessionShutdown().AddUObject(this, &UVCamComponent::SessionShutdown)
1888   Объявляет — TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession();
1889   Если (ConcertClientSession.IsValid())
1891     Вызывает SessionStartup(ConcertClientSession.ToSharedRef())
```

<a id="sym-916241"></a>

## UVCamComponent::MultiUserShutdown

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1895 · function

```
void UVCamComponent::MultiUserShutdown()
```

AST · строки 1895–1916

```
1897 Если (IMultiUserClientModule::IsAvailable())
1899   Если (TSharedPtr<IConcertSyncClient> ConcertSyncClient = IMultiUserClientModule::Get().GetClient())
1901     Объявляет — IConcertClientRef ConcertClient = ConcertSyncClient->GetConcertClient();
1903     Объявляет — TSharedPtr<IConcertClientSession> ConcertClientSession = ConcertClient->GetCurrentSession();
1904     Если (ConcertClientSession.IsValid())
1906       Вызывает SessionShutdown(ConcertClientSession.ToSharedRef())
1909     Вызывает ConcertClient->OnSessionStartup().Remove(OnSessionStartupHandle)
1910     Вызывает OnSessionStartupHandle.Reset()
1912     Вызывает ConcertClient->OnSessionShutdown().Remove(OnSessionShutdownHandle)
1913     Вызывает OnSessionShutdownHandle.Reset()
```

<a id="sym-916242"></a>

## UVCamComponent::SendCameraDataViaMultiUser

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1920 · function

```
void UVCamComponent::SendCameraDataViaMultiUser()
```

AST · строки 1920–1947

```
1922 Если (!IsCameraInVPRole())
1924   Завершает вызов без значения
1926 Ветка препроцессора — #if WITH_EDITOR
1928   Объявляет — const double LocationUpdateFrequencySeconds = UpdateFrequencyMs / 1000.0;
1929   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
1931   Объявляет — double DeltaTime = CurrentTime - PreviousUpdateTime;
1932   Обновляет SecondsSinceLastLocationUpdate операцией += с DeltaTime
1934   Если (SecondsSinceLastLocationUpdate >= LocationUpdateFrequencySeconds)
1936     Объявляет — TSharedPtr<IConcertClientSession> Session = WeakSession.Pin();
1937     Если (Session.IsValid())
1939       Объявляет — TArray<FGuid> ClientIds = Session->GetSessionClientEndpointIds();
1940       Объявляет — FMultiUserVCamCameraComponentEvent CameraEvent{GetNameForMultiUser(),{GetOwner(),GetTargetCamera()}};
1941       Вызывает Session->SendCustomEvent(CameraEvent, ClientIds, EConcertMessageFlags::None)
1943     Записывает в SecondsSinceLastLocationUpdate значение 0
1945   Записывает в PreviousUpdateTime значение CurrentTime
```

<a id="sym-916243"></a>

## UVCamComponent::ShouldUpdateOutputProviders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1949 · function

```
bool UVCamComponent::ShouldUpdateOutputProviders() const
```

AST · строки 1949–1956

```
1955 Возвращает ShouldEvaluateModifierStack() || !bDisableOutputOnMultiUserReceiver
```

<a id="sym-916244"></a>

## UVCamComponent::ShouldEvaluateModifierStack

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1958 · function

```
bool UVCamComponent::ShouldEvaluateModifierStack() const
```

AST · строки 1958–1961

```
1960 Возвращает !IsMultiUserSession() || IsCameraInVPRole()
```

<a id="sym-916245"></a>

## UVCamComponent::IsMultiUserSession

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1963 · function

```
bool UVCamComponent::IsMultiUserSession() const
```

AST · строки 1963–1970

```
1965 Ветка препроцессора — #if WITH_EDITOR
1966   Возвращает WeakSession.IsValid()
1967   Ветка препроцессора — #else
1968     Возвращает false
```

<a id="sym-916246"></a>

## UVCamComponent::IsCameraInVPRole

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1972 · function

```
bool UVCamComponent::IsCameraInVPRole() const
```

AST · строки 1972–1982

```
1974 Ветка препроцессора — #if WITH_EDITOR
1977   Объявляет — UVirtualProductionRolesSubsystem* VPRolesSubsystem = GEngine->GetEngineSubsystem<UVirtualProductionRolesSubsystem>();
1978   Возвращает !Role.IsValid() || (VPRolesSubsystem && VPRolesSubsystem->HasActiveRole(Role))
1979   Ветка препроцессора — #else
1980     Возвращает true
```

<a id="sym-916247"></a>

## UVCamComponent::HandleObjectReplaced

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 1984 · function

```
void UVCamComponent::HandleObjectReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

AST · строки 1984–2001

```
1986 Перебор — for (const TPair<UObject*, UObject*>& ReplacementPair : ReplacementMap)
1988   Объявляет — UObject* FromObject = ReplacementPair.Key;
1989   Объявляет — UObject* ToObject = ReplacementPair.Value;
1991   Если (ToObject == this)
1993     Если (UVCamComponent* OldComponent = Cast<UVCamComponent>(FromObject))
1995       Вызывает OldComponent->NotifyComponentWasReplaced(this)
1998     Вызывает OnComponentReplaced.Broadcast(this)
```

<a id="sym-916248"></a>

## UVCamComponent::NotifyComponentWasReplaced

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 2003 · function

```
void UVCamComponent::NotifyComponentWasReplaced(UVCamComponent * ReplacementComponent)
```

AST · строки 2003–2038

```
2005 Вызывает check(ReplacementComponent)
2008 Записывает в ReplacementComponent->OnComponentReplaced значение OnComponentReplaced
2009 Вызывает OnComponentReplaced.Clear()
2012 Объявляет — const bool bIsBlueprintCreatedComponent = CreationMethod == EComponentCreationMethod::SimpleConstructionScript || CreationMethod == EComponentCreationMethod::UserConstructionScript;
2013 Если (!bIsBlueprintCreatedComponent || !GIsReconstructingBlueprintInstances)
2015   Объявляет — const bool bWasEnabled = bEnabled;
2017   Если (bEnabled)
2019     Вызывает SetEnabled(false)
2025   Объявляет — const bool bNeedsToStartupOutputProviders = bWasEnabled && ReplacementComponent->IsEnabled();
2026   Если (bNeedsToStartupOutputProviders)
2028     Операция — ReplacementComponent->SetupVCamSystemsIfNeeded(), ReplacementComponent->SetEnabled(false)
2030     Вызывает ReplacementComponent->SetEnabled(true)
2036 Записывает в ReplacementComponent->InputProfile значение InputProfile
2037 Вызывает ReplacementComponent->ApplyInputProfile()
```

<a id="sym-916249"></a>

## UVCamComponent::RegisterInputComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 2040 · function

```
void UVCamComponent::RegisterInputComponent()
```

AST · строки 2040–2049

```
2043 Вызывает UnregisterInputComponent()
2045 Если (UInputVCamSubsystem* InputSubsystem = GetInputVCamSubsystem())
2047   Вызывает InputSubsystem->PushInputComponent(InputComponent)
```

<a id="sym-916250"></a>

## UVCamComponent::UnregisterInputComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 2051 · function

```
void UVCamComponent::UnregisterInputComponent()
```

AST · строки 2051–2063

```
2053 Если (UInputVCamSubsystem* InputSubsystem = GetInputVCamSubsystem() // InputComponent is nulled by GC when exiting the engine ; InputComponent && InputSubsystem)
2059   Вызывает InputSubsystem->PopInputComponent(InputComponent)
2062 Вызывает AppliedInputContexts.Reset()
```

<a id="sym-916251"></a>

## UVCamComponent::RefreshInitializationState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 2065 · function

```
void UVCamComponent::RefreshInitializationState()
```

AST · строки 2065–2075

```
2067 Если (!IsInitialized() && bEnabled)
2069   Вызывает SetEnabled(true)
2071 Иначе
2071   Если (IsInitialized() && !bEnabled)
2073     Вызывает SetEnabled(false)
```

<a id="sym-916252"></a>

## UVCamComponent::OnPreSaveWorld

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 2079 · function

```
void UVCamComponent::OnPreSaveWorld(UWorld * World,FObjectPreSaveContext ObjectPreSaveContext)
```

Передаёт управление RemoveAssetUserData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2079–2082

```
2081 Вызывает RemoveAssetUserData()
```

<a id="sym-916253"></a>

## UVCamComponent::OnPostSaveWorld

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 2084 · function

```
void UVCamComponent::OnPostSaveWorld(UWorld * World,FObjectPostSaveContext ObjectPostSaveContext)
```

Передаёт управление AddAssetUserDataConditionally без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 2084–2087

```
2086 Вызывает AddAssetUserDataConditionally()
```

<a id="sym-916254"></a>

## UVCamComponent::AddAssetUserDataConditionally

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 2089 · function

```
void UVCamComponent::AddAssetUserDataConditionally()
```

AST · строки 2089–2098

```
2091 Если (UE::VCamCore::CanInitVCamInstance(this) && UE::VCamCore::IsBlueprintCreated(this) && GetAssetUserData<UVCamBlueprintAssetUserData>() == nullptr)
2095   Объявляет — UVCamBlueprintAssetUserData* UserData = NewObject<UVCamBlueprintAssetUserData>(this, NAME_None, RF_Transactional | RF_Transient);
2096   Вызывает AddAssetUserData(UserData)
```

<a id="sym-916255"></a>

## UVCamComponent::RemoveAssetUserData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 2100 · function

```
void UVCamComponent::RemoveAssetUserData()
```

AST · строки 2100–2103

```
2102 Вызывает RemoveUserDataOfClass(UVCamBlueprintAssetUserData::StaticClass())
```

<a id="sym-916256"></a>

## UVCamComponent::OnAssetUserDataPostEditUndo

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponent.cpp, строка 2104 · function

```
void UVCamComponent::OnAssetUserDataPostEditUndo()
```

AST · строки 2104–2112

```
2107 Если (!IsValid(GetOwner()))
2109   Вызывает CleanupRegisteredDelegates()
2110   Вызывает Deinitialize()
```

<a id="sym-916257"></a>

## FVCamComponentInstanceData::FVCamComponentInstanceData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponentInstanceData.cpp, строка 8 · function

```
FVCamComponentInstanceData::FVCamComponentInstanceData(const UVCamComponent * SourceComponent)
```

AST · строки 8–25

```
9 Инициализирует — : FSceneComponentInstanceData(SourceComponent) , bWasInitialized(SourceComponent->bIsInitialized) , bWereModifiersInitialized(SourceComponent->bHasInitedModifiers) , bWereOutputProvidersInitialized(SourceComponent->bHasInitedOutputProviders)
16 Объявляет — const bool bIsBlueprintCreatedComponent = SourceComponent->CreationMethod == EComponentCreationMethod::SimpleConstructionScript || SourceComponent->CreationMethod == EComponentCreationMethod::UserConstructionScript;
18 Если (bIsBlueprintCreatedComponent)
20   Вызывает SourceComponent->GetAllOutputProviders(MutableView(StolenOutputProviders))
21   Записывает в StolenModifiers значение SourceComponent->GetModifierStack()
22   Записывает в AppliedInputContexts значение SourceComponent->AppliedInputContexts
23   Записывает в LiveLinkSubject значение SourceComponent->GetLiveLinkSubobject()
```

<a id="sym-916258"></a>

## FVCamComponentInstanceData::ContainsData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponentInstanceData.cpp, строка 27 · function

```
bool FVCamComponentInstanceData::ContainsData() const
```

AST · строки 27–30

```
29 Возвращает !StolenOutputProviders.IsEmpty() || !AppliedInputContexts.IsEmpty()
```

<a id="sym-916259"></a>

## FVCamComponentInstanceData::ApplyToComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponentInstanceData.cpp, строка 32 · function

```
void FVCamComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

AST · строки 32–36

```
34 Вызывает Super::ApplyToComponent(Component, CacheApplyPhase)
35 Вызывает Cast<UVCamComponent>(Component)->ApplyComponentInstanceData(*this, CacheApplyPhase)
```

<a id="sym-916260"></a>

## FVCamComponentInstanceData::AddReferencedObjects

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamComponentInstanceData.cpp, строка 38 · function

```
void FVCamComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 38–42

```
40 Вызывает Super::AddReferencedObjects(Collector)
41 Вызывает Collector.AddReferencedObjects(StolenOutputProviders)
```

<a id="sym-916261"></a>

## UE::VCamCore::FVCamCoreModule::StartupModule

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.cpp, строка 21 · function

```
void UE::VCamCore::FVCamCoreModule::StartupModule()
```

AST · строки 21–31

```
23 Вызывает RegisterSettings()
25 Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([]() { UEnhancedInputDeveloperSettings* Settings = GetMutableDefault<UEnhancedInputDeveloperSettings>(); UE_CLOGF(!Settings->bEnableUserSettings, LogVCamCore, Log, "Overriding Settings->bEnableUserSettings = true because it is required for VCam to work properly."); Settings->bEnableUserSettings = true; })
```

<a id="sym-916262"></a>

## UE::VCamCore::FVCamCoreModule::StartupModule::__anon270960850102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.cpp, строка 26 · function

```
UE::VCamCore::FVCamCoreModule::StartupModule::__anon270960850102()
```

Лямбда AST · строки 26–30

```
25 Захват лямбды — []
27 Объявляет — UEnhancedInputDeveloperSettings* Settings = GetMutableDefault<UEnhancedInputDeveloperSettings>();
28 Вызывает UE_CLOGF(!Settings->bEnableUserSettings, LogVCamCore, Log, "Overriding Settings->bEnableUserSettings = true because it is required for VCam to work properly.")
29 Записывает в Settings->bEnableUserSettings значение true
```

<a id="sym-916263"></a>

## UE::VCamCore::FVCamCoreModule::ShutdownModule

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.cpp, строка 33 · function

```
void UE::VCamCore::FVCamCoreModule::ShutdownModule()
```

AST · строки 33–37

```
35 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().RemoveAll(this)
36 Вызывает UnregisterSettings()
```

<a id="sym-916264"></a>

## UE::VCamCore::FVCamCoreModule::RegisterSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.cpp, строка 39 · function

```
void UE::VCamCore::FVCamCoreModule::RegisterSettings()
```

AST · строки 39–51

```
41 Ветка препроцессора — #if WITH_EDITOR
42   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
43   Если (SettingsModule != nullptr)
45     Объявляет — ISettingsSectionPtr SettingsSection = SettingsModule->RegisterSettings("Project", "Plugins", "VirtualCameraCore", LOCTEXT("VirtualCameraUserSettingsName", "Virtual Camera Core"), LOCTEXT("VirtualCameraUserSettingsDescription", "Configure the Virtual Camera Core settings."), GetMutableDefault<UVirtualCameraCoreUserSettings>());
```

<a id="sym-916265"></a>

## UE::VCamCore::FVCamCoreModule::UnregisterSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.cpp, строка 53 · function

```
void UE::VCamCore::FVCamCoreModule::UnregisterSettings()
```

AST · строки 53–62

```
55 Ветка препроцессора — #if WITH_EDITOR
56   Объявляет — ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings");
57   Если (SettingsModule != nullptr)
59     Вызывает SettingsModule->UnregisterSettings("Project", "Plugins", "VirtualCameraCore")
```

<a id="sym-916266"></a>

## UE::VCamCore::FVCamCoreModule::GetSnapshotSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.cpp, строка 64 · function

```
WidgetSnapshotUtils::FWidgetSnapshotSettings UE::VCamCore::FVCamCoreModule::GetSnapshotSettings() const
```

AST · строки 64–73

```
67 Объявляет — const TSet<TSubclassOf<UWidget>> AllowedWidgetClasses { UVCamWidget::StaticClass() };
68 Объявляет — const TSet<const FProperty*> AllowedProperties { UVCamWidget::StaticClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UVCamWidget, Connections)) };
69 Возвращает WidgetSnapshotUtils::FWidgetSnapshotSettings{ AllowedWidgetClasses, AllowedProperties }
```

<a id="sym-916267"></a>

## UE::VCamCore::FVCamCoreModule::Get

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.h, строка 22 · function

```
FVCamCoreModule & UE::VCamCore::FVCamCoreModule::Get()
```

Границы Ctags · строки 22–22

```
22 Возвращает FModuleManager::Get().GetModuleChecked<FVCamCoreModule>("VCamCore")
```

<a id="sym-916268"></a>

## UE::VCamCore::FVCamCoreModule::StartupModule

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.h, строка 25 · prototype

```
void UE::VCamCore::FVCamCoreModule::StartupModule()
```

[Разбор связанной реализации](symbols-0917.md#sym-916261)

Комментарий исходника

```
~ Begin IModuleInterface Interface
```

<a id="sym-916269"></a>

## UE::VCamCore::FVCamCoreModule::ShutdownModule

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.h, строка 26 · prototype

```
void UE::VCamCore::FVCamCoreModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0917.md#sym-916263)

<a id="sym-916270"></a>

## UE::VCamCore::FVCamCoreModule::OnCanActivateOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.h, строка 30 · function

```
const FUnifiedActivationDelegateContainer & UE::VCamCore::FVCamCoreModule::OnCanActivateOutputProvider() const
```

Границы Ctags · строки 30–30

```
30 Возвращает CanActivateDelegateContainer
```

<a id="sym-916271"></a>

## UE::VCamCore::FVCamCoreModule::OnCanActivateOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.h, строка 31 · function

```
FUnifiedActivationDelegateContainer & UE::VCamCore::FVCamCoreModule::OnCanActivateOutputProvider()
```

Границы Ctags · строки 31–31

```
31 Возвращает CanActivateDelegateContainer
```

<a id="sym-916272"></a>

## UE::VCamCore::FVCamCoreModule::GetViewportManager

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.h, строка 35 · function

```
FViewportManager & UE::VCamCore::FVCamCoreModule::GetViewportManager()
```

Границы Ctags · строки 35–35

```
35 Возвращает ViewportManager
```

<a id="sym-916273"></a>

## UE::VCamCore::FVCamCoreModule::GetDeferredCleanup

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.h, строка 37 · function

```
FDeferredCleanupHandler & UE::VCamCore::FVCamCoreModule::GetDeferredCleanup()
```

Границы Ctags · строки 37–37

```
37 Возвращает DeferredCleanup
```

<a id="sym-916274"></a>

## UE::VCamCore::FVCamCoreModule::GetSnapshotSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.h, строка 39 · prototype

```
WidgetSnapshotUtils::FWidgetSnapshotSettings UE::VCamCore::FVCamCoreModule::GetSnapshotSettings() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916266)

Комментарий исходника

```
@return Gets the settings to use for snapshotting widgets in the VCam HUD.
```

<a id="sym-916275"></a>

## UE::VCamCore::FVCamCoreModule::RegisterSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.h, строка 59 · prototype

```
void UE::VCamCore::FVCamCoreModule::RegisterSettings()
```

[Разбор связанной реализации](symbols-0917.md#sym-916264)

Комментарий исходника

```
Register the module's settings object.
```

<a id="sym-916276"></a>

## UE::VCamCore::FVCamCoreModule::UnregisterSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCore.h, строка 61 · prototype

```
void UE::VCamCore::FVCamCoreModule::UnregisterSettings()
```

[Разбор связанной реализации](symbols-0917.md#sym-916265)

Комментарий исходника

```
Unregister the module's settings object.
```

<a id="sym-916277"></a>

## UE::VCamCore::FVCamCoreCustomVersion::FVCamCoreCustomVersion

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamCoreCustomVersion.h, строка 31 · prototype

```
UE::VCamCore::FVCamCoreCustomVersion::FVCamCoreCustomVersion()
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-916278"></a>

## FMultiUserVCamCameraFocusData::FMultiUserVCamCameraFocusData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamMultiUser.cpp, строка 9 · function

```
FMultiUserVCamCameraFocusData::FMultiUserVCamCameraFocusData(const UCineCameraComponent * CineCamera)
```

AST · строки 9–20

```
10 Инициализирует — : ManualFocusDistance(CineCamera->CurrentFocusDistance) , FocusSmoothingInterpSpeed(CineCamera->FocusSettings.FocusSmoothingInterpSpeed) , bSmoothFocusChanges(CineCamera->FocusSettings.bSmoothFocusChanges) , RelativeOffset(CineCamera->FocusSettings.TrackingFocusSettings.RelativeOffset) , FocusMethod(CineCamera->FocusSettings.FocusMethod) #if WITH_EDITORONLY_DATA , bDrawDebugFocusPlane(CineCamera->FocusSettings.bDrawDebugFocusPlane)
19 Записывает в ActorToTrack значение CineCamera->FocusSettings.TrackingFocusSettings.ActorToTrack.ToSoftObjectPath().ToString()
```

<a id="sym-916279"></a>

## FMultiUserVCamCameraFocusData::ToCameraFocusSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamMultiUser.cpp, строка 23 · function

```
FCameraFocusSettings FMultiUserVCamCameraFocusData::ToCameraFocusSettings() const
```

AST · строки 23–39

```
25 Объявляет — FCameraFocusSettings Result;
26 Записывает в Result.FocusMethod значение FocusMethod
27 Записывает в Result.ManualFocusDistance значение ManualFocusDistance
28 Записывает в Result.bSmoothFocusChanges значение bSmoothFocusChanges
29 Записывает в Result.FocusSmoothingInterpSpeed значение FocusSmoothingInterpSpeed
30 Записывает в Result.FocusOffset значение 0.f
32 Записывает в Result.TrackingFocusSettings.ActorToTrack значение Cast<AActor>(FSoftObjectPath(ActorToTrack).ResolveObject())
33 Записывает в Result.TrackingFocusSettings.RelativeOffset значение RelativeOffset
35 Ветка препроцессора — #if WITH_EDITORONLY_DATA
36   Записывает в Result.bDrawDebugFocusPlane значение bDrawDebugFocusPlane
38 Возвращает Result
```

<a id="sym-916280"></a>

## FMultiUserVCamCameraData::FMultiUserVCamCameraData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamMultiUser.cpp, строка 41 · function

```
FMultiUserVCamCameraData::FMultiUserVCamCameraData(const AActor * InOwner,const UCineCameraComponent * InCineCameraComponent)
```

AST · строки 41–62

```
43 Записывает в CameraActorLocation значение InOwner->GetActorLocation()
44 Записывает в CameraActorRotation значение InOwner->GetActorRotation()
45 Записывает в CameraComponentLocation значение InCineCameraComponent->GetRelativeLocation()
46 Записывает в CameraComponentRotation значение InCineCameraComponent->GetRelativeRotation()
48 Записывает в CurrentAperture значение InCineCameraComponent->CurrentAperture
49 Записывает в CurrentFocalLength значение InCineCameraComponent->CurrentFocalLength
50 Записывает в FocusSettings значение FMultiUserVCamCameraFocusData(InCineCameraComponent)
51 Записывает в LensSettings значение InCineCameraComponent->LensSettings
53 Записывает в FilmbackSettings значение InCineCameraComponent->Filmback
55 Записывает в CameraISO значение InCineCameraComponent->PostProcessSettings.CameraISO
56 Записывает в bOverride_CameraISO значение InCineCameraComponent->PostProcessSettings.bOverride_CameraISO
58 Записывает в CustomNearClipPlane значение InCineCameraComponent->CustomNearClippingPlane
59 Записывает в bOverride_NearClipPlane значение InCineCameraComponent->bOverride_CustomNearClippingPlane
61 Записывает в AutoExposureBias значение InCineCameraComponent->PostProcessSettings.AutoExposureBias
```

<a id="sym-916281"></a>

## FMultiUserVCamCameraData::ApplyTo

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamMultiUser.cpp, строка 65 · function

```
void FMultiUserVCamCameraData::ApplyTo(AActor * InOwner,UCineCameraComponent * InCineCameraComponent) const
```

AST · строки 65–85

```
67 Вызывает InOwner->Modify()
68 Вызывает InCineCameraComponent->Modify()
70 Вызывает InOwner->SetActorLocationAndRotation(CameraActorLocation, CameraActorRotation)
71 Вызывает InCineCameraComponent->SetRelativeLocationAndRotation(CameraComponentLocation, CameraComponentRotation)
72 Записывает в InCineCameraComponent->CurrentAperture значение CurrentAperture
73 Записывает в InCineCameraComponent->CurrentFocalLength значение CurrentFocalLength
74 Записывает в InCineCameraComponent->FocusSettings значение FocusSettings.ToCameraFocusSettings()
75 Записывает в InCineCameraComponent->LensSettings значение LensSettings
76 Записывает в InCineCameraComponent->Filmback значение FilmbackSettings
78 Записывает в InCineCameraComponent->PostProcessSettings.bOverride_CameraISO значение bOverride_CameraISO
79 Записывает в InCineCameraComponent->PostProcessSettings.CameraISO значение CameraISO
81 Записывает в InCineCameraComponent->bOverride_CustomNearClippingPlane значение bOverride_NearClipPlane
82 Записывает в InCineCameraComponent->CustomNearClippingPlane значение CustomNearClipPlane
84 Записывает в InCineCameraComponent->PostProcessSettings.AutoExposureBias значение AutoExposureBias
```

<a id="sym-916282"></a>

## UVCamSubsystem::GetVCamComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Private/VCamSubsystem.cpp, строка 7 · function

```
UVCamComponent * UVCamSubsystem::GetVCamComponent() const
```

AST · строки 7–10

```
9 Возвращает GetTypedOuter<UVCamComponent>()
```

<a id="sym-916283"></a>

## UE::VCamCore::ViewportIdToOrdinality

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/EVCamTargetViewportID.h, строка 27 · function

```
int32 UE::VCamCore::ViewportIdToOrdinality(EVCamTargetViewportID TargetViewport)
```

AST · строки 27–30

```
29 Возвращает static_cast<int32>(TargetViewport) + 1
```

<a id="sym-916284"></a>

## UE::VCamCore::ViewportIdToString

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/EVCamTargetViewportID.h, строка 32 · function

```
FString UE::VCamCore::ViewportIdToString(EVCamTargetViewportID TargetViewport)
```

AST · строки 32–35

```
34 Возвращает FString(TEXT("Viewport ")) + FString::FromInt(ViewportIdToOrdinality(TargetViewport))
```

<a id="sym-916285"></a>

## UE::VCamCore::GetLevelViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/EVCamTargetViewportID.h, строка 39 · prototype

```
TSharedPtr<SLevelViewport> UE::VCamCore::GetLevelViewport(EVCamTargetViewportID TargetViewport)
```

[Разбор связанной реализации](symbols-0916.md#sym-915637)

Комментарий исходника

```
Gets the level viewport identified by TargetViewport
```

<a id="sym-916286"></a>

## UE::VCamCore::IVCamCoreModule::Get

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/IVCamCoreModule.h, строка 16 · function

```
IVCamCoreModule & UE::VCamCore::IVCamCoreModule::Get()
```

Границы Ctags · строки 16–19

```
18 Возвращает FModuleManager::Get().GetModuleChecked<IVCamCoreModule>("VCamCore")
```

<a id="sym-916287"></a>

## UE::VCamCore::IVCamCoreModule::OnCanActivateOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/IVCamCoreModule.h, строка 22 · prototype

```
const FUnifiedActivationDelegateContainer & UE::VCamCore::IVCamCoreModule::OnCanActivateOutputProvider() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-916288"></a>

## UE::VCamCore::IVCamCoreModule::OnCanActivateOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/IVCamCoreModule.h, строка 24 · prototype

```
FUnifiedActivationDelegateContainer & UE::VCamCore::IVCamCoreModule::OnCanActivateOutputProvider()
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-916289"></a>

## UInputVCamSubsystem::Initialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/InputVCamSubsystem.h, строка 33 · prototype

```
void UInputVCamSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0916.md#sym-915643)

Комментарий исходника

```
~ Begin USubsystem Interface
```

<a id="sym-916290"></a>

## UInputVCamSubsystem::Deinitialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/InputVCamSubsystem.h, строка 34 · prototype

```
void UInputVCamSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0916.md#sym-915644)

<a id="sym-916291"></a>

## UInputVCamSubsystem::InitalizeUserSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/InputVCamSubsystem.h, строка 35 · prototype

```
void UInputVCamSubsystem::InitalizeUserSettings()
```

[Разбор связанной реализации](symbols-0916.md#sym-915645)

<a id="sym-916292"></a>

## UInputVCamSubsystem::GetUserSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/InputVCamSubsystem.h, строка 36 · function

```
UEnhancedInputUserSettings * UInputVCamSubsystem::GetUserSettings() const
```

AST · строки 36–36

```
36 Возвращает UserSettings
```

<a id="sym-916293"></a>

## UInputVCamSubsystem::OnUpdate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/InputVCamSubsystem.h, строка 40 · prototype

```
void UInputVCamSubsystem::OnUpdate(float DeltaTime)
```

[Разбор связанной реализации](symbols-0916.md#sym-915646)

Комментарий исходника

```
~ Begin USubsystem Interface
```

<a id="sym-916294"></a>

## UInputVCamSubsystem::InputKey

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/InputVCamSubsystem.h, строка 46 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool UInputVCamSubsystem::InputKey(const FInputKeyParams & Params)
```

[Разбор связанной реализации](symbols-0916.md#sym-915647)

<a id="sym-916295"></a>

## UInputVCamSubsystem::InputKey

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/InputVCamSubsystem.h, строка 50 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS bool UInputVCamSubsystem::InputKey(const FInputKeyEventArgs & Params)
```

[Разбор связанной реализации](symbols-0916.md#sym-915648)

Комментарий исходника

```
Inputs a key on this subsystem's player input which can then be processed as normal during Tick.
```

<a id="sym-916296"></a>

## UInputVCamSubsystem::PushInputComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/InputVCamSubsystem.h, строка 53 · prototype

```
void UInputVCamSubsystem::PushInputComponent(UInputComponent * InInputComponent)
```

[Разбор связанной реализации](symbols-0916.md#sym-915649)

Комментарий исходника

```
Pushes this input component onto the stack to be processed by this subsystem's tick function
```

<a id="sym-916297"></a>

## UInputVCamSubsystem::PopInputComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/InputVCamSubsystem.h, строка 55 · prototype

```
bool UInputVCamSubsystem::PopInputComponent(UInputComponent * InInputComponent)
```

[Разбор связанной реализации](symbols-0916.md#sym-915650)

Комментарий исходника

```
Removes this input component onto the stack to be processed by this subsystem's tick function
```

<a id="sym-916298"></a>

## UInputVCamSubsystem::GetInputSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/InputVCamSubsystem.h, строка 57 · prototype

```
const FVCamInputDeviceConfig & UInputVCamSubsystem::GetInputSettings() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915651)

<a id="sym-916299"></a>

## UInputVCamSubsystem::SetInputSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/InputVCamSubsystem.h, строка 58 · prototype

```
void UInputVCamSubsystem::SetInputSettings(const FVCamInputDeviceConfig & Input)
```

[Разбор связанной реализации](symbols-0916.md#sym-915652)

<a id="sym-916300"></a>

## UInputVCamSubsystem::GetPlayerInput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/InputVCamSubsystem.h, строка 61 · prototype

```
UEnhancedPlayerInput * UInputVCamSubsystem::GetPlayerInput() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915653)

Комментарий исходника

```
~ Begin IEnhancedInputSubsystemInterface Interface
```

<a id="sym-916301"></a>

## UInputVCamSubsystem::GetContinuouslyInjectedInputs

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/InputVCamSubsystem.h, строка 62 · function

```
TMap<TObjectPtr<const UInputAction>,FInjectedInput> & UInputVCamSubsystem::GetContinuouslyInjectedInputs()
```

Границы Ctags · строки 62–62

```
62 Возвращает ContinuouslyInjectedInputs
```

<a id="sym-916302"></a>

## operator ==

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/VCamInputDeviceConfig.h, строка 76 · function

```
bool operator ==(const FVCamInputDeviceID & Left,const FVCamInputDeviceID & Right)
```

Результат определяет оператор == для левого операнда Left.DeviceId и правого операнда Right.DeviceId.

AST · строки 76–76

```
76 Возвращает Left.DeviceId == Right.DeviceId
```

<a id="sym-916303"></a>

## operator !=

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/VCamInputDeviceConfig.h, строка 77 · function

```
bool operator !=(const FVCamInputDeviceID & Left,const FVCamInputDeviceID & Right)
```

AST · строки 77–77

```
77 Возвращает !(Left == Right)
```

<a id="sym-916304"></a>

## FVCamInputProfile::operator ==

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/VCamInputSettings.h, строка 18 · prototype

```
bool FVCamInputProfile::operator ==(const FVCamInputProfile & OtherProfile) const
```

[Разбор связанной реализации](symbols-0916.md#sym-915681)

<a id="sym-916305"></a>

## UVCamInputSettings::GetVCamInputSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/VCamInputSettings.h, строка 45 · prototype

```
UVCamInputSettings * UVCamInputSettings::GetVCamInputSettings()
```

[Разбор связанной реализации](symbols-0916.md#sym-915686)

Комментарий исходника

```
Gets the settings object.
```

<a id="sym-916306"></a>

## UVCamInputSettings::SetDefaultInputProfile

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/VCamInputSettings.h, строка 49 · prototype

```
void UVCamInputSettings::SetDefaultInputProfile(const FName NewDefaultInputProfile)
```

[Разбор связанной реализации](symbols-0916.md#sym-915682)

Комментарий исходника

```
Sets DefaultInputProfile and saves it out to the config.
```

<a id="sym-916307"></a>

## UVCamInputSettings::SetInputProfiles

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/VCamInputSettings.h, строка 52 · prototype

```
void UVCamInputSettings::SetInputProfiles(const TMap<FName,FVCamInputProfile> & NewInputProfiles)
```

[Разбор связанной реализации](symbols-0916.md#sym-915683)

Комментарий исходника

```
Updates InputProfiles and save it out to the config.
```

<a id="sym-916308"></a>

## UVCamInputSettings::GetInputProfileNames

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/VCamInputSettings.h, строка 56 · prototype

```
TArray<FName> UVCamInputSettings::GetInputProfileNames() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915684)

Комментарий исходника

```
@return All configured profiles
```

<a id="sym-916309"></a>

## UVCamInputSettings::PostInitProperties

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/VCamInputSettings.h, строка 59 · prototype

```
void UVCamInputSettings::PostInitProperties()
```

[Разбор связанной реализации](symbols-0916.md#sym-915685)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-916310"></a>

## UVCamPlayerInput::InputKey

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/VCamPlayerInput.h, строка 20 · prototype

```
bool UVCamPlayerInput::InputKey(const FInputKeyEventArgs & Params)
```

[Разбор связанной реализации](symbols-0916.md#sym-915690)

Комментарий исходника

```
~ Begin UEnhancedPlayerInput Interface
```

<a id="sym-916311"></a>

## UVCamPlayerInput::GetInputSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/VCamPlayerInput.h, строка 23 · function

```
const FVCamInputDeviceConfig & UVCamPlayerInput::GetInputSettings() const
```

Границы Ctags · строки 23–23

```
23 Возвращает InputDeviceSettings
```

<a id="sym-916312"></a>

## UVCamPlayerInput::SetInputSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Input/VCamPlayerInput.h, строка 24 · prototype

```
void UVCamPlayerInput::SetInputSettings(const FVCamInputDeviceConfig & Input)
```

[Разбор связанной реализации](symbols-0916.md#sym-915691)

<a id="sym-916313"></a>

## IVCamOutputProviderCreatedWidget::ReceiveOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Interface/IVCamOutputProviderCreatedWidget.h, строка 37 · prototype

```
void IVCamOutputProviderCreatedWidget::ReceiveOutputProvider(const FVCamReceiveOutputProviderData & Data)
```

Явное объявление · строки 37–37

```
37 Событие IVCamOutputProviderCreatedWidget::ReceiveOutputProvider допускает переопределение в Blueprint. Нативная точка реализации — ReceiveOutputProvider_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-916314"></a>

## FModifierStackEntry::FModifierStackEntry

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/ModifierStackEntry.h, строка 33 · function

```
FModifierStackEntry::FModifierStackEntry()
```

AST · строки 33–38

```
35 Ветка препроцессора — #if WITH_EDITOR
36   Записывает в EditorGuid значение FGuid::NewGuid()
```

<a id="sym-916315"></a>

## FModifierStackEntry::FModifierStackEntry

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/ModifierStackEntry.h, строка 40 · function

```
FModifierStackEntry::FModifierStackEntry(UVCamModifier & Modifier)
```

AST · строки 40–42

```
41 Инициализирует — : GeneratedModifier(&Modifier)
42 Пустое тело функции.
```

<a id="sym-916316"></a>

## FModifierStackEntry::FModifierStackEntry

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/ModifierStackEntry.h, строка 45 · function

```
FModifierStackEntry::FModifierStackEntry(const FName & InName,const TSubclassOf<UVCamModifier> InModifierClass,UObject * InOuter)
```

AST · строки 45–56

```
46 Инициализирует — : Name(InName)
48 Если (InModifierClass)
50   Записывает в GeneratedModifier значение NewObject<UVCamModifier>(InOuter, InModifierClass.Get())
53 Ветка препроцессора — #if WITH_EDITOR
54   Записывает в EditorGuid значение FGuid::NewGuid()
```

<a id="sym-916317"></a>

## FModifierStackEntry::operator ==

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/ModifierStackEntry.h, строка 58 · function

```
bool FModifierStackEntry::operator ==(const FModifierStackEntry & Other) const
```

AST · строки 58–67

```
60 Объявляет — bool bArePropertiesEqual = this->Name.IsEqual(Other.Name) && this->bEnabled == Other.bEnabled && this->GeneratedModifier == Other.GeneratedModifier;
62 Ветка препроцессора — #if WITH_EDITOR
63   Записывает в bArePropertiesEqual значение bArePropertiesEqual && this->EditorGuid == Other.EditorGuid
66 Возвращает bArePropertiesEqual
```

<a id="sym-916318"></a>

## FModifierStackEntry::operator !=

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/ModifierStackEntry.h, строка 69 · function

```
bool FModifierStackEntry::operator !=(const FModifierStackEntry & Other) const
```

AST · строки 69–72

```
71 Возвращает !(*this == Other)
```

<a id="sym-916319"></a>

## UVCamModifier::Initialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 33 · prototype

```
void UVCamModifier::Initialize(UVCamModifierContext * Context,UInputComponent * InputComponent=nullptr)
```

[Разбор связанной реализации](symbols-0916.md#sym-915699)

<a id="sym-916320"></a>

## UVCamModifier::Deinitialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 34 · prototype

```
void UVCamModifier::Deinitialize()
```

[Разбор связанной реализации](symbols-0916.md#sym-915700)

<a id="sym-916321"></a>

## UVCamModifier::Apply

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 37 · function

```
void UVCamModifier::Apply(UVCamModifierContext * Context,UCineCameraComponent * CameraComponent,const float DeltaTime)
```

AST · строки 37–37

```
37 Пустое тело функции.
```

<a id="sym-916322"></a>

## UVCamModifier::BeginDestroy

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 40 · prototype

```
void UVCamModifier::BeginDestroy()
```

[Разбор связанной реализации](symbols-0916.md#sym-915701)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-916323"></a>

## UVCamModifier::GetWorld

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 41 · prototype

```
UWorld * UVCamModifier::GetWorld() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915711)

<a id="sym-916324"></a>

## UVCamModifier::IsInitialized

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 44 · function

```
bool UVCamModifier::IsInitialized() const
```

Возвращает результат применения оператора ! к bNeedsInitialization.

AST · строки 44–44

```
44 Возвращает !bNeedsInitialization
```

<a id="sym-916325"></a>

## UVCamModifier::GetOwningVCamComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 47 · prototype

```
UVCamComponent * UVCamModifier::GetOwningVCamComponent() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915702)

<a id="sym-916326"></a>

## UVCamModifier::GetCurrentLiveLinkDataFromOwningComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 50 · prototype

```
void UVCamModifier::GetCurrentLiveLinkDataFromOwningComponent(FLiveLinkCameraBlueprintData & LiveLinkData)
```

[Разбор связанной реализации](symbols-0916.md#sym-915703)

<a id="sym-916327"></a>

## UVCamModifier::SetEnabled

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 53 · prototype

```
void UVCamModifier::SetEnabled(bool bNewEnabled)
```

[Разбор связанной реализации](symbols-0916.md#sym-915704)

<a id="sym-916328"></a>

## UVCamModifier::IsEnabled

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 55 · prototype

```
bool UVCamModifier::IsEnabled() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915705)

<a id="sym-916329"></a>

## UVCamModifier::SetStackEntryName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 60 · prototype

```
bool UVCamModifier::SetStackEntryName(FName NewName)
```

[Разбор связанной реализации](symbols-0916.md#sym-915706)

Комментарий исходника

```
Sets the name of the modifier in the associated modifier stack
Returns a bool for whether
```

<a id="sym-916330"></a>

## UVCamModifier::GetStackEntryName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 63 · prototype

```
FName UVCamModifier::GetStackEntryName() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915708)

Комментарий исходника

```
Gets the name of the modifier in the associated modifier stack
```

<a id="sym-916331"></a>

## UVCamModifier::GetCorrespondingStackEntry

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 78 · prototype

```
FModifierStackEntry * UVCamModifier::GetCorrespondingStackEntry() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915709)

<a id="sym-916332"></a>

## UVCamBlueprintModifier::Initialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 90 · prototype

```
void UVCamBlueprintModifier::Initialize(UVCamModifierContext * Context,UInputComponent * InputComponent=nullptr)
```

[Разбор связанной реализации](symbols-0916.md#sym-915696)

<a id="sym-916333"></a>

## UVCamBlueprintModifier::Deinitialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 91 · prototype

```
void UVCamBlueprintModifier::Deinitialize()
```

[Разбор связанной реализации](symbols-0916.md#sym-915697)

<a id="sym-916334"></a>

## UVCamBlueprintModifier::Apply

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 92 · prototype

```
void UVCamBlueprintModifier::Apply(UVCamModifierContext * Context,UCineCameraComponent * CameraComponent,const float DeltaTime)
```

[Разбор связанной реализации](symbols-0916.md#sym-915698)

<a id="sym-916335"></a>

## UVCamBlueprintModifier::OnInitialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 95 · prototype

```
void UVCamBlueprintModifier::OnInitialize(UVCamModifierContext * Context)
```

Явное объявление · строки 95–95

```
95 Объявляет событие UVCamBlueprintModifier::OnInitialize для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-916336"></a>

## UVCamBlueprintModifier::OnDeinitialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 98 · prototype

```
void UVCamBlueprintModifier::OnDeinitialize()
```

Явное объявление · строки 98–98

```
98 Объявляет событие UVCamBlueprintModifier::OnDeinitialize для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-916337"></a>

## UVCamBlueprintModifier::OnApply

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 102 · prototype

```
void UVCamBlueprintModifier::OnApply(UVCamModifierContext * Context,UCineCameraComponent * CameraComponent,const float DeltaTime)
```

Явное объявление · строки 102–102

```
102 Объявляет событие UVCamBlueprintModifier::OnApply для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-916338"></a>

## UVCamBlueprintModifier::GetInputMappingContextAndPriority

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Modifier/VCamModifier.h, строка 107 · prototype

```
void UVCamBlueprintModifier::GetInputMappingContextAndPriority() const
```

Явное объявление · строки 107–107

```
107 Объявляет событие UVCamBlueprintModifier::GetInputMappingContextAndPriority для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-916339"></a>

## FVCamStringPromptResponse::FVCamStringPromptResponse

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/Data/VCamStringPrompt.h, строка 33 · function

```
FVCamStringPromptResponse::FVCamStringPromptResponse()
```

AST · строки 33–33

```
33 Пустое тело функции.
```

<a id="sym-916340"></a>

## FVCamStringPromptResponse::FVCamStringPromptResponse

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/Data/VCamStringPrompt.h, строка 35 · function

```
FVCamStringPromptResponse::FVCamStringPromptResponse(EVCamStringPromptResult Result,FString Entry="")
```

AST · строки 35–37

```
36 Инициализирует — : Result(Result), Entry(Entry)
37 Пустое тело функции.
```

<a id="sym-916341"></a>

## UVCamOutputComposure::UVCamOutputComposure

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputComposure.h, строка 27 · prototype

```
UVCamOutputComposure::UVCamOutputComposure()
```

[Разбор связанной реализации](symbols-0916.md#sym-915712)

<a id="sym-916342"></a>

## UVCamOutputMediaOutput::UVCamOutputMediaOutput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputMediaOutput.h, строка 28 · prototype

```
UVCamOutputMediaOutput::UVCamOutputMediaOutput()
```

[Разбор связанной реализации](symbols-0916.md#sym-915713)

<a id="sym-916343"></a>

## UVCamOutputMediaOutput::OnActivate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputMediaOutput.h, строка 31 · prototype

```
void UVCamOutputMediaOutput::OnActivate()
```

[Разбор связанной реализации](symbols-0916.md#sym-915714)

Комментарий исходника

```
~ Begin UVCamOutputProviderBase Interface
```

<a id="sym-916344"></a>

## UVCamOutputMediaOutput::OnDeactivate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputMediaOutput.h, строка 32 · prototype

```
void UVCamOutputMediaOutput::OnDeactivate()
```

[Разбор связанной реализации](symbols-0916.md#sym-915715)

<a id="sym-916345"></a>

## UVCamOutputMediaOutput::PostEditChangeProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputMediaOutput.h, строка 36 · prototype

```
void UVCamOutputMediaOutput::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0916.md#sym-915718)

<a id="sym-916346"></a>

## UVCamOutputMediaOutput::StartCapturing

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputMediaOutput.h, строка 46 · prototype

```
void UVCamOutputMediaOutput::StartCapturing()
```

[Разбор связанной реализации](symbols-0916.md#sym-915716)

<a id="sym-916347"></a>

## UVCamOutputMediaOutput::StopCapturing

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputMediaOutput.h, строка 47 · prototype

```
void UVCamOutputMediaOutput::StopCapturing()
```

[Разбор связанной реализации](symbols-0916.md#sym-915717)

<a id="sym-916348"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 14 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVCamOutputProvider,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-916349"></a>

## UVCamOutputProviderBase::DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 55 · prototype

```
UVCamOutputProviderBase::DECLARE_MULTICAST_DELEGATE_OneParam(FActivationDelegate,bool)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FActivationDelegate,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-916350"></a>

## UVCamOutputProviderBase::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 56 · prototype

```
UVCamOutputProviderBase::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FActivationDelegate_Blueprint,bool,bNewIsActive)
```

Явное объявление · строки 56–56

```
Объявляет многоадресный делегат. Аргументы объявления — (FActivationDelegate_Blueprint,bool,bNewIsActive). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-916351"></a>

## UVCamOutputProviderBase::UVCamOutputProviderBase

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 70 · prototype

```
UVCamOutputProviderBase::UVCamOutputProviderBase()
```

[Разбор связанной реализации](symbols-0916.md#sym-915722)

<a id="sym-916352"></a>

## UVCamOutputProviderBase::BeginDestroy

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 73 · prototype

```
void UVCamOutputProviderBase::BeginDestroy()
```

[Разбор связанной реализации](symbols-0916.md#sym-915724)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-916353"></a>

## UVCamOutputProviderBase::Initialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 80 · prototype

```
void UVCamOutputProviderBase::Initialize()
```

[Разбор связанной реализации](symbols-0916.md#sym-915725)

Комментарий исходника

```
Called when the provider is brought online such as after instantiating or loading a component containing this provider
Use Initialize for any setup logic that needs to survive between Start / Stop cycles such as spawning transient objects
```

<a id="sym-916354"></a>

## UVCamOutputProviderBase::Deinitialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 82 · prototype

```
void UVCamOutputProviderBase::Deinitialize()
```

[Разбор связанной реализации](symbols-0916.md#sym-915726)

Комментарий исходника

```
Called when the provider is being shutdown such as before changing level or on exit
```

<a id="sym-916355"></a>

## UVCamOutputProviderBase::Tick

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 84 · prototype

```
void UVCamOutputProviderBase::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0916.md#sym-915727)

<a id="sym-916356"></a>

## UVCamOutputProviderBase::NeedsForceLockToViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 87 · prototype

```
bool UVCamOutputProviderBase::NeedsForceLockToViewport() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915748)

Комментарий исходника

```
@return Whether this output provider should require the viewport to be locked to the camera in order to function correctly.
```

<a id="sym-916357"></a>

## UVCamOutputProviderBase::PromptClientForString

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 93 · function

```
TFuture<FVCamStringPromptResponse> UVCamOutputProviderBase::PromptClientForString(const FVCamStringPromptRequest & Request)
```

AST · строки 93–96

```
95 Возвращает MakeFulfilledPromise<FVCamStringPromptResponse>(EVCamStringPromptResult::Unavailable).GetFuture()
```

<a id="sym-916358"></a>

## UVCamOutputProviderBase::SuspendOutput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 99 · prototype

```
void UVCamOutputProviderBase::SuspendOutput()
```

[Разбор связанной реализации](symbols-0916.md#sym-915746)

Комментарий исходника

```
Temporarily disable the output.  Caller must eventually call RestoreOutput.
```

<a id="sym-916359"></a>

## UVCamOutputProviderBase::RestoreOutput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 101 · prototype

```
void UVCamOutputProviderBase::RestoreOutput()
```

[Разбор связанной реализации](symbols-0916.md#sym-915747)

Комментарий исходника

```
Restore the output state from previous call to disable output.
```

<a id="sym-916360"></a>

## UVCamOutputProviderBase::NotifyAboutComponentChange

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 104 · prototype

```
void UVCamOutputProviderBase::NotifyAboutComponentChange()
```

[Разбор связанной реализации](symbols-0916.md#sym-915749)

Комментарий исходника

```
Calls the VCamModifierInterface on the widget if it exists and also requests any child VCam Widgets to reconnect
```

<a id="sym-916361"></a>

## UVCamOutputProviderBase::SetActive

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 108 · prototype

```
void UVCamOutputProviderBase::SetActive(const bool bInActive)
```

[Разбор связанной реализации](symbols-0916.md#sym-915728)

Комментарий исходника

```
Called to turn on or off this output provider
```

<a id="sym-916362"></a>

## UVCamOutputProviderBase::IsActive

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 111 · function

```
bool UVCamOutputProviderBase::IsActive() const
```

AST · строки 111–111

```
111 Возвращает bIsActive
```

<a id="sym-916363"></a>

## UVCamOutputProviderBase::IsInitialized

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 115 · function

```
bool UVCamOutputProviderBase::IsInitialized() const
```

AST · строки 115–115

```
115 Возвращает bInitialized
```

<a id="sym-916364"></a>

## UVCamOutputProviderBase::GetTargetViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 118 · function

```
EVCamTargetViewportID UVCamOutputProviderBase::GetTargetViewport() const
```

AST · строки 118–118

```
118 Возвращает TargetViewport
```

<a id="sym-916365"></a>

## UVCamOutputProviderBase::SetTargetViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 120 · prototype

```
void UVCamOutputProviderBase::SetTargetViewport(EVCamTargetViewportID Value)
```

[Разбор связанной реализации](symbols-0916.md#sym-915732)

<a id="sym-916366"></a>

## UVCamOutputProviderBase::InitTargetViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 122 · prototype

```
void UVCamOutputProviderBase::InitTargetViewport(EVCamTargetViewportID Value)
```

[Разбор связанной реализации](symbols-0916.md#sym-915733)

Комментарий исходника

```
Uses this version in constructors (e.g. for initializing a CDO).
```

<a id="sym-916367"></a>

## UVCamOutputProviderBase::GetUMGClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 125 · function

```
TSubclassOf<UUserWidget> UVCamOutputProviderBase::GetUMGClass() const
```

AST · строки 125–125

```
125 Возвращает UMGClass
```

<a id="sym-916368"></a>

## UVCamOutputProviderBase::SetUMGClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 127 · prototype

```
void UVCamOutputProviderBase::SetUMGClass(const TSubclassOf<UUserWidget> InUMGClass)
```

[Разбор связанной реализации](symbols-0916.md#sym-915734)

<a id="sym-916369"></a>

## UVCamOutputProviderBase::GetVCamComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 130 · prototype

```
UVCamComponent * UVCamOutputProviderBase::GetVCamComponent() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915735)

<a id="sym-916370"></a>

## UVCamOutputProviderBase::GetUMGWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 131 · function

```
UViewportWidgetOverlay * UVCamOutputProviderBase::GetUMGWidget()
```

AST · строки 131–131

```
131 Возвращает UMGWidget
```

<a id="sym-916371"></a>

## UVCamOutputProviderBase::GetOtherOutputProviderByIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 134 · function

```
UVCamOutputProviderBase * UVCamOutputProviderBase::GetOtherOutputProviderByIndex(int32 Index) const
```

Возвращает результат UE::VCamCore::GetOtherOutputProviderByIndex с аргументами *this, Index. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 134–134

```
134 Возвращает UE::VCamCore::GetOtherOutputProviderByIndex(*this, Index)
```

<a id="sym-916372"></a>

## UVCamOutputProviderBase::FindOwnIndexInOwner

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 136 · function

```
int32 UVCamOutputProviderBase::FindOwnIndexInOwner() const
```

Возвращает результат UE::VCamCore::FindOutputProviderIndex с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 136–136

```
136 Возвращает UE::VCamCore::FindOutputProviderIndex(*this)
```

<a id="sym-916373"></a>

## UVCamOutputProviderBase::ReapplyOverrideResolution

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 139 · function

```
void UVCamOutputProviderBase::ReapplyOverrideResolution() const
```

Передаёт управление RequestResolutionRefresh без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–139

```
139 Вызывает RequestResolutionRefresh()
```

<a id="sym-916374"></a>

## UVCamOutputProviderBase::RequestResolutionRefresh

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 146 · prototype

```
void UVCamOutputProviderBase::RequestResolutionRefresh() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915736)

Комментарий исходника

```
Requests that at end of the frame the target viewport's resolution is updated to match this provider's settings.

The update will have no effect if this output provider does not have ownership over the target viewport; ownership is granted if the
viewport is locked to this output provider (either NeedsForceLockToViewport returns true or the UVCamComponent::ViewportLocker is configured accordingly).
```

<a id="sym-916375"></a>

## UVCamOutputProviderBase::GetTargetSceneViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 149 · function

```
TSharedPtr<FSceneViewport> UVCamOutputProviderBase::GetTargetSceneViewport() const
```

Возвращает результат GetSceneViewport с аргументами TargetViewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 149–149

```
149 Возвращает GetSceneViewport(TargetViewport)
```

<a id="sym-916376"></a>

## UVCamOutputProviderBase::GetSceneViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 151 · prototype

```
TSharedPtr<FSceneViewport> UVCamOutputProviderBase::GetSceneViewport(EVCamTargetViewportID InTargetViewport) const
```

[Разбор связанной реализации](symbols-0916.md#sym-915756)

Комментарий исходника

```
Gets the viewport identified by the passed in parameters.
```

<a id="sym-916377"></a>

## UVCamOutputProviderBase::GetTargetInputWindow

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 152 · prototype

```
TWeakPtr<SWindow> UVCamOutputProviderBase::GetTargetInputWindow() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915757)

<a id="sym-916378"></a>

## UVCamOutputProviderBase::IsActivationChangeAllowed

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 155 · prototype

```
bool UVCamOutputProviderBase::IsActivationChangeAllowed(bool bRequestActiveState)
```

[Разбор связанной реализации](symbols-0916.md#sym-915758)

Комментарий исходника

```
@return Whether it is allowed to change the activation state into bRequestActiveState.
```

<a id="sym-916379"></a>

## UVCamOutputProviderBase::IsActivationChangeAllowedWithReason

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 157 · prototype

```
bool UVCamOutputProviderBase::IsActivationChangeAllowedWithReason(bool bRequestActiveState,FText & OutReason)
```

[Разбор связанной реализации](symbols-0916.md#sym-915759)

Комментарий исходника

```
@return Whether it is allowed to change the activation state into bRequestActiveState. OutReason is only set if the return value is false.
```

<a id="sym-916380"></a>

## UVCamOutputProviderBase::CanToggleActivation

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 160 · function

```
bool UVCamOutputProviderBase::CanToggleActivation()
```

Возвращает результат IsActivationChangeAllowed с аргументами !bIsActive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает IsActivationChangeAllowed(!bIsActive)
```

<a id="sym-916381"></a>

## UVCamOutputProviderBase::IsOutputting

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 163 · function

```
bool UVCamOutputProviderBase::IsOutputting() const
```

AST · строки 163–163

```
163 Возвращает IsActive() && IsInitialized() && IsOuterComponentEnabledAndInitialized()
```

<a id="sym-916382"></a>

## UVCamOutputProviderBase::GetGameplayViewTargetPolicy

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 164 · function

```
UGameplayViewTargetPolicy * UVCamOutputProviderBase::GetGameplayViewTargetPolicy() const
```

AST · строки 164–164

```
164 Возвращает GameplayViewTargetPolicy
```

<a id="sym-916383"></a>

## UVCamOutputProviderBase::Serialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 167 · prototype

```
void UVCamOutputProviderBase::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0916.md#sym-915751)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-916384"></a>

## UVCamOutputProviderBase::PostLoad

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 168 · prototype

```
void UVCamOutputProviderBase::PostLoad()
```

[Разбор связанной реализации](symbols-0916.md#sym-915752)

<a id="sym-916385"></a>

## UVCamOutputProviderBase::PreEditUndo

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 173 · prototype

```
void UVCamOutputProviderBase::PreEditUndo()
```

[Разбор связанной реализации](symbols-0916.md#sym-915753)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-916386"></a>

## UVCamOutputProviderBase::PostEditUndo

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 174 · prototype

```
void UVCamOutputProviderBase::PostEditUndo()
```

[Разбор связанной реализации](symbols-0916.md#sym-915754)

<a id="sym-916387"></a>

## UVCamOutputProviderBase::PostEditChangeProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 175 · prototype

```
void UVCamOutputProviderBase::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0916.md#sym-915755)

<a id="sym-916388"></a>

## UVCamOutputProviderBase::GetIsActivePropertyName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 179 · function

```
FName UVCamOutputProviderBase::GetIsActivePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UVCamOutputProviderBase, bIsActive. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает GET_MEMBER_NAME_CHECKED(UVCamOutputProviderBase, bIsActive)
```

<a id="sym-916389"></a>

## UVCamOutputProviderBase::GetTargetViewportPropertyName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 180 · function

```
FName UVCamOutputProviderBase::GetTargetViewportPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UVCamOutputProviderBase, TargetViewport. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает GET_MEMBER_NAME_CHECKED(UVCamOutputProviderBase, TargetViewport)
```

<a id="sym-916390"></a>

## UVCamOutputProviderBase::GetUMGClassPropertyName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 181 · function

```
FName UVCamOutputProviderBase::GetUMGClassPropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UVCamOutputProviderBase, UMGClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает GET_MEMBER_NAME_CHECKED(UVCamOutputProviderBase, UMGClass)
```

<a id="sym-916391"></a>

## UVCamOutputProviderBase::GetFinalOutputRenderTarget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 185 · function

```
UTextureRenderTarget2D * UVCamOutputProviderBase::GetFinalOutputRenderTarget() const
```

AST · строки 185–188

```
187 Возвращает FinalOutputRenderTarget
```

<a id="sym-916392"></a>

## UVCamOutputProviderBase::SetFinalOutputRenderTarget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 192 · function

```
void UVCamOutputProviderBase::SetFinalOutputRenderTarget(UTextureRenderTarget2D * InFinalOuputRenderTarget)
```

Выполняет присваивание FinalOutputRenderTarget из InFinalOuputRenderTarget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 192–195

```
194 Записывает в FinalOutputRenderTarget значение InFinalOuputRenderTarget
```

<a id="sym-916393"></a>

## UVCamOutputProviderBase::SetActiveInternal

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 223 · prototype

```
void UVCamOutputProviderBase::SetActiveInternal(bool bInActive)
```

[Разбор связанной реализации](symbols-0916.md#sym-915737)

Комментарий исходника

```
Triggers all callbacks without checking whether the bIsActive flag is actually being changed.
```

<a id="sym-916394"></a>

## UVCamOutputProviderBase::OnActivate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 226 · prototype

```
void UVCamOutputProviderBase::OnActivate()
```

[Разбор связанной реализации](symbols-0916.md#sym-915738)

Комментарий исходника

```
Called when the provider is Activated
```

<a id="sym-916395"></a>

## UVCamOutputProviderBase::OnDeactivate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 228 · prototype

```
void UVCamOutputProviderBase::OnDeactivate()
```

[Разбор связанной реализации](symbols-0916.md#sym-915739)

Комментарий исходника

```
Called when the provider is Deactivated
```

<a id="sym-916396"></a>

## UVCamOutputProviderBase::CreateUMG

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 231 · prototype

```
void UVCamOutputProviderBase::CreateUMG()
```

[Разбор связанной реализации](symbols-0916.md#sym-915740)

Комментарий исходника

```
Called to create the UMG overlay widget.
```

<a id="sym-916397"></a>

## UVCamOutputProviderBase::DisplayUMG

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 232 · prototype

```
void UVCamOutputProviderBase::DisplayUMG()
```

[Разбор связанной реализации](symbols-0916.md#sym-915742)

<a id="sym-916398"></a>

## UVCamOutputProviderBase::DestroyUMG

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 233 · prototype

```
void UVCamOutputProviderBase::DestroyUMG()
```

[Разбор связанной реализации](symbols-0916.md#sym-915743)

<a id="sym-916399"></a>

## UVCamOutputProviderBase::DisplayNotification_ViewportNotFound

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 235 · prototype

```
void UVCamOutputProviderBase::DisplayNotification_ViewportNotFound() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915744)

<a id="sym-916400"></a>

## UVCamOutputProviderBase::OnSetTargetCamera

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 238 · prototype

```
void UVCamOutputProviderBase::OnSetTargetCamera(const UCineCameraComponent * InTargetCamera)
```

[Разбор связанной реализации](symbols-0916.md#sym-915745)

Комментарий исходника

```
Called by owning UVCamComponent when the target camera changes.
```

<a id="sym-916401"></a>

## UVCamOutputProviderBase::GetTargetLevelViewportClient

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 241 · prototype

```
FLevelEditorViewportClient * UVCamOutputProviderBase::GetTargetLevelViewportClient() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915760)

<a id="sym-916402"></a>

## UVCamOutputProviderBase::ReinitializeViewportIfNeeded

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 250 · prototype

```
void UVCamOutputProviderBase::ReinitializeViewportIfNeeded()
```

[Разбор связанной реализации](symbols-0916.md#sym-915761)

Комментарий исходника

```
Called after changing viewport. Handles processing all updates that must happen in response:
1. Updating the override viewport resolutions
2. Warning user that the target viewport is not available (they should open the viewport x tab)
3. If currently outputting, recreate the UMG widget into the new target viewport.
```

<a id="sym-916403"></a>

## UVCamOutputProviderBase::ReinitializeViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 252 · prototype

```
void UVCamOutputProviderBase::ReinitializeViewport()
```

[Разбор связанной реализации](symbols-0916.md#sym-915762)

Комментарий исходника

```
Called while a UMG widget is being outputted. This moves the displayed UMG widget from the old viewport to the new target viewport.
```

<a id="sym-916404"></a>

## UVCamOutputProviderBase::PreReapplyViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 258 · function

```
UE::VCamCore::EViewportChangeReply UVCamOutputProviderBase::PreReapplyViewport()
```

AST · строки 258–258

```
258 Возвращает UE::VCamCore::EViewportChangeReply::Reinitialize
```

<a id="sym-916405"></a>

## UVCamOutputProviderBase::PostReapplyViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 260 · function

```
void UVCamOutputProviderBase::PostReapplyViewport()
```

AST · строки 260–260

```
260 Пустое тело функции.
```

<a id="sym-916406"></a>

## UVCamOutputProviderBase::GetUMGWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 262 · function

```
UViewportWidgetOverlay * UVCamOutputProviderBase::GetUMGWidget() const
```

AST · строки 262–262

```
262 Возвращает UMGWidget
```

<a id="sym-916407"></a>

## UVCamOutputProviderBase::IsActiveAndOuterComponentAllowsActivity

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 323 · function

```
bool UVCamOutputProviderBase::IsActiveAndOuterComponentAllowsActivity(bool bSkipGarbageCheck=false) const
```

AST · строки 323–323

```
323 Возвращает bIsActive && IsOuterComponentEnabledAndInitialized(bSkipGarbageCheck)
```

<a id="sym-916408"></a>

## UVCamOutputProviderBase::IsOuterComponentEnabledAndInitialized

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 324 · prototype

```
bool UVCamOutputProviderBase::IsOuterComponentEnabledAndInitialized(bool bSkipGarbageCheck=false) const
```

[Разбор связанной реализации](symbols-0916.md#sym-915729)

<a id="sym-916409"></a>

## UVCamOutputProviderBase::HandleCallingOnActivate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 327 · prototype

```
void UVCamOutputProviderBase::HandleCallingOnActivate()
```

[Разбор связанной реализации](symbols-0916.md#sym-915730)

Комментарий исходника

```
Calls OnActivate, it it has not yet been.
```

<a id="sym-916410"></a>

## UVCamOutputProviderBase::HandleCallingOnDeactivate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 329 · prototype

```
void UVCamOutputProviderBase::HandleCallingOnDeactivate()
```

[Разбор связанной реализации](symbols-0916.md#sym-915731)

Комментарий исходника

```
Calls OnDeactivate, it it has not yet been.
```

<a id="sym-916411"></a>

## UVCamOutputProviderBase::ModifyViewportPostProcessSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 333 · prototype

```
void UVCamOutputProviderBase::ModifyViewportPostProcessSettings(FEditorViewportViewModifierParams & EditorViewportViewModifierParams)
```

[Разбор связанной реализации](symbols-0916.md#sym-915763)

Комментарий исходника

```
Passed to FEditorViewportClient::ViewModifiers whenever DisplayType == EVPWidgetDisplayType::PostProcessWithBlendMaterial.
```

<a id="sym-916412"></a>

## UVCamOutputProviderBase::GetRenderWidgetStateInContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 335 · prototype

```
TOptional<bool> UVCamOutputProviderBase::GetRenderWidgetStateInContext(const ISceneViewExtension * SceneViewExtension,const FSceneViewExtensionContext & Context)
```

[Разбор связанной реализации](symbols-0916.md#sym-915764)

Комментарий исходника

```
Callback when DisplayType == EVPWidgetDisplayType::PostProcessSceneViewExtension that decides whether a given viewport should be rendered to.
```

<a id="sym-916413"></a>

## UVCamOutputProviderBase::StartDetectAndSnapshotWhenConnectionsChange

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 337 · prototype

```
void UVCamOutputProviderBase::StartDetectAndSnapshotWhenConnectionsChange()
```

[Разбор связанной реализации](symbols-0916.md#sym-915765)

<a id="sym-916414"></a>

## UVCamOutputProviderBase::StopDetectAndSnapshotWhenConnectionsChange

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 338 · prototype

```
void UVCamOutputProviderBase::StopDetectAndSnapshotWhenConnectionsChange()
```

[Разбор связанной реализации](symbols-0916.md#sym-915767)

<a id="sym-916415"></a>

## UVCamOutputProviderBase::OnConnectionReinitialized

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputProviderBase.h, строка 339 · prototype

```
void UVCamOutputProviderBase::OnConnectionReinitialized(TWeakObjectPtr<UVCamWidget> Widget)
```

[Разбор связанной реализации](symbols-0916.md#sym-915769)

<a id="sym-916416"></a>

## UVCamOutputRemoteSession::UVCamOutputRemoteSession

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 25 · prototype

```
UVCamOutputRemoteSession::UVCamOutputRemoteSession()
```

[Разбор связанной реализации](symbols-0916.md#sym-915770)

<a id="sym-916417"></a>

## UVCamOutputRemoteSession::Initialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 28 · prototype

```
void UVCamOutputRemoteSession::Initialize()
```

[Разбор связанной реализации](symbols-0916.md#sym-915771)

Комментарий исходника

```
~ Begin UVCamOutputProviderBase Interface
```

<a id="sym-916418"></a>

## UVCamOutputRemoteSession::Deinitialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 29 · prototype

```
void UVCamOutputRemoteSession::Deinitialize()
```

[Разбор связанной реализации](symbols-0916.md#sym-915772)

<a id="sym-916419"></a>

## UVCamOutputRemoteSession::OnActivate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 30 · prototype

```
void UVCamOutputRemoteSession::OnActivate()
```

[Разбор связанной реализации](symbols-0916.md#sym-915773)

<a id="sym-916420"></a>

## UVCamOutputRemoteSession::OnDeactivate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 31 · prototype

```
void UVCamOutputRemoteSession::OnDeactivate()
```

[Разбор связанной реализации](symbols-0916.md#sym-915774)

<a id="sym-916421"></a>

## UVCamOutputRemoteSession::Tick

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 32 · prototype

```
void UVCamOutputRemoteSession::Tick(const float DeltaTime)
```

[Разбор связанной реализации](symbols-0916.md#sym-915775)

<a id="sym-916422"></a>

## UVCamOutputRemoteSession::PostEditChangeProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 37 · prototype

```
void UVCamOutputRemoteSession::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0916.md#sym-915783)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-916423"></a>

## UVCamOutputRemoteSession::CreateRemoteSession

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 55 · prototype

```
void UVCamOutputRemoteSession::CreateRemoteSession()
```

[Разбор связанной реализации](symbols-0916.md#sym-915776)

<a id="sym-916424"></a>

## UVCamOutputRemoteSession::DestroyRemoteSession

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 56 · prototype

```
void UVCamOutputRemoteSession::DestroyRemoteSession()
```

[Разбор связанной реализации](symbols-0916.md#sym-915777)

<a id="sym-916425"></a>

## UVCamOutputRemoteSession::OnRemoteSessionChannelChange

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 58 · prototype

```
void UVCamOutputRemoteSession::OnRemoteSessionChannelChange(IRemoteSessionRole * Role,TWeakPtr<IRemoteSessionChannel> Channel,ERemoteSessionChannelChange Change)
```

[Разбор связанной реализации](symbols-0916.md#sym-915778)

<a id="sym-916426"></a>

## UVCamOutputRemoteSession::OnImageChannelCreated

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 59 · prototype

```
void UVCamOutputRemoteSession::OnImageChannelCreated(TWeakPtr<IRemoteSessionChannel> Instance)
```

[Разбор связанной реализации](symbols-0916.md#sym-915779)

<a id="sym-916427"></a>

## UVCamOutputRemoteSession::OnInputChannelCreated

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 60 · prototype

```
void UVCamOutputRemoteSession::OnInputChannelCreated(TWeakPtr<IRemoteSessionChannel> Instance)
```

[Разбор связанной реализации](symbols-0916.md#sym-915780)

<a id="sym-916428"></a>

## UVCamOutputRemoteSession::OnTouchEventOutsideUMG

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 61 · prototype

```
void UVCamOutputRemoteSession::OnTouchEventOutsideUMG(const FVector2D & InViewportPosition)
```

[Разбор связанной реализации](symbols-0916.md#sym-915781)

<a id="sym-916429"></a>

## UVCamOutputRemoteSession::DeprojectScreenToWorld

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputRemoteSession.h, строка 63 · prototype

```
bool UVCamOutputRemoteSession::DeprojectScreenToWorld(const FVector2D & InScreenPosition,FVector & OutWorldPosition,FVector & OutWorldDirection) const
```

[Разбор связанной реализации](symbols-0916.md#sym-915782)

<a id="sym-916430"></a>

## UVCamOutputViewport::UVCamOutputViewport

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/VCamOutputViewport.h, строка 15 · prototype

```
UVCamOutputViewport::UVCamOutputViewport()
```

[Разбор связанной реализации](symbols-0916.md#sym-915784)

<a id="sym-916431"></a>

## UFocusFirstPlayerViewTargetPolicy::DeterminePlayerControllers_Implementation

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/ViewTargetPolicy/FocusFirstPlayerViewTargetPolicy.h, строка 18 · prototype

```
TArray<APlayerController * > UFocusFirstPlayerViewTargetPolicy::DeterminePlayerControllers_Implementation(const FDeterminePlayerControllersTargetPolicyParams & Params)
```

[Разбор связанной реализации](symbols-0916.md#sym-915785)

Комментарий исходника

```
~ Begin UGameplayViewTargetPolicy Interface
```

<a id="sym-916432"></a>

## UGameplayViewTargetPolicy::DeterminePlayerControllers

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/ViewTargetPolicy/GameplayViewTargetPolicy.h, строка 57 · prototype

```
TArray<APlayerController * > UGameplayViewTargetPolicy::DeterminePlayerControllers(const FDeterminePlayerControllersTargetPolicyParams & Params)
```

Явное объявление · строки 57–57

```
57 Событие UGameplayViewTargetPolicy::DeterminePlayerControllers допускает переопределение в Blueprint. Нативная точка реализации — DeterminePlayerControllers_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0916.md#sym-915786)

<a id="sym-916433"></a>

## UGameplayViewTargetPolicy::UpdateViewTarget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Output/ViewTargetPolicy/GameplayViewTargetPolicy.h, строка 66 · prototype

```
void UGameplayViewTargetPolicy::UpdateViewTarget(const FUpdateViewTargetPolicyParams & Params)
```

Явное объявление · строки 66–66

```
66 Событие UGameplayViewTargetPolicy::UpdateViewTarget допускает переопределение в Blueprint. Нативная точка реализации — UpdateViewTarget_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0916.md#sym-915787)

<a id="sym-916434"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/VCamStateSwitcherWidget.h, строка 10 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_ThreeParams(FChangeConnectionStateEvent,UVCamStateSwitcherWidget *,Widget,FName,OldState,FName,NewState)
```

Явное объявление · строки 10–10

```
Объявляет многоадресный делегат. Аргументы объявления — (FChangeConnectionStateEvent,UVCamStateSwitcherWidget *,Widget,FName,OldState,FName,NewState). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:71  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name))
```

<a id="sym-916435"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/VCamStateSwitcherWidget.h, строка 12 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVCamStateSwitcher,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-916436"></a>

## UVCamStateSwitcherWidget::K2_SetCurrentState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/VCamStateSwitcherWidget.h, строка 26 · function

```
void UVCamStateSwitcherWidget::K2_SetCurrentState(FName NewState)
```

Передаёт управление SetCurrentState с аргументами NewState. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает SetCurrentState(NewState)
```

<a id="sym-916437"></a>

## UVCamStateSwitcherWidget::SetCurrentState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/VCamStateSwitcherWidget.h, строка 37 · prototype

```
bool UVCamStateSwitcherWidget::SetCurrentState(FName NewState,bool bForceUpdate=false,bool bReinitializeConnections=true)
```

[Разбор связанной реализации](symbols-0916.md#sym-915842)

Комментарий исходника

```
Switches to given state - if the state transition is valid, UpdateConnectionTargets will be called.
If CurrentState == NewState, then this call will be ignored (unless bForceUpdate == true).

@param NewState The new state to switch to
@param bForceUpdate Call UpdateConnectionTargets even if the CurrentState == NewState
@param bReinitializeConnections Parameter to pass to UpdateConnectionTargets. If true, ReinitializeConnections will be called.
```

<a id="sym-916438"></a>

## UVCamStateSwitcherWidget::GetCurrentState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/VCamStateSwitcherWidget.h, строка 40 · function

```
FName UVCamStateSwitcherWidget::GetCurrentState() const
```

AST · строки 40–40

```
40 Возвращает CurrentState
```

<a id="sym-916439"></a>

## UVCamStateSwitcherWidget::GetStates

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/VCamStateSwitcherWidget.h, строка 43 · prototype

```
TArray<FName> UVCamStateSwitcherWidget::GetStates() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915843)

<a id="sym-916440"></a>

## UVCamStateSwitcherWidget::GetStateInfo

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/VCamStateSwitcherWidget.h, строка 46 · prototype

```
bool UVCamStateSwitcherWidget::GetStateInfo(FName State,FVCamWidgetConnectionState & OutStateInfo) const
```

[Разбор связанной реализации](symbols-0916.md#sym-915844)

<a id="sym-916441"></a>

## UVCamStateSwitcherWidget::PostEditChangeProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/VCamStateSwitcherWidget.h, строка 49 · prototype

```
void UVCamStateSwitcherWidget::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0916.md#sym-915845)

<a id="sym-916442"></a>

## UVCamStateSwitcherWidget::GetCurrentStatePropertyName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/VCamStateSwitcherWidget.h, строка 52 · function

```
FName UVCamStateSwitcherWidget::GetCurrentStatePropertyName()
```

Возвращает результат GET_MEMBER_NAME_CHECKED с аргументами UVCamStateSwitcherWidget, CurrentState. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–52

```
52 Возвращает GET_MEMBER_NAME_CHECKED(UVCamStateSwitcherWidget, CurrentState)
```

<a id="sym-916443"></a>

## UVCamStateSwitcherWidget::NativePreConstruct

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/VCamStateSwitcherWidget.h, строка 57 · prototype

```
void UVCamStateSwitcherWidget::NativePreConstruct()
```

[Разбор связанной реализации](symbols-0916.md#sym-915846)

Комментарий исходника

```
~ Begin UUserWidget Interface
```

<a id="sym-916444"></a>

## UVCamStateSwitcherWidget::OnInitializeConnections_Implementation

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/VCamStateSwitcherWidget.h, строка 61 · prototype

```
void UVCamStateSwitcherWidget::OnInitializeConnections_Implementation(UVCamComponent * VCam)
```

[Разбор связанной реализации](symbols-0916.md#sym-915847)

Комментарий исходника

```
~ Begin UVCamWidget Interface
```

<a id="sym-916445"></a>

## UVCamStateSwitcherWidget::SetStateOrFallbackToDefault

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/VCamStateSwitcherWidget.h, строка 81 · prototype

```
void UVCamStateSwitcherWidget::SetStateOrFallbackToDefault(FName NewState,bool bReinitializeConnections=true)
```

[Разбор связанной реализации](symbols-0916.md#sym-915848)

<a id="sym-916446"></a>

## FWidgetConnectionConfig::ResolveWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/WidgetConnectionConfig.h, строка 31 · prototype

```
UVCamWidget * FWidgetConnectionConfig::ResolveWidget(UVCamStateSwitcherWidget * OwnerWidget) const
```

[Разбор связанной реализации](symbols-0916.md#sym-915849)

<a id="sym-916447"></a>

## FWidgetConnectionConfig::HasNoWidgetSet

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/Switcher/WidgetConnectionConfig.h, строка 32 · prototype

```
bool FWidgetConnectionConfig::HasNoWidgetSet() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915850)

<a id="sym-916448"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamConnectionStructs.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVCamConnection,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-916449"></a>

## FVCamConnectionTargetSettings::operator ==

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamConnectionStructs.h, строка 38 · function

```
bool FVCamConnectionTargetSettings::operator ==(const FVCamConnectionTargetSettings & Other) const
```

AST · строки 38–42

```
40 Возвращает TargetModifierName == Other.TargetModifierName && TargetConnectionPoint == Other.TargetConnectionPoint
```

<a id="sym-916450"></a>

## FVCamConnectionTargetSettings::HasValidSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamConnectionStructs.h, строка 44 · function

```
bool FVCamConnectionTargetSettings::HasValidSettings() const
```

AST · строки 44–47

```
46 Возвращает !(TargetModifierName.IsNone() || TargetConnectionPoint.IsNone())
```

<a id="sym-916451"></a>

## FVCamConnection::IsConnected

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamConnectionStructs.h, строка 120 · prototype

```
bool FVCamConnection::IsConnected() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915852)

Комментарий исходника

```
Check whether this connection was successfully connected to a Connection Point
```

<a id="sym-916452"></a>

## FVCamConnection::AttemptConnection

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamConnectionStructs.h, строка 125 · prototype

```
bool FVCamConnection::AttemptConnection(UVCamComponent * VCamComponent)
```

[Разбор связанной реализации](symbols-0916.md#sym-915853)

Комментарий исходника

```
Attempts to make a connection to a target Connection Point and returns a bool indicating success
```

<a id="sym-916453"></a>

## FVCamConnection::IsConnectionValid

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamConnectionStructs.h, строка 128 · prototype

```
bool FVCamConnection::IsConnectionValid(UVCamModifier & Modifier,FName ConnectionPointName,bool bLogWarnings=false) const
```

[Разбор связанной реализации](symbols-0916.md#sym-915854)

Комментарий исходника

```
Whether under the filter criteria of this struct it is legal to connection to ConnectionPoint from Modifier.
```

<a id="sym-916454"></a>

## FVCamConnection::ResetConnection

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamConnectionStructs.h, строка 133 · prototype

```
void FVCamConnection::ResetConnection()
```

[Разбор связанной реализации](symbols-0916.md#sym-915856)

Комментарий исходника

```
Clears any currently connected modifier and action
```

<a id="sym-916455"></a>

## UVCamUIFunctionLibrary::IsConnected_VCamConnection

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamUIFunctionLibrary.h, строка 27 · prototype

```
bool UVCamUIFunctionLibrary::IsConnected_VCamConnection(const FVCamConnection & Connection)
```

[Разбор связанной реализации](symbols-0916.md#sym-915857)

Комментарий исходника

```
Checks whether a given VCam Connection is successfully connected.
If this returns true then it is safe to assume that the Connected Modifier for the Connection is valid to use
```

<a id="sym-916456"></a>

## UVCamUIFunctionLibrary::GetConnectionPointName_VCamConnection

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamUIFunctionLibrary.h, строка 34 · prototype

```
FName UVCamUIFunctionLibrary::GetConnectionPointName_VCamConnection(const FVCamConnection & Connection)
```

[Разбор связанной реализации](symbols-0916.md#sym-915858)

Комментарий исходника

```
Gets the name of the associated Connection Point for a given VCam Connection.
This will return "None" if the IsConnected() is false
```

<a id="sym-916457"></a>

## UVCamUIFunctionLibrary::GetConnectedModifier_VCamConnection

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamUIFunctionLibrary.h, строка 41 · prototype

```
UVCamModifier * UVCamUIFunctionLibrary::GetConnectedModifier_VCamConnection(const FVCamConnection & Connection)
```

[Разбор связанной реализации](symbols-0916.md#sym-915859)

Комментарий исходника

```
Gets the Connected Modifier for the given VCam Connection
The returned Modifier is guaranteed to be valid if IsConnected() is true
```

<a id="sym-916458"></a>

## UVCamUIFunctionLibrary::GetConnectedInputAction_VCamConnection

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamUIFunctionLibrary.h, строка 50 · prototype

```
UInputAction * UVCamUIFunctionLibrary::GetConnectedInputAction_VCamConnection(const FVCamConnection & Connection)
```

[Разбор связанной реализации](symbols-0916.md#sym-915860)

Комментарий исходника

```
Gets the Connected Input Action for the given VCam Connection
The returned Input Action is only guaranteed to be valid if both IsConnected() is true AND the VCam Connection is set to require an Input Action
If the VCam Connection doesn't require an Input Action then this may still return a valid Action if the Connection Point
had an associated Input Action however you will need to test for this manually
```

<a id="sym-916459"></a>

## UVCamUIFunctionLibrary::GetConnectionByName_VCamWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamUIFunctionLibrary.h, строка 56 · prototype

```
bool UVCamUIFunctionLibrary::GetConnectionByName_VCamWidget(UVCamWidget * Widget,FName ConnectionId,FVCamConnection & OutConnection)
```

[Разбор связанной реализации](symbols-0916.md#sym-915861)

Комментарий исходника

```
Gets a connection by its ID.
```

<a id="sym-916460"></a>

## UVCamUIFunctionLibrary::IsConnected_VCamWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamUIFunctionLibrary.h, строка 60 · prototype

```
bool UVCamUIFunctionLibrary::IsConnected_VCamWidget(UVCamWidget * Widget,FName ConnectionId,bool & bOutIsConnected)
```

[Разбор связанной реализации](symbols-0916.md#sym-915862)

Комментарий исходника

```
Gets whether the ConnectionId is connected on the widget.
```

<a id="sym-916461"></a>

## UVCamUIFunctionLibrary::GetConnectionPointName_VCamWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamUIFunctionLibrary.h, строка 64 · prototype

```
bool UVCamUIFunctionLibrary::GetConnectionPointName_VCamWidget(UVCamWidget * Widget,FName ConnectionId,FName & OutConnectionPointName)
```

[Разбор связанной реализации](symbols-0916.md#sym-915863)

Комментарий исходника

```
Gets the connection point the connection ConnectionId attempts to connect to on the widget.
```

<a id="sym-916462"></a>

## UVCamUIFunctionLibrary::GetConnectedModifier_VCamWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamUIFunctionLibrary.h, строка 68 · prototype

```
bool UVCamUIFunctionLibrary::GetConnectedModifier_VCamWidget(UVCamWidget * Widget,FName ConnectionId,UVCamModifier * & OutModifier)
```

[Разбор связанной реализации](symbols-0916.md#sym-915864)

Комментарий исходника

```
Gets the modifier connected to ConnectionId on the widget.
```

<a id="sym-916463"></a>

## UVCamUIFunctionLibrary::GetConnectedInputAction_VCamWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamUIFunctionLibrary.h, строка 72 · prototype

```
bool UVCamUIFunctionLibrary::GetConnectedInputAction_VCamWidget(UVCamWidget * Widget,FName ConnectionId,UInputAction * & OutInputAction)
```

[Разбор связанной реализации](symbols-0916.md#sym-915865)

Комментарий исходника

```
Gets the input action mapped to ConnectionId on the widget.
```

<a id="sym-916464"></a>

## UVCamWidget::DECLARE_MULTICAST_DELEGATE

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamWidget.h, строка 61 · prototype

```
UVCamWidget::DECLARE_MULTICAST_DELEGATE(FConnectionsReinitializedDelegate)
```

Явное объявление · строки 61–61

```
Объявляет многоадресный делегат. Аргументы объявления — (FConnectionsReinitializedDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-916465"></a>

## UVCamWidget::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamWidget.h, строка 62 · prototype

```
UVCamWidget::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FConnectionsReinitializedDelegate_Blueprint)
```

Явное объявление · строки 62–62

```
Объявляет многоадресный делегат. Аргументы объявления — (FConnectionsReinitializedDelegate_Blueprint). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-916466"></a>

## UVCamWidget::UVCamWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamWidget.h, строка 68 · prototype

```
UVCamWidget::UVCamWidget(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0916.md#sym-915866)

<a id="sym-916467"></a>

## UVCamWidget::NativePreConstruct

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamWidget.h, строка 71 · prototype

```
void UVCamWidget::NativePreConstruct()
```

[Разбор связанной реализации](symbols-0916.md#sym-915868)

Комментарий исходника

```
~ Begin UWidget Interface
```

<a id="sym-916468"></a>

## UVCamWidget::NativeDestruct

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamWidget.h, строка 72 · prototype

```
void UVCamWidget::NativeDestruct()
```

[Разбор связанной реализации](symbols-0916.md#sym-915869)

<a id="sym-916469"></a>

## UVCamWidget::OnConnectionUpdated

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamWidget.h, строка 82 · prototype

```
void UVCamWidget::OnConnectionUpdated(FName ConnectionName,bool bDidConnectSuccessfully,FName ModifierConnectionPointName,UVCamModifier * ConnectedModifier,UInputAction * ConnectedAction)
```

Явное объявление · строки 82–82

```
82 Объявляет событие UVCamWidget::OnConnectionUpdated для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-916470"></a>

## UVCamWidget::PostConnectionsInitialized

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamWidget.h, строка 88 · prototype

```
void UVCamWidget::PostConnectionsInitialized()
```

Явное объявление · строки 88–88

```
88 Объявляет событие UVCamWidget::PostConnectionsInitialized для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-916471"></a>

## UVCamWidget::InitializeConnections

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamWidget.h, строка 94 · prototype

```
void UVCamWidget::InitializeConnections(UVCamComponent * VCam)
```

[Разбор связанной реализации](symbols-0916.md#sym-915870)

Комментарий исходника

```
Iterate all VCam Connections within the widget and attempt to connect them using the provided VCam Component
Optionally registers for input with the VCam Component if requested
```

<a id="sym-916472"></a>

## UVCamWidget::ReinitializeConnections

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamWidget.h, строка 101 · prototype

```
bool UVCamWidget::ReinitializeConnections()
```

[Разбор связанной реализации](symbols-0916.md#sym-915871)

Комментарий исходника

```
Attempts to use the cached VCam Component to initialize the connections
Returns true if there was a valid VCam Component to initialize with
```

<a id="sym-916473"></a>

## UVCamWidget::UpdateConnectionTargets

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamWidget.h, строка 112 · prototype

```
void UVCamWidget::UpdateConnectionTargets(const TMap<FName,FVCamConnectionTargetSettings> & NewConnectionTargets,const bool bReinitializeOnSuccessfulUpdate,EConnectionUpdateResult & Result)
```

[Разбор связанной реализации](symbols-0916.md#sym-915872)

Комментарий исходника

```
Looks through the set of Connections on this widget and if a matching connection name is found will attempt to update the connection target.
If the new target is the same as the old target then no update is performed.
This function will optionally reinitialize the widget connections if 1 or more targets were updated.

Note: If a connection name in the NewConnectionTargets map is not found in the Widget Connections then it is ignored
no new connections will be created and no connections will be removed
```

<a id="sym-916474"></a>

## UVCamWidget::GetVCamComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamWidget.h, строка 114 · function

```
TObjectPtr<UVCamComponent> UVCamWidget::GetVCamComponent() const
```

AST · строки 114–114

```
114 Возвращает VCamComponent
```

<a id="sym-916475"></a>

## UVCamWidget::OnInitializeConnections

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/VCamWidget.h, строка 119 · prototype

```
void UVCamWidget::OnInitializeConnections(UVCamComponent * VCam)
```

Явное объявление · строки 119–119

```
119 Событие UVCamWidget::OnInitializeConnections допускает переопределение в Blueprint. Нативная точка реализации — OnInitializeConnections_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0916.md#sym-915873)

<a id="sym-916476"></a>

## FWidgetTreeSnapshot::Reset

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/WidgetSnapshots.h, строка 40 · function

```
void FWidgetTreeSnapshot::Reset()
```

Передаёт управление WidgetSnapshots.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает WidgetSnapshots.Reset()
```

<a id="sym-916477"></a>

## FWidgetTreeSnapshot::HasData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/UI/WidgetSnapshots.h, строка 41 · function

```
bool FWidgetTreeSnapshot::HasData() const
```

AST · строки 41–41

```
41 Возвращает WidgetSnapshots.Num() != 0
```

<a id="sym-916478"></a>

## UE::VCamCore::ConnectionUtils::FindCompatibleModifiers

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/ConnectionUtils.h, строка 14 · prototype

```
TArray<FModifierStackEntry> UE::VCamCore::ConnectionUtils::FindCompatibleModifiers(const FVCamConnection & Connection,UVCamComponent & Component)
```

[Разбор связанной реализации](symbols-0916.md#sym-915879)

Комментарий исходника

```
Gets all modifiers that satisfy the connection's filter requirements and have at least one connection point available.
```

<a id="sym-916479"></a>

## UE::VCamCore::ConnectionUtils::FindCompatibleModifierNames

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/ConnectionUtils.h, строка 16 · function

```
TArray<FName> UE::VCamCore::ConnectionUtils::FindCompatibleModifierNames(const FVCamConnection & Connection,UVCamComponent & Component)
```

AST · строки 16–21

```
18 Объявляет — TArray<FName> Result;
19 Вызывает Algo::Transform(FindCompatibleModifiers(Connection, Component), Result, [](const FModifierStackEntry& Entry){ return Entry.Name; })
20 Возвращает Result
```

<a id="sym-916480"></a>

## UE::VCamCore::ConnectionUtils::FindCompatibleModifierNames::__anonbe6a44cc0102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/ConnectionUtils.h, строка 19 · function

```
UE::VCamCore::ConnectionUtils::FindCompatibleModifierNames::__anonbe6a44cc0102(const FModifierStackEntry& Entry)
```

Лямбда AST · строки 19–19

```
19 Захват лямбды — []
19 Возвращает Entry.Name
```

<a id="sym-916481"></a>

## UE::VCamCore::ConnectionUtils::FindCompatibleConnectionPoints

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/ConnectionUtils.h, строка 24 · prototype

```
TArray<FName> UE::VCamCore::ConnectionUtils::FindCompatibleConnectionPoints(const FVCamConnection & Connection,UVCamModifier & Modifier)
```

[Разбор связанной реализации](symbols-0916.md#sym-915881)

Комментарий исходника

```
Gets all connection points that satisfy the connection's filter requirements.
```

<a id="sym-916482"></a>

## UE::VCamCore::ConnectionUtils::ForEachCompatibleConnectionPoint

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/ConnectionUtils.h, строка 37 · prototype

```
void UE::VCamCore::ConnectionUtils::ForEachCompatibleConnectionPoint(const FVCamConnection & Connection,const TArray<FModifierStackEntry> & Modifiers,FCompatibleModifierCallback ProcessConnectionPoint)
```

[Разбор связанной реализации](symbols-0916.md#sym-915883)

<a id="sym-916483"></a>

## UE::VCamCore::ConnectionUtils::ForEachCompatibleConnectionPoint

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/ConnectionUtils.h, строка 39 · function

```
void UE::VCamCore::ConnectionUtils::ForEachCompatibleConnectionPoint(const FVCamConnection & Connection,UVCamComponent & Component,FCompatibleModifierCallback ProcessConnectionPoint)
```

AST · строки 39–42

```
41 Вызывает ForEachCompatibleConnectionPoint(Connection, Component.GetModifierStack(), ProcessConnectionPoint)
```

<a id="sym-916484"></a>

## UE::VCamCore::GetOtherOutputProviderByIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/OutputProviderUtils.h, строка 14 · prototype

```
UVCamOutputProviderBase * UE::VCamCore::GetOtherOutputProviderByIndex(const UVCamOutputProviderBase & OutputProvider,int32 Index)
```

[Разбор связанной реализации](symbols-0916.md#sym-915909)

Комментарий исходника

```
@return Gets the output provider at Index int the UVCamComponent that owns OutputProvider.
```

<a id="sym-916485"></a>

## UE::VCamCore::FindOutputProviderIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/OutputProviderUtils.h, строка 17 · prototype

```
int32 UE::VCamCore::FindOutputProviderIndex(const UVCamOutputProviderBase & OutputProvider)
```

[Разбор связанной реализации](symbols-0916.md#sym-915910)

Комментарий исходника

```
@return Gets the index of OutputProvider in the UVCamComponent that owns OutputProvider.
```

<a id="sym-916486"></a>

## UE::VCamCore::ENUM_CLASS_FLAGS

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/OutputProviderUtils.h, строка 31 · prototype

```
UE::VCamCore::ENUM_CLASS_FLAGS(ENameGenerationFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-916487"></a>

## UE::VCamCore::GenerateUniqueOutputProviderName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/OutputProviderUtils.h, строка 40 · prototype

```
FString UE::VCamCore::GenerateUniqueOutputProviderName(const UVCamOutputProviderBase & OutputProvider,ENameGenerationFlags Flags=ENameGenerationFlags::None)
```

[Разбор связанной реализации](symbols-0916.md#sym-915911)

Комментарий исходника

```
Generates a unique name for OutputProvider following the pattern %s_%d ([ActorLabel]_[OutputProviderIndex]) where
- %s is the label of the owning actor if it is unique across all actors having a UVCamComponent in the world, and the owning actor's name otherwise
- %d is the result of FindOutputProviderIndex
@param OutputProvider The provider for which to generate the unique name
@param Flags Flags to use for this operation
```

<a id="sym-916488"></a>

## UPromptClientForStringAsyncAction::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/PromptClientForStringAsyncAction.h, строка 21 · prototype

```
UPromptClientForStringAsyncAction::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FStringPromptResponseDelegate,const FVCamStringPromptResponse &,Response)
```

Явное объявление · строки 21–21

```
Объявляет многоадресный делегат. Аргументы объявления — (FStringPromptResponseDelegate,const FVCamStringPromptResponse &,Response). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-916489"></a>

## UPromptClientForStringAsyncAction::PromptClientForString

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/PromptClientForStringAsyncAction.h, строка 35 · prototype

```
UPromptClientForStringAsyncAction * UPromptClientForStringAsyncAction::PromptClientForString(UVCamComponent * VCamComponent,FText PromptTitle,const FString & DefaultValue)
```

[Разбор связанной реализации](symbols-0916.md#sym-915916)

Комментарий исходника

```
Prompt the VCam client to provide a string value.

@param VCamComponent The VCam component streaming video to the client.
@param PromptTitle The title of the prompt to show to the user. If empty, a default title will be used.
@param DefaultValue The default string to fill in the client's text box.
```

<a id="sym-916490"></a>

## UPromptClientForStringAsyncAction::Activate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/PromptClientForStringAsyncAction.h, строка 38 · prototype

```
void UPromptClientForStringAsyncAction::Activate()
```

[Разбор связанной реализации](symbols-0916.md#sym-915917)

Комментарий исходника

```
~ Begin UBlueprintAsyncActionBase Interface
```

<a id="sym-916491"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegate.h, строка 37 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(FVCamCoreChangeActivationResult,FCanChangeActiviationVCamDelegate,const FVCamCoreChangeActivationArgs &)
```

Явное объявление · строки 37–37

```
Объявляет одноадресный делегат. Аргументы объявления — (FVCamCoreChangeActivationResult,FCanChangeActiviationVCamDelegate,const FVCamCoreChangeActivationArgs &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-916492"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegate.h, строка 38 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(FVCamCoreChangeActivationResult,FCanChangeActiviationDynamicVCamDelegate,const FVCamCoreChangeActivationArgs &,Args)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FVCamCoreChangeActivationResult,FCanChangeActiviationDynamicVCamDelegate,const FVCamCoreChangeActivationArgs &,Args). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-916493"></a>

## UE::VCamCore::FUnifiedActivationDelegate::FUnifiedActivationDelegate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegate.h, строка 49 · prototype

```
UE::VCamCore::FUnifiedActivationDelegate::FUnifiedActivationDelegate()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-916494"></a>

## UE::VCamCore::FUnifiedActivationDelegate::FUnifiedActivationDelegate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegate.h, строка 50 · function

```
UE::VCamCore::FUnifiedActivationDelegate::FUnifiedActivationDelegate(FCanChangeActiviationVCamDelegate Delegate)
```

AST · строки 50–50

```
50 Инициализирует — : VariantDelegate(TInPlaceType<FCanChangeActiviationVCamDelegate>(), MoveTemp(Delegate))
50 Пустое тело функции.
```

<a id="sym-916495"></a>

## UE::VCamCore::FUnifiedActivationDelegate::FUnifiedActivationDelegate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegate.h, строка 51 · function

```
UE::VCamCore::FUnifiedActivationDelegate::FUnifiedActivationDelegate(FCanChangeActiviationDynamicVCamDelegate Delegate)
```

AST · строки 51–51

```
51 Инициализирует — : VariantDelegate(TInPlaceType<FCanChangeActiviationDynamicVCamDelegate>(), MoveTemp(Delegate))
51 Пустое тело функции.
```

<a id="sym-916496"></a>

## UE::VCamCore::FUnifiedActivationDelegate::Execute

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegate.h, строка 53 · prototype

```
FVCamCoreChangeActivationResult UE::VCamCore::FUnifiedActivationDelegate::Execute(const FVCamCoreChangeActivationArgs & Args) const
```

[Разбор связанной реализации](symbols-0916.md#sym-915921)

<a id="sym-916497"></a>

## UE::VCamCore::FUnifiedActivationDelegate::IsBound

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegate.h, строка 54 · prototype

```
bool UE::VCamCore::FUnifiedActivationDelegate::IsBound() const
```

[Разбор связанной реализации](symbols-0916.md#sym-915922)

<a id="sym-916498"></a>

## UE::VCamCore::FUnifiedActivationDelegate::IsBoundToObject

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegate.h, строка 55 · prototype

```
bool UE::VCamCore::FUnifiedActivationDelegate::IsBoundToObject(FDelegateUserObjectConst InUserObject) const
```

[Разбор связанной реализации](symbols-0916.md#sym-915923)

<a id="sym-916499"></a>

## UE::VCamCore::FUnifiedActivationDelegate::Unbind

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegate.h, строка 57 · function

```
void UE::VCamCore::FUnifiedActivationDelegate::Unbind()
```

AST · строки 57–57

```
57 Вызывает VariantDelegate.Set<TYPE_OF_NULLPTR>(nullptr)
```

<a id="sym-916500"></a>

## UE::VCamCore::FUnifiedActivationDelegateContainer::Add

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegateContainer.h, строка 26 · prototype

```
FDelegateHandle UE::VCamCore::FUnifiedActivationDelegateContainer::Add(FUnifiedActivationDelegate Delegate)
```

[Разбор связанной реализации](symbols-0916.md#sym-915924)

Комментарий исходника

```
Adds a delegate.
```

<a id="sym-916501"></a>

## UE::VCamCore::FUnifiedActivationDelegateContainer::Remove

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegateContainer.h, строка 29 · prototype

```
void UE::VCamCore::FUnifiedActivationDelegateContainer::Remove(const FDelegateHandle & Handle)
```

[Разбор связанной реализации](symbols-0916.md#sym-915925)

Комментарий исходника

```
Removes a previously bound delegate
```

<a id="sym-916502"></a>

## UE::VCamCore::FUnifiedActivationDelegateContainer::RemoveAll

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegateContainer.h, строка 31 · prototype

```
void UE::VCamCore::FUnifiedActivationDelegateContainer::RemoveAll(FDelegateUserObjectConst UserObject)
```

[Разбор связанной реализации](symbols-0916.md#sym-915926)

Комментарий исходника

```
Removes all delegates bound to UserObject.
```

<a id="sym-916503"></a>

## UE::VCamCore::FUnifiedActivationDelegateContainer::ForEach

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegateContainer.h, строка 37 · function

```
requires std::is_invocable_r_v<EBreakBehavior,TConsumer,const FUnifiedActivationDelegate &> void UE::VCamCore::FUnifiedActivationDelegateContainer::ForEach(TConsumer && Consumer) const
```

AST · строки 37–46

```
39 Перебор — for (const TPair<FDelegateHandle, FUnifiedActivationDelegate>& Pair : Delegates)
41   Если (Consumer(Pair.Value) == EBreakBehavior::Break)
43     Завершает вызов без значения
```

<a id="sym-916504"></a>

## UE::VCamCore::ExecuteUntilFailure

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/UnifiedActivationDelegateContainer.h, строка 58 · prototype

```
TOptional<FVCamCoreChangeActivationResult> UE::VCamCore::ExecuteUntilFailure(const FUnifiedActivationDelegateContainer & Container,const FVCamCoreChangeActivationArgs & Args)
```

[Разбор связанной реализации](symbols-0916.md#sym-915927)

Комментарий исходника

```
Executes all delegates in the container until the first FVCamCoreChangeActivationResult::bCanPerformOperation is false and returns that result.
@return Result of the first FVCamCoreChangeActivationResult::bCanPerformOperation == false.
```

<a id="sym-916505"></a>

## UVCamCoreScriptingFunctionLibrary::AddCanActivateOutputProviderDelegate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/VCamCoreScriptingFunctionLibrary.h, строка 17 · prototype

```
void UVCamCoreScriptingFunctionLibrary::AddCanActivateOutputProviderDelegate(FCanChangeActiviationDynamicVCamDelegate Delegate)
```

[Разбор связанной реализации](symbols-0916.md#sym-915929)

Комментарий исходника

```
Add a delegate with which you can decide whether an output provider can be activated.
```

<a id="sym-916506"></a>

## UVCamCoreScriptingFunctionLibrary::RemoveCanActivateOutputProviderDelegate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/VCamCoreScriptingFunctionLibrary.h, строка 21 · prototype

```
void UVCamCoreScriptingFunctionLibrary::RemoveCanActivateOutputProviderDelegate(UObject * Object)
```

[Разбор связанной реализации](symbols-0916.md#sym-915930)

Комментарий исходника

```
Removes all activation deciding delegates you previously bound to the provider Object.
```

<a id="sym-916507"></a>

## FVCamViewportLocker::ShouldLock

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/VCamViewportLocker.h, строка 32 · function

```
bool FVCamViewportLocker::ShouldLock(EVCamTargetViewportID ViewportID) const
```

AST · строки 32–35

```
34 Возвращает Locks[ViewportID].bLockViewportToCamera
```

<a id="sym-916508"></a>

## FVCamViewportLocker::SetLockState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/VCamViewportLocker.h, строка 37 · function

```
FVCamViewportLocker & FVCamViewportLocker::SetLockState(EVCamTargetViewportID ViewportID,bool bShouldLock)
```

Границы Ctags · строки 37–41

```
39 Записывает в Locks[ViewportID].bLockViewportToCamera значение bShouldLock
40 Возвращает *this
```

<a id="sym-916509"></a>

## operator ==

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/VCamViewportLocker.h, строка 43 · function

```
bool operator ==(const FVCamViewportLocker & Left,const FVCamViewportLocker & Right)
```

AST · строки 43–49

```
45 Возвращает Left.Locks[EVCamTargetViewportID::Viewport1].bLockViewportToCamera == Right.Locks[EVCamTargetViewportID::Viewport1].bLockViewportToCamera && Left.Locks[EVCamTargetViewportID::Viewport2].bLockViewportToCamera == Right.Locks[EVCamTargetViewportID::Viewport2].bLockViewportToCamera && Left.Locks[EVCamTargetViewportID::Viewport3].bLockViewportToCamera == Right.Locks[EVCamTargetViewportID::Viewport3].bLockViewportToCamera && Left.Locks[EVCamTargetViewportID::Viewport4].bLockViewportToCamera == Right.Locks[EVCamTargetViewportID::Viewport4].bLockViewportToCamera
```

<a id="sym-916510"></a>

## operator !=

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/VCamViewportLocker.h, строка 51 · function

```
bool operator !=(const FVCamViewportLocker & Left,const FVCamViewportLocker & Right)
```

AST · строки 51–54

```
53 Возвращает !(Left == Right)
```

<a id="sym-916511"></a>

## FChildWidgetReference::ResolveWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/WidgetReference.h, строка 28 · prototype

```
UWidget * FChildWidgetReference::ResolveWidget(UUserWidget & OwnerWidget) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916098)

<a id="sym-916512"></a>

## FChildWidgetReference::HasNoWidgetSet

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/WidgetReference.h, строка 29 · function

```
bool FChildWidgetReference::HasNoWidgetSet() const
```

Возвращает результат Template.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает Template.IsValid()
```

<a id="sym-916513"></a>

## FVCamChildWidgetReference::ResolveVCamWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/WidgetReference.h, строка 38 · function

```
UVCamWidget * FVCamChildWidgetReference::ResolveVCamWidget(UUserWidget & OwnerWidget) const
```

AST · строки 38–38

```
38 Возвращает Cast<UVCamWidget>(ResolveWidget(OwnerWidget))
```

<a id="sym-916514"></a>

## UWidgetReferenceBlueprintFunctionLibrary::ResolveWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/WidgetReference.h, строка 48 · function

```
UWidget * UWidgetReferenceBlueprintFunctionLibrary::ResolveWidget(const FChildWidgetReference & WidgetReference,UUserWidget * OwnerWidget)
```

AST · строки 48–51

```
50 Возвращает OwnerWidget ? WidgetReference.ResolveWidget(*OwnerWidget) : nullptr
```

<a id="sym-916515"></a>

## UWidgetReferenceBlueprintFunctionLibrary::ResolveVCamWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/WidgetReference.h, строка 54 · function

```
UVCamWidget * UWidgetReferenceBlueprintFunctionLibrary::ResolveVCamWidget(const FVCamChildWidgetReference & WidgetReference,UUserWidget * OwnerWidget)
```

AST · строки 54–57

```
56 Возвращает OwnerWidget ? WidgetReference.ResolveVCamWidget(*OwnerWidget) : nullptr
```

<a id="sym-916516"></a>

## UE::VCamCore::ForEachWidgetToConsiderForVCam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/WidgetTreeUtils.h, строка 14 · prototype

```
void UE::VCamCore::ForEachWidgetToConsiderForVCam(UUserWidget & Widget,TFunctionRef<void (UWidget *)> Callback)
```

Комментарий исходника

```
Calls the callback for each widget, including the children of UUserWidgets.
```

<a id="sym-916517"></a>

## UE::VCamCore::GetWidgetTreeThroughBlueprintAsset

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/Util/WidgetTreeUtils.h, строка 17 · prototype

```
UWidgetTree * UE::VCamCore::GetWidgetTreeThroughBlueprintAsset(UUserWidget & Widget)
```

[Разбор связанной реализации](symbols-0917.md#sym-916118)

<a id="sym-916518"></a>

## AVCamBaseActor::AVCamBaseActor

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamBaseActor.h, строка 20 · prototype

```
AVCamBaseActor::AVCamBaseActor(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0917.md#sym-916119)

<a id="sym-916519"></a>

## AVCamBaseActor::GetVCamComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamBaseActor.h, строка 23 · function

```
UVCamComponent * AVCamBaseActor::GetVCamComponent() const
```

AST · строки 23–23

```
23 Возвращает VCamComponent
```

<a id="sym-916520"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 21 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogVCamComponent,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-916521"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 43 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnComponentReplaced,UVCamComponent *,NewComponent)
```

Явное объявление · строки 43–43

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnComponentReplaced,UVCamComponent *,NewComponent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-916522"></a>

## UVCamComponent::OnComponentCreated

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 84 · prototype

```
void UVCamComponent::OnComponentCreated()
```

[Разбор связанной реализации](symbols-0917.md#sym-916128)

Комментарий исходника

```
~ Begin UActorComponent Interface
```

<a id="sym-916523"></a>

## UVCamComponent::OnComponentDestroyed

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 85 · prototype

```
void UVCamComponent::OnComponentDestroyed(bool bDestroyingHierarchy)
```

[Разбор связанной реализации](symbols-0917.md#sym-916130)

<a id="sym-916524"></a>

## UVCamComponent::OnRegister

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 86 · prototype

```
void UVCamComponent::OnRegister()
```

[Разбор связанной реализации](symbols-0917.md#sym-916131)

<a id="sym-916525"></a>

## UVCamComponent::BeginDestroy

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 87 · prototype

```
void UVCamComponent::BeginDestroy()
```

[Разбор связанной реализации](symbols-0917.md#sym-916132)

<a id="sym-916526"></a>

## UVCamComponent::EndPlay

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 88 · prototype

```
void UVCamComponent::EndPlay(EEndPlayReason::Type Reason)
```

[Разбор связанной реализации](symbols-0917.md#sym-916133)

<a id="sym-916527"></a>

## UVCamComponent::GetComponentInstanceData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 89 · prototype

```
TStructOnScope<FActorComponentInstanceData> UVCamComponent::GetComponentInstanceData() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916134)

<a id="sym-916528"></a>

## UVCamComponent::OnAttachmentChanged

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 93 · prototype

```
void UVCamComponent::OnAttachmentChanged()
```

[Разбор связанной реализации](symbols-0917.md#sym-916140)

Комментарий исходника

```
~ Begin USceneComponent Interface
```

<a id="sym-916529"></a>

## UVCamComponent::Serialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 97 · prototype

```
void UVCamComponent::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0917.md#sym-916141)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-916530"></a>

## UVCamComponent::PostLoad

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 98 · prototype

```
void UVCamComponent::PostLoad()
```

[Разбор связанной реализации](symbols-0917.md#sym-916143)

<a id="sym-916531"></a>

## UVCamComponent::AddReferencedObjects

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 99 · prototype

```
void UVCamComponent::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0917.md#sym-916144)

<a id="sym-916532"></a>

## UVCamComponent::PreSave

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 103 · prototype

```
void UVCamComponent::PreSave(FObjectPreSaveContext SaveContext)
```

[Разбор связанной реализации](symbols-0917.md#sym-916145)

<a id="sym-916533"></a>

## UVCamComponent::CheckForErrors

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 104 · prototype

```
void UVCamComponent::CheckForErrors()
```

[Разбор связанной реализации](symbols-0917.md#sym-916146)

<a id="sym-916534"></a>

## UVCamComponent::PreEditChange

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 105 · prototype

```
void UVCamComponent::PreEditChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0917.md#sym-916147)

<a id="sym-916535"></a>

## UVCamComponent::PreEditChange

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 106 · prototype

```
void UVCamComponent::PreEditChange(FEditPropertyChain & PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0917.md#sym-916148)

<a id="sym-916536"></a>

## UVCamComponent::PostEditChangeProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 107 · prototype

```
void UVCamComponent::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0917.md#sym-916149)

<a id="sym-916537"></a>

## UVCamComponent::PostEditChangeChainProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 108 · prototype

```
void UVCamComponent::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0917.md#sym-916150)

<a id="sym-916538"></a>

## UVCamComponent::OnOutputProvidersEdited

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 109 · prototype

```
void UVCamComponent::OnOutputProvidersEdited(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0917.md#sym-916151)

<a id="sym-916539"></a>

## UVCamComponent::ApplyComponentInstanceData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 113 · prototype

```
void UVCamComponent::ApplyComponentInstanceData(FVCamComponentInstanceData & ComponentInstanceData,ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-0917.md#sym-916135)

Комментарий исходника

```
Applies the component instance cache
```

<a id="sym-916540"></a>

## UVCamComponent::CanUpdate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 115 · prototype

```
bool UVCamComponent::CanUpdate() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916137)

<a id="sym-916541"></a>

## UVCamComponent::Update

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 116 · prototype

```
void UVCamComponent::Update()
```

[Разбор связанной реализации](symbols-0917.md#sym-916161)

<a id="sym-916542"></a>

## UVCamComponent::AddInputMappingContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 121 · prototype

```
void UVCamComponent::AddInputMappingContext(const UVCamModifier * Modifier)
```

[Разбор связанной реализации](symbols-0917.md#sym-916152)

Комментарий исходника

```
Adds the Input Mapping Context from a modifier, if it exists, to the input system
```

<a id="sym-916543"></a>

## UVCamComponent::RemoveInputMappingContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 123 · prototype

```
void UVCamComponent::RemoveInputMappingContext(const UVCamModifier * Modifier)
```

[Разбор связанной реализации](symbols-0917.md#sym-916153)

Комментарий исходника

```
Removes the Input Mapping Context from a modifier, if it exists, from the input system
```

<a id="sym-916544"></a>

## UVCamComponent::AddInputMappingContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 125 · prototype

```
void UVCamComponent::AddInputMappingContext(UInputMappingContext * Context,int32 Priority)
```

[Разбор связанной реализации](symbols-0917.md#sym-916154)

Комментарий исходника

```
Adds an explicitly provided Input Mapping Context to the input system
```

<a id="sym-916545"></a>

## UVCamComponent::RemoveInputMappingContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 127 · prototype

```
void UVCamComponent::RemoveInputMappingContext(UInputMappingContext * Context)
```

[Разбор связанной реализации](symbols-0917.md#sym-916155)

Комментарий исходника

```
Removes an explicitly provided Input Mapping Context to the input system
```

<a id="sym-916546"></a>

## UVCamComponent::SetInputProfileFromName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 134 · prototype

```
bool UVCamComponent::SetInputProfileFromName(const FName ProfileName)
```

[Разбор связанной реализации](symbols-0917.md#sym-916156)

Комментарий исходника

```
Attempts to apply key mapping settings from an input profile defined in VCam Input Settings
Returns whether the profile was found and able to be applied
```

<a id="sym-916547"></a>

## UVCamComponent::AddInputProfileWithCurrentlyActiveMappings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 144 · prototype

```
bool UVCamComponent::AddInputProfileWithCurrentlyActiveMappings(const FName ProfileName,bool bUpdateIfProfileAlreadyExists=true)
```

[Разбор связанной реализации](symbols-0917.md#sym-916157)

Комментарий исходника

```
Tries to add a new Input Profile to the VCam Input Settings and populates it with any currently active player mappable keys
Note: The set of currently active player mappable keys may be larger than the set of mappings in this component's Input Profile

Optionally this function can update an existing profile, this will only add any mappable keys that don't currently exist in the profile but will not remove any existing mappings
Returns whether the profile was successfully added or updated
```

<a id="sym-916548"></a>

## UVCamComponent::SaveCurrentInputProfileToSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 148 · prototype

```
bool UVCamComponent::SaveCurrentInputProfileToSettings(const FName ProfileName) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916158)

Комментарий исходника

```
Saves the current input profile settings to the VCam Input Settings using the provided Profile Name
```

<a id="sym-916549"></a>

## UVCamComponent::GetAllPlayerMappableActionKeyMappings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 152 · prototype

```
TArray<FEnhancedActionKeyMapping> UVCamComponent::GetAllPlayerMappableActionKeyMappings() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916159)

Комментарий исходника

```
Searches the currently active input system for all registered key mappings that are marked as Player Mappable.
```

<a id="sym-916550"></a>

## UVCamComponent::GetPlayerMappedKey

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 157 · prototype

```
FKey UVCamComponent::GetPlayerMappedKey(const FName MappingName) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916160)

Комментарий исходника

```
Searches the currently active input system for the current key mapped to a given input mapping
If there is not a player mapped key, then this will return EKeys::Invalid.
```

<a id="sym-916551"></a>

## UVCamComponent::SetEnabled

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 162 · prototype

```
void UVCamComponent::SetEnabled(bool bNewEnabled)
```

[Разбор связанной реализации](symbols-0917.md#sym-916162)

Комментарий исходника

```
Sets whether the VCamComponent will update every frame
```

<a id="sym-916552"></a>

## UVCamComponent::IsEnabled

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 165 · function

```
bool UVCamComponent::IsEnabled() const
```

AST · строки 165–165

```
165 Возвращает bEnabled
```

<a id="sym-916553"></a>

## UVCamComponent::GetTargetCamera

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 168 · prototype

```
UCineCameraComponent * UVCamComponent::GetTargetCamera() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916163)

<a id="sym-916554"></a>

## UVCamComponent::AddModifier

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 179 · prototype

```
bool UVCamComponent::AddModifier(const FName Name,TSubclassOf<UVCamModifier> ModifierClass,UVCamModifier * & CreatedModifier)
```

[Разбор связанной реализации](symbols-0917.md#sym-916164)

Комментарий исходника

```
Add a modifier to the stack with a given name.
If that name is already in use then the modifier will not be added.
Returns the created modifier if the Add succeeded
```

<a id="sym-916555"></a>

## UVCamComponent::InsertModifier

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 187 · prototype

```
bool UVCamComponent::InsertModifier(const FName Name,int32 Index,TSubclassOf<UVCamModifier> ModifierClass,UVCamModifier * & CreatedModifier)
```

[Разбор связанной реализации](symbols-0917.md#sym-916165)

Комментарий исходника

```
Insert a modifier to the stack with a given name and index.
If that name is already in use then the modifier will not be added.
The index must be between zero and the number of existing modifiers inclusive
Returns the created modifier if the Add succeeded.
```

<a id="sym-916556"></a>

## UVCamComponent::SetModifierIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 190 · prototype

```
bool UVCamComponent::SetModifierIndex(int32 OriginalIndex,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0917.md#sym-916166)

Комментарий исходника

```
Moves an existing modifier in the stack from its current index to a new index
```

<a id="sym-916557"></a>

## UVCamComponent::RemoveAllModifiers

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 194 · prototype

```
void UVCamComponent::RemoveAllModifiers()
```

[Разбор связанной реализации](symbols-0917.md#sym-916167)

Комментарий исходника

```
Remove all Modifiers from the Stack.
```

<a id="sym-916558"></a>

## UVCamComponent::RemoveModifier

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 197 · prototype

```
bool UVCamComponent::RemoveModifier(const UVCamModifier * Modifier)
```

[Разбор связанной реализации](symbols-0917.md#sym-916168)

Комментарий исходника

```
@return Whether the modifier was removed successfully
```

<a id="sym-916559"></a>

## UVCamComponent::RemoveModifierByIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 200 · prototype

```
bool UVCamComponent::RemoveModifierByIndex(const int ModifierIndex)
```

[Разбор связанной реализации](symbols-0917.md#sym-916170)

Комментарий исходника

```
@return Whether the modifier was removed successfully
```

<a id="sym-916560"></a>

## UVCamComponent::RemoveModifierByName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 203 · prototype

```
bool UVCamComponent::RemoveModifierByName(const FName Name)
```

[Разбор связанной реализации](symbols-0917.md#sym-916171)

Комментарий исходника

```
@return Whether the modifier was removed successfully.
```

<a id="sym-916561"></a>

## UVCamComponent::GetNumberOfModifiers

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 206 · prototype

```
int32 UVCamComponent::GetNumberOfModifiers() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916173)

<a id="sym-916562"></a>

## UVCamComponent::GetAllModifiers

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 213 · prototype

```
void UVCamComponent::GetAllModifiers(TArray<UVCamModifier * > & Modifiers) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916174)

Комментарий исходника

```
Returns all the Modifiers in the Component's Stack
Note: It's possible not all Modifiers will be valid (such as if the user has not set a class for the modifier in the details panel)
```

<a id="sym-916563"></a>

## UVCamComponent::GetAllModifierNames

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 217 · prototype

```
TArray<FName> UVCamComponent::GetAllModifierNames() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916175)

Комментарий исходника

```
Returns all the modifier names used to identifying connection points.
```

<a id="sym-916564"></a>

## UVCamComponent::GetModifierStack

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 219 · function

```
const TArray<FModifierStackEntry> & UVCamComponent::GetModifierStack() const
```

Границы Ctags · строки 219–219

```
219 Возвращает ModifierStack
```

<a id="sym-916565"></a>

## UVCamComponent::GetModifierByIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 223 · prototype

```
UVCamModifier * UVCamComponent::GetModifierByIndex(const int32 Index) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916177)

Комментарий исходника

```
Returns the Modifier in the Stack with the given index if it exist.
```

<a id="sym-916566"></a>

## UVCamComponent::GetModifierByName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 226 · prototype

```
UVCamModifier * UVCamComponent::GetModifierByName(const FName Name) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916178)

Комментарий исходника

```
Tries to find a Modifier in the Stack with the given name. The returned Modifier must be checked before it is used.
```

<a id="sym-916567"></a>

## UVCamComponent::GetModifiersByClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 229 · prototype

```
void UVCamComponent::GetModifiersByClass(TSubclassOf<UVCamModifier> ModifierClass,TArray<UVCamModifier * > & FoundModifiers) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916180)

Комментарий исходника

```
Given a specific Modifier class, returns a list of matching Modifiers
```

<a id="sym-916568"></a>

## UVCamComponent::GetModifiersByInterface

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 232 · prototype

```
void UVCamComponent::GetModifiersByInterface(TSubclassOf<UInterface> InterfaceClass,TArray<UVCamModifier * > & FoundModifiers) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916181)

Комментарий исходника

```
Given a specific Interface class, returns a list of matching Modifiers
```

<a id="sym-916569"></a>

## UVCamComponent::SetModifierContextClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 240 · prototype

```
void UVCamComponent::SetModifierContextClass(TSubclassOf<UVCamModifierContext> ContextClass,UVCamModifierContext * & CreatedContext)
```

[Разбор связанной реализации](symbols-0917.md#sym-916182)

Комментарий исходника

```
Sets the Modifier Context to a new instance of the provided class
@param ContextClass The Class to create the context from
@param CreatedContext The created Context, can be invalid if Context Class was None
```

<a id="sym-916570"></a>

## UVCamComponent::GetModifierContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 247 · prototype

```
UVCamModifierContext * UVCamComponent::GetModifierContext() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916183)

Комментарий исходника

```
Get the current Modifier Context
@return Current Context
```

<a id="sym-916571"></a>

## UVCamComponent::AddOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 253 · prototype

```
bool UVCamComponent::AddOutputProvider(TSubclassOf<UVCamOutputProviderBase> ProviderClass,UVCamOutputProviderBase * & CreatedProvider)
```

[Разбор связанной реализации](symbols-0917.md#sym-916184)

<a id="sym-916572"></a>

## UVCamComponent::InsertOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 255 · prototype

```
bool UVCamComponent::InsertOutputProvider(int32 Index,TSubclassOf<UVCamOutputProviderBase> ProviderClass,UVCamOutputProviderBase * & CreatedProvider)
```

[Разбор связанной реализации](symbols-0917.md#sym-916185)

<a id="sym-916573"></a>

## UVCamComponent::SetOutputProviderIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 258 · prototype

```
bool UVCamComponent::SetOutputProviderIndex(int32 OriginalIndex,int32 NewIndex)
```

[Разбор связанной реализации](symbols-0917.md#sym-916186)

Комментарий исходника

```
Moves an existing Output Provider in the stack from its current index to a new index
```

<a id="sym-916574"></a>

## UVCamComponent::RemoveAllOutputProviders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 261 · prototype

```
void UVCamComponent::RemoveAllOutputProviders()
```

[Разбор связанной реализации](symbols-0917.md#sym-916187)

<a id="sym-916575"></a>

## UVCamComponent::RemoveOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 263 · prototype

```
bool UVCamComponent::RemoveOutputProvider(const UVCamOutputProviderBase * Provider)
```

[Разбор связанной реализации](symbols-0917.md#sym-916188)

<a id="sym-916576"></a>

## UVCamComponent::RemoveOutputProviderByIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 265 · prototype

```
bool UVCamComponent::RemoveOutputProviderByIndex(const int32 ProviderIndex)
```

[Разбор связанной реализации](symbols-0917.md#sym-916190)

<a id="sym-916577"></a>

## UVCamComponent::GetNumberOfOutputProviders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 268 · prototype

```
int32 UVCamComponent::GetNumberOfOutputProviders() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916191)

<a id="sym-916578"></a>

## UVCamComponent::GetAllOutputProviders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 270 · prototype

```
void UVCamComponent::GetAllOutputProviders(TArray<UVCamOutputProviderBase * > & Providers) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916192)

<a id="sym-916579"></a>

## UVCamComponent::GetOutputProviders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 271 · function

```
const TArray<TObjectPtr<UVCamOutputProviderBase>> & UVCamComponent::GetOutputProviders() const
```

Границы Ctags · строки 271–271

```
271 Возвращает OutputProviders
```

<a id="sym-916580"></a>

## UVCamComponent::GetOutputProviderByIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 274 · prototype

```
UVCamOutputProviderBase * UVCamComponent::GetOutputProviderByIndex(const int32 ProviderIndex) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916193)

<a id="sym-916581"></a>

## UVCamComponent::GetOutputProvidersByClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 276 · prototype

```
void UVCamComponent::GetOutputProvidersByClass(TSubclassOf<UVCamOutputProviderBase> ProviderClass,TArray<UVCamOutputProviderBase * > & FoundProviders) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916194)

<a id="sym-916582"></a>

## UVCamComponent::ApplyInputProfile

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 279 · prototype

```
void UVCamComponent::ApplyInputProfile()
```

[Разбор связанной реализации](symbols-0917.md#sym-916209)

Комментарий исходника

```
Call this after modifying the InputProfile in code to update the player mapped keys
```

<a id="sym-916583"></a>

## UVCamComponent::GetLiveLinkDataForCurrentFrame

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 283 · prototype

```
bool UVCamComponent::GetLiveLinkDataForCurrentFrame(FLiveLinkCameraBlueprintData & LiveLinkData)
```

[Разбор связанной реализации](symbols-0917.md#sym-916202)

Комментарий исходника

```
@return Whether LiveLinkData has a valid result.
```

<a id="sym-916584"></a>

## UVCamComponent::RegisterObjectForInput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 294 · prototype

```
void UVCamComponent::RegisterObjectForInput(UObject * Object)
```

[Разбор связанной реализации](symbols-0917.md#sym-916204)

Комментарий исходника

```
Registers the given object with the VCamComponent's Input Component
This allows dynamic input bindings such as input events in blueprints to work correctly
Note: Ensure you call UnregisterObjectForInput when you are finished with the object
otherwise input events will still fire until GC actually destroys the object

@param Object The object to register
```

<a id="sym-916585"></a>

## UVCamComponent::UnregisterObjectForInput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 302 · prototype

```
void UVCamComponent::UnregisterObjectForInput(UObject * Object) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916205)

Комментарий исходника

```
Unregisters the given object with the VCamComponent's Input Component

@param Object The object to unregister
```

<a id="sym-916586"></a>

## UVCamComponent::GetPlayerMappableKeys

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 310 · prototype

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS TArray<FEnhancedActionKeyMapping> UVCamComponent::GetPlayerMappableKeys() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916206)

Комментарий исходника

```
Returns a list of all player mappable keys that have been registered
```

<a id="sym-916587"></a>

## UVCamComponent::InjectInputForAction

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 317 · prototype

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS void UVCamComponent::InjectInputForAction(const UInputAction * Action,FInputActionValue RawValue,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

[Разбор связанной реализации](symbols-0917.md#sym-916207)

Комментарий исходника

```
Injects an input action.
```

<a id="sym-916588"></a>

## UVCamComponent::InjectInputVectorForAction

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 323 · prototype

```
void UVCamComponent::InjectInputVectorForAction(const UInputAction * Action,FVector Value,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

[Разбор связанной реализации](symbols-0917.md#sym-916208)

Комментарий исходника

```
Injects an input vector for action.
```

<a id="sym-916589"></a>

## UVCamComponent::GetRole

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 330 · function

```
FGameplayTag UVCamComponent::GetRole() const
```

AST · строки 330–330

```
330 Возвращает Role
```

<a id="sym-916590"></a>

## UVCamComponent::SetRole

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 332 · function

```
void UVCamComponent::SetRole(FGameplayTag Value)
```

Выполняет присваивание Role из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 332–332

```
332 Записывает в Role значение Value
```

<a id="sym-916591"></a>

## UVCamComponent::GetLiveLinkSubobject

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 335 · function

```
FLiveLinkSubjectName UVCamComponent::GetLiveLinkSubobject() const
```

AST · строки 335–335

```
335 Возвращает LiveLinkSubject
```

<a id="sym-916592"></a>

## UVCamComponent::SetLiveLinkSubobject

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 337 · function

```
void UVCamComponent::SetLiveLinkSubobject(FLiveLinkSubjectName Value)
```

Выполняет присваивание LiveLinkSubject из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 337–337

```
337 Записывает в LiveLinkSubject значение Value
```

<a id="sym-916593"></a>

## UVCamComponent::GetDisableComponentWhenSpawnedBySequencer

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 340 · function

```
bool UVCamComponent::GetDisableComponentWhenSpawnedBySequencer() const
```

AST · строки 340–340

```
340 Возвращает bDisableComponentWhenSpawnedBySequencer
```

<a id="sym-916594"></a>

## UVCamComponent::SetDisableComponentWhenSpawnedBySequencer

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 342 · function

```
void UVCamComponent::SetDisableComponentWhenSpawnedBySequencer(bool bValue)
```

Выполняет присваивание bDisableComponentWhenSpawnedBySequencer из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 342–342

```
342 Записывает в bDisableComponentWhenSpawnedBySequencer значение bValue
```

<a id="sym-916595"></a>

## UVCamComponent::GetRecordAsCineCamera

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 345 · function

```
bool UVCamComponent::GetRecordAsCineCamera() const
```

AST · строки 345–345

```
345 Возвращает bRecordAsCineCamera
```

<a id="sym-916596"></a>

## UVCamComponent::SetRecordAsCineCamera

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 347 · function

```
void UVCamComponent::SetRecordAsCineCamera(bool bValue)
```

Выполняет присваивание bRecordAsCineCamera из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 347–347

```
347 Записывает в bRecordAsCineCamera значение bValue
```

<a id="sym-916597"></a>

## UVCamComponent::GetDisableOutputOnMultiUserReceiver

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 350 · function

```
bool UVCamComponent::GetDisableOutputOnMultiUserReceiver() const
```

AST · строки 350–350

```
350 Возвращает bDisableOutputOnMultiUserReceiver
```

<a id="sym-916598"></a>

## UVCamComponent::SetDisableOutputOnMultiUserReceiver

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 352 · function

```
void UVCamComponent::SetDisableOutputOnMultiUserReceiver(bool bValue)
```

Выполняет присваивание bDisableOutputOnMultiUserReceiver из bValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 352–352

```
352 Записывает в bDisableOutputOnMultiUserReceiver значение bValue
```

<a id="sym-916599"></a>

## UVCamComponent::GetInputProfile

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 355 · function

```
const FVCamInputProfile & UVCamComponent::GetInputProfile() const
```

Границы Ctags · строки 355–355

```
355 Возвращает InputProfile
```

<a id="sym-916600"></a>

## UVCamComponent::SetInputProfile

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 357 · prototype

```
void UVCamComponent::SetInputProfile(const FVCamInputProfile & NewInputProfile)
```

[Разбор связанной реализации](symbols-0917.md#sym-916196)

<a id="sym-916601"></a>

## UVCamComponent::GetInputDeviceSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 361 · prototype

```
const FVCamInputDeviceConfig & UVCamComponent::GetInputDeviceSettings() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916197)

Комментарий исходника

```
Gets the current input device settings being used (if this component is enabled) or that will be used (if not enabled).
```

<a id="sym-916602"></a>

## UVCamComponent::SetInputDeviceSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 364 · prototype

```
void UVCamComponent::SetInputDeviceSettings(const FVCamInputDeviceConfig & NewInputProfile)
```

[Разбор связанной реализации](symbols-0917.md#sym-916198)

Комментарий исходника

```
Propagates devices settings all the way to the player input. Causes input to be filtered / consumed differently.
```

<a id="sym-916603"></a>

## UVCamComponent::GetInputComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 366 · function

```
UInputComponent * UVCamComponent::GetInputComponent() const
```

AST · строки 366–366

```
366 Возвращает InputComponent
```

<a id="sym-916604"></a>

## UVCamComponent::GetSubsystemArray

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 372 · prototype

```
TArray<UVCamSubsystem * > UVCamComponent::GetSubsystemArray(const TSubclassOf<UVCamSubsystem> & Class) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916199)

Комментарий исходника

```
Gets all subsystems implementing this interface
```

<a id="sym-916605"></a>

## UVCamComponent::GetInputVCamSubsystem

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 376 · prototype

```
UInputVCamSubsystem * UVCamComponent::GetInputVCamSubsystem() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916200)

Комментарий исходника

```
Gets the subsystem responsible for input handling.
```

<a id="sym-916606"></a>

## UVCamComponent::GetSubsystem

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 379 · function

```
TSubsystemClass * UVCamComponent::GetSubsystem(const TSubclassOf<TSubsystemClass> & SubsystemClass) const
```

Возвращает результат SubsystemCollection.GetSubsystem с аргументами SubsystemClass. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 379–379

```
379 Возвращает SubsystemCollection.GetSubsystem(SubsystemClass)
```

<a id="sym-916607"></a>

## UVCamComponent::IsInitialized

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 384 · function

```
bool UVCamComponent::IsInitialized() const
```

AST · строки 384–384

```
384 Возвращает bIsInitialized
```

<a id="sym-916608"></a>

## UVCamComponent::GetViewportLockState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 385 · function

```
const FVCamViewportLocker & UVCamComponent::GetViewportLockState() const
```

Границы Ctags · строки 385–385

```
385 Возвращает ViewportLocker
```

<a id="sym-916609"></a>

## UVCamComponent::SetViewportLockState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 386 · prototype

```
void UVCamComponent::SetViewportLockState(const FVCamViewportLocker & NewLockState)
```

[Разбор связанной реализации](symbols-0917.md#sym-916201)

<a id="sym-916610"></a>

## UVCamComponent::GetVCamWorld

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 390 · function

```
UWorld * UVCamComponent::GetVCamWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 390–390

```
390 Возвращает GetWorld()
```

<a id="sym-916611"></a>

## UVCamComponent::SetupVCamSystemsIfNeeded

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 524 · prototype

```
void UVCamComponent::SetupVCamSystemsIfNeeded()
```

[Разбор связанной реализации](symbols-0917.md#sym-916212)

Комментарий исходника

```
Creates the InputComponent and binds global delegates.
It is safe to call this multiple times.
```

<a id="sym-916612"></a>

## UVCamComponent::CleanupRegisteredDelegates

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 525 · prototype

```
void UVCamComponent::CleanupRegisteredDelegates()
```

[Разбор связанной реализации](symbols-0917.md#sym-916213)

<a id="sym-916613"></a>

## UVCamComponent::LateInitForBlueprintCreatedVCam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 528 · prototype

```
void UVCamComponent::LateInitForBlueprintCreatedVCam()
```

[Разбор связанной реализации](symbols-0917.md#sym-916138)

Комментарий исходника

```
Runs initialization logic for construction script created VCams.
```

<a id="sym-916614"></a>

## UVCamComponent::EnsureInitializedIfAllowed

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 531 · prototype

```
void UVCamComponent::EnsureInitializedIfAllowed()
```

[Разбор связанной реализации](symbols-0917.md#sym-916214)

Комментарий исходника

```
Calls Initialize if not already initialized and this component is enabled.
```

<a id="sym-916615"></a>

## UVCamComponent::Initialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 533 · prototype

```
void UVCamComponent::Initialize()
```

[Разбор связанной реализации](symbols-0917.md#sym-916215)

Комментарий исходника

```
Initializes the input system, modifiers, output providers, and locks the viewport if needed.
```

<a id="sym-916616"></a>

## UVCamComponent::InitModifiers

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 535 · prototype

```
void UVCamComponent::InitModifiers()
```

[Разбор связанной реализации](symbols-0917.md#sym-916216)

Комментарий исходника

```
Calls Initialize on all modifiers if this has not yet been done previously.
```

<a id="sym-916617"></a>

## UVCamComponent::InitOutputProviders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 537 · prototype

```
void UVCamComponent::InitOutputProviders()
```

[Разбор связанной реализации](symbols-0917.md#sym-916217)

Комментарий исходника

```
Calls Initialize on all output providers if this has not yet been done previously.
```

<a id="sym-916618"></a>

## UVCamComponent::Deinitialize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 540 · prototype

```
void UVCamComponent::Deinitialize()
```

[Разбор связанной реализации](symbols-0917.md#sym-916218)

Комментарий исходника

```
De-initializes all systems initialized in Initialize().
```

<a id="sym-916619"></a>

## UVCamComponent::ReinitializeInput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 543 · prototype

```
void UVCamComponent::ReinitializeInput(TArray<TObjectPtr<UInputMappingContext>> InputContextsToReapply)
```

[Разбор связанной реализации](symbols-0917.md#sym-916219)

Комментарий исходника

```
Called as part of applying component instance data
```

<a id="sym-916620"></a>

## UVCamComponent::SyncInputSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 545 · prototype

```
void UVCamComponent::SyncInputSettings()
```

[Разбор связанной реализации](symbols-0917.md#sym-916220)

<a id="sym-916621"></a>

## UVCamComponent::TickModifierStack

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 547 · prototype

```
void UVCamComponent::TickModifierStack(float DeltaTime)
```

[Разбор связанной реализации](symbols-0917.md#sym-916221)

<a id="sym-916622"></a>

## UVCamComponent::TickOutputProviders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 548 · prototype

```
void UVCamComponent::TickOutputProviders(float DeltaTime)
```

[Разбор связанной реализации](symbols-0917.md#sym-916222)

<a id="sym-916623"></a>

## UVCamComponent::TickSubsystems

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 549 · prototype

```
void UVCamComponent::TickSubsystems(float DeltaTime)
```

[Разбор связанной реализации](symbols-0917.md#sym-916223)

<a id="sym-916624"></a>

## UVCamComponent::CopyLiveLinkDataToCamera

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 551 · prototype

```
void UVCamComponent::CopyLiveLinkDataToCamera(const FLiveLinkCameraBlueprintData & LiveLinkData,UCineCameraComponent * CameraComponent)
```

[Разбор связанной реализации](symbols-0917.md#sym-916225)

<a id="sym-916625"></a>

## UVCamComponent::GetDeltaTime

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 553 · prototype

```
float UVCamComponent::GetDeltaTime()
```

[Разбор связанной реализации](symbols-0917.md#sym-916226)

<a id="sym-916626"></a>

## UVCamComponent::UnlockAllViewports

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 554 · prototype

```
void UVCamComponent::UnlockAllViewports()
```

Реализация для этой записи пока не установлена.

<a id="sym-916627"></a>

## UVCamComponent::DestroyOutputProvider

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 555 · prototype

```
void UVCamComponent::DestroyOutputProvider(UVCamOutputProviderBase * Provider)
```

[Разбор связанной реализации](symbols-0917.md#sym-916227)

<a id="sym-916628"></a>

## UVCamComponent::ValidateModifierStack

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 559 · prototype

```
void UVCamComponent::ValidateModifierStack(const FString BaseName="NewModifier")
```

[Разбор связанной реализации](symbols-0917.md#sym-916228)

Комментарий исходника

```
Use the Saved Modifier Stack from PreEditChange to find the modified entry and then ensure the modified entry's name is unique
If a new modifier has been created then its name will be defaulted to BaseName
```

<a id="sym-916629"></a>

## UVCamComponent::DoesNameExistInSavedStack

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 560 · prototype

```
bool UVCamComponent::DoesNameExistInSavedStack(const FName InName) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916229)

<a id="sym-916630"></a>

## UVCamComponent::FindModifiedStackEntry

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 561 · prototype

```
void UVCamComponent::FindModifiedStackEntry(int32 & ModifiedStackIndex,bool & bIsNewEntry) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916231)

<a id="sym-916631"></a>

## UVCamComponent::OnMapChanged

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 564 · prototype

```
void UVCamComponent::OnMapChanged(UWorld * World,EMapChangeType ChangeType)
```

[Разбор связанной реализации](symbols-0917.md#sym-916232)

<a id="sym-916632"></a>

## UVCamComponent::OnBeginPIE

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 566 · prototype

```
void UVCamComponent::OnBeginPIE(const bool bInIsSimulating)
```

[Разбор связанной реализации](symbols-0917.md#sym-916233)

<a id="sym-916633"></a>

## UVCamComponent::OnEndPIE

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 567 · prototype

```
void UVCamComponent::OnEndPIE(const bool bInIsSimulating)
```

[Разбор связанной реализации](symbols-0917.md#sym-916234)

<a id="sym-916634"></a>

## UVCamComponent::HandleCameraComponentEventData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 570 · prototype

```
void UVCamComponent::HandleCameraComponentEventData(const FConcertSessionContext & InEventContext,const FMultiUserVCamCameraComponentEvent & InEvent)
```

[Разбор связанной реализации](symbols-0917.md#sym-916239)

Комментарий исходника

```
Multi-user support
```

<a id="sym-916635"></a>

## UVCamComponent::SessionStartup

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 572 · prototype

```
void UVCamComponent::SessionStartup(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0917.md#sym-916236)

<a id="sym-916636"></a>

## UVCamComponent::SessionShutdown

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 573 · prototype

```
void UVCamComponent::SessionShutdown(TSharedRef<IConcertClientSession> InSession)
```

[Разбор связанной реализации](symbols-0917.md#sym-916237)

<a id="sym-916637"></a>

## UVCamComponent::GetNameForMultiUser

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 575 · prototype

```
FString UVCamComponent::GetNameForMultiUser() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916238)

<a id="sym-916638"></a>

## UVCamComponent::MultiUserStartup

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 577 · prototype

```
void UVCamComponent::MultiUserStartup()
```

[Разбор связанной реализации](symbols-0917.md#sym-916240)

<a id="sym-916639"></a>

## UVCamComponent::MultiUserShutdown

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 578 · prototype

```
void UVCamComponent::MultiUserShutdown()
```

[Разбор связанной реализации](symbols-0917.md#sym-916241)

<a id="sym-916640"></a>

## UVCamComponent::SendCameraDataViaMultiUser

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 594 · prototype

```
void UVCamComponent::SendCameraDataViaMultiUser()
```

[Разбор связанной реализации](symbols-0917.md#sym-916242)

Комментарий исходника

```
Send the current camera state via Multi-user if connected and in a
```

<a id="sym-916641"></a>

## UVCamComponent::ShouldUpdateOutputProviders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 597 · prototype

```
bool UVCamComponent::ShouldUpdateOutputProviders() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916243)

Комментарий исходника

```
Can return false if we're in a multi-user session and the user configured us not to update.
```

<a id="sym-916642"></a>

## UVCamComponent::ShouldEvaluateModifierStack

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 599 · prototype

```
bool UVCamComponent::ShouldEvaluateModifierStack() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916244)

Комментарий исходника

```
Can return false if we're in a multi-user session and the user configured us not to update.
```

<a id="sym-916643"></a>

## UVCamComponent::IsMultiUserSession

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 600 · prototype

```
bool UVCamComponent::IsMultiUserSession() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916245)

<a id="sym-916644"></a>

## UVCamComponent::IsCameraInVPRole

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 601 · prototype

```
bool UVCamComponent::IsCameraInVPRole() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916246)

<a id="sym-916645"></a>

## UVCamComponent::HandleObjectReplaced

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 604 · prototype

```
void UVCamComponent::HandleObjectReplaced(const TMap<UObject *,UObject * > & ReplacementMap)
```

[Разбор связанной реализации](symbols-0917.md#sym-916247)

Комментарий исходника

```
Detect when this instance replaces an old instance and calls NotifyComponentWasReplaced on the old instance.
```

<a id="sym-916646"></a>

## UVCamComponent::NotifyComponentWasReplaced

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 606 · prototype

```
void UVCamComponent::NotifyComponentWasReplaced(UVCamComponent * ReplacementComponent)
```

[Разбор связанной реализации](symbols-0917.md#sym-916248)

Комментарий исходника

```
When another component replaces us, get a notification so we can clean up
```

<a id="sym-916647"></a>

## UVCamComponent::RegisterInputComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 609 · prototype

```
void UVCamComponent::RegisterInputComponent()
```

[Разбор связанной реализации](symbols-0917.md#sym-916249)

Комментарий исходника

```
Utility functions for registering and unregistering our input component with the correct input system
```

<a id="sym-916648"></a>

## UVCamComponent::UnregisterInputComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 610 · prototype

```
void UVCamComponent::UnregisterInputComponent()
```

[Разбор связанной реализации](symbols-0917.md#sym-916250)

<a id="sym-916649"></a>

## UVCamComponent::RefreshInitializationState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 613 · prototype

```
void UVCamComponent::RefreshInitializationState()
```

[Разбор связанной реализации](symbols-0917.md#sym-916251)

Комментарий исходника

```
Called after an undo, or applying instance cache. Calls Initialize or Deinitialize if needed based on bEnabled.
```

<a id="sym-916650"></a>

## UVCamComponent::OnPreSaveWorld

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 618 · prototype

```
void UVCamComponent::OnPreSaveWorld(UWorld * World,FObjectPreSaveContext ObjectPreSaveContext)
```

[Разбор связанной реализации](symbols-0917.md#sym-916252)

Комментарий исходника

```
Removes the transient asset users data so it is not saved into the map.
```

<a id="sym-916651"></a>

## UVCamComponent::OnPostSaveWorld

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 620 · prototype

```
void UVCamComponent::OnPostSaveWorld(UWorld * World,FObjectPostSaveContext ObjectPostSaveContext)
```

[Разбор связанной реализации](symbols-0917.md#sym-916253)

Комментарий исходника

```
Adds back the transient asset users data that was removed in OnPreSaveWorld.
```

<a id="sym-916652"></a>

## UVCamComponent::AddAssetUserDataConditionally

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 623 · prototype

```
void UVCamComponent::AddAssetUserDataConditionally()
```

[Разбор связанной реализации](symbols-0917.md#sym-916254)

Комментарий исходника

```
Adds UVCamBlueprintAssetUserData to this component if it was created by Blueprints. Allows detection of undoing placing the owning actor.
```

<a id="sym-916653"></a>

## UVCamComponent::RemoveAssetUserData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 624 · prototype

```
void UVCamComponent::RemoveAssetUserData()
```

[Разбор связанной реализации](symbols-0917.md#sym-916255)

<a id="sym-916654"></a>

## UVCamComponent::OnAssetUserDataPostEditUndo

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponent.h, строка 627 · prototype

```
void UVCamComponent::OnAssetUserDataPostEditUndo()
```

[Разбор связанной реализации](symbols-0917.md#sym-916256)

Комментарий исходника

```
Deinitializes this VCam if the owning actor was removed by an undo operation.
```

<a id="sym-916655"></a>

## FVCamComponentInstanceData::FVCamComponentInstanceData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponentInstanceData.h, строка 19 · prototype

```
FVCamComponentInstanceData::FVCamComponentInstanceData()
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-916656"></a>

## FVCamComponentInstanceData::FVCamComponentInstanceData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponentInstanceData.h, строка 20 · prototype

```
FVCamComponentInstanceData::FVCamComponentInstanceData(const UVCamComponent * SourceComponent)
```

[Разбор связанной реализации](symbols-0917.md#sym-916257)

<a id="sym-916657"></a>

## FVCamComponentInstanceData::ContainsData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponentInstanceData.h, строка 22 · prototype

```
bool FVCamComponentInstanceData::ContainsData() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916258)

<a id="sym-916658"></a>

## FVCamComponentInstanceData::ApplyToComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponentInstanceData.h, строка 23 · prototype

```
void FVCamComponentInstanceData::ApplyToComponent(UActorComponent * Component,const ECacheApplyPhase CacheApplyPhase)
```

[Разбор связанной реализации](symbols-0917.md#sym-916259)

<a id="sym-916659"></a>

## FVCamComponentInstanceData::AddReferencedObjects

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamComponentInstanceData.h, строка 24 · prototype

```
void FVCamComponentInstanceData::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0917.md#sym-916260)

<a id="sym-916660"></a>

## FMultiUserVCamCameraFocusData::FMultiUserVCamCameraFocusData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamMultiUser.h, строка 24 · prototype

```
FMultiUserVCamCameraFocusData::FMultiUserVCamCameraFocusData()
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-916661"></a>

## FMultiUserVCamCameraFocusData::FMultiUserVCamCameraFocusData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamMultiUser.h, строка 25 · prototype

```
FMultiUserVCamCameraFocusData::FMultiUserVCamCameraFocusData(const UCineCameraComponent * InCineCameraComponent)
```

[Разбор связанной реализации](symbols-0917.md#sym-916278)

<a id="sym-916662"></a>

## FMultiUserVCamCameraFocusData::ToCameraFocusSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamMultiUser.h, строка 27 · prototype

```
FCameraFocusSettings FMultiUserVCamCameraFocusData::ToCameraFocusSettings() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916279)

<a id="sym-916663"></a>

## FMultiUserVCamCameraData::FMultiUserVCamCameraData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamMultiUser.h, строка 57 · function

```
FMultiUserVCamCameraData::FMultiUserVCamCameraData()
```

AST · строки 57–69

```
58 Инициализирует — : CameraActorLocation(FVector::ZeroVector) , CameraActorRotation(FRotator::ZeroRotator) , CameraComponentLocation(FVector::ZeroVector) , CameraComponentRotation(FRotator::ZeroRotator) , CurrentAperture(0.f) , CurrentFocalLength(0.f) , bOverride_NearClipPlane(false) , bOverride_CameraISO(false) , CustomNearClipPlane(1.0f) , CameraISO(100.0f) , AutoExposureBias(1.0f)
69 Пустое тело функции.
```

<a id="sym-916664"></a>

## FMultiUserVCamCameraData::FMultiUserVCamCameraData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamMultiUser.h, строка 70 · prototype

```
FMultiUserVCamCameraData::FMultiUserVCamCameraData(const AActor * InOwner,const UCineCameraComponent * InCineCameraComponent)
```

[Разбор связанной реализации](symbols-0917.md#sym-916280)

<a id="sym-916665"></a>

## FMultiUserVCamCameraData::ApplyTo

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamMultiUser.h, строка 72 · prototype

```
void FMultiUserVCamCameraData::ApplyTo(AActor * InOwner,UCineCameraComponent * InCineCameraComponent) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916281)

<a id="sym-916666"></a>

## UVCamSubsystem::GetVCamComponent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamSubsystem.h, строка 18 · prototype

```
UVCamComponent * UVCamSubsystem::GetVCamComponent() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916282)

<a id="sym-916667"></a>

## UVCamSubsystem::OnUpdate

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCore/Public/VCamSubsystem.h, строка 21 · function

```
void UVCamSubsystem::OnUpdate(float DeltaTime)
```

AST · строки 21–21

```
21 Пустое тело функции.
```

<a id="sym-916668"></a>

## UAssetDefinition_EditorOnlyModifier::GetAssetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_EditorOnlyModifier.cpp, строка 11 · function

```
FText UAssetDefinition_EditorOnlyModifier::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "EditorOnlyModifier_AssetName", "VCam Editor Only Modifier". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 11–14

```
13 Возвращает LOCTEXT("EditorOnlyModifier_AssetName", "VCam Editor Only Modifier")
```

<a id="sym-916669"></a>

## UAssetDefinition_EditorOnlyModifier::GetAssetClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_EditorOnlyModifier.cpp, строка 16 · function

```
TSoftClassPtr<UObject> UAssetDefinition_EditorOnlyModifier::GetAssetClass() const
```

Возвращает результат UEditorOnlyVCamModifierBlueprint::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–19

```
18 Возвращает UEditorOnlyVCamModifierBlueprint::StaticClass()
```

<a id="sym-916670"></a>

## UAssetDefinition_EditorOnlyModifier::GetAssetCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_EditorOnlyModifier.cpp, строка 21 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EditorOnlyModifier::GetAssetCategories() const
```

AST · строки 21–29

```
23 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(FAssetCategoryPath(LOCTEXT("EditorOnlyModifier_AssetCategory", "Virtual Production")), LOCTEXT("EditorOnlyModifier_CategorySection", "Virtual Camera"), ECategoryMenuType::Section) };
28 Возвращает Categories
```

<a id="sym-916671"></a>

## UAssetDefinition_EditorOnlyModifier::GetFactoryForBlueprintType

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_EditorOnlyModifier.cpp, строка 31 · function

```
UFactory * UAssetDefinition_EditorOnlyModifier::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

AST · строки 31–36

```
33 Объявляет — UEditorOnlyModifierFactory* BlueprintFactory = NewObject<UEditorOnlyModifierFactory>();
34 Записывает в BlueprintFactory->ParentClass значение TSubclassOf<UEditorOnlyVCamModifier>(*InBlueprint->GeneratedClass)
35 Возвращает BlueprintFactory
```

<a id="sym-916672"></a>

## UAssetDefinition_EditorOnlyModifier::GetAssetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_EditorOnlyModifier.h, строка 15 · prototype

```
FText UAssetDefinition_EditorOnlyModifier::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916668)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-916673"></a>

## UAssetDefinition_EditorOnlyModifier::GetAssetClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_EditorOnlyModifier.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_EditorOnlyModifier::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916669)

<a id="sym-916674"></a>

## UAssetDefinition_EditorOnlyModifier::GetAssetCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_EditorOnlyModifier.h, строка 17 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_EditorOnlyModifier::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916670)

<a id="sym-916675"></a>

## UAssetDefinition_EditorOnlyModifier::GetFactoryForBlueprintType

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_EditorOnlyModifier.h, строка 18 · prototype

```
UFactory * UAssetDefinition_EditorOnlyModifier::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916671)

<a id="sym-916676"></a>

## UAssetDefinition_VCamModifier::GetAssetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamModifier.cpp, строка 10 · function

```
FText UAssetDefinition_VCamModifier::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "VCamModifier_AssetName", "VCam Modifier". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("VCamModifier_AssetName", "VCam Modifier")
```

<a id="sym-916677"></a>

## UAssetDefinition_VCamModifier::GetAssetClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamModifier.cpp, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_VCamModifier::GetAssetClass() const
```

Возвращает результат UVCamBlueprintModifier::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UVCamBlueprintModifier::StaticClass()
```

<a id="sym-916678"></a>

## UAssetDefinition_VCamModifier::GetAssetCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamModifier.cpp, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_VCamModifier::GetAssetCategories() const
```

AST · строки 20–28

```
22 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(FAssetCategoryPath(LOCTEXT("VCamModifier_AssetCategory", "Virtual Production")), LOCTEXT("VCamModifier_CategorySection", "Virtual Camera"), ECategoryMenuType::Section) };
27 Возвращает Categories
```

<a id="sym-916679"></a>

## UAssetDefinition_VCamModifier::GetFactoryForBlueprintType

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamModifier.cpp, строка 30 · function

```
UFactory * UAssetDefinition_VCamModifier::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

AST · строки 30–35

```
32 Объявляет — UVCamModifierFactory* BlueprintFactory = NewObject<UVCamModifierFactory>();
33 Записывает в BlueprintFactory->ParentClass значение TSubclassOf<UVCamBlueprintModifier>(*InBlueprint->GeneratedClass)
34 Возвращает BlueprintFactory
```

<a id="sym-916680"></a>

## UAssetDefinition_VCamModifier::GetAssetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamModifier.h, строка 15 · prototype

```
FText UAssetDefinition_VCamModifier::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916676)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-916681"></a>

## UAssetDefinition_VCamModifier::GetAssetClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamModifier.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_VCamModifier::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916677)

<a id="sym-916682"></a>

## UAssetDefinition_VCamModifier::GetAssetCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamModifier.h, строка 17 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_VCamModifier::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916678)

<a id="sym-916683"></a>

## UAssetDefinition_VCamModifier::GetFactoryForBlueprintType

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamModifier.h, строка 18 · prototype

```
UFactory * UAssetDefinition_VCamModifier::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916679)

<a id="sym-916684"></a>

## UAssetDefinition_VCamStateSwitcherWidget::GetAssetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamStateSwitcherWidget.cpp, строка 10 · function

```
FText UAssetDefinition_VCamStateSwitcherWidget::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "VCamStateSwitcherWidget_AssetName", "VCam State Switcher Widget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("VCamStateSwitcherWidget_AssetName", "VCam State Switcher Widget")
```

<a id="sym-916685"></a>

## UAssetDefinition_VCamStateSwitcherWidget::GetAssetClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamStateSwitcherWidget.cpp, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_VCamStateSwitcherWidget::GetAssetClass() const
```

Возвращает результат UVCamStateSwitcherWidget::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UVCamStateSwitcherWidget::StaticClass()
```

<a id="sym-916686"></a>

## UAssetDefinition_VCamStateSwitcherWidget::GetAssetCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamStateSwitcherWidget.cpp, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_VCamStateSwitcherWidget::GetAssetCategories() const
```

AST · строки 20–28

```
22 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(FAssetCategoryPath(LOCTEXT("VCamStateSwitcherWidget_AssetCategory", "Virtual Production")), LOCTEXT("VCamStateSwitcherWidget_CategorySection", "Virtual Camera"), ECategoryMenuType::Section) };
27 Возвращает Categories
```

<a id="sym-916687"></a>

## UAssetDefinition_VCamStateSwitcherWidget::GetFactoryForBlueprintType

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamStateSwitcherWidget.cpp, строка 30 · function

```
UFactory * UAssetDefinition_VCamStateSwitcherWidget::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

AST · строки 30–35

```
32 Объявляет — UVCamStateSwitcherWidgetFactory* BlueprintFactory = NewObject<UVCamStateSwitcherWidgetFactory>();
33 Записывает в BlueprintFactory->ParentClass значение TSubclassOf<UVCamStateSwitcherWidget>(*InBlueprint->GeneratedClass)
34 Возвращает BlueprintFactory
```

<a id="sym-916688"></a>

## UAssetDefinition_VCamStateSwitcherWidget::GetAssetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamStateSwitcherWidget.h, строка 15 · prototype

```
FText UAssetDefinition_VCamStateSwitcherWidget::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916684)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-916689"></a>

## UAssetDefinition_VCamStateSwitcherWidget::GetAssetClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamStateSwitcherWidget.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_VCamStateSwitcherWidget::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916685)

<a id="sym-916690"></a>

## UAssetDefinition_VCamStateSwitcherWidget::GetAssetCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamStateSwitcherWidget.h, строка 17 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_VCamStateSwitcherWidget::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916686)

<a id="sym-916691"></a>

## UAssetDefinition_VCamStateSwitcherWidget::GetFactoryForBlueprintType

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamStateSwitcherWidget.h, строка 18 · prototype

```
UFactory * UAssetDefinition_VCamStateSwitcherWidget::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916687)

<a id="sym-916692"></a>

## UAssetDefinition_VCamWidget::GetAssetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamWidget.cpp, строка 10 · function

```
FText UAssetDefinition_VCamWidget::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "VCamWidget_AssetName", "VCam Widget". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает LOCTEXT("VCamWidget_AssetName", "VCam Widget")
```

<a id="sym-916693"></a>

## UAssetDefinition_VCamWidget::GetAssetClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamWidget.cpp, строка 15 · function

```
TSoftClassPtr<UObject> UAssetDefinition_VCamWidget::GetAssetClass() const
```

Возвращает результат UVCamWidget::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UVCamWidget::StaticClass()
```

<a id="sym-916694"></a>

## UAssetDefinition_VCamWidget::GetAssetCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamWidget.cpp, строка 20 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_VCamWidget::GetAssetCategories() const
```

AST · строки 20–28

```
22 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(FAssetCategoryPath(LOCTEXT("VCamWidget_AssetCategory", "Virtual Production")), LOCTEXT("VCamWidget_CategorySection", "Virtual Camera"), ECategoryMenuType::Section) };
27 Возвращает Categories
```

<a id="sym-916695"></a>

## UAssetDefinition_VCamWidget::GetFactoryForBlueprintType

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamWidget.cpp, строка 30 · function

```
UFactory * UAssetDefinition_VCamWidget::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

AST · строки 30–35

```
32 Объявляет — UVCamWidgetFactory* BlueprintFactory = NewObject<UVCamWidgetFactory>();
33 Записывает в BlueprintFactory->ParentClass значение TSubclassOf<UVCamWidget>(*InBlueprint->GeneratedClass)
34 Возвращает BlueprintFactory
```

<a id="sym-916696"></a>

## UAssetDefinition_VCamWidget::GetAssetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamWidget.h, строка 15 · prototype

```
FText UAssetDefinition_VCamWidget::GetAssetDisplayName() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916692)

Комментарий исходника

```
UAssetDefinition Begin
```

<a id="sym-916697"></a>

## UAssetDefinition_VCamWidget::GetAssetClass

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamWidget.h, строка 16 · prototype

```
TSoftClassPtr<UObject> UAssetDefinition_VCamWidget::GetAssetClass() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916693)

<a id="sym-916698"></a>

## UAssetDefinition_VCamWidget::GetAssetCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamWidget.h, строка 17 · prototype

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_VCamWidget::GetAssetCategories() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916694)

<a id="sym-916699"></a>

## UAssetDefinition_VCamWidget::GetFactoryForBlueprintType

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/AssetDefinition/AssetDefinition_VCamWidget.h, строка 18 · prototype

```
UFactory * UAssetDefinition_VCamWidget::GetFactoryForBlueprintType(UBlueprint * InBlueprint) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916695)

<a id="sym-916700"></a>

## UE::VCamCoreEditor::FCompilationExtensionManager::~FCompilationExtensionManager

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/CompilationExtensionManager.cpp, строка 11 · function

```
UE::VCamCoreEditor::FCompilationExtensionManager::~FCompilationExtensionManager()
```

Передаёт управление FCoreUObjectDelegates::OnAssetLoaded.RemoveAll с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 11–15

```
13 Вызывает FCoreUObjectDelegates::OnAssetLoaded.RemoveAll(this)
```

<a id="sym-916701"></a>

## UE::VCamCoreEditor::FCompilationExtensionManager::Init

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/CompilationExtensionManager.cpp, строка 17 · function

```
void UE::VCamCoreEditor::FCompilationExtensionManager::Init()
```

Передаёт управление FCoreUObjectDelegates::OnAssetLoaded.AddSP с аргументами this, &FCompilationExtensionManager::OnAssetLoaded. Сам вызов записан как отдельная инструкция.

AST · строки 17–21

```
20 Вызывает FCoreUObjectDelegates::OnAssetLoaded.AddSP(this, &FCompilationExtensionManager::OnAssetLoaded)
```

<a id="sym-916702"></a>

## UE::VCamCoreEditor::FCompilationExtensionManager::OnAssetLoaded

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/CompilationExtensionManager.cpp, строка 23 · function

```
void UE::VCamCoreEditor::FCompilationExtensionManager::OnAssetLoaded(UObject * Object) const
```

AST · строки 23–55

```
25 Объявляет — UBlueprint* Blueprint = Cast<UBlueprint>(Object);
26 Если (!Blueprint)
28   Завершает вызов без значения
31 Объявляет — const bool bIsModifierBlueprint = Blueprint->ParentClass && Blueprint->ParentClass->IsChildOf(UVCamModifier::StaticClass());
32 Если (!bIsModifierBlueprint)
34   Завершает вызов без значения
37 Объявляет — TArrayView<const TObjectPtr<UBlueprintExtension>> Extensions = Blueprint->GetExtensions();
38 Объявляет — const int32 Index = Extensions.IndexOfByPredicate([](UBlueprintExtension* Extension){ return Extension->IsA<UModifierCompilationBlueprintExtension>(); });
39 Объявляет — UModifierCompilationBlueprintExtension* Extension;
40 Если (Index == INDEX_NONE)
42   Записывает в Extension значение NewObject<UModifierCompilationBlueprintExtension>(Blueprint)
43   Вызывает Blueprint->AddExtension(Extension)
45 Иначе
47   Записывает в Extension значение Cast<UModifierCompilationBlueprintExtension>(Extensions[Index].Get())
51 Если (Extension->RequiresRecompileToDetectIssues(*Blueprint))
53   Вызывает FKismetEditorUtilities::CompileBlueprint(Blueprint)
```

<a id="sym-916703"></a>

## UE::VCamCoreEditor::FCompilationExtensionManager::OnAssetLoaded::__anon9a32ec010102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/CompilationExtensionManager.cpp, строка 38 · function

```
UE::VCamCoreEditor::FCompilationExtensionManager::OnAssetLoaded::__anon9a32ec010102(UBlueprintExtension* Extension)
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — []
38 Возвращает Extension->IsA<UModifierCompilationBlueprintExtension>()
```

<a id="sym-916704"></a>

## UE::VCamCoreEditor::FCompilationExtensionManager::~FCompilationExtensionManager

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/CompilationExtensionManager.h, строка 16 · prototype

```
UE::VCamCoreEditor::FCompilationExtensionManager::~FCompilationExtensionManager()
```

[Разбор связанной реализации](symbols-0917.md#sym-916700)

<a id="sym-916705"></a>

## UE::VCamCoreEditor::FCompilationExtensionManager::Init

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/CompilationExtensionManager.h, строка 18 · prototype

```
void UE::VCamCoreEditor::FCompilationExtensionManager::Init()
```

[Разбор связанной реализации](symbols-0917.md#sym-916701)

<a id="sym-916706"></a>

## UE::VCamCoreEditor::FCompilationExtensionManager::OnAssetLoaded

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/CompilationExtensionManager.h, строка 22 · prototype

```
void UE::VCamCoreEditor::FCompilationExtensionManager::OnAssetLoaded(UObject * Object) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916702)

<a id="sym-916707"></a>

## UE::VCamCoreEditor::ForEachNode

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/ModifierCompilationBlueprintExtension.cpp, строка 32 · function

```
void UE::VCamCoreEditor::ForEachNode(UBlueprint & Blueprint,TCallback Callback)
```

AST · строки 32–53

```
34 Объявляет — TArray<UEdGraph*> Graphs;
35 Вызывает Blueprint.GetAllGraphs(Graphs)
36 Объявляет — TSet<UEdGraphNode*> AlreadyVisited;
37 Перебор — for (UEdGraph* Graph : Graphs)
39   Перебор — for (UEdGraphNode* GraphNode : Graph->Nodes)
41     Если (!GraphNode || AlreadyVisited.Contains(GraphNode))
43       Переходит к следующей итерации — continue;
46     Вызывает AlreadyVisited.Add(GraphNode)
47     Если (Callback(*GraphNode) == EBreakBehaviour::Break)
49       Завершает вызов без значения
```

<a id="sym-916708"></a>

## UModifierCompilationBlueprintExtension::HandleGenerateFunctionGraphs

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/ModifierCompilationBlueprintExtension.cpp, строка 56 · function

```
void UModifierCompilationBlueprintExtension::HandleGenerateFunctionGraphs(FKismetCompilerContext * CompilerContext)
```

AST · строки 56–84

```
58 Объявляет — UVCamModifier* OldModifierCDO = CompilerContext && CompilerContext->OldClass ? Cast<UVCamModifier>(CompilerContext->OldClass->GetDefaultObject()) : nullptr;
61 Если (!OldModifierCDO)
63   Завершает вызов без значения
68 Объявляет — const bool bShouldEarlyOut = OldModifierCDO->InputMappingContext && OldModifierCDO->InputMappingContext->HasAnyFlags(RF_NeedLoad);
69 Если (bShouldEarlyOut)
71   Завершает вызов без значения
74 Объявляет — using namespace UE::VCamCoreEditor;
75 Вызывает ForEachNode(*CompilerContext->Blueprint, [this, CompilerContext, OldModifierCDO](UEdGraphNode& GraphNode) { if (UK2Node_EnhancedInputAction* EnhancedInputActionNode = Cast<UK2Node_EnhancedInputAction>(&GraphNode)) { ValidateEnhancedInputAction(*CompilerContext, *OldModifierCDO, *EnhancedInputActionNode); } return EBreakBehaviour::Continue; })
```

<a id="sym-916709"></a>

## UModifierCompilationBlueprintExtension::HandleGenerateFunctionGraphs::__anon09b9b10a0102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/ModifierCompilationBlueprintExtension.cpp, строка 76 · function

```
UModifierCompilationBlueprintExtension::HandleGenerateFunctionGraphs::__anon09b9b10a0102(UEdGraphNode& GraphNode)
```

Лямбда AST · строки 76–83

```
75 Захват лямбды — [this, CompilerContext, OldModifierCDO]
77 Если (UK2Node_EnhancedInputAction* EnhancedInputActionNode = Cast<UK2Node_EnhancedInputAction>(&GraphNode))
79   Вызывает ValidateEnhancedInputAction(*CompilerContext, *OldModifierCDO, *EnhancedInputActionNode)
82 Возвращает EBreakBehaviour::Continue
```

<a id="sym-916710"></a>

## UModifierCompilationBlueprintExtension::RequiresRecompileToDetectIssues

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/ModifierCompilationBlueprintExtension.cpp, строка 86 · function

```
bool UModifierCompilationBlueprintExtension::RequiresRecompileToDetectIssues(UBlueprint & Blueprint)
```

AST · строки 86–105

```
88 Объявляет — UVCamModifier* CDO = Blueprint.GeneratedClass ? Cast<UVCamModifier>(Blueprint.GeneratedClass->GetDefaultObject()) : nullptr;
89 Если (!CDO)
91   Возвращает true
94 Объявляет — bool bFoundAnyIssue = false;
95 Объявляет — using namespace UE::VCamCoreEditor;
96 Вызывает ForEachNode(Blueprint, [CDO, &bFoundAnyIssue](UEdGraphNode& GraphNode) { UK2Node_EnhancedInputAction* EnhancedInputActionNode = Cast<UK2Node_EnhancedInputAction>(&GraphNode); bFoundAnyIssue = EnhancedInputActionNode && !DoesInputMappingContainReferencedAction(*CDO, *EnhancedInputActionNode); return bFoundAnyIssue ? EBreakBehaviour::Break : EBreakBehaviour::Continue; })
104 Возвращает bFoundAnyIssue
```

<a id="sym-916711"></a>

## UModifierCompilationBlueprintExtension::RequiresRecompileToDetectIssues::__anon09b9b10a0202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/ModifierCompilationBlueprintExtension.cpp, строка 97 · function

```
UModifierCompilationBlueprintExtension::RequiresRecompileToDetectIssues::__anon09b9b10a0202(UEdGraphNode& GraphNode)
```

Лямбда AST · строки 97–103

```
96 Захват лямбды — [CDO, &bFoundAnyIssue]
98 Объявляет — UK2Node_EnhancedInputAction* EnhancedInputActionNode = Cast<UK2Node_EnhancedInputAction>(&GraphNode);
99 Записывает в bFoundAnyIssue значение EnhancedInputActionNode && !DoesInputMappingContainReferencedAction(*CDO, *EnhancedInputActionNode)
100 Возвращает bFoundAnyIssue ? EBreakBehaviour::Break : EBreakBehaviour::Continue
```

<a id="sym-916712"></a>

## UModifierCompilationBlueprintExtension::ValidateEnhancedInputAction

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/ModifierCompilationBlueprintExtension.cpp, строка 107 · function

```
void UModifierCompilationBlueprintExtension::ValidateEnhancedInputAction(FKismetCompilerContext & CompilerContext,UVCamModifier & OldModifierCDO,UK2Node_EnhancedInputAction & EnhancedInputActionNode)
```

AST · строки 107–131

```
109 Если (!DoesInputMappingContainReferencedAction(OldModifierCDO, EnhancedInputActionNode))
111   Объявляет — const FName PropertyName = GET_MEMBER_NAME_CHECKED(UVCamModifier, InputMappingContext);
112   Вызывает CompilerContext.MessageLog.Warning(TEXT("@@: InputAction "), &EnhancedInputActionNode) ->AddToken(FUObjectToken::Create(EnhancedInputActionNode.InputAction)) ->AddToken(FTextToken::Create(LOCTEXT("EnhancedInput.MiddleOfMessage", " is not part of "))) ->AddToken(FUObjectToken::Create(OldModifierCDO.InputMappingContext)) ->AddToken(FTextToken::Create(FText::Format(LOCTEXT("EnhancedInput.EndOfMessageFmt", " referenced by this modifier's {0} property"), FText::FromName(PropertyName))))
118   Записывает в EnhancedInputActionNode.bHasCompilerMessage значение true
119   Записывает в EnhancedInputActionNode.ErrorMsg значение FString::Printf(TEXT("InputAction %s is not part of %s referenced this modifier's %s property."), EnhancedInputActionNode.InputAction ? *EnhancedInputActionNode.InputAction->GetName() : TEXT("None"), OldModifierCDO.InputMappingContext ? *OldModifierCDO.InputMappingContext->GetName() : TEXT("None"), *PropertyName.ToString() )
124   Записывает в EnhancedInputActionNode.ErrorType значение EMessageSeverity::Warning
126 Иначе
126   Если (const bool bWasWarningGeneratedByUs = EnhancedInputActionNode.bHasCompilerMessage && EnhancedInputActionNode.ErrorMsg.Contains(TEXT("InputMappingContext")))
128     Записывает в EnhancedInputActionNode.bHasCompilerMessage значение false
129     Вызывает EnhancedInputActionNode.ErrorMsg.Reset()
```

<a id="sym-916713"></a>

## UModifierCompilationBlueprintExtension::DoesInputMappingContainReferencedAction

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/ModifierCompilationBlueprintExtension.cpp, строка 133 · function

```
bool UModifierCompilationBlueprintExtension::DoesInputMappingContainReferencedAction(UVCamModifier & OldModifierCDO,UK2Node_EnhancedInputAction & EnhancedInputActionNode)
```

AST · строки 133–136

```
135 Возвращает OldModifierCDO.InputMappingContext && OldModifierCDO.InputMappingContext->HasMappingForInputAction(EnhancedInputActionNode.InputAction.Get())
```

<a id="sym-916714"></a>

## UModifierCompilationBlueprintExtension::HandleGenerateFunctionGraphs

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/ModifierCompilationBlueprintExtension.h, строка 28 · prototype

```
void UModifierCompilationBlueprintExtension::HandleGenerateFunctionGraphs(FKismetCompilerContext * CompilerContext)
```

[Разбор связанной реализации](symbols-0917.md#sym-916708)

Комментарий исходника

```
~ Begin UBlueprintExtension Interface
```

<a id="sym-916715"></a>

## UModifierCompilationBlueprintExtension::RequiresRecompileToDetectIssues

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/ModifierCompilationBlueprintExtension.h, строка 31 · prototype

```
bool UModifierCompilationBlueprintExtension::RequiresRecompileToDetectIssues(UBlueprint & Blueprint)
```

[Разбор связанной реализации](symbols-0917.md#sym-916710)

<a id="sym-916716"></a>

## UModifierCompilationBlueprintExtension::ValidateEnhancedInputAction

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/ModifierCompilationBlueprintExtension.h, строка 35 · prototype

```
void UModifierCompilationBlueprintExtension::ValidateEnhancedInputAction(FKismetCompilerContext & CompilerContext,UVCamModifier & OldModifierCDO,UK2Node_EnhancedInputAction & EnhancedInputActionNode)
```

[Разбор связанной реализации](symbols-0917.md#sym-916712)

<a id="sym-916717"></a>

## UModifierCompilationBlueprintExtension::DoesInputMappingContainReferencedAction

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Compilation/ModifierCompilationBlueprintExtension.h, строка 36 · prototype

```
bool UModifierCompilationBlueprintExtension::DoesInputMappingContainReferencedAction(UVCamModifier & OldModifierCDO,UK2Node_EnhancedInputAction & EnhancedInputActionNode)
```

[Разбор связанной реализации](symbols-0917.md#sym-916713)

<a id="sym-916718"></a>

## UE::VCamCoreEditor::IsEmulatedAnalogStickPressOrReleaseKey

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.cpp, строка 12 · function

```
bool UE::VCamCoreEditor::IsEmulatedAnalogStickPressOrReleaseKey(const FKeyEvent & InKeyEvent)
```

AST · строки 12–26

```
14 Объявляет — const FKey Key = InKeyEvent.GetKey();
15 Объявляет — const TSet<FKey> EmulatedSticks { EKeys::Gamepad_LeftStick_Down, EKeys::Gamepad_LeftStick_Up, EKeys::Gamepad_LeftStick_Right, EKeys::Gamepad_LeftStick_Left, EKeys::Gamepad_RightStick_Up, EKeys::Gamepad_RightStick_Down, EKeys::Gamepad_RightStick_Right, EKeys::Gamepad_RightStick_Left };
25 Возвращает EmulatedSticks.Contains(InKeyEvent.GetKey())
```

<a id="sym-916719"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::MakeAndRegister

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.cpp, строка 28 · function

```
TSharedPtr<FInputDeviceDetectionProcessor> UE::VCamCoreEditor::FInputDeviceDetectionProcessor::MakeAndRegister(FOnInputDeviceDetected OnInputDeviceDetectedDelegate,FInputDeviceSelectionSettings Settings)
```

AST · строки 28–37

```
30 Если (ensure(FSlateApplication::IsInitialized()))
32   Объявляет — TSharedRef<FInputDeviceDetectionProcessor> Result = MakeShared<FInputDeviceDetectionProcessor>(MoveTemp(OnInputDeviceDetectedDelegate), Settings);
33   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(Result, 0)
34   Возвращает Result
36 Возвращает nullptr
```

<a id="sym-916720"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::Unregister

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.cpp, строка 39 · function

```
void UE::VCamCoreEditor::FInputDeviceDetectionProcessor::Unregister()
```

AST · строки 39–45

```
41 Если (FSlateApplication::IsInitialized())
43   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(SharedThis(this))
```

<a id="sym-916721"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::UpdateInputSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.cpp, строка 47 · function

```
void UE::VCamCoreEditor::FInputDeviceDetectionProcessor::UpdateInputSettings(FInputDeviceSelectionSettings InSettings)
```

Выполняет присваивание Settings из InSettings. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в Settings значение InSettings
```

<a id="sym-916722"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::FInputDeviceDetectionProcessor

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.cpp, строка 52 · function

```
UE::VCamCoreEditor::FInputDeviceDetectionProcessor::FInputDeviceDetectionProcessor(FOnInputDeviceDetected OnInputDeviceDetectedDelegate,FInputDeviceSelectionSettings Settings)
```

AST · строки 52–55

```
53 Инициализирует — : OnInputDeviceDetectedDelegate(MoveTemp(OnInputDeviceDetectedDelegate)) , Settings(Settings)
55 Пустое тело функции.
```

<a id="sym-916723"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleKeyDownEvent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.cpp, строка 57 · function

```
bool UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 57–65

```
60 Если (!IsEmulatedAnalogStickPressOrReleaseKey(InKeyEvent) || Settings.bAllowAnalog)
62   Вызывает OnInputDeviceDetectedDelegate.Execute(InKeyEvent.GetInputDeviceId().GetId())
64 Возвращает true
```

<a id="sym-916724"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleKeyUpEvent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.cpp, строка 67 · function

```
bool UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 67–75

```
70 Если (!IsEmulatedAnalogStickPressOrReleaseKey(InKeyEvent) || Settings.bAllowAnalog)
72   Вызывает OnInputDeviceDetectedDelegate.Execute(InKeyEvent.GetInputDeviceId().GetId())
74 Возвращает true
```

<a id="sym-916725"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleAnalogInputEvent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.cpp, строка 77 · function

```
bool UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 77–84

```
79 Если (Settings.bAllowAnalog)
81   Вызывает OnInputDeviceDetectedDelegate.Execute(InAnalogInputEvent.GetInputDeviceId().GetId())
83 Возвращает true
```

<a id="sym-916726"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::MakeAndRegister

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 27 · prototype

```
TSharedPtr<FInputDeviceDetectionProcessor> UE::VCamCoreEditor::FInputDeviceDetectionProcessor::MakeAndRegister(FOnInputDeviceDetected OnInputDeviceDetectedDelegate,FInputDeviceSelectionSettings Settings)
```

[Разбор связанной реализации](symbols-0917.md#sym-916719)

Комментарий исходника

```
Registers a new input processor which will fire OnInputDeviceDetectedDelegate until Unregister is called.
```

<a id="sym-916727"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::Unregister

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 29 · prototype

```
void UE::VCamCoreEditor::FInputDeviceDetectionProcessor::Unregister()
```

[Разбор связанной реализации](symbols-0917.md#sym-916720)

Комментарий исходника

```
Unregisters this input processor so it will no longer call OnInputDeviceDetectedDelegate nor intercept input.
```

<a id="sym-916728"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::UpdateInputSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 32 · prototype

```
void UE::VCamCoreEditor::FInputDeviceDetectionProcessor::UpdateInputSettings(FInputDeviceSelectionSettings Settings)
```

[Разбор связанной реализации](symbols-0917.md#sym-916721)

Комментарий исходника

```
Called when the user changes the settings
```

<a id="sym-916729"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::Tick

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 35 · function

```
void UE::VCamCoreEditor::FInputDeviceDetectionProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-916730"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleKeyDownEvent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 37 · prototype

```
bool UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0917.md#sym-916723)

<a id="sym-916731"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleKeyUpEvent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 38 · prototype

```
bool UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0917.md#sym-916724)

<a id="sym-916732"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleAnalogInputEvent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 39 · prototype

```
bool UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-0917.md#sym-916725)

<a id="sym-916733"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleMouseMoveEvent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 42 · function

```
bool UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Возвращает результат IInputProcessor::HandleMouseMoveEvent с аргументами SlateApp, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–42

```
42 Возвращает IInputProcessor::HandleMouseMoveEvent(SlateApp, MouseEvent)
```

<a id="sym-916734"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleMouseButtonDownEvent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 43 · function

```
bool UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Возвращает результат IInputProcessor::HandleMouseButtonDownEvent с аргументами SlateApp, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–43

```
43 Возвращает IInputProcessor::HandleMouseButtonDownEvent(SlateApp, MouseEvent)
```

<a id="sym-916735"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleMouseButtonUpEvent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 44 · function

```
bool UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Возвращает результат IInputProcessor::HandleMouseButtonUpEvent с аргументами SlateApp, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает IInputProcessor::HandleMouseButtonUpEvent(SlateApp, MouseEvent)
```

<a id="sym-916736"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleMouseButtonDoubleClickEvent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 45 · function

```
bool UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleMouseButtonDoubleClickEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

Возвращает результат IInputProcessor::HandleMouseButtonDoubleClickEvent с аргументами SlateApp, MouseEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает IInputProcessor::HandleMouseButtonDoubleClickEvent(SlateApp, MouseEvent)
```

<a id="sym-916737"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleMouseWheelOrGestureEvent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 46 · function

```
bool UE::VCamCoreEditor::FInputDeviceDetectionProcessor::HandleMouseWheelOrGestureEvent(FSlateApplication & SlateApp,const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent)
```

Возвращает результат IInputProcessor::HandleMouseWheelOrGestureEvent с аргументами SlateApp, InWheelEvent, InGestureEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает IInputProcessor::HandleMouseWheelOrGestureEvent(SlateApp, InWheelEvent, InGestureEvent)
```

<a id="sym-916738"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::GetDebugName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 48 · function

```
const TCHAR * UE::VCamCoreEditor::FInputDeviceDetectionProcessor::GetDebugName() const
```

Возвращает результат TEXT с аргументами "FInputDeviceDetectionProcessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает TEXT("FInputDeviceDetectionProcessor")
```

<a id="sym-916739"></a>

## UE::VCamCoreEditor::FInputDeviceDetectionProcessor::FInputDeviceDetectionProcessor

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/InputDeviceDetectionProcessor.h, строка 53 · prototype

```
UE::VCamCoreEditor::FInputDeviceDetectionProcessor::FInputDeviceDetectionProcessor(FOnInputDeviceDetected OnInputDeviceDetectedDelegate,FInputDeviceSelectionSettings Settings)
```

[Разбор связанной реализации](symbols-0917.md#sym-916722)

<a id="sym-916740"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::~SInputDeviceSelector

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.cpp, строка 21 · function

```
UE::VCamCoreEditor::SInputDeviceSelector::~SInputDeviceSelector()
```

Передаёт управление StopListeningForInput без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает StopListeningForInput()
```

<a id="sym-916741"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::Construct

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.cpp, строка 26 · function

```
void UE::VCamCoreEditor::SInputDeviceSelector::Construct(const FArguments & InArgs)
```

AST · строки 26–86

```
28 Записывает в OnInputDeviceIDChangedDelegate значение InArgs._OnInputDeviceIDChanged
30 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() [ SNew(SButton) .PressMethod(EButtonPressMethod::DownAndUp) .ToolTipText(LOCTEXT("KeySelector", "Press a button on an input device to select device ID.\nAnalog is ignored by default and is enabled with the cog wheel on the right.")) .OnClicked(this, &SInputDeviceSelector::ListenForInput) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(FAppStyle::GetBrush(EKeys::GetMenuCategoryPaletteIcon(EKeys::Gamepad_FaceButton_Bottom.GetMenuCategory()))) .ColorAndOpacity(this, &SInputDeviceSelector::GetKeyIconColor) ] ] ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SSimpleComboButton) .Icon(FAppStyle::Get().GetBrush("DetailsView.ViewOptions")) .OnGetMenuContent_Lambda([this]() { FMenuBuilder Menu(true, nullptr); Menu.AddMenuEntry( LOCTEXT("AllowAnalog.Label", "Allow analog detection"), LOCTEXT("AllowAnalog.Tooltip", "Some devices emit analog events every tick which would interfer with auto detection."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SInputDeviceSelector::OnAllowAnalogInputSettingToggled), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([](){ return GVCamInputCapturingSettings.bAllowAnalog; })), NAME_None, EUserInterfaceActionType::Check ); return Menu.MakeWidget(); }) ] +SHorizontalBox::Slot() .HAlign(HAlign_Fill) [ SAssignNew(ManualEnterBox, SNumericEntryBox<int32>) .OnValueCommitted(this, &SInputDeviceSelector::OnDeviceIDManuallyCommited) .Value(InArgs._CurrentInputDeviceID) ] ]
```

<a id="sym-916742"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::Construct::__anonf9d8b0570102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.cpp, строка 61 · function

```
UE::VCamCoreEditor::SInputDeviceSelector::Construct::__anonf9d8b0570102()
```

Лямбда AST · строки 61–75

```
60 Захват лямбды — [this]
62 Объявляет — FMenuBuilder Menu(true, nullptr);
63 Вызывает Menu.AddMenuEntry( LOCTEXT("AllowAnalog.Label", "Allow analog detection"), LOCTEXT("AllowAnalog.Tooltip", "Some devices emit analog events every tick which would interfer with auto detection."), FSlateIcon(), FUIAction( FExecuteAction::CreateSP(this, &SInputDeviceSelector::OnAllowAnalogInputSettingToggled), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([](){ return GVCamInputCapturingSettings.bAllowAnalog; })), NAME_None, EUserInterfaceActionType::Check )
74 Возвращает Menu.MakeWidget()
```

<a id="sym-916743"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::Construct::__anonf9d8b0570102::__anonf9d8b0570202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.cpp, строка 69 · function

```
UE::VCamCoreEditor::SInputDeviceSelector::Construct::__anonf9d8b0570102::__anonf9d8b0570202()
```

Лямбда AST · строки 69–69

```
69 Захват лямбды — []
69 Возвращает true
```

<a id="sym-916744"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::Construct::__anonf9d8b0570102::__anonf9d8b0570302

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.cpp, строка 70 · function

```
UE::VCamCoreEditor::SInputDeviceSelector::Construct::__anonf9d8b0570102::__anonf9d8b0570302()
```

Лямбда AST · строки 70–70

```
70 Захват лямбды — []
70 Возвращает GVCamInputCapturingSettings.bAllowAnalog
```

<a id="sym-916745"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::ListenForInput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.cpp, строка 88 · function

```
FReply UE::VCamCoreEditor::SInputDeviceSelector::ListenForInput()
```

AST · строки 88–102

```
90 Если (InputDeviceDetector)
92   Вызывает StopListeningForInput()
93   Возвращает FReply::Handled()
96 Записывает в InputDeviceDetector значение FInputDeviceDetectionProcessor::MakeAndRegister(FOnInputDeviceDetected::CreateLambda([this](int32 DeviceID) { OnInputDeviceIDChangedDelegate.Execute(DeviceID); StopListeningForInput(); }), GVCamInputCapturingSettings)
101 Возвращает FReply::Handled()
```

<a id="sym-916746"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::ListenForInput::__anonf9d8b0570402

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.cpp, строка 97 · function

```
UE::VCamCoreEditor::SInputDeviceSelector::ListenForInput::__anonf9d8b0570402(int32 DeviceID)
```

Лямбда AST · строки 97–100

```
96 Захват лямбды — [this]
98 Вызывает OnInputDeviceIDChangedDelegate.Execute(DeviceID)
99 Вызывает StopListeningForInput()
```

<a id="sym-916747"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::StopListeningForInput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.cpp, строка 104 · function

```
void UE::VCamCoreEditor::SInputDeviceSelector::StopListeningForInput()
```

AST · строки 104–111

```
106 Если (InputDeviceDetector)
108   Вызывает InputDeviceDetector->Unregister()
109   Вызывает InputDeviceDetector.Reset()
```

<a id="sym-916748"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::OnAllowAnalogInputSettingToggled

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.cpp, строка 113 · function

```
void UE::VCamCoreEditor::SInputDeviceSelector::OnAllowAnalogInputSettingToggled()
```

AST · строки 113–120

```
115 Записывает в GVCamInputCapturingSettings.bAllowAnalog значение !GVCamInputCapturingSettings.bAllowAnalog
116 Если (InputDeviceDetector)
118   Вызывает InputDeviceDetector->UpdateInputSettings(GVCamInputCapturingSettings)
```

<a id="sym-916749"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::GetKeyIconColor

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.cpp, строка 122 · function

```
FSlateColor UE::VCamCoreEditor::SInputDeviceSelector::GetKeyIconColor() const
```

AST · строки 122–125

```
124 Возвращает InputDeviceDetector.IsValid() ? FLinearColor(0.953f, 0.612f, 0.071f) : FLinearColor::White
```

<a id="sym-916750"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::OnDeviceIDManuallyCommited

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.cpp, строка 127 · function

```
void UE::VCamCoreEditor::SInputDeviceSelector::OnDeviceIDManuallyCommited(int32 Value,ETextCommit::Type CommitType)
```

Передаёт управление OnInputDeviceIDChangedDelegate.Execute с аргументами Value. Сам вызов записан как отдельная инструкция.

AST · строки 127–130

```
129 Вызывает OnInputDeviceIDChangedDelegate.Execute(Value)
```

<a id="sym-916751"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.h, строка 20 · function

```
UE::VCamCoreEditor::SInputDeviceSelector::SLATE_BEGIN_ARGS(SInputDeviceSelector)
```

AST · строки 20–21

```
21 Пустое тело функции.
```

<a id="sym-916752"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::SLATE_ATTRIBUTE

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.h, строка 23 · prototype

```
UE::VCamCoreEditor::SInputDeviceSelector::SLATE_ATTRIBUTE(TOptional<int32>,CurrentInputDeviceID)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
That current input device value which is shown in the manual text edit box
```

<a id="sym-916753"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::Construct

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.h, строка 30 · prototype

```
void UE::VCamCoreEditor::SInputDeviceSelector::Construct(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0917.md#sym-916741)

<a id="sym-916754"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::ListenForInput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.h, строка 43 · prototype

```
FReply UE::VCamCoreEditor::SInputDeviceSelector::ListenForInput()
```

[Разбор связанной реализации](symbols-0917.md#sym-916745)

Комментарий исходника

```
Starts listening for input from any device other than mouse - blocks the input.
```

<a id="sym-916755"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::StopListeningForInput

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.h, строка 45 · prototype

```
void UE::VCamCoreEditor::SInputDeviceSelector::StopListeningForInput()
```

[Разбор связанной реализации](symbols-0917.md#sym-916747)

Комментарий исходника

```
Util for destroying InputDeviceDetector
```

<a id="sym-916756"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::OnAllowAnalogInputSettingToggled

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.h, строка 47 · prototype

```
void UE::VCamCoreEditor::SInputDeviceSelector::OnAllowAnalogInputSettingToggled()
```

[Разбор связанной реализации](symbols-0917.md#sym-916748)

<a id="sym-916757"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::GetKeyIconColor

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.h, строка 50 · prototype

```
FSlateColor UE::VCamCoreEditor::SInputDeviceSelector::GetKeyIconColor() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916749)

Комментарий исходника

```
Tints button orange while listening
```

<a id="sym-916758"></a>

## UE::VCamCoreEditor::SInputDeviceSelector::OnDeviceIDManuallyCommited

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/SInputDeviceSelector.h, строка 53 · prototype

```
void UE::VCamCoreEditor::SInputDeviceSelector::OnDeviceIDManuallyCommited(int32 Value,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0917.md#sym-916750)

Комментарий исходника

```
Called when user commits value to ManualEnterBox.
```

<a id="sym-916759"></a>

## UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/VCamInputDeviceIDTypeCustomization.cpp, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShared<FVCamInputDeviceIDTypeCustomization>()
```

<a id="sym-916760"></a>

## UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/VCamInputDeviceIDTypeCustomization.cpp, строка 22 · function

```
void UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 22–40

```
24 Записывает в PropertyHandle значение StructPropertyHandle
25 Записывает в Utils значение StructCustomizationUtils.GetPropertyUtilities()
28 Операция — HeaderRow.NameContent() [ StructPropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(125.0f) .MaxDesiredWidth(325.0f) [ SNew(SInputDeviceSelector) .CurrentInputDeviceID(this, &FVCamInputDeviceIDTypeCustomization::GetCurrentInputDeviceID) .OnInputDeviceIDChanged(this, &FVCamInputDeviceIDTypeCustomization::OnInputDeviceIDChanged) ]
```

<a id="sym-916761"></a>

## UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::GetCurrentInputDeviceID

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/VCamInputDeviceIDTypeCustomization.cpp, строка 42 · function

```
TOptional<int32> UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::GetCurrentInputDeviceID() const
```

AST · строки 42–54

```
44 Объявляет — TArray<void*> StructPtrs;
45 Вызывает PropertyHandle->AccessRawData(StructPtrs)
47 Если (StructPtrs.Num() > 0)
49   Объявляет — FVCamInputDeviceID* const SelectedKey = static_cast<FVCamInputDeviceID*>(StructPtrs[0]);
50   Возвращает SelectedKey->DeviceId
53 Возвращает INDEX_NONE
```

<a id="sym-916762"></a>

## UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::OnInputDeviceIDChanged

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/VCamInputDeviceIDTypeCustomization.cpp, строка 56 · function

```
void UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::OnInputDeviceIDChanged(int32 InputDeviceID)
```

AST · строки 56–75

```
58 Объявляет — const FVCamInputDeviceID Value { InputDeviceID };
60 Объявляет — const FVCamInputDeviceID DummyDefaults { -42 };
62 Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(PropertyHandle->GetProperty());
63 Объявляет — FString TextValue;
64 Вызывает StructProperty->Struct->ExportText(TextValue, &Value, &DummyDefaults, nullptr, PPF_None, nullptr)
67 Объявляет — FScopedTransaction Transaction(LOCTEXT("SetInputDevice", "Set input device ID"));
68 Вызывает PropertyHandle->NotifyPreChange()
69 Вызывает PropertyHandle->SetValueFromFormattedString(TextValue)
70 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
74 Вызывает Utils->ForceRefresh()
```

<a id="sym-916763"></a>

## UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/VCamInputDeviceIDTypeCustomization.h, строка 20 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0917.md#sym-916759)

Комментарий исходника

```
Util that just creates an instance
```

<a id="sym-916764"></a>

## UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/VCamInputDeviceIDTypeCustomization.h, строка 23 · prototype

```
void UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> StructPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0917.md#sym-916760)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization Interface
```

<a id="sym-916765"></a>

## UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/VCamInputDeviceIDTypeCustomization.h, строка 24 · function

```
void UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-916766"></a>

## UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::GetCurrentInputDeviceID

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/VCamInputDeviceIDTypeCustomization.h, строка 35 · prototype

```
TOptional<int32> UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::GetCurrentInputDeviceID() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916761)

Комментарий исходника

```
Reads the current input device ID from PropertyHandle
```

<a id="sym-916767"></a>

## UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::OnInputDeviceIDChanged

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/DeviceID/VCamInputDeviceIDTypeCustomization.h, строка 37 · prototype

```
void UE::VCamCoreEditor::FVCamInputDeviceIDTypeCustomization::OnInputDeviceIDChanged(int32 InputDeviceID)
```

[Разбор связанной реализации](symbols-0917.md#sym-916762)

Комментарий исходника

```
Called when SInputDeviceSelector has determined a new input device ID.
```

<a id="sym-916768"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::Make

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_StateSwitcher.cpp, строка 20 · function

```
TSharedRef<IConnectionRemapCustomization> UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::Make()
```

AST · строки 20–23

```
22 Возвращает MakeShared<FConnectionRemapCustomization_StateSwitcher>()
```

<a id="sym-916769"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::CanGenerateGroup

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_StateSwitcher.cpp, строка 25 · function

```
bool UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::CanGenerateGroup(const FShouldGenerateArgs & Args) const
```

AST · строки 25–38

```
27 Объявляет — UVCamStateSwitcherWidget* StateSwitcherWidget = Cast<UVCamStateSwitcherWidget>(Args.CustomizedWidget);
28 Объявляет — const bool bHasStateSwitcherProperties = ensure(StateSwitcherWidget) && Algo::AnyOf(StateSwitcherWidget->GetStates(), [StateSwitcherWidget](FName State) { FVCamWidgetConnectionState StateInfo; return StateSwitcherWidget->GetStateInfo(State, StateInfo) && StateInfo.WidgetConfigs.Num() && Algo::AnyOf(StateInfo.WidgetConfigs, [](const FWidgetConnectionConfig& Config){ return Config.ConnectionTargets.Num() > 0; }); });
37 Возвращает bHasStateSwitcherProperties || Super::CanGenerateGroup(Args)
```

<a id="sym-916770"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::CanGenerateGroup::__anon2984c1090102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_StateSwitcher.cpp, строка 30 · function

```
UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::CanGenerateGroup::__anon2984c1090102(FName State)
```

Лямбда AST · строки 30–35

```
29 Захват лямбды — [StateSwitcherWidget]
31 Объявляет — FVCamWidgetConnectionState StateInfo;
32 Возвращает StateSwitcherWidget->GetStateInfo(State, StateInfo) && StateInfo.WidgetConfigs.Num() && Algo::AnyOf(StateInfo.WidgetConfigs, [](const FWidgetConnectionConfig& Config){ return Config.ConnectionTargets.Num() > 0; })
```

<a id="sym-916771"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::CanGenerateGroup::__anon2984c1090102::__anon2984c1090202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_StateSwitcher.cpp, строка 34 · function

```
UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::CanGenerateGroup::__anon2984c1090102::__anon2984c1090202(const FWidgetConnectionConfig& Config)
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — []
34 Возвращает Config.ConnectionTargets.Num() > 0
```

<a id="sym-916772"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::Customize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_StateSwitcher.cpp, строка 40 · function

```
void UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::Customize(const FConnectionRemapCustomizationArgs & Args)
```

AST · строки 40–44

```
42 Вызывает AddCurrentStateProperty(Args)
43 Вызывает Super::Customize(Args)
```

<a id="sym-916773"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::AddCurrentStateProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_StateSwitcher.cpp, строка 46 · function

```
void UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::AddCurrentStateProperty(const FConnectionRemapCustomizationArgs & Args)
```

AST · строки 46–57

```
48 Объявляет — UVCamStateSwitcherWidget* StateSwitcherWidget = Cast<UVCamStateSwitcherWidget>(Args.CustomizedWidget);
49 Объявляет — const TSharedPtr<IPropertyHandle> CurrentStatePropertyHandle = Args.Builder.AddObjectPropertyData({ StateSwitcherWidget }, UVCamStateSwitcherWidget::GetCurrentStatePropertyName());
50 Если (!ensure(CurrentStatePropertyHandle))
52   Завершает вызов без значения
55 Объявляет — IDetailPropertyRow& PropertyRow = Args.WidgetGroup.AddPropertyRow(CurrentStatePropertyHandle.ToSharedRef());
56 Вызывает StateSwitcher::CustomizeCurrentState(*StateSwitcherWidget, PropertyRow, CurrentStatePropertyHandle.ToSharedRef(), Args.Utils->GetRegularFont())
```

<a id="sym-916774"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::Make

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_StateSwitcher.h, строка 14 · prototype

```
TSharedRef<IConnectionRemapCustomization> UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::Make()
```

[Разбор связанной реализации](symbols-0917.md#sym-916768)

<a id="sym-916775"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::CanGenerateGroup

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_StateSwitcher.h, строка 17 · prototype

```
bool UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::CanGenerateGroup(const FShouldGenerateArgs & Args) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916769)

Комментарий исходника

```
~ Begin IConnectionRemappingCustomization Interface
```

<a id="sym-916776"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::Customize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_StateSwitcher.h, строка 18 · prototype

```
void UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::Customize(const FConnectionRemapCustomizationArgs & Args)
```

[Разбор связанной реализации](symbols-0917.md#sym-916772)

<a id="sym-916777"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::AddCurrentStateProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_StateSwitcher.h, строка 23 · prototype

```
void UE::VCamCoreEditor::FConnectionRemapCustomization_StateSwitcher::AddCurrentStateProperty(const FConnectionRemapCustomizationArgs & Args)
```

[Разбор связанной реализации](symbols-0917.md#sym-916773)

<a id="sym-916778"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::Make

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_VCamWidget.cpp, строка 16 · function

```
TSharedRef<IConnectionRemapCustomization> UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::Make()
```

AST · строки 16–19

```
18 Возвращает MakeShared<FConnectionRemapCustomization_VCamWidget>()
```

<a id="sym-916779"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::CanGenerateGroup

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_VCamWidget.cpp, строка 21 · function

```
bool UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::CanGenerateGroup(const FShouldGenerateArgs & Args) const
```

AST · строки 21–29

```
23 Возвращает Args.CustomizedWidget->Connections.Num() > 0 && (!Args.DisplaySettings.bOnlyShowManuallyConfiguredConnections || Algo::AnyOf(Args.CustomizedWidget->Connections, [](const TPair<FName, FVCamConnection>& Pair) { return Pair.Value.bManuallyConfigureConnection; }))
```

<a id="sym-916780"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::CanGenerateGroup::__anon3a7c89ea0102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_VCamWidget.cpp, строка 26 · function

```
UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::CanGenerateGroup::__anon3a7c89ea0102(const TPair<FName, FVCamConnection>& Pair)
```

Лямбда AST · строки 26–28

```
25 Захват лямбды — []
27 Возвращает Pair.Value.bManuallyConfigureConnection
```

<a id="sym-916781"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::Customize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_VCamWidget.cpp, строка 31 · function

```
void UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::Customize(const FConnectionRemapCustomizationArgs & Args)
```

AST · строки 31–51

```
33 Записывает в Widget значение Args.CustomizedWidget
35 Перебор — for (const TPair<FName, FVCamConnection>& Connection : Args.CustomizedWidget->Connections)
37   Если (Args.DisplaySettings.bOnlyShowManuallyConfiguredConnections && !Connection.Value.bManuallyConfigureConnection)
39     Переходит к следующей итерации — continue;
42   Объявляет — const FName ConnectionName = Connection.Key;
43   Вызывает Args.Utils->AddConnection(FAddConnectionArgs{ Args.WidgetGroup, ConnectionName, Connection.Value, FOnTargetSettingsChanged::CreateSP(this, &FConnectionRemapCustomization_VCamWidget::OnTargetSettingsChanged, ConnectionName), Args.Utils->GetRegularFont() })
```

<a id="sym-916782"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::OnTargetSettingsChanged

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_VCamWidget.cpp, строка 53 · function

```
void UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::OnTargetSettingsChanged(const FVCamConnectionTargetSettings & NewConnectionTargetSettings,FName ConnectionName) const
```

AST · строки 53–70

```
55 Если (!NewConnectionTargetSettings.HasValidSettings())
57   Завершает вызов без значения
60 Объявляет — EConnectionUpdateResult Result = EConnectionUpdateResult::NoConnectionsUpdated;
62 Если (Widget.IsValid())
64   Объявляет — const TMap<FName, FVCamConnectionTargetSettings> NewConnectionTargets {{ ConnectionName, NewConnectionTargetSettings }};
65   Объявляет — constexpr bool bReinitializeOnSuccess = true;
66   Вызывает Widget->UpdateConnectionTargets(NewConnectionTargets, bReinitializeOnSuccess, Result)
69 Вызывает UE_CLOGF(Result == EConnectionUpdateResult::NoConnectionsUpdated, LogVCamEditor, Warning, "Failed to update connection %ls", *ConnectionName.ToString())
```

<a id="sym-916783"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::Make

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_VCamWidget.h, строка 14 · prototype

```
TSharedRef<IConnectionRemapCustomization> UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::Make()
```

[Разбор связанной реализации](symbols-0917.md#sym-916778)

<a id="sym-916784"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::CanGenerateGroup

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_VCamWidget.h, строка 17 · prototype

```
bool UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::CanGenerateGroup(const FShouldGenerateArgs & Args) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916779)

Комментарий исходника

```
~ Begin IConnectionRemappingCustomization Interface
```

<a id="sym-916785"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::Customize

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_VCamWidget.h, строка 18 · prototype

```
void UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::Customize(const FConnectionRemapCustomizationArgs & Args)
```

[Разбор связанной реализации](symbols-0917.md#sym-916781)

<a id="sym-916786"></a>

## UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::OnTargetSettingsChanged

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapCustomization_VCamWidget.h, строка 25 · prototype

```
void UE::VCamCoreEditor::FConnectionRemapCustomization_VCamWidget::OnTargetSettingsChanged(const FVCamConnectionTargetSettings & NewConnectionTargetSettings,FName ConnectionName) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916782)

<a id="sym-916787"></a>

## UE::VCamCoreEditor::FConnectionRemapUtilsImpl::FConnectionRemapUtilsImpl

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapUtilsImpl.cpp, строка 12 · function

```
UE::VCamCoreEditor::FConnectionRemapUtilsImpl::FConnectionRemapUtilsImpl(TSharedRef<IDetailLayoutBuilder> Builder)
```

AST · строки 12–14

```
13 Инициализирует — : Builder(MoveTemp(Builder))
14 Пустое тело функции.
```

<a id="sym-916788"></a>

## UE::VCamCoreEditor::FConnectionRemapUtilsImpl::AddConnection

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapUtilsImpl.cpp, строка 16 · function

```
void UE::VCamCoreEditor::FConnectionRemapUtilsImpl::AddConnection(FAddConnectionArgs Args)
```

AST · строки 16–73

```
18 Объявляет — TSharedPtr<IDetailLayoutBuilder> BuilderPin = Builder.Pin();
19 Если (!BuilderPin)
21   Завершает вызов без значения
24 Объявляет — TSharedPtr<TStructOnScope<FConnectionContainerDummy>> StructData;
25 Если (const TSharedPtr<TStructOnScope<FConnectionContainerDummy>>* ExistingStructData = AddedConnections.Find(Args.ConnectionName))
27   Записывает в StructData значение *ExistingStructData
29 Иначе
31   Объявляет — FConnectionContainerDummy DummyContainer { Args.ConnectionData };
33   Записывает в DummyContainer.Connection.bManuallyConfigureConnection значение true
34   Объявляет — TStructOnScope<FConnectionContainerDummy> StructOnScope(DummyContainer);
35   Записывает в StructData значение MakeShared<TStructOnScope<FConnectionContainerDummy>>(MoveTemp(StructOnScope))
36   Вызывает AddedConnections.Add(Args.ConnectionName, StructData)
39 Объявляет — const FName TargetSettingsPropertyName = GET_MEMBER_NAME_CHECKED(FConnectionContainerDummy, Connection);
40 Объявляет — const TSharedPtr<IPropertyHandle> ConnectionHandle = BuilderPin->AddStructurePropertyData(StructData, TargetSettingsPropertyName);
41 Если (!ensure(ConnectionHandle))
43   Завершает вызов без значения
45 Объявляет — const TSharedPtr<IPropertyHandle> TargetConnectionSettings = ConnectionHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FVCamConnection, ConnectionTargetSettings));
46 Если (!ensure(TargetConnectionSettings))
48   Завершает вызов без значения
51 Вызывает TargetConnectionSettings->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateLambda([TargetConnectionSettings, Callback = MoveTemp(Args.OnTargetSettingsChangedDelegate)]() { void* Data; if (ensure(TargetConnectionSettings->GetValueData(Data) == FPropertyAccess::Success)) { Callback.Execute(*(FVCamConnectionTargetSettings*)Data); } }))
60 Операция — Args.DetailGroup.AddPropertyRow(TargetConnectionSettings.ToSharedRef()) .DisplayName(FText::FromName(Args.ConnectionName)) .CustomWidget(true) .NameContent() [ SNew(STextBlock) .Font(Args.Font) .Text(FText::FromName(Args.ConnectionName)) ] .ValueContent() [ TargetConnectionSettings->CreatePropertyValueWidget() ]
```

<a id="sym-916789"></a>

## UE::VCamCoreEditor::FConnectionRemapUtilsImpl::AddConnection::__anonca77362a0102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapUtilsImpl.cpp, строка 52 · function

```
UE::VCamCoreEditor::FConnectionRemapUtilsImpl::AddConnection::__anonca77362a0102()
```

Лямбда AST · строки 52–58

```
51 Захват лямбды — [TargetConnectionSettings, Callback = MoveTemp(Args.OnTargetSettingsChangedDelegate)]
53 Объявляет — void* Data;
54 Если (ensure(TargetConnectionSettings->GetValueData(Data) == FPropertyAccess::Success))
56   Вызывает Callback.Execute(*(FVCamConnectionTargetSettings*)Data)
```

<a id="sym-916790"></a>

## UE::VCamCoreEditor::FConnectionRemapUtilsImpl::GetRegularFont

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapUtilsImpl.cpp, строка 75 · function

```
FSlateFontInfo UE::VCamCoreEditor::FConnectionRemapUtilsImpl::GetRegularFont() const
```

AST · строки 75–82

```
77 Если (TSharedPtr<IDetailLayoutBuilder> BuilderPin = Builder.Pin())
79   Возвращает BuilderPin->GetDetailFont()
81 Возвращает FSlateFontInfo{}
```

<a id="sym-916791"></a>

## UE::VCamCoreEditor::FConnectionRemapUtilsImpl::ForceRefreshProperties

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapUtilsImpl.cpp, строка 84 · function

```
void UE::VCamCoreEditor::FConnectionRemapUtilsImpl::ForceRefreshProperties() const
```

AST · строки 84–90

```
86 Если (TSharedPtr<IDetailLayoutBuilder> BuilderPin = Builder.Pin())
88   Вызывает BuilderPin->ForceRefreshDetails()
```

<a id="sym-916792"></a>

## UE::VCamCoreEditor::FConnectionRemapUtilsImpl::FConnectionRemapUtilsImpl

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapUtilsImpl.h, строка 15 · prototype

```
UE::VCamCoreEditor::FConnectionRemapUtilsImpl::FConnectionRemapUtilsImpl(TSharedRef<IDetailLayoutBuilder> Builder)
```

[Разбор связанной реализации](symbols-0917.md#sym-916787)

<a id="sym-916793"></a>

## UE::VCamCoreEditor::FConnectionRemapUtilsImpl::AddConnection

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapUtilsImpl.h, строка 18 · prototype

```
void UE::VCamCoreEditor::FConnectionRemapUtilsImpl::AddConnection(FAddConnectionArgs Args)
```

[Разбор связанной реализации](symbols-0917.md#sym-916788)

Комментарий исходника

```
~ Begin IConnectionRemapUtils Interface
```

<a id="sym-916794"></a>

## UE::VCamCoreEditor::FConnectionRemapUtilsImpl::GetRegularFont

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapUtilsImpl.h, строка 19 · prototype

```
FSlateFontInfo UE::VCamCoreEditor::FConnectionRemapUtilsImpl::GetRegularFont() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916790)

<a id="sym-916795"></a>

## UE::VCamCoreEditor::FConnectionRemapUtilsImpl::ForceRefreshProperties

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/ConnectionRemapUtilsImpl.h, строка 20 · prototype

```
void UE::VCamCoreEditor::FConnectionRemapUtilsImpl::ForceRefreshProperties() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916791)

<a id="sym-916796"></a>

## UE::VCamCoreEditor::Private::GenerateWidgetRowNames

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 42 · function

```
TMap<TWeakObjectPtr<UVCamWidget>,FWidgetDisplayInfo> UE::VCamCoreEditor::Private::GenerateWidgetRowNames(TArray<TWeakObjectPtr<UVCamWidget>> SortedWidgets)
```

AST · строки 42–67

```
44 Объявляет — TMap<FName, int32> NameCounter;
45 Объявляет — TMap<TWeakObjectPtr<UVCamWidget>, FWidgetDisplayInfo> TargetDisplayInfo;
46 Перебор — for (const TWeakObjectPtr<UVCamWidget>& Widget : SortedWidgets)
48   Объявляет — FName UniqueNameForWidget = Widget->GetFName();
49   Объявляет — int32& NameCount = NameCounter.FindOrAdd(UniqueNameForWidget);
50   Операция — ++NameCount
52   Если (NameCount > 1)
54     Записывает в UniqueNameForWidget значение FName(FString::Printf(TEXT("%s_%d"), *UniqueNameForWidget.ToString(), NameCount))
57   Объявляет — FWidgetDisplayInfo& Info = TargetDisplayInfo.Add(Widget);
58   Записывает в Info.UniqueName значение UniqueNameForWidget
59   Записывает в Info.WidgetDisplayName значение FText::FromName(Widget->GetFName())
62 Перебор — for (TPair<TWeakObjectPtr<UVCamWidget>, FWidgetDisplayInfo>& Pair : TargetDisplayInfo)
64   Записывает в Pair.Value.bNeedsToDisplayParentWidgetName значение NameCounter[Pair.Key->GetFName()] > 1
66 Возвращает TargetDisplayInfo
```

<a id="sym-916797"></a>

## UE::VCamCoreEditor::Private::SetToolTipForAllChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 69 · function

```
void UE::VCamCoreEditor::Private::SetToolTipForAllChildren(SWidget & Widget,const TAttribute<FText> & TooltipAttribute)
```

AST · строки 69–82

```
71 Вызывает Widget.SetToolTipText(TooltipAttribute)
72 Объявляет — FChildren* Children = Widget.GetChildren();
73 Если (!Children)
75   Завершает вызов без значения
78 Вызывает Children->ForEachWidget([&TooltipAttribute](SWidget& ChildWidget) { SetToolTipForAllChildren(ChildWidget, TooltipAttribute); })
```

<a id="sym-916798"></a>

## UE::VCamCoreEditor::Private::SetToolTipForAllChildren::__anone38850d50102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 79 · function

```
UE::VCamCoreEditor::Private::SetToolTipForAllChildren::__anone38850d50102(SWidget& ChildWidget)
```

Лямбда AST · строки 79–81

```
78 Захват лямбды — [&TooltipAttribute]
80 Вызывает SetToolTipForAllChildren(ChildWidget, TooltipAttribute)
```

<a id="sym-916799"></a>

## UE::VCamCoreEditor::Private::GetActivationNameTooltip

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 84 · function

```
FText UE::VCamCoreEditor::Private::GetActivationNameTooltip(TSharedRef<IPropertyHandle> PropertyHandle,const TWeakObjectPtr<UVCamOutputProviderBase> & WeakOutputProvider)
```

AST · строки 84–95

```
86 Объявляет — FText ActivationReason;
87 Если (UVCamOutputProviderBase* OutputProviderBase = WeakOutputProvider.Get(); OutputProviderBase && !OutputProviderBase->IsActivationChangeAllowedWithReason(!OutputProviderBase->IsActive(), ActivationReason))
90   Возвращает ActivationReason.IsEmpty() ? LOCTEXT("NotAllowed", "Cannot toggle activation") : ActivationReason
93 Объявляет — const FProperty* Property = PropertyHandle->GetProperty();
94 Возвращает Property ? PropertyHandle->GetProperty()->GetToolTipText() : FText::GetEmpty()
```

<a id="sym-916800"></a>

## UE::VCamCoreEditor::Private::GetActivationValueTooltip

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 97 · function

```
FText UE::VCamCoreEditor::Private::GetActivationValueTooltip(TSharedRef<IPropertyHandle> PropertyHandle,const TWeakObjectPtr<UVCamOutputProviderBase> & WeakOutputProvider)
```

AST · строки 97–112

```
99 Объявляет — FText ActivationReason;
100 Если (UVCamOutputProviderBase* OutputProviderBase = WeakOutputProvider.Get(); OutputProviderBase && !OutputProviderBase->IsActivationChangeAllowedWithReason(!OutputProviderBase->IsActive(), ActivationReason))
103   Возвращает ActivationReason.IsEmpty() ? LOCTEXT("NotAllowed", "Cannot toggle activation") : ActivationReason
106 Объявляет — FText TooltipText;
107 Если ( PropertyHandle->GetValueAsFormattedText(TooltipText) == FPropertyAccess::MultipleValues )
109   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
111 Возвращает TooltipText
```

<a id="sym-916801"></a>

## UE::VCamCoreEditor::Private::OverrideIsActiveProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 114 · function

```
void UE::VCamCoreEditor::Private::OverrideIsActiveProperty(IDetailLayoutBuilder & DetailBuilder,IDetailCategoryBuilder & Category,TWeakObjectPtr<UVCamOutputProviderBase> WeakOutputProvider)
```

AST · строки 114–139

```
120 Объявляет — const TSharedRef<IPropertyHandle> PropertyHandle = DetailBuilder.GetProperty(UVCamOutputProviderBase::GetIsActivePropertyName());
121 Объявляет — const TSharedRef<SWidget> NameWidget = PropertyHandle->CreatePropertyNameWidget();
122 Объявляет — const TSharedRef<SWidget> ValueWidget = PropertyHandle->CreatePropertyValueWidget();
124 Объявляет — const TAttribute<FText> NameTooltipTextAttr = TAttribute<FText>::CreateLambda([PropertyHandle, WeakOutputProvider] { return GetActivationNameTooltip(PropertyHandle, WeakOutputProvider); });
128 Объявляет — const TAttribute<FText> ValueTooltipTextAttr = TAttribute<FText>::CreateLambda([PropertyHandle, WeakOutputProvider] { return GetActivationValueTooltip(PropertyHandle, WeakOutputProvider); });
132 Вызывает SetToolTipForAllChildren(*NameWidget, NameTooltipTextAttr)
133 Вызывает SetToolTipForAllChildren(*ValueWidget, ValueTooltipTextAttr)
135 Операция — Category.AddProperty(PropertyHandle) .CustomWidget() .NameContent() [ NameWidget ] .ValueContent()[ ValueWidget ]
```

<a id="sym-916802"></a>

## UE::VCamCoreEditor::Private::OverrideIsActiveProperty::__anone38850d50202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 125 · function

```
UE::VCamCoreEditor::Private::OverrideIsActiveProperty::__anone38850d50202
```

Лямбда AST · строки 125–127

```
124 Захват лямбды — [PropertyHandle, WeakOutputProvider]
126 Возвращает GetActivationNameTooltip(PropertyHandle, WeakOutputProvider)
```

<a id="sym-916803"></a>

## UE::VCamCoreEditor::Private::OverrideIsActiveProperty::__anone38850d50302

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 129 · function

```
UE::VCamCoreEditor::Private::OverrideIsActiveProperty::__anone38850d50302
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [PropertyHandle, WeakOutputProvider]
130 Возвращает GetActivationValueTooltip(PropertyHandle, WeakOutputProvider)
```

<a id="sym-916804"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 142 · function

```
TSharedRef<IDetailCustomization> UE::VCamCoreEditor::FOutputProviderLayoutCustomization::MakeInstance()
```

AST · строки 142–145

```
144 Возвращает MakeShared<FOutputProviderLayoutCustomization>()
```

<a id="sym-916805"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::~FOutputProviderLayoutCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 147 · function

```
UE::VCamCoreEditor::FOutputProviderLayoutCustomization::~FOutputProviderLayoutCustomization()
```

AST · строки 147–156

```
150 Если (CustomizedOutputProvider.IsValid())
152   Вызывает CustomizedOutputProvider->OnActivatedDelegate.Remove(OnActivatedDelegateHandle)
155 Вызывает ClearWidgetData(EditableWidgets)
```

<a id="sym-916806"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::CustomizeDetails

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 158 · function

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 158–194

```
160 Записывает в bRequestedRefresh значение false
162 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
163 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
164 Записывает в CustomizedOutputProvider значение CustomizedObjects.Num() == 1 ? Cast<UVCamOutputProviderBase>(CustomizedObjects[0]) : nullptr
167 Если (!CustomizedOutputProvider.IsValid())
169   Завершает вызов без значения
172 Если (!OnActivatedDelegateHandle.IsValid())
174   Записывает в OnActivatedDelegateHandle значение CustomizedOutputProvider->OnActivatedDelegate.AddSP(this, &FOutputProviderLayoutCustomization::OnActivationChanged)
178 Объявляет — IDetailCategoryBuilder& Category = DetailBuilder.EditCategory(TEXT("Output"));
179 Вызывает Category.SetSortOrder(0)
180 Вызывает Private::OverrideIsActiveProperty(DetailBuilder, Category, CustomizedOutputProvider)
181 Вызывает Category.AddProperty(DetailBuilder.GetProperty(UVCamOutputProviderBase::GetTargetViewportPropertyName()))
182 Вызывает Category.AddProperty(DetailBuilder.GetProperty(UVCamOutputProviderBase::GetUMGClassPropertyName()))
185 Вызывает RebuildWidgetData()
186 Если (!EditableWidgets.IsEmpty())
188   Объявляет — IDetailGroup& WidgetGroup = Category.AddGroup(TEXT("Widgets"), LOCTEXT("WidgetsLabel", "Widgets"));
189   Вызывает ExtendWidgetsRow(DetailBuilder, WidgetGroup)
190   Вызывает GenerateWidgetRows(WidgetGroup, DetailBuilder)
```

<a id="sym-916807"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::CustomizeDetails

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 196 · function

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 196–204

```
198 Если (DetailBuilder != WeakDetailBuilder)
200   Записывает в WeakDetailBuilder значение DetailBuilder
203 Вызывает IDetailCustomization::CustomizeDetails(DetailBuilder)
```

<a id="sym-916808"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ExtendWidgetsRow

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 206 · function

```
FDetailWidgetRow UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ExtendWidgetsRow(IDetailLayoutBuilder & DetailBuilder,IDetailGroup & WidgetGroup)
```

AST · строки 206–241

```
208 Возвращает WidgetGroup.HeaderRow() .NameContent() [ SNew(STextBlock) .Font(DetailBuilder.GetDetailFont()) .Text(LOCTEXT("Widget", "Widgets")) ] .ValueContent() [ SNew(SSimpleComboButton) .Icon(FAppStyle::Get().GetBrush("DetailsView.ViewOptions")) .OnGetMenuContent_Lambda([this]() { FMenuBuilder MenuBuilder(true, nullptr); MenuBuilder.AddMenuEntry( LOCTEXT("FTargetConnectionDisplaySettings.bOnlyShowManuallyConfiguredConnections", "Only Manually Configured Connections"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { Private::DisplaySettings.bOnlyShowManuallyConfiguredConnections = !Private::DisplaySettings.bOnlyShowManuallyConfiguredConnections; ForceRefreshDetailsIfSafe(); }), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([](){ return Private::DisplaySettings.bOnlyShowManuallyConfiguredConnections; }) ), NAME_None, EUserInterfaceActionType::Check ); return MenuBuilder.MakeWidget(); }) ]
```

<a id="sym-916809"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ExtendWidgetsRow::__anone38850d50402

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 220 · function

```
UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ExtendWidgetsRow::__anone38850d50402()
```

Лямбда AST · строки 220–239

```
219 Захват лямбды — [this]
221 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
222 Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("FTargetConnectionDisplaySettings.bOnlyShowManuallyConfiguredConnections", "Only Manually Configured Connections"), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([this]() { Private::DisplaySettings.bOnlyShowManuallyConfiguredConnections = !Private::DisplaySettings.bOnlyShowManuallyConfiguredConnections; ForceRefreshDetailsIfSafe(); }), FCanExecuteAction::CreateLambda([](){ return true; }), FIsActionChecked::CreateLambda([](){ return Private::DisplaySettings.bOnlyShowManuallyConfiguredConnections; }) ), NAME_None, EUserInterfaceActionType::Check )
238 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-916810"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ExtendWidgetsRow::__anone38850d50402::__anone38850d50502

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 228 · function

```
UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ExtendWidgetsRow::__anone38850d50402::__anone38850d50502()
```

Лямбда AST · строки 228–231

```
227 Захват лямбды — [this]
229 Записывает в Private::DisplaySettings.bOnlyShowManuallyConfiguredConnections значение !Private::DisplaySettings.bOnlyShowManuallyConfiguredConnections
230 Вызывает ForceRefreshDetailsIfSafe()
```

<a id="sym-916811"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ExtendWidgetsRow::__anone38850d50402::__anone38850d50602

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 232 · function

```
UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ExtendWidgetsRow::__anone38850d50402::__anone38850d50602()
```

Лямбда AST · строки 232–232

```
232 Захват лямбды — []
232 Возвращает true
```

<a id="sym-916812"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ExtendWidgetsRow::__anone38850d50402::__anone38850d50702

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 233 · function

```
UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ExtendWidgetsRow::__anone38850d50402::__anone38850d50702()
```

Лямбда AST · строки 233–233

```
233 Захват лямбды — []
233 Возвращает Private::DisplaySettings.bOnlyShowManuallyConfiguredConnections
```

<a id="sym-916813"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::RebuildWidgetData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 243 · function

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::RebuildWidgetData()
```

AST · строки 243–277

```
245 Объявляет — const UViewportWidgetOverlay* FullScreenUserWidget = CustomizedOutputProvider->GetUMGWidget();
246 Объявляет — UUserWidget* RootWidget = FullScreenUserWidget ? FullScreenUserWidget->GetWidget() : nullptr;
247 Объявляет — UWidgetTree* WidgetTree = RootWidget ? RootWidget->WidgetTree.Get() : nullptr;
248 Если (!WidgetTree || !RootWidget)
250   Завершает вызов без значения
254 Объявляет — TMap<TWeakObjectPtr<UVCamWidget>, FWidgetData> OldEditableWidgets = MoveTemp(EditableWidgets);
255 Вызывает VCamCore::ForEachWidgetToConsiderForVCam(*RootWidget, [this, &OldEditableWidgets](UWidget* Widget) { if (UVCamWidget* VCamWidget = Cast<UVCamWidget>(Widget)) { FWidgetData ExistingWidgetData; if (OldEditableWidgets.RemoveAndCopyValue(VCamWidget, ExistingWidgetData)) { EditableWidgets.Emplace(VCamWidget, MoveTemp(ExistingWidgetData)); } else if (TSharedPtr<IConnectionRemapCustomization> Customization = FVCamCoreEditorModule::Get().CreateConnectionRemapCustomization(VCamWidget->GetClass())) { const TWeakObjectPtr<UVCamWidget> WeakVCamWidget(VCamWidget); EditableWidgets.Emplace( WeakVCamWidget, FWidgetData{ Customization, MakeShared<FConnectionRemapUtilsImpl>(WeakDetailBuilder.Pin().ToSharedRef()) } ); } } })
276 Вызывает ClearWidgetData(OldEditableWidgets)
```

<a id="sym-916814"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::RebuildWidgetData::__anone38850d50802

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 256 · function

```
UE::VCamCoreEditor::FOutputProviderLayoutCustomization::RebuildWidgetData::__anone38850d50802(UWidget* Widget)
```

Лямбда AST · строки 256–273

```
255 Захват лямбды — [this, &OldEditableWidgets]
257 Если (UVCamWidget* VCamWidget = Cast<UVCamWidget>(Widget))
259   Объявляет — FWidgetData ExistingWidgetData;
260   Если (OldEditableWidgets.RemoveAndCopyValue(VCamWidget, ExistingWidgetData))
262     Вызывает EditableWidgets.Emplace(VCamWidget, MoveTemp(ExistingWidgetData))
264   Иначе
264     Если (TSharedPtr<IConnectionRemapCustomization> Customization = FVCamCoreEditorModule::Get().CreateConnectionRemapCustomization(VCamWidget->GetClass()))
266       Объявляет — const TWeakObjectPtr<UVCamWidget> WeakVCamWidget(VCamWidget);
267       Вызывает EditableWidgets.Emplace( WeakVCamWidget, FWidgetData{ Customization, MakeShared<FConnectionRemapUtilsImpl>(WeakDetailBuilder.Pin().ToSharedRef()) } )
```

<a id="sym-916815"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::GenerateWidgetRows

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 279 · function

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::GenerateWidgetRows(IDetailGroup & RootWidgetGroup,IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 279–317

```
281 Объявляет — TArray<TWeakObjectPtr<UVCamWidget>> SortedWidgets;
282 Вызывает EditableWidgets.GenerateKeyArray(SortedWidgets)
283 Вызывает SortedWidgets.Sort([](const TWeakObjectPtr<UVCamWidget>& First, const TWeakObjectPtr<UVCamWidget>& Second) { return First->GetName() < Second->GetName(); })
288 Объявляет — TMap<TWeakObjectPtr<UVCamWidget>, Private::FWidgetDisplayInfo> WidgetDisplayData = Private::GenerateWidgetRowNames(SortedWidgets);
289 Перебор — for (const TWeakObjectPtr<UVCamWidget>& Widget : SortedWidgets)
291   Объявляет — const FWidgetData* WidgetData = EditableWidgets.Find(Widget);
292   Если (!ensure(WidgetData))
294     Переходит к следующей итерации — continue;
297   Если (!WidgetData->Customization->CanGenerateGroup({ Widget, Private::DisplaySettings}))
299     Переходит к следующей итерации — continue;
302   Объявляет — const Private::FWidgetDisplayInfo& DisplayInfo = WidgetDisplayData[Widget];
304   Объявляет — const FText RowDisplayName = DisplayInfo.bNeedsToDisplayParentWidgetName ? FText::Format(LOCTEXT("WidgetNameFmt", "{0} ({1})"), DisplayInfo.WidgetDisplayName, FText::FromName(Widget->GetOuter()->GetFName())) : DisplayInfo.WidgetDisplayName;
307   Объявляет — IDetailGroup& WidgetGroup = RootWidgetGroup.AddGroup(DisplayInfo.UniqueName, RowDisplayName);
308   Операция — WidgetGroup.HeaderRow() .NameContent() [ SNew(STextBlock) .Text(RowDisplayName) .Font(DetailBuilder.GetDetailFont()) ]
315   Вызывает WidgetData->Customization->Customize({ DetailBuilder, WidgetGroup, WidgetData->RemapUtils.ToSharedRef(), Widget, Private::DisplaySettings })
```

<a id="sym-916816"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::GenerateWidgetRows::__anone38850d50902

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 284 · function

```
UE::VCamCoreEditor::FOutputProviderLayoutCustomization::GenerateWidgetRows::__anone38850d50902(const TWeakObjectPtr<UVCamWidget>& First, const TWeakObjectPtr<UVCamWidget>& Second)
```

Лямбда AST · строки 284–286

```
283 Захват лямбды — []
285 Возвращает First->GetName() < Second->GetName()
```

<a id="sym-916817"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::OnActivationChanged

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 319 · function

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::OnActivationChanged(bool bNewIsActivated)
```

AST · строки 319–347

```
321 Если (bRequestedRefresh || !CustomizedOutputProvider.IsValid())
323   Завершает вызов без значения
326 Объявляет — UWorld* World = CustomizedOutputProvider->GetWorld();
327 Если (!IsValid(World))
329   Завершает вызов без значения
332 Записывает в bRequestedRefresh значение true
333 Вызывает World->GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateLambda([WeakThis = AsWeak()]() { // ForceRefreshDetails may want to delete us ... in that case we must not keep ourselves alive. FOutputProviderLayoutCustomization* This = nullptr; if (TSharedPtr<IDetailCustomization> ThisPin = WeakThis.Pin()) { This = StaticCastSharedPtr<FOutputProviderLayoutCustomization>(ThisPin).Get(); } if (This) { This->ForceRefreshDetailsIfSafe(); } }))
```

<a id="sym-916818"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::OnActivationChanged::__anone38850d50a02

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 334 · function

```
UE::VCamCoreEditor::FOutputProviderLayoutCustomization::OnActivationChanged::__anone38850d50a02()
```

Лямбда AST · строки 334–346

```
333 Захват лямбды — [WeakThis = AsWeak()]
336 Объявляет — FOutputProviderLayoutCustomization* This = nullptr;
337 Если (TSharedPtr<IDetailCustomization> ThisPin = WeakThis.Pin())
339   Записывает в This значение StaticCastSharedPtr<FOutputProviderLayoutCustomization>(ThisPin).Get()
342 Если (This)
344   Вызывает This->ForceRefreshDetailsIfSafe()
```

<a id="sym-916819"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ForceRefreshDetailsIfSafe

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 349 · function

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ForceRefreshDetailsIfSafe() const
```

AST · строки 349–368

```
352 Объявляет — IDetailLayoutBuilder* DetailBuilder = nullptr;
353 Если (TSharedPtr<IDetailLayoutBuilder> DetailBuilderPin = WeakDetailBuilder.Pin())
355   Записывает в DetailBuilder значение DetailBuilderPin.Get()
358 Если (!DetailBuilder)
360   Завершает вызов без значения
363 Объявляет — const bool bCanRefresh = CustomizedOutputProvider.IsValid();
364 Если (bCanRefresh)
366   Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-916820"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ClearWidgetData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.cpp, строка 370 · function

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ClearWidgetData(TMap<TWeakObjectPtr<UVCamWidget>,FWidgetData> & InEditableWidgets)
```

Передаёт управление InEditableWidgets.Empty без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 370–373

```
372 Вызывает InEditableWidgets.Empty()
```

<a id="sym-916821"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.h, строка 23 · prototype

```
TSharedRef<IDetailCustomization> UE::VCamCoreEditor::FOutputProviderLayoutCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0917.md#sym-916804)

<a id="sym-916822"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::CustomizeDetails

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.h, строка 27 · prototype

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0917.md#sym-916806)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-916823"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::CustomizeDetails

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.h, строка 28 · prototype

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0917.md#sym-916807)

<a id="sym-916824"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ExtendWidgetsRow

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.h, строка 58 · prototype

```
FDetailWidgetRow UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ExtendWidgetsRow(IDetailLayoutBuilder & DetailBuilder,IDetailGroup & WidgetGroup)
```

[Разбор связанной реализации](symbols-0917.md#sym-916808)

<a id="sym-916825"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::RebuildWidgetData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.h, строка 59 · prototype

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::RebuildWidgetData()
```

[Разбор связанной реализации](symbols-0917.md#sym-916813)

<a id="sym-916826"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::GenerateWidgetRows

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.h, строка 60 · prototype

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::GenerateWidgetRows(IDetailGroup & RootWidgetGroup,IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0917.md#sym-916815)

<a id="sym-916827"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::OnActivationChanged

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.h, строка 62 · prototype

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::OnActivationChanged(bool bNewIsActivated)
```

[Разбор связанной реализации](symbols-0917.md#sym-916817)

<a id="sym-916828"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ForceRefreshDetailsIfSafe

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.h, строка 63 · prototype

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ForceRefreshDetailsIfSafe() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916819)

<a id="sym-916829"></a>

## UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ClearWidgetData

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/OutputProvider/OutputProviderLayoutCustomization.h, строка 65 · prototype

```
void UE::VCamCoreEditor::FOutputProviderLayoutCustomization::ClearWidgetData(TMap<TWeakObjectPtr<UVCamWidget>,FWidgetData> & InEditableWidgets)
```

[Разбор связанной реализации](symbols-0917.md#sym-916820)

<a id="sym-916830"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::FConnectionTargetNodeBuilder

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.cpp, строка 16 · function

```
UE::VCamCoreEditor::FConnectionTargetNodeBuilder::FConnectionTargetNodeBuilder(TSharedRef<IPropertyHandle> ConnectionTargets,TAttribute<TArray<FName>> ChooseableConnections,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 16–25

```
21 Инициализирует — : ConnectionTargets(MoveTemp(ConnectionTargets)) , ChooseableConnections(MoveTemp(ChooseableConnections)) , RegularFont(CustomizationUtils.GetRegularFont()) , PropertyUtilities(CustomizationUtils.GetPropertyUtilities())
25 Пустое тело функции.
```

<a id="sym-916831"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::InitDelegates

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.cpp, строка 27 · function

```
void UE::VCamCoreEditor::FConnectionTargetNodeBuilder::InitDelegates()
```

AST · строки 27–33

```
29 Вызывает ConnectionTargets->SetOnPropertyValueChanged( // Must be latent because SetOnPropertyValueChanged is called before the value is finally set FSimpleDelegate::CreateSP(this, &FConnectionTargetNodeBuilder::ScheduleChildRebuild) )
```

<a id="sym-916832"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::SetOnRebuildChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.cpp, строка 35 · function

```
void UE::VCamCoreEditor::FConnectionTargetNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

AST · строки 35–38

```
37 Записывает в OnRegenerateChildren значение MoveTemp(InOnRegenerateChildren)
```

<a id="sym-916833"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateHeaderRowContent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.cpp, строка 40 · function

```
void UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 40–51

```
42 Операция — NodeRow .NameContent() [ ConnectionTargets->CreatePropertyNameWidget() ] .ValueContent() [ ConnectionTargets->CreatePropertyValueWidget() ]
```

<a id="sym-916834"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateChildContent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.cpp, строка 53 · function

```
void UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 53–143

```
55 Объявляет — uint32 NumEntry = 0;
56 Вызывает ConnectionTargets->GetNumChildren(NumEntry)
57 Цикл — for (uint32 EntryIndex = 0; EntryIndex < NumEntry; ++EntryIndex)
59   Объявляет — TSharedPtr<IPropertyHandle> EntryHandle = ConnectionTargets->GetChildHandle(EntryIndex);
60   Если (!EntryHandle.IsValid())
62     Переходит к следующей итерации — continue;
65   Вызывает EntryHandle->MarkHiddenByCustomization()
66   Объявляет — TSharedPtr<IPropertyHandle> KeyHandle = EntryHandle->GetKeyHandle();
68   Объявляет — constexpr bool bShowChildren = true;
69   Операция — ChildrenBuilder.AddProperty(EntryHandle.ToSharedRef()) .CustomWidget(bShowChildren) .WholeRowContent() [ SNew(SHorizontalBox) // Add a warning in case the user has changed the widget from which the data of ChooseableConnections originates +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D{ 24.f, 24.f }) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor")) .ToolTipText(LOCTEXT("ConnectionNotFound", "This connection was not found on the target widget.")) .Visibility_Lambda([WeakThis = TWeakPtr<FConnectionTargetNodeBuilder>(SharedThis(this)), KeyHandle]() { if (TSharedPtr<FConnectionTargetNodeBuilder> ThisPin = WeakThis.Pin()) { FName Name; KeyHandle->GetValue(Name); return ThisPin->ChooseableConnections.Get().Contains(Name) ? EVisibility::Collapsed : EVisibility::Visible; } return EVisibility::Collapsed; }) ] +SHorizontalBox::Slot() .AutoWidth() [ SNew(SStringSelectionComboBox) .SelectedItem_Lambda([KeyHandle]() { FString Value; KeyHandle->GetValue(Value); return Value; }) .ItemList(this, &FConnectionTargetNodeBuilder::GetChooseableConnectionsAsStringArray) .OnItemSelected_Lambda([WeakThis = TWeakPtr<FConnectionTargetNodeBuilder>(SharedThis(this)), KeyHandle, PropertyUtils = PropertyUtilities](const FString& SelectedItem) { KeyHandle->NotifyPreChange(); KeyHandle->SetValue(FName(*SelectedItem)); KeyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); if (const TSharedPtr<FConnectionTargetNodeBuilder> This = WeakThis.Pin()) { // Must be latent because SetOnPropertyValueChanged is called before the value is finally set This->ScheduleChildRebuild(); } }) .Font(RegularFont) ] +SHorizontalBox::Slot() .AutoWidth() [ PropertyCustomizationHelpers::MakeInsertDeleteDuplicateButton({}, FExecuteAction::CreateLambda([WeakThis = TWeakPtr<FConnectionTargetNodeBuilder>(SharedThis(this)), EntryIndex, ConnectionTargetsPin = ConnectionTargets]() { ConnectionTargetsPin->NotifyPreChange(); ConnectionTargetsPin->AsMap()->DeleteItem(EntryIndex); ConnectionTargetsPin->NotifyPostChange(EPropertyChangeType::ValueSet); if (const TSharedPtr<FConnectionTargetNodeBuilder> This = WeakThis.Pin()) { // Must be latent because SetOnPropertyValueChanged is called before the value is finally set This->ScheduleChildRebuild(); } }), {}) ] ]
```

<a id="sym-916835"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateChildContent::__anon982dbd740102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.cpp, строка 85 · function

```
UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateChildContent::__anon982dbd740102()
```

Лямбда AST · строки 85–96

```
84 Захват лямбды — [WeakThis = TWeakPtr<FConnectionTargetNodeBuilder>(SharedThis(this)), KeyHandle]
86 Если (TSharedPtr<FConnectionTargetNodeBuilder> ThisPin = WeakThis.Pin())
88   Объявляет — FName Name;
89   Вызывает KeyHandle->GetValue(Name)
91   Возвращает ThisPin->ChooseableConnections.Get().Contains(Name) ? EVisibility::Collapsed : EVisibility::Visible
95 Возвращает EVisibility::Collapsed
```

<a id="sym-916836"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateChildContent::__anon982dbd740202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.cpp, строка 104 · function

```
UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateChildContent::__anon982dbd740202()
```

Лямбда AST · строки 104–108

```
103 Захват лямбды — [KeyHandle]
105 Объявляет — FString Value;
106 Вызывает KeyHandle->GetValue(Value)
107 Возвращает Value
```

<a id="sym-916837"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateChildContent::__anon982dbd740302

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.cpp, строка 111 · function

```
UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateChildContent::__anon982dbd740302(const FString& SelectedItem)
```

Лямбда AST · строки 111–121

```
110 Захват лямбды — [WeakThis = TWeakPtr<FConnectionTargetNodeBuilder>(SharedThis(this)), KeyHandle, PropertyUtils = PropertyUtilities]
112 Вызывает KeyHandle->NotifyPreChange()
113 Вызывает KeyHandle->SetValue(FName(*SelectedItem))
114 Вызывает KeyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
116 Если (const TSharedPtr<FConnectionTargetNodeBuilder> This = WeakThis.Pin())
119   Вызывает This->ScheduleChildRebuild()
```

<a id="sym-916838"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateChildContent::__anon982dbd740402

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.cpp, строка 129 · function

```
UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateChildContent::__anon982dbd740402()
```

Лямбда AST · строки 129–139

```
128 Захват лямбды — [WeakThis = TWeakPtr<FConnectionTargetNodeBuilder>(SharedThis(this)), EntryIndex, ConnectionTargetsPin = ConnectionTargets]
130 Вызывает ConnectionTargetsPin->NotifyPreChange()
131 Вызывает ConnectionTargetsPin->AsMap()->DeleteItem(EntryIndex)
132 Вызывает ConnectionTargetsPin->NotifyPostChange(EPropertyChangeType::ValueSet)
134 Если (const TSharedPtr<FConnectionTargetNodeBuilder> This = WeakThis.Pin())
137   Вызывает This->ScheduleChildRebuild()
```

<a id="sym-916839"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GetChooseableConnectionsAsStringArray

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.cpp, строка 145 · function

```
TArray<FString> UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GetChooseableConnectionsAsStringArray() const
```

AST · строки 145–150

```
147 Объявляет — TArray<FString> AsArray;
148 Вызывает Algo::Transform(ChooseableConnections.Get(), AsArray, [](FName Connection){ return Connection.ToString(); })
149 Возвращает AsArray
```

<a id="sym-916840"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GetChooseableConnectionsAsStringArray::__anon982dbd740502

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.cpp, строка 148 · function

```
UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GetChooseableConnectionsAsStringArray::__anon982dbd740502(FName Connection)
```

Лямбда AST · строки 148–148

```
148 Захват лямбды — []
148 Возвращает Connection.ToString()
```

<a id="sym-916841"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::ScheduleChildRebuild

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.cpp, строка 152 · function

```
void UE::VCamCoreEditor::FConnectionTargetNodeBuilder::ScheduleChildRebuild()
```

AST · строки 152–155

```
154 Вызывает PropertyUtilities->EnqueueDeferredAction(FSimpleDelegate::CreateSP(this, &FConnectionTargetNodeBuilder::RebuilChildren))
```

<a id="sym-916842"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::RebuilChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.cpp, строка 157 · function

```
void UE::VCamCoreEditor::FConnectionTargetNodeBuilder::RebuilChildren()
```

AST · строки 157–161

```
159 Вызывает check(OnRegenerateChildren.IsBound())
160 Вызывает OnRegenerateChildren.Execute()
```

<a id="sym-916843"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::FConnectionTargetNodeBuilder

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.h, строка 24 · prototype

```
UE::VCamCoreEditor::FConnectionTargetNodeBuilder::FConnectionTargetNodeBuilder(TSharedRef<IPropertyHandle> ConnectionTargets,TAttribute<TArray<FName>> ChooseableConnections,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0917.md#sym-916830)

<a id="sym-916844"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::InitDelegates

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.h, строка 26 · prototype

```
void UE::VCamCoreEditor::FConnectionTargetNodeBuilder::InitDelegates()
```

[Разбор связанной реализации](symbols-0917.md#sym-916831)

<a id="sym-916845"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::SetOnRebuildChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.h, строка 29 · prototype

```
void UE::VCamCoreEditor::FConnectionTargetNodeBuilder::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

[Разбор связанной реализации](symbols-0917.md#sym-916832)

Комментарий исходника

```
~ Begin IDetailCustomNodeBuilder Interface
```

<a id="sym-916846"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateHeaderRowContent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.h, строка 30 · prototype

```
void UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0917.md#sym-916833)

<a id="sym-916847"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateChildContent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.h, строка 31 · prototype

```
void UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0917.md#sym-916834)

<a id="sym-916848"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GetName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.h, строка 32 · function

```
FName UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GetName() const
```

Возвращает результат TEXT с аргументами "Connection Targets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает TEXT("Connection Targets")
```

<a id="sym-916849"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GetChooseableConnectionsAsStringArray

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.h, строка 48 · prototype

```
TArray<FString> UE::VCamCoreEditor::FConnectionTargetNodeBuilder::GetChooseableConnectionsAsStringArray() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916839)

<a id="sym-916850"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::ScheduleChildRebuild

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.h, строка 50 · prototype

```
void UE::VCamCoreEditor::FConnectionTargetNodeBuilder::ScheduleChildRebuild()
```

[Разбор связанной реализации](symbols-0917.md#sym-916841)

<a id="sym-916851"></a>

## UE::VCamCoreEditor::FConnectionTargetNodeBuilder::RebuilChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/ConnectionTargetNodeBuilder.h, строка 51 · prototype

```
void UE::VCamCoreEditor::FConnectionTargetNodeBuilder::RebuilChildren()
```

[Разбор связанной реализации](symbols-0917.md#sym-916842)

<a id="sym-916852"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::Construct

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.cpp, строка 12 · function

```
void UE::VCamCoreEditor::SStringSelectionComboBox::Construct(const FArguments & InArgs)
```

AST · строки 12–40

```
14 Записывает в ItemListAttribute значение InArgs._ItemList
15 Записывает в OnItemSelected значение InArgs._OnItemSelected
16 Записывает в Font значение InArgs._Font
18 Вызывает RefreshItemList()
19 Объявляет — const FString SelectedItemName = InArgs._SelectedItem.IsSet() ? InArgs._SelectedItem.Get() : FString{};
20 Объявляет — const TSharedPtr<FString>* InitiallySelectedItem = Algo::FindByPredicate(ItemList, [SelectedItemName](const TSharedPtr<FString>& Item) { return Item && *Item.Get() == SelectedItemName; });
25 Вызывает SSearchableComboBox::Construct(SSearchableComboBox::FArguments() .HasDownArrow(true) .OptionsSource(&ItemList) .OnGenerateWidget(this, &SStringSelectionComboBox::OnGenerateComboWidget) .OnSelectionChanged(this, &SStringSelectionComboBox::OnSelectionChangedInternal) .OnComboBoxOpening(this, &SStringSelectionComboBox::RefreshItemList) .InitiallySelectedItem(InitiallySelectedItem ? *InitiallySelectedItem : nullptr) .SearchVisibility(this, &SStringSelectionComboBox::GetSearchVisibility) .Content() [ SNew(STextBlock) .Text_Lambda([GetSelectedItemAttr = InArgs._SelectedItem](){ return GetSelectedItemAttr.IsSet() ? FText::FromString(GetSelectedItemAttr.Get()) : FText::GetEmpty(); }) .Font(Font) ] )
```

<a id="sym-916853"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::Construct::__anon032781b90102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.cpp, строка 21 · function

```
UE::VCamCoreEditor::SStringSelectionComboBox::Construct::__anon032781b90102(const TSharedPtr<FString>& Item)
```

Лямбда AST · строки 21–23

```
20 Захват лямбды — [SelectedItemName]
22 Возвращает Item && *Item.Get() == SelectedItemName
```

<a id="sym-916854"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::Construct::__anon032781b90202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.cpp, строка 36 · function

```
UE::VCamCoreEditor::SStringSelectionComboBox::Construct::__anon032781b90202()
```

Лямбда AST · строки 36–36

```
36 Захват лямбды — [GetSelectedItemAttr = InArgs._SelectedItem]
36 Возвращает GetSelectedItemAttr.IsSet() ? FText::FromString(GetSelectedItemAttr.Get()) : FText::GetEmpty()
```

<a id="sym-916855"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::RefreshItemList

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.cpp, строка 42 · function

```
void UE::VCamCoreEditor::SStringSelectionComboBox::RefreshItemList()
```

AST · строки 42–71

```
44 Объявляет — TArray<FString> NewItemList = ItemListAttribute.Get();
45 Объявляет — const bool bHasChanged = [this, &NewItemList]() { if (ItemList.Num() != NewItemList.Num()) { return true; } for (int32 i = 0; i < ItemList.Num(); ++i) { if (ItemList[i] && *ItemList[i].Get() != NewItemList[i]) { return true; } } return false; }();
61 Если (!bHasChanged)
63   Завершает вызов без значения
66 Вызывает ItemList.Empty(NewItemList.Num())
67 Перебор — for (const FString& Item : NewItemList)
69   Вызывает ItemList.Emplace(MakeShared<FString>(Item))
```

<a id="sym-916856"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::RefreshItemList::__anon032781b90302

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.cpp, строка 46 · function

```
UE::VCamCoreEditor::SStringSelectionComboBox::RefreshItemList::__anon032781b90302()
```

Лямбда AST · строки 46–60

```
45 Захват лямбды — [this, &NewItemList]
47 Если (ItemList.Num() != NewItemList.Num())
49   Возвращает true
52 Цикл — for (int32 i = 0; i < ItemList.Num(); ++i)
54   Если (ItemList[i] && *ItemList[i].Get() != NewItemList[i])
56     Возвращает true
59 Возвращает false
```

<a id="sym-916857"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::OnSelectionChangedInternal

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.cpp, строка 73 · function

```
void UE::VCamCoreEditor::SStringSelectionComboBox::OnSelectionChangedInternal(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo)
```

AST · строки 73–79

```
75 Если (InSelectedItem)
77   Вызывает OnItemSelected.ExecuteIfBound(*InSelectedItem)
```

<a id="sym-916858"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::OnGenerateComboWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.cpp, строка 81 · function

```
TSharedRef<SWidget> UE::VCamCoreEditor::SStringSelectionComboBox::OnGenerateComboWidget(TSharedPtr<FString> InComboString)
```

AST · строки 81–86

```
83 Возвращает SNew(STextBlock) .Text(FText::FromString(*InComboString)) .Font(Font)
```

<a id="sym-916859"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::GetSearchVisibility

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.cpp, строка 88 · function

```
EVisibility UE::VCamCoreEditor::SStringSelectionComboBox::GetSearchVisibility() const
```

AST · строки 88–94

```
90 Объявляет — constexpr uint32 ShowSearchForItemCount = 5;
91 Возвращает ItemList.Num() >= ShowSearchForItemCount ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-916860"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.h, строка 13 · prototype

```
UE::VCamCoreEditor::SStringSelectionComboBox::DECLARE_DELEGATE_OneParam(FOnItemSelected,const FString &)
```

Явное объявление · строки 13–13

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnItemSelected,const FString &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-916861"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::SLATE_BEGIN_ARGS

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.h, строка 15 · function

```
UE::VCamCoreEditor::SStringSelectionComboBox::SLATE_BEGIN_ARGS(SStringSelectionComboBox)
```

AST · строки 15–16

```
16 Пустое тело функции.
```

<a id="sym-916862"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::SLATE_ATTRIBUTE

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.h, строка 17 · prototype

```
UE::VCamCoreEditor::SStringSelectionComboBox::SLATE_ATTRIBUTE(FString,SelectedItem)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-916863"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::RefreshItemList

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.h, строка 34 · prototype

```
void UE::VCamCoreEditor::SStringSelectionComboBox::RefreshItemList()
```

[Разбор связанной реализации](symbols-0917.md#sym-916855)

<a id="sym-916864"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::OnSelectionChangedInternal

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.h, строка 36 · prototype

```
void UE::VCamCoreEditor::SStringSelectionComboBox::OnSelectionChangedInternal(TSharedPtr<FString> InSelectedItem,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0917.md#sym-916857)

<a id="sym-916865"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::OnGenerateComboWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.h, строка 37 · prototype

```
TSharedRef<SWidget> UE::VCamCoreEditor::SStringSelectionComboBox::OnGenerateComboWidget(TSharedPtr<FString> InComboString)
```

[Разбор связанной реализации](symbols-0917.md#sym-916858)

<a id="sym-916866"></a>

## UE::VCamCoreEditor::SStringSelectionComboBox::GetSearchVisibility

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/SStringSelectionComboBox.h, строка 38 · prototype

```
EVisibility UE::VCamCoreEditor::SStringSelectionComboBox::GetSearchVisibility() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916859)

<a id="sym-916867"></a>

## UE::VCamCoreEditor::FVCamStateSwitcherWidgetCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/VCamStateSwitcherWidgetCustomization.cpp, строка 13 · function

```
TSharedRef<IDetailCustomization> UE::VCamCoreEditor::FVCamStateSwitcherWidgetCustomization::MakeInstance()
```

AST · строки 13–16

```
15 Возвращает MakeShared<FVCamStateSwitcherWidgetCustomization>()
```

<a id="sym-916868"></a>

## UE::VCamCoreEditor::FVCamStateSwitcherWidgetCustomization::CustomizeDetails

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/VCamStateSwitcherWidgetCustomization.cpp, строка 18 · function

```
void UE::VCamCoreEditor::FVCamStateSwitcherWidgetCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

Передаёт управление CustomizeCurrentState с аргументами DetailBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает CustomizeCurrentState(DetailBuilder)
```

<a id="sym-916869"></a>

## UE::VCamCoreEditor::FVCamStateSwitcherWidgetCustomization::CustomizeCurrentState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/VCamStateSwitcherWidgetCustomization.cpp, строка 23 · function

```
void UE::VCamCoreEditor::FVCamStateSwitcherWidgetCustomization::CustomizeCurrentState(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 23–41

```
25 Объявляет — const TSharedRef<IPropertyHandle> CurrentStatePropertyHandle = DetailBuilder.GetProperty(UVCamStateSwitcherWidget::GetCurrentStatePropertyName());
26 Объявляет — TArray<TWeakObjectPtr<UObject>> CustomizedObjects;
27 Вызывает DetailBuilder.GetObjectsBeingCustomized(CustomizedObjects)
28 Объявляет — UVCamStateSwitcherWidget* StateSwitcher = CustomizedObjects.Num() == 1 ? Cast<UVCamStateSwitcherWidget>(CustomizedObjects[0]) : nullptr;
31 Если (!StateSwitcher)
33   Завершает вызов без значения
36 Объявляет — IDetailPropertyRow* PropertyRow = DetailBuilder.EditDefaultProperty(CurrentStatePropertyHandle);
37 Если (ensure(PropertyRow))
39   Вызывает StateSwitcher::CustomizeCurrentState(*StateSwitcher, *PropertyRow, CurrentStatePropertyHandle, DetailBuilder.GetDetailFont())
```

<a id="sym-916870"></a>

## UE::VCamCoreEditor::FVCamStateSwitcherWidgetCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/VCamStateSwitcherWidgetCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> UE::VCamCoreEditor::FVCamStateSwitcherWidgetCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0917.md#sym-916867)

<a id="sym-916871"></a>

## UE::VCamCoreEditor::FVCamStateSwitcherWidgetCustomization::CustomizeCurrentState

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/VCamStateSwitcherWidgetCustomization.h, строка 15 · prototype

```
void UE::VCamCoreEditor::FVCamStateSwitcherWidgetCustomization::CustomizeCurrentState(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0917.md#sym-916869)

<a id="sym-916872"></a>

## UE::VCamCoreEditor::FVCamStateSwitcherWidgetCustomization::CustomizeDetails

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/VCamStateSwitcherWidgetCustomization.h, строка 18 · prototype

```
void UE::VCamCoreEditor::FVCamStateSwitcherWidgetCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0917.md#sym-916868)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-916873"></a>

## UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/WidgetConnectionConfigTypeCustomization.cpp, строка 24 · function

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::MakeInstance()
```

AST · строки 24–27

```
26 Возвращает MakeShared<FWidgetConnectionConfigTypeCustomization>()
```

<a id="sym-916874"></a>

## UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/WidgetConnectionConfigTypeCustomization.cpp, строка 29 · function

```
void UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 29–43

```
34 Операция — HeaderRow. NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-916875"></a>

## UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/WidgetConnectionConfigTypeCustomization.cpp, строка 45 · function

```
void UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 45–74

```
51 Объявляет — uint32 NumChildren;
52 Вызывает StructPropertyHandle->GetNumChildren( NumChildren )
53 Объявляет — const FName WidgetProperty = GET_MEMBER_NAME_CHECKED(FWidgetConnectionConfig, Widget);
54 Объявляет — const FName ConnectionTargetsProperty = GET_MEMBER_NAME_CHECKED(FWidgetConnectionConfig, ConnectionTargets);
56 Объявляет — TSharedPtr<IPropertyHandle> WidgetReferencePropertyHandle;
57 Объявляет — TSharedPtr<IPropertyHandle> ConnectionTargetsPropertyHandle;
59 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
61   Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = StructPropertyHandle->GetChildHandle(ChildIndex);
62   Если (ChildProperty->GetProperty() && ChildProperty->GetProperty()->GetFName() == WidgetProperty)
64     Записывает в WidgetReferencePropertyHandle значение ChildProperty
66   Иначе
66     Если (ChildProperty->GetProperty() && ChildProperty->GetProperty()->GetFName() == ConnectionTargetsProperty)
68       Записывает в ConnectionTargetsPropertyHandle значение ChildProperty
72 Вызывает ChildBuilder.AddProperty(WidgetReferencePropertyHandle.ToSharedRef())
73 Вызывает CustomizeConnectionTargetsReferenceProperty(StructPropertyHandle, ConnectionTargetsPropertyHandle.ToSharedRef(), ChildBuilder, CustomizationUtils)
```

<a id="sym-916876"></a>

## UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CustomizeConnectionTargetsReferenceProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/WidgetConnectionConfigTypeCustomization.cpp, строка 76 · function

```
void UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CustomizeConnectionTargetsReferenceProperty(TSharedRef<IPropertyHandle> StructPropertyHandle,TSharedRef<IPropertyHandle> ConnectionTargetsPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils) const
```

AST · строки 76–91

```
83 Вызывает ConnectionTargetsPropertyHandle->MarkHiddenByCustomization()
84 Объявляет — const TSharedRef<FConnectionTargetNodeBuilder> CustomBuilder = MakeShared<FConnectionTargetNodeBuilder>( ConnectionTargetsPropertyHandle, CreateGetConnectionsFromChildWidgetAttribute(StructPropertyHandle, CustomizationUtils), CustomizationUtils );
89 Вызывает CustomBuilder->InitDelegates()
90 Вызывает ChildBuilder.AddCustomBuilder(CustomBuilder)
```

<a id="sym-916877"></a>

## UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CreateGetConnectionsFromChildWidgetAttribute

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/WidgetConnectionConfigTypeCustomization.cpp, строка 93 · function

```
TAttribute<TArray<FName>> UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CreateGetConnectionsFromChildWidgetAttribute(TSharedRef<IPropertyHandle> StructPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils) const
```

AST · строки 93–137

```
98 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = CustomizationUtils.GetPropertyUtilities()->GetSelectedObjects();
99 Если (SelectedObjects.Num() != 1 || !SelectedObjects[0].IsValid())
101   Возвращает TArray<FName>{}
104 Объявляет — UObject* EditedObject = SelectedObjects[0].Get();
105 Объявляет — UVCamStateSwitcherWidget* StateSwitcherWidget = Cast<UVCamStateSwitcherWidget>(EditedObject);
106 Если (!StateSwitcherWidget)
108   Вызывает UE_LOGF(LogVCamEditor, Error, "FWidgetConnectionConfig was expected to be within an UVCamStateSwitcherWidget object!")
109   Возвращает TArray<FName>{}
112 Возвращает TAttribute<TArray<FName>>::CreateLambda([WeakStateSwitcher = TWeakObjectPtr<UVCamStateSwitcherWidget>(StateSwitcherWidget), StructPropertyHandle]() -> TArray<FName> { if (!WeakStateSwitcher.IsValid()) { return {}; } void* Data; const FPropertyAccess::Result AccessResult = StructPropertyHandle->GetValueData(Data); if (AccessResult != FPropertyAccess::Success) { return {}; } FWidgetConnectionConfig* ConfigData = reinterpret_cast<FWidgetConnectionConfig*>(Data); const UVCamWidget* VCamWidget = ConfigData->ResolveWidget(WeakStateSwitcher.Get()); if (!VCamWidget) { return {}; } TArray<FName> Result; VCamWidget->Connections.GenerateKeyArray(Result); return Result; })
```

<a id="sym-916878"></a>

## UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CreateGetConnectionsFromChildWidgetAttribute::__anon638a31350102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/WidgetConnectionConfigTypeCustomization.cpp, строка 113 · function

```
TArray<FName> UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CreateGetConnectionsFromChildWidgetAttribute::__anon638a31350102()
```

Лямбда AST · строки 113–136

```
112 Захват лямбды — [WeakStateSwitcher = TWeakObjectPtr<UVCamStateSwitcherWidget>(StateSwitcherWidget), StructPropertyHandle]
114 Если (!WeakStateSwitcher.IsValid())
116   Возвращает {}
119 Объявляет — void* Data;
120 Объявляет — const FPropertyAccess::Result AccessResult = StructPropertyHandle->GetValueData(Data);
121 Если (AccessResult != FPropertyAccess::Success)
123   Возвращает {}
126 Объявляет — FWidgetConnectionConfig* ConfigData = reinterpret_cast<FWidgetConnectionConfig*>(Data);
127 Объявляет — const UVCamWidget* VCamWidget = ConfigData->ResolveWidget(WeakStateSwitcher.Get());
128 Если (!VCamWidget)
130   Возвращает {}
133 Объявляет — TArray<FName> Result;
134 Вызывает VCamWidget->Connections.GenerateKeyArray(Result)
135 Возвращает Result
```

<a id="sym-916879"></a>

## UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/WidgetConnectionConfigTypeCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0917.md#sym-916873)

<a id="sym-916880"></a>

## UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/WidgetConnectionConfigTypeCustomization.h, строка 21 · prototype

```
void UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0917.md#sym-916874)

Комментарий исходника

```
~ Begin IStructCustomization Interface
```

<a id="sym-916881"></a>

## UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/WidgetConnectionConfigTypeCustomization.h, строка 22 · prototype

```
void UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0917.md#sym-916875)

<a id="sym-916882"></a>

## UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CustomizeConnectionTargetsReferenceProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/WidgetConnectionConfigTypeCustomization.h, строка 27 · prototype

```
void UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CustomizeConnectionTargetsReferenceProperty(TSharedRef<IPropertyHandle> StructPropertyHandle,TSharedRef<IPropertyHandle> ConnectionTargetsPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916876)

<a id="sym-916883"></a>

## UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CreateGetConnectionsFromChildWidgetAttribute

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/StateSwitcher/WidgetConnectionConfigTypeCustomization.h, строка 28 · prototype

```
TAttribute<TArray<FName>> UE::VCamCoreEditor::FWidgetConnectionConfigTypeCustomization::CreateGetConnectionsFromChildWidgetAttribute(TSharedRef<IPropertyHandle> StructPropertyHandle,IPropertyTypeCustomizationUtils & CustomizationUtils) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916877)

<a id="sym-916884"></a>

## UE::VCamCoreEditor::SortNamesAlphabeticallyAndPrependNone

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 25 · function

```
TArray<FName> & UE::VCamCoreEditor::SortNamesAlphabeticallyAndPrependNone(TArray<FName> & Names)
```

Границы Ctags · строки 25–31

```
27 Вызывает Names.Sort([](const FName& Left, const FName& Right){ return Left.LexicalLess(Right); })
29 Вызывает Names.Insert(NAME_None, 0)
30 Возвращает Names
```

<a id="sym-916885"></a>

## UE::VCamCoreEditor::SortNamesAlphabeticallyAndPrependNone::__anonbb7c87e10102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 27 · function

```
UE::VCamCoreEditor::SortNamesAlphabeticallyAndPrependNone::__anonbb7c87e10102(const FName& Left, const FName& Right)
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — []
27 Возвращает Left.LexicalLess(Right)
```

<a id="sym-916886"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 33 · function

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::MakeInstance(TSharedRef<ConnectionTargetContextFinding::IContextFinderForConnectionTargetSettings> ContextFinder)
```

AST · строки 33–36

```
35 Возвращает MakeShared<FConnectionTargetSettingsTypeCustomization>(MoveTemp(ContextFinder))
```

<a id="sym-916887"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::FConnectionTargetSettingsTypeCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 38 · function

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::FConnectionTargetSettingsTypeCustomization(TSharedRef<ConnectionTargetContextFinding::IContextFinderForConnectionTargetSettings> ContextFinder)
```

AST · строки 38–40

```
39 Инициализирует — : ContextFinder(MoveTemp(ContextFinder))
40 Пустое тело функции.
```

<a id="sym-916888"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 42 · function

```
void UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 42–56

```
47 Операция — HeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-916889"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 58 · function

```
void UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 58–95

```
63 Объявляет — const FName WidgetProperty = GET_MEMBER_NAME_CHECKED(FVCamConnectionTargetSettings, TargetModifierName);
64 Объявляет — const FName ConnectionTargetsProperty = GET_MEMBER_NAME_CHECKED(FVCamConnectionTargetSettings, TargetConnectionPoint);
65 Объявляет — TSharedPtr<IPropertyHandle> TargetModifierNameProperty;
66 Объявляет — TSharedPtr<IPropertyHandle> TargetConnectionPointProperty;
68 Объявляет — uint32 NumChildren;
69 Вызывает PropertyHandle->GetNumChildren( NumChildren)
70 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
72   Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = PropertyHandle->GetChildHandle(ChildIndex);
73   Если (ChildProperty->GetProperty() && ChildProperty->GetProperty()->GetFName() == WidgetProperty)
75     Записывает в TargetModifierNameProperty значение ChildProperty
77   Иначе
77     Если (ChildProperty->GetProperty() && ChildProperty->GetProperty()->GetFName() == ConnectionTargetsProperty)
79       Записывает в TargetConnectionPointProperty значение ChildProperty
84 Вызывает AddScopeRow(ChildBuilder, CustomizationUtils)
86 Объявляет — const TSharedRef<IPropertyUtilities> Utils = CustomizationUtils.GetPropertyUtilities().ToSharedRef();
89 Объявляет — IDetailPropertyRow& ModifierRow = ChildBuilder.AddProperty(TargetModifierNameProperty.ToSharedRef());
90 Вызывает CustomizeModifier(TargetModifierNameProperty.ToSharedRef(), ModifierRow, PropertyHandle, Utils)
93 Объявляет — IDetailPropertyRow& TargetConnectionRow = ChildBuilder.AddProperty(TargetModifierNameProperty.ToSharedRef());
94 Вызывает CustomizeConnectionPoint(TargetModifierNameProperty.ToSharedRef(), TargetConnectionPointProperty.ToSharedRef(), TargetConnectionRow, PropertyHandle, Utils)
```

<a id="sym-916890"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::AddScopeRow

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 97 · function

```
void UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::AddScopeRow(IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 97–129

```
100 Операция — ChildBuilder.AddCustomRow(FText::GetEmpty()) .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("Scope.Name", "Scope")) .ToolTipText(LOCTEXT("Scope.Tooltip", "Helps in suggesting connections points. Either:\n1. Select an Actor Blueprint containing a UVCamComponent, or\n2. Click an actor in the level containing a UVCamComponent")) .Font(CustomizationUtils.GetRegularFont()) ] .ValueContent() [ SNew(STextBlock) .Text_Lambda([]() { const FSelectedComponentInfo ConnectionPointSourceInfo = GetUserFocusedConnectionPointSource(); switch (ConnectionPointSourceInfo.ComponentSource) { case EComponentSource::ContentBrowser: check(ConnectionPointSourceInfo.Component.IsValid()); return FText::Format(LOCTEXT("Scope.ContentBrowser", "Asset: {0}"), FText::FromString(ConnectionPointSourceInfo.Component->GetPackage()->GetName())); case EComponentSource::LevelSelection: check(ConnectionPointSourceInfo.Component.IsValid()); return FText::Format(LOCTEXT("Scope.LevelSelection", "Actor: {0}"), FText::FromString(ConnectionPointSourceInfo.Component->GetOwner()->GetActorLabel()) ); case EComponentSource::None: default: return LOCTEXT("Scope.None", "No object selected"); } }) .Font(CustomizationUtils.GetRegularFont()) ]
```

<a id="sym-916891"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::AddScopeRow::__anonbb7c87e10202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 112 · function

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::AddScopeRow::__anonbb7c87e10202()
```

Лямбда AST · строки 112–126

```
111 Захват лямбды — []
113 Объявляет — const FSelectedComponentInfo ConnectionPointSourceInfo = GetUserFocusedConnectionPointSource();
114 Выбор ветви — switch (ConnectionPointSourceInfo.ComponentSource)
116   Ветка EComponentSource::ContentBrowser
117     Вызывает check(ConnectionPointSourceInfo.Component.IsValid())
118     Возвращает FText::Format(LOCTEXT("Scope.ContentBrowser", "Asset: {0}"), FText::FromString(ConnectionPointSourceInfo.Component->GetPackage()->GetName()))
119   Ветка EComponentSource::LevelSelection
120     Вызывает check(ConnectionPointSourceInfo.Component.IsValid())
121     Возвращает FText::Format(LOCTEXT("Scope.LevelSelection", "Actor: {0}"), FText::FromString(ConnectionPointSourceInfo.Component->GetOwner()->GetActorLabel()) )
122   Ветка EComponentSource::None
123   Ветка default
124     Возвращает LOCTEXT("Scope.None", "No object selected")
```

<a id="sym-916892"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeModifier

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 131 · function

```
void UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeModifier(TSharedRef<IPropertyHandle> ModifierHandle,IDetailPropertyRow & Row,TSharedRef<IPropertyHandle> ConnectionTargetSettingsStructHandle,TSharedRef<IPropertyUtilities> PropertyUtils) const
```

AST · строки 131–162

```
138 Вызывает CustomizeNameProperty(ModifierHandle, Row, TAttribute<TArray<FName>>::CreateLambda([ConnectionTargetSettingsStructHandle, PropertyUtils, ContextFinder = ContextFinder]() -> TArray<FName> { UVCamComponent* DataSource = GetUserFocusedConnectionPointSource().Component.Get(); if (!DataSource) { return {}; } // If the property is within some special struct from which we can retrieve a FVCamConnection, narrow down the list of suggested modifiers TArray<FName> Result; auto ProcessIfContextFound = [&Result, DataSource](const FVCamConnection& Connection) { Result = VCamCore::ConnectionUtils::FindCompatibleModifierNames(Connection, *DataSource); }; auto ProcessIfNoContext = [&Result, DataSource]() { Result = DataSource->GetAllModifierNames(); }; ContextFinder->FindAndProcessContext(ConnectionTargetSettingsStructHandle, PropertyUtils.Get(), ProcessIfContextFound, ProcessIfNoContext); return SortNamesAlphabeticallyAndPrependNone(Result); }), TAttribute<bool>::CreateLambda([](){ return GetUserFocusedConnectionPointSource().ComponentSource != EComponentSource::None; }) )
```

<a id="sym-916893"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeModifier::__anonbb7c87e10302

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 140 · function

```
TArray<FName> UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeModifier::__anonbb7c87e10302()
```

Лямбда AST · строки 140–159

```
139 Захват лямбды — [ConnectionTargetSettingsStructHandle, PropertyUtils, ContextFinder = ContextFinder]
141 Объявляет — UVCamComponent* DataSource = GetUserFocusedConnectionPointSource().Component.Get();
142 Если (!DataSource)
144   Возвращает {}
148 Объявляет — TArray<FName> Result;
149 Объявляет — auto ProcessIfContextFound = [&Result, DataSource](const FVCamConnection& Connection) { Result = VCamCore::ConnectionUtils::FindCompatibleModifierNames(Connection, *DataSource); };
153 Объявляет — auto ProcessIfNoContext = [&Result, DataSource]() { Result = DataSource->GetAllModifierNames(); };
157 Вызывает ContextFinder->FindAndProcessContext(ConnectionTargetSettingsStructHandle, PropertyUtils.Get(), ProcessIfContextFound, ProcessIfNoContext)
158 Возвращает SortNamesAlphabeticallyAndPrependNone(Result)
```

<a id="sym-916894"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeModifier::__anonbb7c87e10302::__anonbb7c87e10402

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 150 · function

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeModifier::__anonbb7c87e10302::__anonbb7c87e10402(const FVCamConnection& Connection)
```

Лямбда AST · строки 150–152

```
149 Захват лямбды — [&Result, DataSource]
151 Записывает в Result значение VCamCore::ConnectionUtils::FindCompatibleModifierNames(Connection, *DataSource)
```

<a id="sym-916895"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeModifier::__anonbb7c87e10302::__anonbb7c87e10502

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 154 · function

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeModifier::__anonbb7c87e10302::__anonbb7c87e10502()
```

Лямбда AST · строки 154–156

```
153 Захват лямбды — [&Result, DataSource]
155 Записывает в Result значение DataSource->GetAllModifierNames()
```

<a id="sym-916896"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeModifier::__anonbb7c87e10602

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 160 · function

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeModifier::__anonbb7c87e10602()
```

Лямбда AST · строки 160–160

```
160 Захват лямбды — []
160 Возвращает GetUserFocusedConnectionPointSource().ComponentSource != EComponentSource::None
```

<a id="sym-916897"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeConnectionPoint

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 164 · function

```
void UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeConnectionPoint(TSharedRef<IPropertyHandle> ModifierHandle,TSharedRef<IPropertyHandle> ConnectionPointHandle,IDetailPropertyRow & Row,TSharedRef<IPropertyHandle> ConnectionTargetSettingsStructHandle,TSharedRef<IPropertyUtilities> PropertyUtils) const
```

AST · строки 164–222

```
172 Вызывает CustomizeNameProperty(ConnectionPointHandle, Row, TAttribute<TArray<FName>>::CreateLambda([ModifierHandle, ConnectionTargetSettingsStructHandle, PropertyUtils, ContextFinder = ContextFinder]() -> TArray<FName> { FName ModifierName; if (ModifierHandle->GetValue(ModifierName) != FPropertyAccess::Success) { return {}; } UVCamComponent* DataSource = GetUserFocusedConnectionPointSource().Component.Get(); if (!DataSource) { return {}; } UVCamModifier* Modifier = DataSource->GetModifierByName(ModifierName); if (!Modifier) { return {}; } // If the property is within some special struct from which we can retrieve a FVCamConnection, narrow down the list of suggested connection points TArray<FName> Result; auto ProcessIfContextFound = [&Result, Modifier](const FVCamConnection& Connection) { Result = VCamCore::ConnectionUtils::FindCompatibleConnectionPoints(Connection, *Modifier); }; auto ProcessIfNoContext = [&Result, Modifier]() { Modifier->ConnectionPoints.GenerateKeyArray(Result); }; ContextFinder->FindAndProcessContext(ConnectionTargetSettingsStructHandle, PropertyUtils.Get(), ProcessIfContextFound,ProcessIfNoContext); return SortNamesAlphabeticallyAndPrependNone(Result); }), TAttribute<bool>::CreateLambda([ModifierHandle]() { if (GetUserFocusedConnectionPointSource().ComponentSource == EComponentSource::None) { return false; } FName ModifierName; if (ModifierHandle->GetValue(ModifierName) != FPropertyAccess::Success) { return false; } UVCamComponent* DataSource = GetUserFocusedConnectionPointSource().Component.Get(); return DataSource->GetModifierByName(ModifierName) != nullptr; }))
```

<a id="sym-916898"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeConnectionPoint::__anonbb7c87e10702

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 174 · function

```
TArray<FName> UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeConnectionPoint::__anonbb7c87e10702()
```

Лямбда AST · строки 174–205

```
173 Захват лямбды — [ModifierHandle, ConnectionTargetSettingsStructHandle, PropertyUtils, ContextFinder = ContextFinder]
175 Объявляет — FName ModifierName;
176 Если (ModifierHandle->GetValue(ModifierName) != FPropertyAccess::Success)
178   Возвращает {}
181 Объявляет — UVCamComponent* DataSource = GetUserFocusedConnectionPointSource().Component.Get();
182 Если (!DataSource)
184   Возвращает {}
187 Объявляет — UVCamModifier* Modifier = DataSource->GetModifierByName(ModifierName);
188 Если (!Modifier)
190   Возвращает {}
194 Объявляет — TArray<FName> Result;
195 Объявляет — auto ProcessIfContextFound = [&Result, Modifier](const FVCamConnection& Connection) { Result = VCamCore::ConnectionUtils::FindCompatibleConnectionPoints(Connection, *Modifier); };
199 Объявляет — auto ProcessIfNoContext = [&Result, Modifier]() { Modifier->ConnectionPoints.GenerateKeyArray(Result); };
203 Вызывает ContextFinder->FindAndProcessContext(ConnectionTargetSettingsStructHandle, PropertyUtils.Get(), ProcessIfContextFound,ProcessIfNoContext)
204 Возвращает SortNamesAlphabeticallyAndPrependNone(Result)
```

<a id="sym-916899"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeConnectionPoint::__anonbb7c87e10702::__anonbb7c87e10802

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 196 · function

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeConnectionPoint::__anonbb7c87e10702::__anonbb7c87e10802(const FVCamConnection& Connection)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [&Result, Modifier]
197 Записывает в Result значение VCamCore::ConnectionUtils::FindCompatibleConnectionPoints(Connection, *Modifier)
```

<a id="sym-916900"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeConnectionPoint::__anonbb7c87e10702::__anonbb7c87e10902

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 200 · function

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeConnectionPoint::__anonbb7c87e10702::__anonbb7c87e10902()
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [&Result, Modifier]
201 Вызывает Modifier->ConnectionPoints.GenerateKeyArray(Result)
```

<a id="sym-916901"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeConnectionPoint::__anonbb7c87e10a02

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 207 · function

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeConnectionPoint::__anonbb7c87e10a02()
```

Лямбда AST · строки 207–221

```
206 Захват лямбды — [ModifierHandle]
208 Если (GetUserFocusedConnectionPointSource().ComponentSource == EComponentSource::None)
210   Возвращает false
213 Объявляет — FName ModifierName;
214 Если (ModifierHandle->GetValue(ModifierName) != FPropertyAccess::Success)
216   Возвращает false
219 Объявляет — UVCamComponent* DataSource = GetUserFocusedConnectionPointSource().Component.Get();
220 Возвращает DataSource->GetModifierByName(ModifierName) != nullptr
```

<a id="sym-916902"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::GetUserFocusedConnectionPointSource

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 224 · function

```
FConnectionTargetSettingsTypeCustomization::FSelectedComponentInfo UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::GetUserFocusedConnectionPointSource()
```

AST · строки 224–261

```
228 Вызывает FEditorDelegates::LoadSelectedAssetsIfNeeded.Broadcast()
229 Объявляет — const UClass* const SelectedClass = GEditor->GetFirstSelectedClass(AActor::StaticClass());
230 Объявляет — AActor* BlueprintCDO = SelectedClass ? Cast<AActor>(SelectedClass->GetDefaultObject()) : nullptr;
233 Объявляет — UVCamComponent* VCamComponent = BlueprintCDO ? BlueprintCDO->FindComponentByClass<UVCamComponent>() : nullptr;
236 Если (IsValid(VCamComponent))
238   Возвращает { EComponentSource::ContentBrowser, VCamComponent }
243 Объявляет — USelection* Selection = GEditor->GetSelectedActors();
244 Если (Selection)
246   Цикл — for (int32 i = 0; i < Selection->Num(); ++i)
248     Объявляет — UObject* SelectedObject = Selection->GetSelectedObject(i);
249     Объявляет — AActor* SelectedActor = Cast<AActor>(SelectedObject);
250     Объявляет — UVCamComponent* VCamComponent = SelectedActor ? SelectedActor->FindComponentByClass<UVCamComponent>() : nullptr;
253     Если (IsValid(VCamComponent))
255       Возвращает { EComponentSource::LevelSelection, VCamComponent }
260 Возвращает {}
```

<a id="sym-916903"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 263 · function

```
void UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty(TSharedRef<IPropertyHandle> PropertyHandle,IDetailPropertyRow & Row,TAttribute<TArray<FName>> GetOptionsAttr,TAttribute<bool> HasDataSourceAttr) const
```

AST · строки 263–352

```
270 Операция — Row.CustomWidget() .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SHorizontalBox) // Warning icon if the entered value matches nothing from the list +SHorizontalBox::Slot() .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .DesiredSizeOverride(FVector2D{ 24.f, 24.f }) .Image(FAppStyle::Get().GetBrush("Icons.WarningWithColor")) .ToolTipText(FText::Format(LOCTEXT("InvalidValue", "Invalid value: the scope object does not contain this value for property {0}"), PropertyHandle->GetPropertyDisplayName())) .Visibility_Lambda([PropertyHandle, HasDataSourceAttr, GetOptionsAttr]() { FName Value; if (PropertyHandle->GetValue(Value) != FPropertyAccess::Success // None is a "valid" value which means that the connection point should be reset || Value.IsNone()) { return EVisibility::Collapsed; } return (HasDataSourceAttr.Get() && !GetOptionsAttr.Get().Contains(Value)) ? EVisibility::Visible : EVisibility::Collapsed; }) ] // Normal editing if no data source object is available +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Visibility_Lambda([HasDataSourceAttr = HasDataSourceAttr](){ return !HasDataSourceAttr.Get() ? EVisibility::Visible : EVisibility::Collapsed; }) [ PropertyHandle->CreatePropertyValueWidget() ] ] // Suggest data if data source object is available +SHorizontalBox::Slot() .AutoWidth() [ SNew(SBox) .Visibility_Lambda([HasDataSourceAttr = HasDataSourceAttr](){ return HasDataSourceAttr.Get() ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SComboButton) .HasDownArrow(true) .ComboButtonStyle(FAppStyle::Get(), "SimpleComboButton") .ForegroundColor(FSlateColor::UseStyle()) .ButtonContent() [ PropertyHandle->CreatePropertyValueWidget() ] .OnGetMenuContent_Lambda([PropertyHandle, GetOptionsAttr = GetOptionsAttr]() { FMenuBuilder MenuBuilder(true, nullptr); for (const FName& Name : GetOptionsAttr.Get()) { MenuBuilder.AddMenuEntry( FText::FromName(Name), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([PropertyHandle, Name]() { PropertyHandle->SetValue(Name); })), NAME_None, EUserInterfaceActionType::Button ); } return MenuBuilder.MakeWidget(); }) ] ] ]
```

<a id="sym-916904"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty::__anonbb7c87e10b02

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 289 · function

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty::__anonbb7c87e10b02()
```

Лямбда AST · строки 289–300

```
288 Захват лямбды — [PropertyHandle, HasDataSourceAttr, GetOptionsAttr]
290 Объявляет — FName Value;
291 Если (PropertyHandle->GetValue(Value) != FPropertyAccess::Success // None is a "valid" value which means that the connection point should be reset || Value.IsNone())
295   Возвращает EVisibility::Collapsed
297 Возвращает (HasDataSourceAttr.Get() && !GetOptionsAttr.Get().Contains(Value)) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-916905"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty::__anonbb7c87e10c02

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 308 · function

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty::__anonbb7c87e10c02()
```

Лямбда AST · строки 308–308

```
308 Захват лямбды — [HasDataSourceAttr = HasDataSourceAttr]
308 Возвращает !HasDataSourceAttr.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-916906"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty::__anonbb7c87e10d02

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 319 · function

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty::__anonbb7c87e10d02()
```

Лямбда AST · строки 319–319

```
319 Захват лямбды — [HasDataSourceAttr = HasDataSourceAttr]
319 Возвращает HasDataSourceAttr.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-916907"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty::__anonbb7c87e10e02

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 330 · function

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty::__anonbb7c87e10e02()
```

Лямбда AST · строки 330–348

```
329 Захват лямбды — [PropertyHandle, GetOptionsAttr = GetOptionsAttr]
331 Объявляет — FMenuBuilder MenuBuilder(true, nullptr);
332 Перебор — for (const FName& Name : GetOptionsAttr.Get())
334   Вызывает MenuBuilder.AddMenuEntry( FText::FromName(Name), FText::GetEmpty(), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([PropertyHandle, Name]() { PropertyHandle->SetValue(Name); })), NAME_None, EUserInterfaceActionType::Button )
347 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-916908"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty::__anonbb7c87e10e02::__anonbb7c87e10f02

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.cpp, строка 340 · function

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty::__anonbb7c87e10e02::__anonbb7c87e10f02()
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — [PropertyHandle, Name]
341 Вызывает PropertyHandle->SetValue(Name)
```

<a id="sym-916909"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.h, строка 27 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::MakeInstance(TSharedRef<ConnectionTargetContextFinding::IContextFinderForConnectionTargetSettings> ContextFinder)
```

[Разбор связанной реализации](symbols-0917.md#sym-916886)

<a id="sym-916910"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.h, строка 30 · prototype

```
void UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0917.md#sym-916888)

Комментарий исходника

```
~ Begin IPropertyTypeCustomization Interface
```

<a id="sym-916911"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.h, строка 31 · prototype

```
void UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0917.md#sym-916889)

<a id="sym-916912"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::FConnectionTargetSettingsTypeCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.h, строка 38 · prototype

```
UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::FConnectionTargetSettingsTypeCustomization(TSharedRef<ConnectionTargetContextFinding::IContextFinderForConnectionTargetSettings> ContextFinder)
```

[Разбор связанной реализации](symbols-0917.md#sym-916887)

<a id="sym-916913"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::AddScopeRow

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.h, строка 40 · prototype

```
void UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::AddScopeRow(IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0917.md#sym-916890)

<a id="sym-916914"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeModifier

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.h, строка 42 · prototype

```
void UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeModifier(TSharedRef<IPropertyHandle> ModifierHandle,IDetailPropertyRow & Row,TSharedRef<IPropertyHandle> ConnectionTargetSettingsStructHandle,TSharedRef<IPropertyUtilities> PropertyUtils) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916892)

<a id="sym-916915"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeConnectionPoint

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.h, строка 48 · prototype

```
void UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeConnectionPoint(TSharedRef<IPropertyHandle> ModifierHandle,TSharedRef<IPropertyHandle> ConnectionPointHandle,IDetailPropertyRow & Row,TSharedRef<IPropertyHandle> ConnectionTargetSettingsStructHandle,TSharedRef<IPropertyUtilities> PropertyUtils) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916897)

<a id="sym-916916"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::GetUserFocusedConnectionPointSource

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.h, строка 68 · prototype

```
FSelectedComponentInfo UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::GetUserFocusedConnectionPointSource()
```

[Разбор связанной реализации](symbols-0917.md#sym-916902)

Комментарий исходника

```
Gets component from 1. Blueprint class selected in content browser or 2. selected actor in world.
```

<a id="sym-916917"></a>

## UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ConnectionTargetSettingsTypeCustomization.h, строка 70 · prototype

```
void UE::VCamCoreEditor::FConnectionTargetSettingsTypeCustomization::CustomizeNameProperty(TSharedRef<IPropertyHandle> PropertyHandle,IDetailPropertyRow & Row,TAttribute<TArray<FName>> GetOptionsAttr,TAttribute<bool> HasDataSourceAttr) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916903)

<a id="sym-916918"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::IContextFinderForConnectionTargetSettings::FindAndProcessContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/IContextFinderForConnectionTargetSettings.h, строка 23 · prototype

```
void UE::VCamCoreEditor::ConnectionTargetContextFinding::IContextFinderForConnectionTargetSettings::FindAndProcessContext(const TSharedRef<IPropertyHandle> & ConnectionTargetSettingsStructHandle,IPropertyUtilities & PropertyUtils,TFunctionRef<void (const FVCamConnection & Connection)> ProcessWithContext,TFunctionRef<void ()> ProcessWithoutContext)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-916919"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::IContextFinderForConnectionTargetSettings::~IContextFinderForConnectionTargetSettings

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/IContextFinderForConnectionTargetSettings.h, строка 30 · prototype

```
UE::VCamCoreEditor::ConnectionTargetContextFinding::IContextFinderForConnectionTargetSettings::~IContextFinderForConnectionTargetSettings()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-916920"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FInsideVCamConnectionContextFinder::FindAndProcessContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/InsideVCamConnectionContextFinder.cpp, строка 13 · function

```
void UE::VCamCoreEditor::ConnectionTargetContextFinding::FInsideVCamConnectionContextFinder::FindAndProcessContext(const TSharedRef<IPropertyHandle> & ConnectionTargetSettingsStructHandle,IPropertyUtilities & PropertyUtils,TFunctionRef<void (const FVCamConnection & Connection)> ProcessWithContext,TFunctionRef<void ()> ProcessWithoutContext)
```

AST · строки 13–41

```
19 Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = ConnectionTargetSettingsStructHandle->GetParentHandle();
20 Объявляет — const FStructProperty* ParentStruct = CastField<FStructProperty>(ParentHandle->GetProperty());
21 Объявляет — const bool bIsValidHandle = ParentHandle && ParentStruct && ParentStruct->Struct == FVCamConnection::StaticStruct();
24 Объявляет — const TSharedPtr<IPropertyHandle> OptionalVCamConnectionParentStructHandle = bIsValidHandle ? ParentHandle : nullptr;
28 Объявляет — void* ValueData = nullptr;
29 Если (OptionalVCamConnectionParentStructHandle && OptionalVCamConnectionParentStructHandle->IsValidHandle() && OptionalVCamConnectionParentStructHandle->GetValueData(ValueData) == FPropertyAccess::Success && ValueData)
34   Объявляет — const FVCamConnection* ConnectionData = static_cast<FVCamConnection*>(ValueData);
35   Вызывает ProcessWithContext(*ConnectionData)
37 Иначе
39   Вызывает ProcessWithoutContext()
```

<a id="sym-916921"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FInsideVCamConnectionContextFinder::FindAndProcessContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/InsideVCamConnectionContextFinder.h, строка 15 · prototype

```
void UE::VCamCoreEditor::ConnectionTargetContextFinding::FInsideVCamConnectionContextFinder::FindAndProcessContext(const TSharedRef<IPropertyHandle> & ConnectionTargetSettingsStructHandle,IPropertyUtilities & PropertyUtils,TFunctionRef<void (const FVCamConnection & Connection)> ProcessWithContext,TFunctionRef<void ()> ProcessWithoutContext)
```

[Разбор связанной реализации](symbols-0917.md#sym-916920)

Комментарий исходника

```
~ Begin IContextFinderForConnectionTargetSettings Interface
```

<a id="sym-916922"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FListOfContextFinders::FindAndProcessContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ListOfContextFinders.cpp, строка 10 · function

```
void UE::VCamCoreEditor::ConnectionTargetContextFinding::FListOfContextFinders::FindAndProcessContext(const TSharedRef<IPropertyHandle> & ConnectionTargetSettingsStructHandle,IPropertyUtilities & PropertyUtils,TFunctionRef<void (const FVCamConnection & Connection)> ProcessWithContext,TFunctionRef<void ()> ProcessWithoutContext)
```

AST · строки 10–34

```
16 Объявляет — bool bFoundVCamConnection = false;
17 Объявляет — auto ProcessWithContextWrapper = [ProcessWithContext, &bFoundVCamConnection](const FVCamConnection& Connection) mutable { bFoundVCamConnection = true; ProcessWithContext(Connection); };
22 Объявляет — auto DoNothing = [](){};
24 Цикл — for (int32 i = 0; i < Implementations.Num() && !bFoundVCamConnection; ++i)
26   Объявляет — const TSharedRef<IContextFinderForConnectionTargetSettings>& Implementation = Implementations[i];
27   Вызывает Implementation->FindAndProcessContext(ConnectionTargetSettingsStructHandle, PropertyUtils, ProcessWithContextWrapper, DoNothing)
30 Если (!bFoundVCamConnection)
32   Вызывает ProcessWithoutContext()
```

<a id="sym-916923"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FListOfContextFinders::FindAndProcessContext::__anon32038a3f0102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ListOfContextFinders.cpp, строка 18 · function

```
UE::VCamCoreEditor::ConnectionTargetContextFinding::FListOfContextFinders::FindAndProcessContext::__anon32038a3f0102(const FVCamConnection& Connection)
```

Лямбда AST · строки 18–21

```
17 Захват лямбды — [ProcessWithContext, &bFoundVCamConnection]
19 Записывает в bFoundVCamConnection значение true
20 Вызывает ProcessWithContext(Connection)
```

<a id="sym-916924"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FListOfContextFinders::FindAndProcessContext::__anon32038a3f0202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ListOfContextFinders.cpp, строка 22 · function

```
UE::VCamCoreEditor::ConnectionTargetContextFinding::FListOfContextFinders::FindAndProcessContext::__anon32038a3f0202()
```

Лямбда AST · строки 22–22

```
22 Захват лямбды — []
22 Пустое тело функции.
```

<a id="sym-916925"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FListOfContextFinders::FListOfContextFinders

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ListOfContextFinders.h, строка 17 · function

```
UE::VCamCoreEditor::ConnectionTargetContextFinding::FListOfContextFinders::FListOfContextFinders(TArray<TSharedRef<IContextFinderForConnectionTargetSettings>> Implementations)
```

AST · строки 17–19

```
18 Инициализирует — : Implementations(MoveTemp(Implementations))
19 Пустое тело функции.
```

<a id="sym-916926"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FListOfContextFinders::FindAndProcessContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/ListOfContextFinders.h, строка 22 · prototype

```
void UE::VCamCoreEditor::ConnectionTargetContextFinding::FListOfContextFinders::FindAndProcessContext(const TSharedRef<IPropertyHandle> & ConnectionTargetSettingsStructHandle,IPropertyUtilities & PropertyUtils,TFunctionRef<void (const FVCamConnection & Connection)> ProcessWithContext,TFunctionRef<void ()> ProcessWithoutContext)
```

[Разбор связанной реализации](symbols-0917.md#sym-916922)

Комментарий исходника

```
~ Begin IContextFinderForConnectionTargetSettings Interface
```

<a id="sym-916927"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::InitPropertyHandles

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/StateSwitcherContextFinder.cpp, строка 26 · prototype

```
bool UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::InitPropertyHandles()
```

[Разбор связанной реализации](symbols-0917.md#sym-916932)

<a id="sym-916928"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::InitTargetSettingsMapping

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/StateSwitcherContextFinder.cpp, строка 30 · prototype

```
bool UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::InitTargetSettingsMapping()
```

[Разбор связанной реализации](symbols-0917.md#sym-916933)

<a id="sym-916929"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::FindReferencedVCamWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/StateSwitcherContextFinder.cpp, строка 33 · prototype

```
bool UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::FindReferencedVCamWidget()
```

[Разбор связанной реализации](symbols-0917.md#sym-916934)

<a id="sym-916930"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::FindOverrideConnectionNameThenLookupWidgetConnections

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/StateSwitcherContextFinder.cpp, строка 35 · prototype

```
bool UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::FindOverrideConnectionNameThenLookupWidgetConnections()
```

[Разбор связанной реализации](symbols-0917.md#sym-916935)

<a id="sym-916931"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherContextFinder::FindAndProcessContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/StateSwitcherContextFinder.cpp, строка 38 · function

```
void UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherContextFinder::FindAndProcessContext(const TSharedRef<IPropertyHandle> & ConnectionTargetSettingsStructHandle,IPropertyUtilities & PropertyUtils,TFunctionRef<void (const FVCamConnection & Connection)> ProcessWithContext,TFunctionRef<void ()> ProcessWithoutContext)
```

AST · строки 38–54

```
44 Объявляет — FStateSwitcherSearch Search{ ConnectionTargetSettingsStructHandle, PropertyUtils, ProcessWithContext };
45 Объявляет — const bool bSuccess = Search.InitPropertyHandles() && Search.InitTargetSettingsMapping() && Search.FindReferencedVCamWidget() && Search.FindOverrideConnectionNameThenLookupWidgetConnections();
50 Если (!bSuccess)
52   Вызывает ProcessWithoutContext()
```

<a id="sym-916932"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::InitPropertyHandles

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/StateSwitcherContextFinder.cpp, строка 56 · function

```
bool UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::InitPropertyHandles()
```

AST · строки 56–66

```
59 Записывает в ParentMap значение ConnectionTargetSettingsStructHandle->GetParentHandle()
60 Записывает в ParentStruct значение ParentMap ? ParentMap->GetParentHandle() : nullptr
61 Записывает в ChildWidget значение ParentStruct ? ParentStruct->GetChildHandle(GET_MEMBER_NAME_CHECKED(FWidgetConnectionConfig, Widget)) : nullptr
62 Объявляет — const bool bHandlesAreValid = ParentMap && ParentStruct && ChildWidget && ParentMap->IsValidHandle() && ParentStruct->IsValidHandle() && ChildWidget->IsValidHandle() && ensure(ParentMap->AsMap());
65 Возвращает bHandlesAreValid
```

<a id="sym-916933"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::InitTargetSettingsMapping

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/StateSwitcherContextFinder.cpp, строка 68 · function

```
bool UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::InitTargetSettingsMapping()
```

AST · строки 68–78

```
71 Объявляет — TArray<const void*> RawOwnerMapData;
72 Вызывает ParentMap->AccessRawData(RawOwnerMapData)
73 Вызывает check(!RawOwnerMapData.IsEmpty())
74 Записывает в ConnectionTargets значение static_cast<const TMap<FName, FVCamConnectionTargetSettings>*>(RawOwnerMapData[0])
76 Объявляет — const bool bAccessedMapEntryValue = ConnectionTargetSettingsStructHandle->GetValueData(TargetSettingsAddress) == FPropertyAccess::Success;
77 Возвращает bAccessedMapEntryValue
```

<a id="sym-916934"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::FindReferencedVCamWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/StateSwitcherContextFinder.cpp, строка 80 · function

```
bool UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::FindReferencedVCamWidget()
```

AST · строки 80–95

```
83 Объявляет — const TArray<TWeakObjectPtr<UObject>>& SelectedObjects = PropertyUtils.GetSelectedObjects();
84 Объявляет — UUserWidget* OwningWidget = SelectedObjects.Num() == 1 ? Cast<UUserWidget>(SelectedObjects[0].Get()) : nullptr;
85 Если (!OwningWidget)
87   Возвращает false
90 Объявляет — void* ChildWidgetData;
91 Объявляет — const bool bAccessedChildWidgetData = ChildWidget->GetValueData(ChildWidgetData) == FPropertyAccess::Success;
92 Объявляет — const FVCamChildWidgetReference* ConnectionData = static_cast<FVCamChildWidgetReference*>(ChildWidgetData);
93 Записывает в RemappedWidget значение bAccessedChildWidgetData ? ConnectionData->ResolveVCamWidget(*OwningWidget) : nullptr
94 Возвращает RemappedWidget != nullptr
```

<a id="sym-916935"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::FindOverrideConnectionNameThenLookupWidgetConnections

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/StateSwitcherContextFinder.cpp, строка 97 · function

```
bool UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherSearch::FindOverrideConnectionNameThenLookupWidgetConnections()
```

AST · строки 97–118

```
99 Перебор — for (const TPair<FName, FVCamConnectionTargetSettings>& MapEntry : *ConnectionTargets)
101   Объявляет — const bool bFoundMapEntry = &MapEntry.Value == TargetSettingsAddress;
102   Если (!bFoundMapEntry)
104     Переходит к следующей итерации — continue;
107   Объявляет — const FName& ConnectionPoint = MapEntry.Key;
108   Объявляет — const FVCamConnection* Connection = RemappedWidget->Connections.Find(ConnectionPoint);
109   Если (Connection)
111     Вызывает ProcessWithContext(*Connection)
112     Возвращает true
114   Возвращает false
117 Возвращает false
```

<a id="sym-916936"></a>

## UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherContextFinder::FindAndProcessContext

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/TargetSettings/StateSwitcherContextFinder.h, строка 15 · prototype

```
void UE::VCamCoreEditor::ConnectionTargetContextFinding::FStateSwitcherContextFinder::FindAndProcessContext(const TSharedRef<IPropertyHandle> & ConnectionTargetSettingsStructHandle,IPropertyUtilities & PropertyUtils,TFunctionRef<void (const FVCamConnection & Connection)> ProcessWithContext,TFunctionRef<void ()> ProcessWithoutContext)
```

[Разбор связанной реализации](symbols-0917.md#sym-916931)

Комментарий исходника

```
~ Begin IContextFinderForConnectionTargetSettings Interface
```

<a id="sym-916937"></a>

## UE::VCamCoreEditor::__anon7981a3cb0111::SetCategoryPriorities

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamBaseActorCustomization.cpp, строка 15 · function

```
void UE::VCamCoreEditor::__anon7981a3cb0111::SetCategoryPriorities(IDetailLayoutBuilder & DetailBuilder,UClass * Class,ECategoryPriority::Type Priority)
```

AST · строки 15–30

```
17 Объявляет — TSet<FName> CategoryNames;
18 Цикл — for (TFieldIterator<FField> FieldIt(Class); FieldIt; ++FieldIt)
20   Если (FieldIt->HasMetaData(TEXT("Category")))
22     Вызывает CategoryNames.Add(*FieldIt->GetMetaData(TEXT("Category")))
26 Вызывает Algo::ForEach(CategoryNames, [&DetailBuilder, Priority](FName Category) { DetailBuilder.EditCategory(Category, FText::GetEmpty(), Priority); })
```

<a id="sym-916938"></a>

## UE::VCamCoreEditor::__anon7981a3cb0111::SetCategoryPriorities::__anon7981a3cb0202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamBaseActorCustomization.cpp, строка 27 · function

```
UE::VCamCoreEditor::__anon7981a3cb0111::SetCategoryPriorities::__anon7981a3cb0202(FName Category)
```

Лямбда AST · строки 27–29

```
26 Захват лямбды — [&DetailBuilder, Priority]
28 Вызывает DetailBuilder.EditCategory(Category, FText::GetEmpty(), Priority)
```

<a id="sym-916939"></a>

## UE::VCamCoreEditor::FVCamBaseActorCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamBaseActorCustomization.cpp, строка 33 · function

```
TSharedRef<IDetailCustomization> UE::VCamCoreEditor::FVCamBaseActorCustomization::MakeInstance()
```

AST · строки 33–36

```
35 Возвращает MakeShared<FVCamBaseActorCustomization>()
```

<a id="sym-916940"></a>

## UE::VCamCoreEditor::FVCamBaseActorCustomization::CustomizeDetails

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamBaseActorCustomization.cpp, строка 38 · function

```
void UE::VCamCoreEditor::FVCamBaseActorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 38–81

```
40 Вызывает DetailBuilder.SortCategories([](const TMap<FName, IDetailCategoryBuilder*>& CategoryMap) { for (const TPair<FName, IDetailCategoryBuilder*>& Pair : CategoryMap) { int32 SortOrder = Pair.Value->GetSortOrder(); const FName CategoryName = Pair.Key; if (CategoryName == "TransformCommon") { SortOrder = 0; } else if(CategoryName == "VirtualCamera") { SortOrder = 1; } else if(CategoryName == "Current Camera Settings") { SortOrder = 2; } else if(CategoryName == "CameraOptions") { SortOrder = 3; } else { const int32 ValueSortOrder = Pair.Value->GetSortOrder(); if (ValueSortOrder >= SortOrder && ValueSortOrder < SortOrder + 10) { SortOrder += 10; } else { continue; } } Pair.Value->SetSortOrder(SortOrder); } return; })
```

<a id="sym-916941"></a>

## UE::VCamCoreEditor::FVCamBaseActorCustomization::CustomizeDetails::__anon7981a3cb0302

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamBaseActorCustomization.cpp, строка 41 · function

```
UE::VCamCoreEditor::FVCamBaseActorCustomization::CustomizeDetails::__anon7981a3cb0302(const TMap<FName, IDetailCategoryBuilder*>& CategoryMap)
```

Лямбда AST · строки 41–80

```
40 Захват лямбды — []
42 Перебор — for (const TPair<FName, IDetailCategoryBuilder*>& Pair : CategoryMap)
44   Объявляет — int32 SortOrder = Pair.Value->GetSortOrder();
45   Объявляет — const FName CategoryName = Pair.Key;
47   Если (CategoryName == "TransformCommon")
49     Записывает в SortOrder значение 0
51   Иначе
51     Если (CategoryName == "VirtualCamera")
53       Записывает в SortOrder значение 1
55     Иначе
55       Если (CategoryName == "Current Camera Settings")
57         Записывает в SortOrder значение 2
59       Иначе
59         Если (CategoryName == "CameraOptions")
61           Записывает в SortOrder значение 3
63         Иначе
65           Объявляет — const int32 ValueSortOrder = Pair.Value->GetSortOrder();
66           Если (ValueSortOrder >= SortOrder && ValueSortOrder < SortOrder + 10)
68             Обновляет SortOrder операцией += с 10
70           Иначе
72             Переходит к следующей итерации — continue;
76   Вызывает Pair.Value->SetSortOrder(SortOrder)
79 Завершает вызов без значения
```

<a id="sym-916942"></a>

## UE::VCamCoreEditor::FVCamBaseActorCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamBaseActorCustomization.h, строка 14 · prototype

```
TSharedRef<IDetailCustomization> UE::VCamCoreEditor::FVCamBaseActorCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0917.md#sym-916939)

<a id="sym-916943"></a>

## UE::VCamCoreEditor::FVCamBaseActorCustomization::CustomizeDetails

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamBaseActorCustomization.h, строка 17 · prototype

```
void UE::VCamCoreEditor::FVCamBaseActorCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0917.md#sym-916940)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-916944"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::FVCamInputProfileCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.cpp, строка 16 · function

```
UE::VCamCoreEditor::FVCamInputProfileCustomization::FVCamInputProfileCustomization()
```

Передаёт управление BuildProfileComboList без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 16–19

```
18 Вызывает BuildProfileComboList()
```

<a id="sym-916945"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.cpp, строка 21 · function

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FVCamInputProfileCustomization::MakeInstance()
```

AST · строки 21–24

```
23 Возвращает MakeShared<FVCamInputProfileCustomization>()
```

<a id="sym-916946"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::CustomizeHeader

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.cpp, строка 26 · function

```
void UE::VCamCoreEditor::FVCamInputProfileCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 26–60

```
28 Операция — HeaderRow. NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
36 Объявляет — const bool bInSettingsClass = PropertyHandle->GetOuterBaseClass() == UVCamInputSettings::StaticClass();
38 Если (!bInSettingsClass)
40   Операция — HeaderRow. ValueContent() .MaxDesiredWidth(0.f) [ SAssignNew(ProfileComboBox, SComboBox< TSharedPtr<FString> >) .OptionsSource(&ProfileComboList) .OnGenerateWidget(this, &FVCamInputProfileCustomization::MakeProfileComboWidget) .OnSelectionChanged(this, &FVCamInputProfileCustomization::OnProfileChanged) .OnComboBoxOpening(this, &FVCamInputProfileCustomization::BuildProfileComboList) .IsEnabled(this, &FVCamInputProfileCustomization::IsProfileEnabled) .ContentPadding(2) .Content() [ SNew(STextBlock) .Text(this, &FVCamInputProfileCustomization::GetProfileComboBoxContent) .Font(IDetailLayoutBuilder::GetDetailFont()) .ToolTipText(this, &FVCamInputProfileCustomization::GetProfileComboBoxContent) ] ]
```

<a id="sym-916947"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::CustomizeChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.cpp, строка 62 · function

```
void UE::VCamCoreEditor::FVCamInputProfileCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

AST · строки 62–80

```
64 Записывает в CachedStructPropertyHandle значение StructPropertyHandle
67 Объявляет — uint32 NumChildren;
68 Вызывает StructPropertyHandle->GetNumChildren( NumChildren )
69 Объявляет — const FName MappableKeyOverridesPropertyName = GET_MEMBER_NAME_CHECKED(FVCamInputProfile, MappableKeyOverrides);
70 Цикл — for(uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
72   Объявляет — TSharedPtr<IPropertyHandle> ChildProperty = StructPropertyHandle->GetChildHandle(ChildIndex);
73   Вызывает ChildBuilder.AddProperty(ChildProperty.ToSharedRef())
75   Если (ChildProperty->GetProperty() && ChildProperty->GetProperty()->GetFName() == MappableKeyOverridesPropertyName)
77     Записывает в MappableKeyOverridesHandle значение ChildProperty
```

<a id="sym-916948"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::BuildProfileComboList

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.cpp, строка 82 · function

```
void UE::VCamCoreEditor::FVCamInputProfileCustomization::BuildProfileComboList()
```

AST · строки 82–101

```
84 Объявляет — const UVCamInputSettings* VCamInputSettings = GetDefault<UVCamInputSettings>();
86 Если (!VCamInputSettings)
88   Завершает вызов без значения
91 Объявляет — const TArray<FName>& Presets = VCamInputSettings->GetInputProfileNames();
93 Вызывает ProfileComboList.Empty(Presets.Num() + 1)
94 Вызывает ProfileComboList.Add(MakeShared<FString>(TEXT("Custom...")))
97 Перебор — for (const FName& Preset : Presets)
99   Вызывает ProfileComboList.Add(MakeShared<FString>(Preset.ToString()))
```

<a id="sym-916949"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::IsProfileEnabled

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.cpp, строка 103 · function

```
bool UE::VCamCoreEditor::FVCamInputProfileCustomization::IsProfileEnabled() const
```

AST · строки 103–110

```
105 Если (MappableKeyOverridesHandle.IsValid())
107   Возвращает MappableKeyOverridesHandle->IsEditable() && FSlateApplication::Get().GetNormalExecutionAttribute().Get()
109 Возвращает false
```

<a id="sym-916950"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::OnProfileChanged

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.cpp, строка 112 · function

```
void UE::VCamCoreEditor::FVCamInputProfileCustomization::OnProfileChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

AST · строки 112–157

```
114 Объявляет — const UVCamInputSettings* VCamInputSettings = GetDefault<UVCamInputSettings>();
116 Если (!VCamInputSettings)
118   Завершает вызов без значения
122 Если (SelectInfo != ESelectInfo::Direct && CachedStructPropertyHandle.IsValid() && MappableKeyOverridesHandle.IsValid())
124   Объявляет — const FString NewPresetName = *NewSelection.Get();
126   Если (const FVCamInputProfile* InputProfile = VCamInputSettings->InputProfiles.Find(FName(NewPresetName)))
128     Объявляет — const FScopedTransaction Transaction(LOCTEXT("ChangeVCamInputProfile", "Change VCam Input Profile"));
130     Объявляет — FStructProperty* StructProperty = CastFieldChecked<FStructProperty>(CachedStructPropertyHandle->GetProperty());
131     Объявляет — FMapProperty* MapProperty = CastFieldChecked<FMapProperty>(MappableKeyOverridesHandle->GetProperty());
133     Объявляет — TArray<UObject*> OuterObjects;
134     Вызывает MappableKeyOverridesHandle->GetOuterObjects(OuterObjects)
136     Вызывает CachedStructPropertyHandle->NotifyPreChange()
138     Перебор — for (UObject* OuterObject : OuterObjects)
140       Объявляет — void* StructValuePtr = StructProperty->ContainerPtrToValuePtr<void*>(OuterObject);
141       Объявляет — void* MapValuePtr = MapProperty->ContainerPtrToValuePtr<void*>(StructValuePtr);
143       Объявляет — FScriptMapHelper MapHelper(MapProperty, MapValuePtr);
145       Вызывает MapHelper.EmptyValues()
147       Перебор — for (const TPair<FName, FKey>& MappingPair : InputProfile->MappableKeyOverrides)
149         Вызывает MapHelper.AddPair(&MappingPair.Key, &MappingPair.Value)
153     Вызывает CachedStructPropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
154     Вызывает CachedStructPropertyHandle->NotifyFinishedChangingProperties()
```

<a id="sym-916951"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::MakeProfileComboWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.cpp, строка 159 · function

```
TSharedRef<SWidget> UE::VCamCoreEditor::FVCamInputProfileCustomization::MakeProfileComboWidget(TSharedPtr<FString> InItem)
```

AST · строки 159–164

```
161 Возвращает SNew(STextBlock) .Text(FText::FromString(*InItem)) .Font(IDetailLayoutBuilder::GetDetailFont())
```

<a id="sym-916952"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::GetProfileComboBoxContent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.cpp, строка 166 · function

```
FText UE::VCamCoreEditor::FVCamInputProfileCustomization::GetProfileComboBoxContent() const
```

AST · строки 166–177

```
169 Объявляет — void* StructValueData;
170 Если (CachedStructPropertyHandle->GetValueData(StructValueData) == FPropertyAccess::Result::MultipleValues)
173   Возвращает LOCTEXT("MultipleValues", "Multiple Values")
175 Объявляет — const TSharedPtr<FString> ProfileString = GetProfileString(StructValueData);
176 Возвращает ProfileString.IsValid() ? FText::AsCultureInvariant(*ProfileString) : LOCTEXT("NoProfileFound", "Error")
```

<a id="sym-916953"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::GetProfileString

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.cpp, строка 179 · function

```
TSharedPtr<FString> UE::VCamCoreEditor::FVCamInputProfileCustomization::GetProfileString(void * StructValueData) const
```

AST · строки 179–206

```
181 Объявляет — FVCamInputProfile* InputProfilePtr = static_cast<FVCamInputProfile*>(StructValueData);
182 Объявляет — const UVCamInputSettings* VCamInputSettings = GetDefault<UVCamInputSettings>();
184 Если (InputProfilePtr && VCamInputSettings)
186   Перебор — for (const TPair<FName, FVCamInputProfile>& InputProfilePair : VCamInputSettings->InputProfiles)
188     Объявляет — const FName& InputProfileName = InputProfilePair.Key;
189     Объявляет — const FVCamInputProfile& InputProfileValue = InputProfilePair.Value;
190     Если (InputProfileValue == *InputProfilePtr)
192       Объявляет — const TSharedPtr<FString>* FoundString = ProfileComboList.FindByPredicate([InputProfileString = InputProfileName.ToString()](const TSharedPtr<FString> ListEntry) { return ListEntry.IsValid() ? *ListEntry == InputProfileString : false; });
197       Если (FoundString)
199         Возвращает *FoundString
201       Выходит из ближайшего цикла или switch — break;
205 Возвращает ProfileComboList[0]
```

<a id="sym-916954"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::GetProfileString::__anonc2b118180102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.cpp, строка 193 · function

```
UE::VCamCoreEditor::FVCamInputProfileCustomization::GetProfileString::__anonc2b118180102(const TSharedPtr<FString> ListEntry)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [InputProfileString = InputProfileName.ToString()]
194 Возвращает ListEntry.IsValid() ? *ListEntry == InputProfileString : false
```

<a id="sym-916955"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::FVCamInputProfileCustomization

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.h, строка 22 · prototype

```
UE::VCamCoreEditor::FVCamInputProfileCustomization::FVCamInputProfileCustomization()
```

[Разбор связанной реализации](symbols-0917.md#sym-916944)

<a id="sym-916956"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.h, строка 24 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FVCamInputProfileCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0917.md#sym-916945)

<a id="sym-916957"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::CustomizeHeader

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.h, строка 27 · prototype

```
void UE::VCamCoreEditor::FVCamInputProfileCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0917.md#sym-916946)

Комментарий исходника

```
IPropertyTypeCustomization instance
```

<a id="sym-916958"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::CustomizeChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.h, строка 28 · prototype

```
void UE::VCamCoreEditor::FVCamInputProfileCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> StructPropertyHandle,class IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0917.md#sym-916947)

<a id="sym-916959"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::BuildProfileComboList

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.h, строка 37 · prototype

```
void UE::VCamCoreEditor::FVCamInputProfileCustomization::BuildProfileComboList()
```

[Разбор связанной реализации](symbols-0917.md#sym-916948)

<a id="sym-916960"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::IsProfileEnabled

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.h, строка 39 · prototype

```
bool UE::VCamCoreEditor::FVCamInputProfileCustomization::IsProfileEnabled() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916949)

<a id="sym-916961"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::OnProfileChanged

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.h, строка 40 · prototype

```
void UE::VCamCoreEditor::FVCamInputProfileCustomization::OnProfileChanged(TSharedPtr<FString> NewSelection,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0917.md#sym-916950)

<a id="sym-916962"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::MakeProfileComboWidget

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.h, строка 41 · prototype

```
TSharedRef<SWidget> UE::VCamCoreEditor::FVCamInputProfileCustomization::MakeProfileComboWidget(TSharedPtr<FString> InItem)
```

[Разбор связанной реализации](symbols-0917.md#sym-916951)

<a id="sym-916963"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::GetProfileComboBoxContent

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.h, строка 43 · prototype

```
FText UE::VCamCoreEditor::FVCamInputProfileCustomization::GetProfileComboBoxContent() const
```

[Разбор связанной реализации](symbols-0917.md#sym-916952)

<a id="sym-916964"></a>

## UE::VCamCoreEditor::FVCamInputProfileCustomization::GetProfileString

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamInputProfileCustomization.h, строка 44 · prototype

```
TSharedPtr<FString> UE::VCamCoreEditor::FVCamInputProfileCustomization::GetProfileString(void * StructValueData) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916953)

<a id="sym-916965"></a>

## UE::VCamCoreEditor::GetViewportDisplayNameByIndex

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamViewportLockerTypeCustomization.cpp, строка 14 · function

```
FText UE::VCamCoreEditor::GetViewportDisplayNameByIndex(int32 ViewportIndex)
```

AST · строки 14–27

```
16 Выбор ветви — switch (ViewportIndex)
18   Ветка 0
18     Возвращает LOCTEXT("Viewport1", "Viewport 1")
19   Ветка 1
19     Возвращает LOCTEXT("Viewport2", "Viewport 2")
20   Ветка 2
20     Возвращает LOCTEXT("Viewport3", "Viewport 3")
21   Ветка 3
21     Возвращает LOCTEXT("Viewport4", "Viewport 4")
23   Ветка default
24     Вызывает checkNoEntry()
25     Возвращает FText::GetEmpty()
```

<a id="sym-916966"></a>

## UE::VCamCoreEditor::FVCamViewportLockerTypeCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamViewportLockerTypeCustomization.cpp, строка 29 · function

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FVCamViewportLockerTypeCustomization::MakeInstance()
```

AST · строки 29–32

```
31 Возвращает MakeShared<FVCamViewportLockerTypeCustomization>()
```

<a id="sym-916967"></a>

## UE::VCamCoreEditor::FVCamViewportLockerTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamViewportLockerTypeCustomization.cpp, строка 34 · function

```
void UE::VCamCoreEditor::FVCamViewportLockerTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 34–45

```
36 Операция — HeaderRow. NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-916968"></a>

## UE::VCamCoreEditor::FVCamViewportLockerTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamViewportLockerTypeCustomization.cpp, строка 47 · function

```
void UE::VCamCoreEditor::FVCamViewportLockerTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 47–75

```
49 Объявляет — const FName LocksProperty = GET_MEMBER_NAME_CHECKED(FVCamViewportLocker, Locks);
50 Объявляет — const TSharedPtr<IPropertyHandle> LocksMap = PropertyHandle->GetChildHandle(LocksProperty);
52 Объявляет — uint32 NumElements = 0;
53 Если (LocksMap->AsMap()->GetNumElements(NumElements) != FPropertyAccess::Success)
55   Завершает вызов без значения
58 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumElements; ++ChildIndex)
60   Объявляет — const TSharedPtr<IPropertyHandle> ViewportLockStateProperty = LocksMap->GetChildHandle(ChildIndex);
61   Объявляет — const TSharedPtr<IPropertyHandle> LockViewportToCameraProperty = ViewportLockStateProperty->GetChildHandle(GET_MEMBER_NAME_CHECKED(FVCamViewportLockState, bLockViewportToCamera));
62   Операция — ChildBuilder.AddProperty(LockViewportToCameraProperty.ToSharedRef()) .CustomWidget() .NameContent() [ SNew(STextBlock) .Text(GetViewportDisplayNameByIndex(ChildIndex)) .Font(CustomizationUtils.GetRegularFont()) ] .ValueContent() [ LockViewportToCameraProperty->CreatePropertyValueWidget() ]
```

<a id="sym-916969"></a>

## UE::VCamCoreEditor::FVCamViewportLockerTypeCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamViewportLockerTypeCustomization.h, строка 18 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FVCamViewportLockerTypeCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0917.md#sym-916966)

<a id="sym-916970"></a>

## UE::VCamCoreEditor::FVCamViewportLockerTypeCustomization::CustomizeHeader

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamViewportLockerTypeCustomization.h, строка 21 · prototype

```
void UE::VCamCoreEditor::FVCamViewportLockerTypeCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0917.md#sym-916967)

Комментарий исходника

```
~ Begin IStructCustomization Interface
```

<a id="sym-916971"></a>

## UE::VCamCoreEditor::FVCamViewportLockerTypeCustomization::CustomizeChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/VCamViewportLockerTypeCustomization.h, строка 22 · prototype

```
void UE::VCamCoreEditor::FVCamViewportLockerTypeCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0917.md#sym-916968)

<a id="sym-916972"></a>

## UE::VCamCoreEditor::GetWidgetFromEditedObject

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.cpp, строка 21 · function

```
TWeakObjectPtr<UUserWidget> UE::VCamCoreEditor::GetWidgetFromEditedObject(UObject * EditedObject)
```

AST · строки 21–47

```
23 Если (!EditedObject)
25   Возвращает nullptr
28 Если (UUserWidget* Result = Cast<UUserWidget>(EditedObject))
30   Возвращает Result
34 Если (UUserWidget* OuterAsWidget = EditedObject->GetTypedOuter<UUserWidget>())
36   Возвращает OuterAsWidget
40 Если (UUserWidgetBlueprint* OuterAsBlueprint = EditedObject->GetTypedOuter<UUserWidgetBlueprint>())
42   Объявляет — UObject* BlueprintDefaultObject = OuterAsBlueprint->GeneratedClass->GetDefaultObject();
43   Возвращает Cast<UUserWidget>(BlueprintDefaultObject)
46 Возвращает nullptr
```

<a id="sym-916973"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.cpp, строка 49 · function

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FChildWidgetReferenceCustomization::MakeInstance()
```

AST · строки 49–52

```
51 Возвращает MakeShared<FChildWidgetReferenceCustomization>()
```

<a id="sym-916974"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::CustomizeHeader

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.cpp, строка 54 · function

```
void UE::VCamCoreEditor::FChildWidgetReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 54–116

```
56 Объявляет — const TArray<TWeakObjectPtr<UObject>>& EditedObjects = CustomizationUtils.GetPropertyUtilities()->GetSelectedObjects();
57 Объявляет — const TWeakObjectPtr<UObject> EditedObject = EditedObjects.Num() == 1 ? EditedObjects[0] : nullptr;
58 Объявляет — TWeakObjectPtr<UUserWidget> EditedWidget = GetWidgetFromEditedObject(EditedObject.Get());
61 Если (EditedWidget.IsValid() && !EditedWidget->HasAnyFlags(RF_ClassDefaultObject))
63   Объявляет — UObject* DefaultObject = EditedWidget->GetClass()->GetDefaultObject();
64   Записывает в EditedWidget значение Cast<UUserWidget>(DefaultObject)
67 Объявляет — const TSharedPtr<IPropertyHandle> TemplateProperty = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FChildWidgetReference, Template));
68 Если (!EditedWidget.IsValid() || !ensure(TemplateProperty))
70   Объявляет — const FText Text = LOCTEXT("NotEditable", "No editable in this context");
71   Операция — HeaderRow. NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(STextBlock) .Text(Text) .ToolTipText(Text) .Font(CustomizationUtils.GetRegularFont()) ]
83   Завершает вызов без значения
86 Операция — HeaderRow. NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SStringSelectionComboBox) .ToolTipText(LOCTEXT("PropertySelection.Tooltip", "Select a child widget from this Blueprint.\n\nThis can either be:\n\t- an auto-generated variable (see \"Is Variable\" check box in Designer)\n\t- a regular object property of type VCamWidget (you must make sure the property points to something valid before you change states)")) .SelectedItem_Lambda([TemplateProperty]() { UObject* Object = nullptr; TemplateProperty->GetValue(Object); return Object ? Object->GetName() : TEXT("None"); }) // Property list is only build once: when the Blueprint is recompiled, // the details view SHOULD refresh automatically and thus all of this is reconstructed. .ItemList(this, &FChildWidgetReferenceCustomization::GetPropertyItemList, EditedWidget) .OnItemSelected_Lambda([this, TemplateProperty, EditedWidget](const FString& SelectedItem) { const TArray<UWidget*> Widgets = GetSelectableChildWidgets(EditedWidget); const FName WidgetName = *SelectedItem; UWidget* const* FoundWidget = Widgets.FindByPredicate([&WidgetName](UWidget* Widget){ return Widget->GetFName() == WidgetName; }); // Setting null value is allowed (and even required) const FPropertyAccess::Result AccessResult = TemplateProperty->SetValue(FoundWidget ? *FoundWidget : nullptr); ensure(AccessResult == FPropertyAccess::Success); }) .Font(CustomizationUtils.GetRegularFont()) ]
```

<a id="sym-916975"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::CustomizeHeader::__anon86560b490102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.cpp, строка 96 · function

```
UE::VCamCoreEditor::FChildWidgetReferenceCustomization::CustomizeHeader::__anon86560b490102()
```

Лямбда AST · строки 96–100

```
95 Захват лямбды — [TemplateProperty]
97 Объявляет — UObject* Object = nullptr;
98 Вызывает TemplateProperty->GetValue(Object)
99 Возвращает Object ? Object->GetName() : TEXT("None")
```

<a id="sym-916976"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::CustomizeHeader::__anon86560b490202

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.cpp, строка 105 · function

```
UE::VCamCoreEditor::FChildWidgetReferenceCustomization::CustomizeHeader::__anon86560b490202(const FString& SelectedItem)
```

Лямбда AST · строки 105–113

```
104 Захват лямбды — [this, TemplateProperty, EditedWidget]
106 Объявляет — const TArray<UWidget*> Widgets = GetSelectableChildWidgets(EditedWidget);
107 Объявляет — const FName WidgetName = *SelectedItem;
108 Объявляет — UWidget* const* FoundWidget = Widgets.FindByPredicate([&WidgetName](UWidget* Widget){ return Widget->GetFName() == WidgetName; });
111 Объявляет — const FPropertyAccess::Result AccessResult = TemplateProperty->SetValue(FoundWidget ? *FoundWidget : nullptr);
112 Вызывает ensure(AccessResult == FPropertyAccess::Success)
```

<a id="sym-916977"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::CustomizeHeader::__anon86560b490202::__anon86560b490302

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.cpp, строка 108 · function

```
UE::VCamCoreEditor::FChildWidgetReferenceCustomization::CustomizeHeader::__anon86560b490202::__anon86560b490302(UWidget* Widget)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [&WidgetName]
108 Возвращает Widget->GetFName() == WidgetName
```

<a id="sym-916978"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::GetSelectableChildWidgets

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.cpp, строка 118 · function

```
TArray<UWidget * > UE::VCamCoreEditor::FChildWidgetReferenceCustomization::GetSelectableChildWidgets(TWeakObjectPtr<UUserWidget> Widget) const
```

AST · строки 118–142

```
120 Если (!Widget.IsValid())
122   Возвращает {}
125 Объявляет — const UWidgetTree* WidgetTree = Widget->WidgetTree ? Widget->WidgetTree.Get() : VCamCore::GetWidgetTreeThroughBlueprintAsset(*Widget);
128 Если (!WidgetTree)
130   Возвращает {}
133 Объявляет — TArray<UWidget*> Widgets;
134 Вызывает WidgetTree->ForEachWidget([&Widgets](UWidget* Widget) { if (UWidget* UserWidget = Cast<UWidget>(Widget)) { Widgets.Add(UserWidget); } })
141 Возвращает Widgets
```

<a id="sym-916979"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::GetSelectableChildWidgets::__anon86560b490402

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.cpp, строка 135 · function

```
UE::VCamCoreEditor::FChildWidgetReferenceCustomization::GetSelectableChildWidgets::__anon86560b490402(UWidget* Widget)
```

Лямбда AST · строки 135–140

```
134 Захват лямбды — [&Widgets]
136 Если (UWidget* UserWidget = Cast<UWidget>(Widget))
138   Вызывает Widgets.Add(UserWidget)
```

<a id="sym-916980"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::GetPropertyItemList

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.cpp, строка 144 · function

```
TArray<FString> UE::VCamCoreEditor::FChildWidgetReferenceCustomization::GetPropertyItemList(TWeakObjectPtr<UUserWidget> Widget) const
```

AST · строки 144–157

```
146 Объявляет — TArray<FString> WidgetNamesAsStrings;
147 Вызывает Algo::Transform(GetSelectableChildWidgets(Widget), WidgetNamesAsStrings, [](UWidget* Widget){ return Widget->GetName(); })
148 Если (WidgetNamesAsStrings.Num() == 0)
150   Вызывает WidgetNamesAsStrings.Add(TEXT("None"))
152 Иначе
154   Вызывает WidgetNamesAsStrings.Insert(TEXT("None"), 0)
156 Возвращает WidgetNamesAsStrings
```

<a id="sym-916981"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::GetPropertyItemList::__anon86560b490502

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.cpp, строка 147 · function

```
UE::VCamCoreEditor::FChildWidgetReferenceCustomization::GetPropertyItemList::__anon86560b490502(UWidget* Widget)
```

Лямбда AST · строки 147–147

```
147 Захват лямбды — []
147 Возвращает Widget->GetName()
```

<a id="sym-916982"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.h, строка 16 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FChildWidgetReferenceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0917.md#sym-916973)

<a id="sym-916983"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::CustomizeHeader

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.h, строка 19 · prototype

```
void UE::VCamCoreEditor::FChildWidgetReferenceCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0917.md#sym-916974)

Комментарий исходника

```
~ Begin IDetailCustomization Interface
```

<a id="sym-916984"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::CustomizeChildren

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.h, строка 20 · function

```
void UE::VCamCoreEditor::FChildWidgetReferenceCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-916985"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::GetSelectableChildWidgets

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.h, строка 25 · prototype

```
TArray<UWidget * > UE::VCamCoreEditor::FChildWidgetReferenceCustomization::GetSelectableChildWidgets(TWeakObjectPtr<UUserWidget> Widget) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916978)

<a id="sym-916986"></a>

## UE::VCamCoreEditor::FChildWidgetReferenceCustomization::GetPropertyItemList

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/ChildWidgetReferenceCustomization.h, строка 29 · prototype

```
TArray<FString> UE::VCamCoreEditor::FChildWidgetReferenceCustomization::GetPropertyItemList(TWeakObjectPtr<UUserWidget> Widget) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916980)

<a id="sym-916987"></a>

## UE::VCamCoreEditor::FVCamChildWidgetReferenceCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/VCamChildWidgetReferenceCustomization.cpp, строка 11 · function

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FVCamChildWidgetReferenceCustomization::MakeInstance()
```

AST · строки 11–14

```
13 Возвращает MakeShared<FVCamChildWidgetReferenceCustomization>()
```

<a id="sym-916988"></a>

## UE::VCamCoreEditor::FVCamChildWidgetReferenceCustomization::GetSelectableChildWidgets

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/VCamChildWidgetReferenceCustomization.cpp, строка 16 · function

```
TArray<UWidget * > UE::VCamCoreEditor::FVCamChildWidgetReferenceCustomization::GetSelectableChildWidgets(TWeakObjectPtr<UUserWidget> Widget) const
```

AST · строки 16–21

```
18 Объявляет — TArray<UWidget*> Widgets = FChildWidgetReferenceCustomization::GetSelectableChildWidgets(Widget);
19 Вызывает Widgets.SetNum(Algo::RemoveIf(Widgets, [](UWidget* Widget){ return Cast<UVCamWidget>(Widget) == nullptr; }))
20 Возвращает Widgets
```

<a id="sym-916989"></a>

## UE::VCamCoreEditor::FVCamChildWidgetReferenceCustomization::GetSelectableChildWidgets::__anon7f8fca300102

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/VCamChildWidgetReferenceCustomization.cpp, строка 19 · function

```
UE::VCamCoreEditor::FVCamChildWidgetReferenceCustomization::GetSelectableChildWidgets::__anon7f8fca300102(UWidget* Widget)
```

Лямбда AST · строки 19–19

```
19 Захват лямбды — []
19 Возвращает Cast<UVCamWidget>(Widget) == nullptr
```

<a id="sym-916990"></a>

## UE::VCamCoreEditor::FVCamChildWidgetReferenceCustomization::MakeInstance

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/VCamChildWidgetReferenceCustomization.h, строка 15 · prototype

```
TSharedRef<IPropertyTypeCustomization> UE::VCamCoreEditor::FVCamChildWidgetReferenceCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0917.md#sym-916987)

<a id="sym-916991"></a>

## UE::VCamCoreEditor::FVCamChildWidgetReferenceCustomization::GetSelectableChildWidgets

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Customizations/WidgetReference/VCamChildWidgetReferenceCustomization.h, строка 20 · prototype

```
TArray<UWidget * > UE::VCamCoreEditor::FVCamChildWidgetReferenceCustomization::GetSelectableChildWidgets(TWeakObjectPtr<UUserWidget> Widget) const
```

[Разбор связанной реализации](symbols-0917.md#sym-916988)

Комментарий исходника

```
~ Begin FWidgetReferenceForBlueprintCustomization Interface
```

<a id="sym-916992"></a>

## UEditorOnlyVCamModifierBlueprint::IsEditorOnly

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/EditorOnlyVCamModifierBlueprint.h, строка 16 · function

```
bool UEditorOnlyVCamModifierBlueprint::IsEditorOnly() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 16–20

```
19 Возвращает true
```

<a id="sym-916993"></a>

## UEditorOnlyVCamModifierBlueprint::SupportedByDefaultBlueprintFactory

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/EditorOnlyVCamModifierBlueprint.h, строка 24 · function

```
bool UEditorOnlyVCamModifierBlueprint::SupportedByDefaultBlueprintFactory() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-916994"></a>

## UEditorOnlyVCamModifierBlueprint::AlwaysCompileOnLoad

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/EditorOnlyVCamModifierBlueprint.h, строка 25 · function

```
bool UEditorOnlyVCamModifierBlueprint::AlwaysCompileOnLoad() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-916995"></a>

## UEditorOnlyModifierFactory::UEditorOnlyModifierFactory

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/EditorOnlyModifierFactory.cpp, строка 16 · function

```
UEditorOnlyModifierFactory::UEditorOnlyModifierFactory()
```

AST · строки 16–23

```
18 Записывает в SupportedClass значение UEditorOnlyVCamModifierBlueprint::StaticClass()
19 Записывает в ParentClass значение UEditorOnlyVCamModifier::StaticClass()
21 Записывает в bCreateNew значение true
22 Записывает в bEditAfterNew значение true
```

<a id="sym-916996"></a>

## UEditorOnlyModifierFactory::GetDisplayName

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/EditorOnlyModifierFactory.cpp, строка 25 · function

```
FText UEditorOnlyModifierFactory::GetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "DisplayName", "VCam Editor Only Modifier". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает LOCTEXT("DisplayName", "VCam Editor Only Modifier")
```

<a id="sym-916997"></a>

## UEditorOnlyModifierFactory::GetToolTip

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/EditorOnlyModifierFactory.cpp, строка 30 · function

```
FText UEditorOnlyModifierFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Editor only modifiers only exist in the editor. They are safely excluded from VCam components in cooked builds.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает LOCTEXT("Tooltip", "Editor only modifiers only exist in the editor. They are safely excluded from VCam components in cooked builds.")
```

<a id="sym-916998"></a>

## UEditorOnlyModifierFactory::FactoryCreateNew

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/EditorOnlyModifierFactory.cpp, строка 35 · function

```
UObject * UEditorOnlyModifierFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 35–60

```
37 Объявляет — UBlueprint* ModifierBlueprint = nullptr;
38 Если (ensure(SupportedClass == Class))
40   Вызывает ensure(0 != (RF_Public & Flags))
41   Записывает в ModifierBlueprint значение FKismetEditorUtilities::CreateBlueprint( ParentClass, InParent, Name, BPTYPE_Normal, UEditorOnlyVCamModifierBlueprint::StaticClass(), UBlueprintGeneratedClass::StaticClass(), NAME_None )
50   Если (TSubclassOf<UObject> GeneratedClass = ModifierBlueprint->GeneratedClass)
52     Если (UEditorOnlyVCamModifier* DefaultSubject = GeneratedClass->GetDefaultObject<UEditorOnlyVCamModifier>())
54       Записывает в DefaultSubject->InputMappingContext значение InputMappingContext
57   Вызывает FBlueprintEditorUtils::MarkBlueprintAsModified(ModifierBlueprint)
59 Возвращает ModifierBlueprint
```

<a id="sym-916999"></a>

## UEditorOnlyModifierFactory::GetMenuCategories

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/EditorOnlyModifierFactory.cpp, строка 62 · function

```
uint32 UEditorOnlyModifierFactory::GetMenuCategories() const
```

AST · строки 62–65

```
64 Возвращает UE::VCamCoreEditor::IVCamCoreEditorModule::Get().GetAdvancedAssetCategoryForVCam()
```

<a id="sym-917000"></a>

## UEditorOnlyModifierFactory::UEditorOnlyModifierFactory

Plugins/VirtualProduction/VirtualCameraCore/Source/VCamCoreEditor/Private/Factories/EditorOnlyModifierFactory.h, строка 17 · prototype

```
UEditorOnlyModifierFactory::UEditorOnlyModifierFactory()
```

[Разбор связанной реализации](symbols-0917.md#sym-916995)

