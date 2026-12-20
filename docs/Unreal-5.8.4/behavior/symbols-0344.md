# Записи 343001–344000

[По модулям](README.md) · [Предыдущий том](symbols-0343.md) · [Следующий том](symbols-0345.md)

<a id="sym-343001"></a>

## FUAFMontageComponent::IsSlotActive

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 89 · prototype

```
UE_API bool FUAFMontageComponent::IsSlotActive(FName SlotNodeName) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343677)

<a id="sym-343002"></a>

## FUAFMontageComponent::GetSlotLocalWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 90 · prototype

```
UE_API float FUAFMontageComponent::GetSlotLocalWeight(FName SlotNodeName) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343678)

<a id="sym-343003"></a>

## FUAFMontageComponent::GetActiveMontageForSlot

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 91 · prototype

```
UE_API TObjectPtr<const UAnimMontage> FUAFMontageComponent::GetActiveMontageForSlot(FName SlotNodeName) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343679)

<a id="sym-343004"></a>

## FUAFMontageComponent::OnBindToInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 94 · prototype

```
void FUAFMontageComponent::OnBindToInstance()
```

[Разбор связанной реализации](symbols-0344.md#sym-343683)

<a id="sym-343005"></a>

## FUAFMontageComponent::GetActiveNotifiesForSlot

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 98 · prototype

```
bool FUAFMontageComponent::GetActiveNotifiesForSlot(FName SlotName,TArray<FAnimNotifyEventReference> & OutNotifies) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343682)

Комментарий исходника

```
Retrieves all active montage animation notifies for a specific slot name
returns true if any notifies for the given slot name exist
```

<a id="sym-343006"></a>

## FUAFMontageComponent::HasActiveInertializationRequests

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 100 · prototype

```
bool FUAFMontageComponent::HasActiveInertializationRequests() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343680)

<a id="sym-343007"></a>

## FUAFMontageComponent::GetInertializationRequestForGroupName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 101 · prototype

```
const FInertializationRequest * FUAFMontageComponent::GetInertializationRequestForGroupName(FName SlotGroupName) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343681)

<a id="sym-343008"></a>

## FRigUnit_IsSlotActive::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 156 · prototype

```
FRigUnit_IsSlotActive::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-343009"></a>

## FRigUnit_GetSlotLocalWeight::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Injection/UAFMontageComponent.h, строка 174 · prototype

```
FRigUnit_GetSlotLocalWeight::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-343010"></a>

## DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/PlayAnim/PlayAnimCallbackProxy.h, строка 12 · prototype

```
DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnPlayAnimPlayDelegate)
```

Явное объявление · строки 12–12

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnPlayAnimPlayDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-343011"></a>

## UPlayAnimCallbackProxy::CreateProxyObjectForPlayAnim

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/PlayAnim/PlayAnimCallbackProxy.h, строка 33 · prototype

```
UPlayAnimCallbackProxy * UPlayAnimCallbackProxy::CreateProxyObjectForPlayAnim(UUAFComponent * AnimNextComponent,FName SiteName,UAnimSequence * AnimSequence,float PlayRate=1.0f,float StartPosition=0.0f,FAnimNextInjectionBlendSettings BlendInSettings=FAnimNextInjectionBlendSettings (),FAnimNextInjectionBlendSettings BlendOutSettings=FAnimNextInjectionBlendSettings ())
```

Комментарий исходника

```
Called to perform the query internally
```

<a id="sym-343012"></a>

## UPlayAnimCallbackProxy::CreateProxyObjectForPlayAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/PlayAnim/PlayAnimCallbackProxy.h, строка 43 · function

```
UPlayAnimCallbackProxy * UPlayAnimCallbackProxy::CreateProxyObjectForPlayAsset(UUAFComponent * AnimNextComponent,FName SiteName,UObject * Object,const FInstancedStruct & Payload,FAnimNextInjectionBlendSettings BlendInSettings=FAnimNextInjectionBlendSettings (),FAnimNextInjectionBlendSettings BlendOutSettings=FAnimNextInjectionBlendSettings ())
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 43–52

```
51 Возвращает nullptr
```

<a id="sym-343013"></a>

## UPlayAnimCallbackProxy::BeginDestroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/PlayAnim/PlayAnimCallbackProxy.h, строка 56 · prototype

```
void UPlayAnimCallbackProxy::BeginDestroy()
```

[Разбор связанной реализации](symbols-0344.md#sym-343699)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-343014"></a>

## UPlayAnimCallbackProxy::OnPlayAnimCompleted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/PlayAnim/PlayAnimCallbackProxy.h, строка 60 · prototype

```
void UPlayAnimCallbackProxy::OnPlayAnimCompleted(const UE::UAF::FInjectionRequest & Request)
```

[Разбор связанной реализации](symbols-0344.md#sym-343695)

<a id="sym-343015"></a>

## UPlayAnimCallbackProxy::OnPlayAnimInterrupted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/PlayAnim/PlayAnimCallbackProxy.h, строка 61 · prototype

```
void UPlayAnimCallbackProxy::OnPlayAnimInterrupted(const UE::UAF::FInjectionRequest & Request)
```

[Разбор связанной реализации](symbols-0344.md#sym-343696)

<a id="sym-343016"></a>

## UPlayAnimCallbackProxy::OnPlayAnimBlendingOut

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/PlayAnim/PlayAnimCallbackProxy.h, строка 62 · prototype

```
void UPlayAnimCallbackProxy::OnPlayAnimBlendingOut(const UE::UAF::FInjectionRequest & Request)
```

[Разбор связанной реализации](symbols-0344.md#sym-343697)

<a id="sym-343017"></a>

## UPlayAnimCallbackProxy::Play

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/PlayAnim/PlayAnimCallbackProxy.h, строка 65 · prototype

```
bool UPlayAnimCallbackProxy::Play(UUAFComponent * AnimNextComponent,FName SiteName,UAnimSequence * AnimSequence,float PlayRate,float StartPosition,const UE::UAF::FInjectionBlendSettings & BlendInSettings,const UE::UAF::FInjectionBlendSettings & BlendOutSettings)
```

[Разбор связанной реализации](symbols-0344.md#sym-343694)

Комментарий исходника

```
Attempts to play an animation with the specified settings. Returns whether it started or not.
```

<a id="sym-343018"></a>

## UPlayAnimCallbackProxy::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/PlayAnim/PlayAnimCallbackProxy.h, строка 75 · prototype

```
void UPlayAnimCallbackProxy::Reset()
```

[Разбор связанной реализации](symbols-0344.md#sym-343698)

<a id="sym-343019"></a>

## UE::UAF::FNodeTemplateBuilder::FNodeTemplateBuilder

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateBuilder.h, строка 21 · prototype

```
UE::UAF::FNodeTemplateBuilder::FNodeTemplateBuilder()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-343020"></a>

## UE::UAF::FNodeTemplateBuilder::AddTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateBuilder.h, строка 24 · prototype

```
UE_API void UE::UAF::FNodeTemplateBuilder::AddTrait(FTraitUID TraitUID)
```

[Разбор связанной реализации](symbols-0344.md#sym-343772)

Комментарий исходника

```
Adds the specified trait type to the node template
```

<a id="sym-343021"></a>

## UE::UAF::FNodeTemplateBuilder::BuildNodeTemplate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateBuilder.h, строка 28 · prototype

```
UE_API FNodeTemplate * UE::UAF::FNodeTemplateBuilder::BuildNodeTemplate(TArray<uint8> & NodeTemplateBuffer) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343773)

Комментарий исходника

```
Returns a node template for the provided list of traits
The node template will be built into the provided buffer and a pointer to it is returned
```

<a id="sym-343022"></a>

## UE::UAF::FNodeTemplateBuilder::BuildNodeTemplate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateBuilder.h, строка 32 · prototype

```
UE_API FNodeTemplate * UE::UAF::FNodeTemplateBuilder::BuildNodeTemplate(TConstArrayView<FTraitUID> InTraitUIDs,TArray<uint8> & NodeTemplateBuffer)
```

[Разбор связанной реализации](symbols-0344.md#sym-343774)

Комментарий исходника

```
Returns a node template for the provided list of traits
The node template will be built into the provided buffer and a pointer to it is returned
```

<a id="sym-343023"></a>

## UE::UAF::FNodeTemplateBuilder::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateBuilder.h, строка 35 · prototype

```
UE_API void UE::UAF::FNodeTemplateBuilder::Reset()
```

[Разбор связанной реализации](symbols-0344.md#sym-343775)

Комментарий исходника

```
Resets the node template builder
```

<a id="sym-343024"></a>

## UE::UAF::FNodeTemplateBuilder::GetNodeTemplateUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateBuilder.h, строка 38 · prototype

```
UE_API uint32 UE::UAF::FNodeTemplateBuilder::GetNodeTemplateUID(TConstArrayView<FTraitUID> InTraitUIDs)
```

[Разбор связанной реализации](symbols-0344.md#sym-343776)

<a id="sym-343025"></a>

## UE::UAF::FNodeTemplateBuilder::AppendTemplateTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateBuilder.h, строка 39 · prototype

```
UE_API void UE::UAF::FNodeTemplateBuilder::AppendTemplateTrait(TConstArrayView<FTraitUID>,int32 TraitIndex,TArray<uint8> & NodeTemplateBuffer)
```

[Разбор связанной реализации](symbols-0344.md#sym-343777)

<a id="sym-343026"></a>

## UE::UAF::FNodeTemplateRegistry::UE_NONCOPYABLE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateRegistry.h, строка 29 · prototype

```
UE::UAF::FNodeTemplateRegistry::UE_NONCOPYABLE(FNodeTemplateRegistry)
```

[Одноимённые определения макроса](macros.md#macro-1969)

<a id="sym-343027"></a>

## UE::UAF::FNodeTemplateRegistry::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateRegistry.h, строка 32 · prototype

```
UE_API FNodeTemplateRegistry & UE::UAF::FNodeTemplateRegistry::Get()
```

[Разбор связанной реализации](symbols-0344.md#sym-343778)

Комментарий исходника

```
Access the global registry
```

<a id="sym-343028"></a>

## UE::UAF::FNodeTemplateRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateRegistry.h, строка 35 · prototype

```
UE_API FNodeTemplateRegistryHandle UE::UAF::FNodeTemplateRegistry::Find(uint32 NodeTemplateUID) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343782)

Комментарий исходника

```
Finds the specified node template from its UID and returns its offset
```

<a id="sym-343029"></a>

## UE::UAF::FNodeTemplateRegistry::FindOrAdd

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateRegistry.h, строка 38 · prototype

```
UE_API FNodeTemplateRegistryHandle UE::UAF::FNodeTemplateRegistry::FindOrAdd(const FNodeTemplate * NodeTemplate)
```

[Разбор связанной реализации](symbols-0344.md#sym-343783)

Комментарий исходника

```
Finds or adds the specified node template and returns its offset
```

<a id="sym-343030"></a>

## UE::UAF::FNodeTemplateRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateRegistry.h, строка 41 · prototype

```
UE_API const FNodeTemplate * UE::UAF::FNodeTemplateRegistry::Find(FNodeTemplateRegistryHandle TemplateHandle) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343786)

Комментарий исходника

```
Finds and returns a node template based on its handle or nullptr if the handle is invalid
```

<a id="sym-343031"></a>

## UE::UAF::FNodeTemplateRegistry::GetNum

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateRegistry.h, строка 44 · prototype

```
UE_API uint32 UE::UAF::FNodeTemplateRegistry::GetNum() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343787)

Комментарий исходника

```
Returns the number of registered node templates
```

<a id="sym-343032"></a>

## UE::UAF::FNodeTemplateRegistry::Unregister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateRegistry.h, строка 47 · prototype

```
UE_API void UE::UAF::FNodeTemplateRegistry::Unregister(const FNodeTemplate * NodeTemplate)
```

[Разбор связанной реализации](symbols-0344.md#sym-343784)

Комментарий исходника

```
Removes the specified node template from the registry
```

<a id="sym-343033"></a>

## UE::UAF::FNodeTemplateRegistry::FNodeTemplateRegistry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateRegistry.h, строка 50 · prototype

```
UE::UAF::FNodeTemplateRegistry::FNodeTemplateRegistry()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-343034"></a>

## UE::UAF::FNodeTemplateRegistry::FindMutable

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateRegistry.h, строка 53 · prototype

```
UE_API FNodeTemplate * UE::UAF::FNodeTemplateRegistry::FindMutable(FNodeTemplateRegistryHandle TemplateHandle)
```

[Разбор связанной реализации](symbols-0344.md#sym-343785)

Комментарий исходника

```
Finds and returns a node template based on its handle or nullptr if the handle is invalid
```

<a id="sym-343035"></a>

## UE::UAF::FNodeTemplateRegistry::Init

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateRegistry.h, строка 56 · prototype

```
UE_API void UE::UAF::FNodeTemplateRegistry::Init()
```

[Разбор связанной реализации](symbols-0344.md#sym-343779)

Комментарий исходника

```
Module lifetime functions
```

<a id="sym-343036"></a>

## UE::UAF::FNodeTemplateRegistry::Destroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateRegistry.h, строка 57 · prototype

```
UE_API void UE::UAF::FNodeTemplateRegistry::Destroy()
```

[Разбор связанной реализации](symbols-0344.md#sym-343780)

<a id="sym-343037"></a>

## UE::UAF::FNodeTemplateRegistry::Swap

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/NodeTemplateRegistry.h, строка 62 · prototype

```
UE_API FNodeTemplateRegistry * UE::UAF::FNodeTemplateRegistry::Swap(FNodeTemplateRegistry * Other)
```

[Разбор связанной реализации](symbols-0344.md#sym-343781)

Комментарий исходника

```
Swaps the global node template registry with the specified instance
Swap it back for the original once tests are done
```

<a id="sym-343038"></a>

## UE::UAF::FTraitInterfaceRegistry::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 28 · prototype

```
UE_API FTraitInterfaceRegistry & UE::UAF::FTraitInterfaceRegistry::Get()
```

[Разбор связанной реализации](symbols-0344.md#sym-343803)

Комментарий исходника

```
Access the global registry
```

<a id="sym-343039"></a>

## UE::UAF::FTraitInterfaceRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 32 · prototype

```
UE_API const ITraitInterface * UE::UAF::FTraitInterfaceRegistry::Find(FTraitInterfaceUID InterfaceUID) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343808)

Комментарий исходника

```
Finds and returns the trait interface associated with the provided trait interface UID.
If the trait interface is not registered, nullptr is returned.
```

<a id="sym-343040"></a>

## UE::UAF::FTraitInterfaceRegistry::Register

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 35 · prototype

```
UE_API void UE::UAF::FTraitInterfaceRegistry::Register(const TSharedPtr<ITraitInterface> & TraitInterface)
```

[Разбор связанной реализации](symbols-0344.md#sym-343809)

Комментарий исходника

```
Registers a trait interface dynamically
```

<a id="sym-343041"></a>

## UE::UAF::FTraitInterfaceRegistry::Unregister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 38 · prototype

```
UE_API void UE::UAF::FTraitInterfaceRegistry::Unregister(const TSharedPtr<ITraitInterface> & TraitInterface)
```

[Разбор связанной реализации](symbols-0344.md#sym-343810)

Комментарий исходника

```
Unregisters a trait intrerface dynamically
```

<a id="sym-343042"></a>

## UE::UAF::FTraitInterfaceRegistry::GetTraitInterfaces

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 41 · prototype

```
UE_API TArray<const ITraitInterface * > UE::UAF::FTraitInterfaceRegistry::GetTraitInterfaces() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343811)

Комментарий исходника

```
Returns a list of all registered trait interfaces
```

<a id="sym-343043"></a>

## UE::UAF::FTraitInterfaceRegistry::GetNum

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 44 · prototype

```
UE_API uint32 UE::UAF::FTraitInterfaceRegistry::GetNum() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343812)

Комментарий исходника

```
Returns the number of registered trait interfaces
```

<a id="sym-343044"></a>

## UE::UAF::FTraitInterfaceRegistry::FTraitInterfaceRegistry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 47 · prototype

```
UE::UAF::FTraitInterfaceRegistry::FTraitInterfaceRegistry()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-343045"></a>

## UE::UAF::FTraitInterfaceRegistry::FTraitInterfaceRegistry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 48 · prototype

```
UE::UAF::FTraitInterfaceRegistry::FTraitInterfaceRegistry(const FTraitInterfaceRegistry &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-343046"></a>

## UE::UAF::FTraitInterfaceRegistry::FTraitInterfaceRegistry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 49 · prototype

```
UE::UAF::FTraitInterfaceRegistry::FTraitInterfaceRegistry(FTraitInterfaceRegistry &&)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-343047"></a>

## UE::UAF::FTraitInterfaceRegistry::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 50 · prototype

```
FTraitInterfaceRegistry & UE::UAF::FTraitInterfaceRegistry::operator =(const FTraitInterfaceRegistry &)
```

Явное объявление · строки 50–50

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-343048"></a>

## UE::UAF::FTraitInterfaceRegistry::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 51 · prototype

```
FTraitInterfaceRegistry & UE::UAF::FTraitInterfaceRegistry::operator =(FTraitInterfaceRegistry &&)
```

Явное объявление · строки 51–51

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-343049"></a>

## UE::UAF::FTraitInterfaceRegistry::StaticRegister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 54 · prototype

```
UE_API void UE::UAF::FTraitInterfaceRegistry::StaticRegister(const TSharedPtr<ITraitInterface> & TraitInterface)
```

[Разбор связанной реализации](symbols-0344.md#sym-343806)

Комментарий исходника

```
Static init lifetime functions
```

<a id="sym-343050"></a>

## UE::UAF::FTraitInterfaceRegistry::StaticUnregister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 55 · prototype

```
UE_API void UE::UAF::FTraitInterfaceRegistry::StaticUnregister(const TSharedPtr<ITraitInterface> & TraitInterface)
```

[Разбор связанной реализации](symbols-0344.md#sym-343807)

<a id="sym-343051"></a>

## UE::UAF::FTraitInterfaceRegistry::Init

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 58 · prototype

```
UE_API void UE::UAF::FTraitInterfaceRegistry::Init()
```

[Разбор связанной реализации](symbols-0344.md#sym-343804)

Комментарий исходника

```
Module lifetime functions
```

<a id="sym-343052"></a>

## UE::UAF::FTraitInterfaceRegistry::Destroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitInterfaceRegistry.h, строка 59 · prototype

```
UE_API void UE::UAF::FTraitInterfaceRegistry::Destroy()
```

[Разбор связанной реализации](symbols-0344.md#sym-343805)

<a id="sym-343053"></a>

## UE::UAF::FTraitReader::FTraitReader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitReader.h, строка 41 · prototype

```
UE_API UE::UAF::FTraitReader::FTraitReader(const TArray<TObjectPtr<UObject>> & InGraphReferencedObjects,const TArray<FSoftObjectPath> & InGraphReferencedSoftObjects,FArchive & Ar)
```

[Разбор связанной реализации](symbols-0344.md#sym-343827)

<a id="sym-343054"></a>

## UE::UAF::FTraitReader::ReadGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitReader.h, строка 43 · prototype

```
UE_API EErrorState UE::UAF::FTraitReader::ReadGraph(TArray<uint8> & GraphSharedData)
```

[Разбор связанной реализации](symbols-0344.md#sym-343828)

<a id="sym-343055"></a>

## UE::UAF::FTraitReader::ResolveNodeHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitReader.h, строка 47 · prototype

```
UE_API FNodeHandle UE::UAF::FTraitReader::ResolveNodeHandle(FNodeHandle NodeHandle) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343835)

Комментарий исходника

```
Takes a node handle representing a node index and resolves it into a node handle representing a shared data offset
Must be called after ReadGraphSharedData as it populates the necessary data
```

<a id="sym-343056"></a>

## UE::UAF::FTraitReader::ResolveTraitHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitReader.h, строка 51 · prototype

```
UE_API FAnimNextTraitHandle UE::UAF::FTraitReader::ResolveTraitHandle(FAnimNextTraitHandle TraitHandle) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343836)

Комментарий исходника

```
Takes a trait handle representing a node index and resolves it into a node handle representing a shared data offset
Must be called after ReadGraphSharedData as it populates the necessary data
```

<a id="sym-343057"></a>

## UE::UAF::FTraitReader::ResolveEntryPointHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitReader.h, строка 55 · prototype

```
UE_API FAnimNextTraitHandle UE::UAF::FTraitReader::ResolveEntryPointHandle(FAnimNextEntryPointHandle EntryPointHandle) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343837)

Комментарий исходника

```
Takes an entry point handle representing a node index and resolves it into a node handle representing a shared data offset
Must be called after ReadGraphSharedData as it populates the necessary data
```

<a id="sym-343058"></a>

## UE::UAF::FTraitReader::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitReader.h, строка 58 · prototype

```
UE_API FArchive & UE::UAF::FTraitReader::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-0344.md#sym-343830)

Комментарий исходника

```
FArchive implementation
```

<a id="sym-343059"></a>

## UE::UAF::FTraitReader::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitReader.h, строка 59 · prototype

```
UE_API FArchive & UE::UAF::FTraitReader::operator <<(FObjectPtr & Obj)
```

[Разбор связанной реализации](symbols-0344.md#sym-343831)

<a id="sym-343060"></a>

## UE::UAF::FTraitReader::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitReader.h, строка 60 · prototype

```
UE_API FArchive & UE::UAF::FTraitReader::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0344.md#sym-343833)

<a id="sym-343061"></a>

## UE::UAF::FTraitReader::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitReader.h, строка 61 · prototype

```
UE_API FArchive & UE::UAF::FTraitReader::operator <<(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0344.md#sym-343834)

<a id="sym-343062"></a>

## UE::UAF::FTraitReader::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitReader.h, строка 62 · prototype

```
UE_API FArchive & UE::UAF::FTraitReader::operator <<(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0344.md#sym-343832)

<a id="sym-343063"></a>

## UE::UAF::FTraitReader::ReadGraphSharedData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitReader.h, строка 66 · prototype

```
UE_API EErrorState UE::UAF::FTraitReader::ReadGraphSharedData(TArray<uint8> & GraphSharedData)
```

[Разбор связанной реализации](symbols-0344.md#sym-343829)

Комментарий исходника

```
Call first to read the graph shared data
```

<a id="sym-343064"></a>

## UE::UAF::FTraitRegistry::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 29 · prototype

```
UE_API FTraitRegistry & UE::UAF::FTraitRegistry::Get()
```

[Разбор связанной реализации](symbols-0344.md#sym-343839)

Комментарий исходника

```
Access the global registry
```

<a id="sym-343065"></a>

## UE::UAF::FTraitRegistry::FindHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 33 · prototype

```
UE_API FTraitRegistryHandle UE::UAF::FTraitRegistry::FindHandle(FTraitUID TraitUID) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343846)

Комментарий исходника

```
Finds and returns the trait handle for the provided trait UID or an invalid
handle if that trait hasn't been registered yet.
```

<a id="sym-343066"></a>

## UE::UAF::FTraitRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 37 · prototype

```
UE_API const FTrait * UE::UAF::FTraitRegistry::Find(FTraitRegistryHandle TraitHandle) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343847)

Комментарий исходника

```
Finds and returns the trait associated with the provided handle.
If the handle is not valid, nullptr is returned.
```

<a id="sym-343067"></a>

## UE::UAF::FTraitRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 41 · prototype

```
UE_API const FTrait * UE::UAF::FTraitRegistry::Find(FTraitUID TraitUID) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343848)

Комментарий исходника

```
Finds and returns the trait associated with the provided trait UID.
If the trait is not registered, nullptr is returned.
```

<a id="sym-343068"></a>

## UE::UAF::FTraitRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 45 · prototype

```
UE_API const FTrait * UE::UAF::FTraitRegistry::Find(const UScriptStruct * TraitSharedDataStruct) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343849)

Комментарий исходника

```
Finds and returns the trait associated with the provided trait shared data UScriptStruct.
If the matching trait is not registered, nullptr is returned.
```

<a id="sym-343069"></a>

## UE::UAF::FTraitRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 49 · prototype

```
UE_API const FTrait * UE::UAF::FTraitRegistry::Find(FName TraitTypeName) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343850)

Комментарий исходника

```
Finds and returns the trait associated with the provided trait name.
If the matching trait is not registered, nullptr is returned.
```

<a id="sym-343070"></a>

## UE::UAF::FTraitRegistry::Register

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 52 · prototype

```
UE_API void UE::UAF::FTraitRegistry::Register(FTrait * Trait)
```

[Разбор связанной реализации](symbols-0344.md#sym-343851)

Комментарий исходника

```
Registers a trait dynamically
```

<a id="sym-343071"></a>

## UE::UAF::FTraitRegistry::Unregister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 55 · prototype

```
UE_API void UE::UAF::FTraitRegistry::Unregister(FTrait * Trait)
```

[Разбор связанной реализации](symbols-0344.md#sym-343852)

Комментарий исходника

```
Unregisters a trait dynamically
```

<a id="sym-343072"></a>

## UE::UAF::FTraitRegistry::GetTraits

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 58 · prototype

```
UE_API TArray<const FTrait * > UE::UAF::FTraitRegistry::GetTraits() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343853)

Комментарий исходника

```
Returns a list of all registered traits
```

<a id="sym-343073"></a>

## UE::UAF::FTraitRegistry::GetNum

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 61 · prototype

```
UE_API uint32 UE::UAF::FTraitRegistry::GetNum() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343854)

Комментарий исходника

```
Returns the number of registered traits
```

<a id="sym-343074"></a>

## UE::UAF::FTraitRegistry::FTraitRegistry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 64 · prototype

```
UE::UAF::FTraitRegistry::FTraitRegistry()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-343075"></a>

## UE::UAF::FTraitRegistry::FTraitRegistry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 65 · prototype

```
UE::UAF::FTraitRegistry::FTraitRegistry(const FTraitRegistry &)
```

Явное объявление · строки 65–65

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-343076"></a>

## UE::UAF::FTraitRegistry::FTraitRegistry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 66 · prototype

```
UE::UAF::FTraitRegistry::FTraitRegistry(FTraitRegistry &&)
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-343077"></a>

## UE::UAF::FTraitRegistry::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 67 · prototype

```
FTraitRegistry & UE::UAF::FTraitRegistry::operator =(const FTraitRegistry &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-343078"></a>

## UE::UAF::FTraitRegistry::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 68 · prototype

```
FTraitRegistry & UE::UAF::FTraitRegistry::operator =(FTraitRegistry &&)
```

Явное объявление · строки 68–68

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-343079"></a>

## UE::UAF::FTraitRegistry::StaticRegister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 71 · prototype

```
UE_API void UE::UAF::FTraitRegistry::StaticRegister(TraitConstructorFunc TraitConstructor)
```

[Разбор связанной реализации](symbols-0344.md#sym-343842)

Комментарий исходника

```
Static init lifetime functions
```

<a id="sym-343080"></a>

## UE::UAF::FTraitRegistry::StaticUnregister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 72 · prototype

```
UE_API void UE::UAF::FTraitRegistry::StaticUnregister(TraitConstructorFunc TraitConstructor)
```

[Разбор связанной реализации](symbols-0344.md#sym-343843)

<a id="sym-343081"></a>

## UE::UAF::FTraitRegistry::AutoRegisterImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 73 · prototype

```
UE_API void UE::UAF::FTraitRegistry::AutoRegisterImpl(TraitConstructorFunc TraitConstructor)
```

[Разбор связанной реализации](symbols-0344.md#sym-343844)

<a id="sym-343082"></a>

## UE::UAF::FTraitRegistry::AutoUnregisterImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 74 · prototype

```
UE_API void UE::UAF::FTraitRegistry::AutoUnregisterImpl(TraitConstructorFunc TraitConstructor)
```

[Разбор связанной реализации](symbols-0344.md#sym-343845)

<a id="sym-343083"></a>

## UE::UAF::FTraitRegistry::Init

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 77 · prototype

```
UE_API void UE::UAF::FTraitRegistry::Init()
```

[Разбор связанной реализации](symbols-0344.md#sym-343840)

Комментарий исходника

```
Module lifetime functions
```

<a id="sym-343084"></a>

## UE::UAF::FTraitRegistry::Destroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitRegistry.h, строка 78 · prototype

```
UE_API void UE::UAF::FTraitRegistry::Destroy()
```

[Разбор связанной реализации](symbols-0344.md#sym-343841)

<a id="sym-343085"></a>

## UE::UAF::FTraitWriter::FTraitWriter

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 41 · prototype

```
UE::UAF::FTraitWriter::FTraitWriter()
```

[Разбор связанной реализации](symbols-0344.md#sym-343870)

<a id="sym-343086"></a>

## UE::UAF::FTraitWriter::RegisterNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 44 · prototype

```
FNodeHandle UE::UAF::FTraitWriter::RegisterNode(const FNodeTemplate & NodeTemplate)
```

[Разбор связанной реализации](symbols-0344.md#sym-343871)

Комментарий исходника

```
Registers an instance of the provided node template and assigns a node handle and node UID to it
```

<a id="sym-343087"></a>

## UE::UAF::FTraitWriter::BeginNodeWriting

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 47 · prototype

```
void UE::UAF::FTraitWriter::BeginNodeWriting()
```

[Разбор связанной реализации](symbols-0344.md#sym-343872)

Комментарий исходника

```
Called before node writing can begin
```

<a id="sym-343088"></a>

## UE::UAF::FTraitWriter::EndNodeWriting

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 50 · prototype

```
void UE::UAF::FTraitWriter::EndNodeWriting()
```

[Разбор связанной реализации](symbols-0344.md#sym-343873)

Комментарий исходника

```
Called once node writing has terminated
```

<a id="sym-343089"></a>

## UE::UAF::FTraitWriter::WriteNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 55 · prototype

```
void UE::UAF::FTraitWriter::WriteNode(const FNodeHandle NodeHandle,const TFunction<FString (uint32 TraitIndex,FName PropertyName)> & GetTraitProperty,const TFunction<uint16 (uint32 TraitIndex,FName PropertyName)> & GetTraitLatentPropertyIndex)
```

[Разбор связанной реализации](symbols-0344.md#sym-343874)

Комментарий исходника

```
Writes out the provided node using the trait properties
Nodes must be written in the same order they were registered in
```

<a id="sym-343090"></a>

## UE::UAF::FTraitWriter::WriteNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 64 · prototype

```
void UE::UAF::FTraitWriter::WriteNode(const FNodeHandle NodeHandle,TFunctionRef<uint16 (uint32 TraitIndex,FName PropertyName)> GetTraitLatentPropertyIndex,TFunctionRef<TConstStructView<FAnimNextTraitSharedData> (uint32 TraitIndex)> GetTraitData)
```

[Разбор связанной реализации](symbols-0344.md#sym-343878)

Комментарий исходника

```
Writes out the provided node using the trait properties
Nodes must be written in the same order they were registered in
```

<a id="sym-343091"></a>

## UE::UAF::FTraitWriter::GetErrorState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 70 · prototype

```
EErrorState UE::UAF::FTraitWriter::GetErrorState() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343881)

Комментарий исходника

```
Returns the error state
```

<a id="sym-343092"></a>

## UE::UAF::FTraitWriter::GetGraphSharedData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 73 · prototype

```
const TArray<uint8> & UE::UAF::FTraitWriter::GetGraphSharedData() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343882)

Комментарий исходника

```
Returns the populated raw graph shared data buffer
```

<a id="sym-343093"></a>

## UE::UAF::FTraitWriter::GetGraphReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 76 · prototype

```
const TArray<UObject * > & UE::UAF::FTraitWriter::GetGraphReferencedObjects() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343883)

Комментарий исходника

```
Returns the list of referenced UObjects in this graph
```

<a id="sym-343094"></a>

## UE::UAF::FTraitWriter::GetGraphReferencedSoftObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 79 · prototype

```
const TArray<FSoftObjectPath> & UE::UAF::FTraitWriter::GetGraphReferencedSoftObjects() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343884)

Комментарий исходника

```
Returns the list of referenced soft objects in this graph
```

<a id="sym-343095"></a>

## UE::UAF::FTraitWriter::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 82 · prototype

```
FArchive & UE::UAF::FTraitWriter::operator <<(UObject * & Obj)
```

[Разбор связанной реализации](symbols-0344.md#sym-343885)

Комментарий исходника

```
FArchive implementation
```

<a id="sym-343096"></a>

## UE::UAF::FTraitWriter::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 83 · prototype

```
FArchive & UE::UAF::FTraitWriter::operator <<(FObjectPtr & Obj)
```

[Разбор связанной реализации](symbols-0344.md#sym-343886)

<a id="sym-343097"></a>

## UE::UAF::FTraitWriter::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 84 · prototype

```
FArchive & UE::UAF::FTraitWriter::operator <<(FSoftObjectPath & Value)
```

[Разбор связанной реализации](symbols-0344.md#sym-343888)

<a id="sym-343098"></a>

## UE::UAF::FTraitWriter::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 85 · prototype

```
FArchive & UE::UAF::FTraitWriter::operator <<(FSoftObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0344.md#sym-343889)

<a id="sym-343099"></a>

## UE::UAF::FTraitWriter::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/TraitCore/TraitWriter.h, строка 86 · prototype

```
FArchive & UE::UAF::FTraitWriter::operator <<(FWeakObjectPtr & Value)
```

[Разбор связанной реализации](symbols-0344.md#sym-343887)

<a id="sym-343100"></a>

## UE::UAF::FBlendByBoolTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendByBool.h, строка 68 · prototype

```
void UE::UAF::FBlendByBoolTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344110)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-343101"></a>

## UE::UAF::FBlendByBoolTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendByBool.h, строка 71 · prototype

```
void UE::UAF::FBlendByBoolTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344111)

Комментарий исходника

```
IUpdateTraversal impl
```

<a id="sym-343102"></a>

## UE::UAF::FBlendByBoolTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendByBool.h, строка 74 · prototype

```
uint32 UE::UAF::FBlendByBoolTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344112)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-343103"></a>

## UE::UAF::FBlendByBoolTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendByBool.h, строка 75 · prototype

```
void UE::UAF::FBlendByBoolTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344113)

<a id="sym-343104"></a>

## UE::UAF::FBlendByBoolTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendByBool.h, строка 78 · prototype

```
float UE::UAF::FBlendByBoolTrait::GetBlendWeight(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344114)

Комментарий исходника

```
IDiscreteBlend impl
```

<a id="sym-343105"></a>

## UE::UAF::FBlendByBoolTrait::GetBlendDestinationChildIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendByBool.h, строка 79 · prototype

```
int32 UE::UAF::FBlendByBoolTrait::GetBlendDestinationChildIndex(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344115)

<a id="sym-343106"></a>

## UE::UAF::FBlendByBoolTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendByBool.h, строка 80 · prototype

```
void UE::UAF::FBlendByBoolTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344116)

<a id="sym-343107"></a>

## UE::UAF::FBlendByBoolTrait::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendByBool.h, строка 81 · prototype

```
void UE::UAF::FBlendByBoolTrait::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344117)

<a id="sym-343108"></a>

## UE::UAF::FBlendByBoolTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendByBool.h, строка 82 · prototype

```
void UE::UAF::FBlendByBoolTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344118)

<a id="sym-343109"></a>

## UE::UAF::FBlendStackCoreTrait::FGraphState::Initialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 130 · prototype

```
void UE::UAF::FBlendStackCoreTrait::FGraphState::Initialize(IBlendStack::FGraphRequest && GraphRequest)
```

Реализация для этой записи пока не установлена.

<a id="sym-343110"></a>

## UE::UAF::FBlendStackCoreTrait::FGraphState::Terminate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 131 · prototype

```
void UE::UAF::FBlendStackCoreTrait::FGraphState::Terminate()
```

[Разбор связанной реализации](symbols-0345.md#sym-344187)

<a id="sym-343111"></a>

## UE::UAF::FBlendStackCoreTrait::FGraphState::GetChildPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 133 · function

```
FWeakTraitPtr UE::UAF::FBlendStackCoreTrait::FGraphState::GetChildPtr() const
```

AST · строки 133–144

```
135 Если (Request.Type == EGraphRequestType::Child)
137   Возвращает ChildPtr
139 Иначе
139   Если (Instance)
141     Возвращает Instance->GraphInstancePtr
143 Возвращает FWeakTraitPtr()
```

<a id="sym-343112"></a>

## UE::UAF::FBlendStackCoreTrait::FGraphState::SetChildPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 146 · function

```
void UE::UAF::FBlendStackCoreTrait::FGraphState::SetChildPtr(FWeakTraitPtr InChildPtr)
```

Выполняет присваивание ChildPtr из InChildPtr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 146–149

```
148 Записывает в ChildPtr значение InChildPtr
```

<a id="sym-343113"></a>

## UE::UAF::FBlendStackCoreTrait::FindFreeGraphIndexOrAdd

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 170 · prototype

```
int32 UE::UAF::FBlendStackCoreTrait::FindFreeGraphIndexOrAdd(FInstanceData & InstanceData)
```

[Разбор связанной реализации](symbols-0345.md#sym-344188)

Комментарий исходника

```
Internal impl
```

<a id="sym-343114"></a>

## UE::UAF::FBlendStackCoreTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 173 · prototype

```
void UE::UAF::FBlendStackCoreTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344189)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-343115"></a>

## UE::UAF::FBlendStackCoreTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 176 · prototype

```
void UE::UAF::FBlendStackCoreTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344193)

Комментарий исходника

```
IUpdateTraversal impl
```

<a id="sym-343116"></a>

## UE::UAF::FBlendStackCoreTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 179 · prototype

```
uint32 UE::UAF::FBlendStackCoreTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344190)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-343117"></a>

## UE::UAF::FBlendStackCoreTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 180 · prototype

```
void UE::UAF::FBlendStackCoreTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344191)

<a id="sym-343118"></a>

## UE::UAF::FBlendStackCoreTrait::GetStackForwardingChild

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 181 · prototype

```
FWeakTraitPtr UE::UAF::FBlendStackCoreTrait::GetStackForwardingChild(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344192)

<a id="sym-343119"></a>

## UE::UAF::FBlendStackCoreTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 184 · prototype

```
float UE::UAF::FBlendStackCoreTrait::GetBlendWeight(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344194)

Комментарий исходника

```
IDiscreteBlend impl
```

<a id="sym-343120"></a>

## UE::UAF::FBlendStackCoreTrait::GetBlendDestinationChildIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 185 · prototype

```
int32 UE::UAF::FBlendStackCoreTrait::GetBlendDestinationChildIndex(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344195)

<a id="sym-343121"></a>

## UE::UAF::FBlendStackCoreTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 186 · prototype

```
void UE::UAF::FBlendStackCoreTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344196)

<a id="sym-343122"></a>

## UE::UAF::FBlendStackCoreTrait::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 187 · prototype

```
void UE::UAF::FBlendStackCoreTrait::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344197)

<a id="sym-343123"></a>

## UE::UAF::FBlendStackCoreTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 188 · prototype

```
void UE::UAF::FBlendStackCoreTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344198)

<a id="sym-343124"></a>

## UE::UAF::FBlendStackCoreTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 191 · prototype

```
float UE::UAF::FBlendStackCoreTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<IInertializerBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344199)

Комментарий исходника

```
IInertializerBlend impl
```

<a id="sym-343125"></a>

## UE::UAF::FBlendStackCoreTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 194 · prototype

```
float UE::UAF::FBlendStackCoreTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344200)

Комментарий исходника

```
ISmoothBlend impl
```

<a id="sym-343126"></a>

## UE::UAF::FBlendStackCoreTrait::GetBlendType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 195 · prototype

```
EAlphaBlendOption UE::UAF::FBlendStackCoreTrait::GetBlendType(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344201)

<a id="sym-343127"></a>

## UE::UAF::FBlendStackCoreTrait::GetCustomBlendCurve

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 196 · prototype

```
UCurveFloat * UE::UAF::FBlendStackCoreTrait::GetCustomBlendCurve(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344202)

<a id="sym-343128"></a>

## UE::UAF::FBlendStackCoreTrait::GetState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 199 · prototype

```
bool UE::UAF::FBlendStackCoreTrait::GetState(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineState & OutTimelineState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344203)

Комментарий исходника

```
ITimeline impl
```

<a id="sym-343129"></a>

## UE::UAF::FBlendStackCoreTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 202 · prototype

```
void UE::UAF::FBlendStackCoreTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344204)

Комментарий исходника

```
IGarbageCollection impl
```

<a id="sym-343130"></a>

## UE::UAF::FBlendStackCoreTrait::PushGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 205 · prototype

```
int32 UE::UAF::FBlendStackCoreTrait::PushGraph(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,IBlendStack::FGraphRequest && GraphRequest) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344205)

Комментарий исходника

```
IBlendStack impl
```

<a id="sym-343131"></a>

## UE::UAF::FBlendStackCoreTrait::GetActiveGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 206 · prototype

```
int32 UE::UAF::FBlendStackCoreTrait::GetActiveGraph(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,IBlendStack::FGraphRequestPtr & OutGraphRequest) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344206)

<a id="sym-343132"></a>

## UE::UAF::FBlendStackCoreTrait::GetActiveGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 207 · prototype

```
int32 UE::UAF::FBlendStackCoreTrait::GetActiveGraphInstance(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,FAnimNextGraphInstance * & OutGraphInstance) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344207)

<a id="sym-343133"></a>

## UE::UAF::FBlendStackCoreTrait::GetGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 208 · prototype

```
IBlendStack::FGraphRequestPtr UE::UAF::FBlendStackCoreTrait::GetGraph(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,int32 InChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344208)

<a id="sym-343134"></a>

## UE::UAF::FBlendStackCoreTrait::GetGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 209 · prototype

```
FAnimNextGraphInstance * UE::UAF::FBlendStackCoreTrait::GetGraphInstance(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,int32 InChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344209)

<a id="sym-343135"></a>

## UE::UAF::FBlendStackCoreTrait::GetBlendProfile

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 212 · prototype

```
const UUAFBlendProfile * UE::UAF::FBlendStackCoreTrait::GetBlendProfile(FExecutionContext & Context,const TTraitBinding<ISmoothBlendPerBone> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344210)

Комментарий исходника

```
ISmoothBlendPerBone impl
```

<a id="sym-343136"></a>

## UE::UAF::FBlendStackCoreTrait::IsHidden

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 215 · function

```
bool UE::UAF::FBlendStackCoreTrait::IsHidden() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 215–215

```
215 Возвращает true
```

<a id="sym-343137"></a>

## UE::UAF::FBlendStackTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 232 · prototype

```
void UE::UAF::FBlendStackTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344211)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-343138"></a>

## UE::UAF::FBlendStackTrait::IsHidden

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 235 · function

```
bool UE::UAF::FBlendStackTrait::IsHidden() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 235–235

```
235 Возвращает false
```

<a id="sym-343139"></a>

## UE::UAF::FBlendStackRequesterTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 252 · prototype

```
void UE::UAF::FBlendStackRequesterTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344212)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-343140"></a>

## UE::UAF::FBlendStackRequesterTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/BlendStackTrait.h, строка 255 · prototype

```
void UE::UAF::FBlendStackRequesterTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344213)

Комментарий исходника

```
IGarbageCollection impl
```

<a id="sym-343141"></a>

## UE::UAF::FCallFunctionTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/CallFunction.h, строка 99 · prototype

```
void UE::UAF::FCallFunctionTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

Комментарий исходника

```
IUpdate impl
```

<a id="sym-343142"></a>

## UE::UAF::FCallFunctionTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/CallFunction.h, строка 100 · prototype

```
void UE::UAF::FCallFunctionTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344228)

<a id="sym-343143"></a>

## UE::UAF::FCallFunctionTrait::PostUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/CallFunction.h, строка 101 · prototype

```
void UE::UAF::FCallFunctionTrait::PostUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344229)

<a id="sym-343144"></a>

## UE::UAF::FCallFunctionTrait::CallFunctionForMatchingSite

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/CallFunction.h, строка 104 · prototype

```
void UE::UAF::FCallFunctionTrait::CallFunctionForMatchingSite(const TTraitBinding<IUpdate> & InBinding,const FTraitUpdateState & InTraitState,EAnimNextCallFunctionCallSite InCallSite) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344230)

Комментарий исходника

```
Calls the RigVM function that is assigned to us
```

<a id="sym-343145"></a>

## UE::UAF::FInputValueTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/InputValueTrait.h, строка 46 · prototype

```
void UE::UAF::FInputValueTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344272)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-343146"></a>

## UE::UAF::FInputValueTrait::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/InputValueTrait.h, строка 47 · prototype

```
void UE::UAF::FInputValueTrait::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344271)

<a id="sym-343147"></a>

## UE::UAF::FInputValueTrait::PreEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/InputValueTrait.h, строка 50 · prototype

```
void UE::UAF::FInputValueTrait::PreEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344274)

Комментарий исходника

```
IEvaluate impl
```

<a id="sym-343148"></a>

## UE::UAF::FInputValueTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/InputValueTrait.h, строка 53 · prototype

```
void UE::UAF::FInputValueTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344276)

Комментарий исходника

```
IUpdateTraversal impl
```

<a id="sym-343149"></a>

## UE::UAF::FInputValueTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/InputValueTrait.h, строка 56 · prototype

```
uint32 UE::UAF::FInputValueTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344278)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-343150"></a>

## UE::UAF::FInputValueTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/InputValueTrait.h, строка 57 · prototype

```
void UE::UAF::FInputValueTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0345.md#sym-344280)

<a id="sym-343151"></a>

## UE::UAF::FInputValueTrait::UpdateInstanceData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Internal/Traits/InputValueTrait.h, строка 59 · prototype

```
const FInstanceData * UE::UAF::FInputValueTrait::UpdateInstanceData(const FTraitBinding & InBinding) const
```

Реализация для этой записи пока не установлена.

<a id="sym-343152"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::StartupModule

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 53 · function

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::StartupModule()
```

AST · строки 53–116

```
56 Вызывает FModuleManager::LoadModuleChecked<IModuleInterface>("UAF")
57 Ветка препроцессора — #if WITH_EDITORONLY_DATA
58   Вызывает FModuleManager::LoadModuleChecked<IModuleInterface>("UAFUncookedOnly")
63 Объявляет — UAnimNextAnimGraphSettings* Settings = GetMutableDefault<UAnimNextAnimGraphSettings>();
64 Вызывает Settings->LoadConfig()
67 Объявляет — FRigVMRegistry& RigVMRegistry = FRigVMRegistry::Get();
68 Объявляет — static TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation> const AllowedObjectTypes[] = { { UUAFAnimGraph::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { USkeletalMeshComponent::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::ClassAndParents }, { UInstancedSkinnedMeshComponent::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::ClassAndParents }, };
75 Вызывает RigVMRegistry.RegisterObjectTypes(AllowedObjectTypes)
77 Объявляет — static UScriptStruct* const AllowedStructTypes[] = { FAnimNextAnimGraph::StaticStruct(), FRigVMTrait_AnimNextPublicVariables::StaticStruct(), FAnimNextInjectionBlendSettings::StaticStruct(), FModifyCurveParameters::StaticStruct(), FAnimNextBoneMapping::StaticStruct(), FUAFCallFunctionInfo::StaticStruct(), FUAFInlineSubGraphInputBinding::StaticStruct() };
88 Вызывает RigVMRegistry.RegisterStructTypes(AllowedStructTypes)
90 Вызывает FTraitRegistry::Init()
91 Вызывает FTraitInterfaceRegistry::Init()
92 Вызывает FNodeTemplateRegistry::Init()
93 Вызывает FAnimGraphFactory::Init()
95 Вызывает RegisterGraphFactories()
96 Вызывает RegisterSystemFactories()
97 Вызывает RegisterAssetData()
99 Ветка препроцессора — #if WITH_ANIMNEXT_CONSOLE_COMMANDS
100   Если (!IsRunningCommandlet())
102     Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("UAF.ListNodeTemplates"), TEXT("Dumps statistics about node templates to the log."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAnimNextAnimGraphModule::ListNodeTemplates), ECVF_Default ))
108     Вызывает ConsoleCommands.Add(IConsoleManager::Get().RegisterConsoleCommand( TEXT("UAF.Systems"), TEXT("Dumps statistics about systems to the log."), FConsoleCommandWithArgsDelegate::CreateRaw(this, &FAnimNextAnimGraphModule::ListAnimationGraphs), ECVF_Default ))
```

<a id="sym-343153"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ShutdownModule

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 118 · function

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ShutdownModule()
```

AST · строки 118–136

```
120 Вызывает UnregisterAssetData()
122 Ветка препроцессора — #if WITH_ANIMNEXT_CONSOLE_COMMANDS
123   Перебор — for (IConsoleObject* Cmd : ConsoleCommands)
125     Вызывает IConsoleManager::Get().UnregisterConsoleObject(Cmd)
127   Вызывает ConsoleCommands.Empty()
130 Вызывает FAnimGraphFactory::Destroy()
131 Вызывает FNodeTemplateRegistry::Destroy()
132 Вызывает FTraitInterfaceRegistry::Destroy()
133 Вызывает FTraitRegistry::Destroy()
135 Вызывает LoadedGraphs.Reset()
```

<a id="sym-343154"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 138 · function

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление Collector.AddReferencedObjects с аргументами LoadedGraphs. Сам вызов записан как отдельная инструкция.

AST · строки 138–141

```
140 Вызывает Collector.AddReferencedObjects(LoadedGraphs)
```

<a id="sym-343155"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::GetReferencerName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 143 · function

```
FString UE::UAF::AnimGraph::FAnimNextAnimGraphModule::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "AnimNextAnimGraphModule". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 143–146

```
145 Возвращает TEXT("AnimNextAnimGraphModule")
```

<a id="sym-343156"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 148 · function

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories()
```

AST · строки 148–233

```
152 Объявляет — FAnimNextFactoryParams Params;
153 Вызывает Params.AddTraitStruct<FBlendStackCoreTraitData>(ETraitVariableMapping::None, 0)
154 Вызывает Params.AddTraitStruct<FBlendSmootherCoreData>(ETraitVariableMapping::None, 0)
155 Вызывает Params.AddTraitStruct<FInjectionSiteTraitData>(ETraitVariableMapping::All, 0)
156 Ветка препроцессора — #if UE_TRACE_ENABLED
157   Вызывает Params.AddInitializeTask([](const UE::UAF::FInstanceTaskContext& InContext) { InContext.GetAssetInstance().SetDebugName(TEXT("Default Graph Host")); })
162 Вызывает FAnimGraphFactory::RegisterAsset<FUAFGraphFactoryAsset_Graph>( MoveTemp(Params), [](const FUAFGraphFactoryAsset_Graph& AssetData, FAnimNextFactoryParams& InOutParams) { ensure(InOutParams.AccessTraitStruct<FInjectionSiteTraitData>(0, [&AssetData, &InOutParams](FInjectionSiteTraitData& InStruct) { InStruct.Graph.Asset = AssetData.AnimationGraph; })); if (AssetData.AnimationGraph != nullptr) { InOutParams.AddPublicVariablesAsset(AssetData.AnimationGraph); // Add the graph's own variables // Copy all references from the graph to our host so users can set variable on graphs for (const TObjectPtr<const UUAFRigVMAsset>& VariableAsset : AssetData.AnimationGraph->ReferencedVariableAssets) { InOutParams.AddPublicVariablesAsset(VariableAsset); } for (const TScriptInterface<const IRigVMRuntimeAssetInterface>& VariableRigVMAsset : AssetData.AnimationGraph-> ReferencedVariableRigVMAssets) { InOutParams.AddPublicVariablesRigVMAsset(VariableRigVMAsset); } for (const TObjectPtr<const UScriptStruct>& VariableStruct : AssetData.AnimationGraph->ReferencedVariableStructs) { InOutParams.AddPublicVariablesStructByType(VariableStruct); } } })
197 Объявляет — FAnimNextFactoryParams Params;
198 Вызывает Params.AddTraitStruct<FSequencePlayerData>(ETraitVariableMapping::All, 0)
199 Вызывает Params.AddTraitStruct<FNotifyDispatcherData>(ETraitVariableMapping::None, 0)
201 Вызывает FAnimGraphFactory::RegisterAsset<FUAFGraphFactoryAsset_Animation>( MoveTemp(Params), [](const FUAFGraphFactoryAsset_Animation& AssetData, FAnimNextFactoryParams& InOutParams) { ensure(InOutParams.AccessTraitStruct<FSequencePlayerData>(0, [&AssetData, &InOutParams](FSequencePlayerData& InStruct) { InStruct.AnimSequence = AssetData.AnimationSequence; InStruct.PlayRate = AssetData.PlayRate; InStruct.LoopMode = AssetData.LoopMode; InStruct.StartPosition = AssetData.CalculateStartTime(); })); })
217 Объявляет — FAnimNextFactoryParams Params;
218 Вызывает Params.AddTraitStruct<FBlendSpacePlayerData>(ETraitVariableMapping::All, 0)
220 Вызывает FAnimGraphFactory::RegisterAsset<FUAFGraphFactoryAsset_BlendSpace>( MoveTemp(Params), [](const FUAFGraphFactoryAsset_BlendSpace& AssetData, FAnimNextFactoryParams& InOutParams) { ensure(InOutParams.AccessTraitStruct<FBlendSpacePlayerData>(0, [&AssetData, &InOutParams](FBlendSpacePlayerData& InStruct) { InStruct.BlendSpace = AssetData.BlendSpace; InStruct.XAxisSamplePoint = AssetData.XAxisSamplePoint; InStruct.YAxisSamplePoint = AssetData.YAxisSamplePoint; InStruct.PlayRate = AssetData.PlayRate; })); })
```

<a id="sym-343157"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 158 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0102(const UE::UAF::FInstanceTaskContext& InContext)
```

Лямбда AST · строки 158–160

```
157 Захват лямбды — []
159 Вызывает InContext.GetAssetInstance().SetDebugName(TEXT("Default Graph Host"))
```

<a id="sym-343158"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 165 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0202(const FUAFGraphFactoryAsset_Graph& AssetData, FAnimNextFactoryParams& InOutParams)
```

Лямбда AST · строки 165–192

```
164 Захват лямбды — []
166 Вызывает ensure(InOutParams.AccessTraitStruct<FInjectionSiteTraitData>(0, [&AssetData, &InOutParams](FInjectionSiteTraitData& InStruct) { InStruct.Graph.Asset = AssetData.AnimationGraph; }))
171 Если (AssetData.AnimationGraph != nullptr)
173   Вызывает InOutParams.AddPublicVariablesAsset(AssetData.AnimationGraph)
176   Перебор — for (const TObjectPtr<const UUAFRigVMAsset>& VariableAsset : AssetData.AnimationGraph->ReferencedVariableAssets)
178     Вызывает InOutParams.AddPublicVariablesAsset(VariableAsset)
181   Перебор — for (const TScriptInterface<const IRigVMRuntimeAssetInterface>& VariableRigVMAsset : AssetData.AnimationGraph-> ReferencedVariableRigVMAssets)
184     Вызывает InOutParams.AddPublicVariablesRigVMAsset(VariableRigVMAsset)
187   Перебор — for (const TObjectPtr<const UScriptStruct>& VariableStruct : AssetData.AnimationGraph->ReferencedVariableStructs)
189     Вызывает InOutParams.AddPublicVariablesStructByType(VariableStruct)
```

<a id="sym-343159"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0202::__anoncdc3129e0302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 167 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0202::__anoncdc3129e0302(FInjectionSiteTraitData& InStruct)
```

Лямбда AST · строки 167–169

```
166 Захват лямбды — [&AssetData, &InOutParams]
168 Записывает в InStruct.Graph.Asset значение AssetData.AnimationGraph
```

<a id="sym-343160"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 204 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0402(const FUAFGraphFactoryAsset_Animation& AssetData, FAnimNextFactoryParams& InOutParams)
```

Лямбда AST · строки 204–212

```
203 Захват лямбды — []
205 Вызывает ensure(InOutParams.AccessTraitStruct<FSequencePlayerData>(0, [&AssetData, &InOutParams](FSequencePlayerData& InStruct) { InStruct.AnimSequence = AssetData.AnimationSequence; InStruct.PlayRate = AssetData.PlayRate; InStruct.LoopMode = AssetData.LoopMode; InStruct.StartPosition = AssetData.CalculateStartTime(); }))
```

<a id="sym-343161"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0402::__anoncdc3129e0502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 206 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0402::__anoncdc3129e0502(FSequencePlayerData& InStruct)
```

Лямбда AST · строки 206–211

```
205 Захват лямбды — [&AssetData, &InOutParams]
207 Записывает в InStruct.AnimSequence значение AssetData.AnimationSequence
208 Записывает в InStruct.PlayRate значение AssetData.PlayRate
209 Записывает в InStruct.LoopMode значение AssetData.LoopMode
210 Записывает в InStruct.StartPosition значение AssetData.CalculateStartTime()
```

<a id="sym-343162"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 223 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0602(const FUAFGraphFactoryAsset_BlendSpace& AssetData, FAnimNextFactoryParams& InOutParams)
```

Лямбда AST · строки 223–231

```
222 Захват лямбды — []
224 Вызывает ensure(InOutParams.AccessTraitStruct<FBlendSpacePlayerData>(0, [&AssetData, &InOutParams](FBlendSpacePlayerData& InStruct) { InStruct.BlendSpace = AssetData.BlendSpace; InStruct.XAxisSamplePoint = AssetData.XAxisSamplePoint; InStruct.YAxisSamplePoint = AssetData.YAxisSamplePoint; InStruct.PlayRate = AssetData.PlayRate; }))
```

<a id="sym-343163"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0602::__anoncdc3129e0702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 225 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories::__anoncdc3129e0602::__anoncdc3129e0702(FBlendSpacePlayerData& InStruct)
```

Лямбда AST · строки 225–230

```
224 Захват лямбды — [&AssetData, &InOutParams]
226 Записывает в InStruct.BlendSpace значение AssetData.BlendSpace
227 Записывает в InStruct.XAxisSamplePoint значение AssetData.XAxisSamplePoint
228 Записывает в InStruct.YAxisSamplePoint значение AssetData.YAxisSamplePoint
229 Записывает в InStruct.PlayRate значение AssetData.PlayRate
```

<a id="sym-343164"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 235 · function

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories()
```

AST · строки 235–322

```
239 Объявляет — FUAFSystemFactoryParams Params;
240 Вызывает Params.AddComponent<FUAFSimplePrePhysicsGraphComponent>()
241 Вызывает Params.AddPublicVariablesStruct<FInjectionSiteTraitData>()
243 Вызывает FSystemFactory::RegisterAsset<FUAFGraphFactoryAsset_Graph>( MoveTemp(Params), [](const FUAFGraphFactoryAsset_Graph& AssetData, FUAFSystemFactoryParams& Params) { ensure(Params.AccessVariablesStruct<FInjectionSiteTraitData>([&AssetData, &Params](FInjectionSiteTraitData& InStruct) { InStruct.Graph.Asset = AssetData.AnimationGraph; })); // Add the same variables as the graph has to the system, so public set variable API will function correctly if (AssetData.AnimationGraph != nullptr) { Params.AddPublicVariablesAsset(AssetData.AnimationGraph); // Add the graph's own variables for (const TObjectPtr<const UUAFRigVMAsset>& VariableAsset : AssetData.AnimationGraph->ReferencedVariableAssets) { Params.AddPublicVariablesAsset(VariableAsset); } for (const TScriptInterface<const IRigVMRuntimeAssetInterface>& VariableRigVMAsset : AssetData.AnimationGraph->ReferencedVariableRigVMAssets) { Params.AddPublicVariablesRigVMAsset(VariableRigVMAsset); } for (const TObjectPtr<const UScriptStruct>& VariableStruct : AssetData.AnimationGraph->ReferencedVariableStructs) { Params.AddPublicVariablesStructByType(VariableStruct); } } })
276 Объявляет — FUAFSystemFactoryParams Params;
277 Вызывает Params.AddComponent<FUAFSimplePrePhysicsGraphComponent>()
278 Вызывает Params.AddPublicVariablesStruct<FInjectionSiteTraitData>()
279 Вызывает Params.AddPublicVariablesStruct<FSequencePlayerData>()
281 Вызывает FSystemFactory::RegisterAsset<FUAFGraphFactoryAsset_Animation>( MoveTemp(Params), [](const FUAFGraphFactoryAsset_Animation& AssetData, FUAFSystemFactoryParams& InOutParams) { ensure(InOutParams.AccessVariablesStruct<FInjectionSiteTraitData>([&AssetData, &InOutParams](FInjectionSiteTraitData& InStruct) { InStruct.Graph.Asset = AssetData.AnimationSequence; })); ensure(InOutParams.AccessVariablesStruct<FSequencePlayerData>([&AssetData, &InOutParams](FSequencePlayerData& InStruct) { InStruct.AnimSequence = AssetData.AnimationSequence; InStruct.LoopMode = AssetData.LoopMode; InStruct.PlayRate = AssetData.PlayRate; InStruct.StartPosition = AssetData.CalculateStartTime(); })); })
302 Объявляет — FUAFSystemFactoryParams Params;
303 Вызывает Params.AddComponent<FUAFSimplePrePhysicsGraphComponent>()
304 Вызывает Params.AddPublicVariablesStruct<FInjectionSiteTraitData>()
305 Вызывает Params.AddPublicVariablesStruct<FBlendSpacePlayerData>()
307 Вызывает FSystemFactory::RegisterAsset<FUAFGraphFactoryAsset_BlendSpace>( MoveTemp(Params), [](const FUAFGraphFactoryAsset_BlendSpace& AssetData, FUAFSystemFactoryParams& InOutParams) { ensure(InOutParams.AccessVariablesStruct<FInjectionSiteTraitData>([&AssetData, &InOutParams](FInjectionSiteTraitData& InStruct) { InStruct.Graph.Asset = AssetData.BlendSpace; })); ensure(InOutParams.AccessVariablesStruct<FBlendSpacePlayerData>([&AssetData, &InOutParams](FBlendSpacePlayerData& InStruct) { InStruct.BlendSpace = AssetData.BlendSpace; })); })
```

<a id="sym-343165"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0802

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 246 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0802(const FUAFGraphFactoryAsset_Graph& AssetData, FUAFSystemFactoryParams& Params)
```

Лямбда AST · строки 246–271

```
245 Захват лямбды — []
247 Вызывает ensure(Params.AccessVariablesStruct<FInjectionSiteTraitData>([&AssetData, &Params](FInjectionSiteTraitData& InStruct) { InStruct.Graph.Asset = AssetData.AnimationGraph; }))
253 Если (AssetData.AnimationGraph != nullptr)
255   Вызывает Params.AddPublicVariablesAsset(AssetData.AnimationGraph)
256   Перебор — for (const TObjectPtr<const UUAFRigVMAsset>& VariableAsset : AssetData.AnimationGraph->ReferencedVariableAssets)
258     Вызывает Params.AddPublicVariablesAsset(VariableAsset)
261   Перебор — for (const TScriptInterface<const IRigVMRuntimeAssetInterface>& VariableRigVMAsset : AssetData.AnimationGraph->ReferencedVariableRigVMAssets)
263     Вызывает Params.AddPublicVariablesRigVMAsset(VariableRigVMAsset)
266   Перебор — for (const TObjectPtr<const UScriptStruct>& VariableStruct : AssetData.AnimationGraph->ReferencedVariableStructs)
268     Вызывает Params.AddPublicVariablesStructByType(VariableStruct)
```

<a id="sym-343166"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0802::__anoncdc3129e0902

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 248 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0802::__anoncdc3129e0902(FInjectionSiteTraitData& InStruct)
```

Лямбда AST · строки 248–250

```
247 Захват лямбды — [&AssetData, &Params]
249 Записывает в InStruct.Graph.Asset значение AssetData.AnimationGraph
```

<a id="sym-343167"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0a02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 284 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0a02(const FUAFGraphFactoryAsset_Animation& AssetData, FUAFSystemFactoryParams& InOutParams)
```

Лямбда AST · строки 284–297

```
283 Захват лямбды — []
285 Вызывает ensure(InOutParams.AccessVariablesStruct<FInjectionSiteTraitData>([&AssetData, &InOutParams](FInjectionSiteTraitData& InStruct) { InStruct.Graph.Asset = AssetData.AnimationSequence; }))
290 Вызывает ensure(InOutParams.AccessVariablesStruct<FSequencePlayerData>([&AssetData, &InOutParams](FSequencePlayerData& InStruct) { InStruct.AnimSequence = AssetData.AnimationSequence; InStruct.LoopMode = AssetData.LoopMode; InStruct.PlayRate = AssetData.PlayRate; InStruct.StartPosition = AssetData.CalculateStartTime(); }))
```

<a id="sym-343168"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0a02::__anoncdc3129e0b02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 286 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0a02::__anoncdc3129e0b02(FInjectionSiteTraitData& InStruct)
```

Лямбда AST · строки 286–288

```
285 Захват лямбды — [&AssetData, &InOutParams]
287 Записывает в InStruct.Graph.Asset значение AssetData.AnimationSequence
```

<a id="sym-343169"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0a02::__anoncdc3129e0c02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 291 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0a02::__anoncdc3129e0c02(FSequencePlayerData& InStruct)
```

Лямбда AST · строки 291–296

```
290 Захват лямбды — [&AssetData, &InOutParams]
292 Записывает в InStruct.AnimSequence значение AssetData.AnimationSequence
293 Записывает в InStruct.LoopMode значение AssetData.LoopMode
294 Записывает в InStruct.PlayRate значение AssetData.PlayRate
295 Записывает в InStruct.StartPosition значение AssetData.CalculateStartTime()
```

<a id="sym-343170"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0d02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 310 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0d02(const FUAFGraphFactoryAsset_BlendSpace& AssetData, FUAFSystemFactoryParams& InOutParams)
```

Лямбда AST · строки 310–320

```
309 Захват лямбды — []
311 Вызывает ensure(InOutParams.AccessVariablesStruct<FInjectionSiteTraitData>([&AssetData, &InOutParams](FInjectionSiteTraitData& InStruct) { InStruct.Graph.Asset = AssetData.BlendSpace; }))
316 Вызывает ensure(InOutParams.AccessVariablesStruct<FBlendSpacePlayerData>([&AssetData, &InOutParams](FBlendSpacePlayerData& InStruct) { InStruct.BlendSpace = AssetData.BlendSpace; }))
```

<a id="sym-343171"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0d02::__anoncdc3129e0e02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 312 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0d02::__anoncdc3129e0e02(FInjectionSiteTraitData& InStruct)
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [&AssetData, &InOutParams]
313 Записывает в InStruct.Graph.Asset значение AssetData.BlendSpace
```

<a id="sym-343172"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0d02::__anoncdc3129e0f02

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 317 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories::__anoncdc3129e0d02::__anoncdc3129e0f02(FBlendSpacePlayerData& InStruct)
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [&AssetData, &InOutParams]
318 Записывает в InStruct.BlendSpace значение AssetData.BlendSpace
```

<a id="sym-343173"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterAssetData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 324 · function

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterAssetData()
```

AST · строки 324–343

```
326 Записывает в UAFAnimGraphClassPath значение FAssetDataFactory::RegisterAsset<FUAFGraphFactoryAsset_Graph, UUAFAnimGraph>( [](const UUAFAnimGraph* AnimGraph) { return FUAFGraphFactoryAsset_Graph(AnimGraph); })
332 Записывает в AnimSequenceClassPath значение FAssetDataFactory::RegisterAsset<FUAFGraphFactoryAsset_Animation, UAnimSequence>( [](const UAnimSequence* AnimSequence) { return FUAFGraphFactoryAsset_Animation(AnimSequence); })
338 Записывает в BlendSpaceClassPath значение FAssetDataFactory::RegisterAsset<FUAFGraphFactoryAsset_BlendSpace, UBlendSpace>( [](const UBlendSpace* BlendSpace) { return FUAFGraphFactoryAsset_BlendSpace(BlendSpace); })
```

<a id="sym-343174"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterAssetData::__anoncdc3129e1002

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 328 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterAssetData::__anoncdc3129e1002(const UUAFAnimGraph* AnimGraph)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — []
329 Возвращает FUAFGraphFactoryAsset_Graph(AnimGraph)
```

<a id="sym-343175"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterAssetData::__anoncdc3129e1102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 334 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterAssetData::__anoncdc3129e1102(const UAnimSequence* AnimSequence)
```

Лямбда AST · строки 334–336

```
333 Захват лямбды — []
335 Возвращает FUAFGraphFactoryAsset_Animation(AnimSequence)
```

<a id="sym-343176"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterAssetData::__anoncdc3129e1202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 340 · function

```
UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterAssetData::__anoncdc3129e1202(const UBlendSpace* BlendSpace)
```

Лямбда AST · строки 340–342

```
339 Захват лямбды — []
341 Возвращает FUAFGraphFactoryAsset_BlendSpace(BlendSpace)
```

<a id="sym-343177"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::UnregisterAssetData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 345 · function

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::UnregisterAssetData()
```

AST · строки 345–350

```
347 Вызывает FAssetDataFactory::UnregisterAsset(UAFAnimGraphClassPath)
348 Вызывает FAssetDataFactory::UnregisterAsset(AnimSequenceClassPath)
349 Вызывает FAssetDataFactory::UnregisterAsset(BlendSpaceClassPath)
```

<a id="sym-343178"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ListNodeTemplates

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 353 · function

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ListNodeTemplates(const TArray<FString> & Args)
```

AST · строки 353–406

```
356 Объявляет — TGuardValue DisableLogTimes(GPrintLogTimes, ELogTimes::None);
359 Объявляет — const ELogVerbosity::Type OldVerbosity = LogAnimation.GetVerbosity();
360 Вызывает LogAnimation.SetVerbosity(ELogVerbosity::All)
362 Объявляет — const FNodeTemplateRegistry& NodeTemplateRegistry = FNodeTemplateRegistry::Get();
363 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
365 Вызывает UE_LOGF(LogAnimation, Log, "===== UAF Node Templates =====")
366 Вызывает UE_LOGF(LogAnimation, Log, "Template Buffer Size: %zu bytes", NodeTemplateRegistry.TemplateBuffer.GetAllocatedSize())
368 Цикл — for (auto It = NodeTemplateRegistry.TemplateUIDToHandleMap.CreateConstIterator(); It; ++It)
370   Объявляет — const FNodeTemplateRegistryHandle Handle = It.Value();
371   Объявляет — const FNodeTemplate* NodeTemplate = NodeTemplateRegistry.Find(Handle);
373   Объявляет — const uint32 NumTraits = NodeTemplate->GetNumTraits();
375   Вызывает UE_LOGF(LogAnimation, Log, "[%x] has %u traits ...", NodeTemplate->GetUID(), NumTraits)
376   Вызывает UE_LOGF(LogAnimation, Log, "    Template Size: %u bytes", NodeTemplate->GetNodeTemplateSize())
377   Вызывает UE_LOGF(LogAnimation, Log, "    Shared Data Size: %u bytes", NodeTemplate->GetNodeSharedDataSize())
378   Вызывает UE_LOGF(LogAnimation, Log, "    Instance Data Size: %u bytes", NodeTemplate->GetNodeInstanceDataSize())
379   Вызывает UE_LOGF(LogAnimation, Log, "    Traits ...")
381   Объявляет — const FTraitTemplate* TraitTemplates = NodeTemplate->GetTraits();
382   Цикл — for (uint32 TraitIndex = 0; TraitIndex < NumTraits; ++TraitIndex)
384     Объявляет — const FTraitTemplate* TraitTemplate = TraitTemplates + TraitIndex;
385     Объявляет — const FTrait* Trait = TraitRegistry.Find(TraitTemplate->GetRegistryHandle());
386     Объявляет — const FString TraitName = Trait != nullptr ? Trait->GetTraitName() : TEXT("<Unknown>");
388     Объявляет — const uint32 NextTraitIndex = TraitIndex + 1;
389     Объявляет — const uint32 EndOfNextTraitSharedData = NextTraitIndex < NumTraits ? TraitTemplates[NextTraitIndex].GetNodeSharedOffset() : NodeTemplate->GetNodeSharedDataSize();
390     Объявляет — const uint32 TraitSharedDataSize = EndOfNextTraitSharedData - TraitTemplate->GetNodeSharedOffset();
392     Объявляет — const uint32 EndOfNextTraitInstanceData = NextTraitIndex < NumTraits ? TraitTemplates[NextTraitIndex].GetNodeInstanceOffset() : NodeTemplate->GetNodeInstanceDataSize();
393     Объявляет — const uint32 TraitInstanceDataSize = EndOfNextTraitInstanceData - TraitTemplate->GetNodeInstanceOffset();
395     Вызывает UE_LOGF(LogAnimation, Log, "            %u: [%x] %ls (%ls)", TraitIndex, TraitTemplate->GetUID().GetUID(), *TraitName, TraitTemplate->GetMode() == ETraitMode::Base ? TEXT("Base") : TEXT("Additive"))
396     Вызывает UE_LOGF(LogAnimation, Log, "                Shared Data: [Offset: %u bytes, Size: %u bytes]", TraitTemplate->GetNodeSharedOffset(), TraitSharedDataSize)
397     Если (TraitTemplate->HasLatentProperties() && Trait != nullptr)
399       Вызывает UE_LOGF(LogAnimation, Log, "                Shared Data Latent Property Handles: [Offset: %u bytes, Count: %u]", TraitTemplate->GetNodeSharedLatentPropertyHandlesOffset(), Trait->GetNumLatentTraitProperties())
401     Вызывает UE_LOGF(LogAnimation, Log, "                Instance Data: [Offset: %u bytes, Size: %u bytes]", TraitTemplate->GetNodeInstanceOffset(), TraitInstanceDataSize)
405 Вызывает LogAnimation.SetVerbosity(OldVerbosity)
```

<a id="sym-343179"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ListAnimationGraphs

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 408 · function

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ListAnimationGraphs(const TArray<FString> & Args)
```

AST с фрагментами · строки 408–511

```
411 Объявляет — TGuardValue DisableLogTimes(GPrintLogTimes, ELogTimes::None);
414 Объявляет — const ELogVerbosity::Type OldVerbosity = LogAnimation.GetVerbosity();
415 Вызывает LogAnimation.SetVerbosity(ELogVerbosity::All)
417 Объявляет — TArray<const UUAFAnimGraph*> AnimationGraphs;
419 Цикл — for (TObjectIterator<UUAFAnimGraph> It; It; ++It)
421   Вызывает AnimationGraphs.Add(*It)
424 Операция — struct FCompareObjectNames { FORCEINLINE bool operator()(const UUAFAnimGraph& Lhs, const UUAFAnimGraph& Rhs) const { return Lhs.GetPathName().Compare(Rhs.GetPathName()) < 0; } }
431 Вызывает AnimationGraphs.Sort(FCompareObjectNames())
433 Объявляет — const FNodeTemplateRegistry& NodeTemplateRegistry = FNodeTemplateRegistry::Get();
434 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
435 Объявляет — const bool bDetailedOutput = true;
437 Вызывает UE_LOGF(LogAnimation, Log, "===== UAF Modules =====")
438 Вызывает UE_LOGF(LogAnimation, Log, "Num Graphs: %u", AnimationGraphs.Num())
440 Перебор — for (const UUAFAnimGraph* AnimationGraph : AnimationGraphs)
442   Объявляет — uint32 TotalInstanceSize = 0;
443   Объявляет — uint32 NumNodes = 0;
446   Объявляет — int32 NodeOffset = 0;
448   Цикл с условием — while (NodeOffset < AnimationGraph->SharedDataBuffer.Num())
450     Объявляет — const FNodeDescription* NodeDesc = reinterpret_cast<const FNodeDescription*>(&AnimationGraph->SharedDataBuffer[NodeOffset]);
452     Обновляет TotalInstanceSize операцией += с NodeDesc->GetNodeInstanceDataSize()
453     Операция — NumNodes++
455     Объявляет — const FNodeTemplate* NodeTemplate = NodeTemplateRegistry.Find(NodeDesc->GetTemplateHandle());
456     Обновляет NodeOffset операцией += с NodeTemplate->GetNodeSharedDataSize()
460   Вызывает UE_LOGF(LogAnimation, Log, "    %ls ...", *AnimationGraph->GetPathName())
461   Вызывает UE_LOGF(LogAnimation, Log, "        Shared Data Size: %.2f KB", double(AnimationGraph->SharedDataBuffer.Num()) / 1024.0)
462   Вызывает UE_LOGF(LogAnimation, Log, "        Max Instance Data Size: %.2f KB", double(TotalInstanceSize) / 1024.0)
463   Вызывает UE_LOGF(LogAnimation, Log, "        Num Nodes: %u", NumNodes)
465   Если (bDetailedOutput)
468     Объявляет — int32 NodeOffset = 0;
470     Цикл с условием — while (NodeOffset < AnimationGraph->SharedDataBuffer.Num())
472       Объявляет — const FNodeDescription* NodeDesc = reinterpret_cast<const FNodeDescription*>(&AnimationGraph->SharedDataBuffer[NodeOffset]);
473       Объявляет — const FNodeTemplate* NodeTemplate = NodeTemplateRegistry.Find(NodeDesc->GetTemplateHandle());
475       Объявляет — const uint32 NumTraits = NodeTemplate->GetNumTraits();
477       Вызывает UE_LOGF(LogAnimation, Log, "        Node %u: [Template %x with %u traits]", NodeDesc->GetUID().GetNodeIndex(), NodeTemplate->GetUID(), NumTraits)
478       Вызывает UE_LOGF(LogAnimation, Log, "            Shared Data: [Offset: %u bytes, Size: %u bytes]", NodeOffset, NodeTemplate->GetNodeSharedDataSize())
479       Вызывает UE_LOGF(LogAnimation, Log, "            Instance Data Size: %u bytes", NodeDesc->GetNodeInstanceDataSize())
480       Вызывает UE_LOGF(LogAnimation, Log, "            Traits ...")
482       Объявляет — const FTraitTemplate* TraitTemplates = NodeTemplate->GetTraits();
483       Цикл — for (uint32 TraitIndex = 0; TraitIndex < NumTraits; ++TraitIndex)
485         Объявляет — const FTraitTemplate* TraitTemplate = TraitTemplates + TraitIndex;
486         Объявляет — const FTrait* Trait = TraitRegistry.Find(TraitTemplate->GetRegistryHandle());
487         Объявляет — const FString TraitName = Trait != nullptr ? Trait->GetTraitName() : TEXT("<Unknown>");
489         Объявляет — const uint32 NextTraitIndex = TraitIndex + 1;
490         Объявляет — const uint32 EndOfNextTraitSharedData = NextTraitIndex < NumTraits ? TraitTemplates[NextTraitIndex].GetNodeSharedOffset() : NodeTemplate->GetNodeSharedDataSize();
491         Объявляет — const uint32 TraitSharedDataSize = EndOfNextTraitSharedData - TraitTemplate->GetNodeSharedOffset();
493         Объявляет — const uint32 EndOfNextTraitInstanceData = NextTraitIndex < NumTraits ? TraitTemplates[NextTraitIndex].GetNodeInstanceOffset() : NodeTemplate->GetNodeInstanceDataSize();
494         Объявляет — const uint32 TraitInstanceDataSize = EndOfNextTraitInstanceData - TraitTemplate->GetNodeInstanceOffset();
496         Вызывает UE_LOGF(LogAnimation, Log, "                    %u: [%x] %ls (%ls)", TraitIndex, TraitTemplate->GetUID().GetUID(), *TraitName, TraitTemplate->GetMode() == ETraitMode::Base ? TEXT("Base") : TEXT("Additive"))
497         Вызывает UE_LOGF(LogAnimation, Log, "                        Shared Data: [Offset: %u bytes, Size: %u bytes]", TraitTemplate->GetNodeSharedOffset(), TraitSharedDataSize)
498         Если (TraitTemplate->HasLatentProperties() && Trait != nullptr)
500           Вызывает UE_LOGF(LogAnimation, Log, "                        Shared Data Latent Property Handles: [Offset: %u bytes, Count: %u]", TraitTemplate->GetNodeSharedLatentPropertyHandlesOffset(), Trait->GetNumLatentTraitProperties())
502         Вызывает UE_LOGF(LogAnimation, Log, "                        Instance Data: [Offset: %u bytes, Size: %u bytes]", TraitTemplate->GetNodeInstanceOffset(), TraitInstanceDataSize)
505       Обновляет NodeOffset операцией += с NodeTemplate->GetNodeSharedDataSize()
510 Вызывает LogAnimation.SetVerbosity(OldVerbosity)
```

<a id="sym-343180"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ListAnimationGraphs::FCompareObjectNames::operator ()

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.cpp, строка 426 · function

```
bool UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ListAnimationGraphs::FCompareObjectNames::operator ()(const UUAFAnimGraph & Lhs,const UUAFAnimGraph & Rhs) const
```

AST · строки 426–429

```
428 Возвращает Lhs.GetPathName().Compare(Rhs.GetPathName()) < 0
```

<a id="sym-343181"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::StartupModule

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.h, строка 21 · prototype

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::StartupModule()
```

[Разбор связанной реализации](symbols-0344.md#sym-343152)

Комментарий исходника

```
IModuleInterface interface
```

<a id="sym-343182"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ShutdownModule

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.h, строка 22 · prototype

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0344.md#sym-343153)

<a id="sym-343183"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.h, строка 25 · prototype

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0344.md#sym-343154)

Комментарий исходника

```
FGCObject interface
```

<a id="sym-343184"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::GetReferencerName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.h, строка 26 · prototype

```
FString UE::UAF::AnimGraph::FAnimNextAnimGraphModule::GetReferencerName() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343155)

<a id="sym-343185"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.h, строка 29 · prototype

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterGraphFactories()
```

[Разбор связанной реализации](symbols-0344.md#sym-343156)

Комментарий исходника

```
Register asset class -> graph factory mappings
```

<a id="sym-343186"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.h, строка 32 · prototype

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterSystemFactories()
```

[Разбор связанной реализации](symbols-0344.md#sym-343164)

Комментарий исходника

```
Register asset class -> system factory mappings
```

<a id="sym-343187"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterAssetData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.h, строка 34 · prototype

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::RegisterAssetData()
```

[Разбор связанной реализации](symbols-0344.md#sym-343173)

<a id="sym-343188"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::UnregisterAssetData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.h, строка 35 · prototype

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::UnregisterAssetData()
```

[Разбор связанной реализации](symbols-0344.md#sym-343177)

<a id="sym-343189"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ListNodeTemplates

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.h, строка 44 · prototype

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ListNodeTemplates(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0344.md#sym-343178)

<a id="sym-343190"></a>

## UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ListAnimationGraphs

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphModule.h, строка 45 · prototype

```
void UE::UAF::AnimGraph::FAnimNextAnimGraphModule::ListAnimationGraphs(const TArray<FString> & Args)
```

[Разбор связанной реализации](symbols-0344.md#sym-343179)

<a id="sym-343191"></a>

## UAnimNextAnimGraphSettings::GetAllowedAssetClasses

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/AnimNextAnimGraphSettings.cpp, строка 9 · function

```
TArray<UClass * > UAnimNextAnimGraphSettings::GetAllowedAssetClasses()
```

AST · строки 9–14

```
11 Объявляет — TArray<UClass*> Array;
12 Записывает в Array значение UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses<FUAFGraphFactoryAsset>()
13 Возвращает Array
```

<a id="sym-343192"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationProgram.cpp, строка 10 · prototype

```
DEFINE_STAT(STAT_AnimNext_EvaluationProgram_Execute)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-343193"></a>

## UE::UAF::FEvaluationProgram::IsEmpty

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationProgram.cpp, строка 14 · function

```
bool UE::UAF::FEvaluationProgram::IsEmpty() const
```

Возвращает результат Tasks.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает Tasks.IsEmpty()
```

<a id="sym-343194"></a>

## UE::UAF::FEvaluationProgram::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationProgram.cpp, строка 19 · function

```
void UE::UAF::FEvaluationProgram::Execute(FEvaluationVM & VM) const
```

AST · строки 19–30

```
21 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_EvaluationProgram_Execute)
23 Если (VM.IsValid())
25   Перебор — for (const TSharedPtr<FAnimNextEvaluationTask>& Task : Tasks)
27     Вызывает Task->Execute(VM)
```

<a id="sym-343195"></a>

## UE::UAF::FEvaluationProgram::ToString

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationProgram.cpp, строка 32 · function

```
FString UE::UAF::FEvaluationProgram::ToString() const
```

AST · строки 32–69

```
34 Объявляет — TStringBuilder<0> Result;
36 Объявляет — FString PropertyValue;
37 Перебор — for (const TSharedPtr<FAnimNextEvaluationTask>& Task : Tasks)
39   Объявляет — const UScriptStruct* TaskStruct = Task->GetStruct();
41   Вызывает Result.Appendf(TEXT("%s\n"), *TaskStruct->GetName())
43   Цикл — for (TFieldIterator<FProperty> It(TaskStruct); It; ++It)
45     Если (const FProperty* Property = *It)
47       Вызывает PropertyValue.Reset()
49       Объявляет — const bool bIsDefaultValue = !Property->ExportText_InContainer(0, PropertyValue, Task.Get(), nullptr, nullptr, PPF_SerializedAsImportText);
51       Если (bIsDefaultValue)
53         Если (Property->IsA<FBoolProperty>())
55           Записывает в PropertyValue значение TEXT("False")
57         Иначе
57           Если (Property->IsA<FNumericProperty>())
59             Записывает в PropertyValue значение TEXT("0")
63       Вызывает Result.Appendf(TEXT("\t%s: %s\n"), *Property->GetName(), *PropertyValue)
68 Возвращает FString(Result)
```

<a id="sym-343196"></a>

## UE::UAF::FEvaluationTaskContext::FEvaluationTaskContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationTaskContext.cpp, строка 10 · prototype

```
UE::UAF::FEvaluationTaskContext::FEvaluationTaskContext()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-343197"></a>

## UE::UAF::FEvaluationTaskContext::FEvaluationTaskContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationTaskContext.cpp, строка 12 · function

```
UE::UAF::FEvaluationTaskContext::FEvaluationTaskContext(TNonNullPtr<const UAbstractSkeletonSetBinding> InSetBinding,const USkeletalMesh * InSkeletalMesh,FName InSetName)
```

AST · строки 12–26

```
14 Если (const FAttributeBindingDataPtr& InBindingData = GAttributeBindingDataCache.GetOrAdd(InSetBinding, InSkeletalMesh))
16   Если (FAttributeNamedSetPtr InNamedSet = InBindingData->FindNamedSet(InSetName))
18     Записывает в SetBinding значение InSetBinding
19     Записывает в SkeletalMesh значение InSkeletalMesh
20     Записывает в Skeleton значение InSetBinding->GetSkeleton()
21     Записывает в BindingData значение InBindingData
22     Записывает в NamedSet значение MoveTemp(InNamedSet)
23     Записывает в DefaultAttributeValues значение NamedSet->GetDefaultAttributeValues()
```

<a id="sym-343198"></a>

## UE::UAF::FEvaluationTaskContext::GetSetBinding

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationTaskContext.cpp, строка 28 · function

```
const UAbstractSkeletonSetBinding * UE::UAF::FEvaluationTaskContext::GetSetBinding() const
```

AST · строки 28–31

```
30 Возвращает SetBinding
```

<a id="sym-343199"></a>

## UE::UAF::FEvaluationTaskContext::GetSkeleton

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationTaskContext.cpp, строка 33 · function

```
const USkeleton * UE::UAF::FEvaluationTaskContext::GetSkeleton() const
```

AST · строки 33–36

```
35 Возвращает Skeleton
```

<a id="sym-343200"></a>

## UE::UAF::FEvaluationTaskContext::GetSkeletalMesh

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationTaskContext.cpp, строка 38 · function

```
const USkeletalMesh * UE::UAF::FEvaluationTaskContext::GetSkeletalMesh() const
```

AST · строки 38–41

```
40 Возвращает SkeletalMesh
```

<a id="sym-343201"></a>

## UE::UAF::FEvaluationTaskContext::GetNamedSet

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationTaskContext.cpp, строка 43 · function

```
const FAttributeNamedSetPtr & UE::UAF::FEvaluationTaskContext::GetNamedSet() const
```

Границы Ctags · строки 43–46

```
45 Возвращает NamedSet
```

<a id="sym-343202"></a>

## UE::UAF::FEvaluationTaskContext::SetNamedSet

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationTaskContext.cpp, строка 48 · function

```
bool UE::UAF::FEvaluationTaskContext::SetNamedSet(FName InSetName)
```

AST · строки 48–62

```
50 Если (BindingData)
52   Если (FAttributeNamedSetPtr InNamedSet = BindingData->FindNamedSet(InSetName))
54     Записывает в NamedSet значение MoveTemp(InNamedSet)
55     Записывает в DefaultAttributeValues значение NamedSet->GetDefaultAttributeValues()
56     Возвращает true
61 Возвращает false
```

<a id="sym-343203"></a>

## UE::UAF::FEvaluationTaskContext::GetDefaultAttributeValues

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationTaskContext.cpp, строка 64 · function

```
const FValueBundlePtr & UE::UAF::FEvaluationTaskContext::GetDefaultAttributeValues() const
```

Границы Ctags · строки 64–67

```
66 Возвращает DefaultAttributeValues
```

<a id="sym-343204"></a>

## UE::UAF::FEvaluationTaskContext::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationTaskContext.cpp, строка 69 · function

```
bool UE::UAF::FEvaluationTaskContext::IsValid() const
```

Результат определяет оператор != для левого операнда SetBinding и правого операнда nullptr.

AST · строки 69–72

```
71 Возвращает SetBinding != nullptr
```

<a id="sym-343205"></a>

## UE::UAF::FEvaluationVMStack::~FEvaluationVMStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 14 · function

```
UE::UAF::FEvaluationVMStack::~FEvaluationVMStack()
```

AST · строки 14–30

```
16 Объявляет — FEvaluationVMStackEntry* EntryPtr = Top;
17 Цикл с условием — while (EntryPtr != nullptr)
19   Если (TypeDestructor)
21     Вызывает TypeDestructor(EntryPtr->GetValuePtr())
24   Объявляет — FEvaluationVMStackEntry* PrevEntryPtr = EntryPtr->Prev;
26   Вызывает FMemory::Free(EntryPtr)
28   Записывает в EntryPtr значение PrevEntryPtr
```

<a id="sym-343206"></a>

## UE::UAF::FEvaluationVM::FEvaluationVM

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 32 · function

```
UE::UAF::FEvaluationVM::FEvaluationVM(EEvaluationFlags InEvaluationFlags,const UE::UAF::FReferencePose & InReferencePose,int32 InCurrentLOD)
```

AST · строки 32–39

```
33 Инициализирует — : ReferencePose(&InReferencePose) , CurrentLOD(InCurrentLOD) , EvaluationFlags(InEvaluationFlags)
38 Вызывает EvaluationContextStack.Push(FEvaluationTaskContext())
```

<a id="sym-343207"></a>

## UE::UAF::FEvaluationVM::FEvaluationVM

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 41 · function

```
UE::UAF::FEvaluationVM::FEvaluationVM(EEvaluationFlags InEvaluationFlags,TNonNullPtr<const UAbstractSkeletonSetBinding> InSetBinding,const USkeletalMesh * InSkeletalMesh,FName InSetName,int32 InCurrentLOD)
```

AST · строки 41–47

```
42 Инициализирует — : ValueTransformerMap(FValueRuntimeRegistry::Get().GetTransformerMap()) , CurrentLOD(InCurrentLOD) , EvaluationFlags(InEvaluationFlags)
46 Вызывает EvaluationContextStack.Push(FEvaluationTaskContext(InSetBinding, InSkeletalMesh, InSetName))
```

<a id="sym-343208"></a>

## UE::UAF::FEvaluationVM::FEvaluationVM

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 50 · function

```
UE::UAF::FEvaluationVM::FEvaluationVM(EEvaluationFlags InEvaluationFlags,const FReferencePose & InReferencePose,const UAbstractSkeletonSetBinding * InSetBinding,const USkeletalMesh * InSkeletalMesh,FName InSetName,int32 InCurrentLOD)
```

AST · строки 50–65

```
51 Инициализирует — : ReferencePose(&InReferencePose) , ValueTransformerMap(FValueRuntimeRegistry::Get().GetTransformerMap()) , CurrentLOD(InCurrentLOD) , EvaluationFlags(InEvaluationFlags)
56 Если (InSetBinding != nullptr)
58   Вызывает EvaluationContextStack.Push(FEvaluationTaskContext(InSetBinding, InSkeletalMesh, InSetName))
60 Иначе
63   Вызывает EvaluationContextStack.Push(FEvaluationTaskContext())
```

<a id="sym-343209"></a>

## UE::UAF::FEvaluationVM::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 67 · function

```
bool UE::UAF::FEvaluationVM::IsValid() const
```

AST · строки 67–70

```
69 Возвращает ReferencePose != nullptr || EvaluationContextStack.Last().IsValid()
```

<a id="sym-343210"></a>

## UE::UAF::FEvaluationVM::Shrink

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 72 · function

```
void UE::UAF::FEvaluationVM::Shrink()
```

AST · строки 72–76

```
74 Вызывает InternalStacks.Shrink()
75 Вызывает EvaluationContextStack.Shrink()
```

<a id="sym-343211"></a>

## UE::UAF::FEvaluationVM::MakeReferenceKeyframe

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 78 · function

```
FKeyframeState UE::UAF::FEvaluationVM::MakeReferenceKeyframe(bool bAdditiveKeyframe) const
```

AST · строки 78–101

```
86 Объявляет — FKeyframeState Keyframe;
88 Если (EnumHasAnyFlags(EvaluationFlags, EEvaluationFlags::Bones) && ReferencePose != nullptr)
90   Объявляет — const bool bInitWithRefPose = true;
92   Вызывает Keyframe.Pose.PrepareForLOD(*ReferencePose, CurrentLOD, bInitWithRefPose, bAdditiveKeyframe)
95 Если (EnumHasAnyFlags(EvaluationFlags, EEvaluationFlags::Curves))
97   Вызывает Keyframe.Curves.SetFilter(&CurveFilter)
100 Возвращает Keyframe
```

<a id="sym-343212"></a>

## UE::UAF::FEvaluationVM::MakeUninitializedKeyframe

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 103 · function

```
FKeyframeState UE::UAF::FEvaluationVM::MakeUninitializedKeyframe(bool bAdditiveKeyframe) const
```

AST · строки 103–120

```
105 Объявляет — FKeyframeState Keyframe;
107 Если (EnumHasAnyFlags(EvaluationFlags, EEvaluationFlags::Bones) && ReferencePose != nullptr)
109   Объявляет — const bool bInitWithRefPose = false;
111   Вызывает Keyframe.Pose.PrepareForLOD(*ReferencePose, CurrentLOD, bInitWithRefPose, bAdditiveKeyframe)
114 Если (EnumHasAnyFlags(EvaluationFlags, EEvaluationFlags::Curves))
116   Вызывает Keyframe.Curves.SetFilter(&CurveFilter)
119 Возвращает Keyframe
```

<a id="sym-343213"></a>

## UE::UAF::FEvaluationVM::GetActiveEvaluationContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 122 · function

```
const FEvaluationTaskContext & UE::UAF::FEvaluationVM::GetActiveEvaluationContext() const
```

Возвращает результат EvaluationContextStack.Last без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 122–125

```
124 Возвращает EvaluationContextStack.Last()
```

<a id="sym-343214"></a>

## UE::UAF::FEvaluationVM::GetActiveNamedSet

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 127 · function

```
const FAttributeNamedSetPtr & UE::UAF::FEvaluationVM::GetActiveNamedSet() const
```

Границы Ctags · строки 127–130

```
129 Возвращает EvaluationContextStack.Last().GetNamedSet()
```

<a id="sym-343215"></a>

## UE::UAF::FEvaluationVM::PushEvaluationContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 132 · function

```
bool UE::UAF::FEvaluationVM::PushEvaluationContext(TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding,const USkeletalMesh * SkeletalMesh,FName SetName)
```

AST · строки 132–143

```
134 Объявляет — FEvaluationTaskContext NewContext(SetBinding, SkeletalMesh, SetName);
135 Если (NewContext.IsValid())
137   Вызывает EvaluationContextStack.Push(MoveTemp(NewContext))
138   Возвращает true
142 Возвращает false
```

<a id="sym-343216"></a>

## UE::UAF::FEvaluationVM::PushEvaluationContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 145 · function

```
bool UE::UAF::FEvaluationVM::PushEvaluationContext(FName SetName)
```

AST · строки 145–157

```
148 Объявляет — FEvaluationTaskContext NewContext = EvaluationContextStack.Last();
149 Если (NewContext.SetNamedSet(SetName))
151   Вызывает EvaluationContextStack.Push(MoveTemp(NewContext))
152   Возвращает true
156 Возвращает false
```

<a id="sym-343217"></a>

## UE::UAF::FEvaluationVM::PopEvaluationContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 159 · function

```
bool UE::UAF::FEvaluationVM::PopEvaluationContext()
```

AST · строки 159–169

```
161 Если (EvaluationContextStack.Num() > 1)
163   Вызывает EvaluationContextStack.Pop(EAllowShrinking::No)
164   Возвращает true
168 Возвращает false
```

<a id="sym-343218"></a>

## UE::UAF::FEvaluationVM::GetTransformerMap

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 171 · function

```
const FValueTransformerMapPtr & UE::UAF::FEvaluationVM::GetTransformerMap() const
```

Границы Ctags · строки 171–174

```
173 Возвращает ValueTransformerMap
```

<a id="sym-343219"></a>

## UE::UAF::FEvaluationVM::GetOrCreateStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 176 · function

```
FEvaluationVMStack & UE::UAF::FEvaluationVM::GetOrCreateStack(const FEvaluationVMStackName & StackName,uint32 TypeID)
```

Границы Ctags · строки 176–188

```
178 Если (FEvaluationVMStack* Stack = InternalStacks.FindByHash(StackName.NameHash, StackName.Name))
180   Возвращает *Stack
183 Объявляет — FEvaluationVMStack& Stack = InternalStacks.AddByHash(StackName.NameHash, StackName.Name, FEvaluationVMStack());
184 Записывает в Stack.Name значение StackName.Name
185 Записывает в Stack.TypeID значение TypeID
187 Возвращает Stack
```

<a id="sym-343220"></a>

## UE::UAF::FEvaluationVM::FindStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 190 · function

```
FEvaluationVMStack * UE::UAF::FEvaluationVM::FindStack(const FEvaluationVMStackName & StackName,uint32 TypeID)
```

AST · строки 190–204

```
192 Объявляет — FEvaluationVMStack* Stack = InternalStacks.FindByHash(StackName.NameHash, StackName.Name);
193 Если (Stack == nullptr)
195   Возвращает nullptr
198 Если (!ensureMsgf(Stack->TypeID == TypeID, TEXT("Type mismatch! This evaluation stack is being queried with a different type than it was created with")))
200   Возвращает nullptr
203 Возвращает Stack
```

<a id="sym-343221"></a>

## UE::UAF::FEvaluationVM::FindStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 206 · function

```
const FEvaluationVMStack * UE::UAF::FEvaluationVM::FindStack(const FEvaluationVMStackName & StackName,uint32 TypeID) const
```

AST · строки 206–220

```
208 Объявляет — const FEvaluationVMStack* Stack = InternalStacks.FindByHash(StackName.NameHash, StackName.Name);
209 Если (Stack == nullptr)
211   Возвращает nullptr
214 Если (!ensureMsgf(Stack->TypeID == TypeID, TEXT("Type mismatch! This evaluation stack is being queried with a different type than it was created with")))
216   Возвращает nullptr
219 Возвращает Stack
```

<a id="sym-343222"></a>

## UE::UAF::FEvaluationVM::PeekValueImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/EvaluationVM.cpp, строка 222 · function

```
const void * UE::UAF::FEvaluationVM::PeekValueImpl(const FEvaluationVMStackName & StackName,uint32 TypeID,uint32 Offset) const
```

AST · строки 222–252

```
224 Объявляет — const FEvaluationVMStack* Stack = FindStack(StackName, TypeID);
225 Если (Stack == nullptr)
228   Возвращает nullptr
231 Объявляет — const FEvaluationVMStackEntry* EntryPtr = Stack->Top;
232 Если (EntryPtr == nullptr)
235   Возвращает nullptr
238 Объявляет — uint32 Count = 0;
239 Цикл с условием — while (EntryPtr != nullptr && Count < Offset)
241   Записывает в EntryPtr значение EntryPtr->Prev
242   Операция — Count++
245 Если (EntryPtr == nullptr)
248   Возвращает nullptr
251 Возвращает EntryPtr->GetValuePtr()
```

<a id="sym-343223"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/KeyframeState.cpp, строка 8 · prototype

```
DEFINE_STAT(STAT_AnimNext_Keyframe_CopyFrom)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-343224"></a>

## UE::UAF::FKeyframeState::CopyFrom

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/KeyframeState.cpp, строка 12 · function

```
void UE::UAF::FKeyframeState::CopyFrom(const FAnimNextGraphLODPose & Source)
```

AST · строки 12–41

```
14 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_Keyframe_CopyFrom)
16 Если (!Source.LODPose.IsValid())
18   Завершает вызов без значения
21 Объявляет — const FReferencePose* SourceRef = Source.LODPose.RefPose;
22 Объявляет — const FReferencePose* TargetRef = Pose.RefPose;
24 Если (SourceRef != nullptr && TargetRef != nullptr && FRemapPoseDataPool::NeedsRemapping(*SourceRef, *TargetRef))
27   Вызывает Pose.SetRefPose(Source.LODPose.IsAdditive())
28   Записывает в Pose.Flags значение Source.LODPose.Flags
30   Объявляет — const FRemapPoseData& RemapData = FRemapPoseDataPool::Get().GetRemapData(*SourceRef, *TargetRef);
31   Вызывает RemapData.RemapBones(Source.LODPose, Pose)
32   Вызывает RemapData.RemapAttributes(Source.LODPose, Source.Attributes, Pose, Attributes)
34 Иначе
36   Вызывает Pose.CopyFrom(Source.LODPose)
37   Вызывает Attributes.CopyFrom(Source.Attributes)
40 Вызывает Curves.CopyFrom(Source.Curves)
```

<a id="sym-343225"></a>

## FSerializableEvaluationProgram::FSerializableEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/SerializableEvaluationProgram.cpp, строка 8 · function

```
FSerializableEvaluationProgram::FSerializableEvaluationProgram(const UE::UAF::FEvaluationProgram & Other)
```

AST · строки 8–15

```
10 Перебор — for (const TSharedPtr<FAnimNextEvaluationTask>& Task : Other.Tasks)
12   Вызывает Tasks.Add(FInstancedStruct(Task->GetStruct()))
13   Вызывает Task->GetStruct()->CopyScriptStruct(Tasks.Last().GetMutableMemory(), &*Task)
```

<a id="sym-343226"></a>

## FAnimNextApplyAdditiveKeyframeTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyAdditiveKeyframe.cpp, строка 14 · function

```
FAnimNextApplyAdditiveKeyframeTask FAnimNextApplyAdditiveKeyframeTask::Make(float BlendWeight)
```

AST · строки 14–20

```
16 Объявляет — FAnimNextApplyAdditiveKeyframeTask Task;
17 Записывает в Task.BlendWeight значение BlendWeight
19 Возвращает Task
```

<a id="sym-343227"></a>

## FAnimNextApplyAdditiveKeyframeTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyAdditiveKeyframe.cpp, строка 22 · function

```
FAnimNextApplyAdditiveKeyframeTask FAnimNextApplyAdditiveKeyframeTask::Make(const FName & AlphaSourceCurveName,const int8 AlphaCurveInputIndex,TFunction<float (float)> InputScaleBiasClampFn)
```

AST · строки 22–29

```
24 Объявляет — FAnimNextApplyAdditiveKeyframeTask Task;
25 Записывает в Task.AlphaSourceCurveName значение AlphaSourceCurveName
26 Записывает в Task.AlphaCurveInputIndex значение AlphaCurveInputIndex
27 Записывает в Task.InputScaleBiasClampFn значение MoveTemp(InputScaleBiasClampFn)
28 Возвращает Task
```

<a id="sym-343228"></a>

## FAnimNextApplyAdditiveKeyframeTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyAdditiveKeyframe.cpp, строка 31 · function

```
void FAnimNextApplyAdditiveKeyframeTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 31–164

```
33 Объявляет — using namespace UE::UAF;
35 Если (VM.GetActiveNamedSet())
37   Объявляет — TUniquePtr<FValueBundle> AdditiveCollection;
38   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, AdditiveCollection))
41     Объявляет — FValueBundleStack Collection(VM.GetActiveNamedSet());
42     Вызывает Collection.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
44     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
45     Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextApplyAdditiveKeyframeTask::Execute: Could not apply additive keyframe - no inputs provided. Pushing a ref pose instead.")
46     Завершает вызов без значения
49   Объявляет — TUniquePtr<FValueBundle> BaseCollection;
50   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, BaseCollection))
54     Объявляет — FValueBundleStack Collection(VM.GetActiveNamedSet());
55     Вызывает Collection.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
57     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
58     Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextApplyAdditiveKeyframeTask::Execute: Could not apply additive keyframe - only a single input was provided. Pushing a ref pose instead.")
59     Завершает вызов без значения
62   Объявляет — const FValueSpace AdditiveSpace = AdditiveCollection->GetValueSpace();
63   Если (!AdditiveSpace.IsAdditive())
66     Объявляет — FValueBundleStack Collection(VM.GetActiveNamedSet());
67     Вызывает Collection.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
69     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
70     Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextApplyAdditiveKeyframeTask::Execute: Could not apply additive keyframe - The expected additive pose was not of an additive type. Pushing a ref pose instead.")
71     Завершает вызов без значения
74   Объявляет — const float AdditiveWeight = GetInterpolationAlpha(*BaseCollection, *AdditiveCollection);
76   Объявляет — bool bConvertBaseToMeshSpace = false;
77   Если (AdditiveSpace.GetMixedSpaceFlags() == EMixedSpaceFlags::MeshRotation)
80     Объявляет — const FValueSpace BaseSpace = BaseCollection->GetValueSpace();
81     Записывает в bConvertBaseToMeshSpace значение BaseSpace.GetMixedSpaceFlags() != EMixedSpaceFlags::MeshRotation
85   Если (bConvertBaseToMeshSpace)
87     Вызывает Transformers::FBoneSpace::LocalToMeshRotation(FPoseValueBundle::From(*BaseCollection), FPoseValueBundle::From(*BaseCollection))
90   Вызывает Transformers::FApplyAdditiveSpace::Apply(VM.GetTransformerMap(), *BaseCollection, *AdditiveCollection, AdditiveWeight, *BaseCollection)
92   Если (bConvertBaseToMeshSpace)
94     Вызывает Transformers::FBoneSpace::MeshRotationToLocal(FPoseValueBundle::From(*BaseCollection), FPoseValueBundle::From(*BaseCollection))
97   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(BaseCollection))
99 Иначе
103   Объявляет — TUniquePtr<FKeyframeState> AdditiveKeyframe;
104   Если (!VM.PopValue(KEYFRAME_STACK_NAME, AdditiveKeyframe))
107     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(VM.MakeReferenceKeyframe(false)))
108     Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextApplyAdditiveKeyframeTask::Execute: Could not apply additive keyframe - no inputs provided. Pushing a ref pose instead.")
109     Завершает вызов без значения
112   Объявляет — TUniquePtr<FKeyframeState> BaseKeyframe;
113   Если (!VM.PopValue(KEYFRAME_STACK_NAME, BaseKeyframe))
117     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(VM.MakeReferenceKeyframe(false)))
118     Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextApplyAdditiveKeyframeTask::Execute: Could not apply additive keyframe - only a single input was provided. Pushing a ref pose instead.")
119     Завершает вызов без значения
122   Если (!AdditiveKeyframe->Pose.IsAdditive())
125     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(VM.MakeReferenceKeyframe(false)))
126     Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextApplyAdditiveKeyframeTask::Execute: Could not apply additive keyframe - The expected additive pose was not of an additive type. Pushing a ref pose instead.")
127     Завершает вызов без значения
130   Объявляет — const float AdditiveWeight = GetInterpolationAlpha(BaseKeyframe.Get(), AdditiveKeyframe.Get());
132   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
134     Вызывает check(BaseKeyframe->Pose.GetNumBones() == AdditiveKeyframe->Pose.GetNumBones())
136     Объявляет — const FTransformArrayView BaseTransformsView = BaseKeyframe->Pose.LocalTransforms.GetView();
138     Если (AdditiveKeyframe->Pose.IsMeshSpaceAdditive())
140       Вызывает BlendWithIdentityAndAccumulateMesh( BaseTransformsView, AdditiveKeyframe->Pose.LocalTransforms.GetConstView(), AdditiveKeyframe->Pose.GetLODBoneIndexToParentLODBoneIndexMap(), AdditiveWeight)
144     Иначе
146       Вызывает BlendWithIdentityAndAccumulate(BaseTransformsView, AdditiveKeyframe->Pose.LocalTransforms.GetConstView(), AdditiveWeight)
149     Вызывает NormalizeRotations(BaseTransformsView)
152   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
154     Вызывает BaseKeyframe->Curves.Accumulate(AdditiveKeyframe->Curves, AdditiveWeight)
157   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
159     Вызывает UE::Anim::Attributes::AccumulateAttributes(AdditiveKeyframe->Attributes, BaseKeyframe->Attributes, AdditiveWeight, AAT_None)
162   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(BaseKeyframe))
```

<a id="sym-343229"></a>

## FAnimNextApplyAdditiveKeyframeTask::GetInterpolationAlpha

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyAdditiveKeyframe.cpp, строка 166 · function

```
float FAnimNextApplyAdditiveKeyframeTask::GetInterpolationAlpha(const UE::UAF::FKeyframeState * KeyframeA,const UE::UAF::FKeyframeState * KeyframeB) const
```

AST · строки 166–185

```
168 Объявляет — float Alpha = BlendWeight;
170 Если (AlphaSourceCurveName != NAME_None && AlphaCurveInputIndex != INDEX_NONE)
172   Если (ensure(KeyframeA != nullptr && KeyframeB != nullptr))
174     Объявляет — const FBlendedCurve& Curves = AlphaCurveInputIndex == 0 ? KeyframeA->Curves : KeyframeB->Curves;
175     Записывает в Alpha значение Curves.Get(AlphaSourceCurveName)
177     Если (InputScaleBiasClampFn.IsSet())
179       Записывает в Alpha значение InputScaleBiasClampFn(Alpha)
184 Возвращает FMath::Clamp(Alpha, 0.0f, 1.0f)
```

<a id="sym-343230"></a>

## FAnimNextApplyAdditiveKeyframeTask::GetInterpolationAlpha

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyAdditiveKeyframe.cpp, строка 187 · function

```
float FAnimNextApplyAdditiveKeyframeTask::GetInterpolationAlpha(const UE::UAF::FValueBundle & CollectionA,const UE::UAF::FValueBundle & CollectionB) const
```

AST · строки 187–223

```
189 Объявляет — using namespace UE::UAF;
191 Объявляет — float Alpha = BlendWeight;
193 Если (AlphaSourceCurveName != NAME_None && AlphaCurveInputIndex != INDEX_NONE)
195   Объявляет — const FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo<FFloatAnimationAttribute>();
196   Объявляет — const FValueBundle& AlphaCurveCollection = AlphaCurveInputIndex == 0 ? CollectionA : CollectionB;
197   Если (const TBoundValueMap<FFloatAnimationAttribute>* FloatMap = AlphaCurveCollection.GetBoundValueMaps().Find<FFloatAnimationAttribute>(MappingKey))
199     Объявляет — const FAttributeTypedSetPtr& TypedSet = FloatMap->GetTypedSet();
200     Если (FAttributeSetIndex CurveIndex = TypedSet->FindIndex(AlphaSourceCurveName))
202       Записывает в Alpha значение (*FloatMap)[CurveIndex].Value
204     Иначе
207       Записывает в Alpha значение 0.0f
210   Иначе
213     Записывает в Alpha значение 0.0f
216   Если (InputScaleBiasClampFn.IsSet())
218     Записывает в Alpha значение InputScaleBiasClampFn(Alpha)
222 Возвращает FMath::Clamp(Alpha, 0.0f, 1.0f)
```

<a id="sym-343231"></a>

## FUAFApplyAdditiveKeyframePerBoneTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyAdditiveKeyframePerBone.cpp, строка 19 · function

```
FUAFApplyAdditiveKeyframePerBoneTask FUAFApplyAdditiveKeyframePerBoneTask::Make(const float BlendWeight,const FBlendSampleData & BlendData,bool bPerBoneDataUsesSkeletonIndex)
```

AST · строки 19–26

```
21 Объявляет — FUAFApplyAdditiveKeyframePerBoneTask Task;
22 Записывает в Task.BlendData значение &BlendData
23 Записывает в Task.BlendWeight значение BlendWeight
24 Записывает в Task.bPerBoneDataUsesSkeletonIndex значение bPerBoneDataUsesSkeletonIndex
25 Возвращает Task
```

<a id="sym-343232"></a>

## FUAFApplyAdditiveKeyframePerBoneTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyAdditiveKeyframePerBone.cpp, строка 28 · function

```
FUAFApplyAdditiveKeyframePerBoneTask FUAFApplyAdditiveKeyframePerBoneTask::Make(const FName & AlphaSourceCurveName,const int8 AlphaCurveInputIndex,TFunction<float (float)> InputScaleBiasClampFn,const FBlendSampleData & BlendData,bool bPerBoneDataUsesSkeletonIndex)
```

AST · строки 28–37

```
30 Объявляет — FUAFApplyAdditiveKeyframePerBoneTask Task;
31 Записывает в Task.AlphaSourceCurveName значение AlphaSourceCurveName
32 Записывает в Task.AlphaCurveInputIndex значение AlphaCurveInputIndex
33 Записывает в Task.InputScaleBiasClampFn значение MoveTemp(InputScaleBiasClampFn)
34 Записывает в Task.BlendData значение &BlendData
35 Записывает в Task.bPerBoneDataUsesSkeletonIndex значение bPerBoneDataUsesSkeletonIndex
36 Возвращает Task
```

<a id="sym-343233"></a>

## FUAFApplyAdditiveKeyframePerBoneTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyAdditiveKeyframePerBone.cpp, строка 39 · function

```
void FUAFApplyAdditiveKeyframePerBoneTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 39–234

```
41 Объявляет — using namespace UE::UAF;
43 Если (BlendData == nullptr || BlendData->PerBoneBlendData.Num() == 0)
46   Вызывает Super::Execute(VM)
47   Завершает вызов без значения
50 Если (VM.GetActiveNamedSet())
53   Объявляет — TUniquePtr<FValueBundle> AdditiveInput;
54   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, AdditiveInput))
57     Завершает вызов без значения
60   Объявляет — TUniquePtr<FValueBundle> BaseInput;
61   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, BaseInput))
65     Объявляет — FValueBundleStack Collection(VM.GetActiveNamedSet());
66     Вызывает Collection.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
68     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
69     Вызывает UE_LOGF(LogAnimation, Warning, "FUAFApplyAdditiveKeyframePerBoneTask::Execute: Could not apply additive keyframe - only a single input was provided. Pushing a ref pose instead.")
70     Завершает вызов без значения
73   Объявляет — const FValueSpace AdditiveSpace = AdditiveInput->GetValueSpace();
74   Если (!AdditiveSpace.IsAdditive())
77     Объявляет — FValueBundleStack Collection(VM.GetActiveNamedSet());
78     Вызывает Collection.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
80     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
81     Вызывает UE_LOGF(LogAnimation, Warning, "FUAFApplyAdditiveKeyframePerBoneTask::Execute: Could not apply additive keyframe - The expected additive pose was not of an additive type. Pushing a ref pose instead.")
82     Завершает вызов без значения
85   Объявляет — const float AdditiveWeight = GetInterpolationAlpha(*BaseInput, *AdditiveInput);
87   Объявляет — UScriptStruct* FloatAttributeType = FFloatAnimationAttribute::StaticStruct();
90   Объявляет — FValueBundleStack PerValueWeights(VM.GetActiveNamedSet());
91   Объявляет — FBoundMapCollection& PerValueWeightMaps = PerValueWeights.GetBoundValueMaps();
93   Цикл — for (auto It = BaseInput->GetBoundValueMaps().CreateConstIterator(); It; ++It)
95     Объявляет — UScriptStruct* AttributeType = It.GetAttributeType();
98     Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo(AttributeType, FloatAttributeType);
100     Объявляет — TBoundValueMap<FFloatAnimationAttribute>* SetWeights = PerValueWeightMaps.Add<FFloatAnimationAttribute>(MappingKey);
102     Если (const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneMap = Cast<FBoneTransformAnimationAttribute>(It.GetMap()))
104       Объявляет — const FAttributeTypedSetPtr& BoneSet = BoneMap->GetTypedSet();
105       Объявляет — const int32 NumBonesInSet = BoneMap->Num();
107       Вызывает check(BlendData->PerBoneBlendData.Num() >= NumBonesInSet)
109       Цикл — for (FAttributeSetIndex SetIndex(0); SetIndex < NumBonesInSet; ++SetIndex)
111         Если (bPerBoneDataUsesSkeletonIndex)
113           Объявляет — const FAttributeBindingIndex BindingIndex = BoneSet->GetBindingIndex(SetIndex);
115           Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex = BindingIndex;
116           Записывает в (*SetWeights)[SetIndex].Value значение TargetSkeletonBoneIndex.IsValid() ? BlendData->PerBoneBlendData[TargetSkeletonBoneIndex.GetInt()] : AdditiveWeight
118         Иначе
120           Записывает в (*SetWeights)[SetIndex].Value значение BlendData->PerBoneBlendData[SetIndex.GetInt()]
124     Иначе
127       Вызывает SetWeights->FillWithValue(FFloatAnimationAttribute{ 1.0f })
131   Объявляет — bool bConvertBaseToMeshSpace = false;
132   Если (AdditiveSpace.GetMixedSpaceFlags() == EMixedSpaceFlags::MeshRotation)
135     Объявляет — const FValueSpace BaseSpace = BaseInput->GetValueSpace();
136     Записывает в bConvertBaseToMeshSpace значение BaseSpace.GetMixedSpaceFlags() != EMixedSpaceFlags::MeshRotation
139   Если (bConvertBaseToMeshSpace)
141     Вызывает Transformers::FBoneSpace::LocalToMeshRotation(FPoseValueBundle::From(*BaseInput), FPoseValueBundle::From(*BaseInput))
144   Вызывает Transformers::FApplyAdditiveSpace::Apply(VM.GetTransformerMap(), *BaseInput, *AdditiveInput, PerValueWeights, AdditiveWeight, *BaseInput)
146   Если (bConvertBaseToMeshSpace)
148     Вызывает Transformers::FBoneSpace::MeshRotationToLocal(FPoseValueBundle::From(*BaseInput), FPoseValueBundle::From(*BaseInput))
151   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(BaseInput))
153 Иначе
156   Объявляет — TUniquePtr<FKeyframeState> AdditiveKeyframe;
157   Если (!VM.PopValue(KEYFRAME_STACK_NAME, AdditiveKeyframe))
160     Завершает вызов без значения
163   Объявляет — TUniquePtr<FKeyframeState> BaseKeyframe;
164   Если (!VM.PopValue(KEYFRAME_STACK_NAME, BaseKeyframe))
168     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(VM.MakeReferenceKeyframe(false)))
169     Вызывает UE_LOGF(LogAnimation, Warning, "FUAFApplyAdditiveKeyframePerBoneTask::Execute: Could not apply additive keyframe - only a single input was provided. Pushing a ref pose instead.")
170     Завершает вызов без значения
173   Если (!AdditiveKeyframe->Pose.IsAdditive())
176     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(VM.MakeReferenceKeyframe(false)))
177     Вызывает UE_LOGF(LogAnimation, Warning, "FUAFApplyAdditiveKeyframePerBoneTask::Execute: Could not apply additive keyframe - The expected additive pose was not of an additive type. Pushing a ref pose instead.")
178     Завершает вызов без значения
181   Объявляет — const float AdditiveWeight = GetInterpolationAlpha(BaseKeyframe.Get(), AdditiveKeyframe.Get());
183   Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexToSkeletonBoneIndexMap = BaseKeyframe->Pose.GetLODBoneIndexToSkeletonBoneIndexMap();
184   Объявляет — const int32 NumLODBones = LODBoneIndexToSkeletonBoneIndexMap.Num();
186   Объявляет — TArray<int32> LODBoneIndexToWeightIndexMap;
187   Вызывает LODBoneIndexToWeightIndexMap.AddUninitialized(NumLODBones)
189   Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
191     Если (bPerBoneDataUsesSkeletonIndex)
193       Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex(LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex]);
194       Записывает в LODBoneIndexToWeightIndexMap[LODBoneIndex] значение TargetSkeletonBoneIndex.GetInt()
196     Иначе
198       Записывает в LODBoneIndexToWeightIndexMap[LODBoneIndex] значение LODBoneIndex
202   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
204     Вызывает check(BaseKeyframe->Pose.GetNumBones() == AdditiveKeyframe->Pose.GetNumBones())
206     Объявляет — const FTransformArrayView BaseTransformsView = BaseKeyframe->Pose.LocalTransforms.GetView();
208     Если (AdditiveKeyframe->Pose.IsMeshSpaceAdditive())
210       Вызывает BlendWithIdentityAndAccumulatePerBoneWeightMesh( BaseTransformsView, AdditiveKeyframe->Pose.LocalTransforms.GetConstView(), AdditiveKeyframe->Pose.GetLODBoneIndexToParentLODBoneIndexMap(), LODBoneIndexToWeightIndexMap, BlendData->PerBoneBlendData, AdditiveWeight)
214     Иначе
216       Вызывает BlendWithIdentityAndAccumulatePerBoneWeight(BaseTransformsView, AdditiveKeyframe->Pose.LocalTransforms.GetConstView(), LODBoneIndexToWeightIndexMap, BlendData->PerBoneBlendData, AdditiveWeight)
219     Вызывает NormalizeRotations(BaseTransformsView)
222   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
224     Вызывает BaseKeyframe->Curves.Accumulate(AdditiveKeyframe->Curves, AdditiveWeight)
227   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
229     Вызывает UE::Anim::Attributes::AccumulateAttributes(AdditiveKeyframe->Attributes, BaseKeyframe->Attributes, AdditiveWeight, AAT_None)
232   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(BaseKeyframe))
```

<a id="sym-343234"></a>

## FUAFApplyAdditiveKeyframeWithBlendMaskTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyAdditiveKeyframePerBone.cpp, строка 236 · function

```
FUAFApplyAdditiveKeyframeWithBlendMaskTask FUAFApplyAdditiveKeyframeWithBlendMaskTask::Make(const float InBlendWeight,const UUAFBlendMask * InBlendMask)
```

AST · строки 236–242

```
238 Объявляет — FUAFApplyAdditiveKeyframeWithBlendMaskTask Task;
239 Записывает в Task.BlendWeight значение InBlendWeight
240 Записывает в Task.BlendMask значение InBlendMask
241 Возвращает Task
```

<a id="sym-343235"></a>

## FUAFApplyAdditiveKeyframeWithBlendMaskTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyAdditiveKeyframePerBone.cpp, строка 244 · function

```
void FUAFApplyAdditiveKeyframeWithBlendMaskTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 244–537

```
246 Объявляет — using namespace UE::UAF;
248 Если (!BlendMask)
251   Вызывает UE_LOGF(LogAnimation, Warning, "UAFApplyAdditiveKeyframeWithBlendMaskTask::Execute: No valid blend profile provided. Falling back to full body additive.")
252   Вызывает Super::Execute(VM)
253   Завершает вызов без значения
256 Объявляет — const USkeleton* SourceSkeleton = BlendMask->GetSkeleton();
257 Объявляет — const UUAFBlendMask::FSkeletonBoneWeightArray& BoneMaskWeights = BlendMask->GetSkeletonBoneWeights();
258 Объявляет — const UUAFBlendMask::FSkeletonCurveWeightArray& CurveMaskWeights = BlendMask->GetSkeletonCurveWeights();
259 Объявляет — const UUAFBlendMask::FSkeletonAttributeWeightArray& AttributeMaskWeights = BlendMask->GetSkeletonAttributeWeights();
261 Если (VM.GetActiveNamedSet())
264   Объявляет — TUniquePtr<FValueBundle> AdditiveInput;
265   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, AdditiveInput))
268     Завершает вызов без значения
271   Объявляет — TUniquePtr<FValueBundle> BaseInput;
272   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, BaseInput))
276     Объявляет — FValueBundleStack Collection(VM.GetActiveNamedSet());
277     Вызывает Collection.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
279     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
280     Вызывает UE_LOGF(LogAnimation, Warning, "UAFApplyAdditiveKeyframeWithBlendMaskTask::Execute: Could not apply additive keyframe - only a single input was provided. Pushing a ref pose instead.")
281     Завершает вызов без значения
284   Объявляет — const FValueSpace AdditiveSpace = AdditiveInput->GetValueSpace();
285   Если (!AdditiveSpace.IsAdditive())
288     Объявляет — FValueBundleStack Collection(VM.GetActiveNamedSet());
289     Вызывает Collection.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
291     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
292     Вызывает UE_LOGF(LogAnimation, Warning, "UAFApplyAdditiveKeyframeWithBlendMaskTask::Execute: Could not apply additive keyframe - The expected additive pose was not of an additive type. Pushing a ref pose instead.")
293     Завершает вызов без значения
296   Объявляет — const float AdditiveWeight = GetInterpolationAlpha(*BaseInput, *AdditiveInput);
298   Объявляет — UScriptStruct* FloatAttributeType = FFloatAnimationAttribute::StaticStruct();
301   Объявляет — FValueBundleStack PerValueWeights(VM.GetActiveNamedSet());
302   Объявляет — FBoundMapCollection& PerValueWeightMaps = PerValueWeights.GetBoundValueMaps();
304   Цикл — for (auto It = BaseInput->GetBoundValueMaps().CreateConstIterator(); It; ++It)
306     Объявляет — UScriptStruct* AttributeType = It.GetAttributeType();
309     Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo(AttributeType, FloatAttributeType);
311     Объявляет — TBoundValueMap<FFloatAnimationAttribute>* SetWeights = PerValueWeightMaps.Add<FFloatAnimationAttribute>(MappingKey);
314     Если (const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneMap = Cast<FBoneTransformAnimationAttribute>(It.GetMap()))
316       Объявляет — const FAttributeTypedSetPtr& BoneSet = BoneMap->GetTypedSet();
317       Объявляет — const int32 NumBonesInSet = BoneMap->Num();
319       Вызывает check(BlendMask->GetSkeletonBoneWeights().Num() >= NumBonesInSet)
321       Объявляет — const USkeleton* TargetSkeleton = VM.GetActiveEvaluationContext().GetSkeleton();
322       Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
324       Цикл — for (FAttributeSetIndex SetIndex(0); SetIndex < NumBonesInSet; ++SetIndex)
326         Объявляет — const FAttributeBindingIndex BindingIndex = BoneSet->GetBindingIndex(SetIndex);
327         Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex = BindingIndex;
328         Объявляет — int32 WeightIndex = TargetSkeletonBoneIndex.GetInt();
330         Если (SkeletonRemapping.IsValid())
332           Объявляет — const FSkeletonPoseBoneIndex SourceSkeletonBoneIndex(SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex.GetInt()));
333           Записывает в WeightIndex значение SourceSkeletonBoneIndex.IsValid() ? SourceSkeletonBoneIndex.GetInt() : INDEX_NONE
335         Операция — ;
337         Записывает в (*SetWeights)[SetIndex].Value значение WeightIndex != INDEX_NONE ? BoneMaskWeights[WeightIndex] : 0.0f
338         Обновляет (*SetWeights)[SetIndex].Value операцией *= с AdditiveWeight
342     Иначе
342       Если (const TBoundValueMap<FFloatAnimationAttribute>* FloatMap = Cast<FFloatAnimationAttribute>(It.GetMap()))
344         Вызывает SetWeights->FillWithValue(FFloatAnimationAttribute{ 0.0f })
347         Объявляет — const FAttributeTypedSetPtr& FloatSet = FloatMap->GetTypedSet();
348         Вызывает CurveMaskWeights.ForEachElement([&FloatSet, SetWeights, AdditiveWeight](const UE::Anim::FCurveElement& Curve) { const FAttributeSetIndex SetIndex = FloatSet->FindIndex(Curve.Name); if (SetIndex.IsValid()) { (*SetWeights)[SetIndex].Value = Curve.Value; (*SetWeights)[SetIndex].Value *= AdditiveWeight; } })
359         Перебор — for (const FBlendProfileStandaloneCachedData::FMaskedAttributeWeight& AttributeWeight : AttributeMaskWeights)
361           Объявляет — const FAttributeSetIndex SetIndex = FloatSet->FindIndex(AttributeWeight.Attribute.GetName());
362           Если (SetIndex.IsValid())
364             Записывает в (*SetWeights)[SetIndex].Value значение AttributeWeight.Weight
365             Обновляет (*SetWeights)[SetIndex].Value операцией *= с AdditiveWeight
369       Иначе
371         Вызывает SetWeights->FillWithValue(FFloatAnimationAttribute{ 0.0f })
373         Объявляет — const FAttributeTypedSetPtr& TypedSet = It.GetMap()->GetTypedSet();
374         Перебор — for (const FBlendProfileStandaloneCachedData::FMaskedAttributeWeight& AttributeWeight : AttributeMaskWeights)
376           Объявляет — const FAttributeSetIndex SetIndex = TypedSet->FindIndex(AttributeWeight.Attribute.GetName());
377           Если (SetIndex.IsValid())
379             Записывает в (*SetWeights)[SetIndex].Value значение AttributeWeight.Weight
385   Объявляет — bool bConvertBaseToMeshSpace = false;
386   Если (AdditiveSpace.GetMixedSpaceFlags() == EMixedSpaceFlags::MeshRotation)
389     Объявляет — const FValueSpace BaseSpace = BaseInput->GetValueSpace();
390     Записывает в bConvertBaseToMeshSpace значение BaseSpace.GetMixedSpaceFlags() != EMixedSpaceFlags::MeshRotation
393   Если (bConvertBaseToMeshSpace)
395     Вызывает Transformers::FBoneSpace::LocalToMeshRotation(FPoseValueBundle::From(*BaseInput), FPoseValueBundle::From(*BaseInput))
398   Вызывает Transformers::FApplyAdditiveSpace::Apply(VM.GetTransformerMap(), *BaseInput, *AdditiveInput, PerValueWeights, AdditiveWeight, *BaseInput)
400   Если (bConvertBaseToMeshSpace)
402     Вызывает Transformers::FBoneSpace::MeshRotationToLocal(FPoseValueBundle::From(*BaseInput), FPoseValueBundle::From(*BaseInput))
405   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(BaseInput))
407 Иначе
410   Объявляет — TUniquePtr<FKeyframeState> AdditiveKeyframe;
411   Если (!VM.PopValue(KEYFRAME_STACK_NAME, AdditiveKeyframe))
414     Завершает вызов без значения
417   Объявляет — TUniquePtr<FKeyframeState> BaseKeyframe;
418   Если (!VM.PopValue(KEYFRAME_STACK_NAME, BaseKeyframe))
422     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(VM.MakeReferenceKeyframe(false)))
423     Вызывает UE_LOGF(LogAnimation, Warning, "UAFApplyAdditiveKeyframeWithBlendMaskTask::Execute: Could not apply additive keyframe - only a single input was provided. Pushing a ref pose instead.")
424     Завершает вызов без значения
427   Если (!AdditiveKeyframe->Pose.IsAdditive())
430     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(VM.MakeReferenceKeyframe(false)))
431     Вызывает UE_LOGF(LogAnimation, Warning, "UAFApplyAdditiveKeyframeWithBlendMaskTask::Execute: Could not apply additive keyframe - The expected additive pose was not of an additive type. Pushing a ref pose instead.")
432     Завершает вызов без значения
435   Объявляет — const float AdditiveWeight = GetInterpolationAlpha(BaseKeyframe.Get(), AdditiveKeyframe.Get());
437   Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexToSkeletonBoneIndexMap = BaseKeyframe->Pose.GetLODBoneIndexToSkeletonBoneIndexMap();
438   Объявляет — const int32 NumLODBones = LODBoneIndexToSkeletonBoneIndexMap.Num();
440   Объявляет — TArray<int32> LODBoneIndexToWeightIndexMap;
441   Вызывает LODBoneIndexToWeightIndexMap.AddUninitialized(NumLODBones)
443   Объявляет — const USkeleton* TargetSkeleton = BaseKeyframe->Pose.GetSkeletonAsset();
444   Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
445   Если (SkeletonRemapping.IsValid())
447     Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
449       Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex(LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex]);
450       Объявляет — const FSkeletonPoseBoneIndex SourceSkeletonBoneIndex(SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex.GetInt()));
452       Записывает в LODBoneIndexToWeightIndexMap[LODBoneIndex] значение SourceSkeletonBoneIndex.IsValid() ? SourceSkeletonBoneIndex.GetInt() : INDEX_NONE
455   Иначе
457     Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
459       Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex(LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex]);
460       Записывает в LODBoneIndexToWeightIndexMap[LODBoneIndex] значение SkeletonBoneIndex.IsValid() ? SkeletonBoneIndex.GetInt() : INDEX_NONE
464   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
466     Вызывает check(BaseKeyframe->Pose.GetNumBones() == AdditiveKeyframe->Pose.GetNumBones())
468     Объявляет — const FTransformArrayView BaseTransformsView = BaseKeyframe->Pose.LocalTransforms.GetView();
470     Если (AdditiveKeyframe->Pose.IsMeshSpaceAdditive())
472       Вызывает BlendWithIdentityAndAccumulatePerBoneWeightMesh( BaseTransformsView, AdditiveKeyframe->Pose.LocalTransforms.GetConstView(), AdditiveKeyframe->Pose.GetLODBoneIndexToParentLODBoneIndexMap(), LODBoneIndexToWeightIndexMap, BoneMaskWeights, AdditiveWeight)
476     Иначе
478       Вызывает BlendWithIdentityAndAccumulatePerBoneWeight(BaseTransformsView, AdditiveKeyframe->Pose.LocalTransforms.GetConstView(), LODBoneIndexToWeightIndexMap, BoneMaskWeights, AdditiveWeight)
481     Вызывает NormalizeRotations(BaseTransformsView)
484   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
486     Если (FAnimWeight::IsRelevant(AdditiveWeight))
488       Объявляет — FBlendedCurve& BaseCurve = BaseKeyframe->Curves;
489       Объявляет — FBlendedCurve& AdditiveCurve = AdditiveKeyframe->Curves;
492       Объявляет — FBlendedCurve MaskedAdditiveCurve;
493       Вызывает UE::Anim::FNamedValueArrayUtils::Intersection(AdditiveCurve, CurveMaskWeights, [&MaskedAdditiveCurve] (const UE::Anim::FCurveElement& InAdditiveElement, const UE::Anim::FCurveElement& InMaskElement) mutable { const float MaskedValue = InAdditiveElement.Value * (InMaskElement.Value); MaskedAdditiveCurve.Add(InAdditiveElement.Name, MaskedValue); })
499       Вызывает AdditiveCurve.Combine(MaskedAdditiveCurve)
502       Вызывает UE::Anim::FNamedValueArrayUtils::Union( BaseCurve, AdditiveCurve, [AdditiveWeight](UE::Anim::FCurveElement& InOutThisElement, const UE::Anim::FCurveElement& InAdditiveCurveElement, UE::Anim::ENamedValueUnionFlags InFlags) { if (InFlags == UE::Anim::ENamedValueUnionFlags::ValidArg0 || InFlags == UE::Anim::ENamedValueUnionFlags::ValidArg1) { InOutThisElement.Value += InAdditiveCurveElement.Value * AdditiveWeight; InOutThisElement.Flags |= InAdditiveCurveElement.Flags; } })
517   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
520     Объявляет — UE::Anim::FStackAttributeContainer& BaseAttributes = BaseKeyframe->Attributes;
521     Объявляет — UE::Anim::FStackAttributeContainer& AdditiveAttributes = AdditiveKeyframe->Attributes;
524     Объявляет — TMap<UE::Anim::FAttributeId, float> AttributeMaskTotalWeights;
525     Перебор — for (const FBlendProfileStandaloneCachedData::FMaskedAttributeWeight& AttributeWeight : AttributeMaskWeights)
527       Вызывает AttributeMaskTotalWeights.Emplace(AttributeWeight.Attribute, AttributeWeight.Weight * AdditiveWeight)
531     Объявляет — const EAdditiveAnimationType AdditiveAnimationType = AdditiveKeyframe->Pose.IsMeshSpaceAdditive() ? AAT_RotationOffsetMeshSpace : AAT_LocalSpaceBase;
532     Вызывает UE::Anim::Attributes::AccumulateAttributesWithOverrideWeights(AdditiveAttributes, BaseAttributes, AttributeMaskTotalWeights, AdditiveWeight, AdditiveAnimationType)
535   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(BaseKeyframe))
```

<a id="sym-343236"></a>

## FUAFApplyAdditiveKeyframeWithBlendMaskTask::Execute::__anon7f6b4c0b0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyAdditiveKeyframePerBone.cpp, строка 349 · function

```
FUAFApplyAdditiveKeyframeWithBlendMaskTask::Execute::__anon7f6b4c0b0102(const UE::Anim::FCurveElement& Curve)
```

Лямбда AST · строки 349–356

```
348 Захват лямбды — [&FloatSet, SetWeights, AdditiveWeight]
350 Объявляет — const FAttributeSetIndex SetIndex = FloatSet->FindIndex(Curve.Name);
351 Если (SetIndex.IsValid())
353   Записывает в (*SetWeights)[SetIndex].Value значение Curve.Value
354   Обновляет (*SetWeights)[SetIndex].Value операцией *= с AdditiveWeight
```

<a id="sym-343237"></a>

## FUAFApplyAdditiveKeyframeWithBlendMaskTask::Execute::__anon7f6b4c0b0202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyAdditiveKeyframePerBone.cpp, строка 494 · function

```
FUAFApplyAdditiveKeyframeWithBlendMaskTask::Execute::__anon7f6b4c0b0202(const UE::Anim::FCurveElement& InAdditiveElement, const UE::Anim::FCurveElement& InMaskElement)
```

Лямбда AST · строки 494–497

```
493 Захват лямбды — [&MaskedAdditiveCurve]
495 Объявляет — const float MaskedValue = InAdditiveElement.Value * (InMaskElement.Value);
496 Вызывает MaskedAdditiveCurve.Add(InAdditiveElement.Name, MaskedValue)
```

<a id="sym-343238"></a>

## FUAFApplyAdditiveKeyframeWithBlendMaskTask::Execute::__anon7f6b4c0b0302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyAdditiveKeyframePerBone.cpp, строка 506 · function

```
FUAFApplyAdditiveKeyframeWithBlendMaskTask::Execute::__anon7f6b4c0b0302(UE::Anim::FCurveElement& InOutThisElement, const UE::Anim::FCurveElement& InAdditiveCurveElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 506–513

```
505 Захват лямбды — [AdditiveWeight]
507 Если (InFlags == UE::Anim::ENamedValueUnionFlags::ValidArg0 || InFlags == UE::Anim::ENamedValueUnionFlags::ValidArg1)
509   Обновляет InOutThisElement.Value операцией += с InAdditiveCurveElement.Value * AdditiveWeight
510   Обновляет InOutThisElement.Flags операцией |= с InAdditiveCurveElement.Flags
```

<a id="sym-343239"></a>

## UE::UAF::FPushNamedSetTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyNamedSetTask.cpp, строка 11 · function

```
FPushNamedSetTask UE::UAF::FPushNamedSetTask::Make(FName SetName)
```

AST · строки 11–16

```
13 Объявляет — FPushNamedSetTask Task;
14 Записывает в Task.SetName значение SetName
15 Возвращает Task
```

<a id="sym-343240"></a>

## UE::UAF::FPushNamedSetTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyNamedSetTask.cpp, строка 18 · function

```
void UE::UAF::FPushNamedSetTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 18–30

```
21 Если (!VM.GetActiveNamedSet())
23   Завершает вызов без значения
26 Если (!VM.PushEvaluationContext(SetName))
28   Вызывает UE_LOGF(LogAnimation, Warning, "FPushNamedSetTask::Execute: Could not push new Named Set, set was not found in current binding.")
```

<a id="sym-343241"></a>

## UE::UAF::FPopNamedSetTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyNamedSetTask.cpp, строка 32 · function

```
FPopNamedSetTask UE::UAF::FPopNamedSetTask::Make(FName ExpectedSetName)
```

AST · строки 32–37

```
34 Объявляет — FPopNamedSetTask Task;
35 Записывает в Task.ExpectedSetName значение ExpectedSetName
36 Возвращает Task
```

<a id="sym-343242"></a>

## UE::UAF::FPopNamedSetTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ApplyNamedSetTask.cpp, строка 39 · function

```
void UE::UAF::FPopNamedSetTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 39–55

```
42 Если (!VM.GetActiveNamedSet())
44   Завершает вызов без значения
47 Объявляет — const FName ActiveSetName = VM.GetActiveEvaluationContext().GetNamedSet()->GetName();
48 Если (ActiveSetName != ExpectedSetName)
50   Вызывает UE_LOGF(LogAnimation, Warning, "FPopNamedSetTask::Execute: Could not pop active Named Set, the expected set to pop was not active.")
51   Завершает вызов без значения
54 Вызывает VM.PopEvaluationContext()
```

<a id="sym-343243"></a>

## FAnimNextBlendTwoKeyframesTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframes.cpp, строка 17 · function

```
FAnimNextBlendTwoKeyframesTask FAnimNextBlendTwoKeyframesTask::Make(float InterpolationAlpha)
```

AST · строки 17–23

```
19 Объявляет — FAnimNextBlendTwoKeyframesTask Task;
20 Записывает в Task.InterpolationAlpha значение InterpolationAlpha
22 Возвращает Task
```

<a id="sym-343244"></a>

## FAnimNextBlendTwoKeyframesTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframes.cpp, строка 25 · function

```
FAnimNextBlendTwoKeyframesTask FAnimNextBlendTwoKeyframesTask::Make(const FName & AlphaSourceCurveName,const int8 AlphaCurveInputIndex,TFunction<float (float)> InputScaleBiasClampFn)
```

AST · строки 25–32

```
27 Объявляет — FAnimNextBlendTwoKeyframesTask Task;
28 Записывает в Task.AlphaSourceCurveName значение AlphaSourceCurveName
29 Записывает в Task.AlphaCurveInputIndex значение AlphaCurveInputIndex
30 Записывает в Task.InputScaleBiasClampFn значение MoveTemp(InputScaleBiasClampFn)
31 Возвращает Task
```

<a id="sym-343245"></a>

## FAnimNextBlendTwoKeyframesTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframes.cpp, строка 34 · function

```
void FAnimNextBlendTwoKeyframesTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 34–144

```
36 Объявляет — using namespace UE::UAF;
38 Если (VM.GetActiveNamedSet())
42   Объявляет — TUniquePtr<FValueBundle> CollectionB;
43   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, CollectionB))
46     Завершает вызов без значения
49   Объявляет — TUniquePtr<FValueBundle> CollectionA;
50   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, CollectionA))
53     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(CollectionB))
54     Завершает вызов без значения
57   Объявляет — const float WeightOfPoseB = GetInterpolationAlpha(*CollectionA, *CollectionB);
59   Если (!FAnimWeight::IsRelevant(WeightOfPoseB))
61     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(CollectionA))
63   Иначе
63     Если (FAnimWeight::IsFullWeight(WeightOfPoseB))
65       Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(CollectionB))
67     Иначе
71       Вызывает check(CollectionA->GetNamedSet() == CollectionB->GetNamedSet())
73       Вызывает Transformers::FInterpolate::Apply(VM.GetTransformerMap(), *CollectionA, *CollectionB, WeightOfPoseB, *CollectionA)
74       Вызывает Transformers::FSanitize::Apply(VM.GetTransformerMap(), *CollectionA)
76       Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(CollectionA))
79 Иначе
83   Объявляет — TUniquePtr<FKeyframeState> KeyframeB;
84   Если (!VM.PopValue(KEYFRAME_STACK_NAME, KeyframeB))
87     Завершает вызов без значения
90   Объявляет — TUniquePtr<FKeyframeState> KeyframeA;
91   Если (!VM.PopValue(KEYFRAME_STACK_NAME, KeyframeA))
94     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeB))
95     Завершает вызов без значения
98   Объявляет — const float WeightOfPoseB = GetInterpolationAlpha(KeyframeA.Get(), KeyframeB.Get());
100   Если (!FAnimWeight::IsRelevant(WeightOfPoseB))
102     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeA))
104   Иначе
104     Если (FAnimWeight::IsFullWeight(WeightOfPoseB))
106       Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeB))
108     Иначе
110       Объявляет — const float WeightOfPoseA = 1.0f - WeightOfPoseB;
112       Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
114         Вызывает check(KeyframeA->Pose.GetNumBones() == KeyframeB->Pose.GetNumBones())
116         Объявляет — const FTransformArrayView KeyframeBTransformsView = KeyframeB->Pose.LocalTransforms.GetView();
118         Вызывает BlendOverwriteWithScale(KeyframeBTransformsView, KeyframeB->Pose.LocalTransforms.GetConstView(), WeightOfPoseB)
119         Вызывает BlendAddWithScale(KeyframeBTransformsView, KeyframeA->Pose.LocalTransforms.GetConstView(), WeightOfPoseA)
122         Вызывает NormalizeRotations(KeyframeBTransformsView)
125       Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
128         Объявляет — FBlendedCurve Result;
129         Вызывает Result.Lerp(KeyframeA->Curves, KeyframeB->Curves, WeightOfPoseB)
131         Записывает в KeyframeB->Curves значение MoveTemp(Result)
134       Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
136         Объявляет — UE::Anim::FStackAttributeContainer OutputAttributes;
137         Вызывает UE::Anim::Attributes::BlendAttributes({ KeyframeA->Attributes, KeyframeB->Attributes }, { WeightOfPoseA, WeightOfPoseB }, { 0, 1 }, OutputAttributes)
138         Вызывает KeyframeB->Attributes.MoveFrom(OutputAttributes)
141       Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeB))
```

<a id="sym-343246"></a>

## FAnimNextBlendTwoKeyframesTask::GetInterpolationAlpha

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframes.cpp, строка 146 · function

```
float FAnimNextBlendTwoKeyframesTask::GetInterpolationAlpha(const UE::UAF::FKeyframeState * KeyframeA,const UE::UAF::FKeyframeState * KeyframeB) const
```

AST · строки 146–165

```
148 Объявляет — float Alpha = InterpolationAlpha;
150 Если (AlphaSourceCurveName != NAME_None && AlphaCurveInputIndex != INDEX_NONE)
152   Если (ensure(KeyframeA != nullptr && KeyframeB != nullptr))
154     Объявляет — const FBlendedCurve& Curves = AlphaCurveInputIndex == 0 ? KeyframeA->Curves : KeyframeB->Curves;
155     Записывает в Alpha значение Curves.Get(AlphaSourceCurveName)
157     Если (InputScaleBiasClampFn.IsSet())
159       Записывает в Alpha значение InputScaleBiasClampFn(Alpha)
164 Возвращает FMath::Clamp(Alpha, 0.0f, 1.0f)
```

<a id="sym-343247"></a>

## FAnimNextBlendTwoKeyframesTask::GetInterpolationAlpha

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframes.cpp, строка 167 · function

```
float FAnimNextBlendTwoKeyframesTask::GetInterpolationAlpha(const UE::UAF::FValueBundle & CollectionA,const UE::UAF::FValueBundle & CollectionB) const
```

AST · строки 167–203

```
169 Объявляет — using namespace UE::UAF;
171 Объявляет — float Alpha = InterpolationAlpha;
173 Если (AlphaSourceCurveName != NAME_None && AlphaCurveInputIndex != INDEX_NONE)
175   Объявляет — const FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo<FFloatAnimationAttribute>();
176   Объявляет — const FValueBundle& AlphaCurveCollection = AlphaCurveInputIndex == 0 ? CollectionA : CollectionB;
177   Если (const TBoundValueMap<FFloatAnimationAttribute>* FloatMap = AlphaCurveCollection.GetBoundValueMaps().Find<FFloatAnimationAttribute>(MappingKey))
179     Объявляет — const FAttributeTypedSetPtr& TypedSet = FloatMap->GetTypedSet();
180     Если (FAttributeSetIndex CurveIndex = TypedSet->FindIndex(AlphaSourceCurveName))
182       Записывает в Alpha значение (*FloatMap)[CurveIndex].Value
184     Иначе
187       Записывает в Alpha значение 0.0f
190   Иначе
193     Записывает в Alpha значение 0.0f
196   Если (InputScaleBiasClampFn.IsSet())
198     Записывает в Alpha значение InputScaleBiasClampFn(Alpha)
202 Возвращает FMath::Clamp(Alpha, 0.0f, 1.0f)
```

<a id="sym-343248"></a>

## FAnimNextBlendOverwriteKeyframeWithScaleTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframes.cpp, строка 207 · function

```
FAnimNextBlendOverwriteKeyframeWithScaleTask FAnimNextBlendOverwriteKeyframeWithScaleTask::Make(float ScaleFactor)
```

AST · строки 207–213

```
209 Объявляет — FAnimNextBlendOverwriteKeyframeWithScaleTask Task;
210 Записывает в Task.ScaleFactor значение ScaleFactor
212 Возвращает Task
```

<a id="sym-343249"></a>

## FAnimNextBlendOverwriteKeyframeWithScaleTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframes.cpp, строка 215 · function

```
void FAnimNextBlendOverwriteKeyframeWithScaleTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 215–264

```
217 Объявляет — using namespace UE::UAF;
219 Если (VM.GetActiveNamedSet())
221   Объявляет — TUniquePtr<FValueBundle> Collection;
222   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, Collection))
225     Завершает вызов без значения
230   Вызывает Transformers::FOverwrite::Apply(VM.GetTransformerMap(), *Collection, ScaleFactor, *Collection)
232   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(Collection))
234 Иначе
236   Объявляет — TUniquePtr<FKeyframeState> Keyframe;
237   Если (!VM.PopValue(KEYFRAME_STACK_NAME, Keyframe))
240     Завершает вызов без значения
243   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
245     Вызывает BlendOverwriteWithScale(Keyframe->Pose.LocalTransforms.GetView(), Keyframe->Pose.LocalTransforms.GetConstView(), ScaleFactor)
248   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
251     Объявляет — FBlendedCurve Result;
252     Вызывает Result.Override(Keyframe->Curves, ScaleFactor)
254     Записывает в Keyframe->Curves значение MoveTemp(Result)
257   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
259     Вызывает UE::Anim::Attributes::OverrideAttributes(Keyframe->Attributes, Keyframe->Attributes, ScaleFactor)
262   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(Keyframe))
```

<a id="sym-343250"></a>

## FAnimNextBlendAddKeyframeWithScaleTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframes.cpp, строка 268 · function

```
FAnimNextBlendAddKeyframeWithScaleTask FAnimNextBlendAddKeyframeWithScaleTask::Make(float ScaleFactor)
```

AST · строки 268–274

```
270 Объявляет — FAnimNextBlendAddKeyframeWithScaleTask Task;
271 Записывает в Task.ScaleFactor значение ScaleFactor
273 Возвращает Task
```

<a id="sym-343251"></a>

## FAnimNextBlendAddKeyframeWithScaleTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframes.cpp, строка 276 · function

```
void FAnimNextBlendAddKeyframeWithScaleTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 276–345

```
278 Объявляет — using namespace UE::UAF;
280 Если (VM.GetActiveNamedSet())
284   Объявляет — TUniquePtr<FValueBundle> CollectionB;
285   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, CollectionB))
288     Завершает вызов без значения
291   Объявляет — TUniquePtr<FValueBundle> CollectionA;
292   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, CollectionA))
295     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(CollectionB))
296     Завершает вызов без значения
301   Вызывает check(CollectionA->GetNamedSet() == CollectionB->GetNamedSet())
303   Вызывает Transformers::FAccumulate::Apply(VM.GetTransformerMap(), *CollectionB, *CollectionA, ScaleFactor, *CollectionB)
305   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(CollectionB))
307 Иначе
311   Объявляет — TUniquePtr<FKeyframeState> KeyframeB;
312   Если (!VM.PopValue(KEYFRAME_STACK_NAME, KeyframeB))
315     Завершает вызов без значения
318   Объявляет — TUniquePtr<FKeyframeState> KeyframeA;
319   Если (!VM.PopValue(KEYFRAME_STACK_NAME, KeyframeA))
322     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeB))
323     Завершает вызов без значения
326   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
328     Вызывает check(KeyframeA->Pose.GetNumBones() == KeyframeB->Pose.GetNumBones())
330     Вызывает BlendAddWithScale(KeyframeB->Pose.LocalTransforms.GetView(), KeyframeA->Pose.LocalTransforms.GetConstView(), ScaleFactor)
333   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
335     Вызывает KeyframeB->Curves.Accumulate(KeyframeA->Curves, ScaleFactor)
338   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
340     Вызывает UE::Anim::Attributes::AccumulateAttributes(KeyframeA->Attributes, KeyframeB->Attributes, ScaleFactor, AAT_None)
343   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeB))
```

<a id="sym-343252"></a>

## UE::UAF::Private::BuildPerValueWeights

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframesPerBone.cpp, строка 24 · function

```
FValueBundleStack UE::UAF::Private::BuildPerValueWeights(const FValueBundle & Input,UE::UAF::FEvaluationVM & VM,const FBlendSampleData * BlendData,const USkeleton * Skeleton)
```

AST · строки 24–106

```
30 Объявляет — const float BlendWeight = BlendData->GetClampedWeight();
32 Объявляет — UScriptStruct* FloatAttributeType = FFloatAnimationAttribute::StaticStruct();
35 Объявляет — FValueBundleStack PerValueWeights(VM.GetActiveNamedSet());
36 Объявляет — FBoundMapCollection& PerValueWeightMaps = PerValueWeights.GetBoundValueMaps();
38 Цикл — for (auto It = Input.GetBoundValueMaps().CreateConstIterator(); It; ++It)
40   Объявляет — UScriptStruct* AttributeType = It.GetAttributeType();
43   Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo(AttributeType, FloatAttributeType);
45   Объявляет — TBoundValueMap<FFloatAnimationAttribute>* SetWeights = PerValueWeightMaps.Add<FFloatAnimationAttribute>(MappingKey);
47   Если (const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneMap = Cast<FBoneTransformAnimationAttribute>(It.GetMap()))
49     Объявляет — const FAttributeTypedSetPtr& BoneSet = BoneMap->GetTypedSet();
50     Объявляет — const int32 NumBonesInSet = BoneMap->Num();
52     Если (Skeleton != nullptr)
54       Объявляет — const USkeleton* TargetSkeleton = VM.GetActiveEvaluationContext().GetSkeleton();
56       Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(Skeleton, TargetSkeleton);
58       Если (SkeletonRemapping.IsValid())
60         Цикл — for (FAttributeSetIndex SetIndex(0); SetIndex < NumBonesInSet; ++SetIndex)
62           Объявляет — const FAttributeBindingIndex BindingIndex = BoneSet->GetBindingIndex(SetIndex);
64           Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex = BindingIndex;
65           Объявляет — const FSkeletonPoseBoneIndex SourceSkeletonBoneIndex(SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex.GetInt()));
67           Объявляет — const int32 WeightIndex = SourceSkeletonBoneIndex.GetInt();
68           Записывает в (*SetWeights)[SetIndex].Value значение WeightIndex != INDEX_NONE ? BlendData->PerBoneBlendData[WeightIndex] : BlendWeight
71       Иначе
73         Цикл — for (FAttributeSetIndex SetIndex(0); SetIndex < NumBonesInSet; ++SetIndex)
75           Объявляет — const FAttributeBindingIndex BindingIndex = BoneSet->GetBindingIndex(SetIndex);
77           Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex = BindingIndex;
79           Объявляет — const int32 WeightIndex = TargetSkeletonBoneIndex.GetInt();
80           Записывает в (*SetWeights)[SetIndex].Value значение WeightIndex != INDEX_NONE ? BlendData->PerBoneBlendData[WeightIndex] : BlendWeight
84     Иначе
87       Вызывает check(BlendData->PerBoneBlendData.Num() >= NumBonesInSet)
89       Цикл — for (FAttributeSetIndex SetIndex(0); SetIndex < NumBonesInSet; ++SetIndex)
91         Объявляет — const FAttributeBindingIndex BindingIndex = BoneSet->GetBindingIndex(SetIndex);
93         Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex = BindingIndex;
94         Записывает в (*SetWeights)[SetIndex].Value значение TargetSkeletonBoneIndex.IsValid() ? BlendData->PerBoneBlendData[TargetSkeletonBoneIndex.GetInt()] : BlendWeight
98   Иначе
101     Вызывает SetWeights->FillWithValue(FFloatAnimationAttribute{ 1.0f })
105 Возвращает PerValueWeights
```

<a id="sym-343253"></a>

## UE::UAF::Private::BuildPerValueWeights

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframesPerBone.cpp, строка 108 · function

```
FValueBundleStack UE::UAF::Private::BuildPerValueWeights(const FValueBundle & Input,UE::UAF::FEvaluationVM & VM,const USkeleton * SourceSkeleton,const UUAFBlendMask::FSkeletonBoneWeightArray * BoneMaskWeights,const UUAFBlendMask::FSkeletonCurveWeightArray * CurveMaskWeights,const UUAFBlendMask::FSkeletonAttributeWeightArray * AttributeMaskWeights,float DefaultWeight)
```

AST · строки 108–231

```
117 Объявляет — UScriptStruct* FloatAttributeType = FFloatAnimationAttribute::StaticStruct();
121 Объявляет — FValueBundleStack PerValueWeights(VM.GetActiveNamedSet());
122 Объявляет — FBoundMapCollection& PerValueWeightMaps = PerValueWeights.GetBoundValueMaps();
124 Цикл — for (auto It = Input.GetBoundValueMaps().CreateConstIterator(); It; ++It)
126   Объявляет — UScriptStruct* AttributeType = It.GetAttributeType();
129   Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo(AttributeType, FloatAttributeType);
131   Объявляет — TBoundValueMap<FFloatAnimationAttribute>* SetWeights = PerValueWeightMaps.Add<FFloatAnimationAttribute>(MappingKey);
133   Если (const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneMap = Cast<FBoneTransformAnimationAttribute>(It.GetMap()))
135     Объявляет — const FAttributeTypedSetPtr& BoneSet = BoneMap->GetTypedSet();
136     Объявляет — const int32 NumBonesInSet = BoneMap->Num();
138     Объявляет — bool bUsedSkeletonRemapping = false;
140     Если (SourceSkeleton)
142       Объявляет — const USkeleton* TargetSkeleton = VM.GetActiveEvaluationContext().GetSkeleton();
143       Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
145       Если (SkeletonRemapping.IsValid())
147         Цикл — for (FAttributeSetIndex SetIndex(0); SetIndex < NumBonesInSet; ++SetIndex)
149           Объявляет — const FAttributeBindingIndex BindingIndex = BoneSet->GetBindingIndex(SetIndex);
151           Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex = BindingIndex;
152           Объявляет — const FSkeletonPoseBoneIndex SourceSkeletonBoneIndex(SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex.GetInt()));
154           Если (BoneMaskWeights->IsValidIndex(SourceSkeletonBoneIndex.GetInt()))
156             Записывает в (*SetWeights)[SetIndex].Value значение SourceSkeletonBoneIndex.IsValid() ? (*BoneMaskWeights)[SourceSkeletonBoneIndex.GetInt()] : 0.0f
158           Иначе
160             Записывает в (*SetWeights)[SetIndex].Value значение 0.0f
162           Обновляет (*SetWeights)[SetIndex].Value операцией *= с DefaultWeight
165         Записывает в bUsedSkeletonRemapping значение true
169     Если (!bUsedSkeletonRemapping)
171       Цикл — for (FAttributeSetIndex SetIndex(0); SetIndex < NumBonesInSet; ++SetIndex)
173         Объявляет — const FAttributeBindingIndex BindingIndex = BoneSet->GetBindingIndex(SetIndex);
175         Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex = BindingIndex;
177         Если (BoneMaskWeights->IsValidIndex(TargetSkeletonBoneIndex.GetInt()))
179           Записывает в (*SetWeights)[SetIndex].Value значение TargetSkeletonBoneIndex.IsValid() ? (*BoneMaskWeights)[TargetSkeletonBoneIndex.GetInt()] : 0.0f
181         Иначе
183           Записывает в (*SetWeights)[SetIndex].Value значение 0.0f
185         Обновляет (*SetWeights)[SetIndex].Value операцией *= с DefaultWeight
189   Иначе
189     Если (const TBoundValueMap<FFloatAnimationAttribute>* FloatMap = Cast<FFloatAnimationAttribute>(It.GetMap()))
191       Вызывает SetWeights->FillWithValue(FFloatAnimationAttribute{ 0.0f })
193       Объявляет — const FAttributeTypedSetPtr& FloatSet = FloatMap->GetTypedSet();
194       Вызывает CurveMaskWeights->ForEachElement([&FloatSet, SetWeights, DefaultWeight](const UE::Anim::FCurveElement& Curve) { const FAttributeSetIndex SetIndex = FloatSet->FindIndex(Curve.Name); if (SetIndex.IsValid()) { (*SetWeights)[SetIndex].Value = Curve.Value; (*SetWeights)[SetIndex].Value *= DefaultWeight; } })
204       Перебор — for (const FBlendProfileStandaloneCachedData::FMaskedAttributeWeight& AttributeWeight : *AttributeMaskWeights)
206         Объявляет — const FAttributeSetIndex SetIndex = FloatSet->FindIndex(AttributeWeight.Attribute.GetName());
207         Если (SetIndex.IsValid())
209           Записывает в (*SetWeights)[SetIndex].Value значение AttributeWeight.Weight
210           Обновляет (*SetWeights)[SetIndex].Value операцией *= с DefaultWeight
214     Иначе
216       Вызывает SetWeights->FillWithValue(FFloatAnimationAttribute{ 0.0f })
218       Объявляет — const FAttributeTypedSetPtr& TypedSet = It.GetMap()->GetTypedSet();
219       Перебор — for (const FBlendProfileStandaloneCachedData::FMaskedAttributeWeight& AttributeWeight : *AttributeMaskWeights)
221         Объявляет — const FAttributeSetIndex SetIndex = TypedSet->FindIndex(AttributeWeight.Attribute.GetName());
222         Если (SetIndex.IsValid())
224           Записывает в (*SetWeights)[SetIndex].Value значение AttributeWeight.Weight
230 Возвращает PerValueWeights
```

<a id="sym-343254"></a>

## UE::UAF::Private::BuildPerValueWeights::__anon6a8b45d30102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframesPerBone.cpp, строка 195 · function

```
UE::UAF::Private::BuildPerValueWeights::__anon6a8b45d30102(const UE::Anim::FCurveElement& Curve)
```

Лямбда AST · строки 195–202

```
194 Захват лямбды — [&FloatSet, SetWeights, DefaultWeight]
196 Объявляет — const FAttributeSetIndex SetIndex = FloatSet->FindIndex(Curve.Name);
197 Если (SetIndex.IsValid())
199   Записывает в (*SetWeights)[SetIndex].Value значение Curve.Value
200   Обновляет (*SetWeights)[SetIndex].Value операцией *= с DefaultWeight
```

<a id="sym-343255"></a>

## FAnimNextBlendOverwriteKeyframePerBoneWithScaleTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframesPerBone.cpp, строка 234 · function

```
FAnimNextBlendOverwriteKeyframePerBoneWithScaleTask FAnimNextBlendOverwriteKeyframePerBoneWithScaleTask::Make(const USkeleton * Skeleton,const FBlendSampleData & BlendData,float ScaleFactor)
```

AST · строки 234–242

```
236 Объявляет — FAnimNextBlendOverwriteKeyframePerBoneWithScaleTask Task;
237 Записывает в Task.SourceSkeleton значение Skeleton
238 Записывает в Task.BlendData значение &BlendData
239 Записывает в Task.ScaleFactor значение ScaleFactor
241 Возвращает Task
```

<a id="sym-343256"></a>

## FAnimNextBlendOverwriteKeyframePerBoneWithScaleTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframesPerBone.cpp, строка 244 · function

```
void FAnimNextBlendOverwriteKeyframePerBoneWithScaleTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 244–337

```
246 Объявляет — using namespace UE::UAF;
248 Если (BlendData->PerBoneBlendData.Num() == 0)
251   Вызывает Super::Execute(VM)
252   Завершает вызов без значения
255 Если (VM.GetActiveNamedSet())
257   Объявляет — TUniquePtr<FValueBundle> Input;
258   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, Input))
261     Завершает вызов без значения
264   Объявляет — const float BlendWeight = BlendData->GetClampedWeight();
266   Объявляет — const FValueBundleStack PerValueWeights = Private::BuildPerValueWeights(*Input, VM, BlendData, SourceSkeleton);
269   Вызывает Transformers::FOverwrite::Apply(VM.GetTransformerMap(), *Input, PerValueWeights, BlendWeight, *Input)
271   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(Input))
273 Иначе
275   Объявляет — TUniquePtr<FKeyframeState> Keyframe;
276   Если (!VM.PopValue(KEYFRAME_STACK_NAME, Keyframe))
279     Завершает вызов без значения
282   Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexToSkeletonBoneIndexMap = Keyframe->Pose.GetLODBoneIndexToSkeletonBoneIndexMap();
283   Объявляет — const int32 NumLODBones = LODBoneIndexToSkeletonBoneIndexMap.Num();
285   Объявляет — TArray<int32> LODBoneIndexToWeightIndexMap;
286   Вызывает LODBoneIndexToWeightIndexMap.AddUninitialized(NumLODBones)
288   Объявляет — const USkeleton* TargetSkeleton = Keyframe->Pose.GetSkeletonAsset();
290   Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
292   Если (SkeletonRemapping.IsValid())
294     Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
296       Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex(LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex]);
297       Объявляет — const FSkeletonPoseBoneIndex SourceSkeletonBoneIndex(SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex.GetInt()));
298       Записывает в LODBoneIndexToWeightIndexMap[LODBoneIndex] значение SourceSkeletonBoneIndex.GetInt()
301   Иначе
303     Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
305       Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex(LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex]);
306       Записывает в LODBoneIndexToWeightIndexMap[LODBoneIndex] значение SkeletonBoneIndex.GetInt()
310   Объявляет — const float BlendWeight = BlendData->GetClampedWeight();
312   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
314     Вызывает BlendOverwritePerBoneWithScale( Keyframe->Pose.LocalTransforms.GetView(), Keyframe->Pose.LocalTransforms.GetConstView(), LODBoneIndexToWeightIndexMap, BlendData->PerBoneBlendData, BlendWeight)
319   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
322     Объявляет — FBlendedCurve Result;
323     Вызывает Result.Override(Keyframe->Curves, BlendWeight)
325     Записывает в Keyframe->Curves значение MoveTemp(Result)
328   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
330     Объявляет — UE::Anim::FStackAttributeContainer OutputAttributes;
331     Вызывает UE::Anim::Attributes::BlendAttributesPerBone({ Keyframe->Attributes }, { LODBoneIndexToWeightIndexMap }, { *BlendData }, { 0 }, { OutputAttributes })
332     Вызывает Keyframe->Attributes.MoveFrom(OutputAttributes)
335   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(Keyframe))
```

<a id="sym-343257"></a>

## FAnimNextBlendAddKeyframePerBoneWithScaleTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframesPerBone.cpp, строка 339 · function

```
FAnimNextBlendAddKeyframePerBoneWithScaleTask FAnimNextBlendAddKeyframePerBoneWithScaleTask::Make(const USkeleton * Skeleton,const FBlendSampleData & BlendDataA,const FBlendSampleData & BlendDataB,float ScaleFactor)
```

AST · строки 339–348

```
341 Объявляет — FAnimNextBlendAddKeyframePerBoneWithScaleTask Task;
342 Записывает в Task.SourceSkeleton значение Skeleton
343 Записывает в Task.BlendDataA значение &BlendDataA
344 Записывает в Task.BlendDataB значение &BlendDataB
345 Записывает в Task.ScaleFactor значение ScaleFactor
347 Возвращает Task
```

<a id="sym-343258"></a>

## FAnimNextBlendAddKeyframePerBoneWithScaleTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframesPerBone.cpp, строка 350 · function

```
void FAnimNextBlendAddKeyframePerBoneWithScaleTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 350–475

```
352 Объявляет — using namespace UE::UAF;
354 Если ((BlendDataA->PerBoneBlendData.Num() == 0 || BlendDataB->PerBoneBlendData.Num() == 0) || (BlendDataA->PerBoneBlendData.Num() != BlendDataB->PerBoneBlendData.Num()))
358   Вызывает Super::Execute(VM)
359   Завершает вызов без значения
362 Если (VM.GetActiveNamedSet())
364   Объявляет — TUniquePtr<FValueBundle> InputB;
365   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, InputB))
368     Завершает вызов без значения
371   Объявляет — TUniquePtr<FValueBundle> InputA;
372   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, InputA))
375     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(InputB))
376     Завершает вызов без значения
379   Объявляет — const float BlendWeight = BlendDataA->GetClampedWeight();
381   Объявляет — const FValueBundleStack PerValueWeightsA = Private::BuildPerValueWeights(*InputA, VM, BlendDataA, SourceSkeleton);
385   Вызывает Transformers::FAccumulate::Apply(VM.GetTransformerMap(), *InputB, *InputA, PerValueWeightsA, BlendWeight, *InputB)
387   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(InputB))
389 Иначе
393   Объявляет — TUniquePtr<FKeyframeState> KeyframeB;
394   Если (!VM.PopValue(KEYFRAME_STACK_NAME, KeyframeB))
397     Завершает вызов без значения
400   Объявляет — TUniquePtr<FKeyframeState> KeyframeA;
401   Если (!VM.PopValue(KEYFRAME_STACK_NAME, KeyframeA))
404     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeB))
405     Завершает вызов без значения
408   Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexToSkeletonBoneIndexMap = KeyframeB->Pose.GetLODBoneIndexToSkeletonBoneIndexMap();
409   Объявляет — const int32 NumLODBones = LODBoneIndexToSkeletonBoneIndexMap.Num();
411   Объявляет — TArray<int32> LODBoneIndexToWeightIndexMap;
412   Вызывает LODBoneIndexToWeightIndexMap.AddUninitialized(NumLODBones)
414   Объявляет — bool bUsedSkeletonRemapping = false;
416   Если (SourceSkeleton)
418     Объявляет — const USkeleton* TargetSkeleton = KeyframeB->Pose.GetSkeletonAsset();
419     Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
421     Если (SkeletonRemapping.IsValid())
423       Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
425         Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex(LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex]);
426         Объявляет — const FSkeletonPoseBoneIndex SourceSkeletonBoneIndex(SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex.GetInt()));
427         Записывает в LODBoneIndexToWeightIndexMap[LODBoneIndex] значение SourceSkeletonBoneIndex.GetInt()
430       Записывает в bUsedSkeletonRemapping значение true
434   Если (!bUsedSkeletonRemapping)
436     Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
438       Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex(LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex]);
439       Записывает в LODBoneIndexToWeightIndexMap[LODBoneIndex] значение SkeletonBoneIndex.GetInt()
443   Объявляет — const float BlendWeightA = BlendDataA->GetClampedWeight();
445   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
447     Вызывает check(KeyframeA->Pose.GetNumBones() == KeyframeB->Pose.GetNumBones())
449     Вызывает BlendAddPerBoneWithScale( KeyframeB->Pose.LocalTransforms.GetView(), KeyframeA->Pose.LocalTransforms.GetConstView(), LODBoneIndexToWeightIndexMap, BlendDataA->PerBoneBlendData, BlendWeightA)
454   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
456     Вызывает KeyframeB->Curves.Accumulate(KeyframeA->Curves, BlendWeightA)
459   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
462     Объявляет — UE::Anim::FStackAttributeContainer OutputAttributes;
463     Вызывает UE::Anim::Attributes::BlendAttributesPerBone( { KeyframeA->Attributes, KeyframeB->Attributes }, { LODBoneIndexToWeightIndexMap }, { *BlendDataA, *BlendDataB }, { 0, 1 }, { OutputAttributes })
470     Вызывает KeyframeB->Attributes.MoveFrom(OutputAttributes)
473   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeB))
```

<a id="sym-343259"></a>

## FAnimNextBlendKeyframePerBoneWithScaleTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframesPerBone.cpp, строка 477 · function

```
FAnimNextBlendKeyframePerBoneWithScaleTask FAnimNextBlendKeyframePerBoneWithScaleTask::Make(const UUAFBlendMask * BlendMask,float ScaleFactor)
```

AST · строки 477–489

```
481 Объявляет — FAnimNextBlendKeyframePerBoneWithScaleTask Task;
482 Записывает в Task.SourceSkeleton значение BlendMask->GetSkeleton()
483 Записывает в Task.BoneMaskWeights значение &BlendMask->GetSkeletonBoneWeights()
484 Записывает в Task.CurveMaskWeights значение &BlendMask->GetSkeletonCurveWeights()
485 Записывает в Task.AttributeMaskWeights значение &BlendMask->GetSkeletonAttributeWeights()
486 Записывает в Task.ScaleFactor значение ScaleFactor
488 Возвращает Task
```

<a id="sym-343260"></a>

## FAnimNextBlendKeyframePerBoneWithScaleTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframesPerBone.cpp, строка 491 · function

```
FAnimNextBlendKeyframePerBoneWithScaleTask FAnimNextBlendKeyframePerBoneWithScaleTask::Make(const USkeleton * Skeleton,const UUAFBlendMask::FSkeletonBoneWeightArray * InBoneWeights,const UUAFBlendMask::FSkeletonCurveWeightArray * InCurveWeights,const UUAFBlendMask::FSkeletonAttributeWeightArray * InAttributeWeights,float ScaleFactor)
```

AST · строки 491–506

```
498 Объявляет — FAnimNextBlendKeyframePerBoneWithScaleTask Task;
499 Записывает в Task.SourceSkeleton значение Skeleton
500 Записывает в Task.BoneMaskWeights значение InBoneWeights
501 Записывает в Task.CurveMaskWeights значение InCurveWeights
502 Записывает в Task.AttributeMaskWeights значение InAttributeWeights
503 Записывает в Task.ScaleFactor значение ScaleFactor
505 Возвращает Task
```

<a id="sym-343261"></a>

## FAnimNextBlendKeyframePerBoneWithScaleTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframesPerBone.cpp, строка 508 · function

```
void FAnimNextBlendKeyframePerBoneWithScaleTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 508–770

```
510 Объявляет — using namespace UE::UAF;
512 Если (!BoneMaskWeights || BoneMaskWeights->IsEmpty())
515   Вызывает Super::Execute(VM)
516   Завершает вызов без значения
519 Если (VM.GetActiveNamedSet())
521   Объявляет — TUniquePtr<FValueBundle> Layer;
522   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, Layer))
525     Завершает вызов без значения
528   Объявляет — TUniquePtr<FValueBundle> Base;
529   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, Base))
532     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(Layer))
533     Завершает вызов без значения
536   Объявляет — const FValueBundleStack PerValueWeightsLayer = Private::BuildPerValueWeights(*Base, VM, SourceSkeleton, BoneMaskWeights, CurveMaskWeights, AttributeMaskWeights, ScaleFactor);
539   Вызывает Transformers::FLayer::Apply(VM.GetTransformerMap(), *Base, *Layer, PerValueWeightsLayer, ScaleFactor, *Base)
540   Вызывает Transformers::FSanitize::Apply(VM.GetTransformerMap(), *Base)
542   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(Base))
544 Иначе
548   Объявляет — TUniquePtr<FKeyframeState> KeyframeB;
549   Если (!VM.PopValue(KEYFRAME_STACK_NAME, KeyframeB))
552     Завершает вызов без значения
555   Объявляет — TUniquePtr<FKeyframeState> KeyframeA;
556   Если (!VM.PopValue(KEYFRAME_STACK_NAME, KeyframeA))
559     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeB))
560     Завершает вызов без значения
563   Объявляет — const USkeleton* TargetSkeleton = KeyframeB->Pose.GetSkeletonAsset();
565   Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
567   Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexToSkeletonBoneIndexMap = KeyframeB->Pose.GetLODBoneIndexToSkeletonBoneIndexMap();
568   Объявляет — const int32 NumLODBones = LODBoneIndexToSkeletonBoneIndexMap.Num();
570   Объявляет — TArray<int32, TMemStackAllocator<>> LODBoneIndexToWeightIndexMap;
571   Вызывает LODBoneIndexToWeightIndexMap.AddUninitialized(NumLODBones)
573   Если (SkeletonRemapping.IsValid())
575     Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
577       Объявляет — const FSkeletonPoseBoneIndex TargetSkeletonBoneIndex(LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex]);
578       Объявляет — const FSkeletonPoseBoneIndex SourceSkeletonBoneIndex(SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex.GetInt()));
579       Записывает в LODBoneIndexToWeightIndexMap[LODBoneIndex] значение SourceSkeletonBoneIndex.IsValid() ? SourceSkeletonBoneIndex.GetInt() : INDEX_NONE
582   Иначе
584     Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
586       Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex(LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex]);
587       Записывает в LODBoneIndexToWeightIndexMap[LODBoneIndex] значение SkeletonBoneIndex.GetInt()
591   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
593     Вызывает check(KeyframeA->Pose.GetNumBones() == KeyframeB->Pose.GetNumBones())
595     Вызывает BlendOverwritePerBoneWithScale( KeyframeA->Pose.LocalTransforms.GetView(), KeyframeA->Pose.LocalTransforms.GetConstView(), LODBoneIndexToWeightIndexMap, *BoneMaskWeights, 1.0f, true)
599     Вызывает BlendAddPerBoneWithScale( KeyframeA->Pose.LocalTransforms.GetView(), KeyframeB->Pose.LocalTransforms.GetConstView(), LODBoneIndexToWeightIndexMap, *BoneMaskWeights, ScaleFactor)
604   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
606     Объявляет — FBlendedCurve& OutCurve = KeyframeA->Curves;
607     Объявляет — FBlendedCurve& TargetCurve = KeyframeB->Curves;
609     Если (FAnimWeight::IsRelevant(ScaleFactor))
611       Объявляет — FBlendedCurve FilteredCurves;
613       Если (CurveMaskWeights)
616         Вызывает UE::Anim::FNamedValueArrayUtils::Intersection( TargetCurve, *CurveMaskWeights, [this, &FilteredCurves](const UE::Anim::FCurveElement& InBlendElement, const UE::Anim::FCurveElement& InMaskElement) mutable { FilteredCurves.Add(InBlendElement.Name, InBlendElement.Value * InMaskElement.Value); })
625         Вызывает TargetCurve.Combine(FilteredCurves)
628         Вызывает UE::Anim::FNamedValueArrayUtils::RemoveByPredicate( TargetCurve, *CurveMaskWeights, [](const UE::Anim::FCurveElement& InBaseElement, const UE::Anim::FCurveElement& InMaskElement) { const bool bKeep = InMaskElement.Value == 0.0; return bKeep; } )
640       Вызывает UE::Anim::FNamedValueArrayUtils::Union( OutCurve, TargetCurve, [this](UE::Anim::FCurveElement& InOutBaseElement, const UE::Anim::FCurveElement& InBlendElement, UE::Anim::ENamedValueUnionFlags InFlags) { if (InFlags == UE::Anim::ENamedValueUnionFlags::BothArgsValid || InFlags == UE::Anim::ENamedValueUnionFlags::ValidArg1) { InOutBaseElement.Value = FMath::Lerp(InOutBaseElement.Value, InBlendElement.Value, ScaleFactor); InOutBaseElement.Flags |= InBlendElement.Flags; } })
654   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
656     Объявляет — using namespace UE::Anim;
658     Объявляет — FStackAttributeContainer& BaseAttributes = KeyframeA->Attributes;
659     Объявляет — FStackAttributeContainer& BlendAttributes = KeyframeB->Attributes;
661     Объявляет — FStackAttributeContainer OutputAttributes;
694     Если (AttributeMaskWeights)
698       Вызывает UE::Anim::Attributes::BlendAttributesPerBone(BaseAttributes, BlendAttributes, *BoneMaskWeights, OutputAttributes)
702       Перебор — for (const FBlendProfileStandaloneCachedData::FMaskedAttributeWeight& MaskedAttribute : *AttributeMaskWeights)
704         Объявляет — const TConstArrayView<TWeakObjectPtr<UScriptStruct>> UniqueTypes = OutputAttributes.GetUniqueTypes();
706         Цикл — for (int32 UniqueTypeIndex = 0; UniqueTypeIndex < UniqueTypes.Num(); ++UniqueTypeIndex)
708           Объявляет — const TConstArrayView<FAttributeId> AttributeKeys = OutputAttributes.GetKeys(UniqueTypeIndex);
709           Объявляет — const TConstArrayView<TWrappedAttribute<FAnimStackAllocator>> AttributeValues = OutputAttributes.GetValues(UniqueTypeIndex);
711           Объявляет — const TWeakObjectPtr<UScriptStruct> AttributeType = UniqueTypes[UniqueTypeIndex];
712           Объявляет — const IAttributeBlendOperator* Operator = UE::Anim::AttributeTypes::GetTypeOperator(AttributeType);
714           Объявляет — TWrappedAttribute<FAnimStackAllocator> DefaultData(AttributeType.Get());
715           Вызывает AttributeType->InitializeStruct(DefaultData.GetPtr<void>())
717           Объявляет — uint8* OutputData = OutputAttributes.Find(AttributeType.Get(), MaskedAttribute.Attribute);
718           Если (OutputData)
720             Объявляет — uint8* BaseData = BaseAttributes.Find(AttributeType.Get(), MaskedAttribute.Attribute);
721             Объявляет — uint8* BlendData = BlendAttributes.Find(AttributeType.Get(), MaskedAttribute.Attribute);
723             Если (BaseData && BlendData)
731               Вызывает Operator->Interpolate(BaseData, BlendData, MaskedAttribute.Weight, OutputData)
733             Иначе
733               Если (BaseData && !BlendData)
741                 Записывает в *OutputData значение *BaseData
743               Иначе
743                 Если (!BaseData && BlendData)
751                   Если (MaskedAttribute.Weight != 0.0f)
753                     Вызывает Operator->Interpolate(DefaultData.GetPtr<void>(), BlendData, MaskedAttribute.Weight, OutputData)
755                   Иначе
757                     Вызывает OutputAttributes.Remove(AttributeType.Get(), MaskedAttribute.Attribute)
765     Вызывает BaseAttributes.MoveFrom(OutputAttributes)
768   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeA))
```

<a id="sym-343262"></a>

## FAnimNextBlendKeyframePerBoneWithScaleTask::Execute::__anon6a8b45d30202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframesPerBone.cpp, строка 620 · function

```
FAnimNextBlendKeyframePerBoneWithScaleTask::Execute::__anon6a8b45d30202(const UE::Anim::FCurveElement& InBlendElement, const UE::Anim::FCurveElement& InMaskElement)
```

Лямбда AST · строки 620–622

```
619 Захват лямбды — [this, &FilteredCurves]
621 Вызывает FilteredCurves.Add(InBlendElement.Name, InBlendElement.Value * InMaskElement.Value)
```

<a id="sym-343263"></a>

## FAnimNextBlendKeyframePerBoneWithScaleTask::Execute::__anon6a8b45d30302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframesPerBone.cpp, строка 632 · function

```
FAnimNextBlendKeyframePerBoneWithScaleTask::Execute::__anon6a8b45d30302(const UE::Anim::FCurveElement& InBaseElement, const UE::Anim::FCurveElement& InMaskElement)
```

Лямбда AST · строки 632–635

```
631 Захват лямбды — []
633 Объявляет — const bool bKeep = InMaskElement.Value == 0.0;
634 Возвращает bKeep
```

<a id="sym-343264"></a>

## FAnimNextBlendKeyframePerBoneWithScaleTask::Execute::__anon6a8b45d30402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/BlendKeyframesPerBone.cpp, строка 644 · function

```
FAnimNextBlendKeyframePerBoneWithScaleTask::Execute::__anon6a8b45d30402(UE::Anim::FCurveElement& InOutBaseElement, const UE::Anim::FCurveElement& InBlendElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 644–650

```
643 Захват лямбды — [this]
645 Если (InFlags == UE::Anim::ENamedValueUnionFlags::BothArgsValid || InFlags == UE::Anim::ENamedValueUnionFlags::ValidArg1)
647   Записывает в InOutBaseElement.Value значение FMath::Lerp(InOutBaseElement.Value, InBlendElement.Value, ScaleFactor)
648   Обновляет InOutBaseElement.Flags операцией |= с InBlendElement.Flags
```

<a id="sym-343265"></a>

## FAnimNextConvertRotationsToLocalSpaceTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ConvertRotationsToLocalSpace.cpp, строка 15 · function

```
FAnimNextConvertRotationsToLocalSpaceTask FAnimNextConvertRotationsToLocalSpaceTask::Make(const int32 NumPoses)
```

AST · строки 15–21

```
17 Объявляет — FAnimNextConvertRotationsToLocalSpaceTask Task;
18 Записывает в Task.NumPoses значение NumPoses
20 Возвращает Task
```

<a id="sym-343266"></a>

## FAnimNextConvertRotationsToLocalSpaceTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ConvertRotationsToLocalSpace.cpp, строка 23 · function

```
void FAnimNextConvertRotationsToLocalSpaceTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 23–80

```
25 Объявляет — using namespace UE::UAF;
27 Если (VM.GetActiveNamedSet())
29   Цикл — for (int32 PoseIndex = 0; PoseIndex < NumPoses; ++PoseIndex)
31     Объявляет — TUniquePtr<FValueBundle>* Collection = VM.PeekValueMutable<TUniquePtr<FValueBundle>>(ATTRIBUTE_STACK_NAME, PoseIndex);
32     Если (Collection == nullptr || !Collection->IsValid())
35       Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextConvertRotationsToLocalSpaceTask::Execute: Failed to fully execute - No pose data to convert.")
36       Выходит из ближайшего цикла или switch — break;
39     Вызывает Transformers::FBoneSpace::MeshRotationToLocal(FPoseValueBundle::From(**Collection), FPoseValueBundle::From(**Collection))
42 Иначе
44   Если (!EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
46     Завершает вызов без значения
49   Цикл — for (int32 PoseIndex = 0; PoseIndex < NumPoses; ++PoseIndex)
51     Объявляет — TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValueMutable<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, PoseIndex);
52     Если (!Keyframe || !Keyframe->IsValid())
55       Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextConvertRotationsToLocalSpaceTask::Execute: Failed to fully execute - No pose data to convert.")
56       Завершает вызов без значения
59     Объявляет — FLODPoseStack& Pose = (*Keyframe)->Pose;
60     Объявляет — TArrayView<FQuat> PoseRotations = Pose.LocalTransforms.Rotations;
62     Ветка препроцессора — #if UE_ANIM_CONVERT_ROTATION_SPACE_TASKS_ISPC
63       Операция — static_assert(sizeof(FBoneIndexType) == sizeof(uint16));
65       Объявляет — const TArrayView<const FBoneIndexType> ParentIndices = Pose.GetRefPose().GetLODBoneIndexToParentLODBoneIndexMap(Pose.LODLevel);
67       Вызывает ispc::ConvertRotationsToLocalSpace( reinterpret_cast<ispc::FVector4*>(PoseRotations.GetData()), reinterpret_cast<const uint16*>(ParentIndices.GetData()), Pose.GetNumBones())
71       Ветка препроцессора — #else
72         Цикл — for (FBoneIndexType Index = PoseRotations.Num() - 1; Index > 0; --Index)
74           Объявляет — const FBoneIndexType ParentIndex = Pose.GetLODBoneParentIndex(Index);
75           Записывает в PoseRotations[Index] значение PoseRotations[ParentIndex].Inverse() * PoseRotations[Index]
```

<a id="sym-343267"></a>

## FAnimNextConvertRotationsToMeshSpaceTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ConvertRotationsToMeshSpace.cpp, строка 15 · function

```
FAnimNextConvertRotationsToMeshSpaceTask FAnimNextConvertRotationsToMeshSpaceTask::Make(const int32 NumPoses)
```

AST · строки 15–21

```
17 Объявляет — FAnimNextConvertRotationsToMeshSpaceTask Task;
18 Записывает в Task.NumPoses значение NumPoses
20 Возвращает Task
```

<a id="sym-343268"></a>

## FAnimNextConvertRotationsToMeshSpaceTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ConvertRotationsToMeshSpace.cpp, строка 23 · function

```
void FAnimNextConvertRotationsToMeshSpaceTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 23–80

```
25 Объявляет — using namespace UE::UAF;
27 Если (VM.GetActiveNamedSet())
29   Цикл — for (int32 PoseIndex = 0; PoseIndex < NumPoses; ++PoseIndex)
31     Объявляет — TUniquePtr<FValueBundle>* Collection = VM.PeekValueMutable<TUniquePtr<FValueBundle>>(ATTRIBUTE_STACK_NAME, PoseIndex);
32     Если (Collection == nullptr || !Collection->IsValid())
35       Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextConvertRotationsToMeshSpaceTask::Execute: Failed to fully execute - No pose data to convert.")
36       Выходит из ближайшего цикла или switch — break;
39     Вызывает Transformers::FBoneSpace::LocalToMeshRotation(FPoseValueBundle::From(**Collection), FPoseValueBundle::From(**Collection))
42 Иначе
44   Если (!EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
46     Завершает вызов без значения
49   Цикл — for (int32 PoseIndex = 0; PoseIndex < NumPoses; ++PoseIndex)
51     Объявляет — TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValueMutable<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, PoseIndex);
52     Если (!Keyframe || !Keyframe->IsValid())
55       Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextConvertRotationsToMeshSpaceTask::Execute: Failed to fully execute - No pose data to convert.")
56       Завершает вызов без значения
59     Объявляет — FLODPoseStack& Pose = (*Keyframe)->Pose;
60     Объявляет — TArrayView<FQuat> PoseRotations = Pose.LocalTransforms.Rotations;
62     Ветка препроцессора — #if UE_ANIM_CONVERT_ROTATION_SPACE_TASKS_ISPC
63       Операция — static_assert(sizeof(FBoneIndexType) == sizeof(uint16));
65       Объявляет — const TArrayView<const FBoneIndexType> ParentIndices = Pose.GetRefPose().GetLODBoneIndexToParentLODBoneIndexMap(Pose.LODLevel);
67       Вызывает ispc::ConvertRotationsToMeshSpace( reinterpret_cast<ispc::FVector4*>(PoseRotations.GetData()), reinterpret_cast<const uint16*>(ParentIndices.GetData()), Pose.GetNumBones())
71       Ветка препроцессора — #else
72         Цикл — for (FBoneIndexType Index = 1; Index < PoseRotations.Num(); ++Index)
74           Объявляет — const FBoneIndexType ParentIndex = Pose.GetLODBoneParentIndex(Index);
75           Записывает в PoseRotations[Index] значение PoseRotations[ParentIndex] * PoseRotations[Index]
```

<a id="sym-343269"></a>

## FAnimNextCopyBonesComponentSpaceTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/CopyBones.cpp, строка 10 · function

```
FAnimNextCopyBonesComponentSpaceTask FAnimNextCopyBonesComponentSpaceTask::Make(const TArray<FAnimNextBoneMapping> & Mapping)
```

AST · строки 10–15

```
12 Объявляет — FAnimNextCopyBonesComponentSpaceTask Task;
13 Записывает в Task.Mapping значение Mapping
14 Возвращает Task
```

<a id="sym-343270"></a>

## FAnimNextCopyBonesComponentSpaceTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/CopyBones.cpp, строка 17 · function

```
void FAnimNextCopyBonesComponentSpaceTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 17–82

```
19 Объявляет — using namespace UE::UAF;
21 Если (VM.GetActiveNamedSet())
24   Завершает вызов без значения
27 Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
29   Если (const TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValue<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0))
33     Объявляет — const int32 MappingNum = Mapping.Num();
37     Цикл — for (int32 MappingIdx = 0; MappingIdx < MappingNum; MappingIdx++)
41       Объявляет — const FBoneIndexType SourceBoneIdx = Keyframe->Get()->Pose.GetRefPose().FindLODBoneIndexFromBoneName(Mapping[MappingIdx].SourceBone);
42       Объявляет — const FBoneIndexType DestinationBoneIdx = Keyframe->Get()->Pose.GetRefPose().FindLODBoneIndexFromBoneName(Mapping[MappingIdx].TargetBone);
46       Если (SourceBoneIdx == INVALID_BONE_INDEX || DestinationBoneIdx == INVALID_BONE_INDEX || SourceBoneIdx >= Keyframe->Get()->Pose.GetNumBones() || DestinationBoneIdx >= Keyframe->Get()->Pose.GetNumBones())
51         Переходит к следующей итерации — continue;
56       Объявляет — FTransform SourceComponentTransform = Keyframe->Get()->Pose.LocalTransforms[SourceBoneIdx];
57       Объявляет — FBoneIndexType SourceParentIdx = Keyframe->Get()->Pose.GetRefPose().GetLODParentBoneIndex(Keyframe->Get()->Pose.LODLevel, SourceBoneIdx);
58       Цикл с условием — while (SourceParentIdx != INVALID_BONE_INDEX)
60         Объявляет — FTransform ParentLocalTransform = Keyframe->Get()->Pose.LocalTransforms[SourceParentIdx];
61         Записывает в SourceComponentTransform значение SourceComponentTransform * ParentLocalTransform
62         Записывает в SourceParentIdx значение Keyframe->Get()->Pose.GetRefPose().GetLODParentBoneIndex(Keyframe->Get()->Pose.LODLevel, SourceParentIdx)
67       Объявляет — FTransform DestinationComponentParentTransform = FTransform::Identity;
68       Объявляет — FBoneIndexType DestinationParentIdx = Keyframe->Get()->Pose.GetRefPose().GetLODParentBoneIndex(Keyframe->Get()->Pose.LODLevel, DestinationBoneIdx);
69       Цикл с условием — while (DestinationParentIdx != INVALID_BONE_INDEX)
71         Объявляет — FTransform ParentLocalTransform = Keyframe->Get()->Pose.LocalTransforms[DestinationParentIdx];
72         Записывает в DestinationComponentParentTransform значение DestinationComponentParentTransform * ParentLocalTransform
73         Записывает в DestinationParentIdx значение Keyframe->Get()->Pose.GetRefPose().GetLODParentBoneIndex(Keyframe->Get()->Pose.LODLevel, DestinationParentIdx)
78       Записывает в Keyframe->Get()->Pose.LocalTransforms[DestinationBoneIdx] значение SourceComponentTransform.GetRelativeTransform(DestinationComponentParentTransform)
```

<a id="sym-343271"></a>

## FAnimNextCopyBonesComponentSpaceTask::DECLARE_ANIM_EVALUATION_TASK

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/CopyBones.h, строка 23 · prototype

```
FAnimNextCopyBonesComponentSpaceTask::DECLARE_ANIM_EVALUATION_TASK(FAnimNextCopyBonesComponentSpaceTask)
```

[Одноимённые определения макроса](macros.md#macro-229)

<a id="sym-343272"></a>

## FAnimNextCopyBonesComponentSpaceTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/CopyBones.h, строка 29 · prototype

```
UE_API void FAnimNextCopyBonesComponentSpaceTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343270)

Комментарий исходника

```
Task entry point
```

<a id="sym-343273"></a>

## UE::UAF::DeadBlending::Private::VectorDivMax

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 27 · function

```
FVector3f UE::UAF::DeadBlending::Private::VectorDivMax(const float V,const FVector3f W,const float Epsilon=UE_SMALL_NUMBER)
```

AST · строки 27–33

```
29 Возвращает FVector3f( V / FMath::Max(W.X, Epsilon), V / FMath::Max(W.Y, Epsilon), V / FMath::Max(W.Z, Epsilon))
```

<a id="sym-343274"></a>

## UE::UAF::DeadBlending::Private::VectorDivMax

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 35 · function

```
FVector3f UE::UAF::DeadBlending::Private::VectorDivMax(const FVector3f V,const FVector3f W,const float Epsilon=UE_SMALL_NUMBER)
```

AST · строки 35–41

```
37 Возвращает FVector3f( V.X / FMath::Max(W.X, Epsilon), V.Y / FMath::Max(W.Y, Epsilon), V.Z / FMath::Max(W.Z, Epsilon))
```

<a id="sym-343275"></a>

## UE::UAF::DeadBlending::Private::VectorDivMax

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 43 · function

```
FVector UE::UAF::DeadBlending::Private::VectorDivMax(const FVector V,const FVector W,const float Epsilon=UE_SMALL_NUMBER)
```

AST · строки 43–49

```
45 Возвращает FVector( V.X / FMath::Max(W.X, Epsilon), V.Y / FMath::Max(W.Y, Epsilon), V.Z / FMath::Max(W.Z, Epsilon))
```

<a id="sym-343276"></a>

## UE::UAF::DeadBlending::Private::VectorInvExpApprox

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 51 · function

```
FVector3f UE::UAF::DeadBlending::Private::VectorInvExpApprox(const FVector3f V)
```

AST · строки 51–57

```
53 Возвращает FVector3f( FMath::InvExpApprox(V.X), FMath::InvExpApprox(V.Y), FMath::InvExpApprox(V.Z))
```

<a id="sym-343277"></a>

## UE::UAF::DeadBlending::Private::VectorEerp

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 59 · function

```
FVector UE::UAF::DeadBlending::Private::VectorEerp(const FVector V,const FVector W,const float Alpha,const float Epsilon=UE_SMALL_NUMBER)
```

AST · строки 59–75

```
61 Если (FVector::DistSquared(V, W) < Epsilon)
63   Возвращает FVector( FMath::Lerp(FMath::Max(V.X, Epsilon), FMath::Max(W.X, Epsilon), Alpha), FMath::Lerp(FMath::Max(V.Y, Epsilon), FMath::Max(W.Y, Epsilon), Alpha), FMath::Lerp(FMath::Max(V.Z, Epsilon), FMath::Max(W.Z, Epsilon), Alpha))
68 Иначе
70   Возвращает FVector( FMath::Pow(FMath::Max(V.X, Epsilon), (1.0f - Alpha)) * FMath::Pow(FMath::Max(W.X, Epsilon), Alpha), FMath::Pow(FMath::Max(V.Y, Epsilon), (1.0f - Alpha)) * FMath::Pow(FMath::Max(W.Y, Epsilon), Alpha), FMath::Pow(FMath::Max(V.Z, Epsilon), (1.0f - Alpha)) * FMath::Pow(FMath::Max(W.Z, Epsilon), Alpha))
```

<a id="sym-343278"></a>

## UE::UAF::DeadBlending::Private::VectorExp

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 77 · function

```
FVector UE::UAF::DeadBlending::Private::VectorExp(const FVector V)
```

AST · строки 77–83

```
79 Возвращает FVector( FMath::Exp(V.X), FMath::Exp(V.Y), FMath::Exp(V.Z))
```

<a id="sym-343279"></a>

## UE::UAF::DeadBlending::Private::VectorLogMax

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 85 · function

```
FVector UE::UAF::DeadBlending::Private::VectorLogMax(const FVector V,const float Epsilon=UE_SMALL_NUMBER)
```

AST · строки 85–91

```
87 Возвращает FVector( FMath::Loge(FMath::Max(V.X, Epsilon)), FMath::Loge(FMath::Max(V.Y, Epsilon)), FMath::Loge(FMath::Max(V.Z, Epsilon)))
```

<a id="sym-343280"></a>

## UE::UAF::DeadBlending::Private::ExtrapolateTranslation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 93 · function

```
FVector UE::UAF::DeadBlending::Private::ExtrapolateTranslation(const FVector Translation,const FVector3f Velocity,const FVector3f DecayHalflife,const float Time,const float Epsilon=UE_SMALL_NUMBER)
```

AST · строки 93–109

```
100 Если (Velocity.SquaredLength() > Epsilon)
102   Объявляет — const FVector3f C = VectorDivMax(Ln2, DecayHalflife, Epsilon);
103   Возвращает Translation + (FVector)(VectorDivMax(Velocity, C, Epsilon) * (FVector3f::OneVector - VectorInvExpApprox(C * Time)))
105 Иначе
107   Возвращает Translation
```

<a id="sym-343281"></a>

## UE::UAF::DeadBlending::Private::ExtrapolateRotation

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 111 · function

```
FQuat UE::UAF::DeadBlending::Private::ExtrapolateRotation(const FQuat Rotation,const FVector3f Velocity,const FVector3f DecayHalflife,const float Time,const float Epsilon=UE_SMALL_NUMBER)
```

AST · строки 111–127

```
118 Если (Velocity.SquaredLength() > Epsilon)
120   Объявляет — const FVector3f C = VectorDivMax(Ln2, DecayHalflife, Epsilon);
121   Возвращает FQuat::MakeFromRotationVector((FVector)(VectorDivMax(Velocity, C, Epsilon) * (FVector3f::OneVector - VectorInvExpApprox(C * Time)))) * Rotation
123 Иначе
125   Возвращает Rotation
```

<a id="sym-343282"></a>

## UE::UAF::DeadBlending::Private::ExtrapolateScale

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 129 · function

```
FVector UE::UAF::DeadBlending::Private::ExtrapolateScale(const FVector Scale,const FVector3f Velocity,const FVector3f DecayHalflife,const float Time,const float Epsilon=UE_SMALL_NUMBER)
```

AST · строки 129–145

```
136 Если (Velocity.SquaredLength() > Epsilon)
138   Объявляет — const FVector3f C = VectorDivMax(Ln2, DecayHalflife, Epsilon);
139   Возвращает VectorExp((FVector)(VectorDivMax(Velocity, C, Epsilon) * (FVector3f::OneVector - VectorInvExpApprox(C * Time)))) * Scale
141 Иначе
143   Возвращает Scale
```

<a id="sym-343283"></a>

## UE::UAF::DeadBlending::Private::ClipMagnitudeToGreaterThanEpsilon

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 147 · function

```
float UE::UAF::DeadBlending::Private::ClipMagnitudeToGreaterThanEpsilon(const float X,const float Epsilon=UE_KINDA_SMALL_NUMBER)
```

AST · строки 147–152

```
149 Возвращает X >= 0.0f && X < Epsilon ? Epsilon : X < 0.0f && X > -Epsilon ? -Epsilon : X
```

<a id="sym-343284"></a>

## UE::UAF::DeadBlending::Private::ComputeDecayHalfLifeFromDiffAndVelocity

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 154 · function

```
float UE::UAF::DeadBlending::Private::ComputeDecayHalfLifeFromDiffAndVelocity(const float SrcDstDiff,const float SrcVelocity,const float HalfLife,const float HalfLifeMin,const float HalfLifeMax,const float Epsilon=UE_KINDA_SMALL_NUMBER)
```

AST · строки 154–172

```
171 Возвращает FMath::Clamp(HalfLife * (SrcDstDiff / ClipMagnitudeToGreaterThanEpsilon(SrcVelocity, Epsilon)), HalfLifeMin, HalfLifeMax)
```

<a id="sym-343285"></a>

## UE::UAF::DeadBlending::Private::ComputeDecayHalfLifeFromDiffAndVelocity

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 174 · function

```
FVector3f UE::UAF::DeadBlending::Private::ComputeDecayHalfLifeFromDiffAndVelocity(const FVector SrcDstDiff,const FVector3f SrcVelocity,const float HalfLife,const float HalfLifeMin,const float HalfLifeMax,const float Epsilon=UE_KINDA_SMALL_NUMBER)
```

AST · строки 174–186

```
182 Возвращает FVector3f( ComputeDecayHalfLifeFromDiffAndVelocity(SrcDstDiff.X, SrcVelocity.X, HalfLife, HalfLifeMin, HalfLifeMax, Epsilon), ComputeDecayHalfLifeFromDiffAndVelocity(SrcDstDiff.Y, SrcVelocity.Y, HalfLife, HalfLifeMin, HalfLifeMax, Epsilon), ComputeDecayHalfLifeFromDiffAndVelocity(SrcDstDiff.Z, SrcVelocity.Z, HalfLife, HalfLifeMin, HalfLifeMax, Epsilon))
```

<a id="sym-343286"></a>

## UE::UAF::DeadBlending::Private::Transition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 189 · function

```
void UE::UAF::DeadBlending::Private::Transition(const TArrayView<FQuat4f> & BoneRotationDirections,const FTransformArraySoAView & Source,const TArrayView<FVector3f> & SourceBoneTranslationVelocities,const TArrayView<FVector3f> & SourceBoneRotationVelocities,const TArrayView<FVector3f> & SourceBoneScaleVelocities,const TArrayView<FVector3f> & SourceBoneTranslationDecayHalfLives,const TArrayView<FVector3f> & SourceBoneRotationDecayHalfLives,const TArrayView<FVector3f> & SourceBoneScaleDecayHalfLives,const FTransformArraySoAConstView & Dest,const FTransformArraySoAConstView & Curr,const FTransformArraySoAConstView & Prev,const float DeltaTime,const UE::UAF::FDeadBlendTransitionTaskParameters & Parameters)
```

AST · строки 189–303

```
204 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAF::DeadBlending::Transition)
206 Объявляет — const int32 LODBoneNum = Source.Num();
207 Вызывает check(LODBoneNum <= Dest.Num())
208 Вызывает check(LODBoneNum <= Curr.Num())
209 Вызывает check(LODBoneNum <= Prev.Num())
211 Ветка препроцессора — #if UE_ANIM_NEXT_DEAD_BLENDING_ISPC
212   Вызывает ispc::AnimNextDeadBlendingTransition( (float*)BoneRotationDirections.GetData(), (double*)Source.Translations.GetData(), (double*)Source.Rotations.GetData(), (double*)Source.Scales3D.GetData(), (float*)SourceBoneTranslationVelocities.GetData(), (float*)SourceBoneRotationVelocities.GetData(), (float*)SourceBoneScaleVelocities.GetData(), (float*)SourceBoneTranslationDecayHalfLives.GetData(), (float*)SourceBoneRotationDecayHalfLives.GetData(), (float*)SourceBoneScaleDecayHalfLives.GetData(), (double*)Dest.Translations.GetData(), (double*)Dest.Rotations.GetData(), (double*)Dest.Scales3D.GetData(), (double*)Curr.Translations.GetData(), (double*)Curr.Rotations.GetData(), (double*)Curr.Scales3D.GetData(), (double*)Prev.Translations.GetData(), (double*)Prev.Rotations.GetData(), (double*)Prev.Scales3D.GetData(), LODBoneNum, DeltaTime, Parameters.ExtrapolationHalfLife, Parameters.ExtrapolationHalfLifeMin, Parameters.ExtrapolationHalfLifeMax, Parameters.MaximumTranslationVelocity, Parameters.MaximumRotationVelocity, Parameters.MaximumScaleVelocity)
240   Ветка препроцессора — #else
241     Цикл — for (FBoneIndexType LODBoneIdx = 0; LODBoneIdx < LODBoneNum; LODBoneIdx++)
243       Записывает в BoneRotationDirections[LODBoneIdx] значение FQuat4f::Identity
247       Объявляет — const FVector SrcTranslationCurr = Curr.Translations[LODBoneIdx];
248       Объявляет — const FQuat SrcRotationCurr = Curr.Rotations[LODBoneIdx];
249       Объявляет — const FVector SrcScaleCurr = Curr.Scales3D[LODBoneIdx];
251       Записывает в Source.Translations[LODBoneIdx] значение SrcTranslationCurr
252       Записывает в Source.Rotations[LODBoneIdx] значение SrcRotationCurr
253       Записывает в Source.Scales3D[LODBoneIdx] значение SrcScaleCurr
257       Объявляет — const FVector SrcTranslationPrev = Prev.Translations[LODBoneIdx];
258       Объявляет — const FQuat SrcRotationPrev = Prev.Rotations[LODBoneIdx];
259       Объявляет — const FVector SrcScalePrev = Prev.Scales3D[LODBoneIdx];
261       Объявляет — const FVector TranslationDiff = SrcTranslationCurr - SrcTranslationPrev;
263       Объявляет — const FQuat RotationDiff = (SrcRotationCurr * SrcRotationPrev.Inverse()).GetShortestArcWith(FQuat::Identity);
264       Объявляет — const FVector ScaleDiff = Private::VectorDivMax(SrcScaleCurr, SrcScalePrev);
266       Записывает в SourceBoneTranslationVelocities[LODBoneIdx] значение (FVector3f)(TranslationDiff / DeltaTime).GetClampedToMaxSize(Parameters.MaximumTranslationVelocity)
267       Записывает в SourceBoneRotationVelocities[LODBoneIdx] значение (FVector3f)(RotationDiff.ToRotationVector() / DeltaTime).GetClampedToMaxSize(Parameters.MaximumRotationVelocity)
268       Записывает в SourceBoneScaleVelocities[LODBoneIdx] значение (FVector3f)(Private::VectorLogMax(ScaleDiff) / DeltaTime).GetClampedToMaxSize(Parameters.MaximumScaleVelocity)
272       Объявляет — const FVector DstTranslation = Dest.Translations[LODBoneIdx];
273       Объявляет — const FQuat DstRotation = Dest.Rotations[LODBoneIdx];
274       Объявляет — const FVector DstScale = Dest.Scales3D[LODBoneIdx];
276       Объявляет — const FVector TranslationSrcDstDiff = DstTranslation - SrcTranslationCurr;
278       Объявляет — const FQuat RotationSrcDstDiff = DstRotation * SrcRotationCurr.Inverse().GetShortestArcWith(FQuat::Identity);
279       Объявляет — const FVector ScaleSrcDstDiff = Private::VectorDivMax(DstScale, SrcScaleCurr);
281       Записывает в SourceBoneTranslationDecayHalfLives[LODBoneIdx] значение Private::ComputeDecayHalfLifeFromDiffAndVelocity( TranslationSrcDstDiff, SourceBoneTranslationVelocities[LODBoneIdx], Parameters.ExtrapolationHalfLife, Parameters.ExtrapolationHalfLifeMin, Parameters.ExtrapolationHalfLifeMax)
288       Записывает в SourceBoneRotationDecayHalfLives[LODBoneIdx] значение Private::ComputeDecayHalfLifeFromDiffAndVelocity( RotationSrcDstDiff.ToRotationVector(), SourceBoneRotationVelocities[LODBoneIdx], Parameters.ExtrapolationHalfLife, Parameters.ExtrapolationHalfLifeMin, Parameters.ExtrapolationHalfLifeMax)
295       Записывает в SourceBoneScaleDecayHalfLives[LODBoneIdx] значение Private::ComputeDecayHalfLifeFromDiffAndVelocity( ScaleSrcDstDiff, SourceBoneScaleVelocities[LODBoneIdx], Parameters.ExtrapolationHalfLife, Parameters.ExtrapolationHalfLifeMin, Parameters.ExtrapolationHalfLifeMax)
```

<a id="sym-343287"></a>

## UE::UAF::DeadBlending::Private::Transition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 306 · function

```
void UE::UAF::DeadBlending::Private::Transition(const TArrayView<FQuat4f> & BoneRotationDirections,const FTransformArraySoAView & Source,const TArrayView<FVector3f> & SourceBoneTranslationVelocities,const TArrayView<FVector3f> & SourceBoneRotationVelocities,const TArrayView<FVector3f> & SourceBoneScaleVelocities,const TArrayView<FVector3f> & SourceBoneTranslationDecayHalfLives,const TArrayView<FVector3f> & SourceBoneRotationDecayHalfLives,const TArrayView<FVector3f> & SourceBoneScaleDecayHalfLives,const FTransformArraySoAConstView & Curr,const UE::UAF::FDeadBlendTransitionTaskParameters & Parameters)
```

AST · строки 306–358

```
318 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(UAF::DeadBlending::Transition)
320 Объявляет — const int32 LODBoneNum = Source.Num();
321 Вызывает check(LODBoneNum <= Curr.Num())
323 Ветка препроцессора — #if UE_ANIM_NEXT_DEAD_BLENDING_ISPC
324   Вызывает ispc::AnimNextDeadBlendingTransitionStatic( (float*)BoneRotationDirections.GetData(), (double*)Source.Translations.GetData(), (double*)Source.Rotations.GetData(), (double*)Source.Scales3D.GetData(), (float*)SourceBoneTranslationVelocities.GetData(), (float*)SourceBoneRotationVelocities.GetData(), (float*)SourceBoneScaleVelocities.GetData(), (float*)SourceBoneTranslationDecayHalfLives.GetData(), (float*)SourceBoneRotationDecayHalfLives.GetData(), (float*)SourceBoneScaleDecayHalfLives.GetData(), (double*)Curr.Translations.GetData(), (double*)Curr.Rotations.GetData(), (double*)Curr.Scales3D.GetData(), LODBoneNum, Parameters.ExtrapolationHalfLifeMin)
340   Ветка препроцессора — #else
341     Цикл — for (FBoneIndexType LODBoneIdx = 0; LODBoneIdx < LODBoneNum; LODBoneIdx++)
343       Записывает в BoneRotationDirections[LODBoneIdx] значение FQuat4f::Identity
345       Записывает в Source.Translations[LODBoneIdx] значение Curr.Translations[LODBoneIdx]
346       Записывает в Source.Rotations[LODBoneIdx] значение Curr.Rotations[LODBoneIdx]
347       Записывает в Source.Scales3D[LODBoneIdx] значение Curr.Scales3D[LODBoneIdx]
349       Записывает в SourceBoneTranslationVelocities[LODBoneIdx] значение FVector3f::ZeroVector
350       Записывает в SourceBoneRotationVelocities[LODBoneIdx] значение FVector3f::ZeroVector
351       Записывает в SourceBoneScaleVelocities[LODBoneIdx] значение FVector3f::ZeroVector
353       Записывает в SourceBoneTranslationDecayHalfLives[LODBoneIdx] значение Parameters.ExtrapolationHalfLifeMin * FVector3f::OneVector
354       Записывает в SourceBoneRotationDecayHalfLives[LODBoneIdx] значение Parameters.ExtrapolationHalfLifeMin * FVector3f::OneVector
355       Записывает в SourceBoneScaleDecayHalfLives[LODBoneIdx] значение Parameters.ExtrapolationHalfLifeMin * FVector3f::OneVector
```

<a id="sym-343288"></a>

## UE::UAF::DeadBlending::Private::Apply

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 360 · function

```
void UE::UAF::DeadBlending::Private::Apply(const FTransformArraySoAView & Dest,const TArrayView<FQuat4f> & BoneRotationDirections,const FTransformArraySoAConstView & Source,const TArrayView<const FVector3f> & SourceBoneTranslationVelocities,const TArrayView<const FVector3f> & SourceBoneRotationVelocities,const TArrayView<const FVector3f> & SourceBoneScaleVelocities,const TArrayView<const FVector3f> & SourceBoneTranslationDecayHalfLives,const TArrayView<const FVector3f> & SourceBoneRotationDecayHalfLives,const TArrayView<const FVector3f> & SourceBoneScaleDecayHalfLives,const float BlendDuration,const float TimeSinceTransition,const EAlphaBlendOption BlendMode,UCurveFloat * CustomBlendCurve)
```

AST с фрагментами · строки 360–452

```
375 Фрагмент с неоднозначным синтаксисом — TRACE_CPUPROFILER_EVENT_SCOPE(UAF::DeadBlending::Apply) const
377 Объявляет — float Alpha = 1.0f - FAlphaBlend::AlphaToBlendOption( FMath::Clamp(TimeSinceTransition / FMath::Max(BlendDuration, UE_SMALL_NUMBER), 0.0f, 1.0f), BlendMode, CustomBlendCurve);
381 Если (Alpha == 0.0f)
383   Завершает вызов без значения
386 Объявляет — const int32 LODBoneNum = FMath::Min(Dest.Num(), Source.Num());
388 Ветка препроцессора — #if UE_ANIM_NEXT_DEAD_BLENDING_ISPC
389   Вызывает ispc::AnimNextDeadBlendingApply( (double*)Dest.Translations.GetData(), (double*)Dest.Rotations.GetData(), (double*)Dest.Scales3D.GetData(), (float*)BoneRotationDirections.GetData(), (double*)Source.Translations.GetData(), (double*)Source.Rotations.GetData(), (double*)Source.Scales3D.GetData(), (float*)SourceBoneTranslationVelocities.GetData(), (float*)SourceBoneRotationVelocities.GetData(), (float*)SourceBoneScaleVelocities.GetData(), (float*)SourceBoneTranslationDecayHalfLives.GetData(), (float*)SourceBoneRotationDecayHalfLives.GetData(), (float*)SourceBoneScaleDecayHalfLives.GetData(), LODBoneNum, Alpha, TimeSinceTransition)
406   Ветка препроцессора — #else
407     Цикл — for (FBoneIndexType LODBoneIdx = 0; LODBoneIdx < LODBoneNum; LODBoneIdx++)
411       Объявляет — const FVector ExtrapolatedTranslation = DeadBlending::Private::ExtrapolateTranslation( Source.Translations[LODBoneIdx], SourceBoneTranslationVelocities[LODBoneIdx], SourceBoneTranslationDecayHalfLives[LODBoneIdx], TimeSinceTransition);
417       Записывает в Dest.Translations[LODBoneIdx] значение FMath::Lerp(Dest.Translations[LODBoneIdx], ExtrapolatedTranslation, Alpha)
421       Объявляет — const FQuat ExtrapolatedRotation = DeadBlending::Private::ExtrapolateRotation( Source.Rotations[LODBoneIdx], SourceBoneRotationVelocities[LODBoneIdx], SourceBoneRotationDecayHalfLives[LODBoneIdx], TimeSinceTransition);
433       Объявляет — FQuat RotationDiff = ExtrapolatedRotation * Dest.Rotations[LODBoneIdx].Inverse();
434       Вызывает RotationDiff.EnforceShortestArcWith((FQuat)BoneRotationDirections[LODBoneIdx])
437       Записывает в BoneRotationDirections[LODBoneIdx] значение (FQuat4f)RotationDiff
439       Записывает в Dest.Rotations[LODBoneIdx] значение FQuat::MakeFromRotationVector(RotationDiff.ToRotationVector() * Alpha) * Dest.Rotations[LODBoneIdx]
443       Объявляет — const FVector ExtrapolatedScale = Private::ExtrapolateScale( Source.Scales3D[LODBoneIdx], SourceBoneScaleVelocities[LODBoneIdx], SourceBoneScaleDecayHalfLives[LODBoneIdx], TimeSinceTransition);
449       Записывает в Dest.Scales3D[LODBoneIdx] значение Private::VectorEerp(Dest.Scales3D[LODBoneIdx], ExtrapolatedScale, Alpha)
```

<a id="sym-343289"></a>

## FAnimNextDeadBlendingTransitionTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 455 · function

```
FAnimNextDeadBlendingTransitionTask FAnimNextDeadBlendingTransitionTask::Make(UE::UAF::FDeadBlendingState * State,const UE::UAF::FTransformArraySoAHeap * CurrPose,const UE::UAF::FTransformArraySoAHeap * PrevPose,const float DeltaTime,const UE::UAF::FDeadBlendTransitionTaskParameters & Parameters)
```

AST · строки 455–469

```
462 Объявляет — FAnimNextDeadBlendingTransitionTask Task;
463 Записывает в Task.State значение State
464 Записывает в Task.CurrPose значение CurrPose
465 Записывает в Task.PrevPose значение PrevPose
466 Записывает в Task.DeltaTime значение DeltaTime
467 Записывает в Task.Parameters значение Parameters
468 Возвращает Task
```

<a id="sym-343290"></a>

## FAnimNextDeadBlendingTransitionTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 471 · function

```
FAnimNextDeadBlendingTransitionTask FAnimNextDeadBlendingTransitionTask::Make(UE::UAF::FDeadBlendingState * State,const UE::UAF::FTransformArraySoAHeap * CurrPose,const UE::UAF::FDeadBlendTransitionTaskParameters & Parameters)
```

AST · строки 471–481

```
476 Объявляет — FAnimNextDeadBlendingTransitionTask Task;
477 Записывает в Task.State значение State
478 Записывает в Task.CurrPose значение CurrPose
479 Записывает в Task.Parameters значение Parameters
480 Возвращает Task
```

<a id="sym-343291"></a>

## FAnimNextDeadBlendingTransitionTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 483 · function

```
void FAnimNextDeadBlendingTransitionTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 483–540

```
485 Объявляет — using namespace UE::UAF;
487 Если (VM.GetActiveNamedSet())
490   Завершает вызов без значения
493 Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
495   Если (const TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValue<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0))
497     Если (PrevPose)
501       Объявляет — const int32 SourceLODBoneNum = FMath::Min((*Keyframe)->Pose.LocalTransformsView.Num(), FMath::Min(CurrPose->Num(), PrevPose->Num()));
502       Вызывает State->SetNumUninitialized(SourceLODBoneNum)
504       Вызывает DeadBlending::Private::Transition( State->BoneRotationDirections, State->SourcePose.GetView(), State->SourceBoneTranslationVelocities, State->SourceBoneRotationVelocities, State->SourceBoneScaleVelocities, State->SourceBoneTranslationDecayHalfLives, State->SourceBoneRotationDecayHalfLives, State->SourceBoneScaleDecayHalfLives, (*Keyframe)->Pose.LocalTransformsView, CurrPose->GetConstView(), PrevPose->GetConstView(), DeltaTime, Parameters)
519     Иначе
523       Объявляет — const int32 SourceLODBoneNum = CurrPose->Num();
524       Вызывает State->SetNumUninitialized(SourceLODBoneNum)
526       Вызывает DeadBlending::Private::Transition( State->BoneRotationDirections, State->SourcePose.GetView(), State->SourceBoneTranslationVelocities, State->SourceBoneRotationVelocities, State->SourceBoneScaleVelocities, State->SourceBoneTranslationDecayHalfLives, State->SourceBoneRotationDecayHalfLives, State->SourceBoneScaleDecayHalfLives, CurrPose->GetConstView(), Parameters)
```

<a id="sym-343292"></a>

## FAnimNextDeadBlendingApplyTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 542 · function

```
FAnimNextDeadBlendingApplyTask FAnimNextDeadBlendingApplyTask::Make(UE::UAF::FDeadBlendingState * State,const float BlendDuration,const float TimeSinceTransition,const EAlphaBlendOption & BlendMode,const TWeakObjectPtr<UCurveFloat> CustomBlendCurve)
```

AST · строки 542–556

```
549 Объявляет — FAnimNextDeadBlendingApplyTask Task;
550 Записывает в Task.State значение State
551 Записывает в Task.BlendDuration значение BlendDuration
552 Записывает в Task.TimeSinceTransition значение TimeSinceTransition
553 Записывает в Task.BlendMode значение BlendMode
554 Записывает в Task.CustomBlendCurve значение CustomBlendCurve
555 Возвращает Task
```

<a id="sym-343293"></a>

## FAnimNextDeadBlendingApplyTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DeadBlending.cpp, строка 558 · function

```
void FAnimNextDeadBlendingApplyTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 558–588

```
560 Объявляет — using namespace UE::UAF;
562 Если (VM.GetActiveNamedSet())
565   Завершает вызов без значения
568 Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
570   Если (const TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValue<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0))
572     Вызывает DeadBlending::Private::Apply( (*Keyframe)->Pose.LocalTransforms.GetView(), State->BoneRotationDirections, State->SourcePose.GetConstView(), State->SourceBoneTranslationVelocities, State->SourceBoneRotationVelocities, State->SourceBoneScaleVelocities, State->SourceBoneTranslationDecayHalfLives, State->SourceBoneRotationDecayHalfLives, State->SourceBoneScaleDecayHalfLives, BlendDuration, TimeSinceTransition, BlendMode, CustomBlendCurve.Get())
```

<a id="sym-343294"></a>

## UE::UAF::GetForceRawData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 36 · function

```
bool UE::UAF::GetForceRawData()
```

AST · строки 36–39

```
38 Возвращает (CVarForceEvalRawData != nullptr) ? CVarForceEvalRawData->GetBool() : false
```

<a id="sym-343295"></a>

## UE::UAF::CanEvaluateRawAnimationData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 61 · function

```
bool UE::UAF::CanEvaluateRawAnimationData(const UAnimSequence * AnimSequence)
```

AST · строки 61–68

```
63 Ветка препроцессора — #if WITH_EDITOR
64   Возвращает AnimSequence->IsDataModelValid()
65   Ветка препроцессора — #else
66     Возвращает false
```

<a id="sym-343296"></a>

## UE::UAF::UseRawDataForPoseExtraction

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 70 · function

```
bool UE::UAF::UseRawDataForPoseExtraction(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext)
```

AST с фрагментами · строки 70–82

```
72 Фрагмент с неоднозначным синтаксисом — return CanEvaluateRawAnimationData(AnimSequence) && (
73 Ветка препроцессора — #if WITH_EDITOR
74   Операция — !AnimSequence->IsCompressedDataValid() || #endif // TODO (AnimSequence->GetSkeletonVirtualBoneGuid() != AnimSequence->GetSkeleton()->GetVirtualBoneGuid())
78   Ветка препроцессора — #if WITH_EDITOR
81   Фрагмент с неоднозначным синтаксисом — )
81   Операция — ;
```

<a id="sym-343297"></a>

## UE::UAF::FDecompressionTools::ShouldUseRawData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 84 · function

```
bool UE::UAF::FDecompressionTools::ShouldUseRawData(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext)
```

AST с фрагментами · строки 84–95

```
86 Фрагмент с неоднозначным синтаксисом — const bool bUseRawData =
87 Ветка препроцессора — #if WITH_EDITOR
88   Операция — GetForceRawData() || #endif // WITH_EDITOR UE::UAF::UseRawDataForPoseExtraction(AnimSequence, ExtractionContext) || // TODO false
94   Возвращает bUseRawData
```

<a id="sym-343298"></a>

## UE::UAF::Private::DecompressBoneTransforms

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 100 · function

```
void UE::UAF::Private::DecompressBoneTransforms(TBoundValueMap<FBoneTransformAnimationAttribute> & OutBoneTransforms,const FCompressedAnimSequence & CompressedData,const FAnimExtractContext & ExtractionContext,const FEvaluationTaskContext & VMContext,FAnimSequenceDecompressionContext & DecompressionContext,const TArray<FTransform> & RetargetTransforms,const FRootMotionReset & RootMotionReset)
```

AST · строки 100–441

```
109 Объявляет — const FAttributeTypedSetPtr& BoneSet = OutBoneTransforms.GetTypedSet();
110 Объявляет — const int32 NumBoneTransforms = OutBoneTransforms.Num();
111 Объявляет — const int32 NumTracks = CompressedData.CompressedTrackToSkeletonMapTable.Num();
113 Объявляет — const USkeleton* SourceSkeleton = DecompressionContext.GetSourceSkeleton();
114 Объявляет — const USkeleton* TargetSkeleton = VMContext.GetSkeleton();
115 Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
116 Объявляет — const bool bIsSkeletonRemappingValid = SkeletonRemapping.IsValid();
118 Объявляет — const bool bUseSourceRetargetModes = TargetSkeleton->GetUseRetargetModesFromCompatibleSkeleton();
120 Объявляет — const bool bDisableRetargeting = false;
122 Объявляет — FGetBonePoseScratchArea& ScratchArea = FGetBonePoseScratchArea::Get();
123 Объявляет — BoneTrackArray& RotationScalePairs = ScratchArea.RotationScalePairs;
124 Объявляет — BoneTrackArray& TranslationPairs = ScratchArea.TranslationPairs;
125 Объявляет — BoneTrackArray& AnimScaleRetargetingPairs = ScratchArea.AnimScaleRetargetingPairs;
126 Объявляет — BoneTrackArray& AnimRelativeRetargetingPairs = ScratchArea.AnimRelativeRetargetingPairs;
127 Объявляет — BoneTrackArray& OrientAndScaleRetargetingPairs = ScratchArea.OrientAndScaleRetargetingPairs;
130 Вызывает RotationScalePairs.Reset()
131 Вызывает TranslationPairs.Reset()
132 Вызывает AnimScaleRetargetingPairs.Reset()
133 Вызывает AnimRelativeRetargetingPairs.Reset()
134 Вызывает OrientAndScaleRetargetingPairs.Reset()
136 Объявляет — const bool bIsMeshSpaceAdditive = DecompressionContext.GetAdditiveType() == AAT_RotationOffsetMeshSpace;
137 Объявляет — TBitArray<>& AnimatedCompactRotations = ScratchArea.AnimatedCompactRotations;
138 Если (bIsMeshSpaceAdditive)
140   Вызывает AnimatedCompactRotations.Init(false, NumBoneTransforms)
144 Объявляет — const bool bIsFirstBoneRoot = BoneSet->GetBindingIndex(FAttributeSetIndex(0)).IsRootBone();
147 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuildAnimTrackPairs)
149 Цикл — for (int32 TrackIndex = 0; TrackIndex < NumTracks; TrackIndex++)
151   Объявляет — const int32 SourceSkeletonBoneIndex = CompressedData.GetSkeletonIndexFromTrackIndex(TrackIndex);
152   Объявляет — const int32 TargetSkeletonBoneIndex = bIsSkeletonRemappingValid ? SkeletonRemapping.GetTargetSkeletonBoneIndex(SourceSkeletonBoneIndex) : SourceSkeletonBoneIndex;
154   Если (TargetSkeletonBoneIndex != INDEX_NONE)
156     Объявляет — const FAttributeSetIndex BoneSetIndex = BoneSet->GetIndex(FAttributeBindingIndex(TargetSkeletonBoneIndex));
159     Если (BoneSetIndex.IsValid())
161       Вызывает RotationScalePairs.Add(BoneTrackPair(BoneSetIndex.GetInt(), TrackIndex))
163       Если (bIsMeshSpaceAdditive)
165         Записывает в AnimatedCompactRotations[BoneSetIndex.GetInt()] значение true
169       Объявляет — const EBoneTranslationRetargetingMode::Type RetargetMode = FAnimationRuntime::GetBoneTranslationRetargetingMode( bUseSourceRetargetModes, SourceSkeletonBoneIndex, TargetSkeletonBoneIndex, SourceSkeleton, TargetSkeleton, bDisableRetargeting);
178       Выбор ветви — switch (RetargetMode)
180         Ветка EBoneTranslationRetargetingMode::Animation
181           Вызывает TranslationPairs.Add(BoneTrackPair(BoneSetIndex.GetInt(), TrackIndex))
182           Выходит из ближайшего цикла или switch — break;
183         Ветка EBoneTranslationRetargetingMode::AnimationScaled
184           Вызывает TranslationPairs.Add(BoneTrackPair(BoneSetIndex.GetInt(), TrackIndex))
185           Вызывает AnimScaleRetargetingPairs.Add(BoneTrackPair(BoneSetIndex.GetInt(), SourceSkeletonBoneIndex))
186           Выходит из ближайшего цикла или switch — break;
187         Ветка EBoneTranslationRetargetingMode::AnimationRelative
188           Вызывает TranslationPairs.Add(BoneTrackPair(BoneSetIndex.GetInt(), TrackIndex))
192           Если (!DecompressionContext.IsAdditiveAnimation())
194             Вызывает AnimRelativeRetargetingPairs.Add(BoneTrackPair(BoneSetIndex.GetInt(), SourceSkeletonBoneIndex))
196           Выходит из ближайшего цикла или switch — break;
197         Ветка EBoneTranslationRetargetingMode::OrientAndScale
198           Вызывает TranslationPairs.Add(BoneTrackPair(BoneSetIndex.GetInt(), TrackIndex))
201           Если (!DecompressionContext.IsAdditiveAnimation())
203             Вызывает OrientAndScaleRetargetingPairs.Add(BoneTrackPair(BoneSetIndex.GetInt(), SourceSkeletonBoneIndex))
205           Выходит из ближайшего цикла или switch — break;
213 Вызывает SCOPE_CYCLE_COUNTER(STAT_ExtractPoseFromAnimData)
214 Вызывает CSV_SCOPED_TIMING_STAT(Animation, ExtractPoseFromAnimData)
215 Вызывает CSV_CUSTOM_STAT(Animation, NumberOfExtractedAnimations, 1, ECsvCustomStatOp::Accumulate)
217 Вызывает DecompressionContext.Seek(ExtractionContext.CurrentTime)
219 Если (!RotationScalePairs.IsEmpty())
221   Операция — static_assert(sizeof(FBoneTransformAnimationAttribute) == sizeof(FTransform), "Sizes should match since we coerce between the two");
223   Объявляет — TArrayView<FTransform> TransformsView(reinterpret_cast<FTransform*>(OutBoneTransforms.GetData()), NumBoneTransforms);
224   Вызывает CompressedData.BoneCompressionCodec->DecompressPose(DecompressionContext, RotationScalePairs, TranslationPairs, RotationScalePairs, TransformsView)
229 Если (SkeletonRemapping.RequiresReferencePoseRetarget())
231   Если (DecompressionContext.IsAdditiveAnimation())
234     Цикл — for (FAttributeSetIndex BoneSetIndex(bIsFirstBoneRoot ? 1 : 0); BoneSetIndex < NumBoneTransforms; ++BoneSetIndex)
236       Объявляет — const int32 TargetSkeletonBoneIndex = BoneSet->GetBindingIndex(BoneSetIndex).GetInt();
239       Если (DecompressionContext.GetAdditiveType() == AAT_LocalSpaceBase)
241         Вызывает OutBoneTransforms[BoneSetIndex].Value.SetRotation(SkeletonRemapping.RetargetAdditiveRotationToTargetSkeleton(TargetSkeletonBoneIndex, OutBoneTransforms[BoneSetIndex].Value.GetRotation()))
245       Объявляет — const int32 SourceSkeletonBoneIndex = SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex);
246       Объявляет — const EBoneTranslationRetargetingMode::Type RetargetMode = FAnimationRuntime::GetBoneTranslationRetargetingMode( bUseSourceRetargetModes, SourceSkeletonBoneIndex, TargetSkeletonBoneIndex, SourceSkeleton, TargetSkeleton, bDisableRetargeting);
254       Если (RetargetMode != EBoneTranslationRetargetingMode::Skeleton)
256         Вызывает OutBoneTransforms[BoneSetIndex].Value.SetTranslation(SkeletonRemapping.RetargetAdditiveTranslationToTargetSkeleton(TargetSkeletonBoneIndex, OutBoneTransforms[BoneSetIndex].Value.GetTranslation()))
260   Иначе
263     Цикл — for (FAttributeSetIndex BoneSetIndex(bIsFirstBoneRoot ? 1 : 0); BoneSetIndex < NumBoneTransforms; ++BoneSetIndex)
265       Объявляет — const int32 TargetSkeletonBoneIndex = BoneSet->GetBindingIndex(BoneSetIndex).GetInt();
267       Вызывает OutBoneTransforms[BoneSetIndex].Value.SetRotation(SkeletonRemapping.RetargetBoneRotationToTargetSkeleton(TargetSkeletonBoneIndex, OutBoneTransforms[BoneSetIndex].Value.GetRotation()))
270       Объявляет — const int32 SourceSkeletonBoneIndex = SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex);
271       Объявляет — const EBoneTranslationRetargetingMode::Type RetargetMode = FAnimationRuntime::GetBoneTranslationRetargetingMode( bUseSourceRetargetModes, SourceSkeletonBoneIndex, TargetSkeletonBoneIndex, SourceSkeleton, TargetSkeleton, bDisableRetargeting);
279       Если (RetargetMode != EBoneTranslationRetargetingMode::Skeleton)
281         Вызывает OutBoneTransforms[BoneSetIndex].Value.SetTranslation(SkeletonRemapping.RetargetBoneTranslationToTargetSkeleton(TargetSkeletonBoneIndex, OutBoneTransforms[BoneSetIndex].Value.GetTranslation()))
287 Если (bIsFirstBoneRoot)
290   Если ((ExtractionContext.bExtractRootMotion && RootMotionReset.bEnableRootMotion) || RootMotionReset.bForceRootLock)
295     Объявляет — const FAttributeNamedSetPtr& NamedSet = OutBoneTransforms.GetTypedSet()->GetNamedSet();
296     Объявляет — const FValueBundlePtr& ReferenceValues = NamedSet->GetDefaultAttributeValues();
297     Объявляет — const TBoundValueMap<FBoneTransformAnimationAttribute>* ReferenceBoneTransforms = ReferenceValues->GetBoundValueMaps().Find<FBoneTransformAnimationAttribute>(OutBoneTransforms.GetMappingKey());
298     Вызывает check(ReferenceBoneTransforms != nullptr && !ReferenceBoneTransforms->IsEmpty())
300     Объявляет — const FTransform& RootRefTransform = ReferenceBoneTransforms->GetData()->Value;
302     Объявляет — FTransform RootTransform = OutBoneTransforms.GetData()->Value;
303     Вызывает RootMotionReset.ResetRootBoneForRootMotion(RootTransform, RootRefTransform)
304     Записывает в OutBoneTransforms.GetData()->Value значение RootTransform
309 Если (!AnimScaleRetargetingPairs.IsEmpty())
311   Объявляет — const TArray<FTransform>& AuthoredOnRefSkeleton = RetargetTransforms;
312   Объявляет — const TArray<FTransform>& TargetRefSkeleton = TargetSkeleton->GetRefLocalPoses();
314   Перебор — for (const BoneTrackPair& BonePair : AnimScaleRetargetingPairs)
316     Объявляет — const int32 SourceSkeletonBoneIndex = BonePair.TrackIndex;
317     Если (!AuthoredOnRefSkeleton.IsValidIndex(SourceSkeletonBoneIndex))
319       Переходит к следующей итерации — continue;
323     Объявляет — const double SourceTranslationLengthSq = AuthoredOnRefSkeleton[SourceSkeletonBoneIndex].GetTranslation().SizeSquared();
324     Если (SourceTranslationLengthSq > (UE_KINDA_SMALL_NUMBER * UE_KINDA_SMALL_NUMBER))
326       Объявляет — const FAttributeSetIndex BoneSetIndex(BonePair.AtomIndex);
327       Объявляет — const FAttributeBindingIndex BindingIndex = BoneSet->GetBindingIndex(BoneSetIndex);
328       Объявляет — const double TargetTranslationLength = TargetRefSkeleton[BindingIndex.GetInt()].GetTranslation().Size();
329       Вызывает OutBoneTransforms[BoneSetIndex].Value.ScaleTranslation(TargetTranslationLength / FMath::Sqrt(SourceTranslationLengthSq))
335 Если (!AnimRelativeRetargetingPairs.IsEmpty())
337   Объявляет — const TArray<FTransform>& AuthoredOnRefSkeleton = RetargetTransforms;
338   Объявляет — const TArray<FTransform>& TargetRefSkeleton = TargetSkeleton->GetRefLocalPoses();
340   Перебор — for (const BoneTrackPair& BonePair : AnimRelativeRetargetingPairs)
342     Объявляет — const int32 SourceSkeletonBoneIndex = BonePair.TrackIndex;
343     Если (!AuthoredOnRefSkeleton.IsValidIndex(SourceSkeletonBoneIndex))
345       Переходит к следующей итерации — continue;
349     Объявляет — FTransform BaseTransform = AuthoredOnRefSkeleton[SourceSkeletonBoneIndex];
350     Если (SkeletonRemapping.RequiresReferencePoseRetarget())
352       Объявляет — const int32 TargetSkeletonBoneIndex = SkeletonRemapping.GetTargetSkeletonBoneIndex(SourceSkeletonBoneIndex);
353       Записывает в BaseTransform значение SkeletonRemapping.RetargetBoneTransformToTargetSkeleton(TargetSkeletonBoneIndex, BaseTransform)
356     Объявляет — const FAttributeSetIndex BoneSetIndex(BonePair.AtomIndex);
357     Объявляет — const FAttributeBindingIndex BindingIndex = BoneSet->GetBindingIndex(BoneSetIndex);
358     Объявляет — const FTransform& RefPoseTransform = TargetRefSkeleton[BindingIndex.GetInt()];
361     Вызывает OutBoneTransforms[BoneSetIndex].Value.SetRotation(OutBoneTransforms[BoneSetIndex].Value.GetRotation() * BaseTransform.GetRotation().Inverse() * RefPoseTransform.GetRotation())
362     Вызывает OutBoneTransforms[BoneSetIndex].Value.SetTranslation(OutBoneTransforms[BoneSetIndex].Value.GetTranslation() + (RefPoseTransform.GetTranslation() - BaseTransform.GetTranslation()))
363     Вызывает OutBoneTransforms[BoneSetIndex].Value.SetScale3D(OutBoneTransforms[BoneSetIndex].Value.GetScale3D() * (RefPoseTransform.GetScale3D() * BaseTransform.GetSafeScaleReciprocal(BaseTransform.GetScale3D())))
364     Вызывает OutBoneTransforms[BoneSetIndex].Value.NormalizeRotation()
369 Объявляет — const int32 NumBonesToOrientAndScaleRetarget = OrientAndScaleRetargetingPairs.Num();
370 Если (NumBonesToOrientAndScaleRetarget > 0)
372   Объявляет — const TArray<FTransform>& AuthoredOnRefSkeleton = RetargetTransforms;
375   Объявляет — const TArray<FTransform>& TargetRefSkeleton = TargetSkeleton->GetRefLocalPoses();
377   Перебор — for (const BoneTrackPair& BonePair : OrientAndScaleRetargetingPairs)
379     Объявляет — const FAttributeSetIndex BoneSetIndex(BonePair.AtomIndex);
380     Объявляет — const int32 SourceSkeletonBoneIndex = BonePair.TrackIndex;
381     Объявляет — const int32 TargetSkeletonBoneIndex = bIsSkeletonRemappingValid ? SkeletonRemapping.GetTargetSkeletonBoneIndex(SourceSkeletonBoneIndex) : SourceSkeletonBoneIndex;
382     Если (AuthoredOnRefSkeleton.IsValidIndex(SourceSkeletonBoneIndex) && TargetRefSkeleton.IsValidIndex(TargetSkeletonBoneIndex))
384       Объявляет — const FVector SourceSkelTrans = AuthoredOnRefSkeleton[SourceSkeletonBoneIndex].GetTranslation();
385       Объявляет — const FVector TargetSkelTrans = TargetRefSkeleton[TargetSkeletonBoneIndex].GetTranslation();
388       Если (!SourceSkelTrans.Equals(TargetSkelTrans, BONE_TRANS_RT_ORIENT_AND_SCALE_PRECISION))
390         Объявляет — const float SourceSkelTransLength = SourceSkelTrans.Size();
391         Объявляет — const float TargetSkelTransLength = TargetSkelTrans.Size();
394         Если (!FMath::IsNearlyZero(SourceSkelTransLength * TargetSkelTransLength))
396           Объявляет — const FVector SourceSkelTransDir = SourceSkelTrans / SourceSkelTransLength;
397           Объявляет — const FVector TargetSkelTransDir = TargetSkelTrans / TargetSkelTransLength;
399           Объявляет — const FQuat DeltaRotation = FQuat::FindBetweenNormals(SourceSkelTransDir, TargetSkelTransDir);
400           Объявляет — const float Scale = TargetSkelTransLength / SourceSkelTransLength;
402           Объявляет — FTransform& BoneTransform = OutBoneTransforms[BoneSetIndex].Value;
403           Объявляет — const FVector AnimatedTranslation = BoneTransform.GetTranslation();
405           Объявляет — const FVector NewTranslation = (AnimatedTranslation - SourceSkelTrans).IsNearlyZero(BONE_TRANS_RT_ORIENT_AND_SCALE_PRECISION) ? TargetSkelTrans : DeltaRotation.RotateVector(AnimatedTranslation) * Scale;
409           Вызывает BoneTransform.SetTranslation(NewTranslation)
416 Если (bIsMeshSpaceAdditive)
426   Цикл — for (FAttributeSetIndex BoneSetIndex(0); BoneSetIndex < NumBoneTransforms; ++BoneSetIndex)
428     Если (!AnimatedCompactRotations[BoneSetIndex.GetInt()])
431       Объявляет — const FAttributeSetIndex ParentBoneSetIndex = BoneSet->GetParentIndex(BoneSetIndex);
432       Если (ParentBoneSetIndex.IsValid())
435         Объявляет — const FQuat ParentRotation = OutBoneTransforms[ParentBoneSetIndex].Value.GetRotation();
436         Вызывает OutBoneTransforms[BoneSetIndex].Value.SetRotation(ParentRotation)
```

<a id="sym-343299"></a>

## UE::UAF::Private::GetBoneTransforms

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 443 · function

```
void UE::UAF::Private::GetBoneTransforms(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,const FEvaluationTaskContext & VMContext,TBoundValueMap<FBoneTransformAnimationAttribute> & OutBoneTransforms,bool bForceUseRawData)
```

AST с фрагментами · строки 443–546

```
450 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimSeq_GetBonePose)
451 Вызывает CSV_SCOPED_TIMING_STAT(Animation, AnimSeq_GetBonePose)
453 Вызывает check(!bForceUseRawData || CanEvaluateRawAnimationData(AnimSequence))
455 Объявляет — const bool bIsBakedAdditive = !bForceUseRawData && AnimSequence->IsValidAdditive();
457 Объявляет — const USkeleton* MySkeleton = AnimSequence->GetSkeleton();
458 Если (!MySkeleton)
460   Завершает вызов без значения
464 Объявляет — const bool bDisableRetargeting = false;
467 Если (!bIsBakedAdditive && bDisableRetargeting)
469   Объявляет — const TArray<FTransform>& AuthoredOnRefSkeleton = AnimSequence->GetRetargetTransforms();
471   Объявляет — const int32 NumBoneTransforms = OutBoneTransforms.Num();
472   Объявляет — const int32 NumRawSkeletonBones = AnimSequence->GetSkeleton()->GetReferenceSkeleton().GetRawBoneNum();
473   Объявляет — const FAttributeTypedSetPtr& BoneSet = OutBoneTransforms.GetTypedSet();
475   Цикл — for (FAttributeSetIndex AttributeSetIndex(0); AttributeSetIndex < NumBoneTransforms; ++AttributeSetIndex)
477     Объявляет — const FAttributeBindingIndex BindingIndex = BoneSet->GetBindingIndex(AttributeSetIndex);
478     Объявляет — const int32 SkeletonBoneIndex = BindingIndex.GetInt();
481     Если (SkeletonBoneIndex < NumRawSkeletonBones || AuthoredOnRefSkeleton.IsValidIndex(SkeletonBoneIndex))
483       Записывает в OutBoneTransforms[AttributeSetIndex].Value значение AuthoredOnRefSkeleton[SkeletonBoneIndex]
488 Объявляет — UAnimSequence::FScopedCompressedAnimSequence PlatformCompressedData = AnimSequence->GetCompressedData(ExtractionContext);
489 Объявляет — int32 NumTracks = 0;
491 Ветка препроцессора — #if WITH_EDITOR
492   Записывает в NumTracks значение bForceUseRawData ? AnimSequence->GetDataModelInterface()->GetNumBoneTracks() : PlatformCompressedData.Get().CompressedTrackToSkeletonMapTable.Num()
493   Ветка препроцессора — #else
494     Записывает в NumTracks значение PlatformCompressedData.Get().CompressedTrackToSkeletonMapTable.Num()
497 Объявляет — const bool bTreatAnimAsAdditive = AnimSequence->IsValidAdditive() && !bForceUseRawData;
498 Объявляет — const FRootMotionReset RootMotionReset( AnimSequence->bEnableRootMotion, AnimSequence->RootMotionRootLock, AnimSequence->bForceRootLock, AnimSequence->ExtractRootTrackTransform(FAnimExtractContext(0.0), /*&RequiredBones*/nullptr), bTreatAnimAsAdditive);
505 Ветка препроцессора — #if WITH_EDITOR
507   Если (bForceUseRawData)
523     Завершает вызов без значения
525   Фрагмент с неоднозначным синтаксисом — else
529 Если (NumTracks != 0)
532   Объявляет — FAnimSequenceDecompressionContext DecompContext(AnimSequence->GetSamplingFrameRate() , AnimSequence->GetSamplingFrameRate().AsFrameTime(AnimSequence->GetPlayLength()).RoundToFrame().Value , AnimSequence->Interpolation , AnimSequence->GetRetargetTransformsSourceName() , *PlatformCompressedData.Get().CompressedDataStructure , AnimSequence->GetSkeleton()->GetRefLocalPoses() , PlatformCompressedData.Get().CompressedTrackToSkeletonMapTable , AnimSequence->GetSkeleton() , AnimSequence->IsValidAdditive() , AnimSequence->GetAdditiveAnimType());
543   Вызывает DecompressBoneTransforms(OutBoneTransforms, PlatformCompressedData.Get(), ExtractionContext, VMContext, DecompContext, AnimSequence->GetRetargetTransforms(), RootMotionReset)
```

<a id="sym-343300"></a>

## UE::UAF::Private::FBlendedCurveWrapper::operator []

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 550 · function

```
UE::Anim::FCurveElement & UE::UAF::Private::FBlendedCurveWrapper::operator [](int32 Index)
```

Возвращает результат индексирования Elements значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Elements.

Границы Ctags · строки 550–553

```
552 Возвращает Elements[Index]
```

<a id="sym-343301"></a>

## UE::UAF::Private::FBlendedCurveWrapper::operator []

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 555 · function

```
const UE::Anim::FCurveElement & UE::UAF::Private::FBlendedCurveWrapper::operator [](int32 Index) const
```

Возвращает результат индексирования Elements значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Elements.

Границы Ctags · строки 555–558

```
557 Возвращает Elements[Index]
```

<a id="sym-343302"></a>

## UE::UAF::Private::FBlendedCurveWrapper::IsSorted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 560 · function

```
bool UE::UAF::Private::FBlendedCurveWrapper::IsSorted() const
```

AST · строки 560–563

```
562 Возвращает bSorted
```

<a id="sym-343303"></a>

## UE::UAF::FDecompressionTools::GetAnimationPose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 567 · function

```
void UE::UAF::FDecompressionTools::GetAnimationPose(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FLODPose & OutAnimationPoseData,bool bForceUseRawData)
```

AST · строки 567–571

```
569 Объявляет — constexpr bool bSuppressForceRootLock = false;
570 Вызывает GetAnimationPose(AnimSequence, ExtractionContext, OutAnimationPoseData, bForceUseRawData, bSuppressForceRootLock)
```

<a id="sym-343304"></a>

## UE::UAF::FDecompressionTools::GetAnimationPose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 573 · function

```
void UE::UAF::FDecompressionTools::GetAnimationPose(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FLODPose & OutAnimationPoseData,bool bForceUseRawData,bool bSuppressForceRootLock)
```

AST · строки 573–616

```
580 Если (OutAnimationPoseData.GetRefPose().IsValid() == false)
582   Завершает вызов без значения
586 Если (bForceUseRawData && AnimSequence->IsValidAdditive())
588   Выбор ветви — switch (AnimSequence->GetAdditiveAnimType())
590     Ветка AAT_LocalSpaceBase
592       Вызывает GetBonePose_Additive(AnimSequence, ExtractionContext, OutAnimationPoseData)
594       Выходит из ближайшего цикла или switch — break;
596     Ветка AAT_RotationOffsetMeshSpace
598       Вызывает GetBonePose_AdditiveMeshRotationOnly(AnimSequence, ExtractionContext, OutAnimationPoseData)
600       Выходит из ближайшего цикла или switch — break;
602     Ветка default
603       Выходит из ближайшего цикла или switch — break;
606 Иначе
608   Вызывает GetBonePose(AnimSequence, ExtractionContext, OutAnimationPoseData, bForceUseRawData, bSuppressForceRootLock)
612 Ветка препроцессора — #if DO_CHECK && WITH_EDITORONLY_DATA
613   Вызывает check(OutAnimationPoseData.LocalTransformsView.IsValid())
```

<a id="sym-343305"></a>

## UE::UAF::FDecompressionTools::GetAnimationPose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 618 · function

```
void UE::UAF::FDecompressionTools::GetAnimationPose(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,const FEvaluationTaskContext & VMContext,FValueBundle & OutCollection,bool bForceUseRawData)
```

AST · строки 618–662

```
620 Объявляет — using namespace UE::UAF;
622 Объявляет — const FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo<FBoneTransformAnimationAttribute>();
623 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = OutCollection.GetBoundValueMaps().Find<FBoneTransformAnimationAttribute>(MappingKey);
624 Если (BoneTransforms == nullptr || BoneTransforms->IsEmpty())
627   Завершает вызов без значения
630 Вызывает check(VMContext.IsValid())
633 Если (bForceUseRawData && AnimSequence->IsValidAdditive())
635   Выбор ветви — switch (AnimSequence->GetAdditiveAnimType())
637     Ветка AAT_LocalSpaceBase
641       Выходит из ближайшего цикла или switch — break;
643     Ветка AAT_RotationOffsetMeshSpace
647       Выходит из ближайшего цикла или switch — break;
649     Ветка default
650       Выходит из ближайшего цикла или switch — break;
653 Иначе
655   Вызывает Private::GetBoneTransforms(AnimSequence, ExtractionContext, VMContext, *BoneTransforms, bForceUseRawData)
659 Ветка препроцессора — #if DO_CHECK && WITH_EDITORONLY_DATA
```

<a id="sym-343306"></a>

## UE::UAF::FDecompressionTools::GetBonePose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 664 · function

```
void UE::UAF::FDecompressionTools::GetBonePose(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FLODPose & OutAnimationPoseData,bool bForceUseRawData)
```

AST · строки 664–668

```
666 Объявляет — constexpr bool bSuppressForceRootLock = false;
667 Вызывает GetBonePose(AnimSequence, ExtractionContext, OutAnimationPoseData, bForceUseRawData, bSuppressForceRootLock)
```

<a id="sym-343307"></a>

## UE::UAF::FDecompressionTools::GetBonePose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 670 · function

```
void UE::UAF::FDecompressionTools::GetBonePose(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FLODPose & OutAnimationPoseData,bool bForceUseRawData,bool bSuppressForceRootLock)
```

AST с фрагментами · строки 670–787

```
677 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimSeq_GetBonePose)
678 Вызывает CSV_SCOPED_TIMING_STAT(Animation, AnimSeq_GetBonePose)
680 Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexToSkeletonBoneIndexMap = OutAnimationPoseData.GetLODBoneIndexToSkeletonBoneIndexMap();
682 Вызывает check(!bForceUseRawData || CanEvaluateRawAnimationData(AnimSequence))
684 Объявляет — const bool bIsBakedAdditive = !bForceUseRawData && AnimSequence->IsValidAdditive();
686 Объявляет — const USkeleton* MySkeleton = AnimSequence->GetSkeleton();
687 Если (!MySkeleton)
689   Вызывает OutAnimationPoseData.SetRefPose(bIsBakedAdditive)
690   Завершает вызов без значения
693 Объявляет — const bool bDisableRetargeting = OutAnimationPoseData.GetDisableRetargeting();
696 Если (bIsBakedAdditive)
699   Вызывает OutAnimationPoseData.SetRefPose(bIsBakedAdditive)
701 Иначе
704   Если (bDisableRetargeting)
706     Объявляет — const TArray<FTransform>& AuthoredOnRefSkeleton = AnimSequence->GetRetargetTransforms();
708     Объявляет — const int32 NumLODBones = LODBoneIndexToSkeletonBoneIndexMap.Num();
709     Объявляет — const int32 NumRawSkeletonBones = AnimSequence->GetSkeleton()->GetReferenceSkeleton().GetRawBoneNum();
711     Цикл — for (int LODBoneIndex = 0; LODBoneIndex < NumLODBones; LODBoneIndex++)
713       Объявляет — const int32 SkeletonBoneIndex = LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex];
716       Если (SkeletonBoneIndex < NumRawSkeletonBones || AuthoredOnRefSkeleton.IsValidIndex(SkeletonBoneIndex))
718         Записывает в OutAnimationPoseData.LocalTransformsView[LODBoneIndex] значение AuthoredOnRefSkeleton[SkeletonBoneIndex]
722   Иначе
724     Вызывает OutAnimationPoseData.SetRefPose()
728 Объявляет — UAnimSequence::FScopedCompressedAnimSequence PlatformCompressedData = AnimSequence->GetCompressedData(ExtractionContext);
729 Объявляет — int32 NumTracks = 0;
731 Ветка препроцессора — #if WITH_EDITOR
732   Записывает в NumTracks значение bForceUseRawData ? AnimSequence->GetDataModelInterface()->GetNumBoneTracks() : PlatformCompressedData.Get().CompressedTrackToSkeletonMapTable.Num()
733   Ветка препроцессора — #else
734     Записывает в NumTracks значение PlatformCompressedData.Get().CompressedTrackToSkeletonMapTable.Num()
737 Объявляет — const bool bTreatAnimAsAdditive = (AnimSequence->IsValidAdditive() && !bForceUseRawData);
738 Объявляет — const bool bApplyForceRootLock = !bSuppressForceRootLock && #if WITH_EDITOR !ExtractionContext.bIgnoreRootLock && #endif AnimSequence->bForceRootLock;
744 Объявляет — const FRootMotionReset RootMotionReset(AnimSequence->bEnableRootMotion, AnimSequence->RootMotionRootLock, bApplyForceRootLock, AnimSequence->ExtractRootTrackTransform(FAnimExtractContext(0.0), /*&RequiredBones*/nullptr), bTreatAnimAsAdditive);
746 Ветка препроцессора — #if WITH_EDITOR
748   Если (bForceUseRawData)
764     Завершает вызов без значения
766   Фрагмент с неоднозначным синтаксисом — else
770 Если (NumTracks != 0)
773   Объявляет — FAnimSequenceDecompressionContext DecompContext(AnimSequence->GetSamplingFrameRate() , AnimSequence->GetSamplingFrameRate().AsFrameTime(AnimSequence->GetPlayLength()).RoundToFrame().Value , AnimSequence->Interpolation , AnimSequence->GetRetargetTransformsSourceName() , *PlatformCompressedData.Get().CompressedDataStructure , AnimSequence->GetSkeleton()->GetRefLocalPoses() , PlatformCompressedData.Get().CompressedTrackToSkeletonMapTable , AnimSequence->GetSkeleton() , AnimSequence->IsValidAdditive() , AnimSequence->GetAdditiveAnimType());
784   Вызывает DecompressPose(OutAnimationPoseData, PlatformCompressedData.Get(), ExtractionContext, DecompContext, AnimSequence->GetRetargetTransforms(), RootMotionReset)
```

<a id="sym-343308"></a>

## UE::UAF::FDecompressionTools::GetBonePose_Additive

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 789 · function

```
void UE::UAF::FDecompressionTools::GetBonePose_Additive(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FLODPose & OutAnimationPoseData)
```

Передаёт управление GetBonePose с аргументами AnimSequence, ExtractionContext, OutAnimationPoseData. Сам вызов записан как отдельная инструкция.

AST · строки 789–794

```
793 Вызывает GetBonePose(AnimSequence, ExtractionContext, OutAnimationPoseData)
```

<a id="sym-343309"></a>

## UE::UAF::FDecompressionTools::GetBonePose_AdditiveMeshRotationOnly

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 796 · function

```
void UE::UAF::FDecompressionTools::GetBonePose_AdditiveMeshRotationOnly(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FLODPose & OutAnimationPoseData)
```

Передаёт управление GetBonePose с аргументами AnimSequence, ExtractionContext, OutAnimationPoseData. Сам вызов записан как отдельная инструкция.

AST · строки 796–801

```
800 Вызывает GetBonePose(AnimSequence, ExtractionContext, OutAnimationPoseData)
```

<a id="sym-343310"></a>

## UE::UAF::FDecompressionTools::GetAnimationCurves

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 803 · function

```
void UE::UAF::FDecompressionTools::GetAnimationCurves(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,FBlendedCurve & OutCurves,bool bForceUseRawData)
```

Передаёт управление AnimSequence->EvaluateCurveData с аргументами OutCurves, ExtractionContext.CurrentTime, bForceUseRawData. Сам вызов записан как отдельная инструкция.

AST · строки 803–806

```
805 Вызывает AnimSequence->EvaluateCurveData(OutCurves, ExtractionContext.CurrentTime, bForceUseRawData)
```

<a id="sym-343311"></a>

## UE::UAF::FDecompressionTools::GetAnimationCurves

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 808 · function

```
void UE::UAF::FDecompressionTools::GetAnimationCurves(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,const FEvaluationTaskContext & VMContext,FValueBundle & OutCollection,bool bForceUseRawData)
```

AST · строки 808–900

```
810 Объявляет — using namespace UE::UAF;
812 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimSeq_EvalCurveData)
814 Если (!VMContext.IsValid())
816   Завершает вызов без значения
819 Объявляет — UAnimSequence::FScopedCompressedAnimSequence PlatformCompressedData = AnimSequence->GetCompressedData(ExtractionContext);
820 Объявляет — const FCompressedAnimSequence& CompressedData = PlatformCompressedData.Get();
822 Объявляет — const bool bEvaluateRawData = bForceUseRawData || !CompressedData.IsCurveDataValid(AnimSequence);
823 Вызывает check(!bForceUseRawData || AnimSequence->CanEvaluateRawAnimationData())
824 Если (AnimSequence->CanEvaluateRawAnimationData() && bEvaluateRawData)
827   Ветка препроцессора — #if WITH_EDITOR
829     Ветка препроцессора — #else
833 Иначе
833   Если (CompressedData.IsCurveDataValid(AnimSequence))
835     Если (CompressedData.CurveCompressionCodec)
837       Вызывает CSV_SCOPED_TIMING_STAT(Animation, EvaluateCurveData)
839       Объявляет — Private::FBlendedCurveWrapper Curves;
840       Вызывает CompressedData.CurveCompressionCodec->DecompressCurves(CompressedData, Curves, ExtractionContext.CurrentTime)
842       Объявляет — const int32 NumDecompressedCurves = Curves.Num();
843       Если (NumDecompressedCurves != 0)
845         Вызывает ensureMsgf(Curves.IsSorted(), TEXT("Decompressed curves must be sorted"))
847         Объявляет — const FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo<FFloatAnimationAttribute>();
848         Объявляет — TBoundValueMap<FFloatAnimationAttribute>* FloatAttributes = OutCollection.GetBoundValueMaps().Find<FFloatAnimationAttribute>(MappingKey);
849         Объявляет — TUnboundValueMap<FFloatAnimationAttribute>* FloatMap = nullptr;
851         Если (FloatAttributes != nullptr && !FloatAttributes->IsEmpty())
854           Объявляет — const FAttributeTypedSetPtr& FloatSet = FloatAttributes->GetTypedSet();
858           Цикл — for (int32 DecompressedCurveIndex = 0; DecompressedCurveIndex < NumDecompressedCurves; ++DecompressedCurveIndex)
860             Объявляет — const UE::Anim::FCurveElement& CurveElement = Curves[DecompressedCurveIndex];
862             Если (const FAttributeBindingIndex BindingIndex = FloatSet->FindBindingIndex(CurveElement.Name))
865               Если (const FAttributeSetIndex AttributeIndex = FloatSet->GetIndex(BindingIndex))
868                 Записывает в (*FloatAttributes)[AttributeIndex].Value значение CurveElement.Value
870               Иначе
875             Иначе
878               Если (FloatMap == nullptr)
880                 Записывает в FloatMap значение OutCollection.GetUnboundValueMaps().Add<FFloatAnimationAttribute>()
883               Вызывает FloatMap->Append(CurveElement.Name, FFloatAnimationAttribute{ CurveElement.Value })
887         Иначе
890           Записывает в FloatMap значение OutCollection.GetUnboundValueMaps().Add<FFloatAnimationAttribute>()
892           Цикл — for (int32 DecompressedCurveIndex = 0; DecompressedCurveIndex < NumDecompressedCurves; ++DecompressedCurveIndex)
894             Вызывает FloatMap->Append(Curves[DecompressedCurveIndex].Name, FFloatAnimationAttribute{ Curves[DecompressedCurveIndex].Value })
```

<a id="sym-343312"></a>

## UE::UAF::FDecompressionTools::GetAnimationAttributes

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 902 · function

```
void UE::UAF::FDecompressionTools::GetAnimationAttributes(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,const FReferencePose & RefPose,UE::Anim::FStackAttributeContainer & OutAttributes,bool bForceUseRawData)
```

AST с фрагментами · строки 902–936

```
904 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EvaluateAttributes)
906 Ветка препроцессора — #if WITH_EDITOR
907   Если (bForceUseRawData)
909     Вызывает AnimSequence->ValidateModel()
911     Перебор — for (const FAnimatedBoneAttribute& Attribute : AnimSequence->GetDataModel()->GetAttributes())
913       Объявляет — const int32 LODBoneIndex = RefPose.GetLODBoneIndexFromSkeletonBoneIndex(Attribute.Identifier.GetBoneIndex());
915       Если (LODBoneIndex != INDEX_NONE)
917         Вызывает UE::Anim::Attributes::GetAttributeValue(OutAttributes, FCompactPoseBoneIndex(LODBoneIndex), Attribute, ExtractionContext.CurrentTime)
921   Фрагмент с неоднозначным синтаксисом — else
924 Перебор — for (const TPair<FAnimationAttributeIdentifier, FAttributeCurve>& BakedAttribute : AnimSequence->AttributeCurves)
926   Объявляет — const int32 LODBoneIndex = RefPose.GetLODBoneIndexFromSkeletonBoneIndex(BakedAttribute.Key.GetBoneIndex());
928   Если (LODBoneIndex != INDEX_NONE)
930     Объявляет — UE::Anim::FAttributeId Info(BakedAttribute.Key.GetName(), FCompactPoseBoneIndex(LODBoneIndex));
931     Объявляет — uint8* AttributePtr = OutAttributes.FindOrAdd(BakedAttribute.Key.GetType(), Info);
932     Вызывает BakedAttribute.Value.EvaluateToPtr(BakedAttribute.Key.GetType(), ExtractionContext.CurrentTime, AttributePtr)
```

<a id="sym-343313"></a>

## UE::UAF::FDecompressionTools::GetAnimationAttributes

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 938 · function

```
void UE::UAF::FDecompressionTools::GetAnimationAttributes(const UAnimSequence * AnimSequence,const FAnimExtractContext & ExtractionContext,const FEvaluationTaskContext & VMContext,FValueBundle & OutCollection,bool bForceUseRawData)
```

AST с фрагментами · строки 938–1062

```
940 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_EvaluateAttributes)
942 Если (!VMContext.IsValid())
944   Завершает вызов без значения
947 Ветка препроцессора — #if WITH_EDITOR && 0 // TODO: Add support for raw attributes
948   Если (bForceUseRawData)
950     Вызывает AnimSequence->ValidateModel()
952     Перебор — for (const FAnimatedBoneAttribute& Attribute : AnimSequence->GetDataModel()->GetAttributes())
954       Объявляет — const int32 LODBoneIndex = RefPose.GetLODBoneIndexFromSkeletonBoneIndex(Attribute.Identifier.GetBoneIndex());
956       Если (LODBoneIndex != INDEX_NONE)
958         Вызывает UE::Anim::Attributes::GetAttributeValue(OutAttributes, FCompactPoseBoneIndex(LODBoneIndex), Attribute, ExtractionContext.CurrentTime)
962   Фрагмент с неоднозначным синтаксисом — else
965 Если (AnimSequence->AttributeCurves.IsEmpty())
967   Завершает вызов без значения
970 Объявляет — const FAttributeNamedSetPtr& NamedSet = VMContext.GetNamedSet();
971 Объявляет — const FAttributeTypedSetPtr BoneTypedSet = NamedSet->FindTypedSet<FBoneTransformAnimationAttribute>();
973 Перебор — for (const TPair<FAnimationAttributeIdentifier, FAttributeCurve>& BakedAttribute : AnimSequence->AttributeCurves)
975   Объявляет — UScriptStruct* AttributeType = BakedAttribute.Key.GetType();
977   Если (const FSkeletonPoseBoneIndex SkeletonBoneIndex = FSkeletonPoseBoneIndex(BakedAttribute.Key.GetBoneIndex()))
981     Объявляет — const FAttributeBindingIndex BoneBindingIndex(SkeletonBoneIndex);
982     Если (BoneTypedSet && BoneTypedSet->GetIndex(BoneBindingIndex).IsValid())
985       Объявляет — const FName AttributeName = BakedAttribute.Key.GetName();
987       Если (const FAttributeTypedSetPtr AttributeTypedSet = NamedSet->FindTypedSet(AttributeType))
989         Если (const FAttributeSetIndex SetIndex = AttributeTypedSet->FindIndex(AttributeName))
993           Объявляет — FBoundValueMap* Map = OutCollection.GetBoundValueMaps().Find(FAttributeMappingKey::MakeFromTo(AttributeType));
994           Вызывает checkf(Map != nullptr, TEXT("This attribute exists within our named set but isn't present in the output collection"))
996           Вызывает Map->SetValueWithSetter(SetIndex, [&ExtractionContext, &BakedAttribute](UScriptStruct* ValueType, uint8* OutValuePtr) { BakedAttribute.Value.EvaluateToPtr(ValueType, ExtractionContext.CurrentTime, OutValuePtr); })
1001         Иначе
1006       Иначе
1009         Объявляет — FUnboundValueMap* AttributeMap = OutCollection.GetUnboundValueMaps().FindOrAdd(AttributeType);
1011         Вызывает AttributeMap->AddWithSetter(AttributeName, [&ExtractionContext, &BakedAttribute](UScriptStruct* ValueType, uint8* OutValuePtr) { BakedAttribute.Value.EvaluateToPtr(ValueType, ExtractionContext.CurrentTime, OutValuePtr); })
1017     Иначе
1022   Иначе
1026     Ветка препроцессора — #if 0
1027       Объявляет — const FName AttributeName = BakedAttribute.Key.GetName();
1029       Если (const FAttributeTypedSetPtr AttributeTypedSet = NamedSet->FindTypedSet(AttributeType))
1031         Если (const FAttributeSetIndex SetIndex = AttributeTypedSet->FindIndex(AttributeName))
1035           Объявляет — FBoundValueMap* Map = OutCollection.FindSetMap(FAttributeMappingKey::MakeFromTo(AttributeType));
1036           Вызывает checkf(Map != nullptr, TEXT("This attribute exists within our named set but isn't present in the output collection"))
1038           Вызывает Map->SetValueWithSetter(SetIndex, [&ExtractionContext, &BakedAttribute](UScriptStruct* ValueType, uint8* OutValuePtr) { BakedAttribute.Value.EvaluateToPtr(ValueType, ExtractionContext.CurrentTime, OutValuePtr); })
1043         Иначе
1048       Иначе
1051         Объявляет — FUnboundValueMap* AttributeMap = OutCollection.FindOrAddMap(AttributeType);
1053         Вызывает AttributeMap->AddWithSetter(AttributeName, [&ExtractionContext, &BakedAttribute](UScriptStruct* ValueType, uint8* OutValuePtr) { BakedAttribute.Value.EvaluateToPtr(ValueType, ExtractionContext.CurrentTime, OutValuePtr); })
```

<a id="sym-343314"></a>

## UE::UAF::FDecompressionTools::GetAnimationAttributes::__anond2d228e80102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 997 · function

```
UE::UAF::FDecompressionTools::GetAnimationAttributes::__anond2d228e80102(UScriptStruct* ValueType, uint8* OutValuePtr)
```

Лямбда AST · строки 997–999

```
996 Захват лямбды — [&ExtractionContext, &BakedAttribute]
998 Вызывает BakedAttribute.Value.EvaluateToPtr(ValueType, ExtractionContext.CurrentTime, OutValuePtr)
```

<a id="sym-343315"></a>

## UE::UAF::FDecompressionTools::GetAnimationAttributes::__anond2d228e80202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 1012 · function

```
UE::UAF::FDecompressionTools::GetAnimationAttributes::__anond2d228e80202(UScriptStruct* ValueType, uint8* OutValuePtr)
```

Лямбда AST · строки 1012–1014

```
1011 Захват лямбды — [&ExtractionContext, &BakedAttribute]
1013 Вызывает BakedAttribute.Value.EvaluateToPtr(ValueType, ExtractionContext.CurrentTime, OutValuePtr)
```

<a id="sym-343316"></a>

## UE::UAF::FDecompressionTools::DecompressPose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 1066 · function

```
void UE::UAF::FDecompressionTools::DecompressPose(FLODPose & OutAnimationPoseData,const FCompressedAnimSequence & CompressedData,const FAnimExtractContext & ExtractionContext,FAnimSequenceDecompressionContext & DecompressionContext,FName RetargetSource,const FRootMotionReset & RootMotionReset)
```

AST · строки 1066–1075

```
1073 Объявляет — const TArray<FTransform>& RetargetTransforms = DecompressionContext.GetSourceSkeleton()->GetRefLocalPoses(RetargetSource);
1074 Вызывает DecompressPose(OutAnimationPoseData, CompressedData, ExtractionContext, DecompressionContext, RetargetTransforms, RootMotionReset)
```

<a id="sym-343317"></a>

## UE::UAF::FDecompressionTools::DecompressPose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/DecompressionTools.cpp, строка 1077 · function

```
void UE::UAF::FDecompressionTools::DecompressPose(FLODPose & OutAnimationPoseData,const FCompressedAnimSequence & CompressedData,const FAnimExtractContext & ExtractionContext,FAnimSequenceDecompressionContext & DecompressionContext,const TArray<FTransform> & RetargetTransforms,const FRootMotionReset & RootMotionReset)
```

AST · строки 1077–1358

```
1084 Объявляет — const FReferencePose& ReferencePose = OutAnimationPoseData.GetRefPose();
1085 Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexToSkeletonBoneIndexMap = OutAnimationPoseData.GetLODBoneIndexToSkeletonBoneIndexMap();
1086 Объявляет — const TArrayView<const FBoneIndexType> SkeletonToLODBoneIndexes = ReferencePose.GetSkeletonBoneIndexToLODBoneIndexMap();
1087 Объявляет — const int32 NumLODBoneIndexes = LODBoneIndexToSkeletonBoneIndexMap.Num();
1089 Объявляет — const int32 NumTracks = CompressedData.CompressedTrackToSkeletonMapTable.Num();
1091 Объявляет — const USkeleton* SourceSkeleton = DecompressionContext.GetSourceSkeleton();
1092 Объявляет — const USkeleton* TargetSkeleton = OutAnimationPoseData.GetSkeletonAsset();
1093 Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
1094 Объявляет — const bool bIsSkeletonRemappingValid = SkeletonRemapping.IsValid();
1096 Объявляет — const bool bUseSourceRetargetModes = TargetSkeleton->GetUseRetargetModesFromCompatibleSkeleton();
1097 Объявляет — const bool bDisableRetargeting = OutAnimationPoseData.GetDisableRetargeting();
1099 Объявляет — FGetBonePoseScratchArea& ScratchArea = FGetBonePoseScratchArea::Get();
1100 Объявляет — BoneTrackArray& SkeletonPairs = ScratchArea.SkeletonPairs;
1101 Объявляет — BoneTrackArray& RotationScalePairs = ScratchArea.RotationScalePairs;
1102 Объявляет — BoneTrackArray& TranslationPairs = ScratchArea.TranslationPairs;
1103 Объявляет — BoneTrackArray& AnimScaleRetargetingPairs = ScratchArea.AnimScaleRetargetingPairs;
1104 Объявляет — BoneTrackArray& AnimRelativeRetargetingPairs = ScratchArea.AnimRelativeRetargetingPairs;
1105 Объявляет — BoneTrackArray& OrientAndScaleRetargetingPairs = ScratchArea.OrientAndScaleRetargetingPairs;
1108 Вызывает SkeletonPairs.Reset()
1109 Вызывает RotationScalePairs.Reset()
1110 Вызывает TranslationPairs.Reset()
1111 Вызывает AnimScaleRetargetingPairs.Reset()
1112 Вызывает AnimRelativeRetargetingPairs.Reset()
1113 Вызывает OrientAndScaleRetargetingPairs.Reset()
1115 Объявляет — const bool bIsMeshSpaceAdditive = DecompressionContext.GetAdditiveType() == AAT_RotationOffsetMeshSpace;
1116 Объявляет — TBitArray<>& AnimatedCompactRotations = ScratchArea.AnimatedCompactRotations;
1117 Если (bIsMeshSpaceAdditive)
1119   Вызывает AnimatedCompactRotations.Init(false, NumLODBoneIndexes)
1120   Обновляет OutAnimationPoseData.Flags операцией |= с ELODPoseFlags::MeshSpaceAdditive
1122 Иначе
1122   Если (DecompressionContext.GetAdditiveType() == AAT_LocalSpaceBase)
1124     Обновляет OutAnimationPoseData.Flags операцией |= с ELODPoseFlags::LocalSpaceAdditive
1128 Вызывает checkSlow((LODBoneIndexToSkeletonBoneIndexMap[0] == FMeshPoseBoneIndex(0).GetInt()))
1130 Объявляет — const bool bFirstTrackIsRootBone = (CompressedData.GetSkeletonIndexFromTrackIndex(0) == 0);
1133 Вызывает SCOPE_CYCLE_COUNTER(STAT_BuildAnimTrackPairs)
1136 Цикл — for (int32 TrackIndex = (bFirstTrackIsRootBone ? 1 : 0); TrackIndex < NumTracks; TrackIndex++)
1138   Объявляет — const int32 SourceSkeletonBoneIndex = CompressedData.GetSkeletonIndexFromTrackIndex(TrackIndex);
1139   Объявляет — const int32 TargetSkeletonBoneIndex = bIsSkeletonRemappingValid ? SkeletonRemapping.GetTargetSkeletonBoneIndex(SourceSkeletonBoneIndex) : SourceSkeletonBoneIndex;
1141   Если (TargetSkeletonBoneIndex != INDEX_NONE)
1143     Объявляет — const int32 LODBoneIndex = TargetSkeletonBoneIndex < SkeletonToLODBoneIndexes.Num() ? SkeletonToLODBoneIndexes[TargetSkeletonBoneIndex] : INDEX_NONE;
1145     Если (LODBoneIndex != INDEX_NONE && LODBoneIndex < NumLODBoneIndexes)
1147       Вызывает RotationScalePairs.Add(BoneTrackPair(LODBoneIndex, TrackIndex))
1149       Если (bIsMeshSpaceAdditive)
1151         Записывает в AnimatedCompactRotations[LODBoneIndex] значение true
1155       Объявляет — const EBoneTranslationRetargetingMode::Type RetargetMode = FAnimationRuntime::GetBoneTranslationRetargetingMode( bUseSourceRetargetModes, SourceSkeletonBoneIndex, TargetSkeletonBoneIndex, SourceSkeleton, TargetSkeleton, bDisableRetargeting);
1164       Выбор ветви — switch (RetargetMode)
1166         Ветка EBoneTranslationRetargetingMode::Skeleton
1167           Вызывает SkeletonPairs.Add(BoneTrackPair(LODBoneIndex, TrackIndex))
1168           Выходит из ближайшего цикла или switch — break;
1169         Ветка EBoneTranslationRetargetingMode::Animation
1170           Вызывает TranslationPairs.Add(BoneTrackPair(LODBoneIndex, TrackIndex))
1171           Выходит из ближайшего цикла или switch — break;
1172         Ветка EBoneTranslationRetargetingMode::AnimationScaled
1173           Вызывает TranslationPairs.Add(BoneTrackPair(LODBoneIndex, TrackIndex))
1174           Вызывает AnimScaleRetargetingPairs.Add(BoneTrackPair(LODBoneIndex, SourceSkeletonBoneIndex))
1175           Выходит из ближайшего цикла или switch — break;
1176         Ветка EBoneTranslationRetargetingMode::AnimationRelative
1177           Вызывает TranslationPairs.Add(BoneTrackPair(LODBoneIndex, TrackIndex))
1181           Если (!DecompressionContext.IsAdditiveAnimation())
1183             Вызывает AnimRelativeRetargetingPairs.Add(BoneTrackPair(LODBoneIndex, SourceSkeletonBoneIndex))
1185           Выходит из ближайшего цикла или switch — break;
1186         Ветка EBoneTranslationRetargetingMode::OrientAndScale
1187           Вызывает TranslationPairs.Add(BoneTrackPair(LODBoneIndex, TrackIndex))
1190           Если (!DecompressionContext.IsAdditiveAnimation())
1192             Вызывает OrientAndScaleRetargetingPairs.Add(BoneTrackPair(LODBoneIndex, SourceSkeletonBoneIndex))
1194           Выходит из ближайшего цикла или switch — break;
1202 Вызывает SCOPE_CYCLE_COUNTER(STAT_ExtractPoseFromAnimData)
1203 Вызывает CSV_SCOPED_TIMING_STAT(Animation, ExtractPoseFromAnimData)
1204 Вызывает CSV_CUSTOM_STAT(Animation, NumberOfExtractedAnimations, 1, ECsvCustomStatOp::Accumulate)
1206 Вызывает DecompressionContext.Seek(ExtractionContext.CurrentTime)
1209 Если (bFirstTrackIsRootBone)
1211   Объявляет — const int32 TrackIndex = 0;
1212   Объявляет — const int32 LODRootBone = 0;
1213   Объявляет — FTransform RootAtom = OutAnimationPoseData.LocalTransformsView[0];
1215   Вызывает CompressedData.BoneCompressionCodec->DecompressBone(DecompressionContext, TrackIndex, RootAtom)
1218   Если (SkeletonRemapping.RequiresReferencePoseRetarget())
1221     Если (!DecompressionContext.IsAdditiveAnimation())
1223       Объявляет — constexpr int32 SkeletonBoneIndex = 0;
1226       Объявляет — const EBoneTranslationRetargetingMode::Type RetargetMode = FAnimationRuntime::GetBoneTranslationRetargetingMode( bUseSourceRetargetModes, SkeletonBoneIndex, SkeletonBoneIndex, SourceSkeleton, TargetSkeleton, bDisableRetargeting);
1234       Вызывает RootAtom.SetRotation(SkeletonRemapping.RetargetBoneRotationToTargetSkeleton(SkeletonBoneIndex, RootAtom.GetRotation()))
1235       Если (RetargetMode != EBoneTranslationRetargetingMode::Skeleton)
1237         Вызывает RootAtom.SetTranslation(SkeletonRemapping.RetargetBoneTranslationToTargetSkeleton(SkeletonBoneIndex, RootAtom.GetTranslation()))
1243   Вызывает FRetargetingTools::RetargetBoneTransform(OutAnimationPoseData.GetRefPose() , DecompressionContext.GetSourceSkeleton() , OutAnimationPoseData.GetSkeletonAsset() , DecompressionContext.AnimName , RetargetTransforms , RootAtom , 0 , LODRootBone , DecompressionContext.IsAdditiveAnimation() , bDisableRetargeting)
1254   Записывает в OutAnimationPoseData.LocalTransformsView[0] значение RootAtom
1257 Если (RotationScalePairs.Num() > 0)
1259   Ветка препроцессора — #if DEFAULT_SOA
1261     Вызывает CompressedData.BoneCompressionCodec->DecompressPose(DecompressionContext, UE::Anim::FAnimPoseDecompressionData(RotationScalePairs, TranslationPairs, RotationScalePairs, OutAnimationPoseData.LocalTransformsView.Rotations, OutAnimationPoseData.LocalTransformsView.Translations, OutAnimationPoseData.LocalTransformsView.Scales3D))
1262     Ветка препроцессора — #else
1264       Объявляет — TArrayView<FTransform> OutPoseBones = OutAnimationPoseData.LocalTransforms.Transforms;
1265       Вызывает CompressedData.BoneCompressionCodec->DecompressPose(DecompressionContext, RotationScalePairs, TranslationPairs, RotationScalePairs, OutPoseBones)
1271 Если (SkeletonRemapping.RequiresReferencePoseRetarget())
1273   Если (DecompressionContext.IsAdditiveAnimation())
1275     Цикл — for (int32 LODBoneIndex = (bFirstTrackIsRootBone ? 1 : 0); LODBoneIndex < NumLODBoneIndexes; ++LODBoneIndex)
1277       Объявляет — const int32 TargetSkeletonBoneIndex = LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex];
1280       Если (DecompressionContext.GetAdditiveType() == AAT_LocalSpaceBase)
1282         Вызывает OutAnimationPoseData.LocalTransformsView[LODBoneIndex].SetRotation(SkeletonRemapping.RetargetAdditiveRotationToTargetSkeleton(TargetSkeletonBoneIndex, OutAnimationPoseData.LocalTransformsView[LODBoneIndex].GetRotation()))
1285       Вызывает FRetargetingTools::TranslationRetargetReferencePoseBone</*bIsAdditive=*/true>( SourceSkeleton, TargetSkeleton, SkeletonRemapping, bUseSourceRetargetModes, bDisableRetargeting, LODBoneIndex, TargetSkeletonBoneIndex, OutAnimationPoseData)
1296   Иначе
1298     Цикл — for (int32 LODBoneIndex = (bFirstTrackIsRootBone ? 1 : 0); LODBoneIndex < NumLODBoneIndexes; ++LODBoneIndex)
1300       Объявляет — const int32 TargetSkeletonBoneIndex = LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex];
1301       Вызывает OutAnimationPoseData.LocalTransformsView[LODBoneIndex].SetRotation(SkeletonRemapping.RetargetBoneRotationToTargetSkeleton(TargetSkeletonBoneIndex, OutAnimationPoseData.LocalTransformsView[LODBoneIndex].GetRotation()))
1303       Вызывает FRetargetingTools::TranslationRetargetReferencePoseBone</*bIsAdditive=*/false>( SourceSkeleton, TargetSkeleton, SkeletonRemapping, bUseSourceRetargetModes, bDisableRetargeting, LODBoneIndex, TargetSkeletonBoneIndex, OutAnimationPoseData)
1317 Если ((ExtractionContext.bExtractRootMotion && RootMotionReset.bEnableRootMotion) || RootMotionReset.bForceRootLock)
1319   Объявляет — FTransform RootTransform = OutAnimationPoseData.LocalTransformsView[0];
1320   Вызывает RootMotionReset.ResetRootBoneForRootMotion(RootTransform, ReferencePose.GetRefPoseTransform(0))
1321   Записывает в OutAnimationPoseData.LocalTransformsView[0] значение RootTransform
1324 Вызывает FRetargetingTools::RetargetPose( ReferencePose, SkeletonRemapping, SkeletonPairs, AnimScaleRetargetingPairs, AnimRelativeRetargetingPairs, OrientAndScaleRetargetingPairs, RetargetTransforms, OutAnimationPoseData)
1334 Если (bIsMeshSpaceAdditive)
1344   Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexToParentLODBoneIndexMap = OutAnimationPoseData.GetLODBoneIndexToParentLODBoneIndexMap();
1347   Цикл — for (int32 LODBoneIndex = 1; LODBoneIndex < NumLODBoneIndexes; ++LODBoneIndex)
1349     Если (!AnimatedCompactRotations[LODBoneIndex])
1352       Объявляет — const FBoneIndexType ParentLODBoneIndex = LODBoneIndexToParentLODBoneIndexMap[LODBoneIndex];
1353       Объявляет — const FQuat ParentRotation = OutAnimationPoseData.LocalTransformsView[ParentLODBoneIndex].GetRotation();
1354       Вызывает OutAnimationPoseData.LocalTransformsView[LODBoneIndex].SetRotation(ParentRotation)
```

<a id="sym-343318"></a>

## FAnimNextExecuteProgramTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ExecuteProgram.cpp, строка 10 · function

```
FAnimNextExecuteProgramTask FAnimNextExecuteProgramTask::Make(TSharedPtr<const UE::UAF::FEvaluationProgram> Program)
```

AST · строки 10–15

```
12 Объявляет — FAnimNextExecuteProgramTask Task;
13 Записывает в Task.Program значение Program
14 Возвращает Task
```

<a id="sym-343319"></a>

## FAnimNextExecuteProgramTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/ExecuteProgram.cpp, строка 17 · function

```
void FAnimNextExecuteProgramTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 17–23

```
19 Если (Program.IsValid())
21   Вызывает Program->Execute(VM)
```

<a id="sym-343320"></a>

## FUAFMakeDynamicAdditiveTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/MakeDynamicAdditive.cpp, строка 10 · function

```
FUAFMakeDynamicAdditiveTask FUAFMakeDynamicAdditiveTask::Make(const EAdditiveAnimationType InAdditiveType)
```

AST · строки 10–15

```
12 Объявляет — FUAFMakeDynamicAdditiveTask Task;
13 Записывает в Task.AdditiveType значение InAdditiveType
14 Возвращает Task
```

<a id="sym-343321"></a>

## FUAFMakeDynamicAdditiveTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/MakeDynamicAdditive.cpp, строка 17 · function

```
void FUAFMakeDynamicAdditiveTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 17–106

```
19 Объявляет — using namespace UE::UAF;
21 Если (VM.GetActiveNamedSet())
24   Объявляет — TUniquePtr<FValueBundle> AdditiveInput;
25   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, AdditiveInput))
28     Завершает вызов без значения
31   Объявляет — FValueSpace ValueSpace;
32   Если (AdditiveType == AAT_RotationOffsetMeshSpace)
34     Записывает в ValueSpace значение FValueSpace(EMixedSpaceFlags::MeshRotation, true)
36   Иначе
38     Записывает в ValueSpace значение FValueSpace(EValueSpaceType::Local, true)
41   Объявляет — FValueBundleStack Output(VM.GetActiveNamedSet());
42   Вызывает Output.InitWithValueSpace(ValueSpace)
44   Объявляет — TUniquePtr<FValueBundle> BaseInput;
45   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, BaseInput))
48     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Output)))
49     Завершает вызов без значения
52   Вызывает UE::UAF::Transformers::FMakeAdditiveSpace::Apply(VM.GetTransformerMap(), *BaseInput, *AdditiveInput, Output)
53   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Output)))
55 Иначе
58   Объявляет — TUniquePtr<FKeyframeState> AdditiveKeyframe;
59   Если (!VM.PopValue(KEYFRAME_STACK_NAME, AdditiveKeyframe))
62     Завершает вызов без значения
65   Объявляет — TUniquePtr<FKeyframeState> BaseKeyframe;
66   Если (!VM.PopValue(KEYFRAME_STACK_NAME, BaseKeyframe))
69     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(VM.MakeReferenceKeyframe(true)))
70     Завершает вызов без значения
73   Объявляет — FKeyframeState OutputKeyframe = VM.MakeUninitializedKeyframe(true);
74   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
77     Вызывает ConvertToAdditive(AdditiveKeyframe->Pose.LocalTransforms.GetConstView(), BaseKeyframe->Pose.LocalTransforms.GetConstView(), OutputKeyframe.Pose.LocalTransforms.GetView())
80   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
84     Вызывает OutputKeyframe.Curves.CopyFrom(AdditiveKeyframe->Curves)
85     Объявляет — FBlendedCurve& BaseCurve = BaseKeyframe->Curves;
86     Объявляет — FBlendedCurve& AdditiveCurve = OutputKeyframe.Curves;
87     Вызывает UE::Anim::FNamedValueArrayUtils::Union( AdditiveCurve, BaseCurve, [](UE::Anim::FCurveElement& InOutTargetCurveElement, const UE::Anim::FCurveElement& InBaseCurveElement, UE::Anim::ENamedValueUnionFlags InFlags) { InOutTargetCurveElement.Value -= InBaseCurveElement.Value; InOutTargetCurveElement.Flags |= InBaseCurveElement.Flags; })
97   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
100     Вызывает OutputKeyframe.Attributes.CopyFrom(AdditiveKeyframe->Attributes)
101     Вызывает UE::Anim::Attributes::ConvertToAdditive(BaseKeyframe->Attributes, OutputKeyframe.Attributes)
104   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(OutputKeyframe)))
```

<a id="sym-343322"></a>

## FUAFMakeDynamicAdditiveTask::Execute::__anoncfd4d4a90102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/MakeDynamicAdditive.cpp, строка 91 · function

```
FUAFMakeDynamicAdditiveTask::Execute::__anoncfd4d4a90102(UE::Anim::FCurveElement& InOutTargetCurveElement, const UE::Anim::FCurveElement& InBaseCurveElement, UE::Anim::ENamedValueUnionFlags InFlags)
```

Лямбда AST · строки 91–94

```
90 Захват лямбды — []
92 Обновляет InOutTargetCurveElement.Value операцией -= с InBaseCurveElement.Value
93 Обновляет InOutTargetCurveElement.Flags операцией |= с InBaseCurveElement.Flags
```

<a id="sym-343323"></a>

## FAnimNextNormalizeKeyframeRotationsTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/NormalizeRotations.cpp, строка 13 · function

```
void FAnimNextNormalizeKeyframeRotationsTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 13–46

```
15 Объявляет — using namespace UE::UAF;
17 Если (VM.GetActiveNamedSet())
19   Объявляет — TUniquePtr<FValueBundle> Collection;
20   Если (!VM.PopValue(ATTRIBUTE_STACK_NAME, Collection))
23     Завершает вызов без значения
26   Вызывает Transformers::FSanitize::Apply(VM.GetTransformerMap(), *Collection)
28   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MoveTemp(Collection))
30 Иначе
32   Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
34     Объявляет — TUniquePtr<FKeyframeState> Keyframe;
35     Если (!VM.PopValue(KEYFRAME_STACK_NAME, Keyframe))
38       Завершает вызов без значения
41     Вызывает NormalizeRotations(Keyframe->Pose.LocalTransforms.GetView())
43     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(Keyframe))
```

<a id="sym-343324"></a>

## FAnimNextAnimSequenceKeyframeTask::MakeFromSampleTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/PushAnimSequenceKeyframe.cpp, строка 14 · function

```
FAnimNextAnimSequenceKeyframeTask FAnimNextAnimSequenceKeyframeTask::MakeFromSampleTime(TWeakObjectPtr<const UAnimSequence> AnimSequence,double SampleTime,bool bInterpolate)
```

AST · строки 14–22

```
16 Объявляет — FAnimNextAnimSequenceKeyframeTask Task;
17 Записывает в Task.AnimSequence значение AnimSequence
18 Записывает в Task.SampleTime значение SampleTime
19 Записывает в Task.bInterpolate значение bInterpolate
21 Возвращает Task
```

<a id="sym-343325"></a>

## FAnimNextAnimSequenceKeyframeTask::MakeFromKeyframeIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/PushAnimSequenceKeyframe.cpp, строка 24 · function

```
FAnimNextAnimSequenceKeyframeTask FAnimNextAnimSequenceKeyframeTask::MakeFromKeyframeIndex(TWeakObjectPtr<const UAnimSequence> AnimSequence,uint32 KeyframeIndex)
```

AST · строки 24–31

```
26 Объявляет — FAnimNextAnimSequenceKeyframeTask Task;
27 Записывает в Task.AnimSequence значение AnimSequence
28 Записывает в Task.KeyframeIndex значение KeyframeIndex
30 Возвращает Task
```

<a id="sym-343326"></a>

## FAnimNextAnimSequenceKeyframeTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/PushAnimSequenceKeyframe.cpp, строка 33 · function

```
void FAnimNextAnimSequenceKeyframeTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 33–144

```
35 Объявляет — using namespace UE::UAF;
37 Объявляет — const FEvaluationTaskContext& VMContext = VM.GetActiveEvaluationContext();
39 Объявляет — const UAnimSequence* AnimSequencePtr = AnimSequence.Get();
40 Если (AnimSequencePtr && AnimSequencePtr->GetSkeleton())
42   Объявляет — const bool bExtractRootMotion = bExtractTrajectory;
43   Объявляет — const FAnimExtractContext ExtractionContext(SampleTime, bExtractRootMotion, DeltaTimeRecord, bLooping);
45   Объявляет — const bool bIsAdditive = AnimSequencePtr->IsValidAdditive();
46   Объявляет — const EAdditiveAnimationType AdditiveType = AnimSequencePtr->GetAdditiveAnimType();
47   Объявляет — const bool bUseRawData = FDecompressionTools::ShouldUseRawData(AnimSequencePtr, ExtractionContext);
49   Если (VMContext.IsValid())
51     Объявляет — FValueSpace ValueSpace;
52     Если (bIsAdditive && AdditiveType == AAT_RotationOffsetMeshSpace)
54       Записывает в ValueSpace значение FValueSpace(EMixedSpaceFlags::MeshRotation, bIsAdditive)
56     Иначе
58       Записывает в ValueSpace значение FValueSpace(EValueSpaceType::Local, bIsAdditive)
61     Объявляет — FValueBundleStack Collection(VMContext.GetNamedSet());
62     Вызывает Collection.InitWithValueSpace(ValueSpace)
64     Вызывает FDecompressionTools::GetAnimationPose(AnimSequencePtr, ExtractionContext, VMContext, Collection, bUseRawData)
65     Вызывает FDecompressionTools::GetAnimationCurves(AnimSequencePtr, ExtractionContext, VMContext, Collection, bUseRawData)
66     Вызывает FDecompressionTools::GetAnimationAttributes(AnimSequencePtr, ExtractionContext, VMContext, Collection, bUseRawData)
69     Если (AnimSequence->HasRootMotion())
71       Объявляет — FAttributeNamedSetPtr NamedSet = Collection.GetNamedSet();
72       Если (FAttributeTypedSetPtr AttributeTypedSet = NamedSet->FindTypedSet<FTransformAnimationAttribute>())
75         Если (const FAttributeSetIndex SetIndex = AttributeTypedSet->FindIndex(UE::Anim::IAnimRootMotionProvider::AttributeName))
79           Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo<FTransformAnimationAttribute>();
80           Объявляет — TBoundValueMap<FTransformAnimationAttribute>* Map = Collection.GetBoundValueMaps().Find<FTransformAnimationAttribute>(MappingKey);
81           Вызывает checkf(Map != nullptr, TEXT("This attribute exists within our named set but isn't present in the output collection"))
83           Объявляет — const FTransform RootMotionTransform = AnimSequence->ExtractRootMotion(ExtractionContext);
84           Записывает в (*Map)[SetIndex].Value значение RootMotionTransform
89     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
91   Иначе
93     Объявляет — FKeyframeState Keyframe = VM.MakeUninitializedKeyframe(bIsAdditive);
95     Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
97       Вызывает FDecompressionTools::GetAnimationPose(AnimSequencePtr, ExtractionContext, Keyframe.Pose, bUseRawData)
100     Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Curves))
102       Вызывает FDecompressionTools::GetAnimationCurves(AnimSequencePtr, ExtractionContext, Keyframe.Curves, bUseRawData)
105     Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes))
107       Вызывает FDecompressionTools::GetAnimationAttributes(AnimSequencePtr, ExtractionContext, Keyframe.Pose.GetRefPose(), Keyframe.Attributes, bUseRawData)
111     Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Attributes | EEvaluationFlags::Trajectory))
114       Если (AnimSequence->HasRootMotion())
118         Если (const UE::Anim::IAnimRootMotionProvider* RootMotionProvider = UE::Anim::IAnimRootMotionProvider::Get())
120           Вызывает RootMotionProvider->SampleRootMotion(ExtractionContext.DeltaTimeRecord, *AnimSequence, ExtractionContext.bLooping, Keyframe.Attributes)
125     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(Keyframe)))
128 Иначе
130   Если (VMContext.IsValid())
132     Объявляет — FValueBundleStack Collection(VMContext.GetNamedSet());
133     Вызывает Collection.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
135     Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
137   Иначе
139     Объявляет — constexpr bool bIsAdditive = false;
140     Объявляет — FKeyframeState Keyframe = VM.MakeReferenceKeyframe(bIsAdditive);
141     Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(Keyframe)))
```

<a id="sym-343327"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/PushPose.cpp, строка 8 · prototype

```
DEFINE_STAT(STAT_AnimNext_Task_PushPose)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-343328"></a>

## FAnimNextPushPoseTask::FAnimNextPushPoseTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/PushPose.cpp, строка 10 · function

```
FAnimNextPushPoseTask::FAnimNextPushPoseTask(const FAnimNextGraphLODPose * InGraphPose)
```

AST · строки 10–13

```
11 Инициализирует — : GraphPose(InGraphPose)
12 Пустое тело функции.
```

<a id="sym-343329"></a>

## FAnimNextPushPoseTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/PushPose.cpp, строка 15 · function

```
FAnimNextPushPoseTask FAnimNextPushPoseTask::Make(const FAnimNextGraphLODPose * InGraphPose)
```

Возвращает результат FAnimNextPushPoseTask с аргументами InGraphPose. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает FAnimNextPushPoseTask(InGraphPose)
```

<a id="sym-343330"></a>

## FAnimNextPushPoseTask::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/PushPose.cpp, строка 20 · function

```
FAnimNextPushPoseTask & FAnimNextPushPoseTask::operator =(const FAnimNextPushPoseTask & Other)
```

Границы Ctags · строки 20–24

```
22 Записывает в GraphPose значение Other.GraphPose
23 Возвращает *this
```

<a id="sym-343331"></a>

## FAnimNextPushPoseTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/PushPose.cpp, строка 26 · function

```
void FAnimNextPushPoseTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 26–46

```
28 Объявляет — using namespace UE::UAF;
30 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_Task_PushPose)
32 Если (VM.GetActiveNamedSet())
35   Объявляет — FValueBundleStack Collection(VM.GetActiveNamedSet());
36   Вызывает Collection.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
38   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
39   Завершает вызов без значения
42 Объявляет — FKeyframeState Keyframe = VM.MakeUninitializedKeyframe(GraphPose->LODPose.IsAdditive());
44 Вызывает Keyframe.CopyFrom(*GraphPose)
45 Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(MoveTemp(Keyframe)))
```

<a id="sym-343332"></a>

## FAnimNextPushReferenceKeyframeTask::MakeFromSkeleton

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/PushReferenceKeyframe.cpp, строка 9 · function

```
FAnimNextPushReferenceKeyframeTask FAnimNextPushReferenceKeyframeTask::MakeFromSkeleton()
```

Возвращает результат FAnimNextPushReferenceKeyframeTask без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 9–12

```
11 Возвращает FAnimNextPushReferenceKeyframeTask()
```

<a id="sym-343333"></a>

## FAnimNextPushReferenceKeyframeTask::MakeFromAdditiveIdentity

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/PushReferenceKeyframe.cpp, строка 14 · function

```
FAnimNextPushReferenceKeyframeTask FAnimNextPushReferenceKeyframeTask::MakeFromAdditiveIdentity()
```

AST · строки 14–20

```
16 Объявляет — FAnimNextPushReferenceKeyframeTask Task;
17 Записывает в Task.bIsAdditive значение true
19 Возвращает Task
```

<a id="sym-343334"></a>

## FAnimNextPushReferenceKeyframeTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/PushReferenceKeyframe.cpp, строка 22 · function

```
void FAnimNextPushReferenceKeyframeTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 22–37

```
24 Объявляет — using namespace UE::UAF;
26 Если (VM.GetActiveNamedSet())
28   Объявляет — FValueBundleStack Collection(VM.GetActiveNamedSet());
29   Вызывает Collection.InitWithValueSpace(FValueSpace(EValueSpaceType::Local, bIsAdditive))
31   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
33 Иначе
35   Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MakeUnique<FKeyframeState>(VM.MakeReferenceKeyframe(bIsAdditive)))
```

<a id="sym-343335"></a>

## FAnimNextSwapTransformsTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/StoreKeyframe.cpp, строка 11 · function

```
FAnimNextSwapTransformsTask FAnimNextSwapTransformsTask::Make(UE::UAF::FTransformArraySoAHeap * A,UE::UAF::FTransformArraySoAHeap * B)
```

AST · строки 11–17

```
13 Объявляет — FAnimNextSwapTransformsTask Task;
14 Записывает в Task.A значение A
15 Записывает в Task.B значение B
16 Возвращает Task
```

<a id="sym-343336"></a>

## FAnimNextSwapTransformsTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/StoreKeyframe.cpp, строка 19 · function

```
void FAnimNextSwapTransformsTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

Передаёт управление Swap с аргументами *A, *B. Сам вызов записан как отдельная инструкция.

AST · строки 19–22

```
21 Вызывает Swap(*A, *B)
```

<a id="sym-343337"></a>

## FAnimNextStoreKeyframeTransformsTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/StoreKeyframe.cpp, строка 24 · function

```
FAnimNextStoreKeyframeTransformsTask FAnimNextStoreKeyframeTransformsTask::Make(UE::UAF::FTransformArraySoAHeap * Dest)
```

AST · строки 24–29

```
26 Объявляет — FAnimNextStoreKeyframeTransformsTask Task;
27 Записывает в Task.Dest значение Dest
28 Возвращает Task
```

<a id="sym-343338"></a>

## FAnimNextStoreKeyframeTransformsTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/StoreKeyframe.cpp, строка 31 · function

```
void FAnimNextStoreKeyframeTransformsTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 31–49

```
33 Объявляет — using namespace UE::UAF;
35 Если (VM.GetActiveNamedSet())
38   Завершает вызов без значения
41 Если (EnumHasAnyFlags(VM.GetFlags(), EEvaluationFlags::Bones))
43   Если (const TUniquePtr<FKeyframeState>* Keyframe = VM.PeekValue<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0))
45     Вызывает Dest->SetNumUninitialized((*Keyframe)->Pose.LocalTransforms.Num())
46     Вызывает CopyTransforms(Dest->GetView(), (*Keyframe)->Pose.LocalTransforms.GetConstView())
```

<a id="sym-343339"></a>

## FAnimNextDuplicateTopKeyframeTask::Make

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/StoreKeyframe.cpp, строка 53 · function

```
FAnimNextDuplicateTopKeyframeTask FAnimNextDuplicateTopKeyframeTask::Make()
```

AST · строки 53–57

```
55 Объявляет — FAnimNextDuplicateTopKeyframeTask Task;
56 Возвращает Task
```

<a id="sym-343340"></a>

## FAnimNextDuplicateTopKeyframeTask::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/EvaluationVM/Tasks/StoreKeyframe.cpp, строка 60 · function

```
void FAnimNextDuplicateTopKeyframeTask::Execute(UE::UAF::FEvaluationVM & VM) const
```

AST · строки 60–94

```
62 Объявляет — using namespace UE::UAF;
64 Если (VM.GetActiveNamedSet())
67   Объявляет — FValueBundleStack Collection(VM.GetActiveNamedSet());
68   Вызывает Collection.InitWithValueSpace(FValueSpace(EValueSpaceType::Local))
70   Вызывает VM.PushValue(ATTRIBUTE_STACK_NAME, MakeUnique<FValueBundle>(MoveTemp(Collection)))
71   Завершает вызов без значения
74 Объявляет — TUniquePtr<FKeyframeState> KeyframeOut;
78 Если (const TUniquePtr<FKeyframeState>* KeyframeIn = VM.PeekValue<TUniquePtr<FKeyframeState>>(KEYFRAME_STACK_NAME, 0))
80   Записывает в KeyframeOut значение MakeUnique<FKeyframeState>(VM.MakeUninitializedKeyframe(false))
81   Вызывает KeyframeOut->Pose.CopyFrom((*KeyframeIn)->Pose)
82   Вызывает KeyframeOut->Curves.CopyFrom((*KeyframeIn)->Curves)
83   Вызывает KeyframeOut->Attributes.CopyFrom((*KeyframeIn)->Attributes)
85 Иначе
88   Записывает в KeyframeOut значение MakeUnique<FKeyframeState>(VM.MakeReferenceKeyframe(false))
89   Вызывает UE_LOGF(LogAnimation, Log, "FAnimNextDuplicateTopKeyframeTask::Execute: There was no valid keyframe to duplicate. Pushing ref pose keyframe instead.")
93 Вызывает VM.PushValue(KEYFRAME_STACK_NAME, MoveTemp(KeyframeOut))
```

<a id="sym-343341"></a>

## UE::UAF::FAnimGraphBuilderContext::Build

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphBuilderContext.cpp, строка 11 · function

```
const UUAFAnimGraph * UE::UAF::FAnimGraphBuilderContext::Build()
```

AST · строки 11–54

```
13 Если (!ensure(TraitWriter.GetGraphSharedData().Num() > 0))
15   Возвращает nullptr
18 Если (!ensure(RootTraitHandle.IsValid()))
20   Возвращает nullptr
24 Объявляет — FGCScopeGuard GCSCope;
27 Объявляет — UUAFAnimGraph* AnimationGraph = NewObject<UUAFAnimGraph>(GetTransientPackage(), NAME_None, RF_Transient);
29 Объявляет — FAnimNextGraphEntryPoint& EntryPoint = AnimationGraph->EntryPoints.AddDefaulted_GetRef();
30 Записывает в EntryPoint.EntryPointName значение AnimationGraph->DefaultEntryPoint
31 Записывает в EntryPoint.RootTraitHandle значение RootTraitHandle
32 Записывает в AnimationGraph->ReferencedVariableStructs значение VariableStructs
33 Записывает в AnimationGraph->GraphReferencedObjects значение TraitWriter.GetGraphReferencedObjects()
34 Записывает в AnimationGraph->GraphReferencedSoftObjects значение TraitWriter.GetGraphReferencedSoftObjects()
35 Вызывает ensure(AnimationGraph->LoadFromArchiveBuffer(TraitWriter.GetGraphSharedData()))
37 Вызывает AnimationGraph->Components.Reserve(ComponentStructs.Num())
38 Перебор — for (const UScriptStruct* ComponentStruct : ComponentStructs)
40   Объявляет — TInstancedStruct<FUAFAssetInstanceComponent> ComponentInstance;
41   Вызывает ComponentInstance.InitializeAsScriptStruct(ComponentStruct)
42   Вызывает AnimationGraph->Components.Add(MoveTemp(ComponentInstance))
45 Записывает в AnimationGraph->ReferencedVariableRigVMAssets значение ReferencedVariableRigVMAssets.Array()
46 Записывает в AnimationGraph->ReferencedVariableAssets значение ReferencedVariableAssets.Array()
49 Операция — (void)AnimationGraph->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
51 Возвращает AnimationGraph
```

<a id="sym-343342"></a>

## UE::UAF::IAnimGraphBuilder::GetKey

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphFactory.cpp, строка 24 · function

```
uint64 UE::UAF::IAnimGraphBuilder::GetKey() const
```

AST · строки 24–27

```
26 Возвращает 0
```

<a id="sym-343343"></a>

## UE::UAF::FAnimGraphFactory::FindGraphParamsForAssetData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphFactory.cpp, строка 33 · function

```
const TPair<FAnimNextFactoryParams,FAnimGraphFactory::FParamsInitializer> * UE::UAF::FAnimGraphFactory::FindGraphParamsForAssetData(FGraphAssetHandleConstView AssetData)
```

AST · строки 33–43

```
35 Объявляет — const UStruct* SearchStruct = AssetData.GetScriptStruct();
36 Объявляет — TPair<FAnimNextFactoryParams, FAnimGraphFactory::FParamsInitializer>* FoundItem = nullptr;
37 Цикл с условием — while (SearchStruct != nullptr && FoundItem == nullptr)
39   Записывает в FoundItem значение DefaultParamsForObject.Find(SearchStruct->GetStructPathName())
40   Записывает в SearchStruct значение SearchStruct->GetSuperStruct()
42 Возвращает FoundItem
```

<a id="sym-343344"></a>

## UE::UAF::FAnimGraphFactory::GetDefaultGraphHost

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphFactory.cpp, строка 45 · function

```
const UUAFAnimGraph * UE::UAF::FAnimGraphFactory::GetDefaultGraphHost()
```

AST · строки 45–49

```
47 Объявляет — const TPair<FAnimNextFactoryParams, FParamsInitializer>* ParamsTask = FindGraphParamsForAssetData(FUAFGraphFactoryAsset_Graph() );
48 Возвращает BuildGraph(ParamsTask->Key.GetBuilder())
```

<a id="sym-343345"></a>

## UE::UAF::FAnimGraphFactory::GetOrBuildGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphFactory.cpp, строка 51 · function

```
const UUAFAnimGraph * UE::UAF::FAnimGraphFactory::GetOrBuildGraph(UE::UAF::FGraphAssetHandleConstView AssetHandle,const FAnimNextFactoryParams & InParams)
```

AST · строки 51–69

```
53 Если (AssetHandle.IsValid() == false)
55   Возвращает nullptr
58 Если (const FUAFGraphFactoryAsset_Graph* AnimationGraphAssetData = AssetHandle.GetPtr<FUAFGraphFactoryAsset_Graph>())
60   Возвращает AnimationGraphAssetData->AnimationGraph
63 Объявляет — FAnimNextFactoryParams Params = InParams.IsValid() ? InParams : GetDefaultParamsForAsset(AssetHandle);
66 Вызывает InitializeDefaultParamsForAsset(AssetHandle, Params)
68 Возвращает BuildGraph(Params.GetBuilder())
```

<a id="sym-343346"></a>

## UE::UAF::FAnimGraphFactory::BuildGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphFactory.cpp, строка 71 · function

```
const UUAFAnimGraph * UE::UAF::FAnimGraphFactory::BuildGraph(const IAnimGraphBuilder & InBuilder)
```

AST · строки 71–102

```
73 Объявляет — uint64 Key = InBuilder.GetKey();
74 Если (Key == 0)
76   Возвращает nullptr
79 Объявляет — auto ProduceGraph = [&InBuilder]() -> TWeakObjectPtr<const UUAFAnimGraph> { FAnimGraphBuilderContext Context; if (InBuilder.Build(Context)) { return Context.Build(); } return nullptr; };
89 Объявляет — TWeakObjectPtr<const UUAFAnimGraph> AnimationGraph;
90 Объявляет — auto ApplyWeakGraph = [&ProduceGraph, &AnimationGraph](TWeakObjectPtr<const UUAFAnimGraph>& InFoundAnimationGraph) { if (InFoundAnimationGraph.IsStale()) { // Found a stale weak ptr, so regenerate (this may be a procedural graph or a previously loaded graph that has been GCed) InFoundAnimationGraph = ProduceGraph(); } AnimationGraph = InFoundAnimationGraph; };
100 Вызывает Private::GAnimationGraphMap.FindOrProduceAndApplyForWrite(Key, ProduceGraph, ApplyWeakGraph)
101 Возвращает AnimationGraph.Get()
```

<a id="sym-343347"></a>

## UE::UAF::FAnimGraphFactory::BuildGraph::__anonec79f2b30102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphFactory.cpp, строка 80 · function

```
TWeakObjectPtr<const UUAFAnimGraph> UE::UAF::FAnimGraphFactory::BuildGraph::__anonec79f2b30102()
```

Лямбда AST · строки 80–87

```
79 Захват лямбды — [&InBuilder]
81 Объявляет — FAnimGraphBuilderContext Context;
82 Если (InBuilder.Build(Context))
84   Возвращает Context.Build()
86 Возвращает nullptr
```

<a id="sym-343348"></a>

## UE::UAF::FAnimGraphFactory::BuildGraph::__anonec79f2b30202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphFactory.cpp, строка 91 · function

```
UE::UAF::FAnimGraphFactory::BuildGraph::__anonec79f2b30202(TWeakObjectPtr<const UUAFAnimGraph>& InFoundAnimationGraph)
```

Лямбда AST · строки 91–98

```
90 Захват лямбды — [&ProduceGraph, &AnimationGraph]
92 Если (InFoundAnimationGraph.IsStale())
95   Записывает в InFoundAnimationGraph значение ProduceGraph()
97 Записывает в AnimationGraph значение InFoundAnimationGraph
```

<a id="sym-343349"></a>

## UE::UAF::FAnimGraphFactory::GetDefaultParamsForAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphFactory.cpp, строка 104 · function

```
FAnimNextFactoryParams UE::UAF::FAnimGraphFactory::GetDefaultParamsForAsset(FGraphAssetHandleConstView Asset)
```

AST · строки 104–127

```
106 Вызывает check(Asset.IsValid())
107 Объявляет — const TPair<FAnimNextFactoryParams, FParamsInitializer>* ParamsTask = FindGraphParamsForAssetData(Asset);
108 Вызывает check(ParamsTask != nullptr)
110 Объявляет — FAnimNextFactoryParams ParamsCopy = ParamsTask->Key;
111 Если (ParamsCopy.Builder.Stacks.Num() > 0)
114   Объявляет — TArray<TArrayView<FAnimNextSimpleAnimGraphBuilderTraitDesc>, TInlineAllocator<8>> TraitDescs;
115   Вызывает TraitDescs.Reserve(ParamsCopy.Builder.Stacks.Num())
116   Перебор — for (FAnimNextSimpleAnimGraphBuilderTraitStackDesc& StackDesc : ParamsCopy.Builder.Stacks)
118     Вызывает TraitDescs.Add(StackDesc.TraitDescs)
121   Если (ParamsTask->Value)
123     Вызывает ParamsTask->Value(Asset, ParamsCopy)
126 Возвращает ParamsCopy
```

<a id="sym-343350"></a>

## UE::UAF::FAnimGraphFactory::InitializeDefaultParamsForAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphFactory.cpp, строка 129 · function

```
void UE::UAF::FAnimGraphFactory::InitializeDefaultParamsForAsset(FGraphAssetHandleConstView Asset,FAnimNextFactoryParams & InOutParams)
```

AST · строки 129–150

```
131 Вызывает check(Asset.IsValid())
132 Объявляет — const TPair<FAnimNextFactoryParams, FParamsInitializer>* ParamsTask = FindGraphParamsForAssetData(Asset);
133 Вызывает check(ParamsTask != nullptr)
135 Если (InOutParams.Builder.Stacks.Num() > 0)
138   Объявляет — TArray<TArrayView<FAnimNextSimpleAnimGraphBuilderTraitDesc>, TInlineAllocator<8>> TraitDescs;
139   Вызывает TraitDescs.Reserve(InOutParams.Builder.Stacks.Num())
140   Перебор — for (FAnimNextSimpleAnimGraphBuilderTraitStackDesc& StackDesc : InOutParams.Builder.Stacks)
142     Вызывает TraitDescs.Add(StackDesc.TraitDescs)
145   Если (ParamsTask->Value)
147     Вызывает ParamsTask->Value(Asset, InOutParams)
```

<a id="sym-343351"></a>

## UE::UAF::FAnimGraphFactory::RegisterAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphFactory.cpp, строка 152 · function

```
void UE::UAF::FAnimGraphFactory::RegisterAsset(const TSubScriptStructOf<FUAFGraphFactoryAsset> & ScriptStruct,FAnimNextFactoryParams && InParams,FParamsInitializer && InInitializer)
```

AST · строки 152–158

```
154 Вызывает checkf(AllFactoryStructs.Contains(ScriptStruct.Get()) == false, TEXT("Attempting to register ScriptStruct %s twice"), *ScriptStruct->GetStructPathName().ToString())
156 Вызывает DefaultParamsForObject.Add(ScriptStruct->GetStructPathName(), { MoveTemp(InParams), MoveTemp(InInitializer) })
157 Вызывает AllFactoryStructs.Add(TSoftObjectPtr<UScriptStruct>(ScriptStruct.Get()))
```

<a id="sym-343352"></a>

## UE::UAF::FAnimGraphFactory::Init

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphFactory.cpp, строка 160 · function

```
void UE::UAF::FAnimGraphFactory::Init()
```

AST · строки 160–163

```
162 Записывает в Private::GAnimGraphFactoryPreExitHandle значение FCoreDelegates::OnEnginePreExit.AddStatic(&FAnimGraphFactory::OnPreExit)
```

<a id="sym-343353"></a>

## UE::UAF::FAnimGraphFactory::Destroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphFactory.cpp, строка 165 · function

```
void UE::UAF::FAnimGraphFactory::Destroy()
```

AST · строки 165–169

```
167 Вызывает FCoreDelegates::OnEnginePreExit.Remove(Private::GAnimGraphFactoryPreExitHandle)
168 Вызывает Private::GAnimGraphFactoryPreExitHandle.Reset()
```

<a id="sym-343354"></a>

## UE::UAF::FAnimGraphFactory::OnPreExit

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimGraphFactory.cpp, строка 171 · function

```
void UE::UAF::FAnimGraphFactory::OnPreExit()
```

AST · строки 171–176

```
173 Вызывает Private::GAnimationGraphMap.Empty()
174 Вызывает DefaultParamsForObject.Empty()
175 Вызывает AllFactoryStructs.Empty()
```

<a id="sym-343355"></a>

## FAnimNextAnimGraphBuilder::GetKey

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextAnimGraphBuilder.cpp, строка 9 · function

```
uint64 FAnimNextAnimGraphBuilder::GetKey() const
```

AST · строки 9–16

```
11 Если (CachedKey == 0)
13   Записывает в CachedKey значение RecalculateKey()
15 Возвращает CachedKey
```

<a id="sym-343356"></a>

## FAnimNextFactoryParams::InitializeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextFactoryParams.cpp, строка 8 · function

```
void FAnimNextFactoryParams::InitializeInstance(FUAFAssetInstance & InInstance) const
```

AST · строки 8–27

```
10 Перебор — for (const FAnimNextSimpleAnimGraphBuilderTraitStackDesc& StackDesc : Builder.Stacks)
12   Перебор — for (const FAnimNextSimpleAnimGraphBuilderTraitDesc& InitializePayload : StackDesc.TraitDescs)
14     Вызывает InInstance.AccessVariablesStruct(InitializePayload.TraitData.GetScriptStruct(), [&InitializePayload](FStructView InStructView) { check(InitializePayload.TraitData.GetScriptStruct() == InStructView.GetScriptStruct()); InStructView.GetScriptStruct()->CopyScriptStruct(InStructView.GetMemory(), InitializePayload.TraitData.GetMemory()); })
22 Объявляет — const UE::UAF::FInstanceTaskContext TaskContext(InInstance);
23 Перебор — for (const UE::UAF::FInstanceTask& InitializeTask : InitializeTasks)
25   Вызывает InitializeTask(TaskContext)
```

<a id="sym-343357"></a>

## FAnimNextFactoryParams::InitializeInstance::__anonc6eefd040102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextFactoryParams.cpp, строка 15 · function

```
FAnimNextFactoryParams::InitializeInstance::__anonc6eefd040102(FStructView InStructView)
```

Лямбда AST · строки 15–18

```
14 Захват лямбды — [&InitializePayload]
16 Вызывает check(InitializePayload.TraitData.GetScriptStruct() == InStructView.GetScriptStruct())
17 Вызывает InStructView.GetScriptStruct()->CopyScriptStruct(InStructView.GetMemory(), InitializePayload.TraitData.GetMemory())
```

<a id="sym-343358"></a>

## FAnimNextFactoryParams::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextFactoryParams.cpp, строка 29 · function

```
void FAnimNextFactoryParams::Reset()
```

AST · строки 29–33

```
31 Вызывает Builder.Reset()
32 Вызывает InitializeTasks.Empty()
```

<a id="sym-343359"></a>

## FAnimNextSimpleAnimGraphBuilder::Build

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 17 · function

```
bool FAnimNextSimpleAnimGraphBuilder::Build(UE::UAF::FAnimGraphBuilderContext & InContext) const
```

AST · строки 17–202

```
19 Объявляет — using namespace UE::UAF;
21 Если (!Validate())
23   Возвращает false
26 Записывает в InContext.ComponentStructs значение ComponentStructs
27 Записывает в InContext.VariableStructs значение VariableStructs
28 Вызывает InContext.ReferencedVariableAssets.Append(ReferencedVariableAssets)
29 Вызывает InContext.ReferencedVariableRigVMAssets.Append(ReferencedVariableRigVMAssets)
32 Объявляет — TMap<FAnimNextVariableReference, int32, TInlineSetAllocator<128>> VariableIndexMap;
33 Вызывает VariableIndexMap.Reserve(VariableStructs.Num() * 4)
34 Объявляет — int32 VariableIndex = 0;
35 Перебор — for (const UScriptStruct* VariableStruct : VariableStructs)
37   Цикл — for (TFieldIterator<FProperty> It(VariableStruct); It; ++It)
39     Вызывает VariableIndexMap.Add(FAnimNextVariableReference::FromName(It->GetFName(), VariableStruct), VariableIndex++)
43 Операция — struct FTraitStackData { FNodeHandle NodeHandle; TArray<TInstancedStruct<FAnimNextTraitSharedData>, TInlineAllocator<4>> TraitStructs; TArray<FTraitUID, TInlineAllocator<4>> TraitUIDs; TMap<TTuple<uint32, uint32, FName>, int32, TInlineSetAllocator<64>> VariableIndexMap; }
51 Объявляет — TArray<FTraitStackData, TInlineAllocator<4>> TraitStacks;
52 Вызывает TraitStacks.Reserve(Stacks.Num())
55 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
57 Объявляет — const int32 NumTraitStacks = Stacks.Num();
58 Цикл — for (int32 TraitStackIndex = 0; TraitStackIndex < NumTraitStacks; ++TraitStackIndex)
60   Объявляет — int32 TraitIndex = 0;
61   Объявляет — const FAnimNextSimpleAnimGraphBuilderTraitStackDesc& StackDesc = Stacks[TraitStackIndex];
63   Объявляет — FTraitStackData TraitStackData;
64   Вызывает TraitStackData.TraitStructs.Reserve(StackDesc.TraitDescs.Num())
65   Вызывает TraitStackData.TraitUIDs.Reserve(StackDesc.TraitDescs.Num())
67   Перебор — for (const FAnimNextSimpleAnimGraphBuilderTraitDesc& TraitDesc : StackDesc.TraitDescs)
69     Вызывает TraitStackData.TraitStructs.Add(TraitDesc.TraitData)
70     Объявляет — const FTrait* Trait = TraitRegistry.Find(TraitDesc.TraitData.GetScriptStruct());
71     Вызывает TraitStackData.TraitUIDs.Add(Trait->GetTraitUID())
73     Цикл — for (TFieldIterator<FProperty> It(TraitDesc.TraitData.GetScriptStruct()); It; ++It)
75       Объявляет — FName PropertyName = It->GetFName();
78       Перебор — for (const FAnimNextSimpleAnimGraphBuilderVariableMapping& VariableMapping : TraitDesc.VariableMappings)
80         Если (PropertyName == VariableMapping.PropertyName)
82           Объявляет — int32* VariableIndexPtr = VariableIndexMap.Find(VariableMapping.VariableReference);
83           Если (ensure(VariableIndexPtr != nullptr))
85             Вызывает TraitStackData.VariableIndexMap.Add({TraitIndex, TraitStackIndex, It->GetFName()}, *VariableIndexPtr)
87           Выходит из ближайшего цикла или switch — break;
92     Операция — TraitIndex++
94   Вызывает TraitStacks.Add(MoveTemp(TraitStackData))
98 Объявляет — auto RegisterNode = [&InContext](FTraitStackData& InTraitStackData) { TArray<uint8> NodeTemplateBuffer; const FNodeTemplate* NodeTemplate = FNodeTemplateBuilder::BuildNodeTemplate(InTraitStackData.TraitUIDs, NodeTemplateBuffer); InTraitStackData.NodeHandle = InContext.TraitWriter.RegisterNode(*NodeTemplate); };
105 Цикл — for (int32 TraitStackIndex = 0; TraitStackIndex < NumTraitStacks; ++TraitStackIndex)
107   Объявляет — FTraitStackData& TraitStackData = TraitStacks[TraitStackIndex];
108   Вызывает RegisterNode(TraitStackData)
111   Если (TraitStackIndex == 0)
113     Записывает в InContext.RootTraitHandle значение FAnimNextEntryPointHandle(TraitStackData.NodeHandle)
118 Цикл — for (int32 TraitStackIndex = 0; TraitStackIndex < NumTraitStacks; ++TraitStackIndex)
120   Объявляет — const FAnimNextSimpleAnimGraphBuilderTraitStackDesc& StackDesc = Stacks[TraitStackIndex];
121   Объявляет — FTraitStackData& StackData = TraitStacks[TraitStackIndex];
122   Если (TraitStacks.IsValidIndex(StackDesc.Link.StackIndex))
124     Объявляет — FTraitStackData& TargetStackData = TraitStacks[StackDesc.Link.StackIndex];
125     Если (TargetStackData.TraitStructs.IsValidIndex(StackDesc.Link.TraitIndex) && !StackDesc.Link.ChildName.IsNone())
127       Объявляет — TInstancedStruct<FAnimNextTraitSharedData>& TargetTraitStruct = TargetStackData.TraitStructs[StackDesc.Link.TraitIndex];
128       Цикл — for (TFieldIterator<FProperty> It(TargetTraitStruct.GetScriptStruct()); It; ++It)
130         Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(*It);
131         Если (StructProperty && StructProperty->GetFName() == StackDesc.Link.ChildName && StructProperty->Struct == FAnimNextTraitHandle::StaticStruct())
133           Объявляет — FAnimNextTraitHandle* Handle = It->ContainerPtrToValuePtr<FAnimNextTraitHandle>(TargetTraitStruct.GetMutableMemory());
134           Записывает в *Handle значение FAnimNextTraitHandle(StackData.NodeHandle)
141 Цикл — for (int32 TraitStackIndex = 0; TraitStackIndex < NumTraitStacks; ++TraitStackIndex)
143   Объявляет — FTraitStackData& TraitStackData = TraitStacks[TraitStackIndex];
146   Объявляет — const FTrait* Trait = TraitRegistry.Find(FAnimNextReferencePoseTraitSharedData::StaticStruct());
147   Объявляет — const FTraitUID RefPoseUID = Trait->GetTraitUID();
148   Перебор — for (TInstancedStruct<FAnimNextTraitSharedData>& TraitStruct : TraitStackData.TraitStructs)
150     Цикл — for (TFieldIterator<FProperty> It(TraitStruct.GetScriptStruct()); It; ++It)
152       Объявляет — FStructProperty* StructProperty = CastField<FStructProperty>(*It);
153       Если (StructProperty && StructProperty->Struct == FAnimNextTraitHandle::StaticStruct())
155         Объявляет — FAnimNextTraitHandle* Handle = It->ContainerPtrToValuePtr<FAnimNextTraitHandle>(TraitStruct.GetMutableMemory());
156         Если (!Handle->GetNodeHandle().IsValid())
158           Объявляет — FTraitStackData RefPoseTraitStackData;
159           Объявляет — TInstancedStruct<FAnimNextTraitSharedData> InstancedStruct;
160           Вызывает InstancedStruct.InitializeAsScriptStruct(FAnimNextReferencePoseTraitSharedData::StaticStruct())
162           Вызывает RefPoseTraitStackData.TraitStructs.Add(MoveTemp(InstancedStruct))
163           Вызывает RefPoseTraitStackData.TraitUIDs.Add(RefPoseUID)
165           Вызывает RegisterNode(RefPoseTraitStackData)
168           Записывает в *Handle значение FAnimNextTraitHandle(RefPoseTraitStackData.NodeHandle)
171           Вызывает TraitStacks.Add(RefPoseTraitStackData)
179 Вызывает InContext.TraitWriter.BeginNodeWriting()
180 Цикл — for (int32 TraitStackIndex = 0; TraitStackIndex < TraitStacks.Num(); ++TraitStackIndex)
182   Объявляет — const FTraitStackData& TraitStackData = TraitStacks[TraitStackIndex];
183   Вызывает InContext.TraitWriter.WriteNode(TraitStackData.NodeHandle, [&TraitStackData, TraitStackIndex](uint32 InTraitIndex, FName InPropertyName) -> uint16 { if (const int32* IndexPtr = TraitStackData.VariableIndexMap.Find({InTraitIndex, TraitStackIndex, InPropertyName})) { return (uint16)*IndexPtr; } return MAX_uint16; }, [&TraitStackData](uint32 InTraitIndex) { return TConstStructView<FAnimNextTraitSharedData>(TraitStackData.TraitStructs[InTraitIndex]); })
197 Вызывает InContext.TraitWriter.EndNodeWriting()
199 Вызывает ensure(InContext.TraitWriter.GetErrorState() == FTraitWriter::EErrorState::None)
201 Возвращает true
```

<a id="sym-343360"></a>

## FAnimNextSimpleAnimGraphBuilder::Build::__anona5772bd00102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 99 · function

```
FAnimNextSimpleAnimGraphBuilder::Build::__anona5772bd00102(FTraitStackData& InTraitStackData)
```

Лямбда AST · строки 99–103

```
98 Захват лямбды — [&InContext]
100 Объявляет — TArray<uint8> NodeTemplateBuffer;
101 Объявляет — const FNodeTemplate* NodeTemplate = FNodeTemplateBuilder::BuildNodeTemplate(InTraitStackData.TraitUIDs, NodeTemplateBuffer);
102 Записывает в InTraitStackData.NodeHandle значение InContext.TraitWriter.RegisterNode(*NodeTemplate)
```

<a id="sym-343361"></a>

## FAnimNextSimpleAnimGraphBuilder::Build::__anona5772bd00202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 185 · function

```
uint16 FAnimNextSimpleAnimGraphBuilder::Build::__anona5772bd00202(uint32 InTraitIndex, FName InPropertyName)
```

Лямбда AST · строки 185–191

```
184 Захват лямбды — [&TraitStackData, TraitStackIndex]
186 Если (const int32* IndexPtr = TraitStackData.VariableIndexMap.Find({InTraitIndex, TraitStackIndex, InPropertyName}))
188   Возвращает (uint16)*IndexPtr
190 Возвращает MAX_uint16
```

<a id="sym-343362"></a>

## FAnimNextSimpleAnimGraphBuilder::Build::__anona5772bd00302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 193 · function

```
FAnimNextSimpleAnimGraphBuilder::Build::__anona5772bd00302(uint32 InTraitIndex)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — [&TraitStackData]
194 Возвращает TConstStructView<FAnimNextTraitSharedData>(TraitStackData.TraitStructs[InTraitIndex])
```

<a id="sym-343363"></a>

## FAnimNextSimpleAnimGraphBuilder::ValidateTraitStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 204 · function

```
bool FAnimNextSimpleAnimGraphBuilder::ValidateTraitStruct(int32 InStackIndex,int32 InTraitIndex,TConstStructView<FAnimNextTraitSharedData> InStruct) const
```

AST · строки 204–223

```
206 Объявляет — using namespace UE::UAF;
208 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
209 Объявляет — const FTrait* Trait = TraitRegistry.Find(InStruct.GetScriptStruct());
210 Если (Trait == nullptr)
212   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: Could not find registered trait"))
213   Возвращает false
216 Если (InTraitIndex == 0 && Trait->GetTraitMode() != ETraitMode::Base)
218   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: First trait should always be a base trait"))
219   Возвращает false
222 Возвращает true
```

<a id="sym-343364"></a>

## FAnimNextSimpleAnimGraphBuilder::ValidateLink

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 225 · function

```
bool FAnimNextSimpleAnimGraphBuilder::ValidateLink(int32 InOutputStackIndex,int32 InInputStackIndex,int32 InInputTraitIndex,FName InInputChildName) const
```

AST · строки 225–256

```
227 Объявляет — using namespace UE::UAF;
229 Если (!Stacks.IsValidIndex(InOutputStackIndex))
231   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: Output stack index is invalid"))
232   Возвращает false
235 Если (!Stacks.IsValidIndex(InInputStackIndex))
237   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: Input stack index is invalid"))
238   Возвращает false
241 Если (!Stacks[InInputStackIndex].TraitDescs.IsValidIndex(InInputTraitIndex))
243   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: Input trait index is invalid"))
244   Возвращает false
247 Объявляет — const UScriptStruct* TraitStruct = Stacks[InInputStackIndex].TraitDescs[InInputTraitIndex].TraitData.GetScriptStruct();
248 Объявляет — const FStructProperty* ChildProperty = CastField<FStructProperty>(TraitStruct->FindPropertyByName(InInputChildName));
249 Если (ChildProperty == nullptr || ChildProperty->Struct != FAnimNextTraitHandle::StaticStruct())
251   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: Input child name is invalid"))
252   Возвращает false
255 Возвращает true
```

<a id="sym-343365"></a>

## FAnimNextSimpleAnimGraphBuilder::ValidateVariableMapping

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 258 · function

```
bool FAnimNextSimpleAnimGraphBuilder::ValidateVariableMapping(FAnimNextVariableReference InVariable,int32 InInputStackIndex,int32 InInputTraitIndex,FName InInputPropertyName) const
```

AST · строки 258–306

```
260 Если (!InVariable.IsValid() || InVariable.GetObject() == nullptr || !InVariable.GetObject()->IsA<UScriptStruct>())
262   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: Variable reference is invalid"))
263   Возвращает false
266 Если (!VariableStructs.Contains(CastChecked<UScriptStruct>(InVariable.GetObject())))
268   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: No variable struct found for variable reference"))
269   Возвращает false
272 Если (!Stacks.IsValidIndex(InInputStackIndex))
274   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: Input stack index is invalid"))
275   Возвращает false
278 Если (!Stacks[InInputStackIndex].TraitDescs.IsValidIndex(InInputTraitIndex))
280   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: Input trait index is invalid"))
281   Возвращает false
284 Объявляет — const UScriptStruct* TraitStruct = Stacks[InInputStackIndex].TraitDescs[InInputTraitIndex].TraitData.GetScriptStruct();
285 Объявляет — const FProperty* ChildProperty = TraitStruct->FindPropertyByName(InInputPropertyName);
286 Если (ChildProperty == nullptr)
288   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: Input property name is invalid"))
289   Возвращает false
292 Объявляет — const FProperty* VariableProperty = InVariable.ResolveProperty();
293 Если (VariableProperty == nullptr)
295   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: Variable property is invalid"))
296   Возвращает false
299 Если (VariableProperty->GetClass() != ChildProperty->GetClass())
301   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: Variable mapping property class does not match"))
302   Возвращает false
305 Возвращает true
```

<a id="sym-343366"></a>

## FAnimNextSimpleAnimGraphBuilder::Validate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 308 · function

```
bool FAnimNextSimpleAnimGraphBuilder::Validate() const
```

AST · строки 308–353

```
310 Если (Stacks.Num() == 0)
312   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: No stacks found"))
313   Возвращает false
316 Цикл — for(int32 StackIndex = 0; StackIndex < Stacks.Num(); ++StackIndex)
318   Объявляет — const FAnimNextSimpleAnimGraphBuilderTraitStackDesc& StackDesc = Stacks[StackIndex];
319   Объявляет — const int32 NumTraits = StackDesc.TraitDescs.Num();
320   Если (NumTraits == 0)
322     Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: Empty stack found"))
323     Возвращает false
326   Цикл — for (int32 TraitIndex = 0; TraitIndex < NumTraits; ++TraitIndex)
328     Объявляет — const FAnimNextSimpleAnimGraphBuilderTraitDesc& TraitDesc = StackDesc.TraitDescs[TraitIndex];
329     Если (!ValidateTraitStruct(StackIndex, TraitIndex, TraitDesc.TraitData))
331       Возвращает false
334     Если (StackDesc.Link.StackIndex != INDEX_NONE)
336       Если (!ValidateLink(StackIndex, StackDesc.Link.StackIndex, StackDesc.Link.TraitIndex, StackDesc.Link.ChildName))
338         Возвращает false
342     Перебор — for(const FAnimNextSimpleAnimGraphBuilderVariableMapping& VariableMapping : TraitDesc.VariableMappings)
344       Если (!ValidateVariableMapping(VariableMapping.VariableReference, StackIndex, TraitIndex, VariableMapping.PropertyName))
346         Возвращает false
352 Возвращает true
```

<a id="sym-343367"></a>

## FAnimNextSimpleAnimGraphBuilder::AutoMapTraitHelper

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 355 · function

```
void FAnimNextSimpleAnimGraphBuilder::AutoMapTraitHelper(int32 InStackIndex,const UScriptStruct * TraitStruct)
```

AST · строки 355–385

```
357 Если (!VariableStructs.Contains(TraitStruct))
359   Вызывает VariableStructs.Add(TraitStruct)
362 Объявляет — const int32 TraitIndex = Stacks[InStackIndex].TraitDescs.IndexOfByPredicate([TraitStruct](const FAnimNextSimpleAnimGraphBuilderTraitDesc& InDesc) { return InDesc.TraitData.GetScriptStruct() == TraitStruct; });
367 Если (ensure(TraitIndex != INDEX_NONE))
369   Цикл — for (TFieldIterator<FProperty> It(TraitStruct); It; ++It)
372     Если (FStructProperty* StructProperty = CastField<FStructProperty>(*It))
374       Если (StructProperty->Struct == FAnimNextTraitHandle::StaticStruct())
376         Переходит к следующей итерации — continue;
380     Объявляет — const FName PropertyName = It->GetFName();
381     Объявляет — const FAnimNextVariableReference VariableReference = FAnimNextVariableReference::FromName(PropertyName, TraitStruct);
382     Вызывает AddVariableMapping(VariableReference, InStackIndex, TraitIndex, PropertyName)
```

<a id="sym-343368"></a>

## FAnimNextSimpleAnimGraphBuilder::AutoMapTraitHelper::__anona5772bd00402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 363 · function

```
FAnimNextSimpleAnimGraphBuilder::AutoMapTraitHelper::__anona5772bd00402(const FAnimNextSimpleAnimGraphBuilderTraitDesc& InDesc)
```

Лямбда AST · строки 363–365

```
362 Захват лямбды — [TraitStruct]
364 Возвращает InDesc.TraitData.GetScriptStruct() == TraitStruct
```

<a id="sym-343369"></a>

## FAnimNextSimpleAnimGraphBuilder::AddTraitStructView

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 387 · function

```
void FAnimNextSimpleAnimGraphBuilder::AddTraitStructView(int32 InStackIndex,UE::UAF::ETraitVariableMapping InMapping,TConstStructView<FAnimNextTraitSharedData> InStructView)
```

AST · строки 387–425

```
389 Объявляет — using namespace UE::UAF;
391 Если (Stacks.Num() < InStackIndex + 1)
393   Вызывает Stacks.SetNum(InStackIndex + 1)
396 Если (!ValidateTraitStruct(InStackIndex, Stacks[InStackIndex].TraitDescs.Num(), InStructView))
398   Завершает вызов без значения
401 Объявляет — const UScriptStruct* TraitStruct = InStructView.GetScriptStruct();
403 Объявляет — auto FindExistingTrait = [&InStructView](const FAnimNextSimpleAnimGraphBuilderTraitDesc& InExistingDesc) { return InStructView.GetScriptStruct() == InExistingDesc.TraitData.GetScriptStruct(); };
408 Если (FAnimNextSimpleAnimGraphBuilderTraitDesc* ExistingDesc = Stacks[InStackIndex].TraitDescs.FindByPredicate(FindExistingTrait))
410   Записывает в ExistingDesc->TraitData значение InStructView
412 Иначе
414   Объявляет — FAnimNextSimpleAnimGraphBuilderTraitDesc Desc;
415   Записывает в Desc.TraitData значение InStructView
416   Вызывает Stacks[InStackIndex].TraitDescs.Emplace(MoveTemp(Desc))
419 Если (InMapping == ETraitVariableMapping::All)
421   Вызывает AutoMapTraitHelper(InStackIndex, TraitStruct)
424 Вызывает InvalidateKey()
```

<a id="sym-343370"></a>

## FAnimNextSimpleAnimGraphBuilder::AddTraitStructView::__anona5772bd00502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 404 · function

```
FAnimNextSimpleAnimGraphBuilder::AddTraitStructView::__anona5772bd00502(const FAnimNextSimpleAnimGraphBuilderTraitDesc& InExistingDesc)
```

Лямбда AST · строки 404–406

```
403 Захват лямбды — [&InStructView]
405 Возвращает InStructView.GetScriptStruct() == InExistingDesc.TraitData.GetScriptStruct()
```

<a id="sym-343371"></a>

## FAnimNextSimpleAnimGraphBuilder::AddTraitInstancedStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 427 · function

```
void FAnimNextSimpleAnimGraphBuilder::AddTraitInstancedStruct(int32 InStackIndex,UE::UAF::ETraitVariableMapping InMapping,TInstancedStruct<FAnimNextTraitSharedData> && InStruct)
```

AST · строки 427–465

```
429 Объявляет — using namespace UE::UAF;
431 Если (Stacks.Num() < InStackIndex + 1)
433   Вызывает Stacks.SetNum(InStackIndex + 1)
436 Если (!ValidateTraitStruct(InStackIndex, Stacks[InStackIndex].TraitDescs.Num(), InStruct))
438   Завершает вызов без значения
441 Объявляет — const UScriptStruct* TraitStruct = InStruct.GetScriptStruct();
443 Объявляет — auto FindExistingTrait = [&InStruct](const FAnimNextSimpleAnimGraphBuilderTraitDesc& InExistingDesc) { return InStruct.GetScriptStruct() == InExistingDesc.TraitData.GetScriptStruct(); };
448 Если (FAnimNextSimpleAnimGraphBuilderTraitDesc* ExistingDesc = Stacks[InStackIndex].TraitDescs.FindByPredicate(FindExistingTrait))
450   Записывает в ExistingDesc->TraitData значение MoveTemp(InStruct)
452 Иначе
454   Объявляет — FAnimNextSimpleAnimGraphBuilderTraitDesc Desc;
455   Записывает в Desc.TraitData значение MoveTemp(InStruct)
456   Вызывает Stacks[InStackIndex].TraitDescs.Emplace(MoveTemp(Desc))
459 Если (InMapping == ETraitVariableMapping::All)
461   Вызывает AutoMapTraitHelper(InStackIndex, TraitStruct)
464 Вызывает InvalidateKey()
```

<a id="sym-343372"></a>

## FAnimNextSimpleAnimGraphBuilder::AddTraitInstancedStruct::__anona5772bd00602

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 444 · function

```
FAnimNextSimpleAnimGraphBuilder::AddTraitInstancedStruct::__anona5772bd00602(const FAnimNextSimpleAnimGraphBuilderTraitDesc& InExistingDesc)
```

Лямбда AST · строки 444–446

```
443 Захват лямбды — [&InStruct]
445 Возвращает InStruct.GetScriptStruct() == InExistingDesc.TraitData.GetScriptStruct()
```

<a id="sym-343373"></a>

## FAnimNextSimpleAnimGraphBuilder::AddLink

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 467 · function

```
void FAnimNextSimpleAnimGraphBuilder::AddLink(int32 InOutputStackIndex,int32 InInputStackIndex,int32 InInputTraitIndex,FName InInputChildName)
```

AST · строки 467–478

```
469 Если (ValidateLink(InOutputStackIndex, InInputStackIndex, InInputTraitIndex, InInputChildName))
471   Объявляет — FAnimNextSimpleAnimGraphBuilderTraitStackDesc& StackDesc = Stacks[InOutputStackIndex];
472   Записывает в StackDesc.Link.StackIndex значение InInputStackIndex
473   Записывает в StackDesc.Link.TraitIndex значение InInputTraitIndex
474   Записывает в StackDesc.Link.ChildName значение InInputChildName
477 Вызывает InvalidateKey()
```

<a id="sym-343374"></a>

## FAnimNextSimpleAnimGraphBuilder::AddVariableMapping

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 480 · function

```
void FAnimNextSimpleAnimGraphBuilder::AddVariableMapping(FAnimNextVariableReference InVariable,int32 InInputStackIndex,int32 InInputTraitIndex,FName InInputPropertyName)
```

AST · строки 480–491

```
482 Если (ValidateVariableMapping(InVariable, InInputStackIndex, InInputTraitIndex, InInputPropertyName))
484   Объявляет — FAnimNextSimpleAnimGraphBuilderVariableMapping Mapping;
485   Записывает в Mapping.VariableReference значение InVariable
486   Записывает в Mapping.PropertyName значение InInputPropertyName
487   Вызывает Stacks[InInputStackIndex].TraitDescs[InInputTraitIndex].VariableMappings.Add(Mapping)
490 Вызывает InvalidateKey()
```

<a id="sym-343375"></a>

## FAnimNextSimpleAnimGraphBuilder::AddVariableMappingToAll

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 493 · function

```
void FAnimNextSimpleAnimGraphBuilder::AddVariableMappingToAll(FAnimNextVariableReference InVariable,FName InInputPropertyName)
```

AST · строки 493–526

```
495 Если (!InVariable.IsValid() || InVariable.GetObject() == nullptr || !InVariable.GetObject()->IsA<UScriptStruct>())
497   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: Variable reference is invalid"))
498   Завершает вызов без значения
501 Если (!VariableStructs.Contains(CastChecked<UScriptStruct>(InVariable.GetObject())))
503   Вызывает ensureMsgf(false, TEXT("FAnimNextSimpleAnimGraphBuilder: No variable struct found for variable reference"))
504   Завершает вызов без значения
507 Перебор — for (FAnimNextSimpleAnimGraphBuilderTraitStackDesc& StackDesc : Stacks)
509   Перебор — for(FAnimNextSimpleAnimGraphBuilderTraitDesc& TraitDesc : StackDesc.TraitDescs)
511     Цикл — for (TFieldIterator<FProperty> It(TraitDesc.TraitData.GetScriptStruct()); It; ++It)
513       Объявляет — const FName PropertyName = It->GetFName();
514       Если (PropertyName == InInputPropertyName)
516         Объявляет — FAnimNextSimpleAnimGraphBuilderVariableMapping Mapping;
517         Записывает в Mapping.VariableReference значение InVariable
518         Записывает в Mapping.PropertyName значение InInputPropertyName
519         Вызывает TraitDesc.VariableMappings.Add(Mapping)
521         Вызывает InvalidateKey()
```

<a id="sym-343376"></a>

## FAnimNextSimpleAnimGraphBuilder::AddVariableStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 528 · function

```
void FAnimNextSimpleAnimGraphBuilder::AddVariableStruct(const UScriptStruct * InStruct)
```

AST · строки 528–532

```
530 Вызывает VariableStructs.Add(InStruct)
531 Вызывает InvalidateKey()
```

<a id="sym-343377"></a>

## FAnimNextSimpleAnimGraphBuilder::AddVariablesRigVMAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 534 · function

```
void FAnimNextSimpleAnimGraphBuilder::AddVariablesRigVMAsset(const TScriptInterface<const IRigVMRuntimeAssetInterface> & RigVMAssetInterface)
```

AST · строки 534–538

```
536 Вызывает ReferencedVariableRigVMAssets.Add(RigVMAssetInterface)
537 Вызывает InvalidateKey()
```

<a id="sym-343378"></a>

## FAnimNextSimpleAnimGraphBuilder::AddVariablesAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 540 · function

```
void FAnimNextSimpleAnimGraphBuilder::AddVariablesAsset(const TObjectPtr<const UUAFRigVMAsset> & UAFAsset)
```

AST · строки 540–544

```
542 Вызывает ReferencedVariableAssets.Add(UAFAsset)
543 Вызывает InvalidateKey()
```

<a id="sym-343379"></a>

## FAnimNextSimpleAnimGraphBuilder::AddComponentStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 546 · function

```
void FAnimNextSimpleAnimGraphBuilder::AddComponentStruct(const UScriptStruct * InStruct)
```

AST · строки 546–565

```
548 Объявляет — using namespace UE::UAF;
550 Объявляет — auto FindExistingStruct = [&InStruct](const UScriptStruct* InExistingStruct) { return InStruct == InExistingStruct; };
555 Если (TObjectPtr<const UScriptStruct>* ExistingStruct = ComponentStructs.FindByPredicate(FindExistingStruct))
557   Записывает в *ExistingStruct значение InStruct
559 Иначе
561   Вызывает ComponentStructs.Emplace(InStruct)
564 Вызывает InvalidateKey()
```

<a id="sym-343380"></a>

## FAnimNextSimpleAnimGraphBuilder::AddComponentStruct::__anona5772bd00702

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 551 · function

```
FAnimNextSimpleAnimGraphBuilder::AddComponentStruct::__anona5772bd00702(const UScriptStruct* InExistingStruct)
```

Лямбда AST · строки 551–553

```
550 Захват лямбды — [&InStruct]
552 Возвращает InStruct == InExistingStruct
```

<a id="sym-343381"></a>

## FAnimNextSimpleAnimGraphBuilder::RecalculateKey

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Factory/AnimNextSimpleAnimGraphBuilder.cpp, строка 567 · function

```
uint64 FAnimNextSimpleAnimGraphBuilder::RecalculateKey() const
```

AST · строки 567–625

```
569 Объявляет — FXxHash64Builder Hash;
570 Объявляет — const int32 NumStacks = Stacks.Num();
571 Вызывает Hash.Update(&NumStacks, sizeof(NumStacks))
572 Перебор — for (const FAnimNextSimpleAnimGraphBuilderTraitStackDesc& StackDesc : Stacks)
574   Объявляет — const int32 StackSize = StackDesc.TraitDescs.Num();
575   Вызывает Hash.Update(&StackSize, sizeof(StackSize))
576   Вызывает Hash.Update(&StackDesc.Link, sizeof(StackDesc.Link))
577   Перебор — for(const FAnimNextSimpleAnimGraphBuilderTraitDesc& TraitDesc : StackDesc.TraitDescs)
579     Объявляет — const UScriptStruct* Struct = TraitDesc.TraitData.GetScriptStruct();
580     Вызывает Hash.Update(&Struct, sizeof(Struct))
582     Объявляет — const int32 NumVariableMappings = TraitDesc.VariableMappings.Num();
583     Вызывает Hash.Update(&NumVariableMappings, sizeof(NumVariableMappings))
584     Перебор — for (const FAnimNextSimpleAnimGraphBuilderVariableMapping& VariableMapping : TraitDesc.VariableMappings)
586       Объявляет — uint32 VariableHash = GetTypeHash(VariableMapping.VariableReference);
587       Вызывает Hash.Update(&VariableHash, sizeof(VariableHash))
588       Объявляет — uint32 PropertyNameHash = GetTypeHash(VariableMapping.PropertyName);
589       Вызывает Hash.Update(&PropertyNameHash, sizeof(PropertyNameHash))
594 Объявляет — const int32 NumVariables = VariableStructs.Num();
595 Вызывает Hash.Update(&NumVariables, sizeof(NumVariables))
596 Перебор — for (const UScriptStruct* VariableStruct : VariableStructs)
598   Вызывает Hash.Update(&VariableStruct, sizeof(VariableStruct))
601 Объявляет — const int32 NumComponents = ComponentStructs.Num();
602 Вызывает Hash.Update(&NumComponents, sizeof(NumComponents))
603 Перебор — for (const UScriptStruct* ComponentStruct: ComponentStructs)
605   Вызывает Hash.Update(&ComponentStruct, sizeof(ComponentStruct))
608 Объявляет — const int32 NumReferencedVariableAssets = ReferencedVariableAssets.Num();
609 Вызывает Hash.Update(&NumReferencedVariableAssets, sizeof(NumReferencedVariableAssets))
610 Перебор — for (auto ReferencedVariableAsset : ReferencedVariableAssets)
612   Объявляет — uint64 ObjHash = GetTypeHash(ReferencedVariableAsset);
613   Вызывает Hash.Update(&ObjHash, sizeof(ObjHash))
616 Объявляет — const int32 NumReferencedVariableRigVMAssets = ReferencedVariableRigVMAssets.Num();
617 Вызывает Hash.Update(&NumReferencedVariableRigVMAssets, sizeof(NumReferencedVariableRigVMAssets))
618 Перебор — for (auto ReferencedVariableRigVMAsset : ReferencedVariableRigVMAssets)
620   Объявляет — uint64 ObjHash = GetTypeHash(ReferencedVariableRigVMAsset);
621   Вызывает Hash.Update(&ObjHash, sizeof(ObjHash))
624 Возвращает Hash.Finalize().Hash
```

<a id="sym-343382"></a>

## FAnimNode_AnimNextGraph::FAnimNode_AnimNextGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraph/AnimNode_AnimNextGraph.cpp, строка 28 · function

```
FAnimNode_AnimNextGraph::FAnimNode_AnimNextGraph()
```

AST · строки 28–33

```
29 Инициализирует — : FAnimNode_CustomProperty() , AnimationGraph(nullptr) , LODThreshold(INDEX_NONE)
32 Пустое тело функции.
```

<a id="sym-343383"></a>

## FAnimNode_AnimNextGraph::OnInitializeAnimInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraph/AnimNode_AnimNextGraph.cpp, строка 35 · function

```
void FAnimNode_AnimNextGraph::OnInitializeAnimInstance(const FAnimInstanceProxy * InProxy,const UAnimInstance * InAnimInstance)
```

AST с фрагментами · строки 35–42

```
37 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
39 Вызывает FAnimNode_CustomProperty::OnInitializeAnimInstance(InProxy, InAnimInstance)
41 Вызывает InitializeProperties(InAnimInstance, GetTargetClass())
```

<a id="sym-343384"></a>

## FAnimNode_AnimNextGraph::GatherDebugData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraph/AnimNode_AnimNextGraph.cpp, строка 44 · function

```
void FAnimNode_AnimNextGraph::GatherDebugData(FNodeDebugData & DebugData)
```

AST с фрагментами · строки 44–49

```
46 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
48 Вызывает SourceLink.GatherDebugData(DebugData.BranchFlow(1.f))
```

<a id="sym-343385"></a>

## FAnimNode_AnimNextGraph::Update_AnyThread

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraph/AnimNode_AnimNextGraph.cpp, строка 51 · function

```
void FAnimNode_AnimNextGraph::Update_AnyThread(const FAnimationUpdateContext & Context)
```

AST с фрагментами · строки 51–72

```
53 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
55 Объявляет — using namespace UE::UAF;
57 Вызывает SourceLink.Update(Context)
59 Если (IsLODEnabled(Context.AnimInstanceProxy) && !CVarAnimNextForceAnimBP.GetValueOnAnyThread() && GraphInstance.IsValid())
61   Вызывает GetEvaluateGraphExposedInputs().Execute(Context)
63   Вызывает PropagateInputProperties(Context.AnimInstanceProxy->GetAnimInstanceObject())
65   Объявляет — FUpdateGraphContext UpdateGraphContext(*GraphInstance.Get(), Context.GetDeltaTime());
66   Вызывает UE::UAF::UpdateGraph(UpdateGraphContext)
69 Вызывает FAnimNode_CustomProperty::Update_AnyThread(Context)
```

<a id="sym-343386"></a>

## FAnimNode_AnimNextGraph::Initialize_AnyThread

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraph/AnimNode_AnimNextGraph.cpp, строка 74 · function

```
void FAnimNode_AnimNextGraph::Initialize_AnyThread(const FAnimationInitializeContext & Context)
```

AST с фрагментами · строки 74–95

```
76 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
78 Объявляет — using namespace UE::UAF;
80 Вызывает SourceLink.Initialize(Context)
83 Если (GraphInstance.IsValid() && !GraphInstance->UsesAnimationGraph(AnimationGraph))
85   Вызывает GraphInstance.Reset()
89 Если (!GraphInstance.IsValid())
91   Записывает в GraphInstance значение AnimationGraph->AllocateInstance()
94 Вызывает FAnimNode_CustomProperty::Initialize_AnyThread(Context)
```

<a id="sym-343387"></a>

## FAnimNode_AnimNextGraph::CacheBones_AnyThread

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraph/AnimNode_AnimNextGraph.cpp, строка 97 · function

```
void FAnimNode_AnimNextGraph::CacheBones_AnyThread(const FAnimationCacheBonesContext & Context)
```

AST с фрагментами · строки 97–104

```
99 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
101 Вызывает FAnimNode_CustomProperty::CacheBones_AnyThread(Context)
103 Вызывает SourceLink.CacheBones(Context)
```

<a id="sym-343388"></a>

## FAnimNode_AnimNextGraph::Evaluate_AnyThread

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraph/AnimNode_AnimNextGraph.cpp, строка 106 · function

```
void FAnimNode_AnimNextGraph::Evaluate_AnyThread(FPoseContext & Output)
```

AST с фрагментами · строки 106–187

```
108 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
110 Объявляет — using namespace UE::UAF;
112 Если (!CVarAnimNextForceAnimBP.GetValueOnAnyThread() && GraphInstance.IsValid())
114   Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = Output.AnimInstanceProxy->GetSkelMeshComponent();
115   Вызывает check(SkeletalMeshComponent != nullptr)
117   Объявляет — FDataHandle RefPoseHandle = FDataRegistry::Get()->GetOrGenerateReferencePose(SkeletalMeshComponent);
118   Объявляет — FAnimNextGraphReferencePose GraphReferencePose(RefPoseHandle);
120   Объявляет — const int32 LODLevel = Output.AnimInstanceProxy->GetLODLevel();
122   Объявляет — const UE::UAF::FReferencePose& RefPose = RefPoseHandle.GetRef<UE::UAF::FReferencePose>();
123   Объявляет — FAnimNextGraphLODPose ResultPose;
124   Записывает в ResultPose.LODPose значение FLODPoseHeap(RefPose, LODLevel, true, Output.ExpectsAdditivePose())
127   Объявляет — UE::UAF::FEvaluateGraphContext EvaluateGraphContext(*GraphInstance.Get(), RefPose, LODLevel);
129   Если (UE::UAF::UseAbstractSkeletonRuntime())
131     Объявляет — USkeletalMesh* SkeletalMesh = SkeletalMeshComponent->GetSkeletalMeshAsset();
132     Вызывает check(SkeletalMesh)
135     Объявляет — USkeleton* Skeleton = const_cast<USkeleton*>(RefPose.GetSkeletonAsset());
136     Вызывает check(Skeleton)
138     Объявляет — UUAFSkeletonUserData* UserData = UUAFSkeletonUserData::FromSkeleton(Skeleton);
139     Объявляет — UAbstractSkeletonSetBinding* Binding = UserData ? UserData->GetSetBinding() : nullptr;
140     Объявляет — FName SetName;
142     Вызывает EvaluateGraphContext.SetSkeletonSet(Binding, SkeletalMesh, SetName)
145   Объявляет — const FEvaluationProgram EvaluationProgram = UE::UAF::EvaluateGraph(EvaluateGraphContext);
147   Объявляет — FEvaluationVM EvaluationVM(EEvaluationFlags::All, RefPose, LODLevel);
148   Объявляет — bool bHasValidOutput = false;
150   Если (!EvaluationProgram.IsEmpty())
152     Вызывает EvaluationProgram.Execute(EvaluationVM)
154     Объявляет — TUniquePtr<FKeyframeState> EvaluatedKeyframe;
155     Если (EvaluationVM.PopValue(KEYFRAME_STACK_NAME, EvaluatedKeyframe))
157       Вызывает ResultPose.LODPose.CopyFrom(EvaluatedKeyframe->Pose)
158       Вызывает ResultPose.Curves.CopyFrom(EvaluatedKeyframe->Curves)
159       Вызывает ResultPose.Attributes.CopyFrom(EvaluatedKeyframe->Attributes)
160       Записывает в bHasValidOutput значение true
164   Если (!bHasValidOutput)
167     Объявляет — FKeyframeState ReferenceKeyframe = EvaluationVM.MakeReferenceKeyframe(Output.ExpectsAdditivePose());
168     Вызывает ResultPose.LODPose.CopyFrom(ReferenceKeyframe.Pose)
169     Вызывает ResultPose.Curves.CopyFrom(ReferenceKeyframe.Curves)
170     Вызывает ResultPose.Attributes.CopyFrom(ReferenceKeyframe.Attributes)
174   Вызывает FGenerationTools::RemapPose(ResultPose.LODPose, Output)
175   Вызывает Output.Curve.CopyFrom(ResultPose.Curves)
176   Вызывает FGenerationTools::RemapAttributes(ResultPose.LODPose, ResultPose.Attributes, Output)
178 Иначе
180   Если (SourceLink.GetLinkNode())
182     Вызывает SourceLink.Evaluate(Output)
186 Вызывает FAnimNode_CustomProperty::Evaluate_AnyThread(Output)
```

<a id="sym-343389"></a>

## FAnimNode_AnimNextGraph::PostSerialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraph/AnimNode_AnimNextGraph.cpp, строка 189 · function

```
void FAnimNode_AnimNextGraph::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 189–203

```
191 Вызывает DECLARE_SCOPE_HIERARCHICAL_COUNTER_FUNC()
196 Если (Ar.IsObjectReferenceCollector())
198   Если (AnimationGraph)
```

<a id="sym-343390"></a>

## FAnimNode_AnimNextGraph::AddStructReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraph/AnimNode_AnimNextGraph.cpp, строка 205 · function

```
void FAnimNode_AnimNextGraph::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 205–212

```
207 Если (GraphInstance.IsValid())
209   Объявляет — FAnimNextGraphInstance* ImplPtr = GraphInstance.Get();
210   Вызывает Collector.AddPropertyReferencesWithStructARO(FAnimNextGraphInstance::StaticStruct(), ImplPtr)
```

<a id="sym-343391"></a>

## FAnimNode_AnimNextGraph::InitializeProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraph/AnimNode_AnimNextGraph.cpp, строка 214 · function

```
void FAnimNode_AnimNextGraph::InitializeProperties(const UObject * InSourceInstance,UClass * InTargetClass)
```

AST · строки 214–231

```
217 Вызывает SourceProperties.Reset(SourcePropertyNames.Num())
218 Вызывает DestProperties.Reset(SourcePropertyNames.Num())
220 Вызывает check(SourcePropertyNames.Num() == DestPropertyNames.Num())
222 Цикл — for (int32 Idx = 0; Idx < SourcePropertyNames.Num(); ++Idx)
224   Объявляет — FName& SourceName = SourcePropertyNames[Idx];
225   Объявляет — UClass* SourceClass = InSourceInstance->GetClass();
227   Объявляет — FProperty* SourceProperty = FindFProperty<FProperty>(SourceClass, SourceName);
228   Вызывает SourceProperties.Add(SourceProperty)
229   Вызывает DestProperties.Add(nullptr)
```

<a id="sym-343392"></a>

## FAnimNode_AnimNextGraph::PropagateInputProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraph/AnimNode_AnimNextGraph.cpp, строка 233 · function

```
void FAnimNode_AnimNextGraph::PropagateInputProperties(const UObject * InSourceInstance)
```

AST · строки 233–242

```
235 Если (InSourceInstance)
238   Цикл — for (int32 PropIdx = 0; PropIdx < SourceProperties.Num(); ++PropIdx)
```

<a id="sym-343393"></a>

## FAnimNode_AnimNextGraph::HandleObjectsReinstanced_Impl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraph/AnimNode_AnimNextGraph.cpp, строка 247 · function

```
void FAnimNode_AnimNextGraph::HandleObjectsReinstanced_Impl(UObject * InSourceObject,UObject * InTargetObject,const TMap<UObject *,UObject * > & OldToNewInstanceMap)
```

Передаёт управление FAnimNode_CustomProperty::HandleObjectsReinstanced_Impl с аргументами InSourceObject, InTargetObject, OldToNewInstanceMap. Сам вызов записан как отдельная инструкция.

AST · строки 247–250

```
249 Вызывает FAnimNode_CustomProperty::HandleObjectsReinstanced_Impl(InSourceObject, InTargetObject, OldToNewInstanceMap)
```

<a id="sym-343394"></a>

## UE::UAF::FAnimGraphReference::FAnimGraphReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraphReference.cpp, строка 14 · function

```
UE::UAF::FAnimGraphReference::FAnimGraphReference(TNonNullPtr<const UUAFAnimGraph> InAnimGraph,const FUAFWeakSystemReference & InSystemReference,FAnimNextFactoryParams && InFactoryParams)
```

AST · строки 14–18

```
16 Вызывает check(InSystemReference.IsValid())
17 Записывает в Ptr значение InAnimGraph->PreAllocateInstance({ .SystemReference = InSystemReference }, MoveTemp(InFactoryParams))
```

<a id="sym-343395"></a>

## UE::UAF::FAnimGraphReference::ToWeakRef

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraphReference.cpp, строка 20 · function

```
FWeakAnimGraphReference UE::UAF::FAnimGraphReference::ToWeakRef() const
```

Возвращает результат FWeakAnimGraphReference с аргументами *this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает FWeakAnimGraphReference(*this)
```

<a id="sym-343396"></a>

## UE::UAF::FAnimGraphReference::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraphReference.cpp, строка 25 · function

```
void UE::UAF::FAnimGraphReference::Reset()
```

Передаёт управление Ptr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Ptr.Reset()
```

<a id="sym-343397"></a>

## UE::UAF::FAnimGraphReference::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraphReference.cpp, строка 30 · function

```
bool UE::UAF::FAnimGraphReference::IsValid() const
```

Возвращает результат Ptr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Ptr.IsValid()
```

<a id="sym-343398"></a>

## UE::UAF::FAnimGraphReference::GetAnimGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraphReference.cpp, строка 35 · function

```
const UUAFAnimGraph * UE::UAF::FAnimGraphReference::GetAnimGraph() const
```

AST · строки 35–38

```
37 Возвращает Ptr.IsValid() ? Ptr->GetAnimationGraph() : nullptr
```

<a id="sym-343399"></a>

## UE::UAF::FAnimGraphReference::GetOrAllocate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraphReference.cpp, строка 40 · function

```
TSharedPtr<FAnimNextGraphInstance> UE::UAF::FAnimGraphReference::GetOrAllocate(FExecutionContext & InContext,const FTraitBinding & InBinding) const
```

AST · строки 40–49

```
42 Если (Ptr.IsValid())
44   Вызывает Ptr->AllocateVariablesInternal(nullptr, InBinding.GetTraitPtr().GetNodeInstance()->GetOwner().AsShared())
45   Вызывает Ptr->AllocateGraphInternal()
46   Возвращает Ptr
48 Возвращает TSharedPtr<FAnimNextGraphInstance>()
```

<a id="sym-343400"></a>

## UE::UAF::FAnimGraphReference::QueueTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraphReference.cpp, строка 51 · function

```
void UE::UAF::FAnimGraphReference::QueueTask(FUniqueAnimGraphTask && InTaskFunction) const
```

AST · строки 51–63

```
53 Если (Ptr.IsValid() && Ptr->GetModuleInstance())
55   Вызывает Ptr->GetModuleInstance()->QueueTask([TaskFunction = MoveTemp(InTaskFunction), WeakAnimGraph = TWeakPtr<FAnimNextGraphInstance>(Ptr)](const UE::UAF::FModuleTaskContext& InContext) mutable { if (TSharedPtr<FAnimNextGraphInstance> PinnedAnimGraph = WeakAnimGraph.Pin()) { PinnedAnimGraph->RunOrQueueTask(MoveTemp(TaskFunction)); } })
```

<a id="sym-343401"></a>

## UE::UAF::FAnimGraphReference::QueueTask::__anone98ff1440102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraphReference.cpp, строка 56 · function

```
UE::UAF::FAnimGraphReference::QueueTask::__anone98ff1440102(const UE::UAF::FModuleTaskContext& InContext)
```

Лямбда AST · строки 56–61

```
55 Захват лямбды — [TaskFunction = MoveTemp(InTaskFunction), WeakAnimGraph = TWeakPtr<FAnimNextGraphInstance>(Ptr)]
57 Если (TSharedPtr<FAnimNextGraphInstance> PinnedAnimGraph = WeakAnimGraph.Pin())
59   Вызывает PinnedAnimGraph->RunOrQueueTask(MoveTemp(TaskFunction))
```

<a id="sym-343402"></a>

## UE::UAF::FAnimGraphReference::SetDebugName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraphReference.cpp, строка 65 · function

```
void UE::UAF::FAnimGraphReference::SetDebugName(FName InName) const
```

AST · строки 65–71

```
67 Если (Ptr.IsValid())
69   Вызывает Ptr->SetDebugName(InName)
```

<a id="sym-343403"></a>

## UE::UAF::FAnimGraphReference::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraphReference.cpp, строка 73 · function

```
void UE::UAF::FAnimGraphReference::AddReferencedObjects(FReferenceCollector & InCollector) const
```

AST · строки 73–79

```
75 Если (Ptr.IsValid())
77   Вызывает InCollector.AddPropertyReferencesWithStructARO(FAnimNextGraphInstance::StaticStruct(), Ptr.Get())
```

<a id="sym-343404"></a>

## UE::UAF::FAnimGraphTaskContext::GetAnimGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraphTaskContext.cpp, строка 9 · function

```
FAnimNextGraphInstance & UE::UAF::FAnimGraphTaskContext::GetAnimGraphInstance() const
```

Границы Ctags · строки 9–12

```
11 Возвращает static_cast<FAnimNextGraphInstance&>(Instance)
```

<a id="sym-343405"></a>

## UE::UAF::FAnimGraphTaskContext::FAnimGraphTaskContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimGraphTaskContext.cpp, строка 14 · function

```
UE::UAF::FAnimGraphTaskContext::FAnimGraphTaskContext(FAnimNextGraphInstance & InGraphInstance)
```

AST · строки 14–17

```
15 Инициализирует — : FInstanceTaskContext(InGraphInstance)
16 Пустое тело функции.
```

<a id="sym-343406"></a>

## FAnimNextAnimGraph::IsEqualForInjectionSiteChange

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextAnimGraph.cpp, строка 8 · function

```
bool FAnimNextAnimGraph::IsEqualForInjectionSiteChange(const FAnimNextAnimGraph & InOther) const
```

AST · строки 8–12

```
10 Возвращает Asset == InOther.Asset && HostGraph == InOther.HostGraph
```

<a id="sym-343407"></a>

## REGISTER_ASSETDEPENDENCY_GATHERER

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextAnimationGraph.cpp, строка 28 · prototype

```
REGISTER_ASSETDEPENDENCY_GATHERER(FExternalAssetDependencyGatherer,UUAFAnimGraph)
```

[Одноимённые определения макроса](macros.md#macro-1716)

<a id="sym-343408"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextAnimationGraph.cpp, строка 31 · prototype

```
DEFINE_STAT(STAT_AnimNext_Graph_AllocateInstance)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-343409"></a>

## UUAFAnimGraph::UUAFAnimGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextAnimationGraph.cpp, строка 35 · function

```
UUAFAnimGraph::UUAFAnimGraph(const FObjectInitializer & ObjectInitializer)
```

AST · строки 35–46

```
36 Инициализирует — : Super(ObjectInitializer)
38 Вызывает ExtendedExecuteContext.SetContextPublicDataStruct(FAnimNextExecuteContext::StaticStruct())
40 Ветка препроцессора — #if WITH_EDITOR
41   Если (!IsTemplate() && !HasAnyFlags(RF_Transient))
43     Вызывает FEditorDelegates::OnPreForceDeleteObjects.AddUObject(this, &UUAFAnimGraph::OnPreForceDeleteObjects)
```

<a id="sym-343410"></a>

## UUAFAnimGraph::PreAllocateInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextAnimationGraph.cpp, строка 48 · function

```
TSharedPtr<FAnimNextGraphInstance> UUAFAnimGraph::PreAllocateInstance(const UE::UAF::FGraphAllocationParams & InParams,FAnimNextFactoryParams && InFactoryParams) const
```

AST с фрагментами · строки 48–80

```
50 Вызывает LLM_SCOPE_BYNAME(TEXT("UAF/AnimGraph"))
51 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_Graph_AllocateInstance)
53 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FName EntryPoint = (InParams.EntryPoint == NAME_None) ? DefaultEntryPoint : InParams.EntryPoint;
55 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const FAnimNextTraitHandle ResolvedRootTraitHandle = ResolvedRootTraitHandles.FindRef(EntryPoint);
57 Если (!ResolvedRootTraitHandle.IsValid())
59   Вызывает UE_LOGF(LogAnimation, Error, "UUAFAnimGraph::AllocateInstance: Could not allocate graph instance - Root trait handle has not been resolved successfully.")
60   Возвращает nullptr
63 Ветка препроцессора — #if WITH_EDITOR
64   Если (CompilationState == EAnimNextRigVMAssetState::CompiledWithErrors)
66     Возвращает nullptr
70 Объявляет — TSharedPtr<FAnimNextGraphInstance> InstanceImpl = MakeShared<FAnimNextGraphInstance>();
71 Записывает в InstanceImpl->Asset значение this
72 Записывает в InstanceImpl->ModuleInstance значение InParams.SystemReference.WeakPtr
73 Записывает в InstanceImpl->EntryPoint значение EntryPoint
74 Если (InFactoryParams.IsValid())
76   Вызывает InstanceImpl->Components.Add(TInstancedStruct<FUAFAnimGraphInitializerComponent>::Make(MoveTemp(InFactoryParams)))
78 Записывает в InstanceImpl->AllocationState значение FAnimNextGraphInstance::EAllocationState::PreAllocated
79 Возвращает InstanceImpl
```

<a id="sym-343411"></a>

## UUAFAnimGraph::AllocateInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextAnimationGraph.cpp, строка 82 · function

```
TSharedPtr<FAnimNextGraphInstance> UUAFAnimGraph::AllocateInstance(const UE::UAF::FGraphAllocationParams & InParams,FAnimNextFactoryParams && InFactoryParams) const
```

AST с фрагментами · строки 82–113

```
84 Вызывает LLM_SCOPE_BYNAME(TEXT("UAF/AnimGraph"))
85 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_Graph_AllocateInstance)
87 Объявляет — TSharedPtr<FAnimNextGraphInstance> InstanceImpl = PreAllocateInstance(InParams, MoveTemp(InFactoryParams));
88 Если (!InstanceImpl.IsValid())
90   Возвращает InstanceImpl
93 Вызывает InstanceImpl->AllocateVariablesInternal(InParams.Overrides, InParams.ParentGraphInstance)
94 Вызывает InstanceImpl->AllocateGraphInternal()
96 Если (!InstanceImpl->IsValid())
99   Вызывает InstanceImpl.Reset()
100   Вызывает UE_LOGF(LogAnimation, Error, "UUAFAnimGraph::AllocateInstance: Failed to allocate graph instance.")
103 Ветка препроцессора — #if WITH_EDITORONLY_DATA
104   Если (InstanceImpl.IsValid() && InstanceImpl->IsValid())
106     Объявляет — FScopeLock Lock(&GraphInstancesLock);
107     Вызывает check(!GraphInstances.Contains(InstanceImpl.Get()))
108     Вызывает GraphInstances.Add(InstanceImpl.Get())
112 Возвращает InstanceImpl
```

<a id="sym-343412"></a>

## UUAFAnimGraph::BeginDestroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextAnimationGraph.cpp, строка 116 · function

```
void UUAFAnimGraph::BeginDestroy()
```

AST · строки 116–124

```
118 Вызывает Super::BeginDestroy()
120 Если (!IsTemplate() && !HasAnyFlags(RF_Transient))
122   Вызывает FEditorDelegates::OnPreForceDeleteObjects.RemoveAll(this)
```

<a id="sym-343413"></a>

## UUAFAnimGraph::Serialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextAnimationGraph.cpp, строка 127 · function

```
void UUAFAnimGraph::Serialize(FArchive & Ar)
```

AST · строки 127–185

```
129 Вызывает Super::Serialize(Ar)
131 Если (Ar.IsLoading())
133   Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimNextCombineParameterBlocksAndGraphs)
136     Если (const FLinkerLoad* Linker = GetLinker())
138       Объявляет — const int32 LinkerIndex = GetLinkerIndex();
139       Объявляет — const FObjectExport& Export = Linker->ExportMap[LinkerIndex];
140       Вызывает Ar.Seek(Export.SerialOffset + Export.SerialSize)
143   Иначе
145     Объявляет — int32 SharedDataArchiveBufferSize = 0;
146     Операция — Ar << SharedDataArchiveBufferSize
148     Ветка препроцессора — #if !WITH_EDITORONLY_DATA
151       Объявляет — TArray<uint8> SharedDataArchiveBuffer;
154     Вызывает SharedDataArchiveBuffer.SetNumUninitialized(SharedDataArchiveBufferSize)
155     Вызывает Ar.Serialize(SharedDataArchiveBuffer.GetData(), SharedDataArchiveBufferSize)
157     Если (Ar.IsLoadingFromCookedPackage())
161       Вызывает LoadFromArchiveBuffer(SharedDataArchiveBuffer)
165 Иначе
165   Если (Ar.IsSaving())
167     Ветка препроцессора — #if WITH_EDITORONLY_DATA
171       Объявляет — int32 SharedDataArchiveBufferSize = SharedDataArchiveBuffer.Num();
172       Операция — Ar << SharedDataArchiveBufferSize
173       Вызывает Ar.Serialize(SharedDataArchiveBuffer.GetData(), SharedDataArchiveBufferSize)
176   Иначе
179     Операция — Ar << SharedDataBuffer
181     Ветка препроцессора — #if WITH_EDITORONLY_DATA
182       Операция — Ar << SharedDataArchiveBuffer
```

<a id="sym-343414"></a>

## UUAFAnimGraph::GetPreloadDependencies

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextAnimationGraph.cpp, строка 188 · function

```
void UUAFAnimGraph::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 188–201

```
190 Вызывает Super::GetPreloadDependencies(OutDeps)
194 Перебор — for (TObjectPtr<UObject>& ReferencedObject : GraphReferencedObjects)
196   Если (URigVMBlueprintGeneratedClass* ReferencedObjectPtr = Cast<URigVMBlueprintGeneratedClass>(ReferencedObject.Get()))
198     Вызывает OutDeps.Add(ReferencedObjectPtr)
```

<a id="sym-343415"></a>

## UUAFAnimGraph::LoadFromArchiveBuffer

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextAnimationGraph.cpp, строка 204 · function

```
bool UUAFAnimGraph::LoadFromArchiveBuffer(const TArray<uint8> & InSharedDataArchiveBuffer)
```

AST · строки 204–232

```
206 Объявляет — using namespace UE::UAF;
209 Объявляет — FMemoryReader GraphSharedDataArchive(InSharedDataArchiveBuffer);
210 Объявляет — FTraitReader TraitReader(GraphReferencedObjects, GraphReferencedSoftObjects, GraphSharedDataArchive);
212 Объявляет — const FTraitReader::EErrorState ErrorState = TraitReader.ReadGraph(SharedDataBuffer);
213 Если (ErrorState == FTraitReader::EErrorState::None)
215   Цикл — for(int32 EntryPointIndex = 0; EntryPointIndex < EntryPoints.Num(); ++EntryPointIndex)
217     Объявляет — const FAnimNextGraphEntryPoint& EntryPoint = EntryPoints[EntryPointIndex];
218     Вызывает ResolvedRootTraitHandles.Add(EntryPoint.EntryPointName, TraitReader.ResolveEntryPointHandle(EntryPoint.RootTraitHandle))
219     Вызывает ResolvedEntryPoints.Add(EntryPoint.EntryPointName, EntryPointIndex)
223   Вызывает FRigUnit_AnimNextGraphEvaluator::RegisterExecuteMethod(ExecuteDefinition)
224   Возвращает true
226 Иначе
228   Вызывает SharedDataBuffer.Empty(0)
229   Вызывает ResolvedRootTraitHandles.Add(DefaultEntryPoint, FAnimNextTraitHandle())
230   Возвращает false
```

<a id="sym-343416"></a>

## UUAFAnimGraph::OnPreForceDeleteObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextAnimationGraph.cpp, строка 235 · function

```
void UUAFAnimGraph::OnPreForceDeleteObjects(const TArray<UObject * > & ObjectsToDelete)
```

AST · строки 235–250

```
237 Если (!ObjectsToDelete.Contains(this))
240   Завершает вызов без значения
243 Объявляет — FScopeLock Lock(&GraphInstancesLock);
245 Объявляет — TSet<FAnimNextGraphInstance*> GraphInstancesCopy = GraphInstances;
246 Перебор — for (FAnimNextGraphInstance* GraphInstance : GraphInstancesCopy)
248   Вызывает GraphInstance->Release()
```

<a id="sym-343417"></a>

## UUAFAnimGraph::FreezeGraphInstances

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextAnimationGraph.cpp, строка 254 · function

```
void UUAFAnimGraph::FreezeGraphInstances()
```

AST · строки 254–263

```
256 Объявляет — FScopeLock Lock(&GraphInstancesLock);
258 Объявляет — TSet<FAnimNextGraphInstance*> GraphInstancesCopy = GraphInstances;
259 Перебор — for (FAnimNextGraphInstance* GraphInstance : GraphInstancesCopy)
261   Вызывает GraphInstance->Freeze()
```

<a id="sym-343418"></a>

## UUAFAnimGraph::ThawGraphInstances

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextAnimationGraph.cpp, строка 265 · function

```
void UUAFAnimGraph::ThawGraphInstances()
```

AST · строки 265–274

```
267 Объявляет — FScopeLock Lock(&GraphInstancesLock);
269 Объявляет — TSet<FAnimNextGraphInstance*> GraphInstancesCopy = GraphInstances;
270 Перебор — for (FAnimNextGraphInstance* GraphInstance : GraphInstancesCopy)
272   Вызывает GraphInstance->Thaw()
```

<a id="sym-343419"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 27 · prototype

```
DEFINE_STAT(STAT_AnimNext_Graph_RigVM)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-343420"></a>

## FAnimNextGraphInstance::FAnimNextGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 29 · function

```
FAnimNextGraphInstance::FAnimNextGraphInstance()
```

AST · строки 29–33

```
30 Инициализирует — : FUAFAssetInstance(StaticStruct()) , GCHandler(*this)
32 Пустое тело функции.
```

<a id="sym-343421"></a>

## FAnimNextGraphInstance::~FAnimNextGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 35 · function

```
FAnimNextGraphInstance::~FAnimNextGraphInstance()
```

AST · строки 35–39

```
37 Вызывает TRACE_INSTANCE_LIFETIME_END(ModuleInstance.IsValid() ? ModuleInstance.Pin()->GetObject() : nullptr, GetUniqueId())
38 Вызывает Release()
```

<a id="sym-343422"></a>

## FAnimNextGraphInstance::Release

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 41 · function

```
void FAnimNextGraphInstance::Release()
```

AST · строки 41–62

```
43 Ветка препроцессора — #if WITH_EDITORONLY_DATA
44   Если (const UUAFAnimGraph* Graph = GetAnimationGraph())
46     Объявляет — FScopeLock Lock(&Graph->GraphInstancesLock);
47     Вызывает Graph->GraphInstances.Remove(this)
51 Если (!GraphInstancePtr.IsValid())
53   Завершает вызов без значения
56 Вызывает GraphInstancePtr.Reset()
57 Вызывает ModuleInstance.Reset()
58 Записывает в RootGraphInstance значение nullptr
59 Вызывает GCHandler.TraitsWithReferences.Reset()
60 Вызывает ReleaseComponents()
61 Записывает в Asset значение nullptr
```

<a id="sym-343423"></a>

## FAnimNextGraphInstance::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 64 · function

```
bool FAnimNextGraphInstance::IsValid() const
```

Возвращает результат GraphInstancePtr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает GraphInstancePtr.IsValid()
```

<a id="sym-343424"></a>

## FAnimNextGraphInstance::GetAnimationGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 69 · function

```
const UUAFAnimGraph * FAnimNextGraphInstance::GetAnimationGraph() const
```

AST · строки 69–72

```
71 Возвращает CastChecked<UUAFAnimGraph>(Asset, ECastCheckedType::NullAllowed)
```

<a id="sym-343425"></a>

## FAnimNextGraphInstance::GetEntryPoint

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 74 · function

```
FName FAnimNextGraphInstance::GetEntryPoint() const
```

AST · строки 74–77

```
76 Возвращает EntryPoint
```

<a id="sym-343426"></a>

## FAnimNextGraphInstance::GetGraphRootPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 79 · function

```
UE::UAF::FWeakTraitPtr FAnimNextGraphInstance::GetGraphRootPtr() const
```

AST · строки 79–82

```
81 Возвращает GraphInstancePtr
```

<a id="sym-343427"></a>

## FAnimNextGraphInstance::GetModuleInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 84 · function

```
FAnimNextModuleInstance * FAnimNextGraphInstance::GetModuleInstance() const
```

AST · строки 84–87

```
86 Возвращает ModuleInstance.Pin().Get()
```

<a id="sym-343428"></a>

## FAnimNextGraphInstance::GetModuleInstanceReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 89 · function

```
FUAFWeakSystemReference FAnimNextGraphInstance::GetModuleInstanceReference() const
```

AST · строки 89–96

```
91 Если (TSharedPtr<FAnimNextModuleInstance> PinnedModuleInstance = ModuleInstance.Pin())
93   Возвращает FUAFWeakSystemReference(PinnedModuleInstance->GetReference())
95 Возвращает FUAFWeakSystemReference()
```

<a id="sym-343429"></a>

## FAnimNextGraphInstance::GetParentGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 98 · function

```
FAnimNextGraphInstance * FAnimNextGraphInstance::GetParentGraphInstance() const
```

AST · строки 98–108

```
100 Если (IsRoot())
102   Возвращает nullptr
104 Иначе
106   Возвращает static_cast<FAnimNextGraphInstance*>(HostInstance.Pin().Get())
```

<a id="sym-343430"></a>

## FAnimNextGraphInstance::GetRootGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 110 · function

```
FAnimNextGraphInstance * FAnimNextGraphInstance::GetRootGraphInstance() const
```

AST · строки 110–113

```
112 Возвращает RootGraphInstance
```

<a id="sym-343431"></a>

## FAnimNextGraphInstance::UsesAnimationGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 115 · function

```
bool FAnimNextGraphInstance::UsesAnimationGraph(const UUAFAnimGraph * InAnimationGraph) const
```

AST · строки 115–118

```
117 Возвращает GetAnimationGraph() == InAnimationGraph
```

<a id="sym-343432"></a>

## FAnimNextGraphInstance::UsesEntryPoint

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 120 · function

```
bool FAnimNextGraphInstance::UsesEntryPoint(FName InEntryPoint) const
```

AST · строки 120–132

```
122 Если (const UUAFAnimGraph* AnimationGraph = GetAnimationGraph())
124   Если (InEntryPoint == NAME_None)
126     Возвращает EntryPoint == AnimationGraph->DefaultEntryPoint
129   Возвращает InEntryPoint == EntryPoint
131 Возвращает false
```

<a id="sym-343433"></a>

## FAnimNextGraphInstance::IsRoot

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 134 · function

```
bool FAnimNextGraphInstance::IsRoot() const
```

Результат определяет оператор == для левого операнда this и правого операнда RootGraphInstance.

AST · строки 134–137

```
136 Возвращает this == RootGraphInstance
```

<a id="sym-343434"></a>

## FAnimNextGraphInstance::HasUpdated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 139 · function

```
bool FAnimNextGraphInstance::HasUpdated() const
```

AST · строки 139–142

```
141 Возвращает bHasUpdatedOnce
```

<a id="sym-343435"></a>

## FAnimNextGraphInstance::MarkAsUpdated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 144 · function

```
void FAnimNextGraphInstance::MarkAsUpdated()
```

Выполняет присваивание bHasUpdatedOnce из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в bHasUpdatedOnce значение true
```

<a id="sym-343436"></a>

## FAnimNextGraphInstance::ExecuteLatentPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 149 · function

```
void FAnimNextGraphInstance::ExecuteLatentPins(const TConstArrayView<UE::UAF::FLatentPropertyHandle> & LatentHandles,void * DestinationBasePtr,float DeltaTime,bool bIsFrozen,bool bJustBecameRelevant)
```

AST · строки 149–164

```
151 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_Graph_RigVM)
153 Если (!IsValid())
155   Завершает вызов без значения
158 Объявляет — FUAFRigVMComponent* RigVMComponent = TryGetComponent<FUAFRigVMComponent>();
159 Если (ensure(RigVMComponent))
161   Объявляет — FAnimNextGraphLatentPropertiesContextData ContextData( *this, LatentHandles, DestinationBasePtr, DeltaTime, bIsFrozen, bJustBecameRelevant);
162   Вызывает RigVMComponent->StaticCallEvent(*RigVMComponent, ContextData)
```

<a id="sym-343437"></a>

## FAnimNextGraphInstance::CopyVariablesToLatentPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 166 · function

```
void FAnimNextGraphInstance::CopyVariablesToLatentPins(const TConstArrayView<UE::UAF::FLatentPropertyHandle> & LatentHandles,void * DestinationBasePtr,bool bIsFrozen,bool bJustBecameRelevant)
```

AST · строки 166–203

```
168 Перебор — for (UE::UAF::FLatentPropertyHandle Handle : LatentHandles)
170   Если (!Handle.IsIndexValid())
173     Переходит к следующей итерации — continue;
176   Если (!Handle.IsOffsetValid())
179     Переходит к следующей итерации — continue;
182   Если (bIsFrozen && Handle.CanFreeze())
185     Переходит к следующей итерации — continue;
188   Если (!bJustBecameRelevant && Handle.OnBecomeRelevant())
191     Переходит к следующей итерации — continue;
194   Объявляет — uint8* DestinationPtr = (uint8*)DestinationBasePtr + Handle.GetLatentPropertyOffset();
195   Вызывает AccessVariablePropertyByIndex(Handle.GetLatentPropertyIndex(), [DestinationPtr](const FProperty* InProperty, TArrayView<uint8> InData) { // Copy from our source into our destination // We assume the source and destination properties are identical check(InData.Num() == InProperty->GetElementSize()); InProperty->CopyCompleteValue(DestinationPtr, InData.GetData()); })
```

<a id="sym-343438"></a>

## FAnimNextGraphInstance::CopyVariablesToLatentPins::__anon2d4025290102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 196 · function

```
FAnimNextGraphInstance::CopyVariablesToLatentPins::__anon2d4025290102(const FProperty* InProperty, TArrayView<uint8> InData)
```

Лямбда AST · строки 196–201

```
195 Захват лямбды — [DestinationPtr]
199 Вызывает check(InData.Num() == InProperty->GetElementSize())
200 Вызывает InProperty->CopyCompleteValue(DestinationPtr, InData.GetData())
```

<a id="sym-343439"></a>

## FAnimNextGraphInstance::AllocateVariablesInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 205 · function

```
void FAnimNextGraphInstance::AllocateVariablesInternal(const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides,TWeakPtr<FAnimNextGraphInstance> InParentGraphInstance)
```

AST · строки 205–262

```
207 Объявляет — using namespace UE::UAF;
209 Вызывает check(AllocationState >= EAllocationState::PreAllocated)
211 Если (AllocationState >= EAllocationState::VariablesAllocated)
214   Завершает вызов без значения
217 Если (InParentGraphInstance.IsValid())
219   Записывает в HostInstance значение InParentGraphInstance
220   Записывает в RootGraphInstance значение InParentGraphInstance.Pin()->GetRootGraphInstance()
222 Иначе
224   Записывает в HostInstance значение ModuleInstance
225   Записывает в RootGraphInstance значение this
228 Объявляет — auto FindInitializerComponent = [](const TInstancedStruct<FUAFAssetInstanceComponent>& InComponent) { return InComponent.GetScriptStruct() == FUAFAnimGraphInitializerComponent::StaticStruct(); };
233 Объявляет — TInstancedStruct<FUAFAssetInstanceComponent> InitializerStruct;
234 Объявляет — int32 InitializerComponentIndex = Components.IndexOfByPredicate(FindInitializerComponent);
235 Если (InitializerComponentIndex != INDEX_NONE)
237   Записывает в InitializerStruct значение MoveTemp(Components[InitializerComponentIndex])
238   Вызывает Components.RemoveAt(InitializerComponentIndex, EAllowShrinking::No)
242 Вызывает CopyDefaultComponents()
245 Вызывает InitializeVariables(InOverrides)
248 Вызывает BindDefaultComponents()
251 Если (InitializerStruct.IsValid())
253   Объявляет — const FUAFAnimGraphInitializerComponent& InitializerComponent = InitializerStruct.Get<FUAFAnimGraphInitializerComponent>();
254   Вызывает InitializerComponent.FactoryParams.InitializeInstance(*this)
255   Перебор — for (const FUniqueAnimGraphTask& Task : InitializerComponent.TaskQueue)
257     Вызывает Task(FAnimGraphTaskContext(*this))
261 Записывает в AllocationState значение EAllocationState::VariablesAllocated
```

<a id="sym-343440"></a>

## FAnimNextGraphInstance::AllocateVariablesInternal::__anon2d4025290202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 229 · function

```
FAnimNextGraphInstance::AllocateVariablesInternal::__anon2d4025290202(const TInstancedStruct<FUAFAssetInstanceComponent>& InComponent)
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — []
230 Возвращает InComponent.GetScriptStruct() == FUAFAnimGraphInitializerComponent::StaticStruct()
```

<a id="sym-343441"></a>

## FAnimNextGraphInstance::AllocateGraphInternal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 264 · function

```
void FAnimNextGraphInstance::AllocateGraphInternal()
```

AST · строки 264–285

```
266 Вызывает check(AllocationState >= EAllocationState::VariablesAllocated)
268 Если (AllocationState == EAllocationState::Allocated)
271   Завершает вызов без значения
275 Объявляет — const FAnimNextTraitHandle ResolvedRootTraitHandle = GetAnimationGraph()->ResolvedRootTraitHandles.FindRef(EntryPoint);
276 Если (!ensure(ResolvedRootTraitHandle.IsValid()))
278   Завершает вызов без значения
281 Объявляет — UE::UAF::FExecutionContext Context(*this);
282 Записывает в GraphInstancePtr значение Context.AllocateNodeInstance(*this, ResolvedRootTraitHandle)
284 Записывает в AllocationState значение EAllocationState::Allocated
```

<a id="sym-343442"></a>

## FAnimNextGraphInstance::Freeze

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 288 · function

```
void FAnimNextGraphInstance::Freeze()
```

AST · строки 288–299

```
290 Если (!IsValid())
292   Завершает вызов без значения
295 Вызывает GraphInstancePtr.Reset()
296 Вызывает ReleaseComponents()
297 Вызывает GCHandler.TraitsWithReferences.Reset()
298 Записывает в bHasUpdatedOnce значение false
```

<a id="sym-343443"></a>

## FAnimNextGraphInstance::Thaw

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 301 · function

```
void FAnimNextGraphInstance::Thaw()
```

AST · строки 301–334

```
303 Если (const UUAFAnimGraph* AnimationGraph = GetAnimationGraph())
306   Вызывает CopyDefaultComponents()
308   Если (Variables.bHasBeenInitialized)
310     Вызывает MigrateVariables()
312   Иначе
314     Вызывает InitializeVariables()
318   Вызывает BindDefaultComponents()
321   Объявляет — UE::UAF::FExecutionContext Context(*this);
322   Если (const FAnimNextTraitHandle* FoundHandle = AnimationGraph->ResolvedRootTraitHandles.Find(EntryPoint))
324     Записывает в GraphInstancePtr значение Context.AllocateNodeInstance(*this, *FoundHandle)
328   Если (!IsValid())
331     Вызывает Release()
```

<a id="sym-343444"></a>

## FAnimNextGraphInstance::RegisterWithGC

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 338 · function

```
void FAnimNextGraphInstance::RegisterWithGC(const UE::UAF::FWeakTraitPtr & InTraitPtr)
```

Передаёт управление GCHandler.TraitsWithReferences.Add с аргументами InTraitPtr. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает GCHandler.TraitsWithReferences.Add(InTraitPtr)
```

<a id="sym-343445"></a>

## FAnimNextGraphInstance::UnregisterWithGC

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 343 · function

```
void FAnimNextGraphInstance::UnregisterWithGC(const UE::UAF::FWeakTraitPtr & InTraitPtr)
```

AST · строки 343–357

```
345 Объявляет — using namespace UE::UAF;
347 Объявляет — const int32 EntryIndex = GCHandler.TraitsWithReferences.IndexOfByPredicate( [&InTraitPtr](const FWeakTraitPtr& TraitPtr) { return TraitPtr == InTraitPtr; });
353 Если (ensure(EntryIndex != INDEX_NONE))
355   Вызывает GCHandler.TraitsWithReferences.RemoveAtSwap(EntryIndex)
```

<a id="sym-343446"></a>

## FAnimNextGraphInstance::UnregisterWithGC::__anon2d4025290302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 349 · function

```
FAnimNextGraphInstance::UnregisterWithGC::__anon2d4025290302(const FWeakTraitPtr& TraitPtr)
```

Лямбда AST · строки 349–351

```
348 Захват лямбды — [&InTraitPtr]
350 Возвращает TraitPtr == InTraitPtr
```

<a id="sym-343447"></a>

## FAnimNextGraphInstance::RunOrQueueTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 359 · function

```
void FAnimNextGraphInstance::RunOrQueueTask(UE::UAF::FUniqueAnimGraphTask && InTaskFunction)
```

AST · строки 359–372

```
361 Объявляет — using namespace UE::UAF;
363 Если (AllocationState == EAllocationState::PreAllocated)
365   Объявляет — FUAFAnimGraphInitializerComponent& InitializerComponent = GetOrAddComponent<FUAFAnimGraphInitializerComponent>();
366   Вызывает InitializerComponent.TaskQueue.Add(MoveTemp(InTaskFunction))
368 Иначе
370   Вызывает InTaskFunction(UE::UAF::FAnimGraphTaskContext(*this))
```

<a id="sym-343448"></a>

## FAnimNextGraphInstance::FGCHandler::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 374 · function

```
void FAnimNextGraphInstance::FGCHandler::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 374–397

```
376 Объявляет — using namespace UE::UAF;
378 Вызывает Collector.AddPropertyReferencesWithStructARO(FAnimNextGraphInstance::StaticStruct(), &Owner)
380 Объявляет — FExecutionContext Context;
381 Объявляет — FTraitStackBinding TraitStack;
382 Объявляет — TTraitBinding<IGarbageCollection> GCTrait;
385 Перебор — for (const FWeakTraitPtr& TraitPtr : TraitsWithReferences)
387   Вызывает Context.BindTo(TraitPtr)
389   Если (Context.GetStack(TraitPtr, TraitStack))
391     Если (ensure(TraitStack.GetInterface(GCTrait)))
393       Вызывает GCTrait.AddReferencedObjects(Context, Collector)
```

<a id="sym-343449"></a>

## FAnimNextGraphInstance::FGCHandler::GetReferencerName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextGraphInstance.cpp, строка 399 · function

```
FString FAnimNextGraphInstance::FGCHandler::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "UAF Graph Instance". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 399–402

```
401 Возвращает TEXT("UAF Graph Instance")
```

<a id="sym-343450"></a>

## FAnimNextModuleAnimGraphComponent::AllocateInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextModuleAnimGraphComponent.cpp, строка 11 · function

```
TWeakPtr<FAnimNextGraphInstance> FAnimNextModuleAnimGraphComponent::AllocateInstance(const UUAFAnimGraph * InAnimationGraph,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides)
```

AST · строки 11–28

```
13 Вызывает check(InAnimationGraph)
15 Объявляет — TSharedPtr<FAnimNextGraphInstance> NewInstance = InAnimationGraph->AllocateInstance( { .SystemReference = GetModuleInstance().GetReference(), .Overrides = InOverrides });
20 Если (!NewInstance.IsValid())
22   Возвращает TWeakPtr<FAnimNextGraphInstance>()
26 Вызывает GraphInstances.Add(NewInstance.ToSharedRef())
27 Возвращает NewInstance
```

<a id="sym-343451"></a>

## FAnimNextModuleAnimGraphComponent::ReleaseInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextModuleAnimGraphComponent.cpp, строка 30 · function

```
void FAnimNextModuleAnimGraphComponent::ReleaseInstance(TWeakPtr<FAnimNextGraphInstance> InWeakInstance)
```

AST · строки 30–39

```
32 Объявляет — TSharedPtr<FAnimNextGraphInstance> PinnedInstance = InWeakInstance.Pin();
33 Если (PinnedInstance.IsValid())
35   Вызывает check(GraphInstances.Contains(PinnedInstance))
36   Вызывает GraphInstances.Remove(PinnedInstance)
37   Вызывает check(PinnedInstance.GetSharedReferenceCount() == 1)
```

<a id="sym-343452"></a>

## FAnimNextModuleAnimGraphComponent::AddStructReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextModuleAnimGraphComponent.cpp, строка 41 · function

```
void FAnimNextModuleAnimGraphComponent::AddStructReferencedObjects(class FReferenceCollector & Collector)
```

AST · строки 41–47

```
43 Перебор — for (const TSharedPtr<FAnimNextGraphInstance>& GraphInstance : GraphInstances)
45   Вызывает Collector.AddPropertyReferencesWithStructARO(FAnimNextGraphInstance::StaticStruct(), GraphInstance.Get())
```

<a id="sym-343453"></a>

## UAnimNextSkeletalMeshComponentLibrary::GetReferencePose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextSkeletalMeshComponentLibrary.cpp, строка 8 · function

```
FAnimNextGraphReferencePose UAnimNextSkeletalMeshComponentLibrary::GetReferencePose(USkeletalMeshComponent * InComponent)
```

AST · строки 8–12

```
10 Объявляет — UE::UAF::FDataHandle RefPoseHandle = UE::UAF::FDataRegistry::Get()->GetOrGenerateReferencePose(InComponent);
11 Возвращает FAnimNextGraphReferencePose(RefPoseHandle)
```

<a id="sym-343454"></a>

## UAnimNextSkeletalMeshComponentLibrary::GetReferencePose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/AnimNextSkeletalMeshComponentLibrary.h, строка 21 · prototype

```
FAnimNextGraphReferencePose UAnimNextSkeletalMeshComponentLibrary::GetReferencePose(USkeletalMeshComponent * InComponent)
```

[Разбор связанной реализации](symbols-0344.md#sym-343453)

Комментарий исходника

```
Returns the reference pose for the specified component
```

<a id="sym-343455"></a>

## FRigDecorator_AnimNextCppDecorator::GetProgrammaticPins

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigDecorator_AnimNextCppTrait.cpp, строка 13 · function

```
void FRigDecorator_AnimNextCppDecorator::GetProgrammaticPins(URigVMController * InController,int32 InParentPinIndex,const URigVMPin * InTraitPin,const FString & InDefaultValue,FRigVMPinInfoArray & OutPinArray) const
```

AST · строки 13–107

```
15 Если (DecoratorSharedDataStruct == nullptr)
17   Завершает вызов без значения
20 Объявляет — FStructOnScope OriginalValueMemoryScope(DecoratorSharedDataStruct);
21 Объявляет — FStructOnScope DefaultValueMemoryScope(DecoratorSharedDataStruct);
23 Если (!InDefaultValue.IsEmpty())
25   Объявляет — FRigVMPinDefaultValueImportErrorContext ErrorPipe;
26   Вызывает DecoratorSharedDataStruct->ImportText(*InDefaultValue, DefaultValueMemoryScope.GetStructMemory(), nullptr, PPF_SerializedAsImportText, &ErrorPipe, DecoratorSharedDataStruct->GetName())
29 Объявляет — const TFunction<ERigVMPinDefaultValueType(const FName&)> DefaultValueTypeGetter = [&OriginalValueMemoryScope, &DefaultValueMemoryScope](const FName& InPropertyName) { if(const FProperty* Property = OriginalValueMemoryScope.GetStruct()->FindPropertyByName(InPropertyName)) { if(Property->Identical_InContainer(OriginalValueMemoryScope.GetStructMemory(), DefaultValueMemoryScope.GetStructMemory())) { return ERigVMPinDefaultValueType::Unset; } return ERigVMPinDefaultValueType::Override; } return ERigVMPinDefaultValueType::AutoDetect; };
44 Объявляет — const UE::UAF::FTrait* Trait = GetTrait();
45 Вызывает check(Trait != nullptr)
46 Объявляет — FAnimNextTraitSharedData* TraitSharedData = (FAnimNextTraitSharedData*)DefaultValueMemoryScope.GetStructMemory();
49 Объявляет — const int32 ProgrammaticPinIndexStart = OutPinArray.Num();
50 Вызывает Trait->GetProgrammaticPins(TraitSharedData, InController, InParentPinIndex, InTraitPin, InDefaultValue, OutPinArray)
52 Объявляет — const int32 ProgrammaticPinIndexEnd = OutPinArray.Num();
53 Цикл — for (int32 PinIndex = ProgrammaticPinIndexStart; PinIndex < ProgrammaticPinIndexEnd; ++PinIndex)
55   Объявляет — FRigVMPinInfo& PinInfo = OutPinArray[PinIndex];
56   Записывает в PinInfo.bIsLazy значение true
57   Записывает в PinInfo.Property значение nullptr
61 Вызывает OutPinArray.AddPins(DecoratorSharedDataStruct, InController, ERigVMPinDirection::Invalid, InParentPinIndex, DefaultValueTypeGetter, DefaultValueMemoryScope.GetStructMemory(), true)
63 Объявляет — const int32 NumPins = OutPinArray.Num();
64 Цикл — for (int32 PinIndex = ProgrammaticPinIndexEnd; PinIndex < NumPins; ++PinIndex) // iterate pins created after the programmatic ones
66   Объявляет — FRigVMPinInfo& PinInfo = OutPinArray[PinIndex];
68   Если (PinInfo.Property == nullptr)
71     Переходит к следующей итерации — continue;
74   Объявляет — const bool bIsInline = PinInfo.Property->HasMetaData("Inline");
75   Объявляет — const bool bIsTraitHandle = PinInfo.Property->GetCPPType() == TEXT("FAnimNextTraitHandle");
79   Объявляет — const bool bIsHidden = bIsTraitHandle ? false : PinInfo.Property->HasMetaData(FRigVMStruct::HiddenMetaName);
82   Записывает в PinInfo.Direction значение bIsHidden ? ERigVMPinDirection::Hidden : ERigVMPinDirection::Input
86   Если (InParentPinIndex == PinInfo.ParentIndex && !bIsHidden && !bIsInline && !bIsTraitHandle)
88     Если (Trait->IsPropertyLatent(*TraitSharedData, PinInfo.Property->GetFName()))
90       Записывает в PinInfo.bIsLazy значение true
92     Иначе
95       Вызывает InController->ReportErrorf(TEXT("Shared data property '%s' is latent but is missing from the latent property enumerator"), *PinInfo.Name.ToString())
96       Записывает в PinInfo.bIsLazy значение false
99   Иначе
101     Записывает в PinInfo.bIsLazy значение false
105   Записывает в PinInfo.Property значение nullptr
```

<a id="sym-343456"></a>

## FRigDecorator_AnimNextCppDecorator::GetProgrammaticPins::__anondde77d4d0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigDecorator_AnimNextCppTrait.cpp, строка 30 · function

```
FRigDecorator_AnimNextCppDecorator::GetProgrammaticPins::__anondde77d4d0102(const FName& InPropertyName)
```

Лямбда AST · строки 30–40

```
29 Захват лямбды — [&OriginalValueMemoryScope, &DefaultValueMemoryScope]
31 Если (const FProperty* Property = OriginalValueMemoryScope.GetStruct()->FindPropertyByName(InPropertyName))
33   Если (Property->Identical_InContainer(OriginalValueMemoryScope.GetStructMemory(), DefaultValueMemoryScope.GetStructMemory()))
35     Возвращает ERigVMPinDefaultValueType::Unset
37   Возвращает ERigVMPinDefaultValueType::Override
39 Возвращает ERigVMPinDefaultValueType::AutoDetect
```

<a id="sym-343457"></a>

## FRigDecorator_AnimNextCppDecorator::GetUpgradeInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigDecorator_AnimNextCppTrait.cpp, строка 109 · function

```
FRigVMStructUpgradeInfo FRigDecorator_AnimNextCppDecorator::GetUpgradeInfo() const
```

AST · строки 109–114

```
111 Объявляет — const UE::UAF::FTrait* Trait = GetTrait();
112 Вызывает check(Trait != nullptr)
113 Возвращает Trait->GetUpgradeInfo()
```

<a id="sym-343458"></a>

## FRigDecorator_AnimNextCppDecorator::GetTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigDecorator_AnimNextCppTrait.cpp, строка 116 · function

```
const UE::UAF::FTrait * FRigDecorator_AnimNextCppDecorator::GetTrait() const
```

AST · строки 116–119

```
118 Возвращает UE::UAF::FTraitRegistry::Get().Find(DecoratorSharedDataStruct)
```

<a id="sym-343459"></a>

## UE::UAF::Private::GetGraphEvaluatorFunctionArguments

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_AnimNextGraphEvaluator.cpp, строка 16 · function

```
TArray<FRigVMFunctionArgument> UE::UAF::Private::GetGraphEvaluatorFunctionArguments(const FAnimNextGraphEvaluatorExecuteDefinition & ExecuteDefinition)
```

AST · строки 16–27

```
18 Объявляет — TArray<FRigVMFunctionArgument> Arguments;
19 Вызывает Arguments.Reserve(ExecuteDefinition.Arguments.Num())
21 Перебор — for (const FAnimNextGraphEvaluatorExecuteArgument& Argument : ExecuteDefinition.Arguments)
23   Вызывает Arguments.Add(FRigVMFunctionArgument(Argument.Name, Argument.CPPType, ERigVMFunctionArgumentDirection::Input))
26 Возвращает Arguments
```

<a id="sym-343460"></a>

## FRigUnit_AnimNextGraphEvaluator::StaticExecute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_AnimNextGraphEvaluator.cpp, строка 30 · function

```
void FRigUnit_AnimNextGraphEvaluator::StaticExecute(FRigVMExtendedExecuteContext & RigVMExecuteContext,FRigVMMemoryHandleArray RigVMMemoryHandles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 30–78

```
32 Объявляет — const FAnimNextExecuteContext& VMExecuteContext = RigVMExecuteContext.GetPublicData<FAnimNextExecuteContext>();
33 Объявляет — const FAnimNextGraphLatentPropertiesContextData& LatentPropertiesContextData = VMExecuteContext.GetContextData<FAnimNextGraphLatentPropertiesContextData>();
35 Объявляет — const TConstArrayView<UE::UAF::FLatentPropertyHandle>& LatentHandles = LatentPropertiesContextData.GetLatentHandles();
36 Объявляет — uint8* DestinationBasePtr = (uint8*)LatentPropertiesContextData.GetDestinationBasePtr();
37 Объявляет — const bool bIsFrozen = LatentPropertiesContextData.IsFrozen();
38 Объявляет — const bool bJustBecameRelevant = LatentPropertiesContextData.JustBecameRelevant();
40 Перебор — for (UE::UAF::FLatentPropertyHandle Handle : LatentHandles)
42   Если (!Handle.IsIndexValid())
45     Переходит к следующей итерации — continue;
48   Если (!Handle.IsOffsetValid())
51     Переходит к следующей итерации — continue;
54   Если ((bIsFrozen && Handle.CanFreeze()) || (!bJustBecameRelevant && Handle.OnBecomeRelevant()))
57     Переходит к следующей итерации — continue;
60   Объявляет — FRigVMMemoryHandle& MemoryHandle = RigVMMemoryHandles[Handle.GetLatentPropertyIndex()];
64   Если (MemoryHandle.IsLazy())
66     Вызывает MemoryHandle.ComputeLazyValueIfNecessary(RigVMExecuteContext, RigVMExecuteContext.GetSliceHash())
69   Объявляет — const uint8* SourcePtr = MemoryHandle.GetInputData();
70   Объявляет — uint8* DestinationPtr = DestinationBasePtr + Handle.GetLatentPropertyOffset();
74   Вызывает URigVMMemoryStorage::CopyProperty( MemoryHandle.GetProperty(), DestinationPtr, MemoryHandle.GetProperty(), SourcePtr)
```

<a id="sym-343461"></a>

## FRigUnit_AnimNextGraphEvaluator::RegisterExecuteMethod

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_AnimNextGraphEvaluator.cpp, строка 80 · function

```
void FRigUnit_AnimNextGraphEvaluator::RegisterExecuteMethod(const FAnimNextGraphEvaluatorExecuteDefinition & ExecuteDefinition)
```

AST · строки 80–98

```
82 Объявляет — using namespace UE::UAF::Private;
85 Объявляет — UE::TWriteScopeLock WriteLock(GRegisteredGraphEvaluatorMethodsLock);
86 Если (GRegisteredGraphEvaluatorMethods.Contains(ExecuteDefinition.Hash))
88   Завершает вызов без значения
91 Вызывает GRegisteredGraphEvaluatorMethods.Add(ExecuteDefinition.Hash, ExecuteDefinition)
94 Объявляет — const FString FullExecuteMethodName = FString::Printf(TEXT("FRigUnit_AnimNextGraphEvaluator::%s"), *ExecuteDefinition.MethodName);
96 Объявляет — const TArray<FRigVMFunctionArgument> GraphEvaluatorArguments = GetGraphEvaluatorFunctionArguments(ExecuteDefinition);
97 Вызывает FRigVMRegistry::Get().Register(*FullExecuteMethodName, &FRigUnit_AnimNextGraphEvaluator::StaticExecute, FRigUnit_AnimNextGraphEvaluator::StaticStruct(), GraphEvaluatorArguments)
```

<a id="sym-343462"></a>

## FRigUnit_AnimNextGraphEvaluator::FindExecuteMethod

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_AnimNextGraphEvaluator.cpp, строка 100 · function

```
const FAnimNextGraphEvaluatorExecuteDefinition * FRigUnit_AnimNextGraphEvaluator::FindExecuteMethod(uint32 ExecuteMethodHash)
```

AST · строки 100–106

```
102 Объявляет — using namespace UE::UAF::Private;
104 Объявляет — UE::TWriteScopeLock ReadLock(GRegisteredGraphEvaluatorMethodsLock);
105 Возвращает GRegisteredGraphEvaluatorMethods.Find(ExecuteMethodHash)
```

<a id="sym-343463"></a>

## FRigUnit_AnimNextGraphRoot_DummyExecute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_AnimNextGraphRoot.cpp, строка 10 · function

```
FRigUnit_AnimNextGraphRoot_DummyExecute()
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 10–14

```
13 Вызывает ensure(false)
```

<a id="sym-343464"></a>

## FRigUnit_AnimNextRunAnimationGraph_v1_Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_AnimNextRunAnimationGraph_v1.cpp, строка 20 · function

```
FRigUnit_AnimNextRunAnimationGraph_v1_Execute()
```

AST с фрагментами · строки 20–142

```
22 Вызывает SCOPED_NAMED_EVENT(UAF_Run_Graph_V1, FColor::Orange)
24 Объявляет — using namespace UE::UAF;
26 Объявляет — const FAnimNextModuleContextData& ModuleContextData = ExecuteContext.GetContextData<FAnimNextModuleContextData>();
27 Объявляет — FAnimNextModuleInstance& ModuleInstance = ModuleContextData.GetModuleInstance();
29 Если (!ReferencePose.ReferencePose.IsValid())
31   Завершает вызов без значения
34 Объявляет — FAnimNextModuleAnimGraphComponent& AnimationGraphComponent = ModuleInstance.GetOrAddComponent<FAnimNextModuleAnimGraphComponent>();
36 Если (Graph == nullptr)
38   Вызывает AnimationGraphComponent.ReleaseInstance(WorkData.WeakInstance)
39   Завершает вызов без значения
43 Если (WorkData.WeakInstance.IsValid() && !WorkData.WeakInstance.Pin()->UsesAnimationGraph(Graph))
45   Вызывает AnimationGraphComponent.ReleaseInstance(WorkData.WeakInstance)
49 Если (!WorkData.WeakInstance.IsValid())
51   Записывает в WorkData.WeakInstance значение AnimationGraphComponent.AllocateInstance(Graph, Overrides.GetOverrides().Pin())
54 Если (!WorkData.WeakInstance.IsValid())
56   Завершает вызов без значения
60 Объявляет — TSharedRef<FAnimNextGraphInstance> InstanceRef = WorkData.WeakInstance.Pin().ToSharedRef();
62 Объявляет — const UE::UAF::FReferencePose& RefPose = ReferencePose.ReferencePose.GetRef<UE::UAF::FReferencePose>();
64 Объявляет — int32 DesiredLOD = LOD;
65 Если (DesiredLOD == -1)
67   Записывает в DesiredLOD значение RefPose.GetSourceLODLevel()
71 Если (Result.LODPose.ShouldPrepareForLOD(RefPose, DesiredLOD, false))
73   Вызывает Result.LODPose.PrepareForLOD(RefPose, DesiredLOD, true, false)
76 Вызывает ensure(Result.LODPose.LODLevel == DesiredLOD)
79 Объявляет — FUpdateGraphContext UpdateGraphContext(InstanceRef.Get(), ExecuteContext.GetDeltaTime());
80 Объявляет — FTraitEventList& InputEventList = UpdateGraphContext.GetInputEventList();
84 Объявляет — UE::TReadScopeLock ReadLock(ModuleInstance.EventListLock);
85 Записывает в InputEventList значение ModuleInstance.InputEventList
89 Объявляет — const int32 NumOriginalInputEvents = InputEventList.Num();
92 Объявляет — FMemStack& MemStack = FMemStack::Get();
93 Объявляет — FMemMark MemMark(MemStack);
97 Вызывает MemStack.Alloc(size_t(FPageAllocator::SmallPageSize) + 1, 16)
99 Вызывает UpdateGraph(UpdateGraphContext)
101 Объявляет — FEvaluateGraphContext EvaluateGraphContext(InstanceRef.Get(), RefPose, DesiredLOD);
103 Если (UseAbstractSkeletonRuntime())
105   Объявляет — FUAFSystemOutputComponent& OutputPoseComponent = ModuleInstance.GetOrAddComponent<FUAFSystemOutputComponent>();
107   Объявляет — USkeletalMesh* SkeletalMesh = OutputPoseComponent.GetSkeletalMesh();
108   Вызывает check(SkeletalMesh)
111   Объявляет — USkeleton* Skeleton = const_cast<USkeleton*>(RefPose.GetSkeletonAsset());
112   Вызывает check(Skeleton)
114   Объявляет — UUAFSkeletonUserData* UserData = UUAFSkeletonUserData::FromSkeleton(Skeleton);
115   Объявляет — UAbstractSkeletonSetBinding* Binding = UserData != nullptr ? UserData->GetSetBinding() : nullptr;
116   Объявляет — FName SetName;
118   Вызывает EvaluateGraphContext.SetSkeletonSet(Binding, SkeletalMesh, SetName)
121 Вызывает EvaluateGraph(EvaluateGraphContext, Result)
125 Объявляет — const int32 NumInputEvents = InputEventList.Num();
127 Объявляет — UE::TWriteScopeLock WriteLock(ModuleInstance.EventListLock);
130 Цикл — for (int32 EventIndex = NumOriginalInputEvents; EventIndex < NumInputEvents; ++EventIndex)
132   Объявляет — FAnimNextTraitEventPtr& Event = InputEventList[EventIndex];
133   Если (Event->IsValid())
135     Вызывает ModuleInstance.InputEventList.Push(MoveTemp(Event))
140 Вызывает ModuleInstance.OutputEventList.Append(UpdateGraphContext.GetOutputEventList())
```

<a id="sym-343465"></a>

## FRigUnit_AnimNextRunAnimationGraph_v2_Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_AnimNextRunAnimationGraph_v2.cpp, строка 25 · function

```
FRigUnit_AnimNextRunAnimationGraph_v2_Execute()
```

AST · строки 25–182

```
27 Вызывает SCOPED_NAMED_EVENT(UAF_Run_Graph_V2, FColor::Orange)
29 Объявляет — using namespace UE::UAF;
31 Объявляет — const FAnimNextModuleContextData& ModuleContextData = ExecuteContext.GetContextData<FAnimNextModuleContextData>();
32 Объявляет — FAnimNextModuleInstance& ModuleInstance = ModuleContextData.GetModuleInstance();
34 Объявляет — FDataHandle RefPoseDataHandle = ReferencePose.ReferencePose;
37 Если (!RefPoseDataHandle.IsValid())
39   Объявляет — FUAFSystemOutputComponent& OutputPoseComponent = ModuleInstance.GetOrAddComponent<FUAFSystemOutputComponent>();
40   Записывает в RefPoseDataHandle значение OutputPoseComponent.GetRefPose().ReferencePose
43 Если (!RefPoseDataHandle.IsValid())
45   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not run graph - Ref Pose is invalid. [Asset: %s] [HostGraph: %s]"), *GetNameSafe(Graph.Asset), *GetNameSafe(Graph.HostGraph))
47   Завершает вызов без значения
50 Объявляет — const UE::UAF::FReferencePose& RefPose = RefPoseDataHandle.GetRef<UE::UAF::FReferencePose>();
52 Объявляет — int32 DesiredLOD = LOD;
53 Если (DesiredLOD == -1)
55   Записывает в DesiredLOD значение RefPose.GetSourceLODLevel()
59 Если (Result.LODPose.ShouldPrepareForLOD(RefPose, DesiredLOD, false))
61   Вызывает Result.LODPose.PrepareForLOD(RefPose, DesiredLOD, true, false)
64 Вызывает ensure(Result.LODPose.LODLevel == DesiredLOD)
67 Объявляет — const UUAFAnimGraph* HostGraph = Graph.HostGraph ? Graph.HostGraph.Get() : FAnimGraphFactory::GetDefaultGraphHost();
68 Объявляет — FAnimNextModuleAnimGraphComponent& AnimationGraphComponent = ModuleInstance.GetOrAddComponent<FAnimNextModuleAnimGraphComponent>();
69 Если (HostGraph == nullptr)
71   Вызывает AnimationGraphComponent.ReleaseInstance(WorkData.WeakHost)
72   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not run graph - No valid host graph could be found. [Asset: %s] [HostGraph: %s]"), *GetNameSafe(Graph.Asset), *GetNameSafe(Graph.HostGraph))
74   Завершает вызов без значения
79 Если (WorkData.WeakHost.IsValid() && !WorkData.WeakHost.Pin()->UsesAnimationGraph(HostGraph))
81   Вызывает AnimationGraphComponent.ReleaseInstance(WorkData.WeakHost)
85 Если (!WorkData.WeakHost.IsValid())
88   Вызывает WorkData.InjectedGraphReference.Reset()
90   Объявляет — TSharedPtr<FAnimNextGraphInstance> NewGraphInstance = AnimationGraphComponent.AllocateInstance(HostGraph, Overrides.GetOverrides().Pin()).Pin();
91   Если (NewGraphInstance.IsValid())
93     Записывает в WorkData.WeakHost значение NewGraphInstance
95     Объявляет — FGraphInstanceInjectionComponent& HostInjectionComponent = NewGraphInstance->GetOrAddComponent<FGraphInstanceInjectionComponent>();
96     Записывает в WorkData.InjectedGraphReference значение HostInjectionComponent.GetInjectionInfo().GetDefaultInjectionSite()
100 Если (!WorkData.WeakHost.IsValid())
102   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not run graph - Host Graph could not be allocated. [Asset: %s] [HostGraph: %s]"), *GetNameSafe(Graph.Asset), *GetNameSafe(Graph.HostGraph))
104   Завершает вызов без значения
108 Объявляет — TSharedRef<FAnimNextGraphInstance> HostInstanceRef = WorkData.WeakHost.Pin().ToSharedRef();
109 Объявляет — FAnimNextGraphInstance& HostInstance = HostInstanceRef.Get();
112 Если (!WorkData.InjectedGraphReference.IsNone())
114   Вызывает HostInstance.SetVariable(WorkData.InjectedGraphReference, Graph)
118 Объявляет — FUpdateGraphContext UpdateGraphContext(HostInstance, ExecuteContext.GetDeltaTime());
120 Объявляет — FTraitEventList& InputEventList = UpdateGraphContext.GetInputEventList();
124 Объявляет — UE::TReadScopeLock ReadLock(ModuleInstance.EventListLock);
125 Записывает в InputEventList значение ModuleInstance.InputEventList
129 Объявляет — const int32 NumOriginalInputEvents = InputEventList.Num();
132 Объявляет — FMemStack& MemStack = FMemStack::Get();
133 Объявляет — FMemMark MemMark(MemStack);
137 Вызывает MemStack.Alloc(size_t(FPageAllocator::SmallPageSize) + 1, 16)
139 Вызывает UpdateGraph(UpdateGraphContext)
141 Объявляет — FEvaluateGraphContext EvaluateGraphContext(HostInstance, RefPose, DesiredLOD);
143 Если (UseAbstractSkeletonRuntime())
145   Объявляет — FUAFSystemOutputComponent& OutputPoseComponent = ModuleInstance.GetOrAddComponent<FUAFSystemOutputComponent>();
147   Объявляет — USkeletalMesh* SkeletalMesh = OutputPoseComponent.GetSkeletalMesh();
149   Объявляет — USkeleton* Skeleton = const_cast<USkeleton*>(RefPose.GetSkeletonAsset());
150   Вызывает check(Skeleton)
152   Объявляет — UUAFSkeletonUserData* UserData = UUAFSkeletonUserData::FromSkeleton(Skeleton);
153   Объявляет — UAbstractSkeletonSetBinding* Binding = UserData != nullptr ? UserData->GetSetBinding() : nullptr;
155   Вызывает EvaluateGraphContext.SetSkeletonSet(Binding, SkeletalMesh, AttributeSet)
158 Вызывает EvaluateGraph(EvaluateGraphContext, Result)
160 Вызывает TRACE_UAF_MODULE(ModuleInstance)
161 Вызывает TRACE_UAF_GRAPHINSTANCES(HostInstance)
165 Объявляет — const int32 NumInputEvents = InputEventList.Num();
167 Объявляет — UE::TWriteScopeLock WriteLock(ModuleInstance.EventListLock);
170 Цикл — for (int32 EventIndex = NumOriginalInputEvents; EventIndex < NumInputEvents; ++EventIndex)
172   Объявляет — FAnimNextTraitEventPtr& Event = InputEventList[EventIndex];
173   Если (Event->IsValid())
175     Вызывает ModuleInstance.InputEventList.Push(MoveTemp(Event))
180 Вызывает ModuleInstance.OutputEventList.Append(UpdateGraphContext.GetOutputEventList())
```

<a id="sym-343466"></a>

## FRigUnit_AnimNextRunAnimationGraph_v2::GetUpgradeInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_AnimNextRunAnimationGraph_v2.cpp, строка 184 · function

```
FRigVMStructUpgradeInfo FRigUnit_AnimNextRunAnimationGraph_v2::GetUpgradeInfo() const
```

AST · строки 184–193

```
186 Объявляет — FRigUnit_UAFRunAsset NewNode;
187 Записывает в NewNode.Graph значение Graph
188 Записывает в NewNode.Overrides значение Overrides
189 Записывает в NewNode.AttributeSet значение AttributeSet
191 Объявляет — FRigVMStructUpgradeInfo Info(*this, NewNode);
192 Возвращает Info
```

<a id="sym-343467"></a>

## FRigUnit_AnimNextSetNotifyContext_Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_AnimNextSetNotifyContext.cpp, строка 11 · function

```
FRigUnit_AnimNextSetNotifyContext_Execute()
```

AST · строки 11–17

```
13 Объявляет — FAnimNextModuleInstance& ModuleInstance = ExecuteContext.GetContextData<FAnimNextModuleContextData>().GetModuleInstance();
14 Объявляет — FUAFNotifyDispatcherComponent& NotifyDispatcher = ModuleInstance.GetOrAddComponent<FUAFNotifyDispatcherComponent>();
15 Записывает в NotifyDispatcher.SkeletalMeshComponent значение SkeletalMeshComponent
16 Записывает в NotifyDispatcher.NotifyQueue.PredictedLODLevel значение SkeletalMeshComponent ? SkeletalMeshComponent->GetPredictedLODLevel() : 0
```

<a id="sym-343468"></a>

## FRigUnit_AnimNextSetNotifyContext::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_AnimNextSetNotifyContext.h, строка 17 · prototype

```
FRigUnit_AnimNextSetNotifyContext::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-343469"></a>

## FRigUnit_AnimNextShimRoot_Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_AnimNextShimRoot.cpp, строка 9 · function

```
FRigUnit_AnimNextShimRoot_Execute()
```

AST · строки 9–13

```
10 Пустое тело функции.
```

<a id="sym-343470"></a>

## FRigUnit_AnimNextTraitStack_Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_AnimNextTraitStack.cpp, строка 7 · function

```
FRigUnit_AnimNextTraitStack_Execute()
```

Передаёт управление ensure с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 7–11

```
10 Вызывает ensure(false)
```

<a id="sym-343471"></a>

## FRigUnit_GetPostProcessAnimation_Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_GetPostProcessAnimation.cpp, строка 14 · function

```
FRigUnit_GetPostProcessAnimation_Execute()
```

AST · строки 14–48

```
16 Записывает в Graph значение {}
17 Записывает в bShouldEvaluate значение true
18 Записывает в LODThreshold значение -1
20 Объявляет — USkeletalMeshComponent* UsedSkeletalMeshComponent = SkeletalMeshComponent;
21 Если (!UsedSkeletalMeshComponent)
23   Объявляет — const FAnimNextModuleContextData& ModuleContextData = ExecuteContext.GetContextData<FAnimNextModuleContextData>();
24   Объявляет — FAnimNextModuleInstance& ModuleInstance = ModuleContextData.GetModuleInstance();
25   Объявляет — const FAnimNextSkeletalMeshComponentReferenceComponent& ComponentReference = ModuleInstance.GetOrAddComponent<FAnimNextSkeletalMeshComponentReferenceComponent>();
26   Записывает в UsedSkeletalMeshComponent значение ComponentReference.GetComponent()
29 Если (UsedSkeletalMeshComponent)
31   Объявляет — USkeletalMesh* SkeletalMesh = UsedSkeletalMeshComponent->GetSkeletalMeshAsset();
32   Если (SkeletalMesh)
34     Объявляет — UPostProcessAnimationUserAssetData* UserAssetData = Cast<UPostProcessAnimationUserAssetData>(SkeletalMesh->GetAssetUserDataOfClass(UPostProcessAnimationUserAssetData::StaticClass()));
35     Если (UserAssetData)
37       Записывает в Graph.Asset значение UserAssetData->AnimationAsset
40     Записывает в LODThreshold значение SkeletalMesh->GetPostProcessAnimGraphLODThreshold()
41     Записывает в bShouldEvaluate значение SkeletalMesh->ShouldEvaluatePostProcessAnimGraph(LODLevel)
44 Иначе
46   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not get post process animation - Skeletal mesh component is not valid."))
```

<a id="sym-343472"></a>

## FRigUnit_GetPostProcessAnimation::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_GetPostProcessAnimation.h, строка 17 · prototype

```
FRigUnit_GetPostProcessAnimation::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-343473"></a>

## FRigUnit_HasValidEvaluationModifier_Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_HasValidEvaluationModifier.cpp, строка 7 · function

```
FRigUnit_HasValidEvaluationModifier_Execute()
```

AST · строки 7–10

```
9 Записывает в bValue значение InjectionData.HasValidEvaluationModifier()
```

<a id="sym-343474"></a>

## FRigUnit_HasValidEvaluationModifier::RIGVM_METHOD

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_HasValidEvaluationModifier.h, строка 17 · prototype

```
FRigUnit_HasValidEvaluationModifier::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-343475"></a>

## FRigUnit_UAFRunAsset_Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/RigUnit_UAFRunAsset.cpp, строка 24 · function

```
FRigUnit_UAFRunAsset_Execute()
```

AST · строки 24–168

```
26 Вызывает SCOPED_NAMED_EVENT(UAF_Run_Asset, FColor::Orange)
28 Объявляет — using namespace UE::UAF;
30 Объявляет — const FAnimNextModuleContextData& ModuleContextData = ExecuteContext.GetContextData<FAnimNextModuleContextData>();
31 Объявляет — FAnimNextModuleInstance& ModuleInstance = ModuleContextData.GetModuleInstance();
33 Объявляет — FUAFSystemOutputComponent& OutputPoseComponent = ModuleInstance.GetOrAddComponent<FUAFSystemOutputComponent>();
34 Объявляет — FDataHandle RefPoseDataHandle = OutputPoseComponent.GetRefPose().ReferencePose;
35 Если (!RefPoseDataHandle.IsValid())
37   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not run graph - Ref Pose is invalid. [Asset: %s] [HostGraph: %s]"), *GetNameSafe(Graph.Asset), *GetNameSafe(Graph.HostGraph))
39   Завершает вызов без значения
42 Объявляет — const UE::UAF::FReferencePose& RefPose = RefPoseDataHandle.GetRef<UE::UAF::FReferencePose>();
44 Объявляет — const int32 DesiredLOD = RefPose.GetSourceLODLevel();
45 Объявляет — FAnimNextGraphLODPose GraphPose;
47 Вызывает GraphPose.LODPose.PrepareForLOD(RefPose, DesiredLOD, true, false)
49 Вызывает ensure(GraphPose.LODPose.LODLevel == DesiredLOD)
52 Объявляет — const UUAFAnimGraph* HostGraph = Graph.HostGraph ? Graph.HostGraph.Get() : FAnimGraphFactory::GetDefaultGraphHost();
53 Объявляет — FAnimNextModuleAnimGraphComponent& AnimationGraphComponent = ModuleInstance.GetOrAddComponent<FAnimNextModuleAnimGraphComponent>();
54 Если (HostGraph == nullptr)
56   Вызывает AnimationGraphComponent.ReleaseInstance(WorkData.WeakHost)
57   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not run graph - No valid host graph could be found. [Asset: %s] [HostGraph: %s]"), *GetNameSafe(Graph.Asset), *GetNameSafe(Graph.HostGraph))
59   Завершает вызов без значения
63 Если (WorkData.WeakHost.IsValid() && !WorkData.WeakHost.Pin()->UsesAnimationGraph(HostGraph))
65   Вызывает AnimationGraphComponent.ReleaseInstance(WorkData.WeakHost)
69 Если (!WorkData.WeakHost.IsValid())
72   Вызывает WorkData.InjectedGraphReference.Reset()
74   Объявляет — TSharedPtr<FAnimNextGraphInstance> NewGraphInstance = AnimationGraphComponent.AllocateInstance(HostGraph, Overrides.GetOverrides().Pin()).Pin();
75   Если (NewGraphInstance.IsValid())
77     Записывает в WorkData.WeakHost значение NewGraphInstance
79     Объявляет — FGraphInstanceInjectionComponent& HostInjectionComponent = NewGraphInstance->GetOrAddComponent<FGraphInstanceInjectionComponent>();
80     Записывает в WorkData.InjectedGraphReference значение HostInjectionComponent.GetInjectionInfo().GetDefaultInjectionSite()
84 Если (!WorkData.WeakHost.IsValid())
86   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not run graph - Host Graph could not be allocated. [Asset: %s] [HostGraph: %s]"), *GetNameSafe(Graph.Asset), *GetNameSafe(Graph.HostGraph))
88   Завершает вызов без значения
92 Объявляет — TSharedRef<FAnimNextGraphInstance> HostInstanceRef = WorkData.WeakHost.Pin().ToSharedRef();
93 Объявляет — FAnimNextGraphInstance& HostInstance = HostInstanceRef.Get();
96 Если (!WorkData.InjectedGraphReference.IsNone())
98   Вызывает HostInstance.SetVariable(WorkData.InjectedGraphReference, Graph)
102 Объявляет — FUpdateGraphContext UpdateGraphContext(HostInstance, ExecuteContext.GetDeltaTime());
104 Объявляет — FTraitEventList& InputEventList = UpdateGraphContext.GetInputEventList();
108 Объявляет — UE::TReadScopeLock ReadLock(ModuleInstance.EventListLock);
109 Записывает в InputEventList значение ModuleInstance.InputEventList
113 Объявляет — const int32 NumOriginalInputEvents = InputEventList.Num();
116 Объявляет — FMemStack& MemStack = FMemStack::Get();
117 Объявляет — FMemMark MemMark(MemStack);
121 Вызывает MemStack.Alloc(size_t(FPageAllocator::SmallPageSize) + 1, 16)
123 Вызывает UpdateGraph(UpdateGraphContext)
125 Объявляет — FEvaluateGraphContext EvaluateGraphContext(HostInstance, RefPose, DesiredLOD);
127 Если (UseAbstractSkeletonRuntime())
129   Объявляет — USkeletalMesh* SkeletalMesh = OutputPoseComponent.GetSkeletalMesh();
130   Вызывает check(SkeletalMesh)
132   Объявляет — USkeleton* Skeleton = const_cast<USkeleton*>(RefPose.GetSkeletonAsset());
133   Вызывает check(Skeleton)
135   Объявляет — UUAFSkeletonUserData* UserData = UUAFSkeletonUserData::FromSkeleton(Skeleton);
136   Объявляет — UAbstractSkeletonSetBinding* Binding = UserData != nullptr ? UserData->GetSetBinding() : nullptr;
138   Вызывает EvaluateGraphContext.SetSkeletonSet(Binding, SkeletalMesh, AttributeSet)
141 Вызывает EvaluateGraph(EvaluateGraphContext, GraphPose)
143 Вызывает TRACE_UAF_MODULE(ModuleInstance)
144 Вызывает TRACE_UAF_GRAPHINSTANCES(HostInstance)
148 Объявляет — const int32 NumInputEvents = InputEventList.Num();
150 Объявляет — UE::TWriteScopeLock WriteLock(ModuleInstance.EventListLock);
153 Цикл — for (int32 EventIndex = NumOriginalInputEvents; EventIndex < NumInputEvents; ++EventIndex)
155   Объявляет — FAnimNextTraitEventPtr& Event = InputEventList[EventIndex];
156   Если (Event->IsValid())
158     Вызывает ModuleInstance.InputEventList.Push(MoveTemp(Event))
163 Вызывает ModuleInstance.OutputEventList.Append(UpdateGraphContext.GetOutputEventList())
167 Вызывает Result.SetAs<FVirtualValueBundle_ValueBundle>(MoveTemp(GraphPose))
```

<a id="sym-343476"></a>

## UE::UAF::Private::FSyncGroupMemberContext::Init

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 224 · function

```
void UE::UAF::Private::FSyncGroupMemberContext::Init(const FSyncGroupMember & InState)
```

AST · строки 224–231

```
226 Записывает в State значение &InState
227 Вызывает TraitStack.Reset()
228 Вызывает TimelineTrait.Reset()
229 Вызывает SyncMarkers.Reset()
230 Записывает в bUseMarkerSyncing значение false
```

<a id="sym-343477"></a>

## UE::UAF::Private::InitGroup

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 272 · function

```
void UE::UAF::Private::InitGroup(const FSyncGroupState & GroupState,TArray<FSyncGroupMemberContext,TMemStackAllocator<>> & ContextPool,FSyncGroupContext & GroupContext)
```

AST · строки 272–297

```
274 Объявляет — const int32 NumMembers = GroupState.Members.Num();
275 Вызывает check(NumMembers != 0)
277 Объявляет — TArrayView<FSyncGroupMemberContext> Contextes(ContextPool.GetData(), NumMembers);
278 Цикл — for (int32 MemberIndex = 0; MemberIndex < NumMembers; ++MemberIndex)
280   Вызывает Contextes[MemberIndex].Init(GroupState.Members[MemberIndex])
283 Записывает в GroupContext.State значение &GroupState
284 Записывает в GroupContext.Members значение Contextes
285 Записывает в GroupContext.PreviousLeaderTimelineState значение GroupState.PreviousLeaderTimelineState
286 Вызывает GroupContext.LeaderTimelineState.Reset()
287 Записывает в GroupContext.LeaderIndex значение INDEX_NONE
288 Записывает в GroupContext.bIsLeaderPlayingForward значение false
289 Записывает в GroupContext.LeaderStartRatio значение 0.0f
290 Записывает в GroupContext.LeaderEndRatio значение 0.0f
291 Вызывает GroupContext.MarkersPassed.Reset()
292 Записывает в GroupContext.bCanGroupUseMarkerSyncing значение false
293 Вызывает GroupContext.ValidMarkers.Reset()
294 Вызывает GroupContext.CandidateMarkers.Reset()
295 Вызывает GroupContext.GroupSeenMarkers.Reset()
296 Вызывает GroupContext.MemberSeenMarkers.Reset()
```

<a id="sym-343478"></a>

## UE::UAF::Private::FindLeaderIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 299 · function

```
void UE::UAF::Private::FindLeaderIndex(FExecutionContext & Context,FSyncGroupContext & GroupContext)
```

AST · строки 299–356

```
302 Объявляет — const int32 NumMembers = GroupContext.Members.Num();
303 Вызывает check(NumMembers != 0)
305 Объявляет — int32 LeaderIndex = INDEX_NONE;
306 Объявляет — float LeaderTotalWeight = -1.0f;
308 Цикл — for (int32 MemberIndex = 0; MemberIndex < NumMembers; ++MemberIndex)
310   Объявляет — const FSyncGroupMemberContext& MemberContext = GroupContext.Members[MemberIndex];
311   Объявляет — const FSyncGroupMember& GroupMember = *MemberContext.State;
313   Выбор ветви — switch (GroupMember.GroupParameters.GroupRole)
315     Ветка EAnimGroupSynchronizationRole::CanBeLeader
316     Ветка EAnimGroupSynchronizationRole::TransitionLeader
318       Если (GroupMember.TraitState.GetTotalWeight() > LeaderTotalWeight)
320         Записывает в LeaderIndex значение MemberIndex
321         Записывает в LeaderTotalWeight значение GroupMember.TraitState.GetTotalWeight()
323       Выходит из ближайшего цикла или switch — break;
324     Ветка EAnimGroupSynchronizationRole::AlwaysLeader
325     Ветка EAnimGroupSynchronizationRole::ExclusiveAlwaysLeader
327       Записывает в LeaderIndex значение MemberIndex
328       Записывает в LeaderTotalWeight значение 2.0f
329       Выходит из ближайшего цикла или switch — break;
330     Ветка default
331     Ветка EAnimGroupSynchronizationRole::AlwaysFollower
332     Ветка EAnimGroupSynchronizationRole::TransitionFollower
335       Выходит из ближайшего цикла или switch — break;
339 Если (LeaderIndex == INDEX_NONE)
342   Записывает в LeaderIndex значение 0
345 Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
346   Если (CDebugVarEnableSyncLog.GetValueOnAnyThread() && GroupContext.State->PreviousLeaderIndex != LeaderIndex)
348     Вызывает UE_VLOG_UELOG(Context.GetHostObject(), LogAnimMarkerSync, Verbose, TEXT("[%s] [%p] Is New Leader"), *GroupContext.State->GroupName.ToString(), GroupContext.Members[LeaderIndex].State->TraitPtr.GetNodeInstance())
355 Записывает в GroupContext.LeaderIndex значение LeaderIndex
```

<a id="sym-343479"></a>

## UE::UAF::Private::CheckSyncMarkersSorted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 360 · function

```
bool UE::UAF::Private::CheckSyncMarkersSorted(const FTimelineSyncMarkerArray & SyncMarkers)
```

AST · строки 360–381

```
362 Объявляет — bool bIsValid = true;
364 Ветка препроцессора — #if !(UE_BUILD_SHIPPING || UE_BUILD_TEST)
365   Объявляет — float PreviousMarkerPosition = 0.0f;
366   Перебор — for (const FTimelineSyncMarker& SyncMarker : SyncMarkers)
368     Объявляет — const float MarkerPosition = SyncMarker.GetPosition();
370     Если (!ensureMsgf(MarkerPosition >= 0.0 && MarkerPosition >= PreviousMarkerPosition, TEXT("Sync Markers should have a positive finite position and should be sorted in ascending order")))
372       Записывает в bIsValid значение false
373       Выходит из ближайшего цикла или switch — break;
376     Записывает в PreviousMarkerPosition значение MarkerPosition
380 Возвращает bIsValid
```

<a id="sym-343480"></a>

## UE::UAF::Private::BuildGroupState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 383 · function

```
void UE::UAF::Private::BuildGroupState(FExecutionContext & Context,FSyncGroupContext & GroupContext)
```

AST · строки 383–528

```
385 Объявляет — const int32 NumMembers = GroupContext.Members.Num();
386 Объявляет — const int32 LeaderIndex = GroupContext.LeaderIndex;
387 Объявляет — FSyncGroupMemberContext& GroupLeaderContext = GroupContext.Members[LeaderIndex];
389 Объявляет — bool bCanGroupUseMarkerSyncing = false;
393 Объявляет — const FSyncGroupMember& GroupLeader = *GroupLeaderContext.State;
395 Объявляет — FTraitStackBinding& LeaderTraitStack = GroupLeaderContext.TraitStack;
397 Вызывает Context.BindTo(GroupLeader.TraitPtr)
398 Вызывает ensure(Context.GetStack(GroupLeader.TraitPtr, LeaderTraitStack))
399 Вызывает ensure(LeaderTraitStack.GetInterface(GroupLeaderContext.TimelineTrait))
401 Если (NumMembers == 1)
403   Завершает вызов без значения
406 Объявляет — FTimelineSyncMarkerArray& SyncMarkers = GroupLeaderContext.SyncMarkers;
408 Вызывает SyncMarkers.Reset()
409 Вызывает GroupLeaderContext.TimelineTrait.GetSyncMarkers(Context, SyncMarkers)
411 Записывает в bCanGroupUseMarkerSyncing значение !SyncMarkers.IsEmpty() && CheckSyncMarkersSorted(SyncMarkers)
412 Записывает в GroupLeaderContext.bUseMarkerSyncing значение bCanGroupUseMarkerSyncing
417 Если (bCanGroupUseMarkerSyncing)
419   Объявляет — TSet<FName>& ValidMarkers = GroupContext.ValidMarkers;
420   Объявляет — TSet<FName>& CandidateMarkers = GroupContext.CandidateMarkers;
421   Объявляет — TBitArray<TMemStackAllocator<>>& GroupSeenMarkers = GroupContext.GroupSeenMarkers;
422   Объявляет — TBitArray<TMemStackAllocator<>>& MemberSeenMarkers = GroupContext.MemberSeenMarkers;
424   Вызывает CandidateMarkers.Reset()
425   Вызывает CandidateMarkers.Reserve(GroupLeaderContext.SyncMarkers.Num())
426   Перебор — for (const FTimelineSyncMarker& SyncMarker : GroupLeaderContext.SyncMarkers)
428     Вызывает CandidateMarkers.Add(SyncMarker.GetName())
433   Объявляет — const int32 NumGroupSyncMarkerBits = CandidateMarkers.GetMaxIndex();
434   Вызывает GroupSeenMarkers.Reset()
435   Вызывает GroupSeenMarkers.Add(false, NumGroupSyncMarkerBits)
438   Цикл — for (auto It = CandidateMarkers.CreateConstIterator(); It; ++It)
440     Объявляет — const FSetElementId SyncMarkerId = It.GetId();
441     Вызывает check(SyncMarkerId.IsValidId())
443     Записывает в GroupSeenMarkers[SyncMarkerId.AsInteger()] значение true
446   Цикл — for (int32 MemberIndex = 0; MemberIndex < NumMembers; ++MemberIndex)
448     Если (MemberIndex == LeaderIndex)
450       Переходит к следующей итерации — continue;
453     Объявляет — FSyncGroupMemberContext& GroupMemberContext = GroupContext.Members[MemberIndex];
454     Объявляет — const FSyncGroupMember& GroupMember = *GroupMemberContext.State;
456     Объявляет — FTraitStackBinding& MemberTraitStack = GroupMemberContext.TraitStack;
458     Вызывает Context.BindTo(GroupMember.TraitPtr)
459     Вызывает ensure(Context.GetStack(GroupMember.TraitPtr, MemberTraitStack))
460     Вызывает ensure(MemberTraitStack.GetInterface(GroupMemberContext.TimelineTrait))
462     Объявляет — FTimelineSyncMarkerArray& SyncMarkers = GroupMemberContext.SyncMarkers;
463     Вызывает SyncMarkers.Reset()
464     Вызывает GroupMemberContext.TimelineTrait.GetSyncMarkers(Context, SyncMarkers)
467     Объявляет — const bool bCanMemberUseMarkerSyncing = !SyncMarkers.IsEmpty() && CheckSyncMarkersSorted(SyncMarkers);
468     Записывает в GroupMemberContext.bUseMarkerSyncing значение bCanMemberUseMarkerSyncing
470     Если (bCanMemberUseMarkerSyncing)
472       Вызывает MemberSeenMarkers.Reset()
473       Вызывает MemberSeenMarkers.Add(false, NumGroupSyncMarkerBits)
476       Перебор — for (const FTimelineSyncMarker& SyncMarker : SyncMarkers)
478         Объявляет — const FSetElementId SyncMarkerId = CandidateMarkers.FindId(SyncMarker.GetName());
479         Если (SyncMarkerId.IsValidId())
481           Записывает в MemberSeenMarkers[SyncMarkerId.AsInteger()] значение true
485       Вызывает GroupSeenMarkers.CombineWithBitwiseAND(MemberSeenMarkers, EBitwiseOperatorFlags::MaintainSize)
493   Вызывает ValidMarkers.Reset()
494   Вызывает ValidMarkers.Reserve(GroupSeenMarkers.Num())
496   Объявляет — FSetElementId SyncMarkerId = FSetElementId::FromInteger(GroupSeenMarkers.FindFrom(true, 0));
497   Цикл с условием — while (CandidateMarkers.IsValidId(SyncMarkerId))
499     Вызывает ValidMarkers.Add(CandidateMarkers.Get(SyncMarkerId))
501     Записывает в SyncMarkerId значение FSetElementId::FromInteger(GroupSeenMarkers.FindFrom(true, SyncMarkerId.AsInteger() + 1))
505   Записывает в bCanGroupUseMarkerSyncing значение !ValidMarkers.IsEmpty()
507 Иначе
509   Цикл — for (int32 MemberIndex = 0; MemberIndex < NumMembers; ++MemberIndex)
511     Если (MemberIndex == LeaderIndex)
513       Переходит к следующей итерации — continue;
516     Объявляет — FSyncGroupMemberContext& GroupMemberContext = GroupContext.Members[MemberIndex];
517     Объявляет — const FSyncGroupMember& GroupMember = *GroupMemberContext.State;
519     Объявляет — FTraitStackBinding& MemberTraitStack = GroupMemberContext.TraitStack;
521     Вызывает Context.BindTo(GroupMember.TraitPtr)
522     Вызывает ensure(Context.GetStack(GroupMember.TraitPtr, MemberTraitStack))
523     Вызывает ensure(MemberTraitStack.GetInterface(GroupMemberContext.TimelineTrait))
527 Записывает в GroupContext.bCanGroupUseMarkerSyncing значение bCanGroupUseMarkerSyncing
```

<a id="sym-343481"></a>

## UE::UAF::Private::GetNextSyncMarkerAt

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 531 · function

```
int32 UE::UAF::Private::GetNextSyncMarkerAt(const FTimelineSyncMarkerArray & SyncMarkers,float Position)
```

AST · строки 531–535

```
534 Возвращает Algo::UpperBoundBy(SyncMarkers, Position, [](const FTimelineSyncMarker& Marker) { return Marker.GetPosition(); })
```

<a id="sym-343482"></a>

## UE::UAF::Private::GetNextSyncMarkerAt::__anon72cc9b810102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 534 · function

```
UE::UAF::Private::GetNextSyncMarkerAt::__anon72cc9b810102(const FTimelineSyncMarker& Marker)
```

Лямбда AST · строки 534–534

```
534 Захват лямбды — []
534 Возвращает Marker.GetPosition()
```

<a id="sym-343483"></a>

## UE::UAF::Private::GetNearestSyncMarkersAt

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 539 · function

```
void UE::UAF::Private::GetNearestSyncMarkersAt(const TSet<FName> & ValidMarkers,const FTimelineSyncMarkerArray & SyncMarkers,const FTimelineState & TimelineState,FMarkerPair & OutPrevMarker,FMarkerPair & OutNextMarker)
```

AST · строки 539–655

```
541 Объявляет — const float CurrentTime = TimelineState.GetPosition();
542 Объявляет — const float Duration = TimelineState.GetDuration();
545 Объявляет — int32 NextMarkerIndex = GetNextSyncMarkerAt(SyncMarkers, CurrentTime);
546 Объявляет — int32 PrevMarkerIndex = NextMarkerIndex >= 0 ? (NextMarkerIndex - 1) : INDEX_NONE;
548 Объявляет — float PrevTimeToMarker = 0.0f;
549 Объявляет — float NextTimeToMarker = 0.0f;
551 Объявляет — const bool bIsLooping = TimelineState.IsLooping();
556 Цикл с условием — while (PrevMarkerIndex >= 0)
558   Если (ValidMarkers.Contains(SyncMarkers[PrevMarkerIndex].GetName()))
561     Выходит из ближайшего цикла или switch — break;
564   Операция — PrevMarkerIndex--
568 Если (PrevMarkerIndex == INDEX_NONE)
570   Если (bIsLooping)
572     Записывает в PrevMarkerIndex значение SyncMarkers.Num() - 1
574     Цикл с условием — while (PrevMarkerIndex >= 0)
576       Если (ValidMarkers.Contains(SyncMarkers[PrevMarkerIndex].GetName()))
579         Выходит из ближайшего цикла или switch — break;
582       Операция — PrevMarkerIndex--
585     Вызывает check(PrevMarkerIndex != INDEX_NONE)
588     Объявляет — const float MarkerTime = SyncMarkers[PrevMarkerIndex].GetPosition() - Duration;
589     Записывает в PrevTimeToMarker значение MarkerTime - CurrentTime
591   Иначе
593     Записывает в PrevMarkerIndex значение MarkerIndexSpecialValues::AnimationBoundary
594     Записывает в PrevTimeToMarker значение CurrentTime
597 Иначе
599   Записывает в PrevTimeToMarker значение SyncMarkers[PrevMarkerIndex].GetPosition() - CurrentTime
606 Цикл с условием — while (NextMarkerIndex < SyncMarkers.Num())
608   Если (ValidMarkers.Contains(SyncMarkers[NextMarkerIndex].GetName()))
611     Выходит из ближайшего цикла или switch — break;
614   Операция — NextMarkerIndex++
618 Если (NextMarkerIndex == SyncMarkers.Num())
620   Если (bIsLooping)
622     Записывает в NextMarkerIndex значение 0
624     Цикл с условием — while (NextMarkerIndex < SyncMarkers.Num())
626       Если (ValidMarkers.Contains(SyncMarkers[NextMarkerIndex].GetName()))
629         Выходит из ближайшего цикла или switch — break;
632       Операция — NextMarkerIndex++
635     Вызывает check(NextMarkerIndex != SyncMarkers.Num())
638     Объявляет — const float MarkerTime = SyncMarkers[NextMarkerIndex].GetPosition() + Duration;
639     Записывает в NextTimeToMarker значение MarkerTime - CurrentTime
641   Иначе
643     Записывает в NextMarkerIndex значение MarkerIndexSpecialValues::AnimationBoundary
644     Записывает в NextTimeToMarker значение CurrentTime
647 Иначе
649   Записывает в NextTimeToMarker значение SyncMarkers[NextMarkerIndex].GetPosition() - CurrentTime
653 Записывает в OutPrevMarker.MarkerIndex значение PrevMarkerIndex
654 Записывает в OutNextMarker.MarkerIndex значение NextMarkerIndex
```

<a id="sym-343484"></a>

## UE::UAF::Private::GetMarkerName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 657 · function

```
FName UE::UAF::Private::GetMarkerName(int32 MarkerIndex,const TArrayView<const FTimelineSyncMarker> & SyncMarkers)
```

AST · строки 657–660

```
659 Возвращает SyncMarkers.IsValidIndex(MarkerIndex) ? SyncMarkers[MarkerIndex].GetName() : NAME_None
```

<a id="sym-343485"></a>

## UE::UAF::Private::GetMarkerName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 662 · function

```
FName UE::UAF::Private::GetMarkerName(int32 MarkerIndex,const FTimelineSyncMarkerArray & SyncMarkers)
```

AST · строки 662–665

```
664 Возвращает SyncMarkers.IsValidIndex(MarkerIndex) ? SyncMarkers[MarkerIndex].GetName() : NAME_None
```

<a id="sym-343486"></a>

## UE::UAF::Private::GetMarkerName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 667 · function

```
FName UE::UAF::Private::GetMarkerName(const FMarkerPair & Marker,const FTimelineSyncMarkerArray & SyncMarkers)
```

Возвращает результат GetMarkerName с аргументами Marker.MarkerIndex, SyncMarkers. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 667–670

```
669 Возвращает GetMarkerName(Marker.MarkerIndex, SyncMarkers)
```

<a id="sym-343487"></a>

## UE::UAF::Private::GetMarkerPosition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 672 · function

```
float UE::UAF::Private::GetMarkerPosition(int32 MarkerIndex,const FTimelineSyncMarkerArray & SyncMarkers,float FallbackValue)
```

AST · строки 672–675

```
674 Возвращает SyncMarkers.IsValidIndex(MarkerIndex) ? SyncMarkers[MarkerIndex].GetPosition() : FallbackValue
```

<a id="sym-343488"></a>

## UE::UAF::Private::GetMarkerPosition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 677 · function

```
float UE::UAF::Private::GetMarkerPosition(const FMarkerPair & Marker,const FTimelineSyncMarkerArray & SyncMarkers,float FallbackValue)
```

Возвращает результат GetMarkerPosition с аргументами Marker.MarkerIndex, SyncMarkers, FallbackValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 677–680

```
679 Возвращает GetMarkerPosition(Marker.MarkerIndex, SyncMarkers, FallbackValue)
```

<a id="sym-343489"></a>

## UE::UAF::Private::GetExactBoundarySyncMarkersAt

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 683 · function

```
void UE::UAF::Private::GetExactBoundarySyncMarkersAt(const FSyncGroupPhasePosition & LeaderPhasePosition,const FTimelineSyncMarkerArray & FollowerSyncMarkers,const FTimelineState & FollowerTimelineState,FMarkerPair & OutPrevMarker,FMarkerPair & OutNextMarker)
```

AST · строки 683–786

```
688 Объявляет — const float CurrentTime = FollowerTimelineState.GetPosition();
689 Объявляет — const float Duration = FollowerTimelineState.GetDuration();
690 Объявляет — const bool bIsLooping = FollowerTimelineState.IsLooping();
691 Объявляет — const int32 NumSyncMarkers = FollowerSyncMarkers.Num();
693 Объявляет — float BestTimeDelta = FLT_MAX;
696 Цикл — for (int32 PrevMarkerIdx = 0; PrevMarkerIdx < NumSyncMarkers; ++PrevMarkerIdx)
698   Объявляет — const FTimelineSyncMarker& PrevMarker = FollowerSyncMarkers[PrevMarkerIdx];
700   Если (PrevMarker.GetName() != LeaderPhasePosition.PrevMarkerName)
702     Переходит к следующей итерации — continue;
705   Объявляет — const float PrevMarkerTime = PrevMarker.GetPosition();
706   Объявляет — const int32 EndMarkerSearchStart = PrevMarkerIdx + 1;
707   Объявляет — const int32 EndCount = bIsLooping ? NumSyncMarkers + EndMarkerSearchStart : NumSyncMarkers;
709   Цикл — for (int32 NextMarkerCount = EndMarkerSearchStart; NextMarkerCount < EndCount; ++NextMarkerCount)
711     Объявляет — const int32 NextMarkerIdx = NextMarkerCount % NumSyncMarkers;
712     Объявляет — const FTimelineSyncMarker& NextMarker = FollowerSyncMarkers[NextMarkerIdx];
715     Если (NextMarker.GetName() != LeaderPhasePosition.NextMarkerName)
717       Переходит к следующей итерации — continue;
720     Объявляет — float NextMarkerTime = NextMarker.GetPosition();
723     Объявляет — bool bLooped = false;
724     Если (NextMarkerTime < PrevMarkerTime)
726       Обновляет NextMarkerTime операцией += с Duration
727       Записывает в bLooped значение true
731     Объявляет — float DesiredTime = FMath::LerpStable(PrevMarkerTime, NextMarkerTime, LeaderPhasePosition.PositionBetweenMarkers);
734     Объявляет — float TimeDelta = FMath::Abs(DesiredTime - CurrentTime);
735     Если (TimeDelta < BestTimeDelta)
737       Записывает в BestTimeDelta значение TimeDelta
738       Записывает в OutPrevMarker.MarkerIndex значение PrevMarkerIdx
739       Записывает в OutNextMarker.MarkerIndex значение NextMarkerIdx
741     Иначе
741       Если (bLooped)
749         Обновляет DesiredTime операцией -= с Duration
751         Записывает в TimeDelta значение FMath::Abs(DesiredTime - CurrentTime)
752         Если (TimeDelta < BestTimeDelta)
754           Записывает в BestTimeDelta значение TimeDelta
755           Записывает в OutPrevMarker.MarkerIndex значение PrevMarkerIdx
756           Записывает в OutNextMarker.MarkerIndex значение NextMarkerIdx
761     Выходит из ближайшего цикла или switch — break;
766   Если (OutPrevMarker.MarkerIndex == MarkerIndexSpecialValues::Uninitialized)
769     Записывает в BestTimeDelta значение CurrentTime - PrevMarkerTime
770     Объявляет — int32 PrevMarkerToUse = PrevMarkerIdx + 1;
771     Цикл с условием — while (BestTimeDelta > 0.f && PrevMarkerToUse < NumSyncMarkers)
773       Записывает в BestTimeDelta значение CurrentTime - FollowerSyncMarkers[PrevMarkerToUse].GetPosition()
774       Операция — ++PrevMarkerToUse
777     Записывает в OutPrevMarker.MarkerIndex значение PrevMarkerToUse - 1
781     Записывает в OutNextMarker.MarkerIndex значение -1
783     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-343490"></a>

## UE::UAF::Private::GetNearestMatchingBoundarySyncMarkers

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 789 · function

```
void UE::UAF::Private::GetNearestMatchingBoundarySyncMarkers(const FSyncGroupPhasePosition & LeaderPhasePosition,const FTimelineSyncMarkerArray & FollowerSyncMarkers,const FTimelineState & FollowerTimelineState,FMarkerPair & OutPrevMarker,FMarkerPair & OutNextMarker)
```

AST · строки 789–845

```
794 Вызывает check(LeaderPhasePosition.PrevMarkerName != NAME_None || LeaderPhasePosition.NextMarkerName != NAME_None)
801 Если (LeaderPhasePosition.PrevMarkerName == NAME_None)
803   Записывает в OutPrevMarker.MarkerIndex значение MarkerIndexSpecialValues::AnimationBoundary
805   Цикл — for (int32 MarkerIndex = 0; MarkerIndex < FollowerSyncMarkers.Num(); ++MarkerIndex)
807     Если (FollowerSyncMarkers[MarkerIndex].GetName() == LeaderPhasePosition.NextMarkerName)
809       Записывает в OutNextMarker.MarkerIndex значение MarkerIndex
810       Выходит из ближайшего цикла или switch — break;
814   Завершает вызов без значения
822 Если (LeaderPhasePosition.NextMarkerName == NAME_None)
824   Записывает в OutNextMarker.MarkerIndex значение MarkerIndexSpecialValues::AnimationBoundary
826   Цикл — for (int32 MarkerIndex = FollowerSyncMarkers.Num() - 1; MarkerIndex >= 0; --MarkerIndex)
828     Если (FollowerSyncMarkers[MarkerIndex].GetName() == LeaderPhasePosition.PrevMarkerName)
830       Записывает в OutPrevMarker.MarkerIndex значение MarkerIndex
831       Выходит из ближайшего цикла или switch — break;
835   Завершает вызов без значения
844 Вызывает GetExactBoundarySyncMarkersAt(LeaderPhasePosition, FollowerSyncMarkers, FollowerTimelineState, OutPrevMarker, OutNextMarker)
```

<a id="sym-343491"></a>

## UE::UAF::Private::CalculateSyncPosition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 848 · function

```
FSyncGroupPhasePosition UE::UAF::Private::CalculateSyncPosition(const FTimelineSyncMarkerArray & SyncMarkers,const FTimelineState & TimelineState,const FMarkerPair & PrevMarker,const FMarkerPair & NextMarker)
```

AST · строки 848–914

```
850 Объявляет — const float Duration = TimelineState.GetDuration();
851 Объявляет — float CurrentTime = TimelineState.GetPosition();
853 Объявляет — FSyncGroupPhasePosition PhasePosition;
854 Объявляет — float PrevTime;
855 Объявляет — float NextTime;
858 Если (PrevMarker.MarkerIndex != MarkerIndexSpecialValues::AnimationBoundary && ensureAlwaysMsgf(SyncMarkers.IsValidIndex(PrevMarker.MarkerIndex), TEXT("MarkerCount: %d, PrevMarker : %d, NextMarker: %d, CurrentTime : %0.2f"), SyncMarkers.Num(), PrevMarker.MarkerIndex, NextMarker.MarkerIndex, CurrentTime))
861   Записывает в PrevTime значение SyncMarkers[PrevMarker.MarkerIndex].GetPosition()
862   Записывает в PhasePosition.PrevMarkerIndex значение PrevMarker.MarkerIndex
863   Записывает в PhasePosition.PrevMarkerName значение SyncMarkers[PrevMarker.MarkerIndex].GetName()
865 Иначе
867   Записывает в PrevTime значение 0.0f
868   Записывает в PhasePosition.PrevMarkerIndex значение MarkerIndexSpecialValues::AnimationBoundary
869   Записывает в PhasePosition.PrevMarkerName значение NAME_None
873 Если (NextMarker.MarkerIndex != MarkerIndexSpecialValues::AnimationBoundary && ensureAlwaysMsgf(SyncMarkers.IsValidIndex(NextMarker.MarkerIndex), TEXT("MarkerCount: %d, PrevMarker : %d, NextMarker: %d, CurrentTime : %0.2f"), SyncMarkers.Num(), PrevMarker.MarkerIndex, NextMarker.MarkerIndex, CurrentTime))
876   Записывает в NextTime значение SyncMarkers[NextMarker.MarkerIndex].GetPosition()
877   Записывает в PhasePosition.NextMarkerIndex значение NextMarker.MarkerIndex
878   Записывает в PhasePosition.NextMarkerName значение SyncMarkers[NextMarker.MarkerIndex].GetName()
880 Иначе
882   Записывает в NextTime значение Duration
883   Записывает в PhasePosition.NextMarkerIndex значение MarkerIndexSpecialValues::AnimationBoundary
884   Записывает в PhasePosition.NextMarkerName значение NAME_None
887 Если (PrevTime > NextTime)
890   Записывает в PrevTime значение PrevTime > CurrentTime ? (PrevTime - Duration) : PrevTime
891   Записывает в NextTime значение NextTime < CurrentTime ? (NextTime + Duration) : NextTime
893 Иначе
893   Если (PrevTime == NextTime)
896     Обновляет PrevTime операцией -= с Duration
899 Если (PrevTime > CurrentTime)
902   Обновляет CurrentTime операцией += с Duration
905 Вызывает ensure(NextTime > PrevTime)
906 Объявляет — const float TimeBetweenMarkers = FMath::Max(NextTime - PrevTime, SMALL_NUMBER);
909 Объявляет — const float PositionBetweenMarkers = (CurrentTime - PrevTime) / TimeBetweenMarkers;
910 Вызывает ensure(PositionBetweenMarkers >= (0.0f - SMALL_NUMBER) && PositionBetweenMarkers <= (1.0f + SMALL_NUMBER))
912 Записывает в PhasePosition.PositionBetweenMarkers значение FMath::Clamp(PositionBetweenMarkers, 0.0f, 1.0f)
913 Возвращает PhasePosition
```

<a id="sym-343492"></a>

## UE::UAF::Private::CalculateTimeFromSyncPosition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 917 · function

```
float UE::UAF::Private::CalculateTimeFromSyncPosition(const FTimelineSyncMarkerArray & SyncMarkers,const FTimelineState & TimelineState,const FMarkerPair & PrevMarker,const FMarkerPair & NextMarker,float NormalizedPosition)
```

AST · строки 917–941

```
919 Объявляет — const float CurrentTime = TimelineState.GetPosition();
920 Объявляет — const float Duration = TimelineState.GetDuration();
922 Объявляет — float PrevMarkerTime = GetMarkerPosition(PrevMarker, SyncMarkers, 0.0f);
923 Объявляет — float NextMarkerTime = GetMarkerPosition(NextMarker, SyncMarkers, Duration);
925 Если (PrevMarkerTime >= NextMarkerTime)
929   Обновляет PrevMarkerTime операцией -= с Duration
932 Объявляет — float DesiredTime = FMath::LerpStable(PrevMarkerTime, NextMarkerTime, NormalizedPosition);
934 Если (DesiredTime < 0.0f)
937   Обновляет DesiredTime операцией += с Duration
940 Возвращает FMath::Clamp(DesiredTime, 0.0f, Duration)
```

<a id="sym-343493"></a>

## UE::UAF::Private::AdvanceAndCollectSyncMarkersPassed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 943 · function

```
void UE::UAF::Private::AdvanceAndCollectSyncMarkersPassed(const FTimelineState & TimelineState,float DeltaTime,bool bIsPlayingForward,const FTimelineSyncMarkerArray & SyncMarkers,FMarkerPair & PrevMarker,FMarkerPair & NextMarker,TArray<FName,TMemStackAllocator<>> & OutMarkersPassed)
```

AST · строки 943–1060

```
948 Вызывает OutMarkersPassed.Reset()
950 Объявляет — const float Duration = TimelineState.GetDuration();
951 Объявляет — const bool bIsLooping = TimelineState.IsLooping();
955 Объявляет — float RemainingDeltaTime = FMath::Abs(DeltaTime);
956 Объявляет — float CurrentTime = TimelineState.GetPosition();
958 Если (bIsPlayingForward)
961   Цикл с условием — while (RemainingDeltaTime > 0.0f)
964     Если (NextMarker.MarkerIndex == MarkerIndexSpecialValues::AnimationBoundary)
966       Выходит из ближайшего цикла или switch — break;
969     Объявляет — const FTimelineSyncMarker& NextSyncMarker = SyncMarkers[NextMarker.MarkerIndex];
971     Объявляет — float NextMarkerTime;
972     Если (CurrentTime <= NextSyncMarker.GetPosition())
975       Записывает в NextMarkerTime значение NextSyncMarker.GetPosition()
977     Иначе
980       Вызывает check(bIsLooping)
981       Записывает в NextMarkerTime значение NextSyncMarker.GetPosition() + Duration
984     Объявляет — const float TargetTime = CurrentTime + RemainingDeltaTime;
985     Если (TargetTime > NextMarkerTime)
988       Вызывает OutMarkersPassed.Add(NextSyncMarker.GetName())
991       Записывает в PrevMarker значение NextMarker
992       Операция — NextMarker.MarkerIndex++
993       Если (NextMarker.MarkerIndex >= SyncMarkers.Num())
995         Записывает в NextMarker.MarkerIndex значение bIsLooping ? 0 : MarkerIndexSpecialValues::AnimationBoundary
999       Объявляет — const float ConsumedTime = NextMarkerTime - CurrentTime;
1000       Записывает в CurrentTime значение NextSyncMarker.GetPosition()
1001       Обновляет RemainingDeltaTime операцией -= с ConsumedTime
1003     Иначе
1005       Выходит из ближайшего цикла или switch — break;
1009 Иначе
1012   Цикл с условием — while (RemainingDeltaTime > 0.0f)
1015     Если (PrevMarker.MarkerIndex == MarkerIndexSpecialValues::AnimationBoundary)
1017       Выходит из ближайшего цикла или switch — break;
1020     Объявляет — const FTimelineSyncMarker& PrevSyncMarker = SyncMarkers[PrevMarker.MarkerIndex];
1022     Объявляет — float PrevMarkerTime;
1023     Если (CurrentTime >= PrevSyncMarker.GetPosition())
1026       Записывает в PrevMarkerTime значение PrevSyncMarker.GetPosition()
1028     Иначе
1031       Вызывает check(bIsLooping)
1032       Записывает в PrevMarkerTime значение PrevSyncMarker.GetPosition() - Duration
1035     Объявляет — const float TargetTime = CurrentTime - RemainingDeltaTime;
1036     Если (TargetTime < PrevMarkerTime)
1039       Вызывает OutMarkersPassed.Add(PrevSyncMarker.GetName())
1042       Записывает в NextMarker значение PrevMarker
1043       Операция — PrevMarker.MarkerIndex--
1044       Если (PrevMarker.MarkerIndex == INDEX_NONE)
1046         Записывает в PrevMarker.MarkerIndex значение bIsLooping ? (SyncMarkers.Num() - 1) : MarkerIndexSpecialValues::AnimationBoundary
1050       Объявляет — const float ConsumedTime = PrevMarkerTime - CurrentTime;
1051       Записывает в CurrentTime значение PrevSyncMarker.GetPosition()
1052       Обновляет RemainingDeltaTime операцией += с ConsumedTime
1054     Иначе
1056       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-343494"></a>

## UE::UAF::Private::SeekMarkerForward

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1062 · function

```
void UE::UAF::Private::SeekMarkerForward(int32 & MarkerIndex,bool bIsLooping,FName TargetMarkerName,const FTimelineSyncMarkerArray & SyncMarkers)
```

AST · строки 1062–1091

```
1064 Объявляет — const int32 NumSyncMarkers = SyncMarkers.Num();
1066 Объявляет — int32 MaxNumIterations = NumSyncMarkers;
1067 Цикл с условием — while (MarkerIndex < NumSyncMarkers && MaxNumIterations > 0)
1069   Если (SyncMarkers[MarkerIndex].GetName() == TargetMarkerName)
1072     Выходит из ближайшего цикла или switch — break;
1075   Операция — MarkerIndex++
1076   Операция — MaxNumIterations--
1078   Если (MarkerIndex == NumSyncMarkers)
1080     Если (bIsLooping)
1082       Записывает в MarkerIndex значение 0
1084     Иначе
1086       Записывает в MarkerIndex значение MarkerIndexSpecialValues::AnimationBoundary
1087       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-343495"></a>

## UE::UAF::Private::SeekMarkerBackward

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1093 · function

```
void UE::UAF::Private::SeekMarkerBackward(int32 & MarkerIndex,bool bIsLooping,FName TargetMarkerName,const FTimelineSyncMarkerArray & SyncMarkers)
```

AST · строки 1093–1122

```
1095 Объявляет — const int32 NumSyncMarkers = SyncMarkers.Num();
1097 Объявляет — int32 MaxNumIterations = NumSyncMarkers;
1098 Цикл с условием — while (MarkerIndex >= 0 && MaxNumIterations > 0)
1100   Если (SyncMarkers[MarkerIndex].GetName() == TargetMarkerName)
1103     Выходит из ближайшего цикла или switch — break;
1106   Операция — MarkerIndex--
1107   Операция — MaxNumIterations--
1109   Если (MarkerIndex < 0)
1111     Если (bIsLooping)
1113       Записывает в MarkerIndex значение NumSyncMarkers - 1
1115     Иначе
1117       Записывает в MarkerIndex значение MarkerIndexSpecialValues::AnimationBoundary
1118       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-343496"></a>

## UE::UAF::Private::AdvanceSyncMarkersPassed

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1124 · function

```
float UE::UAF::Private::AdvanceSyncMarkersPassed(const FTimelineState & TimelineState,bool bIsPlayingForward,const FSyncGroupPhasePosition & LeaderEndPosition,const FTimelineSyncMarkerArray & SyncMarkers,const TArray<FName,TMemStackAllocator<>> & MarkersPassed,FMarkerPair & PrevMarker,FMarkerPair & NextMarker)
```

AST · строки 1124–1217

```
1130 Объявляет — const bool bIsLooping = TimelineState.IsLooping();
1131 Объявляет — const int32 NumMarkersPassed = MarkersPassed.Num();
1133 Если (bIsPlayingForward)
1135   Если (NumMarkersPassed > 0)
1138     Цикл — for (int32 PassedMarkerIndex = 0; PassedMarkerIndex < NumMarkersPassed; ++PassedMarkerIndex)
1140       Если (NextMarker.MarkerIndex == MarkerIndexSpecialValues::AnimationBoundary)
1143         Выходит из ближайшего цикла или switch — break;
1146       Записывает в PrevMarker значение NextMarker
1148       Объявляет — const FName PassedMarker = MarkersPassed[PassedMarkerIndex];
1151       Вызывает SeekMarkerForward(NextMarker.MarkerIndex, bIsLooping, PassedMarker, SyncMarkers)
1154     Если (LeaderEndPosition.NextMarkerName == NAME_None)
1157       Записывает в NextMarker.MarkerIndex значение MarkerIndexSpecialValues::AnimationBoundary
1159     Иначе
1159       Если (NextMarker.MarkerIndex != MarkerIndexSpecialValues::AnimationBoundary && NumMarkersPassed > 0)
1161         Записывает в PrevMarker значение NextMarker
1164         Вызывает SeekMarkerForward(NextMarker.MarkerIndex, bIsLooping, LeaderEndPosition.NextMarkerName, SyncMarkers)
1168   Если (NextMarker.MarkerIndex != MarkerIndexSpecialValues::AnimationBoundary)
1170     Вызывает check(SyncMarkers[NextMarker.MarkerIndex].GetName() == LeaderEndPosition.NextMarkerName)
1173   Возвращает CalculateTimeFromSyncPosition(SyncMarkers, TimelineState, PrevMarker, NextMarker, LeaderEndPosition.PositionBetweenMarkers)
1175 Иначе
1177   Если (NumMarkersPassed > 0)
1180     Цикл — for (int32 PassedMarkerIndex = 0; PassedMarkerIndex < NumMarkersPassed; ++PassedMarkerIndex)
1182       Если (PrevMarker.MarkerIndex == MarkerIndexSpecialValues::AnimationBoundary)
1185         Выходит из ближайшего цикла или switch — break;
1188       Записывает в NextMarker значение PrevMarker
1190       Объявляет — const FName PassedMarker = MarkersPassed[PassedMarkerIndex];
1193       Вызывает SeekMarkerBackward(PrevMarker.MarkerIndex, bIsLooping, PassedMarker, SyncMarkers)
1196     Если (LeaderEndPosition.PrevMarkerName == NAME_None)
1199       Записывает в PrevMarker.MarkerIndex значение MarkerIndexSpecialValues::AnimationBoundary
1201     Иначе
1201       Если (PrevMarker.MarkerIndex != MarkerIndexSpecialValues::AnimationBoundary && NumMarkersPassed > 0)
1203         Записывает в NextMarker значение PrevMarker
1206         Вызывает SeekMarkerBackward(PrevMarker.MarkerIndex, bIsLooping, LeaderEndPosition.PrevMarkerName, SyncMarkers)
1210   Если (PrevMarker.MarkerIndex != MarkerIndexSpecialValues::AnimationBoundary)
1212     Вызывает check(SyncMarkers[PrevMarker.MarkerIndex].GetName() == LeaderEndPosition.PrevMarkerName)
1215   Возвращает CalculateTimeFromSyncPosition(SyncMarkers, TimelineState, PrevMarker, NextMarker, LeaderEndPosition.PositionBetweenMarkers)
```

<a id="sym-343497"></a>

## UE::UAF::Private::GetNumLoopingMarkers

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1219 · function

```
int32 UE::UAF::Private::GetNumLoopingMarkers(const FTimelineState & TimelineState,const TArrayView<const FTimelineSyncMarker> & SyncMarkers)
```

AST · строки 1219–1240

```
1221 Объявляет — int32 NumSyncMarkers = SyncMarkers.Num();
1223 Если (NumSyncMarkers != 0)
1227   Объявляет — const FTimelineSyncMarker& FirstMarker = SyncMarkers[0];
1228   Объявляет — const FTimelineSyncMarker& LastMarker = SyncMarkers.Last();
1229   Если (FirstMarker.GetName() == LastMarker.GetName())
1231     Если (FirstMarker.GetPosition() == 0.0f && LastMarker.GetPosition() == TimelineState.GetDuration())
1234       Операция — NumSyncMarkers--
1239 Возвращает NumSyncMarkers
```

<a id="sym-343498"></a>

## UE::UAF::Private::CanMatchPhase

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1243 · function

```
bool UE::UAF::Private::CanMatchPhase(const FTimelineState & TimelineStateA,const TArrayView<const FTimelineSyncMarker> & SyncMarkersA,const FTimelineState & TimelineStateB,const TArrayView<const FTimelineSyncMarker> & SyncMarkersB)
```

AST · строки 1243–1371

```
1266 Если (!TimelineStateA.IsLooping() && !TimelineStateB.IsLooping())
1273   Объявляет — const int32 NumSyncMarkersA = SyncMarkersA.Num();
1274   Объявляет — const int32 NumSyncMarkersB = SyncMarkersB.Num();
1276   Если (NumSyncMarkersA != NumSyncMarkersB)
1278     Возвращает false
1281   Если (NumSyncMarkersA == 0)
1283     Возвращает false
1286   Цикл — for (int32 MarkerIdx = 0; MarkerIdx < NumSyncMarkersA; ++MarkerIdx)
1288     Если (SyncMarkersA[MarkerIdx].GetName() != SyncMarkersB[MarkerIdx].GetName())
1291       Возвращает false
1296   Возвращает true
1298 Иначе
1298   Если (TimelineStateA.IsLooping() && TimelineStateB.IsLooping())
1307     Объявляет — const int32 NumSyncMarkersA = GetNumLoopingMarkers(TimelineStateA, SyncMarkersA);
1308     Объявляет — const int32 NumSyncMarkersB = GetNumLoopingMarkers(TimelineStateB, SyncMarkersB);
1310     Если (NumSyncMarkersA == 0 || NumSyncMarkersB == 0)
1312       Возвращает false
1315     Объявляет — const int32 NumTargetMarkers = FMath::GreatestCommonDivisor(NumSyncMarkersA, NumSyncMarkersB);
1316     Цикл — for (int32 TargetMarkerIndex = 0; TargetMarkerIndex < NumTargetMarkers; ++TargetMarkerIndex)
1318       Объявляет — const int32 MarkerIndexA = TargetMarkerIndex % NumSyncMarkersA;
1319       Объявляет — const int32 MarkerIndexB = TargetMarkerIndex % NumSyncMarkersB;
1321       Если (SyncMarkersA[MarkerIndexA].GetName() != SyncMarkersB[MarkerIndexB].GetName())
1324         Возвращает false
1329     Возвращает true
1331   Иначе
1339     Объявляет — const FTimelineState& LoopingTimelineState = TimelineStateA.IsLooping() ? TimelineStateA : TimelineStateB;
1340     Объявляет — const TArrayView<const FTimelineSyncMarker>& LoopingSyncMarkersList = TimelineStateA.IsLooping() ? SyncMarkersA : SyncMarkersB;
1341     Объявляет — const TArrayView<const FTimelineSyncMarker>& NonLoopingSyncMarkersList = TimelineStateA.IsLooping() ? SyncMarkersB : SyncMarkersA;
1343     Объявляет — const int32 NumLoopingMarkers = GetNumLoopingMarkers(LoopingTimelineState, LoopingSyncMarkersList);
1344     Объявляет — const int32 NumNonLoopingMarkers = NonLoopingSyncMarkersList.Num();
1346     Если (NumNonLoopingMarkers == 0 || NumLoopingMarkers == 0)
1348       Возвращает false
1351     Если ((NumNonLoopingMarkers % NumLoopingMarkers) != 0)
1354       Возвращает false
1357     Цикл — for (int32 NonLoopingMarkerIdx = 0; NonLoopingMarkerIdx < NumNonLoopingMarkers; ++NonLoopingMarkerIdx)
1359       Объявляет — const int32 LoopingMarkerIndex = NonLoopingMarkerIdx % NumLoopingMarkers;
1361       Если (NonLoopingSyncMarkersList[NonLoopingMarkerIdx].GetName() != LoopingSyncMarkersList[LoopingMarkerIndex].GetName())
1364         Возвращает false
1369     Возвращает true
```

<a id="sym-343499"></a>

## UE::UAF::Private::FindMatchingPhaseTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1374 · function

```
FSyncGroupPhasePosition UE::UAF::Private::FindMatchingPhaseTime(const FTimelineState & TimelineStateA,const TArrayView<const FTimelineSyncMarker> & SyncMarkersA,const FSyncGroupPhasePosition & SyncPositionA,const FTimelineState & TimelineStateB,const FTimelineSyncMarkerArray & SyncMarkersB)
```

AST · строки 1374–1437

```
1380 Объявляет — int32 PrevMarkerIndex;
1381 Объявляет — int32 NextMarkerIndex;
1383 Если (!TimelineStateA.IsLooping() && !TimelineStateB.IsLooping())
1386   Вызывает check(SyncMarkersA.Num() == SyncMarkersB.Num())
1388   Записывает в PrevMarkerIndex значение SyncPositionA.PrevMarkerIndex
1389   Записывает в NextMarkerIndex значение SyncPositionA.NextMarkerIndex
1391 Иначе
1391   Если (TimelineStateA.IsLooping() && TimelineStateB.IsLooping())
1394     Объявляет — const int32 NumSyncMarkersA = GetNumLoopingMarkers(TimelineStateA, SyncMarkersA);
1395     Объявляет — const int32 NumSyncMarkersB = GetNumLoopingMarkers(TimelineStateB, SyncMarkersB);
1397     Вызывает check(NumSyncMarkersA != 0 && NumSyncMarkersB != 0)
1399     Объявляет — const int32 NumTargetMarkers = FMath::GreatestCommonDivisor(NumSyncMarkersA, NumSyncMarkersB);
1404     Записывает в PrevMarkerIndex значение SyncPositionA.PrevMarkerIndex % NumTargetMarkers
1405     Записывает в NextMarkerIndex значение SyncPositionA.NextMarkerIndex % NumTargetMarkers
1407   Иначе
1410     Объявляет — const FTimelineState& LoopingTimelineState = TimelineStateA.IsLooping() ? TimelineStateA : TimelineStateB;
1411     Объявляет — const TArrayView<const FTimelineSyncMarker>& LoopingSyncMarkersList = TimelineStateA.IsLooping() ? SyncMarkersA : SyncMarkersB;
1412     Объявляет — const TArrayView<const FTimelineSyncMarker>& NonLoopingSyncMarkersList = TimelineStateA.IsLooping() ? SyncMarkersB : SyncMarkersA;
1414     Объявляет — const int32 NumLoopingMarkers = GetNumLoopingMarkers(LoopingTimelineState, LoopingSyncMarkersList);
1415     Объявляет — const int32 NumNonLoopingMarkers = NonLoopingSyncMarkersList.Num();
1417     Вызывает check(NumNonLoopingMarkers != 0 && NumLoopingMarkers != 0)
1418     Вызывает check((NumNonLoopingMarkers % NumLoopingMarkers) == 0)
1423     Объявляет — const int32 NumTargetMarkers = FMath::GreatestCommonDivisor(NumLoopingMarkers, NumNonLoopingMarkers);
1425     Записывает в PrevMarkerIndex значение SyncPositionA.PrevMarkerIndex % NumTargetMarkers
1426     Записывает в NextMarkerIndex значение SyncPositionA.NextMarkerIndex % NumTargetMarkers
1430 Вызывает check(GetMarkerName(SyncPositionA.PrevMarkerIndex, SyncMarkersA) == GetMarkerName(PrevMarkerIndex, SyncMarkersB))
1431 Вызывает check(GetMarkerName(SyncPositionA.NextMarkerIndex, SyncMarkersA) == GetMarkerName(NextMarkerIndex, SyncMarkersB))
1433 Объявляет — FSyncGroupPhasePosition PhasePosition = SyncPositionA;
1434 Записывает в PhasePosition.PrevMarkerIndex значение PrevMarkerIndex
1435 Записывает в PhasePosition.NextMarkerIndex значение NextMarkerIndex
1436 Возвращает PhasePosition
```

<a id="sym-343500"></a>

## UE::UAF::Private::AdvanceLeaderTimeBased

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1439 · function

```
void UE::UAF::Private::AdvanceLeaderTimeBased(FExecutionContext & Context,FSyncGroupContext & GroupContext)
```

AST · строки 1439–1511

```
1441 Объявляет — FSyncGroupMemberContext& GroupLeaderContext = GroupContext.Members[GroupContext.LeaderIndex];
1442 Объявляет — const FSyncGroupMember& GroupLeader = *GroupLeaderContext.State;
1444 Объявляет — FTraitStackBinding& LeaderTraitStack = GroupLeaderContext.TraitStack;
1446 Объявляет — TTraitBinding<IGroupSynchronization> GroupSyncTrait;
1448 Вызывает Context.BindTo(GroupLeader.TraitPtr)
1449 Вызывает ensure(Context.GetStack(GroupLeader.TraitPtr, LeaderTraitStack))
1450 Вызывает ensure(LeaderTraitStack.GetInterface(GroupSyncTrait))
1453 Объявляет — FTimelineState LeaderStartTimelineState;
1454 Вызывает ensure(GroupLeaderContext.TimelineTrait.GetState(Context, LeaderStartTimelineState))
1456 Объявляет — const float PlayRate = LeaderStartTimelineState.GetPlayRate() != 0.0f ? LeaderStartTimelineState.GetPlayRate() : 1.0f;
1458 Если (GroupLeaderContext.State->bJustJoined && GroupLeaderContext.State->GroupParameters.bMatchSyncPoint && !GroupContext.State->bJustFormed)
1463   Объявляет — const float CurrentTime = LeaderStartTimelineState.GetPosition();
1464   Объявляет — const float DesiredTime = GroupContext.PreviousLeaderTimelineState.GetPositionRatio() * LeaderStartTimelineState.GetDuration();
1467   Объявляет — const float DeltaTime = (DesiredTime - CurrentTime) / PlayRate;
1468   Вызывает GroupSyncTrait.AdvanceBy(Context, DeltaTime, false)
1471   Вызывает ensure(GroupLeaderContext.TimelineTrait.GetState(Context, LeaderStartTimelineState))
1475 Записывает в GroupContext.LeaderStartRatio значение LeaderStartTimelineState.GetPositionRatio()
1478 Объявляет — const float DeltaTime = GroupLeader.TraitState.GetDeltaTime();
1479 Вызывает GroupSyncTrait.AdvanceBy(Context, DeltaTime, true)
1482 Объявляет — FTimelineState LeaderEndTimelineState;
1483 Вызывает ensure(GroupLeaderContext.TimelineTrait.GetState(Context, LeaderEndTimelineState))
1485 Записывает в GroupContext.LeaderTimelineState значение LeaderEndTimelineState
1486 Записывает в GroupContext.bIsLeaderPlayingForward значение (DeltaTime * PlayRate) >= 0.0f
1487 Записывает в GroupContext.LeaderEndRatio значение LeaderEndTimelineState.GetPositionRatio()
1489 Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
1490   Если (CDebugVarEnableSyncLog.GetValueOnAnyThread())
1492     Объявляет — FString DeltaTimeStr = FString::Printf(TEXT("%s %0.2f"), GroupContext.bIsLeaderPlayingForward ? TEXT("+") : TEXT("-"), DeltaTime * FMath::Abs(PlayRate));
1496     Объявляет — const bool bLooped = GroupContext.bIsLeaderPlayingForward ? (LeaderEndTimelineState.GetPosition() < LeaderStartTimelineState.GetPosition()) : (LeaderStartTimelineState.GetPosition() < LeaderEndTimelineState.GetPosition());
1500     Вызывает UE_VLOG_UELOG(Context.GetHostObject(), LogAnimMarkerSync, Verbose, TEXT("[%s] [%p] Leader [Time] [%0.2f %s -> %0.2f / %0.2f (%3.2f%%)] Playing [%s]%s"), *GroupContext.State->GroupName.ToString(), GroupLeader.TraitPtr.GetNodeInstance(), LeaderStartTimelineState.GetPosition(), *DeltaTimeStr, LeaderEndTimelineState.GetPosition(), LeaderEndTimelineState.GetDuration(), LeaderEndTimelineState.GetPositionRatio() * 100.0f, *LeaderEndTimelineState.GetDebugName().ToString(), bLooped ? TEXT(" (looped)") : TEXT(""))
```

<a id="sym-343501"></a>

## UE::UAF::Private::ValidateLeaderMarkers

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1513 · function

```
void UE::UAF::Private::ValidateLeaderMarkers(const FTimelineState & TimelineState,const FTimelineSyncMarkerArray & SyncMarkers,const FMarkerPair & PrevMarker,const FMarkerPair & NextMarker)
```

AST · строки 1513–1542

```
1516 Вызывает check(PrevMarker.MarkerIndex != MarkerIndexSpecialValues::Uninitialized)
1517 Вызывает check(NextMarker.MarkerIndex != MarkerIndexSpecialValues::Uninitialized)
1519 Если (PrevMarker.MarkerIndex == MarkerIndexSpecialValues::AnimationBoundary)
1522   Вызывает check(NextMarker.MarkerIndex == 0)
1524 Иначе
1524   Если (NextMarker.MarkerIndex == MarkerIndexSpecialValues::AnimationBoundary)
1527     Вызывает check(PrevMarker.MarkerIndex == SyncMarkers.Num() - 1)
1529   Иначе
1531     Если (TimelineState.IsLooping())
1534       Вызывает check((PrevMarker.MarkerIndex + 1) % SyncMarkers.Num() == NextMarker.MarkerIndex)
1536     Иначе
1539       Вызывает check(PrevMarker.MarkerIndex + 1 == NextMarker.MarkerIndex)
```

<a id="sym-343502"></a>

## UE::UAF::Private::SanitizeFollowerMarkers

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1547 · function

```
bool UE::UAF::Private::SanitizeFollowerMarkers(const FSyncGroupPhasePosition & LeaderPhasePosition,const FTimelineSyncMarkerArray & FollowerSyncMarkers,bool bIsPlayingForward,bool bIsLooping,FMarkerPair & PrevMarker,FMarkerPair & NextMarker)
```

AST · строки 1547–1619

```
1553 Вызывает check(PrevMarker.MarkerIndex != MarkerIndexSpecialValues::Uninitialized)
1554 Вызывает check(NextMarker.MarkerIndex != MarkerIndexSpecialValues::Uninitialized)
1556 Объявляет — bool bAppliedFixup = false;
1558 Если (bIsPlayingForward)
1560   Если (GetMarkerName(PrevMarker, FollowerSyncMarkers) != LeaderPhasePosition.PrevMarkerName)
1563     Вызывает SeekMarkerForward(PrevMarker.MarkerIndex, bIsLooping, LeaderPhasePosition.PrevMarkerName, FollowerSyncMarkers)
1566     Записывает в NextMarker.MarkerIndex значение PrevMarker.MarkerIndex + 1
1567     Если (NextMarker.MarkerIndex == FollowerSyncMarkers.Num())
1569       Записывает в NextMarker.MarkerIndex значение bIsLooping ? 0 : MarkerIndexSpecialValues::AnimationBoundary
1572     Записывает в bAppliedFixup значение true
1575   Если (GetMarkerName(NextMarker, FollowerSyncMarkers) != LeaderPhasePosition.NextMarkerName)
1578     Вызывает SeekMarkerForward(NextMarker.MarkerIndex, bIsLooping, LeaderPhasePosition.NextMarkerName, FollowerSyncMarkers)
1580     Записывает в bAppliedFixup значение true
1583 Иначе
1585   Если (GetMarkerName(NextMarker, FollowerSyncMarkers) != LeaderPhasePosition.NextMarkerName)
1588     Вызывает SeekMarkerBackward(NextMarker.MarkerIndex, bIsLooping, LeaderPhasePosition.NextMarkerName, FollowerSyncMarkers)
1591     Если (NextMarker.MarkerIndex == MarkerIndexSpecialValues::AnimationBoundary || (bIsLooping && NextMarker.MarkerIndex == 0))
1594       Записывает в PrevMarker.MarkerIndex значение FollowerSyncMarkers.Num() - 1
1596     Иначе
1598       Записывает в PrevMarker.MarkerIndex значение NextMarker.MarkerIndex - 1
1601     Записывает в bAppliedFixup значение true
1604   Если (GetMarkerName(PrevMarker, FollowerSyncMarkers) != LeaderPhasePosition.PrevMarkerName)
1607     Вызывает SeekMarkerBackward(PrevMarker.MarkerIndex, bIsLooping, LeaderPhasePosition.PrevMarkerName, FollowerSyncMarkers)
1609     Записывает в bAppliedFixup значение true
1615 Вызывает check(GetMarkerName(PrevMarker, FollowerSyncMarkers) == LeaderPhasePosition.PrevMarkerName)
1616 Вызывает check(GetMarkerName(NextMarker, FollowerSyncMarkers) == LeaderPhasePosition.NextMarkerName)
1618 Возвращает bAppliedFixup
```

<a id="sym-343503"></a>

## UE::UAF::Private::CalculateElapsedTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1621 · function

```
float UE::UAF::Private::CalculateElapsedTime(const FTimelineState & StartTimelineState,const FTimelineState & EndTimelineState,bool bIsPlayingForward)
```

AST · строки 1621–1647

```
1623 Если (bIsPlayingForward)
1625   Если (EndTimelineState.GetPosition() >= StartTimelineState.GetPosition())
1627     Возвращает EndTimelineState.GetPosition() - StartTimelineState.GetPosition()
1629   Иначе
1632     Возвращает (StartTimelineState.GetDuration() - StartTimelineState.GetPosition()) + EndTimelineState.GetPosition()
1635 Иначе
1637   Если (EndTimelineState.GetPosition() <= StartTimelineState.GetPosition())
1639     Возвращает EndTimelineState.GetPosition() - StartTimelineState.GetPosition()
1641   Иначе
1644     Возвращает (EndTimelineState.GetPosition() - EndTimelineState.GetDuration()) - StartTimelineState.GetPosition()
```

<a id="sym-343504"></a>

## UE::UAF::Private::AdvanceLeaderMarkerBased

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1649 · function

```
void UE::UAF::Private::AdvanceLeaderMarkerBased(FExecutionContext & Context,FSyncGroupContext & GroupContext)
```

AST · строки 1649–1850

```
1651 Объявляет — FSyncGroupMemberContext& GroupLeaderContext = GroupContext.Members[GroupContext.LeaderIndex];
1652 Объявляет — const FSyncGroupMember& GroupLeader = *GroupLeaderContext.State;
1654 Объявляет — FTraitStackBinding& LeaderTraitStack = GroupLeaderContext.TraitStack;
1656 Объявляет — TTraitBinding<IGroupSynchronization> GroupSyncTrait;
1658 Вызывает Context.BindTo(GroupLeader.TraitPtr)
1659 Вызывает ensure(Context.GetStack(GroupLeader.TraitPtr, LeaderTraitStack))
1660 Вызывает ensure(LeaderTraitStack.GetInterface(GroupSyncTrait))
1663 Объявляет — FTimelineState LeaderStartTimelineState;
1664 Вызывает ensure(GroupLeaderContext.TimelineTrait.GetState(Context, LeaderStartTimelineState))
1666 Объявляет — const float PlayRate = LeaderStartTimelineState.GetPlayRate() != 0.0f ? LeaderStartTimelineState.GetPlayRate() : 1.0f;
1668 Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
1669   Объявляет — FString JoiningMode;
1672 Если (GroupLeaderContext.State->bJustJoined && !GroupContext.State->bJustFormed)
1674   Если (GroupLeaderContext.State->GroupParameters.bMatchSyncPoint)
1676     Объявляет — const float CurrentTime = LeaderStartTimelineState.GetPosition();
1677     Объявляет — float DesiredTime;
1680     Объявляет — const bool bCanMatchPhase = CanMatchPhase( GroupContext.State->PreviousLeaderTimelineState, GroupContext.State->PreviousLeaderSyncMarkers, LeaderStartTimelineState, GroupLeaderContext.SyncMarkers);
1684     Если (bCanMatchPhase)
1691       Объявляет — const FSyncGroupPhasePosition LeaderPhasePosition = FindMatchingPhaseTime( GroupContext.State->PreviousLeaderTimelineState, GroupContext.State->PreviousLeaderSyncMarkers, GroupContext.State->PreviousLeaderPhasePosition, LeaderStartTimelineState, GroupLeaderContext.SyncMarkers);
1695       Объявляет — const FMarkerPair PrevMarker(LeaderPhasePosition.PrevMarkerIndex, 0.0f);
1696       Объявляет — const FMarkerPair NextMarker(LeaderPhasePosition.NextMarkerIndex, 0.0f);
1698       Записывает в DesiredTime значение CalculateTimeFromSyncPosition(GroupLeaderContext.SyncMarkers, LeaderStartTimelineState, PrevMarker, NextMarker, LeaderPhasePosition.PositionBetweenMarkers)
1700       Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
1701         Записывает в JoiningMode значение TEXT(" (phase matched join)")
1704     Иначе
1712       Записывает в DesiredTime значение GroupContext.PreviousLeaderTimelineState.GetPositionRatio() * LeaderStartTimelineState.GetDuration()
1714       Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
1715         Записывает в JoiningMode значение TEXT(" (relative matched join)")
1720     Объявляет — const float DeltaTime = (DesiredTime - CurrentTime) / PlayRate;
1721     Вызывает GroupSyncTrait.AdvanceBy(Context, DeltaTime, false)
1724     Вызывает ensure(GroupLeaderContext.TimelineTrait.GetState(Context, LeaderStartTimelineState))
1726   Иначе
1731     Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
1732       Записывает в JoiningMode значение TEXT(" (unmatched join)")
1738 Объявляет — FMarkerPair PrevMarkerStart;
1739 Объявляет — FMarkerPair NextMarkerStart;
1740 Вызывает GetNearestSyncMarkersAt(GroupContext.ValidMarkers, GroupLeaderContext.SyncMarkers, LeaderStartTimelineState, PrevMarkerStart, NextMarkerStart)
1742 Вызывает ValidateLeaderMarkers(LeaderStartTimelineState, GroupLeaderContext.SyncMarkers, PrevMarkerStart, NextMarkerStart)
1745 Записывает в GroupContext.LeaderPhaseStart значение CalculateSyncPosition(GroupLeaderContext.SyncMarkers, LeaderStartTimelineState, PrevMarkerStart, NextMarkerStart)
1748 Записывает в GroupContext.LeaderStartRatio значение LeaderStartTimelineState.GetPositionRatio()
1752 Объявляет — const float DeltaTime = GroupLeader.TraitState.GetDeltaTime();
1753 Вызывает GroupSyncTrait.AdvanceBy(Context, DeltaTime, true)
1756 Объявляет — FTimelineState LeaderEndTimelineState;
1757 Вызывает ensure(GroupLeaderContext.TimelineTrait.GetState(Context, LeaderEndTimelineState))
1759 Записывает в GroupContext.LeaderTimelineState значение LeaderEndTimelineState
1760 Записывает в GroupContext.bIsLeaderPlayingForward значение (DeltaTime * PlayRate) >= 0.0f
1764 Объявляет — const float ElapsedTime = CalculateElapsedTime(LeaderStartTimelineState, LeaderEndTimelineState, GroupContext.bIsLeaderPlayingForward);
1767 Объявляет — FMarkerPair PrevMarkerEnd = PrevMarkerStart;
1768 Объявляет — FMarkerPair NextMarkerEnd = NextMarkerStart;
1769 Вызывает AdvanceAndCollectSyncMarkersPassed( LeaderStartTimelineState, ElapsedTime, GroupContext.bIsLeaderPlayingForward, GroupLeaderContext.SyncMarkers, PrevMarkerEnd, NextMarkerEnd, GroupContext.MarkersPassed)
1773 Вызывает ValidateLeaderMarkers(LeaderEndTimelineState, GroupLeaderContext.SyncMarkers, PrevMarkerEnd, NextMarkerEnd)
1776 Записывает в GroupContext.LeaderPhaseEnd значение CalculateSyncPosition(GroupLeaderContext.SyncMarkers, LeaderEndTimelineState, PrevMarkerEnd, NextMarkerEnd)
1777 Записывает в GroupContext.LeaderEndRatio значение LeaderEndTimelineState.GetPositionRatio()
1779 Ветка препроцессора — #if DO_CHECK
1780   Если (GroupContext.bIsLeaderPlayingForward)
1782     Если (PrevMarkerStart.MarkerIndex == PrevMarkerEnd.MarkerIndex)
1784       Вызывает check(NextMarkerStart.MarkerIndex == NextMarkerEnd.MarkerIndex)
1785       Вызывает check(GroupContext.LeaderPhaseStart.PositionBetweenMarkers <= GroupContext.LeaderPhaseEnd.PositionBetweenMarkers)
1788   Иначе
1790     Если (PrevMarkerStart.MarkerIndex == PrevMarkerEnd.MarkerIndex)
1792       Вызывает check(NextMarkerStart.MarkerIndex == NextMarkerEnd.MarkerIndex)
1793       Вызывает check(GroupContext.LeaderPhaseStart.PositionBetweenMarkers >= GroupContext.LeaderPhaseEnd.PositionBetweenMarkers)
1798 Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
1799   Если (CDebugVarEnableSyncLog.GetValueOnAnyThread())
1801     Объявляет — FString DeltaTimeStr = FString::Printf(TEXT("%s %0.2f"), GroupContext.bIsLeaderPlayingForward ? TEXT("+") : TEXT("-"), DeltaTime * FMath::Abs(PlayRate));
1805     Объявляет — const bool bLooped = GroupContext.bIsLeaderPlayingForward ? (LeaderEndTimelineState.GetPosition() < LeaderStartTimelineState.GetPosition()) : (LeaderStartTimelineState.GetPosition() < LeaderEndTimelineState.GetPosition());
1809     Объявляет — FString PassedMarkers;
1810     Если (!GroupContext.MarkersPassed.IsEmpty())
1812       Объявляет — TArray<FString> MarkersPassed;
1813       Перебор — for (FName MarkerName : GroupContext.MarkersPassed)
1815         Вызывает MarkersPassed.Add(MarkerName.ToString())
1818       Записывает в PassedMarkers значение FString::Printf(TEXT(" (passed [%s])"), *FString::Join(MarkersPassed, TEXT(", ")))
1821     Объявляет — FString JoinedStatus;
1822     Если (GroupLeaderContext.State->bJustJoined)
1824       Записывает в JoinedStatus значение FString::Printf(TEXT(" (joined from %0.2f)"), LeaderStartTimelineState.GetPosition())
1827     Вызывает UE_VLOG_UELOG(Context.GetHostObject(), LogAnimMarkerSync, Verbose, TEXT("[%s] [%p] Leader [Mark] [%0.2f %s -> %0.2f / %0.2f (%3.2f%%)] [%s@%0.2f | %s@%0.2f (%3.2f%%) -> %s@%0.2f | %s@%0.2f (%3.2f%%)] Playing [%s]%s%s%s%s"), *GroupContext.State->GroupName.ToString(), GroupLeader.TraitPtr.GetNodeInstance(), LeaderStartTimelineState.GetPosition(), *DeltaTimeStr, LeaderEndTimelineState.GetPosition(), LeaderEndTimelineState.GetDuration(), LeaderEndTimelineState.GetPositionRatio() * 100.0f, *GroupContext.LeaderPhaseStart.PrevMarkerName.ToString(), GetMarkerPosition(PrevMarkerStart, GroupLeaderContext.SyncMarkers, 0.0f), *GroupContext.LeaderPhaseStart.NextMarkerName.ToString(), GetMarkerPosition(NextMarkerStart, GroupLeaderContext.SyncMarkers, LeaderEndTimelineState.GetDuration()), GroupContext.LeaderPhaseStart.PositionBetweenMarkers * 100.0f, *GroupContext.LeaderPhaseEnd.PrevMarkerName.ToString(), GetMarkerPosition(PrevMarkerEnd, GroupLeaderContext.SyncMarkers, 0.0f), *GroupContext.LeaderPhaseEnd.NextMarkerName.ToString(), GetMarkerPosition(NextMarkerEnd, GroupLeaderContext.SyncMarkers, LeaderEndTimelineState.GetDuration()), GroupContext.LeaderPhaseEnd.PositionBetweenMarkers * 100.0f, *LeaderEndTimelineState.GetDebugName().ToString(), bLooped ? TEXT(" (looped)") : TEXT(""), *PassedMarkers, *JoiningMode, *JoinedStatus)
```

<a id="sym-343505"></a>

## UE::UAF::Private::AdvanceLeader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1852 · function

```
void UE::UAF::Private::AdvanceLeader(FExecutionContext & Context,FSyncGroupContext & GroupContext)
```

AST · строки 1852–1872

```
1854 Объявляет — bool bUseMarkerSyncing = GroupContext.bCanGroupUseMarkerSyncing;
1856 Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
1857   Объявляет — const int32 DebugSyncMode = CDebugVarSyncMode.GetValueOnAnyThread();
1858   Если (DebugSyncMode == 1)
1860     Записывает в bUseMarkerSyncing значение false
1864 Если (bUseMarkerSyncing)
1866   Вызывает AdvanceLeaderMarkerBased(Context, GroupContext)
1868 Иначе
1870   Вызывает AdvanceLeaderTimeBased(Context, GroupContext)
```

<a id="sym-343506"></a>

## UE::UAF::Private::AdvanceFollowerTimeBased

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1874 · function

```
void UE::UAF::Private::AdvanceFollowerTimeBased(FExecutionContext & Context,FSyncGroupContext & GroupContext,FSyncGroupMemberContext & GroupMemberContext)
```

AST · строки 1874–1966

```
1876 Объявляет — TTraitBinding<IGroupSynchronization> GroupSyncTrait;
1878 Объявляет — const FSyncGroupMember& GroupMember = *GroupMemberContext.State;
1880 Объявляет — FTraitStackBinding& MemberTraitStack = GroupMemberContext.TraitStack;
1882 Вызывает Context.BindTo(GroupMember.TraitPtr)
1883 Вызывает ensure(Context.GetStack(GroupMember.TraitPtr, MemberTraitStack))
1884 Вызывает ensure(MemberTraitStack.GetInterface(GroupSyncTrait))
1887 Объявляет — FTimelineState FollowerStartTimelineState;
1888 Вызывает ensure(GroupMemberContext.TimelineTrait.GetState(Context, FollowerStartTimelineState))
1890 Объявляет — const bool bIsPlayingForward = GroupContext.bIsLeaderPlayingForward;
1891 Объявляет — const float PlayRate = FollowerStartTimelineState.GetPlayRate() != 0.0f ? FollowerStartTimelineState.GetPlayRate() : 1.0f;
1893 Если (GroupMemberContext.State->bJustJoined)
1897   Объявляет — const float CurrentTime = FollowerStartTimelineState.GetPosition();
1898   Объявляет — const float DesiredTime = GroupContext.LeaderStartRatio * FollowerStartTimelineState.GetDuration();
1901   Объявляет — const float DeltaTime = (DesiredTime - CurrentTime) / PlayRate;
1902   Вызывает GroupSyncTrait.AdvanceBy(Context, DeltaTime, false)
1905   Вызывает ensure(GroupMemberContext.TimelineTrait.GetState(Context, FollowerStartTimelineState))
1908 Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
1909   Объявляет — bool bLooped = false;
1912 Объявляет — const float PreviousPosition = FollowerStartTimelineState.GetPosition();
1913 Объявляет — float CurrentPosition = GroupContext.LeaderEndRatio * FollowerStartTimelineState.GetDuration();
1915 Если (GroupContext.bIsLeaderPlayingForward)
1917   Если (CurrentPosition < PreviousPosition)
1920     Обновляет CurrentPosition операцией += с FollowerStartTimelineState.GetDuration()
1922     Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
1923       Записывает в bLooped значение true
1927 Иначе
1929   Если (CurrentPosition > PreviousPosition)
1932     Обновляет CurrentPosition операцией -= с FollowerStartTimelineState.GetDuration()
1934     Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
1935       Записывает в bLooped значение true
1941 Объявляет — const float DeltaTime = (CurrentPosition - PreviousPosition) / PlayRate;
1943 Вызывает GroupSyncTrait.AdvanceBy(Context, DeltaTime, true)
1945 Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
1946   Если (CDebugVarEnableSyncLog.GetValueOnAnyThread())
1948     Объявляет — FString DeltaTimeStr = FString::Printf(TEXT("%s %0.2f"), GroupContext.bIsLeaderPlayingForward ? TEXT("+") : TEXT("-"), DeltaTime * FMath::Abs(PlayRate));
1952     Объявляет — FTimelineState FollowerEndTimelineState;
1953     Вызывает ensure(GroupMemberContext.TimelineTrait.GetState(Context, FollowerEndTimelineState))
1955     Вызывает UE_VLOG_UELOG(Context.GetHostObject(), LogAnimMarkerSync, Verbose, TEXT("[%s] [%p] Follow [Time] [%0.2f %s -> %0.2f / %0.2f (%3.2f%%)] Playing [%s]%s"), *GroupContext.State->GroupName.ToString(), GroupMember.TraitPtr.GetNodeInstance(), FollowerStartTimelineState.GetPosition(), *DeltaTimeStr, FollowerEndTimelineState.GetPosition(), FollowerEndTimelineState.GetDuration(), FollowerEndTimelineState.GetPositionRatio() * 100.0f, *FollowerEndTimelineState.GetDebugName().ToString(), bLooped ? TEXT(" (looped)") : TEXT(""))
```

<a id="sym-343507"></a>

## UE::UAF::Private::AdvanceFollowerMarkerBased

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 1968 · function

```
void UE::UAF::Private::AdvanceFollowerMarkerBased(FExecutionContext & Context,FSyncGroupContext & GroupContext,FSyncGroupMemberContext & GroupMemberContext)
```

AST · строки 1968–2184

```
1970 Объявляет — const FSyncGroupMemberContext& GroupLeaderContext = GroupContext.Members[GroupContext.LeaderIndex];
1972 Объявляет — const FSyncGroupMember& GroupMember = *GroupMemberContext.State;
1973 Объявляет — FTraitStackBinding& MemberTraitStack = GroupMemberContext.TraitStack;
1975 Вызывает Context.BindTo(GroupMember.TraitPtr)
1976 Вызывает ensure(Context.GetStack(GroupMember.TraitPtr, MemberTraitStack))
1978 Объявляет — TTraitBinding<IGroupSynchronization> GroupSyncTrait;
1979 Вызывает ensure(MemberTraitStack.GetInterface(GroupSyncTrait))
1982 Объявляет — FTimelineState FollowerStartTimelineState;
1983 Вызывает ensure(GroupMemberContext.TimelineTrait.GetState(Context, FollowerStartTimelineState))
1985 Объявляет — const bool bIsPlayingForward = GroupContext.bIsLeaderPlayingForward;
1986 Объявляет — const float PlayRate = FollowerStartTimelineState.GetPlayRate() != 0.0f ? FollowerStartTimelineState.GetPlayRate() : 1.0f;
1987 Объявляет — const float StartTime = FollowerStartTimelineState.GetPosition();
1989 Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
1990   Объявляет — FString JoiningMode;
1993 Объявляет — const bool bCanMatchPhase = CanMatchPhase( GroupContext.LeaderTimelineState, GroupLeaderContext.SyncMarkers, FollowerStartTimelineState, GroupMemberContext.SyncMarkers);
1997 Если (GroupMemberContext.State->bJustJoined)
1999   Если (GroupMemberContext.State->GroupParameters.bMatchSyncPoint)
2001     Объявляет — float DesiredTime;
2003     Если (bCanMatchPhase)
2010       Объявляет — const FSyncGroupPhasePosition FollowerPhasePosition = FindMatchingPhaseTime( GroupContext.LeaderTimelineState, GroupLeaderContext.SyncMarkers, GroupContext.LeaderPhaseStart, FollowerStartTimelineState, GroupMemberContext.SyncMarkers);
2014       Объявляет — const FMarkerPair PrevMarker(FollowerPhasePosition.PrevMarkerIndex, 0.0f);
2015       Объявляет — const FMarkerPair NextMarker(FollowerPhasePosition.NextMarkerIndex, 0.0f);
2017       Записывает в DesiredTime значение CalculateTimeFromSyncPosition(GroupMemberContext.SyncMarkers, FollowerStartTimelineState, PrevMarker, NextMarker, FollowerPhasePosition.PositionBetweenMarkers)
2019       Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2020         Записывает в JoiningMode значение TEXT(" (phase matched join)")
2023     Иначе
2031       Объявляет — const float CurrentTime = FollowerStartTimelineState.GetPosition();
2032       Записывает в DesiredTime значение GroupContext.LeaderStartRatio * FollowerStartTimelineState.GetDuration()
2034       Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2035         Записывает в JoiningMode значение TEXT(" (relative matched join)")
2040     Записывает в FollowerStartTimelineState значение FollowerStartTimelineState.WithPosition(DesiredTime)
2042   Иначе
2047     Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2048       Записывает в JoiningMode значение TEXT(" (unmatched join)")
2053 Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2054   Объявляет — const float MarkerSearchTime = FollowerStartTimelineState.GetPosition();
2058 Объявляет — FMarkerPair PrevMarkerStart;
2059 Объявляет — FMarkerPair NextMarkerStart;
2060 Вызывает GetNearestMatchingBoundarySyncMarkers( GroupContext.LeaderPhaseStart, GroupMemberContext.SyncMarkers, FollowerStartTimelineState, PrevMarkerStart, NextMarkerStart)
2065 Объявляет — FMarkerPair PrevMarkerSanitized = PrevMarkerStart;
2066 Объявляет — FMarkerPair NextMarkerSanitized = NextMarkerStart;
2067 Объявляет — bool bHadInvalidMarkers = SanitizeFollowerMarkers( GroupContext.LeaderPhaseStart, GroupMemberContext.SyncMarkers, bIsPlayingForward, FollowerStartTimelineState.IsLooping(), PrevMarkerSanitized, NextMarkerSanitized);
2072 Если (GroupMemberContext.State->bJustJoined)
2079   Объявляет — const float CurrentTime = StartTime;
2080   Объявляет — const float DesiredTime = CalculateTimeFromSyncPosition( GroupMemberContext.SyncMarkers, FollowerStartTimelineState, PrevMarkerSanitized, NextMarkerSanitized, GroupContext.LeaderPhaseStart.PositionBetweenMarkers);
2085   Объявляет — const float DeltaTime = (DesiredTime - CurrentTime) / PlayRate;
2086   Вызывает GroupSyncTrait.AdvanceBy(Context, DeltaTime, false)
2089   Вызывает ensure(GroupMemberContext.TimelineTrait.GetState(Context, FollowerStartTimelineState))
2092 Объявляет — const float CurrentTime = FollowerStartTimelineState.GetPosition();
2094 Объявляет — FMarkerPair PrevMarkerEnd = PrevMarkerSanitized;
2095 Объявляет — FMarkerPair NextMarkerEnd = NextMarkerSanitized;
2096 Объявляет — float DesiredTime = AdvanceSyncMarkersPassed( FollowerStartTimelineState, bIsPlayingForward, GroupContext.LeaderPhaseEnd, GroupMemberContext.SyncMarkers, GroupContext.MarkersPassed, PrevMarkerEnd, NextMarkerEnd);
2100 Если (bIsPlayingForward)
2102   Если (DesiredTime < CurrentTime)
2106     Обновляет DesiredTime операцией += с FollowerStartTimelineState.GetDuration()
2109 Иначе
2111   Если (DesiredTime > CurrentTime)
2115     Обновляет DesiredTime операцией -= с FollowerStartTimelineState.GetDuration()
2120 Объявляет — const float DeltaTime = (DesiredTime - CurrentTime) / PlayRate;
2121 Вызывает GroupSyncTrait.AdvanceBy(Context, DeltaTime, true)
2123 Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2124   Если (CDebugVarEnableSyncLog.GetValueOnAnyThread())
2126     Объявляет — FString DeltaTimeStr = FString::Printf(TEXT("%s %0.2f"), GroupContext.bIsLeaderPlayingForward ? TEXT("+") : TEXT("-"), DeltaTime * FMath::Abs(PlayRate));
2130     Объявляет — FTimelineState FollowerEndTimelineState;
2131     Вызывает ensure(GroupMemberContext.TimelineTrait.GetState(Context, FollowerEndTimelineState))
2133     Объявляет — const bool bLooped = GroupContext.bIsLeaderPlayingForward ? (FollowerEndTimelineState.GetPosition() < FollowerStartTimelineState.GetPosition()) : (FollowerStartTimelineState.GetPosition() < FollowerEndTimelineState.GetPosition());
2137     Объявляет — const bool bUnexpectedDeltaTime = DeltaTime < 0.0f || DeltaTime > 0.3f;
2139     Объявляет — FString SanitizedResult;
2140     Если (bHadInvalidMarkers)
2142       Записывает в SanitizedResult значение FString::Printf(TEXT(" (fixed invalid markers [%s@%d | %s@%d] -> [%s@%d | %s@%d])"), *GetMarkerName(PrevMarkerStart, GroupMemberContext.SyncMarkers).ToString(), PrevMarkerStart.MarkerIndex, *GetMarkerName(NextMarkerStart, GroupMemberContext.SyncMarkers).ToString(), NextMarkerStart.MarkerIndex, *GetMarkerName(PrevMarkerSanitized, GroupMemberContext.SyncMarkers).ToString(), PrevMarkerSanitized.MarkerIndex, *GetMarkerName(NextMarkerSanitized, GroupMemberContext.SyncMarkers).ToString(), NextMarkerSanitized.MarkerIndex)
2153     Объявляет — FString JoinedStatus;
2154     Если (GroupMemberContext.State->bJustJoined)
2156       Записывает в JoinedStatus значение FString::Printf(TEXT(" (joined from %0.2f)"), MarkerSearchTime)
2159     Вызывает UE_VLOG_UELOG(Context.GetHostObject(), LogAnimMarkerSync, Verbose, TEXT("[%s] [%p] Follow [Mark] [%0.2f %s -> %0.2f / %0.2f (%3.2f%%)] [%s@%0.2f | %s@%0.2f (%3.2f%%) -> %s@%0.2f | %s@%0.2f (%3.2f%%)] Playing [%s]%s%s%s%s%s"), *GroupContext.State->GroupName.ToString(), GroupMember.TraitPtr.GetNodeInstance(), CurrentTime, *DeltaTimeStr, FollowerEndTimelineState.GetPosition(), FollowerEndTimelineState.GetDuration(), FollowerEndTimelineState.GetPositionRatio() * 100.0f, *GetMarkerName(PrevMarkerStart, GroupMemberContext.SyncMarkers).ToString(), GetMarkerPosition(PrevMarkerStart, GroupMemberContext.SyncMarkers, 0.0f), *GetMarkerName(NextMarkerStart, GroupMemberContext.SyncMarkers).ToString(), GetMarkerPosition(NextMarkerStart, GroupMemberContext.SyncMarkers, FollowerEndTimelineState.GetDuration()), GroupContext.LeaderPhaseStart.PositionBetweenMarkers * 100.0f, *GetMarkerName(PrevMarkerEnd, GroupMemberContext.SyncMarkers).ToString(), GetMarkerPosition(PrevMarkerEnd, GroupMemberContext.SyncMarkers, 0.0f), *GetMarkerName(NextMarkerEnd, GroupMemberContext.SyncMarkers).ToString(), GetMarkerPosition(NextMarkerEnd, GroupMemberContext.SyncMarkers, FollowerEndTimelineState.GetDuration()), GroupContext.LeaderPhaseEnd.PositionBetweenMarkers * 100.0f, *FollowerEndTimelineState.GetDebugName().ToString(), bLooped ? TEXT(" (looped)") : TEXT(""), bUnexpectedDeltaTime ? TEXT(" (unusual delta time)") : TEXT(""), bHadInvalidMarkers ? *SanitizedResult : TEXT(""), *JoiningMode, *JoinedStatus)
```

<a id="sym-343508"></a>

## UE::UAF::Private::AdvanceFollowerUngrouped

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2186 · function

```
void UE::UAF::Private::AdvanceFollowerUngrouped(FExecutionContext & Context,FSyncGroupContext & GroupContext,FSyncGroupMemberContext & GroupMemberContext)
```

AST · строки 2186–2226

```
2188 Объявляет — const FSyncGroupMember& GroupMember = *GroupMemberContext.State;
2190 Объявляет — FTraitStackBinding& MemberTraitStack = GroupMemberContext.TraitStack;
2192 Вызывает Context.BindTo(GroupMember.TraitPtr)
2193 Вызывает ensure(Context.GetStack(GroupMember.TraitPtr, MemberTraitStack))
2195 Объявляет — TTraitBinding<IGroupSynchronization> GroupSyncTrait;
2196 Вызывает ensure(MemberTraitStack.GetInterface(GroupSyncTrait))
2198 Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2199   Объявляет — FTimelineState FollowerStartTimelineState;
2200   Вызывает ensure(GroupMemberContext.TimelineTrait.GetState(Context, FollowerStartTimelineState))
2203 Объявляет — const float DeltaTime = GroupMember.TraitState.GetDeltaTime();
2204 Вызывает GroupSyncTrait.AdvanceBy(Context, DeltaTime, true)
2206 Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2207   Если (CDebugVarEnableSyncLog.GetValueOnAnyThread())
2209     Объявляет — FString DeltaTimeStr = FString::Printf(TEXT("%s %0.2f"), GroupContext.bIsLeaderPlayingForward ? TEXT("+") : TEXT("-"), DeltaTime * FMath::Abs(FollowerStartTimelineState.GetPlayRate()));
2213     Объявляет — FTimelineState FollowerEndTimelineState;
2214     Вызывает ensure(GroupMemberContext.TimelineTrait.GetState(Context, FollowerEndTimelineState))
2216     Вызывает UE_VLOG_UELOG(Context.GetHostObject(), LogAnimMarkerSync, Verbose, TEXT("[%s] [%p] Follow [Solo] [%0.2f %s -> %0.2f / %0.2f (%3.2f%%)] Playing [%s]"), *GroupContext.State->GroupName.ToString(), GroupMember.TraitPtr.GetNodeInstance(), FollowerStartTimelineState.GetPosition(), *DeltaTimeStr, FollowerEndTimelineState.GetPosition(), FollowerEndTimelineState.GetDuration(), FollowerEndTimelineState.GetPositionRatio() * 100.0f, *FollowerEndTimelineState.GetDebugName().ToString())
```

<a id="sym-343509"></a>

## UE::UAF::Private::AdvanceFollowers

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2228 · function

```
void UE::UAF::Private::AdvanceFollowers(FExecutionContext & Context,FSyncGroupContext & GroupContext)
```

AST · строки 2228–2279

```
2230 Объявляет — const int32 NumMembers = GroupContext.Members.Num();
2231 Если (NumMembers == 1)
2233   Завершает вызов без значения
2236 Объявляет — const int32 LeaderIndex = GroupContext.LeaderIndex;
2239 Цикл — for (int32 MemberIndex = 0; MemberIndex < NumMembers; ++MemberIndex)
2241   Если (MemberIndex == LeaderIndex)
2243     Переходит к следующей итерации — continue;
2246   Объявляет — FSyncGroupMemberContext& GroupMemberContext = GroupContext.Members[MemberIndex];
2247   Объявляет — const FSyncGroupMember& GroupMember = *GroupMemberContext.State;
2249   Объявляет — bool bUseMarkerSyncing = GroupMemberContext.bUseMarkerSyncing;
2250   Объявляет — EAnimGroupSynchronizationRole GroupRole = GroupMember.GroupParameters.GroupRole;
2252   Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2253     Объявляет — const int32 DebugSyncMode = CDebugVarSyncMode.GetValueOnAnyThread();
2254     Если (DebugSyncMode == 1)
2256       Записывает в bUseMarkerSyncing значение false
2258     Иначе
2258       Если (DebugSyncMode == 2)
2260         Записывает в GroupRole значение EAnimGroupSynchronizationRole::ExclusiveAlwaysLeader
2264   Если (GroupRole == EAnimGroupSynchronizationRole::ExclusiveAlwaysLeader)
2268     Вызывает AdvanceFollowerUngrouped(Context, GroupContext, GroupMemberContext)
2270   Иначе
2270     Если (bUseMarkerSyncing)
2272       Вызывает AdvanceFollowerMarkerBased(Context, GroupContext, GroupMemberContext)
2274     Иначе
2276       Вызывает AdvanceFollowerTimeBased(Context, GroupContext, GroupMemberContext)
```

<a id="sym-343510"></a>

## UE::UAF::Private::GetHostObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2281 · function

```
UObject * UE::UAF::Private::GetHostObject(const FWeakTraitPtr & TraitPtr)
```

AST · строки 2281–2285

```
2283 Объявляет — const FAnimNextModuleInstance* ModuleInstance = TraitPtr.GetNodeInstance()->GetOwner().GetRootGraphInstance()->GetModuleInstance();
2284 Возвращает ModuleInstance != nullptr ? ModuleInstance->GetObject() : nullptr
```

<a id="sym-343511"></a>

## FSyncGroupGraphInstanceComponent::FSyncGroupGraphInstanceComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2290 · prototype

```
FSyncGroupGraphInstanceComponent::FSyncGroupGraphInstanceComponent()
```

Явное объявление · строки 2290–2290

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-343512"></a>

## FSyncGroupGraphInstanceComponent::FSyncGroupGraphInstanceComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2291 · prototype

```
FSyncGroupGraphInstanceComponent::FSyncGroupGraphInstanceComponent(FSyncGroupGraphInstanceComponent &&)
```

Явное объявление · строки 2291–2291

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-343513"></a>

## FSyncGroupGraphInstanceComponent::FSyncGroupGraphInstanceComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2292 · prototype

```
FSyncGroupGraphInstanceComponent::FSyncGroupGraphInstanceComponent(const FSyncGroupGraphInstanceComponent &)
```

Явное объявление · строки 2292–2292

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-343514"></a>

## FSyncGroupGraphInstanceComponent::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2293 · prototype

```
FSyncGroupGraphInstanceComponent & FSyncGroupGraphInstanceComponent::operator =(const FSyncGroupGraphInstanceComponent &)
```

Явное объявление · строки 2293–2293

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-343515"></a>

## FSyncGroupGraphInstanceComponent::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2294 · prototype

```
FSyncGroupGraphInstanceComponent & FSyncGroupGraphInstanceComponent::operator =(FSyncGroupGraphInstanceComponent &&)
```

Явное объявление · строки 2294–2294

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-343516"></a>

## FSyncGroupGraphInstanceComponent::~FSyncGroupGraphInstanceComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2296 · function

```
FSyncGroupGraphInstanceComponent::~FSyncGroupGraphInstanceComponent()
```

AST · строки 2296–2314

```
2298 Объявляет — using namespace UE::UAF;
2301 Вызывает check(UsedUniqueGroupNames.IsEmpty())
2303 Объявляет — Private::FSyncGroupUniqueName* Entry = FirstFreeUniqueGroupName;
2304 Цикл с условием — while (Entry != nullptr)
2306   Объявляет — Private::FSyncGroupUniqueName* NextEntry = Entry->NextFreeEntry;
2308   Операция — delete Entry
2310   Записывает в Entry значение NextEntry
2313 Записывает в FirstFreeUniqueGroupName значение nullptr
```

<a id="sym-343517"></a>

## FSyncGroupGraphInstanceComponent::RegisterWithGroup

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2316 · function

```
void FSyncGroupGraphInstanceComponent::RegisterWithGroup(const UE::UAF::FSyncGroupParameters & GroupParameters,const UE::UAF::FWeakTraitPtr & TraitPtr,const UE::UAF::FTraitUpdateState & TraitState)
```

AST · строки 2316–2360

```
2318 Объявляет — using namespace UE::UAF::Private;
2320 Если (!ensure(TraitPtr.IsValid()))
2322   Завершает вызов без значения
2325 Объявляет — const int32 GroupIndex = SyncGroupMap.FindOrAdd(GroupParameters.GroupName, SyncGroups.Num());
2326 Объявляет — FSyncGroupState& GroupState = GroupIndex == SyncGroups.Num() ? SyncGroups.AddDefaulted_GetRef() : SyncGroups[GroupIndex];
2327 Записывает в GroupState.GroupName значение GroupParameters.GroupName
2328 Записывает в GroupState.bIsActive значение true
2330 Объявляет — bool bIsMemberNew = true;
2331 Перебор — for (FSyncGroupMember& GroupMember : GroupState.Members)
2333   Если (GroupMember.TraitPtr == TraitPtr)
2335     Записывает в bIsMemberNew значение false
2336     Вызывает check(!GroupMember.bIsActive)
2338     Записывает в GroupMember.TraitState значение TraitState
2339     Записывает в GroupMember.GroupParameters значение GroupParameters
2340     Записывает в GroupMember.bIsActive значение true
2341     Выходит из ближайшего цикла или switch — break;
2345 Если (bIsMemberNew)
2347   Вызывает GroupState.Members.Add(FSyncGroupMember{ TraitState, UE::UAF::FTraitPtr(TraitPtr), GroupParameters, true, true })
2349   Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2350     Если (CDebugVarEnableSyncLog.GetValueOnAnyThread())
2352       Вызывает UE_VLOG_UELOG(GetHostObject(TraitPtr), LogAnimMarkerSync, Verbose, TEXT("[%s] [%p] %s"), *GroupParameters.GroupName.ToString(), TraitPtr.GetNodeInstance(), GroupState.Members.Num() == 1 ? TEXT("Created") : TEXT("Joined"))
```

<a id="sym-343518"></a>

## FSyncGroupGraphInstanceComponent::CreateUniqueGroupName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2362 · function

```
FName FSyncGroupGraphInstanceComponent::CreateUniqueGroupName()
```

AST · строки 2362–2396

```
2364 Объявляет — using namespace UE::UAF;
2373 Объявляет — Private::FSyncGroupUniqueName* Entry;
2375 Если (FirstFreeUniqueGroupName != nullptr)
2378   Записывает в Entry значение FirstFreeUniqueGroupName
2379   Записывает в FirstFreeUniqueGroupName значение Entry->NextFreeEntry
2381 Иначе
2384   Объявляет — FName UniqueGroupName = FName(Private::NAME_UniqueGroupNamePrefix, UniqueGroupNameCounter);
2385   Операция — UniqueGroupNameCounter++
2387   Записывает в Entry значение new Private::FSyncGroupUniqueName()
2388   Записывает в Entry->GroupName значение UniqueGroupName
2391 Записывает в Entry->NextFreeEntry значение nullptr
2393 Вызывает UsedUniqueGroupNames.Add(Entry->GroupName, Entry)
2395 Возвращает Entry->GroupName
```

<a id="sym-343519"></a>

## FSyncGroupGraphInstanceComponent::ReleaseUniqueGroupName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2398 · function

```
void FSyncGroupGraphInstanceComponent::ReleaseUniqueGroupName(FName GroupName)
```

AST · строки 2398–2432

```
2400 Объявляет — using namespace UE::UAF::Private;
2402 Объявляет — FSyncGroupUniqueName* Entry = nullptr;
2403 Если (ensure(UsedUniqueGroupNames.RemoveAndCopyValue(GroupName, Entry)))
2405   Записывает в Entry->NextFreeEntry значение FirstFreeUniqueGroupName
2406   Записывает в FirstFreeUniqueGroupName значение Entry
2409 Если (const int32* GroupIndex = SyncGroupMap.Find(GroupName))
2411   Объявляет — FSyncGroupState& GroupState = SyncGroups[*GroupIndex];
2413   Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2414     Если (CDebugVarEnableSyncLog.GetValueOnAnyThread())
2416       Цикл — for (int32 GroupMemberIndex = GroupState.Members.Num() - 1; GroupMemberIndex >= 0; GroupMemberIndex--)
2418         Объявляет — const FSyncGroupMember& GroupMember = GroupState.Members[GroupMemberIndex];
2420         Вызывает UE_VLOG_UELOG(GetHostObject(GroupMember.TraitPtr), LogAnimMarkerSync, Verbose, TEXT("[%s] [%p] Left"), *GroupState.GroupName.ToString(), GroupMember.TraitPtr.GetNodeInstance())
2430   Вызывает GroupState.Members.Reset()
```

<a id="sym-343520"></a>

## FSyncGroupGraphInstanceComponent::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2434 · function

```
void FSyncGroupGraphInstanceComponent::PreUpdate(UE::UAF::FExecutionContext & Context)
```

AST · строки 2434–2449

```
2436 Объявляет — using namespace UE::UAF::Private;
2438 Перебор — for (FSyncGroupState& GroupState : SyncGroups)
2440   Перебор — for (FSyncGroupMember& GroupMember : GroupState.Members)
2442     Записывает в GroupMember.bIsActive значение false
2443     Записывает в GroupMember.bJustJoined значение false
2446   Записывает в GroupState.bIsActive значение false
2447   Записывает в GroupState.bJustFormed значение GroupState.Members.IsEmpty()
```

<a id="sym-343521"></a>

## FSyncGroupGraphInstanceComponent::PostUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.cpp, строка 2451 · function

```
void FSyncGroupGraphInstanceComponent::PostUpdate(UE::UAF::FExecutionContext & Context)
```

AST · строки 2451–2584

```
2453 Объявляет — using namespace UE::UAF::Private;
2456 Объявляет — int32 MaxNumMembers = 0;
2458 Объявляет — bool bRebuildGroupIndexMap = false;
2459 Цикл — for (int32 SyncGroupIndex = SyncGroups.Num() - 1; SyncGroupIndex >= 0; --SyncGroupIndex)
2461   Объявляет — FSyncGroupState& GroupState = SyncGroups[SyncGroupIndex];
2463   Если (GroupState.bIsActive)
2466     Объявляет — bool bHasOldActiveMember = false;
2468     Цикл — for (int32 GroupMemberIndex = GroupState.Members.Num() - 1; GroupMemberIndex >= 0; GroupMemberIndex--)
2470       Объявляет — FSyncGroupMember& GroupMember = GroupState.Members[GroupMemberIndex];
2471       Если (!GroupMember.bIsActive)
2473         Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2474           Если (CDebugVarEnableSyncLog.GetValueOnAnyThread())
2476             Вызывает UE_VLOG_UELOG(Context.GetHostObject(), LogAnimMarkerSync, Verbose, TEXT("[%s] [%p] Left"), *GroupState.GroupName.ToString(), GroupMember.TraitPtr.GetNodeInstance())
2484         Вызывает GroupState.Members.RemoveAtSwap(GroupMemberIndex, EAllowShrinking::No)
2486       Иначе
2486         Если (!GroupMember.bJustJoined)
2488           Записывает в bHasOldActiveMember значение true
2494     Если (!bHasOldActiveMember && !GroupState.Members.IsEmpty() && !GroupState.bJustFormed)
2496       Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2497         Если (CDebugVarEnableSyncLog.GetValueOnAnyThread())
2499           Вызывает UE_VLOG_UELOG(Context.GetHostObject(), LogAnimMarkerSync, Verbose, TEXT("[%s] Refreshed"), *GroupState.GroupName.ToString())
2505       Записывает в GroupState.bJustFormed значение true
2508     Записывает в MaxNumMembers значение FMath::Max<uint32>(MaxNumMembers, GroupState.Members.Num())
2510   Иначе
2512     Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2513       Если (CDebugVarEnableSyncLog.GetValueOnAnyThread())
2515         Цикл — for (int32 GroupMemberIndex = GroupState.Members.Num() - 1; GroupMemberIndex >= 0; GroupMemberIndex--)
2517           Объявляет — const FSyncGroupMember& GroupMember = GroupState.Members[GroupMemberIndex];
2519           Вызывает UE_VLOG_UELOG(Context.GetHostObject(), LogAnimMarkerSync, Verbose, TEXT("[%s] [%p] Left"), *GroupState.GroupName.ToString(), GroupMember.TraitPtr.GetNodeInstance())
2525         Вызывает UE_VLOG_UELOG(Context.GetHostObject(), LogAnimMarkerSync, Verbose, TEXT("[%s] Released"), *GroupState.GroupName.ToString())
2532     Вызывает SyncGroups.RemoveAtSwap(SyncGroupIndex, EAllowShrinking::No)
2533     Записывает в bRebuildGroupIndexMap значение true
2537 Если (bRebuildGroupIndexMap)
2540   Вызывает SyncGroupMap.Reset()
2542   Объявляет — const int32 NumSyncGroups = SyncGroups.Num();
2543   Цикл — for (int32 SyncGroupIndex = 0; SyncGroupIndex < NumSyncGroups; ++SyncGroupIndex)
2545     Объявляет — const FSyncGroupState& GroupState = SyncGroups[SyncGroupIndex];
2546     Вызывает SyncGroupMap.Add(GroupState.GroupName, SyncGroupIndex)
2551 Объявляет — TArray<FSyncGroupMemberContext, TMemStackAllocator<>> MemberContexts;
2552 Вызывает MemberContexts.AddDefaulted(MaxNumMembers)
2554 Объявляет — FSyncGroupContext GroupContext;
2557 Перебор — for (FSyncGroupState& GroupState : SyncGroups)
2560   Вызывает InitGroup(GroupState, MemberContexts, GroupContext)
2563   Вызывает FindLeaderIndex(Context, GroupContext)
2567   Вызывает BuildGroupState(Context, GroupContext)
2570   Вызывает AdvanceLeader(Context, GroupContext)
2573   Вызывает AdvanceFollowers(Context, GroupContext)
2576   Записывает в GroupState.PreviousLeaderTimelineState значение GroupContext.LeaderTimelineState
2577   Записывает в GroupState.PreviousLeaderSyncMarkers значение GroupContext.Members[GroupContext.LeaderIndex].SyncMarkers
2578   Записывает в GroupState.PreviousLeaderPhasePosition значение GroupContext.LeaderPhaseEnd
2580   Ветка препроцессора — #if UE_DEBUG_SYNC_GROUPS
2581     Записывает в GroupState.PreviousLeaderIndex значение GroupContext.LeaderIndex
```

<a id="sym-343522"></a>

## FSyncGroupGraphInstanceComponent::FSyncGroupGraphInstanceComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.h, строка 34 · prototype

```
DECLARE_UAF_ASSET_INSTANCE_COMPONENT () FSyncGroupGraphInstanceComponent::FSyncGroupGraphInstanceComponent()
```

Комментарий исходника

```
Defaulted constructors/copy-operators in cpp so fwd decls of members can work
```

<a id="sym-343523"></a>

## FSyncGroupGraphInstanceComponent::FSyncGroupGraphInstanceComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.h, строка 35 · prototype

```
FSyncGroupGraphInstanceComponent::FSyncGroupGraphInstanceComponent(FSyncGroupGraphInstanceComponent &&)
```

[Разбор связанной реализации](symbols-0344.md#sym-343512)

<a id="sym-343524"></a>

## FSyncGroupGraphInstanceComponent::FSyncGroupGraphInstanceComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.h, строка 36 · prototype

```
FSyncGroupGraphInstanceComponent::FSyncGroupGraphInstanceComponent(const FSyncGroupGraphInstanceComponent &)
```

[Разбор связанной реализации](symbols-0344.md#sym-343513)

<a id="sym-343525"></a>

## FSyncGroupGraphInstanceComponent::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.h, строка 37 · prototype

```
FSyncGroupGraphInstanceComponent & FSyncGroupGraphInstanceComponent::operator =(const FSyncGroupGraphInstanceComponent &)
```

[Разбор связанной реализации](symbols-0344.md#sym-343514)

<a id="sym-343526"></a>

## FSyncGroupGraphInstanceComponent::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.h, строка 38 · prototype

```
FSyncGroupGraphInstanceComponent & FSyncGroupGraphInstanceComponent::operator =(FSyncGroupGraphInstanceComponent &&)
```

[Разбор связанной реализации](symbols-0344.md#sym-343515)

<a id="sym-343527"></a>

## FSyncGroupGraphInstanceComponent::~FSyncGroupGraphInstanceComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.h, строка 40 · prototype

```
FSyncGroupGraphInstanceComponent::~FSyncGroupGraphInstanceComponent()
```

[Разбор связанной реализации](symbols-0344.md#sym-343516)

<a id="sym-343528"></a>

## FSyncGroupGraphInstanceComponent::RegisterWithGroup

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.h, строка 43 · prototype

```
void FSyncGroupGraphInstanceComponent::RegisterWithGroup(const UE::UAF::FSyncGroupParameters & GroupParameters,const UE::UAF::FWeakTraitPtr & TraitPtr,const UE::UAF::FTraitUpdateState & TraitState)
```

[Разбор связанной реализации](symbols-0344.md#sym-343517)

Комментарий исходника

```
Registers the specified trait with group based synchronization
```

<a id="sym-343529"></a>

## FSyncGroupGraphInstanceComponent::CreateUniqueGroupName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.h, строка 47 · prototype

```
FName FSyncGroupGraphInstanceComponent::CreateUniqueGroupName()
```

[Разбор связанной реализации](symbols-0344.md#sym-343518)

Комментарий исходника

```
Create a unique group name suitable for spawned sub-graphs to self-synchronize
Unique group names are a limited resource, when no longed needed they must be released
```

<a id="sym-343530"></a>

## FSyncGroupGraphInstanceComponent::ReleaseUniqueGroupName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.h, строка 51 · prototype

```
void FSyncGroupGraphInstanceComponent::ReleaseUniqueGroupName(FName GroupName)
```

[Разбор связанной реализации](symbols-0344.md#sym-343519)

Комментарий исходника

```
Releases a unique group name that is no longer needed. It will be recycled the
next time one is needed
```

<a id="sym-343531"></a>

## FSyncGroupGraphInstanceComponent::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.h, строка 54 · prototype

```
void FSyncGroupGraphInstanceComponent::PreUpdate(UE::UAF::FExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0344.md#sym-343520)

Комментарий исходника

```
FGraphInstanceComponent impl
```

<a id="sym-343532"></a>

## FSyncGroupGraphInstanceComponent::PostUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/SyncGroup_GraphInstanceComponent.h, строка 55 · prototype

```
void FSyncGroupGraphInstanceComponent::PostUpdate(UE::UAF::FExecutionContext & Context)
```

[Разбор связанной реализации](symbols-0344.md#sym-343521)

<a id="sym-343533"></a>

## FUAFAnimGraphInitializerComponent::FUAFAnimGraphInitializerComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/UAFAnimGraphInitializerComponent.h, строка 23 · prototype

```
DECLARE_UAF_ASSET_INSTANCE_COMPONENT () FUAFAnimGraphInitializerComponent::FUAFAnimGraphInitializerComponent()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-343534"></a>

## FUAFAnimGraphInitializerComponent::FUAFAnimGraphInitializerComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/UAFAnimGraphInitializerComponent.h, строка 24 · function

```
FUAFAnimGraphInitializerComponent::FUAFAnimGraphInitializerComponent(FAnimNextFactoryParams && InFactoryParams)
```

AST · строки 24–26

```
25 Инициализирует — : FactoryParams(MoveTemp(InFactoryParams))
26 Пустое тело функции.
```

<a id="sym-343535"></a>

## UE::UAF::TraceGraphInstances

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/UAFAnimGraphTrace.cpp, строка 28 · function

```
void UE::UAF::TraceGraphInstances(const FAnimNextGraphInstance & RootGraph)
```

AST · строки 28–72

```
30 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(UAFChannel);
31 Если (!bChannelEnabled)
33   Завершает вызов без значения
36 Объявляет — UObject* OuterObject = RootGraph.GetModuleInstance() ? RootGraph.GetModuleInstance()->GetObject() : nullptr;
38 Объявляет — FExecutionContext ExecutionContext;
39 Объявляет — TArray<FWeakTraitPtr, TInlineAllocator<8, TMemStackAllocator<>>> Traits;
40 Объявляет — TSet<uint64> TracedInstances;
42 Объявляет — FMemStack& MemStack = FMemStack::Get();
43 Объявляет — FMemMark Mark(MemStack);
45 Вызывает ExecutionContext.BindTo(RootGraph.GetGraphRootPtr())
47 Вызывает Traits.Push(RootGraph.GetGraphRootPtr())
49 Объявляет — TTraitBinding<IHierarchy> HierarchyTrait;
51 Цикл с условием — while (!Traits.IsEmpty())
53   Объявляет — FWeakTraitPtr Trait = Traits.Pop();
54   Если (Trait.IsValid())
56     Объявляет — FAnimNextGraphInstance& Graph = Trait.GetNodeInstance()->GetOwner();
57     Если (!TracedInstances.Contains(Graph.GetUniqueId()))
59       Вызывает TRACE_UAF_VARIABLES(&Graph, Graph.GetModuleInstance() ? Graph.GetModuleInstance()->GetObject() : nullptr)
60       Вызывает TracedInstances.Add(Graph.GetUniqueId())
63     Объявляет — FTraitStackBinding TraitStack;
64     Вызывает ExecutionContext.GetStack(Trait, TraitStack)
66     Если (TraitStack.GetInterface(HierarchyTrait))
68       Вызывает IHierarchy::GetStackChildren(ExecutionContext, TraitStack, Traits)
```

<a id="sym-343536"></a>

## UE::UAF::TraceEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/UAFAnimGraphTrace.cpp, строка 74 · function

```
void UE::UAF::TraceEvaluationProgram(const FEvaluationProgram & Program,const FAnimNextGraphInstance & RootGraph)
```

AST · строки 74–87

```
76 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(UAFChannel);
77 Если (!bChannelEnabled)
79   Завершает вызов без значения
82 Объявляет — uint64 OuterObjectId = 0;
83 Если (FAnimNextModuleInstance* ModuleInstance = RootGraph.GetModuleInstance())
85   Вызывает TraceEvaluationProgram(Program, RootGraph, ModuleInstance->GetObject())
```

<a id="sym-343537"></a>

## UE::UAF::TraceEvaluationProgram

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/UAFAnimGraphTrace.cpp, строка 89 · function

```
void UE::UAF::TraceEvaluationProgram(const FEvaluationProgram & Program,const FUAFAssetInstance & RootGraph,const UObject * OuterObject)
```

AST · строки 89–115

```
91 Объявляет — uint64 InstanceId = RootGraph.GetUniqueId();
93 Объявляет — double RecordingTime = 0;
94 Если (OuterObject)
96   Записывает в RecordingTime значение FObjectTrace::GetWorldElapsedTime(OuterObject->GetWorld())
99 Объявляет — uint64 HostId = RootGraph.GetHost() ? RootGraph.GetHost()->GetUniqueId() : FObjectTrace::GetObjectId(OuterObject);
101 Объявляет — TArray<uint8> ArchiveData;
102 Объявляет — FMemoryWriter WriterArchive(ArchiveData);
103 Объявляет — FObjectAsTraceIdProxyArchive Archive(WriterArchive);
105 Объявляет — static const FSerializableEvaluationProgram Defaults;
106 Объявляет — FSerializableEvaluationProgram SerializableProgram(Program);
107 Вызывает FSerializableEvaluationProgram::StaticStruct()->SerializeItem(Archive, &SerializableProgram, &Defaults)
109 Операция — UE_TRACE_LOG(UAFAnimGraph, EvaluationProgram, UAFChannel) << EvaluationProgram.Cycle(FPlatformTime::Cycles64()) << EvaluationProgram.OuterObjectId(HostId) << EvaluationProgram.RecordingTime(RecordingTime) << EvaluationProgram.InstanceId(InstanceId) << EvaluationProgram.ProgramData(ArchiveData.GetData(), ArchiveData.Num())
```

<a id="sym-343538"></a>

## FUAFGraphInstanceComponent::GetGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/UAFGraphInstanceComponent.cpp, строка 8 · function

```
FAnimNextGraphInstance & FUAFGraphInstanceComponent::GetGraphInstance()
```

Границы Ctags · строки 8–11

```
10 Возвращает static_cast<FAnimNextGraphInstance&>(*Instance)
```

<a id="sym-343539"></a>

## FUAFGraphInstanceComponent::GetGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/UAFGraphInstanceComponent.cpp, строка 13 · function

```
const FAnimNextGraphInstance & FUAFGraphInstanceComponent::GetGraphInstance() const
```

Границы Ctags · строки 13–16

```
15 Возвращает static_cast<const FAnimNextGraphInstance&>(*Instance)
```

<a id="sym-343540"></a>

## UE::UAF::FVirtualValueBundle_ExternalGraph::GetAnimGraphReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/VirtualValueBundle_ExternalGraph.cpp, строка 8 · function

```
const FWeakAnimGraphReference * UE::UAF::FVirtualValueBundle_ExternalGraph::GetAnimGraphReference() const
```

Применяет унарный оператор & к WeakGraphReference и возвращает результат.

AST · строки 8–11

```
10 Возвращает &WeakGraphReference
```

<a id="sym-343541"></a>

## UE::UAF::FVirtualValueBundle_InlineGraph::GetInlineGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/VirtualValueBundle_InlineGraph.cpp, строка 8 · function

```
const FTraitPtr * UE::UAF::FVirtualValueBundle_InlineGraph::GetInlineGraph() const
```

Применяет унарный оператор & к TraitPtr и возвращает результат.

AST · строки 8–11

```
10 Возвращает &TraitPtr
```

<a id="sym-343542"></a>

## UE::UAF::FVirtualValueBundle_ValueBundle::GetLODPose

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/VirtualValueBundle_ValueBundle.cpp, строка 8 · function

```
const FAnimNextGraphLODPose * UE::UAF::FVirtualValueBundle_ValueBundle::GetLODPose() const
```

Применяет унарный оператор & к Pose и возвращает результат.

AST · строки 8–11

```
10 Возвращает &Pose
```

<a id="sym-343543"></a>

## UE::UAF::FVirtualValueBundle_ValueBundle::GetValueBundle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/VirtualValueBundle_ValueBundle.cpp, строка 13 · function

```
const FValueBundleHeap * UE::UAF::FVirtualValueBundle_ValueBundle::GetValueBundle() const
```

Применяет унарный оператор & к ValueBundle и возвращает результат.

AST · строки 13–16

```
15 Возвращает &ValueBundle
```

<a id="sym-343544"></a>

## UE::UAF::FWeakAnimGraphReference::FWeakAnimGraphReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/WeakAnimGraphReference.cpp, строка 15 · function

```
UE::UAF::FWeakAnimGraphReference::FWeakAnimGraphReference(const FAnimGraphReference & InAnimGraphReference)
```

Выполняет присваивание Ptr из InAnimGraphReference.Ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в Ptr значение InAnimGraphReference.Ptr
```

<a id="sym-343545"></a>

## UE::UAF::FWeakAnimGraphReference::FWeakAnimGraphReference

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/WeakAnimGraphReference.cpp, строка 20 · function

```
UE::UAF::FWeakAnimGraphReference::FWeakAnimGraphReference(const TSharedPtr<FAnimNextGraphInstance> & InAnimGraphInstance)
```

Выполняет присваивание Ptr из InAnimGraphInstance. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 20–23

```
22 Записывает в Ptr значение InAnimGraphInstance
```

<a id="sym-343546"></a>

## UE::UAF::FWeakAnimGraphReference::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/WeakAnimGraphReference.cpp, строка 25 · function

```
void UE::UAF::FWeakAnimGraphReference::Reset()
```

Передаёт управление Ptr.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Ptr.Reset()
```

<a id="sym-343547"></a>

## UE::UAF::FWeakAnimGraphReference::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/WeakAnimGraphReference.cpp, строка 30 · function

```
bool UE::UAF::FWeakAnimGraphReference::IsValid() const
```

Возвращает результат Ptr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает Ptr.IsValid()
```

<a id="sym-343548"></a>

## UE::UAF::FWeakAnimGraphReference::GetAnimGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/WeakAnimGraphReference.cpp, строка 35 · function

```
const UUAFAnimGraph * UE::UAF::FWeakAnimGraphReference::GetAnimGraph() const
```

AST · строки 35–42

```
37 Если (TSharedPtr<FAnimNextGraphInstance> PinnedPtr = Ptr.Pin())
39   Возвращает PinnedPtr->GetAnimationGraph()
41 Возвращает nullptr
```

<a id="sym-343549"></a>

## UE::UAF::FWeakAnimGraphReference::GetOrAllocate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/WeakAnimGraphReference.cpp, строка 44 · function

```
TSharedPtr<FAnimNextGraphInstance> UE::UAF::FWeakAnimGraphReference::GetOrAllocate(const FExecutionContext & InContext,const FTraitBinding & InBinding) const
```

AST · строки 44–53

```
46 Если (TSharedPtr<FAnimNextGraphInstance> PinnedPtr = Ptr.Pin())
48   Вызывает PinnedPtr->AllocateVariablesInternal(nullptr, InBinding.GetTraitPtr().GetNodeInstance()->GetOwner().AsShared())
49   Вызывает PinnedPtr->AllocateGraphInternal()
50   Возвращает PinnedPtr
52 Возвращает TSharedPtr<FAnimNextGraphInstance>()
```

<a id="sym-343550"></a>

## UE::UAF::FWeakAnimGraphReference::QueueTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/WeakAnimGraphReference.cpp, строка 55 · function

```
void UE::UAF::FWeakAnimGraphReference::QueueTask(FUniqueAnimGraphTask && InTaskFunction) const
```

AST · строки 55–70

```
57 Если (TSharedPtr<FAnimNextGraphInstance> PinnedPtr = Ptr.Pin())
59   Если (FAnimNextModuleInstance* ModuleInstance = PinnedPtr->GetModuleInstance())
61     Вызывает ModuleInstance->QueueTask([TaskFunction = MoveTemp(InTaskFunction), WeakAnimGraph = Ptr](const UE::UAF::FModuleTaskContext& InContext) mutable { if (TSharedPtr<FAnimNextGraphInstance> PinnedAnimGraph = WeakAnimGraph.Pin()) { PinnedAnimGraph->RunOrQueueTask(MoveTemp(TaskFunction)); } })
```

<a id="sym-343551"></a>

## UE::UAF::FWeakAnimGraphReference::QueueTask::__anond363754c0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/WeakAnimGraphReference.cpp, строка 62 · function

```
UE::UAF::FWeakAnimGraphReference::QueueTask::__anond363754c0102(const UE::UAF::FModuleTaskContext& InContext)
```

Лямбда AST · строки 62–67

```
61 Захват лямбды — [TaskFunction = MoveTemp(InTaskFunction), WeakAnimGraph = Ptr]
63 Если (TSharedPtr<FAnimNextGraphInstance> PinnedAnimGraph = WeakAnimGraph.Pin())
65   Вызывает PinnedAnimGraph->RunOrQueueTask(MoveTemp(TaskFunction))
```

<a id="sym-343552"></a>

## UE::UAF::FWeakAnimGraphReference::SetDebugName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/WeakAnimGraphReference.cpp, строка 72 · function

```
void UE::UAF::FWeakAnimGraphReference::SetDebugName(FName InName) const
```

AST · строки 72–78

```
74 Если (TSharedPtr<FAnimNextGraphInstance> PinnedPtr = Ptr.Pin())
76   Вызывает PinnedPtr->SetDebugName(InName)
```

<a id="sym-343553"></a>

## UE::UAF::FWeakAnimGraphReference::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Graph/WeakAnimGraphReference.cpp, строка 80 · function

```
void UE::UAF::FWeakAnimGraphReference::AddReferencedObjects(FReferenceCollector & InCollector) const
```

AST · строки 80–86

```
82 Если (TSharedPtr<FAnimNextGraphInstance> PinnedPtr = Ptr.Pin())
84   Вызывает InCollector.AddPropertyReferencesWithStructARO(FAnimNextGraphInstance::StaticStruct(), PinnedPtr.Get())
```

<a id="sym-343554"></a>

## FAnimNextNativeDataInterface_AnimSequencePlayer::BindToFactoryObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/GraphInterfaces/AnimNextNativeDataInterface_AnimSequencePlayer.cpp, строка 8 · function

```
void FAnimNextNativeDataInterface_AnimSequencePlayer::BindToFactoryObject(const FBindToFactoryObjectContext & InContext)
```

AST · строки 8–11

```
10 Записывает в AnimSequence значение CastChecked<UAnimSequence>(InContext.FactoryObject)
```

<a id="sym-343555"></a>

## FAnimNextNativeDataInterface_AnimSequencePlayer::BindToFactoryObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/GraphInterfaces/AnimNextNativeDataInterface_AnimSequencePlayer.h, строка 21 · prototype

```
void FAnimNextNativeDataInterface_AnimSequencePlayer::BindToFactoryObject(const FBindToFactoryObjectContext & InContext)
```

[Разбор связанной реализации](symbols-0344.md#sym-343554)

Комментарий исходника

```
FAnimNextNativeDataInterface interface
```

<a id="sym-343556"></a>

## FAnimNextNativeDataInterface_AnimSequencePlayer::GetUpgradeTraitStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/GraphInterfaces/AnimNextNativeDataInterface_AnimSequencePlayer.h, строка 23 · function

```
const UScriptStruct * FAnimNextNativeDataInterface_AnimSequencePlayer::GetUpgradeTraitStruct() const
```

Возвращает результат FAnimNextSequencePlayerTraitSharedData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает FAnimNextSequencePlayerTraitSharedData::StaticStruct()
```

<a id="sym-343557"></a>

## FAnimNextNativeDataInterface_BlendSpacePlayer::BindToFactoryObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/GraphInterfaces/AnimNextNativeDataInterface_BlendSpacePlayer.cpp, строка 8 · function

```
void FAnimNextNativeDataInterface_BlendSpacePlayer::BindToFactoryObject(const FBindToFactoryObjectContext & InContext)
```

AST · строки 8–11

```
10 Записывает в BlendSpace значение CastChecked<UBlendSpace>(InContext.FactoryObject)
```

<a id="sym-343558"></a>

## FAnimNextNativeDataInterface_BlendSpacePlayer::BindToFactoryObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/GraphInterfaces/AnimNextNativeDataInterface_BlendSpacePlayer.h, строка 21 · prototype

```
void FAnimNextNativeDataInterface_BlendSpacePlayer::BindToFactoryObject(const FBindToFactoryObjectContext & InContext)
```

[Разбор связанной реализации](symbols-0344.md#sym-343557)

Комментарий исходника

```
FAnimNextNativeDataInterface interface
```

<a id="sym-343559"></a>

## FAnimNextNativeDataInterface_BlendSpacePlayer::GetUpgradeTraitStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/GraphInterfaces/AnimNextNativeDataInterface_BlendSpacePlayer.h, строка 23 · function

```
const UScriptStruct * FAnimNextNativeDataInterface_BlendSpacePlayer::GetUpgradeTraitStruct() const
```

Возвращает результат FAnimNextBlendSpacePlayerTraitSharedData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает FAnimNextBlendSpacePlayerTraitSharedData::StaticStruct()
```

<a id="sym-343560"></a>

## FAnimNextNativeDataInterface_SynchronizeUsingGroups::GetUpgradeTraitStruct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/GraphInterfaces/AnimNextNativeDataInterface_SynchronizeUsingGroups.h, строка 22 · function

```
const UScriptStruct * FAnimNextNativeDataInterface_SynchronizeUsingGroups::GetUpgradeTraitStruct() const
```

Возвращает результат FAnimNextSynchronizeUsingGroupsTraitSharedData::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает FAnimNextSynchronizeUsingGroupsTraitSharedData::StaticStruct()
```

<a id="sym-343561"></a>

## FAnimNextModuleInjectionComponent::OnBindToInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.cpp, строка 14 · function

```
void FAnimNextModuleInjectionComponent::OnBindToInstance()
```

AST · строки 14–27

```
16 Объявляет — FAnimNextModuleInstance& ModuleInstance = GetModuleInstance();
17 Записывает в InjectionInfo значение UE::UAF::FInjectionInfo(ModuleInstance)
20 Перебор — for(UE::UAF::FModuleEventTickFunction& TickFunction : ModuleInstance.GetTickFunctions())
22   Если (TickFunction.bUserEvent)
24     Вызывает TickFunction.OnPreModuleEvent.AddStatic(&FAnimNextModuleInjectionComponent::OnReapplyInjection)
```

<a id="sym-343562"></a>

## FAnimNextModuleInjectionComponent::OnTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.cpp, строка 29 · function

```
void FAnimNextModuleInjectionComponent::OnTraitEvent(FAnimNextTraitEvent & Event)
```

AST · строки 29–39

```
31 Если (UE::UAF::FInjection_InjectEvent* InjectionEvent = Event.AsType<UE::UAF::FInjection_InjectEvent>())
33   Вызывает OnInjectionEvent(*InjectionEvent)
35 Иначе
35   Если (UE::UAF::FInjection_UninjectEvent* UninjectionEvent = Event.AsType<UE::UAF::FInjection_UninjectEvent>())
37     Вызывает OnUninjectionEvent(*UninjectionEvent)
```

<a id="sym-343563"></a>

## FAnimNextModuleInjectionComponent::OnInjectionEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.cpp, строка 41 · function

```
void FAnimNextModuleInjectionComponent::OnInjectionEvent(UE::UAF::FInjection_InjectEvent & InEvent)
```

AST · строки 41–108

```
43 Объявляет — using namespace UE::UAF;
45 Если (InEvent.IsHandled())
47   Завершает вызов без значения
50 Объявляет — const FInjectionRequestArgs& RequestArgs = InEvent.Request->GetArgs();
52 Объявляет — FAnimNextVariableReference FoundSite = InjectionInfo.FindInjectionSite(RequestArgs.Site);
53 Если (FoundSite.IsNone())
55   Вызывает UE_LOGFMT(LogAnimation, Warning, "Could not find injection site '{SiteName}' for injection request", RequestArgs.Site.DesiredSite.GetName())
56   Вызывает InEvent.MarkConsumed()
57   Завершает вызов без значения
61 Если (RequestArgs.Site.DesiredSite != FoundSite)
63   Записывает в InEvent.Request->GetMutableArgs().Site значение FInjectionSite(FoundSite)
67 Вызывает InEvent.MarkHandled()
70 Объявляет — FInjectionRecord& InjectionRecord = CurrentRequests.FindOrAdd(InEvent.Request->GetArgs().Site.DesiredSite);
72 Объявляет — FAnimNextModuleInstance& ModuleInstance = GetModuleInstance();
73 Объявляет — EPropertyBagResult Result = ModuleInstance.AccessVariable<FAnimNextAnimGraph>(FoundSite, [this, &RequestArgs, &InEvent, &InjectionRecord](FAnimNextAnimGraph& InGraph) { switch(RequestArgs.Type) { case EAnimNextInjectionType::InjectObject: // Bump serial number to identify this injection routing ensureAlways(RequestArgs.Object != nullptr); InGraph.InjectionData.InjectionSerialNumber = IncrementSerialNumber(); InEvent.SerialNumber = InGraph.InjectionData.InjectionSerialNumber; InjectionRecord.SerialNumber = InGraph.InjectionData.InjectionSerialNumber; InjectionRecord.GraphRequest = InEvent.Request; // Note we dont consume here, as we want the event to forward to the injection site trait break; case EAnimNextInjectionType::EvaluationModifier: // We dont increment serial number when applying evaluation modifiers as we dont want to trigger a graph instantiation ensureAlways(RequestArgs.EvaluationModifier != nullptr); InGraph.InjectionData.EvaluationModifier = RequestArgs.EvaluationModifier; InjectionRecord.ModifierRequest = InEvent.Request; // Update status { auto StatusUpdateEvent = MakeTraitEvent<FInjection_StatusUpdateEvent>(); StatusUpdateEvent->Request = InEvent.Request; StatusUpdateEvent->Status = EInjectionStatus::Playing; GetModuleInstance().QueueOutputTraitEvent(StatusUpdateEvent); } // Evaluation modifiers are consumed straight away InEvent.MarkConsumed(); break; } });
107 Вызывает ensureAlways(Result == EPropertyBagResult::Success)
```

<a id="sym-343564"></a>

## FAnimNextModuleInjectionComponent::OnInjectionEvent::__anon0b09b0cf0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.cpp, строка 74 · function

```
FAnimNextModuleInjectionComponent::OnInjectionEvent::__anon0b09b0cf0102(FAnimNextAnimGraph& InGraph)
```

Лямбда AST · строки 74–105

```
73 Захват лямбды — [this, &RequestArgs, &InEvent, &InjectionRecord]
75 Выбор ветви — switch(RequestArgs.Type)
77   Ветка EAnimNextInjectionType::InjectObject
79     Вызывает ensureAlways(RequestArgs.Object != nullptr)
80     Записывает в InGraph.InjectionData.InjectionSerialNumber значение IncrementSerialNumber()
81     Записывает в InEvent.SerialNumber значение InGraph.InjectionData.InjectionSerialNumber
82     Записывает в InjectionRecord.SerialNumber значение InGraph.InjectionData.InjectionSerialNumber
83     Записывает в InjectionRecord.GraphRequest значение InEvent.Request
86     Выходит из ближайшего цикла или switch — break;
87   Ветка EAnimNextInjectionType::EvaluationModifier
89     Вызывает ensureAlways(RequestArgs.EvaluationModifier != nullptr)
90     Записывает в InGraph.InjectionData.EvaluationModifier значение RequestArgs.EvaluationModifier
91     Записывает в InjectionRecord.ModifierRequest значение InEvent.Request
95     Объявляет — auto StatusUpdateEvent = MakeTraitEvent<FInjection_StatusUpdateEvent>();
96     Записывает в StatusUpdateEvent->Request значение InEvent.Request
97     Записывает в StatusUpdateEvent->Status значение EInjectionStatus::Playing
98     Вызывает GetModuleInstance().QueueOutputTraitEvent(StatusUpdateEvent)
102     Вызывает InEvent.MarkConsumed()
103     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-343565"></a>

## FAnimNextModuleInjectionComponent::OnUninjectionEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.cpp, строка 110 · function

```
void FAnimNextModuleInjectionComponent::OnUninjectionEvent(UE::UAF::FInjection_UninjectEvent & InEvent)
```

AST · строки 110–166

```
112 Объявляет — using namespace UE::UAF;
114 Объявляет — const FInjectionRequestArgs& RequestArgs = InEvent.Request->GetArgs();
117 Объявляет — FAnimNextVariableReference FoundSite = InjectionInfo.FindInjectionSite(RequestArgs.Site);
118 Если (FoundSite.IsNone())
120   Вызывает UE_LOGFMT(LogAnimation, Warning, "Could not find injection site '{SiteName}' for injection request", RequestArgs.Site.DesiredSite.GetName())
121   Вызывает InEvent.MarkConsumed()
122   Завершает вызов без значения
125 Объявляет — FInjectionRecord& InjectionRecord = CurrentRequests.FindOrAdd(FoundSite);
128 Объявляет — FAnimNextModuleInstance& ModuleInstance = GetModuleInstance();
129 Объявляет — EPropertyBagResult Result = ModuleInstance.AccessVariable<FAnimNextAnimGraph>(FoundSite, [this, &RequestArgs, &InEvent, &InjectionRecord](FAnimNextAnimGraph& InGraph) { switch(RequestArgs.Type) { case EAnimNextInjectionType::InjectObject: // Update graph and bump serial number to identify this injection routing InGraph.InjectionData.InjectionSerialNumber = IncrementSerialNumber(); InEvent.SerialNumber = InGraph.InjectionData.InjectionSerialNumber; InjectionRecord.GraphRequest.Reset(); // Note we dont consume here, as we want the event to forward to the injection site trait break; case EAnimNextInjectionType::EvaluationModifier: // We dont increment serial number when applying evaluation modifiers as we dont want to trigger a graph instantiation InGraph.InjectionData.EvaluationModifier = nullptr; InjectionRecord.ModifierRequest.Reset(); // Update status { auto StatusUpdateEvent = MakeTraitEvent<FInjection_StatusUpdateEvent>(); StatusUpdateEvent->Request = InEvent.Request; StatusUpdateEvent->Status = EInjectionStatus::Completed; GetModuleInstance().QueueOutputTraitEvent(StatusUpdateEvent); } // Evaluation modifiers are consumed straight away InEvent.MarkConsumed(); break; } });
160 Вызывает ensureAlways(Result == EPropertyBagResult::Success)
162 Если (!InjectionRecord.IsValid())
164   Вызывает CurrentRequests.Remove(InEvent.Request->GetArgs().Site.DesiredSite)
```

<a id="sym-343566"></a>

## FAnimNextModuleInjectionComponent::OnUninjectionEvent::__anon0b09b0cf0202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.cpp, строка 130 · function

```
FAnimNextModuleInjectionComponent::OnUninjectionEvent::__anon0b09b0cf0202(FAnimNextAnimGraph& InGraph)
```

Лямбда AST · строки 130–158

```
129 Захват лямбды — [this, &RequestArgs, &InEvent, &InjectionRecord]
131 Выбор ветви — switch(RequestArgs.Type)
133   Ветка EAnimNextInjectionType::InjectObject
135     Записывает в InGraph.InjectionData.InjectionSerialNumber значение IncrementSerialNumber()
136     Записывает в InEvent.SerialNumber значение InGraph.InjectionData.InjectionSerialNumber
137     Вызывает InjectionRecord.GraphRequest.Reset()
140     Выходит из ближайшего цикла или switch — break;
141   Ветка EAnimNextInjectionType::EvaluationModifier
143     Записывает в InGraph.InjectionData.EvaluationModifier значение nullptr
144     Вызывает InjectionRecord.ModifierRequest.Reset()
148     Объявляет — auto StatusUpdateEvent = MakeTraitEvent<FInjection_StatusUpdateEvent>();
149     Записывает в StatusUpdateEvent->Request значение InEvent.Request
150     Записывает в StatusUpdateEvent->Status значение EInjectionStatus::Completed
151     Вызывает GetModuleInstance().QueueOutputTraitEvent(StatusUpdateEvent)
155     Вызывает InEvent.MarkConsumed()
156     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-343567"></a>

## FAnimNextModuleInjectionComponent::OnReapplyInjection

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.cpp, строка 168 · function

```
void FAnimNextModuleInjectionComponent::OnReapplyInjection(const UE::UAF::FModuleTaskContext & InContext)
```

AST · строки 168–192

```
170 Объявляет — using namespace UE::UAF;
172 Объявляет — FAnimNextModuleInjectionComponent& Component = InContext.ModuleInstance.GetOrAddComponent<FAnimNextModuleInjectionComponent>();
174 Перебор — for(const TPair<FAnimNextVariableReference, FInjectionRecord>& RequestPair : Component.CurrentRequests)
177   Объявляет — EPropertyBagResult Result = InContext.ModuleInstance.AccessVariable<FAnimNextAnimGraph>(RequestPair.Key, [&RequestPair](FAnimNextAnimGraph& InGraph) { if(RequestPair.Value.GraphRequest.IsValid()) { InGraph.InjectionData.InjectionSerialNumber = RequestPair.Value.SerialNumber; } if(RequestPair.Value.ModifierRequest.IsValid()) { const FInjectionRequestArgs& ModifierRequestArgs = RequestPair.Value.ModifierRequest->GetArgs(); InGraph.InjectionData.EvaluationModifier = ModifierRequestArgs.EvaluationModifier; } });
190   Вызывает ensureAlways(Result == EPropertyBagResult::Success)
```

<a id="sym-343568"></a>

## FAnimNextModuleInjectionComponent::OnReapplyInjection::__anon0b09b0cf0302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.cpp, строка 178 · function

```
FAnimNextModuleInjectionComponent::OnReapplyInjection::__anon0b09b0cf0302(FAnimNextAnimGraph& InGraph)
```

Лямбда AST · строки 178–188

```
177 Захват лямбды — [&RequestPair]
179 Если (RequestPair.Value.GraphRequest.IsValid())
181   Записывает в InGraph.InjectionData.InjectionSerialNumber значение RequestPair.Value.SerialNumber
183 Если (RequestPair.Value.ModifierRequest.IsValid())
185   Объявляет — const FInjectionRequestArgs& ModifierRequestArgs = RequestPair.Value.ModifierRequest->GetArgs();
186   Записывает в InGraph.InjectionData.EvaluationModifier значение ModifierRequestArgs.EvaluationModifier
```

<a id="sym-343569"></a>

## FAnimNextModuleInjectionComponent::IncrementSerialNumber

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.cpp, строка 194 · function

```
uint32 FAnimNextModuleInjectionComponent::IncrementSerialNumber()
```

AST · строки 194–202

```
197 Если (++SerialNumber == 0)
199   Операция — ++SerialNumber
201 Возвращает SerialNumber
```

<a id="sym-343570"></a>

## FAnimNextModuleInjectionComponent::AddStructReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.cpp, строка 204 · function

```
void FAnimNextModuleInjectionComponent::AddStructReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 204–210

```
206 Перебор — for (TPair<FAnimNextVariableReference, FInjectionRecord>& RequestPair : CurrentRequests)
208   Вызывает RequestPair.Value.AddReferencedObjects(Collector)
```

<a id="sym-343571"></a>

## FAnimNextModuleInjectionComponent::FInjectionRecord::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.cpp, строка 212 · function

```
void FAnimNextModuleInjectionComponent::FInjectionRecord::AddReferencedObjects(FReferenceCollector & Collector)
```

Границы Ctags · строки 212–222

```
214 Если (GraphRequest.IsValid())
216   Вызывает GraphRequest->AddReferencedObjects(Collector)
218 Если (ModifierRequest.IsValid())
220   Вызывает ModifierRequest->AddReferencedObjects(Collector)
```

<a id="sym-343572"></a>

## FAnimNextModuleInjectionComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.h, строка 25 · function

```
FAnimNextModuleInjectionComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT() const
```

Границы Ctags · строки 25–28

```
28 Возвращает InjectionInfo
```

<a id="sym-343573"></a>

## FAnimNextModuleInjectionComponent::AddStructReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.h, строка 30 · prototype

```
void FAnimNextModuleInjectionComponent::AddStructReferencedObjects(class FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0344.md#sym-343570)

<a id="sym-343574"></a>

## FAnimNextModuleInjectionComponent::OnTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.h, строка 34 · prototype

```
void FAnimNextModuleInjectionComponent::OnTraitEvent(FAnimNextTraitEvent & Event)
```

[Разбор связанной реализации](symbols-0344.md#sym-343562)

Комментарий исходника

```
FUAFModuleInstanceComponent interface
```

<a id="sym-343575"></a>

## FAnimNextModuleInjectionComponent::OnInjectionEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.h, строка 36 · prototype

```
void FAnimNextModuleInjectionComponent::OnInjectionEvent(UE::UAF::FInjection_InjectEvent & InEvent)
```

[Разбор связанной реализации](symbols-0344.md#sym-343563)

<a id="sym-343576"></a>

## FAnimNextModuleInjectionComponent::OnUninjectionEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.h, строка 37 · prototype

```
void FAnimNextModuleInjectionComponent::OnUninjectionEvent(UE::UAF::FInjection_UninjectEvent & InEvent)
```

[Разбор связанной реализации](symbols-0344.md#sym-343565)

<a id="sym-343577"></a>

## FAnimNextModuleInjectionComponent::OnReapplyInjection

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.h, строка 39 · prototype

```
void FAnimNextModuleInjectionComponent::OnReapplyInjection(const UE::UAF::FModuleTaskContext & InContext)
```

[Разбор связанной реализации](symbols-0344.md#sym-343567)

<a id="sym-343578"></a>

## FAnimNextModuleInjectionComponent::IncrementSerialNumber

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.h, строка 41 · prototype

```
uint32 FAnimNextModuleInjectionComponent::IncrementSerialNumber()
```

[Разбор связанной реализации](symbols-0344.md#sym-343569)

<a id="sym-343579"></a>

## FAnimNextModuleInjectionComponent::OnBindToInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.h, строка 45 · prototype

```
void FAnimNextModuleInjectionComponent::OnBindToInstance()
```

[Разбор связанной реализации](symbols-0344.md#sym-343561)

Комментарий исходника

```
FUAFAssetInstanceComponent interface
```

<a id="sym-343580"></a>

## FAnimNextModuleInjectionComponent::FInjectionRecord::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.h, строка 52 · function

```
bool FAnimNextModuleInjectionComponent::FInjectionRecord::IsValid() const
```

AST · строки 52–55

```
54 Возвращает GraphRequest.IsValid() || ModifierRequest.IsValid()
```

<a id="sym-343581"></a>

## FAnimNextModuleInjectionComponent::FInjectionRecord::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/AnimNextModuleInjectionComponent.h, строка 57 · prototype

```
void FAnimNextModuleInjectionComponent::FInjectionRecord::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0344.md#sym-343571)

<a id="sym-343582"></a>

## FGraphInstanceInjectionComponent::OnBindToInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/GraphInstanceInjectionComponent.cpp, строка 8 · function

```
void FGraphInstanceInjectionComponent::OnBindToInstance()
```

AST · строки 8–11

```
10 Записывает в InjectionInfo значение UE::UAF::FInjectionInfo(GetGraphInstance())
```

<a id="sym-343583"></a>

## FGraphInstanceInjectionComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/GraphInstanceInjectionComponent.h, строка 18 · function

```
FGraphInstanceInjectionComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT() const
```

Границы Ctags · строки 18–23

```
22 Возвращает InjectionInfo
```

<a id="sym-343584"></a>

## FGraphInstanceInjectionComponent::OnBindToInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/GraphInstanceInjectionComponent.h, строка 27 · prototype

```
void FGraphInstanceInjectionComponent::OnBindToInstance()
```

[Разбор связанной реализации](symbols-0344.md#sym-343582)

Комментарий исходника

```
FUAFAssetInstanceComponent interface
```

<a id="sym-343585"></a>

## UInjectionCallbackProxy::CreateProxyObjectForInjection

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionCallbackProxy.cpp, строка 12 · function

```
UInjectionCallbackProxy * UInjectionCallbackProxy::CreateProxyObjectForInjection(UUAFComponent * AnimNextComponent,FAnimNextVariableReference Site,UObject * Object,FAnimNextFactoryParams FactoryParams,UE::UAF::FInjectionBlendSettings BlendInSettings,UE::UAF::FInjectionBlendSettings BlendOutSettings)
```

AST · строки 12–24

```
20 Объявляет — UInjectionCallbackProxy* Proxy = NewObject<UInjectionCallbackProxy>();
21 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
22 Вызывает Proxy->Inject(AnimNextComponent, Site, Object, MoveTemp(FactoryParams), BlendInSettings, BlendOutSettings)
23 Возвращает Proxy
```

<a id="sym-343586"></a>

## UInjectionCallbackProxy::Inject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionCallbackProxy.cpp, строка 26 · function

```
bool UInjectionCallbackProxy::Inject(UUAFComponent * AnimNextComponent,FAnimNextVariableReference Site,UObject * Object,FAnimNextFactoryParams && FactoryParams,const UE::UAF::FInjectionBlendSettings & BlendInSettings,const UE::UAF::FInjectionBlendSettings & BlendOutSettings)
```

AST · строки 26–63

```
34 Если (AnimNextComponent == nullptr)
36   Вызывает UE_LOGF(LogAnimation, Warning, "UInjectionCallbackProxy::Inject: Failed to inject - UAFComponent is not valid.")
37   Возвращает false
40 Объявляет — UE::UAF::FInjectionRequestArgs RequestArgs;
41 Записывает в RequestArgs.Site значение FAnimNextInjectionSite(Site)
42 Записывает в RequestArgs.Object значение Object
43 Записывает в RequestArgs.BlendInSettings значение BlendInSettings
44 Записывает в RequestArgs.BlendOutSettings значение BlendOutSettings
45 Записывает в RequestArgs.FactoryParams значение MoveTemp(FactoryParams)
47 Объявляет — UE::UAF::FInjectionLifetimeEvents LifetimeEvents;
48 Вызывает LifetimeEvents.OnCompleted.BindUObject(this, &UInjectionCallbackProxy::OnInjectionCompleted)
49 Вызывает LifetimeEvents.OnInterrupted.BindUObject(this, &UInjectionCallbackProxy::OnInjectionInterrupted)
50 Вызывает LifetimeEvents.OnBlendingOut.BindUObject(this, &UInjectionCallbackProxy::OnInjectionBlendingOut)
52 Записывает в PlayingRequest значение UE::UAF::FInjectionUtils::Inject(AnimNextComponent, AnimNextComponent->GetSystemReference(), MoveTemp(RequestArgs), MoveTemp(LifetimeEvents))
54 Записывает в bWasInterrupted значение false
56 Если (!PlayingRequest.IsValid())
58   Вызывает OnInterrupted.Broadcast()
59   Вызывает Reset()
62 Возвращает PlayingRequest.IsValid()
```

<a id="sym-343587"></a>

## UInjectionCallbackProxy::Uninject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionCallbackProxy.cpp, строка 65 · function

```
EUninjectionResult UInjectionCallbackProxy::Uninject()
```

AST · строки 65–75

```
67 Если (!PlayingRequest.IsValid())
69   Возвращает EUninjectionResult::Failed
72 Вызывает UE::UAF::FInjectionUtils::Uninject(PlayingRequest)
74 Возвращает EUninjectionResult::Succeeded
```

<a id="sym-343588"></a>

## UInjectionCallbackProxy::SetVariable

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionCallbackProxy.cpp, строка 77 · function

```
void UInjectionCallbackProxy::SetVariable(const FAnimNextVariableReference & Variable,const int32 & Value)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–80

```
79 Вызывает checkNoEntry()
```

<a id="sym-343589"></a>

## DEFINE_FUNCTION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionCallbackProxy.cpp, строка 82 · function

```
DEFINE_FUNCTION(UInjectionCallbackProxy::execSetVariable)
```

AST · строки 82–154

```
84 Объявляет — using namespace UE::UAF;
86 Если (!P_THIS->PlayingRequest.IsValid())
88   Операция — P_FINISH
90   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, NSLOCTEXT("InjectionCallbackProxy", "InjectionCallbackProxy_SetVariableInvalidRequestWarning", "Invalid injection request when calling Set Variable") );
95   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
96   Завершает вызов без значения
99 Вызывает P_GET_STRUCT_REF(FAnimNextVariableReference, Variable)
101 Объявляет — const FProperty* VariableProperty = Variable.ResolveProperty();
102 Если (VariableProperty == nullptr)
104   Операция — P_FINISH
106   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, FText::Format(NSLOCTEXT("InjectionCallbackProxy", "InjectionCallbackProxy_SetVariablePropertyError", "Failed to resolve the property {0} of variable reference"), FText::FromName(Variable.GetName())) );
111   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
112   Завершает вызов без значения
115 Если (Variable.GetName() == NAME_None || Variable.GetObject() == nullptr)
117   Операция — P_FINISH
119   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, NSLOCTEXT("InjectionCallbackProxy", "InjectionCallbackProxy_SetVariableInvalidWarning", "Invalid variable supplied to Set Variable") );
124   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
125   Завершает вызов без значения
129 Записывает в Stack.MostRecentPropertyAddress значение nullptr
130 Записывает в Stack.MostRecentPropertyContainer значение nullptr
132 Объявляет — TUniquePtr<uint8> TempStorage((uint8*)FMemory::Malloc(VariableProperty->GetElementSize(), VariableProperty->GetMinAlignment()));
133 Вызывает VariableProperty->InitializeValue(TempStorage.Get())
135 Вызывает Stack.StepCompiledIn(TempStorage.Get(), VariableProperty->GetClass())
137 Операция — P_FINISH
139 Операция — P_NATIVE_BEGIN
141 Вызывает P_THIS->PlayingRequest->QueueTask([Variable, Storage = MoveTemp(TempStorage)](const FInstanceTaskContext& InContext) { const FProperty* VariableProperty = Variable.ResolveProperty(); check(VariableProperty); // If this fires the property has been destroyed before we can destroy the temp memory storage FAnimNextParamType Type = FAnimNextParamType::FromProperty(VariableProperty); InContext.SetVariableInternal(Variable, Type, TConstArrayView<uint8>(Storage.Get(), VariableProperty->GetElementSize())); // Clean up VariableProperty->DestroyValue(Storage.Get()); })
153 Операция — P_NATIVE_END
```

<a id="sym-343590"></a>

## DEFINE_FUNCTION::__anon842037a10102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionCallbackProxy.cpp, строка 142 · function

```
DEFINE_FUNCTION::__anon842037a10102(const FInstanceTaskContext& InContext)
```

Лямбда AST · строки 142–151

```
141 Захват лямбды — [Variable, Storage = MoveTemp(TempStorage)]
143 Объявляет — const FProperty* VariableProperty = Variable.ResolveProperty();
144 Вызывает check(VariableProperty)
146 Объявляет — FAnimNextParamType Type = FAnimNextParamType::FromProperty(VariableProperty);
147 Вызывает InContext.SetVariableInternal(Variable, Type, TConstArrayView<uint8>(Storage.Get(), VariableProperty->GetElementSize()))
150 Вызывает VariableProperty->DestroyValue(Storage.Get())
```

<a id="sym-343591"></a>

## UInjectionCallbackProxy::Cancel

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionCallbackProxy.cpp, строка 156 · function

```
void UInjectionCallbackProxy::Cancel()
```

AST · строки 156–160

```
158 Вызывает Super::Cancel()
159 Вызывает Uninject()
```

<a id="sym-343592"></a>

## UInjectionCallbackProxy::OnInjectionCompleted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionCallbackProxy.cpp, строка 162 · function

```
void UInjectionCallbackProxy::OnInjectionCompleted(const UE::UAF::FInjectionRequest & Request)
```

AST · строки 162–180

```
164 Если (!bWasInterrupted)
166   Объявляет — const UE::UAF::EInjectionStatus Status = Request.GetStatus();
167   Вызывает check(!EnumHasAnyFlags(Status, UE::UAF::EInjectionStatus::Interrupted))
169   Если (EnumHasAnyFlags(Status, UE::UAF::EInjectionStatus::Expired))
171     Вызывает OnInterrupted.Broadcast()
173   Иначе
175     Вызывает OnCompleted.Broadcast()
179 Вызывает Reset()
```

<a id="sym-343593"></a>

## UInjectionCallbackProxy::OnInjectionInterrupted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionCallbackProxy.cpp, строка 182 · function

```
void UInjectionCallbackProxy::OnInjectionInterrupted(const UE::UAF::FInjectionRequest & Request)
```

AST · строки 182–187

```
184 Записывает в bWasInterrupted значение true
186 Вызывает OnInterrupted.Broadcast()
```

<a id="sym-343594"></a>

## UInjectionCallbackProxy::OnInjectionBlendingOut

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionCallbackProxy.cpp, строка 189 · function

```
void UInjectionCallbackProxy::OnInjectionBlendingOut(const UE::UAF::FInjectionRequest & Request)
```

AST · строки 189–195

```
191 Если (!bWasInterrupted)
193   Вызывает OnBlendOut.Broadcast()
```

<a id="sym-343595"></a>

## UInjectionCallbackProxy::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionCallbackProxy.cpp, строка 197 · function

```
void UInjectionCallbackProxy::Reset()
```

AST · строки 197–201

```
199 Записывает в PlayingRequest значение nullptr
200 Записывает в bWasInterrupted значение false
```

<a id="sym-343596"></a>

## UInjectionCallbackProxy::BeginDestroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionCallbackProxy.cpp, строка 203 · function

```
void UInjectionCallbackProxy::BeginDestroy()
```

AST · строки 203–208

```
205 Вызывает Reset()
207 Вызывает Super::BeginDestroy()
```

<a id="sym-343597"></a>

## UE::UAF::FInjection_InjectEvent::OnExpired

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionEvents.cpp, строка 9 · function

```
void UE::UAF::FInjection_InjectEvent::OnExpired(FTraitEventList & OutputEventList)
```

AST · строки 9–18

```
11 Объявляет — auto ActionEvent = MakeTraitEvent<FAnimNextModule_ActionEvent>();
12 Записывает в ActionEvent->ActionFunction значение [Request = Request]() { Request->OnStatusUpdate(EInjectionStatus::Expired); }
17 Вызывает OutputEventList.Push(MoveTemp(ActionEvent))
```

<a id="sym-343598"></a>

## UE::UAF::FInjection_InjectEvent::OnExpired::__anon7d22f9270102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionEvents.cpp, строка 13 · function

```
UE::UAF::FInjection_InjectEvent::OnExpired::__anon7d22f9270102()
```

Лямбда AST · строки 13–15

```
12 Захват лямбды — [Request = Request]
14 Вызывает Request->OnStatusUpdate(EInjectionStatus::Expired)
```

<a id="sym-343599"></a>

## UE::UAF::FInjection_StatusUpdateEvent::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionEvents.cpp, строка 20 · function

```
void UE::UAF::FInjection_StatusUpdateEvent::Execute() const
```

Передаёт управление Request->OnStatusUpdate с аргументами Status. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Request->OnStatusUpdate(Status)
```

<a id="sym-343600"></a>

## UE::UAF::FInjection_TimelineUpdateEvent::Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionEvents.cpp, строка 25 · function

```
void UE::UAF::FInjection_TimelineUpdateEvent::Execute() const
```

Передаёт управление Request->OnTimelineUpdate с аргументами TimelineState. Сам вызов записан как отдельная инструкция.

AST · строки 25–28

```
27 Вызывает Request->OnTimelineUpdate(TimelineState)
```

<a id="sym-343601"></a>

## UE::UAF::FInjection_InjectEvent::DECLARE_ANIM_TRAIT_EVENT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionEvents.h, строка 25 · prototype

```
UE::UAF::FInjection_InjectEvent::DECLARE_ANIM_TRAIT_EVENT(FInjection_PlayEvent,FAnimNextTraitEvent)
```

[Одноимённые определения макроса](macros.md#macro-230)

<a id="sym-343602"></a>

## UE::UAF::FInjection_InjectEvent::OnExpired

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionEvents.h, строка 33 · prototype

```
void UE::UAF::FInjection_InjectEvent::OnExpired(FTraitEventList & OutputEventList)
```

[Разбор связанной реализации](symbols-0344.md#sym-343597)

Комментарий исходника

```
FAnimNextTraitEvent impl
```

<a id="sym-343603"></a>

## UE::UAF::FInjection_UninjectEvent::DECLARE_ANIM_TRAIT_EVENT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionEvents.h, строка 43 · prototype

```
UE::UAF::FInjection_UninjectEvent::DECLARE_ANIM_TRAIT_EVENT(FInjection_StopEvent,FAnimNextTraitEvent)
```

[Одноимённые определения макроса](macros.md#macro-230)

<a id="sym-343604"></a>

## UE::UAF::FInjection_StatusUpdateEvent::DECLARE_ANIM_TRAIT_EVENT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionEvents.h, строка 57 · prototype

```
UE::UAF::FInjection_StatusUpdateEvent::DECLARE_ANIM_TRAIT_EVENT(FInjection_StatusUpdateEvent,FAnimNextModule_ActionEvent)
```

[Одноимённые определения макроса](macros.md#macro-230)

<a id="sym-343605"></a>

## UE::UAF::FInjection_TimelineUpdateEvent::DECLARE_ANIM_TRAIT_EVENT

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionEvents.h, строка 76 · prototype

```
UE::UAF::FInjection_TimelineUpdateEvent::DECLARE_ANIM_TRAIT_EVENT(FInjection_TimelineUpdateEvent,FAnimNextModule_ActionEvent)
```

[Одноимённые определения макроса](macros.md#macro-230)

<a id="sym-343606"></a>

## UE::UAF::FInjectionInfo::FInjectionInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionInfo.cpp, строка 13 · function

```
UE::UAF::FInjectionInfo::FInjectionInfo(const FUAFAssetInstance & InInstance)
```

AST · строки 13–17

```
14 Инициализирует — : Instance(&InInstance)
16 Вызывает CacheInfo()
```

<a id="sym-343607"></a>

## UE::UAF::FInjectionInfo::CacheInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionInfo.cpp, строка 19 · function

```
void UE::UAF::FInjectionInfo::CacheInfo() const
```

AST · строки 19–32

```
21 Вызывает check(Instance)
22 Вызывает check(Instance->GetAsset<UUAFRigVMAsset>())
23 Записывает в DefaultInjectionSite значение Instance->GetAsset<UUAFRigVMAsset>()->DefaultInjectionSite
25 Вызывает InjectionSites.Reset()
26 Вызывает Instance->GetAllVariablesOfType<FAnimNextAnimGraph>(InjectionSites)
28 Если (DefaultInjectionSite.IsNone() && InjectionSites.Num() > 0)
30   Записывает в DefaultInjectionSite значение InjectionSites[0]
```

<a id="sym-343608"></a>

## UE::UAF::FInjectionInfo::FindInjectionSite

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionInfo.cpp, строка 34 · function

```
FAnimNextVariableReference UE::UAF::FInjectionInfo::FindInjectionSite(const FInjectionSite & InSite) const
```

AST · строки 34–56

```
36 Если (!InSite.DesiredSite.IsNone())
39   Перебор — for(const FAnimNextVariableReference& InjectionSite : InjectionSites)
41     Если (InSite.DesiredSite == InjectionSite)
43       Возвращает InjectionSite
49 Объявляет — const bool bUseModuleDefault = InSite.DesiredSite.IsNone() || InSite.bUseModuleFallback;
50 Если (bUseModuleDefault && !DefaultInjectionSite.IsNone())
52   Возвращает DefaultInjectionSite
55 Возвращает FAnimNextVariableReference()
```

<a id="sym-343609"></a>

## UE::UAF::FInjectionInfo::FInjectionInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionInfo.h, строка 20 · prototype

```
UE::UAF::FInjectionInfo::FInjectionInfo()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-343610"></a>

## UE::UAF::FInjectionInfo::FInjectionInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionInfo.h, строка 22 · prototype

```
UE::UAF::FInjectionInfo::FInjectionInfo(const FUAFAssetInstance & InInstance)
```

[Разбор связанной реализации](symbols-0344.md#sym-343606)

<a id="sym-343611"></a>

## UE::UAF::FInjectionInfo::GetDefaultInjectionSite

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionInfo.h, строка 25 · function

```
FAnimNextVariableReference UE::UAF::FInjectionInfo::GetDefaultInjectionSite() const
```

AST · строки 25–28

```
27 Возвращает DefaultInjectionSite
```

<a id="sym-343612"></a>

## UE::UAF::FInjectionInfo::FindInjectionSite

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionInfo.h, строка 33 · prototype

```
FAnimNextVariableReference UE::UAF::FInjectionInfo::FindInjectionSite(const FInjectionSite & InSite) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343608)

Комментарий исходника

```
Find an injectable graph variable by name.
@param   InSite            The injection site.
@return The actual injection site we found (in the case an injection site of None was passed)
```

<a id="sym-343613"></a>

## UE::UAF::FInjectionInfo::CacheInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionInfo.h, строка 36 · prototype

```
void UE::UAF::FInjectionInfo::CacheInfo() const
```

[Разбор связанной реализации](symbols-0344.md#sym-343607)

<a id="sym-343614"></a>

## UUAFInjectionLibrary::IsSlotActive

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionLibrary.cpp, строка 10 · function

```
bool UUAFInjectionLibrary::IsSlotActive(const UUAFComponent * UAFComponent,FName SlotNodeName)
```

AST · строки 10–39

```
12 Если (UAFComponent && SlotNodeName != NAME_None)
14   Если (const AActor* UAFActor = UAFComponent->GetOwner())
16     Если (const USkeletalMeshComponent* SkeletalMeshComponent = UAFActor->FindComponentByClass<USkeletalMeshComponent>())
18       Если (SkeletalMeshComponent->bEnableAnimation)
20         Возвращает false
23       Если (const UAnimInstance* UsedAnimInstance = SkeletalMeshComponent->GetAnimInstance())
25         Перебор — for (const FAnimMontageInstance* MontageInstance : UsedAnimInstance->MontageInstances)
27           Если (MontageInstance->IsActive() && MontageInstance->Montage->IsValidSlot(SlotNodeName))
30             Возвращает true
38 Возвращает false
```

<a id="sym-343615"></a>

## UE::UAF::FInjectionRequest::Inject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 17 · function

```
bool UE::UAF::FInjectionRequest::Inject(FInjectionRequestArgs && InRequestArgs,FInjectionLifetimeEvents && InLifetimeEvents,UObject * InHost,FUAFWeakSystemReference InReference)
```

AST · строки 17–59

```
19 Вызывает check(IsInGameThread())
20 Если (InHost == nullptr || !InReference.IsValid())
22   Вызывает UE_LOGF(LogAnimation, Warning, "FInjectionRequest::Inject: Failed to inject - Provided host or system reference are not valid.")
23   Возвращает false
26 Если (Status != EInjectionStatus::None)
28   Вызывает UE_LOGF(LogAnimation, Log, "FInjectionRequest::Inject: Failed to inject - Request is already playing, can not play again.")
29   Возвращает false
32 Если (!ValidateArgs(InRequestArgs))
34   Вызывает UE_LOGF(LogAnimation, Warning, "FInjectionRequest::Inject: Failed to inject - Args are not valid.")
35   Возвращает false
38 Объявляет — UWorld* World = InHost->GetWorld();
39 Если (World == nullptr)
41   Вызывает UE_LOGF(LogAnimation, Warning, "FInjectionRequest::Inject: Failed to inject - No valid World to play in.")
42   Возвращает false
45 Записывает в RequestArgs значение MoveTemp(InRequestArgs)
46 Записывает в LifetimeEvents значение MoveTemp(InLifetimeEvents)
47 Записывает в WeakHost значение InHost
48 Записывает в Reference значение InReference
49 Записывает в Status значение EInjectionStatus::Pending
51 Объявляет — auto InjectEvent = MakeTraitEvent<FInjection_InjectEvent>();
52 Записывает в InjectEvent->Request значение AsShared()
54 Вызывает Reference.QueueInputTraitEvent(InjectEvent)
56 Записывает в InjectionEvent значение InjectEvent
58 Возвращает true
```

<a id="sym-343616"></a>

## UE::UAF::FInjectionRequest::Uninject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 61 · function

```
void UE::UAF::FInjectionRequest::Uninject()
```

AST · строки 61–86

```
63 Вызывает check(IsInGameThread())
64 Если (!EnumHasAnyFlags(Status, EInjectionStatus::Playing))
66   Вызывает UE_LOGF(LogAnimation, Log, "FInjectionRequest::Uninject: Could not uninject - The request is not playing.")
67   Завершает вызов без значения
69 Иначе
69   Если (EnumHasAnyFlags(Status, EInjectionStatus::Interrupted))
71     Вызывает UE_LOGF(LogAnimation, Log, "FInjectionRequest::Uninject: Could not uninject - The request has already been interrupted.")
72     Завершает вызов без значения
76 Если (TSharedPtr<FAnimNextTraitEvent> PinnedInjectionEvent = InjectionEvent.Pin())
78   Вызывает PinnedInjectionEvent->MarkConsumed()
79   Записывает в InjectionEvent значение nullptr
82 Объявляет — auto UninjectEvent = MakeTraitEvent<FInjection_UninjectEvent>();
83 Записывает в UninjectEvent->Request значение AsShared()
85 Вызывает Reference.QueueInputTraitEvent(UninjectEvent)
```

<a id="sym-343617"></a>

## UE::UAF::FInjectionRequest::ValidateArgs

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 88 · function

```
bool UE::UAF::FInjectionRequest::ValidateArgs(const FInjectionRequestArgs & InRequestArgs)
```

AST · строки 88–114

```
90 Выбор ветви — switch(InRequestArgs.Type)
92   Ветка EAnimNextInjectionType::InjectObject
93     Если (InRequestArgs.Site.DesiredSite.IsNone())
95       Вызывает UE_LOGFMT(LogAnimation, Warning, "FInjectionRequest::ValidateArgs: Missing injection site")
96       Возвращает false
98     Если (InRequestArgs.Object == nullptr)
100       Вызывает UE_LOGFMT(LogAnimation, Warning, "FInjectionRequest::ValidateArgs: Missing object")
101       Возвращает false
103     Выходит из ближайшего цикла или switch — break;
104   Ветка EAnimNextInjectionType::EvaluationModifier
105     Если (InRequestArgs.Object != nullptr)
107       Вызывает UE_LOGFMT(LogAnimation, Warning, "FInjectionRequest::ValidateArgs: Object provided when injecting evaluation modifier")
108       Возвращает false
110     Выходит из ближайшего цикла или switch — break;
113 Возвращает true
```

<a id="sym-343618"></a>

## UE::UAF::FInjectionRequest::GetArgs

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 116 · function

```
const FInjectionRequestArgs & UE::UAF::FInjectionRequest::GetArgs() const
```

Границы Ctags · строки 116–119

```
118 Возвращает RequestArgs
```

<a id="sym-343619"></a>

## UE::UAF::FInjectionRequest::GetMutableArgs

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 121 · function

```
FInjectionRequestArgs & UE::UAF::FInjectionRequest::GetMutableArgs()
```

Границы Ctags · строки 121–124

```
123 Возвращает RequestArgs
```

<a id="sym-343620"></a>

## UE::UAF::FInjectionRequest::GetLifetimeEvents

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 126 · function

```
const FInjectionLifetimeEvents & UE::UAF::FInjectionRequest::GetLifetimeEvents() const
```

Границы Ctags · строки 126–129

```
128 Возвращает LifetimeEvents
```

<a id="sym-343621"></a>

## UE::UAF::FInjectionRequest::GetMutableLifetimeEvents

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 131 · function

```
FInjectionLifetimeEvents & UE::UAF::FInjectionRequest::GetMutableLifetimeEvents()
```

Границы Ctags · строки 131–134

```
133 Возвращает LifetimeEvents
```

<a id="sym-343622"></a>

## UE::UAF::FInjectionRequest::GetStatus

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 136 · function

```
EInjectionStatus UE::UAF::FInjectionRequest::GetStatus() const
```

AST · строки 136–140

```
138 Вызывает check(IsInGameThread())
139 Возвращает Status
```

<a id="sym-343623"></a>

## UE::UAF::FInjectionRequest::GetTimelineState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 142 · function

```
const FTimelineState & UE::UAF::FInjectionRequest::GetTimelineState() const
```

Границы Ctags · строки 142–147

```
144 Вызывает check(IsInGameThread())
145 Вызывает ensureMsgf(RequestArgs.bTrackTimelineProgress, TEXT("Attempting to query the timeline state of an injection request that isn't tracking the timeline progress"))
146 Возвращает TimelineState
```

<a id="sym-343624"></a>

## UE::UAF::FInjectionRequest::HasExpired

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 149 · function

```
bool UE::UAF::FInjectionRequest::HasExpired() const
```

AST · строки 149–153

```
151 Вызывает check(IsInGameThread())
152 Возвращает EnumHasAnyFlags(Status, EInjectionStatus::Expired)
```

<a id="sym-343625"></a>

## UE::UAF::FInjectionRequest::HasCompleted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 155 · function

```
bool UE::UAF::FInjectionRequest::HasCompleted() const
```

AST · строки 155–159

```
157 Вызывает check(IsInGameThread())
158 Возвращает EnumHasAnyFlags(Status, EInjectionStatus::Completed)
```

<a id="sym-343626"></a>

## UE::UAF::FInjectionRequest::IsPlaying

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 161 · function

```
bool UE::UAF::FInjectionRequest::IsPlaying() const
```

AST · строки 161–165

```
163 Вызывает check(IsInGameThread())
164 Возвращает EnumHasAnyFlags(Status, EInjectionStatus::Playing)
```

<a id="sym-343627"></a>

## UE::UAF::FInjectionRequest::IsBlendingOut

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 167 · function

```
bool UE::UAF::FInjectionRequest::IsBlendingOut() const
```

AST · строки 167–171

```
169 Вызывает check(IsInGameThread())
170 Возвращает EnumHasAnyFlags(Status, EInjectionStatus::BlendingOut)
```

<a id="sym-343628"></a>

## UE::UAF::FInjectionRequest::WasInterrupted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 173 · function

```
bool UE::UAF::FInjectionRequest::WasInterrupted() const
```

AST · строки 173–177

```
175 Вызывает check(IsInGameThread())
176 Возвращает EnumHasAnyFlags(Status, EInjectionStatus::Interrupted)
```

<a id="sym-343629"></a>

## UE::UAF::FInjectionRequest::OnStatusUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 179 · function

```
void UE::UAF::FInjectionRequest::OnStatusUpdate(EInjectionStatus NewStatus)
```

AST · строки 179–214

```
181 Вызывает check(IsInGameThread())
182 Выбор ветви — switch (NewStatus)
184   Ветка EInjectionStatus::Playing
185     Вызывает ensureMsgf(Status == EInjectionStatus::Pending, TEXT("Expected Injection status to be pending, found: %u"), (uint32)Status)
186     Записывает в Status значение NewStatus
187     Вызывает LifetimeEvents.OnStarted.ExecuteIfBound(*this)
188     Выходит из ближайшего цикла или switch — break;
189   Ветка EInjectionStatus::Playing | EInjectionStatus::Interrupted
190     Вызывает ensureMsgf(EnumHasAnyFlags(Status, EInjectionStatus::Playing), TEXT("Expected Injection status to be playing, found: %u"), (uint32)Status)
191     Вызывает EnumAddFlags(Status, EInjectionStatus::Interrupted)
192     Вызывает LifetimeEvents.OnInterrupted.ExecuteIfBound(*this)
193     Выходит из ближайшего цикла или switch — break;
194   Ветка EInjectionStatus::BlendingOut
195     Вызывает ensureMsgf(EnumHasAnyFlags(Status, EInjectionStatus::Playing), TEXT("Expected Injection status to be playing, found: %u"), (uint32)Status)
196     Вызывает EnumAddFlags(Status, EInjectionStatus::BlendingOut)
197     Вызывает LifetimeEvents.OnBlendingOut.ExecuteIfBound(*this)
198     Выходит из ближайшего цикла или switch — break;
199   Ветка EInjectionStatus::Completed
200     Вызывает ensureMsgf(EnumHasAnyFlags(Status, EInjectionStatus::Playing), TEXT("Expected Injection status to be playing, found: %u"), (uint32)Status)
202     Записывает в Status значение EInjectionStatus::Completed | (Status & EInjectionStatus::Interrupted)
203     Вызывает LifetimeEvents.OnCompleted.ExecuteIfBound(*this)
204     Выходит из ближайшего цикла или switch — break;
205   Ветка EInjectionStatus::Expired
206     Вызывает ensureMsgf(Status == EInjectionStatus::Pending, TEXT("Expected Injection status to be pending, found: %u"), (uint32)Status)
207     Записывает в Status значение NewStatus
208     Вызывает LifetimeEvents.OnCompleted.ExecuteIfBound(*this)
209     Выходит из ближайшего цикла или switch — break;
210   Ветка default
211     Вызывает ensureMsgf(false, TEXT("Unsupported Injection status update value: %u"), (uint32)NewStatus)
212     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-343630"></a>

## UE::UAF::FInjectionRequest::OnTimelineUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 216 · function

```
void UE::UAF::FInjectionRequest::OnTimelineUpdate(const FTimelineState & NewTimelineState)
```

AST · строки 216–220

```
218 Вызывает check(IsInGameThread())
219 Записывает в TimelineState значение NewTimelineState
```

<a id="sym-343631"></a>

## UE::UAF::FInjectionRequest::ExternalAddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 222 · function

```
void UE::UAF::FInjectionRequest::ExternalAddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 222–225

```
224 Вызывает AddReferencedObjects(Collector)
```

<a id="sym-343632"></a>

## UE::UAF::FInjectionRequest::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 227 · function

```
void UE::UAF::FInjectionRequest::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 227–230

```
229 Вызывает Collector.AddPropertyReferencesWithStructARO(FInjectionRequestArgs::StaticStruct(), &RequestArgs)
```

<a id="sym-343633"></a>

## UE::UAF::FInjectionRequest::QueueTask

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 232 · function

```
void UE::UAF::FInjectionRequest::QueueTask(FUniqueInstanceTask && InTask)
```

AST · строки 232–235

```
234 Вызывает TaskQueue.Enqueue(MoveTemp(InTask))
```

<a id="sym-343634"></a>

## UE::UAF::FInjectionRequest::FlushTasks

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionRequest.cpp, строка 237 · function

```
void UE::UAF::FInjectionRequest::FlushTasks(const FInstanceTaskContext & InContext)
```

AST · строки 237–246

```
240 Цикл с условием — while (!TaskQueue.IsEmpty())
242   Объявляет — TOptional<FUniqueInstanceTask> Task = TaskQueue.Dequeue();
243   Вызывает check(Task.IsSet())
244   Вызывает Task.GetValue()(InContext)
```

<a id="sym-343635"></a>

## FAnimNextInjectionSite::Serialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSite.cpp, строка 9 · function

```
bool FAnimNextInjectionSite::Serialize(FArchive & Ar)
```

AST · строки 9–13

```
11 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
12 Возвращает false
```

<a id="sym-343636"></a>

## FAnimNextInjectionSite::PostSerialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSite.cpp, строка 15 · function

```
void FAnimNextInjectionSite::PostSerialize(const FArchive & Ar)
```

AST с фрагментами · строки 15–23

```
17 Если (Ar.IsLoading() && Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimNextVariableReferences)
19   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS DesiredSite = FAnimNextVariableReference(DesiredSiteName_DEPRECATED);
21   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-343637"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSiteTrait.cpp, строка 43 · function

```
FInjectionSiteTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FInjectionSiteTrait,TRAIT_INTERFACE_ENUMERATOR,TRAIT_REQUIRED_INTERFACE_ENUMERATOR,TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 43–52

```
50 Записывает в Request значение InRequest
51 Записывает в State значение InState
```

<a id="sym-343638"></a>

## UE::UAF::FInjectionSiteTrait::FInjectionTracker::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSiteTrait.cpp, строка 54 · function

```
void UE::UAF::FInjectionSiteTrait::FInjectionTracker::Reset()
```

Границы Ctags · строки 54–58

```
56 Записывает в Request значение FInjectionRequestPtr()
57 Записывает в State значение EInjectionTrackerState::Inactive
```

<a id="sym-343639"></a>

## UE::UAF::FInjectionSiteTrait::FInstanceData::Construct

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSiteTrait.cpp, строка 60 · function

```
void UE::UAF::FInjectionSiteTrait::FInstanceData::Construct(const FExecutionContext & Context,const FTraitBinding & Binding)
```

Границы Ctags · строки 60–68

```
62 Вызывает FTrait::FInstanceData::Construct(Context, Binding)
64 Если (FAnimNextModuleInstance* ModuleInstance = Context.GetRootGraphInstance().GetModuleInstance())
66   Операция — (void)ModuleInstance->GetOrAddComponent<FAnimNextModuleInjectionComponent>()
```

<a id="sym-343640"></a>

## UE::UAF::FInjectionSiteTrait::TrackPendingInjectionRequest

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSiteTrait.cpp, строка 70 · function

```
void UE::UAF::FInjectionSiteTrait::TrackPendingInjectionRequest(int32 InChildIndex,FInstanceData & InstanceData)
```

AST · строки 70–79

```
73 Если (ensure(InstanceData.PendingTracker.State != EInjectionTrackerState::Inactive))
75   Вызывает InstanceData.InjectionTrackers.SetNum(FMath::Max(InstanceData.InjectionTrackers.Num(), InChildIndex + 1), EAllowShrinking::No)
76   Записывает в InstanceData.InjectionTrackers[InChildIndex] значение InstanceData.PendingTracker
77   Вызывает InstanceData.PendingTracker.Reset()
```

<a id="sym-343641"></a>

## UE::UAF::FInjectionSiteTrait::OnInjectEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSiteTrait.cpp, строка 81 · function

```
ETraitStackPropagation UE::UAF::FInjectionSiteTrait::OnInjectEvent(const FExecutionContext & Context,FTraitBinding & Binding,FInjection_InjectEvent & Event) const
```

AST · строки 81–102

```
83 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
84 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
85 Объявляет — const FAnimNextAnimGraph& Graph = SharedData->GetGraph(Binding);
88 Вызывает ensure(Event.SerialNumber != 0)
89 Если (Graph.InjectionData.InjectionSerialNumber == Event.SerialNumber)
91   Объявляет — const FAnimNextInjectionRequestArgs& RequestArgs = Event.Request->GetArgs();
92   Вызывает ensureMsgf(!InstanceData->PendingRequest.IsValid(), TEXT("Injection site %s already contained a pending request, it will be overwritten"), *RequestArgs.Site.DesiredSite.GetName().ToString())
95   Вызывает InstanceData->PendingRequest.Reset()
96   Записывает в InstanceData->PendingRequest.Request значение Event.Request
98   Вызывает Event.MarkConsumed()
101 Возвращает ETraitStackPropagation::Continue
```

<a id="sym-343642"></a>

## UE::UAF::FInjectionSiteTrait::OnUninjectEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSiteTrait.cpp, строка 104 · function

```
ETraitStackPropagation UE::UAF::FInjectionSiteTrait::OnUninjectEvent(const FExecutionContext & Context,FTraitBinding & Binding,FInjection_UninjectEvent & Event) const
```

AST · строки 104–122

```
106 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
107 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
108 Объявляет — const FAnimNextAnimGraph& Graph = SharedData->GetGraph(Binding);
111 Вызывает ensure(Event.SerialNumber != 0)
112 Если (Graph.InjectionData.InjectionSerialNumber == Event.SerialNumber)
115   Вызывает InstanceData->PendingRequest.Reset()
116   Записывает в InstanceData->PendingRequest.bStop значение true
118   Вызывает Event.MarkConsumed()
121 Возвращает ETraitStackPropagation::Continue
```

<a id="sym-343643"></a>

## UE::UAF::FInjectionSiteTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSiteTrait.cpp, строка 124 · function

```
void UE::UAF::FInjectionSiteTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 124–375

```
126 Объявляет — auto TranslateBlendMode = [](EAnimNextInjectionBlendMode InBlendMode) { switch(InBlendMode) { case EAnimNextInjectionBlendMode::Standard: return IBlendStack::EBlendMode::Standard; case EAnimNextInjectionBlendMode::Inertialization: return IBlendStack::EBlendMode::Inertialization; default: checkNoEntry(); break; } return IBlendStack::EBlendMode::Standard; };
141 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
142 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
144 Объявляет — TTraitBinding<IBlendStack> BlendStackTrait;
145 Вызывает ensure(Binding.GetStackInterface(BlendStackTrait))
147 Объявляет — IBlendStack::FGraphRequestPtr ActiveGraph = nullptr;
148 Объявляет — int32 ActiveChildIndex = BlendStackTrait.GetActiveGraph(Context, ActiveGraph);
149 Объявляет — const bool bHasActiveSubGraph = ActiveGraph != nullptr;
151 Объявляет — const FAnimNextAnimGraph& Graph = SharedData->GetGraph(Binding);
152 Объявляет — const bool bInjectionSiteChanged = !Graph.IsEqualForInjectionSiteChange(InstanceData->CachedGraph);
153 Если (bInjectionSiteChanged)
155   Записывает в InstanceData->CachedGraph значение Graph
158 Объявляет — bool bJustTransitioned = false;
159 Если (InstanceData->PendingRequest.IsValid() || bInjectionSiteChanged || !bHasActiveSubGraph)
162   Объявляет — const FInjectionRequestPtr Request = InstanceData->PendingRequest.Request;
163   Вызывает InstanceData->PendingRequest.Reset()
165   Объявляет — bool bRequestValid = false;
166   Объявляет — IBlendStack::FGraphRequest BlendStackRequest;
167   Объявляет — EInjectionTrackerState State = EInjectionTrackerState::Inactive;
168   Если (Request && Request->GetArgs().Object)
171     Записывает в State значение EInjectionTrackerState::ActiveEvent
173     Объявляет — FAnimNextInjectionRequestArgs& RequestArgs = Request->GetMutableArgs();
174     Записывает в BlendStackRequest.Type значение IBlendStack::EGraphRequestType::Owned
175     Записывает в BlendStackRequest.FactoryParams значение MoveTemp(RequestArgs.FactoryParams)
176     Записывает в BlendStackRequest.AnimationGraph значение IGraphFactory::GetOrBuildGraph(Context, Binding, RequestArgs.Object, BlendStackRequest.FactoryParams)
177     Записывает в bRequestValid значение BlendStackRequest.AnimationGraph != nullptr
178     Записывает в BlendStackRequest.BlendArgs значение RequestArgs.BlendInSettings.Blend
179     Записывает в BlendStackRequest.BlendMode значение TranslateBlendMode(RequestArgs.BlendInSettings.BlendMode)
181   Иначе
181     Если (Graph.Asset)
184       Записывает в State значение EInjectionTrackerState::ActivePin
186       Записывает в BlendStackRequest.Type значение IBlendStack::EGraphRequestType::Owned
187       Записывает в BlendStackRequest.AnimationGraph значение IGraphFactory::GetOrBuildGraph(Context, Binding, Graph.Asset, BlendStackRequest.FactoryParams)
188       Записывает в bRequestValid значение BlendStackRequest.AnimationGraph != nullptr
189       Объявляет — const FAnimNextInjectionBlendSettings& DefaultBlendInSettings = SharedData->GetDefaultBlendInSettings(Binding);
190       Записывает в BlendStackRequest.BlendArgs значение DefaultBlendInSettings.Blend
191       Записывает в BlendStackRequest.BlendMode значение TranslateBlendMode(DefaultBlendInSettings.BlendMode)
193     Иначе
196       Записывает в State значение EInjectionTrackerState::ActiveSource
198       Записывает в bRequestValid значение true
199       Записывает в BlendStackRequest.Type значение IBlendStack::EGraphRequestType::Child
200       Записывает в BlendStackRequest.ChildPtr значение Context.AllocateNodeInstance(Binding, SharedData->Source)
202       Объявляет — const FAnimNextInjectionBlendSettings& DefaultBlendInSettings = SharedData->GetDefaultBlendInSettings(Binding);
203       Записывает в BlendStackRequest.BlendArgs значение DefaultBlendInSettings.Blend
204       Записывает в BlendStackRequest.BlendMode значение TranslateBlendMode(DefaultBlendInSettings.BlendMode)
207   Если (bRequestValid)
209     Если (bHasActiveSubGraph)
211       Вызывает ensure(InstanceData->InjectionTrackers.IsValidIndex(ActiveChildIndex))
214       Объявляет — const FInjectionTracker& ActiveInjectionTracker = InstanceData->InjectionTrackers[ActiveChildIndex];
215       Если (ActiveInjectionTracker.State == EInjectionTrackerState::ActiveEvent)
217         Объявляет — auto StatusUpdateEvent = MakeTraitEvent<FInjection_StatusUpdateEvent>();
218         Записывает в StatusUpdateEvent->Request значение ActiveInjectionTracker.Request
219         Записывает в StatusUpdateEvent->Status значение EInjectionStatus::Playing | EInjectionStatus::Interrupted
221         Вызывает Context.RaiseOutputTraitEvent(StatusUpdateEvent)
224     Иначе
229       Записывает в BlendStackRequest.BlendArgs.BlendTime значение 0.0f
233     Вызывает InstanceData->PendingTracker.Initialize(Request, State)
234     Записывает в ActiveChildIndex значение BlendStackTrait.PushGraph(Context, MoveTemp(BlendStackRequest))
237     Вызывает ensure(!InstanceData->PendingTracker.IsRequestValid())
238     Вызывает ensure(InstanceData->InjectionTrackers.IsValidIndex(ActiveChildIndex) && InstanceData->InjectionTrackers[ActiveChildIndex].Request == Request && InstanceData->InjectionTrackers[ActiveChildIndex].State == State)
242     Записывает в bJustTransitioned значение true
246 Объявляет — float CurrentRequestTimeLeft = FLT_MAX;
248 Объявляет — const int32 NumInjectionTrackers = InstanceData->InjectionTrackers.Num();
249 Цикл — for (int32 TrackerIndex = 0; TrackerIndex < NumInjectionTrackers; ++TrackerIndex)
251   Объявляет — const FInjectionTracker& InjectionTracker = InstanceData->InjectionTrackers[TrackerIndex];
252   Если (InjectionTracker.State != EInjectionTrackerState::ActiveEvent)
254     Переходит к следующей итерации — continue;
258   Объявляет — FAnimNextGraphInstance* GraphInstance = BlendStackTrait.GetGraphInstance(Context, TrackerIndex);
259   Вызывает check(GraphInstance != nullptr)
260   Объявляет — FInstanceTaskContext TaskContext(*GraphInstance);
261   Вызывает InjectionTracker.Request->FlushTasks(TaskContext)
264   Объявляет — TTraitBinding<ITimeline> TimelineTrait;
265   Если (Binding.GetStackInterface(TimelineTrait))
267     Объявляет — FTimelineState ChildState;
268     Вызывает ensure(TimelineTrait.GetState(Context, ChildState))
272     Если (ActiveChildIndex == TrackerIndex && !(ChildState.IsLooping() || !ChildState.IsFinite()))
274       Объявляет — const float ChildCurrentPosition = ChildState.GetPosition();
275       Объявляет — const float ChildNextPosition = ChildCurrentPosition + (TraitState.GetDeltaTime() * ChildState.GetPlayRate());
276       Объявляет — const float TimeToEnd = ChildNextPosition >= ChildCurrentPosition ? // Is moving forward? ChildState.GetDuration() - ChildNextPosition : ChildNextPosition;
281       Записывает в CurrentRequestTimeLeft значение TimeToEnd
285     Если (InjectionTracker.Request->GetArgs().bTrackTimelineProgress)
287       Объявляет — auto TimelineUpdateEvent = MakeTraitEvent<FInjection_TimelineUpdateEvent>();
288       Записывает в TimelineUpdateEvent->Request значение InjectionTracker.Request
296       Записывает в TimelineUpdateEvent->TimelineState значение ChildState
298       Вызывает Context.RaiseOutputTraitEvent(TimelineUpdateEvent)
304 Если (!bJustTransitioned && ActiveChildIndex != INDEX_NONE)
306   Объявляет — const FInjectionTracker& ActiveInjectionTracker = InstanceData->InjectionTrackers[ActiveChildIndex];
307   Если (ActiveInjectionTracker.State == EInjectionTrackerState::ActiveEvent)
309     Объявляет — const FAnimNextInjectionRequestArgs& RequestArgs = ActiveInjectionTracker.Request->GetArgs();
311     Объявляет — const float BlendOutTime = RequestArgs.BlendOutSettings.Blend.BlendTime;
314     Если (ActiveInjectionTracker.Request->GetArgs().LifetimeType == EAnimNextInjectionLifetimeType::Auto && CurrentRequestTimeLeft <= BlendOutTime)
319       Объявляет — auto StatusUpdateEvent = MakeTraitEvent<FInjection_StatusUpdateEvent>();
320       Записывает в StatusUpdateEvent->Request значение ActiveInjectionTracker.Request
321       Записывает в StatusUpdateEvent->Status значение EInjectionStatus::BlendingOut
323       Вызывает Context.RaiseOutputTraitEvent(StatusUpdateEvent)
327       Объявляет — bool bBlendedToPin = false;
328       Если (Graph.Asset != nullptr)
331         Объявляет — bool bRequestValid = true;
332         Объявляет — IBlendStack::FGraphRequest BlendStackRequest;
333         Записывает в BlendStackRequest.Type значение IBlendStack::EGraphRequestType::Owned
334         Записывает в BlendStackRequest.AnimationGraph значение IGraphFactory::GetOrBuildGraph(Context, Binding, Graph.Asset, BlendStackRequest.FactoryParams)
335         Записывает в bRequestValid значение BlendStackRequest.AnimationGraph != nullptr
336         Записывает в BlendStackRequest.BlendArgs.BlendTime значение BlendOutTime
337         Записывает в BlendStackRequest.BlendMode значение TranslateBlendMode(RequestArgs.BlendOutSettings.BlendMode)
339         Если (bRequestValid)
341           Вызывает InstanceData->PendingTracker.Initialize(FInjectionRequestPtr(), EInjectionTrackerState::ActivePin)
342           Записывает в ActiveChildIndex значение BlendStackTrait.PushGraph(Context, MoveTemp(BlendStackRequest))
345           Вызывает ensure(InstanceData->InjectionTrackers.IsValidIndex(ActiveChildIndex) && InstanceData->InjectionTrackers[ActiveChildIndex].Request == FInjectionRequestPtr() && InstanceData->InjectionTrackers[ActiveChildIndex].State == EInjectionTrackerState::ActivePin)
349           Записывает в bBlendedToPin значение true
353       Если (!bBlendedToPin)
356         Объявляет — IBlendStack::FGraphRequest BlendStackRequest;
357         Записывает в BlendStackRequest.Type значение IBlendStack::EGraphRequestType::Child
358         Записывает в BlendStackRequest.ChildPtr значение Context.AllocateNodeInstance(Binding, SharedData->Source)
359         Записывает в BlendStackRequest.BlendArgs.BlendTime значение BlendOutTime
361         Вызывает InstanceData->PendingTracker.Initialize(FInjectionRequestPtr(), EInjectionTrackerState::ActiveSource)
362         Записывает в ActiveChildIndex значение BlendStackTrait.PushGraph(Context, MoveTemp(BlendStackRequest))
365         Вызывает ensure(InstanceData->InjectionTrackers.IsValidIndex(ActiveChildIndex) && InstanceData->InjectionTrackers[ActiveChildIndex].Request == FInjectionRequestPtr() && InstanceData->InjectionTrackers[ActiveChildIndex].State == EInjectionTrackerState::ActiveSource)
374 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
```

<a id="sym-343644"></a>

## UE::UAF::FInjectionSiteTrait::PreUpdate::__anonf99705cb0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSiteTrait.cpp, строка 127 · function

```
UE::UAF::FInjectionSiteTrait::PreUpdate::__anonf99705cb0102(EAnimNextInjectionBlendMode InBlendMode)
```

Лямбда AST · строки 127–139

```
126 Захват лямбды — []
128 Выбор ветви — switch(InBlendMode)
130   Ветка EAnimNextInjectionBlendMode::Standard
131     Возвращает IBlendStack::EBlendMode::Standard
132   Ветка EAnimNextInjectionBlendMode::Inertialization
133     Возвращает IBlendStack::EBlendMode::Inertialization
134   Ветка default
135     Вызывает checkNoEntry()
136     Выходит из ближайшего цикла или switch — break;
138 Возвращает IBlendStack::EBlendMode::Standard
```

<a id="sym-343645"></a>

## UE::UAF::FInjectionSiteTrait::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSiteTrait.cpp, строка 377 · function

```
void UE::UAF::FInjectionSiteTrait::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 377–396

```
379 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
380 Вызывает TrackPendingInjectionRequest(ChildIndex, *InstanceData)
381 Если (ensure(InstanceData->InjectionTrackers.IsValidIndex(ChildIndex)))
383   Объявляет — FInjectionTracker& InjectionTracker = InstanceData->InjectionTrackers[ChildIndex];
384   Если (InjectionTracker.State == EInjectionTrackerState::ActiveEvent)
387     Объявляет — auto StatusUpdateEvent = MakeTraitEvent<FInjection_StatusUpdateEvent>();
388     Записывает в StatusUpdateEvent->Request значение InjectionTracker.Request
389     Записывает в StatusUpdateEvent->Status значение EInjectionStatus::Playing
390     Вызывает Context.RaiseOutputTraitEvent(StatusUpdateEvent)
395 Вызывает IDiscreteBlend::OnBlendInitiated(Context, Binding, ChildIndex)
```

<a id="sym-343646"></a>

## UE::UAF::FInjectionSiteTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSiteTrait.cpp, строка 398 · function

```
void UE::UAF::FInjectionSiteTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 398–419

```
400 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
401 Если (ChildIndex != INDEX_NONE && ensure(InstanceData->InjectionTrackers.IsValidIndex(ChildIndex)))
403   Объявляет — FInjectionTracker& InjectionTracker = InstanceData->InjectionTrackers[ChildIndex];
404   Если (InjectionTracker.State == EInjectionTrackerState::ActiveEvent)
407     Объявляет — auto StatusUpdateEvent = MakeTraitEvent<FInjection_StatusUpdateEvent>();
408     Записывает в StatusUpdateEvent->Request значение InjectionTracker.Request
409     Записывает в StatusUpdateEvent->Status значение EInjectionStatus::Completed
410     Вызывает Context.RaiseOutputTraitEvent(StatusUpdateEvent)
414   Вызывает InjectionTracker.Reset()
418 Вызывает IDiscreteBlend::OnBlendTerminated(Context, Binding, ChildIndex)
```

<a id="sym-343647"></a>

## UE::UAF::FInjectionSiteTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSiteTrait.cpp, строка 421 · function

```
void UE::UAF::FInjectionSiteTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 421–439

```
423 Вызывает IGarbageCollection::AddReferencedObjects(Context, Binding, Collector)
425 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
427 Если (InstanceData->PendingRequest.Request)
429   Вызывает InstanceData->PendingRequest.Request->AddReferencedObjects(Collector)
432 Перебор — for (FInjectionTracker& InjectionTracker : InstanceData->InjectionTrackers)
434   Если (InjectionTracker.Request)
436     Вызывает InjectionTracker.Request->AddReferencedObjects(Collector)
```

<a id="sym-343648"></a>

## UE::UAF::FInjectionSiteTrait::PreEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSiteTrait.cpp, строка 441 · function

```
void UE::UAF::FInjectionSiteTrait::PreEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 441–453

```
444 Вызывает IEvaluate::PreEvaluate(Context, Binding)
447 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
448 Объявляет — const FAnimNextAnimGraph& Graph = SharedData->GetGraph(Binding);
449 Если (TSharedPtr<IEvaluationModifier> EvaluationModifier = Graph.InjectionData.EvaluationModifier.Pin())
451   Вызывает EvaluationModifier->PreEvaluate(Context)
```

<a id="sym-343649"></a>

## UE::UAF::FInjectionSiteTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionSiteTrait.cpp, строка 455 · function

```
void UE::UAF::FInjectionSiteTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 455–467

```
458 Вызывает IEvaluate::PostEvaluate(Context, Binding)
461 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
462 Объявляет — const FAnimNextAnimGraph& Graph = SharedData->GetGraph(Binding);
463 Если (TSharedPtr<IEvaluationModifier> EvaluationModifier = Graph.InjectionData.EvaluationModifier.Pin())
465   Вызывает EvaluationModifier->PostEvaluate(Context)
```

<a id="sym-343650"></a>

## UE::UAF::FInjectionUtils::Inject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionUtils.cpp, строка 11 · function

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::Inject(UUAFComponent * InComponent,FInjectionRequestArgs && InArgs,FInjectionLifetimeEvents && InLifetimeEvents)
```

AST · строки 11–14

```
13 Возвращает Inject(InComponent, InComponent->GetSystemReference(), MoveTemp(InArgs), MoveTemp(InLifetimeEvents))
```

<a id="sym-343651"></a>

## UE::UAF::FInjectionUtils::Inject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionUtils.cpp, строка 16 · function

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::Inject(UObject * InHost,FUAFWeakSystemReference InSystemReference,FInjectionRequestArgs && InArgs,FInjectionLifetimeEvents && InLifetimeEvents)
```

AST · строки 16–26

```
18 Вызывает check(IsInGameThread())
20 Объявляет — FInjectionRequestPtr Request = MakeInjectionRequest();
21 Если (Request->Inject(MoveTemp(InArgs), MoveTemp(InLifetimeEvents), InHost, InSystemReference))
23   Возвращает Request
25 Возвращает nullptr
```

<a id="sym-343652"></a>

## UE::UAF::FInjectionUtils::Uninject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionUtils.cpp, строка 28 · function

```
void UE::UAF::FInjectionUtils::Uninject(FInjectionRequestPtr InInjectionRequest)
```

AST · строки 28–35

```
30 Если (!InInjectionRequest.IsValid())
32   Завершает вызов без значения
34 Вызывает InInjectionRequest->Uninject()
```

<a id="sym-343653"></a>

## UE::UAF::FInjectionUtils::PlayAnim

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionUtils.cpp, строка 37 · function

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::PlayAnim(UUAFComponent * InComponent,const FInjectionSite & InSite,UAnimSequence * InAnimSequence,FPlayAnimArgs && InArgs,const FInjectionBlendSettings & InBlendInSettings,const FInjectionBlendSettings & InBlendOutSettings,FInjectionLifetimeEvents && InLifetimeEvents)
```

AST · строки 37–55

```
46 Возвращает PlayAnimHandle( InComponent, InComponent->GetSystemReference(), InSite, InAnimSequence, MoveTemp(InArgs), InBlendInSettings, InBlendOutSettings, MoveTemp(InLifetimeEvents))
```

<a id="sym-343654"></a>

## UE::UAF::FInjectionUtils::PlayAnimHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionUtils.cpp, строка 57 · function

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::PlayAnimHandle(UObject * InHost,FUAFWeakSystemReference InSystemReference,const FInjectionSite & InSite,UAnimSequence * InAnimSequence,FPlayAnimArgs && InArgs,const FInjectionBlendSettings & InBlendInSettings,const FInjectionBlendSettings & InBlendOutSettings,FInjectionLifetimeEvents && InLifetimeEvents)
```

AST · строки 57–97

```
67 Вызывает check(IsInGameThread())
69 Объявляет — FInjectionRequestArgs RequestArgs;
70 Записывает в RequestArgs.Site значение InSite
71 Записывает в RequestArgs.Object значение InAnimSequence
72 Записывает в RequestArgs.Type значение EAnimNextInjectionType::InjectObject
73 Записывает в RequestArgs.BlendInSettings значение InBlendInSettings
74 Записывает в RequestArgs.BlendOutSettings значение InBlendOutSettings
75 Записывает в RequestArgs.LifetimeType значение InArgs.LifetimeType
77 Если (!InArgs.FactoryParams.IsValid())
79   Вызывает RequestArgs.FactoryParams.AddTraitStruct<FSequencePlayerData>(ETraitVariableMapping::All, 0)
80   Вызывает RequestArgs.FactoryParams.AddInitializeTask([InAnimSequence, PlayRate = InArgs.PlayRate, StartPosition = InArgs.StartPosition, LoopMode = InArgs.LoopMode](const FInstanceTaskContext& InInstance) { InInstance.AccessVariablesStruct<FSequencePlayerData>([InAnimSequence, PlayRate, StartPosition, LoopMode](FSequencePlayerData& AnimSequencePlayer) { AnimSequencePlayer.AnimSequence = InAnimSequence; AnimSequencePlayer.PlayRate = PlayRate; AnimSequencePlayer.StartPosition = StartPosition; AnimSequencePlayer.LoopMode = LoopMode; }); })
91 Иначе
93   Записывает в RequestArgs.FactoryParams значение MoveTemp(InArgs.FactoryParams)
96 Возвращает Inject(InHost, InSystemReference, MoveTemp(RequestArgs), MoveTemp(InLifetimeEvents))
```

<a id="sym-343655"></a>

## UE::UAF::FInjectionUtils::PlayAnimHandle::__anon64063a630102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionUtils.cpp, строка 81 · function

```
UE::UAF::FInjectionUtils::PlayAnimHandle::__anon64063a630102(const FInstanceTaskContext& InInstance)
```

Лямбда AST · строки 81–89

```
80 Захват лямбды — [InAnimSequence, PlayRate = InArgs.PlayRate, StartPosition = InArgs.StartPosition, LoopMode = InArgs.LoopMode]
82 Вызывает InInstance.AccessVariablesStruct<FSequencePlayerData>([InAnimSequence, PlayRate, StartPosition, LoopMode](FSequencePlayerData& AnimSequencePlayer) { AnimSequencePlayer.AnimSequence = InAnimSequence; AnimSequencePlayer.PlayRate = PlayRate; AnimSequencePlayer.StartPosition = StartPosition; AnimSequencePlayer.LoopMode = LoopMode; })
```

<a id="sym-343656"></a>

## UE::UAF::FInjectionUtils::PlayAnimHandle::__anon64063a630102::__anon64063a630202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionUtils.cpp, строка 83 · function

```
UE::UAF::FInjectionUtils::PlayAnimHandle::__anon64063a630102::__anon64063a630202(FSequencePlayerData& AnimSequencePlayer)
```

Лямбда AST · строки 83–88

```
82 Захват лямбды — [InAnimSequence, PlayRate, StartPosition, LoopMode]
84 Записывает в AnimSequencePlayer.AnimSequence значение InAnimSequence
85 Записывает в AnimSequencePlayer.PlayRate значение PlayRate
86 Записывает в AnimSequencePlayer.StartPosition значение StartPosition
87 Записывает в AnimSequencePlayer.LoopMode значение LoopMode
```

<a id="sym-343657"></a>

## UE::UAF::FInjectionUtils::InjectAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionUtils.cpp, строка 99 · function

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::InjectAsset(UUAFComponent * InComponent,const FInjectionSite & InSite,UObject * InAsset,FAnimNextFactoryParams && InFactoryParams,const FInjectionBlendSettings & InBlendInSettings,const FInjectionBlendSettings & InBlendOutSettings,FInjectionLifetimeEvents && InLifetimeEvents)
```

AST · строки 99–117

```
108 Возвращает InjectAsset( InComponent, InComponent->GetSystemReference(), InSite, InAsset, MoveTemp(InFactoryParams), InBlendInSettings, InBlendOutSettings, MoveTemp(InLifetimeEvents))
```

<a id="sym-343658"></a>

## UE::UAF::FInjectionUtils::InjectAsset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionUtils.cpp, строка 119 · function

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::InjectAsset(UObject * InHost,FUAFWeakSystemReference InSystemReference,const FInjectionSite & InSite,UObject * InAsset,FAnimNextFactoryParams && InFactoryParams,const FInjectionBlendSettings & InBlendInSettings,const FInjectionBlendSettings & InBlendOutSettings,FInjectionLifetimeEvents && InLifetimeEvents)
```

AST · строки 119–140

```
129 Вызывает check(IsInGameThread())
131 Объявляет — FInjectionRequestArgs RequestArgs;
132 Записывает в RequestArgs.Site значение InSite
133 Записывает в RequestArgs.Object значение InAsset
134 Записывает в RequestArgs.Type значение EAnimNextInjectionType::InjectObject
135 Записывает в RequestArgs.BlendInSettings значение InBlendInSettings
136 Записывает в RequestArgs.BlendOutSettings значение InBlendOutSettings
137 Записывает в RequestArgs.FactoryParams значение MoveTemp(InFactoryParams)
139 Возвращает Inject(InHost, InSystemReference, MoveTemp(RequestArgs), MoveTemp(InLifetimeEvents))
```

<a id="sym-343659"></a>

## UE::UAF::FInjectionUtils::InjectEvaluationModifier

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionUtils.cpp, строка 142 · function

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::InjectEvaluationModifier(UUAFComponent * InComponent,const TSharedRef<IEvaluationModifier> & InEvaluationModifier,const FInjectionSite & InSite)
```

AST · строки 142–152

```
147 Возвращает InjectEvaluationModifier( InComponent, InComponent->GetSystemReference(), InEvaluationModifier, InSite)
```

<a id="sym-343660"></a>

## UE::UAF::FInjectionUtils::InjectEvaluationModifier

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/InjectionUtils.cpp, строка 154 · function

```
FInjectionRequestPtr UE::UAF::FInjectionUtils::InjectEvaluationModifier(UObject * InHost,FUAFWeakSystemReference InSystemReference,const TSharedRef<IEvaluationModifier> & InEvaluationModifier,const FInjectionSite & InSite)
```

AST · строки 154–168

```
160 Вызывает check(IsInGameThread())
162 Объявляет — FInjectionRequestArgs RequestArgs;
163 Записывает в RequestArgs.Site значение InSite
164 Записывает в RequestArgs.Type значение EAnimNextInjectionType::EvaluationModifier
165 Записывает в RequestArgs.EvaluationModifier значение InEvaluationModifier
167 Возвращает Inject(InHost, InSystemReference, MoveTemp(RequestArgs))
```

<a id="sym-343661"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/MontageTrait.cpp, строка 41 · function

```
FMontageTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FMontageTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 41–66

```
46 Вызывает FTrait::FInstanceData::Construct(Context, Binding)
48 Если (FAnimNextModuleInstance* ModuleInstance = Context.GetRootGraphInstance().GetModuleInstance())
51   Записывает в MontageComponent значение &ModuleInstance->GetOrAddComponent<FUAFMontageComponent>()
54 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
55 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
56 Если (!InstanceData->Source.IsValid())
58   Записывает в InstanceData->Source значение Context.AllocateNodeInstance(Binding, SharedData->Source)
61 Записывает в InstanceData->SyncGroupParams.bMatchSyncPoint значение false
62 Записывает в InstanceData->SyncGroupParams.SyncMode значение EAnimGroupSynchronizationMode::SynchronizeUsingGroupName
65 Записывает в InstanceData->SyncGroupParams.GroupRole значение EAnimGroupSynchronizationRole::AlwaysLeader
```

<a id="sym-343662"></a>

## UE::UAF::FMontageTrait::FInstanceData::ResetData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/MontageTrait.cpp, строка 68 · function

```
void UE::UAF::FMontageTrait::FInstanceData::ResetData()
```

Границы Ctags · строки 68–80

```
70 Записывает в SourceWeight значение 1.0f
71 Вызывает PoseWeights.Reset()
72 Вызывает AdditivePoseWeights.Reset()
73 Вызывает EvalTaskDataForSlot.Reset()
74 Вызывает AdditiveEvalTaskDataForSlot.Reset()
75 Вызывает BlendDataForBlendProfiles.Reset()
76 Вызывает AdditiveBlendDataForBlendProfiles.Reset()
77 Вызывает SkeletonDataForBlendProfiles.Reset()
78 Записывает в bReturnPreUpdateState значение true
79 Записывает в SyncCandidateIndex значение INDEX_NONE
```

<a id="sym-343663"></a>

## UE::UAF::FMontageTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/MontageTrait.cpp, строка 82 · function

```
void UE::UAF::FMontageTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 82–380

```
84 Вызывает IUpdate::PreUpdate(Context, Binding, TraitState)
86 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
87 Записывает в InstanceData->DeltaTime значение TraitState.GetDeltaTime()
88 Записывает в InstanceData->LastUpdateSourceWeight значение InstanceData->SourceWeight
89 Вызывает InstanceData->ResetData()
91 Объявляет — const FUAFMontageComponent* MontageComponent = InstanceData->MontageComponent;
92 Если (MontageComponent == nullptr)
94   Вызывает UAF_TRAIT_LOG(Warning, TEXT("FMontageTrait::PreUpdate: Could not update montages - There is no valid MontageComponent."))
95   Завершает вызов без значения
98 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
99 Объявляет — const FName CurrentSlotName = SharedData->GetSlotName(Binding);
100 Если (CurrentSlotName.IsNone())
102   Вызывает UAF_TRAIT_LOG(Warning, TEXT("FMontageTrait::PreUpdate: Could not update montages - Trait has not valid slot name."))
103   Завершает вызов без значения
107 Если (MontageComponent->HasActiveInertializationRequests())
109   Объявляет — const USkeleton* Skeleton = Context.GetBindingObject().IsValid() && Context.GetBindingObject()->GetSkeletalMeshAsset() ? Context.GetBindingObject()->GetSkeletalMeshAsset()->GetSkeleton() : nullptr;
113   Если (Skeleton)
115     Объявляет — const FName SlotGroupName = Skeleton->GetSlotGroupName(CurrentSlotName);
116     Если (const ::FInertializationRequest* ActiveRequest = MontageComponent->GetInertializationRequestForGroupName(SlotGroupName))
118       Объявляет — TSharedPtr<FAnimNextInertializationRequestEvent> InertializationRequestEvent = MakeTraitEvent<FAnimNextInertializationRequestEvent>();
119       Записывает в InertializationRequestEvent->Request.BlendTime значение ActiveRequest->Duration
120       Вызывает Context.RaiseOutputTraitEvent(InertializationRequestEvent)
125 Если (MontageComponent->MontageEvalData.IsEmpty())
127   Завершает вызов без значения
130 Записывает в InstanceData->bUsesBlendProfiles значение false
131 Перебор — for (const FUAFMontageEvalData& EvalData : MontageComponent->MontageEvalData)
133   Если (EvalData.ActiveBlendProfile != nullptr)
135     Записывает в InstanceData->bUsesBlendProfiles значение true
136     Выходит из ближайшего цикла или switch — break;
140 Объявляет — int32 NumBones = 0;
141 Если (InstanceData->bUsesBlendProfiles)
143   Объявляет — const TWeakObjectPtr<const USkeletalMeshComponent> RefSkelMeshComp = Context.GetBindingObject();
144   Если (RefSkelMeshComp.IsValid())
146     Записывает в NumBones значение RefSkelMeshComp->GetNumBones()
150 Объявляет — const bool bIsSyncDisabled = SharedData->GetbDisableSynchronization(Binding);
151 Объявляет — float TotalMontageWeight = 0.0f;
152 Объявляет — float TotalNonAdditiveMontageWeight = 0.0f;
153 Объявляет — float SyncCandidate_HeighestWeight = -1.0f;
154 Объявляет — int32 SyncCandidate_HeighestWeightIndex = INDEX_NONE;
155 Цикл — for (int32 EvalDataIndex = 0; EvalDataIndex < MontageComponent->MontageEvalData.Num(); ++EvalDataIndex)
157   Объявляет — const FUAFMontageEvalData& EvalData = MontageComponent->MontageEvalData[EvalDataIndex];
158   Если (EvalData.Montage != nullptr)
160     Объявляет — const UAnimMontage* const Montage = EvalData.Montage.Get();
161     Если (Montage->IsValidSlot(CurrentSlotName))
163       Если (const FAnimTrack* AnimTrack = EvalData.Montage->GetAnimationData(CurrentSlotName))
165         Объявляет — const float ClampedTime = FMath::Clamp(EvalData.MontagePosition, 0.f, AnimTrack->GetLength());
166         Если (const FAnimSegment* AnimSegment = AnimTrack->GetSegmentAtTime(ClampedTime))
168           Объявляет — float AnimPosition = 0;
169           Если (UAnimSequence* AnimSegmentSequence = Cast<UAnimSequence>(AnimSegment->GetAnimationData(ClampedTime, AnimPosition)))
171             Объявляет — const float MontageWeight = EvalData.BlendInfo.GetBlendedValue();
172             Обновляет TotalMontageWeight операцией += с MontageWeight
174             Если (AnimTrack->IsAdditive())
176               Вызывает InstanceData->AdditiveEvalTaskDataForSlot.Emplace(AnimPosition, AnimSegmentSequence)
177               Если (!InstanceData->bUsesBlendProfiles)
179                 Вызывает InstanceData->AdditivePoseWeights.Add(MontageWeight)
182             Иначе
184               Вызывает InstanceData->EvalTaskDataForSlot.Emplace(AnimPosition, AnimSegmentSequence)
185               Обновляет TotalNonAdditiveMontageWeight операцией += с MontageWeight
186               Если (!InstanceData->bUsesBlendProfiles)
188                 Вызывает InstanceData->PoseWeights.Add(MontageWeight)
192             Если (InstanceData->bUsesBlendProfiles)
194               Объявляет — FBlendSampleData& SampleBlendData = AnimTrack->IsAdditive() ? InstanceData->AdditiveBlendDataForBlendProfiles.AddDefaulted_GetRef() : InstanceData->BlendDataForBlendProfiles.AddDefaulted_GetRef();
195               Записывает в SampleBlendData.TotalWeight значение MontageWeight
196               Вызывает SampleBlendData.PerBoneBlendData.AddZeroed(NumBones)
198               Объявляет — const UBlendProfile* BlendProfile = EvalData.ActiveBlendProfile;
199               Вызывает InstanceData->SkeletonDataForBlendProfiles.Add(BlendProfile ? BlendProfile->GetSkeleton() : nullptr)
201               Операция — ;
201               Цикл — for (int32 PerBoneIndex = 0; PerBoneIndex < SampleBlendData.PerBoneBlendData.Num(); ++PerBoneIndex)
205                 Если (BlendProfile)
207                   Объявляет — const float BoneBlendScale = BlendProfile->GetBoneBlendScale(PerBoneIndex);
208                   Объявляет — const float BoneWeight = UBlendProfile::CalculateBoneWeight(BoneBlendScale, BlendProfile->GetMode(), EvalData.BlendInfo, EvalData.BlendStartAlpha, MontageWeight, false);
209                   Записывает в SampleBlendData.PerBoneBlendData[PerBoneIndex] значение BoneWeight
211                 Иначе
213                   Записывает в SampleBlendData.PerBoneBlendData[PerBoneIndex] значение MontageWeight
218             Если (!bIsSyncDisabled)
220               Объявляет — const bool bIsSynchronizationCandidate = !EvalData.Montage->SyncGroup.IsNone() && EvalData.BlendInfo.GetDesiredValue() == 0 && EvalData.BlendInfo.IsComplete() == false;
221               Если (bIsSynchronizationCandidate && MontageWeight > SyncCandidate_HeighestWeight)
223                 Записывает в SyncCandidate_HeighestWeight значение MontageWeight
224                 Записывает в SyncCandidate_HeighestWeightIndex значение EvalDataIndex
235 Если (InstanceData->bUsesBlendProfiles)
237   Если (TotalNonAdditiveMontageWeight > (1.0f + ZERO_ANIMWEIGHT_THRESH))
239     Перебор — for (FBlendSampleData& BlendSampleEntry : InstanceData->BlendDataForBlendProfiles)
241       Обновляет BlendSampleEntry.TotalWeight операцией /= с TotalNonAdditiveMontageWeight
245 Иначе
247   Если (TotalMontageWeight > (1.f + ZERO_ANIMWEIGHT_THRESH))
250     Записывает в TotalNonAdditiveMontageWeight значение 0.0f
251     Цикл — for (int32 Index = 0; Index < InstanceData->PoseWeights.Num(); ++Index)
253       Обновляет InstanceData->PoseWeights[Index] операцией /= с TotalMontageWeight
254       Обновляет TotalNonAdditiveMontageWeight операцией += с InstanceData->PoseWeights[Index]
258     Цикл — for (int32 Index = 0; Index < InstanceData->AdditivePoseWeights.Num(); ++Index)
260       Обновляет InstanceData->AdditivePoseWeights[Index] операцией /= с TotalMontageWeight
266 Записывает в InstanceData->SourceWeight значение 1.0f - FMath::Clamp(TotalNonAdditiveMontageWeight, 0.0f, 1.0f)
268 Объявляет — TArray<float> TotalBoneWeights;
269 Вызывает TotalBoneWeights.SetNumZeroed(NumBones)
270 Если (InstanceData->bUsesBlendProfiles)
273   Перебор — for (const FBlendSampleData& BlendSampleEntry : InstanceData->BlendDataForBlendProfiles)
275     Цикл — for (int32 PerBoneIndex = 0; PerBoneIndex < NumBones; ++PerBoneIndex)
277       Если (ensureMsgf(BlendSampleEntry.PerBoneBlendData.IsValidIndex(PerBoneIndex), TEXT("Montage Bone Weight Normalization: Invalid per bone blend data setup!")))
279         Обновляет TotalBoneWeights[PerBoneIndex] операцией += с BlendSampleEntry.PerBoneBlendData[PerBoneIndex]
285   Объявляет — const float NormalizeThreshold = FAnimWeight::IsRelevant(InstanceData->SourceWeight) ? (1.f + ZERO_ANIMWEIGHT_THRESH) : ZERO_ANIMWEIGHT_THRESH;
286   Цикл — for (int32 PerBoneIndex = 0; PerBoneIndex < NumBones; ++PerBoneIndex)
288     Объявляет — float NormalizedBoneTotal = 0.0f;
289     Объявляет — const float TotalBoneWeight = TotalBoneWeights[PerBoneIndex];
290     Объявляет — const int32 NumBlendSamples = InstanceData->BlendDataForBlendProfiles.Num();
291     Перебор — for (FBlendSampleData& BlendSampleEntry : InstanceData->BlendDataForBlendProfiles)
293       Если (TotalBoneWeight > NormalizeThreshold)
295         Обновляет BlendSampleEntry.PerBoneBlendData[PerBoneIndex] операцией /= с TotalBoneWeight
297       Иначе
299         Если (!FAnimWeight::IsRelevant(InstanceData->SourceWeight))
301           Записывает в BlendSampleEntry.PerBoneBlendData[PerBoneIndex] значение 1.0f / NumBlendSamples
305       Обновляет NormalizedBoneTotal операцией += с BlendSampleEntry.PerBoneBlendData[PerBoneIndex]
308     Записывает в TotalBoneWeights[PerBoneIndex] значение NormalizedBoneTotal
313 Объявляет — const bool bOnlyPlayingAdditives = InstanceData->EvalTaskDataForSlot.Num() == 0 && InstanceData->AdditiveEvalTaskDataForSlot.Num() > 0;
314 Объявляет — const bool bAlwaysUpdateSource = SharedData->GetbAlwaysUpdateSource(Binding);
315 Если ((FAnimWeight::IsRelevant(InstanceData->SourceWeight) || bAlwaysUpdateSource) && !bOnlyPlayingAdditives)
318   Если (InstanceData->bUsesBlendProfiles)
320     Вызывает InstanceData->SkeletonDataForBlendProfiles.Add(nullptr)
321     Объявляет — FBlendSampleData& SourceSampleBlendData = InstanceData->BlendDataForBlendProfiles.AddDefaulted_GetRef();
322     Записывает в SourceSampleBlendData.TotalWeight значение InstanceData->SourceWeight
323     Вызывает SourceSampleBlendData.PerBoneBlendData.SetNumZeroed(NumBones)
324     Цикл — for (int32 PerBoneIndex = 0; PerBoneIndex < NumBones; ++PerBoneIndex)
326       Записывает в SourceSampleBlendData.PerBoneBlendData[PerBoneIndex] значение 1.0f - TotalBoneWeights[PerBoneIndex]
329   Иначе
331     Вызывает InstanceData->PoseWeights.Add(InstanceData->SourceWeight)
336 Если (FNotifyFilterTrait::AreNotifiesEnabledInScope(Context))
338   Объявляет — TArray<FAnimNotifyEventReference> NotifiesForSlot;
339   Если (MontageComponent->GetActiveNotifiesForSlot(CurrentSlotName, NotifiesForSlot))
341     Если (FAnimNextModuleInstance* ModuleInstance = Context.GetRootGraphInstance().GetModuleInstance())
344       Операция — (void)ModuleInstance->GetOrAddComponent<FUAFNotifyDispatcherComponent>()
347     Объявляет — TSharedPtr<FNotifyDispatchEvent> NotifyDispatchEvent = MakeTraitEvent<FNotifyDispatchEvent>();
348     Записывает в NotifyDispatchEvent->Notifies значение MoveTemp(NotifiesForSlot)
349     Записывает в NotifyDispatchEvent->Weight значение 1.0f
350     Вызывает Context.RaiseOutputTraitEvent(NotifyDispatchEvent)
355 Если (MontageComponent->MontageEvalData.IsValidIndex(SyncCandidate_HeighestWeightIndex))
357   Объявляет — const FUAFMontageEvalData& SyncCandidateEvalData = MontageComponent->MontageEvalData[SyncCandidate_HeighestWeightIndex];
358   Объявляет — const float MontageLength = SyncCandidateEvalData.Montage->CalculateSequenceLength();
361   Если (InstanceData->PostMontageUpdateState.GetDuration() == 0.0f)
363     Объявляет — const float PreUpdatePosition = FMath::Clamp(SyncCandidateEvalData.MontagePosition - InstanceData->DeltaTime, 0.0f, MontageLength);
364     Записывает в InstanceData->PreMontageUpdateState значение FTimelineState(PreUpdatePosition, MontageLength, SyncCandidateEvalData.MontagePlayRate, false).WithDebugName(SyncCandidateEvalData.Montage->GetFName())
366   Иначе
368     Записывает в InstanceData->PreMontageUpdateState значение InstanceData->PostMontageUpdateState
371   Записывает в InstanceData->PostMontageUpdateState значение FTimelineState(SyncCandidateEvalData.MontagePosition, MontageLength, SyncCandidateEvalData.MontagePlayRate, false).WithDebugName(SyncCandidateEvalData.Montage->GetFName())
372   Записывает в InstanceData->SyncGroupParams.GroupName значение SyncCandidateEvalData.Montage->SyncGroup
373   Записывает в InstanceData->SyncCandidateIndex значение SyncCandidate_HeighestWeightIndex
376   Объявляет — const FSyncGroupParameters GroupParameters = InstanceData->SyncGroupParams;
377   Объявляет — FSyncGroupGraphInstanceComponent& SyncComponent = Context.GetOrAddComponent<FSyncGroupGraphInstanceComponent>();
378   Вызывает SyncComponent.RegisterWithGroup(GroupParameters, Binding.GetTraitPtr(), TraitState)
```

<a id="sym-343664"></a>

## UE::UAF::FMontageTrait::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/MontageTrait.cpp, строка 382 · function

```
void UE::UAF::FMontageTrait::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 382–498

```
384 Вызывает IEvaluate::PostEvaluate(Context, Binding)
386 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
387 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
388 Объявляет — const bool bAlwaysUpdateSource = SharedData->GetbAlwaysUpdateSource(Binding);
389 Объявляет — const bool bOnlyPlayingAdditives = InstanceData->EvalTaskDataForSlot.Num() == 0 && InstanceData->AdditiveEvalTaskDataForSlot.Num() > 0;
393 Если (!InstanceData->Source.IsValid() && (FAnimWeight::IsRelevant(InstanceData->SourceWeight) || bAlwaysUpdateSource || bOnlyPlayingAdditives))
395   Вызывает Context.AppendTask(FAnimNextPushReferenceKeyframeTask::MakeFromSkeleton())
398 Если (InstanceData->EvalTaskDataForSlot.IsEmpty() && InstanceData->AdditiveEvalTaskDataForSlot.IsEmpty())
400   Завершает вызов без значения
404 Объявляет — const float DeltaTime = InstanceData->DeltaTime;
405 Цикл — for (int32 EvalTaskDataIndex = InstanceData->EvalTaskDataForSlot.Num() -1; EvalTaskDataIndex >= 0; --EvalTaskDataIndex)
407   Объявляет — const FMontageEvalTaskData& TaskData = InstanceData->EvalTaskDataForSlot[EvalTaskDataIndex];
408   Если (TaskData.WeakAnimationSequence.IsValid())
410     Объявляет — FAnimNextAnimSequenceKeyframeTask Task;
411     Записывает в Task.bInterpolate значение true
412     Записывает в Task.bLooping значение false
413     Записывает в Task.bExtractTrajectory значение true
414     Записывает в Task.AnimSequence значение TaskData.WeakAnimationSequence.Get()
415     Записывает в Task.SampleTime значение TaskData.AnimPosition
416     Записывает в Task.DeltaTimeRecord значение FDeltaTimeRecord(DeltaTime)
418     Вызывает Context.AppendTask(Task)
423 Если (InstanceData->bUsesBlendProfiles)
425   Если (InstanceData->BlendDataForBlendProfiles.Num() > 0)
427     Объявляет — const FBlendSampleData& SampleBlendData = InstanceData->BlendDataForBlendProfiles[0];
428     Объявляет — const USkeleton* BlendProfileSkeleton = InstanceData->SkeletonDataForBlendProfiles[0];
430     Вызывает Context.AppendTask(FAnimNextBlendOverwriteKeyframePerBoneWithScaleTask::Make(BlendProfileSkeleton, SampleBlendData, SampleBlendData.GetClampedWeight()))
432     Цикл — for (int32 BlendDataIndex = 1; BlendDataIndex < InstanceData->BlendDataForBlendProfiles.Num(); ++BlendDataIndex)
434       Объявляет — const FBlendSampleData& SampleBlendDataA = InstanceData->BlendDataForBlendProfiles[BlendDataIndex];
435       Объявляет — const FBlendSampleData& SampleBlendDataB = InstanceData->BlendDataForBlendProfiles[BlendDataIndex - 1];
436       Объявляет — const USkeleton* BlendProfileSkeletonA = InstanceData->SkeletonDataForBlendProfiles[BlendDataIndex];
438       Вызывает Context.AppendTask(FAnimNextBlendAddKeyframePerBoneWithScaleTask::Make(BlendProfileSkeletonA, SampleBlendDataA, SampleBlendDataB, SampleBlendDataA.GetClampedWeight()))
442     Вызывает Context.AppendTask(FAnimNextNormalizeKeyframeRotationsTask())
445 Иначе
447   Если (InstanceData->PoseWeights.Num() > 0)
449     Вызывает Context.AppendTask(FAnimNextBlendOverwriteKeyframeWithScaleTask::Make(InstanceData->PoseWeights[0]))
450     Цикл — for (int32 PoseWeightIndex = 1; PoseWeightIndex < InstanceData->PoseWeights.Num(); ++PoseWeightIndex)
452       Вызывает Context.AppendTask(FAnimNextBlendAddKeyframeWithScaleTask::Make(InstanceData->PoseWeights[PoseWeightIndex]))
456     Вызывает Context.AppendTask(FAnimNextNormalizeKeyframeRotationsTask())
461 Если (InstanceData->AdditiveEvalTaskDataForSlot.Num() > 0)
463   Объявляет — const bool bValidAdditiveData = InstanceData->bUsesBlendProfiles ? InstanceData->AdditiveBlendDataForBlendProfiles.Num() == InstanceData->AdditiveEvalTaskDataForSlot.Num() : InstanceData->AdditivePoseWeights.Num() == InstanceData->AdditiveEvalTaskDataForSlot.Num();
467   Если (ensureMsgf(bValidAdditiveData, TEXT("Additive montage pose data and blend data does not match! Will skip additives.")))
469     Цикл — for (int32 AdditivePoseIndex = 0; AdditivePoseIndex < InstanceData->AdditiveEvalTaskDataForSlot.Num(); ++AdditivePoseIndex)
471       Объявляет — const FMontageEvalTaskData& TaskData = InstanceData->AdditiveEvalTaskDataForSlot[AdditivePoseIndex];
472       Если (TaskData.WeakAnimationSequence.IsValid())
474         Объявляет — FAnimNextAnimSequenceKeyframeTask Task;
475         Записывает в Task.bInterpolate значение true
476         Записывает в Task.bLooping значение false
477         Записывает в Task.bExtractTrajectory значение true
478         Записывает в Task.AnimSequence значение TaskData.WeakAnimationSequence.Get()
479         Записывает в Task.SampleTime значение TaskData.AnimPosition
480         Записывает в Task.DeltaTimeRecord значение FDeltaTimeRecord(DeltaTime)
482         Вызывает Context.AppendTask(Task)
484         Если (InstanceData->bUsesBlendProfiles)
486           Объявляет — const FBlendSampleData& AdditiveSampleBlendData = InstanceData->AdditiveBlendDataForBlendProfiles[AdditivePoseIndex];
487           Вызывает Context.AppendTask(FUAFApplyAdditiveKeyframePerBoneTask::Make(AdditiveSampleBlendData.GetClampedWeight(), AdditiveSampleBlendData, true))
489         Иначе
491           Вызывает Context.AppendTask(FAnimNextApplyAdditiveKeyframeTask::Make(InstanceData->AdditivePoseWeights[AdditivePoseIndex]))
```

<a id="sym-343665"></a>

## UE::UAF::FMontageTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/MontageTrait.cpp, строка 500 · function

```
uint32 UE::UAF::FMontageTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 500–503

```
502 Возвращает 1
```

<a id="sym-343666"></a>

## UE::UAF::FMontageTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/MontageTrait.cpp, строка 505 · function

```
void UE::UAF::FMontageTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 505–511

```
507 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
510 Вызывает Children.Add(InstanceData->Source)
```

<a id="sym-343667"></a>

## UE::UAF::FMontageTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/MontageTrait.cpp, строка 513 · function

```
void UE::UAF::FMontageTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 513–529

```
515 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
516 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
518 Объявляет — const bool bAlwaysUpdateSource = SharedData->GetbAlwaysUpdateSource(Binding);
519 Объявляет — const bool bOnlyPlayingAdditives = InstanceData->EvalTaskDataForSlot.Num() == 0 && InstanceData->AdditiveEvalTaskDataForSlot.Num() > 0;
520 Если (InstanceData->Source.IsValid() && (FAnimWeight::IsRelevant(InstanceData->SourceWeight) || bAlwaysUpdateSource || bOnlyPlayingAdditives))
522   Объявляет — const bool bIsBlendingOut = InstanceData->LastUpdateSourceWeight > InstanceData->SourceWeight;
523   Объявляет — FTraitUpdateState TraitStateSource = TraitState .WithWeight(InstanceData->SourceWeight) .AsBlendingOut(bIsBlendingOut);
527   Вызывает TraversalQueue.Push(InstanceData->Source, TraitStateSource)
```

<a id="sym-343668"></a>

## UE::UAF::FMontageTrait::GetSyncMarkers

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/MontageTrait.cpp, строка 531 · function

```
void UE::UAF::FMontageTrait::GetSyncMarkers(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineSyncMarkerArray & OutSyncMarkers) const
```

AST · строки 531–555

```
533 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
534 Если (InstanceData->SyncCandidateIndex == INDEX_NONE || InstanceData->MontageComponent == nullptr)
536   Завершает вызов без значения
539 Если (InstanceData->MontageComponent->MontageEvalData.IsValidIndex(InstanceData->SyncCandidateIndex))
541   Объявляет — const FUAFMontageEvalData& SyncCandidateEvalData = InstanceData->MontageComponent->MontageEvalData[InstanceData->SyncCandidateIndex];
542   Если (ensureMsgf(SyncCandidateEvalData.Montage, TEXT("Get Montage SyncMarkers: SyncCandidateIndex referred to eval data with an invalid montage!")))
544     Объявляет — const int32 NumSyncMarkers = SyncCandidateEvalData.Montage->MarkerData.AuthoredSyncMarkers.Num();
545     Если (NumSyncMarkers > 0)
547       Вызывает OutSyncMarkers.Reserve(NumSyncMarkers)
548       Перебор — for (const FAnimSyncMarker& SyncMarker : SyncCandidateEvalData.Montage->MarkerData.AuthoredSyncMarkers)
550         Вызывает OutSyncMarkers.Add(FTimelineSyncMarker(SyncMarker.MarkerName, SyncMarker.Time))
```

<a id="sym-343669"></a>

## UE::UAF::FMontageTrait::GetState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/MontageTrait.cpp, строка 557 · function

```
bool UE::UAF::FMontageTrait::GetState(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineState & OutTimelineState) const
```

AST · строки 557–562

```
559 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
560 Записывает в OutTimelineState значение InstanceData->bReturnPreUpdateState ? InstanceData->PreMontageUpdateState : InstanceData->PostMontageUpdateState
561 Возвращает true
```

<a id="sym-343670"></a>

## UE::UAF::FMontageTrait::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/MontageTrait.cpp, строка 564 · function

```
void UE::UAF::FMontageTrait::AdvanceBy(FExecutionContext & Context,const TTraitBinding<IGroupSynchronization> & Binding,float DeltaTime,bool bDispatchEvents) const
```

AST · строки 564–570

```
568 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
569 Записывает в InstanceData->bReturnPreUpdateState значение false
```

<a id="sym-343671"></a>

## UE::UAF::FMontageTrait::GetGroupParameters

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/MontageTrait.cpp, строка 572 · function

```
FSyncGroupParameters UE::UAF::FMontageTrait::GetGroupParameters(FExecutionContext & Context,const TTraitBinding<IGroupSynchronization> & Binding) const
```

AST · строки 572–576

```
574 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
575 Возвращает InstanceData->SyncGroupParams
```

<a id="sym-343672"></a>

## UE::UAF::FMontageTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/MontageTrait.cpp, строка 578 · function

```
void UE::UAF::FMontageTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 578–584

```
580 Вызывает IGarbageCollection::AddReferencedObjects(Context, Binding, Collector)
582 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
583 Вызывает Collector.AddReferencedObjects(InstanceData->SkeletonDataForBlendProfiles)
```

<a id="sym-343673"></a>

## FUAFUpdateMontageTickFunction::ExecuteTick

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 21 · function

```
void FUAFUpdateMontageTickFunction::ExecuteTick(float DeltaTime,enum ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 21–79

```
23 Если (!WeakAnimInstance.IsValid() || !MontageComponent)
25   Завершает вызов без значения
28 Объявляет — USkeletalMeshComponent* SkelMeshComponent = WeakAnimInstance->GetSkelMeshComponent();
29 Если (!ensureMsgf(SkelMeshComponent != nullptr, TEXT("UAF Tick Montages: The SkelMeshComponent was unexpectedly null. Montages won't get ticked.")))
31   Завершает вызов без значения
35 Вызывает SkelMeshComponent->TickMontagesOnly(DeltaTime, true)
37 Объявляет — FAnimNextModuleInstance* ModuleInstance = MontageComponent->GetModuleInstancePtr();
38 Если (ensureMsgf(ModuleInstance != nullptr, TEXT("UAF TickMontages: Module Instance was not valid during tick, cannot send notify trait events!")))
41   Если (WeakAnimInstance->NotifyQueue.AnimNotifies.Num() > 0)
43     Объявляет — TSharedPtr<UE::UAF::FNotifyDispatchEvent> NotifyDispatchEvent = MakeTraitEvent<UE::UAF::FNotifyDispatchEvent>();
44     Записывает в NotifyDispatchEvent->Notifies значение WeakAnimInstance->NotifyQueue.AnimNotifies
45     Записывает в NotifyDispatchEvent->Weight значение 1.0f
46     Вызывает ModuleInstance->QueueOutputTraitEvent(NotifyDispatchEvent)
53 Вызывает MontageComponent->ActiveSlotNotifies.Reset()
54 Записывает в MontageComponent->ActiveSlotNotifies значение WeakAnimInstance->NotifyQueue.UnfilteredMontageAnimNotifies
57 Записывает в MontageComponent->ActiveInertializationRequests значение WeakAnimInstance->GetActiveInertializationRequests()
58 Вызывает WeakAnimInstance->ClearActiveInertializationRequests()
60 Вызывает MontageComponent->MontageEvalData.Reset()
61 Перебор — for (const FAnimMontageInstance* MontageInstance : WeakAnimInstance->MontageInstances)
65   Если (MontageInstance->Montage && MontageInstance->GetWeight() > ZERO_ANIMWEIGHT_THRESH)
67     Вызывает MontageComponent->MontageEvalData.Add( FUAFMontageEvalData ( MontageInstance->Montage, MontageInstance->GetPosition(), MontageInstance->GetPlayRate(), MontageInstance->GetBlendStartAlpha(), MontageInstance->GetBlend(), MontageInstance->GetActiveBlendProfile() ))
```

<a id="sym-343674"></a>

## FUAFUpdateMontageTickFunction::DiagnosticMessage

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 81 · function

```
FString FUAFUpdateMontageTickFunction::DiagnosticMessage()
```

AST · строки 81–84

```
83 Возвращает GetFullNameSafe(Target.Get()) + TEXT("[UAFUpdateMontageTickFunction]")
```

<a id="sym-343675"></a>

## FUAFUpdateMontageTickFunction::DiagnosticContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 86 · function

```
FName FUAFUpdateMontageTickFunction::DiagnosticContext(bool bDetailed)
```

AST · строки 86–95

```
88 Если (bDetailed)
90   Возвращает FName(*FString::Printf(TEXT("UAFUpdateMontageTickFunction/%s"), *GetFullNameSafe(Target.Get())))
93 Объявляет — static const FName UAFUpdateMontageTickFunctionFName(TEXT("UAFUpdateMontageTickFunction"));
94 Возвращает UAFUpdateMontageTickFunctionFName
```

<a id="sym-343676"></a>

## FUAFMontageComponent::~FUAFMontageComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 97 · function

```
FUAFMontageComponent::~FUAFMontageComponent()
```

AST · строки 97–125

```
99 Если (bHasTickDependencyRegistered && IsInGameThread())
101   Если (FAnimNextModuleInstance* ModuleInstance = GetModuleInstancePtr())
103     Если (UUAFComponent* UAFComponent = Cast<UUAFComponent>(ModuleInstance->GetObject()))
106       Объявляет — UCharacterMovementComponent* CharacterMovementComponent = UAFComponent->GetOwner() ? UAFComponent->GetOwner()->FindComponentByClass<UCharacterMovementComponent>() : nullptr;
107       Если (CharacterMovementComponent)
109         Вызывает MontageTickFunction.RemovePrerequisite(CharacterMovementComponent, CharacterMovementComponent->PrimaryComponentTick)
113       Перебор — for (UE::UAF::FModuleEventTickFunction& TickFunction : ModuleInstance->GetTickFunctions())
115         Если (TickFunction.Event.GetEventName() == TickDependencyEventName)
117           Вызывает TickFunction.RemovePrerequisite(UAFComponent, MontageTickFunction)
118           Записывает в bHasTickDependencyRegistered значение false
119           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-343677"></a>

## FUAFMontageComponent::IsSlotActive

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 127 · function

```
bool FUAFMontageComponent::IsSlotActive(FName SlotNodeName) const
```

AST · строки 127–141

```
129 Если (SlotNodeName != NAME_None)
131   Перебор — for (const FUAFMontageEvalData& EvalData : MontageEvalData)
133     Если (EvalData.IsActive() && EvalData.GetMontage()->IsValidSlot(SlotNodeName))
135       Возвращает true
140 Возвращает false
```

<a id="sym-343678"></a>

## FUAFMontageComponent::GetSlotLocalWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 143 · function

```
float FUAFMontageComponent::GetSlotLocalWeight(FName SlotNodeName) const
```

AST · строки 143–160

```
145 Если (SlotNodeName != NAME_None)
147   Объявляет — float MontageLocalWeight = 0.0f;
148   Перебор — for (const FUAFMontageEvalData& EvalData : MontageEvalData)
150     Объявляет — const UAnimMontage* const Montage = EvalData.GetMontage();
151     Если (Montage && Montage->IsValidSlot(SlotNodeName))
153       Объявляет — const float MontageWeight = EvalData.GetBlendInfo().GetBlendedValue();
154       Обновляет MontageLocalWeight операцией += с MontageWeight
157   Возвращает FMath::Clamp(MontageLocalWeight, 0.0f, 1.0f)
159 Возвращает 0.0f
```

<a id="sym-343679"></a>

## FUAFMontageComponent::GetActiveMontageForSlot

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 162 · function

```
TObjectPtr<const UAnimMontage> FUAFMontageComponent::GetActiveMontageForSlot(FName SlotNodeName) const
```

AST · строки 162–175

```
164 Если (SlotNodeName != NAME_None)
166   Перебор — for (const FUAFMontageEvalData& EvalData : MontageEvalData)
168     Если (EvalData.IsActive() && EvalData.GetMontage()->IsValidSlot(SlotNodeName))
170       Возвращает EvalData.GetMontage()
174 Возвращает nullptr
```

<a id="sym-343680"></a>

## FUAFMontageComponent::HasActiveInertializationRequests

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 177 · function

```
bool FUAFMontageComponent::HasActiveInertializationRequests() const
```

AST · строки 177–180

```
179 Возвращает !ActiveInertializationRequests.IsEmpty()
```

<a id="sym-343681"></a>

## FUAFMontageComponent::GetInertializationRequestForGroupName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 182 · function

```
const FInertializationRequest * FUAFMontageComponent::GetInertializationRequestForGroupName(FName SlotGroupName) const
```

Возвращает результат ActiveInertializationRequests.Find с аргументами SlotGroupName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает ActiveInertializationRequests.Find(SlotGroupName)
```

<a id="sym-343682"></a>

## FUAFMontageComponent::GetActiveNotifiesForSlot

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 187 · function

```
bool FUAFMontageComponent::GetActiveNotifiesForSlot(FName SlotName,TArray<FAnimNotifyEventReference> & OutNotifies) const
```

AST · строки 187–197

```
189 Объявляет — const FAnimNotifyArray* FoundEntry = ActiveSlotNotifies.Find(SlotName);
190 Если (FoundEntry && FoundEntry->Notifies.Num() > 0)
192   Записывает в OutNotifies значение FoundEntry->Notifies
193   Возвращает true
196 Возвращает false
```

<a id="sym-343683"></a>

## FUAFMontageComponent::OnBindToInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 199 · function

```
void FUAFMontageComponent::OnBindToInstance()
```

AST · строки 199–308

```
201 Объявляет — FAnimNextModuleInstance* ModuleInstance = GetModuleInstancePtr();
202 Если (!ModuleInstance)
204   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFMontageComponent::OnBindToInstance: Could not bind to instance - Module Instance is not valid.")
205   Завершает вызов без значения
208 Объявляет — UUAFComponent* UAFComponent = Cast<UUAFComponent>(ModuleInstance->GetObject());
209 Если (!UAFComponent)
211   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFMontageComponent::OnBindToInstance: Could not bind to instance - UAF Component is not valid.")
212   Завершает вызов без значения
215 Записывает в TickDependencyEventName значение TickMontagesBeforeEventName.IsNone() ? DefaultTickDependencyEventName : TickMontagesBeforeEventName
219 Объявляет — UE::UAF::FModuleEventTickFunction* ModuleEventTickFunction = nullptr;
220 Перебор — for (UE::UAF::FModuleEventTickFunction& TickFunction : ModuleInstance->GetTickFunctions())
222   Если (TickFunction.Event.GetEventName() == TickDependencyEventName)
224     Записывает в ModuleEventTickFunction значение &TickFunction
225     Выходит из ближайшего цикла или switch — break;
229 Если (ModuleEventTickFunction == nullptr)
231   Вызывает UE_LOGFMT(LogAnimation, Warning, "UAFMontageComponent: No valid module event tick function found for {EventName}", TickDependencyEventName)
232   Завершает вызов без значения
235 Вызывает FAnimNextModuleInstance::RunTaskOnGameThread( [WeakUAFComponent = TWeakObjectPtr<UUAFComponent>(UAFComponent), ModuleEventTickFunction, MontageComponent = this]() { UUAFComponent* UAFComponent = WeakUAFComponent.Get(); if (!UAFComponent) { UE_LOGF(LogAnimation, Warning, "FUAFMontageComponent: Could not setup montage tick function - UAF Component is not valid."); return; } AActor* UAFActor = UAFComponent->GetOwner(); if (!UAFActor) { UE_LOGF(LogAnimation, Warning, "FUAFMontageComponent: Could not setup montage tick function - Owner of UAF Component [%ls] is not valid.", *UAFComponent->GetName()); return; } USkeletalMeshComponent* SkelMeshComponent = UAFActor->FindComponentByClass<USkeletalMeshComponent>(); if (!SkelMeshComponent || SkelMeshComponent->bEnableAnimation) { UE_LOGF(LogAnimation, Warning, "FUAFMontageComponent: Could not setup montage tick function - [%ls] does not have a valid SkeletalMeshComponent or Animations are not disabled.", *UAFActor->GetName()); return; } // Create a new anim instance if the skelmesh component doesn't have one already (which it should not if UAF is used) UAnimInstance* UsedAnimInstance = SkelMeshComponent->GetAnimInstance(); if (UsedAnimInstance == nullptr) { UClass* MontageInstanceClass = MontageComponent->LegacyMontageAnimInstanceClass; if (MontageInstanceClass == nullptr) { MontageInstanceClass= UAnimInstance::StaticClass(); } // Create a new AnimInstance that we can use to update our montages. SkelMeshComponent->AnimClass = MontageInstanceClass; SkelMeshComponent->ClearAnimScriptInstance(); SkelMeshComponent->AnimScriptInstance = NewObject<UAnimInstance>(SkelMeshComponent, MontageInstanceClass); UsedAnimInstance = SkelMeshComponent->GetAnimInstance(); } // Do a lightweight init of the AnimInstance for montages only UsedAnimInstance->InitializeMontageOnly(); // Setup and register tick function MontageComponent->MontageTickFunction.bRunOnAnyThread = false; MontageComponent->MontageTickFunction.bCanEverTick = true; MontageComponent->MontageTickFunction.bStartWithTickEnabled = true; MontageComponent->MontageTickFunction.MontageComponent = MontageComponent; MontageComponent->MontageTickFunction.Target = UAFComponent; MontageComponent->MontageTickFunction.WeakAnimInstance = UsedAnimInstance; if (UWorld* World = UAFComponent->GetWorld()) { ULevel* Level = World->PersistentLevel; MontageComponent->MontageTickFunction.RegisterTickFunction(Level); ModuleEventTickFunction->AddPrerequisite(UAFComponent, MontageComponent->MontageTickFunction); // If the character has a character movement component, we have to ensure we tick after that otherwise you can end up with ticking the montages twice or in the wrong order if (UCharacterMovementComponent* CharacterMovementComponent = UAFActor->FindComponentByClass<UCharacterMovementComponent>()) { MontageComponent->MontageTickFunction.AddPrerequisite(CharacterMovementComponent, CharacterMovementComponent->PrimaryComponentTick); } MontageComponent->bHasTickDependencyRegistered = true; } else { UE_LOGF(LogAnimation, Warning, "FUAFMontageComponent: Could not setup montage tick function - [%ls] has no valid World.", *UAFComponent->GetName()); } })
```

<a id="sym-343684"></a>

## FUAFMontageComponent::OnBindToInstance::__anon2ef07d490102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 237 · function

```
FUAFMontageComponent::OnBindToInstance::__anon2ef07d490102()
```

Лямбда AST · строки 237–307

```
236 Захват лямбды — [WeakUAFComponent = TWeakObjectPtr<UUAFComponent>(UAFComponent), ModuleEventTickFunction, MontageComponent = this]
238 Объявляет — UUAFComponent* UAFComponent = WeakUAFComponent.Get();
239 Если (!UAFComponent)
241   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFMontageComponent: Could not setup montage tick function - UAF Component is not valid.")
242   Завершает вызов без значения
245 Объявляет — AActor* UAFActor = UAFComponent->GetOwner();
246 Если (!UAFActor)
248   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFMontageComponent: Could not setup montage tick function - Owner of UAF Component [%ls] is not valid.", *UAFComponent->GetName())
249   Завершает вызов без значения
252 Объявляет — USkeletalMeshComponent* SkelMeshComponent = UAFActor->FindComponentByClass<USkeletalMeshComponent>();
253 Если (!SkelMeshComponent || SkelMeshComponent->bEnableAnimation)
255   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFMontageComponent: Could not setup montage tick function - [%ls] does not have a valid SkeletalMeshComponent or Animations are not disabled.", *UAFActor->GetName())
256   Завершает вызов без значения
260 Объявляет — UAnimInstance* UsedAnimInstance = SkelMeshComponent->GetAnimInstance();
261 Если (UsedAnimInstance == nullptr)
264   Объявляет — UClass* MontageInstanceClass = MontageComponent->LegacyMontageAnimInstanceClass;
265   Если (MontageInstanceClass == nullptr)
267     Записывает в MontageInstanceClass значение UAnimInstance::StaticClass()
271   Записывает в SkelMeshComponent->AnimClass значение MontageInstanceClass
272   Вызывает SkelMeshComponent->ClearAnimScriptInstance()
273   Записывает в SkelMeshComponent->AnimScriptInstance значение NewObject<UAnimInstance>(SkelMeshComponent, MontageInstanceClass)
275   Записывает в UsedAnimInstance значение SkelMeshComponent->GetAnimInstance()
279 Вызывает UsedAnimInstance->InitializeMontageOnly()
282 Записывает в MontageComponent->MontageTickFunction.bRunOnAnyThread значение false
283 Записывает в MontageComponent->MontageTickFunction.bCanEverTick значение true
284 Записывает в MontageComponent->MontageTickFunction.bStartWithTickEnabled значение true
285 Записывает в MontageComponent->MontageTickFunction.MontageComponent значение MontageComponent
286 Записывает в MontageComponent->MontageTickFunction.Target значение UAFComponent
287 Записывает в MontageComponent->MontageTickFunction.WeakAnimInstance значение UsedAnimInstance
289 Если (UWorld* World = UAFComponent->GetWorld())
291   Объявляет — ULevel* Level = World->PersistentLevel;
292   Вызывает MontageComponent->MontageTickFunction.RegisterTickFunction(Level)
294   Вызывает ModuleEventTickFunction->AddPrerequisite(UAFComponent, MontageComponent->MontageTickFunction)
297   Если (UCharacterMovementComponent* CharacterMovementComponent = UAFActor->FindComponentByClass<UCharacterMovementComponent>())
299     Вызывает MontageComponent->MontageTickFunction.AddPrerequisite(CharacterMovementComponent, CharacterMovementComponent->PrimaryComponentTick)
301   Записывает в MontageComponent->bHasTickDependencyRegistered значение true
303 Иначе
305   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFMontageComponent: Could not setup montage tick function - [%ls] has no valid World.", *UAFComponent->GetName())
```

<a id="sym-343685"></a>

## FRigUnit_IsSlotActive_Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 310 · function

```
FRigUnit_IsSlotActive_Execute()
```

AST · строки 310–326

```
312 Записывает в Result значение false
313 Если (SlotNodeName == NAME_None)
315   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("[%s] is not a valid slot name."), *SlotNodeName.ToString())
316   Завершает вызов без значения
319 Объявляет — FUAFAssetInstance& Instance = ExecuteContext.GetContextData<FUAFAssetContextData>().GetInstance();
320 Объявляет — FAnimNextModuleInstance* RootInstance = Instance.GetRootInstance();
321 Объявляет — const FUAFMontageComponent* MontageComponent = RootInstance ? RootInstance->TryGetComponent<FUAFMontageComponent>() : nullptr;
322 Если (MontageComponent)
324   Записывает в Result значение MontageComponent->IsSlotActive(SlotNodeName)
```

<a id="sym-343686"></a>

## FRigUnit_GetSlotLocalWeight_Execute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Injection/UAFMontageComponent.cpp, строка 328 · function

```
FRigUnit_GetSlotLocalWeight_Execute()
```

AST · строки 328–344

```
330 Записывает в LocalWeight значение 0.0f
331 Если (SlotNodeName == NAME_None)
333   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("[%s] is not a valid slot name."), *SlotNodeName.ToString())
334   Завершает вызов без значения
337 Объявляет — FUAFAssetInstance& Instance = ExecuteContext.GetContextData<FUAFAssetContextData>().GetInstance();
338 Объявляет — FAnimNextModuleInstance* RootInstance = Instance.GetRootInstance();
339 Объявляет — const FUAFMontageComponent* MontageComponent = RootInstance ? RootInstance->TryGetComponent<FUAFMontageComponent>() : nullptr;
340 Если (MontageComponent)
342   Записывает в LocalWeight значение MontageComponent->GetSlotLocalWeight(SlotNodeName)
```

<a id="sym-343687"></a>

## FUAFSimplePrePhysicsGraphComponent::GetScriptEvents

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Native/UAFSimplePrePhysicsGraphComponent.cpp, строка 14 · function

```
TConstArrayView<UE::UAF::FScriptEventInfo> FUAFSimplePrePhysicsGraphComponent::GetScriptEvents()
```

AST · строки 14–22

```
16 Объявляет — static const UE::UAF::FScriptEventInfo Events[] = { { .Event = UE::UAF::FScriptEvent(&FUAFSimplePrePhysicsGraphComponent::PrePhysics, FRigUnit_AnimNextPrePhysicsEvent::DefaultEventName) } };
21 Возвращает Events
```

<a id="sym-343688"></a>

## FUAFSimplePrePhysicsGraphComponent::PrePhysics

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Native/UAFSimplePrePhysicsGraphComponent.cpp, строка 24 · function

```
void FUAFSimplePrePhysicsGraphComponent::PrePhysics(TStructView<FUAFScriptComponent> InScriptComponent,TConstStructView<FUAFScriptContextData> InContextData)
```

AST · строки 24–52

```
26 Объявляет — using namespace UE::UAF;
28 Объявляет — FUAFSimplePrePhysicsGraphComponent& This = InScriptComponent.Get<FUAFSimplePrePhysicsGraphComponent>();
30 Объявляет — const FAnimNextModuleContextData& ModuleContextData = InContextData.Get<FAnimNextModuleContextData>();
31 Объявляет — FAnimNextModuleInstance& ModuleInstance = ModuleContextData.GetModuleInstance();
33 Объявляет — FAnimNextExecuteContext Context;
34 Вызывает Context.SetDeltaTime(ModuleContextData.GetDeltaTime())
35 Вызывает Context.SetOwningObject(ModuleInstance.GetObject())
37 Объявляет — FScopedExecuteContextData ScopedExecuteContextData(Context, InContextData);
39 Вызывает FRigUnit_CopyModuleProxyVariables::StaticExecute(Context)
41 Вызывает FRigUnit_UAFRunAsset::StaticExecute( Context, *This.Graph, FAnimNextVariableOverridesCollection(), NAME_None, This.Output, This.WorkData)
49 Вызывает FRigUnit_UAFWriteSystemOutput::StaticExecute( Context, This.Output)
```

<a id="sym-343689"></a>

## FUAFSimplePrePhysicsGraphComponent::CallEventByName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Native/UAFSimplePrePhysicsGraphComponent.cpp, строка 54 · function

```
void FUAFSimplePrePhysicsGraphComponent::CallEventByName(TConstStructView<FUAFScriptContextData> InContextData)
```

AST · строки 54–60

```
56 Если (InContextData.Get<FUAFScriptContextData>().GetEventName() == FRigUnit_AnimNextPrePhysicsEvent::DefaultEventName)
58   Вызывает PrePhysics(*this, InContextData)
```

<a id="sym-343690"></a>

## FUAFSimplePrePhysicsGraphComponent::OnBindToInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Native/UAFSimplePrePhysicsGraphComponent.cpp, строка 62 · function

```
void FUAFSimplePrePhysicsGraphComponent::OnBindToInstance()
```

AST · строки 62–76

```
64 Объявляет — using namespace UE::UAF;
67 Вызывает check(IsInGameThread())
69 Объявляет — FAnimNextModuleInstance& SystemInstance = GetAssetInstance().As<FAnimNextModuleInstance>();
70 Вызывает SystemInstance.AccessVariablesStruct<FInjectionSiteTraitData>([this](FInjectionSiteTraitData& InjectionSiteTraitData) { Graph = &InjectionSiteTraitData.Graph; })
75 Вызывает check(Graph)
```

<a id="sym-343691"></a>

## FUAFSimplePrePhysicsGraphComponent::OnBindToInstance::__anon91771f680102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/Native/UAFSimplePrePhysicsGraphComponent.cpp, строка 71 · function

```
FUAFSimplePrePhysicsGraphComponent::OnBindToInstance::__anon91771f680102(FInjectionSiteTraitData& InjectionSiteTraitData)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [this]
72 Записывает в Graph значение &InjectionSiteTraitData.Graph
```

<a id="sym-343692"></a>

## UPlayAnimCallbackProxy::UPlayAnimCallbackProxy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimCallbackProxy.cpp, строка 15 · function

```
UPlayAnimCallbackProxy::UPlayAnimCallbackProxy(const FObjectInitializer & ObjectInitializer)
```

AST · строки 15–18

```
16 Инициализирует — : Super(ObjectInitializer)
17 Пустое тело функции.
```

<a id="sym-343693"></a>

## UPlayAnimCallbackProxy::CreateProxyObjectForPlayAnim

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimCallbackProxy.cpp, строка 20 · function

```
UPlayAnimCallbackProxy * UPlayAnimCallbackProxy::CreateProxyObjectForPlayAnim(UUAFComponent * AnimNextComponent,FName SiteName,UAnimSequence * AnimSequence,float PlayRate,float StartPosition,UE::UAF::FInjectionBlendSettings BlendInSettings,UE::UAF::FInjectionBlendSettings BlendOutSettings)
```

AST · строки 20–33

```
29 Объявляет — UPlayAnimCallbackProxy* Proxy = NewObject<UPlayAnimCallbackProxy>();
30 Вызывает Proxy->SetFlags(RF_StrongRefOnFrame)
31 Вызывает Proxy->Play(AnimNextComponent, SiteName, AnimSequence, PlayRate, StartPosition, BlendInSettings, BlendOutSettings)
32 Возвращает Proxy
```

<a id="sym-343694"></a>

## UPlayAnimCallbackProxy::Play

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimCallbackProxy.cpp, строка 35 · function

```
bool UPlayAnimCallbackProxy::Play(UUAFComponent * AnimNextComponent,FName SiteName,UAnimSequence * AnimSequence,float PlayRate,float StartPosition,const UE::UAF::FInjectionBlendSettings & BlendInSettings,const UE::UAF::FInjectionBlendSettings & BlendOutSettings)
```

AST · строки 35–75

```
44 Объявляет — bool bPlayedSuccessfully = false;
45 Если (AnimNextComponent != nullptr)
47   Объявляет — UE::UAF::FInjectionLifetimeEvents LifetimeEvents;
48   Вызывает LifetimeEvents.OnCompleted.BindUObject(this, &UPlayAnimCallbackProxy::OnPlayAnimCompleted)
49   Вызывает LifetimeEvents.OnInterrupted.BindUObject(this, &UPlayAnimCallbackProxy::OnPlayAnimInterrupted)
50   Вызывает LifetimeEvents.OnBlendingOut.BindUObject(this, &UPlayAnimCallbackProxy::OnPlayAnimBlendingOut)
52   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS PlayingRequest = UE::UAF::FInjectionUtils::PlayAnim( AnimNextComponent, UE::UAF::FInjectionSite(FAnimNextVariableReference(SiteName)), AnimSequence, { .PlayRate = PlayRate, .StartPosition = StartPosition }, BlendInSettings, BlendOutSettings, MoveTemp(LifetimeEvents));
64   Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS bWasInterrupted = false;
68 Если (!PlayingRequest.IsValid())
70   Вызывает OnInterrupted.Broadcast()
71   Вызывает Reset()
74 Возвращает bPlayedSuccessfully
```

<a id="sym-343695"></a>

## UPlayAnimCallbackProxy::OnPlayAnimCompleted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimCallbackProxy.cpp, строка 77 · function

```
void UPlayAnimCallbackProxy::OnPlayAnimCompleted(const UE::UAF::FInjectionRequest & Request)
```

AST · строки 77–95

```
79 Если (!bWasInterrupted)
81   Объявляет — const UE::UAF::EInjectionStatus Status = Request.GetStatus();
82   Вызывает check(!EnumHasAnyFlags(Status, UE::UAF::EInjectionStatus::Interrupted))
84   Если (EnumHasAnyFlags(Status, UE::UAF::EInjectionStatus::Expired))
86     Вызывает OnInterrupted.Broadcast()
88   Иначе
90     Вызывает OnCompleted.Broadcast()
94 Вызывает Reset()
```

<a id="sym-343696"></a>

## UPlayAnimCallbackProxy::OnPlayAnimInterrupted

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimCallbackProxy.cpp, строка 97 · function

```
void UPlayAnimCallbackProxy::OnPlayAnimInterrupted(const UE::UAF::FInjectionRequest & Request)
```

AST · строки 97–102

```
99 Записывает в bWasInterrupted значение true
101 Вызывает OnInterrupted.Broadcast()
```

<a id="sym-343697"></a>

## UPlayAnimCallbackProxy::OnPlayAnimBlendingOut

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimCallbackProxy.cpp, строка 104 · function

```
void UPlayAnimCallbackProxy::OnPlayAnimBlendingOut(const UE::UAF::FInjectionRequest & Request)
```

AST · строки 104–110

```
106 Если (!bWasInterrupted)
108   Вызывает OnBlendOut.Broadcast()
```

<a id="sym-343698"></a>

## UPlayAnimCallbackProxy::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimCallbackProxy.cpp, строка 112 · function

```
void UPlayAnimCallbackProxy::Reset()
```

AST · строки 112–116

```
114 Записывает в PlayingRequest значение nullptr
115 Записывает в bWasInterrupted значение false
```

<a id="sym-343699"></a>

## UPlayAnimCallbackProxy::BeginDestroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimCallbackProxy.cpp, строка 118 · function

```
void UPlayAnimCallbackProxy::BeginDestroy()
```

AST · строки 118–123

```
120 Вызывает Reset()
122 Вызывает Super::BeginDestroy()
```

<a id="sym-343700"></a>

## UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 35 · function

```
FPlayAnimSlotTrait UE::UAF::GENERATE_ANIM_TRAIT_IMPLEMENTATION(FPlayAnimSlotTrait,TRAIT_INTERFACE_ENUMERATOR,NULL_ANIM_TRAIT_INTERFACE_ENUMERATOR,TRAIT_EVENT_ENUMERATOR)
```

Границы Ctags · строки 35–48

```
41 Записывает в Request значение InRequest
42 Записывает в BlendSettings значение InBlendSettings
43 Записывает в AnimationGraph значение InAnimationGraph
46 Записывает в State значение InAnimationGraph != nullptr ? EPlayAnimRequestState::Active : EPlayAnimRequestState::ActiveSource
47 Записывает в bWasRelevant значение false
```

<a id="sym-343701"></a>

## UE::UAF::FPlayAnimSlotTrait::FindFreeRequestIndexOrAdd

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 50 · function

```
int32 UE::UAF::FPlayAnimSlotTrait::FindFreeRequestIndexOrAdd(FInstanceData & InstanceData)
```

AST · строки 50–65

```
53 Объявляет — const int32 NumRequests = InstanceData.SlotRequests.Num();
54 Цикл — for (int32 RequestIndex = 0; RequestIndex < NumRequests; ++RequestIndex)
56   Если (InstanceData.SlotRequests[RequestIndex].State == EPlayAnimRequestState::Inactive)
59     Возвращает RequestIndex
64 Возвращает InstanceData.SlotRequests.AddDefaulted()
```

<a id="sym-343702"></a>

## UE::UAF::FPlayAnimSlotTrait::OnInjectEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 67 · function

```
ETraitStackPropagation UE::UAF::FPlayAnimSlotTrait::OnInjectEvent(const FExecutionContext & Context,FTraitBinding & Binding,FInjection_InjectEvent & Event) const
```

AST с фрагментами · строки 67–89

```
69 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
70 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FAnimNextVariableReference InjectionSite(SharedData->GetSlotName(Binding));
72 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const FAnimNextInjectionRequestArgs
74 Записывает в & RequestArgs значение Event.Request->GetArgs()
75 Если (InjectionSite == RequestArgs.Site.DesiredSite)
77   Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
79   Вызывает ensureMsgf(!InstanceData->PendingRequest.IsValid(), TEXT("PlayAnim slot %s already contained a pending request, it will be overwritten"), *InjectionSite.GetName().ToString())
82   Вызывает InstanceData->PendingRequest.Reset()
83   Записывает в InstanceData->PendingRequest.Request значение Event.Request
85   Вызывает Event.MarkConsumed()
88 Возвращает ETraitStackPropagation::Continue
```

<a id="sym-343703"></a>

## UE::UAF::FPlayAnimSlotTrait::OnUninjectEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 91 · function

```
ETraitStackPropagation UE::UAF::FPlayAnimSlotTrait::OnUninjectEvent(const FExecutionContext & Context,FTraitBinding & Binding,FInjection_UninjectEvent & Event) const
```

AST с фрагментами · строки 91–111

```
93 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
94 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const FAnimNextVariableReference InjectionSite(SharedData->GetSlotName(Binding));
96 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS const FAnimNextInjectionRequestArgs
98 Записывает в & RequestArgs значение Event.Request->GetArgs()
99 Если (InjectionSite == RequestArgs.Site.DesiredSite)
101   Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
104   Вызывает InstanceData->PendingRequest.Reset()
105   Записывает в InstanceData->PendingRequest.bStop значение true
107   Вызывает Event.MarkConsumed()
110 Возвращает ETraitStackPropagation::Continue
```

<a id="sym-343704"></a>

## UE::UAF::FPlayAnimSlotTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 113 · function

```
uint32 UE::UAF::FPlayAnimSlotTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 113–117

```
115 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
116 Возвращает InstanceData->SlotRequests.Num()
```

<a id="sym-343705"></a>

## UE::UAF::FPlayAnimSlotTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 119 · function

```
void UE::UAF::FPlayAnimSlotTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 119–128

```
121 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
123 Перебор — for (const FPlayAnimSlotRequest& SlotRequest : InstanceData->SlotRequests)
126   Вызывает Children.Add(SlotRequest.GetChildPtr())
```

<a id="sym-343706"></a>

## UE::UAF::FPlayAnimSlotTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 130 · function

```
void UE::UAF::FPlayAnimSlotTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 130–302

```
132 Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
133 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
135 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
136 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
138 Объявляет — const bool bHasActiveSubGraph = InstanceData->CurrentlyActiveRequestIndex != INDEX_NONE;
139 Если (bHasActiveSubGraph)
141   Записывает в InstanceData->SlotRequests[InstanceData->CurrentlyActiveRequestIndex].bWasRelevant значение true
144 Объявляет — bool bJustTransitioned = false;
145 Если (InstanceData->PendingRequest.IsValid() || !bHasActiveSubGraph)
147   Объявляет — const FInjectionRequestPtr Request = InstanceData->PendingRequest.Request;
150   Вызывает InstanceData->PendingRequest.Reset()
152   Объявляет — FInjectionBlendSettings BlendSettings;
153   Объявляет — const UUAFAnimGraph* AnimationGraph = nullptr;
155   Если (Request)
158     Объявляет — FAnimNextInjectionRequestArgs& RequestArgs = Request->GetMutableArgs();
159     Если (RequestArgs.Object)
161       Записывает в AnimationGraph значение IGraphFactory::GetOrBuildGraph(Context, Binding, RequestArgs.Object, RequestArgs.FactoryParams)
162       Если (AnimationGraph != nullptr)
165         Объявляет — const FName EntryPoint = AnimationGraph->DefaultEntryPoint;
166         Объявляет — const FAnimNextGraphInstance* OwnerGraphInstance = &Binding.GetTraitPtr().GetNodeInstance()->GetOwner();
167         Цикл с условием — while (OwnerGraphInstance != nullptr)
169           Если (OwnerGraphInstance->UsesAnimationGraph(AnimationGraph) && OwnerGraphInstance->UsesEntryPoint(EntryPoint))
171             Вызывает UE_LOGFMT(LogAnimation, Warning, "Ignoring PlayAnim request for {0}, re-entrancy detected", AnimationGraph->GetFName())
172             Завершает вызов без значения
175           Записывает в OwnerGraphInstance значение OwnerGraphInstance->GetParentGraphInstance()
179       Записывает в BlendSettings значение RequestArgs.BlendInSettings
183   Если (bHasActiveSubGraph)
186     Объявляет — const FPlayAnimSlotRequest& OldSlotRequest = InstanceData->SlotRequests[InstanceData->CurrentlyActiveRequestIndex];
187     Если (OldSlotRequest.State == EPlayAnimRequestState::Active)
189       Объявляет — auto StatusUpdateEvent = MakeTraitEvent<FInjection_StatusUpdateEvent>();
190       Записывает в StatusUpdateEvent->Request значение OldSlotRequest.Request
191       Записывает в StatusUpdateEvent->Status значение EInjectionStatus::Playing | EInjectionStatus::Interrupted
193       Вызывает Context.RaiseOutputTraitEvent(StatusUpdateEvent)
198   Объявляет — const int32 FreeRequestIndex = FindFreeRequestIndexOrAdd(*InstanceData);
200   Объявляет — FPlayAnimSlotRequest& SlotRequest = InstanceData->SlotRequests[FreeRequestIndex];
201   Вызывает SlotRequest.Initialize(Request, BlendSettings, AnimationGraph)
203   Объявляет — const int32 OldChildIndex = InstanceData->CurrentlyActiveRequestIndex;
204   Объявляет — const int32 NewChildIndex = FreeRequestIndex;
206   Записывает в InstanceData->CurrentlyActiveRequestIndex значение FreeRequestIndex
208   Вызывает DiscreteBlendTrait.OnBlendTransition(Context, OldChildIndex, NewChildIndex)
210   Записывает в bJustTransitioned значение true
213 Объявляет — float CurrentRequestTimeLeft = 0.0f;
216 Объявляет — const int32 NumSlotRequests = InstanceData->SlotRequests.Num();
217 Цикл — for (int32 RequestIndex = 0; RequestIndex < NumSlotRequests; ++RequestIndex)
219   Объявляет — const FPlayAnimSlotRequest& SlotRequest = InstanceData->SlotRequests[RequestIndex];
220   Если (SlotRequest.State != EPlayAnimRequestState::Active)
222     Переходит к следующей итерации — continue;
225   Объявляет — FTraitStackBinding ChildStack;
226   Вызывает ensure(Context.GetStack(SlotRequest.GetChildPtr(), ChildStack))
228   Объявляет — TTraitBinding<ITimeline> ChildTimelineTrait;
229   Вызывает ensure(ChildStack.GetInterface(ChildTimelineTrait))
231   Объявляет — FTimelineState ChildState;
232   Вызывает ensure(ChildTimelineTrait.GetState(Context, ChildState))
234   Если (InstanceData->CurrentlyActiveRequestIndex == RequestIndex)
236     Объявляет — const float ChildCurrentPosition = ChildState.GetPosition();
237     Объявляет — const float ChildNextPosition = ChildCurrentPosition + (TraitState.GetDeltaTime() * ChildState.GetPlayRate());
240     Объявляет — const float TimeToEnd = ChildNextPosition >= ChildCurrentPosition ? // Is moving forward? ChildState.GetDuration() - ChildNextPosition : ChildNextPosition;
245     Записывает в CurrentRequestTimeLeft значение TimeToEnd
249   Если (SlotRequest.Request->GetArgs().bTrackTimelineProgress)
251     Объявляет — auto TimelineUpdateEvent = MakeTraitEvent<FInjection_TimelineUpdateEvent>();
252     Записывает в TimelineUpdateEvent->Request значение SlotRequest.Request
260     Записывает в TimelineUpdateEvent->TimelineState значение ChildState
262     Вызывает Context.RaiseOutputTraitEvent(TimelineUpdateEvent)
267 Если (!bJustTransitioned && InstanceData->CurrentlyActiveRequestIndex != INDEX_NONE)
269   Объявляет — const FPlayAnimSlotRequest& ActiveSlotRequest = InstanceData->SlotRequests[InstanceData->CurrentlyActiveRequestIndex];
271   Если (ActiveSlotRequest.State == EPlayAnimRequestState::Active)
273     Объявляет — const FAnimNextInjectionRequestArgs& RequestArgs = ActiveSlotRequest.Request->GetArgs();
275     Объявляет — const float BlendOutTime = RequestArgs.BlendOutSettings.Blend.BlendTime;
276     Если (CurrentRequestTimeLeft <= BlendOutTime)
280       Объявляет — auto StatusUpdateEvent = MakeTraitEvent<FInjection_StatusUpdateEvent>();
281       Записывает в StatusUpdateEvent->Request значение ActiveSlotRequest.Request
282       Записывает в StatusUpdateEvent->Status значение EInjectionStatus::BlendingOut
284       Вызывает Context.RaiseOutputTraitEvent(StatusUpdateEvent)
288       Объявляет — const int32 FreeRequestIndex = FindFreeRequestIndexOrAdd(*InstanceData);
290       Объявляет — FPlayAnimSlotRequest& FreeSlotRequest = InstanceData->SlotRequests[FreeRequestIndex];
291       Вызывает FreeSlotRequest.Initialize(FInjectionRequestPtr(), RequestArgs.BlendOutSettings, nullptr)
293       Объявляет — const int32 OldChildIndex = InstanceData->CurrentlyActiveRequestIndex;
294       Объявляет — const int32 NewChildIndex = FreeRequestIndex;
296       Записывает в InstanceData->CurrentlyActiveRequestIndex значение FreeRequestIndex
298       Вызывает DiscreteBlendTrait.OnBlendTransition(Context, OldChildIndex, NewChildIndex)
```

<a id="sym-343707"></a>

## UE::UAF::FPlayAnimSlotTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 304 · function

```
void UE::UAF::FPlayAnimSlotTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 304–332

```
306 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
308 Объявляет — const int32 NumRequests = InstanceData->SlotRequests.Num();
309 Вызывает check(NumRequests != 0)
311 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
312 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
314 Цикл — for (int32 RequestIndex = 0; RequestIndex < NumRequests; ++RequestIndex)
316   Объявляет — const FPlayAnimSlotRequest& SlotRequest = InstanceData->SlotRequests[RequestIndex];
317   Объявляет — const float BlendWeight = DiscreteBlendTrait.GetBlendWeight(Context, RequestIndex);
318   Объявляет — const bool bGraphHasNeverUpdated = SlotRequest.GraphInstance.IsValid() && !SlotRequest.GraphInstance->HasUpdated();
320   Объявляет — FTraitUpdateState RequestSlotTraitState = TraitState .WithWeight(BlendWeight) .AsBlendingOut(RequestIndex != InstanceData->CurrentlyActiveRequestIndex) .AsNewlyRelevant(!SlotRequest.bWasRelevant || bGraphHasNeverUpdated);
325   Если (SlotRequest.GraphInstance.IsValid())
327     Вызывает SlotRequest.GraphInstance->MarkAsUpdated()
330   Вызывает TraversalQueue.Push(InstanceData->SlotRequests[RequestIndex].GetChildPtr(), RequestSlotTraitState)
```

<a id="sym-343708"></a>

## UE::UAF::FPlayAnimSlotTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 334 · function

```
float UE::UAF::FPlayAnimSlotTrait::GetBlendWeight(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 334–351

```
336 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
338 Если (ChildIndex == InstanceData->CurrentlyActiveRequestIndex)
340   Возвращает 1.0f
342 Иначе
342   Если (InstanceData->SlotRequests.IsValidIndex(ChildIndex))
344     Возвращает 0.0f
346   Иначе
349     Возвращает -1.0f
```

<a id="sym-343709"></a>

## UE::UAF::FPlayAnimSlotTrait::GetBlendDestinationChildIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 353 · function

```
int32 UE::UAF::FPlayAnimSlotTrait::GetBlendDestinationChildIndex(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding) const
```

AST · строки 353–358

```
355 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
357 Возвращает InstanceData->CurrentlyActiveRequestIndex
```

<a id="sym-343710"></a>

## UE::UAF::FPlayAnimSlotTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 360 · function

```
void UE::UAF::FPlayAnimSlotTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

AST · строки 360–370

```
362 Объявляет — TTraitBinding<IDiscreteBlend> DiscreteBlendTrait;
363 Вызывает Binding.GetStackInterface(DiscreteBlendTrait)
366 Вызывает DiscreteBlendTrait.OnBlendInitiated(Context, NewChildIndex)
369 Вызывает DiscreteBlendTrait.OnBlendTerminated(Context, OldChildIndex)
```

<a id="sym-343711"></a>

## UE::UAF::FPlayAnimSlotTrait::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 372 · function

```
void UE::UAF::FPlayAnimSlotTrait::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 372–410

```
374 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
376 Если (InstanceData->SlotRequests.IsValidIndex(ChildIndex))
379   Объявляет — FPlayAnimSlotRequest& SlotRequest = InstanceData->SlotRequests[ChildIndex];
381   Если (SlotRequest.State == EPlayAnimRequestState::Active)
383     Объявляет — const FName EntryPoint = SlotRequest.AnimationGraph->DefaultEntryPoint;
384     Объявляет — FAnimNextGraphInstance& Owner = Binding.GetTraitPtr().GetNodeInstance()->GetOwner();
385     Записывает в SlotRequest.GraphInstance значение SlotRequest.AnimationGraph->AllocateInstance( { .SystemReference = Owner.GetModuleInstance()->GetReference(), .ParentGraphInstance = Owner.AsShared(), .EntryPoint = EntryPoint })
396     Объявляет — auto StatusUpdateEvent = MakeTraitEvent<FInjection_StatusUpdateEvent>();
397     Записывает в StatusUpdateEvent->Request значение SlotRequest.Request
398     Записывает в StatusUpdateEvent->Status значение EInjectionStatus::Playing
400     Вызывает Context.RaiseOutputTraitEvent(StatusUpdateEvent)
403   Иначе
403     Если (SlotRequest.State == EPlayAnimRequestState::ActiveSource)
405       Объявляет — const FSharedData* SharedData = Binding.GetSharedData<FSharedData>();
407       Записывает в SlotRequest.ChildPtr значение Context.AllocateNodeInstance(Binding, SharedData->Source)
```

<a id="sym-343712"></a>

## UE::UAF::FPlayAnimSlotTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 412 · function

```
void UE::UAF::FPlayAnimSlotTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 412–440

```
414 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
416 Если (InstanceData->SlotRequests.IsValidIndex(ChildIndex))
419   Объявляет — FPlayAnimSlotRequest& SlotRequest = InstanceData->SlotRequests[ChildIndex];
421   Если (SlotRequest.State == EPlayAnimRequestState::Active)
423     Вызывает SlotRequest.GraphInstance.Reset()
427     Объявляет — auto StatusUpdateEvent = MakeTraitEvent<FInjection_StatusUpdateEvent>();
428     Записывает в StatusUpdateEvent->Request значение SlotRequest.Request
429     Записывает в StatusUpdateEvent->Status значение EInjectionStatus::Completed
431     Вызывает Context.RaiseOutputTraitEvent(StatusUpdateEvent)
435   Записывает в SlotRequest.Request значение nullptr
436   Вызывает SlotRequest.ChildPtr.Reset()
437   Записывает в SlotRequest.State значение EPlayAnimRequestState::Inactive
438   Записывает в SlotRequest.bWasRelevant значение false
```

<a id="sym-343713"></a>

## UE::UAF::FPlayAnimSlotTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 442 · function

```
float UE::UAF::FPlayAnimSlotTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

AST · строки 442–455

```
444 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
445 Если (InstanceData->SlotRequests.IsValidIndex(ChildIndex))
447   Объявляет — const FPlayAnimSlotRequest& SlotRequest = InstanceData->SlotRequests[ChildIndex];
448   Возвращает SlotRequest.BlendSettings.Blend.BlendTime
450 Иначе
453   Возвращает 0.0f
```

<a id="sym-343714"></a>

## UE::UAF::FPlayAnimSlotTrait::GetBlendType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 457 · function

```
EAlphaBlendOption UE::UAF::FPlayAnimSlotTrait::GetBlendType(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

AST · строки 457–470

```
459 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
460 Если (InstanceData->SlotRequests.IsValidIndex(ChildIndex))
462   Объявляет — const FPlayAnimSlotRequest& SlotRequest = InstanceData->SlotRequests[ChildIndex];
463   Возвращает SlotRequest.BlendSettings.Blend.BlendOption
465 Иначе
468   Возвращает EAlphaBlendOption::Linear
```

<a id="sym-343715"></a>

## UE::UAF::FPlayAnimSlotTrait::GetCustomBlendCurve

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 472 · function

```
UCurveFloat * UE::UAF::FPlayAnimSlotTrait::GetCustomBlendCurve(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

AST · строки 472–485

```
474 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
475 Если (InstanceData->SlotRequests.IsValidIndex(ChildIndex))
477   Объявляет — const FPlayAnimSlotRequest& SlotRequest = InstanceData->SlotRequests[ChildIndex];
478   Возвращает SlotRequest.BlendSettings.Blend.CustomCurve
480 Иначе
483   Возвращает nullptr
```

<a id="sym-343716"></a>

## UE::UAF::FPlayAnimSlotTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 487 · function

```
float UE::UAF::FPlayAnimSlotTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<IInertializerBlend> & Binding,int32 ChildIndex) const
```

AST · строки 487–508

```
489 Объявляет — const FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
490 Если (InstanceData->SlotRequests.IsValidIndex(ChildIndex))
492   Объявляет — const FPlayAnimSlotRequest& SlotRequest = InstanceData->SlotRequests[ChildIndex];
493   Если (SlotRequest.BlendSettings.BlendMode == EAnimNextInjectionBlendMode::Inertialization)
495     Возвращает SlotRequest.BlendSettings.Blend.BlendTime
497   Иначе
500     Возвращает 0.0f
503 Иначе
506   Возвращает 0.0f
```

<a id="sym-343717"></a>

## UE::UAF::FPlayAnimSlotTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.cpp, строка 510 · function

```
void UE::UAF::FPlayAnimSlotTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 510–534

```
512 Вызывает IGarbageCollection::AddReferencedObjects(Context, Binding, Collector)
514 Объявляет — FInstanceData* InstanceData = Binding.GetInstanceData<FInstanceData>();
516 Если (InstanceData->PendingRequest.Request)
518   Вызывает InstanceData->PendingRequest.Request->AddReferencedObjects(Collector)
521 Перебор — for (FPlayAnimSlotRequest& SlotRequest : InstanceData->SlotRequests)
523   Если (SlotRequest.Request)
525     Вызывает SlotRequest.Request->AddReferencedObjects(Collector)
528   Вызывает Collector.AddReferencedObject(SlotRequest.AnimationGraph)
529   Если (FAnimNextGraphInstance* ImplPtr = SlotRequest.GraphInstance.Get())
531     Вызывает Collector.AddPropertyReferencesWithStructARO(FAnimNextGraphInstance::StaticStruct(), ImplPtr)
```

<a id="sym-343718"></a>

## UE::UAF::FPlayAnimSlotTrait::FPlayAnimPendingRequest::IsValid

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 76 · function

```
bool UE::UAF::FPlayAnimSlotTrait::FPlayAnimPendingRequest::IsValid() const
```

AST · строки 76–76

```
76 Возвращает !!Request || bStop
```

<a id="sym-343719"></a>

## UE::UAF::FPlayAnimSlotTrait::FPlayAnimPendingRequest::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 79 · function

```
void UE::UAF::FPlayAnimSlotTrait::FPlayAnimPendingRequest::Reset()
```

AST · строки 79–83

```
81 Записывает в Request значение nullptr
82 Записывает в bStop значение false
```

<a id="sym-343720"></a>

## UE::UAF::FPlayAnimSlotTrait::FPlayAnimSlotRequest::Initialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 111 · prototype

```
void UE::UAF::FPlayAnimSlotTrait::FPlayAnimSlotRequest::Initialize(FInjectionRequestPtr InRequest,const FInjectionBlendSettings & InBlendSettings,const UUAFAnimGraph * InAnimationGraph)
```

Комментарий исходника

```
Initializes a request to begin playing
```

<a id="sym-343721"></a>

## UE::UAF::FPlayAnimSlotTrait::FPlayAnimSlotRequest::GetChildPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 113 · function

```
FWeakTraitPtr UE::UAF::FPlayAnimSlotTrait::FPlayAnimSlotRequest::GetChildPtr() const
```

AST · строки 113–124

```
115 Если (State == EPlayAnimRequestState::ActiveSource)
117   Возвращает ChildPtr
119 Иначе
119   Если (GraphInstance)
121     Возвращает GraphInstance->GraphInstancePtr
123 Возвращает FWeakTraitPtr()
```

<a id="sym-343722"></a>

## UE::UAF::FPlayAnimSlotTrait::FindFreeRequestIndexOrAdd

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 143 · prototype

```
int32 UE::UAF::FPlayAnimSlotTrait::FindFreeRequestIndexOrAdd(FInstanceData & InstanceData)
```

[Разбор связанной реализации](symbols-0344.md#sym-343701)

Комментарий исходника

```
Internal impl
```

<a id="sym-343723"></a>

## UE::UAF::FPlayAnimSlotTrait::OnInjectEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 146 · prototype

```
ETraitStackPropagation UE::UAF::FPlayAnimSlotTrait::OnInjectEvent(const FExecutionContext & Context,FTraitBinding & Binding,FInjection_InjectEvent & Event) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343702)

Комментарий исходника

```
Event handling impl
```

<a id="sym-343724"></a>

## UE::UAF::FPlayAnimSlotTrait::OnUninjectEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 147 · prototype

```
ETraitStackPropagation UE::UAF::FPlayAnimSlotTrait::OnUninjectEvent(const FExecutionContext & Context,FTraitBinding & Binding,FInjection_UninjectEvent & Event) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343703)

<a id="sym-343725"></a>

## UE::UAF::FPlayAnimSlotTrait::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 150 · prototype

```
void UE::UAF::FPlayAnimSlotTrait::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343706)

Комментарий исходника

```
IUpdate impl
```

<a id="sym-343726"></a>

## UE::UAF::FPlayAnimSlotTrait::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 153 · prototype

```
void UE::UAF::FPlayAnimSlotTrait::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343707)

Комментарий исходника

```
IUpdateTraversal impl
```

<a id="sym-343727"></a>

## UE::UAF::FPlayAnimSlotTrait::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 156 · prototype

```
uint32 UE::UAF::FPlayAnimSlotTrait::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343704)

Комментарий исходника

```
IHierarchy impl
```

<a id="sym-343728"></a>

## UE::UAF::FPlayAnimSlotTrait::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 157 · prototype

```
void UE::UAF::FPlayAnimSlotTrait::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343705)

<a id="sym-343729"></a>

## UE::UAF::FPlayAnimSlotTrait::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 160 · prototype

```
float UE::UAF::FPlayAnimSlotTrait::GetBlendWeight(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343708)

Комментарий исходника

```
IDiscreteBlend impl
```

<a id="sym-343730"></a>

## UE::UAF::FPlayAnimSlotTrait::GetBlendDestinationChildIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 161 · prototype

```
int32 UE::UAF::FPlayAnimSlotTrait::GetBlendDestinationChildIndex(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343709)

<a id="sym-343731"></a>

## UE::UAF::FPlayAnimSlotTrait::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 162 · prototype

```
void UE::UAF::FPlayAnimSlotTrait::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343710)

<a id="sym-343732"></a>

## UE::UAF::FPlayAnimSlotTrait::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 163 · prototype

```
void UE::UAF::FPlayAnimSlotTrait::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343711)

<a id="sym-343733"></a>

## UE::UAF::FPlayAnimSlotTrait::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 164 · prototype

```
void UE::UAF::FPlayAnimSlotTrait::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343712)

<a id="sym-343734"></a>

## UE::UAF::FPlayAnimSlotTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 167 · prototype

```
float UE::UAF::FPlayAnimSlotTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343713)

Комментарий исходника

```
ISmoothBlend impl
```

<a id="sym-343735"></a>

## UE::UAF::FPlayAnimSlotTrait::GetBlendType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 168 · prototype

```
EAlphaBlendOption UE::UAF::FPlayAnimSlotTrait::GetBlendType(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343714)

<a id="sym-343736"></a>

## UE::UAF::FPlayAnimSlotTrait::GetCustomBlendCurve

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 169 · prototype

```
UCurveFloat * UE::UAF::FPlayAnimSlotTrait::GetCustomBlendCurve(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343715)

<a id="sym-343737"></a>

## UE::UAF::FPlayAnimSlotTrait::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 172 · prototype

```
float UE::UAF::FPlayAnimSlotTrait::GetBlendTime(FExecutionContext & Context,const TTraitBinding<IInertializerBlend> & Binding,int32 ChildIndex) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343716)

Комментарий исходника

```
IInertializerBlend impl
```

<a id="sym-343738"></a>

## UE::UAF::FPlayAnimSlotTrait::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/PlayAnim/PlayAnimSlotTrait.h, строка 175 · prototype

```
void UE::UAF::FPlayAnimSlotTrait::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

[Разбор связанной реализации](symbols-0344.md#sym-343717)

Комментарий исходника

```
IGarbageCollection impl
```

<a id="sym-343739"></a>

## UE::UAF::Private::FScopedInterfaceEntry::FScopedInterfaceEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 52 · function

```
UE::UAF::Private::FScopedInterfaceEntry::FScopedInterfaceEntry(const FTraitBinding & InTrait,FTraitInterfaceUID InInterfaceUID)
```

AST · строки 52–57

```
53 Инициализирует — : Stack(*InTrait.GetStack()) , InterfaceUID(InInterfaceUID) , TraitIndex(InTrait.GetTraitIndex())
56 Пустое тело функции.
```

<a id="sym-343740"></a>

## UE::UAF::Private::FScopedInterfaceEntry::LazilyCacheTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 60 · function

```
bool UE::UAF::Private::FScopedInterfaceEntry::LazilyCacheTrait()
```

AST · строки 60–79

```
62 Если (bIsTraitCached)
64   Возвращает true
67 Если (!Stack.GetTrait(TraitIndex, Trait))
69   Возвращает false
72 Если (!Trait.AsInterfaceImpl(InterfaceUID, Trait))
74   Возвращает false
77 Записывает в bIsTraitCached значение true
78 Возвращает true
```

<a id="sym-343741"></a>

## UE::UAF::FExecutionContext::FExecutionContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 83 · function

```
UE::UAF::FExecutionContext::FExecutionContext()
```

AST · строки 83–88

```
84 Инициализирует — : MemStack(FMemStack::Get()) , NodeTemplateRegistry(FNodeTemplateRegistry::Get()) , TraitRegistry(FTraitRegistry::Get())
87 Пустое тело функции.
```

<a id="sym-343742"></a>

## UE::UAF::FExecutionContext::FExecutionContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 90 · function

```
UE::UAF::FExecutionContext::FExecutionContext(FAnimNextGraphInstance & InGraphInstance)
```

AST · строки 90–94

```
91 Инициализирует — : FExecutionContext()
93 Вызывает BindTo(InGraphInstance)
```

<a id="sym-343743"></a>

## UE::UAF::FExecutionContext::BindTo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 96 · function

```
void UE::UAF::FExecutionContext::BindTo(FAnimNextGraphInstance & InGraphInstance)
```

AST · строки 96–105

```
98 Объявляет — FAnimNextGraphInstance* InRootGraphInstance = InGraphInstance.GetRootGraphInstance();
99 Если (RootGraphInstance == InRootGraphInstance)
101   Завершает вызов без значения
104 Записывает в RootGraphInstance значение InRootGraphInstance
```

<a id="sym-343744"></a>

## UE::UAF::FExecutionContext::BindTo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 107 · function

```
void UE::UAF::FExecutionContext::BindTo(const FWeakTraitPtr & TraitPtr)
```

AST · строки 107–113

```
109 Если (const FNodeInstance* NodeInstance = TraitPtr.GetNodeInstance())
111   Вызывает BindTo(NodeInstance->GetOwner())
```

<a id="sym-343745"></a>

## UE::UAF::FExecutionContext::IsBound

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 115 · function

```
bool UE::UAF::FExecutionContext::IsBound() const
```

Результат определяет оператор != для левого операнда RootGraphInstance и правого операнда nullptr.

AST · строки 115–118

```
117 Возвращает RootGraphInstance != nullptr
```

<a id="sym-343746"></a>

## UE::UAF::FExecutionContext::IsBoundTo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 120 · function

```
bool UE::UAF::FExecutionContext::IsBoundTo(const FAnimNextGraphInstance & InGraphInstance) const
```

AST · строки 120–123

```
122 Возвращает RootGraphInstance == InGraphInstance.GetRootGraphInstance()
```

<a id="sym-343747"></a>

## UE::UAF::FExecutionContext::AllocateNodeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 125 · function

```
FTraitPtr UE::UAF::FExecutionContext::AllocateNodeInstance(FAnimNextGraphInstance & GraphInstance,FAnimNextTraitHandle ChildTraitHandle) const
```

AST · строки 125–207

```
127 Вызывает LLM_SCOPE_BYNAME(TEXT("UAF/AnimGraph"))
129 Если (!ChildTraitHandle.IsValid())
131   Вызывает UE_LOGF(LogAnimation, Log, "FExecutionContext::AllocateNodeInstance: Could not allocate node instance - The provided trait handle is not valid.")
132   Возвращает FTraitPtr()
135 Если (!ensureMsgf(IsBound(), TEXT("FExecutionContext::AllocateNodeInstance: Could not allocate node instance - The execution context is not bound to a valid graph instance.")))
137   Возвращает FTraitPtr()
140 Если (!ensureMsgf(GraphInstance.GetAnimationGraph() != nullptr, TEXT("FExecutionContext::AllocateNodeInstance: Could not allocate node instance - The provided graph instance has no valid animation graph.")))
142   Возвращает FTraitPtr()
145 Объявляет — const FNodeHandle ChildNodeHandle = ChildTraitHandle.GetNodeHandle();
146 Объявляет — const uint32 ChildTraitIndex = ChildTraitHandle.GetTraitIndex();
148 Объявляет — const FNodeDescription& NodeDesc = GetNodeDescription(GraphInstance, ChildNodeHandle);
149 Объявляет — const FNodeTemplate* NodeTemplate = GetNodeTemplate(NodeDesc);
151 Если (!ensureMsgf(NodeTemplate != nullptr, TEXT("FExecutionContext::AllocateNodeInstance: Could not allocate node instance - Node template wasn't found, node descriptor might be corrupted")))
153   Возвращает FTraitPtr()
155 Иначе
155   Если (ChildTraitIndex >= NodeTemplate->GetNumTraits())
157     Вызывает UE_LOGF(LogAnimation, Warning, "FExecutionContext::AllocateNodeInstance: Could not allocate node instance - The requested trait index doesn't exist on that node descriptor.")
158     Возвращает FTraitPtr()
162 Объявляет — const uint32 InstanceSize = NodeDesc.GetNodeInstanceDataSize();
163 Объявляет — uint8* NodeInstanceBuffer = reinterpret_cast<uint8*>(FMemory::Malloc(InstanceSize, 16));
164 Объявляет — FNodeInstance* NodeInstance = new(NodeInstanceBuffer) FNodeInstance(GraphInstance, ChildNodeHandle);
167 Объявляет — FTraitStackBinding StackBinding;
168 Записывает в StackBinding.Context значение this
169 Записывает в StackBinding.NodeInstance значение NodeInstance
170 Записывает в StackBinding.NodeDescription значение &NodeDesc
171 Записывает в StackBinding.NodeTemplate значение NodeTemplate
175 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
176 Объявляет — const FTraitTemplate* StartDesc = TraitDescs;
177 Объявляет — const FTraitTemplate* EndDesc = TraitDescs + NodeTemplate->GetNumTraits();
179 Цикл — for (const FTraitTemplate* TraitDesc = StartDesc; TraitDesc != EndDesc; ++TraitDesc)
181   Объявляет — const FTrait* Trait = GetTrait(*TraitDesc);
182   Если (Trait == nullptr)
184     Переходит к следующей итерации — continue;
187   Объявляет — const uint32 TraitIndex = TraitDesc - TraitDescs;
189   Если (TraitDesc->GetMode() == ETraitMode::Base)
192     Записывает в StackBinding.BaseTraitIndex значение TraitIndex
193     Записывает в StackBinding.TopTraitIndex значение TraitDesc->GetNumStackTraits() - 1
196   Объявляет — const FTraitBinding Binding(&StackBinding, Trait, TraitIndex);
198   Если (TraitDesc->IsGCAware())
200     Вызывает GraphInstance.RegisterWithGC(Binding.GetTraitPtr())
203   Вызывает Trait->ConstructTraitInstance(*this, Binding)
206 Возвращает FTraitPtr(NodeInstance, ChildTraitIndex)
```

<a id="sym-343748"></a>

## UE::UAF::FExecutionContext::AllocateNodeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 209 · function

```
FTraitPtr UE::UAF::FExecutionContext::AllocateNodeInstance(const FWeakTraitPtr & ParentBinding,FAnimNextTraitHandle ChildTraitHandle) const
```

AST · строки 209–306

```
211 Вызывает LLM_SCOPE_BYNAME(TEXT("UAF/AnimGraph"))
213 Если (!ChildTraitHandle.IsValid())
215   Вызывает UE_LOGF(LogAnimation, Log, "FExecutionContext::AllocateNodeInstance: Could not allocate node instance - The provided trait handle is not valid.")
216   Возвращает FTraitPtr()
219 Если (!ensureMsgf(IsBound(), TEXT("FExecutionContext::AllocateNodeInstance: Could not allocate node instance - The execution context is not bound to a valid graph instance.")))
221   Возвращает FTraitPtr()
224 Если (!ensureMsgf(ParentBinding.IsValid(), TEXT("FExecutionContext::AllocateNodeInstance: Could not allocate node instance - The provided parent binding was not valid.")))
226   Возвращает FTraitPtr()
229 Объявляет — FNodeInstance* ParentNodeInstance = ParentBinding.GetNodeInstance();
230 Объявляет — FAnimNextGraphInstance& GraphInstance = ParentNodeInstance->GetOwner();
232 Объявляет — const FNodeHandle ChildNodeHandle = ChildTraitHandle.GetNodeHandle();
233 Объявляет — const uint32 ChildTraitIndex = ChildTraitHandle.GetTraitIndex();
235 Объявляет — const FNodeDescription& NodeDesc = GetNodeDescription(GraphInstance, ChildNodeHandle);
236 Объявляет — const FNodeTemplate* NodeTemplate = GetNodeTemplate(NodeDesc);
238 Если (!ensureMsgf(NodeTemplate != nullptr, TEXT("FExecutionContext::AllocateNodeInstance: Could not allocate node instance - Node template wasn't found, node descriptor might be corrupted")))
240   Возвращает FTraitPtr()
242 Иначе
242   Если (ChildTraitIndex >= NodeTemplate->GetNumTraits())
244     Вызывает UE_LOGF(LogAnimation, Warning, "FExecutionContext::AllocateNodeInstance: Could not allocate node instance - The requested trait index doesn't exist on that node descriptor.")
245     Возвращает FTraitPtr()
252 Если (ParentNodeInstance->GetNodeHandle() == ChildNodeHandle)
254   Возвращает FTraitPtr(ParentNodeInstance, FTraitPtr::IS_WEAK_BIT, ChildTraitIndex)
258 Объявляет — const uint32 InstanceSize = NodeDesc.GetNodeInstanceDataSize();
259 Объявляет — uint8* NodeInstanceBuffer = reinterpret_cast<uint8*>(FMemory::Malloc(InstanceSize, 16));
260 Объявляет — FNodeInstance* NodeInstance = new(NodeInstanceBuffer) FNodeInstance(GraphInstance, ChildNodeHandle);
263 Объявляет — FTraitStackBinding StackBinding;
264 Записывает в StackBinding.Context значение this
265 Записывает в StackBinding.NodeInstance значение NodeInstance
266 Записывает в StackBinding.NodeDescription значение &NodeDesc
267 Записывает в StackBinding.NodeTemplate значение NodeTemplate
271 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
272 Объявляет — const FTraitTemplate* StartDesc = TraitDescs;
273 Объявляет — const FTraitTemplate* EndDesc = TraitDescs + NodeTemplate->GetNumTraits();
275 Цикл — for (const FTraitTemplate* TraitDesc = StartDesc; TraitDesc != EndDesc; ++TraitDesc)
277   Объявляет — const FTrait* Trait = GetTrait(*TraitDesc);
278   Если (Trait == nullptr)
280     Переходит к следующей итерации — continue;
283   Объявляет — const uint32 TraitIndex = TraitDesc - TraitDescs;
285   Если (TraitDesc->GetMode() == ETraitMode::Base)
288     Записывает в StackBinding.BaseTraitIndex значение TraitIndex
289     Записывает в StackBinding.TopTraitIndex значение TraitDesc->GetNumStackTraits() - 1
292   Объявляет — const FTraitBinding Binding(&StackBinding, Trait, TraitIndex);
295   Если (TraitDesc->IsGCAware())
297     Объявляет — const FWeakTraitPtr TraitPtr = Binding.GetTraitPtr();
298     Объявляет — FAnimNextGraphInstance& Instance = TraitPtr.GetNodeInstance()->GetOwner();
299     Вызывает Instance.RegisterWithGC(TraitPtr)
302   Вызывает Trait->ConstructTraitInstance(*this, Binding)
305 Возвращает FTraitPtr(NodeInstance, ChildTraitIndex)
```

<a id="sym-343749"></a>

## UE::UAF::FExecutionContext::ReleaseNodeInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 308 · function

```
void UE::UAF::FExecutionContext::ReleaseNodeInstance(FTraitPtr & NodePtr) const
```

AST · строки 308–379

```
310 Если (!NodePtr.IsValid())
312   Завершает вызов без значения
315 Объявляет — FNodeInstance* NodeInstance = NodePtr.GetNodeInstance();
317 Если (!ensureMsgf(IsBoundTo(NodeInstance->GetOwner()), TEXT("FExecutionContext::ReleaseNodeInstance: The execution context isn't bound to the right graph instance")))
319   Завершает вызов без значения
323 Записывает в NodePtr.PackedPointerAndFlags значение 0
324 Записывает в NodePtr.TraitIndex значение 0
326 Если (NodeInstance->RemoveReference())
328   Завершает вызов без значения
331 Объявляет — const FNodeDescription& NodeDesc = GetNodeDescription(*NodeInstance);
332 Объявляет — const FNodeTemplate* NodeTemplate = GetNodeTemplate(NodeDesc);
333 Если (!ensureMsgf(NodeTemplate != nullptr, TEXT("FExecutionContext::ReleaseNodeInstance: Could not release node instance - Node template wasn't found, node descriptor is perhaps corrupted (we'll leak the node memory)")))
335   Завершает вызов без значения
339 Объявляет — FTraitStackBinding StackBinding;
340 Записывает в StackBinding.Context значение this
341 Записывает в StackBinding.NodeInstance значение NodeInstance
342 Записывает в StackBinding.NodeDescription значение &NodeDesc
343 Записывает в StackBinding.NodeTemplate значение NodeTemplate
347 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
348 Объявляет — const FTraitTemplate* StartDesc = TraitDescs + NodeTemplate->GetNumTraits() - 1;
349 Объявляет — const FTraitTemplate* EndDesc = TraitDescs - 1;
350 Цикл — for (const FTraitTemplate* TraitDesc = StartDesc; TraitDesc != EndDesc; --TraitDesc)
352   Объявляет — const FTrait* Trait = GetTrait(*TraitDesc);
353   Если (Trait == nullptr)
355     Переходит к следующей итерации — continue;
359   Объявляет — const FTraitTemplate* BaseTraitDesc = TraitDesc - TraitDesc->GetTraitIndex();
360   Записывает в StackBinding.BaseTraitIndex значение BaseTraitDesc - TraitDescs
361   Записывает в StackBinding.TopTraitIndex значение StackBinding.BaseTraitIndex + BaseTraitDesc->GetNumStackTraits() - 1
363   Объявляет — const uint32 TraitIndex = TraitDesc - TraitDescs;
364   Объявляет — const FTraitBinding Binding(&StackBinding, Trait, TraitIndex);
367   Если (TraitDesc->IsGCAware())
369     Объявляет — const FWeakTraitPtr TraitPtr = Binding.GetTraitPtr();
370     Объявляет — FAnimNextGraphInstance& Instance = TraitPtr.GetNodeInstance()->GetOwner();
371     Вызывает Instance.UnregisterWithGC(TraitPtr)
374   Вызывает Trait->DestructTraitInstance(*this, Binding)
377 Вызывает NodeInstance->~FNodeInstance()
378 Вызывает FMemory::Free(NodeInstance)
```

<a id="sym-343750"></a>

## UE::UAF::FExecutionContext::GetStack

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 381 · function

```
bool UE::UAF::FExecutionContext::GetStack(const FWeakTraitPtr & TraitPtr,FTraitStackBinding & OutStackBinding) const
```

AST · строки 381–398

```
383 Если (!TraitPtr.IsValid())
385   Вызывает OutStackBinding.Reset()
386   Вызывает UE_LOGF(LogAnimation, Warning, "FExecutionContext::GetStack: Provided trait pointer was not valid.")
387   Возвращает false
390 Если (!ensureMsgf(IsBoundTo(TraitPtr.GetNodeInstance()->GetOwner()), TEXT("FExecutionContext::GetStack: The execution context isn't bound to the right graph instance")))
392   Вызывает OutStackBinding.Reset()
393   Возвращает false
396 Записывает в OutStackBinding значение FTraitStackBinding(*this, TraitPtr)
397 Возвращает OutStackBinding.IsValid()
```

<a id="sym-343751"></a>

## UE::UAF::FExecutionContext::PushScopedInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 400 · function

```
void UE::UAF::FExecutionContext::PushScopedInterfaceImpl(FTraitInterfaceUID InterfaceUID,const FTraitBinding & Binding)
```

AST · строки 400–438

```
402 Если (!Binding.IsValid())
404   Вызывает UE_LOGF(LogAnimation, Warning, "FExecutionContext::PushScopedInterfaceImpl: Cannot push scoped interface - Provided trait binding is not valid.")
405   Завершает вызов без значения
411 Объявляет — Private::FScopedInterfaceEntry* ScopedEntry = FreeScopedInterfaceEntryStackHead;
412 Если (ScopedEntry != nullptr)
415   Записывает в FreeScopedInterfaceEntryStackHead значение ScopedEntry->NextFreeEntry
418   Записывает в ScopedEntry->Stack значение *Binding.GetStack()
419   Записывает в ScopedEntry->TraitIndex значение Binding.GetTraitIndex()
420   Записывает в ScopedEntry->InterfaceUID значение InterfaceUID
421   Записывает в ScopedEntry->bIsTraitCached значение false
422   Записывает в ScopedEntry->NextFreeEntry значение nullptr
424 Иначе
427   Записывает в ScopedEntry значение new(MemStack) Private::FScopedInterfaceEntry(Binding, InterfaceUID)
430 Записывает в ScopedEntry->PrevScopedInterfaceStackEntry значение ScopedInterfaceStackHead
431 Записывает в ScopedInterfaceStackHead значение ScopedEntry
433 Ветка препроцессора — #if !UE_BUILD_TEST && !UE_BUILD_SHIPPING
436   Вызывает ensure(ScopedEntry->LazilyCacheTrait())
```

<a id="sym-343752"></a>

## UE::UAF::FExecutionContext::PopScopedInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 440 · function

```
bool UE::UAF::FExecutionContext::PopScopedInterfaceImpl(FTraitInterfaceUID InterfaceUID,const FTraitBinding & Binding)
```

AST · строки 440–468

```
442 Если (!Binding.IsValid())
444   Вызывает UE_LOGF(LogAnimation, Warning, "FExecutionContext::PopScopedInterfaceImpl: Cannot pop scoped interface - Provided trait binding is not valid.")
445   Возвращает false
452 Объявляет — Private::FScopedInterfaceEntry* Entry = ScopedInterfaceStackHead;
453 Если (Entry->InterfaceUID == InterfaceUID && // Same interface Entry->Stack == *Binding.GetStack() && // Same stack Entry->TraitIndex == Binding.GetTraitIndex())
459   Объявляет — Private::FScopedInterfaceEntry* PrevEntry = Entry->PrevScopedInterfaceStackEntry;
460   Записывает в Entry->NextFreeEntry значение FreeScopedInterfaceEntryStackHead
461   Записывает в FreeScopedInterfaceEntryStackHead значение Entry
462   Записывает в ScopedInterfaceStackHead значение PrevEntry
464   Возвращает true
467 Возвращает false
```

<a id="sym-343753"></a>

## UE::UAF::FExecutionContext::PopStackScopedInterfaces

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 470 · function

```
bool UE::UAF::FExecutionContext::PopStackScopedInterfaces(const FTraitStackBinding & StackBinding)
```

AST · строки 470–505

```
472 Если (!StackBinding.IsValid())
474   Вызывает UE_LOGF(LogAnimation, Warning, "FExecutionContext::PopStackScopedInterfaces: Cannot pop scoped interfaces - Provided stack binding is not valid.")
475   Возвращает false
478 Объявляет — bool bAnyPopped = false;
481 Объявляет — Private::FScopedInterfaceEntry* Entry = ScopedInterfaceStackHead;
482 Цикл с условием — while (Entry != nullptr)
484   Если (Entry->Stack != StackBinding)
487     Выходит из ближайшего цикла или switch — break;
492   Объявляет — Private::FScopedInterfaceEntry* PrevEntry = Entry->PrevScopedInterfaceStackEntry;
493   Записывает в Entry->NextFreeEntry значение FreeScopedInterfaceEntryStackHead
494   Записывает в FreeScopedInterfaceEntryStackHead значение Entry
495   Записывает в ScopedInterfaceStackHead значение PrevEntry
496   Записывает в bAnyPopped значение true
501   Записывает в Entry значение PrevEntry
504 Возвращает bAnyPopped
```

<a id="sym-343754"></a>

## UE::UAF::FExecutionContext::GetScopedInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 507 · function

```
bool UE::UAF::FExecutionContext::GetScopedInterfaceImpl(FTraitInterfaceUID InterfaceUID,FTraitBinding & OutBinding) const
```

AST · строки 507–529

```
510 Объявляет — Private::FScopedInterfaceEntry* Entry = ScopedInterfaceStackHead;
511 Цикл с условием — while (Entry != nullptr)
513   Если (Entry->InterfaceUID == InterfaceUID)
516     Вызывает Entry->LazilyCacheTrait()
518     Записывает в OutBinding значение Entry->Trait
519     Возвращает true
523   Записывает в Entry значение Entry->PrevScopedInterfaceStackEntry
527 Вызывает OutBinding.Reset()
528 Возвращает false
```

<a id="sym-343755"></a>

## UE::UAF::FExecutionContext::ForEachScopedInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 531 · function

```
void UE::UAF::FExecutionContext::ForEachScopedInterfaceImpl(FTraitInterfaceUID InterfaceUID,TFunctionRef<bool (FTraitBinding & Binding)> InFunction) const
```

AST · строки 531–552

```
534 Объявляет — Private::FScopedInterfaceEntry* Entry = ScopedInterfaceStackHead;
535 Цикл с условием — while (Entry != nullptr)
537   Если (Entry->InterfaceUID == InterfaceUID)
540     Вызывает Entry->LazilyCacheTrait()
542     Объявляет — const bool bContinueSearching = InFunction(Entry->Trait);
543     Если (!bContinueSearching)
545       Выходит из ближайшего цикла или switch — break;
550   Записывает в Entry значение Entry->PrevScopedInterfaceStackEntry
```

<a id="sym-343756"></a>

## UE::UAF::FExecutionContext::ForEachComponent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 554 · function

```
void UE::UAF::FExecutionContext::ForEachComponent(TFunctionRef<bool (FUAFGraphInstanceComponent &)> InFunction) const
```

AST · строки 554–558

```
556 Вызывает check(IsBound())
557 Вызывает RootGraphInstance->ForEachComponent<FUAFGraphInstanceComponent>(InFunction)
```

<a id="sym-343757"></a>

## UE::UAF::FExecutionContext::RaiseInputTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 560 · function

```
void UE::UAF::FExecutionContext::RaiseInputTraitEvent(FAnimNextTraitEventPtr Event)
```

AST · строки 560–563

```
562 Вызывает ensureMsgf(false, TEXT("Raising input trait events is not supported in this context"))
```

<a id="sym-343758"></a>

## UE::UAF::FExecutionContext::RaiseOutputTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 565 · function

```
void UE::UAF::FExecutionContext::RaiseOutputTraitEvent(FAnimNextTraitEventPtr Event)
```

AST · строки 565–568

```
567 Вызывает ensureMsgf(false, TEXT("Raising output trait events is not supported in this context"))
```

<a id="sym-343759"></a>

## UE::UAF::FExecutionContext::GetNodeDescription

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 570 · function

```
const FNodeDescription & UE::UAF::FExecutionContext::GetNodeDescription(const FAnimNextGraphInstance & GraphInstance,FNodeHandle NodeHandle) const
```

Границы Ctags · строки 570–575

```
573 Объявляет — const UUAFAnimGraph* AnimationGraph = GraphInstance.GetAnimationGraph();
574 Возвращает *reinterpret_cast<const FNodeDescription*>(&AnimationGraph->SharedDataBuffer[NodeHandle.GetSharedOffset()])
```

<a id="sym-343760"></a>

## UE::UAF::FExecutionContext::GetNodeDescription

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 577 · function

```
const FNodeDescription & UE::UAF::FExecutionContext::GetNodeDescription(const FNodeInstance & NodeInstance) const
```

Границы Ctags · строки 577–581

```
580 Возвращает GetNodeDescription(NodeInstance.GetOwner(), NodeInstance.GetNodeHandle())
```

<a id="sym-343761"></a>

## UE::UAF::FExecutionContext::GetNodeTemplate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 583 · function

```
const FNodeTemplate * UE::UAF::FExecutionContext::GetNodeTemplate(const FNodeDescription & NodeDesc) const
```

AST · строки 583–587

```
585 Вызывает check(NodeDesc.GetTemplateHandle().IsValid())
586 Возвращает NodeTemplateRegistry.Find(NodeDesc.GetTemplateHandle())
```

<a id="sym-343762"></a>

## UE::UAF::FExecutionContext::GetTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 589 · function

```
const FTrait * UE::UAF::FExecutionContext::GetTrait(const FTraitTemplate & Template) const
```

AST · строки 589–593

```
591 Вызывает check(Template.GetRegistryHandle().IsValid())
592 Возвращает TraitRegistry.Find(Template.GetRegistryHandle())
```

<a id="sym-343763"></a>

## UE::UAF::FExecutionContext::GetHostObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 595 · function

```
const UObject * UE::UAF::FExecutionContext::GetHostObject() const
```

AST · строки 595–604

```
597 Объявляет — const FAnimNextModuleInstance* ModuleInstance = GetRootGraphInstance().GetModuleInstance();
598 Если (ModuleInstance)
600   Возвращает ModuleInstance->GetObject()
603 Возвращает nullptr
```

<a id="sym-343764"></a>

## UE::UAF::FExecutionContext::GetBindingObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 606 · function

```
TWeakObjectPtr<const USkeletalMeshComponent> UE::UAF::FExecutionContext::GetBindingObject() const
```

AST · строки 606–618

```
609 Если (IsBound())
611   Если (FAnimNextModuleInstance* SystemInstance = RootGraphInstance->GetModuleInstance())
613     Возвращает SystemInstance->GetOrAddComponent<FUAFSystemOutputComponent>().GetSkeletalMeshComponent()
617 Возвращает TWeakObjectPtr<const USkeletalMeshComponent>()
```

<a id="sym-343765"></a>

## UE::UAF::FExecutionContext::GetDebugDrawInterface

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 621 · function

```
FRigVMDrawInterface * UE::UAF::FExecutionContext::GetDebugDrawInterface() const
```

AST · строки 621–625

```
623 Вызывает check(IsBound())
624 Возвращает RootGraphInstance->GetModuleInstance()->GetDebugDrawInterface()
```

<a id="sym-343766"></a>

## UE::UAF::FExecutionContext::GetHostTransform

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 627 · function

```
const FTransform UE::UAF::FExecutionContext::GetHostTransform() const
```

AST · строки 627–642

```
629 Если (const UObject* ContextObject = GetHostObject())
631   Если (const UActorComponent* ActorComponent = Cast<UActorComponent>(ContextObject))
633     Если (const AActor* OwningActor = ActorComponent->GetOwner())
635       Возвращает OwningActor->GetActorTransform()
641 Возвращает FTransform::Identity
```

<a id="sym-343767"></a>

## UE::UAF::FExecutionContext::Log

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/ExecutionContext.cpp, строка 645 · function

```
void UE::UAF::FExecutionContext::Log(ELogVerbosity::Type Verbosity,const FString & InMessage,const FString & TraitName) const
```

AST · строки 645–672

```
647 Объявляет — const UObject* HostObject = GetHostObject();
648 Объявляет — const UObject* SystemOwner = HostObject ? HostObject->GetOuter() : nullptr;
649 Объявляет — const UObject* RootGraphAsset = IsBound() ? RootGraphInstance->GetAsset<UObject>() : nullptr;
651 Выбор ветви — switch (Verbosity)
653   Ветка ELogVerbosity::Fatal
654     Вызывает UE_LOGFMT(LogAnimation, Fatal, "{TraitName}: {Message} - [Root Graph: {GraphPath}] [Owner: {OwnerPath}]", TraitName, InMessage, FSoftObjectPath(RootGraphAsset), FSoftObjectPath(SystemOwner))
655     Выходит из ближайшего цикла или switch — break;
656   Ветка ELogVerbosity::Error
657     Вызывает UE_LOGFMT(LogAnimation, Error, "{TraitName}: {Message} - [Root Graph: {GraphPath}] [Owner: {OwnerPath}]", TraitName, InMessage, FSoftObjectPath(RootGraphAsset), FSoftObjectPath(SystemOwner))
658     Выходит из ближайшего цикла или switch — break;
659   Ветка ELogVerbosity::Warning
660     Вызывает UE_LOGFMT(LogAnimation, Warning, "{TraitName}: {Message} - [Root Graph: {GraphPath}] [Owner: {OwnerPath}]", TraitName, InMessage, FSoftObjectPath(RootGraphAsset), FSoftObjectPath(SystemOwner))
661     Выходит из ближайшего цикла или switch — break;
662   Ветка ELogVerbosity::Display
663     Вызывает UE_LOGFMT(LogAnimation, Display, "{TraitName}: {Message} - [Root Graph: {GraphPath}] [Owner: {OwnerPath}]", TraitName, InMessage, FSoftObjectPath(RootGraphAsset), FSoftObjectPath(SystemOwner))
664     Выходит из ближайшего цикла или switch — break;
665   Ветка ELogVerbosity::Log
666     Вызывает UE_LOGFMT(LogAnimation, Log, "{TraitName}: {Message} - [Root Graph: {GraphPath}] [Owner: {OwnerPath}]", TraitName, InMessage, FSoftObjectPath(RootGraphAsset), FSoftObjectPath(SystemOwner))
667     Выходит из ближайшего цикла или switch — break;
668   Ветка default
669     Вызывает UE_LOGFMT(LogAnimation, Error, "Unsupported log category used! Message: {TraitName}: {Message} - [Root Graph: {GraphPath}] [Owner: {OwnerPath}]", TraitName, InMessage, FSoftObjectPath(RootGraphAsset), FSoftObjectPath(SystemOwner))
670     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-343768"></a>

## UE::UAF::FNodeDescription::Serialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeDescription.cpp, строка 12 · function

```
void UE::UAF::FNodeDescription::Serialize(FArchive & Ar)
```

AST · строки 12–55

```
14 Объявляет — const FNodeTemplateRegistry& NodeTemplateRegistry = FNodeTemplateRegistry::Get();
16 Операция — Ar << NodeID
18 Если (Ar.IsSaving())
20   Объявляет — const FNodeTemplate* NodeTemplate = NodeTemplateRegistry.Find(TemplateHandle);
22   Объявляет — uint32 TemplateUID = NodeTemplate->GetUID();
23   Операция — Ar << TemplateUID
25 Иначе
25   Если (Ar.IsLoading())
27     Объявляет — uint32 TemplateUID = 0;
28     Операция — Ar << TemplateUID
30     Записывает в TemplateHandle значение NodeTemplateRegistry.Find(TemplateUID)
32   Иначе
35     Объявляет — int32 TemplateOffset = TemplateHandle.GetTemplateOffset();
36     Операция — Ar << TemplateOffset
40 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
41 Объявляет — const FNodeTemplate* NodeTemplate = NodeTemplateRegistry.Find(TemplateHandle);
43 Объявляет — const uint32 NumTraits = NodeTemplate->GetNumTraits();
44 Объявляет — const FTraitTemplate* TraitTemplates = NodeTemplate->GetTraits();
45 Цикл — for (uint32 TraitIndex = 0; TraitIndex < NumTraits; ++TraitIndex)
47   Объявляет — const FTraitTemplate& TraitTemplate = TraitTemplates[TraitIndex];
49   Объявляет — const FTraitRegistryHandle TraitHandle = TraitTemplate.GetRegistryHandle();
50   Объявляет — FAnimNextTraitSharedData* SharedData = TraitTemplate.GetTraitDescription(*this);
52   Объявляет — const FTrait* Trait = TraitRegistry.Find(TraitHandle);
53   Вызывает Trait->SerializeTraitSharedData(Ar, *SharedData)
```

<a id="sym-343769"></a>

## UE::UAF::Private::GetNumSubStackLatentProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplate.cpp, строка 15 · function

```
uint32 UE::UAF::Private::GetNumSubStackLatentProperties(const FTraitRegistry & TraitRegistry,const FTraitTemplate * TraitTemplates,uint32 NumTraits,uint32 BaseTraitIndex)
```

AST · строки 15–38

```
17 Объявляет — const FTraitTemplate& BaseTraitTemplate = TraitTemplates[BaseTraitIndex];
18 Вызывает check(BaseTraitTemplate.GetMode() == ETraitMode::Base)
20 Объявляет — const uint32 NumSubStackTraits = BaseTraitTemplate.GetNumStackTraits();
21 Объявляет — uint32 NumSubStackLatentProperties = 0;
23 Цикл — for (uint32 SubStackTraitIndex = 0; SubStackTraitIndex < NumSubStackTraits; ++SubStackTraitIndex)
25   Объявляет — const uint32 TraitIndex = BaseTraitIndex + SubStackTraitIndex;
26   Вызывает check(TraitIndex < NumTraits)
28   Объявляет — const FTraitTemplate& TraitTemplate = TraitTemplates[TraitIndex];
29   Объявляет — const FTraitUID TraitUID = TraitTemplate.GetUID();
31   Если (const FTrait* Trait = TraitRegistry.Find(TraitUID))
33     Обновляет NumSubStackLatentProperties операцией += с Trait->GetNumLatentTraitProperties()
37 Возвращает NumSubStackLatentProperties
```

<a id="sym-343770"></a>

## UE::UAF::FNodeTemplate::Serialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplate.cpp, строка 41 · function

```
void UE::UAF::FNodeTemplate::Serialize(FArchive & Ar)
```

AST · строки 41–59

```
43 Операция — Ar << UID
44 Операция — Ar << NumTraits
46 Объявляет — const uint32 NumTraits_ = GetNumTraits();
47 Объявляет — FTraitTemplate* TraitTemplates = GetTraits();
49 Цикл — for (uint32 TraitIndex = 0; TraitIndex < NumTraits_; ++TraitIndex)
51   Вызывает TraitTemplates[TraitIndex].Serialize(Ar)
54 Если (Ar.IsLoading())
57   Вызывает Finalize()
```

<a id="sym-343771"></a>

## UE::UAF::FNodeTemplate::Finalize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplate.cpp, строка 61 · function

```
void UE::UAF::FNodeTemplate::Finalize()
```

AST · строки 61–161

```
63 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
65 Объявляет — const uint32 NumTraits_ = GetNumTraits();
66 Объявляет — FTraitTemplate* TraitTemplates = GetTraits();
68 Объявляет — uint32 SharedDataOffset = sizeof(FNodeDescription);
69 Объявляет — uint32 InstanceDataOffset = sizeof(FNodeInstance);
70 Объявляет — uint32 SharedLatentPropertyHandlesOffset = 0;
71 Объявляет — uint32 MinAlignment32 = alignof(FNodeDescription);
73 Цикл — for (uint32 TraitIndex = 0; TraitIndex < NumTraits_; ++TraitIndex)
75   Объявляет — FTraitTemplate& TraitTemplate = TraitTemplates[TraitIndex];
76   Объявляет — const FTraitUID TraitUID = TraitTemplate.GetUID();
78   Объявляет — uint32 NumLatentProperties = 0;
79   Объявляет — uint32 TraitSharedDataOffset = 0;
80   Объявляет — uint32 TraitSharedLatentPropertyHandlesOffset = 0;
81   Объявляет — uint32 TraitInstanceDataOffset = 0;
83   Объявляет — uint32 NumSubStackLatentProperties = 0;
84   Если (TraitTemplate.GetMode() == ETraitMode::Base)
86     Записывает в NumSubStackLatentProperties значение Private::GetNumSubStackLatentProperties(TraitRegistry, TraitTemplates, NumTraits_, TraitIndex)
90   Если (const FTrait* Trait = TraitRegistry.Find(TraitUID))
92     Объявляет — const FTraitMemoryLayout MemoryLayout = Trait->GetTraitMemoryDescription();
95     Записывает в SharedDataOffset значение Align(SharedDataOffset, MemoryLayout.SharedDataAlignment)
96     Записывает в InstanceDataOffset значение Align(InstanceDataOffset, MemoryLayout.InstanceDataAlignment)
98     Записывает в MinAlignment32 значение FMath::Max(MinAlignment32, MemoryLayout.SharedDataAlignment)
99     Записывает в MinAlignment32 значение FMath::Max(MinAlignment32, MemoryLayout.InstanceDataAlignment)
102     Записывает в TraitSharedDataOffset значение SharedDataOffset
103     Записывает в TraitInstanceDataOffset значение InstanceDataOffset
106     Обновляет SharedDataOffset операцией += с MemoryLayout.SharedDataSize
107     Обновляет InstanceDataOffset операцией += с MemoryLayout.InstanceDataSize
111     Если (TraitTemplate.GetMode() == ETraitMode::Base)
114       Записывает в SharedDataOffset значение Align(SharedDataOffset, alignof(FLatentPropertiesHeader))
117       Записывает в SharedLatentPropertyHandlesOffset значение SharedDataOffset
120       Обновляет SharedDataOffset операцией += с sizeof(FLatentPropertiesHeader) + (NumSubStackLatentProperties * sizeof(FLatentPropertyHandle))
123       Обновляет SharedLatentPropertyHandlesOffset операцией += с sizeof(FLatentPropertiesHeader)
127     Записывает в NumLatentProperties значение Trait->GetNumLatentTraitProperties()
130     Записывает в TraitSharedLatentPropertyHandlesOffset значение SharedLatentPropertyHandlesOffset
131     Обновляет SharedLatentPropertyHandlesOffset операцией += с NumLatentProperties * sizeof(FLatentPropertyHandle)
134   Вызывает check(NumSubStackLatentProperties <= MAX_uint16)
135   Вызывает check(NumLatentProperties <= MAX_uint16)
137   Записывает в TraitTemplate.NumLatentProperties значение static_cast<uint16>(NumLatentProperties)
138   Записывает в TraitTemplate.NumSubStackLatentProperties значение static_cast<uint16>(NumSubStackLatentProperties)
140   Вызывает check(TraitSharedDataOffset <= MAX_uint16)
141   Вызывает check(TraitSharedLatentPropertyHandlesOffset <= MAX_uint16)
142   Вызывает check(TraitInstanceDataOffset <= MAX_uint16)
143   Вызывает check(MinAlignment32 <= MAX_uint8)
146   Записывает в TraitTemplate.NodeSharedOffset значение static_cast<uint16>(TraitSharedDataOffset)
147   Записывает в TraitTemplate.NodeSharedLatentPropertyHandlesOffset значение static_cast<uint16>(TraitSharedLatentPropertyHandlesOffset)
148   Записывает в TraitTemplate.NodeInstanceOffset значение static_cast<uint16>(TraitInstanceDataOffset)
151 Записывает в MinAlignment значение static_cast<uint8>(MinAlignment32)
154 Записывает в SharedDataOffset значение Align(SharedDataOffset, alignof(FNodeDescription))
159 Записывает в NodeSharedDataSize значение SharedDataOffset > MAX_uint16 ? 0 : static_cast<uint16>(SharedDataOffset)
160 Записывает в NodeInstanceDataSize значение InstanceDataOffset > MAX_uint16 ? 0 : static_cast<uint16>(InstanceDataOffset)
```

<a id="sym-343772"></a>

## UE::UAF::FNodeTemplateBuilder::AddTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateBuilder.cpp, строка 12 · function

```
void UE::UAF::FNodeTemplateBuilder::AddTrait(FTraitUID TraitUID)
```

Передаёт управление TraitUIDs.Add с аргументами TraitUID. Сам вызов записан как отдельная инструкция.

AST · строки 12–15

```
14 Вызывает TraitUIDs.Add(TraitUID)
```

<a id="sym-343773"></a>

## UE::UAF::FNodeTemplateBuilder::BuildNodeTemplate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateBuilder.cpp, строка 17 · function

```
FNodeTemplate * UE::UAF::FNodeTemplateBuilder::BuildNodeTemplate(TArray<uint8> & NodeTemplateBuffer) const
```

Возвращает результат BuildNodeTemplate с аргументами TraitUIDs, NodeTemplateBuffer. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает BuildNodeTemplate(TraitUIDs, NodeTemplateBuffer)
```

<a id="sym-343774"></a>

## UE::UAF::FNodeTemplateBuilder::BuildNodeTemplate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateBuilder.cpp, строка 22 · function

```
FNodeTemplate * UE::UAF::FNodeTemplateBuilder::BuildNodeTemplate(TConstArrayView<FTraitUID> InTraitUIDs,TArray<uint8> & NodeTemplateBuffer)
```

AST · строки 22–43

```
24 Вызывает NodeTemplateBuffer.Reset()
26 Объявляет — const uint32 NodeTemplateUID = GetNodeTemplateUID(InTraitUIDs);
28 Вызывает NodeTemplateBuffer.AddUninitialized(sizeof(FNodeTemplate))
29 Операция — new(NodeTemplateBuffer.GetData()) FNodeTemplate(NodeTemplateUID, InTraitUIDs.Num())
31 Цикл — for (int32 TraitIndex = 0; TraitIndex < InTraitUIDs.Num(); ++TraitIndex)
33   Вызывает AppendTemplateTrait(InTraitUIDs, TraitIndex, NodeTemplateBuffer)
37 Объявляет — FNodeTemplate* NodeTemplate = reinterpret_cast<FNodeTemplate*>(NodeTemplateBuffer.GetData());
40 Вызывает NodeTemplate->Finalize()
42 Возвращает NodeTemplate
```

<a id="sym-343775"></a>

## UE::UAF::FNodeTemplateBuilder::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateBuilder.cpp, строка 45 · function

```
void UE::UAF::FNodeTemplateBuilder::Reset()
```

Передаёт управление TraitUIDs.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает TraitUIDs.Reset()
```

<a id="sym-343776"></a>

## UE::UAF::FNodeTemplateBuilder::GetNodeTemplateUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateBuilder.cpp, строка 50 · function

```
uint32 UE::UAF::FNodeTemplateBuilder::GetNodeTemplateUID(TConstArrayView<FTraitUID> InTraitUIDs)
```

AST · строки 50–60

```
52 Объявляет — uint32 NodeTemplateUID = 0;
54 Перебор — for (const FTraitUID& TraitUID : InTraitUIDs)
56   Записывает в NodeTemplateUID значение HashCombineFast(NodeTemplateUID, TraitUID.GetUID())
59 Возвращает NodeTemplateUID
```

<a id="sym-343777"></a>

## UE::UAF::FNodeTemplateBuilder::AppendTemplateTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateBuilder.cpp, строка 62 · function

```
void UE::UAF::FNodeTemplateBuilder::AppendTemplateTrait(TConstArrayView<FTraitUID> InTraitUIDs,int32 TraitIndex,TArray<uint8> & NodeTemplateBuffer)
```

AST · строки 62–113

```
66 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
68 Объявляет — const FTraitUID TraitUID = InTraitUIDs[TraitIndex];
69 Объявляет — const FTraitRegistryHandle TraitHandle = TraitRegistry.FindHandle(TraitUID);
70 Объявляет — const FTrait* Trait = TraitRegistry.Find(TraitHandle);
71 Объявляет — const ETraitMode TraitMode = Trait->GetTraitMode();
73 Объявляет — uint32 TraitIndexOrNumTraits;
74 Если (TraitMode == ETraitMode::Base)
77   Записывает в TraitIndexOrNumTraits значение 1
78   Цикл — for (int32 Index = TraitIndex + 1; Index < InTraitUIDs.Num(); ++Index) // Skip ourself
80     Объявляет — const FTrait* ChildTrait = TraitRegistry.Find(InTraitUIDs[Index]);
81     Если (ChildTrait->GetTraitMode() == ETraitMode::Base)
83       Выходит из ближайшего цикла или switch — break;
87     Операция — TraitIndexOrNumTraits++
90 Иначе
94   Записывает в TraitIndexOrNumTraits значение 1
95   Цикл — for (int32 Index = TraitIndex - 1; Index >= 0; --Index)
97     Объявляет — const FTrait* ParentTrait = TraitRegistry.Find(InTraitUIDs[Index]);
98     Если (ParentTrait->GetTraitMode() == ETraitMode::Base)
100       Выходит из ближайшего цикла или switch — break;
104     Операция — TraitIndexOrNumTraits++
108 Объявляет — const bool bGCAware = Trait->GetTraitInterface(IGarbageCollection::InterfaceUID) != nullptr;
111 Объявляет — const int32 BufferIndex = NodeTemplateBuffer.AddUninitialized(sizeof(FTraitTemplate));
112 Операция — new(&NodeTemplateBuffer[BufferIndex]) FTraitTemplate(TraitUID, TraitHandle, TraitMode, bGCAware, TraitIndexOrNumTraits)
```

<a id="sym-343778"></a>

## UE::UAF::FNodeTemplateRegistry::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateRegistry.cpp, строка 16 · function

```
FNodeTemplateRegistry & UE::UAF::FNodeTemplateRegistry::Get()
```

Границы Ctags · строки 16–20

```
18 Вызывает checkf(Private::GNodeTemplateRegistry, TEXT("Node Template Registry is not instanced. It is only valid to access this while the engine module is loaded."))
19 Возвращает *Private::GNodeTemplateRegistry
```

<a id="sym-343779"></a>

## UE::UAF::FNodeTemplateRegistry::Init

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateRegistry.cpp, строка 22 · function

```
void UE::UAF::FNodeTemplateRegistry::Init()
```

AST · строки 22–28

```
24 Если (ensure(Private::GNodeTemplateRegistry == nullptr))
26   Записывает в Private::GNodeTemplateRegistry значение new FNodeTemplateRegistry()
```

<a id="sym-343780"></a>

## UE::UAF::FNodeTemplateRegistry::Destroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateRegistry.cpp, строка 30 · function

```
void UE::UAF::FNodeTemplateRegistry::Destroy()
```

AST · строки 30–37

```
32 Если (ensure(Private::GNodeTemplateRegistry != nullptr))
34   Операция — delete Private::GNodeTemplateRegistry
35   Записывает в Private::GNodeTemplateRegistry значение nullptr
```

<a id="sym-343781"></a>

## UE::UAF::FNodeTemplateRegistry::Swap

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateRegistry.cpp, строка 40 · function

```
FNodeTemplateRegistry * UE::UAF::FNodeTemplateRegistry::Swap(FNodeTemplateRegistry * Other)
```

AST · строки 40–45

```
42 Объявляет — FNodeTemplateRegistry* Original = Private::GNodeTemplateRegistry;
43 Записывает в Private::GNodeTemplateRegistry значение Other
44 Возвращает Original
```

<a id="sym-343782"></a>

## UE::UAF::FNodeTemplateRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateRegistry.cpp, строка 48 · function

```
FNodeTemplateRegistryHandle UE::UAF::FNodeTemplateRegistry::Find(uint32 NodeTemplateUID) const
```

AST · строки 48–53

```
50 Объявляет — FReadScopeLock Lock(TemplateLock);
51 Объявляет — const FNodeTemplateRegistryHandle* TemplateHandle = TemplateUIDToHandleMap.Find(NodeTemplateUID);
52 Возвращает TemplateHandle != nullptr ? *TemplateHandle : FNodeTemplateRegistryHandle()
```

<a id="sym-343783"></a>

## UE::UAF::FNodeTemplateRegistry::FindOrAdd

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateRegistry.cpp, строка 55 · function

```
FNodeTemplateRegistryHandle UE::UAF::FNodeTemplateRegistry::FindOrAdd(const FNodeTemplate * NodeTemplate)
```

AST · строки 55–96

```
57 Если (NodeTemplate == nullptr)
59   Возвращает FNodeTemplateRegistryHandle()
62 Объявляет — const uint32 TemplateUID = NodeTemplate->GetUID();
65 Объявляет — FReadScopeLock Lock(TemplateLock);
66 Если (FNodeTemplateRegistryHandle* TemplateHandle = TemplateUIDToHandleMap.Find(TemplateUID))
69   Возвращает *TemplateHandle
74 Объявляет — FWriteScopeLock Lock(TemplateLock);
77 Если (FNodeTemplateRegistryHandle* TemplateHandle = TemplateUIDToHandleMap.Find(TemplateUID))
80   Возвращает *TemplateHandle
84 Объявляет — const uint32 TemplateSize = NodeTemplate->GetNodeTemplateSize();
87 Вызывает TemplateBuffer.Append((uint8*)NodeTemplate, TemplateSize)
88 Объявляет — const uint32 TemplateOffset = TemplateBuffer.Num() - TemplateSize;
91 Объявляет — FNodeTemplateRegistryHandle TemplateHandle = FNodeTemplateRegistryHandle::MakeHandle(TemplateOffset);
92 Вызывает TemplateUIDToHandleMap.Add(TemplateUID, TemplateHandle)
94 Возвращает TemplateHandle
```

<a id="sym-343784"></a>

## UE::UAF::FNodeTemplateRegistry::Unregister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateRegistry.cpp, строка 98 · function

```
void UE::UAF::FNodeTemplateRegistry::Unregister(const FNodeTemplate * NodeTemplate)
```

AST · строки 98–109

```
100 Если (NodeTemplate == nullptr)
102   Завершает вызов без значения
105 Объявляет — const uint32 TemplateUID = NodeTemplate->GetUID();
107 Объявляет — FWriteScopeLock Lock(TemplateLock);
108 Вызывает TemplateUIDToHandleMap.Remove(TemplateUID)
```

<a id="sym-343785"></a>

## UE::UAF::FNodeTemplateRegistry::FindMutable

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateRegistry.cpp, строка 111 · function

```
FNodeTemplate * UE::UAF::FNodeTemplateRegistry::FindMutable(FNodeTemplateRegistryHandle TemplateHandle)
```

AST · строки 111–120

```
113 Если (!TemplateHandle.IsValid())
115   Возвращает nullptr
118 Объявляет — FReadScopeLock Lock(TemplateLock);
119 Возвращает reinterpret_cast<FNodeTemplate*>(&TemplateBuffer[TemplateHandle.GetTemplateOffset()])
```

<a id="sym-343786"></a>

## UE::UAF::FNodeTemplateRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateRegistry.cpp, строка 122 · function

```
const FNodeTemplate * UE::UAF::FNodeTemplateRegistry::Find(FNodeTemplateRegistryHandle TemplateHandle) const
```

AST · строки 122–131

```
124 Если (!TemplateHandle.IsValid())
126   Возвращает nullptr
129 Объявляет — FReadScopeLock Lock(TemplateLock);
130 Возвращает reinterpret_cast<const FNodeTemplate*>(&TemplateBuffer[TemplateHandle.GetTemplateOffset()])
```

<a id="sym-343787"></a>

## UE::UAF::FNodeTemplateRegistry::GetNum

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/NodeTemplateRegistry.cpp, строка 133 · function

```
uint32 UE::UAF::FNodeTemplateRegistry::GetNum() const
```

AST · строки 133–137

```
135 Объявляет — FReadScopeLock Lock(TemplateLock);
136 Возвращает TemplateUIDToHandleMap.Num()
```

<a id="sym-343788"></a>

## UE::UAF::FTrait::SerializeTraitSharedData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/Trait.cpp, строка 9 · function

```
void UE::UAF::FTrait::SerializeTraitSharedData(FArchive & Ar,FAnimNextTraitSharedData & SharedData) const
```

AST · строки 9–14

```
11 Объявляет — UScriptStruct* SharedDataStruct = GetTraitSharedDataStruct();
12 Вызывает check(IsAligned(&SharedData, SharedDataStruct->GetMinAlignment()))
13 Вызывает SharedDataStruct->SerializeItem(Ar, &SharedData, nullptr)
```

<a id="sym-343789"></a>

## UE::UAF::FTrait::GetLatentPropertyMemoryLayoutImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/Trait.cpp, строка 16 · function

```
FTraitLatentPropertyMemoryLayout UE::UAF::FTrait::GetLatentPropertyMemoryLayoutImpl(const FAnimNextTraitSharedData & SharedData,FName PropertyName,uint32 PropertyIndex,TArray<FTraitLatentPropertyMemoryLayout> & LatentPropertyMemoryLayouts) const
```

AST · строки 16–45

```
23 Вызывает check(LatentPropertyMemoryLayouts.IsValidIndex(PropertyIndex))
24 Если (LatentPropertyMemoryLayouts[PropertyIndex].Size == 0)
28   Объявляет — const UScriptStruct* SharedDataStruct = GetTraitSharedDataStruct();
29   Объявляет — const FProperty* Property = SharedDataStruct->FindPropertyByName(PropertyName);
30   Вызывает check(Property != nullptr)
32   Записывает в LatentPropertyMemoryLayouts[PropertyIndex].Alignment значение Property->GetMinAlignment()
36   Записывает в LatentPropertyMemoryLayouts[PropertyIndex].LatentPropertyIndex значение GetLatentPropertyIndex(SharedData, PropertyName)
39   Вызывает FPlatformMisc::MemoryBarrier()
41   Записывает в LatentPropertyMemoryLayouts[PropertyIndex].Size значение Property->GetSize()
44 Возвращает LatentPropertyMemoryLayouts[PropertyIndex]
```

<a id="sym-343790"></a>

## UE::UAF::FTrait::BuildTraitInterfaceList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/Trait.cpp, строка 47 · function

```
TArray<FTraitInterfaceUID> UE::UAF::FTrait::BuildTraitInterfaceList(const TConstArrayView<FTraitInterfaceUID> & SuperInterfaces,std::initializer_list<FTraitInterfaceUID> InterfaceList)
```

AST · строки 47–64

```
51 Объявляет — TArray<FTraitInterfaceUID> Result;
52 Вызывает Result.Reserve(SuperInterfaces.Num() + InterfaceList.size())
54 Вызывает Result.Append(SuperInterfaces)
56 Перебор — for (FTraitInterfaceUID InterfaceID : InterfaceList)
58   Вызывает Result.AddUnique(InterfaceID)
61 Вызывает Result.Shrink()
62 Вызывает Result.Sort()
63 Возвращает Result
```

<a id="sym-343791"></a>

## UE::UAF::FTrait::BuildTraitEventList

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/Trait.cpp, строка 66 · function

```
TArray<FTraitEventUID> UE::UAF::FTrait::BuildTraitEventList(const TConstArrayView<FTraitEventUID> & SuperEvents,std::initializer_list<FTraitEventUID> EventList)
```

AST · строки 66–83

```
70 Объявляет — TArray<FTraitEventUID> Result;
71 Вызывает Result.Reserve(SuperEvents.Num() + EventList.size())
73 Вызывает Result.Append(SuperEvents)
75 Перебор — for (FTraitEventUID InterfaceID : EventList)
77   Вызывает Result.AddUnique(InterfaceID)
80 Вызывает Result.Shrink()
81 Вызывает Result.Sort()
82 Возвращает Result
```

<a id="sym-343792"></a>

## UE::UAF::FTrait::SaveTraitSharedData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/Trait.cpp, строка 86 · function

```
void UE::UAF::FTrait::SaveTraitSharedData(const TFunction<FString (FName PropertyName)> & GetTraitProperty,FAnimNextTraitSharedData & OutSharedData) const
```

AST · строки 86–133

```
88 Объявляет — const UScriptStruct* SharedDataStruct = GetTraitSharedDataStruct();
90 Объявляет — uint8* SharedData = reinterpret_cast<uint8*>(&OutSharedData);
93 Вызывает SharedDataStruct->InitializeDefaultValue(SharedData)
97 Цикл — for (const FProperty* Property = SharedDataStruct->PropertyLink; Property != nullptr; Property = Property->PropertyLinkNext)
101   Объявляет — const FString PropertyValue = GetTraitProperty(Property->GetFName());
102   Если (PropertyValue.Len() != 0)
104     Объявляет — const TCHAR* PropertyValuePtr = *PropertyValue;
107     Объявляет — const bool bIsCArray = Property->ArrayDim > 1;
108     Если (bIsCArray)
110       Вызывает ensure(PropertyValuePtr[0] == TEXT('('))
111       Операция — PropertyValuePtr++
114     Цикл — for (int32 Index = 0; Index < Property->ArrayDim; ++Index)
116       Объявляет — void* DataPtr = Property->ContainerPtrToValuePtr<void>(SharedData, Index);
117       Записывает в PropertyValuePtr значение Property->ImportText_Direct(PropertyValuePtr, DataPtr, nullptr, PPF_SerializedAsImportText)
119       Если (Index + 1 < Property->ArrayDim)
121         Вызывает ensure(PropertyValuePtr[0] == TEXT(','))
122         Операция — PropertyValuePtr++
126     Если (bIsCArray)
128       Вызывает ensure(PropertyValuePtr[0] == TEXT(')'))
129       Операция — PropertyValuePtr++
```

<a id="sym-343793"></a>

## UE::UAF::FTrait::GetLatentPropertyHandles

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/Trait.cpp, строка 135 · function

```
uint32 UE::UAF::FTrait::GetLatentPropertyHandles(const FAnimNextTraitSharedData * InSharedData,TArray<FLatentPropertyMetadata> & OutLatentPropertyHandles,bool bFilterEditorOnly,const TFunction<uint16 (FName PropertyName)> & GetTraitLatentPropertyIndex) const
```

AST · строки 135–207

```
141 Объявляет — uint32 NumHandlesAdded = 0;
143 Объявляет — const UStruct* BaseStruct = GetTraitSharedDataStruct();
148 Объявляет — TArray<const UStruct*> StructHierarchy;
150 Тело цикла — do
152   Вызывает StructHierarchy.Add(BaseStruct)
153   Записывает в BaseStruct значение BaseStruct->GetSuperStruct()
150 Условие продолжения — (BaseStruct != nullptr)
158 Цикл — for (auto It = StructHierarchy.rbegin(); It != StructHierarchy.rend(); ++It)
160   Объявляет — const UStruct* SharedDataStruct = *It;
161   Цикл — for (const FField* Field = SharedDataStruct->ChildProperties; Field != nullptr; Field = Field->Next)
163     Объявляет — const FProperty* Property = CastField<FProperty>(Field);
165     Если (bFilterEditorOnly && Property->IsEditorOnlyProperty())
167       Переходит к следующей итерации — continue;
175     Объявляет — const bool bIsPotentiallyLatent = !Property->HasMetaData(TEXT("Hidden")) && !Property->HasMetaData(TEXT("Inline")) && Property->GetCPPType() != TEXT("FAnimNextTraitHandle");
180     Если (!bIsPotentiallyLatent)
182       Переходит к следующей итерации — continue;
185     Если (!IsPropertyLatent(*InSharedData, Property->GetFName()))
190       Переходит к следующей итерации — continue;
193     Объявляет — FLatentPropertyMetadata Metadata;
194     Записывает в Metadata.Name значение Property->GetFName()
195     Записывает в Metadata.RigVMIndex значение GetTraitLatentPropertyIndex(Property->GetFName())
198     Записывает в Metadata.bCanFreeze значение false
199     Записывает в Metadata.bOnBecomeRelevant значение Property->HasMetaData("OnBecomeRelevant")
201     Вызывает OutLatentPropertyHandles.Add(Metadata)
202     Операция — NumHandlesAdded++
206 Возвращает NumHandlesAdded
```

<a id="sym-343794"></a>

## UE::UAF::FTrait::GetVariableMappedLatentPropertyHandles

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/Trait.cpp, строка 210 · function

```
uint32 UE::UAF::FTrait::GetVariableMappedLatentPropertyHandles(const FAnimNextTraitSharedData * InSharedData,TArray<FLatentPropertyMetadata> & OutLatentPropertyHandles,bool bFilterEditorOnly,const TFunction<uint16 (FName PropertyName)> & GetTraitVariableMappingIndex) const
```

AST · строки 210–285

```
216 Объявляет — uint32 NumHandlesAdded = 0;
218 Объявляет — const UStruct* BaseStruct = GetTraitSharedDataStruct();
223 Объявляет — TArray<const UStruct*> StructHierarchy;
225 Тело цикла — do
227   Вызывает StructHierarchy.Add(BaseStruct)
228   Записывает в BaseStruct значение BaseStruct->GetSuperStruct()
225 Условие продолжения — (BaseStruct != nullptr)
233 Цикл — for (auto It = StructHierarchy.rbegin(); It != StructHierarchy.rend(); ++It)
235   Объявляет — const UStruct* SharedDataStruct = *It;
236   Цикл — for (const FField* Field = SharedDataStruct->ChildProperties; Field != nullptr; Field = Field->Next)
238     Объявляет — const FProperty* Property = CastField<FProperty>(Field);
240     Если (bFilterEditorOnly && Property->IsEditorOnlyProperty())
242       Переходит к следующей итерации — continue;
249     Объявляет — bool bIsPotentiallyLatent = true;
250     Объявляет — const FStructProperty* StructProperty = CastField<FStructProperty>(Property);
251     Если (StructProperty != nullptr && StructProperty->Struct == FAnimNextTraitHandle::StaticStruct())
253       Записывает в bIsPotentiallyLatent значение false
256     Если (!bIsPotentiallyLatent)
258       Переходит к следующей итерации — continue;
261     Если (!IsPropertyLatent(*InSharedData, Property->GetFName()))
266       Переходит к следующей итерации — continue;
269     Объявляет — FLatentPropertyMetadata Metadata;
270     Записывает в Metadata.Name значение Property->GetFName()
271     Записывает в Metadata.RigVMIndex значение GetTraitVariableMappingIndex(Property->GetFName())
274     Записывает в Metadata.bCanFreeze значение false
277     Записывает в Metadata.bUsesVariableCopy значение true
279     Вызывает OutLatentPropertyHandles.Add(Metadata)
280     Операция — NumHandlesAdded++
284 Возвращает NumHandlesAdded
```

<a id="sym-343795"></a>

## UE::UAF::FTrait::GetUpgradeInfo

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/Trait.cpp, строка 287 · function

```
FRigVMStructUpgradeInfo UE::UAF::FTrait::GetUpgradeInfo() const
```

Возвращает результат FRigVMStructUpgradeInfo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 287–290

```
289 Возвращает FRigVMStructUpgradeInfo()
```

<a id="sym-343796"></a>

## UE::UAF::FTraitStaticInitHook::FTraitStaticInitHook

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/Trait.cpp, строка 292 · function

```
UE::UAF::FTraitStaticInitHook::FTraitStaticInitHook(TraitConstructorFunc InTraitConstructor)
```

AST · строки 292–296

```
293 Инициализирует — : TraitConstructor(InTraitConstructor)
295 Вызывает FTraitRegistry::StaticRegister(InTraitConstructor)
```

<a id="sym-343797"></a>

## UE::UAF::FTraitStaticInitHook::~FTraitStaticInitHook

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/Trait.cpp, строка 298 · function

```
UE::UAF::FTraitStaticInitHook::~FTraitStaticInitHook()
```

Передаёт управление FTraitRegistry::StaticUnregister с аргументами TraitConstructor. Сам вызов записан как отдельная инструкция.

AST · строки 298–301

```
300 Вызывает FTraitRegistry::StaticUnregister(TraitConstructor)
```

<a id="sym-343798"></a>

## UE::UAF::FTraitBinding::GetInterfaceUID

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitBinding.cpp, строка 9 · function

```
FTraitInterfaceUID UE::UAF::FTraitBinding::GetInterfaceUID() const
```

AST · строки 9–12

```
11 Возвращает InterfaceThisOffset != -1 ? GetInterfaceTyped<ITraitInterface>()->GetInterfaceUID() : FTraitInterfaceUID()
```

<a id="sym-343799"></a>

## UE::UAF::RaiseTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitEventRaising.cpp, строка 13 · function

```
void UE::UAF::RaiseTraitEvent(FExecutionContext & Context,const FTraitStackBinding & StackBinding,FAnimNextTraitEvent & Event)
```

AST · строки 13–37

```
15 Если (!Event.IsValid())
17   Завершает вызов без значения
20 Если (!StackBinding.IsValid())
22   Вызывает UE_LOGF(LogAnimation, Warning, "RaiseTraitEvent: Could not raise trait event - The stack binding is invalid.")
23   Завершает вызов без значения
26 Объявляет — FTraitBinding Binding;
27 Вызывает ensure(StackBinding.GetTopTrait(Binding))
28 Тело цикла — do
30   Объявляет — const ETraitStackPropagation Propagation = Binding.GetTrait()->OnTraitEvent(Context, Binding, Event);
31   Если (Propagation == ETraitStackPropagation::Stop || Event.IsConsumed())
34     Выходит из ближайшего цикла или switch — break;
28 Условие продолжения — (StackBinding.GetParentTrait(Binding, Binding))
```

<a id="sym-343800"></a>

## UE::UAF::RaiseTraitEvents

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitEventRaising.cpp, строка 39 · function

```
void UE::UAF::RaiseTraitEvents(FExecutionContext & Context,const FTraitStackBinding & StackBinding,const FTraitEventList & EventList)
```

AST · строки 39–55

```
41 Если (!StackBinding.IsValid())
43   Вызывает UE_LOGF(LogAnimation, Warning, "RaiseTraitEvents: Could not raise trait events - The stack binding is invalid.")
44   Завершает вызов без значения
49 Объявляет — const int32 NumEvents = EventList.Num();
50 Цикл — for (int32 EventIndex = 0; EventIndex < NumEvents; ++EventIndex)
52   Объявляет — const FAnimNextTraitEventPtr Event = EventList[EventIndex];
53   Вызывает RaiseTraitEvent(Context, StackBinding, *Event)
```

<a id="sym-343801"></a>

## UE::UAF::RaiseTraitEvents

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitEventRaising.cpp, строка 57 · function

```
void UE::UAF::RaiseTraitEvents(FExecutionContext & Context,FUAFGraphInstanceComponent & Component,const FTraitEventList & EventList)
```

AST · строки 57–70

```
61 Объявляет — const int32 NumEvents = EventList.Num();
62 Цикл — for (int32 EventIndex = 0; EventIndex < NumEvents; ++EventIndex)
64   Объявляет — const FAnimNextTraitEventPtr Event = EventList[EventIndex];
65   Если (Event->IsValid())
67     Вызывает Component.OnTraitEvent(Context, *Event)
```

<a id="sym-343802"></a>

## FAnimNextTraitHandle::Serialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitHandle.cpp, строка 9 · function

```
bool FAnimNextTraitHandle::Serialize(FArchive & Ar)
```

AST · строки 9–24

```
11 Операция — Ar << PackedTraitIndexAndNodeHandle
13 Если (Ar.IsLoading() && IsValid())
16   Вызывает check(GetNodeHandle().IsNodeID())
18   Объявляет — UE::UAF::FTraitReader& TraitReader = static_cast<UE::UAF::FTraitReader&>(Ar);
19   Записывает в *this значение TraitReader.ResolveTraitHandle(*this)
20   Вызывает check(GetNodeHandle().IsSharedOffset())
23 Возвращает true
```

<a id="sym-343803"></a>

## UE::UAF::FTraitInterfaceRegistry::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitInterfaceRegistry.cpp, строка 18 · function

```
FTraitInterfaceRegistry & UE::UAF::FTraitInterfaceRegistry::Get()
```

Границы Ctags · строки 18–22

```
20 Вызывает checkf(Private::GTraitInterfaceRegistry, TEXT("Trait Registry is not instanced. It is only valid to access this while the engine module is loaded."))
21 Возвращает *Private::GTraitInterfaceRegistry
```

<a id="sym-343804"></a>

## UE::UAF::FTraitInterfaceRegistry::Init

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitInterfaceRegistry.cpp, строка 24 · function

```
void UE::UAF::FTraitInterfaceRegistry::Init()
```

AST · строки 24–39

```
26 Если (ensure(Private::GTraitInterfaceRegistry == nullptr))
28   Записывает в Private::GTraitInterfaceRegistry значение new FTraitInterfaceRegistry()
31   Перебор — for (TSharedPtr<ITraitInterface>& TraitInterface : Private::GPendingInterfaceRegistrationQueue)
33     Вызывает Private::GTraitInterfaceRegistry->Register(TraitInterface)
37   Вызывает Private::GPendingInterfaceRegistrationQueue.Empty(0)
```

<a id="sym-343805"></a>

## UE::UAF::FTraitInterfaceRegistry::Destroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitInterfaceRegistry.cpp, строка 41 · function

```
void UE::UAF::FTraitInterfaceRegistry::Destroy()
```

AST · строки 41–56

```
43 Если (ensure(Private::GTraitInterfaceRegistry != nullptr))
45   Объявляет — TArray<FRegistryEntry> Entries;
46   Вызывает Private::GTraitInterfaceRegistry->TraitInterfaceUIDToEntryMap.GenerateValueArray(Entries)
48   Перебор — for (const FRegistryEntry& Entry : Entries)
50     Вызывает Private::GTraitInterfaceRegistry->Unregister(Entry.TraitInterface)
53   Операция — delete Private::GTraitInterfaceRegistry
54   Записывает в Private::GTraitInterfaceRegistry значение nullptr
```

<a id="sym-343806"></a>

## UE::UAF::FTraitInterfaceRegistry::StaticRegister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitInterfaceRegistry.cpp, строка 58 · function

```
void UE::UAF::FTraitInterfaceRegistry::StaticRegister(const TSharedPtr<ITraitInterface> & TraitInterface)
```

AST · строки 58–71

```
60 Если (Private::GTraitInterfaceRegistry != nullptr)
63   Вызывает Private::GTraitInterfaceRegistry->Register(TraitInterface)
65 Иначе
69   Вызывает Private::GPendingInterfaceRegistrationQueue.Add(TraitInterface)
```

<a id="sym-343807"></a>

## UE::UAF::FTraitInterfaceRegistry::StaticUnregister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitInterfaceRegistry.cpp, строка 73 · function

```
void UE::UAF::FTraitInterfaceRegistry::StaticUnregister(const TSharedPtr<ITraitInterface> & TraitInterface)
```

AST · строки 73–89

```
75 Если (Private::GTraitInterfaceRegistry != nullptr)
78   Вызывает Private::GTraitInterfaceRegistry->Unregister(TraitInterface)
80 Иначе
83   Объявляет — const int32 TraitInterfaceIndex = Private::GPendingInterfaceRegistrationQueue.IndexOfByKey(TraitInterface);
84   Если (TraitInterfaceIndex != INDEX_NONE)
86     Вызывает Private::GPendingInterfaceRegistrationQueue.RemoveAtSwap(TraitInterfaceIndex)
```

<a id="sym-343808"></a>

## UE::UAF::FTraitInterfaceRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitInterfaceRegistry.cpp, строка 91 · function

```
const ITraitInterface * UE::UAF::FTraitInterfaceRegistry::Find(FTraitInterfaceUID TraitInterfaceUID) const
```

AST · строки 91–106

```
93 Если (!TraitInterfaceUID.IsValid())
95   Вызывает UE_LOGF(LogAnimation, Warning, "FTraitInterfaceRegistry::Find: Provided trait interface UID is invalid.")
96   Возвращает nullptr
99 Если (const FRegistryEntry* Entry = TraitInterfaceUIDToEntryMap.Find(TraitInterfaceUID.GetUID()))
101   Возвращает Entry->TraitInterface.Get()
105 Возвращает nullptr
```

<a id="sym-343809"></a>

## UE::UAF::FTraitInterfaceRegistry::Register

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitInterfaceRegistry.cpp, строка 108 · function

```
void UE::UAF::FTraitInterfaceRegistry::Register(const TSharedPtr<ITraitInterface> & TraitInterface)
```

AST · строки 108–122

```
110 Если (TraitInterface == nullptr)
112   Вызывает UE_LOGF(LogAnimation, Warning, "FTraitInterfaceRegistry::Register: Could not register trait interface - Provided trait interface is invalid.")
113   Завершает вызов без значения
116 Объявляет — const FTraitInterfaceUID TraitInterfaceUID = TraitInterface->GetInterfaceUID();
118 Если (ensure(!TraitInterfaceUIDToEntryMap.Contains(TraitInterfaceUID.GetUID())))
120   Вызывает TraitInterfaceUIDToEntryMap.Add(TraitInterfaceUID.GetUID(), FRegistryEntry{ TraitInterface })
```

<a id="sym-343810"></a>

## UE::UAF::FTraitInterfaceRegistry::Unregister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitInterfaceRegistry.cpp, строка 124 · function

```
void UE::UAF::FTraitInterfaceRegistry::Unregister(const TSharedPtr<ITraitInterface> & TraitInterface)
```

AST · строки 124–139

```
126 Если (TraitInterface == nullptr)
128   Вызывает UE_LOGF(LogAnimation, Warning, "FTraitInterfaceRegistry::Unregister: Could not unregister trait interface - Provided trait interface is invalid.")
129   Завершает вызов без значения
132 Объявляет — const FTraitInterfaceUID TraitInterfaceUID = TraitInterface->GetInterfaceUID();
134 Если (FRegistryEntry* Entry = TraitInterfaceUIDToEntryMap.Find(TraitInterfaceUID.GetUID()))
136   Вызывает check(Entry->TraitInterface != nullptr)
137   Вызывает TraitInterfaceUIDToEntryMap.Remove(TraitInterfaceUID.GetUID())
```

<a id="sym-343811"></a>

## UE::UAF::FTraitInterfaceRegistry::GetTraitInterfaces

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitInterfaceRegistry.cpp, строка 141 · function

```
TArray<const ITraitInterface * > UE::UAF::FTraitInterfaceRegistry::GetTraitInterfaces() const
```

AST · строки 141–152

```
143 Объявляет — TArray<const ITraitInterface*> TraitInterfaces;
144 Вызывает TraitInterfaces.Reserve(TraitInterfaceUIDToEntryMap.Num())
146 Перебор — for (const auto& It : TraitInterfaceUIDToEntryMap)
148   Вызывает TraitInterfaces.Add(It.Value.TraitInterface.Get())
151 Возвращает TraitInterfaces
```

<a id="sym-343812"></a>

## UE::UAF::FTraitInterfaceRegistry::GetNum

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitInterfaceRegistry.cpp, строка 154 · function

```
uint32 UE::UAF::FTraitInterfaceRegistry::GetNum() const
```

Возвращает результат TraitInterfaceUIDToEntryMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–157

```
156 Возвращает TraitInterfaceUIDToEntryMap.Num()
```

<a id="sym-343813"></a>

## UE::UAF::FTraitInterfaceStaticInitHook::FTraitInterfaceStaticInitHook

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitInterfaceRegistry.cpp, строка 161 · function

```
UE::UAF::FTraitInterfaceStaticInitHook::FTraitInterfaceStaticInitHook(const TSharedPtr<ITraitInterface> & InTraitInterface)
```

AST · строки 161–165

```
162 Инициализирует — : TraitInterface(InTraitInterface)
164 Вызывает FTraitInterfaceRegistry::StaticRegister(TraitInterface)
```

<a id="sym-343814"></a>

## UE::UAF::FTraitInterfaceStaticInitHook::~FTraitInterfaceStaticInitHook

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitInterfaceRegistry.cpp, строка 167 · function

```
UE::UAF::FTraitInterfaceStaticInitHook::~FTraitInterfaceStaticInitHook()
```

Передаёт управление FTraitInterfaceRegistry::StaticUnregister с аргументами TraitInterface. Сам вызов записан как отдельная инструкция.

AST · строки 167–170

```
169 Вызывает FTraitInterfaceRegistry::StaticUnregister(TraitInterface)
```

<a id="sym-343815"></a>

## UE::UAF::FTraitPtr::FTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitPtr.cpp, строка 10 · function

```
UE::UAF::FTraitPtr::FTraitPtr(FNodeInstance * InNodeInstance,uint32 InTraitIndex)
```

AST · строки 10–21

```
11 Инициализирует — : PackedPointerAndFlags(InNodeInstance != nullptr ? reinterpret_cast<uintptr_t>(InNodeInstance) : 0) , TraitIndex(InTraitIndex)
14 Вызывает check((reinterpret_cast<uintptr_t>(InNodeInstance) & FLAGS_MASK) == 0)
15 Вызывает check(TraitIndex <= MAX_uint8)
17 Если (InNodeInstance != nullptr)
19   Вызывает InNodeInstance->AddReference()
```

<a id="sym-343816"></a>

## UE::UAF::FTraitPtr::FTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitPtr.cpp, строка 23 · function

```
UE::UAF::FTraitPtr::FTraitPtr(const FTraitPtr & TraitPtr)
```

AST · строки 23–36

```
24 Инициализирует — : PackedPointerAndFlags(TraitPtr.PackedPointerAndFlags) , TraitIndex(TraitPtr.TraitIndex)
29 Если (!TraitPtr.IsWeak())
31   Если (FNodeInstance* Node = TraitPtr.GetNodeInstance())
33     Вызывает Node->AddReference()
```

<a id="sym-343817"></a>

## UE::UAF::FTraitPtr::FTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitPtr.cpp, строка 38 · function

```
UE::UAF::FTraitPtr::FTraitPtr(const FWeakTraitPtr & TraitPtr)
```

AST · строки 38–49

```
39 Инициализирует — : PackedPointerAndFlags(reinterpret_cast<uintptr_t>(TraitPtr.GetNodeInstance())) , TraitIndex(TraitPtr.GetTraitIndex())
42 Вызывает check((reinterpret_cast<uintptr_t>(TraitPtr.GetNodeInstance()) & FLAGS_MASK) == 0)
43 Вызывает check(TraitPtr.GetTraitIndex() <= MAX_uint8)
45 Если (TraitPtr.IsValid())
47   Обновляет PackedPointerAndFlags операцией |= с IS_WEAK_BIT
```

<a id="sym-343818"></a>

## UE::UAF::FTraitPtr::FTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitPtr.cpp, строка 51 · function

```
UE::UAF::FTraitPtr::FTraitPtr(FTraitPtr && TraitPtr)
```

AST · строки 51–57

```
52 Инициализирует — : PackedPointerAndFlags(TraitPtr.PackedPointerAndFlags) , TraitIndex(TraitPtr.TraitIndex)
55 Записывает в TraitPtr.PackedPointerAndFlags значение 0
56 Записывает в TraitPtr.TraitIndex значение 0
```

<a id="sym-343819"></a>

## UE::UAF::FTraitPtr::FTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitPtr.cpp, строка 59 · function

```
UE::UAF::FTraitPtr::FTraitPtr(FNodeInstance * InNodeInstance,EFlags InFlags,uint32 InTraitIndex)
```

AST · строки 59–71

```
60 Инициализирует — : PackedPointerAndFlags(InNodeInstance != nullptr ? (reinterpret_cast<uintptr_t>(InNodeInstance) | InFlags) : 0) , TraitIndex(InTraitIndex)
63 Вызывает check((reinterpret_cast<uintptr_t>(InNodeInstance) & FLAGS_MASK) == 0)
64 Вызывает check(TraitIndex <= MAX_uint8)
67 Если (InNodeInstance != nullptr && (InFlags & IS_WEAK_BIT) == 0)
69   Вызывает InNodeInstance->AddReference()
```

<a id="sym-343820"></a>

## UE::UAF::FTraitPtr::~FTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitPtr.cpp, строка 73 · function

```
UE::UAF::FTraitPtr::~FTraitPtr()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает Reset()
```

<a id="sym-343821"></a>

## UE::UAF::FTraitPtr::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitPtr.cpp, строка 78 · function

```
FTraitPtr & UE::UAF::FTraitPtr::operator =(const FTraitPtr & TraitPtr)
```

Границы Ctags · строки 78–98

```
84 Если (!TraitPtr.IsWeak())
86   Если (FNodeInstance* NewNode = TraitPtr.GetNodeInstance())
88     Вызывает NewNode->AddReference()
92 Вызывает Reset()
94 Записывает в PackedPointerAndFlags значение TraitPtr.PackedPointerAndFlags
95 Записывает в TraitIndex значение TraitPtr.TraitIndex
97 Возвращает *this
```

<a id="sym-343822"></a>

## UE::UAF::FTraitPtr::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitPtr.cpp, строка 100 · function

```
FTraitPtr & UE::UAF::FTraitPtr::operator =(const FWeakTraitPtr & TraitPtr)
```

Границы Ctags · строки 100–113

```
102 Вызывает Reset()
104 Записывает в PackedPointerAndFlags значение reinterpret_cast<uintptr_t>(TraitPtr.GetNodeInstance())
105 Записывает в TraitIndex значение TraitPtr.GetTraitIndex()
107 Если (TraitPtr.IsValid())
109   Обновляет PackedPointerAndFlags операцией |= с IS_WEAK_BIT
112 Возвращает *this
```

<a id="sym-343823"></a>

## UE::UAF::FTraitPtr::operator =

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitPtr.cpp, строка 115 · function

```
FTraitPtr & UE::UAF::FTraitPtr::operator =(FTraitPtr && TraitPtr)
```

Границы Ctags · строки 115–121

```
117 Вызывает Swap(PackedPointerAndFlags, TraitPtr.PackedPointerAndFlags)
118 Вызывает Swap(TraitIndex, TraitPtr.TraitIndex)
120 Возвращает *this
```

<a id="sym-343824"></a>

## UE::UAF::FTraitPtr::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitPtr.cpp, строка 123 · function

```
void UE::UAF::FTraitPtr::Reset()
```

AST · строки 123–137

```
126 Если (!IsWeak())
128   Если (FNodeInstance* Node = GetNodeInstance())
130     Объявляет — FExecutionContext Context(Node->GetOwner());
131     Вызывает Context.ReleaseNodeInstance(*this)
135 Записывает в PackedPointerAndFlags значение 0
136 Записывает в TraitIndex значение 0
```

<a id="sym-343825"></a>

## UE::UAF::FWeakTraitPtr::FWeakTraitPtr

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitPtr.cpp, строка 139 · function

```
UE::UAF::FWeakTraitPtr::FWeakTraitPtr(FNodeInstance * InNodeInstance,uint32 InTraitIndex)
```

AST · строки 139–144

```
140 Инициализирует — : NodeInstance(InNodeInstance) , TraitIndex(InTraitIndex)
143 Вызывает check(TraitIndex <= MAX_uint8)
```

<a id="sym-343826"></a>

## UE::UAF::FWeakTraitPtr::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitPtr.cpp, строка 146 · function

```
void UE::UAF::FWeakTraitPtr::Reset()
```

AST · строки 146–150

```
148 Записывает в NodeInstance значение nullptr
149 Записывает в TraitIndex значение 0
```

<a id="sym-343827"></a>

## UE::UAF::FTraitReader::FTraitReader

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitReader.cpp, строка 15 · function

```
UE::UAF::FTraitReader::FTraitReader(const TArray<TObjectPtr<UObject>> & InGraphReferencedObjects,const TArray<FSoftObjectPath> & InGraphReferencedSoftObjects,FArchive & Ar)
```

AST · строки 15–20

```
16 Инициализирует — : FArchiveProxy(Ar) , GraphReferencedObjects(InGraphReferencedObjects) , GraphReferencedSoftObjects(InGraphReferencedSoftObjects)
19 Пустое тело функции.
```

<a id="sym-343828"></a>

## UE::UAF::FTraitReader::ReadGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitReader.cpp, строка 22 · function

```
FTraitReader::EErrorState UE::UAF::FTraitReader::ReadGraph(TArray<uint8> & GraphSharedData)
```

AST · строки 22–33

```
24 Вызывает GraphSharedData.Empty(0)
26 Объявляет — EErrorState ErrorState = ReadGraphSharedData(GraphSharedData);
27 Если (ErrorState != EErrorState::None)
29   Возвращает ErrorState
32 Возвращает ErrorState
```

<a id="sym-343829"></a>

## UE::UAF::FTraitReader::ReadGraphSharedData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitReader.cpp, строка 35 · function

```
FTraitReader::EErrorState UE::UAF::FTraitReader::ReadGraphSharedData(TArray<uint8> & GraphSharedData)
```

AST · строки 35–258

```
38 Объявляет — uint32 NumNodeTemplates = 0;
39 Операция — *this << NumNodeTemplates
41 Объявляет — TArray<FNodeTemplateRegistryHandle> NodeTemplateHandles;
42 Вызывает NodeTemplateHandles.Reserve(NumNodeTemplates)
44 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
45 Объявляет — FNodeTemplateRegistry& NodeTemplateRegistry = FNodeTemplateRegistry::Get();
49 Объявляет — alignas(16) uint8 NodeTemplateBuffer[64 * 1024];
50 Объявляет — FNodeTemplate* NodeTemplate = reinterpret_cast<FNodeTemplate*>(&NodeTemplateBuffer[0]);
52 Цикл — for (uint32 NodeTemplateIndex = 0; NodeTemplateIndex < NumNodeTemplates; ++NodeTemplateIndex)
54   Вызывает NodeTemplate->Serialize(*this)
56   Если (!NodeTemplate->IsValid())
58     Если (NodeTemplate->GetNodeSharedDataSize() == 0)
61       Возвращает EErrorState::NodeSharedDataTooLarge
64     Если (NodeTemplate->GetNodeInstanceDataSize() == 0)
67       Возвращает EErrorState::NodeInstanceDataTooLarge
72   Вызывает NodeTemplateHandles.Add(NodeTemplateRegistry.FindOrAdd(NodeTemplate))
77 Объявляет — uint32 NumNodes = 0;
78 Операция — *this << NumNodes
80 Вызывает NodeHandles.Empty(0)
81 Вызывает NodeHandles.Reserve(NumNodes)
84 Объявляет — uint32 SharedDataSize = 0;
85 Цикл — for (uint32 NodeIndex = 0; NodeIndex < NumNodes; ++NodeIndex)
87   Объявляет — uint32 NodeTemplateIndex = 0;
88   Операция — *this << NodeTemplateIndex
90   Если (NodeTemplateIndex >= NumNodeTemplates)
93     Возвращает EErrorState::InvalidData
96   Объявляет — const FNodeTemplate* NodeTemplate = NodeTemplateRegistry.Find(NodeTemplateHandles[NodeTemplateIndex]);
97   Вызывает check(NodeTemplate != nullptr)
100   Вызывает check(NodeTemplate->GetMinAlignment() > 0)
101   Записывает в SharedDataSize значение Align(SharedDataSize, NodeTemplate->GetMinAlignment())
103   Если ((size_t)SharedDataSize > MAXIMUM_GRAPH_SHARED_DATA_SIZE)
106     Возвращает EErrorState::GraphTooLarge
109   Вызывает NodeHandles.Add(FNodeHandle::FromSharedOffset(SharedDataSize))
110   Вызывает check(NodeHandles.Last().IsSharedOffset())
112   Объявляет — uint32 NodeSharedDataSize = NodeTemplate->GetNodeSharedDataSize();
114   Если ((size_t)SharedDataSize + (size_t)NodeSharedDataSize > MAX_uint32)
117     Возвращает EErrorState::GraphTooLarge
120   Обновляет SharedDataSize операцией += с NodeSharedDataSize
127 Вызывает GraphSharedData.Empty(0)
128 Вызывает GraphSharedData.AddZeroed(SharedDataSize)
131 Цикл — for (uint32 NodeIndex = 0; NodeIndex < NumNodes; ++NodeIndex)
134   Объявляет — const uint32 SharedDataOffset = NodeHandles[NodeIndex].GetSharedOffset();
135   Если (SharedDataOffset >= SharedDataSize)
138     Возвращает EErrorState::InvalidData
141   Объявляет — FNodeDescription* NodeDesc = reinterpret_cast<FNodeDescription*>(&GraphSharedData[SharedDataOffset]);
142   Вызывает NodeDesc->Serialize(*this)
144   Объявляет — const FNodeTemplate* NodeTemplate = NodeTemplateRegistry.Find(NodeDesc->GetTemplateHandle());
145   Вызывает check(NodeTemplate != nullptr)
147   Объявляет — uint32 NodeInstanceDataSize = NodeTemplate->GetNodeInstanceDataSize();
148   Объявляет — uint32 LatentPropertyOffset = NodeInstanceDataSize;
151   Объявляет — const uint32 NumTraits = NodeTemplate->GetNumTraits();
152   Объявляет — const FTraitTemplate* TraitTemplates = NodeTemplate->GetTraits();
153   Цикл — for (uint32 TraitIndex = 0; TraitIndex < NumTraits; ++TraitIndex)
155     Объявляет — const FTraitTemplate& TraitTemplate = TraitTemplates[TraitIndex];
158     Объявляет — const uint32 NumTraitLatentProperties = TraitTemplate.GetNumLatentPropreties();
161     Объявляет — uint32 NumSerializedLatentProperties = 0;
162     Операция — *this << NumSerializedLatentProperties
165     Вызывает check(NumSerializedLatentProperties <= NumTraitLatentProperties)
167     Объявляет — const uint32 BaseTraitIndex = TraitIndex - TraitTemplate.GetTraitIndex();
168     Объявляет — const FTraitTemplate& BaseTraitTemplate = TraitTemplates[BaseTraitIndex];
171     Объявляет — FLatentPropertiesHeader& LatentHeader = BaseTraitTemplate.GetTraitLatentPropertiesHeader(*NodeDesc);
172     Объявляет — FLatentPropertyHandle* LatentHandles = TraitTemplate.GetTraitLatentPropertyHandles(*NodeDesc);
173     Объявляет — const FAnimNextTraitSharedData* SharedData = TraitTemplate.GetTraitDescription(*NodeDesc);
176     Если (TraitTemplate.GetMode() == ETraitMode::Base)
178       Записывает в LatentHeader.bHasValidLatentProperties значение false
179       Записывает в LatentHeader.bCanAllPropertiesFreeze значение true
180       Записывает в LatentHeader.bAreAllPropertiesVariableAccesses значение true
181       Записывает в LatentHeader.bAllLatentPropertiesOnBecomeRelevant значение true
185     Цикл — for (uint32 LatentPropertyIndex = 0; LatentPropertyIndex < NumTraitLatentProperties; ++LatentPropertyIndex)
187       Записывает в LatentHandles[LatentPropertyIndex] значение FLatentPropertyHandle()
190     Если (NumSerializedLatentProperties == 0)
192       Переходит к следующей итерации — continue;
195     Объявляет — bool bHasValidLatentProperties = !!LatentHeader.bHasValidLatentProperties;
196     Объявляет — bool bCanAllPropertiesFreeze = !!LatentHeader.bCanAllPropertiesFreeze;
197     Объявляет — bool bAreAllPropertiesVariableAccesses = !!LatentHeader.bAreAllPropertiesVariableAccesses;
198     Объявляет — bool bAllLatentPropertiesOnBecomeRelevant = !!LatentHeader.bAllLatentPropertiesOnBecomeRelevant;
200     Объявляет — const FTraitRegistryHandle TraitHandle = TraitTemplate.GetRegistryHandle();
201     Объявляет — const FTrait* Trait = TraitRegistry.Find(TraitHandle);
204     Цикл — for (uint32 SerializedLatentPropertyIndex = 0; SerializedLatentPropertyIndex < NumSerializedLatentProperties; ++SerializedLatentPropertyIndex)
206       Объявляет — FLatentPropertyMetadata Metadata;
207       Операция — *this << Metadata
209       Если (Trait != nullptr)
211         Объявляет — const FTraitLatentPropertyMemoryLayout PropertyMemoryLayout = Trait->GetLatentPropertyMemoryLayout(*SharedData, Metadata.Name, SerializedLatentPropertyIndex);
212         Вызывает check(PropertyMemoryLayout.Size != 0)
213         Вызывает check(PropertyMemoryLayout.Alignment != 0 && FMath::IsPowerOfTwo(PropertyMemoryLayout.Alignment))
214         Вызывает check(PropertyMemoryLayout.LatentPropertyIndex != INDEX_NONE && (uint32)PropertyMemoryLayout.LatentPropertyIndex < NumTraitLatentProperties)
216         Объявляет — uint16 RigVMIndex = MAX_uint16;
217         Объявляет — uint32 CurrentLatentPropertyOffset = 0;
218         Объявляет — bool bCanFreeze = true;
219         Объявляет — bool bOnBecomeRelevant = true;
222         Если (Metadata.RigVMIndex != MAX_uint16)
225           Записывает в LatentPropertyOffset значение Align(LatentPropertyOffset, PropertyMemoryLayout.Alignment)
227           Записывает в RigVMIndex значение Metadata.RigVMIndex
228           Записывает в CurrentLatentPropertyOffset значение LatentPropertyOffset
229           Записывает в bCanFreeze значение Metadata.bCanFreeze
230           Записывает в bOnBecomeRelevant значение Metadata.bOnBecomeRelevant
231           Обновляет bAllLatentPropertiesOnBecomeRelevant операцией &= с Metadata.bOnBecomeRelevant
233           Записывает в bHasValidLatentProperties значение true
234           Обновляет bCanAllPropertiesFreeze операцией &= с bCanFreeze
235           Обновляет bAreAllPropertiesVariableAccesses операцией &= с Metadata.bUsesVariableCopy
238           Обновляет LatentPropertyOffset операцией += с PropertyMemoryLayout.Size
243         Записывает в LatentHandles[PropertyMemoryLayout.LatentPropertyIndex] значение FLatentPropertyHandle(RigVMIndex, CurrentLatentPropertyOffset, bCanFreeze, bOnBecomeRelevant)
247     Записывает в LatentHeader.bHasValidLatentProperties значение bHasValidLatentProperties
248     Записывает в LatentHeader.bCanAllPropertiesFreeze значение bCanAllPropertiesFreeze
249     Записывает в LatentHeader.bAreAllPropertiesVariableAccesses значение bAreAllPropertiesVariableAccesses
250     Записывает в LatentHeader.bAllLatentPropertiesOnBecomeRelevant значение bAllLatentPropertiesOnBecomeRelevant
254   Записывает в NodeDesc->NodeInstanceDataSize значение LatentPropertyOffset
257 Возвращает EErrorState::None
```

<a id="sym-343830"></a>

## UE::UAF::FTraitReader::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitReader.cpp, строка 260 · function

```
FArchive & UE::UAF::FTraitReader::operator <<(UObject * & Obj)
```

Границы Ctags · строки 260–277

```
263 Объявляет — int32 ObjectIndex = INDEX_NONE;
264 Операция — *this << ObjectIndex
266 Если (ensure(GraphReferencedObjects.IsValidIndex(ObjectIndex)))
268   Записывает в Obj значение GraphReferencedObjects[ObjectIndex]
270 Иначе
273   Записывает в Obj значение nullptr
276 Возвращает *this
```

<a id="sym-343831"></a>

## UE::UAF::FTraitReader::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitReader.cpp, строка 279 · function

```
FArchive & UE::UAF::FTraitReader::operator <<(FObjectPtr & Obj)
```

Возвращает результат FArchiveUObject::SerializeObjectPtr с аргументами *this, Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 279–282

```
281 Возвращает FArchiveUObject::SerializeObjectPtr(*this, Obj)
```

<a id="sym-343832"></a>

## UE::UAF::FTraitReader::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitReader.cpp, строка 284 · function

```
FArchive & UE::UAF::FTraitReader::operator <<(FWeakObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeWeakObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 284–287

```
286 Возвращает FArchiveUObject::SerializeWeakObjectPtr(*this, Value)
```

<a id="sym-343833"></a>

## UE::UAF::FTraitReader::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitReader.cpp, строка 289 · function

```
FArchive & UE::UAF::FTraitReader::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 289–306

```
292 Объявляет — int32 SoftObjectIndex = INDEX_NONE;
293 Операция — *this << SoftObjectIndex
295 Если (ensure(GraphReferencedSoftObjects.IsValidIndex(SoftObjectIndex)))
297   Записывает в Value значение GraphReferencedSoftObjects[SoftObjectIndex]
299 Иначе
302   Вызывает Value.Reset()
305 Возвращает *this
```

<a id="sym-343834"></a>

## UE::UAF::FTraitReader::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitReader.cpp, строка 308 · function

```
FArchive & UE::UAF::FTraitReader::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 308–325

```
311 Объявляет — int32 SoftObjectIndex = INDEX_NONE;
312 Операция — *this << SoftObjectIndex
314 Если (ensure(GraphReferencedSoftObjects.IsValidIndex(SoftObjectIndex)))
316   Записывает в Value значение FSoftObjectPtr(GraphReferencedSoftObjects[SoftObjectIndex])
318 Иначе
321   Вызывает Value.Reset()
324 Возвращает *this
```

<a id="sym-343835"></a>

## UE::UAF::FTraitReader::ResolveNodeHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitReader.cpp, строка 327 · function

```
FNodeHandle UE::UAF::FTraitReader::ResolveNodeHandle(FNodeHandle NodeHandle) const
```

AST · строки 327–340

```
329 Если (!NodeHandle.IsValid())
332   Возвращает NodeHandle
335 Вызывает check(NodeHandle.IsNodeID())
336 Объявляет — const FNodeID NodeID = NodeHandle.GetNodeID();
337 Вызывает check(NodeID.IsValid())
339 Возвращает NodeHandles[NodeID.GetNodeIndex()]
```

<a id="sym-343836"></a>

## UE::UAF::FTraitReader::ResolveTraitHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitReader.cpp, строка 342 · function

```
FAnimNextTraitHandle UE::UAF::FTraitReader::ResolveTraitHandle(FAnimNextTraitHandle TraitHandle) const
```

AST · строки 342–352

```
344 Если (!TraitHandle.IsValid())
347   Возвращает TraitHandle
350 Объявляет — const FNodeHandle NodeHandle = ResolveNodeHandle(TraitHandle.GetNodeHandle());
351 Возвращает FAnimNextTraitHandle(NodeHandle, TraitHandle.GetTraitIndex())
```

<a id="sym-343837"></a>

## UE::UAF::FTraitReader::ResolveEntryPointHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitReader.cpp, строка 354 · function

```
FAnimNextTraitHandle UE::UAF::FTraitReader::ResolveEntryPointHandle(FAnimNextEntryPointHandle EntryPointHandle) const
```

AST · строки 354–364

```
356 Если (!EntryPointHandle.IsValid())
359   Возвращает FAnimNextTraitHandle()
362 Объявляет — const FNodeHandle NodeHandle = ResolveNodeHandle(EntryPointHandle.GetNodeHandle());
363 Возвращает FAnimNextTraitHandle(NodeHandle, EntryPointHandle.GetTraitIndex())
```

<a id="sym-343838"></a>

## UE::UAF::Private::GetTraitRegistryStaticData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 20 · function

```
FTraitRegistryStaticData & UE::UAF::Private::GetTraitRegistryStaticData()
```

Границы Ctags · строки 20–24

```
22 Объявляет — static FTraitRegistryStaticData StaticData;
23 Возвращает StaticData
```

<a id="sym-343839"></a>

## UE::UAF::FTraitRegistry::Get

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 32 · function

```
FTraitRegistry & UE::UAF::FTraitRegistry::Get()
```

Границы Ctags · строки 32–36

```
34 Вызывает checkf(Private::GTraitRegistry, TEXT("Trait Registry is not instanced. It is only valid to access this while the engine module is loaded."))
35 Возвращает *Private::GTraitRegistry
```

<a id="sym-343840"></a>

## UE::UAF::FTraitRegistry::Init

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 38 · function

```
void UE::UAF::FTraitRegistry::Init()
```

AST · строки 38–54

```
40 Если (ensure(Private::GTraitRegistry == nullptr))
42   Записывает в Private::GTraitRegistry значение new FTraitRegistry()
45   Объявляет — Private::FTraitRegistryStaticData& StaticData = Private::GetTraitRegistryStaticData();
46   Перебор — for (TraitConstructorFunc TraitConstructor : StaticData.PendingRegistrationQueue)
48     Вызывает Private::GTraitRegistry->AutoRegisterImpl(TraitConstructor)
52   Вызывает StaticData.PendingRegistrationQueue.Empty(0)
```

<a id="sym-343841"></a>

## UE::UAF::FTraitRegistry::Destroy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 56 · function

```
void UE::UAF::FTraitRegistry::Destroy()
```

AST · строки 56–71

```
58 Если (ensure(Private::GTraitRegistry != nullptr))
60   Объявляет — TArray<FRegistryEntry> Entries;
61   Вызывает Private::GTraitRegistry->TraitUIDToEntryMap.GenerateValueArray(Entries)
63   Перебор — for (const FRegistryEntry& Entry : Entries)
65     Вызывает Private::GTraitRegistry->Unregister(Entry.Trait)
68   Операция — delete Private::GTraitRegistry
69   Записывает в Private::GTraitRegistry значение nullptr
```

<a id="sym-343842"></a>

## UE::UAF::FTraitRegistry::StaticRegister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 73 · function

```
void UE::UAF::FTraitRegistry::StaticRegister(TraitConstructorFunc TraitConstructor)
```

AST · строки 73–87

```
75 Если (Private::GTraitRegistry != nullptr)
78   Вызывает Private::GTraitRegistry->AutoRegisterImpl(TraitConstructor)
80 Иначе
84   Объявляет — Private::FTraitRegistryStaticData& StaticData = Private::GetTraitRegistryStaticData();
85   Вызывает StaticData.PendingRegistrationQueue.Add(TraitConstructor)
```

<a id="sym-343843"></a>

## UE::UAF::FTraitRegistry::StaticUnregister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 89 · function

```
void UE::UAF::FTraitRegistry::StaticUnregister(TraitConstructorFunc TraitConstructor)
```

AST · строки 89–106

```
91 Если (Private::GTraitRegistry != nullptr)
94   Вызывает Private::GTraitRegistry->AutoUnregisterImpl(TraitConstructor)
96 Иначе
99   Объявляет — Private::FTraitRegistryStaticData& StaticData = Private::GetTraitRegistryStaticData();
100   Объявляет — const int32 TraitIndex = StaticData.PendingRegistrationQueue.IndexOfByKey(TraitConstructor);
101   Если (TraitIndex != INDEX_NONE)
103     Вызывает StaticData.PendingRegistrationQueue.RemoveAtSwap(TraitIndex)
```

<a id="sym-343844"></a>

## UE::UAF::FTraitRegistry::AutoRegisterImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 108 · function

```
void UE::UAF::FTraitRegistry::AutoRegisterImpl(TraitConstructorFunc TraitConstructor)
```

AST · строки 108–190

```
111 Объявляет — FTraitMemoryLayout TraitMemoryRequirements;
112 Вызывает TraitConstructor(nullptr, TraitMemoryRequirements)
115 Объявляет — const uint32 OldBufferOffset = StaticTraitBufferOffset;
117 Объявляет — uint8* TraitPtr = Align(&StaticTraitBuffer[OldBufferOffset], TraitMemoryRequirements.TraitAlignment);
119 Объявляет — const uint32 NewBufferOffset = (TraitPtr + TraitMemoryRequirements.TraitSize) - &StaticTraitBuffer[0];
120 Объявляет — const bool bFitsInStaticBuffer = NewBufferOffset <= STATIC_TRAIT_BUFFER_SIZE;
122 Объявляет — FTraitRegistryHandle TraitHandle;
123 Если (bFitsInStaticBuffer)
126   Записывает в StaticTraitBufferOffset значение NewBufferOffset
127   Записывает в TraitHandle значение FTraitRegistryHandle::MakeStatic(TraitPtr - &StaticTraitBuffer[0])
129 Иначе
134   Записывает в TraitPtr значение static_cast<uint8*>(FMemory::Malloc(TraitMemoryRequirements.TraitSize, TraitMemoryRequirements.TraitAlignment))
137 Объявляет — FTrait* Trait = TraitConstructor(TraitPtr, TraitMemoryRequirements);
138 Вызывает checkf((void*)TraitPtr == (void*)Trait, TEXT("FTrait 'this' should be where we specified"))
140 Объявляет — const FTraitUID TraitUID = Trait->GetTraitUID();
142 Если (ensure(!TraitUIDToEntryMap.Contains(TraitUID.GetUID())) && ensure(!TraitNameToUIDMap.Contains(*Trait->GetTraitName())))
145   Если (!bFitsInStaticBuffer)
148     Объявляет — int32 TraitIndex;
149     Если (DynamicTraitFreeIndexHead != INDEX_NONE)
152       Записывает в TraitIndex значение DynamicTraitFreeIndexHead
155       Записывает в DynamicTraitFreeIndexHead значение DynamicTraits[DynamicTraitFreeIndexHead]
158       Записывает в DynamicTraits[TraitIndex] значение reinterpret_cast<intptr_t>(Trait)
160     Иначе
163       Записывает в TraitIndex значение DynamicTraits.Add(reinterpret_cast<intptr_t>(Trait))
166     Записывает в TraitHandle значение FTraitRegistryHandle::MakeDynamic(TraitIndex)
169   Вызывает TraitUIDToEntryMap.Add(TraitUID.GetUID(), FRegistryEntry{ Trait, TraitConstructor, TraitHandle })
170   Вызывает TraitNameToUIDMap.Add(*Trait->GetTraitName(), TraitUID.GetUID())
172 Иначе
175   Вызывает Trait->~FTrait()
177   Если (bFitsInStaticBuffer)
180     Записывает в StaticTraitBufferOffset значение OldBufferOffset
181     Вызывает FMemory::Memzero(&StaticTraitBuffer[OldBufferOffset], NewBufferOffset - OldBufferOffset)
183   Иначе
186     Вызывает FMemory::Free(Trait)
187     Записывает в Trait значение nullptr
```

<a id="sym-343845"></a>

## UE::UAF::FTraitRegistry::AutoUnregisterImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 192 · function

```
void UE::UAF::FTraitRegistry::AutoUnregisterImpl(TraitConstructorFunc TraitConstructor)
```

AST · строки 192–235

```
194 Цикл — for (auto It = TraitUIDToEntryMap.CreateIterator(); It; ++It)
196   Объявляет — FRegistryEntry& Entry = It.Value();
198   Если (Entry.TraitConstructor == TraitConstructor)
200     Вызывает check(Entry.TraitHandle.IsValid())
203     Вызывает TraitNameToUIDMap.Remove(*Entry.Trait->GetTraitName())
207     Вызывает Entry.Trait->~FTrait()
209     Если (Entry.TraitHandle.IsDynamic())
212       Объявляет — const int32 TraitIndex = Entry.TraitHandle.GetDynamicIndex();
214       Записывает в DynamicTraits[TraitIndex] значение DynamicTraitFreeIndexHead
215       Записывает в DynamicTraitFreeIndexHead значение TraitIndex
217       Вызывает FMemory::Free(Entry.Trait)
219     Иначе
223       Если (TraitUIDToEntryMap.Num() == 1)
226         Записывает в StaticTraitBufferOffset значение 0
230     Вызывает It.RemoveCurrent()
232     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-343846"></a>

## UE::UAF::FTraitRegistry::FindHandle

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 237 · function

```
FTraitRegistryHandle UE::UAF::FTraitRegistry::FindHandle(FTraitUID TraitUID) const
```

AST · строки 237–251

```
239 Если (!TraitUID.IsValid())
241   Возвращает FTraitRegistryHandle()
244 Если (const FRegistryEntry* Entry = TraitUIDToEntryMap.Find(TraitUID.GetUID()))
246   Возвращает Entry->TraitHandle
250 Возвращает FTraitRegistryHandle()
```

<a id="sym-343847"></a>

## UE::UAF::FTraitRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 253 · function

```
const FTrait * UE::UAF::FTraitRegistry::Find(FTraitRegistryHandle TraitHandle) const
```

AST · строки 253–270

```
255 Если (!TraitHandle.IsValid())
257   Возвращает nullptr
260 Если (TraitHandle.IsStatic())
262   Объявляет — const int32 TraitOffset = TraitHandle.GetStaticOffset();
263   Возвращает reinterpret_cast<const FTrait*>(&StaticTraitBuffer[TraitOffset])
265 Иначе
267   Объявляет — const int32 TraitIndex = TraitHandle.GetDynamicIndex();
268   Возвращает reinterpret_cast<const FTrait*>(DynamicTraits[TraitIndex])
```

<a id="sym-343848"></a>

## UE::UAF::FTraitRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 272 · function

```
const FTrait * UE::UAF::FTraitRegistry::Find(FTraitUID TraitUID) const
```

AST · строки 272–276

```
274 Объявляет — const FTraitRegistryHandle TraitHandle = FindHandle(TraitUID);
275 Возвращает Find(TraitHandle)
```

<a id="sym-343849"></a>

## UE::UAF::FTraitRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 278 · function

```
const FTrait * UE::UAF::FTraitRegistry::Find(const UScriptStruct * TraitSharedDataStruct) const
```

AST · строки 278–295

```
280 Если (TraitSharedDataStruct == nullptr)
282   Возвращает nullptr
285 Перебор — for (const auto& KeyValuePair : TraitUIDToEntryMap)
287   Объявляет — const FTrait* Trait = KeyValuePair.Value.Trait;
288   Если (Trait->GetTraitSharedDataStruct() == TraitSharedDataStruct)
290     Возвращает Trait
294 Возвращает nullptr
```

<a id="sym-343850"></a>

## UE::UAF::FTraitRegistry::Find

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 297 · function

```
const FTrait * UE::UAF::FTraitRegistry::Find(FName TraitTypeName) const
```

AST · строки 297–314

```
299 Если (TraitTypeName == NAME_None)
301   Возвращает nullptr
304 Объявляет — const FTraitUIDRaw* TraitGUID = TraitNameToUIDMap.Find(TraitTypeName);
305 Если (TraitGUID != nullptr && FTraitUID(*TraitGUID).IsValid())
307   Если (const FRegistryEntry* Entry = TraitUIDToEntryMap.Find(*TraitGUID))
309     Возвращает Entry->Trait
313 Возвращает nullptr
```

<a id="sym-343851"></a>

## UE::UAF::FTraitRegistry::Register

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 316 · function

```
void UE::UAF::FTraitRegistry::Register(FTrait * Trait)
```

AST · строки 316–352

```
318 Если (Trait == nullptr)
320   Завершает вызов без значения
323 Объявляет — const FTraitUID TraitUID = Trait->GetTraitUID();
325 Если (ensure(!TraitUIDToEntryMap.Contains(TraitUID.GetUID())) && ensure(!TraitNameToUIDMap.Contains(*Trait->GetTraitName())))
329   Объявляет — int32 TraitIndex;
330   Если (DynamicTraitFreeIndexHead != INDEX_NONE)
333     Записывает в TraitIndex значение DynamicTraitFreeIndexHead
336     Записывает в DynamicTraitFreeIndexHead значение DynamicTraits[DynamicTraitFreeIndexHead]
339     Записывает в DynamicTraits[TraitIndex] значение reinterpret_cast<intptr_t>(Trait)
341   Иначе
344     Записывает в TraitIndex значение DynamicTraits.Add(reinterpret_cast<intptr_t>(Trait))
347   Объявляет — FTraitRegistryHandle TraitHandle = FTraitRegistryHandle::MakeDynamic(TraitIndex);
349   Вызывает TraitUIDToEntryMap.Add(TraitUID.GetUID(), FRegistryEntry{ Trait, nullptr, TraitHandle })
350   Вызывает TraitNameToUIDMap.Add(*Trait->GetTraitName(), TraitUID.GetUID())
```

<a id="sym-343852"></a>

## UE::UAF::FTraitRegistry::Unregister

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 354 · function

```
void UE::UAF::FTraitRegistry::Unregister(FTrait * Trait)
```

AST · строки 354–396

```
356 Если (Trait == nullptr)
358   Завершает вызов без значения
361 Объявляет — const FTraitUID TraitUID = Trait->GetTraitUID();
363 Если (FRegistryEntry* Entry = TraitUIDToEntryMap.Find(TraitUID.GetUID()))
365   Вызывает check(Entry->TraitHandle.IsValid())
368   Вызывает TraitNameToUIDMap.Remove(*Entry->Trait->GetTraitName())
370   Если (Entry->TraitHandle.IsDynamic())
373     Объявляет — const int32 TraitIndex = Entry->TraitHandle.GetDynamicIndex();
375     Записывает в DynamicTraits[TraitIndex] значение DynamicTraitFreeIndexHead
376     Записывает в DynamicTraitFreeIndexHead значение TraitIndex
379   Если (Entry->TraitConstructor != nullptr)
382     Вызывает Entry->Trait->~FTrait()
384     Если (Entry->TraitHandle.IsDynamic())
386       Вызывает FMemory::Free(Entry->Trait)
388     Иначе
394   Вызывает TraitUIDToEntryMap.Remove(TraitUID.GetUID())
```

<a id="sym-343853"></a>

## UE::UAF::FTraitRegistry::GetTraits

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 398 · function

```
TArray<const FTrait * > UE::UAF::FTraitRegistry::GetTraits() const
```

AST · строки 398–409

```
400 Объявляет — TArray<const FTrait*> Traits;
401 Вызывает Traits.Reserve(TraitUIDToEntryMap.Num())
403 Перебор — for (const auto& It : TraitUIDToEntryMap)
405   Вызывает Traits.Add(It.Value.Trait)
408 Возвращает Traits
```

<a id="sym-343854"></a>

## UE::UAF::FTraitRegistry::GetNum

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitRegistry.cpp, строка 411 · function

```
uint32 UE::UAF::FTraitRegistry::GetNum() const
```

Возвращает результат TraitUIDToEntryMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 411–414

```
413 Возвращает TraitUIDToEntryMap.Num()
```

<a id="sym-343855"></a>

## UE::UAF::FTraitStackBinding::FTraitStackBinding

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 14 · function

```
UE::UAF::FTraitStackBinding::FTraitStackBinding(const FExecutionContext & InContext,const FWeakTraitPtr & TraitPtr)
```

AST · строки 14–48

```
15 Инициализирует — : Context(&InContext)
17 Вызывает check(TraitPtr.IsValid())
19 Записывает в NodeInstance значение TraitPtr.GetNodeInstance()
21 Вызывает check(InContext.IsBoundTo(NodeInstance->GetOwner()))
23 Записывает в NodeDescription значение &InContext.GetNodeDescription(*NodeInstance)
25 Записывает в NodeTemplate значение InContext.GetNodeTemplate(*NodeDescription)
26 Если (!ensure(NodeTemplate != nullptr))
29   Вызывает Reset()
30   Завершает вызов без значения
33 Если (!ensure(TraitPtr.GetTraitIndex() < NodeTemplate->GetNumTraits()))
36   Вызывает Reset()
37   Завершает вызов без значения
40 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
43 Объявляет — const FTraitTemplate* CurrentTraitDesc = TraitDescs + TraitPtr.GetTraitIndex();
44 Объявляет — const FTraitTemplate* BaseTraitDesc = CurrentTraitDesc - CurrentTraitDesc->GetTraitIndex();
46 Записывает в BaseTraitIndex значение BaseTraitDesc - TraitDescs
47 Записывает в TopTraitIndex значение BaseTraitIndex + BaseTraitDesc->GetNumStackTraits() - 1
```

<a id="sym-343856"></a>

## UE::UAF::FTraitStackBinding::Reset

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 50 · function

```
void UE::UAF::FTraitStackBinding::Reset()
```

AST · строки 50–53

```
52 Операция — new (this) FTraitStackBinding()
```

<a id="sym-343857"></a>

## UE::UAF::FTraitStackBinding::operator ==

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 55 · function

```
bool UE::UAF::FTraitStackBinding::operator ==(const FTraitStackBinding & Other) const
```

AST · строки 55–58

```
57 Возвращает NodeInstance == Other.NodeInstance && BaseTraitIndex == Other.BaseTraitIndex
```

<a id="sym-343858"></a>

## UE::UAF::FTraitStackBinding::GetTopTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 60 · function

```
bool UE::UAF::FTraitStackBinding::GetTopTrait(FTraitBinding & OutBinding) const
```

AST · строки 60–85

```
62 Если (!IsValid())
64   Вызывает OutBinding.Reset()
65   Возвращает false
68 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
69 Объявляет — uint32 TraitIndex = TopTraitIndex;
72 Цикл с условием — while (!TraitDescs[TraitIndex].IsValid() && TraitIndex != BaseTraitIndex)
74   Операция — TraitIndex--
77 Если (!ensure(TraitDescs[TraitIndex].IsValid()))
79   Вызывает OutBinding.Reset()
80   Возвращает false
83 Записывает в OutBinding значение FTraitBinding(this, Context->GetTrait(TraitDescs[TraitIndex]), TraitIndex)
84 Возвращает true
```

<a id="sym-343859"></a>

## UE::UAF::FTraitStackBinding::GetParentTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 87 · function

```
bool UE::UAF::FTraitStackBinding::GetParentTrait(const FTraitBinding & ChildBinding,FTraitBinding & OutParentBinding) const
```

AST · строки 87–118

```
89 Если (!IsValid())
91   Вызывает OutParentBinding.Reset()
92   Возвращает false
95 Если (ChildBinding.TraitIndex == BaseTraitIndex)
97   Вызывает OutParentBinding.Reset()
98   Возвращает false
101 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
102 Объявляет — uint32 ParentTraitIndex = ChildBinding.TraitIndex - 1;
105 Цикл с условием — while (!TraitDescs[ParentTraitIndex].IsValid() && ParentTraitIndex != BaseTraitIndex)
107   Операция — ParentTraitIndex--
110 Если (!ensure(TraitDescs[ParentTraitIndex].IsValid()))
112   Вызывает OutParentBinding.Reset()
113   Возвращает false
116 Записывает в OutParentBinding значение FTraitBinding(this, Context->GetTrait(TraitDescs[ParentTraitIndex]), ParentTraitIndex)
117 Возвращает true
```

<a id="sym-343860"></a>

## UE::UAF::FTraitStackBinding::GetBaseTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 120 · function

```
bool UE::UAF::FTraitStackBinding::GetBaseTrait(FTraitBinding & OutBinding) const
```

AST · строки 120–138

```
122 Если (!IsValid())
124   Вызывает OutBinding.Reset()
125   Возвращает false
128 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
130 Если (!ensure(TraitDescs[BaseTraitIndex].IsValid()))
132   Вызывает OutBinding.Reset()
133   Возвращает false
136 Записывает в OutBinding значение FTraitBinding(this, Context->GetTrait(TraitDescs[BaseTraitIndex]), BaseTraitIndex)
137 Возвращает true
```

<a id="sym-343861"></a>

## UE::UAF::FTraitStackBinding::GetChildTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 140 · function

```
bool UE::UAF::FTraitStackBinding::GetChildTrait(const FTraitBinding & ParentBinding,FTraitBinding & OutChildBinding) const
```

AST · строки 140–171

```
142 Если (!IsValid())
144   Вызывает OutChildBinding.Reset()
145   Возвращает false
148 Если (ParentBinding.TraitIndex == TopTraitIndex)
150   Вызывает OutChildBinding.Reset()
151   Возвращает false
154 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
155 Объявляет — uint32 ChildTraitIndex = ParentBinding.TraitIndex + 1;
158 Цикл с условием — while (!TraitDescs[ChildTraitIndex].IsValid() && ChildTraitIndex != TopTraitIndex)
160   Операция — ChildTraitIndex++
163 Если (!TraitDescs[ChildTraitIndex].IsValid())
165   Вызывает OutChildBinding.Reset()
166   Возвращает false
169 Записывает в OutChildBinding значение FTraitBinding(this, Context->GetTrait(TraitDescs[ChildTraitIndex]), ChildTraitIndex)
170 Возвращает true
```

<a id="sym-343862"></a>

## UE::UAF::FTraitStackBinding::GetTrait

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 173 · function

```
bool UE::UAF::FTraitStackBinding::GetTrait(uint32 TraitIndex,FTraitBinding & OutBinding) const
```

AST · строки 173–197

```
175 Если (!IsValid())
177   Вызывает OutBinding.Reset()
178   Возвращает false
181 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
182 Если (TraitIndex >= TraitDescs[BaseTraitIndex].GetNumStackTraits())
184   Вызывает OutBinding.Reset()
185   Возвращает false
188 Объявляет — const uint32 StackTraitIndex = BaseTraitIndex + TraitIndex;
189 Если (!TraitDescs[StackTraitIndex].IsValid())
191   Вызывает OutBinding.Reset()
192   Возвращает false
195 Записывает в OutBinding значение FTraitBinding(this, Context->GetTrait(TraitDescs[StackTraitIndex]), StackTraitIndex)
196 Возвращает true
```

<a id="sym-343863"></a>

## UE::UAF::FTraitStackBinding::GetNumTraits

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 199 · function

```
uint32 UE::UAF::FTraitStackBinding::GetNumTraits() const
```

AST · строки 199–208

```
201 Если (!IsValid())
203   Возвращает 0
206 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
207 Возвращает TraitDescs[BaseTraitIndex].GetNumStackTraits()
```

<a id="sym-343864"></a>

## UE::UAF::FTraitStackBinding::GetInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 210 · function

```
bool UE::UAF::FTraitStackBinding::GetInterfaceImpl(FTraitInterfaceUID InterfaceUID,FTraitBinding & OutBinding) const
```

AST · строки 210–244

```
212 Если (!IsValid())
214   Вызывает OutBinding.Reset()
215   Возвращает false
219 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
220 Объявляет — const FTraitTemplate* StartDesc = TraitDescs + TopTraitIndex;
221 Объявляет — const FTraitTemplate* EndDesc = TraitDescs + BaseTraitIndex - 1;
223 Цикл — for (const FTraitTemplate* TraitDesc = StartDesc; TraitDesc != EndDesc; --TraitDesc)
225   Объявляет — const FTrait* Trait = Context->GetTrait(*TraitDesc);
226   Если (Trait == nullptr)
228     Переходит к следующей итерации — continue;
231   Если (const ITraitInterface* Interface = Trait->GetTraitInterface(InterfaceUID))
233     Объявляет — const uint32 TraitIndex = TraitDesc - TraitDescs;
234     Объявляет — const uint32 InterfaceThisOffset = reinterpret_cast<const uint8*>(Interface) - reinterpret_cast<const uint8*>(Trait);
236     Записывает в OutBinding значение FTraitBinding(this, Trait, TraitIndex, InterfaceThisOffset)
237     Возвращает true
242 Вызывает OutBinding.Reset()
243 Возвращает false
```

<a id="sym-343865"></a>

## UE::UAF::FTraitStackBinding::GetInterfaceSuperImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 246 · function

```
bool UE::UAF::FTraitStackBinding::GetInterfaceSuperImpl(FTraitInterfaceUID InterfaceUID,const FTraitBinding & Binding,FTraitBinding & OutSuperBinding) const
```

AST · строки 246–287

```
248 Если (!IsValid())
250   Вызывает OutSuperBinding.Reset()
251   Возвращает false
254 Объявляет — const uint32 CurrentTraitIndex = Binding.TraitIndex;
255 Если (CurrentTraitIndex == BaseTraitIndex)
257   Вызывает OutSuperBinding.Reset()
258   Возвращает false
262 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
263 Объявляет — const FTraitTemplate* StartDesc = TraitDescs + CurrentTraitIndex - 1;
264 Объявляет — const FTraitTemplate* EndDesc = TraitDescs + BaseTraitIndex - 1;
266 Цикл — for (const FTraitTemplate* TraitDesc = StartDesc; TraitDesc != EndDesc; --TraitDesc)
268   Объявляет — const FTrait* Trait = Context->GetTrait(*TraitDesc);
269   Если (Trait == nullptr)
271     Переходит к следующей итерации — continue;
274   Если (const ITraitInterface* Interface = Trait->GetTraitInterface(InterfaceUID))
276     Объявляет — const uint32 SuperTraitIndex = TraitDesc - TraitDescs;
277     Объявляет — const uint32 InterfaceThisOffset = reinterpret_cast<const uint8*>(Interface) - reinterpret_cast<const uint8*>(Trait);
279     Записывает в OutSuperBinding значение FTraitBinding(this, Trait, SuperTraitIndex, InterfaceThisOffset)
280     Возвращает true
285 Вызывает OutSuperBinding.Reset()
286 Возвращает false
```

<a id="sym-343866"></a>

## UE::UAF::FTraitStackBinding::HasInterfaceImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 289 · function

```
bool UE::UAF::FTraitStackBinding::HasInterfaceImpl(FTraitInterfaceUID InterfaceUID) const
```

AST · строки 289–317

```
291 Если (!IsValid())
293   Возвращает false
297 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
298 Объявляет — const FTraitTemplate* StartDesc = TraitDescs + TopTraitIndex;
299 Объявляет — const FTraitTemplate* EndDesc = TraitDescs + BaseTraitIndex - 1;
301 Цикл — for (const FTraitTemplate* TraitDesc = StartDesc; TraitDesc != EndDesc; --TraitDesc)
303   Объявляет — const FTrait* Trait = Context->GetTrait(*TraitDesc);
304   Если (Trait == nullptr)
306     Переходит к следующей итерации — continue;
309   Если (Trait->GetTraitInterface(InterfaceUID) != nullptr)
311     Возвращает true
316 Возвращает false
```

<a id="sym-343867"></a>

## UE::UAF::FTraitStackBinding::HasInterfaceSuperImpl

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 319 · function

```
bool UE::UAF::FTraitStackBinding::HasInterfaceSuperImpl(FTraitInterfaceUID InterfaceUID,const FTraitBinding & Binding) const
```

AST · строки 319–353

```
321 Если (!IsValid())
323   Возвращает false
326 Объявляет — const uint32 CurrentTraitIndex = Binding.TraitIndex;
327 Если (CurrentTraitIndex == BaseTraitIndex)
329   Возвращает false
333 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
334 Объявляет — const FTraitTemplate* StartDesc = TraitDescs + CurrentTraitIndex - 1;
335 Объявляет — const FTraitTemplate* EndDesc = TraitDescs + BaseTraitIndex - 1;
337 Цикл — for (const FTraitTemplate* TraitDesc = StartDesc; TraitDesc != EndDesc; --TraitDesc)
339   Объявляет — const FTrait* Trait = Context->GetTrait(*TraitDesc);
340   Если (Trait == nullptr)
342     Переходит к следующей итерации — continue;
345   Если (Trait->GetTraitInterface(InterfaceUID) != nullptr)
347     Возвращает true
352 Возвращает false
```

<a id="sym-343868"></a>

## UE::UAF::FTraitStackBinding::SnapshotLatentProperties

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitStackBinding.cpp, строка 355 · function

```
void UE::UAF::FTraitStackBinding::SnapshotLatentProperties(float DeltaTime,bool bIsFrozen,bool bJustBecameRelevant)
```

AST · строки 355–388

```
357 Если (!IsValid())
359   Завершает вызов без значения
362 Объявляет — const FTraitTemplate* TraitDescs = NodeTemplate->GetTraits();
363 Объявляет — const FTraitTemplate* BaseTraitDesc = TraitDescs + BaseTraitIndex;
365 Объявляет — const FLatentPropertiesHeader& LatentHeader = BaseTraitDesc->GetTraitLatentPropertiesHeader(*NodeDescription);
366 Если (!LatentHeader.bHasValidLatentProperties)
368   Завершает вызов без значения
370 Иначе
370   Если ((bIsFrozen && LatentHeader.bCanAllPropertiesFreeze) || (!bJustBecameRelevant && LatentHeader.bAllLatentPropertiesOnBecomeRelevant))
372     Завершает вызов без значения
375 Объявляет — const FLatentPropertyHandle* LatentHandles = BaseTraitDesc->GetTraitLatentPropertyHandles(*NodeDescription);
376 Объявляет — const uint32 NumLatentHandles = BaseTraitDesc->GetNumSubStackLatentPropreties();
378 Объявляет — FAnimNextGraphInstance& GraphInstance = NodeInstance->GetOwner();
380 Если (LatentHeader.bAreAllPropertiesVariableAccesses)
382   Вызывает GraphInstance.CopyVariablesToLatentPins(TConstArrayView<FLatentPropertyHandle>(LatentHandles, NumLatentHandles), NodeInstance, bIsFrozen, bJustBecameRelevant)
384 Иначе
386   Вызывает GraphInstance.ExecuteLatentPins(TConstArrayView<FLatentPropertyHandle>(LatentHandles, NumLatentHandles), NodeInstance, DeltaTime, bIsFrozen, bJustBecameRelevant)
```

<a id="sym-343869"></a>

## UE::UAF::FTraitTemplate::Serialize

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitTemplate.cpp, строка 11 · function

```
void UE::UAF::FTraitTemplate::Serialize(FArchive & Ar)
```

AST · строки 11–67

```
13 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
15 Операция — Ar << UID
17 Если (Ar.IsSaving())
19   Объявляет — const FTrait* Trait = TraitRegistry.Find(RegistryHandle);
21   Объявляет — uint32 TraitUID = Trait->GetTraitUID().GetUID();
22   Операция — Ar << TraitUID
24 Иначе
24   Если (Ar.IsLoading())
26     Объявляет — uint32 TraitUID = 0;
27     Операция — Ar << TraitUID
33     Записывает в RegistryHandle значение TraitRegistry.FindHandle(FTraitUID(TraitUID))
35   Иначе
38     Если (RegistryHandle.IsDynamic())
40       Объявляет — int32 DynamicIndex = RegistryHandle.GetDynamicIndex();
41       Операция — Ar << DynamicIndex
43     Иначе
43       Если (RegistryHandle.IsStatic())
45         Объявляет — int32 StaticOffset = RegistryHandle.GetStaticOffset();
46         Операция — Ar << StaticOffset
50 Объявляет — uint8 ModeByte = Mode;
51 Операция — Ar << ModeByte
53 Если (Ar.IsLoading())
55   Записывает в Mode значение ModeByte
58 Объявляет — uint8 GCAwareByte = bGCAware;
59 Операция — Ar << GCAwareByte
61 Если (Ar.IsLoading())
63   Записывает в bGCAware значение GCAwareByte
66 Операция — Ar << TraitIndexOrNumTraits
```

<a id="sym-343870"></a>

## UE::UAF::FTraitWriter::FTraitWriter

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 16 · function

```
UE::UAF::FTraitWriter::FTraitWriter()
```

AST · строки 16–23

```
17 Инициализирует — : FMemoryWriter(GraphSharedDataArchiveBuffer) , NextNodeID(FNodeID::GetFirstID()) , NumNodesWritten(0) , bIsNodeWriting(false) , ErrorState(EErrorState::None)
22 Пустое тело функции.
```

<a id="sym-343871"></a>

## UE::UAF::FTraitWriter::RegisterNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 25 · function

```
FNodeHandle UE::UAF::FTraitWriter::RegisterNode(const FNodeTemplate & NodeTemplate)
```

AST · строки 25–62

```
27 Вызывает ensure(!bIsNodeWriting)
29 Если (ErrorState != EErrorState::None)
32   Возвращает FNodeHandle()
35 Если (NodeTemplate.GetNodeTemplateSize() > FNodeTemplate::MAXIMUM_SIZE)
38   Записывает в ErrorState значение EErrorState::NodeTemplateTooLarge
39   Возвращает FNodeHandle()
42 Если (!NextNodeID.IsValid())
46   Записывает в ErrorState значение EErrorState::TooManyNodes
47   Возвращает FNodeHandle()
50 Объявляет — const FNodeHandle NodeHandle = FNodeHandle::FromNodeID(NextNodeID);
51 Вызывает check(NodeHandle.IsValid() && NodeHandle.IsNodeID())
52 Вызывает check(NodeMappings.Num() == NodeHandle.GetNodeID().GetNodeIndex())
54 Записывает в NextNodeID значение NextNodeID.GetNextID()
56 Объявляет — FNodeTemplateRegistry& NodeTemplateRegistry = FNodeTemplateRegistry::Get();
57 Объявляет — const FNodeTemplateRegistryHandle NodeTemplateHandle = NodeTemplateRegistry.FindOrAdd(&NodeTemplate);
59 Вызывает NodeMappings.Add({ NodeHandle, NodeTemplateHandle, 0 })
61 Возвращает NodeHandle
```

<a id="sym-343872"></a>

## UE::UAF::FTraitWriter::BeginNodeWriting

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 64 · function

```
void UE::UAF::FTraitWriter::BeginNodeWriting()
```

AST · строки 64–108

```
66 Вызывает ensure(!bIsNodeWriting)
67 Вызывает ensure(NumNodesWritten == 0)
69 Если (ErrorState != EErrorState::None)
72   Завершает вызов без значения
75 Записывает в bIsNodeWriting значение true
76 Вызывает GraphReferencedObjects.Reset()
77 Вызывает GraphReferencedSoftObjects.Reset()
80 Объявляет — TArray<FNodeTemplateRegistryHandle> NodeTemplateHandles;
81 Вызывает NodeTemplateHandles.Reserve(NodeMappings.Num())
83 Перебор — for (FNodeMapping& NodeMapping : NodeMappings)
85   Записывает в NodeMapping.NodeTemplateIndex значение NodeTemplateHandles.AddUnique(NodeMapping.NodeTemplateHandle)
88 Объявляет — uint32 NumNodeTemplates = NodeTemplateHandles.Num();
89 Операция — *this << NumNodeTemplates
91 Объявляет — FNodeTemplateRegistry& NodeTemplateRegistry = FNodeTemplateRegistry::Get();
92 Перебор — for (FNodeTemplateRegistryHandle NodeTemplateHandle : NodeTemplateHandles)
94   Объявляет — FNodeTemplate* NodeTemplate = NodeTemplateRegistry.FindMutable(NodeTemplateHandle);
95   Вызывает NodeTemplate->Serialize(*this)
99 Объявляет — uint32 NumNodes = NodeMappings.Num();
100 Операция — *this << NumNodes
103 Перебор — for (const FNodeMapping& NodeMapping : NodeMappings)
105   Объявляет — uint32 NodeTemplateIndex = NodeMapping.NodeTemplateIndex;
106   Операция — *this << NodeTemplateIndex
```

<a id="sym-343873"></a>

## UE::UAF::FTraitWriter::EndNodeWriting

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 110 · function

```
void UE::UAF::FTraitWriter::EndNodeWriting()
```

AST · строки 110–122

```
112 Вызывает ensure(bIsNodeWriting)
113 Записывает в bIsNodeWriting значение false
115 Если (ErrorState != EErrorState::None)
118   Завершает вызов без значения
121 Вызывает ensure(NumNodesWritten == NodeMappings.Num())
```

<a id="sym-343874"></a>

## UE::UAF::FTraitWriter::WriteNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 125 · function

```
void UE::UAF::FTraitWriter::WriteNode(const FNodeHandle NodeHandle,const TFunction<FString (uint32 TraitIndex,FName PropertyName)> & GetTraitProperty,const TFunction<uint16 (uint32 TraitIndex,FName PropertyName)> & GetTraitLatentPropertyIndex)
```

AST · строки 125–218

```
130 Вызывает ensure(bIsNodeWriting)
132 Если (ErrorState != EErrorState::None)
135   Завершает вызов без значения
138 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
139 Объявляет — FNodeTemplateRegistry& NodeTemplateRegistry = FNodeTemplateRegistry::Get();
141 Объявляет — const FNodeMapping* NodeMapping = NodeMappings.FindByPredicate([NodeHandle](const FNodeMapping& It) { return It.NodeHandle == NodeHandle; });
142 Если (NodeMapping == nullptr)
144   Записывает в ErrorState значение EErrorState::NodeHandleNotFound
145   Завершает вызов без значения
148 Объявляет — const FNodeTemplate* NodeTemplate = NodeTemplateRegistry.Find(NodeMapping->NodeTemplateHandle);
149 Если (NodeTemplate == nullptr)
151   Записывает в ErrorState значение EErrorState::NodeTemplateNotFound
152   Завершает вызов без значения
156 Объявляет — alignas(16) uint8 Buffer[64 * 1024];
158 Объявляет — FNodeDescription* NodeDesc = new(Buffer) FNodeDescription(NodeMapping->NodeHandle.GetNodeID(), NodeMapping->NodeTemplateHandle);
161 Объявляет — const uint32 NumTraits = NodeTemplate->GetNumTraits();
162 Объявляет — const FTraitTemplate* TraitTemplates = NodeTemplate->GetTraits();
163 Цикл — for (uint32 TraitIndex = 0; TraitIndex < NumTraits; ++TraitIndex)
165   Объявляет — const FTraitRegistryHandle TraitHandle = TraitTemplates[TraitIndex].GetRegistryHandle();
166   Объявляет — const FTrait* Trait = TraitRegistry.Find(TraitHandle);
168   Объявляет — FAnimNextTraitSharedData* SharedData = TraitTemplates[TraitIndex].GetTraitDescription(*NodeDesc);
171   Объявляет — const auto GetTraitPropertyAt = [&GetTraitProperty, TraitIndex](FName PropertyName) { return GetTraitProperty(TraitIndex, PropertyName); };
176   Вызывает Trait->SaveTraitSharedData(GetTraitPropertyAt, *SharedData)
180 Вызывает NodeDesc->Serialize(*this)
193 Цикл — for (uint32 TraitIndex = 0; TraitIndex < NumTraits; ++TraitIndex)
195   Объявляет — const FTraitRegistryHandle TraitHandle = TraitTemplates[TraitIndex].GetRegistryHandle();
196   Объявляет — const FTrait* Trait = TraitRegistry.Find(TraitHandle);
199   Объявляет — const auto GetTraitLatentPropertyIndexAt = [&GetTraitLatentPropertyIndex, TraitIndex](FName PropertyName) { return GetTraitLatentPropertyIndex(TraitIndex, PropertyName); };
204   Объявляет — TArray<FLatentPropertyMetadata> LatentProperties;
205   Вызывает LatentProperties.Reserve(32)
206   Объявляет — FAnimNextTraitSharedData* SharedData = TraitTemplates[TraitIndex].GetTraitDescription(*NodeDesc);
207   Объявляет — uint32 NumLatentProperties = Trait->GetLatentPropertyHandles(SharedData, LatentProperties, IsFilterEditorOnly(), GetTraitLatentPropertyIndexAt);
209   Операция — *this << NumLatentProperties
211   Перебор — for (FLatentPropertyMetadata& Metadata : LatentProperties)
213     Операция — *this << Metadata
217 Операция — NumNodesWritten++
```

<a id="sym-343875"></a>

## UE::UAF::FTraitWriter::WriteNode::__anon30de577a0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 141 · function

```
UE::UAF::FTraitWriter::WriteNode::__anon30de577a0102(const FNodeMapping& It)
```

Лямбда AST · строки 141–141

```
141 Захват лямбды — [NodeHandle]
141 Возвращает It.NodeHandle == NodeHandle
```

<a id="sym-343876"></a>

## UE::UAF::FTraitWriter::WriteNode::__anon30de577a0202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 172 · function

```
UE::UAF::FTraitWriter::WriteNode::__anon30de577a0202(FName PropertyName)
```

Лямбда AST · строки 172–174

```
171 Захват лямбды — [&GetTraitProperty, TraitIndex]
173 Возвращает GetTraitProperty(TraitIndex, PropertyName)
```

<a id="sym-343877"></a>

## UE::UAF::FTraitWriter::WriteNode::__anon30de577a0302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 200 · function

```
UE::UAF::FTraitWriter::WriteNode::__anon30de577a0302(FName PropertyName)
```

Лямбда AST · строки 200–202

```
199 Захват лямбды — [&GetTraitLatentPropertyIndex, TraitIndex]
201 Возвращает GetTraitLatentPropertyIndex(TraitIndex, PropertyName)
```

<a id="sym-343878"></a>

## UE::UAF::FTraitWriter::WriteNode

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 221 · function

```
void UE::UAF::FTraitWriter::WriteNode(const FNodeHandle NodeHandle,TFunctionRef<uint16 (uint32 TraitIndex,FName PropertyName)> GetTraitVariableMappingIndex,TFunctionRef<TConstStructView<FAnimNextTraitSharedData> (uint32 TraitIndex)> GetTraitData)
```

AST · строки 221–313

```
226 Вызывает ensure(bIsNodeWriting)
228 Если (ErrorState != EErrorState::None)
231   Завершает вызов без значения
234 Объявляет — const FTraitRegistry& TraitRegistry = FTraitRegistry::Get();
235 Объявляет — FNodeTemplateRegistry& NodeTemplateRegistry = FNodeTemplateRegistry::Get();
237 Объявляет — const FNodeMapping* NodeMapping = NodeMappings.FindByPredicate([NodeHandle](const FNodeMapping& It) { return It.NodeHandle == NodeHandle; });
238 Если (NodeMapping == nullptr)
240   Записывает в ErrorState значение EErrorState::NodeHandleNotFound
241   Завершает вызов без значения
244 Объявляет — const FNodeTemplate* NodeTemplate = NodeTemplateRegistry.Find(NodeMapping->NodeTemplateHandle);
245 Если (NodeTemplate == nullptr)
247   Записывает в ErrorState значение EErrorState::NodeTemplateNotFound
248   Завершает вызов без значения
252 Объявляет — alignas(16) uint8 Buffer[64 * 1024];
254 Объявляет — FNodeDescription* NodeDesc = new(Buffer) FNodeDescription(NodeMapping->NodeHandle.GetNodeID(), NodeMapping->NodeTemplateHandle);
257 Объявляет — const uint32 NumTraits = NodeTemplate->GetNumTraits();
258 Объявляет — const FTraitTemplate* TraitTemplates = NodeTemplate->GetTraits();
259 Цикл — for (uint32 TraitIndex = 0; TraitIndex < NumTraits; ++TraitIndex)
261   Объявляет — const FTraitRegistryHandle TraitHandle = TraitTemplates[TraitIndex].GetRegistryHandle();
262   Объявляет — const FTrait* Trait = TraitRegistry.Find(TraitHandle);
264   Объявляет — FAnimNextTraitSharedData* SharedData = TraitTemplates[TraitIndex].GetTraitDescription(*NodeDesc);
265   Объявляет — const UScriptStruct* SharedDataStruct = Trait->GetTraitSharedDataStruct();
268   Объявляет — TConstStructView<FAnimNextTraitSharedData> SourceData = GetTraitData(TraitIndex);
269   Вызывает check(SourceData.GetScriptStruct() == SharedDataStruct)
270   Вызывает SharedDataStruct->InitializeDefaultValue((uint8*)SharedData)
271   Вызывает SharedDataStruct->CopyScriptStruct(SharedData, SourceData.GetMemory())
275 Вызывает NodeDesc->Serialize(*this)
288 Цикл — for (uint32 TraitIndex = 0; TraitIndex < NumTraits; ++TraitIndex)
290   Объявляет — const FTraitRegistryHandle TraitHandle = TraitTemplates[TraitIndex].GetRegistryHandle();
291   Объявляет — const FTrait* Trait = TraitRegistry.Find(TraitHandle);
294   Объявляет — const auto GetTraitVariableMappingIndexAt = [&GetTraitVariableMappingIndex, TraitIndex](FName PropertyName) { return GetTraitVariableMappingIndex(TraitIndex, PropertyName); };
299   Объявляет — TArray<FLatentPropertyMetadata> LatentProperties;
300   Вызывает LatentProperties.Reserve(32)
301   Объявляет — FAnimNextTraitSharedData* SharedData = TraitTemplates[TraitIndex].GetTraitDescription(*NodeDesc);
302   Объявляет — uint32 NumLatentProperties = Trait->GetVariableMappedLatentPropertyHandles(SharedData, LatentProperties, IsFilterEditorOnly(), GetTraitVariableMappingIndexAt);
304   Операция — *this << NumLatentProperties
306   Перебор — for (FLatentPropertyMetadata& Metadata : LatentProperties)
308     Операция — *this << Metadata
312 Операция — NumNodesWritten++
```

<a id="sym-343879"></a>

## UE::UAF::FTraitWriter::WriteNode::__anon30de577a0402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 237 · function

```
UE::UAF::FTraitWriter::WriteNode::__anon30de577a0402(const FNodeMapping& It)
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — [NodeHandle]
237 Возвращает It.NodeHandle == NodeHandle
```

<a id="sym-343880"></a>

## UE::UAF::FTraitWriter::WriteNode::__anon30de577a0502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 295 · function

```
UE::UAF::FTraitWriter::WriteNode::__anon30de577a0502(FName PropertyName)
```

Лямбда AST · строки 295–297

```
294 Захват лямбды — [&GetTraitVariableMappingIndex, TraitIndex]
296 Возвращает GetTraitVariableMappingIndex(TraitIndex, PropertyName)
```

<a id="sym-343881"></a>

## UE::UAF::FTraitWriter::GetErrorState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 315 · function

```
FTraitWriter::EErrorState UE::UAF::FTraitWriter::GetErrorState() const
```

AST · строки 315–318

```
317 Возвращает ErrorState
```

<a id="sym-343882"></a>

## UE::UAF::FTraitWriter::GetGraphSharedData

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 320 · function

```
const TArray<uint8> & UE::UAF::FTraitWriter::GetGraphSharedData() const
```

Границы Ctags · строки 320–323

```
322 Возвращает GraphSharedDataArchiveBuffer
```

<a id="sym-343883"></a>

## UE::UAF::FTraitWriter::GetGraphReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 325 · function

```
const TArray<UObject * > & UE::UAF::FTraitWriter::GetGraphReferencedObjects() const
```

Границы Ctags · строки 325–328

```
327 Возвращает GraphReferencedObjects
```

<a id="sym-343884"></a>

## UE::UAF::FTraitWriter::GetGraphReferencedSoftObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 330 · function

```
const TArray<FSoftObjectPath> & UE::UAF::FTraitWriter::GetGraphReferencedSoftObjects() const
```

Границы Ctags · строки 330–333

```
332 Возвращает GraphReferencedSoftObjects
```

<a id="sym-343885"></a>

## UE::UAF::FTraitWriter::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 335 · function

```
FArchive & UE::UAF::FTraitWriter::operator <<(UObject * & Obj)
```

Границы Ctags · строки 335–344

```
338 Объявляет — int32 ObjectIndex = GraphReferencedObjects.AddUnique(Obj);
341 Операция — *this << ObjectIndex
343 Возвращает *this
```

<a id="sym-343886"></a>

## UE::UAF::FTraitWriter::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 346 · function

```
FArchive & UE::UAF::FTraitWriter::operator <<(FObjectPtr & Obj)
```

Возвращает результат FArchiveUObject::SerializeObjectPtr с аргументами *this, Obj. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 346–349

```
348 Возвращает FArchiveUObject::SerializeObjectPtr(*this, Obj)
```

<a id="sym-343887"></a>

## UE::UAF::FTraitWriter::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 351 · function

```
FArchive & UE::UAF::FTraitWriter::operator <<(FWeakObjectPtr & Value)
```

Возвращает результат FArchiveUObject::SerializeWeakObjectPtr с аргументами *this, Value. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 351–354

```
353 Возвращает FArchiveUObject::SerializeWeakObjectPtr(*this, Value)
```

<a id="sym-343888"></a>

## UE::UAF::FTraitWriter::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 356 · function

```
FArchive & UE::UAF::FTraitWriter::operator <<(FSoftObjectPath & Value)
```

Границы Ctags · строки 356–365

```
359 Объявляет — int32 SoftObjectIndex = GraphReferencedSoftObjects.AddUnique(Value);
362 Операция — *this << SoftObjectIndex
364 Возвращает *this
```

<a id="sym-343889"></a>

## UE::UAF::FTraitWriter::operator <<

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitCore/TraitWriter.cpp, строка 367 · function

```
FArchive & UE::UAF::FTraitWriter::operator <<(FSoftObjectPtr & Value)
```

Границы Ctags · строки 367–376

```
370 Объявляет — int32 SoftObjectIndex = GraphReferencedSoftObjects.AddUnique(Value.ToSoftObjectPath());
373 Операция — *this << SoftObjectIndex
375 Возвращает *this
```

<a id="sym-343890"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/Args/IAlphaInputArgs.cpp, строка 11 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(IAlphaInputArgs)
```

Границы Ctags · строки 11–22

```
15 Объявляет — TTraitBinding<IAlphaInputArgs> SuperBinding;
16 Если (Binding.GetStackInterfaceSuper(SuperBinding))
18   Возвращает SuperBinding.Get(Context)
21 Возвращает FAlphaInputTraitArgs()
```

<a id="sym-343891"></a>

## UE::UAF::IAlphaInputArgs::GetAlphaInputType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/Args/IAlphaInputArgs.cpp, строка 24 · function

```
EAnimAlphaInputType UE::UAF::IAlphaInputArgs::GetAlphaInputType(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 24–33

```
26 Объявляет — TTraitBinding<IAlphaInputArgs> SuperBinding;
27 Если (Binding.GetStackInterfaceSuper(SuperBinding))
29   Возвращает SuperBinding.GetAlphaInputType(Context)
32 Возвращает EAnimAlphaInputType::Float
```

<a id="sym-343892"></a>

## UE::UAF::IAlphaInputArgs::GetAlphaCurveName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/Args/IAlphaInputArgs.cpp, строка 35 · function

```
FName UE::UAF::IAlphaInputArgs::GetAlphaCurveName(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 35–44

```
37 Объявляет — TTraitBinding<IAlphaInputArgs> SuperBinding;
38 Если (Binding.GetStackInterfaceSuper(SuperBinding))
40   Возвращает SuperBinding.GetAlphaCurveName(Context)
43 Возвращает NAME_None
```

<a id="sym-343893"></a>

## UE::UAF::IAlphaInputArgs::GetCurrentAlphaValue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/Args/IAlphaInputArgs.cpp, строка 46 · function

```
float UE::UAF::IAlphaInputArgs::GetCurrentAlphaValue(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 46–55

```
48 Объявляет — TTraitBinding<IAlphaInputArgs> SuperBinding;
49 Если (Binding.GetStackInterfaceSuper(SuperBinding))
51   Возвращает SuperBinding.GetCurrentAlphaValue(Context)
54 Возвращает 1.0f
```

<a id="sym-343894"></a>

## UE::UAF::IAlphaInputArgs::GetInputScaleBiasClampCallback

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/Args/IAlphaInputArgs.cpp, строка 57 · function

```
TFunction<float (float)> UE::UAF::IAlphaInputArgs::GetInputScaleBiasClampCallback(const FExecutionContext & Context,const TTraitBinding<IAlphaInputArgs> & Binding) const
```

AST · строки 57–71

```
59 Объявляет — TTraitBinding<IAlphaInputArgs> SuperBinding;
60 Если (Binding.GetStackInterfaceSuper(SuperBinding))
62   Возвращает SuperBinding.GetInputScaleBiasClampCallback(Context)
65 Объявляет — auto InputBiasClampCallback = [](float Alpha) -> float { return 1.0f; };
70 Возвращает InputBiasClampCallback
```

<a id="sym-343895"></a>

## UE::UAF::IAlphaInputArgs::GetInputScaleBiasClampCallback::__anon1dc4691c0102

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/Args/IAlphaInputArgs.cpp, строка 66 · function

```
float UE::UAF::IAlphaInputArgs::GetInputScaleBiasClampCallback::__anon1dc4691c0102(float Alpha)
```

Лямбда AST · строки 66–68

```
65 Захват лямбды — []
67 Возвращает 1.0f
```

<a id="sym-343896"></a>

## UE::UAF::IAlphaInputArgs::GetDisplayName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/Args/IAlphaInputArgs.cpp, строка 74 · function

```
const FText & UE::UAF::IAlphaInputArgs::GetDisplayName() const
```

Границы Ctags · строки 74–78

```
76 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_AlphaInputArg_Name", "Alpha Input Args");
77 Возвращает InterfaceName
```

<a id="sym-343897"></a>

## UE::UAF::IAlphaInputArgs::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/Args/IAlphaInputArgs.cpp, строка 79 · function

```
const FText & UE::UAF::IAlphaInputArgs::GetDisplayShortName() const
```

Границы Ctags · строки 79–83

```
81 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_AlphaInputArg_ShortName", "AIA");
82 Возвращает InterfaceShortName
```

<a id="sym-343898"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IAttributeProvider.cpp, строка 9 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(IAttributeProvider) const
```

Границы Ctags · строки 9–16

```
14 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IAttributeProvider_Name", "AttributeProvider");
15 Возвращает InterfaceName
```

<a id="sym-343899"></a>

## UE::UAF::IAttributeProvider::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IAttributeProvider.cpp, строка 17 · function

```
const FText & UE::UAF::IAttributeProvider::GetDisplayShortName() const
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IAttributeProvider_ShortName", "ATP");
20 Возвращает InterfaceShortName
```

<a id="sym-343900"></a>

## UE::UAF::IAttributeProvider::GetOnExtractRootMotionAttribute

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IAttributeProvider.cpp, строка 24 · function

```
FOnExtractRootMotionAttribute UE::UAF::IAttributeProvider::GetOnExtractRootMotionAttribute(FExecutionContext & Context,const TTraitBinding<IAttributeProvider> & Binding) const
```

AST · строки 24–33

```
26 Объявляет — TTraitBinding<IAttributeProvider> SuperBinding;
27 Если (Binding.GetStackInterfaceSuper(SuperBinding))
29   Возвращает SuperBinding.GetOnExtractRootMotionAttribute(Context)
32 Возвращает FOnExtractRootMotionAttribute()
```

<a id="sym-343901"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IBlendStack.cpp, строка 9 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(IBlendStack) const
```

Границы Ctags · строки 9–16

```
14 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IBlendStack_Name", "Blend Stack");
15 Возвращает InterfaceName
```

<a id="sym-343902"></a>

## UE::UAF::IBlendStack::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IBlendStack.cpp, строка 17 · function

```
const FText & UE::UAF::IBlendStack::GetDisplayShortName() const
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IBlendStack_ShortName", "BST");
20 Возвращает InterfaceShortName
```

<a id="sym-343903"></a>

## UE::UAF::IBlendStack::PushGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IBlendStack.cpp, строка 24 · function

```
int32 UE::UAF::IBlendStack::PushGraph(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,IBlendStack::FGraphRequest && GraphRequest) const
```

AST · строки 24–32

```
26 Объявляет — TTraitBinding<IBlendStack> SuperBinding;
27 Если (Binding.GetStackInterfaceSuper(SuperBinding))
29   Возвращает SuperBinding.PushGraph(Context, MoveTemp(GraphRequest))
31 Возвращает INDEX_NONE
```

<a id="sym-343904"></a>

## UE::UAF::IBlendStack::GetActiveGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IBlendStack.cpp, строка 34 · function

```
int32 UE::UAF::IBlendStack::GetActiveGraph(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,IBlendStack::FGraphRequestPtr & OutGraphRequest) const
```

AST · строки 34–44

```
36 Объявляет — TTraitBinding<IBlendStack> SuperBinding;
37 Если (Binding.GetStackInterfaceSuper(SuperBinding))
39   Возвращает SuperBinding.GetActiveGraph(Context, OutGraphRequest)
42 Записывает в OutGraphRequest значение nullptr
43 Возвращает INDEX_NONE
```

<a id="sym-343905"></a>

## UE::UAF::IBlendStack::GetGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IBlendStack.cpp, строка 46 · function

```
IBlendStack::FGraphRequestPtr UE::UAF::IBlendStack::GetGraph(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,int32 InChildIndex) const
```

AST · строки 46–55

```
48 Объявляет — TTraitBinding<IBlendStack> SuperBinding;
49 Если (Binding.GetStackInterfaceSuper(SuperBinding))
51   Возвращает SuperBinding.GetGraph(Context, InChildIndex)
54 Возвращает nullptr
```

<a id="sym-343906"></a>

## UE::UAF::IBlendStack::GetGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IBlendStack.cpp, строка 57 · function

```
FAnimNextGraphInstance * UE::UAF::IBlendStack::GetGraphInstance(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,int32 InChildIndex) const
```

AST · строки 57–66

```
59 Объявляет — TTraitBinding<IBlendStack> SuperBinding;
60 Если (Binding.GetStackInterfaceSuper(SuperBinding))
62   Возвращает SuperBinding.GetGraphInstance(Context, InChildIndex)
65 Возвращает nullptr
```

<a id="sym-343907"></a>

## UE::UAF::IBlendStack::GetActiveGraphInstance

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IBlendStack.cpp, строка 68 · function

```
int32 UE::UAF::IBlendStack::GetActiveGraphInstance(FExecutionContext & Context,const TTraitBinding<IBlendStack> & Binding,FAnimNextGraphInstance * & OutGraphInstance) const
```

AST · строки 68–78

```
70 Объявляет — TTraitBinding<IBlendStack> SuperBinding;
71 Если (Binding.GetStackInterfaceSuper(SuperBinding))
73   Возвращает SuperBinding.GetActiveGraphInstance(Context, OutGraphInstance)
76 Записывает в OutGraphInstance значение nullptr
77 Возвращает INDEX_NONE
```

<a id="sym-343908"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IContinuousBlend.cpp, строка 9 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(IContinuousBlend) const
```

Границы Ctags · строки 9–16

```
14 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_ContinuousBlend_Name", "Continuous Blend");
15 Возвращает InterfaceName
```

<a id="sym-343909"></a>

## UE::UAF::IContinuousBlend::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IContinuousBlend.cpp, строка 17 · function

```
const FText & UE::UAF::IContinuousBlend::GetDisplayShortName() const
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_ContinuousBlend_ShortName", "CNB");
20 Возвращает InterfaceShortName
```

<a id="sym-343910"></a>

## UE::UAF::IContinuousBlend::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IContinuousBlend.cpp, строка 24 · function

```
float UE::UAF::IContinuousBlend::GetBlendWeight(const FExecutionContext & Context,const TTraitBinding<IContinuousBlend> & Binding,int32 ChildIndex) const
```

AST · строки 24–33

```
26 Объявляет — TTraitBinding<IContinuousBlend> SuperBinding;
27 Если (Binding.GetStackInterfaceSuper(SuperBinding))
29   Возвращает SuperBinding.GetBlendWeight(Context, ChildIndex)
32 Возвращает -1.0f
```

<a id="sym-343911"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IDiscreteBlend.cpp, строка 9 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(IDiscreteBlend) const
```

Границы Ctags · строки 9–16

```
14 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_DiscreteBlend_Name", "Discrete Blend");
15 Возвращает InterfaceName
```

<a id="sym-343912"></a>

## UE::UAF::IDiscreteBlend::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IDiscreteBlend.cpp, строка 17 · function

```
const FText & UE::UAF::IDiscreteBlend::GetDisplayShortName() const
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_DiscreteBlend_ShortName", "DSB");
20 Возвращает InterfaceShortName
```

<a id="sym-343913"></a>

## UE::UAF::IDiscreteBlend::GetBlendWeight

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IDiscreteBlend.cpp, строка 24 · function

```
float UE::UAF::IDiscreteBlend::GetBlendWeight(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 24–33

```
26 Объявляет — TTraitBinding<IDiscreteBlend> SuperBinding;
27 Если (Binding.GetStackInterfaceSuper(SuperBinding))
29   Возвращает SuperBinding.GetBlendWeight(Context, ChildIndex)
32 Возвращает -1.0f
```

<a id="sym-343914"></a>

## UE::UAF::IDiscreteBlend::GetBlendState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IDiscreteBlend.cpp, строка 35 · function

```
const FAlphaBlend * UE::UAF::IDiscreteBlend::GetBlendState(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 35–44

```
37 Объявляет — TTraitBinding<IDiscreteBlend> SuperBinding;
38 Если (Binding.GetStackInterfaceSuper(SuperBinding))
40   Возвращает SuperBinding.GetBlendState(Context, ChildIndex)
43 Возвращает nullptr
```

<a id="sym-343915"></a>

## UE::UAF::IDiscreteBlend::GetBlendDestinationChildIndex

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IDiscreteBlend.cpp, строка 46 · function

```
int32 UE::UAF::IDiscreteBlend::GetBlendDestinationChildIndex(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding) const
```

AST · строки 46–55

```
48 Объявляет — TTraitBinding<IDiscreteBlend> SuperBinding;
49 Если (Binding.GetStackInterfaceSuper(SuperBinding))
51   Возвращает SuperBinding.GetBlendDestinationChildIndex(Context)
54 Возвращает INDEX_NONE
```

<a id="sym-343916"></a>

## UE::UAF::IDiscreteBlend::OnBlendTransition

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IDiscreteBlend.cpp, строка 57 · function

```
void UE::UAF::IDiscreteBlend::OnBlendTransition(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 OldChildIndex,int32 NewChildIndex) const
```

AST · строки 57–64

```
59 Объявляет — TTraitBinding<IDiscreteBlend> SuperBinding;
60 Если (Binding.GetStackInterfaceSuper(SuperBinding))
62   Возвращает SuperBinding.OnBlendTransition(Context, OldChildIndex, NewChildIndex)
```

<a id="sym-343917"></a>

## UE::UAF::IDiscreteBlend::OnBlendInitiated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IDiscreteBlend.cpp, строка 66 · function

```
void UE::UAF::IDiscreteBlend::OnBlendInitiated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 66–73

```
68 Объявляет — TTraitBinding<IDiscreteBlend> SuperBinding;
69 Если (Binding.GetStackInterfaceSuper(SuperBinding))
71   Возвращает SuperBinding.OnBlendInitiated(Context, ChildIndex)
```

<a id="sym-343918"></a>

## UE::UAF::IDiscreteBlend::OnBlendTerminated

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IDiscreteBlend.cpp, строка 75 · function

```
void UE::UAF::IDiscreteBlend::OnBlendTerminated(FExecutionContext & Context,const TTraitBinding<IDiscreteBlend> & Binding,int32 ChildIndex) const
```

AST · строки 75–82

```
77 Объявляет — TTraitBinding<IDiscreteBlend> SuperBinding;
78 Если (Binding.GetStackInterfaceSuper(SuperBinding))
80   Возвращает SuperBinding.OnBlendTerminated(Context, ChildIndex)
```

<a id="sym-343919"></a>

## UE::UAF::FEvaluateTraversalContext::FEvaluateTraversalContext

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 28 · function

```
UE::UAF::FEvaluateTraversalContext::FEvaluateTraversalContext(FEvaluationProgram & InEvaluationProgram)
```

AST · строки 28–31

```
29 Инициализирует — : EvaluationProgram(InEvaluationProgram)
30 Пустое тело функции.
```

<a id="sym-343920"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 33 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(IEvaluate) const
```

Границы Ctags · строки 33–40

```
38 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_Evaluate_Name", "Evaluate");
39 Возвращает InterfaceName
```

<a id="sym-343921"></a>

## UE::UAF::IEvaluate::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 41 · function

```
const FText & UE::UAF::IEvaluate::GetDisplayShortName() const
```

Границы Ctags · строки 41–45

```
43 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_Evaluate_ShortName", "EVA");
44 Возвращает InterfaceShortName
```

<a id="sym-343922"></a>

## UE::UAF::IEvaluate::PreEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 48 · function

```
void UE::UAF::IEvaluate::PreEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 48–55

```
50 Объявляет — TTraitBinding<IEvaluate> SuperBinding;
51 Если (Binding.GetStackInterfaceSuper(SuperBinding))
53   Вызывает SuperBinding.PreEvaluate(Context)
```

<a id="sym-343923"></a>

## UE::UAF::IEvaluate::PostEvaluate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 57 · function

```
void UE::UAF::IEvaluate::PostEvaluate(FEvaluateTraversalContext & Context,const TTraitBinding<IEvaluate> & Binding) const
```

AST · строки 57–64

```
59 Объявляет — TTraitBinding<IEvaluate> SuperBinding;
60 Если (Binding.GetStackInterfaceSuper(SuperBinding))
62   Вызывает SuperBinding.PostEvaluate(Context)
```

<a id="sym-343924"></a>

## UE::UAF::FEvaluateGraphContext::GetBindingObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 66 · function

```
TWeakObjectPtr<const USkeletalMeshComponent> UE::UAF::FEvaluateGraphContext::GetBindingObject() const
```

AST · строки 66–74

```
69 Если (FAnimNextModuleInstance* SystemInstance = GraphInstance.GetModuleInstance())
71   Возвращает SystemInstance->GetOrAddComponent<FUAFSystemOutputComponent>().GetSkeletalMeshComponent()
73 Возвращает TWeakObjectPtr<const USkeletalMeshComponent>()
```

<a id="sym-343925"></a>

## UE::UAF::FEvaluateEntry::FEvaluateEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 108 · function

```
UE::UAF::FEvaluateEntry::FEvaluateEntry(const FWeakTraitPtr & InTraitPtr,EEvaluateStep InDesiredStep,FEvaluateEntry * InPrevStackEntry=nullptr)
```

AST · строки 108–113

```
109 Инициализирует — : TraitPtr(InTraitPtr) , DesiredStep(InDesiredStep) , PrevStackEntry(InPrevStackEntry)
112 Пустое тело функции.
```

<a id="sym-343926"></a>

## UE::UAF::EvaluateGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 116 · function

```
FEvaluationProgram UE::UAF::EvaluateGraph(const FEvaluateGraphContext & EvaluateGraphContext)
```

AST · строки 116–119

```
118 Возвращает EvaluateGraph(EvaluateGraphContext, EvaluateGraphContext.GetGraphInstance().GetGraphRootPtr())
```

<a id="sym-343927"></a>

## UE::UAF::EvaluateGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 121 · function

```
FEvaluationProgram UE::UAF::EvaluateGraph(const FEvaluateGraphContext & EvaluateGraphContext,const FWeakTraitPtr & GraphRootPtr)
```

AST · строки 121–244

```
123 Вызывает SCOPED_NAMED_EVENT(UAF_EvaluateGraph, FColor::Orange)
125 Объявляет — FEvaluationProgram EvaluationProgram;
127 Если (!GraphRootPtr.IsValid())
129   Возвращает EvaluationProgram
132 Объявляет — FMemStack& MemStack = FMemStack::Get();
133 Объявляет — FMemMark Mark(MemStack);
135 Объявляет — FChildrenArray Children;
137 Объявляет — FEvaluateTraversalContext TraversalContext(EvaluationProgram);
138 Вызывает TraversalContext.BindTo(GraphRootPtr)
141 Объявляет — FEvaluateEntry GraphRootEntry(GraphRootPtr, EEvaluateStep::PreEvaluate);
142 Объявляет — FEvaluateEntry* NodesPendingUpdateStackTop = &GraphRootEntry;
145 Объявляет — FEvaluateEntry* FreeEntryList = nullptr;
147 Объявляет — TTraitBinding<IHierarchy> HierarchyTrait;
150 Цикл с условием — while (NodesPendingUpdateStackTop != nullptr)
153   Объявляет — FEvaluateEntry* Entry = NodesPendingUpdateStackTop;
154   Объявляет — bool bIsEntryUsed = true;
156   Объявляет — const FWeakTraitPtr& EntryTraitPtr = Entry->TraitPtr;
158   Если (Entry->DesiredStep == EEvaluateStep::PreEvaluate)
161     Вызывает ensure(TraversalContext.GetStack(EntryTraitPtr, Entry->TraitStack))
163     Если (Entry->TraitStack.GetInterface(Entry->EvaluateTrait))
166       Вызывает Entry->EvaluateTrait.PreEvaluate(TraversalContext)
170       Записывает в Entry->DesiredStep значение EEvaluateStep::PostEvaluate
172     Иначе
175       Записывает в NodesPendingUpdateStackTop значение Entry->PrevStackEntry
176       Записывает в bIsEntryUsed значение false
179     Если (Entry->TraitStack.GetInterface(HierarchyTrait))
181       Вызывает IHierarchy::GetStackChildren(TraversalContext, Entry->TraitStack, Children)
184       Цикл — for (int32 ChildIndex = Children.Num() - 1; ChildIndex >= 0; --ChildIndex)
186         Объявляет — const FWeakTraitPtr& ChildPtr = Children[ChildIndex];
187         Если (!ChildPtr.IsValid())
189           Переходит к следующей итерации — continue;
194         Объявляет — FEvaluateEntry* ChildEntry;
195         Если (FreeEntryList != nullptr)
198           Записывает в ChildEntry значение FreeEntryList
199           Записывает в FreeEntryList значение ChildEntry->NextFreeEntry
201           Записывает в ChildEntry->TraitPtr значение ChildPtr
202           Записывает в ChildEntry->DesiredStep значение EEvaluateStep::PreEvaluate
203           Записывает в ChildEntry->PrevStackEntry значение NodesPendingUpdateStackTop
205         Иначе
208           Записывает в ChildEntry значение new(MemStack) FEvaluateEntry(ChildPtr, EEvaluateStep::PreEvaluate, NodesPendingUpdateStackTop)
211         Записывает в NodesPendingUpdateStackTop значение ChildEntry
215       Вызывает Children.Reset()
221   Иначе
224     Вызывает check(Entry->EvaluateTrait.IsValid())
225     Вызывает Entry->EvaluateTrait.PostEvaluate(TraversalContext)
228     Записывает в NodesPendingUpdateStackTop значение Entry->PrevStackEntry
229     Записывает в bIsEntryUsed значение false
235   Если (!bIsEntryUsed)
238     Записывает в Entry->NextFreeEntry значение FreeEntryList
239     Записывает в FreeEntryList значение Entry
243 Возвращает EvaluationProgram
```

<a id="sym-343928"></a>

## UE::UAF::EvaluateGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 246 · function

```
void UE::UAF::EvaluateGraph(const FEvaluateGraphContext & EvaluateGraphContext,FAnimNextGraphLODPose & OutputPose)
```

AST · строки 246–395

```
248 Объявляет — FAnimNextGraphInstance& GraphInstance = EvaluateGraphContext.GetGraphInstance();
249 Объявляет — const FReferencePose& RefPose = EvaluateGraphContext.GetRefPose();
250 Объявляет — const int32 GraphLODLevel = EvaluateGraphContext.GetGraphLODLevel();
252 Объявляет — const FEvaluationProgram EvaluationProgram = EvaluateGraph(EvaluateGraphContext);
254 Вызывает TRACE_UAF_EVALUATIONPROGRAM(EvaluationProgram, GraphInstance)
257 Вызывает SCOPED_NAMED_EVENT(UAF_EvaluatePose, FColor::Orange)
259 Объявляет — UAbstractSkeletonSetBinding* Binding = EvaluateGraphContext.GetSkeletonSetBinding();
260 Объявляет — FName SetName = EvaluateGraphContext.GetSkeletonSetName();
261 Объявляет — USkeletalMesh* SkeletalMesh = EvaluateGraphContext.GetSkeletalMesh();
263 Объявляет — FEvaluationVM EvaluationVM(EEvaluationFlags::All, RefPose, Binding, SkeletalMesh, SetName, GraphLODLevel);
264 Объявляет — bool bHasValidOutput = false;
266 Если (!EvaluationProgram.IsEmpty())
268   Вызывает EvaluationProgram.Execute(EvaluationVM)
270   Объявляет — TUniquePtr<FValueBundle> Collection;
271   Если (Private::GUseAbstractSkeletonRuntime && EvaluationVM.PopValue(ATTRIBUTE_STACK_NAME, Collection))
273     Объявляет — const FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFromTo<FBoneTransformAnimationAttribute>();
274     Если (!Collection->IsEmpty())
279       Объявляет — const FCompactPoseBoneIndex RootCompactPoseBoneIndex(0);
282       Цикл — for (auto It = Collection->GetBoundValueMaps().CreateIterator(); It; ++It)
284         Объявляет — const FBoundValueMap* Map = It.GetMap();
285         Объявляет — const FAttributeTypedSetPtr& TypedSet = Map->GetTypedSet();
287         Если (const TBoundValueMap<FBoneTransformAnimationAttribute>* BoneTransforms = Cast<FBoneTransformAnimationAttribute>(Map))
289           Объявляет — const int32 NumPoseLODBones = OutputPose.LODPose.GetNumBones();
291           Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumPoseLODBones; ++LODBoneIndex)
293             Объявляет — const int32 SkeletonBoneIndex = RefPose.GetSkeletonBoneIndexFromLODBoneIndex(LODBoneIndex);
294             Объявляет — const FAttributeBindingIndex BoneBindingIndex = FAttributeBindingIndex(FSkeletonPoseBoneIndex(SkeletonBoneIndex));
295             Вызывает check(BoneBindingIndex.IsValid())
297             Объявляет — const FAttributeSetIndex BoneSetIndex = TypedSet->GetIndex(BoneBindingIndex);
298             Если (BoneSetIndex.IsValid())
300               Записывает в OutputPose.LODPose.LocalTransformsView[LODBoneIndex] значение (*BoneTransforms)[BoneSetIndex].Value
302             Иначе
305               Записывает в OutputPose.LODPose.LocalTransformsView[LODBoneIndex] значение RefPose.GetRefPoseTransform(LODBoneIndex)
309         Иначе
309           Если (const TBoundValueMap<FFloatAnimationAttribute>* Floats = Cast<FFloatAnimationAttribute>(Map))
311             Объявляет — const auto GetNameFromIndex = [&TypedSet](int32 CurveIndex) { return TypedSet->GetName(FAttributeSetIndex(CurveIndex)); };
316             Объявляет — const auto GetValueFromIndex = [Floats](int32 CurveIndex) { return (*Floats)[FAttributeSetIndex(CurveIndex)].Value; };
322             Вызывает UE::Anim::FCurveUtils::BuildSorted(OutputPose.Curves, Floats->Num(), GetNameFromIndex, GetValueFromIndex)
324           Иначе
327             Объявляет — const UScriptStruct* ValueType = Map->GetValueType();
328             Объявляет — const int32 NumAttributes = Map->Num();
330             Цикл — for (FAttributeSetIndex SetIndex(0); SetIndex < NumAttributes; ++SetIndex)
332               Объявляет — const UE::Anim::FAttributeId AttributeId(TypedSet->GetName(SetIndex), RootCompactPoseBoneIndex);
334               Объявляет — uint8* AttributePtr = OutputPose.Attributes.FindOrAdd(ValueType, AttributeId);
336               Вызывает Map->GetValueWithGetter(SetIndex, [AttributePtr](UScriptStruct* ValueType_, const uint8* ValuePtr) { ValueType_->CopyScriptStruct(AttributePtr, ValuePtr); })
345       Цикл — for (auto It = Collection->GetUnboundValueMaps().CreateConstIterator(); It; ++It)
347         Объявляет — const FUnboundValueMap* Map = It.GetMap();
348         Объявляет — const UScriptStruct* ValueType = Map->GetValueType();
349         Объявляет — const int32 NumValues = Map->Num();
351         Цикл — for (int32 ValueIndex = 0; ValueIndex < NumValues; ++ValueIndex)
353           Объявляет — const UE::Anim::FAttributeId AttributeId(Map->GetName(ValueIndex), RootCompactPoseBoneIndex);
355           Объявляет — uint8* AttributePtr = OutputPose.Attributes.FindOrAdd(ValueType, AttributeId);
357           Вызывает Map->GetValueWithGetter(ValueIndex, [AttributePtr](UScriptStruct* ValueType_, const uint8* ValuePtr) { ValueType_->CopyScriptStruct(AttributePtr, ValuePtr); })
364     Иначе
367       Объявляет — FKeyframeState ReferenceKeyframe = EvaluationVM.MakeReferenceKeyframe(false);
368       Вызывает OutputPose.LODPose.CopyFrom(ReferenceKeyframe.Pose)
369       Вызывает OutputPose.Curves.CopyFrom(ReferenceKeyframe.Curves)
370       Вызывает OutputPose.Attributes.CopyFrom(ReferenceKeyframe.Attributes)
373     Записывает в bHasValidOutput значение true
376   Объявляет — TUniquePtr<FKeyframeState> EvaluatedKeyframe;
377   Если (!bHasValidOutput && EvaluationVM.PopValue(KEYFRAME_STACK_NAME, EvaluatedKeyframe))
379     Вызывает OutputPose.LODPose.CopyFrom(EvaluatedKeyframe->Pose)
380     Вызывает OutputPose.Curves.CopyFrom(EvaluatedKeyframe->Curves)
381     Вызывает OutputPose.Attributes.CopyFrom(EvaluatedKeyframe->Attributes)
382     Записывает в bHasValidOutput значение true
386 Если (!bHasValidOutput)
389   Объявляет — FKeyframeState ReferenceKeyframe = EvaluationVM.MakeReferenceKeyframe(false);
390   Вызывает OutputPose.LODPose.CopyFrom(ReferenceKeyframe.Pose)
391   Вызывает OutputPose.Curves.CopyFrom(ReferenceKeyframe.Curves)
392   Вызывает OutputPose.Attributes.CopyFrom(ReferenceKeyframe.Attributes)
```

<a id="sym-343929"></a>

## UE::UAF::EvaluateGraph::__anon4f48fd940202

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 312 · function

```
UE::UAF::EvaluateGraph::__anon4f48fd940202(int32 CurveIndex)
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [&TypedSet]
313 Возвращает TypedSet->GetName(FAttributeSetIndex(CurveIndex))
```

<a id="sym-343930"></a>

## UE::UAF::EvaluateGraph::__anon4f48fd940302

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 317 · function

```
UE::UAF::EvaluateGraph::__anon4f48fd940302(int32 CurveIndex)
```

Лямбда AST · строки 317–319

```
316 Захват лямбды — [Floats]
318 Возвращает (*Floats)[FAttributeSetIndex(CurveIndex)].Value
```

<a id="sym-343931"></a>

## UE::UAF::EvaluateGraph::__anon4f48fd940402

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 337 · function

```
UE::UAF::EvaluateGraph::__anon4f48fd940402(UScriptStruct* ValueType_, const uint8* ValuePtr)
```

Лямбда AST · строки 337–339

```
336 Захват лямбды — [AttributePtr]
338 Вызывает ValueType_->CopyScriptStruct(AttributePtr, ValuePtr)
```

<a id="sym-343932"></a>

## UE::UAF::EvaluateGraph::__anon4f48fd940502

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 358 · function

```
UE::UAF::EvaluateGraph::__anon4f48fd940502(UScriptStruct* ValueType_, const uint8* ValuePtr)
```

Лямбда AST · строки 358–360

```
357 Захват лямбды — [AttributePtr]
359 Вызывает ValueType_->CopyScriptStruct(AttributePtr, ValuePtr)
```

<a id="sym-343933"></a>

## UE::UAF::UseAbstractSkeletonRuntime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IEvaluate.cpp, строка 397 · function

```
bool UE::UAF::UseAbstractSkeletonRuntime()
```

AST · строки 397–400

```
399 Возвращает Private::GUseAbstractSkeletonRuntime
```

<a id="sym-343934"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IGarbageColllection.cpp, строка 10 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(IGarbageCollection) const
```

Границы Ctags · строки 10–17

```
15 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IGarbageCollection_Name", "Garbage Collection");
16 Возвращает InterfaceName
```

<a id="sym-343935"></a>

## UE::UAF::IGarbageCollection::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IGarbageColllection.cpp, строка 18 · function

```
const FText & UE::UAF::IGarbageCollection::GetDisplayShortName() const
```

Границы Ctags · строки 18–22

```
20 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IGarbageCollection_ShortName", "GC");
21 Возвращает InterfaceShortName
```

<a id="sym-343936"></a>

## UE::UAF::IGarbageCollection::AddReferencedObjects

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IGarbageColllection.cpp, строка 25 · function

```
void UE::UAF::IGarbageCollection::AddReferencedObjects(const FExecutionContext & Context,const TTraitBinding<IGarbageCollection> & Binding,FReferenceCollector & Collector) const
```

AST · строки 25–32

```
27 Объявляет — TTraitBinding<IGarbageCollection> SuperBinding;
28 Если (Binding.GetStackInterfaceSuper(SuperBinding))
30   Вызывает SuperBinding.AddReferencedObjects(Context, Collector)
```

<a id="sym-343937"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IGraphFactory.cpp, строка 14 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(IGraphFactory) const
```

Границы Ctags · строки 14–21

```
19 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IGraphFactory_Name", "Graph Factory");
20 Возвращает InterfaceName
```

<a id="sym-343938"></a>

## UE::UAF::IGraphFactory::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IGraphFactory.cpp, строка 22 · function

```
const FText & UE::UAF::IGraphFactory::GetDisplayShortName() const
```

Границы Ctags · строки 22–26

```
24 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IGraphFactory_ShortName", "GF");
25 Возвращает InterfaceShortName
```

<a id="sym-343939"></a>

## UE::UAF::IGraphFactory::GetFactoryParams

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IGraphFactory.cpp, строка 29 · function

```
void UE::UAF::IGraphFactory::GetFactoryParams(FExecutionContext & Context,const TTraitBinding<IGraphFactory> & Binding,FGraphAssetHandleConstView AssetHandle,FAnimNextFactoryParams & InOutParams) const
```

AST · строки 29–36

```
31 Объявляет — TTraitBinding<IGraphFactory> SuperBinding;
32 Если (Binding.GetStackInterfaceSuper(SuperBinding))
34   Вызывает SuperBinding.GetFactoryParams(Context, AssetHandle, InOutParams)
```

<a id="sym-343940"></a>

## UE::UAF::IGraphFactory::GetOrBuildGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IGraphFactory.cpp, строка 38 · function

```
const UUAFAnimGraph * UE::UAF::IGraphFactory::GetOrBuildGraph(FExecutionContext & Context,const FTraitBinding & Binding,FGraphAssetHandleConstView AssetHandle,FAnimNextFactoryParams & InOutParams)
```

AST · строки 38–68

```
40 Если (AssetHandle.IsValid() == false || AssetHandle.Get().Validate() == false)
42   Возвращает nullptr
45 Если (const FUAFGraphFactoryAsset_Graph* AnimationGraphAssetData = AssetHandle.GetPtr<FUAFGraphFactoryAsset_Graph>())
47   Возвращает AnimationGraphAssetData->AnimationGraph
52 Если (!InOutParams.IsValid())
55   Записывает в InOutParams значение FAnimGraphFactory::GetDefaultParamsForAsset(AssetHandle)
56   Вызывает FAnimGraphFactory::InitializeDefaultParamsForAsset(AssetHandle, InOutParams)
60 Объявляет — TTraitBinding<IGraphFactory> GraphBuilderBinding;
61 Если (Binding.GetStackInterface(GraphBuilderBinding))
63   Вызывает GraphBuilderBinding.GetFactoryParams(Context, AssetHandle, InOutParams)
66 Возвращает FAnimGraphFactory::BuildGraph(InOutParams.GetBuilder())
```

<a id="sym-343941"></a>

## UE::UAF::IGraphFactory::GetOrBuildGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IGraphFactory.cpp, строка 70 · function

```
const UUAFAnimGraph * UE::UAF::IGraphFactory::GetOrBuildGraph(FExecutionContext & Context,const FTraitBinding & Binding,const UObject * Asset,FAnimNextFactoryParams & InOutParams)
```

AST · строки 70–80

```
73 Объявляет — FGraphAssetHandle AssetHandle = FAssetDataFactory::CreateUAFAssetDataFromObject<FUAFGraphFactoryAsset>(Asset);
74 Если (AssetHandle.IsValid() == false)
76   Возвращает nullptr
79 Возвращает GetOrBuildGraph(Context, Binding, AssetHandle, InOutParams)
```

<a id="sym-343942"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IGroupSynchronization.cpp, строка 11 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(IGroupSynchronization) const
```

Границы Ctags · строки 11–18

```
16 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IGroupSynchronization_Name", "Group Synchronization");
17 Возвращает InterfaceName
```

<a id="sym-343943"></a>

## UE::UAF::IGroupSynchronization::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IGroupSynchronization.cpp, строка 19 · function

```
const FText & UE::UAF::IGroupSynchronization::GetDisplayShortName() const
```

Границы Ctags · строки 19–23

```
21 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IGroupSynchronization_ShortName", "GRS");
22 Возвращает InterfaceShortName
```

<a id="sym-343944"></a>

## UE::UAF::IGroupSynchronization::GetGroupParameters

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IGroupSynchronization.cpp, строка 26 · function

```
FSyncGroupParameters UE::UAF::IGroupSynchronization::GetGroupParameters(FExecutionContext & Context,const TTraitBinding<IGroupSynchronization> & Binding) const
```

AST · строки 26–35

```
28 Объявляет — TTraitBinding<IGroupSynchronization> SuperBinding;
29 Если (Binding.GetStackInterfaceSuper(SuperBinding))
31   Возвращает SuperBinding.GetGroupParameters(Context)
34 Возвращает FSyncGroupParameters()
```

<a id="sym-343945"></a>

## UE::UAF::IGroupSynchronization::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IGroupSynchronization.cpp, строка 37 · function

```
void UE::UAF::IGroupSynchronization::AdvanceBy(FExecutionContext & Context,const TTraitBinding<IGroupSynchronization> & Binding,float DeltaTime,bool bDispatchEvents) const
```

AST · строки 37–44

```
39 Объявляет — TTraitBinding<IGroupSynchronization> SuperBinding;
40 Если (Binding.GetStackInterfaceSuper(SuperBinding))
42   Вызывает SuperBinding.AdvanceBy(Context, DeltaTime, bDispatchEvents)
```

<a id="sym-343946"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IHierarchy.cpp, строка 9 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(IHierarchy) const
```

Границы Ctags · строки 9–16

```
14 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IHierarchy_Name", "Hierarchy");
15 Возвращает InterfaceName
```

<a id="sym-343947"></a>

## UE::UAF::IHierarchy::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IHierarchy.cpp, строка 17 · function

```
const FText & UE::UAF::IHierarchy::GetDisplayShortName() const
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IHierarchy_ShortName", "HIE");
20 Возвращает InterfaceShortName
```

<a id="sym-343948"></a>

## UE::UAF::IHierarchy::GetNumChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IHierarchy.cpp, строка 24 · function

```
uint32 UE::UAF::IHierarchy::GetNumChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 24–30

```
29 Возвращает 0
```

<a id="sym-343949"></a>

## UE::UAF::IHierarchy::GetChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IHierarchy.cpp, строка 32 · function

```
void UE::UAF::IHierarchy::GetChildren(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding,FChildrenArray & Children) const
```

AST · строки 32–37

```
33 Пустое тело функции.
```

<a id="sym-343950"></a>

## UE::UAF::IHierarchy::GetStackChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IHierarchy.cpp, строка 39 · function

```
void UE::UAF::IHierarchy::GetStackChildren(const FExecutionContext & Context,const FTraitStackBinding & Binding,FChildrenArray & Children)
```

AST · строки 39–58

```
41 Вызывает Children.Reset()
43 Если (!Binding.IsValid())
45   Завершает вызов без значения
48 Объявляет — TTraitBinding<IHierarchy> HierarchyTrait;
51 Вызывает Binding.GetInterface(HierarchyTrait)
52 Цикл с условием — while (HierarchyTrait.IsValid())
54   Вызывает HierarchyTrait.GetChildren(Context, Children)
56   Вызывает Binding.GetInterfaceSuper(HierarchyTrait, HierarchyTrait)
```

<a id="sym-343951"></a>

## UE::UAF::IHierarchy::GetNumStackChildren

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IHierarchy.cpp, строка 60 · function

```
uint32 UE::UAF::IHierarchy::GetNumStackChildren(const FExecutionContext & Context,const FTraitStackBinding & Binding)
```

AST · строки 60–80

```
62 Если (!Binding.IsValid())
64   Возвращает 0
67 Объявляет — TTraitBinding<IHierarchy> HierarchyTrait;
68 Объявляет — uint32 NumChildren = 0;
71 Вызывает Binding.GetInterface(HierarchyTrait)
72 Цикл с условием — while (HierarchyTrait.IsValid())
74   Обновляет NumChildren операцией += с HierarchyTrait.GetNumChildren(Context)
76   Вызывает Binding.GetInterfaceSuper(HierarchyTrait, HierarchyTrait)
79 Возвращает NumChildren
```

<a id="sym-343952"></a>

## UE::UAF::IHierarchy::GetStackForwardingChild

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IHierarchy.cpp, строка 82 · function

```
FWeakTraitPtr UE::UAF::IHierarchy::GetStackForwardingChild(const FExecutionContext & Context,const TTraitBinding<IHierarchy> & Binding) const
```

AST · строки 82–93

```
85 Объявляет — FChildrenArray Children;
86 Вызывает GetChildren(Context, Binding, Children)
88 Если (Children.Num() == 1 && Children[0].IsValid())
90   Возвращает Children[0]
92 Возвращает FWeakTraitPtr()
```

<a id="sym-343953"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IInertializerBlend.cpp, строка 9 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(IInertializerBlend) const
```

Границы Ctags · строки 9–16

```
14 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IInertializerBlend_Name", "Inertializer Blend");
15 Возвращает InterfaceName
```

<a id="sym-343954"></a>

## UE::UAF::IInertializerBlend::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IInertializerBlend.cpp, строка 17 · function

```
const FText & UE::UAF::IInertializerBlend::GetDisplayShortName() const
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IInertializerBlend_ShortName", "IB");
20 Возвращает InterfaceShortName
```

<a id="sym-343955"></a>

## UE::UAF::IInertializerBlend::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IInertializerBlend.cpp, строка 24 · function

```
float UE::UAF::IInertializerBlend::GetBlendTime(FExecutionContext & Context,const TTraitBinding<IInertializerBlend> & Binding,int32 ChildIndex) const
```

AST · строки 24–33

```
26 Объявляет — TTraitBinding<IInertializerBlend> SuperBinding;
27 Если (Binding.GetStackInterfaceSuper(SuperBinding))
29   Возвращает SuperBinding.GetBlendTime(Context, ChildIndex)
32 Возвращает 0.0f
```

<a id="sym-343956"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/INotifySource.cpp, строка 9 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(INotifySource) const
```

Границы Ctags · строки 9–16

```
14 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_INotifySource_Name", "Notify Source");
15 Возвращает InterfaceName
```

<a id="sym-343957"></a>

## UE::UAF::INotifySource::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/INotifySource.cpp, строка 17 · function

```
const FText & UE::UAF::INotifySource::GetDisplayShortName() const
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_INotifySource_ShortName", "NOT");
20 Возвращает InterfaceShortName
```

<a id="sym-343958"></a>

## UE::UAF::INotifySource::GetNotifies

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/INotifySource.cpp, строка 24 · function

```
void UE::UAF::INotifySource::GetNotifies(FExecutionContext & Context,const TTraitBinding<INotifySource> & Binding,float StartPosition,float Duration,bool bLooping,TArray<FAnimNotifyEventReference> & OutNotifies) const
```

AST · строки 24–31

```
26 Объявляет — TTraitBinding<INotifySource> SuperBinding;
27 Если (Binding.GetStackInterfaceSuper(SuperBinding))
29   Возвращает SuperBinding.GetNotifies(Context, StartPosition, Duration, bLooping, OutNotifies)
```

<a id="sym-343959"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ISmoothBlend.cpp, строка 9 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(ISmoothBlend) const
```

Границы Ctags · строки 9–16

```
14 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_ISmoothBlend_Name", "Smooth Blend");
15 Возвращает InterfaceName
```

<a id="sym-343960"></a>

## UE::UAF::ISmoothBlend::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ISmoothBlend.cpp, строка 17 · function

```
const FText & UE::UAF::ISmoothBlend::GetDisplayShortName() const
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_ISmoothBlend_ShortName", "SMB");
20 Возвращает InterfaceShortName
```

<a id="sym-343961"></a>

## UE::UAF::ISmoothBlend::GetBlendTime

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ISmoothBlend.cpp, строка 24 · function

```
float UE::UAF::ISmoothBlend::GetBlendTime(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

AST · строки 24–33

```
26 Объявляет — TTraitBinding<ISmoothBlend> SuperBinding;
27 Если (Binding.GetStackInterfaceSuper(SuperBinding))
29   Возвращает SuperBinding.GetBlendTime(Context, ChildIndex)
32 Возвращает 0.0f
```

<a id="sym-343962"></a>

## UE::UAF::ISmoothBlend::GetBlendType

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ISmoothBlend.cpp, строка 35 · function

```
EAlphaBlendOption UE::UAF::ISmoothBlend::GetBlendType(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

AST · строки 35–44

```
37 Объявляет — TTraitBinding<ISmoothBlend> SuperBinding;
38 Если (Binding.GetStackInterfaceSuper(SuperBinding))
40   Возвращает SuperBinding.GetBlendType(Context, ChildIndex)
43 Возвращает EAlphaBlendOption::Linear
```

<a id="sym-343963"></a>

## UE::UAF::ISmoothBlend::GetCustomBlendCurve

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ISmoothBlend.cpp, строка 46 · function

```
UCurveFloat * UE::UAF::ISmoothBlend::GetCustomBlendCurve(FExecutionContext & Context,const TTraitBinding<ISmoothBlend> & Binding,int32 ChildIndex) const
```

AST · строки 46–55

```
48 Объявляет — TTraitBinding<ISmoothBlend> SuperBinding;
49 Если (Binding.GetStackInterfaceSuper(SuperBinding))
51   Возвращает SuperBinding.GetCustomBlendCurve(Context, ChildIndex)
54 Возвращает nullptr
```

<a id="sym-343964"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ISmoothBlendPerBone.cpp, строка 9 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(ISmoothBlendPerBone) const
```

Границы Ctags · строки 9–16

```
14 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_ISmoothBlendPerBone_Name", "Smooth Blend Per Bone");
15 Возвращает InterfaceName
```

<a id="sym-343965"></a>

## UE::UAF::ISmoothBlendPerBone::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ISmoothBlendPerBone.cpp, строка 17 · function

```
const FText & UE::UAF::ISmoothBlendPerBone::GetDisplayShortName() const
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_ISmoothBlendPerBone_ShortName", "SMBPB");
20 Возвращает InterfaceShortName
```

<a id="sym-343966"></a>

## UE::UAF::ISmoothBlendPerBone::GetBlendProfile

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ISmoothBlendPerBone.cpp, строка 24 · function

```
const UUAFBlendProfile * UE::UAF::ISmoothBlendPerBone::GetBlendProfile(FExecutionContext & Context,const TTraitBinding<ISmoothBlendPerBone> & Binding,int32 ChildIndex) const
```

AST · строки 24–33

```
26 Объявляет — TTraitBinding<ISmoothBlendPerBone> SuperBinding;
27 Если (Binding.GetStackInterfaceSuper(SuperBinding))
29   Возвращает SuperBinding.GetBlendProfile(Context, ChildIndex)
32 Возвращает nullptr
```

<a id="sym-343967"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ITimeline.cpp, строка 9 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(ITimeline) const
```

Границы Ctags · строки 9–16

```
14 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_ITimeline_Name", "Timeline");
15 Возвращает InterfaceName
```

<a id="sym-343968"></a>

## UE::UAF::ITimeline::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ITimeline.cpp, строка 17 · function

```
const FText & UE::UAF::ITimeline::GetDisplayShortName() const
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_ITimeline_ShortName", "TIM");
20 Возвращает InterfaceShortName
```

<a id="sym-343969"></a>

## UE::UAF::ITimeline::GetSyncMarkers

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ITimeline.cpp, строка 24 · function

```
void UE::UAF::ITimeline::GetSyncMarkers(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineSyncMarkerArray & OutSyncMarkers) const
```

AST · строки 24–31

```
26 Объявляет — TTraitBinding<ITimeline> SuperBinding;
27 Если (Binding.GetStackInterfaceSuper(SuperBinding))
29   Возвращает SuperBinding.GetSyncMarkers(Context, OutSyncMarkers)
```

<a id="sym-343970"></a>

## UE::UAF::ITimeline::GetState

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ITimeline.cpp, строка 33 · function

```
bool UE::UAF::ITimeline::GetState(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineState & OutTimelineState) const
```

AST · строки 33–42

```
35 Объявляет — TTraitBinding<ITimeline> SuperBinding;
36 Если (Binding.GetStackInterfaceSuper(SuperBinding))
38   Возвращает SuperBinding.GetState(Context, OutTimelineState)
41 Возвращает false
```

<a id="sym-343971"></a>

## UE::UAF::ITimeline::GetDelta

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ITimeline.cpp, строка 44 · function

```
bool UE::UAF::ITimeline::GetDelta(const FExecutionContext & Context,const TTraitBinding<ITimeline> & Binding,FTimelineDelta & OutTimelineDelta) const
```

AST · строки 44–53

```
46 Объявляет — TTraitBinding<ITimeline> SuperBinding;
47 Если (Binding.GetStackInterfaceSuper(SuperBinding))
49   Возвращает SuperBinding.GetDelta(Context, OutTimelineDelta)
52 Возвращает false
```

<a id="sym-343972"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ITimelinePlayer.cpp, строка 9 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(ITimelinePlayer) const
```

Границы Ctags · строки 9–16

```
14 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_ITimelinePlayer_Name", "Timeline Player");
15 Возвращает InterfaceName
```

<a id="sym-343973"></a>

## UE::UAF::ITimelinePlayer::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ITimelinePlayer.cpp, строка 17 · function

```
const FText & UE::UAF::ITimelinePlayer::GetDisplayShortName() const
```

Границы Ctags · строки 17–21

```
19 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_ITimelinePlayer_ShortName", "TIM");
20 Возвращает InterfaceShortName
```

<a id="sym-343974"></a>

## UE::UAF::ITimelinePlayer::AdvanceBy

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/ITimelinePlayer.cpp, строка 24 · function

```
void UE::UAF::ITimelinePlayer::AdvanceBy(FExecutionContext & Context,const TTraitBinding<ITimelinePlayer> & Binding,float DeltaTime,bool bDispatchEvents) const
```

AST · строки 24–31

```
26 Объявляет — TTraitBinding<ITimelinePlayer> SuperBinding;
27 Если (Binding.GetStackInterfaceSuper(SuperBinding))
29   Вызывает SuperBinding.AdvanceBy(Context, DeltaTime, bDispatchEvents)
```

<a id="sym-343975"></a>

## UE::UAF::Private::FUpdateEntry::FUpdateEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 81 · function

```
UE::UAF::Private::FUpdateEntry::FUpdateEntry(const FWeakTraitPtr & InTraitPtr,const FTraitUpdateState InTraitState)
```

AST · строки 81–85

```
82 Инициализирует — : TraitState(InTraitState) , TraitPtr(InTraitPtr)
84 Пустое тело функции.
```

<a id="sym-343976"></a>

## UE::UAF::Private::FUpdateEventBookkeepingEntry::FUpdateEventBookkeepingEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 117 · function

```
UE::UAF::Private::FUpdateEventBookkeepingEntry::FUpdateEventBookkeepingEntry(FUpdateEventBookkeepingAction InAction,FAnimNextTraitEventPtr InEvent)
```

AST · строки 117–121

```
118 Инициализирует — : Event(InEvent) , Action(InAction)
120 Пустое тело функции.
```

<a id="sym-343977"></a>

## UE::UAF::Private::QueueBookkeepingEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 125 · function

```
void UE::UAF::Private::QueueBookkeepingEntry(FUpdateEventBookkeepingList & BookkeepingList,FUpdateEventBookkeepingEntry * BookkeepingEntry)
```

AST · строки 125–143

```
128 Записывает в BookkeepingEntry->PrevEntry значение BookkeepingList.EventBookkeepingTail
130 Если (BookkeepingList.EventBookkeepingHead == nullptr)
133   Записывает в BookkeepingList.EventBookkeepingHead значение BookkeepingEntry
135 Иначе
138   Записывает в BookkeepingList.EventBookkeepingTail->NextEntry значение BookkeepingEntry
142 Записывает в BookkeepingList.EventBookkeepingTail значение BookkeepingEntry
```

<a id="sym-343978"></a>

## UE::UAF::Private::RaiseTraitEvents

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 146 · function

```
void UE::UAF::Private::RaiseTraitEvents(FUpdateTraversalContext & Context,Private::FUpdateEntry * UpdateEntry,const UE::UAF::FTraitEventList & EventList)
```

Передаёт управление UE::UAF::RaiseTraitEvents с аргументами Context, UpdateEntry->TraitStack, EventList. Сам вызов записан как отдельная инструкция.

AST · строки 146–174

```
173 Вызывает UE::UAF::RaiseTraitEvents(Context, UpdateEntry->TraitStack, EventList)
```

<a id="sym-343979"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 177 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(IUpdate) const
```

Границы Ctags · строки 177–184

```
182 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IUpdate_Name", "Update");
183 Возвращает InterfaceName
```

<a id="sym-343980"></a>

## UE::UAF::IUpdate::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 185 · function

```
const FText & UE::UAF::IUpdate::GetDisplayShortName() const
```

Границы Ctags · строки 185–189

```
187 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IUpdate_ShortName", "UPD");
188 Возвращает InterfaceShortName
```

<a id="sym-343981"></a>

## UE::UAF::IUpdate::OnBecomeRelevant

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 192 · function

```
void UE::UAF::IUpdate::OnBecomeRelevant(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 192–199

```
194 Объявляет — TTraitBinding<IUpdate> SuperBinding;
195 Если (Binding.GetStackInterfaceSuper(SuperBinding))
197   Вызывает SuperBinding.OnBecomeRelevant(Context, TraitState)
```

<a id="sym-343982"></a>

## UE::UAF::IUpdate::PreUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 201 · function

```
void UE::UAF::IUpdate::PreUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 201–208

```
203 Объявляет — TTraitBinding<IUpdate> SuperBinding;
204 Если (Binding.GetStackInterfaceSuper(SuperBinding))
206   Вызывает SuperBinding.PreUpdate(Context, TraitState)
```

<a id="sym-343983"></a>

## UE::UAF::IUpdate::PostUpdate

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 210 · function

```
void UE::UAF::IUpdate::PostUpdate(FUpdateTraversalContext & Context,const TTraitBinding<IUpdate> & Binding,const FTraitUpdateState & TraitState) const
```

AST · строки 210–217

```
212 Объявляет — TTraitBinding<IUpdate> SuperBinding;
213 Если (Binding.GetStackInterfaceSuper(SuperBinding))
215   Вызывает SuperBinding.PostUpdate(Context, TraitState)
```

<a id="sym-343984"></a>

## UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 219 · function

```
UE::UAF::AUTO_REGISTER_ANIM_TRAIT_INTERFACE(IUpdateTraversal) const
```

Границы Ctags · строки 219–226

```
224 Объявляет — static FText InterfaceName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IUpdateTraversal_Name", "Update Traversal");
225 Возвращает InterfaceName
```

<a id="sym-343985"></a>

## UE::UAF::IUpdateTraversal::GetDisplayShortName

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 227 · function

```
const FText & UE::UAF::IUpdateTraversal::GetDisplayShortName() const
```

Границы Ctags · строки 227–231

```
229 Объявляет — static FText InterfaceShortName = NSLOCTEXT("TraitInterfaces", "TraitInterface_IUpdateTraversal_ShortName", "TRA");
230 Возвращает InterfaceShortName
```

<a id="sym-343986"></a>

## UE::UAF::IUpdateTraversal::QueueChildrenForTraversal

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 234 · function

```
void UE::UAF::IUpdateTraversal::QueueChildrenForTraversal(FUpdateTraversalContext & Context,const TTraitBinding<IUpdateTraversal> & Binding,const FTraitUpdateState & TraitState,FUpdateTraversalQueue & TraversalQueue) const
```

AST · строки 234–239

```
235 Пустое тело функции.
```

<a id="sym-343987"></a>

## UE::UAF::FUpdateGraphContext::GetBindingObject

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 241 · function

```
TWeakObjectPtr<const USkeletalMeshComponent> UE::UAF::FUpdateGraphContext::GetBindingObject() const
```

AST · строки 241–249

```
244 Если (FAnimNextModuleInstance* SystemInstance = GraphInstance.GetModuleInstance())
246   Возвращает SystemInstance->GetOrAddComponent<FUAFSystemOutputComponent>().GetSkeletalMeshComponent()
248 Возвращает TWeakObjectPtr<const USkeletalMeshComponent>()
```

<a id="sym-343988"></a>

## UE::UAF::FUpdateTraversalContext::RaiseInputTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 254 · function

```
void UE::UAF::FUpdateTraversalContext::RaiseInputTraitEvent(FAnimNextTraitEventPtr Event)
```

AST · строки 254–276

```
256 Если (!Event || !Event->IsValid())
258   Завершает вызов без значения
261 Если (!ensureMsgf(ExecutingEntry == nullptr || !ExecutingEntry->bHasPreUpdated, TEXT("Input trait events can only be raised before a trait stack pre-updates")))
263   Завершает вызов без значения
266 Если (ExecutingEntry != nullptr)
270   Объявляет — Private::FUpdateEventBookkeepingEntry* BookkeepingEntry = GetNewBookkeepingEntry(Private::FUpdateEventBookkeepingAction::Consume, Event);
272   Вызывает Private::QueueBookkeepingEntry(ExecutingEntry->EventBookkeepingList, BookkeepingEntry)
275 Вызывает InputEventList->Push(MoveTemp(Event))
```

<a id="sym-343989"></a>

## UE::UAF::FUpdateTraversalContext::RaiseOutputTraitEvent

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 278 · function

```
void UE::UAF::FUpdateTraversalContext::RaiseOutputTraitEvent(FAnimNextTraitEventPtr Event)
```

AST · строки 278–304

```
280 Если (!Event || !Event->IsValid())
282   Завершает вызов без значения
285 Вызывает ensureMsgf(Event->IsTransient(), TEXT("Output trait events must have transient duration"))
287 Если (ExecutingEntry != nullptr && ExecutingEntry->ParentEntry != nullptr)
293   Объявляет — Private::FUpdateEventBookkeepingEntry* BookkeepingEntry = GetNewBookkeepingEntry(Private::FUpdateEventBookkeepingAction::PushOutput, Event);
295   Объявляет — Private::FUpdateEventBookkeepingList* BookkeepingList = ExecutingEntry->ParentEntry != nullptr ? &ExecutingEntry->ParentEntry->EventBookkeepingList : RootParentBookkeepingEntryList;
296   Вызывает Private::QueueBookkeepingEntry(*BookkeepingList, BookkeepingEntry)
298 Иначе
302   Вызывает OutputEventList->Push(MoveTemp(Event))
```

<a id="sym-343990"></a>

## UE::UAF::FUpdateTraversalContext::ExecuteBookkeepingActions

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 306 · function

```
void UE::UAF::FUpdateTraversalContext::ExecuteBookkeepingActions(Private::FUpdateEventBookkeepingList & BookkeepingList)
```

AST · строки 306–341

```
308 Если (BookkeepingList.EventBookkeepingHead == nullptr)
310   Завершает вызов без значения
314 Объявляет — Private::FUpdateEventBookkeepingEntry* BookkeepingEntry = BookkeepingList.EventBookkeepingHead;
315 Цикл с условием — while (BookkeepingEntry != nullptr)
317   Выбор ветви — switch (BookkeepingEntry->Action)
319     Ветка Private::FUpdateEventBookkeepingAction::PushOutput
320       Вызывает OutputEventList->Push(MoveTemp(BookkeepingEntry->Event))
321       Выходит из ближайшего цикла или switch — break;
322     Ветка Private::FUpdateEventBookkeepingAction::Consume
323       Вызывает BookkeepingEntry->Event->MarkConsumed()
324       Выходит из ближайшего цикла или switch — break;
328   Вызывает BookkeepingEntry->Event.Reset()
330   Объявляет — Private::FUpdateEventBookkeepingEntry* NextEntry = BookkeepingEntry->NextEntry;
333   Вызывает PushFreeBookkeepingEntry(BookkeepingEntry)
336   Записывает в BookkeepingEntry значение NextEntry
340 Записывает в BookkeepingList.EventBookkeepingHead значение BookkeepingList.EventBookkeepingTail = nullptr
```

<a id="sym-343991"></a>

## UE::UAF::FUpdateTraversalContext::PushQueuedUpdateEntries

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 343 · function

```
void UE::UAF::FUpdateTraversalContext::PushQueuedUpdateEntries(FUpdateTraversalQueue & TraversalQueue,Private::FUpdateEntry * ParentEntry)
```

AST · строки 343–357

```
347 Цикл с условием — while (Private::FUpdateEntry* Entry = TraversalQueue.QueuedUpdateStackHead)
350   Записывает в TraversalQueue.QueuedUpdateStackHead значение Entry->PrevQueuedUpdateStackEntry
352   Записывает в Entry->ParentEntry значение ParentEntry
355   Вызывает PushUpdateEntry(Entry)
```

<a id="sym-343992"></a>

## UE::UAF::FUpdateTraversalContext::PushUpdateEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 359 · function

```
void UE::UAF::FUpdateTraversalContext::PushUpdateEntry(Private::FUpdateEntry * Entry)
```

AST · строки 359–363

```
361 Записывает в Entry->PrevUpdateStackEntry значение UpdateStackHead
362 Записывает в UpdateStackHead значение Entry
```

<a id="sym-343993"></a>

## UE::UAF::FUpdateTraversalContext::PopUpdateEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 365 · function

```
Private::FUpdateEntry * UE::UAF::FUpdateTraversalContext::PopUpdateEntry()
```

AST · строки 365–375

```
367 Объявляет — Private::FUpdateEntry* ChildEntry = UpdateStackHead;
368 Если (ChildEntry != nullptr)
371   Записывает в UpdateStackHead значение ChildEntry->PrevUpdateStackEntry
374 Возвращает ChildEntry
```

<a id="sym-343994"></a>

## UE::UAF::FUpdateTraversalContext::PushFreeEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 377 · function

```
void UE::UAF::FUpdateTraversalContext::PushFreeEntry(Private::FUpdateEntry * Entry)
```

AST · строки 377–381

```
379 Записывает в Entry->NextFreeEntry значение FreeEntryStackHead
380 Записывает в FreeEntryStackHead значение Entry
```

<a id="sym-343995"></a>

## UE::UAF::FUpdateTraversalContext::GetNewEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 383 · function

```
Private::FUpdateEntry * UE::UAF::FUpdateTraversalContext::GetNewEntry(const FWeakTraitPtr & TraitPtr,const FTraitUpdateState & TraitState)
```

AST · строки 383–406

```
385 Объявляет — Private::FUpdateEntry* FreeEntry = FreeEntryStackHead;
386 Если (FreeEntry != nullptr)
389   Записывает в FreeEntryStackHead значение FreeEntry->NextFreeEntry
392   Записывает в FreeEntry->TraitState значение TraitState
393   Записывает в FreeEntry->TraitPtr значение TraitPtr
394   Записывает в FreeEntry->bHasPreUpdated значение false
395   Записывает в FreeEntry->ParentEntry значение nullptr
396   Записывает в FreeEntry->EventBookkeepingList значение Private::FUpdateEventBookkeepingList()
397   Записывает в FreeEntry->NextFreeEntry значение nullptr
399 Иначе
402   Записывает в FreeEntry значение new(MemStack) Private::FUpdateEntry(TraitPtr, TraitState)
405 Возвращает FreeEntry
```

<a id="sym-343996"></a>

## UE::UAF::FUpdateTraversalContext::GetNewBookkeepingEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 408 · function

```
Private::FUpdateEventBookkeepingEntry * UE::UAF::FUpdateTraversalContext::GetNewBookkeepingEntry(Private::FUpdateEventBookkeepingAction Action,FAnimNextTraitEventPtr Event)
```

AST · строки 408–428

```
410 Объявляет — Private::FUpdateEventBookkeepingEntry* FreeEntry = FreeBookkeepingEntryStackHead;
411 Если (FreeEntry != nullptr)
414   Записывает в FreeBookkeepingEntryStackHead значение FreeEntry->NextEntry
417   Записывает в FreeEntry->Event значение Event
418   Записывает в FreeEntry->Action значение Action
419   Записывает в FreeEntry->NextEntry значение nullptr
421 Иначе
424   Записывает в FreeEntry значение new(MemStack) Private::FUpdateEventBookkeepingEntry(Action, Event)
427 Возвращает FreeEntry
```

<a id="sym-343997"></a>

## UE::UAF::FUpdateTraversalContext::PushFreeBookkeepingEntry

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 430 · function

```
void UE::UAF::FUpdateTraversalContext::PushFreeBookkeepingEntry(Private::FUpdateEventBookkeepingEntry * Entry)
```

AST · строки 430–436

```
432 Записывает в Entry->NextEntry значение FreeBookkeepingEntryStackHead
433 Записывает в Entry->PrevEntry значение nullptr
435 Записывает в FreeBookkeepingEntryStackHead значение Entry
```

<a id="sym-343998"></a>

## UE::UAF::FUpdateTraversalQueue::FUpdateTraversalQueue

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 438 · function

```
UE::UAF::FUpdateTraversalQueue::FUpdateTraversalQueue(FUpdateTraversalContext & InTraversalContext)
```

AST · строки 438–441

```
439 Инициализирует — : TraversalContext(InTraversalContext)
440 Пустое тело функции.
```

<a id="sym-343999"></a>

## UE::UAF::FUpdateTraversalQueue::Push

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 443 · function

```
void UE::UAF::FUpdateTraversalQueue::Push(const FWeakTraitPtr & ChildPtr,const FTraitUpdateState & ChildTraitState)
```

AST · строки 443–461

```
445 Если (!ChildPtr.IsValid())
447   Завершает вызов без значения
450 Объявляет — Private::FUpdateEntry* ChildEntry = TraversalContext.GetNewEntry(ChildPtr, ChildTraitState);
459 Записывает в ChildEntry->PrevQueuedUpdateStackEntry значение QueuedUpdateStackHead
460 Записывает в QueuedUpdateStackHead значение ChildEntry
```

<a id="sym-344000"></a>

## UE::UAF::UpdateGraph

Plugins/Experimental/UAF/UAFAnimGraph/Source/UAFAnimGraph/Private/TraitInterfaces/IUpdate.cpp, строка 503 · function

```
void UE::UAF::UpdateGraph(FUpdateGraphContext & UpdateGraphContext)
```

AST · строки 503–705

```
505 Вызывает SCOPED_NAMED_EVENT(UAF_UpdateGraph, FColor::Orange)
507 Объявляет — FAnimNextGraphInstance& GraphInstance = UpdateGraphContext.GetGraphInstance();
509 Если (!GraphInstance.IsValid())
511   Завершает вызов без значения
514 Если (!ensure(GraphInstance.IsRoot()))
516   Завершает вызов без значения
519 Объявляет — FTraitEventList& InputEventList = UpdateGraphContext.GetInputEventList();
520 Объявляет — FTraitEventList& OutputEventList = UpdateGraphContext.GetOutputEventList();
521 Объявляет — const float DeltaTime = UpdateGraphContext.GetDeltaTime();
523 Объявляет — FUpdateTraversalContext TraversalContext;
524 Записывает в TraversalContext.InputEventList значение &InputEventList
525 Записывает в TraversalContext.OutputEventList значение &OutputEventList
527 Объявляет — FMemStack& MemStack = TraversalContext.GetMemStack();
528 Объявляет — FMemMark Mark(MemStack);
530 Объявляет — FChildrenArray Children;
531 Объявляет — TTraitBinding<IHierarchy> HierarchyTrait;
532 Объявляет — TTraitBinding<IUpdateTraversal> UpdateTraversalTrait;
533 Объявляет — FTraitBinding TraitBinding;
535 Объявляет — FUpdateTraversalQueue TraversalQueue(TraversalContext);
537 Объявляет — Private::FUpdateEventBookkeepingList RootParentBookkeepingEntryList;
538 Записывает в TraversalContext.RootParentBookkeepingEntryList значение &RootParentBookkeepingEntryList
540 Объявляет — const FTraitUpdateState RootState = FTraitUpdateState(DeltaTime) .AsNewlyRelevant(!GraphInstance.HasUpdated());
545 Вызывает GraphInstance.MarkAsUpdated()
548 Вызывает TraversalContext.BindTo(GraphInstance)
549 Вызывает TraversalContext.ForEachComponent([&TraversalContext](FUAFGraphInstanceComponent& InComponent) { RaiseTraitEvents(TraversalContext, InComponent, *TraversalContext.InputEventList); InComponent.PreUpdate(TraversalContext); return true; })
558 Объявляет — Private::FUpdateEntry RootEntry(GraphInstance.GetGraphRootPtr(), RootState);
559 Вызывает TraversalContext.PushUpdateEntry(&RootEntry)
561 Ветка препроцессора — #if DO_UAF_GRAPH_LOOPGUARD
562   Объявляет — int32 ActiveUpdateLoopCount = 0;
564 Цикл с условием — while (Private::FUpdateEntry* Entry = TraversalContext.PopUpdateEntry())
566   Записывает в TraversalContext.ExecutingEntry значение Entry
568   Объявляет — const FWeakTraitPtr& EntryTraitPtr = Entry->TraitPtr;
570   Если (!Entry->bHasPreUpdated)
575     Вызывает ensure(TraversalContext.GetStack(EntryTraitPtr, Entry->TraitStack))
582     Объявляет — const bool bIsFrozen = Entry->TraitState.IsBlendingOut();
583     Объявляет — const bool bJustBecameRelevant = Entry->TraitState.IsNewlyRelevant();
584     Вызывает Entry->TraitStack.SnapshotLatentProperties(DeltaTime, bIsFrozen, bJustBecameRelevant)
586     Объявляет — const bool bImplementsIUpdate = Entry->TraitStack.GetInterface(Entry->UpdateTrait);
589     Если (bImplementsIUpdate && Entry->TraitState.IsNewlyRelevant())
591       Вызывает Entry->UpdateTrait.OnBecomeRelevant(TraversalContext, Entry->TraitState)
595     Вызывает Private::RaiseTraitEvents(TraversalContext, Entry, *TraversalContext.InputEventList)
598     Если (bImplementsIUpdate)
600       Вызывает Entry->UpdateTrait.PreUpdate(TraversalContext, Entry->TraitState)
604     Записывает в Entry->bHasPreUpdated значение true
607     Вызывает TraversalContext.PushUpdateEntry(Entry)
610     Вызывает ensure(Entry->TraitStack.GetTopTrait(TraitBinding))
611     Тело цикла — do
613       Если (TraitBinding.AsInterface(UpdateTraversalTrait))
621         Вызывает UpdateTraversalTrait.QueueChildrenForTraversal(TraversalContext, Entry->TraitState, TraversalQueue)
627         Вызывает TraversalContext.PushQueuedUpdateEntries(TraversalQueue, Entry)
629       Иначе
629         Если (TraitBinding.AsInterface(HierarchyTrait))
631           Вызывает HierarchyTrait.GetChildren(TraversalContext, Children)
634           Цикл — for (int32 ChildIndex = Children.Num() - 1; ChildIndex >= 0; --ChildIndex)
636             Объявляет — const FWeakTraitPtr& ChildPtr = Children[ChildIndex];
637             Если (ChildPtr.IsValid())
639               Объявляет — Private::FUpdateEntry* ChildEntry = TraversalContext.GetNewEntry(ChildPtr, Entry->TraitState);
640               Записывает в ChildEntry->ParentEntry значение Entry
641               Вызывает TraversalContext.PushUpdateEntry(ChildEntry)
646           Вызывает Children.Reset()
648         Иначе
611     Условие продолжения — (Entry->TraitStack.GetParentTrait(TraitBinding, TraitBinding))
654   Иначе
657     Вызывает TraversalContext.ExecuteBookkeepingActions(Entry->EventBookkeepingList)
660     Вызывает Private::RaiseTraitEvents(TraversalContext, Entry, *TraversalContext.OutputEventList)
663     Если (Entry->UpdateTrait.IsValid())
665       Вызывает Entry->UpdateTrait.PostUpdate(TraversalContext, Entry->TraitState)
669     Вызывает TraversalContext.PopStackScopedInterfaces(Entry->TraitStack)
672     Вызывает TraversalContext.PushFreeEntry(Entry)
675   Ветка препроцессора — #if DO_UAF_GRAPH_LOOPGUARD
677     Операция — ++ActiveUpdateLoopCount
678     Если (!ensureMsgf(ActiveUpdateLoopCount < GMaxUAFGraphUpdateLoopCount, TEXT("Potential endless loop detected in Graph [%s] of System [%s] - will break out of the update loop"), *GraphInstance.GetAssetName().ToString(), GraphInstance.GetModuleInstance() ? *GraphInstance.GetModuleInstance()->GetAssetName().ToString() : TEXT("NONE")))
682       Выходит из ближайшего цикла или switch — break;
688 Записывает в TraversalContext.ExecutingEntry значение nullptr
691 Вызывает TraversalContext.ExecuteBookkeepingActions(*TraversalContext.RootParentBookkeepingEntryList)
694 Вызывает TraversalContext.ForEachComponent([&TraversalContext](FUAFGraphInstanceComponent& InComponent) { RaiseTraitEvents(TraversalContext, InComponent, *TraversalContext.OutputEventList); InComponent.PostUpdate(TraversalContext); return true; })
704 Вызывает ensure(!TraversalContext.HasScopedInterfaces())
```

