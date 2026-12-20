# Записи 336001–337000

[По модулям](README.md) · [Предыдущий том](symbols-0336.md) · [Следующий том](symbols-0338.md)

<a id="sym-336001"></a>

## FRigUnit_AnimNextModuleDependenciesBase::FRigUnit_AnimNextModuleDependenciesBase

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEventDependencies.h, строка 30 · prototype

```
FRigUnit_AnimNextModuleDependenciesBase::FRigUnit_AnimNextModuleDependenciesBase()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336002"></a>

## FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEventDependencies.h, строка 33 · prototype

```
UE_API TArray<FRigVMUserWorkflow> FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows(const UObject * InSubject) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336602)

Комментарий исходника

```
FRigVMStruct interface
```

<a id="sym-336003"></a>

## FRigUnit_AnimNextModuleAddDependencies::FRigUnit_AnimNextModuleAddDependencies

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEventDependencies.h, строка 46 · prototype

```
FRigUnit_AnimNextModuleAddDependencies::FRigUnit_AnimNextModuleAddDependencies()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336004"></a>

## FRigUnit_AnimNextModuleAddDependencies::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEventDependencies.h, строка 48 · prototype

```
FRigUnit_AnimNextModuleAddDependencies::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336005"></a>

## FRigUnit_AnimNextModuleRemoveDependencies::FRigUnit_AnimNextModuleRemoveDependencies

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEventDependencies.h, строка 58 · prototype

```
FRigUnit_AnimNextModuleRemoveDependencies::FRigUnit_AnimNextModuleRemoveDependencies()
```

Явное объявление · строки 58–58

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336006"></a>

## FRigUnit_AnimNextModuleRemoveDependencies::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEventDependencies.h, строка 60 · prototype

```
FRigUnit_AnimNextModuleRemoveDependencies::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336007"></a>

## FRigUnit_AnimNextModuleEventBase::FRigUnit_AnimNextModuleEventBase

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 20 · prototype

```
FRigUnit_AnimNextModuleEventBase::FRigUnit_AnimNextModuleEventBase()
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336008"></a>

## FRigUnit_AnimNextModuleEventBase::GetUnitLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 23 · function

```
FString FRigUnit_AnimNextModuleEventBase::GetUnitLabel() const
```

AST · строки 23–23

```
23 Возвращает GetEventName().ToString()
```

<a id="sym-336009"></a>

## FRigUnit_AnimNextModuleEventBase::CanOnlyExistOnce

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 24 · function

```
bool FRigUnit_AnimNextModuleEventBase::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–24

```
24 Возвращает true
```

<a id="sym-336010"></a>

## FRigUnit_AnimNextModuleEventBase::GetEventPhase

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 27 · function

```
UE::UAF::EScriptEventPhase FRigUnit_AnimNextModuleEventBase::GetEventPhase() const
```

AST · строки 27–27

```
27 Возвращает UE::UAF::EScriptEventPhase::Execute
```

<a id="sym-336011"></a>

## FRigUnit_AnimNextModuleEventBase::GetBindingFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 30 · function

```
UE::UAF::FTickFunctionBindingFunction FRigUnit_AnimNextModuleEventBase::GetBindingFunction() const
```

AST · строки 30–30

```
30 Возвращает [](const UE::UAF::FTickFunctionBindingContext& InContext, FTickFunction& InTickFunction){}
```

<a id="sym-336012"></a>

## FRigUnit_AnimNextModuleEventBase::GetBindingFunction::__anon7e0b3b6b0102

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 30 · function

```
FRigUnit_AnimNextModuleEventBase::GetBindingFunction::__anon7e0b3b6b0102(const UE::UAF::FTickFunctionBindingContext& InContext, FTickFunction& InTickFunction)
```

Лямбда AST · строки 30–30

```
30 Захват лямбды — []
30 Пустое тело функции.
```

<a id="sym-336013"></a>

## FRigUnit_AnimNextModuleEventBase::GetTickGroup

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 33 · function

```
ETickingGroup FRigUnit_AnimNextModuleEventBase::GetTickGroup() const
```

AST · строки 33–33

```
33 Возвращает TG_PrePhysics
```

<a id="sym-336014"></a>

## FRigUnit_AnimNextModuleEventBase::GetEndTickGroup

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 36 · function

```
ETickingGroup FRigUnit_AnimNextModuleEventBase::GetEndTickGroup() const
```

AST · строки 36–36

```
36 Возвращает TG_PrePhysics
```

<a id="sym-336015"></a>

## FRigUnit_AnimNextModuleEventBase::GetSortOrder

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 39 · function

```
int32 FRigUnit_AnimNextModuleEventBase::GetSortOrder() const
```

AST · строки 39–39

```
39 Возвращает 0
```

<a id="sym-336016"></a>

## FRigUnit_AnimNextModuleEventBase::IsUserEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 42 · function

```
bool FRigUnit_AnimNextModuleEventBase::IsUserEvent() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-336017"></a>

## FRigUnit_AnimNextModuleEventBase::IsTask

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 45 · function

```
bool FRigUnit_AnimNextModuleEventBase::IsTask() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 45–45

```
45 Возвращает true
```

<a id="sym-336018"></a>

## FRigUnit_AnimNextModuleEventBase::IsGameThreadTask

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 48 · function

```
bool FRigUnit_AnimNextModuleEventBase::IsGameThreadTask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 48–48

```
48 Возвращает false
```

<a id="sym-336019"></a>

## FRigUnit_AnimNextExecuteBindings_GT::FRigUnit_AnimNextExecuteBindings_GT

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 61 · prototype

```
FRigUnit_AnimNextExecuteBindings_GT::FRigUnit_AnimNextExecuteBindings_GT()
```

Явное объявление · строки 61–61

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336020"></a>

## FRigUnit_AnimNextExecuteBindings_GT::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 65 · prototype

```
FRigUnit_AnimNextExecuteBindings_GT::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336021"></a>

## FRigUnit_AnimNextExecuteBindings_GT::GetEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 67 · function

```
FName FRigUnit_AnimNextExecuteBindings_GT::GetEventName() const
```

AST · строки 67–67

```
67 Возвращает EventName
```

<a id="sym-336022"></a>

## FRigUnit_AnimNextExecuteBindings_GT::GetSortOrder

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 68 · function

```
int32 FRigUnit_AnimNextExecuteBindings_GT::GetSortOrder() const
```

AST · строки 68–68

```
68 Возвращает 0
```

<a id="sym-336023"></a>

## FRigUnit_AnimNextExecuteBindings_GT::IsUserEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 69 · function

```
bool FRigUnit_AnimNextExecuteBindings_GT::IsUserEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 69–69

```
69 Возвращает false
```

<a id="sym-336024"></a>

## FRigUnit_AnimNextExecuteBindings_GT::IsGameThreadTask

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 70 · function

```
bool FRigUnit_AnimNextExecuteBindings_GT::IsGameThreadTask() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 70–70

```
70 Возвращает true
```

<a id="sym-336025"></a>

## FRigUnit_AnimNextExecuteBindings_GT::GetEventPhase

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 73 · function

```
UE::UAF::EScriptEventPhase FRigUnit_AnimNextExecuteBindings_GT::GetEventPhase() const
```

AST · строки 73–73

```
73 Возвращает UE::UAF::EScriptEventPhase::PreExecute
```

<a id="sym-336026"></a>

## FRigUnit_AnimNextExecuteBindings_GT::GetBindingFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 74 · prototype

```
UE_API UE::UAF::FTickFunctionBindingFunction FRigUnit_AnimNextExecuteBindings_GT::GetBindingFunction() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336615)

<a id="sym-336027"></a>

## FRigUnit_AnimNextExecuteBindings_WT::FRigUnit_AnimNextExecuteBindings_WT

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 83 · prototype

```
FRigUnit_AnimNextExecuteBindings_WT::FRigUnit_AnimNextExecuteBindings_WT()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336028"></a>

## FRigUnit_AnimNextExecuteBindings_WT::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 87 · prototype

```
FRigUnit_AnimNextExecuteBindings_WT::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336029"></a>

## FRigUnit_AnimNextExecuteBindings_WT::GetEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 89 · function

```
FName FRigUnit_AnimNextExecuteBindings_WT::GetEventName() const
```

AST · строки 89–89

```
89 Возвращает EventName
```

<a id="sym-336030"></a>

## FRigUnit_AnimNextExecuteBindings_WT::GetSortOrder

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 90 · function

```
int32 FRigUnit_AnimNextExecuteBindings_WT::GetSortOrder() const
```

AST · строки 90–90

```
90 Возвращает 1
```

<a id="sym-336031"></a>

## FRigUnit_AnimNextExecuteBindings_WT::IsUserEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 91 · function

```
bool FRigUnit_AnimNextExecuteBindings_WT::IsUserEvent() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 91–91

```
91 Возвращает false
```

<a id="sym-336032"></a>

## FRigUnit_AnimNextExecuteBindings_WT::IsTask

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 92 · function

```
bool FRigUnit_AnimNextExecuteBindings_WT::IsTask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–92

```
92 Возвращает false
```

<a id="sym-336033"></a>

## FRigUnit_AnimNextExecuteBindings_WT::GetEventPhase

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 95 · function

```
UE::UAF::EScriptEventPhase FRigUnit_AnimNextExecuteBindings_WT::GetEventPhase() const
```

AST · строки 95–95

```
95 Возвращает UE::UAF::EScriptEventPhase::PreExecute
```

<a id="sym-336034"></a>

## FRigUnit_AnimNextExecuteBindings_WT::GetBindingFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 96 · prototype

```
UE_API UE::UAF::FTickFunctionBindingFunction FRigUnit_AnimNextExecuteBindings_WT::GetBindingFunction() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336618)

<a id="sym-336035"></a>

## FRigUnit_AnimNextInitializeEvent::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 107 · prototype

```
FRigUnit_AnimNextInitializeEvent::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336036"></a>

## FRigUnit_AnimNextInitializeEvent::GetEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 109 · function

```
FName FRigUnit_AnimNextInitializeEvent::GetEventName() const
```

AST · строки 109–109

```
109 Возвращает EventName
```

<a id="sym-336037"></a>

## FRigUnit_AnimNextInitializeEvent::IsTask

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 110 · function

```
bool FRigUnit_AnimNextInitializeEvent::IsTask() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 110–110

```
110 Возвращает false
```

<a id="sym-336038"></a>

## FRigUnit_AnimNextUserEvent::GetEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 120 · function

```
FName FRigUnit_AnimNextUserEvent::GetEventName() const
```

AST · строки 120–120

```
120 Возвращает Name
```

<a id="sym-336039"></a>

## FRigUnit_AnimNextUserEvent::GetUnitLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 121 · function

```
FString FRigUnit_AnimNextUserEvent::GetUnitLabel() const
```

AST · строки 121–121

```
121 Возвращает GetEventName().ToString()
```

<a id="sym-336040"></a>

## FRigUnit_AnimNextUserEvent::GetUnitSubTitle

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 122 · prototype

```
UE_API FString FRigUnit_AnimNextUserEvent::GetUnitSubTitle() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336621)

<a id="sym-336041"></a>

## FRigUnit_AnimNextUserEvent::CanOnlyExistOnce

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 123 · function

```
bool FRigUnit_AnimNextUserEvent::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 123–123

```
123 Возвращает false
```

<a id="sym-336042"></a>

## FRigUnit_AnimNextUserEvent::GetEventPhase

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 124 · function

```
UE::UAF::EScriptEventPhase FRigUnit_AnimNextUserEvent::GetEventPhase() const
```

AST · строки 124–124

```
124 Возвращает UE::UAF::EScriptEventPhase::Execute
```

<a id="sym-336043"></a>

## FRigUnit_AnimNextUserEvent::GetBindingFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 125 · prototype

```
UE_API UE::UAF::FTickFunctionBindingFunction FRigUnit_AnimNextUserEvent::GetBindingFunction() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336622)

<a id="sym-336044"></a>

## FRigUnit_AnimNextUserEvent::GetTickGroup

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 126 · function

```
ETickingGroup FRigUnit_AnimNextUserEvent::GetTickGroup() const
```

AST · строки 126–126

```
126 Возвращает TickGroup
```

<a id="sym-336045"></a>

## FRigUnit_AnimNextUserEvent::GetEndTickGroup

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 127 · function

```
ETickingGroup FRigUnit_AnimNextUserEvent::GetEndTickGroup() const
```

AST · строки 127–127

```
127 Возвращает EndTickGroup
```

<a id="sym-336046"></a>

## FRigUnit_AnimNextUserEvent::GetSortOrder

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 128 · function

```
int32 FRigUnit_AnimNextUserEvent::GetSortOrder() const
```

AST · строки 128–128

```
128 Возвращает SortOrder
```

<a id="sym-336047"></a>

## FRigUnit_AnimNextPrePhysicsEvent::FRigUnit_AnimNextPrePhysicsEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 155 · function

```
FRigUnit_AnimNextPrePhysicsEvent::FRigUnit_AnimNextPrePhysicsEvent()
```

AST · строки 155–159

```
157 Записывает в Name значение DefaultEventName
158 Записывает в TickGroup значение ETickingGroup::TG_PrePhysics
```

<a id="sym-336048"></a>

## FRigUnit_AnimNextPrePhysicsEvent::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 161 · prototype

```
FRigUnit_AnimNextPrePhysicsEvent::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336049"></a>

## FRigUnit_AnimNextPostPhysicsEvent::FRigUnit_AnimNextPostPhysicsEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 173 · function

```
FRigUnit_AnimNextPostPhysicsEvent::FRigUnit_AnimNextPostPhysicsEvent()
```

AST · строки 173–177

```
175 Записывает в Name значение DefaultEventName
176 Записывает в TickGroup значение ETickingGroup::TG_PostPhysics
```

<a id="sym-336050"></a>

## FRigUnit_AnimNextPostPhysicsEvent::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Module/RigUnit_AnimNextModuleEvents.h, строка 179 · prototype

```
FRigUnit_AnimNextPostPhysicsEvent::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336051"></a>

## FAnimNextActorLocatorFragment::FAnimNextActorLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextActorLocatorFragment.h, строка 15 · prototype

```
FAnimNextActorLocatorFragment::FAnimNextActorLocatorFragment()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336052"></a>

## GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextActorLocatorFragment.h, строка 19 · function

```
uint32 GetTypeHash(const FAnimNextActorLocatorFragment & A)
```

AST · строки 19–22

```
21 Возвращает 0
```

<a id="sym-336053"></a>

## operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextActorLocatorFragment.h, строка 24 · function

```
bool operator ==(const FAnimNextActorLocatorFragment & A,const FAnimNextActorLocatorFragment & B)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-336054"></a>

## FAnimNextActorLocatorFragment::Resolve

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextActorLocatorFragment.h, строка 29 · prototype

```
UE::UniversalObjectLocator::FResolveResult FAnimNextActorLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336708)

<a id="sym-336055"></a>

## FAnimNextActorLocatorFragment::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextActorLocatorFragment.h, строка 30 · prototype

```
UE::UniversalObjectLocator::FInitializeResult FAnimNextActorLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-0337.md#sym-336711)

<a id="sym-336056"></a>

## FAnimNextActorLocatorFragment::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextActorLocatorFragment.h, строка 31 · prototype

```
void FAnimNextActorLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336709)

<a id="sym-336057"></a>

## FAnimNextActorLocatorFragment::TryParseString

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextActorLocatorFragment.h, строка 32 · prototype

```
UE::UniversalObjectLocator::FParseStringResult FAnimNextActorLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

[Разбор связанной реализации](symbols-0337.md#sym-336710)

<a id="sym-336058"></a>

## FAnimNextActorLocatorFragment::ComputePriority

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextActorLocatorFragment.h, строка 33 · prototype

```
uint32 FAnimNextActorLocatorFragment::ComputePriority(const UObject * Object,const UObject * Context)
```

[Разбор связанной реализации](symbols-0337.md#sym-336712)

<a id="sym-336059"></a>

## FAnimNextComponentLocatorFragment::FAnimNextComponentLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextComponentLocatorFragment.h, строка 16 · prototype

```
FAnimNextComponentLocatorFragment::FAnimNextComponentLocatorFragment()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336060"></a>

## FAnimNextComponentLocatorFragment::FAnimNextComponentLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextComponentLocatorFragment.h, строка 18 · prototype

```
FAnimNextComponentLocatorFragment::FAnimNextComponentLocatorFragment(TSubclassOf<UActorComponent> InClass)
```

[Разбор связанной реализации](symbols-0337.md#sym-336713)

<a id="sym-336061"></a>

## GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextComponentLocatorFragment.h, строка 26 · function

```
uint32 GetTypeHash(const FAnimNextComponentLocatorFragment & A)
```

Возвращает результат GetTypeHash с аргументами A.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 26–29

```
28 Возвращает GetTypeHash(A.Path)
```

<a id="sym-336062"></a>

## operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextComponentLocatorFragment.h, строка 31 · function

```
bool operator ==(const FAnimNextComponentLocatorFragment & A,const FAnimNextComponentLocatorFragment & B)
```

Результат определяет оператор == для левого операнда A.Path и правого операнда B.Path.

AST · строки 31–34

```
33 Возвращает A.Path == B.Path
```

<a id="sym-336063"></a>

## FAnimNextComponentLocatorFragment::Resolve

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextComponentLocatorFragment.h, строка 36 · prototype

```
UE::UniversalObjectLocator::FResolveResult FAnimNextComponentLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336714)

<a id="sym-336064"></a>

## FAnimNextComponentLocatorFragment::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextComponentLocatorFragment.h, строка 37 · prototype

```
UE::UniversalObjectLocator::FInitializeResult FAnimNextComponentLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-0337.md#sym-336717)

<a id="sym-336065"></a>

## FAnimNextComponentLocatorFragment::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextComponentLocatorFragment.h, строка 38 · prototype

```
void FAnimNextComponentLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336715)

<a id="sym-336066"></a>

## FAnimNextComponentLocatorFragment::TryParseString

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextComponentLocatorFragment.h, строка 39 · prototype

```
UE::UniversalObjectLocator::FParseStringResult FAnimNextComponentLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

[Разбор связанной реализации](symbols-0337.md#sym-336716)

<a id="sym-336067"></a>

## FAnimNextComponentLocatorFragment::ComputePriority

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextComponentLocatorFragment.h, строка 40 · prototype

```
uint32 FAnimNextComponentLocatorFragment::ComputePriority(const UObject * Object,const UObject * Context)
```

[Разбор связанной реализации](symbols-0337.md#sym-336718)

<a id="sym-336068"></a>

## FAnimNextObjectCastLocatorFragment::FAnimNextObjectCastLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectCastLocatorFragment.h, строка 14 · prototype

```
FAnimNextObjectCastLocatorFragment::FAnimNextObjectCastLocatorFragment()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336069"></a>

## FAnimNextObjectCastLocatorFragment::FAnimNextObjectCastLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectCastLocatorFragment.h, строка 16 · prototype

```
FAnimNextObjectCastLocatorFragment::FAnimNextObjectCastLocatorFragment(UClass * InClass)
```

[Разбор связанной реализации](symbols-0337.md#sym-336719)

<a id="sym-336070"></a>

## GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectCastLocatorFragment.h, строка 24 · function

```
uint32 GetTypeHash(const FAnimNextObjectCastLocatorFragment & A)
```

Возвращает результат GetTypeHash с аргументами A.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает GetTypeHash(A.Path)
```

<a id="sym-336071"></a>

## operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectCastLocatorFragment.h, строка 29 · function

```
bool operator ==(const FAnimNextObjectCastLocatorFragment & A,const FAnimNextObjectCastLocatorFragment & B)
```

Результат определяет оператор == для левого операнда A.Path и правого операнда B.Path.

AST · строки 29–32

```
31 Возвращает A.Path == B.Path
```

<a id="sym-336072"></a>

## FAnimNextObjectCastLocatorFragment::Resolve

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectCastLocatorFragment.h, строка 34 · prototype

```
UE::UniversalObjectLocator::FResolveResult FAnimNextObjectCastLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336720)

<a id="sym-336073"></a>

## FAnimNextObjectCastLocatorFragment::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectCastLocatorFragment.h, строка 35 · prototype

```
UE::UniversalObjectLocator::FInitializeResult FAnimNextObjectCastLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-0337.md#sym-336723)

<a id="sym-336074"></a>

## FAnimNextObjectCastLocatorFragment::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectCastLocatorFragment.h, строка 36 · prototype

```
void FAnimNextObjectCastLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336721)

<a id="sym-336075"></a>

## FAnimNextObjectCastLocatorFragment::TryParseString

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectCastLocatorFragment.h, строка 37 · prototype

```
UE::UniversalObjectLocator::FParseStringResult FAnimNextObjectCastLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

[Разбор связанной реализации](symbols-0337.md#sym-336722)

<a id="sym-336076"></a>

## FAnimNextObjectCastLocatorFragment::ComputePriority

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectCastLocatorFragment.h, строка 38 · prototype

```
uint32 FAnimNextObjectCastLocatorFragment::ComputePriority(const UObject * Object,const UObject * Context)
```

[Разбор связанной реализации](symbols-0337.md#sym-336724)

<a id="sym-336077"></a>

## FAnimNextObjectFunctionLocatorFragment::FAnimNextObjectFunctionLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectFunctionLocatorFragment.h, строка 14 · prototype

```
FAnimNextObjectFunctionLocatorFragment::FAnimNextObjectFunctionLocatorFragment()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336078"></a>

## FAnimNextObjectFunctionLocatorFragment::FAnimNextObjectFunctionLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectFunctionLocatorFragment.h, строка 16 · prototype

```
FAnimNextObjectFunctionLocatorFragment::FAnimNextObjectFunctionLocatorFragment(UFunction * InFunction)
```

[Разбор связанной реализации](symbols-0337.md#sym-336725)

<a id="sym-336079"></a>

## GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectFunctionLocatorFragment.h, строка 24 · function

```
uint32 GetTypeHash(const FAnimNextObjectFunctionLocatorFragment & A)
```

Возвращает результат GetTypeHash с аргументами A.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает GetTypeHash(A.Path)
```

<a id="sym-336080"></a>

## operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectFunctionLocatorFragment.h, строка 29 · function

```
bool operator ==(const FAnimNextObjectFunctionLocatorFragment & A,const FAnimNextObjectFunctionLocatorFragment & B)
```

Результат определяет оператор == для левого операнда A.Path и правого операнда B.Path.

AST · строки 29–32

```
31 Возвращает A.Path == B.Path
```

<a id="sym-336081"></a>

## FAnimNextObjectFunctionLocatorFragment::Resolve

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectFunctionLocatorFragment.h, строка 34 · prototype

```
UE::UniversalObjectLocator::FResolveResult FAnimNextObjectFunctionLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336726)

<a id="sym-336082"></a>

## FAnimNextObjectFunctionLocatorFragment::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectFunctionLocatorFragment.h, строка 35 · prototype

```
UE::UniversalObjectLocator::FInitializeResult FAnimNextObjectFunctionLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-0337.md#sym-336729)

<a id="sym-336083"></a>

## FAnimNextObjectFunctionLocatorFragment::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectFunctionLocatorFragment.h, строка 36 · prototype

```
void FAnimNextObjectFunctionLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336727)

<a id="sym-336084"></a>

## FAnimNextObjectFunctionLocatorFragment::TryParseString

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectFunctionLocatorFragment.h, строка 37 · prototype

```
UE::UniversalObjectLocator::FParseStringResult FAnimNextObjectFunctionLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

[Разбор связанной реализации](symbols-0337.md#sym-336728)

<a id="sym-336085"></a>

## FAnimNextObjectFunctionLocatorFragment::ComputePriority

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectFunctionLocatorFragment.h, строка 38 · prototype

```
uint32 FAnimNextObjectFunctionLocatorFragment::ComputePriority(const UObject * Object,const UObject * Context)
```

[Разбор связанной реализации](symbols-0337.md#sym-336730)

<a id="sym-336086"></a>

## FAnimNextObjectPropertyLocatorFragment::FAnimNextObjectPropertyLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectPropertyLocatorFragment.h, строка 14 · prototype

```
FAnimNextObjectPropertyLocatorFragment::FAnimNextObjectPropertyLocatorFragment()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336087"></a>

## FAnimNextObjectPropertyLocatorFragment::FAnimNextObjectPropertyLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectPropertyLocatorFragment.h, строка 16 · prototype

```
FAnimNextObjectPropertyLocatorFragment::FAnimNextObjectPropertyLocatorFragment(TArrayView<FProperty * > InPropertyPath)
```

[Разбор связанной реализации](symbols-0337.md#sym-336731)

<a id="sym-336088"></a>

## GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectPropertyLocatorFragment.h, строка 24 · function

```
uint32 GetTypeHash(const FAnimNextObjectPropertyLocatorFragment & A)
```

Возвращает результат GetTypeHash с аргументами A.Path. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает GetTypeHash(A.Path)
```

<a id="sym-336089"></a>

## operator ==

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectPropertyLocatorFragment.h, строка 29 · function

```
bool operator ==(const FAnimNextObjectPropertyLocatorFragment & A,const FAnimNextObjectPropertyLocatorFragment & B)
```

Результат определяет оператор == для левого операнда A.Path и правого операнда B.Path.

AST · строки 29–32

```
31 Возвращает A.Path == B.Path
```

<a id="sym-336090"></a>

## FAnimNextObjectPropertyLocatorFragment::Resolve

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectPropertyLocatorFragment.h, строка 34 · prototype

```
UE::UniversalObjectLocator::FResolveResult FAnimNextObjectPropertyLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336732)

<a id="sym-336091"></a>

## FAnimNextObjectPropertyLocatorFragment::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectPropertyLocatorFragment.h, строка 35 · prototype

```
UE::UniversalObjectLocator::FInitializeResult FAnimNextObjectPropertyLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

[Разбор связанной реализации](symbols-0337.md#sym-336736)

<a id="sym-336092"></a>

## FAnimNextObjectPropertyLocatorFragment::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectPropertyLocatorFragment.h, строка 36 · prototype

```
void FAnimNextObjectPropertyLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336733)

<a id="sym-336093"></a>

## FAnimNextObjectPropertyLocatorFragment::TryParseString

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectPropertyLocatorFragment.h, строка 37 · prototype

```
UE::UniversalObjectLocator::FParseStringResult FAnimNextObjectPropertyLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

[Разбор связанной реализации](symbols-0337.md#sym-336734)

<a id="sym-336094"></a>

## FAnimNextObjectPropertyLocatorFragment::ComputePriority

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectPropertyLocatorFragment.h, строка 38 · prototype

```
uint32 FAnimNextObjectPropertyLocatorFragment::ComputePriority(const UObject * Object,const UObject * Context)
```

[Разбор связанной реализации](symbols-0337.md#sym-336737)

<a id="sym-336095"></a>

## FAnimNextObjectPropertyLocatorFragment::GetLeafProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectPropertyLocatorFragment.h, строка 41 · prototype

```
FObjectProperty * FAnimNextObjectPropertyLocatorFragment::GetLeafProperty() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336738)

<a id="sym-336096"></a>

## FAnimNextObjectPropertyLocatorFragment::GetRootClass

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/AnimNextObjectPropertyLocatorFragment.h, строка 42 · prototype

```
UClass * FAnimNextObjectPropertyLocatorFragment::GetRootClass() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336739)

<a id="sym-336097"></a>

## UE::UAF::FParamUtils::GetCompatibility

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/ParamUtils.h, строка 20 · prototype

```
FParamCompatibility UE::UAF::FParamUtils::GetCompatibility(const FAnimNextParamType & InLHS,const FAnimNextParamType & InRHS)
```

[Разбор связанной реализации](symbols-0337.md#sym-336763)

Комментарий исходника

```
Check to see if a parameter handle is compatible with another. The order of the parameters
imply directionality, e.g. IsCompatible((int64)InLHS, (int32)InRHS) is allowed as no data loss
occurs, but IsCompatible((int32)InLHS, (int64)InRHS) is not as B could be truncated.
```

<a id="sym-336098"></a>

## UE::UAF::FParamUtils::CanUseFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/ParamUtils.h, строка 25 · prototype

```
bool UE::UAF::FParamUtils::CanUseFunction(const UFunction * InFunction,const UClass * InExpectedClass)
```

[Разбор связанной реализации](symbols-0337.md#sym-336765)

Комментарий исходника

```
Check whether the supplied function can be used to access/map parameters. Does not check type for validity.
@param	InFunction	The function to check
@param	InClass		The expected class to check - used to determine if hoisted functions are valid in this context.
```

<a id="sym-336099"></a>

## UE::UAF::FParamUtils::CanUseFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/ParamUtils.h, строка 31 · prototype

```
bool UE::UAF::FParamUtils::CanUseFunction(const UFunction * InFunction,const UClass * InExpectedClass,FAnimNextParamType & OutType)
```

[Разбор связанной реализации](symbols-0337.md#sym-336766)

Комментарий исходника

```
Check whether the supplied function can be used to access/map parameters. Checks type and returns it in OutType
@param	InFunction		The function to check
@param	InClass			The expected class to check - used to determine if hoisted functions are valid in this context.
@param	OutType			Type of the function's return value
```

<a id="sym-336100"></a>

## UE::UAF::FParamUtils::CanUseProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/ParamUtils.h, строка 34 · prototype

```
bool UE::UAF::FParamUtils::CanUseProperty(const FProperty * InProperty)
```

[Разбор связанной реализации](symbols-0337.md#sym-336767)

Комментарий исходника

```
Check (via flags only) the supplied property can be used to access/map parameters
```

<a id="sym-336101"></a>

## UE::UAF::FParamUtils::CanUseProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/ParamUtils.h, строка 37 · prototype

```
bool UE::UAF::FParamUtils::CanUseProperty(const FProperty * InProperty,FAnimNextParamType & OutType)
```

[Разбор связанной реализации](symbols-0337.md#sym-336768)

Комментарий исходника

```
Check whether the supplied property can be used to access/map parameters. Checks type and returns it in OutType
```

<a id="sym-336102"></a>

## UE::UAF::FParamUtils::LocatorToName

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/ParamUtils.h, строка 40 · prototype

```
FName UE::UAF::FParamUtils::LocatorToName(const FUniversalObjectLocator & InLocator)
```

[Разбор связанной реализации](symbols-0337.md#sym-336769)

Комментарий исходника

```
Convert a UOL to an FName
```

<a id="sym-336103"></a>

## FRigUnit_AnimNextParameterBeginExecution::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigUnit_AnimNextParameterBeginExecution.h, строка 17 · prototype

```
FRigUnit_AnimNextParameterBeginExecution::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336104"></a>

## FRigUnit_AnimNextParameterBeginExecution::GetUnitLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigUnit_AnimNextParameterBeginExecution.h, строка 20 · function

```
FString FRigUnit_AnimNextParameterBeginExecution::GetUnitLabel() const
```

Возвращает результат EntryPoint.ToString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает EntryPoint.ToString()
```

<a id="sym-336105"></a>

## FRigUnit_AnimNextParameterBeginExecution::GetEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigUnit_AnimNextParameterBeginExecution.h, строка 21 · function

```
FName FRigUnit_AnimNextParameterBeginExecution::GetEventName() const
```

AST · строки 21–21

```
21 Возвращает EntryPoint
```

<a id="sym-336106"></a>

## FRigUnit_AnimNextParameterBeginExecution::CanOnlyExistOnce

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigUnit_AnimNextParameterBeginExecution.h, строка 22 · function

```
bool FRigUnit_AnimNextParameterBeginExecution::CanOnlyExistOnce() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 22–22

```
22 Возвращает true
```

<a id="sym-336107"></a>

## FRigVMDispatch_GetLayerParameter::FRigVMDispatch_GetLayerParameter

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetLayerParameter.h, строка 24 · prototype

```
UE_API FRigVMDispatch_GetLayerParameter::FRigVMDispatch_GetLayerParameter()
```

[Разбор связанной реализации](symbols-0337.md#sym-336771)

<a id="sym-336108"></a>

## FRigVMDispatch_GetLayerParameter::GetExecuteContextStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetLayerParameter.h, строка 29 · function

```
UScriptStruct * FRigVMDispatch_GetLayerParameter::GetExecuteContextStruct() const
```

Возвращает результат FAnimNextExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FAnimNextExecuteContext::StaticStruct()
```

<a id="sym-336109"></a>

## FRigVMDispatch_GetLayerParameter::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetLayerParameter.h, строка 30 · prototype

```
UE_API FName FRigVMDispatch_GetLayerParameter::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336772)

<a id="sym-336110"></a>

## FRigVMDispatch_GetLayerParameter::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetLayerParameter.h, строка 31 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_GetLayerParameter::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336774)

<a id="sym-336111"></a>

## FRigVMDispatch_GetLayerParameter::GetArgumentMetaData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetLayerParameter.h, строка 33 · prototype

```
UE_API FString FRigVMDispatch_GetLayerParameter::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336773)

<a id="sym-336112"></a>

## FRigVMDispatch_GetLayerParameter::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetLayerParameter.h, строка 35 · prototype

```
UE_API FRigVMTemplateTypeMap FRigVMDispatch_GetLayerParameter::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336775)

<a id="sym-336113"></a>

## FRigVMDispatch_GetLayerParameter::IsSingleton

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetLayerParameter.h, строка 36 · function

```
bool FRigVMDispatch_GetLayerParameter::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 36–36

```
36 Возвращает true
```

<a id="sym-336114"></a>

## FRigVMDispatch_GetLayerParameter::GetDispatchFunctionImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetLayerParameter.h, строка 38 · function

```
FRigVMFunctionPtr FRigVMDispatch_GetLayerParameter::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_GetLayerParameter::Execute и возвращает результат.

AST · строки 38–41

```
40 Возвращает &FRigVMDispatch_GetLayerParameter::Execute
```

<a id="sym-336115"></a>

## FRigVMDispatch_GetLayerParameter::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetLayerParameter.h, строка 42 · prototype

```
UE_API void FRigVMDispatch_GetLayerParameter::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

[Разбор связанной реализации](symbols-0337.md#sym-336776)

<a id="sym-336116"></a>

## FRigVMDispatch_GetParameter::FRigVMDispatch_GetParameter

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetParameter.h, строка 24 · prototype

```
UE_API FRigVMDispatch_GetParameter::FRigVMDispatch_GetParameter()
```

[Разбор связанной реализации](symbols-0337.md#sym-336777)

<a id="sym-336117"></a>

## FRigVMDispatch_GetParameter::GetExecuteContextStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetParameter.h, строка 32 · function

```
UScriptStruct * FRigVMDispatch_GetParameter::GetExecuteContextStruct() const
```

Возвращает результат FAnimNextExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–32

```
32 Возвращает FAnimNextExecuteContext::StaticStruct()
```

<a id="sym-336118"></a>

## FRigVMDispatch_GetParameter::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetParameter.h, строка 33 · prototype

```
UE_API FName FRigVMDispatch_GetParameter::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336778)

<a id="sym-336119"></a>

## FRigVMDispatch_GetParameter::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetParameter.h, строка 34 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_GetParameter::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336780)

<a id="sym-336120"></a>

## FRigVMDispatch_GetParameter::GetArgumentMetaData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetParameter.h, строка 36 · prototype

```
UE_API FString FRigVMDispatch_GetParameter::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336779)

<a id="sym-336121"></a>

## FRigVMDispatch_GetParameter::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetParameter.h, строка 38 · prototype

```
UE_API FRigVMTemplateTypeMap FRigVMDispatch_GetParameter::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336781)

<a id="sym-336122"></a>

## FRigVMDispatch_GetParameter::IsSingleton

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetParameter.h, строка 39 · function

```
bool FRigVMDispatch_GetParameter::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 39–39

```
39 Возвращает true
```

<a id="sym-336123"></a>

## FRigVMDispatch_GetParameter::GetDispatchFunctionImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetParameter.h, строка 41 · function

```
FRigVMFunctionPtr FRigVMDispatch_GetParameter::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_GetParameter::Execute и возвращает результат.

AST · строки 41–44

```
43 Возвращает &FRigVMDispatch_GetParameter::Execute
```

<a id="sym-336124"></a>

## FRigVMDispatch_GetParameter::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetParameter.h, строка 45 · prototype

```
UE_API void FRigVMDispatch_GetParameter::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

[Разбор связанной реализации](symbols-0337.md#sym-336782)

<a id="sym-336125"></a>

## FRigVMDispatch_GetScopedParameter::FRigVMDispatch_GetScopedParameter

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetScopedParameter.h, строка 29 · prototype

```
UE_API FRigVMDispatch_GetScopedParameter::FRigVMDispatch_GetScopedParameter()
```

[Разбор связанной реализации](symbols-0337.md#sym-336783)

<a id="sym-336126"></a>

## FRigVMDispatch_GetScopedParameter::GetExecuteContextStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetScopedParameter.h, строка 35 · function

```
UScriptStruct * FRigVMDispatch_GetScopedParameter::GetExecuteContextStruct() const
```

Возвращает результат FAnimNextExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–35

```
35 Возвращает FAnimNextExecuteContext::StaticStruct()
```

<a id="sym-336127"></a>

## FRigVMDispatch_GetScopedParameter::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetScopedParameter.h, строка 36 · prototype

```
UE_API FName FRigVMDispatch_GetScopedParameter::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336784)

<a id="sym-336128"></a>

## FRigVMDispatch_GetScopedParameter::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetScopedParameter.h, строка 37 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_GetScopedParameter::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336786)

<a id="sym-336129"></a>

## FRigVMDispatch_GetScopedParameter::GetArgumentMetaData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetScopedParameter.h, строка 39 · prototype

```
UE_API FString FRigVMDispatch_GetScopedParameter::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336785)

<a id="sym-336130"></a>

## FRigVMDispatch_GetScopedParameter::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetScopedParameter.h, строка 41 · prototype

```
UE_API FRigVMTemplateTypeMap FRigVMDispatch_GetScopedParameter::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336787)

<a id="sym-336131"></a>

## FRigVMDispatch_GetScopedParameter::IsSingleton

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetScopedParameter.h, строка 42 · function

```
bool FRigVMDispatch_GetScopedParameter::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 42–42

```
42 Возвращает true
```

<a id="sym-336132"></a>

## FRigVMDispatch_GetScopedParameter::GetDispatchFunctionImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetScopedParameter.h, строка 44 · function

```
FRigVMFunctionPtr FRigVMDispatch_GetScopedParameter::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_GetScopedParameter::Execute и возвращает результат.

AST · строки 44–47

```
46 Возвращает &FRigVMDispatch_GetScopedParameter::Execute
```

<a id="sym-336133"></a>

## FRigVMDispatch_GetScopedParameter::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_GetScopedParameter.h, строка 48 · prototype

```
UE_API void FRigVMDispatch_GetScopedParameter::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

[Разбор связанной реализации](symbols-0337.md#sym-336788)

<a id="sym-336134"></a>

## FRigVMDispatch_SetLayerParameter::FRigVMDispatch_SetLayerParameter

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_SetLayerParameter.h, строка 24 · prototype

```
UE_API FRigVMDispatch_SetLayerParameter::FRigVMDispatch_SetLayerParameter()
```

[Разбор связанной реализации](symbols-0337.md#sym-336789)

<a id="sym-336135"></a>

## FRigVMDispatch_SetLayerParameter::GetExecuteContextStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_SetLayerParameter.h, строка 29 · function

```
UScriptStruct * FRigVMDispatch_SetLayerParameter::GetExecuteContextStruct() const
```

Возвращает результат FAnimNextExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–29

```
29 Возвращает FAnimNextExecuteContext::StaticStruct()
```

<a id="sym-336136"></a>

## FRigVMDispatch_SetLayerParameter::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_SetLayerParameter.h, строка 30 · prototype

```
UE_API FName FRigVMDispatch_SetLayerParameter::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336790)

<a id="sym-336137"></a>

## FRigVMDispatch_SetLayerParameter::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_SetLayerParameter.h, строка 31 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_SetLayerParameter::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336792)

<a id="sym-336138"></a>

## FRigVMDispatch_SetLayerParameter::GetArgumentMetaData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_SetLayerParameter.h, строка 33 · prototype

```
UE_API FString FRigVMDispatch_SetLayerParameter::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336791)

<a id="sym-336139"></a>

## FRigVMDispatch_SetLayerParameter::GetExecuteArguments_Impl

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_SetLayerParameter.h, строка 35 · prototype

```
UE_API TArray<FRigVMExecuteArgument> & FRigVMDispatch_SetLayerParameter::GetExecuteArguments_Impl(const FRigVMDispatchContext & InContext) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336793)

<a id="sym-336140"></a>

## FRigVMDispatch_SetLayerParameter::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_SetLayerParameter.h, строка 36 · prototype

```
UE_API FRigVMTemplateTypeMap FRigVMDispatch_SetLayerParameter::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336794)

<a id="sym-336141"></a>

## FRigVMDispatch_SetLayerParameter::IsSingleton

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_SetLayerParameter.h, строка 37 · function

```
bool FRigVMDispatch_SetLayerParameter::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 37–37

```
37 Возвращает true
```

<a id="sym-336142"></a>

## FRigVMDispatch_SetLayerParameter::GetDispatchFunctionImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_SetLayerParameter.h, строка 39 · function

```
FRigVMFunctionPtr FRigVMDispatch_SetLayerParameter::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_SetLayerParameter::Execute и возвращает результат.

AST · строки 39–42

```
41 Возвращает &FRigVMDispatch_SetLayerParameter::Execute
```

<a id="sym-336143"></a>

## FRigVMDispatch_SetLayerParameter::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Param/RigVMDispatch_SetLayerParameter.h, строка 43 · prototype

```
UE_API void FRigVMDispatch_SetLayerParameter::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

[Разбор связанной реализации](symbols-0337.md#sym-336795)

<a id="sym-336144"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::FindOrAddLocalRuntimeData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/RigVMRuntimeDataRegistry.h, строка 40 · prototype

```
UE_API TWeakPtr<FRigVMRuntimeData> UE::UAF::FRigVMRuntimeDataRegistry::FindOrAddLocalRuntimeData(const FRigVMRuntimeDataID & RigVMRuntimeDataID,const FRigVMExtendedExecuteContext & ReferenceContext)
```

[Разбор связанной реализации](symbols-0337.md#sym-336825)

Комментарий исходника

```
Finds or adds one VM runtime data instance for the passed ID in the TLS.
If it exists and the Context hash is correct, returns the TLS weak pointer.
If not found or the context hash is not correct, it creates a new instance in the Global storage and adds a Weak pointer to the TLS.

@param RigVMRuntimeDataID The key to find or associate (if created) the instance with.
@param ReferenceContext Reference context to copy data from (if not found or found but the context hash is not correct)
@param bOutHasBeenUpdated Out : True If the ID did not exist or existed but the Context hash was not correct
@return A weak pointer to the data as stored in the TLS map.
```

<a id="sym-336145"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::FindLocalRuntimeData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/RigVMRuntimeDataRegistry.h, строка 48 · prototype

```
UE_API TWeakPtr<FRigVMRuntimeData> UE::UAF::FRigVMRuntimeDataRegistry::FindLocalRuntimeData(const FRigVMRuntimeDataID & RigVMRuntimeDataID)
```

[Разбор связанной реализации](symbols-0337.md#sym-336826)

Комментарий исходника

```
Finds the instance VM runtime data ID in the TLS storage

@param RigVMRuntimeDataID The key to find the associated data with.
@return A pointer to the data as stored in the TLS map.
```

<a id="sym-336146"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::AddRuntimeData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/RigVMRuntimeDataRegistry.h, строка 58 · prototype

```
UE_API TWeakPtr<FRigVMRuntimeData> UE::UAF::FRigVMRuntimeDataRegistry::AddRuntimeData(const FRigVMRuntimeDataID & RigVMRuntimeDataID,const FRigVMExtendedExecuteContext & ReferenceContext)
```

[Разбор связанной реализации](symbols-0337.md#sym-336827)

Комментарий исходника

```
Adds one VM runtime data instance for the passed ID in the Global storage and adds a Weak pointer to the TLS.
Adding a new instance is only allowed if it does not already exist in the TLS

@param RigVMRuntimeDataID The key to associate the data with.
@param ReferenceContext Reference context to copy data from
@return A weak pointer to the data as stored in the TLS map.
```

<a id="sym-336147"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::ReleaseAllVMRuntimeData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/RigVMRuntimeDataRegistry.h, строка 65 · prototype

```
UE_API void UE::UAF::FRigVMRuntimeDataRegistry::ReleaseAllVMRuntimeData(const FRigVMRuntimeDataID & RigVMRuntimeDataID)
```

[Разбор связанной реализации](symbols-0337.md#sym-336828)

Комментарий исходника

```
Destroys all the VM runtime data instances for the passed ID. This should be only called when the VM is destroyed.

@param RigVMRuntimeDataID The key to find the associated data with.
```

<a id="sym-336148"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::AddGlobalRuntimeData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/RigVMRuntimeDataRegistry.h, строка 68 · prototype

```
UE_API TSharedPtr<FRigVMRuntimeData> UE::UAF::FRigVMRuntimeDataRegistry::AddGlobalRuntimeData(const FRigVMRuntimeDataID & RigVMRuntimeDataID,const FRigVMExtendedExecuteContext & ReferenceContext)
```

[Разбор связанной реализации](symbols-0337.md#sym-336829)

<a id="sym-336149"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::ReleaseAllGlobalRuntimeData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/RigVMRuntimeDataRegistry.h, строка 69 · prototype

```
UE_API void UE::UAF::FRigVMRuntimeDataRegistry::ReleaseAllGlobalRuntimeData(const FRigVMRuntimeDataID & RigVMRuntimeDataID)
```

[Разбор связанной реализации](symbols-0337.md#sym-336830)

<a id="sym-336150"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::HandlePostGarbageCollect

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/RigVMRuntimeDataRegistry.h, строка 72 · prototype

```
UE_API void UE::UAF::FRigVMRuntimeDataRegistry::HandlePostGarbageCollect()
```

[Разбор связанной реализации](symbols-0337.md#sym-336831)

Комментарий исходника

```
Post GC callback to signal a compaction has to be done (and perform it on game thread)
```

<a id="sym-336151"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::PerformGlobalStorageCompaction

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/RigVMRuntimeDataRegistry.h, строка 75 · prototype

```
UE_API void UE::UAF::FRigVMRuntimeDataRegistry::PerformGlobalStorageCompaction()
```

[Разбор связанной реализации](symbols-0337.md#sym-336832)

Комментарий исходника

```
Checks if any of the stored VM datas have been deleted and removes deleted elements. Main thread only.
```

<a id="sym-336152"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::PerformLocalStorageCompaction

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/RigVMRuntimeDataRegistry.h, строка 77 · prototype

```
UE_API void UE::UAF::FRigVMRuntimeDataRegistry::PerformLocalStorageCompaction()
```

[Разбор связанной реализации](symbols-0337.md#sym-336833)

Комментарий исходника

```
Checks if any of the stored VM datas have been deleted and removes deleted elements in the TLS storage.
```

<a id="sym-336153"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/RigVMRuntimeDataRegistry.h, строка 80 · prototype

```
UE_API void UE::UAF::FRigVMRuntimeDataRegistry::Init()
```

[Разбор связанной реализации](symbols-0337.md#sym-336823)

Комментарий исходника

```
Module lifetime functions
```

<a id="sym-336154"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::Destroy

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/RigVMRuntimeDataRegistry.h, строка 81 · prototype

```
UE_API void UE::UAF::FRigVMRuntimeDataRegistry::Destroy()
```

[Разбор связанной реализации](symbols-0337.md#sym-336824)

<a id="sym-336155"></a>

## FUAFAssetContextData::FUAFAssetContextData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Script/UAFAssetContextData.h, строка 18 · prototype

```
FUAFAssetContextData::FUAFAssetContextData()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336156"></a>

## FUAFAssetContextData::FUAFAssetContextData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Script/UAFAssetContextData.h, строка 20 · function

```
FUAFAssetContextData::FUAFAssetContextData(FUAFAssetInstance & InInstance,FName InEventName,float InDeltaTime)
```

AST · строки 20–25

```
21 Инициализирует — : FUAFScriptContextData(InEventName) , Instance(&InInstance) , DeltaTime(InDeltaTime)
24 Пустое тело функции.
```

<a id="sym-336157"></a>

## FUAFAssetContextData::GetDeltaTime

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Script/UAFAssetContextData.h, строка 28 · function

```
float FUAFAssetContextData::GetDeltaTime() const
```

AST · строки 28–31

```
30 Возвращает DeltaTime
```

<a id="sym-336158"></a>

## FUAFAssetContextData::GetInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Script/UAFAssetContextData.h, строка 34 · function

```
FUAFAssetInstance & FUAFAssetContextData::GetInstance() const
```

Границы Ctags · строки 34–38

```
36 Вызывает check(Instance != nullptr)
37 Возвращает *Instance
```

<a id="sym-336159"></a>

## FUAFScriptContextData::FUAFScriptContextData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Script/UAFScriptContextData.h, строка 15 · prototype

```
FUAFScriptContextData::FUAFScriptContextData()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336160"></a>

## FUAFScriptContextData::FUAFScriptContextData

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Script/UAFScriptContextData.h, строка 17 · function

```
FUAFScriptContextData::FUAFScriptContextData(FName InEventName)
```

AST · строки 17–19

```
18 Инициализирует — : EventName(InEventName)
19 Пустое тело функции.
```

<a id="sym-336161"></a>

## FUAFScriptContextData::GetEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Script/UAFScriptContextData.h, строка 22 · function

```
FName FUAFScriptContextData::GetEventName() const
```

AST · строки 22–25

```
24 Возвращает EventName
```

<a id="sym-336162"></a>

## UE::UAF::IVirtualValueBundle::~IVirtualValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/UAF/ValueRuntime/IVirtualValueBundle.h, строка 29 · prototype

```
UE::UAF::IVirtualValueBundle::~IVirtualValueBundle()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336163"></a>

## UE::UAF::IVirtualValueBundle::GetLODPose

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/UAF/ValueRuntime/IVirtualValueBundle.h, строка 32 · function

```
const FAnimNextGraphLODPose * UE::UAF::IVirtualValueBundle::GetLODPose() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 32–32

```
32 Возвращает nullptr
```

<a id="sym-336164"></a>

## UE::UAF::IVirtualValueBundle::GetValueBundle

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/UAF/ValueRuntime/IVirtualValueBundle.h, строка 35 · function

```
const FValueBundleHeap * UE::UAF::IVirtualValueBundle::GetValueBundle() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 35–35

```
35 Возвращает nullptr
```

<a id="sym-336165"></a>

## UE::UAF::IVirtualValueBundle::GetAnimGraphReference

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/UAF/ValueRuntime/IVirtualValueBundle.h, строка 38 · function

```
const FWeakAnimGraphReference * UE::UAF::IVirtualValueBundle::GetAnimGraphReference() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 38–38

```
38 Возвращает nullptr
```

<a id="sym-336166"></a>

## UE::UAF::IVirtualValueBundle::GetInlineGraph

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/UAF/ValueRuntime/IVirtualValueBundle.h, строка 41 · function

```
const FTraitPtr * UE::UAF::IVirtualValueBundle::GetInlineGraph() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–41

```
41 Возвращает nullptr
```

<a id="sym-336167"></a>

## FAnimNextVariableOverridesCollection::GetOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/AnimNextVariableOverridesCollection.h, строка 21 · function

```
TWeakPtr<const UE::UAF::FVariableOverridesCollection> FAnimNextVariableOverridesCollection::GetOverrides() const
```

AST · строки 21–24

```
23 Возвращает Collection
```

<a id="sym-336168"></a>

## FAnimNextVariableOverridesCollection::AddStructReferencedObjects

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/AnimNextVariableOverridesCollection.h, строка 26 · prototype

```
void FAnimNextVariableOverridesCollection::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0338.md#sym-337351)

<a id="sym-336169"></a>

## FRigUnit_CopyModuleProxyVariables::FRigUnit_CopyModuleProxyVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigUnit_CopyModuleProxyVariables.h, строка 16 · prototype

```
FRigUnit_CopyModuleProxyVariables::FRigUnit_CopyModuleProxyVariables()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336170"></a>

## FRigUnit_CopyModuleProxyVariables::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigUnit_CopyModuleProxyVariables.h, строка 18 · prototype

```
FRigUnit_CopyModuleProxyVariables::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336171"></a>

## FRigUnit_ResolveUniversalObjectLocator::FRigUnit_ResolveUniversalObjectLocator

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigUnit_ResolveUniversalObjectLocator.h, строка 17 · prototype

```
FRigUnit_ResolveUniversalObjectLocator::FRigUnit_ResolveUniversalObjectLocator()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336172"></a>

## FRigUnit_ResolveUniversalObjectLocator::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigUnit_ResolveUniversalObjectLocator.h, строка 19 · prototype

```
FRigUnit_ResolveUniversalObjectLocator::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336173"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionBase::FRigVMDispatch_CallHoistedAccessorFunctionBase

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallHoistedAccessorFunction.h, строка 17 · prototype

```
UE_API FRigVMDispatch_CallHoistedAccessorFunctionBase::FRigVMDispatch_CallHoistedAccessorFunctionBase()
```

[Разбор связанной реализации](symbols-0338.md#sym-337380)

<a id="sym-336174"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionBase::GetExecuteContextStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallHoistedAccessorFunction.h, строка 24 · function

```
UScriptStruct * FRigVMDispatch_CallHoistedAccessorFunctionBase::GetExecuteContextStruct() const
```

Возвращает результат FAnimNextExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает FAnimNextExecuteContext::StaticStruct()
```

<a id="sym-336175"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionBase::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallHoistedAccessorFunction.h, строка 25 · prototype

```
UE_API FName FRigVMDispatch_CallHoistedAccessorFunctionBase::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337381)

<a id="sym-336176"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionBase::RegisterDependencyTypes_NoLock

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallHoistedAccessorFunction.h, строка 26 · prototype

```
UE_API void FRigVMDispatch_CallHoistedAccessorFunctionBase::RegisterDependencyTypes_NoLock(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337382)

<a id="sym-336177"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionBase::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallHoistedAccessorFunction.h, строка 27 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_CallHoistedAccessorFunctionBase::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337383)

<a id="sym-336178"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionBase::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallHoistedAccessorFunction.h, строка 28 · prototype

```
UE_API FRigVMTemplateTypeMap FRigVMDispatch_CallHoistedAccessorFunctionBase::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337384)

<a id="sym-336179"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionBase::IsSingleton

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallHoistedAccessorFunction.h, строка 29 · function

```
bool FRigVMDispatch_CallHoistedAccessorFunctionBase::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-336180"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionNative::FRigVMDispatch_CallHoistedAccessorFunctionNative

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallHoistedAccessorFunction.h, строка 38 · prototype

```
UE_API FRigVMDispatch_CallHoistedAccessorFunctionNative::FRigVMDispatch_CallHoistedAccessorFunctionNative()
```

[Разбор связанной реализации](symbols-0338.md#sym-337385)

<a id="sym-336181"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionNative::GetDispatchFunctionImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallHoistedAccessorFunction.h, строка 41 · function

```
FRigVMFunctionPtr FRigVMDispatch_CallHoistedAccessorFunctionNative::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_CallHoistedAccessorFunctionNative::Execute и возвращает результат.

AST · строки 41–44

```
43 Возвращает &FRigVMDispatch_CallHoistedAccessorFunctionNative::Execute
```

<a id="sym-336182"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionNative::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallHoistedAccessorFunction.h, строка 45 · prototype

```
void FRigVMDispatch_CallHoistedAccessorFunctionNative::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

[Разбор связанной реализации](symbols-0338.md#sym-337386)

<a id="sym-336183"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionScript::FRigVMDispatch_CallHoistedAccessorFunctionScript

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallHoistedAccessorFunction.h, строка 54 · prototype

```
UE_API FRigVMDispatch_CallHoistedAccessorFunctionScript::FRigVMDispatch_CallHoistedAccessorFunctionScript()
```

[Разбор связанной реализации](symbols-0338.md#sym-337387)

<a id="sym-336184"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionScript::GetDispatchFunctionImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallHoistedAccessorFunction.h, строка 57 · function

```
FRigVMFunctionPtr FRigVMDispatch_CallHoistedAccessorFunctionScript::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_CallHoistedAccessorFunctionScript::Execute и возвращает результат.

AST · строки 57–60

```
59 Возвращает &FRigVMDispatch_CallHoistedAccessorFunctionScript::Execute
```

<a id="sym-336185"></a>

## FRigVMDispatch_CallHoistedAccessorFunctionScript::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallHoistedAccessorFunction.h, строка 61 · prototype

```
void FRigVMDispatch_CallHoistedAccessorFunctionScript::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

[Разбор связанной реализации](symbols-0338.md#sym-337388)

<a id="sym-336186"></a>

## FRigVMDispatch_CallObjectAccessorFunctionBase::FRigVMDispatch_CallObjectAccessorFunctionBase

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallObjectAccessorFunction.h, строка 17 · prototype

```
UE_API FRigVMDispatch_CallObjectAccessorFunctionBase::FRigVMDispatch_CallObjectAccessorFunctionBase()
```

[Разбор связанной реализации](symbols-0338.md#sym-337389)

<a id="sym-336187"></a>

## FRigVMDispatch_CallObjectAccessorFunctionBase::GetExecuteContextStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallObjectAccessorFunction.h, строка 24 · function

```
UScriptStruct * FRigVMDispatch_CallObjectAccessorFunctionBase::GetExecuteContextStruct() const
```

Возвращает результат FAnimNextExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает FAnimNextExecuteContext::StaticStruct()
```

<a id="sym-336188"></a>

## FRigVMDispatch_CallObjectAccessorFunctionBase::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallObjectAccessorFunction.h, строка 25 · prototype

```
UE_API FName FRigVMDispatch_CallObjectAccessorFunctionBase::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337390)

<a id="sym-336189"></a>

## FRigVMDispatch_CallObjectAccessorFunctionBase::RegisterDependencyTypes_NoLock

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallObjectAccessorFunction.h, строка 26 · prototype

```
UE_API void FRigVMDispatch_CallObjectAccessorFunctionBase::RegisterDependencyTypes_NoLock(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337391)

<a id="sym-336190"></a>

## FRigVMDispatch_CallObjectAccessorFunctionBase::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallObjectAccessorFunction.h, строка 27 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_CallObjectAccessorFunctionBase::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337392)

<a id="sym-336191"></a>

## FRigVMDispatch_CallObjectAccessorFunctionBase::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallObjectAccessorFunction.h, строка 28 · prototype

```
UE_API FRigVMTemplateTypeMap FRigVMDispatch_CallObjectAccessorFunctionBase::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337393)

<a id="sym-336192"></a>

## FRigVMDispatch_CallObjectAccessorFunctionBase::IsSingleton

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallObjectAccessorFunction.h, строка 29 · function

```
bool FRigVMDispatch_CallObjectAccessorFunctionBase::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-336193"></a>

## FRigVMDispatch_CallObjectAccessorFunctionNative::FRigVMDispatch_CallObjectAccessorFunctionNative

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallObjectAccessorFunction.h, строка 38 · prototype

```
UE_API FRigVMDispatch_CallObjectAccessorFunctionNative::FRigVMDispatch_CallObjectAccessorFunctionNative()
```

[Разбор связанной реализации](symbols-0338.md#sym-337394)

<a id="sym-336194"></a>

## FRigVMDispatch_CallObjectAccessorFunctionNative::GetDispatchFunctionImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallObjectAccessorFunction.h, строка 41 · function

```
FRigVMFunctionPtr FRigVMDispatch_CallObjectAccessorFunctionNative::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_CallObjectAccessorFunctionNative::Execute и возвращает результат.

AST · строки 41–44

```
43 Возвращает &FRigVMDispatch_CallObjectAccessorFunctionNative::Execute
```

<a id="sym-336195"></a>

## FRigVMDispatch_CallObjectAccessorFunctionNative::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallObjectAccessorFunction.h, строка 45 · prototype

```
void FRigVMDispatch_CallObjectAccessorFunctionNative::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

[Разбор связанной реализации](symbols-0338.md#sym-337395)

<a id="sym-336196"></a>

## FRigVMDispatch_CallObjectAccessorFunctionScript::FRigVMDispatch_CallObjectAccessorFunctionScript

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallObjectAccessorFunction.h, строка 54 · prototype

```
UE_API FRigVMDispatch_CallObjectAccessorFunctionScript::FRigVMDispatch_CallObjectAccessorFunctionScript()
```

[Разбор связанной реализации](symbols-0338.md#sym-337396)

<a id="sym-336197"></a>

## FRigVMDispatch_CallObjectAccessorFunctionScript::GetDispatchFunctionImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallObjectAccessorFunction.h, строка 57 · function

```
FRigVMFunctionPtr FRigVMDispatch_CallObjectAccessorFunctionScript::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_CallObjectAccessorFunctionScript::Execute и возвращает результат.

AST · строки 57–60

```
59 Возвращает &FRigVMDispatch_CallObjectAccessorFunctionScript::Execute
```

<a id="sym-336198"></a>

## FRigVMDispatch_CallObjectAccessorFunctionScript::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_CallObjectAccessorFunction.h, строка 61 · prototype

```
void FRigVMDispatch_CallObjectAccessorFunctionScript::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

[Разбор связанной реализации](symbols-0338.md#sym-337397)

<a id="sym-336199"></a>

## FRigVMDispatch_GetObjectProperty::FRigVMDispatch_GetObjectProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_GetObjectProperty.h, строка 17 · prototype

```
UE_API FRigVMDispatch_GetObjectProperty::FRigVMDispatch_GetObjectProperty()
```

[Разбор связанной реализации](symbols-0338.md#sym-337398)

<a id="sym-336200"></a>

## FRigVMDispatch_GetObjectProperty::GetExecuteContextStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_GetObjectProperty.h, строка 24 · function

```
UScriptStruct * FRigVMDispatch_GetObjectProperty::GetExecuteContextStruct() const
```

Возвращает результат FAnimNextExecuteContext::StaticStruct без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает FAnimNextExecuteContext::StaticStruct()
```

<a id="sym-336201"></a>

## FRigVMDispatch_GetObjectProperty::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_GetObjectProperty.h, строка 25 · prototype

```
UE_API FName FRigVMDispatch_GetObjectProperty::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337399)

<a id="sym-336202"></a>

## FRigVMDispatch_GetObjectProperty::RegisterDependencyTypes_NoLock

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_GetObjectProperty.h, строка 26 · prototype

```
UE_API void FRigVMDispatch_GetObjectProperty::RegisterDependencyTypes_NoLock(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337400)

<a id="sym-336203"></a>

## FRigVMDispatch_GetObjectProperty::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_GetObjectProperty.h, строка 27 · prototype

```
UE_API const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_GetObjectProperty::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337401)

<a id="sym-336204"></a>

## FRigVMDispatch_GetObjectProperty::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_GetObjectProperty.h, строка 28 · prototype

```
UE_API FRigVMTemplateTypeMap FRigVMDispatch_GetObjectProperty::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337402)

<a id="sym-336205"></a>

## FRigVMDispatch_GetObjectProperty::IsSingleton

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_GetObjectProperty.h, строка 29 · function

```
bool FRigVMDispatch_GetObjectProperty::IsSingleton() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 29–29

```
29 Возвращает true
```

<a id="sym-336206"></a>

## FRigVMDispatch_GetObjectProperty::GetDispatchFunctionImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_GetObjectProperty.h, строка 31 · function

```
FRigVMFunctionPtr FRigVMDispatch_GetObjectProperty::GetDispatchFunctionImpl(const FRigVMTemplateTypeMap & InTypes,const FRigVMRegistryHandle & InRegistry) const
```

Применяет унарный оператор & к FRigVMDispatch_GetObjectProperty::Execute и возвращает результат.

AST · строки 31–34

```
33 Возвращает &FRigVMDispatch_GetObjectProperty::Execute
```

<a id="sym-336207"></a>

## FRigVMDispatch_GetObjectProperty::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/RigVMDispatch_GetObjectProperty.h, строка 35 · prototype

```
UE_API void FRigVMDispatch_GetObjectProperty::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

[Разбор связанной реализации](symbols-0338.md#sym-337403)

<a id="sym-336208"></a>

## UE::UAF::Private::HandleLiveCodingPatchComplete

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/StructDataCache.h, строка 13 · prototype

```
void UE::UAF::Private::HandleLiveCodingPatchComplete()
```

[Разбор связанной реализации](symbols-0338.md#sym-337421)

<a id="sym-336209"></a>

## UE::UAF::FStructDataCache::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/StructDataCache.h, строка 20 · prototype

```
void UE::UAF::FStructDataCache::Init()
```

[Разбор связанной реализации](symbols-0338.md#sym-337428)

Комментарий исходника

```
Initialize the cache
```

<a id="sym-336210"></a>

## UE::UAF::FStructDataCache::Destroy

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/StructDataCache.h, строка 23 · prototype

```
void UE::UAF::FStructDataCache::Destroy()
```

[Разбор связанной реализации](symbols-0338.md#sym-337429)

Комментарий исходника

```
Destroy the cache
```

<a id="sym-336211"></a>

## UE::UAF::FStructDataCache::GetStructInfo

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/StructDataCache.h, строка 26 · prototype

```
TSharedRef<FStructDataCache> UE::UAF::FStructDataCache::GetStructInfo(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0338.md#sym-337424)

Комментарий исходника

```
Get/cache info about a struct
```

<a id="sym-336212"></a>

## UE::UAF::FStructDataCache::GetProperties

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/StructDataCache.h, строка 36 · function

```
TConstArrayView<FPropertyInfo> UE::UAF::FStructDataCache::GetProperties() const
```

AST · строки 36–39

```
38 Возвращает Properties
```

<a id="sym-336213"></a>

## UE::UAF::FStructDataCache::FStructDataCache

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/StructDataCache.h, строка 46 · prototype

```
UE::UAF::FStructDataCache::FStructDataCache(const UScriptStruct * InStruct)
```

[Разбор связанной реализации](symbols-0338.md#sym-337423)

<a id="sym-336214"></a>

## UE::UAF::FStructDataCache::Rebuild

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/StructDataCache.h, строка 48 · prototype

```
void UE::UAF::FStructDataCache::Rebuild()
```

[Разбор связанной реализации](symbols-0338.md#sym-337426)

<a id="sym-336215"></a>

## FUAFInstanceVariableContainer::FUAFInstanceVariableContainer

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 38 · prototype

```
FUAFInstanceVariableContainer::FUAFInstanceVariableContainer()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336216"></a>

## FUAFInstanceVariableContainer::AddStructReferencedObjects

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 41 · prototype

```
void FUAFInstanceVariableContainer::AddStructReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0338.md#sym-337474)

Комментарий исходника

```
GC support
```

<a id="sym-336217"></a>

## FUAFInstanceVariableContainer::FUAFInstanceVariableContainer

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 55 · prototype

```
FUAFInstanceVariableContainer::FUAFInstanceVariableContainer(const FUAFAssetInstance & InHostInstance,const UScriptStruct * InStruct,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides=nullptr,int32 InOverridesIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0338.md#sym-337458)

Комментарий исходника

```
Construct from struct data, copying the defaults. Optional overrides provided.
```

<a id="sym-336218"></a>

## FUAFInstanceVariableContainer::FUAFInstanceVariableContainer

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 58 · prototype

```
FUAFInstanceVariableContainer::FUAFInstanceVariableContainer(const FUAFAssetInstance & InHostInstance,const UUAFRigVMAsset * InAsset,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides=nullptr,int32 InOverridesIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0338.md#sym-337459)

Комментарий исходника

```
Construct from an asset, copying the variables. Optional overrides provided.
```

<a id="sym-336219"></a>

## FUAFInstanceVariableContainer::FUAFInstanceVariableContainer

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 61 · prototype

```
FUAFInstanceVariableContainer::FUAFInstanceVariableContainer(const FUAFAssetInstance & InHostInstance,const IRigVMRuntimeAssetInterface * InAsset,const TSharedPtr<const UE::UAF::FVariableOverridesCollection> & InOverrides=nullptr,int32 InOverridesIndex=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0338.md#sym-337460)

Комментарий исходника

```
Construct from a IRigVMRuntimeAssetInterface, copying the variables. Optional overrides provided.
```

<a id="sym-336220"></a>

## FUAFInstanceVariableContainer::GetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 64 · prototype

```
EPropertyBagResult FUAFInstanceVariableContainer::GetVariable(int32 InVariableIndex,const FAnimNextParamType & InType,TArrayView<uint8> OutResult) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337461)

Комментарий исходника

```
Gets the value of the specified variable. If the type does not match exactly then a conversion will be attempted.
```

<a id="sym-336221"></a>

## FUAFInstanceVariableContainer::AccessVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 67 · prototype

```
EPropertyBagResult FUAFInstanceVariableContainer::AccessVariable(int32 InVariableIndex,const FAnimNextParamType & InType,TArrayView<uint8> & OutResult)
```

[Разбор связанной реализации](symbols-0338.md#sym-337462)

Комментарий исходника

```
Access the memory of the variable directly. Type must match strictly, no conversions are performed
```

<a id="sym-336222"></a>

## FUAFInstanceVariableContainer::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 70 · prototype

```
EPropertyBagResult FUAFInstanceVariableContainer::SetVariable(int32 InVariableIndex,const FAnimNextParamType & InType,TConstArrayView<uint8> InNewValue)
```

[Разбор связанной реализации](symbols-0338.md#sym-337465)

Комментарий исходника

```
Sets the value of the specified variable. If the type does not match exactly then a conversion will be attempted.
```

<a id="sym-336223"></a>

## FUAFInstanceVariableContainer::GetAllVariablesOfType

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 73 · prototype

```
void FUAFInstanceVariableContainer::GetAllVariablesOfType(const FAnimNextParamType & InType,TArray<FAnimNextVariableReference> & OutVariables) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337466)

Комментарий исходника

```
Find references to all variables of the specified type
```

<a id="sym-336224"></a>

## FUAFInstanceVariableContainer::ForEachVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 76 · prototype

```
bool FUAFInstanceVariableContainer::ForEachVariable(TFunctionRef<bool (FName,const FAnimNextParamType &,int32)> InFunction,int32 & InOutVariableIndex) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337467)

Комментарий исходника

```
Iterate over all variables calling InFunction
```

<a id="sym-336225"></a>

## FUAFInstanceVariableContainer::GetVariableType

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 79 · prototype

```
FAnimNextParamType FUAFInstanceVariableContainer::GetVariableType(int32 InVariableIndex) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337468)

Комментарий исходника

```
Get the type of the variable at the specified index
```

<a id="sym-336226"></a>

## FUAFInstanceVariableContainer::AccessVariableUnchecked

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 82 · prototype

```
void FUAFInstanceVariableContainer::AccessVariableUnchecked(int32 InVariableIndex,const FProperty * & OutProperty,TArrayView<uint8> & OutResult)
```

[Разбор связанной реализации](symbols-0338.md#sym-337463)

Комментарий исходника

```
Unchecked, non-type converting version of AccessVariable
```

<a id="sym-336227"></a>

## FUAFInstanceVariableContainer::GetFName

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 85 · prototype

```
FName FUAFInstanceVariableContainer::GetFName() const
```

[Разбор связанной реализации](symbols-0338.md#sym-337464)

Комментарий исходника

```
Get the name of the underlying object (asset, struct etc) that this instance variable container is initialized from
```

<a id="sym-336228"></a>

## FUAFInstanceVariableContainer::Migrate

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 89 · prototype

```
void FUAFInstanceVariableContainer::Migrate()
```

[Разбор связанной реализации](symbols-0338.md#sym-337472)

Комментарий исходника

```
Used during compilation, migrate all variables to new bags according to new defaults.
```

<a id="sym-336229"></a>

## FUAFInstanceVariableContainer::ResolveOverrides

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 93 · prototype

```
void FUAFInstanceVariableContainer::ResolveOverrides()
```

[Разбор связанной реализации](symbols-0338.md#sym-337469)

Комментарий исходника

```
Resolve any overrides from an outer host
```

<a id="sym-336230"></a>

## FUAFInstanceVariableContainer::GetRigVMMemoryForVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableContainer.h, строка 96 · prototype

```
void FUAFInstanceVariableContainer::GetRigVMMemoryForVariables(TConstArrayView<FRigVMExternalVariableDef> InVariableDefs,TArray<FRigVMExternalVariableRuntimeData> & OutRuntimeData)
```

[Разбор связанной реализации](symbols-0338.md#sym-337473)

Комментарий исходника

```
Indirect RigVM memory handles to either variables or overrides, filling the supplied array
```

<a id="sym-336231"></a>

## FUAFInstanceVariableContainerProxy::FUAFInstanceVariableContainerProxy

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableDataProxy.h, строка 18 · prototype

```
FUAFInstanceVariableContainerProxy::FUAFInstanceVariableContainerProxy()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336232"></a>

## FUAFInstanceVariableContainerProxy::FUAFInstanceVariableContainerProxy

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableDataProxy.h, строка 20 · prototype

```
FUAFInstanceVariableContainerProxy::FUAFInstanceVariableContainerProxy(const FUAFInstanceVariableContainer & InVariables)
```

[Разбор связанной реализации](symbols-0338.md#sym-337497)

<a id="sym-336233"></a>

## FUAFInstanceVariableContainerProxy::AccessVariableWithDirtyFlag

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableDataProxy.h, строка 23 · prototype

```
EPropertyBagResult FUAFInstanceVariableContainerProxy::AccessVariableWithDirtyFlag(int32 InVariableIndex,const FAnimNextParamType & InType,TArrayView<uint8> & OutResult)
```

[Разбор связанной реализации](symbols-0338.md#sym-337498)

Комментарий исходника

```
Accesses the value of the specified variable, setting the dirty flag
```

<a id="sym-336234"></a>

## FUAFInstanceVariableContainerProxy::SetVariableWithDirtyFlag

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableDataProxy.h, строка 26 · prototype

```
EPropertyBagResult FUAFInstanceVariableContainerProxy::SetVariableWithDirtyFlag(int32 InVariableIndex,const FAnimNextParamType & InType,TConstArrayView<uint8> InNewValue)
```

[Разбор связанной реализации](symbols-0338.md#sym-337499)

Комментарий исходника

```
Sets the value of the specified variable, setting the dirty flag
```

<a id="sym-336235"></a>

## FUAFInstanceVariableDataProxy::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableDataProxy.h, строка 42 · prototype

```
void FUAFInstanceVariableDataProxy::Initialize(const FUAFInstanceVariableData & InVariables)
```

[Разбор связанной реализации](symbols-0338.md#sym-337500)

Комментарий исходника

```
Sets up this proxy variable array from the supplied variables array
```

<a id="sym-336236"></a>

## FUAFInstanceVariableDataProxy::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableDataProxy.h, строка 45 · prototype

```
void FUAFInstanceVariableDataProxy::Reset()
```

[Разбор связанной реализации](symbols-0338.md#sym-337501)

Комментарий исходника

```
Resets this proxy variables array to its default state
```

<a id="sym-336237"></a>

## FUAFInstanceVariableDataProxy::WriteVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableDataProxy.h, строка 48 · prototype

```
EPropertyBagResult FUAFInstanceVariableDataProxy::WriteVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TArrayView<uint8> & OutResult)
```

[Разбор связанной реализации](symbols-0338.md#sym-337502)

Комментарий исходника

```
Access the memory of the variable directly for writing. Type must match strictly, no conversions are performed.
```

<a id="sym-336238"></a>

## FUAFInstanceVariableDataProxy::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableDataProxy.h, строка 51 · prototype

```
EPropertyBagResult FUAFInstanceVariableDataProxy::SetVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InNewValue)
```

[Разбор связанной реализации](symbols-0338.md#sym-337503)

Комментарий исходника

```
Sets the value of the specified variable. If the type does not match exactly then a conversion will be attempted.
```

<a id="sym-336239"></a>

## FUAFInstanceVariableDataProxy::AccessVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableDataProxy.h, строка 54 · prototype

```
EPropertyBagResult FUAFInstanceVariableDataProxy::AccessVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TArrayView<uint8> & OutValue)
```

[Разбор связанной реализации](symbols-0338.md#sym-337504)

Комментарий исходника

```
Access the memory of the variable directly. Type must match strictly, no conversions are performed.
```

<a id="sym-336240"></a>

## FUAFInstanceVariableDataProxy::WriteVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableDataProxy.h, строка 57 · prototype

```
bool FUAFInstanceVariableDataProxy::WriteVariables(const UScriptStruct * InStruct,TFunctionRef<void (FStructView)> InFunction)
```

[Разбор связанной реализации](symbols-0338.md#sym-337505)

Комментарий исходника

```
Access the memory of the variables set directly for writing. All variables in the set are dirtied.
```

<a id="sym-336241"></a>

## FUAFInstanceVariableDataProxy::CopyDirty

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableDataProxy.h, строка 60 · prototype

```
void FUAFInstanceVariableDataProxy::CopyDirty()
```

[Разбор связанной реализации](symbols-0338.md#sym-337506)

Комментарий исходника

```
Copies any dirty variables over to the corresponding Variables
```

<a id="sym-336242"></a>

## FUAFInstanceVariableDataProxy::IsVariableDirty

Plugins/Experimental/UAF/UAF/Source/UAF/Internal/Variables/UAFInstanceVariableDataProxy.h, строка 63 · prototype

```
bool FUAFInstanceVariableDataProxy::IsVariableDirty(const FAnimNextVariableReference & InVariable) const
```

[Разбор связанной реализации](symbols-0338.md#sym-337507)

Комментарий исходника

```
Returns whether the variable has been marked as dirty
```

<a id="sym-336243"></a>

## UAnimNextConfig::PostEditChangeProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextConfig.cpp, строка 14 · function

```
void UAnimNextConfig::PostEditChangeProperty(FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление SaveConfig без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает SaveConfig()
```

<a id="sym-336244"></a>

## UAnimNextConfig::GetAllowedAssetClasses

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextConfig.cpp, строка 21 · function

```
TArray<UClass * > UAnimNextConfig::GetAllowedAssetClasses()
```

AST · строки 21–27

```
23 Объявляет — TArray<UClass*> Array;
24 Вызывает Array.Add(UUAFSystem::StaticClass())
25 Вызывает Array.Append(UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses())
26 Возвращает Array
```

<a id="sym-336245"></a>

## UE::UAF::Debug::FAnimNextDebugSceneProxy::FAnimNextDebugSceneProxy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 21 · function

```
UE::UAF::Debug::FAnimNextDebugSceneProxy::FAnimNextDebugSceneProxy(const FPrimitiveSceneProxyDesc & InProxyDesc)
```

AST · строки 21–28

```
22 Инициализирует — : FPrimitiveSceneProxy(InProxyDesc)
24 Записывает в bWillEverBeLit значение false
27 Записывает в bImplementsStreamableAssetGathering значение true
```

<a id="sym-336246"></a>

## UE::UAF::Debug::FAnimNextDebugSceneProxy::GetTypeHash

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 30 · function

```
SIZE_T UE::UAF::Debug::FAnimNextDebugSceneProxy::GetTypeHash() const
```

AST · строки 30–34

```
32 Объявляет — static size_t UniquePointer;
33 Возвращает reinterpret_cast<size_t>(&UniquePointer)
```

<a id="sym-336247"></a>

## UE::UAF::Debug::FAnimNextDebugSceneProxy::GetDynamicMeshElements

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 36 · function

```
void UE::UAF::Debug::FAnimNextDebugSceneProxy::GetDynamicMeshElements(const TArray<const FSceneView * > & Views,const FSceneViewFamily & ViewFamily,uint32 VisibilityMap,FMeshElementCollector & Collector) const
```

AST · строки 36–101

```
38 Цикл — for (int32 ViewIndex = 0; ViewIndex < Views.Num(); ViewIndex++)
40   Если (VisibilityMap & (1 << ViewIndex))
42     Объявляет — const FSceneView* View = Views[ViewIndex];
44     Объявляет — FPrimitiveDrawInterface* PDI = Collector.GetDebugPDI(ViewIndex);
46     Если (bIsEnabled)
48       Цикл — for (int32 InstructionIndex = 0; InstructionIndex < DrawInterface.Num(); InstructionIndex++)
50         Объявляет — const FRigVMDrawInstruction& Instruction = DrawInterface[InstructionIndex];
51         Если (Instruction.Positions.Num() == 0)
53           Переходит к следующей итерации — continue;
56         Выбор ветви — switch (Instruction.PrimitiveType)
58           Ветка ERigVMDrawSettings::Points
60             Перебор — for (const FVector& Point : Instruction.Positions)
62               Вызывает PDI->DrawPoint(Instruction.Transform.TransformPosition(Point), Instruction.Color, Instruction.Thickness, SDPG_World)
64             Выходит из ближайшего цикла или switch — break;
66           Ветка ERigVMDrawSettings::Lines
68             Объявляет — const TArray<FVector>& Points = Instruction.Positions;
69             Вызывает PDI->AddReserveLines(SDPG_World, Points.Num() / 2, false, Instruction.Thickness > SMALL_NUMBER)
70             Цикл — for (int32 PointIndex = 0; PointIndex < Points.Num() - 1; PointIndex += 2)
72               Вызывает PDI->DrawLine(Instruction.Transform.TransformPosition(Points[PointIndex]), Instruction.Transform.TransformPosition(Points[PointIndex + 1]), Instruction.Color, SDPG_World, Instruction.Thickness)
74             Выходит из ближайшего цикла или switch — break;
76           Ветка ERigVMDrawSettings::LineStrip
78             Объявляет — const TArray<FVector>& Points = Instruction.Positions;
79             Вызывает PDI->AddReserveLines(SDPG_World, Points.Num() - 1, false, Instruction.Thickness > SMALL_NUMBER)
80             Цикл — for (int32 PointIndex = 0; PointIndex < Points.Num() - 1; PointIndex++)
82               Вызывает PDI->DrawLine(Instruction.Transform.TransformPosition(Points[PointIndex]), Instruction.Transform.TransformPosition(Points[PointIndex + 1]), Instruction.Color, SDPG_World, Instruction.Thickness)
84             Выходит из ближайшего цикла или switch — break;
86           Ветка ERigVMDrawSettings::DynamicMesh
88             Объявляет — FDynamicMeshBuilder MeshBuilder(PDI->View->GetFeatureLevel());
89             Вызывает MeshBuilder.AddVertices(Instruction.MeshVerts)
90             Вызывает MeshBuilder.AddTriangles(Instruction.MeshIndices)
91             Вызывает MeshBuilder.Draw(PDI, Instruction.Transform.ToMatrixWithScale(), Instruction.MaterialRenderProxy, SDPG_World/*SDPG_Foreground*/)
92             Выходит из ближайшего цикла или switch — break;
94           Ветка default
95             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-336248"></a>

## UE::UAF::Debug::FAnimNextDebugSceneProxy::GetViewRelevance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 103 · function

```
FPrimitiveViewRelevance UE::UAF::Debug::FAnimNextDebugSceneProxy::GetViewRelevance(const FSceneView * View) const
```

AST · строки 103–111

```
105 Объявляет — FPrimitiveViewRelevance ViewRelevance;
106 Записывает в ViewRelevance.bDrawRelevance значение IsShown(View)
107 Записывает в ViewRelevance.bDynamicRelevance значение true
109 Записывает в ViewRelevance.bSeparateTranslucency значение ViewRelevance.bNormalTranslucency = true
110 Возвращает ViewRelevance
```

<a id="sym-336249"></a>

## UE::UAF::Debug::FAnimNextDebugSceneProxy::GetMemoryFootprint

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 113 · function

```
uint32 UE::UAF::Debug::FAnimNextDebugSceneProxy::GetMemoryFootprint(void) const
```

AST · строки 113–116

```
115 Возвращает (sizeof(*this) + FPrimitiveSceneProxy::GetAllocatedSize())
```

<a id="sym-336250"></a>

## UE::UAF::Debug::FDebugDraw::FCustomSceneProxyDesc::FCustomSceneProxyDesc

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 118 · function

```
UE::UAF::Debug::FDebugDraw::FCustomSceneProxyDesc::FCustomSceneProxyDesc(UObject * InOwner)
```

Границы Ctags · строки 118–142

```
120 Вызывает check(InOwner)
121 Вызывает check(InOwner->GetWorld())
123 Записывает в bReceivesDecals значение false
124 Записывает в bVisibleInReflectionCaptures значение false
125 Записывает в bVisibleInRealTimeSkyCaptures значение false
126 Записывает в bVisibleInRayTracing значение false
127 Записывает в bVisibleInReflections значение false
129 Записывает в bCastDynamicShadow значение false
130 Записывает в bCastStaticShadow значение false
131 Записывает в bAffectDynamicIndirectLighting значение false
132 Записывает в bAffectDistanceFieldLighting значение false
133 Записывает в bCastContactShadow значение false
134 Записывает в bSelectable значение false
135 Записывает в bReceiveMobileCSMShadows значение false
136 Записывает в bHiddenInSceneCapture значение true
137 Записывает в bSupportsWorldPositionOffsetVelocity значение false
139 Записывает в World значение InOwner->GetWorld()
140 Записывает в Scene значение World->Scene
141 Записывает в CustomPrimitiveData значение &DummyCustomPrimitiveData
```

<a id="sym-336251"></a>

## UE::UAF::Debug::FDebugDraw::FDebugDraw

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 144 · function

```
UE::UAF::Debug::FDebugDraw::FDebugDraw(UObject * InOwner)
```

AST · строки 144–168

```
145 Инициализирует — : SceneProxyDesc(InOwner) , SceneProxy(new FAnimNextDebugSceneProxy(SceneProxyDesc))
148 Вызывает LLM_SCOPE_BYNAME(TEXT("UAF/Debug"))
150 Вызывает check(IsInGameThread())
152 Записывает в SceneInfoData значение new FPrimitiveSceneInfoData()
153 Записывает в SceneInfoData->SceneProxy значение SceneProxy
154 Записывает в SceneInfoData->OwnerLastRenderTimePtr значение nullptr
155 Записывает в SceneDesc.ProxyDesc значение &SceneProxyDesc
156 Записывает в SceneDesc.PrimitiveSceneData значение SceneInfoData
157 Записывает в SceneDesc.PrimitiveUObject значение InOwner
159 Записывает в SceneDesc.RenderMatrix значение FMatrix::Identity
160 Записывает в SceneDesc.AttachmentRootPosition значение FVector::ZeroVector
161 Записывает в SceneDesc.Bounds значение FBoxSphereBounds(FVector::ZeroVector, FVector::OneVector, 1.f)
162 Записывает в SceneDesc.LocalBounds значение SceneDesc.Bounds
164 Записывает в Scene значение InOwner->GetWorld()->Scene
166 Вызывает Scene->AddPrimitive(&SceneDesc)
167 Записывает в bIsRegistered значение true
```

<a id="sym-336252"></a>

## UE::UAF::Debug::FDebugDraw::RemovePrimitive

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 170 · function

```
void UE::UAF::Debug::FDebugDraw::RemovePrimitive()
```

AST · строки 170–182

```
172 Объявляет — UE::TWriteScopeLock WriteLock(Lock);
174 Вызывает Scene->RemovePrimitive(&SceneDesc)
175 Записывает в bIsRegistered значение false
178 Вызывает ENQUEUE_RENDER_COMMAND(AnimNextDebugDraw)([SceneInfoData = SceneInfoData](FRHICommandList& RHICmdList) { delete SceneInfoData; })
```

<a id="sym-336253"></a>

## UE::UAF::Debug::FDebugDraw::RemovePrimitive::__anon1b31fa080102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 179 · function

```
UE::UAF::Debug::FDebugDraw::RemovePrimitive::__anon1b31fa080102(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 179–181

```
178 Захват лямбды — [SceneInfoData = SceneInfoData]
180 Операция — delete SceneInfoData
```

<a id="sym-336254"></a>

## UE::UAF::Debug::FDebugDraw::Draw

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 184 · function

```
void UE::UAF::Debug::FDebugDraw::Draw()
```

AST · строки 184–207

```
186 Объявляет — UE::TWriteScopeLock WriteLock(Lock);
188 Если (!bIsRegistered)
190   Завершает вызов без значения
194 Вызывает CalcBounds()
197 Вызывает Scene->UpdatePrimitiveTransform(&SceneDesc)
200 Вызывает ENQUEUE_RENDER_COMMAND(AnimNextDebugDraw)([bIsEnabled = bIsEnabled, SceneProxy = SceneProxy, DrawInterface = MoveTemp(DrawInterface)](FRHICommandList& RHICmdList) mutable { SceneProxy->bIsEnabled = bIsEnabled; SceneProxy->DrawInterface = MoveTemp(DrawInterface); })
206 Вызывает DrawInterface.Reset()
```

<a id="sym-336255"></a>

## UE::UAF::Debug::FDebugDraw::Draw::__anon1b31fa080202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 201 · function

```
UE::UAF::Debug::FDebugDraw::Draw::__anon1b31fa080202(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 201–204

```
200 Захват лямбды — [bIsEnabled = bIsEnabled, SceneProxy = SceneProxy, DrawInterface = MoveTemp(DrawInterface)]
202 Записывает в SceneProxy->bIsEnabled значение bIsEnabled
203 Записывает в SceneProxy->DrawInterface значение MoveTemp(DrawInterface)
```

<a id="sym-336256"></a>

## UE::UAF::Debug::FDebugDraw::SetEnabled

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 209 · function

```
void UE::UAF::Debug::FDebugDraw::SetEnabled(bool bInIsEnabled)
```

AST · строки 209–222

```
211 Вызывает check(IsInGameThread())
213 Если (bInIsEnabled != bIsEnabled)
216   Вызывает ENQUEUE_RENDER_COMMAND(AnimNextDebugDraw)([bInIsEnabled, SceneProxy = SceneProxy](FRHICommandList& RHICmdList) { SceneProxy->bIsEnabled = bInIsEnabled; })
221 Записывает в bIsEnabled значение bInIsEnabled
```

<a id="sym-336257"></a>

## UE::UAF::Debug::FDebugDraw::SetEnabled::__anon1b31fa080302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 217 · function

```
UE::UAF::Debug::FDebugDraw::SetEnabled::__anon1b31fa080302(FRHICommandList& RHICmdList)
```

Лямбда AST · строки 217–219

```
216 Захват лямбды — [bInIsEnabled, SceneProxy = SceneProxy]
218 Записывает в SceneProxy->bIsEnabled значение bInIsEnabled
```

<a id="sym-336258"></a>

## UE::UAF::Debug::FDebugDraw::CalcBounds

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextDebugDraw.cpp, строка 224 · function

```
void UE::UAF::Debug::FDebugDraw::CalcBounds()
```

AST · строки 224–249

```
226 Объявляет — FBox Box(ForceInit);
229 Перебор — for (const FRigVMDrawInstruction& Instruction : DrawInterface.Instructions)
231   Объявляет — FTransform Transform = Instruction.Transform /** GetComponentToWorld()*/;
232   Перебор — for (const FVector& Position : Instruction.Positions)
234     Обновляет Box операцией += с Transform.TransformPosition(Position)
238 Если (Box.IsValid)
241   Записывает в SceneDesc.Bounds значение FBoxSphereBounds(Box)
243 Иначе
245   Записывает в SceneDesc.Bounds значение FBoxSphereBounds(FVector::ZeroVector, FVector::OneVector, 1.f)
248 Записывает в SceneDesc.LocalBounds значение SceneDesc.Bounds
```

<a id="sym-336259"></a>

## FAnimNextFunctionReference::FromHeader

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextFunctionReference.cpp, строка 8 · function

```
FAnimNextFunctionReference FAnimNextFunctionReference::FromHeader(const FRigVMGraphFunctionHeader & InHeader,const UObject * InAsset)
```

AST · строки 8–18

```
10 Объявляет — FAnimNextFunctionReference Ref;
11 Записывает в Ref.FunctionGuid значение InHeader.Variant.Guid
12 Ветка препроцессора — #if WITH_EDITORONLY_DATA
14   Записывает в Ref.EventName значение FName(TEXT("__InternalCall_") + InHeader.Name.ToString())
16 Записывает в Ref.Object значение InAsset
17 Возвращает Ref
```

<a id="sym-336260"></a>

## FAnimNextFunctionReference::FromEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextFunctionReference.cpp, строка 21 · function

```
FAnimNextFunctionReference FAnimNextFunctionReference::FromEventName(FName InEventName,const UObject * InAsset)
```

AST · строки 21–27

```
23 Объявляет — FAnimNextFunctionReference Ref;
24 Записывает в Ref.EventName значение InEventName
25 Записывает в Ref.Object значение InAsset
26 Возвращает Ref
```

<a id="sym-336261"></a>

## UE::UAF::FAnimNextModuleImpl::StartupModule

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextModuleImpl.cpp, строка 54 · function

```
void UE::UAF::FAnimNextModuleImpl::StartupModule()
```

AST · строки 54–161

```
56 Вызывает GetMutableDefault<UAnimNextConfig>()->LoadConfig()
58 Ветка препроцессора — #if WITH_ADDITIONAL_CRASH_CONTEXTS
59   Вызывает FCrashReporterHandler::Register()
62 Объявляет — FRigVMRegistry& RigVMRegistry = FRigVMRegistry::Get();
63 Объявляет — static TPair<UClass*, FRigVMRegistry::ERegisterObjectOperation> const AllowedObjectTypes[] = { { UAnimSequence::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UBlendSpace::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UBlendSpace1D::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UScriptStruct::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UBlendProfile::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, // TODO: Remove { UCurveFloat::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UUAFComponent::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UUAFSystem::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UUAFRigVMAsset::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UHierarchyTable::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UUAFBlendMask::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UUAFBlendProfile::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, { UCharacterMovementComponent::StaticClass(), FRigVMRegistry::ERegisterObjectOperation::Class }, };
80 Вызывает RigVMRegistry.RegisterObjectTypes(AllowedObjectTypes)
82 Объявляет — static UScriptStruct* const AllowedStructTypes[] = { FAnimNextScope::StaticStruct(), FAnimNextEntryPoint::StaticStruct(), FUniversalObjectLocator::StaticStruct(), FAnimNextFieldPath::StaticStruct(), FAnimNextSoftFunctionPtr::StaticStruct(), FRigVMGraphFunctionHeader::StaticStruct(), TBaseStructure<FGuid>::Get(), FRigVMVariant::StaticStruct(), FUAFWeakSystemReference::StaticStruct(), FAnimNextGraphLODPose::StaticStruct(), FAnimNextGraphReferencePose::StaticStruct(), FUAFValueBundle::StaticStruct(), FBindableBool::StaticStruct(), FBindableFloat::StaticStruct(), FBindableDouble::StaticStruct(), FBindableInt32::StaticStruct(), FBindableInt64::StaticStruct(), FBindableByte::StaticStruct(), FBindableName::StaticStruct(), FBindableVector::StaticStruct(), FBindableQuat::StaticStruct(), FBindableTransform::StaticStruct(), FBindableEnum::StaticStruct(), FBindableStruct::StaticStruct(), FBindableObject::StaticStruct(), };
111 Вызывает RigVMRegistry.RegisterStructTypes(AllowedStructTypes)
113 Вызывает FSystemReference::Init()
115 Вызывает FDataRegistry::Init()
117 Вызывает FRigVMRuntimeDataRegistry::Init()
119 Вызывает FSystemFactory::Init()
121 Вызывает RegisterAssets()
123 Вызывает FValueRuntimeRegistry::Init()
124 Вызывает RegisterEngineAttributes()
126 Ветка препроцессора — #if UAF_TRACE_ENABLED
127   Вызывает IModularFeatures::Get().RegisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, &GRewindDebuggerUAFRuntime)
130 Объявляет — UE::UniversalObjectLocator::IUniversalObjectLocatorModule& UolModule = FModuleManager::Get().LoadModuleChecked<UE::UniversalObjectLocator::IUniversalObjectLocatorModule>("UniversalObjectLocator");
131 Вызывает FDelayedAutoRegisterHelper(EDelayedRegisterRunPhase::ObjectSystemReady, [&UolModule] { { UE::UniversalObjectLocator::FFragmentTypeParameters FragmentTypeParams("animobjfunc", LOCTEXT("UAFObjectFunctionFragment", "Function")); FragmentTypeParams.PrimaryEditorType = "AnimNextObjectFunction"; FAnimNextObjectFunctionLocatorFragment::FragmentType = UolModule.RegisterFragmentType<FAnimNextObjectFunctionLocatorFragment>(FragmentTypeParams); } { UE::UniversalObjectLocator::FFragmentTypeParameters FragmentTypeParams("animobjprop", LOCTEXT("UAFObjectPropertyFragment", "Property")); FragmentTypeParams.PrimaryEditorType = "AnimNextObjectProperty"; FAnimNextObjectPropertyLocatorFragment::FragmentType = UolModule.RegisterFragmentType<FAnimNextObjectPropertyLocatorFragment>(FragmentTypeParams); } { UE::UniversalObjectLocator::FFragmentTypeParameters FragmentTypeParams("animobjcast", LOCTEXT("UAFCastFragment", "Cast")); FragmentTypeParams.PrimaryEditorType = "AnimNextObjectCast"; FAnimNextObjectCastLocatorFragment::FragmentType = UolModule.RegisterFragmentType<FAnimNextObjectCastLocatorFragment>(FragmentTypeParams); } { UE::UniversalObjectLocator::FFragmentTypeParameters FragmentTypeParams("animcomp", LOCTEXT("UAFComponentFragment", "UAFComponent")); FragmentTypeParams.PrimaryEditorType = "UAFComponent"; FAnimNextComponentLocatorFragment::FragmentType = UolModule.RegisterFragmentType<FAnimNextComponentLocatorFragment>(FragmentTypeParams); } { UE::UniversalObjectLocator::FFragmentTypeParameters FragmentTypeParams("animactor", LOCTEXT("UAFActorFragment", "UAFActor")); FragmentTypeParams.PrimaryEditorType = "AnimNextActor"; FAnimNextActorLocatorFragment::FragmentType = UolModule.RegisterFragmentType<FAnimNextActorLocatorFragment>(FragmentTypeParams); } })
```

<a id="sym-336262"></a>

## UE::UAF::FAnimNextModuleImpl::StartupModule::__anone3b00f2b0102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextModuleImpl.cpp, строка 133 · function

```
UE::UAF::FAnimNextModuleImpl::StartupModule::__anone3b00f2b0102
```

Лямбда AST · строки 133–159

```
132 Захват лямбды — [&UolModule]
135 Объявляет — UE::UniversalObjectLocator::FFragmentTypeParameters FragmentTypeParams("animobjfunc", LOCTEXT("UAFObjectFunctionFragment", "Function"));
136 Записывает в FragmentTypeParams.PrimaryEditorType значение "AnimNextObjectFunction"
137 Записывает в FAnimNextObjectFunctionLocatorFragment::FragmentType значение UolModule.RegisterFragmentType<FAnimNextObjectFunctionLocatorFragment>(FragmentTypeParams)
140 Объявляет — UE::UniversalObjectLocator::FFragmentTypeParameters FragmentTypeParams("animobjprop", LOCTEXT("UAFObjectPropertyFragment", "Property"));
141 Записывает в FragmentTypeParams.PrimaryEditorType значение "AnimNextObjectProperty"
142 Записывает в FAnimNextObjectPropertyLocatorFragment::FragmentType значение UolModule.RegisterFragmentType<FAnimNextObjectPropertyLocatorFragment>(FragmentTypeParams)
145 Объявляет — UE::UniversalObjectLocator::FFragmentTypeParameters FragmentTypeParams("animobjcast", LOCTEXT("UAFCastFragment", "Cast"));
146 Записывает в FragmentTypeParams.PrimaryEditorType значение "AnimNextObjectCast"
147 Записывает в FAnimNextObjectCastLocatorFragment::FragmentType значение UolModule.RegisterFragmentType<FAnimNextObjectCastLocatorFragment>(FragmentTypeParams)
150 Объявляет — UE::UniversalObjectLocator::FFragmentTypeParameters FragmentTypeParams("animcomp", LOCTEXT("UAFComponentFragment", "UAFComponent"));
151 Записывает в FragmentTypeParams.PrimaryEditorType значение "UAFComponent"
152 Записывает в FAnimNextComponentLocatorFragment::FragmentType значение UolModule.RegisterFragmentType<FAnimNextComponentLocatorFragment>(FragmentTypeParams)
155 Объявляет — UE::UniversalObjectLocator::FFragmentTypeParameters FragmentTypeParams("animactor", LOCTEXT("UAFActorFragment", "UAFActor"));
156 Записывает в FragmentTypeParams.PrimaryEditorType значение "AnimNextActor"
157 Записывает в FAnimNextActorLocatorFragment::FragmentType значение UolModule.RegisterFragmentType<FAnimNextActorLocatorFragment>(FragmentTypeParams)
```

<a id="sym-336263"></a>

## UE::UAF::FAnimNextModuleImpl::ShutdownModule

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextModuleImpl.cpp, строка 163 · function

```
void UE::UAF::FAnimNextModuleImpl::ShutdownModule()
```

AST · строки 163–179

```
165 Вызывает UnregisterAssets()
166 Ветка препроцессора — #if UAF_TRACE_ENABLED
167   Вызывает IModularFeatures::Get().UnregisterModularFeature(IRewindDebuggerRuntimeExtension::ModularFeatureName, &GRewindDebuggerUAFRuntime)
170 Вызывает FValueRuntimeRegistry::Destroy()
171 Вызывает FRigVMRuntimeDataRegistry::Destroy()
172 Вызывает FDataRegistry::Destroy()
173 Вызывает FSystemFactory::Destroy()
174 Вызывает FSystemReference::Destroy()
176 Ветка препроцессора — #if WITH_ADDITIONAL_CRASH_CONTEXTS
177   Вызывает FCrashReporterHandler::Unregister()
```

<a id="sym-336264"></a>

## UE::UAF::FAnimNextModuleImpl::RegisterAssets

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextModuleImpl.cpp, строка 181 · function

```
void UE::UAF::FAnimNextModuleImpl::RegisterAssets()
```

AST · строки 181–188

```
183 Записывает в UAFSystemClassPath значение FAssetDataFactory::RegisterAsset<FUAFSystemFactoryAsset_System, UUAFSystem>( [](const UUAFSystem* System) { return FUAFSystemFactoryAsset_System(System); })
```

<a id="sym-336265"></a>

## UE::UAF::FAnimNextModuleImpl::RegisterAssets::__anone3b00f2b0202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextModuleImpl.cpp, строка 185 · function

```
UE::UAF::FAnimNextModuleImpl::RegisterAssets::__anone3b00f2b0202(const UUAFSystem* System)
```

Лямбда AST · строки 185–187

```
184 Захват лямбды — []
186 Возвращает FUAFSystemFactoryAsset_System(System)
```

<a id="sym-336266"></a>

## UE::UAF::FAnimNextModuleImpl::UnregisterAssets

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextModuleImpl.cpp, строка 190 · function

```
void UE::UAF::FAnimNextModuleImpl::UnregisterAssets()
```

Передаёт управление FAssetDataFactory::UnregisterAsset с аргументами UAFSystemClassPath. Сам вызов записан как отдельная инструкция.

AST · строки 190–193

```
192 Вызывает FAssetDataFactory::UnregisterAsset(UAFSystemClassPath)
```

<a id="sym-336267"></a>

## UUAFRigVMAsset::UUAFRigVMAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextRigVMAsset.cpp, строка 28 · function

```
UUAFRigVMAsset::UUAFRigVMAsset(const FObjectInitializer & ObjectInitializer)
```

AST · строки 28–32

```
29 Инициализирует — : Super(ObjectInitializer)
31 Вызывает SetRigVMExtendedExecuteContext(&ExtendedExecuteContext)
```

<a id="sym-336268"></a>

## UUAFRigVMAsset::BeginDestroy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextRigVMAsset.cpp, строка 34 · function

```
void UUAFRigVMAsset::BeginDestroy()
```

AST · строки 34–42

```
36 Вызывает Super::BeginDestroy()
38 Если (VM)
40   Вызывает UE::UAF::FRigVMRuntimeDataRegistry::ReleaseAllVMRuntimeData(VM)
```

<a id="sym-336269"></a>

## UUAFRigVMAsset::Serialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextRigVMAsset.cpp, строка 44 · function

```
void UUAFRigVMAsset::Serialize(FArchive & Ar)
```

AST · строки 44–62

```
46 Вызывает Super::Serialize(Ar)
48 Если (Ar.IsLoading())
50   Ветка препроцессора — #if WITH_EDITORONLY_DATA
51     Если (EditorData)
54       Вызывает EditorData->ConditionalPreload()
58   Вызывает ExtendedExecuteContext.InvalidateCachedMemory()
60   Записывает в VM значение RigVM
```

<a id="sym-336270"></a>

## UUAFRigVMAsset::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextRigVMAsset.cpp, строка 64 · function

```
void UUAFRigVMAsset::PostLoad()
```

AST · строки 64–84

```
66 Вызывает Super::PostLoad()
68 Ветка препроцессора — #if WITH_EDITORONLY_DATA
70   Вызывает EditorData->ConditionalPostLoad()
75 Ветка препроцессора — #if !WITH_EDITOR
76   Если (VM != nullptr)
78     Вызывает VM->ClearExternalVariables(ExtendedExecuteContext)
79     Вызывает VM->SetExternalVariableDefs(GetExternalVariablesImpl(false))
80     Вызывает VM->Initialize(ExtendedExecuteContext)
81     Вызывает InitializeVM(FRigUnit_AnimNextBeginExecution::EventName)
```

<a id="sym-336271"></a>

## UUAFRigVMAsset::GetAssetRegistryTags

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextRigVMAsset.cpp, строка 86 · function

```
void UUAFRigVMAsset::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 86–107

```
88 Вызывает Super::GetAssetRegistryTags(Context)
90 Ветка препроцессора — #if WITH_EDITORONLY_DATA
91   Если (EditorData)
93     Вызывает EditorData->GetAssetRegistryTags(Context)
97 Ветка препроцессора — #if WITH_EDITOR
99   Перебор — for(const UAssetUserData* AssetUserDataItem : *GetAssetUserDataArray())
101     Если (AssetUserDataItem)
103       Вызывает AssetUserDataItem->GetAssetRegistryTags(Context)
```

<a id="sym-336272"></a>

## UUAFRigVMAsset::PreDuplicate

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextRigVMAsset.cpp, строка 109 · function

```
void UUAFRigVMAsset::PreDuplicate(FObjectDuplicationParameters & DupParams)
```

AST · строки 109–119

```
111 Вызывает Super::PreDuplicate(DupParams)
113 Ветка препроцессора — #if WITH_EDITORONLY_DATA
114   Если (EditorData)
116     Вызывает EditorData->PreDuplicate(DupParams)
```

<a id="sym-336273"></a>

## UUAFRigVMAsset::GetExternalVariablesImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextRigVMAsset.cpp, строка 121 · function

```
TArray<FRigVMExternalVariable> UUAFRigVMAsset::GetExternalVariablesImpl(bool bFallbackToBlueprint) const
```

AST · строки 121–161

```
123 Объявляет — TArray<FRigVMExternalVariable> ExternalVariables;
124 Ветка препроцессора — #if WITH_EDITOR
125   Объявляет — UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule& UncookedModule = UE::UAF::UncookedOnly::IAnimNextUncookedOnlyModule::Get();
126   Объявляет — const bool bCompiledVariableDataOutOfDate = UncookedModule.DoesAssetVariablesRequireCompilation(this);
127   Если (bCompiledVariableDataOutOfDate && bFallbackToBlueprint)
129     Вызывает UncookedModule.GetExternalVariablesForAsset(this, ExternalVariables)
131     Возвращает ExternalVariables
135   Вызывает check(!bCompiledVariableDataOutOfDate || !bFallbackToBlueprint)
138 Если (const UPropertyBag* PropertyBag = CombinedPropertyBag.GetPropertyBagStruct())
140   Объявляет — TConstArrayView<FPropertyBagPropertyDesc> VariableDescs = PropertyBag->GetPropertyDescs();
141   Если (VariableDescs.Num() != 0)
143     Объявляет — uint8* Container = const_cast<uint8*>(CombinedPropertyBag.GetValue().GetMemory());
144     Вызывает ExternalVariables.Reserve(ExternalVariables.Num() + VariableDescs.Num())
145     Перебор — for(const FPropertyBagPropertyDesc& Desc : VariableDescs)
147       Объявляет — const FProperty* Property = Desc.CachedProperty;
148       Объявляет — FRigVMExternalVariable ExternalVariable = FRigVMExternalVariable::Make(Desc.ID, Property, Container);
149       Если (!ExternalVariable.IsValid())
151         Вызывает UE_LOGF(LogRigVM, Error, "%ls: Property '%ls' of type '%ls' is not supported.", *GetName(), *Property->GetName(), *Property->GetCPPType())
152         Переходит к следующей итерации — continue;
155       Вызывает ExternalVariables.Add(ExternalVariable)
160 Возвращает ExternalVariables
```

<a id="sym-336274"></a>

## UUAFRigVMAsset::ExecuteParameterlessFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextRigVMAsset.cpp, строка 164 · function

```
bool UUAFRigVMAsset::ExecuteParameterlessFunction(UE::UAF::FFunctionHandle InHandle,FRigVMExtendedExecuteContext & InContext,void * OutReturnValue,int32 ReturnValueSize)
```

AST · строки 164–258

```
166 Вызывает check(InHandle.IsValid())
167 Ветка препроцессора — #if WITH_EDITOR
168   Вызывает check(InHandle.IsValidForVM(VM->GetVMHash()))
171 Объявляет — const FAnimNextRigVMFunctionData& Function = FunctionData[InHandle.FunctionIndex];
176 Если (!ensure(Function.ArgIndices.Num() >= 1))
178   Возвращает false
181 Объявляет — const int32 ReturnVarIndex = Function.ArgIndices.Last();
187 Объявляет — FRigVMExecuteContext& ContextPublicData = InContext.GetPublicData<>();
188 Объявляет — TGuardValue<FRigVMExecuteContext> PublicDataGuard(ContextPublicData, ContextPublicData);
189 Вызывает VM->ExecuteVM(InContext, Function.EventName)
194 Объявляет — const FProperty* ReturnProp = VM->GetExternalVariableDefs()[ReturnVarIndex].GetProperty();
195 Вызывает check(ReturnProp)
196 Объявляет — void* SrcPtr = InContext.ExternalVariableRuntimeData[ReturnVarIndex].Memory;
198 Объявляет — const int32 ReturnPropSize = ReturnProp->GetElementSize();
199 Если (ReturnPropSize == ReturnValueSize)
202   Вызывает ReturnProp->CopyCompleteValue(OutReturnValue, SrcPtr)
204 Иначе
204   Если (const FNumericProperty* NumProp = CastField<FNumericProperty>(ReturnProp))
206     Если (NumProp->IsFloatingPoint())
209       Объявляет — const double Value = NumProp->GetFloatingPointPropertyValue(SrcPtr);
210       Если (ReturnValueSize == sizeof(float))
212         Записывает в *static_cast<float*>(OutReturnValue) значение static_cast<float>(Value)
214       Иначе
214         Если (ReturnValueSize == sizeof(double))
216           Записывает в *static_cast<double*>(OutReturnValue) значение Value
218         Иначе
220           Вызывает UE_LOGF(LogAnimation, Error, "ExecuteParameterlessFunction: Unsupported floating point value size %u calling function %ls", ReturnValueSize, *Function.Name.ToString())
223           Возвращает false
226     Иначе
226       Если (NumProp->IsInteger() && ReturnPropSize <= ReturnValueSize)
230         Вызывает FMemory::Memzero(OutReturnValue, ReturnValueSize)
231         Вызывает FMemory::Memcpy(OutReturnValue, SrcPtr, ReturnPropSize)
233       Иначе
235         Вызывает UE_LOGF(LogAnimation, Error, "ExecuteParameterlessFunction: Unsupported numerical property type %ls calling function %ls", *NumProp->GetCPPType(), *Function.Name.ToString())
238         Возвращает false
241   Иначе
241     Если (ReturnPropSize < ReturnValueSize && (CastField<FEnumProperty>(ReturnProp) || CastField<FByteProperty>(ReturnProp)))
246       Вызывает FMemory::Memzero(OutReturnValue, ReturnValueSize)
247       Вызывает FMemory::Memcpy(OutReturnValue, SrcPtr, ReturnPropSize)
249     Иначе
251       Вызывает UE_LOGF(LogAnimation, Error, "ExecuteParameterlessFunction: return type size mismatch for '%ls' -- expected %d bytes, got %d. Binding may be stale.", *Function.Name.ToString(), ReturnValueSize, ReturnPropSize)
254       Возвращает false
257 Возвращает true
```

<a id="sym-336275"></a>

## UUAFRigVMAsset::CallFunctionHandle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextRigVMAsset.cpp, строка 260 · function

```
void UUAFRigVMAsset::CallFunctionHandle(UE::UAF::FFunctionHandle InHandle,FRigVMExtendedExecuteContext & InContext,FInstancedPropertyBag & InArgs)
```

AST · строки 260–307

```
262 Ветка препроцессора — #if WITH_EDITOR
263   Вызывает check(InHandle.IsValidForVM(VM->GetVMHash()))
266 Объявляет — const FAnimNextRigVMFunctionData& Function = FunctionData[InHandle.FunctionIndex];
267 Объявляет — const int32 NumArgs = Function.ArgIndices.Num();
269 Если (!ensure(InArgs.GetNumPropertiesInBag() == NumArgs))
271   Завершает вызов без значения
274 Объявляет — const UPropertyBag* PropertyBag = InArgs.GetPropertyBagStruct();
275 Если (PropertyBag)
278   Объявляет — void* ContainerPtr = InArgs.GetMutableValue().GetMemory();
279   Объявляет — TConstArrayView<FPropertyBagPropertyDesc> Descs = PropertyBag->GetPropertyDescs();
280   Цикл — for (int32 ArgIndex = 0; ArgIndex < NumArgs; ++ArgIndex)
282     Объявляет — const FPropertyBagPropertyDesc& Desc = Descs[ArgIndex];
283     Объявляет — const int32 ExternalVariableIndex = Function.ArgIndices[ArgIndex];
284     Вызывает check(VM->GetExternalVariableDefs()[ExternalVariableIndex].GetProperty()->GetClass() == Desc.CachedProperty->GetClass())
285     Объявляет — void* DestPtr = InContext.ExternalVariableRuntimeData[ExternalVariableIndex].Memory;
286     Объявляет — void* SrcPtr = Desc.CachedProperty->ContainerPtrToValuePtr<void>(ContainerPtr);
287     Вызывает Desc.CachedProperty->CopyCompleteValue(DestPtr, SrcPtr)
291   Вызывает VM->ExecuteVM(InContext, Function.EventName)
294   Цикл — for (int32 ArgIndex = 0; ArgIndex < NumArgs; ++ArgIndex)
296     Объявляет — const FPropertyBagPropertyDesc& Desc = Descs[ArgIndex];
297     Объявляет — void* DestPtr = Desc.CachedProperty->ContainerPtrToValuePtr<void>(ContainerPtr);
298     Объявляет — void* SrcPtr = InContext.ExternalVariableRuntimeData[Function.ArgIndices[ArgIndex]].Memory;
299     Вызывает Desc.CachedProperty->CopyCompleteValue(DestPtr, SrcPtr)
302 Иначе
305   Вызывает VM->ExecuteVM(InContext, Function.EventName)
```

<a id="sym-336276"></a>

## UUAFRigVMAsset::GetFunctionHandle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextRigVMAsset.cpp, строка 309 · function

```
UE::UAF::FFunctionHandle UUAFRigVMAsset::GetFunctionHandle(const FGuid & InFunctionGuid) const
```

AST · строки 309–333

```
311 Объявляет — using namespace UE::UAF;
313 Если (!InFunctionGuid.IsValid())
315   Возвращает FFunctionHandle()
318 Цикл — for (int32 FunctionIndex = 0; FunctionIndex < FunctionData.Num(); ++FunctionIndex)
320   Объявляет — const FAnimNextRigVMFunctionData& Function = FunctionData[FunctionIndex];
321   Если (Function.FunctionGuid == InFunctionGuid)
323     Объявляет — FFunctionHandle Handle;
324     Записывает в Handle.FunctionIndex значение FunctionIndex
325     Ветка препроцессора — #if WITH_EDITOR
326       Записывает в Handle.VMHash значение VM->GetVMHash()
328     Возвращает Handle
332 Возвращает FFunctionHandle()
```

<a id="sym-336277"></a>

## UUAFRigVMAsset::GetFunctionHandle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextRigVMAsset.cpp, строка 335 · function

```
UE::UAF::FFunctionHandle UUAFRigVMAsset::GetFunctionHandle(FName InEventName) const
```

AST · строки 335–354

```
337 Объявляет — using namespace UE::UAF;
339 Цикл — for (int32 FunctionIndex = 0; FunctionIndex < FunctionData.Num(); ++FunctionIndex)
341   Объявляет — const FAnimNextRigVMFunctionData& Function = FunctionData[FunctionIndex];
342   Если (Function.EventName == InEventName)
344     Объявляет — FFunctionHandle Handle;
345     Записывает в Handle.FunctionIndex значение FunctionIndex
346     Ветка препроцессора — #if WITH_EDITOR
347       Записывает в Handle.VMHash значение VM->GetVMHash()
349     Возвращает Handle
353 Возвращает FFunctionHandle()
```

<a id="sym-336278"></a>

## UUAFRigVMAsset::OnCompileJobStarted

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextRigVMAsset.cpp, строка 358 · function

```
UUAFRigVMAsset::FOnCompileJobEvent & UUAFRigVMAsset::OnCompileJobStarted()
```

Границы Ctags · строки 358–361

```
360 Возвращает UE::UAF::Private::GOnCompileJobStarted
```

<a id="sym-336279"></a>

## UUAFRigVMAsset::OnCompileJobFinished

Plugins/Experimental/UAF/UAF/Source/UAF/Private/AnimNextRigVMAsset.cpp, строка 363 · function

```
UUAFRigVMAsset::FOnCompileJobEvent & UUAFRigVMAsset::OnCompileJobFinished()
```

Границы Ctags · строки 363–366

```
365 Возвращает UE::UAF::Private::GOnCompileJobFinished
```

<a id="sym-336280"></a>

## UE::UAF::Private::ResolveSubPropertyToMem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 24 · function

```
bool UE::UAF::Private::ResolveSubPropertyToMem(const FUAFPropertyBinding & Binding,const FProperty * TargetProp,void * OutMem,FUAFAssetInstance & Instance)
```

AST · строки 24–90

```
30 Объявляет — const FProperty* SourceProp = Binding.SourceVariable.ResolveProperty();
31 Объявляет — const FStructProperty* SourceStructProp = SourceProp ? CastField<FStructProperty>(SourceProp) : nullptr;
32 Если (!SourceStructProp || !SourceStructProp->Struct)
34   Возвращает false
37 Объявляет — const int32 StructSize = SourceStructProp->Struct->GetStructureSize();
38 Объявляет — TArray<uint8, TInlineAllocator<128>> StructBuf;
39 Вызывает StructBuf.SetNumUninitialized(StructSize)
40 Вызывает SourceStructProp->Struct->InitializeStruct(StructBuf.GetData())
42 Объявляет — const FAnimNextParamType StructParamType( EPropertyBagPropertyType::Struct, EPropertyBagContainerType::None, SourceStructProp->Struct);
47 Объявляет — const EPropertyBagResult GetResult = Instance.GetVariable( Binding.SourceVariable, StructParamType, TArrayView<uint8>(StructBuf.GetData(), StructSize));
52 Если (GetResult != EPropertyBagResult::Success)
54   Вызывает SourceStructProp->Struct->DestroyStruct(StructBuf.GetData())
55   Возвращает false
58 Объявляет — TArray<FPropertyBindingPathIndirection, TInlineAllocator<16>> Indirections;
59 Объявляет — const FPropertyBindingDataView DataView(SourceStructProp->Struct, StructBuf.GetData());
61 Если (!Binding.SubPropertyPath.ResolveIndirectionsWithValue(DataView, Indirections) || Indirections.IsEmpty())
63   Вызывает SourceStructProp->Struct->DestroyStruct(StructBuf.GetData())
64   Возвращает false
67 Объявляет — const FPropertyBindingPathIndirection& Leaf = Indirections.Last();
68 Объявляет — const FProperty* LeafProp = Leaf.GetProperty();
69 Если (!LeafProp || !Leaf.GetPropertyAddress())
71   Вызывает SourceStructProp->Struct->DestroyStruct(StructBuf.GetData())
72   Возвращает false
75 Объявляет — const FNumericProperty* NumLeaf = CastField<FNumericProperty>(LeafProp);
76 Объявляет — const FNumericProperty* NumTarget = TargetProp ? CastField<FNumericProperty>(TargetProp) : nullptr;
77 Если (NumLeaf && NumTarget && NumLeaf->IsFloatingPoint() && NumTarget->IsFloatingPoint())
79   Вызывает NumTarget->SetFloatingPointPropertyValue( OutMem, NumLeaf->GetFloatingPointPropertyValue(Leaf.GetPropertyAddress()))
83 Иначе
85   Вызывает LeafProp->CopySingleValue(OutMem, Leaf.GetPropertyAddress())
88 Вызывает SourceStructProp->Struct->DestroyStruct(StructBuf.GetData())
89 Возвращает true
```

<a id="sym-336281"></a>

## UE::UAF::Private::ResolveSubStructPropertyToMem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 92 · function

```
bool UE::UAF::Private::ResolveSubStructPropertyToMem(const FUAFPropertyBinding & Binding,const UScriptStruct * ExpectedStruct,void * OutMem,FUAFAssetInstance & Instance)
```

AST · строки 92–152

```
98 Объявляет — const FProperty* SourceProp = Binding.SourceVariable.ResolveProperty();
99 Объявляет — const FStructProperty* SourceStructProp = SourceProp ? CastField<FStructProperty>(SourceProp) : nullptr;
100 Если (!SourceStructProp || !SourceStructProp->Struct)
102   Возвращает false
105 Объявляет — const int32 StructSize = SourceStructProp->Struct->GetStructureSize();
106 Объявляет — TArray<uint8> StructBuf;
107 Вызывает StructBuf.SetNumUninitialized(StructSize)
108 Вызывает SourceStructProp->Struct->InitializeStruct(StructBuf.GetData())
110 Объявляет — const FAnimNextParamType SourceParamType( EPropertyBagPropertyType::Struct, EPropertyBagContainerType::None, SourceStructProp->Struct);
114 Объявляет — const EPropertyBagResult GetResult = Instance.GetVariable( Binding.SourceVariable, SourceParamType, TArrayView<uint8>(StructBuf.GetData(), StructSize));
118 Если (GetResult != EPropertyBagResult::Success)
120   Вызывает SourceStructProp->Struct->DestroyStruct(StructBuf.GetData())
121   Возвращает false
124 Объявляет — TArray<FPropertyBindingPathIndirection, TInlineAllocator<16>> Indirections;
125 Объявляет — const FPropertyBindingDataView DataView(SourceStructProp->Struct, StructBuf.GetData());
127 Если (!Binding.SubPropertyPath.ResolveIndirectionsWithValue(DataView, Indirections) || Indirections.IsEmpty())
129   Вызывает SourceStructProp->Struct->DestroyStruct(StructBuf.GetData())
130   Возвращает false
133 Объявляет — const FPropertyBindingPathIndirection& Leaf = Indirections.Last();
134 Объявляет — const FStructProperty* LeafStructProp = CastField<FStructProperty>(Leaf.GetProperty());
135 Если (!LeafStructProp || !LeafStructProp->Struct || !Leaf.GetPropertyAddress())
137   Вызывает SourceStructProp->Struct->DestroyStruct(StructBuf.GetData())
138   Возвращает false
141 Если (!ensureMsgf(LeafStructProp->Struct == ExpectedStruct, TEXT("FBindableStruct SubProperty type mismatch: expected %s, leaf is %s"), *ExpectedStruct->GetName(), *LeafStructProp->Struct->GetName()))
145   Вызывает SourceStructProp->Struct->DestroyStruct(StructBuf.GetData())
146   Возвращает false
149 Вызывает LeafStructProp->CopySingleValue(OutMem, Leaf.GetPropertyAddress())
150 Вызывает SourceStructProp->Struct->DestroyStruct(StructBuf.GetData())
151 Возвращает true
```

<a id="sym-336282"></a>

## UE::UAF::Private::ResolveVariableToMem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 154 · function

```
bool UE::UAF::Private::ResolveVariableToMem(const FAnimNextVariableReference & SourceVariable,const FAnimNextParamType & TargetParamType,void * OutMem,int32 OutMemSize,FUAFAssetInstance & Instance)
```

AST · строки 154–166

```
161 Объявляет — const EPropertyBagResult Result = Instance.GetVariable( SourceVariable, TargetParamType, TArrayView<uint8>(static_cast<uint8*>(OutMem), OutMemSize));
165 Возвращает Result == EPropertyBagResult::Success
```

<a id="sym-336283"></a>

## UE::UAF::Private::ResolveFunctionBindingToMem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 172 · function

```
bool UE::UAF::Private::ResolveFunctionBindingToMem(const FUAFPropertyBinding & Binding,void * OutMem,int32 OutMemSize,FUAFAssetInstance & Instance)
```

AST · строки 172–184

```
178 Если (Binding.SourceFunction.IsNone())
180   Возвращает false
183 Возвращает Instance.ExecuteParameterlessFunction(Binding.SourceFunction, OutMem, OutMemSize)
```

<a id="sym-336284"></a>

## UE::UAF::Private::ResolveBindableValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 193 · function

```
T UE::UAF::Private::ResolveBindableValue(const BindableType & Bindable,FUAFAssetInstance * Instance)
```

AST · строки 193–255

```
195 Объявляет — const auto ConstantValue = Bindable.GetConstantValue();
197 Если (!Bindable.HasBinding() || !Instance)
199   Возвращает ConstantValue
201 Объявляет — const FUAFPropertyBinding* Binding = Bindable.GetBinding();
202 Если (!Binding)
204   Возвращает ConstantValue
207 Выбор ветви — switch (Binding->SourceType)
209   Ветка EUAFBindingSourceType::Variable
211     Если (Binding->SourceVariable.IsNone())
213       Возвращает ConstantValue
216     Объявляет — T Out = ConstantValue;
217     Вызывает Instance->GetVariable(Binding->SourceVariable, Out)
218     Возвращает Out
220   Ветка EUAFBindingSourceType::SubProperty
222     Объявляет — const FProperty* TargetProp = nullptr;
223     Если (TIsArithmetic<T>::Value)
225       Объявляет — static const FProperty* CachedProp = BindableType::StaticStruct()->FindPropertyByName(GET_MEMBER_NAME_CHECKED(BindableType, ConstantValue));
226       Записывает в TargetProp значение CachedProp
229     Объявляет — T Out{};
230     Если (!ResolveSubPropertyToMem(*Binding, TargetProp, &Out, *Instance))
232       Возвращает ConstantValue
234     Возвращает Out
236   Ветка EUAFBindingSourceType::Function
238     Если (Binding->SourceFunction.IsNone())
240       Возвращает ConstantValue
243     Объявляет — T Out{};
244     Если (!ResolveFunctionBindingToMem(*Binding, &Out, sizeof(T), *Instance))
246       Возвращает ConstantValue
248     Возвращает Out
250   Ветка default
251     Вызывает checkNoEntry()
254 Возвращает ConstantValue
```

<a id="sym-336285"></a>

## FBindableBool::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 263 · function

```
bool FBindableBool::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 263–266

```
265 Возвращает UE::UAF::Private::ResolveBindableValue<bool>(*this, Instance)
```

<a id="sym-336286"></a>

## FBindableFloat::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 268 · function

```
float FBindableFloat::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 268–271

```
270 Возвращает UE::UAF::Private::ResolveBindableValue<float>(*this, Instance)
```

<a id="sym-336287"></a>

## FBindableDouble::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 273 · function

```
double FBindableDouble::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 273–276

```
275 Возвращает UE::UAF::Private::ResolveBindableValue<double>(*this, Instance)
```

<a id="sym-336288"></a>

## FBindableInt32::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 278 · function

```
int32 FBindableInt32::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 278–281

```
280 Возвращает UE::UAF::Private::ResolveBindableValue<int32>(*this, Instance)
```

<a id="sym-336289"></a>

## FBindableInt64::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 283 · function

```
int64 FBindableInt64::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 283–286

```
285 Возвращает UE::UAF::Private::ResolveBindableValue<int64>(*this, Instance)
```

<a id="sym-336290"></a>

## FBindableByte::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 288 · function

```
uint8 FBindableByte::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 288–291

```
290 Возвращает UE::UAF::Private::ResolveBindableValue<uint8>(*this, Instance)
```

<a id="sym-336291"></a>

## FBindableName::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 293 · function

```
FName FBindableName::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 293–296

```
295 Возвращает UE::UAF::Private::ResolveBindableValue<FName>(*this, Instance)
```

<a id="sym-336292"></a>

## FBindableVector::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 298 · function

```
FVector FBindableVector::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 298–301

```
300 Возвращает UE::UAF::Private::ResolveBindableValue<FVector>(*this, Instance)
```

<a id="sym-336293"></a>

## FBindableQuat::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 303 · function

```
FQuat FBindableQuat::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 303–306

```
305 Возвращает UE::UAF::Private::ResolveBindableValue<FQuat>(*this, Instance)
```

<a id="sym-336294"></a>

## FBindableTransform::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 308 · function

```
FTransform FBindableTransform::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 308–311

```
310 Возвращает UE::UAF::Private::ResolveBindableValue<FTransform>(*this, Instance)
```

<a id="sym-336295"></a>

## FBindableEnum::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 317 · function

```
int32 FBindableEnum::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 317–394

```
319 Если (!Binding.IsValid() || !Instance)
321   Возвращает ConstantValue
323 Объявляет — const FUAFPropertyBinding& ResolvedBinding = *Binding;
325 Выбор ветви — switch (ResolvedBinding.SourceType)
327   Ветка EUAFBindingSourceType::Variable
329     Если (ResolvedBinding.SourceVariable.IsNone())
331       Возвращает ConstantValue
334     Объявляет — const FAnimNextParamType ParamType = GetEnumClass() ? FAnimNextParamType(EPropertyBagPropertyType::Enum, EPropertyBagContainerType::None, GetEnumClass()) : FAnimNextParamType(EPropertyBagPropertyType::Byte);
340     Объявляет — int32 ReadSize = sizeof(int32);
341     Объявляет — const FProperty* SourceProp = ResolvedBinding.SourceVariable.ResolveProperty();
342     Если (const FEnumProperty* EnumProp = SourceProp ? CastField<FEnumProperty>(SourceProp) : nullptr)
344       Если (!ensureMsgf(EnumProp->GetElementSize() <= sizeof(int32), TEXT("FBindableEnum: enum '%s' has underlying size %u which exceeds int32; binding ignored"), *EnumProp->GetName(), static_cast<uint32>(EnumProp->GetElementSize())))
348         Возвращает ConstantValue
350       Записывает в ReadSize значение static_cast<int32>(EnumProp->GetElementSize())
352     Иначе
352       Если (const FByteProperty* ByteProp = SourceProp ? CastField<FByteProperty>(SourceProp) : nullptr)
354         Записывает в ReadSize значение static_cast<int32>(ByteProp->GetElementSize())
359     Объявляет — int32 Out = 0;
360     Вызывает UE::UAF::Private::ResolveVariableToMem(ResolvedBinding.SourceVariable, ParamType, &Out, ReadSize, *Instance)
361     Возвращает Out
363   Ветка EUAFBindingSourceType::SubProperty
365     Если (ResolvedBinding.SourceVariable.IsNone())
367       Возвращает ConstantValue
369     Объявляет — int32 Out = 0;
370     Если (!UE::UAF::Private::ResolveSubPropertyToMem(ResolvedBinding, nullptr, &Out, *Instance))
372       Возвращает ConstantValue
374     Возвращает Out
376   Ветка EUAFBindingSourceType::Function
378     Если (ResolvedBinding.SourceFunction.IsNone())
380       Возвращает ConstantValue
382     Объявляет — int32 Out = 0;
383     Если (!UE::UAF::Private::ResolveFunctionBindingToMem(ResolvedBinding, &Out, sizeof(int32), *Instance))
385       Возвращает ConstantValue
387     Возвращает Out
389   Ветка default
390     Вызывает checkNoEntry()
393 Возвращает ConstantValue
```

<a id="sym-336296"></a>

## FBindableStruct::GetValueToMem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 400 · function

```
void FBindableStruct::GetValueToMem(FUAFAssetInstance * Instance,const UScriptStruct * ExpectedStruct,void * OutMem) const
```

AST · строки 400–493

```
406 Если (!Binding.IsValid() || !Instance)
408   Если (ensureMsgf(!ConstantValue.IsValid() || ConstantValue.GetScriptStruct() == ExpectedStruct, TEXT("FBindableStruct::GetValue type mismatch: expected %s, ConstantValue is %s"), *ExpectedStruct->GetName(), ConstantValue.IsValid() ? *ConstantValue.GetScriptStruct()->GetName() : TEXT("(empty)")))
413     Если (ConstantValue.IsValid())
415       Вызывает ExpectedStruct->CopyScriptStruct(OutMem, ConstantValue.GetMemory())
417     Иначе
419       Вызывает ExpectedStruct->InitializeStruct(OutMem)
422   Завершает вызов без значения
425 Объявляет — const FUAFPropertyBinding& ResolvedBinding = *Binding;
428 Объявляет — auto CopyConstantOrInit = [this, ExpectedStruct, OutMem]() { if (ConstantValue.IsValid()) { ExpectedStruct->CopyScriptStruct(OutMem, ConstantValue.GetMemory()); } else { ExpectedStruct->InitializeStruct(OutMem); } };
440 Выбор ветви — switch (ResolvedBinding.SourceType)
442   Ветка EUAFBindingSourceType::Variable
444     Если (ResolvedBinding.SourceVariable.IsNone())
446       Вызывает CopyConstantOrInit()
447       Завершает вызов без значения
450     Объявляет — const FProperty* SourceProp = ResolvedBinding.SourceVariable.ResolveProperty();
451     Объявляет — const FStructProperty* SourceStructProp = SourceProp ? CastField<FStructProperty>(SourceProp) : nullptr;
452     Если (!SourceStructProp || !SourceStructProp->Struct)
454       Завершает вызов без значения
457     Вызывает ensureMsgf(SourceStructProp->Struct == ExpectedStruct, TEXT("FBindableStruct::GetValue type mismatch: expected %s, source variable is %s"), *ExpectedStruct->GetName(), *SourceStructProp->Struct->GetName())
461     Объявляет — const FAnimNextParamType ParamType( EPropertyBagPropertyType::Struct, EPropertyBagContainerType::None, SourceStructProp->Struct);
465     Вызывает Instance->GetVariable( ResolvedBinding.SourceVariable, ParamType, TArrayView<uint8>(static_cast<uint8*>(OutMem), ExpectedStruct->GetStructureSize()))
468     Завершает вызов без значения
470   Ветка EUAFBindingSourceType::SubProperty
472     Если (ResolvedBinding.SourceVariable.IsNone())
474       Вызывает CopyConstantOrInit()
475       Завершает вызов без значения
477     Вызывает UE::UAF::Private::ResolveSubStructPropertyToMem(ResolvedBinding, ExpectedStruct, OutMem, *Instance)
478     Завершает вызов без значения
480   Ветка EUAFBindingSourceType::Function
482     Если (!ResolvedBinding.SourceFunction.IsNone() && UE::UAF::Private::ResolveFunctionBindingToMem(ResolvedBinding, OutMem, ExpectedStruct->GetStructureSize(), *Instance))
485       Завершает вызов без значения
487     Вызывает CopyConstantOrInit()
488     Завершает вызов без значения
490   Ветка default
491     Вызывает checkNoEntry()
```

<a id="sym-336297"></a>

## FBindableStruct::GetValueToMem::__anon20fc506e0102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 429 · function

```
FBindableStruct::GetValueToMem::__anon20fc506e0102()
```

Лямбда AST · строки 429–438

```
428 Захват лямбды — [this, ExpectedStruct, OutMem]
430 Если (ConstantValue.IsValid())
432   Вызывает ExpectedStruct->CopyScriptStruct(OutMem, ConstantValue.GetMemory())
434 Иначе
436   Вызывает ExpectedStruct->InitializeStruct(OutMem)
```

<a id="sym-336298"></a>

## FBindableObject::GetValue

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 499 · function

```
UObject * FBindableObject::GetValue(FUAFAssetInstance * Instance) const
```

AST · строки 499–557

```
501 Если (!HasBinding() || !Instance)
503   Возвращает ConstantValue
505 Объявляет — const FUAFPropertyBinding* OptBinding = GetBinding();
506 Если (!OptBinding)
508   Возвращает ConstantValue
511 Выбор ветви — switch (OptBinding->SourceType)
513   Ветка EUAFBindingSourceType::Variable
515     Если (OptBinding->SourceVariable.IsNone())
517       Возвращает ConstantValue
519     Объявляет — const UClass* ResolvedClass = ObjectClass ? ObjectClass.Get() : UObject::StaticClass();
520     Объявляет — const FAnimNextParamType ParamType( EPropertyBagPropertyType::Object, EPropertyBagContainerType::None, ResolvedClass);
524     Объявляет — TObjectPtr<UObject> Out = ConstantValue;
525     Вызывает UE::UAF::Private::ResolveVariableToMem( OptBinding->SourceVariable, ParamType, &Out, sizeof(TObjectPtr<UObject>), *Instance)
528     Возвращает Out
530   Ветка EUAFBindingSourceType::SubProperty
532     Если (OptBinding->SourceVariable.IsNone())
534       Возвращает ConstantValue
536     Объявляет — TObjectPtr<UObject> Out = ConstantValue;
537     Вызывает UE::UAF::Private::ResolveSubPropertyToMem( *OptBinding, nullptr, &Out, *Instance)
539     Возвращает Out
541   Ветка EUAFBindingSourceType::Function
543     Если (OptBinding->SourceFunction.IsNone())
545       Возвращает ConstantValue
547     Объявляет — TObjectPtr<UObject> Out = ConstantValue;
548     Вызывает UE::UAF::Private::ResolveFunctionBindingToMem( *OptBinding, &Out, sizeof(TObjectPtr<UObject>), *Instance)
550     Возвращает Out
552   Ветка default
553     Вызывает checkNoEntry()
556 Возвращает ConstantValue
```

<a id="sym-336299"></a>

## FBindableValueBase::Serialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 563 · function

```
bool FBindableValueBase::Serialize(FArchive & Ar)
```

AST · строки 563–582

```
565 Объявляет — bool bHasBinding = Binding.IsValid();
566 Операция — Ar << bHasBinding
568 Если (bHasBinding)
570   Если (Ar.IsLoading())
572     Записывает в Binding значение MakeUnique<FUAFPropertyBinding>()
574   Вызывает FUAFPropertyBinding::StaticStruct()->SerializeItem(Ar, Binding.Get(), nullptr)
576 Иначе
576   Если (Ar.IsLoading())
578     Вызывает Binding.Reset()
581 Возвращает false
```

<a id="sym-336300"></a>

## FBindableValueBase::ExportBindingText

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 605 · function

```
void FBindableValueBase::ExportBindingText(FString & ValueStr,const FUAFPropertyBinding * InBinding,int32 PortFlags)
```

AST · строки 605–626

```
607 Объявляет — FString BindingText;
608 Если (InBinding)
610   Вызывает FUAFPropertyBinding::StaticStruct()->ExportText(BindingText, InBinding, nullptr, nullptr, PortFlags, nullptr, true)
612 Иначе
614   Записывает в BindingText значение TEXT("()")
618 Если (ValueStr.Len() > 0 && ValueStr[ValueStr.Len() - 1] == TCHAR(')'))
621   Объявляет — const bool bHasExistingContent = ValueStr.Len() > 2;
622   Вызывает ValueStr.InsertAt(ValueStr.Len() - 1, FString::Printf(TEXT("%s%s=%s"), bHasExistingContent ? TEXT(",") : TEXT(""), BindingPropertyName, *BindingText))
```

<a id="sym-336301"></a>

## RemoveBindingFromText

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 630 · function

```
FString RemoveBindingFromText(const TCHAR * Buffer)
```

AST · строки 630–700

```
633 Объявляет — int32 StructLen = 0;
634 Если (*Buffer == TCHAR('('))
636   Объявляет — int32 Depth = 0;
637   Цикл с условием — while (Buffer[StructLen])
639     Если (Buffer[StructLen] == TCHAR('('))
641       Операция — Depth++
643     Иначе
643       Если (Buffer[StructLen] == TCHAR(')'))
645         Если (--Depth <= 0)
647           Операция — StructLen++
648           Выходит из ближайшего цикла или switch — break;
651     Операция — StructLen++
654 Иначе
656   Записывает в StructLen значение FCString::Strlen(Buffer)
660 Объявляет — FString Text(StructLen, Buffer);
661 Объявляет — int32 BindingIdx = Text.Find(BindingPropertyName);
662 Если (BindingIdx == INDEX_NONE)
664   Возвращает Text
668 Объявляет — int32 Start = BindingIdx;
669 Если (Start > 0 && Text[Start - 1] == TCHAR(','))
671   Операция — Start--
675 Объявляет — int32 End = BindingIdx + FCString::Strlen(BindingPropertyName);
676 Если (End < Text.Len() && Text[End] == TCHAR('='))
678   Операция — End++
679   Объявляет — int32 Depth = 0;
680   Цикл с условием — while (End < Text.Len())
682     Объявляет — const TCHAR Ch = Text[End];
683     Если (Ch == TCHAR('('))
685       Операция — Depth++
687     Иначе
687       Если (Ch == TCHAR(')'))
689         Если (--Depth <= 0)
691           Операция — End++
692           Выходит из ближайшего цикла или switch — break;
695     Операция — End++
698 Вызывает Text.RemoveAt(Start, End - Start)
699 Возвращает Text
```

<a id="sym-336302"></a>

## AdvancePastStructText

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 703 · function

```
void AdvancePastStructText(const TCHAR * & Buffer)
```

AST · строки 703–722

```
705 Объявляет — int32 Depth = 0;
706 Цикл с условием — while (*Buffer)
708   Если (*Buffer == TCHAR('('))
710     Операция — Depth++
712   Иначе
712     Если (*Buffer == TCHAR(')'))
714       Если (--Depth <= 0)
716         Операция — Buffer++
717         Завершает вызов без значения
720   Операция — Buffer++
```

<a id="sym-336303"></a>

## FBindableValueBase::ImportBindingText

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 724 · function

```
bool FBindableValueBase::ImportBindingText(const TCHAR * & Buffer,TUniquePtr<FUAFPropertyBinding> & OutBinding,int32 PortFlags)
```

AST · строки 724–795

```
730 Объявляет — const TCHAR* SearchEnd = Buffer;
731 Если (*SearchEnd == TCHAR('('))
733   Объявляет — int32 Depth = 0;
734   Цикл с условием — while (*SearchEnd)
736     Если (*SearchEnd == TCHAR('('))
738       Операция — Depth++
740     Иначе
740       Если (*SearchEnd == TCHAR(')'))
742         Если (--Depth <= 0)
744           Операция — SearchEnd++
745           Выходит из ближайшего цикла или switch — break;
748     Операция — SearchEnd++
753 Объявляет — const TCHAR* BindingStart = nullptr;
754 Объявляет — const int32 BindingNameLen = FCString::Strlen(BindingPropertyName);
755 Цикл — for (const TCHAR* Scan = Buffer; Scan + BindingNameLen <= SearchEnd; Scan++)
757   Если (FCString::Strncmp(Scan, BindingPropertyName, BindingNameLen) == 0)
759     Записывает в BindingStart значение Scan
760     Выходит из ближайшего цикла или switch — break;
764 Если (BindingStart)
767   Объявляет — const TCHAR* ValueStart = BindingStart + BindingNameLen;
768   Если (*ValueStart == TCHAR('='))
770     Операция — ValueStart++
773     Если (ValueStart[0] == TCHAR('(') && ValueStart[1] == TCHAR(')'))
775       Вызывает OutBinding.Reset()
777     Иначе
779       Записывает в OutBinding значение MakeUnique<FUAFPropertyBinding>()
780       Вызывает FUAFPropertyBinding::StaticStruct()->ImportText(ValueStart, OutBinding.Get(), nullptr, PortFlags, GLog, TEXT("FUAFPropertyBinding"), /*bAllowNativeOverride=*/false)
790 Иначе
792   Вызывает OutBinding.Reset()
794 Возвращает true
```

<a id="sym-336304"></a>

## FBindableValueBase::ExportTextItem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 797 · function

```
bool FBindableValueBase::ExportTextItem(FString & ValueStr,const FBindableValueBase & DefaultValue,UObject * Parent,int32 PortFlags,UObject * ExportRootScope) const
```

AST · строки 797–816

```
807 Вызывает FBindableValueBase::StaticStruct()->ExportText(ValueStr, this, this, Parent, PortFlags, ExportRootScope, /*bAllowNativeOverride=*/false)
814 Вызывает ExportBindingText(ValueStr, Binding.Get(), PortFlags)
815 Возвращает true
```

<a id="sym-336305"></a>

## FBindableValueBase::ImportTextItem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 818 · function

```
bool FBindableValueBase::ImportTextItem(const TCHAR * & Buffer,int32 PortFlags,UObject * Parent,FOutputDevice * ErrorText)
```

AST · строки 818–833

```
821 Вызывает ImportBindingText(Buffer, Binding, PortFlags)
824 Объявляет — FString CleanText = RemoveBindingFromText(Buffer);
825 Объявляет — const TCHAR* CleanPtr = *CleanText;
826 Объявляет — const TCHAR* Result = FBindableValueBase::StaticStruct()->ImportText(CleanPtr, this, Parent, PortFlags, ErrorText, TEXT("FBindableValueBase"), /*bAllowNativeOverride=*/false);
828 Если (Result)
830   Вызывает AdvancePastStructText(Buffer)
832 Возвращает Result != nullptr
```

<a id="sym-336306"></a>

## IMPLEMENT_BINDABLE_TEXT_SERIALIZATION

Plugins/Experimental/UAF/UAF/Source/UAF/Private/BindableValue/UAFBindableTypes.cpp, строка 863 · function

```
FBindableBool IMPLEMENT_BINDABLE_TEXT_SERIALIZATION(FBindableFloat)
```

Границы Ctags · строки 863–920

```
890 Если (!Other)
892   Возвращает false
896 Если (HasBinding() != Other->HasBinding())
898   Возвращает false
902 Если (HasBinding())
904   Если (!FUAFPropertyBinding::StaticStruct()->CompareScriptStruct(Binding.Get(), Other->Binding.Get(), PortFlags))
906     Возвращает false
911 Цикл — for (TFieldIterator<FProperty> It(ConcreteStruct); It; ++It)
913   Если (!It->Identical_InContainer(this, Other, 0, PortFlags))
915     Возвращает false
919 Возвращает true
```

<a id="sym-336307"></a>

## UUAFComponent::OnRegister

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 26 · function

```
void UUAFComponent::OnRegister()
```

AST · строки 26–48

```
28 Объявляет — using namespace UE::UAF;
30 Вызывает Super::OnRegister()
32 Если (AssetData.IsValid() && AssetData.Get().Validate())
34   Вызывает AllocateSystem()
36   Вызывает SetupInputOutput()
38   Вызывает SetupCharacterMovementDependency()
40   Ветка препроцессора — #if WITH_EDITOR
41     Вызывает SystemReference.RunInitialTickInEditor()
44   Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
45     Вызывает SystemReference.ShowDebugDrawing(bShowDebugDrawing)
```

<a id="sym-336308"></a>

## UUAFComponent::AllocateSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 50 · function

```
void UUAFComponent::AllocateSystem()
```

AST · строки 50–58

```
52 Объявляет — using namespace UE::UAF;
54 Если (AssetData.IsValid() && AssetData.Get().Validate() && !SystemReference.IsValid())
56   Записывает в SystemReference значение FSystemReference(AssetData, this, InitMethod)
```

<a id="sym-336309"></a>

## UUAFComponent::OnUnregister

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 60 · function

```
void UUAFComponent::OnUnregister()
```

AST · строки 60–67

```
62 Вызывает Super::OnUnregister()
64 Вызывает ReleaseCharacterMovementDependency()
66 Вызывает SystemReference.Reset()
```

<a id="sym-336310"></a>

## UUAFComponent::BeginPlay

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 69 · function

```
void UUAFComponent::BeginPlay()
```

AST · строки 69–81

```
71 Вызывает Super::BeginPlay()
73 Объявляет — UWorld* World = GetWorld();
74 Вызывает check(World)
76 Если (InitMethod == EAnimNextModuleInitMethod::InitializeAndRun || (InitMethod == EAnimNextModuleInitMethod::InitializeAndPauseInEditor && World->WorldType != EWorldType::Editor && World->WorldType != EWorldType::EditorPreview))
79   Вызывает Activate()
```

<a id="sym-336311"></a>

## UUAFComponent::EndPlay

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 83 · function

```
void UUAFComponent::EndPlay(const EEndPlayReason::Type EndPlayReason)
```

AST · строки 83–88

```
85 Вызывает Super::EndPlay(EndPlayReason)
87 Вызывает Deactivate()
```

<a id="sym-336312"></a>

## UUAFComponent::Serialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 90 · function

```
void UUAFComponent::Serialize(FArchive & Ar)
```

AST с фрагментами · строки 90–119

```
92 Вызывает Ar.UsingCustomVersion(FFortniteMainBranchObjectVersion::GUID)
94 Вызывает Super::Serialize(Ar)
96 Ветка препроцессора — #if WITH_EDITORONLY_DATA
97   Если (Ar.IsLoading())
99     Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS if (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::UAFProceduralSystems)
102     Если (Module_DEPRECATED != nullptr)
104       Вызывает AssetData.InitializeAs<FUAFSystemFactoryAsset_System>(Module_DEPRECATED)
105       Записывает в Module_DEPRECATED значение nullptr
108     Объявляет — else if (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::UAFAssetData)
110     Если (Asset_DEPRECATED != nullptr)
112       Записывает в AssetData значение UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject<FUAFSystemFactoryAsset>(Asset_DEPRECATED)
113       Записывает в Asset_DEPRECATED значение nullptr
116     Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-336313"></a>

## UUAFComponent::GetInputData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 121 · function

```
UE::UAF::ISystemOutputAdapter::FInputData UUAFComponent::GetInputData() const
```

AST · строки 121–124

```
123 Возвращает UE::UAF::ISystemOutputAdapter::FInputData(CachedSkeletalMeshComponent.Get())
```

<a id="sym-336314"></a>

## UUAFComponent::SignalOutputWritten

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 126 · function

```
void UUAFComponent::SignalOutputWritten(const UE::UAF::FModuleTaskContext & InContext)
```

AST · строки 126–141

```
128 Если (SkeletalMeshComponentOutputMode == EUAFSkeletalMeshComponentOutputMode::WriteToSkeletalMeshComponentPose)
130   Вызывает InContext.AccessComponent<FUAFSystemOutputComponent>([this](FUAFSystemOutputComponent& InOutputPoseComponent) { InOutputPoseComponent.GenerateRenderData(SerialNumber, [this](uint32 InSerialNumber, const FAnimNextGraphLODPose& InPose, const FAnimNextGraphReferencePose& InRefPose) { SerialNumber = InSerialNumber; // TODO: for now, hook the legacy output pose path. this needs a refactor of skel mesh component to work better FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose(CachedSkeletalMeshComponent.Get(), InPose); }); })
```

<a id="sym-336315"></a>

## UUAFComponent::SignalOutputWritten::__anon9b1e9ce80102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 131 · function

```
UUAFComponent::SignalOutputWritten::__anon9b1e9ce80102(FUAFSystemOutputComponent& InOutputPoseComponent)
```

Лямбда AST · строки 131–139

```
130 Захват лямбды — [this]
132 Вызывает InOutputPoseComponent.GenerateRenderData(SerialNumber, [this](uint32 InSerialNumber, const FAnimNextGraphLODPose& InPose, const FAnimNextGraphReferencePose& InRefPose) { SerialNumber = InSerialNumber; // TODO: for now, hook the legacy output pose path. this needs a refactor of skel mesh component to work better FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose(CachedSkeletalMeshComponent.Get(), InPose); })
```

<a id="sym-336316"></a>

## UUAFComponent::SignalOutputWritten::__anon9b1e9ce80102::__anon9b1e9ce80202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 133 · function

```
UUAFComponent::SignalOutputWritten::__anon9b1e9ce80102::__anon9b1e9ce80202(uint32 InSerialNumber, const FAnimNextGraphLODPose& InPose, const FAnimNextGraphReferencePose& InRefPose)
```

Лямбда AST · строки 133–138

```
132 Захват лямбды — [this]
134 Записывает в SerialNumber значение InSerialNumber
137 Вызывает FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose(CachedSkeletalMeshComponent.Get(), InPose)
```

<a id="sym-336317"></a>

## UUAFComponent::BlueprintSetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 143 · function

```
void UUAFComponent::BlueprintSetVariable(FName Name,int32 Value)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 143–146

```
145 Вызывает checkNoEntry()
```

<a id="sym-336318"></a>

## DEFINE_FUNCTION

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 148 · function

```
DEFINE_FUNCTION(UUAFComponent::execBlueprintSetVariable)
```

AST с фрагментами · строки 148–236

```
150 Объявляет — using namespace UE::UAF;
153 Записывает в Stack.MostRecentPropertyAddress значение nullptr
154 Записывает в Stack.MostRecentPropertyContainer значение nullptr
156 Вызывает P_GET_PROPERTY(FNameProperty, Name)
158 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
159 Объявляет — const FProperty* ValueProp = CastField<FProperty>(Stack.MostRecentProperty);
160 Объявляет — const void* ContainerPtr = Stack.MostRecentPropertyContainer;
162 Операция — P_FINISH
164 Если (!ValueProp || !ContainerPtr)
166   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, NSLOCTEXT("UAFComponent", "UAFComponent_SetVariableError", "Failed to resolve the Value for Set Variable") );
171   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
172   Завершает вызов без значения
175 Если (Name == NAME_None)
177   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, NSLOCTEXT("UAFComponent", "UAFComponent_SetVariableInvalidNameWarning", "Invalid variable name supplied to Set Variable") );
182   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
183   Завершает вызов без значения
186 Объявляет — EPropertyBagResult Result = EPropertyBagResult::Success;
188 Операция — P_NATIVE_BEGIN
191 Объявляет — FAnimNextParamType Type = FAnimNextParamType::FromProperty(ValueProp);
192 Объявляет — const uint8* ValuePtr = ValueProp->ContainerPtrToValuePtr<uint8>(ContainerPtr);
193 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Result = P_THIS->SetVariableInternal(FAnimNextVariableReference(Name), Type, TConstArrayView<uint8>(ValuePtr, ValueProp->GetElementSize()));
195 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS } P_NATIVE_END;
200 Выбор ветви — switch (Result)
202   Ветка EPropertyBagResult::Success
203     Выходит из ближайшего цикла или switch — break;
204   Ветка EPropertyBagResult::TypeMismatch
206     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format(NSLOCTEXT("UAFComponent", "UAFComponent_SetVariableTypeMismatch", "Incompatible type supplied for variable '{0}'"), FText::FromName(Name)) );
211     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
212     Выходит из ближайшего цикла или switch — break;
214   Ветка EPropertyBagResult::PropertyNotFound
216     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format(NSLOCTEXT("UAFComponent", "UAFComponent_SetVariableNotFoundWarning", "Unknown variable name '{0}' supplied to Set Variable"), FText::FromName(Name)) );
221     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
222     Выходит из ближайшего цикла или switch — break;
224   Ветка EPropertyBagResult::OutOfBounds
225   Ветка EPropertyBagResult::DuplicatedValue
227     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format(NSLOCTEXT("UAFComponent", "UAFComponent_SetVariableUnknownWarning", "Unexpected internal error when calling Set Variable for '{0}'"), FText::FromName(Name)) );
232     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
233     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-336319"></a>

## UUAFComponent::BlueprintSetVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 238 · function

```
void UUAFComponent::BlueprintSetVariableReference(const FAnimNextVariableReference & Variable,const int32 & Value)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 238–241

```
240 Вызывает checkNoEntry()
```

<a id="sym-336320"></a>

## UUAFComponent::BlueprintGetVariableReference

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 243 · function

```
void UUAFComponent::BlueprintGetVariableReference(const FAnimNextVariableReference & Variable,int32 & Value)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 243–246

```
245 Вызывает checkNoEntry()
```

<a id="sym-336321"></a>

## DEFINE_FUNCTION

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 248 · function

```
DEFINE_FUNCTION(UUAFComponent::execBlueprintSetVariableReference)
```

AST · строки 248–342

```
250 Объявляет — using namespace UE::UAF;
252 Вызывает P_GET_STRUCT_REF(FAnimNextVariableReference, Variable)
254 Объявляет — const FProperty* VariableProperty = Variable.ResolveProperty();
255 Если (VariableProperty == nullptr)
257   Операция — P_FINISH
259   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, FText::Format(NSLOCTEXT("UAFComponent", "UAFComponent_SetVariablePropertyError", "Failed to resolve the property {0} of variable reference"), FText::FromName(Variable.GetName())) );
264   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
265   Завершает вызов без значения
268 Если (Variable.GetName() == NAME_None || Variable.GetObject() == nullptr)
270   Операция — P_FINISH
272   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, NSLOCTEXT("UAFComponent", "UAFComponent_SetVariableInvalidWarning", "Invalid variable supplied to Set Variable") );
277   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
278   Завершает вызов без значения
282 Записывает в Stack.MostRecentPropertyAddress значение nullptr
283 Записывает в Stack.MostRecentPropertyContainer значение nullptr
285 Объявляет — EPropertyBagResult Result = EPropertyBagResult::Success;
287 Объявляет — uint8* TempStorage = (uint8*)FMemory_Alloca_Aligned(VariableProperty->GetElementSize(), VariableProperty->GetMinAlignment());
288 Вызывает VariableProperty->InitializeValue(TempStorage)
290 Вызывает Stack.StepCompiledIn(TempStorage, VariableProperty->GetClass())
292 Операция — P_FINISH
294 Операция — P_NATIVE_BEGIN
297 Объявляет — FAnimNextParamType Type = FAnimNextParamType::FromProperty(VariableProperty);
298 Записывает в Result значение P_THIS->SetVariableInternal(Variable, Type, TConstArrayView<uint8>(TempStorage, VariableProperty->GetElementSize()))
301 Операция — P_NATIVE_END
303 Вызывает VariableProperty->DestroyValue(TempStorage)
306 Выбор ветви — switch (Result)
308   Ветка EPropertyBagResult::Success
309     Выходит из ближайшего цикла или switch — break;
310   Ветка EPropertyBagResult::TypeMismatch
312     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format(NSLOCTEXT("UAFComponent", "UAFComponent_SetVariableTypeMismatch", "Incompatible type supplied for variable '{0}'"), FText::FromName(Variable.GetName())) );
317     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
318     Выходит из ближайшего цикла или switch — break;
320   Ветка EPropertyBagResult::PropertyNotFound
322     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format(NSLOCTEXT("UAFComponent", "UAFComponent_SetVariableNotFoundWarning", "Unknown variable name '{0}' supplied to Set Variable"), FText::FromName(Variable.GetName())) );
327     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
328     Выходит из ближайшего цикла или switch — break;
330   Ветка EPropertyBagResult::OutOfBounds
331   Ветка EPropertyBagResult::DuplicatedValue
333     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format(NSLOCTEXT("UAFComponent", "UAFComponent_SetVariableUnknownWarning", "Unexpected internal error when calling Set Variable for '{0}'"), FText::FromName(Variable.GetName())) );
338     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
339     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-336322"></a>

## DEFINE_FUNCTION

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 344 · function

```
DEFINE_FUNCTION(UUAFComponent::execBlueprintGetVariableReference)
```

AST · строки 344–461

```
346 Объявляет — using namespace UE::UAF;
348 Вызывает P_GET_STRUCT_REF(FAnimNextVariableReference, Variable)
350 Объявляет — const FProperty* VariableProperty = Variable.ResolveProperty();
351 Если (VariableProperty == nullptr)
353   Операция — P_FINISH
355   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, FText::Format(NSLOCTEXT("UAFComponent", "UAFComponent_GetVariablePropertyError", "Failed to resolve the property {0} of variable reference"), FText::FromName(Variable.GetName())) );
360   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
361   Завершает вызов без значения
364 Если (Variable.GetName() == NAME_None || Variable.GetObject() == nullptr)
366   Операция — P_FINISH
368   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, NSLOCTEXT("UAFComponent", "UAFComponent_GetVariableInvalidWarning", "Invalid variable supplied to Get Variable") );
373   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
374   Завершает вызов без значения
378 Записывает в Stack.MostRecentPropertyAddress значение nullptr
379 Записывает в Stack.MostRecentPropertyContainer значение nullptr
380 Вызывает Stack.StepCompiledIn<FProperty>(nullptr)
382 Объявляет — const FProperty* TargetProperty = Stack.MostRecentProperty;
383 Объявляет — void* TargetPtr = Stack.MostRecentPropertyAddress;
385 Операция — P_FINISH
387 Если (!TargetProperty || !TargetPtr)
389   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, NSLOCTEXT("UAFComponent", "UAFComponent_GetVariableInvalidValueWarning", "Failed to resolve the value for Get Variable") );
394   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
395   Завершает вызов без значения
398 Если (!TargetProperty->SameType(VariableProperty))
400   Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::AbortExecution, NSLOCTEXT("UAFComponent", "UAFComponent_GetVariablePropertyTypeMismatchWarning", "Pin property type does not match variable property type") );
405   Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
406   Завершает вызов без значения
409 Объявляет — EPropertyBagResult Result = EPropertyBagResult::Success;
411 Операция — P_NATIVE_BEGIN
413 Объявляет — FAnimNextParamType Type = FAnimNextParamType::FromProperty(VariableProperty);
415 Записывает в Result значение P_THIS->ReadVariableInternal(Variable, Type, [TargetProperty, TargetPtr](TConstArrayView<uint8> VariableValue) { check(TargetProperty->GetElementSize() == VariableValue.Num()); TargetProperty->CopyCompleteValue(TargetPtr, VariableValue.GetData()); })
421 Операция — P_NATIVE_END
423 Выбор ветви — switch (Result)
425   Ветка EPropertyBagResult::Success
427     Выходит из ближайшего цикла или switch — break;
429   Ветка EPropertyBagResult::TypeMismatch
431     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format(NSLOCTEXT("UAFComponent", "UAFComponent_GetVariableTypeMismatch", "Incompatible type supplied for variable '{0}'"), FText::FromName(Variable.GetName())) );
436     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
437     Выходит из ближайшего цикла или switch — break;
439   Ветка EPropertyBagResult::PropertyNotFound
441     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format(NSLOCTEXT("UAFComponent", "UAFComponent_GetVariableNotFoundWarning", "Unknown variable name '{0}' supplied to Get Variable"), FText::FromName(Variable.GetName())) );
446     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
447     Выходит из ближайшего цикла или switch — break;
449   Ветка EPropertyBagResult::OutOfBounds
450   Ветка EPropertyBagResult::DuplicatedValue
452     Объявляет — FBlueprintExceptionInfo ExceptionInfo( EBlueprintExceptionType::NonFatalError, FText::Format(NSLOCTEXT("UAFComponent", "UAFComponent_GetVariableUnknownWarning", "Unexpected internal error when calling Get Variable for '{0}'"), FText::FromName(Variable.GetName())) );
457     Вызывает FBlueprintCoreDelegates::ThrowScriptException(P_THIS, Stack, ExceptionInfo)
458     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-336323"></a>

## DEFINE_FUNCTION::__anon9b1e9ce80302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 416 · function

```
DEFINE_FUNCTION::__anon9b1e9ce80302(TConstArrayView<uint8> VariableValue)
```

Лямбда AST · строки 416–419

```
415 Захват лямбды — [TargetProperty, TargetPtr]
417 Вызывает check(TargetProperty->GetElementSize() == VariableValue.Num())
418 Вызывает TargetProperty->CopyCompleteValue(TargetPtr, VariableValue.GetData())
```

<a id="sym-336324"></a>

## UUAFComponent::SetVariableInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 463 · function

```
EPropertyBagResult UUAFComponent::SetVariableInternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InNewValue)
```

Возвращает результат SystemReference.SetVariable с аргументами InVariable, InType, InNewValue. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 463–466

```
465 Возвращает SystemReference.SetVariable(InVariable, InType, InNewValue)
```

<a id="sym-336325"></a>

## UUAFComponent::GetVariableInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 468 · function

```
EPropertyBagResult UUAFComponent::GetVariableInternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TArrayView<uint8> OutNewValue)
```

AST · строки 468–480

```
470 Объявляет — const FProperty* Property = InVariable.ResolveProperty();
471 Если (Property)
473   Возвращает SystemReference.ReadVariable(InVariable, InType, [&](TConstArrayView<uint8> VariableValue) { check(OutNewValue.Num() == VariableValue.Num()); Property->CopyCompleteValue(OutNewValue.GetData(), VariableValue.GetData()); })
479 Возвращает EPropertyBagResult::PropertyNotFound
```

<a id="sym-336326"></a>

## UUAFComponent::GetVariableInternal::__anon9b1e9ce80402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 474 · function

```
UUAFComponent::GetVariableInternal::__anon9b1e9ce80402(TConstArrayView<uint8> VariableValue)
```

Лямбда AST · строки 474–477

```
473 Захват лямбды — [&]
475 Вызывает check(OutNewValue.Num() == VariableValue.Num())
476 Вызывает Property->CopyCompleteValue(OutNewValue.GetData(), VariableValue.GetData())
```

<a id="sym-336327"></a>

## UUAFComponent::WriteVariableInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 482 · function

```
EPropertyBagResult UUAFComponent::WriteVariableInternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TArrayView<uint8>)> InFunction)
```

Возвращает результат SystemReference.WriteVariable с аргументами InVariable, InType, InFunction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 482–485

```
484 Возвращает SystemReference.WriteVariable(InVariable, InType, InFunction)
```

<a id="sym-336328"></a>

## UUAFComponent::ReadVariableInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 487 · function

```
EPropertyBagResult UUAFComponent::ReadVariableInternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TConstArrayView<uint8>)> InFunction)
```

Возвращает результат SystemReference.ReadVariable с аргументами InVariable, InType, InFunction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 487–490

```
489 Возвращает SystemReference.ReadVariable(InVariable, InType, InFunction)
```

<a id="sym-336329"></a>

## UUAFComponent::Activate

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 492 · function

```
void UUAFComponent::Activate(bool bReset)
```

AST · строки 492–500

```
494 Если (bReset || ShouldActivate())
496   Вызывает SystemReference.SetEnabled(true)
497   Вызывает SetActiveFlag(true)
498   Вызывает OnComponentActivated.Broadcast(this, bReset)
```

<a id="sym-336330"></a>

## UUAFComponent::Deactivate

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 502 · function

```
void UUAFComponent::Deactivate()
```

AST · строки 502–510

```
504 Если (!ShouldActivate())
506   Вызывает SystemReference.SetEnabled(false)
507   Вызывает SetActiveFlag(false)
508   Вызывает OnComponentDeactivated.Broadcast(this)
```

<a id="sym-336331"></a>

## UUAFComponent::ShowDebugDrawing

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 512 · function

```
void UUAFComponent::ShowDebugDrawing(bool bInShowDebugDrawing)
```

AST · строки 512–518

```
514 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
515   Записывает в bShowDebugDrawing значение bInShowDebugDrawing
516   Вызывает SystemReference.ShowDebugDrawing(bInShowDebugDrawing)
```

<a id="sym-336332"></a>

## UUAFComponent::QueueTask

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 520 · function

```
void UUAFComponent::QueueTask(FName InModuleEventName,TUniqueFunction<void (const UE::UAF::FModuleTaskContext &)> && InTaskFunction,UE::UAF::ETaskRunLocation InLocation)
```

AST · строки 520–525

```
522 Объявляет — using namespace UE::UAF;
524 Вызывает SystemReference.QueueTask(InModuleEventName, MoveTemp(InTaskFunction), InLocation)
```

<a id="sym-336333"></a>

## UUAFComponent::QueueInputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 527 · function

```
void UUAFComponent::QueueInputTraitEvent(FAnimNextTraitEventPtr Event)
```

AST · строки 527–532

```
529 Объявляет — using namespace UE::UAF;
531 Вызывает SystemReference.QueueInputTraitEvent(Event)
```

<a id="sym-336334"></a>

## UUAFComponent::FindTickFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 534 · function

```
const FTickFunction * UUAFComponent::FindTickFunction(FName InEventName) const
```

Возвращает результат SystemReference.FindTickFunction с аргументами InEventName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 534–537

```
536 Возвращает SystemReference.FindTickFunction(InEventName)
```

<a id="sym-336335"></a>

## UUAFComponent::AddPrerequisite

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 539 · function

```
void UUAFComponent::AddPrerequisite(UObject * InObject,FTickFunction & InTickFunction,FName InEventName)
```

Передаёт управление SystemReference.AddDependency с аргументами InObject, InTickFunction, InEventName, UE::UAF::ESystemDependency::Prerequisite. Сам вызов записан как отдельная инструкция.

AST · строки 539–542

```
541 Вызывает SystemReference.AddDependency(InObject, InTickFunction, InEventName, UE::UAF::ESystemDependency::Prerequisite)
```

<a id="sym-336336"></a>

## UUAFComponent::AddComponentPrerequisite

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 544 · function

```
void UUAFComponent::AddComponentPrerequisite(UActorComponent * InComponent,FName InEventName)
```

AST · строки 544–550

```
546 Если (InComponent)
548   Вызывает AddPrerequisite(InComponent, InComponent->PrimaryComponentTick, InEventName)
```

<a id="sym-336337"></a>

## UUAFComponent::AddSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 552 · function

```
void UUAFComponent::AddSubsequent(UObject * InObject,FTickFunction & InTickFunction,FName InEventName)
```

Передаёт управление SystemReference.AddDependency с аргументами InObject, InTickFunction, InEventName, UE::UAF::ESystemDependency::Subsequent. Сам вызов записан как отдельная инструкция.

AST · строки 552–555

```
554 Вызывает SystemReference.AddDependency(InObject, InTickFunction, InEventName, UE::UAF::ESystemDependency::Subsequent)
```

<a id="sym-336338"></a>

## UUAFComponent::AddComponentSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 557 · function

```
void UUAFComponent::AddComponentSubsequent(UActorComponent * InComponent,FName InEventName)
```

AST · строки 557–563

```
559 Если (InComponent)
561   Вызывает AddSubsequent(InComponent, InComponent->PrimaryComponentTick, InEventName)
```

<a id="sym-336339"></a>

## UUAFComponent::RemovePrerequisite

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 565 · function

```
void UUAFComponent::RemovePrerequisite(UObject * InObject,FTickFunction & InTickFunction,FName InEventName)
```

Передаёт управление SystemReference.RemoveDependency с аргументами InObject, InTickFunction, InEventName, UE::UAF::ESystemDependency::Prerequisite. Сам вызов записан как отдельная инструкция.

AST · строки 565–568

```
567 Вызывает SystemReference.RemoveDependency(InObject, InTickFunction, InEventName, UE::UAF::ESystemDependency::Prerequisite)
```

<a id="sym-336340"></a>

## UUAFComponent::RemoveComponentPrerequisite

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 570 · function

```
void UUAFComponent::RemoveComponentPrerequisite(UActorComponent * InComponent,FName InEventName)
```

AST · строки 570–576

```
572 Если (InComponent)
574   Вызывает RemovePrerequisite(InComponent, InComponent->PrimaryComponentTick, InEventName)
```

<a id="sym-336341"></a>

## UUAFComponent::RemoveSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 578 · function

```
void UUAFComponent::RemoveSubsequent(UObject * InObject,FTickFunction & InTickFunction,FName InEventName)
```

Передаёт управление SystemReference.RemoveDependency с аргументами InObject, InTickFunction, InEventName, UE::UAF::ESystemDependency::Subsequent. Сам вызов записан как отдельная инструкция.

AST · строки 578–581

```
580 Вызывает SystemReference.RemoveDependency(InObject, InTickFunction, InEventName, UE::UAF::ESystemDependency::Subsequent)
```

<a id="sym-336342"></a>

## UUAFComponent::RemoveComponentSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 583 · function

```
void UUAFComponent::RemoveComponentSubsequent(UActorComponent * InComponent,FName InEventName)
```

AST · строки 583–589

```
585 Если (InComponent)
587   Вызывает RemoveSubsequent(InComponent, InComponent->PrimaryComponentTick, InEventName)
```

<a id="sym-336343"></a>

## UUAFComponent::AddModuleEventPrerequisite

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 591 · function

```
void UUAFComponent::AddModuleEventPrerequisite(FName InEventName,UUAFComponent * OtherAnimNextComponent,FName OtherEventName)
```

AST · строки 591–605

```
593 Если (!OtherAnimNextComponent)
595   Вызывает UE_LOGF(LogAnimation, Warning, "UAFComponent::AddModuleEventPrerequisite called with null OtherAnimNextComponent")
597 Иначе
597   Если (OtherAnimNextComponent == this)
599     Вызывает UE_LOGF(LogAnimation, Warning, "UAFComponent::AddModuleEventPrerequisite called using the same component")
601   Иначе
603     Вызывает SystemReference.AddSystemEventDependency(InEventName, OtherAnimNextComponent->GetSystemReference(), OtherEventName, UE::UAF::ESystemDependency::Prerequisite)
```

<a id="sym-336344"></a>

## UUAFComponent::AddModuleEventSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 607 · function

```
void UUAFComponent::AddModuleEventSubsequent(FName InEventName,UUAFComponent * OtherAnimNextComponent,FName OtherEventName)
```

AST · строки 607–621

```
609 Если (!OtherAnimNextComponent)
611   Вызывает UE_LOGF(LogAnimation, Warning, "UAFComponent::AddModuleEventSubsequent called with null OtherAnimNextComponent")
613 Иначе
613   Если (OtherAnimNextComponent == this)
615     Вызывает UE_LOGF(LogAnimation, Warning, "UAFComponent::AddModuleEventSubsequent called using the same component")
617   Иначе
619     Вызывает SystemReference.AddSystemEventDependency(InEventName, OtherAnimNextComponent->GetSystemReference(), OtherEventName, UE::UAF::ESystemDependency::Subsequent)
```

<a id="sym-336345"></a>

## UUAFComponent::RemoveModuleEventPrerequisite

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 623 · function

```
void UUAFComponent::RemoveModuleEventPrerequisite(FName InEventName,UUAFComponent * OtherAnimNextComponent,FName OtherEventName)
```

AST · строки 623–637

```
625 Если (!OtherAnimNextComponent)
627   Вызывает UE_LOGF(LogAnimation, Warning, "UAFComponent::RemoveModuleEventPrerequisite called with null OtherAnimNextComponent")
629 Иначе
629   Если (OtherAnimNextComponent == this)
631     Вызывает UE_LOGF(LogAnimation, Warning, "UAFComponent::RemoveModuleEventPrerequisite called using the same component")
633   Иначе
635     Вызывает SystemReference.RemoveSystemEventDependency(InEventName, OtherAnimNextComponent->GetSystemReference(), OtherEventName, UE::UAF::ESystemDependency::Prerequisite)
```

<a id="sym-336346"></a>

## UUAFComponent::RemoveModuleEventSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 639 · function

```
void UUAFComponent::RemoveModuleEventSubsequent(FName InEventName,UUAFComponent * OtherAnimNextComponent,FName OtherEventName)
```

AST · строки 639–653

```
641 Если (!OtherAnimNextComponent)
643   Вызывает UE_LOGF(LogAnimation, Warning, "UAFComponent::RemoveModuleEventSubsequent called with null OtherAnimNextComponent")
645 Иначе
645   Если (OtherAnimNextComponent == this)
647     Вызывает UE_LOGF(LogAnimation, Warning, "UAFComponent::RemoveModuleEventSubsequent called using the same component")
649   Иначе
651     Вызывает SystemReference.RemoveSystemEventDependency(InEventName, OtherAnimNextComponent->GetSystemReference(), OtherEventName, UE::UAF::ESystemDependency::Subsequent)
```

<a id="sym-336347"></a>

## UUAFComponent::GetSystemReference

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 655 · function

```
FUAFWeakSystemReference UUAFComponent::GetSystemReference() const
```

Возвращает результат FUAFWeakSystemReference с аргументами SystemReference. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 655–658

```
657 Возвращает FUAFWeakSystemReference(SystemReference)
```

<a id="sym-336348"></a>

## UUAFComponent::SetAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 660 · function

```
void UUAFComponent::SetAsset(TInstancedStruct<FUAFSystemFactoryAsset> && InAssetData)
```

AST · строки 660–666

```
662 Если (ensure(!IsRegistered()))
664   Вызывает SetAssetInternal(MoveTemp(InAssetData))
```

<a id="sym-336349"></a>

## UUAFComponent::BlueprintSetInputBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 683 · function

```
void UUAFComponent::BlueprintSetInputBinding(const FAnimNextVariableReference & InVariable,UActorComponent * InComponent)
```

AST · строки 683–818

```
685 Объявляет — using namespace UE::UAF::Private;
687 Вызывает check(IsInGameThread())
688 Объявляет — AActor* Owner = GetOwner();
689 Вызывает check(Owner)
691 Если (InVariable.IsValid())
693   Если (SystemReference.IsValid())
696     Объявляет — FUAFValueBundle ExistingBundleValue;
697     Вызывает SystemReference.ReadVariable(InVariable, FAnimNextParamType::GetType<FUAFValueBundle>(), [&](TConstArrayView<uint8> VariableValue) { check(sizeof(ExistingBundleValue) == VariableValue.Num()); FUAFValueBundle::StaticStruct()->CopyScriptStruct(&ExistingBundleValue, VariableValue.GetData()); })
704     Объявляет — TWeakObjectPtr<UActorComponent>* PreviouslyBoundActorComponentPtr = InputToComponentMappings.Find(InVariable);
705     Если (PreviouslyBoundActorComponentPtr)
708       Объявляет — const TWeakObjectPtr<UActorComponent> PreviouslyBoundActorComponent = *PreviouslyBoundActorComponentPtr;
711       Если (InComponent)
713         Записывает в *PreviouslyBoundActorComponentPtr значение InComponent
715       Иначе
717         Вызывает InputToComponentMappings.Remove(InVariable)
720       Объявляет — TArray<TWeakObjectPtr<UActorComponent>> ValueArray;
721       Вызывает InputToComponentMappings.GenerateValueArray(ValueArray)
723       Если (!ValueArray.Contains(PreviouslyBoundActorComponent))
726         Если (UActorComponent* Component = PreviouslyBoundActorComponent.Get())
728           Если (UUAFComponent* UAFComponent = Cast<UUAFComponent>(Component))
730             Объявляет — const UE::UAF::FSystemReference& OtherSystemRef = UAFComponent->SystemReference;
731             Вызывает RemoveModuleEventPrerequisite(SystemReference.GetFirstUserEventName(), UAFComponent, OtherSystemRef.GetLastUserEventName())
733           Иначе
733             Если (USkeletalMeshComponent* SkelMeshComponent = Cast<USkeletalMeshComponent>(Component))
735               Вызывает RemoveComponentPrerequisite(SkelMeshComponent, SystemReference.GetFirstUserEventName())
741     Если (UUAFComponent* UAFComponent = Cast<UUAFComponent>(InComponent))
743       Объявляет — const FSystemInputBinding SystemInputBinding = { .Variable = InVariable, .Component = UAFComponent };
745       Вызывает InputToComponentMappings.Add(InVariable, UAFComponent)
748       Вызывает SystemInputBinding.Component->AllocateSystem()
750       Объявляет — UE::UAF::FSystemReference& InputSystem = SystemInputBinding.Component->SystemReference;
751       Вызывает SystemReference.AddSystemEventDependency(SystemReference.GetFirstUserEventName(), FUAFWeakSystemReference(InputSystem), InputSystem.GetLastUserEventName(), UE::UAF::ESystemDependency::Prerequisite)
754       Вызывает SystemReference.QueueTask(SystemReference.GetLastUserEventName(), [WeakThis = TWeakObjectPtr<UUAFComponent>(this), SystemInputBinding](const UE::UAF::FModuleTaskContext& InContext) { if (UUAFComponent* This = WeakThis.Get()) { if (UUAFComponent* Component = SystemInputBinding.Component.Get()) { if (!InContext.AccessVariable<FUAFValueBundle>(SystemInputBinding.Variable, [Component](FUAFValueBundle& InValueBundle) { InValueBundle.SetAs<UE::UAF::FVirtualValueBundle_SystemOutput>(FUAFWeakSystemReference(Component->SystemReference)); })) { UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Cannot bind input pose variable: '{0}'", SystemInputBinding.Variable.GetName()); } } } }, UE::UAF::ETaskRunLocation::After)
771     Иначе
771       Если (USkeletalMeshComponent* SkelMeshComponent = Cast<USkeletalMeshComponent>(InComponent))
773         Объявляет — const FComponentInputBinding ComponentInputBinding = { .Variable = InVariable, .Component = SkelMeshComponent };
774         Вызывает AddComponentPrerequisite(SkelMeshComponent, SystemReference.GetFirstUserEventName())
776         Вызывает InputToComponentMappings.Add(InVariable, SkelMeshComponent)
778         Вызывает SystemReference.QueueTask([WeakThis = TWeakObjectPtr<UUAFComponent>(this), ComponentInputBinding](const UE::UAF::FModuleTaskContext& InContext) { if (UUAFComponent* This = WeakThis.Get()) { if (USkeletalMeshComponent* Component = ComponentInputBinding.Component.Get()) { if (!InContext.AccessVariable<FUAFValueBundle>(ComponentInputBinding.Variable, [Component, This](FUAFValueBundle& InValueBundle) { InValueBundle.SetAs<UE::UAF::FVirtualValueBundle_ComponentOutput>(TWeakObjectPtr<USkeletalMeshComponent>(Component)); })) { UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Cannot bind input component pose variable: '{0}'", ComponentInputBinding.Variable.GetName()); } } } })
795       Иначе
795         Если (InComponent)
797           Вызывает ensureAlwaysMsgf(false, TEXT("UUAFComponent::BlueprintSetInputBinding, Unexpected component type %s"), InComponent->GetClass() ? *InComponent->GetClass()->GetName() : TEXT("None"))
799         Иначе
802           Вызывает SystemReference.QueueTask([WeakThis = TWeakObjectPtr<UUAFComponent>(this), Variable=InVariable](const UE::UAF::FModuleTaskContext& InContext) { if (UUAFComponent* This = WeakThis.Get()) { if (!InContext.AccessVariable<FUAFValueBundle>(Variable, [This](FUAFValueBundle& InValueBundle) { InValueBundle.SetAsRefPose(); })) { UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Failed to reset value bundle to ref-pose variable: '{0}'", Variable.GetName()); } } })
```

<a id="sym-336350"></a>

## UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 698 · function

```
UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80502(TConstArrayView<uint8> VariableValue)
```

Лямбда AST · строки 698–701

```
697 Захват лямбды — [&]
699 Вызывает check(sizeof(ExistingBundleValue) == VariableValue.Num())
700 Вызывает FUAFValueBundle::StaticStruct()->CopyScriptStruct(&ExistingBundleValue, VariableValue.GetData())
```

<a id="sym-336351"></a>

## UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80602

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 755 · function

```
UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80602(const UE::UAF::FModuleTaskContext& InContext)
```

Лямбда AST · строки 755–769

```
754 Захват лямбды — [WeakThis = TWeakObjectPtr<UUAFComponent>(this), SystemInputBinding]
756 Если (UUAFComponent* This = WeakThis.Get())
758   Если (UUAFComponent* Component = SystemInputBinding.Component.Get())
760     Если (!InContext.AccessVariable<FUAFValueBundle>(SystemInputBinding.Variable, [Component](FUAFValueBundle& InValueBundle) { InValueBundle.SetAs<UE::UAF::FVirtualValueBundle_SystemOutput>(FUAFWeakSystemReference(Component->SystemReference)); }))
765       Вызывает UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Cannot bind input pose variable: '{0}'", SystemInputBinding.Variable.GetName())
```

<a id="sym-336352"></a>

## UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80602::__anon9b1e9ce80702

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 761 · function

```
UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80602::__anon9b1e9ce80702(FUAFValueBundle& InValueBundle)
```

Лямбда AST · строки 761–763

```
760 Захват лямбды — [Component]
762 Вызывает InValueBundle.SetAs<UE::UAF::FVirtualValueBundle_SystemOutput>(FUAFWeakSystemReference(Component->SystemReference))
```

<a id="sym-336353"></a>

## UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80802

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 779 · function

```
UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80802(const UE::UAF::FModuleTaskContext& InContext)
```

Лямбда AST · строки 779–793

```
778 Захват лямбды — [WeakThis = TWeakObjectPtr<UUAFComponent>(this), ComponentInputBinding]
780 Если (UUAFComponent* This = WeakThis.Get())
782   Если (USkeletalMeshComponent* Component = ComponentInputBinding.Component.Get())
784     Если (!InContext.AccessVariable<FUAFValueBundle>(ComponentInputBinding.Variable, [Component, This](FUAFValueBundle& InValueBundle) { InValueBundle.SetAs<UE::UAF::FVirtualValueBundle_ComponentOutput>(TWeakObjectPtr<USkeletalMeshComponent>(Component)); }))
789       Вызывает UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Cannot bind input component pose variable: '{0}'", ComponentInputBinding.Variable.GetName())
```

<a id="sym-336354"></a>

## UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80802::__anon9b1e9ce80902

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 785 · function

```
UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80802::__anon9b1e9ce80902(FUAFValueBundle& InValueBundle)
```

Лямбда AST · строки 785–787

```
784 Захват лямбды — [Component, This]
786 Вызывает InValueBundle.SetAs<UE::UAF::FVirtualValueBundle_ComponentOutput>(TWeakObjectPtr<USkeletalMeshComponent>(Component))
```

<a id="sym-336355"></a>

## UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80a02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 803 · function

```
UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80a02(const UE::UAF::FModuleTaskContext& InContext)
```

Лямбда AST · строки 803–814

```
802 Захват лямбды — [WeakThis = TWeakObjectPtr<UUAFComponent>(this), Variable=InVariable]
804 Если (UUAFComponent* This = WeakThis.Get())
806   Если (!InContext.AccessVariable<FUAFValueBundle>(Variable, [This](FUAFValueBundle& InValueBundle) { InValueBundle.SetAsRefPose(); }))
811     Вызывает UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Failed to reset value bundle to ref-pose variable: '{0}'", Variable.GetName())
```

<a id="sym-336356"></a>

## UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80a02::__anon9b1e9ce80b02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 807 · function

```
UUAFComponent::BlueprintSetInputBinding::__anon9b1e9ce80a02::__anon9b1e9ce80b02(FUAFValueBundle& InValueBundle)
```

Лямбда AST · строки 807–809

```
806 Захват лямбды — [This]
808 Вызывает InValueBundle.SetAsRefPose()
```

<a id="sym-336357"></a>

## UUAFComponent::SetAssetFromObject

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 820 · function

```
void UUAFComponent::SetAssetFromObject(const UObject * InObject)
```

AST · строки 820–827

```
822 Объявляет — TInstancedStruct<FUAFSystemFactoryAsset> AssetDataFromFactory = UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject<FUAFSystemFactoryAsset>(InObject);
823 Если (AssetDataFromFactory.IsValid())
825   Вызывает SetAsset(MoveTemp(AssetDataFromFactory))
```

<a id="sym-336358"></a>

## UUAFComponent::SetAssetInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 829 · function

```
void UUAFComponent::SetAssetInternal(UE::UAF::FSystemAssetHandle && InAssetData)
```

AST · строки 829–832

```
831 Записывает в AssetData значение MoveTemp(InAssetData)
```

<a id="sym-336359"></a>

## UUAFComponent::SetAssetInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 834 · function

```
void UUAFComponent::SetAssetInternal(TConstStructView<FUAFSystemFactoryAsset> InAssetData)
```

Выполняет присваивание AssetData из InAssetData. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 834–837

```
836 Записывает в AssetData значение InAssetData
```

<a id="sym-336360"></a>

## UUAFComponent::RegisterSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 839 · function

```
void UUAFComponent::RegisterSystem()
```

AST · строки 839–848

```
841 Объявляет — using namespace UE::UAF;
843 Если (AssetData.IsValid())
845   Вызывает check(!SystemReference.IsValid())
846   Записывает в SystemReference значение FSystemReference(AssetData, this, InitMethod)
```

<a id="sym-336361"></a>

## UUAFComponent::UnregisterSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 850 · function

```
void UUAFComponent::UnregisterSystem()
```

Передаёт управление SystemReference.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 850–853

```
852 Вызывает SystemReference.Reset()
```

<a id="sym-336362"></a>

## UUAFComponent::IsModuleValid

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 855 · function

```
bool UUAFComponent::IsModuleValid()
```

Возвращает результат SystemReference.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 855–858

```
857 Возвращает SystemReference.IsValid()
```

<a id="sym-336363"></a>

## UUAFComponent::SetupInputOutput

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 860 · function

```
void UUAFComponent::SetupInputOutput()
```

AST · строки 860–987

```
862 Объявляет — using namespace UE::UAF::Private;
864 Вызывает check(IsInGameThread())
866 Записывает в CachedSkeletalMeshComponent значение DetermineSkeletalMeshComponent()
867 Объявляет — const bool bValidOutputComponent = (CachedSkeletalMeshComponent != nullptr);
868 Если (!bValidOutputComponent)
870   Вызывает UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Could not find a valid mesh component to use for system output")
873 Объявляет — AActor* Owner = GetOwner();
874 Вызывает check(Owner)
875 Объявляет — TArray<FSystemInputBinding> SystemInputBindings;
876 Вызывает SystemInputBindings.Reserve(Inputs.Num())
877 Перебор — for (const FUAFComponentInputDesc& InputDesc : Inputs)
879   Если (InputDesc.Input.IsValid())
881     Если (UUAFComponent* InputComponent = Cast<UUAFComponent>(InputDesc.Component.GetComponent(Owner)))
883       Если (InputComponent == this)
885         Вызывает UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Cannot apply self as input pose")
886         Переходит к следующей итерации — continue;
889       Вызывает SystemInputBindings.Add({ .Variable = InputDesc.Input, .Component = InputComponent })
890       Вызывает InputToComponentMappings.Add(InputDesc.Input, InputComponent)
892     Иначе
894       Вызывает UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Invalid input pose component specified")
897   Иначе
899     Вызывает UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Invalid input pose variable specified")
906 Перебор — for (const FSystemInputBinding& InputBinding : SystemInputBindings)
909   Вызывает InputBinding.Component->AllocateSystem()
911   Объявляет — UE::UAF::FSystemReference& InputSystem = InputBinding.Component->SystemReference;
912   Вызывает SystemReference.AddSystemEventDependency(SystemReference.GetFirstUserEventName(), FUAFWeakSystemReference(InputSystem), InputSystem.GetLastUserEventName(), UE::UAF::ESystemDependency::Prerequisite)
916 Если (bValidOutputComponent)
918   Вызывает AddComponentSubsequent(CachedSkeletalMeshComponent, SystemReference.GetLastUserEventName())
921 Объявляет — TArray<FComponentInputBinding> ComponentInputBindings;
922 Вызывает ComponentInputBindings.Reserve(Inputs.Num())
924 Перебор — for (const FUAFComponentInputDesc& InputDesc : Inputs)
926   Если (InputDesc.Input.IsValid())
928     Если (USkeletalMeshComponent* InputComponent = Cast<USkeletalMeshComponent>(InputDesc.Component.GetComponent(Owner)))
930       Вызывает ComponentInputBindings.Add({ .Variable = InputDesc.Input, .Component = InputComponent })
931       Вызывает InputToComponentMappings.Add(InputDesc.Input, InputComponent)
934   Иначе
936     Вызывает UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Invalid input pose variable specified")
940 Перебор — for (const FComponentInputBinding& InputBinding : ComponentInputBindings)
942   Объявляет — USkeletalMeshComponent* Component = InputBinding.Component.Get();
943   Вызывает AddComponentPrerequisite(Component, SystemReference.GetFirstUserEventName())
946 Вызывает SystemReference.QueueTask([WeakThis = TWeakObjectPtr<UUAFComponent>(this), bValidOutputComponent, SystemInputBindings = MoveTemp(SystemInputBindings), ComponentInputBindings = MoveTemp(ComponentInputBindings)](const UE::UAF::FModuleTaskContext& InContext) { if (UUAFComponent* This = WeakThis.Get()) { if (bValidOutputComponent) { InContext.AccessComponent<FUAFSystemOutputComponent>([This](FUAFSystemOutputComponent& UAFSystemOutputComponent) { UAFSystemOutputComponent.BindSystemOutputAdapter(*This); }); } for (const FSystemInputBinding& InputBinding : SystemInputBindings) { if (UUAFComponent* Component = InputBinding.Component.Get()) { if (!InContext.AccessVariable<FUAFValueBundle>(InputBinding.Variable, [Component](FUAFValueBundle& InValueBundle) { InValueBundle.SetAs<UE::UAF::FVirtualValueBundle_SystemOutput>(FUAFWeakSystemReference(Component->SystemReference)); })) { UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Cannot bind system input pose variable: '{0}'", InputBinding.Variable.GetName()); } } } for (const FComponentInputBinding& InputBinding : ComponentInputBindings) { if (USkeletalMeshComponent* Component = InputBinding.Component.Get()) { if (!InContext.AccessVariable<FUAFValueBundle>(InputBinding.Variable, [Component, This](FUAFValueBundle& InValueBundle) { InValueBundle.SetAs<UE::UAF::FVirtualValueBundle_ComponentOutput>(TWeakObjectPtr<USkeletalMeshComponent>(Component)); })) { UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Cannot bind component input pose variable: '{0}'", InputBinding.Variable.GetName()); } } } } })
```

<a id="sym-336364"></a>

## UUAFComponent::SetupInputOutput::__anon9b1e9ce80c02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 947 · function

```
UUAFComponent::SetupInputOutput::__anon9b1e9ce80c02(const UE::UAF::FModuleTaskContext& InContext)
```

Лямбда AST · строки 947–986

```
946 Захват лямбды — [WeakThis = TWeakObjectPtr<UUAFComponent>(this), bValidOutputComponent, SystemInputBindings = MoveTemp(SystemInputBindings), ComponentInputBindings = MoveTemp(ComponentInputBindings)]
948 Если (UUAFComponent* This = WeakThis.Get())
950   Если (bValidOutputComponent)
952     Вызывает InContext.AccessComponent<FUAFSystemOutputComponent>([This](FUAFSystemOutputComponent& UAFSystemOutputComponent) { UAFSystemOutputComponent.BindSystemOutputAdapter(*This); })
958   Перебор — for (const FSystemInputBinding& InputBinding : SystemInputBindings)
960     Если (UUAFComponent* Component = InputBinding.Component.Get())
962       Если (!InContext.AccessVariable<FUAFValueBundle>(InputBinding.Variable, [Component](FUAFValueBundle& InValueBundle) { InValueBundle.SetAs<UE::UAF::FVirtualValueBundle_SystemOutput>(FUAFWeakSystemReference(Component->SystemReference)); }))
967         Вызывает UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Cannot bind system input pose variable: '{0}'", InputBinding.Variable.GetName())
972   Перебор — for (const FComponentInputBinding& InputBinding : ComponentInputBindings)
974     Если (USkeletalMeshComponent* Component = InputBinding.Component.Get())
976       Если (!InContext.AccessVariable<FUAFValueBundle>(InputBinding.Variable, [Component, This](FUAFValueBundle& InValueBundle) { InValueBundle.SetAs<UE::UAF::FVirtualValueBundle_ComponentOutput>(TWeakObjectPtr<USkeletalMeshComponent>(Component)); }))
981         Вызывает UE_LOGFMT(LogAnimation, Warning, "UUAFComponent::SetupInputOutput: Cannot bind component input pose variable: '{0}'", InputBinding.Variable.GetName())
```

<a id="sym-336365"></a>

## UUAFComponent::SetupInputOutput::__anon9b1e9ce80c02::__anon9b1e9ce80d02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 953 · function

```
UUAFComponent::SetupInputOutput::__anon9b1e9ce80c02::__anon9b1e9ce80d02(FUAFSystemOutputComponent& UAFSystemOutputComponent)
```

Лямбда AST · строки 953–955

```
952 Захват лямбды — [This]
954 Вызывает UAFSystemOutputComponent.BindSystemOutputAdapter(*This)
```

<a id="sym-336366"></a>

## UUAFComponent::SetupInputOutput::__anon9b1e9ce80c02::__anon9b1e9ce80e02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 963 · function

```
UUAFComponent::SetupInputOutput::__anon9b1e9ce80c02::__anon9b1e9ce80e02(FUAFValueBundle& InValueBundle)
```

Лямбда AST · строки 963–965

```
962 Захват лямбды — [Component]
964 Вызывает InValueBundle.SetAs<UE::UAF::FVirtualValueBundle_SystemOutput>(FUAFWeakSystemReference(Component->SystemReference))
```

<a id="sym-336367"></a>

## UUAFComponent::SetupInputOutput::__anon9b1e9ce80c02::__anon9b1e9ce80f02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 977 · function

```
UUAFComponent::SetupInputOutput::__anon9b1e9ce80c02::__anon9b1e9ce80f02(FUAFValueBundle& InValueBundle)
```

Лямбда AST · строки 977–979

```
976 Захват лямбды — [Component, This]
978 Вызывает InValueBundle.SetAs<UE::UAF::FVirtualValueBundle_ComponentOutput>(TWeakObjectPtr<USkeletalMeshComponent>(Component))
```

<a id="sym-336368"></a>

## UUAFComponent::DetermineSkeletalMeshComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 989 · function

```
USkeletalMeshComponent * UUAFComponent::DetermineSkeletalMeshComponent() const
```

AST · строки 989–1002

```
991 Объявляет — AActor* Owner = GetOwner();
992 Если (Owner == nullptr)
994   Возвращает nullptr
997 Если (USkeletalMeshComponent* UserSpecifiedComponent = Cast<USkeletalMeshComponent>(OutputComponent.GetComponent(Owner)))
999   Возвращает UserSpecifiedComponent
1001 Возвращает Owner->FindComponentByClass<USkeletalMeshComponent>()
```

<a id="sym-336369"></a>

## UUAFComponent::SetupCharacterMovementDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 1004 · function

```
void UUAFComponent::SetupCharacterMovementDependency()
```

AST · строки 1004–1026

```
1006 Вызывает check(IsInGameThread())
1007 Если (!bSetupCharacterMovementDependency || !SystemReference.IsValid())
1009   Завершает вызов без значения
1012 Если (const ACharacter* OwnerCharacter = Cast<ACharacter>(GetOwner()))
1014   Если (const USkeletalMeshComponent* TargetComponent = DetermineSkeletalMeshComponent())
1016     Если (OwnerCharacter->GetMesh() == TargetComponent)
1018       Если (UCharacterMovementComponent* MovementComponent = OwnerCharacter->GetCharacterMovement())
1020         Вызывает AddComponentPrerequisite(MovementComponent, SystemReference.GetFirstUserEventName())
1021         Записывает в bCharacterMovementDependencyHasBeenSet значение true
```

<a id="sym-336370"></a>

## UUAFComponent::ReleaseCharacterMovementDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/AnimNextComponent.cpp, строка 1028 · function

```
void UUAFComponent::ReleaseCharacterMovementDependency()
```

AST · строки 1028–1043

```
1030 Вызывает check(IsInGameThread())
1032 Если (bSetupCharacterMovementDependency && bCharacterMovementDependencyHasBeenSet && SystemReference.IsValid())
1034   Если (const ACharacter* OwnerCharacter = Cast<ACharacter>(GetOwner()))
1036     Если (UCharacterMovementComponent* MovementComponent = OwnerCharacter->GetCharacterMovement())
1038       Вызывает RemoveComponentPrerequisite(MovementComponent, SystemReference.GetFirstUserEventName())
1039       Записывает в bCharacterMovementDependencyHasBeenSet значение false
```

<a id="sym-336371"></a>

## UE::Anim::ConvertLocalSpaceToComponentSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/SkinnedMeshComponentExtensions.cpp, строка 21 · function

```
void UE::Anim::ConvertLocalSpaceToComponentSpace(const USkinnedMeshComponent * InComponent,const UE::UAF::FLODPoseHeap & InLODPose,TArrayView<FTransform> OutComponentSpaceTransforms,TBitArray<> & OutValidMeshPoseTransforms)
```

AST с фрагментами · строки 21–105

```
27 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_ConvertLocalSpaceToComponentSpace)
29 Объявляет — const UE::UAF::FReferencePose& RefPose = InLODPose.GetRefPose();
31 Объявляет — const TArrayView<const FBoneIndexType> MeshBoneIndexToParentMeshBoneIndexMap = RefPose.GetMeshBoneIndexToParentMeshBoneIndexMap();
32 Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexToMeshBoneIndexMap = RefPose.GetLODBoneIndexToMeshBoneIndexMap(InLODPose.LODLevel);
34 Вызывает checkf(LODBoneIndexToMeshBoneIndexMap.Num() == InLODPose.GetNumBones(), TEXT("Buffer mismatch: %d:%d"), LODBoneIndexToMeshBoneIndexMap.Num(), InLODPose.GetNumBones())
35 Вызывает checkf(MeshBoneIndexToParentMeshBoneIndexMap.Num() == OutComponentSpaceTransforms.Num(), TEXT("Buffer mismatch: %d:%d"), MeshBoneIndexToParentMeshBoneIndexMap.Num(), OutComponentSpaceTransforms.Num())
37 Вызывает OutValidMeshPoseTransforms.Init(false, OutComponentSpaceTransforms.Num())
39 Объявляет — const int32 NumPoseLODBones = InLODPose.GetNumBones();
40 Объявляет — const FBoneIndexType* RESTRICT MeshBoneIndexToParentMeshBoneIndexMapPtr = MeshBoneIndexToParentMeshBoneIndexMap.GetData();
41 Объявляет — const FBoneIndexType* RESTRICT LODBoneIndexToMeshBoneIndexMapPtr = LODBoneIndexToMeshBoneIndexMap.GetData();
42 Операция — FTransform* RESTRICT ComponentSpaceData = OutComponentSpaceTransforms.GetData()
46 Вызывает check(LODBoneIndexToMeshBoneIndexMap[0] == 0)
47 Записывает в OutComponentSpaceTransforms[0] значение InLODPose.LocalTransformsView[0]
48 Записывает в OutValidMeshPoseTransforms[0] значение true
51 Цикл — for (int32 LODBoneIndex = 1; LODBoneIndex < NumPoseLODBones; ++LODBoneIndex)
53   Объявляет — const FTransform LocalSpaceTransform = InLODPose.LocalTransformsView[LODBoneIndex];
55   Объявляет — const FBoneIndexType MeshBoneIndex = LODBoneIndexToMeshBoneIndexMapPtr[LODBoneIndex];
56   Объявляет — const FBoneIndexType ParentMeshBoneIndex = MeshBoneIndexToParentMeshBoneIndexMapPtr[MeshBoneIndex];
58   Объявляет — const FTransform* RESTRICT ParentComponentSpaceTransform = ComponentSpaceData + ParentMeshBoneIndex;
60   Операция — FTransform* RESTRICT ComponentSpaceTransform = ComponentSpaceData + MeshBoneIndex
62   Вызывает FTransform::Multiply(ComponentSpaceTransform, &LocalSpaceTransform, ParentComponentSpaceTransform)
64   Записывает в OutValidMeshPoseTransforms[MeshBoneIndex] значение true
66   Вызывает ComponentSpaceTransform->NormalizeRotation()
68   Вызывает checkSlow(ComponentSpaceTransform->IsRotationNormalized())
69   Вызывает checkSlow(!ComponentSpaceTransform->ContainsNaN())
72 Объявляет — const int32 MeshLOD = InComponent->GetPredictedLODLevel();
73 Если (MeshLOD < InLODPose.LODLevel)
77   Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexToMeshBoneIndexMapForMeshLOD = RefPose.GetLODBoneIndexToMeshBoneIndexMap(MeshLOD);
79   Объявляет — const int32 NumMeshLODBones = LODBoneIndexToMeshBoneIndexMapForMeshLOD.Num();
80   Вызывает check(NumPoseLODBones <= NumMeshLODBones)
82   Объявляет — const FBoneIndexType* RESTRICT LODBoneIndexToMeshBoneIndexMapForMeshLODPtr = LODBoneIndexToMeshBoneIndexMapForMeshLOD.GetData();
84   Цикл — for (int32 LODBoneIndex = NumPoseLODBones; LODBoneIndex < NumMeshLODBones; ++LODBoneIndex)
86     Объявляет — const FTransform LocalSpaceTransform = RefPose.GetRefPoseTransform(LODBoneIndex);
88     Объявляет — const FBoneIndexType MeshBoneIndex = LODBoneIndexToMeshBoneIndexMapForMeshLODPtr[LODBoneIndex];
89     Объявляет — const FBoneIndexType ParentMeshBoneIndex = MeshBoneIndexToParentMeshBoneIndexMapPtr[MeshBoneIndex];
91     Объявляет — const FTransform* RESTRICT ParentComponentSpaceTransform = ComponentSpaceData + ParentMeshBoneIndex;
93     Операция — FTransform* RESTRICT ComponentSpaceTransform = ComponentSpaceData + MeshBoneIndex
95     Вызывает FTransform::Multiply(ComponentSpaceTransform, &LocalSpaceTransform, ParentComponentSpaceTransform)
97     Вызывает ComponentSpaceTransform->NormalizeRotation()
99     Записывает в OutValidMeshPoseTransforms[MeshBoneIndex] значение true
101     Вызывает checkSlow(ComponentSpaceTransform->IsRotationNormalized())
102     Вызывает checkSlow(!ComponentSpaceTransform->ContainsNaN())
```

<a id="sym-336372"></a>

## UE::Anim::FSkinnedMeshComponentExtensions::CompleteAndDispatch

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/SkinnedMeshComponentExtensions.cpp, строка 107 · function

```
void UE::Anim::FSkinnedMeshComponentExtensions::CompleteAndDispatch(USkinnedMeshComponent * InComponent,const UE::UAF::FLODPoseHeap & InLODPose,TUniqueFunction<void (USkinnedMeshComponent *)> && InGameThreadCallback)
```

AST · строки 107–191

```
112 Объявляет — bool bNeedsChildTransformUpdate = false;
115 Объявляет — TArrayView<FTransform> ComponentSpaceTransforms = InComponent->GetEditableComponentSpaceTransforms();
116 Если (ComponentSpaceTransforms.Num() > 0)
118   Вызывает ConvertLocalSpaceToComponentSpace(InComponent, InLODPose, ComponentSpaceTransforms, InComponent->GetMutableValidMeshPoseTransforms())
119   Записывает в InComponent->bValidMeshPoseTransformsUpToDate значение true
122   Записывает в InComponent->bNeedToFlipSpaceBaseBuffers значение true
124   Вызывает InComponent->FlipEditableSpaceBases()
125   Записывает в InComponent->bHasValidBoneTransform значение true
127   Если (!UE::Anim::Private::GUseDeferredRenderDataUpdate)
129     Вызывает InComponent->InvalidateCachedBounds()
130     Вызывает InComponent->UpdateBounds()
133     Вызывает InComponent->SendRenderDynamicData_Concurrent()
134     Вызывает InComponent->SendRenderTransform_Concurrent()
137   Записывает в bNeedsChildTransformUpdate значение InComponent->bHasSocketAttachments
139   Если (const USkeletalMeshComponent* SkeletalMeshComponent = Cast<USkeletalMeshComponent>(InComponent))
141     Вызывает TRACE_SKELETAL_MESH_COMPONENT(SkeletalMeshComponent)
145 Если (bNeedsChildTransformUpdate || InGameThreadCallback || UE::Anim::Private::GUseDeferredRenderDataUpdate)
147   Вызывает FAnimNextModuleInstance::RunTaskOnGameThread( [ WeakComponent = TWeakObjectPtr<USkinnedMeshComponent>(InComponent), bNeedsChildTransformUpdate, GameThreadCallback = MoveTemp(InGameThreadCallback) ]() { USkinnedMeshComponent* Component = WeakComponent.Get(); if (Component == nullptr) { return; } SCOPED_NAMED_EVENT(UAF_SkinnedMesh_CompleteAndDispatch_GameThread, FColor::Orange); if (bNeedsChildTransformUpdate) { Component->UpdateChildTransforms(EUpdateTransformFlags::OnlyUpdateIfUsingSocket); } if (GameThreadCallback) { GameThreadCallback(Component); } if (UE::Anim::Private::GUseDeferredRenderDataUpdate) { Component->InvalidateCachedBounds(); Component->UpdateBounds(); // Skip components that have a system tag as they will likely be modified later. if (Component->ComponentTags.IsEmpty()) { const bool bReadyForEarlyUpdate = true; Component->MarkForNeededEndOfFrameUpdate(bReadyForEarlyUpdate); } // Need to send new bounds to the render thread Component->MarkRenderTransformDirty(); // New bone positions need to be sent to render thread Component->MarkRenderDynamicDataDirty(); } })
```

<a id="sym-336373"></a>

## UE::Anim::FSkinnedMeshComponentExtensions::CompleteAndDispatch::__anonfacbbded0102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Component/SkinnedMeshComponentExtensions.cpp, строка 153 · function

```
UE::Anim::FSkinnedMeshComponentExtensions::CompleteAndDispatch::__anonfacbbded0102()
```

Лямбда AST · строки 153–189

```
148 Захват лямбды — [ WeakComponent = TWeakObjectPtr<USkinnedMeshComponent>(InComponent), bNeedsChildTransformUpdate, GameThreadCallback = MoveTemp(InGameThreadCallback) ]
154 Объявляет — USkinnedMeshComponent* Component = WeakComponent.Get();
155 Если (Component == nullptr)
157   Завершает вызов без значения
160 Вызывает SCOPED_NAMED_EVENT(UAF_SkinnedMesh_CompleteAndDispatch_GameThread, FColor::Orange)
161 Если (bNeedsChildTransformUpdate)
163   Вызывает Component->UpdateChildTransforms(EUpdateTransformFlags::OnlyUpdateIfUsingSocket)
166 Если (GameThreadCallback)
168   Вызывает GameThreadCallback(Component)
171 Если (UE::Anim::Private::GUseDeferredRenderDataUpdate)
173   Вызывает Component->InvalidateCachedBounds()
174   Вызывает Component->UpdateBounds()
177   Если (Component->ComponentTags.IsEmpty())
179     Объявляет — const bool bReadyForEarlyUpdate = true;
180     Вызывает Component->MarkForNeededEndOfFrameUpdate(bReadyForEarlyUpdate)
184   Вызывает Component->MarkRenderTransformDirty()
187   Вызывает Component->MarkRenderDynamicDataDirty()
```

<a id="sym-336374"></a>

## UE::UAF::FDataRegistry::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 31 · function

```
void UE::UAF::FDataRegistry::Init()
```

AST · строки 31–40

```
33 Если (GAnimationDataRegistry == nullptr)
35   Записывает в GAnimationDataRegistry значение new FDataRegistry()
37   Записывает в PostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddStatic(&FDataRegistry::HandlePostGarbageCollect)
38   Записывает в DataRegistryPreExitHandle значение FCoreDelegates::OnEnginePreExit.AddStatic(&FDataRegistry::OnPreExit)
```

<a id="sym-336375"></a>

## UE::UAF::FDataRegistry::Destroy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 42 · function

```
void UE::UAF::FDataRegistry::Destroy()
```

AST · строки 42–68

```
44 Если (GAnimationDataRegistry != nullptr)
46   Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(PostGarbageCollectHandle)
47   Вызывает PostGarbageCollectHandle.Reset()
49   Вызывает FCoreDelegates::OnEnginePreExit.Remove(DataRegistryPreExitHandle)
50   Вызывает DataRegistryPreExitHandle.Reset()
52   Если (!GAnimationDataRegistry->GCComponentKeysToCleanup.IsEmpty() || !GAnimationDataRegistry->GCMeshKeysToCleanup.IsEmpty())
55     Вызывает GAnimationDataRegistry->RunGCCleanup(INDEX_NONE)
57     Вызывает FTSTicker::RemoveTicker(GAnimationDataRegistry->GCCleanupTickerHandle)
60   Вызывает GAnimationDataRegistry->ReleaseReferencePoseData()
62   Вызывает check(GAnimationDataRegistry->AllocatedBlocks.Num() == 0)
63   Вызывает check(GAnimationDataRegistry->StoredData.Num() == 0)
65   Операция — delete GAnimationDataRegistry
66   Записывает в GAnimationDataRegistry значение nullptr
```

<a id="sym-336376"></a>

## UE::UAF::FDataRegistry::OnPreExit

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 70 · function

```
void UE::UAF::FDataRegistry::OnPreExit()
```

AST · строки 70–83

```
72 Вызывает checkf(GAnimationDataRegistry, TEXT("Animation Data Registry is not instanced. It is only valid to access this while the engine module is loaded."))
74 Если (!GAnimationDataRegistry->GCComponentKeysToCleanup.IsEmpty() || !GAnimationDataRegistry->GCMeshKeysToCleanup.IsEmpty())
77   Вызывает GAnimationDataRegistry->RunGCCleanup(INDEX_NONE)
79   Вызывает FTSTicker::RemoveTicker(GAnimationDataRegistry->GCCleanupTickerHandle)
82 Вызывает GAnimationDataRegistry->ReleaseReferencePoseData()
```

<a id="sym-336377"></a>

## UE::UAF::FDataRegistry::Get

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 85 · function

```
FDataRegistry * UE::UAF::FDataRegistry::Get()
```

AST · строки 85–89

```
87 Вызывает checkf(GAnimationDataRegistry, TEXT("Animation Data Registry is not instanced. It is only valid to access this while the engine module is loaded."))
88 Возвращает GAnimationDataRegistry
```

<a id="sym-336378"></a>

## UE::UAF::FDataRegistry::HandlePostGarbageCollect

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 92 · function

```
void UE::UAF::FDataRegistry::HandlePostGarbageCollect()
```

AST · строки 92–134

```
94 Вызывает SCOPED_NAMED_EVENT(UAF_DataRegistry_PostGC, FColor::Blue)
97 Вызывает FRemapPoseDataPool::Get().GarbageCollect()
100 Если (GAnimationDataRegistry)
102   Объявляет — FRWScopeLock ComponentLock(GAnimationDataRegistry->SkeletalMeshComponentReferencePosesLock, SLT_Write);
103   Объявляет — FRWScopeLock MeshLock(GAnimationDataRegistry->SkeletalMeshReferencePosesLock, SLT_Write);
105   Если (GAnimationDataRegistry->SkeletalMeshComponentReferencePoses.IsEmpty() && GAnimationDataRegistry->SkeletalMeshReferencePoses.IsEmpty())
109     Завершает вызов без значения
114   Если (!GAnimationDataRegistry->GCComponentKeysToCleanup.IsEmpty() || !GAnimationDataRegistry->GCMeshKeysToCleanup.IsEmpty())
117     Вызывает GAnimationDataRegistry->RunGCCleanup(INDEX_NONE)
120   Если (GAnimationDataRegistry->GCCleanupTickerHandle.IsValid())
122     Вызывает FTSTicker::RemoveTicker(GAnimationDataRegistry->GCCleanupTickerHandle)
126   Вызывает GAnimationDataRegistry->SkeletalMeshReferencePoses.GenerateKeyArray(GAnimationDataRegistry->GCMeshKeysToCleanup)
127   Вызывает GAnimationDataRegistry->SkeletalMeshComponentReferencePoses.GenerateKeyArray(GAnimationDataRegistry->GCComponentKeysToCleanup)
128   Записывает в GAnimationDataRegistry->GCComponentKeysProcessedIndex значение 0
129   Записывает в GAnimationDataRegistry->GCMeshKeysProcessedIndex значение 0
131   Объявляет — const float TickerDelay = 0.0f;
132   Записывает в GAnimationDataRegistry->GCCleanupTickerHandle значение FTSTicker::GetCoreTicker().AddTicker(TEXT("UAF DataRegistry Post-GC Cleanup"), TickerDelay, GCCleanupTicker)
```

<a id="sym-336379"></a>

## UE::UAF::FDataRegistry::GCCleanupTicker

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 136 · function

```
bool UE::UAF::FDataRegistry::GCCleanupTicker(float DeltaTime)
```

AST · строки 136–146

```
138 Объявляет — bool bIsDone;
140 Объявляет — FRWScopeLock Lock(GAnimationDataRegistry->SkeletalMeshComponentReferencePosesLock, SLT_Write);
141 Записывает в bIsDone значение GAnimationDataRegistry->RunGCCleanup(CVar_GCCleanupTimeBudget.GetValueOnAnyThread())
144 Объявляет — const bool bFireTickerAgainAfterDelay = !bIsDone;
145 Возвращает bFireTickerAgainAfterDelay
```

<a id="sym-336380"></a>

## UE::UAF::FDataRegistry::RunGCCleanup

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 148 · function

```
bool UE::UAF::FDataRegistry::RunGCCleanup(double TimeBudget)
```

AST · строки 148–205

```
150 Вызывает SCOPED_NAMED_EVENT(UAF_DataRegistry_GCCleanup, FColor::Blue)
152 Если (TimeBudget <= 0.0)
155   Записывает в TimeBudget значение UE_DOUBLE_BIG_NUMBER
158 Объявляет — const double StartTime = FPlatformTime::Seconds();
160 Цикл с условием — while (GCComponentKeysProcessedIndex < GCComponentKeysToCleanup.Num())
162   Объявляет — const TObjectKey<USkeletalMeshComponent>& SkeletalMeshComponentKey = GCComponentKeysToCleanup[GCComponentKeysProcessedIndex];
163   Если (SkeletalMeshComponentKey.ResolveObjectPtr() == nullptr)
165     Вызывает SkeletalMeshComponentReferencePoses.Remove(SkeletalMeshComponentKey)
168   Операция — GCComponentKeysProcessedIndex++
170   Если ((FPlatformTime::Seconds() - StartTime) > TimeBudget)
172     Выходит из ближайшего цикла или switch — break;
176 Цикл с условием — while (GCMeshKeysProcessedIndex < GCMeshKeysToCleanup.Num())
178   Объявляет — const TObjectKey<USkeletalMesh>& SkeletalMeshKey = GCMeshKeysToCleanup[GCMeshKeysProcessedIndex];
179   Если (SkeletalMeshKey.ResolveObjectPtr() == nullptr)
181     Вызывает SkeletalMeshReferencePoses.Remove(SkeletalMeshKey)
184   Операция — GCMeshKeysProcessedIndex++
186   Если ((FPlatformTime::Seconds() - StartTime) > TimeBudget)
188     Выходит из ближайшего цикла или switch — break;
192 Если (GCComponentKeysProcessedIndex == GCComponentKeysToCleanup.Num() && GCMeshKeysProcessedIndex == GCMeshKeysToCleanup.Num())
196   Вызывает GCComponentKeysToCleanup.Empty()
197   Вызывает GCMeshKeysToCleanup.Empty()
198   Записывает в GCComponentKeysProcessedIndex значение 0
199   Записывает в GCMeshKeysProcessedIndex значение 0
200   Возвращает true
204 Возвращает false
```

<a id="sym-336381"></a>

## UE::UAF::FDataRegistry::RegisterReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 207 · function

```
FDataHandle UE::UAF::FDataRegistry::RegisterReferencePose(USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 207–237

```
209 Объявляет — FDataHandle Handle = AllocateData<FAnimNextReferencePose>(1);
211 Объявляет — FAnimNextReferencePose& AnimationReferencePose = Handle.GetRef<FAnimNextReferencePose>();
213 Вызывает FGenerationTools::GenerateReferencePose(SkeletalMeshComponent, SkeletalMeshComponent->GetSkeletalMeshAsset(), AnimationReferencePose)
217 Объявляет — const TObjectKey<USkeletalMeshComponent> Key(SkeletalMeshComponent);
218 Объявляет — const uint32 KeyHash = GetTypeHash(Key);
221 Объявляет — FRWScopeLock Lock(SkeletalMeshComponentReferencePosesLock, SLT_Write);
224 Если (const FReferencePoseData* ExistingPoseData = SkeletalMeshComponentReferencePoses.FindByHash(KeyHash, Key))
227   Возвращает ExistingPoseData->AnimationDataHandle
231 Объявляет — FDelegateHandle DelegateHandle = SkeletalMeshComponent->RegisterOnLODRequiredBonesUpdate_Member(FOnLODRequiredBonesUpdate::CreateRaw(this, &FDataRegistry::OnLODRequiredBonesUpdate));
233 Вызывает SkeletalMeshComponentReferencePoses.AddByHash(KeyHash, Key, FReferencePoseData(Handle, DelegateHandle))
236 Возвращает Handle
```

<a id="sym-336382"></a>

## UE::UAF::FDataRegistry::RegisterReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 239 · function

```
FDataHandle UE::UAF::FDataRegistry::RegisterReferencePose(USkeletalMesh * SkeletalMesh)
```

AST · строки 239–266

```
241 Объявляет — FDataHandle Handle = AllocateData<FAnimNextReferencePose>(1);
243 Объявляет — FAnimNextReferencePose& AnimationReferencePose = Handle.GetRef<FAnimNextReferencePose>();
245 Вызывает FGenerationTools::GenerateReferencePose(nullptr, SkeletalMesh, AnimationReferencePose)
249 Объявляет — const TObjectKey<USkeletalMesh> Key(SkeletalMesh);
250 Объявляет — const uint32 KeyHash = GetTypeHash(Key);
253 Объявляет — FRWScopeLock Lock(SkeletalMeshReferencePosesLock, SLT_Write);
256 Если (const FReferencePoseData* ExistingPoseData = SkeletalMeshReferencePoses.FindByHash(KeyHash, Key))
259   Возвращает ExistingPoseData->AnimationDataHandle
262 Вызывает SkeletalMeshReferencePoses.AddByHash(KeyHash, Key, FReferencePoseData(Handle, FDelegateHandle()))
265 Возвращает Handle
```

<a id="sym-336383"></a>

## UE::UAF::FDataRegistry::OnLODRequiredBonesUpdate

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 268 · function

```
void UE::UAF::FDataRegistry::OnLODRequiredBonesUpdate(USkeletalMeshComponent * SkeletalMeshComponent,int32 LODLevel,const TArray<FBoneIndexType> & LODRequiredBones)
```

Передаёт управление RemoveReferencePose с аргументами SkeletalMeshComponent. Сам вызов записан как отдельная инструкция.

AST · строки 268–272

```
271 Вызывает RemoveReferencePose(SkeletalMeshComponent)
```

<a id="sym-336384"></a>

## UE::UAF::FDataRegistry::GetOrGenerateReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 274 · function

```
FDataHandle UE::UAF::FDataRegistry::GetOrGenerateReferencePose(USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 274–293

```
276 Объявляет — FDataHandle ReturnHandle;
279 Объявляет — FRWScopeLock Lock(SkeletalMeshComponentReferencePosesLock, SLT_ReadOnly);
281 Если (const FReferencePoseData* ReferencePoseData = SkeletalMeshComponentReferencePoses.Find(SkeletalMeshComponent))
283   Записывает в ReturnHandle значение ReferencePoseData->AnimationDataHandle
287 Если (ReturnHandle.IsValid() == false)
289   Записывает в ReturnHandle значение RegisterReferencePose(SkeletalMeshComponent)
292 Возвращает ReturnHandle
```

<a id="sym-336385"></a>

## UE::UAF::FDataRegistry::GetOrGenerateReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 296 · function

```
FDataHandle UE::UAF::FDataRegistry::GetOrGenerateReferencePose(USkeletalMesh * SkeletalMesh)
```

AST · строки 296–315

```
298 Объявляет — FDataHandle ReturnHandle;
301 Объявляет — FRWScopeLock Lock(SkeletalMeshReferencePosesLock, SLT_ReadOnly);
303 Если (const FReferencePoseData* ReferencePoseData = SkeletalMeshReferencePoses.Find(SkeletalMesh))
305   Записывает в ReturnHandle значение ReferencePoseData->AnimationDataHandle
309 Если (ReturnHandle.IsValid() == false)
311   Записывает в ReturnHandle значение RegisterReferencePose(SkeletalMesh)
314 Возвращает ReturnHandle
```

<a id="sym-336386"></a>

## UE::UAF::FDataRegistry::RemoveReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 317 · function

```
void UE::UAF::FDataRegistry::RemoveReferencePose(USkeletalMeshComponent * SkeletalMeshComponent)
```

AST · строки 317–329

```
319 Если (SkeletalMeshComponent != nullptr)
321   Объявляет — FRWScopeLock Lock(SkeletalMeshComponentReferencePosesLock, SLT_Write);
323   Объявляет — FReferencePoseData ReferencePoseData;
324   Если (SkeletalMeshComponentReferencePoses.RemoveAndCopyValue(SkeletalMeshComponent, ReferencePoseData))
326     Вызывает SkeletalMeshComponent->UnregisterOnLODRequiredBonesUpdate_Member(ReferencePoseData.DelegateHandle)
```

<a id="sym-336387"></a>

## UE::UAF::FDataRegistry::RemoveReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 331 · function

```
void UE::UAF::FDataRegistry::RemoveReferencePose(USkeletalMesh * SkeletalMesh)
```

AST · строки 331–338

```
333 Если (SkeletalMesh != nullptr)
335   Объявляет — FRWScopeLock Lock(SkeletalMeshReferencePosesLock, SLT_Write);
336   Вызывает SkeletalMeshReferencePoses.Remove(SkeletalMesh)
```

<a id="sym-336388"></a>

## UE::UAF::FDataRegistry::RegisterData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 340 · function

```
void UE::UAF::FDataRegistry::RegisterData(const FName & Id,const FDataHandle & AnimationDataHandle)
```

AST · строки 340–344

```
342 Объявляет — FRWScopeLock Lock(StoredDataLock, SLT_Write);
343 Вызывает StoredData.Add(Id, AnimationDataHandle)
```

<a id="sym-336389"></a>

## UE::UAF::FDataRegistry::UnregisterData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 346 · function

```
void UE::UAF::FDataRegistry::UnregisterData(const FName & Id)
```

AST · строки 346–350

```
348 Объявляет — FRWScopeLock Lock(StoredDataLock, SLT_Write);
349 Вызывает StoredData.Remove(Id)
```

<a id="sym-336390"></a>

## UE::UAF::FDataRegistry::GetRegisteredData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 352 · function

```
FDataHandle UE::UAF::FDataRegistry::GetRegisteredData(const FName & Id) const
```

AST · строки 352–366

```
354 Объявляет — FDataHandle ReturnHandle;
357 Объявляет — FRWScopeLock Lock(StoredDataLock, SLT_ReadOnly);
359 Если (const FDataHandle* HandlePtr = StoredData.Find(Id))
361   Записывает в ReturnHandle значение *HandlePtr
365 Возвращает ReturnHandle
```

<a id="sym-336391"></a>

## UE::UAF::FDataRegistry::FreeAllocatedBlock

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 368 · function

```
void UE::UAF::FDataRegistry::FreeAllocatedBlock(Private::FAllocatedBlock * AllocatedBlock)
```

AST · строки 368–397

```
370 Объявляет — FRWScopeLock ScopedAllocatedBlocksLock(AllocatedBlocksLock, SLT_Write);
372 Если (ensure(AllocatedBlock != nullptr && AllocatedBlocks.Find(AllocatedBlock)))
374   Если (AllocatedBlock->Memory != nullptr)
376     Объявляет — void* Memory = AllocatedBlock->Memory;
379     Объявляет — FRWScopeLock ScopedDataTypeDefsLock(DataTypeDefsLock, SLT_ReadOnly);
382     Объявляет — const FDataTypeDef* TypeDef = !DataTypeDefs.IsEmpty() ? DataTypeDefs.Find(AllocatedBlock->Type) : nullptr;
383     Если (!DataTypeDefs.IsEmpty() && ensure(TypeDef != nullptr))
386       Вызывает TypeDef->DestroyTypeFn((uint8*)AllocatedBlock->Memory, AllocatedBlock->NumElem)
390     Вызывает FMemory::Free(AllocatedBlock->Memory)
391     Записывает в AllocatedBlock->Memory значение nullptr
393     Вызывает AllocatedBlocks.Remove(AllocatedBlock)
394     Операция — delete AllocatedBlock
```

<a id="sym-336392"></a>

## UE::UAF::FDataRegistry::ReleaseReferencePoseData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistry.cpp, строка 400 · function

```
void UE::UAF::FDataRegistry::ReleaseReferencePoseData()
```

AST · строки 400–422

```
403 Объявляет — FRWScopeLock Lock(SkeletalMeshComponentReferencePosesLock, SLT_Write);
405 Цикл — for (auto Iter = GAnimationDataRegistry->SkeletalMeshComponentReferencePoses.CreateIterator(); Iter; ++Iter)
407   Объявляет — const TObjectKey<USkeletalMeshComponent>& SkeletalMeshComponentPtr = Iter.Key();
408   Объявляет — const FReferencePoseData& ReferencePoseData = Iter.Value();
410   Если (USkeletalMeshComponent* SkeletalMeshComponent = SkeletalMeshComponentPtr.ResolveObjectPtr())
412     Вызывает SkeletalMeshComponent->UnregisterOnLODRequiredBonesUpdate_Member(ReferencePoseData.DelegateHandle)
416 Вызывает SkeletalMeshComponentReferencePoses.Empty()
419 Объявляет — FRWScopeLock Lock(SkeletalMeshReferencePosesLock, SLT_Write);
420 Вызывает SkeletalMeshReferencePoses.Empty()
```

<a id="sym-336393"></a>

## UE::UAF::FDataHandle::~FDataHandle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/DataRegistryTypes.cpp, строка 9 · function

```
UE::UAF::FDataHandle::~FDataHandle()
```

AST · строки 9–23

```
11 Если (AllocatedBlock != nullptr)
13   Вызывает check(AllocatedBlock->GetRefCount() > 0)
15   Объявляет — const int32 CurrentCount = AllocatedBlock->Release();
16   Вызывает check(CurrentCount >= 0)
18   Если (CurrentCount == 0)
20     Вызывает FDataRegistry::Get()->FreeAllocatedBlock(AllocatedBlock)
```

<a id="sym-336394"></a>

## UE::UAF::FSystemBuilderContext::Build

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/SystemBuilderContext.cpp, строка 10 · function

```
const UUAFSystem * UE::UAF::FSystemBuilderContext::Build()
```

AST · строки 10–33

```
13 Объявляет — UUAFSystem* System = NewObject<UUAFSystem>(GetTransientPackage(), NAME_None, RF_Transient);
16 Записывает в System->ReferencedVariableStructs значение VariableStructs.Array()
17 Перебор — for (const UScriptStruct* ComponentStruct : ComponentStructs)
19   Если (ensure(ComponentStruct->IsChildOf<FUAFAssetInstanceComponent>()))
21     Объявляет — TInstancedStruct<FUAFAssetInstanceComponent> InstancedStruct;
22     Вызывает InstancedStruct.InitializeAsScriptStruct(ComponentStruct)
23     Вызывает System->Components.Add(MoveTemp(InstancedStruct))
27 Записывает в System->ReferencedVariableAssets значение ReferencedVariableAssets.Array()
28 Записывает в System->ReferencedVariableRigVMAssets значение ReferencedVariableRigVMAssets.Array()
31 Операция — (void)System->AtomicallyClearInternalFlags(EInternalObjectFlags::Async)
32 Возвращает System
```

<a id="sym-336395"></a>

## UE::UAF::Private::FindSystemParamsForAssetData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/SystemFactory.cpp, строка 24 · function

```
const TPair<FUAFSystemFactoryParams,FSystemFactory::FParamsInitializer> * UE::UAF::Private::FindSystemParamsForAssetData(TConstStructView<FUAFSystemFactoryAsset> AssetData)
```

AST · строки 24–27

```
26 Возвращает GDefaultParamsForObject.Find(AssetData.GetScriptStruct()->GetStructPathName())
```

<a id="sym-336396"></a>

## UE::UAF::ISystemBuilder::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/SystemFactory.cpp, строка 33 · function

```
uint64 UE::UAF::ISystemBuilder::GetKey() const
```

AST · строки 33–36

```
35 Возвращает 0
```

<a id="sym-336397"></a>

## UE::UAF::FSystemFactory::BuildSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/SystemFactory.cpp, строка 38 · function

```
const UUAFSystem * UE::UAF::FSystemFactory::BuildSystem(const ISystemBuilder & InBuilder)
```

AST · строки 38–69

```
40 Объявляет — const uint64 Key = InBuilder.GetKey();
41 Если (Key == ISystemBuilder::InvalidKey)
43   Возвращает nullptr
46 Объявляет — auto ProduceSystem = [&InBuilder]() -> TWeakObjectPtr<const UUAFSystem> { FSystemBuilderContext Context; if (InBuilder.Build(Context)) { return Context.Build(); } return nullptr; };
56 Объявляет — TWeakObjectPtr<const UUAFSystem> System;
57 Объявляет — auto ApplyWeakSystem = [&ProduceSystem, &System](TWeakObjectPtr<const UUAFSystem>& InFoundSystem) { if (InFoundSystem.IsStale() || InFoundSystem.Get() == nullptr) { // Found a stale weak ptr, so regenerate (this may be a procedural system or a previously loaded system that has been GCed) InFoundSystem = ProduceSystem(); } System = InFoundSystem; };
67 Вызывает Private::GSystemMap.FindOrProduceAndApplyForWrite(Key, ProduceSystem, ApplyWeakSystem)
68 Возвращает System.Get()
```

<a id="sym-336398"></a>

## UE::UAF::FSystemFactory::BuildSystem::__anon32efd2530102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/SystemFactory.cpp, строка 47 · function

```
TWeakObjectPtr<const UUAFSystem> UE::UAF::FSystemFactory::BuildSystem::__anon32efd2530102()
```

Лямбда AST · строки 47–54

```
46 Захват лямбды — [&InBuilder]
48 Объявляет — FSystemBuilderContext Context;
49 Если (InBuilder.Build(Context))
51   Возвращает Context.Build()
53 Возвращает nullptr
```

<a id="sym-336399"></a>

## UE::UAF::FSystemFactory::BuildSystem::__anon32efd2530202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/SystemFactory.cpp, строка 58 · function

```
UE::UAF::FSystemFactory::BuildSystem::__anon32efd2530202(TWeakObjectPtr<const UUAFSystem>& InFoundSystem)
```

Лямбда AST · строки 58–65

```
57 Захват лямбды — [&ProduceSystem, &System]
59 Если (InFoundSystem.IsStale() || InFoundSystem.Get() == nullptr)
62   Записывает в InFoundSystem значение ProduceSystem()
64 Записывает в System значение InFoundSystem
```

<a id="sym-336400"></a>

## UE::UAF::FSystemFactory::GetDefaultParamsForAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/SystemFactory.cpp, строка 71 · function

```
FUAFSystemFactoryParams UE::UAF::FSystemFactory::GetDefaultParamsForAsset(TConstStructView<FUAFSystemFactoryAsset> Asset)
```

AST · строки 71–86

```
73 Вызывает check(Asset.IsValid())
74 Объявляет — const TPair<FUAFSystemFactoryParams, FParamsInitializer>* ParamsTask = Private::FindSystemParamsForAssetData(Asset);
75 Вызывает checkf(ParamsTask != nullptr, TEXT("Couldn't find UAF system factory params for asset data type %s"), *Asset.GetScriptStruct()->GetStructPathName().ToString())
77 Объявляет — FUAFSystemFactoryParams ParamsCopy = ParamsTask->Key;
78 Если (ParamsCopy.Builder.ComponentStructs.Num() > 0 || ParamsCopy.Builder.VariablesStructs.Num() > 0)
80   Если (ParamsTask->Value)
82     Вызывает ParamsTask->Value(Asset, ParamsCopy)
85 Возвращает ParamsCopy
```

<a id="sym-336401"></a>

## UE::UAF::FSystemFactory::RegisterAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/SystemFactory.cpp, строка 88 · function

```
void UE::UAF::FSystemFactory::RegisterAsset(const TSubScriptStructOf<FUAFSystemFactoryAsset> & ScriptStruct,FUAFSystemFactoryParams && InParams,FParamsInitializer && InInitializer)
```

AST · строки 88–95

```
91 Вызывает checkf(Private::GAllFactoryStructs.Contains(ScriptStruct) == false, TEXT("Attempting to register ScriptStruct %s twice"), *ScriptStruct->GetStructPathName().ToString())
93 Вызывает Private::GDefaultParamsForObject.Add(ScriptStruct->GetStructPathName(), {MoveTemp(InParams), MoveTemp(InInitializer)})
94 Вызывает Private::GAllFactoryStructs.Add(ScriptStruct)
```

<a id="sym-336402"></a>

## UE::UAF::FSystemFactory::GetRegisteredAssetDataTypes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/SystemFactory.cpp, строка 97 · function

```
TConstArrayView<TSubScriptStructOf<FUAFSystemFactoryAsset>> UE::UAF::FSystemFactory::GetRegisteredAssetDataTypes()
```

AST · строки 97–100

```
99 Возвращает Private::GAllFactoryStructs
```

<a id="sym-336403"></a>

## UE::UAF::FSystemFactory::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/SystemFactory.cpp, строка 102 · function

```
void UE::UAF::FSystemFactory::Init()
```

AST · строки 102–105

```
104 Записывает в Private::GSystemFactoryPreExitHandle значение FCoreDelegates::OnEnginePreExit.AddStatic(&FSystemFactory::OnPreExit)
```

<a id="sym-336404"></a>

## UE::UAF::FSystemFactory::Destroy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/SystemFactory.cpp, строка 107 · function

```
void UE::UAF::FSystemFactory::Destroy()
```

AST · строки 107–111

```
109 Вызывает FCoreDelegates::OnEnginePreExit.Remove(Private::GSystemFactoryPreExitHandle)
110 Вызывает Private::GSystemFactoryPreExitHandle.Reset()
```

<a id="sym-336405"></a>

## UE::UAF::FSystemFactory::OnPreExit

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/SystemFactory.cpp, строка 113 · function

```
void UE::UAF::FSystemFactory::OnPreExit()
```

AST · строки 113–118

```
115 Вызывает Private::GSystemMap.Empty()
116 Вызывает Private::GDefaultParamsForObject.Empty()
117 Вызывает Private::GAllFactoryStructs.Empty()
```

<a id="sym-336406"></a>

## UE::UAF::FAssetDataFactory::FindAssetInitializer

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFAssetFactory.cpp, строка 13 · function

```
const FAssetDataFactory::FInitializerInfo * UE::UAF::FAssetDataFactory::FindAssetInitializer(const UClass * Class)
```

AST · строки 13–25

```
15 Вызывает check(Class != nullptr)
16 Объявляет — FInitializerInfo* InitializerInfo;
17 Объявляет — const UClass* SearchClass = Class;
18 Тело цикла — do
20   Записывает в InitializerInfo значение AssetInitializers.Find(SearchClass->GetClassPathName())
21   Записывает в SearchClass значение SearchClass->GetSuperClass()
18 Условие продолжения — (InitializerInfo == nullptr && SearchClass != nullptr)
24 Возвращает InitializerInfo
```

<a id="sym-336407"></a>

## UE::UAF::FAssetDataFactory::RegisterAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFAssetFactory.cpp, строка 27 · function

```
FTopLevelAssetPath UE::UAF::FAssetDataFactory::RegisterAsset(TSubScriptStructOf<FUAFAssetData> AssetDataType,UClass * ObjectClass,FAssetInitializer && Initializer)
```

AST · строки 27–35

```
29 Объявляет — const FTopLevelAssetPath ClassPathName = ObjectClass->GetClassPathName();
30 Вызывает checkf(AssetInitializers.Contains(ClassPathName) == false, TEXT("Attempting to register type %s in UAF::FAssetFactory twice"), *ObjectClass->GetFullName())
32 Вызывает AssetInitializers.Add(ClassPathName, FInitializerInfo(AssetDataType, Initializer))
33 Вызывает AllSupportedObjectClassPaths.Add(ClassPathName)
34 Возвращает ClassPathName
```

<a id="sym-336408"></a>

## UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFAssetFactory.cpp, строка 37 · function

```
TInstancedStruct<FUAFAssetData> UE::UAF::FAssetDataFactory::CreateUAFAssetDataFromObject(const UObject * Object)
```

AST · строки 37–48

```
39 Вызывает check(Object != nullptr)
41 Объявляет — const FInitializerInfo* InitializerInfo = FindAssetInitializer(Object->GetClass());
42 Если (ensureMsgf(InitializerInfo != nullptr, TEXT("Unsupported object type (%s) passed to UAF::FAssetFactory"), *Object->GetClass()->GetFullName()))
44   Возвращает InitializerInfo->Initializer(Object)
47 Возвращает TInstancedStruct<FUAFAssetData>()
```

<a id="sym-336409"></a>

## UE::UAF::FAssetDataFactory::UnregisterAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFAssetFactory.cpp, строка 50 · function

```
void UE::UAF::FAssetDataFactory::UnregisterAsset(const FTopLevelAssetPath & InObjectClassPath)
```

AST · строки 50–58

```
52 Вызывает check(InObjectClassPath.IsValid())
54 Объявляет — int Removed = AssetInitializers.Remove(InObjectClassPath);
55 Вызывает check(Removed > 0)
56 Записывает в Removed значение AllSupportedObjectClassPaths.Remove(InObjectClassPath)
57 Вызывает check(Removed > 0)
```

<a id="sym-336410"></a>

## UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFAssetFactory.cpp, строка 60 · function

```
TArray<UClass * > UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses()
```

AST · строки 60–77

```
62 Объявляет — TSet<UClass*> AllSupportedObjectClasses;
63 Вызывает AllSupportedObjectClasses.Reserve(AllSupportedObjectClassPaths.Num())
64 Перебор — for (const FTopLevelAssetPath& ClassName : AllSupportedObjectClassPaths)
66   Если (UClass* Class = FindObject<UClass>(nullptr, ClassName.ToString()))
68     Вызывает AllSupportedObjectClasses.Add(Class)
71     Объявляет — TArray<UClass*> DerivedClasses;
72     Вызывает GetDerivedClasses(Class, DerivedClasses, /*bRecursive=*/true)
73     Вызывает AllSupportedObjectClasses.Append(DerivedClasses)
76 Возвращает AllSupportedObjectClasses.Array()
```

<a id="sym-336411"></a>

## UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFAssetFactory.cpp, строка 80 · function

```
TArray<UClass * > UE::UAF::FAssetDataFactory::GetRegisteredObjectClasses(TSubScriptStructOf<FUAFAssetData> BaseAssetType)
```

AST · строки 80–100

```
82 Объявляет — TArray<UClass*> CompatibleClasses;
83 Вызывает CompatibleClasses.Reserve(AllSupportedObjectClassPaths.Num())
85 Перебор — for (auto Info : AssetInitializers)
87   Если (Info.Value.AssetDataType->IsChildOf(BaseAssetType.Get()))
89     Если (UClass* Class = FindObject<UClass>(nullptr, Info.Key.ToString()))
91       Вызывает CompatibleClasses.Add(Class)
94       Вызывает GatherDerivedCompatibleObjectClasses(Class, CompatibleClasses)
99 Возвращает CompatibleClasses
```

<a id="sym-336412"></a>

## UE::UAF::FAssetDataFactory::GatherDerivedCompatibleObjectClasses

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFAssetFactory.cpp, строка 102 · function

```
void UE::UAF::FAssetDataFactory::GatherDerivedCompatibleObjectClasses(const UClass * SuperClass,TArray<UClass * > & InOutCompatibleClasses)
```

AST · строки 102–120

```
104 Если (!SuperClass)
106   Завершает вызов без значения
109 Объявляет — TArray<UClass*> DerivedClasses;
110 Вызывает GetDerivedClasses(SuperClass, DerivedClasses, false)
111 Перебор — for (UClass* DerivedClass : DerivedClasses)
114   Если (DerivedClass && !AssetInitializers.Contains(DerivedClass->GetClassPathName()))
116     Вызывает InOutCompatibleClasses.Add(DerivedClass)
117     Вызывает GatherDerivedCompatibleObjectClasses(DerivedClass, InOutCompatibleClasses)
```

<a id="sym-336413"></a>

## FUAFSimpleSystemBuilder::Build

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 12 · function

```
bool FUAFSimpleSystemBuilder::Build(UE::UAF::FSystemBuilderContext & InContext) const
```

AST · строки 12–32

```
14 Объявляет — using namespace UE::UAF;
16 Вызывает InContext.ComponentStructs.Reserve(ComponentStructs.Num())
17 Перебор — for (const TInstancedStruct<FUAFAssetInstanceComponent>& ComponentStruct : ComponentStructs)
19   Вызывает InContext.ComponentStructs.Add(ComponentStruct.GetScriptStruct())
22 Вызывает InContext.VariableStructs.Reserve(VariablesStructs.Num())
23 Перебор — for (const FInstancedStruct& VariablesStruct : VariablesStructs)
25   Вызывает InContext.VariableStructs.Add(VariablesStruct.GetScriptStruct())
28 Вызывает InContext.ReferencedVariableAssets.Append(ReferencedVariableAssets)
29 Вызывает InContext.ReferencedVariableRigVMAssets.Append(ReferencedVariableRigVMAssets)
31 Возвращает true
```

<a id="sym-336414"></a>

## FUAFSimpleSystemBuilder::AddComponentInstancedStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 34 · function

```
void FUAFSimpleSystemBuilder::AddComponentInstancedStruct(TInstancedStruct<FUAFAssetInstanceComponent> && InInstancedStruct)
```

AST · строки 34–53

```
36 Объявляет — using namespace UE::UAF;
38 Объявляет — auto FindExistingStruct = [&InInstancedStruct](const TInstancedStruct<FUAFAssetInstanceComponent>& InExistingStruct) { return InInstancedStruct.GetScriptStruct() == InExistingStruct.GetScriptStruct(); };
43 Если (TInstancedStruct<FUAFAssetInstanceComponent>* ExistingStruct = ComponentStructs.FindByPredicate(FindExistingStruct))
45   Записывает в *ExistingStruct значение InInstancedStruct
47 Иначе
49   Вызывает ComponentStructs.Emplace(MoveTemp(InInstancedStruct))
52 Вызывает InvalidateKey()
```

<a id="sym-336415"></a>

## FUAFSimpleSystemBuilder::AddComponentInstancedStruct::__anonc7c5cda80102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 39 · function

```
FUAFSimpleSystemBuilder::AddComponentInstancedStruct::__anonc7c5cda80102(const TInstancedStruct<FUAFAssetInstanceComponent>& InExistingStruct)
```

Лямбда AST · строки 39–41

```
38 Захват лямбды — [&InInstancedStruct]
40 Возвращает InInstancedStruct.GetScriptStruct() == InExistingStruct.GetScriptStruct()
```

<a id="sym-336416"></a>

## FUAFSimpleSystemBuilder::AddComponentStructView

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 55 · function

```
void FUAFSimpleSystemBuilder::AddComponentStructView(TConstStructView<FUAFAssetInstanceComponent> InStructView)
```

AST · строки 55–74

```
57 Объявляет — using namespace UE::UAF;
59 Объявляет — auto FindExistingStruct = [&InStructView](const TInstancedStruct<FUAFAssetInstanceComponent>& InExistingStruct) { return InStructView.GetScriptStruct() == InExistingStruct.GetScriptStruct(); };
64 Если (TInstancedStruct<FUAFAssetInstanceComponent>* ExistingStruct = ComponentStructs.FindByPredicate(FindExistingStruct))
66   Записывает в *ExistingStruct значение InStructView
68 Иначе
70   Вызывает ComponentStructs.Emplace(InStructView)
73 Вызывает InvalidateKey()
```

<a id="sym-336417"></a>

## FUAFSimpleSystemBuilder::AddComponentStructView::__anonc7c5cda80202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 60 · function

```
FUAFSimpleSystemBuilder::AddComponentStructView::__anonc7c5cda80202(const TInstancedStruct<FUAFAssetInstanceComponent>& InExistingStruct)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [&InStructView]
61 Возвращает InStructView.GetScriptStruct() == InExistingStruct.GetScriptStruct()
```

<a id="sym-336418"></a>

## FUAFSimpleSystemBuilder::AddVariablesInstancedStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 76 · function

```
void FUAFSimpleSystemBuilder::AddVariablesInstancedStruct(FInstancedStruct && InInstancedStruct)
```

AST · строки 76–95

```
78 Объявляет — using namespace UE::UAF;
80 Объявляет — auto FindExistingStruct = [&InInstancedStruct](const FInstancedStruct& InExistingStruct) { return InInstancedStruct.GetScriptStruct() == InExistingStruct.GetScriptStruct(); };
85 Если (FInstancedStruct* ExistingStruct = VariablesStructs.FindByPredicate(FindExistingStruct))
87   Записывает в *ExistingStruct значение InInstancedStruct
89 Иначе
91   Вызывает VariablesStructs.Emplace(MoveTemp(InInstancedStruct))
94 Вызывает InvalidateKey()
```

<a id="sym-336419"></a>

## FUAFSimpleSystemBuilder::AddVariablesInstancedStruct::__anonc7c5cda80302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 81 · function

```
FUAFSimpleSystemBuilder::AddVariablesInstancedStruct::__anonc7c5cda80302(const FInstancedStruct& InExistingStruct)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [&InInstancedStruct]
82 Возвращает InInstancedStruct.GetScriptStruct() == InExistingStruct.GetScriptStruct()
```

<a id="sym-336420"></a>

## FUAFSimpleSystemBuilder::AddVariablesStructView

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 97 · function

```
void FUAFSimpleSystemBuilder::AddVariablesStructView(FConstStructView InStructView)
```

AST · строки 97–116

```
99 Объявляет — using namespace UE::UAF;
101 Объявляет — auto FindExistingStruct = [&InStructView](const FInstancedStruct& InExistingStruct) { return InStructView.GetScriptStruct() == InExistingStruct.GetScriptStruct(); };
106 Если (FInstancedStruct* ExistingStruct = VariablesStructs.FindByPredicate(FindExistingStruct))
108   Записывает в *ExistingStruct значение InStructView
110 Иначе
112   Вызывает VariablesStructs.Emplace(InStructView)
115 Вызывает InvalidateKey()
```

<a id="sym-336421"></a>

## FUAFSimpleSystemBuilder::AddVariablesStructView::__anonc7c5cda80402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 102 · function

```
FUAFSimpleSystemBuilder::AddVariablesStructView::__anonc7c5cda80402(const FInstancedStruct& InExistingStruct)
```

Лямбда AST · строки 102–104

```
101 Захват лямбды — [&InStructView]
103 Возвращает InStructView.GetScriptStruct() == InExistingStruct.GetScriptStruct()
```

<a id="sym-336422"></a>

## FUAFSimpleSystemBuilder::AddVariablesStruct

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 118 · function

```
void FUAFSimpleSystemBuilder::AddVariablesStruct(const TObjectPtr<const UScriptStruct> & InScriptStruct)
```

AST · строки 118–138

```
120 Объявляет — using namespace UE::UAF;
122 Объявляет — auto FindExistingStruct = [&InScriptStruct](const FInstancedStruct& InExistingStruct) { return InScriptStruct == InExistingStruct.GetScriptStruct(); };
127 Если (FInstancedStruct* ExistingStruct = VariablesStructs.FindByPredicate(FindExistingStruct))
130   Завершает вызов без значения
133 Объявляет — FInstancedStruct DefaultInstance;
134 Вызывает DefaultInstance.InitializeAs(InScriptStruct)
135 Вызывает VariablesStructs.Emplace(DefaultInstance)
137 Вызывает InvalidateKey()
```

<a id="sym-336423"></a>

## FUAFSimpleSystemBuilder::AddVariablesStruct::__anonc7c5cda80502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 123 · function

```
FUAFSimpleSystemBuilder::AddVariablesStruct::__anonc7c5cda80502(const FInstancedStruct& InExistingStruct)
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [&InScriptStruct]
124 Возвращает InScriptStruct == InExistingStruct.GetScriptStruct()
```

<a id="sym-336424"></a>

## FUAFSimpleSystemBuilder::AddVariablesRigVMAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 140 · function

```
void FUAFSimpleSystemBuilder::AddVariablesRigVMAsset(const TScriptInterface<const IRigVMRuntimeAssetInterface> & RigVMAssetInterface)
```

AST · строки 140–144

```
142 Вызывает ReferencedVariableRigVMAssets.Add(RigVMAssetInterface)
143 Вызывает InvalidateKey()
```

<a id="sym-336425"></a>

## FUAFSimpleSystemBuilder::AddVariablesAsset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 146 · function

```
void FUAFSimpleSystemBuilder::AddVariablesAsset(const TObjectPtr<const UUAFRigVMAsset> & UAFAsset)
```

AST · строки 146–150

```
148 Вызывает ReferencedVariableAssets.Add(UAFAsset)
149 Вызывает InvalidateKey()
```

<a id="sym-336426"></a>

## FUAFSimpleSystemBuilder::RecalculateKey

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSimpleSystemBuilder.cpp, строка 152 · function

```
uint64 FUAFSimpleSystemBuilder::RecalculateKey() const
```

AST · строки 152–189

```
154 Объявляет — FXxHash64Builder Hash;
156 Объявляет — const int32 NumComponents = ComponentStructs.Num();
157 Вызывает Hash.Update(&NumComponents, sizeof(NumComponents))
158 Перебор — for (const TInstancedStruct<FUAFAssetInstanceComponent>& ComponentStruct : ComponentStructs)
160   Объявляет — const UScriptStruct* Struct = ComponentStruct.GetScriptStruct();
161   Вызывает Hash.Update(&Struct, sizeof(Struct))
164 Объявляет — const int32 NumVariables = VariablesStructs.Num();
165 Вызывает Hash.Update(&NumVariables, sizeof(NumVariables))
166 Перебор — for (const FInstancedStruct& VariablesStruct : VariablesStructs)
168   Объявляет — const UScriptStruct* Struct = VariablesStruct.GetScriptStruct();
169   Вызывает Hash.Update(&Struct, sizeof(Struct))
172 Объявляет — const int32 NumReferencedVariableAssets = ReferencedVariableAssets.Num();
173 Вызывает Hash.Update(&NumReferencedVariableAssets, sizeof(NumReferencedVariableAssets))
174 Перебор — for (TObjectPtr<const UUAFRigVMAsset> ReferencedVariableAsset : ReferencedVariableAssets)
176   Объявляет — uint64 ObjHash = GetTypeHash(ReferencedVariableAsset);
177   Вызывает Hash.Update(&ObjHash, sizeof(ObjHash))
180 Объявляет — const int32 NumReferencedVariableRigVMAssets = ReferencedVariableRigVMAssets.Num();
181 Вызывает Hash.Update(&NumReferencedVariableRigVMAssets, sizeof(NumReferencedVariableRigVMAssets))
182 Перебор — for (const TScriptInterface<const IRigVMRuntimeAssetInterface>& ReferencedVariableRigVMAsset : ReferencedVariableRigVMAssets)
184   Объявляет — uint64 ObjHash = GetTypeHash(ReferencedVariableRigVMAsset);
185   Вызывает Hash.Update(&ObjHash, sizeof(ObjHash))
188 Возвращает Hash.Finalize().Hash
```

<a id="sym-336427"></a>

## FUAFSystemBuilder::GetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSystemBuilder.cpp, строка 7 · function

```
uint64 FUAFSystemBuilder::GetKey() const
```

AST · строки 7–14

```
9 Если (CachedKey == UE::UAF::ISystemBuilder::InvalidKey)
11   Записывает в CachedKey значение RecalculateKey()
13 Возвращает CachedKey
```

<a id="sym-336428"></a>

## FUAFSystemFactoryParams::InitializeInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSystemFactoryParams.cpp, строка 8 · function

```
void FUAFSystemFactoryParams::InitializeInstance(FUAFAssetInstance & InInstance) const
```

AST · строки 8–33

```
10 Перебор — for (const TInstancedStruct<FUAFAssetInstanceComponent>& ComponentStruct : Builder.ComponentStructs)
12   Объявляет — FUAFAssetInstanceComponent* Component = InInstance.TryGetComponent(ComponentStruct.GetScriptStruct());
13   Если (ensure(Component != nullptr))
15     Вызывает ComponentStruct.GetScriptStruct()->CopyScriptStruct(Component, ComponentStruct.GetMemory())
19 Перебор — for (const FInstancedStruct& VariablesStruct : Builder.VariablesStructs)
21   Вызывает InInstance.AccessVariablesStruct(VariablesStruct.GetScriptStruct(), [&VariablesStruct](FStructView InStructView) { check(VariablesStruct.GetScriptStruct() == InStructView.GetScriptStruct()); InStructView.GetScriptStruct()->CopyScriptStruct(InStructView.GetMemory(), VariablesStruct.GetMemory()); })
28 Объявляет — const UE::UAF::FInstanceTaskContext TaskContext(InInstance);
29 Перебор — for (const UE::UAF::FInstanceTask& InitializeTask : InitializeTasks)
31   Вызывает InitializeTask(TaskContext)
```

<a id="sym-336429"></a>

## FUAFSystemFactoryParams::InitializeInstance::__anon06f9b7f30102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSystemFactoryParams.cpp, строка 22 · function

```
FUAFSystemFactoryParams::InitializeInstance::__anon06f9b7f30102(FStructView InStructView)
```

Лямбда AST · строки 22–25

```
21 Захват лямбды — [&VariablesStruct]
23 Вызывает check(VariablesStruct.GetScriptStruct() == InStructView.GetScriptStruct())
24 Вызывает InStructView.GetScriptStruct()->CopyScriptStruct(InStructView.GetMemory(), VariablesStruct.GetMemory())
```

<a id="sym-336430"></a>

## FUAFSystemFactoryParams::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Factory/UAFSystemFactoryParams.cpp, строка 35 · function

```
void FUAFSystemFactoryParams::Reset()
```

AST · строки 35–39

```
37 Вызывает Builder.Reset()
38 Вызывает InitializeTasks.Empty()
```

<a id="sym-336431"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 23 · prototype

```
DEFINE_STAT(STAT_AnimNext_GenerateReferencePose)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336432"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 24 · prototype

```
DEFINE_STAT(STAT_AnimNext_RemapPose_FromAnimBP)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336433"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 25 · prototype

```
DEFINE_STAT(STAT_AnimNext_RemapPose_ToAnimBP)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336434"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 26 · prototype

```
DEFINE_STAT(STAT_AnimNext_RemapPose_ToLocalTransforms)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336435"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 27 · prototype

```
DEFINE_STAT(STAT_AnimNext_ConvertLocalSpaceToComponentSpace)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336436"></a>

## UE::UAF::FCompareBoneIndexType::operator ()

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 37 · function

```
bool UE::UAF::FCompareBoneIndexType::operator ()(const FBoneIndexType & A,const FBoneIndexType & B) const
```

Результат определяет оператор < для левого операнда A и правого операнда B.

AST · строки 37–40

```
39 Возвращает A < B
```

<a id="sym-336437"></a>

## UE::UAF::FGenerationTools::GenerateReferencePose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 44 · function

```
bool UE::UAF::FGenerationTools::GenerateReferencePose(const USkeletalMeshComponent * SkeletalMeshComponent,USkeletalMesh * SkeletalMesh,FReferencePose & OutAnimationReferencePose)
```

AST · строки 44–266

```
48 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_GenerateReferencePose)
50 Объявляет — using namespace UE::UAF;
52 Объявляет — bool ReferencePoseGenerated = false;
54 Если (SkeletalMesh == nullptr)
56   Возвращает false
59 Вызывает UE_LOGF(LogAnimGenerationTools, VeryVerbose, "Generating CanonicalBoneSet for SkeletalMesh %ls.", *SkeletalMesh->GetPathName())
61 Объявляет — const FSkeletalMeshRenderData* SkelMeshRenderData = (SkeletalMeshComponent != nullptr) ? SkeletalMeshComponent->GetSkeletalMeshRenderData() : SkeletalMesh->GetResourceForRendering();
65 Если (!SkelMeshRenderData)
67   Вызывает UE_LOGF(LogAnimGenerationTools, Warning, "Error generating CanonicalBoneSet for SkeletalMesh %ls. No SkeletalMeshRenderData.", *SkeletalMesh->GetPathName())
68   Возвращает false
71 Объявляет — const TIndirectArray<FSkeletalMeshLODRenderData>& LODRenderData = SkelMeshRenderData->LODRenderData;
72 Объявляет — const int32 NumLODs = LODRenderData.Num();
74 Объявляет — TArray<FGenerationLODData> GenerationLODData;
75 Вызывает GenerationLODData.Reserve(NumLODs)
76 Вызывает GenerationLODData.AddDefaulted(NumLODs)
78 Объявляет — TArray<FGenerationLODData> ComponentSpaceGenerationLODData;
79 Вызывает ComponentSpaceGenerationLODData.Reserve(NumLODs)
80 Вызывает ComponentSpaceGenerationLODData.AddDefaulted(NumLODs)
82 Если (NumLODs > 0)
85   Объявляет — TArray<FBoneIndexType>& RequiredBones_LOD0 = GenerationLODData[0].RequiredBones;
87   Объявляет — constexpr int32 LOD0Index = 0;
88   Вызывает GenerateRawLODData(SkeletalMeshComponent, SkeletalMesh, LOD0Index, LODRenderData, RequiredBones_LOD0, ComponentSpaceGenerationLODData[LOD0Index].RequiredBones)
91   Объявляет — constexpr int32 StartLOD = 1;
92   Вызывает GenerateLODData(SkeletalMeshComponent, SkeletalMesh, StartLOD, NumLODs, LODRenderData, RequiredBones_LOD0, GenerationLODData, ComponentSpaceGenerationLODData)
95   Вызывает FixLODRequiredBones(NumLODs, SkeletalMesh, GenerationLODData, ComponentSpaceGenerationLODData)
98   Объявляет — bool bCanGenerateSingleBonesList = CheckSkeletalAllMeshSocketsAlwaysAnimate(SkeletalMesh);
100   Если (bCanGenerateSingleBonesList)
102     Объявляет — TArray<FBoneIndexType> LODBoneIndexToMeshBoneIndexMap;
103     Объявляет — TArray<FBoneIndexType> ComponentSpaceOrderedBoneList;
105     Если (bCanGenerateSingleBonesList)
107       Обновляет bCanGenerateSingleBonesList операцией &= с GenerateOrderedBoneList(SkeletalMesh, GenerationLODData, LODBoneIndexToMeshBoneIndexMap)
112     Если (bCanGenerateSingleBonesList)
114       Объявляет — const USkeleton* Skeleton = SkeletalMesh->GetSkeleton();
116       Записывает в OutAnimationReferencePose.GenerationFlags значение EReferencePoseGenerationFlags::FastPath
117       Записывает в OutAnimationReferencePose.SkeletalMeshComponent значение SkeletalMeshComponent
118       Записывает в OutAnimationReferencePose.SkeletalMesh значение SkeletalMesh
119       Записывает в OutAnimationReferencePose.Skeleton значение Skeleton
121       Объявляет — TArray<int32> LODNumBones;
122       Вызывает LODNumBones.Reset(NumLODs)
123       Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
125         Вызывает LODNumBones.Add(GenerationLODData[LODIndex].RequiredBones.Num())
129       Объявляет — const FSkeletonToMeshLinkup& LinkupTable = const_cast<USkeleton*>(Skeleton)->FindOrAddMeshLinkupData(SkeletalMesh);
132       Объявляет — const int32 NumSkelBones = Skeleton->GetReferenceSkeleton().GetNum();
133       Объявляет — const int32 NumMeshBones = SkeletalMesh->GetRefSkeleton().GetNum();
134       Объявляет — const int32 NumOrderedBones = LODBoneIndexToMeshBoneIndexMap.Num();
136       Объявляет — TArray<FBoneIndexType> SkeletonBoneIndexToLODBoneIndexMap;
137       Объявляет — TArray<FBoneIndexType> MeshBoneIndexToLODBoneIndexMap;
138       Объявляет — TArray<FBoneIndexType> LODBoneIndexToSkeletonBoneIndexMap;
139       Объявляет — TMap<FName, FBoneIndexType> BoneNameToLODIndexMap;
140       Объявляет — TArray<FBoneIndexType> MeshBoneIndexToLODBoneIndex;
141       Вызывает SkeletonBoneIndexToLODBoneIndexMap.Init(INDEX_NONE, NumSkelBones)
142       Вызывает MeshBoneIndexToLODBoneIndexMap.Init(INDEX_NONE, NumMeshBones)
143       Вызывает LODBoneIndexToSkeletonBoneIndexMap.Init(INDEX_NONE, NumOrderedBones)
144       Вызывает BoneNameToLODIndexMap.Reserve(NumOrderedBones)
145       Вызывает MeshBoneIndexToLODBoneIndex.Init(INDEX_NONE, NumMeshBones)
147       Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumOrderedBones; ++LODBoneIndex)
150         Объявляет — const FMeshPoseBoneIndex MeshBoneIndex(LODBoneIndexToMeshBoneIndexMap[LODBoneIndex]);
153         Объявляет — FSkeletonPoseBoneIndex SkeletonBoneIndex(INDEX_NONE);
154         Если (LinkupTable.MeshToSkeletonTable.IsValidIndex(MeshBoneIndex.GetInt()))
156           Записывает в SkeletonBoneIndex значение FSkeletonPoseBoneIndex(LinkupTable.MeshToSkeletonTable[MeshBoneIndex.GetInt()])
159         Если (SkeletonBoneIndexToLODBoneIndexMap.IsValidIndex(SkeletonBoneIndex.GetInt()))
161           Записывает в SkeletonBoneIndexToLODBoneIndexMap[static_cast<FBoneIndexType>(SkeletonBoneIndex.GetInt())] значение LODBoneIndex
162           Записывает в LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex] значение static_cast<FBoneIndexType>(SkeletonBoneIndex.GetInt())
164         Иначе
166           Записывает в LODBoneIndexToSkeletonBoneIndexMap[LODBoneIndex] значение INDEX_NONE
169         Если (MeshBoneIndexToLODBoneIndexMap.IsValidIndex(MeshBoneIndex.GetInt()))
171           Записывает в MeshBoneIndexToLODBoneIndexMap[static_cast<FBoneIndexType>(MeshBoneIndex.GetInt())] значение LODBoneIndex
174         Объявляет — FName BoneName = SkeletalMesh->GetRefSkeleton().GetBoneName(MeshBoneIndex.GetInt());
175         Если (BoneName.IsValid())
177           Вызывает BoneNameToLODIndexMap.Add(BoneName, LODBoneIndex)
180         Записывает в MeshBoneIndexToLODBoneIndex[MeshBoneIndex.GetInt()] значение LODBoneIndex
183       Объявляет — const FReferenceSkeleton& RefSkeleton = SkeletalMesh->GetRefSkeleton();
185       Объявляет — TArray<FBoneIndexType> LODBoneIndexToParentLODBoneIndexMap;
186       Вызывает LODBoneIndexToParentLODBoneIndexMap.Init(INDEX_NONE, NumOrderedBones)
188       Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumOrderedBones; ++LODBoneIndex)
190         Объявляет — const int32 MeshBoneIndex = LODBoneIndexToMeshBoneIndexMap[LODBoneIndex];
191         Объявляет — const int32 ParentMeshBoneIndex = RefSkeleton.GetParentIndex(MeshBoneIndex);
192         Объявляет — const int32 ParentLODBoneIndex = ParentMeshBoneIndex != INDEX_NONE ? MeshBoneIndexToLODBoneIndex[ParentMeshBoneIndex] : INDEX_NONE;
194         Записывает в LODBoneIndexToParentLODBoneIndexMap[LODBoneIndex] значение ParentLODBoneIndex
197       Объявляет — UE::Anim::FBulkCurveFlags CurveFlags;
198       Вызывает Skeleton->ForEachCurveMetaData([&CurveFlags](const FName& InCurveName, const FCurveMetaData& InMetaData) { UE::Anim::ECurveElementFlags Flags = UE::Anim::ECurveElementFlags::None; if (InMetaData.Type.bMaterial) { Flags |= UE::Anim::ECurveElementFlags::Material; } if (InMetaData.Type.bMorphtarget) { Flags |= UE::Anim::ECurveElementFlags::MorphTarget; } if (Flags != UE::Anim::ECurveElementFlags::None) { // Add curve with any relevant flags to bulk flags CurveFlags.Add(InCurveName, Flags); } })
220       Если (const UAnimCurveMetaData* MetaDataUserData = SkeletalMesh->GetAssetUserData<UAnimCurveMetaData>())
222         Объявляет — UE::Anim::FBulkCurveFlags MeshCurveFlags;
225         Вызывает MetaDataUserData->ForEachCurveMetaData([&MeshCurveFlags](FName InCurveName, const FCurveMetaData& InCurveMetaData) { UE::Anim::ECurveElementFlags Flags = UE::Anim::ECurveElementFlags::None; if (InCurveMetaData.Type.bMaterial) { Flags |= UE::Anim::ECurveElementFlags::Material; } if (InCurveMetaData.Type.bMorphtarget) { Flags |= UE::Anim::ECurveElementFlags::MorphTarget; } if (Flags != UE::Anim::ECurveElementFlags::None) { MeshCurveFlags.Add(InCurveName, Flags); } })
245         Вызывает UE::Anim::FNamedValueArrayUtils::Union(CurveFlags, MeshCurveFlags)
248       Вызывает OutAnimationReferencePose.Initialize( RefSkeleton, { LODBoneIndexToParentLODBoneIndexMap }, { LODBoneIndexToMeshBoneIndexMap }, { LODBoneIndexToSkeletonBoneIndexMap }, { SkeletonBoneIndexToLODBoneIndexMap }, { MeshBoneIndexToLODBoneIndexMap }, LODNumBones, BoneNameToLODIndexMap, CurveFlags, bCanGenerateSingleBonesList)
260       Записывает в ReferencePoseGenerated значение true
265 Возвращает ReferencePoseGenerated
```

<a id="sym-336438"></a>

## UE::UAF::FGenerationTools::GenerateReferencePose::__anonc7a4428c0102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 199 · function

```
UE::UAF::FGenerationTools::GenerateReferencePose::__anonc7a4428c0102(const FName& InCurveName, const FCurveMetaData& InMetaData)
```

Лямбда AST · строки 199–217

```
198 Захват лямбды — [&CurveFlags]
200 Объявляет — UE::Anim::ECurveElementFlags Flags = UE::Anim::ECurveElementFlags::None;
202 Если (InMetaData.Type.bMaterial)
204   Обновляет Flags операцией |= с UE::Anim::ECurveElementFlags::Material
207 Если (InMetaData.Type.bMorphtarget)
209   Обновляет Flags операцией |= с UE::Anim::ECurveElementFlags::MorphTarget
212 Если (Flags != UE::Anim::ECurveElementFlags::None)
215   Вызывает CurveFlags.Add(InCurveName, Flags)
```

<a id="sym-336439"></a>

## UE::UAF::FGenerationTools::GenerateReferencePose::__anonc7a4428c0202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 226 · function

```
UE::UAF::FGenerationTools::GenerateReferencePose::__anonc7a4428c0202(FName InCurveName, const FCurveMetaData& InCurveMetaData)
```

Лямбда AST · строки 226–243

```
225 Захват лямбды — [&MeshCurveFlags]
227 Объявляет — UE::Anim::ECurveElementFlags Flags = UE::Anim::ECurveElementFlags::None;
229 Если (InCurveMetaData.Type.bMaterial)
231   Обновляет Flags операцией |= с UE::Anim::ECurveElementFlags::Material
234 Если (InCurveMetaData.Type.bMorphtarget)
236   Обновляет Flags операцией |= с UE::Anim::ECurveElementFlags::MorphTarget
239 Если (Flags != UE::Anim::ECurveElementFlags::None)
241   Вызывает MeshCurveFlags.Add(InCurveName, Flags)
```

<a id="sym-336440"></a>

## UE::UAF::FGenerationTools::GenerateRawLODData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 268 · function

```
void UE::UAF::FGenerationTools::GenerateRawLODData(const USkeletalMeshComponent * SkeletalMeshComponent,const USkeletalMesh * SkeletalMesh,const int32 LODIndex,const TIndirectArray<FSkeletalMeshLODRenderData> & LODRenderData,TArray<FBoneIndexType> & OutRequiredBones,TArray<FBoneIndexType> & OutFillComponentSpaceTransformsRequiredBones)
```

AST · строки 268–324

```
275 Объявляет — const FSkeletalMeshLODRenderData& LODModel = LODRenderData[LODIndex];
277 Если (LODRenderData[LODIndex].RequiredBones.Num() > 0)
280   Записывает в OutRequiredBones значение LODModel.RequiredBones
283   Вызывает USkeletalMeshComponent::GetRequiredVirtualBones(SkeletalMesh, OutRequiredBones)
286   Объявляет — const UPhysicsAsset* const PhysicsAsset = SkeletalMeshComponent != nullptr ? SkeletalMeshComponent->GetPhysicsAsset() : SkeletalMesh->GetPhysicsAsset();
289   Если (PhysicsAsset)
291     Вызывает USkeletalMeshComponent::GetPhysicsRequiredBones(SkeletalMesh, PhysicsAsset, OutRequiredBones)
297   Если (SkeletalMeshComponent != nullptr)
299     Вызывает USkeletalMeshComponent::ExcludeHiddenBones(SkeletalMeshComponent, SkeletalMesh, OutRequiredBones)
304   Объявляет — TArray<FBoneIndexType> NeededBonesForFillComponentSpaceTransforms;
305   Вызывает USkeletalMeshComponent::GetSocketRequiredBones(SkeletalMesh, OutRequiredBones, NeededBonesForFillComponentSpaceTransforms)
308   Если (SkeletalMeshComponent != nullptr)
310     Вызывает USkeletalMeshComponent::GetShadowShapeRequiredBones(SkeletalMeshComponent, OutRequiredBones)
315   Вызывает FAnimationRuntime::EnsureParentsPresent(OutRequiredBones, SkeletalMesh->GetRefSkeleton())
317   Вызывает OutFillComponentSpaceTransformsRequiredBones.Reset(OutRequiredBones.Num() + NeededBonesForFillComponentSpaceTransforms.Num())
318   Записывает в OutFillComponentSpaceTransformsRequiredBones значение OutRequiredBones
320   Вызывает NeededBonesForFillComponentSpaceTransforms.Sort()
321   Вызывает USkeletalMeshComponent::MergeInBoneIndexArrays(OutFillComponentSpaceTransformsRequiredBones, NeededBonesForFillComponentSpaceTransforms)
322   Вызывает FAnimationRuntime::EnsureParentsPresent(OutFillComponentSpaceTransformsRequiredBones, SkeletalMesh->GetRefSkeleton())
```

<a id="sym-336441"></a>

## UE::UAF::FGenerationTools::GenerateLODData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 326 · function

```
void UE::UAF::FGenerationTools::GenerateLODData(const USkeletalMeshComponent * SkeletalMeshComponent,const USkeletalMesh * SkeletalMesh,const int32 StartLOD,const int32 NumLODs,const TIndirectArray<FSkeletalMeshLODRenderData> & LODRenderData,const TArray<FBoneIndexType> & RequiredBones_LOD0,TArray<FGenerationLODData> & GenerationLODData,TArray<FGenerationLODData> & GenerationComponentSpaceLODData)
```

AST · строки 326–346

```
335 Цикл — for (int32 LODIndex = StartLOD; LODIndex < NumLODs; ++LODIndex)
337   Объявляет — TArray<FBoneIndexType>& RequiredBones = GenerationLODData[LODIndex].RequiredBones;
338   Объявляет — TArray<FBoneIndexType>& RequiredComponentSpaceBones = GenerationComponentSpaceLODData[LODIndex].RequiredBones;
339   Вызывает GenerateRawLODData(SkeletalMeshComponent, SkeletalMesh, LODIndex, LODRenderData, RequiredBones, RequiredComponentSpaceBones)
341   Объявляет — const int32 ParentLODIndex = LODIndex - 1;
343   Вызывает CalculateDifferenceFromParentLOD(LODIndex, GenerationLODData)
344   Вызывает CalculateDifferenceFromParentLOD(LODIndex, GenerationComponentSpaceLODData)
```

<a id="sym-336442"></a>

## UE::UAF::FGenerationTools::CalculateDifferenceFromParentLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 349 · function

```
void UE::UAF::FGenerationTools::CalculateDifferenceFromParentLOD(int32 LODIndex,TArray<FGenerationLODData> & GenerationLODData)
```

AST · строки 349–362

```
351 Объявляет — const int32 ParentLODIndex = LODIndex - 1;
353 Объявляет — const TArray<FBoneIndexType>& RequiredBones_LOD0 = GenerationLODData[0].RequiredBones;
354 Объявляет — const TArray<FBoneIndexType>& RequiredBones = GenerationLODData[LODIndex].RequiredBones;
355 Объявляет — const TArray<FBoneIndexType>& RequiredBones_ParentLOD = GenerationLODData[ParentLODIndex].RequiredBones;
357 Объявляет — TArray<FBoneIndexType>& ExcludedBonesFromLOD0 = GenerationLODData[LODIndex].ExcludedBones;
358 Объявляет — TArray<FBoneIndexType>& ExcludedBonesFromPrevLOD = GenerationLODData[LODIndex].ExcludedBonesFromPrevLOD;
360 Вызывает DifferenceBoneIndexArrays(RequiredBones_LOD0, RequiredBones, ExcludedBonesFromLOD0)
361 Вызывает DifferenceBoneIndexArrays(RequiredBones_ParentLOD, RequiredBones, ExcludedBonesFromPrevLOD)
```

<a id="sym-336443"></a>

## UE::UAF::GetBoneNameSafe

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 364 · function

```
FString UE::UAF::GetBoneNameSafe(const USkeletalMesh * SkeletalMesh,const uint32 BoneIndex)
```

AST · строки 364–377

```
366 Объявляет — FString BoneName;
368 Если (const USkeleton* Skeleton = SkeletalMesh->GetSkeleton())
370   Если (Skeleton->GetReferenceSkeleton().IsValidIndex(BoneIndex))
372     Записывает в BoneName значение Skeleton->GetReferenceSkeleton().GetBoneName(BoneIndex).ToString()
376 Возвращает BoneName
```

<a id="sym-336444"></a>

## UE::UAF::FGenerationTools::FixLODRequiredBones

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 379 · function

```
void UE::UAF::FGenerationTools::FixLODRequiredBones(const int32 NumLODs,const USkeletalMesh * SkeletalMesh,TArray<FGenerationLODData> & GenerationLODData,TArray<FGenerationLODData> & GenerationComponentSpaceLODData)
```

AST · строки 379–431

```
384 Объявляет — TArray<FBoneIndexType> MissingBones;
386 Цикл — for (int32 LODIndex = NumLODs - 1; LODIndex > 0; --LODIndex)
388   Вызывает MissingBones.Reset()
390   Объявляет — FGenerationLODData& LODData = GenerationLODData[LODIndex];
391   Объявляет — FGenerationLODData& PrevLODData = GenerationLODData[LODIndex - 1];
395   Перебор — for (FBoneIndexType BoneIdx : LODData.RequiredBones)
397     Если (!PrevLODData.RequiredBones.Contains(BoneIdx))
399       Вызывает MissingBones.Add(BoneIdx)
401       Вызывает UE_LOGF(LogAnimGenerationTools, Warning, "SkeletalMesh LOD %d does not contain bone [%ls] required by LOD %d. Please update the skeletal mesh asset [%ls] or its corresponding LOD settings asset." , LODIndex - 1 , *GetBoneNameSafe(SkeletalMesh, BoneIdx) , LODIndex , *SkeletalMesh->GetPathName())
409   Если (MissingBones.Num() > 0)
411     Объявляет — FGenerationLODData& ComponentSpacePrevLODData = GenerationLODData[LODIndex - 1];
413     Вызывает USkeletalMeshComponent::MergeInBoneIndexArrays(PrevLODData.RequiredBones, MissingBones)
414     Вызывает USkeletalMeshComponent::MergeInBoneIndexArrays(ComponentSpacePrevLODData.RequiredBones, MissingBones)
416     Если (LODIndex > 1)
418       Объявляет — const int32 NumElem = MissingBones.Num();
419       Цикл — for (int32 i = NumElem - 1; i >= 0; --i)
421         Объявляет — const FBoneIndexType BoneIndex = MissingBones[i];
423         Вызывает PrevLODData.ExcludedBones.Remove(BoneIndex)
424         Вызывает PrevLODData.ExcludedBonesFromPrevLOD.Remove(BoneIndex)
425         Вызывает ComponentSpacePrevLODData.ExcludedBones.Remove(BoneIndex)
426         Вызывает ComponentSpacePrevLODData.ExcludedBonesFromPrevLOD.Remove(BoneIndex)
```

<a id="sym-336445"></a>

## UE::UAF::FGenerationTools::CheckExcludedBones

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 433 · function

```
bool UE::UAF::FGenerationTools::CheckExcludedBones(const int32 NumLODs,const TArray<FGenerationLODData> & GenerationLODData,const USkeletalMesh * SkeletalMesh)
```

AST · строки 433–463

```
437 Объявляет — bool bCanGenerateSingleBonesList = true;
439 Цикл — for (int32 LODIndex = NumLODs - 1; LODIndex >= 1; --LODIndex)
441   Объявляет — const FGenerationLODData& LODData = GenerationLODData[LODIndex];
442   Объявляет — const FGenerationLODData& PrevLODData = GenerationLODData[LODIndex - 1];
444   Объявляет — const bool bPrevSmaller = (PrevLODData.ExcludedBones.Num() <= LODData.ExcludedBones.Num());
445   Если (bPrevSmaller == false)
447     Записывает в bCanGenerateSingleBonesList значение false
448     Вызывает UE_LOGF(LogAnimGenerationTools, Warning, "SkeletalMesh %ls canonical ordered bone set can not be stored as single bones list. LOD %d does not contain all the bones of LOD %d", *SkeletalMesh->GetPathName(), LODIndex, LODIndex - 1)
449     Выходит из ближайшего цикла или switch — break;
452   Цикл — for (TArray<FBoneIndexType>::TConstIterator LODExcludedBonesIt(PrevLODData.ExcludedBones); LODExcludedBonesIt; ++LODExcludedBonesIt)
454     Если (LODData.ExcludedBones.Contains(*LODExcludedBonesIt) == false)
456       Записывает в bCanGenerateSingleBonesList значение false
457       Вызывает UE_LOGF(LogAnimGenerationTools, Warning, "SkeletalMesh %ls canonical ordered bone set can not be stored in LOD order. LOD %d does not contain all the bones of LOD %d, like e.g. '%ls'.", *SkeletalMesh->GetPathName(), LODIndex, LODIndex - 1, *GetBoneNameSafe(SkeletalMesh, *LODExcludedBonesIt))
458       Выходит из ближайшего цикла или switch — break;
462 Возвращает bCanGenerateSingleBonesList
```

<a id="sym-336446"></a>

## UE::UAF::FGenerationTools::GenerateOrderedBoneList

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 465 · function

```
bool UE::UAF::FGenerationTools::GenerateOrderedBoneList(const USkeletalMesh * SkeletalMesh,TArray<FGenerationLODData> & GenerationLODData,TArray<FBoneIndexType> & OrderedBoneList)
```

AST · строки 465–518

```
469 Объявляет — bool bCanFastPath = true;
471 Записывает в OrderedBoneList значение GenerationLODData[0].RequiredBones
473 Объявляет — const int32 NumLODs = GenerationLODData.Num();
476 Цикл — for (int32 LODIndex = 1; LODIndex < NumLODs; ++LODIndex)
478   Объявляет — const TArray<FBoneIndexType>& ExcludedBonesFromPrevLOD = GenerationLODData[LODIndex].ExcludedBonesFromPrevLOD;
480   Объявляет — const int32 NumExcludedBones = ExcludedBonesFromPrevLOD.Num();
481   Цикл — for (int i = NumExcludedBones - 1; i >= 0; --i)
483     Вызывает OrderedBoneList.Remove(ExcludedBonesFromPrevLOD[i])
488 Цикл — for (int32 LODIndex = NumLODs - 1; LODIndex > 0; --LODIndex)
490   Цикл — for (TArray<FBoneIndexType>::TConstIterator SetIt(GenerationLODData[LODIndex].ExcludedBonesFromPrevLOD); SetIt; ++SetIt)
492     Вызывает OrderedBoneList.Add(*SetIt)
497 Объявляет — const int NumBones = OrderedBoneList.Num();
498 Цикл — for (int i = 0; i < NumBones; ++i)
500   Объявляет — const FBoneIndexType BoneIndex = OrderedBoneList[i];
501   Объявляет — const int32 BoneIndexParentIndex = SkeletalMesh->GetRefSkeleton().GetParentIndex(BoneIndex);
503   Если (BoneIndexParentIndex >= 0)
505     Объявляет — int32 ParentIndexAtOrderedBoneList = -1;
506     Вызывает OrderedBoneList.Find(BoneIndexParentIndex, ParentIndexAtOrderedBoneList)
508     Если (ParentIndexAtOrderedBoneList >= i)
510       Записывает в bCanFastPath значение false
511       Вызывает UE_LOGF(LogAnimGenerationTools, Warning, "Warning : SkeletalMesh [%ls] has an invalid LOD setup.", *SkeletalMesh->GetPathName())
512       Выходит из ближайшего цикла или switch — break;
517 Возвращает bCanFastPath
```

<a id="sym-336447"></a>

## UE::UAF::FGenerationTools::DifferenceBoneIndexArrays

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 524 · function

```
void UE::UAF::FGenerationTools::DifferenceBoneIndexArrays(const TArray<FBoneIndexType> & A,const TArray<FBoneIndexType> & B,TArray<FBoneIndexType> & Output)
```

AST · строки 524–560

```
526 Объявляет — int32 APos = 0;
527 Объявляет — int32 BPos = 0;
529 Цикл с условием — while (APos < A.Num())
532   Если (BPos < B.Num())
535     Если (A[APos] < B[BPos])
537       Вызывает Output.Add(A[APos])
538       Операция — APos++
542     Иначе
542       Если (A[APos] == B[BPos])
544         Операция — APos++
545         Операция — BPos++
548       Иначе
550         Операция — BPos++
554   Иначе
556     Вызывает Output.Add(A[APos])
557     Операция — APos++
```

<a id="sym-336448"></a>

## UE::UAF::FGenerationTools::CheckSkeletalAllMeshSocketsAlwaysAnimate

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 562 · function

```
bool UE::UAF::FGenerationTools::CheckSkeletalAllMeshSocketsAlwaysAnimate(const USkeletalMesh * SkeletalMesh)
```

AST · строки 562–581

```
564 Объявляет — bool bAllSocketsAlwaysAnimate = true;
566 Объявляет — TArray<USkeletalMeshSocket*> ActiveSocketList = SkeletalMesh->GetActiveSocketList();
567 Перебор — for (const USkeletalMeshSocket* Socket : ActiveSocketList)
569   Объявляет — const int32 BoneIndex = SkeletalMesh->GetRefSkeleton().FindBoneIndex(Socket->BoneName);
570   Если (BoneIndex != INDEX_NONE)
572     Если (Socket->bForceAlwaysAnimated == false)
574       Вызывает UE_LOGF(LogSkeletalMesh, Warning, "SkeletalMesh %ls canonical ordered bone set can not be stored as single bones list. Socket [%ls] is not set to always animate.", *SkeletalMesh->GetPathName(), *Socket->GetName())
575       Записывает в bAllSocketsAlwaysAnimate значение false
580 Возвращает bAllSocketsAlwaysAnimate
```

<a id="sym-336449"></a>

## UE::UAF::FGenerationTools::RemapPose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 586 · function

```
void UE::UAF::FGenerationTools::RemapPose(const FPoseContext & SourcePose,FLODPose & TargetPose)
```

AST · строки 586–618

```
588 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_RemapPose_FromAnimBP)
590 Объявляет — const FBoneContainer& BoneContainer = SourcePose.Pose.GetBoneContainer();
591 Объявляет — const FReferencePose& RefPose = TargetPose.GetRefPose();
592 Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexes = RefPose.GetLODBoneIndexToMeshBoneIndexMap(TargetPose.LODLevel);
593 Объявляет — const int32 NumLODBones = LODBoneIndexes.Num();
595 Вызывает check(TargetPose.GetNumBones() == NumLODBones)
597 Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
600   Объявляет — const FMeshPoseBoneIndex MeshBoneIndex(LODBoneIndexes[LODBoneIndex]);
603   Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex = BoneContainer.GetSkeletonPoseIndexFromMeshPoseIndex(MeshBoneIndex);
604   Вызывает ensure(SkeletonBoneIndex.IsValid())
607   Объявляет — const FCompactPoseBoneIndex CompactBoneIndex = BoneContainer.GetCompactPoseIndexFromSkeletonPoseIndex(SkeletonBoneIndex);
609   Если (ensure(CompactBoneIndex.IsValid()))
611     Записывает в TargetPose.LocalTransformsView[LODBoneIndex] значение SourcePose.Pose[CompactBoneIndex]
613   Иначе
```

<a id="sym-336450"></a>

## UE::UAF::FGenerationTools::RemapPose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 623 · function

```
void UE::UAF::FGenerationTools::RemapPose(const FLODPose & SourcePose,FPoseContext & TargetPose)
```

AST · строки 623–655

```
625 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_RemapPose_ToAnimBP)
627 Объявляет — const FBoneContainer& BoneContainer = TargetPose.Pose.GetBoneContainer();
628 Объявляет — const FReferencePose& RefPose = SourcePose.GetRefPose();
629 Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexes = RefPose.GetLODBoneIndexToMeshBoneIndexMap(SourcePose.LODLevel);
630 Объявляет — const int32 NumLODBones = LODBoneIndexes.Num();
632 Вызывает check(SourcePose.GetNumBones() == NumLODBones)
634 Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
637   Объявляет — const FMeshPoseBoneIndex MeshBoneIndex(LODBoneIndexes[LODBoneIndex]);
640   Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex = BoneContainer.GetSkeletonPoseIndexFromMeshPoseIndex(MeshBoneIndex);
641   Вызывает ensure(SkeletonBoneIndex.IsValid())
644   Объявляет — const FCompactPoseBoneIndex CompactBoneIndex = BoneContainer.GetCompactPoseIndexFromSkeletonPoseIndex(SkeletonBoneIndex);
646   Если (ensure(CompactBoneIndex.IsValid()))
648     Записывает в TargetPose.Pose[CompactBoneIndex] значение SourcePose.LocalTransformsView[LODBoneIndex]
650   Иначе
```

<a id="sym-336451"></a>

## UE::UAF::FGenerationTools::RemapPose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 662 · function

```
void UE::UAF::FGenerationTools::RemapPose(const FLODPose & SourcePose,TArrayView<FTransform> TargetTransforms)
```

AST с фрагментами · строки 662–702

```
664 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_RemapPose_ToLocalTransforms)
666 Объявляет — const FReferencePose& RefPose = SourcePose.GetRefPose();
667 Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexes = RefPose.GetLODBoneIndexToMeshBoneIndexMap(SourcePose.LODLevel);
668 Объявляет — const int32 NumLODBones = LODBoneIndexes.Num();
670 Вызывает check(SourcePose.GetNumBones() == NumLODBones)
672 Ветка препроцессора — #if DEFAULT_SOA && DEFAULT_SOA_VIEW
673   Объявляет — const double* RESTRICT RotationPtr = reinterpret_cast<const double*>(SourcePose.LocalTransformsView.Rotations.GetData());
674   Объявляет — const double* RESTRICT RotationEndPtr = RotationPtr + NumLODBones * 4;
678   Объявляет — const double* RESTRICT TranslationPtr = reinterpret_cast<const double*>(SourcePose.LocalTransformsView.Translations.GetData());
679   Объявляет — const int64 ScaleOffset = reinterpret_cast<const double*>(SourcePose.LocalTransformsView.Scales3D.GetData()) - TranslationPtr;
681   Объявляет — const FBoneIndexType* RESTRICT LODBoneIndexPtr = LODBoneIndexes.GetData();
683   Цикл с условием — while (RotationPtr < RotationEndPtr)
685     Объявляет — VectorRegister4Double Rotation = VectorLoadAligned(RotationPtr);
686     Объявляет — VectorRegister4Double Translation = VectorSet_W0(VectorLoad(TranslationPtr));
687     Объявляет — VectorRegister4Double Scale = VectorSet_W0(VectorLoad(TranslationPtr + ScaleOffset));
689     Объявляет — const int32 DestTransformIndex = *LODBoneIndexPtr;
690     Записывает в TargetTransforms[DestTransformIndex] значение FTransform(Rotation, Translation, Scale)
692     Обновляет RotationPtr операцией += с 4
693     Обновляет TranslationPtr операцией += с 3
694     Операция — LODBoneIndexPtr++
696   Ветка препроцессора — #else
697     Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
699       Записывает в TargetTransforms[LODBoneIndexes[LODBoneIndex]] значение SourcePose.LocalTransformsView[LODBoneIndex]
```

<a id="sym-336452"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 704 · function

```
void UE::UAF::FGenerationTools::RemapAttributes(const FLODPose & LODPose,const UE::Anim::FHeapAttributeContainer & InAttributes,UE::Anim::FMeshAttributeContainer & OutAttributes)
```

AST · строки 704–726

```
710 Объявляет — TMap<FCompactPoseBoneIndex, FMeshPoseBoneIndex> LODToMeshBoneIndexMapping;
711 Объявляет — const uint32 NumberOfTypes = InAttributes.GetUniqueTypes().Num();
713 Объявляет — const TArrayView<const FBoneIndexType> LODToMeshBoneMapping = LODPose.RefPose->GetLODBoneIndexToMeshBoneIndexMap(LODPose.LODLevel);
714 Цикл — for (uint32 TypeIndex = 0; TypeIndex < NumberOfTypes; ++TypeIndex)
716   Объявляет — const TArray<int32>& BoneIndices = InAttributes.GetUniqueTypedBoneIndices(TypeIndex);
718   Перебор — for (const int32& BoneIndex : BoneIndices)
720     Объявляет — const FBoneIndexType RemappedIndex = LODToMeshBoneMapping[BoneIndex];
721     Вызывает LODToMeshBoneIndexMapping.Add(FCompactPoseBoneIndex(BoneIndex), FMeshPoseBoneIndex(RemappedIndex))
725 Вызывает OutAttributes.CopyFrom(InAttributes, LODToMeshBoneIndexMapping)
```

<a id="sym-336453"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 728 · function

```
void UE::UAF::FGenerationTools::RemapAttributes(const FLODPose & LODPose,const UE::Anim::FStackAttributeContainer & InAttributes,UE::Anim::FMeshAttributeContainer & OutAttributes)
```

AST · строки 728–747

```
731 Объявляет — TMap<FCompactPoseBoneIndex, FMeshPoseBoneIndex> LODToMeshBoneIndexMapping;
732 Объявляет — const uint32 NumberOfTypes = InAttributes.GetUniqueTypes().Num();
734 Объявляет — const TArrayView<const FBoneIndexType> LODToMeshBoneMapping = LODPose.RefPose->GetLODBoneIndexToMeshBoneIndexMap(LODPose.LODLevel);
735 Цикл — for (uint32 TypeIndex = 0; TypeIndex < NumberOfTypes; ++TypeIndex)
737   Объявляет — const TArray<int32>& BoneIndices = InAttributes.GetUniqueTypedBoneIndices(TypeIndex);
739   Перебор — for (const int32& BoneIndex : BoneIndices)
741     Объявляет — const FBoneIndexType RemappedIndex = LODToMeshBoneMapping[BoneIndex];
742     Вызывает LODToMeshBoneIndexMapping.Add(FCompactPoseBoneIndex(BoneIndex), FMeshPoseBoneIndex(RemappedIndex))
746 Вызывает OutAttributes.CopyFrom(InAttributes, LODToMeshBoneIndexMapping)
```

<a id="sym-336454"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 749 · function

```
void UE::UAF::FGenerationTools::RemapAttributes(const FLODPose & LODPose,const UE::Anim::FMeshAttributeContainer & InAttributes,UE::Anim::FStackAttributeContainer & OutAttributes)
```

AST · строки 749–772

```
752 Объявляет — TMap<FMeshPoseBoneIndex, FCompactPoseBoneIndex> MeshBoneToLODIndexMapping;
753 Объявляет — const uint32 NumberOfTypes = InAttributes.GetUniqueTypes().Num();
755 Объявляет — const int32 NumLODBones = LODPose.RefPose->GetNumBonesForLOD(LODPose.LODLevel);
756 Объявляет — const TArrayView<const FBoneIndexType> MeshBoneToLODMapping = LODPose.RefPose->GetMeshBoneIndexToLODBoneIndexMap();
757 Цикл — for (uint32 TypeIndex = 0; TypeIndex < NumberOfTypes; ++TypeIndex)
759   Объявляет — const TArray<int32>& BoneIndices = InAttributes.GetUniqueTypedBoneIndices(TypeIndex);
761   Перебор — for (const int32& BoneIndex : BoneIndices)
763     Объявляет — const FBoneIndexType RemappedIndex = MeshBoneToLODMapping[BoneIndex];
764     Если (RemappedIndex < NumLODBones)
766       Вызывает MeshBoneToLODIndexMapping.Add(FMeshPoseBoneIndex(BoneIndex), FCompactPoseBoneIndex(RemappedIndex))
771 Вызывает OutAttributes.CopyFrom(InAttributes, MeshBoneToLODIndexMapping)
```

<a id="sym-336455"></a>

## UE::UAF::RemapAttributesImpl

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 775 · function

```
void UE::UAF::RemapAttributesImpl(const FLODPose & LODPose,const UE::Anim::TAttributeContainer<BoneIndexType,InAllocator> & InAttributes,FPoseContext & OutPose)
```

AST · строки 775–820

```
780 Объявляет — const TArrayView<const FBoneIndexType> LODBoneIndexToMeshBoneIndexMap = LODPose.GetLODBoneIndexToMeshBoneIndexMap();
781 Объявляет — const FBoneContainer& BoneContainer = OutPose.Pose.GetBoneContainer();
783 Перебор — for (const TWeakObjectPtr<UScriptStruct> WeakScriptStruct : InAttributes.GetUniqueTypes())
785   Объявляет — const UScriptStruct* ScriptStruct = WeakScriptStruct.Get();
786   Объявляет — const int32 TypeIndex = InAttributes.FindTypeIndex(ScriptStruct);
787   Если (TypeIndex != INDEX_NONE)
789     Объявляет — const TArray<UE::Anim::TWrappedAttribute<InAllocator>, FDefaultAllocator>& SourceValues = InAttributes.GetValues(TypeIndex);
790     Объявляет — const TArray<UE::Anim::FAttributeId, FDefaultAllocator>& AttributeIds = InAttributes.GetKeys(TypeIndex);
793     Цикл — for (int32 EntryIndex = 0; EntryIndex < AttributeIds.Num(); ++EntryIndex)
795       Объявляет — const UE::Anim::FAttributeId& AttributeId = AttributeIds[EntryIndex];
797       Объявляет — const int32 LODBoneIndex = AttributeId.GetIndex();
798       Объявляет — const FMeshPoseBoneIndex MeshBoneIndex(LODBoneIndexToMeshBoneIndexMap[LODBoneIndex]);
801       Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex = BoneContainer.GetSkeletonPoseIndexFromMeshPoseIndex(MeshBoneIndex);
802       Вызывает ensure(SkeletonBoneIndex.IsValid())
805       Объявляет — const FCompactPoseBoneIndex CompactBoneIndex = BoneContainer.GetCompactPoseIndexFromSkeletonPoseIndex(SkeletonBoneIndex);
807       Если (ensure(CompactBoneIndex.IsValid()))
809         Объявляет — const UE::Anim::FAttributeId NewInfo(AttributeId.GetName(), CompactBoneIndex);
810         Объявляет — uint8* NewAttribute = OutPose.CustomAttributes.FindOrAdd(ScriptStruct, NewInfo);
811         Вызывает ScriptStruct->CopyScriptStruct(NewAttribute, SourceValues[EntryIndex].template GetPtr<void>())
813       Иначе
```

<a id="sym-336456"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 822 · function

```
void UE::UAF::FGenerationTools::RemapAttributes(const FLODPose & LODPose,const UE::Anim::FHeapAttributeContainer & InAttributes,FPoseContext & OutPose)
```

Передаёт управление RemapAttributesImpl с аргументами LODPose, InAttributes, OutPose. Сам вызов записан как отдельная инструкция.

AST · строки 822–828

```
827 Вызывает RemapAttributesImpl(LODPose, InAttributes, OutPose)
```

<a id="sym-336457"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 830 · function

```
void UE::UAF::FGenerationTools::RemapAttributes(const FLODPose & LODPose,const UE::Anim::FStackAttributeContainer & InAttributes,FPoseContext & OutPose)
```

Передаёт управление RemapAttributesImpl с аргументами LODPose, InAttributes, OutPose. Сам вызов записан как отдельная инструкция.

AST · строки 830–836

```
835 Вызывает RemapAttributesImpl(LODPose, InAttributes, OutPose)
```

<a id="sym-336458"></a>

## UE::UAF::RemapCompactPoseAttributesToLODPoseAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 839 · function

```
void UE::UAF::RemapCompactPoseAttributesToLODPoseAttributes(const FBoneContainer & InBoneContainer,const UE::Anim::TAttributeContainer<InBoneIndexType,InAllocator> & InAttributes,const TArrayView<const FBoneIndexType> & SkeletonBoneIndexToLODBoneIndexMap,UE::Anim::TAttributeContainer<OutBoneIndexType,OutAllocator> & OutAttributes)
```

AST · строки 839–883

```
846 Перебор — for (const TWeakObjectPtr<UScriptStruct> WeakScriptStruct : InAttributes.GetUniqueTypes())
848   Объявляет — const UScriptStruct* ScriptStruct = WeakScriptStruct.Get();
849   Объявляет — const int32 TypeIndex = InAttributes.FindTypeIndex(ScriptStruct);
850   Если (TypeIndex != INDEX_NONE)
852     Объявляет — const TArray<UE::Anim::TWrappedAttribute<InAllocator>, FDefaultAllocator>& SourceValues = InAttributes.GetValues(TypeIndex);
853     Объявляет — const TArray<UE::Anim::FAttributeId, FDefaultAllocator>& AttributeIds = InAttributes.GetKeys(TypeIndex);
856     Цикл — for (int32 EntryIndex = 0; EntryIndex < AttributeIds.Num(); ++EntryIndex)
858       Объявляет — const UE::Anim::FAttributeId& AttributeId = AttributeIds[EntryIndex];
861       Объявляет — const FCompactPoseBoneIndex CompactBoneIndex(AttributeId.GetIndex());
862       Вызывает ensure(CompactBoneIndex.IsValid())
865       Объявляет — const FSkeletonPoseBoneIndex SkeletonBoneIndex = InBoneContainer.GetSkeletonPoseIndexFromCompactPoseIndex(CompactBoneIndex);
866       Вызывает ensure(SkeletonBoneIndex.IsValid())
869       Объявляет — const FBoneIndexType& LODBoneIndex = SkeletonBoneIndexToLODBoneIndexMap[SkeletonBoneIndex.GetInt()];
870       Если (ensure(LODBoneIndex != INDEX_NONE))
872         Объявляет — const UE::Anim::FAttributeId NewInfo(AttributeId.GetName(), LODBoneIndex, AttributeId.GetNamespace());
873         Объявляет — uint8* NewAttribute = OutAttributes.FindOrAdd(ScriptStruct, NewInfo);
874         Вызывает ScriptStruct->CopyScriptStruct(NewAttribute, SourceValues[EntryIndex].template GetPtr<void>())
876       Иначе
```

<a id="sym-336459"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 885 · function

```
void UE::UAF::FGenerationTools::RemapAttributes(const FPoseContext & OutPose,const FLODPose & LODPose,UE::Anim::FHeapAttributeContainer & OutAttributes)
```

AST · строки 885–892

```
891 Вызывает RemapCompactPoseAttributesToLODPoseAttributes(OutPose.Pose.GetBoneContainer(), OutPose.CustomAttributes, LODPose.GetSkeletonBoneIndexToLODBoneIndexMap(), OutAttributes)
```

<a id="sym-336460"></a>

## UE::UAF::FGenerationTools::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 894 · function

```
void UE::UAF::FGenerationTools::RemapAttributes(const FPoseContext & OutPose,const FLODPose & LODPose,UE::Anim::FStackAttributeContainer & OutAttributes)
```

AST · строки 894–901

```
900 Вызывает RemapCompactPoseAttributesToLODPoseAttributes(OutPose.Pose.GetBoneContainer(), OutPose.CustomAttributes, LODPose.GetSkeletonBoneIndexToLODBoneIndexMap(), OutAttributes)
```

<a id="sym-336461"></a>

## UE::UAF::FGenerationTools::ConvertLocalSpaceToComponentSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 903 · function

```
void UE::UAF::FGenerationTools::ConvertLocalSpaceToComponentSpace(TConstArrayView<FBoneIndexType> InMeshBoneIndexToParentMeshBoneIndexMap,TConstArrayView<FTransform> InBoneSpaceTransforms,TConstArrayView<FBoneIndexType> InLODBoneIndexToMeshBoneIndexMap,TArrayView<FTransform> OutComponentSpaceTransforms)
```

AST с фрагментами · строки 903–942

```
909 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_ConvertLocalSpaceToComponentSpace)
911 Вызывает checkf(InMeshBoneIndexToParentMeshBoneIndexMap.Num() == InBoneSpaceTransforms.Num(), TEXT("Buffer mismatch: %d:%d"), InMeshBoneIndexToParentMeshBoneIndexMap.Num(), InBoneSpaceTransforms.Num())
912 Вызывает checkf(InMeshBoneIndexToParentMeshBoneIndexMap.Num() == OutComponentSpaceTransforms.Num(), TEXT("Buffer mismatch: %d:%d"), InMeshBoneIndexToParentMeshBoneIndexMap.Num(), OutComponentSpaceTransforms.Num())
914 Объявляет — const FBoneIndexType* RESTRICT LODBoneIndexToMeshBoneIndexMapPtr = InLODBoneIndexToMeshBoneIndexMap.GetData();
915 Объявляет — const FBoneIndexType* RESTRICT MeshBoneIndexToParentMeshBoneIndexMapPtr = InMeshBoneIndexToParentMeshBoneIndexMap.GetData();
916 Объявляет — const FTransform* RESTRICT LocalTransformsData = InBoneSpaceTransforms.GetData();
917 Операция — FTransform* RESTRICT ComponentSpaceData = OutComponentSpaceTransforms.GetData()
921 Вызывает check(InLODBoneIndexToMeshBoneIndexMap.Num() == 0 || InLODBoneIndexToMeshBoneIndexMap[0] == 0)
922 Записывает в OutComponentSpaceTransforms[0] значение InBoneSpaceTransforms[0]
925 Объявляет — const int32 NumLODBones = InLODBoneIndexToMeshBoneIndexMap.Num();
926 Цикл — for (int32 LODBoneIndex = 1; LODBoneIndex < NumLODBones; ++LODBoneIndex)
928   Объявляет — const FBoneIndexType MeshBoneIndex = LODBoneIndexToMeshBoneIndexMapPtr[LODBoneIndex];
929   Объявляет — const FBoneIndexType ParentMeshBoneIndex = MeshBoneIndexToParentMeshBoneIndexMapPtr[MeshBoneIndex];
931   Операция — FTransform* RESTRICT ComponentSpaceTransform = ComponentSpaceData + MeshBoneIndex
932   Объявляет — const FTransform* RESTRICT ParentComponentSpaceTransform = ComponentSpaceData + ParentMeshBoneIndex;
933   Объявляет — const FTransform* RESTRICT LocalSpaceTransform = LocalTransformsData + MeshBoneIndex;
935   Вызывает FTransform::Multiply(ComponentSpaceTransform, LocalSpaceTransform, ParentComponentSpaceTransform)
937   Вызывает ComponentSpaceTransform->NormalizeRotation()
939   Вызывает checkSlow(ComponentSpaceTransform->IsRotationNormalized())
940   Вызывает checkSlow(!ComponentSpaceTransform->ContainsNaN())
```

<a id="sym-336462"></a>

## UE::UAF::Tools::ConsoleCommands::FHelper::ComputeExcludedBones

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 952 · function

```
TArray<FBoneIndexType> UE::UAF::Tools::ConsoleCommands::FHelper::ComputeExcludedBones(const USkeletalMesh * SkeletalMesh,const TArray<FBoneIndexType> & LODRequiredBones,const TArray<FBoneIndexType> & NextLODRequiredBones)
```

AST · строки 952–959

```
954 Объявляет — TArray<FBoneIndexType> ExcludedBones;
956 Вызывает UE::UAF::FGenerationTools::DifferenceBoneIndexArrays(LODRequiredBones, NextLODRequiredBones, ExcludedBones)
958 Возвращает ExcludedBones
```

<a id="sym-336463"></a>

## UE::UAF::Tools::ConsoleCommands::FHelper::CheckSkeletalMeshesLODs

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 961 · function

```
void UE::UAF::Tools::ConsoleCommands::FHelper::CheckSkeletalMeshesLODs()
```

AST · строки 961–987

```
963 Объявляет — using namespace UE::UAF;
965 Объявляет — TArray<FAssetData> Assets;
966 Объявляет — IAssetRegistry& AssetRegistry = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry")).Get();
967 Вызывает AssetRegistry.GetAssetsByClass(USkeletalMesh::StaticClass()->GetClassPathName(), Assets)
969 Объявляет — const int32 NumAssets = Assets.Num();
970 Цикл — for (int32 Idx = 0; Idx < NumAssets; Idx++)
972   Объявляет — USkeletalMesh* SkeletalMesh = Cast<USkeletalMesh>(Assets[Idx].GetAsset());
973   Если (SkeletalMesh != nullptr)
975     Объявляет — UE::UAF::FReferencePose OutAnimationReferencePose;
977     Если (FGenerationTools::GenerateReferencePose(nullptr, SkeletalMesh, OutAnimationReferencePose))
979       Вызывает UE_LOGF(LogAnimGenerationTools, VeryVerbose, "[%d of %d] SkeletalMesh %ls BoneReferencePose generated.", Idx + 1, NumAssets, *SkeletalMesh->GetPathName())
982   Иначе
984     Вызывает UE_LOGF(LogAnimGenerationTools, VeryVerbose, "[%d of %d] SkeletalMesh is null. Asset : %ls could not be loaded.", Idx + 1, NumAssets, *Assets[Idx].AssetName.ToString())
```

<a id="sym-336464"></a>

## UE::UAF::Tools::ConsoleCommands::__anonc7a4428c0302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/GenerationTools.cpp, строка 992 · function

```
UE::UAF::Tools::ConsoleCommands::__anonc7a4428c0302()
```

Лямбда AST · строки 992–994

```
991 Захват лямбды — []
993 Вызывает FHelper::CheckSkeletalMeshesLODs()
```

<a id="sym-336465"></a>

## FAnimNextGraphLODPose::CopyPose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/AnimNext_LODPose.cpp, строка 7 · function

```
void FAnimNextGraphLODPose::CopyPose(const UE::UAF::FLODPoseHeap & InSourcePose,const FBlendedHeapCurve & InSourceCurves,const UE::Anim::FHeapAttributeContainer & InSourceAttributes,UE::UAF::FLODPoseHeap & OutTargetPose,FBlendedHeapCurve & OutTargetCurves,UE::Anim::FHeapAttributeContainer & OutTargetAttributes)
```

AST · строки 7–27

```
11 Объявляет — const UE::UAF::FReferencePose* SourceRef = InSourcePose.RefPose;
12 Объявляет — const UE::UAF::FReferencePose* TargetRef = OutTargetPose.RefPose;
14 Если (SourceRef != nullptr && TargetRef != nullptr && UE::UAF::FRemapPoseDataPool::NeedsRemapping(*SourceRef, *TargetRef))
16   Объявляет — const FRemapPoseData& RemapData = UE::UAF::FRemapPoseDataPool::Get().GetRemapData(*SourceRef, *TargetRef);
17   Вызывает RemapData.RemapPose(InSourcePose, OutTargetPose)
18   Вызывает RemapData.RemapAttributes(InSourcePose, InSourceAttributes, OutTargetPose, OutTargetAttributes)
20 Иначе
22   Вызывает OutTargetPose.CopyFrom(InSourcePose)
23   Вызывает OutTargetAttributes.CopyFrom(InSourceAttributes)
26 Вызывает OutTargetCurves.CopyFrom(InSourceCurves)
```

<a id="sym-336466"></a>

## FAnimNextGraphLODPose::CopyFrom

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/AnimNext_LODPose.cpp, строка 29 · function

```
void FAnimNextGraphLODPose::CopyFrom(const UE::UAF::FLODPoseHeap & InPose,const FBlendedHeapCurve & InCurves,const UE::Anim::FHeapAttributeContainer & InAttributes)
```

Передаёт управление CopyPose с аргументами InPose, InCurves, InAttributes, LODPose, Curves, Attributes. Сам вызов записан как отдельная инструкция.

AST · строки 29–32

```
31 Вызывает CopyPose(InPose, InCurves, InAttributes, LODPose, Curves, Attributes)
```

<a id="sym-336467"></a>

## FAnimNextGraphLODPose::CopyFrom

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/AnimNext_LODPose.cpp, строка 34 · function

```
void FAnimNextGraphLODPose::CopyFrom(const FAnimNextGraphLODPose & Source)
```

Передаёт управление CopyFrom с аргументами Source.LODPose, Source.Curves, Source.Attributes. Сам вызов записан как отдельная инструкция.

AST · строки 34–37

```
36 Вызывает CopyFrom(Source.LODPose, Source.Curves, Source.Attributes)
```

<a id="sym-336468"></a>

## FRigUnit_AnimNextBeginExecution_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextBeginExecution.cpp, строка 9 · function

```
FRigUnit_AnimNextBeginExecution_Execute()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-336469"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextRemapPose.cpp, строка 10 · prototype

```
DEFINE_STAT(STAT_AnimNext_RigUnit_RemapPose)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336470"></a>

## FRigUnit_AnimNextRemapPose_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextRemapPose.cpp, строка 12 · function

```
FRigUnit_AnimNextRemapPose_Execute()
```

AST · строки 12–37

```
14 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_RigUnit_RemapPose)
16 Объявляет — using namespace UE::UAF;
18 Если (!TargetAnimGraphRefPose.ReferencePose.IsValid())
20   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not remap pose - Target Ref Pose is not valid."))
21   Завершает вызов без значения
24 Если (!Pose.LODPose.IsValid())
26   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not remap pose - LOD Pose is not valid."))
27   Завершает вызов без значения
30 Объявляет — FMemMark MemMark(FMemStack::Get());
32 Объявляет — const UE::UAF::FReferencePose& TargetRefPose = TargetAnimGraphRefPose.ReferencePose.GetRef<UE::UAF::FReferencePose>();
35 Вызывает Result.LODPose.PrepareForLOD(TargetRefPose, Pose.LODPose.LODLevel, /*bSetRefPose=*/false, Pose.LODPose.IsAdditive())
36 Вызывает Result.CopyFrom(Pose)
```

<a id="sym-336471"></a>

## FRigUnit_AnimNextRemapPose::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextRemapPose.h, строка 24 · prototype

```
FRigUnit_AnimNextRemapPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336472"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextRetargetPose.cpp, строка 16 · prototype

```
DEFINE_STAT(STAT_AnimNext_RigUnit_RetargetPose)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336473"></a>

## FRigUnit_AnimNextRetargetPose_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextRetargetPose.cpp, строка 18 · function

```
FRigUnit_AnimNextRetargetPose_Execute()
```

AST · строки 18–101

```
20 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_RigUnit_RetargetPose)
22 Объявляет — using namespace UE::UAF;
24 Если (!TargetAnimGraphRefPose.ReferencePose.IsValid())
26   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not retarget pose - Target Ref Pose is not valid."))
27   Завершает вызов без значения
30 Если (!Pose.LODPose.IsValid())
32   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not retarget pose - LOD Pose is not valid."))
33   Завершает вызов без значения
36 Объявляет — FMemMark MemMark(FMemStack::Get());
38 Объявляет — const UE::UAF::FLODPoseHeap& SourcePose = Pose.LODPose;
39 Объявляет — const UE::UAF::FReferencePose& SourceRefPose = SourcePose.GetRefPose();
40 Объявляет — const USkeletalMesh* SourceMesh = SourceRefPose.SkeletalMesh.Get();
42 Объявляет — const UE::UAF::FReferencePose& TargetRefPose = TargetAnimGraphRefPose.ReferencePose.GetRef<UE::UAF::FReferencePose>();
43 Объявляет — UE::UAF::FLODPoseHeap& TargetPose = Result.LODPose;
44 Объявляет — const USkeletalMesh* TargetMesh = TargetRefPose.SkeletalMesh.Get();
45 Если (SourceMesh == TargetMesh)
47   Вызывает TargetPose.PrepareForLOD(TargetRefPose, SourcePose.LODLevel, /*bSetRefPose=*/false, SourcePose.IsAdditive())
49   Вызывает TargetPose.CopyFrom(SourcePose)
52   Завершает вызов без значения
55 Объявляет — const USkeleton* SourceSkeleton = SourceMesh->GetSkeleton();
56 Объявляет — const USkeleton* TargetSkeleton = TargetMesh->GetSkeleton();
58 Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
59 Объявляет — const bool bUseSourceRetargetModes = TargetSkeleton->GetUseRetargetModesFromCompatibleSkeleton();
60 Объявляет — const bool bDisableRetargeting = TargetPose.GetDisableRetargeting();
63 Вызывает Result.LODPose.PrepareForLOD(TargetRefPose, SourcePose.LODLevel, /*bSetRefPose=*/false, SourcePose.IsAdditive())
64 Вызывает Result.CopyFrom(Pose)
67 Объявляет — const FRemapPoseData& RemapPoseData = UE::UAF::FRemapPoseDataPool::Get().GetRemapData(SourceRefPose, TargetRefPose);
70 Если (RetargetPoseData.PairsInitForSourcePoseLOD != SourcePose.LODLevel || RetargetPoseData.PairsInitForTargetPoseLOD != TargetPose.LODLevel)
73   Вызывает FRetargetingTools::BuildRetargetingPairs( SourcePose, TargetPose, RemapPoseData, SourceSkeleton, TargetSkeleton, bUseSourceRetargetModes, bDisableRetargeting, RetargetPoseData.SkeletonPairs, RetargetPoseData.AnimScalePairs, RetargetPoseData.AnimRelativePairs, RetargetPoseData.OrientAndScalePairs)
81   Записывает в RetargetPoseData.PairsInitForSourcePoseLOD значение SourcePose.LODLevel
82   Записывает в RetargetPoseData.PairsInitForTargetPoseLOD значение TargetPose.LODLevel
86 Вызывает FRetargetingTools::ReferencePoseRetarget( SourceSkeleton, TargetSkeleton, SkeletonRemapping, bUseSourceRetargetModes, bDisableRetargeting, TargetPose)
95 Вызывает FRetargetingTools::RetargetPose( TargetRefPose, SkeletonRemapping, RetargetPoseData.SkeletonPairs, RetargetPoseData.AnimScalePairs, RetargetPoseData.AnimRelativePairs, RetargetPoseData.OrientAndScalePairs, SourceSkeleton->GetRefLocalPoses(), TargetPose)
```

<a id="sym-336474"></a>

## FRigUnit_AnimNextRetargetPose::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextRetargetPose.h, строка 37 · prototype

```
FRigUnit_AnimNextRetargetPose::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336475"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextWriteSkeletalMeshComponentPose.cpp, строка 19 · prototype

```
DEFINE_STAT(STAT_AnimNext_Write_Pose)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336476"></a>

## FRigUnit_AnimNextWriteSkeletalMeshComponentPose_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextWriteSkeletalMeshComponentPose.cpp, строка 21 · function

```
FRigUnit_AnimNextWriteSkeletalMeshComponentPose_Execute()
```

AST · строки 21–35

```
23 Объявляет — USkeletalMeshComponent* OutputComponent = SkeletalMeshComponent;
26 Если (OutputComponent == nullptr)
28   Объявляет — const FAnimNextModuleContextData& ModuleContextData = ExecuteContext.GetContextData<FAnimNextModuleContextData>();
29   Объявляет — FAnimNextModuleInstance& ModuleInstance = ModuleContextData.GetModuleInstance();
30   Объявляет — const FAnimNextSkeletalMeshComponentReferenceComponent& ComponentReference = ModuleInstance.GetOrAddComponent<FAnimNextSkeletalMeshComponentReferenceComponent>();
31   Записывает в OutputComponent значение ComponentReference.GetComponent()
34 Вызывает WritePose(OutputComponent, Pose)
```

<a id="sym-336477"></a>

## FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextWriteSkeletalMeshComponentPose.cpp, строка 37 · function

```
void FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose(USkeletalMeshComponent * InOutputComponent,const FAnimNextGraphLODPose & InPose)
```

AST с фрагментами · строки 37–213

```
39 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_Write_Pose)
41 Объявляет — using namespace UE::UAF;
42 Объявляет — FTaskTagScope TaskTag(ETaskTag::EParallelGameThread);
44 Если (InOutputComponent == nullptr)
46   Вызывает UE_LOGF(LogAnimation, Warning, "Could not write to skeletal mesh component - No valid skeletal mesh component found.")
47   Завершает вызов без значения
50 Если (!InPose.LODPose.IsValid())
52   Вызывает UE_LOGF(LogAnimation, Warning, "Could not write to skeletal mesh component - LOD Pose is not valid.")
53   Завершает вызов без значения
56 Объявляет — USkeletalMesh* SkeletalMesh = InOutputComponent->GetSkeletalMeshAsset();
57 Если (SkeletalMesh == nullptr)
59   Вызывает UE_LOGF(LogAnimation, Warning, "Could not write to skeletal mesh component - No valid SkeletalMesh on [SK: %ls][Owner: %ls]", *InOutputComponent->GetName(), *GetNameSafe(InOutputComponent->GetOuter()))
61   Завершает вызов без значения
65 Если (InOutputComponent->bEnableAnimation)
67   Вызывает UE_LOGF(LogAnimation, Warning, "Could not write to skeletal mesh component - bEnableAnimation is true[SK: %ls][Owner: %ls]", *InOutputComponent->GetName(), *GetNameSafe(InOutputComponent->GetOuter()))
69   Завершает вызов без значения
72 Объявляет — FDataHandle RefPoseHandle = FDataRegistry::Get()->GetOrGenerateReferencePose(InOutputComponent);
73 Объявляет — const UE::UAF::FReferencePose& RefPose = RefPoseHandle.GetRef<UE::UAF::FReferencePose>();
77 Если (&RefPose != &InPose.LODPose.GetRefPose())
79   Вызывает UE_LOGF(LogAnimation, Warning, "Could not write to skeletal mesh component - The input pose and the skeletal mesh component use different reference poses [SK: %ls][Owner: %ls]", *SkeletalMesh->GetName(), *GetNameSafe(InOutputComponent->GetOuter()))
82   Завершает вызов без значения
85 Объявляет — FMemMark MemMark(FMemStack::Get());
86 Объявляет — USkinnedMeshComponent::FRenderStateLockScope LockScope(InOutputComponent);
88 Объявляет — FBlendedHeapCurve PrevCurves;
91 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS Swap(PrevCurves, InOutputComponent->AnimCurves);
93 Объявляет — PRAGMA_ENABLE_DEPRECATION_WARNINGS InOutputComponent->GetEditableCustomAttributes().Empty();
96 Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InOutputComponent->AnimCurves.CopyFrom(InPose.Curves);
98 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
100 Ветка препроцессора — #if WITH_EDITOR
101   Объявляет — PRAGMA_DISABLE_DEPRECATION_WARNINGS InOutputComponent->GetEditableAnimationCurves().CopyFrom(InPose.Curves);
103   Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
106 Объявляет — TUniqueFunction<void(USkinnedMeshComponent*)> GameThreadCallback;
109 Если (InPose.Curves.Num() != 0 && RefPose.CurveFlags.Num() != 0)
111   Объявляет — FBlendedCurve ExpiredCurves;
112   Вызывает ExpiredCurves.Reserve(64)
115   Вызывает UE::Anim::FNamedValueArrayUtils::Subtraction(PrevCurves, InPose.Curves, [&ExpiredCurves](const UE::Anim::FCurveElement& InCurveElement) { ExpiredCurves.Add(InCurveElement); })
121   Объявляет — FBlendedHeapCurve ExpiredMaterialCurves;
122   Вызывает ExpiredMaterialCurves.Reserve(ExpiredCurves.Num())
124   Объявляет — FBlendedHeapCurve MaterialCurves;
125   Вызывает MaterialCurves.Reserve(RefPose.CurveFlags.Num())
127   Объявляет — TMap<FName, float> MorphTargetCurves;
128   Вызывает MorphTargetCurves.Reserve(RefPose.CurveFlags.Num())
130   Вызывает UE::Anim::FNamedValueArrayUtils::Intersection(ExpiredCurves, RefPose.CurveFlags, [&ExpiredMaterialCurves](const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementFlags& InCurveFlagsElement) { if (EnumHasAnyFlags(InCurveFlagsElement.Flags | InCurveElement.Flags, UE::Anim::ECurveElementFlags::Material)) { ExpiredMaterialCurves.Add(InCurveElement); } })
139   Вызывает UE::Anim::FNamedValueArrayUtils::Intersection(InPose.Curves, RefPose.CurveFlags, [&MaterialCurves, &MorphTargetCurves](const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementFlags& InCurveFlagsElement) { if (EnumHasAnyFlags(InCurveFlagsElement.Flags | InCurveElement.Flags, UE::Anim::ECurveElementFlags::MorphTarget)) { MorphTargetCurves.Add(InCurveElement.Name, InCurveElement.Value); } if (EnumHasAnyFlags(InCurveFlagsElement.Flags | InCurveElement.Flags, UE::Anim::ECurveElementFlags::Material)) { MaterialCurves.Add(InCurveElement); } })
153   Если (ExpiredMaterialCurves.Num() != 0 || MaterialCurves.Num() != 0 || !MorphTargetCurves.IsEmpty())
155     Записывает в GameThreadCallback значение [ ExpiredMaterialCurves = MoveTemp(ExpiredMaterialCurves), MaterialCurves = MoveTemp(MaterialCurves), MorphTargetCurves = MoveTemp(MorphTargetCurves) ](USkinnedMeshComponent* InComponent) { USkeletalMeshComponent* SMComponent = CastChecked<USkeletalMeshComponent>(InComponent); SMComponent->ResetMorphTargetCurves(); if (!MorphTargetCurves.IsEmpty()) { // TODO: We should avoid using a TMap for this, a named value array would be a better fit USkeletalMesh* SkeletalMesh = SMComponent->GetSkeletalMeshAsset(); FAnimationRuntime::AppendActiveMorphTargets(SkeletalMesh, MorphTargetCurves, SMComponent->ActiveMorphTargets, SMComponent->MorphTargetWeights); } // now update morph target curves that are added via SetMorphTarget SMComponent->UpdateMorphTargetOverrideCurves(); // Reset material curves that are no longer animated to their default value ExpiredMaterialCurves.ForEachElement([SMComponent](const UE::Anim::FCurveElement& MaterialCurve) { float DefaultValue = SMComponent->GetScalarParameterDefaultValue(MaterialCurve.Name); SMComponent->SetScalarParameterValueOnMaterials(MaterialCurve.Name, DefaultValue); }); // Update material curves that were animated MaterialCurves.ForEachElement([SMComponent](const UE::Anim::FCurveElement& MaterialCurve) { SMComponent->SetScalarParameterValueOnMaterials(MaterialCurve.Name, MaterialCurve.Value); }); }
192 Если (!GameThreadCallback)
194   Записывает в GameThreadCallback значение [](USkinnedMeshComponent* InComponent) { USkeletalMeshComponent* SMComponent = CastChecked<USkeletalMeshComponent>(InComponent); SMComponent->ResetMorphTargetCurves(); // now update morph target curves that are added via SetMorphTarget SMComponent->UpdateMorphTargetOverrideCurves(); }
206 Вызывает FGenerationTools::RemapAttributes(InPose.LODPose, InPose.Attributes, InOutputComponent->GetEditableCustomAttributes())
209 Вызывает UE::Anim::FSkinnedMeshComponentExtensions::CompleteAndDispatch( InOutputComponent, InPose.LODPose, MoveTemp(GameThreadCallback))
```

<a id="sym-336478"></a>

## FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextWriteSkeletalMeshComponentPose.cpp, строка 117 · function

```
FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0102(const UE::Anim::FCurveElement& InCurveElement)
```

Лямбда AST · строки 117–119

```
116 Захват лямбды — [&ExpiredCurves]
118 Вызывает ExpiredCurves.Add(InCurveElement)
```

<a id="sym-336479"></a>

## FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextWriteSkeletalMeshComponentPose.cpp, строка 132 · function

```
FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0202(const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementFlags& InCurveFlagsElement)
```

Лямбда AST · строки 132–137

```
131 Захват лямбды — [&ExpiredMaterialCurves]
133 Если (EnumHasAnyFlags(InCurveFlagsElement.Flags | InCurveElement.Flags, UE::Anim::ECurveElementFlags::Material))
135   Вызывает ExpiredMaterialCurves.Add(InCurveElement)
```

<a id="sym-336480"></a>

## FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextWriteSkeletalMeshComponentPose.cpp, строка 141 · function

```
FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0302(const UE::Anim::FCurveElement& InCurveElement, const UE::Anim::FCurveElementFlags& InCurveFlagsElement)
```

Лямбда AST · строки 141–151

```
140 Захват лямбды — [&MaterialCurves, &MorphTargetCurves]
142 Если (EnumHasAnyFlags(InCurveFlagsElement.Flags | InCurveElement.Flags, UE::Anim::ECurveElementFlags::MorphTarget))
144   Вызывает MorphTargetCurves.Add(InCurveElement.Name, InCurveElement.Value)
147 Если (EnumHasAnyFlags(InCurveFlagsElement.Flags | InCurveElement.Flags, UE::Anim::ECurveElementFlags::Material))
149   Вызывает MaterialCurves.Add(InCurveElement)
```

<a id="sym-336481"></a>

## FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextWriteSkeletalMeshComponentPose.cpp, строка 160 · function

```
FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0402(USkinnedMeshComponent* InComponent)
```

Лямбда AST · строки 160–187

```
155 Захват лямбды — [ ExpiredMaterialCurves = MoveTemp(ExpiredMaterialCurves), MaterialCurves = MoveTemp(MaterialCurves), MorphTargetCurves = MoveTemp(MorphTargetCurves) ]
161 Объявляет — USkeletalMeshComponent* SMComponent = CastChecked<USkeletalMeshComponent>(InComponent);
163 Вызывает SMComponent->ResetMorphTargetCurves()
165 Если (!MorphTargetCurves.IsEmpty())
168   Объявляет — USkeletalMesh* SkeletalMesh = SMComponent->GetSkeletalMeshAsset();
169   Вызывает FAnimationRuntime::AppendActiveMorphTargets(SkeletalMesh, MorphTargetCurves, SMComponent->ActiveMorphTargets, SMComponent->MorphTargetWeights)
173 Вызывает SMComponent->UpdateMorphTargetOverrideCurves()
176 Вызывает ExpiredMaterialCurves.ForEachElement([SMComponent](const UE::Anim::FCurveElement& MaterialCurve) { float DefaultValue = SMComponent->GetScalarParameterDefaultValue(MaterialCurve.Name); SMComponent->SetScalarParameterValueOnMaterials(MaterialCurve.Name, DefaultValue); })
183 Вызывает MaterialCurves.ForEachElement([SMComponent](const UE::Anim::FCurveElement& MaterialCurve) { SMComponent->SetScalarParameterValueOnMaterials(MaterialCurve.Name, MaterialCurve.Value); })
```

<a id="sym-336482"></a>

## FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0402::__anon08ed558c0502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextWriteSkeletalMeshComponentPose.cpp, строка 177 · function

```
FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0402::__anon08ed558c0502(const UE::Anim::FCurveElement& MaterialCurve)
```

Лямбда AST · строки 177–180

```
176 Захват лямбды — [SMComponent]
178 Объявляет — float DefaultValue = SMComponent->GetScalarParameterDefaultValue(MaterialCurve.Name);
179 Вызывает SMComponent->SetScalarParameterValueOnMaterials(MaterialCurve.Name, DefaultValue)
```

<a id="sym-336483"></a>

## FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0402::__anon08ed558c0602

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextWriteSkeletalMeshComponentPose.cpp, строка 184 · function

```
FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0402::__anon08ed558c0602(const UE::Anim::FCurveElement& MaterialCurve)
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [SMComponent]
185 Вызывает SMComponent->SetScalarParameterValueOnMaterials(MaterialCurve.Name, MaterialCurve.Value)
```

<a id="sym-336484"></a>

## FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0702

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_AnimNextWriteSkeletalMeshComponentPose.cpp, строка 195 · function

```
FRigUnit_AnimNextWriteSkeletalMeshComponentPose::WritePose::__anon08ed558c0702(USkinnedMeshComponent* InComponent)
```

Лямбда AST · строки 195–202

```
194 Захват лямбды — []
196 Объявляет — USkeletalMeshComponent* SMComponent = CastChecked<USkeletalMeshComponent>(InComponent);
198 Вызывает SMComponent->ResetMorphTargetCurves()
201 Вызывает SMComponent->UpdateMorphTargetOverrideCurves()
```

<a id="sym-336485"></a>

## FAnimNextActorTransformComponent::OnBindToInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_GetActorTransform.cpp, строка 11 · function

```
void FAnimNextActorTransformComponent::OnBindToInstance()
```

AST · строки 11–68

```
13 Объявляет — FUAFAssetInstance& AssetInstance = GetAssetInstance();
14 Если (AssetInstance.GetRootInstance() == nullptr)
16   Завершает вызов без значения
19 Объявляет — UUAFComponent* AnimNextComponent = Cast<UUAFComponent>(AssetInstance.GetRootInstance()->GetObject());
21 Вызывает FAnimNextModuleInstance::RunTaskOnGameThread( [this, WeakAnimNextComponent = TWeakObjectPtr<UUAFComponent>(AnimNextComponent)]() { UUAFComponent* Component = WeakAnimNextComponent.Get(); if(Component == nullptr) { UE_LOGF(LogAnimation, Warning, "FAnimNextActorTransformComponent: UAF Component is invalid."); return; } AActor* Owner = Component->GetOwner(); if(Owner == nullptr) { UE_LOGF(LogAnimation, Warning, "FAnimNextActorTransformComponent: Owner of %ls is invalid.", *Component->GetName()); return; } USceneComponent* SceneComponent = Owner->GetRootComponent(); if(SceneComponent == nullptr) { UE_LOGF(LogAnimation, Warning, "FAnimNextActorTransformComponent: %ls does not have a valid RootComponent", *Owner->GetName()); return; } // Sync to current value // Note here we assume its safe to capture 'this' since the lifetime of this lambda should be tied to the existence of the module component // Components live until the system dies, so that implies that tasks queued on a system can access components on that system by raw ptr ActorTransform = Owner->GetActorTransform(); SceneComponent->TransformUpdated.AddWeakLambda(Component, [Component](USceneComponent* UpdatedComponent, EUpdateTransformFlags UpdateTransformFlags, ETeleportType Teleport) { AActor* UpdatedComponentOwner = UpdatedComponent->GetOwner(); if(UpdatedComponentOwner == nullptr) { return; } Component->QueueTask(NAME_None, [Transform = UpdatedComponentOwner->GetActorTransform()](const UE::UAF::FModuleTaskContext& InContext) { FAnimNextModuleInstance* ModuleInstance = InContext.GetModuleInstance(); if (FAnimNextActorTransformComponent* ActorTransformComponent = ModuleInstance->TryGetComponent<FAnimNextActorTransformComponent>()) { ActorTransformComponent->ActorTransform = Transform; } }); }); })
```

<a id="sym-336486"></a>

## FAnimNextActorTransformComponent::OnBindToInstance::__anonaf55e2460102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_GetActorTransform.cpp, строка 23 · function

```
FAnimNextActorTransformComponent::OnBindToInstance::__anonaf55e2460102()
```

Лямбда AST · строки 23–67

```
22 Захват лямбды — [this, WeakAnimNextComponent = TWeakObjectPtr<UUAFComponent>(AnimNextComponent)]
24 Объявляет — UUAFComponent* Component = WeakAnimNextComponent.Get();
25 Если (Component == nullptr)
27   Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextActorTransformComponent: UAF Component is invalid.")
28   Завершает вызов без значения
31 Объявляет — AActor* Owner = Component->GetOwner();
32 Если (Owner == nullptr)
34   Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextActorTransformComponent: Owner of %ls is invalid.", *Component->GetName())
35   Завершает вызов без значения
38 Объявляет — USceneComponent* SceneComponent = Owner->GetRootComponent();
39 Если (SceneComponent == nullptr)
41   Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextActorTransformComponent: %ls does not have a valid RootComponent", *Owner->GetName())
42   Завершает вызов без значения
48 Записывает в ActorTransform значение Owner->GetActorTransform()
50 Вызывает SceneComponent->TransformUpdated.AddWeakLambda(Component, [Component](USceneComponent* UpdatedComponent, EUpdateTransformFlags UpdateTransformFlags, ETeleportType Teleport) { AActor* UpdatedComponentOwner = UpdatedComponent->GetOwner(); if(UpdatedComponentOwner == nullptr) { return; } Component->QueueTask(NAME_None, [Transform = UpdatedComponentOwner->GetActorTransform()](const UE::UAF::FModuleTaskContext& InContext) { FAnimNextModuleInstance* ModuleInstance = InContext.GetModuleInstance(); if (FAnimNextActorTransformComponent* ActorTransformComponent = ModuleInstance->TryGetComponent<FAnimNextActorTransformComponent>()) { ActorTransformComponent->ActorTransform = Transform; } }); })
```

<a id="sym-336487"></a>

## FAnimNextActorTransformComponent::OnBindToInstance::__anonaf55e2460102::__anonaf55e2460202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_GetActorTransform.cpp, строка 51 · function

```
FAnimNextActorTransformComponent::OnBindToInstance::__anonaf55e2460102::__anonaf55e2460202(USceneComponent* UpdatedComponent, EUpdateTransformFlags UpdateTransformFlags, ETeleportType Teleport)
```

Лямбда AST · строки 51–66

```
50 Захват лямбды — [Component]
52 Объявляет — AActor* UpdatedComponentOwner = UpdatedComponent->GetOwner();
53 Если (UpdatedComponentOwner == nullptr)
55   Завершает вызов без значения
58 Вызывает Component->QueueTask(NAME_None, [Transform = UpdatedComponentOwner->GetActorTransform()](const UE::UAF::FModuleTaskContext& InContext) { FAnimNextModuleInstance* ModuleInstance = InContext.GetModuleInstance(); if (FAnimNextActorTransformComponent* ActorTransformComponent = ModuleInstance->TryGetComponent<FAnimNextActorTransformComponent>()) { ActorTransformComponent->ActorTransform = Transform; } })
```

<a id="sym-336488"></a>

## FAnimNextActorTransformComponent::OnBindToInstance::__anonaf55e2460102::__anonaf55e2460202::__anonaf55e2460302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_GetActorTransform.cpp, строка 59 · function

```
FAnimNextActorTransformComponent::OnBindToInstance::__anonaf55e2460102::__anonaf55e2460202::__anonaf55e2460302(const UE::UAF::FModuleTaskContext& InContext)
```

Лямбда AST · строки 59–65

```
58 Захват лямбды — [Transform = UpdatedComponentOwner->GetActorTransform()]
60 Объявляет — FAnimNextModuleInstance* ModuleInstance = InContext.GetModuleInstance();
61 Если (FAnimNextActorTransformComponent* ActorTransformComponent = ModuleInstance->TryGetComponent<FAnimNextActorTransformComponent>())
63   Записывает в ActorTransformComponent->ActorTransform значение Transform
```

<a id="sym-336489"></a>

## FRigUnit_GetActorTransform_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_GetActorTransform.cpp, строка 70 · function

```
FRigUnit_GetActorTransform_Execute()
```

AST · строки 70–82

```
72 Объявляет — using namespace UE::UAF;
73 Объявляет — const FUAFAssetContextData& AssetContextData = ExecuteContext.GetContextData<FUAFAssetContextData>();
74 Объявляет — FUAFAssetInstance& AssetInstance = AssetContextData.GetInstance();
75 Если (AssetInstance.GetRootInstance() == nullptr)
77   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not get actor transform - Root module instance is not valid."))
78   Завершает вызов без значения
80 Объявляет — const FAnimNextActorTransformComponent& TransformComponent = AssetInstance.GetRootInstance()->GetOrAddComponent<FAnimNextActorTransformComponent>();
81 Записывает в Transform значение TransformComponent.GetActorTransform()
```

<a id="sym-336490"></a>

## FAnimNextActorTransformComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_GetActorTransform.h, строка 18 · function

```
FAnimNextActorTransformComponent::DECLARE_UAF_ASSET_INSTANCE_COMPONENT() const
```

Границы Ctags · строки 18–21

```
21 Возвращает ActorTransform
```

<a id="sym-336491"></a>

## FAnimNextActorTransformComponent::OnBindToInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_GetActorTransform.h, строка 25 · prototype

```
void FAnimNextActorTransformComponent::OnBindToInstance()
```

[Разбор связанной реализации](symbols-0337.md#sym-336485)

Комментарий исходника

```
FUAFAssetInstanceComponent interface
```

<a id="sym-336492"></a>

## FRigUnit_GetActorTransform::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_GetActorTransform.h, строка 37 · prototype

```
FRigUnit_GetActorTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336493"></a>

## FRigUnit_GetActorTransform::GetUnitSubTitle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_GetActorTransform.h, строка 40 · function

```
FString FRigUnit_GetActorTransform::GetUnitSubTitle() const
```

Возвращает результат TEXT с аргументами "Actor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 40–40

```
40 Возвращает TEXT("Actor")
```

<a id="sym-336494"></a>

## FRigUnit_GetSocketTransform_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_GetSocketTransform.cpp, строка 8 · function

```
FRigUnit_GetSocketTransform_Execute()
```

AST · строки 8–18

```
10 Если (SceneComponent)
12   Записывает в Result значение SceneComponent->GetSocketTransform(SocketName, TransformSpace)
14 Иначе
16   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not get transform for socket [%s] - SceneComponent is not valid."), *SocketName.ToString())
```

<a id="sym-336495"></a>

## FRigUnit_GetSocketTransform::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_GetSocketTransform.h, строка 17 · prototype

```
FRigUnit_GetSocketTransform::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336496"></a>

## FRigUnit_IsAnimBPDriven_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_IsAnimBPDriven.cpp, строка 8 · function

```
FRigUnit_IsAnimBPDriven_Execute()
```

AST · строки 8–11

```
10 Записывает в Result значение MeshComponent != nullptr && MeshComponent->bEnableAnimation
```

<a id="sym-336497"></a>

## FRigUnit_IsAnimBPDriven::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_IsAnimBPDriven.h, строка 16 · prototype

```
FRigUnit_IsAnimBPDriven::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336498"></a>

## FRigUnit_IsRecentlyRendered_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_IsRecentlyRendered.cpp, строка 8 · function

```
FRigUnit_IsRecentlyRendered_Execute()
```

AST · строки 8–30

```
10 Если (const USkinnedMeshComponent* Component = MeshComponent)
12   Если (const FSkeletalMeshObject* MeshObject = Component->GetMeshObject())
15     Записывает в Result значение Component->bRecentlyRendered || // TODO: Enable this once the content is ready //Component->VisibilityBasedAnimTickOption == EVisibilityBasedAnimTickOption::AlwaysTickPoseAndRefreshBones || !MeshObject->bHasBeenUpdatedAtLeastOnce
21   Иначе
23     Записывает в Result значение false
26 Иначе
28   Записывает в Result значение false
```

<a id="sym-336499"></a>

## FRigUnit_IsRecentlyRendered::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_IsRecentlyRendered.h, строка 16 · prototype

```
FRigUnit_IsRecentlyRendered::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336500"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_MakeReferencePoseFromSkeletalMeshComponent.cpp, строка 15 · prototype

```
DEFINE_STAT(STAT_AnimNext_Make_RefPose)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336501"></a>

## FRigUnit_MakeReferencePoseFromSkeletalMeshComponent_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_MakeReferencePoseFromSkeletalMeshComponent.cpp, строка 17 · function

```
FRigUnit_MakeReferencePoseFromSkeletalMeshComponent_Execute()
```

AST · строки 17–41

```
19 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_Make_RefPose)
21 Объявляет — using namespace UE::UAF;
23 Объявляет — USkeletalMeshComponent* InputComponent = SkeletalMeshComponent;
26 Если (InputComponent == nullptr)
28   Объявляет — const FAnimNextModuleContextData& ModuleContextData = ExecuteContext.GetContextData<FAnimNextModuleContextData>();
29   Объявляет — FAnimNextModuleInstance& ModuleInstance = ModuleContextData.GetModuleInstance();
30   Объявляет — const FAnimNextSkeletalMeshComponentReferenceComponent& ComponentReference = ModuleInstance.GetOrAddComponent<FAnimNextSkeletalMeshComponentReferenceComponent>();
31   Записывает в InputComponent значение ComponentReference.GetComponent()
34 Если (InputComponent == nullptr)
36   Вызывает UAF_RIGUNIT_LOG(Warning, TEXT("Could not make ref pose - Skeletal mesh component is not valid."))
37   Завершает вызов без значения
40 Записывает в ReferencePose.ReferencePose значение FDataRegistry::Get()->GetOrGenerateReferencePose(InputComponent)
```

<a id="sym-336502"></a>

## FRigUnit_MakeReferencePoseFromSkeletalMeshComponent::RIGVM_METHOD

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_MakeReferencePoseFromSkeletalMeshComponent.h, строка 17 · prototype

```
FRigUnit_MakeReferencePoseFromSkeletalMeshComponent::RIGVM_METHOD()
```

[Одноимённые определения макроса](macros.md#macro-1744)

<a id="sym-336503"></a>

## FRigUnit_MakeReferencePoseFromSkeletalMeshComponent::GetUnitSubTitle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_MakeReferencePoseFromSkeletalMeshComponent.h, строка 20 · function

```
FString FRigUnit_MakeReferencePoseFromSkeletalMeshComponent::GetUnitSubTitle() const
```

Возвращает результат TEXT с аргументами "Skeletal Mesh Component". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 20–20

```
20 Возвращает TEXT("Skeletal Mesh Component")
```

<a id="sym-336504"></a>

## UE::Anim::ConvertLocalSpaceToComponentSpace

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_UAFWriteInstancedSkinnedMeshPose.cpp, строка 21 · prototype

```
void UE::Anim::ConvertLocalSpaceToComponentSpace(const USkinnedMeshComponent * InComponent,const UE::UAF::FLODPoseHeap & InLODPose,TArrayView<FTransform> OutComponentSpaceTransforms,TBitArray<> & OutValidMeshPoseTransforms)
```

[Разбор связанной реализации](symbols-0337.md#sym-336371)

<a id="sym-336505"></a>

## FRigUnit_UAFWriteInstancedSkinnedMeshPose_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_UAFWriteInstancedSkinnedMeshPose.cpp, строка 29 · function

```
FRigUnit_UAFWriteInstancedSkinnedMeshPose_Execute()
```

AST · строки 29–118

```
31 Объявляет — FTaskTagScope TaskTag(ETaskTag::EParallelGameThread);
32 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(AnimNext::WriteInstancedSkinnedMeshPose)
34 Если (!SkinnedMeshComponent)
36   Завершает вызов без значения
39 Объявляет — USkinnedAsset* SkinnedAsset = SkinnedMeshComponent->GetSkinnedAsset();
40 Если (!SkinnedAsset)
42   Завершает вызов без значения
45 Объявляет — UAnimRuntimeTransformProviderData* AnimRuntimeData = Cast<UAnimRuntimeTransformProviderData>(SkinnedMeshComponent->GetTransformProvider());
46 Если (!AnimRuntimeData)
48   Завершает вызов без значения
51 Если (!Pose.LODPose.IsValid() || Pose.LODPose.LODLevel != 0)
53   Завершает вызов без значения
56 Объявляет — const TArray<FMatrix44f>& RefBasesInvMatrix = SkinnedAsset->GetRefBasesInvMatrix();
58 Объявляет — TArray<FTransform> ComponentSpaceTransforms;
59 Объявляет — TArray<FCompressedBoneTransform> ReferenceToLocalTransforms;
60 Вызывает ComponentSpaceTransforms.SetNumUninitialized(RefBasesInvMatrix.Num())
61 Вызывает ReferenceToLocalTransforms.SetNumUninitialized(RefBasesInvMatrix.Num())
63 Объявляет — TBitArray<> DummyValidMeshPoseTransforms;
64 Вызывает UE::Anim::ConvertLocalSpaceToComponentSpace(SkinnedMeshComponent, Pose.LODPose, ComponentSpaceTransforms, DummyValidMeshPoseTransforms)
66 Цикл — for (int32 Index = 0; Index < ComponentSpaceTransforms.Num(); ++Index)
68   Объявляет — FMatrix44f Transform = (FMatrix44f)ComponentSpaceTransforms[Index].ToMatrixWithScale();
69   Вызывает VectorMatrixMultiply(&Transform, &RefBasesInvMatrix[Index], &Transform)
70   Вызывает StoreCompressedBoneTransform(&ReferenceToLocalTransforms[Index], Transform)
73 Цикл — for (int32 InstanceIndex = 0; InstanceIndex < SkinnedMeshComponent->GetInstanceCount(); ++InstanceIndex)
75   Объявляет — FPrimitiveInstanceId InstanceId = SkinnedMeshComponent->GetInstanceId(InstanceIndex);
76   Объявляет — int32 TrackIndex;
78   Если (!SkinnedMeshComponent->GetInstanceAnimationIndex(InstanceId, TrackIndex))
80     Переходит к следующей итерации — continue;
83   Если (!AnimRuntimeData->IsValidIndex(TrackIndex))
85     Переходит к следующей итерации — continue;
88   Объявляет — FAnimRuntimeTrackAllocation Allocation = AnimRuntimeData->UpdateTrack(TrackIndex, EPreviousBoneTransformUpdateMode::None);
90   Если (!Allocation.IsValid())
92     Переходит к следующей итерации — continue;
95   Вызывает Allocation.Current->SetRevisionNumber(GFrameNumber)
96   Объявляет — TArrayView<FCompressedBoneTransform> OutReferenceToLocal = Allocation.Current->GetTransforms();
97   Вызывает check(OutReferenceToLocal.Num() == ReferenceToLocalTransforms.Num())
99   Цикл — for (int32 TransformIndex = 0; TransformIndex < ReferenceToLocalTransforms.Num(); ++TransformIndex)
101     Записывает в OutReferenceToLocal[TransformIndex] значение ReferenceToLocalTransforms[TransformIndex]
105 Вызывает FAnimNextModuleInstance::RunTaskOnGameThread([WeakComponent = TWeakObjectPtr<UInstancedSkinnedMeshComponent>(SkinnedMeshComponent)]() { UInstancedSkinnedMeshComponent* Component = WeakComponent.Get(); if (Component == nullptr) { return; } Component->InvalidateCachedBounds(); Component->UpdateBounds(); Component->MarkRenderTransformDirty(); Component->MarkRenderInstancesDirty(); })
```

<a id="sym-336506"></a>

## FRigUnit_UAFWriteInstancedSkinnedMeshPose_Execute::__anon7f36ca610102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_UAFWriteInstancedSkinnedMeshPose.cpp, строка 106 · function

```
FRigUnit_UAFWriteInstancedSkinnedMeshPose_Execute::__anon7f36ca610102()
```

Лямбда AST · строки 106–117

```
105 Захват лямбды — [WeakComponent = TWeakObjectPtr<UInstancedSkinnedMeshComponent>(SkinnedMeshComponent)]
107 Объявляет — UInstancedSkinnedMeshComponent* Component = WeakComponent.Get();
108 Если (Component == nullptr)
110   Завершает вызов без значения
113 Вызывает Component->InvalidateCachedBounds()
114 Вызывает Component->UpdateBounds()
115 Вызывает Component->MarkRenderTransformDirty()
116 Вызывает Component->MarkRenderInstancesDirty()
```

<a id="sym-336507"></a>

## FRigUnit_UAFWriteSystemOutput_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigUnit_UAFWriteSystemOutput.cpp, строка 11 · function

```
FRigUnit_UAFWriteSystemOutput_Execute()
```

AST · строки 11–21

```
13 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_Write_Pose)
15 Объявляет — using namespace UE::UAF;
17 Объявляет — const FAnimNextModuleContextData& ModuleContextData = ExecuteContext.GetContextData<FAnimNextModuleContextData>();
18 Объявляет — FAnimNextModuleInstance& ModuleInstance = ModuleContextData.GetModuleInstance();
19 Объявляет — FUAFSystemOutputComponent& OutputPoseComponent = ModuleInstance.GetOrAddComponent<FUAFSystemOutputComponent>();
20 Вызывает OutputPoseComponent.WriteOutput(Value)
```

<a id="sym-336508"></a>

## FRigVMTrait_AnimNextPublicVariables::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigVMTrait_AnimNextPublicVariables.cpp, строка 14 · function

```
FString FRigVMTrait_AnimNextPublicVariables::GetDisplayName() const
```

AST · строки 14–18

```
16 Вызывает check(GetDisplayNameFunc)
17 Возвращает GetDisplayNameFunc(*this)
```

<a id="sym-336509"></a>

## FRigVMTrait_AnimNextPublicVariables::GetProgrammaticPins

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigVMTrait_AnimNextPublicVariables.cpp, строка 20 · function

```
void FRigVMTrait_AnimNextPublicVariables::GetProgrammaticPins(URigVMController * InController,int32 InParentPinIndex,const URigVMPin * InTraitPin,const FString & InDefaultValue,FRigVMPinInfoArray & OutPinArray) const
```

AST · строки 20–24

```
22 Вызывает check(GetProgrammaticPinsFunc)
23 Вызывает GetProgrammaticPinsFunc(*this, InController, InParentPinIndex, InDefaultValue, OutPinArray)
```

<a id="sym-336510"></a>

## FRigVMTrait_AnimNextPublicVariables::ShouldCreatePinForProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/RigVMTrait_AnimNextPublicVariables.cpp, строка 26 · function

```
bool FRigVMTrait_AnimNextPublicVariables::ShouldCreatePinForProperty(const FProperty * InProperty) const
```

AST · строки 26–30

```
28 Вызывает check(ShouldCreatePinForPropertyFunc)
29 Возвращает ShouldCreatePinForPropertyFunc(*this, InProperty)
```

<a id="sym-336511"></a>

## FUAFSystemOutputComponent::OnBeginExecution

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/UAFSystemOutputComponent.cpp, строка 15 · function

```
void FUAFSystemOutputComponent::OnBeginExecution(float InDeltaTime)
```

AST · строки 15–45

```
18 Если (SystemOutputAdapter != nullptr)
20   Объявляет — UE::UAF::ISystemOutputAdapter::FInputData InputData = SystemOutputAdapter->GetInputData();
21   Объявляет — USkeletalMesh* OldMesh = Mesh;
22   Записывает в Mesh значение InputData.SkeletalMesh
23   Записывает в MeshComponent значение InputData.SkeletalMeshComponent
24   Записывает в LOD значение InputData.LOD
26   Если (MeshComponent)
28     Если (MeshComponent->GetSkeletalMeshAsset() != OldMesh)
30       Записывает в RefPose.ReferencePose значение UE::UAF::FDataRegistry::Get()->GetOrGenerateReferencePose(MeshComponent)
33   Иначе
33     Если (Mesh)
35       Если (Mesh != OldMesh)
37         Записывает в RefPose.ReferencePose значение UE::UAF::FDataRegistry::Get()->GetOrGenerateReferencePose(Mesh)
40     Иначе
42       Записывает в RefPose.ReferencePose значение UE::UAF::FDataHandle()
```

<a id="sym-336512"></a>

## FUAFSystemOutputComponent::WriteOutput

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/UAFSystemOutputComponent.cpp, строка 47 · function

```
void FUAFSystemOutputComponent::WriteOutput(const FUAFValueBundle & InValue)
```

AST · строки 47–76

```
49 Операция — SerialNumber++
52 Если (SerialNumber == 0)
54   Операция — SerialNumber++
57 Если (InValue.IsRefPose())
59   Вызывает Pose.LODPose.SetRefPose()
61 Иначе
63   Объявляет — UE::UAF::IVirtualValueBundle& Impl = InValue.GetImplChecked();
66   Если (const FAnimNextGraphLODPose* ValuePose = Impl.GetLODPose())
68     Вызывает RemapLODPoseToOutput(*ValuePose, Pose)
72 Если (SystemOutputAdapter != nullptr)
74   Вызывает SystemOutputAdapter->SignalOutputWritten(UE::UAF::FModuleTaskContext(GetModuleInstance()))
```

<a id="sym-336513"></a>

## FUAFSystemOutputComponent::GenerateRenderData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/UAFSystemOutputComponent.cpp, строка 78 · function

```
bool FUAFSystemOutputComponent::GenerateRenderData(uint32 InSerialNumber,FReadOutputFunc InFunction) const
```

AST · строки 78–115

```
81 Если (SerialNumber == 0)
83   Возвращает false
87 Если (InSerialNumber != 0 && InSerialNumber == SerialNumber)
89   Возвращает false
92 Если (!ensure(Mesh != nullptr))
94   Возвращает false
97 Если (SystemOutputAdapter == nullptr)
99   Возвращает false
107 Объявляет — UE::UAF::ISystemOutputAdapter::FInputData InputData = SystemOutputAdapter->GetInputData();
108 Если (ensure(InputData.SkeletalMesh == Mesh))
110   Вызывает InFunction(SerialNumber, Pose, RefPose)
111   Возвращает true
114 Возвращает false
```

<a id="sym-336514"></a>

## FUAFSystemOutputComponent::ReadOutput

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/UAFSystemOutputComponent.cpp, строка 117 · function

```
bool FUAFSystemOutputComponent::ReadOutput(uint32 InSerialNumber,FReadOutputFunc InFunction) const
```

AST · строки 117–133

```
120 Если (SerialNumber == 0)
122   Возвращает false
126 Если (InSerialNumber != 0 && InSerialNumber == SerialNumber)
128   Возвращает false
131 Вызывает InFunction(SerialNumber, Pose, RefPose)
132 Возвращает true
```

<a id="sym-336515"></a>

## FUAFSystemOutputComponent::BindSystemOutputAdapter

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/UAFSystemOutputComponent.cpp, строка 135 · function

```
void FUAFSystemOutputComponent::BindSystemOutputAdapter(UE::UAF::ISystemOutputAdapter & InSystemOutputAdapter)
```

AST · строки 135–139

```
137 Вызывает ensure(SystemOutputAdapter == nullptr)
138 Записывает в SystemOutputAdapter значение &InSystemOutputAdapter
```

<a id="sym-336516"></a>

## FUAFSystemOutputComponent::UnbindSystemOutputAdapter

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/UAFSystemOutputComponent.cpp, строка 141 · function

```
void FUAFSystemOutputComponent::UnbindSystemOutputAdapter()
```

AST · строки 141–145

```
143 Вызывает ensure(SystemOutputAdapter != nullptr)
144 Записывает в SystemOutputAdapter значение nullptr
```

<a id="sym-336517"></a>

## FUAFSystemOutputComponent::RemapLODPoseToOutput

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Graph/UAFSystemOutputComponent.cpp, строка 147 · function

```
void FUAFSystemOutputComponent::RemapLODPoseToOutput(const FAnimNextGraphLODPose & InInputPose,FAnimNextGraphLODPose & InOutputPose)
```

AST · строки 147–165

```
149 Объявляет — const UE::UAF::FReferencePose* InputRefPose = InInputPose.LODPose.RefPose;
150 Объявляет — const UE::UAF::FReferencePose* OutputRefPose = RefPose.ReferencePose.IsValid() ? RefPose.ReferencePose.GetPtr<UE::UAF::FReferencePose>() : nullptr;
151 Если (InputRefPose != nullptr && OutputRefPose != nullptr)
153   Если (InputRefPose != OutputRefPose)
156     Вызывает InOutputPose.LODPose.PrepareForLOD(*OutputRefPose, OutputRefPose->GetSourceLODLevel(), true, InInputPose.LODPose.IsAdditive())
157     Вызывает InOutputPose.CopyFrom(InInputPose)
159   Иначе
162     Записывает в InOutputPose значение InInputPose
```

<a id="sym-336518"></a>

## UE::UAF::FInstanceTaskContext::FInstanceTaskContext

Plugins/Experimental/UAF/UAF/Source/UAF/Private/InstanceTaskContext.cpp, строка 10 · function

```
UE::UAF::FInstanceTaskContext::FInstanceTaskContext(FUAFAssetInstance & InInstance)
```

AST · строки 10–13

```
11 Инициализирует — : Instance(InInstance)
12 Пустое тело функции.
```

<a id="sym-336519"></a>

## UE::UAF::FInstanceTaskContext::AccessVariableInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/InstanceTaskContext.cpp, строка 15 · function

```
bool UE::UAF::FInstanceTaskContext::AccessVariableInternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TArrayView<uint8> &)> InFunction) const
```

AST · строки 15–25

```
17 Объявляет — TArrayView<uint8> Data;
18 Объявляет — EPropertyBagResult Result = Instance.Variables.AccessVariable(InVariable, InType, Data);
19 Если (Result == EPropertyBagResult::Success)
21   Вызывает InFunction(Data)
22   Возвращает true
24 Возвращает false
```

<a id="sym-336520"></a>

## UE::UAF::FInstanceTaskContext::SetVariableInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/InstanceTaskContext.cpp, строка 27 · function

```
bool UE::UAF::FInstanceTaskContext::SetVariableInternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InNewValue) const
```

AST · строки 27–30

```
29 Возвращает Instance.Variables.SetVariable(InVariable, InType, InNewValue) == EPropertyBagResult::Success
```

<a id="sym-336521"></a>

## UE::UAF::FInstanceTaskContext::AccessVariablesStructInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/InstanceTaskContext.cpp, строка 32 · function

```
bool UE::UAF::FInstanceTaskContext::AccessVariablesStructInternal(const UScriptStruct * InStruct,TFunctionRef<void (FStructView)> InFunction) const
```

Возвращает результат Instance.Variables.AccessVariablesStructInternal с аргументами InStruct, InFunction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает Instance.Variables.AccessVariablesStructInternal(InStruct, InFunction)
```

<a id="sym-336522"></a>

## FAnimNextActorComponentReferenceComponent::OnInitializeHelper

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextActorComponentReferenceComponent.cpp, строка 11 · function

```
void FAnimNextActorComponentReferenceComponent::OnInitializeHelper(UScriptStruct * InScriptStruct)
```

AST · строки 11–50

```
13 Вызывает check(InScriptStruct->IsChildOf(FAnimNextActorComponentReferenceComponent::StaticStruct()))
15 Объявляет — FAnimNextModuleInstance* ModuleInstance = GetModuleInstancePtr();
16 Если (ModuleInstance == nullptr)
18   Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextActorComponentReferenceComponent: Could not retrieve component reference of type [%ls] - Module Instance is not valid.", *GetNameSafe(ComponentType))
19   Завершает вызов без значения
22 Объявляет — UUAFComponent* AnimNextComponent = Cast<UUAFComponent>(ModuleInstance->GetObject());
24 Вызывает FAnimNextModuleInstance::RunTaskOnGameThread( [Reference = ModuleInstance->GetReference(), WeakAnimNextComponent = TWeakObjectPtr<UUAFComponent>(AnimNextComponent), ComponentType = ComponentType, InScriptStruct]() { UUAFComponent* PinnedAnimNextComponent = WeakAnimNextComponent.Get(); if(PinnedAnimNextComponent == nullptr) { UE_LOGF(LogAnimation, Warning, "FAnimNextActorComponentReferenceComponent: Could not retrieve component reference of type [%ls] - UAF Component is not valid.", *GetNameSafe(ComponentType)); return; } AActor* Owner = PinnedAnimNextComponent->GetOwner(); if(Owner == nullptr) { UE_LOGF(LogAnimation, Warning, "FAnimNextActorComponentReferenceComponent: Could not retrieve component reference of type [%ls] - Owner of UAF Component is not valid.", *GetNameSafe(ComponentType)); return; } UActorComponent* FoundComponent = Owner->FindComponentByClass(ComponentType); Reference.QueueTask(NAME_None, [FoundComponent, InScriptStruct](const UE::UAF::FModuleTaskContext& InContext) { InContext.TryAccessComponent(InScriptStruct, [FoundComponent](FUAFAssetInstanceComponent& InComponent) { static_cast<FAnimNextActorComponentReferenceComponent&>(InComponent).Component = FoundComponent; }); }); })
```

<a id="sym-336523"></a>

## FAnimNextActorComponentReferenceComponent::OnInitializeHelper::__anone4e4a6960102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextActorComponentReferenceComponent.cpp, строка 26 · function

```
FAnimNextActorComponentReferenceComponent::OnInitializeHelper::__anone4e4a6960102()
```

Лямбда AST · строки 26–49

```
25 Захват лямбды — [Reference = ModuleInstance->GetReference(), WeakAnimNextComponent = TWeakObjectPtr<UUAFComponent>(AnimNextComponent), ComponentType = ComponentType, InScriptStruct]
27 Объявляет — UUAFComponent* PinnedAnimNextComponent = WeakAnimNextComponent.Get();
28 Если (PinnedAnimNextComponent == nullptr)
30   Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextActorComponentReferenceComponent: Could not retrieve component reference of type [%ls] - UAF Component is not valid.", *GetNameSafe(ComponentType))
31   Завершает вызов без значения
34 Объявляет — AActor* Owner = PinnedAnimNextComponent->GetOwner();
35 Если (Owner == nullptr)
37   Вызывает UE_LOGF(LogAnimation, Warning, "FAnimNextActorComponentReferenceComponent: Could not retrieve component reference of type [%ls] - Owner of UAF Component is not valid.", *GetNameSafe(ComponentType))
38   Завершает вызов без значения
41 Объявляет — UActorComponent* FoundComponent = Owner->FindComponentByClass(ComponentType);
42 Вызывает Reference.QueueTask(NAME_None, [FoundComponent, InScriptStruct](const UE::UAF::FModuleTaskContext& InContext) { InContext.TryAccessComponent(InScriptStruct, [FoundComponent](FUAFAssetInstanceComponent& InComponent) { static_cast<FAnimNextActorComponentReferenceComponent&>(InComponent).Component = FoundComponent; }); })
```

<a id="sym-336524"></a>

## FAnimNextActorComponentReferenceComponent::OnInitializeHelper::__anone4e4a6960102::__anone4e4a6960202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextActorComponentReferenceComponent.cpp, строка 43 · function

```
FAnimNextActorComponentReferenceComponent::OnInitializeHelper::__anone4e4a6960102::__anone4e4a6960202(const UE::UAF::FModuleTaskContext& InContext)
```

Лямбда AST · строки 43–48

```
42 Захват лямбды — [FoundComponent, InScriptStruct]
44 Вызывает InContext.TryAccessComponent(InScriptStruct, [FoundComponent](FUAFAssetInstanceComponent& InComponent) { static_cast<FAnimNextActorComponentReferenceComponent&>(InComponent).Component = FoundComponent; })
```

<a id="sym-336525"></a>

## FAnimNextActorComponentReferenceComponent::OnInitializeHelper::__anone4e4a6960102::__anone4e4a6960202::__anone4e4a6960302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextActorComponentReferenceComponent.cpp, строка 45 · function

```
FAnimNextActorComponentReferenceComponent::OnInitializeHelper::__anone4e4a6960102::__anone4e4a6960202::__anone4e4a6960302(FUAFAssetInstanceComponent& InComponent)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [FoundComponent]
46 Записывает в static_cast<FAnimNextActorComponentReferenceComponent&>(InComponent).Component значение FoundComponent
```

<a id="sym-336526"></a>

## REGISTER_ASSETDEPENDENCY_GATHERER

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModule.cpp, строка 15 · prototype

```
REGISTER_ASSETDEPENDENCY_GATHERER(FExternalAssetDependencyGatherer,UUAFSystem)
```

[Одноимённые определения макроса](macros.md#macro-1716)

<a id="sym-336527"></a>

## UUAFSystem::UUAFSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModule.cpp, строка 20 · function

```
UUAFSystem::UUAFSystem(const FObjectInitializer & ObjectInitializer)
```

AST · строки 20–24

```
21 Инициализирует — : Super(ObjectInitializer)
23 Вызывает ExtendedExecuteContext.SetContextPublicDataStruct(FAnimNextExecuteContext::StaticStruct())
```

<a id="sym-336528"></a>

## UUAFSystem::Serialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModule.cpp, строка 26 · function

```
void UUAFSystem::Serialize(FArchive & Ar)
```

AST · строки 26–60

```
28 Вызывает Super::Serialize(Ar)
30 Ветка препроцессора — #if WITH_EDITORONLY_DATA
31   Если (Ar.IsLoading())
33     Если (Ar.CustomVer(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimNextModuleRefactor)
36       Если (const FLinkerLoad* Linker = GetLinker())
38         Объявляет — const int32 LinkerIndex = GetLinkerIndex();
39         Объявляет — const FObjectExport& Export = Linker->ExportMap[LinkerIndex];
40         Вызывает Ar.Seek(Export.SerialOffset + Export.SerialSize)
44     Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::AnimNextGraphAccessSpecifiers)
46       Записывает в DefaultState_DEPRECATED.State значение PropertyBag_DEPRECATED
49     Если (GetLinkerCustomVersion(FFortniteMainBranchObjectVersion::GUID) < FFortniteMainBranchObjectVersion::UAFProceduralSystems)
51       Перебор — for (TObjectPtr<UScriptStruct> RequiredComponent : RequiredComponents_DEPRECATED)
53         Объявляет — TInstancedStruct<FUAFAssetInstanceComponent> Component;
54         Вызывает Component.InitializeAsScriptStruct(RequiredComponent)
55         Вызывает Components.Add(MoveTemp(Component))
```

<a id="sym-336529"></a>

## FAnimNextModuleContextData::FAnimNextModuleContextData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleContextData.cpp, строка 8 · function

```
FAnimNextModuleContextData::FAnimNextModuleContextData(FAnimNextModuleInstance & InInstance,FName InEventName,float InDeltaTime)
```

AST · строки 8–11

```
9 Инициализирует — : FUAFAssetContextData(InInstance, InEventName, InDeltaTime)
10 Пустое тело функции.
```

<a id="sym-336530"></a>

## FAnimNextModuleContextData::GetObject

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleContextData.cpp, строка 13 · function

```
UObject * FAnimNextModuleContextData::GetObject() const
```

AST · строки 13–16

```
15 Возвращает GetInstance().As<FAnimNextModuleInstance>().GetObject()
```

<a id="sym-336531"></a>

## FAnimNextModuleContextData::GetModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleContextData.cpp, строка 18 · function

```
FAnimNextModuleInstance & FAnimNextModuleContextData::GetModuleInstance() const
```

Границы Ctags · строки 18–21

```
20 Возвращает GetInstance().As<FAnimNextModuleInstance>()
```

<a id="sym-336532"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 31 · prototype

```
DEFINE_STAT(STAT_AnimNext_InitializeInstance)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336533"></a>

## FAnimNextModuleInstance::FAnimNextModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 33 · prototype

```
FAnimNextModuleInstance::FAnimNextModuleInstance()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336534"></a>

## FAnimNextModuleInstance::FAnimNextModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 35 · function

```
FAnimNextModuleInstance::FAnimNextModuleInstance(const UUAFSystem * InModule,EAnimNextModuleInitMethod InInitMethod)
```

AST · строки 35–40

```
38 Инициализирует — : FAnimNextModuleInstance(InModule, nullptr, InInitMethod)
39 Пустое тело функции.
```

<a id="sym-336535"></a>

## FAnimNextModuleInstance::FAnimNextModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 42 · function

```
FAnimNextModuleInstance::FAnimNextModuleInstance(const UUAFSystem * InModule,UObject * InObject,EAnimNextModuleInitMethod InInitMethod)
```

AST · строки 42–64

```
46 Инициализирует — : FUAFAssetInstance(StaticStruct()) , Object(InObject) , InitState(EInitState::NotInitialized) , RunState(ERunState::NotInitialized) , InitMethod(InInitMethod)
52 Объявляет — using namespace UE::UAF;
54 Вызывает ensure(InModule)
56 Записывает в Asset значение InModule
58 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
59   Если (Object && Object->GetWorld())
61     Записывает в DebugDraw значение MakeUnique<UE::UAF::Debug::FDebugDraw>(Object)
```

<a id="sym-336536"></a>

## FAnimNextModuleInstance::~FAnimNextModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 66 · function

```
FAnimNextModuleInstance::~FAnimNextModuleInstance()
```

AST · строки 66–76

```
68 Вызывает ResetBindingsAndInstanceData()
70 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
71   Вызывает DebugDraw.Reset()
74 Записывает в Object значение nullptr
75 Записывает в Asset значение nullptr
```

<a id="sym-336537"></a>

## FAnimNextModuleInstance::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 78 · function

```
void FAnimNextModuleInstance::Initialize(const FUAFSystemFactoryParams & InFactoryParams)
```

AST с фрагментами · строки 78–276

```
80 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_InitializeInstance)
82 Объявляет — using namespace UE::UAF;
84 Вызывает check(IsInGameThread())
86 Объявляет — const UUAFSystem* System = GetSystem();
87 Если (System)
89   Ветка препроцессора — #if WITH_EDITOR
90     Если (System->CompilationState == EAnimNextRigVMAssetState::CompiledWithErrors)
92       Завершает вызов без значения
95     Перебор — for (const UUAFRigVMAsset* StaticallyReferencedAsset : System->ReferencedVariableAssets)
97       Если (!StaticallyReferencedAsset || StaticallyReferencedAsset->CompilationState == EAnimNextRigVMAssetState::CompiledWithErrors)
99         Завершает вызов без значения
104 Иначе
106   Завершает вызов без значения
109 Объявляет — UWorld* World = Object != nullptr ? Object->GetWorld() : nullptr;
110 Если (World)
112   Записывает в WorldType значение World->WorldType
116 Вызывает CopyDefaultComponents()
121 Объявляет — TConstArrayView<FScriptEventInfo> ImplementedEventInfo;
122 Если (FUAFScriptComponent* ScriptComponent = TryGetComponent<FUAFScriptComponent>())
124   Записывает в ScriptComponent->Instance значение this
125   Записывает в ImplementedEventInfo значение ScriptComponent->GetScriptEvents()
129 Если (ImplementedEventInfo.Num() > 0)
131   Вызывает TransitionToInitState(EInitState::CreatingTasks)
133   Если (World)
136     Вызывает TickFunctions.Reserve(ImplementedEventInfo.Num())
137     Объявляет — bool bFoundFirstUserEvent = false;
138     Объявляет — FModuleEventTickFunction* PrevTickFunction = nullptr;
139     Цикл — for (int32 EventIndex = 0; EventIndex < ImplementedEventInfo.Num(); EventIndex++)
141       Объявляет — const FScriptEventInfo& ModuleEvent = ImplementedEventInfo[EventIndex];
142       Если (!ModuleEvent.bIsTask)
144         Переходит к следующей итерации — continue;
147       Объявляет — FModuleEventTickFunction& TickFunction = TickFunctions.AddDefaulted_GetRef();
148       Записывает в TickFunction.bRunOnAnyThread значение !ModuleEvent.bIsGameThreadTask
149       Записывает в TickFunction.ModuleInstance значение this
150       Записывает в TickFunction.Event значение ModuleEvent.Event
151       Записывает в TickFunction.TickGroup значение ModuleEvent.TickGroup
152       Записывает в TickFunction.EndTickGroup значение ModuleEvent.EndTickGroup
153       Записывает в TickFunction.bUserEvent значение ModuleEvent.bUserEvent
156       Объявляет — FTickFunctionBindingContext Context(*this, Object, World);
157       Если (ModuleEvent.Binding.IsSet())
159         Вызывает ModuleEvent.Binding(Context, TickFunction)
163       Если (PrevTickFunction != nullptr)
165         Вызывает TickFunction.AddPrerequisite(Object, *PrevTickFunction)
167       Записывает в PrevTickFunction значение &TickFunction
170       Перебор — for (const TInstancedStruct<FRigVMTrait_ModuleEventDependency>& DependencyInstance : System->Dependencies)
172         Объявляет — const FRigVMTrait_ModuleEventDependency* Dependency = DependencyInstance.GetPtr<FRigVMTrait_ModuleEventDependency>();
173         Если (Dependency != nullptr && Dependency->EventName == ModuleEvent.Event.GetEventName())
175           Объявляет — FModuleDependencyContext ModuleDependencyContext(Object, TickFunction);
176           Вызывает Dependency->OnAddDependency(ModuleDependencyContext)
180       Если (ModuleEvent.bUserEvent && !ModuleEvent.bIsGameThreadTask)
183         Вызывает TickFunction.InitializeBatchedWork(World)
186       Если (ModuleEvent.bUserEvent && !bFoundFirstUserEvent)
188         Записывает в TickFunction.bFirstUserEvent значение true
189         Записывает в bFoundFirstUserEvent значение true
192         Объявляет — auto IsInitializeEvent = [](const FScriptEventInfo& InEvent) { return InEvent.Event.GetEventName() == FRigUnit_AnimNextInitializeEvent::EventName; };
197         Если (const FScriptEventInfo* InitializeEvent = ImplementedEventInfo.FindByPredicate(IsInitializeEvent))
199           Записывает в TickFunction.InitializeEvent значение InitializeEvent->Event
203         Объявляет — auto IsExecuteBindingsEvent = [](const FScriptEventInfo& InEvent) { return InEvent.Event.GetEventName() == FRigUnit_AnimNextExecuteBindings_WT::EventName; };
208         Если (const FScriptEventInfo* BindingsEvent = ImplementedEventInfo.FindByPredicate(IsExecuteBindingsEvent))
210           Записывает в TickFunction.ExecuteBindings_WTEvent значение BindingsEvent->Event
216     Цикл — for (int32 EventIndex = TickFunctions.Num() - 1; EventIndex >= 0; EventIndex--)
218       Объявляет — FModuleEventTickFunction& TickFunction = TickFunctions[EventIndex];
219       Если (TickFunction.bUserEvent)
221         Записывает в TickFunction.bLastUserEvent значение true
222         Выходит из ближайшего цикла или switch — break;
227   Вызывает TransitionToInitState(EInitState::BindingTasks)
230   Если (World)
232     Объявляет — ULevel* Level = World->PersistentLevel;
233     Перебор — for (FModuleEventTickFunction& TickFunction : TickFunctions)
235       Вызывает TickFunction.RegisterTickFunction(Level)
239   Вызывает TransitionToInitState(EInitState::SetupVariables)
244   Ветка препроцессора — #if WITH_EDITOR
245     Если (bIsRecreatingOnCompile && Variables.bHasBeenInitialized)
247       Вызывает MigrateVariables()
249     Фрагмент с неоднозначным синтаксисом — else
252   Вызывает InitializeVariables()
256   Если (InFactoryParams.IsValid())
258     Вызывает InFactoryParams.InitializeInstance(*this)
261   Вызывает ProxyVariables[0].Initialize(Variables)
262   Вызывает ProxyVariables[1].Initialize(Variables)
265   Вызывает BindDefaultComponents()
267   Вызывает TransitionToInitState(EInitState::PendingInitializeEvent)
268   Вызывает TransitionToRunState(ERunState::Running)
271   Если (InitMethod == EAnimNextModuleInitMethod::None)
273     Вызывает SetEnabled(false)
```

<a id="sym-336538"></a>

## FAnimNextModuleInstance::Initialize::__anon99952be30102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 193 · function

```
FAnimNextModuleInstance::Initialize::__anon99952be30102(const FScriptEventInfo& InEvent)
```

Лямбда AST · строки 193–195

```
192 Захват лямбды — []
194 Возвращает InEvent.Event.GetEventName() == FRigUnit_AnimNextInitializeEvent::EventName
```

<a id="sym-336539"></a>

## FAnimNextModuleInstance::Initialize::__anon99952be30202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 204 · function

```
FAnimNextModuleInstance::Initialize::__anon99952be30202(const FScriptEventInfo& InEvent)
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — []
205 Возвращает InEvent.Event.GetEventName() == FRigUnit_AnimNextExecuteBindings_WT::EventName
```

<a id="sym-336540"></a>

## FAnimNextModuleInstance::RemoveAllTickDependencies

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 278 · function

```
void FAnimNextModuleInstance::RemoveAllTickDependencies()
```

AST · строки 278–288

```
280 Объявляет — using namespace UE::UAF;
282 Вызывает check(IsInGameThread())
284 Перебор — for (FModuleEventTickFunction& TickFunction : TickFunctions)
286   Вызывает TickFunction.RemoveAllExternalSubsequents()
```

<a id="sym-336541"></a>

## FAnimNextModuleInstance::ResetBindingsAndInstanceData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 290 · function

```
void FAnimNextModuleInstance::ResetBindingsAndInstanceData()
```

AST с фрагментами · строки 290–316

```
292 Объявляет — using namespace UE::UAF;
294 Вызывает check(IsInGameThread())
296 Вызывает TransitionToInitState(EInitState::NotInitialized)
297 Вызывает TransitionToRunState(ERunState::NotInitialized)
299 Ветка препроцессора — #if WITH_EDITOR
300   Если (!bIsRecreatingOnCompile)
300     Операция — 
303 Перебор — for (FModuleEventTickFunction& TickFunction : TickFunctions)
306   Вызывает check(TickFunction.ExternalSubsequents.Num() == 0)
307   Вызывает TickFunction.UnRegisterTickFunction()
309 Вызывает ProxyVariables[0].Reset()
310 Вызывает ProxyVariables[1].Reset()
313 Вызывает TickFunctions.Reset()
315 Вызывает ReleaseComponents()
```

<a id="sym-336542"></a>

## FAnimNextModuleInstance::QueueInputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 318 · function

```
void FAnimNextModuleInstance::QueueInputTraitEvent(FAnimNextTraitEventPtr Event)
```

AST · строки 318–321

```
320 Вызывает InputEventList.Push(MoveTemp(Event))
```

<a id="sym-336543"></a>

## FAnimNextModuleInstance::QueueOutputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 323 · function

```
void FAnimNextModuleInstance::QueueOutputTraitEvent(FAnimNextTraitEventPtr Event)
```

AST · строки 323–326

```
325 Вызывает OutputEventList.Push(MoveTemp(Event))
```

<a id="sym-336544"></a>

## FAnimNextModuleInstance::IsEnabled

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 328 · function

```
bool FAnimNextModuleInstance::IsEnabled() const
```

AST · строки 328–335

```
330 Объявляет — using namespace UE::UAF;
332 Вызывает check(IsInGameThread())
334 Возвращает RunState == ERunState::Running
```

<a id="sym-336545"></a>

## FAnimNextModuleInstance::SetEnabled

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 337 · function

```
void FAnimNextModuleInstance::SetEnabled(bool bInEnabled)
```

AST · строки 337–358

```
339 Объявляет — using namespace UE::UAF;
341 Вызывает check(IsInGameThread())
344 Если (UActorComponent* Component = Cast<UActorComponent>(Object))
346   Вызывает Component->SetActiveFlag(bInEnabled)
349 Если (RunState == ERunState::Paused || RunState == ERunState::Running)
351   Перебор — for (FModuleEventTickFunction& TickFunction : TickFunctions)
353     Вызывает TickFunction.SetTickFunctionEnable(bInEnabled)
356   Вызывает TransitionToRunState(bInEnabled ? ERunState::Running : ERunState::Paused)
```

<a id="sym-336546"></a>

## FAnimNextModuleInstance::TransitionToInitState

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 360 · function

```
void FAnimNextModuleInstance::TransitionToInitState(EInitState InNewState)
```

AST · строки 360–390

```
362 Выбор ветви — switch(InNewState)
364   Ветка EInitState::NotInitialized
365     Вызывает check(InitState == EInitState::NotInitialized || InitState == EInitState::PendingInitializeEvent || InitState == EInitState::SetupVariables || InitState == EInitState::FirstUpdate || InitState == EInitState::Initialized)
366     Выходит из ближайшего цикла или switch — break;
367   Ветка EInitState::CreatingTasks
368     Вызывает check(InitState == EInitState::NotInitialized)
369     Выходит из ближайшего цикла или switch — break;
370   Ветка EInitState::BindingTasks
371     Вызывает check(InitState == EInitState::CreatingTasks)
372     Выходит из ближайшего цикла или switch — break;
373   Ветка EInitState::SetupVariables
374     Вызывает check(InitState == EInitState::BindingTasks)
375     Выходит из ближайшего цикла или switch — break;
376   Ветка EInitState::PendingInitializeEvent
377     Вызывает check(InitState == EInitState::SetupVariables)
378     Выходит из ближайшего цикла или switch — break;
379   Ветка EInitState::FirstUpdate
380     Вызывает check(InitState == EInitState::PendingInitializeEvent)
381     Выходит из ближайшего цикла или switch — break;
382   Ветка EInitState::Initialized
383     Вызывает check(InitState == EInitState::FirstUpdate)
384     Выходит из ближайшего цикла или switch — break;
385   Ветка default
386     Вызывает checkNoEntry()
389 Записывает в InitState значение InNewState
```

<a id="sym-336547"></a>

## FAnimNextModuleInstance::TransitionToRunState

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 392 · function

```
void FAnimNextModuleInstance::TransitionToRunState(ERunState InNewState)
```

AST · строки 392–410

```
394 Выбор ветви — switch(InNewState)
396   Ветка ERunState::Running
397     Вызывает check(RunState == ERunState::NotInitialized || RunState == ERunState::Paused || RunState == ERunState::Running)
398     Выходит из ближайшего цикла или switch — break;
399   Ветка ERunState::Paused
400     Вызывает check(RunState == ERunState::Paused || RunState == ERunState::Running)
401     Выходит из ближайшего цикла или switch — break;
402   Ветка ERunState::NotInitialized
403     Вызывает check(RunState == ERunState::NotInitialized || RunState == ERunState::Paused || RunState == ERunState::Running)
404     Выходит из ближайшего цикла или switch — break;
405   Ветка default
406     Вызывает checkNoEntry()
409 Записывает в RunState значение InNewState
```

<a id="sym-336548"></a>

## FAnimNextModuleInstance::CopyProxyVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 412 · function

```
void FAnimNextModuleInstance::CopyProxyVariables()
```

AST · строки 412–425

```
414 Объявляет — int32 ProxyReadIndex = 0;
416 Объявляет — UE::TWriteScopeLock WriteLock(ProxyLock);
419 Записывает в ProxyReadIndex значение ProxyWriteIndex
420 Записывает в ProxyWriteIndex значение 1 - ProxyWriteIndex
423 Объявляет — FUAFInstanceVariableDataProxy& ProxyVariablesRead = ProxyVariables[ProxyReadIndex];
424 Вызывает ProxyVariablesRead.CopyDirty()
```

<a id="sym-336549"></a>

## FAnimNextModuleInstance::Trace

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 428 · function

```
void FAnimNextModuleInstance::Trace()
```

AST · строки 428–435

```
430 Если (!bTracedThisFrame)
432   Вызывает TRACE_UAF_VARIABLES(this, Object)
433   Записывает в bTracedThisFrame значение true
```

<a id="sym-336550"></a>

## FAnimNextModuleInstance::GetSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 438 · function

```
const UUAFSystem * FAnimNextModuleInstance::GetSystem() const
```

AST · строки 438–441

```
440 Возвращает CastChecked<UUAFSystem>(Asset, ECastCheckedType::NullAllowed)
```

<a id="sym-336551"></a>

## FAnimNextModuleInstance::OnCompileJobFinished

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 444 · function

```
void FAnimNextModuleInstance::OnCompileJobFinished()
```

AST · строки 444–454

```
446 Объявляет — using namespace UE::UAF;
448 Вызывает UAF_CRASH_REPORTER_SCOPE(Object, GetSystem(), OnCompileJobFinished)
450 Вызывает FGuardValue_Bitfield(bIsRecreatingOnCompile, true)
452 Вызывает ResetBindingsAndInstanceData()
453 Вызывает Initialize(FUAFSystemFactoryParams())
```

<a id="sym-336552"></a>

## FAnimNextModuleInstance::GetDebugDrawInterface

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 458 · function

```
FRigVMDrawInterface * FAnimNextModuleInstance::GetDebugDrawInterface()
```

AST · строки 458–461

```
460 Возвращает DebugDraw ? &DebugDraw->DrawInterface : nullptr
```

<a id="sym-336553"></a>

## FAnimNextModuleInstance::ShowDebugDrawing

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 463 · function

```
void FAnimNextModuleInstance::ShowDebugDrawing(bool bInShowDebugDrawing)
```

AST · строки 463–469

```
465 Если (DebugDraw)
467   Вызывает DebugDraw->SetEnabled(bInShowDebugDrawing)
```

<a id="sym-336554"></a>

## FAnimNextModuleInstance::RunTaskOnGameThread

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 472 · function

```
void FAnimNextModuleInstance::RunTaskOnGameThread(TUniqueFunction<void (void)> && InFunction)
```

AST · строки 472–475

```
474 Вызывает UE::UAF::FModuleEventTickFunction::RunTaskOnGameThread(MoveTemp(InFunction))
```

<a id="sym-336555"></a>

## FAnimNextModuleInstance::FindTickFunctionByName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 477 · function

```
UE::UAF::FModuleEventTickFunction * FAnimNextModuleInstance::FindTickFunctionByName(FName InEventName)
```

AST · строки 477–482

```
479 Объявляет — using namespace UE::UAF;
481 Возвращает const_cast<FModuleEventTickFunction*>(const_cast<const FAnimNextModuleInstance*>(this)->FindTickFunctionByName(InEventName))
```

<a id="sym-336556"></a>

## FAnimNextModuleInstance::FindTickFunctionByName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 484 · function

```
const UE::UAF::FModuleEventTickFunction * FAnimNextModuleInstance::FindTickFunctionByName(FName InEventName) const
```

AST · строки 484–496

```
486 Объявляет — using namespace UE::UAF;
488 Перебор — for(const FModuleEventTickFunction& TickFunction : TickFunctions)
490   Если (TickFunction.Event.GetEventName() == InEventName)
492     Возвращает &TickFunction
495 Возвращает nullptr
```

<a id="sym-336557"></a>

## FAnimNextModuleInstance::BeginExecution

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 498 · function

```
void FAnimNextModuleInstance::BeginExecution(float InDeltaTime)
```

AST · строки 498–510

```
501 Перебор — for(TInstancedStruct<FUAFAssetInstanceComponent>& InstancedStruct : Components)
503   Объявляет — FUAFModuleInstanceComponent* Component = InstancedStruct.GetMutablePtr<FUAFModuleInstanceComponent>();
504   Если (Component == nullptr)
506     Переходит к следующей итерации — continue;
508   Вызывает Component->OnBeginExecution(InDeltaTime)
```

<a id="sym-336558"></a>

## FAnimNextModuleInstance::EndExecution

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 512 · function

```
void FAnimNextModuleInstance::EndExecution(float InDeltaTime)
```

AST · строки 512–527

```
515 Вызывает RaiseTraitEvents(OutputEventList)
518 Перебор — for(TInstancedStruct<FUAFAssetInstanceComponent>& InstancedStruct : Components)
520   Объявляет — FUAFModuleInstanceComponent* Component = InstancedStruct.GetMutablePtr<FUAFModuleInstanceComponent>();
521   Если (Component == nullptr)
523     Переходит к следующей итерации — continue;
525   Вызывает Component->OnEndExecution(InDeltaTime)
```

<a id="sym-336559"></a>

## FAnimNextModuleInstance::RaiseTraitEvents

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 529 · function

```
void FAnimNextModuleInstance::RaiseTraitEvents(const UE::UAF::FTraitEventList & EventList)
```

AST · строки 529–551

```
531 Перебор — for(TInstancedStruct<FUAFAssetInstanceComponent>& InstancedStruct : Components)
533   Объявляет — FUAFModuleInstanceComponent* Component = InstancedStruct.GetMutablePtr<FUAFModuleInstanceComponent>();
534   Если (Component == nullptr)
536     Переходит к следующей итерации — continue;
541   Объявляет — const int32 NumEvents = EventList.Num();
542   Цикл — for (int32 EventIndex = 0; EventIndex < NumEvents; ++EventIndex)
544     Объявляет — const FAnimNextTraitEventPtr Event = EventList[EventIndex];
545     Если (Event->IsValid())
547       Вызывает Component->OnTraitEvent(*Event)
```

<a id="sym-336560"></a>

## FAnimNextModuleInstance::SetProxyVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 553 · function

```
EPropertyBagResult FAnimNextModuleInstance::SetProxyVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InData)
```

AST · строки 553–558

```
555 Объявляет — UE::TWriteScopeLock WriteLock(ProxyLock);
556 Объявляет — FUAFInstanceVariableDataProxy& Proxy = ProxyVariables[ProxyWriteIndex];
557 Возвращает Proxy.SetVariable(InVariable, InType, InData)
```

<a id="sym-336561"></a>

## FAnimNextModuleInstance::WriteProxyVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 560 · function

```
EPropertyBagResult FAnimNextModuleInstance::WriteProxyVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TArrayView<uint8>)> InFunction)
```

AST · строки 560–571

```
562 Объявляет — UE::TWriteScopeLock WriteLock(ProxyLock);
563 Объявляет — FUAFInstanceVariableDataProxy& Proxy = ProxyVariables[ProxyWriteIndex];
564 Объявляет — TArrayView<uint8> Data;
565 Объявляет — EPropertyBagResult Result = Proxy.WriteVariable(InVariable, InType, Data);
566 Если (Result == EPropertyBagResult::Success)
568   Вызывает InFunction(Data)
570 Возвращает Result
```

<a id="sym-336562"></a>

## FAnimNextModuleInstance::ReadVariableFromExternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 573 · function

```
EPropertyBagResult FAnimNextModuleInstance::ReadVariableFromExternal(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TConstArrayView<uint8>)> InFunction)
```

AST · строки 573–605

```
579 Объявляет — UE::TReadScopeLock ReadLock(ProxyLock);
580 Объявляет — FUAFInstanceVariableDataProxy& Proxy = ProxyVariables[ProxyWriteIndex];
581 Если (Proxy.bIsDirty)
583   Если (Proxy.IsVariableDirty(InVariable))
585     Объявляет — TArrayView<uint8> Data;
586     Объявляет — EPropertyBagResult Result = Proxy.AccessVariable(InVariable, InType, Data);
587     Если (Result == EPropertyBagResult::Success)
589       Вызывает InFunction(Data)
590       Возвращает EPropertyBagResult::Success
596 Объявляет — UE::TReadScopeLock Lock(SystemReferenceLock);
598 Объявляет — TArrayView<uint8> Data;
599 Объявляет — EPropertyBagResult Result = Variables.AccessVariable(InVariable, InType, Data);
600 Если (Result == EPropertyBagResult::Success)
602   Вызывает InFunction(Data)
604 Возвращает Result
```

<a id="sym-336563"></a>

## FAnimNextModuleInstance::ReadComponentFromExternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 607 · function

```
bool FAnimNextModuleInstance::ReadComponentFromExternal(UScriptStruct * InComponentType,TFunctionRef<void (FConstStructView InComponentStruct)> InFunction)
```

AST · строки 607–617

```
609 Объявляет — UE::TReadScopeLock Lock(SystemReferenceLock);
611 Если (const FUAFAssetInstanceComponent* Component = TryGetComponent(InComponentType))
613   Вызывает InFunction(FConstStructView(InComponentType, (uint8*)Component))
614   Возвращает true
616 Возвращает false
```

<a id="sym-336564"></a>

## FAnimNextModuleInstance::RunScriptEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 619 · function

```
void FAnimNextModuleInstance::RunScriptEvent(const UE::UAF::FScriptEvent & InEvent,float InDeltaTime)
```

AST · строки 619–631

```
621 Если (!InEvent.IsCallable())
623   Завершает вызов без значения
626 Если (FUAFScriptComponent* ScriptComponent = TryGetComponent<FUAFScriptComponent>())
628   Объявляет — FAnimNextModuleContextData ContextData(*this, InEvent.GetEventName(), InDeltaTime);
629   Вызывает ScriptComponent->CallEvent(InEvent, ContextData)
```

<a id="sym-336565"></a>

## FAnimNextModuleInstance::RunScriptEventByName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 633 · function

```
void FAnimNextModuleInstance::RunScriptEventByName(FName InEventName,float InDeltaTime)
```

AST · строки 633–640

```
635 Если (FUAFScriptComponent* ScriptComponent = TryGetComponent<FUAFScriptComponent>())
637   Объявляет — FAnimNextModuleContextData ContextData(*this, InEventName, InDeltaTime);
638   Вызывает ScriptComponent->CallEventByName(ContextData)
```

<a id="sym-336566"></a>

## FAnimNextModuleInstance::GetTickFunctions

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 642 · function

```
TArrayView<UE::UAF::FModuleEventTickFunction> FAnimNextModuleInstance::GetTickFunctions()
```

AST · строки 642–645

```
644 Возвращает TickFunctions
```

<a id="sym-336567"></a>

## FAnimNextModuleInstance::GetReference

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 647 · function

```
FUAFWeakSystemReference FAnimNextModuleInstance::GetReference() const
```

AST · строки 647–652

```
649 Объявляет — FUAFWeakSystemReference Handle;
650 Записывает в Handle.WeakPtr значение SharedThis(const_cast<FAnimNextModuleInstance*>(this))
651 Возвращает Handle
```

<a id="sym-336568"></a>

## FAnimNextModuleInstance::FindFirstUserTickFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 654 · function

```
UE::UAF::FModuleEventTickFunction * FAnimNextModuleInstance::FindFirstUserTickFunction()
```

AST · строки 654–662

```
656 Объявляет — UE::UAF::FModuleEventTickFunction* FoundTickFunction = TickFunctions.FindByPredicate([](const UE::UAF::FModuleEventTickFunction& InTickFunction) { return InTickFunction.bFirstUserEvent; });
661 Возвращает FoundTickFunction
```

<a id="sym-336569"></a>

## FAnimNextModuleInstance::FindFirstUserTickFunction::__anon99952be30302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 657 · function

```
FAnimNextModuleInstance::FindFirstUserTickFunction::__anon99952be30302(const UE::UAF::FModuleEventTickFunction& InTickFunction)
```

Лямбда AST · строки 657–659

```
656 Захват лямбды — []
658 Возвращает InTickFunction.bFirstUserEvent
```

<a id="sym-336570"></a>

## FAnimNextModuleInstance::FindLastUserTickFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 664 · function

```
UE::UAF::FModuleEventTickFunction * FAnimNextModuleInstance::FindLastUserTickFunction()
```

AST · строки 664–672

```
666 Объявляет — const int32 LastUserIndex = TickFunctions.FindLastByPredicate([](const UE::UAF::FModuleEventTickFunction& InTickFunction) { return InTickFunction.bUserEvent; });
671 Возвращает LastUserIndex != INDEX_NONE ? &TickFunctions[LastUserIndex] : nullptr
```

<a id="sym-336571"></a>

## FAnimNextModuleInstance::FindLastUserTickFunction::__anon99952be30402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 667 · function

```
FAnimNextModuleInstance::FindLastUserTickFunction::__anon99952be30402(const UE::UAF::FModuleEventTickFunction& InTickFunction)
```

Лямбда AST · строки 667–669

```
666 Захват лямбды — []
668 Возвращает InTickFunction.bUserEvent
```

<a id="sym-336572"></a>

## FAnimNextModuleInstance::QueueTask

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 674 · function

```
void FAnimNextModuleInstance::QueueTask(FName InEventName,UE::UAF::FUniqueSystemTask && InTaskFunction,UE::UAF::ETaskRunLocation InLocation)
```

AST · строки 674–727

```
676 Объявляет — using namespace UE::UAF;
678 Ветка препроцессора — #if UE_AUTORTFM
680   Вызывает check(IsInGameThread())
683 Объявляет — FModuleEventTickFunction* FoundTickFunction = nullptr;
684 Если (TickFunctions.Num() > 0)
686   Если (!InEventName.IsNone())
689     Записывает в FoundTickFunction значение TickFunctions.FindByPredicate([InEventName](const FModuleEventTickFunction& InTickFunction) { return InTickFunction.Event.GetEventName() == InEventName; })
695   Если (FoundTickFunction == nullptr)
698     Записывает в FoundTickFunction значение TickFunctions.FindByPredicate([](const UE::UAF::FModuleEventTickFunction& InTickFunction) { return InTickFunction.bFirstUserEvent; })
705 Объявляет — FModuleEventTickFunction::FTaskQueueType* Queue = nullptr;
706 Если (FoundTickFunction)
708   Выбор ветви — switch (InLocation)
710     Ветка ETaskRunLocation::Before
711       Записывает в Queue значение &FoundTickFunction->PreExecuteTasks
712       Выходит из ближайшего цикла или switch — break;
713     Ветка ETaskRunLocation::After
714       Записывает в Queue значение &FoundTickFunction->PostExecuteTasks
715       Выходит из ближайшего цикла или switch — break;
719 Если (Queue)
721   Вызывает Queue->Enqueue(MoveTemp(InTaskFunction))
723 Иначе
725   Вызывает UE_LOGFMT(LogAnimation, Warning, "QueueTask: Could not find event '{EventName}' in module '{ModuleName}'", InEventName, GetAssetName())
```

<a id="sym-336573"></a>

## FAnimNextModuleInstance::QueueTask::__anon99952be30502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 690 · function

```
FAnimNextModuleInstance::QueueTask::__anon99952be30502(const FModuleEventTickFunction& InTickFunction)
```

Лямбда AST · строки 690–692

```
689 Захват лямбды — [InEventName]
691 Возвращает InTickFunction.Event.GetEventName() == InEventName
```

<a id="sym-336574"></a>

## FAnimNextModuleInstance::QueueTask::__anon99952be30602

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextModuleInstance.cpp, строка 699 · function

```
FAnimNextModuleInstance::QueueTask::__anon99952be30602(const UE::UAF::FModuleEventTickFunction& InTickFunction)
```

Лямбда AST · строки 699–701

```
698 Захват лямбды — []
700 Возвращает InTickFunction.bFirstUserEvent
```

<a id="sym-336575"></a>

## FAnimNextSkeletalMeshComponentReferenceComponent::FAnimNextSkeletalMeshComponentReferenceComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextSkeletalMeshComponentReferenceComponent.cpp, строка 9 · function

```
FAnimNextSkeletalMeshComponentReferenceComponent::FAnimNextSkeletalMeshComponentReferenceComponent()
```

AST · строки 9–12

```
11 Записывает в ComponentType значение USkeletalMeshComponent::StaticClass()
```

<a id="sym-336576"></a>

## FAnimNextSkeletalMeshComponentReferenceComponent::OnBindToInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextSkeletalMeshComponentReferenceComponent.cpp, строка 14 · function

```
void FAnimNextSkeletalMeshComponentReferenceComponent::OnBindToInstance()
```

AST · строки 14–17

```
16 Вызывает OnInitializeHelper(StaticStruct())
```

<a id="sym-336577"></a>

## FAnimNextSkeletalMeshComponentReferenceComponent::GetComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/AnimNextSkeletalMeshComponentReferenceComponent.cpp, строка 19 · function

```
USkeletalMeshComponent * FAnimNextSkeletalMeshComponentReferenceComponent::GetComponent() const
```

AST · строки 19–22

```
21 Возвращает Cast<USkeletalMeshComponent>(Component)
```

<a id="sym-336578"></a>

## UE::UAF::FModuleTaskContext::FModuleTaskContext

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTaskContext.cpp, строка 10 · function

```
UE::UAF::FModuleTaskContext::FModuleTaskContext(FAnimNextModuleInstance & InModuleInstance)
```

AST · строки 10–14

```
11 Инициализирует — : FInstanceTaskContext(InModuleInstance) , ModuleInstance(InModuleInstance)
13 Пустое тело функции.
```

<a id="sym-336579"></a>

## UE::UAF::FModuleTaskContext::QueueInputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTaskContext.cpp, строка 16 · function

```
void UE::UAF::FModuleTaskContext::QueueInputTraitEvent(FAnimNextTraitEventPtr Event) const
```

AST · строки 16–19

```
18 Вызывает ModuleInstance.QueueInputTraitEvent(MoveTemp(Event))
```

<a id="sym-336580"></a>

## UE::UAF::FModuleTaskContext::QueueOutputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTaskContext.cpp, строка 21 · function

```
void UE::UAF::FModuleTaskContext::QueueOutputTraitEvent(FAnimNextTraitEventPtr Event) const
```

AST · строки 21–24

```
23 Вызывает ModuleInstance.QueueOutputTraitEvent(MoveTemp(Event))
```

<a id="sym-336581"></a>

## UE::UAF::FModuleTaskContext::TryAccessComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTaskContext.cpp, строка 26 · function

```
void UE::UAF::FModuleTaskContext::TryAccessComponent(UScriptStruct * InComponentType,TFunctionRef<void (FUAFAssetInstanceComponent &)> InFunction) const
```

AST · строки 26–35

```
28 Объявляет — FUAFAssetInstanceComponent* Component = static_cast<FUAFAssetInstanceComponent*>(ModuleInstance.TryGetComponent(InComponentType));
29 Если (Component == nullptr)
31   Завершает вызов без значения
34 Вызывает InFunction(*Component)
```

<a id="sym-336582"></a>

## UE::UAF::FModuleTaskContext::AccessComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTaskContext.cpp, строка 37 · function

```
void UE::UAF::FModuleTaskContext::AccessComponent(UScriptStruct * InComponentType,TFunctionRef<void (FUAFAssetInstanceComponent &)> InFunction) const
```

AST · строки 37–41

```
39 Объявляет — FUAFAssetInstanceComponent& Component = ModuleInstance.GetOrAddComponent(InComponentType);
40 Вызывает InFunction(Component)
```

<a id="sym-336583"></a>

## UE::UAF::FModuleTaskContext::GetModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTaskContext.cpp, строка 43 · function

```
FAnimNextModuleInstance * const UE::UAF::FModuleTaskContext::GetModuleInstance() const
```

Применяет унарный оператор & к ModuleInstance и возвращает результат.

AST · строки 43–46

```
45 Возвращает &ModuleInstance
```

<a id="sym-336584"></a>

## UE::UAF::FModuleEventTickFunction::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 37 · function

```
void UE::UAF::FModuleEventTickFunction::Initialize(float InDeltaTime)
```

AST · строки 37–41

```
39 Вызывает UAF_CRASH_REPORTER_SCOPE(ModuleInstance->GetObject(), ModuleInstance->GetSystem(), Initialize)
40 Вызывает ModuleInstance->RunScriptEvent(InitializeEvent, InDeltaTime)
```

<a id="sym-336585"></a>

## UE::UAF::FModuleEventTickFunction::ExecuteBindings_WT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 43 · function

```
void UE::UAF::FModuleEventTickFunction::ExecuteBindings_WT(float InDeltaTime)
```

AST · строки 43–47

```
45 Вызывает UAF_CRASH_REPORTER_SCOPE(ModuleInstance->GetObject(), ModuleInstance->GetSystem(), ExecuteBindings_WT)
46 Вызывает ModuleInstance->RunScriptEvent(ExecuteBindings_WTEvent, InDeltaTime)
```

<a id="sym-336586"></a>

## UE::UAF::FModuleEventTickFunction::EndTick

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 49 · function

```
void UE::UAF::FModuleEventTickFunction::EndTick(float DeltaTime)
```

AST с фрагментами · строки 49–123

```
51 Вызывает SCOPED_NAMED_EVENT(UAF_Module_EndTick, FColor::Orange)
52 Вызывает UAF_CRASH_REPORTER_SCOPE(ModuleInstance->GetObject(), ModuleInstance->GetSystem(), EndTick)
55 Вызывает ModuleInstance->EndExecution(DeltaTime)
58 Вызывает DecrementLifetimeAndPurgeExpired(ModuleInstance->InputEventList, ModuleInstance->OutputEventList)
61 Объявляет — FTraitEventList MainThreadActionEventList;
62 Если (!ModuleInstance->OutputEventList.IsEmpty())
64   Перебор — for (FAnimNextTraitEventPtr& OutputEvent : ModuleInstance->OutputEventList)
66     Если (!OutputEvent->IsValid())
68       Переходит к следующей итерации — continue;
71     Если (FAnimNextModule_ActionEvent* ActionEvent = OutputEvent->AsType<FAnimNextModule_ActionEvent>())
73       Если (ActionEvent->IsThreadSafe())
76         Вызывает ActionEvent->Execute()
78       Иначе
81         Вызывает MainThreadActionEventList.Push(OutputEvent)
87   Вызывает ModuleInstance->OutputEventList.Reset()
90 Если (ModuleInstance->InitState == FAnimNextModuleInstance::EInitState::FirstUpdate)
92   Вызывает ModuleInstance->TransitionToInitState(FAnimNextModuleInstance::EInitState::Initialized)
94   Если (ModuleInstance->InitMethod == EAnimNextModuleInitMethod::InitializeAndPause #if WITH_EDITOR || (ModuleInstance->InitMethod == EAnimNextModuleInitMethod::InitializeAndPauseInEditor && ModuleInstance->WorldType == EWorldType::Editor) #endif )
101     Вызывает FSystemReference(*ModuleInstance).SetEnabled(false)
105 Если (!MainThreadActionEventList.IsEmpty())
107   Вызывает RunTaskOnGameThread([MainThreadActionEventList = MoveTemp(MainThreadActionEventList)]() { SCOPED_NAMED_EVENT(UAF_Module_EndTick_GameThread, FColor::Orange); check(IsInGameThread()); for (const FAnimNextTraitEventPtr& Event : MainThreadActionEventList) { FAnimNextModule_ActionEvent* ActionEvent = Event->AsType<FAnimNextModule_ActionEvent>(); ActionEvent->Execute(); } })
119 Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
121   Вызывает ModuleInstance->DebugDraw->Draw()
```

<a id="sym-336587"></a>

## UE::UAF::FModuleEventTickFunction::EndTick::__anon0633e35b0102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 108 · function

```
UE::UAF::FModuleEventTickFunction::EndTick::__anon0633e35b0102()
```

Лямбда AST · строки 108–116

```
107 Захват лямбды — [MainThreadActionEventList = MoveTemp(MainThreadActionEventList)]
109 Вызывает SCOPED_NAMED_EVENT(UAF_Module_EndTick_GameThread, FColor::Orange)
110 Вызывает check(IsInGameThread())
111 Перебор — for (const FAnimNextTraitEventPtr& Event : MainThreadActionEventList)
113   Объявляет — FAnimNextModule_ActionEvent* ActionEvent = Event->AsType<FAnimNextModule_ActionEvent>();
114   Вызывает ActionEvent->Execute()
```

<a id="sym-336588"></a>

## UE::UAF::FModuleEventTickFunction::ExecuteTick

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 125 · function

```
void UE::UAF::FModuleEventTickFunction::ExecuteTick(float DeltaTime,ELevelTick TickType,ENamedThreads::Type CurrentThread,const FGraphEventRef & MyCompletionGraphEvent)
```

AST · строки 125–185

```
127 Вызывает LLM_SCOPE_BYNAME(TEXT("UAF"))
128 Вызывает UAF_CRASH_REPORTER_SCOPE(ModuleInstance->GetObject(), ModuleInstance->GetSystem(), ExecuteTick)
130 Вызывает check(PostExecuteGameThreadTaskList.IsEmpty())
132 Если (BatchedWorkHandle.IsValid() && GetActualEndTickGroup() != TickGroup)
135   Вызывает BatchedWorkHandle.Reset()
139 Вызывает check(Private::CurrentTickFunction == nullptr)
140 Записывает в Private::CurrentTickFunction значение this
142 Вызывает Run(DeltaTime)
144 Записывает в Private::CurrentTickFunction значение nullptr
148 Если (BatchedWorkHandle.IsValid())
150   Объявляет — FGraphEventRef ThisEvent = GetCompletionHandle();
151   Вызывает BatchedWorkHandle.SendQueuedWork(&ThisEvent)
155 Если (!PostExecuteGameThreadTaskList.IsEmpty())
157   Объявляет — auto PostExecuteGameThreadTask = [PostExecuteGameThreadTaskList = MoveTemp(PostExecuteGameThreadTaskList)]() { SCOPED_NAMED_EVENT(UAF_Module_PostEventTick, FColor::Orange); check(IsInGameThread()); for (auto& Function : PostExecuteGameThreadTaskList) { Function(); } };
168   Если (IsInGameThread())
171     Вызывает PostExecuteGameThreadTask()
173   Иначе
176     Объявляет — FGraphEventRef PostExecuteCompletionEvent = FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(PostExecuteGameThreadTask), TStatId(), nullptr, ENamedThreads::GameThread);
178     Если (IsCompletionHandleValid())
181       Вызывает GetCompletionHandle()->DontCompleteUntil(PostExecuteCompletionEvent)
```

<a id="sym-336589"></a>

## UE::UAF::FModuleEventTickFunction::ExecuteTick::__anon0633e35b0202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 158 · function

```
UE::UAF::FModuleEventTickFunction::ExecuteTick::__anon0633e35b0202()
```

Лямбда AST · строки 158–166

```
157 Захват лямбды — [PostExecuteGameThreadTaskList = MoveTemp(PostExecuteGameThreadTaskList)]
159 Вызывает SCOPED_NAMED_EVENT(UAF_Module_PostEventTick, FColor::Orange)
160 Вызывает check(IsInGameThread())
162 Перебор — for (auto& Function : PostExecuteGameThreadTaskList)
164   Вызывает Function()
```

<a id="sym-336590"></a>

## UE::UAF::FModuleEventTickFunction::Run

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 187 · function

```
void UE::UAF::FModuleEventTickFunction::Run(float InDeltaTime)
```

AST · строки 187–240

```
189 Вызывает SCOPED_NAMED_EVENT(UAF_Module_EventTick, FColor::Orange)
190 Вызывает UAF_CRASH_REPORTER_SCOPE(ModuleInstance->GetObject(), ModuleInstance->GetSystem(), Run)
193 Объявляет — TUniqueFunction<void(const FModuleTaskContext&)> Function;
194 Цикл с условием — while (PreExecuteTasks.Dequeue(Function))
196   Вызывает Function(FModuleTaskContext(*ModuleInstance))
200 Если (bFirstUserEvent)
202   Ветка препроцессора — #if UAF_TRACE_ENABLED
203     Записывает в ModuleInstance->bTracedThisFrame значение false
207   Вызывает ExecuteBindings_WT(InDeltaTime)
210   Если (ModuleInstance->InitState == FAnimNextModuleInstance::EInitState::PendingInitializeEvent)
212     Вызывает Initialize(InDeltaTime)
213     Вызывает ModuleInstance->TransitionToInitState(FAnimNextModuleInstance::EInitState::FirstUpdate)
217   Вызывает ModuleInstance->BeginExecution(InDeltaTime)
220 Вызывает ModuleInstance->RaiseTraitEvents(ModuleInstance->InputEventList)
222 Вызывает OnPreModuleEvent.Broadcast(FModuleTaskContext(*ModuleInstance))
224 Вызывает ModuleInstance->RunScriptEvent(Event, InDeltaTime)
226 Вызывает ModuleInstance->RaiseTraitEvents(ModuleInstance->OutputEventList)
229 Объявляет — TUniqueFunction<void(const FModuleTaskContext&)> Function;
230 Цикл с условием — while (PostExecuteTasks.Dequeue(Function))
232   Вызывает Function(FModuleTaskContext(*ModuleInstance))
236 Если (bLastUserEvent)
238   Вызывает EndTick(InDeltaTime)
```

<a id="sym-336591"></a>

## UE::UAF::FModuleEventTickFunction::InitializeAndRunModule

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 244 · function

```
void UE::UAF::FModuleEventTickFunction::InitializeAndRunModule(FAnimNextModuleInstance & InModuleInstance)
```

AST · строки 244–251

```
247 Перебор — for(FModuleEventTickFunction& TickFunction : InModuleInstance.TickFunctions)
249   Вызывает TickFunction.Run(0.0f)
```

<a id="sym-336592"></a>

## UE::UAF::FModuleEventTickFunction::AddSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 255 · function

```
void UE::UAF::FModuleEventTickFunction::AddSubsequent(UObject * InObject,FTickFunction & InTickFunction)
```

AST · строки 255–267

```
257 Объявляет — auto FindExistingSubsequent = [InObject, &InTickFunction](const FTickPrerequisite& InSubsequent) { return InSubsequent.PrerequisiteObject == InObject && InSubsequent.PrerequisiteTickFunction == &InTickFunction; };
262 Вызывает InTickFunction.AddPrerequisite(ModuleInstance->GetObject(), *this)
263 Если (!ExternalSubsequents.ContainsByPredicate(FindExistingSubsequent))
265   Вызывает ExternalSubsequents.Emplace(InObject, InTickFunction)
```

<a id="sym-336593"></a>

## UE::UAF::FModuleEventTickFunction::AddSubsequent::__anon0633e35b0302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 258 · function

```
UE::UAF::FModuleEventTickFunction::AddSubsequent::__anon0633e35b0302(const FTickPrerequisite& InSubsequent)
```

Лямбда AST · строки 258–260

```
257 Захват лямбды — [InObject, &InTickFunction]
259 Возвращает InSubsequent.PrerequisiteObject == InObject && InSubsequent.PrerequisiteTickFunction == &InTickFunction
```

<a id="sym-336594"></a>

## UE::UAF::FModuleEventTickFunction::RemoveSubsequent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 269 · function

```
void UE::UAF::FModuleEventTickFunction::RemoveSubsequent(UObject * InObject,FTickFunction & InTickFunction)
```

AST · строки 269–278

```
271 Объявляет — auto FindExistingSubsequent = [InObject, &InTickFunction](const FTickPrerequisite& InSubsequent) { return InSubsequent.PrerequisiteObject == InObject && InSubsequent.PrerequisiteTickFunction == &InTickFunction; };
276 Вызывает InTickFunction.RemovePrerequisite(ModuleInstance->GetObject(), *this)
277 Вызывает ExternalSubsequents.RemoveAllSwap(FindExistingSubsequent, EAllowShrinking::No)
```

<a id="sym-336595"></a>

## UE::UAF::FModuleEventTickFunction::RemoveSubsequent::__anon0633e35b0402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 272 · function

```
UE::UAF::FModuleEventTickFunction::RemoveSubsequent::__anon0633e35b0402(const FTickPrerequisite& InSubsequent)
```

Лямбда AST · строки 272–274

```
271 Захват лямбды — [InObject, &InTickFunction]
273 Возвращает InSubsequent.PrerequisiteObject == InObject && InSubsequent.PrerequisiteTickFunction == &InTickFunction
```

<a id="sym-336596"></a>

## UE::UAF::FModuleEventTickFunction::RemoveAllExternalSubsequents

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 280 · function

```
void UE::UAF::FModuleEventTickFunction::RemoveAllExternalSubsequents()
```

AST · строки 280–291

```
282 Перебор — for(FTickPrerequisite& Subsequent : ExternalSubsequents)
284   Если (FTickFunction* TickFunction = Subsequent.Get())
286     Вызывает TickFunction->RemovePrerequisite(ModuleInstance->GetObject(), *this)
290 Вызывает ExternalSubsequents.Reset()
```

<a id="sym-336597"></a>

## UE::UAF::FModuleEventTickFunction::InitializeBatchedWork

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 293 · function

```
void UE::UAF::FModuleEventTickFunction::InitializeBatchedWork(UWorld * World)
```

AST · строки 293–301

```
295 Объявляет — UE::Tick::FTaskSyncManager* SyncManager = UE::Tick::FTaskSyncManager::Get();
297 Если (Private::GameThreadEventBatchMode == Private::TaskSyncBatching && SyncManager)
299   Вызывает SyncManager->RegisterTickGroupWorkHandle(World, TickGroup, BatchedWorkHandle)
```

<a id="sym-336598"></a>

## UE::UAF::FModuleEventTickFunction::DiagnosticMessage

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 303 · function

```
FString UE::UAF::FModuleEventTickFunction::DiagnosticMessage()
```

AST · строки 303–309

```
305 Объявляет — TStringBuilder<256> Builder;
306 Вызывает Builder.Append(TEXT("UAF: "))
307 Вызывает Event.GetEventName().AppendString(Builder)
308 Возвращает Builder.ToString()
```

<a id="sym-336599"></a>

## UE::UAF::FModuleEventTickFunction::RunTaskOnGameThread

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/ModuleTickFunction.cpp, строка 311 · function

```
void UE::UAF::FModuleEventTickFunction::RunTaskOnGameThread(TUniqueFunction<void (void)> && InFunction)
```

AST · строки 311–344

```
313 Если (!InFunction)
315   Вызывает UE_LOGF(LogAnimation, Warning, "ModuleEventTickFunction::RunTaskOnGameThread: Could not run task - InFunction is not valid.")
316   Завершает вызов без значения
319 Если (FModuleEventTickFunction* TickFunction = Private::CurrentTickFunction)
321   Если (TickFunction->BatchedWorkHandle.IsValid())
324     Вызывает TickFunction->BatchedWorkHandle.QueueWorkFunction(MoveTemp(InFunction))
325     Завершает вызов без значения
327   Иначе
327     Если (Private::GameThreadEventBatchMode != Private::NoBatching)
330       Вызывает TickFunction->PostExecuteGameThreadTaskList.Add(MoveTemp(InFunction))
331       Завершает вызов без значения
336 Если (IsInGameThread())
338   Вызывает InFunction()
340 Иначе
342   Вызывает FFunctionGraphTask::CreateAndDispatchWhenReady(MoveTemp(InFunction), TStatId(), nullptr, ENamedThreads::GameThread)
```

<a id="sym-336600"></a>

## UE::UAF::ApplyDependenciesHelper

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 24 · function

```
void UE::UAF::ApplyDependenciesHelper(const FAnimNextExecuteContext & InContext,const PredicateType & InPredicate)
```

AST · строки 24–117

```
26 Объявляет — FAnimNextModuleInstance& ModuleInstance = InContext.GetContextData<FAnimNextModuleContextData>().GetModuleInstance();
27 Объявляет — TArray<TInstancedStruct<FRigVMTrait_ModuleEventDependency>> Dependencies;
28 Вызывает Dependencies.Reserve(InContext.GetTraits().Num())
29 Перебор — for(const FRigVMTraitScope& TraitScope : InContext.GetTraits())
31   Объявляет — const FRigVMTrait_ModuleEventDependency* DependencyTrait = TraitScope.GetTrait<FRigVMTrait_ModuleEventDependency>();
32   Если (DependencyTrait == nullptr)
34     Переходит к следующей итерации — continue;
39   Объявляет — TInstancedStruct<FRigVMTrait_ModuleEventDependency> Dependency;
40   Вызывает Dependency.InitializeAsScriptStruct(TraitScope.GetScriptStruct(), reinterpret_cast<const uint8*>(DependencyTrait))
42   Вызывает Dependencies.Add(MoveTemp(Dependency))
45 Если (Dependencies.Num() == 0)
47   Вызывает UE_LOGF(LogAnimation, Warning, "ApplyDependenciesHelper: Could not apply dependencies - No dependencies found.")
48   Завершает вызов без значения
51 Объявляет — TWeakObjectPtr<UObject> WeakObject = ModuleInstance.GetObject();
52 Объявляет — TArray<FTickFunction*> TickFunctions;
53 Вызывает TickFunctions.Reserve(Dependencies.Num())
54 Объявляет — bool bTickFunctionFound = false;
55 Перебор — for(const TInstancedStruct<FRigVMTrait_ModuleEventDependency>& Dependency : Dependencies)
57   Объявляет — FTickFunction* TickFunction = ModuleInstance.FindTickFunctionByName(Dependency.Get<FRigVMTrait_ModuleEventDependency>().EventName);
58   Вызывает TickFunctions.Add(TickFunction)
59   Обновляет bTickFunctionFound операцией |= с (TickFunction != nullptr)
62 Если (!bTickFunctionFound)
64   Вызывает UE_LOGF(LogAnimation, Warning, "ApplyDependenciesHelper: Could not apply dependencies - No valid tick function found.")
65   Завершает вызов без значения
69 Вызывает FAnimNextModuleInstance::RunTaskOnGameThread([WeakObject, TickFunctions = MoveTemp(TickFunctions), Dependencies = MoveTemp(Dependencies), InPredicate]() { UObject* Object = WeakObject.Get(); if(Object == nullptr) { UE_LOGF(LogAnimation, Warning, "ApplyDependenciesHelper: Could not apply dependencies - Module Object is not valid."); return; } check(TickFunctions.Num() == Dependencies.Num()); for(int32 DependencyIndex = 0; DependencyIndex < Dependencies.Num(); ++DependencyIndex) { FTickFunction* TickFunction = TickFunctions[DependencyIndex]; if(TickFunction == nullptr) { continue; } FModuleDependencyContext Context(Object, *TickFunction); const FRigVMTrait_ModuleEventDependency& Dependency = Dependencies[DependencyIndex].Get<FRigVMTrait_ModuleEventDependency>(); InPredicate(Context, Dependency); // For Before-ordered dependencies, also apply to module-owned prerequisites // (e.g. ExecuteBindings_GT chained before the user event tick function), // so that external prerequisites like a pawn primary tick also gate bindings execution. if(Dependency.Ordering == EAnimNextModuleEventDependencyOrdering::Before) { for(FTickPrerequisite& Prereq : TickFunction->GetPrerequisites()) { if(Prereq.PrerequisiteObject == Object) { if(FTickFunction* PrereqTF = Prereq.Get()) { // Only propagate to game-thread prerequisites. Worker-thread tick functions // run in parallel with the game thread, so adding a game-thread actor tick // as a prerequisite would incorrectly serialize parallel work. if(!PrereqTF->bRunOnAnyThread) { FModuleDependencyContext PrereqContext(Object, *PrereqTF); InPredicate(PrereqContext, Dependency); } } } } } } })
```

<a id="sym-336601"></a>

## UE::UAF::ApplyDependenciesHelper::__anonafd7d4580102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 70 · function

```
UE::UAF::ApplyDependenciesHelper::__anonafd7d4580102()
```

Лямбда AST · строки 70–116

```
69 Захват лямбды — [WeakObject, TickFunctions = MoveTemp(TickFunctions), Dependencies = MoveTemp(Dependencies), InPredicate]
71 Объявляет — UObject* Object = WeakObject.Get();
72 Если (Object == nullptr)
74   Вызывает UE_LOGF(LogAnimation, Warning, "ApplyDependenciesHelper: Could not apply dependencies - Module Object is not valid.")
75   Завершает вызов без значения
78 Вызывает check(TickFunctions.Num() == Dependencies.Num())
80 Цикл — for(int32 DependencyIndex = 0; DependencyIndex < Dependencies.Num(); ++DependencyIndex)
82   Объявляет — FTickFunction* TickFunction = TickFunctions[DependencyIndex];
83   Если (TickFunction == nullptr)
85     Переходит к следующей итерации — continue;
88   Объявляет — FModuleDependencyContext Context(Object, *TickFunction);
89   Объявляет — const FRigVMTrait_ModuleEventDependency& Dependency = Dependencies[DependencyIndex].Get<FRigVMTrait_ModuleEventDependency>();
90   Вызывает InPredicate(Context, Dependency)
95   Если (Dependency.Ordering == EAnimNextModuleEventDependencyOrdering::Before)
97     Перебор — for(FTickPrerequisite& Prereq : TickFunction->GetPrerequisites())
99       Если (Prereq.PrerequisiteObject == Object)
101         Если (FTickFunction* PrereqTF = Prereq.Get())
106           Если (!PrereqTF->bRunOnAnyThread)
108             Объявляет — FModuleDependencyContext PrereqContext(Object, *PrereqTF);
109             Вызывает InPredicate(PrereqContext, Dependency)
```

<a id="sym-336602"></a>

## FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 121 · function

```
TArray<FRigVMUserWorkflow> FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows(const UObject * InSubject) const
```

AST · строки 121–258

```
123 Объявляет — TArray<FRigVMUserWorkflow> Workflows = Super::GetSupportedWorkflows(InSubject);
125 Ветка препроцессора — #if WITH_EDITOR
126   Вызывает Workflows.Emplace( TEXT("Add"), TEXT("Adds a module event dependency to this node"), ERigVMUserWorkflowType::NodeContextButton, FRigVMPerformUserWorkflowDelegate::CreateLambda([](const URigVMUserWorkflowOptions* InOptions, UObject* InController) { URigVMController* Controller = CastChecked<URigVMController>(InController); if(Controller == nullptr) { return false; } URigVMNode* Node = InOptions->GetSubject<URigVMNode>(); if(Node == nullptr) { return false; } static const FName MenuName = "UAFModuleDependenciesAddMenu"; if(!UToolMenus::Get()->IsMenuRegistered(MenuName)) { UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName); Menu->AddDynamicSection("DependencyTraits", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UAnimNextAddDependencyMenuContext* ContextObject = InMenu->FindContext<UAnimNextAddDependencyMenuContext>(); if(ContextObject == nullptr) { return; } auto OnTraitPicked = [Controller = ContextObject->Controller, Node = ContextObject->Node](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); FScopedTransaction Transaction(NSLOCTEXT("UAFModuleDependencies", "AddDependencyTraitTransaction", "Add dependency trait")); Controller->AddTrait(Node, const_cast<UScriptStruct*>(InStruct), InStruct->GetFName(), TEXT("")); }; class FStructFilter : public IStructViewerFilter { public: virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { if (InStruct->HasMetaData(TEXT("Hidden"))) { return false; } return InStruct->IsChildOf(FRigVMTrait_ModuleEventDependency::StaticStruct()) && InStruct != FRigVMTrait_ModuleEventDependency::StaticStruct(); } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs) { return false; }; }; FToolMenuSection& Section = InMenu->AddSection("DependencyTraits"); FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); FStructViewerInitializationOptions InitOptions; InitOptions.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; InitOptions.StructFilter = MakeShared<FStructFilter>(); Section.AddEntry( FToolMenuEntry::InitWidget( "Traits", SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ StructViewerModule.CreateStructViewer(InitOptions, FOnStructPicked::CreateLambda(OnTraitPicked)) ], FText::GetEmpty(), true, false, true)); })); } UAnimNextAddDependencyMenuContext* ContextObject = NewObject<UAnimNextAddDependencyMenuContext>(); ContextObject->Controller = Controller; ContextObject->Node = Node; FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(ContextObject)), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) ); return true; }), URigVMUserWorkflowOptions::StaticClass())
220   Вызывает Workflows.Emplace( TEXT("Remove Dependency"), TEXT("Removes this module event dependency from this node"), ERigVMUserWorkflowType::PinContext, FRigVMPerformUserWorkflowDelegate::CreateLambda([](const URigVMUserWorkflowOptions* InOptions, UObject* InController) { URigVMController* Controller = CastChecked<URigVMController>(InController); if(Controller == nullptr) { return false; } URigVMPin* Pin = InOptions->GetSubject<URigVMPin>(); if(Pin == nullptr) { return false; } if(!Pin->IsTraitPin() || Pin->GetTraitScriptStruct() == nullptr || !Pin->GetTraitScriptStruct()->IsChildOf(FRigVMTrait_ModuleEventDependency::StaticStruct())) { return false; } URigVMPin* TraitPin = Pin->GetNode()->FindTrait(Pin); if(TraitPin == nullptr) { return false; } FScopedTransaction Transaction(NSLOCTEXT("UAFModuleDependencies", "RemoveDependencyTraitTransaction", "Remove dependency trait")); Controller->RemoveTrait(Pin->GetNode(), TraitPin->GetFName()); return true; }), URigVMUserWorkflowOptions::StaticClass())
257 Возвращает Workflows
```

<a id="sym-336603"></a>

## FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows::__anonafd7d4580202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 131 · function

```
FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows::__anonafd7d4580202(const URigVMUserWorkflowOptions* InOptions, UObject* InController)
```

Лямбда AST · строки 131–217

```
130 Захват лямбды — []
132 Объявляет — URigVMController* Controller = CastChecked<URigVMController>(InController);
133 Если (Controller == nullptr)
135   Возвращает false
138 Объявляет — URigVMNode* Node = InOptions->GetSubject<URigVMNode>();
139 Если (Node == nullptr)
141   Возвращает false
144 Объявляет — static const FName MenuName = "UAFModuleDependenciesAddMenu";
145 Если (!UToolMenus::Get()->IsMenuRegistered(MenuName))
147   Объявляет — UToolMenu* Menu = UToolMenus::Get()->RegisterMenu(MenuName);
148   Вызывает Menu->AddDynamicSection("DependencyTraits", FNewToolMenuDelegate::CreateLambda([](UToolMenu* InMenu) { UAnimNextAddDependencyMenuContext* ContextObject = InMenu->FindContext<UAnimNextAddDependencyMenuContext>(); if(ContextObject == nullptr) { return; } auto OnTraitPicked = [Controller = ContextObject->Controller, Node = ContextObject->Node](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); FScopedTransaction Transaction(NSLOCTEXT("UAFModuleDependencies", "AddDependencyTraitTransaction", "Add dependency trait")); Controller->AddTrait(Node, const_cast<UScriptStruct*>(InStruct), InStruct->GetFName(), TEXT("")); }; class FStructFilter : public IStructViewerFilter { public: virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { if (InStruct->HasMetaData(TEXT("Hidden"))) { return false; } return InStruct->IsChildOf(FRigVMTrait_ModuleEventDependency::StaticStruct()) && InStruct != FRigVMTrait_ModuleEventDependency::StaticStruct(); } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs) { return false; }; }; FToolMenuSection& Section = InMenu->AddSection("DependencyTraits"); FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer"); FStructViewerInitializationOptions InitOptions; InitOptions.NameTypeToDisplay = EStructViewerNameTypeToDisplay::DisplayName; InitOptions.StructFilter = MakeShared<FStructFilter>(); Section.AddEntry( FToolMenuEntry::InitWidget( "Traits", SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ StructViewerModule.CreateStructViewer(InitOptions, FOnStructPicked::CreateLambda(OnTraitPicked)) ], FText::GetEmpty(), true, false, true)); }))
204 Объявляет — UAnimNextAddDependencyMenuContext* ContextObject = NewObject<UAnimNextAddDependencyMenuContext>();
205 Записывает в ContextObject->Controller значение Controller
206 Записывает в ContextObject->Node значение Node
208 Вызывает FSlateApplication::Get().PushMenu( FSlateApplication::Get().GetInteractiveTopLevelWindows()[0], FWidgetPath(), UToolMenus::Get()->GenerateWidget(MenuName, FToolMenuContext(ContextObject)), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect(FPopupTransitionEffect::ContextMenu) )
216 Возвращает true
```

<a id="sym-336604"></a>

## FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows::__anonafd7d4580202::__anonafd7d4580302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 149 · function

```
FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows::__anonafd7d4580202::__anonafd7d4580302(UToolMenu* InMenu)
```

Лямбда AST · строки 149–201

```
148 Захват лямбды — []
150 Объявляет — UAnimNextAddDependencyMenuContext* ContextObject = InMenu->FindContext<UAnimNextAddDependencyMenuContext>();
151 Если (ContextObject == nullptr)
153   Завершает вызов без значения
156 Объявляет — auto OnTraitPicked = [Controller = ContextObject->Controller, Node = ContextObject->Node](const UScriptStruct* InStruct) { FSlateApplication::Get().DismissAllMenus(); FScopedTransaction Transaction(NSLOCTEXT("UAFModuleDependencies", "AddDependencyTraitTransaction", "Add dependency trait")); Controller->AddTrait(Node, const_cast<UScriptStruct*>(InStruct), InStruct->GetFName(), TEXT("")); };
164 Операция — class FStructFilter : public IStructViewerFilter { public: virtual bool IsStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const UScriptStruct* InStruct, TSharedRef<FStructViewerFilterFuncs> InFilterFuncs) override { if (InStruct->HasMetaData(TEXT("Hidden"))) { return false; } return InStruct->IsChildOf(FRigVMTrait_ModuleEventDependency::StaticStruct()) && InStruct != FRigVMTrait_ModuleEventDependency::StaticStruct(); } virtual bool IsUnloadedStructAllowed(const FStructViewerInitializationOptions& InInitOptions, const FSoftObjectPath& InStructPath, TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs) { return false; }; }
183 Объявляет — FToolMenuSection& Section = InMenu->AddSection("DependencyTraits");
184 Объявляет — FStructViewerModule& StructViewerModule = FModuleManager::LoadModuleChecked<FStructViewerModule>("StructViewer");
185 Объявляет — FStructViewerInitializationOptions InitOptions;
186 Записывает в InitOptions.NameTypeToDisplay значение EStructViewerNameTypeToDisplay::DisplayName
187 Записывает в InitOptions.StructFilter значение MakeShared<FStructFilter>()
188 Вызывает Section.AddEntry( FToolMenuEntry::InitWidget( "Traits", SNew(SBox) .WidthOverride(300.0f) .HeightOverride(400.0f) [ StructViewerModule.CreateStructViewer(InitOptions, FOnStructPicked::CreateLambda(OnTraitPicked)) ], FText::GetEmpty(), true, false, true))
```

<a id="sym-336605"></a>

## FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows::__anonafd7d4580202::__anonafd7d4580302::__anonafd7d4580402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 157 · function

```
FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows::__anonafd7d4580202::__anonafd7d4580302::__anonafd7d4580402(const UScriptStruct* InStruct)
```

Лямбда AST · строки 157–162

```
156 Захват лямбды — [Controller = ContextObject->Controller, Node = ContextObject->Node]
158 Вызывает FSlateApplication::Get().DismissAllMenus()
160 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UAFModuleDependencies", "AddDependencyTraitTransaction", "Add dependency trait"));
161 Вызывает Controller->AddTrait(Node, const_cast<UScriptStruct*>(InStruct), InStruct->GetFName(), TEXT(""))
```

<a id="sym-336606"></a>

## FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows::__anonafd7d4580202::__anonafd7d4580302::FStructFilter::IsStructAllowed

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 167 · function

```
bool FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows::__anonafd7d4580202::__anonafd7d4580302::FStructFilter::IsStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const UScriptStruct * InStruct,TSharedRef<FStructViewerFilterFuncs> InFilterFuncs)
```

AST · строки 167–175

```
169 Если (InStruct->HasMetaData(TEXT("Hidden")))
171   Возвращает false
174 Возвращает InStruct->IsChildOf(FRigVMTrait_ModuleEventDependency::StaticStruct()) && InStruct != FRigVMTrait_ModuleEventDependency::StaticStruct()
```

<a id="sym-336607"></a>

## FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows::__anonafd7d4580202::__anonafd7d4580302::FStructFilter::IsUnloadedStructAllowed

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 177 · function

```
bool FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows::__anonafd7d4580202::__anonafd7d4580302::FStructFilter::IsUnloadedStructAllowed(const FStructViewerInitializationOptions & InInitOptions,const FSoftObjectPath & InStructPath,TSharedRef<class FStructViewerFilterFuncs> InFilterFuncs)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 177–180

```
179 Возвращает false
```

<a id="sym-336608"></a>

## FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows::__anonafd7d4580502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 225 · function

```
FRigUnit_AnimNextModuleDependenciesBase::GetSupportedWorkflows::__anonafd7d4580502(const URigVMUserWorkflowOptions* InOptions, UObject* InController)
```

Лямбда AST · строки 225–253

```
224 Захват лямбды — []
226 Объявляет — URigVMController* Controller = CastChecked<URigVMController>(InController);
227 Если (Controller == nullptr)
229   Возвращает false
232 Объявляет — URigVMPin* Pin = InOptions->GetSubject<URigVMPin>();
233 Если (Pin == nullptr)
235   Возвращает false
238 Если (!Pin->IsTraitPin() || Pin->GetTraitScriptStruct() == nullptr || !Pin->GetTraitScriptStruct()->IsChildOf(FRigVMTrait_ModuleEventDependency::StaticStruct()))
240   Возвращает false
243 Объявляет — URigVMPin* TraitPin = Pin->GetNode()->FindTrait(Pin);
244 Если (TraitPin == nullptr)
246   Возвращает false
249 Объявляет — FScopedTransaction Transaction(NSLOCTEXT("UAFModuleDependencies", "RemoveDependencyTraitTransaction", "Remove dependency trait"));
250 Вызывает Controller->RemoveTrait(Pin->GetNode(), TraitPin->GetFName())
252 Возвращает true
```

<a id="sym-336609"></a>

## FRigVMTrait_ModuleEventDependency::FRigVMTrait_ModuleEventDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 260 · function

```
FRigVMTrait_ModuleEventDependency::FRigVMTrait_ModuleEventDependency()
```

AST · строки 260–264

```
261 Инициализирует — : Ordering(EAnimNextModuleEventDependencyOrdering::Before) , EventName(FRigUnit_AnimNextPrePhysicsEvent::DefaultEventName)
263 Пустое тело функции.
```

<a id="sym-336610"></a>

## FRigUnit_AnimNextModuleAddDependencies_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 266 · function

```
FRigUnit_AnimNextModuleAddDependencies_Execute()
```

AST · строки 266–272

```
268 Вызывает UE::UAF::ApplyDependenciesHelper(ExecuteContext, [](const UE::UAF::FModuleDependencyContext& InContext, const FRigVMTrait_ModuleEventDependency& InDependency) { InDependency.OnAddDependency(InContext); })
```

<a id="sym-336611"></a>

## FRigUnit_AnimNextModuleAddDependencies_Execute::__anonafd7d4580602

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 269 · function

```
FRigUnit_AnimNextModuleAddDependencies_Execute::__anonafd7d4580602(const UE::UAF::FModuleDependencyContext& InContext, const FRigVMTrait_ModuleEventDependency& InDependency)
```

Лямбда AST · строки 269–271

```
268 Захват лямбды — []
270 Вызывает InDependency.OnAddDependency(InContext)
```

<a id="sym-336612"></a>

## FRigUnit_AnimNextModuleRemoveDependencies_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 274 · function

```
FRigUnit_AnimNextModuleRemoveDependencies_Execute()
```

AST · строки 274–280

```
276 Вызывает UE::UAF::ApplyDependenciesHelper(ExecuteContext, [](const UE::UAF::FModuleDependencyContext& InContext, const FRigVMTrait_ModuleEventDependency& InDependency) { InDependency.OnRemoveDependency(InContext); })
```

<a id="sym-336613"></a>

## FRigUnit_AnimNextModuleRemoveDependencies_Execute::__anonafd7d4580702

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEventDependencies.cpp, строка 277 · function

```
FRigUnit_AnimNextModuleRemoveDependencies_Execute::__anonafd7d4580702(const UE::UAF::FModuleDependencyContext& InContext, const FRigVMTrait_ModuleEventDependency& InDependency)
```

Лямбда AST · строки 277–279

```
276 Захват лямбды — []
278 Вызывает InDependency.OnRemoveDependency(InContext)
```

<a id="sym-336614"></a>

## FRigUnit_AnimNextExecuteBindings_GT_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEvents.cpp, строка 21 · function

```
FRigUnit_AnimNextExecuteBindings_GT_Execute()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-336615"></a>

## FRigUnit_AnimNextExecuteBindings_GT::GetBindingFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEvents.cpp, строка 25 · function

```
UE::UAF::FTickFunctionBindingFunction FRigUnit_AnimNextExecuteBindings_GT::GetBindingFunction() const
```

AST · строки 25–35

```
27 Возвращает [](const UE::UAF::FTickFunctionBindingContext& InContext, FTickFunction& InTickFunction) { const bool bHighPriority = UE::UAF::CVars::CVarHighPriorityAnimNextExecuteBindingsTick.GetValueOnGameThread(); if (InTickFunction.bHighPriority != bHighPriority) { InTickFunction.SetPriorityIncludingPrerequisites(bHighPriority); } }
```

<a id="sym-336616"></a>

## FRigUnit_AnimNextExecuteBindings_GT::GetBindingFunction::__anon9e258de40102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEvents.cpp, строка 28 · function

```
FRigUnit_AnimNextExecuteBindings_GT::GetBindingFunction::__anon9e258de40102(const UE::UAF::FTickFunctionBindingContext& InContext, FTickFunction& InTickFunction)
```

Лямбда AST · строки 28–34

```
27 Захват лямбды — []
29 Объявляет — const bool bHighPriority = UE::UAF::CVars::CVarHighPriorityAnimNextExecuteBindingsTick.GetValueOnGameThread();
30 Если (InTickFunction.bHighPriority != bHighPriority)
32   Вызывает InTickFunction.SetPriorityIncludingPrerequisites(bHighPriority)
```

<a id="sym-336617"></a>

## FRigUnit_AnimNextExecuteBindings_WT_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEvents.cpp, строка 37 · function

```
FRigUnit_AnimNextExecuteBindings_WT_Execute()
```

AST · строки 37–39

```
38 Пустое тело функции.
```

<a id="sym-336618"></a>

## FRigUnit_AnimNextExecuteBindings_WT::GetBindingFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEvents.cpp, строка 41 · function

```
UE::UAF::FTickFunctionBindingFunction FRigUnit_AnimNextExecuteBindings_WT::GetBindingFunction() const
```

AST · строки 41–51

```
43 Возвращает [](const UE::UAF::FTickFunctionBindingContext& InContext, FTickFunction& InTickFunction) { const bool bHighPriority = UE::UAF::CVars::CVarHighPriorityAnimNextExecuteBindingsTick.GetValueOnGameThread(); if (InTickFunction.bHighPriority != bHighPriority) { InTickFunction.SetPriorityIncludingPrerequisites(bHighPriority); } }
```

<a id="sym-336619"></a>

## FRigUnit_AnimNextExecuteBindings_WT::GetBindingFunction::__anon9e258de40202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEvents.cpp, строка 44 · function

```
FRigUnit_AnimNextExecuteBindings_WT::GetBindingFunction::__anon9e258de40202(const UE::UAF::FTickFunctionBindingContext& InContext, FTickFunction& InTickFunction)
```

Лямбда AST · строки 44–50

```
43 Захват лямбды — []
45 Объявляет — const bool bHighPriority = UE::UAF::CVars::CVarHighPriorityAnimNextExecuteBindingsTick.GetValueOnGameThread();
46 Если (InTickFunction.bHighPriority != bHighPriority)
48   Вызывает InTickFunction.SetPriorityIncludingPrerequisites(bHighPriority)
```

<a id="sym-336620"></a>

## FRigUnit_AnimNextInitializeEvent_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEvents.cpp, строка 53 · function

```
FRigUnit_AnimNextInitializeEvent_Execute()
```

AST · строки 53–55

```
54 Пустое тело функции.
```

<a id="sym-336621"></a>

## FRigUnit_AnimNextUserEvent::GetUnitSubTitle

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEvents.cpp, строка 57 · function

```
FString FRigUnit_AnimNextUserEvent::GetUnitSubTitle() const
```

AST · строки 57–66

```
59 Объявляет — FString Subtitle = UEnum::GetDisplayValueAsText<ETickingGroup>(TickGroup).ToString();
60 Если (SortOrder != 0)
62   Вызывает Subtitle.Appendf(TEXT(" (%d)"), SortOrder)
65 Возвращает Subtitle
```

<a id="sym-336622"></a>

## FRigUnit_AnimNextUserEvent::GetBindingFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEvents.cpp, строка 68 · function

```
UE::UAF::FTickFunctionBindingFunction FRigUnit_AnimNextUserEvent::GetBindingFunction() const
```

AST · строки 68–74

```
70 Возвращает [TickGroup = TickGroup](const UE::UAF::FTickFunctionBindingContext& InContext, FTickFunction& InTickFunction) { InTickFunction.TickGroup = TickGroup; }
```

<a id="sym-336623"></a>

## FRigUnit_AnimNextUserEvent::GetBindingFunction::__anon9e258de40302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEvents.cpp, строка 71 · function

```
FRigUnit_AnimNextUserEvent::GetBindingFunction::__anon9e258de40302(const UE::UAF::FTickFunctionBindingContext& InContext, FTickFunction& InTickFunction)
```

Лямбда AST · строки 71–73

```
70 Захват лямбды — [TickGroup = TickGroup]
72 Записывает в InTickFunction.TickGroup значение TickGroup
```

<a id="sym-336624"></a>

## FRigUnit_AnimNextPrePhysicsEvent_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEvents.cpp, строка 76 · function

```
FRigUnit_AnimNextPrePhysicsEvent_Execute()
```

AST · строки 76–78

```
77 Пустое тело функции.
```

<a id="sym-336625"></a>

## FRigUnit_AnimNextPostPhysicsEvent_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigUnit_AnimNextModuleEvents.cpp, строка 80 · function

```
FRigUnit_AnimNextPostPhysicsEvent_Execute()
```

AST · строки 80–82

```
81 Пустое тело функции.
```

<a id="sym-336626"></a>

## FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction.cpp, строка 8 · function

```
FString FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction::GetDisplayName() const
```

AST · строки 8–11

```
10 Возвращает StaticStruct()->GetDisplayNameText().ToString()
```

<a id="sym-336627"></a>

## FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction::OnAddDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction.cpp, строка 14 · function

```
void FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction::OnAddDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

AST · строки 14–46

```
16 Объявляет — UActorComponent* AnimNextComponent = Cast<UActorComponent>(InContext.Object);
17 Если (AnimNextComponent == nullptr)
19   Вызывает UE_LOGF(LogAnimation, Warning, "FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction: Could not add dependency for component of class [%ls] - UAF Component is not valid.", *GetNameSafe(ComponentClass))
20   Завершает вызов без значения
23 Объявляет — AActor* Actor = AnimNextComponent->GetOwner();
24 Если (Actor == nullptr)
26   Вызывает UE_LOGF(LogAnimation, Warning, "FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction: Could not add dependency for component of class [%ls] - UAF Component has no valid owner.", *GetNameSafe(ComponentClass))
27   Завершает вызов без значения
30 Объявляет — UActorComponent* TargetComponent = Actor->GetComponentByClass(ComponentClass);
31 Если (TargetComponent == nullptr)
33   Вызывает UE_LOGF(LogAnimation, Log, "FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction: Could not add dependency for component of class [%ls] - [%ls] does not have that component.", *GetNameSafe(ComponentClass), *Actor->GetName())
35   Завершает вызов без значения
38 Если (Ordering == EAnimNextModuleEventDependencyOrdering::Before)
40   Вызывает InContext.TickFunction.AddPrerequisite(TargetComponent, TargetComponent->PrimaryComponentTick)
42 Иначе
44   Вызывает TargetComponent->PrimaryComponentTick.AddPrerequisite(AnimNextComponent, InContext.TickFunction)
```

<a id="sym-336628"></a>

## FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction::OnRemoveDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction.cpp, строка 48 · function

```
void FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction::OnRemoveDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

AST · строки 48–80

```
50 Объявляет — UActorComponent* AnimNextComponent = Cast<UActorComponent>(InContext.Object);
51 Если (AnimNextComponent == nullptr)
53   Вызывает UE_LOGF(LogAnimation, Warning, "FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction: Could not remove dependency for component of class [%ls] - UAF Component is not valid.", *GetNameSafe(ComponentClass))
54   Завершает вызов без значения
57 Объявляет — AActor* Actor = AnimNextComponent->GetOwner();
58 Если (Actor == nullptr)
60   Вызывает UE_LOGF(LogAnimation, Warning, "FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction: Could not remove dependency for component of class [%ls] - UAF Component has no valid owner.", *GetNameSafe(ComponentClass))
61   Завершает вызов без значения
64 Объявляет — UActorComponent* TargetComponent = Actor->GetComponentByClass(ComponentClass);
65 Если (TargetComponent == nullptr)
67   Вызывает UE_LOGF(LogAnimation, Log, "FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction: Could not remove dependency for component of class [%ls] - [%ls] does not have that component.", *GetNameSafe(ComponentClass), *Actor->GetName())
69   Завершает вызов без значения
72 Если (Ordering == EAnimNextModuleEventDependencyOrdering::Before)
74   Вызывает InContext.TickFunction.RemovePrerequisite(TargetComponent, TargetComponent->PrimaryComponentTick)
76 Иначе
78   Вызывает TargetComponent->PrimaryComponentTick.RemovePrerequisite(AnimNextComponent, InContext.TickFunction)
```

<a id="sym-336629"></a>

## FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction.h, строка 19 · prototype

```
FString FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336626)

<a id="sym-336630"></a>

## FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction::OnAddDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction.h, строка 23 · prototype

```
void FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction::OnAddDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336627)

Комментарий исходника

```
FAnimNextModuleEventDependency interface
```

<a id="sym-336631"></a>

## FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction::OnRemoveDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction.h, строка 24 · prototype

```
void FRigVMTrait_ModuleEventDependency_ActorComponentClassPrimaryTickFunction::OnRemoveDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336628)

<a id="sym-336632"></a>

## FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction.cpp, строка 8 · function

```
FString FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction::GetDisplayName() const
```

AST · строки 8–11

```
10 Возвращает StaticStruct()->GetDisplayNameText().ToString()
```

<a id="sym-336633"></a>

## FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction::OnAddDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction.cpp, строка 14 · function

```
void FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction::OnAddDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

AST · строки 14–37

```
16 Объявляет — UActorComponent* AnimNextComponent = Cast<UActorComponent>(InContext.Object);
17 Если (AnimNextComponent == nullptr)
19   Вызывает UE_LOGF(LogAnimation, Warning, "FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction: Could not add dependency for component [%ls] - UAF Component is not valid.", *GetNameSafe(Component))
20   Завершает вызов без значения
23 Если (Component == nullptr)
25   Вызывает UE_LOGF(LogAnimation, Warning, "FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction: Could not add dependency - Component is not valid.")
26   Завершает вызов без значения
29 Если (Ordering == EAnimNextModuleEventDependencyOrdering::Before)
31   Вызывает InContext.TickFunction.AddPrerequisite(Component, Component->PrimaryComponentTick)
33 Иначе
35   Вызывает Component->PrimaryComponentTick.AddPrerequisite(AnimNextComponent, InContext.TickFunction)
```

<a id="sym-336634"></a>

## FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction::OnRemoveDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction.cpp, строка 39 · function

```
void FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction::OnRemoveDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

AST · строки 39–62

```
41 Объявляет — UActorComponent* AnimNextComponent = Cast<UActorComponent>(InContext.Object);
42 Если (AnimNextComponent == nullptr)
44   Вызывает UE_LOGF(LogAnimation, Warning, "FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction: Could not remove dependency for component [%ls] - UAF Component is not valid.", *GetNameSafe(Component))
45   Завершает вызов без значения
48 Если (Component == nullptr)
50   Вызывает UE_LOGF(LogAnimation, Warning, "FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction: Could not remove dependency - Component is not valid.")
51   Завершает вызов без значения
54 Если (Ordering == EAnimNextModuleEventDependencyOrdering::Before)
56   Вызывает InContext.TickFunction.RemovePrerequisite(Component, Component->PrimaryComponentTick)
58 Иначе
60   Вызывает Component->PrimaryComponentTick.RemovePrerequisite(AnimNextComponent, InContext.TickFunction)
```

<a id="sym-336635"></a>

## FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction.h, строка 18 · prototype

```
FString FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336632)

<a id="sym-336636"></a>

## FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction::OnAddDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction.h, строка 22 · prototype

```
void FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction::OnAddDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336633)

Комментарий исходника

```
FAnimNextModuleEventDependency interface
```

<a id="sym-336637"></a>

## FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction::OnRemoveDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction.h, строка 23 · prototype

```
void FRigVMTrait_ModuleEventDependency_ActorComponentPrimaryTickFunction::OnRemoveDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336634)

<a id="sym-336638"></a>

## FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction.cpp, строка 8 · function

```
FString FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction::GetDisplayName() const
```

AST · строки 8–11

```
10 Возвращает StaticStruct()->GetDisplayNameText().ToString()
```

<a id="sym-336639"></a>

## FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction::OnAddDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction.cpp, строка 14 · function

```
void FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction::OnAddDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

AST · строки 14–38

```
16 Объявляет — UActorComponent* AnimNextComponent = Cast<UActorComponent>(InContext.Object);
17 Если (AnimNextComponent == nullptr)
19   Вызывает UE_LOGF(LogAnimation, Warning, "FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction: Could not add dependency for Actor - UAF Component is not valid.")
20   Завершает вызов без значения
23 Объявляет — AActor* Actor = AnimNextComponent->GetOwner();
24 Если (Actor == nullptr)
26   Вызывает UE_LOGF(LogAnimation, Warning, "FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction: Could not add dependency for Actor - UAF Component has no valid owner.")
27   Завершает вызов без значения
30 Если (Ordering == EAnimNextModuleEventDependencyOrdering::Before)
32   Вызывает InContext.TickFunction.AddPrerequisite(Actor, Actor->PrimaryActorTick)
34 Иначе
36   Вызывает Actor->PrimaryActorTick.AddPrerequisite(AnimNextComponent, InContext.TickFunction)
```

<a id="sym-336640"></a>

## FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction::OnRemoveDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction.cpp, строка 40 · function

```
void FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction::OnRemoveDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

AST · строки 40–64

```
42 Объявляет — UActorComponent* AnimNextComponent = Cast<UActorComponent>(InContext.Object);
43 Если (AnimNextComponent == nullptr)
45   Вызывает UE_LOGF(LogAnimation, Warning, "FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction: Could not remove dependency for Actor - UAF Component is not valid.")
46   Завершает вызов без значения
49 Объявляет — AActor* Actor = AnimNextComponent->GetOwner();
50 Если (Actor == nullptr)
52   Вызывает UE_LOGF(LogAnimation, Warning, "FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction: Could not remove dependency for Actor")
53   Завершает вызов без значения
56 Если (Ordering == EAnimNextModuleEventDependencyOrdering::Before)
58   Вызывает InContext.TickFunction.RemovePrerequisite(Actor, Actor->PrimaryActorTick)
60 Иначе
62   Вызывает Actor->PrimaryActorTick.RemovePrerequisite(AnimNextComponent, InContext.TickFunction)
```

<a id="sym-336641"></a>

## FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction::GetDisplayName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction.h, строка 18 · prototype

```
FString FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction::GetDisplayName() const
```

[Разбор связанной реализации](symbols-0337.md#sym-336638)

<a id="sym-336642"></a>

## FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction::OnAddDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction.h, строка 22 · prototype

```
void FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction::OnAddDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336639)

Комментарий исходника

```
FAnimNextModuleEventDependency interface
```

<a id="sym-336643"></a>

## FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction::OnRemoveDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/RigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction.h, строка 23 · prototype

```
void FRigVMTrait_ModuleEventDependency_ActorPrimaryTickFunction::OnRemoveDependency(const UE::UAF::FModuleDependencyContext & InContext) const
```

[Разбор связанной реализации](symbols-0337.md#sym-336640)

<a id="sym-336644"></a>

## UE::UAF::Private::FSystemPool::FlushPendingActions

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 41 · function

```
void UE::UAF::Private::FSystemPool::FlushPendingActions()
```

AST · строки 41–55

```
43 Объявляет — using namespace UE::UAF;
45 Объявляет — TUniqueFunction<void()> PendingAction;
46 Цикл с условием — while (PendingDeletes.Dequeue(PendingAction))
48   Вызывает PendingAction()
51 Цикл с условием — while (PendingActions.Dequeue(PendingAction))
53   Вызывает PendingAction()
```

<a id="sym-336645"></a>

## UE::UAF::Private::FSystemPool::AddReferencedObjects

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 58 · function

```
void UE::UAF::Private::FSystemPool::AddReferencedObjects(FReferenceCollector & Collector)
```

AST · строки 58–66

```
60 Объявляет — UE::TReadScopeLock InstancesLockScope(SystemInstancesLock);
62 Перебор — for (FAnimNextModuleInstance& Instance : SystemInstances)
64   Вызывает Collector.AddPropertyReferencesWithStructARO(FAnimNextModuleInstance::StaticStruct(), &Instance)
```

<a id="sym-336646"></a>

## UE::UAF::Private::FSystemPool::GetReferencerName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 68 · function

```
FString UE::UAF::Private::FSystemPool::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "UAFSystemPool". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает TEXT("UAFSystemPool")
```

<a id="sym-336647"></a>

## UE::UAF::Private::GetPool

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 76 · function

```
FSystemPool & UE::UAF::Private::GetPool()
```

Границы Ctags · строки 76–80

```
78 Вызывает checkf(GPool, TEXT("UAF system pool is not initialized"))
79 Возвращает *GPool
```

<a id="sym-336648"></a>

## UE::UAF::Private::SystemPoolOnPreExit

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 84 · function

```
void UE::UAF::Private::SystemPoolOnPreExit()
```

AST · строки 84–89

```
86 Вызывает GetPool().FlushPendingActions()
88 Вызывает FCoreDelegates::OnEnginePreExit.Remove(GSystemPoolPreExitHandle)
```

<a id="sym-336649"></a>

## UE::UAF::FCustomSystemDeleter::FCustomSystemDeleter

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 97 · function

```
UE::UAF::FCustomSystemDeleter::FCustomSystemDeleter(TPoolHandle<FAnimNextModuleInstance> InHandle)
```

AST · строки 97–100

```
98 Инициализирует — : Handle(InHandle)
99 Пустое тело функции.
```

<a id="sym-336650"></a>

## UE::UAF::FCustomSystemDeleter::operator ()

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 102 · function

```
void UE::UAF::FCustomSystemDeleter::operator ()(FAnimNextModuleInstance * InInstance) const
```

AST · строки 102–119

```
104 Объявляет — using namespace UE::UAF;
105 Вызывает check(IsInGameThread())
106 Если (InInstance)
108   Вызывает check(InInstance == &Private::GetPool().SystemInstances.Get(Handle))
109   Ветка препроцессора — #if WITH_EDITOR
110     Записывает в InInstance->bHasBeenQueuedForRelease значение true
113   Вызывает Private::GetPool().PendingDeletes.Enqueue([Handle = Handle]() { UE::TWriteScopeLock InstancesLockScope(Private::GetPool().SystemInstancesLock); Private::GetPool().SystemInstances.Release(Handle); })
```

<a id="sym-336651"></a>

## UE::UAF::FCustomSystemDeleter::operator ()::__anon2692a0380102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 114 · function

```
UE::UAF::FCustomSystemDeleter::operator ()::__anon2692a0380102()
```

Лямбда AST · строки 114–117

```
113 Захват лямбды — [Handle = Handle]
115 Объявляет — UE::TWriteScopeLock InstancesLockScope(Private::GetPool().SystemInstancesLock);
116 Вызывает Private::GetPool().SystemInstances.Release(Handle)
```

<a id="sym-336652"></a>

## UE::UAF::FSystemReference::FSystemReference

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 125 · function

```
UE::UAF::FSystemReference::FSystemReference(FAnimNextModuleInstance & InInstance)
```

AST · строки 125–128

```
126 Инициализирует — : Ptr(InInstance.AsShared())
127 Пустое тело функции.
```

<a id="sym-336653"></a>

## UE::UAF::FSystemReference::FSystemReference

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 130 · function

```
UE::UAF::FSystemReference::FSystemReference(TConstStructView<FUAFSystemFactoryAsset> AssetData,UObject * InObject,EAnimNextModuleInitMethod InitMethod)
```

AST · строки 130–167

```
132 Вызывает check(IsInGameThread() || IsInParallelGameThread())
134 Вызывает LLM_SCOPE_BYNAME(TEXT("UAF"))
136 Вызывает check(AssetData.Get().Validate())
138 Объявляет — FUAFSystemFactoryParams FactoryParams;
139 Объявляет — const UUAFSystem* System = nullptr;
142 Если (AssetData.GetScriptStruct()->IsChildOf<FUAFSystemFactoryAsset_System>())
144   Записывает в System значение AssetData.Get<FUAFSystemFactoryAsset_System>().System.Get()
146 Иначе
148   Записывает в FactoryParams значение FSystemFactory::GetDefaultParamsForAsset(AssetData)
149   Записывает в System значение FSystemFactory::BuildSystem(FactoryParams.GetBuilder())
152 Если (System == nullptr)
154   Завершает вызов без значения
157 Объявляет — FAnimNextModuleInstance* Instance = nullptr;
158 Объявляет — TPoolHandle<FAnimNextModuleInstance> Handle;
160 Объявляет — UE::TWriteScopeLock InstancesLockScope(Private::GetPool().SystemInstancesLock);
161 Записывает в Handle значение Private::GetPool().SystemInstances.Emplace(System, InObject, InitMethod)
162 Записывает в Instance значение &Private::GetPool().SystemInstances.Get(Handle)
164 Записывает в Ptr значение TSharedPtr<FAnimNextModuleInstance>(Instance, FCustomSystemDeleter(Handle))
165 Вызывает Instance->Initialize(FactoryParams)
```

<a id="sym-336654"></a>

## UE::UAF::FSystemReference::FSystemReference

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 169 · function

```
UE::UAF::FSystemReference::FSystemReference(FSystemReference && InOther)
```

AST · строки 169–172

```
171 Записывает в Ptr значение MoveTemp(InOther.Ptr)
```

<a id="sym-336655"></a>

## UE::UAF::FSystemReference::operator =

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 174 · function

```
FSystemReference & UE::UAF::FSystemReference::operator =(FSystemReference && InOther)
```

Границы Ctags · строки 174–178

```
176 Записывает в Ptr значение MoveTemp(InOther.Ptr)
177 Возвращает *this
```

<a id="sym-336656"></a>

## UE::UAF::FSystemReference::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 180 · function

```
void UE::UAF::FSystemReference::Init()
```

AST · строки 180–186

```
182 Вызывает checkf(Private::GPool == nullptr, TEXT("UAF: System pool has already been created"))
183 Записывает в Private::GPool значение new Private::FSystemPool()
185 Записывает в Private::GSystemPoolPreExitHandle значение FCoreDelegates::OnEnginePreExit.AddStatic(&Private::SystemPoolOnPreExit)
```

<a id="sym-336657"></a>

## UE::UAF::FSystemReference::Destroy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 188 · function

```
void UE::UAF::FSystemReference::Destroy()
```

AST · строки 188–197

```
190 Вызывает checkf(Private::GPool != nullptr, TEXT("UAF: System pool has already been destroyed"))
191 Вызывает checkf(Private::GPool->PendingActions.IsEmpty(), TEXT("UAF: System pool has pending actions that were added after Engine PreExit"))
192 Вызывает checkf(Private::GPool->PendingDeletes.IsEmpty(), TEXT("UAF: System pool has pending deletes that were added after Engine PreExit"))
193 Вызывает checkf(Private::GPool->SystemInstances.Num() == 0, TEXT("UAF: System pool is being destroyed with %d allocated entries"), Private::GPool->SystemInstances.Num())
195 Операция — delete Private::GPool
196 Записывает в Private::GPool значение nullptr
```

<a id="sym-336658"></a>

## UE::UAF::FSystemReference::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 199 · function

```
void UE::UAF::FSystemReference::Reset()
```

AST · строки 199–214

```
201 Вызывает check(IsInGameThread())
203 Если (Ptr)
205   Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
207     Вызывает Ptr->DebugDraw->RemovePrimitive()
211   Вызывает Ptr->RemoveAllTickDependencies()
212   Вызывает Ptr.Reset()
```

<a id="sym-336659"></a>

## UE::UAF::FSystemReference::IsValid

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 216 · function

```
bool UE::UAF::FSystemReference::IsValid() const
```

Возвращает результат Ptr.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 216–219

```
218 Возвращает Ptr.IsValid()
```

<a id="sym-336660"></a>

## UE::UAF::FSystemReference::GetSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 221 · function

```
const UUAFSystem * UE::UAF::FSystemReference::GetSystem() const
```

AST · строки 221–228

```
223 Если (IsValid())
225   Возвращает Ptr->GetSystem()
227 Возвращает nullptr
```

<a id="sym-336661"></a>

## UE::UAF::FSystemReference::SetEnabled

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 230 · function

```
void UE::UAF::FSystemReference::SetEnabled(bool bInEnabled) const
```

AST · строки 230–243

```
232 Объявляет — using namespace UE::UAF;
233 Если (IsValid())
235   Вызывает Private::GetPool().PendingActions.Enqueue([WeakPtr = TWeakPtr<FAnimNextModuleInstance>(Ptr), bInEnabled]() { if (TSharedPtr<FAnimNextModuleInstance> PinnedPtr = WeakPtr.Pin()) { PinnedPtr->SetEnabled(bInEnabled); } })
```

<a id="sym-336662"></a>

## UE::UAF::FSystemReference::SetEnabled::__anon2692a0380202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 236 · function

```
UE::UAF::FSystemReference::SetEnabled::__anon2692a0380202()
```

Лямбда AST · строки 236–241

```
235 Захват лямбды — [WeakPtr = TWeakPtr<FAnimNextModuleInstance>(Ptr), bInEnabled]
237 Если (TSharedPtr<FAnimNextModuleInstance> PinnedPtr = WeakPtr.Pin())
239   Вызывает PinnedPtr->SetEnabled(bInEnabled)
```

<a id="sym-336663"></a>

## UE::UAF::FSystemReference::ShowDebugDrawing

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 246 · function

```
void UE::UAF::FSystemReference::ShowDebugDrawing(bool bInShowDebugDrawing) const
```

AST · строки 246–259

```
248 Объявляет — using namespace UE::UAF;
249 Если (IsValid())
251   Вызывает Private::GetPool().PendingActions.Enqueue([WeakPtr = TWeakPtr<FAnimNextModuleInstance>(Ptr), bInShowDebugDrawing]() { if (TSharedPtr<FAnimNextModuleInstance> PinnedPtr = WeakPtr.Pin()) { PinnedPtr->ShowDebugDrawing(bInShowDebugDrawing); } })
```

<a id="sym-336664"></a>

## UE::UAF::FSystemReference::ShowDebugDrawing::__anon2692a0380302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 252 · function

```
UE::UAF::FSystemReference::ShowDebugDrawing::__anon2692a0380302()
```

Лямбда AST · строки 252–257

```
251 Захват лямбды — [WeakPtr = TWeakPtr<FAnimNextModuleInstance>(Ptr), bInShowDebugDrawing]
253 Если (TSharedPtr<FAnimNextModuleInstance> PinnedPtr = WeakPtr.Pin())
255   Вызывает PinnedPtr->ShowDebugDrawing(bInShowDebugDrawing)
```

<a id="sym-336665"></a>

## UE::UAF::FSystemReference::QueueTask

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 262 · function

```
void UE::UAF::FSystemReference::QueueTask(FName InSystemEventName,TUniqueFunction<void (const UE::UAF::FModuleTaskContext &)> && InTaskFunction,UE::UAF::ETaskRunLocation InLocation) const
```

AST · строки 262–269

```
264 Объявляет — using namespace UE::UAF;
265 Если (IsValid())
267   Вызывает Ptr->QueueTask(InSystemEventName, MoveTemp(InTaskFunction), InLocation)
```

<a id="sym-336666"></a>

## UE::UAF::FSystemReference::QueueInputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 271 · function

```
void UE::UAF::FSystemReference::QueueInputTraitEvent(FAnimNextTraitEventPtr Event) const
```

AST · строки 271–279

```
273 Объявляет — using namespace UE::UAF;
274 Вызывает QueueTask(NAME_None, [Event = MoveTemp(Event)](const FModuleTaskContext& InContext) { InContext.QueueInputTraitEvent(Event); }, ETaskRunLocation::Before)
```

<a id="sym-336667"></a>

## UE::UAF::FSystemReference::QueueInputTraitEvent::__anon2692a0380402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 275 · function

```
UE::UAF::FSystemReference::QueueInputTraitEvent::__anon2692a0380402(const FModuleTaskContext& InContext)
```

Лямбда AST · строки 275–277

```
274 Захват лямбды — [Event = MoveTemp(Event)]
276 Вызывает InContext.QueueInputTraitEvent(Event)
```

<a id="sym-336668"></a>

## UE::UAF::FSystemReference::FindTickFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 281 · function

```
const FTickFunction * UE::UAF::FSystemReference::FindTickFunction(FName InEventName) const
```

AST · строки 281–305

```
283 Объявляет — using namespace UE::UAF;
284 Вызывает check(IsInGameThread() || IsInParallelGameThread())
285 Если (!IsValid())
287   Вызывает UE_LOGFMT(LogAnimation, Warning, "FindTickFunction: Invalid system handle")
288   Возвращает nullptr
291 Объявляет — const FModuleEventTickFunction* TickFunction = Ptr->FindTickFunctionByName(InEventName);
292 Если (TickFunction == nullptr)
294   Вызывает UE_LOGFMT(LogAnimation, Warning, "FindTickFunction: Could not find event '{EventName}' in module '{ModuleName}'", InEventName, Ptr->GetAssetName())
295   Возвращает nullptr
298 Если (TickFunction->bUserEvent)
300   Возвращает TickFunction
303 Вызывает UE_LOGFMT(LogAnimation, Warning, "FindTickFunction: Event '{EventName}' in module '{ModuleName}' is not a bUserEvent, therefore cannot be exposed", InEventName, Ptr->GetAssetName())
304 Возвращает nullptr
```

<a id="sym-336669"></a>

## UE::UAF::FSystemReference::GetFirstUserEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 307 · function

```
FName UE::UAF::FSystemReference::GetFirstUserEventName() const
```

AST · строки 307–318

```
309 Вызывает check(IsInGameThread())
310 Если (!IsValid())
312   Вызывает UE_LOGFMT(LogAnimation, Warning, "GetFirstUserEventName: Invalid system handle")
313   Возвращает FName()
316 Объявляет — const FModuleEventTickFunction* TickFunction = Ptr->FindFirstUserTickFunction();
317 Возвращает TickFunction != nullptr ? TickFunction->Event.GetEventName() : FName()
```

<a id="sym-336670"></a>

## UE::UAF::FSystemReference::GetLastUserEventName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 320 · function

```
FName UE::UAF::FSystemReference::GetLastUserEventName() const
```

AST · строки 320–331

```
322 Вызывает check(IsInGameThread())
323 Если (!IsValid())
325   Вызывает UE_LOGFMT(LogAnimation, Warning, "GetLastUserEventName: Invalid system handle")
326   Возвращает FName()
329 Объявляет — const FModuleEventTickFunction* TickFunction = Ptr->FindLastUserTickFunction();
330 Возвращает TickFunction != nullptr ? TickFunction->Event.GetEventName() : FName()
```

<a id="sym-336671"></a>

## UE::UAF::FSystemReference::AddDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 333 · function

```
void UE::UAF::FSystemReference::AddDependency(UObject * InObject,FTickFunction & InTickFunction,FName InEventName,UE::UAF::ESystemDependency InDependency) const
```

AST · строки 333–358

```
335 Объявляет — using namespace UE::UAF;
336 Вызывает check(IsInGameThread())
337 Если (!IsValid())
339   Вызывает UE_LOGFMT(LogAnimation, Warning, "AddDependency: Invalid system handle")
340   Завершает вызов без значения
343 Объявляет — FModuleEventTickFunction* TickFunction = Ptr->FindTickFunctionByName(InEventName);
344 Если (TickFunction == nullptr)
346   Вызывает UE_LOGFMT(LogAnimation, Warning, "AddDependency: Could not find event '{EventName}' in module '{ModuleName}'", InEventName, Ptr->GetAssetName())
347   Завершает вызов без значения
350 Если (InDependency == ESystemDependency::Prerequisite)
352   Вызывает TickFunction->AddPrerequisite(InObject, InTickFunction)
354 Иначе
356   Вызывает TickFunction->AddSubsequent(InObject, InTickFunction)
```

<a id="sym-336672"></a>

## UE::UAF::FSystemReference::RemoveDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 360 · function

```
void UE::UAF::FSystemReference::RemoveDependency(UObject * InObject,FTickFunction & InTickFunction,FName InEventName,UE::UAF::ESystemDependency InDependency) const
```

AST · строки 360–385

```
362 Объявляет — using namespace UE::UAF;
363 Вызывает check(IsInGameThread())
364 Если (!IsValid())
366   Вызывает UE_LOGFMT(LogAnimation, Warning, "RemoveDependency: Invalid system handle")
367   Завершает вызов без значения
370 Объявляет — FModuleEventTickFunction* TickFunction = Ptr->FindTickFunctionByName(InEventName);
371 Если (TickFunction == nullptr)
373   Вызывает UE_LOGFMT(LogAnimation, Warning, "RemoveDependency: Could not find event '{EventName}' in module '{ModuleName}'", InEventName, Ptr->GetAssetName())
374   Завершает вызов без значения
377 Если (InDependency == ESystemDependency::Prerequisite)
379   Вызывает TickFunction->RemovePrerequisite(InObject, InTickFunction)
381 Иначе
383   Вызывает TickFunction->RemoveSubsequent(InObject, InTickFunction)
```

<a id="sym-336673"></a>

## UE::UAF::FSystemReference::AddSystemEventDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 387 · function

```
void UE::UAF::FSystemReference::AddSystemEventDependency(FName InSystemEventName,FUAFWeakSystemReference InOtherSystem,FName InOtherSystemEventName,UE::UAF::ESystemDependency InDependency) const
```

AST · строки 387–418

```
389 Объявляет — using namespace UE::UAF;
390 Вызывает check(IsInGameThread())
391 Если (!IsValid())
393   Вызывает UE_LOGFMT(LogAnimation, Warning, "AddDependency: Invalid system handle")
394   Завершает вызов без значения
397 Объявляет — TSharedPtr<FAnimNextModuleInstance> OtherInstance = InOtherSystem.WeakPtr.Pin();
398 Если (!OtherInstance.IsValid())
400   Вызывает UE_LOGFMT(LogAnimation, Warning, "AddDependency: Invalid other system reference")
401   Завершает вызов без значения
404 Если (Ptr == OtherInstance)
406   Вызывает UE_LOGFMT(LogAnimation, Warning, "AddDependency: Cannot add a dependency on ourselves")
407   Завершает вызов без значения
410 Объявляет — FModuleEventTickFunction* TickFunction = OtherInstance->FindTickFunctionByName(InOtherSystemEventName);
411 Если (TickFunction == nullptr)
413   Вызывает UE_LOGFMT(LogAnimation, Warning, "AddDependency: Could not find event '{EventName}' in module '{ModuleName}'", InOtherSystemEventName, OtherInstance->GetAssetName())
414   Завершает вызов без значения
417 Вызывает AddDependency(OtherInstance->GetObject(), *TickFunction, InSystemEventName, InDependency)
```

<a id="sym-336674"></a>

## UE::UAF::FSystemReference::RemoveSystemEventDependency

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 420 · function

```
void UE::UAF::FSystemReference::RemoveSystemEventDependency(FName InSystemEventName,FUAFWeakSystemReference InOtherSystem,FName InOtherSystemEventName,UE::UAF::ESystemDependency InDependency) const
```

AST · строки 420–450

```
422 Объявляет — using namespace UE::UAF;
423 Вызывает check(IsInGameThread())
424 Если (!IsValid())
426   Завершает вызов без значения
429 Объявляет — TSharedPtr<FAnimNextModuleInstance> OtherInstance = InOtherSystem.WeakPtr.Pin();
430 Если (!OtherInstance.IsValid())
432   Вызывает UE_LOGFMT(LogAnimation, Warning, "RemoveDependency: Invalid other system reference")
433   Завершает вызов без значения
436 Если (Ptr == OtherInstance)
438   Вызывает UE_LOGFMT(LogAnimation, Warning, "RemoveDependency: Cannot remove a dependency on ourselves")
439   Завершает вызов без значения
442 Объявляет — FModuleEventTickFunction* TickFunction = OtherInstance->FindTickFunctionByName(InOtherSystemEventName);
443 Если (TickFunction == nullptr)
445   Вызывает UE_LOGFMT(LogAnimation, Warning, "RemoveDependency: Could not find event '{EventName}' in module '{ModuleName}'", InOtherSystemEventName, OtherInstance->GetAssetName())
446   Завершает вызов без значения
449 Вызывает RemoveDependency(OtherInstance->GetObject(), *TickFunction, InSystemEventName, InDependency)
```

<a id="sym-336675"></a>

## UE::UAF::FSystemReference::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 452 · function

```
EPropertyBagResult UE::UAF::FSystemReference::SetVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InData) const
```

AST · строки 452–460

```
454 Объявляет — using namespace UE::UAF;
455 Если (IsValid())
457   Возвращает Ptr->SetProxyVariable(InVariable, InType, InData)
459 Возвращает EPropertyBagResult::PropertyNotFound
```

<a id="sym-336676"></a>

## UE::UAF::FSystemReference::WriteVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 462 · function

```
EPropertyBagResult UE::UAF::FSystemReference::WriteVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TArrayView<uint8>)> InFunction) const
```

AST · строки 462–470

```
464 Объявляет — using namespace UE::UAF;
465 Если (IsValid())
467   Возвращает Ptr->WriteProxyVariable(InVariable, InType, InFunction)
469 Возвращает EPropertyBagResult::PropertyNotFound
```

<a id="sym-336677"></a>

## UE::UAF::FSystemReference::ReadVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 472 · function

```
EPropertyBagResult UE::UAF::FSystemReference::ReadVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TConstArrayView<uint8>)> InFunction) const
```

AST · строки 472–479

```
474 Если (IsValid())
476   Возвращает Ptr->ReadVariableFromExternal(InVariable, InType, InFunction)
478 Возвращает EPropertyBagResult::PropertyNotFound
```

<a id="sym-336678"></a>

## UE::UAF::FSystemReference::RunEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 481 · function

```
void UE::UAF::FSystemReference::RunEvent(FName InEventName,float InDeltaTime) const
```

AST · строки 481–499

```
483 Объявляет — using namespace UE::UAF;
484 Вызывает check(IsInGameThread() || IsInParallelGameThread())
485 Если (!IsValid())
487   Вызывает UE_LOGFMT(LogAnimation, Warning, "RunEvent: Invalid system handle")
488   Завершает вызов без значения
491 Объявляет — FModuleEventTickFunction* TickFunction = Ptr->FindTickFunctionByName(InEventName);
492 Если (TickFunction == nullptr)
494   Вызывает UE_LOGFMT(LogAnimation, Warning, "RunEvent: Could not find event '{EventName}' in module '{ModuleName}'", InEventName, Ptr->GetAssetName())
495   Завершает вызов без значения
498 Вызывает TickFunction->Run(InDeltaTime)
```

<a id="sym-336679"></a>

## UE::UAF::FSystemReference::RunInitialTickInEditor

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 502 · function

```
void UE::UAF::FSystemReference::RunInitialTickInEditor() const
```

AST · строки 502–513

```
504 Если (IsValid())
507   Если ( Ptr->GetWorldType() == EWorldType::Editor || Ptr->GetWorldType() == EWorldType::EditorPreview)
510     Вызывает FModuleEventTickFunction::InitializeAndRunModule(*Ptr.Get())
```

<a id="sym-336680"></a>

## UE::UAF::FSystemReference::ReadComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 516 · function

```
bool UE::UAF::FSystemReference::ReadComponent(UScriptStruct * InComponentType,TFunctionRef<void (FConstStructView InComponentStruct)> InFunction) const
```

AST · строки 516–523

```
518 Если (IsValid())
520   Возвращает Ptr->ReadComponentFromExternal(InComponentType, InFunction)
522 Возвращает false
```

<a id="sym-336681"></a>

## UUAFEngineSubsystem::UUAFEngineSubsystem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 527 · function

```
UUAFEngineSubsystem::UUAFEngineSubsystem()
```

AST · строки 527–550

```
529 Если (!HasAnyFlags(RF_ClassDefaultObject))
531   Ветка препроцессора — #if WITH_EDITOR
532     Записывает в OnCompileJobFinishedHandle значение UUAFRigVMAsset::OnCompileJobFinished().AddUObject(this, &UUAFEngineSubsystem::OnCompileJobFinished)
535   Записывает в OnPreGarbageCollectHandle значение FCoreUObjectDelegates::GetPreGarbageCollectDelegate().AddLambda([]() { // Ensure we flush any pending releases before we perform GC, as we could // end up with spurious references to already-released systems UE::UAF::Private::GetPool().FlushPendingActions(); })
542   Записывает в OnWorldPreActorTickHandle значение FWorldDelegates::OnWorldPreActorTick.AddLambda([this](UWorld* InWorld, ELevelTick InTickType, float InDeltaSeconds) { if (InTickType == LEVELTICK_All || InTickType == LEVELTICK_ViewportsOnly) { UE::UAF::Private::GetPool().FlushPendingActions(); } })
```

<a id="sym-336682"></a>

## UUAFEngineSubsystem::UUAFEngineSubsystem::__anon2692a0380502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 536 · function

```
UUAFEngineSubsystem::UUAFEngineSubsystem::__anon2692a0380502()
```

Лямбда AST · строки 536–540

```
535 Захват лямбды — []
539 Вызывает UE::UAF::Private::GetPool().FlushPendingActions()
```

<a id="sym-336683"></a>

## UUAFEngineSubsystem::UUAFEngineSubsystem::__anon2692a0380602

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 543 · function

```
UUAFEngineSubsystem::UUAFEngineSubsystem::__anon2692a0380602(UWorld* InWorld, ELevelTick InTickType, float InDeltaSeconds)
```

Лямбда AST · строки 543–548

```
542 Захват лямбды — [this]
544 Если (InTickType == LEVELTICK_All || InTickType == LEVELTICK_ViewportsOnly)
546   Вызывает UE::UAF::Private::GetPool().FlushPendingActions()
```

<a id="sym-336684"></a>

## UUAFEngineSubsystem::BeginDestroy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 552 · function

```
void UUAFEngineSubsystem::BeginDestroy()
```

AST · строки 552–565

```
554 Вызывает Super::BeginDestroy()
556 Если (!HasAnyFlags(RF_ClassDefaultObject))
558   Ветка препроцессора — #if WITH_EDITOR
559     Вызывает UUAFRigVMAsset::OnCompileJobFinished().Remove(OnCompileJobFinishedHandle)
562   Вызывает FCoreUObjectDelegates::GetPreGarbageCollectDelegate().Remove(OnPreGarbageCollectHandle)
563   Вызывает FWorldDelegates::OnWorldPreActorTick.Remove(OnWorldPreActorTickHandle)
```

<a id="sym-336685"></a>

## UUAFEngineSubsystem::OnCompileJobFinished

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/SystemReference.cpp, строка 568 · function

```
void UUAFEngineSubsystem::OnCompileJobFinished(UUAFRigVMAsset * InAsset)
```

AST · строки 568–585

```
570 Объявляет — using namespace UE::UAF;
573 Вызывает Private::GetPool().FlushPendingActions()
575 Вызывает check(IsInGameThread())
576 Объявляет — UE::TReadScopeLock InstancesLockScope(Private::GetPool().SystemInstancesLock);
578 Перебор — for (FAnimNextModuleInstance& Instance : Private::GetPool().SystemInstances)
580   Если (Instance.GetSystem() == InAsset && ensure(Instance.bHasBeenQueuedForRelease == false))
582     Вызывает Instance.OnCompileJobFinished()
```

<a id="sym-336686"></a>

## FUAFModuleInstanceComponent::GetModuleInstancePtr

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFModuleInstanceComponent.cpp, строка 8 · function

```
FAnimNextModuleInstance * FUAFModuleInstanceComponent::GetModuleInstancePtr()
```

AST · строки 8–11

```
10 Возвращает static_cast<FAnimNextModuleInstance*>(GetAssetInstancePtr())
```

<a id="sym-336687"></a>

## FUAFModuleInstanceComponent::GetModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFModuleInstanceComponent.cpp, строка 13 · function

```
FAnimNextModuleInstance & FUAFModuleInstanceComponent::GetModuleInstance()
```

Границы Ctags · строки 13–16

```
15 Возвращает static_cast<FAnimNextModuleInstance&>(GetAssetInstance())
```

<a id="sym-336688"></a>

## FUAFModuleInstanceComponent::GetModuleInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFModuleInstanceComponent.cpp, строка 18 · function

```
const FAnimNextModuleInstance & FUAFModuleInstanceComponent::GetModuleInstance() const
```

Границы Ctags · строки 18–21

```
20 Возвращает static_cast<const FAnimNextModuleInstance&>(GetAssetInstance())
```

<a id="sym-336689"></a>

## FUAFNotifyDispatcherComponent::OnBindToInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFNotifyDispatcherComponent.cpp, строка 13 · function

```
void FUAFNotifyDispatcherComponent::OnBindToInstance()
```

AST · строки 13–20

```
16 Объявляет — FAnimNextModuleInstance& ModuleInstance = GetModuleInstance();
17 Объявляет — const FAnimNextSkeletalMeshComponentReferenceComponent& ComponentReference = ModuleInstance.GetOrAddComponent<FAnimNextSkeletalMeshComponentReferenceComponent>();
18 Записывает в SkeletalMeshComponent значение ComponentReference.GetComponent()
19 Записывает в NotifyQueue.PredictedLODLevel значение SkeletalMeshComponent ? SkeletalMeshComponent->GetPredictedLODLevel() : 0
```

<a id="sym-336690"></a>

## FUAFNotifyDispatcherComponent::OnTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFNotifyDispatcherComponent.cpp, строка 22 · function

```
void FUAFNotifyDispatcherComponent::OnTraitEvent(FAnimNextTraitEvent & Event)
```

AST · строки 22–29

```
24 Если (UE::UAF::FNotifyDispatchEvent* NotifyDispatchEvent = Event.AsType<UE::UAF::FNotifyDispatchEvent>())
26   Вызывает NotifyQueue.AddAnimNotifies(NotifyDispatchEvent->Notifies, NotifyDispatchEvent->Weight)
27   Вызывает NotifyDispatchEvent->MarkConsumed()
```

<a id="sym-336691"></a>

## FUAFNotifyDispatcherComponent::OnEndExecution

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFNotifyDispatcherComponent.cpp, строка 31 · function

```
void FUAFNotifyDispatcherComponent::OnEndExecution(float InDeltaTime)
```

AST с фрагментами · строки 31–164

```
33 Объявляет — using namespace UE::UAF;
36 Если (NotifyQueue.AnimNotifies.Num() == 0 && ActiveAnimNotifyState.Num() == 0)
38   Завершает вызов без значения
41 Объявляет — FAnimNextModuleInstance& ModuleInstance = GetModuleInstance();
43 Объявляет — TSharedPtr<FNotifyQueueDispatchEvent> NotifyQueueDispatchEvent;
44 Если (SkeletalMeshComponent != nullptr)
46   Записывает в NotifyQueueDispatchEvent значение MakeTraitEvent<FNotifyQueueDispatchEvent>()
47   Записывает в NotifyQueueDispatchEvent->WeakSkeletalMeshComponent значение SkeletalMeshComponent
48   Записывает в NotifyQueueDispatchEvent->DeltaSeconds значение InDeltaTime
51 Записывает в NotifyQueue.PredictedLODLevel значение SkeletalMeshComponent ? SkeletalMeshComponent->GetPredictedLODLevel() : 0
56 Объявляет — TArray<const FAnimNotifyEvent*> NewActiveAnimNotifyState;
57 Вызывает NewActiveAnimNotifyState.Reserve(NotifyQueue.AnimNotifies.Num())
59 Объявляет — TArray<FAnimNotifyEventReference> NewActiveAnimNotifyEventReference;
60 Вызывает NewActiveAnimNotifyEventReference.Reserve(NotifyQueue.AnimNotifies.Num())
63 Объявляет — TArray<const FAnimNotifyEvent*> NotifyStateBeginEvent;
64 Объявляет — TArray<const FAnimNotifyEventReference*> NotifyStateBeginEventReference;
66 Цикл — for (int32 Index = 0; Index < NotifyQueue.AnimNotifies.Num(); Index++)
68   Если (const FAnimNotifyEvent* AnimNotifyEvent = NotifyQueue.AnimNotifies[Index].GetNotify())
71     Если (AnimNotifyEvent->NotifyStateClass)
73       Объявляет — int32 ExistingItemIndex = ActiveAnimNotifyState.IndexOfByPredicate([AnimNotifyEvent](const FAnimNotifyEvent* InOther) { return *AnimNotifyEvent == *InOther; });
78       Если (ExistingItemIndex != INDEX_NONE)
80         Вызывает check(ActiveAnimNotifyState.Num() == ActiveAnimNotifyEventReference.Num())
81         Вызывает ActiveAnimNotifyState.RemoveAtSwap(ExistingItemIndex, EAllowShrinking::No)
82         Вызывает ActiveAnimNotifyEventReference.RemoveAtSwap(ExistingItemIndex, EAllowShrinking::No)
84       Иначе
86         Вызывает NotifyStateBeginEvent.Add(AnimNotifyEvent)
87         Вызывает NotifyStateBeginEventReference.Add(&NotifyQueue.AnimNotifies[Index])
90       Вызывает NewActiveAnimNotifyState.Add(AnimNotifyEvent)
91       Объявляет — FAnimNotifyEventReference& EventRef = NewActiveAnimNotifyEventReference.Add_GetRef(NotifyQueue.AnimNotifies[Index]);
92       Вызывает EventRef.SetNotify(AnimNotifyEvent)
93       Переходит к следующей итерации — continue;
97     Вызывает TriggerSingleAnimNotify(InDeltaTime, NotifyQueueDispatchEvent.Get(), NotifyQueue.AnimNotifies[Index])
101 Если (NotifyQueueDispatchEvent.IsValid())
104   Цикл — for (int32 Index = 0; Index < ActiveAnimNotifyState.Num(); ++Index)
106     Объявляет — const FAnimNotifyEvent* AnimNotifyEvent = ActiveAnimNotifyState[Index];
107     Объявляет — const FAnimNotifyEventReference& EventReference = ActiveAnimNotifyEventReference[Index];
108     Если (AnimNotifyEvent->NotifyStateClass)
110       Ветка препроцессора — #if WITH_EDITOR
112         Если (ModuleInstance.GetWorldType() != EWorldType::EditorPreview || AnimNotifyEvent->NotifyStateClass->ShouldFireInEditor())
112           Операция — 
115       Вызывает NotifyQueueDispatchEvent->EventsToEnd.Add(EventReference)
120   Вызывает check(NotifyStateBeginEventReference.Num() == NotifyStateBeginEvent.Num())
121   Цикл — for (int32 Index = 0; Index < NotifyStateBeginEvent.Num(); Index++)
123     Объявляет — const FAnimNotifyEvent* AnimNotifyEvent = NotifyStateBeginEvent[Index];
124     Объявляет — const FAnimNotifyEventReference* EventReference = NotifyStateBeginEventReference[Index];
125     Если (AnimNotifyEvent->NotifyStateClass)
127       Ветка препроцессора — #if WITH_EDITOR
129         Если (ModuleInstance.GetWorldType() != EWorldType::EditorPreview || AnimNotifyEvent->NotifyStateClass->ShouldFireInEditor())
129           Операция — 
132       Вызывает NotifyQueueDispatchEvent->EventsToBegin.Add(*EventReference)
139 Записывает в ActiveAnimNotifyState значение MoveTemp(NewActiveAnimNotifyState)
140 Записывает в ActiveAnimNotifyEventReference значение MoveTemp(NewActiveAnimNotifyEventReference)
142 Если (NotifyQueueDispatchEvent.IsValid())
145   Цикл — for (int32 Index = 0; Index < ActiveAnimNotifyState.Num(); Index++)
147     Объявляет — const FAnimNotifyEvent* AnimNotifyEvent = ActiveAnimNotifyState[Index];
148     Объявляет — const FAnimNotifyEventReference& EventReference = ActiveAnimNotifyEventReference[Index];
149     Если (AnimNotifyEvent->NotifyStateClass)
151       Ветка препроцессора — #if WITH_EDITOR
153         Если (ModuleInstance.GetWorldType() != EWorldType::EditorPreview || AnimNotifyEvent->NotifyStateClass->ShouldFireInEditor())
153           Операция — 
156       Вызывает NotifyQueueDispatchEvent->EventsToTick.Add(EventReference)
161   Вызывает GetModuleInstance().QueueOutputTraitEvent(NotifyQueueDispatchEvent)
163 Вызывает NotifyQueue.AnimNotifies.Reset()
```

<a id="sym-336692"></a>

## FUAFNotifyDispatcherComponent::OnEndExecution::__anoncdfe25130102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFNotifyDispatcherComponent.cpp, строка 74 · function

```
FUAFNotifyDispatcherComponent::OnEndExecution::__anoncdfe25130102(const FAnimNotifyEvent* InOther)
```

Лямбда AST · строки 74–76

```
73 Захват лямбды — [AnimNotifyEvent]
75 Возвращает *AnimNotifyEvent == *InOther
```

<a id="sym-336693"></a>

## FUAFNotifyDispatcherComponent::TriggerSingleAnimNotify

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFNotifyDispatcherComponent.cpp, строка 166 · function

```
void FUAFNotifyDispatcherComponent::TriggerSingleAnimNotify(float InDeltaTime,UE::UAF::FNotifyQueueDispatchEvent * InDispatcher,const FAnimNotifyEventReference & EventReference)
```

AST с фрагментами · строки 166–189

```
169 Объявляет — const FAnimNotifyEvent* AnimNotifyEvent = EventReference.GetNotify();
170 Если (AnimNotifyEvent && (AnimNotifyEvent->NotifyStateClass == nullptr))
172   Объявляет — FAnimNextModuleInstance& ModuleInstance = GetModuleInstance();
173   Если (InDispatcher != nullptr && AnimNotifyEvent->Notify != nullptr)
175     Ветка препроцессора — #if WITH_EDITOR
177       Если (ModuleInstance.GetWorldType() != EWorldType::EditorPreview || AnimNotifyEvent->Notify->ShouldFireInEditor())
177         Операция — 
180     Вызывает InDispatcher->EventsToNotify.Add(EventReference)
183   Иначе
183     Если (AnimNotifyEvent->NotifyName != NAME_None)
186       Вызывает ModuleInstance.RunScriptEventByName(AnimNotifyEvent->NotifyName, InDeltaTime)
```

<a id="sym-336694"></a>

## UE::UAF::TriggerEventFunc

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFNotifyDispatcherComponent.cpp, строка 194 · function

```
void UE::UAF::TriggerEventFunc(const TArray<FAnimNotifyEventReference> & InEvents,TriggerFunc InTriggerFunc)
```

AST · строки 194–206

```
196 Перебор — for (const FAnimNotifyEventReference& EventReference : InEvents)
198   Объявляет — const FAnimNotifyEvent* AnimNotifyEvent = EventReference.GetNotify();
199   Если (AnimNotifyEvent == nullptr)
201     Переходит к следующей итерации — continue;
204   Вызывает InTriggerFunc(AnimNotifyEvent, EventReference)
```

<a id="sym-336695"></a>

## UE::UAF::FNotifyQueueDispatchEvent::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFNotifyDispatcherComponent.cpp, строка 208 · function

```
void UE::UAF::FNotifyQueueDispatchEvent::Execute() const
```

AST · строки 208–245

```
210 Объявляет — USkeletalMeshComponent* SkeletalMeshComponent = WeakSkeletalMeshComponent.Get();
211 Если (SkeletalMeshComponent == nullptr)
213   Завершает вызов без значения
219 Вызывает TriggerEventFunc(EventsToNotify, [SkeletalMeshComponent](const FAnimNotifyEvent* InAnimNotifyEvent, const FAnimNotifyEventReference& InEventReference) { check(InAnimNotifyEvent->Notify); InAnimNotifyEvent->Notify->Notify(SkeletalMeshComponent, Cast<UAnimSequenceBase>(InAnimNotifyEvent->Notify->GetOuter()), InEventReference); })
226 Вызывает TriggerEventFunc(EventsToEnd, [SkeletalMeshComponent](const FAnimNotifyEvent* InAnimNotifyEvent, const FAnimNotifyEventReference& InEventReference) { check(InAnimNotifyEvent->NotifyStateClass); InAnimNotifyEvent->NotifyStateClass->NotifyEnd(SkeletalMeshComponent, Cast<UAnimSequenceBase>(InAnimNotifyEvent->NotifyStateClass->GetOuter()), InEventReference); })
233 Вызывает TriggerEventFunc(EventsToBegin, [SkeletalMeshComponent](const FAnimNotifyEvent* InAnimNotifyEvent, const FAnimNotifyEventReference& InEventReference) { check(InAnimNotifyEvent->NotifyStateClass); InAnimNotifyEvent->NotifyStateClass->NotifyBegin(SkeletalMeshComponent, Cast<UAnimSequenceBase>(InAnimNotifyEvent->NotifyStateClass->GetOuter()), InAnimNotifyEvent->GetDuration(), InEventReference); })
240 Вызывает TriggerEventFunc(EventsToTick, [SkeletalMeshComponent, DeltaSeconds = DeltaSeconds](const FAnimNotifyEvent* InAnimNotifyEvent, const FAnimNotifyEventReference& InEventReference) { check(InAnimNotifyEvent->NotifyStateClass); InAnimNotifyEvent->NotifyStateClass->NotifyTick(SkeletalMeshComponent, Cast<UAnimSequenceBase>(InAnimNotifyEvent->NotifyStateClass->GetOuter()), DeltaSeconds, InEventReference); })
```

<a id="sym-336696"></a>

## UE::UAF::FNotifyQueueDispatchEvent::Execute::__anoncdfe25130202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFNotifyDispatcherComponent.cpp, строка 220 · function

```
UE::UAF::FNotifyQueueDispatchEvent::Execute::__anoncdfe25130202(const FAnimNotifyEvent* InAnimNotifyEvent, const FAnimNotifyEventReference& InEventReference)
```

Лямбда AST · строки 220–223

```
219 Захват лямбды — [SkeletalMeshComponent]
221 Вызывает check(InAnimNotifyEvent->Notify)
222 Вызывает InAnimNotifyEvent->Notify->Notify(SkeletalMeshComponent, Cast<UAnimSequenceBase>(InAnimNotifyEvent->Notify->GetOuter()), InEventReference)
```

<a id="sym-336697"></a>

## UE::UAF::FNotifyQueueDispatchEvent::Execute::__anoncdfe25130302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFNotifyDispatcherComponent.cpp, строка 227 · function

```
UE::UAF::FNotifyQueueDispatchEvent::Execute::__anoncdfe25130302(const FAnimNotifyEvent* InAnimNotifyEvent, const FAnimNotifyEventReference& InEventReference)
```

Лямбда AST · строки 227–230

```
226 Захват лямбды — [SkeletalMeshComponent]
228 Вызывает check(InAnimNotifyEvent->NotifyStateClass)
229 Вызывает InAnimNotifyEvent->NotifyStateClass->NotifyEnd(SkeletalMeshComponent, Cast<UAnimSequenceBase>(InAnimNotifyEvent->NotifyStateClass->GetOuter()), InEventReference)
```

<a id="sym-336698"></a>

## UE::UAF::FNotifyQueueDispatchEvent::Execute::__anoncdfe25130402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFNotifyDispatcherComponent.cpp, строка 234 · function

```
UE::UAF::FNotifyQueueDispatchEvent::Execute::__anoncdfe25130402(const FAnimNotifyEvent* InAnimNotifyEvent, const FAnimNotifyEventReference& InEventReference)
```

Лямбда AST · строки 234–237

```
233 Захват лямбды — [SkeletalMeshComponent]
235 Вызывает check(InAnimNotifyEvent->NotifyStateClass)
236 Вызывает InAnimNotifyEvent->NotifyStateClass->NotifyBegin(SkeletalMeshComponent, Cast<UAnimSequenceBase>(InAnimNotifyEvent->NotifyStateClass->GetOuter()), InAnimNotifyEvent->GetDuration(), InEventReference)
```

<a id="sym-336699"></a>

## UE::UAF::FNotifyQueueDispatchEvent::Execute::__anoncdfe25130502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFNotifyDispatcherComponent.cpp, строка 241 · function

```
UE::UAF::FNotifyQueueDispatchEvent::Execute::__anoncdfe25130502(const FAnimNotifyEvent* InAnimNotifyEvent, const FAnimNotifyEventReference& InEventReference)
```

Лямбда AST · строки 241–244

```
240 Захват лямбды — [SkeletalMeshComponent, DeltaSeconds = DeltaSeconds]
242 Вызывает check(InAnimNotifyEvent->NotifyStateClass)
243 Вызывает InAnimNotifyEvent->NotifyStateClass->NotifyTick(SkeletalMeshComponent, Cast<UAnimSequenceBase>(InAnimNotifyEvent->NotifyStateClass->GetOuter()), DeltaSeconds, InEventReference)
```

<a id="sym-336700"></a>

## FUAFWeakSystemReference::FUAFWeakSystemReference

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFWeakSystemReference.cpp, строка 7 · function

```
FUAFWeakSystemReference::FUAFWeakSystemReference(const UE::UAF::FSystemReference & InHandle)
```

AST · строки 7–10

```
8 Инициализирует — : WeakPtr(InHandle.Ptr)
9 Пустое тело функции.
```

<a id="sym-336701"></a>

## FUAFWeakSystemReference::QueueTask

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFWeakSystemReference.cpp, строка 12 · function

```
void FUAFWeakSystemReference::QueueTask(FName InSystemEventName,TUniqueFunction<void (const UE::UAF::FModuleTaskContext &)> && InTaskFunction,UE::UAF::ETaskRunLocation InLocation) const
```

AST · строки 12–19

```
14 Объявляет — TSharedPtr<FAnimNextModuleInstance> Instance = WeakPtr.Pin();
15 Если (ensure(Instance.IsValid()))
17   Вызывает Instance->QueueTask(InSystemEventName, MoveTemp(InTaskFunction), InLocation)
```

<a id="sym-336702"></a>

## FUAFWeakSystemReference::QueueInputTraitEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFWeakSystemReference.cpp, строка 21 · function

```
void FUAFWeakSystemReference::QueueInputTraitEvent(TSharedPtr<FAnimNextTraitEvent> InEvent) const
```

AST · строки 21–28

```
23 Объявляет — TSharedPtr<FAnimNextModuleInstance> Instance = WeakPtr.Pin();
24 Если (ensure(Instance.IsValid()))
26   Вызывает Instance->QueueInputTraitEvent(InEvent)
```

<a id="sym-336703"></a>

## FUAFWeakSystemReference::SetVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFWeakSystemReference.cpp, строка 30 · function

```
EPropertyBagResult FUAFWeakSystemReference::SetVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TConstArrayView<uint8> InData) const
```

AST · строки 30–38

```
32 Объявляет — TSharedPtr<FAnimNextModuleInstance> Instance = WeakPtr.Pin();
33 Если (ensure(Instance.IsValid()))
35   Возвращает Instance->SetProxyVariable(InVariable, InType, InData)
37 Возвращает EPropertyBagResult::PropertyNotFound
```

<a id="sym-336704"></a>

## FUAFWeakSystemReference::WriteVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFWeakSystemReference.cpp, строка 40 · function

```
EPropertyBagResult FUAFWeakSystemReference::WriteVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TArrayView<uint8>)> InFunction) const
```

AST · строки 40–48

```
42 Объявляет — TSharedPtr<FAnimNextModuleInstance> Instance = WeakPtr.Pin();
43 Если (ensure(Instance.IsValid()))
45   Возвращает Instance->WriteProxyVariable(InVariable, InType, InFunction)
47 Возвращает EPropertyBagResult::PropertyNotFound
```

<a id="sym-336705"></a>

## FUAFWeakSystemReference::ReadVariable

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFWeakSystemReference.cpp, строка 50 · function

```
EPropertyBagResult FUAFWeakSystemReference::ReadVariable(const FAnimNextVariableReference & InVariable,const FAnimNextParamType & InType,TFunctionRef<void (TConstArrayView<uint8>)> InFunction) const
```

AST · строки 50–58

```
52 Объявляет — TSharedPtr<FAnimNextModuleInstance> Instance = WeakPtr.Pin();
53 Если (ensure(Instance.IsValid()))
55   Возвращает Instance->ReadVariableFromExternal(InVariable, InType, InFunction)
57 Возвращает EPropertyBagResult::PropertyNotFound
```

<a id="sym-336706"></a>

## FUAFWeakSystemReference::ReadComponent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFWeakSystemReference.cpp, строка 60 · function

```
bool FUAFWeakSystemReference::ReadComponent(UScriptStruct * InComponentType,TFunctionRef<void (FConstStructView InComponentStruct)> InFunction) const
```

AST · строки 60–68

```
62 Объявляет — TSharedPtr<FAnimNextModuleInstance> Instance = WeakPtr.Pin();
63 Если (ensure(Instance.IsValid()))
65   Возвращает Instance->ReadComponentFromExternal(InComponentType, InFunction)
67 Возвращает false
```

<a id="sym-336707"></a>

## FUAFWeakSystemReference::GetSystem

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Module/UAFWeakSystemReference.cpp, строка 70 · function

```
const UUAFSystem * FUAFWeakSystemReference::GetSystem() const
```

AST · строки 70–78

```
72 Объявляет — TSharedPtr<FAnimNextModuleInstance> Instance = WeakPtr.Pin();
73 Если (ensure(Instance.IsValid()))
75   Возвращает Instance->GetSystem()
77 Возвращает nullptr
```

<a id="sym-336708"></a>

## FAnimNextActorLocatorFragment::Resolve

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextActorLocatorFragment.cpp, строка 16 · function

```
UE::UniversalObjectLocator::FResolveResult FAnimNextActorLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & InParams) const
```

AST · строки 16–32

```
18 Объявляет — using namespace UE::UniversalObjectLocator;
20 Объявляет — UObject* Result = nullptr;
22 Если (InParams.Context)
25   Если (UActorComponent* Component = Cast<UActorComponent>(InParams.Context))
27     Записывает в Result значение Component->GetOwner()
31 Возвращает FResolveResultData(Result)
```

<a id="sym-336709"></a>

## FAnimNextActorLocatorFragment::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextActorLocatorFragment.cpp, строка 34 · function

```
void FAnimNextActorLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

AST · строки 34–36

```
35 Пустое тело функции.
```

<a id="sym-336710"></a>

## FAnimNextActorLocatorFragment::TryParseString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextActorLocatorFragment.cpp, строка 38 · function

```
UE::UniversalObjectLocator::FParseStringResult FAnimNextActorLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

AST · строки 38–41

```
40 Возвращает UE::UniversalObjectLocator::FParseStringResult().Success()
```

<a id="sym-336711"></a>

## FAnimNextActorLocatorFragment::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextActorLocatorFragment.cpp, строка 43 · function

```
UE::UniversalObjectLocator::FInitializeResult FAnimNextActorLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

AST · строки 43–53

```
45 Объявляет — using namespace UE::UniversalObjectLocator;
47 Если (InParams.Context == nullptr)
49   Возвращает FInitializeResult::Failure()
52 Возвращает FInitializeResult::Absolute()
```

<a id="sym-336712"></a>

## FAnimNextActorLocatorFragment::ComputePriority

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextActorLocatorFragment.cpp, строка 55 · function

```
uint32 FAnimNextActorLocatorFragment::ComputePriority(const UObject * ObjectToReference,const UObject * Context)
```

AST · строки 55–59

```
58 Возвращает 0
```

<a id="sym-336713"></a>

## FAnimNextComponentLocatorFragment::FAnimNextComponentLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextComponentLocatorFragment.cpp, строка 15 · function

```
FAnimNextComponentLocatorFragment::FAnimNextComponentLocatorFragment(TSubclassOf<UActorComponent> InClass)
```

AST · строки 15–18

```
16 Инициализирует — : Path(InClass)
17 Пустое тело функции.
```

<a id="sym-336714"></a>

## FAnimNextComponentLocatorFragment::Resolve

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextComponentLocatorFragment.cpp, строка 20 · function

```
UE::UniversalObjectLocator::FResolveResult FAnimNextComponentLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & InParams) const
```

AST · строки 20–45

```
22 Объявляет — using namespace UE::UniversalObjectLocator;
24 Объявляет — UObject* Result = nullptr;
26 Если (UActorComponent* Component = Cast<UActorComponent>(InParams.Context))
28   Если (AActor* Actor = Component->GetOwner())
30     Если (UClass* ComponentClass = Cast<UClass>(Path.ResolveObject()))
32       Записывает в Result значение Actor->FindComponentByClass(ComponentClass)
36 Иначе
36   Если (AActor* Actor = Cast<AActor>(InParams.Context))
38     Если (UClass* ComponentClass = Cast<UClass>(Path.ResolveObject()))
40       Записывает в Result значение Actor->FindComponentByClass(ComponentClass)
44 Возвращает FResolveResultData(Result)
```

<a id="sym-336715"></a>

## FAnimNextComponentLocatorFragment::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextComponentLocatorFragment.cpp, строка 47 · function

```
void FAnimNextComponentLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

Передаёт управление Path.AppendString с аргументами OutStringBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 47–50

```
49 Вызывает Path.AppendString(OutStringBuilder)
```

<a id="sym-336716"></a>

## FAnimNextComponentLocatorFragment::TryParseString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextComponentLocatorFragment.cpp, строка 52 · function

```
UE::UniversalObjectLocator::FParseStringResult FAnimNextComponentLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

AST · строки 52–56

```
54 Записывает в Path значение InString
55 Возвращает UE::UniversalObjectLocator::FParseStringResult().Success()
```

<a id="sym-336717"></a>

## FAnimNextComponentLocatorFragment::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextComponentLocatorFragment.cpp, строка 58 · function

```
UE::UniversalObjectLocator::FInitializeResult FAnimNextComponentLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

AST · строки 58–68

```
60 Объявляет — using namespace UE::UniversalObjectLocator;
62 Если (InParams.Object == nullptr || !InParams.Object->GetClass()->IsChildOf(UActorComponent::StaticClass()))
64   Возвращает FInitializeResult::Failure()
67 Возвращает FInitializeResult::Relative(InParams.Context)
```

<a id="sym-336718"></a>

## FAnimNextComponentLocatorFragment::ComputePriority

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextComponentLocatorFragment.cpp, строка 70 · function

```
uint32 FAnimNextComponentLocatorFragment::ComputePriority(const UObject * ObjectToReference,const UObject * Context)
```

AST · строки 70–74

```
73 Возвращает 0
```

<a id="sym-336719"></a>

## FAnimNextObjectCastLocatorFragment::FAnimNextObjectCastLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectCastLocatorFragment.cpp, строка 14 · function

```
FAnimNextObjectCastLocatorFragment::FAnimNextObjectCastLocatorFragment(UClass * InClass)
```

Выполняет присваивание Path из InClass. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 14–17

```
16 Записывает в Path значение InClass
```

<a id="sym-336720"></a>

## FAnimNextObjectCastLocatorFragment::Resolve

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectCastLocatorFragment.cpp, строка 19 · function

```
UE::UniversalObjectLocator::FResolveResult FAnimNextObjectCastLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

AST · строки 19–34

```
21 Объявляет — using namespace UE::UniversalObjectLocator;
23 Объявляет — UObject* Result = nullptr;
25 Если (UClass* Class = Cast<UClass>(Path.ResolveObject()))
27   Если (Params.Context && Params.Context->GetClass()->IsChildOf(Class))
29     Записывает в Result значение Params.Context
33 Возвращает FResolveResultData(Result)
```

<a id="sym-336721"></a>

## FAnimNextObjectCastLocatorFragment::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectCastLocatorFragment.cpp, строка 36 · function

```
void FAnimNextObjectCastLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

Передаёт управление Path.AppendString с аргументами OutStringBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 36–39

```
38 Вызывает Path.AppendString(OutStringBuilder)
```

<a id="sym-336722"></a>

## FAnimNextObjectCastLocatorFragment::TryParseString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectCastLocatorFragment.cpp, строка 41 · function

```
UE::UniversalObjectLocator::FParseStringResult FAnimNextObjectCastLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

AST · строки 41–45

```
43 Записывает в Path значение InString
44 Возвращает UE::UniversalObjectLocator::FParseStringResult().Success()
```

<a id="sym-336723"></a>

## FAnimNextObjectCastLocatorFragment::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectCastLocatorFragment.cpp, строка 47 · function

```
UE::UniversalObjectLocator::FInitializeResult FAnimNextObjectCastLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

AST · строки 47–57

```
49 Объявляет — using namespace UE::UniversalObjectLocator;
51 Если (const UClass* Class = Cast<UClass>(InParams.Object))
53   Записывает в Path значение Class
56 Возвращает FInitializeResult::Relative(InParams.Context)
```

<a id="sym-336724"></a>

## FAnimNextObjectCastLocatorFragment::ComputePriority

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectCastLocatorFragment.cpp, строка 59 · function

```
uint32 FAnimNextObjectCastLocatorFragment::ComputePriority(const UObject * ObjectToReference,const UObject * Context)
```

AST · строки 59–63

```
62 Возвращает 0
```

<a id="sym-336725"></a>

## FAnimNextObjectFunctionLocatorFragment::FAnimNextObjectFunctionLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectFunctionLocatorFragment.cpp, строка 15 · function

```
FAnimNextObjectFunctionLocatorFragment::FAnimNextObjectFunctionLocatorFragment(UFunction * InFunction)
```

Выполняет присваивание Path из InFunction. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в Path значение InFunction
```

<a id="sym-336726"></a>

## FAnimNextObjectFunctionLocatorFragment::Resolve

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectFunctionLocatorFragment.cpp, строка 20 · function

```
UE::UniversalObjectLocator::FResolveResult FAnimNextObjectFunctionLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

AST · строки 20–50

```
22 Объявляет — using namespace UE::UniversalObjectLocator;
24 Объявляет — UObject* Result = nullptr;
26 Если (UFunction* Function = Cast<UFunction>(Path.ResolveObject()))
28   Если (Params.Context && UE::UAF::FParamUtils::CanUseFunction(Function, nullptr))
30     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Function->GetReturnProperty()))
32       Если (Function->NumParms == 1)
34         Вызывает check(Params.Context->GetClass()->IsChildOf(Function->GetOuterUClass()))
35         Объявляет — FFrame Stack(Params.Context, Function, nullptr, nullptr, Function->ChildProperties);
36         Вызывает Function->Invoke(Params.Context, Stack, &Result)
38       Иначе
38         Если (Function->NumParms == 2)
40           Объявляет — UObject* CDO = Function->GetOuterUClass()->GetDefaultObject();
41           Объявляет — UObject* HoistedObject = Params.Context;
42           Объявляет — FFrame Stack(CDO, Function, &HoistedObject, nullptr, Function->ChildProperties);
43           Вызывает Function->Invoke(CDO, Stack, &Result)
49 Возвращает FResolveResultData(Result)
```

<a id="sym-336727"></a>

## FAnimNextObjectFunctionLocatorFragment::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectFunctionLocatorFragment.cpp, строка 52 · function

```
void FAnimNextObjectFunctionLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

Передаёт управление Path.AppendString с аргументами OutStringBuilder. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает Path.AppendString(OutStringBuilder)
```

<a id="sym-336728"></a>

## FAnimNextObjectFunctionLocatorFragment::TryParseString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectFunctionLocatorFragment.cpp, строка 57 · function

```
UE::UniversalObjectLocator::FParseStringResult FAnimNextObjectFunctionLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

AST · строки 57–61

```
59 Записывает в Path значение InString
60 Возвращает UE::UniversalObjectLocator::FParseStringResult().Success()
```

<a id="sym-336729"></a>

## FAnimNextObjectFunctionLocatorFragment::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectFunctionLocatorFragment.cpp, строка 63 · function

```
UE::UniversalObjectLocator::FInitializeResult FAnimNextObjectFunctionLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

AST · строки 63–79

```
65 Объявляет — using namespace UE::UniversalObjectLocator;
67 Если (const UFunction* Function = Cast<UFunction>(InParams.Object))
69   Если (UE::UAF::FParamUtils::CanUseFunction(Function, nullptr))
71     Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Function->GetReturnProperty()))
73       Записывает в Path значение Function
78 Возвращает FInitializeResult::Relative(InParams.Context)
```

<a id="sym-336730"></a>

## FAnimNextObjectFunctionLocatorFragment::ComputePriority

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectFunctionLocatorFragment.cpp, строка 81 · function

```
uint32 FAnimNextObjectFunctionLocatorFragment::ComputePriority(const UObject * ObjectToReference,const UObject * Context)
```

AST · строки 81–85

```
84 Возвращает 0
```

<a id="sym-336731"></a>

## FAnimNextObjectPropertyLocatorFragment::FAnimNextObjectPropertyLocatorFragment

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectPropertyLocatorFragment.cpp, строка 17 · function

```
FAnimNextObjectPropertyLocatorFragment::FAnimNextObjectPropertyLocatorFragment(TArrayView<FProperty * > InPropertyPath)
```

Выполняет присваивание Path из InPropertyPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 17–20

```
19 Записывает в Path значение InPropertyPath
```

<a id="sym-336732"></a>

## FAnimNextObjectPropertyLocatorFragment::Resolve

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectPropertyLocatorFragment.cpp, строка 22 · function

```
UE::UniversalObjectLocator::FResolveResult FAnimNextObjectPropertyLocatorFragment::Resolve(const UE::UniversalObjectLocator::FResolveParams & Params) const
```

AST · строки 22–57

```
24 Объявляет — using namespace UE::UniversalObjectLocator;
26 Объявляет — UObject* Result = nullptr;
28 Если (Params.Context)
30   Объявляет — UClass* RootClass = GetRootClass();
31   Если (RootClass && Params.Context->GetClass()->IsChildOf(RootClass))
33     Объявляет — void* CurrentContainer = Params.Context;
34     Цикл — for(int32 SegmentIndex = 0; SegmentIndex < Path.Num(); ++SegmentIndex)
36       Объявляет — FProperty* Property = Path[SegmentIndex].Get();
37       Если (Property)
39         Если (SegmentIndex == Path.Num() - 1)
41           Если (FObjectProperty* ObjectProperty = CastField<FObjectProperty>(Property))
43             Записывает в Result значение ObjectProperty->GetObjectPropertyValue_InContainer(CurrentContainer)
44             Выходит из ближайшего цикла или switch — break;
47         Иначе
49           Записывает в CurrentContainer значение Property->ContainerPtrToValuePtr<void>(CurrentContainer)
56 Возвращает FResolveResultData(Result)
```

<a id="sym-336733"></a>

## FAnimNextObjectPropertyLocatorFragment::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectPropertyLocatorFragment.cpp, строка 59 · function

```
void FAnimNextObjectPropertyLocatorFragment::ToString(FStringBuilderBase & OutStringBuilder) const
```

AST · строки 59–70

```
61 Если (Path.Num() > 0)
63   Вызывает OutStringBuilder.Append(Path[0].ToString())
64   Цикл — for(int32 SegmentIndex = 1; SegmentIndex < Path.Num(); ++SegmentIndex)
66     Вызывает OutStringBuilder.Append(TEXT("."))
67     Вызывает Path[SegmentIndex]->GetFName().AppendString(OutStringBuilder)
```

<a id="sym-336734"></a>

## FAnimNextObjectPropertyLocatorFragment::TryParseString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectPropertyLocatorFragment.cpp, строка 72 · function

```
UE::UniversalObjectLocator::FParseStringResult FAnimNextObjectPropertyLocatorFragment::TryParseString(FStringView InString,const UE::UniversalObjectLocator::FParseStringParams & Params)
```

AST · строки 72–130

```
74 Вызывает Path.Reset()
76 Если (InString.Len() == 0)
78   Возвращает UE::UniversalObjectLocator::FParseStringResult().Success()
81 Объявляет — FString String;
82 Вызывает String.Reserve(InString.Len())
84 Объявляет — int32 LastSubobjectDelimiterIndex = INDEX_NONE;
85 Если (!InString.FindLastChar(TEXT(':'), LastSubobjectDelimiterIndex))
87   Вызывает UE::UniversalObjectLocator::FParseStringResult().Failure(LOCTEXT("NoFieldDelimiter", "No field delimiter found"))
90 Вызывает String.Append(InString.Left(LastSubobjectDelimiterIndex))
91 Вызывает String.Append(TEXT(":"))
93 Объявляет — FStringView LeafFieldsString = InString.RightChop(LastSubobjectDelimiterIndex + 1);
94 Объявляет — int32 SubFieldDelimiterIndex = INDEX_NONE;
95 Если (LeafFieldsString.FindChar(TEXT('.'), SubFieldDelimiterIndex))
97   Вызывает String.Append(LeafFieldsString.Left(SubFieldDelimiterIndex))
98   Записывает в LeafFieldsString значение LeafFieldsString.RightChop(SubFieldDelimiterIndex + 1)
100 Иначе
102   Вызывает String.Append(LeafFieldsString)
103   Записывает в LeafFieldsString значение FStringView()
106 Объявляет — TFieldPath<FProperty>& NewRoot = Path.AddDefaulted_GetRef();
107 Вызывает NewRoot.Generate(*String)
109 Если (FProperty* CurrentProperty = NewRoot.Get())
112   Вызывает UE::String::ParseTokens(LeafFieldsString, TEXT('.'), [this, &CurrentProperty](FStringView InToken) { if(FStructProperty* StructProperty = CastField<FStructProperty>(CurrentProperty)) { CurrentProperty = StructProperty->Struct->FindPropertyByName(FName(InToken)); if(CurrentProperty != nullptr) { Path.Add(CurrentProperty); } } else { CurrentProperty = nullptr; } })
129 Возвращает UE::UniversalObjectLocator::FParseStringResult().Success()
```

<a id="sym-336735"></a>

## FAnimNextObjectPropertyLocatorFragment::TryParseString::__anonf1e968d70102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectPropertyLocatorFragment.cpp, строка 113 · function

```
FAnimNextObjectPropertyLocatorFragment::TryParseString::__anonf1e968d70102(FStringView InToken)
```

Лямбда AST · строки 113–126

```
112 Захват лямбды — [this, &CurrentProperty]
114 Если (FStructProperty* StructProperty = CastField<FStructProperty>(CurrentProperty))
116   Записывает в CurrentProperty значение StructProperty->Struct->FindPropertyByName(FName(InToken))
117   Если (CurrentProperty != nullptr)
119     Вызывает Path.Add(CurrentProperty)
122 Иначе
124   Записывает в CurrentProperty значение nullptr
```

<a id="sym-336736"></a>

## FAnimNextObjectPropertyLocatorFragment::Initialize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectPropertyLocatorFragment.cpp, строка 132 · function

```
UE::UniversalObjectLocator::FInitializeResult FAnimNextObjectPropertyLocatorFragment::Initialize(const UE::UniversalObjectLocator::FInitializeParams & InParams)
```

Возвращает результат UE::UniversalObjectLocator::FInitializeResult::Relative с аргументами InParams.Context. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 132–136

```
135 Возвращает UE::UniversalObjectLocator::FInitializeResult::Relative(InParams.Context)
```

<a id="sym-336737"></a>

## FAnimNextObjectPropertyLocatorFragment::ComputePriority

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectPropertyLocatorFragment.cpp, строка 138 · function

```
uint32 FAnimNextObjectPropertyLocatorFragment::ComputePriority(const UObject * ObjectToReference,const UObject * Context)
```

AST · строки 138–142

```
141 Возвращает 0
```

<a id="sym-336738"></a>

## FAnimNextObjectPropertyLocatorFragment::GetLeafProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectPropertyLocatorFragment.cpp, строка 144 · function

```
FObjectProperty * FAnimNextObjectPropertyLocatorFragment::GetLeafProperty() const
```

AST · строки 144–152

```
146 Если (Path.Num() > 0)
148   Возвращает CastField<FObjectProperty>(Path.Last().Get())
151 Возвращает nullptr
```

<a id="sym-336739"></a>

## FAnimNextObjectPropertyLocatorFragment::GetRootClass

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextObjectPropertyLocatorFragment.cpp, строка 154 · function

```
UClass * FAnimNextObjectPropertyLocatorFragment::GetRootClass() const
```

AST · строки 154–162

```
156 Если (Path.Num() > 0)
158   Возвращает Cast<UClass>(Path[0].Get()->GetOwnerUObject())
161 Возвращает nullptr
```

<a id="sym-336740"></a>

## UAnimNextWorldLibrary::GetTimeSeconds

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextWorldLibrary.cpp, строка 8 · function

```
double UAnimNextWorldLibrary::GetTimeSeconds(UWorld * InWorld)
```

Возвращает результат InWorld->GetTimeSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 8–11

```
10 Возвращает InWorld->GetTimeSeconds()
```

<a id="sym-336741"></a>

## UAnimNextWorldLibrary::GetUnpausedTimeSeconds

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextWorldLibrary.cpp, строка 13 · function

```
double UAnimNextWorldLibrary::GetUnpausedTimeSeconds(UWorld * InWorld)
```

Возвращает результат InWorld->GetUnpausedTimeSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает InWorld->GetUnpausedTimeSeconds()
```

<a id="sym-336742"></a>

## UAnimNextWorldLibrary::GetRealTimeSeconds

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextWorldLibrary.cpp, строка 18 · function

```
double UAnimNextWorldLibrary::GetRealTimeSeconds(UWorld * InWorld)
```

Возвращает результат InWorld->GetRealTimeSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 18–21

```
20 Возвращает InWorld->GetRealTimeSeconds()
```

<a id="sym-336743"></a>

## UAnimNextWorldLibrary::GetDeltaSeconds

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextWorldLibrary.cpp, строка 23 · function

```
float UAnimNextWorldLibrary::GetDeltaSeconds(UWorld * InWorld)
```

Возвращает результат InWorld->GetDeltaSeconds без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает InWorld->GetDeltaSeconds()
```

<a id="sym-336744"></a>

## UAnimNextWorldLibrary::GetTimeSeconds

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextWorldLibrary.h, строка 21 · prototype

```
double UAnimNextWorldLibrary::GetTimeSeconds(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0337.md#sym-336740)

Комментарий исходника

```
Returns time in seconds since world was brought up for play, IS stopped when game pauses, IS dilated/clamped
```

<a id="sym-336745"></a>

## UAnimNextWorldLibrary::GetUnpausedTimeSeconds

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextWorldLibrary.h, строка 25 · prototype

```
double UAnimNextWorldLibrary::GetUnpausedTimeSeconds(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0337.md#sym-336741)

Комментарий исходника

```
Returns time in seconds since world was brought up for play, IS NOT stopped when game pauses, IS dilated/clamped
```

<a id="sym-336746"></a>

## UAnimNextWorldLibrary::GetRealTimeSeconds

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextWorldLibrary.h, строка 29 · prototype

```
double UAnimNextWorldLibrary::GetRealTimeSeconds(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0337.md#sym-336742)

Комментарий исходника

```
Returns time in seconds since world was brought up for play, does NOT stop when game pauses, NOT dilated/clamped
```

<a id="sym-336747"></a>

## UAnimNextWorldLibrary::GetDeltaSeconds

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/AnimNextWorldLibrary.h, строка 33 · prototype

```
float UAnimNextWorldLibrary::GetDeltaSeconds(UWorld * InWorld)
```

[Разбор связанной реализации](symbols-0337.md#sym-336743)

Комментарий исходника

```
Returns the frame delta time in seconds adjusted by e.g. time dilation.
```

<a id="sym-336748"></a>

## FAnimNextParamType::ToRigVMTemplateArgument

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 13 · function

```
FRigVMTemplateArgumentType FAnimNextParamType::ToRigVMTemplateArgument() const
```

AST · строки 13–82

```
15 Объявляет — auto GetTypeInternal = [this]() { switch(ValueType) { case EValueType::None: return FRigVMTemplateArgumentType(); case EValueType::Bool: return FRigVMTemplateArgumentType(RigVMTypeUtils::BoolTypeName); case EValueType::Byte: return FRigVMTemplateArgumentType(RigVMTypeUtils::UInt8Type); case EValueType::Int32: return FRigVMTemplateArgumentType(RigVMTypeUtils::Int32Type); case EValueType::Int64: return FRigVMTemplateArgumentType(RigVMTypeUtils::Int64Type); case EValueType::Float: return FRigVMTemplateArgumentType(RigVMTypeUtils::FloatType); case EValueType::Double: return FRigVMTemplateArgumentType(RigVMTypeUtils::DoubleType); case EValueType::Name: return FRigVMTemplateArgumentType(RigVMTypeUtils::FNameType); case EValueType::String: return FRigVMTemplateArgumentType(RigVMTypeUtils::FStringType); case EValueType::Text: return FRigVMTemplateArgumentType(RigVMTypeUtils::FTextType); case EValueType::Enum: if(const UEnum* Enum = Cast<UEnum>(ValueTypeObject.Get())) { return FRigVMTemplateArgumentType(const_cast<UEnum*>(Enum)); } case EValueType::Struct: if(const UScriptStruct* Struct = Cast<UScriptStruct>(ValueTypeObject.Get())) { return FRigVMTemplateArgumentType(const_cast<UScriptStruct*>(Struct)); } break; case EValueType::Object: if(const UClass* Class = Cast<UClass>(ValueTypeObject.Get())) { return FRigVMTemplateArgumentType(const_cast<UClass*>(Class)); } break; case EValueType::SoftObject: return FRigVMTemplateArgumentType(); case EValueType::Class: if(const UClass* Class = Cast<UClass>(ValueTypeObject.Get())) { return FRigVMTemplateArgumentType(const_cast<UClass*>(Class), RigVMTypeUtils::EClassArgType::AsClass); } break; case EValueType::SoftClass: return FRigVMTemplateArgumentType(); default: break; } return FRigVMTemplateArgumentType(); };
73 Выбор ветви — switch(ContainerType)
75   Ветка EContainerType::None
76     Возвращает GetTypeInternal()
77   Ветка EContainerType::Array
78     Возвращает GetTypeInternal().ConvertToArray()
79   Ветка default
80     Возвращает FRigVMTemplateArgumentType()
```

<a id="sym-336749"></a>

## FAnimNextParamType::ToRigVMTemplateArgument::__anonc8839ce20102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 16 · function

```
FAnimNextParamType::ToRigVMTemplateArgument::__anonc8839ce20102()
```

Лямбда AST · строки 16–71

```
15 Захват лямбды — [this]
17 Выбор ветви — switch(ValueType)
19   Ветка EValueType::None
20     Возвращает FRigVMTemplateArgumentType()
21   Ветка EValueType::Bool
22     Возвращает FRigVMTemplateArgumentType(RigVMTypeUtils::BoolTypeName)
23   Ветка EValueType::Byte
24     Возвращает FRigVMTemplateArgumentType(RigVMTypeUtils::UInt8Type)
25   Ветка EValueType::Int32
26     Возвращает FRigVMTemplateArgumentType(RigVMTypeUtils::Int32Type)
27   Ветка EValueType::Int64
28     Возвращает FRigVMTemplateArgumentType(RigVMTypeUtils::Int64Type)
29   Ветка EValueType::Float
30     Возвращает FRigVMTemplateArgumentType(RigVMTypeUtils::FloatType)
31   Ветка EValueType::Double
32     Возвращает FRigVMTemplateArgumentType(RigVMTypeUtils::DoubleType)
33   Ветка EValueType::Name
34     Возвращает FRigVMTemplateArgumentType(RigVMTypeUtils::FNameType)
35   Ветка EValueType::String
36     Возвращает FRigVMTemplateArgumentType(RigVMTypeUtils::FStringType)
37   Ветка EValueType::Text
38     Возвращает FRigVMTemplateArgumentType(RigVMTypeUtils::FTextType)
39   Ветка EValueType::Enum
40     Если (const UEnum* Enum = Cast<UEnum>(ValueTypeObject.Get()))
42       Возвращает FRigVMTemplateArgumentType(const_cast<UEnum*>(Enum))
44   Ветка EValueType::Struct
45     Если (const UScriptStruct* Struct = Cast<UScriptStruct>(ValueTypeObject.Get()))
47       Возвращает FRigVMTemplateArgumentType(const_cast<UScriptStruct*>(Struct))
49     Выходит из ближайшего цикла или switch — break;
50   Ветка EValueType::Object
51     Если (const UClass* Class = Cast<UClass>(ValueTypeObject.Get()))
53       Возвращает FRigVMTemplateArgumentType(const_cast<UClass*>(Class))
55     Выходит из ближайшего цикла или switch — break;
56   Ветка EValueType::SoftObject
57     Возвращает FRigVMTemplateArgumentType()
58   Ветка EValueType::Class
59     Если (const UClass* Class = Cast<UClass>(ValueTypeObject.Get()))
61       Возвращает FRigVMTemplateArgumentType(const_cast<UClass*>(Class), RigVMTypeUtils::EClassArgType::AsClass)
63     Выходит из ближайшего цикла или switch — break;
64   Ветка EValueType::SoftClass
65     Возвращает FRigVMTemplateArgumentType()
66   Ветка default
67     Выходит из ближайшего цикла или switch — break;
70 Возвращает FRigVMTemplateArgumentType()
```

<a id="sym-336750"></a>

## FAnimNextParamType::FromRigVMTemplateArgument

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 84 · function

```
FAnimNextParamType FAnimNextParamType::FromRigVMTemplateArgument(const FRigVMTemplateArgumentType & RigVMType)
```

AST · строки 84–160

```
86 Объявляет — FAnimNextParamType Type;
87 Если (RigVMType.IsArray())
89   Записывает в Type.ContainerType значение EPropertyBagContainerType::Array
92 Объявляет — static const FName IntTypeName(TEXT("int"));
93 Объявляет — static const FName Int64TypeName(TEXT("Int64"));
94 Объявляет — static const FName UInt64TypeName(TEXT("UInt64"));
96 Объявляет — const FName CPPType = *RigVMType.GetBaseCPPType();
98 Если (CPPType == RigVMTypeUtils::BoolTypeName)
100   Записывает в Type.ValueType значение EPropertyBagPropertyType::Bool
102 Иначе
102   Если (CPPType == RigVMTypeUtils::UInt8Type)
104     Записывает в Type.ValueType значение EPropertyBagPropertyType::Byte
106   Иначе
106     Если (CPPType == RigVMTypeUtils::Int32TypeName || CPPType == IntTypeName)
108       Записывает в Type.ValueType значение EPropertyBagPropertyType::Int32
110     Иначе
110       Если (CPPType == RigVMTypeUtils::UInt32TypeName)
112         Записывает в Type.ValueType значение EPropertyBagPropertyType::UInt32
114       Иначе
114         Если (CPPType == Int64TypeName)
116           Записывает в Type.ValueType значение EPropertyBagPropertyType::Int64
118         Иначе
118           Если (CPPType == UInt64TypeName)
120             Записывает в Type.ValueType значение EPropertyBagPropertyType::UInt64
122           Иначе
122             Если (CPPType == RigVMTypeUtils::FloatTypeName)
124               Записывает в Type.ValueType значение EPropertyBagPropertyType::Float
126             Иначе
126               Если (CPPType == RigVMTypeUtils::DoubleTypeName)
128                 Записывает в Type.ValueType значение EPropertyBagPropertyType::Double
130               Иначе
130                 Если (CPPType == RigVMTypeUtils::FNameTypeName)
132                   Записывает в Type.ValueType значение EPropertyBagPropertyType::Name
134                 Иначе
134                   Если (CPPType == RigVMTypeUtils::FStringTypeName)
136                     Записывает в Type.ValueType значение EPropertyBagPropertyType::String
138                   Иначе
138                     Если (UScriptStruct* ScriptStruct = Cast<UScriptStruct>(RigVMType.CPPTypeObject))
140                       Записывает в Type.ValueType значение EPropertyBagPropertyType::Struct
141                       Записывает в Type.ValueTypeObject значение ScriptStruct
143                     Иначе
143                       Если (UEnum* Enum = Cast<UEnum>(RigVMType.CPPTypeObject))
145                         Записывает в Type.ValueType значение EPropertyBagPropertyType::Enum
146                         Записывает в Type.ValueTypeObject значение Enum
148                       Иначе
148                         Если (UObject* Object = Cast<UObject>(RigVMType.CPPTypeObject))
150                           Записывает в Type.ValueType значение EPropertyBagPropertyType::Object
151                           Записывает в Type.ValueTypeObject значение Object
153                         Иначе
155                           Вызывает ensureMsgf(false, TEXT("Unsupported type : %s"), *RigVMType.CPPType.ToString())
156                           Записывает в Type.ValueType значение EPropertyBagPropertyType::None
159 Возвращает Type
```

<a id="sym-336751"></a>

## FAnimNextParamType::FromProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 162 · function

```
FAnimNextParamType FAnimNextParamType::FromProperty(const FProperty * InProperty)
```

AST · строки 162–273

```
164 Объявляет — FAnimNextParamType Type;
166 Если (InProperty == nullptr)
168   Возвращает Type
171 Если (InProperty->IsA<FArrayProperty>())
173   Записывает в Type.ContainerType значение EPropertyBagContainerType::Array
174   Записывает в InProperty значение CastField<FArrayProperty>(InProperty)->Inner
177 Если (InProperty->IsA<FBoolProperty>())
179   Записывает в Type.ValueType значение EPropertyBagPropertyType::Bool
181 Иначе
181   Если (const FByteProperty* ByteProperty = CastField<const FByteProperty>(InProperty))
183     Если (ByteProperty->Enum != nullptr)
185       Записывает в Type.ValueType значение EPropertyBagPropertyType::Enum
186       Записывает в Type.ValueTypeObject значение ByteProperty->Enum
188     Иначе
190       Записывает в Type.ValueType значение EPropertyBagPropertyType::Byte
193   Иначе
193     Если (InProperty->IsA<FIntProperty>())
195       Записывает в Type.ValueType значение EPropertyBagPropertyType::Int32
197     Иначе
197       Если (InProperty->IsA<FInt64Property>())
199         Записывает в Type.ValueType значение EPropertyBagPropertyType::Int64
201       Иначе
201         Если (InProperty->IsA<FUInt32Property>())
203           Записывает в Type.ValueType значение EPropertyBagPropertyType::UInt32
205         Иначе
205           Если (InProperty->IsA<FUInt64Property>())
207             Записывает в Type.ValueType значение EPropertyBagPropertyType::UInt64
209           Иначе
209             Если (InProperty->IsA<FFloatProperty>())
211               Записывает в Type.ValueType значение EPropertyBagPropertyType::Float
213             Иначе
213               Если (InProperty->IsA<FDoubleProperty>())
215                 Записывает в Type.ValueType значение EPropertyBagPropertyType::Double
217               Иначе
217                 Если (InProperty->IsA<FNameProperty>())
219                   Записывает в Type.ValueType значение EPropertyBagPropertyType::Name
221                 Иначе
221                   Если (InProperty->IsA<FStrProperty>())
223                     Записывает в Type.ValueType значение EPropertyBagPropertyType::String
225                   Иначе
225                     Если (InProperty->IsA<FTextProperty>())
227                       Записывает в Type.ValueType значение EPropertyBagPropertyType::Text
229                     Иначе
229                       Если (InProperty->IsA<FStructProperty>())
231                         Записывает в Type.ValueType значение EPropertyBagPropertyType::Struct
232                         Записывает в Type.ValueTypeObject значение CastField<FStructProperty>(InProperty)->Struct
234                       Иначе
234                         Если (InProperty->IsA<FObjectPropertyBase>())
236                           Объявляет — UClass* Class = CastField<FObjectPropertyBase>(InProperty)->PropertyClass;
237                           Если (InProperty->IsA<FClassProperty>())
239                             Записывает в Type.ValueType значение EPropertyBagPropertyType::Class
240                             Записывает в Type.ValueTypeObject значение CastField<FClassProperty>(InProperty)->MetaClass
242                           Иначе
242                             Если (InProperty->IsA<FObjectProperty>())
244                               Если (Class == UClass::StaticClass())
246                                 Записывает в Type.ValueType значение EPropertyBagPropertyType::Class
247                                 Записывает в Type.ValueTypeObject значение UObject::StaticClass()
249                               Иначе
251                                 Записывает в Type.ValueType значение EPropertyBagPropertyType::Object
252                                 Записывает в Type.ValueTypeObject значение Class
255                             Иначе
255                               Если (InProperty->IsA<FSoftClassProperty>())
257                                 Записывает в Type.ValueType значение EPropertyBagPropertyType::SoftClass
258                                 Записывает в Type.ValueTypeObject значение CastField<FSoftClassProperty>(InProperty)->MetaClass
260                               Иначе
260                                 Если (InProperty->IsA<FSoftObjectProperty>())
262                                   Записывает в Type.ValueType значение EPropertyBagPropertyType::SoftObject
263                                   Записывает в Type.ValueTypeObject значение Class
266                         Иначе
266                           Если (InProperty->IsA<FEnumProperty>())
268                             Записывает в Type.ValueType значение EPropertyBagPropertyType::Enum
269                             Записывает в Type.ValueTypeObject значение CastField<FEnumProperty>(InProperty)->GetEnum()
272 Возвращает Type
```

<a id="sym-336752"></a>

## FAnimNextParamType::IsValidObject

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 276 · function

```
bool FAnimNextParamType::IsValidObject() const
```

AST · строки 276–314

```
278 Выбор ветви — switch(ValueType)
280   Ветка default
281   Ветка EValueType::None
282   Ветка EValueType::Bool
283   Ветка EValueType::Byte
284   Ветка EValueType::Int32
285   Ветка EValueType::Int64
286   Ветка EValueType::Float
287   Ветка EValueType::Double
288   Ветка EValueType::Name
289   Ветка EValueType::String
290   Ветка EValueType::Text
291     Возвращает false
292   Ветка EValueType::Enum
294     Объявляет — const UObject* ResolvedObject = ValueTypeObject.Get();
295     Возвращает ResolvedObject && ResolvedObject->IsA(UEnum::StaticClass())
297   Ветка EValueType::Struct
299     Объявляет — const UObject* ResolvedObject = ValueTypeObject.Get();
300     Возвращает ResolvedObject && ResolvedObject->IsA(UScriptStruct::StaticClass())
302   Ветка EValueType::Object
303   Ветка EValueType::SoftObject
304   Ветка EValueType::Class
305   Ветка EValueType::SoftClass
307     Объявляет — const UObject* ResolvedObject = ValueTypeObject.Get();
308     Возвращает ResolvedObject && ResolvedObject->IsA(UClass::StaticClass())
310   Ветка EValueType::UInt32
311   Ветка EValueType::UInt64
312     Возвращает false
```

<a id="sym-336753"></a>

## FAnimNextParamType::GetSize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 316 · function

```
size_t FAnimNextParamType::GetSize() const
```

AST · строки 316–330

```
318 Выбор ветви — switch(ContainerType)
320   Ветка EContainerType::None
321     Возвращает GetValueTypeSize()
322   Ветка EContainerType::Array
323     Возвращает sizeof(TArray<uint8>)
324   Ветка default
325     Выходит из ближайшего цикла или switch — break;
328 Вызывает checkf(false, TEXT("Error: FParameterType::GetSize: Unknown Type Container %d, Value %d"), EnumToUnderlyingType(ContainerType), EnumToUnderlyingType(ValueType))
329 Возвращает 0
```

<a id="sym-336754"></a>

## FAnimNextParamType::GetValueTypeSize

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 332 · function

```
size_t FAnimNextParamType::GetValueTypeSize() const
```

AST · строки 332–387

```
334 Выбор ветви — switch(ValueType)
336   Ветка EValueType::None
337     Возвращает 0
338   Ветка EValueType::Bool
339     Возвращает sizeof(bool)
340   Ветка EValueType::Byte
341     Возвращает sizeof(uint8)
342   Ветка EValueType::Int32
343     Возвращает sizeof(int32)
344   Ветка EValueType::Int64
345     Возвращает sizeof(int64)
346   Ветка EValueType::Float
347     Возвращает sizeof(float)
348   Ветка EValueType::Double
349     Возвращает sizeof(double)
350   Ветка EValueType::Name
351     Возвращает sizeof(FName)
352   Ветка EValueType::String
353     Возвращает sizeof(FString)
354   Ветка EValueType::Text
355     Возвращает sizeof(FText)
356   Ветка EValueType::Enum
358     Возвращает sizeof(uint8)
359   Ветка EValueType::Struct
360     Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(ValueTypeObject.Get()))
362       Возвращает ScriptStruct->GetStructureSize()
364     Иначе
366       Вызывает checkf(false, TEXT("Error: FParameterType::GetValueTypeSize: Unknown Struct Type"))
367       Возвращает 0
369   Ветка EValueType::Object
370     Возвращает sizeof(TObjectPtr<UObject>)
371   Ветка EValueType::SoftObject
372     Возвращает sizeof(TSoftObjectPtr<UObject>)
373   Ветка EValueType::Class
374     Возвращает sizeof(TSubclassOf<UObject>)
375   Ветка EValueType::SoftClass
376     Возвращает sizeof(TSoftClassPtr<UObject>)
377   Ветка EValueType::UInt32
378     Возвращает sizeof(uint32)
379   Ветка EValueType::UInt64
380     Возвращает sizeof(uint64)
381   Ветка default
382     Выходит из ближайшего цикла или switch — break;
385 Вызывает checkf(false, TEXT("Error: FParameterType::GetValueTypeSize: Unknown Type Container %d, Value %d"), EnumToUnderlyingType(ContainerType), EnumToUnderlyingType(ValueType))
386 Возвращает 0
```

<a id="sym-336755"></a>

## FAnimNextParamType::GetAlignment

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 389 · function

```
size_t FAnimNextParamType::GetAlignment() const
```

AST · строки 389–403

```
391 Выбор ветви — switch(ContainerType)
393   Ветка EContainerType::None
394     Возвращает GetValueTypeAlignment()
395   Ветка EContainerType::Array
396     Возвращает sizeof(TArray<uint8>)
397   Ветка default
398     Выходит из ближайшего цикла или switch — break;
401 Вызывает checkf(false, TEXT("Error: FParameterType::GetAlignment: Unknown Type: Container %d, Value %d"), EnumToUnderlyingType(ContainerType), EnumToUnderlyingType(ValueType))
402 Возвращает 0
```

<a id="sym-336756"></a>

## FAnimNextParamType::GetValueTypeAlignment

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 405 · function

```
size_t FAnimNextParamType::GetValueTypeAlignment() const
```

AST · строки 405–460

```
407 Выбор ветви — switch(ValueType)
409   Ветка EValueType::None
410     Возвращает 0
411   Ветка EValueType::Bool
412     Возвращает alignof(bool)
413   Ветка EValueType::Byte
414     Возвращает alignof(uint8)
415   Ветка EValueType::Int32
416     Возвращает alignof(int32)
417   Ветка EValueType::Int64
418     Возвращает alignof(int64)
419   Ветка EValueType::Float
420     Возвращает alignof(float)
421   Ветка EValueType::Double
422     Возвращает alignof(double)
423   Ветка EValueType::Name
424     Возвращает alignof(FName)
425   Ветка EValueType::String
426     Возвращает alignof(FString)
427   Ветка EValueType::Text
428     Возвращает alignof(FText)
429   Ветка EValueType::Enum
431     Возвращает alignof(uint8)
432   Ветка EValueType::Struct
433     Если (const UScriptStruct* ScriptStruct = Cast<UScriptStruct>(ValueTypeObject.Get()))
435       Возвращает ScriptStruct->GetMinAlignment()
437     Иначе
439       Вызывает checkf(false, TEXT("Error: FParameterType::GetValueTypeAlignment: Unknown Struct Type"))
440       Возвращает 0
442   Ветка EValueType::Object
443     Возвращает alignof(TObjectPtr<UObject>)
444   Ветка EValueType::SoftObject
445     Возвращает alignof(TSoftObjectPtr<UObject>)
446   Ветка EValueType::Class
447     Возвращает alignof(TSubclassOf<UObject>)
448   Ветка EValueType::SoftClass
449     Возвращает alignof(TSoftClassPtr<UObject>)
450   Ветка EValueType::UInt32
451     Возвращает alignof(uint32)
452   Ветка EValueType::UInt64
453     Возвращает alignof(uint64)
454   Ветка default
455     Выходит из ближайшего цикла или switch — break;
458 Вызывает checkf(false, TEXT("Error: FParameterType::GetValueTypeAlignment: Unknown Type: Container %d, Value %d"), EnumToUnderlyingType(ContainerType), EnumToUnderlyingType(ValueType))
459 Возвращает 0
```

<a id="sym-336757"></a>

## FAnimNextParamType::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 462 · function

```
void FAnimNextParamType::ToString(FStringBuilderBase & InStringBuilder) const
```

AST · строки 462–596

```
464 Объявляет — auto GetTypeString = [this, &InStringBuilder]() { switch(ValueType) { case EValueType::None: InStringBuilder.Append(TEXT("None")); break; case EValueType::Bool: InStringBuilder.Append(TEXT("bool")); break; case EValueType::Byte: InStringBuilder.Append(TEXT("uint8")); break; case EValueType::Int32: InStringBuilder.Append(TEXT("int32")); break; case EValueType::Int64: InStringBuilder.Append(TEXT("int64")); break; case EValueType::Float: InStringBuilder.Append(TEXT("float")); break; case EValueType::Double: InStringBuilder.Append(TEXT("double")); break; case EValueType::Name: InStringBuilder.Append(TEXT("FName")); break; case EValueType::String: InStringBuilder.Append(TEXT("FString")); break; case EValueType::Text: InStringBuilder.Append(TEXT("FText")); break; case EValueType::Enum: if(const UEnum* Enum = Cast<UEnum>(ValueTypeObject.Get())) { InStringBuilder.Append(TEXT("E")); InStringBuilder.Append(Enum->GetName()); } else { InStringBuilder.Append(TEXT("Error: Unknown Enum")); } break; case EValueType::Struct: if(const UScriptStruct* Struct = Cast<UScriptStruct>(ValueTypeObject.Get())) { InStringBuilder.Append(TEXT("F")); InStringBuilder.Append(Struct->GetName()); } else { InStringBuilder.Append(TEXT("Error: Unknown Struct")); } break; case EValueType::Object: if(const UClass* Class = Cast<UClass>(ValueTypeObject.Get())) { InStringBuilder.Append(TEXT("TObjectPtr<U")); InStringBuilder.Append(Class->GetName()); InStringBuilder.Append(TEXT(">")); } else { InStringBuilder.Append(TEXT("Error: TObjectPtr of Unknown Class")); } break; case EValueType::SoftObject: if(const UClass* Class = Cast<UClass>(ValueTypeObject.Get())) { InStringBuilder.Append(TEXT("TSoftObjectPtr<U")); InStringBuilder.Append(Class->GetName()); InStringBuilder.Append(TEXT(">")); } else { InStringBuilder.Append(TEXT("Error: TSoftObjectPtr of Unknown Class")); } break; case EValueType::Class: if(const UClass* Class = Cast<UClass>(ValueTypeObject.Get())) { InStringBuilder.Append(TEXT("TSubClassOf<U")); InStringBuilder.Append(Class->GetName()); InStringBuilder.Append(TEXT(">")); } else { InStringBuilder.Append(TEXT("Error: TSubClassOf of Unknown Class")); } break; case EValueType::SoftClass: if(const UClass* Class = Cast<UClass>(ValueTypeObject.Get())) { InStringBuilder.Append(TEXT("TSoftClassPtr<U")); InStringBuilder.Append(Class->GetName()); InStringBuilder.Append(TEXT(">")); } else { InStringBuilder.Append(TEXT("Error: TSoftClassPtr of Unknown Class")); } break; case EValueType::UInt32: InStringBuilder.Append(TEXT("uint32")); break; case EValueType::UInt64: InStringBuilder.Append(TEXT("uint64")); break; default: InStringBuilder.Append(TEXT("Error: Unknown value type")); break; } };
580 Выбор ветви — switch(ContainerType)
582   Ветка EContainerType::None
583     Вызывает GetTypeString()
584     Выходит из ближайшего цикла или switch — break;
585   Ветка EContainerType::Array
587     Вызывает InStringBuilder.Append(TEXT("TArray<"))
588     Вызывает GetTypeString()
589     Вызывает InStringBuilder.Append(TEXT(">"))
591     Выходит из ближайшего цикла или switch — break;
592   Ветка default
593     Вызывает InStringBuilder.Append(TEXT("Error: Unknown container type"))
594     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-336758"></a>

## FAnimNextParamType::ToString::__anonc8839ce20202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 465 · function

```
FAnimNextParamType::ToString::__anonc8839ce20202()
```

Лямбда AST · строки 465–578

```
464 Захват лямбды — [this, &InStringBuilder]
466 Выбор ветви — switch(ValueType)
468   Ветка EValueType::None
469     Вызывает InStringBuilder.Append(TEXT("None"))
470     Выходит из ближайшего цикла или switch — break;
471   Ветка EValueType::Bool
472     Вызывает InStringBuilder.Append(TEXT("bool"))
473     Выходит из ближайшего цикла или switch — break;
474   Ветка EValueType::Byte
475     Вызывает InStringBuilder.Append(TEXT("uint8"))
476     Выходит из ближайшего цикла или switch — break;
477   Ветка EValueType::Int32
478     Вызывает InStringBuilder.Append(TEXT("int32"))
479     Выходит из ближайшего цикла или switch — break;
480   Ветка EValueType::Int64
481     Вызывает InStringBuilder.Append(TEXT("int64"))
482     Выходит из ближайшего цикла или switch — break;
483   Ветка EValueType::Float
484     Вызывает InStringBuilder.Append(TEXT("float"))
485     Выходит из ближайшего цикла или switch — break;
486   Ветка EValueType::Double
487     Вызывает InStringBuilder.Append(TEXT("double"))
488     Выходит из ближайшего цикла или switch — break;
489   Ветка EValueType::Name
490     Вызывает InStringBuilder.Append(TEXT("FName"))
491     Выходит из ближайшего цикла или switch — break;
492   Ветка EValueType::String
493     Вызывает InStringBuilder.Append(TEXT("FString"))
494     Выходит из ближайшего цикла или switch — break;
495   Ветка EValueType::Text
496     Вызывает InStringBuilder.Append(TEXT("FText"))
497     Выходит из ближайшего цикла или switch — break;
498   Ветка EValueType::Enum
499     Если (const UEnum* Enum = Cast<UEnum>(ValueTypeObject.Get()))
501       Вызывает InStringBuilder.Append(TEXT("E"))
502       Вызывает InStringBuilder.Append(Enum->GetName())
504     Иначе
506       Вызывает InStringBuilder.Append(TEXT("Error: Unknown Enum"))
508     Выходит из ближайшего цикла или switch — break;
509   Ветка EValueType::Struct
510     Если (const UScriptStruct* Struct = Cast<UScriptStruct>(ValueTypeObject.Get()))
512       Вызывает InStringBuilder.Append(TEXT("F"))
513       Вызывает InStringBuilder.Append(Struct->GetName())
515     Иначе
517       Вызывает InStringBuilder.Append(TEXT("Error: Unknown Struct"))
519     Выходит из ближайшего цикла или switch — break;
520   Ветка EValueType::Object
521     Если (const UClass* Class = Cast<UClass>(ValueTypeObject.Get()))
523       Вызывает InStringBuilder.Append(TEXT("TObjectPtr<U"))
524       Вызывает InStringBuilder.Append(Class->GetName())
525       Вызывает InStringBuilder.Append(TEXT(">"))
527     Иначе
529       Вызывает InStringBuilder.Append(TEXT("Error: TObjectPtr of Unknown Class"))
531     Выходит из ближайшего цикла или switch — break;
532   Ветка EValueType::SoftObject
533     Если (const UClass* Class = Cast<UClass>(ValueTypeObject.Get()))
535       Вызывает InStringBuilder.Append(TEXT("TSoftObjectPtr<U"))
536       Вызывает InStringBuilder.Append(Class->GetName())
537       Вызывает InStringBuilder.Append(TEXT(">"))
539     Иначе
541       Вызывает InStringBuilder.Append(TEXT("Error: TSoftObjectPtr of Unknown Class"))
543     Выходит из ближайшего цикла или switch — break;
544   Ветка EValueType::Class
545     Если (const UClass* Class = Cast<UClass>(ValueTypeObject.Get()))
547       Вызывает InStringBuilder.Append(TEXT("TSubClassOf<U"))
548       Вызывает InStringBuilder.Append(Class->GetName())
549       Вызывает InStringBuilder.Append(TEXT(">"))
551     Иначе
553       Вызывает InStringBuilder.Append(TEXT("Error: TSubClassOf of Unknown Class"))
555     Выходит из ближайшего цикла или switch — break;
556   Ветка EValueType::SoftClass
557     Если (const UClass* Class = Cast<UClass>(ValueTypeObject.Get()))
559       Вызывает InStringBuilder.Append(TEXT("TSoftClassPtr<U"))
560       Вызывает InStringBuilder.Append(Class->GetName())
561       Вызывает InStringBuilder.Append(TEXT(">"))
563     Иначе
565       Вызывает InStringBuilder.Append(TEXT("Error: TSoftClassPtr of Unknown Class"))
567     Выходит из ближайшего цикла или switch — break;
568   Ветка EValueType::UInt32
569     Вызывает InStringBuilder.Append(TEXT("uint32"))
570     Выходит из ближайшего цикла или switch — break;
571   Ветка EValueType::UInt64
572     Вызывает InStringBuilder.Append(TEXT("uint64"))
573     Выходит из ближайшего цикла или switch — break;
574   Ветка default
575     Вызывает InStringBuilder.Append(TEXT("Error: Unknown value type"))
576     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-336759"></a>

## FAnimNextParamType::ToString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 598 · function

```
FString FAnimNextParamType::ToString() const
```

AST · строки 598–603

```
600 Объявляет — TStringBuilder<128> StringBuilder;
601 Вызывает ToString(StringBuilder)
602 Возвращает StringBuilder.ToString()
```

<a id="sym-336760"></a>

## FAnimNextParamType::FromString

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 605 · function

```
FAnimNextParamType FAnimNextParamType::FromString(const FString & InString)
```

AST · строки 605–713

```
607 Объявляет — auto GetInnerType = [](const FString& InTypeString, FAnimNextParamType& OutType) { static TMap<FString, FAnimNextParamType> BasicTypes = { { TEXT("bool"), GetType<bool>() }, { TEXT("uint8"), GetType<uint8>() }, { TEXT("int32"), GetType<int32>() }, { TEXT("int64"), GetType<int64>() }, { TEXT("float"), GetType<float>() }, { TEXT("double"), GetType<double>() }, { TEXT("FName"), GetType<FName>() }, { TEXT("FString"), GetType<FString>() }, { TEXT("FText"), GetType<FText>() }, { TEXT("uint32"), GetType<uint32>() }, { TEXT("uint64"), GetType<uint64>() }, }; if(const FAnimNextParamType* BasicType = BasicTypes.Find(InTypeString)) { OutType = *BasicType; return true; } // Check for object/struct/enum EValueType ObjectValueType = EValueType::None; FString ObjectInnerString; if(InTypeString.StartsWith(TEXT("U"), ESearchCase::CaseSensitive)) { ObjectInnerString = InTypeString.RightChop(1).TrimStartAndEnd(); ObjectValueType = EValueType::Object; } else if(InTypeString.StartsWith(TEXT("TObjectPtr<U"), ESearchCase::CaseSensitive)) { ObjectInnerString = InTypeString.RightChop(12).LeftChop(1).TrimStartAndEnd(); ObjectValueType = EValueType::Object; } else if(InTypeString.StartsWith(TEXT("TSubClassOf<U"), ESearchCase::CaseSensitive)) { ObjectInnerString = InTypeString.RightChop(13).LeftChop(1).TrimStartAndEnd(); ObjectValueType = EValueType::Class; } else if(InTypeString.StartsWith(TEXT("F"), ESearchCase::CaseSensitive)) { ObjectInnerString = InTypeString.RightChop(1).TrimStartAndEnd(); ObjectValueType = EValueType::Struct; } else if(InTypeString.StartsWith(TEXT("E"), ESearchCase::CaseSensitive)) { ObjectInnerString = InTypeString.RightChop(1).TrimStartAndEnd(); ObjectValueType = EValueType::Enum; } else if(InTypeString.StartsWith(TEXT("TEnumAsByte<U"), ESearchCase::CaseSensitive)) { ObjectInnerString = InTypeString.RightChop(13).LeftChop(1).TrimStartAndEnd(); ObjectValueType = EValueType::Enum; } if(UObject* ObjectType = FindFirstObjectSafe<UObject>(*ObjectInnerString, EFindFirstObjectOptions::NativeFirst)) { OutType.ValueType = ObjectValueType; OutType.ValueTypeObject = nullptr; switch(ObjectValueType) { case EPropertyBagPropertyType::Enum: OutType.ValueTypeObject = Cast<UEnum>(ObjectType); break; case EPropertyBagPropertyType::Struct: OutType.ValueTypeObject = Cast<UScriptStruct>(ObjectType); break; case EPropertyBagPropertyType::Object: OutType.ValueTypeObject = Cast<UClass>(ObjectType); break; case EPropertyBagPropertyType::Class: OutType.ValueTypeObject = Cast<UClass>(ObjectType); break; default: break; } return OutType.ValueTypeObject != nullptr; } return false; };
694 Объявляет — FAnimNextParamType Type;
695 Если (GetInnerType(InString, Type))
697   Возвращает Type
701 Если (InString.StartsWith(TEXT("TArray<"), ESearchCase::CaseSensitive))
703   Объявляет — const FString InnerTypeString = InString.RightChop(7).LeftChop(1).TrimStartAndEnd();
704   Объявляет — FAnimNextParamType Type;
705   Если (GetInnerType(InnerTypeString, Type))
707     Записывает в Type.ContainerType значение EContainerType::Array
708     Возвращает Type
712 Возвращает FAnimNextParamType()
```

<a id="sym-336761"></a>

## FAnimNextParamType::FromString::__anonc8839ce20302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 608 · function

```
FAnimNextParamType::FromString::__anonc8839ce20302(const FString& InTypeString, FAnimNextParamType& OutType)
```

Лямбда AST · строки 608–691

```
607 Захват лямбды — []
609 Объявляет — static TMap<FString, FAnimNextParamType> BasicTypes = { { TEXT("bool"), GetType<bool>() }, { TEXT("uint8"), GetType<uint8>() }, { TEXT("int32"), GetType<int32>() }, { TEXT("int64"), GetType<int64>() }, { TEXT("float"), GetType<float>() }, { TEXT("double"), GetType<double>() }, { TEXT("FName"), GetType<FName>() }, { TEXT("FString"), GetType<FString>() }, { TEXT("FText"), GetType<FText>() }, { TEXT("uint32"), GetType<uint32>() }, { TEXT("uint64"), GetType<uint64>() }, };
624 Если (const FAnimNextParamType* BasicType = BasicTypes.Find(InTypeString))
626   Записывает в OutType значение *BasicType
627   Возвращает true
631 Объявляет — EValueType ObjectValueType = EValueType::None;
632 Объявляет — FString ObjectInnerString;
633 Если (InTypeString.StartsWith(TEXT("U"), ESearchCase::CaseSensitive))
635   Записывает в ObjectInnerString значение InTypeString.RightChop(1).TrimStartAndEnd()
636   Записывает в ObjectValueType значение EValueType::Object
638 Иначе
638   Если (InTypeString.StartsWith(TEXT("TObjectPtr<U"), ESearchCase::CaseSensitive))
640     Записывает в ObjectInnerString значение InTypeString.RightChop(12).LeftChop(1).TrimStartAndEnd()
641     Записывает в ObjectValueType значение EValueType::Object
643   Иначе
643     Если (InTypeString.StartsWith(TEXT("TSubClassOf<U"), ESearchCase::CaseSensitive))
645       Записывает в ObjectInnerString значение InTypeString.RightChop(13).LeftChop(1).TrimStartAndEnd()
646       Записывает в ObjectValueType значение EValueType::Class
648     Иначе
648       Если (InTypeString.StartsWith(TEXT("F"), ESearchCase::CaseSensitive))
650         Записывает в ObjectInnerString значение InTypeString.RightChop(1).TrimStartAndEnd()
651         Записывает в ObjectValueType значение EValueType::Struct
653       Иначе
653         Если (InTypeString.StartsWith(TEXT("E"), ESearchCase::CaseSensitive))
655           Записывает в ObjectInnerString значение InTypeString.RightChop(1).TrimStartAndEnd()
656           Записывает в ObjectValueType значение EValueType::Enum
658         Иначе
658           Если (InTypeString.StartsWith(TEXT("TEnumAsByte<U"), ESearchCase::CaseSensitive))
660             Записывает в ObjectInnerString значение InTypeString.RightChop(13).LeftChop(1).TrimStartAndEnd()
661             Записывает в ObjectValueType значение EValueType::Enum
664 Если (UObject* ObjectType = FindFirstObjectSafe<UObject>(*ObjectInnerString, EFindFirstObjectOptions::NativeFirst))
666   Записывает в OutType.ValueType значение ObjectValueType
667   Записывает в OutType.ValueTypeObject значение nullptr
669   Выбор ветви — switch(ObjectValueType)
671     Ветка EPropertyBagPropertyType::Enum
672       Записывает в OutType.ValueTypeObject значение Cast<UEnum>(ObjectType)
673       Выходит из ближайшего цикла или switch — break;
674     Ветка EPropertyBagPropertyType::Struct
675       Записывает в OutType.ValueTypeObject значение Cast<UScriptStruct>(ObjectType)
676       Выходит из ближайшего цикла или switch — break;
677     Ветка EPropertyBagPropertyType::Object
678       Записывает в OutType.ValueTypeObject значение Cast<UClass>(ObjectType)
679       Выходит из ближайшего цикла или switch — break;
680     Ветка EPropertyBagPropertyType::Class
681       Записывает в OutType.ValueTypeObject значение Cast<UClass>(ObjectType)
682       Выходит из ближайшего цикла или switch — break;
683     Ветка default
684       Выходит из ближайшего цикла или switch — break;
687   Возвращает OutType.ValueTypeObject != nullptr
690 Возвращает false
```

<a id="sym-336762"></a>

## FAnimNextParamType::IsObjectType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamType.cpp, строка 715 · function

```
bool FAnimNextParamType::IsObjectType() const
```

AST · строки 715–727

```
717 Выбор ветви — switch (ValueType)
719   Ветка EValueType::Object
720   Ветка EValueType::SoftObject
721   Ветка EValueType::Class
722   Ветка EValueType::SoftClass
723     Возвращает true
724   Ветка default
725     Возвращает false
```

<a id="sym-336763"></a>

## UE::UAF::FParamUtils::GetCompatibility

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamUtils.cpp, строка 15 · function

```
FParamCompatibility UE::UAF::FParamUtils::GetCompatibility(const FAnimNextParamType & InLHS,const FAnimNextParamType & InRHS)
```

AST · строки 15–216

```
17 Выбор ветви — switch (InRHS.GetValueType())
19   Ветка EPropertyBagPropertyType::Bool
20     Выбор ветви — switch (InLHS.GetValueType())
22       Ветка EPropertyBagPropertyType::Bool
23         Возвращает EParamCompatibility::Compatible_Equal
25     Выходит из ближайшего цикла или switch — break;
26   Ветка EPropertyBagPropertyType::Byte
27     Выбор ветви — switch (InLHS.GetValueType())
29       Ветка EPropertyBagPropertyType::Bool
30         Возвращает EParamCompatibility::Incompatible_DataLoss
31       Ветка EPropertyBagPropertyType::Byte
32         Возвращает EParamCompatibility::Compatible_Equal
33       Ветка EPropertyBagPropertyType::Int32
34         Возвращает EParamCompatibility::Compatible_Promotion
35       Ветка EPropertyBagPropertyType::Int64
36         Возвращает EParamCompatibility::Compatible_Promotion
37       Ветка EPropertyBagPropertyType::Float
38         Возвращает EParamCompatibility::Compatible_Promotion
39       Ветка EPropertyBagPropertyType::Double
40         Возвращает EParamCompatibility::Compatible_Promotion
42     Выходит из ближайшего цикла или switch — break;
43   Ветка EPropertyBagPropertyType::Int32
44     Выбор ветви — switch (InLHS.GetValueType())
46       Ветка EPropertyBagPropertyType::Bool
47         Возвращает EParamCompatibility::Incompatible_DataLoss
48       Ветка EPropertyBagPropertyType::Byte
49         Возвращает EParamCompatibility::Incompatible_DataLoss
50       Ветка EPropertyBagPropertyType::Int32
51         Возвращает EParamCompatibility::Compatible_Equal
52       Ветка EPropertyBagPropertyType::Int64
53         Возвращает EParamCompatibility::Compatible_Promotion
54       Ветка EPropertyBagPropertyType::Float
55         Возвращает EParamCompatibility::Incompatible_DataLoss
56       Ветка EPropertyBagPropertyType::Double
57         Возвращает EParamCompatibility::Compatible_Promotion
59     Выходит из ближайшего цикла или switch — break;
60   Ветка EPropertyBagPropertyType::Int64
61     Выбор ветви — switch (InLHS.GetValueType())
63       Ветка EPropertyBagPropertyType::Bool
64         Возвращает EParamCompatibility::Incompatible_DataLoss
65       Ветка EPropertyBagPropertyType::Byte
66         Возвращает EParamCompatibility::Incompatible_DataLoss
67       Ветка EPropertyBagPropertyType::Int32
68         Возвращает EParamCompatibility::Incompatible_DataLoss
69       Ветка EPropertyBagPropertyType::Int64
70         Возвращает EParamCompatibility::Compatible_Equal
71       Ветка EPropertyBagPropertyType::Float
72         Возвращает EParamCompatibility::Incompatible_DataLoss
73       Ветка EPropertyBagPropertyType::Double
74         Возвращает EParamCompatibility::Incompatible_DataLoss
76     Выходит из ближайшего цикла или switch — break;
77   Ветка EPropertyBagPropertyType::Float
78     Выбор ветви — switch (InLHS.GetValueType())
80       Ветка EPropertyBagPropertyType::Bool
81         Возвращает EParamCompatibility::Incompatible_DataLoss
82       Ветка EPropertyBagPropertyType::Byte
83         Возвращает EParamCompatibility::Incompatible_DataLoss
84       Ветка EPropertyBagPropertyType::Int32
85         Возвращает EParamCompatibility::Incompatible_DataLoss
86       Ветка EPropertyBagPropertyType::Int64
87         Возвращает EParamCompatibility::Incompatible_DataLoss
88       Ветка EPropertyBagPropertyType::Float
89         Возвращает EParamCompatibility::Compatible_Equal
90       Ветка EPropertyBagPropertyType::Double
91         Возвращает EParamCompatibility::Compatible_Promotion
93     Выходит из ближайшего цикла или switch — break;
94   Ветка EPropertyBagPropertyType::Double
95     Выбор ветви — switch (InLHS.GetValueType())
97       Ветка EPropertyBagPropertyType::Bool
98         Возвращает EParamCompatibility::Incompatible_DataLoss
99       Ветка EPropertyBagPropertyType::Byte
100         Возвращает EParamCompatibility::Incompatible_DataLoss
101       Ветка EPropertyBagPropertyType::Int32
102         Возвращает EParamCompatibility::Incompatible_DataLoss
103       Ветка EPropertyBagPropertyType::Int64
104         Возвращает EParamCompatibility::Incompatible_DataLoss
105       Ветка EPropertyBagPropertyType::Float
106         Возвращает EParamCompatibility::Incompatible_DataLoss
107       Ветка EPropertyBagPropertyType::Double
108         Возвращает EParamCompatibility::Compatible_Equal
110     Выходит из ближайшего цикла или switch — break;
111   Ветка EPropertyBagPropertyType::Name
112     Выбор ветви — switch (InLHS.GetValueType())
114       Ветка EPropertyBagPropertyType::Name
115         Возвращает EParamCompatibility::Compatible_Equal
117     Выходит из ближайшего цикла или switch — break;
118   Ветка EPropertyBagPropertyType::String
119     Выбор ветви — switch (InLHS.GetValueType())
121       Ветка EPropertyBagPropertyType::String
122         Возвращает EParamCompatibility::Compatible_Equal
124     Выходит из ближайшего цикла или switch — break;
125   Ветка EPropertyBagPropertyType::Text
126     Выбор ветви — switch (InLHS.GetValueType())
128       Ветка EPropertyBagPropertyType::Text
129         Возвращает EParamCompatibility::Compatible_Equal
131     Выходит из ближайшего цикла или switch — break;
132   Ветка EPropertyBagPropertyType::Struct
133     Выбор ветви — switch (InLHS.GetValueType())
135       Ветка EPropertyBagPropertyType::Struct
136         Если (InLHS.GetValueTypeObject() == InRHS.GetValueTypeObject())
138           Возвращает EParamCompatibility::Compatible_Equal
140         Иначе
140           Если (InLHS.GetValueTypeObject() && InRHS.GetValueTypeObject() && CastChecked<UScriptStruct>(InRHS.GetValueTypeObject())->IsChildOf(CastChecked<UScriptStruct>(InLHS.GetValueTypeObject())))
142             Возвращает EParamCompatibility::Compatible_Cast
145     Выходит из ближайшего цикла или switch — break;
146   Ветка EPropertyBagPropertyType::Object
147     Выбор ветви — switch (InLHS.GetValueType())
149       Ветка EPropertyBagPropertyType::Object
150         Если (InLHS.GetValueTypeObject() == InRHS.GetValueTypeObject())
152           Возвращает EParamCompatibility::Compatible_Equal
154         Если (InLHS.GetValueTypeObject() && InRHS.GetValueTypeObject() && CastChecked<UClass>(InRHS.GetValueTypeObject())->IsChildOf(CastChecked<UClass>(InLHS.GetValueTypeObject())))
156           Возвращает EParamCompatibility::Compatible_Cast
159     Выходит из ближайшего цикла или switch — break;
160   Ветка EPropertyBagPropertyType::SoftObject
161     Выбор ветви — switch (InLHS.GetValueType())
163       Ветка EPropertyBagPropertyType::SoftObject
164         Если (InLHS.GetValueTypeObject() == InRHS.GetValueTypeObject())
166           Возвращает EParamCompatibility::Compatible_Equal
168         Если (InLHS.GetValueTypeObject() && InRHS.GetValueTypeObject() && CastChecked<UClass>(InRHS.GetValueTypeObject())->IsChildOf(CastChecked<UClass>(InLHS.GetValueTypeObject())))
170           Возвращает EParamCompatibility::Compatible_Cast
173     Выходит из ближайшего цикла или switch — break;
174   Ветка EPropertyBagPropertyType::Class
175     Выбор ветви — switch (InLHS.GetValueType())
177       Ветка EPropertyBagPropertyType::Class
178         Если (InLHS.GetValueTypeObject() == InRHS.GetValueTypeObject())
180           Возвращает EParamCompatibility::Compatible_Equal
182         Если (InLHS.GetValueTypeObject() && InRHS.GetValueTypeObject() && CastChecked<UClass>(InRHS.GetValueTypeObject())->IsChildOf(CastChecked<UClass>(InLHS.GetValueTypeObject())))
184           Возвращает EParamCompatibility::Compatible_Cast
187     Выходит из ближайшего цикла или switch — break;
188   Ветка EPropertyBagPropertyType::SoftClass
189     Выбор ветви — switch (InLHS.GetValueType())
191       Ветка EPropertyBagPropertyType::SoftClass
192         Если (InLHS.GetValueTypeObject() == InRHS.GetValueTypeObject())
194           Возвращает EParamCompatibility::Compatible_Equal
196         Если (InLHS.GetValueTypeObject() && InRHS.GetValueTypeObject() && CastChecked<UClass>(InRHS.GetValueTypeObject())->IsChildOf(CastChecked<UClass>(InLHS.GetValueTypeObject())))
198           Возвращает EParamCompatibility::Compatible_Cast
201     Выходит из ближайшего цикла или switch — break;
202   Ветка EPropertyBagPropertyType::Enum
203     Выбор ветви — switch (InLHS.GetValueType())
205       Ветка EPropertyBagPropertyType::Enum
206         Если (InLHS.GetValueTypeObject() == InRHS.GetValueTypeObject())
208           Возвращает EParamCompatibility::Compatible_Equal
210         Выходит из ближайшего цикла или switch — break;
212     Выходит из ближайшего цикла или switch — break;
215 Возвращает EParamCompatibility::Incompatible
```

<a id="sym-336764"></a>

## UE::UAF::CanUseFunctionInternal

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamUtils.cpp, строка 218 · function

```
bool UE::UAF::CanUseFunctionInternal(const UFunction * InFunction,const UClass * InExpectedClass,FProperty * & OutReturnProperty)
```

AST · строки 218–314

```
220 Объявляет — UClass* FunctionClass = InFunction->GetOuterUClass();
221 Если (FunctionClass->IsChildOf(UBlueprintFunctionLibrary::StaticClass()))
224   Если (!InFunction->HasAllFunctionFlags(FUNC_BlueprintCallable | FUNC_Static | FUNC_Public))
226     Возвращает false
229   Объявляет — const bool bValidNative = InFunction->HasAllFunctionFlags(FUNC_Native) && InFunction->NumParms == 2;
230   Объявляет — const bool bValidNonNative = !InFunction->HasAllFunctionFlags(FUNC_Native) && InFunction->NumParms == 3;
231   Если (!(bValidNative || bValidNonNative))
233     Возвращает false
236   Объявляет — int32 ParamIndex = 0;
237   Цикл — for(TFieldIterator<FProperty> It(InFunction); It && (It->PropertyFlags & CPF_Parm); ++It, ++ParamIndex)
240     Если (ParamIndex == 0)
242       Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(*It);
243       Если (ObjectProperty == nullptr)
245         Возвращает false
250       Ветка препроцессора — #if WITH_EDITORONLY_DATA
251         Если (InExpectedClass != nullptr)
254           Если (ObjectProperty->PropertyClass == UObject::StaticClass())
256             Объявляет — const FString& AllowedClassMeta = ObjectProperty->GetMetaData("AllowedClass");
257             Если (AllowedClassMeta.Len() == 0)
259               Возвращает false
262             Объявляет — const UClass* AllowedClass = FindObject<UClass>(nullptr, *AllowedClassMeta);
263             Если (AllowedClass == nullptr || !InExpectedClass->IsChildOf(AllowedClass))
265               Возвращает false
268           Иначе
268             Если (!InExpectedClass->IsChildOf(ObjectProperty->PropertyClass))
270               Возвращает false
276     Если (bValidNative)
279       Если (ParamIndex == 1 && !It->HasAnyPropertyFlags(CPF_ReturnParm))
281         Возвращает false
284     Иначе
287       Объявляет — FObjectProperty* ObjectProperty = CastField<FObjectProperty>(*It);
288       Если (ParamIndex == 1 && ObjectProperty == nullptr)
290         Возвращает false
294       Если (ParamIndex == 2 && !It->HasAnyPropertyFlags(CPF_ReturnParm))
296         Возвращает false
300     Записывает в OutReturnProperty значение *It
303 Иначе
306   Записывает в OutReturnProperty значение InFunction->GetReturnProperty()
307   Если (OutReturnProperty == nullptr || InFunction->NumParms != 1 || !InFunction->HasAnyFunctionFlags(FUNC_BlueprintCallable))
309     Возвращает false
313 Возвращает true
```

<a id="sym-336765"></a>

## UE::UAF::FParamUtils::CanUseFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamUtils.cpp, строка 316 · function

```
bool UE::UAF::FParamUtils::CanUseFunction(const UFunction * InFunction,const UClass * InExpectedClass)
```

AST · строки 316–320

```
318 Объявляет — FProperty* ReturnProperty = nullptr;
319 Возвращает CanUseFunctionInternal(InFunction, InExpectedClass, ReturnProperty)
```

<a id="sym-336766"></a>

## UE::UAF::FParamUtils::CanUseFunction

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamUtils.cpp, строка 322 · function

```
bool UE::UAF::FParamUtils::CanUseFunction(const UFunction * InFunction,const UClass * InExpectedClass,FAnimNextParamType & OutType)
```

AST · строки 322–338

```
324 Объявляет — FProperty* ReturnProperty = nullptr;
325 Если (!CanUseFunctionInternal(InFunction, InExpectedClass, ReturnProperty))
327   Возвращает false
330 Вызывает check(ReturnProperty)
331 Записывает в OutType значение FAnimNextParamType::FromProperty(ReturnProperty)
332 Если (!OutType.IsValid())
334   Возвращает false
337 Возвращает true
```

<a id="sym-336767"></a>

## UE::UAF::FParamUtils::CanUseProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamUtils.cpp, строка 340 · function

```
bool UE::UAF::FParamUtils::CanUseProperty(const FProperty * InProperty)
```

AST · строки 340–347

```
342 Если (!InProperty->HasAnyPropertyFlags(CPF_Edit | CPF_EditConst | CPF_BlueprintVisible) || InProperty->HasAnyPropertyFlags(CPF_Deprecated | CPF_EditorOnly))
344   Возвращает false
346 Возвращает true
```

<a id="sym-336768"></a>

## UE::UAF::FParamUtils::CanUseProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamUtils.cpp, строка 349 · function

```
bool UE::UAF::FParamUtils::CanUseProperty(const FProperty * InProperty,FAnimNextParamType & OutType)
```

AST · строки 349–363

```
351 Если (!CanUseProperty(InProperty))
353   Возвращает false
356 Записывает в OutType значение FAnimNextParamType::FromProperty(InProperty)
357 Если (!OutType.IsValid())
359   Возвращает false
362 Возвращает true
```

<a id="sym-336769"></a>

## UE::UAF::FParamUtils::LocatorToName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/ParamUtils.cpp, строка 365 · function

```
FName UE::UAF::FParamUtils::LocatorToName(const FUniversalObjectLocator & InLocator)
```

AST · строки 365–377

```
368 Если (InLocator.IsEmpty())
370   Возвращает NAME_None
373 Объявляет — TStringBuilder<1024> StringBuilder;
374 Вызывает InLocator.ToString(StringBuilder)
375 Вызывает ensure(StringBuilder.Len() < NAME_SIZE)
376 Возвращает FName(StringBuilder.ToView())
```

<a id="sym-336770"></a>

## FRigUnit_AnimNextParameterBeginExecution_Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigUnit_AnimNextParameterBeginExecution.cpp, строка 9 · function

```
FRigUnit_AnimNextParameterBeginExecution_Execute()
```

AST · строки 9–11

```
10 Пустое тело функции.
```

<a id="sym-336771"></a>

## FRigVMDispatch_GetLayerParameter::FRigVMDispatch_GetLayerParameter

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetLayerParameter.cpp, строка 13 · function

```
FRigVMDispatch_GetLayerParameter::FRigVMDispatch_GetLayerParameter()
```

AST · строки 13–16

```
15 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-336772"></a>

## FRigVMDispatch_GetLayerParameter::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetLayerParameter.cpp, строка 18 · function

```
FName FRigVMDispatch_GetLayerParameter::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 18–29

```
20 Объявляет — static const FName ArgumentNames[] = { ParameterName, ValueName, ParameterIdName, TypeHandleName };
27 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
28 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-336773"></a>

## FRigVMDispatch_GetLayerParameter::GetArgumentMetaData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetLayerParameter.cpp, строка 32 · function

```
FString FRigVMDispatch_GetLayerParameter::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

AST · строки 32–45

```
34 Если ((InArgumentName == TypeHandleName || InArgumentName == ParameterIdName) && InMetaDataKey == FRigVMStruct::SingletonMetaName)
37   Возвращает TEXT("True")
39 Иначе
39   Если (InArgumentName == ParameterName && InMetaDataKey == FRigVMStruct::CustomWidgetMetaName)
41     Возвращает TEXT("ParamName")
44 Возвращает Super::GetArgumentMetaData(InArgumentName, InMetaDataKey)
```

<a id="sym-336774"></a>

## FRigVMDispatch_GetLayerParameter::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetLayerParameter.cpp, строка 48 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_GetLayerParameter::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 48–65

```
50 Если (CachedArgumentInfos.IsEmpty())
52   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ValueCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
58   Вызывает CachedArgumentInfos.Emplace(ParameterName, ERigVMPinDirection::Input, RigVMTypeUtils::TypeIndex::FName)
59   Вызывает CachedArgumentInfos.Emplace(ValueName, ERigVMPinDirection::Output, ValueCategories)
60   Вызывает CachedArgumentInfos.Emplace(ParameterIdName, ERigVMPinDirection::Hidden, RigVMTypeUtils::TypeIndex::UInt32)
61   Вызывает CachedArgumentInfos.Emplace(TypeHandleName, ERigVMPinDirection::Hidden, RigVMTypeUtils::TypeIndex::UInt32)
64 Возвращает CachedArgumentInfos
```

<a id="sym-336775"></a>

## FRigVMDispatch_GetLayerParameter::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetLayerParameter.cpp, строка 67 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_GetLayerParameter::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 67–75

```
69 Объявляет — FRigVMTemplateTypeMap Types;
70 Вызывает Types.Add(ParameterName, RigVMTypeUtils::TypeIndex::FName)
71 Вызывает Types.Add(ValueName, InTypeIndex)
72 Вызывает Types.Add(ParameterIdName, RigVMTypeUtils::TypeIndex::UInt32)
73 Вызывает Types.Add(TypeHandleName, RigVMTypeUtils::TypeIndex::UInt32)
74 Возвращает Types
```

<a id="sym-336776"></a>

## FRigVMDispatch_GetLayerParameter::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetLayerParameter.cpp, строка 77 · function

```
void FRigVMDispatch_GetLayerParameter::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 77–80

```
78 Пустое тело функции.
```

<a id="sym-336777"></a>

## FRigVMDispatch_GetParameter::FRigVMDispatch_GetParameter

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetParameter.cpp, строка 13 · function

```
FRigVMDispatch_GetParameter::FRigVMDispatch_GetParameter()
```

AST · строки 13–16

```
15 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-336778"></a>

## FRigVMDispatch_GetParameter::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetParameter.cpp, строка 18 · function

```
FName FRigVMDispatch_GetParameter::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 18–29

```
20 Объявляет — static const FName ArgumentNames[] = { ParameterName, ValueName, ParameterIdName, TypeHandleName };
27 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
28 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-336779"></a>

## FRigVMDispatch_GetParameter::GetArgumentMetaData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetParameter.cpp, строка 32 · function

```
FString FRigVMDispatch_GetParameter::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

AST · строки 32–45

```
34 Если ((InArgumentName == TypeHandleName || InArgumentName == ParameterIdName) && InMetaDataKey == FRigVMStruct::SingletonMetaName)
37   Возвращает TEXT("True")
39 Иначе
39   Если (InArgumentName == ParameterName && InMetaDataKey == FRigVMStruct::CustomWidgetMetaName)
41     Возвращает TEXT("ParamName")
44 Возвращает Super::GetArgumentMetaData(InArgumentName, InMetaDataKey)
```

<a id="sym-336780"></a>

## FRigVMDispatch_GetParameter::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetParameter.cpp, строка 48 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_GetParameter::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 48–65

```
50 Если (CachedArgumentInfos.IsEmpty())
52   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ValueCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
58   Вызывает CachedArgumentInfos.Emplace(ParameterName, ERigVMPinDirection::Input, RigVMTypeUtils::TypeIndex::FName)
59   Вызывает CachedArgumentInfos.Emplace(ValueName, ERigVMPinDirection::Output, ValueCategories)
60   Вызывает CachedArgumentInfos.Emplace(ParameterIdName, ERigVMPinDirection::Hidden, RigVMTypeUtils::TypeIndex::UInt32)
61   Вызывает CachedArgumentInfos.Emplace(TypeHandleName, ERigVMPinDirection::Hidden, RigVMTypeUtils::TypeIndex::UInt32)
64 Возвращает CachedArgumentInfos
```

<a id="sym-336781"></a>

## FRigVMDispatch_GetParameter::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetParameter.cpp, строка 67 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_GetParameter::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 67–75

```
69 Объявляет — FRigVMTemplateTypeMap Types;
70 Вызывает Types.Add(ParameterName, InTypeIndex)
71 Вызывает Types.Add(ValueName, InTypeIndex)
72 Вызывает Types.Add(ValueName, RigVMTypeUtils::TypeIndex::UInt32)
73 Вызывает Types.Add(ValueName, RigVMTypeUtils::TypeIndex::UInt32)
74 Возвращает Types
```

<a id="sym-336782"></a>

## FRigVMDispatch_GetParameter::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetParameter.cpp, строка 77 · function

```
void FRigVMDispatch_GetParameter::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 77–80

```
78 Пустое тело функции.
```

<a id="sym-336783"></a>

## FRigVMDispatch_GetScopedParameter::FRigVMDispatch_GetScopedParameter

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetScopedParameter.cpp, строка 13 · function

```
FRigVMDispatch_GetScopedParameter::FRigVMDispatch_GetScopedParameter()
```

AST · строки 13–16

```
15 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-336784"></a>

## FRigVMDispatch_GetScopedParameter::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetScopedParameter.cpp, строка 18 · function

```
FName FRigVMDispatch_GetScopedParameter::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 18–29

```
20 Объявляет — static const FName ArgumentNames[] = { ParameterName, ValueName, ParameterIdName, TypeHandleName, };
27 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
28 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-336785"></a>

## FRigVMDispatch_GetScopedParameter::GetArgumentMetaData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetScopedParameter.cpp, строка 32 · function

```
FString FRigVMDispatch_GetScopedParameter::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

AST · строки 32–44

```
34 Если ((InArgumentName == TypeHandleName || InArgumentName == ParameterIdName) && InMetaDataKey == FRigVMStruct::SingletonMetaName)
37   Возвращает TEXT("True")
39 Иначе
39   Если (InArgumentName == ParameterName && InMetaDataKey == FRigVMStruct::HideSubPinsMetaName)
41     Возвращает TEXT("True")
43 Возвращает Super::GetArgumentMetaData(InArgumentName, InMetaDataKey)
```

<a id="sym-336786"></a>

## FRigVMDispatch_GetScopedParameter::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetScopedParameter.cpp, строка 47 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_GetScopedParameter::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 47–64

```
49 Если (CachedArgumentInfos.IsEmpty())
51   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ValueCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
57   Вызывает CachedArgumentInfos.Emplace(ParameterName, ERigVMPinDirection::Input, RigVMTypeUtils::TypeIndex::FString)
58   Вызывает CachedArgumentInfos.Emplace(ValueName, ERigVMPinDirection::Output, ValueCategories)
59   Вызывает CachedArgumentInfos.Emplace(ParameterIdName, ERigVMPinDirection::Hidden, RigVMTypeUtils::TypeIndex::UInt32)
60   Вызывает CachedArgumentInfos.Emplace(TypeHandleName, ERigVMPinDirection::Hidden, RigVMTypeUtils::TypeIndex::UInt32)
63 Возвращает CachedArgumentInfos
```

<a id="sym-336787"></a>

## FRigVMDispatch_GetScopedParameter::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetScopedParameter.cpp, строка 66 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_GetScopedParameter::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 66–74

```
68 Объявляет — FRigVMTemplateTypeMap Types;
69 Вызывает Types.Add(ParameterName, RigVMTypeUtils::TypeIndex::FString)
70 Вызывает Types.Add(ValueName, InTypeIndex)
71 Вызывает Types.Add(ParameterIdName, RigVMTypeUtils::TypeIndex::UInt32)
72 Вызывает Types.Add(TypeHandleName, RigVMTypeUtils::TypeIndex::UInt32)
73 Возвращает Types
```

<a id="sym-336788"></a>

## FRigVMDispatch_GetScopedParameter::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_GetScopedParameter.cpp, строка 76 · function

```
void FRigVMDispatch_GetScopedParameter::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 76–79

```
77 Пустое тело функции.
```

<a id="sym-336789"></a>

## FRigVMDispatch_SetLayerParameter::FRigVMDispatch_SetLayerParameter

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_SetLayerParameter.cpp, строка 15 · function

```
FRigVMDispatch_SetLayerParameter::FRigVMDispatch_SetLayerParameter()
```

AST · строки 15–18

```
17 Записывает в FactoryScriptStruct значение StaticStruct()
```

<a id="sym-336790"></a>

## FRigVMDispatch_SetLayerParameter::GetArgumentNameForOperandIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_SetLayerParameter.cpp, строка 20 · function

```
FName FRigVMDispatch_SetLayerParameter::GetArgumentNameForOperandIndex(int32 InOperandIndex,int32 InTotalOperands,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 20–31

```
22 Объявляет — static const FName ArgumentNames[] = { ParameterName, ValueName, ParameterIdName, TypeHandleName };
29 Вызывает check(InTotalOperands == UE_ARRAY_COUNT(ArgumentNames))
30 Возвращает ArgumentNames[InOperandIndex]
```

<a id="sym-336791"></a>

## FRigVMDispatch_SetLayerParameter::GetArgumentMetaData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_SetLayerParameter.cpp, строка 34 · function

```
FString FRigVMDispatch_SetLayerParameter::GetArgumentMetaData(const FName & InArgumentName,const FName & InMetaDataKey) const
```

AST · строки 34–47

```
36 Если ((InArgumentName == TypeHandleName || InArgumentName == ParameterIdName) && InMetaDataKey == FRigVMStruct::SingletonMetaName)
39   Возвращает TEXT("True")
41 Иначе
41   Если (InArgumentName == ParameterName && InMetaDataKey == FRigVMStruct::CustomWidgetMetaName)
43     Возвращает TEXT("ParamName")
46 Возвращает Super::GetArgumentMetaData(InArgumentName, InMetaDataKey)
```

<a id="sym-336792"></a>

## FRigVMDispatch_SetLayerParameter::GetArgumentInfos

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_SetLayerParameter.cpp, строка 50 · function

```
const TArray<FRigVMTemplateArgumentInfo> & FRigVMDispatch_SetLayerParameter::GetArgumentInfos(FRigVMRegistryHandle & InRegistry) const
```

Границы Ctags · строки 50–67

```
52 Если (CachedArgumentInfos.IsEmpty())
54   Объявляет — static const TArray<FRigVMTemplateArgument::ETypeCategory> ValueCategories = { FRigVMTemplateArgument::ETypeCategory_SingleAnyValue, FRigVMTemplateArgument::ETypeCategory_ArrayAnyValue };
60   Вызывает CachedArgumentInfos.Emplace(ParameterName, ERigVMPinDirection::Input, RigVMTypeUtils::TypeIndex::FName)
61   Вызывает CachedArgumentInfos.Emplace(ValueName, ERigVMPinDirection::Input, ValueCategories)
62   Вызывает CachedArgumentInfos.Emplace(ParameterIdName, ERigVMPinDirection::Hidden, RigVMTypeUtils::TypeIndex::UInt32)
63   Вызывает CachedArgumentInfos.Emplace(TypeHandleName, ERigVMPinDirection::Hidden, RigVMTypeUtils::TypeIndex::UInt32)
66 Возвращает CachedArgumentInfos
```

<a id="sym-336793"></a>

## FRigVMDispatch_SetLayerParameter::GetExecuteArguments_Impl

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_SetLayerParameter.cpp, строка 69 · function

```
TArray<FRigVMExecuteArgument> & FRigVMDispatch_SetLayerParameter::GetExecuteArguments_Impl(const FRigVMDispatchContext & InContext) const
```

Границы Ctags · строки 69–73

```
71 Объявляет — static TArray<FRigVMExecuteArgument> Arguments = { { ExecuteContextName, ERigVMPinDirection::IO } };
72 Возвращает Arguments
```

<a id="sym-336794"></a>

## FRigVMDispatch_SetLayerParameter::OnNewArgumentType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_SetLayerParameter.cpp, строка 75 · function

```
FRigVMTemplateTypeMap FRigVMDispatch_SetLayerParameter::OnNewArgumentType(const FName & InArgumentName,TRigVMTypeIndex InTypeIndex,FRigVMRegistryHandle & InRegistry) const
```

AST · строки 75–83

```
77 Объявляет — FRigVMTemplateTypeMap Types;
78 Вызывает Types.Add(ParameterName, RigVMTypeUtils::TypeIndex::FName)
79 Вызывает Types.Add(ValueName, InTypeIndex)
80 Вызывает Types.Add(ParameterIdName, RigVMTypeUtils::TypeIndex::UInt32)
81 Вызывает Types.Add(TypeHandleName, RigVMTypeUtils::TypeIndex::UInt32)
82 Возвращает Types
```

<a id="sym-336795"></a>

## FRigVMDispatch_SetLayerParameter::Execute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Param/RigVMDispatch_SetLayerParameter.cpp, строка 85 · function

```
void FRigVMDispatch_SetLayerParameter::Execute(FRigVMExtendedExecuteContext & InContext,FRigVMMemoryHandleArray Handles,FRigVMPredicateBranchArray RigVMBranches)
```

AST · строки 85–88

```
86 Пустое тело функции.
```

<a id="sym-336796"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RemapPoseData.cpp, строка 10 · prototype

```
DEFINE_STAT(STAT_AnimNext_RemapPose_Mesh2Mesh)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336797"></a>

## FRemapPoseData::ShouldReinit

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RemapPoseData.cpp, строка 12 · function

```
bool FRemapPoseData::ShouldReinit(const UE::UAF::FReferencePose & InSourceRefPose,const UE::UAF::FReferencePose & InTargetRefPose) const
```

AST · строки 12–34

```
15 Если (&InSourceRefPose != SourceRefPose || &InTargetRefPose != TargetRefPose)
18   Возвращает true
21 Если (InSourceRefPose.SkeletalMesh != SourceRefPose->SkeletalMesh)
24   Возвращает true
27 Если (InTargetRefPose.SkeletalMesh != TargetRefPose->SkeletalMesh)
30   Возвращает true
33 Возвращает false
```

<a id="sym-336798"></a>

## FRemapPoseData::Reinit

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RemapPoseData.cpp, строка 36 · function

```
void FRemapPoseData::Reinit(const UE::UAF::FReferencePose & InSourceRefPose,const UE::UAF::FReferencePose & InTargetRefPose)
```

AST · строки 36–106

```
39 Записывает в SourceRefPose значение &InSourceRefPose
40 Записывает в TargetRefPose значение &InTargetRefPose
42 Объявляет — const USkeletalMesh* SourceSkeletalMesh = InSourceRefPose.SkeletalMesh.Get();
43 Объявляет — const USkeleton* SourceSkeleton = SourceSkeletalMesh->GetSkeleton();
44 Объявляет — const FReferenceSkeleton& SourceRefSkeleton = SourceSkeleton->GetReferenceSkeleton();
45 Объявляет — const int32 SourceNumLODLevels = SourceSkeletalMesh->GetLODNum();
47 Объявляет — const USkeletalMesh* TargetSkeletalMesh = InTargetRefPose.SkeletalMesh.Get();
48 Объявляет — const FReferenceSkeleton& TargetRefSkeleton = TargetSkeletalMesh->GetRefSkeleton();
49 Объявляет — const int32 TargetNumLODLevels = TargetSkeletalMesh->GetLODNum();
52 Вызывает SourceToTargetBoneIndexMapPerLOD.Empty()
53 Вызывает SourceToTargetBoneIndexMapPerLOD.AddDefaulted(SourceNumLODLevels)
55 Цикл — for (int32 SourceLODLevel = 0; SourceLODLevel < SourceNumLODLevels; ++SourceLODLevel)
57   Объявляет — const TArrayView<const FBoneIndexType> SourceSkeletonIndexToPoseIndex = InSourceRefPose.GetSkeletonBoneIndexToLODBoneIndexMap();
58   Объявляет — const int32 SourceNumBonesInLOD = SourceRefPose->GetNumBonesForLOD(SourceLODLevel);
61   Вызывает SourceToTargetBoneIndexMapPerLOD[SourceLODLevel].AddDefaulted(TargetNumLODLevels)
63   Цикл — for (int32 TargetLODLevel = 0; TargetLODLevel < TargetNumLODLevels; ++TargetLODLevel)
65     Объявляет — const TArrayView<const FBoneIndexType> TargetPoseToMeshBoneIndexMap = InTargetRefPose.GetLODBoneIndexToMeshBoneIndexMap(TargetLODLevel);
66     Объявляет — FBoneRemapping& SourceToTargetBoneIndexMap = SourceToTargetBoneIndexMapPerLOD[SourceLODLevel][TargetLODLevel];
70     Цикл — for (FBoneIndexType BoneIndex = 0; BoneIndex < TargetPoseToMeshBoneIndexMap.Num(); ++BoneIndex)
72       Объявляет — const FName BoneName = TargetRefSkeleton.GetBoneName(TargetPoseToMeshBoneIndexMap[BoneIndex]);
73       Объявляет — const int32 SourceSkeletonBoneIndex = SourceRefSkeleton.FindBoneIndex(BoneName);
76       Если (SourceSkeletonBoneIndex != INDEX_NONE)
78         Объявляет — const FBoneIndexType RemappedIndex = SourceSkeletonIndexToPoseIndex[SourceSkeletonBoneIndex];
82         Если (RemappedIndex != INDEX_NONE && RemappedIndex < SourceNumBonesInLOD)
84           Объявляет — FRemappedBone RemappedBone;
85           Записывает в RemappedBone.SourceBoneIndex значение RemappedIndex
86           Записывает в RemappedBone.TargetBoneIndex значение BoneIndex
88           Вызывает SourceToTargetBoneIndexMap.BoneIndexMap.Add(RemappedBone)
93     Цикл — for (int32 MappingElementIndex = 0; MappingElementIndex < SourceToTargetBoneIndexMap.BoneIndexMap.Num(); ++MappingElementIndex)
95       Объявляет — const int32 SourceBoneIndex = SourceToTargetBoneIndexMap.BoneIndexMap[MappingElementIndex].SourceBoneIndex;
96       Объявляет — const int32 TargetBoneIndex = SourceToTargetBoneIndexMap.BoneIndexMap[MappingElementIndex].TargetBoneIndex;
98       Если (TargetBoneIndex == UE::UAF::FReferencePose::RootBoneIndex)
100         Записывает в SourceToTargetBoneIndexMap.TargetRootToSourceBoneIndex значение SourceBoneIndex
101         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-336799"></a>

## FRemapPoseData::RecursiveCalcModelspaceTransform

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RemapPoseData.cpp, строка 108 · function

```
FTransform FRemapPoseData::RecursiveCalcModelspaceTransform(const UE::UAF::FLODPose & Pose,FBoneIndexType BoneIndex) const
```

AST · строки 108–126

```
110 Если (BoneIndex == (uint16)INDEX_NONE)
112   Возвращает FTransform::Identity
115 Объявляет — const FTransform LocalTransform = Pose.LocalTransformsView[BoneIndex];
117 Объявляет — const TArrayView<const FBoneIndexType> BoneToParentBoneIndexMap = Pose.GetLODBoneIndexToParentLODBoneIndexMap();
118 Объявляет — FBoneIndexType ParentBoneIndex = BoneToParentBoneIndexMap[BoneIndex];
119 Если (ParentBoneIndex == (uint16)INDEX_NONE)
121   Возвращает LocalTransform
124 Объявляет — const FTransform ParentModelTransform = RecursiveCalcModelspaceTransform(Pose, ParentBoneIndex);
125 Возвращает LocalTransform * ParentModelTransform
```

<a id="sym-336800"></a>

## FRemapPoseData::RemapPose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RemapPoseData.cpp, строка 128 · function

```
void FRemapPoseData::RemapPose(const UE::UAF::FLODPoseHeap & SourcePose,UE::UAF::FLODPoseHeap & OutTargetPose) const
```

AST · строки 128–138

```
130 Объявляет — const int32 TargetLODLevel = TargetRefPose->GetSourceLODLevel();
131 Объявляет — const bool bIsAdditive = SourcePose.IsAdditive();
134 Вызывает OutTargetPose.PrepareForLOD(*TargetRefPose, TargetLODLevel, /*bSetRefPose=*/true, bIsAdditive)
135 Записывает в OutTargetPose.Flags значение SourcePose.Flags
137 Вызывает RemapBones(SourcePose, OutTargetPose)
```

<a id="sym-336801"></a>

## FRemapPoseData::RemapBones

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RemapPoseData.cpp, строка 140 · function

```
void FRemapPoseData::RemapBones(const UE::UAF::FLODPose & SourcePose,UE::UAF::FLODPose & OutTargetPose) const
```

AST с фрагментами · строки 140–204

```
142 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_RemapPose_Mesh2Mesh)
144 Объявляет — const int32 SourceLODLevel = SourcePose.LODLevel;
145 Объявляет — const int32 TargetLODLevel = OutTargetPose.LODLevel;
147 Объявляет — const TArray<FRemappedBone>& SourceToTargetBoneIndexMap = SourceToTargetBoneIndexMapPerLOD[SourceLODLevel][TargetLODLevel].BoneIndexMap;
148 Объявляет — const int32 NumToRemap = SourceToTargetBoneIndexMap.Num();
150 Ветка препроцессора — #if DEFAULT_SOA && DEFAULT_SOA_VIEW
151   Объявляет — const double* RESTRICT SrcRotationPtr = reinterpret_cast<const double*>(SourcePose.LocalTransformsView.Rotations.GetData());
152   Объявляет — double* RESTRICT DstRotationPtr = reinterpret_cast<double*>(OutTargetPose.LocalTransformsView.Rotations.GetData());
156   Объявляет — const double* RESTRICT SrcTranslationPtr = reinterpret_cast<const double*>(SourcePose.LocalTransformsView.Translations.GetData());
157   Объявляет — double* RESTRICT DstTranslationPtr = reinterpret_cast<double*>(OutTargetPose.LocalTransformsView.Translations.GetData());
159   Объявляет — const int64 SrcScaleOffset = reinterpret_cast<const double*>(SourcePose.LocalTransformsView.Scales3D.GetData()) - SrcTranslationPtr;
160   Объявляет — const int64 DstScaleOffset = reinterpret_cast<double*>(OutTargetPose.LocalTransformsView.Scales3D.GetData()) - DstTranslationPtr;
162   Объявляет — const FRemappedBone* RESTRICT RemappedBonePtr = SourceToTargetBoneIndexMap.GetData();
163   Объявляет — const FRemappedBone* RESTRICT RemappedBoneEndPtr = RemappedBonePtr + NumToRemap;
165   Цикл с условием — while (RemappedBonePtr < RemappedBoneEndPtr)
167     Объявляет — const int32 SourceBoneIndex = RemappedBonePtr->SourceBoneIndex;
168     Объявляет — const int32 TargetBoneIndex = RemappedBonePtr->TargetBoneIndex;
170     Вызывает SourcePose.LocalTransformsView.Rotations.RangeCheck(SourceBoneIndex)
171     Вызывает OutTargetPose.LocalTransformsView.Rotations.RangeCheck(TargetBoneIndex)
173     Объявляет — VectorRegister4Double Rotation = VectorLoadAligned(SrcRotationPtr + SourceBoneIndex * 4);
174     Объявляет — VectorRegister4Double Translation = VectorLoad(SrcTranslationPtr + SourceBoneIndex * 3);
175     Объявляет — VectorRegister4Double Scale = VectorLoad(SrcTranslationPtr + SourceBoneIndex * 3 + SrcScaleOffset);
177     Вызывает VectorStoreAligned(Rotation, DstRotationPtr + TargetBoneIndex * 4)
178     Вызывает VectorStoreFloat3(Translation, DstTranslationPtr + TargetBoneIndex * 3)
179     Вызывает VectorStoreFloat3(Scale, DstTranslationPtr + TargetBoneIndex * 3 + DstScaleOffset)
181     Операция — RemappedBonePtr++
183   Ветка препроцессора — #else
184     Цикл — for (int32 MappingElementIndex = 0; MappingElementIndex < NumToRemap; ++MappingElementIndex)
186       Объявляет — const int32 SourceBoneIndex = SourceToTargetBoneIndexMap[MappingElementIndex].SourceBoneIndex;
187       Объявляет — const int32 TargetBoneIndex = SourceToTargetBoneIndexMap[MappingElementIndex].TargetBoneIndex;
189       Записывает в OutTargetPose.LocalTransformsView[TargetBoneIndex] значение SourcePose.LocalTransformsView[SourceBoneIndex]
197 Объявляет — const int32 RootBoneOnSourceMapped = SourceToTargetBoneIndexMapPerLOD[SourceLODLevel][TargetLODLevel].TargetRootToSourceBoneIndex;
198 Если (RootBoneOnSourceMapped != INDEX_NONE)
201   Объявляет — const FTransform RootModelTransform = RecursiveCalcModelspaceTransform(SourcePose, RootBoneOnSourceMapped);
202   Записывает в OutTargetPose.LocalTransformsView[UE::UAF::FReferencePose::RootBoneIndex] значение RootModelTransform
```

<a id="sym-336802"></a>

## FRemapPoseData::RemapAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RemapPoseData.cpp, строка 207 · function

```
void FRemapPoseData::RemapAttributes(const UE::UAF::FLODPose & SourceLODPose,const UE::Anim::FHeapAttributeContainer & InAttributes,const UE::UAF::FLODPose & TargetLODPose,OutContainerType & OutAttributes) const
```

AST · строки 207–262

```
212 Объявляет — const USkeletalMesh* SourceSkeletalMesh = SourceRefPose->SkeletalMesh.Get();
213 Если (!SourceSkeletalMesh)
215   Вызывает ensureMsgf(false, TEXT("FRemapPoseData::RemapAttributes(): Source skeletal mesh is not valid anymore."))
216   Завершает вызов без значения
218 Объявляет — const FReferenceSkeleton& SourceRefSkeleton = SourceSkeletalMesh->GetRefSkeleton();
219 Объявляет — const TArrayView<const FBoneIndexType> SourceLODBoneIndexToSkeletonBoneIndexMap = SourceLODPose.GetLODBoneIndexToSkeletonBoneIndexMap();
221 Объявляет — const USkeletalMesh* TargetSkeletalMesh = TargetRefPose->SkeletalMesh.Get();
222 Если (!TargetSkeletalMesh)
224   Вызывает ensureMsgf(false, TEXT("FRemapPoseData::RemapAttributes(): Target skeletal mesh is not valid anymore."))
225   Завершает вызов без значения
227 Объявляет — const FReferenceSkeleton& TargetRefSkeleton = TargetSkeletalMesh->GetRefSkeleton();
228 Объявляет — const TArrayView<const FBoneIndexType> TargetSkeletonBoneToLODBoneIndexMap = TargetLODPose.GetSkeletonBoneIndexToLODBoneIndexMap();
230 Перебор — for (const TWeakObjectPtr<UScriptStruct> WeakScriptStruct : InAttributes.GetUniqueTypes())
232   Объявляет — const UScriptStruct* ScriptStruct = WeakScriptStruct.Get();
233   Объявляет — const int32 TypeIndex = InAttributes.FindTypeIndex(ScriptStruct);
234   Если (TypeIndex != INDEX_NONE)
236     Объявляет — const TArray<UE::Anim::TWrappedAttribute<FDefaultAllocator>, FDefaultAllocator>& SourceValues = InAttributes.GetValues(TypeIndex);
237     Объявляет — const TArray<UE::Anim::FAttributeId, FDefaultAllocator>& AttributeIds = InAttributes.GetKeys(TypeIndex);
240     Цикл — for (int32 EntryIndex = 0; EntryIndex < AttributeIds.Num(); ++EntryIndex)
242       Объявляет — const UE::Anim::FAttributeId& AttributeId = AttributeIds[EntryIndex];
245       Объявляет — const int32 SourceLODBoneIndex = AttributeId.GetIndex();
246       Объявляет — const int32 SourceSkeletonBoneIndex = SourceLODBoneIndexToSkeletonBoneIndexMap[SourceLODBoneIndex];
247       Объявляет — const FName BoneName = SourceRefSkeleton.GetBoneName(SourceSkeletonBoneIndex);
250       Объявляет — const int32 TargetSkeletonBoneIndex = TargetRefSkeleton.FindBoneIndex(BoneName);
251       Если (TargetSkeletonBoneIndex != INDEX_NONE)
253         Объявляет — const int32 TargetLODBoneIndex = TargetSkeletonBoneToLODBoneIndexMap[TargetSkeletonBoneIndex];
255         Объявляет — const UE::Anim::FAttributeId NewInfo(AttributeId.GetName(), TargetLODBoneIndex, AttributeId.GetNamespace());
256         Объявляет — uint8* NewAttribute = OutAttributes.FindOrAdd(ScriptStruct, NewInfo);
257         Вызывает ScriptStruct->CopyScriptStruct(NewAttribute, SourceValues[EntryIndex].GetPtr<void>())
```

<a id="sym-336803"></a>

## UE::UAF::FRemapPoseDataPool::Get

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RemapPoseDataPool.cpp, строка 9 · function

```
FRemapPoseDataPool & UE::UAF::FRemapPoseDataPool::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FRemapPoseDataPool Instance;
12 Возвращает Instance
```

<a id="sym-336804"></a>

## UE::UAF::FRemapPoseDataPool::GetRemapData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RemapPoseDataPool.cpp, строка 15 · function

```
const FRemapPoseData & UE::UAF::FRemapPoseDataPool::GetRemapData(const FReferencePose & InSourceRefPose,const FReferencePose & InTargetRefPose)
```

Границы Ctags · строки 15–51

```
17 Объявляет — const FRefPosePair Key{ &InSourceRefPose, &InTargetRefPose };
21 Объявляет — FRWScopeLock ReadLock(PoolLock, SLT_ReadOnly);
22 Если (TUniquePtr<FRemapPoseData>* Found = Pool.Find(Key))
24   Объявляет — FRemapPoseData& Entry = **Found;
25   Если (!Entry.ShouldReinit(InSourceRefPose, InTargetRefPose))
27     Возвращает Entry
37 Объявляет — FRWScopeLock WriteLock(PoolLock, SLT_Write);
38 Объявляет — TUniquePtr<FRemapPoseData>& Entry = Pool.FindOrAdd(Key);
39 Если (!Entry)
41   Записывает в Entry значение MakeUnique<FRemapPoseData>()
44 Если (Entry->ShouldReinit(InSourceRefPose, InTargetRefPose))
46   Вызывает Entry->Reinit(InSourceRefPose, InTargetRefPose)
49 Возвращает *Entry
```

<a id="sym-336805"></a>

## UE::UAF::FRemapPoseDataPool::GarbageCollect

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RemapPoseDataPool.cpp, строка 53 · function

```
void UE::UAF::FRemapPoseDataPool::GarbageCollect()
```

AST · строки 53–64

```
55 Объявляет — FRWScopeLock WriteLock(PoolLock, SLT_Write);
56 Цикл — for (auto It = Pool.CreateIterator(); It; ++It)
58   Объявляет — const FRefPosePair& Key = It.Key();
59   Если (!Key.Source->SkeletalMesh.IsValid() || !Key.Target->SkeletalMesh.IsValid())
61     Вызывает It.RemoveCurrent()
```

<a id="sym-336806"></a>

## UE::UAF::FRetargetingTools::BuildRetargetingPairs

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RetargetingTools.cpp, строка 10 · function

```
void UE::UAF::FRetargetingTools::BuildRetargetingPairs(const UE::UAF::FLODPose & SourcePose,const UE::UAF::FLODPose & TargetPose,const FRemapPoseData & RemapPoseData,const USkeleton * SourceSkeleton,const USkeleton * TargetSkeleton,bool bUseSourceRetargetModes,bool bDisableRetargeting,BoneTrackArray & OutSkeletonPairs,BoneTrackArray & OutAnimScalePairs,BoneTrackArray & OutAnimRelativePairs,BoneTrackArray & OutOrientAndScalePairs)
```

AST · строки 10–100

```
23 Вызывает OutSkeletonPairs.Reset()
24 Вызывает OutAnimScalePairs.Reset()
25 Вызывает OutAnimRelativePairs.Reset()
26 Вызывает OutOrientAndScalePairs.Reset()
28 Объявляет — const int32 SourceLODLevel = SourcePose.LODLevel;
29 Объявляет — const int32 TargetLODLevel = TargetPose.LODLevel;
31 Объявляет — const TArrayView<const FBoneIndexType> SourcePoseToSkeletonBoneIndexMap = SourcePose.GetLODBoneIndexToSkeletonBoneIndexMap();
32 Объявляет — const TArrayView<const FBoneIndexType> TargetPoseToSkeletonBoneIndexMap = TargetPose.GetLODBoneIndexToSkeletonBoneIndexMap();
33 Объявляет — const TArray<FRemappedBone>& SourceToTargetPoseBoneIndexMap = RemapPoseData.SourceToTargetBoneIndexMapPerLOD[SourceLODLevel][TargetLODLevel].BoneIndexMap;
36 Перебор — for (const FRemappedBone& RemappedBone : SourceToTargetPoseBoneIndexMap)
38   Объявляет — const int32 SourcePoseBoneIndex = RemappedBone.SourceBoneIndex;
39   Объявляет — const int32 TargetPoseBoneIndex = RemappedBone.TargetBoneIndex;
40   Если (!SourcePoseToSkeletonBoneIndexMap.IsValidIndex(SourcePoseBoneIndex) || !TargetPoseToSkeletonBoneIndexMap.IsValidIndex(TargetPoseBoneIndex))
42     Переходит к следующей итерации — continue;
45   Объявляет — const int32 SourceSkeletonBoneIndex = SourcePoseToSkeletonBoneIndexMap[SourcePoseBoneIndex];
46   Объявляет — const int32 TargetSkeletonBoneIndex = TargetPoseToSkeletonBoneIndexMap[TargetPoseBoneIndex];
47   Если (SourceSkeletonBoneIndex == INDEX_NONE || TargetSkeletonBoneIndex == INDEX_NONE)
49     Переходит к следующей итерации — continue;
52   Объявляет — const EBoneTranslationRetargetingMode::Type Mode = FAnimationRuntime::GetBoneTranslationRetargetingMode( bUseSourceRetargetModes, SourceSkeletonBoneIndex, TargetSkeletonBoneIndex, SourceSkeleton, TargetSkeleton, bDisableRetargeting);
60   Выбор ветви — switch (Mode)
62     Ветка EBoneTranslationRetargetingMode::Skeleton
65       Вызывает OutSkeletonPairs.Add(BoneTrackPair(TargetPoseBoneIndex, SourceSkeletonBoneIndex))
66       Выходит из ближайшего цикла или switch — break;
69     Ветка EBoneTranslationRetargetingMode::AnimationScaled
72       Вызывает OutAnimScalePairs.Add(BoneTrackPair(TargetPoseBoneIndex, SourceSkeletonBoneIndex))
73       Выходит из ближайшего цикла или switch — break;
76     Ветка EBoneTranslationRetargetingMode::AnimationRelative
78       Если (!SourcePose.IsAdditive())
80         Вызывает OutAnimRelativePairs.Add(BoneTrackPair(TargetPoseBoneIndex, SourceSkeletonBoneIndex))
82       Выходит из ближайшего цикла или switch — break;
85     Ветка EBoneTranslationRetargetingMode::OrientAndScale
87       Если (!SourcePose.IsAdditive())
89         Вызывает OutOrientAndScalePairs.Add(BoneTrackPair(TargetPoseBoneIndex, SourceSkeletonBoneIndex))
91       Выходит из ближайшего цикла или switch — break;
94     Ветка default
96       Выходит из ближайшего цикла или switch — break;
```

<a id="sym-336807"></a>

## UE::UAF::FRetargetingTools::ReferencePoseRetarget

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RetargetingTools.cpp, строка 102 · function

```
void UE::UAF::FRetargetingTools::ReferencePoseRetarget(const USkeleton * SourceSkeleton,const USkeleton * TargetSkeleton,const FSkeletonRemapping & SkeletonRemapping,bool bUseSourceRetargetModes,bool bDisableRetargeting,UE::UAF::FLODPose & OutPose)
```

AST · строки 102–141

```
110 Если (!SkeletonRemapping.RequiresReferencePoseRetarget())
112   Завершает вызов без значения
115 Объявляет — const TArrayView<const FBoneIndexType> PoseToSkeletonBoneIndexMap = OutPose.GetLODBoneIndexToSkeletonBoneIndexMap();
116 Объявляет — const int32 NumLODBones = PoseToSkeletonBoneIndexMap.Num();
118 Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumLODBones; ++LODBoneIndex)
120   Объявляет — const int32 TargetSkeletonBoneIndex = PoseToSkeletonBoneIndexMap[LODBoneIndex];
121   Если (TargetSkeletonBoneIndex == INDEX_NONE)
123     Переходит к следующей итерации — continue;
126   Вызывает OutPose.LocalTransformsView[LODBoneIndex].SetRotation( SkeletonRemapping.RetargetBoneRotationToTargetSkeleton( TargetSkeletonBoneIndex, OutPose.LocalTransformsView[LODBoneIndex].GetRotation()))
131   Вызывает TranslationRetargetReferencePoseBone<false>( SourceSkeleton, TargetSkeleton, SkeletonRemapping, bUseSourceRetargetModes, bDisableRetargeting, LODBoneIndex, TargetSkeletonBoneIndex, OutPose)
```

<a id="sym-336808"></a>

## UE::UAF::FRetargetingTools::RetargetBoneTransform

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RetargetingTools.cpp, строка 143 · function

```
void UE::UAF::FRetargetingTools::RetargetBoneTransform(const FReferencePose & ReferencePose,const USkeleton * SourceSkeleton,const USkeleton * TargetSkeleton,const FName & SourceName,const TArray<FTransform> & RetargetTransforms,FTransform & BoneTransform,const int32 SkeletonBoneIndex,const int32 LODBoneIndex,const bool bIsBakedAdditive,const bool bDisableRetargeting)
```

AST · строки 143–256

```
155 Вызывает check(!RetargetTransforms.IsEmpty())
156 Если (!SourceSkeleton)
158   Завершает вызов без значения
161 Объявляет — const FSkeletonRemapping& SkeletonRemapping = UE::Anim::FSkeletonRemappingRegistry::Get().GetRemapping(SourceSkeleton, TargetSkeleton);
162 Объявляет — const int32 TargetSkeletonBoneIndex = ReferencePose.GetSkeletonBoneIndexFromLODBoneIndex(LODBoneIndex);
163 Объявляет — const int32 SourceSkeletonBoneIndex = SkeletonRemapping.IsValid() ? SkeletonRemapping.GetSourceSkeletonBoneIndex(TargetSkeletonBoneIndex) : SkeletonBoneIndex;
165 Объявляет — const bool UseSourceRetargetModes = TargetSkeleton->GetUseRetargetModesFromCompatibleSkeleton();
166 Объявляет — const EBoneTranslationRetargetingMode::Type RetargetMode = UseSourceRetargetModes ? SourceSkeleton->GetBoneTranslationRetargetingMode(SourceSkeletonBoneIndex, bDisableRetargeting) : TargetSkeleton->GetBoneTranslationRetargetingMode(TargetSkeletonBoneIndex, bDisableRetargeting);
170 Выбор ветви — switch (RetargetMode)
172   Ветка EBoneTranslationRetargetingMode::AnimationScaled
175     Если (RetargetTransforms.IsValidIndex(SourceSkeletonBoneIndex))
177       Объявляет — const TArray<FTransform>& SkeletonRefPoseArray = RetargetTransforms;
178       Объявляет — const float SourceTranslationLength = SkeletonRefPoseArray[SourceSkeletonBoneIndex].GetTranslation().Size();
179       Если (SourceTranslationLength > UE_KINDA_SMALL_NUMBER)
181         Объявляет — const float TargetTranslationLength = ReferencePose.GetRefPoseTranslation(LODBoneIndex).Size();
182         Вызывает BoneTransform.ScaleTranslation(TargetTranslationLength / SourceTranslationLength)
185     Выходит из ближайшего цикла или switch — break;
188   Ветка EBoneTranslationRetargetingMode::Skeleton
190     Вызывает BoneTransform.SetTranslation(bIsBakedAdditive ? FVector::ZeroVector : ReferencePose.GetRefPoseTranslation(LODBoneIndex))
191     Выходит из ближайшего цикла или switch — break;
194   Ветка EBoneTranslationRetargetingMode::AnimationRelative
198     Если (!bIsBakedAdditive)
200       Объявляет — const TArray<FTransform>& AuthoredOnRefSkeleton = RetargetTransforms;
203       Если (AuthoredOnRefSkeleton.IsValidIndex(SourceSkeletonBoneIndex))
205         Объявляет — FTransform BaseTransform = AuthoredOnRefSkeleton[SourceSkeletonBoneIndex];
206         Вызывает RetargetBone_AnimRelative(LODBoneIndex, TargetSkeletonBoneIndex, ReferencePose, SkeletonRemapping, BaseTransform, BoneTransform)
214     Выходит из ближайшего цикла или switch — break;
217   Ветка EBoneTranslationRetargetingMode::OrientAndScale
219     Если (!bIsBakedAdditive)
221       Объявляет — const TArray<FTransform>& AuthoredOnRefSkeleton = RetargetTransforms;
222       Если (AuthoredOnRefSkeleton.IsValidIndex(SourceSkeletonBoneIndex) && TargetSkeleton && TargetSkeleton->GetReferenceSkeleton().IsValidIndex(TargetSkeletonBoneIndex))
224         Объявляет — const FVector SourceSkelTrans = AuthoredOnRefSkeleton[SourceSkeletonBoneIndex].GetTranslation();
225         Объявляет — const FVector TargetSkelTrans = TargetSkeleton->GetReferenceSkeleton().GetRefBonePose()[TargetSkeletonBoneIndex].GetTranslation();
228         Если (!SourceSkelTrans.Equals(TargetSkelTrans, BONE_TRANS_RT_ORIENT_AND_SCALE_PRECISION))
230           Объявляет — const float SourceSkelTransLength = SourceSkelTrans.Size();
231           Объявляет — const float TargetSkelTransLength = TargetSkelTrans.Size();
234           Если (!FMath::IsNearlyZero(SourceSkelTransLength * TargetSkelTransLength))
236             Объявляет — const FVector SourceSkelTransDir = SourceSkelTrans / SourceSkelTransLength;
237             Объявляет — const FVector TargetSkelTransDir = TargetSkelTrans / TargetSkelTransLength;
239             Объявляет — const FQuat DeltaRotation = FQuat::FindBetweenNormals(SourceSkelTransDir, TargetSkelTransDir);
240             Объявляет — const float Scale = TargetSkelTransLength / SourceSkelTransLength;
242             Объявляет — const FVector AnimatedTranslation = BoneTransform.GetTranslation();
244             Объявляет — const FVector NewTranslation = (AnimatedTranslation - SourceSkelTrans).IsNearlyZero(BONE_TRANS_RT_ORIENT_AND_SCALE_PRECISION) ? TargetSkelTrans : DeltaRotation.RotateVector(AnimatedTranslation) * Scale;
248             Вызывает BoneTransform.SetTranslation(NewTranslation)
253     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-336809"></a>

## UE::UAF::FRetargetingTools::RetargetBone_AnimRelative

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RetargetingTools.cpp, строка 258 · function

```
void UE::UAF::FRetargetingTools::RetargetBone_AnimRelative(const int32 TargetPoseBoneIndex,const int32 TargetSkeletonBoneIndex,const FReferencePose & TargetReferencePose,const FSkeletonRemapping & SourceToTargetRemapping,FTransform BaseTransform,FTransform & InOutBoneTransform)
```

AST · строки 258–282

```
266 Объявляет — const FTransform& RefPoseTransform = TargetReferencePose.GetRefPoseTransform(TargetPoseBoneIndex);
269 Если (SourceToTargetRemapping.RequiresReferencePoseRetarget())
271   Если (TargetSkeletonBoneIndex != INDEX_NONE)
273     Записывает в BaseTransform значение SourceToTargetRemapping.RetargetBoneTransformToTargetSkeleton(TargetSkeletonBoneIndex, BaseTransform)
278 Вызывает InOutBoneTransform.SetRotation(InOutBoneTransform.GetRotation() * BaseTransform.GetRotation().Inverse() * RefPoseTransform.GetRotation())
279 Вызывает InOutBoneTransform.SetTranslation(InOutBoneTransform.GetTranslation() + (RefPoseTransform.GetTranslation() - BaseTransform.GetTranslation()))
280 Вызывает InOutBoneTransform.SetScale3D(InOutBoneTransform.GetScale3D() * (RefPoseTransform.GetScale3D() * BaseTransform.GetSafeScaleReciprocal(BaseTransform.GetScale3D())))
281 Вызывает InOutBoneTransform.NormalizeRotation()
```

<a id="sym-336810"></a>

## UE::UAF::FRetargetingTools::RetargetPose

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RetargetingTools.cpp, строка 284 · function

```
void UE::UAF::FRetargetingTools::RetargetPose(const FReferencePose & TargetReferencePose,const FSkeletonRemapping & SourceToTargetRemapping,BoneTrackArray & SkeletonRetargetingPairs,BoneTrackArray & AnimScaleRetargetingPairs,BoneTrackArray & AnimRelativeRetargetingPairs,BoneTrackArray & OrientAndScaleRetargetingPairs,const TArray<FTransform> & SourceReferencePoseTransforms,FLODPose & OutPose)
```

AST · строки 284–408

```
295 Объявляет — int32 const NumBonesToScaleRetarget = AnimScaleRetargetingPairs.Num();
296 Если (NumBonesToScaleRetarget > 0)
298   Объявляет — TArray<FTransform> const& AuthoredOnRefSkeleton = SourceReferencePoseTransforms;
300   Перебор — for (const BoneTrackPair& BonePair : AnimScaleRetargetingPairs)
302     Объявляет — const int32 LODBoneIndex(BonePair.AtomIndex);
303     Объявляет — const int32 SourceSkeletonBoneIndex = BonePair.TrackIndex;
304     Если (!AuthoredOnRefSkeleton.IsValidIndex(SourceSkeletonBoneIndex))
306       Переходит к следующей итерации — continue;
310     Объявляет — float const SourceTranslationLength = AuthoredOnRefSkeleton[SourceSkeletonBoneIndex].GetTranslation().Size();
311     Если (SourceTranslationLength > UE_KINDA_SMALL_NUMBER)
313       Объявляет — float const TargetTranslationLength = TargetReferencePose.GetRefPoseTranslation(LODBoneIndex).Size();
314       Вызывает OutPose.LocalTransformsView[LODBoneIndex].ScaleTranslation(TargetTranslationLength / SourceTranslationLength)
320 Объявляет — int32 const NumBonesToRelativeRetarget = AnimRelativeRetargetingPairs.Num();
321 Если (NumBonesToRelativeRetarget > 0)
323   Объявляет — TArray<FTransform> const& AuthoredOnRefSkeleton = SourceReferencePoseTransforms;
325   Перебор — for (const BoneTrackPair& BonePair : AnimRelativeRetargetingPairs)
327     Объявляет — const int32 LODBoneIndex(BonePair.AtomIndex);
328     Объявляет — const int32 SourceSkeletonBoneIndex = BonePair.TrackIndex;
329     Если (!AuthoredOnRefSkeleton.IsValidIndex(SourceSkeletonBoneIndex))
331       Переходит к следующей итерации — continue;
334     Объявляет — const FTransform& BaseTransform = AuthoredOnRefSkeleton[SourceSkeletonBoneIndex];
335     Объявляет — FTransform RetargetTransform = OutPose.LocalTransformsView[LODBoneIndex];
336     Объявляет — const int32 TargetSkeletonBoneIndex = SourceToTargetRemapping.GetTargetSkeletonBoneIndex(SourceSkeletonBoneIndex);
338     Вызывает RetargetBone_AnimRelative(LODBoneIndex, TargetSkeletonBoneIndex, TargetReferencePose, SourceToTargetRemapping, BaseTransform, RetargetTransform)
345     Записывает в OutPose.LocalTransformsView[LODBoneIndex] значение RetargetTransform
349 Если (!SkeletonRetargetingPairs.IsEmpty())
351   Перебор — for (const BoneTrackPair& BonePair : SkeletonRetargetingPairs)
353     Объявляет — const int32 LODBoneIndex(BonePair.AtomIndex);
354     Объявляет — const int32 SourceSkeletonBoneIndex = BonePair.TrackIndex;
355     Вызывает OutPose.LocalTransformsView[LODBoneIndex].SetTranslation(OutPose.GetRefPose().GetRefPoseTransform(LODBoneIndex).GetTranslation())
360 Объявляет — const int32 NumBonesToOrientAndScaleRetarget = OrientAndScaleRetargetingPairs.Num();
361 Если (NumBonesToOrientAndScaleRetarget > 0)
363   Объявляет — const TArray<FTransform>& AuthoredOnRefSkeleton = SourceReferencePoseTransforms;
364   Объявляет — const bool bValidSkeletonRemapping = SourceToTargetRemapping.IsValid();
365   Объявляет — const TArray<FTransform>* TargetSkeletonRefPose = bValidSkeletonRemapping ? &SourceToTargetRemapping.GetTargetSkeleton()->GetReferenceSkeleton().GetRefBonePose() : nullptr;
367   Перебор — for (const BoneTrackPair& BonePair : OrientAndScaleRetargetingPairs)
369     Объявляет — const int32 LODBoneIndex(BonePair.AtomIndex);
370     Объявляет — const int32 SourceSkeletonBoneIndex = BonePair.TrackIndex;
371     Объявляет — const int32 TargetSkeletonBoneIndex = SourceToTargetRemapping.IsValid() ? SourceToTargetRemapping.GetTargetSkeletonBoneIndex(SourceSkeletonBoneIndex) : SourceSkeletonBoneIndex;
373     Объявляет — const bool bValidTargetSkeletonIndex = bValidSkeletonRemapping ? TargetSkeletonRefPose->IsValidIndex(TargetSkeletonBoneIndex) : (LODBoneIndex <TargetReferencePose.GetNumBonesForLOD(0) && LODBoneIndex >= 0);
374     Если (AuthoredOnRefSkeleton.IsValidIndex(SourceSkeletonBoneIndex) && bValidTargetSkeletonIndex)
376       Объявляет — const FVector SourceSkelTrans = AuthoredOnRefSkeleton[SourceSkeletonBoneIndex].GetTranslation();
379       Объявляет — const FVector TargetSkelTrans = bValidSkeletonRemapping ? (*TargetSkeletonRefPose)[TargetSkeletonBoneIndex].GetTranslation() : TargetReferencePose.GetRefPoseTranslation(LODBoneIndex);
382       Если (!SourceSkelTrans.Equals(TargetSkelTrans, BONE_TRANS_RT_ORIENT_AND_SCALE_PRECISION))
384         Объявляет — const float SourceSkelTransLength = SourceSkelTrans.Size();
385         Объявляет — const float TargetSkelTransLength = TargetSkelTrans.Size();
388         Если (!FMath::IsNearlyZero(SourceSkelTransLength * TargetSkelTransLength))
390           Объявляет — const FVector SourceSkelTransDir = SourceSkelTrans / SourceSkelTransLength;
391           Объявляет — const FVector TargetSkelTransDir = TargetSkelTrans / TargetSkelTransLength;
393           Объявляет — const FQuat DeltaRotation = FQuat::FindBetweenNormals(SourceSkelTransDir, TargetSkelTransDir);
394           Объявляет — const float Scale = TargetSkelTransLength / SourceSkelTransLength;
396           Объявляет — const FVector AnimatedTranslation = OutPose.LocalTransformsView[LODBoneIndex].GetTranslation();
398           Объявляет — const FVector NewTranslation = (AnimatedTranslation - SourceSkelTrans).IsNearlyZero(BONE_TRANS_RT_ORIENT_AND_SCALE_PRECISION) ? TargetSkelTrans : DeltaRotation.RotateVector(AnimatedTranslation) * Scale;
402           Вызывает OutPose.LocalTransformsView[LODBoneIndex].SetTranslation(NewTranslation)
```

<a id="sym-336811"></a>

## UE::UAF::FRewindDebuggerUAFRuntime::RecordingStarted

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RewindDebugger/RewindDebuggerUAFRuntime.cpp, строка 10 · function

```
void UE::UAF::FRewindDebuggerUAFRuntime::RecordingStarted()
```

AST · строки 10–13

```
12 Вызывает UE::Trace::ToggleChannel(TEXT("UAF"), true)
```

<a id="sym-336812"></a>

## UE::UAF::FRewindDebuggerUAFRuntime::RecordingStopped

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RewindDebugger/RewindDebuggerUAFRuntime.cpp, строка 15 · function

```
void UE::UAF::FRewindDebuggerUAFRuntime::RecordingStopped()
```

AST · строки 15–18

```
17 Вызывает UE::Trace::ToggleChannel(TEXT("UAF"), false)
```

<a id="sym-336813"></a>

## UE::UAF::FRewindDebuggerUAFRuntime::Clear

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RewindDebugger/RewindDebuggerUAFRuntime.cpp, строка 20 · function

```
void UE::UAF::FRewindDebuggerUAFRuntime::Clear()
```

Передаёт управление FUAFTrace::Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает FUAFTrace::Reset()
```

<a id="sym-336814"></a>

## UE::UAF::FRewindDebuggerUAFRuntime::RecordingStarted

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RewindDebugger/RewindDebuggerUAFRuntime.h, строка 17 · prototype

```
void UE::UAF::FRewindDebuggerUAFRuntime::RecordingStarted()
```

[Разбор связанной реализации](symbols-0337.md#sym-336811)

<a id="sym-336815"></a>

## UE::UAF::FRewindDebuggerUAFRuntime::RecordingStopped

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RewindDebugger/RewindDebuggerUAFRuntime.h, строка 18 · prototype

```
void UE::UAF::FRewindDebuggerUAFRuntime::RecordingStopped()
```

[Разбор связанной реализации](symbols-0337.md#sym-336812)

<a id="sym-336816"></a>

## UE::UAF::FRewindDebuggerUAFRuntime::Clear

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RewindDebugger/RewindDebuggerUAFRuntime.h, строка 20 · prototype

```
void UE::UAF::FRewindDebuggerUAFRuntime::Clear()
```

[Разбор связанной реализации](symbols-0337.md#sym-336813)

<a id="sym-336817"></a>

## UE_TRACE_EVENT_BEGIN

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RewindDebugger/UAFTrace.cpp, строка 19 · prototype

```
UE_TRACE_EVENT_BEGIN(UAF,Instance)
```

[Одноимённые определения макроса](macros.md#macro-1990)

<a id="sym-336818"></a>

## UE::UAF::FUAFTrace::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RewindDebugger/UAFTrace.cpp, строка 75 · function

```
void UE::UAF::FUAFTrace::Reset()
```

AST · строки 75–79

```
77 Вызывает GTracedInstances.Empty()
78 Вызывает GTracedPropertyDescs.Empty()
```

<a id="sym-336819"></a>

## UE::UAF::FUAFTrace::OutputUAFInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RewindDebugger/UAFTrace.cpp, строка 81 · function

```
void UE::UAF::FUAFTrace::OutputUAFInstance(const FUAFAssetInstance * AnimNextInstance,const UObject * OuterObject)
```

AST · строки 81–131

```
83 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(UAFChannel);
84 Если (!bChannelEnabled || AnimNextInstance == nullptr)
86   Завершает вызов без значения
89 Если (CANNOT_TRACE_OBJECT(OuterObject))
91   Завершает вызов без значения
94 Объявляет — uint64 InstanceId = AnimNextInstance->GetUniqueId();
96 Объявляет — bool bTrace = false;
99 Объявляет — FRWScopeLock RWScopeLock(GTracedInstancesRWLock, SLT_ReadOnly);
101 Если (!GTracedInstances.Contains(InstanceId))
103   Вызывает RWScopeLock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
106   Вызывает GTracedInstances.Add(InstanceId)
107   Записывает в bTrace значение true
111 Если (bTrace)
113   Если (AnimNextInstance->GetHost())
115     Вызывает OutputUAFInstance(AnimNextInstance->GetHost(), OuterObject)
118   Объявляет — const FUAFAssetInstance* HostInstance = AnimNextInstance->GetHost();
119   Объявляет — uint64 HostInstanceId = HostInstance ? HostInstance->GetUniqueId() : FObjectTrace::GetObjectId(OuterObject);
121   Вызывает TRACE_OBJECT(OuterObject)
122   Вызывает TRACE_OBJECT(AnimNextInstance->GetAsset<UUAFRigVMAsset>())
123   Вызывает TRACE_INSTANCE(OuterObject, AnimNextInstance->GetUniqueId(), HostInstanceId, FUAFAssetInstance::StaticStruct(), AnimNextInstance->GetDebugName().ToString())
125   Операция — UE_TRACE_LOG(UAF, Instance, UAFChannel) << Instance.InstanceId(InstanceId) << Instance.OuterObjectId(FObjectTrace::GetObjectId(OuterObject)) << Instance.HostInstanceId(HostInstanceId) << Instance.AssetId(FObjectTrace::GetObjectId(AnimNextInstance->GetAsset<UUAFRigVMAsset>()))
```

<a id="sym-336820"></a>

## UE::UAF::GetPropertyDescHash

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RewindDebugger/UAFTrace.cpp, строка 133 · function

```
uint32 UE::UAF::GetPropertyDescHash(const TConstArrayView<FPropertyBagPropertyDesc> & Descs)
```

AST · строки 133–147

```
135 Объявляет — FHashBuilder HashBuilder;
136 Перебор — for (const FPropertyBagPropertyDesc& Desc : Descs)
138   Вызывает HashBuilder.Append(Desc.Name)
139   Вызывает HashBuilder.Append(Desc.ContainerTypes)
140   Вызывает HashBuilder.Append(Desc.ID)
141   Вызывает HashBuilder.Append(Desc.PropertyFlags)
142   Вызывает HashBuilder.Append(Desc.ValueType)
146 Возвращает HashBuilder.GetHash()
```

<a id="sym-336821"></a>

## UE::UAF::FUAFTrace::OutputUAFVariables

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RewindDebugger/UAFTrace.cpp, строка 149 · function

```
void UE::UAF::FUAFTrace::OutputUAFVariables(const FUAFAssetInstance * Instance,const UObject * OuterObject)
```

AST · строки 149–189

```
151 Объявляет — bool bChannelEnabled = UE_TRACE_CHANNELEXPR_IS_ENABLED(UAFChannel);
152 Если (!bChannelEnabled || Instance == nullptr || OuterObject == nullptr)
154   Завершает вызов без значения
157 Объявляет — uint64 InstanceId = Instance->GetUniqueId();
159 Если (CANNOT_TRACE_OBJECT(OuterObject))
161   Завершает вызов без значения
164 Вызывает OutputUAFInstance(Instance, OuterObject)
166 Объявляет — bool bVariablesOutput = false;
167 Если (Instance->Variables.OwnedVariableContainers.Num() > 0)
169   Перебор — for (const TWeakPtr<FUAFInstanceVariableContainer>& OwnedVariableSet : Instance->Variables.AllSharedVariableContainers)
171     Если (TSharedPtr<FUAFInstanceVariableContainer> PinnedContainer = OwnedVariableSet.Pin())
173       Если (OutputUAFVariableSet(PinnedContainer.ToSharedRef(), InstanceId, OuterObject))
175         Записывает в bVariablesOutput значение true
181 Если (!bVariablesOutput)
184   Операция — UE_TRACE_LOG(UAF, InstanceVariables, UAFChannel) << InstanceVariables.Cycle(FPlatformTime::Cycles64()) << InstanceVariables.RecordingTime(FObjectTrace::GetWorldElapsedTime(OuterObject->GetWorld())) << InstanceVariables.InstanceId(InstanceId)
```

<a id="sym-336822"></a>

## UE::UAF::FUAFTrace::OutputUAFVariableSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RewindDebugger/UAFTrace.cpp, строка 191 · function

```
bool UE::UAF::FUAFTrace::OutputUAFVariableSet(const TSharedRef<FUAFInstanceVariableContainer> & InVariableSet,uint64 InstanceId,const UObject * OuterObject)
```

AST · строки 191–323

```
193 Объявляет — bool bOutputAnything = false;
194 Выбор ветви — switch (InVariableSet->VariablesContainer.GetIndex())
196   Ветка FUAFInstanceVariableContainer::FVariablesContainerType::IndexOfType<FInstancedPropertyBag>()
199     Объявляет — FInstancedPropertyBag InstancedPropertyBag = InVariableSet->VariablesContainer.Get<FInstancedPropertyBag>();
200     Если (InstancedPropertyBag.GetNumPropertiesInBag() == 0)
202       Выходит из ближайшего цикла или switch — break;
205     Объявляет — TConstArrayView<FPropertyBagPropertyDesc> PropertyDescs = InstancedPropertyBag.GetPropertyBagStruct()->GetPropertyDescs();
206     Объявляет — uint32 PropertyDescHash = GetPropertyDescHash(PropertyDescs);
208     Объявляет — FRWScopeLock RWScopeLock(GTracedPropertiesRWLock, SLT_ReadOnly);
209     Объявляет — TArray<uint8> ArchiveData;
210     Вызывает ArchiveData.Reserve(1024 * 10)
212     Если (!GTracedPropertyDescs.Contains(PropertyDescHash))
215       Вызывает RWScopeLock.ReleaseReadOnlyLockAndAcquireWriteLock_USE_WITH_CAUTION()
218       Если (!GTracedPropertyDescs.Contains(PropertyDescHash))
220         Вызывает GTracedPropertyDescs.Add(PropertyDescHash, InstancedPropertyBag.GetPropertyBagStruct())
223         Объявляет — TArray<FPropertyBagPropertyDesc, TInlineAllocator<64>> PropertyDescriptions;
224         Вызывает PropertyDescriptions.Reserve(PropertyDescs.Num())
225         Записывает в PropertyDescriptions значение PropertyDescs
227         Объявляет — FMemoryWriter WriterArchive(ArchiveData);
228         Объявляет — FObjectAsTraceIdProxyArchive Archive(WriterArchive);
229         Вызывает Archive.UsingCustomVersion(CustomVersionGUID)
230         Вызывает Archive.UsingCustomVersion(FPropertyBagCustomVersion::GUID)
231         Операция — Archive << PropertyDescriptions
233         Объявляет — FString NameStr = InVariableSet->GetFName().ToString();
235         Операция — UE_TRACE_LOG(UAF, InstanceVariableDescriptions, UAFChannel) << InstanceVariableDescriptions.VariableDescriptionHash(PropertyDescHash) << InstanceVariableDescriptions.VariableDescriptionData(ArchiveData.GetData(), ArchiveData.Num()) << InstanceVariableDescriptions.Name(TCHAR_TO_ANSI(*NameStr))
242     Вызывает ArchiveData.SetNum(0, EAllowShrinking::No)
243     Объявляет — FMemoryWriter WriterArchive(ArchiveData);
244     Объявляет — FObjectAsTraceIdProxyArchive Archive(WriterArchive);
245     Объявляет — UPropertyBag* PropertyBag = const_cast<UPropertyBag*>(InstancedPropertyBag.GetPropertyBagStruct());
246     Если (PropertyBag != nullptr)
249       Если (!InVariableSet->ResolvedOverrides.IsEmpty())
251         Объявляет — const int32 VariablesNum = PropertyDescs.Num();
252         Цикл — for (int32 VariableIndex = 0; VariableIndex < VariablesNum; ++VariableIndex)
254           Если (InVariableSet->ResolvedOverrides[VariableIndex] != nullptr)
256             Объявляет — const FPropertyBagPropertyDesc& Desc = PropertyDescs[VariableIndex];
257             Объявляет — uint8* Target = Desc.CachedProperty->ContainerPtrToValuePtr<uint8>(InstancedPropertyBag.GetMutableValue().GetMemory());
258             Объявляет — uint8* Source = InVariableSet->ResolvedOverrides[VariableIndex];
260             Вызывает Desc.CachedProperty->CopyCompleteValue(Target, Source)
265       Вызывает PropertyBag->SerializeItem(Archive, InstancedPropertyBag.GetMutableValue().GetMemory(), nullptr)
268     Записывает в bOutputAnything значение true
269     Операция — UE_TRACE_LOG(UAF, InstanceVariables, UAFChannel) << InstanceVariables.Cycle(FPlatformTime::Cycles64()) << InstanceVariables.RecordingTime(FObjectTrace::GetWorldElapsedTime(OuterObject->GetWorld())) << InstanceVariables.InstanceId(InstanceId) << InstanceVariables.VariableDescriptionHash(PropertyDescHash) << InstanceVariables.VariableData(ArchiveData.GetData(), ArchiveData.Num())
276     Выходит из ближайшего цикла или switch — break;
278   Ветка FUAFInstanceVariableContainer::FVariablesContainerType::IndexOfType<FInstancedStruct>()
280     Объявляет — TArray<uint8> ArchiveData;
281     Вызывает ArchiveData.Reserve(1024 * 10)
283     Объявляет — FMemoryWriter WriterArchive(ArchiveData);
284     Объявляет — FObjectAsTraceIdProxyArchive Archive(WriterArchive);
287     Объявляет — FInstancedStruct InstancedStruct = InVariableSet->VariablesContainer.Get<FInstancedStruct>();
290     Если (!InVariableSet->ResolvedOverrides.IsEmpty())
292       Цикл — for (int32 VariableIndex = 0; VariableIndex < InVariableSet->NumVariables; ++VariableIndex)
294         Объявляет — const FStructDataCache::FPropertyInfo& PropertyInfo = InVariableSet->StructDataCache->GetProperties()[VariableIndex];
295         Объявляет — const FProperty* Property = PropertyInfo.Property;
297         Объявляет — uint8* Target = Property->ContainerPtrToValuePtr<uint8>(InstancedStruct.GetMutableMemory());
298         Объявляет — uint8* Source = InVariableSet->ResolvedOverrides[VariableIndex];
300         Вызывает Property->CopyCompleteValue(Target, Source)
304     Если (InstancedStruct.IsValid())
306       Вызывает FInstancedStruct::StaticStruct()->SerializeItem(Archive, &InstancedStruct, nullptr)
309     Записывает в bOutputAnything значение true
310     Операция — UE_TRACE_LOG(UAF, InstanceVariablesStruct, UAFChannel) << InstanceVariablesStruct.Cycle(FPlatformTime::Cycles64()) << InstanceVariablesStruct.RecordingTime(FObjectTrace::GetWorldElapsedTime(OuterObject->GetWorld())) << InstanceVariablesStruct.InstanceId(InstanceId) << InstanceVariablesStruct.VariableData(ArchiveData.GetData(), ArchiveData.Num())
315     Выходит из ближайшего цикла или switch — break;
317   Ветка default
318     Вызывает checkNoEntry()
319     Выходит из ближайшего цикла или switch — break;
322 Возвращает bOutputAnything
```

<a id="sym-336823"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::Init

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RigVMRuntimeDataRegistry.cpp, строка 29 · function

```
void UE::UAF::FRigVMRuntimeDataRegistry::Init()
```

AST · строки 29–37

```
31 Если (!Private::bInitialized)
33   Записывает в Private::PostGarbageCollectHandle значение FCoreUObjectDelegates::GetPostGarbageCollect().AddStatic(&FRigVMRuntimeDataRegistry::HandlePostGarbageCollect)
35   Записывает в Private::bInitialized значение true
```

<a id="sym-336824"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::Destroy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RigVMRuntimeDataRegistry.cpp, строка 39 · function

```
void UE::UAF::FRigVMRuntimeDataRegistry::Destroy()
```

AST · строки 39–48

```
41 Если (Private::bInitialized)
43   Записывает в Private::bInitialized значение false
45   Вызывает FCoreUObjectDelegates::GetPostGarbageCollect().Remove(Private::PostGarbageCollectHandle)
46   Вызывает Private::GlobalRuntimeDataStorage.Empty()
```

<a id="sym-336825"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::FindOrAddLocalRuntimeData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RigVMRuntimeDataRegistry.cpp, строка 50 · function

```
TWeakPtr<FRigVMRuntimeData> UE::UAF::FRigVMRuntimeDataRegistry::FindOrAddLocalRuntimeData(const FRigVMRuntimeDataID & RigVMRuntimeDataID,const FRigVMExtendedExecuteContext & ReferenceContext)
```

AST · строки 50–72

```
52 Вызывает check(Private::bInitialized)
54 Объявляет — TWeakPtr<FRigVMRuntimeData> WeakRigVMRuntimeData = FindLocalRuntimeData(RigVMRuntimeDataID);
55 Если (TSharedPtr<FRigVMRuntimeData> RigVMRuntimeData = WeakRigVMRuntimeData.Pin())
57   Если (RigVMRuntimeData->Context.VMHash != ReferenceContext.VMHash)
59     Записывает в RigVMRuntimeData->Context значение ReferenceContext
60     Если (URigVM* VM = RigVMRuntimeDataID.ResolveObjectPtr())
62       Вызывает VM->InitializeInstance(RigVMRuntimeData->Context, false)
66 Иначе
68   Записывает в WeakRigVMRuntimeData значение AddRuntimeData(RigVMRuntimeDataID, ReferenceContext)
71 Возвращает WeakRigVMRuntimeData
```

<a id="sym-336826"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::FindLocalRuntimeData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RigVMRuntimeDataRegistry.cpp, строка 74 · function

```
TWeakPtr<FRigVMRuntimeData> UE::UAF::FRigVMRuntimeDataRegistry::FindLocalRuntimeData(const FRigVMRuntimeDataID & RigVMRuntimeDataID)
```

AST · строки 74–87

```
76 Вызывает check(Private::bInitialized)
78 Объявляет — const uint32 CurrentCycle = Private::GCCycle;
79 Если (CurrentCycle != Private::LocalGCCycle)
81   Вызывает PerformLocalStorageCompaction()
83   Записывает в Private::LocalGCCycle значение CurrentCycle
86 Возвращает Private::LocalRuntimeDataStorage.FindRef(RigVMRuntimeDataID)
```

<a id="sym-336827"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::AddRuntimeData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RigVMRuntimeDataRegistry.cpp, строка 89 · function

```
TWeakPtr<FRigVMRuntimeData> UE::UAF::FRigVMRuntimeDataRegistry::AddRuntimeData(const FRigVMRuntimeDataID & RigVMRuntimeDataID,const FRigVMExtendedExecuteContext & ReferenceContext)
```

AST · строки 89–103

```
91 Вызывает check(Private::bInitialized)
93 Вызывает check(Private::LocalRuntimeDataStorage.FindRef(RigVMRuntimeDataID).IsValid() == false)
95 Объявляет — TSharedPtr<FRigVMRuntimeData> RigVMRuntimeData = AddGlobalRuntimeData(RigVMRuntimeDataID, ReferenceContext);
96 Вызывает Private::LocalRuntimeDataStorage.Add(RigVMRuntimeDataID, RigVMRuntimeData)
97 Если (URigVM* VM = RigVMRuntimeDataID.ResolveObjectPtr())
99   Вызывает VM->InitializeInstance(RigVMRuntimeData->Context, false)
102 Возвращает RigVMRuntimeData
```

<a id="sym-336828"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::ReleaseAllVMRuntimeData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RigVMRuntimeDataRegistry.cpp, строка 105 · function

```
void UE::UAF::FRigVMRuntimeDataRegistry::ReleaseAllVMRuntimeData(const FRigVMRuntimeDataID & RigVMRuntimeDataID)
```

AST · строки 105–110

```
107 Вызывает check(Private::bInitialized)
109 Вызывает ReleaseAllGlobalRuntimeData(RigVMRuntimeDataID)
```

<a id="sym-336829"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::AddGlobalRuntimeData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RigVMRuntimeDataRegistry.cpp, строка 112 · function

```
TSharedPtr<FRigVMRuntimeData> UE::UAF::FRigVMRuntimeDataRegistry::AddGlobalRuntimeData(const FRigVMRuntimeDataID & RigVMRuntimeDataID,const FRigVMExtendedExecuteContext & ReferenceContext)
```

AST · строки 112–123

```
114 Объявляет — TSharedPtr<FRigVMRuntimeData> RigVMRuntimeData = nullptr;
117 Объявляет — FRWScopeLock Lock(Private::GlobalRuntimeDataStorageLock, SLT_Write);
118 Записывает в RigVMRuntimeData значение Private::GlobalRuntimeDataStorage.Add(RigVMRuntimeDataID, MakeShared<FRigVMRuntimeData>())
119 Записывает в RigVMRuntimeData->Context значение ReferenceContext
122 Возвращает RigVMRuntimeData
```

<a id="sym-336830"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::ReleaseAllGlobalRuntimeData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RigVMRuntimeDataRegistry.cpp, строка 125 · function

```
void UE::UAF::FRigVMRuntimeDataRegistry::ReleaseAllGlobalRuntimeData(const FRigVMRuntimeDataID & RigVMRuntimeDataID)
```

AST · строки 125–129

```
127 Объявляет — FRWScopeLock Lock(Private::GlobalRuntimeDataStorageLock, SLT_Write);
128 Вызывает Private::GlobalRuntimeDataStorage.Remove(RigVMRuntimeDataID)
```

<a id="sym-336831"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::HandlePostGarbageCollect

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RigVMRuntimeDataRegistry.cpp, строка 131 · function

```
void UE::UAF::FRigVMRuntimeDataRegistry::HandlePostGarbageCollect()
```

AST · строки 131–138

```
133 Операция — Private::GCCycle++
134 Записывает в Private::LocalGCCycle значение Private::GCCycle
136 Вызывает PerformLocalStorageCompaction()
137 Вызывает PerformGlobalStorageCompaction()
```

<a id="sym-336832"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::PerformGlobalStorageCompaction

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RigVMRuntimeDataRegistry.cpp, строка 140 · function

```
void UE::UAF::FRigVMRuntimeDataRegistry::PerformGlobalStorageCompaction()
```

AST · строки 140–150

```
142 Цикл — for (auto Iter = Private::GlobalRuntimeDataStorage.CreateIterator(); Iter; ++Iter)
144   Объявляет — const FRigVMRuntimeDataID& RuntimeDataID = Iter.Key();
145   Если (RuntimeDataID.ResolveObjectPtr() == nullptr)
147     Вызывает Iter.RemoveCurrent()
```

<a id="sym-336833"></a>

## UE::UAF::FRigVMRuntimeDataRegistry::PerformLocalStorageCompaction

Plugins/Experimental/UAF/UAF/Source/UAF/Private/RigVMRuntimeDataRegistry.cpp, строка 152 · function

```
void UE::UAF::FRigVMRuntimeDataRegistry::PerformLocalStorageCompaction()
```

AST · строки 152–162

```
154 Цикл — for (auto Iter = Private::LocalRuntimeDataStorage.CreateIterator(); Iter; ++Iter)
156   Объявляет — const FRigVMRuntimeDataID& RuntimeDataID = Iter.Key();
157   Если (RuntimeDataID.ResolveObjectPtr() == nullptr)
159     Вызывает Iter.RemoveCurrent()
```

<a id="sym-336834"></a>

## FUAFRigVMComponent::OnBindToInstance

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Script/UAFRigVMComponent.cpp, строка 15 · function

```
void FUAFRigVMComponent::OnBindToInstance()
```

AST · строки 15–61

```
17 Объявляет — FUAFAssetInstance& AssetInstance = GetAssetInstance();
18 Объявляет — const UUAFRigVMAsset* Asset = AssetInstance.GetAsset<UUAFRigVMAsset>();
19 Записывает в VM значение Asset->RigVM
20 Если (VM == nullptr)
22   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFRigVMComponent::OnBindToInstance: VM is not valid.")
23   Завершает вызов без значения
27 Записывает в ExtendedExecuteContext значение Asset->GetRigVMExtendedExecuteContext()
30 Объявляет — const TArray<FRigVMExternalVariableDef>& ExternalVariableDefs = VM->GetExternalVariableDefs();
31 Объявляет — const int32 NumExternalVariables = ExternalVariableDefs.Num();
33 Если (!ensure(AssetInstance.Variables.NumInternalVariables == NumExternalVariables))
35   Завершает вызов без значения
38 Если (NumExternalVariables > 0)
40   Объявляет — TArray<FRigVMExternalVariableRuntimeData> ExternalVariableRuntimeData;
41   Вызывает ExternalVariableRuntimeData.Reserve(AssetInstance.Variables.NumInternalVariables)
42   Объявляет — const int32 NumInternalSharedVariableContainers = AssetInstance.Variables.InternalSharedVariableContainers.Num();
43   Объявляет — int32 CurrentBaseIndex = 0;
44   Цикл — for (int32 SharedVariableSetIndex = 0; SharedVariableSetIndex < NumInternalSharedVariableContainers; ++SharedVariableSetIndex)
46     Объявляет — const TSharedRef<FUAFInstanceVariableContainer>& SharedVariableSet = AssetInstance.Variables.InternalSharedVariableContainers[SharedVariableSetIndex].Pin().ToSharedRef();
47     Объявляет — TConstArrayView<FRigVMExternalVariableDef> DefsForSet(ExternalVariableDefs.GetData() + CurrentBaseIndex, SharedVariableSet->NumVariables);
48     Вызывает SharedVariableSet->GetRigVMMemoryForVariables(DefsForSet, ExternalVariableRuntimeData)
49     Обновляет CurrentBaseIndex операцией += с SharedVariableSet->NumVariables
51   Записывает в ExtendedExecuteContext.ExternalVariableRuntimeData значение MoveTemp(ExternalVariableRuntimeData)
55 Вызывает VM->InitializeInstance(ExtendedExecuteContext)
56 Вызывает ExtendedExecuteContext.SetVM(VM)
58 Ветка препроцессора — #if DO_CHECK
59   Записывает в bIsInitialized значение true
```

<a id="sym-336835"></a>

## FUAFRigVMComponent::StaticCallEvent

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Script/UAFRigVMComponent.cpp, строка 63 · function

```
void FUAFRigVMComponent::StaticCallEvent(TStructView<FUAFScriptComponent> InScriptComponent,TConstStructView<FUAFScriptContextData> InContextData)
```

AST · строки 63–107

```
65 Объявляет — FUAFRigVMComponent& This = InScriptComponent.Get<FUAFRigVMComponent>();
66 Ветка препроцессора — #if DO_CHECK
67   Если (!ensure(This.bIsInitialized))
69     Завершает вызов без значения
73 Если (This.VM == nullptr)
75   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFRigVMComponent::StaticCallEvent: Could not call event - RigVM is not valid.")
76   Завершает вызов без значения
79 Объявляет — FName EventName = InContextData.Get<FUAFScriptContextData>().GetEventName();
80 Если (!This.VM->ContainsEntry(EventName))
82   Вызывает UE_LOGF(LogAnimation, Warning, "FUAFRigVMComponent::StaticCallEvent: Could not call event - VM does not contain event [%ls]", *EventName.ToString())
83   Завершает вызов без значения
86 Вызывает check(This.ExtendedExecuteContext.VMHash == This.VM->GetVMHash())
88 Объявляет — FAnimNextExecuteContext& AnimNextContext = This.ExtendedExecuteContext.GetPublicDataSafe<FAnimNextExecuteContext>();
89 Если (InContextData.GetScriptStruct()->IsChildOf(FUAFAssetContextData::StaticStruct()))
91   Объявляет — const FUAFAssetContextData& AssetContextData = InContextData.Get<FUAFAssetContextData>();
92   Вызывает AnimNextContext.SetDeltaTime(AssetContextData.GetDeltaTime())
93   Если (FAnimNextModuleInstance* ModuleInstance = AssetContextData.GetInstance().GetRootInstance())
95     Вызывает AnimNextContext.SetOwningObject(ModuleInstance->GetObject())
96     Ветка препроцессора — #if UE_ENABLE_DEBUG_DRAWING
97       Вызывает AnimNextContext.SetDrawInterface(ModuleInstance->GetDebugDrawInterface())
103 Объявляет — UE::UAF::FScopedExecuteContextData ContextDataScope(AnimNextContext, InContextData);
106 Вызывает This.VM->ExecuteVM(This.ExtendedExecuteContext, EventName)
```

<a id="sym-336836"></a>

## FUAFRigVMComponent::GetScriptEvents

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Script/UAFRigVMComponent.cpp, строка 109 · function

```
TConstArrayView<UE::UAF::FScriptEventInfo> FUAFRigVMComponent::GetScriptEvents()
```

AST · строки 109–210

```
111 Если (ImplementedEvents.Num() > 0)
113   Возвращает ImplementedEvents
116 Объявляет — FUAFAssetInstance& AssetInstance = GetAssetInstance();
117 Объявляет — const UUAFRigVMAsset* Asset = AssetInstance.GetAsset<UUAFRigVMAsset>();
118 Записывает в VM значение Asset->RigVM
119 Если (VM == nullptr)
121   Возвращает TConstArrayView<UE::UAF::FScriptEventInfo>()
125 Вызывает ImplementedEvents.Reset()
127 Объявляет — const FRigVMByteCode& ByteCode = VM->GetByteCode();
128 Объявляет — const TArray<const FRigVMFunction*>& Functions = VM->GetFunctions();
129 Объявляет — FRigVMInstructionArray Instructions = ByteCode.GetInstructions();
130 Цикл — for (int32 EntryIndex = 0; EntryIndex < ByteCode.NumEntries(); EntryIndex++)
132   Объявляет — const FRigVMByteCodeEntry& Entry = ByteCode.GetEntry(EntryIndex);
133   Объявляет — const FRigVMInstruction& Instruction = Instructions[Entry.InstructionIndex];
134   Объявляет — const FRigVMExecuteOp& Op = ByteCode.GetOpAt<FRigVMExecuteOp>(Instruction);
135   Объявляет — const FRigVMFunction* Function = Functions[Op.CallableIndex];
136   Вызывает check(Function != nullptr)
138   Если (Function->Struct->IsChildOf(FRigUnit_AnimNextModuleEventBase::StaticStruct()))
140     Объявляет — TInstancedStruct<FRigUnit_AnimNextModuleEventBase> StructInstance;
141     Вызывает StructInstance.InitializeAsScriptStruct(Function->Struct)
142     Объявляет — const FRigUnit_AnimNextModuleEventBase& Event = StructInstance.Get();
143     Объявляет — UE::UAF::FScriptEventInfo& NewEvent = ImplementedEvents.AddDefaulted_GetRef();
144     Записывает в NewEvent.Struct значение Function->Struct
145     Записывает в NewEvent.Binding значение Event.GetBindingFunction()
146     Записывает в NewEvent.Phase значение Event.GetEventPhase()
147     Записывает в NewEvent.TickGroup значение Event.GetTickGroup()
148     Записывает в NewEvent.EndTickGroup значение Event.GetEndTickGroup()
149     Записывает в NewEvent.SortOrder значение Event.GetSortOrder()
150     Записывает в NewEvent.bUserEvent значение Event.IsUserEvent()
151     Записывает в NewEvent.bIsTask значение Event.IsTask()
152     Записывает в NewEvent.bIsGameThreadTask значение Event.IsGameThreadTask()
154     Объявляет — FName EventName = Event.GetEventName();
157     Если (Function->Struct->IsChildOf(FRigUnit_AnimNextUserEvent::StaticStruct()))
160       Объявляет — FRigVMOperandArray Operands = ByteCode.GetOperandsForCallableOp(Instruction);
161       Вызывает check(Function->ArgumentNames.Num() == Operands.Num())
162       Объявляет — int32 NumOperands = Operands.Num();
163       Цикл — for (int32 OperandIndex = 0; OperandIndex < NumOperands; ++OperandIndex)
165         Объявляет — const FRigVMOperand& Operand = Operands[OperandIndex];
166         Объявляет — FName OperandName = Function->ArgumentNames[OperandIndex];
167         Если (OperandName == GET_MEMBER_NAME_CHECKED(FRigUnit_AnimNextUserEvent, Name))
169           Вызывает check(Operand.GetMemoryType() == ERigVMMemoryType::Literal)
170           Записывает в EventName значение *VM->LiteralMemoryStorage.GetData<FName>(Operand.GetRegisterIndex())
172         Иначе
172           Если (OperandName == GET_MEMBER_NAME_CHECKED(FRigUnit_AnimNextUserEvent, SortOrder))
174             Вызывает check(Operand.GetMemoryType() == ERigVMMemoryType::Literal)
175             Записывает в NewEvent.SortOrder значение *VM->LiteralMemoryStorage.GetData<int32>(Operand.GetRegisterIndex())
177           Иначе
177             Если (OperandName == GET_MEMBER_NAME_CHECKED(FRigUnit_AnimNextUserEvent, EndTickGroup))
179               Вызывает check(Operand.GetMemoryType() == ERigVMMemoryType::Literal)
180               Записывает в NewEvent.EndTickGroup значение *VM->LiteralMemoryStorage.GetData< TEnumAsByte<enum ETickingGroup>>(Operand.GetRegisterIndex())
186     Записывает в NewEvent.Event значение UE::UAF::FScriptEvent(&FUAFRigVMComponent::StaticCallEvent, EventName)
190 Вызывает Algo::Sort(ImplementedEvents, [](const UE::UAF::FScriptEventInfo& InA, const UE::UAF::FScriptEventInfo& InB) { if (InA.Phase != InB.Phase) { return InA.Phase < InB.Phase; } else if (InA.TickGroup != InB.TickGroup) { return InA.TickGroup < InB.TickGroup; } else if (InA.SortOrder != InB.SortOrder) { return InA.SortOrder < InB.SortOrder; } // Tie-break sorting on event name for determinism return InA.Event.GetEventName().Compare(InB.Event.GetEventName()) < 0; })
209 Возвращает ImplementedEvents
```

<a id="sym-336837"></a>

## FUAFRigVMComponent::GetScriptEvents::__anoncd88d8070102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/Script/UAFRigVMComponent.cpp, строка 191 · function

```
FUAFRigVMComponent::GetScriptEvents::__anoncd88d8070102(const UE::UAF::FScriptEventInfo& InA, const UE::UAF::FScriptEventInfo& InB)
```

Лямбда AST · строки 191–207

```
190 Захват лямбды — []
192 Если (InA.Phase != InB.Phase)
194   Возвращает InA.Phase < InB.Phase
196 Иначе
196   Если (InA.TickGroup != InB.TickGroup)
198     Возвращает InA.TickGroup < InB.TickGroup
200   Иначе
200     Если (InA.SortOrder != InB.SortOrder)
202       Возвращает InA.SortOrder < InB.SortOrder
206 Возвращает InA.Event.GetEventName().Compare(InB.Event.GetEventName()) < 0
```

<a id="sym-336838"></a>

## FAnimNextTraitEvent::DecrementLifetime

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TraitCore/TraitEvent.cpp, строка 7 · function

```
bool FAnimNextTraitEvent::DecrementLifetime(UE::UAF::FTraitEventList & OutputEventList)
```

AST · строки 7–16

```
9 Объявляет — const bool bExpired = Lifetime.Decrement();
10 Если (bExpired)
12   Вызывает OnExpired(OutputEventList)
15 Возвращает bExpired
```

<a id="sym-336839"></a>

## UE::UAF::FTraitEventLifetime::Decrement

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TraitCore/TraitEventLifetime.cpp, строка 7 · function

```
bool UE::UAF::FTraitEventLifetime::Decrement()
```

AST · строки 7–22

```
9 Если (IsInfinite())
12   Возвращает false
14 Иначе
14   Если (IsExpired())
17     Возвращает true
20 Операция — LifetimeCount--
21 Возвращает LifetimeCount == 0
```

<a id="sym-336840"></a>

## UE::UAF::DecrementLifetimeAndPurgeExpired

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TraitCore/TraitEventList.cpp, строка 7 · function

```
void UE::UAF::DecrementLifetimeAndPurgeExpired(FTraitEventList & EventList,FTraitEventList & OutputEventList)
```

AST · строки 7–24

```
10 Объявляет — const int32 NumInputEvents = EventList.Num();
11 Объявляет — int32 InputEventWriteIndex = 0;
13 Цикл — for (int32 InputEventReadIndex = 0; InputEventReadIndex < NumInputEvents; ++InputEventReadIndex)
15   Объявляет — FAnimNextTraitEventPtr& Event = EventList[InputEventReadIndex];
16   Если (!Event->IsConsumed() && !Event->DecrementLifetime(OutputEventList))
19     Вызывает Swap(EventList[InputEventWriteIndex++], Event)
23 Вызывает EventList.SetNum(InputEventWriteIndex, EAllowShrinking::Yes)
```

<a id="sym-336841"></a>

## UE::UAF::SetIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 8 · function

```
void UE::UAF::SetIdentity(const FTransformArrayAoSView & Dest,bool bIsAdditive)
```

AST · строки 8–12

```
10 Объявляет — const int32 NumTransforms = Dest.Num();
11 Вызывает SetIdentity(Dest, bIsAdditive, /*StartIndex=*/0, NumTransforms)
```

<a id="sym-336842"></a>

## UE::UAF::SetIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 14 · function

```
void UE::UAF::SetIdentity(const FTransformArrayAoSView & Dest,bool bIsAdditive,int32 StartIndex,int32 NumTransformsToSet)
```

AST · строки 14–27

```
16 Объявляет — const FTransform Identity = bIsAdditive ? TransformAdditiveIdentity : FTransform::Identity;
18 Объявляет — const int EndIndex = StartIndex + NumTransformsToSet;
19 Вызывает check((StartIndex + NumTransformsToSet) <= Dest.Num())
20 Вызывает check(StartIndex >= 0 && StartIndex <= Dest.Num())
21 Вызывает check(EndIndex <= Dest.Num())
23 Цикл — for (int32 TransformIndex = StartIndex; TransformIndex < EndIndex; ++TransformIndex)
25   Записывает в Dest[TransformIndex] значение Identity
```

<a id="sym-336843"></a>

## UE::UAF::CopyTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 29 · function

```
void UE::UAF::CopyTransforms(const FTransformArrayAoSView & Dest,const FTransformArrayAoSConstView & Source,int32 StartIndex,int32 NumToCopy)
```

AST · строки 29–42

```
31 Объявляет — const int32 NumTransforms = Dest.Num();
32 Объявляет — const int32 EndIndex = NumToCopy >= 0 ? (StartIndex + NumToCopy) : NumTransforms;
34 Вызывает check(Source.Num() >= NumTransforms)
35 Вызывает check(StartIndex >= 0 && StartIndex < NumTransforms)
36 Вызывает check(EndIndex <= NumTransforms)
38 Цикл — for (int32 TransformIndex = StartIndex; TransformIndex < EndIndex; ++TransformIndex)
40   Записывает в Dest[TransformIndex] значение Source[TransformIndex]
```

<a id="sym-336844"></a>

## UE::UAF::NormalizeRotations

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 44 · function

```
void UE::UAF::NormalizeRotations(const FTransformArrayAoSView & Input)
```

AST · строки 44–52

```
46 Объявляет — const int32 NumTransforms = Input.Num();
48 Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
50   Вызывает Input[TransformIndex].NormalizeRotation()
```

<a id="sym-336845"></a>

## UE::UAF::ConvertPoseLocalToMeshRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 54 · function

```
void UE::UAF::ConvertPoseLocalToMeshRotation(const FTransformArrayAoSView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

AST · строки 54–65

```
57 Объявляет — const int32 NumLODBoneIndexes = LODBoneIndexToParentLODBoneIndexMap.Num();
59 Цикл — for (int32 LODBoneIndex = 1; LODBoneIndex < NumLODBoneIndexes; ++LODBoneIndex)
61   Объявляет — const FBoneIndexType ParentLODBoneIndex = LODBoneIndexToParentLODBoneIndexMap[LODBoneIndex];
62   Объявляет — const FQuat MeshSpaceRotation = Input[ParentLODBoneIndex].GetRotation() * Input[LODBoneIndex].GetRotation();
63   Вызывает Input[LODBoneIndex].SetRotation(MeshSpaceRotation)
```

<a id="sym-336846"></a>

## UE::UAF::ConvertPoseMeshToLocalRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 67 · function

```
void UE::UAF::ConvertPoseMeshToLocalRotation(const FTransformArrayAoSView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

AST · строки 67–78

```
70 Объявляет — const int32 NumLODBoneIndexes = LODBoneIndexToParentLODBoneIndexMap.Num();
72 Цикл — for (int32 LODBoneIndex = NumLODBoneIndexes - 1; LODBoneIndex > 0; --LODBoneIndex)
74   Объявляет — const FBoneIndexType ParentLODBoneIndex = LODBoneIndexToParentLODBoneIndexMap[LODBoneIndex];
75   Объявляет — const FQuat LocalSpaceRotation = Input[ParentLODBoneIndex].GetRotation().Inverse() * Input[LODBoneIndex].GetRotation();
76   Вызывает Input[LODBoneIndex].SetRotation(LocalSpaceRotation)
```

<a id="sym-336847"></a>

## UE::UAF::ConvertPoseLocalToMeshRotationTranslation

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 80 · function

```
void UE::UAF::ConvertPoseLocalToMeshRotationTranslation(const FTransformArrayAoSView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

AST · строки 80–93

```
83 Объявляет — const int32 NumLODBoneIndexes = LODBoneIndexToParentLODBoneIndexMap.Num();
85 Цикл — for (int32 LODBoneIndex = 1; LODBoneIndex < NumLODBoneIndexes; ++LODBoneIndex)
87   Объявляет — const FBoneIndexType ParentLODBoneIndex = LODBoneIndexToParentLODBoneIndexMap[LODBoneIndex];
88   Объявляет — const FQuat MeshSpaceRotation = Input[ParentLODBoneIndex].GetRotation() * Input[LODBoneIndex].GetRotation();
89   Объявляет — const FVector MeshSpaceTranslation = Input[ParentLODBoneIndex].GetTranslation() + Input[ParentLODBoneIndex].GetRotation().RotateVector(Input[LODBoneIndex].GetTranslation());
90   Вызывает Input[LODBoneIndex].SetRotation(MeshSpaceRotation)
91   Вызывает Input[LODBoneIndex].SetTranslation(MeshSpaceTranslation)
```

<a id="sym-336848"></a>

## UE::UAF::ConvertPoseMeshToLocalRotationTranslation

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 95 · function

```
void UE::UAF::ConvertPoseMeshToLocalRotationTranslation(const FTransformArrayAoSView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

AST · строки 95–109

```
98 Объявляет — const int32 NumLODBoneIndexes = LODBoneIndexToParentLODBoneIndexMap.Num();
100 Цикл — for (int32 LODBoneIndex = NumLODBoneIndexes - 1; LODBoneIndex > 0; --LODBoneIndex)
102   Объявляет — const FBoneIndexType ParentLODBoneIndex = LODBoneIndexToParentLODBoneIndexMap[LODBoneIndex];
103   Объявляет — const FQuat LocalSpaceRotation = Input[ParentLODBoneIndex].GetRotation().Inverse() * Input[LODBoneIndex].GetRotation();
104   Объявляет — FVector LocalSpaceTranslation = Input[LODBoneIndex].GetTranslation() - Input[ParentLODBoneIndex].GetTranslation();
105   Записывает в LocalSpaceTranslation значение Input[ParentLODBoneIndex].GetRotation().UnrotateVector(LocalSpaceTranslation)
106   Вызывает Input[LODBoneIndex].SetRotation(LocalSpaceRotation)
107   Вызывает Input[LODBoneIndex].SetTranslation(LocalSpaceTranslation)
```

<a id="sym-336849"></a>

## UE::UAF::BlendWithIdentityAndAccumulate

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 111 · function

```
void UE::UAF::BlendWithIdentityAndAccumulate(const FTransformArrayAoSView & Base,const FTransformArrayAoSConstView & Additive,const float BlendWeight)
```

AST · строки 111–122

```
113 Объявляет — const ScalarRegister VBlendWeight(BlendWeight);
114 Объявляет — const int32 NumTransforms = Base.Num();
116 Вызывает check(Additive.Num() >= NumTransforms)
118 Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
120   Вызывает FTransform::BlendFromIdentityAndAccumulate(Base[TransformIndex], Additive[TransformIndex], VBlendWeight)
```

<a id="sym-336850"></a>

## UE::UAF::BlendWithIdentityAndAccumulateMesh

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 124 · function

```
void UE::UAF::BlendWithIdentityAndAccumulateMesh(const FTransformArrayAoSView & Base,const FTransformArrayAoSConstView & Additive,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap,const float BlendWeight)
```

AST · строки 124–134

```
129 Вызывает ConvertPoseLocalToMeshRotation(Base, LODBoneIndexToParentLODBoneIndexMap)
131 Вызывает BlendWithIdentityAndAccumulate(Base, Additive, BlendWeight)
133 Вызывает ConvertPoseMeshToLocalRotation(Base, LODBoneIndexToParentLODBoneIndexMap)
```

<a id="sym-336851"></a>

## UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeight

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 136 · function

```
void UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeight(const FTransformArrayAoSView & Base,const FTransformArrayAoSConstView & Additive,const TArrayView<const int32> & TransformIndexToWeightIndexMap,const TArrayView<float> BoneWeights,const float DefaultBlendWeight)
```

AST · строки 136–151

```
139 Объявляет — const int32 NumTransforms = Base.Num();
140 Объявляет — const ScalarRegister VDefaultBlendWeight(DefaultBlendWeight);
142 Вызывает check(Additive.Num() >= NumTransforms)
143 Вызывает check(TransformIndexToWeightIndexMap.Num() >= NumTransforms)
145 Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
147   Объявляет — const int32 PerTransformIndex = TransformIndexToWeightIndexMap[TransformIndex];
148   Объявляет — const ScalarRegister VBlendWeight = BoneWeights.IsValidIndex(PerTransformIndex) ? ScalarRegister(BoneWeights[PerTransformIndex]) : VDefaultBlendWeight;
149   Вызывает FTransform::BlendFromIdentityAndAccumulate(Base[TransformIndex], Additive[TransformIndex], VBlendWeight)
```

<a id="sym-336852"></a>

## UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeightMesh

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 153 · function

```
void UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeightMesh(const FTransformArrayAoSView & Base,const FTransformArrayAoSConstView & Additive,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap,const TArrayView<const int32> & TransformIndexToWeightIndexMap,const TArrayView<float> BoneWeights,const float DefaultBlendWeight)
```

AST · строки 153–162

```
157 Вызывает ConvertPoseLocalToMeshRotation(Base, LODBoneIndexToParentLODBoneIndexMap)
159 Вызывает BlendWithIdentityAndAccumulatePerBoneWeight(Base, Additive, TransformIndexToWeightIndexMap, BoneWeights, DefaultBlendWeight)
161 Вызывает ConvertPoseMeshToLocalRotation(Base, LODBoneIndexToParentLODBoneIndexMap)
```

<a id="sym-336853"></a>

## UE::UAF::BlendOverwriteWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 164 · function

```
void UE::UAF::BlendOverwriteWithScale(const FTransformArrayAoSView & Dest,const FTransformArrayAoSConstView & Source,const float ScaleWeight)
```

AST · строки 164–175

```
166 Объявляет — const ScalarRegister VScaleWeight(ScaleWeight);
167 Объявляет — const int32 NumTransforms = Source.Num();
169 Вызывает check(Dest.Num() >= NumTransforms)
171 Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
173   Записывает в Dest[TransformIndex] значение Source[TransformIndex] * VScaleWeight
```

<a id="sym-336854"></a>

## UE::UAF::BlendAddWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 177 · function

```
void UE::UAF::BlendAddWithScale(const FTransformArrayAoSView & Dest,const FTransformArrayAoSConstView & Source,const float ScaleWeight)
```

AST · строки 177–188

```
179 Объявляет — const ScalarRegister VScaleWeight(ScaleWeight);
180 Объявляет — const int32 NumTransforms = Source.Num();
182 Вызывает check(Dest.Num() >= NumTransforms)
184 Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
186   Вызывает Dest[TransformIndex].AccumulateWithShortestRotation(Source[TransformIndex], VScaleWeight)
```

<a id="sym-336855"></a>

## UE::UAF::BlendOverwritePerBoneWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 190 · function

```
void UE::UAF::BlendOverwritePerBoneWithScale(const FTransformArrayAoSView & Dest,const FTransformArrayAoSConstView & Source,const TArrayView<const int32> & LODBoneIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultScaleWeight,const bool bInvert)
```

AST · строки 190–217

```
194 Объявляет — const ScalarRegister VDefaultScaleWeight(DefaultScaleWeight);
195 Объявляет — const int32 NumTransforms = Source.Num();
197 Вызывает check(Dest.Num() >= NumTransforms)
199 Если (bInvert)
201   Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumTransforms; ++LODBoneIndex)
203     Объявляет — const int32 PerBoneIndex = LODBoneIndexToWeightIndexMap[LODBoneIndex];
204     Объявляет — const ScalarRegister VScaleWeight = BoneWeights.IsValidIndex(PerBoneIndex) ? ScalarRegister(1.0f - BoneWeights[PerBoneIndex]) : VDefaultScaleWeight;
205     Записывает в Dest[LODBoneIndex] значение Source[LODBoneIndex] * VScaleWeight
208 Иначе
210   Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumTransforms; ++LODBoneIndex)
212     Объявляет — const int32 PerBoneIndex = LODBoneIndexToWeightIndexMap[LODBoneIndex];
213     Объявляет — const ScalarRegister VScaleWeight = BoneWeights.IsValidIndex(PerBoneIndex) ? ScalarRegister(BoneWeights[PerBoneIndex]) : VDefaultScaleWeight;
214     Записывает в Dest[LODBoneIndex] значение Source[LODBoneIndex] * VScaleWeight
```

<a id="sym-336856"></a>

## UE::UAF::BlendAddPerBoneWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 219 · function

```
void UE::UAF::BlendAddPerBoneWithScale(const FTransformArrayAoSView & Dest,const FTransformArrayAoSConstView & Source,const TArrayView<const int32> & LODBoneIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultScaleWeight)
```

AST · строки 219–234

```
223 Объявляет — const ScalarRegister VDefaultScaleWeight(DefaultScaleWeight);
224 Объявляет — const int32 NumTransforms = Source.Num();
226 Вызывает check(Dest.Num() >= NumTransforms)
228 Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumTransforms; ++LODBoneIndex)
230   Объявляет — const int32 PerBoneIndex = LODBoneIndexToWeightIndexMap[LODBoneIndex];
231   Объявляет — const ScalarRegister VScaleWeight = BoneWeights.IsValidIndex(PerBoneIndex) ? ScalarRegister(BoneWeights[PerBoneIndex]) : VDefaultScaleWeight;
232   Вызывает Dest[LODBoneIndex].AccumulateWithShortestRotation(Source[LODBoneIndex], VScaleWeight)
```

<a id="sym-336857"></a>

## UE::UAF::ConvertToAdditive

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_AoS.cpp, строка 236 · function

```
void UE::UAF::ConvertToAdditive(const FTransformArrayAoSConstView & Input,const FTransformArrayAoSConstView & Base,const FTransformArrayAoSView & Output)
```

AST · строки 236–258

```
238 Объявляет — const int32 NumTransforms = Input.Num();
239 Вызывает check(Base.Num() == NumTransforms)
240 Вызывает check(Output.Num() == NumTransforms)
242 Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
244   Объявляет — const FTransform& InputTransform = Input[TransformIndex];
245   Объявляет — const FTransform& BaseTransform = Base[TransformIndex];
246   Объявляет — FTransform& OutTransform = Output[TransformIndex];
248   Вызывает OutTransform.SetRotation(InputTransform.GetRotation() * BaseTransform.GetRotation().Inverse())
249   Вызывает OutTransform.SetTranslation(InputTransform.GetTranslation() - BaseTransform.GetTranslation())
254   Вызывает OutTransform.SetScale3D(InputTransform.GetScale3D() * FTransform::GetSafeScaleReciprocal(BaseTransform.GetScale3D()) -1.0f)
256   Вызывает OutTransform.NormalizeRotation()
```

<a id="sym-336858"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 7 · prototype

```
DEFINE_STAT(STAT_AnimNext_CopyTransforms_SoA)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336859"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 8 · prototype

```
DEFINE_STAT(STAT_AnimNext_NormalizeRotations_SoA)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336860"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 9 · prototype

```
DEFINE_STAT(STAT_AnimNext_BlendOverwrite_SoA)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336861"></a>

## DEFINE_STAT

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 10 · prototype

```
DEFINE_STAT(STAT_AnimNext_BlendAccumulate_SoA)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-336862"></a>

## UE::UAF::SetIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 14 · function

```
void UE::UAF::SetIdentity(const FTransformArraySoAView & Dest,bool bIsAdditive)
```

AST · строки 14–18

```
16 Объявляет — const int32 NumTransforms = Dest.Num();
17 Вызывает SetIdentity(Dest, bIsAdditive, /*StartIndex=*/0, NumTransforms)
```

<a id="sym-336863"></a>

## UE::UAF::SetIdentity

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 50 · function

```
void UE::UAF::SetIdentity(const FTransformArraySoAView & Dest,bool bIsAdditive,int32 StartIndex,int32 NumTransformsToSet)
```

AST · строки 50–70

```
52 Объявляет — const int EndIndex = StartIndex + NumTransformsToSet;
54 Вызывает check((StartIndex + NumTransformsToSet) <= Dest.Num())
55 Вызывает check(StartIndex >= 0 && StartIndex <= Dest.Num())
56 Вызывает check(EndIndex <= Dest.Num())
58 Объявляет — const FTransform& Identity = bIsAdditive ? TransformAdditiveIdentity : FTransform::Identity;
60 Объявляет — const FVector IdentityTranslation = Identity.GetTranslation();
61 Объявляет — const FQuat IdentityRotation = Identity.GetRotation();
62 Объявляет — const FVector IdentityScale3D = Identity.GetScale3D();
64 Цикл — for (int32 TransformIndex = StartIndex; TransformIndex < EndIndex; ++TransformIndex)
66   Записывает в Dest.Translations[TransformIndex] значение IdentityTranslation
67   Записывает в Dest.Rotations[TransformIndex] значение IdentityRotation
68   Записывает в Dest.Scales3D[TransformIndex] значение IdentityScale3D
```

<a id="sym-336864"></a>

## UE::UAF::CopyTransforms

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 72 · function

```
void UE::UAF::CopyTransforms(const FTransformArraySoAView & Dest,const FTransformArraySoAConstView & Source,int32 StartIndex,int32 NumToCopy)
```

AST с фрагментами · строки 72–132

```
74 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_CopyTransforms_SoA)
76 Объявляет — const int32 NumTransforms = Dest.Num();
77 Объявляет — const int32 EndIndex = NumToCopy >= 0 ? (StartIndex + NumToCopy) : NumTransforms;
79 Вызывает check((StartIndex + NumToCopy) <= NumTransforms)
80 Вызывает check(StartIndex >= 0 && StartIndex <= NumTransforms)
81 Вызывает check(EndIndex <= NumTransforms)
83 Объявляет — const double* RESTRICT SrcRotationPtr = reinterpret_cast<const double*>(Source.Rotations.GetData()) + (StartIndex * 4);
84 Объявляет — const double* RESTRICT SrcRotationEndPtr = reinterpret_cast<const double*>(Source.Rotations.GetData()) + (EndIndex * 4);
85 Объявляет — double* RESTRICT DstRotationPtr = reinterpret_cast<double*>(Dest.Rotations.GetData()) + (StartIndex * 4);
89 Объявляет — const double* RESTRICT SrcTranslationPtr = reinterpret_cast<const double*>(Source.Translations.GetData());
90 Объявляет — double* RESTRICT DstTranslationPtr = reinterpret_cast<double*>(Dest.Translations.GetData());
92 Объявляет — const int64 SrcScaleOffset = reinterpret_cast<const double*>(Source.Scales3D.GetData()) - SrcTranslationPtr;
93 Объявляет — const int64 DstScaleOffset = reinterpret_cast<double*>(Dest.Scales3D.GetData()) - DstTranslationPtr;
95 Обновляет SrcTranslationPtr операцией += с StartIndex * 3
96 Обновляет DstTranslationPtr операцией += с StartIndex * 3
104 Объявляет — const double* RESTRICT SrcRotationLastPtr = SrcRotationEndPtr - 4;
105 Цикл с условием — while (SrcRotationPtr < SrcRotationLastPtr)
107   Объявляет — VectorRegister4Double Rotation = VectorLoadAligned(SrcRotationPtr);
108   Объявляет — VectorRegister4Double Translation = VectorLoad(SrcTranslationPtr);
109   Объявляет — VectorRegister4Double Scale = VectorLoad(SrcTranslationPtr + SrcScaleOffset);
111   Вызывает VectorStoreAligned(Rotation, DstRotationPtr)
112   Вызывает VectorStore(Translation, DstTranslationPtr)
113   Вызывает VectorStore(Scale, DstTranslationPtr + DstScaleOffset)
115   Обновляет SrcRotationPtr операцией += с 4
116   Обновляет SrcTranslationPtr операцией += с 3
117   Обновляет DstRotationPtr операцией += с 4
118   Обновляет DstTranslationPtr операцией += с 3
122 Если (SrcRotationPtr < SrcRotationEndPtr)
124   Объявляет — VectorRegister4Double Rotation = VectorLoadAligned(SrcRotationPtr);
125   Объявляет — VectorRegister4Double Translation = VectorLoad(SrcTranslationPtr);
126   Объявляет — VectorRegister4Double Scale = VectorLoad(SrcTranslationPtr + SrcScaleOffset);
128   Вызывает VectorStoreAligned(Rotation, DstRotationPtr)
129   Вызывает VectorStoreFloat3(Translation, DstTranslationPtr)
130   Вызывает VectorStoreFloat3(Scale, DstTranslationPtr + DstScaleOffset)
```

<a id="sym-336865"></a>

## UE::UAF::NormalizeRotations

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 134 · function

```
void UE::UAF::NormalizeRotations(const FTransformArraySoAView & Input)
```

AST · строки 134–144

```
136 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_NormalizeRotations_SoA)
138 Объявляет — const int32 NumTransforms = Input.Num();
140 Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
142   Вызывает Input.Rotations[TransformIndex].Normalize()
```

<a id="sym-336866"></a>

## UE::UAF::ConvertPoseLocalToMeshRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 146 · function

```
void UE::UAF::ConvertPoseLocalToMeshRotation(const FTransformArraySoAView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

AST · строки 146–156

```
148 Объявляет — const int32 NumLODBoneIndexes = LODBoneIndexToParentLODBoneIndexMap.Num();
150 Цикл — for (int32 LODBoneIndex = 1; LODBoneIndex < NumLODBoneIndexes; ++LODBoneIndex)
152   Объявляет — const FBoneIndexType ParentLODBoneIndex = LODBoneIndexToParentLODBoneIndexMap[LODBoneIndex];
153   Объявляет — const FQuat MeshSpaceRotation = Input[ParentLODBoneIndex].GetRotation() * Input[LODBoneIndex].GetRotation();
154   Записывает в Input.Rotations[LODBoneIndex] значение MeshSpaceRotation
```

<a id="sym-336867"></a>

## UE::UAF::ConvertPoseMeshToLocalRotation

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 158 · function

```
void UE::UAF::ConvertPoseMeshToLocalRotation(const FTransformArraySoAView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

AST · строки 158–168

```
160 Объявляет — const int32 NumLODBoneIndexes = LODBoneIndexToParentLODBoneIndexMap.Num();
162 Цикл — for (int32 LODBoneIndex = NumLODBoneIndexes - 1; LODBoneIndex > 0; --LODBoneIndex)
164   Объявляет — const FBoneIndexType ParentLODBoneIndex = LODBoneIndexToParentLODBoneIndexMap[LODBoneIndex];
165   Объявляет — const FQuat LocalSpaceRotation = Input[ParentLODBoneIndex].GetRotation().Inverse() * Input[LODBoneIndex].GetRotation();
166   Записывает в Input.Rotations[LODBoneIndex] значение LocalSpaceRotation
```

<a id="sym-336868"></a>

## UE::UAF::ConvertPoseLocalToMeshRotationTranslation

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 170 · function

```
void UE::UAF::ConvertPoseLocalToMeshRotationTranslation(const FTransformArraySoAView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

AST · строки 170–182

```
172 Объявляет — const int32 NumLODBoneIndexes = LODBoneIndexToParentLODBoneIndexMap.Num();
174 Цикл — for (int32 LODBoneIndex = 1; LODBoneIndex < NumLODBoneIndexes; ++LODBoneIndex)
176   Объявляет — const FBoneIndexType ParentLODBoneIndex = LODBoneIndexToParentLODBoneIndexMap[LODBoneIndex];
177   Объявляет — const FQuat MeshSpaceRotation = Input[ParentLODBoneIndex].GetRotation() * Input[LODBoneIndex].GetRotation();
178   Объявляет — const FVector MeshSpaceTranslation = Input[ParentLODBoneIndex].GetTranslation() + Input[ParentLODBoneIndex].GetRotation().RotateVector(Input[LODBoneIndex].GetTranslation());
179   Записывает в Input.Rotations[LODBoneIndex] значение MeshSpaceRotation
180   Записывает в Input.Translations[LODBoneIndex] значение MeshSpaceTranslation
```

<a id="sym-336869"></a>

## UE::UAF::ConvertPoseMeshToLocalRotationTranslation

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 184 · function

```
void UE::UAF::ConvertPoseMeshToLocalRotationTranslation(const FTransformArraySoAView & Input,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap)
```

AST · строки 184–196

```
186 Объявляет — const int32 NumLODBoneIndexes = LODBoneIndexToParentLODBoneIndexMap.Num();
188 Цикл — for (int32 LODBoneIndex = NumLODBoneIndexes - 1; LODBoneIndex > 0; --LODBoneIndex)
190   Объявляет — const FBoneIndexType ParentLODBoneIndex = LODBoneIndexToParentLODBoneIndexMap[LODBoneIndex];
191   Объявляет — const FQuat LocalSpaceRotation = Input[ParentLODBoneIndex].GetRotation().Inverse() * Input[LODBoneIndex].GetRotation();
192   Записывает в Input.Rotations[LODBoneIndex] значение LocalSpaceRotation
193   Обновляет Input.Translations[LODBoneIndex] операцией -= с Input[ParentLODBoneIndex].GetTranslation()
194   Записывает в Input.Translations[LODBoneIndex] значение Input[ParentLODBoneIndex].GetRotation().UnrotateVector(Input[LODBoneIndex].GetTranslation())
```

<a id="sym-336870"></a>

## UE::UAF::BlendWithIdentityAndAccumulate

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 198 · function

```
void UE::UAF::BlendWithIdentityAndAccumulate(const FTransformArraySoAView & Base,const FTransformArraySoAConstView & Additive,const float BlendWeight)
```

AST · строки 198–246

```
200 Объявляет — const int32 NumTransforms = Base.Num();
202 Вызывает check(Additive.Num() >= NumTransforms)
204 Операция — using TransformVectorRegister = FTransform::TransformVectorRegister;
206 Объявляет — const TransformVectorRegister VBlendWeight(ScalarRegister(BlendWeight).Value);
207 Объявляет — const TransformVectorRegister Zero = VectorZero();
208 Объявляет — const TransformVectorRegister Const0001 = GlobalVectorConstants::Float0001;
209 Объявляет — const TransformVectorRegister ConstNegative0001 = VectorSubtract(Zero, Const0001);
210 Объявляет — const TransformVectorRegister VOneMinusAlpha = VectorSubtract(VectorOne(), VBlendWeight);
211 Объявляет — const TransformVectorRegister DefaultScale = GlobalVectorConstants::Float1110;
213 Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
221   Объявляет — const TransformVectorRegister RotationB = VectorLoadAligned(&Additive.Rotations[TransformIndex]);
223   Объявляет — const TransformVectorRegister QuatRotationDirMask = VectorCompareGE(RotationB, Zero);
224   Объявляет — const TransformVectorRegister BiasTimesA = VectorSelect(QuatRotationDirMask, Const0001, ConstNegative0001);
225   Объявляет — const TransformVectorRegister RotateBTimesWeight = VectorMultiply(RotationB, VBlendWeight);
226   Объявляет — const TransformVectorRegister UnnormalizedRotation = VectorMultiplyAdd(BiasTimesA, VOneMinusAlpha, RotateBTimesWeight);
229   Объявляет — const TransformVectorRegister BlendedRotation = VectorNormalizeSafe(UnnormalizedRotation, Const0001);
232   Записывает в Base.Rotations[TransformIndex] значение FQuat::MakeFromVectorRegister(VectorQuaternionMultiply2(BlendedRotation, VectorLoadAligned(&Base.Rotations[TransformIndex])))
237   Объявляет — const TransformVectorRegister BlendedTranslation = FMath::Lerp<TransformVectorRegister>(Zero, VectorLoadFloat3_W0(&Additive.Translations[TransformIndex]), VBlendWeight);
238   Объявляет — const TransformVectorRegister BlendedScale3D = FMath::Lerp<TransformVectorRegister>(Zero, VectorLoadFloat3_W0(&Additive.Scales3D[TransformIndex]), VBlendWeight);
243   Вызывает VectorStoreFloat3(VectorAdd(VectorLoadFloat3_W0(&Base.Translations[TransformIndex]), BlendedTranslation), &Base.Translations[TransformIndex])
244   Вызывает VectorStoreFloat3(VectorMultiply(VectorLoadFloat3_W0(&Base.Scales3D[TransformIndex]), VectorAdd(DefaultScale, BlendedScale3D)), &Base.Scales3D[TransformIndex])
```

<a id="sym-336871"></a>

## UE::UAF::BlendWithIdentityAndAccumulateMesh

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 248 · function

```
void UE::UAF::BlendWithIdentityAndAccumulateMesh(const FTransformArraySoAView & Base,const FTransformArraySoAConstView & Additive,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap,const float BlendWeight)
```

AST · строки 248–258

```
253 Вызывает ConvertPoseLocalToMeshRotation(Base, LODBoneIndexToParentLODBoneIndexMap)
255 Вызывает BlendWithIdentityAndAccumulate(Base, Additive, BlendWeight)
257 Вызывает ConvertPoseMeshToLocalRotation(Base, LODBoneIndexToParentLODBoneIndexMap)
```

<a id="sym-336872"></a>

## UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeight

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 260 · function

```
void UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeight(const FTransformArraySoAView & Base,const FTransformArraySoAConstView & Additive,const TArrayView<const int32> & TransformIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultBlendWeight)
```

AST · строки 260–314

```
263 Объявляет — const int32 NumTransforms = Base.Num();
265 Вызывает check(Additive.Num() >= NumTransforms)
266 Вызывает check(TransformIndexToWeightIndexMap.Num() >= NumTransforms)
268 Операция — using TransformVectorRegister = FTransform::TransformVectorRegister;
270 Объявляет — const TransformVectorRegister Zero = VectorZero();
271 Объявляет — const TransformVectorRegister Const0001 = GlobalVectorConstants::Float0001;
272 Объявляет — const TransformVectorRegister ConstNegative0001 = VectorSubtract(Zero, Const0001);
273 Объявляет — const TransformVectorRegister DefaultScale = GlobalVectorConstants::Float1110;
275 Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
277   Объявляет — const int32 PerTransformIndex = TransformIndexToWeightIndexMap[TransformIndex];
278   Объявляет — const float ScaleWeight = BoneWeights.IsValidIndex(PerTransformIndex) ? BoneWeights[PerTransformIndex] : DefaultBlendWeight;
280   Объявляет — const TransformVectorRegister VBlendWeight(ScalarRegister(ScaleWeight).Value);
281   Объявляет — const TransformVectorRegister VOneMinusAlpha = VectorSubtract(VectorOne(), VBlendWeight);
289   Объявляет — const TransformVectorRegister RotationB = VectorLoadAligned(&Additive.Rotations[TransformIndex]);
291   Объявляет — const TransformVectorRegister QuatRotationDirMask = VectorCompareGE(RotationB, Zero);
292   Объявляет — const TransformVectorRegister BiasTimesA = VectorSelect(QuatRotationDirMask, Const0001, ConstNegative0001);
293   Объявляет — const TransformVectorRegister RotateBTimesWeight = VectorMultiply(RotationB, VBlendWeight);
294   Объявляет — const TransformVectorRegister UnnormalizedRotation = VectorMultiplyAdd(BiasTimesA, VOneMinusAlpha, RotateBTimesWeight);
297   Объявляет — const TransformVectorRegister BlendedRotation = VectorNormalizeSafe(UnnormalizedRotation, Const0001);
300   Записывает в Base.Rotations[TransformIndex] значение FQuat::MakeFromVectorRegister(VectorQuaternionMultiply2(BlendedRotation, VectorLoadAligned(&Base.Rotations[TransformIndex])))
305   Объявляет — const TransformVectorRegister BlendedTranslation = FMath::Lerp<TransformVectorRegister>(Zero, VectorLoadFloat3_W0(&Additive.Translations[TransformIndex]), VBlendWeight);
306   Объявляет — const TransformVectorRegister BlendedScale3D = FMath::Lerp<TransformVectorRegister>(Zero, VectorLoadFloat3_W0(&Additive.Scales3D[TransformIndex]), VBlendWeight);
311   Вызывает VectorStoreFloat3(VectorAdd(VectorLoadFloat3_W0(&Base.Translations[TransformIndex]), BlendedTranslation), &Base.Translations[TransformIndex])
312   Вызывает VectorStoreFloat3(VectorMultiply(VectorLoadFloat3_W0(&Base.Scales3D[TransformIndex]), VectorAdd(DefaultScale, BlendedScale3D)), &Base.Scales3D[TransformIndex])
```

<a id="sym-336873"></a>

## UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeightMesh

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 316 · function

```
void UE::UAF::BlendWithIdentityAndAccumulatePerBoneWeightMesh(const FTransformArraySoAView & Base,const FTransformArraySoAConstView & Additive,const TArrayView<const FBoneIndexType> & LODBoneIndexToParentLODBoneIndexMap,const TArrayView<const int32> & TransformIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultBlendWeight)
```

AST · строки 316–326

```
321 Вызывает ConvertPoseLocalToMeshRotation(Base, LODBoneIndexToParentLODBoneIndexMap)
323 Вызывает BlendWithIdentityAndAccumulatePerBoneWeight(Base, Additive, TransformIndexToWeightIndexMap, BoneWeights, DefaultBlendWeight)
325 Вызывает ConvertPoseMeshToLocalRotation(Base, LODBoneIndexToParentLODBoneIndexMap)
```

<a id="sym-336874"></a>

## UE::UAF::BlendOverwriteWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 328 · function

```
void UE::UAF::BlendOverwriteWithScale(const FTransformArraySoAView & Dest,const FTransformArraySoAConstView & Source,const float ScaleWeight)
```

AST · строки 328–342

```
330 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_BlendOverwrite_SoA)
332 Объявляет — const int32 NumTransforms = Source.Num();
334 Вызывает check(Dest.Num() >= NumTransforms)
336 Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
338   Записывает в Dest.Translations[TransformIndex] значение Source.Translations[TransformIndex] * ScaleWeight
339   Записывает в Dest.Rotations[TransformIndex] значение Source.Rotations[TransformIndex] * ScaleWeight
340   Записывает в Dest.Scales3D[TransformIndex] значение Source.Scales3D[TransformIndex] * ScaleWeight
```

<a id="sym-336875"></a>

## UE::UAF::BlendAddWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 344 · function

```
void UE::UAF::BlendAddWithScale(const FTransformArraySoAView & Dest,const FTransformArraySoAConstView & Source,const float ScaleWeight)
```

AST · строки 344–378

```
346 Вызывает SCOPE_CYCLE_COUNTER(STAT_AnimNext_BlendAccumulate_SoA)
348 Объявляет — const int32 NumTransforms = Source.Num();
350 Вызывает check(Dest.Num() >= NumTransforms)
352 Операция — using QuatVectorRegister = FQuat::QuatVectorRegister;
353 Объявляет — const QuatVectorRegister Zero = VectorZero();
354 Объявляет — const ScalarRegister VScaleWeight(ScaleWeight);
356 Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
358   Объявляет — const QuatVectorRegister SourceRotation = VectorLoadAligned(&Source.Rotations[TransformIndex]);
359   Объявляет — const QuatVectorRegister DestRotation = VectorLoadAligned(&Dest.Rotations[TransformIndex]);
361   Объявляет — const QuatVectorRegister BlendedRotation = VectorMultiply(SourceRotation, VScaleWeight);
368   Объявляет — const QuatVectorRegister RotationDot = VectorDot4(DestRotation, BlendedRotation);
369   Объявляет — const QuatVectorRegister QuatRotationDirMask = VectorCompareGE(RotationDot, Zero);
370   Объявляет — const QuatVectorRegister NegativeB = VectorSubtract(Zero, BlendedRotation);
371   Объявляет — const QuatVectorRegister BiasTimesB = VectorSelect(QuatRotationDirMask, BlendedRotation, NegativeB);
373   Записывает в Dest.Rotations[TransformIndex] значение FQuat::MakeFromVectorRegister(VectorAdd(DestRotation, BiasTimesB))
375   Обновляет Dest.Translations[TransformIndex] операцией += с Source.Translations[TransformIndex] * ScaleWeight
376   Обновляет Dest.Scales3D[TransformIndex] операцией += с Source.Scales3D[TransformIndex] * ScaleWeight
```

<a id="sym-336876"></a>

## UE::UAF::BlendOverwritePerBoneWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 380 · function

```
void UE::UAF::BlendOverwritePerBoneWithScale(const FTransformArraySoAView & Dest,const FTransformArraySoAConstView & Source,const TArrayView<const int32> & LODBoneIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultScaleWeight,const bool bInvert)
```

AST · строки 380–412

```
384 Объявляет — const int32 NumTransforms = Source.Num();
386 Вызывает check(Dest.Num() >= NumTransforms)
388 Если (bInvert)
390   Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumTransforms; ++LODBoneIndex)
392     Объявляет — const int32 PerBoneIndex = LODBoneIndexToWeightIndexMap[LODBoneIndex];
393     Объявляет — const float ScaleWeight = BoneWeights.IsValidIndex(PerBoneIndex) ? (1.0f - BoneWeights[PerBoneIndex]) : DefaultScaleWeight;
395     Записывает в Dest.Translations[LODBoneIndex] значение Source.Translations[LODBoneIndex] * ScaleWeight
396     Записывает в Dest.Rotations[LODBoneIndex] значение Source.Rotations[LODBoneIndex] * ScaleWeight
397     Записывает в Dest.Scales3D[LODBoneIndex] значение Source.Scales3D[LODBoneIndex] * ScaleWeight
400 Иначе
402   Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumTransforms; ++LODBoneIndex)
404     Объявляет — const int32 PerBoneIndex = LODBoneIndexToWeightIndexMap[LODBoneIndex];
405     Объявляет — const float ScaleWeight = BoneWeights.IsValidIndex(PerBoneIndex) ? BoneWeights[PerBoneIndex] : DefaultScaleWeight;
407     Записывает в Dest.Translations[LODBoneIndex] значение Source.Translations[LODBoneIndex] * ScaleWeight
408     Записывает в Dest.Rotations[LODBoneIndex] значение Source.Rotations[LODBoneIndex] * ScaleWeight
409     Записывает в Dest.Scales3D[LODBoneIndex] значение Source.Scales3D[LODBoneIndex] * ScaleWeight
```

<a id="sym-336877"></a>

## UE::UAF::BlendAddPerBoneWithScale

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 414 · function

```
void UE::UAF::BlendAddPerBoneWithScale(const FTransformArraySoAView & Dest,const FTransformArraySoAConstView & Source,const TArrayView<const int32> & LODBoneIndexToWeightIndexMap,const TArrayView<const float> & BoneWeights,const float DefaultScaleWeight)
```

AST · строки 414–451

```
418 Объявляет — const int32 NumTransforms = Source.Num();
420 Вызывает check(Dest.Num() >= NumTransforms)
422 Операция — using QuatVectorRegister = FQuat::QuatVectorRegister;
423 Объявляет — const QuatVectorRegister Zero = VectorZero();
425 Цикл — for (int32 LODBoneIndex = 0; LODBoneIndex < NumTransforms; ++LODBoneIndex)
427   Объявляет — const int32 PerBoneIndex = LODBoneIndexToWeightIndexMap[LODBoneIndex];
428   Объявляет — const float ScaleWeight = BoneWeights.IsValidIndex(PerBoneIndex) ? BoneWeights[PerBoneIndex] : DefaultScaleWeight;
429   Объявляет — const ScalarRegister VScaleWeight(ScaleWeight);
431   Объявляет — const QuatVectorRegister SourceRotation = VectorLoadAligned(&Source.Rotations[LODBoneIndex]);
432   Объявляет — const QuatVectorRegister DestRotation = VectorLoadAligned(&Dest.Rotations[LODBoneIndex]);
434   Объявляет — const QuatVectorRegister BlendedRotation = VectorMultiply(SourceRotation, VScaleWeight);
441   Объявляет — const QuatVectorRegister RotationDot = VectorDot4(DestRotation, BlendedRotation);
442   Объявляет — const QuatVectorRegister QuatRotationDirMask = VectorCompareGE(RotationDot, Zero);
443   Объявляет — const QuatVectorRegister NegativeB = VectorSubtract(Zero, BlendedRotation);
444   Объявляет — const QuatVectorRegister BiasTimesB = VectorSelect(QuatRotationDirMask, BlendedRotation, NegativeB);
446   Записывает в Dest.Rotations[LODBoneIndex] значение FQuat::MakeFromVectorRegister(VectorAdd(DestRotation, BiasTimesB))
448   Обновляет Dest.Translations[LODBoneIndex] операцией += с Source.Translations[LODBoneIndex] * ScaleWeight
449   Обновляет Dest.Scales3D[LODBoneIndex] операцией += с Source.Scales3D[LODBoneIndex] * ScaleWeight
```

<a id="sym-336878"></a>

## UE::UAF::ConvertToAdditive

Plugins/Experimental/UAF/UAF/Source/UAF/Private/TransformArrayOperations_SoA.cpp, строка 453 · function

```
void UE::UAF::ConvertToAdditive(const FTransformArraySoAConstView & Input,const FTransformArraySoAConstView & Base,const FTransformArraySoAView & Output)
```

AST · строки 453–471

```
455 Объявляет — const int32 NumTransforms = Input.Num();
456 Вызывает check(Base.Num() == NumTransforms)
457 Вызывает check(Output.Num() == NumTransforms)
459 Цикл — for (int32 TransformIndex = 0; TransformIndex < NumTransforms; ++TransformIndex)
461   Записывает в Output.Rotations[TransformIndex] значение Input[TransformIndex].GetRotation() * Base[TransformIndex].GetRotation().Inverse()
462   Записывает в Output.Translations[TransformIndex] значение Input[TransformIndex].GetTranslation() - Base[TransformIndex].GetTranslation()
467   Записывает в Output.Scales3D[TransformIndex] значение Input[TransformIndex].GetScale3D() * FTransform::GetSafeScaleReciprocal(Base[TransformIndex].GetScale3D()) -1.0f
469   Вызывает Output.Rotations[TransformIndex].Normalize()
```

<a id="sym-336879"></a>

## UAbstractSkeletonLabelBinding::BindBoneToLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 9 · function

```
bool UAbstractSkeletonLabelBinding::BindBoneToLabel(const TObjectPtr<const UAbstractSkeletonLabelCollection> InCollection,const FName BoneName,const FName Label)
```

AST · строки 9–24

```
11 Если (!IsLabelBound(InCollection, BoneName))
13   Объявляет — FAbstractSkeleton_LabelBinding& NewBinding = LabelBindings.AddDefaulted_GetRef();
14   Записывает в NewBinding.BoneName значение BoneName
15   Записывает в NewBinding.Label значение Label
16   Записывает в NewBinding.SourceCollection значение InCollection
18   Возвращает true
20 Иначе
22   Возвращает false
```

<a id="sym-336880"></a>

## UAbstractSkeletonLabelBinding::UnbindBoneFromLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 26 · function

```
bool UAbstractSkeletonLabelBinding::UnbindBoneFromLabel(const TObjectPtr<const UAbstractSkeletonLabelCollection> InCollection,const FName BoneName,const FName Label)
```

AST · строки 26–43

```
28 Если (IsLabelBound(InCollection, Label))
30   Объявляет — const int32 BindingIndex = LabelBindings.IndexOfByPredicate([&](const FAbstractSkeleton_LabelBinding& Binding) { return Binding.SourceCollection == InCollection && Binding.BoneName == BoneName && Binding.Label == Label; });
35   Если (ensure(BindingIndex != INDEX_NONE))
37     Вызывает LabelBindings.RemoveAt(BindingIndex)
38     Возвращает true
42 Возвращает false
```

<a id="sym-336881"></a>

## UAbstractSkeletonLabelBinding::UnbindBoneFromLabel::__anon6737ea560102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 31 · function

```
UAbstractSkeletonLabelBinding::UnbindBoneFromLabel::__anon6737ea560102(const FAbstractSkeleton_LabelBinding& Binding)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [&]
32 Возвращает Binding.SourceCollection == InCollection && Binding.BoneName == BoneName && Binding.Label == Label
```

<a id="sym-336882"></a>

## UAbstractSkeletonLabelBinding::AddLabelCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 45 · function

```
bool UAbstractSkeletonLabelBinding::AddLabelCollection(const TObjectPtr<const UAbstractSkeletonLabelCollection> InCollection)
```

AST · строки 45–54

```
47 Если (!LabelCollections.Contains(InCollection))
49   Вызывает LabelCollections.Add(InCollection)
50   Возвращает true
53 Возвращает false
```

<a id="sym-336883"></a>

## UAbstractSkeletonLabelBinding::RemoveLabelCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 56 · function

```
bool UAbstractSkeletonLabelBinding::RemoveLabelCollection(const TObjectPtr<const UAbstractSkeletonLabelCollection> InCollection)
```

AST · строки 56–66

```
58 Вызывает LabelCollections.Remove(InCollection)
60 Вызывает LabelBindings.RemoveAll([InCollection](const FAbstractSkeleton_LabelBinding& InBinding) { return InBinding.SourceCollection == InCollection; })
65 Возвращает true
```

<a id="sym-336884"></a>

## UAbstractSkeletonLabelBinding::RemoveLabelCollection::__anon6737ea560202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 61 · function

```
UAbstractSkeletonLabelBinding::RemoveLabelCollection::__anon6737ea560202(const FAbstractSkeleton_LabelBinding& InBinding)
```

Лямбда AST · строки 61–63

```
60 Захват лямбды — [InCollection]
62 Возвращает InBinding.SourceCollection == InCollection
```

<a id="sym-336885"></a>

## UAbstractSkeletonLabelBinding::SetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 68 · function

```
bool UAbstractSkeletonLabelBinding::SetSkeleton(const TObjectPtr<USkeleton> InSkeleton)
```

AST · строки 68–79

```
70 Если (InSkeleton != Skeleton)
72   Записывает в Skeleton значение InSkeleton
73   Вызывает LabelBindings.Empty()
75   Возвращает true
78 Возвращает false
```

<a id="sym-336886"></a>

## UAbstractSkeletonLabelBinding::IsLabelBound

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 83 · function

```
bool UAbstractSkeletonLabelBinding::IsLabelBound(const TObjectPtr<const UAbstractSkeletonLabelCollection> InCollection,const FName LabelName) const
```

AST · строки 83–89

```
85 Возвращает LabelBindings.ContainsByPredicate([&](const FAbstractSkeleton_LabelBinding& Binding) { return Binding.SourceCollection == InCollection && Binding.Label == LabelName; })
```

<a id="sym-336887"></a>

## UAbstractSkeletonLabelBinding::IsLabelBound::__anon6737ea560302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 86 · function

```
UAbstractSkeletonLabelBinding::IsLabelBound::__anon6737ea560302(const FAbstractSkeleton_LabelBinding& Binding)
```

Лямбда AST · строки 86–88

```
85 Захват лямбды — [&]
87 Возвращает Binding.SourceCollection == InCollection && Binding.Label == LabelName
```

<a id="sym-336888"></a>

## UAbstractSkeletonLabelBinding::GetLabelBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 91 · function

```
FName UAbstractSkeletonLabelBinding::GetLabelBinding(const TObjectPtr<const UAbstractSkeletonLabelCollection> InCollection,const FName LabelName) const
```

AST · строки 91–99

```
93 Объявляет — const int32 BindingIndex = LabelBindings.IndexOfByPredicate([&](const FAbstractSkeleton_LabelBinding& Binding) { return Binding.SourceCollection == InCollection && Binding.Label == LabelName; });
98 Возвращает BindingIndex == INDEX_NONE ? NAME_None : LabelBindings[BindingIndex].BoneName
```

<a id="sym-336889"></a>

## UAbstractSkeletonLabelBinding::GetLabelBinding::__anon6737ea560402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 94 · function

```
UAbstractSkeletonLabelBinding::GetLabelBinding::__anon6737ea560402(const FAbstractSkeleton_LabelBinding& Binding)
```

Лямбда AST · строки 94–96

```
93 Захват лямбды — [&]
95 Возвращает Binding.SourceCollection == InCollection && Binding.Label == LabelName
```

<a id="sym-336890"></a>

## UAbstractSkeletonLabelBinding::GetLabelBindings

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 101 · function

```
TConstArrayView<FAbstractSkeleton_LabelBinding> UAbstractSkeletonLabelBinding::GetLabelBindings() const
```

AST · строки 101–104

```
103 Возвращает LabelBindings
```

<a id="sym-336891"></a>

## UAbstractSkeletonLabelBinding::GetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 106 · function

```
TObjectPtr<USkeleton> UAbstractSkeletonLabelBinding::GetSkeleton() const
```

AST · строки 106–109

```
108 Возвращает Skeleton
```

<a id="sym-336892"></a>

## UAbstractSkeletonLabelBinding::GetLabelCollections

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelBinding.cpp, строка 111 · function

```
TConstArrayView<TObjectPtr<const UAbstractSkeletonLabelCollection>> UAbstractSkeletonLabelBinding::GetLabelCollections() const
```

AST · строки 111–114

```
113 Возвращает LabelCollections
```

<a id="sym-336893"></a>

## UAbstractSkeletonLabelCollection::AddLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelCollection.cpp, строка 9 · function

```
bool UAbstractSkeletonLabelCollection::AddLabel(const FName InLabel)
```

AST · строки 9–20

```
11 Если (!HasLabel(InLabel))
13   Вызывает Labels.Add(InLabel)
14   Возвращает true
16 Иначе
18   Возвращает false
```

<a id="sym-336894"></a>

## UAbstractSkeletonLabelCollection::RenameLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelCollection.cpp, строка 22 · function

```
bool UAbstractSkeletonLabelCollection::RenameLabel(const FName InOldLabel,const FName InNewLabel)
```

AST · строки 22–38

```
24 Объявляет — const int32 ExistingLabelIndex = Labels.Find(InOldLabel);
26 Если (ExistingLabelIndex == INDEX_NONE)
28   Возвращает false
31 Если (HasLabel(InNewLabel))
33   Возвращает false
36 Записывает в Labels[ExistingLabelIndex] значение InNewLabel
37 Возвращает true
```

<a id="sym-336895"></a>

## UAbstractSkeletonLabelCollection::RemoveLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelCollection.cpp, строка 40 · function

```
bool UAbstractSkeletonLabelCollection::RemoveLabel(const FName InLabel)
```

AST · строки 40–51

```
42 Если (HasLabel(InLabel))
44   Вызывает Labels.Remove(InLabel)
45   Возвращает true
47 Иначе
49   Возвращает false
```

<a id="sym-336896"></a>

## UAbstractSkeletonLabelCollection::GetMutableLabels

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelCollection.cpp, строка 53 · function

```
TArray<FName> & UAbstractSkeletonLabelCollection::GetMutableLabels()
```

Границы Ctags · строки 53–56

```
55 Возвращает Labels
```

<a id="sym-336897"></a>

## UAbstractSkeletonLabelCollection::HasLabel

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelCollection.cpp, строка 60 · function

```
bool UAbstractSkeletonLabelCollection::HasLabel(const FName InLabel) const
```

Возвращает результат Labels.Contains с аргументами InLabel. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–63

```
62 Возвращает Labels.Contains(InLabel)
```

<a id="sym-336898"></a>

## UAbstractSkeletonLabelCollection::GetLabels

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonLabelCollection.cpp, строка 65 · function

```
TConstArrayView<FName> UAbstractSkeletonLabelCollection::GetLabels() const
```

AST · строки 65–68

```
67 Возвращает Labels
```

<a id="sym-336899"></a>

## UAbstractSkeletonSetBinding::PostLoad

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 12 · function

```
void UAbstractSkeletonSetBinding::PostLoad()
```

AST · строки 12–33

```
14 Вызывает Super::PostLoad()
16 Ветка препроцессора — #if WITH_EDITOR
17   Вызывает AddDefaultAttributes()
18   Вызывает FilterOrphanedBindings()
21 Ветка препроцессора — #if WITH_EDITOR
22   Если (Skeleton)
24     Вызывает Skeleton->RegisterOnSkeletonHierarchyChanged(USkeleton::FOnSkeletonHierarchyChanged::CreateUObject(this, &UAbstractSkeletonSetBinding::OnSkeletonChanged))
25     Вызывает Skeleton->RegisterOnReferenceSkeletonChanged(USkeleton::FOnReferenceSkeletonChanged::CreateUObject(this, &UAbstractSkeletonSetBinding::OnSkeletonChanged))
28   Если (SetCollection)
30     Записывает в SetCollectionChangedHandle значение SetCollection->RegisterOnSetsChanged(FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &UAbstractSkeletonSetBinding::OnSetCollectionChanged))
```

<a id="sym-336900"></a>

## UAbstractSkeletonSetBinding::GetPreloadDependencies

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 35 · function

```
void UAbstractSkeletonSetBinding::GetPreloadDependencies(TArray<UObject * > & OutDeps)
```

AST · строки 35–48

```
37 Вызывает Super::GetPreloadDependencies(OutDeps)
39 Если (Skeleton)
41   Вызывает OutDeps.Add(Skeleton)
44 Если (SetCollection)
46   Вызывает OutDeps.Add(SetCollection)
```

<a id="sym-336901"></a>

## UAbstractSkeletonSetBinding::AddBoneToSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 52 · function

```
bool UAbstractSkeletonSetBinding::AddBoneToSet(const FName BoneName,const FName SetName)
```

AST · строки 52–77

```
54 Если (!SetCollection)
56   Возвращает false
59 Если (!SetCollection->HasSet(SetName) && SetName != NAME_None)
61   Возвращает false
64 Если (IsBoneInSet(BoneName))
66   Возвращает false
69 Вызывает Modify()
71 Объявляет — FAbstractSkeleton_BoneBinding& Binding = BoneBindings.AddDefaulted_GetRef();
72 Записывает в Binding.BoneName значение BoneName
73 Записывает в Binding.SetName значение SetName
74 Вызывает OnBindingsChanged()
76 Возвращает true
```

<a id="sym-336902"></a>

## UAbstractSkeletonSetBinding::RemoveBoneFromSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 79 · function

```
bool UAbstractSkeletonSetBinding::RemoveBoneFromSet(const FName BoneName)
```

AST · строки 79–98

```
81 Объявляет — const int32 BindingIndex = BoneBindings.IndexOfByPredicate([&](const FAbstractSkeleton_BoneBinding& Binding) { return Binding.BoneName == BoneName; });
86 Если (BindingIndex != INDEX_NONE)
88   Вызывает Modify()
90   Вызывает BoneBindings.RemoveAtSwap(BindingIndex)
91   Вызывает OnBindingsChanged()
92   Возвращает true
94 Иначе
96   Возвращает false
```

<a id="sym-336903"></a>

## UAbstractSkeletonSetBinding::RemoveBoneFromSet::__anon114fad820102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 82 · function

```
UAbstractSkeletonSetBinding::RemoveBoneFromSet::__anon114fad820102(const FAbstractSkeleton_BoneBinding& Binding)
```

Лямбда AST · строки 82–84

```
81 Захват лямбды — [&]
83 Возвращает Binding.BoneName == BoneName
```

<a id="sym-336904"></a>

## UAbstractSkeletonSetBinding::IsBoneInSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 100 · function

```
bool UAbstractSkeletonSetBinding::IsBoneInSet(const FName BoneName) const
```

AST · строки 100–106

```
102 Возвращает BoneBindings.ContainsByPredicate([&](const FAbstractSkeleton_BoneBinding& Binding) { return Binding.BoneName == BoneName; })
```

<a id="sym-336905"></a>

## UAbstractSkeletonSetBinding::IsBoneInSet::__anon114fad820202

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 103 · function

```
UAbstractSkeletonSetBinding::IsBoneInSet::__anon114fad820202(const FAbstractSkeleton_BoneBinding& Binding)
```

Лямбда AST · строки 103–105

```
102 Захват лямбды — [&]
104 Возвращает Binding.BoneName == BoneName
```

<a id="sym-336906"></a>

## UAbstractSkeletonSetBinding::IsBoneInSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 108 · function

```
bool UAbstractSkeletonSetBinding::IsBoneInSet(const FName BoneName,const FName SetName) const
```

AST · строки 108–114

```
110 Возвращает BoneBindings.ContainsByPredicate([&](const FAbstractSkeleton_BoneBinding& Binding) { return Binding.BoneName == BoneName && Binding.SetName == SetName; })
```

<a id="sym-336907"></a>

## UAbstractSkeletonSetBinding::IsBoneInSet::__anon114fad820302

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 111 · function

```
UAbstractSkeletonSetBinding::IsBoneInSet::__anon114fad820302(const FAbstractSkeleton_BoneBinding& Binding)
```

Лямбда AST · строки 111–113

```
110 Захват лямбды — [&]
112 Возвращает Binding.BoneName == BoneName && Binding.SetName == SetName
```

<a id="sym-336908"></a>

## UAbstractSkeletonSetBinding::GetBoneSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 116 · function

```
FName UAbstractSkeletonSetBinding::GetBoneSet(const FName BoneName)
```

AST · строки 116–124

```
118 Объявляет — const FAbstractSkeleton_BoneBinding* const Binding = BoneBindings.FindByPredicate([&](const FAbstractSkeleton_BoneBinding& Binding) { return Binding.BoneName == BoneName; });
123 Возвращает Binding ? Binding->SetName : NAME_None
```

<a id="sym-336909"></a>

## UAbstractSkeletonSetBinding::GetBoneSet::__anon114fad820402

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 119 · function

```
UAbstractSkeletonSetBinding::GetBoneSet::__anon114fad820402(const FAbstractSkeleton_BoneBinding& Binding)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [&]
120 Возвращает Binding.BoneName == BoneName
```

<a id="sym-336910"></a>

## UAbstractSkeletonSetBinding::GetBoneBindings

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 126 · function

```
const TConstArrayView<FAbstractSkeleton_BoneBinding> UAbstractSkeletonSetBinding::GetBoneBindings() const
```

AST · строки 126–129

```
128 Возвращает BoneBindings
```

<a id="sym-336911"></a>

## UAbstractSkeletonSetBinding::AddDefaultAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 133 · function

```
void UAbstractSkeletonSetBinding::AddDefaultAttributes()
```

AST · строки 133–139

```
135 Если (!ContainsAttribute(UE::Anim::IAnimRootMotionProvider::AttributeName))
137   Вызывает AddAttributeToSet(FAnimationAttributeIdentifier(UE::Anim::IAnimRootMotionProvider::AttributeName, INDEX_NONE, NAME_None, FTransformAnimationAttribute::StaticStruct()), NAME_None)
```

<a id="sym-336912"></a>

## UAbstractSkeletonSetBinding::AddAttributeToSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 141 · function

```
bool UAbstractSkeletonSetBinding::AddAttributeToSet(const FAnimationAttributeIdentifier Attribute,const FName SetName)
```

AST · строки 141–191

```
143 Если (IsAttributeInSet(Attribute))
145   Возвращает false
148 Если (SetName != NAME_None)
150   Если (!SetCollection || !SetCollection->HasSet(SetName))
152     Возвращает false
155   Если (IsAttributeInSet(Attribute, NAME_None))
158     Объявляет — FAbstractSkeleton_AttributeBinding* UnboundAttribute = AttributeBindings.FindByPredicate([Attribute, SetName](const FAbstractSkeleton_AttributeBinding& Binding) { return Binding.Attribute == Attribute && Binding.SetName == NAME_None; });
163     Если (ensure(UnboundAttribute))
165       Вызывает Modify()
167       Записывает в UnboundAttribute->SetName значение SetName
168       Вызывает OnBindingsChanged()
169       Возвращает true
171     Иначе
173       Возвращает false
178 Если (IsAttributeInSet(Attribute, NAME_None))
180   Возвращает false
183 Вызывает Modify()
185 Объявляет — FAbstractSkeleton_AttributeBinding& Binding = AttributeBindings.AddDefaulted_GetRef();
186 Записывает в Binding.Attribute значение Attribute
187 Записывает в Binding.SetName значение SetName
188 Вызывает OnBindingsChanged()
190 Возвращает true
```

<a id="sym-336913"></a>

## UAbstractSkeletonSetBinding::AddAttributeToSet::__anon114fad820502

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 159 · function

```
UAbstractSkeletonSetBinding::AddAttributeToSet::__anon114fad820502(const FAbstractSkeleton_AttributeBinding& Binding)
```

Лямбда AST · строки 159–161

```
158 Захват лямбды — [Attribute, SetName]
160 Возвращает Binding.Attribute == Attribute && Binding.SetName == NAME_None
```

<a id="sym-336914"></a>

## UAbstractSkeletonSetBinding::RemoveAttributeFromSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 193 · function

```
bool UAbstractSkeletonSetBinding::RemoveAttributeFromSet(const FAnimationAttributeIdentifier Attribute)
```

AST · строки 193–222

```
195 Объявляет — const int32 BindingIndex = AttributeBindings.IndexOfByPredicate([&](const FAbstractSkeleton_AttributeBinding& Binding) { return Binding.Attribute == Attribute; });
200 Если (BindingIndex != INDEX_NONE)
202   Вызывает Modify()
204   Объявляет — FAbstractSkeleton_AttributeBinding& Binding = AttributeBindings[BindingIndex];
206   Если (Binding.SetName.IsNone())
208     Вызывает AttributeBindings.RemoveAtSwap(BindingIndex)
210   Иначе
212     Записывает в Binding.SetName значение NAME_None
215   Вызывает OnBindingsChanged()
216   Возвращает true
218 Иначе
220   Возвращает false
```

<a id="sym-336915"></a>

## UAbstractSkeletonSetBinding::RemoveAttributeFromSet::__anon114fad820602

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 196 · function

```
UAbstractSkeletonSetBinding::RemoveAttributeFromSet::__anon114fad820602(const FAbstractSkeleton_AttributeBinding& Binding)
```

Лямбда AST · строки 196–198

```
195 Захват лямбды — [&]
197 Возвращает Binding.Attribute == Attribute
```

<a id="sym-336916"></a>

## UAbstractSkeletonSetBinding::RemoveAllFromSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 224 · function

```
bool UAbstractSkeletonSetBinding::RemoveAllFromSet(const FName SetName)
```

AST · строки 224–247

```
226 Вызывает Modify()
228 Объявляет — int32 bCountRemoved = 0;
230 Обновляет bCountRemoved операцией += с BoneBindings.RemoveAll([&](const FAbstractSkeleton_BoneBinding& Binding) { return Binding.SetName == SetName; })
235 Обновляет bCountRemoved операцией += с AttributeBindings.RemoveAll([&](const FAbstractSkeleton_AttributeBinding& Binding) { return Binding.SetName == SetName; })
240 Если (bCountRemoved > 0)
242   Вызывает OnBindingsChanged()
243   Возвращает true
246 Возвращает false
```

<a id="sym-336917"></a>

## UAbstractSkeletonSetBinding::RemoveAllFromSet::__anon114fad820702

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 231 · function

```
UAbstractSkeletonSetBinding::RemoveAllFromSet::__anon114fad820702(const FAbstractSkeleton_BoneBinding& Binding)
```

Лямбда AST · строки 231–233

```
230 Захват лямбды — [&]
232 Возвращает Binding.SetName == SetName
```

<a id="sym-336918"></a>

## UAbstractSkeletonSetBinding::RemoveAllFromSet::__anon114fad820802

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 236 · function

```
UAbstractSkeletonSetBinding::RemoveAllFromSet::__anon114fad820802(const FAbstractSkeleton_AttributeBinding& Binding)
```

Лямбда AST · строки 236–238

```
235 Захват лямбды — [&]
237 Возвращает Binding.SetName == SetName
```

<a id="sym-336919"></a>

## UAbstractSkeletonSetBinding::ContainsAttribute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 249 · function

```
bool UAbstractSkeletonSetBinding::ContainsAttribute(const FName AttributeName) const
```

AST · строки 249–255

```
251 Возвращает AttributeBindings.ContainsByPredicate([AttributeName](const FAbstractSkeleton_AttributeBinding& Binding) { return Binding.Attribute.GetName() == AttributeName; })
```

<a id="sym-336920"></a>

## UAbstractSkeletonSetBinding::ContainsAttribute::__anon114fad820902

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 252 · function

```
UAbstractSkeletonSetBinding::ContainsAttribute::__anon114fad820902(const FAbstractSkeleton_AttributeBinding& Binding)
```

Лямбда AST · строки 252–254

```
251 Захват лямбды — [AttributeName]
253 Возвращает Binding.Attribute.GetName() == AttributeName
```

<a id="sym-336921"></a>

## UAbstractSkeletonSetBinding::IsAttributeInSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 257 · function

```
bool UAbstractSkeletonSetBinding::IsAttributeInSet(const FAnimationAttributeIdentifier Attribute) const
```

AST · строки 257–263

```
259 Возвращает AttributeBindings.ContainsByPredicate([&](const FAbstractSkeleton_AttributeBinding& Binding) { return Binding.Attribute.GetName() == Attribute.GetName() && Binding.Attribute.GetBoneName() == Attribute.GetBoneName() && Binding.SetName != NAME_None; })
```

<a id="sym-336922"></a>

## UAbstractSkeletonSetBinding::IsAttributeInSet::__anon114fad820a02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 260 · function

```
UAbstractSkeletonSetBinding::IsAttributeInSet::__anon114fad820a02(const FAbstractSkeleton_AttributeBinding& Binding)
```

Лямбда AST · строки 260–262

```
259 Захват лямбды — [&]
261 Возвращает Binding.Attribute.GetName() == Attribute.GetName() && Binding.Attribute.GetBoneName() == Attribute.GetBoneName() && Binding.SetName != NAME_None
```

<a id="sym-336923"></a>

## UAbstractSkeletonSetBinding::IsAttributeInSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 265 · function

```
bool UAbstractSkeletonSetBinding::IsAttributeInSet(const FAnimationAttributeIdentifier Attribute,const FName SetName) const
```

AST · строки 265–271

```
267 Возвращает AttributeBindings.ContainsByPredicate([&](const FAbstractSkeleton_AttributeBinding& Binding) { return Binding.Attribute.GetName() == Attribute.GetName() && Binding.Attribute.GetBoneName() == Attribute.GetBoneName() && Binding.SetName == SetName; })
```

<a id="sym-336924"></a>

## UAbstractSkeletonSetBinding::IsAttributeInSet::__anon114fad820b02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 268 · function

```
UAbstractSkeletonSetBinding::IsAttributeInSet::__anon114fad820b02(const FAbstractSkeleton_AttributeBinding& Binding)
```

Лямбда AST · строки 268–270

```
267 Захват лямбды — [&]
269 Возвращает Binding.Attribute.GetName() == Attribute.GetName() && Binding.Attribute.GetBoneName() == Attribute.GetBoneName() && Binding.SetName == SetName
```

<a id="sym-336925"></a>

## UAbstractSkeletonSetBinding::GetAttributeBindings

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 273 · function

```
const TConstArrayView<FAbstractSkeleton_AttributeBinding> UAbstractSkeletonSetBinding::GetAttributeBindings() const
```

AST · строки 273–276

```
275 Возвращает AttributeBindings
```

<a id="sym-336926"></a>

## UAbstractSkeletonSetBinding::OnBindingsChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 278 · function

```
void UAbstractSkeletonSetBinding::OnBindingsChanged()
```

AST · строки 278–286

```
280 Вызывает RebuildBindingData()
282 Ветка препроцессора — #if WITH_EDITOR
284   Вызывает OnBindingsChangedDelegate.Broadcast()
```

<a id="sym-336927"></a>

## UAbstractSkeletonSetBinding::RebuildBindingData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 288 · function

```
void UAbstractSkeletonSetBinding::RebuildBindingData()
```

Передаёт управление UE::UAF::GAttributeBindingDataCache.ResetSetBinding с аргументами this. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает UE::UAF::GAttributeBindingDataCache.ResetSetBinding(this)
```

<a id="sym-336928"></a>

## UAbstractSkeletonSetBinding::FilterOrphanedBindings

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 295 · function

```
void UAbstractSkeletonSetBinding::FilterOrphanedBindings()
```

AST · строки 295–331

```
297 Объявляет — TSet<FName> ValidSetNames;
301 Вызывает ValidSetNames.Add(NAME_None)
303 Если (SetCollection)
305   Перебор — for (const FAbstractSkeletonSet& Set : SetCollection->GetSetHierarchy())
307     Вызывает ValidSetNames.Add(Set.SetName)
311 Объявляет — int32 CountRemoved = 0;
313 Обновляет CountRemoved операцией += с BoneBindings.RemoveAll([&](FAbstractSkeleton_BoneBinding& Binding) { return !ValidSetNames.Contains(Binding.SetName); })
318 Обновляет CountRemoved операцией += с AttributeBindings.RemoveAll([&](FAbstractSkeleton_AttributeBinding& Binding) { return !ValidSetNames.Contains(Binding.SetName); })
323 Если (CountRemoved > 0)
325   Вызывает OnBindingsChanged()
326   Вызывает UE_LOGF(LogAnimation, Warning, "Removed %d bindings whilst loading '%ls' due to those sets no longer existing in Set Collection '%ls'", CountRemoved, *GetFullName(), SetCollection ? *SetCollection->GetFullName() : TEXT("None"))
```

<a id="sym-336929"></a>

## UAbstractSkeletonSetBinding::FilterOrphanedBindings::__anon114fad820c02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 314 · function

```
UAbstractSkeletonSetBinding::FilterOrphanedBindings::__anon114fad820c02(FAbstractSkeleton_BoneBinding& Binding)
```

Лямбда AST · строки 314–316

```
313 Захват лямбды — [&]
315 Возвращает !ValidSetNames.Contains(Binding.SetName)
```

<a id="sym-336930"></a>

## UAbstractSkeletonSetBinding::FilterOrphanedBindings::__anon114fad820d02

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 319 · function

```
UAbstractSkeletonSetBinding::FilterOrphanedBindings::__anon114fad820d02(FAbstractSkeleton_AttributeBinding& Binding)
```

Лямбда AST · строки 319–321

```
318 Захват лямбды — [&]
320 Возвращает !ValidSetNames.Contains(Binding.SetName)
```

<a id="sym-336931"></a>

## UAbstractSkeletonSetBinding::SetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 335 · function

```
bool UAbstractSkeletonSetBinding::SetSkeleton(const TObjectPtr<USkeleton> InSkeleton)
```

AST · строки 335–366

```
337 Если (Skeleton == InSkeleton)
340   Возвращает true
343 Ветка препроцессора — #if WITH_EDITOR
344   Если (Skeleton)
346     Вызывает Skeleton->UnregisterOnSkeletonHierarchyChanged(this)
347     Вызывает Skeleton->UnregisterOnReferenceSkeletonChanged(this)
351 Записывает в Skeleton значение InSkeleton
352 Вызывает BoneBindings.Empty()
353 Вызывает AttributeBindings.Empty()
355 Вызывает OnBindingsChanged()
357 Ветка препроцессора — #if WITH_EDITOR
358   Если (InSkeleton)
360     Вызывает InSkeleton->RegisterOnSkeletonHierarchyChanged(USkeleton::FOnSkeletonHierarchyChanged::CreateUObject(this, &UAbstractSkeletonSetBinding::OnSkeletonChanged))
361     Вызывает InSkeleton->RegisterOnReferenceSkeletonChanged(USkeleton::FOnReferenceSkeletonChanged::CreateUObject(this, &UAbstractSkeletonSetBinding::OnSkeletonChanged))
365 Возвращает true
```

<a id="sym-336932"></a>

## UAbstractSkeletonSetBinding::GetSkeleton

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 368 · function

```
TObjectPtr<USkeleton> UAbstractSkeletonSetBinding::GetSkeleton() const
```

AST · строки 368–371

```
370 Возвращает Skeleton
```

<a id="sym-336933"></a>

## UAbstractSkeletonSetBinding::SetSetCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 373 · function

```
bool UAbstractSkeletonSetBinding::SetSetCollection(const TObjectPtr<UAbstractSkeletonSetCollection> InSetCollection)
```

AST · строки 373–402

```
375 Если (SetCollection == InSetCollection)
378   Возвращает true
381 Ветка препроцессора — #if WITH_EDITOR
382   Если (SetCollection)
384     Вызывает SetCollection->UnregisterOnSetsChanged(SetCollectionChangedHandle)
388 Записывает в SetCollection значение InSetCollection
389 Вызывает BoneBindings.Empty()
390 Вызывает AttributeBindings.Empty()
392 Вызывает OnBindingsChanged()
394 Ветка препроцессора — #if WITH_EDITOR
395   Если (InSetCollection)
397     Записывает в SetCollectionChangedHandle значение InSetCollection->RegisterOnSetsChanged(FSimpleMulticastDelegate::FDelegate::CreateUObject(this, &UAbstractSkeletonSetBinding::OnSetCollectionChanged))
401 Возвращает true
```

<a id="sym-336934"></a>

## UAbstractSkeletonSetBinding::GetSetCollection

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 404 · function

```
TObjectPtr<const UAbstractSkeletonSetCollection> UAbstractSkeletonSetBinding::GetSetCollection() const
```

AST · строки 404–407

```
406 Возвращает SetCollection
```

<a id="sym-336935"></a>

## UAbstractSkeletonSetBinding::OnSkeletonChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 411 · function

```
void UAbstractSkeletonSetBinding::OnSkeletonChanged()
```

Передаёт управление RebuildBindingData без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 411–414

```
413 Вызывает RebuildBindingData()
```

<a id="sym-336936"></a>

## UAbstractSkeletonSetBinding::OnSetCollectionChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 416 · function

```
void UAbstractSkeletonSetBinding::OnSetCollectionChanged()
```

AST · строки 416–420

```
418 Вызывает FilterOrphanedBindings()
419 Вызывает RebuildBindingData()
```

<a id="sym-336937"></a>

## UAbstractSkeletonSetBinding::RegisterOnBindingsChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 422 · function

```
FDelegateHandle UAbstractSkeletonSetBinding::RegisterOnBindingsChanged(FSimpleMulticastDelegate::FDelegate && InDelegate)
```

Возвращает результат OnBindingsChangedDelegate.Add с аргументами InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 422–425

```
424 Возвращает OnBindingsChangedDelegate.Add(InDelegate)
```

<a id="sym-336938"></a>

## UAbstractSkeletonSetBinding::UnregisterOnBindingsChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetBinding.cpp, строка 427 · function

```
bool UAbstractSkeletonSetBinding::UnregisterOnBindingsChanged(const FDelegateHandle InHandle)
```

Возвращает результат OnBindingsChangedDelegate.Remove с аргументами InHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 427–430

```
429 Возвращает OnBindingsChangedDelegate.Remove(InHandle)
```

<a id="sym-336939"></a>

## UAbstractSkeletonSetCollection::AddSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 8 · function

```
bool UAbstractSkeletonSetCollection::AddSet(const FName InSetName,const FName InParentSetName)
```

AST · строки 8–31

```
10 Если (!IsValidSetName(InSetName))
12   Возвращает false
15 Если (HasSet(InSetName))
17   Возвращает false
20 Объявляет — FAbstractSkeletonSet& NewSet = SetHierarchy.AddDefaulted_GetRef();
21 Записывает в NewSet.SetName значение InSetName
22 Записывает в NewSet.ParentSetName значение InParentSetName
24 Вызывает SortSetHierarchy()
26 Ветка препроцессора — #if WITH_EDITOR
27   Вызывает OnSetsChanged.Broadcast()
30 Возвращает true
```

<a id="sym-336940"></a>

## UAbstractSkeletonSetCollection::HasSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 33 · function

```
bool UAbstractSkeletonSetCollection::HasSet(const FName InSetName) const
```

AST · строки 33–36

```
35 Возвращает GetSetIndex(InSetName) != INDEX_NONE
```

<a id="sym-336941"></a>

## UAbstractSkeletonSetCollection::RenameSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 38 · function

```
bool UAbstractSkeletonSetCollection::RenameSet(const FName OldSetName,const FName NewSetName)
```

AST · строки 38–67

```
40 Если (!IsValidSetName(NewSetName))
42   Возвращает false
45 Если (HasSet(NewSetName))
47   Возвращает false
50 Перебор — for (FAbstractSkeletonSet& Set : SetHierarchy)
52   Если (Set.SetName == OldSetName)
54     Записывает в Set.SetName значение NewSetName
56   Иначе
56     Если (Set.ParentSetName == OldSetName)
58       Записывает в Set.ParentSetName значение NewSetName
62 Ветка препроцессора — #if WITH_EDITOR
63   Вызывает OnSetsChanged.Broadcast()
66 Возвращает true
```

<a id="sym-336942"></a>

## UAbstractSkeletonSetCollection::RemoveSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 69 · function

```
bool UAbstractSkeletonSetCollection::RemoveSet(const FName SetName)
```

AST · строки 69–100

```
71 Если (SetName == NAME_None )
73   Возвращает false
76 Объявляет — const int32 SetIndex = GetSetIndex(SetName);
77 Если (SetIndex == INDEX_NONE)
79   Возвращает false
82 Объявляет — const FName SetToRemoveParentSetName = GetParentSetName(SetName);
85 Перебор — for (FAbstractSkeletonSet& Set : SetHierarchy)
87   Если (Set.ParentSetName == SetName)
89     Записывает в Set.ParentSetName значение SetToRemoveParentSetName
93 Вызывает SetHierarchy.RemoveAt(SetIndex)
95 Ветка препроцессора — #if WITH_EDITOR
96   Вызывает OnSetsChanged.Broadcast()
99 Возвращает true
```

<a id="sym-336943"></a>

## UAbstractSkeletonSetCollection::ReparentSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 102 · function

```
bool UAbstractSkeletonSetCollection::ReparentSet(const FName SetName,const FName NewParentName)
```

AST · строки 102–123

```
104 Если (SetName == NewParentName || IsDescendantOf(NewParentName, SetName))
106   Возвращает false
109 Объявляет — const int32 SetIndex = GetSetIndex(SetName);
110 Если (SetIndex != INDEX_NONE)
112   Записывает в SetHierarchy[SetIndex].ParentSetName значение NewParentName
113   Вызывает SortSetHierarchy()
115   Ветка препроцессора — #if WITH_EDITOR
116     Вызывает OnSetsChanged.Broadcast()
119   Возвращает true
122 Возвращает false
```

<a id="sym-336944"></a>

## UAbstractSkeletonSetCollection::GetParentSetName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 125 · function

```
FName UAbstractSkeletonSetCollection::GetParentSetName(const FName SetName) const
```

AST · строки 125–136

```
127 Перебор — for (const FAbstractSkeletonSet& Set : SetHierarchy)
129   Если (Set.SetName == SetName)
131     Возвращает Set.ParentSetName
135 Возвращает NAME_None
```

<a id="sym-336945"></a>

## UAbstractSkeletonSetCollection::GetSetHierarchy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 138 · function

```
const TArrayView<const FAbstractSkeletonSet> UAbstractSkeletonSetCollection::GetSetHierarchy() const
```

AST · строки 138–141

```
140 Возвращает SetHierarchy
```

<a id="sym-336946"></a>

## UAbstractSkeletonSetCollection::IsValidSetName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 143 · function

```
bool UAbstractSkeletonSetCollection::IsValidSetName(const FName SetName) const
```

AST · строки 143–146

```
145 Возвращает !SetName.IsNone()
```

<a id="sym-336947"></a>

## UAbstractSkeletonSetCollection::GetSetIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 148 · function

```
int32 UAbstractSkeletonSetCollection::GetSetIndex(const FName SetName) const
```

AST · строки 148–161

```
150 Цикл — for (int32 SetIndex = 0; SetIndex < SetHierarchy.Num(); ++SetIndex)
152   Объявляет — const FAbstractSkeletonSet Set = SetHierarchy[SetIndex];
154   Если (Set.SetName == SetName)
156     Возвращает SetIndex
160 Возвращает INDEX_NONE
```

<a id="sym-336948"></a>

## UAbstractSkeletonSetCollection::IsDescendantOf

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 163 · function

```
bool UAbstractSkeletonSetCollection::IsDescendantOf(const FName SetName,const FName AncestorSetName) const
```

AST · строки 163–177

```
165 Объявляет — FName ParentSetName = GetParentSetName(SetName);
167 Цикл с условием — while (ParentSetName != NAME_None)
169   Если (ParentSetName == AncestorSetName)
171     Возвращает true
173   Записывает в ParentSetName значение GetParentSetName(ParentSetName)
176 Возвращает false
```

<a id="sym-336949"></a>

## UAbstractSkeletonSetCollection::SortSetHierarchy

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 179 · function

```
void UAbstractSkeletonSetCollection::SortSetHierarchy()
```

AST · строки 179–187

```
181 Объявляет — TFunction<FAbstractSkeletonSet* (FName)> Functor = [this](FName InAttributeName) { return &GetSetRef(InAttributeName); };
186 Вызывает UE::UAF::Util::SortByProperty<FAbstractSkeletonSet>(SetHierarchy, &FAbstractSkeletonSet::SetName, &FAbstractSkeletonSet::ParentSetName, Functor)
```

<a id="sym-336950"></a>

## UAbstractSkeletonSetCollection::SortSetHierarchy::__anonc9c522130102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 182 · function

```
UAbstractSkeletonSetCollection::SortSetHierarchy::__anonc9c522130102(FName InAttributeName)
```

Лямбда AST · строки 182–184

```
181 Захват лямбды — [this]
183 Возвращает &GetSetRef(InAttributeName)
```

<a id="sym-336951"></a>

## UAbstractSkeletonSetCollection::GetSetRef

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 189 · function

```
FAbstractSkeletonSet & UAbstractSkeletonSetCollection::GetSetRef(const FName SetName)
```

Границы Ctags с фрагментами · строки 189–194

```
191 Объявляет — const int32 SetIndex = GetSetIndex(SetName);
192 Вызывает check(SetIndex != INDEX_NONE)
193 Возвращает SetHierarchy[SetIndex]
```

<a id="sym-336952"></a>

## UAbstractSkeletonSetCollection::RegisterOnSetsChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 198 · function

```
FDelegateHandle UAbstractSkeletonSetCollection::RegisterOnSetsChanged(FSimpleMulticastDelegate::FDelegate && InDelegate)
```

Возвращает результат OnSetsChanged.Add с аргументами InDelegate. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 198–201

```
200 Возвращает OnSetsChanged.Add(InDelegate)
```

<a id="sym-336953"></a>

## UAbstractSkeletonSetCollection::UnregisterOnSetsChanged

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/AbstractSkeletonSetCollection.cpp, строка 203 · function

```
bool UAbstractSkeletonSetCollection::UnregisterOnSetsChanged(const FDelegateHandle InHandle)
```

Возвращает результат OnSetsChanged.Remove с аргументами InHandle. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 203–206

```
205 Возвращает OnSetsChanged.Remove(InHandle)
```

<a id="sym-336954"></a>

## UE::UAF::Util::SortByProperty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/Utils.h, строка 11 · function

```
void UE::UAF::Util::SortByProperty(TArray<ArrayType> & Array,FName ArrayType::* NameProperty,FName ArrayType::* ParentNameProperty,TFunctionRef<ArrayType * (FName)> FindArrayItem)
```

AST · строки 11–76

```
13 Операция — struct Node { FName AttributeName; TArray<FName> Children; int32 InDegree; Node(const FName InAttributeName) : AttributeName(InAttributeName) , InDegree(0) { } }
26 Объявляет — TMap<FName, Node> Graph;
28 Перебор — for (const ArrayType& ArrayItem : Array)
30   Вызывает Graph.Add(ArrayItem.*NameProperty, Node(ArrayItem.*NameProperty))
33 Перебор — for (const ArrayType& ArrayItem : Array)
35   Если (ArrayItem.*ParentNameProperty != NAME_None)
37     Вызывает Graph[ArrayItem.*ParentNameProperty].Children.Add(ArrayItem.*NameProperty)
38     Операция — ++Graph[ArrayItem.*NameProperty].InDegree
42 Объявляет — TQueue<FName> NodeQueue;
43 Перебор — for (const ArrayType& Item : Array)
45   Объявляет — const Node& ItemNode = Graph[Item.*NameProperty];
46   Если (ItemNode.InDegree == 0)
48     Вызывает NodeQueue.Enqueue(ItemNode.AttributeName)
52 Объявляет — TArray<ArrayType> SortedArray;
54 Цикл с условием — while (!NodeQueue.IsEmpty())
56   Объявляет — FName AttributeName;
57   Вызывает NodeQueue.Dequeue(AttributeName)
59   Если (AttributeName != NAME_None)
61     Вызывает SortedArray.Add(*FindArrayItem(AttributeName))
64   Перебор — for (const FName& Child : Graph[AttributeName].Children)
66     Операция — --Graph[Child].InDegree
67     Если (Graph[Child].InDegree == 0)
69       Вызывает NodeQueue.Enqueue(Child)
74 Вызывает ensureMsgf(Array.Num() == SortedArray.Num(), TEXT("Cycle found in the DAG"))
75 Записывает в Array значение SortedArray
```

<a id="sym-336955"></a>

## UE::UAF::Util::SortByProperty::Node::Node

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/AbstractSkeleton/Utils.h, строка 19 · function

```
UE::UAF::Util::SortByProperty::Node::Node(const FName InAttributeName)
```

AST · строки 19–23

```
20 Инициализирует — : AttributeName(InAttributeName) , InDegree(0)
22 Пустое тело функции.
```

<a id="sym-336956"></a>

## UE::UAF::Private::CollectSetNames

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 31 · function

```
TArray<FName> UE::UAF::Private::CollectSetNames(const UAbstractSkeletonSetBinding * Binding)
```

AST · строки 31–51

```
33 Объявляет — TArray<FName> SetNames;
36 Вызывает SetNames.Add(NAME_None)
38 Если (const UAbstractSkeletonSetCollection* SetCollection = Binding->GetSetCollection())
40   Объявляет — const int32 NumCollectionSets = SetCollection->GetSetHierarchy().Num();
41   Вызывает SetNames.Reserve(NumCollectionSets + 1)
43   Перебор — for (const FAbstractSkeletonSet& Set : SetCollection->GetSetHierarchy())
45     Вызывает ensure(!Set.SetName.IsNone())
46     Вызывает SetNames.AddUnique(Set.SetName)
50 Возвращает SetNames
```

<a id="sym-336957"></a>

## UE::UAF::Private::CollectAttributeTypes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 53 · function

```
TArray<UScriptStruct * > UE::UAF::Private::CollectAttributeTypes(const FReferenceSkeleton & RefSkeleton,const TConstArrayView<FAbstractSkeleton_AttributeBinding> & AttributeBindings)
```

AST · строки 53–69

```
55 Объявляет — TArray<UScriptStruct*> AttributeTypes;
58 Если (RefSkeleton.GetNum() > 0)
60   Вызывает AttributeTypes.AddUnique(FBoneTransformAnimationAttribute::StaticStruct())
63 Перебор — for (const FAbstractSkeleton_AttributeBinding& AttributeBinding : AttributeBindings)
65   Вызывает AttributeTypes.AddUnique(AttributeBinding.Attribute.GetType())
68 Возвращает AttributeTypes
```

<a id="sym-336958"></a>

## UE::UAF::Private::AddAttribute

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 71 · function

```
void UE::UAF::Private::AddAttribute(const FAttributeDescription & Attribute,FName SetName,const UAbstractSkeletonSetCollection * SetCollection,TArray<FLODPartition> & LODPartitions)
```

AST · строки 71–105

```
74 Объявляет — int32 LODIndex = Attribute.LOD;
77 Цикл с условием — while (LODIndex >= 0)
79   Объявляет — FName CurrentSetName = SetName;
80   Объявляет — FLODPartition& LODPartition = LODPartitions[LODIndex];
83   Тело цикла — do
85     Объявляет — FNamedSetPartition& SetPartition = LODPartition.NamedSets.FindChecked(CurrentSetName);
87     Объявляет — TArray<FAttributeDescription>& Attributes = SetPartition.AttributesPerType.FindChecked(Attribute.Type);
88     Вызывает Attributes.Add(Attribute)
90     Если (SetCollection != nullptr)
93       Записывает в CurrentSetName значение SetCollection->GetParentSetName(CurrentSetName)
95     Иначе
97       Записывает в CurrentSetName значение NAME_None
83   Условие продолжения — (!CurrentSetName.IsNone())
103   Операция — LODIndex--
```

<a id="sym-336959"></a>

## UE::UAF::Private::PartitionAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 108 · function

```
TArray<FLODPartition> UE::UAF::Private::PartitionAttributes(TNonNullPtr<const UAbstractSkeletonSetBinding> Binding,const FReferenceSkeleton & RefSkeleton,const TArray<FName> & SetNames,const TArray<UScriptStruct * > & AttributeTypes)
```

AST · строки 108–211

```
110 Объявляет — const UAbstractSkeletonSetCollection* SetCollection = Binding->GetSetCollection();
112 Объявляет — const TConstArrayView<FAbstractSkeleton_BoneBinding> BoneBindings = Binding->GetBoneBindings();
113 Объявляет — const TConstArrayView<FAbstractSkeleton_AttributeBinding> AttributeBindings = Binding->GetAttributeBindings();
116 Объявляет — const int32 NumLODs = 1;
118 Объявляет — TArray<FLODPartition> LODPartitions;
119 Вызывает LODPartitions.AddDefaulted(NumLODs)
122 Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
124   Объявляет — FLODPartition& LODPartition = LODPartitions[LODIndex];
126   Записывает в LODPartition.LOD значение LODIndex
127   Вызывает LODPartition.NamedSets.Reserve(SetNames.Num())
129   Перебор — for (const FName& SetName : SetNames)
131     Объявляет — FNamedSetPartition& NamedSetPartition = LODPartition.NamedSets.Add(SetName);
133     Записывает в NamedSetPartition.Name значение SetName
134     Вызывает NamedSetPartition.AttributesPerType.Reserve(AttributeTypes.Num())
136     Перебор — for (UScriptStruct* AttributeType : AttributeTypes)
138       Вызывает NamedSetPartition.AttributesPerType.Add(AttributeType)
143 Объявляет — UScriptStruct* BoneTransformType = FBoneTransformAnimationAttribute::StaticStruct();
145 Перебор — for (const FAbstractSkeleton_BoneBinding& BoneBinding : BoneBindings)
147   Объявляет — const int32 SkeletonBoneIndex = RefSkeleton.FindBoneIndex(BoneBinding.BoneName);
148   Если (SkeletonBoneIndex == INDEX_NONE)
151     Переходит к следующей итерации — continue;
154   Объявляет — const int32 ParentSkeletonBoneIndex = RefSkeleton.GetParentIndex(SkeletonBoneIndex);
155   Объявляет — const FName ParentBoneName = ParentSkeletonBoneIndex != INDEX_NONE ? RefSkeleton.GetBoneName(ParentSkeletonBoneIndex) : NAME_None;
157   Объявляет — FAttributeDescription Attribute;
158   Записывает в Attribute.Name значение BoneBinding.BoneName
159   Записывает в Attribute.ParentName значение ParentBoneName
160   Записывает в Attribute.Type значение BoneTransformType
163   Записывает в Attribute.LOD значение 0
166   Если (!BoneBinding.SetName.IsNone())
168     Вызывает AddAttribute(Attribute, BoneBinding.SetName, SetCollection, LODPartitions)
172 Перебор — for (const FAbstractSkeleton_AttributeBinding& AttributeBinding : AttributeBindings)
174   Объявляет — FAttributeDescription Attribute;
175   Записывает в Attribute.Name значение AttributeBinding.Attribute.GetName()
176   Записывает в Attribute.ParentName значение NAME_None
177   Записывает в Attribute.Type значение AttributeBinding.Attribute.GetType()
180   Записывает в Attribute.LOD значение 0
183   Если (!AttributeBinding.SetName.IsNone())
185     Вызывает AddAttribute(Attribute, AttributeBinding.SetName, SetCollection, LODPartitions)
189   Вызывает AddAttribute(Attribute, NAME_None, SetCollection, LODPartitions)
193 Объявляет — const int32 NumBones = RefSkeleton.GetNum();
194 Цикл — for (int32 SkeletonBoneIndex = 0; SkeletonBoneIndex < NumBones; ++SkeletonBoneIndex)
196   Объявляет — const int32 ParentSkeletonBoneIndex = RefSkeleton.GetParentIndex(SkeletonBoneIndex);
197   Объявляет — const FName ParentBoneName = ParentSkeletonBoneIndex != INDEX_NONE ? RefSkeleton.GetBoneName(ParentSkeletonBoneIndex) : NAME_None;
199   Объявляет — FAttributeDescription Attribute;
200   Записывает в Attribute.Name значение RefSkeleton.GetBoneName(SkeletonBoneIndex)
201   Записывает в Attribute.ParentName значение ParentBoneName
202   Записывает в Attribute.Type значение BoneTransformType
205   Записывает в Attribute.LOD значение 0
207   Вызывает AddAttribute(Attribute, NAME_None, SetCollection, LODPartitions)
210 Возвращает LODPartitions
```

<a id="sym-336960"></a>

## UE::UAF::FAttributeBindingData::FAttributeBindingData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 214 · function

```
UE::UAF::FAttributeBindingData::FAttributeBindingData(TNonNullPtr<const UAbstractSkeletonSetBinding> Binding,const USkeletalMesh * SkeletalMesh)
```

AST · строки 214–468

```
216 Объявляет — using namespace Private;
220 Вызывает AddRef()
222 Объявляет — const USkeleton* Skeleton = Binding->GetSkeleton();
223 Если (!ensure(Skeleton))
225   Завершает вызов без значения
228 Объявляет — const FReferenceSkeleton& SkeletonRefSkeleton = Skeleton->GetReferenceSkeleton();
229 Объявляет — const FReferenceSkeleton* SkeletalMeshRefSkeleton = SkeletalMesh ? &SkeletalMesh->GetRefSkeleton() : nullptr;
231 Объявляет — const TConstArrayView<FAbstractSkeleton_BoneBinding> BoneBindings = Binding->GetBoneBindings();
232 Объявляет — const TConstArrayView<FAbstractSkeleton_AttributeBinding> AttributeBindings = Binding->GetAttributeBindings();
235 Объявляет — UScriptStruct* BoneTransformType = FBoneTransformAnimationAttribute::StaticStruct();
238 Объявляет — const TArray<FName> SetNames = CollectSetNames(Binding);
239 Объявляет — const TArray<UScriptStruct*> AttributeTypes = CollectAttributeTypes(SkeletonRefSkeleton, AttributeBindings);
241 Объявляет — const TArray<FLODPartition> LODPartitions = PartitionAttributes(Binding, SkeletonRefSkeleton, SetNames, AttributeTypes);
243 Объявляет — const int32 NumLODs = LODPartitions.Num();
244 Объявляет — const int32 NumNamedSets = SetNames.Num();
245 Объявляет — const int32 NumAttributeTypes = AttributeTypes.Num();
247 Вызывает NamedSets.Reserve(NumNamedSets * NumLODs)
248 Вызывает NamedSets.AddZeroed(NumNamedSets * NumLODs)
249 Вызывает TypedSets.Reserve(NumNamedSets * NumLODs * NumAttributeTypes)
250 Вызывает TypedSets.AddZeroed(NumNamedSets * NumLODs * NumAttributeTypes)
251 Вызывает NamedSetMap.Reserve(NumNamedSets)
254 Вызывает AttributeNamesByType.Reserve(NumAttributeTypes)
257 Объявляет — const TArray<FMeshBoneInfo>& BoneInfoList = SkeletonRefSkeleton.GetRefBoneInfo();
258 Объявляет — const int32 NumSkeletonBones = BoneInfoList.Num();
260 Объявляет — TArray<FName>& BoneAttributeNames = AttributeNamesByType.Add(BoneTransformType);
261 Вызывает BoneAttributeNames.Reserve(NumSkeletonBones)
262 Вызывает BoneAttributeNames.AddUninitialized(NumSkeletonBones)
264 Цикл — for (int32 SkeletonBoneIndex = 0; SkeletonBoneIndex < NumSkeletonBones; ++SkeletonBoneIndex)
266   Записывает в BoneAttributeNames[SkeletonBoneIndex] значение BoneInfoList[SkeletonBoneIndex].Name
270 Перебор — for (const FAbstractSkeleton_AttributeBinding& AttributeBinding : AttributeBindings)
272   Объявляет — TArray<FName>& AttributeNames = AttributeNamesByType.FindOrAdd(AttributeBinding.Attribute.GetType());
273   Вызывает AttributeNames.Add(AttributeBinding.Attribute.GetName())
277 Перебор — for (UScriptStruct* AttributeType : AttributeTypes)
279   Если (AttributeType == BoneTransformType)
282     Переходит к следующей итерации — continue;
285   Объявляет — TArray<FName>& AttributeNames = AttributeNamesByType.FindChecked(AttributeType);
286   Вызывает AttributeNames.Sort(FNameFastLess())
287   Вызывает AttributeNames.Shrink()
291 Цикл — for (int32 NamedSetIndex = 0; NamedSetIndex < NumNamedSets; ++NamedSetIndex)
293   Объявляет — const FName SetName = SetNames[NamedSetIndex];
295   Цикл — for (int32 LODIndex = 0; LODIndex < NumLODs; ++LODIndex)
298     Объявляет — FAttributeNamedSet& NamedSet = NamedSets[(NamedSetIndex * NumLODs) + LODIndex];
300     Записывает в NamedSet.Name значение SetName
301     Записывает в NamedSet.LOD значение LODIndex
302     Записывает в NamedSet.SetNumLODs значение NumLODs
303     Записывает в NamedSet.Owner значение this
304     Вызывает NamedSet.TypedSetMap.Reserve(NumAttributeTypes)
306     Цикл — for (int32 AttributeTypeIndex = 0; AttributeTypeIndex < NumAttributeTypes; ++AttributeTypeIndex)
308       Объявляет — UScriptStruct* AttributeType = AttributeTypes[AttributeTypeIndex];
311       Объявляет — FAttributeTypedSet& TypedSet = TypedSets[(NamedSetIndex * NumAttributeTypes * NumLODs) + (AttributeTypeIndex * NumLODs) + LODIndex];
313       Записывает в TypedSet.Type значение AttributeType
314       Записывает в TypedSet.Owner значение this
315       Записывает в TypedSet.NamedSet значение &NamedSet
317       Объявляет — const TArray<FAttributeDescription>& Attributes = LODPartitions[LODIndex].NamedSets[SetName].AttributesPerType[AttributeType];
318       Объявляет — const TArray<FName>& AttributeNames = AttributeNamesByType[AttributeType];
319       Вызывает TypedSet.Init(Attributes, AttributeNames)
322       Вызывает NamedSet.TypedSetMap.Add(AttributeType, &TypedSet)
325     Если (LODIndex == 0)
327       Вызывает NamedSetMap.Add(SetName, &NamedSet)
336 Объявляет — const TArray<FTransform>& RefPose = SkeletalMeshRefSkeleton ? SkeletalMeshRefSkeleton->GetRefBonePose() : SkeletonRefSkeleton.GetRefBonePose();
340 Цикл — for (auto NamedSetIt = CreateNamedSetIterator(); NamedSetIt; ++NamedSetIt)
342   Объявляет — FAttributeNamedSetPtr NamedSet = *NamedSetIt;
343   Объявляет — const FName SetName = NamedSet->GetName();
345   Объявляет — FPoseValueBundlePtr DefaultAttributeValues = MakeShared<FPoseValueBundleHeap>(NamedSet);
346   Вызывает DefaultAttributeValues->SetValueSpace(FValueSpace(EValueSpaceType::Local))
348   Цикл — for (auto TypedSetIt = NamedSet->CreateTypedSetIterator(); TypedSetIt; ++TypedSetIt)
353     Если (TypedSetIt->GetType() == FTransformAnimationAttribute::StaticStruct())
355       Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFrom(TypedSetIt->GetType()).To<FTransformAnimationAttribute>();
356       Объявляет — TBoundValueMap<FTransformAnimationAttribute>* DefaultValues = DefaultAttributeValues->GetBoundValueMaps().Add<FTransformAnimationAttribute>(MappingKey);
358       Объявляет — const int32 NumValues = DefaultValues->Num();
360       Цикл — for (FAttributeSetIndex ValueIndex(0); ValueIndex < NumValues; ++ValueIndex)
362         Записывает в (*DefaultValues)[ValueIndex] значение FTransformAnimationAttribute{ FTransform::Identity }
365     Иначе
365       Если (TypedSetIt->GetType() == FFloatAnimationAttribute::StaticStruct())
367         Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFrom(TypedSetIt->GetType()).To<FFloatAnimationAttribute>();
368         Объявляет — TBoundValueMap<FFloatAnimationAttribute>* DefaultValues = DefaultAttributeValues->GetBoundValueMaps().Add<FFloatAnimationAttribute>(MappingKey);
370         Объявляет — const int32 NumValues = DefaultValues->Num();
372         Цикл — for (FAttributeSetIndex ValueIndex(0); ValueIndex < NumValues; ++ValueIndex)
374           Записывает в (*DefaultValues)[ValueIndex] значение FFloatAnimationAttribute{ 0.0f }
377       Иначе
377         Если (TypedSetIt->GetType() == FIntegerAnimationAttribute::StaticStruct())
379           Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFrom(TypedSetIt->GetType()).To<FIntegerAnimationAttribute>();
380           Объявляет — TBoundValueMap<FIntegerAnimationAttribute>* DefaultValues = DefaultAttributeValues->GetBoundValueMaps().Add<FIntegerAnimationAttribute>(MappingKey);
382           Объявляет — const int32 NumValues = DefaultValues->Num();
384           Цикл — for (FAttributeSetIndex ValueIndex(0); ValueIndex < NumValues; ++ValueIndex)
386             Записывает в (*DefaultValues)[ValueIndex] значение FIntegerAnimationAttribute{ 0 }
389         Иначе
389           Если (TypedSetIt->GetType() == FVectorAnimationAttribute::StaticStruct())
391             Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFrom(TypedSetIt->GetType()).To<FVectorAnimationAttribute>();
392             Объявляет — TBoundValueMap<FVectorAnimationAttribute>* DefaultValues = DefaultAttributeValues->GetBoundValueMaps().Add<FVectorAnimationAttribute>(MappingKey);
394             Объявляет — const int32 NumValues = DefaultValues->Num();
396             Цикл — for (FAttributeSetIndex ValueIndex(0); ValueIndex < NumValues; ++ValueIndex)
398               Записывает в (*DefaultValues)[ValueIndex] значение FVectorAnimationAttribute{ FVector::ZeroVector }
401           Иначе
401             Если (TypedSetIt->GetType() == FQuaternionAnimationAttribute::StaticStruct())
403               Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFrom(TypedSetIt->GetType()).To<FQuaternionAnimationAttribute>();
404               Объявляет — TBoundValueMap<FQuaternionAnimationAttribute>* DefaultValues = DefaultAttributeValues->GetBoundValueMaps().Add<FQuaternionAnimationAttribute>(MappingKey);
406               Объявляет — const int32 NumValues = DefaultValues->Num();
408               Цикл — for (FAttributeSetIndex ValueIndex(0); ValueIndex < NumValues; ++ValueIndex)
410                 Записывает в (*DefaultValues)[ValueIndex] значение FQuaternionAnimationAttribute{ FQuat::Identity }
413             Иначе
413               Если (TypedSetIt->GetType() == FBoneTransformAnimationAttribute::StaticStruct())
415                 Объявляет — FAttributeMappingKey MappingKey = FAttributeMappingKey::MakeFrom(TypedSetIt->GetType()).To<FBoneTransformAnimationAttribute>();
416                 Объявляет — TBoundValueMap<FBoneTransformAnimationAttribute>* DefaultValues = DefaultAttributeValues->GetBoundValueMaps().Add<FBoneTransformAnimationAttribute>(MappingKey);
418                 Объявляет — const int32 NumValues = DefaultValues->Num();
421                 Если (SkeletalMeshRefSkeleton)
423                   Цикл — for (FAttributeSetIndex ValueIndex(0); ValueIndex < NumValues; ++ValueIndex)
425                     Объявляет — FAttributeBindingIndex BindingIndex = TypedSetIt->GetBindingIndex(ValueIndex);
426                     Объявляет — FSkeletonPoseBoneIndex SkeletonBoneIndex = BindingIndex.GetSkeletonBoneIndex();
428                     Объявляет — FName BoneName = SkeletonRefSkeleton.GetBoneName(SkeletonBoneIndex.GetInt());
429                     Объявляет — int32 MeshBoneIndex = SkeletalMeshRefSkeleton->FindBoneIndex(BoneName);
431                     Вызывает SkeletonToMeshIndicesMap.Add(SkeletonBoneIndex, FMeshPoseBoneIndex(MeshBoneIndex))
433                     Если (MeshBoneIndex != INDEX_NONE)
435                       Записывает в (*DefaultValues)[ValueIndex] значение FBoneTransformAnimationAttribute{ RefPose[MeshBoneIndex] }
439                 Иначе
441                   Цикл — for (FAttributeSetIndex ValueIndex(0); ValueIndex < NumValues; ++ValueIndex)
443                     Объявляет — FAttributeBindingIndex BindingIndex = TypedSetIt->GetBindingIndex(ValueIndex);
444                     Объявляет — FSkeletonPoseBoneIndex SkeletonBoneIndex = BindingIndex.GetSkeletonBoneIndex();
446                     Записывает в (*DefaultValues)[ValueIndex] значение FBoneTransformAnimationAttribute{ RefPose[SkeletonBoneIndex.GetInt()] }
451               Иначе
453                 Вызывает check(false)
457     Операция — NumInternalReferences++
460   Вызывает DefaultAttributeValuesByName.Add(SetName, MoveTemp(DefaultAttributeValues))
463   Операция — NumInternalReferences++
467 Записывает в BindingAsset значение Binding
```

<a id="sym-336961"></a>

## UE::UAF::FAttributeBindingData::NumNamedSets

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 470 · function

```
int32 UE::UAF::FAttributeBindingData::NumNamedSets() const
```

Возвращает результат NamedSetMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 470–473

```
472 Возвращает NamedSetMap.Num()
```

<a id="sym-336962"></a>

## UE::UAF::FAttributeBindingData::NumLODs

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 475 · function

```
int32 UE::UAF::FAttributeBindingData::NumLODs() const
```

AST · строки 475–478

```
477 Возвращает NamedSetMap.IsEmpty() ? 0 : (NamedSets.Num() / NamedSetMap.Num())
```

<a id="sym-336963"></a>

## UE::UAF::FAttributeBindingData::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 480 · function

```
bool UE::UAF::FAttributeBindingData::IsEmpty() const
```

Возвращает результат NamedSetMap.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 480–483

```
482 Возвращает NamedSetMap.IsEmpty()
```

<a id="sym-336964"></a>

## UE::UAF::FAttributeBindingData::NumAttributes

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 485 · function

```
int32 UE::UAF::FAttributeBindingData::NumAttributes(UScriptStruct * AttributeType) const
```

AST · строки 485–494

```
487 Если (const TArray<FName>* AttributeNames = AttributeNamesByType.Find(AttributeType))
489   Возвращает AttributeNames->Num()
493 Возвращает 0
```

<a id="sym-336965"></a>

## UE::UAF::FAttributeBindingData::FindNamedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 496 · function

```
FAttributeNamedSetPtr UE::UAF::FAttributeBindingData::FindNamedSet(FName SetName) const
```

AST · строки 496–504

```
498 Если (FAttributeNamedSet* const * NamedSet = NamedSetMap.Find(SetName))
500   Возвращает FAttributeNamedSetPtr(*NamedSet, true)
503 Возвращает FAttributeNamedSetPtr()
```

<a id="sym-336966"></a>

## UE::UAF::FAttributeBindingData::FindBindingIndex

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 506 · function

```
FAttributeBindingIndex UE::UAF::FAttributeBindingData::FindBindingIndex(FName AttributeName,UScriptStruct * AttributeType) const
```

AST · строки 506–516

```
508 Если (const TArray<FName>* AttributeNames = AttributeNamesByType.Find(AttributeType))
511   Возвращает FAttributeBindingIndex(AttributeNames->IndexOfByKey(AttributeName))
515 Возвращает FAttributeBindingIndex()
```

<a id="sym-336967"></a>

## UE::UAF::FAttributeBindingData::GetDefaultAttributeValues

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 518 · function

```
FPoseValueBundlePtr UE::UAF::FAttributeBindingData::GetDefaultAttributeValues(FName SetName) const
```

AST · строки 518–527

```
520 Если (const FPoseValueBundlePtr* AttributeCollection = DefaultAttributeValuesByName.Find(SetName))
522   Возвращает *AttributeCollection
526 Возвращает FPoseValueBundlePtr()
```

<a id="sym-336968"></a>

## UE::UAF::FAttributeBindingData::Release

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 529 · function

```
uint32 UE::UAF::FAttributeBindingData::Release() const
```

AST · строки 529–539

```
531 Объявляет — const uint32 RefsAfterRelease = UE::Private::FQueryableRefCountedObject::Release();
532 Если (RefsAfterRelease == NumInternalReferences)
535   Вызывает const_cast<FAttributeBindingData*>(this)->ResetInternalReferences()
538 Возвращает RefsAfterRelease
```

<a id="sym-336969"></a>

## UE::UAF::FAttributeBindingData::ResetInternalReferences

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 541 · function

```
void UE::UAF::FAttributeBindingData::ResetInternalReferences()
```

AST · строки 541–550

```
544 Вызывает UE::Private::FQueryableRefCountedObject::AddRef()
546 Вызывает DefaultAttributeValuesByName.Empty()
549 Вызывает UE::Private::FQueryableRefCountedObject::Release()
```

<a id="sym-336970"></a>

## UE::UAF::MakeAttributeBindingData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingData.cpp, строка 552 · function

```
FAttributeBindingDataPtr UE::UAF::MakeAttributeBindingData(TNonNullPtr<const UAbstractSkeletonSetBinding> Binding,const USkeletalMesh * SkeletalMesh)
```

AST · строки 552–566

```
554 Объявляет — const USkeleton* Skeleton = Binding->GetSkeleton();
556 Если (Skeleton == nullptr)
558   Возвращает FAttributeBindingDataPtr()
561 Объявляет — FAttributeBindingData* BindingData = new FAttributeBindingData(Binding, SkeletalMesh);
564 Объявляет — const bool bAddRef = false;
565 Возвращает FAttributeBindingDataPtr(BindingData, bAddRef)
```

<a id="sym-336971"></a>

## UE::UAF::__anon751e394d0102

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingDataCache.cpp, строка 14 · function

```
UE::UAF::__anon751e394d0102()
```

Лямбда AST · строки 14–16

```
13 Захват лямбды — []
15 Вызывает GAttributeBindingDataCache.Reset()
```

<a id="sym-336972"></a>

## UE::UAF::Private::FSetBindingAttributeBindingDataCache::FSetBindingAttributeBindingDataCache

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingDataCache.cpp, строка 21 · function

```
UE::UAF::Private::FSetBindingAttributeBindingDataCache::FSetBindingAttributeBindingDataCache(TNonNullPtr<const UAbstractSkeletonSetBinding> InSetBinding)
```

AST · строки 21–25

```
22 Инициализирует — : SkeletonBindingData(MakeAttributeBindingData(InSetBinding, nullptr)) , WeakSetBinding(InSetBinding)
24 Пустое тело функции.
```

<a id="sym-336973"></a>

## UE::UAF::Private::FSetBindingAttributeBindingDataCache::GetOrAdd

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingDataCache.cpp, строка 27 · function

```
FAttributeBindingDataPtr UE::UAF::Private::FSetBindingAttributeBindingDataCache::GetOrAdd(const USkeletalMesh * SkeletalMesh)
```

AST · строки 27–60

```
29 Если (!SkeletalMesh)
31   Возвращает SkeletonBindingData
34 Объявляет — const UAbstractSkeletonSetBinding* SetBinding = WeakSetBinding.Get();
35 Вызывает check(SetBinding)
37 Вызывает check(SkeletalMesh->GetSkeleton() == SetBinding->GetSkeleton())
40 Объявляет — UE::TReadScopeLock Lock(CacheLock);
41 Если (FAttributeBindingDataPtr* CachedBindingData = SkeletalMeshBindingData.Find(SkeletalMesh))
43   Возвращает *CachedBindingData
47 Объявляет — FAttributeBindingDataPtr NewAttributeBindingData = MakeAttributeBindingData(SetBinding, SkeletalMesh);
50 Объявляет — UE::TWriteScopeLock Lock(CacheLock);
53 Если (FAttributeBindingDataPtr* CachedBindingData = SkeletalMeshBindingData.Find(SkeletalMesh))
55   Возвращает *CachedBindingData
58 Возвращает SkeletalMeshBindingData.Add(SkeletalMesh, MoveTemp(NewAttributeBindingData))
```

<a id="sym-336974"></a>

## UE::UAF::FAttributeBindingDataCache::GetOrAdd

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingDataCache.cpp, строка 63 · function

```
FAttributeBindingDataPtr UE::UAF::FAttributeBindingDataCache::GetOrAdd(TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding,const USkeletalMesh * SkeletalMesh)
```

AST · строки 63–101

```
68 Объявляет — FSetBindingAttributeBindingDataCachePtr CachedBindingData = nullptr;
70 Объявляет — UE::TReadScopeLock Lock(CacheLock);
72 Если (FSetBindingAttributeBindingDataCachePtr* CachedBindingDataPtr = SetBindingToCache.Find(SetBinding))
74   Записывает в CachedBindingData значение *CachedBindingDataPtr
78 Если (CachedBindingData)
80   Возвращает CachedBindingData->GetOrAdd(SkeletalMesh)
84 Объявляет — FSetBindingAttributeBindingDataCachePtr SetBindingCache = MakeShared<Private::FSetBindingAttributeBindingDataCache>(SetBinding);
87 Объявляет — UE::TWriteScopeLock Lock(CacheLock);
90 Если (const FSetBindingAttributeBindingDataCachePtr* CachedBindingData = SetBindingToCache.Find(SetBinding))
92   Записывает в SetBindingCache значение *CachedBindingData
94 Иначе
96   Вызывает SetBindingToCache.Add(SetBinding, SetBindingCache)
100 Возвращает SetBindingCache->GetOrAdd(SkeletalMesh)
```

<a id="sym-336975"></a>

## UE::UAF::FAttributeBindingDataCache::ResetSetBinding

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingDataCache.cpp, строка 103 · function

```
void UE::UAF::FAttributeBindingDataCache::ResetSetBinding(TNonNullPtr<const UAbstractSkeletonSetBinding> SetBinding)
```

AST · строки 103–118

```
107 Объявляет — UE::TReadScopeLock Lock(CacheLock);
108 Если (!SetBindingToCache.Contains(SetBinding))
110   Завершает вызов без значения
115 Объявляет — UE::TWriteScopeLock Lock(CacheLock);
116 Вызывает SetBindingToCache.Remove(SetBinding)
```

<a id="sym-336976"></a>

## UE::UAF::FAttributeBindingDataCache::Reset

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeBindingDataCache.cpp, строка 120 · function

```
void UE::UAF::FAttributeBindingDataCache::Reset()
```

AST · строки 120–124

```
122 Объявляет — UE::TWriteScopeLock Lock(CacheLock);
123 Вызывает SetBindingToCache.Reset()
```

<a id="sym-336977"></a>

## UE::UAF::FAttributeNamedSet::FAttributeNamedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeNamedSet.cpp, строка 8 · prototype

```
UE::UAF::FAttributeNamedSet::FAttributeNamedSet()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336978"></a>

## UE::UAF::FAttributeNamedSet::GetBindingData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeNamedSet.cpp, строка 10 · function

```
FAttributeBindingDataPtr UE::UAF::FAttributeNamedSet::GetBindingData() const
```

Возвращает результат FAttributeBindingDataPtr с аргументами Owner, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 10–13

```
12 Возвращает FAttributeBindingDataPtr(Owner, true)
```

<a id="sym-336979"></a>

## UE::UAF::FAttributeNamedSet::GetName

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeNamedSet.cpp, строка 15 · function

```
FName UE::UAF::FAttributeNamedSet::GetName() const
```

AST · строки 15–18

```
17 Возвращает Name
```

<a id="sym-336980"></a>

## UE::UAF::FAttributeNamedSet::GetLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeNamedSet.cpp, строка 20 · function

```
int32 UE::UAF::FAttributeNamedSet::GetLOD() const
```

AST · строки 20–23

```
22 Возвращает LOD
```

<a id="sym-336981"></a>

## UE::UAF::FAttributeNamedSet::NumTypedSets

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeNamedSet.cpp, строка 25 · function

```
int32 UE::UAF::FAttributeNamedSet::NumTypedSets() const
```

Возвращает результат TypedSetMap.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает TypedSetMap.Num()
```

<a id="sym-336982"></a>

## UE::UAF::FAttributeNamedSet::NumLODs

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeNamedSet.cpp, строка 30 · function

```
int32 UE::UAF::FAttributeNamedSet::NumLODs() const
```

AST · строки 30–33

```
32 Возвращает SetNumLODs
```

<a id="sym-336983"></a>

## UE::UAF::FAttributeNamedSet::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeNamedSet.cpp, строка 35 · function

```
bool UE::UAF::FAttributeNamedSet::IsEmpty() const
```

Возвращает результат TypedSetMap.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 35–38

```
37 Возвращает TypedSetMap.IsEmpty()
```

<a id="sym-336984"></a>

## UE::UAF::FAttributeNamedSet::FindTypedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeNamedSet.cpp, строка 40 · function

```
FAttributeTypedSetPtr UE::UAF::FAttributeNamedSet::FindTypedSet(UScriptStruct * Type) const
```

AST · строки 40–48

```
42 Если (FAttributeTypedSet* const* TypedSet = TypedSetMap.Find(Type))
44   Возвращает FAttributeTypedSetPtr(*TypedSet, true)
47 Возвращает FAttributeTypedSetPtr()
```

<a id="sym-336985"></a>

## UE::UAF::FAttributeNamedSet::AtLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeNamedSet.cpp, строка 50 · function

```
FAttributeNamedSetPtr UE::UAF::FAttributeNamedSet::AtLOD(int32 InLOD) const
```

AST · строки 50–62

```
52 Если (InLOD < 0 || InLOD >= SetNumLODs)
55   Возвращает FAttributeNamedSetPtr()
58 Объявляет — const FAttributeNamedSet* FirstLOD = this - LOD;
59 Объявляет — const FAttributeNamedSet* DesiredLOD = FirstLOD + InLOD;
61 Возвращает FAttributeNamedSetPtr(DesiredLOD, true)
```

<a id="sym-336986"></a>

## UE::UAF::FAttributeNamedSet::GetDefaultAttributeValues

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeNamedSet.cpp, строка 64 · function

```
FPoseValueBundlePtr UE::UAF::FAttributeNamedSet::GetDefaultAttributeValues() const
```

Возвращает результат Owner->GetDefaultAttributeValues с аргументами Name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает Owner->GetDefaultAttributeValues(Name)
```

<a id="sym-336987"></a>

## UE::UAF::FAttributeNamedSet::AddRef

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeNamedSet.cpp, строка 69 · function

```
void UE::UAF::FAttributeNamedSet::AddRef() const
```

Передаёт управление Owner->AddRef без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 69–72

```
71 Вызывает Owner->AddRef()
```

<a id="sym-336988"></a>

## UE::UAF::FAttributeNamedSet::Release

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeNamedSet.cpp, строка 74 · function

```
uint32 UE::UAF::FAttributeNamedSet::Release() const
```

Возвращает результат Owner->Release без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–77

```
76 Возвращает Owner->Release()
```

<a id="sym-336989"></a>

## UE::UAF::FAttributeNamedSet::GetRefCount

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeNamedSet.cpp, строка 79 · function

```
uint32 UE::UAF::FAttributeNamedSet::GetRefCount() const
```

Возвращает результат Owner->GetRefCount без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 79–82

```
81 Возвращает Owner->GetRefCount()
```

<a id="sym-336990"></a>

## UE::UAF::FAttributeSetKey::FAttributeSetKey

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeSetKey.cpp, строка 7 · function

```
UE::UAF::FAttributeSetKey::FAttributeSetKey(FAttributeBindingIndex BindingIndex,FAttributeBindingIndex ParentBindingIndex,int32 LOD)
```

AST · строки 7–27

```
9 Если (!BindingIndex.IsValid())
11   Записывает в Value значение 0
12   Завершает вызов без значения
18 Объявляет — const uint64 BindingIndex64 = BindingIndex.GetInt() + 1;
23 Объявляет — const uint64 ParentBindingIndex64 = ParentBindingIndex.IsValid() ? (ParentBindingIndex.GetInt() + 1) : 0;
24 Объявляет — const uint64 LOD64 = LOD;
26 Записывает в Value значение (LOD64 << kLODShift) | (ParentBindingIndex64 << kParentIndexShift) | BindingIndex64
```

<a id="sym-336991"></a>

## UE::UAF::FAttributeTypedSet::FAttributeTypedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 10 · prototype

```
UE::UAF::FAttributeTypedSet::FAttributeTypedSet()
```

Явное объявление · строки 10–10

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-336992"></a>

## UE::UAF::FAttributeTypedSet::GetNamedSet

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 12 · function

```
FAttributeNamedSetPtr UE::UAF::FAttributeTypedSet::GetNamedSet() const
```

Возвращает результат FAttributeNamedSetPtr с аргументами NamedSet, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 12–15

```
14 Возвращает FAttributeNamedSetPtr(NamedSet, true)
```

<a id="sym-336993"></a>

## UE::UAF::FAttributeTypedSet::GetBindingData

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 17 · function

```
FAttributeBindingDataPtr UE::UAF::FAttributeTypedSet::GetBindingData() const
```

Возвращает результат FAttributeBindingDataPtr с аргументами Owner, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–20

```
19 Возвращает FAttributeBindingDataPtr(Owner, true)
```

<a id="sym-336994"></a>

## UE::UAF::FAttributeTypedSet::GetType

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 22 · function

```
UScriptStruct * UE::UAF::FAttributeTypedSet::GetType() const
```

AST · строки 22–25

```
24 Возвращает Type
```

<a id="sym-336995"></a>

## UE::UAF::FAttributeTypedSet::GetLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 27 · function

```
int32 UE::UAF::FAttributeTypedSet::GetLOD() const
```

Возвращает результат NamedSet->GetLOD без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 27–30

```
29 Возвращает NamedSet->GetLOD()
```

<a id="sym-336996"></a>

## UE::UAF::FAttributeTypedSet::Num

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 32 · function

```
int32 UE::UAF::FAttributeTypedSet::Num() const
```

Возвращает результат AttributeKeys.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 32–35

```
34 Возвращает AttributeKeys.Num()
```

<a id="sym-336997"></a>

## UE::UAF::FAttributeTypedSet::NumLODs

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 37 · function

```
int32 UE::UAF::FAttributeTypedSet::NumLODs() const
```

AST · строки 37–40

```
39 Возвращает NamedSet->SetNumLODs
```

<a id="sym-336998"></a>

## UE::UAF::FAttributeTypedSet::IsEmpty

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 42 · function

```
bool UE::UAF::FAttributeTypedSet::IsEmpty() const
```

Возвращает результат AttributeKeys.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает AttributeKeys.IsEmpty()
```

<a id="sym-336999"></a>

## UE::UAF::FAttributeTypedSet::AtLOD

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 47 · function

```
FAttributeTypedSetPtr UE::UAF::FAttributeTypedSet::AtLOD(int32 LOD) const
```

AST · строки 47–59

```
49 Если (LOD < 0 || LOD >= NamedSet->SetNumLODs)
52   Возвращает FAttributeTypedSetPtr()
55 Объявляет — const FAttributeTypedSet* FirstLOD = this - NamedSet->LOD;
56 Объявляет — const FAttributeTypedSet* DesiredLOD = FirstLOD + LOD;
58 Возвращает FAttributeTypedSetPtr(DesiredLOD, true)
```

<a id="sym-337000"></a>

## UE::UAF::FAttributeTypedSet::FindKey

Plugins/Experimental/UAF/UAF/Source/UAF/Private/UAF/Attributes/AttributeTypedSet.cpp, строка 61 · function

```
FAttributeSetKey UE::UAF::FAttributeTypedSet::FindKey(FName AttributeName) const
```

AST · строки 61–85

```
63 Объявляет — const int32 AttributeNameIndex = Algo::LowerBoundBy(AttributeNameToIndexMap, AttributeName, [](const TTuple<FName, uint16>& Entry) { return Entry.Key; }, FNameFastLess());
64 Если (AttributeNameIndex >= AttributeNameToIndexMap.Num())
67   Возвращает FAttributeSetKey()
70 Объявляет — const TTuple<FName, uint16>& Entry = AttributeNameToIndexMap[AttributeNameIndex];
71 Если (Entry.Key != AttributeName)
74   Возвращает FAttributeSetKey()
77 Объявляет — const int32 AttributeIndex = Entry.Value;
78 Если (AttributeIndex >= AttributeKeys.Num())
81   Возвращает FAttributeSetKey()
84 Возвращает AttributeKeys[AttributeIndex]
```

