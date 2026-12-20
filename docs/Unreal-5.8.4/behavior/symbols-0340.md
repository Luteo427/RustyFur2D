# Записи 339001–340000

[По модулям](README.md) · [Предыдущий том](symbols-0339.md) · [Следующий том](symbols-0341.md)

<a id="sym-339001"></a>

## FUAFAssetInstance::GetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 67 · function

```
EPropertyBagResult FUAFAssetInstance::GetVariable(const FAnimNextVariableReference & InVariable,ValueType & OutResult) const
```

AST · строки 67–70

```
69 Возвращает Variables.GetVariable(InVariable, FAnimNextParamType::GetType<ValueType>(), TArrayView<uint8>(reinterpret_cast<uint8*>(&OutResult), sizeof(ValueType)))
```

<a id="sym-339002"></a>

## FUAFAssetInstance::GetVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 72 · function

```
FUAFInstanceVariableData & FUAFAssetInstance::GetVariables()
```

Границы Ctags · строки 72–72

```
72 Возвращает Variables
```

<a id="sym-339003"></a>

## FUAFAssetInstance::GetVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 73 · function

```
const FUAFInstanceVariableData & FUAFAssetInstance::GetVariables() const
```

Границы Ctags · строки 73–73

```
73 Возвращает Variables
```

<a id="sym-339004"></a>

## FUAFAssetInstance::AccessVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 81 · function

```
EPropertyBagResult FUAFAssetInstance::AccessVariable(const FAnimNextVariableReference & InVariable,TFunctionRef<void (ValueType &)> InFunction) const
```

AST · строки 81–90

```
83 Объявляет — TArrayView<uint8> Data;
84 Объявляет — EPropertyBagResult Result = Variables.AccessVariable(InVariable, FAnimNextParamType::GetType<ValueType>(), Data);
85 Если (Result == EPropertyBagResult::Success)
87   Вызывает InFunction(*reinterpret_cast<ValueType*>(Data.GetData()))
89 Возвращает Result
```

<a id="sym-339005"></a>

## FUAFAssetInstance::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 98 · function

```
EPropertyBagResult FUAFAssetInstance::SetVariable(const FAnimNextVariableReference & InVariable,const ValueType & InNewValue) const
```

AST · строки 98–101

```
100 Возвращает SetVariable(InVariable, FAnimNextParamType::GetType<ValueType>(), TConstArrayView<uint8>(reinterpret_cast<const uint8*>(&InNewValue), sizeof(ValueType)))
```

<a id="sym-339006"></a>

## FUAFAssetInstance::GetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 109 · function

```
EPropertyBagResult FUAFAssetInstance::GetVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TArrayView<uint8> OutResult) const
```

Возвращает результат Variables.GetVariable с аргументами InVariable, InType, OutResult. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает Variables.GetVariable(InVariable, InType, OutResult)
```

<a id="sym-339007"></a>

## FUAFAssetInstance::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 120 · function

```
EPropertyBagResult FUAFAssetInstance::SetVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InNewValue) const
```

Возвращает результат Variables.SetVariable с аргументами InVariable, InType, InNewValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает Variables.SetVariable(InVariable, InType, InNewValue)
```

<a id="sym-339008"></a>

## FUAFAssetInstance::AccessVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 129 · function

```
bool FUAFAssetInstance::AccessVariablesStruct(TFunctionRef<void (StructType &)> InFunction) const
```

AST · строки 129–135

```
131 Возвращает Variables.AccessVariablesStructInternal(TBaseStructure<StructType>::Get(), [&InFunction](FStructView InStructView) { InFunction(InStructView.Get<StructType>()); })
```

<a id="sym-339009"></a>

## FUAFAssetInstance::AccessVariablesStruct::__anon9293e2490102

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 132 · function

```
FUAFAssetInstance::AccessVariablesStruct::__anon9293e2490102(FStructView InStructView)
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [&InFunction]
133 Вызывает InFunction(InStructView.Get<StructType>())
```

<a id="sym-339010"></a>

## FUAFAssetInstance::AccessVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 141 · function

```
bool FUAFAssetInstance::AccessVariablesStruct(const UScriptStruct * InStruct,TFunctionRef<void (FStructView)> InFunction) const
```

AST · строки 141–147

```
143 Возвращает Variables.AccessVariablesStructInternal(InStruct, [&InFunction](FStructView InStructView) { InFunction(InStructView); })
```

<a id="sym-339011"></a>

## FUAFAssetInstance::AccessVariablesStruct::__anon9293e2490202

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 144 · function

```
FUAFAssetInstance::AccessVariablesStruct::__anon9293e2490202(FStructView InStructView)
```

Лямбда AST · строки 144–146

```
143 Захват лямбды — [&InFunction]
145 Вызывает InFunction(InStructView)
```

<a id="sym-339012"></a>

## FUAFAssetInstance::ForEachVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 152 · function

```
void FUAFAssetInstance::ForEachVariablesStruct(TFunctionRef<void (FStructView)> InFunction) const
```

Возвращает результат Variables.ForEachVariablesStructInternal с аргументами InFunction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает Variables.ForEachVariablesStructInternal(InFunction)
```

<a id="sym-339013"></a>

## FUAFAssetInstance::GetAllVariablesOfType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 160 · function

```
void FUAFAssetInstance::GetAllVariablesOfType(TArray<FAnimNextVariableReference> & OutVariables) const
```

AST · строки 160–163

```
162 Возвращает Variables.GetAllVariablesOfType(FAnimNextParamType::GetType<ValueType>(), OutVariables)
```

<a id="sym-339014"></a>

## FUAFAssetInstance::ExecuteParameterlessFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 169 · prototype

```
UE_API bool FUAFAssetInstance::ExecuteParameterlessFunction(const FAnimNextFunctionReference & InFunction,void * OutReturnValue,int32 ReturnValueSize)
```

[Разбор связанной реализации](symbols-0338.md#sym-337343)

Комментарий исходника

```
Execute a bound parameterless function and copy the return value into OutReturnValue.
Resolves the function across the instance hierarchy by matching the function reference's
owning asset, so functions on a parent System asset can be called from a child Graph instance.
Returns true on success
```

<a id="sym-339015"></a>

## FUAFAssetInstance::GetOrAddComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 174 · function

```
ComponentType & FUAFAssetInstance::GetOrAddComponent()
```

Границы Ctags · строки 174–190

```
176 Операция — static_assert(std::is_base_of<FUAFAssetInstanceComponent, ComponentType>::value, "ComponentType type must derive from FUAFAssetInstanceComponent");
178 Если (FUAFAssetInstanceComponent* ExistingComponent = TryGetComponent(ComponentType::StaticStruct()))
180   Возвращает static_cast<ComponentType&>(*ExistingComponent)
183 Объявляет — TInstancedStruct<ComponentType> NewInstancedStruct = TInstancedStruct<ComponentType>::Make();
184 Объявляет — TInstancedStruct<FUAFAssetInstanceComponent>& InstancedStruct = Components.Add_GetRef(MoveTemp(NewInstancedStruct));
185 Объявляет — ComponentType& NewComponent = InstancedStruct.GetMutable<ComponentType>();
186 Объявляет — FUAFAssetInstanceComponent& BaseComponent = static_cast<FUAFAssetInstanceComponent&>(NewComponent);
187 Записывает в BaseComponent.Instance значение this
188 Вызывает BaseComponent.OnBindToInstance()
189 Возвращает NewComponent
```

<a id="sym-339016"></a>

## FUAFAssetInstance::GetOrAddComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 194 · function

```
FUAFAssetInstanceComponent & FUAFAssetInstance::GetOrAddComponent(TSubScriptStructOf<FUAFAssetInstanceComponent> InScriptStruct)
```

Границы Ctags · строки 194–209

```
196 Вызывает check(InScriptStruct.Get() != nullptr)
197 Если (FUAFAssetInstanceComponent* ExistingComponent = TryGetComponent(InScriptStruct))
199   Возвращает *ExistingComponent
202 Объявляет — TInstancedStruct<FUAFAssetInstanceComponent> NewInstancedStruct;
203 Вызывает NewInstancedStruct.InitializeAsScriptStruct(InScriptStruct)
204 Объявляет — TInstancedStruct<FUAFAssetInstanceComponent>& InstancedStruct = Components.Add_GetRef(MoveTemp(NewInstancedStruct));
205 Объявляет — FUAFAssetInstanceComponent& NewComponent = InstancedStruct.GetMutable<FUAFAssetInstanceComponent>();
206 Записывает в NewComponent.Instance значение this
207 Вызывает NewComponent.OnBindToInstance()
208 Возвращает NewComponent
```

<a id="sym-339017"></a>

## FUAFAssetInstance::TryGetComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 214 · function

```
ComponentType * FUAFAssetInstance::TryGetComponent()
```

AST · строки 214–218

```
216 Операция — static_assert(std::is_base_of<FUAFAssetInstanceComponent, ComponentType>::value, "ComponentType type must derive from FUAFAssetInstanceComponent");
217 Возвращает static_cast<ComponentType*>(TryGetComponent(ComponentType::StaticStruct()))
```

<a id="sym-339018"></a>

## FUAFAssetInstance::TryGetComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 223 · function

```
const ComponentType * FUAFAssetInstance::TryGetComponent() const
```

AST · строки 223–227

```
225 Операция — static_assert(std::is_base_of<FUAFAssetInstanceComponent, ComponentType>::value, "ComponentType type must derive from FUAFAssetInstanceComponent");
226 Возвращает static_cast<const ComponentType*>(TryGetComponent(ComponentType::StaticStruct()))
```

<a id="sym-339019"></a>

## FUAFAssetInstance::TryGetComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 231 · prototype

```
UE_API FUAFAssetInstanceComponent * FUAFAssetInstance::TryGetComponent(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0338.md#sym-337347)

Комментарий исходника

```
Returns a typed instance component pointer if found or nullptr otherwise.
When querying for structs of a base type, existing derived types will be returned.
```

<a id="sym-339020"></a>

## FUAFAssetInstance::ForEachComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 235 · function

```
void FUAFAssetInstance::ForEachComponent(TFunctionRef<bool (ComponentType &)> InFunction)
```

AST · строки 235–249

```
237 Операция — static_assert(std::is_base_of<FUAFAssetInstanceComponent, ComponentType>::value, "ComponentType type must derive from FUAFAssetInstanceComponent");
239 Перебор — for (TInstancedStruct<FUAFAssetInstanceComponent>& Pair : Components)
241   Если (ComponentType* ComponentPtr = Pair.GetMutablePtr<ComponentType>())
243     Если (!InFunction(*ComponentPtr))
245       Завершает вызов без значения
```

<a id="sym-339021"></a>

## FUAFAssetInstance::GetHost

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 252 · function

```
FUAFAssetInstance * FUAFAssetInstance::GetHost() const
```

AST · строки 252–255

```
254 Возвращает HostInstance.Pin().Get()
```

<a id="sym-339022"></a>

## FUAFAssetInstance::GetRootInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 258 · prototype

```
UE_API FAnimNextModuleInstance * FUAFAssetInstance::GetRootInstance()
```

[Разбор связанной реализации](symbols-0338.md#sym-337348)

Комментарий исходника

```
Get the root module instance that owns us. Can be nullptr in some cases, such as automated tests.
```

<a id="sym-339023"></a>

## FUAFAssetInstance::GetUniqueId

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 260 · function

```
uint64 FUAFAssetInstance::GetUniqueId() const
```

AST · строки 260–267

```
262 Ветка препроцессора — #if UAF_TRACE_ENABLED
263   Возвращает UniqueId
264   Ветка препроцессора — #else
265     Возвращает 0
```

<a id="sym-339024"></a>

## FUAFAssetInstance::LayoutMatches

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 271 · prototype

```
UE_API bool FUAFAssetInstance::LayoutMatches(const FInstancedPropertyBag & InPropertyBag) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337345)

Комментарий исходника

```
Validate that the supplied property bag is of the same layout as this instance's variables
```

<a id="sym-339025"></a>

## FUAFAssetInstance::GetScriptStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 275 · function

```
const UScriptStruct * FUAFAssetInstance::GetScriptStruct() const
```

AST · строки 275–278

```
277 Возвращает ScriptStruct
```

<a id="sym-339026"></a>

## FUAFAssetInstance::AsPtr

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 282 · function

```
DerivedType * FUAFAssetInstance::AsPtr()
```

AST · строки 282–290

```
284 Операция — static_assert(std::is_base_of_v<FUAFAssetInstance, DerivedType>, "Type must derive from FUAFInstance");
285 Если (ScriptStruct && ScriptStruct->IsChildOf(DerivedType::StaticStruct()))
287   Возвращает static_cast<DerivedType*>(this)
289 Возвращает nullptr
```

<a id="sym-339027"></a>

## FUAFAssetInstance::AsPtr

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 294 · function

```
const DerivedType * FUAFAssetInstance::AsPtr() const
```

AST · строки 294–302

```
296 Операция — static_assert(std::is_base_of_v<FUAFAssetInstance, DerivedType>, "Type must derive from FUAFInstance");
297 Если (ScriptStruct && ScriptStruct->IsChildOf(DerivedType::StaticStruct()))
299   Возвращает static_cast<const DerivedType*>(this)
301 Возвращает nullptr
```

<a id="sym-339028"></a>

## FUAFAssetInstance::As

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 306 · function

```
DerivedType & FUAFAssetInstance::As()
```

Границы Ctags · строки 306–311

```
308 Операция — static_assert(std::is_base_of_v<FUAFAssetInstance, DerivedType>, "Type must derive from FUAFInstance");
309 Вызывает check(ScriptStruct && ScriptStruct->IsChildOf(DerivedType::StaticStruct()))
310 Возвращает static_cast<DerivedType&>(*this)
```

<a id="sym-339029"></a>

## FUAFAssetInstance::As

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 315 · function

```
const DerivedType & FUAFAssetInstance::As() const
```

Границы Ctags · строки 315–320

```
317 Операция — static_assert(std::is_base_of_v<FUAFAssetInstance, DerivedType>, "Type must derive from FUAFInstance");
318 Вызывает check(ScriptStruct && ScriptStruct->IsChildOf(DerivedType::StaticStruct()))
319 Возвращает static_cast<const DerivedType&>(*this)
```

<a id="sym-339030"></a>

## FUAFAssetInstance::SetDebugName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 323 · function

```
void FUAFAssetInstance::SetDebugName(FName Name)
```

AST · строки 323–328

```
325 Ветка препроцессора — #if UAF_TRACE_ENABLED
326   Записывает в DebugName значение Name
```

<a id="sym-339031"></a>

## FUAFAssetInstance::InitializeVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 332 · prototype

```
UE_API void FUAFAssetInstance::InitializeVariables(const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides=nullptr)
```

[Разбор связанной реализации](symbols-0338.md#sym-337338)

Комментарий исходника

```
Used during initialization. Creates variables or references those of the outer host and applies any overrides
```

<a id="sym-339032"></a>

## FUAFAssetInstance::MigrateVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 336 · prototype

```
UE_API void FUAFAssetInstance::MigrateVariables()
```

[Разбор связанной реализации](symbols-0338.md#sym-337339)

Комментарий исходника

```
Used during compilation, migrate all variables to new bags according to new defaults. Reapplies any cached overrides.
```

<a id="sym-339033"></a>

## FUAFAssetInstance::CopyDefaultComponents

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 340 · prototype

```
UE_API void FUAFAssetInstance::CopyDefaultComponents()
```

[Разбор связанной реализации](symbols-0338.md#sym-337340)

Комментарий исходника

```
Used on instance initialization to copy default components from the asset
```

<a id="sym-339034"></a>

## FUAFAssetInstance::BindDefaultComponents

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 343 · prototype

```
UE_API void FUAFAssetInstance::BindDefaultComponents()
```

[Разбор связанной реализации](symbols-0338.md#sym-337341)

Комментарий исходника

```
Binds all components during initialization (once instance has been set up, variables created etc.)
```

<a id="sym-339035"></a>

## FUAFAssetInstance::ReleaseComponents

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 346 · prototype

```
UE_API void FUAFAssetInstance::ReleaseComponents()
```

[Разбор связанной реализации](symbols-0338.md#sym-337342)

Комментарий исходника

```
Releases any components this instance hosts
```

<a id="sym-339036"></a>

## FUAFAssetInstance::AccessVariablePropertyByIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 349 · function

```
void FUAFAssetInstance::AccessVariablePropertyByIndex(int32 InIndex,TFunctionRef<void (const FProperty *,TArrayView<uint8>)> InFunction)
```

Возвращает результат Variables.AccessVariablePropertyByIndex с аргументами InIndex, InFunction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 349–352

```
351 Возвращает Variables.AccessVariablePropertyByIndex(InIndex, InFunction)
```

<a id="sym-339037"></a>

## FUAFAssetInstance::GetDebugName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstance.h, строка 384 · function

```
FName FUAFAssetInstance::GetDebugName() const
```

AST · строки 384–393

```
386 Ветка препроцессора — #if UAF_TRACE_ENABLED
387   Если (!DebugName.IsNone())
389     Возвращает DebugName
392 Возвращает GetAssetName()
```

<a id="sym-339038"></a>

## FUAFAssetInstanceComponent::FUAFAssetInstanceComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstanceComponent.h, строка 27 · prototype

```
FUAFAssetInstanceComponent::FUAFAssetInstanceComponent()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339039"></a>

## FUAFAssetInstanceComponent::~FUAFAssetInstanceComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstanceComponent.h, строка 29 · prototype

```
FUAFAssetInstanceComponent::~FUAFAssetInstanceComponent()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339040"></a>

## FUAFAssetInstanceComponent::GetAssetInstancePtr

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstanceComponent.h, строка 33 · function

```
FUAFAssetInstance * FUAFAssetInstanceComponent::GetAssetInstancePtr()
```

AST · строки 33–36

```
35 Возвращает Instance
```

<a id="sym-339041"></a>

## FUAFAssetInstanceComponent::GetAssetInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstanceComponent.h, строка 40 · function

```
FUAFAssetInstance & FUAFAssetInstanceComponent::GetAssetInstance()
```

Границы Ctags · строки 40–44

```
42 Вызывает check(Instance != nullptr)
43 Возвращает *Instance
```

<a id="sym-339042"></a>

## FUAFAssetInstanceComponent::GetAssetInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstanceComponent.h, строка 48 · function

```
const FUAFAssetInstance & FUAFAssetInstanceComponent::GetAssetInstance() const
```

Границы Ctags · строки 48–52

```
50 Вызывает check(Instance != nullptr)
51 Возвращает *Instance
```

<a id="sym-339043"></a>

## FUAFAssetInstanceComponent::OnBindToInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Public/UAFAssetInstanceComponent.h, строка 62 · function

```
void FUAFAssetInstanceComponent::OnBindToInstance()
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-339044"></a>

## UUAFSharedVariables::UUAFSharedVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSharedVariables.h, строка 31 · prototype

```
UE_API UUAFSharedVariables::UUAFSharedVariables(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0338.md#sym-337350)

<a id="sym-339045"></a>

## FAnimNextSoftVariableReference::FAnimNextSoftVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 15 · prototype

```
FAnimNextSoftVariableReference::FAnimNextSoftVariableReference()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339046"></a>

## FAnimNextSoftVariableReference::FromName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 18 · function

```
FAnimNextSoftVariableReference FAnimNextSoftVariableReference::FromName(FName InName,const FSoftObjectPath & InSoftObjectPath)
```

AST · строки 18–21

```
20 Возвращает FAnimNextSoftVariableReference(InName, InSoftObjectPath, TOptional<FAnimNextParamType>())
```

<a id="sym-339047"></a>

## FAnimNextSoftVariableReference::FromNameAndType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 24 · function

```
FAnimNextSoftVariableReference FAnimNextSoftVariableReference::FromNameAndType(FName InName,const FSoftObjectPath & InSoftObjectPath,FAnimNextParamType InType)
```

Возвращает результат FAnimNextSoftVariableReference с аргументами InName, InSoftObjectPath, InType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает FAnimNextSoftVariableReference(InName, InSoftObjectPath, InType)
```

<a id="sym-339048"></a>

## FAnimNextSoftVariableReference::FAnimNextSoftVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 30 · function

```
FAnimNextSoftVariableReference::FAnimNextSoftVariableReference(const FAnimNextVariableReference & VariableReference)
```

AST · строки 30–33

```
30 Инициализирует — : Name(VariableReference.GetName()), SoftObjectPath(VariableReference.GetObject())
32 Вызывает ensureAlwaysMsgf(!UE::UAF::IsInternalVariableName(Name), TEXT("Attempting to create soft variable reference using a variable name indicative of a programmatic variable %s"), *Name.ToString())
```

<a id="sym-339049"></a>

## FAnimNextSoftVariableReference::GetName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 36 · function

```
FName FAnimNextSoftVariableReference::GetName() const
```

AST · строки 36–39

```
38 Возвращает Name
```

<a id="sym-339050"></a>

## FAnimNextSoftVariableReference::GetSoftObjectPath

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 42 · function

```
const FSoftObjectPath & FAnimNextSoftVariableReference::GetSoftObjectPath() const
```

Границы Ctags · строки 42–45

```
44 Возвращает SoftObjectPath
```

<a id="sym-339051"></a>

## FAnimNextSoftVariableReference::IsNone

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 48 · function

```
bool FAnimNextSoftVariableReference::IsNone() const
```

AST · строки 48–51

```
50 Возвращает Name.IsNone() || SoftObjectPath.IsNull()
```

<a id="sym-339052"></a>

## FAnimNextSoftVariableReference::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 54 · function

```
void FAnimNextSoftVariableReference::Reset()
```

AST · строки 54–59

```
56 Записывает в Name значение NAME_None
57 Вызывает SoftObjectPath.Reset()
58 Вызывает OptionalType.Reset()
```

<a id="sym-339053"></a>

## FAnimNextSoftVariableReference::HasType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 62 · function

```
bool FAnimNextSoftVariableReference::HasType() const
```

Возвращает результат OptionalType.IsSet без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–65

```
64 Возвращает OptionalType.IsSet()
```

<a id="sym-339054"></a>

## FAnimNextSoftVariableReference::GetType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 68 · function

```
FAnimNextParamType FAnimNextSoftVariableReference::GetType() const
```

Возвращает результат OptionalType.GetValue без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает OptionalType.GetValue()
```

<a id="sym-339055"></a>

## FAnimNextSoftVariableReference::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 73 · function

```
bool FAnimNextSoftVariableReference::operator ==(const FAnimNextSoftVariableReference & InOther) const
```

AST · строки 73–76

```
75 Возвращает Name == InOther.Name && SoftObjectPath == InOther.SoftObjectPath && OptionalType == InOther.OptionalType
```

<a id="sym-339056"></a>

## FAnimNextSoftVariableReference::operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 78 · function

```
bool FAnimNextSoftVariableReference::operator !=(const FAnimNextSoftVariableReference & InOther) const
```

AST · строки 78–81

```
80 Возвращает !(*this == InOther)
```

<a id="sym-339057"></a>

## GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 83 · function

```
uint32 GetTypeHash(const FAnimNextSoftVariableReference & InKey)
```

AST · строки 83–86

```
85 Возвращает HashCombineFast(GetTypeHash(InKey.Name), GetTypeHash(InKey.SoftObjectPath), GetTypeHash(InKey.OptionalType))
```

<a id="sym-339058"></a>

## FAnimNextSoftVariableReference::FAnimNextSoftVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextSoftVariableReference.h, строка 88 · function

```
FAnimNextSoftVariableReference::FAnimNextSoftVariableReference(FName InName,const FSoftObjectPath & InSoftObjectPath,const TOptional<FAnimNextParamType> InType=TOptional<FAnimNextParamType> ())
```

AST · строки 88–92

```
89 Инициализирует — : Name(InName) , SoftObjectPath(InSoftObjectPath) , OptionalType(InType)
92 Пустое тело функции.
```

<a id="sym-339059"></a>

## UE::UAF::IsInternalVariableName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 21 · function

```
bool UE::UAF::IsInternalVariableName(FName InVariableName)
```

AST · строки 21–21

```
21 Возвращает InVariableName.ToString().StartsWith(InternalVariablePrefix)
```

<a id="sym-339060"></a>

## FAnimNextVariableReference::FAnimNextVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 30 · prototype

```
FAnimNextVariableReference::FAnimNextVariableReference()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339061"></a>

## FAnimNextVariableReference::FromProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 36 · prototype

```
FAnimNextVariableReference FAnimNextVariableReference::FromProperty(const FProperty * InProperty,const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0338.md#sym-337352)

Комментарий исходника

```
Construct a reference to a struct variable.
```

<a id="sym-339062"></a>

## FAnimNextVariableReference::FromName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 39 · prototype

```
FAnimNextVariableReference FAnimNextVariableReference::FromName(FName InName,const UObject * InObject)
```

[Разбор связанной реализации](symbols-0338.md#sym-337353)

Комментарий исходника

```
Construct a reference to an asset/struct variable using its name.
```

<a id="sym-339063"></a>

## FAnimNextVariableReference::FromNameAndGuid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 43 · prototype

```
FAnimNextVariableReference FAnimNextVariableReference::FromNameAndGuid(FName InName,FGuid InGuid,const UObject * InObject)
```

[Разбор связанной реализации](symbols-0338.md#sym-337358)

Комментарий исходника

```
Construct a reference to an asset/struct variable using its guid and name. (Editor only)
```

<a id="sym-339064"></a>

## FAnimNextVariableReference::Serialize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 45 · prototype

```
bool FAnimNextVariableReference::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0338.md#sym-337359)

<a id="sym-339065"></a>

## FAnimNextVariableReference::PostSerialize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 46 · prototype

```
void FAnimNextVariableReference::PostSerialize(const FArchive & Ar)
```

[Разбор связанной реализации](symbols-0338.md#sym-337360)

<a id="sym-339066"></a>

## FAnimNextVariableReference::Identical

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 49 · prototype

```
bool FAnimNextVariableReference::Identical(const FAnimNextVariableReference * Other,uint32 PortFlags) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337362)

<a id="sym-339067"></a>

## FAnimNextVariableReference::FAnimNextVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 53 · function

```
FAnimNextVariableReference::FAnimNextVariableReference(FName InName)
```

AST · строки 53–56

```
54 Инициализирует — : Name(InName)
55 Пустое тело функции.
```

<a id="sym-339068"></a>

## FAnimNextVariableReference::FAnimNextVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 59 · prototype

```
FAnimNextVariableReference::FAnimNextVariableReference(FName InName,const UUAFRigVMAsset * InAsset)
```

[Разбор связанной реализации](symbols-0338.md#sym-337356)

<a id="sym-339069"></a>

## FAnimNextVariableReference::FAnimNextVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 62 · prototype

```
FAnimNextVariableReference::FAnimNextVariableReference(FName InName,const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0338.md#sym-337357)

<a id="sym-339070"></a>

## FAnimNextVariableReference::FAnimNextVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 64 · prototype

```
FAnimNextVariableReference::FAnimNextVariableReference(const FAnimNextSoftVariableReference & InSoftReference)
```

[Разбор связанной реализации](symbols-0338.md#sym-337355)

<a id="sym-339071"></a>

## FAnimNextVariableReference::GetName

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 67 · function

```
FName FAnimNextVariableReference::GetName() const
```

AST · строки 67–70

```
69 Возвращает Name
```

<a id="sym-339072"></a>

## FAnimNextVariableReference::GetObject

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 73 · function

```
TObjectPtr<const UObject> FAnimNextVariableReference::GetObject() const
```

AST · строки 73–76

```
75 Возвращает Object
```

<a id="sym-339073"></a>

## FAnimNextVariableReference::IsNone

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 79 · function

```
bool FAnimNextVariableReference::IsNone() const
```

Возвращает результат Name.IsNone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–83

```
82 Возвращает Name.IsNone()
```

<a id="sym-339074"></a>

## FAnimNextVariableReference::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 86 · function

```
void FAnimNextVariableReference::Reset()
```

AST · строки 86–94

```
88 Записывает в Name значение NAME_None
89 Записывает в Object значение nullptr
90 Записывает в CachedProperty значение nullptr
91 Ветка препроцессора — #if WITH_EDITORONLY_DATA
92   Вызывает CachedGuid.Invalidate()
```

<a id="sym-339075"></a>

## FAnimNextVariableReference::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 97 · prototype

```
bool FAnimNextVariableReference::IsValid() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337363)

Комментарий исходника

```
Check whether refers to a valid variable
```

<a id="sym-339076"></a>

## FAnimNextVariableReference::operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 99 · function

```
bool FAnimNextVariableReference::operator ==(const FAnimNextVariableReference & InOther) const
```

AST · строки 99–103

```
102 Возвращает Name == InOther.Name && Object == InOther.Object
```

<a id="sym-339077"></a>

## FAnimNextVariableReference::operator !=

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 105 · function

```
bool FAnimNextVariableReference::operator !=(const FAnimNextVariableReference & InOther) const
```

AST · строки 105–108

```
107 Возвращает !(*this == InOther)
```

<a id="sym-339078"></a>

## GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 110 · function

```
uint32 GetTypeHash(const FAnimNextVariableReference & InKey)
```

AST · строки 110–114

```
113 Возвращает HashCombineFast(GetTypeHash(InKey.Name), GetTypeHash(InKey.Object))
```

<a id="sym-339079"></a>

## FAnimNextVariableReference::ResolveProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 117 · prototype

```
const FProperty * FAnimNextVariableReference::ResolveProperty() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337364)

Комментарий исходника

```
Get the property associated with this variable. Returns null for invalid variables.
```

<a id="sym-339080"></a>

## FAnimNextVariableReference::FAnimNextVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 120 · prototype

```
FAnimNextVariableReference::FAnimNextVariableReference(FName InName,FGuid InGuid,const UObject * InObject)
```

[Разбор связанной реализации](symbols-0338.md#sym-337354)

<a id="sym-339081"></a>

## FAnimNextVariableReference::ValidateVariableNameAndGuid

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/AnimNextVariableReference.h, строка 123 · prototype

```
void FAnimNextVariableReference::ValidateVariableNameAndGuid(FName & InOutName,FGuid & InOutGuid,const UObject * InSourceObject,const FString & OwnerName)
```

[Разбор связанной реализации](symbols-0338.md#sym-337361)

<a id="sym-339082"></a>

## FUAFInstanceVariableData::FUAFInstanceVariableData

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 42 · prototype

```
FUAFInstanceVariableData::FUAFInstanceVariableData()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339083"></a>

## FUAFInstanceVariableData::AddStructReferencedObjects

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 45 · prototype

```
void FUAFInstanceVariableData::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0338.md#sym-337496)

Комментарий исходника

```
GC support
```

<a id="sym-339084"></a>

## FUAFInstanceVariableData::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 59 · prototype

```
void FUAFInstanceVariableData::Initialize(const FUAFAssetInstance & InHostInstance,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides)
```

[Разбор связанной реализации](symbols-0338.md#sym-337475)

Комментарий исходника

```
Initialize from a host's asset and its references
```

<a id="sym-339085"></a>

## FUAFInstanceVariableData::AddVariablesContainerForAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 61 · prototype

```
void FUAFInstanceVariableData::AddVariablesContainerForAsset(const UUAFRigVMAsset * InAsset,const FUAFAssetInstance & InInstance,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides)
```

[Разбор связанной реализации](symbols-0338.md#sym-337476)

<a id="sym-339086"></a>

## FUAFInstanceVariableData::AddVariablesContainerForStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 62 · prototype

```
void FUAFInstanceVariableData::AddVariablesContainerForStruct(const UScriptStruct * InStruct,const FUAFAssetInstance & InInstance,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides)
```

[Разбор связанной реализации](symbols-0338.md#sym-337477)

<a id="sym-339087"></a>

## FUAFInstanceVariableData::AddVariablesContainerForRigVMAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 63 · prototype

```
void FUAFInstanceVariableData::AddVariablesContainerForRigVMAsset(const TScriptInterface<const IRigVMRuntimeAssetInterface> & InRigVMAsset,const FUAFAssetInstance & InInstance,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides)
```

[Разбор связанной реализации](symbols-0338.md#sym-337478)

<a id="sym-339088"></a>

## FUAFInstanceVariableData::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 66 · prototype

```
void FUAFInstanceVariableData::Reset()
```

[Разбор связанной реализации](symbols-0338.md#sym-337480)

Комментарий исходника

```
Reset to the default state
```

<a id="sym-339089"></a>

## FUAFInstanceVariableData::RebuildNameMaps

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 69 · prototype

```
void FUAFInstanceVariableData::RebuildNameMaps()
```

[Разбор связанной реализации](symbols-0338.md#sym-337479)

Комментарий исходника

```
Helper function used during initialization & migration
```

<a id="sym-339090"></a>

## FUAFInstanceVariableData::Migrate

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 73 · prototype

```
void FUAFInstanceVariableData::Migrate(const FUAFAssetInstance & InHostInstance)
```

[Разбор связанной реализации](symbols-0338.md#sym-337481)

Комментарий исходника

```
Used during compilation, migrate all variables to new bags according to new defaults.
```

<a id="sym-339091"></a>

## FUAFInstanceVariableData::ResolveOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 77 · prototype

```
void FUAFInstanceVariableData::ResolveOverrides()
```

[Разбор связанной реализации](symbols-0338.md#sym-337485)

Комментарий исходника

```
Resolve any VariableOverrides to FUAFInstanceVariableContainer::ResolvedOverrides
```

<a id="sym-339092"></a>

## FUAFInstanceVariableData::GetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 80 · prototype

```
EPropertyBagResult FUAFInstanceVariableData::GetVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TArrayView<uint8> OutResult) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337487)

Комментарий исходника

```
Gets the value of the specified variable. If the type does not match exactly then a conversion will be attempted.
```

<a id="sym-339093"></a>

## FUAFInstanceVariableData::AccessVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 83 · prototype

```
EPropertyBagResult FUAFInstanceVariableData::AccessVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TArrayView<uint8> & OutResult) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337488)

Комментарий исходника

```
Access the memory of the variable directly. Type must match strictly, no conversions are performed.
```

<a id="sym-339094"></a>

## FUAFInstanceVariableData::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 86 · prototype

```
EPropertyBagResult FUAFInstanceVariableData::SetVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InNewValue) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337489)

Комментарий исходника

```
Sets the value of the specified variable. If the type does not match exactly then a conversion will be attempted.
```

<a id="sym-339095"></a>

## FUAFInstanceVariableData::AccessVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 90 · function

```
bool FUAFInstanceVariableData::AccessVariablesStruct(TFunctionRef<void (StructType &)> InFunction) const
```

AST · строки 90–96

```
92 Возвращает AccessVariablesStructInternal(TBaseStructure<StructType>::Get(), [&InFunction](FStructView InStructView) { InFunction(InStructView.Get<StructType>()); })
```

<a id="sym-339096"></a>

## FUAFInstanceVariableData::AccessVariablesStruct::__anon0f1348510102

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 93 · function

```
FUAFInstanceVariableData::AccessVariablesStruct::__anon0f1348510102(FStructView InStructView)
```

Лямбда AST · строки 93–95

```
92 Захват лямбды — [&InFunction]
94 Вызывает InFunction(InStructView.Get<StructType>())
```

<a id="sym-339097"></a>

## FUAFInstanceVariableData::AccessVariablesStructInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 100 · prototype

```
bool FUAFInstanceVariableData::AccessVariablesStructInternal(const UScriptStruct * InStruct,TFunctionRef<void (FStructView)> InFunction) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337490)

Комментарий исходника

```
Access the memory of the shared variable container directly.
@return false if the struct was not present in our set of variable containers
```

<a id="sym-339098"></a>

## FUAFInstanceVariableData::ForEachVariablesStructInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 103 · prototype

```
void FUAFInstanceVariableData::ForEachVariablesStructInternal(TFunctionRef<void (FStructView)> InFunction) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337491)

Комментарий исходника

```
Access the memory of each shared variable struct directly.
```

<a id="sym-339099"></a>

## FUAFInstanceVariableData::GetAllVariablesOfType

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 106 · prototype

```
void FUAFInstanceVariableData::GetAllVariablesOfType(const FAnimNextParamType & InType,TArray<FAnimNextVariableReference> & OutVariables) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337492)

Комментарий исходника

```
Find references to all variables of the specified type
```

<a id="sym-339100"></a>

## FUAFInstanceVariableData::ForEachVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 109 · prototype

```
void FUAFInstanceVariableData::ForEachVariable(TFunctionRef<bool (FName,const FAnimNextParamType &,int32)> InFunction) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337493)

Комментарий исходника

```
Iterate over all variables calling InFunction
```

<a id="sym-339101"></a>

## FUAFInstanceVariableData::AccessVariablePropertyByIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 112 · prototype

```
void FUAFInstanceVariableData::AccessVariablePropertyByIndex(int32 InIndex,TFunctionRef<void (const FProperty *,TArrayView<uint8>)> InFunction)
```

[Разбор связанной реализации](symbols-0338.md#sym-337494)

Комментарий исходника

```
Access the variable by index directly.
```

<a id="sym-339102"></a>

## FUAFInstanceVariableData::AccessVariableProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 115 · prototype

```
EPropertyBagResult FUAFInstanceVariableData::AccessVariableProperty(const FAnimNextVariableReference & InVariable,TFunctionRef<void (const FProperty *,TArrayView<uint8>)> InFunction)
```

[Разбор связанной реализации](symbols-0338.md#sym-337495)

Комментарий исходника

```
Access a variable via a FAnimNextVariableReference
```

<a id="sym-339103"></a>

## FUAFInstanceVariableData::FVariableMapping::FVariableMapping

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 132 · function

```
FUAFInstanceVariableData::FVariableMapping::FVariableMapping(uint16 InAllSharedVariableContainersIndex,uint16 InVariableIndex)
```

AST · строки 132–135

```
133 Инициализирует — : AllSharedVariableContainersIndex(InAllSharedVariableContainersIndex) , VariableIndex(InVariableIndex)
135 Пустое тело функции.
```

<a id="sym-339104"></a>

## FUAFInstanceVariableData::FindMapping

Plugins/Experimental/UAF/UAF/Source/UAF/Public/Variables/UAFInstanceVariableData.h, строка 145 · prototype

```
const FVariableMapping * FUAFInstanceVariableData::FindMapping(const FAnimNextVariableReference & InVariable) const
```

Комментарий исходника

```
Helper function for variable access
```

<a id="sym-339105"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 35 · function

```
const FSlateBrush * UE::UAF::Editor::FAnimNextAssetItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 35–55

```
37 Объявляет — const FSoftObjectPath& AssetPath = Export.GetTopLevelAssetPath();
40 Если (UObject* LoadedObject = AssetPath.ResolveObject())
42   Возвращает FSlateIconFinder::FindIconForClass(LoadedObject->GetClass()).GetIcon()
46 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::GetModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
47 Объявляет — FAssetData AssetData;
48 Если (AssetRegistry.TryGetAssetByObjectPath(AssetPath, AssetData) == UE::AssetRegistry::EExists::Exists)
50   Объявляет — const UClass* AssetClass = FClassIconFinder::GetIconClassForAssetData(AssetData);
51   Возвращает FSlateIconFinder::FindIconForClass(AssetClass).GetIcon()
54 Возвращает nullptr
```

<a id="sym-339106"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::HandleDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 57 · function

```
bool UE::UAF::Editor::FAnimNextAssetItemDetails::HandleDoubleClick(const FToolMenuContext & ToolMenuContext) const
```

AST · строки 57–92

```
59 Объявляет — UWorkspaceItemMenuContext* WorkspaceItemContext = ToolMenuContext.FindContext<UWorkspaceItemMenuContext>();
60 Объявляет — const UAssetEditorToolkitMenuContext* AssetEditorContext = ToolMenuContext.FindContext<UAssetEditorToolkitMenuContext>();
61 Если (WorkspaceItemContext == nullptr || AssetEditorContext == nullptr)
63   Возвращает false
66 Объявляет — const TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = StaticCastSharedPtr<UE::Workspace::IWorkspaceEditor>(AssetEditorContext->Toolkit.Pin());
67 Если (!WorkspaceEditor.IsValid())
69   Возвращает false
73 Если (WorkspaceItemContext->SelectedExports.Num() == 1)
75   Объявляет — const FWorkspaceOutlinerItemExport& SharedVariablesExport = WorkspaceItemContext->SelectedExports[0];
76   Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = SharedVariablesExport.GetResolvedExport().GetData();
77   Если (Data.IsValid() && Data.GetScriptStruct()->IsChildOf(FAnimNextSharedVariablesOutlinerData::StaticStruct()))
79     Объявляет — const FTabId VariablesTabId(VariablesTabName);
80     Объявляет — TSharedPtr<SDockTab> VariableDockTab = WorkspaceEditor->GetTabManager()->FindExistingLiveTab(VariablesTabId);
81     Если (VariableDockTab.IsValid())
83       Объявляет — const TSharedRef<SVariablesView> VariablesView = StaticCastSharedRef<SVariablesView>(VariableDockTab->GetContent());
84       Вызывает VariablesView->SetExportDirectly(SharedVariablesExport)
86       Возвращает false
91 Возвращает false
```

<a id="sym-339107"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 94 · function

```
void UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions()
```

AST · строки 94–281

```
96 Объявляет — FToolMenuOwnerScoped OwnerScoped(TEXT("FAnimNextModuleItemDetails"));
97 Объявляет — UToolMenu* Menu = UToolMenus::Get()->ExtendMenu("WorkspaceOutliner.ItemContextMenu");
98 Если (Menu == nullptr)
100   Завершает вызов без значения
103 Вызывает Menu->AddDynamicSection(TEXT("AnimNextAssetItem"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UWorkspaceItemMenuContext* WorkspaceItemContext = InMenu->FindContext<UWorkspaceItemMenuContext>(); const UAssetEditorToolkitMenuContext* AssetEditorContext = InMenu->FindContext<UAssetEditorToolkitMenuContext>(); if (WorkspaceItemContext == nullptr || AssetEditorContext == nullptr) { return; } const TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = StaticCastSharedPtr<UE::Workspace::IWorkspaceEditor>(AssetEditorContext->Toolkit.Pin()); if(!WorkspaceEditor.IsValid()) { return; } if (WorkspaceItemContext->SelectedExports.Num() != 1) { return; } TInstancedStruct<FWorkspaceOutlinerItemData>& Data = WorkspaceItemContext->SelectedExports[0].GetResolvedExport().GetData(); if (!Data.IsValid() || !Data.GetScriptStruct()->IsChildOf(FAnimNextRigVMAssetOutlinerData::StaticStruct())) { return; } const FAnimNextRigVMAssetOutlinerData& OutlinerData = Data.Get<FAnimNextRigVMAssetOutlinerData>(); UUAFRigVMAsset* Asset = OutlinerData.GetAsset(); if(Asset == nullptr) { return; } UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset); if(EditorData == nullptr) { return; } FToolMenuSection& AssetSection = InMenu->AddSection("AnimNextAsset", LOCTEXT("AnimNextAssetSectionLabel", "AnimNext Asset")); // Per sub-item type addition TConstArrayView<TSubclassOf<UUAFRigVMAssetEntry>> AllEntryClasses = EditorData->GetEntryClasses(); for(UClass* SubEntryClass : AllEntryClasses) { static FTextFormat AddEntryLabelFormat(LOCTEXT("AddEntryLabelFormat", "Add {0}")); static FTextFormat AddEntryTooltipFormat(LOCTEXT("AddEntryTooltipFormat", "Adds a new {0} to this asset")); if(!EditorData->CanAddNewEntry(SubEntryClass)) { continue; } if(SubEntryClass == UAnimNextEventGraphEntry::StaticClass()) { AssetSection.AddSubMenu( SubEntryClass->GetFName(), FText::Format(AddEntryLabelFormat, SubEntryClass->GetDisplayNameText()), FText::Format(AddEntryTooltipFormat, SubEntryClass->GetDisplayNameText()), FNewToolMenuDelegate::CreateLambda([SubEntryClass, WorkspaceItemContext, EditorData, Asset](UToolMenu* InToolMenu) { FToolMenuSection& EventsSection = InToolMenu->AddSection(SubEntryClass->GetFName()); static FTextFormat AddEventTooltipFormat(LOCTEXT("AddEventGraphTooltipFormat", "Adds a {0} event graph to this asset")); auto AddEventMenuEntry = [&EventsSection, SubEntryClass, WorkspaceItemContext, EditorData, Asset](FName InEventName, const FText& InLabel, const FText& InTooltip, UScriptStruct* InStruct) { EventsSection.AddMenuEntry( InEventName, InLabel, InTooltip, FSlateIconFinder::FindIconForClass(SubEntryClass, "ClassIcon.Object"), FUIAction( FExecuteAction::CreateWeakLambda(WorkspaceItemContext, [InEventName, SubEntryClass, EditorData, InStruct]() { FScopedTransaction Transaction(LOCTEXT("AddEventGraph", "Add Event Graph")); EditorData->AddEventGraph(InEventName, InStruct); }), FCanExecuteAction::CreateWeakLambda(WorkspaceItemContext, [Asset, InEventName]() { return !Asset->GetVM()->ContainsEntry(InEventName); }) )); }; if(EditorData->IsA<UUAFSystem_EditorData>()) { for(TObjectIterator<UScriptStruct> It; It; ++It) { UScriptStruct* Struct = *It; if(!Struct->IsChildOf(FRigUnit_AnimNextModuleEventBase::StaticStruct()) || Struct == FRigUnit_AnimNextModuleEventBase::StaticStruct()) { continue; } if(Struct->HasMetaData(FRigVMStruct::HiddenMetaName) || Struct->HasMetaData(FRigVMStruct::AbstractMetaName)) { continue; } TInstancedStruct<FRigUnit_AnimNextModuleEventBase> StructInstance; StructInstance.InitializeAsScriptStruct(Struct); FName EventName = StructInstance.Get<FRigUnit_AnimNextModuleEventBase>().GetEventName(); FText EventNameText = FText::FromName(EventName); AddEventMenuEntry(EventName, EventNameText, FText::Format(AddEventTooltipFormat, EventNameText), Struct); } } AddEventMenuEntry(TEXT("CustomEvent"), LOCTEXT("CustomEventLabel", "Custom Event"), FText::Format(AddEventTooltipFormat, LOCTEXT("CustomEventDisplayNameInline", "custom")), FRigVMFunction_UserDefinedEvent::StaticStruct()); EventsSection.AddSubMenu( TEXT("NotifyEvents"), LOCTEXT("NotifyEventsLabel", "Notify Event"), LOCTEXT("NotifyEventsTooltip", "Add an event graph to handle a notify event"), FNewToolMenuDelegate::CreateLambda([SubEntryClass, WorkspaceItemContext, EditorData, Asset](UToolMenu* InToolMenu) { FToolMenuSection& NotifySection = InToolMenu->AddSection(TEXT("NotifyEvents")); auto CreateNewEventGraph = [Asset, EditorData](FName InEventGraphName) { if(!Asset->GetVM()->ContainsEntry(InEventGraphName)) { FScopedTransaction Transaction(LOCTEXT("AddEventGraph", "Add Event Graph")); EditorData->AddEventGraph(InEventGraphName, FRigVMFunction_UserDefinedEvent::StaticStruct()); } }; NotifySection.AddEntry(FToolMenuEntry::InitMenuEntry( TEXT("NewNotifyEvent"), LOCTEXT("AddNewNotifyEventLabel", "Add New Notify Event..."), LOCTEXT("AddNewNotifyEventTooltip", "Add a new notify event as a custom event"), FSlateIcon(), FExecuteAction::CreateLambda([CreateNewEventGraph]() { // Show dialog to enter new track name TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewNotifyLabel", "Notify Name")) .OnTextCommitted_Lambda([CreateNewEventGraph](const FText& InText, ETextCommit::Type InCommitType) { FSlateApplication::Get().DismissAllMenus(); FName NotifyName = *InText.ToString(); CreateNewEventGraph(NotifyName); }); // Show dialog to enter new event name FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup)); }), EUserInterfaceActionType::Button )); FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); TSharedRef<SWidget> PickerWidget = PersonaModule.CreateSkeletonNotifyPicker(FOnNotifyPicked::CreateLambda([CreateNewEventGraph](FName InNotifyName) { FSlateApplication::Get().DismissAllMenus(); CreateNewEventGraph(InNotifyName); })); NotifySection.AddEntry(FToolMenuEntry::InitWidget( TEXT("NotifyEventPicker"), SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ PickerWidget ], FText::GetEmpty(), true, false, true)); })); }), false, FSlateIconFinder::FindIconForClass(SubEntryClass, "ClassIcon.Object")); } } }))
```

<a id="sym-339108"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 104 · function

```
UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102(UToolMenu* InMenu)
```

Лямбда AST · строки 104–280

```
103 Захват лямбды — []
105 Объявляет — UWorkspaceItemMenuContext* WorkspaceItemContext = InMenu->FindContext<UWorkspaceItemMenuContext>();
106 Объявляет — const UAssetEditorToolkitMenuContext* AssetEditorContext = InMenu->FindContext<UAssetEditorToolkitMenuContext>();
107 Если (WorkspaceItemContext == nullptr || AssetEditorContext == nullptr)
109   Завершает вызов без значения
112 Объявляет — const TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = StaticCastSharedPtr<UE::Workspace::IWorkspaceEditor>(AssetEditorContext->Toolkit.Pin());
113 Если (!WorkspaceEditor.IsValid())
115   Завершает вызов без значения
118 Если (WorkspaceItemContext->SelectedExports.Num() != 1)
120   Завершает вызов без значения
123 Объявляет — TInstancedStruct<FWorkspaceOutlinerItemData>& Data = WorkspaceItemContext->SelectedExports[0].GetResolvedExport().GetData();
124 Если (!Data.IsValid() || !Data.GetScriptStruct()->IsChildOf(FAnimNextRigVMAssetOutlinerData::StaticStruct()))
126   Завершает вызов без значения
129 Объявляет — const FAnimNextRigVMAssetOutlinerData& OutlinerData = Data.Get<FAnimNextRigVMAssetOutlinerData>();
130 Объявляет — UUAFRigVMAsset* Asset = OutlinerData.GetAsset();
131 Если (Asset == nullptr)
133   Завершает вызов без значения
136 Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset);
137 Если (EditorData == nullptr)
139   Завершает вызов без значения
142 Объявляет — FToolMenuSection& AssetSection = InMenu->AddSection("AnimNextAsset", LOCTEXT("AnimNextAssetSectionLabel", "AnimNext Asset"));
145 Объявляет — TConstArrayView<TSubclassOf<UUAFRigVMAssetEntry>> AllEntryClasses = EditorData->GetEntryClasses();
146 Перебор — for(UClass* SubEntryClass : AllEntryClasses)
148   Объявляет — static FTextFormat AddEntryLabelFormat(LOCTEXT("AddEntryLabelFormat", "Add {0}"));
149   Объявляет — static FTextFormat AddEntryTooltipFormat(LOCTEXT("AddEntryTooltipFormat", "Adds a new {0} to this asset"));
151   Если (!EditorData->CanAddNewEntry(SubEntryClass))
153     Переходит к следующей итерации — continue;
156   Если (SubEntryClass == UAnimNextEventGraphEntry::StaticClass())
158     Вызывает AssetSection.AddSubMenu( SubEntryClass->GetFName(), FText::Format(AddEntryLabelFormat, SubEntryClass->GetDisplayNameText()), FText::Format(AddEntryTooltipFormat, SubEntryClass->GetDisplayNameText()), FNewToolMenuDelegate::CreateLambda([SubEntryClass, WorkspaceItemContext, EditorData, Asset](UToolMenu* InToolMenu) { FToolMenuSection& EventsSection = InToolMenu->AddSection(SubEntryClass->GetFName()); static FTextFormat AddEventTooltipFormat(LOCTEXT("AddEventGraphTooltipFormat", "Adds a {0} event graph to this asset")); auto AddEventMenuEntry = [&EventsSection, SubEntryClass, WorkspaceItemContext, EditorData, Asset](FName InEventName, const FText& InLabel, const FText& InTooltip, UScriptStruct* InStruct) { EventsSection.AddMenuEntry( InEventName, InLabel, InTooltip, FSlateIconFinder::FindIconForClass(SubEntryClass, "ClassIcon.Object"), FUIAction( FExecuteAction::CreateWeakLambda(WorkspaceItemContext, [InEventName, SubEntryClass, EditorData, InStruct]() { FScopedTransaction Transaction(LOCTEXT("AddEventGraph", "Add Event Graph")); EditorData->AddEventGraph(InEventName, InStruct); }), FCanExecuteAction::CreateWeakLambda(WorkspaceItemContext, [Asset, InEventName]() { return !Asset->GetVM()->ContainsEntry(InEventName); }) )); }; if(EditorData->IsA<UUAFSystem_EditorData>()) { for(TObjectIterator<UScriptStruct> It; It; ++It) { UScriptStruct* Struct = *It; if(!Struct->IsChildOf(FRigUnit_AnimNextModuleEventBase::StaticStruct()) || Struct == FRigUnit_AnimNextModuleEventBase::StaticStruct()) { continue; } if(Struct->HasMetaData(FRigVMStruct::HiddenMetaName) || Struct->HasMetaData(FRigVMStruct::AbstractMetaName)) { continue; } TInstancedStruct<FRigUnit_AnimNextModuleEventBase> StructInstance; StructInstance.InitializeAsScriptStruct(Struct); FName EventName = StructInstance.Get<FRigUnit_AnimNextModuleEventBase>().GetEventName(); FText EventNameText = FText::FromName(EventName); AddEventMenuEntry(EventName, EventNameText, FText::Format(AddEventTooltipFormat, EventNameText), Struct); } } AddEventMenuEntry(TEXT("CustomEvent"), LOCTEXT("CustomEventLabel", "Custom Event"), FText::Format(AddEventTooltipFormat, LOCTEXT("CustomEventDisplayNameInline", "custom")), FRigVMFunction_UserDefinedEvent::StaticStruct()); EventsSection.AddSubMenu( TEXT("NotifyEvents"), LOCTEXT("NotifyEventsLabel", "Notify Event"), LOCTEXT("NotifyEventsTooltip", "Add an event graph to handle a notify event"), FNewToolMenuDelegate::CreateLambda([SubEntryClass, WorkspaceItemContext, EditorData, Asset](UToolMenu* InToolMenu) { FToolMenuSection& NotifySection = InToolMenu->AddSection(TEXT("NotifyEvents")); auto CreateNewEventGraph = [Asset, EditorData](FName InEventGraphName) { if(!Asset->GetVM()->ContainsEntry(InEventGraphName)) { FScopedTransaction Transaction(LOCTEXT("AddEventGraph", "Add Event Graph")); EditorData->AddEventGraph(InEventGraphName, FRigVMFunction_UserDefinedEvent::StaticStruct()); } }; NotifySection.AddEntry(FToolMenuEntry::InitMenuEntry( TEXT("NewNotifyEvent"), LOCTEXT("AddNewNotifyEventLabel", "Add New Notify Event..."), LOCTEXT("AddNewNotifyEventTooltip", "Add a new notify event as a custom event"), FSlateIcon(), FExecuteAction::CreateLambda([CreateNewEventGraph]() { // Show dialog to enter new track name TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewNotifyLabel", "Notify Name")) .OnTextCommitted_Lambda([CreateNewEventGraph](const FText& InText, ETextCommit::Type InCommitType) { FSlateApplication::Get().DismissAllMenus(); FName NotifyName = *InText.ToString(); CreateNewEventGraph(NotifyName); }); // Show dialog to enter new event name FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup)); }), EUserInterfaceActionType::Button )); FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); TSharedRef<SWidget> PickerWidget = PersonaModule.CreateSkeletonNotifyPicker(FOnNotifyPicked::CreateLambda([CreateNewEventGraph](FName InNotifyName) { FSlateApplication::Get().DismissAllMenus(); CreateNewEventGraph(InNotifyName); })); NotifySection.AddEntry(FToolMenuEntry::InitWidget( TEXT("NotifyEventPicker"), SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ PickerWidget ], FText::GetEmpty(), true, false, true)); })); }), false, FSlateIconFinder::FindIconForClass(SubEntryClass, "ClassIcon.Object"))
```

<a id="sym-339109"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 163 · function

```
UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202(UToolMenu* InToolMenu)
```

Лямбда AST · строки 163–275

```
162 Захват лямбды — [SubEntryClass, WorkspaceItemContext, EditorData, Asset]
164 Объявляет — FToolMenuSection& EventsSection = InToolMenu->AddSection(SubEntryClass->GetFName());
166 Объявляет — static FTextFormat AddEventTooltipFormat(LOCTEXT("AddEventGraphTooltipFormat", "Adds a {0} event graph to this asset"));
168 Объявляет — auto AddEventMenuEntry = [&EventsSection, SubEntryClass, WorkspaceItemContext, EditorData, Asset](FName InEventName, const FText& InLabel, const FText& InTooltip, UScriptStruct* InStruct) { EventsSection.AddMenuEntry( InEventName, InLabel, InTooltip, FSlateIconFinder::FindIconForClass(SubEntryClass, "ClassIcon.Object"), FUIAction( FExecuteAction::CreateWeakLambda(WorkspaceItemContext, [InEventName, SubEntryClass, EditorData, InStruct]() { FScopedTransaction Transaction(LOCTEXT("AddEventGraph", "Add Event Graph")); EditorData->AddEventGraph(InEventName, InStruct); }), FCanExecuteAction::CreateWeakLambda(WorkspaceItemContext, [Asset, InEventName]() { return !Asset->GetVM()->ContainsEntry(InEventName); }) )); };
188 Если (EditorData->IsA<UUAFSystem_EditorData>())
190   Цикл — for(TObjectIterator<UScriptStruct> It; It; ++It)
192     Объявляет — UScriptStruct* Struct = *It;
193     Если (!Struct->IsChildOf(FRigUnit_AnimNextModuleEventBase::StaticStruct()) || Struct == FRigUnit_AnimNextModuleEventBase::StaticStruct())
195       Переходит к следующей итерации — continue;
197     Если (Struct->HasMetaData(FRigVMStruct::HiddenMetaName) || Struct->HasMetaData(FRigVMStruct::AbstractMetaName))
199       Переходит к следующей итерации — continue;
202     Объявляет — TInstancedStruct<FRigUnit_AnimNextModuleEventBase> StructInstance;
203     Вызывает StructInstance.InitializeAsScriptStruct(Struct)
204     Объявляет — FName EventName = StructInstance.Get<FRigUnit_AnimNextModuleEventBase>().GetEventName();
205     Объявляет — FText EventNameText = FText::FromName(EventName);
206     Вызывает AddEventMenuEntry(EventName, EventNameText, FText::Format(AddEventTooltipFormat, EventNameText), Struct)
210 Вызывает AddEventMenuEntry(TEXT("CustomEvent"), LOCTEXT("CustomEventLabel", "Custom Event"), FText::Format(AddEventTooltipFormat, LOCTEXT("CustomEventDisplayNameInline", "custom")), FRigVMFunction_UserDefinedEvent::StaticStruct())
212 Вызывает EventsSection.AddSubMenu( TEXT("NotifyEvents"), LOCTEXT("NotifyEventsLabel", "Notify Event"), LOCTEXT("NotifyEventsTooltip", "Add an event graph to handle a notify event"), FNewToolMenuDelegate::CreateLambda([SubEntryClass, WorkspaceItemContext, EditorData, Asset](UToolMenu* InToolMenu) { FToolMenuSection& NotifySection = InToolMenu->AddSection(TEXT("NotifyEvents")); auto CreateNewEventGraph = [Asset, EditorData](FName InEventGraphName) { if(!Asset->GetVM()->ContainsEntry(InEventGraphName)) { FScopedTransaction Transaction(LOCTEXT("AddEventGraph", "Add Event Graph")); EditorData->AddEventGraph(InEventGraphName, FRigVMFunction_UserDefinedEvent::StaticStruct()); } }; NotifySection.AddEntry(FToolMenuEntry::InitMenuEntry( TEXT("NewNotifyEvent"), LOCTEXT("AddNewNotifyEventLabel", "Add New Notify Event..."), LOCTEXT("AddNewNotifyEventTooltip", "Add a new notify event as a custom event"), FSlateIcon(), FExecuteAction::CreateLambda([CreateNewEventGraph]() { // Show dialog to enter new track name TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewNotifyLabel", "Notify Name")) .OnTextCommitted_Lambda([CreateNewEventGraph](const FText& InText, ETextCommit::Type InCommitType) { FSlateApplication::Get().DismissAllMenus(); FName NotifyName = *InText.ToString(); CreateNewEventGraph(NotifyName); }); // Show dialog to enter new event name FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup)); }), EUserInterfaceActionType::Button )); FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona"); TSharedRef<SWidget> PickerWidget = PersonaModule.CreateSkeletonNotifyPicker(FOnNotifyPicked::CreateLambda([CreateNewEventGraph](FName InNotifyName) { FSlateApplication::Get().DismissAllMenus(); CreateNewEventGraph(InNotifyName); })); NotifySection.AddEntry(FToolMenuEntry::InitWidget( TEXT("NotifyEventPicker"), SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ PickerWidget ], FText::GetEmpty(), true, false, true)); }))
```

<a id="sym-339110"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 169 · function

```
UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890302(FName InEventName, const FText& InLabel, const FText& InTooltip, UScriptStruct* InStruct)
```

Лямбда AST · строки 169–186

```
168 Захват лямбды — [&EventsSection, SubEntryClass, WorkspaceItemContext, EditorData, Asset]
170 Вызывает EventsSection.AddMenuEntry( InEventName, InLabel, InTooltip, FSlateIconFinder::FindIconForClass(SubEntryClass, "ClassIcon.Object"), FUIAction( FExecuteAction::CreateWeakLambda(WorkspaceItemContext, [InEventName, SubEntryClass, EditorData, InStruct]() { FScopedTransaction Transaction(LOCTEXT("AddEventGraph", "Add Event Graph")); EditorData->AddEventGraph(InEventName, InStruct); }), FCanExecuteAction::CreateWeakLambda(WorkspaceItemContext, [Asset, InEventName]() { return !Asset->GetVM()->ContainsEntry(InEventName); }) ))
```

<a id="sym-339111"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890302::__anonfccdb4890402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 177 · function

```
UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890302::__anonfccdb4890402()
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — [InEventName, SubEntryClass, EditorData, InStruct]
178 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddEventGraph", "Add Event Graph"));
179 Вызывает EditorData->AddEventGraph(InEventName, InStruct)
```

<a id="sym-339112"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890302::__anonfccdb4890502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 182 · function

```
UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890302::__anonfccdb4890502()
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [Asset, InEventName]
183 Возвращает !Asset->GetVM()->ContainsEntry(InEventName)
```

<a id="sym-339113"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 217 · function

```
UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890602(UToolMenu* InToolMenu)
```

Лямбда AST · строки 217–274

```
216 Захват лямбды — [SubEntryClass, WorkspaceItemContext, EditorData, Asset]
218 Объявляет — FToolMenuSection& NotifySection = InToolMenu->AddSection(TEXT("NotifyEvents"));
220 Объявляет — auto CreateNewEventGraph = [Asset, EditorData](FName InEventGraphName) { if(!Asset->GetVM()->ContainsEntry(InEventGraphName)) { FScopedTransaction Transaction(LOCTEXT("AddEventGraph", "Add Event Graph")); EditorData->AddEventGraph(InEventGraphName, FRigVMFunction_UserDefinedEvent::StaticStruct()); } };
229 Вызывает NotifySection.AddEntry(FToolMenuEntry::InitMenuEntry( TEXT("NewNotifyEvent"), LOCTEXT("AddNewNotifyEventLabel", "Add New Notify Event..."), LOCTEXT("AddNewNotifyEventTooltip", "Add a new notify event as a custom event"), FSlateIcon(), FExecuteAction::CreateLambda([CreateNewEventGraph]() { // Show dialog to enter new track name TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewNotifyLabel", "Notify Name")) .OnTextCommitted_Lambda([CreateNewEventGraph](const FText& InText, ETextCommit::Type InCommitType) { FSlateApplication::Get().DismissAllMenus(); FName NotifyName = *InText.ToString(); CreateNewEventGraph(NotifyName); }); // Show dialog to enter new event name FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup)); }), EUserInterfaceActionType::Button ))
258 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
259 Объявляет — TSharedRef<SWidget> PickerWidget = PersonaModule.CreateSkeletonNotifyPicker(FOnNotifyPicked::CreateLambda([CreateNewEventGraph](FName InNotifyName) { FSlateApplication::Get().DismissAllMenus(); CreateNewEventGraph(InNotifyName); }));
264 Вызывает NotifySection.AddEntry(FToolMenuEntry::InitWidget( TEXT("NotifyEventPicker"), SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ PickerWidget ], FText::GetEmpty(), true, false, true))
```

<a id="sym-339114"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890602::__anonfccdb4890702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 221 · function

```
UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890602::__anonfccdb4890702(FName InEventGraphName)
```

Лямбда AST · строки 221–227

```
220 Захват лямбды — [Asset, EditorData]
222 Если (!Asset->GetVM()->ContainsEntry(InEventGraphName))
224   Объявляет — FScopedTransaction Transaction(LOCTEXT("AddEventGraph", "Add Event Graph"));
225   Вызывает EditorData->AddEventGraph(InEventGraphName, FRigVMFunction_UserDefinedEvent::StaticStruct())
```

<a id="sym-339115"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890602::__anonfccdb4890802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 235 · function

```
UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890602::__anonfccdb4890802()
```

Лямбда AST · строки 235–254

```
234 Захват лямбды — [CreateNewEventGraph]
237 Объявляет — TSharedRef<STextEntryPopup> TextEntry = SNew(STextEntryPopup) .Label(LOCTEXT("NewNotifyLabel", "Notify Name")) .OnTextCommitted_Lambda([CreateNewEventGraph](const FText& InText, ETextCommit::Type InCommitType) { FSlateApplication::Get().DismissAllMenus(); FName NotifyName = *InText.ToString(); CreateNewEventGraph(NotifyName); });
248 Вызывает FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), TextEntry, FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect( FPopupTransitionEffect::TypeInPopup))
```

<a id="sym-339116"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890602::__anonfccdb4890802::__anonfccdb4890902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 241 · function

```
UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890602::__anonfccdb4890802::__anonfccdb4890902(const FText& InText, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 241–245

```
240 Захват лямбды — [CreateNewEventGraph]
242 Вызывает FSlateApplication::Get().DismissAllMenus()
243 Объявляет — FName NotifyName = *InText.ToString();
244 Вызывает CreateNewEventGraph(NotifyName)
```

<a id="sym-339117"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890602::__anonfccdb4890a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 260 · function

```
UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions::__anonfccdb4890102::__anonfccdb4890202::__anonfccdb4890602::__anonfccdb4890a02(FName InNotifyName)
```

Лямбда AST · строки 260–263

```
259 Захват лямбды — [CreateNewEventGraph]
261 Вызывает FSlateApplication::Get().DismissAllMenus()
262 Вызывает CreateNewEventGraph(InNotifyName)
```

<a id="sym-339118"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::UnregisterToolMenuExtensions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.cpp, строка 283 · function

```
void UE::UAF::Editor::FAnimNextAssetItemDetails::UnregisterToolMenuExtensions()
```

AST · строки 283–289

```
285 Если (UToolMenus* ToolMenus = UToolMenus::Get())
287   Вызывает ToolMenus->UnregisterOwnerByName("FAnimNextAssetItemDetails")
```

<a id="sym-339119"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::FAnimNextAssetItemDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.h, строка 16 · prototype

```
UE::UAF::Editor::FAnimNextAssetItemDetails::FAnimNextAssetItemDetails()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339120"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.h, строка 18 · prototype

```
const FSlateBrush * UE::UAF::Editor::FAnimNextAssetItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339105)

<a id="sym-339121"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::HandleDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.h, строка 19 · prototype

```
bool UE::UAF::Editor::FAnimNextAssetItemDetails::HandleDoubleClick(const FToolMenuContext & ToolMenuContext) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339106)

<a id="sym-339122"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.h, строка 21 · prototype

```
void UE::UAF::Editor::FAnimNextAssetItemDetails::RegisterToolMenuExtensions()
```

[Разбор связанной реализации](symbols-0340.md#sym-339107)

<a id="sym-339123"></a>

## UE::UAF::Editor::FAnimNextAssetItemDetails::UnregisterToolMenuExtensions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/AnimNextAssetItemDetails.h, строка 22 · prototype

```
void UE::UAF::Editor::FAnimNextAssetItemDetails::UnregisterToolMenuExtensions()
```

[Разбор связанной реализации](symbols-0340.md#sym-339118)

<a id="sym-339124"></a>

## FAnimNextSchemaAction::FAnimNextSchemaAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 23 · prototype

```
FAnimNextSchemaAction::FAnimNextSchemaAction()
```

Явное объявление · строки 23–23

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339125"></a>

## FAnimNextSchemaAction::FAnimNextSchemaAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 25 · function

```
FAnimNextSchemaAction::FAnimNextSchemaAction(FText InNodeCategory,FText InMenuDesc,FText InToolTip,FText InKeywords=FText::GetEmpty ())
```

AST · строки 25–28

```
26 Инициализирует — : FEdGraphSchemaAction(MoveTemp(InNodeCategory), MoveTemp(InMenuDesc), MoveTemp(InToolTip), 0, MoveTemp(InKeywords))
27 Пустое тело функции.
```

<a id="sym-339126"></a>

## FAnimNextSchemaAction::GetIconBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 30 · prototype

```
UE_API const FSlateBrush * FAnimNextSchemaAction::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339659)

<a id="sym-339127"></a>

## FAnimNextSchemaAction::GetIconColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 32 · prototype

```
UE_API const FLinearColor & FAnimNextSchemaAction::GetIconColor() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339660)

<a id="sym-339128"></a>

## FAnimNextSchemaAction_RigUnit::FAnimNextSchemaAction_RigUnit

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 40 · prototype

```
FAnimNextSchemaAction_RigUnit::FAnimNextSchemaAction_RigUnit()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339129"></a>

## FAnimNextSchemaAction_RigUnit::FAnimNextSchemaAction_RigUnit

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 42 · function

```
FAnimNextSchemaAction_RigUnit::FAnimNextSchemaAction_RigUnit(const TSubclassOf<URigVMUnitNode> & InNodeClass,UScriptStruct * InStructTemplate,FText InNodeCategory,FText InMenuDesc,FText InToolTip,FText InKeywords=FText::GetEmpty ())
```

AST · строки 42–46

```
43 Инициализирует — : FAnimNextSchemaAction(InNodeCategory, InMenuDesc, InToolTip, InKeywords) , StructTemplate(InStructTemplate) , NodeClass(InNodeClass)
46 Пустое тело функции.
```

<a id="sym-339130"></a>

## FAnimNextSchemaAction_RigUnit::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 49 · prototype

```
UE_API UEdGraphNode * FAnimNextSchemaAction_RigUnit::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0340.md#sym-339661)

Комментарий исходника

```
FEdGraphSchemaAction Interface
```

<a id="sym-339131"></a>

## FAnimNextSchemaAction_RigUnit::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 50 · function

```
UEdGraphNode * FAnimNextSchemaAction_RigUnit::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 50–50

```
50 Возвращает nullptr
```

<a id="sym-339132"></a>

## FAnimNextSchemaAction_DispatchFactory::FAnimNextSchemaAction_DispatchFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 64 · prototype

```
FAnimNextSchemaAction_DispatchFactory::FAnimNextSchemaAction_DispatchFactory()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339133"></a>

## FAnimNextSchemaAction_DispatchFactory::FAnimNextSchemaAction_DispatchFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 66 · function

```
FAnimNextSchemaAction_DispatchFactory::FAnimNextSchemaAction_DispatchFactory(FName InNotation,FText InNodeCategory,FText InMenuDesc,FText InToolTip,FText InKeywords=FText::GetEmpty ())
```

AST · строки 66–69

```
67 Инициализирует — : FAnimNextSchemaAction(InNodeCategory, InMenuDesc, InToolTip, InKeywords) , Notation(InNotation)
69 Пустое тело функции.
```

<a id="sym-339134"></a>

## FAnimNextSchemaAction_DispatchFactory::GetIconBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 71 · prototype

```
const FSlateBrush * FAnimNextSchemaAction_DispatchFactory::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339662)

<a id="sym-339135"></a>

## FAnimNextSchemaAction_DispatchFactory::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 74 · prototype

```
UEdGraphNode * FAnimNextSchemaAction_DispatchFactory::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0340.md#sym-339663)

Комментарий исходника

```
FEdGraphSchemaAction Interface
```

<a id="sym-339136"></a>

## FAnimNextSchemaAction_DispatchFactory::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 75 · function

```
UEdGraphNode * FAnimNextSchemaAction_DispatchFactory::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 75–75

```
75 Возвращает nullptr
```

<a id="sym-339137"></a>

## FAnimNextSchemaAction_Variable::FAnimNextSchemaAction_Variable

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 95 · prototype

```
FAnimNextSchemaAction_Variable::FAnimNextSchemaAction_Variable()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339138"></a>

## FAnimNextSchemaAction_Variable::FAnimNextSchemaAction_Variable

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 97 · prototype

```
UE_API FAnimNextSchemaAction_Variable::FAnimNextSchemaAction_Variable(FName InName,const UObject * InSourceObject,const FAnimNextParamType & InType,const EVariableAccessorChoice InVariableAccessorChoice)
```

[Разбор связанной реализации](symbols-0340.md#sym-339664)

<a id="sym-339139"></a>

## FAnimNextSchemaAction_Variable::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 100 · prototype

```
UE_API UEdGraphNode * FAnimNextSchemaAction_Variable::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0340.md#sym-339668)

Комментарий исходника

```
FEdGraphSchemaAction Interface
```

<a id="sym-339140"></a>

## FAnimNextSchemaAction_Variable::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 101 · function

```
UEdGraphNode * FAnimNextSchemaAction_Variable::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 101–101

```
101 Возвращает nullptr
```

<a id="sym-339141"></a>

## FAnimNextSchemaAction_Variable::GetIconBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 103 · prototype

```
UE_API const FSlateBrush * FAnimNextSchemaAction_Variable::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339665)

<a id="sym-339142"></a>

## FAnimNextSchemaAction_Variable::GetIconColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 105 · prototype

```
UE_API const FLinearColor & FAnimNextSchemaAction_Variable::GetIconColor() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339666)

<a id="sym-339143"></a>

## FAnimNextSchemaAction_Variable::SetVariableAccessorChoice

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 107 · prototype

```
UE_API void FAnimNextSchemaAction_Variable::SetVariableAccessorChoice(EVariableAccessorChoice InVariableAccessorChoice,bool bUpdateSearchData=false)
```

[Разбор связанной реализации](symbols-0340.md#sym-339667)

<a id="sym-339144"></a>

## FAnimNextSchemaAction_AddComment::FAnimNextSchemaAction_AddComment

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 123 · prototype

```
FAnimNextSchemaAction_AddComment::FAnimNextSchemaAction_AddComment()
```

[Разбор связанной реализации](symbols-0340.md#sym-339673)

<a id="sym-339145"></a>

## FAnimNextSchemaAction_AddComment::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 126 · prototype

```
UEdGraphNode * FAnimNextSchemaAction_AddComment::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0340.md#sym-339674)

Комментарий исходника

```
FEdGraphSchemaAction Interface
```

<a id="sym-339146"></a>

## FAnimNextSchemaAction_AddComment::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 127 · function

```
UEdGraphNode * FAnimNextSchemaAction_AddComment::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 127–127

```
127 Возвращает nullptr
```

<a id="sym-339147"></a>

## FAnimNextSchemaAction_AddComment::GetIconBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 129 · prototype

```
const FSlateBrush * FAnimNextSchemaAction_AddComment::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339675)

<a id="sym-339148"></a>

## FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 137 · prototype

```
FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function()
```

Явное объявление · строки 137–137

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339149"></a>

## FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 139 · prototype

```
FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function(const FRigVMGraphFunctionHeader & InReferencedPublicFunctionHeader,const FText & InNodeCategory,const FText & InMenuDesc,const FText & InToolTip,const FText & InKeywords=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0340.md#sym-339676)

<a id="sym-339150"></a>

## FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 140 · prototype

```
FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function(const URigVMLibraryNode * InFunctionLibraryNode,const FText & InNodeCategory,const FText & InMenuDesc,const FText & InToolTip,const FText & InKeywords=FText::GetEmpty ())
```

[Разбор связанной реализации](symbols-0340.md#sym-339677)

<a id="sym-339151"></a>

## FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 142 · prototype

```
FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function(const URigVMLibraryNode * InFunctionLibraryNode)
```

[Разбор связанной реализации](symbols-0340.md#sym-339678)

<a id="sym-339152"></a>

## FAnimNextSchemaAction_Function::GetIconBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 144 · prototype

```
const FSlateBrush * FAnimNextSchemaAction_Function::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339679)

<a id="sym-339153"></a>

## FAnimNextSchemaAction_Function::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 147 · prototype

```
UEdGraphNode * FAnimNextSchemaAction_Function::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0340.md#sym-339680)

Комментарий исходника

```
FEdGraphSchemaAction Interface
```

<a id="sym-339154"></a>

## FAnimNextSchemaAction_Function::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 148 · function

```
UEdGraphNode * FAnimNextSchemaAction_Function::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 148–148

```
148 Возвращает nullptr
```

<a id="sym-339155"></a>

## FAnimNextSchemaAction_PromoteToVariable::FAnimNextSchemaAction_PromoteToVariable

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 169 · prototype

```
FAnimNextSchemaAction_PromoteToVariable::FAnimNextSchemaAction_PromoteToVariable()
```

[Разбор связанной реализации](symbols-0340.md#sym-339681)

<a id="sym-339156"></a>

## FAnimNextSchemaAction_PromoteToVariable::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 172 · prototype

```
UEdGraphNode * FAnimNextSchemaAction_PromoteToVariable::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode=true)
```

[Разбор связанной реализации](symbols-0340.md#sym-339682)

Комментарий исходника

```
FEdGraphSchemaAction Interface
```

<a id="sym-339157"></a>

## FAnimNextSchemaAction_PromoteToVariable::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 173 · function

```
UEdGraphNode * FAnimNextSchemaAction_PromoteToVariable::PerformAction(UEdGraph * ParentGraph,UEdGraphPin * FromPin,const FVector2f & Location,bool bSelectNewNode=true)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 173–173

```
173 Возвращает nullptr
```

<a id="sym-339158"></a>

## FAnimNextSchemaAction_PromoteToVariable::GetIconBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/GraphEditorSchemaActions.h, строка 175 · prototype

```
const FSlateBrush * FAnimNextSchemaAction_PromoteToVariable::GetIconBrush() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339683)

<a id="sym-339159"></a>

## UE::UAF::Editor::SActionMenu::DECLARE_DELEGATE_TwoParams

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SActionMenu.h, строка 47 · prototype

```
UE::UAF::Editor::SActionMenu::DECLARE_DELEGATE_TwoParams(FCollectAllGraphActions,FGraphContextMenuBuilder &,const FActionMenuContextData &)
```

Явное объявление · строки 47–47

```
Объявляет одноадресный делегат. Аргументы объявления — (FCollectAllGraphActions,FGraphContextMenuBuilder &,const FActionMenuContextData &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-339160"></a>

## UE::UAF::Editor::SActionMenu::DECLARE_DELEGATE_ThreeParams

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SActionMenu.h, строка 50 · prototype

```
UE::UAF::Editor::SActionMenu::DECLARE_DELEGATE_ThreeParams(FClosedReason,bool,bool,bool)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FClosedReason,bool,bool,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:66  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-339161"></a>

## UE::UAF::Editor::SActionMenu::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SActionMenu.h, строка 52 · function

```
UE::UAF::Editor::SActionMenu::SLATE_BEGIN_ARGS(SActionMenu)
```

AST · строки 52–55

```
53 Инициализирует — : _NewNodePosition(FVector2D::ZeroVector) , _AutoExpandActionMenu(false)
55 Пустое тело функции.
```

<a id="sym-339162"></a>

## UE::UAF::Editor::SActionMenu::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SActionMenu.h, строка 57 · prototype

```
UE::UAF::Editor::SActionMenu::SLATE_ARGUMENT(FVector2D,NewNodePosition)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-339163"></a>

## UE::UAF::Editor::SActionMenu::GetFilterTextBox

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SActionMenu.h, строка 70 · prototype

```
TSharedRef<SEditableTextBox> UE::UAF::Editor::SActionMenu::GetFilterTextBox()
```

[Разбор связанной реализации](symbols-0340.md#sym-339958)

<a id="sym-339164"></a>

## UE::UAF::Editor::SActionMenu::OnActionSelected

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SActionMenu.h, строка 73 · prototype

```
void UE::UAF::Editor::SActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

[Разбор связанной реализации](symbols-0340.md#sym-339960)

<a id="sym-339165"></a>

## UE::UAF::Editor::SActionMenu::OnCreateWidgetForAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SActionMenu.h, строка 75 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::SActionMenu::OnCreateWidgetForAction(struct FCreateWidgetForActionData * const InCreateData)
```

[Разбор связанной реализации](symbols-0340.md#sym-339959)

<a id="sym-339166"></a>

## UE::UAF::Editor::SActionMenu::CollectAllActions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SActionMenu.h, строка 78 · prototype

```
void UE::UAF::Editor::SActionMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

[Разбор связанной реализации](symbols-0340.md#sym-339957)

Комментарий исходника

```
Callback used to populate all actions list in SGraphActionMenu
```

<a id="sym-339167"></a>

## UE::UAF::Editor::SActionMenu::CollectAllAnimNextGraphActions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SActionMenu.h, строка 80 · prototype

```
void UE::UAF::Editor::SActionMenu::CollectAllAnimNextGraphActions(FGraphContextMenuBuilder & MenuBuilder) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339953)

<a id="sym-339168"></a>

## UE::UAF::Editor::SCategoryHeaderTableRow::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SCategoryTableRow.h, строка 20 · function

```
UE::UAF::Editor::SCategoryHeaderTableRow::SLATE_BEGIN_ARGS(SCategoryHeaderTableRow)
```

AST · строки 20–22

```
21 Инициализирует — : _Padding(FMargin(0.0f, 2.0f, .0f, 0.0f))
22 Пустое тело функции.
```

<a id="sym-339169"></a>

## UE::UAF::Editor::SCategoryHeaderTableRow::SLATE_DEFAULT_SLOT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SCategoryTableRow.h, строка 23 · function

```
UE::UAF::Editor::SCategoryHeaderTableRow::SLATE_DEFAULT_SLOT(typename SCategoryHeaderTableRow::FArguments,Content)
```

Границы Ctags с фрагментами · строки 23–59

```
29 Операция — STableRow<ItemType>::ChildSlot .Padding(InArgs._Padding) [ SAssignNew(ContentBorder, SBorder) .BorderImage(this, &SCategoryHeaderTableRow::GetBackgroundImage) .Padding(FMargin(3.0f, 5.0f)) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(5.0f) .AutoWidth() [ SNew(SExpanderArrow, STableRow< ItemType >::SharedThis(this)) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ InArgs._Content.Widget ] ] ]
53 Фрагмент с неоднозначным синтаксисом — STableRow < ItemType >::ConstructInternal( typename STableRow< ItemType >::FArguments() .Style(FAppStyle::Get(), "DetailsView.TreeView.TableRow") .ShowSelection(false), InOwnerTableView )
58 Операция — ;
```

<a id="sym-339170"></a>

## UE::UAF::Editor::SCategoryHeaderTableRow::GetBackgroundImage

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SCategoryTableRow.h, строка 61 · function

```
const FSlateBrush * UE::UAF::Editor::SCategoryHeaderTableRow::GetBackgroundImage() const
```

AST · строки 61–71

```
63 Если (STableRow<ItemType>::IsHovered())
65   Возвращает FAppStyle::Get().GetBrush("Brushes.Secondary")
67 Иначе
69   Возвращает FAppStyle::Get().GetBrush("Brushes.Header")
```

<a id="sym-339171"></a>

## UE::UAF::Editor::SCategoryHeaderTableRow::SetContent

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SCategoryTableRow.h, строка 73 · function

```
void UE::UAF::Editor::SCategoryHeaderTableRow::SetContent(TSharedRef<SWidget> InContent)
```

Передаёт управление ContentBorder->SetContent с аргументами InContent. Сам вызов записан как отдельная инструкция.

AST · строки 73–76

```
75 Вызывает ContentBorder->SetContent(InContent)
```

<a id="sym-339172"></a>

## UE::UAF::Editor::SCategoryHeaderTableRow::SetRowContent

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SCategoryTableRow.h, строка 78 · function

```
void UE::UAF::Editor::SCategoryHeaderTableRow::SetRowContent(TSharedRef<SWidget> InContent)
```

Передаёт управление ContentBorder->SetContent с аргументами InContent. Сам вызов записан как отдельная инструкция.

AST · строки 78–81

```
80 Вызывает ContentBorder->SetContent(InContent)
```

<a id="sym-339173"></a>

## UE::UAF::Editor::SCategoryHeaderTableRow::GetBorder

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SCategoryTableRow.h, строка 83 · function

```
const FSlateBrush * UE::UAF::Editor::SCategoryHeaderTableRow::GetBorder() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 83–86

```
85 Возвращает nullptr
```

<a id="sym-339174"></a>

## UE::UAF::Editor::SCategoryHeaderTableRow::OnMouseButtonDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SCategoryTableRow.h, строка 88 · function

```
FReply UE::UAF::Editor::SCategoryHeaderTableRow::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 88–99

```
90 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
92   Вызывает STableRow<ItemType>::ToggleExpansion()
93   Возвращает FReply::Handled()
95 Иначе
97   Возвращает FReply::Unhandled()
```

<a id="sym-339175"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SRigVMFunctionPicker.h, строка 32 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::SLATE_BEGIN_ARGS(SRigVMFunctionPicker)
```

AST · строки 32–37

```
33 Инициализирует — : _AllowNew(true) , _AllowClear(true) , _ContentOnly(false) , _IsContextSensitive(true)
37 Пустое тело функции.
```

<a id="sym-339176"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::SLATE_ARGUMENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SRigVMFunctionPicker.h, строка 40 · prototype

```
UE::UAF::Editor::SRigVMFunctionPicker::SLATE_ARGUMENT(FAssetData,CurrentAsset)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The 'current' asset, used for accessing private functions
```

<a id="sym-339177"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::RequestRefreshEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SRigVMFunctionPicker.h, строка 82 · prototype

```
void UE::UAF::Editor::SRigVMFunctionPicker::RequestRefreshEntries()
```

[Разбор связанной реализации](symbols-0340.md#sym-339974)

Комментарий исходника

```
Requests a refresh of the dropdown menu contents
```

<a id="sym-339178"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::RefreshEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SRigVMFunctionPicker.h, строка 85 · prototype

```
void UE::UAF::Editor::SRigVMFunctionPicker::RefreshEntries()
```

[Разбор связанной реализации](symbols-0340.md#sym-339976)

Комментарий исходника

```
Refreshes the dropdown menu contents
```

<a id="sym-339179"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::FEntry::FEntry

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SRigVMFunctionPicker.h, строка 97 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::FEntry::FEntry(EEntryType InType)
```

AST · строки 97–99

```
98 Инициализирует — : Type(InType)
99 Пустое тело функции.
```

<a id="sym-339180"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::FFunctionEntry::FFunctionEntry

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SRigVMFunctionPicker.h, строка 109 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::FFunctionEntry::FFunctionEntry()
```

AST · строки 109–111

```
110 Инициализирует — : FEntry(EEntryType::Function)
111 Пустое тело функции.
```

<a id="sym-339181"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::FAssetEntry::FAssetEntry

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SRigVMFunctionPicker.h, строка 121 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::FAssetEntry::FAssetEntry()
```

AST · строки 121–123

```
122 Инициализирует — : FEntry(EEntryType::Asset)
123 Пустое тело функции.
```

<a id="sym-339182"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::FNewFunctionEntry::FNewFunctionEntry

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SRigVMFunctionPicker.h, строка 132 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::FNewFunctionEntry::FNewFunctionEntry()
```

AST · строки 132–134

```
133 Инициализирует — : FEntry(EEntryType::NewFunction)
134 Пустое тело функции.
```

<a id="sym-339183"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::FNoneEntry::FNoneEntry

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Common/SRigVMFunctionPicker.h, строка 139 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::FNoneEntry::FNoneEntry()
```

AST · строки 139–141

```
140 Инициализирует — : FEntry(EEntryType::None)
141 Пустое тело функции.
```

<a id="sym-339184"></a>

## UE::UAF::Editor::FUtils::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/EditorUtils.h, строка 28 · prototype

```
FName UE::UAF::Editor::FUtils::ValidateName(const UObject * InObject,const FString & InName)
```

[Разбор связанной реализации](symbols-0341.md#sym-340106)

<a id="sym-339185"></a>

## UE::UAF::Editor::FUtils::GetAllEntryNames

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/EditorUtils.h, строка 30 · prototype

```
void UE::UAF::Editor::FUtils::GetAllEntryNames(const UUAFRigVMAssetEditorData * InEditorData,TSet<FName> & OutNames)
```

[Разбор связанной реализации](symbols-0341.md#sym-340105)

<a id="sym-339186"></a>

## UE::UAF::Editor::FUtils::GetParameterTypeFromMetaData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/EditorUtils.h, строка 32 · prototype

```
FAnimNextParamType UE::UAF::Editor::FUtils::GetParameterTypeFromMetaData(const FStringView & InStringView)
```

[Разбор связанной реализации](symbols-0341.md#sym-340110)

<a id="sym-339187"></a>

## UE::UAF::Editor::FUtils::GetFilteredVariableTypeTree

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/EditorUtils.h, строка 34 · prototype

```
void UE::UAF::Editor::FUtils::GetFilteredVariableTypeTree(TArray<TSharedPtr<UEdGraphSchema_K2::FPinTypeTreeInfo>> & TypeTree,ETypeTreeFilter TypeTreeFilter)
```

[Разбор связанной реализации](symbols-0341.md#sym-340112)

<a id="sym-339188"></a>

## UE::UAF::Editor::FUtils::IsValidParameterNameString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/EditorUtils.h, строка 36 · prototype

```
bool UE::UAF::Editor::FUtils::IsValidParameterNameString(FStringView InStringView,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0341.md#sym-340113)

<a id="sym-339189"></a>

## UE::UAF::Editor::FUtils::IsValidParameterName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/EditorUtils.h, строка 38 · prototype

```
bool UE::UAF::Editor::FUtils::IsValidParameterName(const FName InName,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0341.md#sym-340114)

<a id="sym-339190"></a>

## UE::UAF::Editor::FUtils::IsValidParameterNameForEntry

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/EditorUtils.h, строка 40 · prototype

```
bool UE::UAF::Editor::FUtils::IsValidParameterNameForEntry(const UAnimNextVariableEntry * Entry,const FText & InNewName,FText & OutErrorText)
```

[Разбор связанной реализации](symbols-0341.md#sym-340115)

<a id="sym-339191"></a>

## UE::UAF::Editor::FUtils::AddSchemaRigUnitAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/EditorUtils.h, строка 42 · prototype

```
bool UE::UAF::Editor::FUtils::AddSchemaRigUnitAction(const TSubclassOf<URigVMUnitNode> & UnitNodeClass,UScriptStruct * Struct,const FRigVMFunction & Function,FGraphContextMenuBuilder & InContexMenuBuilder)
```

[Разбор связанной реализации](symbols-0341.md#sym-340116)

<a id="sym-339192"></a>

## UE::UAF::Editor::FUtils::GetRigUnitStructMetadata

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/EditorUtils.h, строка 44 · prototype

```
void UE::UAF::Editor::FUtils::GetRigUnitStructMetadata(const UScriptStruct * Struct,FString & OutCategoryMetadata,FString & OutDisplayNameMetadata,FString & OutMenuDescSuffixMetadata)
```

[Разбор связанной реализации](symbols-0341.md#sym-340117)

<a id="sym-339193"></a>

## UE::UAF::Editor::FTraitStackData::FTraitStackData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/ITraitStackEditor.h, строка 25 · prototype

```
UE::UAF::Editor::FTraitStackData::FTraitStackData()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339194"></a>

## UE::UAF::Editor::FTraitStackData::FTraitStackData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/ITraitStackEditor.h, строка 27 · function

```
UE::UAF::Editor::FTraitStackData::FTraitStackData(const TWeakObjectPtr<UAnimNextEdGraphNode> & InEdGraphNodeWeak)
```

AST · строки 27–29

```
28 Инициализирует — : EdGraphNodeWeak(InEdGraphNodeWeak)
29 Пустое тело функции.
```

<a id="sym-339195"></a>

## UE::UAF::Editor::ITraitStackEditor::~ITraitStackEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/ITraitStackEditor.h, строка 40 · prototype

```
UE::UAF::Editor::ITraitStackEditor::~ITraitStackEditor()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339196"></a>

## UE::UAF::Editor::ITraitStackEditor::SetTraitData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/ITraitStackEditor.h, строка 43 · prototype

```
void UE::UAF::Editor::ITraitStackEditor::SetTraitData(const TSharedRef<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditor,const FTraitStackData & InTraitStackData)
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-339197"></a>

## UE::UAF::Editor::ITraitStackEditor::CreateTraitHeaderWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/ITraitStackEditor.h, строка 46 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::ITraitStackEditor::CreateTraitHeaderWidget(IDetailCategoryBuilder & InCategory,IDetailPropertyRow & InPropertyRow,URigVMController * InController)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-339198"></a>

## UE::UAF::Editor::ITraitStackEditor::CreateTraitStackHeaderWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/ITraitStackEditor.h, строка 49 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::ITraitStackEditor::CreateTraitStackHeaderWidget(IDetailCategoryBuilder & InCategory,URigVMController * InController)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-339199"></a>

## UUAFSystemFactory::UUAFSystemFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Module/AnimNextModuleFactory.h, строка 14 · prototype

```
UUAFSystemFactory::UUAFSystemFactory()
```

[Разбор связанной реализации](symbols-0341.md#sym-340323)

<a id="sym-339200"></a>

## UUAFSystemFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Module/AnimNextModuleFactory.h, строка 16 · prototype

```
bool UUAFSystemFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0341.md#sym-340324)

<a id="sym-339201"></a>

## UUAFSystemFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Module/AnimNextModuleFactory.h, строка 17 · prototype

```
UObject * UUAFSystemFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0341.md#sym-340325)

<a id="sym-339202"></a>

## UUAFSystemFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Module/AnimNextModuleFactory.h, строка 18 · function

```
UObject * UUAFSystemFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-339203"></a>

## UAbstractSkeletonSetBindingFactory::UAbstractSkeletonSetBindingFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAF/AbstractSkeleton/SetBindingFactory.h, строка 15 · prototype

```
UAbstractSkeletonSetBindingFactory::UAbstractSkeletonSetBindingFactory()
```

[Разбор связанной реализации](symbols-0342.md#sym-341130)

<a id="sym-339204"></a>

## UAbstractSkeletonSetBindingFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAF/AbstractSkeleton/SetBindingFactory.h, строка 17 · prototype

```
bool UAbstractSkeletonSetBindingFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0342.md#sym-341131)

<a id="sym-339205"></a>

## UAbstractSkeletonSetBindingFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAF/AbstractSkeleton/SetBindingFactory.h, строка 18 · prototype

```
UObject * UAbstractSkeletonSetBindingFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0342.md#sym-341132)

<a id="sym-339206"></a>

## UAbstractSkeletonSetBindingFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAF/AbstractSkeleton/SetBindingFactory.h, строка 19 · function

```
UObject * UAbstractSkeletonSetBindingFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-339207"></a>

## UAbstractSkeletonSetCollectionFactory::UAbstractSkeletonSetCollectionFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAF/AbstractSkeleton/SetCollectionFactory.h, строка 15 · prototype

```
UAbstractSkeletonSetCollectionFactory::UAbstractSkeletonSetCollectionFactory()
```

[Разбор связанной реализации](symbols-0342.md#sym-341154)

<a id="sym-339208"></a>

## UAbstractSkeletonSetCollectionFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAF/AbstractSkeleton/SetCollectionFactory.h, строка 17 · prototype

```
bool UAbstractSkeletonSetCollectionFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0342.md#sym-341155)

<a id="sym-339209"></a>

## UAbstractSkeletonSetCollectionFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAF/AbstractSkeleton/SetCollectionFactory.h, строка 18 · prototype

```
UObject * UAbstractSkeletonSetCollectionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0342.md#sym-341156)

<a id="sym-339210"></a>

## UAbstractSkeletonSetCollectionFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAF/AbstractSkeleton/SetCollectionFactory.h, строка 19 · function

```
UObject * UAbstractSkeletonSetCollectionFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-339211"></a>

## FUAFStyle::Get

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAFStyle.h, строка 12 · prototype

```
UE_API FUAFStyle & FUAFStyle::Get()
```

[Разбор связанной реализации](symbols-0342.md#sym-341398)

<a id="sym-339212"></a>

## FUAFStyle::FUAFStyle

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAFStyle.h, строка 15 · prototype

```
UE_API FUAFStyle::FUAFStyle()
```

[Разбор связанной реализации](symbols-0342.md#sym-341390)

<a id="sym-339213"></a>

## FUAFStyle::~FUAFStyle

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAFStyle.h, строка 16 · prototype

```
UE_API FUAFStyle::~FUAFStyle()
```

[Разбор связанной реализации](symbols-0342.md#sym-341391)

<a id="sym-339214"></a>

## FUAFStyle::InResources

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAFStyle.h, строка 19 · prototype

```
UE_API FString FUAFStyle::InResources(const FString & RelativePath)
```

[Разбор связанной реализации](symbols-0342.md#sym-341399)

Комментарий исходника

```
Resolve path relative to plugin's resources directory
```

<a id="sym-339215"></a>

## FUAFStyle::SetClassIcons

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAFStyle.h, строка 21 · prototype

```
UE_API void FUAFStyle::SetClassIcons()
```

[Разбор связанной реализации](symbols-0342.md#sym-341392)

<a id="sym-339216"></a>

## FUAFStyle::SetVariablesOutlinerStyles

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAFStyle.h, строка 23 · prototype

```
UE_API void FUAFStyle::SetVariablesOutlinerStyles()
```

[Разбор связанной реализации](symbols-0342.md#sym-341393)

<a id="sym-339217"></a>

## FUAFStyle::SetTraitStyles

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAFStyle.h, строка 25 · prototype

```
UE_API void FUAFStyle::SetTraitStyles()
```

[Разбор связанной реализации](symbols-0342.md#sym-341394)

<a id="sym-339218"></a>

## FUAFStyle::SetAssetWizardStyles

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAFStyle.h, строка 27 · prototype

```
UE_API void FUAFStyle::SetAssetWizardStyles()
```

[Разбор связанной реализации](symbols-0342.md#sym-341395)

<a id="sym-339219"></a>

## FUAFStyle::SetSetBindingStyles

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAFStyle.h, строка 29 · prototype

```
UE_API void FUAFStyle::SetSetBindingStyles()
```

[Разбор связанной реализации](symbols-0342.md#sym-341396)

<a id="sym-339220"></a>

## FUAFStyle::SetBlendProfileStyles

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/UAFStyle.h, строка 31 · prototype

```
UE_API void FUAFStyle::SetBlendProfileStyles()
```

[Разбор связанной реализации](symbols-0342.md#sym-341397)

<a id="sym-339221"></a>

## UUAFSharedVariablesFactory::UUAFSharedVariablesFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Variables/AnimNextSharedVariablesFactory.h, строка 15 · prototype

```
UUAFSharedVariablesFactory::UUAFSharedVariablesFactory()
```

[Разбор связанной реализации](symbols-0342.md#sym-341407)

<a id="sym-339222"></a>

## UUAFSharedVariablesFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Variables/AnimNextSharedVariablesFactory.h, строка 17 · prototype

```
bool UUAFSharedVariablesFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0342.md#sym-341408)

<a id="sym-339223"></a>

## UUAFSharedVariablesFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Variables/AnimNextSharedVariablesFactory.h, строка 18 · prototype

```
UObject * UUAFSharedVariablesFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn,FName CallingContext)
```

[Разбор связанной реализации](symbols-0342.md#sym-341409)

<a id="sym-339224"></a>

## UUAFSharedVariablesFactory::FactoryCreateNew

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Variables/AnimNextSharedVariablesFactory.h, строка 19 · function

```
UObject * UUAFSharedVariablesFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

Возвращает результат FactoryCreateNew с аргументами Class, InParent, Name, Flags, Context, Warn, NAME_None. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 19–22

```
21 Возвращает FactoryCreateNew(Class, InParent, Name, Flags, Context, Warn, NAME_None)
```

<a id="sym-339225"></a>

## UE::UAF::Editor::FVariablePickerArgs::FVariablePickerArgs

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Variables/VariablePickerArgs.h, строка 50 · prototype

```
UE::UAF::Editor::FVariablePickerArgs::FVariablePickerArgs()
```

Явное объявление · строки 50–50

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339226"></a>

## UAnimNextWorkspaceFactory::UAnimNextWorkspaceFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Workspace/AnimNextWorkspaceFactory.h, строка 14 · prototype

```
UAnimNextWorkspaceFactory::UAnimNextWorkspaceFactory()
```

[Разбор связанной реализации](symbols-0342.md#sym-341897)

<a id="sym-339227"></a>

## UAnimNextWorkspaceFactory::ConfigureProperties

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Workspace/AnimNextWorkspaceFactory.h, строка 17 · prototype

```
bool UAnimNextWorkspaceFactory::ConfigureProperties()
```

[Разбор связанной реализации](symbols-0342.md#sym-341898)

Комментарий исходника

```
UFactory interface
```

<a id="sym-339228"></a>

## UAnimNextWorkspaceFactory::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Workspace/AnimNextWorkspaceFactory.h, строка 18 · prototype

```
FText UAnimNextWorkspaceFactory::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341899)

<a id="sym-339229"></a>

## UAnimNextWorkspaceFactory::GetMenuCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Workspace/AnimNextWorkspaceFactory.h, строка 19 · prototype

```
uint32 UAnimNextWorkspaceFactory::GetMenuCategories() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341900)

<a id="sym-339230"></a>

## UAnimNextWorkspaceFactory::GetMenuCategorySubMenus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Workspace/AnimNextWorkspaceFactory.h, строка 20 · prototype

```
const TArray<FText> & UAnimNextWorkspaceFactory::GetMenuCategorySubMenus() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341901)

<a id="sym-339231"></a>

## UAnimNextWorkspaceFactory::ShouldShowInNewMenu

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Internal/Workspace/AnimNextWorkspaceFactory.h, строка 21 · prototype

```
bool UAnimNextWorkspaceFactory::ShouldShowInNewMenu() const
```

[Разбор связанной реализации](symbols-0342.md#sym-341902)

<a id="sym-339232"></a>

## UE::UAF::Editor::__anon0e974a670202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 112 · function

```
UE::UAF::Editor::__anon0e974a670202()
```

Лямбда AST · строки 112–146

```
111 Захват лямбды — []
113 Если (TSharedPtr<IPlugin> UAFPlugin = IPluginManager::Get().FindPlugin("UAF"))
115   Объявляет — TSharedRef<FPathPermissionList>& FolderPermissions = FAssetToolsModule::GetModule().Get().GetFolderPermissionList();
117   Объявляет — static const TCHAR* DenyItemKey = TEXT("UAFContent");
118   Объявляет — const FString DenyItemValue = UAFPlugin->GetMountedAssetPath();
120   Если (FolderPermissions->ContainsDenyListItem(DenyItemValue))
122     Вызывает FolderPermissions->RemoveDenyListItem(DenyItemKey, DenyItemValue)
124   Иначе
126     Вызывает FolderPermissions->AddDenyListItem(DenyItemKey, DenyItemValue)
130 Если (TSharedPtr<IPlugin> UAFPlugin = IPluginManager::Get().FindPlugin("UAFAnimNode"))
132   Объявляет — TSharedRef<FPathPermissionList>& FolderPermissions = FAssetToolsModule::GetModule().Get().GetFolderPermissionList();
134   Объявляет — static const TCHAR* DenyItemKey = TEXT("UAFAnimNodeContent");
135   Объявляет — const FString DenyItemValue = UAFPlugin->GetMountedAssetPath();
137   Если (FolderPermissions->ContainsDenyListItem(DenyItemValue))
139     Вызывает FolderPermissions->RemoveDenyListItem(DenyItemKey, DenyItemValue)
141   Иначе
143     Вызывает FolderPermissions->AddDenyListItem(DenyItemKey, DenyItemValue)
```

<a id="sym-339233"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 159 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::StartupModule()
```

AST · строки 159–619

```
161 Вызывает FVariableOverrideCommands::Register()
162 Вызывает FRigVMCommands::Register()
163 Вызывает FAnimNextRigVMAssetCommands::Register()
164 Вызывает FVariablesOutlinerCommands::Register()
165 Вызывает FSetBindingEditorCommands::Register()
166 Вызывает FOutlinerCommands::Register()
167 Вызывает FUAFStyle::Get()
170 Объявляет — ISettingsModule& SettingsModule = FModuleManager::Get().LoadModuleChecked<ISettingsModule>("Settings");
171 Вызывает SettingsModule.RegisterSettings("Editor", "General", "UAF", LOCTEXT("SettingsName", "UAF"), LOCTEXT("SettingsDescription", "Customize AnimNext Settings."), GetMutableDefault<UAnimNextConfig>() )
177 Вызывает EnableAssetWizard()
179 Ветка препроцессора — #if UAF_TRACE_ENABLED
180   Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, &GRewindDebuggerUAF)
181   Ветка препроцессора — #if UAF_TRACE_ENABLED
182     Вызывает IModularFeatures::Get().RegisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GAnimNextModulesTrackCreator)
184   Вызывает IModularFeatures::Get().RegisterModularFeature(TraceServices::ModuleFeatureName, &GUAFTraceModule)
187 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
189 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "AnimNextParamType", FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FParamTypePropertyTypeCustomization>(); }))
193 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "AnimNextVariableBinding", FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FVariableBindingPropertyCustomization>(); }))
197 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "AnimNextVariableReference", FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FVariableReferencePropertyCustomization>(); }))
201 Записывает в UAFAssetDataPropertyIdentifier значение MakeShared<FUAFAssetDataPropertyIdentifier>()
202 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "InstancedStruct", FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FUAFAssetDataPropertyCustomization>(); }), UAFAssetDataPropertyIdentifier)
207 Записывает в ModuleEventPropertyTypeIdentifier значение MakeShared<FModuleEventPropertyTypeIdentifier>()
208 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( "NameProperty", FOnGetPropertyTypeCustomizationInstance::CreateLambda([] { return MakeShared<FModuleEventPropertyCustomization>(); }), ModuleEventPropertyTypeIdentifier)
213 Вызывает PropertyModule.RegisterCustomClassLayout("AnimNextVariableEntry", FOnGetDetailCustomizationInstance::CreateLambda([] { return MakeShared<FVariableCustomization>(); }))
216 Объявляет — static const FName BindableTypes[] = { "BindableBool", "BindableFloat", "BindableDouble", "BindableInt32", "BindableInt64", "BindableByte", "BindableName", "BindableVector", "BindableQuat", "BindableTransform", "BindableEnum", "BindableStruct", "BindableObject" };
223 Перебор — for (FName TypeName : BindableTypes)
225   Вызывает PropertyModule.RegisterCustomPropertyTypeLayout( TypeName, FOnGetPropertyTypeCustomizationInstance::CreateLambda( [] { return MakeShared<UE::UAF::Editor::FBindableValueCustomization>(); }))
231 Записывает в GraphPanelPinFactory значение MakeShared<FAnimNextGraphPanelPinFactoryEditor>()
232 Вызывает FEdGraphUtilities::RegisterVisualPinFactory(GraphPanelPinFactory)
235 Вызывает FCoreDelegates::GetOnPostEngineInit().AddLambda([]() { if (GEditor) { GEditor->GetEditorSubsystem<UUAFAssetPreviewFactorySubsystem>()->AddAssetPreviewFactory(MakeShared<FAnimSequenceAssetPreviewFactory>()); } })
243 Объявляет — Workspace::IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::Get().LoadModuleChecked<Workspace::IWorkspaceEditorModule>("WorkspaceEditor");
245 Вызывает WorkspaceEditorModule.OnRegisterTabsForEditor().AddLambda([](FWorkflowAllowedTabSet& TabFactories, const TSharedRef<FTabManager>& InTabManager, TSharedPtr<UE::Workspace::IWorkspaceEditor> InEditorPtr) { TSharedRef<FAnimNextCompilerResultsTabSummoner> CompilerResultsTabSummoner = MakeShared<FAnimNextCompilerResultsTabSummoner>(InEditorPtr); TabFactories.RegisterFactory(CompilerResultsTabSummoner); CompilerResultsTabSummoner->RegisterTabSpawner(InTabManager, nullptr); TSharedRef<FAnimNextFindTabSummoner> FindTabSummoner = MakeShared<FAnimNextFindTabSummoner>(InEditorPtr); TabFactories.RegisterFactory(FindTabSummoner); FindTabSummoner->RegisterTabSpawner(InTabManager, nullptr); TSharedRef<FAnimNextVariablesTabSummoner> VariablesTabSummoner = MakeShared<FAnimNextVariablesTabSummoner>(InEditorPtr); TabFactories.RegisterFactory(VariablesTabSummoner); VariablesTabSummoner->RegisterTabSpawner(InTabManager, nullptr); TSharedRef<FAnimNextFunctionsTabSummoner> FunctionsTabSummoner = MakeShared<FAnimNextFunctionsTabSummoner>(InEditorPtr); TabFactories.RegisterFactory(FunctionsTabSummoner); FunctionsTabSummoner->RegisterTabSpawner(InTabManager, nullptr); TSharedRef<FAnimNextFindAndReplaceTabSummoner> FindAndReplaceTabSummoner = MakeShared<FAnimNextFindAndReplaceTabSummoner>(InEditorPtr); TabFactories.RegisterFactory(FindAndReplaceTabSummoner); FindAndReplaceTabSummoner->RegisterTabSpawner(InTabManager, nullptr); TSharedRef<FVariableWatchTabSummoner> VariableWatchTabSummoner = MakeShared<FVariableWatchTabSummoner>(InEditorPtr); TabFactories.RegisterFactory(VariableWatchTabSummoner); VariableWatchTabSummoner->RegisterTabSpawner(InTabManager, nullptr); if (bEnableUAFBrowser) { TSharedRef<FUAFBrowserTabSummoner> DockedBrowserTabSummoner = MakeShared<FUAFBrowserTabSummoner>(InEditorPtr , ETabState::ClosedTab , FUAFBrowserTabSummoner::DockedTabID , LOCTEXT("UAFBrowserDockedLabel", "UAF Browser (Docked)")); TabFactories.RegisterFactory(DockedBrowserTabSummoner); DockedBrowserTabSummoner->RegisterTabSpawner(InTabManager, nullptr); TSharedRef<FUAFBrowserTabSummoner> SideBarBrowserTabSummoner = MakeShared<FUAFBrowserTabSummoner>(InEditorPtr , ETabState::SidebarTab , FUAFBrowserTabSummoner::SidebarTabID , LOCTEXT("UAFBrowserSidebarLabel", "UAF Browser (Sidebar)")); TabFactories.RegisterFactory(SideBarBrowserTabSummoner); SideBarBrowserTabSummoner->RegisterTabSpawner(InTabManager, nullptr); } })
290 Вызывает WorkspaceEditorModule.OnExtendTabs().AddLambda([](FLayoutExtender& InLayoutExtender, TSharedPtr<UE::Workspace::IWorkspaceEditor> InEditorPtr) { FTabManager::FTab CompilerResultsTab(FTabId(CompilerResultsTabName), ETabState::ClosedTab); InLayoutExtender.ExtendLayout(FTabId(Workspace::WorkspaceTabs::BottomMiddleDocumentArea), ELayoutExtensionPosition::After, CompilerResultsTab); FTabManager::FTab FindTab(FTabId(FindTabName), ETabState::ClosedTab); InLayoutExtender.ExtendLayout(FTabId(Workspace::WorkspaceTabs::BottomMiddleDocumentArea), ELayoutExtensionPosition::After, FindTab); FTabManager::FTab FindAndReplaceTab(FTabId(FindAndReplaceTabName), ETabState::ClosedTab); InLayoutExtender.ExtendLayout(FTabId(Workspace::WorkspaceTabs::BottomMiddleDocumentArea), ELayoutExtensionPosition::After, FindAndReplaceTab); FTabManager::FTab VariablesTab(FTabId(VariablesTabName), ETabState::OpenedTab); InLayoutExtender.ExtendLayout(FTabId(Workspace::WorkspaceTabs::BottomLeftDocumentArea), ELayoutExtensionPosition::After, VariablesTab); FTabManager::FTab FunctionsTab(FTabId(FunctionsTabName), ETabState::OpenedTab); InLayoutExtender.ExtendStack(Workspace::WorkspaceTabs::BottomLeftDocumentArea, ELayoutExtensionPosition::After, FunctionsTab); if (bEnableUAFBrowser) { FTabManager::FTab UAFBrowserDockedTab(FTabId(FUAFBrowserTabSummoner::DockedTabID), ETabState::ClosedTab); InLayoutExtender.ExtendLayout(FTabId(Workspace::WorkspaceTabs::BottomMiddleDocumentArea), ELayoutExtensionPosition::After, UAFBrowserDockedTab); const float SidebarSizeCoefficient = 0.2f; const bool bPinnedInSidebar = false; FTabManager::FTab UAFBrowserSidebarTab(FTabId(FUAFBrowserTabSummoner::SidebarTabID) , ETabState::SidebarTab , ESidebarLocation::Right , SidebarSizeCoefficient , bPinnedInSidebar); InLayoutExtender.ExtendLayout(FTabId(Workspace::WorkspaceTabs::RightSidebarDocumentArea), ELayoutExtensionPosition::After, UAFBrowserSidebarTab); } })
323 Объявляет — UToolMenu* AnimNextEdGraphContextMenu = UToolMenus::Get()->ExtendMenu( "GraphEditor.GraphNodeContextMenu.AnimNextEdGraphNode");
324 Вызывает AnimNextEdGraphContextMenu->AddDynamicSection("FindAndReplace", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UGraphNodeContextMenuContext* GraphNodeContextMenuContext = InMenu->Context.FindContext<UGraphNodeContextMenuContext>()) { if (const URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(GraphNodeContextMenuContext->Node)) { if (UAssetEditorToolkitMenuContext* AssetEditorToolkitMenuContext = InMenu->Context.FindContext<UAssetEditorToolkitMenuContext>()) { if (TSharedPtr<FAssetEditorToolkit> SharedToolkit = AssetEditorToolkitMenuContext->Toolkit.Pin()) { if (SharedToolkit->GetToolkitFName() == Workspace::IWorkspaceEditor::GetWorkspaceEditorToolkitName()) { FAnimNextSoftVariableReference SearchReference; FAnimNextParamType SearchType; if (UUAFSharedVariableNode* SharedVariableNode = Cast<UUAFSharedVariableNode>(RigVMEdGraphNode->GetModelNode())) { const UUAFSharedVariables* Asset = SharedVariableNode->Asset.Get(); const UScriptStruct* Struct = SharedVariableNode->Struct.Get(); check(SharedVariableNode->Type == EAnimNextSharedVariablesType::Asset && Asset || SharedVariableNode->Type == EAnimNextSharedVariablesType::Struct && Struct); const UObject* Object = Asset ? Cast<UObject>(Asset) : Cast<UObject>(Struct); SearchReference = FAnimNextSoftVariableReference::FromName(SharedVariableNode->GetVariableName(), Object); if (SharedVariableNode->Type == EAnimNextSharedVariablesType::Asset) { const UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<const UUAFRigVMAssetEditorData, const UUAFSharedVariables>(Asset); const UAnimNextVariableEntry* Entry = Cast<UAnimNextVariableEntry>(EditorData->FindEntry(SharedVariableNode->GetVariableName())); SearchType = Entry ? Entry->GetType() : FAnimNextParamType(); } else if (SharedVariableNode->Type == EAnimNextSharedVariablesType::Struct) { if (const FProperty* Property = SharedVariableNode->Struct->FindPropertyByName(SharedVariableNode->GetVariableName())) { SearchType = FAnimNextParamType::FromProperty(Property); } } } else if (URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(RigVMEdGraphNode->GetModelNode())) { if (const UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(VariableNode->GetTypedOuter(UUAFRigVMAsset::StaticClass()))) { const UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<const UUAFRigVMAssetEditorData, const UUAFRigVMAsset>(Asset); if (const UAnimNextVariableEntry* Entry = Cast<UAnimNextVariableEntry>(EditorData->FindEntry(VariableNode->GetVariableName()))) { SearchReference = FAnimNextSoftVariableReference::FromName(VariableNode->GetVariableName(), Asset); SearchType = Entry->GetType(); } else { SearchReference.Reset(); SearchType = FAnimNextParamType(); } } } if (!SearchReference.IsNone() && SearchType.IsValid()) { FToolMenuSection& FindReplaceSection = InMenu->AddSection("FindAndReplace", LOCTEXT("FindReferencesLabel", "Find References")); FindReplaceSection.AddSubMenu("FindReferencesMenu", LOCTEXT("FindReferencesMenuLabel", "Find References..."), LOCTEXT("FindReferencesMenuToolTip", "Find references to selected variables by different means."), FNewToolMenuDelegate::CreateLambda( [SearchReference, SearchType](UToolMenu* InSubmenu) { auto InvokeFindVariables = [SearchReference, SearchType](const FToolMenuContext& Context, ESearchScope Scope) { UAssetEditorToolkitMenuContext* AssetEditorToolkitMenuContext = Context.FindContext<UAssetEditorToolkitMenuContext>(); if (TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = StaticCastSharedPtr<Workspace::IWorkspaceEditor>(AssetEditorToolkitMenuContext->Toolkit.Pin())) { if (TSharedPtr<SDockTab> FindAndReplaceTab = SharedWorkspaceEditor->GetTabManager()->TryInvokeTab(FTabId("FindAndReplaceTab"))) { TSharedRef<IAnimAssetFindReplace> FindAndReplace = StaticCastSharedRef<IAnimAssetFindReplace>(FindAndReplaceTab->GetContent()); FindAndReplace->SetCurrentProcessor(UAnimNextAssetFindReplaceVariables::StaticClass()); UAnimNextAssetFindReplaceVariables* AnimNextFindAndReplaceProcessor = FindAndReplace->GetProcessor<UAnimNextAssetFindReplaceVariables>(); AnimNextFindAndReplaceProcessor->SetWorkspaceEditor(SharedWorkspaceEditor.ToSharedRef()); AnimNextFindAndReplaceProcessor->SetSearchScope(Scope); AnimNextFindAndReplaceProcessor->SetFindReference(SearchReference, SearchType); } } }; InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry("FindGlobalReferences", FOutlinerCommands::Get().FindReferences->GetLabel(), FOutlinerCommands::Get().FindReferences->GetDescription(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Global), FToolUIAction(FToolMenuExecuteAction::CreateLambda(InvokeFindVariables, ESearchScope::Global)))); InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry("FindWorkspaceReferences", FOutlinerCommands::Get().FindReferencesInWorkspace->GetLabel(), FOutlinerCommands::Get().FindReferencesInWorkspace->GetDescription(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Workspace), FToolUIAction(FToolMenuExecuteAction::CreateLambda(InvokeFindVariables, ESearchScope::Workspace)))); InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry("FindAssetReferences", FOutlinerCommands::Get().FindReferencesInAsset->GetLabel(), FOutlinerCommands::Get().FindReferencesInAsset->GetDescription(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Asset), FToolUIAction(FToolMenuExecuteAction::CreateLambda(InvokeFindVariables, ESearchScope::Asset)))); }), FToolUIActionChoice(), EUserInterfaceActionType::Button, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Search")) ); } } } } } } }))
425 Объявляет — UToolMenu* WorkspaceEditorToolbar = UToolMenus::Get()->ExtendMenu("AssetEditor.WorkspaceEditor.Toolbar");
427 Объявляет — const auto Handler = FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { if (UAssetEditorToolkitMenuContext* Context = InMenu->FindContext<UAssetEditorToolkitMenuContext>()) { if (TSharedPtr<FAssetEditorToolkit> ToolkitShared = Context->Toolkit.Pin()) { TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = StaticCastSharedPtr<Workspace::IWorkspaceEditor>(ToolkitShared); auto GetIcon = [WeakWorkspaceEditor = TWeakPtr<UE::Workspace::IWorkspaceEditor>(WorkspaceEditor)]() { static const FName CompileStatusBackground("AssetEditor.CompileStatus.Background"); static const FName CompileStatusUnknown("AssetEditor.CompileStatus.Overlay.Unknown"); static const FName CompileStatusError("AssetEditor.CompileStatus.Overlay.Error"); static const FName CompileStatusGood("AssetEditor.CompileStatus.Overlay.Good"); static const FName CompileStatusWarning("AssetEditor.CompileStatus.Overlay.Warning"); TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin(); if(!WorkspaceEditor.IsValid()) { return FSlateIcon(); } UAnimNextWorkspaceEditorMode* EditorMode = Cast<UAnimNextWorkspaceEditorMode>(WorkspaceEditor->GetEditorModeManager().GetActiveScriptableMode(UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace)); if(EditorMode == nullptr) { return FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown); } ECompileStatus Status = EditorMode->GetLatestCompileStatus(); switch (Status) { default: case ECompileStatus::Unknown: case ECompileStatus::Dirty: return FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown); case ECompileStatus::Error: return FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusError); case ECompileStatus::UpToDate: return FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusGood); case ECompileStatus::Warning: return FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusWarning); } }; auto GetTooltip = [WeakWorkspaceEditor = TWeakPtr<UE::Workspace::IWorkspaceEditor>(WorkspaceEditor)]() { TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin(); if(!WorkspaceEditor.IsValid()) { return LOCTEXT("CompileGenericTooltip", "Compile all relevant assets"); } UAnimNextWorkspaceEditorMode* EditorMode = Cast<UAnimNextWorkspaceEditorMode>(WorkspaceEditor->GetEditorModeManager().GetActiveScriptableMode(UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace)); if(EditorMode == nullptr) { return LOCTEXT("CompileGenericTooltip", "Compile all relevant assets"); } FTextBuilder TextBuilder; TextBuilder.AppendLine(LOCTEXT("CompileCurrentTooltip", "Compile the current asset")); if(EditorMode->IsAutoCompileChecked()) { TextBuilder.AppendLine(LOCTEXT("AutoCompileEnabledTooltip", "Auto-compilation is enabled")); } else { TextBuilder.AppendLine(LOCTEXT("AutoCompileDisabledTooltip", "Auto-compilation is disabled")); } return TextBuilder.ToText(); }; FToolMenuEntry CompileEntry = FToolMenuEntry::InitToolBarButton(FRigVMCommands::Get().Compile, TAttribute<FText>(), MakeAttributeLambda(GetTooltip), MakeAttributeLambda(GetIcon)); FToolMenuEntry CompileOptionsEntry = FToolMenuEntry::InitComboButton( "CompileOptionsCombo", FUIAction(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InToolMenu) { FToolMenuSection& CompileOptionsSection = InToolMenu->AddSection("CompileOptionsSection", LOCTEXT("CompileOptionsComboLabel", "Compilation Options")); CompileOptionsSection.AddEntry(FToolMenuEntry::InitMenuEntry(FRigVMCommands::Get().AutoCompile, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon("RigVMEditorStyle", "RigVM.AutoCompileGraph"))); }), FText::GetEmpty(), LOCTEXT("CompileOptionsComboTooltip", "Compilation Options"), FSlateIcon(), true); FToolMenuSection& CompileSection = InMenu->FindOrAddSection("CompileOptions"); CompileSection.AddEntry(CompileEntry); CompileSection.AddEntry(CompileOptionsEntry); } } });
522 Вызывает WorkspaceEditorToolbar->AddDynamicSection("RigVMOperations", Handler, FToolMenuInsert("WorkspaceOperations", EToolMenuInsertType::After))
525 Записывает в SystemTopLevelAssetPath значение UUAFSystem::StaticClass()->GetClassPathName()
526 Записывает в UAFRigVMAssetTopLevelAssetPath значение UUAFRigVMAsset::StaticClass()->GetClassPathName()
528 Вызывает RegisterWorkspaceDocumentTypes(WorkspaceEditorModule)
530 Вызывает WorkspaceEditorModule.OnRegisterWorkspaceDetailsCustomization().AddLambda([](const TWeakPtr<Workspace::IWorkspaceEditor>& InWorkspaceEditor, TSharedPtr<IDetailsView>& InDetailsView) { InDetailsView->RegisterInstancedCustomPropertyLayout(UAnimNextEdGraphNode::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([InWorkspaceEditor]() { return MakeShared<FAnimNextEdGraphNodeCustomization>(InWorkspaceEditor); })); InDetailsView->RegisterInstancedCustomPropertyLayout(UAnimNextEdGraph::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([InWorkspaceEditor]() { return MakeShared<FAnimNextEdGraphCustomization>(); })); TArray<UScriptStruct*> StructsToCustomize = { TBaseStructure<FVector>::Get(), TBaseStructure<FVector2D>::Get(), TBaseStructure<FVector4>::Get(), TBaseStructure<FRotator>::Get(), TBaseStructure<FQuat>::Get(), TBaseStructure<FTransform>::Get(), TBaseStructure<FEulerTransform>::Get(), }; for (UScriptStruct* StructToCustomize : StructsToCustomize) { InDetailsView->RegisterInstancedCustomPropertyTypeLayout(StructToCustomize->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([]() { return FRigVMGraphMathTypeDetailCustomization::MakeInstance(); })); } })
560 Объявляет — UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule& UolEditorModule = FModuleManager::LoadModuleChecked<UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule>("UniversalObjectLocatorEditor");
561 Вызывает UolEditorModule.RegisterLocatorEditor("AnimNextObjectFunction", MakeShared<FObjectFunctionLocatorEditor>())
562 Вызывает UolEditorModule.RegisterLocatorEditor("AnimNextObjectProperty", MakeShared<FObjectPropertyLocatorEditor>())
563 Вызывает UolEditorModule.RegisterLocatorEditor("AnimNextObjectCast", MakeShared<FObjectCastLocatorEditor>())
564 Вызывает UolEditorModule.RegisterLocatorEditor("UAFComponent", MakeShared<FComponentLocatorEditor>())
565 Вызывает UolEditorModule.RegisterLocatorEditor("AnimNextActor", MakeShared<FActorLocatorEditor>())
567 Вызывает UolEditorModule.RegisterEditorContext("UAFContext", MakeShared<FLocatorContext>())
569 Вызывает RegisterLocatorFragmentEditorType("Actor")
570 Вызывает RegisterLocatorFragmentEditorType("Asset")
571 Вызывает RegisterLocatorFragmentEditorType("AnimNextScope")
572 Вызывает RegisterLocatorFragmentEditorType("AnimNextGraph")
573 Вызывает RegisterLocatorFragmentEditorType("AnimNextObjectFunction")
574 Вызывает RegisterLocatorFragmentEditorType("AnimNextObjectProperty")
575 Вызывает RegisterLocatorFragmentEditorType("AnimNextObjectCast")
576 Вызывает RegisterLocatorFragmentEditorType("UAFComponent")
577 Вызывает RegisterLocatorFragmentEditorType("AnimNextActor")
579 Объявляет — Workspace::IWorkspaceEditorModule& WorkspaceModule = FModuleManager::Get().LoadModuleChecked<Workspace::IWorkspaceEditorModule>("WorkspaceEditor");
580 Вызывает WorkspaceModule.RegisterWorkspaceItemDetails(Workspace::FOutlinerItemDetailsId(FAnimNextGraphOutlinerData::StaticStruct()->GetFName()), MakeShared<FAnimNextGraphItemDetails>())
581 Вызывает WorkspaceModule.RegisterWorkspaceItemDetails(Workspace::FOutlinerItemDetailsId(FAnimNextCollapseGraphOutlinerData::StaticStruct()->GetFName()), MakeShared<FAnimNextCollapseNodeItemDetails>())
583 Вызывает FAnimNextGraphItemDetails::RegisterToolMenuExtensions()
584 Вызывает FAnimNextCollapseNodeItemDetails::RegisterToolMenuExtensions()
586 Объявляет — const TSharedPtr<FAnimNextAssetItemDetails> AssetItemDetails = MakeShared<FAnimNextAssetItemDetails>();
587 Вызывает WorkspaceModule.RegisterWorkspaceItemDetails(Workspace::FOutlinerItemDetailsId(FAnimNextModuleOutlinerData::StaticStruct()->GetFName()), AssetItemDetails)
588 Вызывает WorkspaceModule.RegisterWorkspaceItemDetails(Workspace::FOutlinerItemDetailsId(FAnimNextSharedVariablesOutlinerData::StaticStruct()->GetFName()), AssetItemDetails)
590 Вызывает FAnimNextGraphItemDetails::RegisterToolMenuExtensions()
591 Вызывает FAnimNextAssetItemDetails::RegisterToolMenuExtensions()
593 Вызывает SupportedAssetClasses.Append( { UUAFSystem::StaticClass()->GetClassPathName(), UUAFSharedVariables::StaticClass()->GetClassPathName() })
599 Объявляет — FPersonaModule& PersonaModule = FModuleManager::LoadModuleChecked<FPersonaModule>("Persona");
600 Объявляет — FPersonaModule::FNotifyHostAssetParameters NotifyHostParameters;
601 Записывает в NotifyHostParameters.OnRemoveNotify значение FPersonaModule::FNotifyHostAssetParameters::FOnRemoveNotify::CreateStatic(&UUAFRigVMAssetEditorData::HandleRemoveNotify)
602 Записывает в NotifyHostParameters.OnReplaceNotify значение FPersonaModule::FNotifyHostAssetParameters::FOnReplaceNotify::CreateStatic(&UUAFRigVMAssetEditorData::HandleReplaceNotify)
603 Вызывает PersonaModule.RegisterNotifyHostAsset(UAFRigVMAssetTopLevelAssetPath, NotifyHostParameters)
605 Вызывает RegisterAssetCompilationHandler(UAFRigVMAssetTopLevelAssetPath, FAssetCompilationHandlerFactoryDelegate::CreateLambda([](UObject* InAsset) { return MakeShared<FAssetCompilationHandler>(InAsset); }))
610 Вызывает WorkspaceEditorModule.RegisterViewportControllerFactory(UUAFSystem::StaticClass(), []() { return MakeUnique<FSystemViewportController>(); })
616 Вызывает ToggleUAFContentHidden.Execute()
618 Вызывает IModularFeatures::Get().RegisterModularFeature(UE::PIE::IOutOfDateAssetCompilation::GetModularFeatureName(), &PIE_UAFCompilationHandler)
```

<a id="sym-339234"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 191 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670302
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — []
191 Возвращает MakeShared<FParamTypePropertyTypeCustomization>()
```

<a id="sym-339235"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 195 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670402
```

Лямбда AST · строки 195–195

```
195 Захват лямбды — []
195 Возвращает MakeShared<FVariableBindingPropertyCustomization>()
```

<a id="sym-339236"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 199 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670502
```

Лямбда AST · строки 199–199

```
199 Захват лямбды — []
199 Возвращает MakeShared<FVariableReferencePropertyCustomization>()
```

<a id="sym-339237"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 204 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670602
```

Лямбда AST · строки 204–204

```
204 Захват лямбды — []
204 Возвращает MakeShared<FUAFAssetDataPropertyCustomization>()
```

<a id="sym-339238"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 210 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670702
```

Лямбда AST · строки 210–210

```
210 Захват лямбды — []
210 Возвращает MakeShared<FModuleEventPropertyCustomization>()
```

<a id="sym-339239"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 214 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670802
```

Лямбда AST · строки 214–214

```
214 Захват лямбды — []
214 Возвращает MakeShared<FVariableCustomization>()
```

<a id="sym-339240"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 228 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670902
```

Лямбда AST · строки 228–228

```
228 Захват лямбды — []
228 Возвращает MakeShared<UE::UAF::Editor::FBindableValueCustomization>()
```

<a id="sym-339241"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 236 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670a02()
```

Лямбда AST · строки 236–241

```
235 Захват лямбды — []
237 Если (GEditor)
239   Вызывает GEditor->GetEditorSubsystem<UUAFAssetPreviewFactorySubsystem>()->AddAssetPreviewFactory(MakeShared<FAnimSequenceAssetPreviewFactory>())
```

<a id="sym-339242"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 246 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670b02(FWorkflowAllowedTabSet& TabFactories, const TSharedRef<FTabManager>& InTabManager, TSharedPtr<UE::Workspace::IWorkspaceEditor> InEditorPtr)
```

Лямбда AST · строки 246–287

```
245 Захват лямбды — []
247 Объявляет — TSharedRef<FAnimNextCompilerResultsTabSummoner> CompilerResultsTabSummoner = MakeShared<FAnimNextCompilerResultsTabSummoner>(InEditorPtr);
248 Вызывает TabFactories.RegisterFactory(CompilerResultsTabSummoner)
249 Вызывает CompilerResultsTabSummoner->RegisterTabSpawner(InTabManager, nullptr)
251 Объявляет — TSharedRef<FAnimNextFindTabSummoner> FindTabSummoner = MakeShared<FAnimNextFindTabSummoner>(InEditorPtr);
252 Вызывает TabFactories.RegisterFactory(FindTabSummoner)
253 Вызывает FindTabSummoner->RegisterTabSpawner(InTabManager, nullptr)
255 Объявляет — TSharedRef<FAnimNextVariablesTabSummoner> VariablesTabSummoner = MakeShared<FAnimNextVariablesTabSummoner>(InEditorPtr);
256 Вызывает TabFactories.RegisterFactory(VariablesTabSummoner)
257 Вызывает VariablesTabSummoner->RegisterTabSpawner(InTabManager, nullptr)
259 Объявляет — TSharedRef<FAnimNextFunctionsTabSummoner> FunctionsTabSummoner = MakeShared<FAnimNextFunctionsTabSummoner>(InEditorPtr);
260 Вызывает TabFactories.RegisterFactory(FunctionsTabSummoner)
261 Вызывает FunctionsTabSummoner->RegisterTabSpawner(InTabManager, nullptr)
263 Объявляет — TSharedRef<FAnimNextFindAndReplaceTabSummoner> FindAndReplaceTabSummoner = MakeShared<FAnimNextFindAndReplaceTabSummoner>(InEditorPtr);
264 Вызывает TabFactories.RegisterFactory(FindAndReplaceTabSummoner)
265 Вызывает FindAndReplaceTabSummoner->RegisterTabSpawner(InTabManager, nullptr)
267 Объявляет — TSharedRef<FVariableWatchTabSummoner> VariableWatchTabSummoner = MakeShared<FVariableWatchTabSummoner>(InEditorPtr);
268 Вызывает TabFactories.RegisterFactory(VariableWatchTabSummoner)
269 Вызывает VariableWatchTabSummoner->RegisterTabSpawner(InTabManager, nullptr)
271 Если (bEnableUAFBrowser)
273   Объявляет — TSharedRef<FUAFBrowserTabSummoner> DockedBrowserTabSummoner = MakeShared<FUAFBrowserTabSummoner>(InEditorPtr , ETabState::ClosedTab , FUAFBrowserTabSummoner::DockedTabID , LOCTEXT("UAFBrowserDockedLabel", "UAF Browser (Docked)"));
277   Вызывает TabFactories.RegisterFactory(DockedBrowserTabSummoner)
278   Вызывает DockedBrowserTabSummoner->RegisterTabSpawner(InTabManager, nullptr)
280   Объявляет — TSharedRef<FUAFBrowserTabSummoner> SideBarBrowserTabSummoner = MakeShared<FUAFBrowserTabSummoner>(InEditorPtr , ETabState::SidebarTab , FUAFBrowserTabSummoner::SidebarTabID , LOCTEXT("UAFBrowserSidebarLabel", "UAF Browser (Sidebar)"));
284   Вызывает TabFactories.RegisterFactory(SideBarBrowserTabSummoner)
285   Вызывает SideBarBrowserTabSummoner->RegisterTabSpawner(InTabManager, nullptr)
```

<a id="sym-339243"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 291 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670c02(FLayoutExtender& InLayoutExtender, TSharedPtr<UE::Workspace::IWorkspaceEditor> InEditorPtr)
```

Лямбда AST · строки 291–321

```
290 Захват лямбды — []
292 Объявляет — FTabManager::FTab CompilerResultsTab(FTabId(CompilerResultsTabName), ETabState::ClosedTab);
293 Вызывает InLayoutExtender.ExtendLayout(FTabId(Workspace::WorkspaceTabs::BottomMiddleDocumentArea), ELayoutExtensionPosition::After, CompilerResultsTab)
295 Объявляет — FTabManager::FTab FindTab(FTabId(FindTabName), ETabState::ClosedTab);
296 Вызывает InLayoutExtender.ExtendLayout(FTabId(Workspace::WorkspaceTabs::BottomMiddleDocumentArea), ELayoutExtensionPosition::After, FindTab)
298 Объявляет — FTabManager::FTab FindAndReplaceTab(FTabId(FindAndReplaceTabName), ETabState::ClosedTab);
299 Вызывает InLayoutExtender.ExtendLayout(FTabId(Workspace::WorkspaceTabs::BottomMiddleDocumentArea), ELayoutExtensionPosition::After, FindAndReplaceTab)
301 Объявляет — FTabManager::FTab VariablesTab(FTabId(VariablesTabName), ETabState::OpenedTab);
302 Вызывает InLayoutExtender.ExtendLayout(FTabId(Workspace::WorkspaceTabs::BottomLeftDocumentArea), ELayoutExtensionPosition::After, VariablesTab)
304 Объявляет — FTabManager::FTab FunctionsTab(FTabId(FunctionsTabName), ETabState::OpenedTab);
305 Вызывает InLayoutExtender.ExtendStack(Workspace::WorkspaceTabs::BottomLeftDocumentArea, ELayoutExtensionPosition::After, FunctionsTab)
307 Если (bEnableUAFBrowser)
309   Объявляет — FTabManager::FTab UAFBrowserDockedTab(FTabId(FUAFBrowserTabSummoner::DockedTabID), ETabState::ClosedTab);
310   Вызывает InLayoutExtender.ExtendLayout(FTabId(Workspace::WorkspaceTabs::BottomMiddleDocumentArea), ELayoutExtensionPosition::After, UAFBrowserDockedTab)
312   Объявляет — const float SidebarSizeCoefficient = 0.2f;
313   Объявляет — const bool bPinnedInSidebar = false;
314   Объявляет — FTabManager::FTab UAFBrowserSidebarTab(FTabId(FUAFBrowserTabSummoner::SidebarTabID) , ETabState::SidebarTab , ESidebarLocation::Right , SidebarSizeCoefficient , bPinnedInSidebar);
319   Вызывает InLayoutExtender.ExtendLayout(FTabId(Workspace::WorkspaceTabs::RightSidebarDocumentArea), ELayoutExtensionPosition::After, UAFBrowserSidebarTab)
```

<a id="sym-339244"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 325 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670d02(UToolMenu* InMenu)
```

Лямбда AST · строки 325–423

```
324 Захват лямбды — []
326 Если (UGraphNodeContextMenuContext* GraphNodeContextMenuContext = InMenu->Context.FindContext<UGraphNodeContextMenuContext>())
328   Если (const URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(GraphNodeContextMenuContext->Node))
330     Если (UAssetEditorToolkitMenuContext* AssetEditorToolkitMenuContext = InMenu->Context.FindContext<UAssetEditorToolkitMenuContext>())
332       Если (TSharedPtr<FAssetEditorToolkit> SharedToolkit = AssetEditorToolkitMenuContext->Toolkit.Pin())
334         Если (SharedToolkit->GetToolkitFName() == Workspace::IWorkspaceEditor::GetWorkspaceEditorToolkitName())
336           Объявляет — FAnimNextSoftVariableReference SearchReference;
337           Объявляет — FAnimNextParamType SearchType;
339           Если (UUAFSharedVariableNode* SharedVariableNode = Cast<UUAFSharedVariableNode>(RigVMEdGraphNode->GetModelNode()))
341             Объявляет — const UUAFSharedVariables* Asset = SharedVariableNode->Asset.Get();
342             Объявляет — const UScriptStruct* Struct = SharedVariableNode->Struct.Get();
344             Вызывает check(SharedVariableNode->Type == EAnimNextSharedVariablesType::Asset && Asset || SharedVariableNode->Type == EAnimNextSharedVariablesType::Struct && Struct)
346             Объявляет — const UObject* Object = Asset ? Cast<UObject>(Asset) : Cast<UObject>(Struct);
347             Записывает в SearchReference значение FAnimNextSoftVariableReference::FromName(SharedVariableNode->GetVariableName(), Object)
348             Если (SharedVariableNode->Type == EAnimNextSharedVariablesType::Asset)
350               Объявляет — const UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<const UUAFRigVMAssetEditorData, const UUAFSharedVariables>(Asset);
351               Объявляет — const UAnimNextVariableEntry* Entry = Cast<UAnimNextVariableEntry>(EditorData->FindEntry(SharedVariableNode->GetVariableName()));
352               Записывает в SearchType значение Entry ? Entry->GetType() : FAnimNextParamType()
354             Иначе
354               Если (SharedVariableNode->Type == EAnimNextSharedVariablesType::Struct)
356                 Если (const FProperty* Property = SharedVariableNode->Struct->FindPropertyByName(SharedVariableNode->GetVariableName()))
358                   Записывает в SearchType значение FAnimNextParamType::FromProperty(Property)
362           Иначе
362             Если (URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(RigVMEdGraphNode->GetModelNode()))
364               Если (const UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(VariableNode->GetTypedOuter(UUAFRigVMAsset::StaticClass())))
366                 Объявляет — const UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<const UUAFRigVMAssetEditorData, const UUAFRigVMAsset>(Asset);
367                 Если (const UAnimNextVariableEntry* Entry = Cast<UAnimNextVariableEntry>(EditorData->FindEntry(VariableNode->GetVariableName())))
369                   Записывает в SearchReference значение FAnimNextSoftVariableReference::FromName(VariableNode->GetVariableName(), Asset)
370                   Записывает в SearchType значение Entry->GetType()
372                 Иначе
374                   Вызывает SearchReference.Reset()
375                   Записывает в SearchType значение FAnimNextParamType()
380           Если (!SearchReference.IsNone() && SearchType.IsValid())
382             Объявляет — FToolMenuSection& FindReplaceSection = InMenu->AddSection("FindAndReplace", LOCTEXT("FindReferencesLabel", "Find References"));
383             Вызывает FindReplaceSection.AddSubMenu("FindReferencesMenu", LOCTEXT("FindReferencesMenuLabel", "Find References..."), LOCTEXT("FindReferencesMenuToolTip", "Find references to selected variables by different means."), FNewToolMenuDelegate::CreateLambda( [SearchReference, SearchType](UToolMenu* InSubmenu) { auto InvokeFindVariables = [SearchReference, SearchType](const FToolMenuContext& Context, ESearchScope Scope) { UAssetEditorToolkitMenuContext* AssetEditorToolkitMenuContext = Context.FindContext<UAssetEditorToolkitMenuContext>(); if (TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = StaticCastSharedPtr<Workspace::IWorkspaceEditor>(AssetEditorToolkitMenuContext->Toolkit.Pin())) { if (TSharedPtr<SDockTab> FindAndReplaceTab = SharedWorkspaceEditor->GetTabManager()->TryInvokeTab(FTabId("FindAndReplaceTab"))) { TSharedRef<IAnimAssetFindReplace> FindAndReplace = StaticCastSharedRef<IAnimAssetFindReplace>(FindAndReplaceTab->GetContent()); FindAndReplace->SetCurrentProcessor(UAnimNextAssetFindReplaceVariables::StaticClass()); UAnimNextAssetFindReplaceVariables* AnimNextFindAndReplaceProcessor = FindAndReplace->GetProcessor<UAnimNextAssetFindReplaceVariables>(); AnimNextFindAndReplaceProcessor->SetWorkspaceEditor(SharedWorkspaceEditor.ToSharedRef()); AnimNextFindAndReplaceProcessor->SetSearchScope(Scope); AnimNextFindAndReplaceProcessor->SetFindReference(SearchReference, SearchType); } } }; InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry("FindGlobalReferences", FOutlinerCommands::Get().FindReferences->GetLabel(), FOutlinerCommands::Get().FindReferences->GetDescription(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Global), FToolUIAction(FToolMenuExecuteAction::CreateLambda(InvokeFindVariables, ESearchScope::Global)))); InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry("FindWorkspaceReferences", FOutlinerCommands::Get().FindReferencesInWorkspace->GetLabel(), FOutlinerCommands::Get().FindReferencesInWorkspace->GetDescription(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Workspace), FToolUIAction(FToolMenuExecuteAction::CreateLambda(InvokeFindVariables, ESearchScope::Workspace)))); InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry("FindAssetReferences", FOutlinerCommands::Get().FindReferencesInAsset->GetLabel(), FOutlinerCommands::Get().FindReferencesInAsset->GetDescription(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Asset), FToolUIAction(FToolMenuExecuteAction::CreateLambda(InvokeFindVariables, ESearchScope::Asset)))); }), FToolUIActionChoice(), EUserInterfaceActionType::Button, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Search")) )
```

<a id="sym-339245"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670d02::__anon0e974a670e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 386 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670d02::__anon0e974a670e02(UToolMenu* InSubmenu)
```

Лямбда AST · строки 386–411

```
385 Захват лямбды — [SearchReference, SearchType]
387 Объявляет — auto InvokeFindVariables = [SearchReference, SearchType](const FToolMenuContext& Context, ESearchScope Scope) { UAssetEditorToolkitMenuContext* AssetEditorToolkitMenuContext = Context.FindContext<UAssetEditorToolkitMenuContext>(); if (TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = StaticCastSharedPtr<Workspace::IWorkspaceEditor>(AssetEditorToolkitMenuContext->Toolkit.Pin())) { if (TSharedPtr<SDockTab> FindAndReplaceTab = SharedWorkspaceEditor->GetTabManager()->TryInvokeTab(FTabId("FindAndReplaceTab"))) { TSharedRef<IAnimAssetFindReplace> FindAndReplace = StaticCastSharedRef<IAnimAssetFindReplace>(FindAndReplaceTab->GetContent()); FindAndReplace->SetCurrentProcessor(UAnimNextAssetFindReplaceVariables::StaticClass()); UAnimNextAssetFindReplaceVariables* AnimNextFindAndReplaceProcessor = FindAndReplace->GetProcessor<UAnimNextAssetFindReplaceVariables>(); AnimNextFindAndReplaceProcessor->SetWorkspaceEditor(SharedWorkspaceEditor.ToSharedRef()); AnimNextFindAndReplaceProcessor->SetSearchScope(Scope); AnimNextFindAndReplaceProcessor->SetFindReference(SearchReference, SearchType); } } };
406 Вызывает InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry("FindGlobalReferences", FOutlinerCommands::Get().FindReferences->GetLabel(), FOutlinerCommands::Get().FindReferences->GetDescription(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Global), FToolUIAction(FToolMenuExecuteAction::CreateLambda(InvokeFindVariables, ESearchScope::Global))))
408 Вызывает InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry("FindWorkspaceReferences", FOutlinerCommands::Get().FindReferencesInWorkspace->GetLabel(), FOutlinerCommands::Get().FindReferencesInWorkspace->GetDescription(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Workspace), FToolUIAction(FToolMenuExecuteAction::CreateLambda(InvokeFindVariables, ESearchScope::Workspace))))
410 Вызывает InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry("FindAssetReferences", FOutlinerCommands::Get().FindReferencesInAsset->GetLabel(), FOutlinerCommands::Get().FindReferencesInAsset->GetDescription(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Asset), FToolUIAction(FToolMenuExecuteAction::CreateLambda(InvokeFindVariables, ESearchScope::Asset))))
```

<a id="sym-339246"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670d02::__anon0e974a670e02::__anon0e974a670f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 388 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a670d02::__anon0e974a670e02::__anon0e974a670f02(const FToolMenuContext& Context, ESearchScope Scope)
```

Лямбда AST · строки 388–404

```
387 Захват лямбды — [SearchReference, SearchType]
389 Объявляет — UAssetEditorToolkitMenuContext* AssetEditorToolkitMenuContext = Context.FindContext<UAssetEditorToolkitMenuContext>();
390 Если (TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = StaticCastSharedPtr<Workspace::IWorkspaceEditor>(AssetEditorToolkitMenuContext->Toolkit.Pin()))
392   Если (TSharedPtr<SDockTab> FindAndReplaceTab = SharedWorkspaceEditor->GetTabManager()->TryInvokeTab(FTabId("FindAndReplaceTab")))
394     Объявляет — TSharedRef<IAnimAssetFindReplace> FindAndReplace = StaticCastSharedRef<IAnimAssetFindReplace>(FindAndReplaceTab->GetContent());
395     Вызывает FindAndReplace->SetCurrentProcessor(UAnimNextAssetFindReplaceVariables::StaticClass())
396     Объявляет — UAnimNextAssetFindReplaceVariables* AnimNextFindAndReplaceProcessor = FindAndReplace->GetProcessor<UAnimNextAssetFindReplaceVariables>();
398     Вызывает AnimNextFindAndReplaceProcessor->SetWorkspaceEditor(SharedWorkspaceEditor.ToSharedRef())
400     Вызывает AnimNextFindAndReplaceProcessor->SetSearchScope(Scope)
401     Вызывает AnimNextFindAndReplaceProcessor->SetFindReference(SearchReference, SearchType)
```

<a id="sym-339247"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 428 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671002(UToolMenu* InMenu)
```

Лямбда AST · строки 428–520

```
427 Захват лямбды — []
429 Если (UAssetEditorToolkitMenuContext* Context = InMenu->FindContext<UAssetEditorToolkitMenuContext>())
431   Если (TSharedPtr<FAssetEditorToolkit> ToolkitShared = Context->Toolkit.Pin())
433     Объявляет — TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = StaticCastSharedPtr<Workspace::IWorkspaceEditor>(ToolkitShared);
435     Объявляет — auto GetIcon = [WeakWorkspaceEditor = TWeakPtr<UE::Workspace::IWorkspaceEditor>(WorkspaceEditor)]() { static const FName CompileStatusBackground("AssetEditor.CompileStatus.Background"); static const FName CompileStatusUnknown("AssetEditor.CompileStatus.Overlay.Unknown"); static const FName CompileStatusError("AssetEditor.CompileStatus.Overlay.Error"); static const FName CompileStatusGood("AssetEditor.CompileStatus.Overlay.Good"); static const FName CompileStatusWarning("AssetEditor.CompileStatus.Overlay.Warning"); TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin(); if(!WorkspaceEditor.IsValid()) { return FSlateIcon(); } UAnimNextWorkspaceEditorMode* EditorMode = Cast<UAnimNextWorkspaceEditorMode>(WorkspaceEditor->GetEditorModeManager().GetActiveScriptableMode(UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace)); if(EditorMode == nullptr) { return FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown); } ECompileStatus Status = EditorMode->GetLatestCompileStatus(); switch (Status) { default: case ECompileStatus::Unknown: case ECompileStatus::Dirty: return FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown); case ECompileStatus::Error: return FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusError); case ECompileStatus::UpToDate: return FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusGood); case ECompileStatus::Warning: return FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusWarning); } };
471     Объявляет — auto GetTooltip = [WeakWorkspaceEditor = TWeakPtr<UE::Workspace::IWorkspaceEditor>(WorkspaceEditor)]() { TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin(); if(!WorkspaceEditor.IsValid()) { return LOCTEXT("CompileGenericTooltip", "Compile all relevant assets"); } UAnimNextWorkspaceEditorMode* EditorMode = Cast<UAnimNextWorkspaceEditorMode>(WorkspaceEditor->GetEditorModeManager().GetActiveScriptableMode(UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace)); if(EditorMode == nullptr) { return LOCTEXT("CompileGenericTooltip", "Compile all relevant assets"); } FTextBuilder TextBuilder; TextBuilder.AppendLine(LOCTEXT("CompileCurrentTooltip", "Compile the current asset")); if(EditorMode->IsAutoCompileChecked()) { TextBuilder.AppendLine(LOCTEXT("AutoCompileEnabledTooltip", "Auto-compilation is enabled")); } else { TextBuilder.AppendLine(LOCTEXT("AutoCompileDisabledTooltip", "Auto-compilation is disabled")); } return TextBuilder.ToText(); };
500     Объявляет — FToolMenuEntry CompileEntry = FToolMenuEntry::InitToolBarButton(FRigVMCommands::Get().Compile, TAttribute<FText>(), MakeAttributeLambda(GetTooltip), MakeAttributeLambda(GetIcon));
502     Объявляет — FToolMenuEntry CompileOptionsEntry = FToolMenuEntry::InitComboButton( "CompileOptionsCombo", FUIAction(), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InToolMenu) { FToolMenuSection& CompileOptionsSection = InToolMenu->AddSection("CompileOptionsSection", LOCTEXT("CompileOptionsComboLabel", "Compilation Options")); CompileOptionsSection.AddEntry(FToolMenuEntry::InitMenuEntry(FRigVMCommands::Get().AutoCompile, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon("RigVMEditorStyle", "RigVM.AutoCompileGraph"))); }), FText::GetEmpty(), LOCTEXT("CompileOptionsComboTooltip", "Compilation Options"), FSlateIcon(), true);
515     Объявляет — FToolMenuSection& CompileSection = InMenu->FindOrAddSection("CompileOptions");
516     Вызывает CompileSection.AddEntry(CompileEntry)
517     Вызывает CompileSection.AddEntry(CompileOptionsEntry)
```

<a id="sym-339248"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671002::__anon0e974a671102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 436 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671002::__anon0e974a671102()
```

Лямбда AST · строки 436–469

```
435 Захват лямбды — [WeakWorkspaceEditor = TWeakPtr<UE::Workspace::IWorkspaceEditor>(WorkspaceEditor)]
437 Объявляет — static const FName CompileStatusBackground("AssetEditor.CompileStatus.Background");
438 Объявляет — static const FName CompileStatusUnknown("AssetEditor.CompileStatus.Overlay.Unknown");
439 Объявляет — static const FName CompileStatusError("AssetEditor.CompileStatus.Overlay.Error");
440 Объявляет — static const FName CompileStatusGood("AssetEditor.CompileStatus.Overlay.Good");
441 Объявляет — static const FName CompileStatusWarning("AssetEditor.CompileStatus.Overlay.Warning");
443 Объявляет — TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin();
444 Если (!WorkspaceEditor.IsValid())
446   Возвращает FSlateIcon()
449 Объявляет — UAnimNextWorkspaceEditorMode* EditorMode = Cast<UAnimNextWorkspaceEditorMode>(WorkspaceEditor->GetEditorModeManager().GetActiveScriptableMode(UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace));
450 Если (EditorMode == nullptr)
452   Возвращает FSlateIcon(FAppStyle::Get().GetStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown)
455 Объявляет — ECompileStatus Status = EditorMode->GetLatestCompileStatus();
456 Выбор ветви — switch (Status)
458   Ветка default
459   Ветка ECompileStatus::Unknown
460   Ветка ECompileStatus::Dirty
461     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusUnknown)
462   Ветка ECompileStatus::Error
463     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusError)
464   Ветка ECompileStatus::UpToDate
465     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusGood)
466   Ветка ECompileStatus::Warning
467     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), CompileStatusBackground, NAME_None, CompileStatusWarning)
```

<a id="sym-339249"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671002::__anon0e974a671202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 472 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671002::__anon0e974a671202()
```

Лямбда AST · строки 472–498

```
471 Захват лямбды — [WeakWorkspaceEditor = TWeakPtr<UE::Workspace::IWorkspaceEditor>(WorkspaceEditor)]
473 Объявляет — TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin();
474 Если (!WorkspaceEditor.IsValid())
476   Возвращает LOCTEXT("CompileGenericTooltip", "Compile all relevant assets")
479 Объявляет — UAnimNextWorkspaceEditorMode* EditorMode = Cast<UAnimNextWorkspaceEditorMode>(WorkspaceEditor->GetEditorModeManager().GetActiveScriptableMode(UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace));
480 Если (EditorMode == nullptr)
482   Возвращает LOCTEXT("CompileGenericTooltip", "Compile all relevant assets")
485 Объявляет — FTextBuilder TextBuilder;
486 Вызывает TextBuilder.AppendLine(LOCTEXT("CompileCurrentTooltip", "Compile the current asset"))
488 Если (EditorMode->IsAutoCompileChecked())
490   Вызывает TextBuilder.AppendLine(LOCTEXT("AutoCompileEnabledTooltip", "Auto-compilation is enabled"))
492 Иначе
494   Вызывает TextBuilder.AppendLine(LOCTEXT("AutoCompileDisabledTooltip", "Auto-compilation is disabled"))
497 Возвращает TextBuilder.ToText()
```

<a id="sym-339250"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671002::__anon0e974a671302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 506 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671002::__anon0e974a671302(UToolMenu* InToolMenu)
```

Лямбда AST · строки 506–509

```
505 Захват лямбды — []
507 Объявляет — FToolMenuSection& CompileOptionsSection = InToolMenu->AddSection("CompileOptionsSection", LOCTEXT("CompileOptionsComboLabel", "Compilation Options"));
508 Вызывает CompileOptionsSection.AddEntry(FToolMenuEntry::InitMenuEntry(FRigVMCommands::Get().AutoCompile, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon("RigVMEditorStyle", "RigVM.AutoCompileGraph")))
```

<a id="sym-339251"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 531 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671402(const TWeakPtr<Workspace::IWorkspaceEditor>& InWorkspaceEditor, TSharedPtr<IDetailsView>& InDetailsView)
```

Лямбда AST · строки 531–558

```
530 Захват лямбды — []
532 Вызывает InDetailsView->RegisterInstancedCustomPropertyLayout(UAnimNextEdGraphNode::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([InWorkspaceEditor]() { return MakeShared<FAnimNextEdGraphNodeCustomization>(InWorkspaceEditor); }))
537 Вызывает InDetailsView->RegisterInstancedCustomPropertyLayout(UAnimNextEdGraph::StaticClass(), FOnGetDetailCustomizationInstance::CreateLambda([InWorkspaceEditor]() { return MakeShared<FAnimNextEdGraphCustomization>(); }))
542 Объявляет — TArray<UScriptStruct*> StructsToCustomize = { TBaseStructure<FVector>::Get(), TBaseStructure<FVector2D>::Get(), TBaseStructure<FVector4>::Get(), TBaseStructure<FRotator>::Get(), TBaseStructure<FQuat>::Get(), TBaseStructure<FTransform>::Get(), TBaseStructure<FEulerTransform>::Get(), };
551 Перебор — for (UScriptStruct* StructToCustomize : StructsToCustomize)
553   Вызывает InDetailsView->RegisterInstancedCustomPropertyTypeLayout(StructToCustomize->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateLambda([]() { return FRigVMGraphMathTypeDetailCustomization::MakeInstance(); }))
```

<a id="sym-339252"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671402::__anon0e974a671502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 533 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671402::__anon0e974a671502()
```

Лямбда AST · строки 533–535

```
532 Захват лямбды — [InWorkspaceEditor]
534 Возвращает MakeShared<FAnimNextEdGraphNodeCustomization>(InWorkspaceEditor)
```

<a id="sym-339253"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671402::__anon0e974a671602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 538 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671402::__anon0e974a671602()
```

Лямбда AST · строки 538–540

```
537 Захват лямбды — [InWorkspaceEditor]
539 Возвращает MakeShared<FAnimNextEdGraphCustomization>()
```

<a id="sym-339254"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671402::__anon0e974a671702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 554 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671402::__anon0e974a671702()
```

Лямбда AST · строки 554–556

```
553 Захват лямбды — []
555 Возвращает FRigVMGraphMathTypeDetailCustomization::MakeInstance()
```

<a id="sym-339255"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 606 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671802(UObject* InAsset)
```

Лямбда AST · строки 606–608

```
605 Захват лямбды — []
607 Возвращает MakeShared<FAssetCompilationHandler>(InAsset)
```

<a id="sym-339256"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 611 · function

```
UE::UAF::Editor::FAnimNextEditorModule::StartupModule::__anon0e974a671902()
```

Лямбда AST · строки 611–613

```
610 Захват лямбды — []
612 Возвращает MakeUnique<FSystemViewportController>()
```

<a id="sym-339257"></a>

## UE::UAF::Editor::FAnimNextEditorModule::ShutdownModule

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 621 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::ShutdownModule()
```

AST · строки 621–700

```
623 Если (FModuleManager::Get().IsModuleLoaded("PropertyEditor"))
625   Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
626   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("AnimNextParamType")
627   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("AnimNextVariableBinding")
628   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("AnimNextVariableReference")
629   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("NameProperty", ModuleEventPropertyTypeIdentifier)
630   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("UAFSystemReference")
631   Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("InstancedStruct", UAFAssetDataPropertyIdentifier)
632   Вызывает PropertyModule.UnregisterCustomClassLayout("AnimNextVariableEntry")
633   Вызывает PropertyModule.UnregisterCustomClassLayout("UAFRigVMAssetEditorData")
635   Объявляет — static const FName BindableTypes[] = { "BindableBool", "BindableFloat", "BindableDouble", "BindableInt32", "BindableInt64", "BindableByte", "BindableName", "BindableVector", "BindableQuat", "BindableTransform", "BindableEnum", "BindableStruct", "BindableObject" };
642   Перебор — for (FName TypeName : BindableTypes)
644     Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout(TypeName)
648 Вызывает UnregisterWorkspaceDocumentTypes()
650 Если (FModuleManager::Get().IsModuleLoaded("UniversalObjectLocatorEditor"))
652   Объявляет — UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule& UolEditorModule = FModuleManager::GetModuleChecked<UE::UniversalObjectLocator::IUniversalObjectLocatorEditorModule>("UniversalObjectLocatorEditor");
653   Вызывает UolEditorModule.UnregisterLocatorEditor("AnimNextObjectCast")
654   Вызывает UolEditorModule.UnregisterLocatorEditor("AnimNextObjectFunction")
655   Вызывает UolEditorModule.UnregisterLocatorEditor("AnimNextObjectProperty")
656   Вызывает UolEditorModule.UnregisterLocatorEditor("UAFComponent")
657   Вызывает UolEditorModule.UnregisterLocatorEditor("AnimNextActor")
659   Вызывает UolEditorModule.UnregisterEditorContext("UAFContext")
662 Если (UObjectInitialized())
664   Объявляет — Workspace::IWorkspaceEditorModule& WorkspaceModule = FModuleManager::Get().LoadModuleChecked<Workspace::IWorkspaceEditorModule>("WorkspaceEditor");
665   Вызывает WorkspaceModule.UnregisterWorkspaceItemDetails(Workspace::FOutlinerItemDetailsId(FAnimNextGraphOutlinerData::StaticStruct()->GetFName()))
666   Вызывает WorkspaceModule.UnregisterWorkspaceItemDetails(Workspace::FOutlinerItemDetailsId(FAnimNextCollapseGraphOutlinerData::StaticStruct()->GetFName()))
667   Вызывает FAnimNextGraphItemDetails::UnregisterToolMenuExtensions()
668   Вызывает WorkspaceModule.UnregisterWorkspaceItemDetails(Workspace::FOutlinerItemDetailsId(FAnimNextModuleOutlinerData::StaticStruct()->GetFName()))
669   Вызывает FAnimNextAssetItemDetails::UnregisterToolMenuExtensions()
672 Вызывает UnregisterLocatorFragmentEditorType("Actor")
673 Вызывает UnregisterLocatorFragmentEditorType("Asset")
674 Вызывает UnregisterLocatorFragmentEditorType("AnimNextScope")
675 Вызывает UnregisterLocatorFragmentEditorType("AnimNextGraph")
676 Вызывает UnregisterLocatorFragmentEditorType("AnimNextObjectFunction")
677 Вызывает UnregisterLocatorFragmentEditorType("AnimNextObjectProperty")
678 Вызывает UnregisterLocatorFragmentEditorType("AnimNextObjectCast")
679 Вызывает UnregisterLocatorFragmentEditorType("UAFComponent")
680 Вызывает UnregisterLocatorFragmentEditorType("AnimNextActor")
682 Если (FModuleManager::Get().IsModuleLoaded("Persona"))
684   Объявляет — FPersonaModule& PersonaModule = FModuleManager::GetModuleChecked<FPersonaModule>("Persona");
685   Вызывает PersonaModule.UnregisterNotifyHostAsset(UAFRigVMAssetTopLevelAssetPath)
687 Вызывает UnregisterAssetCompilationHandler(SystemTopLevelAssetPath)
689 Ветка препроцессора — #if UAF_TRACE_ENABLED
690   Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerExtension::ModularFeatureName, &GRewindDebuggerUAF)
691   Вызывает IModularFeatures::Get().UnregisterModularFeature(RewindDebugger::IRewindDebuggerTrackCreator::ModularFeatureName, &GAnimNextModulesTrackCreator)
692   Вызывает IModularFeatures::Get().UnregisterModularFeature(TraceServices::ModuleFeatureName, &GUAFTraceModule)
695 Вызывает FEdGraphUtilities::UnregisterVisualPinFactory(GraphPanelPinFactory)
697 Вызывает DisableAssetWizard()
699 Вызывает IModularFeatures::Get().UnregisterModularFeature(UE::PIE::IOutOfDateAssetCompilation::GetModularFeatureName(), &PIE_UAFCompilationHandler)
```

<a id="sym-339258"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 702 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::RegisterLocatorFragmentEditorType(FName InLocatorFragmentEditorName)
```

Передаёт управление LocatorFragmentEditorNames.Add с аргументами InLocatorFragmentEditorName. Сам вызов записан как отдельная инструкция.

AST · строки 702–705

```
704 Вызывает LocatorFragmentEditorNames.Add(InLocatorFragmentEditorName)
```

<a id="sym-339259"></a>

## UE::UAF::Editor::FAnimNextEditorModule::UnregisterLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 707 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::UnregisterLocatorFragmentEditorType(FName InLocatorFragmentEditorName)
```

Передаёт управление LocatorFragmentEditorNames.Remove с аргументами InLocatorFragmentEditorName. Сам вызов записан как отдельная инструкция.

AST · строки 707–710

```
709 Вызывает LocatorFragmentEditorNames.Remove(InLocatorFragmentEditorName)
```

<a id="sym-339260"></a>

## UE::UAF::Editor::FAnimNextEditorModule::AddWorkspaceSupportedAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 712 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::AddWorkspaceSupportedAssetClass(const FTopLevelAssetPath & InClassAssetPath)
```

AST · строки 712–718

```
714 Если (InClassAssetPath.IsValid())
716   Вызывает SupportedAssetClasses.AddUnique(InClassAssetPath)
```

<a id="sym-339261"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RemoveWorkspaceSupportedAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 720 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::RemoveWorkspaceSupportedAssetClass(const FTopLevelAssetPath & InClassAssetPath)
```

AST · строки 720–726

```
722 Если (InClassAssetPath.IsValid())
724   Вызывает SupportedAssetClasses.Remove(InClassAssetPath)
```

<a id="sym-339262"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterGraphMenuActionsProvider

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 728 · function

```
FDelegateHandle UE::UAF::Editor::FAnimNextEditorModule::RegisterGraphMenuActionsProvider(const FOnCollectGraphMenuActionsDelegate & CollectDelegate)
```

Возвращает результат OnCollectGraphMenuActionsDelegateImpl.Add с аргументами CollectDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 728–731

```
730 Возвращает OnCollectGraphMenuActionsDelegateImpl.Add(CollectDelegate)
```

<a id="sym-339263"></a>

## UE::UAF::Editor::FAnimNextEditorModule::UnregisterGraphMenuActionsProvider

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 733 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::UnregisterGraphMenuActionsProvider(const FDelegateHandle & DelegateHandle)
```

Передаёт управление OnCollectGraphMenuActionsDelegateImpl.Remove с аргументами DelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 733–736

```
735 Вызывает OnCollectGraphMenuActionsDelegateImpl.Remove(DelegateHandle)
```

<a id="sym-339264"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterAssetCompilationHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 738 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::RegisterAssetCompilationHandler(const FTopLevelAssetPath & InClassPath,FAssetCompilationHandlerFactoryDelegate InAssetCompilationHandlerFactory)
```

AST · строки 738–742

```
740 Вызывает check(InAssetCompilationHandlerFactory.IsBound())
741 Вызывает AssetCompilationHandlerFactories.Add(InClassPath, InAssetCompilationHandlerFactory)
```

<a id="sym-339265"></a>

## UE::UAF::Editor::FAnimNextEditorModule::UnregisterAssetCompilationHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 744 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::UnregisterAssetCompilationHandler(const FTopLevelAssetPath & InClassPath)
```

Передаёт управление AssetCompilationHandlerFactories.Remove с аргументами InClassPath. Сам вызов записан как отдельная инструкция.

AST · строки 744–747

```
746 Вызывает AssetCompilationHandlerFactories.Remove(InClassPath)
```

<a id="sym-339266"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterNodeDblClickHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 749 · function

```
FDelegateHandle UE::UAF::Editor::FAnimNextEditorModule::RegisterNodeDblClickHandler(const FNodeDblClickNotificationDelegate & InNodeDblClickNotificationDelegate)
```

Возвращает результат OnNodeDblClickHandlerMulticast.Add с аргументами InNodeDblClickNotificationDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–752

```
751 Возвращает OnNodeDblClickHandlerMulticast.Add(InNodeDblClickNotificationDelegate)
```

<a id="sym-339267"></a>

## UE::UAF::Editor::FAnimNextEditorModule::UnregisterNodeDblClickHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 754 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::UnregisterNodeDblClickHandler(const FDelegateHandle & InDelegateHandle)
```

Передаёт управление OnNodeDblClickHandlerMulticast.Remove с аргументами InDelegateHandle. Сам вызов записан как отдельная инструкция.

AST · строки 754–757

```
756 Вызывает OnNodeDblClickHandlerMulticast.Remove(InDelegateHandle)
```

<a id="sym-339268"></a>

## UE::UAF::Editor::FAnimNextEditorModule::CollectGraphMenuActions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 759 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::CollectGraphMenuActions(const TWeakPtr<UE::Workspace::IWorkspaceEditor> & WorkspaceEditor,FGraphContextMenuBuilder & InContextMenuBuilder,const FActionMenuContextData & InActionMenuContextData)
```

AST · строки 759–945

```
761 Если (OnCollectGraphMenuActionsDelegateImpl.IsBound())
763   Вызывает OnCollectGraphMenuActionsDelegateImpl.Broadcast(WorkspaceEditor, InContextMenuBuilder, InActionMenuContextData)
766 Если (const URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(InContextMenuBuilder.CurrentGraph))
768   Объявляет — const URigVMGraph* Graph = RigVMEdGraph->GetModel();
769   Вызывает check(Graph)
771   Объявляет — const IRigVMClientHost* RigVMClientHost = InActionMenuContextData.RigVMClientHost;
772   Вызывает check(RigVMClientHost)
773   Объявляет — const URigVMHost* RigVMHost = InActionMenuContextData.RigVMHost;
774   Вызывает check(RigVMHost)
775   Объявляет — URigVMController* RigVMController = InActionMenuContextData.RigVMController;
776   Вызывает check(RigVMController)
777   Объявляет — const URigVMSchema* RigVMSchema = InActionMenuContextData.RigVMSchema;
778   Вызывает check(RigVMSchema)
779   Объявляет — const UUAFRigVMAssetEditorData* EditorData = InActionMenuContextData.EditorData;
780   Вызывает check(EditorData)
782   Перебор — for (const FRigVMFunction& Function : FRigVMRegistry::Get().GetFunctions())
784     Если (RigVMSchema == nullptr || !RigVMSchema->SupportsUnitFunction(RigVMController, &Function))
786       Переходит к следующей итерации — continue;
789     Объявляет — UScriptStruct* Struct = Function.Struct;
790     Если (Struct == nullptr)
792       Переходит к следующей итерации — continue;
796     Если (Function.Struct->HasMetaData(FRigVMStruct::DeprecatedMetaName))
798       Переходит к следующей итерации — continue;
802     Если (Function.Struct->HasMetaData(FRigVMStruct::HiddenMetaName))
804       Переходит к следующей итерации — continue;
808     Объявляет — static const UScriptStruct* TraitStackStruct = FindObjectChecked<UScriptStruct>(nullptr, TEXT("/Script/UAFAnimGraph.RigUnit_AnimNextTraitStack"));
809     Если (Struct && Struct->IsChildOf(TraitStackStruct))
811       Переходит к следующей итерации — continue;
814     Вызывает UE::UAF::Editor::FUtils::AddSchemaRigUnitAction(URigVMUnitNode::StaticClass(), Struct, Function, InContextMenuBuilder)
817   Перебор — for (const FRigVMDispatchFactory* Factory : FRigVMRegistry::Get().GetFactories())
819     Если (RigVMSchema == nullptr || !RigVMSchema->SupportsDispatchFactory(RigVMController, Factory))
821       Переходит к следующей итерации — continue;
824     Объявляет — const FRigVMTemplate* Template = Factory->GetTemplate();
825     Если (Template == nullptr)
827       Переходит к следующей итерации — continue;
831     Если (Factory->GetScriptStruct()->HasMetaData(FRigVMStruct::DeprecatedMetaName))
833       Переходит к следующей итерации — continue;
837     Если (Factory->GetScriptStruct()->HasMetaData(FRigVMStruct::HiddenMetaName))
839       Переходит к следующей итерации — continue;
842     Объявляет — FText NodeCategory = FText::FromString(Factory->GetCategory());
843     Объявляет — FText MenuDesc = FText::FromString(Factory->GetNodeTitle(FRigVMTemplateTypeMap()));
844     Объявляет — FText ToolTip = Factory->GetNodeTooltip(FRigVMTemplateTypeMap());
846     Вызывает InContextMenuBuilder.AddAction(MakeShared<FAnimNextSchemaAction_DispatchFactory>(Template->GetNotation(), NodeCategory, MenuDesc, ToolTip))
847   Операция — ;
849   Если (URigVMFunctionLibrary* LocalFunctionLibrary = RigVMClientHost->GetLocalFunctionLibrary())
851     Объявляет — const FSoftObjectPath LocalLibrarySoftPath = LocalFunctionLibrary->GetFunctionHostObjectPath();
853     Объявляет — TArray<URigVMLibraryNode*> Functions = LocalFunctionLibrary->GetFunctions();
854     Перебор — for (URigVMLibraryNode* FunctionLibraryNode : Functions)
856       Если (LocalFunctionLibrary->IsFunctionPublic(FunctionLibraryNode->GetFName()))
858         Переходит к следующей итерации — continue;
860       Объявляет — const FText NodeCategory = FText::FromString(FunctionLibraryNode->GetNodeCategory());
861       Объявляет — const FText MenuDesc = FText::FromString(FunctionLibraryNode->GetName());
862       Объявляет — const FText ToolTip = FunctionLibraryNode->GetToolTipText();
864       Вызывает InContextMenuBuilder.AddAction(MakeShared<FAnimNextSchemaAction_Function>(FunctionLibraryNode, NodeCategory, MenuDesc, ToolTip))
868   Объявляет — TMap<FAssetData, FRigVMGraphFunctionHeaderArray> FunctionExports;
869   Вызывает UncookedOnly::FUtils::GetExportedFunctionsFromAssetRegistry(UE::UAF::AnimNextPublicGraphFunctionsExportsRegistryTag, FunctionExports)
874   Перебор — for (const auto& Export : FunctionExports.Array())
876     Перебор — for (const FRigVMGraphFunctionHeader& FunctionHeader : Export.Value.Headers)
878       Если (FunctionHeader.LibraryPointer.IsValid())
880         Объявляет — const FText NodeCategory = FText::FromString(FunctionHeader.Category);
881         Объявляет — const FText MenuDesc = FText::FromString(FunctionHeader.NodeTitle);
882         Объявляет — const FText ToolTip = FunctionHeader.GetTooltip();
884         Вызывает InContextMenuBuilder.AddAction(MakeShared<FAnimNextSchemaAction_Function>(FunctionHeader, NodeCategory, MenuDesc, ToolTip))
889   Объявляет — TArray<UUAFRigVMAssetEditorData::FVariableInfo> VariableInfoArray;
890   Вызывает EditorData->GetAllVariables(VariableInfoArray, UUAFRigVMAssetEditorData::EVariableRecursion::IncludeShared, UUAFRigVMAssetEditorData::EVariableAccessFilter::All)
892   Объявляет — TArray<const UUAFRigVMAssetEditorData::FVariableInfo> ProcessedVariables;
894   Перебор — for (const UUAFRigVMAssetEditorData::FVariableInfo& VariableInfo : VariableInfoArray)
896     Вызывает InContextMenuBuilder.AddAction(MakeShared<FAnimNextSchemaAction_Variable>(VariableInfo.Name, VariableInfo.SourceObject, VariableInfo.Type, FAnimNextSchemaAction_Variable::EVariableAccessorChoice::Set))
897     Вызывает InContextMenuBuilder.AddAction(MakeShared<FAnimNextSchemaAction_Variable>(VariableInfo.Name, VariableInfo.SourceObject, VariableInfo.Type, FAnimNextSchemaAction_Variable::EVariableAccessorChoice::Get))
899     Вызывает ProcessedVariables.AddUnique(VariableInfo)
902   Вызывает InContextMenuBuilder.AddAction(MakeShared<FAnimNextSchemaAction_AddComment>())
905   Если (FWorkspaceOutlinerAssetReferenceItemData::IsAssetReference(InActionMenuContextData.Export))
907     Объявляет — TArray<FSoftObjectPath> AssetPaths;
908     Вызывает InActionMenuContextData.Export.GetAssetPaths(AssetPaths)
910     Перебор — for (const FSoftObjectPath& SoftObjectPath : AssetPaths)
912       Если (UUAFRigVMAsset* RigVMAsset = Cast<UUAFRigVMAsset>(SoftObjectPath.TryLoad()))
914         Если (UUAFRigVMAssetEditorData* AssetEditorData = UncookedOnly::FUtils::GetEditorData(RigVMAsset))
917           Если (AssetEditorData != EditorData)
919             Вызывает VariableInfoArray.Reset()
920             Вызывает AssetEditorData->GetAllVariables(VariableInfoArray, UUAFRigVMAssetEditorData::EVariableRecursion::IncludeShared, UUAFRigVMAssetEditorData::EVariableAccessFilter::All)
921             Перебор — for (const UUAFRigVMAssetEditorData::FVariableInfo& VariableInfo : VariableInfoArray)
923               Если (!ProcessedVariables.Contains(VariableInfo))
925                 Вызывает InContextMenuBuilder.AddAction(MakeShared<FAnimNextSchemaAction_Variable>(VariableInfo.Name, VariableInfo.SourceObject, VariableInfo.Type, FAnimNextSchemaAction_Variable::EVariableAccessorChoice::Set))
926                 Вызывает InContextMenuBuilder.AddAction(MakeShared<FAnimNextSchemaAction_Variable>(VariableInfo.Name, VariableInfo.SourceObject, VariableInfo.Type, FAnimNextSchemaAction_Variable::EVariableAccessorChoice::Get))
936   Если (InContextMenuBuilder.FromPin != nullptr)
938     Объявляет — const FAnimNextParamType ParamType = UE::UAF::UncookedOnly::FUtils::GetParamTypeFromPinType(InContextMenuBuilder.FromPin->PinType);
939     Если (ParamType.IsValid())
941       Вызывает InContextMenuBuilder.AddAction(MakeShared<FAnimNextSchemaAction_PromoteToVariable>())
```

<a id="sym-339269"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 947 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes(Workspace::IWorkspaceEditorModule & WorkspaceEditorModule)
```

AST · строки 947–1903

```
950 Объявляет — Workspace::FObjectDocumentArgs AnimNextModuleDocumentArgs( Workspace::FOnRedirectWorkspaceContext::CreateLambda([](const Workspace::FWorkspaceDocument& Document) -> UObject* { UObject* InObject = Document.GetObject(); if(UUAFSystem* Module = Cast<UUAFSystem>(InObject)) { UUAFSystem_EditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFSystem_EditorData>(Module); const TInstancedStruct<FWorkspaceOutlinerItemData>& ExportData = Document.Export.GetData(); if (ExportData.GetScriptStruct() == FAnimNextGraphOutlinerData::StaticStruct()) { const FAnimNextGraphOutlinerData& TypeData = ExportData.Get<FAnimNextGraphOutlinerData>(); if (UAnimNextEventGraphEntry* Entry = Cast<UAnimNextEventGraphEntry>(TypeData.GetEntry())) { return Entry->GetEdGraph(); } } // Redirect to the inner graph, if any UAnimNextEventGraphEntry* EventGraphEntry = EditorData->FindFirstEntryOfType<UAnimNextEventGraphEntry>(); if(EventGraphEntry) { return EventGraphEntry->GetEdGraph(); } return nullptr; } return InObject; }));
981 Записывает в AnimNextModuleDocumentArgs.DocumentEditorMode значение UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace
983 Вызывает WorkspaceEditorModule.RegisterObjectDocumentType(SystemTopLevelAssetPath, AnimNextModuleDocumentArgs)
986 Объявляет — Workspace::FGraphDocumentWidgetArgs GraphArgs;
987 Записывает в GraphArgs.SpawnLocation значение Workspace::WorkspaceTabs::TopMiddleDocumentArea
988 Записывает в GraphArgs.OnCreateActionMenu значение Workspace::FOnCreateActionMenu::CreateLambda([this](const Workspace::FWorkspaceEditorContext& InContext, UEdGraph* InGraph, const FVector2D& InNodePosition, const TArray<UEdGraphPin*>& InDraggedPins, bool bAutoExpand, SGraphEditor::FActionMenuClosed InOnMenuClosed) { const FString WorkspaceAssetPath = FExternalPackageHelper::GetExternalObjectsPath(InContext.WorkspaceEditor->GetPackageName()); TWeakPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditorWeak = InContext.WorkspaceEditor.ToWeakPtr(); TSharedRef<SActionMenu> ActionMenu = SNew(SActionMenu, InGraph, InContext.Document.Export) .AutoExpandActionMenu(bAutoExpand) .NewNodePosition(InNodePosition) .DraggedFromPins(InDraggedPins) .OnClosedCallback(InOnMenuClosed) .OnCollectGraphActionsCallback(SActionMenu::FCollectAllGraphActions::CreateLambda([this, WorkspaceEditorWeak](FGraphContextMenuBuilder& InContextMenuBuilder, const FActionMenuContextData& InActionMenuContextData) { CollectGraphMenuActions(WorkspaceEditorWeak, InContextMenuBuilder, InActionMenuContextData); })); TSharedPtr<SWidget> FilterTextBox = StaticCastSharedRef<SWidget>(ActionMenu->GetFilterTextBox()); return FActionMenuContent(StaticCastSharedRef<SWidget>(ActionMenu), FilterTextBox); })
1006 Записывает в GraphArgs.OnNodeTextCommitted значение Workspace::FOnNodeTextCommitted::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext, const FText& NewText, ETextCommit::Type CommitInfo, UEdGraphNode* NodeBeingChanged) { URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(NodeBeingChanged->GetGraph()); if (RigVMEdGraph == nullptr) { return; } UEdGraphNode_Comment* CommentBeingChanged = Cast<UEdGraphNode_Comment>(NodeBeingChanged); if (CommentBeingChanged != nullptr) { RigVMEdGraph->GetController()->SetCommentTextByName(CommentBeingChanged->GetFName(), NewText.ToString(), CommentBeingChanged->FontSize, CommentBeingChanged->bCommentBubbleVisible, CommentBeingChanged->bColorCommentBubble, true, true); return; } URigVMEdGraphNode* RigVMNodeBeingChanged = Cast<URigVMEdGraphNode>(NodeBeingChanged); if (RigVMNodeBeingChanged != nullptr) { RigVMEdGraph->GetController()->SetNodeTitle(RigVMNodeBeingChanged->GetModelNode(), NewText.ToString(), true, true, true); return; } })
1028 Записывает в GraphArgs.OnCanDeleteSelectedNodes значение Workspace::FOnCanPerformActionOnSelectedNodes::CreateLambda([this](const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes) { if(InSelectedNodes.Num() > 0) { for(UObject* NodeObject : InSelectedNodes) { // If any nodes allow deleting, then do not disable the delete option const UEdGraphNode* Node = Cast<UEdGraphNode>(NodeObject); if(Node && Node->CanUserDeleteNode()) { return true; } } } return false; })
1044 Записывает в GraphArgs.OnDeleteSelectedNodes значение Workspace::FOnPerformActionOnSelectedNodes::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes) { if(InSelectedNodes.IsEmpty()) { return; } URigVMController* Controller = nullptr; bool bRelinkPins = false; TArray<URigVMNode*> NodesToRemove; for (FGraphPanelSelectionSet::TConstIterator NodeIt(InSelectedNodes); NodeIt; ++NodeIt) { if (UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt)) { URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(Node->GetGraph()); if (RigVMEdGraph == nullptr) { continue; } if(Controller == nullptr) { Controller = RigVMEdGraph->GetController(); } if (Node->CanUserDeleteNode()) { if (const URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(Node)) { bRelinkPins = bRelinkPins || FSlateApplication::Get().GetModifierKeys().IsShiftDown(); if(URigVMGraph* Model = RigVMEdGraph->GetModel()) { if(URigVMNode* ModelNode = Model->FindNodeByName(*RigVMEdGraphNode->GetModelNodePath())) { NodesToRemove.Add(ModelNode); } } } else if (const UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(Node)) { if(URigVMGraph* Model = RigVMEdGraph->GetModel()) { if(URigVMNode* ModelNode = Model->FindNodeByName(CommentNode->GetFName())) { NodesToRemove.Add(ModelNode); } } } else { Node->GetGraph()->RemoveNode(Node); } } } } if(NodesToRemove.IsEmpty() || Controller == nullptr) { return; } Controller->OpenUndoBracket(TEXT("Delete selected nodes")); if(bRelinkPins && NodesToRemove.Num() == 1) { Controller->RelinkSourceAndTargetPins(NodesToRemove[0], true);; } Controller->RemoveNodes(NodesToRemove, true, true); Controller->CloseUndoBracket(); InContext.WorkspaceEditor->SetDetailsObjects({}); })
1117 Записывает в GraphArgs.OnCanCopySelectedNodes значение Workspace::FOnCanPerformActionOnSelectedNodes::CreateLambda([this](const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes) { if(InSelectedNodes.Num() > 0) { return true; } return false; })
1125 Записывает в GraphArgs.OnCopySelectedNodes значение Workspace::FOnPerformActionOnSelectedNodes::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes) { if(InSelectedNodes.IsEmpty()) { return; } URigVMEdGraph* RigVMEdGraph = InContext.Document.GetTypedObject<URigVMEdGraph>(); if (RigVMEdGraph == nullptr) { return; } URigVMController* Controller = RigVMEdGraph->GetController(); FString ExportedText = Controller->ExportSelectedNodesToText(); FPlatformApplicationMisc::ClipboardCopy(*ExportedText); })
1143 Записывает в GraphArgs.OnCanPasteNodes значение Workspace::FOnCanPasteNodes::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext, const FString& InImportData) { bool bCanUserImportNodes = false; if (!InImportData.IsEmpty()) { bCanUserImportNodes = true; } return bCanUserImportNodes; })
1154 Записывает в GraphArgs.OnPasteNodes значение Workspace::FOnPasteNodes::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext, const FVector2D& InPasteLocation, const FString& InImportData) { if(InImportData.IsEmpty()) { return; } URigVMEdGraph* RigVMEdGraph = InContext.Document.GetTypedObject<URigVMEdGraph>(); if (RigVMEdGraph == nullptr) { return; } if (IRigVMClientHost* RigVMClientHost = RigVMEdGraph->GetImplementingOuter<IRigVMClientHost>()) { FString TextToImport; FPlatformApplicationMisc::ClipboardPaste(TextToImport); URigVMController* Controller = RigVMEdGraph->GetController(); Controller->OpenUndoBracket(TEXT("Pasted Nodes.")); if (UE::RigVM::Editor::Tools::PasteNodes(InPasteLocation, TextToImport, Controller, RigVMEdGraph->GetModel(), RigVMClientHost->GetLocalFunctionLibrary(), RigVMClientHost->GetRigVMGraphFunctionHost().GetInterface(), true, true)) { Controller->CloseUndoBracket(); } else { Controller->CancelUndoBracket(); } } })
1185 Объявляет — UE::Workspace::FOnCanPerformActionOnSelectedNodes& OnCanCopySelectedNodes = GraphArgs.OnCanCopySelectedNodes;
1186 Объявляет — UE::Workspace::FOnCanPerformActionOnSelectedNodes& OnCanDeleteSelectedNodes = GraphArgs.OnCanDeleteSelectedNodes;
1187 Записывает в GraphArgs.OnCanCutSelectedNodes значение Workspace::FOnCanPerformActionOnSelectedNodes::CreateLambda([OnCanCopySelectedNodes, OnCanDeleteSelectedNodes](const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes) { bool bCanUserCopyNode = false; if (OnCanCopySelectedNodes.IsBound() && OnCanDeleteSelectedNodes.IsBound()) { bCanUserCopyNode = OnCanCopySelectedNodes.Execute(InContext, InSelectedNodes) && OnCanDeleteSelectedNodes.Execute(InContext, InSelectedNodes); } return bCanUserCopyNode; })
1198 Объявляет — UE::Workspace::FOnPerformActionOnSelectedNodes& OnCopySelectedNodes = GraphArgs.OnCopySelectedNodes;
1199 Объявляет — UE::Workspace::FOnPerformActionOnSelectedNodes& OnDeleteSelectedNodes = GraphArgs.OnDeleteSelectedNodes;
1200 Записывает в GraphArgs.OnCutSelectedNodes значение Workspace::FOnPerformActionOnSelectedNodes::CreateLambda([OnCopySelectedNodes, OnDeleteSelectedNodes](const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes) { if (InSelectedNodes.IsEmpty()) { return; } URigVMEdGraph* RigVMEdGraph = InContext.Document.GetTypedObject<URigVMEdGraph>(); if (RigVMEdGraph == nullptr) { return; } if (OnCopySelectedNodes.IsBound() && OnDeleteSelectedNodes.IsBound()) { URigVMController* Controller = RigVMEdGraph->GetController(); OnCopySelectedNodes.Execute(InContext, InSelectedNodes); Controller->OpenUndoBracket(TEXT("Cut Nodes.")); OnDeleteSelectedNodes.Execute(InContext, InSelectedNodes); Controller->CloseUndoBracket(); InContext.WorkspaceEditor->SetDetailsObjects({}); } })
1227 Объявляет — UE::Workspace::FOnCanPasteNodes& OnCanPasteNodes = GraphArgs.OnCanPasteNodes;
1228 Записывает в GraphArgs.OnCanDuplicateSelectedNodes значение Workspace::FOnCanPerformActionOnSelectedNodes::CreateLambda([OnCanCopySelectedNodes, OnCanPasteNodes](const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes) { bool bCanUserCopyNode = false; if (OnCanCopySelectedNodes.IsBound() && OnCanPasteNodes.IsBound()) { FString TextToImport; FPlatformApplicationMisc::ClipboardPaste(TextToImport); bCanUserCopyNode = OnCanCopySelectedNodes.Execute(InContext, InSelectedNodes) && OnCanPasteNodes.Execute(InContext, TextToImport); } return bCanUserCopyNode; })
1242 Объявляет — UE::Workspace::FOnPasteNodes& OnPasteNodes = GraphArgs.OnPasteNodes;
1243 Записывает в GraphArgs.OnDuplicateSelectedNodes значение Workspace::FOnDuplicateSelectedNodes::CreateLambda([this, OnCopySelectedNodes, OnPasteNodes](const Workspace::FWorkspaceEditorContext& InContext, const FVector2D& InPasteLocation, const FGraphPanelSelectionSet& InSelectedNodes) { if (InSelectedNodes.IsEmpty()) { return; } URigVMEdGraph* RigVMEdGraph = InContext.Document.GetTypedObject<URigVMEdGraph>(); if (RigVMEdGraph == nullptr) { return; } if (OnCopySelectedNodes.IsBound() && OnPasteNodes.IsBound()) { OnCopySelectedNodes.Execute(InContext, InSelectedNodes); FString TextToImport; FPlatformApplicationMisc::ClipboardPaste(TextToImport); URigVMController* Controller = RigVMEdGraph->GetController(); Controller->OpenUndoBracket(TEXT("Duplicate Nodes.")); OnPasteNodes.Execute(InContext, InPasteLocation, TextToImport); Controller->CloseUndoBracket(); } })
1270 Записывает в GraphArgs.OnGraphSelectionChanged значение Workspace::FOnGraphSelectionChanged::CreateLambda([this](const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& NewSelection) { URigVMEdGraph* RigVMEdGraph = InContext.Document.GetTypedObject<URigVMEdGraph>(); if (RigVMEdGraph == nullptr) { return; } if (RigVMEdGraph->bIsSelecting || GIsTransacting) { return; } TGuardValue<bool> SelectGuard(RigVMEdGraph->bIsSelecting, true); TArray<FName> NodeNamesToSelect; TArray<UObject*> ObjectsToSelect; for (UObject* Object : NewSelection) { if (const URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(Object)) { NodeNamesToSelect.Add(RigVMEdGraphNode->GetModelNodeName()); if (const URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(RigVMEdGraphNode->GetModelNode())) { if (const URigVMLibraryNode* LibraryNode = FunctionReferenceNode->LoadReferencedNode()) { if (const URigVMGraph* ContainedGraph = LibraryNode->GetContainedGraph()) { if (const IRigVMClientHost* Host = LibraryNode->GetImplementingOuter<IRigVMClientHost>()) { if (URigVMEdGraph* ContainedEdGraph = Cast<URigVMEdGraph>(Host->GetEditorObjectForRigVMGraph(ContainedGraph))) { ObjectsToSelect.Add(ContainedEdGraph); continue; } } } } } else if (const URigVMFunctionInterfaceNode* InterfaceNode = Cast<URigVMFunctionInterfaceNode>(RigVMEdGraphNode->GetModelNode())) { if (const URigVMCollapseNode* CollapseNodeOwner = InterfaceNode->FindReferencedNode()) { const URigVMGraph* ContainedGraph = CollapseNodeOwner->GetContainedGraph(); const IRigVMClientHost* RigVMClientHost = CollapseNodeOwner->GetImplementingOuter<IRigVMClientHost>(); if (ContainedGraph && RigVMClientHost) { if (URigVMEdGraph* ContainedEdGraph = Cast<URigVMEdGraph>(RigVMClientHost->GetEditorObjectForRigVMGraph(ContainedGraph))) { ObjectsToSelect.Add(ContainedEdGraph); continue; } } } } else if (const URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(RigVMEdGraphNode->GetModelNode())) { const UUAFRigVMAssetEditorData* EditorData = nullptr; FGuid VariableGUID; if (const UUAFSharedVariableNode* SharedVarNode = Cast<UUAFSharedVariableNode>(VariableNode)) { EditorData = SharedVarNode->Asset ? UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(SharedVarNode->Asset.Get()) : nullptr; VariableGUID = SharedVarNode->CachedGuid; } else { EditorData = VariableNode->GetTypedOuter<UUAFRigVMAssetEditorData>(); VariableGUID = VariableNode->GetVariableGuid(); } if (VariableGUID.IsValid()) { if (EditorData) { UAnimNextVariableEntry* Entry = nullptr; EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([VariableGUID, &Entry](UAnimNextVariableEntry* VariableEntry) { if (VariableEntry->GetGuid() == VariableGUID) { Entry = VariableEntry; return false; } return true; }); if (Entry) { ObjectsToSelect.Add(Entry); continue; } else { UE_LOGFMT(LogAnimation, Warning, "Could not find a valid entry for [{0}] in [{1}]", VariableNode->GetVariableName(), EditorData->GetFName()); } } else { UE_LOGFMT(LogAnimation, Warning, "Could not resolve valid editor data for [{0}]", VariableNode->GetVariableName()); } } else { UE_LOGFMT(LogAnimation, Warning, "Could not resolve variable GUID for [{0}]", VariableNode->GetVariableName()); } } } else if (const UEdGraphNode* Node = Cast<UEdGraphNode>(Object)) { NodeNamesToSelect.Add(Node->GetFName()); } ObjectsToSelect.Add(Object); } RigVMEdGraph->GetController()->SetNodeSelection(NodeNamesToSelect, true, true); InContext.WorkspaceEditor->SetDetailsObjects(ObjectsToSelect); })
1389 Записывает в GraphArgs.OnNodeDoubleClicked значение Workspace::FOnNodeDoubleClicked::CreateLambda([this](const Workspace::FWorkspaceEditorContext& InContext, const UEdGraphNode* InNode) { if (const UAnimNextEdGraphNode* RigVMEdGraphNode = Cast<UAnimNextEdGraphNode>(InNode)) { const URigVMNode* ModelNode = RigVMEdGraphNode->GetModelNode(); if (OnNodeDblClickHandlerMulticast.IsBound()) { OnNodeDblClickHandlerMulticast.Broadcast(InContext, InNode); } if (const URigVMLibraryNode* LibraryNode = Cast<URigVMLibraryNode>(ModelNode)) { URigVMGraph* ContainedGraph = LibraryNode->GetContainedGraph(); if (const URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(LibraryNode)) { if (URigVMLibraryNode* ReferencedNode = FunctionReferenceNode->LoadReferencedNode()) { ContainedGraph = ReferencedNode->GetContainedGraph(); } } if (ContainedGraph) { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = InContext.WorkspaceEditor) { if (IRigVMClientHost* RigVMClientHost = ContainedGraph->GetImplementingOuter<IRigVMClientHost>()) { if (const UObject* EditorObject = RigVMClientHost->GetEditorObjectForRigVMGraph(ContainedGraph)) { const FSoftObjectPath GraphSoftPath = EditorObject; if (GraphSoftPath.IsValid() && GraphSoftPath.IsSubobject()) { FDocumentTracker::EOpenDocumentCause OpenCause = FDocumentTracker::NavigatingCurrentDocument; if (const UUAFEditorUserSettings* UAFEditorUserSettings = GetMutableDefault<UUAFEditorUserSettings>()) { if (UAFEditorUserSettings->bAutoOpenFunctionsInSeparateTabs) { OpenCause = FDocumentTracker::OpenNewDocument; } } FWorkspaceOutlinerItemExport Export = FWorkspaceOutlinerItemExport(*GraphSoftPath.GetSubPathUtf8String(), GraphSoftPath.GetWithoutSubPath()); WorkspaceEditor->OpenExports({ Export }, OpenCause); } } } } } } } })
1442 Записывает в GraphArgs.OnGraphDocumentCreated значение Workspace::FOnGraphDocumentCreated::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext, TSharedPtr<SWidget> InGraphWidget) { if (UAnimNextEdGraph* EdGraph = InContext.Document.GetTypedObject<UAnimNextEdGraph>()) { if(UUAFRigVMAssetEditorData* EditorData = EdGraph->GetTypedOuter<UUAFRigVMAssetEditorData>()) { EditorData->RigVMGraphModifiedEvent.AddSPLambda(InGraphWidget.Get(), [EditorData, WeakWorkspaceEditor = TWeakPtr<Workspace::IWorkspaceEditor>(InContext.WorkspaceEditor)](ERigVMGraphNotifType InNotifType, URigVMGraph* InGraph, UObject* InSubject) { switch (InNotifType) { case ERigVMGraphNotifType::NodeRemoved: { if (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(InSubject)) { if (UEdGraph* EdGraph = Cast<UEdGraph>(EditorData->GetEditorObjectForRigVMGraph(CollapseNode->GetContainedGraph()))) { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin()) { WorkspaceEditor->CloseObjects({ EdGraph }); WorkspaceEditor->SetDetailsObjects({}); } } } else if(URigVMFunctionReferenceNode* FunctionRefNode = Cast<URigVMFunctionReferenceNode>(InSubject)) { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin()) { WorkspaceEditor->SetDetailsObjects({}); } } break; } default: { break; } } }); } } })
1483 Записывает в GraphArgs.OnCanOpenInNewTab значение Workspace::FOnCanPerformActionOnSelectedNodes::CreateLambda([this](const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes) { for (FGraphPanelSelectionSet::TConstIterator NodeIt(InSelectedNodes); NodeIt; ++NodeIt) { URigVMGraph* ContainedGraph = nullptr; if (const UAnimNextEdGraphNode* RigVMEdGraphNode = Cast<UAnimNextEdGraphNode>(*NodeIt)) { const URigVMNode* ModelNode = RigVMEdGraphNode->GetModelNode(); if (const URigVMLibraryNode* LibraryNode = Cast<URigVMLibraryNode>(ModelNode)) { ContainedGraph = LibraryNode->GetContainedGraph(); if (const URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(LibraryNode)) { if (const URigVMLibraryNode* ReferencedNode = FunctionReferenceNode->LoadReferencedNode()) { ContainedGraph = ReferencedNode->GetContainedGraph(); } } } if (ContainedGraph) { return true; } } } return false; })
1512 Записывает в GraphArgs.OnOpenInNewTab значение Workspace::FOnPerformActionOnSelectedNodes::CreateLambda([this](const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes) { TArray<FWorkspaceOutlinerItemExport> ExportsToOpen; for (FGraphPanelSelectionSet::TConstIterator NodeIt(InSelectedNodes); NodeIt; ++NodeIt) { if (const UAnimNextEdGraphNode* RigVMEdGraphNode = Cast<UAnimNextEdGraphNode>(*NodeIt)) { const URigVMNode* ModelNode = RigVMEdGraphNode->GetModelNode(); if (const URigVMLibraryNode* LibraryNode = Cast<URigVMLibraryNode>(ModelNode)) { const URigVMGraph* ContainedGraph = nullptr; if (const URigVMCollapseNode* CollapsedNode = Cast<URigVMCollapseNode>(ModelNode)) { ContainedGraph = CollapsedNode->GetContainedGraph(); } else if(const URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(ModelNode)) { if (const URigVMLibraryNode* ReferencedNode = FunctionReferenceNode->LoadReferencedNode()) { ContainedGraph = ReferencedNode->GetContainedGraph(); } } if (ContainedGraph) { if (const IRigVMClientHost* RigVMClientHost = ContainedGraph->GetImplementingOuter<IRigVMClientHost>()) { if (const UObject* EditorObject = RigVMClientHost->GetEditorObjectForRigVMGraph(ContainedGraph)) { const FSoftObjectPath GraphSoftPath = EditorObject; if (GraphSoftPath.IsValid() && GraphSoftPath.IsSubobject()) { const FWorkspaceOutlinerItemExport ParentExport = InContext.Document.Export; FWorkspaceOutlinerItemExport& Export = ExportsToOpen.Add_GetRef(FWorkspaceOutlinerItemExport(*GraphSoftPath.GetSubPathUtf8String(), ParentExport)); } } } } } } } if (ExportsToOpen.Num() > 0) { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = InContext.WorkspaceEditor) { WorkspaceEditor->OpenExports(ExportsToOpen, FDocumentTracker::EOpenDocumentCause::ForceOpenNewDocument); } } })
1562 Записывает в GraphArgs.OnCreateComment значение Workspace::FOnCreateComment::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext, const FVector2f& GraphLocation) { if (UAnimNextEdGraph* EdGraph = InContext.Document.GetTypedObject<UAnimNextEdGraph>()) { if (URigVMController* Controller = EdGraph->GetController()) { Controller->OpenUndoBracket(TEXT("Create Comment")); TArray<UEdGraphPin*> Pins; FAnimNextSchemaAction_AddComment CommentAction; UEdGraphNode* EdNode = CommentAction.PerformAction(EdGraph, Pins, GraphLocation); Controller->CloseUndoBracket(); } } })
1577 Объявляет — Workspace::FObjectDocumentArgs GraphDocumentArgs = WorkspaceEditorModule.CreateGraphDocumentArgs(GraphArgs);
1578 Объявляет — Workspace::FOnMakeDocumentWidget WorkspaceMakeDocumentWidgetDelegate = GraphDocumentArgs.OnMakeDocumentWidget;
1579 Записывает в GraphDocumentArgs.OnMakeDocumentWidget значение Workspace::FOnMakeDocumentWidget::CreateLambda([WorkspaceMakeDocumentWidgetDelegate](const Workspace::FWorkspaceEditorContext& InContext) { TWeakPtr<Workspace::IWorkspaceEditor> WeakWorkspaceEditor = InContext.WorkspaceEditor; if (UAnimNextEdGraph* EdGraph = InContext.Document.GetTypedObject<UAnimNextEdGraph>()) { UUAFRigVMAssetEditorData* EditorData = EdGraph->GetTypedOuter<UUAFRigVMAssetEditorData>(); if(EditorData) { // If we are dirty, make sure to reconstruct our nodes and recompile as needed if (EditorData->bVMRecompilationRequired) { EditorData->ReconstructAllNodes(); EditorData->RecompileVMIfRequired(); } EditorData->InteractionBracketFinished.RemoveAll(&InContext.WorkspaceEditor.Get()); EditorData->InteractionBracketFinished.AddSPLambda(&InContext.WorkspaceEditor.Get(), [WeakWorkspaceEditor](UUAFRigVMAssetEditorData* InEditorData) { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin()) { WorkspaceEditor->RefreshDetails(); } }); EditorData->RigVMCompiledEvent.RemoveAll(&InContext.WorkspaceEditor.Get()); EditorData->RigVMCompiledEvent.AddSPLambda(&InContext.WorkspaceEditor.Get(), [WeakWorkspaceEditor](UObject*, URigVM*, FRigVMExtendedExecuteContext&) { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin()) { int32 NumEntries = FMessageLog("AnimNextCompilerResults").NumMessages(EMessageSeverity::Warning); if(NumEntries > 0) { WorkspaceEditor->GetTabManager()->TryInvokeTab(FTabId(CompilerResultsTabName)); } } }); // Register any general AnimNext commands on document make if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin()) { const TSharedRef<FUICommandList>& CommandList = WorkspaceEditor->GetToolkitCommands(); { const FAnimNextRigVMAssetCommands& Commands = FAnimNextRigVMAssetCommands::Get(); auto TryFindAnimNextRigVMAsset = [WeakWorkspaceEditor]() { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditorPinned = WeakWorkspaceEditor.Pin()) { if (TSharedPtr<SDockTab> Tab = WorkspaceEditorPinned->GetTabManager()->TryInvokeTab(FTabId(FindTabName))) { TSharedRef<SFindInAnimNextRigVMAsset> FindInAnimNextRigVMAssetWidget = StaticCastSharedRef<SFindInAnimNextRigVMAsset>(Tab->GetContent()); FindInAnimNextRigVMAssetWidget->FocusForUse(); } } }; CommandList->MapAction(Commands.FindInAnimNextRigVMAsset, FExecuteAction::CreateLambda(TryFindAnimNextRigVMAsset)); auto TryFindAndReplaceAnimNextRigVMAsset = [WeakWorkspaceEditor]() { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditorPinned = WeakWorkspaceEditor.Pin()) { if (TSharedPtr<SDockTab> Tab = WorkspaceEditorPinned->GetTabManager()->TryInvokeTab(FTabId(FindAndReplaceTabName))) { TSharedRef<IAnimAssetFindReplace> FindInAnimNextRigVMAssetWidget = StaticCastSharedRef<IAnimAssetFindReplace>(Tab->GetContent()); Tab->DrawAttention(); } } }; CommandList->MapAction(Commands.FindAndReplaceInAnimNextRigVMAsset, FExecuteAction::CreateLambda(TryFindAndReplaceAnimNextRigVMAsset)); if (bEnableUAFBrowser) { auto OpenUAFBrowser = [WeakWorkspaceEditor]() { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditorPinned = WeakWorkspaceEditor.Pin()) { if (const UUAFEditorUserSettings* UAFEditorUserSettings = GetDefault<UUAFEditorUserSettings>()) { if (UAFEditorUserSettings->bSummonUAFBrowserHotkeyOpensSidebar) { WorkspaceEditorPinned->GetTabManager()->TryToggleSidebarTab(FUAFBrowserTabSummoner::SidebarTabID); } else { FUAFBrowserTabSummoner::ToggleDrawer(); } } } }; CommandList->MapAction(Commands.OpenUAFBrowser, FExecuteAction::CreateLambda(OpenUAFBrowser)); } } } } } if (WorkspaceMakeDocumentWidgetDelegate.IsBound()) { return WorkspaceMakeDocumentWidgetDelegate.Execute(InContext); } return SNullWidget::NullWidget; })
1691 Записывает в GraphDocumentArgs.OnGetDocumentBreadcrumbTrail значение Workspace::FOnGetDocumentBreadcrumbTrail::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext, TArray<TSharedPtr<Workspace::FWorkspaceBreadcrumb>>& OutBreadcrumbs) { if (URigVMEdGraph* EdGraph = InContext.Document.GetTypedObject<UAnimNextEdGraph>()) { if (UUAFRigVMAssetEditorData* EditorData = EdGraph->GetTypedOuter<UUAFRigVMAssetEditorData>()) { // Iterate model tree, so we display all graph parents until we reach the Entry URigVMGraph* ModelGraph = EdGraph->GetModel(); while (ModelGraph != nullptr) { URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(EditorData->GetEditorObjectForRigVMGraph(ModelGraph)); if (RigVMEdGraph != nullptr && EditorData->GetLocalFunctionLibrary() != RigVMEdGraph->GetModel()) { const TSharedPtr<Workspace::FWorkspaceBreadcrumb>& GraphCrumb = OutBreadcrumbs.Add_GetRef(MakeShared<Workspace::FWorkspaceBreadcrumb>()); TWeakObjectPtr<URigVMEdGraph> WeakEdGraph = RigVMEdGraph; TWeakPtr<Workspace::IWorkspaceEditor> WeakWorkspaceEditor = InContext.WorkspaceEditor; TWeakObjectPtr<const UUAFRigVMAssetEditorData> WeakEditorData = EditorData; FText GraphName; if (WeakEdGraph.IsValid()) { if (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(WeakEdGraph->GetModel()->GetOuter())) { GraphName = FText::FromName(CollapseNode->GetFName()); } else if (URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(WeakEdGraph->GetModel()->GetOuter())) { if (URigVMLibraryNode* ReferencedNode = Cast<URigVMLibraryNode>(FunctionReferenceNode->GetReferencedFunctionHeader().LibraryPointer.GetNodeSoftPath().ResolveObject())) { GraphName = FText::FromName(ReferencedNode->GetFName()); } } if (GraphName.IsEmpty()) { if (WeakEditorData.IsValid() && WeakEditorData->GetLocalFunctionLibrary() == WeakEdGraph->GetModel()) { GraphName = UE::UAF::UncookedOnly::FUtils::GetFunctionLibraryDisplayName(); } else if(UUAFRigVMAssetEntry* Entry = WeakEdGraph->GetTypedOuter<UUAFRigVMAssetEntry>()) { GraphName = Entry->GetDisplayName(); } else { GraphName = FText::FromName(WeakEdGraph->GetFName()); } } } GraphCrumb->OnGetLabel = Workspace::FWorkspaceBreadcrumb::FOnGetBreadcrumbLabel::CreateLambda( [GraphName] { return GraphName; }); GraphCrumb->CanSave = Workspace::FWorkspaceBreadcrumb::FCanSaveBreadcrumb::CreateLambda( [WeakEdGraph] { if (const URigVMEdGraph* Graph = WeakEdGraph.Get()) { return Graph->GetPackage()->IsDirty(); } return false; } ); GraphCrumb->OnClicked = Workspace::FWorkspaceBreadcrumb::FOnBreadcrumbClicked::CreateLambda( [WeakEditorData, WeakEdGraph, WeakWorkspaceEditor, Export = InContext.Document.Export] { if (const TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin()) { SharedWorkspaceEditor->OpenExports({ Export }); } } ); GraphCrumb->OnSave = Workspace::FWorkspaceBreadcrumb::FOnSaveBreadcrumb::CreateLambda( [WeakEdGraph] { if (const URigVMEdGraph* Graph = WeakEdGraph.Get()) { FEditorFileUtils::PromptForCheckoutAndSave({ Graph->GetPackage() }, false, /*bPromptToSave=*/ false); } } ); } ModelGraph = ModelGraph->GetTypedOuter<URigVMGraph>(); } // Display the Asset if(UUAFRigVMAsset* OuterAsset = UncookedOnly::FUtils::GetAsset<UUAFRigVMAsset>(EditorData)) { const TSharedPtr<Workspace::FWorkspaceBreadcrumb>& OuterGraphCrumb = OutBreadcrumbs.Add_GetRef(MakeShared<Workspace::FWorkspaceBreadcrumb>()); TWeakObjectPtr<UUAFRigVMAsset> WeakOuterAsset = OuterAsset; TWeakPtr<Workspace::IWorkspaceEditor> WeakWorkspaceEditor = InContext.WorkspaceEditor; OuterGraphCrumb->OnGetLabel = Workspace::FWorkspaceBreadcrumb::FOnGetBreadcrumbLabel::CreateLambda([AssetName = OuterAsset->GetFName()]{ return FText::FromName(AssetName); }); OuterGraphCrumb->OnClicked = Workspace::FWorkspaceBreadcrumb::FOnBreadcrumbClicked::CreateLambda( [WeakOuterAsset, WeakWorkspaceEditor, Export = InContext.Document.Export] { if (const TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin()) { SharedWorkspaceEditor->OpenExports({Export}); } } ); OuterGraphCrumb->CanSave = Workspace::FWorkspaceBreadcrumb::FCanSaveBreadcrumb::CreateLambda( [WeakOuterAsset] { if (UUAFRigVMAsset* Asset = WeakOuterAsset.Get()) { return Asset->GetPackage()->IsDirty(); } return false; } ); OuterGraphCrumb->OnSave = Workspace::FWorkspaceBreadcrumb::FOnSaveBreadcrumb::CreateLambda( [WeakOuterAsset] { if (UUAFRigVMAsset* Asset = WeakOuterAsset.Get()) { FEditorFileUtils::PromptForCheckoutAndSave({Asset->GetPackage()}, false, /*bPromptToSave=*/ false); } } ); } } } })
1822 Записывает в GraphDocumentArgs.DocumentEditorMode значение UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace
1824 Вызывает WorkspaceEditorModule.RegisterObjectDocumentType(FTopLevelAssetPath(TEXT("/Script/UAFUncookedOnly.AnimNextEdGraph")), GraphDocumentArgs)
1826 Объявляет — Workspace::FDocumentSubObjectArgs GraphNodeSubObjectArgs;
1827 Записывает в GraphNodeSubObjectArgs.OnGetDocumentForSubObject значение Workspace::FOnGetDocumentForSubObject::CreateLambda([](const UObject* InObject) -> UObject* { if(const UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(InObject)) { return EdGraphNode->GetTypedOuter<UAnimNextEdGraph>(); } return nullptr; })
1835 Записывает в GraphNodeSubObjectArgs.OnPostDocumentOpenedForSubObject значение Workspace::FOnPostDocumentOpenedForSubObject::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext, TSharedRef<SWidget> InWidget, UObject* InObject) { if(UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(InObject)) { check(InWidget->GetType() == TEXT("SGraphEditor")); TSharedPtr<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(InWidget); GraphEditor->JumpToNode(EdGraphNode, false); } })
1845 Вызывает WorkspaceEditorModule.RegisterDocumentSubObjectType(FTopLevelAssetPath(TEXT("/Script/UAFUncookedOnly.AnimNextEdGraphNode")), GraphNodeSubObjectArgs)
1849 Объявляет — Workspace::FObjectDocumentArgs DocumentArgs;
1850 Записывает в DocumentArgs.DocumentEditorMode значение UAnimNextWorkspaceEditorMode::EM_AnimNextWorkspace
1852 Записывает в DocumentArgs.OnMakeDocumentWidget значение Workspace::FOnMakeDocumentWidget::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext) -> TSharedRef<SWidget> { return SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SharedVariablesDocument_HintText", "Edit variables inside the 'Variables' tab.")) .TextStyle(FAppStyle::Get(), "HintText") ]; })
1864 Записывает в DocumentArgs.OnGetTabIcon значение Workspace::FOnGetTabIcon::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext) -> const FSlateBrush* { return FSlateIconFinder::FindIconForClass(UUAFSharedVariables::StaticClass()).GetIcon(); })
1869 Записывает в DocumentArgs.OnGetTabName значение Workspace::FOnGetTabName::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext) -> FText { if (UUAFSharedVariables* SharedVariables = InContext.Document.GetTypedObject<UUAFSharedVariables>()) { return FText::FromName(SharedVariables->GetFName()); } else { return LOCTEXT("SharedVariablesDocument_EmptyTabName", "Shared Variables"); } })
1881 Записывает в DocumentArgs.OnGetDocumentBreadcrumbTrail значение Workspace::FOnGetDocumentBreadcrumbTrail::CreateLambda([](const Workspace::FWorkspaceEditorContext& InContext, TArray<TSharedPtr<Workspace::FWorkspaceBreadcrumb>>& OutBreadcrumbs) { if (UUAFSharedVariables* SharedVariables = InContext.Document.GetTypedObject<UUAFSharedVariables>()) { const TSharedPtr<Workspace::FWorkspaceBreadcrumb>& Crumb = OutBreadcrumbs.Add_GetRef(MakeShared<Workspace::FWorkspaceBreadcrumb>()); Crumb->OnGetLabel = Workspace::FWorkspaceBreadcrumb::FOnGetBreadcrumbLabel::CreateLambda([SharedVariablesName = SharedVariables->GetFName()] { return FText::FromName(SharedVariablesName); }); Crumb->CanSave = Workspace::FWorkspaceBreadcrumb::FCanSaveBreadcrumb::CreateLambda([SharedVariables] { return SharedVariables->GetPackage()->IsDirty(); } ); } })
1900 Записывает в SharedVariablesTopLevelAssetPath значение UUAFSharedVariables::StaticClass()->GetClassPathName()
1901 Вызывает WorkspaceEditorModule.RegisterObjectDocumentType(SharedVariablesTopLevelAssetPath, DocumentArgs)
```

<a id="sym-339270"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a671a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 952 · function

```
UObject * UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a671a02(const Workspace::FWorkspaceDocument& Document)
```

Лямбда AST · строки 952–979

```
951 Захват лямбды — []
953 Объявляет — UObject* InObject = Document.GetObject();
954 Если (UUAFSystem* Module = Cast<UUAFSystem>(InObject))
956   Объявляет — UUAFSystem_EditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFSystem_EditorData>(Module);
958   Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& ExportData = Document.Export.GetData();
959   Если (ExportData.GetScriptStruct() == FAnimNextGraphOutlinerData::StaticStruct())
961     Объявляет — const FAnimNextGraphOutlinerData& TypeData = ExportData.Get<FAnimNextGraphOutlinerData>();
962     Если (UAnimNextEventGraphEntry* Entry = Cast<UAnimNextEventGraphEntry>(TypeData.GetEntry()))
964       Возвращает Entry->GetEdGraph()
969   Объявляет — UAnimNextEventGraphEntry* EventGraphEntry = EditorData->FindFirstEntryOfType<UAnimNextEventGraphEntry>();
970   Если (EventGraphEntry)
972     Возвращает EventGraphEntry->GetEdGraph()
975   Возвращает nullptr
978 Возвращает InObject
```

<a id="sym-339271"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a671b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 989 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a671b02(const Workspace::FWorkspaceEditorContext& InContext, UEdGraph* InGraph, const FVector2D& InNodePosition, const TArray<UEdGraphPin*>& InDraggedPins, bool bAutoExpand, SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

Лямбда AST · строки 989–1005

```
988 Захват лямбды — [this]
990 Объявляет — const FString WorkspaceAssetPath = FExternalPackageHelper::GetExternalObjectsPath(InContext.WorkspaceEditor->GetPackageName());
991 Объявляет — TWeakPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditorWeak = InContext.WorkspaceEditor.ToWeakPtr();
993 Объявляет — TSharedRef<SActionMenu> ActionMenu = SNew(SActionMenu, InGraph, InContext.Document.Export) .AutoExpandActionMenu(bAutoExpand) .NewNodePosition(InNodePosition) .DraggedFromPins(InDraggedPins) .OnClosedCallback(InOnMenuClosed) .OnCollectGraphActionsCallback(SActionMenu::FCollectAllGraphActions::CreateLambda([this, WorkspaceEditorWeak](FGraphContextMenuBuilder& InContextMenuBuilder, const FActionMenuContextData& InActionMenuContextData) { CollectGraphMenuActions(WorkspaceEditorWeak, InContextMenuBuilder, InActionMenuContextData); }));
1003 Объявляет — TSharedPtr<SWidget> FilterTextBox = StaticCastSharedRef<SWidget>(ActionMenu->GetFilterTextBox());
1004 Возвращает FActionMenuContent(StaticCastSharedRef<SWidget>(ActionMenu), FilterTextBox)
```

<a id="sym-339272"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a671b02::__anon0e974a671c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 999 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a671b02::__anon0e974a671c02(FGraphContextMenuBuilder& InContextMenuBuilder, const FActionMenuContextData& InActionMenuContextData)
```

Лямбда AST · строки 999–1001

```
998 Захват лямбды — [this, WorkspaceEditorWeak]
1000 Вызывает CollectGraphMenuActions(WorkspaceEditorWeak, InContextMenuBuilder, InActionMenuContextData)
```

<a id="sym-339273"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a671d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1007 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a671d02(const Workspace::FWorkspaceEditorContext& InContext, const FText& NewText, ETextCommit::Type CommitInfo, UEdGraphNode* NodeBeingChanged)
```

Лямбда AST · строки 1007–1027

```
1006 Захват лямбды — []
1008 Объявляет — URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(NodeBeingChanged->GetGraph());
1009 Если (RigVMEdGraph == nullptr)
1011   Завершает вызов без значения
1014 Объявляет — UEdGraphNode_Comment* CommentBeingChanged = Cast<UEdGraphNode_Comment>(NodeBeingChanged);
1015 Если (CommentBeingChanged != nullptr)
1017   Вызывает RigVMEdGraph->GetController()->SetCommentTextByName(CommentBeingChanged->GetFName(), NewText.ToString(), CommentBeingChanged->FontSize, CommentBeingChanged->bCommentBubbleVisible, CommentBeingChanged->bColorCommentBubble, true, true)
1018   Завершает вызов без значения
1021 Объявляет — URigVMEdGraphNode* RigVMNodeBeingChanged = Cast<URigVMEdGraphNode>(NodeBeingChanged);
1022 Если (RigVMNodeBeingChanged != nullptr)
1024   Вызывает RigVMEdGraph->GetController()->SetNodeTitle(RigVMNodeBeingChanged->GetModelNode(), NewText.ToString(), true, true, true)
1025   Завершает вызов без значения
```

<a id="sym-339274"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a671e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1029 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a671e02(const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes)
```

Лямбда AST · строки 1029–1043

```
1028 Захват лямбды — [this]
1030 Если (InSelectedNodes.Num() > 0)
1032   Перебор — for(UObject* NodeObject : InSelectedNodes)
1035     Объявляет — const UEdGraphNode* Node = Cast<UEdGraphNode>(NodeObject);
1036     Если (Node && Node->CanUserDeleteNode())
1038       Возвращает true
1042 Возвращает false
```

<a id="sym-339275"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a671f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1045 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a671f02(const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes)
```

Лямбда AST · строки 1045–1116

```
1044 Захват лямбды — []
1046 Если (InSelectedNodes.IsEmpty())
1048   Завершает вызов без значения
1051 Объявляет — URigVMController* Controller = nullptr;
1053 Объявляет — bool bRelinkPins = false;
1054 Объявляет — TArray<URigVMNode*> NodesToRemove;
1056 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(InSelectedNodes); NodeIt; ++NodeIt)
1058   Если (UEdGraphNode* Node = Cast<UEdGraphNode>(*NodeIt))
1060     Объявляет — URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(Node->GetGraph());
1061     Если (RigVMEdGraph == nullptr)
1063       Переходит к следующей итерации — continue;
1066     Если (Controller == nullptr)
1068       Записывает в Controller значение RigVMEdGraph->GetController()
1071     Если (Node->CanUserDeleteNode())
1073       Если (const URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(Node))
1075         Записывает в bRelinkPins значение bRelinkPins || FSlateApplication::Get().GetModifierKeys().IsShiftDown()
1077         Если (URigVMGraph* Model = RigVMEdGraph->GetModel())
1079           Если (URigVMNode* ModelNode = Model->FindNodeByName(*RigVMEdGraphNode->GetModelNodePath()))
1081             Вызывает NodesToRemove.Add(ModelNode)
1085       Иначе
1085         Если (const UEdGraphNode_Comment* CommentNode = Cast<UEdGraphNode_Comment>(Node))
1087           Если (URigVMGraph* Model = RigVMEdGraph->GetModel())
1089             Если (URigVMNode* ModelNode = Model->FindNodeByName(CommentNode->GetFName()))
1091               Вызывает NodesToRemove.Add(ModelNode)
1095         Иначе
1097           Вызывает Node->GetGraph()->RemoveNode(Node)
1103 Если (NodesToRemove.IsEmpty() || Controller == nullptr)
1105   Завершает вызов без значения
1108 Вызывает Controller->OpenUndoBracket(TEXT("Delete selected nodes"))
1109 Если (bRelinkPins && NodesToRemove.Num() == 1)
1111   Вызывает Controller->RelinkSourceAndTargetPins(NodesToRemove[0], true)
1111   Операция — ;
1113 Вызывает Controller->RemoveNodes(NodesToRemove, true, true)
1114 Вызывает Controller->CloseUndoBracket()
1115 Вызывает InContext.WorkspaceEditor->SetDetailsObjects({})
```

<a id="sym-339276"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1118 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672002(const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes)
```

Лямбда AST · строки 1118–1124

```
1117 Захват лямбды — [this]
1119 Если (InSelectedNodes.Num() > 0)
1121   Возвращает true
1123 Возвращает false
```

<a id="sym-339277"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1126 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672102(const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes)
```

Лямбда AST · строки 1126–1142

```
1125 Захват лямбды — []
1127 Если (InSelectedNodes.IsEmpty())
1129   Завершает вызов без значения
1132 Объявляет — URigVMEdGraph* RigVMEdGraph = InContext.Document.GetTypedObject<URigVMEdGraph>();
1133 Если (RigVMEdGraph == nullptr)
1135   Завершает вызов без значения
1138 Объявляет — URigVMController* Controller = RigVMEdGraph->GetController();
1140 Объявляет — FString ExportedText = Controller->ExportSelectedNodesToText();
1141 Вызывает FPlatformApplicationMisc::ClipboardCopy(*ExportedText)
```

<a id="sym-339278"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1144 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672202(const Workspace::FWorkspaceEditorContext& InContext, const FString& InImportData)
```

Лямбда AST · строки 1144–1153

```
1143 Захват лямбды — []
1145 Объявляет — bool bCanUserImportNodes = false;
1147 Если (!InImportData.IsEmpty())
1149   Записывает в bCanUserImportNodes значение true
1152 Возвращает bCanUserImportNodes
```

<a id="sym-339279"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1155 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672302(const Workspace::FWorkspaceEditorContext& InContext, const FVector2D& InPasteLocation, const FString& InImportData)
```

Лямбда AST · строки 1155–1184

```
1154 Захват лямбды — []
1156 Если (InImportData.IsEmpty())
1158   Завершает вызов без значения
1161 Объявляет — URigVMEdGraph* RigVMEdGraph = InContext.Document.GetTypedObject<URigVMEdGraph>();
1162 Если (RigVMEdGraph == nullptr)
1164   Завершает вызов без значения
1167 Если (IRigVMClientHost* RigVMClientHost = RigVMEdGraph->GetImplementingOuter<IRigVMClientHost>())
1169   Объявляет — FString TextToImport;
1170   Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1171   Объявляет — URigVMController* Controller = RigVMEdGraph->GetController();
1173   Вызывает Controller->OpenUndoBracket(TEXT("Pasted Nodes."))
1175   Если (UE::RigVM::Editor::Tools::PasteNodes(InPasteLocation, TextToImport, Controller, RigVMEdGraph->GetModel(), RigVMClientHost->GetLocalFunctionLibrary(), RigVMClientHost->GetRigVMGraphFunctionHost().GetInterface(), true, true))
1177     Вызывает Controller->CloseUndoBracket()
1179   Иначе
1181     Вызывает Controller->CancelUndoBracket()
```

<a id="sym-339280"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1188 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672402(const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes)
```

Лямбда AST · строки 1188–1197

```
1187 Захват лямбды — [OnCanCopySelectedNodes, OnCanDeleteSelectedNodes]
1189 Объявляет — bool bCanUserCopyNode = false;
1191 Если (OnCanCopySelectedNodes.IsBound() && OnCanDeleteSelectedNodes.IsBound())
1193   Записывает в bCanUserCopyNode значение OnCanCopySelectedNodes.Execute(InContext, InSelectedNodes) && OnCanDeleteSelectedNodes.Execute(InContext, InSelectedNodes)
1196 Возвращает bCanUserCopyNode
```

<a id="sym-339281"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1201 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672502(const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes)
```

Лямбда AST · строки 1201–1226

```
1200 Захват лямбды — [OnCopySelectedNodes, OnDeleteSelectedNodes]
1202 Если (InSelectedNodes.IsEmpty())
1204   Завершает вызов без значения
1207 Объявляет — URigVMEdGraph* RigVMEdGraph = InContext.Document.GetTypedObject<URigVMEdGraph>();
1208 Если (RigVMEdGraph == nullptr)
1210   Завершает вызов без значения
1214 Если (OnCopySelectedNodes.IsBound() && OnDeleteSelectedNodes.IsBound())
1216   Объявляет — URigVMController* Controller = RigVMEdGraph->GetController();
1218   Вызывает OnCopySelectedNodes.Execute(InContext, InSelectedNodes)
1220   Вызывает Controller->OpenUndoBracket(TEXT("Cut Nodes."))
1221   Вызывает OnDeleteSelectedNodes.Execute(InContext, InSelectedNodes)
1222   Вызывает Controller->CloseUndoBracket()
1224   Вызывает InContext.WorkspaceEditor->SetDetailsObjects({})
```

<a id="sym-339282"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1229 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672602(const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes)
```

Лямбда AST · строки 1229–1241

```
1228 Захват лямбды — [OnCanCopySelectedNodes, OnCanPasteNodes]
1230 Объявляет — bool bCanUserCopyNode = false;
1232 Если (OnCanCopySelectedNodes.IsBound() && OnCanPasteNodes.IsBound())
1234   Объявляет — FString TextToImport;
1235   Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1237   Записывает в bCanUserCopyNode значение OnCanCopySelectedNodes.Execute(InContext, InSelectedNodes) && OnCanPasteNodes.Execute(InContext, TextToImport)
1240 Возвращает bCanUserCopyNode
```

<a id="sym-339283"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1244 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672702(const Workspace::FWorkspaceEditorContext& InContext, const FVector2D& InPasteLocation, const FGraphPanelSelectionSet& InSelectedNodes)
```

Лямбда AST · строки 1244–1269

```
1243 Захват лямбды — [this, OnCopySelectedNodes, OnPasteNodes]
1245 Если (InSelectedNodes.IsEmpty())
1247   Завершает вызов без значения
1250 Объявляет — URigVMEdGraph* RigVMEdGraph = InContext.Document.GetTypedObject<URigVMEdGraph>();
1251 Если (RigVMEdGraph == nullptr)
1253   Завершает вызов без значения
1256 Если (OnCopySelectedNodes.IsBound() && OnPasteNodes.IsBound())
1258   Вызывает OnCopySelectedNodes.Execute(InContext, InSelectedNodes)
1260   Объявляет — FString TextToImport;
1261   Вызывает FPlatformApplicationMisc::ClipboardPaste(TextToImport)
1263   Объявляет — URigVMController* Controller = RigVMEdGraph->GetController();
1265   Вызывает Controller->OpenUndoBracket(TEXT("Duplicate Nodes."))
1266   Вызывает OnPasteNodes.Execute(InContext, InPasteLocation, TextToImport)
1267   Вызывает Controller->CloseUndoBracket()
```

<a id="sym-339284"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1271 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672802(const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& NewSelection)
```

Лямбда AST · строки 1271–1388

```
1270 Захват лямбды — [this]
1272 Объявляет — URigVMEdGraph* RigVMEdGraph = InContext.Document.GetTypedObject<URigVMEdGraph>();
1273 Если (RigVMEdGraph == nullptr)
1275   Завершает вызов без значения
1278 Если (RigVMEdGraph->bIsSelecting || GIsTransacting)
1280   Завершает вызов без значения
1283 Объявляет — TGuardValue<bool> SelectGuard(RigVMEdGraph->bIsSelecting, true);
1285 Объявляет — TArray<FName> NodeNamesToSelect;
1286 Объявляет — TArray<UObject*> ObjectsToSelect;
1287 Перебор — for (UObject* Object : NewSelection)
1289   Если (const URigVMEdGraphNode* RigVMEdGraphNode = Cast<URigVMEdGraphNode>(Object))
1291     Вызывает NodeNamesToSelect.Add(RigVMEdGraphNode->GetModelNodeName())
1292     Если (const URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(RigVMEdGraphNode->GetModelNode()))
1294       Если (const URigVMLibraryNode* LibraryNode = FunctionReferenceNode->LoadReferencedNode())
1296         Если (const URigVMGraph* ContainedGraph = LibraryNode->GetContainedGraph())
1298           Если (const IRigVMClientHost* Host = LibraryNode->GetImplementingOuter<IRigVMClientHost>())
1300             Если (URigVMEdGraph* ContainedEdGraph = Cast<URigVMEdGraph>(Host->GetEditorObjectForRigVMGraph(ContainedGraph)))
1302               Вызывает ObjectsToSelect.Add(ContainedEdGraph)
1303               Переходит к следующей итерации — continue;
1309     Иначе
1309       Если (const URigVMFunctionInterfaceNode* InterfaceNode = Cast<URigVMFunctionInterfaceNode>(RigVMEdGraphNode->GetModelNode()))
1311         Если (const URigVMCollapseNode* CollapseNodeOwner = InterfaceNode->FindReferencedNode())
1313           Объявляет — const URigVMGraph* ContainedGraph = CollapseNodeOwner->GetContainedGraph();
1314           Объявляет — const IRigVMClientHost* RigVMClientHost = CollapseNodeOwner->GetImplementingOuter<IRigVMClientHost>();
1315           Если (ContainedGraph && RigVMClientHost)
1317             Если (URigVMEdGraph* ContainedEdGraph = Cast<URigVMEdGraph>(RigVMClientHost->GetEditorObjectForRigVMGraph(ContainedGraph)))
1319               Вызывает ObjectsToSelect.Add(ContainedEdGraph)
1320               Переходит к следующей итерации — continue;
1325       Иначе
1325         Если (const URigVMVariableNode* VariableNode = Cast<URigVMVariableNode>(RigVMEdGraphNode->GetModelNode()))
1327           Объявляет — const UUAFRigVMAssetEditorData* EditorData = nullptr;
1328           Объявляет — FGuid VariableGUID;
1329           Если (const UUAFSharedVariableNode* SharedVarNode = Cast<UUAFSharedVariableNode>(VariableNode))
1331             Записывает в EditorData значение SharedVarNode->Asset ? UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(SharedVarNode->Asset.Get()) : nullptr
1332             Записывает в VariableGUID значение SharedVarNode->CachedGuid
1334           Иначе
1336             Записывает в EditorData значение VariableNode->GetTypedOuter<UUAFRigVMAssetEditorData>()
1337             Записывает в VariableGUID значение VariableNode->GetVariableGuid()
1340           Если (VariableGUID.IsValid())
1342             Если (EditorData)
1344               Объявляет — UAnimNextVariableEntry* Entry = nullptr;
1345               Вызывает EditorData->ForEachEntryOfType<UAnimNextVariableEntry>([VariableGUID, &Entry](UAnimNextVariableEntry* VariableEntry) { if (VariableEntry->GetGuid() == VariableGUID) { Entry = VariableEntry; return false; } return true; })
1356               Если (Entry)
1358                 Вызывает ObjectsToSelect.Add(Entry)
1359                 Переходит к следующей итерации — continue;
1361               Иначе
1363                 Вызывает UE_LOGFMT(LogAnimation, Warning, "Could not find a valid entry for [{0}] in [{1}]", VariableNode->GetVariableName(), EditorData->GetFName())
1366             Иначе
1368               Вызывает UE_LOGFMT(LogAnimation, Warning, "Could not resolve valid editor data for [{0}]", VariableNode->GetVariableName())
1371           Иначе
1373             Вызывает UE_LOGFMT(LogAnimation, Warning, "Could not resolve variable GUID for [{0}]", VariableNode->GetVariableName())
1378   Иначе
1378     Если (const UEdGraphNode* Node = Cast<UEdGraphNode>(Object))
1380       Вызывает NodeNamesToSelect.Add(Node->GetFName())
1383   Вызывает ObjectsToSelect.Add(Object)
1385 Вызывает RigVMEdGraph->GetController()->SetNodeSelection(NodeNamesToSelect, true, true)
1387 Вызывает InContext.WorkspaceEditor->SetDetailsObjects(ObjectsToSelect)
```

<a id="sym-339285"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672802::__anon0e974a672902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1346 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672802::__anon0e974a672902(UAnimNextVariableEntry* VariableEntry)
```

Лямбда AST · строки 1346–1354

```
1345 Захват лямбды — [VariableGUID, &Entry]
1347 Если (VariableEntry->GetGuid() == VariableGUID)
1349   Записывает в Entry значение VariableEntry
1350   Возвращает false
1353 Возвращает true
```

<a id="sym-339286"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1390 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672a02(const Workspace::FWorkspaceEditorContext& InContext, const UEdGraphNode* InNode)
```

Лямбда AST · строки 1390–1441

```
1389 Захват лямбды — [this]
1391 Если (const UAnimNextEdGraphNode* RigVMEdGraphNode = Cast<UAnimNextEdGraphNode>(InNode))
1393   Объявляет — const URigVMNode* ModelNode = RigVMEdGraphNode->GetModelNode();
1395   Если (OnNodeDblClickHandlerMulticast.IsBound())
1397     Вызывает OnNodeDblClickHandlerMulticast.Broadcast(InContext, InNode)
1400   Если (const URigVMLibraryNode* LibraryNode = Cast<URigVMLibraryNode>(ModelNode))
1402     Объявляет — URigVMGraph* ContainedGraph = LibraryNode->GetContainedGraph();
1404     Если (const URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(LibraryNode))
1406       Если (URigVMLibraryNode* ReferencedNode = FunctionReferenceNode->LoadReferencedNode())
1408         Записывает в ContainedGraph значение ReferencedNode->GetContainedGraph()
1412     Если (ContainedGraph)
1414       Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = InContext.WorkspaceEditor)
1416         Если (IRigVMClientHost* RigVMClientHost = ContainedGraph->GetImplementingOuter<IRigVMClientHost>())
1418           Если (const UObject* EditorObject = RigVMClientHost->GetEditorObjectForRigVMGraph(ContainedGraph))
1420             Объявляет — const FSoftObjectPath GraphSoftPath = EditorObject;
1421             Если (GraphSoftPath.IsValid() && GraphSoftPath.IsSubobject())
1423               Объявляет — FDocumentTracker::EOpenDocumentCause OpenCause = FDocumentTracker::NavigatingCurrentDocument;
1424               Если (const UUAFEditorUserSettings* UAFEditorUserSettings = GetMutableDefault<UUAFEditorUserSettings>())
1426                 Если (UAFEditorUserSettings->bAutoOpenFunctionsInSeparateTabs)
1428                   Записывает в OpenCause значение FDocumentTracker::OpenNewDocument
1432               Объявляет — FWorkspaceOutlinerItemExport Export = FWorkspaceOutlinerItemExport(*GraphSoftPath.GetSubPathUtf8String(), GraphSoftPath.GetWithoutSubPath());
1433               Вызывает WorkspaceEditor->OpenExports({ Export }, OpenCause)
```

<a id="sym-339287"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1443 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672b02(const Workspace::FWorkspaceEditorContext& InContext, TSharedPtr<SWidget> InGraphWidget)
```

Лямбда AST · строки 1443–1482

```
1442 Захват лямбды — []
1444 Если (UAnimNextEdGraph* EdGraph = InContext.Document.GetTypedObject<UAnimNextEdGraph>())
1446   Если (UUAFRigVMAssetEditorData* EditorData = EdGraph->GetTypedOuter<UUAFRigVMAssetEditorData>())
1448     Вызывает EditorData->RigVMGraphModifiedEvent.AddSPLambda(InGraphWidget.Get(), [EditorData, WeakWorkspaceEditor = TWeakPtr<Workspace::IWorkspaceEditor>(InContext.WorkspaceEditor)](ERigVMGraphNotifType InNotifType, URigVMGraph* InGraph, UObject* InSubject) { switch (InNotifType) { case ERigVMGraphNotifType::NodeRemoved: { if (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(InSubject)) { if (UEdGraph* EdGraph = Cast<UEdGraph>(EditorData->GetEditorObjectForRigVMGraph(CollapseNode->GetContainedGraph()))) { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin()) { WorkspaceEditor->CloseObjects({ EdGraph }); WorkspaceEditor->SetDetailsObjects({}); } } } else if(URigVMFunctionReferenceNode* FunctionRefNode = Cast<URigVMFunctionReferenceNode>(InSubject)) { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin()) { WorkspaceEditor->SetDetailsObjects({}); } } break; } default: { break; } } })
```

<a id="sym-339288"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672b02::__anon0e974a672c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1449 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672b02::__anon0e974a672c02(ERigVMGraphNotifType InNotifType, URigVMGraph* InGraph, UObject* InSubject)
```

Лямбда AST · строки 1449–1479

```
1448 Захват лямбды — [EditorData, WeakWorkspaceEditor = TWeakPtr<Workspace::IWorkspaceEditor>(InContext.WorkspaceEditor)]
1450 Выбор ветви — switch (InNotifType)
1452   Ветка ERigVMGraphNotifType::NodeRemoved
1454     Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(InSubject))
1456       Если (UEdGraph* EdGraph = Cast<UEdGraph>(EditorData->GetEditorObjectForRigVMGraph(CollapseNode->GetContainedGraph())))
1458         Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin())
1460           Вызывает WorkspaceEditor->CloseObjects({ EdGraph })
1461           Вызывает WorkspaceEditor->SetDetailsObjects({})
1465     Иначе
1465       Если (URigVMFunctionReferenceNode* FunctionRefNode = Cast<URigVMFunctionReferenceNode>(InSubject))
1467         Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin())
1469           Вызывает WorkspaceEditor->SetDetailsObjects({})
1472     Выходит из ближайшего цикла или switch — break;
1474   Ветка default
1476     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-339289"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1484 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672d02(const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes)
```

Лямбда AST · строки 1484–1511

```
1483 Захват лямбды — [this]
1485 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(InSelectedNodes); NodeIt; ++NodeIt)
1487   Объявляет — URigVMGraph* ContainedGraph = nullptr;
1488   Если (const UAnimNextEdGraphNode* RigVMEdGraphNode = Cast<UAnimNextEdGraphNode>(*NodeIt))
1490     Объявляет — const URigVMNode* ModelNode = RigVMEdGraphNode->GetModelNode();
1491     Если (const URigVMLibraryNode* LibraryNode = Cast<URigVMLibraryNode>(ModelNode))
1493       Записывает в ContainedGraph значение LibraryNode->GetContainedGraph()
1494       Если (const URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(LibraryNode))
1496         Если (const URigVMLibraryNode* ReferencedNode = FunctionReferenceNode->LoadReferencedNode())
1498           Записывает в ContainedGraph значение ReferencedNode->GetContainedGraph()
1503     Если (ContainedGraph)
1505       Возвращает true
1510 Возвращает false
```

<a id="sym-339290"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1513 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672e02(const Workspace::FWorkspaceEditorContext& InContext, const FGraphPanelSelectionSet& InSelectedNodes)
```

Лямбда AST · строки 1513–1561

```
1512 Захват лямбды — [this]
1514 Объявляет — TArray<FWorkspaceOutlinerItemExport> ExportsToOpen;
1515 Цикл — for (FGraphPanelSelectionSet::TConstIterator NodeIt(InSelectedNodes); NodeIt; ++NodeIt)
1517   Если (const UAnimNextEdGraphNode* RigVMEdGraphNode = Cast<UAnimNextEdGraphNode>(*NodeIt))
1519     Объявляет — const URigVMNode* ModelNode = RigVMEdGraphNode->GetModelNode();
1520     Если (const URigVMLibraryNode* LibraryNode = Cast<URigVMLibraryNode>(ModelNode))
1522       Объявляет — const URigVMGraph* ContainedGraph = nullptr;
1523       Если (const URigVMCollapseNode* CollapsedNode = Cast<URigVMCollapseNode>(ModelNode))
1525         Записывает в ContainedGraph значение CollapsedNode->GetContainedGraph()
1527       Иначе
1527         Если (const URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(ModelNode))
1529           Если (const URigVMLibraryNode* ReferencedNode = FunctionReferenceNode->LoadReferencedNode())
1531             Записывает в ContainedGraph значение ReferencedNode->GetContainedGraph()
1535       Если (ContainedGraph)
1537         Если (const IRigVMClientHost* RigVMClientHost = ContainedGraph->GetImplementingOuter<IRigVMClientHost>())
1539           Если (const UObject* EditorObject = RigVMClientHost->GetEditorObjectForRigVMGraph(ContainedGraph))
1541             Объявляет — const FSoftObjectPath GraphSoftPath = EditorObject;
1542             Если (GraphSoftPath.IsValid() && GraphSoftPath.IsSubobject())
1544               Объявляет — const FWorkspaceOutlinerItemExport ParentExport = InContext.Document.Export;
1545               Объявляет — FWorkspaceOutlinerItemExport& Export = ExportsToOpen.Add_GetRef(FWorkspaceOutlinerItemExport(*GraphSoftPath.GetSubPathUtf8String(), ParentExport));
1554 Если (ExportsToOpen.Num() > 0)
1556   Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = InContext.WorkspaceEditor)
1558     Вызывает WorkspaceEditor->OpenExports(ExportsToOpen, FDocumentTracker::EOpenDocumentCause::ForceOpenNewDocument)
```

<a id="sym-339291"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1563 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a672f02(const Workspace::FWorkspaceEditorContext& InContext, const FVector2f& GraphLocation)
```

Лямбда AST · строки 1563–1575

```
1562 Захват лямбды — []
1564 Если (UAnimNextEdGraph* EdGraph = InContext.Document.GetTypedObject<UAnimNextEdGraph>())
1566   Если (URigVMController* Controller = EdGraph->GetController())
1568     Вызывает Controller->OpenUndoBracket(TEXT("Create Comment"))
1569     Объявляет — TArray<UEdGraphPin*> Pins;
1570     Объявляет — FAnimNextSchemaAction_AddComment CommentAction;
1571     Объявляет — UEdGraphNode* EdNode = CommentAction.PerformAction(EdGraph, Pins, GraphLocation);
1572     Вызывает Controller->CloseUndoBracket()
```

<a id="sym-339292"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1580 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673002(const Workspace::FWorkspaceEditorContext& InContext)
```

Лямбда AST · строки 1580–1689

```
1579 Захват лямбды — [WorkspaceMakeDocumentWidgetDelegate]
1581 Объявляет — TWeakPtr<Workspace::IWorkspaceEditor> WeakWorkspaceEditor = InContext.WorkspaceEditor;
1583 Если (UAnimNextEdGraph* EdGraph = InContext.Document.GetTypedObject<UAnimNextEdGraph>())
1585   Объявляет — UUAFRigVMAssetEditorData* EditorData = EdGraph->GetTypedOuter<UUAFRigVMAssetEditorData>();
1586   Если (EditorData)
1589     Если (EditorData->bVMRecompilationRequired)
1591       Вызывает EditorData->ReconstructAllNodes()
1592       Вызывает EditorData->RecompileVMIfRequired()
1595     Вызывает EditorData->InteractionBracketFinished.RemoveAll(&InContext.WorkspaceEditor.Get())
1596     Вызывает EditorData->InteractionBracketFinished.AddSPLambda(&InContext.WorkspaceEditor.Get(), [WeakWorkspaceEditor](UUAFRigVMAssetEditorData* InEditorData) { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin()) { WorkspaceEditor->RefreshDetails(); } })
1604     Вызывает EditorData->RigVMCompiledEvent.RemoveAll(&InContext.WorkspaceEditor.Get())
1605     Вызывает EditorData->RigVMCompiledEvent.AddSPLambda(&InContext.WorkspaceEditor.Get(), [WeakWorkspaceEditor](UObject*, URigVM*, FRigVMExtendedExecuteContext&) { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin()) { int32 NumEntries = FMessageLog("AnimNextCompilerResults").NumMessages(EMessageSeverity::Warning); if(NumEntries > 0) { WorkspaceEditor->GetTabManager()->TryInvokeTab(FTabId(CompilerResultsTabName)); } } })
1618     Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin())
1620       Объявляет — const TSharedRef<FUICommandList>& CommandList = WorkspaceEditor->GetToolkitCommands();
1622       Объявляет — const FAnimNextRigVMAssetCommands& Commands = FAnimNextRigVMAssetCommands::Get();
1624       Объявляет — auto TryFindAnimNextRigVMAsset = [WeakWorkspaceEditor]() { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditorPinned = WeakWorkspaceEditor.Pin()) { if (TSharedPtr<SDockTab> Tab = WorkspaceEditorPinned->GetTabManager()->TryInvokeTab(FTabId(FindTabName))) { TSharedRef<SFindInAnimNextRigVMAsset> FindInAnimNextRigVMAssetWidget = StaticCastSharedRef<SFindInAnimNextRigVMAsset>(Tab->GetContent()); FindInAnimNextRigVMAssetWidget->FocusForUse(); } } };
1636       Вызывает CommandList->MapAction(Commands.FindInAnimNextRigVMAsset, FExecuteAction::CreateLambda(TryFindAnimNextRigVMAsset))
1639       Объявляет — auto TryFindAndReplaceAnimNextRigVMAsset = [WeakWorkspaceEditor]() { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditorPinned = WeakWorkspaceEditor.Pin()) { if (TSharedPtr<SDockTab> Tab = WorkspaceEditorPinned->GetTabManager()->TryInvokeTab(FTabId(FindAndReplaceTabName))) { TSharedRef<IAnimAssetFindReplace> FindInAnimNextRigVMAssetWidget = StaticCastSharedRef<IAnimAssetFindReplace>(Tab->GetContent()); Tab->DrawAttention(); } } };
1651       Вызывает CommandList->MapAction(Commands.FindAndReplaceInAnimNextRigVMAsset, FExecuteAction::CreateLambda(TryFindAndReplaceAnimNextRigVMAsset))
1654       Если (bEnableUAFBrowser)
1656         Объявляет — auto OpenUAFBrowser = [WeakWorkspaceEditor]() { if (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditorPinned = WeakWorkspaceEditor.Pin()) { if (const UUAFEditorUserSettings* UAFEditorUserSettings = GetDefault<UUAFEditorUserSettings>()) { if (UAFEditorUserSettings->bSummonUAFBrowserHotkeyOpensSidebar) { WorkspaceEditorPinned->GetTabManager()->TryToggleSidebarTab(FUAFBrowserTabSummoner::SidebarTabID); } else { FUAFBrowserTabSummoner::ToggleDrawer(); } } } };
1674         Вызывает CommandList->MapAction(Commands.OpenUAFBrowser, FExecuteAction::CreateLambda(OpenUAFBrowser))
1683 Если (WorkspaceMakeDocumentWidgetDelegate.IsBound())
1685   Возвращает WorkspaceMakeDocumentWidgetDelegate.Execute(InContext)
1688 Возвращает SNullWidget::NullWidget
```

<a id="sym-339293"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673002::__anon0e974a673102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1597 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673002::__anon0e974a673102(UUAFRigVMAssetEditorData* InEditorData)
```

Лямбда AST · строки 1597–1602

```
1596 Захват лямбды — [WeakWorkspaceEditor]
1598 Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin())
1600   Вызывает WorkspaceEditor->RefreshDetails()
```

<a id="sym-339294"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673002::__anon0e974a673202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1606 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673002::__anon0e974a673202(UObject*, URigVM*, FRigVMExtendedExecuteContext&)
```

Лямбда AST · строки 1606–1615

```
1605 Захват лямбды — [WeakWorkspaceEditor]
1607 Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin())
1609   Объявляет — int32 NumEntries = FMessageLog("AnimNextCompilerResults").NumMessages(EMessageSeverity::Warning);
1610   Если (NumEntries > 0)
1612     Вызывает WorkspaceEditor->GetTabManager()->TryInvokeTab(FTabId(CompilerResultsTabName))
```

<a id="sym-339295"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673002::__anon0e974a673302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1625 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673002::__anon0e974a673302()
```

Лямбда AST · строки 1625–1634

```
1624 Захват лямбды — [WeakWorkspaceEditor]
1626 Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditorPinned = WeakWorkspaceEditor.Pin())
1628   Если (TSharedPtr<SDockTab> Tab = WorkspaceEditorPinned->GetTabManager()->TryInvokeTab(FTabId(FindTabName)))
1630     Объявляет — TSharedRef<SFindInAnimNextRigVMAsset> FindInAnimNextRigVMAssetWidget = StaticCastSharedRef<SFindInAnimNextRigVMAsset>(Tab->GetContent());
1631     Вызывает FindInAnimNextRigVMAssetWidget->FocusForUse()
```

<a id="sym-339296"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673002::__anon0e974a673402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1640 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673002::__anon0e974a673402()
```

Лямбда AST · строки 1640–1649

```
1639 Захват лямбды — [WeakWorkspaceEditor]
1641 Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditorPinned = WeakWorkspaceEditor.Pin())
1643   Если (TSharedPtr<SDockTab> Tab = WorkspaceEditorPinned->GetTabManager()->TryInvokeTab(FTabId(FindAndReplaceTabName)))
1645     Объявляет — TSharedRef<IAnimAssetFindReplace> FindInAnimNextRigVMAssetWidget = StaticCastSharedRef<IAnimAssetFindReplace>(Tab->GetContent());
1646     Вызывает Tab->DrawAttention()
```

<a id="sym-339297"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673002::__anon0e974a673502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1657 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673002::__anon0e974a673502()
```

Лямбда AST · строки 1657–1672

```
1656 Захват лямбды — [WeakWorkspaceEditor]
1658 Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditorPinned = WeakWorkspaceEditor.Pin())
1660   Если (const UUAFEditorUserSettings* UAFEditorUserSettings = GetDefault<UUAFEditorUserSettings>())
1662     Если (UAFEditorUserSettings->bSummonUAFBrowserHotkeyOpensSidebar)
1664       Вызывает WorkspaceEditorPinned->GetTabManager()->TryToggleSidebarTab(FUAFBrowserTabSummoner::SidebarTabID)
1666     Иначе
1668       Вызывает FUAFBrowserTabSummoner::ToggleDrawer()
```

<a id="sym-339298"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1692 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602(const Workspace::FWorkspaceEditorContext& InContext, TArray<TSharedPtr<Workspace::FWorkspaceBreadcrumb>>& OutBreadcrumbs)
```

Лямбда AST · строки 1692–1820

```
1691 Захват лямбды — []
1693 Если (URigVMEdGraph* EdGraph = InContext.Document.GetTypedObject<UAnimNextEdGraph>())
1695   Если (UUAFRigVMAssetEditorData* EditorData = EdGraph->GetTypedOuter<UUAFRigVMAssetEditorData>())
1698     Объявляет — URigVMGraph* ModelGraph = EdGraph->GetModel();
1699     Цикл с условием — while (ModelGraph != nullptr)
1701       Объявляет — URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(EditorData->GetEditorObjectForRigVMGraph(ModelGraph));
1703       Если (RigVMEdGraph != nullptr && EditorData->GetLocalFunctionLibrary() != RigVMEdGraph->GetModel())
1705         Объявляет — const TSharedPtr<Workspace::FWorkspaceBreadcrumb>& GraphCrumb = OutBreadcrumbs.Add_GetRef(MakeShared<Workspace::FWorkspaceBreadcrumb>());
1707         Объявляет — TWeakObjectPtr<URigVMEdGraph> WeakEdGraph = RigVMEdGraph;
1708         Объявляет — TWeakPtr<Workspace::IWorkspaceEditor> WeakWorkspaceEditor = InContext.WorkspaceEditor;
1709         Объявляет — TWeakObjectPtr<const UUAFRigVMAssetEditorData> WeakEditorData = EditorData;
1711         Объявляет — FText GraphName;
1712         Если (WeakEdGraph.IsValid())
1714           Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(WeakEdGraph->GetModel()->GetOuter()))
1716             Записывает в GraphName значение FText::FromName(CollapseNode->GetFName())
1718           Иначе
1718             Если (URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(WeakEdGraph->GetModel()->GetOuter()))
1720               Если (URigVMLibraryNode* ReferencedNode = Cast<URigVMLibraryNode>(FunctionReferenceNode->GetReferencedFunctionHeader().LibraryPointer.GetNodeSoftPath().ResolveObject()))
1722                 Записывает в GraphName значение FText::FromName(ReferencedNode->GetFName())
1726           Если (GraphName.IsEmpty())
1728             Если (WeakEditorData.IsValid() && WeakEditorData->GetLocalFunctionLibrary() == WeakEdGraph->GetModel())
1730               Записывает в GraphName значение UE::UAF::UncookedOnly::FUtils::GetFunctionLibraryDisplayName()
1732             Иначе
1732               Если (UUAFRigVMAssetEntry* Entry = WeakEdGraph->GetTypedOuter<UUAFRigVMAssetEntry>())
1734                 Записывает в GraphName значение Entry->GetDisplayName()
1736               Иначе
1738                 Записывает в GraphName значение FText::FromName(WeakEdGraph->GetFName())
1743         Записывает в GraphCrumb->OnGetLabel значение Workspace::FWorkspaceBreadcrumb::FOnGetBreadcrumbLabel::CreateLambda( [GraphName] { return GraphName; })
1748         Записывает в GraphCrumb->CanSave значение Workspace::FWorkspaceBreadcrumb::FCanSaveBreadcrumb::CreateLambda( [WeakEdGraph] { if (const URigVMEdGraph* Graph = WeakEdGraph.Get()) { return Graph->GetPackage()->IsDirty(); } return false; } )
1758         Записывает в GraphCrumb->OnClicked значение Workspace::FWorkspaceBreadcrumb::FOnBreadcrumbClicked::CreateLambda( [WeakEditorData, WeakEdGraph, WeakWorkspaceEditor, Export = InContext.Document.Export] { if (const TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin()) { SharedWorkspaceEditor->OpenExports({ Export }); } } )
1767         Записывает в GraphCrumb->OnSave значение Workspace::FWorkspaceBreadcrumb::FOnSaveBreadcrumb::CreateLambda( [WeakEdGraph] { if (const URigVMEdGraph* Graph = WeakEdGraph.Get()) { FEditorFileUtils::PromptForCheckoutAndSave({ Graph->GetPackage() }, false, /*bPromptToSave=*/ false); } } )
1778       Записывает в ModelGraph значение ModelGraph->GetTypedOuter<URigVMGraph>()
1782     Если (UUAFRigVMAsset* OuterAsset = UncookedOnly::FUtils::GetAsset<UUAFRigVMAsset>(EditorData))
1784       Объявляет — const TSharedPtr<Workspace::FWorkspaceBreadcrumb>& OuterGraphCrumb = OutBreadcrumbs.Add_GetRef(MakeShared<Workspace::FWorkspaceBreadcrumb>());
1785       Объявляет — TWeakObjectPtr<UUAFRigVMAsset> WeakOuterAsset = OuterAsset;
1786       Объявляет — TWeakPtr<Workspace::IWorkspaceEditor> WeakWorkspaceEditor = InContext.WorkspaceEditor;
1787       Записывает в OuterGraphCrumb->OnGetLabel значение Workspace::FWorkspaceBreadcrumb::FOnGetBreadcrumbLabel::CreateLambda([AssetName = OuterAsset->GetFName()]{ return FText::FromName(AssetName); })
1788       Записывает в OuterGraphCrumb->OnClicked значение Workspace::FWorkspaceBreadcrumb::FOnBreadcrumbClicked::CreateLambda( [WeakOuterAsset, WeakWorkspaceEditor, Export = InContext.Document.Export] { if (const TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin()) { SharedWorkspaceEditor->OpenExports({Export}); } } )
1797       Записывает в OuterGraphCrumb->CanSave значение Workspace::FWorkspaceBreadcrumb::FCanSaveBreadcrumb::CreateLambda( [WeakOuterAsset] { if (UUAFRigVMAsset* Asset = WeakOuterAsset.Get()) { return Asset->GetPackage()->IsDirty(); } return false; } )
1808       Записывает в OuterGraphCrumb->OnSave значение Workspace::FWorkspaceBreadcrumb::FOnSaveBreadcrumb::CreateLambda( [WeakOuterAsset] { if (UUAFRigVMAsset* Asset = WeakOuterAsset.Get()) { FEditorFileUtils::PromptForCheckoutAndSave({Asset->GetPackage()}, false, /*bPromptToSave=*/ false); } } )
```

<a id="sym-339299"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1745 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673702
```

Лямбда AST · строки 1745–1747

```
1744 Захват лямбды — [GraphName]
1746 Возвращает GraphName
```

<a id="sym-339300"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1750 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673802
```

Лямбда AST · строки 1750–1756

```
1749 Захват лямбды — [WeakEdGraph]
1751 Если (const URigVMEdGraph* Graph = WeakEdGraph.Get())
1753   Возвращает Graph->GetPackage()->IsDirty()
1755 Возвращает false
```

<a id="sym-339301"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1760 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673902
```

Лямбда AST · строки 1760–1765

```
1759 Захват лямбды — [WeakEditorData, WeakEdGraph, WeakWorkspaceEditor, Export = InContext.Document.Export]
1761 Если (const TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin())
1763   Вызывает SharedWorkspaceEditor->OpenExports({ Export })
```

<a id="sym-339302"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1769 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673a02
```

Лямбда AST · строки 1769–1774

```
1768 Захват лямбды — [WeakEdGraph]
1770 Если (const URigVMEdGraph* Graph = WeakEdGraph.Get())
1772   Вызывает FEditorFileUtils::PromptForCheckoutAndSave({ Graph->GetPackage() }, false, /*bPromptToSave=*/ false)
```

<a id="sym-339303"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1787 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673b02
```

Лямбда AST · строки 1787–1787

```
1787 Захват лямбды — [AssetName = OuterAsset->GetFName()]
1787 Возвращает FText::FromName(AssetName)
```

<a id="sym-339304"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1790 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673c02
```

Лямбда AST · строки 1790–1795

```
1789 Захват лямбды — [WeakOuterAsset, WeakWorkspaceEditor, Export = InContext.Document.Export]
1791 Если (const TSharedPtr<Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin())
1793   Вызывает SharedWorkspaceEditor->OpenExports({Export})
```

<a id="sym-339305"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1799 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673d02
```

Лямбда AST · строки 1799–1806

```
1798 Захват лямбды — [WeakOuterAsset]
1800 Если (UUAFRigVMAsset* Asset = WeakOuterAsset.Get())
1802   Возвращает Asset->GetPackage()->IsDirty()
1805 Возвращает false
```

<a id="sym-339306"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1810 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673602::__anon0e974a673e02
```

Лямбда AST · строки 1810–1815

```
1809 Захват лямбды — [WeakOuterAsset]
1811 Если (UUAFRigVMAsset* Asset = WeakOuterAsset.Get())
1813   Вызывает FEditorFileUtils::PromptForCheckoutAndSave({Asset->GetPackage()}, false, /*bPromptToSave=*/ false)
```

<a id="sym-339307"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1828 · function

```
UObject * UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a673f02(const UObject* InObject)
```

Лямбда AST · строки 1828–1834

```
1827 Захват лямбды — []
1829 Если (const UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(InObject))
1831   Возвращает EdGraphNode->GetTypedOuter<UAnimNextEdGraph>()
1833 Возвращает nullptr
```

<a id="sym-339308"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1836 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674002(const Workspace::FWorkspaceEditorContext& InContext, TSharedRef<SWidget> InWidget, UObject* InObject)
```

Лямбда AST · строки 1836–1843

```
1835 Захват лямбды — []
1837 Если (UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(InObject))
1839   Вызывает check(InWidget->GetType() == TEXT("SGraphEditor"))
1840   Объявляет — TSharedPtr<SGraphEditor> GraphEditor = StaticCastSharedRef<SGraphEditor>(InWidget);
1841   Вызывает GraphEditor->JumpToNode(EdGraphNode, false)
```

<a id="sym-339309"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1853 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674102(const Workspace::FWorkspaceEditorContext& InContext)
```

Лямбда AST · строки 1853–1862

```
1852 Захват лямбды — []
1854 Возвращает SNew(SBox) .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SharedVariablesDocument_HintText", "Edit variables inside the 'Variables' tab.")) .TextStyle(FAppStyle::Get(), "HintText") ]
```

<a id="sym-339310"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1865 · function

```
const FSlateBrush * UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674202(const Workspace::FWorkspaceEditorContext& InContext)
```

Лямбда AST · строки 1865–1867

```
1864 Захват лямбды — []
1866 Возвращает FSlateIconFinder::FindIconForClass(UUAFSharedVariables::StaticClass()).GetIcon()
```

<a id="sym-339311"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1870 · function

```
FText UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674302(const Workspace::FWorkspaceEditorContext& InContext)
```

Лямбда AST · строки 1870–1879

```
1869 Захват лямбды — []
1871 Если (UUAFSharedVariables* SharedVariables = InContext.Document.GetTypedObject<UUAFSharedVariables>())
1873   Возвращает FText::FromName(SharedVariables->GetFName())
1875 Иначе
1877   Возвращает LOCTEXT("SharedVariablesDocument_EmptyTabName", "Shared Variables")
```

<a id="sym-339312"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1882 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674402(const Workspace::FWorkspaceEditorContext& InContext, TArray<TSharedPtr<Workspace::FWorkspaceBreadcrumb>>& OutBreadcrumbs)
```

Лямбда AST · строки 1882–1898

```
1881 Захват лямбды — []
1883 Если (UUAFSharedVariables* SharedVariables = InContext.Document.GetTypedObject<UUAFSharedVariables>())
1885   Объявляет — const TSharedPtr<Workspace::FWorkspaceBreadcrumb>& Crumb = OutBreadcrumbs.Add_GetRef(MakeShared<Workspace::FWorkspaceBreadcrumb>());
1887   Записывает в Crumb->OnGetLabel значение Workspace::FWorkspaceBreadcrumb::FOnGetBreadcrumbLabel::CreateLambda([SharedVariablesName = SharedVariables->GetFName()] { return FText::FromName(SharedVariablesName); })
1892   Записывает в Crumb->CanSave значение Workspace::FWorkspaceBreadcrumb::FCanSaveBreadcrumb::CreateLambda([SharedVariables] { return SharedVariables->GetPackage()->IsDirty(); } )
```

<a id="sym-339313"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674402::__anon0e974a674502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1888 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674402::__anon0e974a674502
```

Лямбда AST · строки 1888–1890

```
1887 Захват лямбды — [SharedVariablesName = SharedVariables->GetFName()]
1889 Возвращает FText::FromName(SharedVariablesName)
```

<a id="sym-339314"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674402::__anon0e974a674602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1893 · function

```
UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes::__anon0e974a674402::__anon0e974a674602
```

Лямбда AST · строки 1893–1895

```
1892 Захват лямбды — [SharedVariables]
1894 Возвращает SharedVariables->GetPackage()->IsDirty()
```

<a id="sym-339315"></a>

## UE::UAF::Editor::FAnimNextEditorModule::UnregisterWorkspaceDocumentTypes

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1905 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::UnregisterWorkspaceDocumentTypes()
```

AST · строки 1905–1915

```
1907 Если (FModuleManager::Get().IsModuleLoaded("WorkspaceEditor"))
1909   Объявляет — Workspace::IWorkspaceEditorModule& WorkspaceEditorModule = FModuleManager::LoadModuleChecked<Workspace::IWorkspaceEditorModule>("WorkspaceEditor");
1910   Вызывает WorkspaceEditorModule.UnregisterObjectDocumentType(SystemTopLevelAssetPath)
1911   Вызывает WorkspaceEditorModule.UnregisterObjectDocumentType(FTopLevelAssetPath(TEXT("/Script/UAFUncookedOnly.AnimNextEdGraph")))
1912   Вызывает WorkspaceEditorModule.UnregisterObjectDocumentType(SharedVariablesTopLevelAssetPath)
1913   Вызывает WorkspaceEditorModule.UnregisterDocumentSubObjectType(FTopLevelAssetPath(TEXT("/Script/UAFUncookedOnly.AnimNextEdGraphNode")))
```

<a id="sym-339316"></a>

## UE::UAF::Editor::FAnimNextEditorModule::FindAssetCompilationHandlerFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1917 · function

```
const FAssetCompilationHandlerFactoryDelegate * UE::UAF::Editor::FAnimNextEditorModule::FindAssetCompilationHandlerFactory(UClass * InAssetClass) const
```

AST · строки 1917–1930

```
1919 Объявляет — UClass* AssetClass = InAssetClass;
1920 Цикл с условием — while(AssetClass)
1922   Если (const FAssetCompilationHandlerFactoryDelegate* FoundDelegate = AssetCompilationHandlerFactories.Find(AssetClass->GetClassPathName()))
1924     Возвращает FoundDelegate
1926   Записывает в AssetClass значение AssetClass->GetSuperClass()
1929 Возвращает nullptr
```

<a id="sym-339317"></a>

## UE::UAF::Editor::FAnimNextEditorModule::EnableAssetWizard

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1932 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::EnableAssetWizard()
```

AST · строки 1932–1945

```
1934 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1935 Вызывает ContentBrowserModule.RegisterWizard({ "UAFAssetWizard", LOCTEXT("UAFAssetWizard_DisplayName","UAF Asset Wizard"), LOCTEXT("UAFAssetWizard_Description", "Wizard for creating UAF assets from templates"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Animation_16x"), FAdvancedAssetCategory(EAssetTypeCategories::Animation, LOCTEXT("UAFSubMenu", "Animation Framework")), FSimpleDelegate::CreateLambda([]() { UAF::Editor::FAssetWizard::Launch(); })})
```

<a id="sym-339318"></a>

## UE::UAF::Editor::FAnimNextEditorModule::EnableAssetWizard::__anon0e974a674702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1942 · function

```
UE::UAF::Editor::FAnimNextEditorModule::EnableAssetWizard::__anon0e974a674702()
```

Лямбда AST · строки 1942–1944

```
1941 Захват лямбды — []
1943 Вызывает UAF::Editor::FAssetWizard::Launch()
```

<a id="sym-339319"></a>

## UE::UAF::Editor::FAnimNextEditorModule::DisableAssetWizard

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1947 · function

```
void UE::UAF::Editor::FAnimNextEditorModule::DisableAssetWizard()
```

AST · строки 1947–1954

```
1949 Если (FModuleManager::Get().IsModuleLoaded("ContentBrowser"))
1951   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>(TEXT("ContentBrowser"));
1952   Вызывает ContentBrowserModule.UnregisterWizard("UAFAssetWizard")
```

<a id="sym-339320"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.cpp, строка 1958 · prototype

```
IMPLEMENT_MODULE(UE::UAF::Editor::FAnimNextEditorModule,UAFEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-339321"></a>

## UE::UAF::Editor::FAnimNextEditorModule::StartupModule

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 36 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::StartupModule()
```

[Разбор связанной реализации](symbols-0340.md#sym-339233)

<a id="sym-339322"></a>

## UE::UAF::Editor::FAnimNextEditorModule::ShutdownModule

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 37 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0340.md#sym-339257)

<a id="sym-339323"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 40 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::RegisterLocatorFragmentEditorType(FName InLocatorFragmentEditorName)
```

[Разбор связанной реализации](symbols-0340.md#sym-339258)

Комментарий исходника

```
IAnimNextEditorModule interface
```

<a id="sym-339324"></a>

## UE::UAF::Editor::FAnimNextEditorModule::UnregisterLocatorFragmentEditorType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 41 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::UnregisterLocatorFragmentEditorType(FName InLocatorFragmentEditorName)
```

[Разбор связанной реализации](symbols-0340.md#sym-339259)

<a id="sym-339325"></a>

## UE::UAF::Editor::FAnimNextEditorModule::AddWorkspaceSupportedAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 42 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::AddWorkspaceSupportedAssetClass(const FTopLevelAssetPath & InClassAssetPath)
```

[Разбор связанной реализации](symbols-0340.md#sym-339260)

<a id="sym-339326"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RemoveWorkspaceSupportedAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 43 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::RemoveWorkspaceSupportedAssetClass(const FTopLevelAssetPath & InClassAssetPath)
```

[Разбор связанной реализации](symbols-0340.md#sym-339261)

<a id="sym-339327"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterGraphMenuActionsProvider

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 44 · prototype

```
FDelegateHandle UE::UAF::Editor::FAnimNextEditorModule::RegisterGraphMenuActionsProvider(const FOnCollectGraphMenuActionsDelegate & InCollectDelegate)
```

[Разбор связанной реализации](symbols-0340.md#sym-339262)

<a id="sym-339328"></a>

## UE::UAF::Editor::FAnimNextEditorModule::UnregisterGraphMenuActionsProvider

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 45 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::UnregisterGraphMenuActionsProvider(const FDelegateHandle & InDelegateHandle)
```

[Разбор связанной реализации](symbols-0340.md#sym-339263)

<a id="sym-339329"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterAssetCompilationHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 46 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::RegisterAssetCompilationHandler(const FTopLevelAssetPath & InClassPath,FAssetCompilationHandlerFactoryDelegate InAssetCompilationHandlerFactory)
```

[Разбор связанной реализации](symbols-0340.md#sym-339264)

<a id="sym-339330"></a>

## UE::UAF::Editor::FAnimNextEditorModule::UnregisterAssetCompilationHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 47 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::UnregisterAssetCompilationHandler(const FTopLevelAssetPath & InClassPath)
```

[Разбор связанной реализации](symbols-0340.md#sym-339265)

<a id="sym-339331"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterNodeDblClickHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 48 · prototype

```
FDelegateHandle UE::UAF::Editor::FAnimNextEditorModule::RegisterNodeDblClickHandler(const FNodeDblClickNotificationDelegate & InNodeDblClickNotificationDelegate)
```

[Разбор связанной реализации](symbols-0340.md#sym-339266)

<a id="sym-339332"></a>

## UE::UAF::Editor::FAnimNextEditorModule::UnregisterNodeDblClickHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 49 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::UnregisterNodeDblClickHandler(const FDelegateHandle & InDelegateHandle)
```

[Разбор связанной реализации](symbols-0340.md#sym-339267)

<a id="sym-339333"></a>

## UE::UAF::Editor::FAnimNextEditorModule::EnableAssetWizard

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 50 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::EnableAssetWizard()
```

[Разбор связанной реализации](symbols-0340.md#sym-339317)

<a id="sym-339334"></a>

## UE::UAF::Editor::FAnimNextEditorModule::DisableAssetWizard

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 51 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::DisableAssetWizard()
```

[Разбор связанной реализации](symbols-0340.md#sym-339319)

<a id="sym-339335"></a>

## UE::UAF::Editor::FAnimNextEditorModule::CollectGraphMenuActions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 54 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::CollectGraphMenuActions(const TWeakPtr<UE::Workspace::IWorkspaceEditor> & WorkspaceEditor,FGraphContextMenuBuilder & InContextMenuBuilder,const FActionMenuContextData & InActionMenuContextData)
```

[Разбор связанной реализации](symbols-0340.md#sym-339268)

<a id="sym-339336"></a>

## UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 56 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::RegisterWorkspaceDocumentTypes(Workspace::IWorkspaceEditorModule & WorkspaceEditorModule)
```

[Разбор связанной реализации](symbols-0340.md#sym-339269)

<a id="sym-339337"></a>

## UE::UAF::Editor::FAnimNextEditorModule::UnregisterWorkspaceDocumentTypes

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 57 · prototype

```
void UE::UAF::Editor::FAnimNextEditorModule::UnregisterWorkspaceDocumentTypes()
```

[Разбор связанной реализации](symbols-0340.md#sym-339315)

<a id="sym-339338"></a>

## UE::UAF::Editor::FAnimNextEditorModule::FindAssetCompilationHandlerFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AnimNextEditorModule.h, строка 59 · prototype

```
const FAssetCompilationHandlerFactoryDelegate * UE::UAF::Editor::FAnimNextEditorModule::FindAssetCompilationHandlerFactory(UClass * InAssetClass) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339316)

<a id="sym-339339"></a>

## UE::UAF::Editor::FAssetCompilationHandler::FAssetCompilationHandler

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AssetCompilationHandler.cpp, строка 18 · function

```
UE::UAF::Editor::FAssetCompilationHandler::FAssetCompilationHandler(const UObject * InAsset)
```

AST · строки 18–21

```
20 Вызывает check(InAsset && InAsset->IsA<UUAFRigVMAsset>())
```

<a id="sym-339340"></a>

## UE::UAF::Editor::FAssetCompilationHandler::Compile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AssetCompilationHandler.cpp, строка 23 · function

```
void UE::UAF::Editor::FAssetCompilationHandler::Compile(TSharedRef<Workspace::IWorkspaceEditor> InWorkspaceEditor,UObject * InAsset)
```

AST · строки 23–28

```
25 Объявляет — UUAFRigVMAsset* AnimNextRigVMAsset = CastChecked<UUAFRigVMAsset>(InAsset);
26 Вызывает UncookedOnly::Compilation::RequestAssetCompilation(AnimNextRigVMAsset)
27 Вызывает OnCompileStatusChanged().ExecuteIfBound()
```

<a id="sym-339341"></a>

## UE::UAF::Editor::FAssetCompilationHandler::SetAutoCompile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AssetCompilationHandler.cpp, строка 30 · function

```
void UE::UAF::Editor::FAssetCompilationHandler::SetAutoCompile(TSharedRef<Workspace::IWorkspaceEditor> InWorkspaceEditor,UObject * InAsset,bool bInAutoCompile)
```

AST · строки 30–35

```
32 Объявляет — UUAFRigVMAsset* AnimNextRigVMAsset = CastChecked<UUAFRigVMAsset>(InAsset);
33 Объявляет — UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(AnimNextRigVMAsset);
34 Вызывает EditorData->SetAutoVMRecompile(bInAutoCompile)
```

<a id="sym-339342"></a>

## UE::UAF::Editor::FAssetCompilationHandler::GetAutoCompile

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AssetCompilationHandler.cpp, строка 37 · function

```
bool UE::UAF::Editor::FAssetCompilationHandler::GetAutoCompile(TSharedRef<Workspace::IWorkspaceEditor> InWorkspaceEditor,const UObject * InAsset) const
```

AST · строки 37–42

```
39 Объявляет — const UUAFRigVMAsset* AnimNextRigVMAsset = CastChecked<UUAFRigVMAsset>(InAsset);
40 Объявляет — UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(AnimNextRigVMAsset);
41 Возвращает EditorData->GetAutoVMRecompile()
```

<a id="sym-339343"></a>

## UE::UAF::Editor::FAssetCompilationHandler::GetCompileStatus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AssetCompilationHandler.cpp, строка 44 · function

```
ECompileStatus UE::UAF::Editor::FAssetCompilationHandler::GetCompileStatus(TSharedRef<Workspace::IWorkspaceEditor> InWorkspaceEditor,const UObject * InAsset) const
```

AST · строки 44–64

```
46 Объявляет — const UUAFRigVMAsset* AnimNextRigVMAsset = CastChecked<UUAFRigVMAsset>(InAsset);
47 Объявляет — UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(AnimNextRigVMAsset);
48 Если (EditorData->bErrorsDuringCompilation)
50   Возвращает ECompileStatus::Error
53 Если (EditorData->bWarningsDuringCompilation)
55   Возвращает ECompileStatus::Warning
58 Если (EditorData->IsDirtyForRecompilation())
60   Возвращает ECompileStatus::Dirty
63 Возвращает ECompileStatus::UpToDate
```

<a id="sym-339344"></a>

## UE::UAF::Editor::FOutOfDateAssetCompilation::HandleOutOfDateAssets_Internal

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AssetCompilationHandler.cpp, строка 66 · function

```
bool UE::UAF::Editor::FOutOfDateAssetCompilation::HandleOutOfDateAssets_Internal(const FRequestPlaySessionParams & InPlaySessionParams,TArray<UObject * > & OutAssetsWithErrors) const
```

AST · строки 66–112

```
69 Если (!GetDefault<UUAFEditorUserSettings>()->bAutoCompileOutOfDateAssets)
71   Возвращает true
74 Вызывает OutAssetsWithErrors.Reset()
76 Цикл — for (TObjectIterator<UUAFRigVMAssetEditorData> UAFAssetEditorData; UAFAssetEditorData; ++UAFAssetEditorData)
78   Если (UUAFRigVMAssetEditorData* EditorData = *UAFAssetEditorData)
80     Если (UUAFRigVMAsset* Asset = UncookedOnly::FUtils::GetAsset(EditorData))
82       Вызывает EditorData->RecompileVMIfRequired()
84       Если (EditorData->bErrorsDuringCompilation && EditorData->bDisplayCompilePIEWarning)
86         Вызывает OutAssetsWithErrors.Add(Asset)
92 Если (OutAssetsWithErrors.Num())
94   Если (!ShowCompilationErrorsDialog(OutAssetsWithErrors, NSLOCTEXT("UAF", "UAFCompilationTypeText", "UAF"), [](const TWeakObjectPtr<UObject>& InAssetToOpen) { check(InAssetToOpen.IsValid()); GEditor->EditObject(InAssetToOpen.Get()); }))
101     Возвращает false
105   Перебор — for (UObject* Asset : OutAssetsWithErrors)
107     Записывает в UncookedOnly::FUtils::GetEditorData(CastChecked<UUAFRigVMAsset>(Asset))->bDisplayCompilePIEWarning значение false
111 Возвращает true
```

<a id="sym-339345"></a>

## UE::UAF::Editor::FOutOfDateAssetCompilation::HandleOutOfDateAssets_Internal::__anondf7470f30102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/AssetCompilationHandler.cpp, строка 95 · function

```
UE::UAF::Editor::FOutOfDateAssetCompilation::HandleOutOfDateAssets_Internal::__anondf7470f30102(const TWeakObjectPtr<UObject>& InAssetToOpen)
```

Лямбда AST · строки 95–98

```
94 Захват лямбды — []
96 Вызывает check(InAssetToOpen.IsValid())
97 Вызывает GEditor->EditObject(InAssetToOpen.Get())
```

<a id="sym-339346"></a>

## __anon9ab1e3160111::GetBindableParamType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 52 · function

```
FAnimNextParamType __anon9ab1e3160111::GetBindableParamType(const UScriptStruct * BindableStruct,TSharedPtr<IPropertyHandle> InPropertyHandle)
```

AST · строки 52–168

```
54 Операция — using EValueType = EPropertyBagPropertyType;
55 Операция — using EContainerType = EPropertyBagContainerType;
57 Если (!BindableStruct)
59   Возвращает FAnimNextParamType()
62 Если (BindableStruct == FBindableBool::StaticStruct())
64   Возвращает FAnimNextParamType(EValueType::Bool)
66 Если (BindableStruct == FBindableFloat::StaticStruct())
68   Возвращает FAnimNextParamType(EValueType::Float)
70 Если (BindableStruct == FBindableDouble::StaticStruct())
72   Возвращает FAnimNextParamType(EValueType::Double)
74 Если (BindableStruct == FBindableInt32::StaticStruct())
76   Возвращает FAnimNextParamType(EValueType::Int32)
78 Если (BindableStruct == FBindableInt64::StaticStruct())
80   Возвращает FAnimNextParamType(EValueType::Int64)
82 Если (BindableStruct == FBindableByte::StaticStruct())
84   Возвращает FAnimNextParamType(EValueType::Byte)
86 Если (BindableStruct == FBindableName::StaticStruct())
88   Возвращает FAnimNextParamType(EValueType::Name)
90 Если (BindableStruct == FBindableVector::StaticStruct())
92   Возвращает FAnimNextParamType(EValueType::Struct, EContainerType::None, TBaseStructure<FVector>::Get())
94 Если (BindableStruct == FBindableQuat::StaticStruct())
96   Возвращает FAnimNextParamType(EValueType::Struct, EContainerType::None, TBaseStructure<FQuat>::Get())
98 Если (BindableStruct == FBindableTransform::StaticStruct())
100   Возвращает FAnimNextParamType(EValueType::Struct, EContainerType::None, TBaseStructure<FTransform>::Get())
103 Если (BindableStruct == FBindableEnum::StaticStruct())
105   Объявляет — UEnum* EnumClass = nullptr;
106   Если (InPropertyHandle.IsValid())
108     Вызывает InPropertyHandle->EnumerateRawData( [&EnumClass](void* RawData, const int32, const int32) -> bool { const FBindableEnum* Bindable = static_cast<const FBindableEnum*>(RawData); EnumClass = Bindable->GetEnumClass(); return false; // first instance only })
116   Если (EnumClass)
118     Возвращает FAnimNextParamType(EValueType::Enum, EContainerType::None, EnumClass)
120   Возвращает FAnimNextParamType()
123 Если (BindableStruct == FBindableStruct::StaticStruct())
125   Объявляет — UScriptStruct* InnerStruct = nullptr;
126   Если (InPropertyHandle.IsValid())
128     Вызывает InPropertyHandle->EnumerateRawData( [&InnerStruct](void* RawData, const int32, const int32) -> bool { const FBindableStruct* Bindable = static_cast<const FBindableStruct*>(RawData); // Prefer StructClass (explicit type restriction) over ConstantValue's runtime type if (Bindable->GetStructClass()) { InnerStruct = Bindable->GetStructClass(); } else { InnerStruct = const_cast<UScriptStruct*>(Bindable->GetConstantValue().GetScriptStruct()); } return false; })
144   Если (InnerStruct)
146     Возвращает FAnimNextParamType(EValueType::Struct, EContainerType::None, InnerStruct)
148   Возвращает FAnimNextParamType()
151 Если (BindableStruct == FBindableObject::StaticStruct())
153   Объявляет — UClass* ObjClass = nullptr;
154   Если (InPropertyHandle.IsValid())
156     Вызывает InPropertyHandle->EnumerateRawData( [&ObjClass](void* RawData, const int32, const int32) -> bool { ObjClass = static_cast<const FBindableObject*>(RawData)->GetObjectClass(); return false; })
163   Возвращает FAnimNextParamType(EValueType::Object, EContainerType::None, ObjClass ? ObjClass : UObject::StaticClass())
167 Возвращает FAnimNextParamType()
```

<a id="sym-339347"></a>

## __anon9ab1e3160111::GetBindableParamType::__anon9ab1e3160202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 110 · function

```
bool __anon9ab1e3160111::GetBindableParamType::__anon9ab1e3160202(void* RawData, const int32, const int32)
```

Лямбда AST · строки 110–114

```
109 Захват лямбды — [&EnumClass]
111 Объявляет — const FBindableEnum* Bindable = static_cast<const FBindableEnum*>(RawData);
112 Записывает в EnumClass значение Bindable->GetEnumClass()
113 Возвращает false
```

<a id="sym-339348"></a>

## __anon9ab1e3160111::GetBindableParamType::__anon9ab1e3160302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 130 · function

```
bool __anon9ab1e3160111::GetBindableParamType::__anon9ab1e3160302(void* RawData, const int32, const int32)
```

Лямбда AST · строки 130–142

```
129 Захват лямбды — [&InnerStruct]
131 Объявляет — const FBindableStruct* Bindable = static_cast<const FBindableStruct*>(RawData);
133 Если (Bindable->GetStructClass())
135   Записывает в InnerStruct значение Bindable->GetStructClass()
137 Иначе
139   Записывает в InnerStruct значение const_cast<UScriptStruct*>(Bindable->GetConstantValue().GetScriptStruct())
141 Возвращает false
```

<a id="sym-339349"></a>

## __anon9ab1e3160111::GetBindableParamType::__anon9ab1e3160402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 158 · function

```
bool __anon9ab1e3160111::GetBindableParamType::__anon9ab1e3160402(void* RawData, const int32, const int32)
```

Лямбда AST · строки 158–161

```
157 Захват лямбды — [&ObjClass]
159 Записывает в ObjClass значение static_cast<const FBindableObject*>(RawData)->GetObjectClass()
160 Возвращает false
```

<a id="sym-339350"></a>

## __anon9ab1e3160111::IsFunctionBindable

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 176 · function

```
bool __anon9ab1e3160111::IsFunctionBindable(const FRigVMGraphFunctionHeader & InHeader)
```

AST · строки 176–200

```
178 Объявляет — int32 InputCount = 0;
179 Объявляет — int32 OutputCount = 0;
180 Перебор — for (const FRigVMGraphFunctionArgument& Arg : InHeader.Arguments)
182   Если (Arg.IsExecuteContext())
184     Переходит к следующей итерации — continue;
186   Если (Arg.bIsInputVariable)
188     Переходит к следующей итерации — continue;
190   Если (Arg.Direction == ERigVMPinDirection::Input)
192     Операция — InputCount++
194   Если (Arg.Direction == ERigVMPinDirection::Output)
196     Операция — OutputCount++
199 Возвращает InputCount == 0 && OutputCount == 1
```

<a id="sym-339351"></a>

## __anon9ab1e3160111::IsFunctionCompatibleWithBindableType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 206 · function

```
bool __anon9ab1e3160111::IsFunctionCompatibleWithBindableType(const FRigVMGraphFunctionHeader & InHeader,const FAnimNextParamType & InTargetType)
```

AST · строки 206–226

```
208 Если (!IsFunctionBindable(InHeader))
210   Возвращает false
212 Если (!InTargetType.IsValid())
214   Возвращает true
216 Перебор — for (const FRigVMGraphFunctionArgument& Arg : InHeader.Arguments)
218   Если (!Arg.IsExecuteContext() && !Arg.bIsInputVariable && Arg.Direction == ERigVMPinDirection::Output)
220     Объявляет — FRigVMTemplateArgumentType RigVMArgType(Arg.CPPType, Arg.CPPTypeObject.Get());
221     Объявляет — FAnimNextParamType ReturnType = FAnimNextParamType::FromRigVMTemplateArgument(RigVMArgType);
222     Возвращает UE::UAF::FParamUtils::GetCompatibility(InTargetType, ReturnType).IsCompatibleWithDataLoss()
225 Возвращает false
```

<a id="sym-339352"></a>

## __anon9ab1e3160111::ValidateFunctionBinding

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 230 · function

```
EFunctionBindingStatus __anon9ab1e3160111::ValidateFunctionBinding(const FAnimNextFunctionReference & InFunction,const FAnimNextParamType & InTargetType,const UUAFRigVMAsset * InAsset,FName * OutResolvedName=nullptr)
```

AST · строки 230–283

```
237 Объявляет — FRigVMGraphFunctionHeaderArray AllHeaders;
238 Объявляет — TMap<FAssetData, FRigVMGraphFunctionHeaderArray> PublicExports;
239 Вызывает UE::UAF::UncookedOnly::FUtils::GetExportedFunctionsFromAssetRegistry(UE::UAF::AnimNextPublicGraphFunctionsExportsRegistryTag, PublicExports)
241 Если (InAsset)
244   Если (const FRigVMGraphFunctionHeaderArray* AssetPublicHeaders = PublicExports.Find(FAssetData(InAsset)))
246     Вызывает AllHeaders.Headers.Append(AssetPublicHeaders->Headers)
249 Иначе
252   Перебор — for (const auto& Pair : PublicExports)
254     Вызывает AllHeaders.Headers.Append(Pair.Value.Headers)
259 Объявляет — const FGuid& FunctionGuid = InFunction.GetFunctionGuid();
260 Объявляет — FString FuncName = InFunction.GetEventName().ToString();
261 Вызывает FuncName.RemoveFromStart(TEXT("__InternalCall_"))
263 Перебор — for (const FRigVMGraphFunctionHeader& Header : AllHeaders.Headers)
265   Объявляет — const bool bMatches = FunctionGuid.IsValid() ? (Header.Variant.Guid == FunctionGuid) : (Header.Name == FName(*FuncName));
269   Если (bMatches)
271     Если (OutResolvedName)
273       Записывает в *OutResolvedName значение Header.Name
275     Если (IsFunctionCompatibleWithBindableType(Header, InTargetType))
277       Возвращает EFunctionBindingStatus::Valid
279     Возвращает EFunctionBindingStatus::ReturnTypeIncompatible
282 Возвращает EFunctionBindingStatus::FunctionNotFound
```

<a id="sym-339353"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 290 · function

```
void UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & InHeaderRow,IPropertyTypeCustomizationUtils & InCustomizationUtils)
```

AST · строки 290–967

```
295 Записывает в PropertyHandle значение InPropertyHandle
297 Объявляет — const FProperty* Property = PropertyHandle->GetProperty();
298 Объявляет — const FStructProperty* StructProp = CastField<FStructProperty>(Property);
299 Если (!StructProp)
301   Завершает вызов без значения
304 Объявляет — const UScriptStruct* BindableStruct = StructProp->Struct;
309 Если (BindableStruct == FBindableStruct::StaticStruct())
311   Записывает в bIsBindableStruct значение true
312   Объявляет — bool bNeedsInitialization = false;
313   Вызывает PropertyHandle->EnumerateConstRawData( [this, &bNeedsInitialization](const void* RawData, const int32, const int32) -> bool { const FBindableStruct* Bindable = static_cast<const FBindableStruct*>(RawData); if (Bindable->GetStructClass()) { ResolvedStructClass = Bindable->GetStructClass(); const FInstancedStruct& Current = Bindable->GetConstantValue(); if (!Current.IsValid() || Current.GetScriptStruct() != Bindable->GetStructClass()) { bNeedsInitialization = true; } } return false; })
329   Если (bNeedsInitialization)
331     Объявляет — FString TextValue;
332     Вызывает PropertyHandle->EnumerateConstRawData( [&TextValue, BindableStruct, ResolvedClass = ResolvedStructClass](const void* RawData, const int32, const int32) -> bool { const int32 StructSize = BindableStruct->GetStructureSize(); TArray<uint8> CopyBuf; CopyBuf.SetNumUninitialized(StructSize); BindableStruct->InitializeStruct(CopyBuf.GetData()); BindableStruct->CopyScriptStruct(CopyBuf.GetData(), RawData); FInstancedStruct NewValue; NewValue.InitializeAs(ResolvedClass); static_cast<FBindableStruct*>(static_cast<void*>(CopyBuf.GetData()))->SetConstantValue(MoveTemp(NewValue)); TArray<uint8> DefaultBuf; DefaultBuf.SetNumUninitialized(StructSize); BindableStruct->InitializeStruct(DefaultBuf.GetData()); BindableStruct->ExportText(TextValue, CopyBuf.GetData(), DefaultBuf.GetData(), nullptr, 0, nullptr, true); BindableStruct->DestroyStruct(DefaultBuf.GetData()); BindableStruct->DestroyStruct(CopyBuf.GetData()); return false; })
357     Вызывает PropertyHandle->SetValueFromFormattedString(TextValue)
361 Объявляет — const FAnimNextParamType TargetParamType = GetBindableParamType(BindableStruct, PropertyHandle);
368 Объявляет — auto HasBinding = [Handle = PropertyHandle]() -> bool { bool bResult = false; Handle->EnumerateConstRawData([&bResult](const void* RawData, const int32, const int32) -> bool { bResult = static_cast<const FBindableValueBase*>(RawData)->HasBinding(); return false; // first only }); return bResult; };
382 Объявляет — auto ClearBindingDirect = [](TSharedPtr<IPropertyHandle> Handle) { Handle->NotifyPreChange(); Handle->EnumerateRawData( [](void* RawData, const int32, const int32) -> bool { static_cast<FBindableValueBase*>(RawData)->ClearBinding(); return true; }); Handle->NotifyPostChange(EPropertyChangeType::ValueSet); };
399 Объявляет — TArray<TWeakObjectPtr<UObject>> Objects;
400 Если (const TSharedPtr<IPropertyUtilities> PropertyUtilities = InCustomizationUtils.GetPropertyUtilities())
402   Записывает в Objects значение PropertyUtilities->GetSelectedObjects()
405 Перебор — for (const TWeakObjectPtr<UObject>& WeakObject : Objects)
407   Объявляет — UObject* Object = WeakObject.Get();
408   Если (!Object)
410     Переходит к следующей итерации — continue;
413   Если (const UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(Object))
415     Если (!CurrentRigVMAsset.IsValid())
417       Записывает в CurrentRigVMAsset значение Asset
419     Вызывает FilterAssets.AddUnique(Asset)
421   Если (const UUAFRigVMAsset* OuterAsset = Object->GetTypedOuter<UUAFRigVMAsset>())
423     Если (!CurrentRigVMAsset.IsValid())
425       Записывает в CurrentRigVMAsset значение OuterAsset
427     Вызывает FilterAssets.AddUnique(OuterAsset)
431 Объявляет — TArray<TWeakObjectPtr<const UUAFRigVMAsset>> ReferencedAssets;
432 Перебор — for (const TWeakObjectPtr<const UUAFRigVMAsset>& WeakAsset : FilterAssets)
434   Если (const UUAFRigVMAsset* Asset = WeakAsset.Get())
436     Перебор — for (const UUAFRigVMAsset* Referenced : Asset->GetReferencedVariableAssets())
438       Вызывает ReferencedAssets.Add(Referenced)
442 Вызывает FilterAssets.Append(ReferencedAssets)
449 Объявляет — FVariablePickerArgs PickerArgs;
451 Если (TargetParamType.IsValid())
453   Записывает в PickerArgs.CompatibleTypes значение { TargetParamType }
461 Объявляет — auto SetBindingDirect = [](TSharedPtr<IPropertyHandle> Handle, const FUAFPropertyBinding& InBinding) { Handle->NotifyPreChange(); Handle->EnumerateRawData( [&InBinding](void* RawData, const int32, const int32) -> bool { static_cast<FBindableValueBase*>(RawData)->SetBinding(InBinding); return true; }); Handle->NotifyPostChange(EPropertyChangeType::ValueSet); };
474 Записывает в PickerArgs.OnVariablePicked значение FOnVariablePicked::CreateLambda( [this, SetBindingDirect](const FAnimNextSoftVariableReference& SoftRef, const FAnimNextParamType& /*Type*/) { FUAFPropertyBinding NewBinding; NewBinding.SourceType = EUAFBindingSourceType::Variable; NewBinding.SourceVariable = FAnimNextVariableReference(SoftRef); SetBindingDirect(PropertyHandle, NewBinding); })
484 Записывает в PickerArgs.OnSubPropertyVariablePicked значение FOnSubPropertyVariablePicked::CreateLambda( [this, SetBindingDirect]( const FAnimNextSoftVariableReference& TopVarRef, const TArray<FName>& SubPropertyPath, const FAnimNextParamType& /*LeafType*/) { FUAFPropertyBinding NewBinding; NewBinding.SourceType = EUAFBindingSourceType::SubProperty; NewBinding.SourceVariable = FAnimNextVariableReference(TopVarRef); for (const FName& Seg : SubPropertyPath) { NewBinding.SubPropertyPath.AddPathSegment(Seg); } SetBindingDirect(PropertyHandle, NewBinding); FSlateApplication::Get().DismissAllMenus(); })
506 Если (FilterAssets.Num() > 0)
508   Записывает в OnIsContextSensitiveDelegate значение FOnIsContextSensitive::CreateLambda([this]() -> bool { return bIsContextSensitive; })
513   Записывает в PickerArgs.OnIsContextSensitive значение &OnIsContextSensitiveDelegate
515   Записывает в PickerArgs.OnContextSensitivityChanged значение FOnContextSensitivityChanged::CreateLambda( [this](bool bInIsContextSensitive) { bIsContextSensitive = bInIsContextSensitive; })
521   Записывает в PickerArgs.OnGetIncludeExcludeFilter значение FOnGetIncludeExcludeFilter::CreateLambda( [this](EAnimNextExportedVariableFlags& OutFlagInclusionFilter, EAnimNextExportedVariableFlags& OutFlagExclusionFilter) { if (bIsContextSensitive && FilterAssets.Num() > 0) { OutFlagInclusionFilter = EAnimNextExportedVariableFlags::Declared; OutFlagExclusionFilter = EAnimNextExportedVariableFlags::Referenced; } else { OutFlagInclusionFilter = EAnimNextExportedVariableFlags::Declared | EAnimNextExportedVariableFlags::Public; OutFlagExclusionFilter = EAnimNextExportedVariableFlags::Referenced; } })
536   Записывает в PickerArgs.OnFilterVariable значение FOnFilterVariable::CreateLambda( [this](const FAnimNextSoftVariableReference& InVariableReference) -> EFilterVariableResult { if (!bIsContextSensitive || FilterAssets.Num() == 0) { return EFilterVariableResult::Include; } for (const TWeakObjectPtr<const UUAFRigVMAsset>& WeakFilterAsset : FilterAssets) { if (const UUAFRigVMAsset* FilterAsset = WeakFilterAsset.Get()) { if (InVariableReference.GetSoftObjectPath() == FSoftObjectPath(FilterAsset)) { return EFilterVariableResult::Include; } } } return EFilterVariableResult::Exclude; })
561 Записывает в ConstantValueHandle значение PropertyHandle->GetChildHandle(FName("ConstantValue"))
563 Объявляет — TSharedRef<SWidget> ConstantWidget = SNullWidget::NullWidget;
564 Если (ConstantValueHandle.IsValid())
567   Если (const FProperty* OuterProperty = PropertyHandle->GetMetaDataProperty())
569     Если (const TMap<FName, FString>* MetaDataMap = OuterProperty->GetMetaDataMap())
571       Перебор — for (const TPair<FName, FString>& Entry : *MetaDataMap)
573         Вызывает ConstantValueHandle->SetInstanceMetaData(Entry.Key, Entry.Value)
579   Если (const TMap<FName, FString>* InstanceMap = PropertyHandle->GetInstanceMetaDataMap())
581     Перебор — for (const TPair<FName, FString>& Entry : *InstanceMap)
583       Вызывает ConstantValueHandle->SetInstanceMetaData(Entry.Key, Entry.Value)
587   Объявляет — UEnum* EnumClass = nullptr;
588   Если (BindableStruct == FBindableEnum::StaticStruct())
590     Вызывает PropertyHandle->EnumerateRawData([&EnumClass](void* RawData, const int32, const int32) -> bool { EnumClass = static_cast<const FBindableEnum*>(RawData)->GetEnumClass(); return false; })
597   Если (EnumClass)
599     Записывает в ConstantWidget значение SNew(SEnumComboBox, EnumClass) .CurrentValue_Lambda([Handle = ConstantValueHandle]() -> int32 { int32 Value = 0; Handle->GetValue(Value); return Value; }) .OnEnumSelectionChanged_Lambda([Handle = PropertyHandle, StructType = BindableStruct](int32 NewValue, ESelectInfo::Type) { // Use copy+export+SetValueFromFormattedString on the parent handle so // the value change and pin default text update happen atomically. // Direct SetValue on the child handle gets overwritten by the workspace // re-importing the old pin default text during the change notification. FString TextValue; Handle->EnumerateConstRawData( [&TextValue, NewValue, StructType](const void* RawData, const int32, const int32) -> bool { const int32 StructSize = StructType->GetStructureSize(); TArray<uint8> CopyBuf; CopyBuf.SetNumUninitialized(StructSize); StructType->InitializeStruct(CopyBuf.GetData()); StructType->CopyScriptStruct(CopyBuf.GetData(), RawData); static_cast<FBindableEnum*>(static_cast<void*>(CopyBuf.GetData()))->SetConstantValue(NewValue); StructType->ExportText(TextValue, CopyBuf.GetData(), CopyBuf.GetData(), nullptr, 0, nullptr, /*bAllowNativeOverride=*/true); StructType->DestroyStruct(CopyBuf.GetData()); return false; }); Handle->SetValueFromFormattedString(TextValue); })
633   Иначе
633     Если (bIsBindableStruct && ResolvedStructClass)
636       Записывает в ConstantWidget значение SNew(STextBlock) .Text(ResolvedStructClass->GetDisplayNameText())
639     Иначе
639       Если (BindableStruct == FBindableObject::StaticStruct())
641         Объявляет — UClass* ObjClass = nullptr;
642         Вызывает PropertyHandle->EnumerateRawData([&ObjClass](void* RawData, const int32, const int32) -> bool { ObjClass = static_cast<const FBindableObject*>(RawData)->GetObjectClass(); return false; })
648         Записывает в ConstantWidget значение SNew(SObjectPropertyEntryBox) .PropertyHandle(ConstantValueHandle) .AllowedClass(ObjClass ? ObjClass : UObject::StaticClass())
652       Иначе
652         Если (BindableStruct == FBindableTransform::StaticStruct())
654           Записывает в bIsBindableTransform значение true
656         Иначе
658           Записывает в ConstantWidget значение ConstantValueHandle->CreatePropertyValueWidgetWithCustomization(nullptr)
665 Если (ConstantValueHandle.IsValid())
667   Вызывает ConstantValueHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateLambda([this]() { PropertyHandle->NotifyPreChange(); PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet); }))
676 Объявляет — EFunctionBindingStatus CachedFunctionStatus = EFunctionBindingStatus::Valid;
677 Объявляет — FName CachedFunctionDisplayName;
678 Вызывает PropertyHandle->EnumerateConstRawData( [&CachedFunctionStatus, &CachedFunctionDisplayName, TargetParamType, WeakAsset = CurrentRigVMAsset](const void* RawData, const int32, const int32) -> bool { const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData); if (const FUAFPropertyBinding* Binding = Base->GetBinding()) { if (Binding->SourceType == EUAFBindingSourceType::Function && !Binding->SourceFunction.IsNone()) { CachedFunctionStatus = ValidateFunctionBinding( Binding->SourceFunction, TargetParamType, Cast<UUAFRigVMAsset>(WeakAsset.Get()), &CachedFunctionDisplayName); } } return false; })
694 Операция — InHeaderRow .NameContent() [ PropertyHandle->CreatePropertyNameWidget() ] .ValueContent() .MinDesiredWidth(250.f) [ SNew(SHorizontalBox) // Constant value editor — greyed out when a binding is active. + SHorizontalBox::Slot() .FillWidth(1.f) .VAlign(VAlign_Center) [ SNew(SBox) .IsEnabled_Lambda([HasBinding]() -> bool { return !HasBinding(); }) [ ConstantWidget ] ] // Binding picker combo (tabbed: Variables | Functions). + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(4.f, 0.f, 0.f, 0.f) [ SNew(SComboButton) .ToolTipText_Lambda([Handle = PropertyHandle]() -> FText { FText Result; Handle->EnumerateConstRawData( [&Result](const void* RawData, const int32, const int32) -> bool { const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData); if (const FUAFPropertyBinding* PropertyBinding = Base->GetBinding()) { if (PropertyBinding->SourceType == EUAFBindingSourceType::Function && !PropertyBinding->SourceFunction.IsNone()) { Result = FText::FromName(PropertyBinding->SourceFunction.GetEventName()); } else if (!PropertyBinding->SourceVariable.IsNone()) { Result = FText::FromName(PropertyBinding->SourceVariable.GetName()); } } return false; }); return Result; }) .ButtonContent() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Center) .Padding(0.f, 2.f, 2.f, 2.f) [ SNew(SImage) .Image_Lambda([Handle = PropertyHandle, TargetParamType, CachedFunctionStatus]() -> const FSlateBrush* { bool bIsFunctionBinding = false; Handle->EnumerateConstRawData( [&bIsFunctionBinding](const void* RawData, const int32, const int32) -> bool { const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData); if (const FUAFPropertyBinding* PropertyBinding = Base->GetBinding()) { bIsFunctionBinding = PropertyBinding->SourceType == EUAFBindingSourceType::Function && !PropertyBinding->SourceFunction.IsNone(); } return false; }); if (bIsFunctionBinding) { if (CachedFunctionStatus != EFunctionBindingStatus::Valid) { return FAppStyle::GetBrush(TEXT("Icons.WarningWithColor")); } return FAppStyle::GetBrush(TEXT("GraphEditor.Function_16x")); } FEdGraphPinType PinType = UE::UAF::UncookedOnly::FUtils::GetPinTypeFromParamType(TargetParamType); return FBlueprintEditorUtils::GetIconFromPin(PinType, true); }) .ColorAndOpacity_Lambda([Handle = PropertyHandle, TargetParamType, CachedFunctionStatus]() -> FSlateColor { bool bIsFunctionBinding = false; Handle->EnumerateConstRawData( [&bIsFunctionBinding](const void* RawData, const int32, const int32) -> bool { const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData); if (const FUAFPropertyBinding* PropertyBinding = Base->GetBinding()) { bIsFunctionBinding = PropertyBinding->SourceType == EUAFBindingSourceType::Function && !PropertyBinding->SourceFunction.IsNone(); } return false; }); if (bIsFunctionBinding && CachedFunctionStatus != EFunctionBindingStatus::Valid) { return FLinearColor::Red; } FEdGraphPinType PinType = UE::UAF::UncookedOnly::FUtils::GetPinTypeFromParamType(TargetParamType); return GetDefault<UEdGraphSchema_K2>()->GetPinTypeColor(PinType); }) ] + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Left) .Padding(0.f, 2.f, 0.f, 2.f) [ SNew(STextBlock) .TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("SmallText")) .Text_Lambda([Handle = PropertyHandle, CachedFunctionStatus, CachedFunctionDisplayName]() -> FText { FText Result; Handle->EnumerateConstRawData( [&Result, CachedFunctionStatus, CachedFunctionDisplayName](const void* RawData, const int32, const int32) -> bool { const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData); if (const FUAFPropertyBinding* Binding = Base->GetBinding()) { if (Binding->SourceType == EUAFBindingSourceType::Function && !Binding->SourceFunction.IsNone()) { // Use the resolved name from GUID lookup (handles renames). // Fall back to parsing EventName for legacy data without GUID. FString Name; if (!CachedFunctionDisplayName.IsNone()) { Name = CachedFunctionDisplayName.ToString(); } else { Name = Binding->SourceFunction.GetEventName().ToString(); Name.RemoveFromStart(TEXT("__InternalCall_")); } if (CachedFunctionStatus == EFunctionBindingStatus::FunctionNotFound) { Name += TEXT(" (Missing)"); } else if (CachedFunctionStatus == EFunctionBindingStatus::ReturnTypeIncompatible) { Name += TEXT(" (Type Mismatch)"); } Result = FText::FromString(Name); } else if (!Binding->SourceVariable.IsNone()) { FString DisplayName = Binding->SourceVariable.GetName().ToString(); if (Binding->SourceType == EUAFBindingSourceType::SubProperty && Binding->SubPropertyPath.NumSegments() > 0) { DisplayName += TEXT(".") + Binding->SubPropertyPath.ToString(); } Result = FText::FromString(DisplayName); } } return false; }); return Result; }) ] ] .OnGetMenuContent_Lambda( [this, PickerArgs, SetBindingDirect, TargetParamType]() -> TSharedRef<SWidget> { TSharedRef<SWidgetSwitcher> Switcher = SNew(SWidgetSwitcher); // Tab 0: Variables (existing variable picker) Switcher->AddSlot() [ SNew(SVariablePicker).Args(PickerArgs) ]; // Tab 1: Functions (parameterless function picker, content-only = no nested combo button) Switcher->AddSlot() [ SNew(SRigVMFunctionPicker) .CurrentAsset(FAssetData(const_cast<UUAFRigVMAsset*>(CurrentRigVMAsset.Get()))) .AllowNew(false) .AllowClear(false) .ContentOnly(true) .FilterAssets(FilterAssets) .IsContextSensitive(bIsContextSensitive) .OnFilterFunction_Lambda([TargetParamType](const FRigVMGraphFunctionHeader& InHeader) -> bool { return IsFunctionCompatibleWithBindableType(InHeader, TargetParamType); }) .OnRigVMFunctionPicked_Lambda( [Handle = PropertyHandle, SetBindingDirect, WeakAsset = CurrentRigVMAsset] (const FRigVMGraphFunctionHeader& InHeader) { if (!InHeader.IsValid()) { return; } const UUAFRigVMAsset* Asset = WeakAsset.Get(); FUAFPropertyBinding NewBinding; NewBinding.SourceType = EUAFBindingSourceType::Function; NewBinding.SourceFunction = FAnimNextFunctionReference::FromHeader(InHeader, Asset); SetBindingDirect(Handle, NewBinding); }) ]; return SNew(SBox) .WidthOverride(400.f) .HeightOverride(400.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SNew(SSegmentedControl<int32>) .Value(0) .OnValueChanged_Lambda([Switcher](int32 Value) { Switcher->SetActiveWidgetIndex(Value); }) + SSegmentedControl<int32>::Slot(0) .Text(LOCTEXT("VariablesTab", "Variables")) + SSegmentedControl<int32>::Slot(1) .Text(LOCTEXT("FunctionsTab", "Functions")) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ Switcher ] ]; }) ] // Clear button — only visible when a binding is active. + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.f, 0.f, 0.f, 0.f) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("ClearBindingTooltip", "Clear Binding")) .Visibility_Lambda([HasBinding]() -> EVisibility { return HasBinding() ? EVisibility::Visible : EVisibility::Collapsed; }) .OnClicked_Lambda([Handle = PropertyHandle, ClearBindingDirect]() -> FReply { ClearBindingDirect(Handle); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::GetBrush("Icons.X")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ] ]
960 Вызывает InHeaderRow.AddCustomContextMenuAction( FUIAction( FExecuteAction::CreateLambda([Handle = PropertyHandle, ClearBindingDirect]() { ClearBindingDirect(Handle); }), FCanExecuteAction::CreateLambda([HasBinding]() { return HasBinding(); })), LOCTEXT("ClearBindingAction", "Clear Binding"), LOCTEXT("ClearBindingActionTooltip", "Remove the variable binding from this property"), FSlateIcon(FAppStyle::GetAppStyleSetName(), "Icons.X"))
```

<a id="sym-339354"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 315 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160502(const void* RawData, const int32, const int32)
```

Лямбда AST · строки 315–327

```
314 Захват лямбды — [this, &bNeedsInitialization]
316 Объявляет — const FBindableStruct* Bindable = static_cast<const FBindableStruct*>(RawData);
317 Если (Bindable->GetStructClass())
319   Записывает в ResolvedStructClass значение Bindable->GetStructClass()
320   Объявляет — const FInstancedStruct& Current = Bindable->GetConstantValue();
321   Если (!Current.IsValid() || Current.GetScriptStruct() != Bindable->GetStructClass())
323     Записывает в bNeedsInitialization значение true
326 Возвращает false
```

<a id="sym-339355"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 334 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160602(const void* RawData, const int32, const int32)
```

Лямбда AST · строки 334–355

```
333 Захват лямбды — [&TextValue, BindableStruct, ResolvedClass = ResolvedStructClass]
335 Объявляет — const int32 StructSize = BindableStruct->GetStructureSize();
337 Объявляет — TArray<uint8> CopyBuf;
338 Вызывает CopyBuf.SetNumUninitialized(StructSize)
339 Вызывает BindableStruct->InitializeStruct(CopyBuf.GetData())
340 Вызывает BindableStruct->CopyScriptStruct(CopyBuf.GetData(), RawData)
342 Объявляет — FInstancedStruct NewValue;
343 Вызывает NewValue.InitializeAs(ResolvedClass)
344 Вызывает static_cast<FBindableStruct*>(static_cast<void*>(CopyBuf.GetData()))->SetConstantValue(MoveTemp(NewValue))
346 Объявляет — TArray<uint8> DefaultBuf;
347 Вызывает DefaultBuf.SetNumUninitialized(StructSize)
348 Вызывает BindableStruct->InitializeStruct(DefaultBuf.GetData())
350 Вызывает BindableStruct->ExportText(TextValue, CopyBuf.GetData(), DefaultBuf.GetData(), nullptr, 0, nullptr, true)
352 Вызывает BindableStruct->DestroyStruct(DefaultBuf.GetData())
353 Вызывает BindableStruct->DestroyStruct(CopyBuf.GetData())
354 Возвращает false
```

<a id="sym-339356"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 369 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160702()
```

Лямбда AST · строки 369–377

```
368 Захват лямбды — [Handle = PropertyHandle]
370 Объявляет — bool bResult = false;
371 Вызывает Handle->EnumerateConstRawData([&bResult](const void* RawData, const int32, const int32) -> bool { bResult = static_cast<const FBindableValueBase*>(RawData)->HasBinding(); return false; // first only })
376 Возвращает bResult
```

<a id="sym-339357"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160702::__anon9ab1e3160802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 372 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160702::__anon9ab1e3160802(const void* RawData, const int32, const int32)
```

Лямбда AST · строки 372–375

```
371 Захват лямбды — [&bResult]
373 Записывает в bResult значение static_cast<const FBindableValueBase*>(RawData)->HasBinding()
374 Возвращает false
```

<a id="sym-339358"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 383 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160902(TSharedPtr<IPropertyHandle> Handle)
```

Лямбда AST · строки 383–392

```
382 Захват лямбды — []
384 Вызывает Handle->NotifyPreChange()
385 Вызывает Handle->EnumerateRawData( [](void* RawData, const int32, const int32) -> bool { static_cast<FBindableValueBase*>(RawData)->ClearBinding(); return true; })
391 Вызывает Handle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-339359"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160902::__anon9ab1e3160a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 387 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160902::__anon9ab1e3160a02(void* RawData, const int32, const int32)
```

Лямбда AST · строки 387–390

```
386 Захват лямбды — []
388 Вызывает static_cast<FBindableValueBase*>(RawData)->ClearBinding()
389 Возвращает true
```

<a id="sym-339360"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 462 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160b02(TSharedPtr<IPropertyHandle> Handle, const FUAFPropertyBinding& InBinding)
```

Лямбда AST · строки 462–471

```
461 Захват лямбды — []
463 Вызывает Handle->NotifyPreChange()
464 Вызывает Handle->EnumerateRawData( [&InBinding](void* RawData, const int32, const int32) -> bool { static_cast<FBindableValueBase*>(RawData)->SetBinding(InBinding); return true; })
470 Вызывает Handle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-339361"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160b02::__anon9ab1e3160c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 466 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160b02::__anon9ab1e3160c02(void* RawData, const int32, const int32)
```

Лямбда AST · строки 466–469

```
465 Захват лямбды — [&InBinding]
467 Вызывает static_cast<FBindableValueBase*>(RawData)->SetBinding(InBinding)
468 Возвращает true
```

<a id="sym-339362"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 476 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160d02(const FAnimNextSoftVariableReference& SoftRef, const FAnimNextParamType& )
```

Лямбда AST · строки 476–481

```
475 Захват лямбды — [this, SetBindingDirect]
477 Объявляет — FUAFPropertyBinding NewBinding;
478 Записывает в NewBinding.SourceType значение EUAFBindingSourceType::Variable
479 Записывает в NewBinding.SourceVariable значение FAnimNextVariableReference(SoftRef)
480 Вызывает SetBindingDirect(PropertyHandle, NewBinding)
```

<a id="sym-339363"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 489 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160e02( const FAnimNextSoftVariableReference& TopVarRef, const TArray<FName>& SubPropertyPath, const FAnimNextParamType& )
```

Лямбда AST · строки 489–500

```
485 Захват лямбды — [this, SetBindingDirect]
490 Объявляет — FUAFPropertyBinding NewBinding;
491 Записывает в NewBinding.SourceType значение EUAFBindingSourceType::SubProperty
492 Записывает в NewBinding.SourceVariable значение FAnimNextVariableReference(TopVarRef)
493 Перебор — for (const FName& Seg : SubPropertyPath)
495   Вызывает NewBinding.SubPropertyPath.AddPathSegment(Seg)
497 Вызывает SetBindingDirect(PropertyHandle, NewBinding)
499 Вызывает FSlateApplication::Get().DismissAllMenus()
```

<a id="sym-339364"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 509 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3160f02()
```

Лямбда AST · строки 509–511

```
508 Захват лямбды — [this]
510 Возвращает bIsContextSensitive
```

<a id="sym-339365"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 517 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161002(bool bInIsContextSensitive)
```

Лямбда AST · строки 517–519

```
516 Захват лямбды — [this]
518 Записывает в bIsContextSensitive значение bInIsContextSensitive
```

<a id="sym-339366"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 523 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161102(EAnimNextExportedVariableFlags& OutFlagInclusionFilter, EAnimNextExportedVariableFlags& OutFlagExclusionFilter)
```

Лямбда AST · строки 523–534

```
522 Захват лямбды — [this]
524 Если (bIsContextSensitive && FilterAssets.Num() > 0)
526   Записывает в OutFlagInclusionFilter значение EAnimNextExportedVariableFlags::Declared
527   Записывает в OutFlagExclusionFilter значение EAnimNextExportedVariableFlags::Referenced
529 Иначе
531   Записывает в OutFlagInclusionFilter значение EAnimNextExportedVariableFlags::Declared | EAnimNextExportedVariableFlags::Public
532   Записывает в OutFlagExclusionFilter значение EAnimNextExportedVariableFlags::Referenced
```

<a id="sym-339367"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 538 · function

```
EFilterVariableResult UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161202(const FAnimNextSoftVariableReference& InVariableReference)
```

Лямбда AST · строки 538–554

```
537 Захват лямбды — [this]
539 Если (!bIsContextSensitive || FilterAssets.Num() == 0)
541   Возвращает EFilterVariableResult::Include
543 Перебор — for (const TWeakObjectPtr<const UUAFRigVMAsset>& WeakFilterAsset : FilterAssets)
545   Если (const UUAFRigVMAsset* FilterAsset = WeakFilterAsset.Get())
547     Если (InVariableReference.GetSoftObjectPath() == FSoftObjectPath(FilterAsset))
549       Возвращает EFilterVariableResult::Include
553 Возвращает EFilterVariableResult::Exclude
```

<a id="sym-339368"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 591 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161302(void* RawData, const int32, const int32)
```

Лямбда AST · строки 591–594

```
590 Захват лямбды — [&EnumClass]
592 Записывает в EnumClass значение static_cast<const FBindableEnum*>(RawData)->GetEnumClass()
593 Возвращает false
```

<a id="sym-339369"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 601 · function

```
int32 UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161402()
```

Лямбда AST · строки 601–605

```
600 Захват лямбды — [Handle = ConstantValueHandle]
602 Объявляет — int32 Value = 0;
603 Вызывает Handle->GetValue(Value)
604 Возвращает Value
```

<a id="sym-339370"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 607 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161502(int32 NewValue, ESelectInfo::Type)
```

Лямбда AST · строки 607–631

```
606 Захват лямбды — [Handle = PropertyHandle, StructType = BindableStruct]
612 Объявляет — FString TextValue;
613 Вызывает Handle->EnumerateConstRawData( [&TextValue, NewValue, StructType](const void* RawData, const int32, const int32) -> bool { const int32 StructSize = StructType->GetStructureSize(); TArray<uint8> CopyBuf; CopyBuf.SetNumUninitialized(StructSize); StructType->InitializeStruct(CopyBuf.GetData()); StructType->CopyScriptStruct(CopyBuf.GetData(), RawData); static_cast<FBindableEnum*>(static_cast<void*>(CopyBuf.GetData()))->SetConstantValue(NewValue); StructType->ExportText(TextValue, CopyBuf.GetData(), CopyBuf.GetData(), nullptr, 0, nullptr, /*bAllowNativeOverride=*/true); StructType->DestroyStruct(CopyBuf.GetData()); return false; })
630 Вызывает Handle->SetValueFromFormattedString(TextValue)
```

<a id="sym-339371"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161502::__anon9ab1e3161602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 615 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161502::__anon9ab1e3161602(const void* RawData, const int32, const int32)
```

Лямбда AST · строки 615–628

```
614 Захват лямбды — [&TextValue, NewValue, StructType]
616 Объявляет — const int32 StructSize = StructType->GetStructureSize();
618 Объявляет — TArray<uint8> CopyBuf;
619 Вызывает CopyBuf.SetNumUninitialized(StructSize)
620 Вызывает StructType->InitializeStruct(CopyBuf.GetData())
621 Вызывает StructType->CopyScriptStruct(CopyBuf.GetData(), RawData)
622 Вызывает static_cast<FBindableEnum*>(static_cast<void*>(CopyBuf.GetData()))->SetConstantValue(NewValue)
624 Вызывает StructType->ExportText(TextValue, CopyBuf.GetData(), CopyBuf.GetData(), nullptr, 0, nullptr, /*bAllowNativeOverride=*/true)
626 Вызывает StructType->DestroyStruct(CopyBuf.GetData())
627 Возвращает false
```

<a id="sym-339372"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 643 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161702(void* RawData, const int32, const int32)
```

Лямбда AST · строки 643–646

```
642 Захват лямбды — [&ObjClass]
644 Записывает в ObjClass значение static_cast<const FBindableObject*>(RawData)->GetObjectClass()
645 Возвращает false
```

<a id="sym-339373"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 668 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161802()
```

Лямбда AST · строки 668–671

```
667 Захват лямбды — [this]
669 Вызывает PropertyHandle->NotifyPreChange()
670 Вызывает PropertyHandle->NotifyPostChange(EPropertyChangeType::ValueSet)
```

<a id="sym-339374"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 680 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161902(const void* RawData, const int32, const int32)
```

Лямбда AST · строки 680–692

```
679 Захват лямбды — [&CachedFunctionStatus, &CachedFunctionDisplayName, TargetParamType, WeakAsset = CurrentRigVMAsset]
681 Объявляет — const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData);
682 Если (const FUAFPropertyBinding* Binding = Base->GetBinding())
684   Если (Binding->SourceType == EUAFBindingSourceType::Function && !Binding->SourceFunction.IsNone())
686     Записывает в CachedFunctionStatus значение ValidateFunctionBinding( Binding->SourceFunction, TargetParamType, Cast<UUAFRigVMAsset>(WeakAsset.Get()), &CachedFunctionDisplayName)
691 Возвращает false
```

<a id="sym-339375"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 711 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161a02()
```

Лямбда AST · строки 711–713

```
710 Захват лямбды — [HasBinding]
712 Возвращает !HasBinding()
```

<a id="sym-339376"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 727 · function

```
FText UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161b02()
```

Лямбда AST · строки 727–747

```
726 Захват лямбды — [Handle = PropertyHandle]
728 Объявляет — FText Result;
729 Вызывает Handle->EnumerateConstRawData( [&Result](const void* RawData, const int32, const int32) -> bool { const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData); if (const FUAFPropertyBinding* PropertyBinding = Base->GetBinding()) { if (PropertyBinding->SourceType == EUAFBindingSourceType::Function && !PropertyBinding->SourceFunction.IsNone()) { Result = FText::FromName(PropertyBinding->SourceFunction.GetEventName()); } else if (!PropertyBinding->SourceVariable.IsNone()) { Result = FText::FromName(PropertyBinding->SourceVariable.GetName()); } } return false; })
746 Возвращает Result
```

<a id="sym-339377"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161b02::__anon9ab1e3161c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 731 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161b02::__anon9ab1e3161c02(const void* RawData, const int32, const int32)
```

Лямбда AST · строки 731–745

```
730 Захват лямбды — [&Result]
732 Объявляет — const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData);
733 Если (const FUAFPropertyBinding* PropertyBinding = Base->GetBinding())
735   Если (PropertyBinding->SourceType == EUAFBindingSourceType::Function && !PropertyBinding->SourceFunction.IsNone())
737     Записывает в Result значение FText::FromName(PropertyBinding->SourceFunction.GetEventName())
739   Иначе
739     Если (!PropertyBinding->SourceVariable.IsNone())
741       Записывает в Result значение FText::FromName(PropertyBinding->SourceVariable.GetName())
744 Возвращает false
```

<a id="sym-339378"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 759 · function

```
const FSlateBrush * UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161d02()
```

Лямбда AST · строки 759–781

```
758 Захват лямбды — [Handle = PropertyHandle, TargetParamType, CachedFunctionStatus]
760 Объявляет — bool bIsFunctionBinding = false;
761 Вызывает Handle->EnumerateConstRawData( [&bIsFunctionBinding](const void* RawData, const int32, const int32) -> bool { const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData); if (const FUAFPropertyBinding* PropertyBinding = Base->GetBinding()) { bIsFunctionBinding = PropertyBinding->SourceType == EUAFBindingSourceType::Function && !PropertyBinding->SourceFunction.IsNone(); } return false; })
771 Если (bIsFunctionBinding)
773   Если (CachedFunctionStatus != EFunctionBindingStatus::Valid)
775     Возвращает FAppStyle::GetBrush(TEXT("Icons.WarningWithColor"))
777   Возвращает FAppStyle::GetBrush(TEXT("GraphEditor.Function_16x"))
779 Объявляет — FEdGraphPinType PinType = UE::UAF::UncookedOnly::FUtils::GetPinTypeFromParamType(TargetParamType);
780 Возвращает FBlueprintEditorUtils::GetIconFromPin(PinType, true)
```

<a id="sym-339379"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161d02::__anon9ab1e3161e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 763 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161d02::__anon9ab1e3161e02(const void* RawData, const int32, const int32)
```

Лямбда AST · строки 763–770

```
762 Захват лямбды — [&bIsFunctionBinding]
764 Объявляет — const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData);
765 Если (const FUAFPropertyBinding* PropertyBinding = Base->GetBinding())
767   Записывает в bIsFunctionBinding значение PropertyBinding->SourceType == EUAFBindingSourceType::Function && !PropertyBinding->SourceFunction.IsNone()
769 Возвращает false
```

<a id="sym-339380"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 783 · function

```
FSlateColor UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161f02()
```

Лямбда AST · строки 783–801

```
782 Захват лямбды — [Handle = PropertyHandle, TargetParamType, CachedFunctionStatus]
784 Объявляет — bool bIsFunctionBinding = false;
785 Вызывает Handle->EnumerateConstRawData( [&bIsFunctionBinding](const void* RawData, const int32, const int32) -> bool { const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData); if (const FUAFPropertyBinding* PropertyBinding = Base->GetBinding()) { bIsFunctionBinding = PropertyBinding->SourceType == EUAFBindingSourceType::Function && !PropertyBinding->SourceFunction.IsNone(); } return false; })
795 Если (bIsFunctionBinding && CachedFunctionStatus != EFunctionBindingStatus::Valid)
797   Возвращает FLinearColor::Red
799 Объявляет — FEdGraphPinType PinType = UE::UAF::UncookedOnly::FUtils::GetPinTypeFromParamType(TargetParamType);
800 Возвращает GetDefault<UEdGraphSchema_K2>()->GetPinTypeColor(PinType)
```

<a id="sym-339381"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161f02::__anon9ab1e3162002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 787 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3161f02::__anon9ab1e3162002(const void* RawData, const int32, const int32)
```

Лямбда AST · строки 787–794

```
786 Захват лямбды — [&bIsFunctionBinding]
788 Объявляет — const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData);
789 Если (const FUAFPropertyBinding* PropertyBinding = Base->GetBinding())
791   Записывает в bIsFunctionBinding значение PropertyBinding->SourceType == EUAFBindingSourceType::Function && !PropertyBinding->SourceFunction.IsNone()
793 Возвращает false
```

<a id="sym-339382"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 812 · function

```
FText UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162102()
```

Лямбда AST · строки 812–859

```
811 Захват лямбды — [Handle = PropertyHandle, CachedFunctionStatus, CachedFunctionDisplayName]
813 Объявляет — FText Result;
814 Вызывает Handle->EnumerateConstRawData( [&Result, CachedFunctionStatus, CachedFunctionDisplayName](const void* RawData, const int32, const int32) -> bool { const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData); if (const FUAFPropertyBinding* Binding = Base->GetBinding()) { if (Binding->SourceType == EUAFBindingSourceType::Function && !Binding->SourceFunction.IsNone()) { // Use the resolved name from GUID lookup (handles renames). // Fall back to parsing EventName for legacy data without GUID. FString Name; if (!CachedFunctionDisplayName.IsNone()) { Name = CachedFunctionDisplayName.ToString(); } else { Name = Binding->SourceFunction.GetEventName().ToString(); Name.RemoveFromStart(TEXT("__InternalCall_")); } if (CachedFunctionStatus == EFunctionBindingStatus::FunctionNotFound) { Name += TEXT(" (Missing)"); } else if (CachedFunctionStatus == EFunctionBindingStatus::ReturnTypeIncompatible) { Name += TEXT(" (Type Mismatch)"); } Result = FText::FromString(Name); } else if (!Binding->SourceVariable.IsNone()) { FString DisplayName = Binding->SourceVariable.GetName().ToString(); if (Binding->SourceType == EUAFBindingSourceType::SubProperty && Binding->SubPropertyPath.NumSegments() > 0) { DisplayName += TEXT(".") + Binding->SubPropertyPath.ToString(); } Result = FText::FromString(DisplayName); } } return false; })
858 Возвращает Result
```

<a id="sym-339383"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162102::__anon9ab1e3162202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 816 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162102::__anon9ab1e3162202(const void* RawData, const int32, const int32)
```

Лямбда AST · строки 816–857

```
815 Захват лямбды — [&Result, CachedFunctionStatus, CachedFunctionDisplayName]
817 Объявляет — const FBindableValueBase* Base = static_cast<const FBindableValueBase*>(RawData);
818 Если (const FUAFPropertyBinding* Binding = Base->GetBinding())
820   Если (Binding->SourceType == EUAFBindingSourceType::Function && !Binding->SourceFunction.IsNone())
824     Объявляет — FString Name;
825     Если (!CachedFunctionDisplayName.IsNone())
827       Записывает в Name значение CachedFunctionDisplayName.ToString()
829     Иначе
831       Записывает в Name значение Binding->SourceFunction.GetEventName().ToString()
832       Вызывает Name.RemoveFromStart(TEXT("__InternalCall_"))
835     Если (CachedFunctionStatus == EFunctionBindingStatus::FunctionNotFound)
837       Обновляет Name операцией += с TEXT(" (Missing)")
839     Иначе
839       Если (CachedFunctionStatus == EFunctionBindingStatus::ReturnTypeIncompatible)
841         Обновляет Name операцией += с TEXT(" (Type Mismatch)")
843     Записывает в Result значение FText::FromString(Name)
845   Иначе
845     Если (!Binding->SourceVariable.IsNone())
847       Объявляет — FString DisplayName = Binding->SourceVariable.GetName().ToString();
848       Если (Binding->SourceType == EUAFBindingSourceType::SubProperty && Binding->SubPropertyPath.NumSegments() > 0)
851         Обновляет DisplayName операцией += с TEXT(".") + Binding->SubPropertyPath.ToString()
853       Записывает в Result значение FText::FromString(DisplayName)
856 Возвращает false
```

<a id="sym-339384"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 864 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162302()
```

Лямбда AST · строки 864–930

```
863 Захват лямбды — [this, PickerArgs, SetBindingDirect, TargetParamType]
865 Объявляет — TSharedRef<SWidgetSwitcher> Switcher = SNew(SWidgetSwitcher);
868 Операция — Switcher->AddSlot() [ SNew(SVariablePicker).Args(PickerArgs) ]
874 Операция — Switcher->AddSlot() [ SNew(SRigVMFunctionPicker) .CurrentAsset(FAssetData(const_cast<UUAFRigVMAsset*>(CurrentRigVMAsset.Get()))) .AllowNew(false) .AllowClear(false) .ContentOnly(true) .FilterAssets(FilterAssets) .IsContextSensitive(bIsContextSensitive) .OnFilterFunction_Lambda([TargetParamType](const FRigVMGraphFunctionHeader& InHeader) -> bool { return IsFunctionCompatibleWithBindableType(InHeader, TargetParamType); }) .OnRigVMFunctionPicked_Lambda( [Handle = PropertyHandle, SetBindingDirect, WeakAsset = CurrentRigVMAsset] (const FRigVMGraphFunctionHeader& InHeader) { if (!InHeader.IsValid()) { return; } const UUAFRigVMAsset* Asset = WeakAsset.Get(); FUAFPropertyBinding NewBinding; NewBinding.SourceType = EUAFBindingSourceType::Function; NewBinding.SourceFunction = FAnimNextFunctionReference::FromHeader(InHeader, Asset); SetBindingDirect(Handle, NewBinding); }) ]
904 Возвращает SNew(SBox) .WidthOverride(400.f) .HeightOverride(400.f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(4.f) [ SNew(SSegmentedControl<int32>) .Value(0) .OnValueChanged_Lambda([Switcher](int32 Value) { Switcher->SetActiveWidgetIndex(Value); }) + SSegmentedControl<int32>::Slot(0) .Text(LOCTEXT("VariablesTab", "Variables")) + SSegmentedControl<int32>::Slot(1) .Text(LOCTEXT("FunctionsTab", "Functions")) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ Switcher ] ]
```

<a id="sym-339385"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162302::__anon9ab1e3162402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 884 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162302::__anon9ab1e3162402(const FRigVMGraphFunctionHeader& InHeader)
```

Лямбда AST · строки 884–886

```
883 Захват лямбды — [TargetParamType]
885 Возвращает IsFunctionCompatibleWithBindableType(InHeader, TargetParamType)
```

<a id="sym-339386"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162302::__anon9ab1e3162502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 890 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162302::__anon9ab1e3162502(const FRigVMGraphFunctionHeader& InHeader)
```

Лямбда AST · строки 890–901

```
888 Захват лямбды — [Handle = PropertyHandle, SetBindingDirect, WeakAsset = CurrentRigVMAsset]
891 Если (!InHeader.IsValid())
893   Завершает вызов без значения
896 Объявляет — const UUAFRigVMAsset* Asset = WeakAsset.Get();
897 Объявляет — FUAFPropertyBinding NewBinding;
898 Записывает в NewBinding.SourceType значение EUAFBindingSourceType::Function
899 Записывает в NewBinding.SourceFunction значение FAnimNextFunctionReference::FromHeader(InHeader, Asset)
900 Вызывает SetBindingDirect(Handle, NewBinding)
```

<a id="sym-339387"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162302::__anon9ab1e3162602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 916 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162302::__anon9ab1e3162602(int32 Value)
```

Лямбда AST · строки 916–918

```
915 Захват лямбды — [Switcher]
917 Вызывает Switcher->SetActiveWidgetIndex(Value)
```

<a id="sym-339388"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 943 · function

```
EVisibility UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162702()
```

Лямбда AST · строки 943–945

```
942 Захват лямбды — [HasBinding]
944 Возвращает HasBinding() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-339389"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 947 · function

```
FReply UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162802()
```

Лямбда AST · строки 947–950

```
946 Захват лямбды — [Handle = PropertyHandle, ClearBindingDirect]
948 Вызывает ClearBindingDirect(Handle)
949 Возвращает FReply::Handled()
```

<a id="sym-339390"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 962 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162902()
```

Лямбда AST · строки 962–962

```
962 Захват лямбды — [Handle = PropertyHandle, ClearBindingDirect]
962 Вызывает ClearBindingDirect(Handle)
```

<a id="sym-339391"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 963 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader::__anon9ab1e3162a02()
```

Лямбда AST · строки 963–963

```
963 Захват лямбды — [HasBinding]
963 Возвращает HasBinding()
```

<a id="sym-339392"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 969 · function

```
void UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 969–1030

```
975 Если (bIsBindableStruct && ResolvedStructClass && ConstantValueHandle.IsValid())
978   Объявляет — auto HasBinding = [Handle = PropertyHandle]() -> bool { bool bResult = false; Handle->EnumerateConstRawData([&bResult](const void* RawData, const int32, const int32) -> bool { bResult = static_cast<const FBindableValueBase*>(RawData)->HasBinding(); return false; }); return bResult; };
989   Объявляет — TSharedRef<FInstancedStructProvider> StructProvider = MakeShared<FInstancedStructProvider>(ConstantValueHandle);
991   Вызывает ConstantValueHandle->RemoveChildren()
992   Объявляет — TArray<TSharedPtr<IPropertyHandle>> ChildProperties = ConstantValueHandle->AddChildStructure(StructProvider);
993   Перебор — for (const TSharedPtr<IPropertyHandle>& ChildHandle : ChildProperties)
995     Если (ChildHandle.IsValid())
997       Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef()) .IsEnabled(TAttribute<bool>::CreateLambda([HasBinding]() { return !HasBinding(); }))
1002 Иначе
1002   Если (bIsBindableTransform && ConstantValueHandle.IsValid())
1004     Объявляет — auto HasBinding = [Handle = PropertyHandle]() -> bool { bool bResult = false; Handle->EnumerateConstRawData([&bResult](const void* RawData, const int32, const int32) -> bool { bResult = static_cast<const FBindableValueBase*>(RawData)->HasBinding(); return false; }); return bResult; };
1017     Объявляет — uint32 NumChildren = 0;
1018     Вызывает ConstantValueHandle->GetNumChildren(NumChildren)
1019     Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
1021       Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = ConstantValueHandle->GetChildHandle(ChildIndex);
1022       Если (ChildHandle.IsValid())
1024         Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef()) .IsEnabled(TAttribute<bool>::CreateLambda([HasBinding]() { return !HasBinding(); }))
```

<a id="sym-339393"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren::__anon9ab1e3162b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 979 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren::__anon9ab1e3162b02()
```

Лямбда AST · строки 979–987

```
978 Захват лямбды — [Handle = PropertyHandle]
980 Объявляет — bool bResult = false;
981 Вызывает Handle->EnumerateConstRawData([&bResult](const void* RawData, const int32, const int32) -> bool { bResult = static_cast<const FBindableValueBase*>(RawData)->HasBinding(); return false; })
986 Возвращает bResult
```

<a id="sym-339394"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren::__anon9ab1e3162b02::__anon9ab1e3162c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 982 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren::__anon9ab1e3162b02::__anon9ab1e3162c02(const void* RawData, const int32, const int32)
```

Лямбда AST · строки 982–985

```
981 Захват лямбды — [&bResult]
983 Записывает в bResult значение static_cast<const FBindableValueBase*>(RawData)->HasBinding()
984 Возвращает false
```

<a id="sym-339395"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren::__anon9ab1e3162d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 998 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren::__anon9ab1e3162d02()
```

Лямбда AST · строки 998–998

```
998 Захват лямбды — [HasBinding]
998 Возвращает !HasBinding()
```

<a id="sym-339396"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren::__anon9ab1e3162e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 1005 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren::__anon9ab1e3162e02()
```

Лямбда AST · строки 1005–1013

```
1004 Захват лямбды — [Handle = PropertyHandle]
1006 Объявляет — bool bResult = false;
1007 Вызывает Handle->EnumerateConstRawData([&bResult](const void* RawData, const int32, const int32) -> bool { bResult = static_cast<const FBindableValueBase*>(RawData)->HasBinding(); return false; })
1012 Возвращает bResult
```

<a id="sym-339397"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren::__anon9ab1e3162e02::__anon9ab1e3162f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 1008 · function

```
bool UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren::__anon9ab1e3162e02::__anon9ab1e3162f02(const void* RawData, const int32, const int32)
```

Лямбда AST · строки 1008–1011

```
1007 Захват лямбды — [&bResult]
1009 Записывает в bResult значение static_cast<const FBindableValueBase*>(RawData)->HasBinding()
1010 Возвращает false
```

<a id="sym-339398"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren::__anon9ab1e3163002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.cpp, строка 1025 · function

```
UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren::__anon9ab1e3163002()
```

Лямбда AST · строки 1025–1025

```
1025 Захват лямбды — [HasBinding]
1025 Возвращает !HasBinding()
```

<a id="sym-339399"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.h, строка 25 · prototype

```
void UE::UAF::Editor::FBindableValueCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0340.md#sym-339353)

<a id="sym-339400"></a>

## UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/BindableValue/UAFBindableValueCustomization.h, строка 30 · prototype

```
void UE::UAF::Editor::FBindableValueCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0340.md#sym-339392)

<a id="sym-339401"></a>

## UAnimNextAssetFindReplaceVariables::GetFindResultStringFromAssetData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 27 · function

```
FString UAnimNextAssetFindReplaceVariables::GetFindResultStringFromAssetData(const FAssetData & InAssetData) const
```

AST · строки 27–58

```
29 Объявляет — FAnimNextAssetRegistryExports AnimNextExports;
30 Вызывает UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeForAsset<FAnimNextVariableReferenceData>(InAssetData, AnimNextExports)
32 Объявляет — TArray<FString> ReferenceNames;
34 Перебор — for (const FAnimNextExport& Export : AnimNextExports.Exports)
36   Если (SearchReference.GetName() == Export.Identifier)
38     Если (const FAnimNextVariableReferenceData* ReferenceData = Export.Data.GetPtr<FAnimNextVariableReferenceData>())
40       Вызывает ReferenceNames.Add(ReferenceData->PinPath)
45 Объявляет — TStringBuilder<512> Builder;
46 Если (ReferenceNames.Num() > 0)
48   Цикл — for(int32 NameIndex = 0; NameIndex < ReferenceNames.Num(); ++NameIndex)
50     Вызывает Builder.Append(ReferenceNames[NameIndex])
51     Если (NameIndex != ReferenceNames.Num() - 1)
53       Вызывает Builder.Append(TEXT(", "))
57 Возвращает FString(Builder.ToString())
```

<a id="sym-339402"></a>

## UAnimNextAssetFindReplaceVariables::GetSupportedAssetTypes

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 60 · function

```
TConstArrayView<UClass * > UAnimNextAssetFindReplaceVariables::GetSupportedAssetTypes() const
```

AST · строки 60–64

```
62 Объявляет — static UClass* Types[] = { UUAFRigVMAsset::StaticClass() };
63 Возвращает Types
```

<a id="sym-339403"></a>

## UAnimNextAssetFindReplaceVariables::ShouldFilterOutAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 66 · function

```
bool UAnimNextAssetFindReplaceVariables::ShouldFilterOutAsset(const FAssetData & InAssetData,bool & bOutIsOldAsset) const
```

AST · строки 66–106

```
68 Объявляет — TSharedPtr<UE::Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin();
69 Если (SharedWorkspaceEditor.IsValid())
71   Если (CurrentSearchScope == ESearchScope::Asset)
73     Если (const UObject* FocusedObject = SharedWorkspaceEditor->GetFocusedWorkspaceDocument().Object)
75       Если (InAssetData.GetSoftObjectPath() != FSoftObjectPath(FocusedObject->GetTypedOuter<UUAFRigVMAsset>()))
77         Возвращает true
81   Иначе
81     Если (CurrentSearchScope == ESearchScope::Workspace)
83       Объявляет — TArray<FAssetData> Assets;
84       Объявляет — constexpr bool bIncludeAssetReferences = true;
85       Вызывает SharedWorkspaceEditor->GetAssets(Assets, bIncludeAssetReferences)
87       Если (!Assets.Contains(InAssetData))
89         Возвращает true
94 Объявляет — FAnimNextAssetRegistryExports AnimNextExports;
95 Вызывает UE::UAF::UncookedOnly::FUtils::GetExportsOfTypeForAsset<FAnimNextVariableReferenceData>(InAssetData, AnimNextExports)
97 Перебор — for (const FAnimNextExport& Export : AnimNextExports.Exports)
99   Если (SearchReference.GetName() == Export.Identifier)
101     Возвращает false
105 Возвращает true
```

<a id="sym-339404"></a>

## UAnimNextAssetFindReplaceVariables::ReplaceInAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 108 · function

```
void UAnimNextAssetFindReplaceVariables::ReplaceInAsset(const FAssetData & InAssetData) const
```

AST · строки 108–117

```
110 Если (UUAFRigVMAsset* RigVMAsset = Cast<UUAFRigVMAsset>(InAssetData.GetAsset()))
112   Если (UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(RigVMAsset))
114     Вызывает UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferences(EditorData, SearchReference, ReplaceReference)
```

<a id="sym-339405"></a>

## UAnimNextAssetFindReplaceVariables::RemoveInAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 119 · function

```
void UAnimNextAssetFindReplaceVariables::RemoveInAsset(const FAssetData & InAssetData) const
```

AST · строки 119–129

```
121 Если (UUAFRigVMAsset* RigVMAsset = Cast<UUAFRigVMAsset>(InAssetData.GetAsset()))
123   Если (UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(RigVMAsset))
126     Вызывает UE::UAF::UncookedOnly::FUtils::ReplaceVariableReferences(EditorData, SearchReference, FAnimNextSoftVariableReference())
```

<a id="sym-339406"></a>

## UAnimNextAssetFindReplaceVariables::CanCurrentlyReplace

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 131 · function

```
bool UAnimNextAssetFindReplaceVariables::CanCurrentlyReplace() const
```

AST · строки 131–139

```
133 Если (!SearchReference.IsNone() && !ReplaceReference.IsNone())
135   Возвращает true
138 Возвращает false
```

<a id="sym-339407"></a>

## UAnimNextAssetFindReplaceVariables::ExtendToolbar

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 141 · function

```
void UAnimNextAssetFindReplaceVariables::ExtendToolbar(FToolMenuSection & InSection)
```

AST · строки 141–188

```
143 Вызывает InSection.AddSubMenu ( "SearchScopeSubMenu", LOCTEXT("SearchScopeLabel", "Search Scope"), LOCTEXT("SearchScopeTooltip", "Select scope to perform the search"), FNewToolMenuDelegate::CreateLambda( [this](UToolMenu* InSubmenu) { if (UEnum* ScopeEnum = FindObject<UEnum>(nullptr, TEXT("/Script/UAFEditor.ESearchScope"))) { for (int32 Index = 0; Index < ScopeEnum->NumEnums(); ++Index) { const uint64 Value = ScopeEnum->GetValueByIndex(Index); ESearchScope TypedValue = static_cast<ESearchScope>(Value); if (Value != ScopeEnum->GetMaxEnumValue()) { InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry ( ScopeEnum->GetNameByIndex(Index), ScopeEnum->GetDisplayNameTextByIndex(Index), ScopeEnum->GetToolTipTextByIndex(Index), GetIconFromSearchScope(TypedValue), FUIAction ( FExecuteAction::CreateUObject(this, &UAnimNextAssetFindReplaceVariables::SetSearchScope, TypedValue), FCanExecuteAction::CreateUObject(this, &UAnimNextAssetFindReplaceVariables::IsSearchScopeEnable, TypedValue), FGetActionCheckState::CreateUObject(this, &UAnimNextAssetFindReplaceVariables::IsCurrentSearchScope, TypedValue) ), EUserInterfaceActionType::RadioButton )); } } } }), true, TAttribute<FSlateIcon>::CreateLambda( [this]() -> FSlateIcon { return GetIconFromSearchScope(CurrentSearchScope); } ), true )
```

<a id="sym-339408"></a>

## UAnimNextAssetFindReplaceVariables::ExtendToolbar::__anon6cf571e80102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 150 · function

```
UAnimNextAssetFindReplaceVariables::ExtendToolbar::__anon6cf571e80102(UToolMenu* InSubmenu)
```

Лямбда AST · строки 150–178

```
149 Захват лямбды — [this]
152 Если (UEnum* ScopeEnum = FindObject<UEnum>(nullptr, TEXT("/Script/UAFEditor.ESearchScope")))
154   Цикл — for (int32 Index = 0; Index < ScopeEnum->NumEnums(); ++Index)
156     Объявляет — const uint64 Value = ScopeEnum->GetValueByIndex(Index);
157     Объявляет — ESearchScope TypedValue = static_cast<ESearchScope>(Value);
158     Если (Value != ScopeEnum->GetMaxEnumValue())
160       Вызывает InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntry ( ScopeEnum->GetNameByIndex(Index), ScopeEnum->GetDisplayNameTextByIndex(Index), ScopeEnum->GetToolTipTextByIndex(Index), GetIconFromSearchScope(TypedValue), FUIAction ( FExecuteAction::CreateUObject(this, &UAnimNextAssetFindReplaceVariables::SetSearchScope, TypedValue), FCanExecuteAction::CreateUObject(this, &UAnimNextAssetFindReplaceVariables::IsSearchScopeEnable, TypedValue), FGetActionCheckState::CreateUObject(this, &UAnimNextAssetFindReplaceVariables::IsCurrentSearchScope, TypedValue) ), EUserInterfaceActionType::RadioButton ))
```

<a id="sym-339409"></a>

## UAnimNextAssetFindReplaceVariables::ExtendToolbar::__anon6cf571e80202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 182 · function

```
FSlateIcon UAnimNextAssetFindReplaceVariables::ExtendToolbar::__anon6cf571e80202()
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [this]
183 Возвращает GetIconFromSearchScope(CurrentSearchScope)
```

<a id="sym-339410"></a>

## UAnimNextAssetFindReplaceVariables::SetWorkspaceEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 190 · function

```
void UAnimNextAssetFindReplaceVariables::SetWorkspaceEditor(TSharedRef<UE::Workspace::IWorkspaceEditor> InWorkspaceEditor)
```

AST · строки 190–195

```
192 Вызывает InWorkspaceEditor->OnFocusedDocumentChanged().AddUObject(this, &UAnimNextAssetFindReplaceVariables::OnWorkspaceDocumentChanged)
193 Записывает в WeakWorkspaceEditor значение InWorkspaceEditor
```

<a id="sym-339411"></a>

## UAnimNextAssetFindReplaceVariables::SetSearchScope

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 197 · function

```
void UAnimNextAssetFindReplaceVariables::SetSearchScope(ESearchScope InSearchScope)
```

AST · строки 197–201

```
199 Записывает в CurrentSearchScope значение InSearchScope
200 Вызывает RequestRefreshSearchResults()
```

<a id="sym-339412"></a>

## UAnimNextAssetFindReplaceVariables::IsSearchScopeEnable

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 203 · function

```
bool UAnimNextAssetFindReplaceVariables::IsSearchScopeEnable(ESearchScope InSearchScope) const
```

AST · строки 203–211

```
205 Если (InSearchScope == ESearchScope::Workspace || InSearchScope == ESearchScope::Asset)
207   Возвращает WeakWorkspaceEditor.IsValid()
210 Возвращает true
```

<a id="sym-339413"></a>

## UAnimNextAssetFindReplaceVariables::IsCurrentSearchScope

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 213 · function

```
ECheckBoxState UAnimNextAssetFindReplaceVariables::IsCurrentSearchScope(ESearchScope InSearchScope) const
```

AST · строки 213–216

```
215 Возвращает CurrentSearchScope == InSearchScope ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-339414"></a>

## UAnimNextAssetFindReplaceVariables::OnWorkspaceDocumentChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 218 · function

```
void UAnimNextAssetFindReplaceVariables::OnWorkspaceDocumentChanged(const UE::Workspace::FWorkspaceDocument & InDocument)
```

AST · строки 218–224

```
220 Если (CurrentSearchScope == ESearchScope::Asset)
222   Вызывает RequestRefreshSearchResults()
```

<a id="sym-339415"></a>

## UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 226 · function

```
FSlateIcon UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope InSearchScope)
```

AST · строки 226–242

```
228 Если (InSearchScope == ESearchScope::Global)
230   Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "EditorViewport.RelativeCoordinateSystem_World")
232 Иначе
232   Если (InSearchScope == ESearchScope::Workspace)
234     Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "LevelEditor.Tabs.Outliner")
236   Иначе
236     Если (InSearchScope == ESearchScope::Asset)
238       Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.Default")
241 Возвращает FSlateIcon()
```

<a id="sym-339416"></a>

## UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 244 · function

```
TSharedRef<SWidget> UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget()
```

AST · строки 244–415

```
246 Объявляет — using namespace UE::UAF::Editor;
249 Объявляет — auto VariableScopeFilter = FOnFilterVariable::CreateLambda([this](const FAnimNextSoftVariableReference& InVariableReference) { // Filter variable picker to correct scope bool bShouldFilterAsset = false; TSharedPtr<UE::Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin(); if (SharedWorkspaceEditor.IsValid()) { // Include everything within the export chain of the currently opened asset if (CurrentSearchScope == ESearchScope::Asset) { const UE::Workspace::FWorkspaceDocument& Document = SharedWorkspaceEditor->GetFocusedWorkspaceDocument(); TArray<const UUAFRigVMAsset*> AssetsInExportChain; Document.Export.GetAssetsOfType<const UUAFRigVMAsset>(AssetsInExportChain, true); auto ProcessAsset = [&AssetsInExportChain](const UUAFRigVMAsset* InAsset) { if (InAsset) { const UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<const UUAFRigVMAssetEditorData,const UUAFRigVMAsset>(InAsset); EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([&AssetsInExportChain](const UUAFSharedVariablesEntry* VariablesEntry) { // [TODO] struct, currently doesn't have any exports so cannot filter against them if (VariablesEntry->GetAsset()) { AssetsInExportChain.AddUnique(VariablesEntry->GetAsset()); } return true; }); } }; for (int32 AssetIndex = 0; AssetIndex < AssetsInExportChain.Num(); ++AssetIndex) { const UUAFRigVMAsset* Asset = AssetsInExportChain[AssetIndex]; // This can append to AssetsInExportChain array so it handles recursive shared variable references ProcessAsset(Asset); } // GetAssetsOfType force loads the assets, so if the variable owner is part of the export chain it would have been loaded const UObject* VariableOwner = InVariableReference.GetSoftObjectPath().ResolveObject(); bShouldFilterAsset = !VariableOwner || !AssetsInExportChain.Contains(VariableOwner); } else if (CurrentSearchScope == ESearchScope::Workspace) { TArray<FAssetData> Assets; SharedWorkspaceEditor->GetAssets(Assets); if (!Assets.ContainsByPredicate([ObjectPath = InVariableReference.GetSoftObjectPath()](const FAssetData& AssetData) { return AssetData.GetSoftObjectPath() == ObjectPath; })) { bShouldFilterAsset = true; } } } return (SearchReference != InVariableReference && !bShouldFilterAsset) ? EFilterVariableResult::Include : EFilterVariableResult::Exclude; });
311 Объявляет — FVariablePickerArgs SearchArgs;
312 Записывает в SearchArgs.OnVariablePicked значение FOnVariablePicked::CreateLambda([this](const FAnimNextSoftVariableReference& InVariableReference, const FAnimNextParamType& InType) { SearchReference = InVariableReference; SearchType = InType; RequestRefreshSearchResults(); })
320 Записывает в SearchArgs.OnFilterVariable значение VariableScopeFilter
323 Записывает в SearchArgs.FlagInclusionFilter значение EAnimNextExportedVariableFlags::Declared
325 Записывает в SearchVariableComboBox значение SNew(SVariablePickerCombo) .PickerArgs(SearchArgs) .OnGetVariableReference_Lambda([this]() { return SearchReference; }) .OnGetVariableType_Lambda([this]() { return SearchType; })
338 Объявляет — FVariablePickerArgs ReplaceArgs;
339 Записывает в ReplaceArgs.FlagInclusionFilter значение EAnimNextExportedVariableFlags::Declared
340 Записывает в ReplaceArgs.OnVariablePicked значение FOnVariablePicked::CreateLambda([this](const FAnimNextSoftVariableReference& InVariableReference, const FAnimNextParamType& InType) { ReplaceReference = InVariableReference; })
344 Записывает в ReplaceArgs.OnFilterVariable значение VariableScopeFilter
345 Записывает в ReplaceArgs.OnFilterVariableType значение FOnFilterVariableType::CreateLambda([this](const FAnimNextParamType& InParamType)-> EFilterVariableResult { if(SearchType.IsValid()) { // [TODO] IsCompatible or IsCompatibleWithDataLoss (e.g. UScriptStruct float entry to double RigVM entry fails IsCompatible) if(!UE::UAF::FParamUtils::GetCompatibility(SearchType, InParamType).IsCompatibleWithDataLoss()) { return EFilterVariableResult::Exclude; } } if(InParamType.IsValid()) { const FRigVMTemplateArgumentType RigVMType = InParamType.ToRigVMTemplateArgument(); if(!RigVMType.IsValid() || FRigVMRegistry::Get().GetTypeIndex(RigVMType) == INDEX_NONE) { return EFilterVariableResult::Exclude; } } return EFilterVariableResult::Include; })
367 Записывает в ReplaceVariableComboBox значение SNew(SVariablePickerCombo) .PickerArgs(ReplaceArgs) .OnGetVariableReference_Lambda([this]() { return ReplaceReference; }) .OnGetVariableType_Lambda([this]() { return SearchType; })
379 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .Padding(6.0f, 0.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.15f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("SearchVariableLabel", "Search Variable:")) ] +SHorizontalBox::Slot() .FillWidth(0.85f) .Padding(6.0f, 0.0f) [ SearchVariableComboBox.ToSharedRef() ] ] +SVerticalBox::Slot() .Padding(6.0f, 2.f) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .FillWidth(0.15f) .VAlign(VAlign_Center) [ SNew(STextBlock).Text(LOCTEXT("ReplaceVariableLabel", "Replace Variable:")) ] +SHorizontalBox::Slot() .FillWidth(0.85f) .Padding(6.0f, 0.0f) [ ReplaceVariableComboBox.ToSharedRef() ] ]
```

<a id="sym-339417"></a>

## UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 250 · function

```
UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80302(const FAnimNextSoftVariableReference& InVariableReference)
```

Лямбда AST · строки 250–308

```
249 Захват лямбды — [this]
252 Объявляет — bool bShouldFilterAsset = false;
253 Объявляет — TSharedPtr<UE::Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin();
254 Если (SharedWorkspaceEditor.IsValid())
257   Если (CurrentSearchScope == ESearchScope::Asset)
259     Объявляет — const UE::Workspace::FWorkspaceDocument& Document = SharedWorkspaceEditor->GetFocusedWorkspaceDocument();
261     Объявляет — TArray<const UUAFRigVMAsset*> AssetsInExportChain;
262     Вызывает Document.Export.GetAssetsOfType<const UUAFRigVMAsset>(AssetsInExportChain, true)
264     Объявляет — auto ProcessAsset = [&AssetsInExportChain](const UUAFRigVMAsset* InAsset) { if (InAsset) { const UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<const UUAFRigVMAssetEditorData,const UUAFRigVMAsset>(InAsset); EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([&AssetsInExportChain](const UUAFSharedVariablesEntry* VariablesEntry) { // [TODO] struct, currently doesn't have any exports so cannot filter against them if (VariablesEntry->GetAsset()) { AssetsInExportChain.AddUnique(VariablesEntry->GetAsset()); } return true; }); } };
282     Цикл — for (int32 AssetIndex = 0; AssetIndex < AssetsInExportChain.Num(); ++AssetIndex)
284       Объявляет — const UUAFRigVMAsset* Asset = AssetsInExportChain[AssetIndex];
286       Вызывает ProcessAsset(Asset)
290     Объявляет — const UObject* VariableOwner = InVariableReference.GetSoftObjectPath().ResolveObject();
291     Записывает в bShouldFilterAsset значение !VariableOwner || !AssetsInExportChain.Contains(VariableOwner)
293   Иначе
293     Если (CurrentSearchScope == ESearchScope::Workspace)
295       Объявляет — TArray<FAssetData> Assets;
296       Вызывает SharedWorkspaceEditor->GetAssets(Assets)
298       Если (!Assets.ContainsByPredicate([ObjectPath = InVariableReference.GetSoftObjectPath()](const FAssetData& AssetData) { return AssetData.GetSoftObjectPath() == ObjectPath; }))
303         Записывает в bShouldFilterAsset значение true
307 Возвращает (SearchReference != InVariableReference && !bShouldFilterAsset) ? EFilterVariableResult::Include : EFilterVariableResult::Exclude
```

<a id="sym-339418"></a>

## UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80302::__anon6cf571e80402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 265 · function

```
UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80302::__anon6cf571e80402(const UUAFRigVMAsset* InAsset)
```

Лямбда AST · строки 265–280

```
264 Захват лямбды — [&AssetsInExportChain]
266 Если (InAsset)
268   Объявляет — const UUAFRigVMAssetEditorData* EditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<const UUAFRigVMAssetEditorData,const UUAFRigVMAsset>(InAsset);
269   Вызывает EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([&AssetsInExportChain](const UUAFSharedVariablesEntry* VariablesEntry) { // [TODO] struct, currently doesn't have any exports so cannot filter against them if (VariablesEntry->GetAsset()) { AssetsInExportChain.AddUnique(VariablesEntry->GetAsset()); } return true; })
```

<a id="sym-339419"></a>

## UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80302::__anon6cf571e80402::__anon6cf571e80502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 270 · function

```
UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80302::__anon6cf571e80402::__anon6cf571e80502(const UUAFSharedVariablesEntry* VariablesEntry)
```

Лямбда AST · строки 270–278

```
269 Захват лямбды — [&AssetsInExportChain]
272 Если (VariablesEntry->GetAsset())
274   Вызывает AssetsInExportChain.AddUnique(VariablesEntry->GetAsset())
277 Возвращает true
```

<a id="sym-339420"></a>

## UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80302::__anon6cf571e80602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 299 · function

```
UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80302::__anon6cf571e80602(const FAssetData& AssetData)
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — [ObjectPath = InVariableReference.GetSoftObjectPath()]
300 Возвращает AssetData.GetSoftObjectPath() == ObjectPath
```

<a id="sym-339421"></a>

## UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 313 · function

```
UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80702(const FAnimNextSoftVariableReference& InVariableReference, const FAnimNextParamType& InType)
```

Лямбда AST · строки 313–318

```
312 Захват лямбды — [this]
314 Записывает в SearchReference значение InVariableReference
315 Записывает в SearchType значение InType
317 Вызывает RequestRefreshSearchResults()
```

<a id="sym-339422"></a>

## UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 328 · function

```
UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80802()
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [this]
329 Возвращает SearchReference
```

<a id="sym-339423"></a>

## UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 332 · function

```
UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80902()
```

Лямбда AST · строки 332–334

```
331 Захват лямбды — [this]
333 Возвращает SearchType
```

<a id="sym-339424"></a>

## UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 341 · function

```
UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80a02(const FAnimNextSoftVariableReference& InVariableReference, const FAnimNextParamType& InType)
```

Лямбда AST · строки 341–343

```
340 Захват лямбды — [this]
342 Записывает в ReplaceReference значение InVariableReference
```

<a id="sym-339425"></a>

## UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 346 · function

```
EFilterVariableResult UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80b02(const FAnimNextParamType& InParamType)
```

Лямбда AST · строки 346–366

```
345 Захват лямбды — [this]
347 Если (SearchType.IsValid())
350   Если (!UE::UAF::FParamUtils::GetCompatibility(SearchType, InParamType).IsCompatibleWithDataLoss())
352     Возвращает EFilterVariableResult::Exclude
356 Если (InParamType.IsValid())
358   Объявляет — const FRigVMTemplateArgumentType RigVMType = InParamType.ToRigVMTemplateArgument();
359   Если (!RigVMType.IsValid() || FRigVMRegistry::Get().GetTypeIndex(RigVMType) == INDEX_NONE)
361     Возвращает EFilterVariableResult::Exclude
365 Возвращает EFilterVariableResult::Include
```

<a id="sym-339426"></a>

## UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 370 · function

```
UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80c02()
```

Лямбда AST · строки 370–372

```
369 Захват лямбды — [this]
371 Возвращает ReplaceReference
```

<a id="sym-339427"></a>

## UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 374 · function

```
UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget::__anon6cf571e80d02()
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — [this]
375 Возвращает SearchType
```

<a id="sym-339428"></a>

## UAnimNextAssetFindReplaceVariables::SetFindReferenceFromEntry

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 417 · function

```
void UAnimNextAssetFindReplaceVariables::SetFindReferenceFromEntry(const UAnimNextVariableEntry * InVariableEntry)
```

AST · строки 417–423

```
419 Записывает в SearchReference значение FAnimNextSoftVariableReference::FromName(InVariableEntry->GetVariableName(), InVariableEntry->GetTypedOuter<UUAFRigVMAsset>())
419 Операция — ;
420 Записывает в SearchType значение InVariableEntry->GetType()
422 Вызывает RequestRefreshSearchResults()
```

<a id="sym-339429"></a>

## UAnimNextAssetFindReplaceVariables::SetFindReference

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.cpp, строка 425 · function

```
void UAnimNextAssetFindReplaceVariables::SetFindReference(const FAnimNextSoftVariableReference & InVariableReference,const FAnimNextParamType & InVariableType)
```

AST · строки 425–431

```
427 Записывает в SearchReference значение InVariableReference
428 Записывает в SearchType значение InVariableType
430 Вызывает RequestRefreshSearchResults()
```

<a id="sym-339430"></a>

## UAnimNextAssetFindReplaceVariables::UAnimNextAssetFindReplaceVariables

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 40 · prototype

```
UAnimNextAssetFindReplaceVariables::UAnimNextAssetFindReplaceVariables()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339431"></a>

## UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 42 · prototype

```
FSlateIcon UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope InSearchScope)
```

[Разбор связанной реализации](symbols-0340.md#sym-339415)

<a id="sym-339432"></a>

## UAnimNextAssetFindReplaceVariables::GetFindResultStringFromAssetData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 45 · prototype

```
FString UAnimNextAssetFindReplaceVariables::GetFindResultStringFromAssetData(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339401)

Комментарий исходника

```
Begin UAnimAssetFindReplaceProcessor interface
```

<a id="sym-339433"></a>

## UAnimNextAssetFindReplaceVariables::GetSupportedAssetTypes

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 46 · prototype

```
TConstArrayView<UClass * > UAnimNextAssetFindReplaceVariables::GetSupportedAssetTypes() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339402)

<a id="sym-339434"></a>

## UAnimNextAssetFindReplaceVariables::ShouldFilterOutAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 47 · prototype

```
bool UAnimNextAssetFindReplaceVariables::ShouldFilterOutAsset(const FAssetData & InAssetData,bool & bOutIsOldAsset) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339403)

<a id="sym-339435"></a>

## UAnimNextAssetFindReplaceVariables::ReplaceInAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 48 · prototype

```
void UAnimNextAssetFindReplaceVariables::ReplaceInAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339404)

<a id="sym-339436"></a>

## UAnimNextAssetFindReplaceVariables::RemoveInAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 49 · prototype

```
void UAnimNextAssetFindReplaceVariables::RemoveInAsset(const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339405)

<a id="sym-339437"></a>

## UAnimNextAssetFindReplaceVariables::CanCurrentlyReplace

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 50 · prototype

```
bool UAnimNextAssetFindReplaceVariables::CanCurrentlyReplace() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339406)

<a id="sym-339438"></a>

## UAnimNextAssetFindReplaceVariables::CanCurrentlyRemove

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 51 · function

```
bool UAnimNextAssetFindReplaceVariables::CanCurrentlyRemove() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 51–51

```
51 Возвращает true
```

<a id="sym-339439"></a>

## UAnimNextAssetFindReplaceVariables::ExtendToolbar

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 52 · prototype

```
void UAnimNextAssetFindReplaceVariables::ExtendToolbar(FToolMenuSection & InSection)
```

[Разбор связанной реализации](symbols-0340.md#sym-339407)

<a id="sym-339440"></a>

## UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 53 · prototype

```
TSharedRef<SWidget> UAnimNextAssetFindReplaceVariables::MakeFindReplaceWidget()
```

[Разбор связанной реализации](symbols-0340.md#sym-339416)

<a id="sym-339441"></a>

## UAnimNextAssetFindReplaceVariables::SupportsMode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 54 · function

```
bool UAnimNextAssetFindReplaceVariables::SupportsMode(EAnimAssetFindReplaceMode InMode) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 54–54

```
54 Возвращает true
```

<a id="sym-339442"></a>

## UAnimNextAssetFindReplaceVariables::SetFindReferenceFromEntry

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 57 · prototype

```
void UAnimNextAssetFindReplaceVariables::SetFindReferenceFromEntry(const UAnimNextVariableEntry * InVariableEntry)
```

[Разбор связанной реализации](symbols-0340.md#sym-339428)

<a id="sym-339443"></a>

## UAnimNextAssetFindReplaceVariables::SetFindReference

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 58 · prototype

```
void UAnimNextAssetFindReplaceVariables::SetFindReference(const FAnimNextSoftVariableReference & InVariableReference,const FAnimNextParamType & InVariableType)
```

[Разбор связанной реализации](symbols-0340.md#sym-339429)

<a id="sym-339444"></a>

## UAnimNextAssetFindReplaceVariables::SetSearchScope

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 59 · prototype

```
void UAnimNextAssetFindReplaceVariables::SetSearchScope(ESearchScope InSearchScope)
```

[Разбор связанной реализации](symbols-0340.md#sym-339411)

<a id="sym-339445"></a>

## UAnimNextAssetFindReplaceVariables::SetWorkspaceEditor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 60 · prototype

```
void UAnimNextAssetFindReplaceVariables::SetWorkspaceEditor(TSharedRef<UE::Workspace::IWorkspaceEditor> InWorkspaceEditor)
```

[Разбор связанной реализации](symbols-0340.md#sym-339410)

<a id="sym-339446"></a>

## UAnimNextAssetFindReplaceVariables::IsSearchScopeEnable

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 62 · prototype

```
bool UAnimNextAssetFindReplaceVariables::IsSearchScopeEnable(ESearchScope InSearchScope) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339412)

<a id="sym-339447"></a>

## UAnimNextAssetFindReplaceVariables::IsCurrentSearchScope

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 63 · prototype

```
ECheckBoxState UAnimNextAssetFindReplaceVariables::IsCurrentSearchScope(ESearchScope InSearchScope) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339413)

<a id="sym-339448"></a>

## UAnimNextAssetFindReplaceVariables::OnWorkspaceDocumentChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextAssetFindReplaceVariables.h, строка 64 · prototype

```
void UAnimNextAssetFindReplaceVariables::OnWorkspaceDocumentChanged(const UE::Workspace::FWorkspaceDocument & InDocument)
```

[Разбор связанной реализации](symbols-0340.md#sym-339414)

<a id="sym-339449"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::HandleDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.cpp, строка 23 · function

```
bool UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::HandleDoubleClick(const FToolMenuContext & ToolMenuContext) const
```

AST · строки 23–40

```
25 Объявляет — const UWorkspaceItemMenuContext* WorkspaceItemContext = ToolMenuContext.FindContext<UWorkspaceItemMenuContext>();
26 Объявляет — const UAssetEditorToolkitMenuContext* AssetEditorContext = ToolMenuContext.FindContext<UAssetEditorToolkitMenuContext>();
27 Если (WorkspaceItemContext && AssetEditorContext)
29   Если (const TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = StaticCastSharedPtr<UE::Workspace::IWorkspaceEditor>(AssetEditorContext->Toolkit.Pin()))
31     Если (WorkspaceItemContext->SelectedExports.Num() > 0)
33       Вызывает WorkspaceEditor->OpenExports({ WorkspaceItemContext->SelectedExports[0].GetResolvedExport() })
34       Возвращает true
39 Возвращает false
```

<a id="sym-339450"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::CanDelete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.cpp, строка 42 · function

```
bool UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::CanDelete(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 42–58

```
44 Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
45 Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextCollapseGraphOutlinerData::StaticStruct())
47   Объявляет — const FAnimNextCollapseGraphOutlinerData& CollapseGraphData = Export.GetData().Get<FAnimNextCollapseGraphOutlinerData>();
48   Если (CollapseGraphData.SoftEditorObject.IsValid())
50     Объявляет — URigVMEdGraph* EdGraph = CollapseGraphData.SoftEditorObject.Get();
51     Если (EdGraph->bAllowDeletion)
53       Возвращает true
57 Возвращает false
```

<a id="sym-339451"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::Delete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.cpp, строка 60 · function

```
void UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::Delete(TConstArrayView<FWorkspaceOutlinerItemExport> Exports) const
```

AST · строки 60–93

```
62 Объявляет — TMap<UUAFRigVMAssetEditorData*, TArray<UUAFRigVMAssetEntry*>> EntriesToDelete;
63 Перебор — for (const FWorkspaceOutlinerItemExport& Export : Exports)
65   Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
66   Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextCollapseGraphOutlinerData::StaticStruct())
68     Объявляет — const FAnimNextCollapseGraphOutlinerData& CollapseGraphData = Export.GetData().Get<FAnimNextCollapseGraphOutlinerData>();
69     Если (CollapseGraphData.SoftEditorObject.IsValid())
71       Объявляет — URigVMEdGraph* EdGraph = CollapseGraphData.SoftEditorObject.Get();
72       Если (EdGraph->bAllowDeletion)
74         Если (URigVMGraph* Model = EdGraph->GetModel())
76           Если (URigVMCollapseNode* CollapseNode = CastChecked<URigVMCollapseNode>(EdGraph->GetModel()->GetOuter()))
78             Объявляет — URigVMGraph* ContainerGraph = CollapseNode->GetGraph();
79             Если (IRigVMClientHost* ClientHost = ContainerGraph->GetImplementingOuter<IRigVMClientHost>())
81               Если (URigVMEdGraph* ContainerEdGraph = Cast<URigVMEdGraph>(ClientHost->GetEditorObjectForRigVMGraph(ContainerGraph)))
83                 Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteCollapseNodeInOutliner", "Delete Collapse Node"));
84                 Вызывает ContainerEdGraph->GetController()->RemoveNode(CollapseNode, true, true)
```

<a id="sym-339452"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::CanRename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.cpp, строка 95 · function

```
bool UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::CanRename(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 95–111

```
97 Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
98 Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextCollapseGraphOutlinerData::StaticStruct())
100   Объявляет — const FAnimNextCollapseGraphOutlinerData& CollapseGraphData = Export.GetData().Get<FAnimNextCollapseGraphOutlinerData>();
101   Если (CollapseGraphData.SoftEditorObject.IsValid())
103     Объявляет — URigVMEdGraph* EdGraph = CollapseGraphData.SoftEditorObject.Get();
104     Если (EdGraph->bAllowRenaming)
106       Возвращает true
110 Возвращает false
```

<a id="sym-339453"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.cpp, строка 113 · function

```
void UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::Rename(const FWorkspaceOutlinerItemExport & Export,const FText & InName) const
```

AST · строки 113–145

```
115 Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
116 Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextCollapseGraphOutlinerData::StaticStruct())
118   Объявляет — const FAnimNextCollapseGraphOutlinerData& CollapseGraphData = Export.GetData().Get<FAnimNextCollapseGraphOutlinerData>();
119   Если (CollapseGraphData.SoftEditorObject.IsValid())
121     Объявляет — URigVMEdGraph* EdGraph = CollapseGraphData.SoftEditorObject.Get();
122     Если (EdGraph->bAllowRenaming)
124       Если (const UEdGraphSchema* GraphSchema = EdGraph->GetSchema())
126         Объявляет — FGraphDisplayInfo DisplayInfo;
127         Вызывает GraphSchema->GetGraphDisplayInformation(*EdGraph, DisplayInfo)
130         Если (InName.EqualTo(DisplayInfo.PlainName))
132           Завершает вызов без значения
135         Объявляет — FScopedTransaction Transaction(LOCTEXT("RenameCollapseNodeInOutliner", "Rename Collapse Node"));
136         Объявляет — FRigVMControllerCompileBracketScope CompileScope(EdGraph->GetController());
137         Если (GraphSchema->TryRenameGraph(EdGraph, *InName.ToString()))
139           Завершает вызов без значения
```

<a id="sym-339454"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.cpp, строка 147 · function

```
bool UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::ValidateName(const FWorkspaceOutlinerItemExport & Export,const FText & InName,FText & OutErrorMessage) const
```

AST · строки 147–157

```
149 Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
150 Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextCollapseGraphOutlinerData::StaticStruct())
152   Возвращает true
155 Записывает в OutErrorMessage значение LOCTEXT("UnsupportedTypeCollapseNodeRenameError", "Element type is not supported for rename")
156 Возвращает false
```

<a id="sym-339455"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::GetPackage

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.cpp, строка 159 · function

```
UPackage * UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::GetPackage(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 159–171

```
161 Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
162 Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextCollapseGraphOutlinerData::StaticStruct())
164   Объявляет — const FAnimNextCollapseGraphOutlinerData& CollapseGraphData = Data.Get<FAnimNextCollapseGraphOutlinerData>();
165   Если (CollapseGraphData.SoftEditorObject.IsValid())
167     Возвращает CollapseGraphData.SoftEditorObject->GetPackage()
170 Возвращает nullptr
```

<a id="sym-339456"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.cpp, строка 173 · function

```
const FSlateBrush * UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 173–176

```
175 Возвращает FAppStyle::GetBrush(TEXT("GraphEditor.SubGraph_24x"))
```

<a id="sym-339457"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::RegisterToolMenuExtensions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.cpp, строка 178 · function

```
void UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::RegisterToolMenuExtensions()
```

AST · строки 178–180

```
179 Пустое тело функции.
```

<a id="sym-339458"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::UnregisterToolMenuExtensions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.cpp, строка 182 · function

```
void UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::UnregisterToolMenuExtensions()
```

AST · строки 182–184

```
183 Пустое тело функции.
```

<a id="sym-339459"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.cpp, строка 186 · function

```
FString UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::GetDisplayString(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 186–205

```
188 Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
189 Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextCollapseGraphOutlinerData::StaticStruct())
191   Объявляет — const FAnimNextCollapseGraphOutlinerData& CollapseGraphData = Data.Get<FAnimNextCollapseGraphOutlinerData>();
192   Если (CollapseGraphData.SoftEditorObject.IsValid())
194     Объявляет — const URigVMEdGraph* EdGraph = CollapseGraphData.SoftEditorObject.Get();
195     Если (const UEdGraphSchema* GraphSchema = EdGraph->GetSchema())
197       Объявляет — FGraphDisplayInfo DisplayInfo;
198       Вызывает GraphSchema->GetGraphDisplayInformation(*EdGraph, DisplayInfo)
200       Возвращает DisplayInfo.PlainName.ToString()
204 Возвращает Export.GetIdentifier().ToString()
```

<a id="sym-339460"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::FAnimNextCollapseNodeItemDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.h, строка 13 · prototype

```
UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::FAnimNextCollapseNodeItemDetails()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339461"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::~FAnimNextCollapseNodeItemDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.h, строка 14 · prototype

```
UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::~FAnimNextCollapseNodeItemDetails()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339462"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::HandleDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.h, строка 16 · prototype

```
bool UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::HandleDoubleClick(const FToolMenuContext & ToolMenuContext) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339449)

<a id="sym-339463"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::CanDelete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.h, строка 17 · prototype

```
bool UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::CanDelete(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339450)

<a id="sym-339464"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::Delete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.h, строка 18 · prototype

```
void UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::Delete(TConstArrayView<FWorkspaceOutlinerItemExport> Exports) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339451)

<a id="sym-339465"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::CanRename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.h, строка 19 · prototype

```
bool UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::CanRename(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339452)

<a id="sym-339466"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.h, строка 20 · prototype

```
void UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::Rename(const FWorkspaceOutlinerItemExport & Export,const FText & InName) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339453)

<a id="sym-339467"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.h, строка 21 · prototype

```
bool UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::ValidateName(const FWorkspaceOutlinerItemExport & Export,const FText & InName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339454)

<a id="sym-339468"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::GetPackage

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.h, строка 22 · prototype

```
UPackage * UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::GetPackage(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339455)

<a id="sym-339469"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.h, строка 23 · prototype

```
const FSlateBrush * UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339456)

<a id="sym-339470"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.h, строка 24 · prototype

```
FString UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::GetDisplayString(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339459)

<a id="sym-339471"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::RegisterToolMenuExtensions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.h, строка 26 · prototype

```
void UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::RegisterToolMenuExtensions()
```

[Разбор связанной реализации](symbols-0340.md#sym-339457)

<a id="sym-339472"></a>

## UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::UnregisterToolMenuExtensions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCollapseNodeItemDetails.h, строка 27 · prototype

```
void UE::UAF::Editor::FAnimNextCollapseNodeItemDetails::UnregisterToolMenuExtensions()
```

[Разбор связанной реализации](symbols-0340.md#sym-339458)

<a id="sym-339473"></a>

## UE::UAF::Editor::SAnimNextCompilerResultsWidget::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.cpp, строка 20 · function

```
void UE::UAF::Editor::SAnimNextCompilerResultsWidget::Construct(const FArguments & InArgs,const TWeakPtr<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditorWeak)
```

AST · строки 20–36

```
22 Записывает в WorkspaceEditorWeak значение InWorkspaceEditorWeak
23 Вызывает CreateMessageLog(InWorkspaceEditorWeak)
25 Операция — ChildSlot [ SNew(SVerticalBox) +SVerticalBox::Slot() .FillHeight(1.0) .Padding(10.f, 10.f, 10.f, 10.f) [ CompilerResults.ToSharedRef() ] ]
```

<a id="sym-339474"></a>

## UE::UAF::Editor::SAnimNextCompilerResultsWidget::CreateMessageLog

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.cpp, строка 38 · function

```
void UE::UAF::Editor::SAnimNextCompilerResultsWidget::CreateMessageLog(const TWeakPtr<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditorWeak)
```

AST · строки 38–48

```
40 Если (const TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditorShared = InWorkspaceEditorWeak.Pin())
42   Объявляет — FMessageLogModule& MessageLogModule = FModuleManager::LoadModuleChecked<FMessageLogModule>("MessageLog");
43   Вызывает check(MessageLogModule.IsRegisteredLogListing(LogListingName))
44   Записывает в CompilerResultsListing значение MessageLogModule.GetLogListing(LogListingName)
45   Записывает в CompilerResults значение MessageLogModule.CreateLogListingWidget(CompilerResultsListing.ToSharedRef())
46   Вызывает CompilerResultsListing->OnMessageTokenClicked().AddSP(this, &SAnimNextCompilerResultsWidget::HandleMessageTokenClicked)
```

<a id="sym-339475"></a>

## UE::UAF::Editor::SAnimNextCompilerResultsWidget::HandleMessageTokenClicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.cpp, строка 50 · function

```
void UE::UAF::Editor::SAnimNextCompilerResultsWidget::HandleMessageTokenClicked(const TSharedRef<IMessageToken> & InToken)
```

AST · строки 50–78

```
52 Выбор ветви — switch(InToken->GetType())
54   Ветка EMessageToken::EdGraph
56     Объявляет — TSharedRef<FEdGraphToken> EdGraphToken = StaticCastSharedRef<FEdGraphToken>(InToken);
57     Если (const UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(EdGraphToken->GetGraphObject()))
59       Объявляет — UUAFRigVMAsset* Asset = EdGraphNode->GetTypedOuter<UUAFRigVMAsset>();
60       Если (Asset == nullptr)
62         Завершает вызов без значения
65       Объявляет — TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = WorkspaceEditorWeak.Pin();
66       Если (!WorkspaceEditor.IsValid())
68         Завершает вызов без значения
71       Вызывает WorkspaceEditor->OpenObjects({const_cast<UAnimNextEdGraphNode*>(EdGraphNode)})
73     Выходит из ближайшего цикла или switch — break;
75   Ветка default
76     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-339476"></a>

## UE::UAF::Editor::FAnimNextCompilerResultsTabSummoner::FAnimNextCompilerResultsTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.cpp, строка 82 · function

```
UE::UAF::Editor::FAnimNextCompilerResultsTabSummoner::FAnimNextCompilerResultsTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp)
```

AST · строки 82–92

```
83 Инициализирует — : FWorkflowTabFactory(UE::UAF::Editor::CompilerResultsTabName, StaticCastSharedPtr<FAssetEditorToolkit>(InHostingApp))
85 Записывает в TabLabel значение LOCTEXT("AnimNExtCompilerResultsTabLabel", "Compiler Results")
86 Записывает в TabIcon значение FSlateIcon("EditorStyle", "LevelEditor.Tabs.Outliner")
87 Записывает в ViewMenuDescription значение LOCTEXT("AnimNExtCompilerResultsTabMenuDescription", "Compiler Results")
88 Записывает в ViewMenuTooltip значение LOCTEXT("AnimNExtCompilerResultsTabToolTip", "Shows the Compiler Results tab.")
89 Записывает в bIsSingleton значение true
91 Записывает в AnimNextCompilerResultsWidget значение SNew(SAnimNextCompilerResultsWidget, InHostingApp.ToWeakPtr())
```

<a id="sym-339477"></a>

## UE::UAF::Editor::FAnimNextCompilerResultsTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.cpp, строка 94 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FAnimNextCompilerResultsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат AnimNextCompilerResultsWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–97

```
96 Возвращает AnimNextCompilerResultsWidget.ToSharedRef()
```

<a id="sym-339478"></a>

## UE::UAF::Editor::FAnimNextCompilerResultsTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.cpp, строка 99 · function

```
FText UE::UAF::Editor::FAnimNextCompilerResultsTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 99–102

```
101 Возвращает ViewMenuTooltip
```

<a id="sym-339479"></a>

## UE::UAF::Editor::SAnimNextCompilerResultsWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.h, строка 18 · function

```
UE::UAF::Editor::SAnimNextCompilerResultsWidget::SLATE_BEGIN_ARGS(SAnimNextCompilerResultsWidget)
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-339480"></a>

## UE::UAF::Editor::SAnimNextCompilerResultsWidget::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.h, строка 20 · prototype

```
UE::UAF::Editor::SAnimNextCompilerResultsWidget::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-339481"></a>

## UE::UAF::Editor::SAnimNextCompilerResultsWidget::GetCompilerResultsListing

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.h, строка 24 · function

```
TSharedPtr<class IMessageLogListing> UE::UAF::Editor::SAnimNextCompilerResultsWidget::GetCompilerResultsListing() const
```

AST · строки 24–27

```
26 Возвращает CompilerResultsListing
```

<a id="sym-339482"></a>

## UE::UAF::Editor::SAnimNextCompilerResultsWidget::CreateMessageLog

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.h, строка 30 · prototype

```
void UE::UAF::Editor::SAnimNextCompilerResultsWidget::CreateMessageLog(const TWeakPtr<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditorWeak)
```

[Разбор связанной реализации](symbols-0340.md#sym-339474)

<a id="sym-339483"></a>

## UE::UAF::Editor::SAnimNextCompilerResultsWidget::HandleMessageTokenClicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.h, строка 32 · prototype

```
void UE::UAF::Editor::SAnimNextCompilerResultsWidget::HandleMessageTokenClicked(const TSharedRef<IMessageToken> & InToken)
```

[Разбор связанной реализации](symbols-0340.md#sym-339475)

<a id="sym-339484"></a>

## UE::UAF::Editor::FAnimNextCompilerResultsTabSummoner::FAnimNextCompilerResultsTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.h, строка 42 · prototype

```
UE::UAF::Editor::FAnimNextCompilerResultsTabSummoner::FAnimNextCompilerResultsTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp)
```

[Разбор связанной реализации](symbols-0340.md#sym-339476)

<a id="sym-339485"></a>

## UE::UAF::Editor::FAnimNextCompilerResultsTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.h, строка 46 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FAnimNextCompilerResultsTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339477)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-339486"></a>

## UE::UAF::Editor::FAnimNextCompilerResultsTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextCompilerResultsTabSummoner.h, строка 47 · prototype

```
FText UE::UAF::Editor::FAnimNextCompilerResultsTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339478)

<a id="sym-339487"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FAnimNextEdGraphNodeCustomization

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 27 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FAnimNextEdGraphNodeCustomization(const TWeakPtr<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditorWeak)
```

AST · строки 27–30

```
28 Инициализирует — : WorkspaceEditorWeak(InWorkspaceEditorWeak)
29 Пустое тело функции.
```

<a id="sym-339488"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PendingDelete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 32 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PendingDelete()
```

AST · строки 32–45

```
34 Вызывает CategoryDetailsData.Reset()
35 Вызывает RigVMGraphDetailCustomizationImpl.Reset()
37 Если (TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = WorkspaceEditorWeak.Pin())
39   Если (IModularFeatures::Get().IsModularFeatureAvailable(ITraitStackEditor::ModularFeatureName))
41     Объявляет — ITraitStackEditor& TraitStackEditor = IModularFeatures::Get().GetModularFeature<ITraitStackEditor>(ITraitStackEditor::ModularFeatureName);
42     Вызывает TraitStackEditor.SetTraitData(WorkspaceEditor.ToSharedRef(), FTraitStackData())
```

<a id="sym-339489"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 47 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 47–62

```
49 Объявляет — TArray<TWeakObjectPtr<UObject>> WeakObjects;
50 Вызывает DetailBuilder.GetObjectsBeingCustomized(WeakObjects)
51 Объявляет — TArray<UObject*> Objects;
52 Вызывает Algo::TransformIf(WeakObjects, Objects, [](TWeakObjectPtr<UObject> InObject){ return InObject.Get() != nullptr; }, [](TWeakObjectPtr<UObject> InObject){ return InObject.Get(); })
54 Вызывает RigVMGraphDetailCustomizationImpl.Reset()
56 Если (Objects.IsEmpty())
58   Завершает вызов без значения
61 Вызывает CustomizeObjects(DetailBuilder, Objects)
```

<a id="sym-339490"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeDetails::__anon94a26aac0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 52 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeDetails::__anon94a26aac0102(TWeakObjectPtr<UObject> InObject)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-339490)

<a id="sym-339491"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeDetails::__anon94a26aac0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 52 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeDetails::__anon94a26aac0202(TWeakObjectPtr<UObject> InObject)
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-339491)

<a id="sym-339492"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeObjects

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 64 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeObjects(IDetailLayoutBuilder & DetailBuilder,const TArray<UObject * > & Objects)
```

AST с фрагментами · строки 64–295

```
66 Объявляет — const int32 NumNodes = Objects.Num();
67 Цикл — for (int32 NodeIndex = 0; NodeIndex < NumNodes; ++NodeIndex)
69   Объявляет — UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(Objects[NodeIndex]);
70   Если (EdGraphNode == nullptr)
72     Переходит к следующей итерации — continue;
75   Объявляет — URigVMNode* ModelNode = EdGraphNode->GetModelNode();
76   Если (ModelNode == nullptr)
78     Переходит к следующей итерации — continue;
81   Если (ModelNode->GetTraitNames().Num() > 0)
83     Вызывает RigVMGraphDetailCustomizationImpl.Reset()
84     Вызывает GenerateTraitData(EdGraphNode, CategoryDetailsData)
86   Иначе
88     Объявляет — bool bIsFunction = false;
89     Объявляет — bool bIsCollapseNode = false;
90     Объявляет — bool bIsAggregate = false;
92     Если (URigVMLibraryNode* LibraryNode = Cast<URigVMLibraryNode>(ModelNode))
94       Если (URigVMFunctionReferenceNode* FunctionReferenceNode = Cast<URigVMFunctionReferenceNode>(ModelNode))
96         Если (URigVMLibraryNode* ReferencedNode = Cast<URigVMLibraryNode>(FunctionReferenceNode->GetReferencedFunctionHeader().LibraryPointer.GetNodeSoftPath().ResolveObject()))
98           Записывает в LibraryNode значение ReferencedNode
99           Записывает в bIsFunction значение true
102       Иначе
102         Если (URigVMCollapseNode* CollapseNode = Cast<URigVMCollapseNode>(ModelNode))
104           Записывает в bIsCollapseNode значение true
106       Записывает в bIsAggregate значение LibraryNode->IsA<URigVMAggregateNode>()
108       Если (bIsFunction || bIsCollapseNode || bIsAggregate)
110         Если (NumNodes > 1)
112           Переходит к следующей итерации — continue;
115         Объявляет — TWeakPtr<FRigVMEditorBase> WeakEditor;
116         Объявляет — IRigVMClientHost* RigVMClientHost = EdGraphNode->GetController()->GetClientHost();
117         Вызывает check(RigVMClientHost)
119         Записывает в RigVMGraphDetailCustomizationImpl значение MakeShared<FRigVMGraphDetailCustomizationImpl>()
120         Вызывает RigVMGraphDetailCustomizationImpl->CustomizeDetails(DetailBuilder , LibraryNode->GetContainedGraph() , RigVMClientHost->GetController(LibraryNode->GetContainedGraph()) , RigVMClientHost , WeakEditor)
128     Вызывает GenerateRigVMData(EdGraphNode, CategoryDetailsData)
133 Объявляет — bool bAreAllNodesTraitStacks = true;
134 Объявляет — URigVMController* Controller = nullptr;
135 Перебор — for (TWeakObjectPtr<UObject> WeakObject : Objects)
137   Если (UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(WeakObject.Get()))
139     Если (EdGraphNode->GetModelNode())
141       Обновляет bAreAllNodesTraitStacks операцией &= с EdGraphNode->GetModelNode()->GetClass()->GetClassPathName() == FTopLevelAssetPath(TEXT("/Script/UAFAnimGraphUncookedOnly"), TEXT("AnimNextTraitStackUnitNode"))
142       Записывает в Controller значение EdGraphNode->GetController()
147 Если (bAreAllNodesTraitStacks && Controller && IModularFeatures::Get().IsModularFeatureAvailable(ITraitStackEditor::ModularFeatureName))
149   Объявляет — IDetailCategoryBuilder& HeaderCategory = DetailBuilder.EditCategory(TEXT("TraitStack"), FText::GetEmpty(), ECategoryPriority::Important);
150   Вызывает HeaderCategory.AddCustomRow(FText::GetEmpty())
151   Вызывает HeaderCategory.SetIsEmpty(true)
153   Объявляет — ITraitStackEditor& TraitStackEditor = IModularFeatures::Get().GetModularFeature<ITraitStackEditor>(ITraitStackEditor::ModularFeatureName);
154   Вызывает HeaderCategory.HeaderContent( TraitStackEditor.CreateTraitStackHeaderWidget(HeaderCategory, Controller), true)
159 Перебор — for (TSharedPtr<FCategoryDetailsData>& DetailsData : CategoryDetailsData)
161   Вызывает PopulateCategory(DetailBuilder, DetailsData)
165 Если (Objects.Num() == 1 && bAreAllNodesTraitStacks)
167   Если (UAnimNextEdGraphNode* EdGraphNode = Cast<UAnimNextEdGraphNode>(Objects[0]))
169     Записывает в WeakModelNode значение EdGraphNode->GetModelNode()
170     Если (WeakModelNode.Get())
172       Записывает в WeakRigVMClientHost значение WeakModelNode->GetImplementingOuter<IRigVMClientHost>()
174       Если (WeakRigVMClientHost.Get() && WeakModelNode.Get())
177         Объявляет — IDetailCategoryBuilder& CustomizationCategory = DetailBuilder.EditCategory("Customization", LOCTEXT("CustomizationCategory", "Customization"), ECategoryPriority::Default);
178         Вызывает CustomizationCategory .InitiallyCollapsed(true)
181         Вызывает CustomizationCategory.AddExternalObjectProperty({ WeakModelNode.Get() }, TEXT("Template"))
183         Записывает в EdGraphNode->NodeColor значение EdGraphNode->GetModelNode()->GetNodeColor()
185         Вызывает CustomizationCategory.AddProperty(GET_MEMBER_NAME_CHECKED(UAnimNextEdGraphNode, NodeColor)) .OverrideResetToDefault(FResetToDefaultOverride::Hide()) .GetPropertyHandle()->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateLambda([this, WeakEdGraphNode = TWeakObjectPtr<UAnimNextEdGraphNode>(EdGraphNode)](const FPropertyChangedEvent& InEvent) { if (InEvent.ChangeType != EPropertyChangeType::Interactive) { URigVMNode* ModelNode = WeakModelNode.Get(); IRigVMClientHost* RigVMClientHost = WeakRigVMClientHost.Get(); UAnimNextEdGraphNode* EdGraphNode = WeakEdGraphNode.Get(); if (ModelNode && RigVMClientHost && EdGraphNode) { URigVMController* Controller = RigVMClientHost->GetController(ModelNode->GetGraph()); Controller->SetNodeColor(ModelNode, EdGraphNode->NodeColor, true, true, true); } } }))
203         Операция — class SRigVMCompileLock : public SBox { SLATE_BEGIN_ARGS(SRigVMCompileLock) {} SLATE_DEFAULT_SLOT(FArguments, Content) SLATE_END_ARGS() void Construct(const FArguments& InArgs, URigVMController* InController) { Scope = MakeShared<FRigVMControllerCompileBracketScope>(InController); SBox::Construct(SBox::FArguments() .WidthOverride(300.0f) .HeightOverride(300.0f) .Content()[InArgs._Content.Widget]); } TSharedPtr<FRigVMControllerCompileBracketScope> Scope; }
221         Объявляет — FDetailWidgetRow& Row = CustomizationCategory.AddCustomRow(LOCTEXT("LayoutSearchString", "Node Layout"));
222         Операция — Row .NameContent() [ SNew(STextBlock) .Text(LOCTEXT("LayoutSearchString", "Node Layout")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .ValueContent() [ SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SNew(SComboButton) .ButtonContent() [ SNew(STextBlock) .Text(LOCTEXT("EditLayout", "Edit Layout")) .Font(IDetailLayoutBuilder::GetDetailFont()) ] .HasDownArrow(true) .OnGetMenuContent_Lambda([this, WeakEdGraphNode = TWeakObjectPtr<UAnimNextEdGraphNode>(EdGraphNode)]() -> TSharedRef<SWidget> { UAnimNextEdGraphNode* EdGraphNode = WeakEdGraphNode.Get(); if (EdGraphNode == nullptr) { return SNullWidget::NullWidget; } return SNew(SRigVMCompileLock, EdGraphNode->GetController()) [ SNew(SRigVMNodeLayoutWidget) .OnGetUncategorizedPins(this, &FAnimNextEdGraphNodeCustomization::GetUncategorizedPins) .OnGetCategories(this, &FAnimNextEdGraphNodeCustomization::GetPinCategories) .OnGetElementCategory(this, &FAnimNextEdGraphNodeCustomization::GetPinCategory) .OnGetElementIndexInCategory(this, &FAnimNextEdGraphNodeCustomization::GetPinIndexInCategory) .OnGetElementLabel(this, &FAnimNextEdGraphNodeCustomization::GetPinLabel) .OnGetElementColor(this, &FAnimNextEdGraphNodeCustomization::GetPinColor) .OnGetElementIcon(this, &FAnimNextEdGraphNodeCustomization::GetPinIcon) .OnCategoryAdded(this, &FAnimNextEdGraphNodeCustomization::HandleCategoryAdded) .OnCategoryRemoved(this, &FAnimNextEdGraphNodeCustomization::HandleCategoryRemoved) .OnCategoryRenamed(this, &FAnimNextEdGraphNodeCustomization::HandleCategoryRenamed) .OnElementCategoryChanged(this, &FAnimNextEdGraphNodeCustomization::HandlePinCategoryChanged) .OnElementLabelChanged(this, &FAnimNextEdGraphNodeCustomization::HandlePinLabelChanged) .OnElementIndexInCategoryChanged(this, &FAnimNextEdGraphNodeCustomization::HandlePinIndexInCategoryChanged) .OnValidateCategoryName(this, &FAnimNextEdGraphNodeCustomization::HandleValidateCategoryName) .OnValidateElementName(this, &FAnimNextEdGraphNodeCustomization::HandleValidatePinDisplayName) .OnGetStructuralHash(this, &FAnimNextEdGraphNodeCustomization::GetNodeLayoutHash) ]; }) ] ]
277       Если (TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = WorkspaceEditorWeak.Pin())
279         Если (IModularFeatures::Get().IsModularFeatureAvailable(ITraitStackEditor::ModularFeatureName))
281           Объявляет — ITraitStackEditor& TraitStackEditor = IModularFeatures::Get().GetModularFeature<ITraitStackEditor>(ITraitStackEditor::ModularFeatureName);
282           Вызывает TraitStackEditor.SetTraitData(WorkspaceEditor.ToSharedRef(), FTraitStackData(EdGraphNode))
290 Если (!bAreAllNodesTraitStacks)
292   Вызывает DetailBuilder.GetProperty(GET_MEMBER_NAME_CHECKED(UAnimNextEdGraphNode, NodeColor)) ->MarkHiddenByCustomization()
```

<a id="sym-339493"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeObjects::__anon94a26aac0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 188 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeObjects::__anon94a26aac0302(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 188–200

```
187 Захват лямбды — [this, WeakEdGraphNode = TWeakObjectPtr<UAnimNextEdGraphNode>(EdGraphNode)]
189 Если (InEvent.ChangeType != EPropertyChangeType::Interactive)
191   Объявляет — URigVMNode* ModelNode = WeakModelNode.Get();
192   Объявляет — IRigVMClientHost* RigVMClientHost = WeakRigVMClientHost.Get();
193   Объявляет — UAnimNextEdGraphNode* EdGraphNode = WeakEdGraphNode.Get();
194   Если (ModelNode && RigVMClientHost && EdGraphNode)
196     Объявляет — URigVMController* Controller = RigVMClientHost->GetController(ModelNode->GetGraph());
197     Вызывает Controller->SetNodeColor(ModelNode, EdGraphNode->NodeColor, true, true, true)
```

<a id="sym-339494"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeObjects::SRigVMCompileLock::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 205 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeObjects::SRigVMCompileLock::SLATE_BEGIN_ARGS(SRigVMCompileLock)
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-339495"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeObjects::SRigVMCompileLock::SLATE_DEFAULT_SLOT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 206 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeObjects::SRigVMCompileLock::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 206–216

```
211 Записывает в Scope значение MakeShared<FRigVMControllerCompileBracketScope>(InController)
212 Вызывает SBox::Construct(SBox::FArguments() .WidthOverride(300.0f) .HeightOverride(300.0f) .Content()[InArgs._Content.Widget])
```

<a id="sym-339496"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeObjects::__anon94a26aac0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 244 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeObjects::__anon94a26aac0402()
```

Лямбда AST · строки 244–272

```
243 Захват лямбды — [this, WeakEdGraphNode = TWeakObjectPtr<UAnimNextEdGraphNode>(EdGraphNode)]
245 Объявляет — UAnimNextEdGraphNode* EdGraphNode = WeakEdGraphNode.Get();
246 Если (EdGraphNode == nullptr)
248   Возвращает SNullWidget::NullWidget
251 Возвращает SNew(SRigVMCompileLock, EdGraphNode->GetController()) [ SNew(SRigVMNodeLayoutWidget) .OnGetUncategorizedPins(this, &FAnimNextEdGraphNodeCustomization::GetUncategorizedPins) .OnGetCategories(this, &FAnimNextEdGraphNodeCustomization::GetPinCategories) .OnGetElementCategory(this, &FAnimNextEdGraphNodeCustomization::GetPinCategory) .OnGetElementIndexInCategory(this, &FAnimNextEdGraphNodeCustomization::GetPinIndexInCategory) .OnGetElementLabel(this, &FAnimNextEdGraphNodeCustomization::GetPinLabel) .OnGetElementColor(this, &FAnimNextEdGraphNodeCustomization::GetPinColor) .OnGetElementIcon(this, &FAnimNextEdGraphNodeCustomization::GetPinIcon) .OnCategoryAdded(this, &FAnimNextEdGraphNodeCustomization::HandleCategoryAdded) .OnCategoryRemoved(this, &FAnimNextEdGraphNodeCustomization::HandleCategoryRemoved) .OnCategoryRenamed(this, &FAnimNextEdGraphNodeCustomization::HandleCategoryRenamed) .OnElementCategoryChanged(this, &FAnimNextEdGraphNodeCustomization::HandlePinCategoryChanged) .OnElementLabelChanged(this, &FAnimNextEdGraphNodeCustomization::HandlePinLabelChanged) .OnElementIndexInCategoryChanged(this, &FAnimNextEdGraphNodeCustomization::HandlePinIndexInCategoryChanged) .OnValidateCategoryName(this, &FAnimNextEdGraphNodeCustomization::HandleValidateCategoryName) .OnValidateElementName(this, &FAnimNextEdGraphNodeCustomization::HandleValidatePinDisplayName) .OnGetStructuralHash(this, &FAnimNextEdGraphNodeCustomization::GetNodeLayoutHash) ]
```

<a id="sym-339497"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateTraitData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 297 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateTraitData(UAnimNextEdGraphNode * EdGraphNode,TArray<TSharedPtr<FCategoryDetailsData>> & CategoryDetailsData)
```

AST · строки 297–355

```
299 Если (URigVMNode* ModelNode = EdGraphNode->GetModelNode())
302   Объявляет — const TArray<URigVMPin*> TraitPins = ModelNode->GetTraitPins();
303   Если (TraitPins.Num() > 0)
305     Объявляет — TMap<const UScriptStruct*, int32> TypeCounts;
308     Перебор — for (const URigVMPin* TraitPin : TraitPins)
310       Если (TraitPin->IsExecuteContext())
312         Переходит к следующей итерации — continue;
316       Если (TSharedPtr<FStructOnScope> ScopedTrait = ModelNode->GetTraitInstance(TraitPin->GetFName()))
321         Объявляет — const FRigVMTrait* Trait = (FRigVMTrait*)ScopedTrait->GetStructMemory();
324         Объявляет — FTraitStackDetailsData* TraitData = nullptr;
325         Если (UScriptStruct* TraitSharedInstanceData = Trait->GetTraitSharedDataStruct())
327           Объявляет — const TSharedPtr<FCategoryDetailsData>* TraitDataPtr = CategoryDetailsData.FindByPredicate([TraitSharedInstanceData, TraitPin](const TSharedPtr<FCategoryDetailsData>& InItem) { return InItem->Type == FCategoryDetailsData::EType::TraitStack && InItem->Name == TraitPin->GetFName(); });
332           Если (TraitDataPtr == nullptr)
334             Записывает в TraitDataPtr значение &CategoryDetailsData.Add_GetRef(MakeShared<FTraitStackDetailsData>(TraitPin->GetFName(), TypeCounts.FindRef(TraitSharedInstanceData)))
337           Записывает в TraitData значение static_cast<FTraitStackDetailsData*>(TraitDataPtr->Get())
339           Операция — TypeCounts.FindOrAdd(TraitSharedInstanceData)++
342           Вызывает TraitData->EdGraphNodes.Add(EdGraphNode)
343           Объявляет — const int32 ScopedDataIndex = TraitData->ScopedSharedDataInstances.Add(MakeShared<FStructOnScope>(TraitSharedInstanceData));
346           Объявляет — FRigVMPinDefaultValueImportErrorContext ErrorPipe(ELogVerbosity::Verbose);
347           Вызывает LOG_SCOPE_VERBOSITY_OVERRIDE(LogExec, ErrorPipe.GetMaxVerbosity())
348           Объявляет — const FString DefaultValue = TraitPin->GetDefaultValue();
349           Вызывает TraitSharedInstanceData->ImportText(*DefaultValue, TraitData->ScopedSharedDataInstances[ScopedDataIndex]->GetStructMemory(), nullptr, PPF_SerializedAsImportText, &ErrorPipe, TraitSharedInstanceData->GetName())
```

<a id="sym-339498"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateTraitData::__anon94a26aac0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 328 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateTraitData::__anon94a26aac0502(const TSharedPtr<FCategoryDetailsData>& InItem)
```

Лямбда AST · строки 328–330

```
327 Захват лямбды — [TraitSharedInstanceData, TraitPin]
329 Возвращает InItem->Type == FCategoryDetailsData::EType::TraitStack && InItem->Name == TraitPin->GetFName()
```

<a id="sym-339499"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateRigVMData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 357 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateRigVMData(UAnimNextEdGraphNode * EdGraphNode,TArray<TSharedPtr<FCategoryDetailsData>> & CategoryDetailsData)
```

AST · строки 357–418

```
359 Если (URigVMNode* ModelNode = EdGraphNode->GetModelNode())
362   Объявляет — const TArray<URigVMPin*> ModelPins = ModelNode->GetPins();
363   Объявляет — TArray<TWeakObjectPtr<URigVMPin>> PinsToDisplay;
364   Вызывает PinsToDisplay.Reserve(ModelPins.Num())
366   Объявляет — TArray<FString> ModelPinPaths;
369   Перебор — for (URigVMPin* Pin : ModelPins)
371     Если (Pin->IsExecuteContext())
373       Переходит к следующей итерации — continue;
376     Объявляет — const ERigVMPinDirection PinDirection = Pin->GetDirection();
377     Если (PinDirection != ERigVMPinDirection::Hidden && (PinDirection == ERigVMPinDirection::IO || PinDirection == ERigVMPinDirection::Input))
379       Вызывает PinsToDisplay.Add(Pin)
380       Вызывает ModelPinPaths.Add(Pin->GetPinPath())
384   Если (PinsToDisplay.Num() > 0)
386     Объявляет — const FName NodeName = *EdGraphNode->GetNodeTitle(ENodeTitleType::ListView).ToString();
388     Объявляет — TSharedPtr<FCategoryDetailsData>* RigVMDataPtr = CategoryDetailsData.FindByPredicate([&NodeName](const TSharedPtr<FCategoryDetailsData>& InItem) { return InItem->Type == FCategoryDetailsData::EType::RigVMNode && InItem->Name == NodeName; });
393     Объявляет — FRigVMNodeDetailsData* RigVMData = RigVMDataPtr ? static_cast<FRigVMNodeDetailsData*>(RigVMDataPtr->Get()) : nullptr;
394     Если (RigVMData == nullptr)
396       Записывает в RigVMDataPtr значение &CategoryDetailsData.Add_GetRef(MakeShared<FRigVMNodeDetailsData>(NodeName))
397       Записывает в RigVMData значение static_cast<FRigVMNodeDetailsData*>(RigVMDataPtr->Get())
400       Перебор — for (const TWeakObjectPtr<URigVMPin>& Pin : PinsToDisplay)
402         Вызывает RigVMData->ModelPinsNamesToDisplay.Add(Pin->GetFName())
407     Вызывает RigVMData->EdGraphNodes.Add(EdGraphNode)
408     Объявляет — const int32 MemoryStorageIndex = RigVMData->MemoryStorages.Add(MakeShared<FRigVMMemoryStorageStruct>());
411     Объявляет — TArray<FString>& PinPaths = RigVMData->ModelPinPaths.Emplace_GetRef();
412     Вызывает Swap(PinPaths, ModelPinPaths)
415     Вызывает GenerateMemoryStorage(PinsToDisplay, *RigVMData->MemoryStorages[MemoryStorageIndex].Get())
```

<a id="sym-339500"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateRigVMData::__anon94a26aac0602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 389 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateRigVMData::__anon94a26aac0602(const TSharedPtr<FCategoryDetailsData>& InItem)
```

Лямбда AST · строки 389–391

```
388 Захват лямбды — [&NodeName]
390 Возвращает InItem->Type == FCategoryDetailsData::EType::RigVMNode && InItem->Name == NodeName
```

<a id="sym-339501"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 420 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory(IDetailLayoutBuilder & DetailBuilder,const TSharedPtr<FCategoryDetailsData> & CategoryDetailsData)
```

AST · строки 420–437

```
422 Выбор ветви — switch (CategoryDetailsData->Type)
424   Ветка FRigVMNodeDetailsData::EType::TraitStack
426     Вызывает PopulateCategory(DetailBuilder, StaticCastSharedPtr<FTraitStackDetailsData>(CategoryDetailsData))
427     Выходит из ближайшего цикла или switch — break;
429   Ветка FRigVMNodeDetailsData::EType::RigVMNode
431     Вызывает PopulateCategory(DetailBuilder, StaticCastSharedPtr<FRigVMNodeDetailsData>(CategoryDetailsData))
432     Выходит из ближайшего цикла или switch — break;
434   Ветка default
435     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-339502"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 439 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory(IDetailLayoutBuilder & DetailBuilder,const TSharedPtr<FTraitStackDetailsData> & TraitData)
```

AST · строки 439–598

```
441 Если (TraitData == nullptr)
443   Завершает вызов без значения
446 Вызывает check(TraitData->ScopedSharedDataInstances.Num() > 0)
447 Вызывает check(TraitData->ScopedSharedDataInstances.Num() == TraitData->EdGraphNodes.Num())
450 Объявляет — const FString TraitDisplayName = *TraitData->ScopedSharedDataInstances[0]->GetStruct()->GetDisplayNameText().ToString();
451 Объявляет — const FName CategoryName = (TraitData->InstanceIndex == 0) ? *TraitDisplayName : *FString::Printf(TEXT("%s %d"), *TraitDisplayName, TraitData->InstanceIndex);
455 Объявляет — IDetailCategoryBuilder& ParameterCategory = DetailBuilder.EditCategory(CategoryName, FText::GetEmpty(), ECategoryPriority::Important);
456 Объявляет — bool bHasProperties = false;
458 Объявляет — FAddPropertyParams AddPropertyParams;
459 Вызывает AddPropertyParams.CreateCategoryNodes(true)
460 Вызывает AddPropertyParams.HideRootObjectNode(true)
462 Объявляет — IDetailPropertyRow* DetailPropertyRow = ParameterCategory.AddExternalStructureProperty(MakeShared<FStructOnScopeStructureDataProvider>(TraitData->ScopedSharedDataInstances), NAME_None, EPropertyLocation::Default, AddPropertyParams);
463 Объявляет — TSharedPtr<IPropertyHandle> PropertyHandle = DetailPropertyRow->GetPropertyHandle();
464 Если (!PropertyHandle.IsValid())
466   Завершает вызов без значения
469 Если (IModularFeatures::Get().IsModularFeatureAvailable(ITraitStackEditor::ModularFeatureName))
471   Объявляет — URigVMController* Controller = TraitData->EdGraphNodes[0]->GetController();
473   Объявляет — ITraitStackEditor& TraitStackEditor = IModularFeatures::Get().GetModularFeature<ITraitStackEditor>(ITraitStackEditor::ModularFeatureName);
474   Вызывает ParameterCategory.HeaderContent( TraitStackEditor.CreateTraitHeaderWidget(ParameterCategory, *DetailPropertyRow, Controller), true)
479 Записывает в TraitData->RootPropertyHandle значение PropertyHandle
481 Объявляет — auto VisitChildren = [&bHasProperties](const TSharedRef<IPropertyHandle>& InPropertyHandle, TFunctionRef<void(const TSharedRef<IPropertyHandle>&)> InPredicate) { auto VisitChildrenRecursive = [&bHasProperties](const TSharedRef<IPropertyHandle>& InPropertyHandle, auto& InVisitChildren, TFunctionRef<void(const TSharedRef<IPropertyHandle>&)> InPredicate) { uint32 NumChildHandles = 0; if(InPropertyHandle->GetNumChildren(NumChildHandles) != FPropertyAccess::Success) { return; } if (NumChildHandles > 0) { bHasProperties = true; for(uint32 ChildHandleIndex = 0; ChildHandleIndex < NumChildHandles; ++ChildHandleIndex) { TSharedPtr<IPropertyHandle> Handle = InPropertyHandle->GetChildHandle(ChildHandleIndex); if(Handle.IsValid()) { InPredicate(Handle.ToSharedRef()); InVisitChildren(Handle.ToSharedRef(), InVisitChildren, InPredicate); } } } }; VisitChildrenRecursive(InPropertyHandle, VisitChildrenRecursive, InPredicate); };
510 Вызывает VisitChildren(PropertyHandle.ToSharedRef(), [&TraitData](const TSharedRef<IPropertyHandle>& InPropertyHandle) { TraitData->PropertyHandles.Add(InPropertyHandle); const TWeakPtr<FTraitStackDetailsData> WeakTraitData = TraitData.ToWeakPtr(); const TWeakPtr<IPropertyHandle> WeakPropertyHandle = InPropertyHandle.ToWeakPtr(); InPropertyHandle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateLambda([WeakTraitData, WeakPropertyHandle](const FPropertyChangedEvent& InPropertyChangedEvent) { TSharedPtr<IPropertyHandle> PinnedPropertyHandle = WeakPropertyHandle.Pin(); if(!PinnedPropertyHandle.IsValid()) { return; } TSharedPtr<FTraitStackDetailsData> PinnedTraitData = WeakTraitData.Pin(); if(!PinnedTraitData.IsValid()) { return; } // Early out if the change type is interactive e.g. from dragging of a slier, to avoid recompilation spam // This will be followed by a ValueSet when finished if ((InPropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive) != 0) { return; } // Avoid VM recompilation for each Set Default Value URigVMController* Controller = PinnedTraitData->EdGraphNodes[0]->GetController(); FRigVMControllerCompileBracketScope CompileScope(Controller); PinnedPropertyHandle->EnumerateConstRawData([&PinnedTraitData, &PinnedPropertyHandle, Controller, &InPropertyChangedEvent](const void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { check(InNumDatas == PinnedTraitData->ScopedSharedDataInstances.Num()); check(InNumDatas == PinnedTraitData->EdGraphNodes.Num()); check(PinnedTraitData->ScopedSharedDataInstances.IsValidIndex(InDataIndex)); TWeakObjectPtr<UAnimNextEdGraphNode>& EdGraphNode = PinnedTraitData->EdGraphNodes[InDataIndex]; if (!EdGraphNode.IsValid()) { return true; } // Transform property path into pin path auto PropertyPathToPinPath = [](const TSharedPtr<IPropertyHandle>& InPropertyHandle, const TSharedPtr<FTraitStackDetailsData>& InTraitData, const UAnimNextEdGraphNode* InEdGraphNode) { // Transform property path into pin path FString PropertyPath(InPropertyHandle->GetPropertyPath()); // Replace delimiter FString PinPath = PropertyPath.Replace(TEXT("->"), TEXT(".")); // Replace array element delimiter PinPath = PinPath.Replace(TEXT("["), TEXT(".")); PinPath = PinPath.Replace(TEXT("]."), TEXT(".")); PinPath = PinPath.Replace(TEXT("]"), TEXT("")); // Replace struct root with trait root const FString RootPropertyPath(InTraitData->RootPropertyHandle->GetPropertyPath()); PinPath = PinPath.Replace(*RootPropertyPath, *InTraitData->Name.ToString()); // Prefix node path const FString NodePath = InEdGraphNode->GetModelNodePath(); const bool bIsTrait = InTraitData->Type == FCategoryDetailsData::EType::TraitStack; return bIsTrait ? (NodePath + TEXT(".") + InTraitData->Name.ToString() + TEXT(".") + PinPath) : (NodePath + TEXT(".") + PinPath); }; const FString PinPath = PropertyPathToPinPath(PinnedPropertyHandle, PinnedTraitData, EdGraphNode.Get()); if ((InPropertyChangedEvent.ChangeType & EPropertyChangeType::ResetToDefault) != 0) { Controller->ResetPinDefaultValue(PinPath); } else { const FProperty* Property = PinnedPropertyHandle->GetProperty(); const FString ValueStr = FRigVMStruct::ExportToFullyQualifiedText(Property, (uint8*)InRawData, false); Controller->SetPinDefaultValue(PinPath, ValueStr); } return true; }); })); })
593 Если (!bHasProperties)
595   Вызывает ParameterCategory.AddProperty(PropertyHandle)
596   Вызывает ParameterCategory.SetIsEmpty(true)
```

<a id="sym-339503"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 482 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0702(const TSharedRef<IPropertyHandle>& InPropertyHandle, TFunctionRef<void(const TSharedRef<IPropertyHandle>&)> InPredicate)
```

Лямбда AST · строки 482–508

```
481 Захват лямбды — [&bHasProperties]
483 Объявляет — auto VisitChildrenRecursive = [&bHasProperties](const TSharedRef<IPropertyHandle>& InPropertyHandle, auto& InVisitChildren, TFunctionRef<void(const TSharedRef<IPropertyHandle>&)> InPredicate) { uint32 NumChildHandles = 0; if(InPropertyHandle->GetNumChildren(NumChildHandles) != FPropertyAccess::Success) { return; } if (NumChildHandles > 0) { bHasProperties = true; for(uint32 ChildHandleIndex = 0; ChildHandleIndex < NumChildHandles; ++ChildHandleIndex) { TSharedPtr<IPropertyHandle> Handle = InPropertyHandle->GetChildHandle(ChildHandleIndex); if(Handle.IsValid()) { InPredicate(Handle.ToSharedRef()); InVisitChildren(Handle.ToSharedRef(), InVisitChildren, InPredicate); } } } };
507 Вызывает VisitChildrenRecursive(InPropertyHandle, VisitChildrenRecursive, InPredicate)
```

<a id="sym-339504"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0702::__anon94a26aac0802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 484 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0702::__anon94a26aac0802(const TSharedRef<IPropertyHandle>& InPropertyHandle, auto& InVisitChildren, TFunctionRef<void(const TSharedRef<IPropertyHandle>&)> InPredicate)
```

Лямбда AST · строки 484–505

```
483 Захват лямбды — [&bHasProperties]
485 Объявляет — uint32 NumChildHandles = 0;
486 Если (InPropertyHandle->GetNumChildren(NumChildHandles) != FPropertyAccess::Success)
488   Завершает вызов без значения
491 Если (NumChildHandles > 0)
493   Записывает в bHasProperties значение true
495   Цикл — for(uint32 ChildHandleIndex = 0; ChildHandleIndex < NumChildHandles; ++ChildHandleIndex)
497     Объявляет — TSharedPtr<IPropertyHandle> Handle = InPropertyHandle->GetChildHandle(ChildHandleIndex);
498     Если (Handle.IsValid())
500       Вызывает InPredicate(Handle.ToSharedRef())
501       Вызывает InVisitChildren(Handle.ToSharedRef(), InVisitChildren, InPredicate)
```

<a id="sym-339505"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 511 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0902(const TSharedRef<IPropertyHandle>& InPropertyHandle)
```

Лямбда AST · строки 511–590

```
510 Захват лямбды — [&TraitData]
512 Вызывает TraitData->PropertyHandles.Add(InPropertyHandle)
514 Объявляет — const TWeakPtr<FTraitStackDetailsData> WeakTraitData = TraitData.ToWeakPtr();
515 Объявляет — const TWeakPtr<IPropertyHandle> WeakPropertyHandle = InPropertyHandle.ToWeakPtr();
517 Вызывает InPropertyHandle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateLambda([WeakTraitData, WeakPropertyHandle](const FPropertyChangedEvent& InPropertyChangedEvent) { TSharedPtr<IPropertyHandle> PinnedPropertyHandle = WeakPropertyHandle.Pin(); if(!PinnedPropertyHandle.IsValid()) { return; } TSharedPtr<FTraitStackDetailsData> PinnedTraitData = WeakTraitData.Pin(); if(!PinnedTraitData.IsValid()) { return; } // Early out if the change type is interactive e.g. from dragging of a slier, to avoid recompilation spam // This will be followed by a ValueSet when finished if ((InPropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive) != 0) { return; } // Avoid VM recompilation for each Set Default Value URigVMController* Controller = PinnedTraitData->EdGraphNodes[0]->GetController(); FRigVMControllerCompileBracketScope CompileScope(Controller); PinnedPropertyHandle->EnumerateConstRawData([&PinnedTraitData, &PinnedPropertyHandle, Controller, &InPropertyChangedEvent](const void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { check(InNumDatas == PinnedTraitData->ScopedSharedDataInstances.Num()); check(InNumDatas == PinnedTraitData->EdGraphNodes.Num()); check(PinnedTraitData->ScopedSharedDataInstances.IsValidIndex(InDataIndex)); TWeakObjectPtr<UAnimNextEdGraphNode>& EdGraphNode = PinnedTraitData->EdGraphNodes[InDataIndex]; if (!EdGraphNode.IsValid()) { return true; } // Transform property path into pin path auto PropertyPathToPinPath = [](const TSharedPtr<IPropertyHandle>& InPropertyHandle, const TSharedPtr<FTraitStackDetailsData>& InTraitData, const UAnimNextEdGraphNode* InEdGraphNode) { // Transform property path into pin path FString PropertyPath(InPropertyHandle->GetPropertyPath()); // Replace delimiter FString PinPath = PropertyPath.Replace(TEXT("->"), TEXT(".")); // Replace array element delimiter PinPath = PinPath.Replace(TEXT("["), TEXT(".")); PinPath = PinPath.Replace(TEXT("]."), TEXT(".")); PinPath = PinPath.Replace(TEXT("]"), TEXT("")); // Replace struct root with trait root const FString RootPropertyPath(InTraitData->RootPropertyHandle->GetPropertyPath()); PinPath = PinPath.Replace(*RootPropertyPath, *InTraitData->Name.ToString()); // Prefix node path const FString NodePath = InEdGraphNode->GetModelNodePath(); const bool bIsTrait = InTraitData->Type == FCategoryDetailsData::EType::TraitStack; return bIsTrait ? (NodePath + TEXT(".") + InTraitData->Name.ToString() + TEXT(".") + PinPath) : (NodePath + TEXT(".") + PinPath); }; const FString PinPath = PropertyPathToPinPath(PinnedPropertyHandle, PinnedTraitData, EdGraphNode.Get()); if ((InPropertyChangedEvent.ChangeType & EPropertyChangeType::ResetToDefault) != 0) { Controller->ResetPinDefaultValue(PinPath); } else { const FProperty* Property = PinnedPropertyHandle->GetProperty(); const FString ValueStr = FRigVMStruct::ExportToFullyQualifiedText(Property, (uint8*)InRawData, false); Controller->SetPinDefaultValue(PinPath, ValueStr); } return true; }); }))
```

<a id="sym-339506"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0902::__anon94a26aac0a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 518 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0902::__anon94a26aac0a02(const FPropertyChangedEvent& InPropertyChangedEvent)
```

Лямбда AST · строки 518–589

```
517 Захват лямбды — [WeakTraitData, WeakPropertyHandle]
519 Объявляет — TSharedPtr<IPropertyHandle> PinnedPropertyHandle = WeakPropertyHandle.Pin();
520 Если (!PinnedPropertyHandle.IsValid())
522   Завершает вызов без значения
525 Объявляет — TSharedPtr<FTraitStackDetailsData> PinnedTraitData = WeakTraitData.Pin();
526 Если (!PinnedTraitData.IsValid())
528   Завершает вызов без значения
533 Если ((InPropertyChangedEvent.ChangeType & EPropertyChangeType::Interactive) != 0)
535   Завершает вызов без значения
539 Объявляет — URigVMController* Controller = PinnedTraitData->EdGraphNodes[0]->GetController();
540 Объявляет — FRigVMControllerCompileBracketScope CompileScope(Controller);
542 Вызывает PinnedPropertyHandle->EnumerateConstRawData([&PinnedTraitData, &PinnedPropertyHandle, Controller, &InPropertyChangedEvent](const void* InRawData, const int32 InDataIndex, const int32 InNumDatas) { check(InNumDatas == PinnedTraitData->ScopedSharedDataInstances.Num()); check(InNumDatas == PinnedTraitData->EdGraphNodes.Num()); check(PinnedTraitData->ScopedSharedDataInstances.IsValidIndex(InDataIndex)); TWeakObjectPtr<UAnimNextEdGraphNode>& EdGraphNode = PinnedTraitData->EdGraphNodes[InDataIndex]; if (!EdGraphNode.IsValid()) { return true; } // Transform property path into pin path auto PropertyPathToPinPath = [](const TSharedPtr<IPropertyHandle>& InPropertyHandle, const TSharedPtr<FTraitStackDetailsData>& InTraitData, const UAnimNextEdGraphNode* InEdGraphNode) { // Transform property path into pin path FString PropertyPath(InPropertyHandle->GetPropertyPath()); // Replace delimiter FString PinPath = PropertyPath.Replace(TEXT("->"), TEXT(".")); // Replace array element delimiter PinPath = PinPath.Replace(TEXT("["), TEXT(".")); PinPath = PinPath.Replace(TEXT("]."), TEXT(".")); PinPath = PinPath.Replace(TEXT("]"), TEXT("")); // Replace struct root with trait root const FString RootPropertyPath(InTraitData->RootPropertyHandle->GetPropertyPath()); PinPath = PinPath.Replace(*RootPropertyPath, *InTraitData->Name.ToString()); // Prefix node path const FString NodePath = InEdGraphNode->GetModelNodePath(); const bool bIsTrait = InTraitData->Type == FCategoryDetailsData::EType::TraitStack; return bIsTrait ? (NodePath + TEXT(".") + InTraitData->Name.ToString() + TEXT(".") + PinPath) : (NodePath + TEXT(".") + PinPath); }; const FString PinPath = PropertyPathToPinPath(PinnedPropertyHandle, PinnedTraitData, EdGraphNode.Get()); if ((InPropertyChangedEvent.ChangeType & EPropertyChangeType::ResetToDefault) != 0) { Controller->ResetPinDefaultValue(PinPath); } else { const FProperty* Property = PinnedPropertyHandle->GetProperty(); const FString ValueStr = FRigVMStruct::ExportToFullyQualifiedText(Property, (uint8*)InRawData, false); Controller->SetPinDefaultValue(PinPath, ValueStr); } return true; })
```

<a id="sym-339507"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0902::__anon94a26aac0a02::__anon94a26aac0b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 543 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0902::__anon94a26aac0a02::__anon94a26aac0b02(const void* InRawData, const int32 InDataIndex, const int32 InNumDatas)
```

Лямбда AST · строки 543–588

```
542 Захват лямбды — [&PinnedTraitData, &PinnedPropertyHandle, Controller, &InPropertyChangedEvent]
544 Вызывает check(InNumDatas == PinnedTraitData->ScopedSharedDataInstances.Num())
545 Вызывает check(InNumDatas == PinnedTraitData->EdGraphNodes.Num())
546 Вызывает check(PinnedTraitData->ScopedSharedDataInstances.IsValidIndex(InDataIndex))
548 Объявляет — TWeakObjectPtr<UAnimNextEdGraphNode>& EdGraphNode = PinnedTraitData->EdGraphNodes[InDataIndex];
549 Если (!EdGraphNode.IsValid())
551   Возвращает true
555 Объявляет — auto PropertyPathToPinPath = [](const TSharedPtr<IPropertyHandle>& InPropertyHandle, const TSharedPtr<FTraitStackDetailsData>& InTraitData, const UAnimNextEdGraphNode* InEdGraphNode) { // Transform property path into pin path FString PropertyPath(InPropertyHandle->GetPropertyPath()); // Replace delimiter FString PinPath = PropertyPath.Replace(TEXT("->"), TEXT(".")); // Replace array element delimiter PinPath = PinPath.Replace(TEXT("["), TEXT(".")); PinPath = PinPath.Replace(TEXT("]."), TEXT(".")); PinPath = PinPath.Replace(TEXT("]"), TEXT("")); // Replace struct root with trait root const FString RootPropertyPath(InTraitData->RootPropertyHandle->GetPropertyPath()); PinPath = PinPath.Replace(*RootPropertyPath, *InTraitData->Name.ToString()); // Prefix node path const FString NodePath = InEdGraphNode->GetModelNodePath(); const bool bIsTrait = InTraitData->Type == FCategoryDetailsData::EType::TraitStack; return bIsTrait ? (NodePath + TEXT(".") + InTraitData->Name.ToString() + TEXT(".") + PinPath) : (NodePath + TEXT(".") + PinPath); };
575 Объявляет — const FString PinPath = PropertyPathToPinPath(PinnedPropertyHandle, PinnedTraitData, EdGraphNode.Get());
576 Если ((InPropertyChangedEvent.ChangeType & EPropertyChangeType::ResetToDefault) != 0)
578   Вызывает Controller->ResetPinDefaultValue(PinPath)
580 Иначе
582   Объявляет — const FProperty* Property = PinnedPropertyHandle->GetProperty();
583   Объявляет — const FString ValueStr = FRigVMStruct::ExportToFullyQualifiedText(Property, (uint8*)InRawData, false);
584   Вызывает Controller->SetPinDefaultValue(PinPath, ValueStr)
587 Возвращает true
```

<a id="sym-339508"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0902::__anon94a26aac0a02::__anon94a26aac0b02::__anon94a26aac0c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 556 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0902::__anon94a26aac0a02::__anon94a26aac0b02::__anon94a26aac0c02(const TSharedPtr<IPropertyHandle>& InPropertyHandle, const TSharedPtr<FTraitStackDetailsData>& InTraitData, const UAnimNextEdGraphNode* InEdGraphNode)
```

Лямбда AST · строки 556–573

```
555 Захват лямбды — []
558 Объявляет — FString PropertyPath(InPropertyHandle->GetPropertyPath());
561 Объявляет — FString PinPath = PropertyPath.Replace(TEXT("->"), TEXT("."));
563 Записывает в PinPath значение PinPath.Replace(TEXT("["), TEXT("."))
564 Записывает в PinPath значение PinPath.Replace(TEXT("]."), TEXT("."))
565 Записывает в PinPath значение PinPath.Replace(TEXT("]"), TEXT(""))
567 Объявляет — const FString RootPropertyPath(InTraitData->RootPropertyHandle->GetPropertyPath());
568 Записывает в PinPath значение PinPath.Replace(*RootPropertyPath, *InTraitData->Name.ToString())
570 Объявляет — const FString NodePath = InEdGraphNode->GetModelNodePath();
571 Объявляет — const bool bIsTrait = InTraitData->Type == FCategoryDetailsData::EType::TraitStack;
572 Возвращает bIsTrait ? (NodePath + TEXT(".") + InTraitData->Name.ToString() + TEXT(".") + PinPath) : (NodePath + TEXT(".") + PinPath)
```

<a id="sym-339509"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 600 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory(IDetailLayoutBuilder & DetailBuilder,const TSharedPtr<FRigVMNodeDetailsData> & RigVMTypeData)
```

AST · строки 600–669

```
602 Если (RigVMTypeData == nullptr)
604   Завершает вызов без значения
607 Вызывает check(RigVMTypeData->MemoryStorages.Num() > 0)
608 Вызывает check(RigVMTypeData->MemoryStorages.Num() == RigVMTypeData->EdGraphNodes.Num())
611 Объявляет — const FName CategoryName = (RigVMTypeData->EdGraphNodes.Num() == 1) ? RigVMTypeData->Name : *FString::Printf(TEXT("%s (% d)"), *RigVMTypeData->Name.ToString(), RigVMTypeData->EdGraphNodes.Num());
615 Объявляет — IDetailCategoryBuilder& ParameterCategory = DetailBuilder.EditCategory(CategoryName, FText::GetEmpty(), ECategoryPriority::Default);
617 Перебор — for (const FName& TemplateModelPinName : RigVMTypeData->ModelPinsNamesToDisplay)
619   Объявляет — FAddPropertyParams AddPropertyParams;
620   Объявляет — IDetailPropertyRow* DetailPropertyRow = ParameterCategory.AddExternalStructureProperty(MakeShared<TInstancedPropertyBagStructureDataProvider<FRigVMMemoryStorageStruct>>(RigVMTypeData->MemoryStorages), TemplateModelPinName, EPropertyLocation::Default, AddPropertyParams);
622   Если (!DetailPropertyRow)
624     Переходит к следующей итерации — continue;
627   Если (TSharedPtr<IPropertyHandle> Handle = DetailPropertyRow->GetPropertyHandle(); Handle.IsValid())
629     Объявляет — const TWeakPtr<FRigVMNodeDetailsData> RigVMTypeDataWeak = RigVMTypeData.ToWeakPtr();
631     Объявляет — const auto UpdatePinDefaultValue = [RigVMTypeDataWeak, TemplateModelPinName](const FPropertyChangedEvent& InEvent) { if (const TSharedPtr<FRigVMNodeDetailsData> RigVMTypeData = RigVMTypeDataWeak.Pin()) { // Avoid VM recompilation for each Set Default Value FRigVMControllerCompileBracketScope CompileScope(RigVMTypeData->EdGraphNodes[0]->GetController()); const int32 NumInstances = RigVMTypeData->MemoryStorages.Num(); for (int32 InstanceIndex = 0; InstanceIndex < NumInstances; InstanceIndex++) { TWeakObjectPtr<UAnimNextEdGraphNode> EdGraphNode = RigVMTypeData->EdGraphNodes[InstanceIndex]; if (EdGraphNode.IsValid()) { const FString ValueStr = RigVMTypeData->MemoryStorages[InstanceIndex].Get()->GetDataAsStringByName(TemplateModelPinName); const TArray<FString>& ModelPinPaths = RigVMTypeData->ModelPinPaths[InstanceIndex]; for (const FString& PinPath : ModelPinPaths) { const FString ModelPinName = FString::Printf(TEXT(".%s"), *TemplateModelPinName.ToString()); if (PinPath.EndsWith(ModelPinName, ESearchCase::CaseSensitive)) { EdGraphNode->GetController()->SetPinDefaultValue(PinPath, ValueStr); break; } } // Editing some properties can cause pin-regeneration (e.g. via traits GetProgrammaticPins) so repopulate the node // TODO: We could probably constrain this with metadata in case this is too disruptive EdGraphNode->GetController()->RepopulatePinsOnNode(EdGraphNode->GetModelNode()); } } } };
665     Вызывает Handle->SetOnPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateLambda(UpdatePinDefaultValue))
666     Вызывает Handle->SetOnChildPropertyValueChangedWithData(TDelegate<void(const FPropertyChangedEvent&)>::CreateLambda(UpdatePinDefaultValue))
```

<a id="sym-339510"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 632 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory::__anon94a26aac0d02(const FPropertyChangedEvent& InEvent)
```

Лямбда AST · строки 632–663

```
631 Захват лямбды — [RigVMTypeDataWeak, TemplateModelPinName]
633 Если (const TSharedPtr<FRigVMNodeDetailsData> RigVMTypeData = RigVMTypeDataWeak.Pin())
636   Объявляет — FRigVMControllerCompileBracketScope CompileScope(RigVMTypeData->EdGraphNodes[0]->GetController());
638   Объявляет — const int32 NumInstances = RigVMTypeData->MemoryStorages.Num();
639   Цикл — for (int32 InstanceIndex = 0; InstanceIndex < NumInstances; InstanceIndex++)
641     Объявляет — TWeakObjectPtr<UAnimNextEdGraphNode> EdGraphNode = RigVMTypeData->EdGraphNodes[InstanceIndex];
642     Если (EdGraphNode.IsValid())
644       Объявляет — const FString ValueStr = RigVMTypeData->MemoryStorages[InstanceIndex].Get()->GetDataAsStringByName(TemplateModelPinName);
646       Объявляет — const TArray<FString>& ModelPinPaths = RigVMTypeData->ModelPinPaths[InstanceIndex];
647       Перебор — for (const FString& PinPath : ModelPinPaths)
649         Объявляет — const FString ModelPinName = FString::Printf(TEXT(".%s"), *TemplateModelPinName.ToString());
650         Если (PinPath.EndsWith(ModelPinName, ESearchCase::CaseSensitive))
652           Вызывает EdGraphNode->GetController()->SetPinDefaultValue(PinPath, ValueStr)
653           Выходит из ближайшего цикла или switch — break;
659       Вызывает EdGraphNode->GetController()->RepopulatePinsOnNode(EdGraphNode->GetModelNode())
```

<a id="sym-339511"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateMemoryStorage

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 671 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateMemoryStorage(const TArray<TWeakObjectPtr<URigVMPin>> & ModelPinsToDisplay,FRigVMMemoryStorageStruct & MemoryStorage)
```

AST · строки 671–695

```
673 Объявляет — TArray<FRigVMPropertyDescription> PropertyDescriptions;
674 Вызывает PropertyDescriptions.Reserve(ModelPinsToDisplay.Num())
676 Перебор — for (const TWeakObjectPtr<URigVMPin>& ModelPin : ModelPinsToDisplay)
678   Если (ModelPin.IsValid())
680     Объявляет — FRigVMPropertyDescription& PropertyDesc = PropertyDescriptions.AddDefaulted_GetRef();
682     Записывает в PropertyDesc.Name значение ModelPin->GetFName()
683     Записывает в PropertyDesc.Property значение nullptr
684     Записывает в PropertyDesc.CPPType значение ModelPin->GetCPPType()
685     Записывает в PropertyDesc.CPPTypeObject значение ModelPin->GetCPPTypeObject()
686     Если (ModelPin->IsArray())
688       Вызывает PropertyDesc.Containers.Add(EPinContainerType::Array)
690     Записывает в PropertyDesc.DefaultValue значение ModelPin->GetDefaultValue()
694 Вызывает MemoryStorage.AddProperties(PropertyDescriptions)
```

<a id="sym-339512"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetNodeForLayout

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 698 · function

```
URigVMNode * UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetNodeForLayout() const
```

Возвращает результат WeakModelNode.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 698–701

```
700 Возвращает WeakModelNode.Get()
```

<a id="sym-339513"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetNodeLayout

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 703 · function

```
const FRigVMNodeLayout * UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetNodeLayout() const
```

AST · строки 703–711

```
705 Если (const URigVMNode* Node = GetNodeForLayout())
707   Записывает в CachedNodeLayout значение Node->GetNodeLayout(true)
708   Возвращает &CachedNodeLayout.GetValue()
710 Возвращает nullptr
```

<a id="sym-339514"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetUncategorizedPins

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 713 · function

```
TArray<FString> UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetUncategorizedPins() const
```

AST · строки 713–752

```
715 Если (const URigVMNode* Node = GetNodeForLayout())
717   Операция — struct Local { static void VisitPinRecursively(URigVMPin* InPin, TArray<FString>& OutPinPaths) { if(InPin->IsExecuteContext()) { return; } if(InPin->GetDirection() != ERigVMPinDirection::Input && InPin->GetDirection() != ERigVMPinDirection::Visible) { return; } if(!InPin->GetCategory().IsEmpty()) { return; } OutPinPaths.Add(InPin->GetSegmentPath(true)); for (URigVMPin* SubPin : InPin->GetSubPins()) { VisitPinRecursively(SubPin, OutPinPaths); } } }
743   Объявляет — TArray<FString> PinPaths;
744   Перебор — for (URigVMPin* Pin : Node->GetPins())
746     Вызывает Local::VisitPinRecursively(Pin, PinPaths)
749   Возвращает PinPaths
751 Возвращает TArray<FString>()
```

<a id="sym-339515"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetUncategorizedPins::Local::VisitPinRecursively

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 719 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetUncategorizedPins::Local::VisitPinRecursively(URigVMPin * InPin,TArray<FString> & OutPinPaths)
```

AST · строки 719–740

```
721 Если (InPin->IsExecuteContext())
723   Завершает вызов без значения
725 Если (InPin->GetDirection() != ERigVMPinDirection::Input && InPin->GetDirection() != ERigVMPinDirection::Visible)
728   Завершает вызов без значения
730 Если (!InPin->GetCategory().IsEmpty())
732   Завершает вызов без значения
735 Вызывает OutPinPaths.Add(InPin->GetSegmentPath(true))
736 Перебор — for (URigVMPin* SubPin : InPin->GetSubPins())
738   Вызывает VisitPinRecursively(SubPin, OutPinPaths)
```

<a id="sym-339516"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 754 · function

```
TArray<FRigVMPinCategory> UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinCategories() const
```

AST · строки 754–761

```
756 Если (const FRigVMNodeLayout* NodeLayout = GetNodeLayout())
758   Возвращает NodeLayout->Categories
760 Возвращает TArray<FRigVMPinCategory>()
```

<a id="sym-339517"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 763 · function

```
FString UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinCategory(FString InPinPath) const
```

AST · строки 763–774

```
765 Если (const URigVMNode* Node = GetNodeForLayout())
767   Если (const URigVMPin* Pin = Node->FindPin(InPinPath))
769     Возвращает Pin->GetCategory()
773 Возвращает FString()
```

<a id="sym-339518"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinIndexInCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 776 · function

```
int32 UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinIndexInCategory(FString InPinPath) const
```

AST · строки 776–786

```
778 Если (const URigVMNode* Node = GetNodeForLayout())
780   Если (const URigVMPin* Pin = Node->FindPin(InPinPath))
782     Возвращает Pin->GetIndexInCategory()
785 Возвращает INDEX_NONE
```

<a id="sym-339519"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinLabel

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 788 · function

```
FString UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinLabel(FString InPinPath) const
```

AST · строки 788–798

```
790 Если (const FRigVMNodeLayout* NodeLayout = GetNodeLayout())
792   Если (const FString* DisplayName = NodeLayout->FindDisplayName(InPinPath))
794     Возвращает *DisplayName
797 Возвращает FString()
```

<a id="sym-339520"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 800 · function

```
FLinearColor UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinColor(FString InPinPath) const
```

AST · строки 800–817

```
802 Если (WeakRigVMClientHost.IsValid())
804   Если (const URigVMNode* Node = GetNodeForLayout())
806     Если (const URigVMPin* Pin = Node->FindPin(InPinPath))
808       Если (const URigVMEdGraphSchema* Schema = Cast<URigVMEdGraphSchema>(WeakRigVMClientHost->GetRigVMEdGraphSchemaClass()->GetDefaultObject()))
810         Объявляет — const FEdGraphPinType PinType = RigVMTypeUtils::PinTypeFromCPPType(*Pin->GetCPPType(), Pin->GetCPPTypeObject());
811         Возвращает Schema->GetPinTypeColor(PinType)
816 Возвращает FLinearColor::White
```

<a id="sym-339521"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 819 · function

```
const FSlateBrush * UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinIcon(FString InPinPath) const
```

AST · строки 819–830

```
821 Если (const URigVMNode* Node = GetNodeForLayout())
823   Если (const URigVMPin* Pin = Node->FindPin(InPinPath))
825     Объявляет — const FEdGraphPinType PinType = RigVMTypeUtils::PinTypeFromCPPType(*Pin->GetCPPType(), Pin->GetCPPTypeObject());
826     Возвращает FBlueprintEditorUtils::GetIconFromPin(PinType, /* bIsLarge = */ false)
829 Возвращает nullptr
```

<a id="sym-339522"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleCategoryAdded

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 832 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleCategoryAdded(FString InCategory)
```

AST · строки 832–845

```
834 Если (WeakRigVMClientHost.IsValid())
836   Если (const URigVMNode* Node = GetNodeForLayout())
838     Если (URigVMController* Controller = WeakRigVMClientHost->GetController(Node->GetGraph()))
840       Вызывает Controller->AddEmptyPinCategory(Node->GetFName(), InCategory)
841       Вызывает CachedNodeLayout.Reset()
```

<a id="sym-339523"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleCategoryRemoved

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 847 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleCategoryRemoved(FString InCategory)
```

AST · строки 847–860

```
849 Если (WeakRigVMClientHost.IsValid())
851   Если (const URigVMNode* Node = GetNodeForLayout())
853     Если (URigVMController* Controller = WeakRigVMClientHost->GetController(Node->GetGraph()))
855       Вызывает Controller->RemovePinCategory(Node->GetFName(), InCategory)
856       Вызывает CachedNodeLayout.Reset()
```

<a id="sym-339524"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleCategoryRenamed

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 862 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleCategoryRenamed(FString InOldCategory,FString InNewCategory)
```

AST · строки 862–875

```
864 Если (WeakRigVMClientHost.IsValid())
866   Если (const URigVMNode* Node = GetNodeForLayout())
868     Если (URigVMController* Controller = WeakRigVMClientHost->GetController(Node->GetGraph()))
870       Вызывает Controller->RenamePinCategory(Node->GetFName(), InOldCategory, InNewCategory)
871       Вызывает CachedNodeLayout.Reset()
```

<a id="sym-339525"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandlePinCategoryChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 877 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandlePinCategoryChanged(FString InPinPath,FString InCategory)
```

AST · строки 877–893

```
879 Если (WeakRigVMClientHost.IsValid())
881   Если (const URigVMNode* Node = GetNodeForLayout())
883     Если (const URigVMPin* Pin = Node->FindPin(InPinPath))
885       Если (URigVMController* Controller = WeakRigVMClientHost->GetController(Node->GetGraph()))
887         Вызывает Controller->SetPinCategory(Pin->GetPinPath(), InCategory)
888         Вызывает CachedNodeLayout.Reset()
```

<a id="sym-339526"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandlePinLabelChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 895 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandlePinLabelChanged(FString InPinPath,FString InNewLabel)
```

AST · строки 895–911

```
897 Если (WeakRigVMClientHost.IsValid())
899   Если (const URigVMNode* Node = GetNodeForLayout())
901     Если (const URigVMPin* Pin = Node->FindPin(InPinPath))
903       Если (URigVMController* Controller = WeakRigVMClientHost->GetController(Node->GetGraph()))
905         Вызывает Controller->SetPinDisplayName(Pin->GetPinPath(), InNewLabel)
906         Вызывает CachedNodeLayout.Reset()
```

<a id="sym-339527"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandlePinIndexInCategoryChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 913 · function

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandlePinIndexInCategoryChanged(FString InPinPath,int32 InIndexInCategory)
```

AST · строки 913–929

```
915 Если (WeakRigVMClientHost.IsValid())
917   Если (const URigVMNode* Node = GetNodeForLayout())
919     Если (const URigVMPin* Pin = Node->FindPin(InPinPath))
921       Если (URigVMController* Controller = WeakRigVMClientHost->GetController(Node->GetGraph()))
923         Вызывает Controller->SetPinIndexInCategory(Pin->GetPinPath(), InIndexInCategory)
924         Вызывает CachedNodeLayout.Reset()
```

<a id="sym-339528"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 932 · function

```
bool UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::ValidateName(FString InNewName,FText & OutErrorMessage)
```

AST · строки 932–969

```
934 Если (InNewName.IsEmpty())
936   Записывает в OutErrorMessage значение LOCTEXT("EmptyNamesAreNotAllowed", "Empty names are not allowed.")
937   Возвращает false
940 Если (FChar::IsDigit(InNewName[0]))
942   Записывает в OutErrorMessage значение LOCTEXT("NamesCannotStartWithADigit", "Names cannot start with a digit.")
943   Возвращает false
946 Цикл — for (int32 i = 0; i < InNewName.Len(); ++i)
948   Объявляет — TCHAR& C = InNewName[i];
950   Объявляет — const bool bGoodChar = FChar::IsAlpha(C) || // Any letter (C == '_') || (C == '-') || (C == ' ') || // _ - space anytime FChar::IsDigit(C);
954   Если (!bGoodChar)
956     Объявляет — const FText Character = FText::FromString(InNewName.Mid(i, 1));
957     Записывает в OutErrorMessage значение FText::Format(LOCTEXT("CharacterNotAllowedFormat", "'{0}' not allowed."), Character)
958     Возвращает false
962 Если (InNewName.Len() > 100)
964   Записывает в OutErrorMessage значение LOCTEXT("NameIsTooLong", "Name is too long.")
965   Возвращает false
968 Возвращает true
```

<a id="sym-339529"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidateCategoryName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 971 · function

```
bool UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidateCategoryName(FString InCategoryPath,FString InNewName,FText & OutErrorMessage)
```

AST · строки 971–995

```
973 Если (!ValidateName(InNewName, OutErrorMessage))
975   Возвращает false
977 Если (const URigVMNode* Node = GetNodeForLayout())
979   Объявляет — const FString ParentCategory = Node->GetParentPinCategory(InCategoryPath);
980   Если (!ParentCategory.IsEmpty())
982     Объявляет — const TArray<FString> SiblingCategories = Node->GetSubPinCategories(ParentCategory);
983     Объявляет — const FString NewNameSuffix = TEXT("|") + InNewName;
984     Если (SiblingCategories.ContainsByPredicate([InNewName, NewNameSuffix](const FString& Category) { return Category.Equals(InNewName, ESearchCase::IgnoreCase) || Category.EndsWith(NewNameSuffix, ESearchCase::IgnoreCase); }))
989       Записывает в OutErrorMessage значение LOCTEXT("NameIsAlreadyUsed", "Duplicate name.")
990       Возвращает false
994 Возвращает true
```

<a id="sym-339530"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidateCategoryName::__anon94a26aac0e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 985 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidateCategoryName::__anon94a26aac0e02(const FString& Category)
```

Лямбда AST · строки 985–987

```
984 Захват лямбды — [InNewName, NewNameSuffix]
986 Возвращает Category.Equals(InNewName, ESearchCase::IgnoreCase) || Category.EndsWith(NewNameSuffix, ESearchCase::IgnoreCase)
```

<a id="sym-339531"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidatePinDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 997 · function

```
bool UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidatePinDisplayName(FString InPinPath,FString InNewName,FText & OutErrorMessage)
```

AST · строки 997–1036

```
999 Если (!ValidateName(InNewName, OutErrorMessage))
1001   Возвращает false
1003 Если (const URigVMNode* Node = GetNodeForLayout())
1005   Если (const URigVMPin* Pin = Node->FindPin(InPinPath))
1007     Объявляет — const FString Category = Pin->GetCategory();
1008     Если (!Category.IsEmpty())
1010       Объявляет — const TArray<URigVMPin*> PinsInCategory = Node->GetPinsForCategory(Category);
1011       Если (PinsInCategory.ContainsByPredicate([InNewName](const URigVMPin* PinInCategory) { return PinInCategory->GetDisplayName().ToString().Equals(InNewName, ESearchCase::IgnoreCase); }))
1016         Записывает в OutErrorMessage значение LOCTEXT("NameIsAlreadyUsedInCategory", "Duplicate name (category).")
1017         Возвращает false
1021     Если (const URigVMPin* ParentPin = Pin->GetParentPin())
1023       Объявляет — const TArray<URigVMPin*> SubPins = ParentPin->GetSubPins();
1024       Если (SubPins.ContainsByPredicate([InNewName](const URigVMPin* SubPin) { return SubPin->GetDisplayName().ToString().Equals(InNewName, ESearchCase::IgnoreCase); }))
1029         Записывает в OutErrorMessage значение LOCTEXT("NameIsAlreadyUsedWithinPin", "Duplicate name (parent pin).")
1030         Возвращает false
1035 Возвращает true
```

<a id="sym-339532"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidatePinDisplayName::__anon94a26aac0f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 1012 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidatePinDisplayName::__anon94a26aac0f02(const URigVMPin* PinInCategory)
```

Лямбда AST · строки 1012–1014

```
1011 Захват лямбды — [InNewName]
1013 Возвращает PinInCategory->GetDisplayName().ToString().Equals(InNewName, ESearchCase::IgnoreCase)
```

<a id="sym-339533"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidatePinDisplayName::__anon94a26aac1002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 1025 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidatePinDisplayName::__anon94a26aac1002(const URigVMPin* SubPin)
```

Лямбда AST · строки 1025–1027

```
1024 Захват лямбды — [InNewName]
1026 Возвращает SubPin->GetDisplayName().ToString().Equals(InNewName, ESearchCase::IgnoreCase)
```

<a id="sym-339534"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetNodeLayoutHash

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.cpp, строка 1038 · function

```
uint32 UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetNodeLayoutHash() const
```

AST · строки 1038–1051

```
1040 Объявляет — uint32 Hash = 0;
1041 Если (const FRigVMNodeLayout* Layout = GetNodeLayout())
1043   Записывает в Hash значение HashCombine(Hash, GetTypeHash(*Layout))
1045 Объявляет — const TArray<FString> UncategorizedPins = GetUncategorizedPins();
1046 Перебор — for(const FString& UncategorizedPin : UncategorizedPins)
1048   Записывает в Hash значение HashCombine(Hash, GetTypeHash(UncategorizedPin))
1050 Возвращает Hash
```

<a id="sym-339535"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FAnimNextEdGraphNodeCustomization

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 31 · prototype

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FAnimNextEdGraphNodeCustomization()
```

Явное объявление · строки 31–31

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339536"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FAnimNextEdGraphNodeCustomization

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 32 · prototype

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FAnimNextEdGraphNodeCustomization(const TWeakPtr<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditorWeak)
```

[Разбор связанной реализации](symbols-0340.md#sym-339487)

<a id="sym-339537"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 38 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0340.md#sym-339489)

Комментарий исходника

```
Called when details should be customized
```

<a id="sym-339538"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PendingDelete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 40 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PendingDelete()
```

[Разбор связанной реализации](symbols-0340.md#sym-339488)

Комментарий исходника

```
Called when no longer used and will be deleted
```

<a id="sym-339539"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FCategoryDetailsData::FCategoryDetailsData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 55 · prototype

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FCategoryDetailsData::FCategoryDetailsData()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339540"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FCategoryDetailsData::FCategoryDetailsData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 56 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FCategoryDetailsData::FCategoryDetailsData(EType InType)
```

AST · строки 56–59

```
57 Инициализирует — : Type(InType)
58 Пустое тело функции.
```

<a id="sym-339541"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FCategoryDetailsData::FCategoryDetailsData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 60 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FCategoryDetailsData::FCategoryDetailsData(EType InType,const FName & InName)
```

AST · строки 60–64

```
61 Инициализирует — : Type(InType) , Name(InName)
63 Пустое тело функции.
```

<a id="sym-339542"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FTraitStackDetailsData::FTraitStackDetailsData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 73 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FTraitStackDetailsData::FTraitStackDetailsData()
```

AST · строки 73–76

```
74 Инициализирует — : FCategoryDetailsData(FCategoryDetailsData::EType::TraitStack)
75 Пустое тело функции.
```

<a id="sym-339543"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FTraitStackDetailsData::FTraitStackDetailsData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 77 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FTraitStackDetailsData::FTraitStackDetailsData(const FName InName,int32 InInstanceIndex)
```

AST · строки 77–81

```
78 Инициализирует — : FCategoryDetailsData(FCategoryDetailsData::EType::TraitStack, InName) , InstanceIndex(InInstanceIndex)
80 Пустое тело функции.
```

<a id="sym-339544"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FRigVMNodeDetailsData::FRigVMNodeDetailsData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 92 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FRigVMNodeDetailsData::FRigVMNodeDetailsData()
```

AST · строки 92–95

```
93 Инициализирует — : FCategoryDetailsData(FCategoryDetailsData::EType::RigVMNode)
94 Пустое тело функции.
```

<a id="sym-339545"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FRigVMNodeDetailsData::FRigVMNodeDetailsData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 96 · function

```
UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::FRigVMNodeDetailsData::FRigVMNodeDetailsData(const FName InName)
```

AST · строки 96–99

```
97 Инициализирует — : FCategoryDetailsData(FCategoryDetailsData::EType::RigVMNode, InName)
98 Пустое тело функции.
```

<a id="sym-339546"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeObjects

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 106 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::CustomizeObjects(IDetailLayoutBuilder & DetailBuilder,const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0340.md#sym-339492)

<a id="sym-339547"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateTraitData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 108 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateTraitData(UAnimNextEdGraphNode * EdGraphNode,TArray<TSharedPtr<FCategoryDetailsData>> & CategoryDetailsData)
```

[Разбор связанной реализации](symbols-0340.md#sym-339497)

<a id="sym-339548"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateRigVMData

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 109 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateRigVMData(UAnimNextEdGraphNode * EdGraphNode,TArray<TSharedPtr<FCategoryDetailsData>> & CategoryDetailsData)
```

[Разбор связанной реализации](symbols-0340.md#sym-339499)

<a id="sym-339549"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 111 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory(IDetailLayoutBuilder & DetailBuilder,const TSharedPtr<FCategoryDetailsData> & CategoryDetailsData)
```

[Разбор связанной реализации](symbols-0340.md#sym-339501)

<a id="sym-339550"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 112 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory(IDetailLayoutBuilder & DetailBuilder,const TSharedPtr<FTraitStackDetailsData> & TraitData)
```

[Разбор связанной реализации](symbols-0340.md#sym-339502)

<a id="sym-339551"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 113 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::PopulateCategory(IDetailLayoutBuilder & DetailBuilder,const TSharedPtr<FRigVMNodeDetailsData> & RigVMTypeData)
```

[Разбор связанной реализации](symbols-0340.md#sym-339509)

<a id="sym-339552"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateMemoryStorage

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 115 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GenerateMemoryStorage(const TArray<TWeakObjectPtr<URigVMPin>> & ModelPinsToDisplay,FRigVMMemoryStorageStruct & MemoryStorage)
```

[Разбор связанной реализации](symbols-0340.md#sym-339511)

<a id="sym-339553"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetNodeForLayout

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 117 · prototype

```
URigVMNode * UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetNodeForLayout() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339512)

<a id="sym-339554"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetNodeLayout

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 118 · prototype

```
const FRigVMNodeLayout * UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetNodeLayout() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339513)

<a id="sym-339555"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetUncategorizedPins

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 119 · prototype

```
TArray<FString> UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetUncategorizedPins() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339514)

<a id="sym-339556"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinCategories

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 120 · prototype

```
TArray<FRigVMPinCategory> UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinCategories() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339516)

<a id="sym-339557"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 121 · prototype

```
FString UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinCategory(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339517)

<a id="sym-339558"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinIndexInCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 122 · prototype

```
int32 UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinIndexInCategory(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339518)

<a id="sym-339559"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinLabel

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 123 · prototype

```
FString UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinLabel(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339519)

<a id="sym-339560"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 124 · prototype

```
FLinearColor UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinColor(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339520)

<a id="sym-339561"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 125 · prototype

```
const FSlateBrush * UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetPinIcon(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339521)

<a id="sym-339562"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleCategoryAdded

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 126 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleCategoryAdded(FString InCategory)
```

[Разбор связанной реализации](symbols-0340.md#sym-339522)

<a id="sym-339563"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleCategoryRemoved

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 127 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleCategoryRemoved(FString InCategory)
```

[Разбор связанной реализации](symbols-0340.md#sym-339523)

<a id="sym-339564"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleCategoryRenamed

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 128 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleCategoryRenamed(FString InOldCategory,FString InNewCategory)
```

[Разбор связанной реализации](symbols-0340.md#sym-339524)

<a id="sym-339565"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandlePinCategoryChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 129 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandlePinCategoryChanged(FString InPinPath,FString InCategory)
```

[Разбор связанной реализации](symbols-0340.md#sym-339525)

<a id="sym-339566"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandlePinLabelChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 130 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandlePinLabelChanged(FString InPinPath,FString InNewLabel)
```

[Разбор связанной реализации](symbols-0340.md#sym-339526)

<a id="sym-339567"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandlePinIndexInCategoryChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 131 · prototype

```
void UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandlePinIndexInCategoryChanged(FString InPinPath,int32 InIndexInCategory)
```

[Разбор связанной реализации](symbols-0340.md#sym-339527)

<a id="sym-339568"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 132 · prototype

```
bool UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::ValidateName(FString InNewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0340.md#sym-339528)

<a id="sym-339569"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidateCategoryName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 133 · prototype

```
bool UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidateCategoryName(FString InCategoryPath,FString InNewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0340.md#sym-339529)

<a id="sym-339570"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidatePinDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 134 · prototype

```
bool UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::HandleValidatePinDisplayName(FString InPinPath,FString InNewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0340.md#sym-339531)

<a id="sym-339571"></a>

## UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetNodeLayoutHash

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEdGraphNodeCustomization.h, строка 135 · prototype

```
uint32 UE::UAF::Editor::FAnimNextEdGraphNodeCustomization::GetNodeLayoutHash() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339534)

<a id="sym-339572"></a>

## UAssetDefinition_AnimNextVariableEntry::GetObjectDisplayNameText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.cpp, строка 9 · function

```
FText UAssetDefinition_AnimNextVariableEntry::GetObjectDisplayNameText(UObject * Object) const
```

AST · строки 9–13

```
11 Объявляет — UUAFRigVMAssetEntry* Parameter = CastChecked<UUAFRigVMAssetEntry>(Object);
12 Возвращает Parameter->GetDisplayName()
```

<a id="sym-339573"></a>

## UAssetDefinition_AnimNextEventGraphEntry::GetObjectDisplayNameText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.cpp, строка 15 · function

```
FText UAssetDefinition_AnimNextEventGraphEntry::GetObjectDisplayNameText(UObject * Object) const
```

AST · строки 15–19

```
17 Объявляет — UUAFRigVMAssetEntry* Variable = CastChecked<UUAFRigVMAssetEntry>(Object);
18 Возвращает Variable->GetDisplayName()
```

<a id="sym-339574"></a>

## UAssetDefinition_AnimNextSharedVariablesEntry::GetObjectDisplayNameText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.cpp, строка 21 · function

```
FText UAssetDefinition_AnimNextSharedVariablesEntry::GetObjectDisplayNameText(UObject * Object) const
```

AST · строки 21–25

```
23 Объявляет — UUAFSharedVariablesEntry* SharedVariables = CastChecked<UUAFSharedVariablesEntry>(Object);
24 Возвращает SharedVariables->GetDisplayName()
```

<a id="sym-339575"></a>

## UAssetDefinition_AnimNextVariableEntry::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.h, строка 20 · function

```
FText UAssetDefinition_AnimNextVariableEntry::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "UAFVariable", "Variable". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает LOCTEXT("UAFVariable", "Variable")
```

<a id="sym-339576"></a>

## UAssetDefinition_AnimNextVariableEntry::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.h, строка 21 · function

```
FLinearColor UAssetDefinition_AnimNextVariableEntry::GetAssetColor() const
```

AST · строки 21–21

```
21 Возвращает FLinearColor(FColor(128,64,64))
```

<a id="sym-339577"></a>

## UAssetDefinition_AnimNextVariableEntry::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.h, строка 22 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimNextVariableEntry::GetAssetClass() const
```

Возвращает результат UAnimNextVariableEntry::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–22

```
22 Возвращает UAnimNextVariableEntry::StaticClass()
```

<a id="sym-339578"></a>

## UAssetDefinition_AnimNextVariableEntry::GetObjectDisplayNameText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.h, строка 23 · prototype

```
FText UAssetDefinition_AnimNextVariableEntry::GetObjectDisplayNameText(UObject * Object) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339572)

<a id="sym-339579"></a>

## UAssetDefinition_AnimNextEventGraphEntry::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.h, строка 33 · function

```
FText UAssetDefinition_AnimNextEventGraphEntry::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "UAFEventGraphEntry", "Event Graph". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает LOCTEXT("UAFEventGraphEntry", "Event Graph")
```

<a id="sym-339580"></a>

## UAssetDefinition_AnimNextEventGraphEntry::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.h, строка 34 · function

```
FLinearColor UAssetDefinition_AnimNextEventGraphEntry::GetAssetColor() const
```

AST · строки 34–34

```
34 Возвращает FLinearColor(FColor(128,64,64))
```

<a id="sym-339581"></a>

## UAssetDefinition_AnimNextEventGraphEntry::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.h, строка 35 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimNextEventGraphEntry::GetAssetClass() const
```

Возвращает результат UAnimNextEventGraphEntry::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает UAnimNextEventGraphEntry::StaticClass()
```

<a id="sym-339582"></a>

## UAssetDefinition_AnimNextEventGraphEntry::GetObjectDisplayNameText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.h, строка 36 · prototype

```
FText UAssetDefinition_AnimNextEventGraphEntry::GetObjectDisplayNameText(UObject * Object) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339573)

<a id="sym-339583"></a>

## UAssetDefinition_AnimNextSharedVariablesEntry::GetAssetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.h, строка 46 · function

```
FText UAssetDefinition_AnimNextSharedVariablesEntry::GetAssetDisplayName() const
```

Возвращает результат LOCTEXT с аргументами "UAFSharedVariablesEntry", "Shared Variables". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает LOCTEXT("UAFSharedVariablesEntry", "Shared Variables")
```

<a id="sym-339584"></a>

## UAssetDefinition_AnimNextSharedVariablesEntry::GetAssetColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.h, строка 47 · function

```
FLinearColor UAssetDefinition_AnimNextSharedVariablesEntry::GetAssetColor() const
```

AST · строки 47–47

```
47 Возвращает FLinearColor(FColor(128,64,64))
```

<a id="sym-339585"></a>

## UAssetDefinition_AnimNextSharedVariablesEntry::GetAssetClass

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.h, строка 48 · function

```
TSoftClassPtr<UObject> UAssetDefinition_AnimNextSharedVariablesEntry::GetAssetClass() const
```

Возвращает результат UUAFSharedVariablesEntry::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает UUAFSharedVariablesEntry::StaticClass()
```

<a id="sym-339586"></a>

## UAssetDefinition_AnimNextSharedVariablesEntry::GetObjectDisplayNameText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextEntryAssetDefinitions.h, строка 49 · prototype

```
FText UAssetDefinition_AnimNextSharedVariablesEntry::GetObjectDisplayNameText(UObject * Object) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339574)

<a id="sym-339587"></a>

## UE::UAF::Editor::FAnimNextFindTabSummoner::FAnimNextFindTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextFindTabSummoner.cpp, строка 19 · function

```
UE::UAF::Editor::FAnimNextFindTabSummoner::FAnimNextFindTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp)
```

AST · строки 19–29

```
20 Инициализирует — : FWorkflowTabFactory(UE::UAF::Editor::FindTabName, StaticCastSharedPtr<FAssetEditorToolkit>(InHostingApp))
22 Записывает в TabLabel значение LOCTEXT("UAFFindTabLabel", "Find")
23 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.FindResults")
24 Записывает в ViewMenuDescription значение LOCTEXT("UAFFindTabMenuDescription", "Find")
25 Записывает в ViewMenuTooltip значение LOCTEXT("UAFFindTabToolTip", "Search contents of currently selected UAF Asset.")
26 Записывает в bIsSingleton значение true
28 Записывает в AnimNextFindResultsWidget значение SNew(SFindInAnimNextRigVMAsset, InHostingApp)
```

<a id="sym-339588"></a>

## UE::UAF::Editor::FAnimNextFindTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextFindTabSummoner.cpp, строка 31 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FAnimNextFindTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат AnimNextFindResultsWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–34

```
33 Возвращает AnimNextFindResultsWidget.ToSharedRef()
```

<a id="sym-339589"></a>

## UE::UAF::Editor::FAnimNextFindTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextFindTabSummoner.cpp, строка 36 · function

```
FText UE::UAF::Editor::FAnimNextFindTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 36–39

```
38 Возвращает ViewMenuTooltip
```

<a id="sym-339590"></a>

## UE::UAF::Editor::FAnimNextFindAndReplaceTabSummoner::FAnimNextFindAndReplaceTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextFindTabSummoner.cpp, строка 41 · function

```
UE::UAF::Editor::FAnimNextFindAndReplaceTabSummoner::FAnimNextFindAndReplaceTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp)
```

AST · строки 41–61

```
42 Инициализирует — : FWorkflowTabFactory(UE::UAF::Editor::FindAndReplaceTabName, StaticCastSharedPtr<FAssetEditorToolkit>(InHostingApp))
44 Записывает в TabLabel значение LOCTEXT("AnimNextFindAndReplaceTabLabel", "Find and Replace")
45 Записывает в TabIcon значение FSlateIcon(FAppStyle::GetAppStyleSetName(), "Kismet.Tabs.FindResults")
46 Записывает в ViewMenuDescription значение LOCTEXT("AnimNextFindTabMenuDescription", "Find and Replace")
47 Записывает в ViewMenuTooltip значение LOCTEXT("AnimNextFindAndReplaceTabToolTip", "Search and replace contents of Animation(Next) Assets.")
48 Записывает в bIsSingleton значение true
51 Объявляет — FPersonaModule& PersonaModule = FModuleManager::Get().LoadModuleChecked<FPersonaModule>("Persona");
53 Объявляет — FAnimAssetFindReplaceConfig Config;
54 Записывает в Config.InitialProcessorClass значение UAnimNextAssetFindReplaceVariables::StaticClass()
55 Записывает в FindAndReplaceWidget значение StaticCastSharedRef<IAnimAssetFindReplace>(PersonaModule.CreateFindReplaceWidget(Config))
57 Если (UAnimNextAssetFindReplaceVariables* Processor = FindAndReplaceWidget->GetProcessor<UAnimNextAssetFindReplaceVariables>())
59   Вызывает Processor->SetWorkspaceEditor(InHostingApp.ToSharedRef())
```

<a id="sym-339591"></a>

## UE::UAF::Editor::FAnimNextFindAndReplaceTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextFindTabSummoner.cpp, строка 63 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FAnimNextFindAndReplaceTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

Возвращает результат FindAndReplaceWidget.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает FindAndReplaceWidget.ToSharedRef()
```

<a id="sym-339592"></a>

## UE::UAF::Editor::FAnimNextFindAndReplaceTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextFindTabSummoner.cpp, строка 68 · function

```
FText UE::UAF::Editor::FAnimNextFindAndReplaceTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 68–71

```
70 Возвращает ViewMenuTooltip
```

<a id="sym-339593"></a>

## UE::UAF::Editor::FAnimNextFindTabSummoner::FAnimNextFindTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextFindTabSummoner.h, строка 25 · prototype

```
UE::UAF::Editor::FAnimNextFindTabSummoner::FAnimNextFindTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp)
```

[Разбор связанной реализации](symbols-0340.md#sym-339587)

<a id="sym-339594"></a>

## UE::UAF::Editor::FAnimNextFindTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextFindTabSummoner.h, строка 29 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FAnimNextFindTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339588)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-339595"></a>

## UE::UAF::Editor::FAnimNextFindTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextFindTabSummoner.h, строка 30 · prototype

```
FText UE::UAF::Editor::FAnimNextFindTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339589)

<a id="sym-339596"></a>

## UE::UAF::Editor::FAnimNextFindAndReplaceTabSummoner::FAnimNextFindAndReplaceTabSummoner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextFindTabSummoner.h, строка 39 · prototype

```
UE::UAF::Editor::FAnimNextFindAndReplaceTabSummoner::FAnimNextFindAndReplaceTabSummoner(TSharedPtr<UE::Workspace::IWorkspaceEditor> InHostingApp)
```

[Разбор связанной реализации](symbols-0340.md#sym-339590)

<a id="sym-339597"></a>

## UE::UAF::Editor::FAnimNextFindAndReplaceTabSummoner::CreateTabBody

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextFindTabSummoner.h, строка 43 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FAnimNextFindAndReplaceTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339591)

Комментарий исходника

```
FWorkflowTabFactory interface
```

<a id="sym-339598"></a>

## UE::UAF::Editor::FAnimNextFindAndReplaceTabSummoner::GetTabToolTipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextFindTabSummoner.h, строка 44 · prototype

```
FText UE::UAF::Editor::FAnimNextFindAndReplaceTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339592)

<a id="sym-339599"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::HandleDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.cpp, строка 23 · function

```
bool UE::UAF::Editor::FAnimNextGraphItemDetails::HandleDoubleClick(const FToolMenuContext & ToolMenuContext) const
```

AST · строки 23–54

```
25 Объявляет — const UWorkspaceItemMenuContext* WorkspaceItemContext = ToolMenuContext.FindContext<UWorkspaceItemMenuContext>();
26 Объявляет — const UAssetEditorToolkitMenuContext* AssetEditorContext = ToolMenuContext.FindContext<UAssetEditorToolkitMenuContext>();
27 Если (WorkspaceItemContext && AssetEditorContext)
29   Если (const TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = StaticCastSharedPtr<UE::Workspace::IWorkspaceEditor>(AssetEditorContext->Toolkit.Pin()))
31     Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = WorkspaceItemContext->SelectedExports[0].GetResolvedExport().GetData();
32     Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextGraphOutlinerData::StaticStruct())
34       Объявляет — const FAnimNextGraphOutlinerData& GraphData = Data.Get<FAnimNextGraphOutlinerData>();
35       Если (GraphData.GetGraphInterface())
37         Если (URigVMGraph* RigVMGraph = GraphData.GetGraphInterface()->GetRigVMGraph())
39           Если (const IRigVMClientHost* RigVMClientHost = RigVMGraph->GetImplementingOuter<IRigVMClientHost>())
41             Если (RigVMClientHost->GetEditorObjectForRigVMGraph(RigVMGraph))
43               Вызывает WorkspaceEditor->OpenExports({WorkspaceItemContext->SelectedExports[0].GetResolvedExport()})
44               Возвращает true
53 Возвращает false
```

<a id="sym-339600"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::CanDelete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.cpp, строка 56 · function

```
bool UE::UAF::Editor::FAnimNextGraphItemDetails::CanDelete(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 56–64

```
58 Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
59 Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextGraphOutlinerData::StaticStruct())
61   Возвращает true
63 Возвращает false
```

<a id="sym-339601"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::Delete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.cpp, строка 66 · function

```
void UE::UAF::Editor::FAnimNextGraphItemDetails::Delete(TConstArrayView<FWorkspaceOutlinerItemExport> Exports) const
```

AST · строки 66–99

```
68 Объявляет — TMap<UUAFRigVMAssetEditorData*, TArray<UUAFRigVMAssetEntry*>> EntriesToDelete;
69 Перебор — for(const FWorkspaceOutlinerItemExport& Export : Exports)
71   Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
72   Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextGraphOutlinerData::StaticStruct())
74     Объявляет — const FAnimNextGraphOutlinerData& GraphData = Export.GetData().Get<FAnimNextGraphOutlinerData>();
76     Объявляет — UUAFRigVMAssetEditorData* EditorData = GraphData.GetEntry()->GetTypedOuter<UUAFRigVMAssetEditorData>();
77     Если (EditorData == nullptr)
79       Переходит к следующей итерации — continue;
81     Объявляет — UUAFRigVMAssetEntry* Entry = GraphData.GetEntry();
82     Если (Entry == nullptr)
84       Переходит к следующей итерации — continue;
86     Объявляет — TArray<UUAFRigVMAssetEntry*>& Entries = EntriesToDelete.FindOrAdd(EditorData);
87     Вызывает Entries.Add(Entry)
91 Если (EntriesToDelete.Num() > 0)
93   Объявляет — FScopedTransaction Transaction(LOCTEXT("DeleteEntries", "Delete Entries"));
94   Перебор — for(TPair<UUAFRigVMAssetEditorData*, TArray<UUAFRigVMAssetEntry*>> EntryToDeletePair : EntriesToDelete)
96     Вызывает EntryToDeletePair.Key->RemoveEntries(EntryToDeletePair.Value)
```

<a id="sym-339602"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::CanRename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.cpp, строка 101 · function

```
bool UE::UAF::Editor::FAnimNextGraphItemDetails::CanRename(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 101–109

```
103 Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
104 Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextGraphOutlinerData::StaticStruct())
106   Возвращает true
108 Возвращает false
```

<a id="sym-339603"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.cpp, строка 111 · function

```
void UE::UAF::Editor::FAnimNextGraphItemDetails::Rename(const FWorkspaceOutlinerItemExport & Export,const FText & InName) const
```

AST · строки 111–126

```
113 Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
114 Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextGraphOutlinerData::StaticStruct())
116   Объявляет — const FAnimNextGraphOutlinerData& GraphData = Export.GetData().Get<FAnimNextGraphOutlinerData>();
117   Объявляет — UUAFRigVMAssetEditorData* EditorData = GraphData.GetEntry()->GetTypedOuter<UUAFRigVMAssetEditorData>();
118   Объявляет — FName NewName = FName(*InName.ToString());
119   Объявляет — UUAFRigVMAssetEntry* ExistingEntry = EditorData->FindEntry(NewName);
120   Если (ExistingEntry == nullptr && GraphData.GetEntry()->GetEntryName() != NewName)
122     Объявляет — FScopedTransaction Transaction(LOCTEXT("SetName", "Set Name"));
123     Вызывает GraphData.GetEntry()->SetEntryName(NewName)
```

<a id="sym-339604"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.cpp, строка 128 · function

```
bool UE::UAF::Editor::FAnimNextGraphItemDetails::ValidateName(const FWorkspaceOutlinerItemExport & Export,const FText & InName,FText & OutErrorMessage) const
```

AST · строки 128–147

```
130 Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
131 Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextGraphOutlinerData::StaticStruct())
133   Объявляет — const FAnimNextGraphOutlinerData& GraphData = Export.GetData().Get<FAnimNextGraphOutlinerData>();
134   Объявляет — UUAFRigVMAssetEditorData* EditorData = GraphData.GetEntry()->GetTypedOuter<UUAFRigVMAssetEditorData>();
135   Объявляет — UUAFRigVMAssetEntry* ExistingEntry = EditorData->FindEntry(FName(*InName.ToString()));
136   Если (ExistingEntry && GraphData.GetEntry() != ExistingEntry)
138     Записывает в OutErrorMessage значение LOCTEXT("NameAlreadyExistsError", "Name already exists in this system")
139     Возвращает false
142   Возвращает true
145 Записывает в OutErrorMessage значение LOCTEXT("UnsupportedTypeRenameError", "Element type is not supported for rename")
146 Возвращает false
```

<a id="sym-339605"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::GetPackage

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.cpp, строка 149 · function

```
UPackage * UE::UAF::Editor::FAnimNextGraphItemDetails::GetPackage(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 149–161

```
151 Объявляет — const TInstancedStruct<FWorkspaceOutlinerItemData>& Data = Export.GetData();
152 Если (Data.IsValid() && Data.GetScriptStruct() == FAnimNextGraphOutlinerData::StaticStruct())
154   Объявляет — const FAnimNextGraphOutlinerData& GraphData = Data.Get<FAnimNextGraphOutlinerData>();
155   Если (GraphData.SoftEntryPtr.IsValid())
157     Возвращает GraphData.GetEntry()->GetExternalPackage()
160 Возвращает nullptr
```

<a id="sym-339606"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.cpp, строка 163 · function

```
const FSlateBrush * UE::UAF::Editor::FAnimNextGraphItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 163–166

```
165 Возвращает FAppStyle::GetBrush(TEXT("GraphEditor.EventGraph_24x"))
```

<a id="sym-339607"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::RegisterToolMenuExtensions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.cpp, строка 168 · function

```
void UE::UAF::Editor::FAnimNextGraphItemDetails::RegisterToolMenuExtensions()
```

AST · строки 168–170

```
169 Пустое тело функции.
```

<a id="sym-339608"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::UnregisterToolMenuExtensions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.cpp, строка 172 · function

```
void UE::UAF::Editor::FAnimNextGraphItemDetails::UnregisterToolMenuExtensions()
```

AST · строки 172–174

```
173 Пустое тело функции.
```

<a id="sym-339609"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::FAnimNextGraphItemDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.h, строка 13 · prototype

```
UE::UAF::Editor::FAnimNextGraphItemDetails::FAnimNextGraphItemDetails()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339610"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::~FAnimNextGraphItemDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.h, строка 14 · prototype

```
UE::UAF::Editor::FAnimNextGraphItemDetails::~FAnimNextGraphItemDetails()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339611"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::HandleDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.h, строка 15 · prototype

```
bool UE::UAF::Editor::FAnimNextGraphItemDetails::HandleDoubleClick(const FToolMenuContext & ToolMenuContext) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339599)

<a id="sym-339612"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::CanDelete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.h, строка 16 · prototype

```
bool UE::UAF::Editor::FAnimNextGraphItemDetails::CanDelete(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339600)

<a id="sym-339613"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::Delete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.h, строка 17 · prototype

```
void UE::UAF::Editor::FAnimNextGraphItemDetails::Delete(TConstArrayView<FWorkspaceOutlinerItemExport> Exports) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339601)

<a id="sym-339614"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::CanRename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.h, строка 18 · prototype

```
bool UE::UAF::Editor::FAnimNextGraphItemDetails::CanRename(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339602)

<a id="sym-339615"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.h, строка 19 · prototype

```
void UE::UAF::Editor::FAnimNextGraphItemDetails::Rename(const FWorkspaceOutlinerItemExport & Export,const FText & InName) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339603)

<a id="sym-339616"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.h, строка 20 · prototype

```
bool UE::UAF::Editor::FAnimNextGraphItemDetails::ValidateName(const FWorkspaceOutlinerItemExport & Export,const FText & InName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339604)

<a id="sym-339617"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::GetPackage

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.h, строка 21 · prototype

```
UPackage * UE::UAF::Editor::FAnimNextGraphItemDetails::GetPackage(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339605)

<a id="sym-339618"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.h, строка 22 · prototype

```
const FSlateBrush * UE::UAF::Editor::FAnimNextGraphItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339606)

<a id="sym-339619"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::RegisterToolMenuExtensions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.h, строка 24 · prototype

```
void UE::UAF::Editor::FAnimNextGraphItemDetails::RegisterToolMenuExtensions()
```

[Разбор связанной реализации](symbols-0340.md#sym-339607)

<a id="sym-339620"></a>

## UE::UAF::Editor::FAnimNextGraphItemDetails::UnregisterToolMenuExtensions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextGraphItemDetails.h, строка 25 · prototype

```
void UE::UAF::Editor::FAnimNextGraphItemDetails::UnregisterToolMenuExtensions()
```

[Разбор связанной реализации](symbols-0340.md#sym-339608)

<a id="sym-339621"></a>

## UE::UAF::Editor::FAnimNextModuleItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextModuleItemDetails.cpp, строка 12 · function

```
const FSlateBrush * UE::UAF::Editor::FAnimNextModuleItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

AST · строки 12–15

```
14 Возвращает FAppStyle::GetBrush(TEXT("GraphEditor.Function_24x"))
```

<a id="sym-339622"></a>

## UE::UAF::Editor::FAnimNextModuleItemDetails::FAnimNextModuleItemDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextModuleItemDetails.h, строка 13 · prototype

```
UE::UAF::Editor::FAnimNextModuleItemDetails::FAnimNextModuleItemDetails()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339623"></a>

## UE::UAF::Editor::FAnimNextModuleItemDetails::~FAnimNextModuleItemDetails

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextModuleItemDetails.h, строка 14 · prototype

```
UE::UAF::Editor::FAnimNextModuleItemDetails::~FAnimNextModuleItemDetails()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339624"></a>

## UE::UAF::Editor::FAnimNextModuleItemDetails::GetItemIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextModuleItemDetails.h, строка 15 · prototype

```
const FSlateBrush * UE::UAF::Editor::FAnimNextModuleItemDetails::GetItemIcon(const FWorkspaceOutlinerItemExport & Export) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339621)

<a id="sym-339625"></a>

## UE::UAF::FAnimNextRigVMAssetCommands::FAnimNextRigVMAssetCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextRigVMAssetCommands.cpp, строка 10 · function

```
UE::UAF::FAnimNextRigVMAssetCommands::FAnimNextRigVMAssetCommands()
```

AST · строки 10–13

```
11 Инициализирует — : TCommands<FAnimNextRigVMAssetCommands>("UAFRigVMAssetCommand", LOCTEXT("UAFRigVMAssetCommands", "UAF Asset Commands"), NAME_None, "AnimNextStyle")
12 Пустое тело функции.
```

<a id="sym-339626"></a>

## UE::UAF::FAnimNextRigVMAssetCommands::RegisterCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextRigVMAssetCommands.cpp, строка 15 · function

```
void UE::UAF::FAnimNextRigVMAssetCommands::RegisterCommands()
```

AST · строки 15–26

```
18 Объявляет — EModifierKey::Type PlatformSafeCtrl = EModifierKey::Control;
19 Ветка препроцессора — #if PLATFORM_MAC
20   Записывает в PlatformSafeCtrl значение EModifierKey::Command
23 Вызывает UI_COMMAND(FindInAnimNextRigVMAsset, "FindInUAFRigVMAsset", "Search the current UAF Asset.", EUserInterfaceActionType::Button, FInputChord(PlatformSafeCtrl, EKeys::F))
24 Вызывает UI_COMMAND(FindAndReplaceInAnimNextRigVMAsset, "FindAndReplaceInUAFRigVMAsset", "Find and Replace across UAF Assets.", EUserInterfaceActionType::Button, FInputChord(PlatformSafeCtrl | EModifierKey::Shift, EKeys::F))
25 Вызывает UI_COMMAND(OpenUAFBrowser, "OpenUAFBrowser", "Opens the UAF Browser.", EUserInterfaceActionType::Button, FInputChord(PlatformSafeCtrl | EModifierKey::Shift, EKeys::SpaceBar))
```

<a id="sym-339627"></a>

## UE::UAF::FAnimNextRigVMAssetCommands::FAnimNextRigVMAssetCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextRigVMAssetCommands.h, строка 14 · prototype

```
UE::UAF::FAnimNextRigVMAssetCommands::FAnimNextRigVMAssetCommands()
```

[Разбор связанной реализации](symbols-0340.md#sym-339625)

<a id="sym-339628"></a>

## UE::UAF::FAnimNextRigVMAssetCommands::RegisterCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AnimNextRigVMAssetCommands.h, строка 16 · prototype

```
void UE::UAF::FAnimNextRigVMAssetCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0340.md#sym-339626)

<a id="sym-339629"></a>

## UE::UAF::Editor::FAnimSequenceAssetPreviewFactory::CreateAssetPreviewWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/AnimSequenceAssetPreview.cpp, строка 20 · function

```
TSharedRef<IUAFAssetPreview> UE::UAF::Editor::FAnimSequenceAssetPreviewFactory::CreateAssetPreviewWidget(TSharedPtr<FAssetEditorToolkit> InAssetEditorToolkit,const FAssetData & InAssetData) const
```

Возвращает результат SNew с аргументами SAnimSequenceAssetPreview, InAssetEditorToolkit, InAssetData. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–23

```
22 Возвращает SNew(SAnimSequenceAssetPreview, InAssetEditorToolkit, InAssetData)
```

<a id="sym-339630"></a>

## UE::UAF::Editor::FAnimSequenceAssetPreviewFactory::GetPreviewType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/AnimSequenceAssetPreview.cpp, строка 25 · function

```
const UStruct * UE::UAF::Editor::FAnimSequenceAssetPreviewFactory::GetPreviewType() const
```

Возвращает результат UAnimSequence::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает UAnimSequence::StaticClass()
```

<a id="sym-339631"></a>

## UE::UAF::Editor::SAnimSequenceAssetPreview::GetAssetPreviewType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/AnimSequenceAssetPreview.cpp, строка 34 · function

```
const UStruct * UE::UAF::Editor::SAnimSequenceAssetPreview::GetAssetPreviewType() const
```

Возвращает результат UAnimSequence::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает UAnimSequence::StaticClass()
```

<a id="sym-339632"></a>

## UE::UAF::Editor::SAnimSequenceAssetPreview::OnSameTypeAssetSelected

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/AnimSequenceAssetPreview.cpp, строка 39 · function

```
bool UE::UAF::Editor::SAnimSequenceAssetPreview::OnSameTypeAssetSelected(const FAssetData & InAssetData)
```

AST · строки 39–71

```
41 Объявляет — bool bAssetValidForPreview = false;
43 Объявляет — USkeletalMesh* MeshToUse = nullptr;
44 Объявляет — UClass* AssetClass = FindObject<UClass>(CachedCurrentAssetData.AssetClassPath);
45 Если (AssetClass->IsChildOf(UAnimationAsset::StaticClass()) && CachedCurrentAssetData.IsAssetLoaded() && CachedCurrentAssetData.GetAsset())
48   Объявляет — UAnimationAsset* Asset = StaticCast<UAnimationAsset*>(CachedCurrentAssetData.GetAsset());
49   Объявляет — USkeleton* Skeleton = Asset->GetSkeleton();
50   Если (Skeleton)
52     Записывает в MeshToUse значение Skeleton->GetAssetPreviewMesh(Asset)
55   Если (MeshToUse)
57     Если (PreviewComponent->GetSkeletalMeshAsset() != MeshToUse)
59       Вызывает PreviewComponent->SetSkeletalMesh(MeshToUse)
62     Вызывает PreviewComponent->EnablePreview(true, Asset)
63     Вызывает PreviewComponent->PreviewInstance->PlayAnim(true)
65     Записывает в bAssetValidForPreview значение true
69 Вызывает ViewportWidget->SetVisibility(bAssetValidForPreview ? EVisibility::Visible : EVisibility::Hidden)
70 Возвращает bAssetValidForPreview
```

<a id="sym-339633"></a>

## UE::UAF::Editor::SAnimSequenceAssetPreview::OnCustomizePreviewScene

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/AnimSequenceAssetPreview.cpp, строка 73 · function

```
void UE::UAF::Editor::SAnimSequenceAssetPreview::OnCustomizePreviewScene(FAdvancedPreviewScene & InPreviewScene,FEditorViewportClient & InEditorViewportClient)
```

AST · строки 73–88

```
79 Записывает в PreviewComponent значение NewObject<UDebugSkelMeshComponent>()
80 Записывает в PreviewComponent->VisibilityBasedAnimTickOption значение EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones
81 Вызывает InPreviewScene.AddComponent(PreviewComponent, FTransform::Identity)
```

<a id="sym-339634"></a>

## UE::UAF::Editor::FAnimSequenceAssetPreviewFactory::CreateAssetPreviewWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/AnimSequenceAssetPreview.h, строка 26 · prototype

```
TSharedRef<IUAFAssetPreview> UE::UAF::Editor::FAnimSequenceAssetPreviewFactory::CreateAssetPreviewWidget(TSharedPtr<FAssetEditorToolkit> InAssetEditorToolkit,const FAssetData & InAssetData) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339629)

Комментарий исходника

```
~ Begin FUAFAssetPreviewFactory Interface
```

<a id="sym-339635"></a>

## UE::UAF::Editor::FAnimSequenceAssetPreviewFactory::GetPreviewType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/AnimSequenceAssetPreview.h, строка 27 · prototype

```
const UStruct * UE::UAF::Editor::FAnimSequenceAssetPreviewFactory::GetPreviewType() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339630)

<a id="sym-339636"></a>

## UE::UAF::Editor::SAnimSequenceAssetPreview::GetAssetPreviewType

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/AnimSequenceAssetPreview.h, строка 41 · prototype

```
const UStruct * UE::UAF::Editor::SAnimSequenceAssetPreview::GetAssetPreviewType() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339631)

Комментарий исходника

```
~ Begin IUAFAssetPreview Interface
```

<a id="sym-339637"></a>

## UE::UAF::Editor::SAnimSequenceAssetPreview::OnSameTypeAssetSelected

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/AnimSequenceAssetPreview.h, строка 47 · prototype

```
bool UE::UAF::Editor::SAnimSequenceAssetPreview::OnSameTypeAssetSelected(const FAssetData & InAssetData)
```

[Разбор связанной реализации](symbols-0340.md#sym-339632)

Комментарий исходника

```
~ Begin IUAFAssetPreview Interface
```

<a id="sym-339638"></a>

## UE::UAF::Editor::SAnimSequenceAssetPreview::OnCustomizePreviewScene

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/AnimSequenceAssetPreview.h, строка 51 · prototype

```
void UE::UAF::Editor::SAnimSequenceAssetPreview::OnCustomizePreviewScene(FAdvancedPreviewScene & InPreviewScene,FEditorViewportClient & InEditorViewportClient)
```

[Разбор связанной реализации](symbols-0340.md#sym-339633)

Комментарий исходника

```
~ Begin IUAFAssetViewportPreview Interface
```

<a id="sym-339639"></a>

## UE::UAF::Editor::IUAFAssetPreview::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/IUAFAssetPreview.cpp, строка 16 · function

```
void UE::UAF::Editor::IUAFAssetPreview::Construct(const FArguments & InArgs,TSharedPtr<FAssetEditorToolkit> InAssetEditorToolkit,const FAssetData & InAssetData)
```

AST · строки 16–21

```
18 Записывает в AssetEditorToolkitPtr значение InAssetEditorToolkit
19 Записывает в CachedCurrentAssetData значение InAssetData
20 Вызывает OnConstructAsyncPreviewWidget(CachedCurrentAssetData)
```

<a id="sym-339640"></a>

## UE::UAF::Editor::IUAFAssetPreview::OnSameTypeAssetSelectedAsync

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/IUAFAssetPreview.cpp, строка 23 · function

```
void UE::UAF::Editor::IUAFAssetPreview::OnSameTypeAssetSelectedAsync(const FAssetData & InAssetData)
```

AST · строки 23–57

```
25 Записывает в CachedCurrentAssetData значение InAssetData
27 Объявляет — FAssetData CachedCurrentAssetDataCopy = CachedCurrentAssetData;
28 Объявляет — TWeakPtr<SWidget> ThisWeak = AsShared();
29 Объявляет — auto SameAssetTypeSelectedCallback = [ThisWeak, CachedCurrentAssetDataCopy]() { if (TSharedPtr<IUAFAssetPreview> ThisPinned = StaticCastSharedPtr<IUAFAssetPreview>(ThisWeak.Pin())) { ThisPinned->OnSameTypeAssetSelected(CachedCurrentAssetDataCopy); // Also update the widget from loading indicator ThisPinned->ChildSlot [ ThisPinned->OnConstructAssetPreviewWidget() ]; } };
43 Если (InAssetData.IsAssetLoaded())
45   Вызывает SameAssetTypeSelectedCallback()
47 Иначе
49   Операция — ChildSlot [ OnConstructLoadingAssetPreviewWidget() ]
55   Вызывает RequestAsyncLoad(InAssetData.GetSoftObjectPath(), FStreamableDelegate::CreateLambda(MoveTemp(SameAssetTypeSelectedCallback)))
```

<a id="sym-339641"></a>

## UE::UAF::Editor::IUAFAssetPreview::OnSameTypeAssetSelectedAsync::__anon15022be60102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/IUAFAssetPreview.cpp, строка 30 · function

```
UE::UAF::Editor::IUAFAssetPreview::OnSameTypeAssetSelectedAsync::__anon15022be60102()
```

Лямбда AST · строки 30–41

```
29 Захват лямбды — [ThisWeak, CachedCurrentAssetDataCopy]
31 Если (TSharedPtr<IUAFAssetPreview> ThisPinned = StaticCastSharedPtr<IUAFAssetPreview>(ThisWeak.Pin()))
33   Вызывает ThisPinned->OnSameTypeAssetSelected(CachedCurrentAssetDataCopy)
36   Операция — ThisPinned->ChildSlot [ ThisPinned->OnConstructAssetPreviewWidget() ]
```

<a id="sym-339642"></a>

## UE::UAF::Editor::IUAFAssetPreview::RequestAsyncLoad

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/IUAFAssetPreview.cpp, строка 59 · function

```
void UE::UAF::Editor::IUAFAssetPreview::RequestAsyncLoad(const FSoftObjectPath & SoftObjectPath,TFunction<void ()> && Callback)
```

AST · строки 59–62

```
61 Вызывает RequestAsyncLoad(SoftObjectPath, FStreamableDelegate::CreateLambda(MoveTemp(Callback)))
```

<a id="sym-339643"></a>

## UE::UAF::Editor::IUAFAssetPreview::RequestAsyncLoad

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/IUAFAssetPreview.cpp, строка 64 · function

```
void UE::UAF::Editor::IUAFAssetPreview::RequestAsyncLoad(const FSoftObjectPath & SoftObjectPath,FStreamableDelegate DelegateToCall)
```

AST · строки 64–95

```
66 Вызывает CancelAsyncLoad()
68 Если (UObject* LoadedObject = SoftObjectPath.ResolveObject())
71   Вызывает DelegateToCall.ExecuteIfBound()
72   Завершает вызов без значения
75 Объявляет — TWeakPtr<SWidget> ThisWeak = AsShared();
76 Записывает в StreamingObjectPath значение SoftObjectPath
78 Объявляет — auto AsyncLoadCompleteCallback = [ThisWeak, DelegateToCall, SoftObjectPath]() { if (TSharedPtr<IUAFAssetPreview> ThisPinned = StaticCastSharedPtr<IUAFAssetPreview>(ThisWeak.Pin())) { // If the object paths don't match, then this delegate was interrupted, so ignore everything and abort. if (ThisPinned->StreamingObjectPath != SoftObjectPath) { return; } DelegateToCall.ExecuteIfBound(); } };
92 Записывает в StreamingHandle значение UAssetManager::GetStreamableManager().RequestAsyncLoad(StreamingObjectPath , AsyncLoadCompleteCallback , FStreamableManager::AsyncLoadHighPriority)
```

<a id="sym-339644"></a>

## UE::UAF::Editor::IUAFAssetPreview::RequestAsyncLoad::__anon15022be60202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/IUAFAssetPreview.cpp, строка 79 · function

```
UE::UAF::Editor::IUAFAssetPreview::RequestAsyncLoad::__anon15022be60202()
```

Лямбда AST · строки 79–90

```
78 Захват лямбды — [ThisWeak, DelegateToCall, SoftObjectPath]
80 Если (TSharedPtr<IUAFAssetPreview> ThisPinned = StaticCastSharedPtr<IUAFAssetPreview>(ThisWeak.Pin()))
83   Если (ThisPinned->StreamingObjectPath != SoftObjectPath)
85     Завершает вызов без значения
88   Вызывает DelegateToCall.ExecuteIfBound()
```

<a id="sym-339645"></a>

## UE::UAF::Editor::IUAFAssetPreview::CancelAsyncLoad

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/IUAFAssetPreview.cpp, строка 97 · function

```
void UE::UAF::Editor::IUAFAssetPreview::CancelAsyncLoad()
```

AST · строки 97–106

```
99 Если (StreamingHandle.IsValid())
101   Вызывает StreamingHandle->CancelHandle()
102   Вызывает StreamingHandle.Reset()
105 Вызывает StreamingObjectPath.Reset()
```

<a id="sym-339646"></a>

## UE::UAF::Editor::IUAFAssetPreview::OnConstructAsyncPreviewWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/IUAFAssetPreview.cpp, строка 108 · function

```
void UE::UAF::Editor::IUAFAssetPreview::OnConstructAsyncPreviewWidget(const FAssetData & InAssetData)
```

AST · строки 108–136

```
110 Объявляет — TWeakPtr<SWidget> ThisWeak = AsShared();
111 Объявляет — auto UpdateChildSlotCallback = [ThisWeak]() { if (TSharedPtr<IUAFAssetPreview> ThisPinned = StaticCastSharedPtr<IUAFAssetPreview>(ThisWeak.Pin())) { ThisPinned->ChildSlot [ ThisPinned->OnConstructAssetPreviewWidget() ]; } };
122 Если (InAssetData.IsAssetLoaded())
124   Вызывает UpdateChildSlotCallback()
126 Иначе
128   Операция — ChildSlot [ OnConstructLoadingAssetPreviewWidget() ]
134   Вызывает RequestAsyncLoad(InAssetData.GetSoftObjectPath(), FStreamableDelegate::CreateLambda(MoveTemp(UpdateChildSlotCallback)))
```

<a id="sym-339647"></a>

## UE::UAF::Editor::IUAFAssetPreview::OnConstructAsyncPreviewWidget::__anon15022be60302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/IUAFAssetPreview.cpp, строка 112 · function

```
UE::UAF::Editor::IUAFAssetPreview::OnConstructAsyncPreviewWidget::__anon15022be60302()
```

Лямбда AST · строки 112–120

```
111 Захват лямбды — [ThisWeak]
113 Если (TSharedPtr<IUAFAssetPreview> ThisPinned = StaticCastSharedPtr<IUAFAssetPreview>(ThisWeak.Pin()))
115   Операция — ThisPinned->ChildSlot [ ThisPinned->OnConstructAssetPreviewWidget() ]
```

<a id="sym-339648"></a>

## UE::UAF::Editor::IUAFAssetPreview::OnConstructLoadingAssetPreviewWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/IUAFAssetPreview.cpp, строка 138 · function

```
TSharedRef<SWidget> UE::UAF::Editor::IUAFAssetPreview::OnConstructLoadingAssetPreviewWidget()
```

AST · строки 138–157

```
140 Если (CachedLoadingAssetPreviewWidget)
142   Возвращает CachedLoadingAssetPreviewWidget.ToSharedRef()
146 Возвращает SAssignNew(CachedLoadingAssetPreviewWidget, SVerticalBox) + SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .FillHeight(1.0f) [ SNew(STextBlock) .Justification(ETextJustify::Center) .AutoWrapText(true) .Text(LOCTEXT("AssetPreviewLoading", "Loading Asset Preview...")) ]
```

<a id="sym-339649"></a>

## UE::UAF::Editor::IUAFAssetPreview::OnConstructAssetPreviewWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/IUAFAssetPreview.cpp, строка 159 · function

```
TSharedRef<SWidget> UE::UAF::Editor::IUAFAssetPreview::OnConstructAssetPreviewWidget()
```

AST · строки 159–163

```
161 Вызывает ensure(CachedCurrentAssetData.IsAssetLoaded())
162 Возвращает SNullWidget::NullWidget
```

<a id="sym-339650"></a>

## UE::UAF::Editor::IUAFAssetViewportPreview::OnConstructAssetPreviewWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/IUAFAssetViewportPreview.cpp, строка 20 · function

```
TSharedRef<SWidget> UE::UAF::Editor::IUAFAssetViewportPreview::OnConstructAssetPreviewWidget()
```

AST · строки 20–56

```
22 Объявляет — using namespace UE::Workspace;
24 Вызывает ensure(CachedCurrentAssetData.IsAssetLoaded())
25 Если (ViewportWidget)
27   Возвращает ViewportWidget.ToSharedRef()
30 Записывает в PreviewScene значение MakeUnique<FAdvancedPreviewScene>(FPreviewScene::ConstructionValues())
32 Объявляет — TSharedPtr<FEditorViewportClient> EditorViewportClient = MakeShared<FEditorViewportClient>(nullptr, PreviewScene.Get());
33 Записывает в EditorViewportClient->ViewportType значение LVT_Perspective
34 Записывает в EditorViewportClient->bSetListenerPosition значение false
35 Вызывает EditorViewportClient->SetViewLocation(FVector(0.0f, 400.0f, 200.0f))
36 Вызывает EditorViewportClient->SetViewRotation(EditorViewportDefs::DefaultPerspectiveViewRotation)
37 Вызывает EditorViewportClient->SetRealtime(true)
38 Вызывает EditorViewportClient->SetViewMode(VMI_Lit)
39 Вызывает EditorViewportClient->ToggleOrbitCamera(true)
41 Вызывает SAssignNew(ViewportWidget, SWorkspaceViewport) .AssetEditorToolkit(AssetEditorToolkitPtr.Pin()) .ViewportClient(MoveTemp(EditorViewportClient)) .SceneDescription(nullptr)
46 Вызывает OnCustomizePreviewScene(*PreviewScene.Get(), *ViewportWidget->GetViewportClient().Get())
49 Объявляет — bool bAssetValidForPreview = OnSameTypeAssetSelected(CachedCurrentAssetData);
50 Если (bAssetValidForPreview)
52   Вызывает RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &IUAFAssetViewportPreview::UpdatePreviewWorld))
55 Возвращает ViewportWidget.ToSharedRef()
```

<a id="sym-339651"></a>

## UE::UAF::Editor::IUAFAssetViewportPreview::UpdatePreviewWorld

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/IUAFAssetViewportPreview.cpp, строка 58 · function

```
EActiveTimerReturnType UE::UAF::Editor::IUAFAssetViewportPreview::UpdatePreviewWorld(double InCurrentTime,float InDeltaTime)
```

AST · строки 58–72

```
60 Если (PreviewScene.IsValid() && ViewportWidget->IsParentValid() && ViewportWidget->IsVisible() && ViewportWidget->GetVisibility() == EVisibility::Visible)
66   Вызывает PreviewScene->GetWorld()->Tick(LEVELTICK_All, InDeltaTime)
71 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-339652"></a>

## UUAFAssetPreviewFactorySubsystem::AddAssetPreviewFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/UAFAssetPreviewFactorySubsystem.cpp, строка 11 · function

```
bool UUAFAssetPreviewFactorySubsystem::AddAssetPreviewFactory(TSharedPtr<UE::UAF::Editor::FUAFAssetPreviewFactory> InFactory)
```

AST · строки 11–24

```
13 Если (InFactory)
15   Если (!AssetTypeFactoryMap.Contains(InFactory->GetPreviewType()))
17     Вызывает AssetTypeFactoryMap.Add(InFactory->GetPreviewType(), InFactory)
19     Возвращает true
23 Возвращает false
```

<a id="sym-339653"></a>

## UUAFAssetPreviewFactorySubsystem::GetAssetPreviewFactory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/AssetPreview/UAFAssetPreviewFactorySubsystem.cpp, строка 26 · function

```
const TSharedPtr<UE::UAF::Editor::FUAFAssetPreviewFactory> UUAFAssetPreviewFactorySubsystem::GetAssetPreviewFactory(const UStruct * InPreviewType) const
```

AST · строки 26–37

```
28 Если (InPreviewType)
30   Если (const TSharedPtr<UE::UAF::Editor::FUAFAssetPreviewFactory>* FactoryPtr = AssetTypeFactoryMap.Find(InPreviewType))
32     Возвращает *FactoryPtr
36 Возвращает nullptr
```

<a id="sym-339654"></a>

## UE::UAF::Editor::FFindInAnimNextRigVMAssetResult::FFindInAnimNextRigVMAssetResult

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/FindInAnimNextRigVMAsset.cpp, строка 22 · function

```
UE::UAF::Editor::FFindInAnimNextRigVMAssetResult::FFindInAnimNextRigVMAssetResult(const FFindInGraphResult::FCreateParams & InCreateParams)
```

AST · строки 22–25

```
23 Инициализирует — : FFindInGraphResult(InCreateParams)
24 Пустое тело функции.
```

<a id="sym-339655"></a>

## UE::UAF::Editor::FFindInAnimNextRigVMAssetResult::JumpToNode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/FindInAnimNextRigVMAsset.cpp, строка 27 · function

```
void UE::UAF::Editor::FFindInAnimNextRigVMAssetResult::JumpToNode(TWeakPtr<FAssetEditorToolkit> AssetEditorToolkit,const UEdGraphNode * InNode) const
```

AST · строки 27–50

```
29 Если (!InNode)
31   Завершает вызов без значения
34 Если (TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = StaticCastSharedPtr<UE::Workspace::IWorkspaceEditor>(AssetEditorToolkit.Pin()))
37   Если (TSharedPtr<SGraphEditor> GraphEditor = SGraphEditor::FindGraphEditorForGraph(InNode->GetGraph()))
39     Вызывает GraphEditor->JumpToNode(InNode, false)
41   Иначе
43     Вызывает WorkspaceEditor->OpenObjects({ const_cast<UEdGraph*>(InNode->GetGraph()) })
44     Если (TSharedPtr<SGraphEditor> NewlyOpenedGraphEditor = SGraphEditor::FindGraphEditorForGraph(InNode->GetGraph()))
46       Вызывает NewlyOpenedGraphEditor->JumpToNode(InNode, false)
```

<a id="sym-339656"></a>

## UE::UAF::Editor::SFindInAnimNextRigVMAsset::MakeSearchResult

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/FindInAnimNextRigVMAsset.cpp, строка 56 · function

```
TSharedPtr<FFindInGraphResult> UE::UAF::Editor::SFindInAnimNextRigVMAsset::MakeSearchResult(const FFindInGraphResult::FCreateParams & InParams)
```

AST · строки 56–59

```
58 Возвращает MakeShared<FFindInAnimNextRigVMAssetResult>(InParams)
```

<a id="sym-339657"></a>

## UE::UAF::Editor::SFindInAnimNextRigVMAsset::MatchTokens

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/FindInAnimNextRigVMAsset.cpp, строка 61 · function

```
void UE::UAF::Editor::SFindInAnimNextRigVMAsset::MatchTokens(const TArray<FString> & Tokens)
```

AST · строки 61–86

```
63 Вызывает RootSearchResult.Reset()
65 Если (TSharedPtr<UE::Workspace::IWorkspaceEditor> WorkspaceEditor = StaticCastSharedPtr<UE::Workspace::IWorkspaceEditor>(AssetEditorToolkitPtr.Pin()))
67   Объявляет — const Workspace::FWorkspaceDocument& FocusedDocument = WorkspaceEditor->GetFocusedWorkspaceDocument();
68   Если (UEdGraph* Graph = FocusedDocument.GetTypedObject<UEdGraph>())
71     Вызывает MatchTokensInGraph(Graph, Tokens)
73   Иначе
73     Если (UUAFRigVMAsset* AnimNextRigVMAsset = FocusedDocument.GetTypedObject<UUAFRigVMAsset>())
76       Если (UUAFRigVMAssetEditorData* AnimNextRigVMAssetEditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(AnimNextRigVMAsset))
78         Объявляет — TArray<UEdGraph*> ContainedGraphs = AnimNextRigVMAssetEditorData->GetAllEdGraphs();
79         Перебор — for (const UEdGraph* ContainedGraph : ContainedGraphs)
81           Вызывает MatchTokensInGraph(ContainedGraph, Tokens)
```

<a id="sym-339658"></a>

## UE::UAF::Editor::SFindInAnimNextRigVMAsset::MatchTokensInNode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/FindInAnimNextRigVMAsset.cpp, строка 88 · function

```
bool UE::UAF::Editor::SFindInAnimNextRigVMAsset::MatchTokensInNode(const UEdGraphNode * Node,const TArray<FString> & Tokens)
```

AST · строки 88–124

```
91 Если (const UAnimNextEdGraphNode* AnimNextEdGraphNode = Cast<UAnimNextEdGraphNode>(Node))
93   Перебор — for (const UEdGraphPin* Pin : AnimNextEdGraphNode->Pins)
95     Если (Pin->Direction == EEdGraphPinDirection::EGPD_Input)
97       Если (URigVMPin* RigVMPin = AnimNextEdGraphNode->FindModelPinFromGraphPin(Pin))
99         Если (UClass* PinClass = Cast<UClass>(RigVMPin->GetCPPTypeObject()))
101           Если (PinClass->IsChildOf<UUAFRigVMAsset>() || RigVMPin->GetMetaData("GetAllowedClasses") == "/Script/UAFAnimGraph.AnimNextAnimGraphSettings:GetAllowedAssetClasses")
104             Объявляет — const FSoftObjectPath ObjectPath(RigVMPin->GetDefaultValue());
105             Если (UUAFRigVMAsset* AnimNextRigVMAsset = Cast<UUAFRigVMAsset>(ObjectPath.ResolveObject()))
107               Если (UUAFRigVMAssetEditorData* AnimNextRigVMAssetEditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(AnimNextRigVMAsset))
109                 Объявляет — TArray<UEdGraph*> ContainedGraphs = AnimNextRigVMAssetEditorData->GetAllEdGraphs();
110                 Перебор — for (const UEdGraph* ContainedGraph : ContainedGraphs)
112                   Вызывает MatchTokensInGraph(ContainedGraph, Tokens)
123 Возвращает false
```

<a id="sym-339659"></a>

## FAnimNextSchemaAction::GetIconBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 32 · function

```
const FSlateBrush * FAnimNextSchemaAction::GetIconBrush() const
```

AST · строки 32–35

```
34 Возвращает FRigVMEditorStyle::Get().GetBrush("RigVM.Unit")
```

<a id="sym-339660"></a>

## FAnimNextSchemaAction::GetIconColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 37 · function

```
const FLinearColor & FAnimNextSchemaAction::GetIconColor() const
```

Границы Ctags · строки 37–40

```
39 Возвращает FLinearColor::White
```

<a id="sym-339661"></a>

## FAnimNextSchemaAction_RigUnit::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 44 · function

```
UEdGraphNode * FAnimNextSchemaAction_RigUnit::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 44–86

```
46 Объявляет — IRigVMClientHost* Host = ParentGraph->GetImplementingOuter<IRigVMClientHost>();
47 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
48 Объявляет — URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(ParentGraph);
50 Объявляет — UEdGraphPin* FromPin = nullptr;
51 Если (FromPins.Num() > 0)
53   Записывает в FromPin значение FromPins[0]
56 Если (Host != nullptr && EdGraph != nullptr)
58   Объявляет — FName Name = UE::UAF::Editor::FUtils::ValidateName(Cast<UObject>(Host), StructTemplate->GetFName().ToString());
59   Объявляет — UAnimNextControllerBase* Controller = CastChecked<UAnimNextControllerBase>(Host->GetRigVMClient()->GetController(ParentGraph));
61   Вызывает Controller->OpenUndoBracket(FString::Printf(TEXT("Add '%s' Node"), *Name.ToString()))
63   Объявляет — FRigVMUnitNodeCreatedContext& UnitNodeCreatedContext = Controller->GetUnitNodeCreatedContext();
64   Объявляет — FRigVMUnitNodeCreatedContext::FScope ReasonScope(UnitNodeCreatedContext, ERigVMNodeCreatedReason::NodeSpawner, Host);
66   Если (URigVMUnitNode* ModelNode = Controller->AddUnitNodeOfClass(StructTemplate->GetPathName(), NodeClass.Get()->GetPathName(), FRigVMStruct::ExecuteName, FDeprecateSlateVector2D(Location), Name.ToString(), true, true))
68     Записывает в NewNode значение Cast<URigVMEdGraphNode>(EdGraph->FindNodeForModelNodeName(ModelNode->GetFName()))
69     Вызывает check(NewNode)
71     Если (NewNode)
73       Если (FromPin)
75         Вызывает NewNode->AutowireNewNode(FromPin)
78       Вызывает Controller->ClearNodeSelection(true, true)
79       Вызывает Controller->SelectNode(ModelNode, true, true, true)
82   Вызывает Controller->CloseUndoBracket()
85 Возвращает NewNode
```

<a id="sym-339662"></a>

## FAnimNextSchemaAction_DispatchFactory::GetIconBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 90 · function

```
const FSlateBrush * FAnimNextSchemaAction_DispatchFactory::GetIconBrush() const
```

AST · строки 90–93

```
92 Возвращает FRigVMEditorStyle::Get().GetBrush("RigVM.Template")
```

<a id="sym-339663"></a>

## FAnimNextSchemaAction_DispatchFactory::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 95 · function

```
UEdGraphNode * FAnimNextSchemaAction_DispatchFactory::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 95–153

```
97 Объявляет — IRigVMClientHost* Host = ParentGraph->GetImplementingOuter<IRigVMClientHost>();
98 Если (Host == nullptr)
100   Возвращает nullptr
103 Объявляет — URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(ParentGraph);
104 Если (EdGraph == nullptr)
106   Возвращает nullptr
109 Объявляет — const FRigVMTemplate* Template = FRigVMRegistry::Get().FindTemplate(Notation);
110 Если (Template == nullptr)
112   Возвращает nullptr
115 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
116 Объявляет — UEdGraphPin* FromPin = nullptr;
117 Если (FromPins.Num() > 0)
119   Записывает в FromPin значение FromPins[0]
122 Объявляет — const int32 NotationHash = (int32)GetTypeHash(Notation);
123 Объявляет — const FString TemplateName = TEXT("RigVMTemplate_") + FString::FromInt(NotationHash);
125 Объявляет — FName Name = UE::UAF::Editor::FUtils::ValidateName(Cast<UObject>(Host), Template->GetName().ToString());
126 Объявляет — URigVMController* Controller = Host->GetRigVMClient()->GetController(ParentGraph);
128 Вызывает Controller->OpenUndoBracket(FString::Printf(TEXT("Add '%s' Node"), *Name.ToString()))
130 Если (URigVMTemplateNode* ModelNode = Controller->AddTemplateNode(Notation, FDeprecateSlateVector2D(Location), Name.ToString(), true, true))
132   Записывает в NewNode значение Cast<URigVMEdGraphNode>(EdGraph->FindNodeForModelNodeName(ModelNode->GetFName()))
134   Если (NewNode)
136     Если (FromPin)
138       Вызывает NewNode->AutowireNewNode(FromPin)
141     Вызывает Controller->ClearNodeSelection(true, true)
142     Вызывает Controller->SelectNode(ModelNode, true, true, true)
145   Вызывает Controller->CloseUndoBracket()
147 Иначе
149   Вызывает Controller->CancelUndoBracket()
152 Возвращает NewNode
```

<a id="sym-339664"></a>

## FAnimNextSchemaAction_Variable::FAnimNextSchemaAction_Variable

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 157 · function

```
FAnimNextSchemaAction_Variable::FAnimNextSchemaAction_Variable(FName InName,const UObject * InSourceObject,const FAnimNextParamType & InType,const EVariableAccessorChoice InVariableAccessorChoice)
```

AST · строки 157–174

```
158 Инициализирует — : Name(InName)
160 Вызывает SetVariableAccessorChoice(InVariableAccessorChoice, true)
162 Вызывает check(InSourceObject->IsA<UUAFSharedVariables>() || InSourceObject->IsA<UScriptStruct>() || InSourceObject->Implements<URigVMRuntimeAssetInterface>())
163 Записывает в SourceObjectPath значение InSourceObject->GetPathName()
165 Если (InType.IsObjectType())
167   Записывает в TypeObjectPath значение InType.GetValueTypeObject()->GetPathName()
170 Записывает в TypeName значение InType.ToRigVMTemplateArgument().GetBaseCPPType()
172 Объявляет — FEdGraphPinType PinType = UE::UAF::UncookedOnly::FUtils::GetPinTypeFromParamType(InType);
173 Записывает в VariableColor значение GetDefault<UEdGraphSchema_K2>()->GetPinTypeColor(PinType)
```

<a id="sym-339665"></a>

## FAnimNextSchemaAction_Variable::GetIconBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 176 · function

```
const FSlateBrush * FAnimNextSchemaAction_Variable::GetIconBrush() const
```

AST · строки 176–179

```
178 Возвращает FAppStyle::GetBrush(TEXT("Kismet.VariableList.TypeIcon"))
```

<a id="sym-339666"></a>

## FAnimNextSchemaAction_Variable::GetIconColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 181 · function

```
const FLinearColor & FAnimNextSchemaAction_Variable::GetIconColor() const
```

Границы Ctags · строки 181–184

```
183 Возвращает VariableColor
```

<a id="sym-339667"></a>

## FAnimNextSchemaAction_Variable::SetVariableAccessorChoice

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 186 · function

```
void FAnimNextSchemaAction_Variable::SetVariableAccessorChoice(EVariableAccessorChoice InVariableAccessorChoice,bool bUpdateSearchData)
```

AST · строки 186–216

```
188 Записывает в VariableAccessorChoice значение InVariableAccessorChoice
190 Если (bUpdateSearchData)
192   Объявляет — static const FText VariablesCategory = LOCTEXT("Variables", "Variables");
193   Объявляет — static const FTextFormat GetVariableFormat = LOCTEXT("GetVariableFormat", "Get {0}");
194   Объявляет — static const FTextFormat SetVariableFormat = LOCTEXT("SetVariableFormat", "Set {0}");
196   Объявляет — FText MenuDesc;
197   Объявляет — FText ToolTip;
199   Если (VariableAccessorChoice == EVariableAccessorChoice::Get)
201     Записывает в MenuDesc значение FText::Format(GetVariableFormat, FText::FromName(Name))
202     Записывает в ToolTip значение FText::FromString(FString::Printf(TEXT("Get the value of variable %s"), *Name.ToString()))
204   Иначе
204     Если (VariableAccessorChoice == EVariableAccessorChoice::Set)
206       Записывает в MenuDesc значение FText::Format(SetVariableFormat, FText::FromName(Name))
207       Записывает в ToolTip значение FText::FromString(FString::Printf(TEXT("Set the value of variable %s"), *Name.ToString()))
209     Иначе
211       Записывает в MenuDesc значение FText::FromName(Name)
214   Вызывает UpdateSearchData(MenuDesc, ToolTip, VariablesCategory, FText::GetEmpty())
```

<a id="sym-339668"></a>

## FAnimNextSchemaAction_Variable::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 218 · function

```
UEdGraphNode * FAnimNextSchemaAction_Variable::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 218–408

```
220 Объявляет — const auto AddNodeLambda = [](UEdGraph* ParentGraph, FName InName, const FString& InSourceObjectPath, const FString& InTypeName, const FString& InTypeObjectPath, const FVector2f& Location, const bool bIsGetter) -> URigVMEdGraphNode* { IRigVMClientHost* Host = ParentGraph->GetImplementingOuter<IRigVMClientHost>(); if(Host == nullptr) { return nullptr; } URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(ParentGraph); if(EdGraph == nullptr) { return nullptr; } URigVMEdGraphNode* NewNode = nullptr; FString NodeName; FScopedTransaction Transaction(LOCTEXT("AddVariableNode", "Add Variable Node")); UAnimNextControllerBase* Controller = CastChecked<UAnimNextControllerBase>(Host->GetRigVMClient()->GetController(ParentGraph)); Controller->OpenUndoBracket(TEXT("Add Variable")); UObject* CPPTypeObject = nullptr; if (!InTypeObjectPath.IsEmpty()) { CPPTypeObject = RigVMTypeUtils::FindObjectFromCPPTypeObjectPath<UObject>(InTypeObjectPath); if (CPPTypeObject == nullptr) { Controller->CancelUndoBracket(); return nullptr; } } UObject* SourceObject = nullptr; if (!InSourceObjectPath.IsEmpty()) { SourceObject = RigVMTypeUtils::FindObjectFromCPPTypeObjectPath<UObject>(InSourceObjectPath); } if (SourceObject == nullptr) { Controller->CancelUndoBracket(); return nullptr; } if (UUAFRigVMAsset* VariableOwningRigVMAsset = Cast<UUAFRigVMAsset>(SourceObject)) { // Satisfy host dependency if (UUAFRigVMAssetEditorData* OwnerEditorData = ParentGraph->GetTypedOuter<UUAFRigVMAssetEditorData>()) { if (UUAFRigVMAssetEditorData* VariableOwnerEditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData(VariableOwningRigVMAsset)) { if (OwnerEditorData != VariableOwnerEditorData) { if (IUAFRigVMExportInterface* VariableExport = Cast<IUAFRigVMExportInterface>(VariableOwnerEditorData->FindEntry(InName))) { if (VariableExport->GetExportAccessSpecifier() != EAnimNextExportAccessSpecifier::Public) { UE::UAF::UncookedOnly::FCompilationScope CompileScope(LOCTEXT("ForceVariablePublicJobName", "Force Variable Public Access"), VariableOwningRigVMAsset); VariableExport->SetExportAccessSpecifier(EAnimNextExportAccessSpecifier::Public); } } if (!OwnerEditorData->FindEntry(VariableOwningRigVMAsset->GetFName())) { UE::UAF::UncookedOnly::FCompilationScope CompileScope(LOCTEXT("AddSharedAssetJobName", "Add Shared Asset dependency"), ParentGraph->GetTypedOuter<UUAFRigVMAsset>()); UUAFSharedVariables* VariableOwningSharedVariables = UE::UAF::UncookedOnly::FUtils::GetAsset<UUAFSharedVariables>(VariableOwnerEditorData); OwnerEditorData->AddSharedVariables(VariableOwningSharedVariables, true, false); } } } } } URigVMNode* ModelNode = nullptr; // If the variable is from 'this' asset, we just need a standard variable node if (ParentGraph->GetTypedOuter<UUAFSharedVariables>() == SourceObject) { ModelNode = Controller->AddVariableNode(InName, InTypeName, CPPTypeObject, bIsGetter, FString(), FDeprecateSlateVector2D(Location), NodeName, true, true); } else { ModelNode = Controller->AddSharedVariableNode(InSourceObjectPath, InName, InTypeName, InTypeObjectPath, bIsGetter, FString(), FDeprecateSlateVector2D(Location), NodeName, true, true); } if (ModelNode) { for (UEdGraphNode* Node : ParentGraph->Nodes) { if (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(Node)) { if (RigNode->GetModelNodeName() == ModelNode->GetFName()) { NewNode = RigNode; break; } } } if (NewNode) { Controller->ClearNodeSelection(true, true); Controller->SelectNode(ModelNode, true, true, true); } Controller->CloseUndoBracket(); } else { Controller->CancelUndoBracket(); } return NewNode; };
338 Если (VariableAccessorChoice == EVariableAccessorChoice::Deferred)
340   Объявляет — static const FName MenuName = "UAFVariableDragDropMenu";
341   Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
343     Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
344     Вызывает Menu->AddDynamicSection("VariableGetterSetter", FNewToolMenuDelegate::CreateLambda([AddNodeLambda](UToolMenu* InMenu) { const UUAFVariableDragDropContext* Context = InMenu->FindContext<UUAFVariableDragDropContext>(); if (Context == nullptr) { return; } FToolMenuSection& Section = InMenu->AddSection("VariableGetterSetter", FText::Format(LOCTEXT("SectionFormat", "Variable {0}"), FText::FromName(Context->Name))); Section.AddMenuEntry( "GetVariable", FText::Format(LOCTEXT("GetterFormat", "Get {0}"), FText::FromName(Context->Name)), FText::Format(LOCTEXT("GetterTooltipFormat", "Adds a getter node for variable {0}"), FText::FromName(Context->Name)), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([AddNodeLambda, Context] { AddNodeLambda(Context->ParentGraph, Context->Name, Context->SourceObjectPath, Context->TypeName, Context->TypeObjectPath, Context->Location, true); }), FCanExecuteAction() )); Section.AddMenuEntry( "SetVariable", FText::Format(LOCTEXT("SetterFormat", "Set {0}"), FText::FromName(Context->Name)), FText::Format(LOCTEXT("SetterTooltipFormat", "Adds a setter node for variable {0}"), FText::FromName(Context->Name)), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([AddNodeLambda, Context] { AddNodeLambda(Context->ParentGraph, Context->Name, Context->SourceObjectPath, Context->TypeName, Context->TypeObjectPath, Context->Location, false); }), FCanExecuteAction() )); }))
382   Объявляет — UUAFVariableDragDropContext* Context = NewObject<UUAFVariableDragDropContext>();
383   Записывает в Context->ParentGraph значение ParentGraph
384   Записывает в Context->Name значение Name
385   Записывает в Context->Location значение Location
386   Записывает в Context->SourceObjectPath значение SourceObjectPath
387   Записывает в Context->TypeName значение TypeName
388   Записывает в Context->TypeObjectPath значение TypeObjectPath
390   Объявляет — FToolMenuContext ToolMenuContext;
391   Вызывает ToolMenuContext.AddObject(Context)
393   Вызывает FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), UToolMenus::Get()->GenerateWidget(MenuName, ToolMenuContext), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
401   Возвращает nullptr
403 Иначе
405   Объявляет — const bool bIsGetter = VariableAccessorChoice == EVariableAccessorChoice::Get;
406   Возвращает AddNodeLambda(ParentGraph, Name, SourceObjectPath, TypeName, TypeObjectPath, Location, bIsGetter)
```

<a id="sym-339669"></a>

## FAnimNextSchemaAction_Variable::PerformAction::__anon58a815090102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 221 · function

```
URigVMEdGraphNode * FAnimNextSchemaAction_Variable::PerformAction::__anon58a815090102(UEdGraph* ParentGraph, FName InName, const FString& InSourceObjectPath, const FString& InTypeName, const FString& InTypeObjectPath, const FVector2f& Location, const bool bIsGetter)
```

Лямбда AST · строки 221–336

```
220 Захват лямбды — []
222 Объявляет — IRigVMClientHost* Host = ParentGraph->GetImplementingOuter<IRigVMClientHost>();
223 Если (Host == nullptr)
225   Возвращает nullptr
228 Объявляет — URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(ParentGraph);
229 Если (EdGraph == nullptr)
231   Возвращает nullptr
234 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
236 Объявляет — FString NodeName;
238 Объявляет — FScopedTransaction Transaction(LOCTEXT("AddVariableNode", "Add Variable Node"));
240 Объявляет — UAnimNextControllerBase* Controller = CastChecked<UAnimNextControllerBase>(Host->GetRigVMClient()->GetController(ParentGraph));
241 Вызывает Controller->OpenUndoBracket(TEXT("Add Variable"))
243 Объявляет — UObject* CPPTypeObject = nullptr;
244 Если (!InTypeObjectPath.IsEmpty())
246   Записывает в CPPTypeObject значение RigVMTypeUtils::FindObjectFromCPPTypeObjectPath<UObject>(InTypeObjectPath)
248   Если (CPPTypeObject == nullptr)
250     Вызывает Controller->CancelUndoBracket()
251     Возвращает nullptr
255 Объявляет — UObject* SourceObject = nullptr;
256 Если (!InSourceObjectPath.IsEmpty())
258   Записывает в SourceObject значение RigVMTypeUtils::FindObjectFromCPPTypeObjectPath<UObject>(InSourceObjectPath)
261 Если (SourceObject == nullptr)
263   Вызывает Controller->CancelUndoBracket()
264   Возвращает nullptr
267 Если (UUAFRigVMAsset* VariableOwningRigVMAsset = Cast<UUAFRigVMAsset>(SourceObject))
270   Если (UUAFRigVMAssetEditorData* OwnerEditorData = ParentGraph->GetTypedOuter<UUAFRigVMAssetEditorData>())
272     Если (UUAFRigVMAssetEditorData* VariableOwnerEditorData = UE::UAF::UncookedOnly::FUtils::GetEditorData(VariableOwningRigVMAsset))
274       Если (OwnerEditorData != VariableOwnerEditorData)
276         Если (IUAFRigVMExportInterface* VariableExport = Cast<IUAFRigVMExportInterface>(VariableOwnerEditorData->FindEntry(InName)))
278           Если (VariableExport->GetExportAccessSpecifier() != EAnimNextExportAccessSpecifier::Public)
280             Объявляет — UE::UAF::UncookedOnly::FCompilationScope CompileScope(LOCTEXT("ForceVariablePublicJobName", "Force Variable Public Access"), VariableOwningRigVMAsset);
281             Вызывает VariableExport->SetExportAccessSpecifier(EAnimNextExportAccessSpecifier::Public)
285         Если (!OwnerEditorData->FindEntry(VariableOwningRigVMAsset->GetFName()))
287           Объявляет — UE::UAF::UncookedOnly::FCompilationScope CompileScope(LOCTEXT("AddSharedAssetJobName", "Add Shared Asset dependency"), ParentGraph->GetTypedOuter<UUAFRigVMAsset>());
289           Объявляет — UUAFSharedVariables* VariableOwningSharedVariables = UE::UAF::UncookedOnly::FUtils::GetAsset<UUAFSharedVariables>(VariableOwnerEditorData);
290           Вызывает OwnerEditorData->AddSharedVariables(VariableOwningSharedVariables, true, false)
297 Объявляет — URigVMNode* ModelNode = nullptr;
300 Если (ParentGraph->GetTypedOuter<UUAFSharedVariables>() == SourceObject)
302   Записывает в ModelNode значение Controller->AddVariableNode(InName, InTypeName, CPPTypeObject, bIsGetter, FString(), FDeprecateSlateVector2D(Location), NodeName, true, true)
304 Иначе
306   Записывает в ModelNode значение Controller->AddSharedVariableNode(InSourceObjectPath, InName, InTypeName, InTypeObjectPath, bIsGetter, FString(), FDeprecateSlateVector2D(Location), NodeName, true, true)
309 Если (ModelNode)
311   Перебор — for (UEdGraphNode* Node : ParentGraph->Nodes)
313     Если (URigVMEdGraphNode* RigNode = Cast<URigVMEdGraphNode>(Node))
315       Если (RigNode->GetModelNodeName() == ModelNode->GetFName())
317         Записывает в NewNode значение RigNode
318         Выходит из ближайшего цикла или switch — break;
323   Если (NewNode)
325     Вызывает Controller->ClearNodeSelection(true, true)
326     Вызывает Controller->SelectNode(ModelNode, true, true, true)
328   Вызывает Controller->CloseUndoBracket()
330 Иначе
332   Вызывает Controller->CancelUndoBracket()
335 Возвращает NewNode
```

<a id="sym-339670"></a>

## FAnimNextSchemaAction_Variable::PerformAction::__anon58a815090202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 345 · function

```
FAnimNextSchemaAction_Variable::PerformAction::__anon58a815090202(UToolMenu* InMenu)
```

Лямбда AST · строки 345–379

```
344 Захват лямбды — [AddNodeLambda]
346 Объявляет — const UUAFVariableDragDropContext* Context = InMenu->FindContext<UUAFVariableDragDropContext>();
347 Если (Context == nullptr)
349   Завершает вызов без значения
352 Объявляет — FToolMenuSection& Section = InMenu->AddSection("VariableGetterSetter", FText::Format(LOCTEXT("SectionFormat", "Variable {0}"), FText::FromName(Context->Name)));
354 Вызывает Section.AddMenuEntry( "GetVariable", FText::Format(LOCTEXT("GetterFormat", "Get {0}"), FText::FromName(Context->Name)), FText::Format(LOCTEXT("GetterTooltipFormat", "Adds a getter node for variable {0}"), FText::FromName(Context->Name)), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([AddNodeLambda, Context] { AddNodeLambda(Context->ParentGraph, Context->Name, Context->SourceObjectPath, Context->TypeName, Context->TypeObjectPath, Context->Location, true); }), FCanExecuteAction() ))
367 Вызывает Section.AddMenuEntry( "SetVariable", FText::Format(LOCTEXT("SetterFormat", "Set {0}"), FText::FromName(Context->Name)), FText::Format(LOCTEXT("SetterTooltipFormat", "Adds a setter node for variable {0}"), FText::FromName(Context->Name)), FSlateIcon(), FUIAction( FExecuteAction::CreateLambda([AddNodeLambda, Context] { AddNodeLambda(Context->ParentGraph, Context->Name, Context->SourceObjectPath, Context->TypeName, Context->TypeObjectPath, Context->Location, false); }), FCanExecuteAction() ))
```

<a id="sym-339671"></a>

## FAnimNextSchemaAction_Variable::PerformAction::__anon58a815090202::__anon58a815090302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 361 · function

```
FAnimNextSchemaAction_Variable::PerformAction::__anon58a815090202::__anon58a815090302
```

Лямбда AST · строки 361–363

```
360 Захват лямбды — [AddNodeLambda, Context]
362 Вызывает AddNodeLambda(Context->ParentGraph, Context->Name, Context->SourceObjectPath, Context->TypeName, Context->TypeObjectPath, Context->Location, true)
```

<a id="sym-339672"></a>

## FAnimNextSchemaAction_Variable::PerformAction::__anon58a815090202::__anon58a815090402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 374 · function

```
FAnimNextSchemaAction_Variable::PerformAction::__anon58a815090202::__anon58a815090402
```

Лямбда AST · строки 374–376

```
373 Захват лямбды — [AddNodeLambda, Context]
375 Вызывает AddNodeLambda(Context->ParentGraph, Context->Name, Context->SourceObjectPath, Context->TypeName, Context->TypeObjectPath, Context->Location, false)
```

<a id="sym-339673"></a>

## FAnimNextSchemaAction_AddComment::FAnimNextSchemaAction_AddComment

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 412 · function

```
FAnimNextSchemaAction_AddComment::FAnimNextSchemaAction_AddComment()
```

AST · строки 412–415

```
413 Инициализирует — : FAnimNextSchemaAction(FText(), LOCTEXT("AddComment", "Add Comment..."), LOCTEXT("AddCommentTooltip", "Create a resizable comment box."))
414 Пустое тело функции.
```

<a id="sym-339674"></a>

## FAnimNextSchemaAction_AddComment::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 417 · function

```
UEdGraphNode * FAnimNextSchemaAction_AddComment::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 417–433

```
419 Объявляет — UEdGraphNode_Comment* const CommentTemplate = NewObject<UEdGraphNode_Comment>();
421 Объявляет — FVector2f SpawnLocation = Location;
422 Объявляет — FSlateRect Bounds;
424 Объявляет — TSharedPtr<SGraphEditor> GraphEditorPtr = SGraphEditor::FindGraphEditorForGraph(ParentGraph);
425 Если (GraphEditorPtr.IsValid() && GraphEditorPtr->GetBoundsForSelectedNodes(/*out*/ Bounds, 50.0f))
427   Вызывает CommentTemplate->SetBounds(Bounds)
428   Записывает в SpawnLocation.X значение CommentTemplate->NodePosX
429   Записывает в SpawnLocation.Y значение CommentTemplate->NodePosY
432 Возвращает FEdGraphSchemaAction_NewNode::SpawnNodeFromTemplate<UEdGraphNode_Comment>(ParentGraph, CommentTemplate, SpawnLocation, bSelectNewNode)
```

<a id="sym-339675"></a>

## FAnimNextSchemaAction_AddComment::GetIconBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 435 · function

```
const FSlateBrush * FAnimNextSchemaAction_AddComment::GetIconBrush() const
```

AST · строки 435–438

```
437 Возвращает FAppStyle::Get().GetBrush("Icons.Comment")
```

<a id="sym-339676"></a>

## FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 442 · function

```
FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function(const FRigVMGraphFunctionHeader & InReferencedPublicFunctionHeader,const FText & InNodeCategory,const FText & InMenuDesc,const FText & InToolTip,const FText & InKeywords)
```

AST · строки 442–448

```
443 Инициализирует — : FAnimNextSchemaAction(InNodeCategory, InMenuDesc, InToolTip, InKeywords)
445 Записывает в ReferencedPublicFunctionHeader значение InReferencedPublicFunctionHeader
446 Записывает в NodeClass значение UAnimNextEdGraphNode::StaticClass()
447 Записывает в bIsLocalFunction значение true
```

<a id="sym-339677"></a>

## FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 450 · function

```
FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function(const URigVMLibraryNode * InFunctionLibraryNode,const FText & InNodeCategory,const FText & InMenuDesc,const FText & InToolTip,const FText & InKeywords)
```

AST · строки 450–456

```
451 Инициализирует — : FAnimNextSchemaAction(InNodeCategory, InMenuDesc, InToolTip, InKeywords)
453 Записывает в ReferencedPublicFunctionHeader значение InFunctionLibraryNode->GetFunctionHeader()
454 Записывает в NodeClass значение UAnimNextEdGraphNode::StaticClass()
455 Записывает в bIsLocalFunction значение true
```

<a id="sym-339678"></a>

## FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 458 · function

```
FAnimNextSchemaAction_Function::FAnimNextSchemaAction_Function(const URigVMLibraryNode * InFunctionLibraryNode)
```

AST · строки 458–467

```
459 Инициализирует — : FAnimNextSchemaAction(InFunctionLibraryNode ? FText::FromString(InFunctionLibraryNode->GetNodeCategory()) : FText::GetEmpty(), InFunctionLibraryNode ? FText::FromString(InFunctionLibraryNode->GetNodeDescription()) : FText::GetEmpty(), InFunctionLibraryNode ? InFunctionLibraryNode->GetToolTipText() : FText::GetEmpty(), InFunctionLibraryNode ? FText::FromString(InFunctionLibraryNode->GetNodeKeywords()) : FText::GetEmpty())
461 Если (InFunctionLibraryNode)
463   Записывает в ReferencedPublicFunctionHeader значение InFunctionLibraryNode->GetFunctionHeader()
465 Записывает в NodeClass значение UAnimNextEdGraphNode::StaticClass()
466 Записывает в bIsLocalFunction значение true
```

<a id="sym-339679"></a>

## FAnimNextSchemaAction_Function::GetIconBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 469 · function

```
const FSlateBrush * FAnimNextSchemaAction_Function::GetIconBrush() const
```

Возвращает результат FAppStyle::GetBrush с аргументами "GraphEditor.Function_16x". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 469–472

```
471 Возвращает FAppStyle::GetBrush("GraphEditor.Function_16x")
```

<a id="sym-339680"></a>

## FAnimNextSchemaAction_Function::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 474 · function

```
UEdGraphNode * FAnimNextSchemaAction_Function::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 474–545

```
476 Объявляет — IRigVMClientHost* Host = ParentGraph->GetImplementingOuter<IRigVMClientHost>();
477 Объявляет — URigVMEdGraphNode* NewNode = nullptr;
478 Объявляет — URigVMEdGraph* EdGraph = Cast<URigVMEdGraph>(ParentGraph);
480 Если (Host != nullptr && EdGraph != nullptr)
482   Объявляет — FName Name = UE::UAF::Editor::FUtils::ValidateName(Cast<UObject>(Host), ReferencedPublicFunctionHeader.Name.ToString());
483   Объявляет — URigVMController* Controller = EdGraph->GetController();
485   Объявляет — FScopedTransaction Transaction(FText::Format(LOCTEXT("AddFunctionReferenceTransaction", "Add {0} Function Reference Node"), FText::FromName(Name)));
486   Вызывает Controller->OpenUndoBracket(FString::Printf(TEXT("Add '%s' Node"), *Name.ToString()))
488   Объявляет — URigVMController* FunctionGraphController = nullptr;
490   Объявляет — TScriptInterface<IRigVMGraphFunctionHost> FunctionHost = ReferencedPublicFunctionHeader.GetFunctionHostObject();
491   Объявляет — IRigVMGraphFunctionHost* ReferenceHost = EdGraph->GetImplementingOuter<IRigVMGraphFunctionHost>();
492   Если (FunctionHost && FunctionHost != ReferenceHost)
494     Если (!FunctionHost->GetRigVMGraphFunctionStore()->IsFunctionPublic(ReferencedPublicFunctionHeader.LibraryPointer))
496       Если (const UUAFRigVMAssetEditorData* FunctionEditorData = Cast<UUAFRigVMAssetEditorData>(ReferencedPublicFunctionHeader.LibraryPointer.HostObject.TryLoad()))
498         Записывает в FunctionGraphController значение FunctionEditorData->GetController(FunctionEditorData->GetLocalFunctionLibrary()->GetRootGraph())
499         Вызывает FunctionGraphController->OpenUndoBracket(FString::Printf(TEXT("Mark '%s' as Public"), *Name.ToString()))
500         Вызывает FunctionGraphController->MarkFunctionAsPublic(ReferencedPublicFunctionHeader.Name, true, true, true)
505   Если (URigVMFunctionReferenceNode* ModelNode = Controller->AddFunctionReferenceNodeFromDescription(ReferencedPublicFunctionHeader, FDeprecateSlateVector2D(Location), Name.ToString(), true, true))
507     Записывает в NewNode значение Cast<URigVMEdGraphNode>(EdGraph->FindNodeForModelNodeName(ModelNode->GetFName()))
508     Вызывает check(NewNode)
510     Если (NewNode)
512       Вызывает Controller->ClearNodeSelection(true, true)
513       Вызывает Controller->SelectNode(ModelNode, true, true, true)
516     Перебор — for (const URigVMPin* Pin : ModelNode->GetPins())
518       Если (!Pin->IsDefinedAsInputVariable())
520         Переходит к следующей итерации — continue;
522       Вызывает Controller->BindPinToVariable(Pin->GetPinPath(), Pin->GetName())
525     Вызывает Controller->CloseUndoBracket()
526     Если (FunctionGraphController)
528       Вызывает FunctionGraphController->CloseUndoBracket()
531   Иначе
533     Вызывает Controller->CancelUndoBracket()
536     Если (FunctionGraphController)
538       Вызывает FunctionGraphController->CancelUndoBracket()
540     Вызывает Transaction.Cancel()
544 Возвращает NewNode
```

<a id="sym-339681"></a>

## FAnimNextSchemaAction_PromoteToVariable::FAnimNextSchemaAction_PromoteToVariable

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 547 · function

```
FAnimNextSchemaAction_PromoteToVariable::FAnimNextSchemaAction_PromoteToVariable()
```

AST · строки 547–550

```
548 Инициализирует — : FAnimNextSchemaAction(FText(), LOCTEXT("PromoteToVariable", "Promote to Variable..."), LOCTEXT("AddVariableTooltip", "Adds a variable of the pin type to the currently open asset."))
549 Пустое тело функции.
```

<a id="sym-339682"></a>

## FAnimNextSchemaAction_PromoteToVariable::PerformAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 552 · function

```
UEdGraphNode * FAnimNextSchemaAction_PromoteToVariable::PerformAction(UEdGraph * ParentGraph,TArray<UEdGraphPin * > & FromPins,const FVector2f & Location,bool bSelectNewNode)
```

AST · строки 552–622

```
555 Объявляет — UEdGraphNode* Result = nullptr;
556 Если (ParentGraph)
558   Объявляет — IRigVMClientHost* Host = ParentGraph->GetImplementingOuter<IRigVMClientHost>();
559   Если (Host == nullptr)
561     Возвращает nullptr
563   Если (UUAFRigVMAssetEditorData* EditorData = Cast<UUAFRigVMAssetEditorData>(Host))
565     Если (FromPins.Num() == 1)
567       Если (UEdGraphPin* FromPin = FromPins[0])
569         Объявляет — UUAFRigVMAsset* RigVMAsset = UE::UAF::UncookedOnly::FUtils::GetAsset(EditorData);
570         Объявляет — const FAnimNextParamType ParamType = UE::UAF::UncookedOnly::FUtils::GetParamTypeFromPinType(FromPin->PinType);
571         Если (ParamType.IsValid() && EditorData)
573           Объявляет — FScopedTransaction Transaction(LOCTEXT("PromoteToVariableTransaction", "Promote to Variable"));
575           Объявляет — FString BaseName = FromPin->GetDisplayName().ToString();
576           Вызывает BaseName.ReplaceCharInline(' ', '_')
578           Объявляет — const FName BaseFName = FName(*BaseName);
579           Объявляет — const FName NewVariableName = UE::UAF::UncookedOnly::FUtils::GetValidVariableName(EditorData, BaseFName);
580           Если (UAnimNextVariableEntry* VariableEntry = EditorData->AddVariable(NewVariableName, ParamType, FromPin->GetDefaultAsString()))
582             Объявляет — UAnimNextControllerBase* Controller = CastChecked<UAnimNextControllerBase>(Host->GetRigVMClient()->GetController(ParentGraph));
583             Вызывает Controller->OpenUndoBracket(TEXT("Promote to Variable"))
585             Объявляет — const FAnimNextSchemaAction_Variable::EVariableAccessorChoice AccessorType = FromPin->Direction == EEdGraphPinDirection::EGPD_Input ? FAnimNextSchemaAction_Variable::EVariableAccessorChoice::Get : FAnimNextSchemaAction_Variable::EVariableAccessorChoice::Set;
586             Объявляет — FAnimNextSchemaAction_Variable Action(VariableEntry->GetVariableName(), RigVMAsset, VariableEntry->GetType(), AccessorType);
588             Если (URigVMEdGraphNode* RigVMEdNode = Cast<URigVMEdGraphNode>(Action.PerformAction(ParentGraph, FromPins, Location)))
590               Если (URigVMVariableNode* SpawnedVariableNode = Cast<URigVMVariableNode>(RigVMEdNode->GetModelNode()))
592                 Объявляет — const URigVMEdGraphNode* RigVMNode = Cast<URigVMEdGraphNode>(FromPin->GetOwningNode());
593                 Объявляет — const URigVMPin* FromRigPin = RigVMNode->FindModelPinFromGraphPin(FromPin);
595                 Объявляет — const FString FromPinPath = FromPin->Direction == EEdGraphPinDirection::EGPD_Input ? SpawnedVariableNode->GetValuePin()->GetPinPath() : FromRigPin->GetPinPath();
596                 Объявляет — const FString ToPinPath = FromPin->Direction == EEdGraphPinDirection::EGPD_Output ? SpawnedVariableNode->GetValuePin()->GetPinPath() : FromRigPin->GetPinPath();
598                 Вызывает RigVMNode->GetController()->AddLink(FromPinPath, ToPinPath, true, true)
601               Записывает в Result значение RigVMEdNode
604             Если (Result != nullptr)
606               Вызывает Controller->CloseUndoBracket()
608             Иначе
610               Вызывает Controller->CancelUndoBracket()
621 Возвращает Result
```

<a id="sym-339683"></a>

## FAnimNextSchemaAction_PromoteToVariable::GetIconBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/GraphEditorSchemaActions.cpp, строка 624 · function

```
const FSlateBrush * FAnimNextSchemaAction_PromoteToVariable::GetIconBrush() const
```

Возвращает результат FAnimNextSchemaAction::GetIconBrush без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 624–627

```
626 Возвращает FAnimNextSchemaAction::GetIconBrush()
```

<a id="sym-339684"></a>

## UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 33 · function

```
UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode(SSceneOutliner * InOutliner,const TSharedRef<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditor)
```

AST · строки 33–302

```
33 Инициализирует — : ISceneOutlinerMode(InOutliner), WeakWorkspaceEditor(InWorkspaceEditor)
35 Записывает в CommandList значение MakeShared<FUICommandList>()
37 Вызывает RegisterDragDropOperationConstructor<FOutlinerCategoryItem>([](const FSceneOutlinerTreeItemPtr& InItem)-> TSharedPtr<FDragDropOperation> { FOutlinerCategoryItem* CategoryItem = InItem->CastTo<FOutlinerCategoryItem>(); check(CategoryItem); TSharedPtr<FCategoryDragDropOp> Op = FCategoryDragDropOp::New(StaticCastSharedRef<FOutlinerCategoryItem>(CategoryItem->AsShared())); return Op; })
47 Вызывает RegisterDragDropOperationParser<FCategoryDragDropOp>([](FSceneOutlinerDragDropPayload& OutPayload, const FDragDropOperation& InDragDropOperation) { check(InDragDropOperation.IsOfType<FCategoryDragDropOp>()); const FCategoryDragDropOp& CategoryDragDropOp = static_cast<const FCategoryDragDropOp&>(InDragDropOperation); OutPayload.DraggedItems.Add(CategoryDragDropOp.WeakItem.Pin()); })
55 Вызывает RegisterDragDropOperator<FOutlinerCategoryItem, FOutlinerEntryItem, FCategoryDragDropOp>([](const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo) -> FReply { TSharedRef<FCategoryDragDropOp> CategoryDropOp = StaticCastSharedRef<FCategoryDragDropOp>(DragDropOperation); const FOutlinerEntryItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerEntryItem>(); TSharedPtr<FOutlinerCategoryItem> DropCategoryItem = CategoryDropOp->WeakItem.Pin(); if (DropCategoryItem.IsValid()) { const FStringView ItemCategoryPath = DragOverItem->GetCategoryPath(); if (!ItemCategoryPath.IsEmpty() ) { const UUAFRigVMAsset* ThisAsset = DragOverItem->WeakOwner.Get(); const UUAFRigVMAsset* OtherAsset = DropCategoryItem->WeakOwner.Get(); const FText EntryCategoryText = FText::FromStringView(ItemCategoryPath); const FText DragCategoryText = FText::FromString(DropCategoryItem->CategoryName); if (ThisAsset == OtherAsset && ItemCategoryPath != DropCategoryItem->CategoryPath) { const FText FormattedMessage = FText::Format(LOCTEXT("MakeSubCategory", "Make {0} a sub-category of {1}"), DragCategoryText, EntryCategoryText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); return FReply::Handled(); } else if (ThisAsset && ThisAsset != OtherAsset) { const FText ThisAssetText = FText::FromString(ThisAsset->GetName()); const FText FormattedMessage = FText::Format(LOCTEXT("MoveAndSubCategory", "Move {0} to {1} and make a sub-category of {2}"), DragCategoryText, ThisAssetText, EntryCategoryText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); return FReply::Handled(); } } } return FReply::Unhandled(); }, [this](ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation) { TSharedRef<const FCategoryDragDropOp> CategoryDropOp = StaticCastSharedRef<const FCategoryDragDropOp>(DragDropOperation); FOutlinerEntryItem* DroppedOnItem = DroppedOnTreeItem.CastTo<FOutlinerEntryItem>(); TSharedPtr<FOutlinerCategoryItem> DropCategoryItem = CategoryDropOp->WeakItem.Pin(); if (DropCategoryItem.IsValid()) { const FStringView ItemCategoryPath = DroppedOnItem->GetCategoryPath(); if (!ItemCategoryPath.IsEmpty()) { const FText EntryCategoryText = FText::FromStringView(ItemCategoryPath); const FText DropCategoryText = FText::FromString(DropCategoryItem->ParentCategoryName); const FString NewCategoryName = FString(ItemCategoryPath) + TEXT("|") + DropCategoryItem->CategoryName; UUAFRigVMAsset* ThisAsset = DroppedOnItem->WeakOwner.Get(); UUAFRigVMAsset* OtherAsset = DropCategoryItem->WeakOwner.Get(); if (ThisAsset && ThisAsset == OtherAsset && ItemCategoryPath != DropCategoryItem->CategoryPath) { const FText FormattedMessage = FText::Format(LOCTEXT("MakeSubCategory", "Make {0} a sub-category of {1}"), DropCategoryText, EntryCategoryText); FScopedTransaction Transaction(FormattedMessage); DropCategoryItem->Rename( FText::FromString(NewCategoryName)); return true; } else if (ThisAsset && OtherAsset && ThisAsset != OtherAsset) { const FText ThisAssetText = FText::FromString(ThisAsset->GetName()); const FText FormattedMessage = FText::Format(LOCTEXT("MoveAndSubCategory", "Move {0} to {1} and make a sub-category of {2}"), DropCategoryText, ThisAssetText, EntryCategoryText); FScopedTransaction Transaction(FormattedMessage); DropCategoryItem->Rename(FText::FromString(NewCategoryName)); MoveCategoryToAsset(NewCategoryName, OtherAsset, ThisAsset); return true; } } } return false; })
131 Вызывает RegisterDragDropOperator<FOutlinerCategoryItem, FOutlinerAssetItem, FCategoryDragDropOp>([](const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo) -> FReply { TSharedRef<FCategoryDragDropOp> CategoryDropOp = StaticCastSharedRef<FCategoryDragDropOp>(DragDropOperation); const FOutlinerAssetItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerAssetItem>(); TSharedPtr<FOutlinerCategoryItem> DropCategoryItem = CategoryDropOp->WeakItem.Pin(); if (DropCategoryItem.IsValid()) { const UUAFRigVMAsset* ThisAsset = DragOverItem->SoftAsset.Get(); const UUAFRigVMAsset* OtherOwner = DropCategoryItem->WeakOwner.Get(); if (ThisAsset) { const FText OtherCategoryText = FText::FromString(DropCategoryItem->GetDisplayString()); const FText ThisAssetText = FText::FromString(DragOverItem->GetDisplayString()); if (ThisAsset != OtherOwner) { const FText FormattedMessage = FText::Format(LOCTEXT("MoveCategory", "Move Category {0} to {1}"), OtherCategoryText, ThisAssetText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } else { const FText FormattedMessage = FText::Format(LOCTEXT("CannotMoveCategoryToExitingAsset", "Category {0} is already part of {1}"), OtherCategoryText, ThisAssetText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FormattedMessage); } return FReply::Handled(); } } return FReply::Unhandled(); }, [this](ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation) { TSharedRef<const FCategoryDragDropOp> CategoryDropOp = StaticCastSharedRef<const FCategoryDragDropOp>(DragDropOperation); const FOutlinerAssetItem* DroppedOnItem = DroppedOnTreeItem.CastTo<FOutlinerAssetItem>(); TSharedPtr<FOutlinerCategoryItem> DropCategoryItem = CategoryDropOp->WeakItem.Pin(); if (DropCategoryItem.IsValid()) { UUAFRigVMAsset* ThisAsset = DroppedOnItem->SoftAsset.Get(); UUAFRigVMAsset* OtherAsset = DropCategoryItem->WeakOwner.Get(); if (ThisAsset) { const FText OtherCategoryText = FText::FromString(DropCategoryItem->GetDisplayString()); const FText ThisAssetText = FText::FromString(DroppedOnItem->GetDisplayString()); if (ThisAsset != OtherAsset) { const FText FormattedMessage = FText::Format(LOCTEXT("MoveCategory", "Move Category {0} to {1}"), OtherCategoryText, ThisAssetText); FScopedTransaction Transaction(FormattedMessage); MoveCategoryToAsset(DropCategoryItem->CategoryPath, OtherAsset, ThisAsset); } return true; } } return false; })
193 Вызывает RegisterDragDropOperator<FOutlinerCategoryItem, FOutlinerCategoryItem, FCategoryDragDropOp>([](const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo) -> FReply { TSharedRef<FCategoryDragDropOp> CategoryDropOp = StaticCastSharedRef<FCategoryDragDropOp>(DragDropOperation); const FOutlinerCategoryItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerCategoryItem>(); TSharedPtr<FOutlinerCategoryItem> DropCategoryItem = CategoryDropOp->WeakItem.Pin(); if (DropCategoryItem.IsValid() && (DropCategoryItem.Get() != DragOverItem)) { const UUAFRigVMAsset* ThisOwner = DragOverItem->WeakOwner.Get(); const UUAFRigVMAsset* OtherOwner = DropCategoryItem->WeakOwner.Get(); const FText OtherCategoryText = FText::FromString(DropCategoryItem->GetDisplayString()); const FText ThisParentCategoryText = FText::FromString(DragOverItem->ParentCategoryName); if (ThisOwner && ThisOwner == OtherOwner) { FString OtherCategoryParentPath = DropCategoryItem->CategoryPath; OtherCategoryParentPath.RemoveFromEnd(DropCategoryItem->CategoryName); FString ThisCategoryParentPath = DragOverItem->CategoryPath; ThisCategoryParentPath.RemoveFromEnd(DragOverItem->CategoryName); if (!DragOverItem->ParentCategoryName.IsEmpty() && OtherCategoryParentPath != ThisCategoryParentPath) { const FText FormattedMessage = FText::Format(LOCTEXT("MakeSubCategory", "Make {0} a sub-category of {1}"), OtherCategoryText, ThisParentCategoryText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } else { const FText FormattedMessage = FText::Format(LOCTEXT("ReorderCategory", "Reorder {0} before {1}"), OtherCategoryText, ThisParentCategoryText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); } return FReply::Handled(); } else if (ThisOwner) { const FText ThisAssetText = FText::FromString(DragOverItem->WeakOwner.Get()->GetName()); const FText FormattedMessage = FText::Format(LOCTEXT("MoveReorderCategory", "Move {0} to {1} and reorder before of {2}"), OtherCategoryText, ThisAssetText, ThisParentCategoryText); OutValidationInfo = FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage); return FReply::Handled(); } } return FReply::Unhandled(); }, [this](ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation) { TSharedRef<const FCategoryDragDropOp> CategoryDropOp = StaticCastSharedRef<const FCategoryDragDropOp>(DragDropOperation); FOutlinerCategoryItem* DroppedOnItem = DroppedOnTreeItem.CastTo<FOutlinerCategoryItem>(); TSharedPtr<FOutlinerCategoryItem> DropCategoryItem = CategoryDropOp->WeakItem.Pin(); if (DropCategoryItem.IsValid()) { const FString ThisCategoryName = DroppedOnItem->CategoryName; const FString OtherCategoryName = DropCategoryItem->CategoryName; UUAFRigVMAsset* ThisAsset = DroppedOnItem->WeakOwner.Get(); UUAFRigVMAsset* OtherAsset = DropCategoryItem->WeakOwner.Get(); const FText OtherCategoryText = FText::FromString(DropCategoryItem->GetDisplayString()); const FText ThisCategoryText = FText::FromString(DroppedOnItem->GetDisplayString()); if (ThisAsset && ThisAsset == OtherAsset) { FString OtherCategoryParentPath = DropCategoryItem->CategoryPath; OtherCategoryParentPath.RemoveFromEnd(DropCategoryItem->CategoryName); FString ThisCategoryParentPath = DroppedOnItem->CategoryPath; ThisCategoryParentPath.RemoveFromEnd(DroppedOnItem->CategoryName); const FString NewCategoryName = ThisCategoryParentPath + DropCategoryItem->CategoryName; if (!DroppedOnItem->ParentCategoryName.IsEmpty() && OtherCategoryParentPath != ThisCategoryParentPath) { const FText FormattedMessage = FText::Format(LOCTEXT("MakeSubCategory", "Make {0} a sub-category of {1}"), OtherCategoryText, ThisCategoryText); FScopedTransaction Transaction(FormattedMessage); ReorderCategoryItem(DropCategoryItem, StaticCastSharedRef<FOutlinerCategoryItem>(DroppedOnItem->AsShared())); DropCategoryItem->Rename(FText::FromString(NewCategoryName)); } else { const FText FormattedMessage = FText::Format(LOCTEXT("ReorderCategory", "Reorder {0} before {1}"), OtherCategoryText, ThisCategoryText); FScopedTransaction Transaction(FormattedMessage); ReorderCategoryItem(DropCategoryItem, StaticCastSharedRef<FOutlinerCategoryItem>(DroppedOnItem->AsShared())); } return true; } else if (ThisAsset && OtherAsset) { const FText ThisAssetText = FText::FromString(ThisAsset->GetName()); const FText FormattedMessage = FText::Format(LOCTEXT("MoveReorderCategory", "Move {0} to {1} and reorder before of {2}"), OtherCategoryText, ThisAssetText, ThisCategoryText); FScopedTransaction Transaction(FormattedMessage); MoveCategoryToAsset(DropCategoryItem->CategoryPath, OtherAsset, ThisAsset); ReorderCategory(DropCategoryItem->CategoryPath, DroppedOnItem->CategoryPath, ThisAsset); return true; } } return false; })
```

<a id="sym-339685"></a>

## UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 38 · function

```
TSharedPtr<FDragDropOperation> UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0102(const FSceneOutlinerTreeItemPtr& InItem)
```

Лямбда AST · строки 38–45

```
37 Захват лямбды — []
39 Объявляет — FOutlinerCategoryItem* CategoryItem = InItem->CastTo<FOutlinerCategoryItem>();
40 Вызывает check(CategoryItem)
42 Объявляет — TSharedPtr<FCategoryDragDropOp> Op = FCategoryDragDropOp::New(StaticCastSharedRef<FOutlinerCategoryItem>(CategoryItem->AsShared()));
44 Возвращает Op
```

<a id="sym-339686"></a>

## UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 48 · function

```
UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0202(FSceneOutlinerDragDropPayload& OutPayload, const FDragDropOperation& InDragDropOperation)
```

Лямбда AST · строки 48–53

```
47 Захват лямбды — []
49 Вызывает check(InDragDropOperation.IsOfType<FCategoryDragDropOp>())
50 Объявляет — const FCategoryDragDropOp& CategoryDragDropOp = static_cast<const FCategoryDragDropOp&>(InDragDropOperation);
52 Вызывает OutPayload.DraggedItems.Add(CategoryDragDropOp.WeakItem.Pin())
```

<a id="sym-339687"></a>

## UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 56 · function

```
FReply UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0302(const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo)
```

Лямбда AST · строки 56–89

```
55 Захват лямбды — []
57 Объявляет — TSharedRef<FCategoryDragDropOp> CategoryDropOp = StaticCastSharedRef<FCategoryDragDropOp>(DragDropOperation);
58 Объявляет — const FOutlinerEntryItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerEntryItem>();
59 Объявляет — TSharedPtr<FOutlinerCategoryItem> DropCategoryItem = CategoryDropOp->WeakItem.Pin();
60 Если (DropCategoryItem.IsValid())
62   Объявляет — const FStringView ItemCategoryPath = DragOverItem->GetCategoryPath();
63   Если (!ItemCategoryPath.IsEmpty() )
65     Объявляет — const UUAFRigVMAsset* ThisAsset = DragOverItem->WeakOwner.Get();
66     Объявляет — const UUAFRigVMAsset* OtherAsset = DropCategoryItem->WeakOwner.Get();
68     Объявляет — const FText EntryCategoryText = FText::FromStringView(ItemCategoryPath);
69     Объявляет — const FText DragCategoryText = FText::FromString(DropCategoryItem->CategoryName);
71     Если (ThisAsset == OtherAsset && ItemCategoryPath != DropCategoryItem->CategoryPath)
73       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MakeSubCategory", "Make {0} a sub-category of {1}"), DragCategoryText, EntryCategoryText);
74       Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
75       Возвращает FReply::Handled()
77     Иначе
77       Если (ThisAsset && ThisAsset != OtherAsset)
79         Объявляет — const FText ThisAssetText = FText::FromString(ThisAsset->GetName());
80         Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveAndSubCategory", "Move {0} to {1} and make a sub-category of {2}"), DragCategoryText, ThisAssetText, EntryCategoryText);
81         Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
83         Возвращает FReply::Handled()
88 Возвращает FReply::Unhandled()
```

<a id="sym-339688"></a>

## UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 91 · function

```
UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0402(ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation)
```

Лямбда AST · строки 91–129

```
90 Захват лямбды — [this]
92 Объявляет — TSharedRef<const FCategoryDragDropOp> CategoryDropOp = StaticCastSharedRef<const FCategoryDragDropOp>(DragDropOperation);
93 Объявляет — FOutlinerEntryItem* DroppedOnItem = DroppedOnTreeItem.CastTo<FOutlinerEntryItem>();
94 Объявляет — TSharedPtr<FOutlinerCategoryItem> DropCategoryItem = CategoryDropOp->WeakItem.Pin();
95 Если (DropCategoryItem.IsValid())
97   Объявляет — const FStringView ItemCategoryPath = DroppedOnItem->GetCategoryPath();
98   Если (!ItemCategoryPath.IsEmpty())
100     Объявляет — const FText EntryCategoryText = FText::FromStringView(ItemCategoryPath);
101     Объявляет — const FText DropCategoryText = FText::FromString(DropCategoryItem->ParentCategoryName);
102     Объявляет — const FString NewCategoryName = FString(ItemCategoryPath) + TEXT("|") + DropCategoryItem->CategoryName;
104     Объявляет — UUAFRigVMAsset* ThisAsset = DroppedOnItem->WeakOwner.Get();
105     Объявляет — UUAFRigVMAsset* OtherAsset = DropCategoryItem->WeakOwner.Get();
107     Если (ThisAsset && ThisAsset == OtherAsset && ItemCategoryPath != DropCategoryItem->CategoryPath)
109       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MakeSubCategory", "Make {0} a sub-category of {1}"), DropCategoryText, EntryCategoryText);
110       Объявляет — FScopedTransaction Transaction(FormattedMessage);
111       Вызывает DropCategoryItem->Rename( FText::FromString(NewCategoryName))
113       Возвращает true
115     Иначе
115       Если (ThisAsset && OtherAsset && ThisAsset != OtherAsset)
117         Объявляет — const FText ThisAssetText = FText::FromString(ThisAsset->GetName());
118         Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveAndSubCategory", "Move {0} to {1} and make a sub-category of {2}"), DropCategoryText, ThisAssetText, EntryCategoryText);
120         Объявляет — FScopedTransaction Transaction(FormattedMessage);
121         Вызывает DropCategoryItem->Rename(FText::FromString(NewCategoryName))
122         Вызывает MoveCategoryToAsset(NewCategoryName, OtherAsset, ThisAsset)
124         Возвращает true
128 Возвращает false
```

<a id="sym-339689"></a>

## UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 132 · function

```
FReply UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0502(const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo)
```

Лямбда AST · строки 132–162

```
131 Захват лямбды — []
133 Объявляет — TSharedRef<FCategoryDragDropOp> CategoryDropOp = StaticCastSharedRef<FCategoryDragDropOp>(DragDropOperation);
134 Объявляет — const FOutlinerAssetItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerAssetItem>();
135 Объявляет — TSharedPtr<FOutlinerCategoryItem> DropCategoryItem = CategoryDropOp->WeakItem.Pin();
136 Если (DropCategoryItem.IsValid())
138   Объявляет — const UUAFRigVMAsset* ThisAsset = DragOverItem->SoftAsset.Get();
139   Объявляет — const UUAFRigVMAsset* OtherOwner = DropCategoryItem->WeakOwner.Get();
141   Если (ThisAsset)
143     Объявляет — const FText OtherCategoryText = FText::FromString(DropCategoryItem->GetDisplayString());
144     Объявляет — const FText ThisAssetText = FText::FromString(DragOverItem->GetDisplayString());
146     Если (ThisAsset != OtherOwner)
148       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveCategory", "Move Category {0} to {1}"), OtherCategoryText, ThisAssetText);
149       Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
151     Иначе
153       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("CannotMoveCategoryToExitingAsset", "Category {0} is already part of {1}"), OtherCategoryText, ThisAssetText);
154       Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::IncompatibleGeneric, FormattedMessage)
157     Возвращает FReply::Handled()
161 Возвращает FReply::Unhandled()
```

<a id="sym-339690"></a>

## UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 164 · function

```
UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0602(ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation)
```

Лямбда AST · строки 164–191

```
163 Захват лямбды — [this]
165 Объявляет — TSharedRef<const FCategoryDragDropOp> CategoryDropOp = StaticCastSharedRef<const FCategoryDragDropOp>(DragDropOperation);
166 Объявляет — const FOutlinerAssetItem* DroppedOnItem = DroppedOnTreeItem.CastTo<FOutlinerAssetItem>();
167 Объявляет — TSharedPtr<FOutlinerCategoryItem> DropCategoryItem = CategoryDropOp->WeakItem.Pin();
168 Если (DropCategoryItem.IsValid())
170   Объявляет — UUAFRigVMAsset* ThisAsset = DroppedOnItem->SoftAsset.Get();
171   Объявляет — UUAFRigVMAsset* OtherAsset = DropCategoryItem->WeakOwner.Get();
173   Если (ThisAsset)
175     Объявляет — const FText OtherCategoryText = FText::FromString(DropCategoryItem->GetDisplayString());
176     Объявляет — const FText ThisAssetText = FText::FromString(DroppedOnItem->GetDisplayString());
178     Если (ThisAsset != OtherAsset)
180       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveCategory", "Move Category {0} to {1}"), OtherCategoryText, ThisAssetText);
182       Объявляет — FScopedTransaction Transaction(FormattedMessage);
183       Вызывает MoveCategoryToAsset(DropCategoryItem->CategoryPath, OtherAsset, ThisAsset)
186     Возвращает true
190 Возвращает false
```

<a id="sym-339691"></a>

## UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 194 · function

```
FReply UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0702(const ISceneOutlinerTreeItem& DragOverTreeItem, TSharedRef<FDragDropOperation> DragDropOperation, FSceneOutlinerDragValidationInfo& OutValidationInfo)
```

Лямбда AST · строки 194–240

```
193 Захват лямбды — []
195 Объявляет — TSharedRef<FCategoryDragDropOp> CategoryDropOp = StaticCastSharedRef<FCategoryDragDropOp>(DragDropOperation);
196 Объявляет — const FOutlinerCategoryItem* DragOverItem = DragOverTreeItem.CastTo<FOutlinerCategoryItem>();
198 Объявляет — TSharedPtr<FOutlinerCategoryItem> DropCategoryItem = CategoryDropOp->WeakItem.Pin();
199 Если (DropCategoryItem.IsValid() && (DropCategoryItem.Get() != DragOverItem))
201   Объявляет — const UUAFRigVMAsset* ThisOwner = DragOverItem->WeakOwner.Get();
202   Объявляет — const UUAFRigVMAsset* OtherOwner = DropCategoryItem->WeakOwner.Get();
204   Объявляет — const FText OtherCategoryText = FText::FromString(DropCategoryItem->GetDisplayString());
205   Объявляет — const FText ThisParentCategoryText = FText::FromString(DragOverItem->ParentCategoryName);
207   Если (ThisOwner && ThisOwner == OtherOwner)
209     Объявляет — FString OtherCategoryParentPath = DropCategoryItem->CategoryPath;
210     Вызывает OtherCategoryParentPath.RemoveFromEnd(DropCategoryItem->CategoryName)
212     Объявляет — FString ThisCategoryParentPath = DragOverItem->CategoryPath;
213     Вызывает ThisCategoryParentPath.RemoveFromEnd(DragOverItem->CategoryName)
215     Если (!DragOverItem->ParentCategoryName.IsEmpty() && OtherCategoryParentPath != ThisCategoryParentPath)
217       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MakeSubCategory", "Make {0} a sub-category of {1}"), OtherCategoryText, ThisParentCategoryText);
218       Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
220     Иначе
222       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("ReorderCategory", "Reorder {0} before {1}"), OtherCategoryText, ThisParentCategoryText);
223       Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
226     Возвращает FReply::Handled()
228   Иначе
228     Если (ThisOwner)
230       Объявляет — const FText ThisAssetText = FText::FromString(DragOverItem->WeakOwner.Get()->GetName());
231       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveReorderCategory", "Move {0} to {1} and reorder before of {2}"), OtherCategoryText, ThisAssetText, ThisParentCategoryText);
233       Записывает в OutValidationInfo значение FSceneOutlinerDragValidationInfo(ESceneOutlinerDropCompatibility::CompatibleGeneric, FormattedMessage)
235       Возвращает FReply::Handled()
239 Возвращает FReply::Unhandled()
```

<a id="sym-339692"></a>

## UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 242 · function

```
UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode::__anon643947cf0802(ISceneOutlinerTreeItem& DroppedOnTreeItem, TSharedRef<const FDragDropOperation> DragDropOperation)
```

Лямбда AST · строки 242–301

```
241 Захват лямбды — [this]
243 Объявляет — TSharedRef<const FCategoryDragDropOp> CategoryDropOp = StaticCastSharedRef<const FCategoryDragDropOp>(DragDropOperation);
244 Объявляет — FOutlinerCategoryItem* DroppedOnItem = DroppedOnTreeItem.CastTo<FOutlinerCategoryItem>();
246 Объявляет — TSharedPtr<FOutlinerCategoryItem> DropCategoryItem = CategoryDropOp->WeakItem.Pin();
247 Если (DropCategoryItem.IsValid())
249   Объявляет — const FString ThisCategoryName = DroppedOnItem->CategoryName;
250   Объявляет — const FString OtherCategoryName = DropCategoryItem->CategoryName;
252   Объявляет — UUAFRigVMAsset* ThisAsset = DroppedOnItem->WeakOwner.Get();
253   Объявляет — UUAFRigVMAsset* OtherAsset = DropCategoryItem->WeakOwner.Get();
255   Объявляет — const FText OtherCategoryText = FText::FromString(DropCategoryItem->GetDisplayString());
256   Объявляет — const FText ThisCategoryText = FText::FromString(DroppedOnItem->GetDisplayString());
258   Если (ThisAsset && ThisAsset == OtherAsset)
260     Объявляет — FString OtherCategoryParentPath = DropCategoryItem->CategoryPath;
261     Вызывает OtherCategoryParentPath.RemoveFromEnd(DropCategoryItem->CategoryName)
263     Объявляет — FString ThisCategoryParentPath = DroppedOnItem->CategoryPath;
264     Вызывает ThisCategoryParentPath.RemoveFromEnd(DroppedOnItem->CategoryName)
266     Объявляет — const FString NewCategoryName = ThisCategoryParentPath + DropCategoryItem->CategoryName;
268     Если (!DroppedOnItem->ParentCategoryName.IsEmpty() && OtherCategoryParentPath != ThisCategoryParentPath)
270       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MakeSubCategory", "Make {0} a sub-category of {1}"), OtherCategoryText, ThisCategoryText);
271       Объявляет — FScopedTransaction Transaction(FormattedMessage);
273       Вызывает ReorderCategoryItem(DropCategoryItem, StaticCastSharedRef<FOutlinerCategoryItem>(DroppedOnItem->AsShared()))
275       Вызывает DropCategoryItem->Rename(FText::FromString(NewCategoryName))
277     Иначе
279       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("ReorderCategory", "Reorder {0} before {1}"), OtherCategoryText, ThisCategoryText);
280       Объявляет — FScopedTransaction Transaction(FormattedMessage);
281       Вызывает ReorderCategoryItem(DropCategoryItem, StaticCastSharedRef<FOutlinerCategoryItem>(DroppedOnItem->AsShared()))
284     Возвращает true
286   Иначе
286     Если (ThisAsset && OtherAsset)
288       Объявляет — const FText ThisAssetText = FText::FromString(ThisAsset->GetName());
289       Объявляет — const FText FormattedMessage = FText::Format(LOCTEXT("MoveReorderCategory", "Move {0} to {1} and reorder before of {2}"), OtherCategoryText, ThisAssetText, ThisCategoryText);
291       Объявляет — FScopedTransaction Transaction(FormattedMessage);
293       Вызывает MoveCategoryToAsset(DropCategoryItem->CategoryPath, OtherAsset, ThisAsset)
294       Вызывает ReorderCategory(DropCategoryItem->CategoryPath, DroppedOnItem->CategoryPath, ThisAsset)
296       Возвращает true
300 Возвращает false
```

<a id="sym-339693"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CreateContextMenu

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 310 · function

```
TSharedPtr<SWidget> UE::UAF::Editor::FCommonOutlinerMode::CreateContextMenu()
```

AST · строки 310–348

```
312 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
314 Объявляет — UCommonOutlinerItemMenuContext* MenuContext = NewObject<UCommonOutlinerItemMenuContext>();
315 Записывает в MenuContext->WeakWorkspaceEditor значение WeakWorkspaceEditor
316 Записывает в MenuContext->WeakOutliner значение StaticCastSharedRef<SCommonOutliner>(SceneOutliner->AsShared())
317 Записывает в MenuContext->WeakCommandList значение CommandList
318 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = SceneOutliner->GetSelectedItems();
319 Перебор — for(const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
321   Если (const FOutlinerAssetItem* AssetItem = Item->CastTo<FOutlinerAssetItem>())
323     Объявляет — UUAFRigVMAsset* Asset = AssetItem->SoftAsset.Get();
324     Если (Asset == nullptr)
326       Переходит к следующей итерации — continue;
329     Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset);
330     Если (EditorData == nullptr)
332       Переходит к следующей итерации — continue;
335     Вызывает MenuContext->WeakEditorDatas.Add(EditorData)
339 Объявляет — FToolMenuContext Context;
340 Вызывает Context.AddObject(MenuContext)
341 Если (WeakWorkspaceEditor.IsValid())
343   Вызывает WeakWorkspaceEditor.Pin()->InitToolMenuContext(Context)
345 Вызывает InitToolMenuContext(Context)
346 Возвращает ToolMenus->GenerateWidget(ContextToolMenuName, Context)
```

<a id="sym-339694"></a>

## UE::UAF::Editor::FCommonOutlinerMode::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 350 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::BindCommands(const TSharedRef<FUICommandList> & OutCommandList)
```

AST · строки 350–465

```
352 Вызывает CommandList->MapAction( FOutlinerCommands::Get().SaveAsset, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::SaveAsset), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanSaveAsset), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::CanSaveAsset) )
360 Вызывает CommandList->MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::Rename), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanRename), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::CanRename) )
368 Вызывает CommandList->MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::Delete), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanDelete), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::CanDelete) )
376 Вызывает CommandList->MapAction( FGenericCommands::Get().Copy, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::Copy), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanCopy), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::CanCopy) )
384 Вызывает CommandList->MapAction( FGenericCommands::Get().Cut, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::Cut), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanCut), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::CanCut) )
392 Вызывает CommandList->MapAction( FGenericCommands::Get().Paste, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::Paste), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanPaste), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::CanPaste) )
400 Вызывает CommandList->MapAction( FGenericCommands::Get().Duplicate, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::Duplicate), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanDuplicate), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::CanDuplicate) )
408 Вызывает CommandList->MapAction( FOutlinerCommands::Get().FindReferences, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::FindReferences, ESearchScope::Global), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanFindReferences), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::IsFindReferencesVisible, ESearchScope::Global) )
416 Вызывает CommandList->MapAction( FOutlinerCommands::Get().FindReferencesInWorkspace, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::FindReferences, ESearchScope::Workspace), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanFindReferences), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::IsFindReferencesVisible, ESearchScope::Workspace) )
424 Вызывает CommandList->MapAction( FOutlinerCommands::Get().FindReferencesInAsset, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::FindReferences, ESearchScope::Asset), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanFindReferences), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::IsFindReferencesVisible, ESearchScope::Asset) )
432 Вызывает CommandList->MapAction( FOutlinerCommands::Get().MakeEntryPublic, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::SetEntryExportAccessSpecifiersOnSelection, EAnimNextExportAccessSpecifier::Public), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanModifyEntryExport), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::CanModifyEntryExport) )
440 Вызывает CommandList->MapAction( FOutlinerCommands::Get().MakeEntryPrivate, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::SetEntryExportAccessSpecifiersOnSelection, EAnimNextExportAccessSpecifier::Private), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanModifyEntryExport), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::CanModifyEntryExport) )
448 Вызывает CommandList->MapAction( FOutlinerCommands::Get().ExpandEntries, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::SetExpansionOnSelectedEntries, true), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanExpandEntries), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::CanExpandEntries) )
456 Вызывает CommandList->MapAction( FOutlinerCommands::Get().CollapseEntries, FExecuteAction::CreateRaw(this, &FCommonOutlinerMode::SetExpansionOnSelectedEntries, false), FCanExecuteAction::CreateRaw(this, &FCommonOutlinerMode::CanCollapseEntries), FIsActionChecked(), FIsActionButtonVisible::CreateRaw(this, &FCommonOutlinerMode::CanCollapseEntries) )
464 Вызывает RegisterToolMenus()
```

<a id="sym-339695"></a>

## UE::UAF::Editor::FCommonOutlinerMode::OnItemClicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 467 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::OnItemClicked(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 467–471

```
469 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
470 Вызывает HandleItemSelection(Selection)
```

<a id="sym-339696"></a>

## UE::UAF::Editor::FCommonOutlinerMode::OnItemSelectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 473 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

AST · строки 473–482

```
476 Если (TSharedPtr<UE::Workspace::IWorkspaceEditor> SharedWorkspaceEditor = WeakWorkspaceEditor.Pin())
478   Вызывает SharedWorkspaceEditor->SetGlobalSelection(SceneOutliner->AsShared(), UE::Workspace::FOnClearGlobalSelection::CreateRaw(this, &FCommonOutlinerMode::ResetOutlinerSelection))
481 Вызывает HandleItemSelection(Selection)
```

<a id="sym-339697"></a>

## UE::UAF::Editor::FCommonOutlinerMode::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 484 · function

```
FReply UE::UAF::Editor::FCommonOutlinerMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

AST · строки 484–492

```
486 Если (CommandList->ProcessCommandBindings(InKeyEvent))
488   Возвращает FReply::Handled()
491 Возвращает FReply::Unhandled()
```

<a id="sym-339698"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CreateDragDropOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 494 · function

```
TSharedPtr<FDragDropOperation> UE::UAF::Editor::FCommonOutlinerMode::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

AST · строки 494–522

```
497 Если (InTreeItems.Num() == 1)
499   Объявляет — const FSceneOutlinerTreeItemPtr& Item = InTreeItems[0];
500   Объявляет — const FDragDropOpConstructor* FuncPtr = ItemTypeToDragDropOpMap.Find(Item->GetType());
503   Если (!FuncPtr)
505     Перебор — for (const auto& Pair : ItemTypeToDragDropOpMap)
507       Если (Item->GetType().IsA(Pair.Key))
509         Записывает в FuncPtr значение &Pair.Value
514   Если (FuncPtr)
516     Возвращает (*FuncPtr)(Item->AsShared())
521 Возвращает nullptr
```

<a id="sym-339699"></a>

## UE::UAF::Editor::FCommonOutlinerMode::ParseDragDrop

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 524 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

AST · строки 524–539

```
526 Объявляет — TArray<FString> KeyArray;
527 Вызывает DragDropOperationTypeToParseFunc.GenerateKeyArray(KeyArray)
529 Перебор — for (const auto& Pair : DragDropOperationTypeToParseFunc)
531   Если (Operation.IsOfTypeImpl(Pair.Key))
533     Вызывает Pair.Value(OutPayload, Operation)
534     Возвращает true
538 Возвращает ISceneOutlinerMode::ParseDragDrop(OutPayload, Operation)
```

<a id="sym-339700"></a>

## UE::UAF::Editor::FCommonOutlinerMode::ValidateDrop

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 541 · function

```
FSceneOutlinerDragValidationInfo UE::UAF::Editor::FCommonOutlinerMode::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

AST · строки 541–562

```
543 Объявляет — FSceneOutlinerDragValidationInfo OutInfo = FSceneOutlinerDragValidationInfo::Invalid();
545 Если (Payload.DraggedItems.Num() == 1 && Payload.DraggedItems[0].IsValid() && DropTarget.IsValid())
547   Объявляет — const FString OpTypeString = Payload.SourceOperation.GetTypeIdString().GetData();
548   Объявляет — FDragDropOperation* DragDropOp = const_cast<FDragDropOperation*>(&Payload.SourceOperation);
551   Объявляет — const FDragDropOperator Id({ DropTarget.GetType(), Payload.DraggedItems[0].Pin()->GetType(), OpTypeString});
552   Если (const FDragDropOperator* Operator = DragDropOperators.FindByKey(Id))
554     Если (Operator->DragOverFunc(DropTarget, DragDropOp->AsShared(), OutInfo).IsEventHandled())
556       Возвращает OutInfo
561 Возвращает ISceneOutlinerMode::ValidateDrop(DropTarget, Payload)
```

<a id="sym-339701"></a>

## UE::UAF::Editor::FCommonOutlinerMode::OnDrop

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 564 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

AST · строки 564–579

```
566 Если (ValidationInfo.IsValid())
568   Если (Payload.DraggedItems.Num() == 1)
570     Объявляет — const FString OpTypeString = Payload.SourceOperation.GetTypeIdString().GetData();
572     Объявляет — const FDragDropOperator Id({ DropTarget.GetType(), Payload.DraggedItems[0].Pin()->GetType(), OpTypeString});
573     Если (const FDragDropOperator* Operator = DragDropOperators.FindByKey(Id))
575       Вызывает Operator->DragDropFunc(DropTarget, Payload.SourceOperation.AsShared())
```

<a id="sym-339702"></a>

## UE::UAF::Editor::FCommonOutlinerMode::OnDragOverItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 581 · function

```
FReply UE::UAF::Editor::FCommonOutlinerMode::OnDragOverItem(const FDragDropEvent & Event,const ISceneOutlinerTreeItem & Item) const
```

AST · строки 581–607

```
583 Объявляет — TSharedPtr<FDragDropOperation> DragDropOp = Event.GetOperation();
584 Если (DragDropOp.IsValid())
586   Объявляет — FSceneOutlinerDragDropPayload Payload;
587   Вызывает ParseDragDrop(Payload, *DragDropOp.Get())
589   Если (Payload.DraggedItems.Num() == 1 && Payload.DraggedItems[0].Pin() != Item.AsShared())
591     Объявляет — const FString OpTypeString = Payload.SourceOperation.GetTypeIdString().GetData();
592     Объявляет — FSceneOutlinerDragValidationInfo OutInfo = FSceneOutlinerDragValidationInfo::Invalid();
594     Объявляет — const FDragDropOperator Id({ Item.GetType(), Payload.DraggedItems[0].Pin()->GetType(), OpTypeString});
595     Если (const FDragDropOperator* Operator = DragDropOperators.FindByKey(Id))
597       Объявляет — const FReply Reply = Operator->DragOverFunc(Item, DragDropOp->AsShared(), OutInfo);
598       Если (Reply.IsEventHandled())
600         Возвращает Reply
606 Возвращает ISceneOutlinerMode::OnDragOverItem(Event, Item)
```

<a id="sym-339703"></a>

## UE::UAF::Editor::FCommonOutlinerMode::OnItemDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 609 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

AST · строки 609–634

```
611 Если (Item.IsValid())
613   Если (TSharedPtr<Workspace::IWorkspaceEditor> WorkspaceEditor = WeakWorkspaceEditor.Pin())
615     Если (FOutlinerAssetItem* AssetItem = Item->CastTo<FOutlinerAssetItem>())
617       Если (UUAFRigVMAsset* Asset = AssetItem->WeakOwner.Get())
619         Объявляет — const Workspace::FWorkspaceDocument& Document = WorkspaceEditor->GetFocusedWorkspaceDocument();
620         Объявляет — const FWorkspaceOutlinerItemExport RelativeAssetExport = Document.Export.GetRelativeAssetExport(Asset);
621         Объявляет — const FWorkspaceOutlinerItemExport AssetExport = UncookedOnly::FUtils::MakeAssetReferenceExport(Asset, RelativeAssetExport);
623         Если (AssetExport.GetFirstAssetPath().IsValid() && RelativeAssetExport != AssetExport)
625           Вызывает WorkspaceEditor->OpenExports({AssetExport})
626           Завершает вызов без значения
633 Вызывает ISceneOutlinerMode::OnItemDoubleClick(Item)
```

<a id="sym-339704"></a>

## UE::UAF::Editor::FCommonOutlinerMode::SetEntryExportAccessSpecifiersOnSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 636 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::SetEntryExportAccessSpecifiersOnSelection(EAnimNextExportAccessSpecifier AnimNextExportAccessSpecifier) const
```

AST · строки 636–668

```
638 Если (!SceneOutliner)
640   Завершает вызов без значения
643 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
644 Если (Selection.Num() > 0)
646   Объявляет — TArray<UUAFRigVMAsset*> ObjectsToCompile;
647   Объявляет — TArray<IUAFRigVMExportInterface*> ExportsToChange;
648   Вызывает Selection.ForEachItem<FOutlinerEntryItem>([&ObjectsToCompile](const FOutlinerEntryItem& SelectedItem) { if (UUAFRigVMAsset* OuterAsset = SelectedItem.WeakOwner.Get()) { if (OuterAsset->GetClass() && OuterAsset->GetClass() != UUAFSharedVariables::StaticClass()) { ObjectsToCompile.AddUnique(OuterAsset); } } })
659   Объявляет — UncookedOnly::FCompilationScope CompileScope(LOCTEXT("ModifiedAssets_SetAccessSpecifierOnSelection", "Set Access Specifier on Selection"), ObjectsToCompile);
661   Объявляет — FScopedTransaction Transaction(LOCTEXT("SetAccessSpecifierSelectionTransaction", "Set Access Specifier on Selection"));
663   Вызывает Selection.ForEachItem<FOutlinerEntryItem>([AnimNextExportAccessSpecifier](const FOutlinerEntryItem& SelectedItem) { SelectedItem.SetAccessSpecifier(AnimNextExportAccessSpecifier); })
```

<a id="sym-339705"></a>

## UE::UAF::Editor::FCommonOutlinerMode::SetEntryExportAccessSpecifiersOnSelection::__anon643947cf0902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 649 · function

```
UE::UAF::Editor::FCommonOutlinerMode::SetEntryExportAccessSpecifiersOnSelection::__anon643947cf0902(const FOutlinerEntryItem& SelectedItem)
```

Лямбда AST · строки 649–657

```
648 Захват лямбды — [&ObjectsToCompile]
650 Если (UUAFRigVMAsset* OuterAsset = SelectedItem.WeakOwner.Get())
652   Если (OuterAsset->GetClass() && OuterAsset->GetClass() != UUAFSharedVariables::StaticClass())
654     Вызывает ObjectsToCompile.AddUnique(OuterAsset)
```

<a id="sym-339706"></a>

## UE::UAF::Editor::FCommonOutlinerMode::SetEntryExportAccessSpecifiersOnSelection::__anon643947cf0a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 664 · function

```
UE::UAF::Editor::FCommonOutlinerMode::SetEntryExportAccessSpecifiersOnSelection::__anon643947cf0a02(const FOutlinerEntryItem& SelectedItem)
```

Лямбда AST · строки 664–666

```
663 Захват лямбды — [AnimNextExportAccessSpecifier]
665 Вызывает SelectedItem.SetAccessSpecifier(AnimNextExportAccessSpecifier)
```

<a id="sym-339707"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanModifyEntryExport

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 670 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanModifyEntryExport() const
```

AST · строки 670–685

```
672 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
673 Если (Selection.Num())
675   Объявляет — bool bCanModify = false;
676   Вызывает Selection.ForEachItem<FOutlinerEntryItem>([&bCanModify](const FOutlinerEntryItem& EntryItem) { bCanModify |= EntryItem.CanSetAccessSpecifier(); })
681   Возвращает bCanModify
684 Возвращает false
```

<a id="sym-339708"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanModifyEntryExport::__anon643947cf0b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 677 · function

```
UE::UAF::Editor::FCommonOutlinerMode::CanModifyEntryExport::__anon643947cf0b02(const FOutlinerEntryItem& EntryItem)
```

Лямбда AST · строки 677–679

```
676 Захват лямбды — [&bCanModify]
678 Обновляет bCanModify операцией |= с EntryItem.CanSetAccessSpecifier()
```

<a id="sym-339709"></a>

## UE::UAF::Editor::FCommonOutlinerMode::SetExpansionOnSelectedEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 688 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::SetExpansionOnSelectedEntries(bool bExpand) const
```

AST · строки 688–704

```
690 Если (SceneOutliner)
692   Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
693   Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : Selection.SelectedItems)
695     Если (const TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
697       Если (ItemPtr->IsA<FOutlinerCategoryItem>() || ItemPtr->IsA<FOutlinerAssetItem>())
699         Вызывает SceneOutliner->SetItemExpansion(ItemPtr, bExpand)
```

<a id="sym-339710"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanExpandEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 706 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanExpandEntries() const
```

AST · строки 706–725

```
708 Если (SceneOutliner)
710   Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
711   Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : Selection.SelectedItems)
713     Если (const TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
715       Если ((ItemPtr->IsA<FOutlinerCategoryItem>() || ItemPtr->IsA<FOutlinerAssetItem>()) && !SceneOutliner->IsItemExpanded(ItemPtr))
718         Возвращает true
724 Возвращает false
```

<a id="sym-339711"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanCollapseEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 727 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanCollapseEntries() const
```

AST · строки 727–746

```
729 Если (SceneOutliner)
731   Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
732   Перебор — for (const TWeakPtr<ISceneOutlinerTreeItem>& Item : Selection.SelectedItems)
734     Если (const TSharedPtr<ISceneOutlinerTreeItem> ItemPtr = Item.Pin())
736       Если ((ItemPtr->IsA<FOutlinerCategoryItem>() || ItemPtr->IsA<FOutlinerAssetItem>()) && SceneOutliner->IsItemExpanded(ItemPtr))
739         Возвращает true
745 Возвращает false
```

<a id="sym-339712"></a>

## UE::UAF::Editor::FCommonOutlinerMode::GetOutliner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 748 · function

```
SCommonOutliner * UE::UAF::Editor::FCommonOutlinerMode::GetOutliner() const
```

AST · строки 748–751

```
750 Возвращает static_cast<SCommonOutliner*>(SceneOutliner)
```

<a id="sym-339713"></a>

## UE::UAF::Editor::FCommonOutlinerMode::SetHighlightedItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 753 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::SetHighlightedItem(FSceneOutlinerTreeItemID InID) const
```

AST · строки 753–763

```
755 Если (SCommonOutliner* Outliner = static_cast<SCommonOutliner*>(SceneOutliner))
757   Если (FSceneOutlinerTreeItemPtr ItemPtr = Outliner->GetTreeItem(InID))
759     Вызывает Outliner->FrameItem(InID)
760     Вызывает Outliner->SetHighlightedItem(ItemPtr)
```

<a id="sym-339714"></a>

## UE::UAF::Editor::FCommonOutlinerMode::ClearHighlightedItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 765 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::ClearHighlightedItem(FSceneOutlinerTreeItemID InID) const
```

AST · строки 765–774

```
767 Если (SCommonOutliner* Outliner = static_cast<SCommonOutliner*>(SceneOutliner))
769   Если (FSceneOutlinerTreeItemPtr ItemPtr = Outliner->GetTreeItem(InID))
771     Вызывает Outliner->ClearHighlightedItem(ItemPtr)
```

<a id="sym-339715"></a>

## UE::UAF::Editor::FCommonOutlinerMode::InitToolMenuContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 776 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::InitToolMenuContext(FToolMenuContext & InOutContext) const
```

AST · строки 776–804

```
778 Объявляет — UCommonOutlinerItemMenuContext* MenuContext = NewObject<UCommonOutlinerItemMenuContext>();
779 Записывает в MenuContext->WeakWorkspaceEditor значение WeakWorkspaceEditor
780 Записывает в MenuContext->WeakOutliner значение StaticCastSharedRef<SCommonOutliner>(SceneOutliner->AsShared())
781 Записывает в MenuContext->WeakCommandList значение CommandList
782 Объявляет — TArray<FSceneOutlinerTreeItemPtr> SelectedItems = SceneOutliner->GetSelectedItems();
783 Перебор — for(const FSceneOutlinerTreeItemPtr& Item : SelectedItems)
785   Если (const FOutlinerAssetItem* AssetItem = Item->CastTo<FOutlinerAssetItem>())
787     Объявляет — UUAFRigVMAsset* Asset = AssetItem->SoftAsset.Get();
788     Если (Asset == nullptr)
790       Переходит к следующей итерации — continue;
793     Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset);
794     Если (EditorData == nullptr)
796       Переходит к следующей итерации — continue;
799     Вызывает MenuContext->WeakEditorDatas.Add(EditorData)
803 Вызывает InOutContext.AddObject(MenuContext)
```

<a id="sym-339716"></a>

## UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 806 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus()
```

AST · строки 806–942

```
808 Объявляет — UToolMenus* ToolMenus = UToolMenus::Get();
809 Если (!ToolMenus->IsMenuRegistered(ContextToolMenuName))
811   Объявляет — FToolMenuOwnerScoped ToolMenuOwnerScope(this);
812   Если (UToolMenu* Menu = ToolMenus->RegisterMenu(ContextToolMenuName))
814     Вызывает Menu->AddDynamicSection("AssetDynamic", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const UAssetEditorToolkitMenuContext* EditorContext = InMenu->FindContext<UAssetEditorToolkitMenuContext>(); const UCommonOutlinerItemMenuContext* MenuContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>(); if(EditorContext == nullptr || MenuContext == nullptr) { return; } auto AddCommandlistMenuEntry = [MenuContext](auto& Section, auto& Command, auto... Parameters) { if (TSharedPtr<FUICommandList> SharedCommandList = MenuContext->WeakCommandList.Pin()) { if (SharedCommandList->GetVisibility(Command.ToSharedRef()) == EVisibility::Visible) { Section.AddMenuEntryWithCommandList(Command, SharedCommandList, Parameters...); } } }; FToolMenuSection& AssetSection = InMenu->AddSection(ContextToolAssetSectionName, LOCTEXT("AssetSectionLabel", "Asset")); { AddCommandlistMenuEntry(AssetSection, FOutlinerCommands::Get().SaveAsset, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveAsset")); AddCommandlistMenuEntry(AssetSection, FGenericCommands::Get().Paste); } /** Entry specific actions */ FToolMenuSection& EntriesSection = InMenu->AddSection(ContextToolEntrySectionName, LOCTEXT("EntriesSectionLabel", "Entries")); { EntriesSection.AddMenuEntryWithCommandList(FGenericCommands::Get().Rename, MenuContext->WeakCommandList.Pin()); EntriesSection.AddMenuEntryWithCommandList(FGenericCommands::Get().Delete, MenuContext->WeakCommandList.Pin()); EntriesSection.AddMenuEntryWithCommandList(FGenericCommands::Get().Duplicate, MenuContext->WeakCommandList.Pin()); EntriesSection.AddMenuEntryWithCommandList(FGenericCommands::Get().Copy, MenuContext->WeakCommandList.Pin()); EntriesSection.AddMenuEntryWithCommandList(FGenericCommands::Get().Cut, MenuContext->WeakCommandList.Pin()); EntriesSection.AddMenuEntryWithCommandList(FOutlinerCommands::Get().ExpandEntries, MenuContext->WeakCommandList.Pin()); EntriesSection.AddMenuEntryWithCommandList(FOutlinerCommands::Get().CollapseEntries, MenuContext->WeakCommandList.Pin()); EntriesSection.AddSubMenu("FindReferencesMenu", LOCTEXT("FindReferencesMenuLabel", "Find References..."), LOCTEXT("FindReferencesMenuToolTip", "Find references to selected variables by different means."), FNewToolMenuDelegate::CreateLambda( [MenuContext](UToolMenu* InSubmenu) { InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntryWithCommandList(FOutlinerCommands::Get().FindReferences, MenuContext->WeakCommandList.Pin(), TAttribute<FText>(), TAttribute<FText>(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Global))); InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntryWithCommandList(FOutlinerCommands::Get().FindReferencesInWorkspace, MenuContext->WeakCommandList.Pin(), TAttribute<FText>(), TAttribute<FText>(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Workspace))); InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntryWithCommandList(FOutlinerCommands::Get().FindReferencesInAsset, MenuContext->WeakCommandList.Pin(), TAttribute<FText>(), TAttribute<FText>(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Asset))); }), FUIAction(FExecuteAction(), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([MenuContext]() -> bool { if (TSharedPtr<SSceneOutliner> SharedOutliner = MenuContext->WeakOutliner.Pin()) { if (const FCommonOutlinerMode* Mode = static_cast<const FCommonOutlinerMode*>(SharedOutliner->GetMode())) { return Mode->CanFindReferences(); } } return false; })), EUserInterfaceActionType::Button, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Search")) ); if (TSharedPtr<SSceneOutliner> SharedOutliner = MenuContext->WeakOutliner.Pin()) { TArray<FOutlinerEntryItem*> EntryItems; SharedOutliner->GetSelection().Get(EntryItems); // Check which export access related context menu entries we need to populate if (EntryItems.Num() > 0) { bool bHasPublicVariables = false; bool bHasPrivateVariables = false; for (const FOutlinerEntryItem* EntryItem : EntryItems) { if (EntryItem->GetAccessSpecifier() == EAnimNextExportAccessSpecifier::Public) { bHasPublicVariables = true; } else if (EntryItem->GetAccessSpecifier() == EAnimNextExportAccessSpecifier::Private) { bHasPrivateVariables = true; } if (bHasPrivateVariables && bHasPublicVariables) { break; } } if (bHasPrivateVariables) { EntriesSection.AddMenuEntryWithCommandList(FOutlinerCommands::Get().MakeEntryPublic, MenuContext->WeakCommandList.Pin(), LOCTEXT("MakePublicMenuLabel", "Expose as Public"), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Level.VisibleIcon16x")); } if (bHasPublicVariables) { EntriesSection.AddMenuEntryWithCommandList(FOutlinerCommands::Get().MakeEntryPrivate, MenuContext->WeakCommandList.Pin(), LOCTEXT("MakePrivateMenuLabel", "Make Private"), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Level.NotVisibleHighlightIcon16x")); } } } } if (TSharedPtr<SSceneOutliner> Outliner = MenuContext->WeakOutliner.Pin()) { Outliner->AddSourceControlMenuOptions(InMenu); } }))
930   Если (UToolMenu* Menu = ToolMenus->RegisterMenu(AddEntryContextMenuName))
932     Вызывает Menu->AddDynamicSection("AssetDynamic", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { const UCommonOutlinerItemMenuContext* MenuContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>(); if(MenuContext == nullptr) { return; } }))
```

<a id="sym-339717"></a>

## UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus::__anon643947cf0c02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 815 · function

```
UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus::__anon643947cf0c02(UToolMenu* InMenu)
```

Лямбда AST · строки 815–927

```
814 Захват лямбды — []
816 Объявляет — const UAssetEditorToolkitMenuContext* EditorContext = InMenu->FindContext<UAssetEditorToolkitMenuContext>();
817 Объявляет — const UCommonOutlinerItemMenuContext* MenuContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>();
818 Если (EditorContext == nullptr || MenuContext == nullptr)
820   Завершает вызов без значения
823 Объявляет — auto AddCommandlistMenuEntry = [MenuContext](auto& Section, auto& Command, auto... Parameters) { if (TSharedPtr<FUICommandList> SharedCommandList = MenuContext->WeakCommandList.Pin()) { if (SharedCommandList->GetVisibility(Command.ToSharedRef()) == EVisibility::Visible) { Section.AddMenuEntryWithCommandList(Command, SharedCommandList, Parameters...); } } };
834 Объявляет — FToolMenuSection& AssetSection = InMenu->AddSection(ContextToolAssetSectionName, LOCTEXT("AssetSectionLabel", "Asset"));
836 Вызывает AddCommandlistMenuEntry(AssetSection, FOutlinerCommands::Get().SaveAsset, TAttribute<FText>(), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "AssetEditor.SaveAsset"))
837 Вызывает AddCommandlistMenuEntry(AssetSection, FGenericCommands::Get().Paste)
841 Объявляет — FToolMenuSection& EntriesSection = InMenu->AddSection(ContextToolEntrySectionName, LOCTEXT("EntriesSectionLabel", "Entries"));
843 Вызывает EntriesSection.AddMenuEntryWithCommandList(FGenericCommands::Get().Rename, MenuContext->WeakCommandList.Pin())
844 Вызывает EntriesSection.AddMenuEntryWithCommandList(FGenericCommands::Get().Delete, MenuContext->WeakCommandList.Pin())
845 Вызывает EntriesSection.AddMenuEntryWithCommandList(FGenericCommands::Get().Duplicate, MenuContext->WeakCommandList.Pin())
847 Вызывает EntriesSection.AddMenuEntryWithCommandList(FGenericCommands::Get().Copy, MenuContext->WeakCommandList.Pin())
848 Вызывает EntriesSection.AddMenuEntryWithCommandList(FGenericCommands::Get().Cut, MenuContext->WeakCommandList.Pin())
850 Вызывает EntriesSection.AddMenuEntryWithCommandList(FOutlinerCommands::Get().ExpandEntries, MenuContext->WeakCommandList.Pin())
851 Вызывает EntriesSection.AddMenuEntryWithCommandList(FOutlinerCommands::Get().CollapseEntries, MenuContext->WeakCommandList.Pin())
853 Вызывает EntriesSection.AddSubMenu("FindReferencesMenu", LOCTEXT("FindReferencesMenuLabel", "Find References..."), LOCTEXT("FindReferencesMenuToolTip", "Find references to selected variables by different means."), FNewToolMenuDelegate::CreateLambda( [MenuContext](UToolMenu* InSubmenu) { InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntryWithCommandList(FOutlinerCommands::Get().FindReferences, MenuContext->WeakCommandList.Pin(), TAttribute<FText>(), TAttribute<FText>(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Global))); InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntryWithCommandList(FOutlinerCommands::Get().FindReferencesInWorkspace, MenuContext->WeakCommandList.Pin(), TAttribute<FText>(), TAttribute<FText>(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Workspace))); InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntryWithCommandList(FOutlinerCommands::Get().FindReferencesInAsset, MenuContext->WeakCommandList.Pin(), TAttribute<FText>(), TAttribute<FText>(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Asset))); }), FUIAction(FExecuteAction(), FCanExecuteAction(), FGetActionCheckState(), FIsActionButtonVisible::CreateLambda([MenuContext]() -> bool { if (TSharedPtr<SSceneOutliner> SharedOutliner = MenuContext->WeakOutliner.Pin()) { if (const FCommonOutlinerMode* Mode = static_cast<const FCommonOutlinerMode*>(SharedOutliner->GetMode())) { return Mode->CanFindReferences(); } } return false; })), EUserInterfaceActionType::Button, false, FSlateIcon(FAppStyle::GetAppStyleSetName(), TEXT("Icons.Search")) )
882 Если (TSharedPtr<SSceneOutliner> SharedOutliner = MenuContext->WeakOutliner.Pin())
884   Объявляет — TArray<FOutlinerEntryItem*> EntryItems;
885   Вызывает SharedOutliner->GetSelection().Get(EntryItems)
888   Если (EntryItems.Num() > 0)
890     Объявляет — bool bHasPublicVariables = false;
891     Объявляет — bool bHasPrivateVariables = false;
892     Перебор — for (const FOutlinerEntryItem* EntryItem : EntryItems)
894       Если (EntryItem->GetAccessSpecifier() == EAnimNextExportAccessSpecifier::Public)
896         Записывает в bHasPublicVariables значение true
898       Иначе
898         Если (EntryItem->GetAccessSpecifier() == EAnimNextExportAccessSpecifier::Private)
900           Записывает в bHasPrivateVariables значение true
903       Если (bHasPrivateVariables && bHasPublicVariables)
905         Выходит из ближайшего цикла или switch — break;
909     Если (bHasPrivateVariables)
911       Вызывает EntriesSection.AddMenuEntryWithCommandList(FOutlinerCommands::Get().MakeEntryPublic, MenuContext->WeakCommandList.Pin(), LOCTEXT("MakePublicMenuLabel", "Expose as Public"), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Level.VisibleIcon16x"))
914     Если (bHasPublicVariables)
916       Вызывает EntriesSection.AddMenuEntryWithCommandList(FOutlinerCommands::Get().MakeEntryPrivate, MenuContext->WeakCommandList.Pin(), LOCTEXT("MakePrivateMenuLabel", "Make Private"), TAttribute<FText>(), FSlateIcon(FAppStyle::Get().GetStyleSetName(), "Level.NotVisibleHighlightIcon16x"))
922 Если (TSharedPtr<SSceneOutliner> Outliner = MenuContext->WeakOutliner.Pin())
924   Вызывает Outliner->AddSourceControlMenuOptions(InMenu)
```

<a id="sym-339718"></a>

## UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus::__anon643947cf0c02::__anon643947cf0d02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 824 · function

```
UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus::__anon643947cf0c02::__anon643947cf0d02(auto& Section, auto& Command, auto... Parameters)
```

Лямбда AST · строки 824–832

```
823 Захват лямбды — [MenuContext]
825 Если (TSharedPtr<FUICommandList> SharedCommandList = MenuContext->WeakCommandList.Pin())
827   Если (SharedCommandList->GetVisibility(Command.ToSharedRef()) == EVisibility::Visible)
829     Вызывает Section.AddMenuEntryWithCommandList(Command, SharedCommandList, Parameters...)
```

<a id="sym-339719"></a>

## UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus::__anon643947cf0c02::__anon643947cf0e02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 856 · function

```
UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus::__anon643947cf0c02::__anon643947cf0e02(UToolMenu* InSubmenu)
```

Лямбда AST · строки 856–864

```
855 Захват лямбды — [MenuContext]
857 Вызывает InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntryWithCommandList(FOutlinerCommands::Get().FindReferences, MenuContext->WeakCommandList.Pin(), TAttribute<FText>(), TAttribute<FText>(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Global)))
859 Вызывает InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntryWithCommandList(FOutlinerCommands::Get().FindReferencesInWorkspace, MenuContext->WeakCommandList.Pin(), TAttribute<FText>(), TAttribute<FText>(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Workspace)))
862 Вызывает InSubmenu->AddMenuEntry(NAME_None, FToolMenuEntry::InitMenuEntryWithCommandList(FOutlinerCommands::Get().FindReferencesInAsset, MenuContext->WeakCommandList.Pin(), TAttribute<FText>(), TAttribute<FText>(), UAnimNextAssetFindReplaceVariables::GetIconFromSearchScope(ESearchScope::Asset)))
```

<a id="sym-339720"></a>

## UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus::__anon643947cf0c02::__anon643947cf0f02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 866 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus::__anon643947cf0c02::__anon643947cf0f02()
```

Лямбда AST · строки 866–876

```
865 Захват лямбды — [MenuContext]
867 Если (TSharedPtr<SSceneOutliner> SharedOutliner = MenuContext->WeakOutliner.Pin())
869   Если (const FCommonOutlinerMode* Mode = static_cast<const FCommonOutlinerMode*>(SharedOutliner->GetMode()))
871     Возвращает Mode->CanFindReferences()
875 Возвращает false
```

<a id="sym-339721"></a>

## UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus::__anon643947cf1002

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 933 · function

```
UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus::__anon643947cf1002(UToolMenu* InMenu)
```

Лямбда AST · строки 933–939

```
932 Захват лямбды — []
934 Объявляет — const UCommonOutlinerItemMenuContext* MenuContext = InMenu->FindContext<UCommonOutlinerItemMenuContext>();
935 Если (MenuContext == nullptr)
937   Завершает вызов без значения
```

<a id="sym-339722"></a>

## UE::UAF::Editor::FCommonOutlinerMode::SaveAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 944 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::SaveAsset() const
```

AST · строки 944–954

```
946 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
947 Вызывает Selection.ForEachItem<FOutlinerAssetItem>([](const FOutlinerAssetItem& AssetItem) { if (const UUAFRigVMAsset* Asset = AssetItem.SoftAsset.Get()) { FEditorFileUtils::PromptForCheckoutAndSave({Asset->GetPackage()}, false, /*bPromptToSave=*/ false); } })
```

<a id="sym-339723"></a>

## UE::UAF::Editor::FCommonOutlinerMode::SaveAsset::__anon643947cf1102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 948 · function

```
UE::UAF::Editor::FCommonOutlinerMode::SaveAsset::__anon643947cf1102(const FOutlinerAssetItem& AssetItem)
```

Лямбда AST · строки 948–953

```
947 Захват лямбды — []
949 Если (const UUAFRigVMAsset* Asset = AssetItem.SoftAsset.Get())
951   Вызывает FEditorFileUtils::PromptForCheckoutAndSave({Asset->GetPackage()}, false, /*bPromptToSave=*/ false)
```

<a id="sym-339724"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanSaveAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 956 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanSaveAsset() const
```

AST · строки 956–974

```
958 Объявляет — const FSceneOutlinerItemSelection& Selection = SceneOutliner->GetSelection();
959 Возвращает Selection.SelectedItems.ContainsByPredicate([](const TWeakPtr<ISceneOutlinerTreeItem>& WeakItem) { if (WeakItem.IsValid()) { if (const FOutlinerAssetItem* AssetItem = WeakItem.Pin()->CastTo<FOutlinerAssetItem>()) { if (const UUAFRigVMAsset* Asset = AssetItem->SoftAsset.Get()) { return Asset->GetPackage()->IsDirty(); } } } return false; })
```

<a id="sym-339725"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanSaveAsset::__anon643947cf1202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 960 · function

```
UE::UAF::Editor::FCommonOutlinerMode::CanSaveAsset::__anon643947cf1202(const TWeakPtr<ISceneOutlinerTreeItem>& WeakItem)
```

Лямбда AST · строки 960–973

```
959 Захват лямбды — []
961 Если (WeakItem.IsValid())
963   Если (const FOutlinerAssetItem* AssetItem = WeakItem.Pin()->CastTo<FOutlinerAssetItem>())
965     Если (const UUAFRigVMAsset* Asset = AssetItem->SoftAsset.Get())
967       Возвращает Asset->GetPackage()->IsDirty()
972 Возвращает false
```

<a id="sym-339726"></a>

## UE::UAF::Editor::FCommonOutlinerMode::GetAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 976 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::GetAssets(TArray<TSoftObjectPtr<UUAFRigVMAsset>> & OutAssets) const
```

AST · строки 976–979

```
978 Вызывает OutAssets.Append(static_cast<SCommonOutliner*>(SceneOutliner)->Assets)
```

<a id="sym-339727"></a>

## UE::UAF::Editor::FCommonOutlinerMode::ResetOutlinerSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 981 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::ResetOutlinerSelection() const
```

Передаёт управление SceneOutliner->ClearSelection без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 981–984

```
983 Вызывает SceneOutliner->ClearSelection()
```

<a id="sym-339728"></a>

## UE::UAF::Editor::FCommonOutlinerMode::GetTypeSortPriority

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.cpp, строка 986 · function

```
int32 UE::UAF::Editor::FCommonOutlinerMode::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

AST · строки 986–990

```
988 Объявляет — const FOutlinerItem* OutlinerItem = static_cast<const FOutlinerItem*>(&Item);
989 Возвращает OutlinerItem->SortValue
```

<a id="sym-339729"></a>

## UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 27 · prototype

```
UE::UAF::Editor::FCommonOutlinerMode::FCommonOutlinerMode(SSceneOutliner * InOutliner,const TSharedRef<UE::Workspace::IWorkspaceEditor> & InWorkspaceEditor)
```

[Разбор связанной реализации](symbols-0340.md#sym-339684)

<a id="sym-339730"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CreateContextMenu

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 30 · prototype

```
TSharedPtr<SWidget> UE::UAF::Editor::FCommonOutlinerMode::CreateContextMenu()
```

[Разбор связанной реализации](symbols-0340.md#sym-339693)

Комментарий исходника

```
Begin ISceneOutlinerMode overrides
```

<a id="sym-339731"></a>

## UE::UAF::Editor::FCommonOutlinerMode::BindCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 31 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::BindCommands(const TSharedRef<FUICommandList> & OutCommandList)
```

[Разбор связанной реализации](symbols-0340.md#sym-339694)

<a id="sym-339732"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanRename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 32 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanRename() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-339733"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanDelete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 33 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanDelete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 33–33

```
33 Возвращает false
```

<a id="sym-339734"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanCopy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 34 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanCopy() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 34–34

```
34 Возвращает false
```

<a id="sym-339735"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanCut

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 35 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanCut() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 35–35

```
35 Возвращает false
```

<a id="sym-339736"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanPaste

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 36 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanPaste() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 36–36

```
36 Возвращает false
```

<a id="sym-339737"></a>

## UE::UAF::Editor::FCommonOutlinerMode::OnItemClicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 37 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::OnItemClicked(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0340.md#sym-339695)

<a id="sym-339738"></a>

## UE::UAF::Editor::FCommonOutlinerMode::OnItemSelectionChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 38 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::OnItemSelectionChanged(FSceneOutlinerTreeItemPtr Item,ESelectInfo::Type SelectionType,const FSceneOutlinerItemSelection & Selection)
```

[Разбор связанной реализации](symbols-0340.md#sym-339696)

<a id="sym-339739"></a>

## UE::UAF::Editor::FCommonOutlinerMode::OnKeyDown

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 39 · prototype

```
FReply UE::UAF::Editor::FCommonOutlinerMode::OnKeyDown(const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0340.md#sym-339697)

<a id="sym-339740"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanCustomizeToolbar

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 40 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanCustomizeToolbar() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-339741"></a>

## UE::UAF::Editor::FCommonOutlinerMode::GetSelectionMode

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 41 · function

```
ESelectionMode::Type UE::UAF::Editor::FCommonOutlinerMode::GetSelectionMode() const
```

AST · строки 41–41

```
41 Возвращает ESelectionMode::Multi
```

<a id="sym-339742"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanSupportDragAndDrop

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 42 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanSupportDragAndDrop() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-339743"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CreateDragDropOperation

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 43 · prototype

```
TSharedPtr<FDragDropOperation> UE::UAF::Editor::FCommonOutlinerMode::CreateDragDropOperation(const FPointerEvent & MouseEvent,const TArray<FSceneOutlinerTreeItemPtr> & InTreeItems) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339698)

<a id="sym-339744"></a>

## UE::UAF::Editor::FCommonOutlinerMode::ParseDragDrop

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 44 · prototype

```
bool UE::UAF::Editor::FCommonOutlinerMode::ParseDragDrop(FSceneOutlinerDragDropPayload & OutPayload,const FDragDropOperation & Operation) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339699)

<a id="sym-339745"></a>

## UE::UAF::Editor::FCommonOutlinerMode::ValidateDrop

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 45 · prototype

```
FSceneOutlinerDragValidationInfo UE::UAF::Editor::FCommonOutlinerMode::ValidateDrop(const ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339700)

<a id="sym-339746"></a>

## UE::UAF::Editor::FCommonOutlinerMode::OnDrop

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 46 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::OnDrop(ISceneOutlinerTreeItem & DropTarget,const FSceneOutlinerDragDropPayload & Payload,const FSceneOutlinerDragValidationInfo & ValidationInfo) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339701)

<a id="sym-339747"></a>

## UE::UAF::Editor::FCommonOutlinerMode::OnDragOverItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 47 · prototype

```
FReply UE::UAF::Editor::FCommonOutlinerMode::OnDragOverItem(const FDragDropEvent & Event,const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339702)

<a id="sym-339748"></a>

## UE::UAF::Editor::FCommonOutlinerMode::OnItemDoubleClick

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 48 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::OnItemDoubleClick(FSceneOutlinerTreeItemPtr Item)
```

[Разбор связанной реализации](symbols-0340.md#sym-339703)

<a id="sym-339749"></a>

## UE::UAF::Editor::FCommonOutlinerMode::GetTypeSortPriority

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 49 · prototype

```
int32 UE::UAF::Editor::FCommonOutlinerMode::GetTypeSortPriority(const ISceneOutlinerTreeItem & Item) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339728)

<a id="sym-339750"></a>

## UE::UAF::Editor::FCommonOutlinerMode::InitToolMenuContext

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 52 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::InitToolMenuContext(FToolMenuContext & InOutContext) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339715)

<a id="sym-339751"></a>

## UE::UAF::Editor::FCommonOutlinerMode::SetHighlightedItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 54 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::SetHighlightedItem(FSceneOutlinerTreeItemID InID) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339713)

<a id="sym-339752"></a>

## UE::UAF::Editor::FCommonOutlinerMode::ClearHighlightedItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 55 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::ClearHighlightedItem(FSceneOutlinerTreeItemID InID) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339714)

<a id="sym-339753"></a>

## UE::UAF::Editor::FCommonOutlinerMode::SaveAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 57 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::SaveAsset() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339722)

<a id="sym-339754"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanSaveAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 58 · prototype

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanSaveAsset() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339724)

<a id="sym-339755"></a>

## UE::UAF::Editor::FCommonOutlinerMode::GetAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 59 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::GetAssets(TArray<TSoftObjectPtr<UUAFRigVMAsset>> & OutAssets) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339726)

<a id="sym-339756"></a>

## UE::UAF::Editor::FCommonOutlinerMode::GetOutliner

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 60 · prototype

```
SCommonOutliner * UE::UAF::Editor::FCommonOutlinerMode::GetOutliner() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339712)

<a id="sym-339757"></a>

## UE::UAF::Editor::FCommonOutlinerMode::HandleItemSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 62 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::HandleItemSelection(const FSceneOutlinerItemSelection & Selection) const
```

Границы Ctags · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-339758"></a>

## UE::UAF::Editor::FCommonOutlinerMode::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 63 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::Rename() const
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-339759"></a>

## UE::UAF::Editor::FCommonOutlinerMode::Delete

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 64 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::Delete() const
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-339760"></a>

## UE::UAF::Editor::FCommonOutlinerMode::Copy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 65 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::Copy() const
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-339761"></a>

## UE::UAF::Editor::FCommonOutlinerMode::Cut

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 66 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::Cut() const
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-339762"></a>

## UE::UAF::Editor::FCommonOutlinerMode::Paste

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 67 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::Paste() const
```

AST · строки 67–67

```
67 Пустое тело функции.
```

<a id="sym-339763"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanDuplicate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 68 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanDuplicate() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 68–68

```
68 Возвращает false
```

<a id="sym-339764"></a>

## UE::UAF::Editor::FCommonOutlinerMode::Duplicate

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 69 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::Duplicate() const
```

AST · строки 69–69

```
69 Пустое тело функции.
```

<a id="sym-339765"></a>

## UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 70 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::RegisterToolMenus()
```

[Разбор связанной реализации](symbols-0340.md#sym-339716)

<a id="sym-339766"></a>

## UE::UAF::Editor::FCommonOutlinerMode::AddCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 71 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::AddCategory(TWeakObjectPtr<UUAFRigVMAssetEditorData> InWeakEditorData) const
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-339767"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanAddCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 72 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanAddCategory(TWeakObjectPtr<UUAFRigVMAssetEditorData> InWeakEditorData) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 72–72

```
72 Возвращает true
```

<a id="sym-339768"></a>

## UE::UAF::Editor::FCommonOutlinerMode::ReorderEntryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 73 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::ReorderEntryItem(TSharedPtr<FOutlinerEntryItem> EntryItem,TSharedPtr<FOutlinerEntryItem> BeforeItem)
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-339769"></a>

## UE::UAF::Editor::FCommonOutlinerMode::ReorderCategoryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 74 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::ReorderCategoryItem(TSharedPtr<FOutlinerCategoryItem> EntryItem,TSharedPtr<FOutlinerCategoryItem> BeforeItem) const
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-339770"></a>

## UE::UAF::Editor::FCommonOutlinerMode::ReorderCategory

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 75 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::ReorderCategory(const FString & CategoryPath,const FString & BeforeCategoryPath,UUAFRigVMAsset * Asset) const
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-339771"></a>

## UE::UAF::Editor::FCommonOutlinerMode::MoveCategoryToAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 76 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::MoveCategoryToAsset(const FString & CategoryPath,UUAFRigVMAsset * FromAsset,UUAFRigVMAsset * ToAsset) const
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-339772"></a>

## UE::UAF::Editor::FCommonOutlinerMode::FindReferences

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 78 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::FindReferences(ESearchScope InSearchScope) const
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-339773"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanFindReferences

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 79 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanFindReferences() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 79–79

```
79 Возвращает false
```

<a id="sym-339774"></a>

## UE::UAF::Editor::FCommonOutlinerMode::IsFindReferencesVisible

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 80 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::IsFindReferencesVisible(ESearchScope InSearchScope) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 80–80

```
80 Возвращает false
```

<a id="sym-339775"></a>

## UE::UAF::Editor::FCommonOutlinerMode::ResetOutlinerSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 82 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::ResetOutlinerSelection() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339727)

<a id="sym-339776"></a>

## UE::UAF::Editor::FCommonOutlinerMode::SetEntryExportAccessSpecifiersOnSelection

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 84 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::SetEntryExportAccessSpecifiersOnSelection(EAnimNextExportAccessSpecifier AnimNextExportAccessSpecifier) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339704)

<a id="sym-339777"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanModifyEntryExport

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 85 · prototype

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanModifyEntryExport() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339707)

<a id="sym-339778"></a>

## UE::UAF::Editor::FCommonOutlinerMode::SetExpansionOnSelectedEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 87 · prototype

```
void UE::UAF::Editor::FCommonOutlinerMode::SetExpansionOnSelectedEntries(bool bExpand) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339709)

<a id="sym-339779"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanExpandEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 88 · prototype

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanExpandEntries() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339710)

<a id="sym-339780"></a>

## UE::UAF::Editor::FCommonOutlinerMode::CanCollapseEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 89 · prototype

```
bool UE::UAF::Editor::FCommonOutlinerMode::CanCollapseEntries() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339711)

<a id="sym-339781"></a>

## UE::UAF::Editor::FCommonOutlinerMode::RegisterDragDropOperationConstructor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 96 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::RegisterDragDropOperationConstructor(FDragDropOpConstructor && InFunc)
```

Передаёт управление ItemTypeToDragDropOpMap.Add с аргументами TreeItem::Type, InFunc. Сам вызов записан как отдельная инструкция.

AST · строки 96–99

```
98 Вызывает ItemTypeToDragDropOpMap.Add(TreeItem::Type, InFunc)
```

<a id="sym-339782"></a>

## UE::UAF::Editor::FCommonOutlinerMode::RegisterDragDropOperationParser

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 105 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::RegisterDragDropOperationParser(FDragDropOpParser && InFunc)
```

AST · строки 105–108

```
107 Вызывает DragDropOperationTypeToParseFunc.Add(DragDropOpType::GetTypeId(), InFunc)
```

<a id="sym-339783"></a>

## UE::UAF::Editor::FCommonOutlinerMode::FDragDropOperator::operator ==

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 114 · function

```
bool UE::UAF::Editor::FCommonOutlinerMode::FDragDropOperator::operator ==(const FDragDropOperator & Other) const
```

AST · строки 114–119

```
116 Возвращает (SourceType.IsA(Other.SourceType) || Other.SourceType.IsA(SourceType)) && (TargetType.IsA(Other.TargetType) || Other.TargetType.IsA(TargetType)) && OpType == Other.OpType
```

<a id="sym-339784"></a>

## UE::UAF::Editor::FCommonOutlinerMode::RegisterDragDropOperator

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/CommonOutlinerMode.h, строка 131 · function

```
void UE::UAF::Editor::FCommonOutlinerMode::RegisterDragDropOperator(FHandleDragOverFunc && InDragOverFunc,FHandleDragDropFunc && InDropFunc)
```

AST · строки 131–137

```
133 Объявляет — const FDragDropOperator Operator (TargetTreeItemType::Type, SourceTreeItemType::Type, DragDropOperationType::GetTypeId(), InDragOverFunc, InDropFunc);
135 Вызывает check(!DragDropOperators.Contains(Operator))
136 Вызывает DragDropOperators.Add(Operator)
```

<a id="sym-339785"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 46 · function

```
UE::UAF::Editor::SOutlinerAssetLabel::SLATE_BEGIN_ARGS(SOutlinerAssetLabel)
```

AST · строки 46–46

```
46 Пустое тело функции.
```

<a id="sym-339786"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 47 · function

```
UE::UAF::Editor::SOutlinerAssetLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 47–242

```
51 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
52 Записывает в TreeItem значение StaticCastSharedRef<FOutlinerAssetItem>(InTreeItem.AsShared())
54 Объявляет — TWeakPtr<SOutlinerAssetLabel> WeakLabel = StaticCastSharedRef<SOutlinerAssetLabel>(AsShared());
55 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f) [ SNew(SImage) .Image(this, &SOutlinerAssetLabel::GetAssetIcon) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f) [ SAssignNew(TextBlock, SInlineEditableTextBlock) .Font(FStyleFonts::Get().NormalBold) .Text(this, &SOutlinerAssetLabel::GetDisplayText) .HighlightText(SceneOutliner.GetFilterHighlightText()) .ColorAndOpacity(this, &SOutlinerAssetLabel::GetForegroundColor) .OnTextCommitted(this, &SOutlinerAssetLabel::OnTextCommited) .OnVerifyTextChanged(this, &SOutlinerAssetLabel::OnVerifyTextChanged) .IsReadOnly(this, &SOutlinerAssetLabel::IsReadOnly) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f, 2.0f, 3.0f) .AutoWidth() [ SNew(SImage) .Visibility(this, &SOutlinerAssetLabel::GetDirtyImageVisibility) .ToolTipText(this, &SOutlinerAssetLabel::GetDirtyTooltipText) .Image(this, &SOutlinerAssetLabel::GetDirtyImageBrush) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SNew(SBox) .Visibility(this, &SOutlinerAssetLabel::GetAddVariableButtonVisibility) [ SNew(SComboButton) .ContentPadding(FMargin(0, 0)) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .HasDownArrow(false) .ButtonContent() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] .OnGetMenuContent_Lambda([WeakOutliner = SceneOutliner.AsShared().ToWeakPtr(), WeakItem = StaticCastSharedRef<FOutlinerAssetItem>(InTreeItem.AsShared()).ToWeakPtr()]() -> TSharedRef<SWidget> { TSharedPtr<SSceneOutliner> SharedOutliner = StaticCastSharedPtr<SSceneOutliner>(WeakOutliner.Pin()); if (SharedOutliner.IsValid()) { if (const FCommonOutlinerMode* OutlinerMode = static_cast<const FCommonOutlinerMode*>(SharedOutliner->GetMode())) { FToolMenuContext Context; OutlinerMode->InitToolMenuContext(Context); if (WeakItem.IsValid()) { if (UCommonOutlinerItemMenuContext* MenuContext = Context.FindContext<UCommonOutlinerItemMenuContext>()) { MenuContext->WeakEditorDatas.AddUnique(UncookedOnly::FUtils::GetEditorData(WeakItem.Pin()->SoftAsset.Get())); } } return UToolMenus::Get()->GenerateWidget(FCommonOutlinerMode::AddEntryContextMenuName, Context); } } return SNullWidget::NullWidget; }) ] ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(0.0f, 0.0f) .AutoWidth() [ SAssignNew(ImplementedSharedVariablesHBox, SHorizontalBox) .Clipping(EWidgetClipping::OnDemand) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f, 0.0f) .AutoWidth() [ SNew(SThrobber) .Visibility(this, &SOutlinerAssetLabel::GetLoadingIndicatorVisibility) .ToolTipText(LOCTEXT("LoadingTooltip", "Asset is loading...")) ] ]
155 Если (const TSharedPtr<FOutlinerAssetItem> Item = TreeItem.Pin())
157   Перебор — for (const FSoftObjectPath& SharedVariablesPath : Item->SharedVariableSourcePaths)
159     Объявляет — const FString SharedVariablesAssetName = SharedVariablesPath.GetAssetName();
160     Объявляет — const FLinearColor BackgroundColor = FLinearColor::MakeRandomSeededColor(GetTypeHash(SharedVariablesAssetName)).Desaturate(0.4f);
162     Объявляет — const FButtonStyle& CloseButtonStyle = FUAFStyle::Get().GetWidgetStyle<FButtonStyle>("VariablesOutliner.SharedVariablesPill.CloseButton");
163     Объявляет — TSharedPtr<SBorder> SharedVariablesBorderWidget;
164     Операция — ImplementedSharedVariablesHBox->AddSlot() .VAlign(VAlign_Center) .Padding(2.f, 0.f) .AutoWidth() [ SAssignNew(SharedVariablesBorderWidget, SBorder) .BorderImage(FUAFStyle::Get().GetBrush("VariablesOutliner.SharedVariablesPill.Border")) .BorderBackgroundColor(BackgroundColor) .ToolTipText( FText::FromString(SharedVariablesAssetName)) .VAlign(VAlign_Center) .Padding(FMargin(6.0f, 1.0f, 4.0f, 1.0f)) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) [ SNew(STextBlock) .TextStyle(FUAFStyle::Get(), "VariablesOutliner.SharedVariablesPill.Text") .Text(FText::FromString(SharedVariablesAssetName)) .HighlightText(SceneOutliner.GetFilterHighlightText()) .OverflowPolicy(ETextOverflowPolicy::MiddleEllipsis) ] +SHorizontalBox::Slot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SButton) .ButtonStyle(&CloseButtonStyle) .OnClicked( Item.ToSharedRef(), &FOutlinerAssetItem::OnRemoveSharedVariable, SharedVariablesPath ) .ContentPadding(FMargin(0.0)) .ToolTipText(LOCTEXT("RemoveReference_ToolTip", "Removes the SharedVariables reference from this Asset.")) [ SNew(SSpacer) .Size(CloseButtonStyle.Normal.ImageSize) ] ] ] .OnMouseButtonUp(Item.ToSharedRef(), &FOutlinerAssetItem::OnSharedVariableWidgetMouseUp, SharedVariablesPath) ]
207     Вызывает SharedVariablesBorderWidget->SetOnMouseMove(FPointerEventHandler::CreateLambda([SharedVariablesPath, WeakOutliner = WeakSceneOutliner](const FGeometry&, const FPointerEvent& Event) -> FReply { const bool bShouldHighlight = Event.GetModifierKeys().IsControlDown(); { if (TSharedPtr<ISceneOutliner> SharedOutliner = WeakOutliner.Pin()) { if (const FCommonOutlinerMode* Mode = static_cast<const FCommonOutlinerMode*>(SharedOutliner->GetMode())) { if (bShouldHighlight) { Mode->SetHighlightedItem(GetTypeHash(SharedVariablesPath)); } else { Mode->ClearHighlightedItem(GetTypeHash(SharedVariablesPath)); } } } } return FReply::Handled(); }))
230     Вызывает SharedVariablesBorderWidget->SetOnMouseLeave(FSimpleNoReplyPointerEventHandler::CreateLambda([SharedVariablesPath, WeakOutliner = WeakSceneOutliner](const FPointerEvent&) { if (TSharedPtr<ISceneOutliner> SharedOutliner = WeakOutliner.Pin()) { if (const FCommonOutlinerMode* Mode = static_cast<const FCommonOutlinerMode*>(SharedOutliner->GetMode())) { Mode->ClearHighlightedItem(GetTypeHash(SharedVariablesPath)); } } }))
```

<a id="sym-339787"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::SLATE_END_ARGS::__anon3128b7700102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 109 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SOutlinerAssetLabel::SLATE_END_ARGS::__anon3128b7700102()
```

Лямбда AST · строки 109–132

```
108 Захват лямбды — [WeakOutliner = SceneOutliner.AsShared().ToWeakPtr(), WeakItem = StaticCastSharedRef<FOutlinerAssetItem>(InTreeItem.AsShared()).ToWeakPtr()]
110 Объявляет — TSharedPtr<SSceneOutliner> SharedOutliner = StaticCastSharedPtr<SSceneOutliner>(WeakOutliner.Pin());
111 Если (SharedOutliner.IsValid())
113   Если (const FCommonOutlinerMode* OutlinerMode = static_cast<const FCommonOutlinerMode*>(SharedOutliner->GetMode()))
115     Объявляет — FToolMenuContext Context;
116     Вызывает OutlinerMode->InitToolMenuContext(Context)
118     Если (WeakItem.IsValid())
120       Если (UCommonOutlinerItemMenuContext* MenuContext = Context.FindContext<UCommonOutlinerItemMenuContext>())
122         Вызывает MenuContext->WeakEditorDatas.AddUnique(UncookedOnly::FUtils::GetEditorData(WeakItem.Pin()->SoftAsset.Get()))
127     Возвращает UToolMenus::Get()->GenerateWidget(FCommonOutlinerMode::AddEntryContextMenuName, Context)
131 Возвращает SNullWidget::NullWidget
```

<a id="sym-339788"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::SLATE_END_ARGS::__anon3128b7700202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 208 · function

```
FReply UE::UAF::Editor::SOutlinerAssetLabel::SLATE_END_ARGS::__anon3128b7700202(const FGeometry&, const FPointerEvent& Event)
```

Лямбда AST · строки 208–228

```
207 Захват лямбды — [SharedVariablesPath, WeakOutliner = WeakSceneOutliner]
209 Объявляет — const bool bShouldHighlight = Event.GetModifierKeys().IsControlDown();
211 Если (TSharedPtr<ISceneOutliner> SharedOutliner = WeakOutliner.Pin())
213   Если (const FCommonOutlinerMode* Mode = static_cast<const FCommonOutlinerMode*>(SharedOutliner->GetMode()))
215     Если (bShouldHighlight)
217       Вызывает Mode->SetHighlightedItem(GetTypeHash(SharedVariablesPath))
219     Иначе
221       Вызывает Mode->ClearHighlightedItem(GetTypeHash(SharedVariablesPath))
227 Возвращает FReply::Handled()
```

<a id="sym-339789"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::SLATE_END_ARGS::__anon3128b7700302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 231 · function

```
UE::UAF::Editor::SOutlinerAssetLabel::SLATE_END_ARGS::__anon3128b7700302(const FPointerEvent&)
```

Лямбда AST · строки 231–239

```
230 Захват лямбды — [SharedVariablesPath, WeakOutliner = WeakSceneOutliner]
232 Если (TSharedPtr<ISceneOutliner> SharedOutliner = WeakOutliner.Pin())
234   Если (const FCommonOutlinerMode* Mode = static_cast<const FCommonOutlinerMode*>(SharedOutliner->GetMode()))
236     Вызывает Mode->ClearHighlightedItem(GetTypeHash(SharedVariablesPath))
```

<a id="sym-339790"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::IsReadOnly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 244 · function

```
bool UE::UAF::Editor::SOutlinerAssetLabel::IsReadOnly() const
```

AST · строки 244–247

```
246 Возвращает !CanRename()
```

<a id="sym-339791"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::CanRename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 249 · function

```
bool UE::UAF::Editor::SOutlinerAssetLabel::CanRename() const
```

AST · строки 249–256

```
251 Если (const TSharedPtr<FOutlinerAssetItem> Item = TreeItem.Pin())
253   Возвращает Item->SoftAsset.Get() != nullptr
255 Возвращает false
```

<a id="sym-339792"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::GetDirtyTooltipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 258 · function

```
FText UE::UAF::Editor::SOutlinerAssetLabel::GetDirtyTooltipText() const
```

AST · строки 258–278

```
260 Если (const TSharedPtr<FOutlinerAssetItem> Item = TreeItem.Pin())
262   Объявляет — FTextBuilder TextBuilder;
263   Вызывает TextBuilder.AppendLine(LOCTEXT("ModifiedTooltip", "Modified"))
265   Если (UUAFRigVMAsset* Asset = Item->SoftAsset.Get())
267     Объявляет — const UPackage* Package = Asset->GetPackage();
268     Вызывает check(Package)
269     Если (Package->IsDirty())
271       Вызывает TextBuilder.AppendLine(FText::FromName(Package->GetFName()))
275   Возвращает TextBuilder.ToText()
277 Возвращает FText::GetEmpty()
```

<a id="sym-339793"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::GetDirtyImageBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 280 · function

```
const FSlateBrush * UE::UAF::Editor::SOutlinerAssetLabel::GetDirtyImageBrush() const
```

AST · строки 280–298

```
282 Если (const TSharedPtr<FOutlinerAssetItem> Item = TreeItem.Pin())
284   Если (UUAFRigVMAsset* Asset = Item->SoftAsset.Get())
286     Объявляет — bool bIsDirty = false;
287     Объявляет — const UPackage* Package = Asset->GetPackage();
288     Вызывает check(Package)
289     Если (Package->IsDirty())
291       Записывает в bIsDirty значение true
294     Возвращает bIsDirty ? FAppStyle::GetBrush("Icons.DirtyBadge") : nullptr
297 Возвращает nullptr
```

<a id="sym-339794"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::GetDirtyImageVisibility

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 300 · function

```
EVisibility UE::UAF::Editor::SOutlinerAssetLabel::GetDirtyImageVisibility() const
```

AST · строки 300–318

```
302 Если (const TSharedPtr<FOutlinerAssetItem> Item = TreeItem.Pin())
304   Если (UUAFRigVMAsset* Asset = Item->SoftAsset.Get())
306     Объявляет — bool bIsDirty = false;
307     Объявляет — const UPackage* Package = Asset->GetPackage();
308     Вызывает check(Package)
309     Если (Package->IsDirty())
311       Записывает в bIsDirty значение true
314     Возвращает bIsDirty ? EVisibility::Visible : EVisibility::Collapsed
317 Возвращает EVisibility::Collapsed
```

<a id="sym-339795"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::GetLoadingIndicatorVisibility

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 320 · function

```
EVisibility UE::UAF::Editor::SOutlinerAssetLabel::GetLoadingIndicatorVisibility() const
```

AST · строки 320–328

```
322 Если (const TSharedPtr<FOutlinerAssetItem> Item = TreeItem.Pin())
324   Объявляет — UUAFRigVMAsset* Asset = Item->SoftAsset.Get();
325   Возвращает Asset != nullptr ? EVisibility::Collapsed : EVisibility::Visible
327 Возвращает EVisibility::Collapsed
```

<a id="sym-339796"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 330 · function

```
FText UE::UAF::Editor::SOutlinerAssetLabel::GetDisplayText() const
```

AST · строки 330–337

```
332 Если (const TSharedPtr<FOutlinerAssetItem> Item = TreeItem.Pin())
334   Возвращает FText::FromString(Item->GetDisplayString())
336 Возвращает FText()
```

<a id="sym-339797"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::GetAssetIcon

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 339 · function

```
const FSlateBrush * UE::UAF::Editor::SOutlinerAssetLabel::GetAssetIcon() const
```

AST · строки 339–347

```
341 Если (const TSharedPtr<FOutlinerAssetItem> Item = TreeItem.Pin())
343   Объявляет — UUAFRigVMAsset* Asset = Item->SoftAsset.Get();
344   Возвращает Asset != nullptr ? FSlateIconFinder::FindIconBrushForClass(Asset->GetClass()) : FAppStyle::Get().GetBrush("ClassIcon.Object")
346 Возвращает FAppStyle::Get().GetBrush("ClassIcon.Object")
```

<a id="sym-339798"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::OnTextCommited

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 349 · function

```
void UE::UAF::Editor::SOutlinerAssetLabel::OnTextCommited(const FText & InLabel,ETextCommit::Type InCommitInfo) const
```

AST · строки 349–358

```
351 Если (InCommitInfo == ETextCommit::OnEnter)
353   Если (const TSharedPtr<FOutlinerAssetItem> Item = TreeItem.Pin())
355     Вызывает Item->Rename(InLabel)
```

<a id="sym-339799"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::OnVerifyTextChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 360 · function

```
bool UE::UAF::Editor::SOutlinerAssetLabel::OnVerifyTextChanged(const FText & InLabel,FText & OutErrorMessage) const
```

AST · строки 360–367

```
362 Если (const TSharedPtr<FOutlinerAssetItem> Item = TreeItem.Pin())
364   Возвращает Item->ValidateName(InLabel, OutErrorMessage)
366 Возвращает false
```

<a id="sym-339800"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::GetForegroundColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 369 · function

```
FSlateColor UE::UAF::Editor::SOutlinerAssetLabel::GetForegroundColor() const
```

AST · строки 369–377

```
371 Объявляет — TOptional<FLinearColor> BaseColor;
372 Если (TreeItem.IsValid())
374   Записывает в BaseColor значение FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItem.Pin())
376 Возвращает BaseColor.IsSet() ? BaseColor.GetValue() : FSlateColor::UseForeground()
```

<a id="sym-339801"></a>

## UE::UAF::Editor::SOutlinerAssetLabel::GetAddVariableButtonVisibility

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 379 · function

```
EVisibility UE::UAF::Editor::SOutlinerAssetLabel::GetAddVariableButtonVisibility() const
```

AST · строки 379–389

```
381 Если (const TSharedPtr<FOutlinerAssetItem> Item = TreeItem.Pin())
383   Если (Item->SoftAsset.Get())
385     Возвращает EVisibility::Visible
388 Возвращает EVisibility::Collapsed
```

<a id="sym-339802"></a>

## UE::UAF::Editor::FOutlinerAssetItem::FOutlinerAssetItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 396 · function

```
UE::UAF::Editor::FOutlinerAssetItem::FOutlinerAssetItem(FSceneOutlinerTreeItemType InType,const FItemData & InItemData)
```

AST · строки 396–401

```
397 Инициализирует — : FOutlinerItem(InType, { InItemData.Asset.Get(), InItemData.SortValue}) , SoftAsset(InItemData.Asset) , SharedVariableSourcePaths(InItemData.ImplementedSharedVariablesPaths)
400 Пустое тело функции.
```

<a id="sym-339803"></a>

## UE::UAF::Editor::FOutlinerAssetItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 403 · function

```
bool UE::UAF::Editor::FOutlinerAssetItem::IsValid() const
```

AST · строки 403–406

```
405 Возвращает !SoftAsset.IsNull()
```

<a id="sym-339804"></a>

## UE::UAF::Editor::FOutlinerAssetItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 408 · function

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FOutlinerAssetItem::GetID() const
```

AST · строки 408–411

```
410 Возвращает GetTypeHash(SoftAsset.ToSoftObjectPath())
```

<a id="sym-339805"></a>

## UE::UAF::Editor::FOutlinerAssetItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 413 · function

```
FString UE::UAF::Editor::FOutlinerAssetItem::GetDisplayString() const
```

Возвращает результат SoftAsset.GetAssetName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 413–416

```
415 Возвращает SoftAsset.GetAssetName()
```

<a id="sym-339806"></a>

## UE::UAF::Editor::FOutlinerAssetItem::GenerateLabelWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 418 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FOutlinerAssetItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

AST · строки 418–423

```
420 Вызывает SAssignNew(AssetLabel, SOutlinerAssetLabel, *this, Outliner, InRow)
421 Вызывает RenameRequestEvent.BindSP(AssetLabel->TextBlock.Get(), &SInlineEditableTextBlock::EnterEditingMode)
422 Возвращает AssetLabel->AsShared()
```

<a id="sym-339807"></a>

## UE::UAF::Editor::FOutlinerAssetItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 425 · function

```
FString UE::UAF::Editor::FOutlinerAssetItem::GetPackageName() const
```

Возвращает результат SoftAsset.GetLongPackageName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 425–428

```
427 Возвращает SoftAsset.GetLongPackageName()
```

<a id="sym-339808"></a>

## UE::UAF::Editor::FOutlinerAssetItem::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 430 · function

```
void UE::UAF::Editor::FOutlinerAssetItem::Rename(const FText & InNewName) const
```

AST · строки 430–442

```
432 Объявляет — UUAFRigVMAsset* Asset = SoftAsset.Get();
433 Если (Asset == nullptr)
435   Завершает вызов без значения
438 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools");
439 Объявляет — const FString CurrentAssetPath = FPackageName::GetLongPackagePath(Asset->GetPackage()->GetName());
440 Объявляет — TArray<FAssetRenameData> AssetsToRename = { FAssetRenameData(Asset, CurrentAssetPath, InNewName.ToString()) };
441 Вызывает AssetToolsModule.Get().RenameAssets(AssetsToRename)
```

<a id="sym-339809"></a>

## UE::UAF::Editor::FOutlinerAssetItem::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 444 · function

```
bool UE::UAF::Editor::FOutlinerAssetItem::ValidateName(const FText & InNewName,FText & OutErrorMessage) const
```

AST · строки 444–484

```
446 Объявляет — UUAFRigVMAsset* Asset = SoftAsset.Get();
447 Если (Asset == nullptr)
449   Записывает в OutErrorMessage значение LOCTEXT("InvalidAssetError", "Asset is invalid")
450   Возвращает false
453 Объявляет — FString NewName = InNewName.ToString();
454 Если (NewName.Len() >= NAME_SIZE)
456   Записывает в OutErrorMessage значение LOCTEXT("Error_AssetNameTooLarge", "This asset name is too long. Please choose a shorter name.")
457   Возвращает false
460 Если (Asset->GetFName() != FName(*NewName))
462   Объявляет — const FString PackageName = Asset->GetPackage()->GetPathName() / NewName;
463   Объявляет — const FString ObjectPath = FString::Printf(TEXT("%s.%s"), *PackageName, *NewName);
465   Объявляет — FText ValidationErrorMsg;
466   Если (!AssetViewUtils::IsValidObjectPathForCreate(ObjectPath, ValidationErrorMsg))
468     Записывает в OutErrorMessage значение ValidationErrorMsg
469     Возвращает false
473 Объявляет — FAssetToolsModule& AssetToolsModule = FAssetToolsModule::GetModule();
474 Объявляет — TWeakPtr<IAssetTypeActions> WeakAssetTypeActions = AssetToolsModule.Get().GetAssetTypeActionsForClass(UUAFRigVMAsset::StaticClass());
475 Если (TSharedPtr<IAssetTypeActions> AssetTypeActions = WeakAssetTypeActions.Pin())
477   Если (!AssetTypeActions->CanRename(FAssetData(Asset), &OutErrorMessage))
479     Возвращает false
483 Возвращает true
```

<a id="sym-339810"></a>

## UE::UAF::Editor::FOutlinerAssetItem::OnSharedVariableWidgetMouseUp

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 486 · function

```
FReply UE::UAF::Editor::FOutlinerAssetItem::OnSharedVariableWidgetMouseUp(const FGeometry & Geometry,const FPointerEvent & PointerEvent,const FSoftObjectPath ClickedSharedVariablesPath) const
```

AST · строки 486–511

```
488 Если (PointerEvent.GetEffectingButton() == EKeys::RightMouseButton)
490   Объявляет — const FWidgetPath WidgetPath = (PointerEvent.GetEventPath() != nullptr) ? *PointerEvent.GetEventPath() : FWidgetPath();
492   Объявляет — const bool bCloseAfterSelection = true;
493   Объявляет — FMenuBuilder MenuBuilder(bCloseAfterSelection, nullptr);
494   Вызывает MenuBuilder.BeginSection("", LOCTEXT("SharedVariablesContextMenu", "Shared Variables") )
496   Вызывает MenuBuilder.AddMenuEntry( LOCTEXT("RemoveReference", "Remove"), LOCTEXT("RemoveReference_ToolTip", "Removes the SharedVariables reference from this Asset."), FSlateIcon(), FUIAction(FExecuteAction::CreateLambda([this, ClickedSharedVariablesPath]() { OnRemoveSharedVariable(ClickedSharedVariablesPath); })) )
503   Вызывает MenuBuilder.EndSection()
505   Вызывает FSlateApplication::Get().PushMenu(AssetLabel.ToSharedRef(), WidgetPath, MenuBuilder.MakeWidget(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu))
507   Возвращает FReply::Handled()
510 Возвращает FReply::Unhandled()
```

<a id="sym-339811"></a>

## UE::UAF::Editor::FOutlinerAssetItem::OnSharedVariableWidgetMouseUp::__anon3128b7700402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 500 · function

```
UE::UAF::Editor::FOutlinerAssetItem::OnSharedVariableWidgetMouseUp::__anon3128b7700402()
```

Лямбда AST · строки 500–500

```
500 Захват лямбды — [this, ClickedSharedVariablesPath]
500 Вызывает OnRemoveSharedVariable(ClickedSharedVariablesPath)
```

<a id="sym-339812"></a>

## UE::UAF::Editor::FOutlinerAssetItem::OnRemoveSharedVariable

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.cpp, строка 513 · function

```
FReply UE::UAF::Editor::FOutlinerAssetItem::OnRemoveSharedVariable(const FSoftObjectPath ClickedSharedVariablesPath) const
```

AST · строки 513–525

```
515 Если (UUAFRigVMAsset* Asset = SoftAsset.Get())
517   Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset);
519   Если (UncookedOnly::FUtils::RemoveSharedVariablesReference(EditorData, ClickedSharedVariablesPath))
521     Возвращает FReply::Handled()
524 Возвращает FReply::Unhandled()
```

<a id="sym-339813"></a>

## UE::UAF::Editor::FOutlinerAssetItem::FOutlinerAssetItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.h, строка 27 · prototype

```
UE::UAF::Editor::FOutlinerAssetItem::FOutlinerAssetItem(FSceneOutlinerTreeItemType InType,const FItemData & InItemData)
```

[Разбор связанной реализации](symbols-0340.md#sym-339802)

<a id="sym-339814"></a>

## UE::UAF::Editor::FOutlinerAssetItem::FOutlinerAssetItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.h, строка 28 · function

```
UE::UAF::Editor::FOutlinerAssetItem::FOutlinerAssetItem(const FItemData & InItemData)
```

AST · строки 28–28

```
28 Инициализирует — : FOutlinerAssetItem(Type, InItemData)
28 Пустое тело функции.
```

<a id="sym-339815"></a>

## UE::UAF::Editor::FOutlinerAssetItem::~FOutlinerAssetItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.h, строка 29 · prototype

```
UE::UAF::Editor::FOutlinerAssetItem::~FOutlinerAssetItem()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-339816"></a>

## UE::UAF::Editor::FOutlinerAssetItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.h, строка 32 · prototype

```
bool UE::UAF::Editor::FOutlinerAssetItem::IsValid() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339803)

Комментарий исходника

```
Begin ISceneOutlinerTreeItem overrides
```

<a id="sym-339817"></a>

## UE::UAF::Editor::FOutlinerAssetItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.h, строка 33 · prototype

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FOutlinerAssetItem::GetID() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339804)

<a id="sym-339818"></a>

## UE::UAF::Editor::FOutlinerAssetItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.h, строка 34 · prototype

```
FString UE::UAF::Editor::FOutlinerAssetItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339805)

<a id="sym-339819"></a>

## UE::UAF::Editor::FOutlinerAssetItem::CanInteract

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.h, строка 35 · function

```
bool UE::UAF::Editor::FOutlinerAssetItem::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-339820"></a>

## UE::UAF::Editor::FOutlinerAssetItem::GenerateLabelWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.h, строка 36 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FOutlinerAssetItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-0340.md#sym-339806)

<a id="sym-339821"></a>

## UE::UAF::Editor::FOutlinerAssetItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.h, строка 37 · prototype

```
FString UE::UAF::Editor::FOutlinerAssetItem::GetPackageName() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339807)

<a id="sym-339822"></a>

## UE::UAF::Editor::FOutlinerAssetItem::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.h, строка 41 · prototype

```
void UE::UAF::Editor::FOutlinerAssetItem::Rename(const FText & InNewName) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339808)

Комментарий исходника

```
Renames the item to the specified name
```

<a id="sym-339823"></a>

## UE::UAF::Editor::FOutlinerAssetItem::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.h, строка 44 · prototype

```
bool UE::UAF::Editor::FOutlinerAssetItem::ValidateName(const FText & InNewName,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339809)

Комментарий исходника

```
Validates the new item name
```

<a id="sym-339824"></a>

## UE::UAF::Editor::FOutlinerAssetItem::OnSharedVariableWidgetMouseUp

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.h, строка 46 · prototype

```
FReply UE::UAF::Editor::FOutlinerAssetItem::OnSharedVariableWidgetMouseUp(const FGeometry &,const FPointerEvent & PointerEvent,const FSoftObjectPath ClickedSharedVariablesPath) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339810)

<a id="sym-339825"></a>

## UE::UAF::Editor::FOutlinerAssetItem::OnRemoveSharedVariable

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerAssetItem.h, строка 47 · prototype

```
FReply UE::UAF::Editor::FOutlinerAssetItem::OnRemoveSharedVariable(const FSoftObjectPath ClickedSharedVariablesPath) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339812)

<a id="sym-339826"></a>

## UE::UAF::Editor::SOutlinerCategoryLabel::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.cpp, строка 23 · function

```
UE::UAF::Editor::SOutlinerCategoryLabel::SLATE_BEGIN_ARGS(SOutlinerCategoryLabel)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-339827"></a>

## UE::UAF::Editor::SOutlinerCategoryLabel::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.cpp, строка 24 · function

```
UE::UAF::Editor::SOutlinerCategoryLabel::SLATE_END_ARGS()
```

Границы Ctags · строки 24–48

```
28 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
29 Записывает в TreeItem значение StaticCastSharedRef<FOutlinerCategoryItem>(InTreeItem.AsShared())
31 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f) [ SAssignNew(TextBlock, SInlineEditableTextBlock) .Font(FStyleFonts::Get().NormalBold) .Text(this, &SOutlinerCategoryLabel::GetDisplayText) .HighlightText(SceneOutliner.GetFilterHighlightText()) .ColorAndOpacity(this, &SOutlinerCategoryLabel::GetForegroundColor) .OnTextCommitted(this, &SOutlinerCategoryLabel::OnTextCommited) .OnVerifyTextChanged(this, &SOutlinerCategoryLabel::OnVerifyTextChanged) ] ]
```

<a id="sym-339828"></a>

## UE::UAF::Editor::SOutlinerCategoryLabel::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.cpp, строка 50 · function

```
FText UE::UAF::Editor::SOutlinerCategoryLabel::GetDisplayText() const
```

AST · строки 50–57

```
52 Если (const TSharedPtr<FOutlinerCategoryItem> Item = TreeItem.Pin())
54   Возвращает FText::FromString(Item->GetDisplayString())
56 Возвращает FText()
```

<a id="sym-339829"></a>

## UE::UAF::Editor::SOutlinerCategoryLabel::GetForegroundColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.cpp, строка 59 · function

```
FSlateColor UE::UAF::Editor::SOutlinerCategoryLabel::GetForegroundColor() const
```

AST · строки 59–67

```
61 Объявляет — TOptional<FLinearColor> BaseColor;
62 Если (TreeItem.IsValid())
64   Записывает в BaseColor значение FSceneOutlinerCommonLabelData::GetForegroundColor(*TreeItem.Pin())
66 Возвращает BaseColor.IsSet() ? BaseColor.GetValue() : FSlateColor::UseForeground()
```

<a id="sym-339830"></a>

## UE::UAF::Editor::SOutlinerCategoryLabel::OnTextCommited

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.cpp, строка 70 · function

```
void UE::UAF::Editor::SOutlinerCategoryLabel::OnTextCommited(const FText & InLabel,ETextCommit::Type InCommitInfo) const
```

AST · строки 70–79

```
72 Если (InCommitInfo == ETextCommit::OnEnter)
74   Если (const TSharedPtr<FOutlinerCategoryItem> Item = TreeItem.Pin())
76     Вызывает Item->Rename(InLabel)
```

<a id="sym-339831"></a>

## UE::UAF::Editor::SOutlinerCategoryLabel::OnVerifyTextChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.cpp, строка 81 · function

```
bool UE::UAF::Editor::SOutlinerCategoryLabel::OnVerifyTextChanged(const FText & InLabel,FText & OutErrorMessage) const
```

AST · строки 81–88

```
83 Если (const TSharedPtr<FOutlinerCategoryItem> Item = TreeItem.Pin())
85   Возвращает Item->ValidateName(InLabel, OutErrorMessage)
87 Возвращает false
```

<a id="sym-339832"></a>

## UE::UAF::Editor::FOutlinerCategoryItem::FOutlinerCategoryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.cpp, строка 94 · function

```
UE::UAF::Editor::FOutlinerCategoryItem::FOutlinerCategoryItem(FSceneOutlinerTreeItemType InType,const FItemData & InItemData)
```

AST · строки 94–99

```
94 Инициализирует — : FOutlinerItem(InType, { InItemData.InWeakOwner, InItemData.SortValue}), CategoryName(InItemData.InCategoryName), ParentCategoryName(InItemData.InParentCategoryName), CategoryPath(InItemData.InCategoryPath)
98 Пустое тело функции.
```

<a id="sym-339833"></a>

## UE::UAF::Editor::FOutlinerCategoryItem::GenerateLabelWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.cpp, строка 101 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FOutlinerCategoryItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

AST · строки 101–107

```
103 Объявляет — TSharedRef<SOutlinerCategoryLabel> LabelWidget = SNew(SOutlinerCategoryLabel, *this, Outliner);
104 Вызывает RenameRequestEvent.BindSP(LabelWidget->TextBlock.Get(), &SInlineEditableTextBlock::EnterEditingMode)
106 Возвращает LabelWidget
```

<a id="sym-339834"></a>

## UE::UAF::Editor::FOutlinerCategoryItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.cpp, строка 109 · function

```
FString UE::UAF::Editor::FOutlinerCategoryItem::GetDisplayString() const
```

AST · строки 109–112

```
111 Возвращает CategoryName
```

<a id="sym-339835"></a>

## UE::UAF::Editor::FOutlinerCategoryItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.cpp, строка 114 · function

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FOutlinerCategoryItem::GetID() const
```

AST · строки 114–119

```
116 Объявляет — UUAFRigVMAsset* Owner = WeakOwner.Get();
117 Объявляет — const FSoftObjectPath OwnerPath = Owner;
118 Возвращает HashCombine(GetTypeHash(OwnerPath), GetTypeHash(CategoryPath))
```

<a id="sym-339836"></a>

## UE::UAF::Editor::FOutlinerCategoryItem::FOutlinerCategoryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.h, строка 27 · prototype

```
UE::UAF::Editor::FOutlinerCategoryItem::FOutlinerCategoryItem(FSceneOutlinerTreeItemType InType,const FItemData & InItemData)
```

[Разбор связанной реализации](symbols-0340.md#sym-339832)

<a id="sym-339837"></a>

## UE::UAF::Editor::FOutlinerCategoryItem::CanInteract

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.h, строка 30 · function

```
bool UE::UAF::Editor::FOutlinerCategoryItem::CanInteract() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 30–30

```
30 Возвращает true
```

<a id="sym-339838"></a>

## UE::UAF::Editor::FOutlinerCategoryItem::GenerateLabelWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.h, строка 31 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FOutlinerCategoryItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-0340.md#sym-339833)

<a id="sym-339839"></a>

## UE::UAF::Editor::FOutlinerCategoryItem::GetDisplayString

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.h, строка 32 · prototype

```
FString UE::UAF::Editor::FOutlinerCategoryItem::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339834)

<a id="sym-339840"></a>

## UE::UAF::Editor::FOutlinerCategoryItem::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCategoryItem.h, строка 33 · prototype

```
FSceneOutlinerTreeItemID UE::UAF::Editor::FOutlinerCategoryItem::GetID() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339835)

<a id="sym-339841"></a>

## UE::UAF::Editor::FOutlinerAccessSpecifierColumn::FOutlinerAccessSpecifierColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.cpp, строка 21 · function

```
UE::UAF::Editor::FOutlinerAccessSpecifierColumn::FOutlinerAccessSpecifierColumn(ISceneOutliner & SceneOutliner)
```

AST · строки 21–21

```
21 Инициализирует — : WeakSceneOutliner(StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared()))
21 Пустое тело функции.
```

<a id="sym-339842"></a>

## UE::UAF::Editor::FOutlinerAccessSpecifierColumn::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.cpp, строка 23 · function

```
FName UE::UAF::Editor::FOutlinerAccessSpecifierColumn::GetID()
```

AST · строки 23–26

```
25 Возвращает OutlinerAccessSpecifier
```

<a id="sym-339843"></a>

## UE::UAF::Editor::FOutlinerAccessSpecifierColumn::ConstructHeaderRowColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.cpp, строка 28 · function

```
SHeaderRow::FColumn::FArguments UE::UAF::Editor::FOutlinerAccessSpecifierColumn::ConstructHeaderRowColumn()
```

AST · строки 28–48

```
30 Возвращает SHeaderRow::Column(GetColumnID()) .FixedWidth(24.0f) .HAlignHeader(HAlign_Center) .VAlignHeader(VAlign_Center) .HAlignCell(HAlign_Fill) .VAlignCell(VAlign_Fill) [ SNew(SBox) .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::GetBrush("Level.VisibleIcon16x")) .ToolTipText(LOCTEXT("AccessSpecifierAccessLevelTooltip", "Access level of this entry")) ] ]
```

<a id="sym-339844"></a>

## UE::UAF::Editor::SOutlinerAccessSpecifier::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.cpp, строка 52 · function

```
UE::UAF::Editor::SOutlinerAccessSpecifier::SLATE_BEGIN_ARGS(SOutlinerAccessSpecifier)
```

AST · строки 52–52

```
52 Пустое тело функции.
```

<a id="sym-339845"></a>

## UE::UAF::Editor::SOutlinerAccessSpecifier::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.cpp, строка 53 · function

```
UE::UAF::Editor::SOutlinerAccessSpecifier::SLATE_END_ARGS()
```

Границы Ctags · строки 53–81

```
57 Записывает в WeakTreeItem значение StaticCastSharedRef<FOutlinerEntryItem>(InTreeItem.AsShared())
59 Операция — ChildSlot [ SNew(SBox) .IsEnabled(!InTreeItem.IsValid()) .WidthOverride(16.0f) .HeightOverride(16.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .IsEnabled(this, &SOutlinerAccessSpecifier::IsButtonEnabled) [ SNew(SButton) .ButtonStyle(FAppStyle::Get(), "HoverHintOnly") .OnClicked(this, &SOutlinerAccessSpecifier::OnClicked) .Content() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SOutlinerAccessSpecifier::GetImage) .ToolTipText(this, &SOutlinerAccessSpecifier::GetTooltipText) ] ] ]
```

<a id="sym-339846"></a>

## UE::UAF::Editor::SOutlinerAccessSpecifier::OnClicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.cpp, строка 83 · function

```
FReply UE::UAF::Editor::SOutlinerAccessSpecifier::OnClicked() const
```

AST · строки 83–94

```
85 Объявляет — TSharedPtr<FOutlinerEntryItem> TreeItem = WeakTreeItem.Pin();
86 Если (!TreeItem.IsValid() || !TreeItem->IsValid())
88   Возвращает FReply::Unhandled()
91 Вызывает TreeItem->SetAccessSpecifier(TreeItem->GetAccessSpecifier() == EAnimNextExportAccessSpecifier::Public ? EAnimNextExportAccessSpecifier::Private : EAnimNextExportAccessSpecifier::Public)
93 Возвращает FReply::Handled()
```

<a id="sym-339847"></a>

## UE::UAF::Editor::SOutlinerAccessSpecifier::GetImage

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.cpp, строка 96 · function

```
const FSlateBrush * UE::UAF::Editor::SOutlinerAccessSpecifier::GetImage() const
```

AST · строки 96–107

```
98 Объявляет — TSharedPtr<FOutlinerEntryItem> TreeItem = WeakTreeItem.Pin();
99 Если (!TreeItem.IsValid() || !TreeItem->IsValid())
101   Возвращает nullptr
104 Возвращает TreeItem->GetAccessSpecifier() == EAnimNextExportAccessSpecifier::Public ? FAppStyle::GetBrush("Level.VisibleIcon16x") : FAppStyle::GetBrush("Level.NotVisibleHighlightIcon16x")
```

<a id="sym-339848"></a>

## UE::UAF::Editor::SOutlinerAccessSpecifier::IsButtonEnabled

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.cpp, строка 109 · function

```
bool UE::UAF::Editor::SOutlinerAccessSpecifier::IsButtonEnabled() const
```

AST · строки 109–118

```
111 Объявляет — TSharedPtr<FOutlinerEntryItem> TreeItem = WeakTreeItem.Pin();
112 Если (!TreeItem.IsValid() || !TreeItem->IsValid())
114   Возвращает false
117 Возвращает TreeItem->CanSetAccessSpecifier()
```

<a id="sym-339849"></a>

## UE::UAF::Editor::SOutlinerAccessSpecifier::GetTooltipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.cpp, строка 120 · function

```
FText UE::UAF::Editor::SOutlinerAccessSpecifier::GetTooltipText() const
```

AST · строки 120–133

```
122 Объявляет — TSharedPtr<FOutlinerEntryItem> TreeItem = WeakTreeItem.Pin();
123 Если (!TreeItem.IsValid() || !TreeItem->IsValid())
125   Возвращает FText::GetEmpty()
128 Объявляет — const FText AccessSpecifier = TreeItem->GetAccessSpecifier() == EAnimNextExportAccessSpecifier::Public ? LOCTEXT("PublicSpecifier", "public") : LOCTEXT("PrivateSpecifier", "private");
129 Объявляет — const FText AccessSpecifierDesc = TreeItem->GetAccessSpecifier() == EAnimNextExportAccessSpecifier::Public ? LOCTEXT("PublicSpecifierDesc", "This means that the entry is usable from gameplay and from other AnimNext assets") : LOCTEXT("PrivateSpecifierDesc", "This means that the entry is only usable inside this asset");
132 Возвращает FText::Format(LOCTEXT("AccessSpecifierEntryTooltip", "This entry is {0}.\n{1}"), AccessSpecifier, AccessSpecifierDesc)
```

<a id="sym-339850"></a>

## UE::UAF::Editor::FOutlinerAccessSpecifierColumn::ConstructRowWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.cpp, строка 138 · function

```
const TSharedRef<SWidget> UE::UAF::Editor::FOutlinerAccessSpecifierColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef Item,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

AST · строки 138–147

```
140 Объявляет — FOutlinerEntryItem* TreeItem = Item->CastTo<FOutlinerEntryItem>();
141 Если (TreeItem == nullptr || !TreeItem->IsValid())
143   Возвращает SNullWidget::NullWidget
146 Возвращает SNew(SOutlinerAccessSpecifier, *TreeItem, WeakSceneOutliner.Pin().ToSharedRef().Get(), Row)
```

<a id="sym-339851"></a>

## UE::UAF::Editor::FOutlinerAccessSpecifierColumn::GetID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.h, строка 12 · prototype

```
FName UE::UAF::Editor::FOutlinerAccessSpecifierColumn::GetID()
```

[Разбор связанной реализации](symbols-0340.md#sym-339842)

<a id="sym-339852"></a>

## UE::UAF::Editor::FOutlinerAccessSpecifierColumn::FOutlinerAccessSpecifierColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.h, строка 14 · prototype

```
UE::UAF::Editor::FOutlinerAccessSpecifierColumn::FOutlinerAccessSpecifierColumn(ISceneOutliner & SceneOutliner)
```

[Разбор связанной реализации](symbols-0340.md#sym-339841)

<a id="sym-339853"></a>

## UE::UAF::Editor::FOutlinerAccessSpecifierColumn::GetColumnID

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.h, строка 17 · function

```
FName UE::UAF::Editor::FOutlinerAccessSpecifierColumn::GetColumnID()
```

Возвращает результат GetID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает GetID()
```

<a id="sym-339854"></a>

## UE::UAF::Editor::FOutlinerAccessSpecifierColumn::ConstructHeaderRowColumn

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.h, строка 18 · prototype

```
SHeaderRow::FColumn::FArguments UE::UAF::Editor::FOutlinerAccessSpecifierColumn::ConstructHeaderRowColumn()
```

[Разбор связанной реализации](symbols-0340.md#sym-339843)

<a id="sym-339855"></a>

## UE::UAF::Editor::FOutlinerAccessSpecifierColumn::ConstructRowWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.h, строка 19 · prototype

```
const TSharedRef<SWidget> UE::UAF::Editor::FOutlinerAccessSpecifierColumn::ConstructRowWidget(FSceneOutlinerTreeItemRef TreeItem,const STableRow<FSceneOutlinerTreeItemPtr> & Row)
```

[Разбор связанной реализации](symbols-0340.md#sym-339850)

<a id="sym-339856"></a>

## UE::UAF::Editor::FOutlinerAccessSpecifierColumn::SupportsSorting

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerColumns.h, строка 20 · function

```
bool UE::UAF::Editor::FOutlinerAccessSpecifierColumn::SupportsSorting() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 20–20

```
20 Возвращает false
```

<a id="sym-339857"></a>

## UE::UAF::Editor::FOutlinerCommands::RegisterCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCommands.cpp, строка 9 · function

```
void UE::UAF::Editor::FOutlinerCommands::RegisterCommands()
```

AST · строки 9–24

```
11 Вызывает UI_COMMAND(SaveAsset, "Save Asset", "Save the selected asset.", EUserInterfaceActionType::Button, FInputChord())
13 Вызывает UI_COMMAND(FindReferences, "In Project", "Finds all references to the selected items across assets in the project.", EUserInterfaceActionType::Button, FInputChord())
14 Вызывает UI_COMMAND(FindReferencesInWorkspace, "In Workspace", "Finds all references to the selected items across assets in the current workspace.", EUserInterfaceActionType::Button, FInputChord())
15 Вызывает UI_COMMAND(FindReferencesInAsset, "In Asset", "Finds all references to the selected items in the currently opened asset.", EUserInterfaceActionType::Button, FInputChord())
17 Вызывает UI_COMMAND(MakeEntryPublic, "Sets Entry to Public", "Sets Entry to be Public.", EUserInterfaceActionType::Button, FInputChord())
18 Вызывает UI_COMMAND(MakeEntryPrivate, "Sets Entry to Private", "Sets Entry to be Private.", EUserInterfaceActionType::Button, FInputChord())
20 Вызывает UI_COMMAND(OpenInNewTab, "Open in New Tab", "Opens the selected item in a new tab.", EUserInterfaceActionType::Button, FInputChord())
22 Вызывает UI_COMMAND(ExpandEntries, "Expand Entries", "Expands entries in the current selection.", EUserInterfaceActionType::Button, FInputChord())
23 Вызывает UI_COMMAND(CollapseEntries, "Collapse Entries", "Collapses entries in the current selection.", EUserInterfaceActionType::Button, FInputChord())
```

<a id="sym-339858"></a>

## UE::UAF::Editor::FOutlinerCommands::FOutlinerCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCommands.h, строка 16 · function

```
UE::UAF::Editor::FOutlinerCommands::FOutlinerCommands()
```

AST · строки 16–18

```
16 Инициализирует — : TCommands<FOutlinerCommands>( TEXT("Outliner"), LOCTEXT("OutlinerCommandsLabel", "Outliner Commands"), NAME_None, FAppStyle::GetAppStyleSetName() )
17 Пустое тело функции.
```

<a id="sym-339859"></a>

## UE::UAF::Editor::FOutlinerCommands::RegisterCommands

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerCommands.h, строка 20 · prototype

```
void UE::UAF::Editor::FOutlinerCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0340.md#sym-339857)

<a id="sym-339860"></a>

## UE::UAF::Editor::FVariableDragDropOp::New

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.cpp, строка 18 · function

```
TSharedPtr<FVariableDragDropOp> UE::UAF::Editor::FVariableDragDropOp::New(TSharedPtr<FAnimNextSchemaAction_Variable> InAction,TSharedPtr<FVariablesOutlinerEntryItem> InEntry)
```

AST · строки 18–25

```
20 Объявляет — TSharedPtr<FVariableDragDropOp> NewOp = MakeShared<FVariableDragDropOp>();
21 Записывает в NewOp->WeakItem значение InEntry
22 Записывает в NewOp->SourceAction значение InAction
23 Вызывает NewOp->Construct()
24 Возвращает NewOp
```

<a id="sym-339861"></a>

## UE::UAF::Editor::FVariableDragDropOp::GetAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.cpp, строка 27 · function

```
TSharedPtr<FAnimNextSchemaAction_Variable> UE::UAF::Editor::FVariableDragDropOp::GetAction() const
```

AST · строки 27–35

```
29 Если (SourceAction.IsValid())
31   Возвращает StaticCastSharedPtr<FAnimNextSchemaAction_Variable>(SourceAction)
34 Возвращает nullptr
```

<a id="sym-339862"></a>

## UE::UAF::Editor::FFunctionDragDropOp::New

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.cpp, строка 37 · function

```
TSharedPtr<FFunctionDragDropOp> UE::UAF::Editor::FFunctionDragDropOp::New(TSharedPtr<FAnimNextSchemaAction_Function> InAction,TSharedPtr<FFunctionsOutlinerEntryItem> InEntry)
```

AST · строки 37–44

```
39 Объявляет — TSharedPtr<FFunctionDragDropOp> NewOp = MakeShared<FFunctionDragDropOp>();
40 Записывает в NewOp->WeakItem значение InEntry
41 Записывает в NewOp->SourceAction значение InAction
42 Вызывает NewOp->Construct()
43 Возвращает NewOp
```

<a id="sym-339863"></a>

## UE::UAF::Editor::FFunctionDragDropOp::GetDefaultStatusSymbol

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.cpp, строка 46 · function

```
void UE::UAF::Editor::FFunctionDragDropOp::GetDefaultStatusSymbol(const FSlateBrush * & PrimaryBrushOut,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut) const
```

AST · строки 46–55

```
48 Если (SourceAction.IsValid())
50   Записывает в PrimaryBrushOut значение StaticCastSharedPtr<FAnimNextSchemaAction_Function>(SourceAction)->GetIconBrush()
51   Записывает в IconColorOut значение StaticCastSharedPtr<FAnimNextSchemaAction_Function>(SourceAction)->GetIconColor()
53 Записывает в SecondaryBrushOut значение nullptr
54 Записывает в SecondaryColorOut значение FSlateColor::UseForeground()
```

<a id="sym-339864"></a>

## UE::UAF::Editor::FVariableDragDropOp::DroppedOnPin

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.cpp, строка 57 · function

```
FReply UE::UAF::Editor::FVariableDragDropOp::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

AST · строки 57–138

```
59 Объявляет — TSharedPtr<FAnimNextSchemaAction_Variable> SourceVariableAction = GetAction();
60 Если (SourceVariableAction.IsValid())
62   Объявляет — UEdGraphPin* Pin = GetHoveredPin();
63   Объявляет — const URigVMEdGraph* RigVMEdGraph = Cast<URigVMEdGraph>(GetHoveredGraph());
64   Если (RigVMEdGraph && Pin)
67     Объявляет — FRigVMExternalVariable CreatedExternalVariable;
68     Если (TSharedPtr<FVariablesOutlinerEntryItem> VariablesItem = WeakItem.Pin())
70       Если (const IUAFRigVMVariableInterface* Variable = Cast<IUAFRigVMVariableInterface>(VariablesItem->WeakEntry.Get()))
72         Если (const UPropertyBag* PropertyBag = Variable->GetPropertyBag().GetPropertyBagStruct())
74           Объявляет — const TConstArrayView<FPropertyBagPropertyDesc> VariableDescs = PropertyBag->GetPropertyDescs();
75           Если (VariableDescs.Num() != 0)
77             Объявляет — uint8* Container = const_cast<uint8*>(Variable->GetPropertyBag().GetValue().GetMemory());
78             Перебор — for(const FPropertyBagPropertyDesc& Desc : VariableDescs)
80               Объявляет — FRigVMExternalVariable ExternalVariable = FRigVMExternalVariable::Make(Desc.ID, Desc.CachedProperty, Container);
81               Если (!ExternalVariable.IsValid())
83                 Переходит к следующей итерации — continue;
86               Записывает в CreatedExternalVariable значение MoveTemp(ExternalVariable)
87               Выходит из ближайшего цикла или switch — break;
92       Иначе
92         Если (const FProperty* Property = VariablesItem->PropertyPath.Get())
94           Записывает в CreatedExternalVariable значение FRigVMExternalVariable::Make(FGuid(), Property, nullptr)
98     Если (CreatedExternalVariable.IsValid(true))
100       Если (const URigVMEdGraph* Graph = Cast<URigVMEdGraph>(GetHoveredGraph()))
102         Объявляет — const URigVMGraph* ModelGraph = Graph->GetModel();
103         Объявляет — const URigVMPin* ModelPin = ModelGraph ? ModelGraph->FindPin(Pin->GetName()) : nullptr;
104         Если (ModelPin && ModelPin->CanBeBoundToVariable(CreatedExternalVariable))
106           Если (URigVMController* Controller = Graph->GetController())
108             Объявляет — FScopedTransaction Transaction(LOCTEXT("LinkVariableToPin", "Link Variable to Node Pin"));
109             Вызывает Controller->OpenUndoBracket(TEXT("Link Variable to Pin"))
111             Объявляет — FAnimNextSchemaAction_Variable Action = *SourceVariableAction.Get();
112             Вызывает Action.SetVariableAccessorChoice(FAnimNextSchemaAction_Variable::EVariableAccessorChoice::Get)
114             Объявляет — TArray<UEdGraphPin*> DummyPins;
115             Вызывает DummyPins.Add(Pin)
116             Если (const URigVMEdGraphNode* RigVMEdNode = Cast<URigVMEdGraphNode>(Action.PerformAction(GetHoveredGraph(), DummyPins, GraphPosition)))
118               Объявляет — const URigVMNode* ModelNode = RigVMEdNode->GetModelNode();
119               Объявляет — const URigVMPin* VariableNodePin = ModelNode ? ModelNode->FindPin(TEXT("Value")) : nullptr;
120               Если (VariableNodePin)
122                 Вызывает Controller->AddLink(VariableNodePin->GetPinPath(), ModelPin->GetPinPath(), true)
124                 Вызывает Controller->CloseUndoBracket()
125                 Возвращает FReply::Handled()
129             Вызывает Controller->CancelUndoBracket()
137 Возвращает FGraphSchemaActionDragDropAction::DroppedOnPin(ScreenPosition, GraphPosition)
```

<a id="sym-339865"></a>

## UE::UAF::Editor::FFunctionDragDropOp::GetAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.cpp, строка 140 · function

```
TSharedPtr<FAnimNextSchemaAction_Function> UE::UAF::Editor::FFunctionDragDropOp::GetAction() const
```

AST · строки 140–148

```
142 Если (SourceAction.IsValid())
144   Возвращает StaticCastSharedPtr<FAnimNextSchemaAction_Function>(SourceAction)
147 Возвращает nullptr
```

<a id="sym-339866"></a>

## UE::UAF::Editor::FVariableDragDropOp::GetDefaultStatusSymbol

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.cpp, строка 150 · function

```
void UE::UAF::Editor::FVariableDragDropOp::GetDefaultStatusSymbol(const FSlateBrush * & PrimaryBrushOut,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut) const
```

AST · строки 150–159

```
152 Если (SourceAction.IsValid())
154   Записывает в PrimaryBrushOut значение StaticCastSharedPtr<FAnimNextSchemaAction_Variable>(SourceAction)->GetIconBrush()
155   Записывает в IconColorOut значение StaticCastSharedPtr<FAnimNextSchemaAction_Variable>(SourceAction)->GetIconColor()
157 Записывает в SecondaryBrushOut значение nullptr
158 Записывает в SecondaryColorOut значение FSlateColor::UseForeground()
```

<a id="sym-339867"></a>

## UE::UAF::Editor::FCategoryDragDropOp::New

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.cpp, строка 161 · function

```
TSharedPtr<FCategoryDragDropOp> UE::UAF::Editor::FCategoryDragDropOp::New(TSharedPtr<FOutlinerCategoryItem> InEntry)
```

AST · строки 161–171

```
163 Объявляет — TSharedPtr<FCategoryDragDropOp> NewOp = MakeShared<FCategoryDragDropOp>();
164 Записывает в NewOp->WeakItem значение InEntry
166 Записывает в NewOp->CurrentHoverText значение FText::FromString(InEntry->CategoryName)
167 Вызывает NewOp->SetupDefaults()
168 Вызывает NewOp->Construct()
170 Возвращает NewOp
```

<a id="sym-339868"></a>

## UE::UAF::Editor::FVariableDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.h, строка 22 · prototype

```
UE::UAF::Editor::FVariableDragDropOp::DRAG_DROP_OPERATOR_TYPE(FVariableDragDropOp,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-339869"></a>

## UE::UAF::Editor::FVariableDragDropOp::GetDefaultStatusSymbol

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.h, строка 27 · prototype

```
void UE::UAF::Editor::FVariableDragDropOp::GetDefaultStatusSymbol(const FSlateBrush * & PrimaryBrushOut,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339866)

Комментарий исходника

```
FGraphSchemaActionDragDropAction interface
```

<a id="sym-339870"></a>

## UE::UAF::Editor::FVariableDragDropOp::DroppedOnPin

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.h, строка 28 · prototype

```
FReply UE::UAF::Editor::FVariableDragDropOp::DroppedOnPin(const FVector2f & ScreenPosition,const FVector2f & GraphPosition)
```

[Разбор связанной реализации](symbols-0340.md#sym-339864)

<a id="sym-339871"></a>

## UE::UAF::Editor::FVariableDragDropOp::GetAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.h, строка 30 · prototype

```
TSharedPtr<FAnimNextSchemaAction_Variable> UE::UAF::Editor::FVariableDragDropOp::GetAction() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339861)

<a id="sym-339872"></a>

## UE::UAF::Editor::FFunctionDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.h, строка 38 · prototype

```
UE::UAF::Editor::FFunctionDragDropOp::DRAG_DROP_OPERATOR_TYPE(FFunctionDragDropOp,FGraphSchemaActionDragDropAction)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-339873"></a>

## UE::UAF::Editor::FFunctionDragDropOp::GetDefaultStatusSymbol

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.h, строка 43 · prototype

```
void UE::UAF::Editor::FFunctionDragDropOp::GetDefaultStatusSymbol(const FSlateBrush * & PrimaryBrushOut,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339863)

Комментарий исходника

```
FGraphSchemaActionDragDropAction interface
```

<a id="sym-339874"></a>

## UE::UAF::Editor::FFunctionDragDropOp::GetAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.h, строка 45 · prototype

```
TSharedPtr<FAnimNextSchemaAction_Function> UE::UAF::Editor::FFunctionDragDropOp::GetAction() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339865)

<a id="sym-339875"></a>

## UE::UAF::Editor::FCategoryDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerDragDropOps.h, строка 53 · prototype

```
UE::UAF::Editor::FCategoryDragDropOp::DRAG_DROP_OPERATOR_TYPE(FCategoryDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-339876"></a>

## UE::UAF::Editor::FOutlinerEntryItem::FOutlinerEntryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItem.cpp, строка 12 · function

```
UE::UAF::Editor::FOutlinerEntryItem::FOutlinerEntryItem(FSceneOutlinerTreeItemType InType,const FItemData & InItemData)
```

AST · строки 12–12

```
12 Инициализирует — : FOutlinerItem(InType, InItemData)
12 Пустое тело функции.
```

<a id="sym-339877"></a>

## UE::UAF::Editor::FOutlinerEntryItem::GenerateLabelWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItem.cpp, строка 14 · function

```
TSharedRef<SWidget> UE::UAF::Editor::FOutlinerEntryItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

AST · строки 14–19

```
16 Объявляет — TSharedRef<SOutlinerEntryLabel> LabelWidget = SNew(SOutlinerEntryLabel, *this, Outliner, InRow);
17 Вызывает RenameRequestEvent.BindSP(LabelWidget->TextBlock.Get(), &SInlineEditableTextBlock::EnterEditingMode)
18 Возвращает LabelWidget
```

<a id="sym-339878"></a>

## UE::UAF::Editor::FOutlinerEntryItem::FOutlinerEntryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItem.h, строка 16 · prototype

```
UE::UAF::Editor::FOutlinerEntryItem::FOutlinerEntryItem(FSceneOutlinerTreeItemType InType,const FItemData & InItemData)
```

[Разбор связанной реализации](symbols-0340.md#sym-339876)

<a id="sym-339879"></a>

## UE::UAF::Editor::FOutlinerEntryItem::~FOutlinerEntryItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItem.h, строка 17 · function

```
UE::UAF::Editor::FOutlinerEntryItem::~FOutlinerEntryItem()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-339880"></a>

## UE::UAF::Editor::FOutlinerEntryItem::GenerateLabelWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItem.h, строка 19 · prototype

```
TSharedRef<SWidget> UE::UAF::Editor::FOutlinerEntryItem::GenerateLabelWidget(ISceneOutliner & Outliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

[Разбор связанной реализации](symbols-0340.md#sym-339877)

<a id="sym-339881"></a>

## UE::UAF::Editor::FOutlinerEntryItem::IsReadOnly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItem.h, строка 21 · prototype

```
bool UE::UAF::Editor::FOutlinerEntryItem::IsReadOnly() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-339882"></a>

## UE::UAF::Editor::FOutlinerEntryItem::SetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItem.h, строка 22 · prototype

```
void UE::UAF::Editor::FOutlinerEntryItem::SetAccessSpecifier(const EAnimNextExportAccessSpecifier & InSpecifier) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-339883"></a>

## UE::UAF::Editor::FOutlinerEntryItem::GetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItem.h, строка 23 · prototype

```
EAnimNextExportAccessSpecifier UE::UAF::Editor::FOutlinerEntryItem::GetAccessSpecifier() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-339884"></a>

## UE::UAF::Editor::FOutlinerEntryItem::CanSetAccessSpecifier

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItem.h, строка 24 · prototype

```
bool UE::UAF::Editor::FOutlinerEntryItem::CanSetAccessSpecifier() const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-339885"></a>

## UE::UAF::Editor::FOutlinerEntryItem::GetCategoryPath

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItem.h, строка 25 · prototype

```
FStringView UE::UAF::Editor::FOutlinerEntryItem::GetCategoryPath() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-339886"></a>

## UE::UAF::Editor::FOutlinerEntryItem::GetItemIconAndColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItem.h, строка 26 · function

```
void UE::UAF::Editor::FOutlinerEntryItem::GetItemIconAndColor(const FSlateBrush * & OutIcon,FSlateColor & OutColor) const
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-339887"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.cpp, строка 12 · function

```
void UE::UAF::Editor::SOutlinerEntryLabel::Construct(const FArguments & InArgs,FOutlinerEntryItem & InTreeItem,ISceneOutliner & SceneOutliner,const STableRow<FSceneOutlinerTreeItemPtr> & InRow)
```

AST · строки 12–78

```
15 Записывает в WeakSceneOutliner значение StaticCastSharedRef<ISceneOutliner>(SceneOutliner.AsShared())
16 Записывает в TreeItem значение StaticCastSharedRef<FOutlinerEntryItem>(InTreeItem.AsShared())
18 Объявляет — TSharedRef<SWidget> IconWidget = SNew(SImage) .Image_Lambda([this]() -> const FSlateBrush* { const FSlateBrush* Brush = nullptr; if (TreeItem.IsValid()) { FSlateColor Color; TreeItem.Pin()->GetItemIconAndColor(Brush, Color); } return Brush; }) .ColorAndOpacity_Lambda([this]() { FSlateColor Color = GetForegroundColor(); if (TreeItem.IsValid()) { const FSlateBrush* Brush = nullptr; TreeItem.Pin()->GetItemIconAndColor(Brush, Color); } return Color; }) .Visibility_Lambda([this]() { const FSlateBrush* Brush = nullptr; if (TreeItem.IsValid()) { FSlateColor Color; TreeItem.Pin()->GetItemIconAndColor(Brush, Color); } return Brush != nullptr ? EVisibility::Visible : EVisibility::Collapsed; });
54 Операция — ChildSlot [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f) [ IconWidget ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(2.0f, 2.0f) [ SAssignNew(TextBlock, SInlineEditableTextBlock) .IsReadOnly(this, &SOutlinerEntryLabel::IsReadOnly) .Text(this, &SOutlinerEntryLabel::GetDisplayText) .HighlightText(SceneOutliner.GetFilterHighlightText()) .ColorAndOpacity(this, &SOutlinerEntryLabel::GetForegroundColor) .OnTextCommitted(this, &SOutlinerEntryLabel::OnTextCommited) .OnVerifyTextChanged(this, &SOutlinerEntryLabel::OnVerifyTextChanged) ] ]
```

<a id="sym-339888"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::Construct::__anon099e43660102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.cpp, строка 20 · function

```
const FSlateBrush * UE::UAF::Editor::SOutlinerEntryLabel::Construct::__anon099e43660102()
```

Лямбда AST · строки 20–29

```
19 Захват лямбды — [this]
21 Объявляет — const FSlateBrush* Brush = nullptr;
22 Если (TreeItem.IsValid())
24   Объявляет — FSlateColor Color;
25   Вызывает TreeItem.Pin()->GetItemIconAndColor(Brush, Color)
28 Возвращает Brush
```

<a id="sym-339889"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::Construct::__anon099e43660202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.cpp, строка 31 · function

```
UE::UAF::Editor::SOutlinerEntryLabel::Construct::__anon099e43660202()
```

Лямбда AST · строки 31–40

```
30 Захват лямбды — [this]
32 Объявляет — FSlateColor Color = GetForegroundColor();
33 Если (TreeItem.IsValid())
35   Объявляет — const FSlateBrush* Brush = nullptr;
36   Вызывает TreeItem.Pin()->GetItemIconAndColor(Brush, Color)
39 Возвращает Color
```

<a id="sym-339890"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::Construct::__anon099e43660302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.cpp, строка 42 · function

```
UE::UAF::Editor::SOutlinerEntryLabel::Construct::__anon099e43660302()
```

Лямбда AST · строки 42–52

```
41 Захват лямбды — [this]
44 Объявляет — const FSlateBrush* Brush = nullptr;
45 Если (TreeItem.IsValid())
47   Объявляет — FSlateColor Color;
48   Вызывает TreeItem.Pin()->GetItemIconAndColor(Brush, Color)
51 Возвращает Brush != nullptr ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-339891"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::GetDirtyTooltipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.cpp, строка 80 · function

```
FText UE::UAF::Editor::SOutlinerEntryLabel::GetDirtyTooltipText() const
```

AST · строки 80–98

```
82 Если (const TSharedPtr<FOutlinerEntryItem> Item = TreeItem.Pin())
84   Объявляет — FTextBuilder TextBuilder;
85   Вызывает TextBuilder.AppendLine(LOCTEXT("ModifiedTooltip", "Modified"))
87   Если (const UPackage* ExternalPackage = Item->GetPackage())
89     Если (ExternalPackage && ExternalPackage->IsDirty())
91       Вызывает TextBuilder.AppendLine(FText::FromName(ExternalPackage->GetFName()))
95   Возвращает TextBuilder.ToText()
97 Возвращает FText::GetEmpty()
```

<a id="sym-339892"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::GetDirtyImageBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.cpp, строка 100 · function

```
const FSlateBrush * UE::UAF::Editor::SOutlinerEntryLabel::GetDirtyImageBrush() const
```

AST · строки 100–116

```
102 Если (const TSharedPtr<FOutlinerEntryItem> Item = TreeItem.Pin())
104   Если (const UPackage* ExternalPackage = Item->GetPackage())
106     Объявляет — bool bIsDirty = false;
107     Если (ExternalPackage && ExternalPackage->IsDirty())
109       Записывает в bIsDirty значение true
112     Возвращает bIsDirty ? FAppStyle::GetBrush("Icons.DirtyBadge") : nullptr
115 Возвращает nullptr
```

<a id="sym-339893"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.cpp, строка 118 · function

```
FText UE::UAF::Editor::SOutlinerEntryLabel::GetDisplayText() const
```

AST · строки 118–125

```
120 Если (const TSharedPtr<FOutlinerEntryItem> Item = TreeItem.Pin())
122   Возвращает FText::FromString(Item->GetDisplayString())
124 Возвращает FText()
```

<a id="sym-339894"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::OnTextCommited

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.cpp, строка 127 · function

```
void UE::UAF::Editor::SOutlinerEntryLabel::OnTextCommited(const FText & InLabel,ETextCommit::Type InCommitInfo) const
```

AST · строки 127–136

```
129 Если (InCommitInfo == ETextCommit::OnEnter)
131   Если (const TSharedPtr<FOutlinerEntryItem> Item = TreeItem.Pin())
133     Вызывает Item->Rename(InLabel)
```

<a id="sym-339895"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::OnVerifyTextChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.cpp, строка 138 · function

```
bool UE::UAF::Editor::SOutlinerEntryLabel::OnVerifyTextChanged(const FText & InLabel,FText & OutErrorMessage) const
```

AST · строки 138–145

```
140 Если (const TSharedPtr<FOutlinerEntryItem> Item = TreeItem.Pin())
142   Возвращает Item->ValidateName(InLabel, OutErrorMessage)
144 Возвращает false
```

<a id="sym-339896"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::IsReadOnly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.cpp, строка 147 · function

```
bool UE::UAF::Editor::SOutlinerEntryLabel::IsReadOnly() const
```

AST · строки 147–154

```
149 Если (const TSharedPtr<FOutlinerEntryItem> Item = TreeItem.Pin())
151   Возвращает Item->IsReadOnly()
153 Возвращает false
```

<a id="sym-339897"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::GetForegroundColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.cpp, строка 156 · function

```
FSlateColor UE::UAF::Editor::SOutlinerEntryLabel::GetForegroundColor() const
```

AST · строки 156–164

```
158 Объявляет — TOptional<FLinearColor> BaseColor;
159 Если (TSharedPtr<FOutlinerEntryItem> SharedItem = TreeItem.Pin())
161   Записывает в BaseColor значение FSceneOutlinerCommonLabelData::GetForegroundColor(*SharedItem)
163 Возвращает BaseColor.IsSet() ? BaseColor.GetValue() : FSlateColor::UseForeground()
```

<a id="sym-339898"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.h, строка 16 · function

```
UE::UAF::Editor::SOutlinerEntryLabel::SLATE_BEGIN_ARGS(SOutlinerEntryLabel)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-339899"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::SLATE_END_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.h, строка 17 · prototype

```
UE::UAF::Editor::SOutlinerEntryLabel::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-339900"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::GetForegroundColor

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.h, строка 21 · prototype

```
FSlateColor UE::UAF::Editor::SOutlinerEntryLabel::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339897)

<a id="sym-339901"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::GetDirtyTooltipText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.h, строка 23 · prototype

```
FText UE::UAF::Editor::SOutlinerEntryLabel::GetDirtyTooltipText() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339891)

<a id="sym-339902"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::GetDirtyImageBrush

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.h, строка 24 · prototype

```
const FSlateBrush * UE::UAF::Editor::SOutlinerEntryLabel::GetDirtyImageBrush() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339892)

<a id="sym-339903"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::GetDisplayText

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.h, строка 25 · prototype

```
FText UE::UAF::Editor::SOutlinerEntryLabel::GetDisplayText() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339893)

<a id="sym-339904"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::OnTextCommited

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.h, строка 26 · prototype

```
void UE::UAF::Editor::SOutlinerEntryLabel::OnTextCommited(const FText & InLabel,ETextCommit::Type InCommitInfo) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339894)

<a id="sym-339905"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::OnVerifyTextChanged

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.h, строка 27 · prototype

```
bool UE::UAF::Editor::SOutlinerEntryLabel::OnVerifyTextChanged(const FText & InLabel,FText & OutErrorMessage) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339895)

<a id="sym-339906"></a>

## UE::UAF::Editor::SOutlinerEntryLabel::IsReadOnly

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerEntryItemWidget.h, строка 28 · prototype

```
bool UE::UAF::Editor::SOutlinerEntryLabel::IsReadOnly() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339896)

<a id="sym-339907"></a>

## UE::UAF::Editor::FOutlinerHierarchy::FOutlinerHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerHierarchy.cpp, строка 23 · function

```
UE::UAF::Editor::FOutlinerHierarchy::FOutlinerHierarchy(ISceneOutlinerMode * Mode)
```

AST · строки 23–23

```
23 Инициализирует — : ISceneOutlinerHierarchy(Mode)
23 Пустое тело функции.
```

<a id="sym-339908"></a>

## UE::UAF::Editor::FOutlinerHierarchy::CreateItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerHierarchy.cpp, строка 25 · function

```
void UE::UAF::Editor::FOutlinerHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

AST · строки 25–44

```
27 Объявляет — TArray<TSoftObjectPtr<UUAFRigVMAsset>> Assets;
28 Вызывает static_cast<FCommonOutlinerMode* const>(Mode)->GetAssets(Assets)
30 Вызывает WeakProcessedAssets.Reset()
31 Вызывает WeakProcessedStructs.Reset()
33 Если (Assets.Num())
35   Объявляет — const int32 NumAssets = Assets.Num();
36   Цикл — for(int32 Index = 0; Index < NumAssets; Index++)
38     Объявляет — const TSoftObjectPtr<UUAFRigVMAsset>& SoftAsset = Assets[Index];
40     Объявляет — TArray<const FSoftObjectPath> SharedVariableSourcePaths;
41     Вызывает ProcessAsset(SoftAsset, (NumAssets - Index), OutItems, SharedVariableSourcePaths)
```

<a id="sym-339909"></a>

## UE::UAF::Editor::FOutlinerHierarchy::ProcessAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerHierarchy.cpp, строка 46 · function

```
void UE::UAF::Editor::FOutlinerHierarchy::ProcessAsset(const TSoftObjectPtr<UUAFRigVMAsset> & InSoftAsset,int32 Depth,TArray<FSceneOutlinerTreeItemPtr> & OutItems,TArray<const FSoftObjectPath> & OutSharedVariableSourcePaths) const
```

AST · строки 46–82

```
48 Объявляет — UUAFRigVMAsset* Asset = InSoftAsset.Get();
49 Если (Asset == nullptr)
51   Завершает вызов без значения
54 Объявляет — const UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset);
55 Если (EditorData == nullptr)
57   Завершает вызов без значения
60 Если (WeakProcessedAssets.Contains(Asset))
62   Завершает вызов без значения
65 Вызывает WeakProcessedAssets.Add(Asset)
67 Вызывает UE_CLOGF(GOutputHierarchyDebugInformationCvar.GetValueOnAnyThread(),LogAnimation, Warning, "ProcessAsset: %ls %i", *InSoftAsset.GetAssetName(), Depth)
70 Объявляет — const int32 AssetDepth = Asset->GetClass() && Asset->GetClass() == UUAFSharedVariables::StaticClass() ? 0 : Depth;
72 Объявляет — TArray<const FSoftObjectPath> SharedAssetPaths;
73 Вызывает RetrieveSharedAssetPaths(Asset, SharedAssetPaths)
74 Если (const FSceneOutlinerTreeItemPtr AssetItem = Mode->CreateItemFor<FOutlinerAssetItem>(FOutlinerAssetItem::FItemData{InSoftAsset, AssetDepth, SharedAssetPaths}))
76   Вызывает OutItems.Add(AssetItem)
78   Вызывает UE_CLOGF(GOutputHierarchyDebugInformationCvar.GetValueOnAnyThread(), LogAnimation, Warning, "* FOutlinerAssetItem: %ls %i", *InSoftAsset.GetAssetName(), AssetDepth)
81 Вызывает CreateItemsForAsset(EditorData, OutItems)
```

<a id="sym-339910"></a>

## UE::UAF::Editor::FOutlinerHierarchy::RetrieveSharedAssetPaths

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerHierarchy.cpp, строка 84 · function

```
void UE::UAF::Editor::FOutlinerHierarchy::RetrieveSharedAssetPaths(const TSoftObjectPtr<UUAFRigVMAsset> & InSoftAsset,TArray<const FSoftObjectPath> & OutSharedVariableSourcePaths) const
```

AST · строки 84–133

```
86 Объявляет — UUAFRigVMAsset* Asset = InSoftAsset.Get();
87 Если (Asset == nullptr)
89   Завершает вызов без значения
92 Объявляет — const UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(Asset);
93 Если (EditorData == nullptr)
95   Завершает вызов без значения
98 Объявляет — TArray<FSceneOutlinerTreeItemPtr> ParentItems;
99 Вызывает EditorData->ForEachEntryOfType<UUAFSharedVariablesEntry>([this, &OutSharedVariableSourcePaths](const UUAFSharedVariablesEntry* InSharedVariablesEntry) { switch (InSharedVariablesEntry->Type) { case EAnimNextSharedVariablesType::Asset: { if (const UUAFSharedVariables* SharedVariables = InSharedVariablesEntry->GetAsset()) { OutSharedVariableSourcePaths.Add(SharedVariables); } } break; case EAnimNextSharedVariablesType::Struct: { if (const UScriptStruct* Struct = InSharedVariablesEntry->GetStruct()) { OutSharedVariableSourcePaths.Add(Struct); } } break; case EAnimNextSharedVariablesType::RigVMAsset: { if (const TScriptInterface<const IRigVMRuntimeAssetInterface>& RigVMAsset = InSharedVariablesEntry->GetRigVMAsset()) { OutSharedVariableSourcePaths.Add(RigVMAsset.GetObject()); } } break; } return true; })
```

<a id="sym-339911"></a>

## UE::UAF::Editor::FOutlinerHierarchy::RetrieveSharedAssetPaths::__anon794115600102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerHierarchy.cpp, строка 100 · function

```
UE::UAF::Editor::FOutlinerHierarchy::RetrieveSharedAssetPaths::__anon794115600102(const UUAFSharedVariablesEntry* InSharedVariablesEntry)
```

Лямбда AST · строки 100–132

```
99 Захват лямбды — [this, &OutSharedVariableSourcePaths]
101 Выбор ветви — switch (InSharedVariablesEntry->Type)
103   Ветка EAnimNextSharedVariablesType::Asset
105     Если (const UUAFSharedVariables* SharedVariables = InSharedVariablesEntry->GetAsset())
107       Вызывает OutSharedVariableSourcePaths.Add(SharedVariables)
110     Выходит из ближайшего цикла или switch — break;
112   Ветка EAnimNextSharedVariablesType::Struct
114     Если (const UScriptStruct* Struct = InSharedVariablesEntry->GetStruct())
116       Вызывает OutSharedVariableSourcePaths.Add(Struct)
119     Выходит из ближайшего цикла или switch — break;
121   Ветка EAnimNextSharedVariablesType::RigVMAsset
123     Если (const TScriptInterface<const IRigVMRuntimeAssetInterface>& RigVMAsset = InSharedVariablesEntry->GetRigVMAsset())
125       Вызывает OutSharedVariableSourcePaths.Add(RigVMAsset.GetObject())
128     Выходит из ближайшего цикла или switch — break;
131 Возвращает true
```

<a id="sym-339912"></a>

## UE::UAF::Editor::FOutlinerHierarchy::FOutlinerHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerHierarchy.h, строка 19 · prototype

```
UE::UAF::Editor::FOutlinerHierarchy::FOutlinerHierarchy(ISceneOutlinerMode * Mode)
```

[Разбор связанной реализации](symbols-0340.md#sym-339907)

<a id="sym-339913"></a>

## UE::UAF::Editor::FOutlinerHierarchy::FOutlinerHierarchy

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerHierarchy.h, строка 20 · prototype

```
UE::UAF::Editor::FOutlinerHierarchy::FOutlinerHierarchy(const FOutlinerHierarchy &)
```

Явное объявление · строки 20–20

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-339914"></a>

## UE::UAF::Editor::FOutlinerHierarchy::operator =

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerHierarchy.h, строка 21 · prototype

```
FOutlinerHierarchy & UE::UAF::Editor::FOutlinerHierarchy::operator =(const FOutlinerHierarchy &)
```

Явное объявление · строки 21–21

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-339915"></a>

## UE::UAF::Editor::FOutlinerHierarchy::CreateItems

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerHierarchy.h, строка 24 · prototype

```
void UE::UAF::Editor::FOutlinerHierarchy::CreateItems(TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339908)

Комментарий исходника

```
Begin ISceneOutlinerHierarchy overrides
```

<a id="sym-339916"></a>

## UE::UAF::Editor::FOutlinerHierarchy::CreateChildren

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerHierarchy.h, строка 25 · function

```
void UE::UAF::Editor::FOutlinerHierarchy::CreateChildren(const FSceneOutlinerTreeItemPtr & Item,TArray<FSceneOutlinerTreeItemPtr> & OutChildren) const
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-339917"></a>

## UE::UAF::Editor::FOutlinerHierarchy::CreateItemsForAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerHierarchy.h, строка 26 · prototype

```
void UE::UAF::Editor::FOutlinerHierarchy::CreateItemsForAsset(const UUAFRigVMAssetEditorData * EditorData,TArray<FSceneOutlinerTreeItemPtr> & OutItems) const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-339918"></a>

## UE::UAF::Editor::FOutlinerHierarchy::ProcessAsset

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerHierarchy.h, строка 29 · prototype

```
void UE::UAF::Editor::FOutlinerHierarchy::ProcessAsset(const TSoftObjectPtr<UUAFRigVMAsset> & InSoftAsset,int32 Depth,TArray<FSceneOutlinerTreeItemPtr> & OutItems,TArray<const FSoftObjectPath> & OutSharedVariableSourcePaths) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339909)

<a id="sym-339919"></a>

## UE::UAF::Editor::FOutlinerHierarchy::RetrieveSharedAssetPaths

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerHierarchy.h, строка 30 · prototype

```
void UE::UAF::Editor::FOutlinerHierarchy::RetrieveSharedAssetPaths(const TSoftObjectPtr<UUAFRigVMAsset> & InSoftAsset,TArray<const FSoftObjectPath> & OutSharedVariableSourcePaths) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339910)

<a id="sym-339920"></a>

## UE::UAF::Editor::FOutlinerItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerItem.cpp, строка 13 · function

```
FString UE::UAF::Editor::FOutlinerItem::GetPackageName() const
```

AST · строки 13–21

```
15 Если (UUAFRigVMAsset* Owner = WeakOwner.Get())
17   Возвращает Owner->GetPackage()->GetName()
20 Возвращает ISceneOutlinerTreeItem::GetPackageName()
```

<a id="sym-339921"></a>

## UE::UAF::Editor::FOutlinerItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerItem.cpp, строка 23 · function

```
bool UE::UAF::Editor::FOutlinerItem::IsValid() const
```

AST · строки 23–26

```
25 Возвращает WeakOwner.Get() != nullptr
```

<a id="sym-339922"></a>

## UE::UAF::Editor::FOutlinerItem::GetPackage

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerItem.cpp, строка 28 · function

```
UPackage * UE::UAF::Editor::FOutlinerItem::GetPackage() const
```

AST · строки 28–36

```
30 Если (UUAFRigVMAsset* Owner = WeakOwner.Get())
32   Возвращает Owner->GetPackage()
35 Возвращает nullptr
```

<a id="sym-339923"></a>

## UE::UAF::Editor::FOutlinerItem::FOutlinerItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerItem.h, строка 20 · function

```
UE::UAF::Editor::FOutlinerItem::FOutlinerItem(FSceneOutlinerTreeItemType InType,const FItemData & InItemData)
```

AST · строки 20–20

```
20 Инициализирует — : ISceneOutlinerTreeItem(InType), WeakOwner(InItemData.Asset), SortValue(InItemData.SortValue)
20 Пустое тело функции.
```

<a id="sym-339924"></a>

## UE::UAF::Editor::FOutlinerItem::GetPackageName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerItem.h, строка 23 · prototype

```
FString UE::UAF::Editor::FOutlinerItem::GetPackageName() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339920)

Комментарий исходника

```
Begin ISceneOutlinerTreeItem overrides
```

<a id="sym-339925"></a>

## UE::UAF::Editor::FOutlinerItem::IsValid

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerItem.h, строка 24 · prototype

```
bool UE::UAF::Editor::FOutlinerItem::IsValid() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339921)

<a id="sym-339926"></a>

## UE::UAF::Editor::FOutlinerItem::Rename

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerItem.h, строка 28 · function

```
void UE::UAF::Editor::FOutlinerItem::Rename(const FText & InNewName) const
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-339927"></a>

## UE::UAF::Editor::FOutlinerItem::ValidateName

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerItem.h, строка 30 · function

```
bool UE::UAF::Editor::FOutlinerItem::ValidateName(const FText & InNewName,FText & OutErrorMessage) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–30

```
30 Возвращает false
```

<a id="sym-339928"></a>

## UE::UAF::Editor::FOutlinerItem::GetPackage

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/OutlinerItem.h, строка 31 · prototype

```
UPackage * UE::UAF::Editor::FOutlinerItem::GetPackage() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339922)

<a id="sym-339929"></a>

## UE::UAF::Editor::SCommonOutliner::SetAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.cpp, строка 22 · function

```
void UE::UAF::Editor::SCommonOutliner::SetAssets(TConstArrayView<TSoftObjectPtr<UUAFRigVMAsset>> InAssets)
```

AST · строки 22–43

```
24 Перебор — for(const TSoftObjectPtr<UUAFRigVMAsset>& CurrentSoftAsset : Assets)
26   Если (UUAFRigVMAsset* CurrentAsset = CurrentSoftAsset.Get())
28     Вызывает UnregisterAssetDelegates(CurrentAsset)
32 Записывает в Assets значение InAssets
34 Перебор — for(const TSoftObjectPtr<UUAFRigVMAsset>& NewSoftAsset : InAssets)
36   Если (UUAFRigVMAsset* NewAsset = NewSoftAsset.Get())
38     Вызывает RegisterAssetDelegates(NewAsset)
42 Вызывает FullRefresh()
```

<a id="sym-339930"></a>

## UE::UAF::Editor::SCommonOutliner::UpdateAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.cpp, строка 45 · function

```
void UE::UAF::Editor::SCommonOutliner::UpdateAssets()
```

AST · строки 45–117

```
47 Объявляет — TArray<FSoftObjectPath> AssetsToAsyncLoad;
48 Объявляет — TArray<TSoftObjectPtr<UUAFRigVMAsset>> ExportAssets;
50 Объявляет — auto HandleAssetPath = [this, &AssetsToAsyncLoad, &ExportAssets](const FSoftObjectPath& Path) { ExportAssets.Add(TSoftObjectPtr<UUAFRigVMAsset>(Path)); if (Path.ResolveObject() == nullptr) { AssetsToAsyncLoad.Add(Path); } };
60 Если (FWorkspaceOutlinerAssetReferenceItemData::IsAssetReference(Export) || FWorkspaceOutlinerGroupItemData::IsGroupItem(Export) || FAnimNextCollapseGraphsOutlinerDataBase::IsCollapsedGraphBase(Export))
65   Объявляет — TArray<FSoftObjectPath> AssetPaths;
66   Вызывает Export.GetAssetPaths(AssetPaths)
68   Перебор — for (const FSoftObjectPath& Path : AssetPaths)
70     Вызывает HandleAssetPath(Path)
73 Иначе
75   Объявляет — const FSoftObjectPath FirstAssetPath = Export.GetFirstAssetPath();
76   Если (FirstAssetPath.IsAsset())
78     Вызывает HandleAssetPath(FirstAssetPath)
80   Иначе
80     Если (Export.HasData() && Export.GetData().GetScriptStruct()->IsChildOf(FAnimNextAssetEntryOutlinerData::StaticStruct()))
82       Объявляет — const FAnimNextAssetEntryOutlinerData& EntryData = Export.GetData().Get<FAnimNextAssetEntryOutlinerData>();
83       Если (EntryData.SoftEntryPtr.IsValid())
85         Если (UUAFRigVMAsset* Asset = EntryData.GetEntry()->GetTypedOuter<UUAFRigVMAsset>())
87           Вызывает HandleAssetPath(Asset)
93 Вызывает SetAssets(ExportAssets)
96 Перебор — for(const FSoftObjectPath& AssetPath : AssetsToAsyncLoad)
98   Объявляет — TWeakPtr<SCommonOutliner> WeakOutliner = StaticCastSharedRef<SCommonOutliner>(AsShared());
100   Вызывает AssetPath.LoadAsync(FLoadSoftObjectPathAsyncDelegate::CreateLambda([WeakOutliner](const FSoftObjectPath& InSoftObjectPath, UObject* InObject) { UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(InObject); if(Asset == nullptr) { return; } TSharedPtr<SCommonOutliner> PinnedVariablesOutliner = WeakOutliner.Pin(); if(!PinnedVariablesOutliner.IsValid()) { return; } PinnedVariablesOutliner->HandleAssetLoaded(InSoftObjectPath, Asset); }))
```

<a id="sym-339931"></a>

## UE::UAF::Editor::SCommonOutliner::UpdateAssets::__anonccef98fd0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.cpp, строка 51 · function

```
UE::UAF::Editor::SCommonOutliner::UpdateAssets::__anonccef98fd0102(const FSoftObjectPath& Path)
```

Лямбда AST · строки 51–58

```
50 Захват лямбды — [this, &AssetsToAsyncLoad, &ExportAssets]
52 Вызывает ExportAssets.Add(TSoftObjectPtr<UUAFRigVMAsset>(Path))
54 Если (Path.ResolveObject() == nullptr)
56   Вызывает AssetsToAsyncLoad.Add(Path)
```

<a id="sym-339932"></a>

## UE::UAF::Editor::SCommonOutliner::UpdateAssets::__anonccef98fd0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.cpp, строка 101 · function

```
UE::UAF::Editor::SCommonOutliner::UpdateAssets::__anonccef98fd0202(const FSoftObjectPath& InSoftObjectPath, UObject* InObject)
```

Лямбда AST · строки 101–115

```
100 Захват лямбды — [WeakOutliner]
102 Объявляет — UUAFRigVMAsset* Asset = Cast<UUAFRigVMAsset>(InObject);
103 Если (Asset == nullptr)
105   Завершает вызов без значения
108 Объявляет — TSharedPtr<SCommonOutliner> PinnedVariablesOutliner = WeakOutliner.Pin();
109 Если (!PinnedVariablesOutliner.IsValid())
111   Завершает вызов без значения
114 Вызывает PinnedVariablesOutliner->HandleAssetLoaded(InSoftObjectPath, Asset)
```

<a id="sym-339933"></a>

## UE::UAF::Editor::SCommonOutliner::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.cpp, строка 119 · function

```
void UE::UAF::Editor::SCommonOutliner::Construct(const FArguments & InArgs,const FSceneOutlinerInitializationOptions & InitOptions)
```

AST · строки 119–128

```
121 Записывает в BindAssetDelegate значение InArgs._BindAssetDelegate
122 Записывает в UnbindAssetDelegate значение InArgs._UnbindAssetDelegate
125 Вызывает ensure((BindAssetDelegate.IsBound() && UnbindAssetDelegate.IsBound()) || (!BindAssetDelegate.IsBound() && !UnbindAssetDelegate.IsBound()))
127 Вызывает SSceneOutliner::Construct(SSceneOutliner::FArguments(), InitOptions)
```

<a id="sym-339934"></a>

## UE::UAF::Editor::SCommonOutliner::SetExport

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.cpp, строка 130 · function

```
void UE::UAF::Editor::SCommonOutliner::SetExport(const FWorkspaceOutlinerItemExport & InExport)
```

AST · строки 130–135

```
132 Записывает в Export значение InExport
134 Вызывает UpdateAssets()
```

<a id="sym-339935"></a>

## UE::UAF::Editor::SCommonOutliner::HandleAssetLoaded

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.cpp, строка 137 · function

```
void UE::UAF::Editor::SCommonOutliner::HandleAssetLoaded(const FSoftObjectPath & InSoftObjectPath,UUAFRigVMAsset * InAsset)
```

AST · строки 137–145

```
139 Если (InAsset && Assets.Contains(TSoftObjectPtr<UUAFRigVMAsset>(InAsset)))
141   Вызывает RegisterAssetDelegates(InAsset)
143   Вызывает FullRefresh()
```

<a id="sym-339936"></a>

## UE::UAF::Editor::SCommonOutliner::RegisterAssetDelegates

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.cpp, строка 147 · function

```
void UE::UAF::Editor::SCommonOutliner::RegisterAssetDelegates(const UUAFRigVMAsset * InAsset)
```

AST · строки 147–167

```
150 Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(InAsset);
151 Если (EditorData != nullptr)
153   Вызывает BindAssetDelegate.ExecuteIfBound(EditorData)
155   Перебор — for (const TObjectPtr<UUAFRigVMAssetEntry>& Entry : EditorData->Entries)
157     Если (UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(Entry.Get()))
159       Если (TObjectPtr<const UUAFSharedVariables> SharedVariablesAsset = SharedVariablesEntry->GetAsset())
161         Вызывает RegisterAssetDelegates(SharedVariablesAsset)
162         Вызывает Assets.AddUnique(Cast<UUAFRigVMAsset>(const_cast<UUAFSharedVariables*>(SharedVariablesAsset.Get())))
```

<a id="sym-339937"></a>

## UE::UAF::Editor::SCommonOutliner::UnregisterAssetDelegates

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.cpp, строка 169 · function

```
void UE::UAF::Editor::SCommonOutliner::UnregisterAssetDelegates(const UUAFRigVMAsset * InAsset)
```

AST · строки 169–187

```
171 Объявляет — UUAFRigVMAssetEditorData* EditorData = UncookedOnly::FUtils::GetEditorData<UUAFRigVMAssetEditorData>(InAsset);
172 Если (EditorData != nullptr)
174   Вызывает UnbindAssetDelegate.ExecuteIfBound(EditorData)
176   Перебор — for (const TObjectPtr<UUAFRigVMAssetEntry>& Entry : EditorData->Entries)
178     Если (UUAFSharedVariablesEntry* SharedVariablesEntry = Cast<UUAFSharedVariablesEntry>(Entry.Get()))
180       Если (TObjectPtr<const UUAFSharedVariables> SharedVariablesAsset = SharedVariablesEntry->GetAsset())
182         Вызывает UnregisterAssetDelegates(SharedVariablesAsset)
```

<a id="sym-339938"></a>

## UE::UAF::Editor::SCommonOutliner::SetHighlightedItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.cpp, строка 189 · function

```
void UE::UAF::Editor::SCommonOutliner::SetHighlightedItem(FSceneOutlinerTreeItemPtr Item) const
```

AST · строки 189–192

```
191 Вызывает GetTreeView()->Private_SetItemHighlighted(Item, true)
```

<a id="sym-339939"></a>

## UE::UAF::Editor::SCommonOutliner::ClearHighlightedItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.cpp, строка 194 · function

```
void UE::UAF::Editor::SCommonOutliner::ClearHighlightedItem(FSceneOutlinerTreeItemPtr Item) const
```

AST · строки 194–197

```
196 Вызывает GetTreeView()->Private_SetItemHighlighted(Item, false)
```

<a id="sym-339940"></a>

## UE::UAF::Editor::SCommonOutliner::HasAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.cpp, строка 199 · function

```
bool UE::UAF::Editor::SCommonOutliner::HasAssets() const
```

AST · строки 199–202

```
201 Возвращает Assets.Num() > 0
```

<a id="sym-339941"></a>

## UE::UAF::Editor::SCommonOutliner::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.h, строка 31 · function

```
UE::UAF::Editor::SCommonOutliner::SLATE_BEGIN_ARGS(SCommonOutliner)
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-339942"></a>

## UE::UAF::Editor::SCommonOutliner::SLATE_EVENT

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.h, строка 32 · prototype

```
UE::UAF::Editor::SCommonOutliner::SLATE_EVENT(FAssetEditorDataDelegate,BindAssetDelegate)
```

[Одноимённые определения макроса](macros.md#macro-1810)

<a id="sym-339943"></a>

## UE::UAF::Editor::SCommonOutliner::SetExport

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.h, строка 38 · prototype

```
void UE::UAF::Editor::SCommonOutliner::SetExport(const FWorkspaceOutlinerItemExport & InExport)
```

[Разбор связанной реализации](symbols-0340.md#sym-339934)

<a id="sym-339944"></a>

## UE::UAF::Editor::SCommonOutliner::GetAssetsView

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.h, строка 39 · function

```
TConstArrayView<TSoftObjectPtr<UUAFRigVMAsset>> UE::UAF::Editor::SCommonOutliner::GetAssetsView() const
```

AST · строки 39–39

```
39 Возвращает Assets
```

<a id="sym-339945"></a>

## UE::UAF::Editor::SCommonOutliner::UpdateAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.h, строка 40 · prototype

```
void UE::UAF::Editor::SCommonOutliner::UpdateAssets()
```

[Разбор связанной реализации](symbols-0340.md#sym-339930)

<a id="sym-339946"></a>

## UE::UAF::Editor::SCommonOutliner::HasAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.h, строка 41 · prototype

```
bool UE::UAF::Editor::SCommonOutliner::HasAssets() const
```

[Разбор связанной реализации](symbols-0340.md#sym-339940)

<a id="sym-339947"></a>

## UE::UAF::Editor::SCommonOutliner::SetAssets

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.h, строка 44 · prototype

```
void UE::UAF::Editor::SCommonOutliner::SetAssets(TConstArrayView<TSoftObjectPtr<UUAFRigVMAsset>> InAssets)
```

[Разбор связанной реализации](symbols-0340.md#sym-339929)

<a id="sym-339948"></a>

## UE::UAF::Editor::SCommonOutliner::HandleAssetLoaded

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.h, строка 45 · prototype

```
void UE::UAF::Editor::SCommonOutliner::HandleAssetLoaded(const FSoftObjectPath & InSoftObjectPath,UUAFRigVMAsset * InAsset)
```

[Разбор связанной реализации](symbols-0340.md#sym-339935)

<a id="sym-339949"></a>

## UE::UAF::Editor::SCommonOutliner::SetHighlightedItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.h, строка 46 · prototype

```
void UE::UAF::Editor::SCommonOutliner::SetHighlightedItem(FSceneOutlinerTreeItemPtr Item) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339938)

<a id="sym-339950"></a>

## UE::UAF::Editor::SCommonOutliner::ClearHighlightedItem

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.h, строка 47 · prototype

```
void UE::UAF::Editor::SCommonOutliner::ClearHighlightedItem(FSceneOutlinerTreeItemPtr Item) const
```

[Разбор связанной реализации](symbols-0340.md#sym-339939)

<a id="sym-339951"></a>

## UE::UAF::Editor::SCommonOutliner::RegisterAssetDelegates

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.h, строка 48 · prototype

```
void UE::UAF::Editor::SCommonOutliner::RegisterAssetDelegates(const UUAFRigVMAsset * InAsset)
```

[Разбор связанной реализации](symbols-0340.md#sym-339936)

<a id="sym-339952"></a>

## UE::UAF::Editor::SCommonOutliner::UnregisterAssetDelegates

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/Outliner/SCommonOutliner.h, строка 49 · prototype

```
void UE::UAF::Editor::SCommonOutliner::UnregisterAssetDelegates(const UUAFRigVMAsset * InAsset)
```

[Разбор связанной реализации](symbols-0340.md#sym-339937)

<a id="sym-339953"></a>

## UE::UAF::Editor::SActionMenu::CollectAllAnimNextGraphActions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SActionMenu.cpp, строка 24 · function

```
void UE::UAF::Editor::SActionMenu::CollectAllAnimNextGraphActions(FGraphContextMenuBuilder & MenuBuilder) const
```

AST · строки 24–35

```
27 Вызывает ContextData.RigVMController->EnableReporting(false)
29 Если (OnCollectGraphActionsCallback.IsBound())
31   Вызывает OnCollectGraphActionsCallback.Execute(MenuBuilder, ContextData)
34 Вызывает ContextData.RigVMController->EnableReporting(true)
```

<a id="sym-339954"></a>

## UE::UAF::Editor::SActionMenu::~SActionMenu

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SActionMenu.cpp, строка 37 · function

```
UE::UAF::Editor::SActionMenu::~SActionMenu()
```

AST · строки 37–41

```
39 Вызывает OnClosedCallback.ExecuteIfBound()
40 Вызывает OnCloseReasonCallback.ExecuteIfBound(bActionExecuted, false, !DraggedFromPins.IsEmpty())
```

<a id="sym-339955"></a>

## UE::UAF::Editor::SActionMenu::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SActionMenu.cpp, строка 43 · function

```
void UE::UAF::Editor::SActionMenu::Construct(const FArguments & InArgs,UEdGraph * InGraph,const FWorkspaceOutlinerItemExport & InExport)
```

AST · строки 43–96

```
45 Вызывает check(InGraph)
47 Записывает в ContextData.Graph значение InGraph
48 Записывает в DraggedFromPins значение InArgs._DraggedFromPins
49 Записывает в NewNodePosition значение InArgs._NewNodePosition
50 Записывает в OnClosedCallback значение InArgs._OnClosedCallback
51 Записывает в OnCollectGraphActionsCallback значение InArgs._OnCollectGraphActionsCallback
52 Записывает в bAutoExpandActionMenu значение InArgs._AutoExpandActionMenu
53 Записывает в OnCloseReasonCallback значение InArgs._OnCloseReason
55 Записывает в ContextData.RigVMClientHost значение ContextData.Graph->GetImplementingOuter<IRigVMClientHost>()
56 Вызывает check(ContextData.RigVMClientHost)
57 Записывает в ContextData.RigVMHost значение ContextData.Graph->GetTypedOuter<URigVMHost>()
58 Вызывает check(ContextData.RigVMHost)
59 Записывает в ContextData.RigVMController значение ContextData.RigVMClientHost->GetRigVMClient()->GetController(ContextData.Graph)
60 Вызывает check(ContextData.RigVMController)
61 Записывает в ContextData.RigVMSchema значение ContextData.RigVMController->GetGraph()->GetSchema()
62 Вызывает check(ContextData.RigVMSchema)
63 Записывает в ContextData.EditorData значение ContextData.Graph->GetTypedOuter<UUAFRigVMAssetEditorData>()
64 Вызывает check(ContextData.EditorData)
66 Записывает в ContextData.Export значение InExport
68 Вызывает SBorder::Construct(SBorder::FArguments() .BorderImage(FAppStyle::Get().GetBrush("Menu.Background")) .Padding(5) [ SNew(SBox) .WidthOverride(400) .HeightOverride(400) [ SNew(SVerticalBox) +SVerticalBox::Slot() [ SAssignNew(GraphActionMenu, SGraphActionMenu) .OnActionSelected(this, &SActionMenu::OnActionSelected) .OnCreateWidgetForAction(SGraphActionMenu::FOnCreateWidgetForAction::CreateSP(this, &SActionMenu::OnCreateWidgetForAction)) .OnCollectAllActions(this, &SActionMenu::CollectAllActions) .OnCreateCustomRowExpander_Lambda([](const FCustomExpanderData& InActionMenuData) { // Default table row doesnt indent correctly return SNew(SExpanderArrow, InActionMenuData.TableRow); }) .DraggedFromPins(DraggedFromPins) .GraphObj(ContextData.Graph) .AlphaSortItems(true) .bAllowPreselectedItemActivation(true) ] ] ] )
```

<a id="sym-339956"></a>

## UE::UAF::Editor::SActionMenu::Construct::__anonaf7018f40102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SActionMenu.cpp, строка 84 · function

```
UE::UAF::Editor::SActionMenu::Construct::__anonaf7018f40102(const FCustomExpanderData& InActionMenuData)
```

Лямбда AST · строки 84–87

```
83 Захват лямбды — []
86 Возвращает SNew(SExpanderArrow, InActionMenuData.TableRow)
```

<a id="sym-339957"></a>

## UE::UAF::Editor::SActionMenu::CollectAllActions

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SActionMenu.cpp, строка 98 · function

```
void UE::UAF::Editor::SActionMenu::CollectAllActions(FGraphActionListBuilderBase & OutAllActions)
```

AST · строки 98–118

```
100 Если (!ContextData.Graph)
102   Завершает вызов без значения
105 Объявляет — FGraphContextMenuBuilder MenuBuilder(ContextData.Graph);
106 Если (!DraggedFromPins.IsEmpty())
108   Записывает в MenuBuilder.FromPin значение DraggedFromPins[0]
112 Если (!UE::IsSavingPackage() && !IsGarbageCollecting())
114   Вызывает CollectAllAnimNextGraphActions(MenuBuilder)
117 Вызывает OutAllActions.Append(MenuBuilder)
```

<a id="sym-339958"></a>

## UE::UAF::Editor::SActionMenu::GetFilterTextBox

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SActionMenu.cpp, строка 120 · function

```
TSharedRef<SEditableTextBox> UE::UAF::Editor::SActionMenu::GetFilterTextBox()
```

Возвращает результат GraphActionMenu->GetFilterTextBox без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–123

```
122 Возвращает GraphActionMenu->GetFilterTextBox()
```

<a id="sym-339959"></a>

## UE::UAF::Editor::SActionMenu::OnCreateWidgetForAction

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SActionMenu.cpp, строка 125 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SActionMenu::OnCreateWidgetForAction(FCreateWidgetForActionData * const InCreateData)
```

AST · строки 125–162

```
127 Вызывает check(InCreateData)
128 Записывает в InCreateData->bHandleMouseButtonDown значение false
130 Объявляет — const FSlateBrush* IconBrush = nullptr;
131 Объявляет — FLinearColor IconColor;
132 Объявляет — TSharedPtr<FAnimNextSchemaAction> Action = StaticCastSharedPtr<FAnimNextSchemaAction>(InCreateData->Action);
133 Если (Action.IsValid())
135   Записывает в IconBrush значение Action->GetIconBrush()
136   Записывает в IconColor значение Action->GetIconColor()
139 Объявляет — TSharedPtr<SHorizontalBox> WidgetBox = SNew(SHorizontalBox);
140 Если (IconBrush)
142   Операция — WidgetBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(0, 0, 0, 0) [ SNew(SImage) .ColorAndOpacity(IconColor) .Image(IconBrush) ]
153 Операция — WidgetBox->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(IconBrush ? 4.0f : 0.0f, 0, 0, 0) [ SNew(SGraphPaletteItem, InCreateData) ]
161 Возвращает WidgetBox->AsShared()
```

<a id="sym-339960"></a>

## UE::UAF::Editor::SActionMenu::OnActionSelected

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SActionMenu.cpp, строка 164 · function

```
void UE::UAF::Editor::SActionMenu::OnActionSelected(const TArray<TSharedPtr<FEdGraphSchemaAction>> & SelectedAction,ESelectInfo::Type InSelectionType)
```

AST · строки 164–189

```
166 Если (!ContextData.Graph)
168   Завершает вызов без значения
171 Если (InSelectionType != ESelectInfo::OnMouseClick && InSelectionType != ESelectInfo::OnKeyPress && !SelectedAction.IsEmpty())
173   Завершает вызов без значения
176 Перебор — for (const TSharedPtr<FEdGraphSchemaAction>& Action : SelectedAction)
178   Если (Action.IsValid() && ContextData.Graph)
180     Если (!bActionExecuted && (Action->GetTypeId() != FEdGraphSchemaAction_Dummy::StaticGetTypeId()))
182       Вызывает FSlateApplication::Get().DismissAllMenus()
183       Записывает в bActionExecuted значение true
186     Вызывает Action->PerformAction(ContextData.Graph, DraggedFromPins, NewNodePosition)
```

<a id="sym-339961"></a>

## UE::UAF::Editor::SRigVMFunctionRowWidget::SLATE_BEGIN_ARGS

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 26 · function

```
UE::UAF::Editor::SRigVMFunctionRowWidget::SLATE_BEGIN_ARGS(SRigVMFunctionRowWidget)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-339962"></a>

## UE::UAF::Editor::SRigVMFunctionRowWidget::SLATE_ATTRIBUTE

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 28 · function

```
UE::UAF::Editor::SRigVMFunctionRowWidget::SLATE_ATTRIBUTE(FText,HighlightText)
```

Границы Ctags · строки 28–87

```
34 Записывает в Entry значение InEntry
35 Записывает в HighlightText значение InArgs._HighlightText
36 Вызывает check(Entry.IsValid())
38 Объявляет — TSharedRef<SHorizontalBox> RowContent = SNew(SHorizontalBox);
41 Если (Entry->Type == SRigVMFunctionPicker::EEntryType::Function)
43   Объявляет — TSharedPtr<SRigVMFunctionPicker::FFunctionEntry> FuncEntry = StaticCastSharedPtr<SRigVMFunctionPicker::FFunctionEntry>(Entry);
44   Если (FuncEntry->ReturnTypeIcon)
46     Операция — RowContent->AddSlot() .VAlign(VAlign_Center) .AutoWidth() .Padding(0.0f, 0.0f, 2.0f, 0.0f) [ SNew(SImage) .Image(FuncEntry->ReturnTypeIcon) .ColorAndOpacity(FuncEntry->ReturnTypeColor) .ToolTipText(FuncEntry->ReturnTypeName) ]
60 Операция — RowContent->AddSlot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(Entry->Icon) ]
69 Операция — RowContent->AddSlot() .AutoWidth() .Padding(4.0f, 2.0f) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(Entry->Name) .HighlightText(HighlightText) ]
79 Вызывает STableRow<TSharedPtr<SRigVMFunctionPicker::FEntry>>::Construct( STableRow<TSharedPtr<SRigVMFunctionPicker::FEntry>>::FArguments() .ToolTipText(Entry->ToolTip) .Content() [ RowContent ], InOwnerTable)
```

<a id="sym-339963"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 93 · function

```
void UE::UAF::Editor::SRigVMFunctionPicker::Construct(const FArguments & InArgs)
```

AST · строки 93–282

```
95 Записывает в CurrentAsset значение InArgs._CurrentAsset
96 Записывает в WeakCurrentAsset значение CastChecked<UUAFRigVMAsset>(InArgs._CurrentAsset.GetAsset(), ECastCheckedType::NullAllowed)
97 Записывает в FunctionName значение InArgs._FunctionName
98 Записывает в FunctionToolTip значение InArgs._FunctionToolTip
99 Записывает в OnRigVMFunctionPicked значение InArgs._OnRigVMFunctionPicked
100 Записывает в OnNewFunction значение InArgs._OnNewFunction
101 Записывает в bAllowNew значение InArgs._AllowNew
102 Записывает в bAllowClear значение InArgs._AllowClear
103 Записывает в OnFilterFunction значение InArgs._OnFilterFunction
104 Записывает в FilterAssets значение InArgs._FilterAssets
105 Записывает в bIsContextSensitive значение InArgs._IsContextSensitive
107 Записывает в TextFilter значение MakeShared<FTextFilterExpressionEvaluator>(ETextFilterExpressionEvaluatorMode::Complex)
110 Объявляет — TSharedRef<SWidget> InnerContent = SNew(SVerticalBox) +SVerticalBox::Slot() .AutoHeight() [ SAssignNew(SearchBox, SSearchBox) .OnTextChanged_Lambda([this](const FText& InText) { FilterText = InText; RequestRefreshEntries(); }) ] +SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(TreeView, STreeView<TSharedPtr<FEntry>>) .SelectionMode(ESelectionMode::Single) .TreeItemsSource(&FilteredEntries) .OnGenerateRow_Lambda([this](TSharedPtr<FEntry> InItem, const TSharedRef<STableViewBase>& InOwnerTable) -> TSharedRef<ITableRow> { return SNew(SRigVMFunctionRowWidget, InOwnerTable, InItem) .HighlightText_Lambda([this]() { return FilterText; }); }) .OnGetChildren_Lambda([this](TSharedPtr<FEntry> InItem, TArray<TSharedPtr<FEntry>>& OutChildren) { switch(InItem->Type) { case EEntryType::Asset: { TSharedPtr<FAssetEntry> AssetEntry = StaticCastSharedPtr<FAssetEntry>(InItem); if(FilterText.IsEmpty()) { OutChildren.Append(AssetEntry->Functions); } else { OutChildren.Append(AssetEntry->FilteredFunctions); } break; } default: break; } }) .OnSelectionChanged_Lambda([this](TSharedPtr<FEntry> InItem, ESelectInfo::Type) { FSlateApplication::Get().DismissAllMenus(); if(!InItem.IsValid()) { return; } switch(InItem->Type) { case EEntryType::None: { OnRigVMFunctionPicked.ExecuteIfBound(FRigVMGraphFunctionHeader()); break; } case EEntryType::Asset: break; case EEntryType::Function: { TSharedPtr<FFunctionEntry> FunctionEntry = StaticCastSharedPtr<FFunctionEntry>(InItem); OnRigVMFunctionPicked.ExecuteIfBound(FunctionEntry->FunctionHeader); break; } case EEntryType::NewFunction: { OnNewFunction.ExecuteIfBound(); break; } } }) ];
190 Если (InArgs._ContentOnly)
193   Вызывает RefreshEntries()
195   Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ InnerContent ] + SVerticalBox::Slot() .AutoHeight() .Padding(0.0f, 2.0f, 0.0f, 0.0f) [ SNew(SCheckBox) .ToolTipText(LOCTEXT("ContextSensitiveTooltip", "Only show functions from the current asset context")) .Visibility_Lambda([this]() -> EVisibility { return FilterAssets.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed; }) .IsChecked_Lambda([this]() -> ECheckBoxState { return bIsContextSensitive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState InState) { bIsContextSensitive = (InState == ECheckBoxState::Checked); RefreshEntries(); }) [ SNew(STextBlock) .Text(LOCTEXT("ContextSensitiveLabel", "Context Sensitive")) ] ] ]
229 Иначе
232   Операция — ChildSlot [ SNew(SComboButton) .ToolTipText(FunctionToolTip) .ButtonContent() [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .AutoWidth() .Padding(4.0f, 2.0f) [ SNew(SImage) .Image(FAppStyle::GetBrush(TEXT("GraphEditor.Function_16x"))) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(FunctionName) .Font(IDetailLayoutBuilder::GetDetailFont()) ] ] .OnMenuOpenChanged_Lambda([this](bool bInOpen) { if(bInOpen) { SearchBox->SetText(FText::GetEmpty()); RefreshEntries(); RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { FSlateApplication::Get().SetKeyboardFocus(SearchBox); return EActiveTimerReturnType::Stop; })); } }) .MenuContent() [ SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ SNew(SBorder) [ InnerContent ] ] ] ]
```

<a id="sym-339964"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 117 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0102(const FText& InText)
```

Лямбда AST · строки 117–120

```
116 Захват лямбды — [this]
118 Записывает в FilterText значение InText
119 Вызывает RequestRefreshEntries()
```

<a id="sym-339965"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 129 · function

```
TSharedRef<ITableRow> UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0202(TSharedPtr<FEntry> InItem, const TSharedRef<STableViewBase>& InOwnerTable)
```

Лямбда AST · строки 129–135

```
128 Захват лямбды — [this]
130 Возвращает SNew(SRigVMFunctionRowWidget, InOwnerTable, InItem) .HighlightText_Lambda([this]() { return FilterText; })
```

<a id="sym-339966"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0202::__anon5b6448ca0302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 132 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0202::__anon5b6448ca0302()
```

Лямбда AST · строки 132–134

```
131 Захват лямбды — [this]
133 Возвращает FilterText
```

<a id="sym-339967"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 137 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0402(TSharedPtr<FEntry> InItem, TArray<TSharedPtr<FEntry>>& OutChildren)
```

Лямбда AST · строки 137–156

```
136 Захват лямбды — [this]
138 Выбор ветви — switch(InItem->Type)
140   Ветка EEntryType::Asset
142     Объявляет — TSharedPtr<FAssetEntry> AssetEntry = StaticCastSharedPtr<FAssetEntry>(InItem);
143     Если (FilterText.IsEmpty())
145       Вызывает OutChildren.Append(AssetEntry->Functions)
147     Иначе
149       Вызывает OutChildren.Append(AssetEntry->FilteredFunctions)
151     Выходит из ближайшего цикла или switch — break;
153   Ветка default
154     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-339968"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 158 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0502(TSharedPtr<FEntry> InItem, ESelectInfo::Type)
```

Лямбда AST · строки 158–187

```
157 Захват лямбды — [this]
159 Вызывает FSlateApplication::Get().DismissAllMenus()
161 Если (!InItem.IsValid())
163   Завершает вызов без значения
166 Выбор ветви — switch(InItem->Type)
168   Ветка EEntryType::None
170     Вызывает OnRigVMFunctionPicked.ExecuteIfBound(FRigVMGraphFunctionHeader())
171     Выходит из ближайшего цикла или switch — break;
173   Ветка EEntryType::Asset
174     Выходит из ближайшего цикла или switch — break;
175   Ветка EEntryType::Function
177     Объявляет — TSharedPtr<FFunctionEntry> FunctionEntry = StaticCastSharedPtr<FFunctionEntry>(InItem);
178     Вызывает OnRigVMFunctionPicked.ExecuteIfBound(FunctionEntry->FunctionHeader)
179     Выходит из ближайшего цикла или switch — break;
181   Ветка EEntryType::NewFunction
183     Вызывает OnNewFunction.ExecuteIfBound()
184     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-339969"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 210 · function

```
EVisibility UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0602()
```

Лямбда AST · строки 210–212

```
209 Захват лямбды — [this]
211 Возвращает FilterAssets.Num() > 0 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-339970"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 214 · function

```
ECheckBoxState UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0702()
```

Лямбда AST · строки 214–216

```
213 Захват лямбды — [this]
215 Возвращает bIsContextSensitive ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-339971"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 218 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0802(ECheckBoxState InState)
```

Лямбда AST · строки 218–221

```
217 Захват лямбды — [this]
219 Записывает в bIsContextSensitive значение (InState == ECheckBoxState::Checked)
220 Вызывает RefreshEntries()
```

<a id="sym-339972"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 256 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0902(bool bInOpen)
```

Лямбда AST · строки 256–267

```
255 Захват лямбды — [this]
257 Если (bInOpen)
259   Вызывает SearchBox->SetText(FText::GetEmpty())
260   Вызывает RefreshEntries()
261   Вызывает RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { FSlateApplication::Get().SetKeyboardFocus(SearchBox); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-339973"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0902::__anon5b6448ca0a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 262 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::Construct::__anon5b6448ca0902::__anon5b6448ca0a02(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 262–265

```
261 Захват лямбды — [this]
263 Вызывает FSlateApplication::Get().SetKeyboardFocus(SearchBox)
264 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-339974"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::RequestRefreshEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 284 · function

```
void UE::UAF::Editor::SRigVMFunctionPicker::RequestRefreshEntries()
```

AST · строки 284–291

```
286 Вызывает RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateLambda([this](double InCurrentTime, float InDeltaTime) { RefreshEntries(); return EActiveTimerReturnType::Stop; }))
```

<a id="sym-339975"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::RequestRefreshEntries::__anon5b6448ca0b02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 287 · function

```
UE::UAF::Editor::SRigVMFunctionPicker::RequestRefreshEntries::__anon5b6448ca0b02(double InCurrentTime, float InDeltaTime)
```

Лямбда AST · строки 287–290

```
286 Захват лямбды — [this]
288 Вызывает RefreshEntries()
289 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-339976"></a>

## UE::UAF::Editor::SRigVMFunctionPicker::RefreshEntries

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SRigVMFunctionPicker.cpp, строка 293 · function

```
void UE::UAF::Editor::SRigVMFunctionPicker::RefreshEntries()
```

AST · строки 293–451

```
295 Вызывает Entries.Reset()
296 Вызывает FilteredEntries.Reset()
297 Вызывает TextFilter->SetFilterText(FilterText)
299 Если (bAllowClear)
301   Объявляет — TSharedPtr<FNoneEntry> NoneEntry = MakeShared<FNoneEntry>();
302   Записывает в NoneEntry->Name значение LOCTEXT("NoneEntryLabel", "None")
303   Записывает в NoneEntry->ToolTip значение LOCTEXT("NoneEntryTooltip", "Clear the currently selected function")
304   Записывает в NoneEntry->Icon значение FAppStyle::GetBrush(TEXT("Icons.XCircle"))
305   Вызывает Entries.Add(NoneEntry)
306   Вызывает FilteredEntries.Add(NoneEntry)
309 Если (bAllowNew)
311   Объявляет — TSharedPtr<FNewFunctionEntry> NewFunctionEntry = MakeShared<FNewFunctionEntry>();
312   Записывает в NewFunctionEntry->Name значение LOCTEXT("NewFunctionEntryLabel", "New Function...")
313   Записывает в NewFunctionEntry->ToolTip значение LOCTEXT("NewFunctionEntryTooltip", "Create a new function")
314   Записывает в NewFunctionEntry->Icon значение FAppStyle::GetBrush(TEXT("Icons.PlusCircle"))
315   Вызывает Entries.Add(NewFunctionEntry)
316   Вызывает FilteredEntries.Add(NewFunctionEntry)
321 Объявляет — TMap<FAssetData, FRigVMGraphFunctionHeaderArray> FunctionExports;
323 Вызывает UncookedOnly::FUtils::GetExportedFunctionsFromAssetRegistry(AnimNextPublicGraphFunctionsExportsRegistryTag, FunctionExports)
329 Если (bIsContextSensitive && FilterAssets.Num() > 0)
331   Цикл — for (auto It = FunctionExports.CreateIterator(); It; ++It)
333     Объявляет — bool bKeep = false;
334     Перебор — for (const TWeakObjectPtr<const UUAFRigVMAsset>& WeakAsset : FilterAssets)
336       Если (const UUAFRigVMAsset* Asset = WeakAsset.Get())
338         Если (It->Key == FAssetData(const_cast<UUAFRigVMAsset*>(Asset)))
340           Записывает в bKeep значение true
341           Выходит из ближайшего цикла или switch — break;
345     Если (!bKeep)
347       Вызывает It.RemoveCurrent()
352 Перебор — for(const TPair<FAssetData, FRigVMGraphFunctionHeaderArray>& AssetExport : FunctionExports)
354   Объявляет — TSharedPtr<FAssetEntry> AssetEntry = MakeShared<FAssetEntry>();
355   Записывает в AssetEntry->Name значение FText::FromName(AssetExport.Key.AssetName)
356   Записывает в AssetEntry->ToolTip значение FText::FromString(AssetExport.Key.GetFullName())
357   Записывает в AssetEntry->Asset значение AssetExport.Key
358   Вызывает Entries.Add(AssetEntry)
360   Перебор — for(const FRigVMGraphFunctionHeader& FunctionHeader : AssetExport.Value.Headers)
362     Если (OnFilterFunction.IsBound() && !OnFilterFunction.Execute(FunctionHeader))
364       Переходит к следующей итерации — continue;
367     Объявляет — TSharedPtr<FFunctionEntry> FunctionEntry = MakeShared<FFunctionEntry>();
368     Записывает в FunctionEntry->Name значение FText::FromName(FunctionHeader.Name)
369     Записывает в FunctionEntry->ToolTip значение FunctionHeader.Description.Len() > 0 ? FText::FromString(FunctionHeader.Description) : FText::FromName(FunctionHeader.Name)
370     Записывает в FunctionEntry->Icon значение FAppStyle::GetBrush(TEXT("GraphEditor.Function_16x"))
371     Записывает в FunctionEntry->FunctionHeader значение FunctionHeader
374     Перебор — for (const FRigVMGraphFunctionArgument& Arg : FunctionHeader.Arguments)
376       Если (!Arg.IsExecuteContext() && Arg.Direction == ERigVMPinDirection::Output)
378         Объявляет — FRigVMTemplateArgumentType RigVMArgType(Arg.CPPType, Arg.CPPTypeObject.Get());
379         Объявляет — FEdGraphPinType PinType = UncookedOnly::FUtils::GetPinTypeFromParamType( FAnimNextParamType::FromRigVMTemplateArgument(RigVMArgType));
381         Записывает в FunctionEntry->ReturnTypeIcon значение FBlueprintEditorUtils::GetIconFromPin(PinType, true)
382         Записывает в FunctionEntry->ReturnTypeColor значение GetDefault<UEdGraphSchema_K2>()->GetPinTypeColor(PinType)
383         Записывает в FunctionEntry->ReturnTypeName значение UEdGraphSchema_K2::TypeToText(PinType)
384         Выходит из ближайшего цикла или switch — break;
388     Вызывает AssetEntry->Functions.Add(FunctionEntry)
392 Перебор — for(const TSharedPtr<FEntry>& Entry : Entries)
394   Вызывает TreeView->SetItemExpansion(Entry, true)
397 Если (FilterText.IsEmpty())
399   Вызывает FilteredEntries.Reserve(Entries.Num())
403 Перебор — for(const TSharedPtr<FEntry>& Entry : Entries)
405   Выбор ветви — switch(Entry->Type)
407     Ветка EEntryType::Asset
409       Объявляет — TSharedPtr<FAssetEntry> AssetEntry = StaticCastSharedPtr<FAssetEntry>(Entry);
410       Вызывает AssetEntry->FilteredFunctions.Reset()
411       Если (FilterText.IsEmpty())
413         Вызывает FilteredEntries.Add(AssetEntry)
414         Вызывает AssetEntry->FilteredFunctions.Reserve(AssetEntry->Functions.Num())
415         Перебор — for(const TSharedPtr<FEntry>& FunctionEntry : AssetEntry->Functions)
417           Вызывает AssetEntry->FilteredFunctions.Add(FunctionEntry)
420       Иначе
422         Объявляет — bool bAddedAsset = false;
423         Если (TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(AssetEntry->Name.ToString())))
425           Вызывает FilteredEntries.Add(AssetEntry)
426           Записывает в bAddedAsset значение true
430         Перебор — for(const TSharedPtr<FEntry>& FunctionEntry : AssetEntry->Functions)
432           Если (TextFilter->TestTextFilter(FBasicStringFilterExpressionContext(FunctionEntry->Name.ToString())))
434             Вызывает AssetEntry->FilteredFunctions.Add(FunctionEntry)
435             Если (!bAddedAsset)
437               Вызывает FilteredEntries.Add(AssetEntry)
438               Записывает в bAddedAsset значение true
443       Выходит из ближайшего цикла или switch — break;
445     Ветка default
446       Выходит из ближайшего цикла или switch — break;
450 Вызывает TreeView->RequestTreeRefresh()
```

<a id="sym-339977"></a>

## UE::UAF::Editor::FUAFBlueprintParentClassFilter::IsClassAllowed

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 71 · function

```
bool UE::UAF::Editor::FUAFBlueprintParentClassFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 71–75

```
73 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedParentClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-339978"></a>

## UE::UAF::Editor::FUAFBlueprintParentClassFilter::IsUnloadedClassAllowed

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 77 · function

```
bool UE::UAF::Editor::FUAFBlueprintParentClassFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 77–81

```
79 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedParentClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-339979"></a>

## UE::UAF::Editor::SUAFBrowser::~SUAFBrowser

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 84 · function

```
UE::UAF::Editor::SUAFBrowser::~SUAFBrowser()
```

AST · строки 84–90

```
86 Если (UUAFEditorUserSettings* UAFSettings = GetMutableDefault<UUAFEditorUserSettings>())
88   Вызывает UAFSettings->OnBrowserHiddenColumnsChanged.RemoveAll(this)
```

<a id="sym-339980"></a>

## UE::UAF::Editor::SUAFBrowser::Construct

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 92 · function

```
void UE::UAF::Editor::SUAFBrowser::Construct(const FArguments & InArgs,const TSharedPtr<UE::Workspace::IWorkspaceEditor> & InHostingApp,ETabState::Type InTabState)
```

AST · строки 92–364

```
94 Записывает в WeakHostingApp значение InHostingApp
95 Записывает в TabState значение InTabState
98 Если (!UToolMenus::Get()->IsMenuRegistered(AddNewMenuName))
100   Если (UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(AddNewMenuName, NAME_None, EMultiBoxType::Menu))
103     Вызывает Menu->AddDynamicSection(TEXT("UAFBrowserPrioritized"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UUAFBrowserMenuContext* Ctx = InMenu->Context.FindContext<UUAFBrowserMenuContext>(); if (!Ctx) { return; } TSharedPtr<SUAFBrowser> Browser = Ctx ? Ctx->WeakOwningBrowser.Pin() : nullptr; if (!Browser) { return; } TArray<UClass*> CurrentSectionClasses = Browser->GetCurrentSectionFilterClasses(); if (CurrentSectionClasses.IsEmpty()) { return; } IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get(); TArray<UFactory*> AllFactories = AssetTools.GetNewAssetFactories(); FToolMenuSection& PrioritizedSection = InMenu->AddSection( TEXT("UAFBrowserPrioritized"), LOCTEXT("SuggestedTypes", "Suggested Types")); // Mirror the SFactoryMenuEntry layout from NewAssetContextMenu.cpp. // Read the same CVar that ContentBrowserStyle.h uses for IsNewStyleEnabled(). const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle")); const bool bNewStyle = CVar && CVar->GetBool(); static constexpr float DefaultMenuIconSize = 14.0f; static constexpr float VerticalEntryPadding = 4.0f; const FVector2D IconContainerSize = bNewStyle ? FVector2D(24, 24) : FVector2D(32, 32); const FVector2D IconSize = bNewStyle ? FVector2D(16, 16) : FVector2D(28, 28); const FMargin IconSlotPadding = bNewStyle ? FMargin(2, 0, 3, 0) : FMargin(0, 0, 0, 1); const FMargin LabelSlotPadding = bNewStyle ? FMargin(4, 0, 6, 0) : FMargin(4, 0, 4, 0); const float VPadAdj = ((IconContainerSize.Y - DefaultMenuIconSize) / 2.0f) - VerticalEntryPadding; const FMargin ChildSlotPadding = bNewStyle ? FMargin(0, -VPadAdj, 0, -VPadAdj) : FMargin(0); // Weak pointer extracted at section-build time, captured by click-time lambdas below. TWeakPtr<SUAFBrowser> WeakBrowser = Ctx->WeakOwningBrowser; // Helper that builds and registers one menu entry for the prioritized section. auto AddSectionEntry = [&](UClass* EntryIconClass , const FName& EntryIconOverride , const FText& EntryDisplayName , TFunction<void(TSharedPtr<SUAFBrowser>)> EntryOnClicked) { TSharedRef<SWidget> EntryWidget = SNew(SBox) .Padding(ChildSlotPadding) [ SNew(SHorizontalBox) .ToolTipText(EntryDisplayName) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(IconSlotPadding) [ SNew(SAssetMenuIcon, EntryIconClass, EntryIconOverride) .IconContainerSize(IconContainerSize) .IconSize(IconSize) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(LabelSlotPadding) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("LevelViewportContextMenu.AssetLabel.Text.Font")) .Text(EntryDisplayName) ] ]; PrioritizedSection.AddEntry( FToolMenuEntry::InitMenuEntry( FName(*EntryDisplayName.ToString()), FUIAction(FExecuteAction::CreateLambda([WeakBrowser, EntryOnClicked]() { TSharedPtr<SUAFBrowser> PinnedBrowser = WeakBrowser.Pin(); if (PinnedBrowser) { EntryOnClicked(PinnedBrowser); } })), EntryWidget ) ); }; for (UClass* TargetClass : CurrentSectionClasses) { // Collect ALL factories whose supported class is a child of TargetClass. // There can be multiple (e.g. several child-class factories for one base class). TArray<UFactory*> MatchedFactories; for (UFactory* Factory : AllFactories) { UClass* Supported = Factory->GetSupportedClass(); if (Supported && Supported->IsChildOf(TargetClass)) { MatchedFactories.Add(Factory); } } if (!MatchedFactories.IsEmpty()) { // Factory path: one entry per factory. for (UFactory* Factory : MatchedFactories) { UClass* IconClass = Factory->GetSupportedClass(); const FText DisplayName = Factory->GetDisplayName(); const FName IconOverride = bNewStyle ? Factory->GetNewAssetIconOverride() : Factory->GetNewAssetThumbnailOverride(); TWeakObjectPtr<UClass> WeakFactoryClass(Factory->GetClass()); AddSectionEntry(IconClass, IconOverride, DisplayName, [WeakFactoryClass, DisplayName](TSharedPtr<SUAFBrowser> Browser) { UClass* FactoryClass = WeakFactoryClass.Get(); if (FactoryClass) { Browser->CreateAssetWithNameDialog(FactoryClass, DisplayName); } }); } } else if (FKismetEditorUtilities::CanCreateBlueprintOfClass(TargetClass)) { // Blueprint path: show a class picker filtered to children of TargetClass, // with TargetClass pre-highlighted as the common/default choice. const FText DisplayName = TargetClass->GetDisplayNameText(); TWeakObjectPtr<UClass> WeakParentClass(TargetClass); AddSectionEntry(UBlueprint::StaticClass(), NAME_None, DisplayName, [WeakParentClass, DisplayName](TSharedPtr<SUAFBrowser> Browser) { UClass* DefaultParentClass = WeakParentClass.Get(); if (!DefaultParentClass) { return; } FClassViewerInitializationOptions Options; Options.Mode = EClassViewerMode::ClassPicker; Options.bIsBlueprintBaseOnly = true; Options.bShowNoneOption = false; Options.ExtraPickerCommonClasses.Add(DefaultParentClass); TSharedPtr<FUAFBlueprintParentClassFilter> Filter = MakeShared<FUAFBlueprintParentClassFilter>(); Filter->AllowedParentClasses.Add(DefaultParentClass); Options.ClassFilters.Add(Filter.ToSharedRef()); const FText TitleText = FText::Format( LOCTEXT("PickBlueprintParentClass", "Pick Parent Class for New {0} Blueprint"), DisplayName); UClass* ChosenClass = nullptr; const bool bPicked = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, DefaultParentClass); if (!bPicked) { return; } if (!ChosenClass) { ChosenClass = DefaultParentClass; } // Creating a temp factory to spawn assets is normal. UBlueprintFactory* BPFactory = NewObject<UBlueprintFactory>(GetTransientPackage()); BPFactory->ParentClass = ChosenClass; BPFactory->bSkipClassPicker = true; Browser->CreateAssetWithNameDialog(BPFactory, DisplayName); }); } // else: import-only class — no Add entry } }))
282     Вызывает Menu->AddDynamicSection(TEXT("UAFBrowserAllTypes"), FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UUAFBrowserMenuContext* Ctx = InMenu->Context.FindContext<UUAFBrowserMenuContext>(); if (!Ctx) { return; } TSharedPtr<SUAFBrowser> Browser = Ctx ? Ctx->WeakOwningBrowser.Pin() : nullptr; if (!Browser) { return; } // Yield to the prioritized section whenever it has items to show if (!Browser->GetCurrentSectionFilterClasses().IsEmpty()) { return; } TWeakPtr<SUAFBrowser> WeakBrowser = Ctx->WeakOwningBrowser; FNewAssetContextMenu::FOnNewAssetRequested OnNewAsset = FNewAssetContextMenu::FOnNewAssetRequested::CreateLambda( [WeakBrowser](const FName& /*Path*/, TWeakObjectPtr<UClass> FactoryClass) { TSharedPtr<SUAFBrowser> PinnedBrowser = WeakBrowser.Pin(); UClass* FactoryClassPtr = FactoryClass.Get(); if (!PinnedBrowser || !FactoryClassPtr) { return; } UFactory* TempFactory = NewObject<UFactory>(GetTransientPackage(), FactoryClassPtr); PinnedBrowser->CreateAssetWithNameDialog(FactoryClassPtr, TempFactory->GetDisplayName()); }); FNewAssetContextMenu::FOnImportAssetRequested OnImport = FNewAssetContextMenu::FOnImportAssetRequested::CreateLambda( [WeakBrowser](const FName& /*Path*/) { TSharedPtr<SUAFBrowser> PinnedBrowser = WeakBrowser.Pin(); if (!PinnedBrowser) { return; } const FString NewAssetPath = PinnedBrowser->GetNewAssetPath(); FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools") .Get().ImportAssetsWithDialog(NewAssetPath); }); TArray<FName> Paths = { FName(*Browser->GetNewAssetPath()) }; FNewAssetContextMenu::MakeContextMenu(InMenu, Paths, OnImport, OnNewAsset); }))
339 Если (UUAFEditorUserSettings* UAFSettings = GetMutableDefault<UUAFEditorUserSettings>())
341   Вызывает UAFSettings->OnBrowserHiddenColumnsChanged.AddSP(this, &SUAFBrowser::OnExternalColumnVisibilityChanged)
344 Объявляет — FMargin DrawerPadding = TabState == ETabState::SidebarTab || TabState == ETabState::StatusbarTab ? 4.0f : 0.0f;
348 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("ToolPanel.GroupBorder")) .Padding(DrawerPadding) [ SNew(SOverlay) +SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Padding(DrawerPadding) [ Construct_GetMainBrowserContents() ] ] ]
```

<a id="sym-339981"></a>

## UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10102

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 105 · function

```
UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10102(UToolMenu* InMenu)
```

Лямбда AST · строки 105–278

```
104 Захват лямбды — []
106 Объявляет — UUAFBrowserMenuContext* Ctx = InMenu->Context.FindContext<UUAFBrowserMenuContext>();
107 Если (!Ctx)
109   Завершает вызов без значения
112 Объявляет — TSharedPtr<SUAFBrowser> Browser = Ctx ? Ctx->WeakOwningBrowser.Pin() : nullptr;
113 Если (!Browser)
115   Завершает вызов без значения
118 Объявляет — TArray<UClass*> CurrentSectionClasses = Browser->GetCurrentSectionFilterClasses();
119 Если (CurrentSectionClasses.IsEmpty())
121   Завершает вызов без значения
124 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
125 Объявляет — TArray<UFactory*> AllFactories = AssetTools.GetNewAssetFactories();
127 Объявляет — FToolMenuSection& PrioritizedSection = InMenu->AddSection( TEXT("UAFBrowserPrioritized"), LOCTEXT("SuggestedTypes", "Suggested Types"));
132 Объявляет — const IConsoleVariable* CVar = IConsoleManager::Get().FindConsoleVariable(TEXT("ContentBrowser.EnableNewStyle"));
133 Объявляет — const bool bNewStyle = CVar && CVar->GetBool();
134 Объявляет — static constexpr float DefaultMenuIconSize = 14.0f;
135 Объявляет — static constexpr float VerticalEntryPadding = 4.0f;
136 Объявляет — const FVector2D IconContainerSize = bNewStyle ? FVector2D(24, 24) : FVector2D(32, 32);
137 Объявляет — const FVector2D IconSize = bNewStyle ? FVector2D(16, 16) : FVector2D(28, 28);
138 Объявляет — const FMargin IconSlotPadding = bNewStyle ? FMargin(2, 0, 3, 0) : FMargin(0, 0, 0, 1);
139 Объявляет — const FMargin LabelSlotPadding = bNewStyle ? FMargin(4, 0, 6, 0) : FMargin(4, 0, 4, 0);
140 Объявляет — const float VPadAdj = ((IconContainerSize.Y - DefaultMenuIconSize) / 2.0f) - VerticalEntryPadding;
141 Объявляет — const FMargin ChildSlotPadding = bNewStyle ? FMargin(0, -VPadAdj, 0, -VPadAdj) : FMargin(0);
144 Объявляет — TWeakPtr<SUAFBrowser> WeakBrowser = Ctx->WeakOwningBrowser;
147 Объявляет — auto AddSectionEntry = [&](UClass* EntryIconClass , const FName& EntryIconOverride , const FText& EntryDisplayName , TFunction<void(TSharedPtr<SUAFBrowser>)> EntryOnClicked) { TSharedRef<SWidget> EntryWidget = SNew(SBox) .Padding(ChildSlotPadding) [ SNew(SHorizontalBox) .ToolTipText(EntryDisplayName) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(IconSlotPadding) [ SNew(SAssetMenuIcon, EntryIconClass, EntryIconOverride) .IconContainerSize(IconContainerSize) .IconSize(IconSize) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(LabelSlotPadding) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("LevelViewportContextMenu.AssetLabel.Text.Font")) .Text(EntryDisplayName) ] ]; PrioritizedSection.AddEntry( FToolMenuEntry::InitMenuEntry( FName(*EntryDisplayName.ToString()), FUIAction(FExecuteAction::CreateLambda([WeakBrowser, EntryOnClicked]() { TSharedPtr<SUAFBrowser> PinnedBrowser = WeakBrowser.Pin(); if (PinnedBrowser) { EntryOnClicked(PinnedBrowser); } })), EntryWidget ) ); };
193 Перебор — for (UClass* TargetClass : CurrentSectionClasses)
197   Объявляет — TArray<UFactory*> MatchedFactories;
198   Перебор — for (UFactory* Factory : AllFactories)
200     Объявляет — UClass* Supported = Factory->GetSupportedClass();
201     Если (Supported && Supported->IsChildOf(TargetClass))
203       Вызывает MatchedFactories.Add(Factory)
207   Если (!MatchedFactories.IsEmpty())
210     Перебор — for (UFactory* Factory : MatchedFactories)
212       Объявляет — UClass* IconClass = Factory->GetSupportedClass();
213       Объявляет — const FText DisplayName = Factory->GetDisplayName();
214       Объявляет — const FName IconOverride = bNewStyle ? Factory->GetNewAssetIconOverride() : Factory->GetNewAssetThumbnailOverride();
215       Объявляет — TWeakObjectPtr<UClass> WeakFactoryClass(Factory->GetClass());
217       Вызывает AddSectionEntry(IconClass, IconOverride, DisplayName, [WeakFactoryClass, DisplayName](TSharedPtr<SUAFBrowser> Browser) { UClass* FactoryClass = WeakFactoryClass.Get(); if (FactoryClass) { Browser->CreateAssetWithNameDialog(FactoryClass, DisplayName); } })
228   Иначе
228     Если (FKismetEditorUtilities::CanCreateBlueprintOfClass(TargetClass))
232       Объявляет — const FText DisplayName = TargetClass->GetDisplayNameText();
233       Объявляет — TWeakObjectPtr<UClass> WeakParentClass(TargetClass);
235       Вызывает AddSectionEntry(UBlueprint::StaticClass(), NAME_None, DisplayName, [WeakParentClass, DisplayName](TSharedPtr<SUAFBrowser> Browser) { UClass* DefaultParentClass = WeakParentClass.Get(); if (!DefaultParentClass) { return; } FClassViewerInitializationOptions Options; Options.Mode = EClassViewerMode::ClassPicker; Options.bIsBlueprintBaseOnly = true; Options.bShowNoneOption = false; Options.ExtraPickerCommonClasses.Add(DefaultParentClass); TSharedPtr<FUAFBlueprintParentClassFilter> Filter = MakeShared<FUAFBlueprintParentClassFilter>(); Filter->AllowedParentClasses.Add(DefaultParentClass); Options.ClassFilters.Add(Filter.ToSharedRef()); const FText TitleText = FText::Format( LOCTEXT("PickBlueprintParentClass", "Pick Parent Class for New {0} Blueprint"), DisplayName); UClass* ChosenClass = nullptr; const bool bPicked = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, DefaultParentClass); if (!bPicked) { return; } if (!ChosenClass) { ChosenClass = DefaultParentClass; } // Creating a temp factory to spawn assets is normal. UBlueprintFactory* BPFactory = NewObject<UBlueprintFactory>(GetTransientPackage()); BPFactory->ParentClass = ChosenClass; BPFactory->bSkipClassPicker = true; Browser->CreateAssetWithNameDialog(BPFactory, DisplayName); })
```

<a id="sym-339982"></a>

## UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10102::__anon0cde9ec10202

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 151 · function

```
UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10102::__anon0cde9ec10202(UClass* EntryIconClass , const FName& EntryIconOverride , const FText& EntryDisplayName , TFunction<void(TSharedPtr<SUAFBrowser>)> EntryOnClicked)
```

Лямбда AST · строки 151–191

```
147 Захват лямбды — [&]
152 Объявляет — TSharedRef<SWidget> EntryWidget = SNew(SBox) .Padding(ChildSlotPadding) [ SNew(SHorizontalBox) .ToolTipText(EntryDisplayName) + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(IconSlotPadding) [ SNew(SAssetMenuIcon, EntryIconClass, EntryIconOverride) .IconContainerSize(IconContainerSize) .IconSize(IconSize) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(LabelSlotPadding) [ SNew(STextBlock) .Font(FAppStyle::GetFontStyle("LevelViewportContextMenu.AssetLabel.Text.Font")) .Text(EntryDisplayName) ] ];
177 Вызывает PrioritizedSection.AddEntry( FToolMenuEntry::InitMenuEntry( FName(*EntryDisplayName.ToString()), FUIAction(FExecuteAction::CreateLambda([WeakBrowser, EntryOnClicked]() { TSharedPtr<SUAFBrowser> PinnedBrowser = WeakBrowser.Pin(); if (PinnedBrowser) { EntryOnClicked(PinnedBrowser); } })), EntryWidget ) )
```

<a id="sym-339983"></a>

## UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10102::__anon0cde9ec10202::__anon0cde9ec10302

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 181 · function

```
UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10102::__anon0cde9ec10202::__anon0cde9ec10302()
```

Лямбда AST · строки 181–187

```
180 Захват лямбды — [WeakBrowser, EntryOnClicked]
182 Объявляет — TSharedPtr<SUAFBrowser> PinnedBrowser = WeakBrowser.Pin();
183 Если (PinnedBrowser)
185   Вызывает EntryOnClicked(PinnedBrowser)
```

<a id="sym-339984"></a>

## UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10102::__anon0cde9ec10402

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 219 · function

```
UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10102::__anon0cde9ec10402(TSharedPtr<SUAFBrowser> Browser)
```

Лямбда AST · строки 219–225

```
218 Захват лямбды — [WeakFactoryClass, DisplayName]
220 Объявляет — UClass* FactoryClass = WeakFactoryClass.Get();
221 Если (FactoryClass)
223   Вызывает Browser->CreateAssetWithNameDialog(FactoryClass, DisplayName)
```

<a id="sym-339985"></a>

## UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10102::__anon0cde9ec10502

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 237 · function

```
UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10102::__anon0cde9ec10502(TSharedPtr<SUAFBrowser> Browser)
```

Лямбда AST · строки 237–274

```
236 Захват лямбды — [WeakParentClass, DisplayName]
238 Объявляет — UClass* DefaultParentClass = WeakParentClass.Get();
239 Если (!DefaultParentClass)
241   Завершает вызов без значения
244 Объявляет — FClassViewerInitializationOptions Options;
245 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
246 Записывает в Options.bIsBlueprintBaseOnly значение true
247 Записывает в Options.bShowNoneOption значение false
248 Вызывает Options.ExtraPickerCommonClasses.Add(DefaultParentClass)
250 Объявляет — TSharedPtr<FUAFBlueprintParentClassFilter> Filter = MakeShared<FUAFBlueprintParentClassFilter>();
251 Вызывает Filter->AllowedParentClasses.Add(DefaultParentClass)
252 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
254 Объявляет — const FText TitleText = FText::Format( LOCTEXT("PickBlueprintParentClass", "Pick Parent Class for New {0} Blueprint"), DisplayName);
258 Объявляет — UClass* ChosenClass = nullptr;
259 Объявляет — const bool bPicked = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, DefaultParentClass);
260 Если (!bPicked)
262   Завершает вызов без значения
264 Если (!ChosenClass)
266   Записывает в ChosenClass значение DefaultParentClass
270 Объявляет — UBlueprintFactory* BPFactory = NewObject<UBlueprintFactory>(GetTransientPackage());
271 Записывает в BPFactory->ParentClass значение ChosenClass
272 Записывает в BPFactory->bSkipClassPicker значение true
273 Вызывает Browser->CreateAssetWithNameDialog(BPFactory, DisplayName)
```

<a id="sym-339986"></a>

## UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10602

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 284 · function

```
UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10602(UToolMenu* InMenu)
```

Лямбда AST · строки 284–335

```
283 Захват лямбды — []
285 Объявляет — UUAFBrowserMenuContext* Ctx = InMenu->Context.FindContext<UUAFBrowserMenuContext>();
286 Если (!Ctx)
288   Завершает вызов без значения
291 Объявляет — TSharedPtr<SUAFBrowser> Browser = Ctx ? Ctx->WeakOwningBrowser.Pin() : nullptr;
292 Если (!Browser)
294   Завершает вызов без значения
298 Если (!Browser->GetCurrentSectionFilterClasses().IsEmpty())
300   Завершает вызов без значения
303 Объявляет — TWeakPtr<SUAFBrowser> WeakBrowser = Ctx->WeakOwningBrowser;
305 Объявляет — FNewAssetContextMenu::FOnNewAssetRequested OnNewAsset = FNewAssetContextMenu::FOnNewAssetRequested::CreateLambda( [WeakBrowser](const FName& /*Path*/, TWeakObjectPtr<UClass> FactoryClass) { TSharedPtr<SUAFBrowser> PinnedBrowser = WeakBrowser.Pin(); UClass* FactoryClassPtr = FactoryClass.Get(); if (!PinnedBrowser || !FactoryClassPtr) { return; } UFactory* TempFactory = NewObject<UFactory>(GetTransientPackage(), FactoryClassPtr); PinnedBrowser->CreateAssetWithNameDialog(FactoryClassPtr, TempFactory->GetDisplayName()); });
319 Объявляет — FNewAssetContextMenu::FOnImportAssetRequested OnImport = FNewAssetContextMenu::FOnImportAssetRequested::CreateLambda( [WeakBrowser](const FName& /*Path*/) { TSharedPtr<SUAFBrowser> PinnedBrowser = WeakBrowser.Pin(); if (!PinnedBrowser) { return; } const FString NewAssetPath = PinnedBrowser->GetNewAssetPath(); FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools") .Get().ImportAssetsWithDialog(NewAssetPath); });
333 Объявляет — TArray<FName> Paths = { FName(*Browser->GetNewAssetPath()) };
334 Вызывает FNewAssetContextMenu::MakeContextMenu(InMenu, Paths, OnImport, OnNewAsset)
```

<a id="sym-339987"></a>

## UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10602::__anon0cde9ec10702

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 308 · function

```
UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10602::__anon0cde9ec10702(const FName& , TWeakObjectPtr<UClass> FactoryClass)
```

Лямбда AST · строки 308–317

```
307 Захват лямбды — [WeakBrowser]
309 Объявляет — TSharedPtr<SUAFBrowser> PinnedBrowser = WeakBrowser.Pin();
310 Объявляет — UClass* FactoryClassPtr = FactoryClass.Get();
311 Если (!PinnedBrowser || !FactoryClassPtr)
313   Завершает вызов без значения
315 Объявляет — UFactory* TempFactory = NewObject<UFactory>(GetTransientPackage(), FactoryClassPtr);
316 Вызывает PinnedBrowser->CreateAssetWithNameDialog(FactoryClassPtr, TempFactory->GetDisplayName())
```

<a id="sym-339988"></a>

## UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10602::__anon0cde9ec10802

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 322 · function

```
UE::UAF::Editor::SUAFBrowser::Construct::__anon0cde9ec10602::__anon0cde9ec10802(const FName& )
```

Лямбда AST · строки 322–331

```
321 Захват лямбды — [WeakBrowser]
323 Объявляет — TSharedPtr<SUAFBrowser> PinnedBrowser = WeakBrowser.Pin();
324 Если (!PinnedBrowser)
326   Завершает вызов без значения
328 Объявляет — const FString NewAssetPath = PinnedBrowser->GetNewAssetPath();
329 Вызывает FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools") .Get().ImportAssetsWithDialog(NewAssetPath)
```

<a id="sym-339989"></a>

## UE::UAF::Editor::SUAFBrowser::Construct_GetMainBrowserContents

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 366 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::Construct_GetMainBrowserContents()
```

AST · строки 366–387

```
368 Объявляет — bool bIsOrientedHorizontally = TabState != ETabState::SidebarTab;
369 Объявляет — EOrientation Orientation = bIsOrientedHorizontally ? EOrientation::Orient_Horizontal : EOrientation::Orient_Vertical;
371 Возвращает SNew(SSplitter) .Orientation(Orientation) +SSplitter::Slot() .Value(bIsOrientedHorizontally ? 0.85f : 0.15f) [ bIsOrientedHorizontally ? Construct_GetTaggedAssetBrowser() : Construct_GetAssetPreviewWidget() ] +SSplitter::Slot() .Value(bIsOrientedHorizontally ? 0.15f : 0.85f) [ bIsOrientedHorizontally ? Construct_GetAssetPreviewWidget() : Construct_GetTaggedAssetBrowser() ]
```

<a id="sym-339990"></a>

## UE::UAF::Editor::SUAFBrowser::Construct_GetTaggedAssetBrowser

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 389 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::Construct_GetTaggedAssetBrowser()
```

AST · строки 389–427

```
392 Объявляет — STaggedAssetBrowser::FInterfaceOverrideProfiles OverrideProfiles;
393 Записывает в OverrideProfiles.AssetViewOptionsProfileName значение FName("TaggedAssetBrowser")
394 Записывает в OverrideProfiles.DefaultFilterMenuExpansion значение EAssetTypeCategories::Animation
395 Записывает в OverrideProfiles.FilterBarSaveName значение FName("TaggedAssetBrowser.UAFBrowser")
397 Объявляет — FDefaultDetailsTabConfiguration DefaultDetailsTabConfiguration;
398 Записывает в DefaultDetailsTabConfiguration.bUseDefaultDetailsTab значение false
400 Объявляет — FSoftObjectPath CategoryConfigurationPath = GetDefault<UUAFEditorProjectSettings>()->UAFBrowserCategoryConfiguration;
401 Объявляет — UObject* CategoryConfigurationObject = CategoryConfigurationPath.TryLoad();
403 Если (UTaggedAssetBrowserConfiguration* CategoryConfiguration = Cast<UTaggedAssetBrowserConfiguration>(CategoryConfigurationObject))
405   Вызывает SAssignNew(SuggestionStrip, SUAFBrowserFilterSuggestionStrip) .OnFilterSuggestionSelected(TDelegate<void()>::CreateSP(this, &SUAFBrowser::OnFilterSuggestionSelected))
410   Вызывает SAssignNew(TaggedAssetBrowser, STaggedAssetBrowser, *CategoryConfiguration) .AvailableClasses({}) .DefaultDetailsTabConfiguration(DefaultDetailsTabConfiguration) .InterfaceOverrideProfiles(OverrideProfiles) .OnOverrideAssetPickerConfig(STaggedAssetBrowser::FOnOverrideAssetPickerConfig::CreateSP(this, &SUAFBrowser::OnOverrideAssetPickerConfig)) .OnActiveSectionChanged(STaggedAssetBrowser::FOnActiveSectionChanged::CreateSP(this, &SUAFBrowser::OnActiveSectionChanged)) .OnPrimaryFilterSelectionChanged(STaggedAssetBrowser::FOnPrimaryFilterSelectionChanged::CreateSP(this, &SUAFBrowser::OnPrimaryFilterSelectionChanged)) .AdditionalBottomWidget(SuggestionStrip)
421   Записывает в CurrentActiveSection значение TaggedAssetBrowser->GetActiveSection()
423   Возвращает TaggedAssetBrowser.ToSharedRef()
426 Возвращает SNullWidget::NullWidget
```

<a id="sym-339991"></a>

## UE::UAF::Editor::SUAFBrowser::Construct_GetAssetPreviewWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 429 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::Construct_GetAssetPreviewWidget()
```

AST · строки 429–440

```
432 Возвращает SNew(SVerticalBox) +SVerticalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Expose(AssetPreviewSlot) [ Construct_GetAssetPreviewNotSupportedWidget() ]
```

<a id="sym-339992"></a>

## UE::UAF::Editor::SUAFBrowser::Construct_GetAssetPreviewNotSupportedWidget

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 442 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::Construct_GetAssetPreviewNotSupportedWidget()
```

AST · строки 442–448

```
444 Возвращает SNew(STextBlock) .Justification(ETextJustify::Center) .AutoWrapText(true) .Text(LOCTEXT("AssetPreviewNotSetup", "Asset Preview Not Setup for Type"))
```

<a id="sym-339993"></a>

## UE::UAF::Editor::SUAFBrowser::OnOverrideAssetPickerConfig

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 450 · function

```
void UE::UAF::Editor::SUAFBrowser::OnOverrideAssetPickerConfig(FAssetPickerConfig & Config)
```

AST · строки 450–495

```
452 Объявляет — static const FString ContentBrowserIniSection = TEXT("ContentBrowser");
453 Объявляет — static const FString UAFBrowserConfigName = TEXT("UAFBrowser");
455 Вызывает Config.OnExtendAssetPickerTopBar.BindSP(this, &SUAFBrowser::OnExtendAssetPickerTopBar)
456 Вызывает Config.OnSearchTextChanged.BindSP(this, &SUAFBrowser::OnContentSearchTextChanged)
457 Записывает в Config.bAddFilterUI значение true
458 Записывает в Config.bAllowDragging значение true
459 Записывает в Config.bShowPathInColumnView значение true
460 Записывает в Config.SaveSettingsName значение UAFBrowserConfigName
463 Если (const UUAFEditorUserSettings* UAFSettings = GetDefault<UUAFEditorUserSettings>())
466   Объявляет — int32 ViewType_Discarded = INDEX_NONE;
467   Если (!GConfig->GetInt(*ContentBrowserIniSection, *(UAFBrowserConfigName + TEXT(".CurrentViewType")), ViewType_Discarded, GEditorPerProjectIni))
469     Записывает в Config.InitialAssetViewType значение EAssetViewType::Column
472   Записывает в Config.HiddenColumnNames значение UAFSettings->UAFBrowserHiddenColumns
475 Вызывает Config.OnGetAssetContextMenu.Unbind()
476 Вызывает Config.OnAssetsActivated.Unbind()
477 Вызывает Config.OnGetCustomAssetToolTip.Unbind()
479 Объявляет — auto OpenAssetCallback = [](const FAssetData& AssetData) { if (UAssetEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()) { EditorSubsystem->OpenEditorForAsset(AssetData.ToSoftObjectPath()); } };
486 Вызывает Config.OnAssetDoubleClicked.BindLambda(OpenAssetCallback)
488 Вызывает Config.OnAssetSelected.BindSP(this, &SUAFBrowser::OnAssetSelected)
489 Вызывает Config.OnAssetsDragged.BindSP(this, &SUAFBrowser::OnAssetsDragged)
490 Вызывает Config.OnColumnVisibilityChanged.BindSP(this, &SUAFBrowser::OnBrowserColumnVisibilityChanged)
491 Вызывает Config.SaveAssetViewSettingsDelegates.Add(&SaveAssetViewSettingsDelegate)
492 Вызывает Config.LoadAssetViewSettingsDelegates.Add(&LoadAssetViewSettingsDelegate)
494 Вызывает PopulatePluginFilters(Config)
```

<a id="sym-339994"></a>

## UE::UAF::Editor::SUAFBrowser::OnOverrideAssetPickerConfig::__anon0cde9ec10902

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 480 · function

```
UE::UAF::Editor::SUAFBrowser::OnOverrideAssetPickerConfig::__anon0cde9ec10902(const FAssetData& AssetData)
```

Лямбда AST · строки 480–485

```
479 Захват лямбды — []
481 Если (UAssetEditorSubsystem* EditorSubsystem = GEditor->GetEditorSubsystem<UAssetEditorSubsystem>())
483   Вызывает EditorSubsystem->OpenEditorForAsset(AssetData.ToSoftObjectPath())
```

<a id="sym-339995"></a>

## UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 497 · function

```
void UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar(TSharedRef<SHorizontalBox> InAssetPickerTopBar)
```

AST · строки 497–532

```
500 Вызывает SAssignNew(AddImportButtonContainer, SHorizontalBox)
501 Операция — AddImportButtonContainer->AddSlot() .AutoWidth() [ BuildAddImportButtons() ]
507 Операция — InAssetPickerTopBar->InsertSlot(0) .AutoWidth() [ AddImportButtonContainer.ToSharedRef() ]
513 Если (TabState == ETabState::SidebarTab || TabState == ETabState::StatusbarTab)
518   Объявляет — const int ShowDeveloperContentIndex = 2;
520   Операция — InAssetPickerTopBar->InsertSlot(ShowDeveloperContentIndex + 2) .AutoWidth() [ OnExtendAssetPickerTopBar_GetDrawerDockButton() ]
526   Операция — InAssetPickerTopBar->InsertSlot(ShowDeveloperContentIndex + 3) .AutoWidth() [ OnExtendAssetPickerTopBar_GetToggleSwapHotkeyButton() ]
```

<a id="sym-339996"></a>

## UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar_GetDrawerDockButton

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 534 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar_GetDrawerDockButton()
```

AST · строки 534–552

```
536 Если (TabState == ETabState::SidebarTab || TabState == ETabState::StatusbarTab)
538   Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("DockInLayout_Tooltip", "Docks UAF Browser in Tab.")) .ContentPadding(FMargin(2.f, 4.0f, 2.0f, 4.0f)) .OnClicked(this, &SUAFBrowser::OnDockDrawerButtonClicked) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(FAppStyle::Get().GetBrush("Icons.Layout")) ]
551 Возвращает SNullWidget::NullWidget
```

<a id="sym-339997"></a>

## UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar_GetToggleSwapHotkeyButton

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 554 · function

```
TSharedRef<SWidget> UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar_GetToggleSwapHotkeyButton()
```

AST · строки 554–584

```
556 Если (TabState == ETabState::SidebarTab || TabState == ETabState::StatusbarTab)
558   Объявляет — auto GetSwapBrowserIcon = []() -> const FSlateBrush* { if (UUAFEditorUserSettings* UAFEditorUserSettings = GetMutableDefault<UUAFEditorUserSettings>()) { return FAppStyle::Get().GetBrush(UAFEditorUserSettings->bSummonUAFBrowserHotkeyOpensSidebar ? "EditorViewport.Right" : "EditorViewport.Bottom"); } return nullptr; };
570   Возвращает SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .ToolTipText(LOCTEXT("SwapHotkey_Tooltip", "Swaps UAF Browser Hotkey Between Sidebar & StatusBar.")) .ContentPadding(FMargin(2.f, 4.0f, 2.0f, 4.0f)) .OnClicked(this, &SUAFBrowser::OnSwapHotkeyButtonClicked) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(TAttribute<const FSlateBrush*>::CreateLambda(GetSwapBrowserIcon)) ]
583 Возвращает SNullWidget::NullWidget
```

<a id="sym-339998"></a>

## UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar_GetToggleSwapHotkeyButton::__anon0cde9ec10a02

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 559 · function

```
const FSlateBrush * UE::UAF::Editor::SUAFBrowser::OnExtendAssetPickerTopBar_GetToggleSwapHotkeyButton::__anon0cde9ec10a02()
```

Лямбда AST · строки 559–568

```
558 Захват лямбды — []
560 Если (UUAFEditorUserSettings* UAFEditorUserSettings = GetMutableDefault<UUAFEditorUserSettings>())
562   Возвращает FAppStyle::Get().GetBrush(UAFEditorUserSettings->bSummonUAFBrowserHotkeyOpensSidebar ? "EditorViewport.Right" : "EditorViewport.Bottom")
567 Возвращает nullptr
```

<a id="sym-339999"></a>

## UE::UAF::Editor::SUAFBrowser::OnSwapHotkeyButtonClicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 586 · function

```
FReply UE::UAF::Editor::SUAFBrowser::OnSwapHotkeyButtonClicked()
```

AST · строки 586–599

```
588 Если (TSharedPtr<UE::Workspace::IWorkspaceEditor> HostingApp = WeakHostingApp.Pin())
590   Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->ForceDismissDrawer()
591   Вызывает HostingApp->GetTabManager()->TryDismissSidebarTab(FUAFBrowserTabSummoner::SidebarTabID)
593   Если (UUAFEditorUserSettings* UAFEditorUserSettings = GetMutableDefault<UUAFEditorUserSettings>())
595     Записывает в UAFEditorUserSettings->bSummonUAFBrowserHotkeyOpensSidebar значение !UAFEditorUserSettings->bSummonUAFBrowserHotkeyOpensSidebar
598 Возвращает FReply::Handled()
```

<a id="sym-340000"></a>

## UE::UAF::Editor::SUAFBrowser::OnDockDrawerButtonClicked

Plugins/Experimental/UAF/UAF/Source/UAFEditor/Private/Common/SUAFBrowser.cpp, строка 601 · function

```
FReply UE::UAF::Editor::SUAFBrowser::OnDockDrawerButtonClicked()
```

AST · строки 601–614

```
603 Если (TSharedPtr<UE::Workspace::IWorkspaceEditor> HostingApp = WeakHostingApp.Pin())
605   Вызывает GEditor->GetEditorSubsystem<UStatusBarSubsystem>()->ForceDismissDrawer()
606   Вызывает HostingApp->GetTabManager()->TryDismissSidebarTab(FUAFBrowserTabSummoner::SidebarTabID)
608   Если (TSharedPtr<SDockTab> ExistingTab = HostingApp->GetTabManager()->TryInvokeTab(FUAFBrowserTabSummoner::DockedTabID))
610     Вызывает ExistingTab->ActivateInParent(ETabActivationCause::SetDirectly)
613 Возвращает FReply::Handled()
```

