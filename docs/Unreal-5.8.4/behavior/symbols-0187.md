# Записи 186001–187000

[По модулям](README.md) · [Предыдущий том](symbols-0186.md) · [Следующий том](symbols-0188.md)

<a id="sym-186001"></a>

## FEnhancedActionKeyMapping::GetDisplayName

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedActionKeyMapping.h, строка 57 · prototype

```
UE_API const FText & FEnhancedActionKeyMapping::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185579)

Комментарий исходника

```
The localized display name of this key mapping
```

<a id="sym-186002"></a>

## FEnhancedActionKeyMapping::GetDisplayCategory

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedActionKeyMapping.h, строка 60 · prototype

```
UE_API const FText & FEnhancedActionKeyMapping::GetDisplayCategory() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185580)

Комментарий исходника

```
The localized display category of this key mapping
```

<a id="sym-186003"></a>

## FEnhancedActionKeyMapping::IsPlayerMappable

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedActionKeyMapping.h, строка 65 · prototype

```
UE_API bool FEnhancedActionKeyMapping::IsPlayerMappable() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185581)

Комментарий исходника

```
Returns true if this Action Key Mapping either holds a Player Mappable Key Settings or is set bIsPlayerMappable.
```

<a id="sym-186004"></a>

## FEnhancedActionKeyMapping::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedActionKeyMapping.h, строка 68 · prototype

```
UE_API EDataValidationResult FEnhancedActionKeyMapping::IsDataValid(FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185582)

<a id="sym-186005"></a>

## FEnhancedActionKeyMapping::operator ==

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedActionKeyMapping.h, строка 72 · prototype

```
UE_API bool FEnhancedActionKeyMapping::operator ==(const FEnhancedActionKeyMapping & Other) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185583)

Комментарий исходника

```
Identical comparison, including Triggers and Modifiers current inner values.
```

<a id="sym-186006"></a>

## FEnhancedActionKeyMapping::GetPlayerMappableKeySettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedActionKeyMapping.h, строка 137 · function

```
T * FEnhancedActionKeyMapping::GetPlayerMappableKeySettings() const
```

AST · строки 137–140

```
139 Возвращает Cast<T>(GetPlayerMappableKeySettings())
```

<a id="sym-186007"></a>

## FEnhancedActionKeyMapping::Equals

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedActionKeyMapping.h, строка 148 · function

```
bool FEnhancedActionKeyMapping::Equals(const FEnhancedActionKeyMapping & Other) const
```

AST · строки 148–161

```
150 Если (bIgnoreModifierAndTriggerValues)
152   Возвращает (Action == Other.Action && Key == Other.Key && CompareByObjectTypes(Modifiers, Other.Modifiers) && CompareByObjectTypes(Triggers, Other.Triggers))
157 Иначе
159   Возвращает *this == Other
```

<a id="sym-186008"></a>

## FEnhancedActionKeyMapping::CompareByObjectTypes

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedActionKeyMapping.h, строка 172 · function

```
bool FEnhancedActionKeyMapping::CompareByObjectTypes(const TArray<TObjectPtr<T>> & A,const TArray<TObjectPtr<T>> & B)
```

AST · строки 172–212

```
174 Если (A.Num() != B.Num())
176   Возвращает false
179 Цикл — for (int32 Idx = 0; Idx < A.Num(); ++Idx)
181   Объявляет — const T* ObjectA = A[Idx];
182   Объявляет — const T* ObjectB = B[Idx];
184   Если ((ObjectA == nullptr) != (ObjectB == nullptr))
187     Возвращает false
189   Если (!ObjectA)
192     Переходит к следующей итерации — continue;
195   Объявляет — const UClass* ClassA = ObjectA->GetClass();
196   Объявляет — const UClass* ClassB = ObjectB->GetClass();
198   Если (ClassA != ClassB)
201     Возвращает false
204   Если (ClassA->GetDefaultObject() != ClassB->GetDefaultObject())
207     Возвращает false
211 Возвращает true
```

<a id="sym-186009"></a>

## FBlueprintEnhancedInputActionBinding::GENERATED_USTRUCT_BODY

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputActionDelegateBinding.h, строка 16 · prototype

```
FBlueprintEnhancedInputActionBinding::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-186010"></a>

## UEnhancedInputActionDelegateBinding::BindToInputComponent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputActionDelegateBinding.h, строка 41 · prototype

```
UE_API void UEnhancedInputActionDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185585)

Комментарий исходника

```
~ Begin UInputDelegateBinding Interface
```

<a id="sym-186011"></a>

## UEnhancedInputActionValueBinding::BindToInputComponent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputActionDelegateBinding.h, строка 54 · prototype

```
UE_API void UEnhancedInputActionValueBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185587)

Комментарий исходника

```
~ Begin UInputDelegateBinding Interface
```

<a id="sym-186012"></a>

## DECLARE_DELEGATE_TwoParams

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 20 · prototype

```
DECLARE_DELEGATE_TwoParams(FInputDebugKeyHandlerSignature,FKey,FInputActionValue)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputDebugKeyHandlerSignature,FKey,FInputActionValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-186013"></a>

## DECLARE_DYNAMIC_DELEGATE_TwoParams

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 21 · prototype

```
DECLARE_DYNAMIC_DELEGATE_TwoParams(FInputDebugKeyHandlerDynamicSignature,FKey,Key,FInputActionValue,ActionValue)
```

Явное объявление · строки 21–21

```
Объявляет одноадресный делегат. Аргументы объявления — (FInputDebugKeyHandlerDynamicSignature,FKey,Key,FInputActionValue,ActionValue). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:61  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name))
```

<a id="sym-186014"></a>

## DECLARE_DELEGATE

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 24 · prototype

```
DECLARE_DELEGATE(FEnhancedInputActionHandlerSignature)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FEnhancedInputActionHandlerSignature). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-186015"></a>

## DECLARE_DELEGATE_OneParam

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 25 · prototype

```
DECLARE_DELEGATE_OneParam(FEnhancedInputActionHandlerValueSignature,const FInputActionValue &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FEnhancedInputActionHandlerValueSignature,const FInputActionValue &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-186016"></a>

## DECLARE_DELEGATE_OneParam

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 26 · prototype

```
DECLARE_DELEGATE_OneParam(FEnhancedInputActionHandlerInstanceSignature,const FInputActionInstance &)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FEnhancedInputActionHandlerInstanceSignature,const FInputActionInstance &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-186017"></a>

## DECLARE_DYNAMIC_DELEGATE_FourParams

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 33 · prototype

```
DECLARE_DYNAMIC_DELEGATE_FourParams(FEnhancedInputActionHandlerDynamicSignature,FInputActionValue,ActionValue,float,ElapsedTime,float,TriggeredTime,const UInputAction *,SourceAction)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (FEnhancedInputActionHandlerDynamicSignature,FInputActionValue,ActionValue,float,ElapsedTime,float,TriggeredTime,const UInputAction *,SourceAction). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:79  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name, Param2Type Param2Name, Param3Type Param3Name, Param4Type Param4Name))
```

<a id="sym-186018"></a>

## TEnhancedInputUnifiedDelegate::GetUObject

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 56 · function

```
UObject * TEnhancedInputUnifiedDelegate::GetUObject() const
```

AST · строки 56–59

```
58 Возвращает IsBound() ? Delegate->GetUObject() : nullptr
```

<a id="sym-186019"></a>

## TEnhancedInputUnifiedDelegate::IsBound

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 61 · function

```
bool TEnhancedInputUnifiedDelegate::IsBound() const
```

AST · строки 61–64

```
63 Возвращает Delegate.IsValid() && Delegate->IsBound()
```

<a id="sym-186020"></a>

## TEnhancedInputUnifiedDelegate::IsBoundToObject

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 66 · function

```
bool TEnhancedInputUnifiedDelegate::IsBoundToObject(FDelegateUserObjectConst Object) const
```

AST · строки 66–69

```
68 Возвращает IsBound() && Delegate->IsBoundToObject(Object)
```

<a id="sym-186021"></a>

## TEnhancedInputUnifiedDelegate::Unbind

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 71 · function

```
void TEnhancedInputUnifiedDelegate::Unbind()
```

AST · строки 71–77

```
73 Если (Delegate)
75   Вызывает Delegate->Unbind()
```

<a id="sym-186022"></a>

## TEnhancedInputUnifiedDelegate::SetShouldFireWithEditorScriptGuard

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 79 · function

```
void TEnhancedInputUnifiedDelegate::SetShouldFireWithEditorScriptGuard(const bool bNewValue)
```

Выполняет присваивание bShouldFireWithEditorScriptGuard из bNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–79

```
79 Записывает в bShouldFireWithEditorScriptGuard значение bNewValue
```

<a id="sym-186023"></a>

## TEnhancedInputUnifiedDelegate::ShouldFireWithEditorScriptGuard

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 81 · function

```
bool TEnhancedInputUnifiedDelegate::ShouldFireWithEditorScriptGuard() const
```

AST · строки 81–81

```
81 Возвращает bShouldFireWithEditorScriptGuard
```

<a id="sym-186024"></a>

## TEnhancedInputUnifiedDelegate::BindDelegate

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 87 · function

```
void TEnhancedInputUnifiedDelegate::BindDelegate(UserClass * Object,typename TSig::template TMethodPtr<UserClass,TVars...> Func,TVars...Vars)
```

AST · строки 87–91

```
89 Вызывает Unbind()
90 Записывает в Delegate значение MakeShared<TSig>(TSig::CreateUObject(Object, Func, Vars...))
```

<a id="sym-186025"></a>

## TEnhancedInputUnifiedDelegate::BindDelegate

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 96 · function

```
void TEnhancedInputUnifiedDelegate::BindDelegate(UObject * Object,const FName FuncName)
```

AST · строки 96–101

```
98 Вызывает Unbind()
99 Записывает в Delegate значение MakeShared<TSig>()
100 Вызывает Delegate->BindUFunction(Object, FuncName)
```

<a id="sym-186026"></a>

## TEnhancedInputUnifiedDelegate::BindLambda

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 105 · function

```
void TEnhancedInputUnifiedDelegate::BindLambda(FunctorType && InFunctor,VarTypes &&...Vars)
```

AST · строки 105–110

```
107 Вызывает Unbind()
108 Записывает в Delegate значение MakeShared<TSig>()
109 Вызывает Delegate->BindLambda(Forward<FunctorType>(InFunctor), Forward<VarTypes>(Vars)...)
```

<a id="sym-186027"></a>

## TEnhancedInputUnifiedDelegate::MakeDelegate

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 113 · function

```
TSig & TEnhancedInputUnifiedDelegate::MakeDelegate()
```

Границы Ctags · строки 113–118

```
115 Вызывает Unbind()
116 Записывает в Delegate значение MakeShared<TSig>()
117 Возвращает *Delegate
```

<a id="sym-186028"></a>

## TEnhancedInputUnifiedDelegate::Execute

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 121 · function

```
void TEnhancedInputUnifiedDelegate::Execute(TArgs...Args) const
```

AST · строки 121–140

```
123 Если (IsBound())
125   Ветка препроцессора — #if ENABLE_EDITOR_CALLABLE_INPUT_DELEGATES
126     Если (bShouldFireWithEditorScriptGuard)
128       Объявляет — FEditorScriptExecutionGuard ScriptGuard;
129       Вызывает Delegate->Execute(Args...)
131     Иначе
133       Вызывает Delegate->Execute(Args...)
135     Ветка препроцессора — #else
136       Вызывает Delegate->Execute(Args...)
```

<a id="sym-186029"></a>

## FInputBindingHandle::FInputBindingHandle

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 154 · prototype

```
FInputBindingHandle::FInputBindingHandle()
```

[Разбор связанной реализации](symbols-0186.md#sym-185605)

<a id="sym-186030"></a>

## FInputBindingHandle::FInputBindingHandle

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 155 · function

```
FInputBindingHandle::FInputBindingHandle(const FInputBindingHandle & CloneFrom,EInputBindingClone)
```

AST · строки 155–155

```
155 Инициализирует — : Handle(CloneFrom.Handle)
155 Пустое тело функции.
```

<a id="sym-186031"></a>

## FInputBindingHandle::~FInputBindingHandle

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 158 · prototype

```
FInputBindingHandle::~FInputBindingHandle()
```

Явное объявление · строки 158–158

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186032"></a>

## FInputBindingHandle::operator ==

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 160 · function

```
bool FInputBindingHandle::operator ==(const FInputBindingHandle & Rhs) const
```

AST · строки 160–163

```
162 Возвращает (GetHandle() == Rhs.GetHandle())
```

<a id="sym-186033"></a>

## FInputBindingHandle::GetHandle

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 165 · function

```
uint32 FInputBindingHandle::GetHandle() const
```

AST · строки 165–165

```
165 Возвращает Handle
```

<a id="sym-186034"></a>

## FEnhancedInputActionEventBinding::FEnhancedInputActionEventBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 187 · function

```
FEnhancedInputActionEventBinding::FEnhancedInputActionEventBinding(const FEnhancedInputActionEventBinding & CloneFrom,EInputBindingClone Clone)
```

AST · строки 187–191

```
187 Инициализирует — : FInputBindingHandle(CloneFrom, Clone), Action(CloneFrom.Action), TriggerEvent(CloneFrom.TriggerEvent), bConsumes(CloneFrom.bConsumes)
191 Пустое тело функции.
```

<a id="sym-186035"></a>

## FEnhancedInputActionEventBinding::FEnhancedInputActionEventBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 194 · prototype

```
FEnhancedInputActionEventBinding::FEnhancedInputActionEventBinding()
```

Явное объявление · строки 194–194

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186036"></a>

## FEnhancedInputActionEventBinding::FEnhancedInputActionEventBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 195 · function

```
FEnhancedInputActionEventBinding::FEnhancedInputActionEventBinding(const UInputAction * InAction,ETriggerEvent InTriggerEvent,const bool bRequestsConsumption=false)
```

AST · строки 195–199

```
199 Инициализирует — : Action(InAction), TriggerEvent(InTriggerEvent), bConsumes(bRequestsConsumption)
199 Пустое тело функции.
```

<a id="sym-186037"></a>

## FEnhancedInputActionEventBinding::GetAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 201 · function

```
const UInputAction * FEnhancedInputActionEventBinding::GetAction() const
```

Возвращает результат Action.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 201–201

```
201 Возвращает Action.Get()
```

<a id="sym-186038"></a>

## FEnhancedInputActionEventBinding::ShouldConsume

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 202 · function

```
bool FEnhancedInputActionEventBinding::ShouldConsume() const
```

AST · строки 202–202

```
202 Возвращает bConsumes
```

<a id="sym-186039"></a>

## FEnhancedInputActionEventBinding::GetTriggerEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 203 · function

```
ETriggerEvent FEnhancedInputActionEventBinding::GetTriggerEvent() const
```

AST · строки 203–203

```
203 Возвращает TriggerEvent
```

<a id="sym-186040"></a>

## FEnhancedInputActionEventBinding::SetShouldConsume

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 205 · function

```
void FEnhancedInputActionEventBinding::SetShouldConsume(const bool bNewConsumeValue)
```

Выполняет присваивание bConsumes из bNewConsumeValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–205

```
205 Записывает в bConsumes значение bNewConsumeValue
```

<a id="sym-186041"></a>

## FEnhancedInputActionEventBinding::Execute

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 207 · prototype

```
void FEnhancedInputActionEventBinding::Execute(const FInputActionInstance & ActionData) const
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-186042"></a>

## FEnhancedInputActionEventBinding::Clone

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 208 · prototype

```
TUniquePtr<FEnhancedInputActionEventBinding> FEnhancedInputActionEventBinding::Clone() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-186043"></a>

## FEnhancedInputActionEventBinding::SetShouldFireWithEditorScriptGuard

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 209 · prototype

```
void FEnhancedInputActionEventBinding::SetShouldFireWithEditorScriptGuard(const bool bNewValue)
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-186044"></a>

## FEnhancedInputActionEventBinding::IsBoundToObject

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 210 · prototype

```
bool FEnhancedInputActionEventBinding::IsBoundToObject(FDelegateUserObjectConst Object) const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-186045"></a>

## FEnhancedInputActionEventBinding::GetUObject

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 211 · function

```
UObject * FEnhancedInputActionEventBinding::GetUObject() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 211–211

```
211 Возвращает nullptr
```

<a id="sym-186046"></a>

## FEnhancedInputActionValueBinding::FEnhancedInputActionValueBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 227 · prototype

```
FEnhancedInputActionValueBinding::FEnhancedInputActionValueBinding()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186047"></a>

## FEnhancedInputActionValueBinding::FEnhancedInputActionValueBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 228 · function

```
FEnhancedInputActionValueBinding::FEnhancedInputActionValueBinding(const UInputAction * InAction)
```

AST · строки 228–228

```
228 Инициализирует — : Action(InAction)
228 Пустое тело функции.
```

<a id="sym-186048"></a>

## FEnhancedInputActionValueBinding::GetAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 230 · function

```
const UInputAction * FEnhancedInputActionValueBinding::GetAction() const
```

Возвращает результат Action.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 230–230

```
230 Возвращает Action.Get()
```

<a id="sym-186049"></a>

## FEnhancedInputActionValueBinding::GetValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 231 · function

```
FInputActionValue FEnhancedInputActionValueBinding::GetValue() const
```

AST · строки 231–231

```
231 Возвращает CurrentValue
```

<a id="sym-186050"></a>

## FInputDebugKeyBinding::FInputDebugKeyBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 239 · function

```
FInputDebugKeyBinding::FInputDebugKeyBinding(const FInputDebugKeyBinding & CloneFrom,EInputBindingClone Clone)
```

AST · строки 239–244

```
240 Инициализирует — : FInputBindingHandle(CloneFrom, Clone) , KeyEvent(CloneFrom.KeyEvent) , bExecuteWhenPaused(CloneFrom.bExecuteWhenPaused) , Chord(CloneFrom.Chord)
244 Пустое тело функции.
```

<a id="sym-186051"></a>

## FInputDebugKeyBinding::FInputDebugKeyBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 257 · prototype

```
FInputDebugKeyBinding::FInputDebugKeyBinding()
```

Явное объявление · строки 257–257

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186052"></a>

## FInputDebugKeyBinding::FInputDebugKeyBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 258 · function

```
FInputDebugKeyBinding::FInputDebugKeyBinding(const FInputChord InChord,const EInputEvent InKeyEvent,bool bInExecuteWhenPaused)
```

AST · строки 258–262

```
259 Инициализирует — : KeyEvent(InKeyEvent) , bExecuteWhenPaused(bInExecuteWhenPaused) , Chord(InChord)
262 Пустое тело функции.
```

<a id="sym-186053"></a>

## FInputDebugKeyBinding::Execute

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 264 · prototype

```
void FInputDebugKeyBinding::Execute(const FInputActionValue & ActionValue) const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-186054"></a>

## FInputDebugKeyBinding::Clone

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 265 · prototype

```
TUniquePtr<FInputDebugKeyBinding> FInputDebugKeyBinding::Clone() const
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-186055"></a>

## FEnhancedInputActionEventDelegateBinding::FEnhancedInputActionEventDelegateBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 279 · function

```
FEnhancedInputActionEventDelegateBinding::FEnhancedInputActionEventDelegateBinding(const FEnhancedInputActionEventDelegateBinding<TSignature> & CloneFrom,EInputBindingClone Clone)
```

AST · строки 279–283

```
280 Инициализирует — : FEnhancedInputActionEventBinding(CloneFrom, Clone), Delegate(CloneFrom.Delegate)
282 Вызывает Delegate.SetShouldFireWithEditorScriptGuard(CloneFrom.Delegate.ShouldFireWithEditorScriptGuard())
```

<a id="sym-186056"></a>

## FEnhancedInputActionEventDelegateBinding::FEnhancedInputActionEventDelegateBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 285 · function

```
FEnhancedInputActionEventDelegateBinding::FEnhancedInputActionEventDelegateBinding(const UInputAction * Action,ETriggerEvent InTriggerEvent,const bool bRequestsConsumption=false)
```

AST · строки 285–287

```
286 Инициализирует — : FEnhancedInputActionEventBinding(Action, InTriggerEvent, bRequestsConsumption)
287 Пустое тело функции.
```

<a id="sym-186057"></a>

## FEnhancedInputActionEventDelegateBinding::Execute

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 290 · prototype

```
void FEnhancedInputActionEventDelegateBinding::Execute(const FInputActionInstance & ActionData) const
```

Определения с совместимой сигнатурой в этом модуле · [вариант 1](symbols-0187.md#sym-186066) · [вариант 2](symbols-0187.md#sym-186067) · [вариант 3](symbols-0187.md#sym-186068) · [вариант 4](symbols-0187.md#sym-186069)

Комментарий исходника

```
Implemented below.
```

<a id="sym-186058"></a>

## FEnhancedInputActionEventDelegateBinding::Clone

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 291 · function

```
TUniquePtr<FEnhancedInputActionEventBinding> FEnhancedInputActionEventDelegateBinding::Clone() const
```

AST · строки 291–294

```
293 Возвращает TUniquePtr<FEnhancedInputActionEventBinding>(new FEnhancedInputActionEventDelegateBinding<TSignature>(*this, EInputBindingClone::ForceClone))
```

<a id="sym-186059"></a>

## FEnhancedInputActionEventDelegateBinding::SetShouldFireWithEditorScriptGuard

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 296 · function

```
void FEnhancedInputActionEventDelegateBinding::SetShouldFireWithEditorScriptGuard(const bool bNewValue)
```

Передаёт управление Delegate.SetShouldFireWithEditorScriptGuard с аргументами bNewValue. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает Delegate.SetShouldFireWithEditorScriptGuard(bNewValue)
```

<a id="sym-186060"></a>

## FEnhancedInputActionEventDelegateBinding::IsBoundToObject

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 301 · function

```
bool FEnhancedInputActionEventDelegateBinding::IsBoundToObject(FDelegateUserObjectConst Object) const
```

Возвращает результат Delegate.IsBoundToObject с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 301–304

```
303 Возвращает Delegate.IsBoundToObject(Object)
```

<a id="sym-186061"></a>

## FEnhancedInputActionEventDelegateBinding::GetUObject

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 306 · function

```
UObject * FEnhancedInputActionEventDelegateBinding::GetUObject() const
```

Возвращает результат Delegate.GetUObject без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 306–309

```
308 Возвращает Delegate.GetUObject()
```

<a id="sym-186062"></a>

## FInputDebugKeyDelegateBinding::FInputDebugKeyDelegateBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 318 · function

```
FInputDebugKeyDelegateBinding::FInputDebugKeyDelegateBinding(const FInputDebugKeyDelegateBinding<TSignature> & CloneFrom,EInputBindingClone Clone)
```

AST · строки 318–318

```
318 Инициализирует — : FInputDebugKeyBinding(CloneFrom, Clone), Delegate(CloneFrom.Delegate)
318 Пустое тело функции.
```

<a id="sym-186063"></a>

## FInputDebugKeyDelegateBinding::FInputDebugKeyDelegateBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 320 · function

```
FInputDebugKeyDelegateBinding::FInputDebugKeyDelegateBinding(const FInputChord Chord,const EInputEvent KeyEvent,bool bExecuteWhenPaused)
```

AST · строки 320–320

```
320 Инициализирует — : FInputDebugKeyBinding(Chord, KeyEvent, bExecuteWhenPaused)
320 Пустое тело функции.
```

<a id="sym-186064"></a>

## FInputDebugKeyDelegateBinding::Execute

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 322 · function

```
void FInputDebugKeyDelegateBinding::Execute(const FInputActionValue & ActionValue) const
```

Передаёт управление Delegate.Execute с аргументами Chord.Key, ActionValue. Сам вызов записан как отдельная инструкция.

AST · строки 322–325

```
324 Вызывает Delegate.Execute(Chord.Key, ActionValue)
```

<a id="sym-186065"></a>

## FInputDebugKeyDelegateBinding::Clone

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 326 · function

```
TUniquePtr<FInputDebugKeyBinding> FInputDebugKeyDelegateBinding::Clone() const
```

AST · строки 326–329

```
328 Возвращает TUniquePtr<FInputDebugKeyBinding>(new FInputDebugKeyDelegateBinding<TSignature>(*this, EInputBindingClone::ForceClone))
```

<a id="sym-186066"></a>

## FEnhancedInputActionEventDelegateBinding::Execute

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 338 · function

```
void FEnhancedInputActionEventDelegateBinding::Execute(const FInputActionInstance & ActionData) const
```

Передаёт управление Delegate.Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 338–341

```
340 Вызывает Delegate.Execute()
```

<a id="sym-186067"></a>

## FEnhancedInputActionEventDelegateBinding::Execute

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 344 · function

```
void FEnhancedInputActionEventDelegateBinding::Execute(const FInputActionInstance & ActionData) const
```

AST · строки 344–347

```
346 Вызывает Delegate.Execute(ActionData.GetValue())
```

<a id="sym-186068"></a>

## FEnhancedInputActionEventDelegateBinding::Execute

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 350 · function

```
void FEnhancedInputActionEventDelegateBinding::Execute(const FInputActionInstance & ActionData) const
```

Передаёт управление Delegate.Execute с аргументами ActionData. Сам вызов записан как отдельная инструкция.

AST · строки 350–353

```
352 Вызывает Delegate.Execute(ActionData)
```

<a id="sym-186069"></a>

## FEnhancedInputActionEventDelegateBinding::Execute

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 356 · function

```
void FEnhancedInputActionEventDelegateBinding::Execute(const FInputActionInstance & ActionData) const
```

AST · строки 356–359

```
358 Вызывает Delegate.Execute(ActionData.GetValue(), ActionData.GetElapsedTime(), ActionData.GetTriggeredTime(), ActionData.GetSourceAction())
```

<a id="sym-186070"></a>

## UEnhancedInputComponent::SetShouldCheckForLegacyKeyConsumption

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 406 · function

```
void UEnhancedInputComponent::SetShouldCheckForLegacyKeyConsumption(bool bNewValue)
```

Выполняет присваивание bShouldCheckForLegacyKeyConsumption из bNewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 406–406

```
406 Записывает в bShouldCheckForLegacyKeyConsumption значение bNewValue
```

<a id="sym-186071"></a>

## UEnhancedInputComponent::ShouldCheckForLegacyKeyConsumption

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 412 · prototype

```
UE_API bool UEnhancedInputComponent::ShouldCheckForLegacyKeyConsumption() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185589)

Комментарий исходника

```
Whether this component supports checking for legacy input binds that might consume keys
```

<a id="sym-186072"></a>

## UEnhancedInputComponent::SetShouldFireDelegatesInEditor

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 414 · prototype

```
UE_API void UEnhancedInputComponent::SetShouldFireDelegatesInEditor(const bool bInNewValue)
```

[Разбор связанной реализации](symbols-0186.md#sym-185590)

<a id="sym-186073"></a>

## UEnhancedInputComponent::ShouldFireDelegatesInEditor

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 416 · function

```
bool UEnhancedInputComponent::ShouldFireDelegatesInEditor() const
```

AST · строки 416–416

```
416 Возвращает bShouldFireDelegatesInEditor
```

<a id="sym-186074"></a>

## UEnhancedInputComponent::HasBindings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 423 · prototype

```
UE_API bool UEnhancedInputComponent::HasBindings() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185591)

Комментарий исходника

```
Checks whether this component has any input bindings.

@return true if any bindings are set, false otherwise.
```

<a id="sym-186075"></a>

## UEnhancedInputComponent::ClearActionEventBindings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 429 · function

```
void UEnhancedInputComponent::ClearActionEventBindings()
```

Передаёт управление EnhancedActionEventBindings.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 429–429

```
429 Вызывает EnhancedActionEventBindings.Reset()
```

<a id="sym-186076"></a>

## UEnhancedInputComponent::ClearActionValueBindings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 430 · function

```
void UEnhancedInputComponent::ClearActionValueBindings()
```

Передаёт управление EnhancedActionValueBindings.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 430–430

```
430 Вызывает EnhancedActionValueBindings.Reset()
```

<a id="sym-186077"></a>

## UEnhancedInputComponent::ClearDebugKeyBindings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 431 · function

```
void UEnhancedInputComponent::ClearDebugKeyBindings()
```

Передаёт управление DebugKeyBindings.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 431–431

```
431 Вызывает DebugKeyBindings.Reset()
```

<a id="sym-186078"></a>

## UEnhancedInputComponent::ClearActionBindings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 434 · prototype

```
UE_API void UEnhancedInputComponent::ClearActionBindings()
```

[Разбор связанной реализации](symbols-0186.md#sym-185592)

Комментарий исходника

```
Removes all action bindings.
```

<a id="sym-186079"></a>

## UEnhancedInputComponent::ClearBindingsForObject

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 437 · prototype

```
UE_API void UEnhancedInputComponent::ClearBindingsForObject(UObject * InOwner)
```

[Разбор связанной реализации](symbols-0186.md#sym-185593)

Комментарий исходника

```
Clears any input callback delegates from the given UObject
```

<a id="sym-186080"></a>

## UEnhancedInputComponent::GetActionEventBindings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 444 · function

```
const TArray<TUniquePtr<FEnhancedInputActionEventBinding>> & UEnhancedInputComponent::GetActionEventBindings() const
```

Границы Ctags · строки 444–444

```
444 Возвращает EnhancedActionEventBindings
```

<a id="sym-186081"></a>

## UEnhancedInputComponent::GetActionValueBindings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 445 · function

```
const TArray<FEnhancedInputActionValueBinding> & UEnhancedInputComponent::GetActionValueBindings() const
```

Границы Ctags · строки 445–445

```
445 Возвращает EnhancedActionValueBindings
```

<a id="sym-186082"></a>

## UEnhancedInputComponent::GetDebugKeyBindings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 446 · function

```
const TArray<TUniquePtr<FInputDebugKeyBinding>> & UEnhancedInputComponent::GetDebugKeyBindings() const
```

Границы Ctags · строки 446–446

```
446 Возвращает DebugKeyBindings
```

<a id="sym-186083"></a>

## UEnhancedInputComponent::RemoveActionEventBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 455 · prototype

```
UE_API bool UEnhancedInputComponent::RemoveActionEventBinding(const int32 BindingIndex)
```

[Разбор связанной реализации](symbols-0186.md#sym-185595)

Комментарий исходника

```
Removes the action binding at the specified index.

@param BindingIndex The index of the binding to remove.
@return Whether the binding was successfully removed.
@see BindAction, ClearActionEventBindings, GetActionEventBinding, GetNumActionEventBindings
```

<a id="sym-186084"></a>

## UEnhancedInputComponent::RemoveDebugKeyBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 456 · prototype

```
UE_API bool UEnhancedInputComponent::RemoveDebugKeyBinding(const int32 BindingIndex)
```

[Разбор связанной реализации](symbols-0186.md#sym-185597)

<a id="sym-186085"></a>

## UEnhancedInputComponent::RemoveActionValueBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 457 · prototype

```
UE_API bool UEnhancedInputComponent::RemoveActionValueBinding(const int32 BindingIndex)
```

[Разбор связанной реализации](symbols-0186.md#sym-185596)

<a id="sym-186086"></a>

## UEnhancedInputComponent::RemoveBindingByHandle

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 466 · prototype

```
UE_API bool UEnhancedInputComponent::RemoveBindingByHandle(const uint32 Handle)
```

[Разбор связанной реализации](symbols-0186.md#sym-185598)

Комментарий исходника

```
Removes the binding with the specified handle. Binding handles are unique across all bindings.

@param Handle The handle of the binding to remove.
@return Whether the binding was successfully removed.
@see BindAction, ClearActionEventBindings, GetActionEventBinding, GetNumActionEventBindings
```

<a id="sym-186087"></a>

## UEnhancedInputComponent::RemoveBinding

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 475 · prototype

```
UE_API bool UEnhancedInputComponent::RemoveBinding(const FInputBindingHandle & BindingToRemove)
```

[Разбор связанной реализации](symbols-0186.md#sym-185603)

Комментарий исходника

```
Removes an arbitrary binding

@param BindingToRemove The binding to remove, as returned by BindAction/BindActionValue/BindDebugKey
@return Whether the binding was successfully removed.
@see BindAction, BindDebugKey, ClearActionEventBindings, ClearDebugKeyBindings
```

<a id="sym-186088"></a>

## UEnhancedInputComponent::DEFINE_BIND_ACTION

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 490 · prototype

```
UEnhancedInputComponent::DEFINE_BIND_ACTION(FEnhancedInputActionHandlerSignature)
```

[Одноимённые определения макроса](macros.md#macro-393)

<a id="sym-186089"></a>

## UEnhancedInputComponent::DEFINE_BIND_ACTION

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 491 · prototype

```
UEnhancedInputComponent::DEFINE_BIND_ACTION(FEnhancedInputActionHandlerValueSignature)
```

[Одноимённые определения макроса](macros.md#macro-393)

<a id="sym-186090"></a>

## UEnhancedInputComponent::DEFINE_BIND_ACTION

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 492 · prototype

```
UEnhancedInputComponent::DEFINE_BIND_ACTION(FEnhancedInputActionHandlerInstanceSignature)
```

[Одноимённые определения макроса](macros.md#macro-393)

<a id="sym-186091"></a>

## UEnhancedInputComponent::BindAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 497 · function

```
FEnhancedInputActionEventBinding & UEnhancedInputComponent::BindAction(const UInputAction * Action,ETriggerEvent TriggerEvent,UObject * Object,FName FunctionName)
```

Границы Ctags · строки 497–503

```
499 Объявляет — TUniquePtr<FEnhancedInputActionEventDelegateBinding<FEnhancedInputActionHandlerDynamicSignature>> AB = MakeUnique<FEnhancedInputActionEventDelegateBinding<FEnhancedInputActionHandlerDynamicSignature>>(Action, TriggerEvent);
500 Вызывает AB->Delegate.BindDelegate(Object, FunctionName)
501 Вызывает AB->Delegate.SetShouldFireWithEditorScriptGuard(bShouldFireDelegatesInEditor)
502 Возвращает *EnhancedActionEventBindings.Add_GetRef(MoveTemp(AB))
```

<a id="sym-186092"></a>

## UEnhancedInputComponent::BindActionValueLambda

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 517 · function

```
FEnhancedInputActionEventBinding & UEnhancedInputComponent::BindActionValueLambda(const UInputAction * Action,ETriggerEvent TriggerEvent,FunctorType && InFunctor,VarTypes &&...Vars)
```

Границы Ctags · строки 517–525

```
519 Объявляет — TUniquePtr<FEnhancedInputActionEventDelegateBinding<FEnhancedInputActionHandlerValueSignature>> AB = MakeUnique<FEnhancedInputActionEventDelegateBinding<FEnhancedInputActionHandlerValueSignature>>(Action, TriggerEvent);
521 Вызывает AB->Delegate.BindLambda(Forward<FunctorType>(InFunctor), Forward<VarTypes>(Vars)...)
523 Вызывает AB->Delegate.SetShouldFireWithEditorScriptGuard(bShouldFireDelegatesInEditor)
524 Возвращает *EnhancedActionEventBindings.Add_GetRef(MoveTemp(AB))
```

<a id="sym-186093"></a>

## UEnhancedInputComponent::BindActionInstanceLambda

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 539 · function

```
FEnhancedInputActionEventBinding & UEnhancedInputComponent::BindActionInstanceLambda(const UInputAction * Action,ETriggerEvent TriggerEvent,FunctorType && InFunctor,VarTypes &&...Vars)
```

Границы Ctags · строки 539–547

```
541 Объявляет — TUniquePtr<FEnhancedInputActionEventDelegateBinding<FEnhancedInputActionHandlerInstanceSignature>> AB = MakeUnique<FEnhancedInputActionEventDelegateBinding<FEnhancedInputActionHandlerInstanceSignature>>(Action, TriggerEvent);
543 Вызывает AB->Delegate.BindLambda(Forward<FunctorType>(InFunctor), Forward<VarTypes>(Vars)...)
545 Вызывает AB->Delegate.SetShouldFireWithEditorScriptGuard(bShouldFireDelegatesInEditor)
546 Возвращает *EnhancedActionEventBindings.Add_GetRef(MoveTemp(AB))
```

<a id="sym-186094"></a>

## UEnhancedInputComponent::BindActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 553 · function

```
FEnhancedInputActionValueBinding & UEnhancedInputComponent::BindActionValue(const UInputAction * Action)
```

Границы Ctags · строки 553–562

```
556 Если (FEnhancedInputActionValueBinding* Existing = EnhancedActionValueBindings.FindByPredicate([Action](const FEnhancedInputActionValueBinding& TestBinding) { return TestBinding.GetAction() == Action; }))
558   Возвращает *Existing
561 Возвращает EnhancedActionValueBindings.Add_GetRef(FEnhancedInputActionValueBinding(Action))
```

<a id="sym-186095"></a>

## UEnhancedInputComponent::BindActionValue::__anon725aab5d0102

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 556 · function

```
UEnhancedInputComponent::BindActionValue::__anon725aab5d0102(const FEnhancedInputActionValueBinding& TestBinding)
```

Лямбда AST · строки 556–556

```
556 Захват лямбды — [Action]
556 Возвращает TestBinding.GetAction() == Action
```

<a id="sym-186096"></a>

## UEnhancedInputComponent::BindDebugKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 568 · function

```
FInputDebugKeyBinding & UEnhancedInputComponent::BindDebugKey(const FInputChord Chord,const EInputEvent KeyEvent,UserClass * Object,typename FInputDebugKeyHandlerSignature::TMethodPtr<UserClass> Func,bool bExecuteWhenPaused=true)
```

Границы Ctags · строки 568–576

```
570 Ветка препроцессора — #ifdef DEV_ONLY_KEY_BINDINGS_AVAILABLE
571   Объявляет — TUniquePtr<FInputDebugKeyDelegateBinding<FInputDebugKeyHandlerSignature>> KB = MakeUnique<FInputDebugKeyDelegateBinding<FInputDebugKeyHandlerSignature>>(Chord, KeyEvent, bExecuteWhenPaused);
572   Вызывает KB->Delegate.BindDelegate(Object, Func)
573   Вызывает KB->Delegate.SetShouldFireWithEditorScriptGuard(bShouldFireDelegatesInEditor)
574   Возвращает *DebugKeyBindings.Emplace_GetRef(MoveTemp(KB))
```

<a id="sym-186097"></a>

## UEnhancedInputComponent::BindDebugKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 581 · function

```
FInputDebugKeyBinding & UEnhancedInputComponent::BindDebugKey(const FInputChord Chord,const EInputEvent KeyEvent,UObject * Object,FName FunctionName,bool bExecuteWhenPaused=true)
```

Границы Ctags · строки 581–589

```
583 Ветка препроцессора — #ifdef DEV_ONLY_KEY_BINDINGS_AVAILABLE
584   Объявляет — TUniquePtr<FInputDebugKeyDelegateBinding<FInputDebugKeyHandlerDynamicSignature>> KB = MakeUnique<FInputDebugKeyDelegateBinding<FInputDebugKeyHandlerDynamicSignature>>(Chord, KeyEvent, bExecuteWhenPaused);
585   Вызывает KB->Delegate.BindDelegate(Object, FunctionName)
586   Вызывает KB->Delegate.SetShouldFireWithEditorScriptGuard(bShouldFireDelegatesInEditor)
587   Возвращает *DebugKeyBindings.Emplace_GetRef(MoveTemp(KB))
```

<a id="sym-186098"></a>

## UEnhancedInputComponent::GetBoundActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 596 · prototype

```
UE_API FInputActionValue UEnhancedInputComponent::GetBoundActionValue(const UInputAction * Action) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185604)

Комментарий исходника

```
Helper function to pull the action value for a bound action value.
```

<a id="sym-186099"></a>

## UEnhancedInputComponent::BindAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 613 · prototype

```
FInputActionBinding & UEnhancedInputComponent::BindAction(const FName ActionName,const EInputEvent KeyEvent,UserClass * Object,typename FInputActionHandlerSignature::TMethodPtr<UserClass> Func)
```

Явное объявление · строки 613–613

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-186100"></a>

## UEnhancedInputComponent::BindAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 615 · prototype

```
FInputActionBinding & UEnhancedInputComponent::BindAction(const FName ActionName,const EInputEvent KeyEvent,UserClass * Object,typename FInputActionHandlerWithKeySignature::TMethodPtr<UserClass> Func)
```

Явное объявление · строки 615–615

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-186101"></a>

## UEnhancedInputComponent::BindAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 617 · prototype

```
FInputActionBinding & UEnhancedInputComponent::BindAction(const FName ActionName,const EInputEvent KeyEvent,UserClass * Object,typename DelegateType::template TMethodPtr<UserClass> Func,VarTypes...Vars)
```

Явное объявление · строки 617–617

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-186102"></a>

## UEnhancedInputComponent::BindAxis

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 619 · prototype

```
FInputAxisBinding & UEnhancedInputComponent::BindAxis(const FName AxisName,UserClass * Object,typename FInputAxisHandlerSignature::TMethodPtr<UserClass> Func)
```

Явное объявление · строки 619–619

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-186103"></a>

## UEnhancedInputComponent::BindAxis

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 620 · prototype

```
FInputAxisBinding & UEnhancedInputComponent::BindAxis(const FName AxisName)
```

Явное объявление · строки 620–620

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-186104"></a>

## UEnhancedInputComponent::BindAxisKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 622 · prototype

```
FInputAxisKeyBinding & UEnhancedInputComponent::BindAxisKey(const FKey AxisKey,UserClass * Object,typename FInputAxisHandlerSignature::TMethodPtr<UserClass> Func)
```

Явное объявление · строки 622–622

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-186105"></a>

## UEnhancedInputComponent::BindAxisKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 623 · prototype

```
FInputAxisKeyBinding & UEnhancedInputComponent::BindAxisKey(const FKey AxisKey)
```

Явное объявление · строки 623–623

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-186106"></a>

## UEnhancedInputComponent::BindVectorAxis

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 625 · prototype

```
FInputVectorAxisBinding & UEnhancedInputComponent::BindVectorAxis(const FKey AxisKey,UserClass * Object,typename FInputVectorAxisHandlerSignature::TMethodPtr<UserClass> Func)
```

Явное объявление · строки 625–625

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-186107"></a>

## UEnhancedInputComponent::BindVectorAxis

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 626 · prototype

```
FInputVectorAxisBinding & UEnhancedInputComponent::BindVectorAxis(const FKey AxisKey)
```

Явное объявление · строки 626–626

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-186108"></a>

## UEnhancedInputComponent::BindKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 628 · prototype

```
FInputKeyBinding & UEnhancedInputComponent::BindKey(const FInputChord Chord,const EInputEvent KeyEvent,UserClass * Object,typename FInputActionHandlerSignature::TMethodPtr<UserClass> Func)
```

Явное объявление · строки 628–628

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-186109"></a>

## UEnhancedInputComponent::BindKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 630 · prototype

```
FInputKeyBinding & UEnhancedInputComponent::BindKey(const FKey Key,const EInputEvent KeyEvent,UserClass * Object,typename FInputActionHandlerSignature::TMethodPtr<UserClass> Func)
```

Явное объявление · строки 630–630

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-186110"></a>

## UEnhancedInputComponent::BindTouch

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 632 · prototype

```
FInputTouchBinding & UEnhancedInputComponent::BindTouch(const EInputEvent KeyEvent,UserClass * Object,typename FInputTouchHandlerSignature::TMethodPtr<UserClass> Func)
```

Явное объявление · строки 632–632

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-186111"></a>

## UEnhancedInputComponent::BindGesture

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputComponent.h, строка 634 · prototype

```
FInputGestureBinding & UEnhancedInputComponent::BindGesture(const FKey GestureKey,UserClass * Object,typename FInputGestureHandlerSignature::TMethodPtr<UserClass> Func)
```

Явное объявление · строки 634–634

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-186112"></a>

## UEnhancedInputDeveloperSettings::UEnhancedInputDeveloperSettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputDeveloperSettings.h, строка 48 · prototype

```
UE_API UEnhancedInputDeveloperSettings::UEnhancedInputDeveloperSettings(const FObjectInitializer & Initializer)
```

[Разбор связанной реализации](symbols-0186.md#sym-185606)

<a id="sym-186113"></a>

## UEnhancedInputLibrary::ForEachSubsystem

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 29 · prototype

```
UE_API void UEnhancedInputLibrary::ForEachSubsystem(TFunctionRef<void (IEnhancedInputSubsystemInterface *)> SubsystemPredicate)
```

[Разбор связанной реализации](symbols-0186.md#sym-185609)

Комментарий исходника

```
Call SubsystemPredicate on each registered player and standalone enhanced input subsystem.
```

<a id="sym-186114"></a>

## UEnhancedInputLibrary::RequestRebuildControlMappingsUsingContext

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 37 · prototype

```
UE_API void UEnhancedInputLibrary::RequestRebuildControlMappingsUsingContext(const UInputMappingContext * Context,bool bForceImmediately=false)
```

[Разбор связанной реализации](symbols-0186.md#sym-185610)

Комментарий исходника

```
Flag all enhanced input subsystems making use of the mapping context for reapplication of all control mappings at the end of this frame.
@param Context				Mappings will be rebuilt for all subsystems utilizing this context.
@param bForceImmediately		The mapping changes will be applied synchronously, rather than at the end of the frame, making them available to the input system on the same frame.
```

<a id="sym-186115"></a>

## UEnhancedInputLibrary::BreakInputActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 42 · prototype

```
UE_API void UEnhancedInputLibrary::BreakInputActionValue(FInputActionValue InActionValue,double & X,double & Y,double & Z,EInputActionValueType & Type)
```

[Разбор связанной реализации](symbols-0186.md#sym-185613)

Комментарий исходника

```
Breaks an ActionValue into X, Y, Z. Axes not supported by value type will be 0.
```

<a id="sym-186116"></a>

## UEnhancedInputLibrary::MakeInputActionValueOfType

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 49 · prototype

```
UE_API FInputActionValue UEnhancedInputLibrary::MakeInputActionValueOfType(double X,double Y,double Z,const EInputActionValueType ValueType)
```

[Разбор связанной реализации](symbols-0186.md#sym-185617)

Комментарий исходника

```
Builds an ActionValue from X, Y, Z. Inherits type from an existing ActionValue. Ignores axis values unused by the provided value type.
@note Intended for use in Input Modifier Modify Raw overloads to modify an existing Input Action Value.
```

<a id="sym-186117"></a>

## UEnhancedInputLibrary::GetPlayerMappableKeySettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 55 · prototype

```
UE_API UPlayerMappableKeySettings * UEnhancedInputLibrary::GetPlayerMappableKeySettings(const FEnhancedActionKeyMapping & ActionKeyMapping)
```

[Разбор связанной реализации](symbols-0186.md#sym-185614)

Комментарий исходника

```
Returns the Player Mappable Key Settings owned by the Action Key Mapping or by the referenced Input Action, or nothing based of the Setting Behavior.
```

<a id="sym-186118"></a>

## UEnhancedInputLibrary::GetMappingName

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 61 · prototype

```
UE_API FName UEnhancedInputLibrary::GetMappingName(const FEnhancedActionKeyMapping & ActionKeyMapping)
```

[Разбор связанной реализации](symbols-0186.md#sym-185615)

Комментарий исходника

```
Returns the name of the mapping based on setting behavior used. If no name is found in the Mappable Key Settings it will return the name set in Player Mappable Options if bIsPlayerMappable is true.
```

<a id="sym-186119"></a>

## UEnhancedInputLibrary::IsActionKeyMappingPlayerMappable

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 67 · prototype

```
UE_API bool UEnhancedInputLibrary::IsActionKeyMappingPlayerMappable(const FEnhancedActionKeyMapping & ActionKeyMapping)
```

[Разбор связанной реализации](symbols-0186.md#sym-185616)

Комментарий исходника

```
Returns true if this Action Key Mapping either holds a Player Mappable Key Settings or is set bIsPlayerMappable.
```

<a id="sym-186120"></a>

## UEnhancedInputLibrary::GetBoundActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 73 · prototype

```
UE_API FInputActionValue UEnhancedInputLibrary::GetBoundActionValue(AActor * Actor,const UInputAction * Action)
```

[Разбор связанной реализации](symbols-0186.md#sym-185612)

Комментарий исходника

```
GetInputActionvalue internal accessor function for actions that have been bound to from a UEnhancedInputComponent
```

<a id="sym-186121"></a>

## UEnhancedInputLibrary::Conv_InputActionValueToBool

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 79 · prototype

```
UE_API bool UEnhancedInputLibrary::Conv_InputActionValueToBool(FInputActionValue InValue)
```

[Разбор связанной реализации](symbols-0186.md#sym-185618)

Комментарий исходника

```
Interpret an InputActionValue as a boolean input
```

<a id="sym-186122"></a>

## UEnhancedInputLibrary::Conv_InputActionValueToAxis1D

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 83 · prototype

```
UE_API double UEnhancedInputLibrary::Conv_InputActionValueToAxis1D(FInputActionValue InValue)
```

[Разбор связанной реализации](symbols-0186.md#sym-185619)

Комментарий исходника

```
Interpret an InputActionValue as a 1D axis (double) input
```

<a id="sym-186123"></a>

## UEnhancedInputLibrary::Conv_InputActionValueToAxis2D

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 87 · prototype

```
UE_API FVector2D UEnhancedInputLibrary::Conv_InputActionValueToAxis2D(FInputActionValue InValue)
```

[Разбор связанной реализации](symbols-0186.md#sym-185620)

Комментарий исходника

```
Interpret an InputActionValue as a 2D axis (Vector2D) input
```

<a id="sym-186124"></a>

## UEnhancedInputLibrary::Conv_InputActionValueToAxis3D

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 91 · prototype

```
UE_API FVector UEnhancedInputLibrary::Conv_InputActionValueToAxis3D(FInputActionValue ActionValue)
```

[Разбор связанной реализации](symbols-0186.md#sym-185621)

Комментарий исходника

```
Interpret an InputActionValue as a 3D axis (Vector) input
```

<a id="sym-186125"></a>

## UEnhancedInputLibrary::Conv_InputActionValueToString

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 95 · prototype

```
UE_API FString UEnhancedInputLibrary::Conv_InputActionValueToString(FInputActionValue ActionValue)
```

[Разбор связанной реализации](symbols-0186.md#sym-185622)

Комментарий исходника

```
Converts a FInputActionValue to a string
```

<a id="sym-186126"></a>

## UEnhancedInputLibrary::Conv_TriggerEventValueToString

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 99 · prototype

```
UE_API FString UEnhancedInputLibrary::Conv_TriggerEventValueToString(const ETriggerEvent TriggerEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185623)

Комментарий исходника

```
Converts an ETriggerEvent to a string
```

<a id="sym-186127"></a>

## UEnhancedInputLibrary::FlushPlayerInput

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputLibrary.h, строка 107 · prototype

```
UE_API void UEnhancedInputLibrary::FlushPlayerInput(APlayerController * PlayerController)
```

[Разбор связанной реализации](symbols-0186.md#sym-185624)

Комментарий исходника

```
Flushes the player controller's pressed keys

@see APlayerController::FlushPressedKeys
```

<a id="sym-186128"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputModule.h, строка 15 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogEnhancedInput,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-186129"></a>

## IEnhancedInputModule::Get

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputModule.h, строка 38 · function

```
IEnhancedInputModule & IEnhancedInputModule::Get()
```

Границы Ctags · строки 38–43

```
40 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_IEnhancedInputModule_Get)
41 Объявляет — static IEnhancedInputModule& Singleton = FModuleManager::LoadModuleChecked< IEnhancedInputModule >("EnhancedInput");
42 Возвращает Singleton
```

<a id="sym-186130"></a>

## IEnhancedInputModule::IsAvailable

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputModule.h, строка 50 · function

```
bool IEnhancedInputModule::IsAvailable()
```

AST · строки 50–54

```
52 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_IEnhancedInputModule_IsAvailable)
53 Возвращает FModuleManager::Get().IsModuleLoaded("EnhancedInput")
```

<a id="sym-186131"></a>

## IEnhancedInputModule::GetLibrary

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputModule.h, строка 56 · prototype

```
UEnhancedInputLibrary * IEnhancedInputModule::GetLibrary()
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-186132"></a>

## UEnhancedInputPlatformData::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputPlatformSettings.h, строка 28 · prototype

```
UE_API EDataValidationResult UEnhancedInputPlatformData::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185644)

<a id="sym-186133"></a>

## UEnhancedInputPlatformData::GetContextRedirect

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputPlatformSettings.h, строка 34 · prototype

```
UE_API const UInputMappingContext * UEnhancedInputPlatformData::GetContextRedirect(UInputMappingContext * InContext) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185645)

Комментарий исходника

```
Returns a pointer to the desired redirect mapping context. If there isn't one, then this returns InContext.
```

<a id="sym-186134"></a>

## UEnhancedInputPlatformData::GetMappingContextRedirects

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputPlatformSettings.h, строка 37 · function

```
const TMap<TObjectPtr<const UInputMappingContext>,TObjectPtr<const UInputMappingContext>> & UEnhancedInputPlatformData::GetMappingContextRedirects() const
```

Границы Ctags · строки 37–37

```
37 Возвращает MappingContextRedirects
```

<a id="sym-186135"></a>

## UEnhancedInputPlatformSettings::Get

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputPlatformSettings.h, строка 57 · function

```
UEnhancedInputPlatformSettings * UEnhancedInputPlatformSettings::Get()
```

AST · строки 57–60

```
59 Возвращает UPlatformSettingsManager::Get().GetSettingsForPlatform<UEnhancedInputPlatformSettings>()
```

<a id="sym-186136"></a>

## UEnhancedInputPlatformSettings::GetInputData

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputPlatformSettings.h, строка 63 · function

```
const TArray<TSoftClassPtr<UEnhancedInputPlatformData>> & UEnhancedInputPlatformSettings::GetInputData() const
```

Границы Ctags · строки 63–63

```
63 Возвращает InputData
```

<a id="sym-186137"></a>

## UEnhancedInputPlatformSettings::GetAllMappingContextRedirects

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputPlatformSettings.h, строка 66 · prototype

```
UE_API void UEnhancedInputPlatformSettings::GetAllMappingContextRedirects(OUT TMap<TObjectPtr<const UInputMappingContext>,TObjectPtr<const UInputMappingContext>> & OutRedirects)
```

[Разбор связанной реализации](symbols-0186.md#sym-185646)

Комментарий исходника

```
Populates the given map with all mapping context redirects in the current platform's InputData.
```

<a id="sym-186138"></a>

## UEnhancedInputPlatformSettings::ForEachInputData

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputPlatformSettings.h, строка 69 · prototype

```
UE_API void UEnhancedInputPlatformSettings::ForEachInputData(TFunctionRef<void (const UEnhancedInputPlatformData &)> Predicate)
```

[Разбор связанной реализации](symbols-0186.md#sym-185648)

Комментарий исходника

```
Iterates each valid UEnhancedInputPlatformData that is on this platform.
```

<a id="sym-186139"></a>

## UEnhancedInputPlatformSettings::ShouldLogMappingContextRedirects

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputPlatformSettings.h, строка 72 · function

```
bool UEnhancedInputPlatformSettings::ShouldLogMappingContextRedirects() const
```

AST · строки 72–72

```
72 Возвращает bShouldLogMappingContextRedirects
```

<a id="sym-186140"></a>

## UEnhancedInputPlatformSettings::LoadInputDataClasses

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputPlatformSettings.h, строка 78 · prototype

```
UE_API void UEnhancedInputPlatformSettings::LoadInputDataClasses()
```

[Разбор связанной реализации](symbols-0186.md#sym-185649)

Комментарий исходника

```
Load the input data subclasses and cache them for later use in the InputDataClasses array.
```

<a id="sym-186141"></a>

## FModifyContextOptions::FModifyContextOptions

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 51 · function

```
FModifyContextOptions::FModifyContextOptions()
```

AST · строки 51–55

```
52 Инициализирует — : bIgnoreAllPressedKeysUntilRelease(true) , bForceImmediately(false) , bNotifyUserSettings(false)
55 Пустое тело функции.
```

<a id="sym-186142"></a>

## IEnhancedInputSubsystemInterface::GetPlayerInput

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 111 · prototype

```
UEnhancedPlayerInput * IEnhancedInputSubsystemInterface::GetPlayerInput() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-186143"></a>

## IEnhancedInputSubsystemInterface::GetUserSettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 114 · prototype

```
UE_API UEnhancedInputUserSettings * IEnhancedInputSubsystemInterface::GetUserSettings() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185653)

<a id="sym-186144"></a>

## IEnhancedInputSubsystemInterface::TrackingKeysForAllActionMappings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 119 · prototype

```
bool IEnhancedInputSubsystemInterface::TrackingKeysForAllActionMappings()
```

[Разбор связанной реализации](symbols-0186.md#sym-185654)

Комментарий исходника

```
Getter for the CVar EnhancedInput.TrackKeysForAllActionMappings which enables Enhanced Input to respect Key consumption.
```

<a id="sym-186145"></a>

## IEnhancedInputSubsystemInterface::InitalizeUserSettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 128 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::InitalizeUserSettings()
```

[Разбор связанной реализации](symbols-0186.md#sym-185652)

Комментарий исходника

```
Create a new user settings object if it is enabled in the EI developer settings.

Not every enhanced input subsystem needs user settings, so this is an optional feature.
```

<a id="sym-186146"></a>

## IEnhancedInputSubsystemInterface::BindUserSettingDelegates

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 131 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::BindUserSettingDelegates()
```

[Разбор связанной реализации](symbols-0186.md#sym-185655)

Комментарий исходника

```
Binds to any delegates of interest on the UEnhancedInputUserSettings if they are enabled in the developer settings.
```

<a id="sym-186147"></a>

## IEnhancedInputSubsystemInterface::OnUserSettingsChanged

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 135 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::OnUserSettingsChanged(UEnhancedInputUserSettings * Settings)
```

[Разбор связанной реализации](symbols-0186.md#sym-185656)

Комментарий исходника

```
Callback for when any Enhanced Input user settings have been changed (a new key mapping for example)
```

<a id="sym-186148"></a>

## IEnhancedInputSubsystemInterface::OnUserKeyProfileChanged

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 139 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::OnUserKeyProfileChanged(const UEnhancedPlayerMappableKeyProfile * InNewProfile)
```

[Разбор связанной реализации](symbols-0186.md#sym-185657)

Комментарий исходника

```
A callback for when the user has applied a new mappable key profile.
```

<a id="sym-186149"></a>

## IEnhancedInputSubsystemInterface::InjectInputForAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 153 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::InjectInputForAction(const UInputAction * Action,FInputActionValue RawValue,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

[Разбор связанной реализации](symbols-0186.md#sym-185658)

Комментарий исходника

```
Input simulation via injection. Runs modifiers and triggers delegates as if the input had come through the underlying input system as FKeys.
Applies action modifiers and triggers on top.

@param Action		The Input Action to set inject input for
@param RawValue		The value to set the action to
@param Modifiers		The modifiers to apply to the injected input.
@param Triggers		The triggers to apply to the injected input.
```

<a id="sym-186150"></a>

## IEnhancedInputSubsystemInterface::InjectInputVectorForAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 165 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::InjectInputVectorForAction(const UInputAction * Action,FVector Value,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

[Разбор связанной реализации](symbols-0186.md#sym-185659)

Комментарий исходника

```
Input simulation via injection. Runs modifiers and triggers delegates as if the input had come through the underlying input system as FKeys.
Applies action modifiers and triggers on top.

@param Action		The Input Action to set inject input for
@param Value			The value to set the action to (the type will be controlled by the Action)
@param Modifiers		The modifiers to apply to the injected input.
@param Triggers		The triggers to apply to the injected input.
```

<a id="sym-186151"></a>

## IEnhancedInputSubsystemInterface::InjectInputForPlayerMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 177 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::InjectInputForPlayerMapping(const FName MappingName,FInputActionValue RawValue,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

[Разбор связанной реализации](symbols-0186.md#sym-185660)

Комментарий исходника

```
Input simulation via injection. Runs modifiers and triggers delegates as if the input had come through the underlying input system as FKeys.
Applies action modifiers and triggers on top.

@param MappingName		The name of the player mapping that can be used for look up an associated UInputAction object.
@param RawValue			The value to set the action to
@param Modifiers			The modifiers to apply to the injected input.
@param Triggers			The triggers to apply to the injected input.
```

<a id="sym-186152"></a>

## IEnhancedInputSubsystemInterface::InjectInputVectorForPlayerMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 189 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::InjectInputVectorForPlayerMapping(const FName MappingName,FVector Value,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

[Разбор связанной реализации](symbols-0186.md#sym-185668)

Комментарий исходника

```
Input simulation via injection. Runs modifiers and triggers delegates as if the input had come through the underlying input system as FKeys.
Applies action modifiers and triggers on top.

@param MappingName		The name of the player mapping that can be used for look up an associated UInputAction object.
@param Value				The value to set the action to (the type will be controlled by the Action)
@param Modifiers			The modifiers to apply to the injected input.
@param Triggers			The triggers to apply to the injected input.
```

<a id="sym-186153"></a>

## IEnhancedInputSubsystemInterface::StartContinuousInputInjectionForAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 200 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::StartContinuousInputInjectionForAction(const UInputAction * Action,FInputActionValue RawValue,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

[Разбор связанной реализации](symbols-0186.md#sym-185661)

Комментарий исходника

```
Starts simulation of input via injection. This injects the given input every tick until it is stopped with StopContinuousInputInjectionForAction.

@param Action		The Input Action to set inject input for
@param RawValue		The value to set the action to (the type will be controlled by the Action)
@param Modifiers		The modifiers to apply to the injected input.
@param Triggers		The triggers to apply to the injected input.
```

<a id="sym-186154"></a>

## IEnhancedInputSubsystemInterface::StartContinuousInputInjectionForPlayerMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 211 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::StartContinuousInputInjectionForPlayerMapping(const FName MappingName,FInputActionValue RawValue,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers)
```

[Разбор связанной реализации](symbols-0186.md#sym-185662)

Комментарий исходника

```
Starts simulation of input via injection. This injects the given input every tick until it is stopped with StopContinuousInputInjectionForAction.

@param MappingName		The name of the player mapping that can be used for look up an associated UInputAction object.
@param RawValue			The value to set the action to (the type will be controlled by the Action)
@param Modifiers			The modifiers to apply to the injected input.
@param Triggers			The triggers to apply to the injected input.
```

<a id="sym-186155"></a>

## IEnhancedInputSubsystemInterface::UpdateValueOfContinuousInputInjectionForAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 220 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::UpdateValueOfContinuousInputInjectionForAction(const UInputAction * Action,FInputActionValue RawValue)
```

[Разбор связанной реализации](symbols-0186.md#sym-185663)

Комментарий исходника

```
Update the value of a continuous input injection, preserving the state of triggers and modifiers.

@param Action	The Input Action to set inject input for
@param RawValue	The value to set the action to (the type will be controlled by the Action)
```

<a id="sym-186156"></a>

## IEnhancedInputSubsystemInterface::UpdateValueOfContinuousInputInjectionForPlayerMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 229 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::UpdateValueOfContinuousInputInjectionForPlayerMapping(const FName MappingName,FInputActionValue RawValue)
```

[Разбор связанной реализации](symbols-0186.md#sym-185664)

Комментарий исходника

```
Update the value of a continuous input injection for the given player mapping name, preserving the state of triggers and modifiers.

@param MappingName	The name of the player mapping that can be used for look up an associated UInputAction object.
@param RawValue		The value to set the action to (the type will be controlled by the Action)
```

<a id="sym-186157"></a>

## IEnhancedInputSubsystemInterface::StopContinuousInputInjectionForAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 237 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::StopContinuousInputInjectionForAction(const UInputAction * Action)
```

[Разбор связанной реализации](symbols-0186.md#sym-185665)

Комментарий исходника

```
Stops continuous input injection for the given action.

@param Action		The action to stop injecting input for
```

<a id="sym-186158"></a>

## IEnhancedInputSubsystemInterface::StopContinuousInputInjectionForPlayerMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 245 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::StopContinuousInputInjectionForPlayerMapping(const FName MappingName)
```

[Разбор связанной реализации](symbols-0186.md#sym-185666)

Комментарий исходника

```
Stops continuous input injection for the given player mapping name.

@param MappingName		The name of the player mapping that can be used for look up an associated UInputAction object.
```

<a id="sym-186159"></a>

## IEnhancedInputSubsystemInterface::HasContinuousInputInjectionForAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 250 · prototype

```
UE_API bool IEnhancedInputSubsystemInterface::HasContinuousInputInjectionForAction(const UInputAction * Action) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185667)

Комментарий исходника

```
Determines if there is a continuous input injection for the given action.
```

<a id="sym-186160"></a>

## IEnhancedInputSubsystemInterface::ClearAllMappings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 256 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::ClearAllMappings()
```

[Разбор связанной реализации](symbols-0186.md#sym-185669)

Комментарий исходника

```
Remove all applied mapping contexts.
```

<a id="sym-186161"></a>

## IEnhancedInputSubsystemInterface::AddMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 265 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::AddMappingContext(const UInputMappingContext * MappingContext,int32 Priority,const FModifyContextOptions & Options=FModifyContextOptions ())
```

[Разбор связанной реализации](symbols-0186.md#sym-185670)

Комментарий исходника

```
Add a control mapping context.
@param MappingContext		A set of key to action mappings to apply to this player
@param Priority				Higher priority mappings will be applied first and, if they consume input, will block lower priority mappings.
@param Options				Options to consider when adding this mapping context.
```

<a id="sym-186162"></a>

## IEnhancedInputSubsystemInterface::RemoveMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 274 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::RemoveMappingContext(const UInputMappingContext * MappingContext,const FModifyContextOptions & Options=FModifyContextOptions ())
```

[Разбор связанной реализации](symbols-0186.md#sym-185671)

Комментарий исходника

```
Remove a specific control context. 
This is safe to call even if the context is not applied.
@param MappingContext		Context to remove from the player
@param Options			Options to consider when removing this input mapping context
```

<a id="sym-186163"></a>

## IEnhancedInputSubsystemInterface::GetInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 282 · prototype

```
UE_API FGameplayTagContainer IEnhancedInputSubsystemInterface::GetInputMode() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185672)

Комментарий исходника

```
Returns the current input mode set on Enhanced Input. This mode will control what mappings are 
currently being processed by the player. If the Input Mapping Context's InputModeQuery is
not empty and does not match this tag container, then it's mappings will not be processed.
```

<a id="sym-186164"></a>

## IEnhancedInputSubsystemInterface::SetInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 291 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::SetInputMode(const FGameplayTagContainer & NewMode,const FModifyContextOptions & Options=FModifyContextOptions ())
```

[Разбор связанной реализации](symbols-0186.md#sym-185673)

Комментарий исходника

```
Sets the current input mode on the player and triggers a rebuild of control mappings.

@param NewMode The new input mode tag container to use
@param Options Options for how to treat the control mappings rebuild.
```

<a id="sym-186165"></a>

## IEnhancedInputSubsystemInterface::AppendTagsToInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 300 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::AppendTagsToInputMode(const FGameplayTagContainer & TagsToAdd,const FModifyContextOptions & Options=FModifyContextOptions ())
```

[Разбор связанной реализации](symbols-0186.md#sym-185674)

Комментарий исходника

```
Appends the given "TagsToAdd" to the current input mode tag container and triggers a rebuild of control mappings.
 
@param TagsToAdd	The gameplay tag container to append 
@param Options	Options for how to treat the control mappings rebuild
```

<a id="sym-186166"></a>

## IEnhancedInputSubsystemInterface::AddTagToInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 309 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::AddTagToInputMode(const FGameplayTag & TagToAdd,const FModifyContextOptions & Options=FModifyContextOptions ())
```

[Разбор связанной реализации](symbols-0186.md#sym-185675)

Комментарий исходника

```
Adds the given "TagToAdd" to the current input mode tag container and triggers a rebuild of control mappings.

@param TagToAdd	The gameplay tag to add to the current input mode tag container
@param Options	Options for how to treat the control mappings rebuild
```

<a id="sym-186167"></a>

## IEnhancedInputSubsystemInterface::RemoveTagsFromInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 318 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::RemoveTagsFromInputMode(const FGameplayTagContainer & TagsToRemove,const FModifyContextOptions & Options=FModifyContextOptions ())
```

[Разбор связанной реализации](symbols-0186.md#sym-185676)

Комментарий исходника

```
Removes tags from the current input mode and triggers a rebuild of control mappings.

@param TagsToRemove Tags to remove from the current input mode tag container
@param Options		Options for how to treat the control mappings rebuild
```

<a id="sym-186168"></a>

## IEnhancedInputSubsystemInterface::RemoveTagFromInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 327 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::RemoveTagFromInputMode(const FGameplayTag & TagToRemove,const FModifyContextOptions & Options=FModifyContextOptions ())
```

[Разбор связанной реализации](symbols-0186.md#sym-185677)

Комментарий исходника

```
Removes the given tag from the current input mode and triggers a rebuild of control mappings.

@param TagToRemove	The tag to remove from the current input mode 
@param Options		Options for how to treat the control mappings rebuild
```

<a id="sym-186169"></a>

## IEnhancedInputSubsystemInterface::RequestRebuildControlMappings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 336 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::RequestRebuildControlMappings(const FModifyContextOptions & Options=FModifyContextOptions (),EInputMappingRebuildType RebuildType=EInputMappingRebuildType::Rebuild)
```

[Разбор связанной реализации](symbols-0186.md#sym-185678)

Комментарий исходника

```
Flag player for reapplication of all mapping contexts at the end of this frame.
This is called automatically when adding or removing mappings contexts.

@param Options		Options to consider when removing this input mapping context
```

<a id="sym-186170"></a>

## IEnhancedInputSubsystemInterface::QueryMapKeyInActiveContextSet

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 349 · prototype

```
UE_API EMappingQueryResult IEnhancedInputSubsystemInterface::QueryMapKeyInActiveContextSet(const UInputMappingContext * InputContext,const UInputAction * Action,FKey Key,TArray<FMappingQueryIssue> & OutIssues,EMappingQueryIssue BlockingIssues)
```

[Разбор связанной реализации](symbols-0186.md#sym-185679)

Комментарий исходника

```
Check if a key mapping is safe to add to a given mapping context within the set of active contexts currently applied to the player controller.
@param InputContext		Mapping context to which the action/key mapping is intended to be added
@param Action			Action that can be triggered by the key
@param Key				Key that will provide input values towards triggering the action
@param OutIssues			Issues that may cause this mapping to be invalid (at your discretion). Any potential issues will be recorded, even if not present in FatalIssues.
@param BlockingIssues	All issues that should be considered fatal as a bitset.
@return					Summary of resulting issues.
@see QueryMapKeyInContextSet
```

<a id="sym-186171"></a>

## IEnhancedInputSubsystemInterface::QueryMapKeyInContextSet

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 363 · prototype

```
UE_API EMappingQueryResult IEnhancedInputSubsystemInterface::QueryMapKeyInContextSet(const TArray<UInputMappingContext * > & PrioritizedActiveContexts,const UInputMappingContext * InputContext,const UInputAction * Action,FKey Key,TArray<FMappingQueryIssue> & OutIssues,EMappingQueryIssue BlockingIssues)
```

[Разбор связанной реализации](symbols-0186.md#sym-185681)

Комментарий исходника

```
Check if a key mapping is safe to add to a collection of mapping contexts
@param PrioritizedActiveContexts	Set of mapping contexts to test against ordered by priority such that earlier entries take precedence over later ones.
@param InputContext		Mapping context to which the action/key mapping is intended to be applied. NOTE: This context must be present in PrioritizedActiveContexts.
@param Action			Action that is triggered by the key
@param Key				Key that will provide input values towards triggering the action
@param OutIssues			Issues that may cause this mapping to be invalid (at your discretion). Any potential issues will be recorded, even if not present in FatalIssues.
@param BlockingIssues	All issues that should be considered fatal as a bitset.
@return					Summary of resulting issues.
@see QueryMapKeyInActiveContextSet
```

<a id="sym-186172"></a>

## IEnhancedInputSubsystemInterface::HasMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 368 · prototype

```
UE_API bool IEnhancedInputSubsystemInterface::HasMappingContext(const UInputMappingContext * MappingContext) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185688)

Комментарий исходника

```
Check if a mapping context is applied to this subsystem's owner.
```

<a id="sym-186173"></a>

## IEnhancedInputSubsystemInterface::HasMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 378 · prototype

```
UE_API bool IEnhancedInputSubsystemInterface::HasMappingContext(const UInputMappingContext * MappingContext,int32 & OutFoundPriority) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185689)

Комментарий исходника

```
Check if a mapping context is applied to this subsystem's owner.

@param MappingContext		The mapping context to search for on the subsystem's owner.
@param OutFoundPriority		The priority of the mapping context if it is applied. -1 if the context is not applied	
@return	True if the mapping context is applied
```

<a id="sym-186174"></a>

## IEnhancedInputSubsystemInterface::QueryKeysMappedToAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 384 · prototype

```
UE_API TArray<FKey> IEnhancedInputSubsystemInterface::QueryKeysMappedToAction(const UInputAction * Action) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185690)

Комментарий исходника

```
Returns the keys mapped to the given action in the active input mapping contexts.
```

<a id="sym-186175"></a>

## IEnhancedInputSubsystemInterface::GetAllPlayerMappableActionKeyMappings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 390 · prototype

```
UE_API TArray<FEnhancedActionKeyMapping> IEnhancedInputSubsystemInterface::GetAllPlayerMappableActionKeyMappings() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185691)

Комментарий исходника

```
Get an array of the currently applied key mappings that are marked as Player Mappable.
```

<a id="sym-186176"></a>

## IEnhancedInputSubsystemInterface::ValidateTrackedMappingContextsAreUnregistered

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 393 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::ValidateTrackedMappingContextsAreUnregistered() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185692)

Комментарий исходника

```
Logs warnings for any currently applied Input Mapping Contexts that have a tracked RegistrationTrackingMode to detect leaks
```

<a id="sym-186177"></a>

## IEnhancedInputSubsystemInterface::TickForcedInput

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 401 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::TickForcedInput(float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185703)

Комментарий исходника

```
Ticks any forced/injected input to the subsystem's player input. If you want support for ApplyForcedInput
in a subsytem implementing this interface, then you must call this function.
```

<a id="sym-186178"></a>

## IEnhancedInputSubsystemInterface::HandleControlMappingRebuildDelegate

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 411 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::HandleControlMappingRebuildDelegate()
```

[Разбор связанной реализации](symbols-0186.md#sym-185704)

Комментарий исходника

```
Called each tick from the Enhanced Input module.

If bControlMappingsRebuiltThisTick is true this tick, then call the ControlMappingsRebuiltThisFrame
function and reset the bControlMappingsRebuiltThisTick flag to false.

This gives an implementor of this interface an oppurtunity to add in a nice blueprint useable delegate.
```

<a id="sym-186179"></a>

## IEnhancedInputSubsystemInterface::ControlMappingsRebuiltThisFrame

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 414 · function

```
void IEnhancedInputSubsystemInterface::ControlMappingsRebuiltThisFrame()
```

AST · строки 414–414

```
414 Пустое тело функции.
```

<a id="sym-186180"></a>

## IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 417 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::ShowMappingContextDebugInfo(UCanvas * Canvas,const UEnhancedPlayerInput * PlayerInput)
```

[Разбор связанной реализации](symbols-0186.md#sym-185713)

Комментарий исходника

```
helper function to display debug about mapping context info
```

<a id="sym-186181"></a>

## IEnhancedInputSubsystemInterface::GetContinuouslyInjectedInputs

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 424 · prototype

```
TMap<TObjectPtr<const UInputAction>,FInjectedInput> & IEnhancedInputSubsystemInterface::GetContinuouslyInjectedInputs()
```

Явное объявление · строки 424–424

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-186182"></a>

## IEnhancedInputSubsystemInterface::ApplyForcedInput

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 429 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::ApplyForcedInput(const UInputAction * Action,FInputActionValue Value)
```

[Разбор связанной реализации](symbols-0186.md#sym-185705)

Комментарий исходника

```
Forced actions/keys for debug. These will be applied each tick once set even if zeroed, until removed.
```

<a id="sym-186183"></a>

## IEnhancedInputSubsystemInterface::ApplyForcedInput

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 430 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::ApplyForcedInput(FKey Key,FInputActionValue Value)
```

[Разбор связанной реализации](symbols-0186.md#sym-185706)

<a id="sym-186184"></a>

## IEnhancedInputSubsystemInterface::RemoveForcedInput

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 431 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::RemoveForcedInput(const UInputAction * Action)
```

[Разбор связанной реализации](symbols-0186.md#sym-185707)

<a id="sym-186185"></a>

## IEnhancedInputSubsystemInterface::RemoveForcedInput

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 432 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::RemoveForcedInput(FKey Key)
```

[Разбор связанной реализации](symbols-0186.md#sym-185708)

<a id="sym-186186"></a>

## IEnhancedInputSubsystemInterface::InjectChordBlockers

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 434 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::InjectChordBlockers(const TArray<int32> & ChordedMappings)
```

[Разбор связанной реализации](symbols-0186.md#sym-185683)

<a id="sym-186187"></a>

## IEnhancedInputSubsystemInterface::HasTriggerWith

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 435 · prototype

```
UE_API bool IEnhancedInputSubsystemInterface::HasTriggerWith(TFunctionRef<bool (const class UInputTrigger *)> TestFn,const TArray<class UInputTrigger * > & Triggers)
```

[Разбор связанной реализации](symbols-0186.md#sym-185682)

<a id="sym-186188"></a>

## IEnhancedInputSubsystemInterface::ReorderMappings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 443 · prototype

```
UE_API TArray<FEnhancedActionKeyMapping> IEnhancedInputSubsystemInterface::ReorderMappings(const TArray<FEnhancedActionKeyMapping> & UnorderedMappings,TArray<UEnhancedPlayerInput::FDependentChordTracker> & OUT DependentChordActions)
```

[Разбор связанной реализации](symbols-0186.md#sym-185693)

Комментарий исходника

```
Reorder the given UnordedMappings such that chording mappings > chorded mappings > everything else.
This is used to ensure mappings within a single context are evaluated in the correct order to support chording.
Populate the DependentChordActions array with any chorded triggers so that we can detect which ones should be triggered
later.
```

<a id="sym-186189"></a>

## IEnhancedInputSubsystemInterface::RebuildControlMappings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 448 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::RebuildControlMappings()
```

[Разбор связанной реализации](symbols-0186.md#sym-185697)

Комментарий исходника

```
Reapply all control mappings to players pending a rebuild
```

<a id="sym-186190"></a>

## IEnhancedInputSubsystemInterface::ApplyAxisPropertyModifiers

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 451 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::ApplyAxisPropertyModifiers(UEnhancedPlayerInput * PlayerInput,struct FEnhancedActionKeyMapping & Mapping) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185685)

Комментарий исходника

```
Convert input settings axis config to modifiers for a given mapping
```

<a id="sym-186191"></a>

## IEnhancedInputSubsystemInterface::FInjectedKeyData::FInjectedKeyData

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 460 · prototype

```
IEnhancedInputSubsystemInterface::FInjectedKeyData::FInjectedKeyData()
```

Явное объявление · строки 460–460

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186192"></a>

## IEnhancedInputSubsystemInterface::FInjectedKeyData::FInjectedKeyData

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 462 · function

```
IEnhancedInputSubsystemInterface::FInjectedKeyData::FInjectedKeyData(const FInputActionValue & Value)
```

AST · строки 462–465

```
463 Инициализирует — : InputValue(Value) , LastInjectedValue(FInputActionValue(FVector::ZeroVector))
465 Пустое тело функции.
```

<a id="sym-186193"></a>

## IEnhancedInputSubsystemInterface::ShowDebugInfo

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 515 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::ShowDebugInfo(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0186.md#sym-185721)

Комментарий исходника

```
Debug visualization for enhanced input local player subsystem
```

<a id="sym-186194"></a>

## IEnhancedInputSubsystemInterface::GetAllRelevantInputModifiersForDebug

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 518 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::GetAllRelevantInputModifiersForDebug(const UEnhancedPlayerInput * PlayerInput,const FInputActionInstance * InstanceData,OUT TArray<UInputModifier * > & OutModifiers)
```

[Разбор связанной реализации](symbols-0186.md#sym-185722)

Комментарий исходника

```
Gather any UInputModifiers on the given Player Input and Instance data that need to be visualized for debugging
```

<a id="sym-186195"></a>

## IEnhancedInputSubsystemInterface::ShowDebugActionModifiers

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 520 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::ShowDebugActionModifiers(UCanvas * Canvas,const UInputAction * Action)
```

[Разбор связанной реализации](symbols-0186.md#sym-185723)

<a id="sym-186196"></a>

## IEnhancedInputSubsystemInterface::PurgeDebugVisualizations

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystemInterface.h, строка 521 · prototype

```
UE_API void IEnhancedInputSubsystemInterface::PurgeDebugVisualizations()
```

[Разбор связанной реализации](symbols-0186.md#sym-185728)

<a id="sym-186197"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 17 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWorldSubsystemInput,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-186198"></a>

## UEnhancedInputLocalPlayerSubsystem::Deinitialize

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 28 · prototype

```
UE_API void UEnhancedInputLocalPlayerSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0186.md#sym-185730)

Комментарий исходника

```
Begin ULocalPlayerSubsystem
```

<a id="sym-186199"></a>

## UEnhancedInputLocalPlayerSubsystem::PlayerControllerChanged

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 29 · prototype

```
UE_API void UEnhancedInputLocalPlayerSubsystem::PlayerControllerChanged(APlayerController * NewPlayerController)
```

[Разбор связанной реализации](symbols-0186.md#sym-185731)

<a id="sym-186200"></a>

## UEnhancedInputLocalPlayerSubsystem::GetPlayerInput

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 33 · prototype

```
UE_API UEnhancedPlayerInput * UEnhancedInputLocalPlayerSubsystem::GetPlayerInput() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185732)

Комментарий исходника

```
Begin IEnhancedInputSubsystemInterface
```

<a id="sym-186201"></a>

## UEnhancedInputLocalPlayerSubsystem::GetUserSettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 34 · prototype

```
UE_API UEnhancedInputUserSettings * UEnhancedInputLocalPlayerSubsystem::GetUserSettings() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185733)

<a id="sym-186202"></a>

## UEnhancedInputLocalPlayerSubsystem::InitalizeUserSettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 35 · prototype

```
UE_API void UEnhancedInputLocalPlayerSubsystem::InitalizeUserSettings()
```

[Разбор связанной реализации](symbols-0186.md#sym-185734)

<a id="sym-186203"></a>

## UEnhancedInputLocalPlayerSubsystem::ControlMappingsRebuiltThisFrame

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 36 · prototype

```
UE_API void UEnhancedInputLocalPlayerSubsystem::ControlMappingsRebuiltThisFrame()
```

[Разбор связанной реализации](symbols-0186.md#sym-185735)

<a id="sym-186204"></a>

## UEnhancedInputLocalPlayerSubsystem::AddMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 37 · prototype

```
UE_API void UEnhancedInputLocalPlayerSubsystem::AddMappingContext(const UInputMappingContext * MappingContext,int32 Priority,const FModifyContextOptions & Options=FModifyContextOptions ())
```

[Разбор связанной реализации](symbols-0186.md#sym-185736)

<a id="sym-186205"></a>

## UEnhancedInputLocalPlayerSubsystem::RemoveMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 38 · prototype

```
UE_API void UEnhancedInputLocalPlayerSubsystem::RemoveMappingContext(const UInputMappingContext * MappingContext,const FModifyContextOptions & Options=FModifyContextOptions ())
```

[Разбор связанной реализации](symbols-0186.md#sym-185737)

<a id="sym-186206"></a>

## UEnhancedInputLocalPlayerSubsystem::GetContinuouslyInjectedInputs

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 40 · function

```
TMap<TObjectPtr<const UInputAction>,FInjectedInput> & UEnhancedInputLocalPlayerSubsystem::GetContinuouslyInjectedInputs()
```

Границы Ctags · строки 40–40

```
40 Возвращает ContinuouslyInjectedInputs
```

<a id="sym-186207"></a>

## UEnhancedInputLocalPlayerSubsystem::GetUserSettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 46 · function

```
UserSettingClass * UEnhancedInputLocalPlayerSubsystem::GetUserSettings() const
```

AST · строки 46–49

```
48 Возвращает Cast<UserSettingClass>(GetUserSettings())
```

<a id="sym-186208"></a>

## UEnhancedInputLocalPlayerSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 52 · prototype

```
UEnhancedInputLocalPlayerSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FOnControlMappingsRebuilt)
```

Явное объявление · строки 52–52

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnControlMappingsRebuilt). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-186209"></a>

## UEnhancedInputLocalPlayerSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 53 · prototype

```
UEnhancedInputLocalPlayerSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMappingContextAdded,const UInputMappingContext *,MappingContext)
```

Явное объявление · строки 53–53

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMappingContextAdded,const UInputMappingContext *,MappingContext). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-186210"></a>

## UEnhancedInputLocalPlayerSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 54 · prototype

```
UEnhancedInputLocalPlayerSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnMappingContextRemoved,const UInputMappingContext *,MappingContext)
```

Явное объявление · строки 54–54

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnMappingContextRemoved,const UInputMappingContext *,MappingContext). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-186211"></a>

## UEnhancedInputLocalPlayerSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 55 · prototype

```
UEnhancedInputLocalPlayerSubsystem::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FOnUserSettingsPostInitialized,const UEnhancedInputUserSettings *,Settings)
```

Явное объявление · строки 55–55

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnUserSettingsPostInitialized,const UEnhancedInputUserSettings *,Settings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-186212"></a>

## UEnhancedInputWorldSubsystem::ShouldCreateSubsystem

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 121 · prototype

```
UE_API bool UEnhancedInputWorldSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185738)

Комментарий исходника

```
~ Begin UWorldSubsystem interface
```

<a id="sym-186213"></a>

## UEnhancedInputWorldSubsystem::Initialize

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 122 · prototype

```
UE_API void UEnhancedInputWorldSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0186.md#sym-185739)

<a id="sym-186214"></a>

## UEnhancedInputWorldSubsystem::Deinitialize

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 123 · prototype

```
UE_API void UEnhancedInputWorldSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0186.md#sym-185740)

<a id="sym-186215"></a>

## UEnhancedInputWorldSubsystem::DoesSupportWorldType

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 125 · prototype

```
UE_API bool UEnhancedInputWorldSubsystem::DoesSupportWorldType(const EWorldType::Type WorldType) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185741)

<a id="sym-186216"></a>

## UEnhancedInputWorldSubsystem::GetPlayerInput

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 130 · prototype

```
UE_API UEnhancedPlayerInput * UEnhancedInputWorldSubsystem::GetPlayerInput() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185748)

Комментарий исходника

```
~ Begin IEnhancedInputSubsystemInterface
```

<a id="sym-186217"></a>

## UEnhancedInputWorldSubsystem::ShowDebugInfo

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 131 · prototype

```
UE_API void UEnhancedInputWorldSubsystem::ShowDebugInfo(UCanvas * Canvas)
```

[Разбор связанной реализации](symbols-0186.md#sym-185749)

<a id="sym-186218"></a>

## UEnhancedInputWorldSubsystem::GetContinuouslyInjectedInputs

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 133 · function

```
TMap<TObjectPtr<const UInputAction>,FInjectedInput> & UEnhancedInputWorldSubsystem::GetContinuouslyInjectedInputs()
```

Границы Ctags · строки 133–133

```
133 Возвращает ContinuouslyInjectedInputs
```

<a id="sym-186219"></a>

## UEnhancedInputWorldSubsystem::AddActorInputComponent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 139 · prototype

```
UE_API void UEnhancedInputWorldSubsystem::AddActorInputComponent(AActor * Actor)
```

[Разбор связанной реализации](symbols-0186.md#sym-185743)

Комментарий исходника

```
Adds this Actor's input component onto the stack to be processed by this subsystem's tick function
```

<a id="sym-186220"></a>

## UEnhancedInputWorldSubsystem::RemoveActorInputComponent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 143 · prototype

```
UE_API bool UEnhancedInputWorldSubsystem::RemoveActorInputComponent(AActor * Actor)
```

[Разбор связанной реализации](symbols-0186.md#sym-185744)

Комментарий исходника

```
Removes this Actor's input component from the stack to be processed by this subsystem's tick function
```

<a id="sym-186221"></a>

## UEnhancedInputWorldSubsystem::InputKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 152 · prototype

```
UE_API bool UEnhancedInputWorldSubsystem::InputKey(const FInputKeyEventArgs & Params)
```

[Разбор связанной реализации](symbols-0186.md#sym-185745)

Комментарий исходника

```
Inputs a key on this subsystem's player input which can then be processed as normal during Tick.

This should only be called by the FEnhancedInputWorldProcessor
```

<a id="sym-186222"></a>

## UEnhancedInputWorldSubsystem::TickPlayerInput

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 163 · prototype

```
UE_API void UEnhancedInputWorldSubsystem::TickPlayerInput(float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185742)

Комментарий исходника

```
Builds the current input stack and ticks the world subsystem's player input.

Called from the Enhanced Input Module Tick.

The Enhanced Input local player subsystem will have their Player Input's ticked by their owning 
Player Controller in APlayerController::TickPlayerInput, but because the world subsystem has no 
owning controller we need to tick it elsewhere.
```

<a id="sym-186223"></a>

## UEnhancedInputWorldSubsystem::AddDefaultMappingContexts

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 166 · prototype

```
UE_API void UEnhancedInputWorldSubsystem::AddDefaultMappingContexts()
```

[Разбор связанной реализации](symbols-0186.md#sym-185746)

Комментарий исходника

```
Adds all the default mapping contexts
```

<a id="sym-186224"></a>

## UEnhancedInputWorldSubsystem::RemoveDefaultMappingContexts

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputSubsystems.h, строка 169 · prototype

```
UE_API void UEnhancedInputWorldSubsystem::RemoveDefaultMappingContexts()
```

[Разбор связанной реализации](symbols-0186.md#sym-185747)

Комментарий исходника

```
Removes all the default mapping contexts
```

<a id="sym-186225"></a>

## FEnhancedInputWorldProcessor::Tick

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputWorldProcessor.h, строка 22 · prototype

```
void FEnhancedInputWorldProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

[Разбор связанной реализации](symbols-0186.md#sym-185750)

Комментарий исходника

```
~ Begin IInputProcessor interface
```

<a id="sym-186226"></a>

## FEnhancedInputWorldProcessor::HandleKeyDownEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputWorldProcessor.h, строка 23 · prototype

```
bool FEnhancedInputWorldProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185751)

<a id="sym-186227"></a>

## FEnhancedInputWorldProcessor::HandleKeyUpEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputWorldProcessor.h, строка 24 · prototype

```
bool FEnhancedInputWorldProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185752)

<a id="sym-186228"></a>

## FEnhancedInputWorldProcessor::HandleAnalogInputEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputWorldProcessor.h, строка 25 · prototype

```
bool FEnhancedInputWorldProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185753)

<a id="sym-186229"></a>

## FEnhancedInputWorldProcessor::HandleMouseMoveEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputWorldProcessor.h, строка 26 · prototype

```
bool FEnhancedInputWorldProcessor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185754)

<a id="sym-186230"></a>

## FEnhancedInputWorldProcessor::HandleMouseButtonDownEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputWorldProcessor.h, строка 27 · prototype

```
bool FEnhancedInputWorldProcessor::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185755)

<a id="sym-186231"></a>

## FEnhancedInputWorldProcessor::HandleMouseButtonUpEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputWorldProcessor.h, строка 28 · prototype

```
bool FEnhancedInputWorldProcessor::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185756)

<a id="sym-186232"></a>

## FEnhancedInputWorldProcessor::HandleMouseButtonDoubleClickEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputWorldProcessor.h, строка 29 · prototype

```
bool FEnhancedInputWorldProcessor::HandleMouseButtonDoubleClickEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185757)

<a id="sym-186233"></a>

## FEnhancedInputWorldProcessor::HandleMouseWheelOrGestureEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputWorldProcessor.h, строка 30 · prototype

```
bool FEnhancedInputWorldProcessor::HandleMouseWheelOrGestureEvent(FSlateApplication & SlateApp,const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185758)

<a id="sym-186234"></a>

## FEnhancedInputWorldProcessor::GetDebugName

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputWorldProcessor.h, строка 31 · function

```
const TCHAR * FEnhancedInputWorldProcessor::GetDebugName() const
```

Возвращает результат TEXT с аргументами "EnhancedInputWorldPreprocessor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 31–31

```
31 Возвращает TEXT("EnhancedInputWorldPreprocessor")
```

<a id="sym-186235"></a>

## FEnhancedInputWorldProcessor::UpdateCachedPointerPosition

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputWorldProcessor.h, строка 36 · prototype

```
void FEnhancedInputWorldProcessor::UpdateCachedPointerPosition(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185759)

<a id="sym-186236"></a>

## FEnhancedInputWorldProcessor::ProcessAccumulatedPointerInput

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputWorldProcessor.h, строка 39 · prototype

```
void FEnhancedInputWorldProcessor::ProcessAccumulatedPointerInput(float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185760)

Комментарий исходника

```
Called on Tick to process any accumulated mouse input
```

<a id="sym-186237"></a>

## FEnhancedInputWorldProcessor::InputKeyToSubsystem

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedInputWorldProcessor.h, строка 42 · prototype

```
bool FEnhancedInputWorldProcessor::InputKeyToSubsystem(const struct FInputKeyEventArgs & Params)
```

[Разбор связанной реализации](symbols-0186.md#sym-185761)

Комментарий исходника

```
Tells the Enhanced Input World subsystem about the given key event
```

<a id="sym-186238"></a>

## UE::EnhancedInput::UE_DECLARE_GAMEPLAY_TAG_EXTERN

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 32 · prototype

```
UE::EnhancedInput::UE_DECLARE_GAMEPLAY_TAG_EXTERN(InputMode_Default)
```

[Одноимённые определения макроса](macros.md#macro-1922)

Комментарий исходника

```
The default input mode of Enhanced Input. Every Input Mapping Context will it's default filtering query set to
check for this exact tag.
```

<a id="sym-186239"></a>

## UEnhancedPlayerInput::UEnhancedPlayerInput

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 104 · prototype

```
UE_API UEnhancedPlayerInput::UEnhancedPlayerInput()
```

[Разбор связанной реализации](symbols-0186.md#sym-185765)

<a id="sym-186240"></a>

## UEnhancedPlayerInput::FlushPressedKeys

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 107 · prototype

```
UE_API void UEnhancedPlayerInput::FlushPressedKeys()
```

[Разбор связанной реализации](symbols-0186.md#sym-185782)

Комментарий исходника

```
~ Begin UPlayerInput interface
```

<a id="sym-186241"></a>

## UEnhancedPlayerInput::FindActionInstanceData

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 113 · function

```
const FInputActionInstance * UEnhancedPlayerInput::FindActionInstanceData(TObjectPtr<const UInputAction> ForAction) const
```

Возвращает результат ActionInstanceData.Find с аргументами ForAction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 113–113

```
113 Возвращает ActionInstanceData.Find(ForAction)
```

<a id="sym-186242"></a>

## UEnhancedPlayerInput::GetActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 118 · prototype

```
UE_API FInputActionValue UEnhancedPlayerInput::GetActionValue(TObjectPtr<const UInputAction> ForAction) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185783)

Комментарий исходника

```
Retrieve the current value of an action for this player.
Note: If the action is not currently triggering this will return a zero value of the appropriate value type, ignoring any ongoing inputs.
```

<a id="sym-186243"></a>

## UEnhancedPlayerInput::InjectInputForAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 121 · prototype

```
UE_API void UEnhancedPlayerInput::InjectInputForAction(TObjectPtr<const UInputAction> Action,FInputActionValue RawValue,const TArray<UInputModifier * > & Modifiers={},const TArray<UInputTrigger * > & Triggers={})
```

[Разбор связанной реализации](symbols-0186.md#sym-185769)

Комментарий исходника

```
Input simulation via injection. Runs modifiers and triggers delegates as if the input had come through the underlying input system as FKeys. Applies action modifiers and triggers on top.
```

<a id="sym-186244"></a>

## UEnhancedPlayerInput::InputKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 123 · prototype

```
UE_API bool UEnhancedPlayerInput::InputKey(const FInputKeyEventArgs & Params)
```

[Разбор связанной реализации](symbols-0186.md#sym-185770)

<a id="sym-186245"></a>

## UEnhancedPlayerInput::GetEffectiveTimeDilation

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 126 · prototype

```
UE_API float UEnhancedPlayerInput::GetEffectiveTimeDilation() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185771)

Комментарий исходника

```
Returns the Time Dilation value that is currently effecting this input.
```

<a id="sym-186246"></a>

## UEnhancedPlayerInput::GetCurrentInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 131 · prototype

```
UE_API const FGameplayTagContainer & UEnhancedPlayerInput::GetCurrentInputMode() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185773)

Комментарий исходника

```
Returns a const ref to the current input mode.
```

<a id="sym-186247"></a>

## UEnhancedPlayerInput::GetUserSettingsSaveFileName

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 137 · prototype

```
UE_API FString UEnhancedPlayerInput::GetUserSettingsSaveFileName() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185774)

Комментарий исходника

```
@return The name which should be used to save the input settings to.
By default, this will return InputSettingsSaveSlotName from the developer settings.
```

<a id="sym-186248"></a>

## UEnhancedPlayerInput::GetEnhancedActionMappingsView

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 146 · prototype

```
UE_API TConstArrayView<const FEnhancedActionKeyMapping> UEnhancedPlayerInput::GetEnhancedActionMappingsView() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185775)

Комментарий исходника

```
Returns a const array view of the current enhanced input action mappings.

Note: Do NOT hold onto any references to these mappings or their input triggers/modifiers, as they will get
re-instanced every time the control mappings are rebuilt. This is for read-only access to view the current mappings
which may be useful for systems which want to query specific data about the current trigger states of specific mappings.
```

<a id="sym-186249"></a>

## UEnhancedPlayerInput::SetCurrentInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 155 · prototype

```
UE_API void UEnhancedPlayerInput::SetCurrentInputMode(const FGameplayTagContainer & NewMode)
```

[Разбор связанной реализации](symbols-0186.md#sym-185776)

Комментарий исходника

```
Sets the current input mode to be the given NewMode.

This should only be called by the Enhanced Input subsystem interface, and followed up by a call to RequestRebuildControlMappings.
```

<a id="sym-186250"></a>

## UEnhancedPlayerInput::GetCurrentInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 162 · prototype

```
UE_API FGameplayTagContainer & UEnhancedPlayerInput::GetCurrentInputMode()
```

[Разбор связанной реализации](symbols-0186.md#sym-185772)

Комментарий исходника

```
Returns a mutable reference to the current input mode

This should only be called by the Enhanced Input subsystem interface, and followed up by a call to RequestRebuildControlMappings.
```

<a id="sym-186251"></a>

## UEnhancedPlayerInput::EvaluateKeyMapState

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 164 · prototype

```
UE_API void UEnhancedPlayerInput::EvaluateKeyMapState(const float DeltaTime,const bool bGamePaused,OUT TArray<TPair<FKey,FKeyState * >> & KeysWithEvents)
```

[Разбор связанной реализации](symbols-0186.md#sym-185777)

<a id="sym-186252"></a>

## UEnhancedPlayerInput::EvaluateInputDelegates

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 165 · prototype

```
UE_API void UEnhancedPlayerInput::EvaluateInputDelegates(const TArray<UInputComponent * > & InputComponentStack,const float DeltaTime,const bool bGamePaused,const TArray<TPair<FKey,FKeyState * >> & KeysWithEvents)
```

[Разбор связанной реализации](symbols-0186.md#sym-185778)

<a id="sym-186253"></a>

## UEnhancedPlayerInput::PrepareInputDelegatesForEvaluation

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 166 · prototype

```
UE_API void UEnhancedPlayerInput::PrepareInputDelegatesForEvaluation(const TArray<UInputComponent * > & InputComponentStack,const float DeltaTime,const bool bGamePaused,const TArray<TPair<FKey,FKeyState * >> & KeysWithEvents)
```

[Разбор связанной реализации](symbols-0186.md#sym-185779)

<a id="sym-186254"></a>

## UEnhancedPlayerInput::EvaluateInputComponentDelegates

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 167 · prototype

```
UE_API bool UEnhancedPlayerInput::EvaluateInputComponentDelegates(UInputComponent * const IC,const TArray<TPair<FKey,FKeyState * >> & KeysWithEvents,const float DeltaTime,const bool bGamePaused)
```

[Разбор связанной реализации](symbols-0186.md#sym-185780)

<a id="sym-186255"></a>

## UEnhancedPlayerInput::EvaluateBlockedInputComponent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 168 · prototype

```
UE_API void UEnhancedPlayerInput::EvaluateBlockedInputComponent(UInputComponent * InputComponent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185781)

<a id="sym-186256"></a>

## UEnhancedPlayerInput::IsKeyHandledByAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 171 · prototype

```
UE_API bool UEnhancedPlayerInput::IsKeyHandledByAction(FKey Key) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185790)

Комментарий исходника

```
Causes key to be consumed if it is affecting an action.
```

<a id="sym-186257"></a>

## UEnhancedPlayerInput::GetAppliedInputContextData

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 174 · function

```
const TMap<TObjectPtr<const UInputMappingContext>,FAppliedInputContextData> & UEnhancedPlayerInput::GetAppliedInputContextData() const
```

Границы Ctags · строки 174–174

```
174 Возвращает AppliedInputContextData
```

<a id="sym-186258"></a>

## UEnhancedPlayerInput::GetAppliedInputContexts

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 176 · function

```
const TMap<TObjectPtr<const UInputMappingContext>,int32> & UEnhancedPlayerInput::GetAppliedInputContexts() const
```

Границы Ctags с фрагментами · строки 176–181

```
178 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS return AppliedInputContexts;
180 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-186259"></a>

## UEnhancedPlayerInput::GetEnhancedActionMappings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 184 · function

```
const TArray<FEnhancedActionKeyMapping> & UEnhancedPlayerInput::GetEnhancedActionMappings() const
```

Границы Ctags · строки 184–184

```
184 Возвращает EnhancedActionMappings
```

<a id="sym-186260"></a>

## UEnhancedPlayerInput::NotifyInputActionsUnmapped

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 189 · prototype

```
UE_API void UEnhancedPlayerInput::NotifyInputActionsUnmapped(const TSet<const UInputAction * > & RemovedInputActions)
```

[Разбор связанной реализации](symbols-0186.md#sym-185791)

Комментарий исходника

```
Notifies that the given Input Actions are no longer mapped to any keys, and should have their state reset.
```

<a id="sym-186261"></a>

## UEnhancedPlayerInput::AddMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 211 · prototype

```
UE_API int32 UEnhancedPlayerInput::AddMapping(const FEnhancedActionKeyMapping & Mapping)
```

[Разбор связанной реализации](symbols-0186.md#sym-185784)

Комментарий исходника

```
Add a player specific action mapping.
Returns index into EnhancedActionMappings array.
```

<a id="sym-186262"></a>

## UEnhancedPlayerInput::ClearAllMappings

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 212 · prototype

```
UE_API void UEnhancedPlayerInput::ClearAllMappings()
```

[Разбор связанной реализации](symbols-0186.md#sym-185785)

<a id="sym-186263"></a>

## UEnhancedPlayerInput::ConditionalBuildKeyMappings_Internal

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 214 · prototype

```
UE_API void UEnhancedPlayerInput::ConditionalBuildKeyMappings_Internal() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185787)

<a id="sym-186264"></a>

## UEnhancedPlayerInput::InitializeMappingActionModifiers

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 217 · prototype

```
UE_API void UEnhancedPlayerInput::InitializeMappingActionModifiers(const FEnhancedActionKeyMapping & Mapping)
```

[Разбор связанной реализации](symbols-0186.md#sym-185793)

Комментарий исходника

```
Perform a first pass run of modifiers on an action instance
```

<a id="sym-186265"></a>

## UEnhancedPlayerInput::ApplyModifiers

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 219 · prototype

```
UE_API FInputActionValue UEnhancedPlayerInput::ApplyModifiers(const TArray<UInputModifier * > & Modifiers,FInputActionValue RawValue,float DeltaTime) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185789)

<a id="sym-186266"></a>

## UEnhancedPlayerInput::GetTriggerStateChangeEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 220 · prototype

```
UE_API ETriggerEventInternal UEnhancedPlayerInput::GetTriggerStateChangeEvent(ETriggerState LastTriggerState,ETriggerState NewTriggerState) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185766)

<a id="sym-186267"></a>

## UEnhancedPlayerInput::ConvertInternalTriggerEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 221 · prototype

```
UE_API ETriggerEvent UEnhancedPlayerInput::ConvertInternalTriggerEvent(ETriggerEventInternal Event) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185767)

<a id="sym-186268"></a>

## UEnhancedPlayerInput::ProcessActionMappingEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 223 · prototype

```
UE_API void UEnhancedPlayerInput::ProcessActionMappingEvent(TObjectPtr<const UInputAction> Action,float DeltaTime,bool bGamePaused,FInputActionValue RawValue,EKeyEvent KeyEvent,const TArray<UInputModifier * > & Modifiers,const TArray<UInputTrigger * > & Triggers,const bool bHasAlwaysTickTrigger=false)
```

[Разбор связанной реализации](symbols-0186.md#sym-185768)

<a id="sym-186269"></a>

## UEnhancedPlayerInput::FindOrAddActionEventData

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 233 · prototype

```
UE_API FInputActionInstance & UEnhancedPlayerInput::FindOrAddActionEventData(TObjectPtr<const UInputAction> Action) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185792)

<a id="sym-186270"></a>

## UEnhancedPlayerInput::GatherActionEventDataForActionMap

Plugins/EnhancedInput/Source/EnhancedInput/Public/EnhancedPlayerInput.h, строка 236 · prototype

```
void UEnhancedPlayerInput::GatherActionEventDataForActionMap(const T & ActionMap,TMap<TObjectPtr<const UInputAction>,FInputActionInstance> & FoundActionEventData) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185786)

<a id="sym-186271"></a>

## UInputAction::PostEditChangeProperty

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 63 · prototype

```
UE_API void UInputAction::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185800)

Комментарий исходника

```
Track actions that have had their ValueType changed to update blueprints referencing them.
```

<a id="sym-186272"></a>

## UInputAction::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 64 · prototype

```
UE_API EDataValidationResult UInputAction::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185801)

<a id="sym-186273"></a>

## UInputAction::GetSupportedTriggerEvents

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 72 · prototype

```
UE_API ETriggerEventsSupported UInputAction::GetSupportedTriggerEvents() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185802)

Комментарий исходника

```
Returns a bitmask of supported trigger events that is built from each UInputTrigger on this Action.
```

<a id="sym-186274"></a>

## UInputAction::DECLARE_MULTICAST_DELEGATE

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 74 · prototype

```
UInputAction::DECLARE_MULTICAST_DELEGATE(FTriggersChanged)
```

Явное объявление · строки 74–74

```
Объявляет многоадресный делегат. Аргументы объявления — (FTriggersChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-186275"></a>

## UInputAction::DECLARE_MULTICAST_DELEGATE

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 75 · prototype

```
UInputAction::DECLARE_MULTICAST_DELEGATE(FModifiersChanged)
```

Явное объявление · строки 75–75

```
Объявляет многоадресный делегат. Аргументы объявления — (FModifiersChanged). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:23  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-186276"></a>

## UInputAction::GetPlayerMappableKeySettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 84 · function

```
const TObjectPtr<UPlayerMappableKeySettings> & UInputAction::GetPlayerMappableKeySettings() const
```

Границы Ctags · строки 84–84

```
84 Возвращает PlayerMappableKeySettings
```

<a id="sym-186277"></a>

## FTriggerStateTracker::EvaluateTriggers

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 167 · prototype

```
ETriggerState FTriggerStateTracker::EvaluateTriggers(const UEnhancedPlayerInput * PlayerInput,const TArray<UInputTrigger * > & Triggers,FInputActionValue ModifiedValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185797)

Комментарий исходника

```
Add a group of triggers to the evaluated state, returning the new trigger state.
```

<a id="sym-186278"></a>

## FTriggerStateTracker::GetState

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 169 · prototype

```
ETriggerState FTriggerStateTracker::GetState() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185798)

<a id="sym-186279"></a>

## FTriggerStateTracker::SetMappingTriggerApplied

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 171 · function

```
void FTriggerStateTracker::SetMappingTriggerApplied(bool bNewVal)
```

Выполняет присваивание bMappingTriggerApplied из bNewVal. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 171–171

```
171 Записывает в bMappingTriggerApplied значение bNewVal
```

<a id="sym-186280"></a>

## FTriggerStateTracker::GetMappingTriggerApplied

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 172 · function

```
bool FTriggerStateTracker::GetMappingTriggerApplied() const
```

AST · строки 172–172

```
172 Возвращает bMappingTriggerApplied
```

<a id="sym-186281"></a>

## FTriggerStateTracker::operator >=

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 174 · function

```
bool FTriggerStateTracker::operator >=(const FTriggerStateTracker & Other) const
```

AST · строки 174–179

```
176 Объявляет — ETriggerState State = GetState();
177 Объявляет — ETriggerState OtherState = Other.GetState();
178 Возвращает Tie(State, bEvaluatedTriggers) >= Tie(OtherState, Other.bEvaluatedTriggers)
```

<a id="sym-186282"></a>

## FTriggerStateTracker::operator <

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 180 · function

```
bool FTriggerStateTracker::operator <(const FTriggerStateTracker & Other) const
```

AST · строки 180–185

```
182 Объявляет — ETriggerState State = GetState();
183 Объявляет — ETriggerState OtherState = Other.GetState();
184 Возвращает Tie(State, bEvaluatedTriggers) < Tie(OtherState, Other.bEvaluatedTriggers)
```

<a id="sym-186283"></a>

## FTriggerStateTracker::SetStateForNoTriggers

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 188 · prototype

```
void FTriggerStateTracker::SetStateForNoTriggers(ETriggerState State)
```

[Разбор связанной реализации](symbols-0186.md#sym-185799)

Комментарий исходника

```
TODO: Hacky. This is the state we should return if we have evaluated no valid triggers. Set during action evaluation based on final ModifiedValue.
```

<a id="sym-186284"></a>

## FInputActionInstance::FInputActionInstance

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 252 · prototype

```
FInputActionInstance::FInputActionInstance()
```

Явное объявление · строки 252–252

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186285"></a>

## FInputActionInstance::FInputActionInstance

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 253 · prototype

```
UE_API FInputActionInstance::FInputActionInstance(const UInputAction * InSourceAction)
```

[Разбор связанной реализации](symbols-0186.md#sym-185794)

<a id="sym-186286"></a>

## FInputActionInstance::GetTriggerEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 256 · function

```
ETriggerEvent FInputActionInstance::GetTriggerEvent() const
```

AST · строки 256–256

```
256 Возвращает TriggerEvent
```

<a id="sym-186287"></a>

## FInputActionInstance::GetValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 259 · prototype

```
UE_API FInputActionValue FInputActionInstance::GetValue() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185795)

Комментарий исходника

```
Current action value - Will be zero if the current trigger event is not ETriggerEvent::Triggered!
```

<a id="sym-186288"></a>

## FInputActionInstance::GetEvaluatedActionTriggerState

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 262 · prototype

```
ETriggerState FInputActionInstance::GetEvaluatedActionTriggerState() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185796)

Комментарий исходника

```
Returns the evaluated trigger state
```

<a id="sym-186289"></a>

## FInputActionInstance::GetElapsedTime

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 265 · function

```
float FInputActionInstance::GetElapsedTime() const
```

AST · строки 265–265

```
265 Возвращает ElapsedProcessedTime
```

<a id="sym-186290"></a>

## FInputActionInstance::GetTriggeredTime

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 268 · function

```
float FInputActionInstance::GetTriggeredTime() const
```

AST · строки 268–268

```
268 Возвращает ElapsedTriggeredTime
```

<a id="sym-186291"></a>

## FInputActionInstance::GetLastTriggeredWorldTime

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 271 · function

```
float FInputActionInstance::GetLastTriggeredWorldTime() const
```

AST · строки 271–271

```
271 Возвращает LastTriggeredWorldTime
```

<a id="sym-186292"></a>

## FInputActionInstance::GetTriggers

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 273 · function

```
const TArray<TObjectPtr<UInputTrigger>> & FInputActionInstance::GetTriggers() const
```

Границы Ctags · строки 273–273

```
273 Возвращает Triggers
```

<a id="sym-186293"></a>

## FInputActionInstance::GetModifiers

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 274 · function

```
const TArray<TObjectPtr<UInputModifier>> & FInputActionInstance::GetModifiers() const
```

Границы Ctags · строки 274–274

```
274 Возвращает Modifiers
```

<a id="sym-186294"></a>

## FInputActionInstance::GetSourceAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 277 · function

```
TObjectPtr<const UInputAction> FInputActionInstance::GetSourceAction() const
```

AST · строки 277–277

```
277 Возвращает SourceAction
```

<a id="sym-186295"></a>

## FInputActionInstance::AddInputTrigger

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 279 · function

```
void FInputActionInstance::AddInputTrigger(UInputTrigger * InputTrigger)
```

Передаёт управление Triggers.Add с аргументами InputTrigger. Сам вызов записан как отдельная инструкция.

AST · строки 279–279

```
279 Вызывает Triggers.Add(InputTrigger)
```

<a id="sym-186296"></a>

## FInputActionInstance::RemoveInputTrigger

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputAction.h, строка 280 · function

```
void FInputActionInstance::RemoveInputTrigger(UInputTrigger * InputTrigger)
```

Передаёт управление Triggers.Remove с аргументами InputTrigger. Сам вызов записан как отдельная инструкция.

AST · строки 280–280

```
280 Вызывает Triggers.Remove(InputTrigger)
```

<a id="sym-186297"></a>

## FInputActionValue::FInputActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 34 · prototype

```
FInputActionValue::FInputActionValue()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186298"></a>

## FInputActionValue::FInputActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 35 · prototype

```
FInputActionValue::FInputActionValue(const FInputActionValue &)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186299"></a>

## FInputActionValue::operator =

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 36 · prototype

```
FInputActionValue & FInputActionValue::operator =(const FInputActionValue &)
```

Явное объявление · строки 36–36

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-186300"></a>

## FInputActionValue::FInputActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 39 · function

```
FInputActionValue::FInputActionValue(FKey KeyDefault)
```

AST · строки 39–39

```
39 Инициализирует — : Value(0.f), ValueType(GetValueTypeFromKey(KeyDefault))
39 Пустое тело функции.
```

<a id="sym-186301"></a>

## FInputActionValue::FInputActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 43 · function

```
FInputActionValue::FInputActionValue(bool bInValue)
```

AST · строки 43–43

```
43 Инициализирует — : Value(bInValue ? 1.f : 0.f, 0.f, 0.f), ValueType(EInputActionValueType::Boolean)
43 Пустое тело функции.
```

<a id="sym-186302"></a>

## FInputActionValue::FInputActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 44 · function

```
FInputActionValue::FInputActionValue(Axis1D InValue)
```

AST · строки 44–44

```
44 Инициализирует — : Value(InValue, 0.f, 0.f), ValueType(EInputActionValueType::Axis1D)
44 Пустое тело функции.
```

<a id="sym-186303"></a>

## FInputActionValue::FInputActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 45 · function

```
FInputActionValue::FInputActionValue(Axis2D InValue)
```

AST · строки 45–45

```
45 Инициализирует — : Value(InValue, 0.f), ValueType(EInputActionValueType::Axis2D)
45 Пустое тело функции.
```

<a id="sym-186304"></a>

## FInputActionValue::FInputActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 46 · function

```
FInputActionValue::FInputActionValue(Axis3D InValue)
```

AST · строки 46–46

```
46 Инициализирует — : Value(InValue), ValueType(EInputActionValueType::Axis3D)
46 Пустое тело функции.
```

<a id="sym-186305"></a>

## FInputActionValue::FInputActionValue

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 49 · function

```
FInputActionValue::FInputActionValue(EInputActionValueType InValueType,Axis3D InValue)
```

AST · строки 49–65

```
49 Инициализирует — : Value(InValue), ValueType(InValueType)
52 Выбор ветви — switch (ValueType)
54   Ветка EInputActionValueType::Boolean
55   Ветка EInputActionValueType::Axis1D
56     Записывает в Value.Y значение 0.f
58   Ветка EInputActionValueType::Axis2D
59     Записывает в Value.Z значение 0.f
61   Ветка EInputActionValueType::Axis3D
62   Ветка default
63     Завершает вызов без значения
```

<a id="sym-186306"></a>

## FInputActionValue::Reset

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 68 · function

```
void FInputActionValue::Reset()
```

Выполняет присваивание Value из FVector::ZeroVector. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 68–71

```
70 Записывает в Value значение FVector::ZeroVector
```

<a id="sym-186307"></a>

## FInputActionValue::operator +=

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 73 · function

```
FInputActionValue & FInputActionValue::operator +=(const FInputActionValue & Rhs)
```

Границы Ctags · строки 73–79

```
75 Обновляет Value операцией += с Rhs.Value
77 Записывает в ValueType значение FMath::Max(ValueType, Rhs.ValueType)
78 Возвращает *this
```

<a id="sym-186308"></a>

## operator +

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 81 · function

```
FInputActionValue operator +(const FInputActionValue & Lhs,const FInputActionValue & Rhs)
```

AST · строки 81–86

```
83 Объявляет — FInputActionValue Result(Lhs);
84 Обновляет Result операцией += с Rhs
85 Возвращает Result
```

<a id="sym-186309"></a>

## FInputActionValue::operator *=

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 89 · function

```
FInputActionValue & FInputActionValue::operator *=(float Scalar)
```

Границы Ctags · строки 89–93

```
91 Обновляет Value операцией *= с Scalar
92 Возвращает *this
```

<a id="sym-186310"></a>

## operator *

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 95 · function

```
FInputActionValue operator *(const FInputActionValue & Lhs,const float Rhs)
```

AST · строки 95–100

```
97 Объявляет — FInputActionValue Result(Lhs);
98 Обновляет Result операцией *= с Rhs
99 Возвращает Result
```

<a id="sym-186311"></a>

## FInputActionValue::Get

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 106 · function

```
T FInputActionValue::Get() const
```

AST · строки 106–106

```
106 Операция — static_assert(sizeof(T) == 0, "Unsupported conversion for type");
```

<a id="sym-186312"></a>

## FInputActionValue::operator []

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 109 · function

```
float FInputActionValue::operator [](int32 Index) const
```

Возвращает результат индексирования Value значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа Value.

AST · строки 109–109

```
109 Возвращает Value[Index]
```

<a id="sym-186313"></a>

## FInputActionValue::IsNonZero

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 111 · function

```
bool FInputActionValue::IsNonZero(float Tolerance=KINDA_SMALL_NUMBER) const
```

AST · строки 111–111

```
111 Возвращает Value.SizeSquared() >= Tolerance * Tolerance
```

<a id="sym-186314"></a>

## FInputActionValue::ConvertToType

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 114 · function

```
FInputActionValue & FInputActionValue::ConvertToType(EInputActionValueType Type)
```

Границы Ctags · строки 114–121

```
116 Если (ValueType != Type)
118   Записывает в *this значение FInputActionValue(Type, Value)
120 Возвращает *this
```

<a id="sym-186315"></a>

## FInputActionValue::ConvertToType

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 122 · function

```
FInputActionValue & FInputActionValue::ConvertToType(const FInputActionValue & Other)
```

Границы Ctags · строки 122–122

```
122 Возвращает ConvertToType(Other.GetValueType())
```

<a id="sym-186316"></a>

## FInputActionValue::GetValueType

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 124 · function

```
EInputActionValueType FInputActionValue::GetValueType() const
```

AST · строки 124–124

```
124 Возвращает ValueType
```

<a id="sym-186317"></a>

## FInputActionValue::GetValueTypeFromKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 125 · function

```
EInputActionValueType FInputActionValue::GetValueTypeFromKey(FKey Key)
```

AST · строки 125–140

```
127 Если (Key.IsAxis3D())
129   Возвращает EInputActionValueType::Axis3D
131 Иначе
131   Если (Key.IsAxis2D())
133     Возвращает EInputActionValueType::Axis2D
135   Иначе
135     Если (Key.IsAxis1D())
137       Возвращает EInputActionValueType::Axis1D
139 Возвращает EInputActionValueType::Boolean
```

<a id="sym-186318"></a>

## FInputActionValue::GetMagnitudeSq

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 142 · function

```
float FInputActionValue::GetMagnitudeSq() const
```

AST · строки 142–157

```
144 Выбор ветви — switch (GetValueType())
146   Ветка EInputActionValueType::Boolean
147   Ветка EInputActionValueType::Axis1D
148     Возвращает Value.X * Value.X
149   Ветка EInputActionValueType::Axis2D
150     Возвращает Value.SizeSquared2D()
151   Ветка EInputActionValueType::Axis3D
152     Возвращает Value.SizeSquared()
155 Вызывает checkf(false, TEXT("Unsupported value type for input action value!"))
156 Возвращает 0.f
```

<a id="sym-186319"></a>

## FInputActionValue::GetMagnitude

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 159 · function

```
float FInputActionValue::GetMagnitude() const
```

AST · строки 159–174

```
161 Выбор ветви — switch (GetValueType())
163   Ветка EInputActionValueType::Boolean
164   Ветка EInputActionValueType::Axis1D
165     Возвращает Value.X
166   Ветка EInputActionValueType::Axis2D
167     Возвращает Value.Size2D()
168   Ветка EInputActionValueType::Axis3D
169     Возвращает Value.Size()
172 Вызывает checkf(false, TEXT("Unsupported value type for input action value!"))
173 Возвращает 0.f
```

<a id="sym-186320"></a>

## FInputActionValue::ToString

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 177 · function

```
FString FInputActionValue::ToString() const
```

AST · строки 177–193

```
179 Выбор ветви — switch (GetValueType())
181   Ветка EInputActionValueType::Boolean
182     Возвращает FString(IsNonZero() ? TEXT("true") : TEXT("false"))
183   Ветка EInputActionValueType::Axis1D
184     Возвращает FString::Printf(TEXT("%3.3f"), Value.X)
185   Ветка EInputActionValueType::Axis2D
186     Возвращает FString::Printf(TEXT("X=%3.3f Y=%3.3f"), Value.X, Value.Y)
187   Ветка EInputActionValueType::Axis3D
188     Возвращает FString::Printf(TEXT("X=%3.3f Y=%3.3f Z=%3.3f"), Value.X, Value.Y, Value.Z)
191 Вызывает checkf(false, TEXT("Unsupported value type for input action value!"))
192 Возвращает FString{}
```

<a id="sym-186321"></a>

## FInputActionValue::Get

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 205 · function

```
bool FInputActionValue::Get() const
```

Возвращает результат IsNonZero без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 205–209

```
208 Возвращает IsNonZero()
```

<a id="sym-186322"></a>

## FInputActionValue::Get

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 212 · function

```
FInputActionValue::Axis1D FInputActionValue::Get() const
```

AST · строки 212–215

```
214 Возвращает Value.X
```

<a id="sym-186323"></a>

## FInputActionValue::Get

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 218 · function

```
FInputActionValue::Axis2D FInputActionValue::Get() const
```

Возвращает результат Axis2D с аргументами Value.X, Value.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 218–221

```
220 Возвращает Axis2D(Value.X, Value.Y)
```

<a id="sym-186324"></a>

## FInputActionValue::Get

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputActionValue.h, строка 224 · function

```
FInputActionValue::Axis3D FInputActionValue::Get() const
```

AST · строки 224–227

```
226 Возвращает Value
```

<a id="sym-186325"></a>

## UInputDebugKeyDelegateBinding::BindToInputComponent

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputDebugKeyDelegateBinding.h, строка 44 · prototype

```
UE_API void UInputDebugKeyDelegateBinding::BindToInputComponent(UInputComponent * InputComponent,UObject * ObjectToBindTo) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185803)

Комментарий исходника

```
~ Begin UInputDelegateBinding Interface
```

<a id="sym-186326"></a>

## UInputMappingContext::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 115 · prototype

```
UE_API EDataValidationResult UInputMappingContext::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185804)

<a id="sym-186327"></a>

## UInputMappingContext::Serialize

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 118 · prototype

```
UE_API void UInputMappingContext::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0186.md#sym-185806)

<a id="sym-186328"></a>

## UInputMappingContext::PostLoad

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 119 · prototype

```
UE_API void UInputMappingContext::PostLoad()
```

[Разбор связанной реализации](symbols-0186.md#sym-185807)

<a id="sym-186329"></a>

## UInputMappingContext::ForEachKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 157 · prototype

```
UE_API void UInputMappingContext::ForEachKeyMapping(TFunctionRef<void (const FEnhancedActionKeyMapping &)> && Func) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185808)

Комментарий исходника

```
Executes the given lambda on every default and override key mapping specified on this mapping context.

@param Func Lambda function to execute on a given key mapping
```

<a id="sym-186330"></a>

## UInputMappingContext::ShouldFilterMappingByInputMode

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 162 · prototype

```
UE_API bool UInputMappingContext::ShouldFilterMappingByInputMode() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185809)

Комментарий исходника

```
@return True if this mapping context should be filtered based on the current input mode.
```

<a id="sym-186331"></a>

## UInputMappingContext::GetInputModeQuery

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 168 · prototype

```
UE_API FGameplayTagQuery UInputMappingContext::GetInputModeQuery() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185810)

Комментарий исходника

```
@return The tag query which should be used when deciding whether this mapping context should be filtered
out based on the current input mode or not.
```

<a id="sym-186332"></a>

## UInputMappingContext::GetRegistrationTrackingMode

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 173 · function

```
EMappingContextRegistrationTrackingMode UInputMappingContext::GetRegistrationTrackingMode() const
```

AST · строки 173–173

```
173 Возвращает RegistrationTrackingMode
```

<a id="sym-186333"></a>

## UInputMappingContext::GetInputModeFilterOptions

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 176 · function

```
EMappingContextInputModeFilterOptions UInputMappingContext::GetInputModeFilterOptions() const
```

AST · строки 176–176

```
176 Возвращает InputModeFilterOptions
```

<a id="sym-186334"></a>

## UInputMappingContext::ShouldShowInputModeQuery

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 187 · prototype

```
UE_API bool UInputMappingContext::ShouldShowInputModeQuery()
```

[Разбор связанной реализации](symbols-0186.md#sym-185811)

Комментарий исходника

```
UFUNCTION helper to be used as en edit condition for displaying input mode query releated properties.
```

<a id="sym-186335"></a>

## UInputMappingContext::HasMappingsForProfile

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 193 · prototype

```
UE_API bool UInputMappingContext::HasMappingsForProfile(const FString & ProfileId) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185812)

Комментарий исходника

```
@param ProfileId The Player Mappable Key Profile ID
@return True if this Input Mapping Context has some specific override mappings for the given profile.
```

<a id="sym-186336"></a>

## UInputMappingContext::GetProfilesWithOverridenMappings

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 198 · prototype

```
UE_API TArray<FString> UInputMappingContext::GetProfilesWithOverridenMappings() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185813)

Комментарий исходника

```
@return An array of profile identifiers which this IMC specifies overrides for.
```

<a id="sym-186337"></a>

## UInputMappingContext::GetMappingsForProfile

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 205 · prototype

```
UE_API const TArray<FEnhancedActionKeyMapping> & UInputMappingContext::GetMappingsForProfile(const FString & ProfileId) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185814)

Комментарий исходника

```
@param ProfileId The Player Mappable Key Profile ID
@return Reference to the key mappings to use for the given profile. If there is no override mapping specified for the given
	   profile, then the default mappings will be returned.
```

<a id="sym-186338"></a>

## UInputMappingContext::HasMappingForInputAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 210 · prototype

```
UE_API bool UInputMappingContext::HasMappingForInputAction(const UInputAction * Action) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185815)

Комментарий исходника

```
Returns true if this Input Mapping Context contains a reference to the given Input Action in its default or profile override mappings.
```

<a id="sym-186339"></a>

## UInputMappingContext::GetMappings

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 219 · function

```
const TArray<FEnhancedActionKeyMapping> & UInputMappingContext::GetMappings() const
```

Границы Ctags · строки 219–219

```
219 Возвращает DefaultKeyMappings.Mappings
```

<a id="sym-186340"></a>

## UInputMappingContext::GetMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 220 · function

```
FEnhancedActionKeyMapping & UInputMappingContext::GetMapping(TArray<FEnhancedActionKeyMapping>::SizeType Index)
```

Возвращает результат индексирования DefaultKeyMappings.Mappings значением Index. Проверка допустимости индекса внутри оператора [] зависит от типа DefaultKeyMappings.Mappings.

Границы Ctags · строки 220–220

```
220 Возвращает DefaultKeyMappings.Mappings[Index]
```

<a id="sym-186341"></a>

## UInputMappingContext::MapKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 228 · prototype

```
UE_API FEnhancedActionKeyMapping & UInputMappingContext::MapKey(const UInputAction * Action,FKey ToKey)
```

[Разбор связанной реализации](symbols-0186.md#sym-185817)

Комментарий исходника

```
Map a key to an action within the mapping context.
```

<a id="sym-186342"></a>

## UInputMappingContext::UnmapKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 234 · prototype

```
UE_API void UInputMappingContext::UnmapKey(const UInputAction * Action,FKey Key)
```

[Разбор связанной реализации](symbols-0186.md#sym-185818)

Комментарий исходника

```
Unmap a key from an action within the mapping context.
```

<a id="sym-186343"></a>

## UInputMappingContext::UnmapAllKeysFromAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 240 · prototype

```
UE_API void UInputMappingContext::UnmapAllKeysFromAction(const UInputAction * Action)
```

[Разбор связанной реализации](symbols-0186.md#sym-185820)

Комментарий исходника

```
Unmap all key maps to an action within the mapping context.
```

<a id="sym-186344"></a>

## UInputMappingContext::UnmapAll

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingContext.h, строка 246 · prototype

```
UE_API void UInputMappingContext::UnmapAll()
```

[Разбор связанной реализации](symbols-0186.md#sym-185822)

Комментарий исходника

```
Unmap everything within the mapping context.
```

<a id="sym-186345"></a>

## ENUM_CLASS_FLAGS

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingQuery.h, строка 53 · prototype

```
ENUM_CLASS_FLAGS(EMappingQueryIssue)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-186346"></a>

## FMappingQueryIssue::FMappingQueryIssue

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingQuery.h, строка 72 · prototype

```
FMappingQueryIssue::FMappingQueryIssue()
```

Явное объявление · строки 72–72

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186347"></a>

## FMappingQueryIssue::FMappingQueryIssue

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputMappingQuery.h, строка 73 · function

```
FMappingQueryIssue::FMappingQueryIssue(EMappingQueryIssue InIssue)
```

AST · строки 73–73

```
73 Инициализирует — : Issue(InIssue)
73 Пустое тело функции.
```

<a id="sym-186348"></a>

## UInputModifier::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 27 · function

```
FInputActionValue UInputModifier::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

AST · строки 27–30

```
29 Возвращает CurrentValue
```

<a id="sym-186349"></a>

## UInputModifier::GetVisualizationColor_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 32 · function

```
FLinearColor UInputModifier::GetVisualizationColor_Implementation(FInputActionValue SampleValue,FInputActionValue FinalValue) const
```

AST · строки 32–36

```
34 Объявляет — const float Intensity = FMath::Min(1.f, FinalValue.GetMagnitude());
35 Возвращает FLinearColor(Intensity, Intensity, Intensity)
```

<a id="sym-186350"></a>

## UInputModifier::ModifyRaw

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 46 · prototype

```
UE_API FInputActionValue UInputModifier::ModifyRaw(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime) const
```

Явное объявление · строки 46–46

```
46 Событие UInputModifier::ModifyRaw допускает переопределение в Blueprint. Нативная точка реализации — ModifyRaw_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

<a id="sym-186351"></a>

## UInputModifier::GetVisualizationColor

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 54 · prototype

```
UE_API FLinearColor UInputModifier::GetVisualizationColor(FInputActionValue SampleValue,FInputActionValue FinalValue) const
```

Явное объявление · строки 54–54

```
54 Событие UInputModifier::GetVisualizationColor допускает переопределение в Blueprint. Нативная точка реализации — GetVisualizationColor_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0187.md#sym-186349)

<a id="sym-186352"></a>

## UInputModifier::OnModifierReinstanced

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 65 · prototype

```
UE_API void UInputModifier::OnModifierReinstanced(const UInputModifier * OldModifier)
```

[Разбор связанной реализации](symbols-0186.md#sym-185823)

Комментарий исходника

```
Called during RebuildControlMappings when this modifier instance replaces an older instance
of the same class. Transfers runtime state from the old modifier so that stateful modifiers
like Smooth don't lose their accumulated state.

The old modifier is guaranteed to be the same class (verified by FEnhancedActionKeyMapping::Equals).

This function dispatches to ReceiveModifierReinstanced for subclass state.
```

<a id="sym-186353"></a>

## UInputModifier::ReceiveModifierReinstanced

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 75 · prototype

```
UE_API void UInputModifier::ReceiveModifierReinstanced(const UInputModifier * OldModifier)
```

Явное объявление · строки 75–75

```
75 Событие UInputModifier::ReceiveModifierReinstanced допускает переопределение в Blueprint. Нативная точка реализации — ReceiveModifierReinstanced_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0187.md#sym-186354)

<a id="sym-186354"></a>

## UInputModifier::ReceiveModifierReinstanced_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 76 · function

```
void UInputModifier::ReceiveModifierReinstanced_Implementation(const UInputModifier * OldModifier)
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-186355"></a>

## UInputModifierSmoothDelta::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 130 · prototype

```
FInputActionValue UInputModifierSmoothDelta::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185824)

<a id="sym-186356"></a>

## UInputModifierSmoothDelta::ReceiveModifierReinstanced_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 131 · prototype

```
UE_API void UInputModifierSmoothDelta::ReceiveModifierReinstanced_Implementation(const UInputModifier * OldModifier)
```

[Разбор связанной реализации](symbols-0186.md#sym-185825)

<a id="sym-186357"></a>

## UInputModifierDeadZone::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 198 · prototype

```
EDataValidationResult UInputModifierDeadZone::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185831)

<a id="sym-186358"></a>

## UInputModifierDeadZone::PostEditChangeProperty

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 199 · prototype

```
void UInputModifierDeadZone::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185832)

<a id="sym-186359"></a>

## UInputModifierDeadZone::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 202 · prototype

```
FInputActionValue UInputModifierDeadZone::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185833)

<a id="sym-186360"></a>

## UInputModifierDeadZone::GetVisualizationColor_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 206 · prototype

```
FLinearColor UInputModifierDeadZone::GetVisualizationColor_Implementation(FInputActionValue SampleValue,FInputActionValue FinalValue) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185836)

Комментарий исходника

```
Visualize as black when unmodified. Red when blocked (with differing intensities to indicate axes)
Mirrors visualization in https://www.gamasutra.com/blogs/JoshSutphin/20130416/190541/Doing_Thumbstick_Dead_Zones_Right.php.
```

<a id="sym-186361"></a>

## UInputModifierScalar::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 220 · prototype

```
EDataValidationResult UInputModifierScalar::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185826)

<a id="sym-186362"></a>

## UInputModifierScalar::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 234 · prototype

```
FInputActionValue UInputModifierScalar::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185827)

<a id="sym-186363"></a>

## UInputModifierScaleByDeltaTime::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 246 · prototype

```
FInputActionValue UInputModifierScaleByDeltaTime::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185828)

<a id="sym-186364"></a>

## UInputModifierNegate::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 267 · prototype

```
FInputActionValue UInputModifierNegate::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185829)

<a id="sym-186365"></a>

## UInputModifierNegate::GetVisualizationColor_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 268 · prototype

```
FLinearColor UInputModifierNegate::GetVisualizationColor_Implementation(FInputActionValue SampleValue,FInputActionValue FinalValue) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185830)

<a id="sym-186366"></a>

## UInputModifierSmooth::ClearSmoothedAxis

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 279 · prototype

```
void UInputModifierSmooth::ClearSmoothedAxis()
```

[Разбор связанной реализации](symbols-0186.md#sym-185837)

<a id="sym-186367"></a>

## UInputModifierSmooth::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 298 · prototype

```
FInputActionValue UInputModifierSmooth::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185838)

<a id="sym-186368"></a>

## UInputModifierSmooth::ReceiveModifierReinstanced_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 299 · prototype

```
UE_API void UInputModifierSmooth::ReceiveModifierReinstanced_Implementation(const UInputModifier * OldModifier)
```

[Разбор связанной реализации](symbols-0186.md#sym-185839)

<a id="sym-186369"></a>

## UInputModifierResponseCurveExponential::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 316 · prototype

```
FInputActionValue UInputModifierResponseCurveExponential::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185840)

<a id="sym-186370"></a>

## UInputModifierResponseCurveUser::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 339 · prototype

```
FInputActionValue UInputModifierResponseCurveUser::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185841)

<a id="sym-186371"></a>

## UInputModifierFOVScaling::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 370 · prototype

```
FInputActionValue UInputModifierFOVScaling::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185842)

<a id="sym-186372"></a>

## UInputModifierToWorldSpace::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 384 · prototype

```
FInputActionValue UInputModifierToWorldSpace::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185843)

<a id="sym-186373"></a>

## UInputModifierToWorldSpace::GetVisualizationColor_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 385 · prototype

```
FLinearColor UInputModifierToWorldSpace::GetVisualizationColor_Implementation(FInputActionValue SampleValue,FInputActionValue FinalValue) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185844)

<a id="sym-186374"></a>

## UInputModifierSwizzleAxis::ModifyRaw_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 423 · prototype

```
FInputActionValue UInputModifierSwizzleAxis::ModifyRaw_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue CurrentValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185845)

<a id="sym-186375"></a>

## UInputModifierSwizzleAxis::GetVisualizationColor_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputModifiers.h, строка 424 · prototype

```
FLinearColor UInputModifierSwizzleAxis::GetVisualizationColor_Implementation(FInputActionValue SampleValue,FInputActionValue FinalValue) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185846)

<a id="sym-186376"></a>

## UE::Input::LexToString

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 62 · prototype

```
FString UE::Input::LexToString(const ETriggerEvent TriggerEvent)
```

[Разбор связанной реализации](symbols-0186.md#sym-185847)

Комментарий исходника

```
Returns an FString that represents the given ETriggerEvent
```

<a id="sym-186377"></a>

## UInputTrigger::GetTriggerType_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 122 · function

```
ETriggerType UInputTrigger::GetTriggerType_Implementation() const
```

AST · строки 122–122

```
122 Возвращает ETriggerType::Explicit
```

<a id="sym-186378"></a>

## UInputTrigger::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 125 · prototype

```
UE_API ETriggerState UInputTrigger::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185849)

Комментарий исходника

```
Triggers on actuation.
```

<a id="sym-186379"></a>

## UInputTrigger::IsActuated

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 143 · function

```
bool UInputTrigger::IsActuated(const FInputActionValue & ForValue) const
```

AST · строки 143–143

```
143 Возвращает ForValue.GetMagnitudeSq() >= ActuationThreshold * ActuationThreshold
```

<a id="sym-186380"></a>

## UInputTrigger::GetTriggerType

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 155 · prototype

```
UE_API ETriggerType UInputTrigger::GetTriggerType() const
```

Явное объявление · строки 155–155

```
155 Событие UInputTrigger::GetTriggerType допускает переопределение в Blueprint. Нативная точка реализации — GetTriggerType_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0187.md#sym-186377)

<a id="sym-186381"></a>

## UInputTrigger::UpdateState

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 164 · prototype

```
UE_API ETriggerState UInputTrigger::UpdateState(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

Явное объявление · строки 164–164

```
164 Событие UInputTrigger::UpdateState допускает переопределение в Blueprint. Нативная точка реализации — UpdateState_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0186.md#sym-185849)

<a id="sym-186382"></a>

## UInputTrigger::GetSupportedTriggerEvents

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 167 · function

```
ETriggerEventsSupported UInputTrigger::GetSupportedTriggerEvents() const
```

AST · строки 167–167

```
167 Возвращает ETriggerEventsSupported::Instant
```

<a id="sym-186383"></a>

## UInputTrigger::IsSupportedTriggerEvent

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 172 · prototype

```
UE_API bool UInputTrigger::IsSupportedTriggerEvent(const ETriggerEventsSupported SupportedEvents,const ETriggerEvent Event)
```

[Разбор связанной реализации](symbols-0186.md#sym-185851)

Комментарий исходника

```
Returns true if the the ETriggerEvent is can be triggered based off of the ETriggerEventsSupported.
```

<a id="sym-186384"></a>

## UInputTrigger::OnTriggerReinstanced

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 183 · prototype

```
UE_API void UInputTrigger::OnTriggerReinstanced(const UInputTrigger * OldTrigger)
```

[Разбор связанной реализации](symbols-0186.md#sym-185850)

Комментарий исходника

```
Called during RebuildControlMappings when this trigger instance replaces an older instance
of the same class. Transfers runtime state from the old trigger so that state-dependent
triggers like Pressed don't see false transitions, and timed triggers don't restart.

The old trigger is guaranteed to be the same class (verified by FEnhancedActionKeyMapping::Equals).

This function copies LastValue, then dispatches to ReceiveTriggerReinstanced for subclass state.
```

<a id="sym-186385"></a>

## UInputTrigger::ReceiveTriggerReinstanced

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 193 · prototype

```
UE_API void UInputTrigger::ReceiveTriggerReinstanced(const UInputTrigger * OldTrigger)
```

Явное объявление · строки 193–193

```
193 Событие UInputTrigger::ReceiveTriggerReinstanced допускает переопределение в Blueprint. Нативная точка реализации — ReceiveTriggerReinstanced_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0187.md#sym-186386)

<a id="sym-186386"></a>

## UInputTrigger::ReceiveTriggerReinstanced_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 194 · function

```
void UInputTrigger::ReceiveTriggerReinstanced_Implementation(const UInputTrigger * OldTrigger)
```

AST · строки 194–194

```
194 Пустое тело функции.
```

<a id="sym-186387"></a>

## UInputTrigger::IsBlocking

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 199 · function

```
bool UInputTrigger::IsBlocking(const ETriggerState State) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 199–199

```
199 Возвращает false
```

<a id="sym-186388"></a>

## UInputTrigger::GetDebugState

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 202 · function

```
FString UInputTrigger::GetDebugState() const
```

Возвращает результат FString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает FString()
```

<a id="sym-186389"></a>

## UInputTriggerTimedBase::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 223 · prototype

```
UE_API ETriggerState UInputTriggerTimedBase::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185852)

Комментарий исходника

```
Transitions to Ongoing on actuation. Never triggers.
```

<a id="sym-186390"></a>

## UInputTriggerTimedBase::CalculateHeldDuration

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 226 · prototype

```
UE_API float UInputTriggerTimedBase::CalculateHeldDuration(const UEnhancedPlayerInput * const PlayerInput,const float DeltaTime) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185854)

Комментарий исходника

```
Calculates the new held duration given the current player input and delta time
```

<a id="sym-186391"></a>

## UInputTriggerTimedBase::ReceiveTriggerReinstanced_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 228 · prototype

```
UE_API void UInputTriggerTimedBase::ReceiveTriggerReinstanced_Implementation(const UInputTrigger * OldTrigger)
```

[Разбор связанной реализации](symbols-0186.md#sym-185853)

<a id="sym-186392"></a>

## UInputTriggerTimedBase::GetSupportedTriggerEvents

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 232 · function

```
ETriggerEventsSupported UInputTriggerTimedBase::GetSupportedTriggerEvents() const
```

AST · строки 232–232

```
232 Возвращает ETriggerEventsSupported::Ongoing
```

<a id="sym-186393"></a>

## UInputTriggerTimedBase::GetDebugState

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 247 · function

```
FString UInputTriggerTimedBase::GetDebugState() const
```

AST · строки 247–247

```
247 Возвращает HeldDuration ? FString::Printf(TEXT("Held:%.2f"), HeldDuration) : FString()
```

<a id="sym-186394"></a>

## UInputTriggerDown::GetSupportedTriggerEvents

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 267 · function

```
ETriggerEventsSupported UInputTriggerDown::GetSupportedTriggerEvents() const
```

AST · строки 267–267

```
267 Возвращает ETriggerEventsSupported::Instant
```

<a id="sym-186395"></a>

## UInputTriggerDown::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 271 · prototype

```
ETriggerState UInputTriggerDown::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185855)

<a id="sym-186396"></a>

## UInputTriggerPressed::GetSupportedTriggerEvents

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 284 · function

```
ETriggerEventsSupported UInputTriggerPressed::GetSupportedTriggerEvents() const
```

AST · строки 284–284

```
284 Возвращает ETriggerEventsSupported::Instant
```

<a id="sym-186397"></a>

## UInputTriggerPressed::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 288 · prototype

```
ETriggerState UInputTriggerPressed::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185856)

<a id="sym-186398"></a>

## UInputTriggerPressed::GetDebugState

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 289 · function

```
FString UInputTriggerPressed::GetDebugState() const
```

AST · строки 289–289

```
289 Возвращает IsActuated(LastValue) ? FString(TEXT("Pressed:Held")) : FString()
```

<a id="sym-186399"></a>

## UInputTriggerReleased::GetSupportedTriggerEvents

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 303 · function

```
ETriggerEventsSupported UInputTriggerReleased::GetSupportedTriggerEvents() const
```

AST · строки 303–303

```
303 Возвращает ETriggerEventsSupported::Instant
```

<a id="sym-186400"></a>

## UInputTriggerReleased::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 307 · prototype

```
ETriggerState UInputTriggerReleased::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185857)

<a id="sym-186401"></a>

## UInputTriggerReleased::GetDebugState

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 308 · function

```
FString UInputTriggerReleased::GetDebugState() const
```

AST · строки 308–308

```
308 Возвращает IsActuated(LastValue) ? FString(TEXT("Released:Held")) : FString()
```

<a id="sym-186402"></a>

## UInputTriggerHold::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 326 · prototype

```
ETriggerState UInputTriggerHold::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185858)

<a id="sym-186403"></a>

## UInputTriggerHold::ReceiveTriggerReinstanced_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 327 · prototype

```
UE_API void UInputTriggerHold::ReceiveTriggerReinstanced_Implementation(const UInputTrigger * OldTrigger)
```

[Разбор связанной реализации](symbols-0186.md#sym-185859)

<a id="sym-186404"></a>

## UInputTriggerHold::GetSupportedTriggerEvents

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 330 · function

```
ETriggerEventsSupported UInputTriggerHold::GetSupportedTriggerEvents() const
```

AST · строки 330–330

```
330 Возвращает ETriggerEventsSupported::Ongoing
```

<a id="sym-186405"></a>

## UInputTriggerHold::GetDebugState

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 340 · function

```
FString UInputTriggerHold::GetDebugState() const
```

AST · строки 340–340

```
340 Возвращает HeldDuration ? FString::Printf(TEXT("Hold:%.2f/%.2f"), HeldDuration, HoldTimeThreshold) : FString()
```

<a id="sym-186406"></a>

## UInputTriggerHoldAndRelease::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 353 · prototype

```
ETriggerState UInputTriggerHoldAndRelease::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185860)

<a id="sym-186407"></a>

## UInputTriggerTap::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 371 · prototype

```
ETriggerState UInputTriggerTap::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185861)

<a id="sym-186408"></a>

## UInputTriggerTap::GetSupportedTriggerEvents

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 374 · function

```
ETriggerEventsSupported UInputTriggerTap::GetSupportedTriggerEvents() const
```

AST · строки 374–374

```
374 Возвращает ETriggerEventsSupported::Instant
```

<a id="sym-186409"></a>

## UInputTriggerRepeatedTap::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 392 · prototype

```
ETriggerState UInputTriggerRepeatedTap::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185863)

<a id="sym-186410"></a>

## UInputTriggerRepeatedTap::GetDebugState

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 393 · prototype

```
FString UInputTriggerRepeatedTap::GetDebugState() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185864)

<a id="sym-186411"></a>

## UInputTriggerRepeatedTap::UInputTriggerRepeatedTap

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 396 · prototype

```
UE_API UInputTriggerRepeatedTap::UInputTriggerRepeatedTap()
```

[Разбор связанной реализации](symbols-0186.md#sym-185862)

<a id="sym-186412"></a>

## UInputTriggerPulse::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 467 · prototype

```
ETriggerState UInputTriggerPulse::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185866)

<a id="sym-186413"></a>

## UInputTriggerPulse::ReceiveTriggerReinstanced_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 468 · prototype

```
UE_API void UInputTriggerPulse::ReceiveTriggerReinstanced_Implementation(const UInputTrigger * OldTrigger)
```

[Разбор связанной реализации](symbols-0186.md#sym-185865)

<a id="sym-186414"></a>

## UInputTriggerPulse::GetDebugState

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 483 · function

```
FString UInputTriggerPulse::GetDebugState() const
```

AST · строки 483–483

```
483 Возвращает HeldDuration ? FString::Printf(TEXT("Triggers:%d/%d, Interval:%.2f/%.2f"), TriggerCount, TriggerLimit, (HeldDuration/(Interval*(TriggerCount+1))), Interval) : FString()
```

<a id="sym-186415"></a>

## UInputTriggerChordAction::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 499 · prototype

```
UE_API EDataValidationResult UInputTriggerChordAction::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185867)

<a id="sym-186416"></a>

## UInputTriggerChordAction::GetTriggerType_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 504 · function

```
ETriggerType UInputTriggerChordAction::GetTriggerType_Implementation() const
```

AST · строки 504–504

```
504 Возвращает ETriggerType::Implicit
```

<a id="sym-186417"></a>

## UInputTriggerChordAction::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 506 · prototype

```
UE_API ETriggerState UInputTriggerChordAction::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185868)

<a id="sym-186418"></a>

## UInputTriggerChordAction::IsBlocking

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 507 · function

```
bool UInputTriggerChordAction::IsBlocking(const ETriggerState State) const
```

Результат определяет оператор != для левого операнда State и правого операнда ETriggerState::Triggered.

AST · строки 507–507

```
507 Возвращает State != ETriggerState::Triggered
```

<a id="sym-186419"></a>

## UInputTriggerChordBlocker::GetTriggerType_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 525 · function

```
ETriggerType UInputTriggerChordBlocker::GetTriggerType_Implementation() const
```

AST · строки 525–525

```
525 Возвращает ETriggerType::Blocker
```

<a id="sym-186420"></a>

## UInputTriggerChordBlocker::IsBlocking

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 526 · function

```
bool UInputTriggerChordBlocker::IsBlocking(const ETriggerState State) const
```

Результат определяет оператор == для левого операнда State и правого операнда ETriggerState::Triggered.

AST · строки 526–526

```
526 Возвращает State == ETriggerState::Triggered
```

<a id="sym-186421"></a>

## UInputTriggerCombo::UInputTriggerCombo

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 575 · prototype

```
UE_API UInputTriggerCombo::UInputTriggerCombo()
```

[Разбор связанной реализации](symbols-0186.md#sym-185869)

<a id="sym-186422"></a>

## UInputTriggerCombo::GetTriggerType_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 579 · function

```
ETriggerType UInputTriggerCombo::GetTriggerType_Implementation() const
```

AST · строки 579–579

```
579 Возвращает ETriggerType::Implicit
```

<a id="sym-186423"></a>

## UInputTriggerCombo::UpdateState_Implementation

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 581 · prototype

```
UE_API ETriggerState UInputTriggerCombo::UpdateState_Implementation(const UEnhancedPlayerInput * PlayerInput,FInputActionValue ModifiedValue,float DeltaTime)
```

[Разбор связанной реализации](symbols-0186.md#sym-185870)

<a id="sym-186424"></a>

## UInputTriggerCombo::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 594 · prototype

```
UE_API EDataValidationResult UInputTriggerCombo::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185871)

<a id="sym-186425"></a>

## UInputTriggerCombo::GetSupportedTriggerEvents

Plugins/EnhancedInput/Source/EnhancedInput/Public/InputTriggers.h, строка 613 · function

```
PRAGMA_ENABLE_DEPRECATION_WARNINGS ETriggerEventsSupported UInputTriggerCombo::GetSupportedTriggerEvents() const
```

AST · строки 613–613

```
613 Возвращает ETriggerEventsSupported::All
```

<a id="sym-186426"></a>

## UPlayerMappableInputConfig::UPlayerMappableInputConfig

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableInputConfig.h, строка 27 · prototype

```
UPlayerMappableInputConfig::UPlayerMappableInputConfig(const FObjectInitializer & ObjectInitializer)
```

[Разбор связанной реализации](symbols-0186.md#sym-185872)

<a id="sym-186427"></a>

## UPlayerMappableInputConfig::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableInputConfig.h, строка 32 · prototype

```
EDataValidationResult UPlayerMappableInputConfig::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185874)

<a id="sym-186428"></a>

## UPlayerMappableInputConfig::ForEachDefaultPlayerMappableKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableInputConfig.h, строка 36 · prototype

```
void UPlayerMappableInputConfig::ForEachDefaultPlayerMappableKey(TFunctionRef<void (const FEnhancedActionKeyMapping &)> Operation) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185875)

Комментарий исходника

```
Iterate all the player mappable keys in this config in the default input mapping contexts
```

<a id="sym-186429"></a>

## UPlayerMappableInputConfig::GetPlayerMappableKeys

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableInputConfig.h, строка 40 · prototype

```
TArray<FEnhancedActionKeyMapping> UPlayerMappableInputConfig::GetPlayerMappableKeys() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185876)

Комментарий исходника

```
Get all the player mappable keys in this config.
```

<a id="sym-186430"></a>

## UPlayerMappableInputConfig::GetMappingByName

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableInputConfig.h, строка 44 · prototype

```
FEnhancedActionKeyMapping UPlayerMappableInputConfig::GetMappingByName(const FName MappingName) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185878)

Комментарий исходника

```
Returns the action key mapping for the mapping that matches the given name
```

<a id="sym-186431"></a>

## UPlayerMappableInputConfig::GetKeysBoundToAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableInputConfig.h, строка 48 · prototype

```
TArray<FEnhancedActionKeyMapping> UPlayerMappableInputConfig::GetKeysBoundToAction(const UInputAction * InAction) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185880)

Комментарий исходника

```
Returns all the keys mapped to a specific Input Action in this mapping config.
```

<a id="sym-186432"></a>

## UPlayerMappableInputConfig::ResetToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableInputConfig.h, строка 52 · prototype

```
void UPlayerMappableInputConfig::ResetToDefault()
```

[Разбор связанной реализации](symbols-0186.md#sym-185873)

Комментарий исходника

```
Resets this mappable config to use the keys
```

<a id="sym-186433"></a>

## UPlayerMappableInputConfig::GetMappingContexts

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableInputConfig.h, строка 80 · function

```
const TMap<TObjectPtr<UInputMappingContext>,int32> & UPlayerMappableInputConfig::GetMappingContexts() const
```

Границы Ctags · строки 80–80

```
80 Возвращает Contexts
```

<a id="sym-186434"></a>

## UPlayerMappableInputConfig::GetConfigName

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableInputConfig.h, строка 83 · function

```
const FName UPlayerMappableInputConfig::GetConfigName() const
```

AST · строки 83–83

```
83 Возвращает ConfigName
```

<a id="sym-186435"></a>

## UPlayerMappableInputConfig::GetDisplayName

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableInputConfig.h, строка 86 · function

```
const FText & UPlayerMappableInputConfig::GetDisplayName() const
```

Границы Ctags · строки 86–86

```
86 Возвращает ConfigDisplayName
```

<a id="sym-186436"></a>

## UPlayerMappableInputConfig::IsDeprecated

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableInputConfig.h, строка 89 · function

```
const bool UPlayerMappableInputConfig::IsDeprecated() const
```

AST · строки 89–89

```
89 Возвращает bIsDeprecated
```

<a id="sym-186437"></a>

## UPlayerMappableInputConfig::GetMetadata

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableInputConfig.h, строка 93 · function

```
UObject * UPlayerMappableInputConfig::GetMetadata() const
```

AST · строки 93–93

```
93 Возвращает Metadata
```

<a id="sym-186438"></a>

## UPlayerMappableKeySettings::MakeMappingName

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableKeySettings.h, строка 23 · function

```
FName UPlayerMappableKeySettings::MakeMappingName(const FEnhancedActionKeyMapping * OwningActionKeyMapping) const
```

Возвращает результат GetMappingName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает GetMappingName()
```

<a id="sym-186439"></a>

## UPlayerMappableKeySettings::GetMappingName

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableKeySettings.h, строка 24 · function

```
FName UPlayerMappableKeySettings::GetMappingName() const
```

AST · строки 24–24

```
24 Возвращает Name
```

<a id="sym-186440"></a>

## UPlayerMappableKeySettings::IsDataValid

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableKeySettings.h, строка 27 · prototype

```
UE_API EDataValidationResult UPlayerMappableKeySettings::IsDataValid(class FDataValidationContext & Context) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185882)

<a id="sym-186441"></a>

## UPlayerMappableKeySettings::PostLoad

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableKeySettings.h, строка 28 · prototype

```
UE_API void UPlayerMappableKeySettings::PostLoad()
```

[Разбор связанной реализации](symbols-0186.md#sym-185883)

<a id="sym-186442"></a>

## UPlayerMappableKeySettings::GetKnownMappingNames

Plugins/EnhancedInput/Source/EnhancedInput/Public/PlayerMappableKeySettings.h, строка 38 · prototype

```
UE_API const TArray<FName> & UPlayerMappableKeySettings::GetKnownMappingNames()
```

[Разбор связанной реализации](symbols-0186.md#sym-185884)

Комментарий исходника

```
Get the known mapping names that are current in use. This is a helper function if you want to use a "GetOptions" metadata on a UPROPERTY.
For example, the following will display a little drop down menu to select from all current mapping names:

 UPROPERTY(EditAnywhere, BlueprintReadOnly, meta=(GetOptions="EnhancedInput.PlayerMappableKeySettings.GetKnownMappingNames"))
 FName MappingName;
```

<a id="sym-186443"></a>

## ENUM_RANGE_BY_FIRST_AND_LAST

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 49 · prototype

```
ENUM_RANGE_BY_FIRST_AND_LAST(EPlayerMappableKeySlot,EPlayerMappableKeySlot::First,EPlayerMappableKeySlot::Seventh)
```

[Одноимённые определения макроса](macros.md#macro-512)

<a id="sym-186444"></a>

## FMapPlayerKeyArgs::FMapPlayerKeyArgs

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 58 · prototype

```
UE_API PRAGMA_DISABLE_DEPRECATION_WARNINGS FMapPlayerKeyArgs::FMapPlayerKeyArgs()
```

[Разбор связанной реализации](symbols-0186.md#sym-185891)

<a id="sym-186445"></a>

## FMapPlayerKeyArgs::~FMapPlayerKeyArgs

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 59 · prototype

```
FMapPlayerKeyArgs::~FMapPlayerKeyArgs()
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186446"></a>

## FMapPlayerKeyArgs::FMapPlayerKeyArgs

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 60 · prototype

```
FMapPlayerKeyArgs::FMapPlayerKeyArgs(const FMapPlayerKeyArgs &)
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186447"></a>

## FMapPlayerKeyArgs::FMapPlayerKeyArgs

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 61 · prototype

```
FMapPlayerKeyArgs::FMapPlayerKeyArgs(FMapPlayerKeyArgs &&)
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186448"></a>

## FMapPlayerKeyArgs::operator =

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 62 · prototype

```
FMapPlayerKeyArgs & FMapPlayerKeyArgs::operator =(const FMapPlayerKeyArgs &)
```

Явное объявление · строки 62–62

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-186449"></a>

## FMapPlayerKeyArgs::operator =

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 63 · prototype

```
FMapPlayerKeyArgs & FMapPlayerKeyArgs::operator =(FMapPlayerKeyArgs &&)
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-186450"></a>

## FPlayerKeyMapping::FPlayerKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 116 · prototype

```
UE_API FPlayerKeyMapping::FPlayerKeyMapping()
```

[Разбор связанной реализации](symbols-0186.md#sym-185892)

<a id="sym-186451"></a>

## FPlayerKeyMapping::FPlayerKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 118 · prototype

```
UE_API FPlayerKeyMapping::FPlayerKeyMapping(const FEnhancedActionKeyMapping & OriginalMapping,EPlayerMappableKeySlot InSlot=EPlayerMappableKeySlot::Unspecified,const FHardwareDeviceIdentifier & InHardwareDevice=FHardwareDeviceIdentifier::Invalid)
```

[Разбор связанной реализации](symbols-0186.md#sym-185893)

<a id="sym-186452"></a>

## FPlayerKeyMapping::IsCustomized

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 127 · prototype

```
UE_API bool FPlayerKeyMapping::IsCustomized() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185895)

Комментарий исходника

```
Returns true if this mapping has been customized by the player, and false if it has not been.
```

<a id="sym-186453"></a>

## FPlayerKeyMapping::IsValid

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 130 · prototype

```
UE_API bool FPlayerKeyMapping::IsValid() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185896)

Комментарий исходника

```
Returns true if this player mapping is valid
```

<a id="sym-186454"></a>

## FPlayerKeyMapping::GetCurrentKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 136 · prototype

```
UE_API const FKey & FPlayerKeyMapping::GetCurrentKey() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185897)

Комментарий исходника

```
Returns the key that the player has mapped. If the player has not mapped one yet, then this returns the
default key mapping from the input mapping context.
```

<a id="sym-186455"></a>

## FPlayerKeyMapping::GetDefaultKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 139 · prototype

```
UE_API const FKey & FPlayerKeyMapping::GetDefaultKey() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185898)

Комментарий исходника

```
Returns the default key that this mapping is to
```

<a id="sym-186456"></a>

## FPlayerKeyMapping::ToString

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 142 · prototype

```
UE_API FString FPlayerKeyMapping::ToString() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185899)

Комментарий исходника

```
Print out some debug information about this player key mappings
```

<a id="sym-186457"></a>

## FPlayerKeyMapping::GetMappingName

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 148 · prototype

```
UE_API const FName FPlayerKeyMapping::GetMappingName() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185900)

Комментарий исходника

```
The unique FName associated with this mapping. This is defined by this mappings owning Input Action
or the individual Enhanced Action Key Mapping if it is overridden
```

<a id="sym-186458"></a>

## FPlayerKeyMapping::GetDisplayName

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 151 · prototype

```
UE_API const FText & FPlayerKeyMapping::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185901)

Комментарий исходника

```
The localized display name to use for this mapping
```

<a id="sym-186459"></a>

## FPlayerKeyMapping::GetDisplayCategory

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 154 · prototype

```
UE_API const FText & FPlayerKeyMapping::GetDisplayCategory() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185902)

Комментарий исходника

```
The localized display name for the category to use for this mapping
```

<a id="sym-186460"></a>

## FPlayerKeyMapping::GetSlot

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 157 · prototype

```
UE_API EPlayerMappableKeySlot FPlayerKeyMapping::GetSlot() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185903)

Комментарий исходника

```
Returns what player mappable slot this mapping is in
```

<a id="sym-186461"></a>

## FPlayerKeyMapping::GetHardwareDeviceId

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 160 · prototype

```
UE_API const FHardwareDeviceIdentifier & FPlayerKeyMapping::GetHardwareDeviceId() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185904)

Комментарий исходника

```
Returns the optional hardware device ID that this mapping is specific to
```

<a id="sym-186462"></a>

## FPlayerKeyMapping::GetPrimaryDeviceType

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 163 · prototype

```
UE_API EHardwareDevicePrimaryType FPlayerKeyMapping::GetPrimaryDeviceType() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185905)

Комментарий исходника

```
Gets the primary device type associated with this key mapping. Taken from the HardwareDeviceId.
```

<a id="sym-186463"></a>

## FPlayerKeyMapping::GetHardwareDeviceSupportedFeatures

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 166 · prototype

```
UE_API EHardwareDeviceSupportedFeatures::Type FPlayerKeyMapping::GetHardwareDeviceSupportedFeatures() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185906)

Комментарий исходника

```
Gets the supported hardware device feature flags associated with this key mapping. Taken from the HardwareDeviceId.
```

<a id="sym-186464"></a>

## FPlayerKeyMapping::GetAssociatedInputAction

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 169 · prototype

```
UE_API const UInputAction * FPlayerKeyMapping::GetAssociatedInputAction() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185907)

Комментарий исходника

```
Returns the input action asset associated with this player key mapping
```

<a id="sym-186465"></a>

## FPlayerKeyMapping::ResetToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 172 · prototype

```
UE_API void FPlayerKeyMapping::ResetToDefault()
```

[Разбор связанной реализации](symbols-0186.md#sym-185909)

Комментарий исходника

```
Resets the current mapping to the default one
```

<a id="sym-186466"></a>

## FPlayerKeyMapping::SetCurrentKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 175 · prototype

```
UE_API void FPlayerKeyMapping::SetCurrentKey(const FKey & NewKey)
```

[Разбор связанной реализации](symbols-0186.md#sym-185910)

Комментарий исходника

```
Sets the value of the current key to the one given
```

<a id="sym-186467"></a>

## FPlayerKeyMapping::SetHardwareDeviceId

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 178 · prototype

```
UE_API void FPlayerKeyMapping::SetHardwareDeviceId(const FHardwareDeviceIdentifier & InDeviceId)
```

[Разбор связанной реализации](symbols-0186.md#sym-185911)

Комментарий исходника

```
Sets the value of the hardware device ID that this custom key mapping is associated with. This can be used to filter key mappings per input device
```

<a id="sym-186468"></a>

## FPlayerKeyMapping::UpdateDefaultKeyFromActionKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 184 · prototype

```
UE_API void FPlayerKeyMapping::UpdateDefaultKeyFromActionKeyMapping(const FEnhancedActionKeyMapping & OriginalMapping)
```

[Разбор связанной реализации](symbols-0186.md#sym-185913)

Комментарий исходника

```
Sets the Default Key on this mapping to that of the given ActionKeyMapping.
Checks for customization of this key. This is for use during player key registration.
```

<a id="sym-186469"></a>

## FPlayerKeyMapping::UpdateMetadataFromActionKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 191 · prototype

```
UE_API void FPlayerKeyMapping::UpdateMetadataFromActionKeyMapping(const FEnhancedActionKeyMapping & OriginalMapping)
```

[Разбор связанной реализации](symbols-0186.md#sym-185912)

Комментарий исходника

```
Updates the metadata properties on this player mapped key based on the given
enhanced action mapping. This will populate the fields on this struct that are not editable
by the player such as the localized display name and default key.
```

<a id="sym-186470"></a>

## FPlayerKeyMapping::operator ==

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 194 · prototype

```
UE_API bool FPlayerKeyMapping::operator ==(const FPlayerKeyMapping & Other) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185914)

<a id="sym-186471"></a>

## FPlayerKeyMapping::operator !=

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 195 · prototype

```
UE_API bool FPlayerKeyMapping::operator !=(const FPlayerKeyMapping & Other) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185915)

<a id="sym-186472"></a>

## FPlayerKeyMapping::operator =

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 196 · prototype

```
UE_API FPlayerKeyMapping & FPlayerKeyMapping::operator =(FPlayerKeyMapping & Other)
```

[Разбор связанной реализации](symbols-0186.md#sym-185916)

<a id="sym-186473"></a>

## FPlayerKeyMapping::operator =

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 197 · prototype

```
UE_API FPlayerKeyMapping & FPlayerKeyMapping::operator =(const FPlayerKeyMapping & Other)
```

[Разбор связанной реализации](symbols-0186.md#sym-185917)

<a id="sym-186474"></a>

## FPlayerKeyMapping::FPlayerKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 198 · prototype

```
UE_API FPlayerKeyMapping::FPlayerKeyMapping(const FPlayerKeyMapping & Other)
```

[Разбор связанной реализации](symbols-0186.md#sym-185894)

<a id="sym-186475"></a>

## FPlayerKeyMapping::IsDirty

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 201 · prototype

```
UE_API const bool FPlayerKeyMapping::IsDirty() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185918)

Комментарий исходника

```
Returns true if this mapping has been modified since it was registered from an IMC
```

<a id="sym-186476"></a>

## FKeyMappingRow::HasAnyMappings

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 261 · prototype

```
UE_API bool FKeyMappingRow::HasAnyMappings() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185937)

Комментарий исходника

```
Returns true if this row has any mappings in it
```

<a id="sym-186477"></a>

## FPlayerMappableKeyQueryOptions::FPlayerMappableKeyQueryOptions

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 273 · prototype

```
UE_API FPlayerMappableKeyQueryOptions::FPlayerMappableKeyQueryOptions()
```

[Разбор связанной реализации](symbols-0186.md#sym-185997)

<a id="sym-186478"></a>

## UEnhancedPlayerMappableKeyProfile::Serialize

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 321 · prototype

```
UE_API void UEnhancedPlayerMappableKeyProfile::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0186.md#sym-185938)

Комментарий исходника

```
Because the key mapping profile is serialized as a subobject of the UEnhancedInputUserSettings and requires
some custom serialization logic, you should not override the Serialize method on your custom key profile.
If you need to add custom serialization logic then you can create a struct UPROPERTY and override the struct's
serialization logic, which will prevent you from running into possible issues with subobjects.
```

<a id="sym-186479"></a>

## UEnhancedPlayerMappableKeyProfile::SetDisplayName

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 325 · prototype

```
UE_API void UEnhancedPlayerMappableKeyProfile::SetDisplayName(const FText & NewDisplayName)
```

[Разбор связанной реализации](symbols-0186.md#sym-185922)

<a id="sym-186480"></a>

## UEnhancedPlayerMappableKeyProfile::GetProfileIdentifer

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 328 · prototype

```
UE_API const FGameplayTag & UEnhancedPlayerMappableKeyProfile::GetProfileIdentifer() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185923)

<a id="sym-186481"></a>

## UEnhancedPlayerMappableKeyProfile::GetProfileIdString

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 331 · prototype

```
UE_API const FString & UEnhancedPlayerMappableKeyProfile::GetProfileIdString() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185924)

<a id="sym-186482"></a>

## UEnhancedPlayerMappableKeyProfile::GetProfileDisplayName

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 335 · prototype

```
UE_API const FText & UEnhancedPlayerMappableKeyProfile::GetProfileDisplayName() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185925)

Комментарий исходника

```
Get the localized display name for this profile
```

<a id="sym-186483"></a>

## UEnhancedPlayerMappableKeyProfile::GetPlayerMappingRows

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 343 · prototype

```
UE_API const TMap<FName,FKeyMappingRow> & UEnhancedPlayerMappableKeyProfile::GetPlayerMappingRows() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185926)

Комментарий исходника

```
Get all known key mappings for this profile.

This returns a map of "Mapping Name" -> Player Mappings to that name
```

<a id="sym-186484"></a>

## UEnhancedPlayerMappableKeyProfile::ResetMappingToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 347 · prototype

```
UE_API void UEnhancedPlayerMappableKeyProfile::ResetMappingToDefault(const FName InMappingName)
```

[Разбор связанной реализации](symbols-0186.md#sym-185927)

Комментарий исходника

```
Resets every player key mapping to this mapping back to it's default value
```

<a id="sym-186485"></a>

## UEnhancedPlayerMappableKeyProfile::FindKeyMappingRowMutable

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 350 · prototype

```
UE_API FKeyMappingRow * UEnhancedPlayerMappableKeyProfile::FindKeyMappingRowMutable(const FName InMappingName)
```

[Разбор связанной реализации](symbols-0186.md#sym-185928)

Комментарий исходника

```
Get all the key mappings associated with the given mapping name on this profile
```

<a id="sym-186486"></a>

## UEnhancedPlayerMappableKeyProfile::FindKeyMappingRow

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 353 · prototype

```
UE_API const FKeyMappingRow * UEnhancedPlayerMappableKeyProfile::FindKeyMappingRow(const FName InMappingName) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185929)

Комментарий исходника

```
Get all the key mappings associated with the given mapping name on this profile
```

<a id="sym-186487"></a>

## UEnhancedPlayerMappableKeyProfile::DumpProfileToLog

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 357 · prototype

```
UE_API void UEnhancedPlayerMappableKeyProfile::DumpProfileToLog() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185930)

Комментарий исходника

```
A helper function to print out all the current profile settings to the log.
```

<a id="sym-186488"></a>

## UEnhancedPlayerMappableKeyProfile::ToString

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 361 · prototype

```
UE_API FString UEnhancedPlayerMappableKeyProfile::ToString() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185931)

Комментарий исходника

```
Returns a string that can be used to debug the current key mappings.
```

<a id="sym-186489"></a>

## UEnhancedPlayerMappableKeyProfile::GetMappedKeysInRow

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 369 · prototype

```
UE_API int32 UEnhancedPlayerMappableKeyProfile::GetMappedKeysInRow(const FName MappingName,TArray<FKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185932)

Комментарий исходника

```
Returns all FKey's bound to the given mapping Name on this profile.

Returns the number of keys for the given mapping name
```

<a id="sym-186490"></a>

## UEnhancedPlayerMappableKeyProfile::GetPlayerMappedKeysForRebuildControlMappings

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 379 · prototype

```
UE_API int32 UEnhancedPlayerMappableKeyProfile::GetPlayerMappedKeysForRebuildControlMappings(const FEnhancedActionKeyMapping & DefaultMapping,TArray<FKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185933)

Комментарий исходника

```
Called during IEnhancedInputSubsystemInterface::RebuildControlMappings, this provides your user settings
the opportunity to decide what key mappings get added for a given FEnhancedActionKeyMapping, and applied to the player.

Override this to change what query options are being used during the controls being rebuilt of enhanced input.

If the given Out Array is empty, then the Default Mapping will be applied to the player, but no player mapped keys will be.
```

<a id="sym-186491"></a>

## UEnhancedPlayerMappableKeyProfile::QueryPlayerMappedKeys

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 390 · prototype

```
UE_API int32 UEnhancedPlayerMappableKeyProfile::QueryPlayerMappedKeys(const FPlayerMappableKeyQueryOptions & Options,TArray<FKey> & OutKeys) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185934)

Комментарий исходника

```
Populates the OutKeys array with any player mapped FKeys for the given default mapping. 

This is what IEnhancedInputSubsystemInterface::RebuildControlMappings calls to determine
what keys should actually be applied when building the control mappings.

Returns the number of player mapped keys to the given Default Mapping
```

<a id="sym-186492"></a>

## UEnhancedPlayerMappableKeyProfile::GetMappingNamesForKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 398 · prototype

```
UE_API int32 UEnhancedPlayerMappableKeyProfile::GetMappingNamesForKey(const FKey & InKey,TArray<FName> & OutMappingNames) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185936)

Комментарий исходника

```
Populates the OutMappedMappingNames with every mapping on this profile that has a mapping to the given key.

Returns the number of mappings to this key
```

<a id="sym-186493"></a>

## UEnhancedPlayerMappableKeyProfile::FindKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 401 · prototype

```
UE_API FPlayerKeyMapping * UEnhancedPlayerMappableKeyProfile::FindKeyMapping(const FMapPlayerKeyArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185939)

Комментарий исходника

```
Returns a pointer to the player key mapping that fits with the given arguments. Returns null if none exist.
```

<a id="sym-186494"></a>

## UEnhancedPlayerMappableKeyProfile::K2_FindKeyMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 404 · prototype

```
UE_API void UEnhancedPlayerMappableKeyProfile::K2_FindKeyMapping(FPlayerKeyMapping & OutKeyMapping,const FMapPlayerKeyArgs & InArgs) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185941)

<a id="sym-186495"></a>

## UEnhancedPlayerMappableKeyProfile::ResetToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 410 · prototype

```
UE_API void UEnhancedPlayerMappableKeyProfile::ResetToDefault()
```

[Разбор связанной реализации](symbols-0186.md#sym-185919)

Комментарий исходника

```
Resets all the key mappings in this profile to their default value from their Input Mapping Context.
```

<a id="sym-186496"></a>

## UEnhancedPlayerMappableKeyProfile::DoesMappingPassQueryOptions

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 416 · prototype

```
UE_API bool UEnhancedPlayerMappableKeyProfile::DoesMappingPassQueryOptions(const FPlayerKeyMapping & PlayerMapping,const FPlayerMappableKeyQueryOptions & Options) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185935)

Комментарий исходника

```
Returns true if the given player key mapping passes the query filter provided.
```

<a id="sym-186497"></a>

## UEnhancedPlayerMappableKeyProfile::EquipProfile

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 427 · prototype

```
UE_API void UEnhancedPlayerMappableKeyProfile::EquipProfile()
```

[Разбор связанной реализации](symbols-0186.md#sym-185920)

Комментарий исходника

```
Equips the current key profile. This will always be called after the previous key profile's UnEquip function.
 Make any changes to the given Enhanced Player input object that may be necessary for
your custom profile.

This function will only ever be called by UEnhancedInputUserSettings::SetKeyProfile.
```

<a id="sym-186498"></a>

## UEnhancedPlayerMappableKeyProfile::UnEquipProfile

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 435 · prototype

```
UE_API void UEnhancedPlayerMappableKeyProfile::UnEquipProfile()
```

[Разбор связанной реализации](symbols-0186.md#sym-185921)

Комментарий исходника

```
UnEquips the current profile. Make any changes to the given Enhanced Player input object that may be necessary for
your custom profile.

This function will only ever be called by UEnhancedInputUserSettings::SetKeyProfile
```

<a id="sym-186499"></a>

## FPlayerMappableKeyProfileCreationArgs::FPlayerMappableKeyProfileCreationArgs

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 469 · prototype

```
UE_API PRAGMA_DISABLE_DEPRECATION_WARNINGS FPlayerMappableKeyProfileCreationArgs::FPlayerMappableKeyProfileCreationArgs()
```

[Разбор связанной реализации](symbols-0186.md#sym-185975)

<a id="sym-186500"></a>

## FPlayerMappableKeyProfileCreationArgs::~FPlayerMappableKeyProfileCreationArgs

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 470 · prototype

```
FPlayerMappableKeyProfileCreationArgs::~FPlayerMappableKeyProfileCreationArgs()
```

Явное объявление · строки 470–470

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186501"></a>

## FPlayerMappableKeyProfileCreationArgs::FPlayerMappableKeyProfileCreationArgs

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 471 · prototype

```
FPlayerMappableKeyProfileCreationArgs::FPlayerMappableKeyProfileCreationArgs(const FPlayerMappableKeyProfileCreationArgs &)
```

Явное объявление · строки 471–471

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186502"></a>

## FPlayerMappableKeyProfileCreationArgs::FPlayerMappableKeyProfileCreationArgs

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 472 · prototype

```
FPlayerMappableKeyProfileCreationArgs::FPlayerMappableKeyProfileCreationArgs(FPlayerMappableKeyProfileCreationArgs &&)
```

Явное объявление · строки 472–472

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186503"></a>

## FPlayerMappableKeyProfileCreationArgs::operator =

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 473 · prototype

```
FPlayerMappableKeyProfileCreationArgs & FPlayerMappableKeyProfileCreationArgs::operator =(const FPlayerMappableKeyProfileCreationArgs &)
```

Явное объявление · строки 473–473

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-186504"></a>

## FPlayerMappableKeyProfileCreationArgs::operator =

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 474 · prototype

```
FPlayerMappableKeyProfileCreationArgs & FPlayerMappableKeyProfileCreationArgs::operator =(FPlayerMappableKeyProfileCreationArgs &&)
```

Явное объявление · строки 474–474

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-186505"></a>

## UEnhancedInputUserSettings::Serialize

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 523 · prototype

```
UE_API void UEnhancedInputUserSettings::Serialize(FArchive & Ar)
```

[Разбор связанной реализации](symbols-0186.md#sym-185954)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-186506"></a>

## UEnhancedInputUserSettings::LoadOrCreateSettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 527 · prototype

```
UE_API UEnhancedInputUserSettings * UEnhancedInputUserSettings::LoadOrCreateSettings(ULocalPlayer * LP)
```

[Разбор связанной реализации](symbols-0186.md#sym-185942)

Комментарий исходника

```
Loads or creates new user settings for the owning local player of the given player input
```

<a id="sym-186507"></a>

## UEnhancedInputUserSettings::Initialize

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 528 · prototype

```
UE_API void UEnhancedInputUserSettings::Initialize(ULocalPlayer * LP)
```

[Разбор связанной реализации](symbols-0186.md#sym-185943)

<a id="sym-186508"></a>

## UEnhancedInputUserSettings::ApplySettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 535 · prototype

```
UE_API void UEnhancedInputUserSettings::ApplySettings()
```

[Разбор связанной реализации](symbols-0186.md#sym-185944)

Комментарий исходника

```
Apply any custom input settings to your user. By default, this will just broadcast the OnSettingsApplied delegate
which is a useful hook to maybe rebuild some UI or do other user facing updates.
```

<a id="sym-186509"></a>

## UEnhancedInputUserSettings::SaveSettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 542 · prototype

```
UE_API void UEnhancedInputUserSettings::SaveSettings()
```

[Разбор связанной реализации](symbols-0186.md#sym-185945)

Комментарий исходника

```
Synchronously save the settings to a hardcoded save game slot. This will work for simple games,
but if you need to integrate it into an advanced save system you should Serialize this object out with the rest of your save data.
```

<a id="sym-186510"></a>

## UEnhancedInputUserSettings::AsyncSaveSettings

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 551 · prototype

```
UE_API void UEnhancedInputUserSettings::AsyncSaveSettings()
```

[Разбор связанной реализации](symbols-0186.md#sym-185946)

Комментарий исходника

```
Asynchronously save the settings to a hardcoded save game slot. This will work for simple games,
but if you need to integrate it into an advanced save system you should Serialize this object out with the rest of your save data.

OnAsyncSaveComplete will be called upon save completion.
```

<a id="sym-186511"></a>

## UEnhancedInputUserSettings::HandleSettingsClassChangedOnLoad

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 560 · prototype

```
UE_API void UEnhancedInputUserSettings::HandleSettingsClassChangedOnLoad(UEnhancedInputUserSettings * OldSettingsObject)
```

[Разбор связанной реализации](symbols-0186.md#sym-185947)

Комментарий исходника

```
Called when a save file is loaded from disk but has a different class then the one specified in the developer settings.

@param OldSettingsObject Pointer to the old user settings object
```

<a id="sym-186512"></a>

## UEnhancedInputUserSettings::HandleSettingsClassChangedOnLoad_Impl

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 569 · prototype

```
UE_API void UEnhancedInputUserSettings::HandleSettingsClassChangedOnLoad_Impl(UEnhancedInputUserSettings * OldSettingsObject)
```

[Разбор связанной реализации](symbols-0186.md#sym-185948)

Комментарий исходника

```
Override this function to be notified of when the user settings class has changed.

@param OldSettingsObject Pointer to the old user settings object
```

<a id="sym-186513"></a>

## UEnhancedInputUserSettings::GetSaveFilename

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 574 · prototype

```
UE_API FString UEnhancedInputUserSettings::GetSaveFilename(const ULocalPlayer * LP)
```

[Разбор связанной реализации](symbols-0186.md#sym-185949)

Комментарий исходника

```
Returns the save file name to use when saving the settings file for the given local player
```

<a id="sym-186514"></a>

## UEnhancedInputUserSettings::OnAsyncSaveComplete

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 576 · prototype

```
UE_API void UEnhancedInputUserSettings::OnAsyncSaveComplete(const FString & SlotName,const int32 UserIndex,bool bSuccess)
```

[Разбор связанной реализации](symbols-0186.md#sym-185950)

<a id="sym-186515"></a>

## UEnhancedInputUserSettings::OnKeyMappingUpdated

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 589 · prototype

```
UE_API void UEnhancedInputUserSettings::OnKeyMappingUpdated(FPlayerKeyMapping * ChangedMapping,const FMapPlayerKeyArgs & InArgs,const bool bIsBeingUnmapped)
```

[Разбор связанной реализации](symbols-0186.md#sym-185964)

Комментарий исходника

```
A virtual function that will be called whenever a player key mapping has been updated, before OnSettingsChanged is called.
This provides subclasses the opportunity to modify this key mapping before any settings screens are updated

This does nothing by default, but some subclasses may want to modify the mapping. 
Perhaps to change to a specific hardware device ID or something like that

@param ChangedMapping	The key mapping that has changed
@param InArgs			The arguments that were used to change this mapping.
@param bIsBeingUnmapped	True if this key mapping is being unmapped. False if the key mapping is just being changed
```

<a id="sym-186516"></a>

## UEnhancedInputUserSettings::OnKeyMappingRegistered

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 605 · prototype

```
UE_API void UEnhancedInputUserSettings::OnKeyMappingRegistered(FPlayerKeyMapping & RegisteredMapping,const FEnhancedActionKeyMapping & SourceMapping)
```

[Разбор связанной реализации](symbols-0186.md#sym-185987)

Комментарий исходника

```
A virtual function that will be called whenever a player key mapping is first registered. This will be called once
by UEnhancedInputUserSettings::RegisterKeyMappingsToProfile for each mapping that is created from the Input Mapping Context.

This is a good place to do any "Post Registration" setup you may want to for you key mappings such as changing the
key that is mapped based on some other settings or data outside of this system (i.e. you are upgrading to this system
and already had a key mapping system in place, you can set the key here!)

This does nothing by default.
@param RegisteredMapping		The newly registered player key mapping
@param SourceMapping			The source mapping that the registered mapping was created from.
```

<a id="sym-186517"></a>

## UEnhancedInputUserSettings::OnKeyMappingRegisteredToProfile

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 622 · prototype

```
UE_API void UEnhancedInputUserSettings::OnKeyMappingRegisteredToProfile(UEnhancedPlayerMappableKeyProfile * Profile,FPlayerKeyMapping & RegisteredMapping,const FEnhancedActionKeyMapping & SourceMapping)
```

[Разбор связанной реализации](symbols-0186.md#sym-185988)

Комментарий исходника

```
A virtual function that will be called whenever a player key mapping is first registered. This will be called once
by UEnhancedInputUserSettings::RegisterKeyMappingsToProfile for each mapping that is created from the Input Mapping Context.

This is a good place to do any "Post Registration" setup you may want to for you key mappings such as changing the
key that is mapped based on some other settings or data outside of this system (i.e. you are upgrading to this system
and already had a key mapping system in place, you can set the key here!)

This does nothing by default.

@param Profile				The key profile which this mapping was registered to
@param RegisteredMapping		The newly registered player key mapping
@param SourceMapping			The source mapping that the registered mapping was created from.
```

<a id="sym-186518"></a>

## UEnhancedInputUserSettings::GetLocalPlayer

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 626 · prototype

```
UE_API ULocalPlayer * UEnhancedInputUserSettings::GetLocalPlayer() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185955)

<a id="sym-186519"></a>

## UEnhancedInputUserSettings::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 634 · prototype

```
UEnhancedInputUserSettings::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FEnhancedInputUserSettingsChanged,UEnhancedInputUserSettings *,Settings)
```

Явное объявление · строки 634–634

```
Объявляет многоадресный делегат. Аргументы объявления — (FEnhancedInputUserSettingsChanged,UEnhancedInputUserSettings *,Settings). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-186520"></a>

## UEnhancedInputUserSettings::DECLARE_DYNAMIC_MULTICAST_DELEGATE

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 639 · prototype

```
UEnhancedInputUserSettings::DECLARE_DYNAMIC_MULTICAST_DELEGATE(FEnhancedInputUserSettingsApplied)
```

Явное объявление · строки 639–639

```
Объявляет многоадресный делегат. Аргументы объявления — (FEnhancedInputUserSettingsApplied). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:38  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void())
```

<a id="sym-186521"></a>

## UEnhancedInputUserSettings::MapPlayerKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 649 · prototype

```
UE_API void UEnhancedInputUserSettings::MapPlayerKey(const FMapPlayerKeyArgs & InArgs,FGameplayTagContainer & FailureReason)
```

[Разбор связанной реализации](symbols-0186.md#sym-185956)

Комментарий исходника

```
Sets the player mapped key on the current key profile.
```

<a id="sym-186522"></a>

## UEnhancedInputUserSettings::UnMapPlayerKey

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 655 · prototype

```
UE_API void UEnhancedInputUserSettings::UnMapPlayerKey(const FMapPlayerKeyArgs & InArgs,FGameplayTagContainer & FailureReason)
```

[Разбор связанной реализации](symbols-0186.md#sym-185959)

Комментарий исходника

```
Unmaps a single player mapping that matches the given Mapping name, slot, and hardware device.
```

<a id="sym-186523"></a>

## UEnhancedInputUserSettings::ResetAllPlayerKeysInRow

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 665 · prototype

```
UE_API void UEnhancedInputUserSettings::ResetAllPlayerKeysInRow(const FMapPlayerKeyArgs & InArgs,FGameplayTagContainer & FailureReason)
```

[Разбор связанной реализации](symbols-0186.md#sym-185961)

Комментарий исходника

```
Resets each player mapped key to it's default value from the Input Mapping Context that it was registered from.
If a key did not come from an IMC (i.e. it was added additionally by the player) then it will be reset to EKeys::Invalid.

@param InArgs				Arguments that contain the mapping name and profile ID to find the mapping to reset.
@param FailureReason		Populated with failure reasons if the operation fails.
```

<a id="sym-186524"></a>

## UEnhancedInputUserSettings::ResetKeyProfileToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 675 · prototype

```
UE_API void UEnhancedInputUserSettings::ResetKeyProfileToDefault(const FGameplayTag & ProfileId,FGameplayTagContainer & FailureReason)
```

[Разбор связанной реализации](symbols-0186.md#sym-185962)

Комментарий исходника

```
Resets the given key profile to default key mappings

@param ProfileId		The ID of the key profile to reset
@param FailureReason	Populated with failure reasons if the operation fails.
```

<a id="sym-186525"></a>

## UEnhancedInputUserSettings::ResetKeyProfileIdToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 684 · prototype

```
UE_API void UEnhancedInputUserSettings::ResetKeyProfileIdToDefault(const FString & ProfileId,FGameplayTagContainer & FailureReason)
```

[Разбор связанной реализации](symbols-0186.md#sym-185963)

Комментарий исходника

```
Resets the given key profile to default key mappings

@param ProfileId		The ID of the key profile to reset
@param FailureReason	Populated with failure reasons if the operation fails.
```

<a id="sym-186526"></a>

## UEnhancedInputUserSettings::FindMappingsInRow

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 688 · prototype

```
UE_API const TSet<FPlayerKeyMapping> & UEnhancedInputUserSettings::FindMappingsInRow(const FName MappingName) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185965)

Комментарий исходника

```
Returns a set of all player key mappings for the given mapping name.
```

<a id="sym-186527"></a>

## UEnhancedInputUserSettings::FindCurrentMappingForSlot

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 691 · prototype

```
UE_API const FPlayerKeyMapping * UEnhancedInputUserSettings::FindCurrentMappingForSlot(const FName MappingName,const EPlayerMappableKeySlot InSlot) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185966)

Комментарий исходника

```
Returns the current player key mapping for the given row name in the given slot
```

<a id="sym-186528"></a>

## UEnhancedInputUserSettings::FindInputActionForMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 694 · prototype

```
UE_API const UInputAction * UEnhancedInputUserSettings::FindInputActionForMapping(const FName MappingName) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185967)

Комментарий исходника

```
Returns the Input Action associated with the given player mapping name
```

<a id="sym-186529"></a>

## UEnhancedInputUserSettings::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 699 · prototype

```
UEnhancedInputUserSettings::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMappableKeyProfileChanged,const UEnhancedPlayerMappableKeyProfile *,NewProfile)
```

Явное объявление · строки 699–699

```
Объявляет многоадресный делегат. Аргументы объявления — (FMappableKeyProfileChanged,const UEnhancedPlayerMappableKeyProfile *,NewProfile). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-186530"></a>

## UEnhancedInputUserSettings::SetKeyProfile

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 707 · prototype

```
UE_API bool UEnhancedInputUserSettings::SetKeyProfile(const FGameplayTag & InProfileId)
```

[Разбор связанной реализации](symbols-0186.md#sym-185968)

Комментарий исходника

```
Changes the currently active key profile to the one with the given name. Returns true if the operation was successful.
```

<a id="sym-186531"></a>

## UEnhancedInputUserSettings::SetActiveKeyProfile

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 713 · prototype

```
UE_API bool UEnhancedInputUserSettings::SetActiveKeyProfile(const FString & InProfileId)
```

[Разбор связанной реализации](symbols-0186.md#sym-185969)

Комментарий исходника

```
Changes the currently active key profile to the one with the given name. Returns true if the operation was successful.
```

<a id="sym-186532"></a>

## UEnhancedInputUserSettings::SetKeyProfileToDefault

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 719 · prototype

```
UE_API bool UEnhancedInputUserSettings::SetKeyProfileToDefault()
```

[Разбор связанной реализации](symbols-0186.md#sym-185970)

Комментарий исходника

```
Changes the currently active key profile the default profile. Returns true if the operation was successful.
```

<a id="sym-186533"></a>

## UEnhancedInputUserSettings::GetCurrentKeyProfileIdentifier

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 723 · prototype

```
UE_API const FGameplayTag & UEnhancedInputUserSettings::GetCurrentKeyProfileIdentifier() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185971)

Комментарий исходника

```
Gets the currently selected key profile
```

<a id="sym-186534"></a>

## UEnhancedInputUserSettings::GetActiveKeyProfileId

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 727 · prototype

```
UE_API const FString & UEnhancedInputUserSettings::GetActiveKeyProfileId() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185972)

Комментарий исходника

```
Gets the currently selected key profile
```

<a id="sym-186535"></a>

## UEnhancedInputUserSettings::GetCurrentKeyProfile

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 731 · prototype

```
UE_API UEnhancedPlayerMappableKeyProfile * UEnhancedInputUserSettings::GetCurrentKeyProfile() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185973)

Комментарий исходника

```
Get the current key profile that the user has set
```

<a id="sym-186536"></a>

## UEnhancedInputUserSettings::GetActiveKeyProfile

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 735 · prototype

```
UE_API UEnhancedPlayerMappableKeyProfile * UEnhancedInputUserSettings::GetActiveKeyProfile() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185974)

Комментарий исходника

```
Get the currently active key profile that the user has set
```

<a id="sym-186537"></a>

## UEnhancedInputUserSettings::GetCurrentKeyProfileAs

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 739 · function

```
T * UEnhancedInputUserSettings::GetCurrentKeyProfileAs() const
```

AST · строки 739–743

```
741 Операция — static_assert(TIsDerivedFrom<T, UEnhancedPlayerMappableKeyProfile>::IsDerived, "T must be a UEnhancedPlayerMappableKeyProfile-based type!");
742 Возвращает Cast<T>(GetActiveKeyProfile())
```

<a id="sym-186538"></a>

## UEnhancedInputUserSettings::GetActiveKeyProfileAs

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 747 · function

```
T * UEnhancedInputUserSettings::GetActiveKeyProfileAs() const
```

AST · строки 747–751

```
749 Операция — static_assert(TIsDerivedFrom<T, UEnhancedPlayerMappableKeyProfile>::IsDerived, "T must be a UEnhancedPlayerMappableKeyProfile-based type!");
750 Возвращает Cast<T>(GetActiveKeyProfile())
```

<a id="sym-186539"></a>

## UEnhancedInputUserSettings::GetAllSavedKeyProfiles

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 755 · prototype

```
UE_API const TMap<FGameplayTag,TObjectPtr<UEnhancedPlayerMappableKeyProfile>> & UEnhancedInputUserSettings::GetAllSavedKeyProfiles() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185976)

Комментарий исходника

```
Returns all player saved key profiles
```

<a id="sym-186540"></a>

## UEnhancedInputUserSettings::GetAllAvailableKeyProfiles

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 758 · prototype

```
UE_API const TMap<FString,TObjectPtr<UEnhancedPlayerMappableKeyProfile>> & UEnhancedInputUserSettings::GetAllAvailableKeyProfiles() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185977)

Комментарий исходника

```
Returns all player saved key profiles
```

<a id="sym-186541"></a>

## UEnhancedInputUserSettings::IsKeyProfileAvailable

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 761 · prototype

```
UE_API bool UEnhancedInputUserSettings::IsKeyProfileAvailable(const FString & ProfileId) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185978)

Комментарий исходника

```
Returns true if the given ProfileId is currently available in the user settings.
```

<a id="sym-186542"></a>

## UEnhancedInputUserSettings::GetDefaultKeyProfile

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 767 · prototype

```
UE_API UEnhancedPlayerMappableKeyProfile * UEnhancedInputUserSettings::GetDefaultKeyProfile() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185979)

Комментарий исходника

```
Returns a pointer to the default key profile created by Enhanced Input. 
This profile has an ID of "InputUserSettings.Profiles.Default"
```

<a id="sym-186543"></a>

## UEnhancedInputUserSettings::CreateNewKeyProfile

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 773 · prototype

```
UE_API UEnhancedPlayerMappableKeyProfile * UEnhancedInputUserSettings::CreateNewKeyProfile(const FPlayerMappableKeyProfileCreationArgs & InArgs)
```

[Разбор связанной реализации](symbols-0186.md#sym-185980)

Комментарий исходника

```
Creates a new profile with this name and type.
```

<a id="sym-186544"></a>

## UEnhancedInputUserSettings::GetKeyProfileWithIdentifier

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 777 · prototype

```
UE_API UEnhancedPlayerMappableKeyProfile * UEnhancedInputUserSettings::GetKeyProfileWithIdentifier(const FGameplayTag & ProfileId) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185981)

Комментарий исходника

```
Returns the key profile with the given name if one exists. Null if one doesn't exist
```

<a id="sym-186545"></a>

## UEnhancedInputUserSettings::GetKeyProfileWithId

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 780 · prototype

```
UE_API UEnhancedPlayerMappableKeyProfile * UEnhancedInputUserSettings::GetKeyProfileWithId(const FString & ProfileId) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185982)

<a id="sym-186546"></a>

## UEnhancedInputUserSettings::GetKeyProfileWithIdentifierAs

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 785 · function

```
T * UEnhancedInputUserSettings::GetKeyProfileWithIdentifierAs(const FGameplayTag & ProfileId) const
```

AST · строки 785–789

```
787 Операция — static_assert(TIsDerivedFrom<T, UEnhancedPlayerMappableKeyProfile>::IsDerived, "T must be a UEnhancedPlayerMappableKeyProfile-based type!");
788 Возвращает Cast<T>(GetKeyProfileWithId(ProfileId.ToString()))
```

<a id="sym-186547"></a>

## UEnhancedInputUserSettings::GetKeyProfileWithIdAs

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 793 · function

```
T * UEnhancedInputUserSettings::GetKeyProfileWithIdAs(const FString & ProfileId) const
```

AST · строки 793–797

```
795 Операция — static_assert(TIsDerivedFrom<T, UEnhancedPlayerMappableKeyProfile>::IsDerived, "T must be a UEnhancedPlayerMappableKeyProfile-based type!");
796 Возвращает Cast<T>(GetKeyProfileWithId(ProfileId))
```

<a id="sym-186548"></a>

## UEnhancedInputUserSettings::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 803 · prototype

```
UEnhancedInputUserSettings::DECLARE_DYNAMIC_MULTICAST_DELEGATE_OneParam(FMappingContextRegisteredWithSettings,const UInputMappingContext *,IMC)
```

Явное объявление · строки 803–803

```
Объявляет многоадресный делегат. Аргументы объявления — (FMappingContextRegisteredWithSettings,const UInputMappingContext *,IMC). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:53  UE_PRIVATE_DECLARE_DYNAMIC_MULTICAST_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-186549"></a>

## UEnhancedInputUserSettings::RegisterInputMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 811 · prototype

```
UE_API bool UEnhancedInputUserSettings::RegisterInputMappingContext(const UInputMappingContext * IMC)
```

[Разбор связанной реализации](symbols-0186.md#sym-185984)

Комментарий исходника

```
Registers this mapping context with the user settings. This will iterate all the key mappings
in the context and create an initial Player Mappable Key for every mapping that is marked as mappable.
```

<a id="sym-186550"></a>

## UEnhancedInputUserSettings::RegisterInputMappingContexts

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 815 · prototype

```
UE_API bool UEnhancedInputUserSettings::RegisterInputMappingContexts(const TSet<UInputMappingContext * > & MappingContexts)
```

[Разбор связанной реализации](symbols-0186.md#sym-185983)

Комментарий исходника

```
Registers multiple mapping contexts with the settings
```

<a id="sym-186551"></a>

## UEnhancedInputUserSettings::UnregisterInputMappingContext

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 819 · prototype

```
UE_API bool UEnhancedInputUserSettings::UnregisterInputMappingContext(const UInputMappingContext * IMC)
```

[Разбор связанной реализации](symbols-0186.md#sym-185990)

Комментарий исходника

```
Removes this mapping context from the registered mapping contexts
```

<a id="sym-186552"></a>

## UEnhancedInputUserSettings::UnregisterInputMappingContexts

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 823 · prototype

```
UE_API bool UEnhancedInputUserSettings::UnregisterInputMappingContexts(const TSet<UInputMappingContext * > & MappingContexts)
```

[Разбор связанной реализации](symbols-0186.md#sym-185991)

Комментарий исходника

```
Removes multiple mapping contexts from the registered mapping contexts
```

<a id="sym-186553"></a>

## UEnhancedInputUserSettings::GetRegisteredInputMappingContexts

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 826 · prototype

```
UE_API const TSet<TObjectPtr<const UInputMappingContext>> & UEnhancedInputUserSettings::GetRegisteredInputMappingContexts() const
```

[Разбор связанной реализации](symbols-0186.md#sym-185992)

Комментарий исходника

```
Gets all the currently registered mapping contexts with the settings
```

<a id="sym-186554"></a>

## UEnhancedInputUserSettings::IsMappingContextRegistered

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 830 · prototype

```
UE_API bool UEnhancedInputUserSettings::IsMappingContextRegistered(const UInputMappingContext * IMC) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185993)

Комментарий исходника

```
Returns true if this mapping context is currently registered with the settings
```

<a id="sym-186555"></a>

## UEnhancedInputUserSettings::ShowDebugInfo

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 833 · prototype

```
UE_API void UEnhancedInputUserSettings::ShowDebugInfo(UCanvas * Canvas) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185994)

Комментарий исходника

```
Draw debug information on the screen for these user settings.
```

<a id="sym-186556"></a>

## UEnhancedInputUserSettings::RegisterInputMappingContextInternal

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 845 · prototype

```
bool UEnhancedInputUserSettings::RegisterInputMappingContextInternal(const UInputMappingContext * IMC)
```

[Разбор связанной реализации](symbols-0186.md#sym-185985)

Комментарий исходника

```
This will register the given IMC to the settings system. 

If an IMC specified mappings which should have different defaults based on a certain key profile ID,
then we will also create the profile here if needed.

This will do so regardless of if the IMC has been registered already.
```

<a id="sym-186557"></a>

## UEnhancedInputUserSettings::RegisterKeyMappingsToProfile

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 856 · prototype

```
UE_API bool UEnhancedInputUserSettings::RegisterKeyMappingsToProfile(UEnhancedPlayerMappableKeyProfile & Profile,const UInputMappingContext * IMC)
```

[Разбор связанной реализации](symbols-0186.md#sym-185986)

Комментарий исходника

```
This will register individual key mappings from the given Input Mapping context on the profile id.

If the mappings exist on the profile already, then they will be updated based on the latest data from the IMC
otherwise, they will be added as new FPlayerKeyMapping.

This will be called for each key profile when users initially call RegisterInputMappingContext, and on
load during Serialize to correctly populate a loaded profile with all the known registered IMC's mappings.
```

<a id="sym-186558"></a>

## UEnhancedInputUserSettings::DetermineHardwareDeviceForActionMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 859 · function

```
FHardwareDeviceIdentifier UEnhancedInputUserSettings::DetermineHardwareDeviceForActionMapping(const FEnhancedActionKeyMapping & ActionMapping) const
```

Возвращает результат DetermineHardwareDeviceForActionMapping с аргументами ActionMapping, nullptr. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 859–862

```
861 Возвращает DetermineHardwareDeviceForActionMapping(ActionMapping, nullptr)
```

<a id="sym-186559"></a>

## UEnhancedInputUserSettings::DetermineHardwareDeviceForActionMapping

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 871 · prototype

```
UE_API FHardwareDeviceIdentifier UEnhancedInputUserSettings::DetermineHardwareDeviceForActionMapping(const FEnhancedActionKeyMapping & ActionMapping,const UInputMappingContext * IMC=nullptr) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185989)

Комментарий исходника

```
Determines the hardware device that an action key mapping is associated with. By default, the hardware will be FHardwareDeviceIdentifier::Invalid.

Override this function if you wish to have Input Device Specific Player Key mappings. For example, specify hardware
devices based on some metadata on the UPlayerMappableKeySettings of the action mapping, or infer a device based
on the type of FKey it is.
```

<a id="sym-186560"></a>

## UEnhancedInputUserSettings::ShowDebugInfoInternal

Plugins/EnhancedInput/Source/EnhancedInput/Public/UserSettings/EnhancedInputUserSettings.h, строка 877 · prototype

```
UE_API void UEnhancedInputUserSettings::ShowDebugInfoInternal(UCanvas * Canvas) const
```

[Разбор связанной реализации](symbols-0186.md#sym-185995)

Комментарий исходника

```
Provides a space for subclasses to add additional debug info if desired.
By default, this will draw info about all player mapped keys.
```

<a id="sym-186561"></a>

## UE::Input::HasAnyActiveEnhancedInputNodes

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/EnhancedInputUserWidgetValidator.cpp, строка 25 · function

```
bool UE::Input::HasAnyActiveEnhancedInputNodes(const UWidgetBlueprint * WidgetBP)
```

AST · строки 25–55

```
27 Вызывает check(WidgetBP)
29 Объявляет — bool bHasAnyActiveEnhancedInputNodes = false;
31 Объявляет — TArray<UEdGraph*> Graphs;
32 Вызывает WidgetBP->GetAllGraphs(Graphs)
34 Перебор — for (const UEdGraph* Graph : Graphs)
36   Объявляет — TArray<UK2Node_EnhancedInputAction*> EventNodes;
37   Вызывает Graph->GetNodesOfClass(EventNodes)
39   Перебор — for (UK2Node_EnhancedInputAction* EventNode : EventNodes)
41     Если (EventNode && EventNode->HasAnyConnectedEventPins())
43       Записывает в bHasAnyActiveEnhancedInputNodes значение true
44       Выходит из ближайшего цикла или switch — break;
48   Если (bHasAnyActiveEnhancedInputNodes)
50     Выходит из ближайшего цикла или switch — break;
54 Возвращает bHasAnyActiveEnhancedInputNodes
```

<a id="sym-186562"></a>

## UEnhancedInputUserWidgetValidator::CanValidateAsset_Implementation

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/EnhancedInputUserWidgetValidator.cpp, строка 58 · function

```
bool UEnhancedInputUserWidgetValidator::CanValidateAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

AST · строки 58–64

```
60 Возвращает UE::Input::bShouldValidateWidgetBlueprintSettings && InAsset && InAsset->IsA<UWidgetBlueprint>()
```

<a id="sym-186563"></a>

## UEnhancedInputUserWidgetValidator::ValidateLoadedAsset_Implementation

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/EnhancedInputUserWidgetValidator.cpp, строка 66 · function

```
EDataValidationResult UEnhancedInputUserWidgetValidator::ValidateLoadedAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext)
```

AST · строки 66–71

```
68 Возвращает CombineDataValidationResults( Super::ValidateLoadedAsset_Implementation(InAssetData, InAsset, InContext), ValidateWidgetBlueprint(InAssetData, Cast<const UWidgetBlueprint>(InAsset), InContext))
```

<a id="sym-186564"></a>

## UEnhancedInputUserWidgetValidator::ValidateWidgetBlueprint

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/EnhancedInputUserWidgetValidator.cpp, строка 73 · function

```
EDataValidationResult UEnhancedInputUserWidgetValidator::ValidateWidgetBlueprint(const FAssetData & InAssetData,const UWidgetBlueprint * WidgetBP,FDataValidationContext & InContext)
```

AST · строки 73–100

```
76 Объявляет — const UUserWidget* DefaultObj = WidgetBP->GeneratedClass ? Cast<const UUserWidget>(WidgetBP->GeneratedClass->GetDefaultObject(false)) : nullptr;
77 Если (!DefaultObj)
79   Возвращает EDataValidationResult::NotValidated
83 Если (!UE::Input::HasAnyActiveEnhancedInputNodes(WidgetBP))
85   Возвращает EDataValidationResult::Valid
89 Если (DefaultObj->bAutomaticallyRegisterInputOnConstruction)
91   Возвращает EDataValidationResult::Valid
96 Объявляет — const FText CurrentError = NSLOCTEXT("EnhancedInput", "Input.Widget.Error", "'bAutomaticallyRegisterInputOnConstruction' failed to automatically update but must be true in order to use Enhanced Input in the widget");
98 Вызывает AssetMessage(InAssetData, EMessageSeverity::Error, CurrentError)
99 Возвращает EDataValidationResult::Invalid
```

<a id="sym-186565"></a>

## UEnhancedInputUserWidgetValidator::UEnhancedInputUserWidgetValidator

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/EnhancedInputUserWidgetValidator.h, строка 27 · prototype

```
UEnhancedInputUserWidgetValidator::UEnhancedInputUserWidgetValidator()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-186566"></a>

## UEnhancedInputUserWidgetValidator::CanValidateAsset_Implementation

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/EnhancedInputUserWidgetValidator.h, строка 31 · prototype

```
bool UEnhancedInputUserWidgetValidator::CanValidateAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186562)

Комментарий исходника

```
~UEditorValidatorBase interface
```

<a id="sym-186567"></a>

## UEnhancedInputUserWidgetValidator::ValidateLoadedAsset_Implementation

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/EnhancedInputUserWidgetValidator.h, строка 32 · prototype

```
EDataValidationResult UEnhancedInputUserWidgetValidator::ValidateLoadedAsset_Implementation(const FAssetData & InAssetData,UObject * InAsset,FDataValidationContext & InContext)
```

[Разбор связанной реализации](symbols-0187.md#sym-186563)

<a id="sym-186568"></a>

## UEnhancedInputUserWidgetValidator::ValidateWidgetBlueprint

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/EnhancedInputUserWidgetValidator.h, строка 36 · prototype

```
EDataValidationResult UEnhancedInputUserWidgetValidator::ValidateWidgetBlueprint(const FAssetData & InAssetData,const UWidgetBlueprint * InAsset,FDataValidationContext & InContext)
```

[Разбор связанной реализации](symbols-0187.md#sym-186564)

<a id="sym-186569"></a>

## FInputActionGraphActions::GetGraphHoverMessage

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/InputBlueprintNodesModule.cpp, строка 23 · prototype

```
FText FInputActionGraphActions::GetGraphHoverMessage(const FAssetData & AssetData,const UEdGraph * HoverGraph) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186571)

<a id="sym-186570"></a>

## FInputActionGraphActions::TryCreatingAssetNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/InputBlueprintNodesModule.cpp, строка 24 · prototype

```
bool FInputActionGraphActions::TryCreatingAssetNode(const FAssetData & AssetData,UEdGraph * ParentGraph,const FVector2D Location,EK2NewNodeFlags Options) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186572)

<a id="sym-186571"></a>

## FInputActionGraphActions::GetGraphHoverMessage

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/InputBlueprintNodesModule.cpp, строка 27 · function

```
FText FInputActionGraphActions::GetGraphHoverMessage(const FAssetData & AssetData,const UEdGraph * HoverGraph) const
```

AST · строки 27–30

```
29 Возвращает FText::Format(LOCTEXT("InputActionHoverMessage", "{0}"), FText::FromName(AssetData.AssetName))
```

<a id="sym-186572"></a>

## FInputActionGraphActions::TryCreatingAssetNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/InputBlueprintNodesModule.cpp, строка 32 · function

```
bool FInputActionGraphActions::TryCreatingAssetNode(const FAssetData & AssetData,UEdGraph * ParentGraph,const FVector2D Location,EK2NewNodeFlags Options) const
```

AST · строки 32–68

```
34 Если (AssetData.IsValid())
36   Если (const UInputAction* Action = Cast<const UInputAction>(AssetData.GetAsset()))
38     Перебор — for (const TObjectPtr<UEdGraphNode>& Node : ParentGraph->Nodes)
40       Если (const UK2Node_EnhancedInputAction* InputActionNode = Cast<UK2Node_EnhancedInputAction>(Node))
42         Если (InputActionNode->InputAction.GetFName() == AssetData.AssetName)
44           Если (const TSharedPtr<IBlueprintEditor> BlueprintEditor = FKismetEditorUtilities::GetIBlueprintEditorForObject(ParentGraph, false))
46             Вызывает BlueprintEditor.Get()->JumpToPin(InputActionNode->GetPinAt(0))
49           Возвращает false
54     Объявляет — UK2Node_EnhancedInputAction* NewNode = FEdGraphSchemaAction_K2NewNode::SpawnNode<UK2Node_EnhancedInputAction>( ParentGraph, Location, Options, [Action](UK2Node_EnhancedInputAction* NewInstance) { NewInstance->InputAction = Action; } );
64     Возвращает true
67 Возвращает false
```

<a id="sym-186573"></a>

## FInputActionGraphActions::TryCreatingAssetNode::__anonf3a151770102

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/InputBlueprintNodesModule.cpp, строка 59 · function

```
FInputActionGraphActions::TryCreatingAssetNode::__anonf3a151770102(UK2Node_EnhancedInputAction* NewInstance)
```

Лямбда AST · строки 59–61

```
58 Захват лямбды — [Action]
60 Записывает в NewInstance->InputAction значение Action
```

<a id="sym-186574"></a>

## FInputBlueprintNodesModule::StartupModule

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/InputBlueprintNodesModule.cpp, строка 75 · function

```
void FInputBlueprintNodesModule::StartupModule()
```

AST · строки 75–82

```
78 Объявляет — FBlueprintGraphModule& GraphModule = FModuleManager::LoadModuleChecked<FBlueprintGraphModule>("BlueprintGraph");
80 Вызывает GraphModule.RegisterGraphAction(UInputAction::StaticClass(), MakeUnique<FInputActionGraphActions>())
```

<a id="sym-186575"></a>

## FInputBlueprintNodesModule::Tick

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/InputBlueprintNodesModule.cpp, строка 86 · function

```
void FInputBlueprintNodesModule::Tick(float DeltaTime)
```

AST · строки 86–143

```
89 Если (UInputAction::ActionsWithModifiedValueTypes.Num() || UInputAction::ActionsWithModifiedTriggers.Num())
91   Объявляет — TSet<UBlueprint*> BPsModifiedFromValueTypeChange;
92   Объявляет — TSet<UBlueprint*> BPsModifiedFromTriggerChange;
94   Цикл — for (TObjectIterator<UK2Node_EnhancedInputAction> NodeIt; NodeIt; ++NodeIt)
96     Если (NodeIt->HasValidBlueprint() && NodeIt->GetGraph() && !FBlueprintNodeTemplateCache::IsTemplateOuter(NodeIt->GetGraph()))
98       Если (UInputAction::ActionsWithModifiedValueTypes.Contains(NodeIt->InputAction))
100         Вызывает NodeIt->ReconstructNode()
101         Вызывает BPsModifiedFromValueTypeChange.Emplace(NodeIt->GetBlueprint())
103       Если (UInputAction::ActionsWithModifiedTriggers.Contains(NodeIt->InputAction))
105         Вызывает NodeIt->ReconstructNode()
106         Вызывает BPsModifiedFromTriggerChange.Emplace(NodeIt->GetBlueprint())
110   Цикл — for (TObjectIterator<UK2Node_GetInputActionValue> NodeIt; NodeIt; ++NodeIt)
112     Если (NodeIt->HasValidBlueprint() && NodeIt->GetGraph() && !FBlueprintNodeTemplateCache::IsTemplateOuter(NodeIt->GetGraph()))
114       Если (UInputAction::ActionsWithModifiedValueTypes.Contains(NodeIt->InputAction))
116         Вызывает NodeIt->ReconstructNode()
117         Вызывает BPsModifiedFromValueTypeChange.Emplace(NodeIt->GetBlueprint())
119       Если (UInputAction::ActionsWithModifiedTriggers.Contains(NodeIt->InputAction))
121         Вызывает NodeIt->ReconstructNode()
122         Вызывает BPsModifiedFromTriggerChange.Emplace(NodeIt->GetBlueprint())
127   Если (BPsModifiedFromValueTypeChange.Num())
129     Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("ActionValueTypeChange", "Changing action value type affected {0} blueprint(s)!"), BPsModifiedFromValueTypeChange.Num()));
130     Записывает в Info.ExpireDuration значение 5.0f
131     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
133   Если (BPsModifiedFromTriggerChange.Num())
135     Объявляет — FNotificationInfo Info(FText::Format(LOCTEXT("ActionTriggerChange", "Changing action triggers affected {0} blueprint(s)!"), BPsModifiedFromTriggerChange.Num()));
136     Записывает в Info.ExpireDuration значение 5.0f
137     Вызывает FSlateNotificationManager::Get().AddNotification(Info)
140   Вызывает UInputAction::ActionsWithModifiedValueTypes.Reset()
141   Вызывает UInputAction::ActionsWithModifiedTriggers.Reset()
```

<a id="sym-186576"></a>

## FInputBlueprintNodesModule::GetStatId

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/InputBlueprintNodesModule.cpp, строка 145 · function

```
TStatId FInputBlueprintNodesModule::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FInputBlueprintNodesModule, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 145–145

```
145 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FInputBlueprintNodesModule, STATGROUP_Tickables)
```

<a id="sym-186577"></a>

## UK2Node_EnhancedInputAction::UK2Node_EnhancedInputAction

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 47 · function

```
UK2Node_EnhancedInputAction::UK2Node_EnhancedInputAction(const FObjectInitializer & ObjectInitializer)
```

AST · строки 47–50

```
48 Инициализирует — : Super(ObjectInitializer)
49 Пустое тело функции.
```

<a id="sym-186578"></a>

## ForEachEventPinName

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 52 · function

```
void ForEachEventPinName(TFunctionRef<bool (ETriggerEvent Event,FName PinName)> PinLambda)
```

AST · строки 52–65

```
54 Объявляет — UEnum* EventEnum = StaticEnum<ETriggerEvent>();
55 Цикл — for (int32 i = 0; i < EventEnum->NumEnums() - 1; ++i)
57   Если (!EventEnum->HasMetaData(TEXT("Hidden"), i))
59     Если (!PinLambda(ETriggerEvent(EventEnum->GetValueByIndex(i)), *EventEnum->GetNameStringByIndex(i)))
61       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-186579"></a>

## UInputActionEventNodeSpawner::Create

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 67 · function

```
UInputActionEventNodeSpawner * UInputActionEventNodeSpawner::Create(TSubclassOf<UEdGraphNode> const NodeClass,TObjectPtr<const UInputAction> InAction)
```

AST · строки 67–78

```
69 Вызывает check(NodeClass != nullptr)
70 Вызывает check(NodeClass->IsChildOf<UEdGraphNode>())
71 Вызывает check(InAction != nullptr)
73 Объявляет — UInputActionEventNodeSpawner* NodeSpawner = NewObject<UInputActionEventNodeSpawner>(GetTransientPackage());
74 Записывает в NodeSpawner->NodeClass значение NodeClass
75 Записывает в NodeSpawner->WeakActionPtr значение InAction
77 Возвращает NodeSpawner
```

<a id="sym-186580"></a>

## UInputActionEventNodeSpawner::Invoke

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 80 · function

```
UEdGraphNode * UInputActionEventNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

AST · строки 80–96

```
82 Вызывает check(ParentGraph != nullptr)
83 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(ParentGraph);
85 Если (!FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph))
89   Если (UK2Node* PreExistingNode = FindExistingNode(Blueprint))
91     Возвращает PreExistingNode
95 Возвращает Super::Invoke(ParentGraph, Bindings, Location)
```

<a id="sym-186581"></a>

## UInputActionEventNodeSpawner::FindExistingNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 98 · function

```
UK2Node * UInputActionEventNodeSpawner::FindExistingNode(const UBlueprint * Blueprint) const
```

AST · строки 98–120

```
102 Объявляет — TStrongObjectPtr<const UInputAction> ActionPtr = WeakActionPtr.Pin();
103 Если (!ActionPtr)
105   Возвращает nullptr
108 Объявляет — TArray<UK2Node_EnhancedInputAction*> AllInputActionNodes;
109 Вызывает FBlueprintEditorUtils::GetAllNodesOfClass<UK2Node_EnhancedInputAction>(Blueprint, AllInputActionNodes)
111 Перебор — for (UK2Node_EnhancedInputAction* Node : AllInputActionNodes)
113   Если (Node->InputAction == ActionPtr)
115     Возвращает Node
119 Возвращает nullptr
```

<a id="sym-186582"></a>

## UK2Node_EnhancedInputAction::AllocateDefaultPins

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 122 · function

```
void UK2Node_EnhancedInputAction::AllocateDefaultPins()
```

AST · строки 122–174

```
124 Вызывает PreloadObject((UObject*)InputAction)
126 Объявляет — const ETriggerEventsSupported SupportedTriggerEvents = GetDefault<UBlueprintEditorSettings>()->bEnableInputTriggerSupportWarnings && InputAction ? InputAction->GetSupportedTriggerEvents() : ETriggerEventsSupported::All;
128 Вызывает ForEachEventPinName([this, SupportedTriggerEvents](ETriggerEvent Event, FName PinName) { static const UEnum* EventEnum = StaticEnum<ETriggerEvent>(); UEdGraphPin* NewPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, PinName); // Mark all triggering exec pins as advanced view except for the triggered pin. Most of the time, triggered is what users should be using. // More advanced input set ups can use the more advanced pins when they want to! NewPin->bAdvancedView = !(GetDefault<UEnhancedInputEditorSettings>()->VisibleEventPinsByDefault & static_cast<uint8>(Event)); NewPin->PinToolTip = EventEnum->GetToolTipTextByIndex(EventEnum->GetIndexByValue(static_cast<uint8>(Event))).ToString(); // Add a special tooltip and display name for pins that are unsupported if (UE::Input::bShouldWarnOnUnsupportedInputPin && !UInputTrigger::IsSupportedTriggerEvent(SupportedTriggerEvents, Event)) { static const FText UnsuportedTooltip = LOCTEXT("UnsupportedTooltip", "\n\nThis trigger event is not supported by the action! Add a supported trigger to enable this pin."); NewPin->PinToolTip += UnsuportedTooltip.ToString(); NewPin->PinFriendlyName = FText::Format(LOCTEXT("UnsupportedPinFriendlyName", "(Unsupported) {0}"), FText::FromName(NewPin->GetFName())); } // Continue iterating return true; })
152 Вызывает HideEventPins(nullptr)
153 Объявляет — const UEdGraphSchema_K2* Schema = GetDefault<UEdGraphSchema_K2>();
155 Записывает в AdvancedPinDisplay значение ENodeAdvancedPins::Hidden
157 Объявляет — UEdGraphPin* ValuePin = CreatePin(EGPD_Output, UK2Node_GetInputActionValue::GetValueCategory(InputAction), UK2Node_GetInputActionValue::GetValueSubCategory(InputAction), UK2Node_GetInputActionValue::GetValueSubCategoryObject(InputAction), ActionValuePinName);
159 Вызывает Schema->SetPinAutogeneratedDefaultValueBasedOnType(ValuePin)
161 Записывает в CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Double, ElapsedSecondsPinName)->bAdvancedView значение true
162 Записывает в CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Double, TriggeredSecondsPinName)->bAdvancedView значение true
164 Если (InputAction)
166   Объявляет — UEdGraphPin* ActionPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Object, InputAction->GetClass(), InputActionPinName);
167   Записывает в ActionPin->DefaultObject значение const_cast<UObject*>(Cast<UObject>(InputAction))
168   Записывает в ActionPin->DefaultValue значение InputAction->GetName()
169   Записывает в ActionPin->bAdvancedView значение true
170   Вызывает Schema->ConstructBasicPinTooltip(*ActionPin, LOCTEXT("InputActionPinDescription", "The input action that caused this event to fire"), ActionPin->PinToolTip)
173 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-186583"></a>

## UK2Node_EnhancedInputAction::AllocateDefaultPins::__anon0e7b40190102

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 129 · function

```
UK2Node_EnhancedInputAction::AllocateDefaultPins::__anon0e7b40190102(ETriggerEvent Event, FName PinName)
```

Лямбда AST · строки 129–150

```
128 Захват лямбды — [this, SupportedTriggerEvents]
130 Объявляет — static const UEnum* EventEnum = StaticEnum<ETriggerEvent>();
132 Объявляет — UEdGraphPin* NewPin = CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, PinName);
136 Записывает в NewPin->bAdvancedView значение !(GetDefault<UEnhancedInputEditorSettings>()->VisibleEventPinsByDefault & static_cast<uint8>(Event))
138 Записывает в NewPin->PinToolTip значение EventEnum->GetToolTipTextByIndex(EventEnum->GetIndexByValue(static_cast<uint8>(Event))).ToString()
141 Если (UE::Input::bShouldWarnOnUnsupportedInputPin && !UInputTrigger::IsSupportedTriggerEvent(SupportedTriggerEvents, Event))
143   Объявляет — static const FText UnsuportedTooltip = LOCTEXT("UnsupportedTooltip", "\n\nThis trigger event is not supported by the action! Add a supported trigger to enable this pin.");
144   Обновляет NewPin->PinToolTip операцией += с UnsuportedTooltip.ToString()
145   Записывает в NewPin->PinFriendlyName значение FText::Format(LOCTEXT("UnsupportedPinFriendlyName", "(Unsupported) {0}"), FText::FromName(NewPin->GetFName()))
149 Возвращает true
```

<a id="sym-186584"></a>

## UK2Node_EnhancedInputAction::HideEventPins

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 176 · function

```
void UK2Node_EnhancedInputAction::HideEventPins(UEdGraphPin * RetainPin)
```

AST · строки 176–194

```
179 Объявляет — const ETriggerEventsSupported SupportedTriggerEvents = GetDefault<UBlueprintEditorSettings>()->bEnableInputTriggerSupportWarnings && InputAction ? InputAction->GetSupportedTriggerEvents() : ETriggerEventsSupported::All;
182 Вызывает ForEachEventPinName([this, SupportedTriggerEvents](ETriggerEvent Event, FName PinName) { if (UEdGraphPin* Pin = FindPin(PinName)) { const bool bIsSupported = UInputTrigger::IsSupportedTriggerEvent(SupportedTriggerEvents, Event); Pin->bAdvancedView = !(GetDefault<UEnhancedInputEditorSettings>()->VisibleEventPinsByDefault & static_cast<uint8>(Event)) || !bIsSupported; } // Continue iterating return true; })
```

<a id="sym-186585"></a>

## UK2Node_EnhancedInputAction::HideEventPins::__anon0e7b40190202

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 183 · function

```
UK2Node_EnhancedInputAction::HideEventPins::__anon0e7b40190202(ETriggerEvent Event, FName PinName)
```

Лямбда AST · строки 183–193

```
182 Захват лямбды — [this, SupportedTriggerEvents]
184 Если (UEdGraphPin* Pin = FindPin(PinName))
186   Объявляет — const bool bIsSupported = UInputTrigger::IsSupportedTriggerEvent(SupportedTriggerEvents, Event);
188   Записывает в Pin->bAdvancedView значение !(GetDefault<UEnhancedInputEditorSettings>()->VisibleEventPinsByDefault & static_cast<uint8>(Event)) || !bIsSupported
192 Возвращает true
```

<a id="sym-186586"></a>

## UK2Node_EnhancedInputAction::GetTriggerTypeFromExecPin

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 196 · function

```
const ETriggerEvent UK2Node_EnhancedInputAction::GetTriggerTypeFromExecPin(const UEdGraphPin * ExecPin) const
```

AST · строки 196–206

```
198 Объявляет — static const UEnum* EventEnum = StaticEnum<ETriggerEvent>();
200 Если (ensure(ExecPin && ExecPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec))
202   Возвращает (ETriggerEvent)(EventEnum->GetValueByName(ExecPin->PinName))
205 Возвращает ETriggerEvent::None
```

<a id="sym-186587"></a>

## UK2Node_EnhancedInputAction::PostReconstructNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 208 · function

```
void UK2Node_EnhancedInputAction::PostReconstructNode()
```

AST · строки 208–212

```
210 Вызывает Super::PostReconstructNode()
211 Вызывает HideEventPins(nullptr)
```

<a id="sym-186588"></a>

## UK2Node_EnhancedInputAction::PinConnectionListChanged

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 214 · function

```
void UK2Node_EnhancedInputAction::PinConnectionListChanged(UEdGraphPin * Pin)
```

AST · строки 214–218

```
216 Вызывает Super::PinConnectionListChanged(Pin)
217 Вызывает HideEventPins(Pin)
```

<a id="sym-186589"></a>

## UK2Node_EnhancedInputAction::IsConnectionDisallowed

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 220 · function

```
bool UK2Node_EnhancedInputAction::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

AST · строки 220–238

```
222 Если (MyPin->PinType.PinCategory == UEdGraphSchema_K2::PC_Exec && InputAction)
224   Объявляет — const ETriggerEvent Event = GetTriggerTypeFromExecPin(MyPin);
225   Объявляет — const ETriggerEventsSupported SupportedEvents = GetDefault<UBlueprintEditorSettings>()->bEnableInputTriggerSupportWarnings ? InputAction->GetSupportedTriggerEvents() : ETriggerEventsSupported::All;
227   Если (!UInputTrigger::IsSupportedTriggerEvent(SupportedEvents, Event))
229     Объявляет — FFormatNamedArguments Args;
230     Вызывает Args.Add(TEXT("ActionName"), FText::FromName(InputAction->GetFName()))
231     Вызывает Args.Add(TEXT("PinName"), FText::FromName(MyPin->PinName))
233     Записывает в OutReason значение FText::Format(LOCTEXT("UnsupportedEventType_DragTooltip", "WARNING: '{ActionName}' does not support the '{PinName}' trigger event."), Args).ToString()
237 Возвращает Super::IsConnectionDisallowed(MyPin, OtherPin, OutReason)
```

<a id="sym-186590"></a>

## UK2Node_EnhancedInputAction::GetNodeTitleColor

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 240 · function

```
FLinearColor UK2Node_EnhancedInputAction::GetNodeTitleColor() const
```

AST · строки 240–243

```
242 Возвращает GetDefault<UGraphEditorSettings>()->EventNodeTitleColor
```

<a id="sym-186591"></a>

## UK2Node_EnhancedInputAction::GetActionName

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 245 · function

```
FName UK2Node_EnhancedInputAction::GetActionName() const
```

AST · строки 245–248

```
247 Возвращает InputAction ? InputAction->GetFName() : FName()
```

<a id="sym-186592"></a>

## UK2Node_EnhancedInputAction::GetNodeTitle

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 250 · function

```
FText UK2Node_EnhancedInputAction::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 250–268

```
253 Если (TitleType == ENodeTitleType::MenuTitle)
255   Возвращает FText::FromName(GetActionName())
257 Иначе
257   Если (CachedNodeTitle.IsOutOfDate(this))
259     Объявляет — FFormatNamedArguments Args;
260     Вызывает Args.Add(TEXT("InputActionName"), FText::FromName(GetActionName()))
262     Объявляет — FText LocFormat = LOCTEXT("EnhancedInputAction_Name", "EnhancedInputAction {InputActionName}");
264     Вызывает CachedNodeTitle.SetCachedText(FText::Format(LocFormat, Args), this)
267 Возвращает CachedNodeTitle
```

<a id="sym-186593"></a>

## UK2Node_EnhancedInputAction::GetTooltipText

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 270 · function

```
FText UK2Node_EnhancedInputAction::GetTooltipText() const
```

AST · строки 270–285

```
272 Если (CachedTooltip.IsOutOfDate(this))
275   Объявляет — FString ActionPath = InputAction ? InputAction->GetFullName() : TEXT("");
276   Вызывает CachedTooltip.SetCachedText( FText::Format( LOCTEXT("EnhancedInputAction_Tooltip", "Event for when '{0}' triggers.\n\nNote: This is not guaranteed to fire every frame, only when the Action is triggered and the current Input Mode includes 'Game'.\n\n{1}\n\n{2}"), FText::FromString(ActionPath), LOCTEXT("EnhancedInputAction_Node_Tooltip_Tip", "Tip: Use the 'showdebug enhancedinput' command while playing to see debug information about Enhanced Input."), LOCTEXT("EnhancedInputAction_Node_SettingsTooltip", "You can change what execution pins are visible by default in the Enhanced Input Editor Preferences.")), this)
284 Возвращает CachedTooltip
```

<a id="sym-186594"></a>

## UK2Node_EnhancedInputAction::GetIconAndTint

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 287 · function

```
FSlateIcon UK2Node_EnhancedInputAction::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 287–291

```
289 Объявляет — static FSlateIcon Icon(FAppStyle::GetAppStyleSetName(), "GraphEditor.Event_16x");
290 Возвращает Icon
```

<a id="sym-186595"></a>

## UK2Node_EnhancedInputAction::IsCompatibleWithGraph

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 293 · function

```
bool UK2Node_EnhancedInputAction::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

AST · строки 293–309

```
296 Объявляет — EGraphType const GraphType = Graph->GetSchema()->GetGraphType(Graph);
297 Объявляет — bool bIsCompatible = (GraphType == EGraphType::GT_Ubergraph);
299 Если (bIsCompatible)
301   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(Graph);
303   Объявляет — UEdGraphSchema_K2 const* K2Schema = Cast<UEdGraphSchema_K2>(Graph->GetSchema());
304   Объявляет — bool const bIsConstructionScript = (K2Schema != nullptr) ? UEdGraphSchema_K2::IsConstructionScript(Graph) : false;
306   Записывает в bIsCompatible значение (Blueprint != nullptr) && Blueprint->SupportsInputEvents() && !bIsConstructionScript && Super::IsCompatibleWithGraph(Graph)
308 Возвращает bIsCompatible
```

<a id="sym-186596"></a>

## UK2Node_EnhancedInputAction::GetJumpTargetForDoubleClick

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 311 · function

```
UObject * UK2Node_EnhancedInputAction::GetJumpTargetForDoubleClick() const
```

AST · строки 311–314

```
313 Возвращает const_cast<UObject*>(Cast<UObject>(InputAction))
```

<a id="sym-186597"></a>

## UK2Node_EnhancedInputAction::JumpToDefinition

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 316 · function

```
void UK2Node_EnhancedInputAction::JumpToDefinition() const
```

AST · строки 316–319

```
318 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(GetJumpTargetForDoubleClick())
```

<a id="sym-186598"></a>

## UK2Node_EnhancedInputAction::ValidateNodeDuringCompilation

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 321 · function

```
void UK2Node_EnhancedInputAction::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 321–340

```
323 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
325 Если (!InputAction)
327   Вызывает MessageLog.Error(*LOCTEXT("EnhancedInputAction_ErrorFmt", "EnhancedInputActionEvent references invalid 'null' action for @@").ToString(), this)
328   Завершает вызов без значения
333 Если (InputAction->GetSupportedTriggerEvents() == ETriggerEventsSupported::None)
335   Вызывает MessageLog.Warning( *LOCTEXT("EnhancedInputAction_NoTriggersOnAction", "@@ may not be triggered. There are no triggers supported on this action! Add a trigger to this action to resolve this warning.").ToString(), this)
```

<a id="sym-186599"></a>

## UK2Node_EnhancedInputAction::ExpandNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 342 · function

```
void UK2Node_EnhancedInputAction::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 342–476

```
344 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
346 Если (!InputAction)
348   Объявляет — static const FText InvalidActionWarning = LOCTEXT("InvalidInputActionDuringExpansion", "@@ does not have a valid Input Action asset!!");
349   Вызывает CompilerContext.MessageLog.Warning(*InvalidActionWarning.ToString(), this)
350   Завершает вызов без значения
354 Операция — struct ActivePinData { ActivePinData(UEdGraphPin* InPin, ETriggerEvent InTriggerEvent) : Pin(InPin), TriggerEvent(InTriggerEvent) {} UEdGraphPin* Pin; ETriggerEvent TriggerEvent; }
361 Объявляет — const ETriggerEventsSupported SupportedTriggerEvents = GetDefault<UBlueprintEditorSettings>()->bEnableInputTriggerSupportWarnings ? InputAction->GetSupportedTriggerEvents() : ETriggerEventsSupported::All;
363 Объявляет — TArray<ActivePinData> ActivePins;
364 Вызывает ForEachActiveEventPin([this, &ActivePins, &SupportedTriggerEvents, &CompilerContext](ETriggerEvent Event, UEdGraphPin& InputActionPin) { ActivePins.Add(ActivePinData(&InputActionPin, Event)); // Check if this exec pin is supported! if (UE::Input::bShouldWarnOnUnsupportedInputPin && !UInputTrigger::IsSupportedTriggerEvent(SupportedTriggerEvents, Event)) { CompilerContext.MessageLog.Warning(*FText::Format(LOCTEXT("UnsuportedEventTypeOnAction", "'{0}'on @@ may not be executed because it is not a supported trigger on this action!"), InputActionPin.GetDisplayName()).ToString(), this); } // Continue iterating return true; })
377 Если (ActivePins.Num() == 0)
379   Завершает вызов без значения
383 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
385 Объявляет — auto CreateInputActionEvent = [this, &CompilerContext, &SourceGraph](UEdGraphPin* Pin, ETriggerEvent TriggerEvent) -> UK2Node_EnhancedInputActionEvent* { if (!InputAction) { return nullptr; } UK2Node_EnhancedInputActionEvent* InputActionEvent = CompilerContext.SpawnIntermediateNode<UK2Node_EnhancedInputActionEvent>(this, SourceGraph); InputActionEvent->CustomFunctionName = FName(*FString::Printf(TEXT("InpActEvt_%s_%s"), *GetActionName().ToString(), *InputActionEvent->GetName())); InputActionEvent->InputAction = InputAction; InputActionEvent->TriggerEvent = TriggerEvent; InputActionEvent->EventReference.SetExternalDelegateMember(FName(TEXT("EnhancedInputActionHandlerDynamicSignature__DelegateSignature"))); InputActionEvent->AllocateDefaultPins(); return InputActionEvent; };
402 Если (GetBlueprint()->IsA<UWidgetBlueprint>())
404   Вызывает CompilerContext.SetAutomaticallyRegisterInputEvents(true)
408 Объявляет — UK2Node_TemporaryVariable* ActionValueVar = CompilerContext.SpawnIntermediateNode<UK2Node_TemporaryVariable>(this, SourceGraph);
409 Записывает в ActionValueVar->VariableType.PinCategory значение UK2Node_GetInputActionValue::GetValueCategory(InputAction)
410 Записывает в ActionValueVar->VariableType.PinSubCategory значение UK2Node_GetInputActionValue::GetValueSubCategory(InputAction)
411 Записывает в ActionValueVar->VariableType.PinSubCategoryObject значение UK2Node_GetInputActionValue::GetValueSubCategoryObject(InputAction)
412 Вызывает ActionValueVar->AllocateDefaultPins()
414 Объявляет — UK2Node_TemporaryVariable* ElapsedSecondsVar = CompilerContext.SpawnIntermediateNode<UK2Node_TemporaryVariable>(this, SourceGraph);
415 Записывает в ElapsedSecondsVar->VariableType.PinCategory значение UEdGraphSchema_K2::PC_Real
416 Записывает в ElapsedSecondsVar->VariableType.PinSubCategory значение UEdGraphSchema_K2::PC_Double
417 Вызывает ElapsedSecondsVar->AllocateDefaultPins()
418 Объявляет — UK2Node_TemporaryVariable* TriggeredSecondsVar = CompilerContext.SpawnIntermediateNode<UK2Node_TemporaryVariable>(this, SourceGraph);
419 Записывает в TriggeredSecondsVar->VariableType.PinCategory значение UEdGraphSchema_K2::PC_Real
420 Записывает в TriggeredSecondsVar->VariableType.PinSubCategory значение UEdGraphSchema_K2::PC_Double
421 Вызывает TriggeredSecondsVar->AllocateDefaultPins()
423 Объявляет — UK2Node_TemporaryVariable* InputActionVar = CompilerContext.SpawnIntermediateNode<UK2Node_TemporaryVariable>(this, SourceGraph);
424 Записывает в InputActionVar->VariableType.PinCategory значение UEdGraphSchema_K2::PC_Object
425 Записывает в InputActionVar->VariableType.PinSubCategoryObject значение InputAction->GetClass()
426 Вызывает InputActionVar->AllocateDefaultPins()
428 Перебор — for (ActivePinData& PinData : ActivePins)
430   Объявляет — UEdGraphPin* EachPin = PinData.Pin;
431   Объявляет — UK2Node_EnhancedInputActionEvent* InputActionEvent = CreateInputActionEvent(EachPin, PinData.TriggerEvent);
433   Если (!InputActionEvent)
435     Переходит к следующей итерации — continue;
439   Объявляет — UK2Node_AssignmentStatement* ActionValueInitialize = CompilerContext.SpawnIntermediateNode<UK2Node_AssignmentStatement>(this, SourceGraph);
440   Вызывает ActionValueInitialize->AllocateDefaultPins()
441   Вызывает Schema->TryCreateConnection(ActionValueVar->GetVariablePin(), ActionValueInitialize->GetVariablePin())
442   Вызывает Schema->TryCreateConnection(ActionValueInitialize->GetValuePin(), InputActionEvent->FindPinChecked(ActionValuePinName))
444   Вызывает Schema->TryCreateConnection(Schema->FindExecutionPin(*InputActionEvent, EGPD_Output), ActionValueInitialize->GetExecPin())
447   Объявляет — UK2Node_AssignmentStatement* ElapsedSecondsInitialize = CompilerContext.SpawnIntermediateNode<UK2Node_AssignmentStatement>(this, SourceGraph);
448   Вызывает ElapsedSecondsInitialize->AllocateDefaultPins()
449   Вызывает Schema->TryCreateConnection(ElapsedSecondsVar->GetVariablePin(), ElapsedSecondsInitialize->GetVariablePin())
450   Вызывает Schema->TryCreateConnection(ElapsedSecondsInitialize->GetValuePin(), InputActionEvent->FindPinChecked(TEXT("ElapsedTime")))
452   Объявляет — UK2Node_AssignmentStatement* TriggeredSecondsInitialize = CompilerContext.SpawnIntermediateNode<UK2Node_AssignmentStatement>(this, SourceGraph);
453   Вызывает TriggeredSecondsInitialize->AllocateDefaultPins()
454   Вызывает Schema->TryCreateConnection(TriggeredSecondsVar->GetVariablePin(), TriggeredSecondsInitialize->GetVariablePin())
455   Вызывает Schema->TryCreateConnection(TriggeredSecondsInitialize->GetValuePin(), InputActionEvent->FindPinChecked(TEXT("TriggeredTime")))
457   Объявляет — UK2Node_AssignmentStatement* InputActionInitialize = CompilerContext.SpawnIntermediateNode<UK2Node_AssignmentStatement>(this, SourceGraph);
458   Вызывает InputActionInitialize->AllocateDefaultPins()
459   Вызывает Schema->TryCreateConnection(InputActionVar->GetVariablePin(), InputActionInitialize->GetVariablePin())
460   Вызывает Schema->TryCreateConnection(InputActionInitialize->GetValuePin(), InputActionEvent->FindPinChecked(TEXT("SourceAction")))
463   Вызывает Schema->TryCreateConnection(ActionValueInitialize->GetThenPin(), ElapsedSecondsInitialize->GetExecPin())
464   Вызывает Schema->TryCreateConnection(ElapsedSecondsInitialize->GetThenPin(), TriggeredSecondsInitialize->GetExecPin())
465   Вызывает Schema->TryCreateConnection(TriggeredSecondsInitialize->GetThenPin(), InputActionInitialize->GetExecPin())
468   Вызывает CompilerContext.MovePinLinksToIntermediate(*EachPin, *InputActionInitialize->GetThenPin())
471   Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPin(ActionValuePinName), *ActionValueVar->GetVariablePin())
472   Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPin(ElapsedSecondsPinName), *ElapsedSecondsVar->GetVariablePin())
473   Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPin(TriggeredSecondsPinName), *TriggeredSecondsVar->GetVariablePin())
474   Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPin(InputActionPinName), *InputActionVar->GetVariablePin())
```

<a id="sym-186600"></a>

## UK2Node_EnhancedInputAction::ExpandNode::ActivePinData::ActivePinData

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 356 · function

```
UK2Node_EnhancedInputAction::ExpandNode::ActivePinData::ActivePinData(UEdGraphPin * InPin,ETriggerEvent InTriggerEvent)
```

AST · строки 356–356

```
356 Инициализирует — : Pin(InPin), TriggerEvent(InTriggerEvent)
356 Пустое тело функции.
```

<a id="sym-186601"></a>

## UK2Node_EnhancedInputAction::ExpandNode::__anon0e7b40190302

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 365 · function

```
UK2Node_EnhancedInputAction::ExpandNode::__anon0e7b40190302(ETriggerEvent Event, UEdGraphPin& InputActionPin)
```

Лямбда AST · строки 365–375

```
364 Захват лямбды — [this, &ActivePins, &SupportedTriggerEvents, &CompilerContext]
366 Вызывает ActivePins.Add(ActivePinData(&InputActionPin, Event))
368 Если (UE::Input::bShouldWarnOnUnsupportedInputPin && !UInputTrigger::IsSupportedTriggerEvent(SupportedTriggerEvents, Event))
370   Вызывает CompilerContext.MessageLog.Warning(*FText::Format(LOCTEXT("UnsuportedEventTypeOnAction", "'{0}'on @@ may not be executed because it is not a supported trigger on this action!"), InputActionPin.GetDisplayName()).ToString(), this)
374 Возвращает true
```

<a id="sym-186602"></a>

## UK2Node_EnhancedInputAction::ExpandNode::__anon0e7b40190402

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 386 · function

```
UK2Node_EnhancedInputActionEvent * UK2Node_EnhancedInputAction::ExpandNode::__anon0e7b40190402(UEdGraphPin* Pin, ETriggerEvent TriggerEvent)
```

Лямбда AST · строки 386–399

```
385 Захват лямбды — [this, &CompilerContext, &SourceGraph]
387 Если (!InputAction)
389   Возвращает nullptr
392 Объявляет — UK2Node_EnhancedInputActionEvent* InputActionEvent = CompilerContext.SpawnIntermediateNode<UK2Node_EnhancedInputActionEvent>(this, SourceGraph);
393 Записывает в InputActionEvent->CustomFunctionName значение FName(*FString::Printf(TEXT("InpActEvt_%s_%s"), *GetActionName().ToString(), *InputActionEvent->GetName()))
394 Записывает в InputActionEvent->InputAction значение InputAction
395 Записывает в InputActionEvent->TriggerEvent значение TriggerEvent
396 Вызывает InputActionEvent->EventReference.SetExternalDelegateMember(FName(TEXT("EnhancedInputActionHandlerDynamicSignature__DelegateSignature")))
397 Вызывает InputActionEvent->AllocateDefaultPins()
398 Возвращает InputActionEvent
```

<a id="sym-186603"></a>

## UK2Node_EnhancedInputAction::GetMenuActions

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 478 · function

```
void UK2Node_EnhancedInputAction::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 478–527

```
480 Объявляет — auto CustomizeInputNodeLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode, TWeakObjectPtr<const UInputAction> Action) { UK2Node_EnhancedInputAction* InputNode = CastChecked<UK2Node_EnhancedInputAction>(NewNode); InputNode->InputAction = Action.Get(); };
487 Если (ActionRegistrar.IsOpenForRegistration(GetClass()))
489   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
491   Объявляет — static bool bRegisterOnce = true;
492   Если (bRegisterOnce)
494     Записывает в bRegisterOnce значение false
495     Если (AssetRegistry.IsLoadingAssets())
497       Вызывает AssetRegistry.OnFilesLoaded().AddLambda([]() { FBlueprintActionDatabase::Get().RefreshClassActions(StaticClass()); })
501   Объявляет — TArray<FAssetData> ActionAssets;
502   Вызывает AssetRegistry.GetAssetsByClass(UInputAction::StaticClass()->GetClassPathName(), ActionAssets, true)
503   Перебор — for (const FAssetData& ActionAsset : ActionAssets)
505     Если (FPackageName::GetPackageMountPoint(ActionAsset.PackageName.ToString()) != NAME_None)
507       Если (const UInputAction* Action = Cast<const UInputAction>(ActionAsset.GetAsset()))
509         Объявляет — UBlueprintNodeSpawner* NodeSpawner = UInputActionEventNodeSpawner::Create(GetClass(), Action);
510         Вызывает check(NodeSpawner != nullptr)
512         Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(CustomizeInputNodeLambda, TWeakObjectPtr<const UInputAction>(Action))
513         Вызывает ActionRegistrar.AddBlueprintAction(Action, NodeSpawner)
518 Иначе
518   Если (const UInputAction* Action = Cast<const UInputAction>(ActionRegistrar.GetActionKeyFilter()))
521     Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
522     Вызывает check(NodeSpawner != nullptr)
524     Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(CustomizeInputNodeLambda, TWeakObjectPtr<const UInputAction>(Action))
525     Вызывает ActionRegistrar.AddBlueprintAction(Action, NodeSpawner)
```

<a id="sym-186604"></a>

## UK2Node_EnhancedInputAction::GetMenuActions::__anon0e7b40190502

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 481 · function

```
UK2Node_EnhancedInputAction::GetMenuActions::__anon0e7b40190502(UEdGraphNode* NewNode, bool bIsTemplateNode, TWeakObjectPtr<const UInputAction> Action)
```

Лямбда AST · строки 481–484

```
480 Захват лямбды — []
482 Объявляет — UK2Node_EnhancedInputAction* InputNode = CastChecked<UK2Node_EnhancedInputAction>(NewNode);
483 Записывает в InputNode->InputAction значение Action.Get()
```

<a id="sym-186605"></a>

## UK2Node_EnhancedInputAction::GetMenuActions::__anon0e7b40190602

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 497 · function

```
UK2Node_EnhancedInputAction::GetMenuActions::__anon0e7b40190602()
```

Лямбда AST · строки 497–497

```
497 Захват лямбды — []
497 Вызывает FBlueprintActionDatabase::Get().RefreshClassActions(StaticClass())
```

<a id="sym-186606"></a>

## UK2Node_EnhancedInputAction::GetMenuCategory

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 529 · function

```
FText UK2Node_EnhancedInputAction::GetMenuCategory() const
```

AST · строки 529–538

```
531 Объявляет — static FNodeTextCache CachedCategory;
532 Если (CachedCategory.IsOutOfDate(this))
535   Вызывает CachedCategory.SetCachedText(FEditorCategoryUtils::BuildCategoryString(FCommonEditorCategory::Input, LOCTEXT("ActionMenuCategory", "Enhanced Action Events")), this)
537 Возвращает CachedCategory
```

<a id="sym-186607"></a>

## UK2Node_EnhancedInputAction::GetSignature

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 540 · function

```
FBlueprintNodeSignature UK2Node_EnhancedInputAction::GetSignature() const
```

AST · строки 540–546

```
542 Объявляет — FBlueprintNodeSignature NodeSignature = Super::GetSignature();
543 Вызывает NodeSignature.AddKeyValue(GetActionName().ToString())
545 Возвращает NodeSignature
```

<a id="sym-186608"></a>

## UK2Node_EnhancedInputAction::GetEventNodeAction

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 548 · function

```
TSharedPtr<FEdGraphSchemaAction> UK2Node_EnhancedInputAction::GetEventNodeAction(const FText & ActionCategory)
```

AST · строки 548–554

```
551 Объявляет — TSharedPtr<FEdGraphSchemaAction_K2InputAction> EventNodeAction = MakeShareable(new FEdGraphSchemaAction_K2InputAction(ActionCategory, GetNodeTitle(ENodeTitleType::EditableTitle), GetTooltipText(), 0));
552 Записывает в EventNodeAction->NodeTemplate значение this
553 Возвращает EventNodeAction
```

<a id="sym-186609"></a>

## UK2Node_EnhancedInputAction::HasAnyConnectedEventPins

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 556 · function

```
bool UK2Node_EnhancedInputAction::HasAnyConnectedEventPins() const
```

AST · строки 556–567

```
558 Объявляет — bool bHasAnyConnectedEventPins = false;
559 Вызывает ForEachActiveEventPin([&bHasAnyConnectedEventPins](ETriggerEvent, UEdGraphPin& Pin) { // Stop iterating on the first active pin bHasAnyConnectedEventPins = true; return false; })
566 Возвращает bHasAnyConnectedEventPins
```

<a id="sym-186610"></a>

## UK2Node_EnhancedInputAction::HasAnyConnectedEventPins::__anon0e7b40190702

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 560 · function

```
UK2Node_EnhancedInputAction::HasAnyConnectedEventPins::__anon0e7b40190702(ETriggerEvent, UEdGraphPin& Pin)
```

Лямбда AST · строки 560–564

```
559 Захват лямбды — [&bHasAnyConnectedEventPins]
562 Записывает в bHasAnyConnectedEventPins значение true
563 Возвращает false
```

<a id="sym-186611"></a>

## UK2Node_EnhancedInputAction::ForEachActiveEventPin

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 569 · function

```
void UK2Node_EnhancedInputAction::ForEachActiveEventPin(TFunctionRef<bool (ETriggerEvent,UEdGraphPin &)> Predicate) const
```

AST · строки 569–580

```
571 Вызывает ForEachEventPinName([this, Predicate](ETriggerEvent Event, FName PinName) { UEdGraphPin* InputActionPin = FindPin(PinName, EEdGraphPinDirection::EGPD_Output); if (InputActionPin && InputActionPin->LinkedTo.Num() > 0) { return Predicate(Event, *InputActionPin); } return true; })
```

<a id="sym-186612"></a>

## UK2Node_EnhancedInputAction::ForEachActiveEventPin::__anon0e7b40190802

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputAction.cpp, строка 572 · function

```
UK2Node_EnhancedInputAction::ForEachActiveEventPin::__anon0e7b40190802(ETriggerEvent Event, FName PinName)
```

Лямбда AST · строки 572–579

```
571 Захват лямбды — [this, Predicate]
573 Объявляет — UEdGraphPin* InputActionPin = FindPin(PinName, EEdGraphPinDirection::EGPD_Output);
574 Если (InputActionPin && InputActionPin->LinkedTo.Num() > 0)
576   Возвращает Predicate(Event, *InputActionPin)
578 Возвращает true
```

<a id="sym-186613"></a>

## UK2Node_EnhancedInputActionEvent::UK2Node_EnhancedInputActionEvent

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputActionEvent.cpp, строка 8 · function

```
UK2Node_EnhancedInputActionEvent::UK2Node_EnhancedInputActionEvent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–13

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в bInternalEvent значение true
12 Записывает в TriggerEvent значение ETriggerEvent::None
```

<a id="sym-186614"></a>

## UK2Node_EnhancedInputActionEvent::GetDynamicBindingClass

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputActionEvent.cpp, строка 15 · function

```
UClass * UK2Node_EnhancedInputActionEvent::GetDynamicBindingClass() const
```

Возвращает результат UEnhancedInputActionDelegateBinding::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает UEnhancedInputActionDelegateBinding::StaticClass()
```

<a id="sym-186615"></a>

## UK2Node_EnhancedInputActionEvent::RegisterDynamicBinding

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputActionEvent.cpp, строка 20 · function

```
void UK2Node_EnhancedInputActionEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

AST · строки 20–30

```
22 Объявляет — UEnhancedInputActionDelegateBinding* InputActionBindingObject = CastChecked<UEnhancedInputActionDelegateBinding>(BindingObject);
24 Объявляет — FBlueprintEnhancedInputActionBinding Binding;
25 Записывает в Binding.InputAction значение InputAction
26 Записывает в Binding.TriggerEvent значение TriggerEvent
27 Записывает в Binding.FunctionNameToBind значение CustomFunctionName
29 Вызывает InputActionBindingObject->InputActionDelegateBindings.Add(Binding)
```

<a id="sym-186616"></a>

## UK2Node_EnhancedInputActionEvent::GetDynamicBindingClass

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputActionEvent.h, строка 27 · prototype

```
UE_API UClass * UK2Node_EnhancedInputActionEvent::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186614)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-186617"></a>

## UK2Node_EnhancedInputActionEvent::RegisterDynamicBinding

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_EnhancedInputActionEvent.h, строка 28 · prototype

```
UE_API void UK2Node_EnhancedInputActionEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186615)

<a id="sym-186618"></a>

## UK2Node_GetInputActionValue::UK2Node_GetInputActionValue

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 23 · function

```
UK2Node_GetInputActionValue::UK2Node_GetInputActionValue(const FObjectInitializer & ObjectInitializer)
```

AST · строки 23–26

```
24 Инициализирует — : Super(ObjectInitializer)
25 Пустое тело функции.
```

<a id="sym-186619"></a>

## FValueTypeData::FValueTypeData

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 31 · function

```
FValueTypeData::FValueTypeData(FName InCategory,FName InSubCategory=NAME_None,UScriptStruct * InSubCategoryObject=nullptr)
```

AST · строки 31–36

```
32 Инициализирует — : Category(InCategory) , SubCategory(InSubCategory) , SubCategoryObject(InSubCategoryObject)
35 Пустое тело функции.
```

<a id="sym-186620"></a>

## GetValueLookups

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 43 · function

```
const TMap<EInputActionValueType,FValueTypeData> & GetValueLookups()
```

Границы Ctags · строки 43–53

```
45 Объявляет — static const TMap<EInputActionValueType, FValueTypeData> ValueLookups = { { EInputActionValueType::Boolean, FValueTypeData(UEdGraphSchema_K2::PC_Boolean) }, { EInputActionValueType::Axis1D, FValueTypeData(UEdGraphSchema_K2::PC_Real, UEdGraphSchema_K2::PC_Double) }, { EInputActionValueType::Axis2D, FValueTypeData(UEdGraphSchema_K2::PC_Struct, NAME_None, TBaseStructure<FVector2D>::Get()) }, { EInputActionValueType::Axis3D, FValueTypeData(UEdGraphSchema_K2::PC_Struct, NAME_None, TBaseStructure<FVector>::Get()) }, };
52 Возвращает ValueLookups
```

<a id="sym-186621"></a>

## UK2Node_GetInputActionValue::GetValueCategory

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 55 · function

```
FName UK2Node_GetInputActionValue::GetValueCategory(const UInputAction * InputAction)
```

AST · строки 55–59

```
57 Объявляет — EInputActionValueType Type = InputAction ? InputAction->ValueType : EInputActionValueType::Boolean;
58 Возвращает GetValueLookups()[Type].Category
```

<a id="sym-186622"></a>

## UK2Node_GetInputActionValue::GetValueSubCategory

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 61 · function

```
FName UK2Node_GetInputActionValue::GetValueSubCategory(const UInputAction * InputAction)
```

AST · строки 61–65

```
63 Объявляет — EInputActionValueType Type = InputAction ? InputAction->ValueType : EInputActionValueType::Boolean;
64 Возвращает GetValueLookups()[Type].SubCategory
```

<a id="sym-186623"></a>

## UK2Node_GetInputActionValue::GetValueSubCategoryObject

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 67 · function

```
UScriptStruct * UK2Node_GetInputActionValue::GetValueSubCategoryObject(const UInputAction * InputAction)
```

AST · строки 67–71

```
69 Объявляет — EInputActionValueType Type = InputAction ? InputAction->ValueType : EInputActionValueType::Boolean;
70 Возвращает GetValueLookups()[Type].SubCategoryObject
```

<a id="sym-186624"></a>

## UK2Node_GetInputActionValue::AllocateDefaultPins

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 73 · function

```
void UK2Node_GetInputActionValue::AllocateDefaultPins()
```

AST · строки 73–90

```
75 Вызывает PreloadObject((UObject*)InputAction)
77 Вызывает Super::AllocateDefaultPins()
80 Объявляет — FName SubCategory = UK2Node_GetInputActionValue::GetValueSubCategory(InputAction);
82 Если (SubCategory != NAME_None)
84   Вызывает CreatePin(EGPD_Output, UK2Node_GetInputActionValue::GetValueCategory(InputAction), SubCategory, UEdGraphSchema_K2::PN_ReturnValue)
86 Иначе
88   Вызывает CreatePin(EGPD_Output, UK2Node_GetInputActionValue::GetValueCategory(InputAction), UK2Node_GetInputActionValue::GetValueSubCategoryObject(InputAction), UEdGraphSchema_K2::PN_ReturnValue)
```

<a id="sym-186625"></a>

## UK2Node_GetInputActionValue::Initialize

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 92 · function

```
void UK2Node_GetInputActionValue::Initialize(const UInputAction * Action)
```

Выполняет присваивание InputAction из Action. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–95

```
94 Записывает в InputAction значение Action
```

<a id="sym-186626"></a>

## UK2Node_GetInputActionValue::GetActionName

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 97 · function

```
FName UK2Node_GetInputActionValue::GetActionName() const
```

AST · строки 97–100

```
99 Возвращает InputAction ? InputAction->GetFName() : FName()
```

<a id="sym-186627"></a>

## UK2Node_GetInputActionValue::GetNodeTitle

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 102 · function

```
FText UK2Node_GetInputActionValue::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 102–119

```
104 Если (TitleType == ENodeTitleType::MenuTitle)
106   Возвращает FText::FromName(GetActionName())
108 Иначе
108   Если (CachedNodeTitle.IsOutOfDate(this))
110     Объявляет — FFormatNamedArguments Args;
111     Вызывает Args.Add(TEXT("InputActionName"), FText::FromName(GetActionName()))
113     Объявляет — FText LocFormat = LOCTEXT("GetInputAction_Name", "Get {InputActionName}");
115     Вызывает CachedNodeTitle.SetCachedText(FText::Format(LocFormat, Args), this)
118 Возвращает CachedNodeTitle
```

<a id="sym-186628"></a>

## UK2Node_GetInputActionValue::ExpandNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 121 · function

```
void UK2Node_GetInputActionValue::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 121–149

```
123 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
125 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
127 Объявляет — UEdGraphPin* ReturnValue = FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue);
128 Если (ReturnValue->LinkedTo.Num() == 0)
130   Завершает вызов без значения
134 Объявляет — UK2Node_InputActionValueAccessor* AccessorNode = CompilerContext.SpawnIntermediateNode<UK2Node_InputActionValueAccessor>(this, SourceGraph);
135 Вызывает AccessorNode->Initialize(InputAction)
136 Вызывает AccessorNode->AllocateDefaultPins()
139 Объявляет — UK2Node_Self* SelfNode = CompilerContext.SpawnIntermediateNode<UK2Node_Self>(this, SourceGraph);
140 Вызывает SelfNode->AllocateDefaultPins()
141 Вызывает Schema->TryCreateConnection(SelfNode->FindPinChecked(UEdGraphSchema_K2::PN_Self), AccessorNode->FindPinChecked(TEXT("Actor")))
144 Объявляет — TArray<UEdGraphPin*> LinkedTo(ReturnValue->LinkedTo);
145 Перебор — for (UEdGraphPin* EachLink : LinkedTo)
147   Вызывает Schema->TryCreateConnection(AccessorNode->FindPinChecked(UEdGraphSchema_K2::PN_ReturnValue), EachLink)
```

<a id="sym-186629"></a>

## UK2Node_GetInputActionValue::GetTooltipText

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 151 · function

```
FText UK2Node_GetInputActionValue::GetTooltipText() const
```

AST · строки 151–162

```
153 Если (CachedTooltip.IsOutOfDate(this))
156   Объявляет — FString ActionPath = InputAction ? InputAction->GetFullName() : TEXT("");
157   Вызывает CachedTooltip.SetCachedText( FText::Format(LOCTEXT("GetInputAction_Tooltip", "Returns the current value of {0}.  If input is disabled for the actor the value will be 0. \n\nNote: If the value is being altered by an Input Trigger or Input Modifier (such as a Released trigger) then the value may be 0."), FText::FromString(ActionPath)), this)
161 Возвращает CachedTooltip
```

<a id="sym-186630"></a>

## UK2Node_GetInputActionValue::IsCompatibleWithGraph

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 164 · function

```
bool UK2Node_GetInputActionValue::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

AST · строки 164–172

```
166 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(Graph);
168 Объявляет — UEdGraphSchema_K2 const* K2Schema = Cast<UEdGraphSchema_K2>(Graph->GetSchema());
169 Объявляет — bool const bIsConstructionScript = (K2Schema != nullptr) ? K2Schema->IsConstructionScript(Graph) : false;
171 Возвращает (Blueprint != nullptr) && Blueprint->SupportsInputEvents() && !bIsConstructionScript && Super::IsCompatibleWithGraph(Graph)
```

<a id="sym-186631"></a>

## UK2Node_GetInputActionValue::GetJumpTargetForDoubleClick

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 174 · function

```
UObject * UK2Node_GetInputActionValue::GetJumpTargetForDoubleClick() const
```

AST · строки 174–177

```
176 Возвращает const_cast<UObject*>(Cast<UObject>(InputAction))
```

<a id="sym-186632"></a>

## UK2Node_GetInputActionValue::JumpToDefinition

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 179 · function

```
void UK2Node_GetInputActionValue::JumpToDefinition() const
```

AST · строки 179–182

```
181 Вызывает GEditor->GetEditorSubsystem<UAssetEditorSubsystem>()->OpenEditorForAsset(GetJumpTargetForDoubleClick())
```

<a id="sym-186633"></a>

## UK2Node_GetInputActionValue::ValidateNodeDuringCompilation

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 184 · function

```
void UK2Node_GetInputActionValue::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 184–192

```
186 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
188 Если (!InputAction)
190   Вызывает MessageLog.Error(*LOCTEXT("EnhancedInputAction_ErrorFmt", "EnhancedInputActionEvent references invalid 'null' action for @@").ToString(), this)
```

<a id="sym-186634"></a>

## UK2Node_GetInputActionValue::GetMenuActions

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 194 · function

```
void UK2Node_GetInputActionValue::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 194–243

```
196 Объявляет — auto CustomizeInputNodeLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode, TWeakObjectPtr<const UInputAction> Action) { UK2Node_GetInputActionValue* InputNode = CastChecked<UK2Node_GetInputActionValue>(NewNode); InputNode->Initialize(Action.Get()); };
203 Если (ActionRegistrar.IsOpenForRegistration(GetClass()))
205   Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry").Get();
207   Объявляет — static bool bRegisterOnce = true;
208   Если (bRegisterOnce)
210     Записывает в bRegisterOnce значение false
211     Если (AssetRegistry.IsLoadingAssets())
213       Вызывает AssetRegistry.OnFilesLoaded().AddLambda([]() { FBlueprintActionDatabase::Get().RefreshClassActions(StaticClass()); })
217   Объявляет — TArray<FAssetData> ActionAssets;
218   Вызывает AssetRegistry.GetAssetsByClass(UInputAction::StaticClass()->GetClassPathName(), ActionAssets)
219   Перебор — for (const FAssetData& ActionAsset : ActionAssets)
221     Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
222     Вызывает check(NodeSpawner != nullptr)
224     Если (FPackageName::GetPackageMountPoint(ActionAsset.PackageName.ToString()) != NAME_None)
226       Если (const UInputAction* Action = Cast<const UInputAction>(ActionAsset.GetAsset()))
228         Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(CustomizeInputNodeLambda, TWeakObjectPtr<const UInputAction>(Action))
229         Вызывает ActionRegistrar.AddBlueprintAction(Action, NodeSpawner)
234 Иначе
234   Если (const UInputAction* Action = Cast<const UInputAction>(ActionRegistrar.GetActionKeyFilter()))
237     Объявляет — UBlueprintNodeSpawner* NodeSpawner = UBlueprintNodeSpawner::Create(GetClass());
238     Вызывает check(NodeSpawner != nullptr)
240     Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(CustomizeInputNodeLambda, TWeakObjectPtr<const UInputAction>(Action))
241     Вызывает ActionRegistrar.AddBlueprintAction(Action, NodeSpawner)
```

<a id="sym-186635"></a>

## UK2Node_GetInputActionValue::GetMenuActions::__anon300f96800102

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 197 · function

```
UK2Node_GetInputActionValue::GetMenuActions::__anon300f96800102(UEdGraphNode* NewNode, bool bIsTemplateNode, TWeakObjectPtr<const UInputAction> Action)
```

Лямбда AST · строки 197–200

```
196 Захват лямбды — []
198 Объявляет — UK2Node_GetInputActionValue* InputNode = CastChecked<UK2Node_GetInputActionValue>(NewNode);
199 Вызывает InputNode->Initialize(Action.Get())
```

<a id="sym-186636"></a>

## UK2Node_GetInputActionValue::GetMenuActions::__anon300f96800202

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 213 · function

```
UK2Node_GetInputActionValue::GetMenuActions::__anon300f96800202()
```

Лямбда AST · строки 213–213

```
213 Захват лямбды — []
213 Вызывает FBlueprintActionDatabase::Get().RefreshClassActions(StaticClass())
```

<a id="sym-186637"></a>

## UK2Node_GetInputActionValue::GetMenuCategory

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 245 · function

```
FText UK2Node_GetInputActionValue::GetMenuCategory() const
```

AST · строки 245–254

```
247 Объявляет — static FNodeTextCache CachedCategory;
248 Если (CachedCategory.IsOutOfDate(this))
251   Вызывает CachedCategory.SetCachedText(FEditorCategoryUtils::BuildCategoryString(FCommonEditorCategory::Input, LOCTEXT("ActionMenuCategory", "Enhanced Action Values")), this)
253 Возвращает CachedCategory
```

<a id="sym-186638"></a>

## UK2Node_GetInputActionValue::GetSignature

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_GetInputActionValue.cpp, строка 256 · function

```
FBlueprintNodeSignature UK2Node_GetInputActionValue::GetSignature() const
```

AST · строки 256–262

```
258 Объявляет — FBlueprintNodeSignature NodeSignature = Super::GetSignature();
259 Вызывает NodeSignature.AddKeyValue(GetActionName().ToString())
261 Возвращает NodeSignature
```

<a id="sym-186639"></a>

## UK2Node_InputActionValueAccessor::UK2Node_InputActionValueAccessor

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputActionValueAccessor.cpp, строка 11 · function

```
UK2Node_InputActionValueAccessor::UK2Node_InputActionValueAccessor(const FObjectInitializer & ObjectInitializer)
```

AST · строки 11–14

```
12 Инициализирует — : Super(ObjectInitializer)
13 Пустое тело функции.
```

<a id="sym-186640"></a>

## UK2Node_InputActionValueAccessor::Initialize

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputActionValueAccessor.cpp, строка 16 · function

```
void UK2Node_InputActionValueAccessor::Initialize(const UInputAction * Action)
```

AST · строки 16–20

```
18 Записывает в InputAction значение Action
19 Вызывает SetFromFunction(UEnhancedInputLibrary::StaticClass()->FindFunctionByName(GET_FUNCTION_NAME_CHECKED(UEnhancedInputLibrary, GetBoundActionValue)))
```

<a id="sym-186641"></a>

## UK2Node_InputActionValueAccessor::AllocateDefaultPins

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputActionValueAccessor.cpp, строка 22 · function

```
void UK2Node_InputActionValueAccessor::AllocateDefaultPins()
```

AST · строки 22–28

```
24 Вызывает Super::AllocateDefaultPins()
26 Объявляет — UEdGraphPin* InputActionPin = FindPinChecked(TEXT("Action"));
27 Записывает в InputActionPin->DefaultObject значение const_cast<UInputAction*>(ToRawPtr(InputAction))
```

<a id="sym-186642"></a>

## UK2Node_InputActionValueAccessor::GetDynamicBindingClass

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputActionValueAccessor.cpp, строка 30 · function

```
UClass * UK2Node_InputActionValueAccessor::GetDynamicBindingClass() const
```

Возвращает результат UEnhancedInputActionValueBinding::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–33

```
32 Возвращает UEnhancedInputActionValueBinding::StaticClass()
```

<a id="sym-186643"></a>

## UK2Node_InputActionValueAccessor::RegisterDynamicBinding

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputActionValueAccessor.cpp, строка 35 · function

```
void UK2Node_InputActionValueAccessor::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

AST · строки 35–44

```
37 Объявляет — UEnhancedInputActionValueBinding* InputActionBindingObject = CastChecked<UEnhancedInputActionValueBinding>(BindingObject);
39 Объявляет — FBlueprintEnhancedInputActionBinding Binding;
40 Записывает в Binding.InputAction значение InputAction
41 Записывает в Binding.FunctionNameToBind значение GET_FUNCTION_NAME_CHECKED(UEnhancedInputLibrary, GetBoundActionValue)
43 Вызывает InputActionBindingObject->InputActionValueBindings.Add(Binding)
```

<a id="sym-186644"></a>

## UK2Node_InputActionValueAccessor::AllocateDefaultPins

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputActionValueAccessor.h, строка 19 · prototype

```
UE_API void UK2Node_InputActionValueAccessor::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0187.md#sym-186641)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-186645"></a>

## UK2Node_InputActionValueAccessor::GetDynamicBindingClass

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputActionValueAccessor.h, строка 23 · prototype

```
UE_API UClass * UK2Node_InputActionValueAccessor::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186642)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-186646"></a>

## UK2Node_InputActionValueAccessor::RegisterDynamicBinding

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputActionValueAccessor.h, строка 24 · prototype

```
UE_API void UK2Node_InputActionValueAccessor::RegisterDynamicBinding(class UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186643)

<a id="sym-186647"></a>

## UK2Node_InputActionValueAccessor::IsNodePure

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputActionValueAccessor.h, строка 25 · function

```
bool UK2Node_InputActionValueAccessor::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 25–25

```
25 Возвращает true
```

<a id="sym-186648"></a>

## UK2Node_InputActionValueAccessor::Initialize

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputActionValueAccessor.h, строка 28 · prototype

```
UE_API void UK2Node_InputActionValueAccessor::Initialize(const UInputAction * Action)
```

[Разбор связанной реализации](symbols-0187.md#sym-186640)

<a id="sym-186649"></a>

## UK2Node_InputActionValueAccessor::CanToggleNodePurity

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputActionValueAccessor.h, строка 32 · function

```
bool UK2Node_InputActionValueAccessor::CanToggleNodePurity() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 32–32

```
32 Возвращает false
```

<a id="sym-186650"></a>

## UK2Node_InputDebugKey::UK2Node_InputDebugKey

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 27 · function

```
UK2Node_InputDebugKey::UK2Node_InputDebugKey(const FObjectInitializer & ObjectInitializer)
```

AST · строки 27–43

```
28 Инициализирует — : Super(ObjectInitializer)
30 Ветка препроцессора — #if PLATFORM_MAC && WITH_EDITOR
31   Если (IsTemplate())
33     Объявляет — FProperty* ControlProp = GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UK2Node_InputDebugKey, bControl));
34     Объявляет — FProperty* CommandProp = GetClass()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(UK2Node_InputDebugKey, bCommand));
36     Вызывает ControlProp->SetMetaData(TEXT("DisplayName"), TEXT("Command"))
37     Вызывает CommandProp->SetMetaData(TEXT("DisplayName"), TEXT("Control"))
42 Вызывает SetEnabledState(ENodeEnabledState::DevelopmentOnly, false)
```

<a id="sym-186651"></a>

## UInputDebugKeyEventNodeSpawner::Create

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 45 · function

```
UInputDebugKeyEventNodeSpawner * UInputDebugKeyEventNodeSpawner::Create(TSubclassOf<UEdGraphNode> const NodeClass,const FKey & InDebugKey)
```

AST · строки 45–55

```
47 Вызывает check(NodeClass != nullptr)
48 Вызывает check(NodeClass->IsChildOf<UEdGraphNode>())
50 Объявляет — UInputDebugKeyEventNodeSpawner* NodeSpawner = NewObject<UInputDebugKeyEventNodeSpawner>(GetTransientPackage());
51 Записывает в NodeSpawner->NodeClass значение NodeClass
52 Записывает в NodeSpawner->DebugKey значение InDebugKey
54 Возвращает NodeSpawner
```

<a id="sym-186652"></a>

## UInputDebugKeyEventNodeSpawner::Invoke

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 57 · function

```
UEdGraphNode * UInputDebugKeyEventNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

AST · строки 57–73

```
59 Вызывает check(ParentGraph != nullptr)
60 Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraphChecked(ParentGraph);
62 Если (!FBlueprintNodeTemplateCache::IsTemplateOuter(ParentGraph))
66   Если (UK2Node* PreExistingNode = FindExistingNode(Blueprint))
68     Возвращает PreExistingNode
72 Возвращает Super::Invoke(ParentGraph, Bindings, Location)
```

<a id="sym-186653"></a>

## UInputDebugKeyEventNodeSpawner::FindExistingNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 75 · function

```
UK2Node * UInputDebugKeyEventNodeSpawner::FindExistingNode(const UBlueprint * Blueprint) const
```

AST · строки 75–89

```
77 Объявляет — TArray<UK2Node_InputDebugKey*> AllDebugKeyNodes;
78 Вызывает FBlueprintEditorUtils::GetAllNodesOfClass<UK2Node_InputDebugKey>(Blueprint, AllDebugKeyNodes)
80 Перебор — for (UK2Node_InputDebugKey* Node : AllDebugKeyNodes)
82   Если (Node->InputKey == DebugKey)
84     Возвращает Node
88 Возвращает nullptr
```

<a id="sym-186654"></a>

## UK2Node_InputDebugKey::PostEditChangeProperty

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 91 · function

```
void UK2Node_InputDebugKey::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

AST · строки 91–97

```
93 Вызывает Super::PostEditChangeProperty(PropertyChangedEvent)
95 Вызывает CachedNodeTitle.Clear()
96 Вызывает CachedTooltip.Clear()
```

<a id="sym-186655"></a>

## UK2Node_InputDebugKey::AllocateDefaultPins

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 99 · function

```
void UK2Node_InputDebugKey::AllocateDefaultPins()
```

AST · строки 99–107

```
101 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, TEXT("Pressed"))
102 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Exec, TEXT("Released"))
103 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, FKey::StaticStruct(), TEXT("Key"))
104 Вызывает CreatePin(EGPD_Output, UEdGraphSchema_K2::PC_Struct, FInputActionValue::StaticStruct(), ActionPinName)
106 Вызывает Super::AllocateDefaultPins()
```

<a id="sym-186656"></a>

## UK2Node_InputDebugKey::GetNodeTitleColor

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 109 · function

```
FLinearColor UK2Node_InputDebugKey::GetNodeTitleColor() const
```

AST · строки 109–112

```
111 Возвращает GetDefault<UGraphEditorSettings>()->EventNodeTitleColor
```

<a id="sym-186657"></a>

## UK2Node_InputDebugKey::GetModifierName

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 114 · function

```
FName UK2Node_InputDebugKey::GetModifierName() const
```

AST · строки 114–132

```
116 Объявляет — FString ModName;
118 Объявляет — auto AddMod = [&ModName](bool bHasModifier, FString Name) { if (bHasModifier) { ModName += Name + (ModName.Len() ? TEXT("+") : TEXT("")); } };
126 Вызывает AddMod(bControl, TEXT("Ctrl"))
127 Вызывает AddMod(bCommand, TEXT("Cmd"))
128 Вызывает AddMod(bAlt, TEXT("Alt"))
129 Вызывает AddMod(bShift, TEXT("Shift"))
131 Возвращает FName(*ModName)
```

<a id="sym-186658"></a>

## UK2Node_InputDebugKey::GetModifierName::__anond75bceb50102

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 119 · function

```
UK2Node_InputDebugKey::GetModifierName::__anond75bceb50102(bool bHasModifier, FString Name)
```

Лямбда AST · строки 119–124

```
118 Захват лямбды — [&ModName]
120 Если (bHasModifier)
122   Обновляет ModName операцией += с Name + (ModName.Len() ? TEXT("+") : TEXT(""))
```

<a id="sym-186659"></a>

## UK2Node_InputDebugKey::GetModifierText

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 134 · function

```
FText UK2Node_InputDebugKey::GetModifierText() const
```

AST · строки 134–176

```
136 Ветка препроцессора — #if PLATFORM_MAC
137   Объявляет — const FText CommandText = LOCTEXT("KeyName_Control", "Ctrl");
138   Объявляет — const FText ControlText = LOCTEXT("KeyName_Command", "Cmd");
139   Ветка препроцессора — #else
140     Объявляет — const FText ControlText = LOCTEXT("KeyName_Control", "Ctrl");
141     Объявляет — const FText CommandText = LOCTEXT("KeyName_Command", "Cmd");
143 Объявляет — const FText AltText = LOCTEXT("KeyName_Alt", "Alt");
144 Объявляет — const FText ShiftText = LOCTEXT("KeyName_Shift", "Shift");
146 Объявляет — const FText AppenderText = LOCTEXT("ModAppender", "+");
148 Объявляет — FFormatNamedArguments Args;
149 Объявляет — int32 ModCount = 0;
151 Объявляет — auto AddMod = [&Args, &ModCount](bool bHasModifier, const FText Text) { if (bHasModifier) { Args.Add(FString::Printf(TEXT("Mod%d"), ++ModCount), Text); } };
158 Вызывает AddMod(bControl, ControlText)
159 Вызывает AddMod(bCommand, CommandText)
160 Вызывает AddMod(bAlt, AltText)
161 Вызывает AddMod(bShift, ShiftText)
163 Цикл — for (int32 i = 1; i <= 4; ++i)
165   Если (i > ModCount)
167     Вызывает Args.Add(FString::Printf(TEXT("Mod%d"), i), FText::GetEmpty())
170   Вызывает Args.Add(FString::Printf(TEXT("Appender%d"), i), (i < ModCount ? AppenderText : FText::GetEmpty()))
173 Вызывает Args.Add(TEXT("Key"), GetKeyText())
175 Возвращает FText::Format(LOCTEXT("NodeTitle", "{Mod1}{Appender1}{Mod2}{Appender2}{Mod3}{Appender3}{Mod4}"), Args)
```

<a id="sym-186660"></a>

## UK2Node_InputDebugKey::GetModifierText::__anond75bceb50202

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 151 · function

```
UK2Node_InputDebugKey::GetModifierText::__anond75bceb50202(bool bHasModifier, const FText Text)
```

Лямбда AST · строки 151–156

```
151 Захват лямбды — [&Args, &ModCount]
152 Если (bHasModifier)
154   Вызывает Args.Add(FString::Printf(TEXT("Mod%d"), ++ModCount), Text)
```

<a id="sym-186661"></a>

## UK2Node_InputDebugKey::GetKeyText

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 178 · function

```
FText UK2Node_InputDebugKey::GetKeyText() const
```

Возвращает результат InputKey.GetDisplayName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–181

```
180 Возвращает InputKey.GetDisplayName()
```

<a id="sym-186662"></a>

## UK2Node_InputDebugKey::GetNodeTitle

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 183 · function

```
FText UK2Node_InputDebugKey::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

AST · строки 183–202

```
185 Если (CachedNodeTitle.IsOutOfDate(this))
187   Объявляет — FFormatNamedArguments Args;
188   Вызывает Args.Add(TEXT("ModifierKey"), GetModifierText())
189   Вызывает Args.Add(TEXT("Key"), GetKeyText())
191   Если (bControl || bAlt || bShift || bCommand)
194     Вызывает CachedNodeTitle.SetCachedText(FText::Format(LOCTEXT("InputDebugKey_Name_WithModifiers", "Debug Key {ModifierKey} {Key}"), Args), this)
196   Иначе
198     Вызывает CachedNodeTitle.SetCachedText(FText::Format(LOCTEXT("InputDebugKey_Name_NoModifiers", "Debug Key {Key}"), Args), this)
201 Возвращает CachedNodeTitle
```

<a id="sym-186663"></a>

## UK2Node_InputDebugKey::GetTooltipText

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 204 · function

```
FText UK2Node_InputDebugKey::GetTooltipText() const
```

AST · строки 204–222

```
206 Если (CachedTooltip.IsOutOfDate(this))
208   Объявляет — FText ModifierText = GetModifierText();
209   Объявляет — FText KeyText = GetKeyText();
212   Если (!ModifierText.IsEmpty())
214     Вызывает CachedTooltip.SetCachedText(FText::Format(LOCTEXT("InputDebugKey_Tooltip_Modifiers", "Events for when the {0} key is pressed or released while {1} is also held."), KeyText, ModifierText), this)
216   Иначе
218     Вызывает CachedTooltip.SetCachedText(FText::Format(LOCTEXT("InputDebugKey_Tooltip", "Events for when the {0} key is pressed or released."), KeyText), this)
221 Возвращает CachedTooltip
```

<a id="sym-186664"></a>

## UK2Node_InputDebugKey::GetIconAndTint

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 224 · function

```
FSlateIcon UK2Node_InputDebugKey::GetIconAndTint(FLinearColor & OutColor) const
```

AST · строки 224–227

```
226 Возвращает FSlateIcon(FAppStyle::GetAppStyleSetName(), EKeys::GetMenuCategoryPaletteIcon(InputKey.GetMenuCategory()))
```

<a id="sym-186665"></a>

## UK2Node_InputDebugKey::IsCompatibleWithGraph

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 229 · function

```
bool UK2Node_InputDebugKey::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

AST · строки 229–245

```
232 Объявляет — EGraphType const GraphType = Graph->GetSchema()->GetGraphType(Graph);
233 Объявляет — bool bIsCompatible = (GraphType == EGraphType::GT_Ubergraph);
235 Если (bIsCompatible)
237   Объявляет — UBlueprint* Blueprint = FBlueprintEditorUtils::FindBlueprintForGraph(Graph);
239   Объявляет — UEdGraphSchema_K2 const* K2Schema = Cast<UEdGraphSchema_K2>(Graph->GetSchema());
240   Объявляет — bool const bIsConstructionScript = (K2Schema != nullptr) ? UEdGraphSchema_K2::IsConstructionScript(Graph) : false;
242   Записывает в bIsCompatible значение (Blueprint != nullptr) && Blueprint->SupportsInputEvents() && !bIsConstructionScript && Super::IsCompatibleWithGraph(Graph)
244 Возвращает bIsCompatible
```

<a id="sym-186666"></a>

## UK2Node_InputDebugKey::GetPressedPin

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 247 · function

```
UEdGraphPin * UK2Node_InputDebugKey::GetPressedPin() const
```

AST · строки 247–250

```
249 Возвращает FindPin(TEXT("Pressed"))
```

<a id="sym-186667"></a>

## UK2Node_InputDebugKey::GetReleasedPin

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 252 · function

```
UEdGraphPin * UK2Node_InputDebugKey::GetReleasedPin() const
```

AST · строки 252–255

```
254 Возвращает FindPin(TEXT("Released"))
```

<a id="sym-186668"></a>

## UK2Node_InputDebugKey::GetActionValuePin

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 257 · function

```
UEdGraphPin * UK2Node_InputDebugKey::GetActionValuePin() const
```

Возвращает результат FindPin с аргументами ActionPinName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 257–260

```
259 Возвращает FindPin(ActionPinName)
```

<a id="sym-186669"></a>

## UK2Node_InputDebugKey::ValidateNodeDuringCompilation

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 262 · function

```
void UK2Node_InputDebugKey::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

AST · строки 262–274

```
264 Вызывает Super::ValidateNodeDuringCompilation(MessageLog)
266 Если (!InputKey.IsValid() || InputKey == EKeys::AnyKey)
268   Вызывает MessageLog.Warning(*FText::Format(LOCTEXT("Invalid_InputDebugKey_Warning", "InputDebugKey Event specifies invalid FKey'{0}' for @@"), FText::FromString(InputKey.ToString())).ToString(), this)
270 Иначе
270   Если (!InputKey.IsBindableInBlueprints())
272     Вызывает MessageLog.Warning( *FText::Format( LOCTEXT("NotBindanble_InputDebugKey_Warning", "InputDebugKey Event specifies FKey'{0}' that is not blueprint bindable for @@"), FText::FromString(InputKey.ToString())).ToString(), this)
```

<a id="sym-186670"></a>

## UK2Node_InputDebugKey::ExpandNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 276 · function

```
void UK2Node_InputDebugKey::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

AST · строки 276–392

```
278 Вызывает Super::ExpandNode(CompilerContext, SourceGraph)
280 Объявляет — UEdGraphPin* InputDebugKeyPressedPin = GetPressedPin();
281 Объявляет — UEdGraphPin* InputDebugKeyReleasedPin = GetReleasedPin();
282 Объявляет — UEdGraphPin* ActionValuePin = GetActionValuePin();
284 Операция — struct EventPinData { EventPinData(UEdGraphPin* InPin,TEnumAsByte<EInputEvent> InEvent ){ Pin=InPin;EventType=InEvent;}; UEdGraphPin* Pin; TEnumAsByte<EInputEvent> EventType; }
291 Объявляет — TArray<EventPinData> ActivePins;
292 Если (( InputDebugKeyPressedPin != nullptr ) && (InputDebugKeyPressedPin->LinkedTo.Num() > 0 ))
294   Вызывает ActivePins.Add(EventPinData(InputDebugKeyPressedPin,IE_Pressed))
296 Если ((InputDebugKeyReleasedPin != nullptr) && (InputDebugKeyReleasedPin->LinkedTo.Num() > 0 ))
298   Вызывает ActivePins.Add(EventPinData(InputDebugKeyReleasedPin,IE_Released))
301 Объявляет — const UEdGraphSchema_K2* Schema = CompilerContext.GetSchema();
303 Объявляет — auto CreateDebugKeyEvent = [this, &CompilerContext, &SourceGraph](UEdGraphPin* Pin, EInputEvent EventType) { // Create the input touch event UK2Node_InputDebugKeyEvent* InputDebugKeyEvent = CompilerContext.SpawnIntermediateNode<UK2Node_InputDebugKeyEvent>(this, SourceGraph); const FName ModifierName = GetModifierName(); if (ModifierName != NAME_None) { InputDebugKeyEvent->CustomFunctionName = FName(*FString::Printf(TEXT("InpActEvt_%s_%s_%s"), *ModifierName.ToString(), *InputKey.ToString(), *InputDebugKeyEvent->GetName())); } else { InputDebugKeyEvent->CustomFunctionName = FName(*FString::Printf(TEXT("InpActEvt_%s_%s"), *InputKey.ToString(), *InputDebugKeyEvent->GetName())); } InputDebugKeyEvent->InputChord.Key = InputKey; InputDebugKeyEvent->InputChord.bCtrl = bControl; InputDebugKeyEvent->InputChord.bAlt = bAlt; InputDebugKeyEvent->InputChord.bShift = bShift; InputDebugKeyEvent->InputChord.bCmd = bCommand; InputDebugKeyEvent->bExecuteWhenPaused = bExecuteWhenPaused; InputDebugKeyEvent->InputKeyEvent = EventType; InputDebugKeyEvent->EventReference.SetExternalDelegateMember(FName(TEXT("InputDebugKeyHandlerDynamicSignature__DelegateSignature"))); InputDebugKeyEvent->bInternalEvent = true; InputDebugKeyEvent->AllocateDefaultPins(); return InputDebugKeyEvent; };
330 Если ( ActivePins.Num() > 1 )
333   Объявляет — static UScriptStruct* KeyStruct = FKey::StaticStruct();
334   Объявляет — UK2Node_TemporaryVariable* KeyVar = CompilerContext.SpawnIntermediateNode<UK2Node_TemporaryVariable>(this, SourceGraph);
335   Записывает в KeyVar->VariableType.PinCategory значение UEdGraphSchema_K2::PC_Struct
336   Записывает в KeyVar->VariableType.PinSubCategoryObject значение KeyStruct
337   Вызывает KeyVar->AllocateDefaultPins()
340   Объявляет — static UScriptStruct* ActionValueStruct = FInputActionValue::StaticStruct();
341   Объявляет — UK2Node_TemporaryVariable* ActionValueVar = CompilerContext.SpawnIntermediateNode<UK2Node_TemporaryVariable>(this, SourceGraph);
342   Записывает в ActionValueVar->VariableType.PinCategory значение UEdGraphSchema_K2::PC_Struct
343   Записывает в ActionValueVar->VariableType.PinSubCategoryObject значение ActionValueStruct
344   Вызывает ActionValueVar->AllocateDefaultPins()
346   Цикл — for (auto PinIt = ActivePins.CreateIterator(); PinIt; ++PinIt)
348     Объявляет — UEdGraphPin *EachPin = (*PinIt).Pin;
350     Объявляет — UK2Node_InputDebugKeyEvent* InputDebugKeyEvent = CreateDebugKeyEvent(EachPin, (*PinIt).EventType);
353     Объявляет — UK2Node_AssignmentStatement* KeyInitialize = CompilerContext.SpawnIntermediateNode<UK2Node_AssignmentStatement>(this, SourceGraph);
354     Вызывает KeyInitialize->AllocateDefaultPins()
355     Вызывает Schema->TryCreateConnection(KeyVar->GetVariablePin(), KeyInitialize->GetVariablePin())
356     Вызывает Schema->TryCreateConnection(KeyInitialize->GetValuePin(), InputDebugKeyEvent->FindPinChecked(TEXT("Key")))
359     Объявляет — UK2Node_AssignmentStatement* ActionValueInitialize = CompilerContext.SpawnIntermediateNode<UK2Node_AssignmentStatement>(this, SourceGraph);
360     Вызывает ActionValueInitialize->AllocateDefaultPins()
361     Вызывает Schema->TryCreateConnection(ActionValueVar->GetVariablePin(), ActionValueInitialize->GetVariablePin())
362     Вызывает Schema->TryCreateConnection(ActionValueInitialize->GetValuePin(), InputDebugKeyEvent->FindPinChecked(ActionPinName))
365     Вызывает Schema->TryCreateConnection(Schema->FindExecutionPin(*InputDebugKeyEvent, EGPD_Output), KeyInitialize->GetExecPin())
366     Вызывает Schema->TryCreateConnection(KeyInitialize->GetThenPin(), ActionValueInitialize->GetExecPin())
369     Вызывает CompilerContext.MovePinLinksToIntermediate(*EachPin, *ActionValueInitialize->GetThenPin())
372     Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPin(TEXT("Key")), *KeyVar->GetVariablePin())
373     Вызывает CompilerContext.MovePinLinksToIntermediate(*ActionValuePin, *ActionValueVar->GetVariablePin())
376 Иначе
376   Если ( ActivePins.Num() == 1 )
378     Объявляет — UEdGraphPin* InputDebugKeyPin = ActivePins[0].Pin;
380     Если (InputDebugKeyPin->LinkedTo.Num() > 0)
382       Объявляет — UK2Node_InputDebugKeyEvent* InputDebugKeyEvent = CreateDebugKeyEvent(InputDebugKeyPin, ActivePins[0].EventType);
384       Вызывает CompilerContext.MovePinLinksToIntermediate(*InputDebugKeyPin, *Schema->FindExecutionPin(*InputDebugKeyEvent, EGPD_Output))
385       Вызывает CompilerContext.MovePinLinksToIntermediate(*FindPin(TEXT("Key")), *InputDebugKeyEvent->FindPin(TEXT("Key")))
386       Вызывает CompilerContext.MovePinLinksToIntermediate(*ActionValuePin, *InputDebugKeyEvent->FindPin(ActionPinName))
391 Вызывает CompilerContext.SetAutomaticallyRegisterInputEvents(true)
```

<a id="sym-186671"></a>

## UK2Node_InputDebugKey::ExpandNode::EventPinData::EventPinData

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 286 · function

```
UK2Node_InputDebugKey::ExpandNode::EventPinData::EventPinData(UEdGraphPin * InPin,TEnumAsByte<EInputEvent> InEvent)
```

AST · строки 286–286

```
286 Записывает в Pin значение InPin
286 Записывает в EventType значение InEvent
```

<a id="sym-186672"></a>

## UK2Node_InputDebugKey::ExpandNode::__anond75bceb50302

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 304 · function

```
UK2Node_InputDebugKey::ExpandNode::__anond75bceb50302(UEdGraphPin* Pin, EInputEvent EventType)
```

Лямбда AST · строки 304–327

```
303 Захват лямбды — [this, &CompilerContext, &SourceGraph]
306 Объявляет — UK2Node_InputDebugKeyEvent* InputDebugKeyEvent = CompilerContext.SpawnIntermediateNode<UK2Node_InputDebugKeyEvent>(this, SourceGraph);
307 Объявляет — const FName ModifierName = GetModifierName();
308 Если (ModifierName != NAME_None)
310   Записывает в InputDebugKeyEvent->CustomFunctionName значение FName(*FString::Printf(TEXT("InpActEvt_%s_%s_%s"), *ModifierName.ToString(), *InputKey.ToString(), *InputDebugKeyEvent->GetName()))
312 Иначе
314   Записывает в InputDebugKeyEvent->CustomFunctionName значение FName(*FString::Printf(TEXT("InpActEvt_%s_%s"), *InputKey.ToString(), *InputDebugKeyEvent->GetName()))
316 Записывает в InputDebugKeyEvent->InputChord.Key значение InputKey
317 Записывает в InputDebugKeyEvent->InputChord.bCtrl значение bControl
318 Записывает в InputDebugKeyEvent->InputChord.bAlt значение bAlt
319 Записывает в InputDebugKeyEvent->InputChord.bShift значение bShift
320 Записывает в InputDebugKeyEvent->InputChord.bCmd значение bCommand
321 Записывает в InputDebugKeyEvent->bExecuteWhenPaused значение bExecuteWhenPaused
322 Записывает в InputDebugKeyEvent->InputKeyEvent значение EventType
323 Вызывает InputDebugKeyEvent->EventReference.SetExternalDelegateMember(FName(TEXT("InputDebugKeyHandlerDynamicSignature__DelegateSignature")))
324 Записывает в InputDebugKeyEvent->bInternalEvent значение true
325 Вызывает InputDebugKeyEvent->AllocateDefaultPins()
326 Возвращает InputDebugKeyEvent
```

<a id="sym-186673"></a>

## UK2Node_InputDebugKey::GetMenuActions

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 394 · function

```
void UK2Node_InputDebugKey::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

AST · строки 394–451

```
396 Объявляет — TArray<FKey> AllKeys;
397 Вызывает EKeys::GetAllKeys(AllKeys)
399 Объявляет — auto CustomizeInputNodeLambda = [](UEdGraphNode* NewNode, bool bIsTemplateNode, FKey Key) { UK2Node_InputDebugKey* InputNode = CastChecked<UK2Node_InputDebugKey>(NewNode); InputNode->InputKey = Key; };
405 Объявляет — auto RefreshClassActions = []() { FBlueprintActionDatabase::Get().RefreshClassActions(StaticClass()); };
414 Объявляет — UClass* ActionKey = GetClass();
416 Объявляет — const bool bAllowGestures = GetDefault<UInputSettings>()->bEnableGestureRecognizer;
423 Если (ActionRegistrar.IsOpenForRegistration(ActionKey))
426   Объявляет — static bool bRegisterOnce = true;
427   Если (bRegisterOnce)
429     Записывает в bRegisterOnce значение false
430     Вызывает FEditorDelegates::OnEnableGestureRecognizerChanged.AddStatic(RefreshClassActions)
433   Перебор — for (const FKey& Key : AllKeys)
436     Объявляет — const bool bInvalidGestureKey = !bAllowGestures && Key.IsGesture();
439     Если (!Key.IsBindableInBlueprints() || Key == EKeys::AnyKey || bInvalidGestureKey)
441       Переходит к следующей итерации — continue;
444     Объявляет — UBlueprintNodeSpawner* NodeSpawner = UInputDebugKeyEventNodeSpawner::Create(GetClass(), Key);
445     Вызывает check(NodeSpawner != nullptr)
447     Записывает в NodeSpawner->CustomizeNodeDelegate значение UBlueprintNodeSpawner::FCustomizeNodeDelegate::CreateStatic(CustomizeInputNodeLambda, Key)
448     Вызывает ActionRegistrar.AddBlueprintAction(ActionKey, NodeSpawner)
```

<a id="sym-186674"></a>

## UK2Node_InputDebugKey::GetMenuActions::__anond75bceb50402

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 400 · function

```
UK2Node_InputDebugKey::GetMenuActions::__anond75bceb50402(UEdGraphNode* NewNode, bool bIsTemplateNode, FKey Key)
```

Лямбда AST · строки 400–403

```
399 Захват лямбды — []
401 Объявляет — UK2Node_InputDebugKey* InputNode = CastChecked<UK2Node_InputDebugKey>(NewNode);
402 Записывает в InputNode->InputKey значение Key
```

<a id="sym-186675"></a>

## UK2Node_InputDebugKey::GetMenuActions::__anond75bceb50502

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 406 · function

```
UK2Node_InputDebugKey::GetMenuActions::__anond75bceb50502()
```

Лямбда AST · строки 406–408

```
405 Захват лямбды — []
407 Вызывает FBlueprintActionDatabase::Get().RefreshClassActions(StaticClass())
```

<a id="sym-186676"></a>

## UK2Node_InputDebugKey::GetMenuCategory

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 453 · function

```
FText UK2Node_InputDebugKey::GetMenuCategory() const
```

AST · строки 453–467

```
455 Объявляет — static TMap<FName, FNodeTextCache> CachedCategories;
457 Объявляет — const FName KeyCategory = InputKey.GetMenuCategory();
458 Объявляет — const FText SubCategoryDisplayName = FText::Format(LOCTEXT("DebugKeyEventsCategory", "Debug Events|{0} Events"), EKeys::GetMenuCategoryDisplayName(KeyCategory));
459 Объявляет — FNodeTextCache& NodeTextCache = CachedCategories.FindOrAdd(KeyCategory);
461 Если (NodeTextCache.IsOutOfDate(this))
464   Вызывает NodeTextCache.SetCachedText(FEditorCategoryUtils::BuildCategoryString(FCommonEditorCategory::Input, SubCategoryDisplayName), this)
466 Возвращает NodeTextCache
```

<a id="sym-186677"></a>

## UK2Node_InputDebugKey::GetSignature

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 469 · function

```
FBlueprintNodeSignature UK2Node_InputDebugKey::GetSignature() const
```

AST · строки 469–475

```
471 Объявляет — FBlueprintNodeSignature NodeSignature = Super::GetSignature();
472 Вызывает NodeSignature.AddKeyValue(InputKey.ToString())
474 Возвращает NodeSignature
```

<a id="sym-186678"></a>

## UK2Node_InputDebugKey::GetEventNodeAction

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.cpp, строка 477 · function

```
TSharedPtr<FEdGraphSchemaAction> UK2Node_InputDebugKey::GetEventNodeAction(const FText & ActionCategory)
```

AST · строки 477–482

```
479 Объявляет — TSharedPtr<FEdGraphSchemaAction_K2InputAction> EventNodeAction = MakeShareable(new FEdGraphSchemaAction_K2InputAction(ActionCategory, GetNodeTitle(ENodeTitleType::EditableTitle), GetTooltipText(), 0));
480 Записывает в EventNodeAction->NodeTemplate значение this
481 Возвращает EventNodeAction
```

<a id="sym-186679"></a>

## UInputDebugKeyEventNodeSpawner::Create

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 30 · prototype

```
UInputDebugKeyEventNodeSpawner * UInputDebugKeyEventNodeSpawner::Create(TSubclassOf<UEdGraphNode> const NodeClass,const FKey & DebugKey)
```

[Разбор связанной реализации](symbols-0187.md#sym-186651)

<a id="sym-186680"></a>

## UInputDebugKeyEventNodeSpawner::Invoke

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 32 · prototype

```
UEdGraphNode * UInputDebugKeyEventNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186652)

<a id="sym-186681"></a>

## UInputDebugKeyEventNodeSpawner::FindExistingNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 34 · prototype

```
UK2Node * UInputDebugKeyEventNodeSpawner::FindExistingNode(const UBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186653)

<a id="sym-186682"></a>

## UK2Node_InputDebugKey::PostEditChangeProperty

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 70 · prototype

```
UE_API void UK2Node_InputDebugKey::PostEditChangeProperty(struct FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0187.md#sym-186654)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-186683"></a>

## UK2Node_InputDebugKey::ShouldShowNodeProperties

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 74 · function

```
bool UK2Node_InputDebugKey::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 74–74

```
74 Возвращает true
```

<a id="sym-186684"></a>

## UK2Node_InputDebugKey::ValidateNodeDuringCompilation

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 75 · prototype

```
UE_API void UK2Node_InputDebugKey::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186669)

<a id="sym-186685"></a>

## UK2Node_InputDebugKey::ExpandNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 76 · prototype

```
UE_API void UK2Node_InputDebugKey::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0187.md#sym-186670)

<a id="sym-186686"></a>

## UK2Node_InputDebugKey::GetMenuActions

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 77 · prototype

```
UE_API void UK2Node_InputDebugKey::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186673)

<a id="sym-186687"></a>

## UK2Node_InputDebugKey::GetMenuCategory

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 78 · prototype

```
UE_API FText UK2Node_InputDebugKey::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186676)

<a id="sym-186688"></a>

## UK2Node_InputDebugKey::GetSignature

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 79 · prototype

```
UE_API FBlueprintNodeSignature UK2Node_InputDebugKey::GetSignature() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186677)

<a id="sym-186689"></a>

## UK2Node_InputDebugKey::AllocateDefaultPins

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 83 · prototype

```
UE_API void UK2Node_InputDebugKey::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0187.md#sym-186655)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-186690"></a>

## UK2Node_InputDebugKey::GetNodeTitleColor

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 84 · prototype

```
UE_API FLinearColor UK2Node_InputDebugKey::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186656)

<a id="sym-186691"></a>

## UK2Node_InputDebugKey::GetNodeTitle

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 85 · prototype

```
UE_API FText UK2Node_InputDebugKey::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186662)

<a id="sym-186692"></a>

## UK2Node_InputDebugKey::GetTooltipText

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 86 · prototype

```
UE_API FText UK2Node_InputDebugKey::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186663)

<a id="sym-186693"></a>

## UK2Node_InputDebugKey::GetIconAndTint

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 87 · prototype

```
UE_API FSlateIcon UK2Node_InputDebugKey::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186664)

<a id="sym-186694"></a>

## UK2Node_InputDebugKey::IsCompatibleWithGraph

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 88 · prototype

```
UE_API bool UK2Node_InputDebugKey::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186665)

<a id="sym-186695"></a>

## UK2Node_InputDebugKey::GetEventNodeAction

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 92 · prototype

```
UE_API TSharedPtr<FEdGraphSchemaAction> UK2Node_InputDebugKey::GetEventNodeAction(const FText & ActionCategory)
```

[Разбор связанной реализации](symbols-0187.md#sym-186678)

Комментарий исходника

```
~ Begin IK2Node_EventNodeInterface Interface.
```

<a id="sym-186696"></a>

## UK2Node_InputDebugKey::GetModifierText

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 96 · prototype

```
UE_API FText UK2Node_InputDebugKey::GetModifierText() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186659)

<a id="sym-186697"></a>

## UK2Node_InputDebugKey::GetModifierName

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 98 · prototype

```
UE_API FName UK2Node_InputDebugKey::GetModifierName() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186657)

<a id="sym-186698"></a>

## UK2Node_InputDebugKey::GetKeyText

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 100 · prototype

```
UE_API FText UK2Node_InputDebugKey::GetKeyText() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186661)

<a id="sym-186699"></a>

## UK2Node_InputDebugKey::GetPressedPin

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 103 · prototype

```
UE_API UEdGraphPin * UK2Node_InputDebugKey::GetPressedPin() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186666)

Комментарий исходника

```
Get the 'pressed' input pin
```

<a id="sym-186700"></a>

## UK2Node_InputDebugKey::GetReleasedPin

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 106 · prototype

```
UE_API UEdGraphPin * UK2Node_InputDebugKey::GetReleasedPin() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186667)

Комментарий исходника

```
Get the 'released' input pin
```

<a id="sym-186701"></a>

## UK2Node_InputDebugKey::GetActionValuePin

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKey.h, строка 109 · prototype

```
UE_API UEdGraphPin * UK2Node_InputDebugKey::GetActionValuePin() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186668)

Комментарий исходника

```
Get the 'Action Value' input pin
```

<a id="sym-186702"></a>

## UK2Node_InputDebugKeyEvent::UK2Node_InputDebugKeyEvent

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKeyEvent.cpp, строка 8 · function

```
UK2Node_InputDebugKeyEvent::UK2Node_InputDebugKeyEvent(const FObjectInitializer & ObjectInitializer)
```

AST · строки 8–12

```
9 Инициализирует — : Super(ObjectInitializer)
11 Записывает в bInternalEvent значение true
```

<a id="sym-186703"></a>

## UK2Node_InputDebugKeyEvent::GetDynamicBindingClass

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKeyEvent.cpp, строка 14 · function

```
UClass * UK2Node_InputDebugKeyEvent::GetDynamicBindingClass() const
```

Возвращает результат UInputDebugKeyDelegateBinding::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает UInputDebugKeyDelegateBinding::StaticClass()
```

<a id="sym-186704"></a>

## UK2Node_InputDebugKeyEvent::RegisterDynamicBinding

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKeyEvent.cpp, строка 19 · function

```
void UK2Node_InputDebugKeyEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

AST · строки 19–30

```
21 Объявляет — UInputDebugKeyDelegateBinding* InputKeyBindingObject = CastChecked<UInputDebugKeyDelegateBinding>(BindingObject);
23 Объявляет — FBlueprintInputDebugKeyDelegateBinding Binding;
24 Записывает в Binding.InputChord значение InputChord
25 Записывает в Binding.InputKeyEvent значение InputKeyEvent
26 Записывает в Binding.bExecuteWhenPaused значение bExecuteWhenPaused
27 Записывает в Binding.FunctionNameToBind значение CustomFunctionName
29 Вызывает InputKeyBindingObject->InputDebugKeyDelegateBindings.Add(Binding)
```

<a id="sym-186705"></a>

## UK2Node_InputDebugKeyEvent::GetDynamicBindingClass

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKeyEvent.h, строка 30 · prototype

```
UE_API UClass * UK2Node_InputDebugKeyEvent::GetDynamicBindingClass() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186703)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-186706"></a>

## UK2Node_InputDebugKeyEvent::RegisterDynamicBinding

Plugins/EnhancedInput/Source/InputBlueprintNodes/Private/K2Node_InputDebugKeyEvent.h, строка 31 · prototype

```
UE_API void UK2Node_InputDebugKeyEvent::RegisterDynamicBinding(UDynamicBlueprintBinding * BindingObject) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186704)

<a id="sym-186707"></a>

## UInputActionEventNodeSpawner::Create

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 32 · prototype

```
UInputActionEventNodeSpawner * UInputActionEventNodeSpawner::Create(TSubclassOf<UEdGraphNode> const NodeClass,TObjectPtr<const UInputAction> InAction)
```

[Разбор связанной реализации](symbols-0187.md#sym-186579)

<a id="sym-186708"></a>

## UInputActionEventNodeSpawner::Invoke

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 34 · prototype

```
UEdGraphNode * UInputActionEventNodeSpawner::Invoke(UEdGraph * ParentGraph,FBindingSet const & Bindings,FVector2D const Location) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186580)

<a id="sym-186709"></a>

## UInputActionEventNodeSpawner::FindExistingNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 36 · prototype

```
UK2Node * UInputActionEventNodeSpawner::FindExistingNode(const UBlueprint * Blueprint) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186581)

<a id="sym-186710"></a>

## UK2Node_EnhancedInputAction::AllocateDefaultPins

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 53 · prototype

```
UE_API void UK2Node_EnhancedInputAction::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0187.md#sym-186582)

Комментарий исходника

```
~ Begin UEdGraphNode Interface.
```

<a id="sym-186711"></a>

## UK2Node_EnhancedInputAction::GetNodeTitleColor

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 54 · prototype

```
UE_API FLinearColor UK2Node_EnhancedInputAction::GetNodeTitleColor() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186590)

<a id="sym-186712"></a>

## UK2Node_EnhancedInputAction::GetNodeTitle

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 55 · prototype

```
UE_API FText UK2Node_EnhancedInputAction::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186592)

<a id="sym-186713"></a>

## UK2Node_EnhancedInputAction::GetTooltipText

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 56 · prototype

```
UE_API FText UK2Node_EnhancedInputAction::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186593)

<a id="sym-186714"></a>

## UK2Node_EnhancedInputAction::GetIconAndTint

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 57 · prototype

```
UE_API FSlateIcon UK2Node_EnhancedInputAction::GetIconAndTint(FLinearColor & OutColor) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186594)

<a id="sym-186715"></a>

## UK2Node_EnhancedInputAction::IsCompatibleWithGraph

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 58 · prototype

```
UE_API bool UK2Node_EnhancedInputAction::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186595)

<a id="sym-186716"></a>

## UK2Node_EnhancedInputAction::GetJumpTargetForDoubleClick

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 59 · prototype

```
UE_API UObject * UK2Node_EnhancedInputAction::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186596)

<a id="sym-186717"></a>

## UK2Node_EnhancedInputAction::JumpToDefinition

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 60 · prototype

```
UE_API void UK2Node_EnhancedInputAction::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186597)

<a id="sym-186718"></a>

## UK2Node_EnhancedInputAction::ValidateNodeDuringCompilation

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 64 · prototype

```
UE_API void UK2Node_EnhancedInputAction::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186598)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-186719"></a>

## UK2Node_EnhancedInputAction::ShouldShowNodeProperties

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 65 · function

```
bool UK2Node_EnhancedInputAction::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 65–65

```
65 Возвращает true
```

<a id="sym-186720"></a>

## UK2Node_EnhancedInputAction::ExpandNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 66 · prototype

```
UE_API void UK2Node_EnhancedInputAction::ExpandNode(FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0187.md#sym-186599)

<a id="sym-186721"></a>

## UK2Node_EnhancedInputAction::GetMenuActions

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 67 · prototype

```
UE_API void UK2Node_EnhancedInputAction::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186603)

<a id="sym-186722"></a>

## UK2Node_EnhancedInputAction::GetMenuCategory

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 68 · prototype

```
UE_API FText UK2Node_EnhancedInputAction::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186606)

<a id="sym-186723"></a>

## UK2Node_EnhancedInputAction::CanUserEditPinAdvancedViewFlag

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 69 · function

```
bool UK2Node_EnhancedInputAction::CanUserEditPinAdvancedViewFlag() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 69–69

```
69 Возвращает true
```

<a id="sym-186724"></a>

## UK2Node_EnhancedInputAction::GetSignature

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 70 · prototype

```
UE_API FBlueprintNodeSignature UK2Node_EnhancedInputAction::GetSignature() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186607)

<a id="sym-186725"></a>

## UK2Node_EnhancedInputAction::PostReconstructNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 71 · prototype

```
UE_API void UK2Node_EnhancedInputAction::PostReconstructNode()
```

[Разбор связанной реализации](symbols-0187.md#sym-186587)

<a id="sym-186726"></a>

## UK2Node_EnhancedInputAction::PinConnectionListChanged

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 72 · prototype

```
UE_API void UK2Node_EnhancedInputAction::PinConnectionListChanged(UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0187.md#sym-186588)

<a id="sym-186727"></a>

## UK2Node_EnhancedInputAction::IsConnectionDisallowed

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 73 · prototype

```
UE_API bool UK2Node_EnhancedInputAction::IsConnectionDisallowed(const UEdGraphPin * MyPin,const UEdGraphPin * OtherPin,FString & OutReason) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186589)

<a id="sym-186728"></a>

## UK2Node_EnhancedInputAction::GetEventNodeAction

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 77 · prototype

```
UE_API TSharedPtr<FEdGraphSchemaAction> UK2Node_EnhancedInputAction::GetEventNodeAction(const FText & ActionCategory)
```

[Разбор связанной реализации](symbols-0187.md#sym-186608)

Комментарий исходника

```
~ Begin IK2Node_EventNodeInterface Interface.
```

<a id="sym-186729"></a>

## UK2Node_EnhancedInputAction::HasAnyConnectedEventPins

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 80 · prototype

```
UE_API bool UK2Node_EnhancedInputAction::HasAnyConnectedEventPins() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186609)

<a id="sym-186730"></a>

## UK2Node_EnhancedInputAction::GetActionName

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 83 · prototype

```
UE_API FName UK2Node_EnhancedInputAction::GetActionName() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186591)

<a id="sym-186731"></a>

## UK2Node_EnhancedInputAction::HideEventPins

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 84 · prototype

```
UE_API void UK2Node_EnhancedInputAction::HideEventPins(UEdGraphPin * RetainPin)
```

[Разбор связанной реализации](symbols-0187.md#sym-186584)

<a id="sym-186732"></a>

## UK2Node_EnhancedInputAction::ForEachActiveEventPin

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 87 · prototype

```
UE_API void UK2Node_EnhancedInputAction::ForEachActiveEventPin(TFunctionRef<bool (ETriggerEvent,UEdGraphPin &)> Predicate) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186611)

Комментарий исходника

```
Iterates each connected trigger event pin until Predicate returns false or we've iterated all active pins
```

<a id="sym-186733"></a>

## UK2Node_EnhancedInputAction::GetTriggerTypeFromExecPin

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_EnhancedInputAction.h, строка 90 · prototype

```
UE_API const ETriggerEvent UK2Node_EnhancedInputAction::GetTriggerTypeFromExecPin(const UEdGraphPin * ExecPin) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186586)

Комментарий исходника

```
Gets the ETriggerEvent from an exec pin based on the Pins name.
```

<a id="sym-186734"></a>

## UK2Node_GetInputActionValue::AllocateDefaultPins

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 25 · prototype

```
void UK2Node_GetInputActionValue::AllocateDefaultPins()
```

[Разбор связанной реализации](symbols-0187.md#sym-186624)

Комментарий исходника

```
~ Begin EdGraphNode Interface
```

<a id="sym-186735"></a>

## UK2Node_GetInputActionValue::GetNodeTitle

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 26 · prototype

```
FText UK2Node_GetInputActionValue::GetNodeTitle(ENodeTitleType::Type TitleType) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186627)

<a id="sym-186736"></a>

## UK2Node_GetInputActionValue::GetTooltipText

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 27 · prototype

```
FText UK2Node_GetInputActionValue::GetTooltipText() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186629)

<a id="sym-186737"></a>

## UK2Node_GetInputActionValue::IsCompatibleWithGraph

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 28 · prototype

```
bool UK2Node_GetInputActionValue::IsCompatibleWithGraph(UEdGraph const * Graph) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186630)

<a id="sym-186738"></a>

## UK2Node_GetInputActionValue::GetJumpTargetForDoubleClick

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 29 · prototype

```
UObject * UK2Node_GetInputActionValue::GetJumpTargetForDoubleClick() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186631)

<a id="sym-186739"></a>

## UK2Node_GetInputActionValue::JumpToDefinition

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 30 · prototype

```
void UK2Node_GetInputActionValue::JumpToDefinition() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186632)

<a id="sym-186740"></a>

## UK2Node_GetInputActionValue::ValidateNodeDuringCompilation

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 34 · prototype

```
void UK2Node_GetInputActionValue::ValidateNodeDuringCompilation(class FCompilerResultsLog & MessageLog) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186633)

Комментарий исходника

```
~ Begin UK2Node Interface
```

<a id="sym-186741"></a>

## UK2Node_GetInputActionValue::ShouldShowNodeProperties

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 35 · function

```
bool UK2Node_GetInputActionValue::ShouldShowNodeProperties() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 35–35

```
35 Возвращает true
```

<a id="sym-186742"></a>

## UK2Node_GetInputActionValue::GetMenuActions

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 36 · prototype

```
void UK2Node_GetInputActionValue::GetMenuActions(FBlueprintActionDatabaseRegistrar & ActionRegistrar) const
```

[Разбор связанной реализации](symbols-0187.md#sym-186634)

<a id="sym-186743"></a>

## UK2Node_GetInputActionValue::GetMenuCategory

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 37 · prototype

```
FText UK2Node_GetInputActionValue::GetMenuCategory() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186637)

<a id="sym-186744"></a>

## UK2Node_GetInputActionValue::GetSignature

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 38 · prototype

```
FBlueprintNodeSignature UK2Node_GetInputActionValue::GetSignature() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186638)

<a id="sym-186745"></a>

## UK2Node_GetInputActionValue::ExpandNode

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 39 · prototype

```
void UK2Node_GetInputActionValue::ExpandNode(class FKismetCompilerContext & CompilerContext,UEdGraph * SourceGraph)
```

[Разбор связанной реализации](symbols-0187.md#sym-186628)

<a id="sym-186746"></a>

## UK2Node_GetInputActionValue::IsNodePure

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 40 · function

```
bool UK2Node_GetInputActionValue::IsNodePure() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 40–40

```
40 Возвращает true
```

<a id="sym-186747"></a>

## UK2Node_GetInputActionValue::Initialize

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 43 · prototype

```
void UK2Node_GetInputActionValue::Initialize(const UInputAction * Action)
```

[Разбор связанной реализации](symbols-0187.md#sym-186625)

<a id="sym-186748"></a>

## UK2Node_GetInputActionValue::GetValueCategory

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 46 · prototype

```
FName UK2Node_GetInputActionValue::GetValueCategory(const UInputAction * InputAction)
```

[Разбор связанной реализации](symbols-0187.md#sym-186621)

Комментарий исходника

```
Auto pin generation helpers
```

<a id="sym-186749"></a>

## UK2Node_GetInputActionValue::GetValueSubCategory

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 47 · prototype

```
FName UK2Node_GetInputActionValue::GetValueSubCategory(const UInputAction * InputAction)
```

[Разбор связанной реализации](symbols-0187.md#sym-186622)

<a id="sym-186750"></a>

## UK2Node_GetInputActionValue::GetValueSubCategoryObject

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 48 · prototype

```
UScriptStruct * UK2Node_GetInputActionValue::GetValueSubCategoryObject(const UInputAction * InputAction)
```

[Разбор связанной реализации](symbols-0187.md#sym-186623)

<a id="sym-186751"></a>

## UK2Node_GetInputActionValue::GetActionName

Plugins/EnhancedInput/Source/InputBlueprintNodes/Public/K2Node_GetInputActionValue.h, строка 51 · prototype

```
FName UK2Node_GetInputActionValue::GetActionName() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186626)

<a id="sym-186752"></a>

## FActionMappingsNodeBuilderEx::FActionMappingsNodeBuilderEx

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 22 · function

```
FActionMappingsNodeBuilderEx::FActionMappingsNodeBuilderEx(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

AST · строки 22–32

```
23 Инициализирует — : ActionMappingsPropertyHandle(InPropertyHandle)
26 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry"));
27 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
28 Если (!AssetRegistry.OnAssetAdded().IsBoundToObject(this))
30   Вызывает AssetRegistry.OnAssetRenamed().AddRaw(this, &FActionMappingsNodeBuilderEx::OnAssetRenamed)
```

<a id="sym-186753"></a>

## FActionMappingsNodeBuilderEx::~FActionMappingsNodeBuilderEx

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 34 · function

```
FActionMappingsNodeBuilderEx::~FActionMappingsNodeBuilderEx()
```

AST · строки 34–45

```
37 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>(FName("AssetRegistry")))
39   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
40   Если (AssetRegistry)
42     Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
```

<a id="sym-186754"></a>

## FActionMappingsNodeBuilderEx::Tick

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 47 · function

```
void FActionMappingsNodeBuilderEx::Tick(float DeltaTime)
```

AST · строки 47–54

```
49 Если (GroupsRequireRebuild())
51   Вызывает RebuildChildren()
53 Вызывает HandleDelayedGroupExpansion()
```

<a id="sym-186755"></a>

## FActionMappingsNodeBuilderEx::GetNumGroupedMappings

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 56 · function

```
int32 FActionMappingsNodeBuilderEx::GetNumGroupedMappings() const
```

Возвращает результат GroupedMappings.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–59

```
58 Возвращает GroupedMappings.Num()
```

<a id="sym-186756"></a>

## FActionMappingsNodeBuilderEx::GetNumMappings

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 61 · function

```
int32 FActionMappingsNodeBuilderEx::GetNumMappings() const
```

AST · строки 61–70

```
63 Объявляет — int32 NumMappings = 0;
64 Перебор — for (const ActionMappingDetails::FMappingSet& MappingSet : GroupedMappings)
66   Обновляет NumMappings операцией += с MappingSet.Mappings.Num()
69 Возвращает NumMappings
```

<a id="sym-186757"></a>

## FActionMappingsNodeBuilderEx::ReorderMappings

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 72 · function

```
void FActionMappingsNodeBuilderEx::ReorderMappings(int32 OriginalIndex,int32 NewIndex,EReorderMode ReorderMode)
```

AST · строки 72–149

```
74 Объявляет — TArray<UObject*> OuterObjects;
75 Вызывает ActionMappingsPropertyHandle->GetOuterObjects(OuterObjects)
76 Если (OuterObjects.IsEmpty())
78   Завершает вызов без значения
80 Объявляет — UInputMappingContext* InputContext = CastChecked<UInputMappingContext>(OuterObjects[0]);
81 Если (InputContext == nullptr)
83   Завершает вызов без значения
86 Объявляет — const FScopedTransaction Transaction(LOCTEXT("ReorderMapping_Transaction", "Move Mapping"));
87 Вызывает InputContext->Modify()
88 Вызывает ActionMappingsPropertyHandle->NotifyPreChange()
90 Вызывает DelayedGroupExpansionStates.Emplace(nullptr, true)
92 Объявляет — TSharedPtr<IPropertyHandleArray> ActionMappingsArrayHandle = ActionMappingsPropertyHandle->AsArray();
94 Если (ReorderMode == EReorderMode::Group)
99   Объявляет — TMap<const UObject*, uint32> Groups;
100   Объявляет — uint32 GroupIndex = 1;
102   Объявляет — uint32 NumMappings;
103   Вызывает ActionMappingsArrayHandle->GetNumElements(NumMappings)
104   Цикл — for (uint32 Index = 0; Index < NumMappings; ++Index)
106     Объявляет — TSharedRef<IPropertyHandle> ActionMapping = ActionMappingsArrayHandle->GetElement(Index);
107     Объявляет — const UObject* Action;
108     Объявляет — const FPropertyAccess::Result Result = ActionMapping->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, Action))->GetValue(Action);
110     Если (Result == FPropertyAccess::Success)
112       Если (!Groups.Contains(Action))
114         Вызывает Groups.Add(Action, GroupIndex)
115         Обновляет GroupIndex операцией += с 2
121   Объявляет — const UInputAction* ActionOfOriginalIndex = GroupedMappings[OriginalIndex].SharedAction;
122   Записывает в Groups[ActionOfOriginalIndex] значение (NewIndex * 2 + ((OriginalIndex < NewIndex) ? 2 : 0))
125   Объявляет — TSharedPtr<IPropertyHandle> OuterStructContainerHandle = ActionMappingsPropertyHandle->GetParentHandle();
126   Если (OuterStructContainerHandle.IsValid())
128     Объявляет — void* StructData = nullptr;
129     Если (FPropertyAccess::Success == OuterStructContainerHandle->GetValueData(StructData))
131       Объявляет — FInputMappingContextMappingData* RawData = static_cast<FInputMappingContextMappingData*>(StructData);
132       Если (RawData)
134         Вызывает RawData->Mappings.StableSort([&Groups](const FEnhancedActionKeyMapping& A, const FEnhancedActionKeyMapping& B) { return Groups[A.Action] < Groups[B.Action]; })
139 Иначе
139   Если (ReorderMode == EReorderMode::Single)
141     Вызывает ActionMappingsArrayHandle->SwapItems(OriginalIndex, NewIndex)
143   Иначе
145     Вызывает checkf(false, TEXT("Unsupported value for enum EReorderMode!"))
148 Вызывает ActionMappingsPropertyHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
```

<a id="sym-186758"></a>

## FActionMappingsNodeBuilderEx::ReorderMappings::__anon3500b7dc0102

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 134 · function

```
FActionMappingsNodeBuilderEx::ReorderMappings::__anon3500b7dc0102(const FEnhancedActionKeyMapping& A, const FEnhancedActionKeyMapping& B)
```

Лямбда AST · строки 134–134

```
134 Захват лямбды — [&Groups]
134 Возвращает Groups[A.Action] < Groups[B.Action]
```

<a id="sym-186759"></a>

## FInputMappingIndexDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 155 · prototype

```
FInputMappingIndexDragDropOp::DRAG_DROP_OPERATOR_TYPE(FUserDefinedEnumIndexDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-186760"></a>

## FInputMappingIndexDragDropOp::FInputMappingIndexDragDropOp

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 157 · function

```
FInputMappingIndexDragDropOp::FInputMappingIndexDragDropOp(ActionMappingDetails::FMappingSet * InTargetMappingSet,int32 InInputMappingIndex,FActionMappingsNodeBuilderEx * InActionMappingNodeBuilder,bool InIsGroup)
```

AST · строки 157–172

```
158 Инициализирует — : TargetMappingSet(InTargetMappingSet) , InputMappingIndex(InInputMappingIndex) , ActionMappingNodeBuilder(InActionMappingNodeBuilder) , IsGroup(InIsGroup)
163 Если (InTargetMappingSet->SharedAction)
165   Записывает в InputMappingDisplayText значение FText::FromName(InTargetMappingSet->SharedAction->GetFName())
167 Иначе
169   Записывает в InputMappingDisplayText значение FText::FromString("None")
171 Записывает в MouseCursor значение EMouseCursor::GrabHandClosed
```

<a id="sym-186761"></a>

## FInputMappingIndexDragDropOp::Init

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 174 · function

```
void FInputMappingIndexDragDropOp::Init()
```

AST · строки 174–179

```
176 Вызывает SetValidTarget(false)
177 Вызывает SetupDefaults()
178 Вызывает Construct()
```

<a id="sym-186762"></a>

## FInputMappingIndexDragDropOp::SetValidTarget

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 181 · function

```
void FInputMappingIndexDragDropOp::SetValidTarget(bool IsValidTarget)
```

AST · строки 181–196

```
183 Объявляет — FFormatNamedArguments Args;
184 Вызывает Args.Add(TEXT("InputMappingName"), InputMappingDisplayText)
186 Если (IsValidTarget)
188   Записывает в CurrentHoverText значение FText::Format(LOCTEXT("MoveInputMappingHere", "Move '{InputMappingName}' Here"), Args)
189   Записывает в CurrentIconBrush значение FAppStyle::GetBrush("Graph.ConnectorFeedback.OK")
191 Иначе
193   Записывает в CurrentHoverText значение FText::Format(LOCTEXT("CannotMoveInputMappingHere", "Cannot Move '{InputMappingName}' Here"), Args)
194   Записывает в CurrentIconBrush значение FAppStyle::GetBrush("Graph.ConnectorFeedback.Error")
```

<a id="sym-186763"></a>

## FInputMappingIndexDragDropOp::GetMappingSet

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 198 · function

```
ActionMappingDetails::FMappingSet * FInputMappingIndexDragDropOp::GetMappingSet() const
```

AST · строки 198–201

```
200 Возвращает TargetMappingSet
```

<a id="sym-186764"></a>

## FInputMappingIndexDragDropOp::GetInputMappingIndex

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 203 · function

```
int32 FInputMappingIndexDragDropOp::GetInputMappingIndex() const
```

AST · строки 203–206

```
205 Возвращает InputMappingIndex
```

<a id="sym-186765"></a>

## FInputMappingIndexDragDropOp::GetIsGroup

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 208 · function

```
bool FInputMappingIndexDragDropOp::GetIsGroup() const
```

AST · строки 208–211

```
210 Возвращает IsGroup
```

<a id="sym-186766"></a>

## FInputMappingIndexDragDropHandlerBase::FInputMappingIndexDragDropHandlerBase

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 225 · function

```
FInputMappingIndexDragDropHandlerBase::FInputMappingIndexDragDropHandlerBase(ActionMappingDetails::FMappingSet * InTargetMappingSet,int32 InTargetMappingIndex,FActionMappingsNodeBuilderEx * InActionMappingNodeBuilder,bool InIsGroup)
```

AST · строки 225–233

```
226 Инициализирует — : TargetInputMappingSet(InTargetMappingSet) , InputMappingIndex(InTargetMappingIndex) , ActionMappingNodeBuilder(InActionMappingNodeBuilder) , IsGroup(InIsGroup)
231 Вызывает check(TargetInputMappingSet)
232 Вызывает check(ActionMappingNodeBuilder)
```

<a id="sym-186767"></a>

## FInputMappingIndexDragDropHandlerBase::CreateDragDropOperation

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 235 · function

```
TSharedPtr<FDragDropOperation> FInputMappingIndexDragDropHandlerBase::CreateDragDropOperation() const
```

AST · строки 235–240

```
237 Объявляет — TSharedPtr<FInputMappingIndexDragDropOp> DragOp = MakeShared<FInputMappingIndexDragDropOp>(TargetInputMappingSet, InputMappingIndex, ActionMappingNodeBuilder, IsGroup);
238 Вызывает DragOp->Init()
239 Возвращает DragOp
```

<a id="sym-186768"></a>

## FInputMappingIndexDragDropHandlerBase::AcceptDrop

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 242 · function

```
bool FInputMappingIndexDragDropHandlerBase::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

AST · строки 242–253

```
244 Объявляет — const TSharedPtr<FInputMappingIndexDragDropOp> DragOp = DragDropEvent.GetOperationAs<FInputMappingIndexDragDropOp>();
245 Если (!DragOp.IsValid() || DropZone == EItemDropZone::OntoItem)
247   Возвращает false
250 Объявляет — const int32 NewIndex = ComputeNewIndex(DragOp->GetInputMappingIndex(), InputMappingIndex, DropZone);
251 Вызывает ActionMappingNodeBuilder->ReorderMappings(DragOp->GetInputMappingIndex(), NewIndex, IsGroup ? FActionMappingsNodeBuilderEx::EReorderMode::Group: FActionMappingsNodeBuilderEx::EReorderMode::Single)
252 Возвращает true
```

<a id="sym-186769"></a>

## FInputMappingIndexDragDropHandlerBase::ComputeNewIndex

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 258 · function

```
int32 FInputMappingIndexDragDropHandlerBase::ComputeNewIndex(int32 OriginalIndex,int32 DropOntoIndex,EItemDropZone DropZone)
```

AST · строки 258–275

```
260 Вызывает check(DropZone != EItemDropZone::OntoItem)
262 Объявляет — int32 NewIndex = DropOntoIndex;
263 Если (DropZone == EItemDropZone::BelowItem)
266   Операция — NewIndex++
268 Если (OriginalIndex < NewIndex)
271   Операция — NewIndex--
274 Возвращает ensure(NewIndex >= 0) ? NewIndex : 0
```

<a id="sym-186770"></a>

## FInputGroupedMappingIndexDragDropHandler::FInputGroupedMappingIndexDragDropHandler

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 287 · function

```
FInputGroupedMappingIndexDragDropHandler::FInputGroupedMappingIndexDragDropHandler(ActionMappingDetails::FMappingSet * InTargetMappingSet,int32 InTargetMappingIndex,FActionMappingsNodeBuilderEx * InActionMappingNodeBuilder)
```

AST · строки 287–291

```
288 Инициализирует — : FInputMappingIndexDragDropHandlerBase(InTargetMappingSet, InTargetMappingIndex, InActionMappingNodeBuilder, /*InIsGroup*/true)
290 Вызывает check(InputMappingIndex >= 0 && InputMappingIndex < ActionMappingNodeBuilder->GetNumGroupedMappings())
```

<a id="sym-186771"></a>

## FInputGroupedMappingIndexDragDropHandler::CanAcceptDrop

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 293 · function

```
TOptional<EItemDropZone> FInputGroupedMappingIndexDragDropHandler::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

AST · строки 293–319

```
295 Объявляет — const TSharedPtr<FInputMappingIndexDragDropOp> DragOp = DragDropEvent.GetOperationAs<FInputMappingIndexDragDropOp>();
296 Если (!DragOp.IsValid())
298   Возвращает TOptional<EItemDropZone>()
301 Если (!DragOp->GetIsGroup())
303   Возвращает TOptional<EItemDropZone>()
308 Объявляет — const EItemDropZone OverrideZone = (DropZone == EItemDropZone::BelowItem) ? EItemDropZone::BelowItem : EItemDropZone::AboveItem;
309 Объявляет — const int32 NewIndex = ComputeNewIndex(DragOp->GetInputMappingIndex(), InputMappingIndex, OverrideZone);
312 Если (NewIndex < 0 || NewIndex >= ActionMappingNodeBuilder->GetNumGroupedMappings() || NewIndex == DragOp->GetInputMappingIndex())
314   Возвращает TOptional<EItemDropZone>()
317 Вызывает DragOp->SetValidTarget(true)
318 Возвращает OverrideZone
```

<a id="sym-186772"></a>

## FInputMappingIndexDragDropHandler::FInputMappingIndexDragDropHandler

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 326 · function

```
FInputMappingIndexDragDropHandler::FInputMappingIndexDragDropHandler(ActionMappingDetails::FMappingSet * InParentTargetMappingSet,int32 InTargetMappingIndex,FActionMappingsNodeBuilderEx * InActionMappingNodeBuilder)
```

AST · строки 326–330

```
327 Инициализирует — : FInputMappingIndexDragDropHandlerBase(InParentTargetMappingSet, InTargetMappingIndex, InActionMappingNodeBuilder, /*InIsGroup*/false)
329 Вызывает check(InputMappingIndex >= 0 && InputMappingIndex < ActionMappingNodeBuilder->GetNumMappings())
```

<a id="sym-186773"></a>

## FInputMappingIndexDragDropHandler::CanAcceptDrop

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 332 · function

```
TOptional<EItemDropZone> FInputMappingIndexDragDropHandler::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

AST · строки 332–364

```
334 Объявляет — const TSharedPtr<FInputMappingIndexDragDropOp> DragOp = DragDropEvent.GetOperationAs<FInputMappingIndexDragDropOp>();
335 Если (!DragOp.IsValid())
337   Возвращает TOptional<EItemDropZone>()
340 Если (DragOp->GetIsGroup())
342   Возвращает TOptional<EItemDropZone>()
346 Если (DragOp->GetMappingSet() != TargetInputMappingSet)
348   Возвращает TOptional<EItemDropZone>()
353 Объявляет — const EItemDropZone OverrideZone = (DropZone == EItemDropZone::BelowItem) ? EItemDropZone::BelowItem : EItemDropZone::AboveItem;
354 Объявляет — const int32 NewIndex = ComputeNewIndex(DragOp->GetInputMappingIndex(), InputMappingIndex, OverrideZone);
357 Если (NewIndex < 0 || NewIndex >= ActionMappingNodeBuilder->GetNumMappings() || NewIndex == DragOp->GetInputMappingIndex())
359   Возвращает TOptional<EItemDropZone>()
362 Вызывает DragOp->SetValidTarget(true)
363 Возвращает OverrideZone
```

<a id="sym-186774"></a>

## FActionMappingsNodeBuilderEx::GenerateHeaderRowContent

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 367 · function

```
void FActionMappingsNodeBuilderEx::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 367–413

```
369 Объявляет — TSharedRef<SWidget> AddButton = PropertyCustomizationHelpers::MakeAddButton( FSimpleDelegate::CreateSP(this, &FActionMappingsNodeBuilderEx::AddActionMappingButton_OnClick), TAttribute<FText>(this, &FActionMappingsNodeBuilderEx::GetAddNewActionTooltip), TAttribute<bool>(this, &FActionMappingsNodeBuilderEx::CanAddNewActionMapping));
374 Объявляет — TSharedRef<SWidget> ClearButton = PropertyCustomizationHelpers::MakeEmptyButton(FSimpleDelegate::CreateSP(this, &FActionMappingsNodeBuilderEx::ClearActionMappingButton_OnClick), LOCTEXT("ClearActionMappingToolTip", "Removes all Action Mappings"));
377 Объявляет — FSimpleDelegate RebuildChildrenDelegate = FSimpleDelegate::CreateSP(this, &FActionMappingsNodeBuilderEx::RebuildChildren);
378 Вызывает ActionMappingsPropertyHandle->SetOnPropertyValueChanged(RebuildChildrenDelegate)
379 Вызывает ActionMappingsPropertyHandle->AsArray()->SetOnNumElementsChanged(RebuildChildrenDelegate)
381 Объявляет — FUIAction CopyAction;
382 Объявляет — FUIAction PasteAction;
383 Вызывает ActionMappingsPropertyHandle->CreateDefaultPropertyCopyPasteActions(CopyAction, PasteAction)
385 Операция — NodeRow .CopyAction(CopyAction) .PasteAction(PasteAction) .FilterString(ActionMappingsPropertyHandle->GetPropertyDisplayName()) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ ActionMappingsPropertyHandle->CreatePropertyNameWidget() ] + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ AddButton ] + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ ClearButton ] ]
```

<a id="sym-186775"></a>

## FActionMappingsNodeBuilderEx::CanAddNewActionMapping

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 415 · function

```
bool FActionMappingsNodeBuilderEx::CanAddNewActionMapping() const
```

AST · строки 415–433

```
418 Объявляет — TSharedPtr<IPropertyHandleArray> ActionMappingsArrayHandle = ActionMappingsPropertyHandle->AsArray();
420 Объявляет — uint32 NumMappings;
421 Вызывает ActionMappingsArrayHandle->GetNumElements(NumMappings)
423 Если (NumMappings > 0)
425   Объявляет — TSharedRef<IPropertyHandle> ActionMapping = ActionMappingsArrayHandle->GetElement(NumMappings - 1);
426   Объявляет — const UObject* Action;
427   Объявляет — FPropertyAccess::Result Result = ActionMapping->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, Action))->GetValue(Action);
428   Возвращает Result == FPropertyAccess::Success && Action
432 Возвращает true
```

<a id="sym-186776"></a>

## FActionMappingsNodeBuilderEx::GetAddNewActionTooltip

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 435 · function

```
FText FActionMappingsNodeBuilderEx::GetAddNewActionTooltip() const
```

AST · строки 435–445

```
437 Если (CanAddNewActionMapping())
439   Возвращает LOCTEXT("AddActionMappingToolTip_Enabled", "Adds Action Mapping")
441 Иначе
443   Возвращает LOCTEXT("AddActionMappingToolTip_Disabled", "Cannot add an action mapping while an empty mapping exists")
```

<a id="sym-186777"></a>

## FActionMappingsNodeBuilderEx::OnAssetRenamed

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 447 · function

```
void FActionMappingsNodeBuilderEx::OnAssetRenamed(const FAssetData & AssetData,const FString & OldName)
```

AST · строки 447–455

```
450 Если (AssetData.GetClass() == UInputAction::StaticClass())
452   Объявляет — const FName OldPackageName = *FPackageName::ObjectPathToPackageName(OldName);
453   Вызывает ActionsBeingRenamed.Add(AssetData.PackageName, OldPackageName)
```

<a id="sym-186778"></a>

## FActionMappingsNodeBuilderEx::GenerateChildContent

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 457 · function

```
void FActionMappingsNodeBuilderEx::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

AST · строки 457–524

```
459 Вызывает RebuildGroupedMappings()
461 Объявляет — int32 GlobalIndex = 0;
463 Цикл — for (int32 Index = 0; Index < GroupedMappings.Num(); ++Index)
465   Объявляет — ActionMappingDetails::FMappingSet& MappingSet = GroupedMappings[Index];
467   Объявляет — FString GroupNameString(TEXT("ActionMappings."));
468   Обновляет GroupNameString операцией += с MappingSet.SharedAction->GetPathName()
469   Объявляет — FName GroupName(*GroupNameString);
470   Объявляет — IDetailGroup& ActionMappingGroup = ChildrenBuilder.AddGroup(GroupName, FText::FromString(MappingSet.SharedAction->GetPathName()));
471   Записывает в MappingSet.DetailGroup значение &ActionMappingGroup
473   Объявляет — TSharedRef<SWidget> AddButton = PropertyCustomizationHelpers::MakeAddButton(FSimpleDelegate::CreateSP(this, &FActionMappingsNodeBuilderEx::AddActionMappingToGroupButton_OnClick, MappingSet), LOCTEXT("AddActionMappingToGroupToolTip", "Add a control binding to the Action Mapping"));
476   Объявляет — TSharedRef<SWidget> RemoveButton = PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateSP(this, &FActionMappingsNodeBuilderEx::RemoveActionMappingGroupButton_OnClick, MappingSet), LOCTEXT("RemoveActionMappingGroupToolTip", "Remove the Action Mapping Group"));
479   Вызывает ActionMappingGroup.HeaderRow() [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(ActionMappingDetails::InputConstants::PropertyPadding) .AutoWidth() [ SNew(SBox) .WidthOverride(ActionMappingDetails::InputConstants::TextBoxWidth) [ SNew(SObjectPropertyEntryBox) .AllowedClass(UInputAction::StaticClass()) .ObjectPath(MappingSet.SharedAction ? MappingSet.SharedAction->GetPathName() : FString()) .DisplayUseSelected(true) .OnObjectChanged(this, &FActionMappingsNodeBuilderEx::OnActionMappingActionChanged, MappingSet) ] ] + SHorizontalBox::Slot() .Padding(ActionMappingDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ AddButton ] + SHorizontalBox::Slot() .Padding(ActionMappingDetails::InputConstants::PropertyPadding) .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() [ RemoveButton ] ] .DragDropHandler(MakeShared<FInputGroupedMappingIndexDragDropHandler>(&GroupedMappings[Index], Index, this))
515   Цикл — for (int32 MappingIndex = 0; MappingIndex < MappingSet.Mappings.Num(); ++MappingIndex)
517     Вызывает ActionMappingGroup.AddPropertyRow(MappingSet.Mappings[MappingIndex]) .ShowPropertyButtons(false) .DragDropHandler(MakeShared<FInputMappingIndexDragDropHandler>(&GroupedMappings[Index], GlobalIndex, this))
521     Операция — ++GlobalIndex
```

<a id="sym-186779"></a>

## FActionMappingsNodeBuilderEx::AddActionMappingButton_OnClick

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 526 · function

```
void FActionMappingsNodeBuilderEx::AddActionMappingButton_OnClick()
```

AST · строки 526–548

```
528 Объявляет — static const FName BaseActionMappingName(*LOCTEXT("NewActionMappingName", "NewActionMapping").ToString());
529 Объявляет — static int32 NewMappingCount = 0;
530 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddActionMapping_Transaction", "Add Action Mapping"));
532 Объявляет — TArray<UObject*> OuterObjects;
533 Вызывает ActionMappingsPropertyHandle->GetOuterObjects(OuterObjects)
535 Если (OuterObjects.Num() == 1)
537   Объявляет — UInputMappingContext* InputContext = CastChecked<UInputMappingContext>(OuterObjects[0]);
538   Вызывает InputContext->Modify()
539   Вызывает ActionMappingsPropertyHandle->NotifyPreChange()
541   Вызывает DelayedGroupExpansionStates.Emplace(nullptr, true)
543   Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = ActionMappingsPropertyHandle->AsArray();
544   Объявляет — const FPropertyHandleItemAddResult Res = ArrayHandle->AddItem();
546   Вызывает ActionMappingsPropertyHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
```

<a id="sym-186780"></a>

## FActionMappingsNodeBuilderEx::ClearActionMappingButton_OnClick

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 550 · function

```
void FActionMappingsNodeBuilderEx::ClearActionMappingButton_OnClick()
```

AST · строки 550–553

```
552 Вызывает ActionMappingsPropertyHandle->AsArray()->EmptyArray()
```

<a id="sym-186781"></a>

## FActionMappingsNodeBuilderEx::OnActionMappingActionChanged

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 555 · function

```
void FActionMappingsNodeBuilderEx::OnActionMappingActionChanged(const FAssetData & AssetData,const ActionMappingDetails::FMappingSet MappingSet)
```

AST · строки 555–611

```
557 Объявляет — const FScopedTransaction Transaction(LOCTEXT("SwitchActionMapping_Transaction", "Switch Action Mapping"));
559 Объявляет — const UInputAction* SelectedAction = Cast<const UInputAction>(AssetData.GetAsset());
561 Объявляет — const UObject* CurrentAction = nullptr;
562 Если (MappingSet.Mappings.Num() > 0)
564   Вызывает MappingSet.Mappings[0]->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, Action))->GetValue(CurrentAction)
567 Если (SelectedAction != CurrentAction)
573   Объявляет — bool bHasExistingAction = false;
575   Цикл — for (int32 Index = 0; Index < MappingSet.Mappings.Num(); ++Index)
577     Объявляет — const UObject* Action;
578     Вызывает MappingSet.Mappings[Index]->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, Action))->GetValue(Action)
579     Если (Action == SelectedAction)
581       Записывает в bHasExistingAction значение true
582       Выходит из ближайшего цикла или switch — break;
586   Если (bHasExistingAction)
588     Объявляет — FFormatNamedArguments Args;
589     Вызывает Args.Add(TEXT("ExistingAction"), FText::FromString(*GetNameSafe(SelectedAction)))
590     Объявляет — const FText NotifText = FText::Format(LOCTEXT("CombiningInputActionMappings_Notif", "'{ExistingAction}' already has mappings in this context, combining them!"), Args);
592     Объявляет — FNotificationInfo Notif(NotifText);
593     Записывает в Notif.ExpireDuration значение 3.0f
594     Вызывает FSlateNotificationManager::Get().AddNotification(Notif)
598   Цикл — for (int32 Index = 0; Index < MappingSet.Mappings.Num(); ++Index)
600     Вызывает MappingSet.Mappings[Index]->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, Action))->SetValue(SelectedAction)
603   Если (MappingSet.DetailGroup)
605     Вызывает DelayedGroupExpansionStates.Emplace(SelectedAction, MappingSet.DetailGroup->GetExpansionState())
608     Вызывает MappingSet.DetailGroup->ToggleExpansion(false)
```

<a id="sym-186782"></a>

## FActionMappingsNodeBuilderEx::AddActionMappingToGroupButton_OnClick

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 613 · function

```
void FActionMappingsNodeBuilderEx::AddActionMappingToGroupButton_OnClick(const ActionMappingDetails::FMappingSet MappingSet)
```

AST · строки 613–641

```
615 Объявляет — const FScopedTransaction Transaction(LOCTEXT("AddActionMappingToGroup_Transaction", "Add a control binding to the Action Mapping"));
617 Объявляет — TArray<UObject*> OuterObjects;
618 Вызывает ActionMappingsPropertyHandle->GetOuterObjects(OuterObjects)
620 Если (OuterObjects.Num() == 1)
622   Объявляет — UInputMappingContext* InputContext = CastChecked<UInputMappingContext>(OuterObjects[0]);
623   Вызывает InputContext->Modify()
624   Вызывает ActionMappingsPropertyHandle->NotifyPreChange()
626   Вызывает DelayedGroupExpansionStates.Emplace(MappingSet.SharedAction, true)
632   Объявляет — TSharedPtr<IPropertyHandleArray> ArrayHandle = ActionMappingsPropertyHandle->AsArray();
633   Объявляет — const FPropertyHandleItemAddResult Res = ArrayHandle->AddItem();
636   Объявляет — TSharedPtr<IPropertyHandle> NewMappingInputActionProperty = ArrayHandle->GetElement(Res.GetIndex())->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, Action));
637   Вызывает NewMappingInputActionProperty->SetValue(MappingSet.SharedAction)
639   Вызывает ActionMappingsPropertyHandle->NotifyPostChange(EPropertyChangeType::ArrayAdd)
```

<a id="sym-186783"></a>

## FActionMappingsNodeBuilderEx::RemoveActionMappingGroupButton_OnClick

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 643 · function

```
void FActionMappingsNodeBuilderEx::RemoveActionMappingGroupButton_OnClick(const ActionMappingDetails::FMappingSet MappingSet)
```

AST · строки 643–660

```
645 Объявляет — const FScopedTransaction Transaction(LOCTEXT("RemoveActionMappingGroup_Transaction", "Remove Action Mapping and all control bindings"));
647 Объявляет — TSharedPtr<IPropertyHandleArray> ActionMappingsArrayHandle = ActionMappingsPropertyHandle->AsArray();
649 Объявляет — TArray<int32> SortedIndices;
650 Цикл — for (int32 Index = 0; Index < MappingSet.Mappings.Num(); ++Index)
652   Вызывает SortedIndices.AddUnique(MappingSet.Mappings[Index]->GetIndexInArray())
654 Вызывает SortedIndices.Sort()
656 Цикл — for (int32 Index = SortedIndices.Num() - 1; Index >= 0; --Index)
658   Вызывает ActionMappingsArrayHandle->DeleteItem(SortedIndices[Index])
```

<a id="sym-186784"></a>

## FActionMappingsNodeBuilderEx::GroupsRequireRebuild

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 662 · function

```
bool FActionMappingsNodeBuilderEx::GroupsRequireRebuild() const
```

AST · строки 662–684

```
665 Если (!ActionsBeingRenamed.IsEmpty())
667   Возвращает true
670 Цикл — for (int32 GroupIndex = 0; GroupIndex < GroupedMappings.Num(); ++GroupIndex)
672   Объявляет — const ActionMappingDetails::FMappingSet& MappingSet = GroupedMappings[GroupIndex];
673   Цикл — for (int32 MappingIndex = 0; MappingIndex < MappingSet.Mappings.Num(); ++MappingIndex)
675     Объявляет — const UObject* Action;
676     Вызывает MappingSet.Mappings[MappingIndex]->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, Action))->GetValue(Action)
677     Если (MappingSet.SharedAction != Action)
679       Возвращает true
683 Возвращает false
```

<a id="sym-186785"></a>

## FActionMappingsNodeBuilderEx::RebuildGroupedMappings

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 686 · function

```
void FActionMappingsNodeBuilderEx::RebuildGroupedMappings()
```

AST · строки 686–721

```
688 Вызывает GroupedMappings.Empty()
689 Вызывает ActionsBeingRenamed.Empty()
691 Объявляет — TSharedPtr<IPropertyHandleArray> ActionMappingsArrayHandle = ActionMappingsPropertyHandle->AsArray();
693 Объявляет — uint32 NumMappings;
694 Вызывает ActionMappingsArrayHandle->GetNumElements(NumMappings)
695 Цикл — for (uint32 Index = 0; Index < NumMappings; ++Index)
697   Объявляет — TSharedRef<IPropertyHandle> ActionMapping = ActionMappingsArrayHandle->GetElement(Index);
698   Объявляет — const UObject* Action;
699   Объявляет — FPropertyAccess::Result Result = ActionMapping->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, Action))->GetValue(Action);
701   Если (Result == FPropertyAccess::Success)
703     Объявляет — int32 FoundIndex = INDEX_NONE;
704     Цикл — for (int32 GroupIndex = 0; GroupIndex < GroupedMappings.Num(); ++GroupIndex)
706       Если (GroupedMappings[GroupIndex].SharedAction == Action)
708         Записывает в FoundIndex значение GroupIndex
709         Выходит из ближайшего цикла или switch — break;
712     Если (FoundIndex == INDEX_NONE)
714       Записывает в FoundIndex значение GroupedMappings.Num()
715       Вызывает GroupedMappings.AddZeroed()
716       Записывает в GroupedMappings[FoundIndex].SharedAction значение Cast<const UInputAction>(Action)
718     Вызывает GroupedMappings[FoundIndex].Mappings.Add(ActionMapping)
```

<a id="sym-186786"></a>

## FActionMappingsNodeBuilderEx::HandleDelayedGroupExpansion

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.cpp, строка 723 · function

```
void FActionMappingsNodeBuilderEx::HandleDelayedGroupExpansion()
```

AST · строки 723–740

```
725 Если (DelayedGroupExpansionStates.Num() > 0)
727   Перебор — for (auto GroupState : DelayedGroupExpansionStates)
729     Перебор — for (auto& MappingSet : GroupedMappings)
731       Если (MappingSet.SharedAction == GroupState.Key)
733         Вызывает MappingSet.DetailGroup->ToggleExpansion(GroupState.Value)
734         Выходит из ближайшего цикла или switch — break;
738   Вызывает DelayedGroupExpansionStates.Empty()
```

<a id="sym-186787"></a>

## FActionMappingsNodeBuilderEx::FActionMappingsNodeBuilderEx

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 36 · prototype

```
FActionMappingsNodeBuilderEx::FActionMappingsNodeBuilderEx(const TSharedPtr<IPropertyHandle> & InPropertyHandle)
```

[Разбор связанной реализации](symbols-0187.md#sym-186752)

<a id="sym-186788"></a>

## FActionMappingsNodeBuilderEx::SetOnRebuildChildren

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 40 · function

```
void FActionMappingsNodeBuilderEx::SetOnRebuildChildren(FSimpleDelegate InOnRebuildChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRebuildChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–40

```
40 Записывает в OnRebuildChildren значение InOnRebuildChildren
```

<a id="sym-186789"></a>

## FActionMappingsNodeBuilderEx::RequiresTick

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 41 · function

```
bool FActionMappingsNodeBuilderEx::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 41–41

```
41 Возвращает true
```

<a id="sym-186790"></a>

## FActionMappingsNodeBuilderEx::Tick

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 42 · prototype

```
void FActionMappingsNodeBuilderEx::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0187.md#sym-186754)

<a id="sym-186791"></a>

## FActionMappingsNodeBuilderEx::GenerateHeaderRowContent

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 43 · prototype

```
void FActionMappingsNodeBuilderEx::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0187.md#sym-186774)

<a id="sym-186792"></a>

## FActionMappingsNodeBuilderEx::GenerateChildContent

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 44 · prototype

```
void FActionMappingsNodeBuilderEx::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0187.md#sym-186778)

<a id="sym-186793"></a>

## FActionMappingsNodeBuilderEx::InitiallyCollapsed

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 45 · function

```
bool FActionMappingsNodeBuilderEx::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-186794"></a>

## FActionMappingsNodeBuilderEx::GetName

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 46 · function

```
FName FActionMappingsNodeBuilderEx::GetName() const
```

AST · строки 46–46

```
46 Возвращает FName(TEXT("ActionMappings"))
```

<a id="sym-186795"></a>

## FActionMappingsNodeBuilderEx::GetNumGroupedMappings

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 48 · prototype

```
int32 FActionMappingsNodeBuilderEx::GetNumGroupedMappings() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186755)

<a id="sym-186796"></a>

## FActionMappingsNodeBuilderEx::GetNumMappings

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 49 · prototype

```
int32 FActionMappingsNodeBuilderEx::GetNumMappings() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186756)

<a id="sym-186797"></a>

## FActionMappingsNodeBuilderEx::ReorderMappings

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 56 · prototype

```
void FActionMappingsNodeBuilderEx::ReorderMappings(int32 OriginalIndex,int32 NewIndex,EReorderMode ReorderMode)
```

[Разбор связанной реализации](symbols-0187.md#sym-186757)

<a id="sym-186798"></a>

## FActionMappingsNodeBuilderEx::AddActionMappingButton_OnClick

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 58 · prototype

```
void FActionMappingsNodeBuilderEx::AddActionMappingButton_OnClick()
```

[Разбор связанной реализации](symbols-0187.md#sym-186779)

<a id="sym-186799"></a>

## FActionMappingsNodeBuilderEx::ClearActionMappingButton_OnClick

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 59 · prototype

```
void FActionMappingsNodeBuilderEx::ClearActionMappingButton_OnClick()
```

[Разбор связанной реализации](symbols-0187.md#sym-186780)

<a id="sym-186800"></a>

## FActionMappingsNodeBuilderEx::OnActionMappingActionChanged

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 60 · prototype

```
void FActionMappingsNodeBuilderEx::OnActionMappingActionChanged(const FAssetData & AssetData,const ActionMappingDetails::FMappingSet MappingSet)
```

[Разбор связанной реализации](symbols-0187.md#sym-186781)

<a id="sym-186801"></a>

## FActionMappingsNodeBuilderEx::AddActionMappingToGroupButton_OnClick

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 61 · prototype

```
void FActionMappingsNodeBuilderEx::AddActionMappingToGroupButton_OnClick(const ActionMappingDetails::FMappingSet MappingSet)
```

[Разбор связанной реализации](symbols-0187.md#sym-186782)

<a id="sym-186802"></a>

## FActionMappingsNodeBuilderEx::RemoveActionMappingGroupButton_OnClick

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 62 · prototype

```
void FActionMappingsNodeBuilderEx::RemoveActionMappingGroupButton_OnClick(const ActionMappingDetails::FMappingSet MappingSet)
```

[Разбор связанной реализации](symbols-0187.md#sym-186783)

<a id="sym-186803"></a>

## FActionMappingsNodeBuilderEx::GroupsRequireRebuild

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 64 · prototype

```
bool FActionMappingsNodeBuilderEx::GroupsRequireRebuild() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186784)

<a id="sym-186804"></a>

## FActionMappingsNodeBuilderEx::RebuildGroupedMappings

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 65 · prototype

```
void FActionMappingsNodeBuilderEx::RebuildGroupedMappings()
```

[Разбор связанной реализации](symbols-0187.md#sym-186785)

<a id="sym-186805"></a>

## FActionMappingsNodeBuilderEx::RebuildChildren

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 66 · function

```
void FActionMappingsNodeBuilderEx::RebuildChildren()
```

Передаёт управление OnRebuildChildren.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает OnRebuildChildren.ExecuteIfBound()
```

<a id="sym-186806"></a>

## FActionMappingsNodeBuilderEx::HandleDelayedGroupExpansion

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 71 · prototype

```
void FActionMappingsNodeBuilderEx::HandleDelayedGroupExpansion()
```

[Разбор связанной реализации](symbols-0187.md#sym-186786)

Комментарий исходника

```
Makes sure that groups have their expansion set after any rebuilding
```

<a id="sym-186807"></a>

## FActionMappingsNodeBuilderEx::CanAddNewActionMapping

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 74 · prototype

```
bool FActionMappingsNodeBuilderEx::CanAddNewActionMapping() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186775)

Комментарий исходника

```
Returns true if the "Adds Action Mapping" button can be pressed
```

<a id="sym-186808"></a>

## FActionMappingsNodeBuilderEx::GetAddNewActionTooltip

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 77 · prototype

```
FText FActionMappingsNodeBuilderEx::GetAddNewActionTooltip() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186776)

Комментарий исходника

```
The tooltip attribute for the "Adds Action Mapping" button
```

<a id="sym-186809"></a>

## FActionMappingsNodeBuilderEx::OnAssetRenamed

Plugins/EnhancedInput/Source/InputEditor/Private/ActionMappingDetails.h, строка 83 · prototype

```
void FActionMappingsNodeBuilderEx::OnAssetRenamed(const FAssetData & AssetData,const FString & OldName)
```

[Разбор связанной реализации](symbols-0187.md#sym-186777)

Комментарий исходника

```
Called by the asset registry when an asset is renamed. Replaces any references to the old Input Action with
the new one
```

<a id="sym-186810"></a>

## MenuExtension::InputAction::GetCreateContextFromActionsMenu

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputAction.cpp, строка 16 · function

```
void MenuExtension::InputAction::GetCreateContextFromActionsMenu(const FToolMenuContext & InContext)
```

AST · строки 16–60

```
18 Объявляет — const UContentBrowserAssetContextMenuContext* CBContext = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InContext);
19 Если (CBContext == nullptr)
21   Завершает вызов без значения
24 Объявляет — TArray<UInputAction*> Actions = CBContext->LoadSelectedObjects<UInputAction>();
25 Если (Actions.IsEmpty())
27   Завершает вызов без значения
30 Объявляет — static const FString MappingContextPrefix(TEXT("IMC_"));
31 Объявляет — static const FString ActionPrefixToIgnore(TEXT("IA_"));
33 Если (UInputAction* FirstIA = Actions[0])
35   Объявляет — FString EffectiveIMCName = FirstIA->GetName();
36   Вызывает EffectiveIMCName.RemoveFromStart(ActionPrefixToIgnore)
38   Вызывает EffectiveIMCName.InsertAt(0, MappingContextPrefix)
40   Объявляет — const FString ActionPathName = FirstIA->GetOutermost()->GetPathName();
41   Объявляет — const FString LongPackagePath = FPackageName::GetLongPackagePath(ActionPathName);
42   Объявляет — const FString NewIMCDefaultPath = LongPackagePath / EffectiveIMCName;
44   Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::GetModuleChecked<FAssetToolsModule>("AssetTools");
45   Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
48   Объявляет — FString AssetName;
49   Объявляет — FString DefaultSuffix;
50   Объявляет — FString PackageName;
51   Вызывает AssetToolsModule.Get().CreateUniqueAssetName(NewIMCDefaultPath, DefaultSuffix, /*out*/ PackageName, /*out*/ AssetName)
52   Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
55   Объявляет — UInputMappingContext_Factory* IMCFactory = NewObject<UInputMappingContext_Factory>();
56   Объявляет — const TArray<TWeakObjectPtr<UInputAction>> WeakActionsPointers(Actions);
57   Вызывает IMCFactory->SetInitialActions(WeakActionsPointers)
58   Вызывает ContentBrowserModule.Get().CreateNewAsset(AssetName, PackagePath, UInputMappingContext::StaticClass(), IMCFactory)
```

<a id="sym-186811"></a>

## MenuExtension::InputAction::__anonf62be1a20102

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputAction.cpp, строка 63 · function

```
MenuExtension::InputAction::__anonf62be1a20102
```

Лямбда AST · строки 63–99

```
62 Захват лямбды — []
64 Вызывает UToolMenus::RegisterStartupCallback(FSimpleMulticastDelegate::FDelegate::CreateLambda([]() { FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME); // Input Action Action Registration { UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UInputAction::StaticClass()); FToolMenuSection& InputSection = Menu->FindOrAddSection("GetAssetActions"); InputSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (Context->SelectedAssets.Num() > 0) { const FAssetData& AssetData = Context->SelectedAssets[0]; if (AssetData.AssetClassPath == UInputAction::StaticClass()->GetClassPathName()) { // Create Context From Selection { const TAttribute<FText> Label = LOCTEXT("InputAction_CreateContextFromSelection", "Create an Input Mapping Context"); const TAttribute<FText> ToolTip = LOCTEXT("InputAction_CreateContextFromSelectionTooltip", "Create an Input Mapping Context that is filled with the selected Input Actions."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.InputMappingContext"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&GetCreateContextFromActionsMenu); InSection.AddMenuEntry("InputAction_CreateContextFromSelection", Label, ToolTip, Icon, UIAction); } } } } })); } }))
```

<a id="sym-186812"></a>

## MenuExtension::InputAction::__anonf62be1a20102::__anonf62be1a20202

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputAction.cpp, строка 65 · function

```
MenuExtension::InputAction::__anonf62be1a20102::__anonf62be1a20202()
```

Лямбда AST · строки 65–98

```
64 Захват лямбды — []
66 Объявляет — FToolMenuOwnerScoped OwnerScoped(UE_MODULE_NAME);
70 Объявляет — UToolMenu* Menu = UE::ContentBrowser::ExtendToolMenu_AssetContextMenu(UInputAction::StaticClass());
72 Объявляет — FToolMenuSection& InputSection = Menu->FindOrAddSection("GetAssetActions");
74 Вызывает InputSection.AddDynamicEntry(NAME_None, FNewToolMenuSectionDelegate::CreateLambda([](FToolMenuSection& InSection) { if (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection)) { if (Context->SelectedAssets.Num() > 0) { const FAssetData& AssetData = Context->SelectedAssets[0]; if (AssetData.AssetClassPath == UInputAction::StaticClass()->GetClassPathName()) { // Create Context From Selection { const TAttribute<FText> Label = LOCTEXT("InputAction_CreateContextFromSelection", "Create an Input Mapping Context"); const TAttribute<FText> ToolTip = LOCTEXT("InputAction_CreateContextFromSelectionTooltip", "Create an Input Mapping Context that is filled with the selected Input Actions."); const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.InputMappingContext"); FToolUIAction UIAction; UIAction.ExecuteAction = FToolMenuExecuteAction::CreateStatic(&GetCreateContextFromActionsMenu); InSection.AddMenuEntry("InputAction_CreateContextFromSelection", Label, ToolTip, Icon, UIAction); } } } } }))
```

<a id="sym-186813"></a>

## MenuExtension::InputAction::__anonf62be1a20102::__anonf62be1a20202::__anonf62be1a20302

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputAction.cpp, строка 75 · function

```
MenuExtension::InputAction::__anonf62be1a20102::__anonf62be1a20202::__anonf62be1a20302(FToolMenuSection& InSection)
```

Лямбда AST · строки 75–96

```
74 Захват лямбды — []
76 Если (const UContentBrowserAssetContextMenuContext* Context = UContentBrowserAssetContextMenuContext::FindContextWithAssets(InSection))
78   Если (Context->SelectedAssets.Num() > 0)
80     Объявляет — const FAssetData& AssetData = Context->SelectedAssets[0];
81     Если (AssetData.AssetClassPath == UInputAction::StaticClass()->GetClassPathName())
85       Объявляет — const TAttribute<FText> Label = LOCTEXT("InputAction_CreateContextFromSelection", "Create an Input Mapping Context");
86       Объявляет — const TAttribute<FText> ToolTip = LOCTEXT("InputAction_CreateContextFromSelectionTooltip", "Create an Input Mapping Context that is filled with the selected Input Actions.");
87       Объявляет — const FSlateIcon Icon = FSlateIcon(FAppStyle::GetAppStyleSetName(), "ClassIcon.InputMappingContext");
89       Объявляет — FToolUIAction UIAction;
90       Записывает в UIAction.ExecuteAction значение FToolMenuExecuteAction::CreateStatic(&GetCreateContextFromActionsMenu)
91       Вызывает InSection.AddMenuEntry("InputAction_CreateContextFromSelection", Label, ToolTip, Icon, UIAction)
```

<a id="sym-186814"></a>

## UAssetDefinition_InputAction::GetAssetDisplayName

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputAction.h, строка 14 · function

```
FText UAssetDefinition_InputAction::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_InputAction", "Input Action". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_InputAction", "Input Action")
```

<a id="sym-186815"></a>

## UAssetDefinition_InputAction::GetAssetColor

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputAction.h, строка 15 · function

```
FLinearColor UAssetDefinition_InputAction::GetAssetColor() const
```

Возвращает результат FColor с аргументами 127, 255, 255. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(127, 255, 255)
```

<a id="sym-186816"></a>

## UAssetDefinition_InputAction::GetAssetDescription

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputAction.h, строка 16 · function

```
FText UAssetDefinition_InputAction::GetAssetDescription(const FAssetData & AssetData) const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_InputActionDesc", "Represents an abstract game action that can be mapped to arbitrary hardware input devices.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_InputActionDesc", "Represents an abstract game action that can be mapped to arbitrary hardware input devices.")
```

<a id="sym-186817"></a>

## UAssetDefinition_InputAction::GetAssetClass

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputAction.h, строка 17 · function

```
TSoftClassPtr<UObject> UAssetDefinition_InputAction::GetAssetClass() const
```

Возвращает результат UInputAction::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает UInputAction::StaticClass()
```

<a id="sym-186818"></a>

## UAssetDefinition_InputAction::GetAssetCategories

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputAction.h, строка 18 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_InputAction::GetAssetCategories() const
```

AST · строки 18–22

```
20 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Input, NSLOCTEXT("AssetDefinition", "AssetDefinition_InputActionSubMenu", "Enhanced Input"), ECategoryMenuType::Section) };
21 Возвращает Categories
```

<a id="sym-186819"></a>

## UAssetDefinition_InputMappingContext::GetAssetDisplayName

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputMappingContext.h, строка 14 · function

```
FText UAssetDefinition_InputMappingContext::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_InputMappingContext", "Input Mapping Context". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–14

```
14 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_InputMappingContext", "Input Mapping Context")
```

<a id="sym-186820"></a>

## UAssetDefinition_InputMappingContext::GetAssetColor

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputMappingContext.h, строка 15 · function

```
FLinearColor UAssetDefinition_InputMappingContext::GetAssetColor() const
```

Возвращает результат FColor с аргументами 255, 255, 127. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–15

```
15 Возвращает FColor(255, 255, 127)
```

<a id="sym-186821"></a>

## UAssetDefinition_InputMappingContext::GetAssetDescription

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputMappingContext.h, строка 16 · function

```
FText UAssetDefinition_InputMappingContext::GetAssetDescription(const FAssetData & AssetData) const
```

Возвращает результат NSLOCTEXT с аргументами "AssetDefinition", "AssetDefinition_InputMappingContextDesc", "A collection of device input to action mappings.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–16

```
16 Возвращает NSLOCTEXT("AssetDefinition", "AssetDefinition_InputMappingContextDesc", "A collection of device input to action mappings.")
```

<a id="sym-186822"></a>

## UAssetDefinition_InputMappingContext::GetAssetClass

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputMappingContext.h, строка 17 · function

```
TSoftClassPtr<UObject> UAssetDefinition_InputMappingContext::GetAssetClass() const
```

Возвращает результат UInputMappingContext::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–17

```
17 Возвращает UInputMappingContext::StaticClass()
```

<a id="sym-186823"></a>

## UAssetDefinition_InputMappingContext::GetAssetCategories

Plugins/EnhancedInput/Source/InputEditor/Private/AssetDefinition_InputMappingContext.h, строка 18 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_InputMappingContext::GetAssetCategories() const
```

AST · строки 18–22

```
20 Объявляет — static const FAssetCategoryPath Categories[] = { FAssetCategoryPath(EAssetCategoryPaths::Input, NSLOCTEXT("AssetDefinition", "AssetDefinition_InputMappingContextSubMenu", "Enhanced Input"), ECategoryMenuType::Section) };
21 Возвращает Categories
```

<a id="sym-186824"></a>

## GetActionKeyMapping

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 32 · function

```
const FEnhancedActionKeyMapping * GetActionKeyMapping(TSharedPtr<IPropertyHandle> MappingPropertyHandle)
```

AST · строки 32–44

```
34 Если (MappingPropertyHandle->IsValidHandle())
36   Объявляет — void* Data = nullptr;
37   Если (MappingPropertyHandle->GetValueData(Data) != FPropertyAccess::Fail)
39     Возвращает static_cast<FEnhancedActionKeyMapping*>(Data)
43 Возвращает nullptr
```

<a id="sym-186825"></a>

## FEnhancedActionMappingCustomization::CustomizeHeader

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 46 · function

```
void FEnhancedActionMappingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST с фрагментами · строки 46–73

```
48 Записывает в MappingPropertyHandle значение PropertyHandle
51 Объявляет — TSharedPtr<IPropertyHandle> KeyHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, Key));
52 Объявляет — TSharedPtr<IPropertyHandle> TriggersHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, Triggers));
54 Вызывает TriggersHandle->SetOnPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FEnhancedActionMappingCustomization::OnTriggersChanged))
55 Вызывает TriggersHandle->SetOnChildPropertyValueChanged(FSimpleDelegate::CreateSP(this, &FEnhancedActionMappingCustomization::OnTriggersChanged))
56 Объявляет — TSharedRef<SWidget> RemoveButton = PropertyCustomizationHelpers::MakeDeleteButton(FSimpleDelegate::CreateSP(this, &FEnhancedActionMappingCustomization::RemoveMappingButton_OnClick), LOCTEXT("RemoveMappingToolTip", "Remove Mapping"));
60 Записывает в KeyStructInstance значение FKeyStructCustomization::MakeInstance()
64 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bContainsComboTrigger = DoesTriggerArrayContainCombo();
66 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // Pass our header row into the key struct customizeheader method so it populates our row with the key struct header KeyStructCustomization = StaticCastSharedPtr<FKeyStructCustomization>(KeyStructInstance);
69 Вызывает KeyStructCustomization->SetDefaultKeyName("ComboKey")
70 Вызывает KeyStructCustomization->SetDisabledKeySelectorToolTip(LOCTEXT("DisabledSelectorComboToolTip", "A Combo Trigger isn't triggered through a key so Key Selection has been disabled."))
71 Вызывает KeyStructCustomization->SetEnableKeySelector(!bContainsComboTrigger)
72 Вызывает KeyStructCustomization->CustomizeHeaderOnlyWithButton(KeyHandle.ToSharedRef(), HeaderRow, CustomizationUtils, RemoveButton)
```

<a id="sym-186826"></a>

## FEnhancedActionMappingCustomization::AddInputActionProperties

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 75 · function

```
void FEnhancedActionMappingCustomization::AddInputActionProperties(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder)
```

AST · строки 75–125

```
77 Если (const FEnhancedActionKeyMapping* ActionKeyMapping = GetActionKeyMapping(PropertyHandle))
80   Если (ActionKeyMapping->Action)
83     Объявляет — const UInputAction* InputActionPtr = ActionKeyMapping->Action;
84     Объявляет — UInputAction* InputAction = const_cast<UInputAction*>(InputActionPtr);
85     Объявляет — TArray<UObject*> ActionsAsUObjects { InputAction };
87     Если (IDetailPropertyRow* InputActionTriggersRow = ChildBuilder.AddExternalObjectProperty(ActionsAsUObjects, GET_MEMBER_NAME_CHECKED(UInputAction, Triggers)))
89       Записывает в InputActionTriggersPropertyRow значение InputActionTriggersRow
90       Вызывает InputActionTriggersRow->DisplayName(LOCTEXT("InputActionTriggersDisplayName", "Triggers From Input Action"))
91       Вызывает InputActionTriggersRow->ToolTip(FText::Format(LOCTEXT("InputActionTriggersToolTip", "Triggers from the {0} Input Action"), FText::FromName(ActionKeyMapping->Action.GetFName())))
92       Вызывает InputActionTriggersRow->IsEnabled(false)
93       Вызывает InputAction->OnTriggersChanged.AddSP(this, &FEnhancedActionMappingCustomization::OnInputActionTriggersChanged)
96       Если (ActionKeyMapping->Action->Triggers.IsEmpty())
98         Вызывает InputActionTriggersRow->Visibility(EVisibility::Hidden)
100       Иначе
102         Вызывает InputActionTriggersRow->Visibility(EVisibility::Visible)
105     Если (IDetailPropertyRow* InputActionModifiersRow = ChildBuilder.AddExternalObjectProperty(ActionsAsUObjects, GET_MEMBER_NAME_CHECKED(UInputAction, Modifiers)))
107       Записывает в InputActionModifiersPropertyRow значение InputActionModifiersRow
108       Вызывает InputActionModifiersRow->DisplayName(LOCTEXT("InputActionModifiersDisplayName", "Modifiers From Input Action"))
109       Вызывает InputActionModifiersRow->ToolTip(FText::Format(LOCTEXT("InputActionModifiersToolTip", "Modifiers from the {0} Input Action"), FText::FromName(ActionKeyMapping->Action.GetFName())))
110       Вызывает InputActionModifiersRow->IsEnabled(false)
111       Вызывает InputAction->OnModifiersChanged.AddSP(this, &FEnhancedActionMappingCustomization::OnInputActionModifiersChanged)
114       Если (ActionKeyMapping->Action->Modifiers.IsEmpty())
116         Вызывает InputActionModifiersRow->Visibility(EVisibility::Hidden)
118       Иначе
120         Вызывает InputActionModifiersRow->Visibility(EVisibility::Visible)
```

<a id="sym-186827"></a>

## FEnhancedActionMappingCustomization::CustomizeChildren

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 127 · function

```
void FEnhancedActionMappingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 127–140

```
129 Объявляет — TSharedPtr<IPropertyHandle> TriggersHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, Triggers));
130 Объявляет — TSharedPtr<IPropertyHandle> ModifiersHandle = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, Modifiers));
131 Объявляет — TSharedPtr<IPropertyHandle> SettingBehavior = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, SettingBehavior));
132 Объявляет — TSharedPtr<IPropertyHandle> PlayerMappableKeySettings = PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FEnhancedActionKeyMapping, PlayerMappableKeySettings));
135 Вызывает ChildBuilder.AddProperty(TriggersHandle.ToSharedRef())
136 Вызывает ChildBuilder.AddProperty(ModifiersHandle.ToSharedRef())
137 Вызывает AddInputActionProperties(PropertyHandle, ChildBuilder)
138 Вызывает ChildBuilder.AddProperty(SettingBehavior.ToSharedRef())
139 Вызывает ChildBuilder.AddProperty(PlayerMappableKeySettings.ToSharedRef())
```

<a id="sym-186828"></a>

## FEnhancedActionMappingCustomization::RemoveMappingButton_OnClick

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 142 · function

```
void FEnhancedActionMappingCustomization::RemoveMappingButton_OnClick() const
```

AST · строки 142–151

```
144 Если (MappingPropertyHandle->IsValidHandle())
146   Объявляет — const TSharedPtr<IPropertyHandle> ParentHandle = MappingPropertyHandle->GetParentHandle();
147   Объявляет — const TSharedPtr<IPropertyHandleArray> ParentArrayHandle = ParentHandle->AsArray();
149   Вызывает ParentArrayHandle->DeleteItem(MappingPropertyHandle->GetIndexInArray())
```

<a id="sym-186829"></a>

## FEnhancedActionMappingCustomization::OnTriggersChanged

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 153 · function

```
void FEnhancedActionMappingCustomization::OnTriggersChanged() const
```

AST с фрагментами · строки 153–169

```
155 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS const bool bContainsComboTrigger = DoesTriggerArrayContainCombo();
157 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS // if it is currently disabled and doesn't contain a combo now we should set the key to something other than ComboKey if (!KeyStructCustomization->GetEnableKeySelector() && !bContainsComboTrigger)
163 Вызывает KeyStructCustomization->SetKey(TEXT("None"))
166 Вызывает KeyStructCustomization->SetEnableKeySelector(!bContainsComboTrigger)
168 Вызывает KeyStructCustomization->SetDefaultKeyName(bContainsComboTrigger ? TEXT("ComboKey") : TEXT("None"))
```

<a id="sym-186830"></a>

## FEnhancedActionMappingCustomization::OnInputActionTriggersChanged

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 171 · function

```
void FEnhancedActionMappingCustomization::OnInputActionTriggersChanged() const
```

AST · строки 171–189

```
173 Если (const FEnhancedActionKeyMapping* ActionKeyMapping = GetActionKeyMapping(MappingPropertyHandle))
176   Если (ActionKeyMapping->Action && InputActionTriggersPropertyRow)
179     Если (!ActionKeyMapping->Action->Triggers.IsEmpty())
181       Вызывает InputActionTriggersPropertyRow->Visibility(EVisibility::Visible)
183     Иначе
185       Вызывает InputActionTriggersPropertyRow->Visibility(EVisibility::Hidden)
```

<a id="sym-186831"></a>

## FEnhancedActionMappingCustomization::OnInputActionModifiersChanged

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 191 · function

```
void FEnhancedActionMappingCustomization::OnInputActionModifiersChanged() const
```

AST · строки 191–209

```
193 Если (const FEnhancedActionKeyMapping* ActionKeyMapping = GetActionKeyMapping(MappingPropertyHandle))
196   Если (ActionKeyMapping->Action && InputActionModifiersPropertyRow)
199     Если (!ActionKeyMapping->Action->Modifiers.IsEmpty())
201       Вызывает InputActionModifiersPropertyRow->Visibility(EVisibility::Visible)
203     Иначе
205       Вызывает InputActionModifiersPropertyRow->Visibility(EVisibility::Hidden)
```

<a id="sym-186832"></a>

## FEnhancedActionMappingCustomization::DoesTriggerArrayContainCombo

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 212 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS bool FEnhancedActionMappingCustomization::DoesTriggerArrayContainCombo() const
```

AST · строки 212–238

```
214 Если (const FEnhancedActionKeyMapping* ActionKeyMapping = GetActionKeyMapping(MappingPropertyHandle))
217   Перебор — for (const TObjectPtr<UInputTrigger>& Trigger : ActionKeyMapping->Triggers)
219     Если (Trigger.IsA(UInputTriggerCombo::StaticClass()))
221       Возвращает true
225   Если (ActionKeyMapping->Action)
227     Перебор — for (const TObjectPtr<UInputTrigger>& Trigger : ActionKeyMapping->Action->Triggers)
229       Если (Trigger.IsA(UInputTriggerCombo::StaticClass()))
231         Возвращает true
237 Возвращает false
```

<a id="sym-186833"></a>

## FEnhancedInputDeveloperSettingsCustomization::MakeInstance

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 246 · function

```
TSharedRef<IDetailCustomization> FEnhancedInputDeveloperSettingsCustomization::MakeInstance()
```

AST · строки 246–250

```
248 Вызывает LLM_SCOPE_BYNAME(TEXT("EnhancedInput/Editor"))
249 Возвращает MakeShareable(new FEnhancedInputDeveloperSettingsCustomization())
```

<a id="sym-186834"></a>

## FEnhancedInputDeveloperSettingsCustomization::~FEnhancedInputDeveloperSettingsCustomization

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 252 · function

```
FEnhancedInputDeveloperSettingsCustomization::~FEnhancedInputDeveloperSettingsCustomization()
```

AST · строки 252–267

```
255 Если (FAssetRegistryModule* AssetRegistryModule = FModuleManager::GetModulePtr<FAssetRegistryModule>("AssetRegistry"))
257   Объявляет — IAssetRegistry* AssetRegistry = AssetRegistryModule->TryGet();
258   Если (AssetRegistry)
260     Вызывает AssetRegistry->OnAssetAdded().RemoveAll(this)
261     Вызывает AssetRegistry->OnAssetRemoved().RemoveAll(this)
262     Вызывает AssetRegistry->OnAssetRenamed().RemoveAll(this)
266 Записывает в CachedDetailBuilder значение nullptr
```

<a id="sym-186835"></a>

## FEnhancedInputDeveloperSettingsCustomization::CustomizeDetails

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 269 · function

```
void FEnhancedInputDeveloperSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

AST · строки 269–331

```
273 Вызывает DetailBuilder.EditCategory(UEnhancedInputDeveloperSettings::StaticClass()->GetFName(), FText::GetEmpty(), ECategoryPriority::Important)
275 Объявляет — static const FName TriggerCategoryName = TEXT("Trigger Default Values");
276 Объявляет — static const FName ModifierCategoryName = TEXT("Modifier Default Values");
278 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry"));
279 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
281 Объявляет — TArray<UObject*> ModifierCDOs;
282 Объявляет — TArray<UObject*> TriggerCDOs;
285 Объявляет — FARFilter Filter;
286 Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
287 Записывает в Filter.bRecursiveClasses значение true
288 Объявляет — TArray<FAssetData> BlueprintAssetData;
289 Вызывает AssetRegistry.GetAssets(Filter, BlueprintAssetData)
291 Объявляет — FName NativeParentClass(TEXT("NativeParentClass"));
292 Перебор — for (FAssetData& Asset : BlueprintAssetData)
294   Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = Asset.TagsAndValues.FindTag(NativeParentClass);
295   Если (Result.IsSet() && !ExcludedAssetNames.Contains(Asset.AssetName))
297     Объявляет — const FString ClassObjectPath = FPackageName::ExportTextPathToObjectPath(Result.GetValue());
298     Если (UClass* ParentClass = FindObjectSafe<UClass>(nullptr, *ClassObjectPath, EFindObjectFlags::ExactClass))
301       Если (ParentClass->IsChildOf(UInputModifier::StaticClass()))
303         Объявляет — UBlueprint* BP = CastChecked<UBlueprint>(Asset.GetAsset());
304         Вызывает ModifierCDOs.AddUnique(BP->GeneratedClass->GetDefaultObject())
306       Если (ParentClass->IsChildOf(UInputTrigger::StaticClass()))
308         Объявляет — UBlueprint* BP = CastChecked<UBlueprint>(Asset.GetAsset());
309         Вызывает TriggerCDOs.AddUnique(BP->GeneratedClass->GetDefaultObject())
316 Вызывает GatherNativeClassDetailsCDOs(UInputModifier::StaticClass(), ModifierCDOs)
317 Вызывает GatherNativeClassDetailsCDOs(UInputTrigger::StaticClass(), TriggerCDOs)
318 Вызывает ExcludedAssetNames.Reset()
321 Вызывает CustomizeCDOValues(DetailBuilder, ModifierCategoryName, ModifierCDOs)
322 Вызывает CustomizeCDOValues(DetailBuilder, TriggerCategoryName, TriggerCDOs)
325 Если (!AssetRegistry.OnAssetAdded().IsBoundToObject(this))
327   Вызывает AssetRegistry.OnAssetAdded().AddRaw(this, &FEnhancedInputDeveloperSettingsCustomization::OnAssetAdded)
328   Вызывает AssetRegistry.OnAssetRemoved().AddRaw(this, &FEnhancedInputDeveloperSettingsCustomization::OnAssetRemoved)
329   Вызывает AssetRegistry.OnAssetRenamed().AddRaw(this, &FEnhancedInputDeveloperSettingsCustomization::OnAssetRenamed)
```

<a id="sym-186836"></a>

## FEnhancedInputDeveloperSettingsCustomization::CustomizeCDOValues

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 333 · function

```
void FEnhancedInputDeveloperSettingsCustomization::CustomizeCDOValues(IDetailLayoutBuilder & DetailBuilder,const FName CategoryName,const TArray<UObject * > & ObjectsToCustomize)
```

AST · строки 333–359

```
335 Объявляет — IDetailCategoryBuilder& CategoryBuilder = DetailBuilder.EditCategory(CategoryName);
338 Перебор — for (UObject* CDO : ObjectsToCustomize)
340   Если (!ensure(CDO && CDO->IsTemplate()))
342     Переходит к следующей итерации — continue;
346   Объявляет — IDetailPropertyRow* Row = CategoryBuilder.AddExternalObjects({ CDO }, EPropertyLocation::Default, FAddPropertyParams().UniqueId(CDO->GetClass()->GetFName()));
348   Если (Row)
351     Операция — Row->CustomWidget() .NameContent() [ SNew(STextBlock) .Text(CDO->GetClass()->GetDisplayNameText()) ]
```

<a id="sym-186837"></a>

## FEnhancedInputDeveloperSettingsCustomization::CustomizeDetails

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 361 · function

```
void FEnhancedInputDeveloperSettingsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

AST · строки 361–365

```
363 Записывает в CachedDetailBuilder значение DetailBuilder
364 Вызывает CustomizeDetails(*DetailBuilder)
```

<a id="sym-186838"></a>

## FEnhancedInputDeveloperSettingsCustomization::GatherNativeClassDetailsCDOs

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 367 · function

```
void FEnhancedInputDeveloperSettingsCustomization::GatherNativeClassDetailsCDOs(UClass * Class,TArray<UObject * > & CDOs)
```

AST · строки 367–408

```
370 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
372   Если (!ClassIt->IsNative() || !ClassIt->IsChildOf(Class))
374     Переходит к следующей итерации — continue;
378   Если (ClassIt->HasAnyClassFlags(CLASS_Abstract | CLASS_HideDropDown | CLASS_Deprecated | CLASS_NewerVersionExists))
380     Переходит к следующей итерации — continue;
383   Вызывает CDOs.AddUnique(ClassIt->GetDefaultObject())
387 Вызывает CDOs.RemoveAll([Class](UObject* Object) { UClass* ObjectClass = Object->GetClass(); if (ObjectClass->GetMetaData(TEXT("NotInputConfigurable")).ToBool()) { return true; } while (ObjectClass) { for (FProperty* Property : TFieldRange<FProperty>(ObjectClass, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::ExcludeDeprecated)) { if (Property->HasAnyPropertyFlags(CPF_Config)) { return false; } } // Stop searching at the base type. We don't care about configurable properties lower than that. ObjectClass = ObjectClass != Class ? ObjectClass->GetSuperClass() : nullptr; } return true; })
```

<a id="sym-186839"></a>

## FEnhancedInputDeveloperSettingsCustomization::GatherNativeClassDetailsCDOs::__anona230f61e0102

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 387 · function

```
FEnhancedInputDeveloperSettingsCustomization::GatherNativeClassDetailsCDOs::__anona230f61e0102(UObject* Object)
```

Лямбда AST · строки 387–407

```
387 Захват лямбды — [Class]
388 Объявляет — UClass* ObjectClass = Object->GetClass();
389 Если (ObjectClass->GetMetaData(TEXT("NotInputConfigurable")).ToBool())
391   Возвращает true
393 Цикл с условием — while (ObjectClass)
395   Перебор — for (FProperty* Property : TFieldRange<FProperty>(ObjectClass, EFieldIteratorFlags::ExcludeSuper, EFieldIteratorFlags::ExcludeDeprecated))
397     Если (Property->HasAnyPropertyFlags(CPF_Config))
399       Возвращает false
404   Записывает в ObjectClass значение ObjectClass != Class ? ObjectClass->GetSuperClass() : nullptr
406 Возвращает true
```

<a id="sym-186840"></a>

## FEnhancedInputDeveloperSettingsCustomization::DoesClassHaveSubtypes

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 410 · function

```
bool FEnhancedInputDeveloperSettingsCustomization::DoesClassHaveSubtypes(UClass * Class)
```

AST · строки 410–459

```
413 Цикл — for (TObjectIterator<UClass> ClassIt; ClassIt; ++ClassIt)
416   Если (ClassIt->IsNative() && ClassIt->IsChildOf(Class))
419     Если (!ClassIt->HasAnyClassFlags(CLASS_Abstract | CLASS_HideDropDown | CLASS_Deprecated | CLASS_NewerVersionExists))
421       Объявляет — UObject* CDO = ClassIt->GetDefaultObject();
424       Если (CDO && CDO->GetClass() != Class)
426         Возвращает true
433 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(FName("AssetRegistry"));
434 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
436 Объявляет — FARFilter Filter;
437 Вызывает Filter.ClassPaths.Add(UBlueprint::StaticClass()->GetClassPathName())
438 Записывает в Filter.bRecursiveClasses значение true
439 Объявляет — TArray<FAssetData> BlueprintAssetData;
440 Вызывает AssetRegistry.GetAssets(Filter, BlueprintAssetData)
442 Перебор — for (FAssetData& Asset : BlueprintAssetData)
444   Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = Asset.TagsAndValues.FindTag(TEXT("NativeParentClass"));
445   Если (Result.IsSet() && !ExcludedAssetNames.Contains(Asset.AssetName))
447     Объявляет — const FString ClassObjectPath = FPackageName::ExportTextPathToObjectPath(Result.GetValue());
448     Если (UClass* ParentClass = FindObjectSafe<UClass>(nullptr, *ClassObjectPath, EFindObjectFlags::ExactClass))
450       Если (ParentClass->IsChildOf(Class))
452         Возвращает true
458 Возвращает false
```

<a id="sym-186841"></a>

## FEnhancedInputDeveloperSettingsCustomization::RebuildDetailsViewForAsset

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 461 · function

```
void FEnhancedInputDeveloperSettingsCustomization::RebuildDetailsViewForAsset(const FAssetData & AssetData,const bool bIsAssetBeingRemoved)
```

AST · строки 461–491

```
463 Вызывает LLM_SCOPE_BYNAME(TEXT("EnhancedInput/Editor"))
466 Если (AssetData.AssetClassPath == UBlueprint::StaticClass()->GetClassPathName())
469   Объявляет — FAssetDataTagMapSharedView::FFindTagResult Result = AssetData.TagsAndValues.FindTag(FBlueprintTags::NativeParentClassPath);
470   Если (Result.IsSet())
473     Объявляет — const FString ClassObjectPath = FPackageName::ExportTextPathToObjectPath(Result.GetValue());
474     Если (UClass* ParentClass = FindObjectSafe<UClass>(nullptr, *ClassObjectPath, EFindObjectFlags::ExactClass))
476       Если (ParentClass == UInputModifier::StaticClass() || ParentClass == UInputTrigger::StaticClass())
478         Если (bIsAssetBeingRemoved)
480           Вызывает ExcludedAssetNames.Add(AssetData.AssetName)
483         Если (IDetailLayoutBuilder* DetailBuilder = CachedDetailBuilder.Pin().Get())
485           Вызывает DetailBuilder->ForceRefreshDetails()
```

<a id="sym-186842"></a>

## FPlayerMappableKeyChildSettingsCustomization::MakeInstance

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 507 · function

```
TSharedRef<IPropertyTypeCustomization> FPlayerMappableKeyChildSettingsCustomization::MakeInstance()
```

AST · строки 507–510

```
509 Возвращает MakeShareable(new FPlayerMappableKeyChildSettingsCustomization())
```

<a id="sym-186843"></a>

## FPlayerMappableKeyChildSettingsCustomization::CustomizeHeader

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 512 · function

```
void FPlayerMappableKeyChildSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 512–526

```
514 Записывает в SettingsPropHandle значение PropertyHandle
515 Объявляет — UPlayerMappableKeySettings* Settings = GetSettingsObject();
517 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
522 Операция — HeaderRow.ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-186844"></a>

## FPlayerMappableKeyChildSettingsCustomization::CustomizeChildren

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 528 · function

```
void FPlayerMappableKeyChildSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 528–600

```
531 Объявляет — static const FName MappingPropertyHandleName = GET_MEMBER_NAME_CHECKED(UPlayerMappableKeySettings, Name);
533 Объявляет — uint32 NumChildren = 0;
534 Объявляет — TSharedPtr<IPropertyHandle> SettingsHandle;
535 Объявляет — TSharedPtr<IPropertyHandle> TempHandle = PropertyHandle->GetChildHandle(0);
537 Если (TempHandle.IsValid())
539   Вызывает TempHandle->GetNumChildren(NumChildren)
544   Цикл с условием — while (!SettingsHandle.IsValid() || !TempHandle.IsValid())
546     Вызывает TempHandle->GetNumChildren(NumChildren)
548     Если (NumChildren > 1)
550       Записывает в SettingsHandle значение TempHandle
552     Иначе
554       Записывает в TempHandle значение TempHandle->GetChildHandle(0)
559 Если (!SettingsHandle.IsValid())
561   Завершает вызов без значения
564 Цикл — for (uint32 ChildIndex = 0; ChildIndex < NumChildren; ++ChildIndex)
566   Объявляет — TSharedPtr<IPropertyHandle> ChildHandle = SettingsHandle->GetChildHandle(ChildIndex);
567   Если (!ChildHandle.IsValid())
569     Переходит к следующей итерации — continue;
572   Объявляет — const FName PropertyName = ChildHandle->GetProperty()->GetFName();
575   Если (PropertyName == MappingPropertyHandleName && UE::EnhancedInput::bEnableNameValidation)
577     Записывает в MappingNamePropHandle значение ChildHandle
578     Объявляет — IDetailPropertyRow& NameRow = ChildBuilder.AddProperty(MappingNamePropHandle.ToSharedRef());
580     Операция — NameRow.CustomWidget() .NameContent() [ MappingNamePropHandle->CreatePropertyNameWidget() ] .ValueContent() [ SNew(SEditableTextBox) .Text(this, &FPlayerMappableKeyChildSettingsCustomization::OnGetMappingNameText) .OnTextCommitted(this, &FPlayerMappableKeyChildSettingsCustomization::OnMappingNameTextCommited) .ToolTipText(this, &FPlayerMappableKeyChildSettingsCustomization::OnGetMappingNameToolTipText) .OnVerifyTextChanged(this, &FPlayerMappableKeyChildSettingsCustomization::OnVerifyMappingName) .Font(IDetailLayoutBuilder::GetDetailFont()) ]
595   Иначе
597     Вызывает ChildBuilder.AddProperty(ChildHandle.ToSharedRef())
```

<a id="sym-186845"></a>

## FPlayerMappableKeyChildSettingsCustomization::GetCurrentName

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 602 · function

```
FName FPlayerMappableKeyChildSettingsCustomization::GetCurrentName() const
```

AST · строки 602–610

```
604 Если (UPlayerMappableKeySettings* Settings = GetSettingsObject())
606   Возвращает Settings->Name
608 Вызывает ensure(false)
609 Возвращает NAME_None
```

<a id="sym-186846"></a>

## FPlayerMappableKeyChildSettingsCustomization::GetSettingsObject

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 612 · function

```
UPlayerMappableKeySettings * FPlayerMappableKeyChildSettingsCustomization::GetSettingsObject() const
```

AST · строки 612–622

```
614 Если (SettingsPropHandle.IsValid())
616   Объявляет — UObject* SettingsObject = nullptr;
617   Вызывает SettingsPropHandle->GetValue(SettingsObject)
618   Возвращает Cast<UPlayerMappableKeySettings>(SettingsObject)
621 Возвращает nullptr
```

<a id="sym-186847"></a>

## FPlayerMappableKeyChildSettingsCustomization::OnGetMappingNameText

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 624 · function

```
FText FPlayerMappableKeyChildSettingsCustomization::OnGetMappingNameText() const
```

AST · строки 624–633

```
627 Если (UPlayerMappableKeySettings* Settings = GetSettingsObject())
629   Возвращает FText::FromName(Settings->Name)
632 Возвращает FText::FromName(NAME_None)
```

<a id="sym-186848"></a>

## FPlayerMappableKeyChildSettingsCustomization::OnGetMappingNameToolTipText

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 635 · function

```
FText FPlayerMappableKeyChildSettingsCustomization::OnGetMappingNameToolTipText() const
```

AST · строки 635–639

```
637 Объявляет — static const FText Tooltip = LOCTEXT("MappingNameToolTip", "This mapping name will be the key that is used to save player mapping data for this action. It can be overriden by individual mappings, or specified by the Input Action. These names need to be unique for each player mapping you wish to save.");
638 Возвращает Tooltip
```

<a id="sym-186849"></a>

## FPlayerMappableKeyChildSettingsCustomization::OnMappingNameTextCommited

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 641 · function

```
void FPlayerMappableKeyChildSettingsCustomization::OnMappingNameTextCommited(const FText & NewText,ETextCommit::Type InTextCommit)
```

AST · строки 641–648

```
644 Если (InTextCommit == ETextCommit::OnEnter || InTextCommit == ETextCommit::OnUserMovedFocus)
646   Вызывает MappingNamePropHandle->SetValue(NewText.ToString())
```

<a id="sym-186850"></a>

## FPlayerMappableKeyChildSettingsCustomization::OnVerifyMappingName

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 650 · function

```
bool FPlayerMappableKeyChildSettingsCustomization::OnVerifyMappingName(const FText & InNewText,FText & OutErrorMessage)
```

AST · строки 650–661

```
652 Объявляет — UPlayerMappableKeySettings* Settings = GetSettingsObject();
653 Объявляет — const FName CurrentName = Settings ? Settings->Name : NAME_None;
656 Объявляет — FEnhancedInputPlayerMappableNameValidator NameValidator(CurrentName);
657 Объявляет — EValidatorResult Result = NameValidator.IsValid(InNewText.ToString(), false);
658 Записывает в OutErrorMessage значение FEnhancedInputPlayerMappableNameValidator::GetErrorText(InNewText.ToString(), Result)
660 Возвращает Result == EValidatorResult::Ok || Result == EValidatorResult::ExistingName
```

<a id="sym-186851"></a>

## FMappingContextKeyContainerCustomization::MakeInstance

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 666 · function

```
TSharedRef<IPropertyTypeCustomization> FMappingContextKeyContainerCustomization::MakeInstance()
```

AST · строки 666–669

```
668 Возвращает MakeShareable(new FMappingContextKeyContainerCustomization())
```

<a id="sym-186852"></a>

## FMappingContextKeyContainerCustomization::CustomizeHeader

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 671 · function

```
void FMappingContextKeyContainerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 671–687

```
676 Записывает в MappingsArrayHandle значение PropertyHandle->GetChildHandle(GET_MEMBER_NAME_CHECKED(FInputMappingContextMappingData, Mappings))
678 Операция — HeaderRow.NameContent() [ PropertyHandle->CreatePropertyNameWidget() ]
683 Операция — HeaderRow.ValueContent() [ PropertyHandle->CreatePropertyValueWidget() ]
```

<a id="sym-186853"></a>

## FMappingContextKeyContainerCustomization::CustomizeChildren

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.cpp, строка 689 · function

```
void FMappingContextKeyContainerCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

AST · строки 689–703

```
694 Если (!ensure(MappingsArrayHandle.IsValid()))
696   Завершает вызов без значения
699 Вызывает MappingsArrayHandle->MarkHiddenByCustomization()
701 Объявляет — const TSharedRef<FActionMappingsNodeBuilderEx> ActionMappingsBuilder = MakeShareable(new FActionMappingsNodeBuilderEx(MappingsArrayHandle));
702 Вызывает ChildBuilder.AddCustomBuilder(ActionMappingsBuilder)
```

<a id="sym-186854"></a>

## FEnhancedActionMappingCustomization::MakeInstance

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 17 · function

```
TSharedRef<IPropertyTypeCustomization> FEnhancedActionMappingCustomization::MakeInstance()
```

AST · строки 17–20

```
19 Возвращает MakeShareable(new FEnhancedActionMappingCustomization())
```

<a id="sym-186855"></a>

## FEnhancedActionMappingCustomization::CustomizeHeader

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 23 · prototype

```
void FEnhancedActionMappingCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0187.md#sym-186825)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-186856"></a>

## FEnhancedActionMappingCustomization::CustomizeChildren

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 24 · prototype

```
void FEnhancedActionMappingCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0187.md#sym-186827)

<a id="sym-186857"></a>

## FEnhancedActionMappingCustomization::DoesTriggerArrayContainCombo

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 28 · prototype

```
bool FEnhancedActionMappingCustomization::DoesTriggerArrayContainCombo() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186832)

Комментарий исходника

```
Searches the trigger array of an input action - returns true if any combo input triggers are present
```

<a id="sym-186858"></a>

## FEnhancedActionMappingCustomization::RemoveMappingButton_OnClick

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 31 · prototype

```
void FEnhancedActionMappingCustomization::RemoveMappingButton_OnClick() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186828)

<a id="sym-186859"></a>

## FEnhancedActionMappingCustomization::OnTriggersChanged

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 32 · prototype

```
void FEnhancedActionMappingCustomization::OnTriggersChanged() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186829)

<a id="sym-186860"></a>

## FEnhancedActionMappingCustomization::AddInputActionProperties

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 33 · prototype

```
void FEnhancedActionMappingCustomization::AddInputActionProperties(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder)
```

[Разбор связанной реализации](symbols-0187.md#sym-186826)

<a id="sym-186861"></a>

## FEnhancedActionMappingCustomization::OnInputActionTriggersChanged

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 34 · prototype

```
void FEnhancedActionMappingCustomization::OnInputActionTriggersChanged() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186830)

<a id="sym-186862"></a>

## FEnhancedActionMappingCustomization::OnInputActionModifiersChanged

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 35 · prototype

```
void FEnhancedActionMappingCustomization::OnInputActionModifiersChanged() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186831)

<a id="sym-186863"></a>

## FEnhancedInputDeveloperSettingsCustomization::MakeInstance

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 54 · prototype

```
TSharedRef<IDetailCustomization> FEnhancedInputDeveloperSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0187.md#sym-186833)

Комментарий исходника

```
~ IDetailCustomization interface
```

<a id="sym-186864"></a>

## FEnhancedInputDeveloperSettingsCustomization::CustomizeDetails

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 57 · prototype

```
void FEnhancedInputDeveloperSettingsCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0187.md#sym-186835)

<a id="sym-186865"></a>

## FEnhancedInputDeveloperSettingsCustomization::CustomizeDetails

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 58 · prototype

```
void FEnhancedInputDeveloperSettingsCustomization::CustomizeDetails(const TSharedPtr<IDetailLayoutBuilder> & DetailBuilder)
```

[Разбор связанной реализации](symbols-0187.md#sym-186837)

<a id="sym-186866"></a>

## FEnhancedInputDeveloperSettingsCustomization::DoesClassHaveSubtypes

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 62 · prototype

```
bool FEnhancedInputDeveloperSettingsCustomization::DoesClassHaveSubtypes(UClass * Class)
```

[Разбор связанной реализации](symbols-0187.md#sym-186840)

Комментарий исходника

```
Returns true if something inherits from the UClass passed in. Checks BPs and Native
```

<a id="sym-186867"></a>

## FEnhancedInputDeveloperSettingsCustomization::GatherNativeClassDetailsCDOs

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 67 · prototype

```
void FEnhancedInputDeveloperSettingsCustomization::GatherNativeClassDetailsCDOs(UClass * Class,TArray<UObject * > & CDOs)
```

[Разбор связанной реализации](symbols-0187.md#sym-186838)

Комментарий исходника

```
Gather all of the native class CDOs for the given class.
```

<a id="sym-186868"></a>

## FEnhancedInputDeveloperSettingsCustomization::RebuildDetailsViewForAsset

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 75 · prototype

```
void FEnhancedInputDeveloperSettingsCustomization::RebuildDetailsViewForAsset(const FAssetData & AssetData,const bool bIsAssetBeingRemoved)
```

[Разбор связанной реализации](symbols-0187.md#sym-186841)

Комментарий исходника

```
Called when any Asset is added, removed, or renamed.

This will rebuild the Modifier and Trigger CDO views to make sure that
any newly added Blueprint
```

<a id="sym-186869"></a>

## FEnhancedInputDeveloperSettingsCustomization::OnAssetAdded

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 78 · function

```
void FEnhancedInputDeveloperSettingsCustomization::OnAssetAdded(const FAssetData & AssetData)
```

Передаёт управление RebuildDetailsViewForAsset с аргументами AssetData, false. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает RebuildDetailsViewForAsset(AssetData, false)
```

<a id="sym-186870"></a>

## FEnhancedInputDeveloperSettingsCustomization::OnAssetRemoved

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 79 · function

```
void FEnhancedInputDeveloperSettingsCustomization::OnAssetRemoved(const FAssetData & AssetData)
```

Передаёт управление RebuildDetailsViewForAsset с аргументами AssetData, true. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает RebuildDetailsViewForAsset(AssetData, true)
```

<a id="sym-186871"></a>

## FEnhancedInputDeveloperSettingsCustomization::OnAssetRenamed

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 80 · function

```
void FEnhancedInputDeveloperSettingsCustomization::OnAssetRenamed(const FAssetData & AssetData,const FString &)
```

Передаёт управление RebuildDetailsViewForAsset с аргументами AssetData, false. Сам вызов записан как отдельная инструкция.

AST · строки 80–80

```
80 Вызывает RebuildDetailsViewForAsset(AssetData, false)
```

<a id="sym-186872"></a>

## FEnhancedInputDeveloperSettingsCustomization::CustomizeCDOValues

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 89 · prototype

```
void FEnhancedInputDeveloperSettingsCustomization::CustomizeCDOValues(IDetailLayoutBuilder & DetailBuilder,const FName CategoryName,const TArray<UObject * > & ObjectsToCustomize)
```

[Разбор связанной реализации](symbols-0187.md#sym-186836)

Комментарий исходника

```
Create a new category on the DetailBuilder and add each object in the given array as an external reference.

@param DetailBuilder			The details builder that can be used to add categories
@param CategoryName			The name of the new category to add
@param ObjectsToCustomize	Array of CDO objects to customize and add as external references
```

<a id="sym-186873"></a>

## FPlayerMappableKeyChildSettingsCustomization::MakeInstance

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 109 · prototype

```
TSharedRef<IPropertyTypeCustomization> FPlayerMappableKeyChildSettingsCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0187.md#sym-186842)

<a id="sym-186874"></a>

## FPlayerMappableKeyChildSettingsCustomization::CustomizeHeader

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 112 · prototype

```
void FPlayerMappableKeyChildSettingsCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0187.md#sym-186843)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-186875"></a>

## FPlayerMappableKeyChildSettingsCustomization::CustomizeChildren

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 113 · prototype

```
void FPlayerMappableKeyChildSettingsCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0187.md#sym-186844)

<a id="sym-186876"></a>

## FPlayerMappableKeyChildSettingsCustomization::GetSettingsObject

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 117 · prototype

```
UPlayerMappableKeySettings * FPlayerMappableKeyChildSettingsCustomization::GetSettingsObject() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186846)

<a id="sym-186877"></a>

## FPlayerMappableKeyChildSettingsCustomization::GetCurrentName

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 118 · prototype

```
FName FPlayerMappableKeyChildSettingsCustomization::GetCurrentName() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186845)

<a id="sym-186878"></a>

## FPlayerMappableKeyChildSettingsCustomization::OnGetMappingNameText

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 120 · prototype

```
FText FPlayerMappableKeyChildSettingsCustomization::OnGetMappingNameText() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186847)

<a id="sym-186879"></a>

## FPlayerMappableKeyChildSettingsCustomization::OnGetMappingNameToolTipText

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 121 · prototype

```
FText FPlayerMappableKeyChildSettingsCustomization::OnGetMappingNameToolTipText() const
```

[Разбор связанной реализации](symbols-0187.md#sym-186848)

<a id="sym-186880"></a>

## FPlayerMappableKeyChildSettingsCustomization::OnMappingNameTextCommited

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 122 · prototype

```
void FPlayerMappableKeyChildSettingsCustomization::OnMappingNameTextCommited(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0187.md#sym-186849)

<a id="sym-186881"></a>

## FPlayerMappableKeyChildSettingsCustomization::OnVerifyMappingName

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 123 · prototype

```
bool FPlayerMappableKeyChildSettingsCustomization::OnVerifyMappingName(const FText & InNewText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0187.md#sym-186850)

<a id="sym-186882"></a>

## FMappingContextKeyContainerCustomization::MakeInstance

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 135 · prototype

```
TSharedRef<IPropertyTypeCustomization> FMappingContextKeyContainerCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0187.md#sym-186851)

<a id="sym-186883"></a>

## FMappingContextKeyContainerCustomization::CustomizeHeader

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 137 · prototype

```
void FMappingContextKeyContainerCustomization::CustomizeHeader(TSharedRef<IPropertyHandle> PropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0187.md#sym-186852)

<a id="sym-186884"></a>

## FMappingContextKeyContainerCustomization::CustomizeChildren

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputCustomizations.h, строка 142 · prototype

```
void FMappingContextKeyContainerCustomization::CustomizeChildren(TSharedRef<IPropertyHandle> PropertyHandle,IDetailChildrenBuilder & ChildBuilder,IPropertyTypeCustomizationUtils & CustomizationUtils)
```

[Разбор связанной реализации](symbols-0187.md#sym-186853)

<a id="sym-186885"></a>

## DEFINE_LOG_CATEGORY

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 43 · prototype

```
DEFINE_LOG_CATEGORY(LogEnhancedInputEditor)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-186886"></a>

## FInputClassParentFilter::FInputClassParentFilter

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 62 · function

```
FInputClassParentFilter::FInputClassParentFilter()
```

AST · строки 62–63

```
63 Инициализирует — : DisallowedClassFlags(CLASS_Abstract | CLASS_Deprecated | CLASS_NewerVersionExists | CLASS_HideDropDown)
63 Пустое тело функции.
```

<a id="sym-186887"></a>

## FInputClassParentFilter::IsClassAllowed

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 71 · function

```
bool FInputClassParentFilter::IsClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const UClass * InClass,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 71–75

```
73 Возвращает !InClass->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InClass) != EFilterReturn::Failed
```

<a id="sym-186888"></a>

## FInputClassParentFilter::IsUnloadedClassAllowed

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 77 · function

```
bool FInputClassParentFilter::IsUnloadedClassAllowed(const FClassViewerInitializationOptions & InInitOptions,const TSharedRef<const IUnloadedBlueprintData> InUnloadedClassData,TSharedRef<FClassViewerFilterFuncs> InFilterFuncs)
```

AST · строки 77–81

```
79 Возвращает !InUnloadedClassData->HasAnyClassFlags(DisallowedClassFlags) && InFilterFuncs->IfInChildOfClassesSet(AllowedChildrenOfClasses, InUnloadedClassData) != EFilterReturn::Failed
```

<a id="sym-186889"></a>

## UInputMappingContext_Factory::UInputMappingContext_Factory

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 87 · function

```
UInputMappingContext_Factory::UInputMappingContext_Factory(const class FObjectInitializer & OBJ)
```

AST · строки 87–91

```
87 Инициализирует — : Super(OBJ)
88 Записывает в SupportedClass значение UInputMappingContext::StaticClass()
89 Записывает в bEditAfterNew значение true
90 Записывает в bCreateNew значение true
```

<a id="sym-186890"></a>

## UInputMappingContext_Factory::ConfigureProperties

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 93 · function

```
bool UInputMappingContext_Factory::ConfigureProperties()
```

AST · строки 93–125

```
95 Если (!FEnhancedInputDeveloperSettingsCustomization::DoesClassHaveSubtypes(UInputMappingContext::StaticClass()))
97   Возвращает true
101 Записывает в InputMappingContextClass значение nullptr
104 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
107 Объявляет — FClassViewerInitializationOptions Options;
108 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
110 Объявляет — TSharedPtr<FInputClassParentFilter> Filter = MakeShareable(new FInputClassParentFilter);
111 Вызывает Filter->AllowedChildrenOfClasses.Add(UInputMappingContext::StaticClass())
113 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
115 Объявляет — const FText TitleText = LOCTEXT("CreateInputMappingContextOptions", "Pick Class For Input Mapping Context Instance");
116 Объявляет — UClass* ChosenClass = nullptr;
117 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, UInputMappingContext::StaticClass());
119 Если (bPressedOk)
121   Записывает в InputMappingContextClass значение ChosenClass
124 Возвращает bPressedOk
```

<a id="sym-186891"></a>

## UInputMappingContext_Factory::FactoryCreateNew

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 127 · function

```
UObject * UInputMappingContext_Factory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 127–153

```
129 Объявляет — UInputMappingContext* IMC = nullptr;
131 Если (InputMappingContextClass != nullptr)
133   Записывает в IMC значение NewObject<UInputMappingContext>(InParent, InputMappingContextClass, Name, Flags | RF_Transactional, Context)
135 Иначе
137   Вызывает check(Class->IsChildOf(UInputMappingContext::StaticClass()))
138   Записывает в IMC значение NewObject<UInputMappingContext>(InParent, Class, Name, Flags | RF_Transactional, Context)
141 Вызывает check(IMC)
144 Перебор — for (TWeakObjectPtr<UInputAction> WeakIA : InitialActions)
146   Если (UInputAction* IA = WeakIA.Get())
148     Вызывает IMC->MapKey(IA, FKey())
152 Возвращает IMC
```

<a id="sym-186892"></a>

## UInputMappingContext_Factory::SetInitialActions

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 155 · function

```
void UInputMappingContext_Factory::SetInitialActions(TArray<TWeakObjectPtr<UInputAction>> InInitialActions)
```

AST · строки 155–159

```
157 Вызывает InitialActions.Empty()
158 Записывает в InitialActions значение InInitialActions
```

<a id="sym-186893"></a>

## UInputAction_Factory::UInputAction_Factory

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 162 · function

```
UInputAction_Factory::UInputAction_Factory(const class FObjectInitializer & OBJ)
```

AST · строки 162–168

```
163 Инициализирует — : Super(OBJ)
165 Записывает в SupportedClass значение UInputAction::StaticClass()
166 Записывает в bEditAfterNew значение true
167 Записывает в bCreateNew значение true
```

<a id="sym-186894"></a>

## UInputAction_Factory::ConfigureProperties

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 170 · function

```
bool UInputAction_Factory::ConfigureProperties()
```

AST · строки 170–202

```
172 Если (!FEnhancedInputDeveloperSettingsCustomization::DoesClassHaveSubtypes(UInputAction::StaticClass()))
174   Возвращает true
178 Записывает в InputActionClass значение nullptr
181 Объявляет — FClassViewerModule& ClassViewerModule = FModuleManager::LoadModuleChecked<FClassViewerModule>("ClassViewer");
184 Объявляет — FClassViewerInitializationOptions Options;
185 Записывает в Options.Mode значение EClassViewerMode::ClassPicker
187 Объявляет — TSharedPtr<FInputClassParentFilter> Filter = MakeShareable(new FInputClassParentFilter);
188 Вызывает Filter->AllowedChildrenOfClasses.Add(UInputAction::StaticClass())
190 Вызывает Options.ClassFilters.Add(Filter.ToSharedRef())
192 Объявляет — const FText TitleText = LOCTEXT("CreateInputActionOptions", "Pick Class For Input Action Instance");
193 Объявляет — UClass* ChosenClass = nullptr;
194 Объявляет — const bool bPressedOk = SClassPickerDialog::PickClass(TitleText, Options, ChosenClass, UInputAction::StaticClass());
196 Если (bPressedOk)
198   Записывает в InputActionClass значение ChosenClass
201 Возвращает bPressedOk
```

<a id="sym-186895"></a>

## UInputAction_Factory::FactoryCreateNew

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 204 · function

```
UObject * UInputAction_Factory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 204–215

```
206 Если (InputActionClass != nullptr)
208   Возвращает NewObject<UInputAction>(InParent, InputActionClass, Name, Flags | RF_Transactional, Context)
210 Иначе
212   Вызывает check(Class->IsChildOf(UInputAction::StaticClass()))
213   Возвращает NewObject<UInputAction>(InParent, Class, Name, Flags | RF_Transactional, Context)
```

<a id="sym-186896"></a>

## FEnhancedInputSlateStyle::FEnhancedInputSlateStyle

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 221 · function

```
FEnhancedInputSlateStyle::FEnhancedInputSlateStyle()
```

AST · строки 221–242

```
222 Инициализирует — : FSlateStyleSet("EnhancedInputEditor")
224 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
227 Вызывает SetContentRoot(FPaths::EnginePluginsDir() / TEXT("EnhancedInput/Content/Editor/Slate"))
228 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
231 Объявляет — static const FVector2D Icon16 = FVector2D(16.0f, 16.0f);
232 Объявляет — static const FVector2D Icon64 = FVector2D(64.0f, 64.0f);
234 Вызывает Set("EnhancedInputIcon_Small", new IMAGE_BRUSH_SVG("Icons/EnhancedInput_16", Icon16))
235 Вызывает Set("EnhancedInputIcon_Large", new IMAGE_BRUSH_SVG("Icons/EnhancedInput_64", Icon64))
237 Вызывает Set("ClassIcon.InputAction", new IMAGE_BRUSH_SVG("Icons/InputAction_16", Icon16))
238 Вызывает Set("ClassThumbnail.InputAction", new IMAGE_BRUSH_SVG("Icons/InputAction_64", Icon64))
240 Вызывает Set("ClassIcon.InputMappingContext", new IMAGE_BRUSH_SVG("Icons/InputMappingContext_16", Icon16))
241 Вызывает Set("ClassThumbnail.InputMappingContext", new IMAGE_BRUSH_SVG("Icons/InputMappingContext_64", Icon64))
```

<a id="sym-186897"></a>

## FInputEditorModule::StartupModule

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 245 · function

```
void FInputEditorModule::StartupModule()
```

AST · строки 245–269

```
247 Вызывает LLM_SCOPE_BYNAME(TEXT("EnhancedInput/Editor"))
250 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
251 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(FInputMappingContextMappingData::StaticStruct()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FMappingContextKeyContainerCustomization::MakeInstance))
252 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout("EnhancedActionKeyMapping", FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FEnhancedActionMappingCustomization::MakeInstance))
253 Вызывает PropertyModule.RegisterCustomClassLayout(UEnhancedInputDeveloperSettings::StaticClass()->GetFName(), FOnGetDetailCustomizationInstance::CreateStatic(&FEnhancedInputDeveloperSettingsCustomization::MakeInstance))
254 Вызывает PropertyModule.RegisterCustomPropertyTypeLayout(UPlayerMappableKeySettings::StaticClass()->GetFName(), FOnGetPropertyTypeCustomizationInstance::CreateStatic(&FPlayerMappableKeyChildSettingsCustomization::MakeInstance))
255 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
258 Объявляет — IAssetTools& AssetTools = FModuleManager::LoadModuleChecked<FAssetToolsModule>("AssetTools").Get();
259 Записывает в InputAssetsCategory значение AssetTools.RegisterAdvancedAssetCategory(FName(TEXT("Input")), LOCTEXT("InputAssetsCategory", "Input"))
262 Записывает в StyleSet значение MakeShared<FEnhancedInputSlateStyle>()
263 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
267 Объявляет — IMainFrameModule& MainFrameModule = FModuleManager::LoadModuleChecked<IMainFrameModule>(TEXT("MainFrame"));
268 Вызывает MainFrameModule.OnMainFrameCreationFinished().AddRaw(this, &FInputEditorModule::OnMainFrameCreationFinished)
```

<a id="sym-186898"></a>

## FInputEditorModule::ShutdownModule

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 271 · function

```
void FInputEditorModule::ShutdownModule()
```

AST · строки 271–298

```
274 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
276   Вызывает SettingsModule->UnregisterSettings("Project", "Engine", "Enhanced Input")
280 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::GetModuleChecked<FPropertyEditorModule>("PropertyEditor");
281 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("InputMappingContextMappingData")
282 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("EnhancedActionKeyMapping")
283 Вызывает PropertyModule.UnregisterCustomClassLayout("EnhancedInputDeveloperSettings")
284 Вызывает PropertyModule.UnregisterCustomPropertyTypeLayout("PlayerMappableKeySettings")
285 Вызывает PropertyModule.NotifyCustomizationModuleChanged()
288 Если (StyleSet.IsValid())
290   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
294 Если (FModuleManager::Get().IsModuleLoaded("MainFrame"))
296   Вызывает IMainFrameModule::Get().OnMainFrameCreationFinished().RemoveAll(this)
```

<a id="sym-186899"></a>

## FInputEditorModule::GetInputAssetsCategory

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 300 · function

```
EAssetTypeCategories::Type FInputEditorModule::GetInputAssetsCategory()
```

AST · строки 300–303

```
302 Возвращает InputAssetsCategory
```

<a id="sym-186900"></a>

## FInputEditorModule::OnMainFrameCreationFinished

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 305 · function

```
void FInputEditorModule::OnMainFrameCreationFinished(TSharedPtr<SWindow> InRootWindow,bool bIsRunningStartupDialog)
```

AST · строки 305–311

```
307 Если (FApp::HasProjectName())
309   Вызывает AutoUpgradeDefaultInputClasses()
```

<a id="sym-186901"></a>

## UE::Input::ShowToast

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 315 · function

```
void UE::Input::ShowToast(const FText & ClassBeingChanged,const FString & NewClassName,const FString & OldClassName)
```

AST · строки 315–330

```
317 Объявляет — FFormatNamedArguments Args;
318 Вызывает Args.Add(TEXT("ClassBeingChanged"), ClassBeingChanged)
319 Вызывает Args.Add(TEXT("NewClass"), FText::FromString(NewClassName))
320 Вызывает Args.Add(TEXT("OldClass"), FText::FromString(OldClassName))
322 Объявляет — const FText Message = FText::Format(LOCTEXT("EnhancedInputUpgradeToast", "Upgrading default {ClassBeingChanged} class from '{OldClass}' to '{NewClass}'"), Args);
324 Объявляет — FNotificationInfo* Info = new FNotificationInfo(Message);
325 Записывает в Info->ExpireDuration значение 5.0f
326 Записывает в Info->bFireAndForget значение true
327 Вызывает FSlateNotificationManager::Get().QueueNotification(Info)
329 Вызывает UE_LOGF(LogEnhancedInputEditor, Log, "Upgrading Default %ls class from '%ls' to '%ls'", *ClassBeingChanged.ToString(), *OldClassName, *NewClassName)
```

<a id="sym-186902"></a>

## FInputEditorModule::AutoUpgradeDefaultInputClasses

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 333 · function

```
void FInputEditorModule::AutoUpgradeDefaultInputClasses()
```

AST · строки 333–378

```
335 Если (!UE::Input::bEnableAutoUpgradeToEnhancedInput)
337   Завершает вызов без значения
340 Если (UInputSettings* InputSettings = GetMutableDefault<UInputSettings>())
342   Объявляет — const UClass* OriginalInputComponentClass = InputSettings->GetDefaultInputComponentClass();
343   Объявляет — const UClass* OriginalPlayerInputClass = InputSettings->GetDefaultPlayerInputClass();
344   Объявляет — bool bNeedsConfigSave = false;
346   Если (OriginalInputComponentClass && OriginalInputComponentClass == UInputComponent::StaticClass())
348     Вызывает InputSettings->SetDefaultInputComponentClass(UEnhancedInputComponent::StaticClass())
350     Объявляет — static const FText ClassName = LOCTEXT("InputComponentClassLabel", "Input Component");
351     Вызывает UE::Input::ShowToast(ClassName, UEnhancedInputComponent::StaticClass()->GetName(), OriginalInputComponentClass->GetName())
352     Записывает в bNeedsConfigSave значение true
355   Если (OriginalPlayerInputClass && OriginalPlayerInputClass == UPlayerInput::StaticClass())
357     Вызывает InputSettings->SetDefaultPlayerInputClass(UEnhancedPlayerInput::StaticClass())
359     Объявляет — static const FText ClassName = LOCTEXT("PlayerInputClassLabel", "Player Input");
360     Вызывает UE::Input::ShowToast(ClassName, UEnhancedPlayerInput::StaticClass()->GetName(), OriginalPlayerInputClass->GetName())
361     Записывает в bNeedsConfigSave значение true
365   Если (bNeedsConfigSave)
367     Объявляет — const FString DefaultConfigFile = InputSettings->GetDefaultConfigFilename();
370     Объявляет — bool bCanWriteToFile = !IFileManager::Get().IsReadOnly(*DefaultConfigFile) || (USourceControlHelpers::IsEnabled() && USourceControlHelpers::CheckOutFile(DefaultConfigFile));
372     Если (bCanWriteToFile)
374       Вызывает InputSettings->TryUpdateDefaultConfigFile(DefaultConfigFile, /* bWarnIfFail */ false)
```

<a id="sym-186903"></a>

## FInputEditorModule::FindMappingByName

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 380 · function

```
const UPlayerMappableKeySettings * FInputEditorModule::FindMappingByName(const FName InName)
```

AST · строки 380–393

```
383 Цикл — for (TObjectIterator<UPlayerMappableKeySettings> Itr(RF_ClassDefaultObject | RF_Transient, true, EInternalObjectFlags::Garbage | EInternalObjectFlags::Unreachable); Itr; ++Itr)
385   Объявляет — const UPlayerMappableKeySettings* Settings = *Itr;
386   Если (Settings && Settings->GetOuter() != GetTransientPackage() && Settings->Name == InName)
389     Возвращает Settings
392 Возвращает nullptr
```

<a id="sym-186904"></a>

## FInputEditorModule::IsMappingNameInUse

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorModule.cpp, строка 395 · function

```
bool FInputEditorModule::IsMappingNameInUse(const FName InName)
```

AST · строки 395–399

```
398 Возвращает FindMappingByName(InName) != nullptr
```

<a id="sym-186905"></a>

## FEnhancedInputEditorProcessor::Tick

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorProcessor.cpp, строка 9 · function

```
void FEnhancedInputEditorProcessor::Tick(const float DeltaTime,FSlateApplication & SlateApp,TSharedRef<ICursor> Cursor)
```

Передаёт управление ProcessAccumulatedPointerInput с аргументами DeltaTime. Сам вызов записан как отдельная инструкция.

AST · строки 9–12

```
11 Вызывает ProcessAccumulatedPointerInput(DeltaTime)
```

<a id="sym-186906"></a>

## FEnhancedInputEditorProcessor::HandleKeyDownEvent

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorProcessor.cpp, строка 14 · function

```
bool FEnhancedInputEditorProcessor::HandleKeyDownEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 14–28

```
16 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( InKeyEvent.GetKey(), IE_Pressed, 1.0f, InKeyEvent.GetKey().IsAnalog() ? 1 : 0, InKeyEvent.GetInputDeviceId());
23 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
25 Вызывает InputKeyToSubsystem(Params)
27 Возвращает IInputProcessor::HandleKeyDownEvent(SlateApp, InKeyEvent)
```

<a id="sym-186907"></a>

## FEnhancedInputEditorProcessor::HandleKeyUpEvent

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorProcessor.cpp, строка 30 · function

```
bool FEnhancedInputEditorProcessor::HandleKeyUpEvent(FSlateApplication & SlateApp,const FKeyEvent & InKeyEvent)
```

AST · строки 30–43

```
32 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( InKeyEvent.GetKey(), IE_Released, 0.0f, InKeyEvent.GetKey().IsAnalog() ? 1 : 0, InKeyEvent.GetInputDeviceId());
39 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
41 Вызывает InputKeyToSubsystem(Params)
42 Возвращает IInputProcessor::HandleKeyUpEvent(SlateApp, InKeyEvent)
```

<a id="sym-186908"></a>

## FEnhancedInputEditorProcessor::HandleAnalogInputEvent

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorProcessor.cpp, строка 45 · function

```
bool FEnhancedInputEditorProcessor::HandleAnalogInputEvent(FSlateApplication & SlateApp,const FAnalogInputEvent & InAnalogInputEvent)
```

AST · строки 45–58

```
47 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( InAnalogInputEvent.GetKey(), IE_Pressed, InAnalogInputEvent.GetAnalogValue(), 1, InAnalogInputEvent.GetInputDeviceId());
54 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
56 Вызывает InputKeyToSubsystem(Params)
57 Возвращает IInputProcessor::HandleAnalogInputEvent(SlateApp, InAnalogInputEvent)
```

<a id="sym-186909"></a>

## FEnhancedInputEditorProcessor::HandleMouseMoveEvent

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorProcessor.cpp, строка 60 · function

```
bool FEnhancedInputEditorProcessor::HandleMouseMoveEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 60–65

```
62 Вызывает UpdateCachedPointerPosition(MouseEvent)
64 Возвращает IInputProcessor::HandleMouseMoveEvent(SlateApp, MouseEvent)
```

<a id="sym-186910"></a>

## FEnhancedInputEditorProcessor::HandleMouseButtonDownEvent

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorProcessor.cpp, строка 67 · function

```
bool FEnhancedInputEditorProcessor::HandleMouseButtonDownEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 67–80

```
69 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( MouseEvent.GetEffectingButton(), IE_Pressed, 1.0f, 0, MouseEvent.GetInputDeviceId());
76 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
78 Вызывает InputKeyToSubsystem(Params)
79 Возвращает IInputProcessor::HandleMouseButtonDownEvent(SlateApp, MouseEvent)
```

<a id="sym-186911"></a>

## FEnhancedInputEditorProcessor::HandleMouseButtonUpEvent

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorProcessor.cpp, строка 82 · function

```
bool FEnhancedInputEditorProcessor::HandleMouseButtonUpEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 82–95

```
84 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( MouseEvent.GetEffectingButton(), IE_Released, 0.0f, 0, MouseEvent.GetInputDeviceId());
91 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
93 Вызывает InputKeyToSubsystem(Params)
94 Возвращает IInputProcessor::HandleMouseButtonUpEvent(SlateApp, MouseEvent)
```

<a id="sym-186912"></a>

## FEnhancedInputEditorProcessor::HandleMouseButtonDoubleClickEvent

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorProcessor.cpp, строка 97 · function

```
bool FEnhancedInputEditorProcessor::HandleMouseButtonDoubleClickEvent(FSlateApplication & SlateApp,const FPointerEvent & MouseEvent)
```

AST · строки 97–110

```
99 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( MouseEvent.GetEffectingButton(), IE_DoubleClick, 1.0f, 0, MouseEvent.GetInputDeviceId());
106 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
108 Вызывает InputKeyToSubsystem(Params)
109 Возвращает IInputProcessor::HandleMouseButtonDoubleClickEvent(SlateApp, MouseEvent)
```

<a id="sym-186913"></a>

## FEnhancedInputEditorProcessor::HandleMouseWheelOrGestureEvent

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorProcessor.cpp, строка 112 · function

```
bool FEnhancedInputEditorProcessor::HandleMouseWheelOrGestureEvent(FSlateApplication & SlateApp,const FPointerEvent & InWheelEvent,const FPointerEvent * InGestureEvent)
```

AST · строки 112–149

```
114 Объявляет — const FKey MouseWheelKey = InWheelEvent.GetWheelDelta() < 0 ? EKeys::MouseScrollDown : EKeys::MouseScrollUp;
119 Объявляет — FInputKeyEventArgs PressedParams = FInputKeyEventArgs::CreateSimulated( MouseWheelKey, IE_Pressed, 1.0f, 0, InWheelEvent.GetInputDeviceId());
126 Записывает в PressedParams.DeltaTime значение SlateApp.GetDeltaTime()
128 Объявляет — FInputKeyEventArgs ReleasedParams = PressedParams;
129 Записывает в ReleasedParams.Event значение IE_Released
131 Вызывает InputKeyToSubsystem(PressedParams)
132 Вызывает InputKeyToSubsystem(ReleasedParams)
136 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( EKeys::MouseWheelAxis, IE_Axis, InWheelEvent.GetWheelDelta(), 1, InWheelEvent.GetInputDeviceId());
143 Записывает в Params.DeltaTime значение SlateApp.GetDeltaTime()
145 Вызывает InputKeyToSubsystem(Params)
148 Возвращает IInputProcessor::HandleMouseWheelOrGestureEvent(SlateApp, InWheelEvent, InGestureEvent)
```

<a id="sym-186914"></a>

## FEnhancedInputEditorProcessor::UpdateCachedPointerPosition

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorProcessor.cpp, строка 151 · function

```
void FEnhancedInputEditorProcessor::UpdateCachedPointerPosition(const FPointerEvent & MouseEvent)
```

AST · строки 151–157

```
153 Записывает в CachedCursorDelta значение MouseEvent.GetCursorDelta()
155 Операция — ++NumCursorSamplesThisFrame.X
156 Операция — ++NumCursorSamplesThisFrame.Y
```

<a id="sym-186915"></a>

## FEnhancedInputEditorProcessor::ProcessAccumulatedPointerInput

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorProcessor.cpp, строка 159 · function

```
void FEnhancedInputEditorProcessor::ProcessAccumulatedPointerInput(float DeltaTime)
```

AST · строки 159–190

```
163 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( EKeys::MouseX, IE_Axis, CachedCursorDelta.X, NumCursorSamplesThisFrame.X, IPlatformInputDeviceMapper::Get().GetDefaultInputDevice());
170 Записывает в Params.DeltaTime значение DeltaTime
171 Вызывает InputKeyToSubsystem(Params)
176 Объявляет — FInputKeyEventArgs Params = FInputKeyEventArgs::CreateSimulated( EKeys::MouseY, IE_Axis, CachedCursorDelta.Y, NumCursorSamplesThisFrame.Y, IPlatformInputDeviceMapper::Get().GetDefaultInputDevice());
183 Записывает в Params.DeltaTime значение DeltaTime
185 Вызывает InputKeyToSubsystem(Params)
188 Записывает в NumCursorSamplesThisFrame значение FIntPoint::ZeroValue
189 Записывает в CachedCursorDelta значение FVector2D::ZeroVector
```

<a id="sym-186916"></a>

## FEnhancedInputEditorProcessor::InputKeyToSubsystem

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorProcessor.cpp, строка 192 · function

```
bool FEnhancedInputEditorProcessor::InputKeyToSubsystem(const FInputKeyEventArgs & Params)
```

AST · строки 192–210

```
198 Если (ensure(GEditor))
200   Если (UEnhancedInputEditorSubsystem* Subsystem = GEditor->GetEditorSubsystem<UEnhancedInputEditorSubsystem>())
202     Если (Subsystem->GetWorld())
204       Возвращает Subsystem->InputKey(Params)
209 Возвращает false
```

<a id="sym-186917"></a>

## UEnhancedInputEditorProjectSettings::UEnhancedInputEditorProjectSettings

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSettings.cpp, строка 11 · function

```
UEnhancedInputEditorProjectSettings::UEnhancedInputEditorProjectSettings(const FObjectInitializer & Initializer)
```

AST · строки 11–15

```
12 Инициализирует — : Super(Initializer) , DefaultEditorInputClass(UEnhancedPlayerInput::StaticClass())
14 Пустое тело функции.
```

<a id="sym-186918"></a>

## UEnhancedInputEditorSettings::UEnhancedInputEditorSettings

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSettings.cpp, строка 19 · function

```
UEnhancedInputEditorSettings::UEnhancedInputEditorSettings()
```

AST · строки 19–25

```
20 Инициализирует — : bLogAllInput(false) , bAutomaticallyStartConsumingInput(false) // By default only show the triggered event , VisibleEventPinsByDefault(static_cast<uint8>(ETriggerEvent::Triggered))
24 Пустое тело функции.
```

<a id="sym-186919"></a>

## DEFINE_LOG_CATEGORY

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 20 · prototype

```
DEFINE_LOG_CATEGORY(LogEditorInput)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-186920"></a>

## UEnhancedInputEditorSubsystem::Initialize

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 22 · function

```
void UEnhancedInputEditorSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 22–48

```
24 Вызывает Super::Initialize(Collection)
26 Объявляет — const UClass* InputClassToUse = GetDefault<UEnhancedInputEditorProjectSettings>()->DefaultEditorInputClass.Get();
28 Если (!ensureMsgf(InputClassToUse, TEXT("The UEnhancedInputEditorProjectSettings input class is null! Make sure this has a value set. Using UEnhancedPlayerInput as a fallback.")))
30   Записывает в InputClassToUse значение UEnhancedPlayerInput::StaticClass()
32 Записывает в PlayerInput значение NewObject<UEnhancedPlayerInput>(this, InputClassToUse)
34 Вызывает ensureMsgf(PlayerInput, TEXT("UEnhancedInputEditorSubsystem::Initialize failed to create PlayerInput! This subsystem will not tick!"))
38 Если (ensure(FSlateApplication::IsInitialized()))
40   Записывает в InputPreprocessor значение MakeShared<FEnhancedInputEditorProcessor>()
41   Вызывает FSlateApplication::Get().RegisterInputPreProcessor(InputPreprocessor, 0)
44 Если (GetDefault<UEnhancedInputEditorSettings>()->bAutomaticallyStartConsumingInput)
46   Вызывает StartConsumingInput()
```

<a id="sym-186921"></a>

## UEnhancedInputEditorSubsystem::Deinitialize

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 50 · function

```
void UEnhancedInputEditorSubsystem::Deinitialize()
```

AST · строки 50–62

```
52 Вызывает Super::Deinitialize()
54 Если (FSlateApplication::IsInitialized())
56   Вызывает FSlateApplication::Get().UnregisterInputPreProcessor(InputPreprocessor)
59 Вызывает InputPreprocessor.Reset()
60 Вызывает CurrentInputStack.Empty()
61 Записывает в PlayerInput значение nullptr
```

<a id="sym-186922"></a>

## UEnhancedInputEditorSubsystem::ShouldCreateSubsystem

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 64 · function

```
bool UEnhancedInputEditorSubsystem::ShouldCreateSubsystem(UObject * Outer) const
```

AST · строки 64–79

```
69 Ветка препроцессора — #if !WITH_EDITOR
70   Возвращает false
73 Если (!FSlateApplication::IsInitialized())
75   Возвращает false
78 Возвращает Super::ShouldCreateSubsystem(Outer)
```

<a id="sym-186923"></a>

## UEnhancedInputEditorSubsystem::GetTickableGameObjectWorld

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 81 · function

```
UWorld * UEnhancedInputEditorSubsystem::GetTickableGameObjectWorld() const
```

Возвращает результат GetWorld без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–84

```
83 Возвращает GetWorld()
```

<a id="sym-186924"></a>

## UEnhancedInputEditorSubsystem::GetTickableTickType

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 86 · function

```
ETickableTickType UEnhancedInputEditorSubsystem::GetTickableTickType() const
```

AST · строки 86–90

```
89 Возвращает IsTemplate() ? ETickableTickType::Never : ETickableTickType::Conditional
```

<a id="sym-186925"></a>

## UEnhancedInputEditorSubsystem::IsTickable

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 92 · function

```
bool UEnhancedInputEditorSubsystem::IsTickable() const
```

AST · строки 92–96

```
95 Возвращает PlayerInput != nullptr && bIsCurrentlyConsumingInput
```

<a id="sym-186926"></a>

## UEnhancedInputEditorSubsystem::Tick

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 98 · function

```
void UEnhancedInputEditorSubsystem::Tick(float DeltaTime)
```

AST · строки 98–135

```
100 Если (!ensure(PlayerInput))
102   Вызывает UE_LOGF(LogEditorInput, Error, "UEnhancedInputEditorSubsystem is ticking before it has created a PlayerInput!")
103   Завершает вызов без значения
106 Объявляет — FModifyContextOptions Options;
107 Записывает в Options.bForceImmediately значение true
110 Вызывает RequestRebuildControlMappings(Options)
111 Вызывает TickForcedInput(DeltaTime)
113 Объявляет — static TArray<UInputComponent*> InputStack;
117 Цикл — for (int32 i = 0; i < CurrentInputStack.Num(); ++i)
119   Если (UInputComponent* IC = CurrentInputStack[i].Get())
121     Вызывает InputStack.Push(IC)
123   Иначе
125     Вызывает CurrentInputStack.RemoveAt(i--)
131 Вызывает PlayerInput->Tick(DeltaTime)
132 Вызывает PlayerInput->ProcessInputStack(InputStack, DeltaTime, false)
134 Вызывает InputStack.Reset()
```

<a id="sym-186927"></a>

## UEnhancedInputEditorSubsystem::PushInputComponent

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 137 · function

```
void UEnhancedInputEditorSubsystem::PushInputComponent(UInputComponent * InInputComponent)
```

AST · строки 137–178

```
139 Если (InInputComponent)
141   Если (GetDefault<UEnhancedInputEditorSettings>()->bLogAllInput)
143     Вызывает UE_LOGF(LogEditorInput, Log, "PUSHING AN INPUT COMPONENT! '%ls'", *InInputComponent->GetName())
147   Если (UEnhancedInputComponent* EIC = Cast<UEnhancedInputComponent>(InInputComponent))
149     Вызывает EIC->SetShouldFireDelegatesInEditor(true)
152   Объявляет — bool bPushed = false;
153   Вызывает CurrentInputStack.RemoveSingle(InInputComponent)
154   Цикл — for (int32 Index = CurrentInputStack.Num() - 1; Index >= 0; --Index)
156     Объявляет — UInputComponent* IC = CurrentInputStack[Index].Get();
157     Если (IC == nullptr)
159       Вызывает CurrentInputStack.RemoveAt(Index)
161     Иначе
161       Если (IC->Priority <= InInputComponent->Priority)
163         Вызывает CurrentInputStack.Insert(InInputComponent, Index + 1)
164         Записывает в bPushed значение true
165         Выходит из ближайшего цикла или switch — break;
168   Если (!bPushed)
170     Вызывает CurrentInputStack.Insert(InInputComponent, 0)
171     Вызывает RequestRebuildControlMappings()
174 Иначе
176   Вызывает UE_LOGF(LogEditorInput, Error, "Attempted to push a null Input Component to the Enhanced Input Editor Subsystem!")
```

<a id="sym-186928"></a>

## UEnhancedInputEditorSubsystem::PopInputComponent

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 180 · function

```
bool UEnhancedInputEditorSubsystem::PopInputComponent(UInputComponent * InInputComponent)
```

AST · строки 180–192

```
182 Если (InInputComponent)
184   Если (CurrentInputStack.RemoveSingle(InInputComponent) > 0)
186     Вызывает InInputComponent->ClearBindingValues()
187     Вызывает RequestRebuildControlMappings()
188     Возвращает true
191 Возвращает false
```

<a id="sym-186929"></a>

## UEnhancedInputEditorSubsystem::StartConsumingInput

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 194 · function

```
void UEnhancedInputEditorSubsystem::StartConsumingInput()
```

AST · строки 194–201

```
196 Записывает в bIsCurrentlyConsumingInput значение true
198 Вызывает AddDefaultMappingContexts()
200 Вызывает RequestRebuildControlMappings()
```

<a id="sym-186930"></a>

## UEnhancedInputEditorSubsystem::StopConsumingInput

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 203 · function

```
void UEnhancedInputEditorSubsystem::StopConsumingInput()
```

AST · строки 203–210

```
205 Записывает в bIsCurrentlyConsumingInput значение false
207 Вызывает RemoveDefaultMappingContexts()
209 Вызывает RequestRebuildControlMappings()
```

<a id="sym-186931"></a>

## UEnhancedInputEditorSubsystem::GetPlayerInput

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 212 · function

```
UEnhancedPlayerInput * UEnhancedInputEditorSubsystem::GetPlayerInput() const
```

Возвращает результат PlayerInput.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 212–215

```
214 Возвращает PlayerInput.Get()
```

<a id="sym-186932"></a>

## UEnhancedInputEditorSubsystem::GetWorld

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 217 · function

```
UWorld * UEnhancedInputEditorSubsystem::GetWorld() const
```

AST · строки 217–232

```
219 Если (UUnrealEditorSubsystem* UnrealEditorSubsystem = GEditor->GetEditorSubsystem<UUnrealEditorSubsystem>())
221   Если (GUnrealEd->IsPlayingSessionInEditor())
223     Возвращает UnrealEditorSubsystem->GetGameWorld()
225   Иначе
227     Возвращает UnrealEditorSubsystem->GetEditorWorld()
231 Возвращает Super::GetWorld()
```

<a id="sym-186933"></a>

## UEnhancedInputEditorSubsystem::InputKey

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 234 · function

```
bool UEnhancedInputEditorSubsystem::InputKey(const FInputKeyEventArgs & Params)
```

AST · строки 234–251

```
236 Если (PlayerInput)
238   Если (bIsCurrentlyConsumingInput)
240     Если (GetDefault<UEnhancedInputEditorSettings>()->bLogAllInput)
242       Вызывает UE_LOGF(LogEditorInput, Log, "EI Editor Subsystem InputKey : [%ls]", *Params.Key.ToString())
244     Возвращает PlayerInput->InputKey(Params)
246   Возвращает false
249 Вызывает ensureAlwaysMsgf(false, TEXT("Attempting to input a key to the EnhancedInputEditorSubsystem, but there is no Player Input!"))
250 Возвращает false
```

<a id="sym-186934"></a>

## UEnhancedInputEditorSubsystem::AddDefaultMappingContexts

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 253 · function

```
void UEnhancedInputEditorSubsystem::AddDefaultMappingContexts()
```

AST · строки 253–277

```
255 Перебор — for (const FDefaultContextSetting& ContextSetting : GetMutableDefault<UEnhancedInputEditorProjectSettings>()->DefaultMappingContexts)
257   Если (const UInputMappingContext* IMC = ContextSetting.InputMappingContext.LoadSynchronous())
259     Если (ContextSetting.bAddImmediately)
261       Если (!HasMappingContext(IMC))
263         Объявляет — FModifyContextOptions Opts = {};
264         Записывает в Opts.bNotifyUserSettings значение ContextSetting.bRegisterWithUserSettings
265         Вызывает AddMappingContext(IMC, ContextSetting.Priority, Opts)
268     Иначе
268       Если (ContextSetting.bRegisterWithUserSettings)
270         Если (UEnhancedInputUserSettings* Settings = GetUserSettings())
272           Вызывает Settings->RegisterInputMappingContext(IMC)
```

<a id="sym-186935"></a>

## UEnhancedInputEditorSubsystem::RemoveDefaultMappingContexts

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputEditorSubsystem.cpp, строка 279 · function

```
void UEnhancedInputEditorSubsystem::RemoveDefaultMappingContexts()
```

AST · строки 279–290

```
281 Перебор — for (const FDefaultContextSetting& ContextSetting : GetMutableDefault<UEnhancedInputEditorProjectSettings>()->DefaultMappingContexts)
283   Если (const UInputMappingContext* IMC = ContextSetting.InputMappingContext.LoadSynchronous())
285     Объявляет — FModifyContextOptions Opts = {};
286     Записывает в Opts.bNotifyUserSettings значение ContextSetting.bRegisterWithUserSettings
287     Вызывает RemoveMappingContext(IMC, Opts)
```

<a id="sym-186936"></a>

## UE::EnhancedInput::GetMaxAcceptableLength

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputPlayerMappableNameValidator.cpp, строка 23 · function

```
int32 UE::EnhancedInput::GetMaxAcceptableLength()
```

AST · строки 23–27

```
26 Возвращает NAME_SIZE
```

<a id="sym-186937"></a>

## FEnhancedInputPlayerMappableNameValidator::FEnhancedInputPlayerMappableNameValidator

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputPlayerMappableNameValidator.cpp, строка 30 · function

```
FEnhancedInputPlayerMappableNameValidator::FEnhancedInputPlayerMappableNameValidator(FName InExistingName)
```

AST · строки 30–32

```
31 Инициализирует — : FStringSetNameValidator(InExistingName.ToString())
32 Пустое тело функции.
```

<a id="sym-186938"></a>

## FEnhancedInputPlayerMappableNameValidator::IsValid

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputPlayerMappableNameValidator.cpp, строка 34 · function

```
EValidatorResult FEnhancedInputPlayerMappableNameValidator::IsValid(const FString & Name,bool bOriginal)
```

AST · строки 34–52

```
37 Если (Name.Len() >= UE::EnhancedInput::GetMaxAcceptableLength())
39   Возвращает EValidatorResult::TooLong
42 Объявляет — EValidatorResult Result = FStringSetNameValidator::IsValid(Name, bOriginal);
44 Если (UE::EnhancedInput::bEnableMappingNameValidation && Result != EValidatorResult::ExistingName && FInputEditorModule::IsMappingNameInUse(FName(Name)))
48   Записывает в Result значение EValidatorResult::AlreadyInUse
51 Возвращает Result
```

<a id="sym-186939"></a>

## FEnhancedInputPlayerMappableNameValidator::GetErrorText

Plugins/EnhancedInput/Source/InputEditor/Private/EnhancedInputPlayerMappableNameValidator.cpp, строка 54 · function

```
FText FEnhancedInputPlayerMappableNameValidator::GetErrorText(const FString & Name,EValidatorResult ErrorCode)
```

AST · строки 54–76

```
57 Если (ErrorCode == EValidatorResult::AlreadyInUse)
59   Если (const UPlayerMappableKeySettings* Settings = FInputEditorModule::FindMappingByName(FName(Name)))
61     Объявляет — FFormatNamedArguments Args;
62     Вызывает Args.Add(TEXT("AssetUsingName"), FText::FromString(GetNameSafe(Settings->GetOuter())))
64     Возвращает FText::Format(NSLOCTEXT("EnhancedInput", "MappingNameInUseBy_Error", "Name is already in use by '{AssetUsingName}'"), Args)
67 Иначе
67   Если (ErrorCode == EValidatorResult::TooLong)
69     Объявляет — FFormatNamedArguments Args;
70     Вызывает Args.Add(TEXT("MaxLength"), UE::EnhancedInput::GetMaxAcceptableLength())
72     Возвращает FText::Format(NSLOCTEXT("EnhancedInput", "MappingNameTooLong_Error", "Names must be fewer then '{MaxLength}' characters"), Args)
75 Возвращает INameValidatorInterface::GetErrorText(Name, ErrorCode)
```

<a id="sym-186940"></a>

## ABasicBindingTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 15 · function

```
UControllablePlayer & ABasicBindingTest(FAutomationTestBase * Test,EInputActionValueType ForValueType)
```

Границы Ctags · строки 15–31

```
18 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
21 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
23 Вызывает Test->TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
25 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
26 Объявляет — UInputAction* Action = AND(AnInputAction(Data, TestAction, ForValueType));
28 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey))
30 Возвращает Data
```

<a id="sym-186941"></a>

## FInputBindingDigitalTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 40 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputBindingDigitalTest,"Input.Binding.DigitalTrigger",BasicBindingTestFlags)bool FInputBindingDigitalTest::RunTest(const FString & Parameters)
```

AST · строки 40–71

```
42 Объявляет — UControllablePlayer& Data = GIVEN(ABasicBindingTest(this, EInputActionValueType::Boolean));
46 Вызывает WHEN(InputIsTicked(Data))
47 Вызывает THEN(!FInputTestHelper::TestTriggered(Data, TestAction))
50 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
51 Вызывает AND(InputIsTicked(Data))
52 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
55 Объявляет — const int32 HoldTicks = 100;
56 Цикл — for (int32 i = 0; i < HoldTicks; ++i)
58   Вызывает WHEN(InputIsTicked(Data))
59   Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
63 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
64 Вызывает AND(InputIsTicked(Data))
65 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
67 Вызывает WHEN(InputIsTicked(Data))
68 Вызывает THEN(ReleasingKeyDoesNotTrigger(Data, TestAction))
70 Возвращает true
```

<a id="sym-186942"></a>

## FInputBindingAnalogTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 75 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputBindingAnalogTest,"Input.Binding.AnalogTrigger",BasicBindingTestFlags)bool FInputBindingAnalogTest::RunTest(const FString & Parameters)
```

AST · строки 75–100

```
77 Объявляет — UControllablePlayer& Data = GIVEN(ABasicBindingTest(this, EInputActionValueType::Axis1D));
81 Вызывает WHEN(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis))
82 Вызывает AND(InputIsTicked(Data))
83 Вызывает THEN(!FInputTestHelper::TestTriggered(Data, TestAction))
85 Объявляет — const TArray<float> TestValues = { 0.25f, 0.5f, 1.f, 1.f, -1.f, 0.75f, 0.5f, -0.1f};
86 Перебор — for(float TestValue : TestValues)
88   Вызывает WHEN(AKeyIsActuated(Data, TestAxis, TestValue))
89   Вызывает AND(InputIsTicked(Data))
90   Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
91   Вызывает AND(TestEqual(TEXT("Trigger value"), FInputTestHelper::GetTriggered<float>(Data, TestAction), TestValue))
95 Вызывает WHEN(AKeyIsReleased(Data, TestAxis))
96 Вызывает AND(InputIsTicked(Data))
97 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
99 Возвращает true
```

<a id="sym-186943"></a>

## FInputBindingMultipleKeyValuesTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 104 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputBindingMultipleKeyValuesTest,"Input.Binding.MultipleKeyValues",BasicBindingTestFlags)bool FInputBindingMultipleKeyValuesTest::RunTest(const FString & Parameters)
```

AST · строки 104–168

```
106 Объявляет — const int32 HoldTicks = 10;
108 Объявляет — UControllablePlayer& Data = GIVEN(ABasicBindingTest(this, EInputActionValueType::Boolean));
110 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey2))
111 Вызывает AND(AKeyIsActuated(Data, TestKey))
114 Цикл — for (int32 i = 0; i < HoldTicks; ++i)
116   Вызывает WHEN(InputIsTicked(Data))
117   Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
118   Вызывает AND(TestEqual(TEXT("Single keypress generates a consistent value over multiple ticks"), FInputTestHelper::GetTriggered<FVector>(Data, TestAction), FVector(1.f, 0.f, 0.f)))
122 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
123 Вызывает AND(AKeyIsActuated(Data, TestKey2))
126 Цикл — for (int32 i = 0; i < HoldTicks; ++i)
128   Вызывает WHEN(InputIsTicked(Data))
129   Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
130   Вызывает AND(TestEqual(TEXT("Switching keys in a single tick generates a consistent value"), FInputTestHelper::GetTriggered<FVector>(Data, TestAction), FVector(1.f, 0.f, 0.f)))
134 Вызывает WHEN(AKeyIsReleased(Data, TestKey2))
135 Вызывает AND(InputIsTicked(Data))
136 Вызывает AND(AKeyIsActuated(Data, TestKey))
139 Цикл — for (int32 i = 0; i < HoldTicks; ++i)
141   Вызывает WHEN(InputIsTicked(Data))
142   Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
143   Вызывает AND(TestEqual(TEXT("Switching keys over two ticks generates a consistent value"), FInputTestHelper::GetTriggered<FVector>(Data, TestAction), FVector(1.f, 0.f, 0.f)))
147 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
148 Вызывает AND(InputIsTicked(Data))
149 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
152 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
153 Вызывает AND(AKeyIsActuated(Data, TestKey2))
154 Цикл — for (int32 i = 0; i < HoldTicks; ++i)
156   Вызывает WHEN(InputIsTicked(Data))
157   Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
158   Вызывает AND(TestEqual(TEXT("Multiple key actuations on a single tick generates a consistent value"), FInputTestHelper::GetTriggered<FVector>(Data, TestAction), FVector(1.f, 0.f, 0.f)))
162 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
163 Вызывает AND(AKeyIsReleased(Data, TestKey2))
164 Вызывает WHEN(InputIsTicked(Data))
165 Вызывает THEN(!FInputTestHelper::TestTriggered(Data, TestAction))
167 Возвращает true
```

<a id="sym-186944"></a>

## AnInputComponent

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 174 · function

```
InputCompClass * AnInputComponent(FAutomationTestBase * Test,UControllablePlayer & PlayerData,const int32 Priority)
```

AST · строки 174–188

```
176 Операция — static_assert(std::is_base_of<UInputComponent, InputCompClass>::value, "AnInputComponent called with a class non derived from UInputComponent");
178 Вызывает Test->TestNotNull(TEXT("Valid player controller object"), PlayerData.Player.Get())
180 Объявляет — InputCompClass* Component = NewObject<InputCompClass>(/*outer*/PlayerData.Player);
181 Вызывает Test->TestNotNull(TEXT("Successfully created an input comp"), Component)
183 Записывает в Component->Priority значение Priority
185 Вызывает PlayerData.Player->PushInputComponent(Component)
187 Возвращает Component
```

<a id="sym-186945"></a>

## FInputStackOrdering::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 194 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputStackOrdering,"Input.Processing.InputStackOrder",BasicBindingTestFlags)bool FInputStackOrdering::RunTest(const FString & Parameters)
```

AST · строки 194–235

```
196 Объявляет — UControllablePlayer& Data = GIVEN(ABasicBindingTest(this, EInputActionValueType::Boolean));
199 Объявляет — UInputAction* Action = FInputTestHelper::FindAction(Data, TestAction);
202 Объявляет — UEnhancedInputComponent* TestComp_First = AnInputComponent<UEnhancedInputComponent>(this, Data, 10);
203 Объявляет — UEnhancedInputComponent* TestComp_Second = AnInputComponent<UEnhancedInputComponent>(this, Data, 5);
204 Объявляет — UEnhancedInputComponent* TestComp_Third = AnInputComponent<UEnhancedInputComponent>(this, Data, -1);
206 Объявляет — int32 TestValue = 0;
209 Вызывает TestComp_First->BindActionValueLambda(Action, ETriggerEvent::Triggered, [this, &TestValue](const FInputActionValue& Val) { TestTrue(TEXT("The higher priority input component was processed first"), TestValue == 0); TestValue++; })
215 Вызывает TestComp_Second->BindActionValueLambda(Action, ETriggerEvent::Triggered, [this, &TestValue](const FInputActionValue& Val) { TestTrue(TEXT("The lower priority input component was processed second"), TestValue == 1); TestValue++; })
221 Вызывает TestComp_Third->BindActionValueLambda(Action, ETriggerEvent::Triggered, [this, &TestValue](const FInputActionValue& Val) { TestTrue(TEXT("The lowest priority input component was processed last"), TestValue == 2); TestValue++; })
228 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
229 Вызывает AND(InputIsTicked(Data))
232 Вызывает TestTrue(TEXT("Both input component bindings were fired"), TestValue == 3)
234 Возвращает true
```

<a id="sym-186946"></a>

## FInputStackOrdering::RunTest::__anon3454e0990102

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 210 · function

```
FInputStackOrdering::RunTest::__anon3454e0990102(const FInputActionValue& Val)
```

Лямбда AST · строки 210–213

```
209 Захват лямбды — [this, &TestValue]
211 Вызывает TestTrue(TEXT("The higher priority input component was processed first"), TestValue == 0)
212 Операция — TestValue++
```

<a id="sym-186947"></a>

## FInputStackOrdering::RunTest::__anon3454e0990202

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 216 · function

```
FInputStackOrdering::RunTest::__anon3454e0990202(const FInputActionValue& Val)
```

Лямбда AST · строки 216–219

```
215 Захват лямбды — [this, &TestValue]
217 Вызывает TestTrue(TEXT("The lower priority input component was processed second"), TestValue == 1)
218 Операция — TestValue++
```

<a id="sym-186948"></a>

## FInputStackOrdering::RunTest::__anon3454e0990302

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 222 · function

```
FInputStackOrdering::RunTest::__anon3454e0990302(const FInputActionValue& Val)
```

Лямбда AST · строки 222–225

```
221 Захват лямбды — [this, &TestValue]
223 Вызывает TestTrue(TEXT("The lowest priority input component was processed last"), TestValue == 2)
224 Операция — TestValue++
```

<a id="sym-186949"></a>

## FInputStackConsumption::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 239 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputStackConsumption,"Input.Processing.Consumption.Components",BasicBindingTestFlags)bool FInputStackConsumption::RunTest(const FString & Parameters)
```

AST · строки 239–280

```
241 Объявляет — UControllablePlayer& Data = GIVEN(ABasicBindingTest(this, EInputActionValueType::Boolean));
244 Объявляет — UInputAction* Action = FInputTestHelper::FindAction(Data, TestAction);
247 Объявляет — UEnhancedInputComponent* TestComp_First = AnInputComponent<UEnhancedInputComponent>(this, Data, 10);
248 Объявляет — UEnhancedInputComponent* TestComp_Second = AnInputComponent<UEnhancedInputComponent>(this, Data, 5);
250 Объявляет — int32 TestValue = 0;
251 Объявляет — constexpr int32 SuccessfulTestValue = 47;
254 Объявляет — FEnhancedInputActionEventBinding& FirstHandle = TestComp_First->BindActionValueLambda(Action, ETriggerEvent::Triggered, [this, &TestValue](const FInputActionValue& Val) { TestTrue(TEXT("The higher priority input component was processed first"), TestValue == 0); TestValue = SuccessfulTestValue; });
260 Вызывает FirstHandle.SetShouldConsume(true)
262 Вызывает TestTrue(TEXT("The bound delegate is correctly flagged to consume"), FirstHandle.ShouldConsume())
264 Объявляет — FEnhancedInputActionEventBinding& SecondHandle = TestComp_Second->BindActionValueLambda(Action, ETriggerEvent::Triggered, [this, &TestValue](const FInputActionValue& Val) { TestFalse(TEXT("The lower priority input component was incorrectly triggered"), true); TestValue = -1; });
270 Вызывает TestFalse(TEXT("The second bound delegate is correctly flagged to NOT consume"), SecondHandle.ShouldConsume())
273 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
274 Вызывает AND(InputIsTicked(Data))
277 Вызывает TestTrue(TEXT("Only the first delegate binding was fired"), TestValue == SuccessfulTestValue)
279 Возвращает true
```

<a id="sym-186950"></a>

## FInputStackConsumption::RunTest::__anon3454e0990402

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 255 · function

```
FInputStackConsumption::RunTest::__anon3454e0990402(const FInputActionValue& Val)
```

Лямбда AST · строки 255–258

```
254 Захват лямбды — [this, &TestValue]
256 Вызывает TestTrue(TEXT("The higher priority input component was processed first"), TestValue == 0)
257 Записывает в TestValue значение SuccessfulTestValue
```

<a id="sym-186951"></a>

## FInputStackConsumption::RunTest::__anon3454e0990502

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 265 · function

```
FInputStackConsumption::RunTest::__anon3454e0990502(const FInputActionValue& Val)
```

Лямбда AST · строки 265–268

```
264 Захват лямбды — [this, &TestValue]
266 Вызывает TestFalse(TEXT("The lower priority input component was incorrectly triggered"), true)
267 Записывает в TestValue значение -1
```

<a id="sym-186952"></a>

## FInputStackConsumptionMappingContexts::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 288 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputStackConsumptionMappingContexts,"Input.Processing.Consumption.MappingContexts",BasicBindingTestFlags)bool FInputStackConsumptionMappingContexts::RunTest(const FString & Parameters)
```

AST · строки 288–339

```
290 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
293 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
295 Вызывает TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
297 Объявляет — UEnhancedInputComponent* InputComponent = Data.InputComponent.Get();
298 Вызывает TestNotNull(TEXT("Valid input component"),InputComponent)
301 Объявляет — static FName IMC_HighPri_Name = TEXT("HighPriContext");
302 Объявляет — UInputAction* Action_A = AnInputAction(Data, TestAction, EInputActionValueType::Boolean);
303 Вызывает TestNotNull("Mock Input Action", Action_A)
304 Объявляет — UInputMappingContext* IMC_HighPri = AnInputContextIsAppliedToAPlayer(Data, IMC_HighPri_Name, 10);
305 Вызывает TestNotNull("Mock Input Mapping IMC_HighPri", IMC_HighPri)
306 Вызывает AnActionIsMappedToAKey(Data, IMC_HighPri_Name, TestAction, EKeys::X)
309 Объявляет — static FName IMC_LowPri_Name = TEXT("LowPriContext");
310 Объявляет — UInputAction* Action_B = AnInputAction(Data, TestAction2, EInputActionValueType::Boolean);
311 Вызывает TestNotNull("Mock Input Action", Action_B)
312 Объявляет — UInputMappingContext* IMC_LowPri = AnInputContextIsAppliedToAPlayer(Data, IMC_LowPri_Name, 5);
313 Вызывает TestNotNull("Mock Input Mapping IMC_LowPri", IMC_LowPri)
314 Вызывает AnActionIsMappedToAKey(Data, IMC_LowPri_Name, TestAction2, EKeys::X)
316 Объявляет — int32 TestValue = 0;
317 Объявляет — constexpr int32 SuccessfulTestValue = 47;
320 Вызывает InputComponent->BindActionValueLambda(Action_A, ETriggerEvent::Triggered, [this, &TestValue](const FInputActionValue& Val) { TestTrue(TEXT("The higher priority input component was processed first"), TestValue == 0); TestValue = SuccessfulTestValue; })
326 Вызывает InputComponent->BindActionValueLambda(Action_B, ETriggerEvent::Triggered, [this, &TestValue](const FInputActionValue& Val) { TestFalse(TEXT("The lower priority input mapping context action was incorrectly triggered"), true); TestValue = -1; })
333 Вызывает WHEN(AKeyIsActuated(Data, EKeys::X))
334 Вызывает AND(InputIsTicked(Data))
336 Вызывает TestTrue(TEXT("Only the first delegate binding to the higher priority IMC was fired"), TestValue == SuccessfulTestValue)
338 Возвращает true
```

<a id="sym-186953"></a>

## FInputStackConsumptionMappingContexts::RunTest::__anon3454e0990602

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 321 · function

```
FInputStackConsumptionMappingContexts::RunTest::__anon3454e0990602(const FInputActionValue& Val)
```

Лямбда AST · строки 321–324

```
320 Захват лямбды — [this, &TestValue]
322 Вызывает TestTrue(TEXT("The higher priority input component was processed first"), TestValue == 0)
323 Записывает в TestValue значение SuccessfulTestValue
```

<a id="sym-186954"></a>

## FInputStackConsumptionMappingContexts::RunTest::__anon3454e0990702

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 327 · function

```
FInputStackConsumptionMappingContexts::RunTest::__anon3454e0990702(const FInputActionValue& Val)
```

Лямбда AST · строки 327–330

```
326 Захват лямбды — [this, &TestValue]
328 Вызывает TestFalse(TEXT("The lower priority input mapping context action was incorrectly triggered"), true)
329 Записывает в TestValue значение -1
```

<a id="sym-186955"></a>

## FInputStackConsumptionMappingContextsOfSamePri::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 344 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputStackConsumptionMappingContextsOfSamePri,"Input.Processing.Consumption.MappingContextsWithSamePri",BasicBindingTestFlags)bool FInputStackConsumptionMappingContextsOfSamePri::RunTest(const FString & Parameters)
```

AST · строки 344–400

```
346 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
349 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
351 Вызывает TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
353 Объявляет — UEnhancedInputComponent* InputComponent = Data.InputComponent.Get();
354 Вызывает TestNotNull(TEXT("Valid input component"),InputComponent)
359 Объявляет — static FName IMC_HighPri_Name = TEXT("HighPriContext");
360 Объявляет — UInputAction* Action_A = AnInputAction(Data, TestAction, EInputActionValueType::Boolean);
361 Вызывает TestNotNull("Mock Input Action", Action_A)
362 Объявляет — UInputMappingContext* IMC_HighPri = AnInputContextIsAppliedToAPlayer(Data, IMC_HighPri_Name, 1);
363 Вызывает TestNotNull("Mock Input Mapping IMC_HighPri", IMC_HighPri)
364 Вызывает AnActionIsMappedToAKey(Data, IMC_HighPri_Name, TestAction, EKeys::X)
367 Объявляет — static FName IMC_LowPri_Name = TEXT("LowPriContext");
368 Объявляет — UInputAction* Action_B = AnInputAction(Data, TestAction2, EInputActionValueType::Boolean);
369 Вызывает TestNotNull("Mock Input Action", Action_B)
370 Объявляет — UInputMappingContext* IMC_LowPri = AnInputContextIsAppliedToAPlayer(Data, IMC_LowPri_Name, 1);
371 Вызывает TestNotNull("Mock Input Mapping IMC_LowPri", IMC_LowPri)
372 Вызывает AnActionIsMappedToAKey(Data, IMC_LowPri_Name, TestAction2, EKeys::X)
374 Объявляет — int32 TestValue = 0;
376 Объявляет — constexpr int32 SuccessfulBinding_A = 2;
377 Объявляет — constexpr int32 SuccessfulBinding_B = 7;
378 Объявляет — constexpr int32 SuccessfulBinding_Total = SuccessfulBinding_A + SuccessfulBinding_B;
381 Вызывает InputComponent->BindActionValueLambda(Action_A, ETriggerEvent::Triggered, [&TestValue](const FInputActionValue&) { TestValue += SuccessfulBinding_A; })
386 Вызывает InputComponent->BindActionValueLambda(Action_B, ETriggerEvent::Triggered, [&TestValue](const FInputActionValue&) { TestValue += SuccessfulBinding_B; })
392 Вызывает WHEN(AKeyIsActuated(Data, EKeys::X))
393 Вызывает AND(InputIsTicked(Data))
397 Вызывает TestTrue(TEXT("The mapping context which was most recently added is the one called."), TestValue == SuccessfulBinding_B)
399 Возвращает true
```

<a id="sym-186956"></a>

## FInputStackConsumptionMappingContextsOfSamePri::RunTest::__anon3454e0990802

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 382 · function

```
FInputStackConsumptionMappingContextsOfSamePri::RunTest::__anon3454e0990802(const FInputActionValue&)
```

Лямбда AST · строки 382–384

```
381 Захват лямбды — [&TestValue]
383 Обновляет TestValue операцией += с SuccessfulBinding_A
```

<a id="sym-186957"></a>

## FInputStackConsumptionMappingContextsOfSamePri::RunTest::__anon3454e0990902

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputBindingTest.cpp, строка 387 · function

```
FInputStackConsumptionMappingContextsOfSamePri::RunTest::__anon3454e0990902(const FInputActionValue&)
```

Лямбда AST · строки 387–389

```
386 Захват лямбды — [&TestValue]
388 Обновляет TestValue операцией += с SuccessfulBinding_B
```

<a id="sym-186958"></a>

## ABasicActionTriggerTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputIntegrationTest.cpp, строка 11 · function

```
UControllablePlayer & ABasicActionTriggerTest(FAutomationTestBase * Test,EInputActionValueType ForValueType=EInputActionValueType::Axis1D)
```

Границы Ctags · строки 11–29

```
13 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
17 Объявляет — UControllablePlayer& Data = GIVEN(AControllablePlayer(World));
19 Вызывает Test->TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
21 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
22 Вызывает AND(AnInputAction(Data, TestAction, ForValueType))
23 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey))
24 Записывает в GActionTrigger значение AND(ATriggerIsAppliedToAnAction(Data, NewObject<T>(), TestAction))
28 Возвращает Data
```

<a id="sym-186959"></a>

## FInputIntegrationTriggerPressedTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputIntegrationTest.cpp, строка 37 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputIntegrationTriggerPressedTest,"Input.Integration.Triggers.Pressed",BasicIntegrationTestFlags)bool FInputIntegrationTriggerPressedTest::RunTest(const FString & Parameters)
```

AST · строки 37–57

```
40 Вызывает GIVEN(UControllablePlayer& Data = ABasicActionTriggerTest<UInputTriggerPressed>(this))
41 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
42 Вызывает AND(InputIsTicked(Data))
43 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
46 Вызывает WHEN(InputIsTicked(Data))
47 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
49 Вызывает WHEN(InputIsTicked(Data))
50 Вызывает THEN(HoldingKeyDoesNotTrigger(Data, TestAction))
53 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
54 Вызывает THEN(ReleasingKeyDoesNotTrigger(Data, TestAction))
56 Возвращает true
```

<a id="sym-186960"></a>

## FInputIntegrationTriggerDownTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputIntegrationTest.cpp, строка 61 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputIntegrationTriggerDownTest,"Input.Integration.Triggers.Down",BasicIntegrationTestFlags)bool FInputIntegrationTriggerDownTest::RunTest(const FString & Parameters)
```

AST · строки 61–87

```
64 Вызывает GIVEN(UControllablePlayer& Data = ABasicActionTriggerTest<UInputTriggerDown>(this))
65 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
66 Вызывает AND(InputIsTicked(Data))
67 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
70 Объявляет — const int32 HoldTicks = 100;
71 Цикл — for (int32 i = 0; i < HoldTicks; ++i)
74   Вызывает WHEN(InputIsTicked(Data))
75   Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
79 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
80 Вызывает AND(InputIsTicked(Data))
81 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
83 Вызывает WHEN(InputIsTicked(Data))
84 Вызывает THEN(ReleasingKeyDoesNotTrigger(Data, TestAction))
86 Возвращает true
```

<a id="sym-186961"></a>

## FInputIntegrationTriggerReleasedTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputIntegrationTest.cpp, строка 91 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputIntegrationTriggerReleasedTest,"Input.Integration.Triggers.Released",BasicIntegrationTestFlags)bool FInputIntegrationTriggerReleasedTest::RunTest(const FString & Parameters)
```

AST · строки 91–115

```
94 Вызывает GIVEN(UControllablePlayer& Data = ABasicActionTriggerTest<UInputTriggerReleased>(this))
95 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
96 Вызывает AND(InputIsTicked(Data))
97 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
100 Вызывает WHEN(InputIsTicked(Data))
101 Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
104 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
105 Вызывает AND(InputIsTicked(Data))
106 Вызывает THEN(ReleasingKeyTriggersAction(Data, TestAction))
108 Вызывает WHEN(InputIsTicked(Data))
109 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
111 Вызывает WHEN(InputIsTicked(Data))
112 Вызывает THEN(ReleasingKeyDoesNotTrigger(Data, TestAction))
114 Возвращает true
```

<a id="sym-186962"></a>

## FInputIntegrationTriggerHoldTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputIntegrationTest.cpp, строка 119 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputIntegrationTriggerHoldTest,"Input.Integration.Triggers.Hold",BasicIntegrationTestFlags)bool FInputIntegrationTriggerHoldTest::RunTest(const FString & Parameters)
```

AST · строки 119–179

```
121 Объявляет — const float FrameTime = 1.f / 60.f;
122 Объявляет — const int HoldFrames = 30;
124 Вызывает GIVEN(UControllablePlayer& Data = ABasicActionTriggerTest<UInputTriggerHold>(this))
126 Объявляет — UInputTriggerHold* HoldTrigger = Cast<UInputTriggerHold>(GActionTrigger);
127 Вызывает TestNotNull(TEXT("Succesfully created a Hold trigger"), HoldTrigger)
128 Записывает в HoldTrigger->HoldTimeThreshold значение FrameTime * HoldFrames
129 Записывает в HoldTrigger->bIsOneShot значение false
134 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
135 Вызывает AND(InputIsTicked(Data, FrameTime))
136 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
139 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
140 Вызывает AND(InputIsTicked(Data, FrameTime))
141 Вызывает THEN(ReleasingKeyTriggersCanceled(Data, TestAction))
144 Вызывает WHEN(InputIsTicked(Data, FrameTime))
145 Вызывает THEN(ReleasingKeyDoesNotTrigger(Data, TestAction))
148 Вызывает InputIsTicked(Data, FrameTime)
151 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
152 Вызывает AND(InputIsTicked(Data, FrameTime))
153 Вызывает THEN(PressingKeyTriggersStarted(Data, TestAction))
156 Цикл — for (int HoldFrame = 1; HoldFrame < HoldFrames - 1; ++HoldFrame)
158   Вызывает WHEN(InputIsTicked(Data, FrameTime))
159   Вызывает THEN(HoldingKeyTriggersOngoing(Data, TestAction))
163 Вызывает WHEN(InputIsTicked(Data, FrameTime))
164 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
167 Вызывает WHEN(InputIsTicked(Data, FrameTime))
168 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
171 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
172 Вызывает AND(InputIsTicked(Data, FrameTime))
173 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
175 Вызывает WHEN(InputIsTicked(Data, FrameTime))
176 Вызывает THEN(ReleasingKeyDoesNotTrigger(Data, TestAction))
178 Возвращает true
```

<a id="sym-186963"></a>

## ABasicModifierExtTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierExtendedTest.cpp, строка 14 · function

```
UControllablePlayer & ABasicModifierExtTest(FAutomationTestBase * Test,EInputActionValueType ForValueType)
```

Границы Ctags · строки 14–26

```
16 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
19 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
21 Вызывает Test->TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
22 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
23 Вызывает AND(AnInputAction(Data, TestAction, ForValueType))
25 Возвращает Data
```

<a id="sym-186964"></a>

## GetModExtActionValue

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierExtendedTest.cpp, строка 29 · function

```
float GetModExtActionValue(UControllablePlayer & Data,FName ActionName)
```

AST · строки 29–32

```
31 Возвращает FInputTestHelper::GetActionData(Data, ActionName).GetValue().Get<float>()
```

<a id="sym-186965"></a>

## FX

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierExtendedTest.cpp, строка 35 · function

```
float FX(const FVector & V)
```

AST · строки 35–35

```
35 Возвращает (float)V.X
```

<a id="sym-186966"></a>

## FY

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierExtendedTest.cpp, строка 36 · function

```
float FY(const FVector & V)
```

AST · строки 36–36

```
36 Возвращает (float)V.Y
```

<a id="sym-186967"></a>

## FZ

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierExtendedTest.cpp, строка 37 · function

```
float FZ(const FVector & V)
```

AST · строки 37–37

```
37 Возвращает (float)V.Z
```

<a id="sym-186968"></a>

## FInputModifierSwizzleAxisTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierExtendedTest.cpp, строка 45 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputModifierSwizzleAxisTest,"Input.Modifiers.SwizzleAxis",BasicModifierExtTestFlags)bool FInputModifierSwizzleAxisTest::RunTest(const FString & Parameters)
```

AST · строки 45–115

```
49 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierExtTest(this, EInputActionValueType::Axis2D));
51 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, EKeys::Gamepad_Left2D))
53 Объявляет — UInputModifierSwizzleAxis* Swizzle = AND(Cast<UInputModifierSwizzleAxis>(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierSwizzleAxis>(), TestContext, TestAction, EKeys::Gamepad_Left2D)));
55 Вызывает check(Swizzle)
56 Записывает в Swizzle->Order значение EInputAxisSwizzle::YXZ
59 Вызывает WHEN(AKeyIsActuated(Data, EKeys::Gamepad_LeftX, 0.6f))
60 Вызывает AND(AKeyIsActuated(Data, EKeys::Gamepad_LeftY, 0.8f))
61 Вызывает AND(InputIsTicked(Data))
62 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
64 Объявляет — FVector Result = FInputTestHelper::GetTriggered<FVector>(Data, TestAction);
65 Вызывает AND(TestEqual(TEXT("YXZ swap: X becomes Y"), FX(Result), 0.8f))
66 Вызывает AND(TestEqual(TEXT("YXZ swap: Y becomes X"), FY(Result), 0.6f))
72 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierExtTest(this, EInputActionValueType::Axis3D));
74 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis))
76 Объявляет — UInputModifierSwizzleAxis* Swizzle = AND(Cast<UInputModifierSwizzleAxis>(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierSwizzleAxis>(), TestContext, TestAction, TestAxis)));
78 Вызывает check(Swizzle)
79 Записывает в Swizzle->Order значение EInputAxisSwizzle::ZYX
82 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.7f))
83 Вызывает AND(InputIsTicked(Data))
84 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
86 Объявляет — FVector Result = FInputTestHelper::GetTriggered<FVector>(Data, TestAction);
87 Вызывает AND(TestEqual(TEXT("ZYX: X moved to Z"), FX(Result), 0.f))
88 Вызывает AND(TestEqual(TEXT("ZYX: Y unchanged (zero)"), FY(Result), 0.f))
89 Вызывает AND(TestEqual(TEXT("ZYX: Z receives X value"), FZ(Result), 0.7f))
95 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierExtTest(this, EInputActionValueType::Axis3D));
97 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis))
99 Объявляет — UInputModifierSwizzleAxis* Swizzle = AND(Cast<UInputModifierSwizzleAxis>(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierSwizzleAxis>(), TestContext, TestAction, TestAxis)));
101 Вызывает check(Swizzle)
102 Записывает в Swizzle->Order значение EInputAxisSwizzle::XZY
104 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.5f))
105 Вызывает AND(InputIsTicked(Data))
106 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
108 Объявляет — FVector Result = FInputTestHelper::GetTriggered<FVector>(Data, TestAction);
109 Вызывает AND(TestEqual(TEXT("XZY: X unchanged"), FX(Result), 0.5f))
110 Вызывает AND(TestEqual(TEXT("XZY: Y and Z both zero (swapped zeros)"), FY(Result), 0.f))
111 Вызывает AND(TestEqual(TEXT("XZY: Z unchanged (swapped from zero Y)"), FZ(Result), 0.f))
114 Возвращает true
```

<a id="sym-186969"></a>

## FInputModifierNegatePerAxisTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierExtendedTest.cpp, строка 123 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputModifierNegatePerAxisTest,"Input.Modifiers.Negate.PerAxis",BasicModifierExtTestFlags)bool FInputModifierNegatePerAxisTest::RunTest(const FString & Parameters)
```

AST · строки 123–221

```
130 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierExtTest(this, EInputActionValueType::Axis2D));
132 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, EKeys::Gamepad_Left2D))
134 Объявляет — UInputModifierNegate* Negate = AND(Cast<UInputModifierNegate>(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierNegate>(), TestContext, TestAction, EKeys::Gamepad_Left2D)));
136 Вызывает check(Negate)
137 Записывает в Negate->bX значение true
138 Записывает в Negate->bY значение false
139 Записывает в Negate->bZ значение false
141 Вызывает WHEN(AKeyIsActuated(Data, EKeys::Gamepad_LeftX, 0.5f))
142 Вызывает AND(AKeyIsActuated(Data, EKeys::Gamepad_LeftY, 0.5f))
143 Вызывает AND(InputIsTicked(Data))
144 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
146 Объявляет — FVector Result = FInputTestHelper::GetTriggered<FVector>(Data, TestAction);
147 Вызывает AND(TestEqual(TEXT("Negate X only: X negated"), FX(Result), -0.5f))
148 Вызывает AND(TestEqual(TEXT("Negate X only: Y unchanged"), FY(Result), 0.5f))
153 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierExtTest(this, EInputActionValueType::Axis2D));
155 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, EKeys::Gamepad_Left2D))
157 Объявляет — UInputModifierNegate* Negate = AND(Cast<UInputModifierNegate>(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierNegate>(), TestContext, TestAction, EKeys::Gamepad_Left2D)));
159 Вызывает check(Negate)
160 Записывает в Negate->bX значение false
161 Записывает в Negate->bY значение true
162 Записывает в Negate->bZ значение false
164 Вызывает WHEN(AKeyIsActuated(Data, EKeys::Gamepad_LeftX, 0.5f))
165 Вызывает AND(AKeyIsActuated(Data, EKeys::Gamepad_LeftY, 0.5f))
166 Вызывает AND(InputIsTicked(Data))
167 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
169 Объявляет — FVector Result = FInputTestHelper::GetTriggered<FVector>(Data, TestAction);
170 Вызывает AND(TestEqual(TEXT("Negate Y only: X unchanged"), FX(Result), 0.5f))
171 Вызывает AND(TestEqual(TEXT("Negate Y only: Y negated"), FY(Result), -0.5f))
176 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierExtTest(this, EInputActionValueType::Axis2D));
178 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, EKeys::Gamepad_Left2D))
180 Объявляет — UInputModifierNegate* Negate = AND(Cast<UInputModifierNegate>(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierNegate>(), TestContext, TestAction, EKeys::Gamepad_Left2D)));
182 Вызывает check(Negate)
183 Записывает в Negate->bX значение true
184 Записывает в Negate->bY значение true
185 Записывает в Negate->bZ значение false
187 Вызывает WHEN(AKeyIsActuated(Data, EKeys::Gamepad_LeftX, 0.5f))
188 Вызывает AND(AKeyIsActuated(Data, EKeys::Gamepad_LeftY, 0.5f))
189 Вызывает AND(InputIsTicked(Data))
190 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
192 Объявляет — FVector Result = FInputTestHelper::GetTriggered<FVector>(Data, TestAction);
193 Вызывает AND(TestEqual(TEXT("Negate X+Y: X negated"), FX(Result), -0.5f))
194 Вызывает AND(TestEqual(TEXT("Negate X+Y: Y negated"), FY(Result), -0.5f))
199 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierExtTest(this, EInputActionValueType::Axis2D));
201 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, EKeys::Gamepad_Left2D))
203 Объявляет — UInputModifierNegate* Negate = AND(Cast<UInputModifierNegate>(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierNegate>(), TestContext, TestAction, EKeys::Gamepad_Left2D)));
205 Вызывает check(Negate)
206 Записывает в Negate->bX значение false
207 Записывает в Negate->bY значение false
208 Записывает в Negate->bZ значение false
210 Вызывает WHEN(AKeyIsActuated(Data, EKeys::Gamepad_LeftX, 0.5f))
211 Вызывает AND(AKeyIsActuated(Data, EKeys::Gamepad_LeftY, 0.5f))
212 Вызывает AND(InputIsTicked(Data))
213 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
215 Объявляет — FVector Result = FInputTestHelper::GetTriggered<FVector>(Data, TestAction);
216 Вызывает AND(TestEqual(TEXT("No negate: X unchanged"), FX(Result), 0.5f))
217 Вызывает AND(TestEqual(TEXT("No negate: Y unchanged"), FY(Result), 0.5f))
220 Возвращает true
```

<a id="sym-186970"></a>

## FInputModifierDeadZoneRadialTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierExtendedTest.cpp, строка 229 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputModifierDeadZoneRadialTest,"Input.Modifiers.DeadZone.Radial",BasicModifierExtTestFlags)bool FInputModifierDeadZoneRadialTest::RunTest(const FString & Parameters)
```

AST · строки 229–285

```
232 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierExtTest(this, EInputActionValueType::Axis2D));
234 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, EKeys::Gamepad_Left2D))
236 Объявляет — UInputModifierDeadZone* DeadZone = AND(Cast<UInputModifierDeadZone>(AModifierIsAppliedToAnAction(Data, NewObject<UInputModifierDeadZone>(), TestAction)));
238 Вызывает check(DeadZone)
239 Записывает в DeadZone->LowerThreshold значение 0.2f
240 Записывает в DeadZone->UpperThreshold значение 1.0f
241 Записывает в DeadZone->Type значение EDeadZoneType::Radial
244 Вызывает WHEN(AKeyIsActuated(Data, EKeys::Gamepad_LeftX, 0.1f))
245 Вызывает AND(AKeyIsActuated(Data, EKeys::Gamepad_LeftY, 0.f))
246 Вызывает AND(InputIsTicked(Data))
247 Вызывает THEN(PressingKeyDoesNotTrigger(Data, TestAction))
252 Объявляет — const float InputX = 0.3f;
253 Объявляет — const float InputY = 0.4f;
254 Объявляет — const float Magnitude = FMath::Sqrt(InputX * InputX + InputY * InputY);
255 Объявляет — const float ScaledMag = FMath::Min(1.f, FMath::Max(0.f, Magnitude - DeadZone->LowerThreshold) / (DeadZone->UpperThreshold - DeadZone->LowerThreshold));
256 Объявляет — const float ExpectedX = (InputX / Magnitude) * ScaledMag;
257 Объявляет — const float ExpectedY = (InputY / Magnitude) * ScaledMag;
259 Вызывает WHEN(AKeyIsActuated(Data, EKeys::Gamepad_LeftX, InputX))
260 Вызывает AND(AKeyIsActuated(Data, EKeys::Gamepad_LeftY, InputY))
261 Вызывает AND(InputIsTicked(Data))
262 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
264 Объявляет — FVector Result = FInputTestHelper::GetTriggered<FVector>(Data, TestAction);
265 Вызывает AND(TestEqual(TEXT("Radial deadzone: X component"), FX(Result), ExpectedX))
266 Вызывает AND(TestEqual(TEXT("Radial deadzone: Y component"), FY(Result), ExpectedY))
269 Вызывает WHEN(AKeyIsActuated(Data, EKeys::Gamepad_LeftX, 0.6f))
270 Вызывает AND(AKeyIsActuated(Data, EKeys::Gamepad_LeftY, 0.8f))
271 Вызывает AND(InputIsTicked(Data))
272 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
274 Записывает в Result значение FInputTestHelper::GetTriggered<FVector>(Data, TestAction)
275 Вызывает AND(TestEqual(TEXT("Radial deadzone: at upper threshold X"), FX(Result), 0.6f))
276 Вызывает AND(TestEqual(TEXT("Radial deadzone: at upper threshold Y"), FY(Result), 0.8f))
279 Вызывает WHEN(AKeyIsReleased(Data, EKeys::Gamepad_LeftX))
280 Вызывает AND(AKeyIsReleased(Data, EKeys::Gamepad_LeftY))
281 Вызывает AND(InputIsTicked(Data))
282 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
284 Возвращает true
```

<a id="sym-186971"></a>

## FInputModifierResponseCurveExponentialTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierExtendedTest.cpp, строка 293 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputModifierResponseCurveExponentialTest,"Input.Modifiers.ResponseCurveExponential",BasicModifierExtTestFlags)bool FInputModifierResponseCurveExponentialTest::RunTest(const FString & Parameters)
```

AST · строки 293–342

```
295 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierExtTest(this, EInputActionValueType::Axis1D));
297 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis))
299 Объявляет — UInputModifierResponseCurveExponential* Curve = AND(Cast<UInputModifierResponseCurveExponential>(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierResponseCurveExponential>(), TestContext, TestAction, TestAxis)));
301 Вызывает check(Curve)
304 Записывает в Curve->CurveExponent значение FVector(1.f, 1.f, 1.f)
305 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.5f))
306 Вызывает AND(InputIsTicked(Data))
307 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
308 Вызывает AND(TestEqual(TEXT("Exponent 1.0: identity"), GetModExtActionValue(Data, TestAction), 0.5f))
311 Записывает в Curve->CurveExponent значение FVector(2.f, 1.f, 1.f)
312 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.5f))
313 Вызывает AND(InputIsTicked(Data))
314 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
315 Вызывает AND(TestEqual(TEXT("Exponent 2.0 positive input"), GetModExtActionValue(Data, TestAction), 0.25f))
318 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, -0.5f))
319 Вызывает AND(InputIsTicked(Data))
320 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
321 Вызывает AND(TestEqual(TEXT("Exponent 2.0 negative input"), GetModExtActionValue(Data, TestAction), -0.25f))
324 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 1.0f))
325 Вызывает AND(InputIsTicked(Data))
326 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
327 Вызывает AND(TestEqual(TEXT("Exponent 2.0 at max input"), GetModExtActionValue(Data, TestAction), 1.0f))
330 Записывает в Curve->CurveExponent значение FVector(0.5f, 1.f, 1.f)
331 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.25f))
332 Вызывает AND(InputIsTicked(Data))
333 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
334 Вызывает AND(TestEqual(TEXT("Exponent 0.5 (sqrt): value expanded"), GetModExtActionValue(Data, TestAction), 0.5f))
337 Вызывает WHEN(AKeyIsReleased(Data, TestAxis))
338 Вызывает AND(InputIsTicked(Data))
339 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
341 Возвращает true
```

<a id="sym-186972"></a>

## FInputModifierScaleByDeltaTimeTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierExtendedTest.cpp, строка 350 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputModifierScaleByDeltaTimeTest,"Input.Modifiers.ScaleByDeltaTime",BasicModifierExtTestFlags)bool FInputModifierScaleByDeltaTimeTest::RunTest(const FString & Parameters)
```

AST · строки 350–382

```
352 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierExtTest(this, EInputActionValueType::Axis1D));
354 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis))
355 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierScaleByDeltaTime>(), TestContext, TestAction, TestAxis))
358 Объявляет — const float FrameTime = 1.f / 60.f;
359 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 1.0f))
360 Вызывает AND(InputIsTicked(Data, FrameTime))
361 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
362 Вызывает AND(TestEqual(TEXT("Scale by DeltaTime at 60fps"), GetModExtActionValue(Data, TestAction), 1.0f * FrameTime))
365 Объявляет — const float HalfRate = 1.f / 30.f;
366 Вызывает WHEN(InputIsTicked(Data, HalfRate))
367 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
368 Вызывает AND(TestEqual(TEXT("Scale by DeltaTime at 30fps"), GetModExtActionValue(Data, TestAction), 1.0f * HalfRate))
371 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.5f))
372 Вызывает AND(InputIsTicked(Data, FrameTime))
373 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
374 Вызывает AND(TestEqual(TEXT("Scale by DeltaTime: half magnitude"), GetModExtActionValue(Data, TestAction), 0.5f * FrameTime))
377 Вызывает WHEN(AKeyIsReleased(Data, TestAxis))
378 Вызывает AND(InputIsTicked(Data, FrameTime))
379 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
381 Возвращает true
```

<a id="sym-186973"></a>

## FInputModifierChainOrderTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierExtendedTest.cpp, строка 390 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputModifierChainOrderTest,"Input.Modifiers.ApplicationOrder",BasicModifierExtTestFlags)bool FInputModifierChainOrderTest::RunTest(const FString & Parameters)
```

AST · строки 390–447

```
400 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierExtTest(this, EInputActionValueType::Axis1D));
402 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis))
407 Объявляет — UInputModifierScalar* OrigScalar = NewObject<UInputModifierScalar>();
408 Записывает в OrigScalar->Scalar значение FVector(3.f, 3.f, 3.f)
409 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, OrigScalar, TestContext, TestAction, TestAxis))
412 Объявляет — UInputModifierDeadZone* OrigDeadZone = NewObject<UInputModifierDeadZone>();
413 Записывает в OrigDeadZone->LowerThreshold значение 0.5f
414 Записывает в OrigDeadZone->UpperThreshold значение 1.0f
415 Записывает в OrigDeadZone->Type значение EDeadZoneType::Axial
416 Вызывает AND(AModifierIsAppliedToAnAction(Data, OrigDeadZone, TestAction))
419 Объявляет — FEnhancedActionKeyMapping* LiveMap = FInputTestHelper::FindLiveActionMapping(Data, TestAction, TestAxis);
420 Вызывает check(LiveMap && !LiveMap->Modifiers.IsEmpty())
421 Объявляет — UInputModifierScalar* LiveScalar = Cast<UInputModifierScalar>(LiveMap->Modifiers[0]);
422 Вызывает check(LiveScalar)
425 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.2f))
426 Вызывает AND(InputIsTicked(Data))
429 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
431 Вызывает AND(TestEqual(TEXT("Mapping modifier ran before action modifier"), GetModExtActionValue(Data, TestAction), 0.2f))
435 Записывает в LiveScalar->Scalar значение FVector(1.f, 1.f, 1.f)
436 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.2f))
437 Вызывает AND(InputIsTicked(Data))
438 Вызывает THEN(HoldingKeyTriggersCompleted(Data, TestAction))
441 Записывает в LiveScalar->Scalar значение FVector(3.f, 3.f, 3.f)
442 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.2f))
443 Вызывает AND(InputIsTicked(Data))
444 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
446 Возвращает true
```

<a id="sym-186974"></a>

## TestActionIsActuated

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierTest.cpp, строка 12 · function

```
bool TestActionIsActuated(UControllablePlayer & Data,FName ActionName)
```

AST · строки 12–15

```
14 Возвращает FInputTestHelper::GetActionData(Data, ActionName).GetValue().Get<bool>()
```

<a id="sym-186975"></a>

## TestActionIsNotActuated

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierTest.cpp, строка 17 · function

```
bool TestActionIsNotActuated(UControllablePlayer & Data,FName ActionName)
```

AST · строки 17–20

```
19 Возвращает !FInputTestHelper::GetActionData(Data, ActionName).GetValue().Get<bool>()
```

<a id="sym-186976"></a>

## GetActionValue

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierTest.cpp, строка 22 · function

```
float GetActionValue(UControllablePlayer & Data,FName ActionName)
```

AST · строки 22–25

```
24 Возвращает FInputTestHelper::GetActionData(Data, ActionName).GetValue().Get<float>()
```

<a id="sym-186977"></a>

## ABasicModifierTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierTest.cpp, строка 29 · function

```
UControllablePlayer & ABasicModifierTest(FAutomationTestBase * Test,EInputActionValueType ForValueType)
```

Границы Ctags · строки 29–42

```
31 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
34 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
36 Вызывает Test->TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
37 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
38 Объявляет — UInputAction* Action = AND(AnInputAction(Data, TestAction, ForValueType));
41 Возвращает Data
```

<a id="sym-186978"></a>

## FInputModifieNegateTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierTest.cpp, строка 51 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputModifieNegateTest,"Input.Modifiers.Negate",BasicModifierTestFlags)bool FInputModifieNegateTest::RunTest(const FString & Parameters)
```

AST · строки 51–104

```
53 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierTest(this, EInputActionValueType::Axis1D));
56 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey))
57 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierNegate>(), TestContext, TestAction, TestKey))
63 Вызывает WHEN(InputIsTicked(Data))
64 Вызывает THEN(TestActionIsNotActuated(Data, TestAction))
69 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
70 Вызывает AND(InputIsTicked(Data))
71 Вызывает THEN(TestActionIsActuated(Data, TestAction))
72 Вызывает AND(TestEqual(TEXT("Key actuated press value"), GetActionValue(Data, TestAction), -1.f))
75 Вызывает WHEN(InputIsTicked(Data))
76 Вызывает THEN(TestActionIsActuated(Data, TestAction))
77 Вызывает AND(TestEqual(TEXT("Key actuated hold value"), GetActionValue(Data, TestAction), -1.f))
80 Вызывает WHEN(AKeyIsReleased(Data, TestKey))
81 Вызывает AND(InputIsTicked(Data))
82 Вызывает THEN(TestActionIsNotActuated(Data, TestAction))
84 Вызывает InputIsTicked(Data)
87 Вызывает WHEN(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis))
88 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierNegate>(), TestContext, TestAction, TestAxis))
89 Вызывает AND(AKeyIsActuated(Data, TestAxis, 0.5f))
90 Вызывает AND(InputIsTicked(Data))
91 Вызывает THEN(TestActionIsActuated(Data, TestAction))
92 Вызывает AND(TestEqual(TEXT("Axis inverted press value"), GetActionValue(Data, TestAction), -0.5f))
95 Вызывает WHEN(InputIsTicked(Data))
96 Вызывает AND(TestEqual(TEXT("Axis inverted hold value"), GetActionValue(Data, TestAction), -0.5f))
99 Вызывает WHEN(AKeyIsReleased(Data, TestAxis))
100 Вызывает AND(InputIsTicked(Data))
101 Вызывает THEN(TestActionIsNotActuated(Data, TestAction))
103 Возвращает true
```

<a id="sym-186979"></a>

## FInputModifierScalarTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierTest.cpp, строка 108 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputModifierScalarTest,"Input.Modifiers.Scalar",BasicModifierTestFlags)bool FInputModifierScalarTest::RunTest(const FString & Parameters)
```

AST · строки 108–145

```
110 Вызывает GIVEN(UControllablePlayer& Data = ABasicModifierTest(this, EInputActionValueType::Axis1D))
111 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis))
112 Вызывает AND(UInputModifierScalar* Scalar = Cast<UInputModifierScalar>(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierScalar>(), TestContext, TestAction, TestAxis)))
113 Вызывает check(Scalar)
116 Вызывает WHEN(InputIsTicked(Data))
117 Вызывает TestEqual(TEXT("No input value"), GetActionValue(Data, TestAction), 0.f)
120 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.5f))
121 Вызывает AND(InputIsTicked(Data))
122 Вызывает TestEqual(TEXT("Input value"), GetActionValue(Data, TestAction), 0.5f)
125 Объявляет — TArray<float> TestValues = { 0.5f, -0.5f, 2.f, -1000.f, 0.f };
126 Перебор — for(float TestValue : TestValues)
128   Вызывает WHEN(AKeyIsActuated(Data, TestAxis, TestValue))
129   Записывает в Scalar->Scalar значение FVector::OneVector * 1.f
130   Вызывает AND(InputIsTicked(Data))
131   Вызывает TestEqual(TEXT("Input value (new)"), GetActionValue(Data, TestAction), TestValue * (float)Scalar->Scalar.X)
134   Записывает в Scalar->Scalar значение FVector::OneVector * 0.5f
135   Вызывает WHEN(InputIsTicked(Data))
136   Вызывает TestEqual(TEXT("Input value (modify)"), GetActionValue(Data, TestAction), TestValue * (float)Scalar->Scalar.X)
139   Записывает в Scalar->Scalar значение FVector::OneVector * -2.f
140   Вызывает WHEN(InputIsTicked(Data))
141   Вызывает TestEqual(TEXT("Input value (negate)"), GetActionValue(Data, TestAction), TestValue * (float)Scalar->Scalar.X)
144 Возвращает true
```

<a id="sym-186980"></a>

## FInputModifierDeadzoneTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierTest.cpp, строка 150 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputModifierDeadzoneTest,"Input.Modifiers.DeadZone",BasicModifierTestFlags)bool FInputModifierDeadzoneTest::RunTest(const FString & Parameters)
```

AST · строки 150–205

```
152 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierTest(this, EInputActionValueType::Axis1D));
154 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis))
156 Объявляет — UInputModifierDeadZone* DeadZone = AND(Cast<UInputModifierDeadZone>(AModifierIsAppliedToAnAction(Data, NewObject<UInputModifierDeadZone>(), TestAction)));
158 Записывает в DeadZone->LowerThreshold значение 0.1f
161 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 1.f))
162 Вызывает AND(InputIsTicked(Data))
163 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
166 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, DeadZone->LowerThreshold * 0.5f))
167 Вызывает AND(InputIsTicked(Data))
168 Вызывает THEN(HoldingKeyTriggersCompleted(Data, TestAction))
171 Объявляет — TArray<float> Sample = { 0.01f, 0.0f, 0.02f, 0.07f, 0.01f };
172 Объявляет — const int NumSamples = 50;
173 Цикл — for (int32 i = 0; i < NumSamples; ++i)
175   Вызывает WHEN(AKeyIsActuated(Data, TestAxis, Sample[i % Sample.Num()]))
176   Вызывает AND(InputIsTicked(Data))
177   Вызывает THEN(HoldingKeyDoesNotTrigger(Data, TestAction))
181 Вызывает WHEN(AKeyIsReleased(Data, TestAxis))
182 Вызывает AND(InputIsTicked(Data))
183 Вызывает THEN(ReleasingKeyDoesNotTrigger(Data, TestAction))
187 Записывает в DeadZone->UpperThreshold значение 0.9f
188 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.5f))
189 Вызывает AND(InputIsTicked(Data))
190 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
193 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.9f))
194 Вызывает AND(InputIsTicked(Data))
195 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
196 Вызывает AND(TestEqual(TEXT("Upper threshold value at threshold"), GetActionValue(Data, TestAction), 1.f))
199 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.99f))
200 Вызывает AND(InputIsTicked(Data))
201 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
202 Вызывает AND(TestEqual(TEXT("Upper threshold value beyond threshold"), GetActionValue(Data, TestAction), 1.f))
204 Возвращает true
```

<a id="sym-186981"></a>

## FInputModifierUnscaledRadialDeadzoneTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierTest.cpp, строка 208 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputModifierUnscaledRadialDeadzoneTest,"Input.Modifiers.UnscaledRadialDeadZone",BasicModifierTestFlags)bool FInputModifierUnscaledRadialDeadzoneTest::RunTest(const FString & Parameters)
```

AST · строки 208–247

```
212 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierTest(this, EInputActionValueType::Axis1D));
214 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis2))
216 Объявляет — UInputModifierDeadZone* DeadZone = AND(Cast<UInputModifierDeadZone>(AModifierIsAppliedToAnAction(Data, NewObject<UInputModifierDeadZone>(), TestAction)));
218 Записывает в DeadZone->LowerThreshold значение 0.1f
219 Записывает в DeadZone->Type значение EDeadZoneType::UnscaledRadial
222 Вызывает WHEN(AKeyIsActuated(Data, TestAxis2, 0.5f))
223 Вызывает AND(InputIsTicked(Data))
224 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
225 Вызывает AND(TestEqual(TEXT("Positive Value is correct"), GetActionValue(Data, TestAction), 0.5f))
230 Объявляет — UControllablePlayer& Data = GIVEN(ABasicModifierTest(this, EInputActionValueType::Axis1D));
232 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis2))
234 Объявляет — UInputModifierDeadZone* DeadZone = AND(Cast<UInputModifierDeadZone>(AModifierIsAppliedToAnAction(Data, NewObject<UInputModifierDeadZone>(), TestAction)));
236 Записывает в DeadZone->LowerThreshold значение 0.1f
237 Записывает в DeadZone->Type значение EDeadZoneType::UnscaledRadial
240 Вызывает WHEN(AKeyIsActuated(Data, TestAxis2, -0.5f))
241 Вызывает AND(InputIsTicked(Data))
242 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
243 Вызывает AND(TestEqual(TEXT("Value is correct"), GetActionValue(Data, TestAction), -0.5f))
246 Возвращает true
```

<a id="sym-186982"></a>

## FInputModifierPerformanceTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierTest.cpp, строка 255 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputModifierPerformanceTest,"Input.Modifiers.Performance",BasicModifierTestFlags)bool FInputModifierPerformanceTest::RunTest(const FString & Parameters)
```

AST · строки 255–317

```
257 Вызывает GIVEN(UControllablePlayer& Data = ABasicModifierTest(this, EInputActionValueType::Axis3D))
258 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis))
261 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierScalar>(), TestContext, TestAction, TestAxis))
262 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierNegate>(), TestContext, TestAction, TestAxis))
263 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierDeadZone>(), TestContext, TestAction, TestAxis))
264 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierSwizzleAxis>(), TestContext, TestAction, TestAxis))
265 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, NewObject<UInputModifierFOVScaling>(), TestContext, TestAction, TestAxis))
268 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.84648f))
270 Объявляет — auto RunPerfTick = [&Data]() -> double { double Duration = 0.0; { FDurationTimer Timer{ Duration }; Timer.Start(); static constexpr int32 NumTicksToMeasure = 10000; for (int32 i = 0; i < NumTicksToMeasure; ++i) { // Tick the input stack, which will call the "ModifyRaw" function on every modifier we have AND(InputIsTicked(Data)); } Timer.Stop(); } return Duration; };
290 Объявляет — static constexpr int32 NumTimesToRun = 30;
292 Объявляет — TArray<double, TInlineAllocator<NumTimesToRun>> AverageTimings = {};
293 Цикл — for (int32 i = 0; i < NumTimesToRun; ++i)
295   Вызывает AverageTimings.Emplace(RunPerfTick())
298 Вызывает AverageTimings.Sort([](const double A, const double B) { return A < B; })
303 Объявляет — const double MinRun = *Algo::MinElement(AverageTimings);
304 Объявляет — const double MaxRun = *Algo::MaxElement(AverageTimings);
308 Вызывает check(AverageTimings.Num() % 2 == 0)
309 Объявляет — const double MedianTiming = (AverageTimings[NumTimesToRun / 2 - 1] + AverageTimings[NumTimesToRun / 2]) / 2;
309 Операция — ;
311 Вызывает UE_LOGF(LogEnhancedInput, Log, "Modifiers Perf Test (in seconds)... Median: %lf   Min: %lf   Max: %lf", MedianTiming, MinRun, MaxRun)
313 Вызывает TestLessEqual(TEXT("MinRun is less then max"), MinRun, MaxRun)
314 Вызывает TestNotEqual(TEXT("Median Time was calculated"), MedianTiming, 0.0)
316 Возвращает true
```

<a id="sym-186983"></a>

## FInputModifierPerformanceTest::RunTest::__anone2875dcd0102

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierTest.cpp, строка 271 · function

```
double FInputModifierPerformanceTest::RunTest::__anone2875dcd0102()
```

Лямбда AST · строки 271–287

```
270 Захват лямбды — [&Data]
272 Объявляет — double Duration = 0.0;
274 Объявляет — FDurationTimer Timer{ Duration };
275 Вызывает Timer.Start()
277 Объявляет — static constexpr int32 NumTicksToMeasure = 10000;
278 Цикл — for (int32 i = 0; i < NumTicksToMeasure; ++i)
281   Вызывает AND(InputIsTicked(Data))
284 Вызывает Timer.Stop()
286 Возвращает Duration
```

<a id="sym-186984"></a>

## FInputModifierPerformanceTest::RunTest::__anone2875dcd0202

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputModifierTest.cpp, строка 299 · function

```
FInputModifierPerformanceTest::RunTest::__anone2875dcd0202(const double A, const double B)
```

Лямбда AST · строки 299–301

```
298 Захват лямбды — []
300 Возвращает A < B
```

<a id="sym-186985"></a>

## ABasicPlayerMappableKeysTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputPlayerMappableKeysTests.cpp, строка 30 · function

```
UControllablePlayer & ABasicPlayerMappableKeysTest(FAutomationTestBase * Test)
```

Границы Ctags · строки 30–43

```
32 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
35 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
37 Вызывает Test->TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
39 Объявляет — UEnhancedInputUserSettings* Settings = Data.Subsystem->GetUserSettings();
40 Вызывает Test->TestNotNull("Mocked User Settings", Settings)
42 Возвращает Data
```

<a id="sym-186986"></a>

## APlayerMappableKeysTest_WithAction

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputPlayerMappableKeysTests.cpp, строка 46 · function

```
UControllablePlayer & APlayerMappableKeysTest_WithAction(FAutomationTestBase * Test,const FKey & DefaultKeyMapping=UE::Input::TestKeyX)
```

Границы Ctags · строки 46–77

```
48 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
51 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
53 Вызывает Test->TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
55 Объявляет — UEnhancedInputUserSettings* Settings = Data.Subsystem->GetUserSettings();
56 Вызывает Test->TestNotNull("Mocked User Settings", Settings)
59 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
61 Объявляет — TObjectPtr<UInputMappingContext>* IMC = Data.InputContext.Find(TestContext);
62 Вызывает Test->TestNotNull("Mock Mapping Context", IMC)
65 Объявляет — UInputAction* Action1 = AND(AnInputAction(Data, TestAction, EInputActionValueType::Axis2D));
68 Вызывает Test->TestNotNull("Mock Input Action", Action1)
71 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, DefaultKeyMapping))
73 Объявляет — const bool bRes = Settings->RegisterInputMappingContext(*IMC);
74 Вызывает Test->TestTrue("Registered Mock IMC", bRes)
76 Возвращает Data
```

<a id="sym-186987"></a>

## FRegisterIMCTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputPlayerMappableKeysTests.cpp, строка 91 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FRegisterIMCTest,"Input.PlayerMappableKeys.Registration",BasicPlayerMappableKeysTestFlags)bool FRegisterIMCTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 91–248

```
93 Объявляет — UControllablePlayer& Data = GIVEN(ABasicPlayerMappableKeysTest(this));
96 Объявляет — UEnhancedInputUserSettings* Settings = Data.Subsystem->GetUserSettings();
97 Вызывает TestNotNull("Mock Settings", Settings)
99 Объявляет — static const TArray<FMockKeyMappingData> IMC_Mappings = { // TestContext { TestAction, TestContext, UE::Input::TestKeyX, EInputActionValueType::Axis1D, EPlayerMappableKeySlot::First }, { TestAction2, TestContext, UE::Input::TestKeyY, EInputActionValueType::Axis2D, EPlayerMappableKeySlot::First }, { TestAction3, TestContext, UE::Input::TestKeyZ, EInputActionValueType::Axis3D, EPlayerMappableKeySlot::First }, { TestAction3, TestContext, UE::Input::TestKeyQ, EInputActionValueType::Axis3D, EPlayerMappableKeySlot::Second }, // UE::Input::TestContext_2 { TestAction4, UE::Input::TestContext_2, UE::Input::TestKeyA, EInputActionValueType::Axis1D, EPlayerMappableKeySlot::First }, { TestAction5, UE::Input::TestContext_2, UE::Input::TestKeyB, EInputActionValueType::Axis2D, EPlayerMappableKeySlot::First }, { TestAction6, UE::Input::TestContext_2, UE::Input::TestKeyC, EInputActionValueType::Axis3D, EPlayerMappableKeySlot::First }, };
113 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
114 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, UE::Input::TestContext_2, 0))
116 Перебор — for (const FMockKeyMappingData& KeyData : IMC_Mappings)
119   Объявляет — UInputAction* Action1 = AND(AnInputAction(Data, KeyData.ActionName, KeyData.ValueType));
121   Вызывает AND(AnActionIsMappedToAKey(Data, KeyData.ContextName, KeyData.ActionName, KeyData.DefaultKey))
125 Объявляет — TObjectPtr<UInputMappingContext>* IMC_1 = Data.InputContext.Find(TestContext);
126 Вызывает TestNotNull("Mock Mapping Context 1", IMC_1)
128 Объявляет — TObjectPtr<UInputMappingContext>* IMC_2 = Data.InputContext.Find(UE::Input::TestContext_2);
129 Вызывает TestNotNull("Mock Mapping Context 2", IMC_2)
132 Вызывает REMAPPABLEKEY_SUBTEST("Register Mapping Context")
134 Объявляет — const bool bRes = Settings->RegisterInputMappingContext(*IMC_1);
135 Вызывает TestTrue("Register Mock Input Mapping Context", bRes)
138 Объявляет — const TSet<TObjectPtr<const UInputMappingContext>>& RegisteredContexts = Settings->GetRegisteredInputMappingContexts();
139 Вызывает TestEqual("Num Registered Contexts", RegisteredContexts.Num(), 1)
142 Объявляет — const UEnhancedPlayerMappableKeyProfile* Profile = Settings->GetActiveKeyProfile();
143 Вызывает TestNotNull("Current Key Profile", Profile)
146 Объявляет — const TMap<FName, FKeyMappingRow>& Rows = Profile->GetPlayerMappingRows();
147 Вызывает TestEqual("Key Mapping Rows", Rows.Num(), 3)
151 Вызывает REMAPPABLEKEY_SUBTEST("Cannot re-register a context")
153 Объявляет — const bool bRes = Settings->RegisterInputMappingContext(*IMC_1);
154 Вызывает TestFalse("Re-registering the same IMC should be false", bRes)
157 Объявляет — const TSet<TObjectPtr<const UInputMappingContext>>& RegisteredContexts = Settings->GetRegisteredInputMappingContexts();
158 Вызывает TestEqual("Num Registered Contexts", RegisteredContexts.Num(), 1)
161 Вызывает REMAPPABLEKEY_SUBTEST("Register Multiple Mapping Contexts")
163 Объявляет — const bool bRes = Settings->RegisterInputMappingContext(*IMC_2);
164 Вызывает TestTrue("Register Mock Input Mapping Context 2", bRes)
166 Объявляет — const TSet<TObjectPtr<const UInputMappingContext>>& RegisteredContexts = Settings->GetRegisteredInputMappingContexts();
167 Вызывает TestEqual("Num Registered Contexts", RegisteredContexts.Num(), 2)
169 Объявляет — UEnhancedPlayerMappableKeyProfile* Profile = Settings->GetActiveKeyProfile();
170 Вызывает TestNotNull("Current Key Profile", Profile)
172 Объявляет — const TMap<FName, FKeyMappingRow>& Rows = Profile->GetPlayerMappingRows();
175 Вызывает TestEqual("Key Mapping Rows", Rows.Num(), 6)
178 Вызывает REMAPPABLEKEY_SUBTEST("Key Mappings Have Correct Number or registered mappings")
180 Объявляет — UEnhancedPlayerMappableKeyProfile* Profile = Settings->GetActiveKeyProfile();
181 Вызывает TestNotNull("Current Key Profile", Profile)
183 Перебор — for (const FMockKeyMappingData& KeyData : IMC_Mappings)
185   Объявляет — const FKeyMappingRow* Row = Profile->FindKeyMappingRow(KeyData.ActionName);
186   Вызывает TestNotNull("Mapping Row", Row)
188   Объявляет — UInputMappingContext* IMC = FInputTestHelper::FindContext(Data, KeyData.ContextName);
189   Объявляет — UInputAction* Action = FInputTestHelper::FindAction(Data, KeyData.ActionName);
192   Объявляет — auto IsCorrectAction = [&Action](const FEnhancedActionKeyMapping& Mapping) { return Mapping.Action == Action; };
193   Объявляет — const int32 NumMappingsToAction = Algo::CountIf(IMC->GetMappings(), IsCorrectAction);
194   Вызывает TestEqual("Correct Number of Rows", Row->Mappings.Num(), NumMappingsToAction)
197   Объявляет — FPlayerMappableKeyQueryOptions Opts = {};
198   Записывает в Opts.MappingName значение KeyData.ActionName
199   Записывает в Opts.KeyToMatch значение KeyData.DefaultKey
200   Записывает в Opts.SlotToMatch значение KeyData.ExpectedSlot
201   Записывает в Opts.bMatchBasicKeyTypes значение true
202   Записывает в Opts.bMatchKeyAxisType значение true
204   Объявляет — TArray<FKey> MappedKeys;
205   Вызывает Profile->QueryPlayerMappedKeys(Opts, MappedKeys)
207   Вызывает TestEqual("Number of mapped keys", MappedKeys.Num(), 1)
208   Если (!MappedKeys.IsEmpty())
210     Вызывает TestEqual("Mapped to the correct key", MappedKeys[0], KeyData.DefaultKey)
216 Вызывает REMAPPABLEKEY_SUBTEST("Unregister IMC_1")
218 Объявляет — const bool bRes = Settings->UnregisterInputMappingContext(*IMC_1);
219 Вызывает TestTrue("Register Mock Input Mapping Context 1", bRes)
221 Объявляет — const TSet<TObjectPtr<const UInputMappingContext>>& RegisteredContexts = Settings->GetRegisteredInputMappingContexts();
222 Вызывает TestEqual("Num Registered Contexts", RegisteredContexts.Num(), 1)
224 Объявляет — UEnhancedPlayerMappableKeyProfile* Profile = Settings->GetActiveKeyProfile();
225 Вызывает TestNotNull("Current Key Profile", Profile)
228 Объявляет — const TMap<FName, FKeyMappingRow>& Rows = Profile->GetPlayerMappingRows();
229 Вызывает TestEqual("Key Mapping Rows", Rows.Num(), 6)
232 Вызывает REMAPPABLEKEY_SUBTEST("Unregister IMC_2")
234 Объявляет — const bool bRes = Settings->UnregisterInputMappingContext(*IMC_2);
235 Вызывает TestTrue("Register Mock Input Mapping Context 2", bRes)
237 Объявляет — const TSet<TObjectPtr<const UInputMappingContext>>& RegisteredContexts = Settings->GetRegisteredInputMappingContexts();
238 Вызывает TestEqual("Num Registered Contexts", RegisteredContexts.Num(), 0)
240 Объявляет — UEnhancedPlayerMappableKeyProfile* Profile = Settings->GetActiveKeyProfile();
241 Вызывает TestNotNull("Current Key Profile", Profile)
243 Объявляет — const TMap<FName, FKeyMappingRow>& Rows = Profile->GetPlayerMappingRows();
244 Вызывает TestEqual("Key Mapping Rows", Rows.Num(), 6)
247 Возвращает true
```

<a id="sym-186988"></a>

## FRegisterIMCTest::RunTest::__anonf14c64fc0102

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputPlayerMappableKeysTests.cpp, строка 192 · function

```
FRegisterIMCTest::RunTest::__anonf14c64fc0102(const FEnhancedActionKeyMapping& Mapping)
```

Лямбда AST · строки 192–192

```
192 Захват лямбды — [&Action]
192 Возвращает Mapping.Action == Action
```

<a id="sym-186989"></a>

## FMapPlayerKeyTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputPlayerMappableKeysTests.cpp, строка 254 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMapPlayerKeyTest,"Input.PlayerMappableKeys.Map",BasicPlayerMappableKeysTestFlags)bool FMapPlayerKeyTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 254–312

```
256 Объявляет — UControllablePlayer& Data = GIVEN(APlayerMappableKeysTest_WithAction(this));
259 Объявляет — UEnhancedInputUserSettings* Settings = Data.Subsystem->GetUserSettings();
260 Вызывает TestNotNull("Mock Settings", Settings)
262 Объявляет — UEnhancedPlayerMappableKeyProfile* Profile = Settings->GetActiveKeyProfile();
263 Вызывает TestNotNull("Current Key Profile", Profile)
265 Объявляет — FGameplayTagContainer ErrorReason;
268 Объявляет — FMapPlayerKeyArgs Args = {};
269 Записывает в Args.MappingName значение TestAction
270 Записывает в Args.NewKey значение UE::Input::TestKeyZ
271 Записывает в Args.Slot значение EPlayerMappableKeySlot::First
273 Вызывает Settings->MapPlayerKey(Args, OUT ErrorReason)
275 Вызывает TestTrue("No Error Reason", ErrorReason.IsEmpty())
278 Объявляет — FPlayerMappableKeyQueryOptions Opts = {};
279 Записывает в Opts.MappingName значение Args.MappingName
280 Записывает в Opts.KeyToMatch значение Args.NewKey
281 Записывает в Opts.SlotToMatch значение Args.Slot
283 Объявляет — TArray<FKey> MappedKeys;
284 Вызывает Profile->QueryPlayerMappedKeys(Opts, MappedKeys)
286 Вызывает TestEqual("Number of mapped keys", MappedKeys.Num(), 1)
287 Если (!MappedKeys.IsEmpty())
289   Вызывает TestEqual("re-mapped to the correct key", MappedKeys[0], Args.NewKey)
293 Записывает в Args.Slot значение EPlayerMappableKeySlot::Third
294 Записывает в Args.NewKey значение UE::Input::TestKeyA
295 Записывает в Args.bCreateMatchingSlotIfNeeded значение true
297 Вызывает Settings->MapPlayerKey(Args, OUT ErrorReason)
298 Вызывает TestTrue("No Error Reason", ErrorReason.IsEmpty())
300 Записывает в Opts.MappingName значение Args.MappingName
301 Записывает в Opts.KeyToMatch значение Args.NewKey
302 Записывает в Opts.SlotToMatch значение Args.Slot
303 Вызывает Profile->QueryPlayerMappedKeys(Opts, MappedKeys)
305 Вызывает TestEqual("Number of mapped keys", MappedKeys.Num(), 1)
306 Если (!MappedKeys.IsEmpty())
308   Вызывает TestEqual("Added a new slot correctly", MappedKeys[0], Args.NewKey)
311 Возвращает true
```

<a id="sym-186990"></a>

## FUnmapKeyTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputPlayerMappableKeysTests.cpp, строка 316 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FUnmapKeyTest,"Input.PlayerMappableKeys.Unmap",BasicPlayerMappableKeysTestFlags)bool FUnmapKeyTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 316–360

```
318 Объявляет — UControllablePlayer& Data = GIVEN(APlayerMappableKeysTest_WithAction(this));
321 Объявляет — UEnhancedInputUserSettings* Settings = Data.Subsystem->GetUserSettings();
322 Вызывает TestNotNull("Mock Settings", Settings)
324 Объявляет — UEnhancedPlayerMappableKeyProfile* Profile = Settings->GetActiveKeyProfile();
325 Вызывает TestNotNull("Current Key Profile", Profile)
327 Объявляет — FGameplayTagContainer ErrorReason;
330 Объявляет — FMapPlayerKeyArgs Args = {};
331 Записывает в Args.MappingName значение TestAction
332 Записывает в Args.NewKey значение UE::Input::TestKeyZ
333 Записывает в Args.Slot значение EPlayerMappableKeySlot::Second
335 Вызывает Settings->MapPlayerKey(Args, OUT ErrorReason)
336 Вызывает TestTrue("Successful Remap", ErrorReason.IsEmpty())
340 Вызывает Settings->UnMapPlayerKey(Args, ErrorReason)
341 Вызывает TestTrue("No Error Reason during unmap", ErrorReason.IsEmpty())
344 Объявляет — FPlayerMappableKeyQueryOptions Opts = {};
345 Записывает в Opts.MappingName значение Args.MappingName
346 Записывает в Opts.KeyToMatch значение Args.NewKey
347 Записывает в Opts.SlotToMatch значение Args.Slot
349 Объявляет — TArray<FKey> MappedKeys;
350 Вызывает Profile->QueryPlayerMappedKeys(Opts, MappedKeys)
353 Вызывает TestEqual("Number of mapped keys", MappedKeys.Num(), 1)
354 Если (!MappedKeys.IsEmpty())
356   Вызывает TestEqual("Added a new slot correctly", MappedKeys[0], EKeys::Invalid)
359 Возвращает true
```

<a id="sym-186991"></a>

## FResetToDefaultTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputPlayerMappableKeysTests.cpp, строка 365 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FResetToDefaultTest,"Input.PlayerMappableKeys.ResetToDefault",BasicPlayerMappableKeysTestFlags)bool FResetToDefaultTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 365–406

```
367 Объявляет — UControllablePlayer& Data = GIVEN(APlayerMappableKeysTest_WithAction(this));
370 Объявляет — UEnhancedInputUserSettings* Settings = Data.Subsystem->GetUserSettings();
371 Вызывает TestNotNull("Mock Settings", Settings)
373 Объявляет — UEnhancedPlayerMappableKeyProfile* Profile = Settings->GetActiveKeyProfile();
374 Вызывает TestNotNull("Current Key Profile", Profile)
376 Объявляет — FGameplayTagContainer ErrorReason;
379 Объявляет — FMapPlayerKeyArgs Args = {};
380 Записывает в Args.MappingName значение TestAction
381 Записывает в Args.NewKey значение UE::Input::TestKeyZ
382 Записывает в Args.Slot значение EPlayerMappableKeySlot::First
384 Вызывает Settings->MapPlayerKey(Args, OUT ErrorReason)
385 Вызывает TestTrue("Successful Remap", ErrorReason.IsEmpty())
388 Вызывает Profile->ResetMappingToDefault(TestAction)
391 Объявляет — FPlayerMappableKeyQueryOptions Opts = {};
392 Записывает в Opts.MappingName значение Args.MappingName
393 Записывает в Opts.SlotToMatch значение Args.Slot
396 Объявляет — TArray<FKey> MappedKeys;
397 Вызывает Profile->QueryPlayerMappedKeys(Opts, MappedKeys)
399 Вызывает TestEqual("Number of mapped keys", MappedKeys.Num(), 1)
400 Если (!MappedKeys.IsEmpty())
402   Вызывает TestEqual("reset to default correctly!", MappedKeys[0], UE::Input::TestKeyX)
405 Возвращает true
```

<a id="sym-186992"></a>

## FMultipleKeyProfilesTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputPlayerMappableKeysTests.cpp, строка 410 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FMultipleKeyProfilesTest,"Input.PlayerMappableKeys.MultipleProfiles",BasicPlayerMappableKeysTestFlags)bool FMultipleKeyProfilesTest::RunTest(const FString & Parameters)
```

AST с фрагментами · строки 410–532

```
413 Объявляет — UControllablePlayer& Data = GIVEN(APlayerMappableKeysTest_WithAction(this));
416 Объявляет — UEnhancedInputUserSettings* Settings = Data.Subsystem->GetUserSettings();
417 Вызывает TestNotNull("Mock Settings", Settings)
419 Объявляет — UEnhancedPlayerMappableKeyProfile* Profile_A = Settings->GetActiveKeyProfile();
420 Вызывает TestNotNull("Current Key Profile", Profile_A)
422 Объявляет — const FString Profile_A_ID = Profile_A->GetProfileIdString();
423 Вызывает TestFalse("Current Key Profile has a valid string ID", Profile_A_ID.IsEmpty())
427 Объявляет — FGameplayTagContainer ErrorReason;
430 Объявляет — FMapPlayerKeyArgs Args = {};
431 Записывает в Args.MappingName значение TestAction
432 Записывает в Args.NewKey значение UE::Input::TestKeyZ
433 Записывает в Args.Slot значение EPlayerMappableKeySlot::First
435 Вызывает Settings->MapPlayerKey(Args, OUT ErrorReason)
436 Вызывает TestTrue("Successful Remap", ErrorReason.IsEmpty())
438 Объявляет — TArray<FKey> MappedKeys;
440 Объявляет — FPlayerMappableKeyQueryOptions Opts = {};
441 Записывает в Opts.MappingName значение TestAction
443 Вызывает Profile_A->QueryPlayerMappedKeys(Opts, OUT MappedKeys)
444 Вызывает TestTrue("Query Mapped Keys populated the array of keys", !MappedKeys.IsEmpty())
446 Вызывает TestTrue("Default profile correctly mapped key to TestKeyZ", MappedKeys[0] == UE::Input::TestKeyZ)
449 Объявляет — const FKeyMappingRow* Row = Profile_A->FindKeyMappingRow(TestAction);
450 Вызывает TestTrue("Row has mappings", Row->Mappings.Num() == 1)
452 Объявляет — const FPlayerKeyMapping& SingleMapping = *Row->Mappings.CreateConstIterator();
454 Вызывает TestTrue("Mapping is correctly marked as dirty", SingleMapping.IsDirty())
455 Вызывает TestTrue("Mapping is in the correct slot", SingleMapping.GetSlot() == EPlayerMappableKeySlot::First)
456 Вызывает TestTrue("Mapping has the right custom FKey", SingleMapping.GetCurrentKey() == UE::Input::TestKeyZ)
457 Вызывает TestTrue("Mapping has the right default FKey", SingleMapping.GetDefaultKey() == UE::Input::TestKeyX)
461 Объявляет — UEnhancedPlayerMappableKeyProfile* Profile_B = nullptr;
462 Объявляет — const FString Profile_B_Requested_ID = TEXT("input.test.profile.b");
464 Объявляет — FPlayerMappableKeyProfileCreationArgs Args = {};
465 Записывает в Args.ProfileStringIdentifier значение Profile_B_Requested_ID
466 Записывает в Args.bSetAsCurrentProfile значение true
468 Записывает в Args.ProfileType значение UEnhancedPlayerMappableKeyProfile::StaticClass()
469 Записывает в Profile_B значение Settings->CreateNewKeyProfile(Args)
471 Вызывает TestNotNull("Profile B is valid", Profile_B)
472 Вызывает TestTrue("Profile B has the correct String Identifier", Profile_B->GetProfileIdString().Equals(Profile_B_Requested_ID))
474 Объявляет — const UEnhancedPlayerMappableKeyProfile* ActiveProfile = Settings->GetActiveKeyProfile();
475 Вызывает TestTrue("Profile B was set as the active profile", Profile_B == ActiveProfile)
479 Объявляет — TArray<FKey> MappedKeys;
481 Объявляет — FPlayerMappableKeyQueryOptions Opts = {};
482 Записывает в Opts.MappingName значение TestAction
484 Вызывает Profile_B->QueryPlayerMappedKeys(Opts, OUT MappedKeys)
485 Вызывает TestTrue("Profile B: Query Mapped Keys populated the array of keys", !MappedKeys.IsEmpty())
486 Вызывает TestTrue("Profile B:correctly reset its mapping mapped key to TestKeyX", MappedKeys[0] == UE::Input::TestKeyX)
489 Объявляет — const FKeyMappingRow* Row = Profile_B->FindKeyMappingRow(TestAction);
490 Вызывает TestTrue("Profile B: Row has mappings", Row->Mappings.Num() == 1)
492 Объявляет — const FPlayerKeyMapping& SingleMapping = *Row->Mappings.CreateConstIterator();
494 Вызывает TestFalse("Profile B: Mapping is correctly not marked as dirty", SingleMapping.IsDirty())
495 Вызывает TestTrue("Profile B: Mapping is in the correct slot", SingleMapping.GetSlot() == EPlayerMappableKeySlot::First)
496 Вызывает TestTrue("Profile B: Mapping has the right custom FKey", SingleMapping.GetCurrentKey() == UE::Input::TestKeyX)
497 Вызывает TestTrue("Profile B: Mapping has the right default FKey", SingleMapping.GetDefaultKey() == UE::Input::TestKeyX)
502 Объявляет — TArray<FKey> MappedKeys;
504 Объявляет — FPlayerMappableKeyQueryOptions Opts = {};
505 Записывает в Opts.MappingName значение TestAction
507 Вызывает Profile_A->QueryPlayerMappedKeys(Opts, OUT MappedKeys)
508 Вызывает TestTrue("Profile A: Query Mapped Keys populated the array of keys", !MappedKeys.IsEmpty())
509 Вызывает TestTrue("Profile A:correctly reset its mapping mapped key to TestKeyX", MappedKeys[0] == UE::Input::TestKeyZ)
512 Объявляет — const FKeyMappingRow* Row = Profile_A->FindKeyMappingRow(TestAction);
513 Вызывает TestTrue("Profile A: Row has mappings", Row->Mappings.Num() == 1)
515 Объявляет — const FPlayerKeyMapping& SingleMapping = *Row->Mappings.CreateConstIterator();
517 Вызывает TestTrue("Profile A: Mapping is correctly not marked as dirty", SingleMapping.IsDirty())
518 Вызывает TestTrue("Profile A: Mapping is in the correct slot", SingleMapping.GetSlot() == EPlayerMappableKeySlot::First)
519 Вызывает TestTrue("Profile A: Mapping has the right custom FKey", SingleMapping.GetCurrentKey() == UE::Input::TestKeyZ)
520 Вызывает TestTrue("Profile A: Mapping has the right default FKey", SingleMapping.GetDefaultKey() == UE::Input::TestKeyX)
525 Объявляет — const TMap<FString, TObjectPtr<UEnhancedPlayerMappableKeyProfile>> ProfileMap = Settings->GetAllAvailableKeyProfiles();
527 Вызывает TestTrue("Profile A is in the map", ProfileMap.Contains(Profile_A_ID))
528 Вызывает TestTrue("Profile B is in the map", ProfileMap.Contains(Profile_B_Requested_ID))
531 Возвращает true
```

<a id="sym-186993"></a>

## ABasicSystemExtTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemExtendedTest.cpp, строка 14 · function

```
UControllablePlayer & ABasicSystemExtTest(FAutomationTestBase * Test,EInputActionValueType ForValueType)
```

Границы Ctags · строки 14–27

```
16 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
19 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
21 Вызывает Test->TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
23 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
24 Вызывает AND(AnInputAction(Data, TestAction, ForValueType))
26 Возвращает Data
```

<a id="sym-186994"></a>

## FInputAccumulationBehaviorTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemExtendedTest.cpp, строка 35 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputAccumulationBehaviorTest,"Input.System.AccumulationBehavior",BasicSystemExtTestFlags)bool FInputAccumulationBehaviorTest::RunTest(const FString & Parameters)
```

AST · строки 35–103

```
39 Объявляет — UControllablePlayer& Data = GIVEN(ABasicSystemExtTest(this, EInputActionValueType::Axis1D));
41 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis))
42 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis2))
44 Объявляет — UInputAction* Action = FInputTestHelper::FindAction(Data, TestAction);
45 Вызывает TestNotNull(TEXT("Action found"), Action)
51 Записывает в Action->AccumulationBehavior значение EInputActionAccumulationBehavior::TakeHighestAbsoluteValue
53 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.3f))
54 Вызывает AND(AKeyIsActuated(Data, TestAxis2, 0.8f))
55 Вызывает AND(InputIsTicked(Data))
56 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
57 Вызывает AND(TestEqual(TEXT("TakeHighest: 0.8 beats 0.3"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 0.8f))
60 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.8f))
61 Вызывает AND(AKeyIsActuated(Data, TestAxis2, 0.3f))
62 Вызывает AND(InputIsTicked(Data))
63 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
64 Вызывает AND(TestEqual(TEXT("TakeHighest: 0.8 beats 0.3 (reversed)"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 0.8f))
67 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, -0.8f))
68 Вызывает AND(AKeyIsActuated(Data, TestAxis2, 0.3f))
69 Вызывает AND(InputIsTicked(Data))
70 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
71 Вызывает AND(TestEqual(TEXT("TakeHighest: -0.8 beats 0.3 (sign preserved)"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), -0.8f))
77 Записывает в Action->AccumulationBehavior значение EInputActionAccumulationBehavior::Cumulative
79 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.3f))
80 Вызывает AND(AKeyIsActuated(Data, TestAxis2, 0.5f))
81 Вызывает AND(InputIsTicked(Data))
82 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
83 Вызывает AND(TestEqual(TEXT("Cumulative: 0.3 + 0.5 = 0.8"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 0.8f))
89 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.5f))
90 Вызывает AND(AKeyIsActuated(Data, TestAxis2, -0.5f))
91 Вызывает AND(InputIsTicked(Data))
92 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
93 Вызывает AND(TestEqual(TEXT("Cumulative: +0.5 + -0.5 = 0"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 0.0f))
96 Вызывает WHEN(AKeyIsReleased(Data, TestAxis2))
97 Вызывает AND(AKeyIsActuated(Data, TestAxis, 0.7f))
98 Вызывает AND(InputIsTicked(Data))
99 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
100 Вызывает AND(TestEqual(TEXT("Cumulative: single key"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 0.7f))
102 Возвращает true
```

<a id="sym-186995"></a>

## FInputAxis3DActionTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemExtendedTest.cpp, строка 111 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputAxis3DActionTest,"Input.System.Axis3D",BasicSystemExtTestFlags)bool FInputAxis3DActionTest::RunTest(const FString & Parameters)
```

AST · строки 111–162

```
115 Объявляет — UControllablePlayer& Data = GIVEN(ABasicSystemExtTest(this, EInputActionValueType::Axis3D));
117 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis))
120 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.7f))
121 Вызывает AND(InputIsTicked(Data))
122 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
124 Объявляет — FVector Result = FInputTestHelper::GetTriggered<FVector>(Data, TestAction);
125 Вызывает AND(TestEqual(TEXT("Axis3D: X from 1D key"), (float)Result.X, 0.7f))
126 Вызывает AND(TestEqual(TEXT("Axis3D: Y is zero"), (float)Result.Y, 0.f))
127 Вызывает AND(TestEqual(TEXT("Axis3D: Z is zero"), (float)Result.Z, 0.f))
130 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, -0.4f))
131 Вызывает AND(InputIsTicked(Data))
132 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
134 Записывает в Result значение FInputTestHelper::GetTriggered<FVector>(Data, TestAction)
135 Вызывает AND(TestEqual(TEXT("Axis3D: negative X"), (float)Result.X, -0.4f))
139 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis2))
141 Объявляет — UInputModifierSwizzleAxis* OrigSwizzle = NewObject<UInputModifierSwizzleAxis>();
142 Записывает в OrigSwizzle->Order значение EInputAxisSwizzle::ZYX
143 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, OrigSwizzle, TestContext, TestAction, TestAxis2))
146 Вызывает WHEN(AKeyIsReleased(Data, TestAxis))
147 Вызывает AND(AKeyIsActuated(Data, TestAxis2, 0.5f))
148 Вызывает AND(InputIsTicked(Data))
149 Вызывает THEN(HoldingKeyTriggersAction(Data, TestAction))
151 Записывает в Result значение FInputTestHelper::GetTriggered<FVector>(Data, TestAction)
152 Вызывает AND(TestEqual(TEXT("Axis3D + SwizzleZYX: X is zero"), (float)Result.X, 0.f))
153 Вызывает AND(TestEqual(TEXT("Axis3D + SwizzleZYX: Y is zero"), (float)Result.Y, 0.f))
154 Вызывает AND(TestEqual(TEXT("Axis3D + SwizzleZYX: Z receives value"), (float)Result.Z, 0.5f))
157 Вызывает WHEN(AKeyIsReleased(Data, TestAxis2))
158 Вызывает AND(InputIsTicked(Data))
159 Вызывает THEN(ReleasingKeyTriggersCompleted(Data, TestAction))
161 Возвращает true
```

<a id="sym-186996"></a>

## FInputModifierApplicationOrderTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemExtendedTest.cpp, строка 171 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputModifierApplicationOrderTest,"Input.System.ModifierApplicationOrder",BasicSystemExtTestFlags)bool FInputModifierApplicationOrderTest::RunTest(const FString & Parameters)
```

AST · строки 171–265

```
191 Объявляет — UControllablePlayer& Data = GIVEN(ABasicSystemExtTest(this, EInputActionValueType::Axis1D));
193 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestAxis))
198 Объявляет — UInputModifierScalar* OrigScalar = NewObject<UInputModifierScalar>();
199 Записывает в OrigScalar->Scalar значение FVector(3.f, 3.f, 3.f)
200 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, OrigScalar, TestContext, TestAction, TestAxis))
202 Объявляет — UInputModifierDeadZone* OrigDeadZone = NewObject<UInputModifierDeadZone>();
203 Записывает в OrigDeadZone->LowerThreshold значение 0.5f
204 Записывает в OrigDeadZone->UpperThreshold значение 1.0f
205 Записывает в OrigDeadZone->Type значение EDeadZoneType::Axial
206 Вызывает AND(AModifierIsAppliedToAnAction(Data, OrigDeadZone, TestAction))
210 Объявляет — FEnhancedActionKeyMapping* LiveMap = FInputTestHelper::FindLiveActionMapping(Data, TestAction, TestAxis);
211 Вызывает check(LiveMap && !LiveMap->Modifiers.IsEmpty())
212 Объявляет — UInputModifierScalar* LiveScalar = Cast<UInputModifierScalar>(LiveMap->Modifiers[0]);
213 Вызывает check(LiveScalar)
216 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.2f))
217 Вызывает AND(InputIsTicked(Data))
218 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
220 Вызывает AND(TestEqual(TEXT("Mapping modifier ran first: value is 0.2 post-deadzone"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 0.2f))
225 Записывает в LiveScalar->Scalar значение FVector(1.f, 1.f, 1.f)
227 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.2f))
228 Вызывает AND(InputIsTicked(Data))
229 Вызывает THEN(HoldingKeyTriggersCompleted(Data, TestAction))
232 Записывает в LiveScalar->Scalar значение FVector(3.f, 3.f, 3.f)
234 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 0.2f))
235 Вызывает AND(InputIsTicked(Data))
236 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
246 Объявляет — UControllablePlayer& ChainData = GIVEN(ABasicSystemExtTest(this, EInputActionValueType::Axis1D));
248 Вызывает AND(AnActionIsMappedToAKey(ChainData, TestContext, TestAction, TestAxis))
252 Вызывает AND(AModifierIsAppliedToAnActionMapping(ChainData, NewObject<UInputModifierNegate>(), TestContext, TestAction, TestAxis))
253 Объявляет — UInputModifierScalar* OrigChainScalar = NewObject<UInputModifierScalar>();
254 Записывает в OrigChainScalar->Scalar значение FVector(-2.f, -2.f, -2.f)
255 Вызывает AND(AModifierIsAppliedToAnActionMapping(ChainData, OrigChainScalar, TestContext, TestAction, TestAxis))
258 Вызывает WHEN(AKeyIsActuated(ChainData, TestAxis, 1.0f))
259 Вызывает AND(InputIsTicked(ChainData))
260 Вызывает THEN(PressingKeyTriggersAction(ChainData, TestAction))
261 Вызывает AND(TestEqual(TEXT("Chain: Negate then Scalar(-2) applied in order"), FInputTestHelper::GetActionData(ChainData, TestAction).GetValue().Get<float>(), 2.0f))
264 Возвращает true
```

<a id="sym-186997"></a>

## FInputMappingContextPriorityModifierTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemExtendedTest.cpp, строка 273 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputMappingContextPriorityModifierTest,"Input.System.MappingContextPriorityModifier",BasicSystemExtTestFlags)bool FInputMappingContextPriorityModifierTest::RunTest(const FString & Parameters)
```

AST · строки 273–346

```
283 Объявляет — static const FName ContextA = TEXT("IMC_PriorityTest_A");
284 Объявляет — static const FName ContextB = TEXT("IMC_PriorityTest_B");
286 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
289 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
291 Вызывает TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
293 Вызывает AND(AnInputAction(Data, TestAction, EInputActionValueType::Axis1D))
298 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, ContextA, 0))
299 Вызывает AND(AnActionIsMappedToAKey(Data, ContextA, TestAction, TestAxis))
302 Объявляет — UInputModifierScalar* OrigScalarA = NewObject<UInputModifierScalar>();
303 Записывает в OrigScalarA->Scalar значение FVector(10.f, 10.f, 10.f)
304 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, OrigScalarA, ContextA, TestAction, TestAxis))
307 Объявляет — FEnhancedActionKeyMapping* LiveMapA = FInputTestHelper::FindLiveActionMapping(Data, TestAction, TestAxis);
308 Вызывает check(LiveMapA && !LiveMapA->Modifiers.IsEmpty())
309 Объявляет — UInputModifierScalar* LiveScalarA = Cast<UInputModifierScalar>(LiveMapA->Modifiers[0]);
310 Вызывает check(LiveScalarA)
311 Вызывает THEN(TestEqual(TEXT("IMC_A only: live modifier scalar is 10"), (float)LiveScalarA->Scalar.X, 10.f))
314 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 1.0f))
315 Вызывает AND(InputIsTicked(Data))
316 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
317 Вызывает AND(TestEqual(TEXT("IMC_A only: triggered value is 10"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 10.f))
322 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, ContextB, 1))
323 Вызывает AND(AnActionIsMappedToAKey(Data, ContextB, TestAction, TestAxis))
325 Объявляет — UInputModifierScalar* OrigScalarB = NewObject<UInputModifierScalar>();
326 Записывает в OrigScalarB->Scalar значение FVector(50.f, 50.f, 50.f)
327 Вызывает AND(AModifierIsAppliedToAnActionMapping(Data, OrigScalarB, ContextB, TestAction, TestAxis))
332 Объявляет — FEnhancedActionKeyMapping* LiveMapB = FInputTestHelper::FindLiveActionMapping(Data, TestAction, TestAxis);
333 Вызывает check(LiveMapB && !LiveMapB->Modifiers.IsEmpty())
334 Объявляет — UInputModifierScalar* LiveScalarB = Cast<UInputModifierScalar>(LiveMapB->Modifiers[0]);
335 Вызывает check(LiveScalarB)
336 Вызывает THEN(TestEqual(TEXT("IMC_A+B: highest-priority live mapping has scalar 50"), (float)LiveScalarB->Scalar.X, 50.f))
340 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, 1.0f))
341 Вызывает AND(InputIsTicked(Data))
342 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
343 Вызывает AND(TestEqual(TEXT("IMC_A+B: triggered value is 50 (highest wins)"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<float>(), 50.f))
345 Возвращает true
```

<a id="sym-186998"></a>

## ABasicSystemTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemTest.cpp, строка 14 · function

```
UControllablePlayer & ABasicSystemTest(FAutomationTestBase * Test,EInputActionValueType ForValueType)
```

Границы Ctags · строки 14–28

```
17 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
20 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
22 Вызывает Test->TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
24 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
25 Вызывает AND(AnInputAction(Data, TestAction, ForValueType))
27 Возвращает Data
```

<a id="sym-186999"></a>

## FInputActionValueMatchesTriggerValue::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemTest.cpp, строка 33 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputActionValueMatchesTriggerValue,"Input.System.ActionValueMatchesTriggerValue",BasicSystemTestFlags)bool FInputActionValueMatchesTriggerValue::RunTest(const FString & Parameters)
```

AST · строки 33–76

```
36 Объявляет — UWorld* World = GIVEN(AnEmptyWorld());
39 Объявляет — UControllablePlayer& Data = AND(AControllablePlayer(World));
41 Вызывает TestTrue(TEXT("Controllable Player is valid"), Data.IsValid())
42 Вызывает AND(AnInputContextIsAppliedToAPlayer(Data, TestContext, 0))
45 Вызывает GIVEN(AnInputAction(Data, TestAction, EInputActionValueType::Boolean))
46 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, TestKey))
47 Вызывает WHEN(AKeyIsActuated(Data, TestKey))
48 Вызывает AND(InputIsTicked(Data))
49 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction))
50 Вызывает AND(TestTrue(TEXT("Desired bool"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<bool>()))
51 Вызывает AND(TestEqual(TEXT("Matching bool"), FInputTestHelper::GetActionData(Data, TestAction).GetValue().Get<bool>(), FInputTestHelper::GetTriggered<bool>(Data, TestAction)))
54 Объявляет — float Test1DValue = 1.5f;
55 Вызывает GIVEN(AnInputAction(Data, TestAction2, EInputActionValueType::Axis1D))
56 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction2, TestAxis))
57 Вызывает WHEN(AKeyIsActuated(Data, TestAxis, Test1DValue))
58 Вызывает AND(InputIsTicked(Data))
59 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction2))
60 Вызывает AND(TestEqual(TEXT("Desired 1D"), FInputTestHelper::GetActionData(Data, TestAction2).GetValue().Get<float>(), Test1DValue))
61 Вызывает AND(TestEqual(TEXT("Matching 1D"), FInputTestHelper::GetActionData(Data, TestAction2).GetValue().Get<float>(), FInputTestHelper::GetTriggered<float>(Data, TestAction2)))
64 Объявляет — FVector2D Test2DValue(1.5f, -0.25f);
65 Вызывает GIVEN(AnInputAction(Data, TestAction3, EInputActionValueType::Axis2D))
66 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction3, EKeys::Gamepad_Left2D))
67 Вызывает WHEN(AKeyIsActuated(Data, EKeys::Gamepad_LeftX, Test2DValue.X))
68 Вызывает AND(AKeyIsActuated(Data, EKeys::Gamepad_LeftY, Test2DValue.Y))
69 Вызывает AND(InputIsTicked(Data))
70 Вызывает THEN(PressingKeyTriggersAction(Data, TestAction3))
72 Вызывает AND(TestEqual(TEXT("Desired 2D"), FInputTestHelper::GetActionData(Data, TestAction3).GetValue().Get<FVector>(), FVector(Test2DValue, 0.f)))
73 Вызывает AND(TestEqual(TEXT("Matching 2D"), FInputTestHelper::GetActionData(Data, TestAction3).GetValue().Get<FVector>(), FInputTestHelper::GetTriggered<FVector>(Data, TestAction3)))
75 Возвращает true
```

<a id="sym-187000"></a>

## FInputModifierPairedAxisTest::RunTest

Plugins/EnhancedInput/Source/InputEditor/Private/Tests/InputSystemTest.cpp, строка 80 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FInputModifierPairedAxisTest,"Input.System.PairedAxis",BasicSystemTestFlags)bool FInputModifierPairedAxisTest::RunTest(const FString & Parameters)
```

AST · строки 80–94

```
82 Вызывает GIVEN(UControllablePlayer & Data = ABasicSystemTest(this, EInputActionValueType::Axis2D))
83 Вызывает AND(AnActionIsMappedToAKey(Data, TestContext, TestAction, EKeys::Gamepad_Left2D))
86 Вызывает WHEN(AKeyIsActuated(Data, EKeys::Gamepad_LeftX, 1.f))
87 Вызывает AND(AKeyIsActuated(Data, EKeys::Gamepad_LeftY, 1.f))
88 Вызывает AND(InputIsTicked(Data))
90 Объявляет — FVector2D Result = FInputTestHelper::GetTriggered<FVector2D>(Data, TestAction);
91 Вызывает THEN(Result.X == 1.f && Result.Y == 1.f)
93 Возвращает true
```

