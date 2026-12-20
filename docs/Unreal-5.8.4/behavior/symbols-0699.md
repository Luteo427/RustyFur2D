# Записи 698001–699000

[По модулям](README.md) · [Предыдущий том](symbols-0698.md) · [Следующий том](symbols-0700.md)

<a id="sym-698001"></a>

## UControllerComponent::GetPlayerState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/ControllerComponent.h, строка 75 · function

```
T * UControllerComponent::GetPlayerState() const
```

AST · строки 75–79

```
77 Операция — static_assert(TPointerIsConvertibleFromTo<T, APlayerState>::Value, "'T' template parameter to GetPlayerState must be derived from APlayerState");
78 Возвращает GetControllerChecked<AController>()->GetPlayerState<T>()
```

<a id="sym-698002"></a>

## UControllerComponent::IsLocalController

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/ControllerComponent.h, строка 82 · prototype

```
UE_API bool UControllerComponent::IsLocalController() const
```

[Разбор связанной реализации](symbols-0698.md#sym-697915)

Комментарий исходника

```
Returns true if the owning controller is considered to be local
```

<a id="sym-698003"></a>

## UControllerComponent::GetPlayerViewPoint

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/ControllerComponent.h, строка 85 · prototype

```
UE_API void UControllerComponent::GetPlayerViewPoint(FVector & Location,FRotator & Rotation) const
```

[Разбор связанной реализации](symbols-0698.md#sym-697916)

Комментарий исходника

```
Returns the point of view for either a player or controlled pawn
```

<a id="sym-698004"></a>

## UControllerComponent::GetPlayer

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/ControllerComponent.h, строка 93 · function

```
T * UControllerComponent::GetPlayer() const
```

AST · строки 93–98

```
95 Операция — static_assert(TPointerIsConvertibleFromTo<T, UPlayer>::Value, "'T' template parameter to GetPlayer must be derived from UPlayer");
96 Объявляет — APlayerController* PC = Cast<APlayerController>(GetOwner());
97 Возвращает PC ? Cast<T>(PC->Player) : nullptr
```

<a id="sym-698005"></a>

## UControllerComponent::ReceivedPlayer

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/ControllerComponent.h, строка 108 · function

```
void UControllerComponent::ReceivedPlayer()
```

AST · строки 108–108

```
108 Пустое тело функции.
```

<a id="sym-698006"></a>

## UControllerComponent::PlayerTick

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/ControllerComponent.h, строка 111 · function

```
void UControllerComponent::PlayerTick(float DeltaTime)
```

AST · строки 111–111

```
111 Пустое тело функции.
```

<a id="sym-698007"></a>

## UGameFrameworkComponent::UGameFrameworkComponent

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 20 · prototype

```
UE_API UGameFrameworkComponent::UGameFrameworkComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0698.md#sym-697917)

<a id="sym-698008"></a>

## UGameFrameworkComponent::GetGameInstance

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 24 · function

```
T * UGameFrameworkComponent::GetGameInstance() const
```

AST · строки 24–29

```
26 Операция — static_assert(TPointerIsConvertibleFromTo<T, UGameInstance>::Value, "'T' template parameter to GetGameInstance must be derived from UGameInstance");
27 Объявляет — AActor* Owner = GetOwner();
28 Возвращает Owner ? Owner->GetGameInstance<T>() : nullptr
```

<a id="sym-698009"></a>

## UGameFrameworkComponent::GetGameInstanceChecked

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 32 · function

```
T * UGameFrameworkComponent::GetGameInstanceChecked() const
```

AST · строки 32–40

```
34 Операция — static_assert(TPointerIsConvertibleFromTo<T, UGameInstance>::Value, "'T' template parameter to GetGameInstance must be derived from UGameInstance");
35 Объявляет — AActor* Owner = GetOwner();
36 Вызывает check(Owner)
37 Объявляет — T* GameInstance = Owner->GetGameInstance<T>();
38 Вызывает check(GameInstance)
39 Возвращает GameInstance
```

<a id="sym-698010"></a>

## UGameFrameworkComponent::HasAuthority

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 43 · prototype

```
UE_API bool UGameFrameworkComponent::HasAuthority() const
```

[Разбор связанной реализации](symbols-0698.md#sym-697918)

Комментарий исходника

```
Returns true if the owner's role is ROLE_Authority
```

<a id="sym-698011"></a>

## UGameFrameworkComponent::GetWorldTimerManager

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 46 · prototype

```
UE_API class FTimerManager & UGameFrameworkComponent::GetWorldTimerManager() const
```

[Разбор связанной реализации](symbols-0698.md#sym-697919)

Комментарий исходника

```
Returns the world's timer manager
```

<a id="sym-698012"></a>

## TComponentIterator::TComponentIterator

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 56 · function

```
TComponentIterator::TComponentIterator(AActor * OwnerActor)
```

AST · строки 56–65

```
57 Инициализирует — : CompIndex(-1)
59 Если (IsValid(OwnerActor))
61   Вызывает OwnerActor->GetComponents(AllComponents)
64 Вызывает Advance()
```

<a id="sym-698013"></a>

## TComponentIterator::operator ++

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 67 · function

```
void TComponentIterator::operator ++()
```

Передаёт управление Advance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает Advance()
```

<a id="sym-698014"></a>

## TComponentIterator::operator bool

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 72 · function

```
TComponentIterator::operator bool() const
```

Возвращает результат AllComponents.IsValidIndex с аргументами CompIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 72–75

```
74 Возвращает AllComponents.IsValidIndex(CompIndex)
```

<a id="sym-698015"></a>

## TComponentIterator::operator !

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 77 · function

```
bool TComponentIterator::operator !() const
```

AST · строки 77–80

```
79 Возвращает !(bool)*this
```

<a id="sym-698016"></a>

## TComponentIterator::operator *

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 82 · function

```
T * TComponentIterator::operator *() const
```

Возвращает результат GetComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает GetComponent()
```

<a id="sym-698017"></a>

## TComponentIterator::operator ->

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 87 · function

```
T * TComponentIterator::operator ->() const
```

Возвращает результат GetComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 87–90

```
89 Возвращает GetComponent()
```

<a id="sym-698018"></a>

## TComponentIterator::GetComponent

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 94 · function

```
T * TComponentIterator::GetComponent() const
```

Возвращает результат индексирования AllComponents значением CompIndex. Проверка допустимости индекса внутри оператора [] зависит от типа AllComponents.

AST · строки 94–97

```
96 Возвращает AllComponents[CompIndex]
```

<a id="sym-698019"></a>

## TComponentIterator::Advance

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 100 · function

```
bool TComponentIterator::Advance()
```

AST · строки 100–114

```
102 Цикл с условием — while (++CompIndex < AllComponents.Num())
104   Объявляет — T* Comp = GetComponent();
105   Вызывает check(Comp)
106   Если (Comp->IsRegistered())
108     Вызывает checkf(IsValid(Comp), TEXT("Registered game framework component was pending kill! Comp: %s"), *GetPathNameSafe(Comp))
109     Возвращает true
113 Возвращает false
```

<a id="sym-698020"></a>

## TComponentIterator::operator ==

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 123 · function

```
bool TComponentIterator::operator ==(const TComponentIterator & Other) const
```

Результат определяет оператор == для левого операнда CompIndex и правого операнда Other.CompIndex.

AST · строки 123–123

```
123 Возвращает CompIndex == Other.CompIndex
```

<a id="sym-698021"></a>

## TComponentIterator::operator !=

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 124 · function

```
bool TComponentIterator::operator !=(const TComponentIterator & Other) const
```

Результат определяет оператор != для левого операнда CompIndex и правого операнда Other.CompIndex.

AST · строки 124–124

```
124 Возвращает CompIndex != Other.CompIndex
```

<a id="sym-698022"></a>

## TConstComponentIterator::TConstComponentIterator

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 134 · function

```
TConstComponentIterator::TConstComponentIterator(const AActor * OwnerActor)
```

AST · строки 134–143

```
135 Инициализирует — : CompIndex(-1)
137 Если (IsValid(OwnerActor))
139   Вызывает OwnerActor->GetComponents(AllComponents)
142 Вызывает Advance()
```

<a id="sym-698023"></a>

## TConstComponentIterator::operator ++

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 145 · function

```
void TConstComponentIterator::operator ++()
```

Передаёт управление Advance без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает Advance()
```

<a id="sym-698024"></a>

## TConstComponentIterator::operator bool

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 150 · function

```
TConstComponentIterator::operator bool() const
```

Возвращает результат AllComponents.IsValidIndex с аргументами CompIndex. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 150–153

```
152 Возвращает AllComponents.IsValidIndex(CompIndex)
```

<a id="sym-698025"></a>

## TConstComponentIterator::operator !

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 155 · function

```
bool TConstComponentIterator::operator !() const
```

AST · строки 155–158

```
157 Возвращает !(bool)*this
```

<a id="sym-698026"></a>

## TConstComponentIterator::operator *

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 160 · function

```
const T * TConstComponentIterator::operator *() const
```

Возвращает результат GetComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–163

```
162 Возвращает GetComponent()
```

<a id="sym-698027"></a>

## TConstComponentIterator::operator ->

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 165 · function

```
const T * TConstComponentIterator::operator ->() const
```

Возвращает результат GetComponent без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–168

```
167 Возвращает GetComponent()
```

<a id="sym-698028"></a>

## TConstComponentIterator::GetComponent

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 172 · function

```
const T * TConstComponentIterator::GetComponent() const
```

Возвращает результат индексирования AllComponents значением CompIndex. Проверка допустимости индекса внутри оператора [] зависит от типа AllComponents.

AST · строки 172–175

```
174 Возвращает AllComponents[CompIndex]
```

<a id="sym-698029"></a>

## TConstComponentIterator::Advance

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 178 · function

```
bool TConstComponentIterator::Advance()
```

AST · строки 178–192

```
180 Цикл с условием — while (++CompIndex < AllComponents.Num())
182   Объявляет — const T* Comp = GetComponent();
183   Вызывает check(Comp)
184   Если (Comp->IsRegistered())
186     Вызывает checkf(IsValidChecked(Comp), TEXT("Registered game framework component was invalid! Comp: %s"), *GetPathNameSafe(Comp))
187     Возвращает true
191 Возвращает false
```

<a id="sym-698030"></a>

## TConstComponentIterator::operator ==

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 201 · function

```
bool TConstComponentIterator::operator ==(const TConstComponentIterator & Other) const
```

Результат определяет оператор == для левого операнда CompIndex и правого операнда Other.CompIndex.

AST · строки 201–201

```
201 Возвращает CompIndex == Other.CompIndex
```

<a id="sym-698031"></a>

## TConstComponentIterator::operator !=

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponent.h, строка 202 · function

```
bool TConstComponentIterator::operator !=(const TConstComponentIterator & Other) const
```

Результат определяет оператор != для левого операнда CompIndex и правого операнда Other.CompIndex.

AST · строки 202–202

```
202 Возвращает CompIndex != Other.CompIndex
```

<a id="sym-698032"></a>

## FActorInitStateChangedParams::FActorInitStateChangedParams

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentDelegates.h, строка 14 · function

```
FActorInitStateChangedParams::FActorInitStateChangedParams()
```

AST · строки 14–17

```
15 Инициализирует — : OwningActor(nullptr) , Implementer(nullptr)
17 Пустое тело функции.
```

<a id="sym-698033"></a>

## FActorInitStateChangedParams::FActorInitStateChangedParams

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentDelegates.h, строка 19 · function

```
FActorInitStateChangedParams::FActorInitStateChangedParams(AActor * InOwningActor,FName InFeatureName,UObject * InImplementer,FGameplayTag InFeatureState)
```

AST · строки 19–24

```
20 Инициализирует — : OwningActor(InOwningActor) , FeatureName(InFeatureName) , Implementer(InImplementer) , FeatureState(InFeatureState)
24 Пустое тело функции.
```

<a id="sym-698034"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentDelegates.h, строка 44 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FActorInitStateChangedBPDelegate,const FActorInitStateChangedParams &,Params)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (FActorInitStateChangedBPDelegate,const FActorInitStateChangedParams &,Params). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-698035"></a>

## ENUM_CLASS_FLAGS

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 31 · prototype

```
ENUM_CLASS_FLAGS(EGameFrameworkAddComponentFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-698036"></a>

## FComponentRequestHandle::FComponentRequestHandle

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 44 · function

```
FComponentRequestHandle::FComponentRequestHandle(const TWeakObjectPtr<UGameFrameworkComponentManager> & InOwningManager,const TSoftClassPtr<AActor> & InReceiverClass,const TSubclassOf<UActorComponent> & InComponentClass)
```

AST · строки 44–48

```
45 Инициализирует — : OwningManager(InOwningManager) , ReceiverClass(InReceiverClass) , ComponentClass(InComponentClass)
48 Пустое тело функции.
```

<a id="sym-698037"></a>

## FComponentRequestHandle::FComponentRequestHandle

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 50 · function

```
FComponentRequestHandle::FComponentRequestHandle(const TWeakObjectPtr<UGameFrameworkComponentManager> & InOwningManager,const TSoftClassPtr<AActor> & InReceiverClass,FDelegateHandle InExtensionHandle)
```

AST · строки 50–54

```
51 Инициализирует — : OwningManager(InOwningManager) , ReceiverClass(InReceiverClass) , ExtensionHandle(InExtensionHandle)
54 Пустое тело функции.
```

<a id="sym-698038"></a>

## FComponentRequestHandle::~FComponentRequestHandle

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 56 · prototype

```
FComponentRequestHandle::~FComponentRequestHandle()
```

[Разбор связанной реализации](symbols-0698.md#sym-697920)

<a id="sym-698039"></a>

## FComponentRequestHandle::IsValid

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 59 · prototype

```
bool FComponentRequestHandle::IsValid() const
```

[Разбор связанной реализации](symbols-0698.md#sym-697921)

Комментарий исходника

```
Returns true if the manager that this request is for still exists
```

<a id="sym-698040"></a>

## DECLARE_DELEGATE_OneParam

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 77 · prototype

```
DECLARE_DELEGATE_OneParam(FActorInitStateChangedDelegate,const FActorInitStateChangedParams &)
```

Явное объявление · строки 77–77

```
Объявляет одноадресный делегат. Аргументы объявления — (FActorInitStateChangedDelegate,const FActorInitStateChangedParams &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-698041"></a>

## UGameFrameworkComponentManager::DECLARE_DELEGATE_TwoParams

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 96 · prototype

```
UGameFrameworkComponentManager::DECLARE_DELEGATE_TwoParams(FExtensionHandlerDelegate,AActor *,FName)
```

Явное объявление · строки 96–96

```
Объявляет одноадресный делегат. Аргументы объявления — (FExtensionHandlerDelegate,AActor *,FName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-698042"></a>

## UGameFrameworkComponentManager::Initialize

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 98 · prototype

```
UE_API void UGameFrameworkComponentManager::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0698.md#sym-697924)

<a id="sym-698043"></a>

## UGameFrameworkComponentManager::Deinitialize

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 99 · prototype

```
UE_API void UGameFrameworkComponentManager::Deinitialize()
```

[Разбор связанной реализации](symbols-0698.md#sym-697925)

<a id="sym-698044"></a>

## UGameFrameworkComponentManager::GetForActor

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 102 · prototype

```
UE_API UGameFrameworkComponentManager * UGameFrameworkComponentManager::GetForActor(const AActor * Actor,bool bOnlyGameWorlds=true)
```

[Разбор связанной реализации](symbols-0698.md#sym-697927)

Комментарий исходника

```
Utility to get this manager from an actor, will return null if actor is null or not in a world
```

<a id="sym-698045"></a>

## UGameFrameworkComponentManager::AddReceiver

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 106 · prototype

```
UE_API void UGameFrameworkComponentManager::AddReceiver(AActor * Receiver,bool bAddOnlyInGameWorlds=true)
```

[Разбор связанной реализации](symbols-0698.md#sym-697928)

Комментарий исходника

```
Adds an actor as a receiver for components. If it passes the actorclass filter on requests it will get the components.
```

<a id="sym-698046"></a>

## UGameFrameworkComponentManager::RemoveReceiver

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 110 · prototype

```
UE_API void UGameFrameworkComponentManager::RemoveReceiver(AActor * Receiver)
```

[Разбор связанной реализации](symbols-0698.md#sym-697930)

Комментарий исходника

```
Removes an actor as a receiver for components.
```

<a id="sym-698047"></a>

## UGameFrameworkComponentManager::AddGameFrameworkComponentReceiver

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 113 · prototype

```
UE_API void UGameFrameworkComponentManager::AddGameFrameworkComponentReceiver(AActor * Receiver,bool bAddOnlyInGameWorlds=true)
```

[Разбор связанной реализации](symbols-0698.md#sym-697940)

Комментарий исходника

```
Adds an actor as a receiver for components (automatically finding the manager for the actor's  game instance). If it passes the actorclass filter on requests it will get the components.
```

<a id="sym-698048"></a>

## UGameFrameworkComponentManager::RemoveGameFrameworkComponentReceiver

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 116 · prototype

```
UE_API void UGameFrameworkComponentManager::RemoveGameFrameworkComponentReceiver(AActor * Receiver)
```

[Разбор связанной реализации](symbols-0698.md#sym-697941)

Комментарий исходника

```
Removes an actor as a receiver for components (automatically finding the manager for the actor's game instance).
```

<a id="sym-698049"></a>

## UGameFrameworkComponentManager::AddComponentRequest

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 127 · prototype

```
UE_API TSharedPtr<FComponentRequestHandle> UGameFrameworkComponentManager::AddComponentRequest(const TSoftClassPtr<AActor> & ReceiverClass,TSubclassOf<UActorComponent> ComponentClass,const EGameFrameworkAddComponentFlags AdditionFlags=EGameFrameworkAddComponentFlags::None)
```

[Разбор связанной реализации](symbols-0698.md#sym-697932)

Комментарий исходника

```
Adds a request to instantiate components on actors of the given classes. 

@param ReceiverClass		The class on which we should add the component onto
@param ComponentClass		The component class to add on the new instance
@param AdditionFlags (optional)	Set of flags to considered at component creation

@return Returns a handle that will keep the request "alive" until all handles for the request are destructed, at which point the request is removed.
```

<a id="sym-698050"></a>

## UGameFrameworkComponentManager::AddExtensionHandler

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 154 · prototype

```
UE_API TSharedPtr<FComponentRequestHandle> UGameFrameworkComponentManager::AddExtensionHandler(const TSoftClassPtr<AActor> & ReceiverClass,FExtensionHandlerDelegate ExtensionHandler)
```

[Разбор связанной реализации](symbols-0698.md#sym-697934)

Комментарий исходника

```
Adds an extension handler to run on actors of the given class. Returns a handle that will keep the handler "alive" until it is destructed, at which point the delegate is removed
```

<a id="sym-698051"></a>

## UGameFrameworkComponentManager::SendExtensionEvent

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 158 · prototype

```
UE_API void UGameFrameworkComponentManager::SendExtensionEvent(AActor * Receiver,FName EventName,bool bOnlyInGameWorlds=true)
```

[Разбор связанной реализации](symbols-0698.md#sym-697936)

Комментарий исходника

```
Sends an arbitrary extension event that can be listened for by other systems
```

<a id="sym-698052"></a>

## UGameFrameworkComponentManager::SendGameFrameworkComponentExtensionEvent

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 161 · prototype

```
UE_API void UGameFrameworkComponentManager::SendGameFrameworkComponentExtensionEvent(AActor * Receiver,const FName & EventName,bool bOnlyInGameWorlds=true)
```

[Разбор связанной реализации](symbols-0698.md#sym-697942)

Комментарий исходника

```
Sends an arbitrary extension event that can be listened for by other systems
```

<a id="sym-698053"></a>

## UGameFrameworkComponentManager::AddReferencedObjects

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 163 · prototype

```
UE_API void UGameFrameworkComponentManager::AddReferencedObjects(UObject * InThis,class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0698.md#sym-697922)

<a id="sym-698054"></a>

## UGameFrameworkComponentManager::DumpGameFrameworkComponentManagers

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 166 · prototype

```
UE_API void UGameFrameworkComponentManager::DumpGameFrameworkComponentManagers()
```

[Разбор связанной реализации](symbols-0698.md#sym-697923)

<a id="sym-698055"></a>

## UGameFrameworkComponentManager::PostGC

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 171 · prototype

```
UE_API void UGameFrameworkComponentManager::PostGC()
```

[Разбор связанной реализации](symbols-0698.md#sym-697926)

<a id="sym-698056"></a>

## UGameFrameworkComponentManager::AddReceiverInternal

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 174 · prototype

```
UE_API void UGameFrameworkComponentManager::AddReceiverInternal(AActor * Receiver)
```

[Разбор связанной реализации](symbols-0698.md#sym-697929)

<a id="sym-698057"></a>

## UGameFrameworkComponentManager::RemoveReceiverInternal

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 175 · prototype

```
UE_API void UGameFrameworkComponentManager::RemoveReceiverInternal(AActor * Receiver)
```

[Разбор связанной реализации](symbols-0698.md#sym-697931)

<a id="sym-698058"></a>

## UGameFrameworkComponentManager::SendExtensionEventInternal

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 176 · prototype

```
UE_API void UGameFrameworkComponentManager::SendExtensionEventInternal(AActor * Receiver,const FName & EventName)
```

[Разбор связанной реализации](symbols-0698.md#sym-697937)

<a id="sym-698059"></a>

## UGameFrameworkComponentManager::RemoveComponentRequest

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 179 · prototype

```
UE_API void UGameFrameworkComponentManager::RemoveComponentRequest(const TSoftClassPtr<AActor> & ReceiverClass,TSubclassOf<UActorComponent> ComponentClass)
```

[Разбор связанной реализации](symbols-0698.md#sym-697933)

Комментарий исходника

```
Called by FComponentRequestHandle's destructor to remove a request for components to be created.
```

<a id="sym-698060"></a>

## UGameFrameworkComponentManager::RemoveExtensionHandler

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 182 · prototype

```
UE_API void UGameFrameworkComponentManager::RemoveExtensionHandler(const TSoftClassPtr<AActor> & ReceiverClass,FDelegateHandle DelegateHandle)
```

[Разбор связанной реализации](symbols-0698.md#sym-697935)

Комментарий исходника

```
Called by FComponentRequestHandle's destructor to remove a handler from the system.
```

<a id="sym-698061"></a>

## UGameFrameworkComponentManager::CreateComponentOnInstance

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 185 · prototype

```
UE_API EGameFrameworkAddComponentResult UGameFrameworkComponentManager::CreateComponentOnInstance(AActor * ActorInstance,TSubclassOf<UActorComponent> ComponentClass,const EGameFrameworkAddComponentFlags AdditionFlags=EGameFrameworkAddComponentFlags::None)
```

[Разбор связанной реализации](symbols-0698.md#sym-697938)

Комментарий исходника

```
Creates an instance of a component on an actor
```

<a id="sym-698062"></a>

## UGameFrameworkComponentManager::DestroyInstancedComponent

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 188 · prototype

```
UE_API void UGameFrameworkComponentManager::DestroyInstancedComponent(UActorComponent * Component)
```

[Разбор связанной реализации](symbols-0698.md#sym-697939)

Комментарий исходника

```
Removes an instance of a component on an actor
```

<a id="sym-698063"></a>

## UGameFrameworkComponentManager::FComponentRequestInfo::FComponentRequestInfo

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 193 · function

```
UGameFrameworkComponentManager::FComponentRequestInfo::FComponentRequestInfo(UClass * InClass,const EGameFrameworkAddComponentFlags InAdditionFlags=EGameFrameworkAddComponentFlags::None)
```

AST · строки 193–196

```
194 Инициализирует — : Class(InClass) , AdditionFlags(InAdditionFlags)
196 Пустое тело функции.
```

<a id="sym-698064"></a>

## UGameFrameworkComponentManager::FComponentRequestInfo::operator ==

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 198 · function

```
bool UGameFrameworkComponentManager::FComponentRequestInfo::operator ==(const FComponentRequestInfo & Other) const
```

Результат определяет оператор == для левого операнда Class и правого операнда Other.Class.

AST · строки 198–201

```
200 Возвращает Class == Other.Class
```

<a id="sym-698065"></a>

## UGameFrameworkComponentManager::GetTypeHash

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 203 · function

```
uint32 UGameFrameworkComponentManager::GetTypeHash(const FComponentRequestInfo & Request)
```

Возвращает результат GetTypeHash с аргументами Request.Class. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает GetTypeHash(Request.Class)
```

<a id="sym-698066"></a>

## UGameFrameworkComponentManager::FComponentRequestReceiverClassPath::FComponentRequestReceiverClassPath

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 221 · function

```
UGameFrameworkComponentManager::FComponentRequestReceiverClassPath::FComponentRequestReceiverClassPath()
```

AST · строки 221–221

```
221 Пустое тело функции.
```

<a id="sym-698067"></a>

## UGameFrameworkComponentManager::FComponentRequestReceiverClassPath::FComponentRequestReceiverClassPath

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 223 · function

```
UGameFrameworkComponentManager::FComponentRequestReceiverClassPath::FComponentRequestReceiverClassPath(UClass * InClass)
```

AST · строки 223–230

```
225 Вызывает check(InClass)
226 Цикл — for (UObject* Obj = InClass; Obj; Obj = Obj->GetOuter())
228   Вызывает Path.Insert(Obj->GetFName(), 0)
```

<a id="sym-698068"></a>

## UGameFrameworkComponentManager::FComponentRequestReceiverClassPath::FComponentRequestReceiverClassPath

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 232 · function

```
UGameFrameworkComponentManager::FComponentRequestReceiverClassPath::FComponentRequestReceiverClassPath(const TSoftClassPtr<AActor> & InSoftClassPtr)
```

AST · строки 232–241

```
234 Объявляет — TArray<FString> StringPath;
235 Вызывает InSoftClassPtr.ToString().ParseIntoArray(StringPath, TEXT("."))
236 Вызывает Path.Reserve(StringPath.Num())
237 Перебор — for (const FString& StringPathElement : StringPath)
239   Вызывает Path.Add(FName(*StringPathElement))
```

<a id="sym-698069"></a>

## UGameFrameworkComponentManager::FComponentRequestReceiverClassPath::ToDebugString

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 244 · function

```
FString UGameFrameworkComponentManager::FComponentRequestReceiverClassPath::ToDebugString() const
```

AST · строки 244–257

```
246 Объявляет — FString ReturnString;
247 Если (Path.Num() > 0)
249   Записывает в ReturnString значение Path[0].ToString()
250   Цикл — for (int32 PathIdx = 1; PathIdx < Path.Num(); ++PathIdx)
252     Обновляет ReturnString операцией += с TEXT(".") + Path[PathIdx].ToString()
256 Возвращает ReturnString
```

<a id="sym-698070"></a>

## UGameFrameworkComponentManager::FComponentRequestReceiverClassPath::operator ==

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 260 · function

```
bool UGameFrameworkComponentManager::FComponentRequestReceiverClassPath::operator ==(const FComponentRequestReceiverClassPath & Other) const
```

Результат определяет оператор == для левого операнда Path и правого операнда Other.Path.

AST · строки 260–263

```
262 Возвращает Path == Other.Path
```

<a id="sym-698071"></a>

## UGameFrameworkComponentManager::GetTypeHash

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 265 · function

```
uint32 UGameFrameworkComponentManager::GetTypeHash(const FComponentRequestReceiverClassPath & Request)
```

AST · строки 265–273

```
267 Объявляет — uint32 ReturnHash = 0;
268 Перебор — for (const FName& PathElement : Request.Path)
270   Обновляет ReturnHash операцией ^= с GetTypeHash(PathElement)
272 Возвращает ReturnHash
```

<a id="sym-698072"></a>

## UGameFrameworkComponentManager::FComponentRequest::operator ==

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 282 · function

```
bool UGameFrameworkComponentManager::FComponentRequest::operator ==(const FComponentRequest & Other) const
```

AST · строки 282–285

```
284 Возвращает ReceiverClassPath == Other.ReceiverClassPath && ComponentClass == Other.ComponentClass
```

<a id="sym-698073"></a>

## UGameFrameworkComponentManager::GetTypeHash

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 287 · function

```
uint32 UGameFrameworkComponentManager::GetTypeHash(const FComponentRequest & Request)
```

AST · строки 287–290

```
289 Возвращает GetTypeHash(Request.ReceiverClassPath) ^ GetTypeHash(Request.ComponentClass)
```

<a id="sym-698074"></a>

## UGameFrameworkComponentManager::FExtensionHandlerRegisteredDelegate::FExtensionHandlerRegisteredDelegate

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 303 · function

```
UGameFrameworkComponentManager::FExtensionHandlerRegisteredDelegate::FExtensionHandlerRegisteredDelegate(FExtensionHandlerDelegate && InDelegate)
```

AST · строки 303–307

```
304 Инициализирует — : Delegate(InDelegate) , bRemoved(false)
306 Пустое тело функции.
```

<a id="sym-698075"></a>

## UGameFrameworkComponentManager::FExtensionHandlerRegisteredDelegate::Execute

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 310 · function

```
void UGameFrameworkComponentManager::FExtensionHandlerRegisteredDelegate::Execute(AActor * OwningActor,FName EventName)
```

AST · строки 310–316

```
312 Если (!bRemoved)
314   Вызывает Delegate.Execute(OwningActor, EventName)
```

<a id="sym-698076"></a>

## UGameFrameworkComponentManager::RegisterInitState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 349 · prototype

```
UE_API void UGameFrameworkComponentManager::RegisterInitState(FGameplayTag NewState,bool bAddBefore,FGameplayTag ExistingState)
```

[Разбор связанной реализации](symbols-0698.md#sym-697947)

Комментарий исходника

```
Adds a new global actor feature state, either before or after an existing one. This will generally be called from game global or game feature initialization
```

<a id="sym-698077"></a>

## UGameFrameworkComponentManager::IsInitStateAfterOrEqual

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 352 · prototype

```
UE_API bool UGameFrameworkComponentManager::IsInitStateAfterOrEqual(FGameplayTag FeatureState,FGameplayTag RelativeState) const
```

[Разбор связанной реализации](symbols-0698.md#sym-697948)

Комментарий исходника

```
Returns true if FeatureState comes after the second state (or is equal)
```

<a id="sym-698078"></a>

## UGameFrameworkComponentManager::GetInitStateForFeature

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 355 · prototype

```
UE_API FGameplayTag UGameFrameworkComponentManager::GetInitStateForFeature(AActor * Actor,FName FeatureName) const
```

[Разбор связанной реализации](symbols-0698.md#sym-697949)

Комментарий исходника

```
Returns the earliest state found for the given feature
```

<a id="sym-698079"></a>

## UGameFrameworkComponentManager::HasFeatureReachedInitState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 358 · prototype

```
UE_API bool UGameFrameworkComponentManager::HasFeatureReachedInitState(AActor * Actor,FName FeatureName,FGameplayTag FeatureState) const
```

[Разбор связанной реализации](symbols-0698.md#sym-697950)

Комментарий исходника

```
Returns true if feature has reached query state or later
```

<a id="sym-698080"></a>

## UGameFrameworkComponentManager::GetImplementerForFeature

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 361 · prototype

```
UE_API UObject * UGameFrameworkComponentManager::GetImplementerForFeature(AActor * Actor,FName FeatureName,FGameplayTag RequiredState=FGameplayTag ()) const
```

[Разбор связанной реализации](symbols-0698.md#sym-697951)

Комментарий исходника

```
Returns the object implementing specified feature, filtered by required state if not none
```

<a id="sym-698081"></a>

## UGameFrameworkComponentManager::GetAllFeatureImplementers

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 364 · prototype

```
UE_API void UGameFrameworkComponentManager::GetAllFeatureImplementers(TArray<UObject * > & OutImplementers,AActor * Actor,FGameplayTag RequiredState,FName ExcludingFeature=NAME_None) const
```

[Разбор связанной реализации](symbols-0698.md#sym-697952)

Комментарий исходника

```
Gets all implementing objects for an actor that are at RequiredState or later, other than excluding feature if specified
```

<a id="sym-698082"></a>

## UGameFrameworkComponentManager::HaveAllFeaturesReachedInitState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 367 · prototype

```
UE_API bool UGameFrameworkComponentManager::HaveAllFeaturesReachedInitState(AActor * Actor,FGameplayTag RequiredState,FName ExcludingFeature=NAME_None) const
```

[Разбор связанной реализации](symbols-0698.md#sym-697953)

Комментарий исходника

```
Checks to see if all features of object, other than the excluding feature if specified, have reached a specified state or later
```

<a id="sym-698083"></a>

## UGameFrameworkComponentManager::ChangeFeatureInitState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 370 · prototype

```
UE_API bool UGameFrameworkComponentManager::ChangeFeatureInitState(AActor * Actor,FName FeatureName,UObject * Implementer,FGameplayTag FeatureState)
```

[Разбор связанной реализации](symbols-0698.md#sym-697954)

Комментарий исходника

```
Changes the current actor feature state, this will call registered callbacks and return true if anything changed
```

<a id="sym-698084"></a>

## UGameFrameworkComponentManager::RegisterFeatureImplementer

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 373 · prototype

```
UE_API bool UGameFrameworkComponentManager::RegisterFeatureImplementer(AActor * Actor,FName FeatureName,UObject * Implementer)
```

[Разбор связанной реализации](symbols-0698.md#sym-697955)

Комментарий исходника

```
Registers an implementer for a given feature, this will create a feature if required and set the implementer object but will not change the current state
```

<a id="sym-698085"></a>

## UGameFrameworkComponentManager::RemoveActorFeatureData

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 376 · prototype

```
UE_API void UGameFrameworkComponentManager::RemoveActorFeatureData(AActor * Actor)
```

[Разбор связанной реализации](symbols-0698.md#sym-697956)

Комментарий исходника

```
Removes an actor and all of it's state information
```

<a id="sym-698086"></a>

## UGameFrameworkComponentManager::RemoveFeatureImplementer

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 379 · prototype

```
UE_API void UGameFrameworkComponentManager::RemoveFeatureImplementer(AActor * Actor,UObject * Implementer)
```

[Разбор связанной реализации](symbols-0698.md#sym-697957)

Комментарий исходника

```
Removes an implementing object and any feature states it implements
```

<a id="sym-698087"></a>

## UGameFrameworkComponentManager::RegisterAndCallForActorInitState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 391 · prototype

```
UE_API FDelegateHandle UGameFrameworkComponentManager::RegisterAndCallForActorInitState(AActor * Actor,FName FeatureName,FGameplayTag RequiredState,FActorInitStateChangedDelegate Delegate,bool bCallImmediately=true)
```

[Разбор связанной реализации](symbols-0698.md#sym-697958)

Комментарий исходника

```
Registers native delegate for feature state change notifications on a specific actor and may call it immediately

@param Actor				The actor to listen for state changes to, if you don't have a specific actor call the Class version instead
@param FeatureName		If not empty, only listen to state changes for the specified feature
@param RequiredState		If specified, only activate if the init state of the feature is equal to or later than this
@param Delegate			Native delegate to call
@param bCallImmediately	If true and the actor feature is already in the specified state, call delegate immediately after registering 
@return DelegateHandle used for later removal
```

<a id="sym-698088"></a>

## UGameFrameworkComponentManager::UnregisterActorInitStateDelegate

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 394 · prototype

```
UE_API bool UGameFrameworkComponentManager::UnregisterActorInitStateDelegate(AActor * Actor,FDelegateHandle & Handle)
```

[Разбор связанной реализации](symbols-0698.md#sym-697960)

Комментарий исходника

```
Removes a registered delegate bound to a specific actor
```

<a id="sym-698089"></a>

## UGameFrameworkComponentManager::RegisterAndCallForActorInitState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 407 · prototype

```
UE_API bool UGameFrameworkComponentManager::RegisterAndCallForActorInitState(AActor * Actor,FName FeatureName,FGameplayTag RequiredState,FActorInitStateChangedBPDelegate Delegate,bool bCallImmediately=true)
```

[Разбор связанной реализации](symbols-0698.md#sym-697959)

Комментарий исходника

```
Registers blueprint delegate for feature state change notifications on a specific actor and may call it immediately

@param Actor				The actor to listen for state changes to, if you don't have a specific actor call the Class version instead
@param FeatureName		If not empty, only listen to state changes for the specified feature
@param RequiredState		If specified, only activate if the init state of the feature is equal to or later than this
@param Delegate			Native delegate to call
@param bCallImmediately	If true and the actor feature is already in the specified state, call delegate immediately after registering
@return true if delegate was registered
```

<a id="sym-698090"></a>

## UGameFrameworkComponentManager::UnregisterActorInitStateDelegate

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 411 · prototype

```
UE_API bool UGameFrameworkComponentManager::UnregisterActorInitStateDelegate(AActor * Actor,FActorInitStateChangedBPDelegate DelegateToRemove)
```

[Разбор связанной реализации](symbols-0698.md#sym-697961)

Комментарий исходника

```
Removes a registered delegate bound to a specific actor
```

<a id="sym-698091"></a>

## UGameFrameworkComponentManager::RegisterAndCallForClassInitState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 424 · prototype

```
UE_API FDelegateHandle UGameFrameworkComponentManager::RegisterAndCallForClassInitState(const TSoftClassPtr<AActor> & ActorClass,FName FeatureName,FGameplayTag RequiredState,FActorInitStateChangedDelegate Delegate,bool bCallImmediately=true)
```

[Разбор связанной реализации](symbols-0698.md#sym-697962)

Комментарий исходника

```
Registers native delegate for feature state change notifications on a class of actors and may call it immediately

@param ActorClass		Name of an actor class to listen for changes to
@param FeatureName		If not empty, only listen to state changes for the specified feature
@param RequiredState		If specified, only activate if the init state of the feature is equal to or later than this
@param Delegate			Native delegate to call
@param bCallImmediately	If true and the actor feature is already in the specified state, call delegate immediately after registering
@return DelegateHandle used for later removal
```

<a id="sym-698092"></a>

## UGameFrameworkComponentManager::UnregisterClassInitStateDelegate

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 427 · prototype

```
UE_API bool UGameFrameworkComponentManager::UnregisterClassInitStateDelegate(const TSoftClassPtr<AActor> & ActorClass,FDelegateHandle & Handle)
```

[Разбор связанной реализации](symbols-0698.md#sym-697964)

Комментарий исходника

```
Removes a registered delegate bound to a class
```

<a id="sym-698093"></a>

## UGameFrameworkComponentManager::RegisterAndCallForClassInitState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 440 · prototype

```
UE_API bool UGameFrameworkComponentManager::RegisterAndCallForClassInitState(TSoftClassPtr<AActor> ActorClass,FName FeatureName,FGameplayTag RequiredState,FActorInitStateChangedBPDelegate Delegate,bool bCallImmediately=true)
```

[Разбор связанной реализации](symbols-0698.md#sym-697963)

Комментарий исходника

```
Registers blueprint delegate for feature state change notifications on a class of actors and may call it immediately

@param ActorClass		Name of an actor class to listen for changes to
@param FeatureName		If not empty, only listen to state changes for the specified feature
@param RequiredState		If specified, only activate if the init state of the feature is equal to or later than this
@param Delegate			Native delegate to call
@param bCallImmediately	If true and the actor feature is already in the specified state, call delegate immediately after registering
@return true if delegate was registered
```

<a id="sym-698094"></a>

## UGameFrameworkComponentManager::UnregisterClassInitStateDelegate

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 444 · prototype

```
UE_API bool UGameFrameworkComponentManager::UnregisterClassInitStateDelegate(TSoftClassPtr<AActor> ActorClass,FActorInitStateChangedBPDelegate DelegateToRemove)
```

[Разбор связанной реализации](symbols-0698.md#sym-697965)

Комментарий исходника

```
Removes a registered delegate bound to a class
```

<a id="sym-698095"></a>

## UGameFrameworkComponentManager::FActorFeatureState::FActorFeatureState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 454 · function

```
UGameFrameworkComponentManager::FActorFeatureState::FActorFeatureState(FName InFeatureName)
```

AST · строки 454–454

```
454 Инициализирует — : FeatureName(InFeatureName)
454 Пустое тело функции.
```

<a id="sym-698096"></a>

## UGameFrameworkComponentManager::FActorFeatureRegisteredDelegate::FActorFeatureRegisteredDelegate

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 470 · prototype

```
UGameFrameworkComponentManager::FActorFeatureRegisteredDelegate::FActorFeatureRegisteredDelegate(FActorInitStateChangedDelegate && InDelegate,FName InFeatureName=NAME_None,FGameplayTag InInitState=FGameplayTag ())
```

[Разбор связанной реализации](symbols-0698.md#sym-697943)

Комментарий исходника

```
Construct from a native or BP Delegate
```

<a id="sym-698097"></a>

## UGameFrameworkComponentManager::FActorFeatureRegisteredDelegate::FActorFeatureRegisteredDelegate

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 471 · prototype

```
UGameFrameworkComponentManager::FActorFeatureRegisteredDelegate::FActorFeatureRegisteredDelegate(FActorInitStateChangedBPDelegate && InDelegate,FName InFeatureName=NAME_None,FGameplayTag InInitState=FGameplayTag ())
```

[Разбор связанной реализации](symbols-0698.md#sym-697944)

<a id="sym-698098"></a>

## UGameFrameworkComponentManager::FActorFeatureRegisteredDelegate::Execute

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 474 · prototype

```
void UGameFrameworkComponentManager::FActorFeatureRegisteredDelegate::Execute(AActor * OwningActor,FName FeatureName,UObject * Implementer,FGameplayTag FeatureState)
```

[Разбор связанной реализации](symbols-0698.md#sym-697945)

Комментарий исходника

```
Call the appropriate native/bp delegate, this could invalidate this struct
```

<a id="sym-698099"></a>

## UGameFrameworkComponentManager::FActorFeatureRegisteredDelegate::IsBound

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 477 · function

```
bool UGameFrameworkComponentManager::FActorFeatureRegisteredDelegate::IsBound() const
```

AST · строки 477–480

```
479 Возвращает Delegate.IsBound() || BPDelegate.IsBound()
```

<a id="sym-698100"></a>

## UGameFrameworkComponentManager::FActorFeatureData::~FActorFeatureData

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 517 · prototype

```
UGameFrameworkComponentManager::FActorFeatureData::~FActorFeatureData()
```

[Разбор связанной реализации](symbols-0698.md#sym-697946)

Комментарий исходника

```
Properly clear delegate list
```

<a id="sym-698101"></a>

## UGameFrameworkComponentManager::FindFeatureStateStruct

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 533 · prototype

```
UE_API const FActorFeatureState * UGameFrameworkComponentManager::FindFeatureStateStruct(const FActorFeatureData * ActorStruct,FName FeatureName,FGameplayTag RequiredState=FGameplayTag ()) const
```

Комментарий исходника

```
Find an appropriate state struct if it exists
```

<a id="sym-698102"></a>

## UGameFrameworkComponentManager::ProcessFeatureStateChange

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 536 · prototype

```
UE_API void UGameFrameworkComponentManager::ProcessFeatureStateChange(AActor * Actor,const FActorFeatureState * StateChange)
```

[Разбор связанной реализации](symbols-0698.md#sym-697967)

Комментарий исходника

```
Add to queue for delegate processing
```

<a id="sym-698103"></a>

## UGameFrameworkComponentManager::CallFeatureStateDelegates

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 539 · prototype

```
UE_API void UGameFrameworkComponentManager::CallFeatureStateDelegates(AActor * Actor,FActorFeatureState StateChange)
```

[Разбор связанной реализации](symbols-0698.md#sym-697968)

Комментарий исходника

```
Call all delegates for a specific actor feature change
```

<a id="sym-698104"></a>

## UGameFrameworkComponentManager::CallDelegateForMatchingFeatures

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 542 · prototype

```
UE_API void UGameFrameworkComponentManager::CallDelegateForMatchingFeatures(AActor * Actor,FActorFeatureRegisteredDelegate & RegisteredDelegate)
```

[Разбор связанной реализации](symbols-0698.md#sym-697969)

Комментарий исходника

```
Call the specified delegate for all matching features on the actor, this should be passed a copy of the original delegate
```

<a id="sym-698105"></a>

## UGameFrameworkComponentManager::CallDelegateForMatchingActors

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 545 · prototype

```
UE_API void UGameFrameworkComponentManager::CallDelegateForMatchingActors(UClass * ActorClass,FActorFeatureRegisteredDelegate & RegisteredDelegate)
```

[Разбор связанной реализации](symbols-0698.md#sym-697970)

Комментарий исходника

```
Call the specified delegate for all matching actors and features, this should be passed a copy of the original delegate
```

<a id="sym-698106"></a>

## UGameFrameworkComponentManager::FindOrAddActorData

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 548 · prototype

```
UE_API FActorFeatureData & UGameFrameworkComponentManager::FindOrAddActorData(AActor * Actor)
```

[Разбор связанной реализации](symbols-0698.md#sym-697971)

Комментарий исходника

```
Gets or creates the actor struct
```

<a id="sym-698107"></a>

## UGameFrameworkComponentManager::RemoveActorFeatureDelegateFromList

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 551 · prototype

```
UE_API bool UGameFrameworkComponentManager::RemoveActorFeatureDelegateFromList(FActorFeatureDelegateList & DelegateList,FDelegateHandle & SearchHandle) const
```

[Разбор связанной реализации](symbols-0698.md#sym-697972)

Комментарий исходника

```
Try to removes delegate from list, returns true if it removed anything and clear handle if required
```

<a id="sym-698108"></a>

## UGameFrameworkComponentManager::RemoveActorFeatureDelegateFromList

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 552 · prototype

```
UE_API bool UGameFrameworkComponentManager::RemoveActorFeatureDelegateFromList(FActorFeatureDelegateList & DelegateList,FActorInitStateChangedBPDelegate SearchDelegate) const
```

[Разбор связанной реализации](symbols-0698.md#sym-697973)

<a id="sym-698109"></a>

## UGameFrameworkComponentManager::PruneUnboundDelegates

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkComponentManager.h, строка 555 · prototype

```
UE_API void UGameFrameworkComponentManager::PruneUnboundDelegates(TConstArrayView<UPackage * > Packages)
```

[Разбор связанной реализации](symbols-0698.md#sym-697974)

Комментарий исходника

```
Unregister all class feature change delegates in the relevant packages
```

<a id="sym-698110"></a>

## IGameFrameworkInitStateInterface::GetOwningActor

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 29 · prototype

```
UE_API AActor * IGameFrameworkInitStateInterface::GetOwningActor() const
```

[Разбор связанной реализации](symbols-0698.md#sym-697976)

Комментарий исходника

```
Returns the Actor this object is bound to, might be this object
```

<a id="sym-698111"></a>

## IGameFrameworkInitStateInterface::GetComponentManager

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 32 · prototype

```
UE_API UGameFrameworkComponentManager * IGameFrameworkInitStateInterface::GetComponentManager() const
```

[Разбор связанной реализации](symbols-0698.md#sym-697977)

Комментарий исходника

```
Gets the component manager corresponding to this object based on owning actor
```

<a id="sym-698112"></a>

## IGameFrameworkInitStateInterface::GetFeatureName

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 36 · function

```
FName IGameFrameworkInitStateInterface::GetFeatureName() const
```

AST · строки 36–36

```
36 Возвращает NAME_None
```

<a id="sym-698113"></a>

## IGameFrameworkInitStateInterface::GetInitState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 40 · prototype

```
UE_API FGameplayTag IGameFrameworkInitStateInterface::GetInitState() const
```

[Разбор связанной реализации](symbols-0698.md#sym-697978)

Комментарий исходника

```
Returns the current feature state of this object, the default behavior is to query the manager
```

<a id="sym-698114"></a>

## IGameFrameworkInitStateInterface::HasReachedInitState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 44 · prototype

```
UE_API bool IGameFrameworkInitStateInterface::HasReachedInitState(FGameplayTag DesiredState) const
```

[Разбор связанной реализации](symbols-0698.md#sym-697979)

Комментарий исходника

```
Checks the component manager to see if we have already reached the desired state or a later one
```

<a id="sym-698115"></a>

## IGameFrameworkInitStateInterface::CanChangeInitState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 47 · function

```
bool IGameFrameworkInitStateInterface::CanChangeInitState(UGameFrameworkComponentManager * Manager,FGameplayTag CurrentState,FGameplayTag DesiredState) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 47–47

```
47 Возвращает true
```

<a id="sym-698116"></a>

## IGameFrameworkInitStateInterface::HandleChangeInitState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 50 · function

```
void IGameFrameworkInitStateInterface::HandleChangeInitState(UGameFrameworkComponentManager * Manager,FGameplayTag CurrentState,FGameplayTag DesiredState)
```

AST · строки 50–50

```
50 Пустое тело функции.
```

<a id="sym-698117"></a>

## IGameFrameworkInitStateInterface::TryToChangeInitState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 53 · prototype

```
UE_API bool IGameFrameworkInitStateInterface::TryToChangeInitState(FGameplayTag DesiredState)
```

[Разбор связанной реализации](symbols-0698.md#sym-697980)

Комментарий исходника

```
Checks to see if a change is possible, then calls execute and notify
```

<a id="sym-698118"></a>

## IGameFrameworkInitStateInterface::ContinueInitStateChain

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 56 · prototype

```
UE_API FGameplayTag IGameFrameworkInitStateInterface::ContinueInitStateChain(const TArray<FGameplayTag> & InitStateChain)
```

[Разбор связанной реализации](symbols-0698.md#sym-697981)

Комментарий исходника

```
Tries to follow a chain of connected init states, will progress states in order and returns the final state reached
```

<a id="sym-698119"></a>

## IGameFrameworkInitStateInterface::CheckDefaultInitialization

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 59 · function

```
void IGameFrameworkInitStateInterface::CheckDefaultInitialization()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-698120"></a>

## IGameFrameworkInitStateInterface::CheckDefaultInitializationForImplementers

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 62 · prototype

```
UE_API void IGameFrameworkInitStateInterface::CheckDefaultInitializationForImplementers()
```

[Разбор связанной реализации](symbols-0698.md#sym-697982)

Комментарий исходника

```
This will call CheckDefaultInitialization on all other feature implementers using this interface, useful to update the state of any dependencies
```

<a id="sym-698121"></a>

## IGameFrameworkInitStateInterface::OnActorInitStateChanged

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 65 · function

```
void IGameFrameworkInitStateInterface::OnActorInitStateChanged(const FActorInitStateChangedParams & Params)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-698122"></a>

## IGameFrameworkInitStateInterface::BindOnActorInitStateChanged

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 68 · prototype

```
UE_API void IGameFrameworkInitStateInterface::BindOnActorInitStateChanged(FName FeatureName,FGameplayTag RequiredState,bool bCallIfReached)
```

[Разбор связанной реализации](symbols-0698.md#sym-697985)

Комментарий исходника

```
Call to bind the OnActorInitStateChanged function to the appropriate delegate on the component manager
```

<a id="sym-698123"></a>

## IGameFrameworkInitStateInterface::RegisterInitStateFeature

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 71 · prototype

```
UE_API void IGameFrameworkInitStateInterface::RegisterInitStateFeature()
```

[Разбор связанной реализации](symbols-0698.md#sym-697983)

Комментарий исходника

```
Call to register with the component manager during spawn if this is a game world
```

<a id="sym-698124"></a>

## IGameFrameworkInitStateInterface::UnregisterInitStateFeature

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 74 · prototype

```
UE_API void IGameFrameworkInitStateInterface::UnregisterInitStateFeature()
```

[Разбор связанной реализации](symbols-0698.md#sym-697984)

Комментарий исходника

```
Unregisters state and delegate binding with component manager
```

<a id="sym-698125"></a>

## IGameFrameworkInitStateInterface::RegisterAndCallForInitStateChange

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 78 · prototype

```
UE_API bool IGameFrameworkInitStateInterface::RegisterAndCallForInitStateChange(FGameplayTag RequiredState,FActorInitStateChangedBPDelegate Delegate,bool bCallImmediately=true)
```

[Разбор связанной реализации](symbols-0698.md#sym-697987)

Комментарий исходника

```
Binds a BP delegate to get called on a state change for this feature
```

<a id="sym-698126"></a>

## IGameFrameworkInitStateInterface::UnregisterInitStateDelegate

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 82 · prototype

```
UE_API bool IGameFrameworkInitStateInterface::UnregisterInitStateDelegate(FActorInitStateChangedBPDelegate Delegate)
```

[Разбор связанной реализации](symbols-0698.md#sym-697988)

Комментарий исходника

```
Unbinds a BP delegate from changes to this feature
```

<a id="sym-698127"></a>

## IGameFrameworkInitStateInterface::GetDebugState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameFrameworkInitStateInterface.h, строка 85 · prototype

```
UE_API FString IGameFrameworkInitStateInterface::GetDebugState() const
```

[Разбор связанной реализации](symbols-0698.md#sym-697989)

Комментарий исходника

```
Returns Current state and any additional debug information for the active state
```

<a id="sym-698128"></a>

## UGameStateComponent::UGameStateComponent

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameStateComponent.h, строка 22 · prototype

```
UE_API UGameStateComponent::UGameStateComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0698.md#sym-697990)

<a id="sym-698129"></a>

## UGameStateComponent::GetGameState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameStateComponent.h, строка 26 · function

```
T * UGameStateComponent::GetGameState() const
```

AST · строки 26–30

```
28 Операция — static_assert(TPointerIsConvertibleFromTo<T, AGameStateBase>::Value, "'T' template parameter to GetGameState must be derived from AGameStateBase");
29 Возвращает Cast<T>(GetOwner())
```

<a id="sym-698130"></a>

## UGameStateComponent::GetGameStateChecked

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameStateComponent.h, строка 33 · function

```
T * UGameStateComponent::GetGameStateChecked() const
```

AST · строки 33–37

```
35 Операция — static_assert(TPointerIsConvertibleFromTo<T, AGameStateBase>::Value, "'T' template parameter to GetGameStateChecked must be derived from AGameStateBase");
36 Возвращает CastChecked<T>(GetOwner())
```

<a id="sym-698131"></a>

## UGameStateComponent::GetGameMode

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameStateComponent.h, строка 45 · function

```
T * UGameStateComponent::GetGameMode() const
```

AST · строки 45–51

```
48 Операция — static_assert(TPointerIsConvertibleFromTo<T, AGameModeBase>::Value, "'T' template parameter to GetGameMode must be derived from AGameModeBase");
49 Объявляет — const UWorld* World = GetWorld();
50 Возвращает World ? World->GetAuthGameMode<T>() : nullptr
```

<a id="sym-698132"></a>

## UGameStateComponent::HandleMatchHasStarted

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameStateComponent.h, строка 60 · function

```
void UGameStateComponent::HandleMatchHasStarted()
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-698133"></a>

## UGameStateComponent::HandleMatchHasEnded

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/GameStateComponent.h, строка 63 · function

```
void UGameStateComponent::HandleMatchHasEnded()
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-698134"></a>

## UPawnComponent::UPawnComponent

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/PawnComponent.h, строка 23 · prototype

```
UE_API UPawnComponent::UPawnComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0698.md#sym-697991)

<a id="sym-698135"></a>

## UPawnComponent::GetPawn

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/PawnComponent.h, строка 27 · function

```
T * UPawnComponent::GetPawn() const
```

AST · строки 27–31

```
29 Операция — static_assert(TPointerIsConvertibleFromTo<T, APawn>::Value, "'T' template parameter to GetPawn must be derived from APawn");
30 Возвращает Cast<T>(GetOwner())
```

<a id="sym-698136"></a>

## UPawnComponent::GetPawnChecked

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/PawnComponent.h, строка 34 · function

```
T * UPawnComponent::GetPawnChecked() const
```

AST · строки 34–38

```
36 Операция — static_assert(TPointerIsConvertibleFromTo<T, APawn>::Value, "'T' template parameter to GetPawnChecked must be derived from APawn");
37 Возвращает CastChecked<T>(GetOwner())
```

<a id="sym-698137"></a>

## UPawnComponent::GetPlayerState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/PawnComponent.h, строка 46 · function

```
T * UPawnComponent::GetPlayerState() const
```

AST · строки 46–50

```
48 Операция — static_assert(TPointerIsConvertibleFromTo<T, APlayerState>::Value, "'T' template parameter to GetPlayerState must be derived from APlayerState");
49 Возвращает GetPawnChecked<APawn>()->GetPlayerState<T>()
```

<a id="sym-698138"></a>

## UPawnComponent::GetController

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/PawnComponent.h, строка 54 · function

```
T * UPawnComponent::GetController() const
```

AST · строки 54–58

```
56 Операция — static_assert(TPointerIsConvertibleFromTo<T, AController>::Value, "'T' template parameter to GetController must be derived from AController");
57 Возвращает GetPawnChecked<APawn>()->GetController<T>()
```

<a id="sym-698139"></a>

## UPlayerStateComponent::UPlayerStateComponent

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/PlayerStateComponent.h, строка 23 · prototype

```
UE_API UPlayerStateComponent::UPlayerStateComponent(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0698.md#sym-697992)

<a id="sym-698140"></a>

## UPlayerStateComponent::GetPlayerState

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/PlayerStateComponent.h, строка 27 · function

```
T * UPlayerStateComponent::GetPlayerState() const
```

AST · строки 27–31

```
29 Операция — static_assert(TPointerIsConvertibleFromTo<T, APlayerState>::Value, "'T' template parameter to GetPlayerState must be derived from APlayerState");
30 Возвращает Cast<T>(GetOwner())
```

<a id="sym-698141"></a>

## UPlayerStateComponent::GetPlayerStateChecked

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/PlayerStateComponent.h, строка 34 · function

```
T * UPlayerStateComponent::GetPlayerStateChecked() const
```

AST · строки 34–38

```
36 Операция — static_assert(TPointerIsConvertibleFromTo<T, APlayerState>::Value, "'T' template parameter to GetPlayerStateChecked must be derived from APlayerState");
37 Возвращает CastChecked<T>(GetOwner())
```

<a id="sym-698142"></a>

## UPlayerStateComponent::GetPawn

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/PlayerStateComponent.h, строка 46 · function

```
T * UPlayerStateComponent::GetPawn() const
```

AST · строки 46–50

```
48 Операция — static_assert(TPointerIsConvertibleFromTo<T, APawn>::Value, "'T' template parameter to GetPawn must be derived from APawn");
49 Возвращает GetPlayerStateChecked<APlayerState>()->GetPawn<T>()
```

<a id="sym-698143"></a>

## UPlayerStateComponent::Reset

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/PlayerStateComponent.h, строка 59 · function

```
void UPlayerStateComponent::Reset()
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-698144"></a>

## UPlayerStateComponent::CopyProperties

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/Components/PlayerStateComponent.h, строка 62 · function

```
void UPlayerStateComponent::CopyProperties(UPlayerStateComponent * TargetPlayerStateComponent)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-698145"></a>

## IModularGameplayModule::Get

Plugins/Runtime/ModularGameplay/Source/ModularGameplay/Public/ModularGameplayModule.h, строка 10 · function

```
IModularGameplayModule & IModularGameplayModule::Get()
```

Границы Ctags · строки 10–13

```
12 Возвращает FModuleManager::LoadModuleChecked<IModularGameplayModule>("ModularGameplay")
```

<a id="sym-698146"></a>

## UE::CameraViewportClient::__anon48627ef00111::CalculateProjectionData

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Camera/CameraViewportClient.cpp, строка 25 · function

```
void UE::CameraViewportClient::__anon48627ef00111::CalculateProjectionData(const FViewport & Viewport,const UCameraComponent & Camera,FSceneViewProjectionData & OutProjectionData)
```

AST · строки 25–64

```
27 Объявляет — const FTransform CameraTransform = Camera.GetComponentTransform();
28 Записывает в OutProjectionData.ViewOrigin значение CameraTransform.GetLocation()
30 Объявляет — FIntPoint ViewportSize = Viewport.GetSizeXY();
31 Вызывает OutProjectionData.SetViewRectangle(FIntRect(0, 0, ViewportSize.X, ViewportSize.Y))
33 Записывает в OutProjectionData.ViewRotationMatrix значение FInverseRotationMatrix(CameraTransform.Rotator()) * FMatrix( FPlane(0, 0, 1, 0), FPlane(1, 0, 0, 0), FPlane(0, 1, 0, 0), FPlane(0, 0, 0, 1))
38 Объявляет — const float MinZ = GNearClippingPlane;
39 Объявляет — const float MaxZ = MinZ;
41 Объявляет — float XAxisMultiplier;
42 Объявляет — float YAxisMultiplier;
43 Объявляет — const EAspectRatioAxisConstraint FovType = Camera.bOverrideAspectRatioAxisConstraint ? Camera.AspectRatioAxisConstraint : GetDefault<ULocalPlayer>()->AspectRatioAxisConstraint;
46 Объявляет — const bool bMaintainXFOV = (ViewportSize.X > ViewportSize.Y && FovType == AspectRatio_MajorAxisFOV) || FovType == AspectRatio_MaintainXFOV;
47 Объявляет — const float ViewportAspectRatio = FMath::Max(1.0f, static_cast<float>(ViewportSize.X)) / FMath::Max(1.0f, static_cast<float>(ViewportSize.Y));
48 Объявляет — float MatrixFov;
49 Если (bMaintainXFOV)
51   Записывает в XAxisMultiplier значение 1.0f
52   Записывает в YAxisMultiplier значение ViewportAspectRatio
53   Записывает в MatrixFov значение FMath::Max(0.001f, Camera.FieldOfView) * UE_PI / 360.0f
55 Иначе
57   Записывает в XAxisMultiplier значение 1 / ViewportAspectRatio
58   Записывает в YAxisMultiplier значение 1.0f
59   Объявляет — const float HalfXFov = FMath::DegreesToRadians(FMath::Max(0.001f, Camera.FieldOfView) / 2.f);
60   Объявляет — const float HalfYFov = FMath::Atan(FMath::Tan(HalfXFov) / FMath::Max(0.001f, Camera.AspectRatio));
61   Записывает в MatrixFov значение HalfYFov
63 Записывает в OutProjectionData.ProjectionMatrix значение FReversedZPerspectiveMatrix(MatrixFov, MatrixFov, XAxisMultiplier, YAxisMultiplier, MinZ, MaxZ)
```

<a id="sym-698147"></a>

## UE::CameraViewportClient::__anon48627ef00111::BuildViewFamily

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Camera/CameraViewportClient.cpp, строка 66 · function

```
TUniquePtr<FSceneViewFamilyContext> UE::CameraViewportClient::__anon48627ef00111::BuildViewFamily(const FViewport & Viewport,FSceneViewStateReference & ViewState,const UWorld & World,const UCameraComponent & Camera)
```

AST · строки 66–97

```
68 Объявляет — TUniquePtr<FSceneViewFamilyContext> ViewFamily = MakeGameplayViewFamily(Viewport, World);
70 Объявляет — FSceneViewInitOptions ViewInitOptions;
72 Объявляет — const AWorldSettings* const WorldSettings = World.GetWorldSettings();
73 Если (WorldSettings)
75   Записывает в ViewInitOptions.WorldToMetersScale значение WorldSettings->WorldToMeters
78 Вызывает CalculateProjectionData(Viewport, Camera, ViewInitOptions)
80 Записывает в ViewInitOptions.ViewFamily значение ViewFamily.Get()
81 Записывает в ViewInitOptions.SceneViewStateInterface значение ViewState.GetReference()
83 Записывает в ViewInitOptions.BackgroundColor значение FLinearColor::Black
84 Записывает в ViewInitOptions.FOV значение Camera.FieldOfView
86 Объявляет — const FTransform CameraTransform = Camera.GetComponentTransform();
87 Объявляет — FSceneView* View = new FSceneView(ViewInitOptions);
88 Записывает в View->ViewLocation значение CameraTransform.GetLocation()
89 Записывает в View->ViewRotation значение CameraTransform.Rotator()
90 Вызывает ViewFamily->Views.Add(View)
92 Вызывает View->StartFinalPostprocessSettings(View->ViewLocation)
93 Вызывает View->OverridePostProcessSettings(Camera.PostProcessSettings, Camera.PostProcessBlendWeight)
94 Вызывает View->EndFinalPostprocessSettings(ViewInitOptions)
96 Возвращает ViewFamily
```

<a id="sym-698148"></a>

## UE::FCameraViewportClient::FCameraViewportClient

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Camera/CameraViewportClient.cpp, строка 103 · function

```
UE::FCameraViewportClient::FCameraViewportClient(const UCameraComponent & InCameraComponent,ETouchEventFamilies InEnabledTouchEventFamilies,ECollisionChannel InTouchTraceChannel,float InTouchTraceDistance)
```

AST · строки 103–113

```
108 Инициализирует — : Camera(&InCameraComponent) , EnabledTouchEventFamilies(InEnabledTouchEventFamilies) , TouchTraceChannel(InTouchTraceChannel) , TouchTraceDistance(InTouchTraceDistance)
112 Пустое тело функции.
```

<a id="sym-698149"></a>

## UE::FCameraViewportClient::GetWorld

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Camera/CameraViewportClient.cpp, строка 115 · function

```
UWorld * UE::FCameraViewportClient::GetWorld() const
```

AST · строки 115–120

```
117 Возвращает Camera.IsValid() ? Camera->GetWorld() : nullptr
```

<a id="sym-698150"></a>

## UE::FCameraViewportClient::AddReferencedObjects

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Camera/CameraViewportClient.cpp, строка 122 · function

```
void UE::FCameraViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 122–129

```
124 Объявляет — FSceneViewStateInterface* Ref = ViewState.GetReference();
125 Если (Ref)
127   Вызывает Ref->AddReferencedObjects(Collector)
```

<a id="sym-698151"></a>

## UE::FCameraViewportClient::GetReferencerName

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Camera/CameraViewportClient.cpp, строка 131 · function

```
FString UE::FCameraViewportClient::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FCameraViewportClient". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает TEXT("FCameraViewportClient")
```

<a id="sym-698152"></a>

## UE::FCameraViewportClient::CalculateProjectionData

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Camera/CameraViewportClient.cpp, строка 136 · function

```
void UE::FCameraViewportClient::CalculateProjectionData(const FViewport & Viewport,FSceneViewProjectionData & OutProjectionData) const
```

AST · строки 136–144

```
138 Если (!Camera.IsValid())
140   Завершает вызов без значения
143 Вызывает CameraViewportClient::CalculateProjectionData(Viewport, *Camera, OutProjectionData)
```

<a id="sym-698153"></a>

## UE::FCameraViewportClient::Draw

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Camera/CameraViewportClient.cpp, строка 146 · function

```
void UE::FCameraViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

AST · строки 146–170

```
148 Объявляет — using namespace CameraViewportClient;
149 Объявляет — using namespace UE::Engine;
151 Вызывает check(Viewport)
152 Вызывает check(Canvas)
153 Объявляет — UWorld* World = GetWorld();
154 Если (!World)
156   Завершает вызов без значения
160 Если (ViewStateWorld != World)
162   Вызывает ViewState.Destroy()
163   Вызывает ViewState.Allocate(World->GetFeatureLevel())
164   Записывает в ViewStateWorld значение World
167 Объявляет — TUniquePtr<FSceneViewFamilyContext> ViewFamily = BuildViewFamily(*Viewport, ViewState, *World, *Camera);
168 Вызывает AddStreamingViewInfo(*World, *ViewFamily->Views[0])
169 Вызывает TryRenderViewFamily(*ViewFamily, *Canvas)
```

<a id="sym-698154"></a>

## UE::FCameraViewportClient::InputTouch

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Camera/CameraViewportClient.cpp, строка 172 · function

```
bool UE::FCameraViewportClient::InputTouch(FViewport * const Viewport,const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint64 Timestamp)
```

AST · строки 172–194

```
175 Объявляет — UWorld* const World = GetWorld();
176 Если (!World || !Viewport || !Camera.IsValid())
178   Возвращает false
181 Объявляет — FSceneViewProjectionData ProjectionData;
182 Вызывает CalculateProjectionData(*Viewport, ProjectionData)
184 Объявляет — FHitResult HitResult;
185 Объявляет — const FCollisionQueryParams QueryParams(SCENE_QUERY_STAT(CameraViewportTouch), /*bTraceComplex=*/ true);
186 Объявляет — const bool bHit = World->LineTraceFromScreenProjection(HitResult, ProjectionData, TouchLocation, TouchTraceChannel, QueryParams, TouchTraceDistance);
188 Вызывает UPrimitiveComponent::DispatchTouchHitResult( TouchId, Type, HitResult, bHit, /*Controller=*/ nullptr, EnabledTouchEventFamilies, TouchedPrimitives)
193 Возвращает true
```

<a id="sym-698155"></a>

## USceneViewport::USceneViewport

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Components/SceneViewportWidget.cpp, строка 20 · function

```
USceneViewport::USceneViewport(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–30

```
21 Инициализирует — : Super(ObjectInitializer) , bRenderDirectlyToWindow(false) , bEnableGammaCorrection(true) , bReverseGammaCorrection(false) , bEnableBlending(false) , bPreMultipliedAlpha(true) , bIgnoreTextureAlpha(true)
29 Записывает в bIsVariable значение true
```

<a id="sym-698156"></a>

## USceneViewport::GetInnerGameInstance

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Components/SceneViewportWidget.cpp, строка 32 · function

```
UGameInstance * USceneViewport::GetInnerGameInstance() const
```

AST · строки 32–35

```
34 Возвращает GameInstanceAssembly.IsValid() ? GameInstanceAssembly->GetGameInstance() : nullptr
```

<a id="sym-698157"></a>

## USceneViewport::ReleaseSlateResources

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Components/SceneViewportWidget.cpp, строка 37 · function

```
void USceneViewport::ReleaseSlateResources(bool bReleaseChildren)
```

AST · строки 37–46

```
39 Вызывает Super::ReleaseSlateResources(bReleaseChildren)
41 Если (GEngine && SceneViewport.IsValid())
43   Вызывает GEngine->UnregisterViewport(SceneViewport.ToSharedRef())
45 Вызывает ViewportWidget.Reset()
```

<a id="sym-698158"></a>

## USceneViewport::BeginDestroy

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Components/SceneViewportWidget.cpp, строка 48 · function

```
void USceneViewport::BeginDestroy()
```

AST · строки 48–54

```
50 Вызывает Unbind()
51 Вызывает GameInstanceAssembly.Reset()
52 Вызывает Client.Reset()
53 Вызывает Super::BeginDestroy()
```

<a id="sym-698159"></a>

## USceneViewport::RebuildWidget

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Components/SceneViewportWidget.cpp, строка 56 · function

```
TSharedRef<SWidget> USceneViewport::RebuildWidget()
```

AST · строки 56–96

```
58 Объявляет — using namespace UE::Engine;
60 Если (IsDesignTime())
62   Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("Viewport", "Viewport")) ]
71 Если (!Client.IsValid() && !AutoLoadWorldAsset.IsNull())
73   Если (!GameInstanceAssembly.IsValid())
75     Записывает в GameInstanceAssembly значение FAuxiliaryGameInstance::MakeUnique(AutoLoadWorldAsset)
77   Если (UGameInstance* GameInstance = GameInstanceAssembly->GetGameInstance())
79     Записывает в Client значение GameInstance->GetGameViewportClient()
80     Вызывает Bind()
84 Записывает в ViewportWidget значение SNew(SViewport) .ShowEffectWhenDisabled(false) // Editor-specific behavior .RenderDirectlyToWindow(bRenderDirectlyToWindow) .EnableGammaCorrection(bEnableGammaCorrection) .ReverseGammaCorrection(bReverseGammaCorrection) .EnableBlending(bEnableBlending) .PreMultipliedAlpha(bPreMultipliedAlpha) .IgnoreTextureAlpha(bIgnoreTextureAlpha)
93 Вызывает Bind()
95 Возвращает ViewportWidget.ToSharedRef()
```

<a id="sym-698160"></a>

## USceneViewport::GetPaletteCategory

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Components/SceneViewportWidget.cpp, строка 100 · function

```
const FText USceneViewport::GetPaletteCategory()
```

Возвращает результат LOCTEXT с аргументами "Primitive", "Primitive". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 100–103

```
102 Возвращает LOCTEXT("Primitive", "Primitive")
```

<a id="sym-698161"></a>

## USceneViewport::ShowGame

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Components/SceneViewportWidget.cpp, строка 107 · function

```
void USceneViewport::ShowGame(const TSoftObjectPtr<UWorld> & Asset)
```

AST · строки 107–121

```
109 Объявляет — using namespace UE::Engine;
111 Объявляет — TUniquePtr<FAuxiliaryGameInstance> NewAssembly = FAuxiliaryGameInstance::MakeUnique(Asset);
112 Объявляет — UGameInstance* GameInstance = NewAssembly->GetGameInstance();
113 Если (!GameInstance)
115   Завершает вызов без значения
118 Записывает в GameInstanceAssembly значение MoveTemp(NewAssembly)
119 Записывает в Client значение GameInstance->GetGameViewportClient()
120 Вызывает Bind()
```

<a id="sym-698162"></a>

## USceneViewport::ShowCamera

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Components/SceneViewportWidget.cpp, строка 123 · function

```
void USceneViewport::ShowCamera(const UCameraComponent & Camera)
```

AST · строки 123–127

```
125 Записывает в Client значение MakeShared<UE::FCameraViewportClient>(Camera)
126 Вызывает Bind()
```

<a id="sym-698163"></a>

## USceneViewport::ShowPlayer

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Components/SceneViewportWidget.cpp, строка 129 · function

```
void USceneViewport::ShowPlayer(ULocalPlayer & Player)
```

AST · строки 129–136

```
131 Объявляет — using namespace UE::Engine;
133 Объявляет — UPlayerViewportClient* const PlayerClient = UPlayerViewportClient::Create(Player, this);
134 Записывает в Client значение PlayerClient
135 Вызывает Bind()
```

<a id="sym-698164"></a>

## USceneViewport::Unbind

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Components/SceneViewportWidget.cpp, строка 138 · function

```
void USceneViewport::Unbind()
```

AST · строки 138–145

```
140 Если (GEngine && SceneViewport.IsValid())
142   Вызывает GEngine->UnregisterViewport(SceneViewport.ToSharedRef())
144 Вызывает SceneViewport.Reset()
```

<a id="sym-698165"></a>

## USceneViewport::Bind

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Components/SceneViewportWidget.cpp, строка 147 · function

```
void USceneViewport::Bind()
```

AST · строки 147–161

```
149 Вызывает Unbind()
151 Если (!ViewportWidget.IsValid() || !Client.IsValid())
153   Завершает вызов без значения
156 Записывает в SceneViewport значение FSceneViewport::Create(Client, ViewportWidget)
157 Если (LIKELY(GEngine))
159   Вызывает GEngine->RegisterViewport(SceneViewport.ToSharedRef())
```

<a id="sym-698166"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameInstance.cpp, строка 18 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAuxiliaryGame,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-698167"></a>

## UE::Engine::FAuxiliaryGameInstance::MakeUnique

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameInstance.cpp, строка 23 · function

```
TUniquePtr<FAuxiliaryGameInstance> UE::Engine::FAuxiliaryGameInstance::MakeUnique(const TSoftObjectPtr<UWorld> & Asset)
```

AST · строки 23–26

```
25 Возвращает TUniquePtr<FAuxiliaryGameInstance>(Make(Asset))
```

<a id="sym-698168"></a>

## UE::Engine::FAuxiliaryGameInstance::MakeShared

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameInstance.cpp, строка 28 · function

```
TSharedPtr<FAuxiliaryGameInstance> UE::Engine::FAuxiliaryGameInstance::MakeShared(const TSoftObjectPtr<UWorld> & Asset)
```

AST · строки 28–31

```
30 Возвращает MakeShareable(Make(Asset))
```

<a id="sym-698169"></a>

## UE::Engine::FAuxiliaryGameInstance::Make

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameInstance.cpp, строка 33 · function

```
FAuxiliaryGameInstance * UE::Engine::FAuxiliaryGameInstance::Make(const TSoftObjectPtr<UWorld> & Asset)
```

AST с фрагментами · строки 33–99

```
35 Вызывает check(IsInGameThread())
36 Если (!GEngine)
38   Вызывает UE_LOGF(LogAuxiliaryGame, Error, "Cannot create additional world before the engine is initialized.")
39   Возвращает nullptr
42 Ветка препроцессора — #if WITH_EDITOR
43   Если (GEngine->IsEditor())
45     Объявляет — UEditorEngine* EditorEngine = CastChecked<UEditorEngine>(GEngine);
46     Если (!EditorEngine->IsPlayingSessionInEditor())
48       Вызывает UE_LOGF(LogAuxiliaryGame, Error, "Cannot load additional world outside of PIE.")
49       Возвращает nullptr
54 Объявляет — const FSoftClassPath GameInstanceClassName = GetDefault<UGameMapsSettings>()->GameInstanceClass;
55 Объявляет — const UClass* GameInstanceClass = GameInstanceClassName.TryLoadClass<UGameInstance>();
56 Если (!GameInstanceClass)
58   Записывает в GameInstanceClass значение UGameInstance::StaticClass()
60 Объявляет — const TStrongObjectPtr<UGameInstance> GameInstance = TStrongObjectPtr(NewObject<UGameInstance>(GEngine, GameInstanceClass));
61 Если (!GameInstance)
63   Вызывает UE_LOGF(LogAuxiliaryGame, Error, "Failed to create GameInstance")
64   Возвращает nullptr
67 Вызывает GameInstance->InitializeStandalone()
69 Ветка препроцессора — #if WITH_EDITOR
70   Если (GEngine->IsEditor())
73     Объявляет — FWorldContext* Context = GameInstance->GetWorldContext();
74     Записывает в Context->WorldType значение EWorldType::PIE
78     Объявляет — static int32 NextAdditionalPIEIndex = -2;
79     Если (++NextAdditionalPIEIndex < 0)
82       Записывает в NextAdditionalPIEIndex значение MAX_PIE_INSTANCES + 1
84     Записывает в Context->PIEInstance значение NextAdditionalPIEIndex
89 Объявляет — FString Error;
90 Объявляет — FURL URL(nullptr, *Asset.GetLongPackageName(), TRAVEL_Absolute);
91 Если (!GEngine->LoadMap(*GameInstance->GetWorldContext(), URL, nullptr, Error))
93   Вызывает UE_LOGF(LogAuxiliaryGame, Error, "Failed to browse to world: %ls", *Error)
97 Объявляет — FAuxiliaryGameInstance* Instance = new FAuxiliaryGameInstance(*GameInstance);
98 Возвращает Instance
```

<a id="sym-698170"></a>

## UE::Engine::FAuxiliaryGameInstance::FAuxiliaryGameInstance

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameInstance.cpp, строка 101 · function

```
UE::Engine::FAuxiliaryGameInstance::FAuxiliaryGameInstance(UGameInstance & InGameInstance)
```

AST · строки 101–137

```
102 Инициализирует — : GameInstance(&InGameInstance)
104 Ветка препроцессора — #if WITH_EDITOR
105   Если (GEditor)
107     Записывает в EndPIEHandle значение FEditorDelegates::EndPIE.AddLambda([this](const bool /*bIsSimulating*/) { Teardown(); })
115 Объявляет — UClass* ViewportClientClass = GetDefault<UModularViewportsSettings>()->AuxiliaryGameInstanceClass;
116 Если (!ViewportClientClass)
118   Записывает в ViewportClientClass значение UAuxiliaryGameViewportClient::StaticClass()
120 Объявляет — UGameViewportClient& Client = *NewObject<UGameViewportClient>(GEngine, ViewportClientClass);
121 Вызывает Client.Init(*InGameInstance.GetWorldContext(), &InGameInstance)
123 Ветка препроцессора — #if WITH_EDITOR
124   Если (GEngine->IsEditor())
126     Записывает в Client.bIsPlayInEditorViewport значение true
129 Записывает в InGameInstance.GetWorldContext()->GameViewport значение &Client
131 Объявляет — FString Error;
132 Объявляет — ULocalPlayer* LocalPlayer = Client.SetupInitialLocalPlayer(Error);
133 Если (!LocalPlayer)
135   Вызывает UE_LOGF(LogAuxiliaryGame, Error, "Failed to create LocalPlayer for world: %ls", *Error)
```

<a id="sym-698171"></a>

## UE::Engine::FAuxiliaryGameInstance::FAuxiliaryGameInstance::__anonc7d1ea7c0102

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameInstance.cpp, строка 108 · function

```
UE::Engine::FAuxiliaryGameInstance::FAuxiliaryGameInstance::__anonc7d1ea7c0102(const bool )
```

Лямбда AST · строки 108–110

```
107 Захват лямбды — [this]
109 Вызывает Teardown()
```

<a id="sym-698172"></a>

## UE::Engine::FAuxiliaryGameInstance::~FAuxiliaryGameInstance

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameInstance.cpp, строка 139 · function

```
UE::Engine::FAuxiliaryGameInstance::~FAuxiliaryGameInstance()
```

AST · строки 139–149

```
141 Ветка препроцессора — #if WITH_EDITOR
142   Если (EndPIEHandle.IsValid() && GEditor)
144     Вызывает FEditorDelegates::EndPIE.Remove(EndPIEHandle)
146   Вызывает EndPIEHandle.Reset()
148 Вызывает Teardown()
```

<a id="sym-698173"></a>

## UE::Engine::FAuxiliaryGameInstance::Teardown

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameInstance.cpp, строка 151 · function

```
void UE::Engine::FAuxiliaryGameInstance::Teardown()
```

AST · строки 151–197

```
153 Если (!GameInstance.IsValid())
155   Завершает вызов без значения
158 Объявляет — UWorld* World = GameInstance->GetWorld();
161 Если (!World || World->bIsTearingDown)
163   Вызывает GameInstance.Reset()
164   Завершает вызов без значения
167 Если (GameInstance->GetWorldContext() && GameInstance->GetWorldContext()->OwningGameInstance)
169   Цикл — for (auto It = GameInstance->GetLocalPlayerIterator(); It; ++It)
171     Объявляет — ULocalPlayer* Player = *It;
172     Если (Player->PlayerController && Player->PlayerController->GetWorld() == World)
174       Если (Player->PlayerController->GetPawn())
176         Вызывает World->DestroyActor(Player->PlayerController->GetPawn(), true)
178       Вызывает World->DestroyActor(Player->PlayerController, true)
179       Записывает в Player->PlayerController значение nullptr
181     Вызывает Player->CleanupViewState()
185 Вызывает World->BeginTearingDown()
186 Вызывает World->EndPlay(EEndPlayReason::RemovedFromWorld)
187 Вызывает World->CleanupWorld()
188 Вызывает World->RemoveFromRoot()
189 Вызывает GameInstance->Shutdown()
191 Если (GEngine)
193   Вызывает GEngine->DestroyWorldContext(World)
196 Вызывает GameInstance.Reset()
```

<a id="sym-698174"></a>

## UAuxiliaryGameInstance::Make

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameInstanceObject.cpp, строка 7 · function

```
UAuxiliaryGameInstance * UAuxiliaryGameInstance::Make(const TSoftObjectPtr<UWorld> & Asset)
```

AST · строки 7–19

```
11 Объявляет — TUniquePtr<UE::Engine::FAuxiliaryGameInstance> Inner = UE::Engine::FAuxiliaryGameInstance::MakeUnique(Asset);
12 Если (!Inner)
14   Возвращает nullptr
16 Объявляет — UAuxiliaryGameInstance* Wrapper = NewObject<UAuxiliaryGameInstance>(GetTransientPackage());
17 Записывает в Wrapper->Inner значение MoveTemp(Inner)
18 Возвращает Wrapper
```

<a id="sym-698175"></a>

## UAuxiliaryGameInstance::GetGameInstance

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameInstanceObject.cpp, строка 21 · function

```
UGameInstance * UAuxiliaryGameInstance::GetGameInstance() const
```

AST · строки 21–24

```
23 Возвращает Inner ? Inner->GetGameInstance() : nullptr
```

<a id="sym-698176"></a>

## UAuxiliaryGameInstance::GetWorld

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameInstanceObject.cpp, строка 26 · function

```
UWorld * UAuxiliaryGameInstance::GetWorld() const
```

AST · строки 26–29

```
28 Возвращает Inner ? Inner->GetWorld() : nullptr
```

<a id="sym-698177"></a>

## UAuxiliaryGameInstance::BeginDestroy

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameInstanceObject.cpp, строка 31 · function

```
void UAuxiliaryGameInstance::BeginDestroy()
```

AST · строки 31–35

```
33 Вызывает Inner.Reset()
34 Вызывает Super::BeginDestroy()
```

<a id="sym-698178"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameViewportClient.cpp, строка 9 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogAuxiliaryGameViewport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-698179"></a>

## UAuxiliaryGameViewportClient::AddAssociation

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/Engine/AuxiliaryGameViewportClient.cpp, строка 11 · function

```
void UAuxiliaryGameViewportClient::AddAssociation(FViewport & InViewport)
```

AST · строки 11–45

```
13 Вызывает Super::AddAssociation(InViewport)
15 Объявляет — UGameInstance* OwningGameInstance = GetGameInstance();
16 Если (!OwningGameInstance)
18   Вызывает UE_LOGF(LogAuxiliaryGameViewport, Warning, "Game Viewport Client has no Game Instance.  The viewport will not be able to draw anything.")
19   Завершает вызов без значения
24 Если (FWorldContext* WorldContext = OwningGameInstance->GetWorldContext())
26   Записывает в WorldContext->GameViewport значение this
29 Объявляет — FString Error;
30 Объявляет — ULocalPlayer* LocalPlayer = OwningGameInstance->GetFirstGamePlayer();
31 Если (!LocalPlayer)
33   Записывает в LocalPlayer значение SetupInitialLocalPlayer(Error)
35 Если (!LocalPlayer)
37   Вызывает UE_LOGF(LogAuxiliaryGameViewport, Error, "Failed to create LocalPlayer for world: %ls", *Error)
38   Завершает вызов без значения
41 Если (!LocalPlayer->SpawnPlayActor(OwningGameInstance->GetWorldContext()->LastURL.ToString(), Error, OwningGameInstance->GetWorld()))
43   Вызывает UE_LOGF(LogAuxiliaryGameViewport, Error, "Couldn't spawn player actors: %ls", *Error)
```

<a id="sym-698180"></a>

## UE::Private::PlayerViewportClient::__anone44e4e330111::BuildViewFamily

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 26 · function

```
TUniquePtr<FSceneViewFamilyContext> UE::Private::PlayerViewportClient::__anone44e4e330111::BuildViewFamily(FViewport & Viewport,ULocalPlayer & Player,UWorld & World)
```

AST · строки 26–44

```
28 Объявляет — using namespace UE::Engine;
30 Объявляет — TUniquePtr<FSceneViewFamilyContext> ViewFamily = MakeGameplayViewFamily(Viewport, World);
32 Объявляет — FVector ViewLocation;
33 Объявляет — FRotator ViewRotation;
34 Объявляет — FSceneView* View = Player.CalcSceneView(ViewFamily.Get(), ViewLocation, ViewRotation, &Viewport);
36 Если (!View)
38   Возвращает nullptr
41 Записывает в Player.LastViewLocation значение ViewLocation
43 Возвращает ViewFamily
```

<a id="sym-698181"></a>

## UE::Private::PlayerViewportClient::__anone44e4e330111::IsDeviceFromDifferentUser

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 49 · function

```
bool UE::Private::PlayerViewportClient::__anone44e4e330111::IsDeviceFromDifferentUser(const ULocalPlayer & Player,FInputDeviceId DeviceId)
```

AST · строки 49–59

```
51 Объявляет — IPlatformInputDeviceMapper& DeviceMapper = IPlatformInputDeviceMapper::Get();
52 Объявляет — const FPlatformUserId DeviceUser = DeviceMapper.GetUserForInputDevice(DeviceId);
53 Если (!DeviceUser.IsValid())
55   Возвращает false
58 Возвращает DeviceUser != Player.GetPlatformUserId()
```

<a id="sym-698182"></a>

## UE::Engine::UPlayerViewportClient::UPlayerViewportClient

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 67 · function

```
UE::Engine::UPlayerViewportClient::UPlayerViewportClient(const FObjectInitializer & ObjectInitializer)
```

AST · строки 67–75

```
68 Инициализирует — : Super(ObjectInitializer)
70 Если (!HasAnyFlags(RF_ClassDefaultObject | RF_ArchetypeObject))
72   Вызывает ensureMsgf(bConstructingViaCreate, TEXT("UPlayerViewportClient must be constructed via UPlayerViewportClient::Create()."))
```

<a id="sym-698183"></a>

## UE::Engine::UPlayerViewportClient::Create

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 77 · function

```
UPlayerViewportClient * UE::Engine::UPlayerViewportClient::Create(ULocalPlayer & InPlayer,UObject * Outer)
```

AST · строки 77–103

```
79 Если (UScriptViewportClient* const Existing = InPlayer.GetViewportClient(); !ensureMsgf(Existing == InPlayer.ViewportClient.Get(), TEXT("ULocalPlayer %s already has an exclusive viewport client %s; PlayerInput requires a 1:1 viewport:player relationship."), *InPlayer.GetName(), *Existing->GetName()))
84   Возвращает nullptr
87 Объявляет — UPlayerViewportClient* PlayerClient;
89 Объявляет — TGuardValue ConstructionGuard(bConstructingViaCreate, true);
90 Записывает в PlayerClient значение Outer ? NewObject<UPlayerViewportClient>(Outer) : NewObject<UPlayerViewportClient>()
95 Записывает в PlayerClient->Player значение &InPlayer
97 Записывает в InPlayer.Origin значение FVector2D::ZeroVector
98 Записывает в InPlayer.Size значение FVector2D(1.0, 1.0)
100 Вызывает InPlayer.OverrideViewportClient(PlayerClient)
102 Возвращает PlayerClient
```

<a id="sym-698184"></a>

## UE::Engine::UPlayerViewportClient::BeginDestroy

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 105 · function

```
void UE::Engine::UPlayerViewportClient::BeginDestroy()
```

AST · строки 105–116

```
107 Если (ULocalPlayer* const PlayerPtr = Player.Get())
109   Если (PlayerPtr->GetViewportClient() == this)
111     Вызывает PlayerPtr->OverrideViewportClient(nullptr)
115 Вызывает Super::BeginDestroy()
```

<a id="sym-698185"></a>

## UE::Engine::UPlayerViewportClient::GetWorld

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 118 · function

```
UWorld * UE::Engine::UPlayerViewportClient::GetWorld() const
```

AST · строки 118–131

```
120 Объявляет — ULocalPlayer* PlayerPtr = Player.Get();
121 Если (PlayerPtr)
123   Объявляет — APlayerController* Controller = PlayerPtr->PlayerController;
124   Если (IsValid(Controller))
126     Возвращает Controller->GetWorld()
128   Возвращает PlayerPtr->ViewportClient ? PlayerPtr->ViewportClient->GetWorld() : nullptr
130 Возвращает nullptr
```

<a id="sym-698186"></a>

## UE::Engine::UPlayerViewportClient::Draw

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 133 · function

```
void UE::Engine::UPlayerViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

AST · строки 133–170

```
135 Вызывает check(Viewport)
136 Вызывает check(Canvas)
138 Объявляет — ULocalPlayer* PlayerPtr = Player.Get();
139 Если (!PlayerPtr)
141   Завершает вызов без значения
143 Объявляет — APlayerController* Controller = PlayerPtr->PlayerController;
144 Если (!Controller)
146   Завершает вызов без значения
148 Объявляет — UWorld* World = Controller->GetWorld();
149 Если (!World)
151   Завершает вызов без значения
154 Если (const TUniquePtr<FSceneViewFamilyContext> ViewFamily = BuildViewFamily(*Viewport, *PlayerPtr, *World))
156   Перебор — for (const FSceneView* const View : ViewFamily->Views)
158     Вызывает AddStreamingViewInfo(*World, *View)
160   Записывает в World->LastRenderTime значение World->GetTimeSeconds()
161   Вызывает TryRenderViewFamily(*ViewFamily, *Canvas)
165 Если (APlayerCameraManager* CameraManager = Controller->PlayerCameraManager)
167   Вызывает Viewport->SetCameraCut(CameraManager->bGameCameraCutThisFrame)
168   Записывает в CameraManager->bGameCameraCutThisFrame значение false
```

<a id="sym-698187"></a>

## UE::Engine::UPlayerViewportClient::GetCursor

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 172 · function

```
EMouseCursor::Type UE::Engine::UPlayerViewportClient::GetCursor(FViewport * Viewport,int32 X,int32 Y)
```

AST · строки 172–179

```
174 Если (Player.IsValid() && Player->PlayerController)
176   Возвращает Player->PlayerController->GetMouseCursor()
178 Возвращает FViewportClient::GetCursor(Viewport, X, Y)
```

<a id="sym-698188"></a>

## UE::Engine::UPlayerViewportClient::RequiresUncapturedAxisInput

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 181 · function

```
bool UE::Engine::UPlayerViewportClient::RequiresUncapturedAxisInput() const
```

AST · строки 181–188

```
183 Если (Player.IsValid() && Player->PlayerController)
185   Возвращает Player->PlayerController->ShouldShowMouseCursor()
187 Возвращает false
```

<a id="sym-698189"></a>

## UE::Engine::UPlayerViewportClient::LostFocus

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 190 · function

```
void UE::Engine::UPlayerViewportClient::LostFocus(FViewport * Viewport)
```

AST · строки 190–203

```
192 Если (!Player.IsValid() || !Player->PlayerController)
194   Завершает вызов без значения
197 Объявляет — const bool bShouldFlush = GetDefault<UInputSettings>()->bShouldFlushPressedKeysOnViewportFocusLost || Player->PlayerController->ShouldFlushKeysWhenViewportFocusChanges();
199 Если (bShouldFlush)
201   Вызывает Player->PlayerController->FlushPressedKeys()
```

<a id="sym-698190"></a>

## UE::Engine::UPlayerViewportClient::InputKey

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 205 · function

```
bool UE::Engine::UPlayerViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

AST · строки 205–227

```
210 Если (EventArgs.IsGamepad() && bFilterInputByPlayer && Player.IsValid() && IsDeviceFromDifferentUser(*Player, EventArgs.InputDevice))
212   Возвращает false
215 Если (Player.IsValid() && Player->PlayerController)
217   Объявляет — const bool bResult = Player->PlayerController->InputKey(EventArgs);
220   Если (!bResult && EventArgs.Key.IsMouseButton())
222     Возвращает true
224   Возвращает bResult
226 Возвращает false
```

<a id="sym-698191"></a>

## UE::Engine::UPlayerViewportClient::InputAxis

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 229 · function

```
bool UE::Engine::UPlayerViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

AST · строки 229–244

```
234 Если (Args.IsGamepad() && bFilterInputByPlayer && Player.IsValid() && IsDeviceFromDifferentUser(*Player, Args.InputDevice))
236   Возвращает false
239 Если (Player.IsValid() && Player->PlayerController)
241   Возвращает Player->PlayerController->InputKey(Args)
243 Возвращает false
```

<a id="sym-698192"></a>

## UE::Engine::UPlayerViewportClient::InputTouch

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 246 · function

```
bool UE::Engine::UPlayerViewportClient::InputTouch(FViewport * const InViewport,const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint64 Timestamp)
```

AST · строки 246–261

```
256 Если (Player.IsValid() && Player->PlayerController)
258   Возвращает Player->PlayerController->InputTouch(TouchId, Type, TouchLocation, Force, Timestamp)
260 Возвращает false
```

<a id="sym-698193"></a>

## UE::Engine::UPlayerViewportClient::InputMotion

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 263 · function

```
bool UE::Engine::UPlayerViewportClient::InputMotion(FViewport * InViewport,const FInputDeviceId DeviceId,const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,const uint64 Timestamp)
```

AST · строки 263–282

```
272 Если (bFilterInputByPlayer && Player.IsValid() && IsDeviceFromDifferentUser(*Player, DeviceId))
274   Возвращает false
277 Если (Player.IsValid() && Player->PlayerController)
279   Возвращает Player->PlayerController->InputMotion(DeviceId, Tilt, RotationRate, Gravity, Acceleration, Timestamp)
281 Возвращает false
```

<a id="sym-698194"></a>

## UE::Engine::UPlayerViewportClient::InputGesture

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/GameFramework/PlayerViewportClient.cpp, строка 284 · function

```
bool UE::Engine::UPlayerViewportClient::InputGesture(FViewport * InViewport,const FInputDeviceId DeviceId,EGestureEvent GestureType,EGesturePhase GesturePhase,const FVector2D & GestureDelta,bool bIsDirectionInvertedFromDevice,const uint64 Timestamp)
```

AST · строки 284–300

```
295 Если (Player.IsValid() && Player->PlayerController)
297   Возвращает Player->PlayerController->InputGesture(DeviceId, GestureType, GesturePhase, GestureDelta, bIsDirectionInvertedFromDevice, Timestamp)
299 Возвращает false
```

<a id="sym-698195"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/ModularViewportsModule.cpp, строка 5 · prototype

```
IMPLEMENT_MODULE(FDefaultModuleImpl,ModularViewports)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-698196"></a>

## UE::Engine::MakeGameplayViewFamily

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/ViewportFunctions.cpp, строка 21 · function

```
TUniquePtr<FSceneViewFamilyContext> UE::Engine::MakeGameplayViewFamily(const FViewport & Viewport,const UWorld & World)
```

AST · строки 21–37

```
23 Объявляет — TUniquePtr<FSceneViewFamilyContext> ViewFamily = MakeUnique<FSceneViewFamilyContext>( FSceneViewFamily::ConstructionValues(&Viewport, World.Scene, ESFIM_Game) .SetRealtimeUpdate(true) );
27 Вызывает EngineShowFlagOverride(ESFIM_Game, ViewFamily->ViewMode, ViewFamily->EngineShowFlags, false)
29 Записывает в ViewFamily->bIsHDR значение Viewport.IsHDRViewport()
31 Если (ViewFamily->GetScreenPercentageInterface() == nullptr)
33   Вызывает ViewFamily->SetScreenPercentageInterface(new FLegacyScreenPercentageDriver(*ViewFamily, 1.0))
36 Возвращает ViewFamily
```

<a id="sym-698197"></a>

## UE::Engine::TryRenderViewFamily

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/ViewportFunctions.cpp, строка 39 · function

```
bool UE::Engine::TryRenderViewFamily(FSceneViewFamilyContext & ViewFamily,FCanvas & Canvas)
```

AST · строки 39–48

```
41 Если (FSlateApplication::Get().GetPlatformApplication()->IsAllowedToRender())
43   Вызывает GetRendererModule().BeginRenderingViewFamily(&Canvas, &ViewFamily)
44   Вызывает Canvas.Flush_GameThread()
45   Возвращает true
47 Возвращает false
```

<a id="sym-698198"></a>

## UE::Engine::ExactPositionWindow

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/ViewportFunctions.cpp, строка 50 · function

```
SWindow::FArguments UE::Engine::ExactPositionWindow(const FVector2f & Position,SWindow::FArguments && Arguments)
```

AST · строки 50–56

```
52 Возвращает MoveTemp(Arguments) .AutoCenter(EAutoCenter::None) .SaneWindowPlacement(false) // "Sane" window placement can force AutoCenter to become PreferredWorkArea depending on the position .ScreenPosition(Position)
```

<a id="sym-698199"></a>

## UE::Engine::FixedSizeWindow

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/ViewportFunctions.cpp, строка 58 · function

```
SWindow::FArguments UE::Engine::FixedSizeWindow(FVector2f Size,SWindow::FArguments && Arguments)
```

AST · строки 58–64

```
60 Возвращает MoveTemp(Arguments) .ClientSize(Size) .SaneWindowPlacement(false) // "Sane" window placement can clamp the window's size even if the sizing rule is FixedSize .SizingRule(ESizingRule::FixedSize)
```

<a id="sym-698200"></a>

## UE::Engine::NoControlsWindow

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/ViewportFunctions.cpp, строка 66 · function

```
SWindow::FArguments UE::Engine::NoControlsWindow(SWindow::FArguments && Arguments)
```

AST · строки 66–72

```
68 Возвращает MoveTemp(Arguments) .SupportsMinimize(false) .SupportsMaximize(false) .HasCloseButton(false)
```

<a id="sym-698201"></a>

## UE::Engine::SetupRendering

Plugins/Runtime/ModularViewports/Source/ModularViewports/Private/ViewportFunctions.cpp, строка 74 · function

```
TSharedRef<FSceneViewport> UE::Engine::SetupRendering(const TStrongPtrVariant<FViewportClient> & Client,const TSharedRef<SViewport> & ViewportWidget)
```

AST · строки 74–97

```
76 Вызывает check(IsInGameThread())
78 Объявляет — TSharedRef SceneViewport = FSceneViewport::Create(Client, ViewportWidget);
80 Если (FSlateApplication::IsInitialized())
82   Если (TSharedPtr<SWindow> Window = FSlateApplication::Get().FindWidgetWindow(ViewportWidget))
84     Если (Window->GetViewport() == nullptr)
86       Вызывает Window->SetViewport(SceneViewport)
91 Если (GEngine)
93   Вызывает GEngine->RegisterViewport(StaticCastSharedRef<FViewport>(SceneViewport))
96 Возвращает SceneViewport
```

<a id="sym-698202"></a>

## UE::FCameraViewportClient::FCameraViewportClient

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Camera/CameraViewportClient.h, строка 31 · prototype

```
UE_API UE::FCameraViewportClient::FCameraViewportClient(const UCameraComponent &,ETouchEventFamilies EnabledTouchEventFamilies=ETouchEventFamilies::All,ECollisionChannel TouchTraceChannel=ECC_Visibility,float TouchTraceDistance=100000.0f)
```

[Разбор связанной реализации](symbols-0699.md#sym-698148)

<a id="sym-698203"></a>

## UE::FCameraViewportClient::GetTouchTraceChannel

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Camera/CameraViewportClient.h, строка 37 · function

```
ECollisionChannel UE::FCameraViewportClient::GetTouchTraceChannel() const
```

AST · строки 37–40

```
39 Возвращает TouchTraceChannel
```

<a id="sym-698204"></a>

## UE::FCameraViewportClient::GetTouchTraceDistance

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Camera/CameraViewportClient.h, строка 42 · function

```
float UE::FCameraViewportClient::GetTouchTraceDistance() const
```

AST · строки 42–45

```
44 Возвращает TouchTraceDistance
```

<a id="sym-698205"></a>

## UE::FCameraViewportClient::GetCameraComponent

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Camera/CameraViewportClient.h, строка 47 · function

```
const TWeakObjectPtr<const UCameraComponent> & UE::FCameraViewportClient::GetCameraComponent() const
```

Границы Ctags · строки 47–50

```
49 Возвращает Camera
```

<a id="sym-698206"></a>

## UE::FCameraViewportClient::CalculateProjectionData

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Camera/CameraViewportClient.h, строка 56 · prototype

```
UE_API void UE::FCameraViewportClient::CalculateProjectionData(const FViewport & Viewport,FSceneViewProjectionData & OutProjectionData) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698152)

Комментарий исходника

```
Extracts projection data (view rect, rotation matrix, projection matrix) from the camera.

Only safe to call within GC Lock.
```

<a id="sym-698207"></a>

## UE::FCameraViewportClient::AddReferencedObjects

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Camera/CameraViewportClient.h, строка 59 · prototype

```
UE_API void UE::FCameraViewportClient::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0699.md#sym-698150)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-698208"></a>

## UE::FCameraViewportClient::GetReferencerName

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Camera/CameraViewportClient.h, строка 60 · prototype

```
UE_API FString UE::FCameraViewportClient::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698151)

<a id="sym-698209"></a>

## UE::FCameraViewportClient::GetWorld

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Camera/CameraViewportClient.h, строка 64 · prototype

```
UE_API UWorld * UE::FCameraViewportClient::GetWorld() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698149)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-698210"></a>

## UE::FCameraViewportClient::Draw

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Camera/CameraViewportClient.h, строка 65 · prototype

```
UE_API void UE::FCameraViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0699.md#sym-698153)

<a id="sym-698211"></a>

## UE::FCameraViewportClient::InputTouch

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Camera/CameraViewportClient.h, строка 66 · prototype

```
UE_API bool UE::FCameraViewportClient::InputTouch(FViewport * const Viewport,const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-0699.md#sym-698154)

<a id="sym-698212"></a>

## UE::FCameraViewportClient::SetTouchTraceChannel

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Camera/CameraViewportClient.h, строка 71 · function

```
void UE::FCameraViewportClient::SetTouchTraceChannel(ECollisionChannel InTouchTraceChannel)
```

Выполняет присваивание TouchTraceChannel из InTouchTraceChannel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–74

```
73 Записывает в TouchTraceChannel значение InTouchTraceChannel
```

<a id="sym-698213"></a>

## UE::FCameraViewportClient::SetTouchTraceDistance

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Camera/CameraViewportClient.h, строка 76 · function

```
void UE::FCameraViewportClient::SetTouchTraceDistance(float InTouchTraceDistance)
```

Выполняет присваивание TouchTraceDistance из InTouchTraceDistance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 76–79

```
78 Записывает в TouchTraceDistance значение InTouchTraceDistance
```

<a id="sym-698214"></a>

## USceneViewport::USceneViewport

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Components/SceneViewportWidget.h, строка 83 · prototype

```
USceneViewport::USceneViewport(const FObjectInitializer &)
```

[Разбор связанной реализации](symbols-0699.md#sym-698155)

<a id="sym-698215"></a>

## USceneViewport::GetInnerGameInstance

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Components/SceneViewportWidget.h, строка 87 · prototype

```
UE_API UGameInstance * USceneViewport::GetInnerGameInstance() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698156)

Комментарий исходника

```
If the Auto Load World Asset property of this widget was specified, returns the Game Instance which was spawned as a result.
```

<a id="sym-698216"></a>

## USceneViewport::ShowGame

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Components/SceneViewportWidget.h, строка 89 · prototype

```
UE_API void USceneViewport::ShowGame(const TSoftObjectPtr<UWorld> & Asset)
```

[Разбор связанной реализации](symbols-0699.md#sym-698161)

<a id="sym-698217"></a>

## USceneViewport::ShowCamera

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Components/SceneViewportWidget.h, строка 91 · prototype

```
UE_API void USceneViewport::ShowCamera(const UCameraComponent &)
```

[Разбор связанной реализации](symbols-0699.md#sym-698162)

<a id="sym-698218"></a>

## USceneViewport::ShowPlayer

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Components/SceneViewportWidget.h, строка 93 · prototype

```
UE_API void USceneViewport::ShowPlayer(ULocalPlayer &)
```

[Разбор связанной реализации](symbols-0699.md#sym-698163)

<a id="sym-698219"></a>

## USceneViewport::Unbind

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Components/SceneViewportWidget.h, строка 95 · prototype

```
UE_API void USceneViewport::Unbind()
```

[Разбор связанной реализации](symbols-0699.md#sym-698164)

<a id="sym-698220"></a>

## USceneViewport::BeginDestroy

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Components/SceneViewportWidget.h, строка 99 · prototype

```
UE_API void USceneViewport::BeginDestroy()
```

[Разбор связанной реализации](symbols-0699.md#sym-698158)

Комментарий исходника

```
UObject
```

<a id="sym-698221"></a>

## USceneViewport::ReleaseSlateResources

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Components/SceneViewportWidget.h, строка 103 · prototype

```
UE_API void USceneViewport::ReleaseSlateResources(bool bReleaseChildren)
```

[Разбор связанной реализации](symbols-0699.md#sym-698157)

Комментарий исходника

```
UVisual
```

<a id="sym-698222"></a>

## USceneViewport::GetPaletteCategory

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Components/SceneViewportWidget.h, строка 108 · prototype

```
UE_API const FText USceneViewport::GetPaletteCategory()
```

[Разбор связанной реализации](symbols-0699.md#sym-698160)

<a id="sym-698223"></a>

## USceneViewport::RebuildWidget

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Components/SceneViewportWidget.h, строка 110 · prototype

```
UE_API TSharedRef<SWidget> USceneViewport::RebuildWidget()
```

[Разбор связанной реализации](symbols-0699.md#sym-698159)

<a id="sym-698224"></a>

## USceneViewport::Bind

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Components/SceneViewportWidget.h, строка 113 · prototype

```
void USceneViewport::Bind()
```

[Разбор связанной реализации](symbols-0699.md#sym-698165)

<a id="sym-698225"></a>

## UE::Engine::FAuxiliaryGameInstance::MakeUnique

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameInstance.h, строка 41 · prototype

```
UE_API TUniquePtr<FAuxiliaryGameInstance> UE::Engine::FAuxiliaryGameInstance::MakeUnique(const TSoftObjectPtr<UWorld> & Asset)
```

[Разбор связанной реализации](symbols-0699.md#sym-698167)

<a id="sym-698226"></a>

## UE::Engine::FAuxiliaryGameInstance::MakeShared

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameInstance.h, строка 42 · prototype

```
UE_API TSharedPtr<FAuxiliaryGameInstance> UE::Engine::FAuxiliaryGameInstance::MakeShared(const TSoftObjectPtr<UWorld> & Asset)
```

[Разбор связанной реализации](symbols-0699.md#sym-698168)

<a id="sym-698227"></a>

## UE::Engine::FAuxiliaryGameInstance::Make

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameInstance.h, строка 44 · prototype

```
FAuxiliaryGameInstance * UE::Engine::FAuxiliaryGameInstance::Make(const TSoftObjectPtr<UWorld> & Asset)
```

[Разбор связанной реализации](symbols-0699.md#sym-698169)

<a id="sym-698228"></a>

## UE::Engine::FAuxiliaryGameInstance::FAuxiliaryGameInstance

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameInstance.h, строка 46 · prototype

```
UE::Engine::FAuxiliaryGameInstance::FAuxiliaryGameInstance(UGameInstance &)
```

[Разбор связанной реализации](symbols-0699.md#sym-698170)

<a id="sym-698229"></a>

## UE::Engine::FAuxiliaryGameInstance::Teardown

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameInstance.h, строка 53 · prototype

```
void UE::Engine::FAuxiliaryGameInstance::Teardown()
```

[Разбор связанной реализации](symbols-0699.md#sym-698173)

Комментарий исходника

```
Tear down the World, Game Instance, and World Context that this object owns.

Idempotent — a second call returns immediately.  Callable from either the destructor or the FEditorDelegates::EndPIE handler.
```

<a id="sym-698230"></a>

## UE::Engine::FAuxiliaryGameInstance::~FAuxiliaryGameInstance

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameInstance.h, строка 55 · prototype

```
UE_API UE::Engine::FAuxiliaryGameInstance::~FAuxiliaryGameInstance()
```

[Разбор связанной реализации](symbols-0699.md#sym-698172)

<a id="sym-698231"></a>

## UE::Engine::FAuxiliaryGameInstance::GetGameInstance

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameInstance.h, строка 57 · function

```
UGameInstance * UE::Engine::FAuxiliaryGameInstance::GetGameInstance() const
```

Возвращает результат GameInstance.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает GameInstance.Get()
```

<a id="sym-698232"></a>

## UE::Engine::FAuxiliaryGameInstance::GetWorld

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameInstance.h, строка 62 · function

```
UWorld * UE::Engine::FAuxiliaryGameInstance::GetWorld() const
```

Возвращает результат GameInstance->GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает GameInstance->GetWorld()
```

<a id="sym-698233"></a>

## UAuxiliaryGameInstance::Make

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameInstanceObject.h, строка 30 · prototype

```
UE_API UAuxiliaryGameInstance * UAuxiliaryGameInstance::Make(const TSoftObjectPtr<UWorld> & Asset)
```

[Разбор связанной реализации](symbols-0699.md#sym-698174)

Комментарий исходника

```
Creates a new wrapper that owns a fresh FAuxiliaryGameInstance for the given world asset.
```

<a id="sym-698234"></a>

## UAuxiliaryGameInstance::Get

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameInstanceObject.h, строка 32 · function

```
UE::Engine::FAuxiliaryGameInstance * UAuxiliaryGameInstance::Get() const
```

Возвращает результат Inner.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Inner.Get()
```

<a id="sym-698235"></a>

## UAuxiliaryGameInstance::GetGameInstance

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameInstanceObject.h, строка 38 · prototype

```
UE_API UGameInstance * UAuxiliaryGameInstance::GetGameInstance() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698175)

<a id="sym-698236"></a>

## UAuxiliaryGameInstance::GetWorld

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameInstanceObject.h, строка 40 · prototype

```
UE_API UWorld * UAuxiliaryGameInstance::GetWorld() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698176)

<a id="sym-698237"></a>

## UAuxiliaryGameInstance::BeginDestroy

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameInstanceObject.h, строка 41 · prototype

```
UE_API void UAuxiliaryGameInstance::BeginDestroy()
```

[Разбор связанной реализации](symbols-0699.md#sym-698177)

<a id="sym-698238"></a>

## UAuxiliaryGameViewportClient::AddAssociation

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/Engine/AuxiliaryGameViewportClient.h, строка 22 · prototype

```
UE_API void UAuxiliaryGameViewportClient::AddAssociation(FViewport & InViewport)
```

[Разбор связанной реализации](symbols-0699.md#sym-698179)

<a id="sym-698239"></a>

## UE::Engine::UPlayerViewportClient::UPlayerViewportClient

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 33 · prototype

```
UE_API UE::Engine::UPlayerViewportClient::UPlayerViewportClient(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0699.md#sym-698182)

<a id="sym-698240"></a>

## UE::Engine::UPlayerViewportClient::Create

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 39 · prototype

```
UE_API UPlayerViewportClient * UE::Engine::UPlayerViewportClient::Create(ULocalPlayer & Player,UObject * Outer=nullptr)
```

[Разбор связанной реализации](symbols-0699.md#sym-698183)

Комментарий исходника

```
Creates a UPlayerViewportClient bound to Player.  Returns nullptr if Player is already associated with a non-GameViewportClient viewport
client.
```

<a id="sym-698241"></a>

## UE::Engine::UPlayerViewportClient::GetLocalPlayer

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 41 · function

```
const TWeakObjectPtr<ULocalPlayer> & UE::Engine::UPlayerViewportClient::GetLocalPlayer() const
```

Границы Ctags · строки 41–44

```
43 Возвращает Player
```

<a id="sym-698242"></a>

## UE::Engine::UPlayerViewportClient::SetFilterInputByPlayer

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 49 · function

```
void UE::Engine::UPlayerViewportClient::SetFilterInputByPlayer(bool bFilter)
```

Выполняет присваивание bFilterInputByPlayer из bFilter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 49–52

```
51 Записывает в bFilterInputByPlayer значение bFilter
```

<a id="sym-698243"></a>

## UE::Engine::UPlayerViewportClient::GetFilterInputByPlayer

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 54 · function

```
bool UE::Engine::UPlayerViewportClient::GetFilterInputByPlayer() const
```

AST · строки 54–57

```
56 Возвращает bFilterInputByPlayer
```

<a id="sym-698244"></a>

## UE::Engine::UPlayerViewportClient::BeginDestroy

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 60 · prototype

```
UE_API void UE::Engine::UPlayerViewportClient::BeginDestroy()
```

[Разбор связанной реализации](symbols-0699.md#sym-698184)

Комментарий исходника

```
UObject interface
```

<a id="sym-698245"></a>

## UE::Engine::UPlayerViewportClient::GetWorld

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 64 · prototype

```
UE_API UWorld * UE::Engine::UPlayerViewportClient::GetWorld() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698185)

Комментарий исходника

```
FViewportClient interface
```

<a id="sym-698246"></a>

## UE::Engine::UPlayerViewportClient::Draw

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 65 · prototype

```
UE_API void UE::Engine::UPlayerViewportClient::Draw(FViewport * Viewport,FCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0699.md#sym-698186)

<a id="sym-698247"></a>

## UE::Engine::UPlayerViewportClient::GetCursor

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 66 · prototype

```
UE_API EMouseCursor::Type UE::Engine::UPlayerViewportClient::GetCursor(FViewport * Viewport,int32 X,int32 Y)
```

[Разбор связанной реализации](symbols-0699.md#sym-698187)

<a id="sym-698248"></a>

## UE::Engine::UPlayerViewportClient::RequiresUncapturedAxisInput

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 67 · prototype

```
UE_API bool UE::Engine::UPlayerViewportClient::RequiresUncapturedAxisInput() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698188)

<a id="sym-698249"></a>

## UE::Engine::UPlayerViewportClient::LostFocus

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 68 · prototype

```
UE_API void UE::Engine::UPlayerViewportClient::LostFocus(FViewport * Viewport)
```

[Разбор связанной реализации](symbols-0699.md#sym-698189)

<a id="sym-698250"></a>

## UE::Engine::UPlayerViewportClient::InputKey

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 69 · prototype

```
UE_API bool UE::Engine::UPlayerViewportClient::InputKey(const FInputKeyEventArgs & EventArgs)
```

[Разбор связанной реализации](symbols-0699.md#sym-698190)

<a id="sym-698251"></a>

## UE::Engine::UPlayerViewportClient::InputAxis

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 70 · prototype

```
UE_API bool UE::Engine::UPlayerViewportClient::InputAxis(const FInputKeyEventArgs & Args)
```

[Разбор связанной реализации](symbols-0699.md#sym-698191)

<a id="sym-698252"></a>

## UE::Engine::UPlayerViewportClient::InputTouch

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 71 · prototype

```
UE_API bool UE::Engine::UPlayerViewportClient::InputTouch(FViewport * const Viewport,const FTouchId TouchId,const ETouchType::Type Type,const FVector2D & TouchLocation,const float Force,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-0699.md#sym-698192)

<a id="sym-698253"></a>

## UE::Engine::UPlayerViewportClient::InputMotion

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 72 · prototype

```
UE_API bool UE::Engine::UPlayerViewportClient::InputMotion(FViewport * Viewport,const FInputDeviceId DeviceId,const FVector & Tilt,const FVector & RotationRate,const FVector & Gravity,const FVector & Acceleration,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-0699.md#sym-698193)

<a id="sym-698254"></a>

## UE::Engine::UPlayerViewportClient::InputGesture

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/GameFramework/PlayerViewportClient.h, строка 73 · prototype

```
UE_API bool UE::Engine::UPlayerViewportClient::InputGesture(FViewport * Viewport,const FInputDeviceId DeviceId,EGestureEvent GestureType,EGesturePhase GesturePhase,const FVector2D & GestureDelta,bool bIsDirectionInvertedFromDevice,const uint64 Timestamp)
```

[Разбор связанной реализации](symbols-0699.md#sym-698194)

<a id="sym-698255"></a>

## UE::Engine::MakeGameplayViewFamily

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/ViewportFunctions.h, строка 25 · prototype

```
UE_API TUniquePtr<FSceneViewFamilyContext> UE::Engine::MakeGameplayViewFamily(const FViewport & Viewport,const UWorld & World)
```

[Разбор связанной реализации](symbols-0699.md#sym-698196)

Комментарий исходника

```
Creates a view family with typical defaults for rendering Game Instance content.

Sets up a realtime FSceneViewFamilyContext with engine show flag overrides, HDR viewport state, and a default screen percentage driver.
```

<a id="sym-698256"></a>

## UE::Engine::TryRenderViewFamily

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/ViewportFunctions.h, строка 28 · prototype

```
UE_API bool UE::Engine::TryRenderViewFamily(FSceneViewFamilyContext & ViewFamily,FCanvas & Canvas)
```

[Разбор связанной реализации](symbols-0699.md#sym-698197)

Комментарий исходника

```
Renders the given view family to the given canvas using the renderer module (if allowed).
```

<a id="sym-698257"></a>

## UE::Engine::ExactPositionWindow

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/ViewportFunctions.h, строка 34 · prototype

```
UE_API SWindow::FArguments UE::Engine::ExactPositionWindow(const FVector2f & Position,SWindow::FArguments && Arguments=SWindow::FArguments ())
```

[Разбор связанной реализации](symbols-0699.md#sym-698198)

Комментарий исходника

```
Produces SWindow parameters that ensure a specific placement.

Use it like: `SArgumentsNew(ExactLocationWindow(FVector2f(100, 100)), SWindow).OtherParam(...)[ Child ]`
```

<a id="sym-698258"></a>

## UE::Engine::FixedSizeWindow

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/ViewportFunctions.h, строка 40 · prototype

```
UE_API SWindow::FArguments UE::Engine::FixedSizeWindow(FVector2f Size,SWindow::FArguments && Arguments=SWindow::FArguments ())
```

[Разбор связанной реализации](symbols-0699.md#sym-698199)

Комментарий исходника

```
Produces SWindow parameters ideal for a fixed-size window.

Use it like: `SArgumentsNew(FixedSizeWindow(FVector2f(800, 600)), SWindow).OtherParam(...)[ Child ]`
```

<a id="sym-698259"></a>

## UE::Engine::NoControlsWindow

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/ViewportFunctions.h, строка 46 · prototype

```
UE_API SWindow::FArguments UE::Engine::NoControlsWindow(SWindow::FArguments && Arguments=SWindow::FArguments ())
```

[Разбор связанной реализации](symbols-0699.md#sym-698200)

Комментарий исходника

```
Produces an SWindow with no exit/minimize/maximize buttons

Use it like: `SArgumentsNew(NoControlsWindow(), SWindow).OtherParam(...)[ Child ]`
```

<a id="sym-698260"></a>

## UE::Engine::SetupRendering

Plugins/Runtime/ModularViewports/Source/ModularViewports/Public/ViewportFunctions.h, строка 55 · prototype

```
UE_API TSharedRef<FSceneViewport> UE::Engine::SetupRendering(const TStrongPtrVariant<FViewportClient> & Client,const TSharedRef<SViewport> & ViewportWidget)
```

[Разбор связанной реализации](symbols-0699.md#sym-698201)

Комментарий исходника

```
Sets up the FViewportClient to render into the SViewport by creating a FSceneViewport, and performing the typical boilerplate setup steps.

- Matches the FSceneViewport's size to that of the given SViewport.
- Makes this the SViewport's parent window's primary viewport, unless it does not yet belong to a window, or the window's primary viewport is
  already set.
- Registers the FViewport with GEngine to be drawn every frame.
```

<a id="sym-698261"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MsQuic/Source/Private/MsQuicRuntimeModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogMsQuicRuntime)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-698262"></a>

## FMsQuicRuntimeModule::InitRuntime

Plugins/Runtime/MsQuic/Source/Private/MsQuicRuntimeModule.cpp, строка 18 · function

```
bool FMsQuicRuntimeModule::InitRuntime()
```

AST · строки 18–37

```
20 Если (MsQuicLibraryHandle)
22   Вызывает UE_LOGF(LogMsQuicRuntime, Display, "[MsQuicRuntimeModule] MsQuic DLL already loaded.")
25   Возвращает true
28 Если (!LoadMsQuicDll())
30   Вызывает UE_LOGF(LogMsQuicRuntime, Error, "[MsQuicRuntimeModule] Could not load MsQuic DLL.")
33   Возвращает false
36 Возвращает true
```

<a id="sym-698263"></a>

## FMsQuicRuntimeModule::ShutdownModule

Plugins/Runtime/MsQuic/Source/Private/MsQuicRuntimeModule.cpp, строка 40 · function

```
void FMsQuicRuntimeModule::ShutdownModule()
```

Передаёт управление FreeMsQuicDll без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–43

```
42 Вызывает FreeMsQuicDll()
```

<a id="sym-698264"></a>

## FMsQuicRuntimeModule::LoadMsQuicDll

Plugins/Runtime/MsQuic/Source/Private/MsQuicRuntimeModule.cpp, строка 46 · function

```
bool FMsQuicRuntimeModule::LoadMsQuicDll()
```

AST · строки 46–74

```
48 Объявляет — const FString MsQuicBinariesDir = FPaths::Combine( *FPaths::EngineDir(), *MSQUIC_BINARIES_PATH);
51 Объявляет — FString MsQuicLib = "";
53 Ветка препроцессора — #if PLATFORM_WINDOWS
55   Записывает в MsQuicLib значение FPaths::Combine(*MsQuicBinariesDir, TEXT("win64/msquic.dll"))
58   Ветка препроцессора — #elif PLATFORM_LINUX
60     Записывает в MsQuicLib значение FPaths::Combine(*MsQuicBinariesDir, TEXT("linux/libmsquic.so.2"))
63     Ветка препроцессора — #elif PLATFORM_MAC
65       Записывает в MsQuicLib значение FPaths::Combine(*MsQuicBinariesDir, TEXT("macos/libmsquic.dylib"))
70 Записывает в MsQuicLibraryHandle значение (MsQuicLib.IsEmpty()) ? nullptr : FPlatformProcess::GetDllHandle(*MsQuicLib)
73 Возвращает MsQuicLibraryHandle != nullptr
```

<a id="sym-698265"></a>

## FMsQuicRuntimeModule::FreeMsQuicDll

Plugins/Runtime/MsQuic/Source/Private/MsQuicRuntimeModule.cpp, строка 80 · function

```
void FMsQuicRuntimeModule::FreeMsQuicDll()
```

AST · строки 80–87

```
82 Если (MsQuicLibraryHandle)
84   Вызывает FPlatformProcess::FreeDllHandle(MsQuicLibraryHandle)
85   Записывает в MsQuicLibraryHandle значение nullptr
```

<a id="sym-698266"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MsQuic/Source/Private/MsQuicRuntimeModule.cpp, строка 92 · prototype

```
IMPLEMENT_MODULE(FMsQuicRuntimeModule,MsQuicRuntime)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-698267"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MsQuic/Source/Private/MsQuicRuntimePrivate.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMsQuicRuntime,Display,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Declares a log category for this module.
```

<a id="sym-698268"></a>

## FMsQuicRuntimeModule::InitRuntime

Plugins/Runtime/MsQuic/Source/Public/MsQuicRuntimeModule.h, строка 20 · prototype

```
UE_API bool FMsQuicRuntimeModule::InitRuntime()
```

[Разбор связанной реализации](symbols-0699.md#sym-698262)

Комментарий исходника

```
Initializes the runtime by loading the MsQuic DLL if it's not loaded already.
```

<a id="sym-698269"></a>

## FMsQuicRuntimeModule::ShutdownModule

Plugins/Runtime/MsQuic/Source/Public/MsQuicRuntimeModule.h, строка 26 · prototype

```
UE_API void FMsQuicRuntimeModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0699.md#sym-698263)

<a id="sym-698270"></a>

## FMsQuicRuntimeModule::LoadMsQuicDll

Plugins/Runtime/MsQuic/Source/Public/MsQuicRuntimeModule.h, строка 33 · prototype

```
bool FMsQuicRuntimeModule::LoadMsQuicDll()
```

[Разбор связанной реализации](symbols-0699.md#sym-698264)

Комментарий исходника

```
Load the appropriate MsQuic DLL/So for this platform.
```

<a id="sym-698271"></a>

## FMsQuicRuntimeModule::FreeMsQuicDll

Plugins/Runtime/MsQuic/Source/Public/MsQuicRuntimeModule.h, строка 38 · prototype

```
void FMsQuicRuntimeModule::FreeMsQuicDll()
```

[Разбор связанной реализации](symbols-0699.md#sym-698265)

Комментарий исходника

```
Frees the DLL handle.
```

<a id="sym-698272"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MultiServerReplication/Source/MultiServerConfiguration/Private/MultiServerConfigurationModule.cpp, строка 6 · prototype

```
IMPLEMENT_MODULE(FMultiServerConfigurationModule,MultiServerConfiguration)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-698273"></a>

## FMultiServerConfigurationModule::FMultiServerConfigurationModule

Plugins/Runtime/MultiServerReplication/Source/MultiServerConfiguration/Public/MultiServerConfigurationModule.h, строка 12 · function

```
FMultiServerConfigurationModule::FMultiServerConfigurationModule()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-698274"></a>

## FMultiServerConfigurationModule::~FMultiServerConfigurationModule

Plugins/Runtime/MultiServerReplication/Source/MultiServerConfiguration/Public/MultiServerConfigurationModule.h, строка 13 · function

```
FMultiServerConfigurationModule::~FMultiServerConfigurationModule()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-698275"></a>

## FMultiServerConfigurationModule::SupportsDynamicReloading

Plugins/Runtime/MultiServerReplication/Source/MultiServerConfiguration/Public/MultiServerConfigurationModule.h, строка 16 · function

```
bool FMultiServerConfigurationModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 16–16

```
16 Возвращает false
```

<a id="sym-698276"></a>

## FMultiServerConfigurationModule::SupportsAutomaticShutdown

Plugins/Runtime/MultiServerReplication/Source/MultiServerConfiguration/Public/MultiServerConfigurationModule.h, строка 17 · function

```
bool FMultiServerConfigurationModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 17–17

```
17 Возвращает false
```

<a id="sym-698277"></a>

## AMultiServerBeaconClient::AMultiServerBeaconClient

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 23 · function

```
AMultiServerBeaconClient::AMultiServerBeaconClient()
```

AST · строки 23–33

```
23 Инициализирует — : Super()
26 Записывает в bOnlyRelevantToOwner значение true
28 Записывает в NetDriverName значение FName(TEXT("MultiServerNetDriverClient"))
29 Записывает в NetDriverDefinitionName значение FName(TEXT("MultiServerNetDriver"))
32 Записывает в PrimaryActorTick.bAllowTickOnDedicatedServer значение true
```

<a id="sym-698278"></a>

## AMultiServerBeaconClient::NetworkRemapPath

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 35 · function

```
FName AMultiServerBeaconClient::NetworkRemapPath(FName InPackageName,bool bReading)
```

AST · строки 35–44

```
38 Объявляет — FString PackageNameStr = InPackageName.ToString();
39 Если (UNetConnection* Connection = GetNetConnection())
41   Вызывает GEngine->NetworkRemapPath(Connection, PackageNameStr, bReading)
43 Возвращает FName(*PackageNameStr)
```

<a id="sym-698279"></a>

## AMultiServerBeaconClient::OnConnected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 46 · function

```
void AMultiServerBeaconClient::OnConnected()
```

AST · строки 46–86

```
48 Вызывает Super::OnConnected()
50 Вызывает UE_LOGF(LogMultiServerBeacon, Log, "MultiServer beacon connection established.")
52 Если (ensureMsgf(OwningNode, TEXT("No owning node")))
54   Вызывает ServerSetRemotePeerId(OwningNode->GetLocalPeerId())
57 Если (UNetConnection* Connection = GetNetConnection())
59   Вызывает Connection->SetUnlimitedBunchSizeAllowed(true)
62 Объявляет — UWorld* World = GetWorld();
63 Если (World)
65   Объявляет — TArray<FUpdateLevelVisibilityLevelInfo> LevelVisibilities;
66   Перебор — for (ULevelStreaming* LevelStreaming : World->GetStreamingLevels())
68     Если (LevelStreaming)
70       Объявляет — const ULevel* Level = LevelStreaming->GetLoadedLevel();
71       Если (Level && Level->bIsVisible && !Level->bClientOnlyVisible)
73         Объявляет — FUpdateLevelVisibilityLevelInfo& LevelVisibility = *new(LevelVisibilities) FUpdateLevelVisibilityLevelInfo(Level, true);
74         Записывает в LevelVisibility.PackageName значение NetworkRemapPath(LevelVisibility.PackageName, false)
78   Если (LevelVisibilities.Num() > 0)
80     Вызывает ServerUpdateMultipleLevelsVisibility(LevelVisibilities)
84 Записывает в OnLevelRemovedFromWorldHandle значение FWorldDelegates::LevelRemovedFromWorld.AddUObject(this, &ThisClass::OnLevelRemovedFromWorld)
85 Записывает в OnLevelAddedToWorldHandle значение FWorldDelegates::LevelAddedToWorld.AddUObject(this, &ThisClass::OnLevelAddedToWorld)
```

<a id="sym-698280"></a>

## AMultiServerBeaconClient::DestroyBeacon

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 88 · function

```
void AMultiServerBeaconClient::DestroyBeacon()
```

AST · строки 88–94

```
90 Вызывает FWorldDelegates::LevelRemovedFromWorld.Remove(OnLevelRemovedFromWorldHandle)
91 Вызывает FWorldDelegates::LevelAddedToWorld.Remove(OnLevelAddedToWorldHandle)
93 Вызывает Super::DestroyBeacon()
```

<a id="sym-698281"></a>

## AMultiServerBeaconClient::ConnectToServer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 96 · function

```
void AMultiServerBeaconClient::ConnectToServer(const FString & ConnectInfo)
```

AST · строки 96–117

```
98 Объявляет — bool bSuccess = false;
100 Объявляет — FOnlineBeaconClientInitParams Params;
101 Записывает в Params.URL значение FURL(nullptr, *ConnectInfo, TRAVEL_Absolute)
102 Записывает в Params.bReplicateTransactionally значение false
104 Если (InitClient(Params))
106   Записывает в bSuccess значение true
108 Иначе
110   Вызывает UE_LOGF(LogMultiServerBeacon, Warning, "ConnectToRelay: Failure to init client beacon with %ls.", *Params.URL.ToString())
113 Если (!bSuccess)
115   Вызывает AOnlineBeacon::OnFailure(EBeaconFailureReason::InitFailure, TEXTVIEW("beacon_multiserverclient_init_beacon_failure"))
```

<a id="sym-698282"></a>

## AMultiServerBeaconClient::ClientPeerConnected_Implementation

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 119 · function

```
void AMultiServerBeaconClient::ClientPeerConnected_Implementation(const FString & NewRemotePeerId,AMultiServerBeaconClient * Beacon)
```

AST · строки 119–127

```
121 Записывает в RemotePeerId значение NewRemotePeerId
123 Если (OwningNode)
125   Вызывает OwningNode->NotifyMultiServerConnected(OwningNode->GetLocalPeerId(), NewRemotePeerId, this)
```

<a id="sym-698283"></a>

## AMultiServerBeaconClient::OnFailure

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 129 · function

```
void AMultiServerBeaconClient::OnFailure()
```

Передаёт управление Super::OnFailure без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает Super::OnFailure()
```

<a id="sym-698284"></a>

## AMultiServerBeaconClient::InitBase

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 134 · function

```
bool AMultiServerBeaconClient::InitBase()
```

AST · строки 134–144

```
136 Если (Super::InitBase() && NetDriver)
138   Вызывает ensureMsgf(NetDriver->IsA<UMultiServerNetDriver>(), TEXT("Multi-server beacon NetDriver should be a subclass of UMultiServerNetDriver to function correctly. Check the NetDriverDefinition for MultiServerNetDriver."))
140   Вызывает NetDriver->SetUsingRemoteObjectReferences(!!UE_WITH_REMOTE_OBJECT_HANDLE && GMultiServerAllowRemoteObjectReferences)
141   Возвращает true
143 Возвращает false
```

<a id="sym-698285"></a>

## AMultiServerBeaconClient::ServerUpdateLevelVisibility_Implementation

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 146 · function

```
void AMultiServerBeaconClient::ServerUpdateLevelVisibility_Implementation(const FUpdateLevelVisibilityLevelInfo & LevelVisibility)
```

AST · строки 146–162

```
148 Если (GetConnectionState() == EBeaconConnectionState::Open)
150   Если (UNetConnection* Connection = GetNetConnection())
152     Если (Connection->Driver && Connection->Driver->IsServer())
154       Объявляет — FUpdateLevelVisibilityLevelInfo LevelVisibilityCopy = LevelVisibility;
155       Записывает в LevelVisibilityCopy.PackageName значение NetworkRemapPath(LevelVisibility.PackageName, true)
156       Записывает в LevelVisibilityCopy.bSkipCloseOnError значение true
158       Вызывает Connection->UpdateLevelVisibility(LevelVisibilityCopy)
```

<a id="sym-698286"></a>

## AMultiServerBeaconClient::ServerUpdateLevelVisibility_Validate

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 164 · function

```
bool AMultiServerBeaconClient::ServerUpdateLevelVisibility_Validate(const FUpdateLevelVisibilityLevelInfo & LevelVisibility)
```

AST · строки 164–177

```
166 Вызывает RPC_VALIDATE(LevelVisibility.PackageName.IsValid())
168 Объявляет — FText Reason;
170 Если (!FPackageName::IsValidLongPackageName(LevelVisibility.PackageName.ToString(), true, &Reason))
172   Вызывает UE_LOGF(LogMultiServerBeacon, Warning, "ServerUpdateLevelVisibility() Invalid package name: %ls (%ls)", *LevelVisibility.PackageName.ToString(), *Reason.ToString())
173   Возвращает false
176 Возвращает true
```

<a id="sym-698287"></a>

## AMultiServerBeaconClient::ServerUpdateMultipleLevelsVisibility_Implementation

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 179 · function

```
void AMultiServerBeaconClient::ServerUpdateMultipleLevelsVisibility_Implementation(const TArray<FUpdateLevelVisibilityLevelInfo> & LevelVisibilities)
```

AST · строки 179–185

```
181 Перебор — for (const FUpdateLevelVisibilityLevelInfo& LevelVisibility : LevelVisibilities)
183   Вызывает ServerUpdateLevelVisibility_Implementation(LevelVisibility)
```

<a id="sym-698288"></a>

## AMultiServerBeaconClient::ServerUpdateMultipleLevelsVisibility_Validate

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 187 · function

```
bool AMultiServerBeaconClient::ServerUpdateMultipleLevelsVisibility_Validate(const TArray<FUpdateLevelVisibilityLevelInfo> & LevelVisibilities)
```

AST · строки 187–198

```
189 Перебор — for (const FUpdateLevelVisibilityLevelInfo& LevelVisibility : LevelVisibilities)
191   Если (!ServerUpdateLevelVisibility_Validate(LevelVisibility))
193     Возвращает false
197 Возвращает true
```

<a id="sym-698289"></a>

## AMultiServerBeaconClient::ServerSetRemotePeerId_Implementation

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 200 · function

```
void AMultiServerBeaconClient::ServerSetRemotePeerId_Implementation(const FString & NewRemoteId)
```

AST · строки 200–209

```
202 Вызывает UE_LOGF(LogMultiServerBeacon, Log, "ServerSetRemotePeerId: %ls %ls", *GetNameSafe(this), *NewRemoteId)
203 Записывает в RemotePeerId значение NewRemoteId
205 Если (OwningNode)
207   Вызывает OwningNode->NotifyMultiServerConnected(OwningNode->GetLocalPeerId(), NewRemoteId, this)
```

<a id="sym-698290"></a>

## AMultiServerBeaconClient::GetRemotePeerId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 211 · function

```
FString AMultiServerBeaconClient::GetRemotePeerId() const
```

AST · строки 211–214

```
213 Возвращает RemotePeerId
```

<a id="sym-698291"></a>

## AMultiServerBeaconClient::GetLocalPeerId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 216 · function

```
FString AMultiServerBeaconClient::GetLocalPeerId() const
```

AST · строки 216–224

```
218 Если (ensure(OwningNode))
220   Возвращает OwningNode->GetLocalPeerId()
223 Возвращает TEXT("OwningNode was nullptr")
```

<a id="sym-698292"></a>

## AMultiServerBeaconClient::IsAuthorityBeacon

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 226 · function

```
bool AMultiServerBeaconClient::IsAuthorityBeacon() const
```

AST · строки 226–229

```
228 Возвращает !GetNetDriver() || GetNetDriver()->ServerConnection == nullptr
```

<a id="sym-698293"></a>

## AMultiServerBeaconClient::OnLevelRemovedFromWorld

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 231 · function

```
void AMultiServerBeaconClient::OnLevelRemovedFromWorld(ULevel * Level,UWorld * World)
```

AST · строки 231–243

```
233 Если (GetWorld() == World)
235   Если (Level && !Level->bClientOnlyVisible)
237     Объявляет — FUpdateLevelVisibilityLevelInfo LevelVisibility(Level, false);
238     Записывает в LevelVisibility.PackageName значение NetworkRemapPath(LevelVisibility.PackageName, false)
240     Вызывает ServerUpdateLevelVisibility(LevelVisibility)
```

<a id="sym-698294"></a>

## AMultiServerBeaconClient::OnLevelAddedToWorld

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconClient.cpp, строка 245 · function

```
void AMultiServerBeaconClient::OnLevelAddedToWorld(ULevel * Level,UWorld * World)
```

AST · строки 245–257

```
247 Если (GetWorld() == World)
249   Если (Level && !Level->bClientOnlyVisible)
251     Объявляет — FUpdateLevelVisibilityLevelInfo LevelVisibility(Level, true);
252     Записывает в LevelVisibility.PackageName значение NetworkRemapPath(LevelVisibility.PackageName, false)
254     Вызывает ServerUpdateLevelVisibility(LevelVisibility)
```

<a id="sym-698295"></a>

## AMultiServerBeaconHost::AMultiServerBeaconHost

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHost.cpp, строка 13 · function

```
AMultiServerBeaconHost::AMultiServerBeaconHost(const FObjectInitializer & ObjectInitializer)
```

AST · строки 13–19

```
13 Инициализирует — : Super(ObjectInitializer)
16 Записывает в NetDriverName значение FName(TEXT("MultiServerNetDriverHost"))
17 Записывает в NetDriverDefinitionName значение FName(TEXT("MultiServerNetDriver"))
18 Записывает в MaxConnections значение 100
```

<a id="sym-698296"></a>

## AMultiServerBeaconHost::InitHost

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHost.cpp, строка 21 · function

```
bool AMultiServerBeaconHost::InitHost()
```

AST · строки 21–62

```
23 Объявляет — FURL URL(nullptr, TEXT(""), TRAVEL_Absolute);
25 Объявляет — FString MultiServerBeaconHostAddr;
26 Если (FParse::Value(FCommandLine::Get(), TEXT("MultiServerHostAddr="), MultiServerBeaconHostAddr) && !MultiServerBeaconHostAddr.IsEmpty())
28   Вызывает URL.AddOption(*FString::Printf(TEXT("multihome=%s"), *MultiServerBeaconHostAddr))
31 Записывает в URL.Port значение ListenPort
32 Если (URL.Valid)
34   Если (InitBase() && NetDriver)
36     Вызывает ensureMsgf(NetDriver->IsA<UMultiServerNetDriver>(), TEXT("Multi-server beacon NetDriver should be a subclass of UMultiServerNetDriver to function correctly. Check the NetDriverDefinition for MultiServerNetDriver."))
39     Вызывает NetDriver->SetUsingRemoteObjectReferences(!!UE_WITH_REMOTE_OBJECT_HANDLE && GMultiServerAllowRemoteObjectReferences)
40     Вызывает NetDriver->SetReplicateTransactionally(false)
42     Объявляет — FString Error;
43     Если (NetDriver->InitListen(this, URL, bReuseAddressAndPort, Error))
45       Записывает в ListenPort значение URL.Port
46       Вызывает NetDriver->SetWorld(GetWorld())
47       Записывает в NetDriver->Notify значение this
48       Записывает в NetDriver->InitialConnectTimeout значение BeaconConnectionInitialTimeout
49       Записывает в NetDriver->ConnectionTimeout значение BeaconConnectionTimeout
50       Возвращает true
52     Иначе
55       Вызывает UE_LOGF(LogBeacon, Log, "AMultiServerBeaconHost::InitHost failed")
56       Вызывает OnFailure(EBeaconFailureReason::InitFailure, TEXTVIEW("beacon_multiserverhost_init_host_failure"))
61 Возвращает false
```

<a id="sym-698297"></a>

## AMultiServerBeaconHost::AtCapacity

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHost.cpp, строка 64 · function

```
bool AMultiServerBeaconHost::AtCapacity() const
```

AST · строки 64–77

```
66 Объявляет — int32 Count = 0;
68 Перебор — for (UNetConnection* Connection : NetDriver->ClientConnections)
70   Если (Connection && (Connection->GetConnectionState() != USOCK_Closed) && (Connection->OwningActor != nullptr))
72     Операция — ++Count
76 Возвращает (Count >= MaxConnections)
```

<a id="sym-698298"></a>

## AMultiServerBeaconHost::NotifyControlMessage

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHost.cpp, строка 79 · function

```
void AMultiServerBeaconHost::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,FInBunch & Bunch)
```

AST · строки 79–101

```
81 Если (NetDriver->ServerConnection == nullptr)
83   Выбор ветви — switch (MessageType)
85     Ветка NMT_BeaconJoin
87       Если (AtCapacity())
89         Объявляет — FString ErrorMsg = TEXT("MultiServer beacon at capacity.");
90         Вызывает UE_LOGF(LogBeacon, Log, "%ls: %ls", *Connection->GetName(), *ErrorMsg)
91         Вызывает FNetControlMessage<NMT_Failure>::Send(Connection, ErrorMsg)
92         Вызывает Connection->FlushNet(true)
93         Вызывает Connection->Close()
94         Завершает вызов без значения
96       Выходит из ближайшего цикла или switch — break;
100 Вызывает Super::NotifyControlMessage(Connection, MessageType, Bunch)
```

<a id="sym-698299"></a>

## AMultiServerBeaconHost::AMultiServerBeaconHost

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHost.h, строка 18 · prototype

```
AMultiServerBeaconHost::AMultiServerBeaconHost(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0699.md#sym-698295)

<a id="sym-698300"></a>

## AMultiServerBeaconHost::InitHost

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHost.h, строка 20 · prototype

```
bool AMultiServerBeaconHost::InitHost()
```

[Разбор связанной реализации](symbols-0699.md#sym-698296)

<a id="sym-698301"></a>

## AMultiServerBeaconHost::NotifyControlMessage

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHost.h, строка 21 · prototype

```
void AMultiServerBeaconHost::NotifyControlMessage(UNetConnection * Connection,uint8 MessageType,FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-0699.md#sym-698298)

<a id="sym-698302"></a>

## AMultiServerBeaconHost::AtCapacity

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHost.h, строка 24 · prototype

```
bool AMultiServerBeaconHost::AtCapacity() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698297)

Комментарий исходника

```
@return Whether or not this Node already has the maximum number of allowable connections.
```

<a id="sym-698303"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHostObject.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY(LogMultiServerBeacon)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-698304"></a>

## AMultiServerBeaconHostObject::AMultiServerBeaconHostObject

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHostObject.cpp, строка 12 · function

```
AMultiServerBeaconHostObject::AMultiServerBeaconHostObject(const FObjectInitializer & ObjectInitializer)
```

AST · строки 12–16

```
12 Инициализирует — : Super(ObjectInitializer)
15 Вызывает SetClientBeaconActorClass(AMultiServerBeaconClient::StaticClass())
```

<a id="sym-698305"></a>

## AMultiServerBeaconHostObject::SetClientBeaconActorClass

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHostObject.cpp, строка 18 · function

```
void AMultiServerBeaconHostObject::SetClientBeaconActorClass(TSubclassOf<AOnlineBeaconClient> InClientBeaconActorClass)
```

AST · строки 18–22

```
20 Записывает в ClientBeaconActorClass значение InClientBeaconActorClass
21 Записывает в BeaconTypeName значение ClientBeaconActorClass->GetName()
```

<a id="sym-698306"></a>

## AMultiServerBeaconHostObject::OnClientConnected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHostObject.cpp, строка 24 · function

```
void AMultiServerBeaconHostObject::OnClientConnected(AOnlineBeaconClient * NewClientActor,UNetConnection * ClientConnection)
```

AST · строки 24–38

```
26 Вызывает Super::OnClientConnected(NewClientActor, ClientConnection)
28 Вызывает UE_LOGF(LogMultiServerBeacon, Verbose, "AMultiServerBeaconHostObject::OnClientConnected: num client actors connected is %d", ClientActors.Num())
30 Вызывает ClientConnection->SetUnlimitedBunchSizeAllowed(true)
32 Если (AMultiServerBeaconClient* MultiServerClient = Cast<AMultiServerBeaconClient>(NewClientActor))
34   Вызывает MultiServerClient->SetOwningNode(OwningNode)
36   Вызывает MultiServerClient->ClientPeerConnected(OwningNode->GetLocalPeerId(), MultiServerClient)
```

<a id="sym-698307"></a>

## AMultiServerBeaconHostObject::NotifyClientDisconnected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHostObject.cpp, строка 40 · function

```
void AMultiServerBeaconHostObject::NotifyClientDisconnected(AOnlineBeaconClient * LeavingClientActor)
```

AST · строки 40–45

```
42 Вызывает Super::NotifyClientDisconnected(LeavingClientActor)
44 Вызывает UE_LOGF(LogMultiServerBeacon, Verbose, "AMultiServerBeaconHostObject::NotifyClientDisconnected: num client actors connected is %d", ClientActors.Num())
```

<a id="sym-698308"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHostObject.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMultiServerBeacon,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-698309"></a>

## AMultiServerBeaconHostObject::AMultiServerBeaconHostObject

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHostObject.h, строка 19 · prototype

```
AMultiServerBeaconHostObject::AMultiServerBeaconHostObject(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0699.md#sym-698304)

<a id="sym-698310"></a>

## AMultiServerBeaconHostObject::SetClientBeaconActorClass

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHostObject.h, строка 21 · prototype

```
void AMultiServerBeaconHostObject::SetClientBeaconActorClass(TSubclassOf<AOnlineBeaconClient> InClientBeaconActorClass)
```

[Разбор связанной реализации](symbols-0699.md#sym-698305)

<a id="sym-698311"></a>

## AMultiServerBeaconHostObject::SetOwningNode

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHostObject.h, строка 22 · function

```
void AMultiServerBeaconHostObject::SetOwningNode(UMultiServerNode * InOwningNode)
```

Выполняет присваивание OwningNode из InOwningNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–22

```
22 Записывает в OwningNode значение InOwningNode
```

<a id="sym-698312"></a>

## AMultiServerBeaconHostObject::OnClientConnected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHostObject.h, строка 24 · prototype

```
void AMultiServerBeaconHostObject::OnClientConnected(AOnlineBeaconClient * NewClientActor,UNetConnection * ClientConnection)
```

[Разбор связанной реализации](symbols-0699.md#sym-698306)

<a id="sym-698313"></a>

## AMultiServerBeaconHostObject::NotifyClientDisconnected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerBeaconHostObject.h, строка 26 · prototype

```
void AMultiServerBeaconHostObject::NotifyClientDisconnected(AOnlineBeaconClient * LeavingClientActor)
```

[Разбор связанной реализации](symbols-0699.md#sym-698307)

<a id="sym-698314"></a>

## UMultiServerNetDriver::SetWorld

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNetDriver.cpp, строка 7 · function

```
void UMultiServerNetDriver::SetWorld(UWorld * InWorld)
```

AST · строки 7–13

```
9 Вызывает Super::SetWorld(InWorld)
12 Вызывает UnregisterTickEvents(InWorld)
```

<a id="sym-698315"></a>

## UMultiServerNetDriver::SetWorld

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNetDriver.h, строка 31 · prototype

```
void UMultiServerNetDriver::SetWorld(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0699.md#sym-698314)

<a id="sym-698316"></a>

## UMultiServerNode::ParseCommandLineIntoCreateParams

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 19 · function

```
void UMultiServerNode::ParseCommandLineIntoCreateParams(FMultiServerNodeCreateParams & InOutParams)
```

AST · строки 19–34

```
21 Вызывает FParse::Value(FCommandLine::Get(), TEXT("MultiServerLocalId="), InOutParams.LocalPeerId)
22 Вызывает FParse::Value(FCommandLine::Get(), TEXT("MultiServerListenPort="), InOutParams.ListenPort)
24 Объявляет — FString PeerAddressesString;
25 Вызывает FParse::Value(FCommandLine::Get(), TEXT("MultiServerPeers="), PeerAddressesString, false)
27 Вызывает PeerAddressesString.ParseIntoArray(InOutParams.PeerAddresses, TEXT(","), true)
29 Вызывает FParse::Value(FCommandLine::Get(), TEXT("MultiServerNumServers="), InOutParams.NumServers)
30 Если (InOutParams.NumServers < 1)
32   Записывает в InOutParams.NumServers значение InOutParams.PeerAddresses.Num()
```

<a id="sym-698317"></a>

## UMultiServerNode::UMultiServerNode

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 36 · function

```
UMultiServerNode::UMultiServerNode()
```

AST · строки 36–41

```
37 Инициализирует — : UObject()
39 Записывает в RetryConnectDelay значение 0.5f
40 Записывает в RetryConnectMaxDelay значение 30.0f
```

<a id="sym-698318"></a>

## UMultiServerNode::AreAllServersConnected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 43 · function

```
bool UMultiServerNode::AreAllServersConnected() const
```

AST · строки 43–52

```
45 Если (NumExpectedServers <= 1)
47   Возвращает true
50 Объявляет — const bool bAllPeersAcknowledged = GetConnectionCount() >= GetNumExpectedConnections();
51 Возвращает bAllPeersAcknowledged
```

<a id="sym-698319"></a>

## UMultiServerNode::Create

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 54 · function

```
UMultiServerNode * UMultiServerNode::Create(const FMultiServerNodeCreateParams & Params)
```

AST · строки 54–71

```
56 Объявляет — UMultiServerNode* NewNode = NewObject<UMultiServerNode>(Params.World);
57 Объявляет — const bool bResult = NewNode->RegisterServer(Params);
59 Если (bResult)
61   Вызывает NewNode->RegisterTickEvents()
62   Возвращает NewNode
64 Иначе
67   Вызывает NewNode->MarkAsGarbage()
70 Возвращает nullptr
```

<a id="sym-698320"></a>

## UMultiServerNode::BeginDestroy

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 73 · function

```
void UMultiServerNode::BeginDestroy()
```

AST · строки 73–78

```
75 Вызывает UnregisterTickEvents()
77 Вызывает Super::BeginDestroy()
```

<a id="sym-698321"></a>

## UMultiServerNode::RegisterServer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 80 · function

```
bool UMultiServerNode::RegisterServer(const FMultiServerNodeCreateParams & Params)
```

AST · строки 80–240

```
82 Если (Params.World == nullptr)
84   Вызывает UE_LOGF(LogMultiServerReplication, Warning, "UMultiServerNode::RegisterServer: null world - failed to register.")
85   Возвращает false
88 Если (Params.LocalPeerId.IsEmpty())
90   Вызывает UE_LOGF(LogMultiServerReplication, Warning, "UMultiServerNode::RegisterServer: no MultiServerLocalId specified - required for multiserver to work properly.")
91   Возвращает false
94 Записывает в NumExpectedServers значение Params.NumServers
95 Записывает в LocalPeerId значение Params.LocalPeerId
96 Записывает в UserBeaconClass значение Params.UserBeaconClass
97 Записывает в OnMultiServerConnectedEvent значение Params.OnMultiServerConnected
99 Если (Params.ListenPort == 0)
101   Вызывает UE_LOGF(LogMultiServerReplication, Log, "UMultiServerNode::RegisterServer: no listen port specified, not listening.")
103 Иначе
105   Вызывает UE_LOGF(LogMultiServerReplication, Log, "UMultiServerNode::RegisterServer: setting up host beacon for %ls.", ToCStr(LocalPeerId))
108   Если (ensureMsgf(BeaconHost == nullptr, TEXT("UMultiServerNode::RegisterServer: BeaconHost already created.")))
111     Записывает в BeaconHost значение Params.World->SpawnActor<AMultiServerBeaconHost>(AMultiServerBeaconHost::StaticClass())
112     Вызывает check(BeaconHost)
114     Записывает в BeaconHost->ListenPort значение Params.ListenPort
116     Объявляет — bool bBeaconInit = false;
117     Если (BeaconHost->InitHost())
119       Записывает в BeaconHostObject значение Params.World->SpawnActor<AMultiServerBeaconHostObject>(AMultiServerBeaconHostObject::StaticClass())
120       Вызывает check(BeaconHostObject)
122       Вызывает BeaconHostObject->SetClientBeaconActorClass(Params.UserBeaconClass)
123       Вызывает BeaconHostObject->SetOwningNode(this)
125       Вызывает BeaconHost->RegisterHost(BeaconHostObject)
126       Вызывает BeaconHost->PauseBeaconRequests(false)
128     Иначе
130       Вызывает UE_LOGF(LogMultiServerReplication, Warning, "Failed to init multiserver host beacon %ls", *BeaconHost->GetName())
131       Возвращает false
138 Если (Params.PeerAddresses.Num() == 0)
140   Вызывает UE_LOGF(LogMultiServerReplication, Log, "UMultiServerNode::RegisterServer: no peers specified, not connecting to any. LocalPeerId %ls", ToCStr(LocalPeerId))
142 Иначе
145   Объявляет — TArray<FString> SortedPeerAddresses = Params.PeerAddresses;
146   Вызывает Algo::Sort(SortedPeerAddresses)
149   Объявляет — FString ListenIp = Params.ListenIp.IsEmpty() ? TEXT("127.0.0.1") : Params.ListenIp;
152   Объявляет — const int32 LocalIndex = SortedPeerAddresses.IndexOfByPredicate([&ListenIp, &Params](const FString& PeerAddress) { FURL PeerURL(nullptr, ToCStr(PeerAddress), ETravelType::TRAVEL_Absolute); return PeerURL.Host.Equals(ListenIp) && PeerURL.Port == Params.ListenPort; });
158   Если (LocalIndex == INDEX_NONE)
160     Вызывает UE_LOGF(LogMultiServerReplication, Error, "Failed to find this local server instance in PeerAddresses list. Address: %ls:%hu. Not connecting to peers.", ToCStr(ListenIp), Params.ListenPort)
161     Возвращает false
193   Объявляет — const int32 CeilConnections = FMath::CeilToInt((Params.PeerAddresses.Num() - 1) / 2.0f);
194   Объявляет — const int32 FloorConnections = FMath::FloorToInt((Params.PeerAddresses.Num() - 1) / 2.0f);
200   Объявляет — const int32 NumToConnectTo = LocalIndex < (Params.PeerAddresses.Num() / 2) ? CeilConnections : FloorConnections;
202   Вызывает UE_LOGF(LogMultiServerReplication, Log, "Connecting to %d other peers.", NumToConnectTo)
204   Цикл — for (int32 RemotePeerCount = 0; RemotePeerCount < NumToConnectTo; ++RemotePeerCount)
206     Объявляет — const int32 RemotePeerIndex = (LocalIndex + RemotePeerCount + 1) % Params.PeerAddresses.Num();
207     Если (!ensure(SortedPeerAddresses.IsValidIndex(RemotePeerIndex)))
209       Вызывает UE_LOGF(LogMultiServerReplication, Error, "Peer index %d is out of range. Number of peer addresses: %d.", RemotePeerIndex, Params.PeerAddresses.Num())
210       Переходит к следующей итерации — continue;
213     Объявляет — const FString& PeerAddress = SortedPeerAddresses[RemotePeerIndex];
215     Вызывает UE_LOGF(LogMultiServerReplication, Log, "Connecting to peer at address %ls.", ToCStr(PeerAddress))
216     Если (!PeerAddress.IsEmpty())
218       Объявляет — UMultiServerPeerConnection* Peer = NewObject<UMultiServerPeerConnection>(this);
219       Вызывает Peer->SetOwningNode(this)
220       Вызывает Peer->SetRemoteAddress(PeerAddress)
221       Вызывает Peer->SetLocalPeerId(LocalPeerId)
222       Вызывает Peer->InitClientBeacon()
223       Вызывает PeerConnections.Add(Peer)
228 Если (NumExpectedServers <= 1)
230   Вызывает Params.World->GetTimerManager().SetTimerForNextTick(FTimerDelegate::CreateWeakLambda(this, [this]() { UE_AUTORTFM_ONCOMMIT(this) { BroadcastAllServersConnected(); }; }))
239 Возвращает true
```

<a id="sym-698322"></a>

## UMultiServerNode::RegisterServer::__anon2ccda1820102

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 153 · function

```
UMultiServerNode::RegisterServer::__anon2ccda1820102(const FString& PeerAddress)
```

Лямбда AST · строки 153–156

```
152 Захват лямбды — [&ListenIp, &Params]
154 Объявляет — FURL PeerURL(nullptr, ToCStr(PeerAddress), ETravelType::TRAVEL_Absolute);
155 Возвращает PeerURL.Host.Equals(ListenIp) && PeerURL.Port == Params.ListenPort
```

<a id="sym-698323"></a>

## UMultiServerNode::RegisterServer::__anon2ccda1820202

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 231 · function

```
UMultiServerNode::RegisterServer::__anon2ccda1820202()
```

Лямбда AST · строки 231–236

```
230 Захват лямбды — [this]
232 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this)
235 Операция — ;
```

<a id="sym-698324"></a>

## UMultiServerNode::RegisterTickEvents

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 242 · function

```
void UMultiServerNode::RegisterTickEvents()
```

AST · строки 242–250

```
244 Объявляет — UWorld* World = GetWorld();
245 Если (World)
247   Записывает в TickDispatchDelegateHandle значение World->OnTickDispatch().AddUObject(this, &UMultiServerNode::InternalTickDispatch)
248   Записывает в TickFlushDelegateHandle значение World->OnTickFlush().AddUObject(this, &UMultiServerNode::InternalTickFlush)
```

<a id="sym-698325"></a>

## UMultiServerNode::UnregisterTickEvents

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 252 · function

```
void UMultiServerNode::UnregisterTickEvents()
```

AST · строки 252–260

```
254 Объявляет — UWorld* World = GetWorld();
255 Если (World)
257   Вызывает World->OnTickDispatch().Remove(TickDispatchDelegateHandle)
258   Вызывает World->OnTickFlush().Remove(TickFlushDelegateHandle)
```

<a id="sym-698326"></a>

## UMultiServerNode::InternalTickDispatch

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 262 · function

```
void UMultiServerNode::InternalTickDispatch(float DeltaSeconds)
```

AST · строки 262–272

```
264 Вызывает ForEachNetDriver([DeltaSeconds](UNetDriver* NetDriver) { if (NetDriver->GetWorld()) { NetDriver->TickDispatch(DeltaSeconds); NetDriver->PostTickDispatch(); } })
```

<a id="sym-698327"></a>

## UMultiServerNode::InternalTickDispatch::__anon2ccda1820302

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 265 · function

```
UMultiServerNode::InternalTickDispatch::__anon2ccda1820302(UNetDriver* NetDriver)
```

Лямбда AST · строки 265–271

```
264 Захват лямбды — [DeltaSeconds]
266 Если (NetDriver->GetWorld())
268   Вызывает NetDriver->TickDispatch(DeltaSeconds)
269   Вызывает NetDriver->PostTickDispatch()
```

<a id="sym-698328"></a>

## UMultiServerNode::InternalTickFlush

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 274 · function

```
void UMultiServerNode::InternalTickFlush(float DeltaSeconds)
```

AST · строки 274–284

```
276 Вызывает ForEachNetDriver([DeltaSeconds](UNetDriver* NetDriver) { if (NetDriver->GetWorld()) { NetDriver->TickFlush(DeltaSeconds); NetDriver->PostTickFlush(); } })
```

<a id="sym-698329"></a>

## UMultiServerNode::InternalTickFlush::__anon2ccda1820402

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 277 · function

```
UMultiServerNode::InternalTickFlush::__anon2ccda1820402(UNetDriver* NetDriver)
```

Лямбда AST · строки 277–283

```
276 Захват лямбды — [DeltaSeconds]
278 Если (NetDriver->GetWorld())
280   Вызывает NetDriver->TickFlush(DeltaSeconds)
281   Вызывает NetDriver->PostTickFlush()
```

<a id="sym-698330"></a>

## UMultiServerNode::GetBeaconClientForRemotePeer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 286 · function

```
AMultiServerBeaconClient * UMultiServerNode::GetBeaconClientForRemotePeer(FStringView RemotePeerId) const
```

AST · строки 286–319

```
289 Объявляет — UNetDriver* HostNetDriver = BeaconHost ? BeaconHost->GetNetDriver() : nullptr;
290 Если (HostNetDriver)
292   Перебор — for (UNetConnection* ClientConnection : HostNetDriver->ClientConnections)
294     Объявляет — AMultiServerBeaconClient* BeaconClient = Cast<AMultiServerBeaconClient>(BeaconHost->GetClientActor(ClientConnection));
295     Если (BeaconClient)
297       Если (RemotePeerId.Equals(BeaconClient->GetRemotePeerId(), ESearchCase::IgnoreCase))
299         Возвращает BeaconClient
306 Перебор — for (UMultiServerPeerConnection* Peer : PeerConnections)
308   Объявляет — AMultiServerBeaconClient* Beacon = Peer->BeaconClient;
309   Если (Beacon)
311     Если (RemotePeerId.Equals(Beacon->GetRemotePeerId(), ESearchCase::IgnoreCase))
313       Возвращает Beacon
318 Возвращает nullptr
```

<a id="sym-698331"></a>

## UMultiServerNode::GetBeaconClientForURL

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 321 · function

```
AMultiServerBeaconClient * UMultiServerNode::GetBeaconClientForURL(const FString & InURL) const
```

AST · строки 321–357

```
323 Объявляет — FURL URL(nullptr, ToCStr(InURL), TRAVEL_Absolute);
326 Объявляет — UNetDriver* HostNetDriver = BeaconHost ? BeaconHost->GetNetDriver() : nullptr;
327 Если (HostNetDriver)
329   Перебор — for (UNetConnection* ClientConnection : HostNetDriver->ClientConnections)
331     Если (ClientConnection && ClientConnection->URL.Host.Equals(URL.Host, ESearchCase::IgnoreCase) && ClientConnection->URL.Port == URL.Port)
335       Возвращает Cast<AMultiServerBeaconClient>(BeaconHost->GetClientActor(ClientConnection))
341 Перебор — for (UMultiServerPeerConnection* Peer : PeerConnections)
343   Объявляет — AMultiServerBeaconClient* Beacon = Peer->BeaconClient;
344   Если (Beacon)
346     Объявляет — UNetConnection* ClientConnection = Beacon->GetNetConnection();
347     Если (ClientConnection && ClientConnection->URL.Host.Equals(URL.Host, ESearchCase::IgnoreCase) && ClientConnection->URL.Port == URL.Port)
351       Возвращает Beacon
356 Возвращает nullptr
```

<a id="sym-698332"></a>

## UMultiServerNode::ForEachBeaconClient

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 359 · function

```
void UMultiServerNode::ForEachBeaconClient(TFunctionRef<void (AMultiServerBeaconClient *)> Operation) const
```

AST · строки 359–381

```
361 Объявляет — UNetDriver* HostNetDriver = BeaconHost ? BeaconHost->GetNetDriver() : nullptr;
362 Если (HostNetDriver)
364   Перебор — for (UNetConnection* ClientConnection : HostNetDriver->ClientConnections)
366     Объявляет — AMultiServerBeaconClient* BeaconClient = Cast<AMultiServerBeaconClient>(BeaconHost->GetClientActor(ClientConnection));
367     Если (BeaconClient)
369       Вызывает Operation(BeaconClient)
373 Перебор — for (UMultiServerPeerConnection* Peer : PeerConnections)
375   Объявляет — AMultiServerBeaconClient* BeaconClient = Peer->BeaconClient;
376   Если (BeaconClient)
378     Вызывает Operation(BeaconClient)
```

<a id="sym-698333"></a>

## UMultiServerNode::ForEachNetDriver

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 383 · function

```
void UMultiServerNode::ForEachNetDriver(TFunctionRef<void (UNetDriver *)> Operation) const
```

AST · строки 383–412

```
385 Объявляет — TSet<UNetDriver*> UniqueNetDrivers;
387 Объявляет — UNetDriver* HostNetDriver = BeaconHost ? BeaconHost->GetNetDriver() : nullptr;
388 Если (HostNetDriver)
390   Вызывает UniqueNetDrivers.Add(HostNetDriver)
393 Цикл — for (int32 PeerIndex = 0; PeerIndex < PeerConnections.Num(); PeerIndex++)
395   Объявляет — UMultiServerPeerConnection* Peer = PeerConnections[PeerIndex];
396   Если (AMultiServerBeaconClient* BeaconClient = Peer->BeaconClient)
398     Если (UNetConnection* Connection = BeaconClient->GetNetConnection())
400       Если (UNetDriver* NetDriver = Connection->GetDriver())
402         Вызывает UniqueNetDrivers.Add(NetDriver)
408 Перебор — for (UNetDriver* NetDriver : UniqueNetDrivers)
410   Вызывает Operation(NetDriver)
```

<a id="sym-698334"></a>

## UMultiServerNode::GetConnectionCount

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 414 · function

```
uint32 UMultiServerNode::GetConnectionCount() const
```

AST · строки 414–427

```
416 Объявляет — uint32 ConnectionCount = 0;
418 Вызывает const_cast<UMultiServerNode*>(this)->ForEachBeaconClient([&ConnectionCount](AMultiServerBeaconClient* BeaconClient) { if (!BeaconClient->GetRemotePeerId().IsEmpty()) { ConnectionCount++; } })
426 Возвращает ConnectionCount
```

<a id="sym-698335"></a>

## UMultiServerNode::GetConnectionCount::__anon2ccda1820502

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 419 · function

```
UMultiServerNode::GetConnectionCount::__anon2ccda1820502(AMultiServerBeaconClient* BeaconClient)
```

Лямбда AST · строки 419–424

```
418 Захват лямбды — [&ConnectionCount]
420 Если (!BeaconClient->GetRemotePeerId().IsEmpty())
422   Операция — ConnectionCount++
```

<a id="sym-698336"></a>

## UMultiServerNode::NotifyMultiServerConnected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerNode.cpp, строка 429 · function

```
void UMultiServerNode::NotifyMultiServerConnected(const FString & LocalServerId,const FString & ConnectedRemoteServerId,AMultiServerBeaconClient * ConnectionToServer)
```

Передаёт управление OnMultiServerConnectedEvent.Broadcast с аргументами LocalServerId, ConnectedRemoteServerId, ConnectionToServer. Сам вызов записан как отдельная инструкция.

AST · строки 429–432

```
431 Вызывает OnMultiServerConnectedEvent.Broadcast(LocalServerId, ConnectedRemoteServerId, ConnectionToServer)
```

<a id="sym-698337"></a>

## UMultiServerPeerConnection::UMultiServerPeerConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.cpp, строка 12 · function

```
UMultiServerPeerConnection::UMultiServerPeerConnection()
```

AST · строки 12–16

```
13 Инициализирует — : Super()
14 Пустое тело функции.
```

<a id="sym-698338"></a>

## UMultiServerPeerConnection::InitClientBeacon

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.cpp, строка 18 · function

```
void UMultiServerPeerConnection::InitClientBeacon()
```

AST · строки 18–45

```
20 Вызывает DestroyClientBeacon()
22 Записывает в BeaconClient значение GetWorld()->SpawnActor<AMultiServerBeaconClient>(OwningNode->GetUserBeaconClass())
23 Если (BeaconClient)
25   Вызывает UE_LOGF(LogMultiServerReplication, Verbose, "Created multiserver client beacon %ls.", *BeaconClient->GetName())
27   Вызывает BeaconClient->OnHostConnectionFailure().BindUObject(this, &ThisClass::OnBeaconConnectionFailure)
28   Вызывает BeaconClient->SetOwningNode(OwningNode)
30   Если (!RemoteAddress.IsEmpty())
32     Вызывает BeaconClient->ConnectToServer(RemoteAddress)
34   Иначе
36     Вызывает UE_LOGF(LogMultiServerReplication, Verbose, "Failed to get connection info for client beacon %ls", *BeaconClient->GetName())
37     Вызывает OnBeaconConnectionFailure()
40 Иначе
42   Вызывает UE_LOGF(LogMultiServerReplication, Warning, "Failed to init MultiServer client beacon for %ls", ToCStr(RemoteAddress))
43   Вызывает OnBeaconConnectionFailure()
```

<a id="sym-698339"></a>

## UMultiServerPeerConnection::DestroyClientBeacon

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.cpp, строка 47 · function

```
void UMultiServerPeerConnection::DestroyClientBeacon()
```

AST · строки 47–60

```
49 Вызывает ClearConnectRetryTimer()
51 Если (BeaconClient)
53   Вызывает UE_LOGF(LogMultiServerReplication, Verbose, "Destroying MultiServer beacon client.")
55   Вызывает BeaconClient->OnHostConnectionFailure().Unbind()
57   Вызывает BeaconClient->DestroyBeacon()
58   Записывает в BeaconClient значение nullptr
```

<a id="sym-698340"></a>

## UMultiServerPeerConnection::ClearConnectRetryTimer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.cpp, строка 62 · function

```
void UMultiServerPeerConnection::ClearConnectRetryTimer()
```

AST · строки 62–68

```
64 Если (UWorld* World = GetWorld())
66   Вызывает World->GetTimerManager().ClearTimer(ConnectRetryTimerHandle)
```

<a id="sym-698341"></a>

## UMultiServerPeerConnection::GetRetryDelay

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.cpp, строка 70 · function

```
float UMultiServerPeerConnection::GetRetryDelay()
```

AST · строки 70–86

```
73 Операция — ++ConnectAttemptNum
76 Объявляет — float RetryDelay = FMath::RandRange(0.1f, OwningNode->GetRetryConnectDelay());
78 Если (ConnectAttemptNum > 1)
80   Обновляет RetryDelay операцией += с OwningNode->GetRetryConnectDelay() * FMath::Pow(2.f, ConnectAttemptNum - 1)
83 Записывает в RetryDelay значение FMath::Min(RetryDelay, OwningNode->GetRetryConnectMaxDelay())
85 Возвращает RetryDelay
```

<a id="sym-698342"></a>

## UMultiServerPeerConnection::OnBeaconConnectionFailure

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.cpp, строка 88 · function

```
void UMultiServerPeerConnection::OnBeaconConnectionFailure()
```

AST · строки 88–106

```
90 Вызывает UE_LOGF(LogMultiServerReplication, Log, "MultiServer beacon connection failed.")
92 Вызывает DestroyClientBeacon()
94 Объявляет — float Delay = GetRetryDelay();
96 Вызывает UE_LOGF(LogMultiServerReplication, Log, "MultiServer peer connect retry in %.2f seconds, attempt #%d", Delay, ConnectAttemptNum)
98 Объявляет — UWorld* World = GetWorld();
99 Если (World)
101   Вызывает World->GetTimerManager().SetTimer(ConnectRetryTimerHandle, FTimerDelegate::CreateWeakLambda(this, [this]() { InitClientBeacon(); }), Delay, false)
```

<a id="sym-698343"></a>

## UMultiServerPeerConnection::OnBeaconConnectionFailure::__anon464785180102

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.cpp, строка 102 · function

```
UMultiServerPeerConnection::OnBeaconConnectionFailure::__anon464785180102()
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [this]
103 Вызывает InitClientBeacon()
```

<a id="sym-698344"></a>

## UMultiServerPeerConnection::UMultiServerPeerConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.h, строка 21 · prototype

```
UMultiServerPeerConnection::UMultiServerPeerConnection()
```

[Разбор связанной реализации](symbols-0699.md#sym-698337)

<a id="sym-698345"></a>

## UMultiServerPeerConnection::InitClientBeacon

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.h, строка 23 · prototype

```
void UMultiServerPeerConnection::InitClientBeacon()
```

[Разбор связанной реализации](symbols-0699.md#sym-698338)

<a id="sym-698346"></a>

## UMultiServerPeerConnection::DestroyClientBeacon

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.h, строка 24 · prototype

```
void UMultiServerPeerConnection::DestroyClientBeacon()
```

[Разбор связанной реализации](symbols-0699.md#sym-698339)

<a id="sym-698347"></a>

## UMultiServerPeerConnection::ClearConnectRetryTimer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.h, строка 25 · prototype

```
void UMultiServerPeerConnection::ClearConnectRetryTimer()
```

[Разбор связанной реализации](symbols-0699.md#sym-698340)

<a id="sym-698348"></a>

## UMultiServerPeerConnection::GetRetryDelay

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.h, строка 27 · prototype

```
float UMultiServerPeerConnection::GetRetryDelay()
```

[Разбор связанной реализации](symbols-0699.md#sym-698341)

<a id="sym-698349"></a>

## UMultiServerPeerConnection::OnBeaconConnectionFailure

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.h, строка 29 · prototype

```
void UMultiServerPeerConnection::OnBeaconConnectionFailure()
```

[Разбор связанной реализации](symbols-0699.md#sym-698342)

<a id="sym-698350"></a>

## UMultiServerPeerConnection::SetOwningNode

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.h, строка 34 · function

```
void UMultiServerPeerConnection::SetOwningNode(UMultiServerNode * InOwningNode)
```

Выполняет присваивание OwningNode из InOwningNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 34–34

```
34 Записывает в OwningNode значение InOwningNode
```

<a id="sym-698351"></a>

## UMultiServerPeerConnection::SetRemoteAddress

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.h, строка 35 · function

```
void UMultiServerPeerConnection::SetRemoteAddress(FString InRemoteAddress)
```

AST · строки 35–35

```
35 Записывает в RemoteAddress значение MoveTemp(InRemoteAddress)
```

<a id="sym-698352"></a>

## UMultiServerPeerConnection::SetLocalPeerId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerPeerConnection.h, строка 36 · function

```
void UMultiServerPeerConnection::SetLocalPeerId(FString InLocalPeerId)
```

Выполняет присваивание LocalPeerId из InLocalPeerId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 36–36

```
36 Записывает в LocalPeerId значение InLocalPeerId
```

<a id="sym-698353"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 22 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogNetProxy,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-698354"></a>

## UE::MultiServerProxy::Private::CopyParmsFromFunction

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 26 · function

```
void UE::MultiServerProxy::Private::CopyParmsFromFunction(TArray<uint8> & DestParms,const void * SrcData,int32 Size,const UFunction * Func)
```

AST · строки 26–36

```
28 Вызывает DestParms.SetNumZeroed(Size)
29 Если (Func)
31   Цикл — for (TFieldIterator<FProperty> It(Func); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
33     Вызывает It->CopyCompleteValue_InContainer(DestParms.GetData(), SrcData)
```

<a id="sym-698355"></a>

## UE::MultiServerProxy::Private::FPendingBroadcastRPC::FPendingBroadcastRPC

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 38 · function

```
UE::MultiServerProxy::Private::FPendingBroadcastRPC::FPendingBroadcastRPC(const UFunction * InFunction,const void * InParms,const UObject * InSubObject)
```

AST · строки 38–43

```
39 Инициализирует — : Function(InFunction) , SubObject(InSubObject)
42 Вызывает CopyParmsFromFunction(Parms, InParms, InFunction->ParmsSize, InFunction)
```

<a id="sym-698356"></a>

## UE::MultiServerProxy::Private::FPendingBroadcastRPC::FPendingBroadcastRPC

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 45 · function

```
UE::MultiServerProxy::Private::FPendingBroadcastRPC::FPendingBroadcastRPC(const FPendingBroadcastRPC & Other)
```

AST · строки 45–53

```
46 Инициализирует — : Function(Other.Function) , SubObject(Other.SubObject)
49 Если (Other.Parms.Num() > 0)
51   Вызывает CopyParmsFromFunction(Parms, Other.Parms.GetData(), Other.Parms.Num(), Function.ResolveObjectPtr())
```

<a id="sym-698357"></a>

## UE::MultiServerProxy::Private::FPendingBroadcastRPC::operator =

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 55 · function

```
FPendingBroadcastRPC & UE::MultiServerProxy::Private::FPendingBroadcastRPC::operator =(const FPendingBroadcastRPC & Other)
```

Границы Ctags · строки 55–68

```
57 Если (this != &Other)
59   Вызывает DestroyParms()
60   Записывает в Function значение Other.Function
61   Записывает в SubObject значение Other.SubObject
62   Если (Other.Parms.Num() > 0)
64     Вызывает CopyParmsFromFunction(Parms, Other.Parms.GetData(), Other.Parms.Num(), Function.ResolveObjectPtr())
67 Возвращает *this
```

<a id="sym-698358"></a>

## UE::MultiServerProxy::Private::FPendingBroadcastRPC::~FPendingBroadcastRPC

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 70 · function

```
UE::MultiServerProxy::Private::FPendingBroadcastRPC::~FPendingBroadcastRPC()
```

Передаёт управление DestroyParms без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 70–73

```
72 Вызывает DestroyParms()
```

<a id="sym-698359"></a>

## UE::MultiServerProxy::Private::FPendingBroadcastRPC::DestroyParms

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 75 · function

```
void UE::MultiServerProxy::Private::FPendingBroadcastRPC::DestroyParms()
```

AST · строки 75–92

```
77 Если (Parms.Num() == 0)
79   Завершает вызов без значения
82 Объявляет — const UFunction* Func = Function.ResolveObjectPtrEvenIfGarbage();
83 Если (Func)
85   Цикл — for (TFieldIterator<FProperty> It(Func); It && It->HasAnyPropertyFlags(CPF_Parm); ++It)
87     Вызывает It->DestroyValue_InContainer(Parms.GetData())
91 Вызывает Parms.Reset()
```

<a id="sym-698360"></a>

## UE::MultiServerProxy::Private::ConnectionToString

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 94 · function

```
FString UE::MultiServerProxy::Private::ConnectionToString(const UNetConnection * Connection)
```

AST · строки 94–104

```
96 Если (Connection)
98   Возвращает FString::Printf(TEXT("%s:%s"), *GetNameSafe(Connection->GetDriver()), *GetNameSafe(Connection))
100 Иначе
102   Возвращает FString::Printf(TEXT("None:None"))
```

<a id="sym-698361"></a>

## UE::MultiServerProxy::Private::PlayerControllerToString

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 106 · function

```
FString UE::MultiServerProxy::Private::PlayerControllerToString(const APlayerController * PlayerController)
```

AST · строки 106–116

```
108 Если (PlayerController)
110   Возвращает FString::Printf(TEXT("%s:%s"), *GetNameSafe(PlayerController), *GetNameSafe(PlayerController->GetClass()))
112 Иначе
114   Возвращает FString::Printf(TEXT("None:None"))
```

<a id="sym-698362"></a>

## UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap::FScopedPlayerControllerPlayerSwap

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 145 · function

```
UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap::FScopedPlayerControllerPlayerSwap(APlayerController * InPlayerController,UProxyNetDriver * InProxyNetDriver)
```

AST · строки 145–159

```
146 Инициализирует — : PlayerController(InPlayerController)
148 Если (PlayerController && InProxyNetDriver)
150   Если (ULocalPlayer* OwningPlayer = Cast<ULocalPlayer>(PlayerController->Player))
152     Если (UNetConnection* ProxyConnection = InProxyNetDriver->GetProxyConnectionForPlayer(OwningPlayer))
154       Записывает в OriginalPlayer значение PlayerController->Player
155       Записывает в PlayerController->Player значение ProxyConnection
```

<a id="sym-698363"></a>

## UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap::~FScopedPlayerControllerPlayerSwap

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 161 · function

```
UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap::~FScopedPlayerControllerPlayerSwap()
```

AST · строки 161–167

```
163 Если (OriginalPlayer)
165   Записывает в PlayerController->Player значение OriginalPlayer
```

<a id="sym-698364"></a>

## UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap::FScopedPlayerControllerPlayerSwap

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 169 · prototype

```
UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap::FScopedPlayerControllerPlayerSwap(const FScopedPlayerControllerPlayerSwap &)
```

Явное объявление · строки 169–169

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-698365"></a>

## UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap::operator =

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 170 · prototype

```
FScopedPlayerControllerPlayerSwap & UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap::operator =(const FScopedPlayerControllerPlayerSwap &)
```

Явное объявление · строки 170–170

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-698366"></a>

## UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap::FScopedPlayerControllerPlayerSwap

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 171 · prototype

```
UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap::FScopedPlayerControllerPlayerSwap(FScopedPlayerControllerPlayerSwap &&)
```

Явное объявление · строки 171–171

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-698367"></a>

## UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap::operator =

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 172 · prototype

```
FScopedPlayerControllerPlayerSwap & UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap::operator =(FScopedPlayerControllerPlayerSwap &&)
```

Явное объявление · строки 172–172

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-698368"></a>

## FProxyNetGUIDCache::FProxyNetGUIDCache

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 206 · function

```
FProxyNetGUIDCache::FProxyNetGUIDCache(UNetDriver * NetDriver)
```

AST · строки 206–209

```
206 Инициализирует — : FNetGUIDCache(NetDriver)
207 Пустое тело функции.
```

<a id="sym-698369"></a>

## FProxyNetGUIDCache::AssignNewNetGUID_Server

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 211 · function

```
FNetworkGUID FProxyNetGUIDCache::AssignNewNetGUID_Server(UObject * Object)
```

Возвращает результат LookupNetGUIDFromBackendCache с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 211–220

```
219 Возвращает LookupNetGUIDFromBackendCache(Object)
```

<a id="sym-698370"></a>

## FProxyNetGUIDCache::AssignNewNetGUIDFromPath_Server

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 222 · function

```
FNetworkGUID FProxyNetGUIDCache::AssignNewNetGUIDFromPath_Server(const FString & PathName,UObject * ObjOuter,UClass * ObjClass)
```

AST · строки 222–226

```
224 Вызывает ensureMsgf(0, TEXT("UProxyNetDriver does not support assinging NetGUIDs from a path."))
225 Возвращает FNetworkGUID::GetDefault()
```

<a id="sym-698371"></a>

## FProxyNetGUIDCache::LookupNetGUIDFromBackendCache

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 228 · function

```
FNetworkGUID FProxyNetGUIDCache::LookupNetGUIDFromBackendCache(UObject * Object)
```

AST · строки 228–264

```
230 Объявляет — UProxyNetDriver* ProxyNetDriver = Cast<UProxyNetDriver>(Driver);
232 Если (ensureMsgf(ProxyNetDriver, TEXT("FProxyNetGUIDCache is only intended to be used by UProxyNetDriver")))
234   Объявляет — TSharedPtr<FNetGUIDCache> BackendGuidCache = ProxyNetDriver->GetSharedBackendNetGuidCache();
235   Если (ensure(BackendGuidCache))
237     Объявляет — FNetworkGUID MatchingNetGUID = BackendGuidCache->GetNetGUID(Object);
238     Если (MatchingNetGUID.IsValid())
241       Вызывает ensure(!GetNetGUID(Object).IsValid())
243       Вызывает UE_LOGF(LogNetProxy, Verbose, "NetGUID: Registering NetGUID %ls for object %ls found in the shared NetGUID cache.", *MatchingNetGUID.ToString(), *Object->GetName())
244       Вызывает RegisterNetGUID_Server(MatchingNetGUID, Object)
245       Возвращает MatchingNetGUID
247     Иначе
251       Если (ensureMsgf(Object->IsNameStableForNetworking(), TEXT("NetGUID: Failed to find a NetGUID for dynamic object %s in the shared NetGUID cache."), *Object->GetName()))
256         Вызывает UE_LOGF(LogNetProxy, Verbose, "NetGUID: Static object %ls in not in the shared NetGUID cache yet.", *Object->GetName())
257         Возвращает FNetworkGUID::GetDefault()
263 Возвращает FNetworkGUID()
```

<a id="sym-698372"></a>

## FProxyBackendNetGUIDCache::FProxyBackendNetGUIDCache

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 266 · function

```
FProxyBackendNetGUIDCache::FProxyBackendNetGUIDCache(UNetDriver * NetDriver)
```

AST · строки 266–269

```
266 Инициализирует — : FNetGUIDCache(NetDriver)
267 Пустое тело функции.
```

<a id="sym-698373"></a>

## FProxyBackendNetGUIDCache::IsNetGUIDAuthority

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 271 · function

```
bool FProxyBackendNetGUIDCache::IsNetGUIDAuthority() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 271–277

```
276 Возвращает false
```

<a id="sym-698374"></a>

## UGameServerNotify::NotifyAcceptedConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 279 · function

```
void UGameServerNotify::NotifyAcceptedConnection(class UNetConnection * Connection)
```

AST · строки 279–282

```
280 Пустое тело функции.
```

<a id="sym-698375"></a>

## UGameServerNotify::NotifyAcceptingConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 284 · function

```
EAcceptConnection::Type UGameServerNotify::NotifyAcceptingConnection()
```

AST · строки 284–287

```
286 Возвращает EAcceptConnection::Accept
```

<a id="sym-698376"></a>

## UGameServerNotify::NotifyAcceptingChannel

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 289 · function

```
bool UGameServerNotify::NotifyAcceptingChannel(class UChannel * Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 289–292

```
291 Возвращает true
```

<a id="sym-698377"></a>

## UGameServerNotify::NotifyControlMessage

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 294 · function

```
void UGameServerNotify::NotifyControlMessage(UNetConnection * GameServerConnection,uint8 MessageType,class FInBunch & Bunch)
```

AST · строки 294–329

```
299 Если (MessageType == NMT_CloseChildConnection)
301   Объявляет — int32 NetPlayerIndexToClose;
302   Если (FNetControlMessage<NMT_CloseChildConnection>::Receive(Bunch, NetPlayerIndexToClose))
304     Вызывает UE_LOGF(LogNet, Log, "Received NMT_CloseChildConnection with NetPlayerIndex %d", NetPlayerIndexToClose)
306     Если (UChildConnection* ChildConnection = GameServerConnection->GetChildConnectionWithNetPlayerIndex(NetPlayerIndexToClose))
309       Вызывает ChildConnection->CloseAndRemoveChild(UE::Net::ECloseChildFlags::None)
311     Иначе
313       Вызывает UE_LOGF(LogNet, Warning, "Unable to find a child connection matching NetPlayerIndex %d", NetPlayerIndexToClose)
317 Иначе
319   Вызывает Super::NotifyControlMessage(GameServerConnection, MessageType, Bunch)
322 Если (MessageType == NMT_Welcome)
327   Вызывает SendJoinWithFlags(Flags)
```

<a id="sym-698378"></a>

## UGameServerNotify::SetProxyNetDriver

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 331 · function

```
void UGameServerNotify::SetProxyNetDriver(TObjectPtr<class UProxyNetDriver> InProxyNetDriver)
```

Выполняет присваивание ProxyNetDriver из InProxyNetDriver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 331–334

```
333 Записывает в ProxyNetDriver значение InProxyNetDriver
```

<a id="sym-698379"></a>

## UGameServerNotify::SetFirstPlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 336 · function

```
void UGameServerNotify::SetFirstPlayer(TObjectPtr<ULocalPlayer> Player)
```

Выполняет присваивание FirstPlayer из Player. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 336–339

```
338 Записывает в FirstPlayer значение Player
```

<a id="sym-698380"></a>

## UGameServerNotify::GetFirstGamePlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 341 · function

```
ULocalPlayer * UGameServerNotify::GetFirstGamePlayer()
```

AST · строки 341–344

```
343 Возвращает FirstPlayer
```

<a id="sym-698381"></a>

## UProxyListenerNotify::SetProxyNetDriver

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 346 · function

```
void UProxyListenerNotify::SetProxyNetDriver(TObjectPtr<class UProxyNetDriver> InProxyNetDriver)
```

Выполняет присваивание ProxyNetDriver из InProxyNetDriver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 346–349

```
348 Записывает в ProxyNetDriver значение InProxyNetDriver
```

<a id="sym-698382"></a>

## UProxyListenerNotify::NotifyAcceptedConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 351 · function

```
void UProxyListenerNotify::NotifyAcceptedConnection(class UNetConnection * Connection)
```

AST · строки 351–354

```
352 Пустое тело функции.
```

<a id="sym-698383"></a>

## UProxyListenerNotify::NotifyAcceptingConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 356 · function

```
EAcceptConnection::Type UProxyListenerNotify::NotifyAcceptingConnection()
```

AST · строки 356–359

```
358 Возвращает EAcceptConnection::Accept
```

<a id="sym-698384"></a>

## UProxyListenerNotify::NotifyAcceptingChannel

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 361 · function

```
bool UProxyListenerNotify::NotifyAcceptingChannel(class UChannel * Channel)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 361–364

```
363 Возвращает true
```

<a id="sym-698385"></a>

## UProxyListenerNotify::NotifyControlMessage

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 366 · function

```
void UProxyListenerNotify::NotifyControlMessage(UNetConnection * ProxyConnection,uint8 MessageType,class FInBunch & Bunch)
```

AST · строки 366–400

```
368 Вызывает check(ProxyNetDriver)
371 Если (MessageType == NMT_Join)
373   Если (ProxyNetDriver->bRandomizePrimaryGameServerForNextClient)
375     Записывает в ProxyNetDriver->PrimaryGameServerForNextClient значение FMath::RandHelper(ProxyNetDriver->GetGameServerConnectionCount())
376     Записывает в ProxyNetDriver->bRandomizePrimaryGameServerForNextClient значение false
380   Цикл — for (int32 Index = 0; Index < ProxyNetDriver->GetGameServerConnectionCount(); Index++)
382     Объявляет — UE::Net::EJoinFlags Flags = UE::Net::EJoinFlags::NoPawn;
383     Если (Index == ProxyNetDriver->PrimaryGameServerForNextClient)
385       Вызывает EnumRemoveFlags(Flags, UE::Net::EJoinFlags::NoPawn)
387     Вызывает ConnectToGameServer(ProxyConnection, ProxyNetDriver->PrimaryGameServerForNextClient, ProxyNetDriver->GetGameServerConnection(Index), Flags)
390   Если (ProxyNetDriver->bCyclePrimaryGameServer)
392     Записывает в ProxyNetDriver->PrimaryGameServerForNextClient значение (ProxyNetDriver->PrimaryGameServerForNextClient + 1) % ProxyNetDriver->GetGameServerConnectionCount()
395 Иначе
398   Вызывает ProxyNetDriver->GetWorld()->NotifyControlMessage(ProxyConnection, MessageType, Bunch)
```

<a id="sym-698386"></a>

## UProxyListenerNotify::ConnectToGameServer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 402 · function

```
void UProxyListenerNotify::ConnectToGameServer(UNetConnection * ProxyConnection,int32 GameServerConnectionStateIndex,FGameServerConnectionState * GameServerConnectionState,UE::Net::EJoinFlags Flags)
```

AST · строки 402–548

```
409 Если (GameServerConnectionState->NetDriver == nullptr)
412   Объявляет — static int32 GameServerDriverId = 0;
414   Записывает в GameServerConnectionState->World значение ProxyNetDriver->GetWorld()
415   Записывает в GameServerConnectionState->NetDriverName значение FName(*FString::Printf(TEXT("ProxyToGameServer-%d"), GameServerDriverId++))
417   Вызывает GEngine->CreateNamedNetDriver(ProxyNetDriver->GetWorld(), GameServerConnectionState->NetDriverName, "ProxyBackendNetDriver")
418   Записывает в GameServerConnectionState->NetDriver значение Cast<UProxyBackendNetDriver>(GEngine->FindNamedNetDriver(GameServerConnectionState->World, GameServerConnectionState->NetDriverName))
420   Вызывает ensure(GameServerConnectionState->NetDriver)
422   Вызывает GameServerConnectionState->NetDriver->SetWorld(ProxyNetDriver->GetWorld())
423   Вызывает GameServerConnectionState->NetDriver->SetProxyNetDriver(ProxyNetDriver)
424   Записывает в GameServerConnectionState->NetDriver->GuidCache значение ProxyNetDriver->GetSharedBackendNetGuidCache()
426   Вызывает UE_LOGF(LogNetProxy, Log, "Created a Proxy Game Server NetDriver (name=%ls, url=%ls)", *GameServerConnectionState->NetDriver->GetName(), *GameServerConnectionState->GameServerURL.ToString())
429 Объявляет — UNetConnection* GameServerConnection = GameServerConnectionState->NetDriver->ServerConnection;
430 Объявляет — const bool bIsFirstGameServerConnection = (GameServerConnection == nullptr);
431 Если (bIsFirstGameServerConnection)
433   Объявляет — const uint32 ParentClientHandshakeId = ProxyNetDriver->GetNextClientHandshakeId();
439   Объявляет — const FPlatformUserId DummyClientId = FPlatformUserId::CreateFromInternalId(ProxyNetDriver->GetNextGameServerClientId());
440   Объявляет — ULocalPlayer* DummyPlayer = NewObject<ULocalPlayer>(GEngine, GEngine->LocalPlayerClass);
441   Вызывает DummyPlayer->SetConnectionIdentifier(ParentClientHandshakeId)
442   Вызывает ProxyNetDriver->GetWorld()->GetGameInstance()->UGameInstance::AddLocalPlayer(DummyPlayer, DummyClientId)
444   Объявляет — FURL URL = GameServerConnectionState->GameServerURL;
446   Объявляет — const FString GameLoginOptions = DummyPlayer->GetGameLoginOptions();
447   Если (!GameLoginOptions.IsEmpty())
449     Вызывает URL.AddOption(*GameLoginOptions)
452   Вызывает URL.AddOption(*FString::Printf(TEXT("HandshakeId=%u"), ParentClientHandshakeId))
455   Вызывает URL.AddOption(TEXT("Proxy"))
458   Записывает в GameServerConnectionState->GameServerNotify значение NewObject<UGameServerNotify>()
459   Вызывает GameServerConnectionState->GameServerNotify->Initialize(URL)
460   Вызывает GameServerConnectionState->GameServerNotify->InitNetDriver(GameServerConnectionState->NetDriver)
461   Вызывает GameServerConnectionState->GameServerNotify->SetFirstPlayer(DummyPlayer)
462   Вызывает GameServerConnectionState->GameServerNotify->SetProxyNetDriver(ProxyNetDriver)
463   Вызывает GameServerConnectionState->GameServerNotify->SetFlags(UE::Net::EJoinFlags::NoPawn)
464   Записывает в GameServerConnection значение GameServerConnectionState->NetDriver->ServerConnection
468   Записывает в GameServerConnectionState->NetDriver->Notify значение GameServerConnectionState->GameServerNotify
470   Вызывает UE_LOGF(LogNetProxy, Log, "Connecting to game server (parent): %ls:%ls -> %ls (player=%ls client_handshake_id=%u)", *ProxyConnection->GetDriver()->GetName(), *ProxyConnection->GetName(), *GameServerConnection->GetDriver()->GetName(), *DummyPlayer->GetName(), ParentClientHandshakeId)
479 Объявляет — const uint32 ChildClientHandshakeId = ProxyNetDriver->GetNextClientHandshakeId();
482 Объявляет — const FPlatformUserId GameServerClientId = FPlatformUserId::CreateFromInternalId(ProxyNetDriver->GetNextGameServerClientId());
483 Объявляет — ULocalPlayer* NewPlayer = NewObject<ULocalPlayer>(GEngine, GEngine->LocalPlayerClass);
484 Вызывает NewPlayer->SetConnectionIdentifier(ChildClientHandshakeId)
485 Вызывает ProxyNetDriver->GetWorld()->GetGameInstance()->UGameInstance::AddLocalPlayer(NewPlayer, GameServerClientId)
490 Вызывает NewPlayer->SetCachedUniqueNetId(ProxyConnection->PlayerId)
492 Объявляет — FGameServerSplitJoinRequest Request;
493 Записывает в Request.Player значение NewPlayer
494 Записывает в Request.Flags значение Flags
495 Записывает в Request.ClientHandshakeId значение ChildClientHandshakeId
498 Если (GameServerConnectionState->NetDriver->ServerConnection->GetConnectionState() == USOCK_Open)
500   Вызывает GameServerConnectionState->PendingSplitJoinRequests.Add(Request)
501   Вызывает ProxyNetDriver->FlushSplitJoinRequests(GameServerConnectionState)
503   Вызывает UE_LOGF(LogNetProxy, Log, "Connecting to game server (multiplexed): %ls:%ls -> %ls (player=%ls client_handshake_id=%u", *ProxyConnection->GetDriver()->GetName(), *ProxyConnection->GetName(), *GameServerConnection->GetDriver()->GetName(), *NewPlayer->GetName(), Request.ClientHandshakeId)
510 Иначе
512   Вызывает GameServerConnectionState->PendingSplitJoinRequests.Add(Request)
514   Вызывает UE_LOGF(LogNetProxy, Log, "Connecting to game server (queued multiplexed): %ls:%ls -> %ls (player=%ls client_handshake_id=%u)", *ProxyConnection->GetDriver()->GetName(), *ProxyConnection->GetName(), *GameServerConnection->GetDriver()->GetName(), *NewPlayer->GetName(), Request.ClientHandshakeId)
522 Вызывает GameServerConnectionState->Players.Add(NewPlayer)
527 Объявляет — FMultiServerProxyInternalConnectionRoute Route;
528 Записывает в Route.ClientHandshakeId значение ChildClientHandshakeId
529 Записывает в Route.ProxyConnection значение ProxyConnection
530 Записывает в Route.ParentGameServerConnection значение GameServerConnection
531 Записывает в Route.GameServerConnection значение nullptr
532 Записывает в Route.Player значение NewPlayer
533 Записывает в Route.PlayerController значение nullptr
534 Записывает в Route.LastUpdateViewTargetSec значение 0.0
535 Записывает в Route.LastViewTargetPos значение FVector(0, 0, 0)
537 Если (!EnumHasAllFlags(Flags, UE::Net::EJoinFlags::NoPawn))
539   Записывает в Route.State значение EProxyConnectionState::ConnectingPrimary
541 Иначе
543   Записывает в Route.State значение EProxyConnectionState::Connecting
546 Вызывает ProxyNetDriver->InternalRoutes.Add(ChildClientHandshakeId, Route)
```

<a id="sym-698387"></a>

## UProxyBackendNetConnection::HandleClientPlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 550 · function

```
void UProxyBackendNetConnection::HandleClientPlayer(APlayerController * NewPlayerController,UNetConnection * GameServerConnection)
```

AST · строки 550–588

```
552 Вызывает Super::HandleClientPlayer(NewPlayerController, GameServerConnection)
554 Записывает в NewPlayerController->NetConnection значение GameServerConnection
557 Объявляет — UProxyBackendNetDriver* BackendNetDriver = Cast<UProxyBackendNetDriver>(Driver);
558 Если (!ensure(BackendNetDriver))
560   Завершает вызов без значения
563 Объявляет — UProxyNetDriver* ProxyNetDriver = Cast<UProxyNetDriver>(BackendNetDriver->GetProxyNetDriver());
564 Если (ensure(BackendNetDriver) && ensure(ProxyNetDriver))
566   Цикл — for (int32 GameServerIndex = 0; GameServerIndex < ProxyNetDriver->GetGameServerConnectionCount(); GameServerIndex++)
568     Если (FGameServerConnectionState* GameServerConnectionState = ProxyNetDriver->GetGameServerConnection(GameServerIndex))
570       Если (GameServerConnectionState->NetDriver->ServerConnection == GameServerConnection)
572         Вызывает ProxyNetDriver->FlushSplitJoinRequests(GameServerConnectionState)
573         Выходит из ближайшего цикла или switch — break;
582 Если (!UE::MultiServerProxy::Private::bEnableParentConnectionReplication)
584   Объявляет — bool bEnableReplication = false;
585   Объявляет — UFunction* Function = ANoPawnPlayerController::StaticClass()->FindFunctionByName(TEXT("ServerEnableReplicationToConnection"));
586   Вызывает GameServerConnection->Driver->ProcessRemoteFunction(Cast<ANoPawnPlayerController>(NewPlayerController), Function, &bEnableReplication, nullptr, nullptr)
```

<a id="sym-698388"></a>

## UProxyBackendChildNetConnection::RemoveLocalPlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 590 · function

```
void UProxyBackendChildNetConnection::RemoveLocalPlayer(UGameInstance * GameInstance,ULocalPlayer * LocalPlayer)
```

Передаёт управление GameInstance->UGameInstance::RemoveLocalPlayer с аргументами LocalPlayer. Сам вызов записан как отдельная инструкция.

AST · строки 590–593

```
592 Вызывает GameInstance->UGameInstance::RemoveLocalPlayer(LocalPlayer)
```

<a id="sym-698389"></a>

## UProxyBackendChildNetConnection::HandleClientPlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 595 · function

```
void UProxyBackendChildNetConnection::HandleClientPlayer(APlayerController * NewPlayerController,UNetConnection * GameServerConnection)
```

AST · строки 595–607

```
600 Вызывает ensure(GameServerConnection != this)
602 Объявляет — UProxyBackendNetDriver* BackendNetDriver = Cast<UProxyBackendNetDriver>(Driver);
603 Если (ensure(BackendNetDriver))
605   Вызывает BackendNetDriver->GetProxyNetDriver()->GameServerAssignPlayerController(this, GameServerConnection, NewPlayerController)
```

<a id="sym-698390"></a>

## UProxyBackendNetDriver::SetProxyNetDriver

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 609 · function

```
void UProxyBackendNetDriver::SetProxyNetDriver(TObjectPtr<UProxyNetDriver> InProxyNetDriver)
```

Выполняет присваивание ProxyNetDriver из InProxyNetDriver. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 609–612

```
611 Записывает в ProxyNetDriver значение InProxyNetDriver
```

<a id="sym-698391"></a>

## UProxyBackendNetDriver::GetProxyNetDriver

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 614 · function

```
TObjectPtr<UProxyNetDriver> UProxyBackendNetDriver::GetProxyNetDriver()
```

AST · строки 614–617

```
616 Возвращает ProxyNetDriver
```

<a id="sym-698392"></a>

## UProxyBackendNetDriver::InitBase

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 619 · function

```
bool UProxyBackendNetDriver::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

AST · строки 619–649

```
622 Вызывает EnableExecuteRPCFunctions(false)
623 Вызывает SetProxyType(UE::Net::EProxyType::Backend)
625 Объявляет — bool bSuccess = Super::InitBase(bInitAsClient, InNotify, URL, bReuseAddressAndPort, Error);
627 Если (bSuccess)
629   Записывает в NetConnectionClass значение UProxyBackendNetConnection::StaticClass()
630   Записывает в ChildNetConnectionClass значение UProxyBackendChildNetConnection::StaticClass()
632   Если (GetReplicationSystem())
634     Если (UObjectReplicationBridge* Bridge = GetReplicationSystem()->GetReplicationBridge())
636       Объявляет — using namespace UE::Net::Private;
638       Записывает в OnIrisRootObjectPostInitHandle значение FObjectReplicationBridgeDelegates::GetRootObjectPostInitDelegate(Bridge).AddUObject(this, &UProxyBackendNetDriver::OnIrisRootObjectPostInit)
639       Записывает в OnIrisRootObjectDetachedHandle значение FObjectReplicationBridgeDelegates::GetRootObjectDetachedDelegate(Bridge).AddUObject(this, &UProxyBackendNetDriver::OnIrisRootObjectDetached)
640       Записывает в OnIrisSubObjectPostInitHandle значение FObjectReplicationBridgeDelegates::GetSubObjectPostInitDelegate(Bridge).AddUObject(this, &UProxyBackendNetDriver::OnIrisSubObjectPostInit)
641       Записывает в OnIrisSubObjectDetachedHandle значение FObjectReplicationBridgeDelegates::GetSubObjectDetachedDelegate(Bridge).AddUObject(this, &UProxyBackendNetDriver::OnIrisSubObjectDetached)
646 Вызывает SetReplicateTransactionally(false)
648 Возвращает bSuccess
```

<a id="sym-698393"></a>

## UProxyBackendNetDriver::Shutdown

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 651 · function

```
void UProxyBackendNetDriver::Shutdown()
```

AST · строки 651–665

```
653 Если (GetReplicationSystem())
655   Если (UObjectReplicationBridge* Bridge = GetReplicationSystem()->GetReplicationBridge())
657     Вызывает UE::Net::Private::FObjectReplicationBridgeDelegates::GetRootObjectPostInitDelegate(Bridge).Remove(OnIrisRootObjectPostInitHandle)
658     Вызывает UE::Net::Private::FObjectReplicationBridgeDelegates::GetRootObjectDetachedDelegate(Bridge).Remove(OnIrisRootObjectDetachedHandle)
659     Вызывает UE::Net::Private::FObjectReplicationBridgeDelegates::GetSubObjectPostInitDelegate(Bridge).Remove(OnIrisSubObjectPostInitHandle)
660     Вызывает UE::Net::Private::FObjectReplicationBridgeDelegates::GetSubObjectDetachedDelegate(Bridge).Remove(OnIrisSubObjectDetachedHandle)
664 Вызывает Super::Shutdown()
```

<a id="sym-698394"></a>

## UProxyBackendNetDriver::ForwardRemoteFunction

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 667 · function

```
void UProxyBackendNetDriver::ForwardRemoteFunction(UObject * RootObject,UObject * SubObject,UFunction * Function,void * Parms)
```

AST · строки 667–744

```
669 Вызывает check(ProxyNetDriver)
674 Вызывает ProxyNetDriver->GetMetrics()->IncrementInt(UE::MultiServerProxy::Metrics::NumForwardClientRPC, 1)
676 Объявляет — AActor* OwningActor = Cast<AActor>(RootObject);
677 Если (!ensure(OwningActor != nullptr))
679   Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Ignoring %ls on %ls from game server %ls because it has no owner.", *Function->GetName(), *RootObject->GetName(), *GetName())
680   Завершает вызов без значения
684 Если (APlayerController* PlayerController = Cast<APlayerController>(OwningActor))
688   Если (PlayerController->GetNetConnection() && Cast<UProxyBackendChildNetConnection>(PlayerController->GetNetConnection()) == nullptr)
690     Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Ignoring %ls on %ls from game server %ls because it's coming from a parent connection %ls.", *Function->GetName(), *RootObject->GetName(), *GetName(), *PlayerController->GetNetConnection()->GetName())
691     Завершает вызов без значения
696   Если (PlayerController->NetConnection == nullptr)
698     Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Ignoring %ls on %ls from game server %ls because player controller %ls has a null network connection.", *Function->GetName(), *RootObject->GetName(), *GetName(), *GetNameSafe(PlayerController))
699     Завершает вызов без значения
702   Объявляет — const FMultiServerProxyInternalConnectionRoute* Route = ProxyNetDriver->GetRouteWithPlayerController(PlayerController);
703   Если (!ensure(Route))
705     Завершает вызов без значения
708   Если (Route->State != EProxyConnectionState::ConnectedPrimary)
710     Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Ignoring %ls on %ls from game server %ls because it's owning player controller %ls cannot map to a primary route.", *Function->GetName(), *RootObject->GetName(), *GetName(), *PlayerController->GetName())
711     Завершает вызов без значения
715 Объявляет — ULocalPlayer* OwningPlayer = Cast<ULocalPlayer>(OwningActor->GetNetOwningPlayerAnyRole());
716 Если (OwningPlayer == nullptr)
718   Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Ignoring %ls on %ls from game server %ls because it's owning actor %ls doesn't have an owning player.", *Function->GetName(), *RootObject->GetName(), *GetName(), *OwningActor->GetName())
719   Завершает вызов без значения
722 Вызывает UE_LOGF(LogNetProxy, VeryVerbose, "RPC: Pre-forwarding %ls on %ls from game server %ls to proxy connection.", *Function->GetName(), *OwningActor->GetName(), *GetName())
724 Если (UReplicationSystem* ProxyReplicationSystem = ProxyNetDriver->GetReplicationSystem())
726   Вызывает ProxyNetDriver->RedirectRPCToProxyConnection(OwningActor, Function, [ProxyReplicationSystem, OwningActor, SubObject, Function, Parms](UNetConnection* ProxyConnection) { ProxyReplicationSystem->SendRPC(ProxyConnection->GetConnectionHandle().GetParentConnectionId(), OwningActor, SubObject, Function, Parms); })
730 Иначе
732   Вызывает ProxyNetDriver->RedirectRPCToProxyConnection(OwningActor, Function, [this, OwningActor, SubObject, Function, Parms](UNetConnection* ProxyConnection) { ProxyNetDriver->InternalProcessRemoteFunction(OwningActor, SubObject, ProxyConnection, Function, Parms, nullptr, nullptr, true); })
737 Объявляет — const FSoftObjectPath FunctionPath(Function->GetOwnerClass()->GetClassPathName(), Function->GetName());
738 Если (ProxyNetDriver->AllowListedProxyFunctions.Contains(FunctionPath))
740   Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Executing allow-listed %ls on %ls on proxy (game server to client) from %ls", *Function->GetName(), *GetNameSafe(RootObject), *GetName())
741   Объявляет — UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap PlayerSwap(Cast<APlayerController>(RootObject), ProxyNetDriver);
742   Вызывает RootObject->ProcessEvent(Function, Parms)
```

<a id="sym-698395"></a>

## UProxyBackendNetDriver::ForwardRemoteFunction::__anonf482b97e0102

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 726 · function

```
UProxyBackendNetDriver::ForwardRemoteFunction::__anonf482b97e0102(UNetConnection* ProxyConnection)
```

Лямбда AST · строки 726–728

```
726 Захват лямбды — [ProxyReplicationSystem, OwningActor, SubObject, Function, Parms]
727 Вызывает ProxyReplicationSystem->SendRPC(ProxyConnection->GetConnectionHandle().GetParentConnectionId(), OwningActor, SubObject, Function, Parms)
```

<a id="sym-698396"></a>

## UProxyBackendNetDriver::ForwardRemoteFunction::__anonf482b97e0202

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 732 · function

```
UProxyBackendNetDriver::ForwardRemoteFunction::__anonf482b97e0202(UNetConnection* ProxyConnection)
```

Лямбда AST · строки 732–734

```
732 Захват лямбды — [this, OwningActor, SubObject, Function, Parms]
733 Вызывает ProxyNetDriver->InternalProcessRemoteFunction(OwningActor, SubObject, ProxyConnection, Function, Parms, nullptr, nullptr, true)
```

<a id="sym-698397"></a>

## UProxyBackendNetDriver::ShouldSkipRepNotifies

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 746 · function

```
bool UProxyBackendNetDriver::ShouldSkipRepNotifies() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 746–749

```
748 Возвращает true
```

<a id="sym-698398"></a>

## UProxyBackendNetDriver::ShouldClientDestroyActor

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 751 · function

```
bool UProxyBackendNetDriver::ShouldClientDestroyActor(AActor * Actor,EChannelCloseReason CloseReason) const
```

AST · строки 751–758

```
757 Возвращает (CloseReason != EChannelCloseReason::Migrated)
```

<a id="sym-698399"></a>

## UProxyBackendNetDriver::ShouldUpdateStats

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 760 · function

```
bool UProxyBackendNetDriver::ShouldUpdateStats() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 760–763

```
762 Возвращает true
```

<a id="sym-698400"></a>

## UProxyBackendNetDriver::ShouldRegisterMetricsDatabaseListeners

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 765 · function

```
bool UProxyBackendNetDriver::ShouldRegisterMetricsDatabaseListeners() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 765–771

```
770 Возвращает false
```

<a id="sym-698401"></a>

## UProxyBackendNetDriver::OnIrisRootObjectPostInit

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 773 · function

```
void UProxyBackendNetDriver::OnIrisRootObjectPostInit(UE::Net::FNetRefHandle RootHandle,UObject * RootObject,UE::Net::FNetObjectFactoryId FactoryId)
```

AST · строки 773–807

```
775 Если (!GetReplicationSystem())
777   Завершает вызов без значения
780 Если (!ProxyNetDriver || !ProxyNetDriver->GetReplicationSystem())
782   Завершает вызов без значения
785 Объявляет — UObjectReplicationBridge* BackendBridge = GetReplicationSystem()->GetReplicationBridgeAs<UObjectReplicationBridge>();
786 Если (!BackendBridge)
788   Завершает вызов без значения
791 Объявляет — UObjectReplicationBridge* FrontendBridge = ProxyNetDriver->GetReplicationSystem()->GetReplicationBridgeAs<UObjectReplicationBridge>();
792 Если (!FrontendBridge)
794   Завершает вызов без значения
797 Вызывает UE_LOGF(LogNetProxy, Verbose, "[%ls] Attaching root object %ls (%ls) to %ls", *GetNameSafe(this), *GetNameSafe(RootObject), *RootHandle.ToString(), *GetNameSafe(ProxyNetDriver))
798 Вызывает FrontendBridge->StartReplicatingRootObject(RootObject, FactoryId)
800 Если (AActor* Actor = Cast<AActor>(RootObject))
802   Если (UEngineReplicationBridge* EngineFrontendBridge = Cast<UEngineReplicationBridge>(FrontendBridge))
804     Вызывает EngineFrontendBridge->AddRootObjectToContainerGroup(Actor, Actor->GetLevel())
```

<a id="sym-698402"></a>

## UProxyBackendNetDriver::OnIrisRootObjectDetached

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 809 · function

```
void UProxyBackendNetDriver::OnIrisRootObjectDetached(UE::Net::FNetRefHandle RootHandle,UObject * RootObject,UE::Net::EDetachReason Reason)
```

AST · строки 809–836

```
811 Если (!GetReplicationSystem())
813   Завершает вызов без значения
816 Если (!ProxyNetDriver || !ProxyNetDriver->GetReplicationSystem())
818   Завершает вызов без значения
821 Объявляет — UObjectReplicationBridge* BackendBridge = GetReplicationSystem()->GetReplicationBridgeAs<UObjectReplicationBridge>();
822 Если (!BackendBridge)
824   Завершает вызов без значения
827 Объявляет — UObjectReplicationBridge* FrontendBridge = ProxyNetDriver->GetReplicationSystem()->GetReplicationBridgeAs<UObjectReplicationBridge>();
828 Если (!FrontendBridge)
830   Завершает вызов без значения
833 Вызывает UE_LOGF(LogNetProxy, Verbose, "[%ls] Detaching root object %ls (%ls) from %ls", *GetNameSafe(this), *GetNameSafe(RootObject), *RootHandle.ToString(), *GetNameSafe(ProxyNetDriver))
834 Объявляет — const EEndReplicationFlags Flags = (Reason == UE::Net::EDetachReason::TornOff) ? EEndReplicationFlags::TearOff : EEndReplicationFlags::Destroy;
835 Вызывает FrontendBridge->StopReplicatingNetObject(RootObject, Flags)
```

<a id="sym-698403"></a>

## UProxyBackendNetDriver::OnIrisSubObjectPostInit

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 838 · function

```
void UProxyBackendNetDriver::OnIrisSubObjectPostInit(UE::Net::FNetRefHandle SubObjectHandle,UObject * SubObject,UE::Net::FNetRefHandle RootObjectHandle,UObject * RootObject,UE::Net::FNetObjectFactoryId FactoryId)
```

AST · строки 838–875

```
840 Если (!GetReplicationSystem())
842   Завершает вызов без значения
845 Если (!ProxyNetDriver || !ProxyNetDriver->GetReplicationSystem())
847   Завершает вызов без значения
850 Объявляет — UObjectReplicationBridge* BackendBridge = GetReplicationSystem()->GetReplicationBridgeAs<UObjectReplicationBridge>();
851 Если (!BackendBridge)
853   Завершает вызов без значения
856 Объявляет — UObjectReplicationBridge* FrontendBridge = ProxyNetDriver->GetReplicationSystem()->GetReplicationBridgeAs<UObjectReplicationBridge>();
857 Если (!FrontendBridge)
859   Завершает вызов без значения
862 Объявляет — UE::Net::FNetRefHandle FrontendRootObjectHandle = FrontendBridge->GetReplicatedRefHandle(RootObject);
863 Если (FrontendRootObjectHandle.IsValid())
865   Вызывает UE_LOGF(LogNetProxy, Verbose, "[%ls] Attaching sub-object %ls (%ls) to %ls (%ls) on %ls", *GetNameSafe(this), *GetNameSafe(SubObject), *SubObjectHandle.ToString(), *GetNameSafe(RootObject), *RootObjectHandle.ToString(), *GetNameSafe(ProxyNetDriver))
871   Объявляет — UObjectReplicationBridge::FSubObjectReplicationParams Params;
872   Записывает в Params.RootObjectHandle значение FrontendRootObjectHandle
873   Вызывает FrontendBridge->StartReplicatingSubObject(SubObject, Params, FactoryId)
```

<a id="sym-698404"></a>

## UProxyBackendNetDriver::OnIrisSubObjectDetached

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 877 · function

```
void UProxyBackendNetDriver::OnIrisSubObjectDetached(UE::Net::FNetRefHandle SubObjectHandle,UObject * SubObject,UE::Net::FNetRefHandle RootObjectHandle,UObject * RootObject,UE::Net::EDetachReason Reason)
```

AST · строки 877–909

```
879 Если (!GetReplicationSystem())
881   Завершает вызов без значения
884 Если (!ProxyNetDriver || !ProxyNetDriver->GetReplicationSystem())
886   Завершает вызов без значения
889 Объявляет — UObjectReplicationBridge* BackendBridge = GetReplicationSystem()->GetReplicationBridgeAs<UObjectReplicationBridge>();
890 Если (!BackendBridge)
892   Завершает вызов без значения
895 Объявляет — UObjectReplicationBridge* FrontendBridge = ProxyNetDriver->GetReplicationSystem()->GetReplicationBridgeAs<UObjectReplicationBridge>();
896 Если (!FrontendBridge)
898   Завершает вызов без значения
901 Вызывает UE_LOGF(LogNetProxy, Verbose, "[%ls] Detaching sub-object %ls (%ls) from %ls (%ls) on %ls", *GetNameSafe(this), *GetNameSafe(SubObject), *SubObjectHandle.ToString(), *GetNameSafe(RootObject), *RootObjectHandle.ToString(), *GetNameSafe(ProxyNetDriver))
907 Объявляет — const EEndReplicationFlags Flags = (Reason == UE::Net::EDetachReason::TornOff) ? EEndReplicationFlags::TearOff : EEndReplicationFlags::Destroy;
908 Вызывает FrontendBridge->StopReplicatingNetObject(SubObject, Flags)
```

<a id="sym-698405"></a>

## UProxyNetDriver::RegisterGameServer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 911 · function

```
void UProxyNetDriver::RegisterGameServer(const FURL & GameServerURL)
```

AST · строки 911–915

```
913 Вызывает UE_LOGF(LogNetProxy, Log, "Registering Game Server for URL: %ls", *GameServerURL.ToString())
914 Вызывает GameServerConnections.Emplace(GameServerURL)
```

<a id="sym-698406"></a>

## UProxyNetDriver::SetCyclePrimaryGameServer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 917 · function

```
void UProxyNetDriver::SetCyclePrimaryGameServer(bool bEnable)
```

Выполняет присваивание bCyclePrimaryGameServer из bEnable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 917–920

```
919 Записывает в bCyclePrimaryGameServer значение bEnable
```

<a id="sym-698407"></a>

## UProxyNetDriver::IsConnectedToAllGameServers

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 922 · function

```
bool UProxyNetDriver::IsConnectedToAllGameServers() const
```

AST · строки 922–935

```
924 Перебор — for (const FGameServerConnectionState& GameServerConnectionState : GameServerConnections)
926   Если (GameServerConnectionState.NetDriver == nullptr || GameServerConnectionState.NetDriver->ServerConnection == nullptr || GameServerConnectionState.NetDriver->ServerConnection->GetConnectionState() != EConnectionState::USOCK_Open)
930     Возвращает false
934 Возвращает true
```

<a id="sym-698408"></a>

## UProxyNetDriver::GetGameServerConnectionCount

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 937 · function

```
int32 UProxyNetDriver::GetGameServerConnectionCount() const
```

Возвращает результат GameServerConnections.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 937–940

```
939 Возвращает GameServerConnections.Num()
```

<a id="sym-698409"></a>

## UProxyNetDriver::GetGameServerConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 942 · function

```
FGameServerConnectionState * UProxyNetDriver::GetGameServerConnection(int32 Index)
```

AST · строки 942–950

```
944 Если (ensure(Index < GameServerConnections.Num()))
946   Возвращает &GameServerConnections[Index]
949 Возвращает nullptr
```

<a id="sym-698410"></a>

## UProxyNetDriver::GetGameServerChildConnectionCount

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 952 · function

```
int32 UProxyNetDriver::GetGameServerChildConnectionCount() const
```

AST · строки 952–965

```
954 Объявляет — int32 ChildConnections = 0;
956 Перебор — for (const FGameServerConnectionState& GameServerConnection : GameServerConnections)
958   Если (GameServerConnection.NetDriver && GameServerConnection.NetDriver->ServerConnection)
960     Обновляет ChildConnections операцией += с GameServerConnection.NetDriver->ServerConnection->Children.Num()
964 Возвращает ChildConnections
```

<a id="sym-698411"></a>

## ParseServerAddressList

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 970 · function

```
TArray<FString> ParseServerAddressList(const FString & InServerAddressesStr)
```

AST · строки 970–1016

```
972 Объявляет — TArray<FString> InAddresses;
973 Вызывает InServerAddressesStr.ParseIntoArray(InAddresses, TEXT(","), true)
975 Объявляет — TArray<FString> OutAddresses;
976 Перебор — for (const FString& InAddress : InAddresses)
979   Объявляет — int32 PortSeparatorIdx = INDEX_NONE;
980   Если (InAddress.FindLastChar(TEXT(':'), PortSeparatorIdx))
982     Объявляет — FString AddressPart = InAddress.Left(PortSeparatorIdx);
983     Объявляет — FString PortPart = InAddress.Mid(PortSeparatorIdx + 1);
986     Объявляет — int32 RangeSeparatorIdx = INDEX_NONE;
987     Если (PortPart.FindLastChar(TEXT('-'), RangeSeparatorIdx))
989       Объявляет — FString StartPortView = PortPart.Left(RangeSeparatorIdx);
990       Объявляет — FString EndPortView = PortPart.Mid(RangeSeparatorIdx + 1);
991       Объявляет — int32 StartPort = FCString::Atoi(*StartPortView);
992       Объявляет — int32 EndPort = FCString::Atoi(*EndPortView);
994       Если (StartPort > 0 && EndPort >= StartPort)
996         Цикл — for (int32 Port = StartPort; Port <= EndPort; ++Port)
998           Вызывает OutAddresses.Add(FString::Printf(TEXT("%s:%d"), *AddressPart, Port))
1002     Иначе
1005       Вызывает OutAddresses.Emplace(InAddress)
1008   Иначе
1011     Вызывает OutAddresses.Emplace(InAddress)
1015 Возвращает OutAddresses
```

<a id="sym-698412"></a>

## UProxyNetDriver::InitBase

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1018 · function

```
bool UProxyNetDriver::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

AST · строки 1018–1094

```
1020 Вызывает check(!bInitAsClient)
1022 Вызывает UE_LOGF(LogNetProxy, Log, "Initializing ProxyNetDriver with URL %ls", *URL.ToString())
1024 Записывает в ProxyListenerNotify значение NewObject<UProxyListenerNotify>(GEngine, UProxyListenerNotify::StaticClass())
1025 Вызывает ProxyListenerNotify->SetProxyNetDriver(this)
1028 Вызывает DisableActorLogicAndGameCode()
1029 Вызывает EnableRoleSwappingOfAllActors(true)
1030 Вызывает EnableReplicationOfActorsWithAnyRole(true)
1031 Вызывает SetProxyType(UE::Net::EProxyType::Frontend)
1033 Объявляет — const bool bSuccess = Super::InitBase(bInitAsClient, ProxyListenerNotify, URL, bReuseAddressAndPort, Error);
1035 Если (bSuccess)
1037   Записывает в NetConnectionClass значение UProxyNetConnection::StaticClass()
1038   Записывает в ProxyPreGarbageCollectHandle значение FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddUObject(this, &UProxyNetDriver::PreGarbageCollect)
1039   Записывает в ProxyPostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddUObject(this, &UProxyNetDriver::PostGarbageCollect)
1042 Объявляет — FString GameServerAddresses;
1043 Если (FParse::Value(FCommandLine::Get(), TEXT("-ProxyGameServers="), GameServerAddresses, false))
1045   Объявляет — TArray<FString> AllGameServerAddresses = ParseServerAddressList(GameServerAddresses);
1047   Перебор — for (const FString& Address : AllGameServerAddresses)
1049     Объявляет — FURL GameServerURL{ nullptr, *Address, ETravelType::TRAVEL_Absolute };
1050     Если (ensureMsgf(GameServerURL.Valid, TEXT("Attempting to register an invalid ProxyGameServer URL. Input: %s. Parsed URL: %s"), *Address, *GameServerURL.ToString()))
1052       Вызывает RegisterGameServer(GameServerURL)
1057 Объявляет — FString ClientPrimaryGameServer;
1058 Если (FParse::Value(FCommandLine::Get(), TEXT("ProxyClientPrimaryGameServer="), ClientPrimaryGameServer))
1060   Если (ClientPrimaryGameServer.Equals(TEXT("random"), ESearchCase::IgnoreCase))
1062     Записывает в bRandomizePrimaryGameServerForNextClient значение true
1064   Иначе
1066     Записывает в PrimaryGameServerForNextClient значение FCString::Atoi(ToCStr(ClientPrimaryGameServer))
1070 Если (FParse::Param(FCommandLine::Get(), TEXT("ProxyCyclePrimaryGameServer")))
1072   Записывает в bCyclePrimaryGameServer значение true
1075 Вызывает SetReplicateTransactionally(false)
1078 Вызывает AllowListedProxyFunctions.Add(FSoftObjectPath(APlayerController::StaticClass()->GetClassPathName(), GET_FUNCTION_NAME_CHECKED(APlayerController, ServerUpdateLevelVisibility).ToString()))
1079 Вызывает AllowListedProxyFunctions.Add(FSoftObjectPath(APlayerController::StaticClass()->GetClassPathName(), GET_FUNCTION_NAME_CHECKED(APlayerController, ServerUpdateMultipleLevelsVisibility).ToString()))
1084 Вызывает BroadcastToAllGameServersFunctions.Add(FSoftObjectPath(APlayerController::StaticClass()->GetClassPathName(), GET_FUNCTION_NAME_CHECKED(APlayerController, ServerUpdateLevelVisibility).ToString()))
1085 Вызывает BroadcastToAllGameServersFunctions.Add(FSoftObjectPath(APlayerController::StaticClass()->GetClassPathName(), GET_FUNCTION_NAME_CHECKED(APlayerController, ServerUpdateMultipleLevelsVisibility).ToString()))
1087 Записывает в GuidCache значение TSharedPtr<FNetGUIDCache>(new FProxyNetGUIDCache(this))
1091 Записывает в SharedBackendNetGuidCache значение TSharedPtr<FNetGUIDCache>(new FProxyBackendNetGUIDCache(this))
1093 Возвращает bSuccess
```

<a id="sym-698413"></a>

## UProxyNetDriver::SetupNetworkMetrics

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1096 · function

```
void UProxyNetDriver::SetupNetworkMetrics()
```

AST · строки 1096–1108

```
1098 Вызывает Super::SetupNetworkMetrics()
1100 Вызывает GetMetrics()->CreateFloat(UE::MultiServerProxy::Metrics::FrameTimeMS, 0.0f)
1101 Вызывает GetMetrics()->CreateFloat(UE::MultiServerProxy::Metrics::FPS, 0.0f)
1102 Вызывает GetMetrics()->CreateInt(UE::MultiServerProxy::Metrics::NumForwardClientRPC, 0)
1103 Вызывает GetMetrics()->CreateInt(UE::MultiServerProxy::Metrics::NumForwardBackendRPC, 0)
1104 Вызывает GetMetrics()->CreateInt(UE::MultiServerProxy::Metrics::NumProxyRoutes, 0)
1105 Вызывает GetMetrics()->CreateInt(UE::MultiServerProxy::Metrics::AggregatedBackendInRate, 0)
1106 Вызывает GetMetrics()->CreateInt(UE::MultiServerProxy::Metrics::AggregatedBackendOutRate, 0)
1107 Вызывает GetMetrics()->CreateInt(UE::MultiServerProxy::Metrics::NumReassignPlayerController, 0)
```

<a id="sym-698414"></a>

## UProxyNetDriver::InitConnect

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1110 · function

```
bool UProxyNetDriver::InitConnect(class FNetworkNotify * InNotify,const FURL & ConnectURL,FString & Error)
```

AST · строки 1110–1114

```
1112 Вызывает checkf(0, TEXT("UProxyNetDriver is only intended to be used to receive connections and not establish outgoing connections."))
1113 Возвращает false
```

<a id="sym-698415"></a>

## UProxyNetDriver::ForwardRemoteFunction

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1116 · function

```
void UProxyNetDriver::ForwardRemoteFunction(UObject * RootObject,UObject * SubObject,UFunction * Function,void * Parms)
```

AST · строки 1116–1238

```
1121 Вызывает GetMetrics()->IncrementInt(UE::MultiServerProxy::Metrics::NumForwardBackendRPC, 1)
1126 Объявляет — AActor* OwningActor = Cast<AActor>(RootObject);
1127 Если (!ensure(OwningActor != nullptr))
1129   Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Ignoring %ls on %ls from proxy connection because it doesn't have an owner.", *Function->GetName(), *RootObject->GetName())
1130   Завершает вызов без значения
1133 Объявляет — ULocalPlayer* OwningPlayer = Cast<ULocalPlayer>(OwningActor->GetNetOwningPlayerAnyRole());
1134 Если (OwningPlayer == nullptr)
1136   Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Ignoring %ls on %ls from proxy connection because it owner %ls doesn't have an owning player", *Function->GetName(), *RootObject->GetName(), *OwningActor->GetName())
1137   Завершает вызов без значения
1140 Вызывает UE_LOGF(LogNetProxy, VeryVerbose, "RPC: Pre-forwarding %ls on %ls from proxy connection to game server.", *Function->GetName(), *OwningActor->GetName())
1144 Объявляет — bool bShouldForwardRPC = true;
1146 Если (UActorComponent* SubObjectAsActorComponent = Cast<UActorComponent>(SubObject))
1148   Если (SubObjectAsActorComponent->GetOwner() != OwningActor)
1150     Объявляет — int32 MatchingComponents = 0;
1151     Объявляет — UActorComponent* MappedActorComponent = SubObjectAsActorComponent;
1153     Перебор — for (UActorComponent* ActorComponent : OwningActor->GetComponents())
1155       Если (ActorComponent->GetClass() == SubObjectAsActorComponent->GetClass())
1157         Записывает в MappedActorComponent значение ActorComponent
1158         Операция — MatchingComponents++
1160         Вызывает UE_LOGF(LogNetProxy, VeryVerbose, "RPC: Remapping sub-object %ls to sub-object %ls in actor %ls", *SubObjectAsActorComponent->GetName(), *MappedActorComponent ->GetName(), *OwningActor->GetName())
1167     Если (MappedActorComponent->GetOwner() != OwningActor)
1169       Записывает в bShouldForwardRPC значение false
1171       Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Unable map sub-object %ls to actor %ls", *SubObjectAsActorComponent->GetName(), *OwningActor->GetName())
1177     Иначе
1177       Если (MatchingComponents > 1)
1179         Записывает в bShouldForwardRPC значение false
1181         Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Found an actor %ls with more than one component %ls.", *OwningActor->GetName(), *SubObject->GetName())
1183       Иначе
1185         Записывает в SubObject значение MappedActorComponent
1190 Объявляет — const FSoftObjectPath FunctionPath(Function->GetOwnerClass()->GetClassPathName(), Function->GetName());
1192 Если (bShouldForwardRPC && AllowListedProxyFunctions.Contains(FunctionPath))
1194   Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Executing allow-listed %ls on %ls on proxy (client to game server) for player %ls", *Function->GetName(), *GetNameSafe(OwningActor), *GetNameSafe(OwningPlayer))
1196   Объявляет — UE::MultiServerProxy::Private::FScopedPlayerControllerPlayerSwap PlayerSwap(Cast<APlayerController>(OwningActor), this);
1197   Вызывает OwningActor->ProcessEvent(Function, Parms)
1200 Объявляет — const bool bShouldBroadcastToAllGameServers = bShouldForwardRPC && BroadcastToAllGameServersFunctions.Contains(FunctionPath);
1201 Если (bShouldBroadcastToAllGameServers)
1203   Вызывает BroadcastToAllClientConnectedGameServers(OwningPlayer, Function, Parms, SubObject)
1205 Иначе
1205   Если (TObjectPtr<const APlayerController>* GamePlayerControllerPtr = PlayerToPrimaryGameServerPlayerController.Find(OwningPlayer))
1208     Объявляет — UNetConnection* GameConnection = GamePlayerControllerPtr->Get()->NetConnection;
1209     Если (GameConnection)
1211       Объявляет — const bool bIsConnectionToGameServer = GameConnection->IsA(UProxyBackendNetConnection::StaticClass()) || GameConnection->IsA(UProxyBackendChildNetConnection::StaticClass());
1212       Если (ensure(bIsConnectionToGameServer))
1214         Если (bShouldForwardRPC)
1216           Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Forwarding %ls on %ls to game server connection %ls:%ls for player %ls", *GetNameSafe(Function), *GetNameSafe(OwningActor), *GameConnection->Driver->GetName(), *GetNameSafe(GameConnection), *GetNameSafe(OwningPlayer))
1217           Вызывает GameConnection->Driver->ProcessRemoteFunction(OwningActor, Function, Parms, static_cast<FOutParmRec*>(nullptr), static_cast<FFrame*>(nullptr), SubObject)
1219         Иначе
1221           Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Ignoring %ls on %ls (sub-object:%ls) to game server connection %ls.", *Function->GetName(), *OwningActor->GetName(), *GetNameSafe(SubObject), *GameConnection->GetName())
1228       Иначе
1230         Вызывает UE_LOGF(LogNetProxy, Error, "RPC: Unable to forward %ls on %ls received from a proxy connection because it's going to be routed back to the proxy connection", *Function->GetName(), *RootObject->GetName())
1234   Иначе
1236     Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Unable to forward %ls on %ls because player %ls isn't mapped to a primary game server.", *Function->GetName(), *RootObject->GetName(), *OwningPlayer->GetName())
```

<a id="sym-698416"></a>

## UProxyNetDriver::GetProxyConnectionForPlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1240 · function

```
UNetConnection * UProxyNetDriver::GetProxyConnectionForPlayer(const ULocalPlayer * Player) const
```

AST · строки 1240–1247

```
1242 Если (const TObjectPtr<UNetConnection>* ProxyConnectionPtr = PlayerToProxyConnection.Find(Player))
1244   Возвращает ProxyConnectionPtr->Get()
1246 Возвращает nullptr
```

<a id="sym-698417"></a>

## UProxyNetDriver::BroadcastToAllClientConnectedGameServers

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1249 · function

```
void UProxyNetDriver::BroadcastToAllClientConnectedGameServers(const ULocalPlayer * Player,const UFunction * Function,const void * Parms,const UObject * SubObject)
```

AST · строки 1249–1285

```
1251 Объявляет — TObjectPtr<UNetConnection>* ProxyConnectionPtr = PlayerToProxyConnection.Find(Player);
1252 Если (!ProxyConnectionPtr || !*ProxyConnectionPtr)
1254   Вызывает UE_LOGF(LogNetProxy, Warning, "BroadcastToAllClientConnectedGameServers: No proxy connection found for player %ls", *GetNameSafe(Player))
1255   Завершает вызов без значения
1258 Объявляет — UNetConnection* ProxyConnection = *ProxyConnectionPtr;
1259 Перебор — for (TPair<uint32, FMultiServerProxyInternalConnectionRoute>& Pair : InternalRoutes)
1261   Если (Pair.Value.ProxyConnection != ProxyConnection)
1263     Переходит к следующей итерации — continue;
1266   Объявляет — const bool bIsConnected = (Pair.Value.State == EProxyConnectionState::Connected || Pair.Value.State == EProxyConnectionState::ConnectedPrimary);
1267   Если (bIsConnected)
1269     Объявляет — UNetConnection* GameServerConn = Pair.Value.GameServerConnection;
1270     Объявляет — APlayerController* PC = const_cast<APlayerController*>(Pair.Value.PlayerController.Get());
1272     Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Broadcasting %ls on %ls to game server connection %ls:%ls", *GetNameSafe(Function), *GetNameSafe(PC), *GameServerConn->Driver->GetName(), *GetNameSafe(GameServerConn))
1275     Вызывает GameServerConn->Driver->ProcessRemoteFunction(PC, const_cast<UFunction*>(Function), const_cast<void*>(Parms), static_cast<FOutParmRec*>(nullptr), static_cast<FFrame*>(nullptr), const_cast<UObject*>(SubObject))
1277   Иначе
1279     Вызывает Pair.Value.PendingBroadcastRPCs.Emplace(Function, Parms, SubObject)
1281     Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Queued broadcast %ls for route [%u] (not yet connected, state=%d, pending=%d)", *GetNameSafe(Function), Pair.Value.ClientHandshakeId, static_cast<uint8>(Pair.Value.State), Pair.Value.PendingBroadcastRPCs.Num())
```

<a id="sym-698418"></a>

## UProxyNetDriver::ShouldReplicateFunction

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1287 · function

```
bool UProxyNetDriver::ShouldReplicateFunction(AActor * Actor,UFunction * Function) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1287–1291

```
1290 Возвращает false
```

<a id="sym-698419"></a>

## UProxyNetDriver::AddNetworkActor

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1293 · function

```
void UProxyNetDriver::AddNetworkActor(AActor * Actor)
```

AST · строки 1293–1320

```
1307 Если (!Actor->IsA(APlayerController::StaticClass()))
1309   Если (Actor->GetIsReplicated())
1311     Если (Actor->GetLocalRole() == ROLE_Authority)
1313       Вызывает Actor->SetReplicates(false)
1314       Вызывает Actor->SetRole(ROLE_None)
1319 Вызывает Super::AddNetworkActor(Actor)
```

<a id="sym-698420"></a>

## UProxyNetDriver::RemoveNetworkActor

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1322 · function

```
void UProxyNetDriver::RemoveNetworkActor(AActor * Actor)
```

AST · строки 1322–1343

```
1326 Если (UReplicationSystem* DriverReplicationSystem = GetReplicationSystem())
1328   Если (UEngineReplicationBridge* Bridge = Cast<UEngineReplicationBridge>(DriverReplicationSystem->GetReplicationBridge()))
1330     Вызывает Bridge->StopReplicatingActor(Actor, FStopReplicatingActorParams(EEndPlayReason::Destroyed))
1334 Вызывает Super::RemoveNetworkActor(Actor)
1342 Вызывает GuidCache->RemoveActorNetGUIDs(Actor)
```

<a id="sym-698421"></a>

## UProxyNetDriver::ShouldCallRemoteFunction

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1345 · function

```
bool UProxyNetDriver::ShouldCallRemoteFunction(UObject * Object,UFunction * Function,const FReplicationFlags & RepFlags) const
```

Возвращает результат применения оператора ! к RepFlags.bIgnoreRPCs.

AST · строки 1345–1348

```
1347 Возвращает !RepFlags.bIgnoreRPCs
```

<a id="sym-698422"></a>

## UProxyNetDriver::ServerReplicateActors

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1350 · function

```
int32 UProxyNetDriver::ServerReplicateActors(float DeltaSeconds)
```

Возвращает результат Super::ServerReplicateActors с аргументами DeltaSeconds. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1350–1353

```
1352 Возвращает Super::ServerReplicateActors(DeltaSeconds)
```

<a id="sym-698423"></a>

## UProxyNetDriver::CanDowngradeActorRole

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1355 · function

```
bool UProxyNetDriver::CanDowngradeActorRole(UNetConnection * ProxyConnection,AActor * Actor) const
```

AST · строки 1355–1376

```
1357 Если (ULocalPlayer* Player = Cast<ULocalPlayer>(Actor->GetNetOwningPlayerAnyRole()))
1361   Если (Actor->GetLocalRole() == ROLE_AutonomousProxy)
1363     Если (const UNetConnection* PlayerProxyConnection = const_cast<UProxyNetDriver*>(this)->GetProxyConnectionFromPrimaryPlayer(Player))
1365       Если (PlayerProxyConnection == ProxyConnection)
1367         Возвращает false
1371     Возвращает true
1375 Возвращает false
```

<a id="sym-698424"></a>

## UProxyNetDriver::Shutdown

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1378 · function

```
void UProxyNetDriver::Shutdown()
```

AST · строки 1378–1392

```
1380 Вызывает Super::Shutdown()
1382 Перебор — for (FGameServerConnectionState& ConnectionState : GameServerConnections)
1384   Если (ConnectionState.NetDriver)
1386     Вызывает GEngine->DestroyNamedNetDriver(ConnectionState.World, ConnectionState.NetDriverName)
1387     Записывает в ConnectionState.GameServerNotify->NetDriver значение nullptr
1391 Вызывает GameServerConnections.Reset()
```

<a id="sym-698425"></a>

## UProxyNetDriver::FinishDestroy

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1394 · function

```
void UProxyNetDriver::FinishDestroy()
```

AST · строки 1394–1398

```
1396 Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(ProxyPostGarbageCollectHandle)
1397 Вызывает Super::FinishDestroy()
```

<a id="sym-698426"></a>

## UProxyNetDriver::PreGarbageCollect

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1400 · function

```
void UProxyNetDriver::PreGarbageCollect()
```

AST · строки 1400–1419

```
1402 Перебор — for (TPair<uint32, FMultiServerProxyInternalConnectionRoute>& ClientHandshakeIdToRoute : InternalRoutes)
1404   Объявляет — FMultiServerProxyInternalConnectionRoute* Route = &ClientHandshakeIdToRoute.Value;
1406   Цикл — for (auto It = Route->PendingBroadcastRPCs.CreateIterator(); It; ++It)
1408     Если (It->Function.ResolveObjectPtr() == nullptr)
1410       Объявляет — UNetConnection* GameServerConn = Route->GameServerConnection;
1412       Вызывает UE_LOGF(LogNetProxy, Warning, "Dropping garbage collected function on %ls to game server connection %ls:%ls", *GetNameSafe(Route->PlayerController), *GameServerConn->Driver->GetName(), *GetNameSafe(GameServerConn))
1415       Вызывает It.RemoveCurrent()
```

<a id="sym-698427"></a>

## UProxyNetDriver::PostGarbageCollect

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1421 · function

```
void UProxyNetDriver::PostGarbageCollect()
```

AST · строки 1421–1430

```
1423 Цикл — for (auto It = PlayerToProxyConnection.CreateIterator(); It; ++It)
1425   Если (!It.Key().ResolveObjectPtr())
1427     Вызывает It.RemoveCurrent()
```

<a id="sym-698428"></a>

## UProxyNetDriver::TickFlush

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1432 · function

```
void UProxyNetDriver::TickFlush(float DeltaSeconds)
```

AST · строки 1432–1540

```
1434 Объявляет — TArray<TWeakObjectPtr<APlayerController>> PlayerControllerNetConnectionsToRestore;
1436 Объявляет — const bool bIris = (GetReplicationSystem() != nullptr);
1437 Если (bIris)
1446   Цикл — for (TActorIterator<AActor> It(World); It; ++It)
1448     Объявляет — const AActor* Actor = *It;
1450     Если (!Actor->GetIsReplicated() || !(Actor->IsActorBeginningPlay() || Actor->HasActorBegunPlay()))
1452       Переходит к следующей итерации — continue;
1459     Объявляет — const AActor* NetOwner = Actor->GetNetOwner();
1461     Вызывает ensureMsgf(!Actor->IsA<APlayerController>() || NetOwner == Actor, TEXT("APlayerController::GetNetOwner() should return itself, but %s returned %s"), *Actor->GetName(), *GetNameSafe(NetOwner))
1465     Вызывает ensureMsgf(!Actor->IsA<APawn>() || NetOwner == Actor, TEXT("APawn::GetNetOwner() should return itself, but %s returned %s"), *Actor->GetName(), *GetNameSafe(NetOwner))
1469     Вызывает ensureMsgf(NetOwner == nullptr || NetOwner->IsA<APlayerController>() || NetOwner->IsA<APawn>(), TEXT("AActor::GetNetOwner() should return APlayerController or APawn, but %s returned %s (type %s)"), *Actor->GetName(), *NetOwner->GetName(), *NetOwner->GetClass()->GetName())
1473     Если (NetOwner == nullptr)
1475       Переходит к следующей итерации — continue;
1478     Объявляет — UNetConnection* ProxyConnection = nullptr;
1479     Перебор — for (TPair<TObjectPtr<UNetConnection>, TObjectPtr<const APlayerController>>& Pair : ProxyConnectionToPrimaryGameServerPlayerController)
1481       Если (NetOwner == Pair.Value || NetOwner == Pair.Value->GetPawn())
1483         Записывает в ProxyConnection значение Pair.Key
1484         Выходит из ближайшего цикла или switch — break;
1488     Если (ProxyConnection)
1490       Вызывает SetProxyConnectionAsOwner(ProxyConnection, Actor)
1494 Иначе
1499   Цикл — for (TActorIterator<APlayerController> It(World); It; ++It)
1501     Объявляет — APlayerController* PC = *It;
1502     Объявляет — const FMultiServerProxyInternalConnectionRoute* Route = GetRouteWithPlayerController(PC);
1503     Если (Route)
1505       Вызывает ensureMsgf(PC->NetConnection == Route->GameServerConnection, TEXT("%s's NetConnection should have been pointing to the back-end GameServerConnection"), *PC->GetName())
1506       Записывает в PC->NetConnection значение Route->ProxyConnection
1507       Вызывает PlayerControllerNetConnectionsToRestore.Add(PC)
1513 Вызывает UpdateProxyNetworkMetrics()
1515 Вызывает PrepareStateForRelevancy()
1518 Вызывает Super::TickFlush(DeltaSeconds)
1521 Вызывает ResetProxyNetworkMetrics()
1523 Если (!bIris)
1526   Перебор — for (TWeakObjectPtr<APlayerController>& WeakPC : PlayerControllerNetConnectionsToRestore)
1528     Если (APlayerController* PC = WeakPC.Get())
1530       Объявляет — const FMultiServerProxyInternalConnectionRoute* Route = GetRouteWithPlayerController(PC);
1531       Если (ensureMsgf(Route, TEXT("%s lost its MultiServerProxy Route during TickFlush"), *PC->GetName()))
1533         Вызывает ensureMsgf(PC->NetConnection == Route->ProxyConnection, TEXT("%s's NetConnection was (re-)created or (re-)assigned before TickFlush completed."), *PC->GetName())
1534         Записывает в PC->NetConnection значение Route->GameServerConnection
```

<a id="sym-698429"></a>

## UProxyNetDriver::GetNextGameServerClientId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1542 · function

```
int32 UProxyNetDriver::GetNextGameServerClientId()
```

AST · строки 1542–1545

```
1544 Возвращает NextGameServerClientId++
```

<a id="sym-698430"></a>

## UProxyNetDriver::GetNextClientHandshakeId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1547 · function

```
uint32 UProxyNetDriver::GetNextClientHandshakeId()
```

AST · строки 1547–1550

```
1549 Возвращает NextClientHandshakeId++
```

<a id="sym-698431"></a>

## UProxyNetDriver::DisableActorLogicAndGameCode

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1552 · function

```
void UProxyNetDriver::DisableActorLogicAndGameCode()
```

AST · строки 1552–1563

```
1557 Вызывает EnableExecuteRPCFunctions(false)
1558 Вызывает EnablePreReplication(false)
1560 Ветка препроцессора — #if UE_SUPPORT_FOR_ACTOR_TICK_DISABLE
1561   Вызывает GetWorld()->EnableActorTickAndUserCallbacks(false)
```

<a id="sym-698432"></a>

## UProxyNetDriver::GameServerAssignPlayerController

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1565 · function

```
void UProxyNetDriver::GameServerAssignPlayerController(UNetConnection * ChildGameServerConnection,UNetConnection * NotUsedParentGameServerConnection,APlayerController * GameServerPlayerController)
```

AST · строки 1565–1605

```
1567 Объявляет — const uint32 ClientHandshakeId = GameServerPlayerController->GetClientHandshakeId();
1568 Объявляет — FMultiServerProxyInternalConnectionRoute* Route = InternalRoutes.Find(ClientHandshakeId);
1569 Если (!ensure(Route))
1571   Завершает вызов без значения
1574 Вызывает UE_LOGF(LogNetProxy, Log, "[%d] Received a new player controller %ls:%ls for connection %ls:%ls for player %ls.", GameServerPlayerController->GetClientHandshakeId(), *GameServerPlayerController->GetName(), *GameServerPlayerController->GetClass()->GetName(), *ChildGameServerConnection->GetDriver()->GetName(), *ChildGameServerConnection->GetName(), *GetNameSafe(Route->Player))
1580 Объявляет — EProxyConnectionState State = Route->State;
1582 Выбор ветви — switch (State)
1584   Ветка EProxyConnectionState::Disconnected
1585     Выходит из ближайшего цикла или switch — break;
1586   Ветка EProxyConnectionState::Connecting
1587     Вызывает ProcessConnectionState_Connecting(Route, ChildGameServerConnection, GameServerPlayerController)
1588     Выходит из ближайшего цикла или switch — break;
1589   Ветка EProxyConnectionState::ConnectingPrimary
1590     Вызывает ProcessConnectionState_ConnectingPrimary(Route, ChildGameServerConnection, GameServerPlayerController)
1591     Выходит из ближайшего цикла или switch — break;
1592   Ветка EProxyConnectionState::Connected
1593     Вызывает ProcessConnectionState_Connected(Route, ChildGameServerConnection, GameServerPlayerController)
1594     Выходит из ближайшего цикла или switch — break;
1595   Ветка EProxyConnectionState::ConnectedPrimary
1596     Вызывает ProcessConnectionState_ConnectedPrimary(Route, ChildGameServerConnection, GameServerPlayerController)
1597     Выходит из ближайшего цикла или switch — break;
1598   Ветка EProxyConnectionState::PendingReassign
1599     Вызывает ProcessConnectionState_Reassign(Route, ChildGameServerConnection, GameServerPlayerController)
1600     Выходит из ближайшего цикла или switch — break;
1601   Ветка EProxyConnectionState::PendingClose
1602     Вызывает ProcessConnectionState_PendingClose(Route, ChildGameServerConnection, GameServerPlayerController)
1603     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-698433"></a>

## UProxyNetDriver::GetSharedBackendNetGuidCache

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1607 · function

```
TSharedPtr<FNetGUIDCache> UProxyNetDriver::GetSharedBackendNetGuidCache()
```

AST · строки 1607–1610

```
1609 Возвращает SharedBackendNetGuidCache
```

<a id="sym-698434"></a>

## UProxyNetDriver::HandleClosedProxyConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1612 · function

```
void UProxyNetDriver::HandleClosedProxyConnection(UNetConnection * ProxyConnection)
```

AST · строки 1612–1665

```
1614 Объявляет — TArray<uint32> RoutesToRemove;
1616 Перебор — for (TPair<uint32, FMultiServerProxyInternalConnectionRoute>& ClientHandShakeIdToRoute : InternalRoutes)
1618   Объявляет — const uint32 ClientHandshakeId = ClientHandShakeIdToRoute.Key;
1619   Объявляет — const FMultiServerProxyInternalConnectionRoute* Route = &ClientHandShakeIdToRoute.Value;
1621   Если (Route->ProxyConnection == ProxyConnection)
1623     Вызывает RoutesToRemove.Add(ClientHandshakeId)
1627 Вызывает UE_LOGF(LogNetProxy, Log, "Closing %d routes associated with proxy connection %ls.", RoutesToRemove.Num(), *UE::MultiServerProxy::Private::ConnectionToString(ProxyConnection))
1631 Перебор — for (uint32 ClientHandshakeIdToRemove : RoutesToRemove)
1633   Объявляет — const FMultiServerProxyInternalConnectionRoute* Route = InternalRoutes.Find(ClientHandshakeIdToRemove);
1634   Если (!ensure(Route))
1636     Переходит к следующей итерации — continue;
1641   Объявляет — const bool bStillConnecting = (Route->State == EProxyConnectionState::Connecting || Route->State == EProxyConnectionState::ConnectingPrimary);
1642   Если (!bStillConnecting)
1644     Вызывает PlayerToProxyConnection.Remove(Route->Player)
1645     Объявляет — FMultiServerProxyInternalConnectionRoute RemovedRoute;
1646     Если (InternalRoutes.RemoveAndCopyValue(ClientHandshakeIdToRemove, RemovedRoute))
1648       Вызывает CloseAndCleanUpConnectionRoute(&RemovedRoute)
1651   Иначе
1653     Вызывает UE_LOGF(LogNetProxy, Log, "[%u] Deferring closing game server connection %ls using player controller %ls and player id %ls.", Route->ClientHandshakeId, *UE::MultiServerProxy::Private::ConnectionToString(Route->GameServerConnection), *UE::MultiServerProxy::Private::PlayerControllerToString(Route->PlayerController), *GetNameSafe(Route->Player))
1659     Записывает в Route->State значение EProxyConnectionState::PendingClose
1663 Вызывает ProxyConnectionToPrimaryGameServerPlayerController.Remove(ProxyConnection)
1664 Вызывает DeferredReassignment.Remove(ProxyConnection)
```

<a id="sym-698435"></a>

## UProxyNetDriver::CloseAndCleanUpConnectionRoute

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1668 · function

```
void UProxyNetDriver::CloseAndCleanUpConnectionRoute(const FMultiServerProxyInternalConnectionRoute * Route)
```

AST · строки 1668–1681

```
1670 Вызывает UE_LOGF(LogNetProxy, Log, "[%u] Closing game server connection %ls using player controller %ls and player id %ls.", Route->ClientHandshakeId, *UE::MultiServerProxy::Private::ConnectionToString(Route->GameServerConnection), *UE::MultiServerProxy::Private::PlayerControllerToString(Route->PlayerController), *GetNameSafe(Route->Player))
1676 Объявляет — UChildConnection* GameServerConnectionAsChild = Cast<UChildConnection>(Route->GameServerConnection);
1677 Если (ensure(GameServerConnectionAsChild))
1679   Вызывает GameServerConnectionAsChild->CloseAndRemoveChild(UE::Net::ECloseChildFlags::SendCloseMessage)
```

<a id="sym-698436"></a>

## UProxyNetDriver::FinalizeGameServerConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1683 · function

```
void UProxyNetDriver::FinalizeGameServerConnection(FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

AST · строки 1683–1711

```
1685 Вызывает ensure(Route->PlayerController == nullptr)
1686 Вызывает ensure(Route->GameServerConnection == nullptr)
1687 Вызывает ensure(Route->ClientHandshakeId == PlayerController->GetClientHandshakeId())
1688 Вызывает ensure(Route->ProxyConnection)
1690 Записывает в PlayerController->Player значение Route->Player
1691 Записывает в PlayerController->NetConnection значение GameServerConnection
1692 Вызывает PlayerController->SetRole(ROLE_AutonomousProxy)
1698 Объявляет — ENetRole PreviousRole = PlayerController->GetLocalRole();
1699 Вызывает PlayerController->SetRole(ROLE_Authority)
1700 Вызывает PlayerController->SetReplicates(true)
1701 Вызывает PlayerController->SetRole(PreviousRole)
1703 Вызывает GameServerConnection->SetConnectionState(EConnectionState::USOCK_Open)
1704 Вызывает GameServerConnection->SetClientHandshakeId(Route->ClientHandshakeId)
1705 Записывает в GameServerConnection->PlayerController значение PlayerController
1706 Записывает в GameServerConnection->OwningActor значение PlayerController
1707 Записывает в GameServerConnection->LastReceiveTime значение GetElapsedTime()
1709 Записывает в Route->GameServerConnection значение GameServerConnection
1710 Записывает в Route->PlayerController значение PlayerController
```

<a id="sym-698437"></a>

## UProxyNetDriver::ReassignPlayerController

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1713 · function

```
void UProxyNetDriver::ReassignPlayerController(const FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

AST · строки 1713–1750

```
1715 Вызывает ensure(Route->State == EProxyConnectionState::Connected || Route->State == EProxyConnectionState::ConnectedPrimary || Route->State == EProxyConnectionState::PendingReassign)
1716 Вызывает ensure(Route->ClientHandshakeId == PlayerController->GetClientHandshakeId())
1717 Вызывает ensure(Route->GameServerConnection->GetClientHandshakeId() == PlayerController->GetClientHandshakeId())
1718 Вызывает ensure(Route->GameServerConnection == GameServerConnection)
1720 Вызывает GetMetrics()->IncrementInt(UE::MultiServerProxy::Metrics::NumReassignPlayerController, 1)
1722 Объявляет — const APlayerController* PrevPlayerController = Route->PlayerController;
1724 Записывает в PlayerController->NetConnection значение GameServerConnection
1725 Записывает в PlayerController->Player значение Route->Player
1726 Записывает в Route->PlayerController значение PlayerController
1728 Вызывает UE_LOGF(LogNetProxy, Log, "[%u] Replacing player controller %ls with %ls on route with game server connection %ls and player id %ls", Route->ClientHandshakeId, *UE::MultiServerProxy::Private::PlayerControllerToString(PrevPlayerController), *UE::MultiServerProxy::Private::PlayerControllerToString(Route->PlayerController), *UE::MultiServerProxy::Private::ConnectionToString(Route->GameServerConnection), *GetNameSafe(Route->Player))
1742 Если (PlayerController->IsA(ANoPawnPlayerController::StaticClass()))
1744   Вызывает ReceivedReassignedNoPawnPlayerController(Route)
1746 Иначе
1748   Вызывает ReceivedReassignedGamePlayerController(Route)
```

<a id="sym-698438"></a>

## UProxyNetDriver::ProcessConnectionState_Connecting

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1752 · function

```
void UProxyNetDriver::ProcessConnectionState_Connecting(FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

AST · строки 1752–1769

```
1754 Вызывает ensure(Route->State == EProxyConnectionState::Connecting)
1756 Вызывает FinalizeGameServerConnection(Route, GameServerConnection, PlayerController)
1758 Вызывает PlayerToProxyConnection.Add(Route->Player, Route->ProxyConnection)
1759 Записывает в Route->State значение EProxyConnectionState::Connected
1761 Вызывает FlushPendingBroadcastRPCs(Route)
1763 Вызывает UE_LOGF(LogNetProxy, Log, "[%d] Successfully connected proxy connection %ls to non-primary game server connection %ls using player controller %ls and player %ls.", Route->ClientHandshakeId, *UE::MultiServerProxy::Private::ConnectionToString(Route->ProxyConnection), *UE::MultiServerProxy::Private::ConnectionToString(GameServerConnection), *UE::MultiServerProxy::Private::PlayerControllerToString(PlayerController), *Route->Player->GetName())
```

<a id="sym-698439"></a>

## UProxyNetDriver::ProcessConnectionState_ConnectingPrimary

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1771 · function

```
void UProxyNetDriver::ProcessConnectionState_ConnectingPrimary(FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

AST · строки 1771–1796

```
1773 Вызывает ensure(Route->State == EProxyConnectionState::ConnectingPrimary)
1775 Вызывает FinalizeGameServerConnection(Route, GameServerConnection, PlayerController)
1777 Вызывает Route->ProxyConnection->SetConnectionState(EConnectionState::USOCK_Open)
1778 Записывает в Route->ProxyConnection->PlayerController значение PlayerController
1779 Записывает в Route->ProxyConnection->OwningActor значение PlayerController
1780 Записывает в Route->ProxyConnection->LastReceiveTime значение GetElapsedTime()
1782 Вызывает PlayerToPrimaryGameServerPlayerController.Add(Route->Player, Route->PlayerController)
1783 Вызывает PlayerToProxyConnection.Add(Route->Player, Route->ProxyConnection)
1784 Вызывает ProxyConnectionToPrimaryGameServerPlayerController.Add(Route->ProxyConnection, Route->PlayerController)
1786 Записывает в Route->State значение EProxyConnectionState::ConnectedPrimary
1788 Вызывает FlushPendingBroadcastRPCs(Route)
1790 Вызывает UE_LOGF(LogNetProxy, Log, "[%d] Successfully connected proxy connection %ls to primary game server connection %ls using player controller %ls and player %ls.", Route->ClientHandshakeId, *UE::MultiServerProxy::Private::ConnectionToString(Route->ProxyConnection), *UE::MultiServerProxy::Private::ConnectionToString(GameServerConnection), *UE::MultiServerProxy::Private::PlayerControllerToString(PlayerController), *Route->Player->GetName())
```

<a id="sym-698440"></a>

## UProxyNetDriver::ProcessConnectionState_Connected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1798 · function

```
void UProxyNetDriver::ProcessConnectionState_Connected(const FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

Передаёт управление ReassignPlayerController с аргументами Route, GameServerConnection, PlayerController. Сам вызов записан как отдельная инструкция.

AST · строки 1798–1801

```
1800 Вызывает ReassignPlayerController(Route, GameServerConnection, PlayerController)
```

<a id="sym-698441"></a>

## UProxyNetDriver::ProcessConnectionState_ConnectedPrimary

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1803 · function

```
void UProxyNetDriver::ProcessConnectionState_ConnectedPrimary(const FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

Передаёт управление ReassignPlayerController с аргументами Route, GameServerConnection, PlayerController. Сам вызов записан как отдельная инструкция.

AST · строки 1803–1806

```
1805 Вызывает ReassignPlayerController(Route, GameServerConnection, PlayerController)
```

<a id="sym-698442"></a>

## UProxyNetDriver::ProcessConnectionState_Reassign

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1808 · function

```
void UProxyNetDriver::ProcessConnectionState_Reassign(const FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

Передаёт управление ReassignPlayerController с аргументами Route, GameServerConnection, PlayerController. Сам вызов записан как отдельная инструкция.

AST · строки 1808–1811

```
1810 Вызывает ReassignPlayerController(Route, GameServerConnection, PlayerController)
```

<a id="sym-698443"></a>

## UProxyNetDriver::ProcessConnectionState_PendingClose

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1813 · function

```
void UProxyNetDriver::ProcessConnectionState_PendingClose(FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

AST · строки 1813–1834

```
1817 Вызывает UE_LOGF(LogNetProxy, Log, "[%u] Closing connection %ls after handshake is completed using player controller %ls and player id %ls.", Route->ClientHandshakeId, *UE::MultiServerProxy::Private::ConnectionToString(GameServerConnection), *UE::MultiServerProxy::Private::PlayerControllerToString(PlayerController), *GetNameSafe(Route->Player))
1825 Записывает в Route->GameServerConnection значение GameServerConnection
1826 Записывает в GameServerConnection->PlayerController значение PlayerController
1828 Вызывает PlayerToProxyConnection.Remove(Route->Player)
1829 Объявляет — FMultiServerProxyInternalConnectionRoute RemovedRoute;
1830 Если (InternalRoutes.RemoveAndCopyValue(Route->ClientHandshakeId, RemovedRoute))
1832   Вызывает CloseAndCleanUpConnectionRoute(&RemovedRoute)
```

<a id="sym-698444"></a>

## UProxyNetDriver::UpdateProxyNetworkMetrics

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1836 · function

```
void UProxyNetDriver::UpdateProxyNetworkMetrics()
```

AST с фрагментами · строки 1836–1846

```
1838 Объявляет — extern ENGINE_API float GAverageFPS;
1839 Объявляет — extern ENGINE_API float GAverageMS;
1841 Вызывает GetMetrics()->SetFloat(UE::MultiServerProxy::Metrics::FrameTimeMS, GAverageMS)
1842 Вызывает GetMetrics()->SetFloat(UE::MultiServerProxy::Metrics::FPS, GAverageFPS)
1843 Вызывает GetMetrics()->SetInt(UE::MultiServerProxy::Metrics::NumProxyRoutes, InternalRoutes.Num())
1845 Вызывает AggregateBackendNetDriverMetrics()
```

<a id="sym-698445"></a>

## UProxyNetDriver::AggregateBackendNetDriverMetrics

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1848 · function

```
void UProxyNetDriver::AggregateBackendNetDriverMetrics()
```

AST · строки 1848–1888

```
1853 Объявляет — static const TMap<FName, FName> BackendMetricToFrontendMetricInt = { { UE::Net::Metric::InRate, UE::MultiServerProxy::Metrics::AggregatedBackendInRate }, { UE::Net::Metric::OutRate, UE::MultiServerProxy::Metrics::AggregatedBackendOutRate } };
1858 Перебор — for (const TPair<FName, FName>& Pair : BackendMetricToFrontendMetricInt)
1860   Вызывает GetMetrics()->SetInt(Pair.Value, 0)
1863 Перебор — for (const FGameServerConnectionState& Connection : GameServerConnections)
1865   Если (!Connection.NetDriver)
1867     Переходит к следующей итерации — continue;
1870   Объявляет — UNetworkMetricsDatabase* BackendMetrics = Connection.NetDriver->GetMetrics();
1871   Если (!BackendMetrics)
1873     Переходит к следующей итерации — continue;
1876   Перебор — for (const TPair<FName, FName>& Pair : BackendMetricToFrontendMetricInt)
1878     Объявляет — const FName BackendMetricName = Pair.Key;
1879     Объявляет — const FName FrontendMetricName = Pair.Value;
1881     Вызывает ensure(BackendMetrics->Contains(BackendMetricName))
1882     Вызывает ensure(GetMetrics()->Contains(FrontendMetricName))
1884     Объявляет — int64 BackendMetricValue = BackendMetrics->GetInt(BackendMetricName);
1885     Вызывает GetMetrics()->IncrementInt(FrontendMetricName, BackendMetricValue)
```

<a id="sym-698446"></a>

## UProxyNetDriver::ResetProxyNetworkMetrics

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1890 · function

```
void UProxyNetDriver::ResetProxyNetworkMetrics()
```

AST · строки 1890–1897

```
1894 Вызывает GetMetrics()->SetInt(UE::MultiServerProxy::Metrics::NumForwardClientRPC, 0)
1895 Вызывает GetMetrics()->SetInt(UE::MultiServerProxy::Metrics::NumForwardBackendRPC, 0)
1896 Вызывает GetMetrics()->SetInt(UE::MultiServerProxy::Metrics::NumReassignPlayerController, 0)
```

<a id="sym-698447"></a>

## UProxyNetDriver::ReceivedReassignedNoPawnPlayerController

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1899 · function

```
void UProxyNetDriver::ReceivedReassignedNoPawnPlayerController(const FMultiServerProxyInternalConnectionRoute * Route)
```

AST · строки 1899–1927

```
1901 Объявляет — FPlayerControllerReassignment& Reassignment = DeferredReassignment.FindOrAdd(Route->ProxyConnection);
1905 Если (Reassignment.bReceivedNoPawnPlayerController)
1907   Записывает в Reassignment значение FPlayerControllerReassignment()
1909   Вызывает UE_LOGF(LogNetProxy, Warning, "[%u] Resetting existing deferred player controller migration on proxy connection %ls.", Route->ClientHandshakeId, *Route->ProxyConnection->GetName())
1914 Записывает в Reassignment.PreviousPrimaryPlayer значение Route->Player
1915 Записывает в Reassignment.PreviousClientHandshakeId значение Route->ClientHandshakeId
1916 Записывает в Reassignment.bReceivedNoPawnPlayerController значение true
1918 Если (Reassignment.bReceivedNoPawnPlayerController && Reassignment.bReceivedGamePlayerController)
1920   Вызывает FinalizePlayerControllerReassignment(Route->ProxyConnection, Reassignment)
1921   Вызывает DeferredReassignment.Remove(Route->ProxyConnection)
1923 Иначе
1925   Записывает в Route->State значение EProxyConnectionState::PendingReassign
```

<a id="sym-698448"></a>

## UProxyNetDriver::RedirectRPCToProxyConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1929 · function

```
void UProxyNetDriver::RedirectRPCToProxyConnection(AActor * Actor,UFunction * Function,TFunction<void (UNetConnection *)> RPCSendingFunction)
```

AST · строки 1929–1950

```
1931 Если (ULocalPlayer* Player = Cast<ULocalPlayer>(Actor->GetNetOwningPlayerAnyRole()))
1935   Если (UNetConnection* ProxyConnection = GetProxyConnectionFromPrimaryPlayer(Player))
1937     Объявляет — UPlayer* Owner = Actor->GetNetOwningPlayerAnyRole();
1938     Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Forwarding %ls on %ls (owner:%ls) to proxy connection %ls:%ls for player %ls", *GetNameSafe(Function), *GetNameSafe(Actor), *GetNameSafe(Owner), *ProxyConnection->Driver->GetName(), *GetNameSafe(ProxyConnection), *GetNameSafe(Player))
1939     Вызывает RPCSendingFunction(ProxyConnection)
1941   Иначе
1943     Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Ignoring %ls on %ls because player %ls isn't a primary player.", *Function->GetName(), *Actor->GetName(), *Player->GetName())
1946 Иначе
1948   Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Ignoring %ls on %ls because there is no actor owning player.", *Function->GetName(), *Actor->GetName())
```

<a id="sym-698449"></a>

## UProxyNetDriver::SetProxyConnectionAsOwner

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1952 · function

```
void UProxyNetDriver::SetProxyConnectionAsOwner(UNetConnection * ProxyConnection,const AActor * Actor)
```

AST · строки 1952–1977

```
1954 Если (UReplicationSystem* DriverReplicationSystem = GetReplicationSystem())
1956   Если (UObjectReplicationBridge* ObjectReplicationBridge = DriverReplicationSystem->GetReplicationBridgeAs<UObjectReplicationBridge>())
1958     Объявляет — const uint32 ConnectionId = ProxyConnection->GetConnectionHandle().GetParentConnectionId();
1959     Объявляет — const UE::Net::FNetRefHandle RefHandle = ObjectReplicationBridge->GetReplicatedRefHandle(Actor);
1960     Если (RefHandle.IsValid())
1962       Вызывает DriverReplicationSystem->SetReplicationEnabledForConnection(ProxyConnection->GetConnectionHandle().GetParentConnectionId(), true)
1963       Вызывает DriverReplicationSystem->SetOwningNetConnection(RefHandle, ConnectionId)
1966       Объявляет — const bool bEnableAutonomousCondition = Actor->GetLocalRole() == ROLE_AutonomousProxy;
1967       Вызывает DriverReplicationSystem->SetReplicationConditionConnectionFilter(RefHandle, UE::Net::EReplicationCondition::RoleAutonomous, ConnectionId, bEnableAutonomousCondition)
1970       Если (bEnableAutonomousCondition)
1972         Вызывает DriverReplicationSystem->ForceNetUpdate(RefHandle)
```

<a id="sym-698450"></a>

## UProxyNetDriver::ReceivedReassignedGamePlayerController

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 1979 · function

```
void UProxyNetDriver::ReceivedReassignedGamePlayerController(const FMultiServerProxyInternalConnectionRoute * Route)
```

AST · строки 1979–2010

```
1981 Объявляет — FPlayerControllerReassignment& Reassignment = DeferredReassignment.FindOrAdd(Route->ProxyConnection);
1985 Если (Reassignment.bReceivedGamePlayerController)
1987   Записывает в Reassignment значение FPlayerControllerReassignment()
1989   Вызывает UE_LOGF(LogNetProxy, Warning, "[%u] Resetting existing deferred player controller reassignment on proxy connection %ls.", Route->ClientHandshakeId, *Route->ProxyConnection->GetName())
1994 Записывает в Reassignment.PrimaryPlayer значение Route->Player
1995 Записывает в Reassignment.ClientHandshakeId значение Route->ClientHandshakeId
1996 Записывает в Reassignment.bReceivedGamePlayerController значение true
1998 Вызывает PlayerToPrimaryGameServerPlayerController.Add(Reassignment.PrimaryPlayer, Route->PlayerController)
1999 Вызывает ProxyConnectionToPrimaryGameServerPlayerController.Add(Route->ProxyConnection, Route->PlayerController)
2001 Если (Reassignment.bReceivedNoPawnPlayerController && Reassignment.bReceivedGamePlayerController)
2003   Вызывает FinalizePlayerControllerReassignment(Route->ProxyConnection, Reassignment)
2004   Вызывает DeferredReassignment.Remove(Route->ProxyConnection)
2006 Иначе
2008   Записывает в Route->State значение EProxyConnectionState::PendingReassign
```

<a id="sym-698451"></a>

## UProxyNetDriver::FinalizePlayerControllerReassignment

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 2012 · function

```
void UProxyNetDriver::FinalizePlayerControllerReassignment(UNetConnection * ProxyConnection,const FPlayerControllerReassignment & Reassignment)
```

AST · строки 2012–2040

```
2017 Вызывает UE_LOGF(LogNetProxy, Log, "Finalizing reassignment of primary player from route %lld, with player %ls, to route %lld and player %ls.", Reassignment.PreviousClientHandshakeId, *Reassignment.PreviousPrimaryPlayer->GetName(), Reassignment.ClientHandshakeId, *Reassignment.PrimaryPlayer->GetName())
2023 Если (Reassignment.PreviousPrimaryPlayer != Reassignment.PrimaryPlayer)
2025   Вызывает PlayerToPrimaryGameServerPlayerController.Remove(Reassignment.PreviousPrimaryPlayer)
2028 Объявляет — const FMultiServerProxyInternalConnectionRoute* PreviousRoute = InternalRoutes.Find(Reassignment.PreviousClientHandshakeId);
2029 Объявляет — const FMultiServerProxyInternalConnectionRoute* Route = InternalRoutes.Find(Reassignment.ClientHandshakeId);
2031 Если (ensure(PreviousRoute))
2033   Записывает в PreviousRoute->State значение EProxyConnectionState::Connected
2036 Если (ensure(Route))
2038   Записывает в Route->State значение EProxyConnectionState::ConnectedPrimary
```

<a id="sym-698452"></a>

## UProxyNetDriver::FlushSplitJoinRequests

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 2042 · function

```
void UProxyNetDriver::FlushSplitJoinRequests(FGameServerConnectionState * GameServerConnectionState)
```

AST · строки 2042–2070

```
2044 Объявляет — EConnectionState ParentConnectionState = GameServerConnectionState->NetDriver->ServerConnection->GetConnectionState();
2045 Если (!(ParentConnectionState == EConnectionState::USOCK_Open))
2047   Вызывает UE_LOGF(LogNetProxy, Error, "Flushing split join requests on %ls without the parent connection being opened.", *GameServerConnectionState->NetDriver->GetName())
2050   Завершает вызов без значения
2053 Вызывает UE_LOGF(LogNetProxy, Log, "Flushing %d split join connection requests for connection %ls:%ls.", GameServerConnectionState->PendingSplitJoinRequests.Num(), *GameServerConnectionState->NetDriver->GetName(), *GameServerConnectionState->NetDriver->ServerConnection->GetName())
2056 Перебор — for (FGameServerSplitJoinRequest& Request : GameServerConnectionState->PendingSplitJoinRequests)
2058   Вызывает UE_LOGF(LogNetProxy, Log, "Sending queued connection (multiplexed) request to game server: %ls (player=%ls flags=%d client_handshake_id=%u)", *GameServerConnectionState->NetDriver->GetName(), *Request.Player->GetName(), EnumToUnderlyingType(Request.Flags), Request.ClientHandshakeId)
2064   Объявляет — TArray<FString> Options;
2065   Вызывает Options.Add(FString::Printf(TEXT("HandshakeId=%u"), Request.ClientHandshakeId))
2066   Вызывает Request.Player->SendSplitJoin(Options, GameServerConnectionState->NetDriver, Request.Flags)
2069 Вызывает GameServerConnectionState->PendingSplitJoinRequests.Reset()
```

<a id="sym-698453"></a>

## UProxyNetDriver::FlushPendingBroadcastRPCs

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 2072 · function

```
void UProxyNetDriver::FlushPendingBroadcastRPCs(FMultiServerProxyInternalConnectionRoute * Route)
```

AST · строки 2072–2110

```
2074 Если (Route->PendingBroadcastRPCs.Num() == 0)
2076   Завершает вызов без значения
2079 Если (!Route->GameServerConnection || !Route->PlayerController)
2081   Завершает вызов без значения
2084 Объявляет — UNetConnection* GameServerConn = Route->GameServerConnection;
2085 Объявляет — APlayerController* PC = const_cast<APlayerController*>(Route->PlayerController.Get());
2087 Вызывает UE_LOGF(LogNetProxy, Verbose, "Flushing %d pending broadcast RPCs for route [%u] on connection %ls:%ls.", Route->PendingBroadcastRPCs.Num(), Route->ClientHandshakeId, *GameServerConn->Driver->GetName(), *GetNameSafe(GameServerConn))
2093 Перебор — for (UE::MultiServerProxy::Private::FPendingBroadcastRPC& PendingRPC : Route->PendingBroadcastRPCs)
2095   Если (UFunction* Function = const_cast<UFunction*>(PendingRPC.Function.ResolveObjectPtr()))
2097     Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Broadcasting queued %ls on %ls to game server connection %ls:%ls", *GetNameSafe(Function), *GetNameSafe(PC), *GameServerConn->Driver->GetName(), *GetNameSafe(GameServerConn))
2100     Вызывает GameServerConn->Driver->ProcessRemoteFunction(PC, const_cast<UFunction*>(Function), PendingRPC.Parms.GetData(), static_cast<FOutParmRec*>(nullptr), static_cast<FFrame*>(nullptr), const_cast<UObject*>(PendingRPC.SubObject.ResolveObjectPtr()))
2102   Иначе
2104     Вызывает UE_LOGF(LogNetProxy, Verbose, "RPC: Dropping queued invalid function on %ls to game server connection %ls:%ls", *GetNameSafe(PC), *GameServerConn->Driver->GetName(), *GetNameSafe(GameServerConn))
2109 Вызывает Route->PendingBroadcastRPCs.Reset()
```

<a id="sym-698454"></a>

## UProxyNetDriver::GetProxyConnectionFromPrimaryPlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 2112 · function

```
UNetConnection * UProxyNetDriver::GetProxyConnectionFromPrimaryPlayer(ULocalPlayer * Player)
```

AST · строки 2112–2131

```
2114 Объявляет — TObjectPtr<const APlayerController>* GameServerPlayerControllerPtr = PlayerToPrimaryGameServerPlayerController.Find(Player);
2115 Если (!GameServerPlayerControllerPtr)
2117   Возвращает nullptr
2120 Объявляет — const APlayerController* GameServerPlayerController = GameServerPlayerControllerPtr->Get();
2122 Объявляет — const FMultiServerProxyInternalConnectionRoute* Route = GetRouteWithPlayerController(GameServerPlayerController);
2123 Если (!Route)
2125   Возвращает nullptr
2128 Вызывает ensure(Route->Player == Player)
2130 Возвращает Route->ProxyConnection
```

<a id="sym-698455"></a>

## UProxyNetDriver::GetRouteWithPlayerController

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 2133 · function

```
const FMultiServerProxyInternalConnectionRoute * UProxyNetDriver::GetRouteWithPlayerController(const APlayerController * PlayerController)
```

AST · строки 2133–2136

```
2135 Возвращает InternalRoutes.Find(PlayerController->GetClientHandshakeId())
```

<a id="sym-698456"></a>

## UProxyNetDriver::PrepareStateForRelevancy

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 2138 · function

```
void UProxyNetDriver::PrepareStateForRelevancy()
```

AST · строки 2138–2185

```
2140 Перебор — for (TPair<TObjectPtr<UNetConnection>, TObjectPtr<const APlayerController>>& ProxyConnectionToPlayerController : ProxyConnectionToPrimaryGameServerPlayerController)
2142   Объявляет — const APlayerController* PrimaryPlayerController = ProxyConnectionToPlayerController.Value;
2144   Вызывает ensure(!PrimaryPlayerController->IsA(ANoPawnPlayerController::StaticClass()))
2146   Вызывает UpdateLocalViewTarget(PrimaryPlayerController)
2149 Перебор — for (TPair<uint32, FMultiServerProxyInternalConnectionRoute>& ClientHandshakeIdToRoute : InternalRoutes)
2151   Объявляет — const FMultiServerProxyInternalConnectionRoute* Route = &ClientHandshakeIdToRoute.Value;
2153   Объявляет — const ANoPawnPlayerController* NoPawnPlayerController = Cast<ANoPawnPlayerController>(Route->PlayerController);
2154   Если (!NoPawnPlayerController)
2156     Переходит к следующей итерации — continue;
2159   Объявляет — TObjectPtr<const APlayerController>* PrimaryPlayerControllerPtr = ProxyConnectionToPrimaryGameServerPlayerController.Find(Route->ProxyConnection);
2160   Если (!PrimaryPlayerControllerPtr)
2162     Переходит к следующей итерации — continue;
2165   Объявляет — const APlayerController* PrimaryPlayerController = *PrimaryPlayerControllerPtr;
2167   Объявляет — FVector Location;
2168   Объявляет — FRotator Rotation;
2169   Вызывает PrimaryPlayerController->GetPlayerViewPoint(Location, Rotation)
2171   Вызывает SetRemoteViewTarget(NoPawnPlayerController, Location)
2176 Цикл — for (TActorIterator<AActor> It(World); It; ++It)
2178   Объявляет — AActor* Actor = *It;
2180   Если (Actor->GetIsReplicated() && Actor->IsReplicatingMovement())
2182     Вызывает Actor->SetActorLocation(Actor->GetReplicatedMovement().Location)
```

<a id="sym-698457"></a>

## UProxyNetDriver::UpdateLocalViewTarget

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 2187 · function

```
void UProxyNetDriver::UpdateLocalViewTarget(const APlayerController * PrimaryPlayerController)
```

AST · строки 2187–2202

```
2189 Если (APawn* Pawn = PrimaryPlayerController->GetPawn())
2191   Вызывает UE_LOGF(LogNetProxy, VeryVerbose, "Setting the view target of %ls to %ls and updating the camera manager.", *GetNameSafe(Pawn), *GetNameSafe(PrimaryPlayerController))
2196   Вызывает const_cast<APlayerController*>(PrimaryPlayerController)->SetViewTarget(Pawn)
2198 Иначе
2200   Вызывает UE_LOGF(LogNetProxy, Verbose, "Couldn't find a pawn for player controller %ls.", *GetNameSafe(PrimaryPlayerController))
```

<a id="sym-698458"></a>

## UProxyNetDriver::SetRemoteViewTarget

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 2204 · function

```
void UProxyNetDriver::SetRemoteViewTarget(const ANoPawnPlayerController * PlayerController,FVector ViewTargetPos)
```

AST · строки 2204–2236

```
2206 Объявляет — const FMultiServerProxyInternalConnectionRoute* PlayerControllerRoute = GetRouteWithPlayerController(PlayerController);
2207 Если (!ensure(PlayerControllerRoute))
2209   Завершает вызов без значения
2212 Если (PlayerControllerRoute->LastViewTargetPos.Equals(ViewTargetPos))
2214   Завершает вызов без значения
2217 Объявляет — const double WorldTimeSec = World->GetTimeSeconds();
2218 Объявляет — const double NextUpdateTime = (PlayerControllerRoute->LastUpdateViewTargetSec + UE::MultiServerProxy::Private::NonPrimarySetViewTargetIntervalSec);
2219 Если (NextUpdateTime >= WorldTimeSec)
2221   Завершает вызов без значения
2224 Записывает в PlayerControllerRoute->LastUpdateViewTargetSec значение WorldTimeSec
2225 Записывает в PlayerControllerRoute->LastViewTargetPos значение ViewTargetPos
2227 Объявляет — UNetConnection* GameServerConnection = PlayerControllerRoute->GameServerConnection;
2229 Вызывает UE_LOGF(LogNetProxy, VeryVerbose, "Updating view target position for %ls to %ls on connection %ls.", *PlayerController->GetName(), *ViewTargetPos.ToString(), *GetNameSafe(GameServerConnection))
2234 Объявляет — UFunction* Function = ANoPawnPlayerController::StaticClass()->FindFunctionByName(TEXT("ServerSetViewTargetPosition"));
2235 Вызывает GameServerConnection->Driver->ProcessRemoteFunction(const_cast<ANoPawnPlayerController*>(PlayerController), Function, &ViewTargetPos, nullptr, nullptr)
```

<a id="sym-698459"></a>

## UProxyNetConnection::CleanUp

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerProxy.cpp, строка 2238 · function

```
void UProxyNetConnection::CleanUp()
```

AST · строки 2238–2254

```
2240 Если (UE::MultiServerProxy::Private::bEnableDisconnectionSupport)
2242   Если (Driver)
2244     Объявляет — UProxyNetDriver* ProxyNetDriver = Cast<UProxyNetDriver>(Driver);
2246     Если (ensure(ProxyNetDriver))
2248       Вызывает ProxyNetDriver->HandleClosedProxyConnection(this)
2253 Вызывает Super::CleanUp()
```

<a id="sym-698460"></a>

## UE::MultiServerProxy::Private::CheckForNetDriverOverrideConflict

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerReplicationModule.cpp, строка 35 · function

```
ENetDriverOverrideState UE::MultiServerProxy::Private::CheckForNetDriverOverrideConflict()
```

AST · строки 35–89

```
37 Объявляет — FString NetDriverOverridesValue;
39 Если (!FParse::Value(FCommandLine::Get(), TEXT("-NetDriverOverrides="), NetDriverOverridesValue))
41   Возвращает ENetDriverOverrideState::NoOverride
45 Объявляет — TArray<FString> OverrideEntries;
46 Вызывает NetDriverOverridesValue.ParseIntoArray(OverrideEntries, TEXT(";"), false)
48 Объявляет — const FString ProxyNetDriverClassName = TEXT("/Script/MultiServerReplication.ProxyNetDriver");
50 Перебор — for (const FString& Entry : OverrideEntries)
52   Объявляет — TArray<FString> EntryParams;
53   Вызывает Entry.ParseIntoArray(EntryParams, TEXT(","), false)
55   Если (EntryParams.Num() == 0)
57     Переходит к следующей итерации — continue;
63   Объявляет — FName TargetDefName = (EntryParams.Num() > 1) ? FName(*EntryParams[0]) : NAME_GameNetDriver;
64   Объявляет — FString DriverClassName = (EntryParams.Num() > 1) ? EntryParams[1] : EntryParams[0];
67   Если (TargetDefName == NAME_GameNetDriver)
69     Если (DriverClassName.Equals(ProxyNetDriverClassName, ESearchCase::IgnoreCase))
71       Возвращает ENetDriverOverrideState::ProxyDriverSpecified
73     Иначе
76       Если (bProxyEnabled)
78         Возвращает ENetDriverOverrideState::ConflictDetected
80       Иначе
82         Возвращает ENetDriverOverrideState::NoOverride
88 Возвращает ENetDriverOverrideState::NoOverride
```

<a id="sym-698461"></a>

## FMultiServerReplicationModule::StartupModule

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerReplicationModule.cpp, строка 92 · function

```
void FMultiServerReplicationModule::StartupModule()
```

AST · строки 92–98

```
94 Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([this]() { SetupProxy(); })
```

<a id="sym-698462"></a>

## FMultiServerReplicationModule::StartupModule::__anone20e7afc0102

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerReplicationModule.cpp, строка 95 · function

```
FMultiServerReplicationModule::StartupModule::__anone20e7afc0102()
```

Лямбда AST · строки 95–97

```
94 Захват лямбды — [this]
96 Вызывает SetupProxy()
```

<a id="sym-698463"></a>

## FMultiServerReplicationModule::SetupProxy

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerReplicationModule.cpp, строка 100 · function

```
void FMultiServerReplicationModule::SetupProxy()
```

AST · строки 100–139

```
102 Объявляет — using namespace UE::MultiServerProxy::Private;
105 Объявляет — ENetDriverOverrideState OverrideState = CheckForNetDriverOverrideConflict();
107 Выбор ветви — switch (OverrideState)
109   Ветка ENetDriverOverrideState::ConflictDetected
110     Вызывает UE_LOGF(LogMultiServerReplication, Error, "Conflict detected: -NetDriverOverrides specifies a different driver for GameNetDriver, but net.proxy.Enabled cvar is set to true. " "The command line argument takes precedence. Disabling proxy mode and using the command line override.")
113     Записывает в bProxyEnabled значение false
114     Завершает вызов без значения
116   Ветка ENetDriverOverrideState::ProxyDriverSpecified
117     Записывает в bProxyEnabled значение true
118     Выходит из ближайшего цикла или switch — break;
122 Если (bProxyEnabled)
124   Если (GEngine)
126     Объявляет — auto FindGameNetDriverPred = [](const FNetDriverDefinition& Def) { return Def.DefName == NAME_GameNetDriver; };
131     Объявляет — FNetDriverDefinition* GameNetDriverDef = GEngine->NetDriverDefinitions.FindByPredicate(FindGameNetDriverPred);
132     Если (GameNetDriverDef)
134       Записывает в GameNetDriverDef->DriverClassName значение FName(TEXT("/Script/MultiServerReplication.ProxyNetDriver"))
135       Записывает в GameNetDriverDef->DriverClassNameFallback значение FName(TEXT("/Script/MultiServerReplication.ProxyNetDriver"))
```

<a id="sym-698464"></a>

## FMultiServerReplicationModule::SetupProxy::__anone20e7afc0202

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerReplicationModule.cpp, строка 127 · function

```
FMultiServerReplicationModule::SetupProxy::__anone20e7afc0202(const FNetDriverDefinition& Def)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — []
128 Возвращает Def.DefName == NAME_GameNetDriver
```

<a id="sym-698465"></a>

## FMultiServerReplicationModule::IsRunningAsProxy

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerReplicationModule.cpp, строка 141 · function

```
bool FMultiServerReplicationModule::IsRunningAsProxy()
```

AST · строки 141–147

```
144 Вызывает check(UE::GetPlayInEditorID() == INDEX_NONE)
146 Возвращает UE::MultiServerProxy::Private::bProxyEnabled
```

<a id="sym-698466"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerReplicationModule.cpp, строка 149 · prototype

```
IMPLEMENT_MODULE(FMultiServerReplicationModule,MultiServerReplication)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-698467"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerReplicationTypes.cpp, строка 5 · prototype

```
DEFINE_LOG_CATEGORY(LogMultiServerReplication)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-698468"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 11 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMultiServerTransport,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-698469"></a>

## FMultiServerTransportWriter::FMultiServerTransportWriter

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 16 · function

```
FMultiServerTransportWriter::FMultiServerTransportWriter(TArray<uint8> & InBytes)
```

AST · строки 16–22

```
17 Инициализирует — : FMemoryWriter(InBytes)
19 Вызывает SetUseUnversionedPropertySerialization(true)
20 Вызывает SetPortFlags(PPF_AvoidRemoteObjectMigration)
21 Записывает в ArNoDelta значение true
```

<a id="sym-698470"></a>

## FMultiServerTransportWriter::operator <<

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 26 · function

```
FArchive & FMultiServerTransportWriter::operator <<(UObject * & Obj)
```

Границы Ctags · строки 26–31

```
28 Объявляет — FRemoteObjectReference RemoteReference { FObjectPtr(Obj) };
29 Вызывает RemoteReference.Serialize(*this)
30 Возвращает *this
```

<a id="sym-698471"></a>

## FMultiServerTransportWriter::operator <<

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 33 · function

```
FArchive & FMultiServerTransportWriter::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 33–38

```
35 Объявляет — FRemoteObjectReference RemoteReference(Value);
36 Вызывает RemoteReference.Serialize(*this)
37 Возвращает *this
```

<a id="sym-698472"></a>

## FMultiServerTransportWriter::operator <<

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 40 · function

```
FArchive & FMultiServerTransportWriter::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 40–45

```
42 Объявляет — FRemoteObjectReference RemoteReference(Value);
43 Вызывает RemoteReference.Serialize(*this)
44 Возвращает *this
```

<a id="sym-698473"></a>

## FMultiServerTransportWriter::operator <<

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 47 · function

```
FArchive & FMultiServerTransportWriter::operator <<(FLazyObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeLazyObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 47–47

```
47 Возвращает FArchiveUObject::SerializeLazyObjectPtr(*this, Value)
```

<a id="sym-698474"></a>

## FMultiServerTransportWriter::operator <<

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 48 · function

```
FArchive & FMultiServerTransportWriter::operator <<(FSoftObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 48–48

```
48 Возвращает FArchiveUObject::SerializeSoftObjectPtr(*this, Value)
```

<a id="sym-698475"></a>

## FMultiServerTransportWriter::operator <<

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 49 · function

```
FArchive & FMultiServerTransportWriter::operator <<(FSoftObjectPath & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPath с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 49–49

```
49 Возвращает FArchiveUObject::SerializeSoftObjectPath(*this, Value)
```

<a id="sym-698476"></a>

## FMultiServerTransportReader::FMultiServerTransportReader

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 55 · function

```
FMultiServerTransportReader::FMultiServerTransportReader(TArray<uint8> & InBytes)
```

AST · строки 55–61

```
56 Инициализирует — : FMemoryReader(InBytes)
58 Вызывает SetUseUnversionedPropertySerialization(true)
59 Вызывает SetPortFlags(PPF_AvoidRemoteObjectMigration)
60 Записывает в ArNoDelta значение true
```

<a id="sym-698477"></a>

## FMultiServerTransportReader::operator <<

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 65 · function

```
FArchive & FMultiServerTransportReader::operator <<(UObject * & Obj)
```

Границы Ctags · строки 65–71

```
67 Объявляет — FRemoteObjectReference RemoteReference;
68 Вызывает RemoteReference.Serialize(*this)
69 Записывает в Obj значение RemoteReference.Resolve()
70 Возвращает *this
```

<a id="sym-698478"></a>

## FMultiServerTransportReader::operator <<

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 73 · function

```
FArchive & FMultiServerTransportReader::operator <<(FObjectPtr & Value)
```

Границы Ctags · строки 73–79

```
75 Объявляет — FRemoteObjectReference RemoteReference;
76 Вызывает RemoteReference.Serialize(*this)
77 Записывает в Value значение RemoteReference.ToObjectPtr()
78 Возвращает *this
```

<a id="sym-698479"></a>

## FMultiServerTransportReader::operator <<

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 81 · function

```
FArchive & FMultiServerTransportReader::operator <<(FWeakObjectPtr & Value)
```

Границы Ctags · строки 81–87

```
83 Объявляет — FRemoteObjectReference RemoteReference;
84 Вызывает RemoteReference.Serialize(*this)
85 Записывает в Value значение RemoteReference.ToWeakPtr()
86 Возвращает *this
```

<a id="sym-698480"></a>

## FMultiServerTransportReader::operator <<

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 89 · function

```
FArchive & FMultiServerTransportReader::operator <<(FLazyObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeLazyObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 89–89

```
89 Возвращает FArchiveUObject::SerializeLazyObjectPtr(*this, Value)
```

<a id="sym-698481"></a>

## FMultiServerTransportReader::operator <<

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 90 · function

```
FArchive & FMultiServerTransportReader::operator <<(FSoftObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 90–90

```
90 Возвращает FArchiveUObject::SerializeSoftObjectPtr(*this, Value)
```

<a id="sym-698482"></a>

## FMultiServerTransportReader::operator <<

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 91 · function

```
FArchive & FMultiServerTransportReader::operator <<(FSoftObjectPath & Value)
```

Возвращает результат FArchiveUObject::SerializeSoftObjectPath с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 91–91

```
91 Возвращает FArchiveUObject::SerializeSoftObjectPath(*this, Value)
```

<a id="sym-698483"></a>

## FMultiServerTransport::FMultiServerTransport

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 94 · function

```
FMultiServerTransport::FMultiServerTransport(const FString & SharedSessionKeySecretString,const FString & InLocalPeerId,uint16 ListenPort,const FString & LocalServerAddress,const TArray<FString> & InAllServerAddresses,TSubclassOf<UMultiServerTransportEndpoint> EndpointClass)
```

AST · строки 94–196

```
100 Инициализирует — : AllServerAddresses(InAllServerAddresses), LocalPeerId(InLocalPeerId)
104 Вызывает UE_LOGF(LogMultiServerTransport, Display, "FMultiServerTransport initializing...")
107 Цикл — for (int i = 0; i < SharedSessionKeySize; i++)
109   Объявляет — uint8 Byte = 0;
111   Если (i < SharedSessionKeySecretString.Len())
113     Записывает в Byte значение static_cast<uint8>(SharedSessionKeySecretString[i])
116   Записывает в SharedSessionKeySecret[i] значение Byte
121 Вызывает Algo::Sort(AllServerAddresses)
124 Записывает в LocalPeerIndex значение AllServerAddresses.IndexOfByPredicate([&LocalServerAddress, ListenPort](const FString& PeerAddress) { FURL PeerURL(nullptr, ToCStr(PeerAddress), ETravelType::TRAVEL_Absolute); return PeerURL.Host.Equals(LocalServerAddress) && PeerURL.Port == ListenPort; })
130 Вызывает check(0 <= LocalPeerIndex && LocalPeerIndex < AllServerAddresses.Num())
132 Вызывает UE_LOGF(LogMultiServerTransport, Display, "FMultiServerTransport: LocalPeerIndex is %d", LocalPeerIndex)
134 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
135 Вызывает check(SocketSubsystem->IsSocketWaitSupported())
137 Объявляет — TSharedRef<FInternetAddr> ListenAddress = SocketSubsystem->CreateInternetAddr(FNetworkProtocolTypes::IPv4);
138 Вызывает ListenAddress->SetAnyAddress()
139 Вызывает ListenAddress->SetPort(ListenPort)
141 Записывает в ListenSocket значение SocketSubsystem->CreateUniqueSocket(TEXT("Stream"), TEXT("FMultiServerTransport Listener"), false)
142 Вызывает ListenSocket->SetNoDelay(true)
143 Вызывает ListenSocket->Bind(*ListenAddress)
148 Вызывает ListenSocket->Listen(AllServerAddresses.Num())
152 Объявляет — TSharedRef<FInternetAddr> EphemeralLoopbackAddress = SocketSubsystem->CreateInternetAddr(FNetworkProtocolTypes::IPv4);
153 Вызывает EphemeralLoopbackAddress->SetLoopbackAddress()
154 Вызывает EphemeralLoopbackAddress->SetPort(0)
156 Объявляет — FUniqueSocket LoopbackListenSocket = SocketSubsystem->CreateUniqueSocket(TEXT("Stream"), TEXT("FMultiServerTransport LoopbackListener"), false);
157 Вызывает LoopbackListenSocket->SetNoDelay(true)
158 Вызывает LoopbackListenSocket->Bind(*EphemeralLoopbackAddress)
159 Вызывает LoopbackListenSocket->Listen(1)
162 Вызывает LoopbackListenSocket->GetAddress(*EphemeralLoopbackAddress)
164 Записывает в LoopbackSendSocket значение SocketSubsystem->CreateUniqueSocket(TEXT("Stream"), TEXT("FMultiServerTransport LoopbackSend"), false)
165 Вызывает LoopbackSendSocket->SetNoDelay(true)
166 Вызывает LoopbackSendSocket->Connect(*EphemeralLoopbackAddress)
168 Записывает в LoopbackRecvSocket значение FUniqueSocket(LoopbackListenSocket->Accept(TEXT("FMultiServerTransport LoopbackRecv")))
172 Записывает в bIsRunning значение true
173 Записывает в TransportThread значение TUniquePtr<FRunnableThread>(FRunnableThread::Create(this, TEXT("FMultiServerTransport thread")))
178 Вызывает UE_LOGF(LogMultiServerTransport, Display, "FMultiServerTransport initial waiting for all server connections...")
179 Цикл с условием — while (!AllEndpointsConnectedEventQueue.Dequeue().IsSet())
181   Вызывает FPlatformProcess::Sleep(0.1f)
183 Вызывает UE_LOGF(LogMultiServerTransport, Display, "FMultiServerTransport all %d servers connected!", ConnectedEndpointCount)
189 Цикл — for (int32 PeerIndex = 0; PeerIndex < PeerStates.Num(); PeerIndex++)
191   Объявляет — TUniquePtr<FPeer>& PeerState = PeerStates[PeerIndex];
192   Записывает в PeerState->Endpoint значение NewObject<UMultiServerTransportEndpoint>(GetTransientPackage(), EndpointClass)
193   Записывает в PeerState->Endpoint->Transport значение this
194   Записывает в PeerState->Endpoint->PeerIndex значение PeerIndex
```

<a id="sym-698484"></a>

## FMultiServerTransport::FMultiServerTransport::__anon1af68f690102

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 125 · function

```
FMultiServerTransport::FMultiServerTransport::__anon1af68f690102(const FString& PeerAddress)
```

Лямбда AST · строки 125–128

```
124 Захват лямбды — [&LocalServerAddress, ListenPort]
126 Объявляет — FURL PeerURL(nullptr, ToCStr(PeerAddress), ETravelType::TRAVEL_Absolute);
127 Возвращает PeerURL.Host.Equals(LocalServerAddress) && PeerURL.Port == ListenPort
```

<a id="sym-698485"></a>

## FMultiServerTransport::~FMultiServerTransport

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 198 · function

```
FMultiServerTransport::~FMultiServerTransport()
```

AST · строки 198–204

```
200 Записывает в bIsRunning значение false
201 Вызывает SignalThreadWake()
203 Вызывает TransportThread->WaitForCompletion()
```

<a id="sym-698486"></a>

## FMultiServerTransport::CreatePendingPeerState

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 206 · function

```
void FMultiServerTransport::CreatePendingPeerState(FUniqueSocket && PeerSocket)
```

AST · строки 206–213

```
208 Вызывает UE_LOGF(LogMultiServerTransport, Verbose, "FMultiServerTransport: Creating pending peer state...")
210 Объявляет — TUniquePtr<FPendingPeer>& NewPendingPeerState = PendingPeerStates.Emplace_GetRef(MakeUnique<FPendingPeer>());
211 Записывает в NewPendingPeerState->CreationTimeSeconds значение FPlatformTime::Seconds()
212 Записывает в NewPendingPeerState->Socket значение MoveTemp(PeerSocket)
```

<a id="sym-698487"></a>

## FMultiServerTransport::CreatePeerState

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 215 · function

```
void FMultiServerTransport::CreatePeerState(FUniqueSocket && PeerSocket,const uint8 * AuthMessageBytes,uint32 AuthMessageBytesSize)
```

AST · строки 215–240

```
217 Объявляет — int32 PeerIndex = PeerStates.Num();
219 Объявляет — TUniquePtr<FPeer>& NewPeerState = PeerStates.Emplace_GetRef(MakeUnique<FPeer>());
220 Записывает в NewPeerState->Socket значение MoveTemp(PeerSocket)
221 Записывает в NewPeerState->SendStagingBuffer значение MakeUnique<uint8[]>(FPeer::SendStagingBufferSize)
222 Записывает в NewPeerState->RecvStagingBuffer значение MakeUnique<uint8[]>(FPeer::RecvStagingBufferSize)
224 Если (AuthMessageBytes)
228   Вызывает FMemory::Memcpy(NewPeerState->SendStagingBuffer.Get(), &MagicNumber, 4)
229   Обновляет NewPeerState->SendStagingBufferPutIndex операцией += с 4
231   Вызывает FMemory::Memcpy(NewPeerState->SendStagingBuffer.Get() + NewPeerState->SendStagingBufferPutIndex, AuthMessageBytes, AuthMessageBytesSize)
232   Обновляет NewPeerState->SendStagingBufferPutIndex операцией += с AuthMessageBytesSize
237 Объявляет — FBufferArchive HandshakeMessage;
238 Операция — HandshakeMessage << LocalPeerId
239 Вызывает NewPeerState->SendMessageQueue.Enqueue(MoveTemp(HandshakeMessage))
```

<a id="sym-698488"></a>

## FMultiServerTransport::AddReferencedObjects

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 242 · function

```
void FMultiServerTransport::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 242–248

```
244 Перебор — for (TUniquePtr<FPeer>& PeerState : PeerStates)
246   Вызывает Collector.AddReferencedObject(PeerState->Endpoint)
```

<a id="sym-698489"></a>

## FMultiServerTransport::GetReferencerName

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 250 · function

```
FString FMultiServerTransport::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FMultiServerTransport". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 250–253

```
252 Возвращает TEXT("FMultiServerTransport")
```

<a id="sym-698490"></a>

## CopyMemoryIntoSplitBuffer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 255 · function

```
void CopyMemoryIntoSplitBuffer(uint8 * DestBuffer,uint32 DestBufferSize,uint32 PutOffset,const void * SourceBuffer,uint32 SourceSize)
```

AST · строки 255–277

```
257 Объявляет — uint32 ToCopyFirstChunkSize = 0;
258 Объявляет — uint32 ToCopySecondChunkSize = 0;
260 Если ((PutOffset + SourceSize) <= DestBufferSize)
262   Записывает в ToCopyFirstChunkSize значение SourceSize
263   Записывает в ToCopySecondChunkSize значение 0
265 Иначе
267   Записывает в ToCopyFirstChunkSize значение DestBufferSize - PutOffset
268   Записывает в ToCopySecondChunkSize значение SourceSize - ToCopyFirstChunkSize
271 Вызывает FMemory::Memcpy(DestBuffer + PutOffset, SourceBuffer, ToCopyFirstChunkSize)
273 Если (ToCopySecondChunkSize > 0)
275   Вызывает FMemory::Memcpy(DestBuffer, (const uint8*)SourceBuffer + ToCopyFirstChunkSize, ToCopySecondChunkSize)
```

<a id="sym-698491"></a>

## CopyMemoryFromSplitBuffer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 279 · function

```
void CopyMemoryFromSplitBuffer(void * DestBuffer,const uint8 * SrcBuffer,uint32 SrcBufferSize,uint32 GetOffset,uint32 CopySize)
```

AST · строки 279–301

```
281 Объявляет — uint32 ToCopyFirstChunkSize = 0;
282 Объявляет — uint32 ToCopySecondChunkSize = 0;
284 Если ((GetOffset + CopySize) <= SrcBufferSize)
286   Записывает в ToCopyFirstChunkSize значение CopySize
287   Записывает в ToCopySecondChunkSize значение 0
289 Иначе
291   Записывает в ToCopyFirstChunkSize значение SrcBufferSize - GetOffset
292   Записывает в ToCopySecondChunkSize значение CopySize - ToCopyFirstChunkSize
295 Вызывает FMemory::Memcpy(DestBuffer, SrcBuffer + GetOffset, ToCopyFirstChunkSize)
297 Если (ToCopySecondChunkSize > 0)
299   Вызывает FMemory::Memcpy((uint8*)DestBuffer + ToCopyFirstChunkSize, SrcBuffer, ToCopySecondChunkSize)
```

<a id="sym-698492"></a>

## FMultiServerTransport::InitiateOutboundConnections

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 303 · function

```
void FMultiServerTransport::InitiateOutboundConnections()
```

AST · строки 303–401

```
305 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
337 Объявляет — const int32 CeilConnections = FMath::CeilToInt((AllServerAddresses.Num() - 1) / 2.0f);
338 Объявляет — const int32 FloorConnections = FMath::FloorToInt((AllServerAddresses.Num() - 1) / 2.0f);
343 Объявляет — const int32 NumToConnectTo = LocalPeerIndex < (AllServerAddresses.Num() / 2) ? CeilConnections : FloorConnections;
345 Объявляет — TSharedRef<FInternetAddr> RemoteAddress = SocketSubsystem->CreateInternetAddr(FNetworkProtocolTypes::IPv4);
347 Объявляет — FRandomStream RandomStream;
348 Вызывает RandomStream.GenerateNewSeed()
350 Цикл — for (int32 RemotePeerCount = 0; RemotePeerCount < NumToConnectTo; ++RemotePeerCount)
352   Объявляет — const int32 RemotePeerIndex = (LocalPeerIndex + RemotePeerCount + 1) % AllServerAddresses.Num();
353   Вызывает UE_LOGF(LogMultiServerTransport, Display, "FMultiServerTransport: Initiating connection to RemotePeerIndex %d...", RemotePeerIndex)
355   Объявляет — bool bIsAddressValid = false;
356   Вызывает RemoteAddress->SetIp(*AllServerAddresses[RemotePeerIndex], bIsAddressValid)
357   Вызывает check(bIsAddressValid)
359   Цикл — for (;;)
361     Объявляет — FUniqueSocket Socket = SocketSubsystem->CreateUniqueSocket(TEXT("Stream"), TEXT("FMultiServerTransport PeerSocket"), false);
362     Вызывает checkf(Socket, TEXT("FMultiServerTransport PeerSocket creation failed"))
364     Вызывает Socket->SetNoDelay(true)
366     Если (Socket->Connect(*RemoteAddress))
368       Операция — union { uint8 Nonce[NonceSize]; struct { uint32 NonceA; uint32 NonceB; uint32 NonceC; }; }
374       Операция — static_assert(NonceSize == 12);
375       Записывает в NonceA значение RandomStream.GetUnsignedInt()
376       Записывает в NonceB значение RandomStream.GetUnsignedInt()
377       Записывает в NonceC значение RandomStream.GetUnsignedInt()
380       Объявляет — uint8 AuthMessageBytes[AuthMessageSize];
383       Вызывает FMemory::Memcpy(&AuthMessageBytes[0], &Nonce[0], NonceSize)
386       Операция — static_assert(HMACHashSize == 20);
387       Вызывает FSHA1::HMACBuffer(SharedSessionKeySecret, SharedSessionKeySize, &Nonce[0], NonceSize, &AuthMessageBytes[AuthMessageSize - HMACHashSize])
390       Вызывает CreatePeerState(MoveTemp(Socket), AuthMessageBytes, AuthMessageSize)
391       Выходит из ближайшего цикла или switch — break;
393     Иначе
395       Вызывает UE_LOGF(LogMultiServerTransport, Warning, "FMultiServerTransport: Connection to RemotePeerIndex %d failed, retrying...", RemotePeerIndex)
398     Вызывает FPlatformProcess::Sleep(0.1f)
```

<a id="sym-698493"></a>

## FMultiServerTransport::FPendingPeer::TickPendingPeer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 403 · function

```
FMultiServerTransport::FPendingPeer::EPendingPeerTickResult FMultiServerTransport::FPendingPeer::TickPendingPeer(const uint8 * InSharedSessionKeySecret)
```

Границы Ctags · строки 403–463

```
406 Объявляет — double NowTime = FPlatformTime::Seconds();
408 Объявляет — bool bTimedOut = (NowTime - CreationTimeSeconds) > ConnectTimeout;
409 Объявляет — bool bIsValid = Socket.IsValid();
410 Объявляет — bool bPromoteToPeer = false;
413 Если (0 < MagicNumberOffset && MagicNumberOffset <= 4)
417   Если (FMemory::Memcmp(&MagicNumberBuffer, &MagicNumber, MagicNumberOffset) != 0)
419     Записывает в bIsValid значение false
420     Вызывает UE_LOGF(LogMultiServerTransport, Warning, "FMultiServerTransport: Pending Peer magic number BAD (offset %u)", MagicNumberOffset)
424 Если (MagicNumberOffset == 4)
428   Если (AuthMessageBufferOffset == AuthMessageSize)
431     Операция — static_assert(HMACHashSize == 20);
432     Объявляет — uint8 HmacToValidate[HMACHashSize];
433     Вызывает FSHA1::HMACBuffer(InSharedSessionKeySecret, SharedSessionKeySize, &AuthMessageBuffer[0], NonceSize, &HmacToValidate[0])
435     Если (FMemory::Memcmp(&HmacToValidate, &AuthMessageBuffer[AuthMessageSize - HMACHashSize], HMACHashSize) != 0)
437       Записывает в bIsValid значение false
438       Вызывает UE_LOGF(LogMultiServerTransport, Warning, "FMultiServerTransport: NONCE FAILED")
440     Иначе
442       Записывает в bPromoteToPeer значение true
447 Если (bPromoteToPeer)
449   Возвращает EPendingPeerTickResult::PromoteToPeer
452 Если (!bIsValid)
454   Возвращает EPendingPeerTickResult::IsInvalid
457 Если (bTimedOut)
459   Возвращает EPendingPeerTickResult::TimedOut
462 Возвращает EPendingPeerTickResult::StillPending
```

<a id="sym-698494"></a>

## FMultiServerTransport::FPendingPeer::HandlePendingPeerRecv

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 465 · function

```
void FMultiServerTransport::FPendingPeer::HandlePendingPeerRecv()
```

Границы Ctags · строки 465–497

```
468 Объявляет — uint8* RecvBuffer = nullptr;
469 Объявляет — uint32* RecvOffset = nullptr;
470 Объявляет — int32 RecvSize = 0;
471 Если (MagicNumberOffset < 4)
474   Записывает в RecvOffset значение &MagicNumberOffset
475   Записывает в RecvBuffer значение (uint8*)&MagicNumberBuffer
476   Записывает в RecvSize значение 4 - *RecvOffset
478 Иначе
481   Записывает в RecvOffset значение &AuthMessageBufferOffset
482   Записывает в RecvBuffer значение (uint8*)&AuthMessageBuffer
483   Записывает в RecvSize значение AuthMessageSize - *RecvOffset
486 Объявляет — int32 BytesRead = 0;
487 Если (Socket->Recv(RecvBuffer + *RecvOffset, RecvSize, BytesRead, ESocketReceiveFlags::None) && (BytesRead > 0))
489   Вызывает check(BytesRead <= RecvSize)
490   Обновляет *RecvOffset операцией += с BytesRead
492 Иначе
495   Записывает в Socket значение nullptr
```

<a id="sym-698495"></a>

## FMultiServerTransport::FPeer::StageOutgoingMessages

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 499 · function

```
void FMultiServerTransport::FPeer::StageOutgoingMessages()
```

Границы Ctags · строки 499–575

```
502 Цикл — for (;;)
504   Объявляет — uint32 StagingBufferUsedSpace = (SendStagingBufferPutIndex - SendStagingBufferGetIndex + SendStagingBufferSize) % SendStagingBufferSize;
505   Объявляет — uint32 StagingBufferFreeSpace = (SendStagingBufferSize - 1) - StagingBufferUsedSpace;
507   Если ((StagingBufferFreeSpace > 0) && (!SendMessageQueue.IsEmpty()))
509     Объявляет — TArray<uint8>* MessageToStage = nullptr;
510     Если (SendStagingBufferPendingMessageOffset >= 0)
513       Записывает в MessageToStage значение SendMessageQueue.Peek()
515     Иначе
519       Если (StagingBufferFreeSpace >= 4)
521         Записывает в MessageToStage значение SendMessageQueue.Peek()
523         Объявляет — uint32 MessageSize = MessageToStage->Num();
525         Вызывает CopyMemoryIntoSplitBuffer(SendStagingBuffer.Get(), SendStagingBufferSize, SendStagingBufferPutIndex, &MessageSize, 4)
526         Записывает в SendStagingBufferPendingMessageOffset значение 0
528         Записывает в SendStagingBufferPutIndex значение (SendStagingBufferPutIndex + 4) % SendStagingBufferSize
529         Обновляет StagingBufferFreeSpace операцией -= с 4
530         Обновляет StagingBufferUsedSpace операцией += с 4
532       Иначе
535         Выходит из ближайшего цикла или switch — break;
539     Если (MessageToStage)
541       Объявляет — uint32 MessageSizeRemaining = MessageToStage->Num() - SendStagingBufferPendingMessageOffset;
543       Объявляет — uint32 MessageSizeToStage = MessageSizeRemaining;
544       Если (MessageSizeToStage > StagingBufferFreeSpace)
546         Записывает в MessageSizeToStage значение StagingBufferFreeSpace
549       Если (MessageSizeToStage > 0)
551         Вызывает CopyMemoryIntoSplitBuffer( SendStagingBuffer.Get(), SendStagingBufferSize, SendStagingBufferPutIndex, &(*MessageToStage)[SendStagingBufferPendingMessageOffset], MessageSizeToStage)
555         Записывает в SendStagingBufferPutIndex значение (SendStagingBufferPutIndex + MessageSizeToStage) % SendStagingBufferSize
556         Обновляет SendStagingBufferPendingMessageOffset операцией += с MessageSizeToStage
558         Если (SendStagingBufferPendingMessageOffset == MessageToStage->Num())
561           Записывает в SendStagingBufferPendingMessageOffset значение -1
564           Вызывает SendMessageQueue.Dequeue()
569   Иначе
572     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-698496"></a>

## FMultiServerTransport::FPeer::HandlePeerSend

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 577 · function

```
bool FMultiServerTransport::FPeer::HandlePeerSend()
```

Границы Ctags · строки 577–605

```
580 Объявляет — uint32 SizeToSend = 0;
583 Вызывает check(SendStagingBufferPutIndex != SendStagingBufferGetIndex)
585 Если (SendStagingBufferPutIndex > SendStagingBufferGetIndex)
588   Записывает в SizeToSend значение SendStagingBufferPutIndex - SendStagingBufferGetIndex
590 Иначе
593   Записывает в SizeToSend значение SendStagingBufferSize - SendStagingBufferGetIndex
596 Объявляет — int32 BytesSent = 0;
597 Если (!Socket->Send(&SendStagingBuffer[SendStagingBufferGetIndex], SizeToSend, BytesSent))
599   Вызывает UE_LOGF(LogMultiServerTransport, Warning, "FMultiServerTransport socket send failed (endpoint disconnection) RemotePeerId=%ls", *RemotePeerId)
600   Возвращает false
603 Записывает в SendStagingBufferGetIndex значение (SendStagingBufferGetIndex + BytesSent) % SendStagingBufferSize
604 Возвращает true
```

<a id="sym-698497"></a>

## FMultiServerTransport::FPeer::HandlePeerRecv

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 607 · function

```
FMultiServerTransport::FPeer::EPeerRecvResult FMultiServerTransport::FPeer::HandlePeerRecv()
```

Границы Ctags · строки 607–699

```
609 Объявляет — uint32 StagingBufferUsedSpace = (RecvStagingBufferPutIndex - RecvStagingBufferGetIndex + RecvStagingBufferSize) % RecvStagingBufferSize;
610 Объявляет — uint32 StagingBufferFreeSpace = (RecvStagingBufferSize - 1) - StagingBufferUsedSpace;
616 Объявляет — uint32 RecvSize = FMath::Min(StagingBufferFreeSpace, RecvStagingBufferSize - RecvStagingBufferPutIndex);
618 Если (RecvSize > 0)
620   Объявляет — int32 BytesRead = 0;
621   Если (!Socket->Recv(RecvStagingBuffer.Get() + RecvStagingBufferPutIndex, RecvSize, BytesRead, ESocketReceiveFlags::None))
623     Вызывает UE_LOGF(LogMultiServerTransport, Warning, "FMultiServerTransport socket recv failed (endpoint disconnection) RemotePeerId=%ls", *RemotePeerId)
624     Возвращает EPeerRecvResult::Disconnected
626   Иначе
628     Записывает в RecvStagingBufferPutIndex значение (RecvStagingBufferPutIndex + BytesRead) % RecvStagingBufferSize
629     Обновляет StagingBufferUsedSpace операцией += с BytesRead
630     Обновляет StagingBufferFreeSpace операцией -= с BytesRead
634 Объявляет — bool bHandshakeReceived = false;
637 Цикл — for (;;)
639   Если (RecvMessageBuffer.Num() == 0)
642     Если (StagingBufferUsedSpace < 4)
644       Выходит из ближайшего цикла или switch — break;
647     Объявляет — uint32 MessageSize = 0;
648     Вызывает CopyMemoryFromSplitBuffer(&MessageSize, RecvStagingBuffer.Get(), RecvStagingBufferSize, RecvStagingBufferGetIndex, 4)
649     Записывает в RecvStagingBufferGetIndex значение (RecvStagingBufferGetIndex + 4) % RecvStagingBufferSize
650     Обновляет StagingBufferUsedSpace операцией -= с 4
652     Вызывает RecvMessageBuffer.SetNumUninitialized(MessageSize)
653     Записывает в RecvMessageBufferOffset значение 0
657   Объявляет — uint32 BodyBytesNeeded = RecvMessageBuffer.Num() - RecvMessageBufferOffset;
658   Объявляет — uint32 ToCopy = FMath::Min(BodyBytesNeeded, StagingBufferUsedSpace);
659   Если (ToCopy > 0)
661     Вызывает CopyMemoryFromSplitBuffer( RecvMessageBuffer.GetData() + RecvMessageBufferOffset, RecvStagingBuffer.Get(), RecvStagingBufferSize, RecvStagingBufferGetIndex, ToCopy)
665     Записывает в RecvStagingBufferGetIndex значение (RecvStagingBufferGetIndex + ToCopy) % RecvStagingBufferSize
666     Обновляет RecvMessageBufferOffset операцией += с ToCopy
667     Обновляет StagingBufferUsedSpace операцией -= с ToCopy
670   Если (RecvMessageBufferOffset == (uint32)RecvMessageBuffer.Num())
673     Если (RemotePeerId.IsEmpty())
677       Объявляет — FMemoryReader HandshakeMessage(RecvMessageBuffer);
678       Операция — HandshakeMessage << RemotePeerId
680       Записывает в bHandshakeReceived значение true
682     Иначе
685       Вызывает RecvMessageQueue.Enqueue(MoveTemp(RecvMessageBuffer))
689     Вызывает RecvMessageBuffer.Reset()
690     Записывает в RecvMessageBufferOffset значение 0
692   Иначе
694     Выходит из ближайшего цикла или switch — break;
698 Возвращает bHandshakeReceived ? EPeerRecvResult::HandshakeReceived : EPeerRecvResult::Ok
```

<a id="sym-698498"></a>

## FMultiServerTransport::Run

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 701 · function

```
uint32 FMultiServerTransport::Run()
```

AST · строки 701–940

```
703 Вызывает UE_LOGF(LogMultiServerTransport, Display, "FMultiServerTransport: Thread startup")
705 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
707 Вызывает InitiateOutboundConnections()
709 Если (AllServerAddresses.Num() <= 1)
711   Вызывает AllEndpointsConnectedEventQueue.Enqueue(true)
714 Объявляет — TArray<FSocket*> Sockets;
715 Объявляет — TArray<ISocketSubsystem::ESocketStateFlags> InOutSocketStates;
717 Цикл с условием — while (bIsRunning)
722   Цикл — for (int32 PendingPeerIndex = 0; PendingPeerIndex < PendingPeerStates.Num();)
724     Объявляет — TUniquePtr<FPendingPeer>& PendingPeerState = PendingPeerStates[PendingPeerIndex];
726     Объявляет — FPendingPeer::EPendingPeerTickResult TickResult = PendingPeerState->TickPendingPeer(SharedSessionKeySecret);
728     Если (TickResult == FPendingPeer::EPendingPeerTickResult::PromoteToPeer)
730       Вызывает UE_LOGF(LogMultiServerTransport, Verbose, "FMultiServerTransport: PROMOTING TO PEER")
731       Вызывает CreatePeerState(MoveTemp(PendingPeerState->Socket), nullptr, 0)
734       Вызывает PendingPeerStates.RemoveAt(PendingPeerIndex)
736     Иначе
736       Если ((TickResult == FPendingPeer::EPendingPeerTickResult::TimedOut) || (TickResult == FPendingPeer::EPendingPeerTickResult::IsInvalid))
738         Вызывает PendingPeerStates.RemoveAt(PendingPeerIndex)
740       Иначе
742         Вызывает check(TickResult == FPendingPeer::EPendingPeerTickResult::StillPending)
743         Операция — PendingPeerIndex++
750   Цикл — for (int32 PeerIndex = 0; PeerIndex < PeerStates.Num(); PeerIndex++)
752     Объявляет — TUniquePtr<FPeer>& PeerState = PeerStates[PeerIndex];
753     Вызывает PeerState->StageOutgoingMessages()
760   Вызывает Sockets.Reset()
761   Вызывает InOutSocketStates.Reset()
766   Объявляет — const int32 PendingPeerCount = PendingPeerStates.Num();
767   Цикл — for (int32 PendingPeerIndex = 0; PendingPeerIndex < PendingPeerStates.Num(); PendingPeerIndex++)
769     Объявляет — TUniquePtr<FPendingPeer>& PendingPeerState = PendingPeerStates[PendingPeerIndex];
771     Объявляет — uint8 RequestFlags = 0;
772     Обновляет RequestFlags операцией |= с (uint8)ISocketSubsystem::ESocketStateFlags::Readable
773     Обновляет RequestFlags операцией |= с (uint8)ISocketSubsystem::ESocketStateFlags::Error
775     Вызывает Sockets.Add(PendingPeerState->Socket.Get())
776     Вызывает InOutSocketStates.Add((ISocketSubsystem::ESocketStateFlags)RequestFlags)
782   Объявляет — const int32 PeerCount = PeerStates.Num();
783   Цикл — for (int32 PeerIndex = 0; PeerIndex < PeerStates.Num(); PeerIndex++)
785     Объявляет — TUniquePtr<FPeer>& PeerState = PeerStates[PeerIndex];
787     Объявляет — uint8 RequestFlags = 0;
788     Обновляет RequestFlags операцией |= с (uint8)ISocketSubsystem::ESocketStateFlags::Readable
789     Обновляет RequestFlags операцией |= с (uint8)ISocketSubsystem::ESocketStateFlags::Error
791     Если (PeerState->SendStagingBufferPutIndex != PeerState->SendStagingBufferGetIndex)
793       Обновляет RequestFlags операцией |= с (uint8)ISocketSubsystem::ESocketStateFlags::Writable
796     Вызывает Sockets.Add(PeerState->Socket.Get())
797     Вызывает InOutSocketStates.Add((ISocketSubsystem::ESocketStateFlags)RequestFlags)
803   Объявляет — uint32 ListenSocketIndex = 0;
804   Если (ListenSocket)
806     Записывает в ListenSocketIndex значение Sockets.Num()
807     Вызывает Sockets.Add(ListenSocket.Get())
809     Объявляет — uint8 RequestFlags = 0;
810     Обновляет RequestFlags операцией |= с (uint8)ISocketSubsystem::ESocketStateFlags::Readable
811     Обновляет RequestFlags операцией |= с (uint8)ISocketSubsystem::ESocketStateFlags::Error
812     Вызывает InOutSocketStates.Add((ISocketSubsystem::ESocketStateFlags)RequestFlags)
818   Объявляет — uint32 ThreadWakeSocketIndex = Sockets.Num();
820   Вызывает Sockets.Add(LoopbackRecvSocket.Get())
822   Объявляет — uint8 RequestFlags = 0;
823   Обновляет RequestFlags операцией |= с (uint8)ISocketSubsystem::ESocketStateFlags::Readable
824   Обновляет RequestFlags операцией |= с (uint8)ISocketSubsystem::ESocketStateFlags::Error
825   Вызывает InOutSocketStates.Add((ISocketSubsystem::ESocketStateFlags)RequestFlags)
831   Вызывает SocketSubsystem->QuerySocketStateMany(Sockets, InOutSocketStates, FTimespan(-1))
836   Цикл — for (int32 SocketIndex = 0; SocketIndex < Sockets.Num(); SocketIndex++)
838     Объявляет — FSocket* Socket = Sockets[SocketIndex];
839     Объявляет — uint8 SocketState = (uint8)InOutSocketStates[SocketIndex];
841     Если (SocketState != 0)
843       Если (SocketIndex < PendingPeerCount)
848         Объявляет — TUniquePtr<FPendingPeer>& PendingPeerState = PendingPeerStates[SocketIndex];
850         Если (SocketState & (uint8)ISocketSubsystem::ESocketStateFlags::Error)
852           Вызывает UE_LOGF(LogMultiServerTransport, Verbose, "FMultiServerTransport: error on pending socket %d", SocketIndex)
855           Записывает в PendingPeerState->Socket значение nullptr
857         Иначе
857           Если (SocketState & (uint8)ISocketSubsystem::ESocketStateFlags::Readable)
859             Вызывает PendingPeerState->HandlePendingPeerRecv()
862       Иначе
862         Если (SocketIndex < PendingPeerCount + PeerCount)
867           Объявляет — TUniquePtr<FPeer>& PeerState = PeerStates[SocketIndex - PendingPeerCount];
869           Если (SocketState & (uint8)ISocketSubsystem::ESocketStateFlags::Error)
871             Вызывает UE_LOGF(LogMultiServerTransport, Warning, "FMultiServerTransport detected disconnection of peer")
872             Записывает в bIsRunning значение false
875           Если (SocketState & (uint8)ISocketSubsystem::ESocketStateFlags::Writable)
877             Если (!PeerState->HandlePeerSend())
879               Записывает в bIsRunning значение false
883           Если (SocketState & (uint8)ISocketSubsystem::ESocketStateFlags::Readable)
885             Объявляет — FPeer::EPeerRecvResult RecvResult = PeerState->HandlePeerRecv();
886             Если (RecvResult == FPeer::EPeerRecvResult::Disconnected)
888               Записывает в bIsRunning значение false
890             Иначе
890               Если (RecvResult == FPeer::EPeerRecvResult::HandshakeReceived)
892                 Операция — ConnectedEndpointCount++
893                 Если (ConnectedEndpointCount == AllServerAddresses.Num() - 1)
896                   Вызывает UE_LOGF(LogMultiServerTransport, Display, "FMultiServerTransport: All %d endpoints connected, tearing down listen socket", ConnectedEndpointCount)
897                   Записывает в ListenSocket значение nullptr
900                   Вызывает AllEndpointsConnectedEventQueue.Enqueue(true)
905         Иначе
905           Если (ListenSocket && (SocketIndex == ListenSocketIndex))
907             Вызывает check (Socket == ListenSocket.Get())
909             Если (SocketState & (uint8)ISocketSubsystem::ESocketStateFlags::Readable)
911               Вызывает UE_LOGF(LogMultiServerTransport, Display, "FMultiServerTransport: Accepted connection...")
914               Объявляет — FSocket* NewPeerSocket = ListenSocket->Accept(TEXT("FMultiServerTransport PeerSocket"));
915               Вызывает CreatePendingPeerState(FUniqueSocket(NewPeerSocket))
918           Иначе
918             Если (SocketIndex == ThreadWakeSocketIndex)
920               Вызывает check (Socket == LoopbackRecvSocket.Get())
924               Объявляет — uint8 TempSignals[32];
926               Если (SocketState & (uint8)ISocketSubsystem::ESocketStateFlags::Readable)
928                 Объявляет — int32 BytesRead = 0;
929                 Если (!Socket->Recv(TempSignals, 32, BytesRead, ESocketReceiveFlags::None))
931                   Вызывает UE_LOGF(LogMultiServerTransport, Fatal, "FMultiServerTransport unexpected recv error on LoopbackRecvSocket.")
939 Возвращает 0
```

<a id="sym-698499"></a>

## FMultiServerTransport::SignalThreadWake

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 942 · function

```
void FMultiServerTransport::SignalThreadWake()
```

AST · строки 942–951

```
945 Объявляет — uint8 TheByte = 0xEE;
947 Объявляет — int32 BytesSent = 0;
948 Вызывает LoopbackSendSocket->Send(&TheByte, 1, BytesSent)
950 Вызывает check(BytesSent == 1)
```

<a id="sym-698500"></a>

## FMultiServerTransport::GetEndpointForRemotePeer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 953 · function

```
UMultiServerTransportEndpoint * FMultiServerTransport::GetEndpointForRemotePeer(FStringView RemotePeerId) const
```

AST · строки 953–965

```
955 Цикл — for (int32 PeerIndex = 0; PeerIndex < PeerStates.Num(); PeerIndex++)
957   Объявляет — const TUniquePtr<FPeer>& PeerState = PeerStates[PeerIndex];
958   Если (RemotePeerId.Equals(PeerState->RemotePeerId, ESearchCase::IgnoreCase))
960     Возвращает PeerState->Endpoint
964 Возвращает nullptr
```

<a id="sym-698501"></a>

## FMultiServerTransport::ForEachEndpoint

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 967 · function

```
void FMultiServerTransport::ForEachEndpoint(TFunctionRef<void (UMultiServerTransportEndpoint *)> Operation) const
```

AST · строки 967–974

```
969 Цикл — for (int32 PeerIndex = 0; PeerIndex < PeerStates.Num(); PeerIndex++)
971   Объявляет — const TUniquePtr<FPeer>& PeerState = PeerStates[PeerIndex];
972   Вызывает Operation(PeerState->Endpoint)
```

<a id="sym-698502"></a>

## FMultiServerTransport::GameThreadTick

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 976 · function

```
bool FMultiServerTransport::GameThreadTick()
```

AST · строки 976–1040

```
978 Объявляет — const uint32 AllocaBufferSize = 1024;
979 Объявляет — uint8* AllocaBuffer = static_cast<uint8*>(FMemory_Alloca(AllocaBufferSize));
982 Цикл — for (int32 PeerIndex = 0; PeerIndex < PeerStates.Num(); PeerIndex++)
984   Объявляет — const TUniquePtr<FPeer>& PeerState = PeerStates[PeerIndex];
985   Объявляет — TObjectPtr<UMultiServerTransportEndpoint> PeerEndpoint = PeerState->Endpoint;
987   Цикл — for (;;)
989     Объявляет — TOptional<TArray<uint8>> IncomingRPC = PeerState->RecvMessageQueue.Dequeue();
990     Если (!IncomingRPC.IsSet())
992       Выходит из ближайшего цикла или switch — break;
996     Объявляет — FMultiServerTransportReader RPCMessage(IncomingRPC.GetValue());
998     Объявляет — FName FunctionName;
999     Операция — RPCMessage << FunctionName
1001     Объявляет — UFunction* Function = PeerEndpoint->FindFunctionChecked(FunctionName);
1004     Объявляет — uint32 ParmsSize = Function->ParmsSize;
1005     Объявляет — bool bAllocParms = ParmsSize > AllocaBufferSize;
1006     Объявляет — uint8* Parms = bAllocParms ? static_cast<uint8*>(FMemory::Malloc(ParmsSize)) : AllocaBuffer;
1007     Вызывает FMemory::Memzero(Parms, Function->ParmsSize)
1010     Вызывает Function->InitializeStruct(Parms)
1013     Цикл — for (TFieldIterator<FProperty> ParamIt(Function); ParamIt && (ParamIt->PropertyFlags & CPF_Parm); ++ParamIt)
1015       Объявляет — FProperty* Param = *ParamIt;
1017       Объявляет — const bool bIsInput = !Param->HasAnyPropertyFlags(CPF_OutParm) || Param->HasAnyPropertyFlags(CPF_ReferenceParm);
1018       Если (bIsInput)
1020         Объявляет — void* PropertyPtr = (uint8*)Parms + Param->GetOffset_ForUFunction();
1021         Вызывает Param->SerializeItem(FStructuredArchiveFromArchive(RPCMessage).GetSlot(), PropertyPtr)
1026     Объявляет — UE::Net::Private::FScopedRemoteRPCMode ReceivingRemoteRPC(Function, UE::Net::Private::ERemoteFunctionMode::Receiving);
1027     Вызывает PeerEndpoint->ProcessEvent(Function, Parms)
1030     Вызывает Function->DestroyStruct(Parms)
1032     Если (bAllocParms)
1034       Вызывает FMemory::Free(Parms)
1039 Возвращает bIsRunning.Load()
```

<a id="sym-698503"></a>

## FMultiServerTransport::SendToPeer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 1042 · function

```
void FMultiServerTransport::SendToPeer(int32 PeerIndex,TArray<uint8> && Message)
```

AST · строки 1042–1048

```
1044 Объявляет — TUniquePtr<FPeer>& PeerState = PeerStates[PeerIndex];
1046 Вызывает PeerState->SendMessageQueue.Enqueue(MoveTemp(Message))
1047 Вызывает SignalThreadWake()
```

<a id="sym-698504"></a>

## UMultiServerTransportEndpoint::GetLocalPeerId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 1050 · function

```
FString UMultiServerTransportEndpoint::GetLocalPeerId() const
```

AST · строки 1050–1053

```
1052 Возвращает Transport->LocalPeerId
```

<a id="sym-698505"></a>

## UMultiServerTransportEndpoint::GetRemotePeerId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 1055 · function

```
FString UMultiServerTransportEndpoint::GetRemotePeerId() const
```

AST · строки 1055–1060

```
1057 Объявляет — TUniquePtr<FMultiServerTransport::FPeer>& PeerState = Transport->PeerStates[PeerIndex];
1059 Возвращает PeerState->RemotePeerId
```

<a id="sym-698506"></a>

## UMultiServerTransportEndpoint::GetFunctionCallspace

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 1062 · function

```
int32 UMultiServerTransportEndpoint::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

AST · строки 1062–1079

```
1064 Если (!(Function->FunctionFlags & FUNC_Net))
1067   Возвращает FunctionCallspace::Local
1071 Если (UE::Net::Private::FCoreNetContext::Get()->GetCurrentRemoteFunctionMode() == UE::Net::Private::ERemoteFunctionMode::Receiving)
1074   Возвращает FunctionCallspace::Local
1078 Возвращает FunctionCallspace::Remote
```

<a id="sym-698507"></a>

## UMultiServerTransportEndpoint::CallRemoteFunction

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Private/MultiServerTransport.cpp, строка 1081 · function

```
bool UMultiServerTransportEndpoint::CallRemoteFunction(UFunction * Function,void * Parms,struct FOutParmRec * OutParms,FFrame * Stack)
```

AST · строки 1081–1108

```
1083 Объявляет — TArray<uint8> RPCMessageBuffer;
1084 Объявляет — FMultiServerTransportWriter RPCMessage(RPCMessageBuffer);
1086 Объявляет — FName FunctionName = Function->GetFName();
1087 Операция — RPCMessage << FunctionName
1089 Цикл — for (TFieldIterator<FProperty> ParamIt(Function); ParamIt && (ParamIt->PropertyFlags & CPF_Parm); ++ParamIt)
1091   Объявляет — FProperty* Param = *ParamIt;
1093   Объявляет — const bool bIsInput = !Param->HasAnyPropertyFlags(CPF_OutParm) || Param->HasAnyPropertyFlags(CPF_ReferenceParm);
1094   Если (bIsInput)
1096     Объявляет — void* PropertyPtr = (uint8*)Parms + Param->GetOffset_ForUFunction();
1097     Вызывает Param->SerializeItem(FStructuredArchiveFromArchive(RPCMessage).GetSlot(), PropertyPtr)
1102 Вложенное определение — UE_AUTORTFM_ONCOMMIT(this, RPCMessageBuffer)
1105 Операция — ;
1107 Возвращает true
```

<a id="sym-698508"></a>

## DECLARE_DELEGATE

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 11 · prototype

```
DECLARE_DELEGATE(FOnMultiServerConnectionEstablished)
```

Явное объявление · строки 11–11

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnMultiServerConnectionEstablished). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-698509"></a>

## AMultiServerBeaconClient::AMultiServerBeaconClient

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 26 · prototype

```
AMultiServerBeaconClient::AMultiServerBeaconClient()
```

[Разбор связанной реализации](symbols-0699.md#sym-698277)

<a id="sym-698510"></a>

## AMultiServerBeaconClient::DestroyBeacon

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 29 · prototype

```
void AMultiServerBeaconClient::DestroyBeacon()
```

[Разбор связанной реализации](symbols-0699.md#sym-698280)

Комментарий исходника

```
~ Begin AOnlineBeaconClient interface
```

<a id="sym-698511"></a>

## AMultiServerBeaconClient::OnConnected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 30 · prototype

```
void AMultiServerBeaconClient::OnConnected()
```

[Разбор связанной реализации](symbols-0699.md#sym-698279)

<a id="sym-698512"></a>

## AMultiServerBeaconClient::OnFailure

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 31 · prototype

```
void AMultiServerBeaconClient::OnFailure()
```

[Разбор связанной реализации](symbols-0699.md#sym-698283)

<a id="sym-698513"></a>

## AMultiServerBeaconClient::InitBase

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 35 · prototype

```
bool AMultiServerBeaconClient::InitBase()
```

[Разбор связанной реализации](symbols-0699.md#sym-698284)

Комментарий исходника

```
~ Begin AOnlineBeacon interface
```

<a id="sym-698514"></a>

## AMultiServerBeaconClient::ConnectToServer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 45 · prototype

```
void AMultiServerBeaconClient::ConnectToServer(const FString & ConnectInfo)
```

[Разбор связанной реализации](symbols-0699.md#sym-698281)

Комментарий исходника

```
Attempt to connect to another specified MultiServer node.
AOnlineBeaconClient::OnFailure will be called immediately if there's a problem
within this call.

@param ConnectionInfo	Information
```

<a id="sym-698515"></a>

## AMultiServerBeaconClient::SetOwningNode

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 47 · function

```
void AMultiServerBeaconClient::SetOwningNode(UMultiServerNode * InOwningNode)
```

Выполняет присваивание OwningNode из InOwningNode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–47

```
47 Записывает в OwningNode значение InOwningNode
```

<a id="sym-698516"></a>

## AMultiServerBeaconClient::ServerUpdateLevelVisibility

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 50 · prototype

```
void AMultiServerBeaconClient::ServerUpdateLevelVisibility(const FUpdateLevelVisibilityLevelInfo & LevelVisibility)
```

Явное объявление · строки 50–50

```
50 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdateLevelVisibility_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0699.md#sym-698285)

<a id="sym-698517"></a>

## AMultiServerBeaconClient::ServerUpdateMultipleLevelsVisibility

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 53 · prototype

```
void AMultiServerBeaconClient::ServerUpdateMultipleLevelsVisibility(const TArray<FUpdateLevelVisibilityLevelInfo> & LevelVisibilities)
```

Явное объявление · строки 53–53

```
53 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerUpdateMultipleLevelsVisibility_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0699.md#sym-698287)

<a id="sym-698518"></a>

## AMultiServerBeaconClient::GetRemotePeerId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 56 · prototype

```
FString AMultiServerBeaconClient::GetRemotePeerId() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698290)

Комментарий исходника

```
The Id on the other side of the connection
```

<a id="sym-698519"></a>

## AMultiServerBeaconClient::GetLocalPeerId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 59 · prototype

```
FString AMultiServerBeaconClient::GetLocalPeerId() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698291)

Комментарий исходника

```
The Id on the local side of the connection
```

<a id="sym-698520"></a>

## AMultiServerBeaconClient::IsAuthorityBeacon

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 67 · prototype

```
bool AMultiServerBeaconClient::IsAuthorityBeacon() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698292)

Комментарий исходника

```
Actor Role on client beacons stays as authority, so this function can be used to determine whether this instance is acting as an authority.
Currently, can be used to know whether a Client or Server RPC should be called from this instance.
But once a new RPC type that supports both clients and servers simultaneously is added, this concept will be
abstracted and we shouldn't need this function anymore.
```

<a id="sym-698521"></a>

## AMultiServerBeaconClient::OnLevelRemovedFromWorld

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 73 · prototype

```
void AMultiServerBeaconClient::OnLevelRemovedFromWorld(class ULevel * Level,class UWorld * World)
```

[Разбор связанной реализации](symbols-0699.md#sym-698293)

<a id="sym-698522"></a>

## AMultiServerBeaconClient::OnLevelAddedToWorld

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 74 · prototype

```
void AMultiServerBeaconClient::OnLevelAddedToWorld(class ULevel * Level,class UWorld * World)
```

[Разбор связанной реализации](symbols-0699.md#sym-698294)

<a id="sym-698523"></a>

## AMultiServerBeaconClient::NetworkRemapPath

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 79 · prototype

```
FName AMultiServerBeaconClient::NetworkRemapPath(FName InPackageName,bool bReading)
```

[Разбор связанной реализации](symbols-0699.md#sym-698278)

<a id="sym-698524"></a>

## AMultiServerBeaconClient::ClientPeerConnected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 85 · prototype

```
void AMultiServerBeaconClient::ClientPeerConnected(const FString & NewRemotePeerId,AMultiServerBeaconClient * Beacon)
```

Явное объявление · строки 85–85

```
85 Сетевой вызов Client. Целевая сторона исполнения — на клиенте-владельце. Нативный обработчик называется ClientPeerConnected_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0699.md#sym-698282)

<a id="sym-698525"></a>

## AMultiServerBeaconClient::ServerSetRemotePeerId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerBeaconClient.h, строка 88 · prototype

```
void AMultiServerBeaconClient::ServerSetRemotePeerId(const FString & NewRemotePeerId)
```

Явное объявление · строки 88–88

```
88 Сетевой вызов Server. Целевая сторона исполнения — на сервере. Нативный обработчик называется ServerSetRemotePeerId_Implementation. Маршрут вызова зависит от стороны, владения и репликации объекта. Источник правил — Source/Runtime/CoreUObject/Public/UObject/ObjectMacros.h:1006–1015.
```

[Нативный обработчик](symbols-0699.md#sym-698289)

<a id="sym-698526"></a>

## DECLARE_MULTICAST_DELEGATE_ThreeParams

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 19 · prototype

```
DECLARE_MULTICAST_DELEGATE_ThreeParams(FOnMultiServerConnectedEvent,const FString &,const FString &,AMultiServerBeaconClient *)
```

Явное объявление · строки 19–19

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMultiServerConnectedEvent,const FString &,const FString &,AMultiServerBeaconClient *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:67  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-698527"></a>

## DECLARE_MULTICAST_DELEGATE_OneParam

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 20 · prototype

```
DECLARE_MULTICAST_DELEGATE_OneParam(FOnAllServersConnectedEvent,UMultiServerNode *)
```

Явное объявление · строки 20–20

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnAllServersConnectedEvent,UMultiServerNode *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:49  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-698528"></a>

## UMultiServerNode::UMultiServerNode

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 70 · prototype

```
UMultiServerNode::UMultiServerNode()
```

[Разбор связанной реализации](symbols-0699.md#sym-698317)

<a id="sym-698529"></a>

## UMultiServerNode::Create

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 72 · prototype

```
UMultiServerNode * UMultiServerNode::Create(const FMultiServerNodeCreateParams & Params)
```

[Разбор связанной реализации](symbols-0699.md#sym-698319)

<a id="sym-698530"></a>

## UMultiServerNode::ParseCommandLineIntoCreateParams

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 74 · prototype

```
void UMultiServerNode::ParseCommandLineIntoCreateParams(FMultiServerNodeCreateParams & InOutParams)
```

[Разбор связанной реализации](symbols-0699.md#sym-698316)

<a id="sym-698531"></a>

## UMultiServerNode::BeginDestroy

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 76 · prototype

```
void UMultiServerNode::BeginDestroy()
```

[Разбор связанной реализации](symbols-0699.md#sym-698320)

<a id="sym-698532"></a>

## UMultiServerNode::AreAllServersConnected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 79 · prototype

```
bool UMultiServerNode::AreAllServersConnected() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698318)

Комментарий исходника

```
@return true if all of the servers we are expecting have connected and registered with this node
```

<a id="sym-698533"></a>

## UMultiServerNode::RegisterServer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 81 · prototype

```
bool UMultiServerNode::RegisterServer(const FMultiServerNodeCreateParams & Params)
```

[Разбор связанной реализации](symbols-0699.md#sym-698321)

<a id="sym-698534"></a>

## UMultiServerNode::GetBeaconClientForRemotePeer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 83 · prototype

```
AMultiServerBeaconClient * UMultiServerNode::GetBeaconClientForRemotePeer(FStringView RemotePeerId) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698330)

<a id="sym-698535"></a>

## UMultiServerNode::GetBeaconClientForRemotePeer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 86 · prototype

```
T * UMultiServerNode::GetBeaconClientForRemotePeer(FStringView RemotePeerId) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698553)

<a id="sym-698536"></a>

## UMultiServerNode::GetBeaconClientForURL

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 88 · prototype

```
AMultiServerBeaconClient * UMultiServerNode::GetBeaconClientForURL(const FString & InURL) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698331)

<a id="sym-698537"></a>

## UMultiServerNode::GetBeaconClientForURL

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 91 · prototype

```
T * UMultiServerNode::GetBeaconClientForURL(const FString & InURL) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698554)

<a id="sym-698538"></a>

## UMultiServerNode::GetLocalPeerId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 93 · function

```
FString UMultiServerNode::GetLocalPeerId() const
```

AST · строки 93–93

```
93 Возвращает LocalPeerId
```

<a id="sym-698539"></a>

## UMultiServerNode::GetRetryConnectDelay

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 95 · function

```
float UMultiServerNode::GetRetryConnectDelay() const
```

AST · строки 95–95

```
95 Возвращает RetryConnectDelay
```

<a id="sym-698540"></a>

## UMultiServerNode::GetRetryConnectMaxDelay

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 96 · function

```
float UMultiServerNode::GetRetryConnectMaxDelay() const
```

AST · строки 96–96

```
96 Возвращает RetryConnectMaxDelay
```

<a id="sym-698541"></a>

## UMultiServerNode::GetUserBeaconClass

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 98 · function

```
TSubclassOf<AMultiServerBeaconClient> UMultiServerNode::GetUserBeaconClass() const
```

AST · строки 98–98

```
98 Возвращает UserBeaconClass
```

<a id="sym-698542"></a>

## UMultiServerNode::ForEachBeaconClient

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 100 · prototype

```
void UMultiServerNode::ForEachBeaconClient(TFunctionRef<void (AMultiServerBeaconClient *)> Operation) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698332)

<a id="sym-698543"></a>

## UMultiServerNode::ForEachNetDriver

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 102 · prototype

```
void UMultiServerNode::ForEachNetDriver(TFunctionRef<void (UNetDriver *)> Operation) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698333)

<a id="sym-698544"></a>

## UMultiServerNode::GetConnectionCount

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 105 · prototype

```
uint32 UMultiServerNode::GetConnectionCount() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698334)

Комментарий исходника

```
How many acknolwedged connections do we have?
```

<a id="sym-698545"></a>

## UMultiServerNode::GetNumExpectedConnections

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 108 · function

```
uint32 UMultiServerNode::GetNumExpectedConnections() const
```

AST · строки 108–108

```
108 Возвращает (NumExpectedServers > 0) ? NumExpectedServers - 1 : 0
```

<a id="sym-698546"></a>

## UMultiServerNode::NotifyMultiServerConnected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 111 · prototype

```
void UMultiServerNode::NotifyMultiServerConnected(const FString & LocalServerId,const FString & ConnectedRemoteServerId,AMultiServerBeaconClient * ConnectionToServer)
```

[Разбор связанной реализации](symbols-0699.md#sym-698336)

Комментарий исходника

```
Notify this MultiServerNode that a Beacon has connected to it
```

<a id="sym-698547"></a>

## UMultiServerNode::OnAllServersConnected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 114 · function

```
TMulticastDelegateRegistration<void (UMultiServerNode *)> & UMultiServerNode::OnAllServersConnected()
```

Границы Ctags · строки 114–117

```
116 Возвращает OnAllServersConnectedEvent
```

<a id="sym-698548"></a>

## UMultiServerNode::BroadcastAllServersConnected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 119 · function

```
void UMultiServerNode::BroadcastAllServersConnected()
```

Передаёт управление OnAllServersConnectedEvent.Broadcast с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 119–122

```
121 Вызывает OnAllServersConnectedEvent.Broadcast(this)
```

<a id="sym-698549"></a>

## UMultiServerNode::RegisterTickEvents

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 162 · prototype

```
void UMultiServerNode::RegisterTickEvents()
```

[Разбор связанной реализации](symbols-0699.md#sym-698324)

<a id="sym-698550"></a>

## UMultiServerNode::UnregisterTickEvents

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 163 · prototype

```
void UMultiServerNode::UnregisterTickEvents()
```

[Разбор связанной реализации](symbols-0699.md#sym-698325)

<a id="sym-698551"></a>

## UMultiServerNode::InternalTickDispatch

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 165 · prototype

```
void UMultiServerNode::InternalTickDispatch(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0699.md#sym-698326)

<a id="sym-698552"></a>

## UMultiServerNode::InternalTickFlush

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 166 · prototype

```
void UMultiServerNode::InternalTickFlush(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0699.md#sym-698328)

<a id="sym-698553"></a>

## UMultiServerNode::GetBeaconClientForRemotePeer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 170 · function

```
T * UMultiServerNode::GetBeaconClientForRemotePeer(FStringView RemotePeerId) const
```

AST · строки 170–173

```
172 Возвращает Cast<T>(GetBeaconClientForRemotePeer(RemotePeerId))
```

<a id="sym-698554"></a>

## UMultiServerNode::GetBeaconClientForURL

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerNode.h, строка 176 · function

```
T * UMultiServerNode::GetBeaconClientForURL(const FString & InURL) const
```

AST · строки 176–179

```
178 Возвращает Cast<T>(GetBeaconClientForURL(InURL))
```

<a id="sym-698555"></a>

## UE::MultiServerProxy::Private::FPendingBroadcastRPC::FPendingBroadcastRPC

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 27 · prototype

```
UE::MultiServerProxy::Private::FPendingBroadcastRPC::FPendingBroadcastRPC()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-698556"></a>

## UE::MultiServerProxy::Private::FPendingBroadcastRPC::FPendingBroadcastRPC

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 28 · prototype

```
UE::MultiServerProxy::Private::FPendingBroadcastRPC::FPendingBroadcastRPC(FPendingBroadcastRPC && Other)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-698557"></a>

## UE::MultiServerProxy::Private::FPendingBroadcastRPC::operator =

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 29 · prototype

```
FPendingBroadcastRPC & UE::MultiServerProxy::Private::FPendingBroadcastRPC::operator =(FPendingBroadcastRPC && Other)
```

Явное объявление · строки 29–29

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-698558"></a>

## UE::MultiServerProxy::Private::FPendingBroadcastRPC::FPendingBroadcastRPC

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 31 · prototype

```
UE::MultiServerProxy::Private::FPendingBroadcastRPC::FPendingBroadcastRPC(const UFunction * InFunction,const void * InParms,const UObject * InSubObject)
```

[Разбор связанной реализации](symbols-0699.md#sym-698355)

<a id="sym-698559"></a>

## UE::MultiServerProxy::Private::FPendingBroadcastRPC::FPendingBroadcastRPC

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 32 · prototype

```
UE::MultiServerProxy::Private::FPendingBroadcastRPC::FPendingBroadcastRPC(const FPendingBroadcastRPC & Other)
```

[Разбор связанной реализации](symbols-0699.md#sym-698356)

<a id="sym-698560"></a>

## UE::MultiServerProxy::Private::FPendingBroadcastRPC::operator =

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 33 · prototype

```
FPendingBroadcastRPC & UE::MultiServerProxy::Private::FPendingBroadcastRPC::operator =(const FPendingBroadcastRPC & Other)
```

[Разбор связанной реализации](symbols-0699.md#sym-698357)

<a id="sym-698561"></a>

## UE::MultiServerProxy::Private::FPendingBroadcastRPC::~FPendingBroadcastRPC

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 34 · prototype

```
UE::MultiServerProxy::Private::FPendingBroadcastRPC::~FPendingBroadcastRPC()
```

[Разбор связанной реализации](symbols-0699.md#sym-698358)

<a id="sym-698562"></a>

## UE::MultiServerProxy::Private::FPendingBroadcastRPC::DestroyParms

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 36 · prototype

```
void UE::MultiServerProxy::Private::FPendingBroadcastRPC::DestroyParms()
```

[Разбор связанной реализации](symbols-0699.md#sym-698359)

<a id="sym-698563"></a>

## FProxyNetGUIDCache::FProxyNetGUIDCache

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 59 · prototype

```
FProxyNetGUIDCache::FProxyNetGUIDCache(UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-0699.md#sym-698368)

<a id="sym-698564"></a>

## FProxyNetGUIDCache::AssignNewNetGUID_Server

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 61 · prototype

```
FNetworkGUID FProxyNetGUIDCache::AssignNewNetGUID_Server(UObject * Object)
```

[Разбор связанной реализации](symbols-0699.md#sym-698369)

<a id="sym-698565"></a>

## FProxyNetGUIDCache::AssignNewNetGUIDFromPath_Server

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 62 · prototype

```
FNetworkGUID FProxyNetGUIDCache::AssignNewNetGUIDFromPath_Server(const FString & PathName,UObject * ObjOuter,UClass * ObjClass)
```

[Разбор связанной реализации](symbols-0699.md#sym-698370)

<a id="sym-698566"></a>

## FProxyNetGUIDCache::LookupNetGUIDFromBackendCache

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 65 · prototype

```
FNetworkGUID FProxyNetGUIDCache::LookupNetGUIDFromBackendCache(UObject * Object)
```

[Разбор связанной реализации](symbols-0699.md#sym-698371)

<a id="sym-698567"></a>

## FProxyBackendNetGUIDCache::FProxyBackendNetGUIDCache

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 71 · prototype

```
FProxyBackendNetGUIDCache::FProxyBackendNetGUIDCache(UNetDriver * NetDriver)
```

[Разбор связанной реализации](symbols-0699.md#sym-698372)

<a id="sym-698568"></a>

## FProxyBackendNetGUIDCache::IsNetGUIDAuthority

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 73 · prototype

```
bool FProxyBackendNetGUIDCache::IsNetGUIDAuthority() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698373)

<a id="sym-698569"></a>

## FGameServerConnectionState::FGameServerConnectionState

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 99 · function

```
FGameServerConnectionState::FGameServerConnectionState(const FURL & InGameServerURL)
```

AST · строки 99–102

```
100 Инициализирует — : GameServerURL(InGameServerURL)
101 Пустое тело функции.
```

<a id="sym-698570"></a>

## FGameServerConnectionState::FGameServerConnectionState

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 126 · prototype

```
FGameServerConnectionState::FGameServerConnectionState()
```

Явное объявление · строки 126–126

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-698571"></a>

## UGameServerNotify::NotifyAcceptedConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 213 · prototype

```
void UGameServerNotify::NotifyAcceptedConnection(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0699.md#sym-698374)

<a id="sym-698572"></a>

## UGameServerNotify::NotifyAcceptingConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 214 · prototype

```
EAcceptConnection::Type UGameServerNotify::NotifyAcceptingConnection()
```

[Разбор связанной реализации](symbols-0699.md#sym-698375)

<a id="sym-698573"></a>

## UGameServerNotify::NotifyAcceptingChannel

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 215 · prototype

```
bool UGameServerNotify::NotifyAcceptingChannel(class UChannel * Channel)
```

[Разбор связанной реализации](symbols-0699.md#sym-698376)

<a id="sym-698574"></a>

## UGameServerNotify::NotifyControlMessage

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 216 · prototype

```
void UGameServerNotify::NotifyControlMessage(UNetConnection * GameServerConnection,uint8 MessageType,class FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-0699.md#sym-698377)

<a id="sym-698575"></a>

## UGameServerNotify::GetFirstGamePlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 217 · prototype

```
class:ULocalPlayer * UGameServerNotify::GetFirstGamePlayer()
```

[Разбор связанной реализации](symbols-0699.md#sym-698380)

<a id="sym-698576"></a>

## UGameServerNotify::SetProxyNetDriver

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 219 · prototype

```
void UGameServerNotify::SetProxyNetDriver(TObjectPtr<class UProxyNetDriver> InProxyNetDriver)
```

[Разбор связанной реализации](symbols-0699.md#sym-698378)

<a id="sym-698577"></a>

## UGameServerNotify::SetFlags

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 220 · function

```
void UGameServerNotify::SetFlags(UE::Net::EJoinFlags InFlags)
```

Выполняет присваивание Flags из InFlags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 220–220

```
220 Записывает в Flags значение InFlags
```

<a id="sym-698578"></a>

## UGameServerNotify::SetFirstPlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 223 · prototype

```
void UGameServerNotify::SetFirstPlayer(TObjectPtr<class ULocalPlayer> Player)
```

[Разбор связанной реализации](symbols-0699.md#sym-698379)

Комментарий исходника

```
Set the value to be returned by GetFirstGamePlayer().
```

<a id="sym-698579"></a>

## UProxyListenerNotify::SetProxyNetDriver

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 254 · prototype

```
void UProxyListenerNotify::SetProxyNetDriver(TObjectPtr<class UProxyNetDriver> InProxyNetDriver)
```

[Разбор связанной реализации](symbols-0699.md#sym-698381)

<a id="sym-698580"></a>

## UProxyListenerNotify::NotifyAcceptedConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 256 · prototype

```
void UProxyListenerNotify::NotifyAcceptedConnection(UNetConnection * Connection)
```

[Разбор связанной реализации](symbols-0699.md#sym-698382)

<a id="sym-698581"></a>

## UProxyListenerNotify::NotifyAcceptingConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 257 · prototype

```
EAcceptConnection::Type UProxyListenerNotify::NotifyAcceptingConnection()
```

[Разбор связанной реализации](symbols-0699.md#sym-698383)

<a id="sym-698582"></a>

## UProxyListenerNotify::NotifyAcceptingChannel

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 258 · prototype

```
bool UProxyListenerNotify::NotifyAcceptingChannel(class UChannel * Channel)
```

[Разбор связанной реализации](symbols-0699.md#sym-698384)

<a id="sym-698583"></a>

## UProxyListenerNotify::NotifyControlMessage

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 259 · prototype

```
void UProxyListenerNotify::NotifyControlMessage(UNetConnection * ProxyConnection,uint8 MessageType,class FInBunch & Bunch)
```

[Разбор связанной реализации](symbols-0699.md#sym-698385)

<a id="sym-698584"></a>

## UProxyListenerNotify::ConnectToGameServer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 264 · prototype

```
void UProxyListenerNotify::ConnectToGameServer(UNetConnection * ProxyConnection,int32 GameServerConnectionStateIndex,FGameServerConnectionState * GameServerConnectionState,UE::Net::EJoinFlags Flags)
```

[Разбор связанной реализации](symbols-0699.md#sym-698386)

Комментарий исходника

```
Start connecting an incoming proxy connection to a game server.
```

<a id="sym-698585"></a>

## UProxyBackendNetConnection::HandleClientPlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 283 · prototype

```
void UProxyBackendNetConnection::HandleClientPlayer(APlayerController * PC,UNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-0699.md#sym-698387)

<a id="sym-698586"></a>

## UProxyBackendChildNetConnection::HandleClientPlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 296 · prototype

```
void UProxyBackendChildNetConnection::HandleClientPlayer(APlayerController * PC,UNetConnection * NetConnection)
```

[Разбор связанной реализации](symbols-0699.md#sym-698389)

<a id="sym-698587"></a>

## UProxyBackendChildNetConnection::RemoveLocalPlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 300 · prototype

```
void UProxyBackendChildNetConnection::RemoveLocalPlayer(UGameInstance * GameInstance,ULocalPlayer * LocalPlayer)
```

[Разбор связанной реализации](symbols-0699.md#sym-698388)

<a id="sym-698588"></a>

## UProxyBackendNetDriver::SetProxyNetDriver

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 313 · prototype

```
void UProxyBackendNetDriver::SetProxyNetDriver(TObjectPtr<UProxyNetDriver> InParentNetDriver)
```

[Разбор связанной реализации](symbols-0699.md#sym-698390)

<a id="sym-698589"></a>

## UProxyBackendNetDriver::GetProxyNetDriver

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 314 · prototype

```
TObjectPtr<UProxyNetDriver> UProxyBackendNetDriver::GetProxyNetDriver()
```

[Разбор связанной реализации](symbols-0699.md#sym-698391)

<a id="sym-698590"></a>

## UProxyBackendNetDriver::InitBase

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 316 · prototype

```
bool UProxyBackendNetDriver::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

[Разбор связанной реализации](symbols-0699.md#sym-698392)

<a id="sym-698591"></a>

## UProxyBackendNetDriver::Shutdown

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 317 · prototype

```
void UProxyBackendNetDriver::Shutdown()
```

[Разбор связанной реализации](symbols-0699.md#sym-698393)

<a id="sym-698592"></a>

## UProxyBackendNetDriver::ForwardRemoteFunction

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 318 · prototype

```
void UProxyBackendNetDriver::ForwardRemoteFunction(UObject * RootObject,UObject * SubObject,UFunction * Function,void * Parms)
```

[Разбор связанной реализации](symbols-0699.md#sym-698394)

<a id="sym-698593"></a>

## UProxyBackendNetDriver::ShouldSkipRepNotifies

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 319 · prototype

```
bool UProxyBackendNetDriver::ShouldSkipRepNotifies() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698397)

<a id="sym-698594"></a>

## UProxyBackendNetDriver::ShouldClientDestroyActor

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 320 · prototype

```
bool UProxyBackendNetDriver::ShouldClientDestroyActor(AActor * Actor,EChannelCloseReason CloseReason) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698398)

<a id="sym-698595"></a>

## UProxyBackendNetDriver::ShouldUpdateStats

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 322 · prototype

```
bool UProxyBackendNetDriver::ShouldUpdateStats() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698399)

<a id="sym-698596"></a>

## UProxyBackendNetDriver::ShouldRegisterMetricsDatabaseListeners

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 323 · prototype

```
bool UProxyBackendNetDriver::ShouldRegisterMetricsDatabaseListeners() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698400)

<a id="sym-698597"></a>

## UProxyBackendNetDriver::OnIrisRootObjectPostInit

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 327 · prototype

```
void UProxyBackendNetDriver::OnIrisRootObjectPostInit(UE::Net::FNetRefHandle RootHandle,UObject * RootObject,UE::Net::FNetObjectFactoryId FactoryId)
```

[Разбор связанной реализации](symbols-0699.md#sym-698401)

<a id="sym-698598"></a>

## UProxyBackendNetDriver::OnIrisRootObjectDetached

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 328 · prototype

```
void UProxyBackendNetDriver::OnIrisRootObjectDetached(UE::Net::FNetRefHandle RootHandle,UObject * RootObject,UE::Net::EDetachReason Reason)
```

[Разбор связанной реализации](symbols-0699.md#sym-698402)

<a id="sym-698599"></a>

## UProxyBackendNetDriver::OnIrisSubObjectPostInit

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 329 · prototype

```
void UProxyBackendNetDriver::OnIrisSubObjectPostInit(UE::Net::FNetRefHandle SubObjectHandle,UObject * SubObject,UE::Net::FNetRefHandle RootObjectHandle,UObject * RootObject,UE::Net::FNetObjectFactoryId FactoryId)
```

[Разбор связанной реализации](symbols-0699.md#sym-698403)

<a id="sym-698600"></a>

## UProxyBackendNetDriver::OnIrisSubObjectDetached

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 330 · prototype

```
void UProxyBackendNetDriver::OnIrisSubObjectDetached(UE::Net::FNetRefHandle SubObjectHandle,UObject * SubObject,UE::Net::FNetRefHandle RootObjectHandle,UObject * RootObject,UE::Net::EDetachReason Reason)
```

[Разбор связанной реализации](symbols-0699.md#sym-698404)

<a id="sym-698601"></a>

## UProxyNetDriver::RegisterGameServer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 376 · prototype

```
void UProxyNetDriver::RegisterGameServer(const FURL & GameServerURL)
```

[Разбор связанной реализации](symbols-0699.md#sym-698405)

Комментарий исходника

```
Register a game server.
```

<a id="sym-698602"></a>

## UProxyNetDriver::SetCyclePrimaryGameServer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 379 · prototype

```
void UProxyNetDriver::SetCyclePrimaryGameServer(bool bEnable)
```

[Разбор связанной реализации](symbols-0699.md#sym-698406)

Комментарий исходника

```
Cycle through game servers as primary game servers each time a client connects to the proxy.
```

<a id="sym-698603"></a>

## UProxyNetDriver::IsConnectedToAllGameServers

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 382 · prototype

```
bool UProxyNetDriver::IsConnectedToAllGameServers() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698407)

Комментарий исходника

```
Return true if all registered servers are connected.
```

<a id="sym-698604"></a>

## UProxyNetDriver::GetGameServerConnectionCount

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 385 · prototype

```
int32 UProxyNetDriver::GetGameServerConnectionCount() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698408)

Комментарий исходника

```
Enumerate through all outgoing connections to game servers.
```

<a id="sym-698605"></a>

## UProxyNetDriver::GetGameServerConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 386 · prototype

```
FGameServerConnectionState * UProxyNetDriver::GetGameServerConnection(int32 Index)
```

[Разбор связанной реализации](symbols-0699.md#sym-698409)

<a id="sym-698606"></a>

## UProxyNetDriver::GetGameServerChildConnectionCount

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 389 · prototype

```
int32 UProxyNetDriver::GetGameServerChildConnectionCount() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698410)

Комментарий исходника

```
Return the number of child connections to the game servers.
```

<a id="sym-698607"></a>

## UProxyNetDriver::InitBase

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 392 · prototype

```
bool UProxyNetDriver::InitBase(bool bInitAsClient,FNetworkNotify * InNotify,const FURL & URL,bool bReuseAddressAndPort,FString & Error)
```

[Разбор связанной реализации](symbols-0699.md#sym-698412)

Комментарий исходника

```
UNetDriver interface function.
```

<a id="sym-698608"></a>

## UProxyNetDriver::SetupNetworkMetrics

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 393 · prototype

```
void UProxyNetDriver::SetupNetworkMetrics()
```

[Разбор связанной реализации](symbols-0699.md#sym-698413)

<a id="sym-698609"></a>

## UProxyNetDriver::InitConnect

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 394 · prototype

```
bool UProxyNetDriver::InitConnect(class FNetworkNotify * InNotify,const FURL & ConnectURL,FString & Error)
```

[Разбор связанной реализации](symbols-0699.md#sym-698414)

<a id="sym-698610"></a>

## UProxyNetDriver::ForwardRemoteFunction

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 395 · prototype

```
void UProxyNetDriver::ForwardRemoteFunction(UObject * RootObject,UObject * SubObject,UFunction * Function,void * Parms)
```

[Разбор связанной реализации](symbols-0699.md#sym-698415)

<a id="sym-698611"></a>

## UProxyNetDriver::ShouldReplicateFunction

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 396 · prototype

```
bool UProxyNetDriver::ShouldReplicateFunction(AActor * Actor,UFunction * Function) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698418)

<a id="sym-698612"></a>

## UProxyNetDriver::AddNetworkActor

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 397 · prototype

```
void UProxyNetDriver::AddNetworkActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0699.md#sym-698419)

<a id="sym-698613"></a>

## UProxyNetDriver::RemoveNetworkActor

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 398 · prototype

```
void UProxyNetDriver::RemoveNetworkActor(AActor * Actor)
```

[Разбор связанной реализации](symbols-0699.md#sym-698420)

<a id="sym-698614"></a>

## UProxyNetDriver::ShouldCallRemoteFunction

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 399 · prototype

```
bool UProxyNetDriver::ShouldCallRemoteFunction(UObject * Object,UFunction * Function,const FReplicationFlags & RepFlags) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698421)

<a id="sym-698615"></a>

## UProxyNetDriver::ServerReplicateActors

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 400 · prototype

```
int32 UProxyNetDriver::ServerReplicateActors(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0699.md#sym-698422)

<a id="sym-698616"></a>

## UProxyNetDriver::CanDowngradeActorRole

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 401 · prototype

```
bool UProxyNetDriver::CanDowngradeActorRole(UNetConnection * ProxyConnection,AActor * Actor) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698423)

<a id="sym-698617"></a>

## UProxyNetDriver::Shutdown

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 402 · prototype

```
void UProxyNetDriver::Shutdown()
```

[Разбор связанной реализации](symbols-0699.md#sym-698424)

<a id="sym-698618"></a>

## UProxyNetDriver::FinishDestroy

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 403 · prototype

```
void UProxyNetDriver::FinishDestroy()
```

[Разбор связанной реализации](symbols-0699.md#sym-698425)

<a id="sym-698619"></a>

## UProxyNetDriver::TickFlush

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 404 · prototype

```
void UProxyNetDriver::TickFlush(float DeltaSeconds)
```

[Разбор связанной реализации](symbols-0699.md#sym-698428)

<a id="sym-698620"></a>

## UProxyNetDriver::GetNextGameServerClientId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 407 · prototype

```
int32 UProxyNetDriver::GetNextGameServerClientId()
```

[Разбор связанной реализации](symbols-0699.md#sym-698429)

Комментарий исходника

```
Get the next identifier for outgoing connections to game servers.
```

<a id="sym-698621"></a>

## UProxyNetDriver::GetNextClientHandshakeId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 410 · prototype

```
uint32 UProxyNetDriver::GetNextClientHandshakeId()
```

[Разбор связанной реализации](symbols-0699.md#sym-698430)

Комментарий исходника

```
Get the next connection handshake id.
```

<a id="sym-698622"></a>

## UProxyNetDriver::GameServerAssignPlayerController

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 413 · prototype

```
void UProxyNetDriver::GameServerAssignPlayerController(UNetConnection * ChildGameServerConnection,UNetConnection * ParentGameServerConnection,APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0699.md#sym-698432)

Комментарий исходника

```
Called when the player controller associated with a connection is changed (either at the end of initial connection handshake, or if changed after successfully connected).
```

<a id="sym-698623"></a>

## UProxyNetDriver::GetSharedBackendNetGuidCache

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 416 · prototype

```
TSharedPtr<FNetGUIDCache> UProxyNetDriver::GetSharedBackendNetGuidCache()
```

[Разбор связанной реализации](symbols-0699.md#sym-698433)

Комментарий исходника

```
Return a pointer to the shared NetGUID cache used by backend network connections.
```

<a id="sym-698624"></a>

## UProxyNetDriver::BroadcastToAllClientConnectedGameServers

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 419 · prototype

```
void UProxyNetDriver::BroadcastToAllClientConnectedGameServers(const ULocalPlayer * Player,const UFunction * Function,const void * Parms,const UObject * SubObject)
```

[Разбор связанной реализации](symbols-0699.md#sym-698417)

Комментарий исходника

```
Forward an RPC to all primary and non-primary game servers for a proxy client connection using PlayerToProxyConnection.
```

<a id="sym-698625"></a>

## UProxyNetDriver::GetProxyConnectionForPlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 422 · prototype

```
UNetConnection * UProxyNetDriver::GetProxyConnectionForPlayer(const ULocalPlayer * Player) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698416)

Комментарий исходника

```
Return the proxy connection for a local player, or nullptr if not found.
```

<a id="sym-698626"></a>

## UProxyNetDriver::HandleClosedProxyConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 425 · prototype

```
void UProxyNetDriver::HandleClosedProxyConnection(UNetConnection * ProxyConnection)
```

[Разбор связанной реализации](symbols-0699.md#sym-698434)

Комментарий исходника

```
Called when an incoming proxy connection has been closed and closes connections to backend servers.
```

<a id="sym-698627"></a>

## UProxyNetDriver::FlushSplitJoinRequests

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 428 · prototype

```
void UProxyNetDriver::FlushSplitJoinRequests(FGameServerConnectionState * GameServerConnectionState)
```

[Разбор связанной реализации](symbols-0699.md#sym-698452)

Комментарий исходника

```
Send any split join requests that have been queued up to the game server.
```

<a id="sym-698628"></a>

## UProxyNetDriver::FlushPendingBroadcastRPCs

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 431 · prototype

```
void UProxyNetDriver::FlushPendingBroadcastRPCs(FMultiServerProxyInternalConnectionRoute * Route)
```

[Разбор связанной реализации](symbols-0699.md#sym-698453)

Комментарий исходника

```
Flush any broadcast RPCs that were queued while a route was not yet connected.
```

<a id="sym-698629"></a>

## UProxyNetDriver::CloseAndCleanUpConnectionRoute

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 450 · prototype

```
void UProxyNetDriver::CloseAndCleanUpConnectionRoute(const FMultiServerProxyInternalConnectionRoute * Route)
```

[Разбор связанной реализации](symbols-0699.md#sym-698435)

Комментарий исходника

```
Close a route's connection and perform any clean up.
```

<a id="sym-698630"></a>

## UProxyNetDriver::FinalizeGameServerConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 453 · prototype

```
void UProxyNetDriver::FinalizeGameServerConnection(FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0699.md#sym-698436)

Комментарий исходника

```
Called when the connection handshake to a game server is completed (i.e. the first player controller has been replicated on that connection).
```

<a id="sym-698631"></a>

## UProxyNetDriver::ReassignPlayerController

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 456 · prototype

```
void UProxyNetDriver::ReassignPlayerController(const FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0699.md#sym-698437)

Комментарий исходника

```
Called when a player controller is switching on the remote game server (i.e. during migration).
```

<a id="sym-698632"></a>

## UProxyNetDriver::ProcessConnectionState_Connecting

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 458 · prototype

```
void UProxyNetDriver::ProcessConnectionState_Connecting(FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0699.md#sym-698438)

<a id="sym-698633"></a>

## UProxyNetDriver::ProcessConnectionState_ConnectingPrimary

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 459 · prototype

```
void UProxyNetDriver::ProcessConnectionState_ConnectingPrimary(FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0699.md#sym-698439)

<a id="sym-698634"></a>

## UProxyNetDriver::ProcessConnectionState_Connected

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 460 · prototype

```
void UProxyNetDriver::ProcessConnectionState_Connected(const FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0699.md#sym-698440)

<a id="sym-698635"></a>

## UProxyNetDriver::ProcessConnectionState_ConnectedPrimary

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 461 · prototype

```
void UProxyNetDriver::ProcessConnectionState_ConnectedPrimary(const FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0699.md#sym-698441)

<a id="sym-698636"></a>

## UProxyNetDriver::ProcessConnectionState_Reassign

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 462 · prototype

```
void UProxyNetDriver::ProcessConnectionState_Reassign(const FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0699.md#sym-698442)

<a id="sym-698637"></a>

## UProxyNetDriver::ProcessConnectionState_PendingClose

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 463 · prototype

```
void UProxyNetDriver::ProcessConnectionState_PendingClose(FMultiServerProxyInternalConnectionRoute * Route,UNetConnection * GameServerConnection,APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0699.md#sym-698443)

<a id="sym-698638"></a>

## UProxyNetDriver::UpdateProxyNetworkMetrics

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 465 · prototype

```
void UProxyNetDriver::UpdateProxyNetworkMetrics()
```

[Разбор связанной реализации](symbols-0699.md#sym-698444)

<a id="sym-698639"></a>

## UProxyNetDriver::AggregateBackendNetDriverMetrics

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 466 · prototype

```
void UProxyNetDriver::AggregateBackendNetDriverMetrics()
```

[Разбор связанной реализации](symbols-0699.md#sym-698445)

<a id="sym-698640"></a>

## UProxyNetDriver::ResetProxyNetworkMetrics

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 467 · prototype

```
void UProxyNetDriver::ResetProxyNetworkMetrics()
```

[Разбор связанной реализации](symbols-0699.md#sym-698446)

<a id="sym-698641"></a>

## UProxyNetDriver::PreGarbageCollect

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 470 · prototype

```
void UProxyNetDriver::PreGarbageCollect()
```

[Разбор связанной реализации](symbols-0699.md#sym-698426)

Комментарий исходника

```
Clean up any internal data structures that hold weak object references that are now invalid.
```

<a id="sym-698642"></a>

## UProxyNetDriver::PostGarbageCollect

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 471 · prototype

```
void UProxyNetDriver::PostGarbageCollect()
```

[Разбор связанной реализации](symbols-0699.md#sym-698427)

<a id="sym-698643"></a>

## UProxyNetDriver::RedirectRPCToProxyConnection

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 479 · prototype

```
void UProxyNetDriver::RedirectRPCToProxyConnection(AActor * Actor,UFunction * Function,TFunction<void (UNetConnection *)> RPCSendingFunction)
```

[Разбор связанной реализации](symbols-0699.md#sym-698448)

Комментарий исходника

```
Send an RPC correct proxy connection based on the actor's owner and local player.

This function won't perform logic to send the RPC; that logic is expected to be called as part of the function
argument RPCSendingFunction. RPCSendingFunction will be provided the derived proxy connection, if one can be found, as an argument.
```

<a id="sym-698644"></a>

## UProxyNetDriver::SetProxyConnectionAsOwner

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 482 · prototype

```
void UProxyNetDriver::SetProxyConnectionAsOwner(UNetConnection * ProxyConnection,const AActor * Actor)
```

[Разбор связанной реализации](symbols-0699.md#sym-698449)

Комментарий исходника

```
(Iris only) Configure the connection to own this particular actor (required for replication conditionals and internal filtering logic).
```

<a id="sym-698645"></a>

## UProxyNetDriver::ReceivedReassignedGamePlayerController

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 489 · prototype

```
void UProxyNetDriver::ReceivedReassignedGamePlayerController(const FMultiServerProxyInternalConnectionRoute * Route)
```

[Разбор связанной реализации](symbols-0699.md#sym-698450)

Комментарий исходника

```
Receive a new game player controller for an already open route.

This route becomes a route to a primary game server.
```

<a id="sym-698646"></a>

## UProxyNetDriver::ReceivedReassignedNoPawnPlayerController

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 496 · prototype

```
void UProxyNetDriver::ReceivedReassignedNoPawnPlayerController(const FMultiServerProxyInternalConnectionRoute * Route)
```

[Разбор связанной реализации](symbols-0699.md#sym-698447)

Комментарий исходника

```
Receive a new no-pawn player controller for an already open route.

This route stops being a route to a primary game server.
```

<a id="sym-698647"></a>

## UProxyNetDriver::FinalizePlayerControllerReassignment

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 499 · prototype

```
void UProxyNetDriver::FinalizePlayerControllerReassignment(UNetConnection * ProxyConnection,const FPlayerControllerReassignment & Migration)
```

[Разбор связанной реализации](symbols-0699.md#sym-698451)

Комментарий исходника

```
Perform any logic that depends on the order of game and no pawn player controllers being re-assigned.
```

<a id="sym-698648"></a>

## UProxyNetDriver::DisableActorLogicAndGameCode

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 502 · prototype

```
void UProxyNetDriver::DisableActorLogicAndGameCode()
```

[Разбор связанной реализации](symbols-0699.md#sym-698431)

Комментарий исходника

```
Set all of the configuration options that disable executing actor functionality or game specific code.
```

<a id="sym-698649"></a>

## UProxyNetDriver::PrepareStateForRelevancy

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 505 · prototype

```
void UProxyNetDriver::PrepareStateForRelevancy()
```

[Разбор связанной реализации](symbols-0699.md#sym-698456)

Комментарий исходника

```
Prepare state on the proxy to be used for relevancy when replicating to proxy connections.
```

<a id="sym-698650"></a>

## UProxyNetDriver::UpdateLocalViewTarget

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 508 · prototype

```
void UProxyNetDriver::UpdateLocalViewTarget(const APlayerController * PrimaryPlayerController)
```

[Разбор связанной реализации](symbols-0699.md#sym-698457)

Комментарий исходника

```
Update the view target on player controllers used by proxy client connections.
```

<a id="sym-698651"></a>

## UProxyNetDriver::SetRemoteViewTarget

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 511 · prototype

```
void UProxyNetDriver::SetRemoteViewTarget(const class ANoPawnPlayerController * PlayerController,FVector ViewTargetPos)
```

[Разбор связанной реализации](symbols-0699.md#sym-698458)

Комментарий исходника

```
Set the view target on no pawn connections to the game server.
```

<a id="sym-698652"></a>

## UProxyNetDriver::GetProxyConnectionFromPrimaryPlayer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 514 · prototype

```
UNetConnection * UProxyNetDriver::GetProxyConnectionFromPrimaryPlayer(ULocalPlayer * Player)
```

[Разбор связанной реализации](symbols-0699.md#sym-698454)

Комментарий исходника

```
Return a proxy connection from a primary player (a player on a primary game server).
```

<a id="sym-698653"></a>

## UProxyNetDriver::GetRouteWithPlayerController

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 517 · prototype

```
const FMultiServerProxyInternalConnectionRoute * UProxyNetDriver::GetRouteWithPlayerController(const APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0699.md#sym-698455)

Комментарий исходника

```
Returns the internal route that uses a player controller.
```

<a id="sym-698654"></a>

## UProxyNetConnection::CleanUp

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerProxy.h, строка 587 · prototype

```
void UProxyNetConnection::CleanUp()
```

[Разбор связанной реализации](symbols-0699.md#sym-698459)

<a id="sym-698655"></a>

## FMultiServerReplicationModule::FMultiServerReplicationModule

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerReplicationModule.h, строка 12 · function

```
FMultiServerReplicationModule::FMultiServerReplicationModule()
```

AST · строки 12–12

```
12 Пустое тело функции.
```

<a id="sym-698656"></a>

## FMultiServerReplicationModule::~FMultiServerReplicationModule

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerReplicationModule.h, строка 13 · function

```
FMultiServerReplicationModule::~FMultiServerReplicationModule()
```

AST · строки 13–13

```
13 Пустое тело функции.
```

<a id="sym-698657"></a>

## FMultiServerReplicationModule::StartupModule

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerReplicationModule.h, строка 16 · prototype

```
void FMultiServerReplicationModule::StartupModule()
```

[Разбор связанной реализации](symbols-0699.md#sym-698461)

Комментарий исходника

```
IModuleInterface
```

<a id="sym-698658"></a>

## FMultiServerReplicationModule::ShutdownModule

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerReplicationModule.h, строка 17 · function

```
void FMultiServerReplicationModule::ShutdownModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-698659"></a>

## FMultiServerReplicationModule::SupportsDynamicReloading

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerReplicationModule.h, строка 18 · function

```
bool FMultiServerReplicationModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 18–18

```
18 Возвращает false
```

<a id="sym-698660"></a>

## FMultiServerReplicationModule::SupportsAutomaticShutdown

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerReplicationModule.h, строка 19 · function

```
bool FMultiServerReplicationModule::SupportsAutomaticShutdown()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 19–19

```
19 Возвращает false
```

<a id="sym-698661"></a>

## FMultiServerReplicationModule::IsRunningAsProxy

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerReplicationModule.h, строка 26 · prototype

```
bool FMultiServerReplicationModule::IsRunningAsProxy()
```

[Разбор связанной реализации](symbols-0699.md#sym-698465)

Комментарий исходника

```
Return true if the process is running as a proxy.

This function should *NOT* be used in code that is intended to run from within PIE.
```

<a id="sym-698662"></a>

## FMultiServerReplicationModule::SetupProxy

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerReplicationModule.h, строка 43 · prototype

```
void FMultiServerReplicationModule::SetupProxy()
```

[Разбор связанной реализации](symbols-0699.md#sym-698463)

Комментарий исходника

```
Configures a game server to act as a proxy.

A game server is configured as a proxy when the cvar `net.proxy.Enabled` is set to `true` at start up.

These are the methods in which code on a game server can determine if it's running as a proxy:
	* UReplicationSystem::GetProxyType() or UNetDriver::GetProxyType()
	* FMultiServerReplicationModule::IsRunningAsProxy()
	* Read the value of the cvar `net.proxy.Enabled`.

The preferred method is to use `GetProxyType()` which is world-scoped, and only use `IsRunningAsProxy()`
or reading the cvar directly when `GetProxyType()` is unavailable (e.g. before the driver has been initialized).
```

<a id="sym-698663"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerReplicationTypes.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMultiServerReplication,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-698664"></a>

## UMultiServerTransportEndpoint::GetLocalPeerId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 30 · prototype

```
FString UMultiServerTransportEndpoint::GetLocalPeerId() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698504)

<a id="sym-698665"></a>

## UMultiServerTransportEndpoint::GetRemotePeerId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 31 · prototype

```
FString UMultiServerTransportEndpoint::GetRemotePeerId() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698505)

<a id="sym-698666"></a>

## UMultiServerTransportEndpoint::GetWorld

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 33 · prototype

```
UWorld * UMultiServerTransportEndpoint::GetWorld() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698694)

<a id="sym-698667"></a>

## UMultiServerTransportEndpoint::GetFunctionCallspace

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 36 · prototype

```
int32 UMultiServerTransportEndpoint::GetFunctionCallspace(UFunction * Function,FFrame * Stack)
```

[Разбор связанной реализации](symbols-0699.md#sym-698506)

Комментарий исходника

```
UObject overrides to redirect RPCs
```

<a id="sym-698668"></a>

## UMultiServerTransportEndpoint::CallRemoteFunction

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 37 · prototype

```
bool UMultiServerTransportEndpoint::CallRemoteFunction(UFunction * Function,void * Parms,struct FOutParmRec * OutParms,FFrame * Stack)
```

[Разбор связанной реализации](symbols-0699.md#sym-698507)

<a id="sym-698669"></a>

## FMultiServerTransport::FMultiServerTransport

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 45 · prototype

```
FMultiServerTransport::FMultiServerTransport(const FString & SharedSessionKeySecretString,const FString & LocalPeerId,uint16 ListenPort,const FString & LocalServerAddress,const TArray<FString> & AllServerAddresses,TSubclassOf<UMultiServerTransportEndpoint> EndpointClass)
```

[Разбор связанной реализации](symbols-0699.md#sym-698483)

<a id="sym-698670"></a>

## FMultiServerTransport::~FMultiServerTransport

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 53 · prototype

```
FMultiServerTransport::~FMultiServerTransport()
```

[Разбор связанной реализации](symbols-0699.md#sym-698485)

<a id="sym-698671"></a>

## FMultiServerTransport::AddReferencedObjects

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 56 · prototype

```
void FMultiServerTransport::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0699.md#sym-698488)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-698672"></a>

## FMultiServerTransport::GetReferencerName

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 57 · prototype

```
FString FMultiServerTransport::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698489)

<a id="sym-698673"></a>

## FMultiServerTransport::Run

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 60 · prototype

```
uint32 FMultiServerTransport::Run()
```

[Разбор связанной реализации](symbols-0699.md#sym-698498)

Комментарий исходника

```
FRunnable interface
```

<a id="sym-698674"></a>

## FMultiServerTransport::Stop

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 62 · function

```
void FMultiServerTransport::Stop()
```

AST · строки 62–66

```
64 Записывает в bIsRunning значение false
65 Вызывает SignalThreadWake()
```

<a id="sym-698675"></a>

## FMultiServerTransport::GetNumExpectedConnections

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 68 · function

```
int32 FMultiServerTransport::GetNumExpectedConnections() const
```

AST · строки 68–72

```
70 Объявляет — int32 TotalAddresses = AllServerAddresses.Num();
71 Возвращает (TotalAddresses > 0) ? TotalAddresses-1 : 0
```

<a id="sym-698676"></a>

## FMultiServerTransport::SetWorld

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 74 · function

```
void FMultiServerTransport::SetWorld(UWorld * InWorld)
```

Выполняет присваивание World из InWorld. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 74–77

```
76 Записывает в World значение InWorld
```

<a id="sym-698677"></a>

## FMultiServerTransport::GetWorld

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 79 · function

```
UWorld * FMultiServerTransport::GetWorld() const
```

AST · строки 79–82

```
81 Возвращает World
```

<a id="sym-698678"></a>

## FMultiServerTransport::GetLocalPeerId

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 84 · function

```
FString FMultiServerTransport::GetLocalPeerId() const
```

AST · строки 84–87

```
86 Возвращает LocalPeerId
```

<a id="sym-698679"></a>

## FMultiServerTransport::GameThreadTick

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 92 · prototype

```
bool FMultiServerTransport::GameThreadTick()
```

[Разбор связанной реализации](symbols-0699.md#sym-698502)

Комментарий исходника

```
Processes incoming RPCs on all peer endpoints.
Returns true if the transport is still operational.
Returns false if a peer disconnected (transport is now dormant).
```

<a id="sym-698680"></a>

## FMultiServerTransport::GetEndpointForRemotePeer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 94 · prototype

```
UMultiServerTransportEndpoint * FMultiServerTransport::GetEndpointForRemotePeer(FStringView RemotePeerId) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698500)

<a id="sym-698681"></a>

## FMultiServerTransport::GetEndpointForRemotePeer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 97 · prototype

```
T * FMultiServerTransport::GetEndpointForRemotePeer(FStringView RemotePeerId) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698693)

<a id="sym-698682"></a>

## FMultiServerTransport::ForEachEndpoint

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 99 · prototype

```
void FMultiServerTransport::ForEachEndpoint(TFunctionRef<void (UMultiServerTransportEndpoint *)> Operation) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698501)

<a id="sym-698683"></a>

## FMultiServerTransport::FPendingPeer::TickPendingPeer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 128 · prototype

```
EPendingPeerTickResult FMultiServerTransport::FPendingPeer::TickPendingPeer(const uint8 * SharedSessionKeySecret)
```

[Разбор связанной реализации](symbols-0699.md#sym-698493)

<a id="sym-698684"></a>

## FMultiServerTransport::FPendingPeer::HandlePendingPeerRecv

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 129 · prototype

```
void FMultiServerTransport::FPendingPeer::HandlePendingPeerRecv()
```

[Разбор связанной реализации](symbols-0699.md#sym-698494)

<a id="sym-698685"></a>

## FMultiServerTransport::FPeer::StageOutgoingMessages

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 182 · prototype

```
void FMultiServerTransport::FPeer::StageOutgoingMessages()
```

[Разбор связанной реализации](symbols-0699.md#sym-698495)

<a id="sym-698686"></a>

## FMultiServerTransport::FPeer::HandlePeerSend

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 183 · prototype

```
bool FMultiServerTransport::FPeer::HandlePeerSend()
```

[Разбор связанной реализации](symbols-0699.md#sym-698496)

<a id="sym-698687"></a>

## FMultiServerTransport::FPeer::HandlePeerRecv

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 184 · prototype

```
EPeerRecvResult FMultiServerTransport::FPeer::HandlePeerRecv()
```

[Разбор связанной реализации](symbols-0699.md#sym-698497)

<a id="sym-698688"></a>

## FMultiServerTransport::InitiateOutboundConnections

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 187 · prototype

```
void FMultiServerTransport::InitiateOutboundConnections()
```

[Разбор связанной реализации](symbols-0699.md#sym-698492)

<a id="sym-698689"></a>

## FMultiServerTransport::CreatePendingPeerState

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 188 · prototype

```
void FMultiServerTransport::CreatePendingPeerState(FUniqueSocket && PeerSocket)
```

[Разбор связанной реализации](symbols-0699.md#sym-698486)

<a id="sym-698690"></a>

## FMultiServerTransport::CreatePeerState

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 189 · prototype

```
void FMultiServerTransport::CreatePeerState(FUniqueSocket && PeerSocket,const uint8 * AuthMessageBytes,uint32 AuthMessageBytesSize)
```

[Разбор связанной реализации](symbols-0699.md#sym-698487)

<a id="sym-698691"></a>

## FMultiServerTransport::SendToPeer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 190 · prototype

```
void FMultiServerTransport::SendToPeer(int32 PeerIndex,TArray<uint8> && Message)
```

[Разбор связанной реализации](symbols-0699.md#sym-698503)

<a id="sym-698692"></a>

## FMultiServerTransport::SignalThreadWake

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 191 · prototype

```
void FMultiServerTransport::SignalThreadWake()
```

[Разбор связанной реализации](symbols-0699.md#sym-698499)

<a id="sym-698693"></a>

## FMultiServerTransport::GetEndpointForRemotePeer

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 217 · function

```
T * FMultiServerTransport::GetEndpointForRemotePeer(FStringView RemotePeerId) const
```

AST · строки 217–220

```
219 Возвращает Cast<T>(GetEndpointForRemotePeer(RemotePeerId))
```

<a id="sym-698694"></a>

## UMultiServerTransportEndpoint::GetWorld

Plugins/Runtime/MultiServerReplication/Source/MultiServerReplication/Public/MultiServerTransport.h, строка 222 · function

```
UWorld * UMultiServerTransportEndpoint::GetWorld() const
```

Возвращает результат Transport->GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 222–225

```
224 Возвращает Transport->GetWorld()
```

<a id="sym-698695"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogMusicMap,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-698696"></a>

## FrameBasedMusicMap::GetQuantizationName

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 13 · function

```
FText FrameBasedMusicMap::GetQuantizationName(int32 Quantization)
```

AST · строки 13–42

```
15 Выбор ветви — switch (Quantization)
17   Ветка ETripletQuantizationTicks::ThirtysecondNoteTriplet
17     Возвращает LOCTEXT("ThirtySecondNoteTriplet", "1/32 Note Triplet")
18   Ветка ETripletQuantizationTicks::SixteenthNoteTriplet
18     Возвращает LOCTEXT("SixteenthNoteTriplet", "1/16 Note Triplet")
19   Ветка ETripletQuantizationTicks::EighthNoteTriplet
19     Возвращает LOCTEXT("EighthNoteTriplet", "1/8 Note Triplet")
20   Ветка ETripletQuantizationTicks::QuarterNoteTriplet
20     Возвращает LOCTEXT("QuarterNoteTriplet", "1/4 Note Triplet")
21   Ветка ETripletQuantizationTicks::HalfNoteTriplet
21     Возвращает LOCTEXT("HalfNoteTriplet", "1/2 Note Triplet")
22   Ветка ETripletQuantizationTicks::WholeNoteTriplet
22     Возвращает LOCTEXT("WholeNoteTriplet", "Whole Note Triplet")
24   Ветка EWholeQuantizationTicks::ThirtysecondNote
24     Возвращает LOCTEXT("ThirtySecondNote", "1/32 Note")
25   Ветка EWholeQuantizationTicks::SixteenthNote
25     Возвращает LOCTEXT("SixteenthNote", "1/16 Note")
26   Ветка EWholeQuantizationTicks::EighthNote
26     Возвращает LOCTEXT("EighthNote", "1/8 Note")
27   Ветка EWholeQuantizationTicks::QuarterNote
27     Возвращает LOCTEXT("QuarterNote", "1/4 Note")
28   Ветка EWholeQuantizationTicks::HalfNote
28     Возвращает LOCTEXT("HalfNote", "1/2 Note")
29   Ветка EWholeQuantizationTicks::WholeNote
29     Возвращает LOCTEXT("WholeNote", "Whole Note")
30   Ветка EWholeQuantizationTicks::Bar
30     Возвращает LOCTEXT("Bar", "Bar")
31   Ветка EWholeQuantizationTicks::Beat
31     Возвращает LOCTEXT("Beat", "Beat")
34   Ветка EDottedQuantizationTicks::DottedThirtysecondNote
34     Возвращает LOCTEXT("DottedThirtySecondNote", "Dotted 1/32 Note")
35   Ветка EDottedQuantizationTicks::DottedSixteenthNote
35     Возвращает LOCTEXT("DottedSixteenthNote", "Dotted 1/16 Note")
36   Ветка EDottedQuantizationTicks::DottedEighthNote
36     Возвращает LOCTEXT("DottedEighthNote", "Dotted 1/8 Note")
37   Ветка EDottedQuantizationTicks::DottedQuarterNote
37     Возвращает LOCTEXT("DottedQuarterNote", "Dotted 1/4 Note")
38   Ветка EDottedQuantizationTicks::DottedHalfNote
38     Возвращает LOCTEXT("DottedHalfNote", "Dotted Half Note")
39   Ветка EDottedQuantizationTicks::DottedWholeNote
39     Возвращает LOCTEXT("DottedWholeNote", "Dotted Whole Note")
41 Возвращает LOCTEXT("Unknown", "Unrecognized Quantization Factor")
```

<a id="sym-698697"></a>

## FrameBasedMusicMap::QuantiazationIntervalToQuartz

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 44 · function

```
EQuartzCommandQuantization FrameBasedMusicMap::QuantiazationIntervalToQuartz(int32 Quantization)
```

AST · строки 44–73

```
46 Выбор ветви — switch (Quantization)
48   Ветка ETripletQuantizationTicks::ThirtysecondNoteTriplet
48     Возвращает EQuartzCommandQuantization::None
49   Ветка ETripletQuantizationTicks::SixteenthNoteTriplet
49     Возвращает EQuartzCommandQuantization::SixteenthNoteTriplet
50   Ветка ETripletQuantizationTicks::EighthNoteTriplet
50     Возвращает EQuartzCommandQuantization::EighthNoteTriplet
51   Ветка ETripletQuantizationTicks::QuarterNoteTriplet
51     Возвращает EQuartzCommandQuantization::QuarterNoteTriplet
52   Ветка ETripletQuantizationTicks::HalfNoteTriplet
52     Возвращает EQuartzCommandQuantization::HalfNoteTriplet
53   Ветка ETripletQuantizationTicks::WholeNoteTriplet
53     Возвращает EQuartzCommandQuantization::None
55   Ветка EWholeQuantizationTicks::ThirtysecondNote
55     Возвращает EQuartzCommandQuantization::ThirtySecondNote
56   Ветка EWholeQuantizationTicks::SixteenthNote
56     Возвращает EQuartzCommandQuantization::SixteenthNote
57   Ветка EWholeQuantizationTicks::EighthNote
57     Возвращает EQuartzCommandQuantization::EighthNote
58   Ветка EWholeQuantizationTicks::QuarterNote
58     Возвращает EQuartzCommandQuantization::QuarterNote
59   Ветка EWholeQuantizationTicks::HalfNote
59     Возвращает EQuartzCommandQuantization::HalfNote
60   Ветка EWholeQuantizationTicks::WholeNote
60     Возвращает EQuartzCommandQuantization::WholeNote
61   Ветка EWholeQuantizationTicks::Bar
61     Возвращает EQuartzCommandQuantization::Bar
62   Ветка EWholeQuantizationTicks::Beat
62     Возвращает EQuartzCommandQuantization::Beat
65   Ветка EDottedQuantizationTicks::DottedThirtysecondNote
65     Возвращает EQuartzCommandQuantization::None
66   Ветка EDottedQuantizationTicks::DottedSixteenthNote
66     Возвращает EQuartzCommandQuantization::DottedSixteenthNote
67   Ветка EDottedQuantizationTicks::DottedEighthNote
67     Возвращает EQuartzCommandQuantization::DottedEighthNote
68   Ветка EDottedQuantizationTicks::DottedQuarterNote
68     Возвращает EQuartzCommandQuantization::DottedQuarterNote
69   Ветка EDottedQuantizationTicks::DottedHalfNote
69     Возвращает EQuartzCommandQuantization::DottedHalfNote
70   Ветка EDottedQuantizationTicks::DottedWholeNote
70     Возвращает EQuartzCommandQuantization::DottedWholeNote
72 Возвращает EQuartzCommandQuantization::None
```

<a id="sym-698698"></a>

## UFrameBasedMusicMap::SetFrameResolution

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 99 · function

```
void UFrameBasedMusicMap::SetFrameResolution(const FFrameRate & NewFrameResolution)
```

AST · строки 99–118

```
101 Вызывает check(NewFrameResolution.IsValid())
103 Если (NewFrameResolution == FrameResolution)
105   Завершает вызов без значения
108 Если (FrameResolution.IsValid() && !IsEmpty() && !IsSimple())
111   Перебор — for (FFrameBasedTimeSignaturePoint& Bar : BarMap)
113     Записывает в Bar.OnFrame значение FFrameRate::TransformTime(FFrameTime::FromDecimal(Bar.OnFrame), FrameResolution, NewFrameResolution).AsDecimal()
117 Записывает в FrameResolution значение NewFrameResolution
```

<a id="sym-698699"></a>

## UFrameBasedMusicMap::Init

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 120 · function

```
void UFrameBasedMusicMap::Init(float InBpm,const FFrameBasedTimeSignature & InTimeSignature)
```

AST · строки 120–126

```
122 Вызывает check(FrameResolution.IsValid())
123 Вызывает Clear()
124 Вызывает TempoMap.Add(FFrameBasedTempoPoint(InBpm, 0, 0.0f))
125 Вызывает BarMap.Add(FFrameBasedTimeSignaturePoint(InTimeSignature, 0, 0, 0.0f))
```

<a id="sym-698700"></a>

## UFrameBasedMusicMap::SetInitialTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 128 · function

```
void UFrameBasedMusicMap::SetInitialTempo(float Bpm)
```

AST · строки 128–132

```
130 Вызывает check(!TempoMap.IsEmpty())
131 Вызывает TempoMap[0].SetBpm(Bpm)
```

<a id="sym-698701"></a>

## UFrameBasedMusicMap::GetInitialTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 134 · function

```
float UFrameBasedMusicMap::GetInitialTempo() const
```

AST · строки 134–137

```
136 Возвращает TempoMap.IsEmpty() ? 0.0f : TempoMap[0].Bpm()
```

<a id="sym-698702"></a>

## UFrameBasedMusicMap::SetInitialTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 139 · function

```
void UFrameBasedMusicMap::SetInitialTimeSignature(const FFrameBasedTimeSignature & TimeSignature)
```

AST · строки 139–143

```
141 Вызывает check(!BarMap.IsEmpty())
142 Записывает в BarMap[0].TimeSignature значение TimeSignature
```

<a id="sym-698703"></a>

## UFrameBasedMusicMap::GetInitialTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 145 · function

```
FFrameBasedTimeSignature UFrameBasedMusicMap::GetInitialTimeSignature() const
```

AST · строки 145–148

```
147 Возвращает BarMap.IsEmpty() ? FFrameBasedTimeSignature() : BarMap[0].TimeSignature
```

<a id="sym-698704"></a>

## UFrameBasedMusicMap::GetFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 150 · function

```
double UFrameBasedMusicMap::GetFrame(const FMusicalTime & MusicalTime) const
```

AST · строки 150–153

```
152 Возвращает FrameResolution.AsFrameTime(GetSeconds(MusicalTime)).AsDecimal()
```

<a id="sym-698705"></a>

## UFrameBasedMusicMap::GetFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 155 · function

```
double UFrameBasedMusicMap::GetFrame(int32 AtBar) const
```

AST · строки 155–158

```
157 Возвращает FrameResolution.AsFrameTime(GetSeconds(AtBar)).AsDecimal()
```

<a id="sym-698706"></a>

## UFrameBasedMusicMap::GetFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 160 · function

```
FFrameTime UFrameBasedMusicMap::GetFrameTime(const FMusicalTime & MusicalTime) const
```

AST · строки 160–163

```
162 Возвращает FrameResolution.AsFrameTime(GetSeconds(MusicalTime))
```

<a id="sym-698707"></a>

## UFrameBasedMusicMap::GetFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 165 · function

```
FFrameTime UFrameBasedMusicMap::GetFrameTime(int32 AtBar,float AtBeat) const
```

AST · строки 165–168

```
167 Возвращает FrameResolution.AsFrameTime(GetSeconds(AtBar, AtBeat))
```

<a id="sym-698708"></a>

## UFrameBasedMusicMap::GetFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 170 · function

```
FFrameTime UFrameBasedMusicMap::GetFrameTime(double FractionalBar) const
```

AST · строки 170–180

```
172 Если (IsEmpty())
174   Возвращает FFrameTime()
177 Объявляет — int32 Bar = FMath::FloorToInt32(FractionalBar);
178 Объявляет — float Beat =static_cast<float>(static_cast<double>(GetBeatsInBar(Bar)) * FMath::Fractional(FractionalBar));
179 Возвращает GetFrameTime(Bar, Beat)
```

<a id="sym-698709"></a>

## UFrameBasedMusicMap::GetFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 182 · function

```
FFrameTime UFrameBasedMusicMap::GetFrameTime(int32 AtTick) const
```

AST · строки 182–191

```
184 Если (IsEmpty())
186   Возвращает FFrameTime()
189 Объявляет — FMusicalTime MusicalTime = GetMusicalTime(AtTick);
190 Возвращает GetFrameTime(MusicalTime)
```

<a id="sym-698710"></a>

## UFrameBasedMusicMap::GetSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 193 · function

```
double UFrameBasedMusicMap::GetSeconds(const FMusicalTime & MusicalTime) const
```

AST · строки 193–209

```
195 Если (IsEmpty())
197   Возвращает 0.0
200 Вызывает check(MusicalTime.IsValid())
202 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignatureAtFrame = GetTimeSignaturePointForBar(MusicalTime.Bar);
204 Объявляет — int32 Tick = TimeSignatureAtFrame->MusicalTimeToTick(MusicalTime);
206 Объявляет — const FFrameBasedTempoPoint* TempoAtFrame = GetTempoPointForTick(Tick);
208 Возвращает TempoAtFrame->TickToSeconds(Tick)
```

<a id="sym-698711"></a>

## UFrameBasedMusicMap::GetSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 211 · function

```
double UFrameBasedMusicMap::GetSeconds(int32 AtBar,float AtBeat) const
```

AST · строки 211–225

```
213 Если (IsEmpty())
215   Возвращает 0.0
218 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignatureAtFrame = GetTimeSignaturePointForBar(AtBar);
220 Объявляет — int32 Tick = TimeSignatureAtFrame->BarBeatToTick(AtBar, AtBeat);
222 Объявляет — const FFrameBasedTempoPoint* TempoAtFrame = GetTempoPointForTick(Tick);
224 Возвращает TempoAtFrame->TickToSeconds(Tick)
```

<a id="sym-698712"></a>

## UFrameBasedMusicMap::MakeBarBeatStringForFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 227 · function

```
FString UFrameBasedMusicMap::MakeBarBeatStringForFrame(double DecimalFrame,FrameBasedMusicMap::EBarBeatFormat BarBeatFormat) const
```

AST · строки 227–238

```
229 Если (IsEmpty())
231   Возвращает FString(TEXT("0.0.00"))
234 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignatureAtFrame = GetTimeSignaturePointForFrame(DecimalFrame);
235 Объявляет — const FFrameBasedTempoPoint* TempoAtFrame = GetTempoPointForFrame(DecimalFrame);
237 Возвращает MakeBarBeatString(DecimalFrame, TimeSignatureAtFrame, TempoAtFrame, BarBeatFormat)
```

<a id="sym-698713"></a>

## UFrameBasedMusicMap::MakeBarBeatStringForFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 240 · function

```
FString UFrameBasedMusicMap::MakeBarBeatStringForFrameTime(const FFrameTime & Frame,FrameBasedMusicMap::EBarBeatFormat BarBeatFormat) const
```

AST · строки 240–243

```
242 Возвращает MakeBarBeatStringForFrame(Frame.AsDecimal(), BarBeatFormat)
```

<a id="sym-698714"></a>

## UFrameBasedMusicMap::MakeBarBeatStringForMusicalTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 245 · function

```
FString UFrameBasedMusicMap::MakeBarBeatStringForMusicalTime(const FMusicalTime & MusicalTime,FrameBasedMusicMap::EBarBeatFormat BarBeatFormat) const
```

AST · строки 245–249

```
247 Объявляет — FFrameTime FrameTime = GetFrameTime(MusicalTime);
248 Возвращает MakeBarBeatStringForFrameTime(FrameTime, BarBeatFormat)
```

<a id="sym-698715"></a>

## UFrameBasedMusicMap::MakeBarBeatStringForSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 251 · function

```
FString UFrameBasedMusicMap::MakeBarBeatStringForSeconds(double Seconds,FrameBasedMusicMap::EBarBeatFormat BarBeatFormat) const
```

AST · строки 251–254

```
253 Возвращает MakeBarBeatStringForFrameTime(FrameResolution.AsFrameTime(Seconds), BarBeatFormat)
```

<a id="sym-698716"></a>

## UFrameBasedMusicMap::GetTempoForFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 256 · function

```
float UFrameBasedMusicMap::GetTempoForFrame(double DecimalFrame) const
```

AST · строки 256–259

```
258 Возвращает GetTempoForFrameTime(FFrameTime::FromDecimal(DecimalFrame))
```

<a id="sym-698717"></a>

## UFrameBasedMusicMap::GetTempoForFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 261 · function

```
float UFrameBasedMusicMap::GetTempoForFrameTime(const FFrameTime & FrameTime) const
```

AST · строки 261–264

```
263 Возвращает GetTempoForSeconds(FrameResolution.AsSeconds(FrameTime))
```

<a id="sym-698718"></a>

## UFrameBasedMusicMap::GetTempoForSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 266 · function

```
float UFrameBasedMusicMap::GetTempoForSeconds(double Seconds) const
```

AST · строки 266–281

```
268 Если (TempoMap.IsEmpty())
270   Возвращает 0.0f
273 Если (Seconds <= 0.0)
275   Возвращает TempoMap[0].Bpm()
278 Объявляет — const FFrameBasedTempoPoint* TempoPoint = GetTempoPointForSeconds(Seconds);
280 Возвращает TempoPoint->Bpm()
```

<a id="sym-698719"></a>

## UFrameBasedMusicMap::GetTimeSignatureForFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 283 · function

```
FFrameBasedTimeSignature UFrameBasedMusicMap::GetTimeSignatureForFrame(double DecimalFrame) const
```

AST · строки 283–287

```
285 Объявляет — const FFrameBasedTimeSignaturePoint* Point = GetTimeSignaturePointForFrame(DecimalFrame);
286 Возвращает Point ? Point->TimeSignature : FFrameBasedTimeSignature()
```

<a id="sym-698720"></a>

## UFrameBasedMusicMap::GetTimeSignatureForFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 289 · function

```
FFrameBasedTimeSignature UFrameBasedMusicMap::GetTimeSignatureForFrameTime(const FFrameTime & FrameTime) const
```

AST · строки 289–293

```
291 Объявляет — const FFrameBasedTimeSignaturePoint* Point = GetTimeSignaturePointForFrameTime(FrameTime);
292 Возвращает Point ? Point->TimeSignature : FFrameBasedTimeSignature()
```

<a id="sym-698721"></a>

## UFrameBasedMusicMap::GetTimeSignatureForSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 295 · function

```
FFrameBasedTimeSignature UFrameBasedMusicMap::GetTimeSignatureForSeconds(double Seconds) const
```

AST · строки 295–299

```
297 Объявляет — const FFrameBasedTimeSignaturePoint* Point = GetTimeSignaturePointForSeconds(Seconds);
298 Возвращает Point ? Point->TimeSignature : FFrameBasedTimeSignature()
```

<a id="sym-698722"></a>

## UFrameBasedMusicMap::GetBeatsInBar

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 301 · function

```
int32 UFrameBasedMusicMap::GetBeatsInBar(int32 Bar) const
```

AST · строки 301–311

```
303 Если (BarMap.IsEmpty())
305   Возвращает 4
308 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignaturePoint = GetTimeSignaturePointForBar(Bar);
309 Вызывает check(TimeSignaturePoint)
310 Возвращает TimeSignaturePoint->TimeSignature.Numerator
```

<a id="sym-698723"></a>

## UFrameBasedMusicMap::GetTicksInBar

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 313 · function

```
int32 UFrameBasedMusicMap::GetTicksInBar(int32 Bar) const
```

AST · строки 313–323

```
315 Если (BarMap.IsEmpty())
317   Возвращает 4 * MusicalTime::TicksPerQuarterNote
320 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignaturePoint = GetTimeSignaturePointForBar(Bar);
321 Вызывает check(TimeSignaturePoint)
322 Возвращает TimeSignaturePoint->TicksPerBar()
```

<a id="sym-698724"></a>

## UFrameBasedMusicMap::GetTimeSignaturePointForTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 325 · function

```
const FFrameBasedTimeSignaturePoint * UFrameBasedMusicMap::GetTimeSignaturePointForTick(int32 Tick) const
```

AST · строки 325–339

```
327 Если (BarMap.IsEmpty())
329   Возвращает nullptr
332 Если (Tick <= 0)
334   Возвращает &BarMap[0]
337 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignatureAtTick = Algo::FindLastByPredicate(BarMap, [=](FFrameBasedTimeSignaturePoint const& Point) { return Tick >= Point.OnTick; });
338 Возвращает TimeSignatureAtTick ? TimeSignatureAtTick : &BarMap[0]
```

<a id="sym-698725"></a>

## UFrameBasedMusicMap::GetTimeSignaturePointForTick::__anon4f0054170102

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 337 · function

```
UFrameBasedMusicMap::GetTimeSignaturePointForTick::__anon4f0054170102(FFrameBasedTimeSignaturePoint const& Point)
```

Лямбда AST · строки 337–337

```
337 Захват лямбды — [=]
337 Возвращает Tick >= Point.OnTick
```

<a id="sym-698726"></a>

## UFrameBasedMusicMap::GetTimeSignaturePointForBar

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 341 · function

```
const FFrameBasedTimeSignaturePoint * UFrameBasedMusicMap::GetTimeSignaturePointForBar(int32 Bar) const
```

AST · строки 341–355

```
343 Если (BarMap.IsEmpty())
345   Возвращает nullptr
348 Если (Bar <= 0)
350   Возвращает &BarMap[0]
353 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignatureAtBar = Algo::FindLastByPredicate(BarMap, [=](FFrameBasedTimeSignaturePoint const& Point) { return Bar >= Point.OnBar; });
354 Возвращает TimeSignatureAtBar ? TimeSignatureAtBar : &BarMap[0]
```

<a id="sym-698727"></a>

## UFrameBasedMusicMap::GetTimeSignaturePointForBar::__anon4f0054170202

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 353 · function

```
UFrameBasedMusicMap::GetTimeSignaturePointForBar::__anon4f0054170202(FFrameBasedTimeSignaturePoint const& Point)
```

Лямбда AST · строки 353–353

```
353 Захват лямбды — [=]
353 Возвращает Bar >= Point.OnBar
```

<a id="sym-698728"></a>

## UFrameBasedMusicMap::GetTimeSignaturePointForFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 357 · function

```
const FFrameBasedTimeSignaturePoint * UFrameBasedMusicMap::GetTimeSignaturePointForFrame(double DecimalFrame) const
```

AST · строки 357–371

```
359 Если (BarMap.IsEmpty())
361   Возвращает nullptr
364 Если (DecimalFrame <= 0.0)
366   Возвращает &BarMap[0]
369 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignatureAtBar = Algo::FindLastByPredicate(BarMap, [=](FFrameBasedTimeSignaturePoint const& Point) { return DecimalFrame >= Point.OnFrame; });
370 Возвращает TimeSignatureAtBar ? TimeSignatureAtBar : &BarMap[0]
```

<a id="sym-698729"></a>

## UFrameBasedMusicMap::GetTimeSignaturePointForFrame::__anon4f0054170302

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 369 · function

```
UFrameBasedMusicMap::GetTimeSignaturePointForFrame::__anon4f0054170302(FFrameBasedTimeSignaturePoint const& Point)
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — [=]
369 Возвращает DecimalFrame >= Point.OnFrame
```

<a id="sym-698730"></a>

## UFrameBasedMusicMap::GetTimeSignaturePointForFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 373 · function

```
const FFrameBasedTimeSignaturePoint * UFrameBasedMusicMap::GetTimeSignaturePointForFrameTime(const FFrameTime & Frame) const
```

AST · строки 373–376

```
375 Возвращает GetTimeSignaturePointForFrame(Frame.AsDecimal())
```

<a id="sym-698731"></a>

## UFrameBasedMusicMap::GetTimeSignaturePointForSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 378 · function

```
const FFrameBasedTimeSignaturePoint * UFrameBasedMusicMap::GetTimeSignaturePointForSeconds(double Seconds) const
```

AST · строки 378–393

```
380 Если (BarMap.IsEmpty() || TempoMap.IsEmpty())
382   Возвращает nullptr
385 Если (Seconds <= 0.0)
387   Возвращает &BarMap[0]
390 Объявляет — const FFrameBasedTempoPoint* TempoAtTime = GetTempoPointForSeconds(Seconds);
391 Объявляет — double Tick = TempoAtTime->SecondsToTick(Seconds);
392 Возвращает GetTimeSignaturePointForTick(Tick)
```

<a id="sym-698732"></a>

## UFrameBasedMusicMap::GetTempoPointForTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 395 · function

```
const FFrameBasedTempoPoint * UFrameBasedMusicMap::GetTempoPointForTick(int32 Tick) const
```

AST · строки 395–409

```
397 Если (TempoMap.IsEmpty())
399   Возвращает nullptr
402 Если (Tick <= 0)
404   Возвращает &TempoMap[0]
407 Объявляет — const FFrameBasedTempoPoint* TempoAtTick = Algo::FindLastByPredicate(TempoMap, [=](FFrameBasedTempoPoint const& Point) { return Tick >= Point.OnTick; });
408 Возвращает TempoAtTick ? TempoAtTick : &TempoMap[0]
```

<a id="sym-698733"></a>

## UFrameBasedMusicMap::GetTempoPointForTick::__anon4f0054170402

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 407 · function

```
UFrameBasedMusicMap::GetTempoPointForTick::__anon4f0054170402(FFrameBasedTempoPoint const& Point)
```

Лямбда AST · строки 407–407

```
407 Захват лямбды — [=]
407 Возвращает Tick >= Point.OnTick
```

<a id="sym-698734"></a>

## UFrameBasedMusicMap::GetTempoPointForFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 411 · function

```
const FFrameBasedTempoPoint * UFrameBasedMusicMap::GetTempoPointForFrame(double DecimalFrame) const
```

AST · строки 411–414

```
413 Возвращает GetTempoPointForFrameTime(FFrameTime::FromDecimal(DecimalFrame))
```

<a id="sym-698735"></a>

## UFrameBasedMusicMap::GetTempoPointForFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 416 · function

```
const FFrameBasedTempoPoint * UFrameBasedMusicMap::GetTempoPointForFrameTime(const FFrameTime & Frame) const
```

AST · строки 416–419

```
418 Возвращает GetTempoPointForSeconds(FrameResolution.AsSeconds(Frame))
```

<a id="sym-698736"></a>

## UFrameBasedMusicMap::GetTempoPointForSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 421 · function

```
const FFrameBasedTempoPoint * UFrameBasedMusicMap::GetTempoPointForSeconds(double Seconds) const
```

AST · строки 421–436

```
423 Если (TempoMap.IsEmpty())
425   Возвращает nullptr
428 Если (Seconds <= 0.0)
430   Возвращает &TempoMap[0]
433 Объявляет — float Ms = static_cast<float>(Seconds * 1000.0);
434 Объявляет — const FFrameBasedTempoPoint* TempoAtTime = Algo::FindLastByPredicate(TempoMap, [=](FFrameBasedTempoPoint const& Point) { return Ms >= Point.OnMs; });
435 Возвращает TempoAtTime ? TempoAtTime : &TempoMap[0]
```

<a id="sym-698737"></a>

## UFrameBasedMusicMap::GetTempoPointForSeconds::__anon4f0054170502

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 434 · function

```
UFrameBasedMusicMap::GetTempoPointForSeconds::__anon4f0054170502(FFrameBasedTempoPoint const& Point)
```

Лямбда AST · строки 434–434

```
434 Захват лямбды — [=]
434 Возвращает Ms >= Point.OnMs
```

<a id="sym-698738"></a>

## UFrameBasedMusicMap::RemapFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 438 · function

```
FFrameTime UFrameBasedMusicMap::RemapFrameTime(FFrameTime SourceFrameTime,const UFrameBasedMusicMap * OldMap) const
```

AST · строки 438–472

```
440 Если (IsEmpty())
442   Вызывает UE_LOGF(LogMusicMap, Warning, "Unable to remap times, MusicMap is empty")
443   Возвращает SourceFrameTime
446 Если (OldMap == nullptr)
448   Вызывает UE_LOGF(LogMusicMap, Warning, "Unable to remap times, Old MusicMap is null")
449   Возвращает SourceFrameTime
452 Если (OldMap->IsEmpty())
454   Вызывает UE_LOGF(LogMusicMap, Warning, "Unable to remap times, Old MusicMap is empty")
455   Возвращает SourceFrameTime
458 Объявляет — float Seconds = OldMap->FrameResolution.AsSeconds(SourceFrameTime);
459 Объявляет — const FFrameBasedTempoPoint* TempoPoint = OldMap->GetTempoPointForSeconds(Seconds);
460 Объявляет — int32 Tick = TempoPoint->SecondsToTick(Seconds);
462 Объявляет — FMusicalTime MusicalTime = OldMap->GetMusicalTime(Tick);
463 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignaturePoint = GetTimeSignaturePointForBar(MusicalTime.Bar);
464 Если (TimeSignaturePoint->TicksPerBar() != MusicalTime.TicksPerBar)
467   Записывает в MusicalTime.TickInBar значение static_cast<int32>( static_cast<float>(MusicalTime.TickInBar * TimeSignaturePoint->TicksPerBar()) / static_cast<float>(MusicalTime.TicksPerBar))
469 Записывает в MusicalTime.TicksPerBar значение TimeSignaturePoint->TicksPerBar()
470 Записывает в MusicalTime.TicksPerBeat значение TimeSignaturePoint->TicksPerBeat()
471 Возвращает GetFrameTime(MusicalTime)
```

<a id="sym-698739"></a>

## UFrameBasedMusicMap::BarsToMusicalTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 474 · function

```
FMusicalTime UFrameBasedMusicMap::BarsToMusicalTime(double BarsFromStart) const
```

AST · строки 474–485

```
476 Объявляет — FMusicalTime Result;
477 Записывает в Result.Bar значение FMath::FloorToInt32(BarsFromStart)
478 Объявляет — double FractionalBar = BarsFromStart - static_cast<double>(Result.Bar);
480 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignaturePoint = GetTimeSignaturePointForBar(Result.Bar);
481 Записывает в Result.TicksPerBar значение TimeSignaturePoint->TicksPerBar()
482 Записывает в Result.TicksPerBeat значение TimeSignaturePoint->TicksPerBeat()
483 Записывает в Result.TickInBar значение FMath::Clamp(FMath::RoundToInt32( static_cast<double>(Result.TicksPerBar) * FractionalBar), 0, Result.TicksPerBar - 1)
484 Возвращает Result
```

<a id="sym-698740"></a>

## UFrameBasedMusicMap::Quantize

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 487 · function

```
FMusicalTime UFrameBasedMusicMap::Quantize(const FMusicalTime & MusicalTime,int32 QuantizationInterval,EQuantizeDirection Direction) const
```

AST · строки 487–494

```
489 Объявляет — int32 QuantizedTick = QuantizeToTick(MusicalTime, QuantizationInterval, Direction);
491 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignaturePoint = GetTimeSignaturePointForTick(QuantizedTick);
493 Возвращает TimeSignaturePoint->TickToMusicalTime(QuantizedTick)
```

<a id="sym-698741"></a>

## UFrameBasedMusicMap::QuantizeToTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 496 · function

```
int32 UFrameBasedMusicMap::QuantizeToTick(const FMusicalTime & MusicalTime,int32 QuantizationInterval,EQuantizeDirection Direction) const
```

AST · строки 496–535

```
498 Объявляет — int32 TicksInQuantizationInterval = QuantizationInterval;
499 Выбор ветви — switch (QuantizationInterval)
501   Ветка FrameBasedMusicMap::EWholeQuantizationTicks::Bar
502     Записывает в TicksInQuantizationInterval значение MusicalTime.TicksPerBar
503     Выходит из ближайшего цикла или switch — break;
504   Ветка FrameBasedMusicMap::EWholeQuantizationTicks::Beat
505     Записывает в TicksInQuantizationInterval значение MusicalTime.TicksPerBeat
506     Выходит из ближайшего цикла или switch — break;
509 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignaturePoint = GetTimeSignaturePointForBar(MusicalTime.Bar);
511 Объявляет — int32 TotalTicks = TimeSignaturePoint->MusicalTimeToTick(MusicalTime);
513 Объявляет — int32 TicksInTimeSignature = TotalTicks - TimeSignaturePoint->OnTick;
515 Объявляет — int32 Intervals = 0;
516 Выбор ветви — switch (Direction)
518   Ветка default
519   Ветка EQuantizeDirection::Nearest
520     Записывает в Intervals значение FMath::RoundToInt32(static_cast<float>(TicksInTimeSignature) / static_cast<float>(TicksInQuantizationInterval))
521     Выходит из ближайшего цикла или switch — break;
522   Ветка EQuantizeDirection::Ceiling
523     Записывает в Intervals значение FMath::CeilToInt32(static_cast<float>(TicksInTimeSignature) / static_cast<float>(TicksInQuantizationInterval))
524     Выходит из ближайшего цикла или switch — break;
525   Ветка EQuantizeDirection::Floor
526     Записывает в Intervals значение FMath::FloorToInt32(static_cast<float>(TicksInTimeSignature) / static_cast<float>(TicksInQuantizationInterval))
527     Выходит из ближайшего цикла или switch — break;
530 Объявляет — int32 QuantizedTicksInTimeSignature = Intervals * TicksInQuantizationInterval;
532 Объявляет — int32 FinalTick = TimeSignaturePoint->OnTick + QuantizedTicksInTimeSignature;
534 Возвращает FinalTick
```

<a id="sym-698742"></a>

## UFrameBasedMusicMap::Add

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 537 · function

```
FMusicalTime UFrameBasedMusicMap::Add(const FMusicalTime & MusicalTime,int32 QuantizationInterval) const
```

AST · строки 537–555

```
539 Объявляет — const FFrameBasedTimeSignaturePoint* OriginalTimeSignature = GetTimeSignaturePointForBar(MusicalTime.Bar);
540 Объявляет — int32 AbsoluteTick = OriginalTimeSignature->MusicalTimeToTick(MusicalTime);
541 Если (FMath::Abs(QuantizationInterval) == FrameBasedMusicMap::EWholeQuantizationTicks::Bar)
543   Обновляет AbsoluteTick операцией += с (QuantizationInterval < 0) ? MusicalTime.TicksPerBar : -MusicalTime.TicksPerBar
545 Иначе
545   Если (FMath::Abs(QuantizationInterval) == FrameBasedMusicMap::EWholeQuantizationTicks::Beat)
547     Обновляет AbsoluteTick операцией += с (QuantizationInterval < 0) ? MusicalTime.TicksPerBeat : -MusicalTime.TicksPerBeat
549   Иначе
551     Обновляет AbsoluteTick операцией += с QuantizationInterval
553 Объявляет — const FFrameBasedTimeSignaturePoint* NewTimeSignature = GetTimeSignaturePointForTick(AbsoluteTick);
554 Возвращает NewTimeSignature->TickToMusicalTime(AbsoluteTick)
```

<a id="sym-698743"></a>

## UFrameBasedMusicMap::AddTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 557 · function

```
void UFrameBasedMusicMap::AddTimeSignature(int32 AtTick,int32 AtBar,int16 Numerator,int16 Denominator)
```

AST · строки 557–566

```
559 Если (ensure(!BarMap.IsEmpty() || AtTick == 0))
561   Если (ensure(AtTick == 0 || BarMap.Last().OnTick < AtTick))
563     Вызывает BarMap.Add(FFrameBasedTimeSignaturePoint({Numerator, Denominator}, AtBar, AtTick, GetFrame(AtBar)))
```

<a id="sym-698744"></a>

## UFrameBasedMusicMap::AddTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 568 · function

```
void UFrameBasedMusicMap::AddTempo(int32 AtTick,float AtMs,float Bpm)
```

AST · строки 568–575

```
570 Если (ensure(TempoMap.IsEmpty() || AtTick >= TempoMap.Last().OnTick))
572   Объявляет — float ExpectedMs = TempoMap.IsEmpty() ? 0.0f : static_cast<float>(TempoMap.Last().TickToSeconds(static_cast<double>(AtTick)) * 1000.0);
573   Вызывает TempoMap.Add(FFrameBasedTempoPoint(Bpm, AtTick, ExpectedMs))
```

<a id="sym-698745"></a>

## UFrameBasedMusicMap::InsertTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 577 · function

```
void UFrameBasedMusicMap::InsertTimeSignature(int32 AtBar,int16 Numerator,int16 Denominator)
```

AST · строки 577–628

```
579 Объявляет — FFrameBasedTimeSignature InTimeSig(Numerator, Denominator);
580 Если (!ensure(!BarMap.IsEmpty()))
582   Завершает вызов без значения
585 Объявляет — int32 Index = BarMap.FindLastByPredicate([AtBar](FFrameBasedTimeSignaturePoint const& Point) { return AtBar >= Point.OnBar; });
586 Вызывает check(Index != INDEX_NONE)
587 Объявляет — FFrameBasedTimeSignaturePoint& Point = BarMap[Index];
588 Если (Point.TimeSignature == InTimeSig)
591   Завершает вызов без значения
593 Если (Point.OnBar == AtBar)
596   Записывает в Point.TimeSignature значение InTimeSig
597   Объявляет — int32 PrevIndex = Index - 1;
598   Если (BarMap.IsValidIndex(PrevIndex) && BarMap[PrevIndex].TimeSignature == InTimeSig)
600     Вызывает BarMap.RemoveAt(Index)
601     Записывает в Index значение PrevIndex
604 Иначе
606   Объявляет — int32 AtTick = BarMap[Index].BarToTick(AtBar);
609   Записывает в Index значение BarMap.Insert(FFrameBasedTimeSignaturePoint(InTimeSig, AtBar, AtTick, GetFrame(AtBar)), Index + 1)
613 Цикл — for (int32 Idx = Index + 1; Idx < BarMap.Num(); /* Idx is conditionally iterated in body */)
616   Если (Idx == Index + 1 && BarMap[Idx].TimeSignature == InTimeSig)
618     Вызывает BarMap.RemoveAt(Idx)
619     Переходит к следующей итерации — continue;
622   Объявляет — int32 NewTick = BarMap[Idx - 1].BarToTick(BarMap[Idx].OnBar);
623   Объявляет — const FFrameBasedTempoPoint* TempoAtFrame = GetTempoPointForTick(NewTick);
624   Записывает в BarMap[Idx].OnTick значение NewTick
625   Записывает в BarMap[Idx].OnFrame значение FrameResolution.AsFrameTime(TempoAtFrame->TickToSeconds(NewTick)).AsDecimal()
626   Операция — ++Idx
```

<a id="sym-698746"></a>

## UFrameBasedMusicMap::InsertTimeSignature::__anon4f0054170602

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 585 · function

```
UFrameBasedMusicMap::InsertTimeSignature::__anon4f0054170602(FFrameBasedTimeSignaturePoint const& Point)
```

Лямбда AST · строки 585–585

```
585 Захват лямбды — [AtBar]
585 Возвращает AtBar >= Point.OnBar
```

<a id="sym-698747"></a>

## UFrameBasedMusicMap::InsertTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 630 · function

```
void UFrameBasedMusicMap::InsertTempo(int32 AtTick,float InBpm)
```

AST · строки 630–684

```
632 Если (!ensure(!TempoMap.IsEmpty()))
634   Завершает вызов без значения
637 Объявляет — int32 TempoIndex = Algo::UpperBoundBy(TempoMap, AtTick, &FFrameBasedTempoPoint::OnTick) - 1;
638 Вызывает check(TempoIndex != INDEX_NONE)
639 Объявляет — FFrameBasedTempoPoint& Point = TempoMap[TempoIndex];
641 Если (FMath::IsNearlyEqual(Point.Bpm(), InBpm, 0.001f))
644   Завершает вызов без значения
647 Если (Point.OnTick == AtTick)
649   Вызывает Point.SetBpm(InBpm)
650   Объявляет — int32 PrevIndex = TempoIndex - 1;
651   Если (TempoMap.IsValidIndex(PrevIndex) && FMath::IsNearlyEqual(TempoMap[PrevIndex].Bpm() , InBpm, 0.001f))
653     Вызывает TempoMap.RemoveAt(TempoIndex)
654     Записывает в TempoIndex значение PrevIndex
657 Иначе
659   Объявляет — float ExpectedMs = TempoMap[TempoIndex].TickToMs(AtTick);
660   Записывает в TempoIndex значение TempoMap.Insert(FFrameBasedTempoPoint(InBpm, AtTick, ExpectedMs), TempoIndex + 1)
663 Цикл — for (int32 Idx = TempoIndex + 1; Idx < TempoMap.Num(); /* Duplicate tempos are removed. Idx is conditionally iterated in body */ )
665   Если (Idx == TempoIndex + 1 && FMath::IsNearlyEqual(TempoMap[Idx].Bpm(), InBpm))
667     Вызывает UE_LOGF(LogMusicMap, Log, "Removing duplicate tempo change")
668     Вызывает TempoMap.RemoveAt(Idx)
669     Переходит к следующей итерации — continue;
672   Записывает в TempoMap[Idx].OnMs значение TempoMap[Idx - 1].TickToMs(TempoMap[Idx].OnTick)
673   Операция — ++Idx
677 Объявляет — int32 TimeSigIndex = BarMap.IndexOfByPredicate([AtTick](const FFrameBasedTimeSignaturePoint& Point) { return AtTick >= Point.OnTick; });
678 Цикл — for (int32 Idx = TimeSigIndex + 1; Idx < BarMap.Num(); ++Idx)
680   Объявляет — int32 BarTick = BarMap[Idx].OnTick;
681   Объявляет — const FFrameBasedTempoPoint* TempoAtFrame = GetTempoPointForTick(BarTick);
682   Записывает в BarMap[Idx].OnFrame значение FrameResolution.AsFrameTime(TempoAtFrame->TickToSeconds(BarTick)).AsDecimal()
```

<a id="sym-698748"></a>

## UFrameBasedMusicMap::InsertTempo::__anon4f0054170702

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 677 · function

```
UFrameBasedMusicMap::InsertTempo::__anon4f0054170702(const FFrameBasedTimeSignaturePoint& Point)
```

Лямбда AST · строки 677–677

```
677 Захват лямбды — [AtTick]
677 Возвращает AtTick >= Point.OnTick
```

<a id="sym-698749"></a>

## UFrameBasedMusicMap::InsertTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 686 · function

```
void UFrameBasedMusicMap::InsertTempo(FMusicalTime AtMusicalTime,float Bpm)
```

AST · строки 686–693

```
688 Если (const FFrameBasedTimeSignaturePoint* TimeSigPoint = GetTimeSignaturePointForBar(AtMusicalTime.Bar))
690   Объявляет — int32 Tick = TimeSigPoint->MusicalTimeToTick(AtMusicalTime);
691   Вызывает InsertTempo(Tick, Bpm)
```

<a id="sym-698750"></a>

## UFrameBasedMusicMap::InsertTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 695 · function

```
void UFrameBasedMusicMap::InsertTimeSignature(FMusicalTime AtMusicalTime,const FFrameBasedTimeSignature & TimeSignature)
```

Передаёт управление InsertTimeSignature с аргументами AtMusicalTime.Bar, TimeSignature.Numerator, TimeSignature.Denominator. Сам вызов записан как отдельная инструкция.

AST · строки 695–698

```
697 Вызывает InsertTimeSignature(AtMusicalTime.Bar, TimeSignature.Numerator, TimeSignature.Denominator)
```

<a id="sym-698751"></a>

## UFrameBasedMusicMap::RemoveTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 700 · function

```
bool UFrameBasedMusicMap::RemoveTimeSignature(int32 AtBar)
```

AST · строки 700–744

```
702 Объявляет — int32 Index = Algo::BinarySearchBy(BarMap, AtBar, &FFrameBasedTimeSignaturePoint::OnBar);
704 Если (Index == INDEX_NONE)
706   Возвращает false
710 Если (Index == 0)
712   Если (BarMap.Num() == 1)
714     Возвращает false
719   Записывает в BarMap[0].TimeSignature значение BarMap[1].TimeSignature
720   Записывает в Index значение Index + 1
723 Вызывает BarMap.RemoveAt(Index)
725 Объявляет — int32 PrevIndex = Index - 1;
726 Если (BarMap.IsValidIndex(Index) && BarMap.IsValidIndex(PrevIndex))
728   Если (BarMap[PrevIndex].TimeSignature == BarMap[Index].TimeSignature)
730     Вызывает BarMap.RemoveAt(Index)
735 Цикл — for (int32 Idx = Index; Idx < BarMap.Num(); ++Idx)
737   Объявляет — int32 NewTick = BarMap[Idx - 1].BarToTick(BarMap[Idx].OnBar);
738   Объявляет — const FFrameBasedTempoPoint* TempoAtFrame = GetTempoPointForTick(NewTick);
739   Записывает в BarMap[Idx].OnTick значение NewTick
740   Записывает в BarMap[Idx].OnFrame значение FrameResolution.AsFrameTime(TempoAtFrame->TickToSeconds(NewTick)).AsDecimal()
743 Возвращает true
```

<a id="sym-698752"></a>

## UFrameBasedMusicMap::RemoveTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 746 · function

```
bool UFrameBasedMusicMap::RemoveTempo(int32 AtTick)
```

AST · строки 746–794

```
748 Объявляет — int32 Index = Algo::BinarySearchBy(TempoMap, AtTick, &FFrameBasedTempoPoint::OnTick);
750 Если (Index == INDEX_NONE)
752   Возвращает false
755 Если (Index == 0)
757   Если (TempoMap.Num() == 1)
759     Возвращает false
764   Записывает в TempoMap[0].MicrosecondsPerQuarterNote значение TempoMap[1].MicrosecondsPerQuarterNote
765   Записывает в Index значение Index + 1
768 Вызывает TempoMap.RemoveAt(Index)
770 Объявляет — int32 PrevIndex = Index - 1;
771 Если (TempoMap.IsValidIndex(Index) && TempoMap.IsValidIndex(PrevIndex))
773   Если (TempoMap[PrevIndex].MicrosecondsPerQuarterNote == TempoMap[Index].MicrosecondsPerQuarterNote)
775     Вызывает TempoMap.RemoveAt(Index)
779 Цикл — for (int32 Idx = Index; Idx < TempoMap.Num(); ++Idx)
781   Записывает в TempoMap[Idx].OnMs значение TempoMap[Idx - 1].TickToMs(TempoMap[Idx].OnTick)
785 Объявляет — int32 TimeSigIndex = BarMap.IndexOfByPredicate([AtTick](const FFrameBasedTimeSignaturePoint& Point) { return AtTick >= Point.OnTick; });
786 Цикл — for (int32 Idx = TimeSigIndex + 1; Idx < BarMap.Num(); ++Idx)
788   Объявляет — int32 BarTick = BarMap[Idx].OnTick;
789   Объявляет — const FFrameBasedTempoPoint* TempoAtFrame = GetTempoPointForTick(BarTick);
790   Записывает в BarMap[Idx].OnFrame значение FrameResolution.AsFrameTime(TempoAtFrame->TickToSeconds(BarTick)).AsDecimal()
793 Возвращает true
```

<a id="sym-698753"></a>

## UFrameBasedMusicMap::RemoveTempo::__anon4f0054170802

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 785 · function

```
UFrameBasedMusicMap::RemoveTempo::__anon4f0054170802(const FFrameBasedTimeSignaturePoint& Point)
```

Лямбда AST · строки 785–785

```
785 Захват лямбды — [AtTick]
785 Возвращает AtTick >= Point.OnTick
```

<a id="sym-698754"></a>

## UFrameBasedMusicMap::RemoveTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 796 · function

```
bool UFrameBasedMusicMap::RemoveTimeSignature(FMusicalTime AtMusicalTime)
```

AST · строки 796–804

```
798 Если (AtMusicalTime.TickInBar != 0)
800   Возвращает false
803 Возвращает RemoveTimeSignature(AtMusicalTime.Bar)
```

<a id="sym-698755"></a>

## UFrameBasedMusicMap::RemoveTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 806 · function

```
bool UFrameBasedMusicMap::RemoveTempo(FMusicalTime AtMusicalTime)
```

AST · строки 806–814

```
808 Если (const FFrameBasedTimeSignaturePoint* TimeSigPoint = GetTimeSignaturePointForBar(AtMusicalTime.Bar))
810   Объявляет — int32 AtTick = TimeSigPoint->MusicalTimeToTick(AtMusicalTime);
811   Вызывает RemoveTempo(AtTick)
813 Возвращает false
```

<a id="sym-698756"></a>

## UFrameBasedMusicMap::HasTimeSignatureChange

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 817 · function

```
bool UFrameBasedMusicMap::HasTimeSignatureChange(int32 AtBar)
```

AST · строки 817–820

```
819 Возвращает INDEX_NONE != Algo::BinarySearchBy(BarMap, AtBar, &FFrameBasedTimeSignaturePoint::OnBar)
```

<a id="sym-698757"></a>

## UFrameBasedMusicMap::HasTempoChange

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 822 · function

```
bool UFrameBasedMusicMap::HasTempoChange(int32 AtTick)
```

AST · строки 822–825

```
824 Возвращает INDEX_NONE != Algo::BinarySearchBy(TempoMap, AtTick, &FFrameBasedTempoPoint::OnTick)
```

<a id="sym-698758"></a>

## UFrameBasedMusicMap::HasTimeSignatureChange

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 827 · function

```
bool UFrameBasedMusicMap::HasTimeSignatureChange(FMusicalTime AtMusicalTime)
```

AST · строки 827–834

```
829 Если (AtMusicalTime.TickInBar != 0)
831   Возвращает false
833 Возвращает HasTimeSignatureChange(AtMusicalTime.Bar)
```

<a id="sym-698759"></a>

## UFrameBasedMusicMap::HasTempoChange

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 836 · function

```
bool UFrameBasedMusicMap::HasTempoChange(FMusicalTime AtMusicalTime)
```

AST · строки 836–844

```
838 Если (const FFrameBasedTimeSignaturePoint* TimeSigPoint = GetTimeSignaturePointForBar(AtMusicalTime.Bar))
840   Объявляет — int32 AtTick = TimeSigPoint->MusicalTimeToTick(AtMusicalTime);
841   Возвращает HasTempoChange(AtTick)
843 Возвращает false
```

<a id="sym-698760"></a>

## UFrameBasedMusicMap::GatherSubdivisonsForTimespan

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 846 · function

```
void UFrameBasedMusicMap::GatherSubdivisonsForTimespan(int32 StartTick,int32 EndTick,int32 QuantizationInterval,TArray<FGridInterval> & OutSubdivisions) const
```

AST · строки 846–868

```
848 Объявляет — FMusicalTime StartMusicalTime = Quantize(GetMusicalTime(StartTick), QuantizationInterval, EQuantizeDirection::Ceiling);
849 Объявляет — FMusicalTime EndMusicalTime = Quantize(GetMusicalTime(EndTick), QuantizationInterval, EQuantizeDirection::Floor);
851 Если (StartMusicalTime >= EndMusicalTime)
853   Завершает вызов без значения
856 Цикл с условием — while (StartMusicalTime <= EndMusicalTime)
858   Объявляет — float SubdivisionTime = GetSeconds(StartMusicalTime);
860   Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignatureAtFrame = GetTimeSignaturePointForBar(StartMusicalTime.Bar);
861   Объявляет — int32 Tick = TimeSignatureAtFrame->MusicalTimeToTick(StartMusicalTime);
863   Объявляет — FGridInterval GridInterval(SubdivisionTime, Tick, StartMusicalTime);
865   Вызывает OutSubdivisions.Add(GridInterval)
866   Записывает в StartMusicalTime значение Add(StartMusicalTime, QuantizationInterval)
```

<a id="sym-698761"></a>

## UFrameBasedMusicMap::GatherBarsForTimespan

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 870 · function

```
void UFrameBasedMusicMap::GatherBarsForTimespan(int32 StartBar,int32 EndBar,int32 NumBarsInterval,TArray<FGridInterval> & OutSubdivisions) const
```

AST · строки 870–890

```
872 Если (StartBar >= EndBar)
874   Завершает вызов без значения
877 Цикл с условием — while (StartBar <= EndBar)
879   Объявляет — float BarSeconds = GetSeconds(StartBar);
881   Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignatureAtFrame = GetTimeSignaturePointForBar(StartBar);
882   Объявляет — int32 Tick = TimeSignatureAtFrame->BarToTick(StartBar);
883   Объявляет — FMusicalTime MusicalTime = TimeSignatureAtFrame->TickToMusicalTime(Tick);
885   Объявляет — FGridInterval GridInterval(BarSeconds, Tick, MusicalTime);
886   Вызывает OutSubdivisions.Add(GridInterval)
888   Записывает в StartBar значение StartBar + NumBarsInterval
```

<a id="sym-698762"></a>

## UFrameBasedMusicMap::GetMusicalTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 892 · function

```
FMusicalTime UFrameBasedMusicMap::GetMusicalTime(int32 Tick) const
```

AST · строки 892–903

```
894 Если (IsEmpty())
896   Возвращает FMusicalTime()
899 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignatureAtFrame = GetTimeSignaturePointForTick(Tick);
900 Объявляет — const FFrameBasedTempoPoint* TempoAtFrame = GetTempoPointForTick(Tick);
902 Возвращает TimeSignatureAtFrame->TickToMusicalTime(Tick)
```

<a id="sym-698763"></a>

## UFrameBasedMusicMap::GetMusicalTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 905 · function

```
FMusicalTime UFrameBasedMusicMap::GetMusicalTime(const FFrameTime & FrameTime) const
```

AST · строки 905–918

```
907 Если (IsEmpty())
909   Возвращает FMusicalTime()
912 Объявляет — const FFrameBasedTimeSignaturePoint* TimeSignatureAtFrame = GetTimeSignaturePointForFrameTime(FrameTime);
913 Объявляет — const FFrameBasedTempoPoint* TempoAtFrame = GetTempoPointForFrameTime(FrameTime);
915 Объявляет — double Seconds = FrameResolution.AsSeconds(FrameTime);
916 Объявляет — float Tick = TempoAtFrame->SecondsToTick(Seconds);
917 Возвращает TimeSignatureAtFrame->TickToMusicalTime(Tick)
```

<a id="sym-698764"></a>

## UFrameBasedMusicMap::MakeBarBeatString

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 920 · function

```
FString UFrameBasedMusicMap::MakeBarBeatString(double DecimalFrame,const FFrameBasedTimeSignaturePoint * TimeSignature,const FFrameBasedTempoPoint * Tempo,FrameBasedMusicMap::EBarBeatFormat BarBeatFormat) const
```

AST · строки 920–934

```
922 Объявляет — double Seconds = FrameResolution.AsSeconds(FFrameTime::FromDecimal(DecimalFrame));
923 Объявляет — float Tick = Tempo->SecondsToTick(Seconds);
924 Объявляет — FMusicalTime MusicalTime = TimeSignature->TickToMusicalTime(Tick);
926 Обновляет MusicalTime.Bar операцией += с (BarBeatFormat == FrameBasedMusicMap::EBarBeatFormat::Position ? 1 : 0)
927 Объявляет — double BeatAsDouble = FMath::RoundToDouble((static_cast<float>(MusicalTime.FractionalBeatInBar()) + (BarBeatFormat == FrameBasedMusicMap::EBarBeatFormat::Position ? 1.0f : 0.0f)) * 100.0f);
928 Если (BeatAsDouble >= ((TimeSignature->TimeSignature.Numerator + (BarBeatFormat == FrameBasedMusicMap::EBarBeatFormat::Position ? 1 : 0)) * 100))
930   Операция — MusicalTime.Bar++
931   Записывает в BeatAsDouble значение BarBeatFormat == FrameBasedMusicMap::EBarBeatFormat::Position ? 100.0 : 0.0
933 Возвращает FString::Printf(TEXT("%d.%.2f"), MusicalTime.Bar, BeatAsDouble / 100.0)
```

<a id="sym-698765"></a>

## UFrameBasedMusicMap::GetGridMetricsMusic

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 936 · function

```
void UFrameBasedMusicMap::GetGridMetricsMusic(float InViewStartSeconds,float InViewEndSeconds,float PixelsPerSecond,float MinTickPx,float DesiredMajorTickPx,TArray<FGridInterval> & OutMajorIntervals,TArray<FGridInterval> & OutMinorIntervals) const
```

AST · строки 936–1088

```
938 Объявляет — const FFrameBasedTempoPoint* StartTempoPoint = GetTempoPointForSeconds(InViewStartSeconds);
939 Объявляет — int32 StartTick = StartTempoPoint->SecondsToTick(InViewStartSeconds);
940 Объявляет — int32 QuantizedStartTick = StartTick;
942 Объявляет — FMusicalTime StartMusicalTime = GetMusicalTime(StartTick);
943 Объявляет — int32 StartBar = StartMusicalTime.Bar;
945 Объявляет — int32 SubdivisionStepTickSize = FrameBasedMusicMap::EWholeQuantizationTicks::ThirtysecondNote;
946 Объявляет — int32 BarStepSize = 1;
948 Объявляет — const float DesiredMajorTickSeconds = DesiredMajorTickPx / PixelsPerSecond;
951 Объявляет — bool bFoundFirstGridLine = false;
952 Цикл с условием — while (!bFoundFirstGridLine)
954   Если (SubdivisionStepTickSize <= FrameBasedMusicMap::EWholeQuantizationTicks::HalfNote)
956     Записывает в QuantizedStartTick значение FMath::FloorToDouble((float)StartTick / (float)SubdivisionStepTickSize) * SubdivisionStepTickSize
958     Записывает в StartTempoPoint значение GetTempoPointForTick(QuantizedStartTick)
959     Объявляет — double QuantizedStartSeconds = StartTempoPoint->TickToSeconds(QuantizedStartTick);
961     Объявляет — int32 SteppedTick = QuantizedStartTick + SubdivisionStepTickSize;
962     Объявляет — const FFrameBasedTempoPoint* StartSteppedTempoPoint = GetTempoPointForTick(SteppedTick);
963     Объявляет — double SteppedSeconds = StartSteppedTempoPoint->TickToSeconds(SteppedTick);
965     Объявляет — float StepSizeSeconds = SteppedSeconds - QuantizedStartSeconds;
968     Записывает в StartMusicalTime значение GetMusicalTime(QuantizedStartTick)
969     Объявляет — FMusicalTime SteppedMusicalTime = GetMusicalTime(SteppedTick);
971     Объявляет — bool bValidStep = false;
972     Если (StartMusicalTime.Bar == SteppedMusicalTime.Bar || SteppedMusicalTime.TickInBar == 0)
974       Записывает в bValidStep значение true
977     Если (StepSizeSeconds > DesiredMajorTickSeconds && bValidStep)
979       Записывает в bFoundFirstGridLine значение true
981       Объявляет — FGridInterval NonLinearGridInterval = FGridInterval(QuantizedStartSeconds, QuantizedStartTick, GetMusicalTime(QuantizedStartTick));
982       Вызывает OutMajorIntervals.Add(NonLinearGridInterval)
984     Иначе
986       Обновляет SubdivisionStepTickSize операцией *= с 2
989   Иначе
991     Объявляет — int32 QuantizedStartBar = FMath::FloorToDouble((float)StartBar / (float)BarStepSize) * BarStepSize;
992     Объявляет — float QuantizedBarStartTime = GetSeconds(QuantizedStartBar);
993     Объявляет — const FFrameBasedTempoPoint* StartSteppedTempoPoint = GetTempoPointForSeconds(QuantizedBarStartTime);
994     Записывает в QuantizedStartTick значение StartSteppedTempoPoint->SecondsToTick(QuantizedBarStartTime)
996     Объявляет — int32 SteppedBar = QuantizedStartBar + BarStepSize;
998     Объявляет — float SecondsAtSteppedBar = GetSeconds(SteppedBar);
1000     Объявляет — float StepSizeSeconds = SecondsAtSteppedBar - QuantizedBarStartTime;
1002     Если (StepSizeSeconds > DesiredMajorTickSeconds || BarStepSize >= 2048)
1004       Записывает в bFoundFirstGridLine значение true
1006       Объявляет — FGridInterval NonLinearGridInterval = FGridInterval(QuantizedBarStartTime, QuantizedStartTick, BarsToMusicalTime(QuantizedStartBar));
1007       Вызывает OutMajorIntervals.Add(NonLinearGridInterval)
1009     Иначе
1011       Обновляет BarStepSize операцией *= с 2
1016 Объявляет — const FFrameBasedTempoPoint* EndTempoPoint = GetTempoPointForSeconds(InViewEndSeconds);
1017 Объявляет — int32 EndTick = EndTempoPoint->SecondsToTick(InViewEndSeconds);
1019 Объявляет — int32 StepSizeTicks = 0;
1021 Цикл — for (int32 CurrentTick = QuantizedStartTick; CurrentTick < EndTick; CurrentTick += StepSizeTicks)
1023   Вызывает ComputeGridSpacingAtTick( CurrentTick, DesiredMajorTickSeconds, StepSizeTicks)
1028   Объявляет — int32 SteppedTicks = CurrentTick + StepSizeTicks;
1030   Объявляет — FMusicalTime CurrentMusicalTime = GetMusicalTime(CurrentTick);
1031   Объявляет — FMusicalTime SteppedMusicalTime = GetMusicalTime(SteppedTicks);
1034   Если (SteppedMusicalTime.Bar != CurrentMusicalTime.Bar && CurrentMusicalTime.Bar > 0)
1036     Объявляет — int32 NumBarsStepped = SteppedMusicalTime.Bar - CurrentMusicalTime.Bar;
1039     Если (SteppedMusicalTime.TickInBar > 0)
1041       Вызывает OutMajorIntervals.Pop()
1043       Записывает в CurrentTick значение OutMajorIntervals.Last().IntervalTick
1044       Записывает в CurrentMusicalTime значение OutMajorIntervals.Last().MusicalTime
1046       Записывает в StepSizeTicks значение CurrentMusicalTime.TicksPerBar - CurrentMusicalTime.TickInBar
1047       Записывает в SteppedTicks значение CurrentTick + StepSizeTicks
1048       Записывает в SteppedMusicalTime значение GetMusicalTime(SteppedTicks)
1051     Иначе
1051       Если (SteppedMusicalTime.Bar % NumBarsStepped != 0)
1054         Объявляет — FMusicalTime PreviousSteppedMusicalTime = OutMajorIntervals.Last().MusicalTime;
1056         Вызывает OutMajorIntervals.Pop()
1058         Если (OutMajorIntervals.Num() > 0)
1060           Объявляет — FMusicalTime PreviousMusicalTime = OutMajorIntervals.Last().MusicalTime;
1062           Записывает в NumBarsStepped значение PreviousSteppedMusicalTime.Bar - PreviousMusicalTime.Bar
1063           Обновляет NumBarsStepped операцией *= с 2
1065           Объявляет — int32 SteppedBars = PreviousMusicalTime.Bar + NumBarsStepped;
1067           Объявляет — const FFrameBasedTimeSignaturePoint* TimeSigPoint = GetTimeSignaturePointForBar(SteppedBars);
1068           Объявляет — int32 BarsAtTimeSig = SteppedBars - TimeSigPoint->OnBar;
1070           Записывает в StepSizeTicks значение (TimeSigPoint->OnTick - CurrentTick) + BarsAtTimeSig * TimeSigPoint->TicksPerBar()
1071           Записывает в SteppedTicks значение CurrentTick + StepSizeTicks
1072           Записывает в SteppedMusicalTime значение GetMusicalTime(SteppedTicks)
1077   Объявляет — const FFrameBasedTempoPoint* SteppedTempoPoint = GetTempoPointForTick(SteppedTicks);
1078   Объявляет — float SteppedSizeSeconds = SteppedTempoPoint->TickToMs(SteppedTicks) / 1000.f;
1080   Объявляет — FGridInterval NonLinearGridInterval = FGridInterval(SteppedSizeSeconds, SteppedTicks, SteppedMusicalTime);
1081   Вызывает OutMajorIntervals.Add(NonLinearGridInterval)
1084 Цикл — for (int32 Idx = 0; Idx < OutMajorIntervals.Num() - 1; ++Idx)
1086   Вызывает ComputeMinorGridSpacing(OutMajorIntervals[Idx].IntervalTick, OutMajorIntervals[Idx + 1].IntervalTick, OutMinorIntervals)
```

<a id="sym-698766"></a>

## UFrameBasedMusicMap::ComputeGridSpacingAtTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 1090 · function

```
void UFrameBasedMusicMap::ComputeGridSpacingAtTick(int32 TickToCompute,float DesiredMajorTickSeconds,int32 & OutMajorIntervalTicks) const
```

AST · строки 1090–1139

```
1092 Объявляет — const FFrameBasedTempoPoint* TempoPoint = GetTempoPointForTick(TickToCompute);
1093 Объявляет — float TimeToComputeSeconds = TempoPoint->TickToSeconds(TickToCompute);
1095 Объявляет — float DesiredTimeStepped = TimeToComputeSeconds + DesiredMajorTickSeconds;
1097 Объявляет — int32 TickStepped = TempoPoint->MsToTick(DesiredTimeStepped * 1000.f);
1099 Объявляет — int32 StepTickSize = TickStepped - TickToCompute;
1102 Объявляет — int32 PowTwo = FMath::RoundUpToPowerOfTwo(StepTickSize / FrameBasedMusicMap::EWholeQuantizationTicks::ThirtysecondNote);
1103 Записывает в StepTickSize значение FrameBasedMusicMap::EWholeQuantizationTicks::ThirtysecondNote * PowTwo
1105 Объявляет — FMusicalTime StartMusicalTime = GetMusicalTime(TickToCompute);
1106 Если (StartMusicalTime.TickInBar == 0 && StepTickSize > FrameBasedMusicMap::EWholeQuantizationTicks::HalfNote)
1108   Объявляет — FMusicalTime SteppedMusicalTime = GetMusicalTime(TickStepped);
1110   Объявляет — int32 NumBarsStepped = SteppedMusicalTime.Bar - StartMusicalTime.Bar;
1111   Операция — NumBarsStepped++
1113   Записывает в NumBarsStepped значение FMath::Clamp(NumBarsStepped, 1, 2048)
1114   Объявляет — int32 NumMultipleBarsStepped = FMath::RoundUpToPowerOfTwo(NumBarsStepped);
1116   Объявляет — int32 SteppedBars = StartMusicalTime.Bar + NumMultipleBarsStepped;
1118   Объявляет — const FFrameBasedTimeSignaturePoint* TimeSigPoint = GetTimeSignaturePointForBar(SteppedBars);
1119   Объявляет — int32 BarsAtTimeSig = SteppedBars - TimeSigPoint->OnBar;
1121   Записывает в StepTickSize значение (TimeSigPoint->OnTick - TickToCompute) + BarsAtTimeSig * TimeSigPoint->TicksPerBar()
1123 Иначе
1127   Цикл с условием — while (StartMusicalTime.TickInBar % StepTickSize != 0 && StepTickSize > FrameBasedMusicMap::EWholeQuantizationTicks::ThirtysecondNote)
1129     Обновляет StepTickSize операцией /= с 2
1132   Если (StepTickSize < FrameBasedMusicMap::EWholeQuantizationTicks::ThirtysecondNote)
1134     Записывает в StepTickSize значение FrameBasedMusicMap::EWholeQuantizationTicks::ThirtysecondNote
1138 Записывает в OutMajorIntervalTicks значение StepTickSize
```

<a id="sym-698767"></a>

## UFrameBasedMusicMap::ComputeMinorGridSpacing

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 1141 · function

```
void UFrameBasedMusicMap::ComputeMinorGridSpacing(int32 StartTick,int32 EndTick,TArray<FGridInterval> & OutMinorIntervals) const
```

AST · строки 1141–1168

```
1143 Объявляет — int32 StepTickSize = EndTick - StartTick;
1144 Если (StepTickSize <= 0)
1146   Завершает вызов без значения
1148 Объявляет — FMusicalTime StartMusicalTime = GetMusicalTime(StartTick);
1149 Объявляет — FMusicalTime EndMusicalTime = GetMusicalTime(EndTick);
1151 Объявляет — int32 BarStepSize = EndMusicalTime.Bar - StartMusicalTime.Bar;
1153 Если (StepTickSize >= StartMusicalTime.TicksPerBar && BarStepSize >= 4)
1155   Объявляет — int32 MinorIntervalBars = BarStepSize / 4;
1156   Вызывает GatherBarsForTimespan(StartMusicalTime.Bar, EndMusicalTime.Bar, MinorIntervalBars, OutMinorIntervals)
1158 Иначе
1160   Объявляет — int32 MinorTickSize = StartMusicalTime.TicksPerBeat;
1161   Цикл с условием — while (MinorTickSize >= StepTickSize)
1163     Обновляет MinorTickSize операцией /= с 2
1165   Записывает в MinorTickSize значение FMath::Clamp(MinorTickSize, FrameBasedMusicMap::EWholeQuantizationTicks::ThirtysecondNote, FrameBasedMusicMap::EWholeQuantizationTicks::HalfNote)
1166   Вызывает GatherSubdivisonsForTimespan(StartTick, EndTick, MinorTickSize, OutMinorIntervals)
```

<a id="sym-698768"></a>

## UFrameBasedMusicMap::GetTempoMetrics

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 1170 · function

```
TArray<FFrameBasedTempoPoint> UFrameBasedMusicMap::GetTempoMetrics(float InViewStartSeconds,float InViewEndSeconds) const
```

AST · строки 1170–1187

```
1172 Объявляет — TArray<FFrameBasedTempoPoint> TempoPoints;
1174 Объявляет — float ViewStartMs = InViewStartSeconds * 1000.f;
1176 Объявляет — float ViewEndMs = InViewEndSeconds * 1000.f;
1178 Перебор — for (FFrameBasedTempoPoint TempoPoint : TempoMap)
1180   Если (TempoPoint.OnMs > ViewStartMs && TempoPoint.OnMs < ViewEndMs)
1182     Вызывает TempoPoints.Add(TempoPoint)
1186 Возвращает TempoPoints
```

<a id="sym-698769"></a>

## UFrameBasedMusicMap::GetTempoTimeSignatureMarkers

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 1189 · function

```
void UFrameBasedMusicMap::GetTempoTimeSignatureMarkers(float InStartSeconds,float InEndSeconds,TArray<FTempoTimeSignatureMarker> & OutMarkers) const
```

AST · строки 1189–1232

```
1191 Объявляет — float ViewStartMs = InStartSeconds * 1000.f;
1192 Объявляет — float ViewEndMs = InEndSeconds * 1000.f;
1194 Объявляет — const FFrameBasedTempoPoint* StartTempoPoint = GetTempoPointForSeconds(InStartSeconds);
1195 Объявляет — int32 ViewStartTick = StartTempoPoint->SecondsToTick(InStartSeconds);
1197 Объявляет — const FFrameBasedTempoPoint* EndTempoPoint = GetTempoPointForSeconds(InEndSeconds);
1198 Объявляет — int32 ViewEndTick = EndTempoPoint->SecondsToTick(InEndSeconds);
1200 Перебор — for (const FFrameBasedTempoPoint& TempoPoint : TempoMap)
1202   Если (TempoPoint.OnMs > ViewStartMs && TempoPoint.OnMs < ViewEndMs)
1204     Объявляет — FTempoTimeSignatureMarker Marker;
1205     Записывает в Marker.Seconds значение TempoPoint.OnMs / 1000.f
1206     Записывает в Marker.TempoPoint значение TempoPoint
1208     Вызывает OutMarkers.Add(Marker)
1212 Перебор — for (const FFrameBasedTimeSignaturePoint& TimeSigPoint : BarMap)
1214   Если (TimeSigPoint.OnTick > ViewStartTick && TimeSigPoint.OnTick < ViewEndTick)
1216     Если (FTempoTimeSignatureMarker* FoundMarker = OutMarkers.FindByPredicate([TimeSigPoint](const FTempoTimeSignatureMarker& Marker) { return Marker.TempoPoint.IsSet() && Marker.TempoPoint->OnTick == TimeSigPoint.OnTick; }))
1218       Записывает в FoundMarker->TimeSigPoint значение TimeSigPoint
1220     Иначе
1222       Объявляет — FTempoTimeSignatureMarker Marker;
1223       Записывает в Marker.TimeSigPoint значение TimeSigPoint
1225       Объявляет — const FFrameBasedTempoPoint* TempoPoint = GetTempoPointForTick(TimeSigPoint.OnTick);
1226       Записывает в Marker.Seconds значение TempoPoint->TickToSeconds(TimeSigPoint.OnTick)
1228       Вызывает OutMarkers.Add(Marker)
```

<a id="sym-698770"></a>

## UFrameBasedMusicMap::GetTempoTimeSignatureMarkers::__anon4f0054170902

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/FrameBasedMusicMap.cpp, строка 1216 · function

```
UFrameBasedMusicMap::GetTempoTimeSignatureMarkers::__anon4f0054170902(const FTempoTimeSignatureMarker& Marker)
```

Лямбда AST · строки 1216–1216

```
1216 Захват лямбды — [TimeSigPoint]
1216 Возвращает Marker.TempoPoint.IsSet() && Marker.TempoPoint->OnTick == TimeSigPoint.OnTick
```

<a id="sym-698771"></a>

## UMusicClockSourceManager::FindClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 9 · function

```
TScriptInterface<IMusicEnvironmentClockSource> UMusicClockSourceManager::FindClock(const FGameplayTag & Tag,bool bExactMatch)
```

AST · строки 9–43

```
11 Вызывает CleanMap()
12 Если (const TWeakInterfacePtr<IMusicEnvironmentClockSource>* Clock = TaggedClocks.Find(Tag))
14   Возвращает Clock->ToScriptInterface()
14   Операция — ;
16 Если (!bExactMatch)
18   Объявляет — int32 NumberOfMatches = 0;
19   Объявляет — TWeakInterfacePtr<IMusicEnvironmentClockSource> MatchingClock;
20   Объявляет — FGameplayTag MatchingTag;
21   Перебор — for (auto& It : TaggedClocks)
23     Если (It.Key.MatchesTag(Tag))
25       Операция — ++NumberOfMatches
26       Если (!MatchingClock.IsValid())
28         Записывает в MatchingClock значение It.Value
29         Записывает в MatchingTag значение It.Key
33   Если (MatchingClock.IsValid())
35     Если (NumberOfMatches > 1)
37       Вызывает UE_LOGF(LogMusicEnvironment, Warning, "FindClock found %d clocks that match the tag '%ls'. Returning clock tagged '%ls'.", NumberOfMatches, *Tag.ToString(), *MatchingTag.ToString())
39     Возвращает MatchingClock.ToScriptInterface()
42 Возвращает nullptr
```

<a id="sym-698772"></a>

## UMusicClockSourceManager::AddTaggedClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 45 · function

```
void UMusicClockSourceManager::AddTaggedClock(const FGameplayTag & Tag,TScriptInterface<IMusicEnvironmentClockSource> InClock)
```

AST · строки 45–49

```
47 Объявляет — UObject* AsObject = InClock.GetObject();
48 Вызывает AddTaggedClock(Tag, AsObject)
```

<a id="sym-698773"></a>

## UMusicClockSourceManager::AddTaggedClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 51 · function

```
void UMusicClockSourceManager::AddTaggedClock(const FGameplayTag & Tag,UObject * InClock)
```

AST · строки 51–71

```
53 Вызывает CleanMap()
54 Объявляет — TWeakInterfacePtr<IMusicEnvironmentClockSource> WeakInterfacePtr(InClock);
55 Если (!WeakInterfacePtr.IsValid())
57   Завершает вызов без значения
59 Если (TaggedClocks.Contains(Tag))
61   Если (WeakInterfacePtr != TaggedClocks[Tag])
63     Вызывает UE_LOGF(LogMusicEnvironment, Warning, "The MusicClockSourceManager is already tracking a clock tagged '%ls'. It will be replaced by this new request.", *Tag.ToString())
64     Записывает в TaggedClocks[Tag] значение WeakInterfacePtr
67 Иначе
69   Вызывает TaggedClocks.Add(Tag, WeakInterfacePtr)
```

<a id="sym-698774"></a>

## UMusicClockSourceManager::RemoveTaggedClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 73 · function

```
void UMusicClockSourceManager::RemoveTaggedClock(TScriptInterface<IMusicEnvironmentClockSource> InClock)
```

AST · строки 73–77

```
75 Объявляет — UObject* AsObject = InClock.GetObject();
76 Вызывает RemoveTaggedClock(AsObject)
```

<a id="sym-698775"></a>

## UMusicClockSourceManager::RemoveTaggedClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 79 · function

```
void UMusicClockSourceManager::RemoveTaggedClock(UObject * InClock)
```

AST · строки 79–87

```
81 Вызывает CleanMap()
82 Объявляет — TWeakInterfacePtr<IMusicEnvironmentClockSource> WeakInterfacePtr(InClock);
83 Если (WeakInterfacePtr.IsValid())
85   Записывает в TaggedClocks значение TaggedClocks.FilterByPredicate([&](const TPair<FGameplayTag, TWeakInterfacePtr<IMusicEnvironmentClockSource>>& ClockEntry) { return ClockEntry.Value != WeakInterfacePtr; })
```

<a id="sym-698776"></a>

## UMusicClockSourceManager::RemoveTaggedClock::__anon0acb58670102

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 85 · function

```
UMusicClockSourceManager::RemoveTaggedClock::__anon0acb58670102(const TPair<FGameplayTag, TWeakInterfacePtr<IMusicEnvironmentClockSource>>& ClockEntry)
```

Лямбда AST · строки 85–85

```
85 Захват лямбды — [&]
85 Возвращает ClockEntry.Value != WeakInterfacePtr
```

<a id="sym-698777"></a>

## UMusicClockSourceManager::RemoveClockWithTag

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 89 · function

```
void UMusicClockSourceManager::RemoveClockWithTag(const FGameplayTag & Tag)
```

AST · строки 89–93

```
91 Вызывает CleanMap()
92 Вызывает TaggedClocks.Remove(Tag)
```

<a id="sym-698778"></a>

## UMusicClockSourceManager::GetGlobalMusicClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 95 · function

```
TScriptInterface<IMusicEnvironmentClockSource> UMusicClockSourceManager::GetGlobalMusicClockAuthority()
```

AST · строки 95–103

```
97 Вызывает CleanStack()
98 Если (GlobalClockSourceStack.IsEmpty())
100   Возвращает nullptr
102 Возвращает GlobalClockSourceStack.Last().ToScriptInterface()
```

<a id="sym-698779"></a>

## UMusicClockSourceManager::PushGlobalMusicClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 105 · function

```
bool UMusicClockSourceManager::PushGlobalMusicClockAuthority(TScriptInterface<IMusicEnvironmentClockSource> InClock)
```

AST · строки 105–109

```
107 Объявляет — UObject* AsObject = InClock.GetObject();
108 Возвращает PushGlobalMusicClockAuthority(AsObject)
```

<a id="sym-698780"></a>

## UMusicClockSourceManager::PushGlobalMusicClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 111 · function

```
bool UMusicClockSourceManager::PushGlobalMusicClockAuthority(UObject * InClock)
```

AST · строки 111–121

```
113 Вызывает CleanStack()
114 Объявляет — TWeakInterfacePtr<IMusicEnvironmentClockSource> WeakInterfacePtr(InClock);
115 Если (!WeakInterfacePtr.IsValid())
117   Возвращает false
119 Вызывает GlobalClockSourceStack.Add(WeakInterfacePtr)
120 Возвращает true
```

<a id="sym-698781"></a>

## UMusicClockSourceManager::RemoveGlobalClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 123 · function

```
void UMusicClockSourceManager::RemoveGlobalClockAuthority(TScriptInterface<IMusicEnvironmentClockSource> InClock)
```

AST · строки 123–127

```
125 Объявляет — UObject* AsObject = InClock.GetObject();
126 Вызывает RemoveGlobalClockAuthority(AsObject)
```

<a id="sym-698782"></a>

## UMusicClockSourceManager::RemoveGlobalClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 129 · function

```
void UMusicClockSourceManager::RemoveGlobalClockAuthority(UObject * InClock)
```

AST · строки 129–138

```
131 Вызывает CleanStack()
132 Объявляет — TWeakInterfacePtr<IMusicEnvironmentClockSource> WeakInterfacePtr(InClock);
133 Если (!WeakInterfacePtr.IsValid())
135   Завершает вызов без значения
137 Вызывает GlobalClockSourceStack.RemoveAll([&](const TWeakInterfacePtr<IMusicEnvironmentClockSource>& ClockEntry) { return ClockEntry == WeakInterfacePtr; })
```

<a id="sym-698783"></a>

## UMusicClockSourceManager::RemoveGlobalClockAuthority::__anon0acb58670202

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 137 · function

```
UMusicClockSourceManager::RemoveGlobalClockAuthority::__anon0acb58670202(const TWeakInterfacePtr<IMusicEnvironmentClockSource>& ClockEntry)
```

Лямбда AST · строки 137–137

```
137 Захват лямбды — [&]
137 Возвращает ClockEntry == WeakInterfacePtr
```

<a id="sym-698784"></a>

## UMusicClockSourceManager::PopMusicClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 140 · function

```
void UMusicClockSourceManager::PopMusicClockAuthority()
```

AST · строки 140–147

```
142 Вызывает CleanStack()
143 Если (!GlobalClockSourceStack.IsEmpty())
145   Вызывает GlobalClockSourceStack.Pop(EAllowShrinking::No)
```

<a id="sym-698785"></a>

## UMusicClockSourceManager::CleanMap

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 149 · function

```
void UMusicClockSourceManager::CleanMap()
```

AST · строки 149–152

```
151 Записывает в TaggedClocks значение TaggedClocks.FilterByPredicate([](const TPair<FGameplayTag, TWeakInterfacePtr<IMusicEnvironmentClockSource>>& ClockEntry){ return ClockEntry.Value.IsValid(); })
```

<a id="sym-698786"></a>

## UMusicClockSourceManager::CleanMap::__anon0acb58670302

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 151 · function

```
UMusicClockSourceManager::CleanMap::__anon0acb58670302(const TPair<FGameplayTag, TWeakInterfacePtr<IMusicEnvironmentClockSource>>& ClockEntry)
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — []
151 Возвращает ClockEntry.Value.IsValid()
```

<a id="sym-698787"></a>

## UMusicClockSourceManager::CleanStack

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 154 · function

```
void UMusicClockSourceManager::CleanStack()
```

AST · строки 154–157

```
156 Вызывает GlobalClockSourceStack.RemoveAll([](const TWeakInterfacePtr<IMusicEnvironmentClockSource>& ClockEntry){ return !ClockEntry.IsValid(); })
```

<a id="sym-698788"></a>

## UMusicClockSourceManager::CleanStack::__anon0acb58670402

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicClockSourceManager.cpp, строка 156 · function

```
UMusicClockSourceManager::CleanStack::__anon0acb58670402(const TWeakInterfacePtr<IMusicEnvironmentClockSource>& ClockEntry)
```

Лямбда AST · строки 156–156

```
156 Захват лямбды — []
156 Возвращает !ClockEntry.IsValid()
```

<a id="sym-698789"></a>

## IMusicEnvironmentClockSource::GetCurrentBarBeat

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicEnvironmentClockSource.cpp, строка 7 · function

```
void IMusicEnvironmentClockSource::GetCurrentBarBeat(float & Bar,float & BeatInBar)
```

AST · строки 7–12

```
9 Объявляет — FMusicalTime MusicalTime = GetPositionMusicalTime();
10 Записывает в Bar значение MusicalTime.FractionalBar()
11 Записывает в BeatInBar значение MusicalTime.FractionalBeatInBar()
```

<a id="sym-698790"></a>

## IMusicEnvironmentMetronome::SetMusicMap

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicEnvironmentMetronome.cpp, строка 8 · function

```
void IMusicEnvironmentMetronome::SetMusicMap(UFrameBasedMusicMap * InMusicMap)
```

AST · строки 8–12

```
10 Записывает в MusicMap значение TStrongObjectPtr<UFrameBasedMusicMap>(InMusicMap)
11 Вызывает OnMusicMapSet()
```

<a id="sym-698791"></a>

## IMusicEnvironmentMetronome::SetTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicEnvironmentMetronome.cpp, строка 14 · function

```
bool IMusicEnvironmentMetronome::SetTempo(const float Bpm)
```

AST · строки 14–21

```
16 Если (MusicMap.IsValid() && !MusicMap->IsSimple())
18   Возвращает false
20 Возвращает OnSetTempo(Bpm)
```

<a id="sym-698792"></a>

## IMusicEnvironmentMetronome::SetSpeed

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicEnvironmentMetronome.cpp, строка 23 · function

```
void IMusicEnvironmentMetronome::SetSpeed(float Speed)
```

Передаёт управление OnSetSpeed с аргументами Speed. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает OnSetSpeed(Speed)
```

<a id="sym-698793"></a>

## IMusicEnvironmentMetronome::SetVolume

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicEnvironmentMetronome.cpp, строка 28 · function

```
void IMusicEnvironmentMetronome::SetVolume(float InVolume)
```

Передаёт управление OnSetVolume с аргументами InVolume. Сам вызов записан как отдельная инструкция.

AST · строки 28–31

```
30 Вызывает OnSetVolume(InVolume)
```

<a id="sym-698794"></a>

## IMusicEnvironmentMetronome::SetMuted

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicEnvironmentMetronome.cpp, строка 33 · function

```
void IMusicEnvironmentMetronome::SetMuted(bool bInMuted)
```

Передаёт управление OnSetMuted с аргументами bInMuted. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает OnSetMuted(bInMuted)
```

<a id="sym-698795"></a>

## IMPLEMENT_MODULE

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicEnvironmentModule.cpp, строка 7 · prototype

```
IMPLEMENT_MODULE(FMusicEnvironmentModule,MusicEnvironment)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-698796"></a>

## DEFINE_LOG_CATEGORY

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicEnvironmentSubsystem.cpp, строка 12 · prototype

```
DEFINE_LOG_CATEGORY(LogMusicEnvironment)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-698797"></a>

## UMusicEnvironmentSubsystem::Get

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicEnvironmentSubsystem.cpp, строка 14 · function

```
UMusicEnvironmentSubsystem & UMusicEnvironmentSubsystem::Get()
```

Границы Ctags · строки 14–17

```
16 Возвращает *GEngine->GetEngineSubsystem< UMusicEnvironmentSubsystem>()
```

<a id="sym-698798"></a>

## UMusicEnvironmentSubsystem::GetClockSourceManager

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicEnvironmentSubsystem.cpp, строка 19 · function

```
UMusicClockSourceManager * UMusicEnvironmentSubsystem::GetClockSourceManager()
```

AST · строки 19–26

```
21 Если (!ClockSourceManager)
23   Записывает в ClockSourceManager значение NewObject<UMusicClockSourceManager>(this)
25 Возвращает ClockSourceManager
```

<a id="sym-698799"></a>

## UMusicEnvironmentSubsystem::SetMetronomeClass

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicEnvironmentSubsystem.cpp, строка 28 · function

```
bool UMusicEnvironmentSubsystem::SetMetronomeClass(const UClass * InMetronomeType)
```

AST · строки 28–36

```
30 Если (!InMetronomeType->ImplementsInterface(UMusicEnvironmentMetronome::StaticClass()))
32   Возвращает false
34 Записывает в MetronomeType значение InMetronomeType
35 Возвращает true
```

<a id="sym-698800"></a>

## UMusicEnvironmentSubsystem::CanSpawnMetronome

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicEnvironmentSubsystem.cpp, строка 38 · function

```
bool UMusicEnvironmentSubsystem::CanSpawnMetronome() const
```

Возвращает результат MetronomeType.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–41

```
40 Возвращает MetronomeType.IsValid()
```

<a id="sym-698801"></a>

## UMusicEnvironmentSubsystem::SpawnMetronome

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicEnvironmentSubsystem.cpp, строка 43 · function

```
TScriptInterface<IMusicEnvironmentMetronome> UMusicEnvironmentSubsystem::SpawnMetronome(UObject * Outer,FName Name)
```

AST · строки 43–50

```
45 Если (!MetronomeType.IsValid())
47   Возвращает nullptr
49 Возвращает TScriptInterface<IMusicEnvironmentMetronome>(NewObject<UObject>(Outer, MetronomeType.Get(), MakeUniqueObjectName(Outer, MetronomeType.Get(), Name), RF_Transient))
```

<a id="sym-698802"></a>

## IMusicHandle::Stop

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicTypes/MusicHandle.cpp, строка 9 · function

```
void IMusicHandle::Stop()
```

AST · строки 9–14

```
11 Вызывает RelinquishGlobalMusicClockAuthority()
12 Вызывает UnregisterAsTaggedClock()
13 Вызывает Stop_Internal()
```

<a id="sym-698803"></a>

## IMusicHandle::Kill

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicTypes/MusicHandle.cpp, строка 16 · function

```
void IMusicHandle::Kill()
```

AST · строки 16–21

```
18 Вызывает RelinquishGlobalMusicClockAuthority()
19 Вызывает UnregisterAsTaggedClock()
20 Вызывает Kill_Internal()
```

<a id="sym-698804"></a>

## IMusicHandle::BranchOnTransportState

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicTypes/MusicHandle.cpp, строка 23 · function

```
void IMusicHandle::BranchOnTransportState(EMusicHanldeTransportState & Branches) const
```

AST · строки 23–26

```
25 Записывает в Branches значение GetTransportState()
```

<a id="sym-698805"></a>

## IMusicHandle::GetCurrentBarBeat

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicTypes/MusicHandle.cpp, строка 28 · function

```
void IMusicHandle::GetCurrentBarBeat(float & Bar,float & BeatInBar,EMusicHanldeClockValidity & Branches)
```

AST · строки 28–42

```
30 Объявляет — TScriptInterface<IMusicEnvironmentClockSource> MusicClockSource = GetMusicClockSource();
31 Если (MusicClockSource)
33   Вызывает MusicClockSource->GetCurrentBarBeat(Bar, BeatInBar)
34   Записывает в Branches значение EMusicHanldeClockValidity::ClockValid
36 Иначе
38   Записывает в Bar значение 0.0f
39   Записывает в BeatInBar значение 0.0f
40   Записывает в Branches значение EMusicHanldeClockValidity::ClockInvalid
```

<a id="sym-698806"></a>

## IMusicHandle::BecomeGlobalMusicClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicTypes/MusicHandle.cpp, строка 44 · function

```
void IMusicHandle::BecomeGlobalMusicClockAuthority()
```

AST · строки 44–48

```
46 Вызывает UMusicEnvironmentSubsystem::Get().GetClockSourceManager()->PushGlobalMusicClockAuthority(GetMusicClockSource())
47 Записывает в IsOnGlobalClockAuthorityStack значение true
```

<a id="sym-698807"></a>

## IMusicHandle::RelinquishGlobalMusicClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicTypes/MusicHandle.cpp, строка 50 · function

```
void IMusicHandle::RelinquishGlobalMusicClockAuthority()
```

AST · строки 50–57

```
52 Если (IsOnGlobalClockAuthorityStack)
54   Вызывает UMusicEnvironmentSubsystem::Get().GetClockSourceManager()->RemoveGlobalClockAuthority(GetMusicClockSource())
55   Записывает в IsOnGlobalClockAuthorityStack значение false
```

<a id="sym-698808"></a>

## IMusicHandle::RegisterAsTaggedClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicTypes/MusicHandle.cpp, строка 59 · function

```
void IMusicHandle::RegisterAsTaggedClock(const FGameplayTag & RegisterAsTagged)
```

AST · строки 59–66

```
61 Если (RegisterAsTagged.IsValid())
63   Вызывает UMusicEnvironmentSubsystem::Get().GetClockSourceManager()->AddTaggedClock(RegisterAsTagged, GetMusicClockSource())
64   Вызывает RegisteredToTags.AddTag(RegisterAsTagged)
```

<a id="sym-698809"></a>

## IMusicHandle::UnregisterAsTaggedClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicTypes/MusicHandle.cpp, строка 68 · function

```
void IMusicHandle::UnregisterAsTaggedClock(const FGameplayTag & RegisterAsTagged)
```

AST · строки 68–81

```
70 Если (!RegisterAsTagged.IsValid())
73   Вызывает UMusicEnvironmentSubsystem::Get().GetClockSourceManager()->RemoveTaggedClock(GetMusicClockSource())
74   Вызывает RegisteredToTags.Reset()
76 Иначе
76   Если (RegisteredToTags.HasTag(RegisterAsTagged))
78     Вызывает UMusicEnvironmentSubsystem::Get().GetClockSourceManager()->RemoveClockWithTag(RegisterAsTagged)
79     Вызывает RegisteredToTags.RemoveTag(RegisterAsTagged)
```

<a id="sym-698810"></a>

## UMusicHandleBlueprintHelpers::BranchOnTransportState

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicTypes/MusicHandle.cpp, строка 83 · function

```
void UMusicHandleBlueprintHelpers::BranchOnTransportState(TScriptInterface<IMusicHandle> Handle,EMusicHanldeTransportState & Branches)
```

AST · строки 83–86

```
85 Записывает в Branches значение UMusicHandleBlueprintHelpers::GetTransportState(Handle)
```

<a id="sym-698811"></a>

## UMusicHandleBlueprintHelpers::GetTransportState

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicTypes/MusicHandle.cpp, строка 88 · function

```
EMusicHanldeTransportState UMusicHandleBlueprintHelpers::GetTransportState(TScriptInterface<IMusicHandle> Handle)
```

AST · строки 88–95

```
90 Если (!Handle)
92   Возвращает EMusicHanldeTransportState::Stale
94 Возвращает Handle->GetTransportState()
```

<a id="sym-698812"></a>

## IMusicalAsset::PrepareToPlay

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicTypes/MusicalAsset.cpp, строка 9 · function

```
TScriptInterface<IMusicHandle> IMusicalAsset::PrepareToPlay(UObject * PlaybackContext,UAudioComponent * OnComponent,float FromSeconds,bool BecomeAuthoritativeClock,const FGameplayTag RegisterAsTaggedClock,bool IsAudition)
```

AST · строки 9–26

```
12 Объявляет — TScriptInterface<IMusicHandle> Handle = PrepareToPlay_Internal(PlaybackContext, OnComponent, FromSeconds, IsAudition);
13 Если (Handle)
15   Если (BecomeAuthoritativeClock)
17     Вызывает Handle->BecomeGlobalMusicClockAuthority()
20   Если (RegisterAsTaggedClock.IsValid())
22     Вызывает Handle->RegisterAsTaggedClock(RegisterAsTaggedClock)
25 Возвращает Handle
```

<a id="sym-698813"></a>

## IMusicalAsset::Play

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Private/MusicTypes/MusicalAsset.cpp, строка 28 · function

```
TScriptInterface<IMusicHandle> IMusicalAsset::Play(UObject * PlaybackContext,UAudioComponent * OnComponent,float FromSeconds,bool BecomeAuthoritativeClock,const FGameplayTag RegisterAsTaggedClock,bool IsAudition)
```

AST · строки 28–45

```
31 Объявляет — TScriptInterface<IMusicHandle> Handle = Play_Internal(PlaybackContext, OnComponent, FromSeconds, IsAudition);
32 Если (Handle)
34   Если (BecomeAuthoritativeClock)
36     Вызывает Handle->BecomeGlobalMusicClockAuthority()
39   Если (RegisterAsTaggedClock.IsValid())
41     Вызывает Handle->RegisterAsTaggedClock(RegisterAsTaggedClock)
44 Возвращает Handle
```

<a id="sym-698814"></a>

## FrameBasedMusicMap::GetQuantizationName

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 51 · prototype

```
FText FrameBasedMusicMap::GetQuantizationName(int32 Quantization)
```

[Разбор связанной реализации](symbols-0699.md#sym-698696)

<a id="sym-698815"></a>

## FrameBasedMusicMap::QuantiazationIntervalToQuartz

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 52 · prototype

```
EQuartzCommandQuantization FrameBasedMusicMap::QuantiazationIntervalToQuartz(int32 Quantization)
```

[Разбор связанной реализации](symbols-0699.md#sym-698697)

<a id="sym-698816"></a>

## FGridInterval::FGridInterval

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 72 · function

```
FGridInterval::FGridInterval(double InIntervalStartTime,int32 InIntervalTick,FMusicalTime InMusicalTime)
```

AST · строки 72–77

```
74 Записывает в IntervalStartTime значение InIntervalStartTime
75 Записывает в IntervalTick значение InIntervalTick
76 Записывает в MusicalTime значение InMusicalTime
```

<a id="sym-698817"></a>

## FFrameBasedTempoPoint::FFrameBasedTempoPoint

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 92 · function

```
FFrameBasedTempoPoint::FFrameBasedTempoPoint()
```

AST · строки 92–93

```
93 Пустое тело функции.
```

<a id="sym-698818"></a>

## FFrameBasedTempoPoint::FFrameBasedTempoPoint

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 95 · function

```
FFrameBasedTempoPoint::FFrameBasedTempoPoint(float InBpm,int32 InTick,float InAtMillisecond)
```

AST · строки 95–100

```
96 Инициализирует — : OnTick(InTick) , OnMs(InAtMillisecond)
99 Вызывает SetBpm(InBpm)
```

<a id="sym-698819"></a>

## FFrameBasedTempoPoint::SetBpm

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 102 · function

```
void FFrameBasedTempoPoint::SetBpm(float InBpm)
```

AST · строки 102–105

```
104 Записывает в MicrosecondsPerQuarterNote значение InBpm >= 0.0f ? static_cast<int32>(60000000.0f / InBpm) : 0
```

<a id="sym-698820"></a>

## FFrameBasedTempoPoint::IsNearlyEqual

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 107 · function

```
bool FFrameBasedTempoPoint::IsNearlyEqual(const FFrameBasedTempoPoint & Other,float MsTolerance=UE_SMALL_NUMBER) const
```

AST · строки 107–112

```
109 Возвращает OnTick == Other.OnTick && MicrosecondsPerQuarterNote == Other.MicrosecondsPerQuarterNote && FMath::IsNearlyEqual(OnMs, Other.OnMs, MsTolerance)
```

<a id="sym-698821"></a>

## FFrameBasedTempoPoint::Bpm

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 121 · function

```
float FFrameBasedTempoPoint::Bpm() const
```

AST · строки 121–124

```
123 Возвращает MicrosecondsPerQuarterNote == 0 ? 0 : 60000000.0f / static_cast<float>(MicrosecondsPerQuarterNote)
```

<a id="sym-698822"></a>

## FFrameBasedTempoPoint::MsToTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 126 · function

```
int32 FFrameBasedTempoPoint::MsToTick(float Ms) const
```

AST · строки 126–137

```
128 Если (Ms == 0.0f)
130   Возвращает 0
133 Возвращает FMath::RoundToInt32(static_cast<double>(OnTick) + static_cast<double>(Ms - OnMs) * 1000.0 / static_cast<double>(MicrosecondsPerQuarterNote) * static_cast<double>(MusicalTime::TicksPerQuarterNote))
```

<a id="sym-698823"></a>

## FFrameBasedTempoPoint::SecondsToTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 139 · function

```
int32 FFrameBasedTempoPoint::SecondsToTick(double Second) const
```

AST · строки 139–142

```
141 Возвращает MsToTick(static_cast<float>(Second * 1000.0))
```

<a id="sym-698824"></a>

## FFrameBasedTempoPoint::TickToSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 144 · function

```
double FFrameBasedTempoPoint::TickToSeconds(int32 Tick) const
```

AST · строки 144–147

```
146 Возвращает static_cast<double>(TickToMs(Tick))/1000.0
```

<a id="sym-698825"></a>

## FFrameBasedTempoPoint::TickToMs

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 149 · function

```
float FFrameBasedTempoPoint::TickToMs(int32 Tick) const
```

AST · строки 149–158

```
151 Если (Tick == 0)
153   Возвращает 0.0f
155 Объявляет — float MsPerTick = static_cast<float>(MicrosecondsPerQuarterNote) / (static_cast<float>(MusicalTime::TicksPerQuarterNote) * 1000.0f);
156 Объявляет — float DeltaTick = static_cast<float>(Tick - OnTick);
157 Возвращает OnMs + (DeltaTick * MsPerTick)
```

<a id="sym-698826"></a>

## FFrameBasedTempoPoint::Equals

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 160 · function

```
bool FFrameBasedTempoPoint::Equals(const TArray<FFrameBasedTempoPoint> & A,const TArray<FFrameBasedTempoPoint> & B)
```

AST · строки 160–176

```
162 Если (A.Num() != B.Num())
164   Возвращает false
167 Цикл — for (int32 Idx = 0; Idx < A.Num(); ++Idx)
169   Если (!A[Idx].IsNearlyEqual(B[Idx]))
171     Возвращает false
175 Возвращает true
```

<a id="sym-698827"></a>

## FFrameBasedTimeSignature::FFrameBasedTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 184 · function

```
FFrameBasedTimeSignature::FFrameBasedTimeSignature()
```

AST · строки 184–185

```
185 Пустое тело функции.
```

<a id="sym-698828"></a>

## FFrameBasedTimeSignature::FFrameBasedTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 186 · function

```
FFrameBasedTimeSignature::FFrameBasedTimeSignature(int32 InNumerator,int32 InDenominator)
```

AST · строки 186–189

```
187 Инициализирует — : Numerator(static_cast<int16>(InNumerator)) , Denominator(static_cast<int16>(InDenominator))
189 Пустое тело функции.
```

<a id="sym-698829"></a>

## FFrameBasedTimeSignature::operator ==

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 196 · function

```
bool FFrameBasedTimeSignature::operator ==(const FFrameBasedTimeSignature & Other) const
```

AST · строки 196–199

```
198 Возвращает Numerator == Other.Numerator && Denominator == Other.Denominator
```

<a id="sym-698830"></a>

## FFrameBasedTimeSignature::operator !=

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 201 · function

```
bool FFrameBasedTimeSignature::operator !=(const FFrameBasedTimeSignature & Other) const
```

AST · строки 201–204

```
203 Возвращает Numerator != Other.Numerator || Denominator != Other.Denominator
```

<a id="sym-698831"></a>

## FFrameBasedTimeSignaturePoint::FFrameBasedTimeSignaturePoint

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 212 · function

```
FFrameBasedTimeSignaturePoint::FFrameBasedTimeSignaturePoint()
```

AST · строки 212–213

```
213 Пустое тело функции.
```

<a id="sym-698832"></a>

## FFrameBasedTimeSignaturePoint::FFrameBasedTimeSignaturePoint

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 215 · function

```
FFrameBasedTimeSignaturePoint::FFrameBasedTimeSignaturePoint(const FFrameBasedTimeSignature & InTimeSignature,int32 InOnBar,int32 InOnTick,double InOnFrame)
```

AST · строки 215–221

```
216 Инициализирует — : TimeSignature(InTimeSignature) , OnBar(InOnBar) , OnTick(InOnTick) , OnFrame(InOnFrame)
220 Пустое тело функции.
```

<a id="sym-698833"></a>

## FFrameBasedTimeSignaturePoint::IsNearlyEqual

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 223 · function

```
bool FFrameBasedTimeSignaturePoint::IsNearlyEqual(const FFrameBasedTimeSignaturePoint & Other,double FrameTolerance=UE_DOUBLE_SMALL_NUMBER) const
```

AST · строки 223–229

```
225 Возвращает OnTick == Other.OnTick && OnBar == Other.OnBar && TimeSignature == Other.TimeSignature && FMath::IsNearlyEqual(OnFrame, Other.OnFrame, FrameTolerance)
```

<a id="sym-698834"></a>

## FFrameBasedTimeSignaturePoint::TicksPerBeat

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 240 · function

```
int32 FFrameBasedTimeSignaturePoint::TicksPerBeat() const
```

AST · строки 240–243

```
242 Возвращает MusicalTime::TicksPerQuarterNote * 4 / TimeSignature.Denominator
```

<a id="sym-698835"></a>

## FFrameBasedTimeSignaturePoint::TicksPerBar

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 245 · function

```
int32 FFrameBasedTimeSignaturePoint::TicksPerBar() const
```

AST · строки 245–248

```
247 Возвращает TicksPerBeat() * TimeSignature.Numerator
```

<a id="sym-698836"></a>

## FFrameBasedTimeSignaturePoint::TickToMusicalTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 250 · function

```
FMusicalTime FFrameBasedTimeSignaturePoint::TickToMusicalTime(int32 InTick) const
```

AST · строки 250–271

```
252 Объявляет — FMusicalTime Result(0, 0, TicksPerBar(), TicksPerBeat());
253 Объявляет — int32 TicksPast = InTick - OnTick;
254 Объявляет — int32 BarsPassed = TicksPast / TicksPerBar();
255 Если (TicksPast >= 0)
257   Записывает в Result.Bar значение OnBar + BarsPassed
258   Записывает в Result.TickInBar значение TicksPast - (BarsPassed * TicksPerBar())
260 Иначе
262   Записывает в Result.Bar значение OnBar + BarsPassed
263   Объявляет — int32 TicksRemainder = FMath::Abs(TicksPast) % TicksPerBar();
264   Если (TicksRemainder > 0)
266     Операция — Result.Bar--
267     Записывает в Result.TickInBar значение TicksPerBar() - TicksRemainder
270 Возвращает Result
```

<a id="sym-698837"></a>

## FFrameBasedTimeSignaturePoint::MusicalTimeToTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 273 · function

```
int32 FFrameBasedTimeSignaturePoint::MusicalTimeToTick(const FMusicalTime & MusicalTime) const
```

AST · строки 273–277

```
275 Объявляет — int32 BarDelta = MusicalTime.Bar - OnBar;
276 Возвращает OnTick + (BarDelta * MusicalTime.TicksPerBar) + MusicalTime.TickInBar
```

<a id="sym-698838"></a>

## FFrameBasedTimeSignaturePoint::BarToTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 279 · function

```
int32 FFrameBasedTimeSignaturePoint::BarToTick(int32 Bar) const
```

AST · строки 279–283

```
281 Объявляет — int32 BarDelta = Bar - OnBar;
282 Возвращает OnTick + (BarDelta * TicksPerBar())
```

<a id="sym-698839"></a>

## FFrameBasedTimeSignaturePoint::BarBeatToTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 285 · function

```
int32 FFrameBasedTimeSignaturePoint::BarBeatToTick(int32 Bar,float Beat) const
```

AST · строки 285–290

```
287 Объявляет — int32 BarDelta = Bar - OnBar;
288 Объявляет — float TicksIntoBar = Beat * static_cast<float>(TicksPerBeat());
289 Возвращает OnTick + (BarDelta * TicksPerBar()) + FMath::RoundToInt32(TicksIntoBar)
```

<a id="sym-698840"></a>

## FFrameBasedTimeSignaturePoint::Equals

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 292 · function

```
bool FFrameBasedTimeSignaturePoint::Equals(const TArray<FFrameBasedTimeSignaturePoint> & A,const TArray<FFrameBasedTimeSignaturePoint> & B)
```

AST · строки 292–308

```
294 Если (A.Num() != B.Num())
296   Возвращает false
299 Цикл — for (int32 Idx = 0; Idx < A.Num(); ++Idx)
301   Если (A[Idx].IsNearlyEqual(B[Idx]))
303     Возвращает false
307 Возвращает true
```

<a id="sym-698841"></a>

## UFrameBasedMusicMap::UFrameBasedMusicMap

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 332 · function

```
UFrameBasedMusicMap::UFrameBasedMusicMap()
```

AST · строки 332–334

```
333 Инициализирует — : FrameResolution(0,0)
334 Пустое тело функции.
```

<a id="sym-698842"></a>

## UFrameBasedMusicMap::UFrameBasedMusicMap

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 336 · function

```
UFrameBasedMusicMap::UFrameBasedMusicMap(const FFrameRate & InFrameResolution)
```

AST · строки 336–340

```
337 Инициализирует — : FrameResolution(InFrameResolution)
338 Пустое тело функции.
```

<a id="sym-698843"></a>

## UFrameBasedMusicMap::UFrameBasedMusicMap

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 342 · function

```
UFrameBasedMusicMap::UFrameBasedMusicMap(const FFrameRate & InFrameResolution,float InBpm,const FFrameBasedTimeSignature & TimeSignature)
```

AST · строки 342–347

```
343 Инициализирует — : FrameResolution(InFrameResolution)
345 Вызывает TempoMap.Add(FFrameBasedTempoPoint(InBpm, 0, 0.0f))
346 Вызывает BarMap.Add(FFrameBasedTimeSignaturePoint(TimeSignature, 0, 0, 0.0))
```

<a id="sym-698844"></a>

## UFrameBasedMusicMap::SetFrameResolution

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 349 · prototype

```
UE_API void UFrameBasedMusicMap::SetFrameResolution(const FFrameRate & NewFrameResolution)
```

[Разбор связанной реализации](symbols-0699.md#sym-698698)

<a id="sym-698845"></a>

## UFrameBasedMusicMap::Init

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 351 · prototype

```
UE_API void UFrameBasedMusicMap::Init(float InBpm,const FFrameBasedTimeSignature & InTimeSignature)
```

[Разбор связанной реализации](symbols-0699.md#sym-698699)

<a id="sym-698846"></a>

## UFrameBasedMusicMap::SetInitialTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 353 · prototype

```
UE_API void UFrameBasedMusicMap::SetInitialTempo(float Bpm)
```

[Разбор связанной реализации](symbols-0699.md#sym-698700)

<a id="sym-698847"></a>

## UFrameBasedMusicMap::GetInitialTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 354 · prototype

```
UE_API float UFrameBasedMusicMap::GetInitialTempo() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698701)

<a id="sym-698848"></a>

## UFrameBasedMusicMap::SetInitialTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 355 · prototype

```
UE_API void UFrameBasedMusicMap::SetInitialTimeSignature(const FFrameBasedTimeSignature & TimeSignature)
```

[Разбор связанной реализации](symbols-0699.md#sym-698702)

<a id="sym-698849"></a>

## UFrameBasedMusicMap::GetInitialTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 356 · prototype

```
UE_API FFrameBasedTimeSignature UFrameBasedMusicMap::GetInitialTimeSignature() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698703)

<a id="sym-698850"></a>

## UFrameBasedMusicMap::Clear

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 358 · function

```
void UFrameBasedMusicMap::Clear()
```

AST · строки 358–362

```
360 Вызывает TempoMap.Empty()
361 Вызывает BarMap.Empty()
```

<a id="sym-698851"></a>

## UFrameBasedMusicMap::IsEmpty

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 364 · function

```
bool UFrameBasedMusicMap::IsEmpty() const
```

AST · строки 364–364

```
364 Возвращает TempoMap.IsEmpty() || BarMap.IsEmpty()
```

<a id="sym-698852"></a>

## UFrameBasedMusicMap::IsSimple

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 365 · function

```
bool UFrameBasedMusicMap::IsSimple() const
```

AST · строки 365–365

```
365 Возвращает TempoMap.Num() == 1 && BarMap.Num() == 1
```

<a id="sym-698853"></a>

## UFrameBasedMusicMap::GetFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 367 · prototype

```
UE_API double UFrameBasedMusicMap::GetFrame(const FMusicalTime & MusicalTime) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698704)

<a id="sym-698854"></a>

## UFrameBasedMusicMap::GetFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 368 · prototype

```
UE_API double UFrameBasedMusicMap::GetFrame(int32 AtBar) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698705)

<a id="sym-698855"></a>

## UFrameBasedMusicMap::GetFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 369 · prototype

```
UE_API FFrameTime UFrameBasedMusicMap::GetFrameTime(const FMusicalTime & MusicalTime) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698706)

<a id="sym-698856"></a>

## UFrameBasedMusicMap::GetFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 370 · prototype

```
UE_API FFrameTime UFrameBasedMusicMap::GetFrameTime(int32 AtBar,float AtBeat) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698707)

<a id="sym-698857"></a>

## UFrameBasedMusicMap::GetFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 371 · prototype

```
UE_API FFrameTime UFrameBasedMusicMap::GetFrameTime(double FractionalBar) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698708)

<a id="sym-698858"></a>

## UFrameBasedMusicMap::GetFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 372 · prototype

```
UE_API FFrameTime UFrameBasedMusicMap::GetFrameTime(int32 AtTick) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698709)

<a id="sym-698859"></a>

## UFrameBasedMusicMap::GetSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 374 · prototype

```
UE_API double UFrameBasedMusicMap::GetSeconds(const FMusicalTime & MusicalTime) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698710)

<a id="sym-698860"></a>

## UFrameBasedMusicMap::GetSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 375 · prototype

```
UE_API double UFrameBasedMusicMap::GetSeconds(int32 AtBar,float AtBeat=0.0f) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698711)

<a id="sym-698861"></a>

## UFrameBasedMusicMap::MakeBarBeatStringForFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 377 · prototype

```
UE_API FString UFrameBasedMusicMap::MakeBarBeatStringForFrame(double DecimalFrame,FrameBasedMusicMap::EBarBeatFormat BarBeatFormat) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698712)

<a id="sym-698862"></a>

## UFrameBasedMusicMap::MakeBarBeatStringForFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 378 · prototype

```
UE_API FString UFrameBasedMusicMap::MakeBarBeatStringForFrameTime(const FFrameTime & Frame,FrameBasedMusicMap::EBarBeatFormat BarBeatFormat) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698713)

<a id="sym-698863"></a>

## UFrameBasedMusicMap::MakeBarBeatStringForMusicalTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 379 · prototype

```
UE_API FString UFrameBasedMusicMap::MakeBarBeatStringForMusicalTime(const FMusicalTime & MusicalTime,FrameBasedMusicMap::EBarBeatFormat BarBeatFormat) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698714)

<a id="sym-698864"></a>

## UFrameBasedMusicMap::MakeBarBeatStringForSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 380 · prototype

```
UE_API FString UFrameBasedMusicMap::MakeBarBeatStringForSeconds(double Seconds,FrameBasedMusicMap::EBarBeatFormat BarBeatFormat) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698715)

<a id="sym-698865"></a>

## UFrameBasedMusicMap::GetMusicalTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 382 · prototype

```
UE_API FMusicalTime UFrameBasedMusicMap::GetMusicalTime(int32 Tick) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698762)

<a id="sym-698866"></a>

## UFrameBasedMusicMap::GetMusicalTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 383 · prototype

```
UE_API FMusicalTime UFrameBasedMusicMap::GetMusicalTime(const FFrameTime & FrameTime) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698763)

<a id="sym-698867"></a>

## UFrameBasedMusicMap::GetTempoForFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 385 · prototype

```
UE_API float UFrameBasedMusicMap::GetTempoForFrame(double DecimalFrame) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698716)

<a id="sym-698868"></a>

## UFrameBasedMusicMap::GetTempoForFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 386 · prototype

```
UE_API float UFrameBasedMusicMap::GetTempoForFrameTime(const FFrameTime & FrameTime) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698717)

<a id="sym-698869"></a>

## UFrameBasedMusicMap::GetTempoForSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 387 · prototype

```
UE_API float UFrameBasedMusicMap::GetTempoForSeconds(double Seconds) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698718)

<a id="sym-698870"></a>

## UFrameBasedMusicMap::GetTimeSignatureForFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 389 · prototype

```
UE_API FFrameBasedTimeSignature UFrameBasedMusicMap::GetTimeSignatureForFrame(double DecimalFrame) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698719)

<a id="sym-698871"></a>

## UFrameBasedMusicMap::GetTimeSignatureForFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 390 · prototype

```
UE_API FFrameBasedTimeSignature UFrameBasedMusicMap::GetTimeSignatureForFrameTime(const FFrameTime & FrameTime) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698720)

<a id="sym-698872"></a>

## UFrameBasedMusicMap::GetTimeSignatureForSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 391 · prototype

```
UE_API FFrameBasedTimeSignature UFrameBasedMusicMap::GetTimeSignatureForSeconds(double Seconds) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698721)

<a id="sym-698873"></a>

## UFrameBasedMusicMap::GetBeatsInBar

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 392 · prototype

```
UE_API int32 UFrameBasedMusicMap::GetBeatsInBar(int32 Bar) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698722)

<a id="sym-698874"></a>

## UFrameBasedMusicMap::GetTicksInBar

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 393 · prototype

```
UE_API int32 UFrameBasedMusicMap::GetTicksInBar(int32 Bar) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698723)

<a id="sym-698875"></a>

## UFrameBasedMusicMap::RemapFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 395 · prototype

```
UE_API FFrameTime UFrameBasedMusicMap::RemapFrameTime(FFrameTime SourceTime,const UFrameBasedMusicMap * OldMap) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698738)

<a id="sym-698876"></a>

## UFrameBasedMusicMap::BarsToMusicalTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 397 · prototype

```
UE_API FMusicalTime UFrameBasedMusicMap::BarsToMusicalTime(double BarsFromStart) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698739)

<a id="sym-698877"></a>

## UFrameBasedMusicMap::Quantize

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 405 · prototype

```
UE_API FMusicalTime UFrameBasedMusicMap::Quantize(const FMusicalTime & MusicalTime,int32 QuantizationInterval,EQuantizeDirection Direction=EQuantizeDirection::Nearest) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698740)

<a id="sym-698878"></a>

## UFrameBasedMusicMap::QuantizeToTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 406 · prototype

```
UE_API int32 UFrameBasedMusicMap::QuantizeToTick(const FMusicalTime & MusicalTime,int32 QuantizationInterval,EQuantizeDirection Direction=EQuantizeDirection::Nearest) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698741)

<a id="sym-698879"></a>

## UFrameBasedMusicMap::Add

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 426 · prototype

```
UE_API FMusicalTime UFrameBasedMusicMap::Add(const FMusicalTime & MusicalTime,int32 QuantizationInterval) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698742)

Комментарий исходника

```
FMusicalTime Add(const FMusicalTime& MusicalTime, int32 QuantizationInterval) const;

Increment the supplied MusicalTime by the specified QuantizationInterval. 
NOTE: This does NOT quantize anything. QuantizationInterval is just used 
as a convenient way to specify a musical subdivision. You can use any of the 
TripletQuantizationTicks, WholeQuantizationTicks, or DottedQuantizationTicks
enum values. AND... you can negate them to go back in time.

@param MusicalTime			Time to be added to

@param QuantizationInterval	One of the values from...
                              TripletQuantizationTicks
							WholeQuantizationTicks
							DottedQuantizationTicks
```

<a id="sym-698880"></a>

## UFrameBasedMusicMap::AddTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 444 · prototype

```
UE_API void UFrameBasedMusicMap::AddTimeSignature(int32 AtTick,int32 AtBar,int16 Numerator,int16 Denominator)
```

[Разбор связанной реализации](symbols-0699.md#sym-698743)

Комментарий исходника

```
Appends a time signature change to the end of the Bar Map.
Ensures that this time signature change's tick is after the last one in the map

@param AtTick
@param AtBar
@param Numerator
@param Denominator
```

<a id="sym-698881"></a>

## UFrameBasedMusicMap::AddTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 454 · prototype

```
UE_API void UFrameBasedMusicMap::AddTempo(int32 AtTick,float AtMs,float Bpm)
```

[Разбор связанной реализации](symbols-0699.md#sym-698744)

Комментарий исходника

```
Appends a tempo change to the end of the
Ensures that this tempo change's tick is after the last one in the map

@param AtTick
@param AtMs
@param Bpm
```

<a id="sym-698882"></a>

## UFrameBasedMusicMap::InsertTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 468 · prototype

```
UE_API void UFrameBasedMusicMap::InsertTimeSignature(int32 AtBar,int16 Numerator,int16 Denominator)
```

[Разбор связанной реализации](symbols-0699.md#sym-698745)

Комментарий исходника

```
Inserts a Time Signature change at the specified Bar, avoiding duplicates as needed.
Time Signature changes after this point will recalculate their ticks and frame times
to happen on the new bar lines based on the inserted time signature change

This will not insert a time signature change if the same change already exists immediately before this one being inserted
If there is the same time signature change immediately after this one being inserted, it will be removed.

@param AtBar
@param Numerator
@param Denominator
```

<a id="sym-698883"></a>

## UFrameBasedMusicMap::InsertTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 481 · prototype

```
UE_API void UFrameBasedMusicMap::InsertTempo(int32 AtTick,float Bpm)
```

[Разбор связанной реализации](symbols-0699.md#sym-698747)

Комментарий исходника

```
Inserts a Tempo Change at the specified tick, avoiding duplicates as needed.
Time signature and tempo changes after this point will recalculate their frame times and ms respectively
based on the new tempo change

This will not insert a tempo change if the same change already exits immediately before
If the same tempo change exists immediately after this one being inserted, it will be removed

@param AtTick
@param Bpm
```

<a id="sym-698884"></a>

## UFrameBasedMusicMap::InsertTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 494 · prototype

```
UE_API void UFrameBasedMusicMap::InsertTimeSignature(FMusicalTime AtMusicalTime,const FFrameBasedTimeSignature & TimeSignature)
```

[Разбор связанной реализации](symbols-0699.md#sym-698750)

Комментарий исходника

```
Inserts a Time Signature change at the specified Bar of the Musical Time (ignoring beats), avoiding duplicates as needed.
Time Signature changes after this point will recalculate their ticks and frame times
to happen on the new bar lines based on the inserted time signature change

This will not insert a time signature change if the same change already exists immediately before this one being inserted
If there is the same time signature change immediately after this one being inserted, it will be removed.

@param AtMusicalTime
@param TimeSignature
```

<a id="sym-698885"></a>

## UFrameBasedMusicMap::InsertTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 507 · prototype

```
UE_API void UFrameBasedMusicMap::InsertTempo(FMusicalTime AtMusicalTime,float Bpm)
```

[Разбор связанной реализации](symbols-0699.md#sym-698749)

Комментарий исходника

```
Inserts a Tempo Change at the specified MusicalTime, avoiding duplicates as needed.
Time signature and tempo changes after this point will recalculate their frame times and ms respectively
based on the new tempo change

This will not insert a tempo change if the same change already exits immediately before
If the same tempo change exists immediately after this one being inserted, it will be removed

@param AtMusicalTime
@param Bpm
```

<a id="sym-698886"></a>

## UFrameBasedMusicMap::RemoveTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 517 · prototype

```
UE_API bool UFrameBasedMusicMap::RemoveTimeSignature(int32 AtBar)
```

[Разбор связанной реализации](symbols-0699.md#sym-698751)

Комментарий исходника

```
Removes the time signature change at the specified bar, if it exists
Time Signature changes after this point will recalculate their ticks and frame times
to happen on the new bar lines based on the inserted time signature change

@param AtBar
@return true if a time signature change was removed
```

<a id="sym-698887"></a>

## UFrameBasedMusicMap::RemoveTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 527 · prototype

```
UE_API bool UFrameBasedMusicMap::RemoveTempo(int32 AtTick)
```

[Разбор связанной реализации](symbols-0699.md#sym-698752)

Комментарий исходника

```
Removes the tempo change at the specified tick, if it exists
Time signature and tempo changes after this point will recalculate their frame times and ms respectively
based on the new tempo change

@param AtTick
@return true if the tempo change was removed
```

<a id="sym-698888"></a>

## UFrameBasedMusicMap::RemoveTimeSignature

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 538 · prototype

```
UE_API bool UFrameBasedMusicMap::RemoveTimeSignature(FMusicalTime AtMusicalTime)
```

[Разбор связанной реализации](symbols-0699.md#sym-698754)

Комментарий исходника

```
Removes the time signature change at the specified Musical Time, if it exists

Note: Time Signature changes only happen on bar bounderies.
A Musical Time that is not on whole bare is guaranteed to fail

@param AtMusicalTime
@return true if a time signature change was removed
```

<a id="sym-698889"></a>

## UFrameBasedMusicMap::RemoveTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 546 · prototype

```
UE_API bool UFrameBasedMusicMap::RemoveTempo(FMusicalTime AtMusicalTime)
```

[Разбор связанной реализации](symbols-0699.md#sym-698755)

Комментарий исходника

```
Removes the tempo change at the specified Musical Time, if it exists

@param AtMusicalTime
@return true if the tempo change was removed
```

<a id="sym-698890"></a>

## UFrameBasedMusicMap::HasTimeSignatureChange

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 552 · prototype

```
UE_API bool UFrameBasedMusicMap::HasTimeSignatureChange(int32 AtBar)
```

[Разбор связанной реализации](symbols-0699.md#sym-698756)

Комментарий исходника

```
@param AtBar
@return true if there is a time signature change at the given bar
```

<a id="sym-698891"></a>

## UFrameBasedMusicMap::HasTempoChange

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 558 · prototype

```
UE_API bool UFrameBasedMusicMap::HasTempoChange(int32 AtTick)
```

[Разбор связанной реализации](symbols-0699.md#sym-698757)

Комментарий исходника

```
@param AtTick
@return true if there is a tempo change at the given tick
```

<a id="sym-698892"></a>

## UFrameBasedMusicMap::HasTimeSignatureChange

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 564 · prototype

```
UE_API bool UFrameBasedMusicMap::HasTimeSignatureChange(FMusicalTime AtMusicalTime)
```

[Разбор связанной реализации](symbols-0699.md#sym-698758)

Комментарий исходника

```
@param AtMusicalTime
@return true if there is a time signature change at the exact musical time
```

<a id="sym-698893"></a>

## UFrameBasedMusicMap::HasTempoChange

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 570 · prototype

```
UE_API bool UFrameBasedMusicMap::HasTempoChange(FMusicalTime AtMusicalTime)
```

[Разбор связанной реализации](symbols-0699.md#sym-698759)

Комментарий исходника

```
@param AtMusicalTime
@return true if there is a tempo change at the exact musical time
```

<a id="sym-698894"></a>

## UFrameBasedMusicMap::GatherSubdivisonsForTimespan

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 573 · prototype

```
UE_API void UFrameBasedMusicMap::GatherSubdivisonsForTimespan(int32 StartTick,int32 EndTick,int32 QuantizationInterval,TArray<FGridInterval> & OutSubdivisions) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698760)

<a id="sym-698895"></a>

## UFrameBasedMusicMap::GatherBarsForTimespan

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 575 · prototype

```
UE_API void UFrameBasedMusicMap::GatherBarsForTimespan(int32 StartBar,int32 EndBar,int32 QuantizationInterval,TArray<FGridInterval> & OutBars) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698761)

<a id="sym-698896"></a>

## UFrameBasedMusicMap::GetGridMetricsMusic

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 577 · prototype

```
UE_API void UFrameBasedMusicMap::GetGridMetricsMusic(float InViewStartSeconds,float InViewEndSeconds,float PixelsPerSecond,float MinTickPx,float DesiredMajorTickPx,TArray<FGridInterval> & OutMajorIntervals,TArray<FGridInterval> & OutMinorIntervals) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698765)

<a id="sym-698897"></a>

## UFrameBasedMusicMap::ComputeGridSpacingAtTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 579 · prototype

```
UE_API void UFrameBasedMusicMap::ComputeGridSpacingAtTick(int32 TickToCompute,float DesiredMajorTickSeconds,int32 & OutMajorIntervalTicks) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698766)

<a id="sym-698898"></a>

## UFrameBasedMusicMap::ComputeMinorGridSpacing

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 581 · prototype

```
UE_API void UFrameBasedMusicMap::ComputeMinorGridSpacing(int32 StartTick,int32 EndTick,TArray<FGridInterval> & OutMinorIntervals) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698767)

<a id="sym-698899"></a>

## UFrameBasedMusicMap::GetTempoMetrics

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 583 · prototype

```
UE_API TArray<FFrameBasedTempoPoint> UFrameBasedMusicMap::GetTempoMetrics(float InViewStartSeconds,float InViewEndSeconds) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698768)

<a id="sym-698900"></a>

## UFrameBasedMusicMap::GetTempoTimeSignatureMarkers

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 585 · prototype

```
UE_API void UFrameBasedMusicMap::GetTempoTimeSignatureMarkers(float InStartSeconds,float InEndSeconds,TArray<FTempoTimeSignatureMarker> & OutMarkers) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698769)

<a id="sym-698901"></a>

## UFrameBasedMusicMap::GetTimeSignaturePointForTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 588 · prototype

```
UE_API const FFrameBasedTimeSignaturePoint * UFrameBasedMusicMap::GetTimeSignaturePointForTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698724)

<a id="sym-698902"></a>

## UFrameBasedMusicMap::GetTimeSignaturePointForBar

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 589 · prototype

```
UE_API const FFrameBasedTimeSignaturePoint * UFrameBasedMusicMap::GetTimeSignaturePointForBar(int32 Bar) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698726)

<a id="sym-698903"></a>

## UFrameBasedMusicMap::GetTimeSignaturePointForFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 590 · prototype

```
UE_API const FFrameBasedTimeSignaturePoint * UFrameBasedMusicMap::GetTimeSignaturePointForFrame(double DecimalFrame) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698728)

<a id="sym-698904"></a>

## UFrameBasedMusicMap::GetTimeSignaturePointForFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 591 · prototype

```
UE_API const FFrameBasedTimeSignaturePoint * UFrameBasedMusicMap::GetTimeSignaturePointForFrameTime(const FFrameTime & Frame) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698730)

<a id="sym-698905"></a>

## UFrameBasedMusicMap::GetTimeSignaturePointForSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 592 · prototype

```
UE_API const FFrameBasedTimeSignaturePoint * UFrameBasedMusicMap::GetTimeSignaturePointForSeconds(double Seconds) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698731)

<a id="sym-698906"></a>

## UFrameBasedMusicMap::GetTempoPointForTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 594 · prototype

```
UE_API const FFrameBasedTempoPoint * UFrameBasedMusicMap::GetTempoPointForTick(int32 Tick) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698732)

<a id="sym-698907"></a>

## UFrameBasedMusicMap::GetTempoPointForFrame

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 595 · prototype

```
UE_API const FFrameBasedTempoPoint * UFrameBasedMusicMap::GetTempoPointForFrame(double DecimalFrame) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698734)

<a id="sym-698908"></a>

## UFrameBasedMusicMap::GetTempoPointForFrameTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 596 · prototype

```
UE_API const FFrameBasedTempoPoint * UFrameBasedMusicMap::GetTempoPointForFrameTime(const FFrameTime & Frame) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698735)

<a id="sym-698909"></a>

## UFrameBasedMusicMap::GetTempoPointForSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 597 · prototype

```
UE_API const FFrameBasedTempoPoint * UFrameBasedMusicMap::GetTempoPointForSeconds(double Seconds) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698736)

<a id="sym-698910"></a>

## UFrameBasedMusicMap::MakeBarBeatString

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/FrameBasedMusicMap.h, строка 599 · prototype

```
UE_API FString UFrameBasedMusicMap::MakeBarBeatString(double DecimalFrame,const FFrameBasedTimeSignaturePoint * TimeSignature,const FFrameBasedTempoPoint * Tempo,FrameBasedMusicMap::EBarBeatFormat BarBeatFormat) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698764)

<a id="sym-698911"></a>

## UMusicClockSourceManager::FindClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 20 · prototype

```
UE_API TScriptInterface<IMusicEnvironmentClockSource> UMusicClockSourceManager::FindClock(const FGameplayTag & Tag,bool bExactMatch=true)
```

[Разбор связанной реализации](symbols-0699.md#sym-698771)

<a id="sym-698912"></a>

## UMusicClockSourceManager::AddTaggedClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 23 · prototype

```
UE_API void UMusicClockSourceManager::AddTaggedClock(const FGameplayTag & Tag,TScriptInterface<IMusicEnvironmentClockSource> InClock)
```

[Разбор связанной реализации](symbols-0699.md#sym-698772)

<a id="sym-698913"></a>

## UMusicClockSourceManager::AddTaggedClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 24 · prototype

```
UE_API void UMusicClockSourceManager::AddTaggedClock(const FGameplayTag & Tag,UObject * InClock)
```

[Разбор связанной реализации](symbols-0699.md#sym-698773)

<a id="sym-698914"></a>

## UMusicClockSourceManager::RemoveTaggedClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 27 · prototype

```
UE_API void UMusicClockSourceManager::RemoveTaggedClock(TScriptInterface<IMusicEnvironmentClockSource> InClock)
```

[Разбор связанной реализации](symbols-0699.md#sym-698774)

<a id="sym-698915"></a>

## UMusicClockSourceManager::RemoveTaggedClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 28 · prototype

```
UE_API void UMusicClockSourceManager::RemoveTaggedClock(UObject * InClock)
```

[Разбор связанной реализации](symbols-0699.md#sym-698775)

<a id="sym-698916"></a>

## UMusicClockSourceManager::RemoveClockWithTag

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 31 · prototype

```
UE_API void UMusicClockSourceManager::RemoveClockWithTag(const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0699.md#sym-698777)

<a id="sym-698917"></a>

## UMusicClockSourceManager::GetGlobalMusicClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 34 · prototype

```
UE_API TScriptInterface<IMusicEnvironmentClockSource> UMusicClockSourceManager::GetGlobalMusicClockAuthority()
```

[Разбор связанной реализации](symbols-0699.md#sym-698778)

<a id="sym-698918"></a>

## UMusicClockSourceManager::PushGlobalMusicClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 37 · prototype

```
UE_API bool UMusicClockSourceManager::PushGlobalMusicClockAuthority(TScriptInterface<IMusicEnvironmentClockSource> InClock)
```

[Разбор связанной реализации](symbols-0699.md#sym-698779)

<a id="sym-698919"></a>

## UMusicClockSourceManager::PushGlobalMusicClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 38 · prototype

```
UE_API bool UMusicClockSourceManager::PushGlobalMusicClockAuthority(UObject * InClock)
```

[Разбор связанной реализации](symbols-0699.md#sym-698780)

<a id="sym-698920"></a>

## UMusicClockSourceManager::RemoveGlobalClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 41 · prototype

```
UE_API void UMusicClockSourceManager::RemoveGlobalClockAuthority(TScriptInterface<IMusicEnvironmentClockSource> InClock)
```

[Разбор связанной реализации](symbols-0699.md#sym-698781)

<a id="sym-698921"></a>

## UMusicClockSourceManager::RemoveGlobalClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 42 · prototype

```
UE_API void UMusicClockSourceManager::RemoveGlobalClockAuthority(UObject * InClock)
```

[Разбор связанной реализации](symbols-0699.md#sym-698782)

<a id="sym-698922"></a>

## UMusicClockSourceManager::PopMusicClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 45 · prototype

```
UE_API void UMusicClockSourceManager::PopMusicClockAuthority()
```

[Разбор связанной реализации](symbols-0699.md#sym-698784)

<a id="sym-698923"></a>

## UMusicClockSourceManager::CleanMap

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 51 · prototype

```
void UMusicClockSourceManager::CleanMap()
```

[Разбор связанной реализации](symbols-0699.md#sym-698785)

<a id="sym-698924"></a>

## UMusicClockSourceManager::CleanStack

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicClockSourceManager.h, строка 52 · prototype

```
void UMusicClockSourceManager::CleanStack()
```

[Разбор связанной реализации](symbols-0699.md#sym-698787)

<a id="sym-698925"></a>

## IMusicEnvironmentClockSource::GetCurrentBarBeat

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentClockSource.h, строка 31 · prototype

```
UE_API void IMusicEnvironmentClockSource::GetCurrentBarBeat(float & Bar,float & BeatInBar)
```

[Разбор связанной реализации](symbols-0699.md#sym-698789)

<a id="sym-698926"></a>

## IMusicEnvironmentClockSource::GetPositionSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentClockSource.h, строка 33 · prototype

```
float IMusicEnvironmentClockSource::GetPositionSeconds() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698927"></a>

## IMusicEnvironmentClockSource::GetPositionMusicalTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentClockSource.h, строка 34 · prototype

```
FMusicalTime IMusicEnvironmentClockSource::GetPositionMusicalTime() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698928"></a>

## IMusicEnvironmentClockSource::GetPositionMusicalTime

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentClockSource.h, строка 35 · prototype

```
FMusicalTime IMusicEnvironmentClockSource::GetPositionMusicalTime(const FMusicalTime & SourceSpaceOffset) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698929"></a>

## IMusicEnvironmentClockSource::GetPositionAbsoluteTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentClockSource.h, строка 36 · prototype

```
int32 IMusicEnvironmentClockSource::GetPositionAbsoluteTick() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698930"></a>

## IMusicEnvironmentClockSource::GetPositionAbsoluteTick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentClockSource.h, строка 37 · prototype

```
int32 IMusicEnvironmentClockSource::GetPositionAbsoluteTick(const FMusicalTime & SourceSpaceOffset) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698931"></a>

## IMusicEnvironmentClockSource::Quantize

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentClockSource.h, строка 38 · prototype

```
FMusicalTime IMusicEnvironmentClockSource::Quantize(const FMusicalTime & MusicalTime,int32 QuantizationInterval,UFrameBasedMusicMap::EQuantizeDirection Direction=UFrameBasedMusicMap::EQuantizeDirection::Nearest) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698932"></a>

## IMusicEnvironmentClockSource::CanAuditionInEditor

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentClockSource.h, строка 39 · prototype

```
bool IMusicEnvironmentClockSource::CanAuditionInEditor() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698933"></a>

## IMusicEnvironmentMetronome::SetMusicMap

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 31 · prototype

```
UE_API void IMusicEnvironmentMetronome::SetMusicMap(UFrameBasedMusicMap * InMusicMap)
```

[Разбор связанной реализации](symbols-0699.md#sym-698790)

<a id="sym-698934"></a>

## IMusicEnvironmentMetronome::Initialize

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 33 · prototype

```
bool IMusicEnvironmentMetronome::Initialize(UWorld * InWorld)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698935"></a>

## IMusicEnvironmentMetronome::Tick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 34 · prototype

```
void IMusicEnvironmentMetronome::Tick(float DeltaSeconds)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698936"></a>

## IMusicEnvironmentMetronome::Start

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 35 · prototype

```
void IMusicEnvironmentMetronome::Start(double FromSeconds=0.0)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698937"></a>

## IMusicEnvironmentMetronome::Seek

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 36 · prototype

```
void IMusicEnvironmentMetronome::Seek(double ToSeconds)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698938"></a>

## IMusicEnvironmentMetronome::Stop

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 37 · prototype

```
void IMusicEnvironmentMetronome::Stop()
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698939"></a>

## IMusicEnvironmentMetronome::Pause

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 38 · prototype

```
void IMusicEnvironmentMetronome::Pause()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698940"></a>

## IMusicEnvironmentMetronome::Resume

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 39 · prototype

```
void IMusicEnvironmentMetronome::Resume()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698941"></a>

## IMusicEnvironmentMetronome::SetTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 41 · prototype

```
UE_API bool IMusicEnvironmentMetronome::SetTempo(float Bpm)
```

[Разбор связанной реализации](symbols-0699.md#sym-698791)

<a id="sym-698942"></a>

## IMusicEnvironmentMetronome::GetCurrentTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 42 · prototype

```
float IMusicEnvironmentMetronome::GetCurrentTempo() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698943"></a>

## IMusicEnvironmentMetronome::GetCurrentPositionSeconds

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 43 · prototype

```
double IMusicEnvironmentMetronome::GetCurrentPositionSeconds() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698944"></a>

## IMusicEnvironmentMetronome::SetSpeed

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 45 · prototype

```
UE_API void IMusicEnvironmentMetronome::SetSpeed(float Speed)
```

[Разбор связанной реализации](symbols-0699.md#sym-698792)

<a id="sym-698945"></a>

## IMusicEnvironmentMetronome::GetCurrentSpeed

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 46 · prototype

```
float IMusicEnvironmentMetronome::GetCurrentSpeed() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698946"></a>

## IMusicEnvironmentMetronome::SetVolume

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 48 · prototype

```
UE_API void IMusicEnvironmentMetronome::SetVolume(float InVolumeLinear)
```

[Разбор связанной реализации](symbols-0699.md#sym-698793)

<a id="sym-698947"></a>

## IMusicEnvironmentMetronome::GetCurrentVolume

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 49 · prototype

```
float IMusicEnvironmentMetronome::GetCurrentVolume() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698948"></a>

## IMusicEnvironmentMetronome::SetMuted

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 51 · prototype

```
UE_API void IMusicEnvironmentMetronome::SetMuted(bool bInMuted)
```

[Разбор связанной реализации](symbols-0699.md#sym-698794)

<a id="sym-698949"></a>

## IMusicEnvironmentMetronome::IsMuted

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 52 · prototype

```
bool IMusicEnvironmentMetronome::IsMuted() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698950"></a>

## IMusicEnvironmentMetronome::OnMusicMapSet

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 55 · prototype

```
void IMusicEnvironmentMetronome::OnMusicMapSet()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698951"></a>

## IMusicEnvironmentMetronome::OnSetSpeed

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 56 · prototype

```
void IMusicEnvironmentMetronome::OnSetSpeed(const float Speed)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698952"></a>

## IMusicEnvironmentMetronome::OnSetTempo

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 57 · prototype

```
bool IMusicEnvironmentMetronome::OnSetTempo(const float Bpm)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698953"></a>

## IMusicEnvironmentMetronome::OnSetVolume

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 58 · prototype

```
void IMusicEnvironmentMetronome::OnSetVolume(float NewVolumeLinear)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698954"></a>

## IMusicEnvironmentMetronome::OnSetMuted

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentMetronome.h, строка 59 · prototype

```
void IMusicEnvironmentMetronome::OnSetMuted(bool bNewMuted)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698955"></a>

## FMusicEnvironmentModule::Get

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentModule.h, строка 17 · function

```
FMusicEnvironmentModule & FMusicEnvironmentModule::Get()
```

Границы Ctags · строки 17–20

```
19 Возвращает FModuleManager::LoadModuleChecked<FMusicEnvironmentModule>("MusicEnvironment")
```

<a id="sym-698956"></a>

## UMusicEnvironmentSubsystem::Get

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentSubsystem.h, строка 25 · prototype

```
UE_API UMusicEnvironmentSubsystem & UMusicEnvironmentSubsystem::Get()
```

[Разбор связанной реализации](symbols-0699.md#sym-698797)

<a id="sym-698957"></a>

## UMusicEnvironmentSubsystem::GetClockSourceManager

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentSubsystem.h, строка 28 · prototype

```
UE_API UMusicClockSourceManager * UMusicEnvironmentSubsystem::GetClockSourceManager()
```

[Разбор связанной реализации](symbols-0699.md#sym-698798)

<a id="sym-698958"></a>

## UMusicEnvironmentSubsystem::SetMetronomeClass

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentSubsystem.h, строка 30 · prototype

```
UE_API bool UMusicEnvironmentSubsystem::SetMetronomeClass(const UClass * InMetronomeType)
```

[Разбор связанной реализации](symbols-0699.md#sym-698799)

<a id="sym-698959"></a>

## UMusicEnvironmentSubsystem::CanSpawnMetronome

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentSubsystem.h, строка 33 · prototype

```
UE_API bool UMusicEnvironmentSubsystem::CanSpawnMetronome() const
```

[Разбор связанной реализации](symbols-0699.md#sym-698800)

<a id="sym-698960"></a>

## UMusicEnvironmentSubsystem::SpawnMetronome

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentSubsystem.h, строка 36 · prototype

```
UE_API TScriptInterface<IMusicEnvironmentMetronome> UMusicEnvironmentSubsystem::SpawnMetronome(UObject * Outer,FName Name=NAME_None)
```

[Разбор связанной реализации](symbols-0699.md#sym-698801)

<a id="sym-698961"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicEnvironmentSubsystem.h, строка 46 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogMusicEnvironment,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-698962"></a>

## IMusicHandle::IsValid

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 81 · prototype

```
bool IMusicHandle::IsValid() const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698963"></a>

## IMusicHandle::Tick

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 83 · prototype

```
void IMusicHandle::Tick(float DeltaSeconds)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698964"></a>

## IMusicHandle::IsReadyToPlay

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 87 · function

```
bool IMusicHandle::IsReadyToPlay(float FromSeconds=0.0f)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 87–87

```
87 Возвращает true
```

<a id="sym-698965"></a>

## IMusicHandle::Play

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 89 · prototype

```
bool IMusicHandle::Play(float FromSeconds=0.0f)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698966"></a>

## IMusicHandle::Pause

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 91 · prototype

```
void IMusicHandle::Pause()
```

Явное объявление · строки 91–91

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698967"></a>

## IMusicHandle::Continue

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 93 · prototype

```
void IMusicHandle::Continue()
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698968"></a>

## IMusicHandle::Stop

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 95 · prototype

```
UE_API void IMusicHandle::Stop()
```

[Разбор связанной реализации](symbols-0699.md#sym-698802)

<a id="sym-698969"></a>

## IMusicHandle::Kill

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 97 · prototype

```
UE_API void IMusicHandle::Kill()
```

[Разбор связанной реализации](symbols-0699.md#sym-698803)

<a id="sym-698970"></a>

## IMusicHandle::operator bool

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 99 · function

```
IMusicHandle::operator bool()
```

Возвращает результат IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–102

```
101 Возвращает IsValid()
```

<a id="sym-698971"></a>

## IMusicHandle::BranchOnTransportState

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 105 · prototype

```
UE_API void IMusicHandle::BranchOnTransportState(EMusicHanldeTransportState & Branches) const
```

[Разбор связанной реализации](symbols-0699.md#sym-698804)

<a id="sym-698972"></a>

## IMusicHandle::GetTransportState

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 108 · function

```
EMusicHanldeTransportState IMusicHandle::GetTransportState() const
```

AST · строки 108–108

```
108 Возвращает CurrentTransportState
```

<a id="sym-698973"></a>

## IMusicHandle::IsUsingAsset

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 111 · function

```
bool IMusicHandle::IsUsingAsset(const TScriptInterface<IMusicalAsset> Asset) const
```

AST · строки 111–111

```
111 Возвращает IsUsingAsset(Asset.GetObject())
```

<a id="sym-698974"></a>

## IMusicHandle::IsUsingAsset

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 112 · prototype

```
bool IMusicHandle::IsUsingAsset(const UObject * Asset) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698975"></a>

## IMusicHandle::GetMusicClockSource

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 115 · prototype

```
TScriptInterface<IMusicEnvironmentClockSource> IMusicHandle::GetMusicClockSource()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698976"></a>

## IMusicHandle::GetCurrentBarBeat

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 118 · prototype

```
UE_API void IMusicHandle::GetCurrentBarBeat(float & Bar,float & BeatInBar,EMusicHanldeClockValidity & Branches)
```

[Разбор связанной реализации](symbols-0699.md#sym-698805)

<a id="sym-698977"></a>

## IMusicHandle::BecomeGlobalMusicClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 121 · prototype

```
UE_API void IMusicHandle::BecomeGlobalMusicClockAuthority()
```

[Разбор связанной реализации](symbols-0699.md#sym-698806)

<a id="sym-698978"></a>

## IMusicHandle::RelinquishGlobalMusicClockAuthority

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 124 · prototype

```
UE_API void IMusicHandle::RelinquishGlobalMusicClockAuthority()
```

[Разбор связанной реализации](symbols-0699.md#sym-698807)

<a id="sym-698979"></a>

## IMusicHandle::RegisterAsTaggedClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 127 · prototype

```
UE_API void IMusicHandle::RegisterAsTaggedClock(const FGameplayTag & Tag)
```

[Разбор связанной реализации](symbols-0699.md#sym-698808)

<a id="sym-698980"></a>

## IMusicHandle::UnregisterAsTaggedClock

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 130 · prototype

```
UE_API void IMusicHandle::UnregisterAsTaggedClock(const FGameplayTag & Tag=FGameplayTag ())
```

[Разбор связанной реализации](symbols-0699.md#sym-698809)

<a id="sym-698981"></a>

## IMusicHandle::Stop_Internal

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 133 · prototype

```
void IMusicHandle::Stop_Internal()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698982"></a>

## IMusicHandle::Kill_Internal

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 134 · prototype

```
void IMusicHandle::Kill_Internal()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-698983"></a>

## FStrongMusicHandle::FStrongMusicHandle

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 155 · prototype

```
FStrongMusicHandle::FStrongMusicHandle()
```

Явное объявление · строки 155–155

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-698984"></a>

## FStrongMusicHandle::FStrongMusicHandle

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 156 · prototype

```
FStrongMusicHandle::FStrongMusicHandle(const FStrongMusicHandle & Other)
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-698985"></a>

## FStrongMusicHandle::FStrongMusicHandle

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 157 · prototype

```
FStrongMusicHandle::FStrongMusicHandle(FStrongMusicHandle && Other)
```

Явное объявление · строки 157–157

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-698986"></a>

## FStrongMusicHandle::~FStrongMusicHandle

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 158 · prototype

```
FStrongMusicHandle::~FStrongMusicHandle()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-698987"></a>

## FStrongMusicHandle::operator =

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 159 · prototype

```
FStrongMusicHandle & FStrongMusicHandle::operator =(const FStrongMusicHandle & Other)
```

Явное объявление · строки 159–159

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-698988"></a>

## FStrongMusicHandle::operator =

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 160 · prototype

```
FStrongMusicHandle & FStrongMusicHandle::operator =(FStrongMusicHandle && Other)
```

Явное объявление · строки 160–160

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-698989"></a>

## FStrongMusicHandle::FStrongMusicHandle

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 169 · function

```
FStrongMusicHandle::FStrongMusicHandle(U && MusicHandleObject)
```

AST · строки 169–176

```
171 Записывает в InterfaceInstance значение Cast<IMusicHandle>(ImplicitConv<TCopyQualifiersFromTo_T<U, UObject>*>(MusicHandleObject))
172 Если (InterfaceInstance != nullptr)
174   Записывает в ObjectInstance значение TStrongObjectPtr<UObject>(MusicHandleObject)
```

<a id="sym-698990"></a>

## FStrongMusicHandle::operator =

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 178 · function

```
FStrongMusicHandle & FStrongMusicHandle::operator =(FMusicHandle Other)
```

Границы Ctags · строки 178–183

```
180 Записывает в ObjectInstance значение TStrongObjectPtr<UObject>(Other.GetObject())
181 Записывает в InterfaceInstance значение Other.GetInterface()
182 Возвращает *this
```

<a id="sym-698991"></a>

## FStrongMusicHandle::operator =

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 189 · function

```
FStrongMusicHandle & FStrongMusicHandle::operator =(U & Other)
```

Границы Ctags · строки 189–200

```
193 Записывает в ObjectInstance значение nullptr
194 Записывает в InterfaceInstance значение Cast<IMusicHandle>(ImplicitConv<TCopyQualifiersFromTo_T<U, UObject>*>(&Other))
195 Если (InterfaceInstance != nullptr)
197   Записывает в ObjectInstance значение TStrongObjectPtr<UObject>(&Other)
199 Возвращает *this
```

<a id="sym-698992"></a>

## FStrongMusicHandle::operator =

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 202 · function

```
FStrongMusicHandle & FStrongMusicHandle::operator =(std::nullptr_t)
```

Границы Ctags · строки 202–207

```
204 Записывает в ObjectInstance значение nullptr
205 Записывает в InterfaceInstance значение nullptr
206 Возвращает *this
```

<a id="sym-698993"></a>

## FStrongMusicHandle::operator *

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 209 · function

```
IMusicHandle & FStrongMusicHandle::operator *() const
```

Границы Ctags · строки 209–213

```
211 Вызывает check(InterfaceInstance)
212 Возвращает *InterfaceInstance
```

<a id="sym-698994"></a>

## FStrongMusicHandle::operator ->

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 215 · function

```
IMusicHandle * FStrongMusicHandle::operator ->() const
```

AST · строки 215–219

```
217 Вызывает check(InterfaceInstance)
218 Возвращает InterfaceInstance
```

<a id="sym-698995"></a>

## FStrongMusicHandle::operator bool

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 221 · function

```
FStrongMusicHandle::operator bool() const
```

Результат определяет оператор != для левого операнда InterfaceInstance и правого операнда nullptr.

Границы Ctags · строки 221–224

```
223 Возвращает InterfaceInstance != nullptr
```

<a id="sym-698996"></a>

## UMusicHandleBlueprintHelpers::BranchOnTransportState

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 237 · prototype

```
void UMusicHandleBlueprintHelpers::BranchOnTransportState(TScriptInterface<IMusicHandle> Handle,EMusicHanldeTransportState & Branches)
```

[Разбор связанной реализации](symbols-0699.md#sym-698810)

<a id="sym-698997"></a>

## UMusicHandleBlueprintHelpers::GetTransportState

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicHandle.h, строка 240 · prototype

```
EMusicHanldeTransportState UMusicHandleBlueprintHelpers::GetTransportState(TScriptInterface<IMusicHandle> Handle)
```

[Разбор связанной реализации](symbols-0699.md#sym-698811)

<a id="sym-698998"></a>

## FMarkerProviderEntry::FMarkerProviderEntry

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicMapSource.h, строка 20 · function

```
FMarkerProviderEntry::FMarkerProviderEntry(const FString & InLabel,FFrameNumber InFrameNumber)
```

AST · строки 20–23

```
21 Инициализирует — : Label(InLabel) , FrameNumber(InFrameNumber)
23 Пустое тело функции.
```

<a id="sym-698999"></a>

## FMarkerProviderResults::FChannel::FChannel

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicMapSource.h, строка 36 · function

```
FMarkerProviderResults::FChannel::FChannel(const FString & InName)
```

AST · строки 36–38

```
37 Инициализирует — : Name(InName)
38 Пустое тело функции.
```

<a id="sym-699000"></a>

## FMarkerProviderResults::IsEmpty

Plugins/Runtime/MusicEnvironment/Source/MusicEnvironment/Public/MusicTypes/MusicMapSource.h, строка 41 · function

```
bool FMarkerProviderResults::IsEmpty() const
```

Возвращает результат Channels.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–41

```
41 Возвращает Channels.IsEmpty()
```

