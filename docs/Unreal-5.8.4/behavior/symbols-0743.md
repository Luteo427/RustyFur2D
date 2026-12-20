# Записи 742001–743000

[По модулям](README.md) · [Предыдущий том](symbols-0742.md) · [Следующий том](symbols-0744.md)

<a id="sym-742001"></a>

## URigVMDetailsViewWrapperObject::IsActive

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 35 · prototype

```
UE_API bool URigVMDetailsViewWrapperObject::IsActive() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739962)

<a id="sym-742002"></a>

## URigVMDetailsViewWrapperObject::GetOrCreateNewInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 37 · prototype

```
UE_API URigVMDetailsViewWrapperObject * URigVMDetailsViewWrapperObject::GetOrCreateNewInstance(const UClass * InWrapperObjectClass,UObject * InOuter)
```

[Разбор связанной реализации](symbols-0740.md#sym-739963)

<a id="sym-742003"></a>

## URigVMDetailsViewWrapperObject::ReturnToPool

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 40 · prototype

```
UE_API void URigVMDetailsViewWrapperObject::ReturnToPool(URigVMDetailsViewWrapperObject * InInstance)
```

[Разбор связанной реализации](symbols-0740.md#sym-739965)

Комментарий исходника

```
Return an instance to the pool for reuse
```

<a id="sym-742004"></a>

## URigVMDetailsViewWrapperObject::ClearClassPool

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 43 · prototype

```
UE_API void URigVMDetailsViewWrapperObject::ClearClassPool(UClass * InClass)
```

[Разбор связанной реализации](symbols-0740.md#sym-739966)

Комментарий исходника

```
Clear pooled instance of a certain class
```

<a id="sym-742005"></a>

## URigVMDetailsViewWrapperObject::ClearAllClassPools

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 46 · prototype

```
UE_API void URigVMDetailsViewWrapperObject::ClearAllClassPools()
```

[Разбор связанной реализации](symbols-0740.md#sym-739967)

Комментарий исходника

```
Clear all pooled instances (call on module shutdown)
```

<a id="sym-742006"></a>

## URigVMDetailsViewWrapperObject::GetWrappedNodeNotation

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 48 · prototype

```
UE_API FString URigVMDetailsViewWrapperObject::GetWrappedNodeNotation() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739968)

<a id="sym-742007"></a>

## URigVMDetailsViewWrapperObject::IsChildOf

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 50 · function

```
bool URigVMDetailsViewWrapperObject::IsChildOf(const UStruct * InStruct) const
```

AST · строки 50–54

```
52 Объявляет — const UScriptStruct* WrappedStruct = GetWrappedStruct();
53 Возвращает WrappedStruct && WrappedStruct->IsChildOf(InStruct)
```

<a id="sym-742008"></a>

## URigVMDetailsViewWrapperObject::IsChildOf

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 57 · function

```
bool URigVMDetailsViewWrapperObject::IsChildOf() const
```

AST · строки 57–60

```
59 Возвращает IsChildOf(T::StaticStruct())
```

<a id="sym-742009"></a>

## URigVMDetailsViewWrapperObject::SetContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 62 · prototype

```
UE_API void URigVMDetailsViewWrapperObject::SetContent(const uint8 * InStructMemory,const UStruct * InStruct)
```

[Разбор связанной реализации](symbols-0740.md#sym-739969)

<a id="sym-742010"></a>

## URigVMDetailsViewWrapperObject::GetContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 63 · prototype

```
UE_API void URigVMDetailsViewWrapperObject::GetContent(uint8 * OutStructMemory,const UStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0740.md#sym-739970)

<a id="sym-742011"></a>

## URigVMDetailsViewWrapperObject::SetContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 64 · prototype

```
UE_API void URigVMDetailsViewWrapperObject::SetContent(URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0740.md#sym-739971)

<a id="sym-742012"></a>

## URigVMDetailsViewWrapperObject::GetContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 67 · function

```
T URigVMDetailsViewWrapperObject::GetContent() const
```

AST · строки 67–74

```
69 Вызывает check(IsChildOf<T>())
71 Объявляет — T Result;
72 Вызывает GetContent((uint8*)&Result, T::StaticStruct())
73 Возвращает Result
```

<a id="sym-742013"></a>

## URigVMDetailsViewWrapperObject::SetContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 77 · function

```
void URigVMDetailsViewWrapperObject::SetContent(const T & InValue)
```

AST · строки 77–82

```
79 Вызывает check(IsChildOf<T>())
81 Вызывает SetContent((const uint8*)&InValue, T::StaticStruct())
```

<a id="sym-742014"></a>

## URigVMDetailsViewWrapperObject::GetSubject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 84 · prototype

```
UE_API UObject * URigVMDetailsViewWrapperObject::GetSubject() const
```

[Разбор связанной реализации](symbols-0740.md#sym-739972)

<a id="sym-742015"></a>

## URigVMDetailsViewWrapperObject::SetSubject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 85 · prototype

```
UE_API void URigVMDetailsViewWrapperObject::SetSubject(UObject * InSubject)
```

[Разбор связанной реализации](symbols-0740.md#sym-739973)

<a id="sym-742016"></a>

## URigVMDetailsViewWrapperObject::GetWrappedPropertyChangedChainEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 87 · function

```
FWrappedPropertyChangedChainEvent & URigVMDetailsViewWrapperObject::GetWrappedPropertyChangedChainEvent()
```

Границы Ctags · строки 87–87

```
87 Возвращает WrappedPropertyChangedChainEvent
```

<a id="sym-742017"></a>

## URigVMDetailsViewWrapperObject::PostEditChangeChainProperty

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 88 · prototype

```
UE_API void URigVMDetailsViewWrapperObject::PostEditChangeChainProperty(FPropertyChangedChainEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0740.md#sym-739974)

<a id="sym-742018"></a>

## URigVMDetailsViewWrapperObject::ResetForReuse

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 93 · prototype

```
void URigVMDetailsViewWrapperObject::ResetForReuse()
```

[Разбор связанной реализации](symbols-0740.md#sym-739975)

Комментарий исходника

```
Reset instance state for reuse
```

<a id="sym-742019"></a>

## URigVMDetailsViewWrapperObject::CopyPropertiesForUnrelatedStructs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 95 · prototype

```
UE_API void URigVMDetailsViewWrapperObject::CopyPropertiesForUnrelatedStructs(uint8 * InTargetMemory,const UStruct * InTargetStruct,const uint8 * InSourceMemory,const UStruct * InSourceStruct)
```

[Разбор связанной реализации](symbols-0740.md#sym-739976)

<a id="sym-742020"></a>

## URigVMDetailsViewWrapperObject::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 96 · prototype

```
UE_API void URigVMDetailsViewWrapperObject::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0740.md#sym-739977)

<a id="sym-742021"></a>

## URigVMDetailsViewWrapperObject::SetContentForPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 97 · prototype

```
UE_API void URigVMDetailsViewWrapperObject::SetContentForPin(URigVMPin * InPin)
```

[Разбор связанной реализации](symbols-0740.md#sym-739978)

<a id="sym-742022"></a>

## URigVMDetailsViewWrapperObject::FPerClassInfo::FPerClassInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 104 · function

```
URigVMDetailsViewWrapperObject::FPerClassInfo::FPerClassInfo()
```

AST · строки 104–107

```
105 Инициализирует — : Notation() , ScriptStruct(nullptr)
107 Пустое тело функции.
```

<a id="sym-742023"></a>

## URigVMDetailsViewWrapperObject::FPerClassInfo::FPerClassInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 109 · function

```
URigVMDetailsViewWrapperObject::FPerClassInfo::FPerClassInfo(UScriptStruct * InScriptStruct)
```

AST · строки 109–112

```
110 Инициализирует — : Notation() , ScriptStruct(InScriptStruct)
112 Пустое тело функции.
```

<a id="sym-742024"></a>

## URigVMDetailsViewWrapperObject::FPerClassInfo::FPerClassInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 114 · function

```
URigVMDetailsViewWrapperObject::FPerClassInfo::FPerClassInfo(const FString & InNotation)
```

AST · строки 114–117

```
115 Инициализирует — : Notation(InNotation) , ScriptStruct(nullptr)
117 Пустое тело функции.
```

<a id="sym-742025"></a>

## URigVMDetailsViewWrapperObject::GetTypeHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 119 · function

```
uint32 URigVMDetailsViewWrapperObject::GetTypeHash(const FPerClassInfo & Info)
```

AST · строки 119–122

```
121 Возвращает HashCombine(GetTypeHash(Info.Notation), GetTypeHash(Info.ScriptStruct))
```

<a id="sym-742026"></a>

## URigVMDetailsViewWrapperObject::FPerClassInfo::operator ==

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 124 · function

```
bool URigVMDetailsViewWrapperObject::FPerClassInfo::operator ==(const FPerClassInfo & Other) const
```

AST · строки 124–127

```
126 Возвращает Notation == Other.Notation && ScriptStruct == Other.ScriptStruct
```

<a id="sym-742027"></a>

## URigVMDetailsViewWrapperObject::FPerClassInfo::operator !=

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMDetailsViewWrapperObject.h, строка 129 · function

```
bool URigVMDetailsViewWrapperObject::FPerClassInfo::operator !=(const FPerClassInfo & Other) const
```

AST · строки 129–132

```
131 Возвращает Notation != Other.Notation || ScriptStruct != Other.ScriptStruct
```

<a id="sym-742028"></a>

## DECLARE_MULTICAST_DELEGATE_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 40 · prototype

```
DECLARE_MULTICAST_DELEGATE_TwoParams(FRigVMEditorClosed,const IRigVMEditor *,FRigVMEditorAssetInterfacePtr)
```

Явное объявление · строки 40–40

```
Объявляет многоадресный делегат. Аргументы объявления — (FRigVMEditorClosed,const IRigVMEditor *,FRigVMEditorAssetInterfacePtr). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-742029"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 41 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(FReply,FRigVMEditorKeyDownDelegate,const FGeometry &,const FKeyEvent &)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (FReply,FRigVMEditorKeyDownDelegate,const FGeometry &,const FKeyEvent &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-742030"></a>

## FRigVMEditorModes::GetLocalizedMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 63 · function

```
FText FRigVMEditorModes::GetLocalizedMode(const FName InMode)
```

AST · строки 63–76

```
65 Объявляет — static TMap< FName, FText > LocModes;
67 Если (LocModes.Num() == 0)
69   Вызывает LocModes.Add(RigVMEditorMode, NSLOCTEXT("RigVMEditorModes", "RigVMEditorMode", "RigVM"))
72 Вызывает check(InMode != NAME_None)
73 Объявляет — const FText* OutDesc = LocModes.Find(InMode);
74 Вызывает check(OutDesc)
75 Возвращает *OutDesc
```

<a id="sym-742031"></a>

## FRigVMEditorModes::FRigVMEditorModes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 78 · function

```
FRigVMEditorModes::FRigVMEditorModes()
```

AST · строки 78–78

```
78 Пустое тело функции.
```

<a id="sym-742032"></a>

## FRigVMCustomDebugObject::FRigVMCustomDebugObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 91 · function

```
FRigVMCustomDebugObject::FRigVMCustomDebugObject()
```

AST · строки 91–94

```
92 Инициализирует — : Object(nullptr)
93 Пустое тело функции.
```

<a id="sym-742033"></a>

## FRigVMCustomDebugObject::FRigVMCustomDebugObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 96 · function

```
FRigVMCustomDebugObject::FRigVMCustomDebugObject(UObject * InObject,const FString & InLabel)
```

AST · строки 96–100

```
97 Инициализирует — : Object(InObject) , NameOverride(InLabel)
99 Пустое тело функции.
```

<a id="sym-742034"></a>

## IRigVMEditor::GetHostingApp

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 107 · prototype

```
TSharedPtr<FAssetEditorToolkit> IRigVMEditor::GetHostingApp()
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742035"></a>

## IRigVMEditor::GetRigVMBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 109 · function

```
URigVMBlueprint * IRigVMEditor::GetRigVMBlueprint() const
```

AST · строки 109–109

```
109 Возвращает Cast<URigVMBlueprint>(GetRigVMAssetInterface().GetObject())
```

<a id="sym-742036"></a>

## IRigVMEditor::GetRigVMAssetInterface

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 110 · prototype

```
FRigVMEditorAssetInterfacePtr IRigVMEditor::GetRigVMAssetInterface() const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742037"></a>

## IRigVMEditor::GetObjectsCurrentlyBeingEdited

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 111 · prototype

```
const TArray<UObject * > * IRigVMEditor::GetObjectsCurrentlyBeingEdited() const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742038"></a>

## IRigVMEditor::GetRigVMHost

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 112 · prototype

```
URigVMHost * IRigVMEditor::GetRigVMHost() const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742039"></a>

## IRigVMEditor::GetTabManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 114 · prototype

```
TSharedPtr<FTabManager> IRigVMEditor::GetTabManager()
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742040"></a>

## IRigVMEditor::GetGraphExplorerWidgetID

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 115 · prototype

```
FName IRigVMEditor::GetGraphExplorerWidgetID()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742041"></a>

## IRigVMEditor::GetRigVMInspector

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 116 · prototype

```
TSharedPtr<class SRigVMDetailsInspector> IRigVMEditor::GetRigVMInspector() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742042"></a>

## IRigVMEditor::GetGraphExplorerWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 117 · prototype

```
TSharedPtr<SRigVMEditorGraphExplorer> IRigVMEditor::GetGraphExplorerWidget()
```

Явное объявление · строки 117–117

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742043"></a>

## IRigVMEditor::GetKismetInspector

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 119 · prototype

```
TSharedPtr<class SKismetInspector> IRigVMEditor::GetKismetInspector() const
```

Явное объявление · строки 119–119

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742044"></a>

## IRigVMEditor::GetIsContextSensitive

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 122 · prototype

```
bool IRigVMEditor::GetIsContextSensitive()
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742045"></a>

## IRigVMEditor::SetIsContextSensitive

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 123 · prototype

```
void IRigVMEditor::SetIsContextSensitive(const bool bIsContextSensitive)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742046"></a>

## IRigVMEditor::SetGraphExplorerWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 125 · prototype

```
void IRigVMEditor::SetGraphExplorerWidget(TSharedPtr<SRigVMEditorGraphExplorer> InWidget)
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742047"></a>

## IRigVMEditor::GetPinTypeSelectorFilters

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 127 · prototype

```
void IRigVMEditor::GetPinTypeSelectorFilters(TArray<TSharedPtr<class IPinTypeSelectorFilter>> & OutFilters) const
```

Явное объявление · строки 127–127

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742048"></a>

## IRigVMEditor::DECLARE_EVENT

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 129 · prototype

```
IRigVMEditor::DECLARE_EVENT(IRigVMEditor,FOnRefreshEvent)
```

Явное объявление · строки 129–129

```
Объявляет событие. Аргументы объявления — (IRigVMEditor,FOnRefreshEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:32  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void())
```

<a id="sym-742049"></a>

## IRigVMEditor::OnRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 130 · prototype

```
FOnRefreshEvent IRigVMEditor::OnRefresh()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742050"></a>

## IRigVMEditor::ForceEditorRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 131 · prototype

```
void IRigVMEditor::ForceEditorRefresh(ERefreshRigVMEditorReason::Type Reason=ERefreshRigVMEditorReason::UnknownReason)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742051"></a>

## IRigVMEditor::DECLARE_EVENT_OneParam

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 133 · prototype

```
IRigVMEditor::DECLARE_EVENT_OneParam(IRigVMEditor,FPreviewHostUpdated,IRigVMEditor *)
```

Явное объявление · строки 133–133

```
Объявляет событие. Аргументы объявления — (IRigVMEditor,FPreviewHostUpdated,IRigVMEditor *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-742052"></a>

## IRigVMEditor::OnPreviewHostUpdated

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 134 · prototype

```
FPreviewHostUpdated & IRigVMEditor::OnPreviewHostUpdated()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742053"></a>

## IRigVMEditor::OnEditorClosed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 136 · prototype

```
FRigVMEditorClosed & IRigVMEditor::OnEditorClosed()
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742054"></a>

## IRigVMEditor::GetKeyDownDelegate

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 137 · prototype

```
FRigVMEditorKeyDownDelegate & IRigVMEditor::GetKeyDownDelegate()
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742055"></a>

## IRigVMEditor::GetFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 138 · prototype

```
UEdGraph * IRigVMEditor::GetFocusedGraph() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742056"></a>

## IRigVMEditor::GetFocusedModel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 139 · prototype

```
URigVMGraph * IRigVMEditor::GetFocusedModel() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742057"></a>

## IRigVMEditor::GetNotifyHook

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 140 · prototype

```
FNotifyHook * IRigVMEditor::GetNotifyHook()
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742058"></a>

## IRigVMEditor::GetFocusedGraphEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 141 · prototype

```
TWeakPtr<class SGraphEditor> IRigVMEditor::GetFocusedGraphEditor()
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742059"></a>

## IRigVMEditor::InEditingMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 143 · prototype

```
bool IRigVMEditor::InEditingMode() const
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742060"></a>

## IRigVMEditor::IsEditable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 144 · prototype

```
bool IRigVMEditor::IsEditable(UEdGraph * InGraph) const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742061"></a>

## IRigVMEditor::OnGraphNodeDropToPerform

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 146 · prototype

```
void IRigVMEditor::OnGraphNodeDropToPerform(TSharedPtr<FDragDropOperation> InDragDropOp,UEdGraph * InGraph,const FVector2f & InNodePosition,const FVector2f & InScreenPosition)
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742062"></a>

## IRigVMEditor::GetToolkitCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 147 · prototype

```
TSharedRef<FUICommandList> IRigVMEditor::GetToolkitCommands()
```

Явное объявление · строки 147–147

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742063"></a>

## IRigVMEditor::SelectLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 149 · prototype

```
bool IRigVMEditor::SelectLocalVariable(const UEdGraph * Graph,const FName & VariableName)
```

Явное объявление · строки 149–149

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742064"></a>

## IRigVMEditor::SelectVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 150 · prototype

```
bool IRigVMEditor::SelectVariable(const FName & VariableName)
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742065"></a>

## IRigVMEditor::JumpToHyperlink

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 151 · prototype

```
void IRigVMEditor::JumpToHyperlink(const UObject * ObjectReference,bool bRequestRename=false)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742066"></a>

## IRigVMEditor::OnAddNewLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 152 · prototype

```
void IRigVMEditor::OnAddNewLocalVariable()
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742067"></a>

## IRigVMEditor::CanAddNewLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 153 · prototype

```
bool IRigVMEditor::CanAddNewLocalVariable() const
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742068"></a>

## IRigVMEditor::OnAddNewVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 154 · prototype

```
void IRigVMEditor::OnAddNewVariable()
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742069"></a>

## IRigVMEditor::OnPasteNewLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 155 · prototype

```
void IRigVMEditor::OnPasteNewLocalVariable(const FBPVariableDescription & VariableDescription)
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742070"></a>

## IRigVMEditor::AddNewFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 156 · prototype

```
void IRigVMEditor::AddNewFunctionVariant(const UEdGraph * InOriginalFunction)
```

Явное объявление · строки 156–156

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742071"></a>

## IRigVMEditor::OpenDocument

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 157 · prototype

```
TSharedPtr<SDockTab> IRigVMEditor::OpenDocument(const UObject * DocumentID,FDocumentTracker::EOpenDocumentCause Cause)
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742072"></a>

## IRigVMEditor::OnNewDocumentClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 169 · prototype

```
void IRigVMEditor::OnNewDocumentClicked(ECreatedDocumentType GraphType)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742073"></a>

## IRigVMEditor::SummonSearchUI

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 170 · prototype

```
void IRigVMEditor::SummonSearchUI(bool bSetFindWithinBlueprint,FString NewSearchTerms=FString (),bool bSelectFirstResult=false)
```

Явное объявление · строки 170–170

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742074"></a>

## IRigVMEditor::GetDebugObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 172 · prototype

```
void IRigVMEditor::GetDebugObjects(TArray<FRigVMCustomDebugObject> & DebugList) const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742075"></a>

## IRigVMEditor::OnlyShowCustomDebugObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 173 · prototype

```
bool IRigVMEditor::OnlyShowCustomDebugObjects() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742076"></a>

## IRigVMEditor::GetCustomDebugObjectLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 174 · prototype

```
FString IRigVMEditor::GetCustomDebugObjectLabel(UObject * ObjectBeingDebugged) const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742077"></a>

## IRigVMEditor::OpenGraphAndBringToFront

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 176 · prototype

```
TSharedPtr<SGraphEditor> IRigVMEditor::OpenGraphAndBringToFront(UEdGraph * Graph,bool bSetFocus=true)
```

Явное объявление · строки 176–176

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742078"></a>

## IRigVMEditor::ZoomToSelection_Clicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 177 · prototype

```
void IRigVMEditor::ZoomToSelection_Clicked()
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742079"></a>

## IRigVMEditor::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 179 · prototype

```
void IRigVMEditor::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742080"></a>

## IRigVMEditor::OnFinishedChangingProperties

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 180 · prototype

```
void IRigVMEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Явное объявление · строки 180–180

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742081"></a>

## IRigVMEditor::GetPreviewScene

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 181 · prototype

```
FPreviewScene * IRigVMEditor::GetPreviewScene()
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742082"></a>

## IRigVMEditor::IsRunGraphOnceOn

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 183 · prototype

```
bool IRigVMEditor::IsRunGraphOnceOn() const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742083"></a>

## IRigVMEditor::CanRunGraphOnce

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 184 · prototype

```
bool IRigVMEditor::CanRunGraphOnce() const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742084"></a>

## IRigVMEditor::IsDetailsPanelEditingGlobalOptions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 186 · prototype

```
bool IRigVMEditor::IsDetailsPanelEditingGlobalOptions() const
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742085"></a>

## IRigVMEditor::IsDetailsPanelEditingClassDefaults

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 187 · prototype

```
bool IRigVMEditor::IsDetailsPanelEditingClassDefaults() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742086"></a>

## IRigVMEditor::SharedRef

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 191 · prototype

```
TSharedRef<IRigVMEditor> IRigVMEditor::SharedRef()
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742087"></a>

## IRigVMEditor::SharedRef

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 192 · prototype

```
TSharedRef<const IRigVMEditor> IRigVMEditor::SharedRef() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742088"></a>

## IRigVMEditor::GetHostingApp

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 195 · prototype

```
const TSharedPtr<FAssetEditorToolkit> IRigVMEditor::GetHostingApp() const
```

Явное объявление · строки 195–195

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742089"></a>

## IRigVMEditor::InitAssetEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 196 · prototype

```
void IRigVMEditor::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const FName AppIdentifier,const TSharedRef<FTabManager::FLayout> & StandaloneDefaultLayout,const bool bCreateDefaultStandaloneMenu,const bool bCreateDefaultToolbar,const TArray<UObject * > & ObjectsToEdit,const bool bInIsToolbarFocusable=false,const bool bInUseSmallToolbarIcons=false,const TOptional<EAssetOpenMethod> & InOpenMethod=TOptional<EAssetOpenMethod> ())
```

Явное объявление · строки 196–196

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742090"></a>

## IRigVMEditor::CreateEditorToolbar

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 197 · prototype

```
void IRigVMEditor::CreateEditorToolbar()
```

Явное объявление · строки 197–197

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742091"></a>

## IRigVMEditor::CommonInitialization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 198 · prototype

```
void IRigVMEditor::CommonInitialization(const TArray<FRigVMEditorAssetInterfacePtr> & InitBlueprints,bool bShouldOpenInDefaultsMode)
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742092"></a>

## IRigVMEditor::GetDocumentManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 199 · prototype

```
TSharedPtr<FDocumentTracker> IRigVMEditor::GetDocumentManager() const
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742093"></a>

## IRigVMEditor::AddApplicationMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 200 · prototype

```
void IRigVMEditor::AddApplicationMode(FName ModeName,TSharedRef<FApplicationMode> Mode)
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742094"></a>

## IRigVMEditor::RegenerateMenusAndToolbars

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 201 · prototype

```
void IRigVMEditor::RegenerateMenusAndToolbars()
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742095"></a>

## IRigVMEditor::SetCurrentMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 202 · prototype

```
void IRigVMEditor::SetCurrentMode(FName NewMode)
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742096"></a>

## IRigVMEditor::GetToolkitEditorModeManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 203 · prototype

```
FEditorModeTools & IRigVMEditor::GetToolkitEditorModeManager() const
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742097"></a>

## IRigVMEditor::PostLayoutBlueprintEditorInitialization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 204 · prototype

```
void IRigVMEditor::PostLayoutBlueprintEditorInitialization()
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742098"></a>

## IRigVMEditor::FindOpenTabsContainingDocument

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 205 · prototype

```
bool IRigVMEditor::FindOpenTabsContainingDocument(const UObject * DocumentID,TArray<TSharedPtr<SDockTab>> & Results)
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742099"></a>

## IRigVMEditor::CloseDocumentTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 206 · prototype

```
void IRigVMEditor::CloseDocumentTab(const UObject * DocumentID)
```

Явное объявление · строки 206–206

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742100"></a>

## IRigVMEditor::CreateEditorMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 207 · prototype

```
TSharedPtr<FApplicationMode> IRigVMEditor::CreateEditorMode()
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742101"></a>

## IRigVMEditor::GetEditorAppName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 208 · prototype

```
const FName IRigVMEditor::GetEditorAppName() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742102"></a>

## IRigVMEditor::GetEditingBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 209 · prototype

```
const TArray<UObject * > & IRigVMEditor::GetEditingBlueprints() const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742103"></a>

## IRigVMEditor::GetToolkitHost

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 210 · prototype

```
const TSharedRef<IToolkitHost> IRigVMEditor::GetToolkitHost() const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742104"></a>

## IRigVMEditor::IsHosted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 211 · prototype

```
bool IRigVMEditor::IsHosted() const
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742105"></a>

## IRigVMEditor::BringToolkitToFrontImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 212 · prototype

```
void IRigVMEditor::BringToolkitToFrontImpl()
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742106"></a>

## IRigVMEditor::InitToolMenuContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 213 · prototype

```
void IRigVMEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742107"></a>

## IRigVMEditor::GetGraphEditorTabFactory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 214 · prototype

```
TWeakPtr<FDocumentTabFactory> IRigVMEditor::GetGraphEditorTabFactory() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742108"></a>

## IRigVMEditor::TransactionObjectAffectsBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 215 · prototype

```
bool IRigVMEditor::TransactionObjectAffectsBlueprint(UObject * InTransactedObject)
```

Явное объявление · строки 215–215

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742109"></a>

## IRigVMEditor::GetLastPinTypeUsed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 216 · prototype

```
FEdGraphPinType IRigVMEditor::GetLastPinTypeUsed()
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742110"></a>

## IRigVMEditor::LogSimpleMessage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 217 · prototype

```
void IRigVMEditor::LogSimpleMessage(const FText & MessageText)
```

Явное объявление · строки 217–217

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742111"></a>

## IRigVMEditor::RenameNewlyAddedAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 218 · prototype

```
void IRigVMEditor::RenameNewlyAddedAction(FName InActionName)
```

Явное объявление · строки 218–218

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742112"></a>

## IRigVMEditor::GetSelectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 219 · prototype

```
FGraphPanelSelectionSet IRigVMEditor::GetSelectedNodes() const
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742113"></a>

## IRigVMEditor::SetUISelectionState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 220 · prototype

```
void IRigVMEditor::SetUISelectionState(FName SelectionOwner)
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742114"></a>

## IRigVMEditor::AnalyticsTrackNodeEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 221 · prototype

```
void IRigVMEditor::AnalyticsTrackNodeEvent(IRigVMEditorAssetInterface * Blueprint,UEdGraphNode * GraphNode,bool bNodeDelete=false) const
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742115"></a>

## IRigVMEditor::PostUndo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 222 · prototype

```
void IRigVMEditor::PostUndo(bool bSuccess)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742116"></a>

## IRigVMEditor::PostRedo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 223 · prototype

```
void IRigVMEditor::PostRedo(bool bSuccess)
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742117"></a>

## IRigVMEditor::GetCurrentlySelectedPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 224 · prototype

```
UEdGraphPin * IRigVMEditor::GetCurrentlySelectedPin() const
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742118"></a>

## IRigVMEditor::CreateDefaultCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 225 · prototype

```
void IRigVMEditor::CreateDefaultCommands()
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742119"></a>

## IRigVMEditor::CreateGraphEditorWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 226 · prototype

```
TSharedRef<SGraphEditor> IRigVMEditor::CreateGraphEditorWidget(TSharedRef<class FTabInfo> InTabInfo,class UEdGraph * InGraph)
```

Явное объявление · строки 226–226

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742120"></a>

## IRigVMEditor::CompileImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 227 · prototype

```
void IRigVMEditor::CompileImpl()
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742121"></a>

## IRigVMEditor::SaveAsset_Execute_Impl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 228 · prototype

```
void IRigVMEditor::SaveAsset_Execute_Impl()
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742122"></a>

## IRigVMEditor::SaveAssetAs_Execute_Impl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 229 · prototype

```
void IRigVMEditor::SaveAssetAs_Execute_Impl()
```

Явное объявление · строки 229–229

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742123"></a>

## IRigVMEditor::IsGraphInCurrentBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 230 · prototype

```
bool IRigVMEditor::IsGraphInCurrentBlueprint(const UEdGraph * InGraph) const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742124"></a>

## IRigVMEditor::IsEditableImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 231 · prototype

```
bool IRigVMEditor::IsEditableImpl(UEdGraph * InGraph) const
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742125"></a>

## IRigVMEditor::JumpToNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 232 · prototype

```
void IRigVMEditor::JumpToNode(const class UEdGraphNode * Node,bool bRequestRename=false)
```

Явное объявление · строки 232–232

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742126"></a>

## IRigVMEditor::JumpToPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 233 · prototype

```
void IRigVMEditor::JumpToPin(const class UEdGraphPin * Pin)
```

Явное объявление · строки 233–233

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742127"></a>

## IRigVMEditor::AddToolbarExtender

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 234 · prototype

```
void IRigVMEditor::AddToolbarExtender(TSharedPtr<FExtender> Extender)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742128"></a>

## IRigVMEditor::RemoveToolbarExtender

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 235 · prototype

```
void IRigVMEditor::RemoveToolbarExtender(TSharedPtr<FExtender> Extender)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742129"></a>

## IRigVMEditor::AddMenuExtender

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 236 · prototype

```
void IRigVMEditor::AddMenuExtender(TSharedPtr<FExtender> Extender)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742130"></a>

## IRigVMEditor::RemoveMenuExtender

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 237 · prototype

```
void IRigVMEditor::RemoveMenuExtender(TSharedPtr<FExtender> Extender)
```

Явное объявление · строки 237–237

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742131"></a>

## IRigVMEditor::GetCompilerResultsListing

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 238 · prototype

```
TSharedPtr<class IMessageLogListing> IRigVMEditor::GetCompilerResultsListing()
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742132"></a>

## IRigVMEditor::OnBlueprintChangedInnerImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 239 · prototype

```
void IRigVMEditor::OnBlueprintChangedInnerImpl(IRigVMEditorAssetInterface * InBlueprint,bool bIsJustBeingCompiled=false)
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742133"></a>

## IRigVMEditor::RefreshEditorsImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 240 · prototype

```
void IRigVMEditor::RefreshEditorsImpl(ERefreshRigVMEditorReason::Type Reason=ERefreshRigVMEditorReason::UnknownReason)
```

Явное объявление · строки 240–240

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742134"></a>

## IRigVMEditor::SetupGraphEditorEventsImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 241 · prototype

```
void IRigVMEditor::SetupGraphEditorEventsImpl(UEdGraph * InGraph,SGraphEditor::FGraphEditorEvents & InEvents)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742135"></a>

## IRigVMEditor::OnCreateGraphActionMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 242 · prototype

```
FActionMenuContent IRigVMEditor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742136"></a>

## IRigVMEditor::AddReferencedObjectsImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 243 · prototype

```
void IRigVMEditor::AddReferencedObjectsImpl(FReferenceCollector & Collector)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742137"></a>

## IRigVMEditor::GetGraphAppearanceImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 244 · prototype

```
FGraphAppearanceInfo IRigVMEditor::GetGraphAppearanceImpl(class UEdGraph * InGraph) const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742138"></a>

## IRigVMEditor::NotifyPreChangeImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 245 · prototype

```
void IRigVMEditor::NotifyPreChangeImpl(FProperty * PropertyAboutToChange)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742139"></a>

## IRigVMEditor::NotifyPostChangeImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 246 · prototype

```
void IRigVMEditor::NotifyPostChangeImpl(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742140"></a>

## IRigVMEditor::GetSelectedVariableName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 247 · prototype

```
FName IRigVMEditor::GetSelectedVariableName()
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742141"></a>

## IRigVMEditor::IsNodeTitleVisible

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 248 · prototype

```
bool IRigVMEditor::IsNodeTitleVisible(const UEdGraphNode * Node,bool bRequestRename)
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742142"></a>

## IRigVMEditor::EditClassDefaults_Clicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 249 · prototype

```
void IRigVMEditor::EditClassDefaults_Clicked()
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742143"></a>

## IRigVMEditor::EditGlobalOptions_Clicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 250 · prototype

```
void IRigVMEditor::EditGlobalOptions_Clicked()
```

Явное объявление · строки 250–250

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742144"></a>

## IRigVMEditor::TryInvokingDetailsTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 251 · prototype

```
void IRigVMEditor::TryInvokingDetailsTab(bool bFlash=true)
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742145"></a>

## IRigVMEditor::RefreshInspector

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 252 · prototype

```
void IRigVMEditor::RefreshInspector()
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742146"></a>

## IRigVMEditor::RefreshStandAloneDefaultsEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 253 · prototype

```
void IRigVMEditor::RefreshStandAloneDefaultsEditor()
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742147"></a>

## IRigVMEditor::RestoreEditedObjectState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 254 · prototype

```
void IRigVMEditor::RestoreEditedObjectState()
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742148"></a>

## IRigVMEditor::SetupViewForBlueprintEditingMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 255 · prototype

```
void IRigVMEditor::SetupViewForBlueprintEditingMode()
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742149"></a>

## IRigVMEditor::RegisterToolbarTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 256 · prototype

```
void IRigVMEditor::RegisterToolbarTab(const TSharedRef<class FTabManager> & TabManager)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742150"></a>

## IRigVMEditor::AddCompileWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 257 · prototype

```
void IRigVMEditor::AddCompileWidget(FToolBarBuilder & ToolbarBuilder)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742151"></a>

## IRigVMEditor::AddSettingsAndDefaultWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 258 · prototype

```
void IRigVMEditor::AddSettingsAndDefaultWidget(FToolBarBuilder & ToolbarBuilder)
```

Явное объявление · строки 258–258

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742152"></a>

## IRigVMEditor::AddFindWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 259 · prototype

```
void IRigVMEditor::AddFindWidget(FToolBarBuilder & ToolbarBuilder)
```

Явное объявление · строки 259–259

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742153"></a>

## IRigVMEditor::AddSelectedDebugObjectWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 260 · prototype

```
void IRigVMEditor::AddSelectedDebugObjectWidget(FToolBarBuilder & ToolbarBuilder)
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742154"></a>

## IRigVMEditor::AddAutoCompileWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 261 · prototype

```
void IRigVMEditor::AddAutoCompileWidget(FToolBarBuilder & ToolbarBuilder)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742155"></a>

## IRigVMEditor::AddRunOnceWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 262 · prototype

```
void IRigVMEditor::AddRunOnceWidget(FToolBarBuilder & ToolbarBuilder)
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-742156"></a>

## FRigVMEditorBase::InitRigVMEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 276 · prototype

```
UE_API void FRigVMEditorBase::InitRigVMEditor(const EToolkitMode::Type Mode,const TSharedPtr<class IToolkitHost> & InitToolkitHost,FRigVMEditorAssetInterfacePtr InRigVMBlueprint)
```

[Разбор связанной реализации](symbols-0740.md#sym-739995)

Комментарий исходника

```
Edits the specified asset(s)

@param	Mode					Mode that this editor should operate in
@param	InitToolkitHost			When Mode is WorldCentric, this is the level editor instance to spawn this editor within
@param	InRigVMBlueprint	The blueprint object to start editing.
```

<a id="sym-742157"></a>

## FRigVMEditorBase::GetFromAssetEditorInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 278 · prototype

```
UE_API FRigVMEditorBase * FRigVMEditorBase::GetFromAssetEditorInstance(IAssetEditorInstance * Instance)
```

[Разбор связанной реализации](symbols-0740.md#sym-739994)

<a id="sym-742158"></a>

## FRigVMEditorBase::GetRigVMBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 281 · prototype

```
UE_API URigVMBlueprint * FRigVMEditorBase::GetRigVMBlueprint() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740004)

Комментарий исходника

```
returns the blueprint being edited
```

<a id="sym-742159"></a>

## FRigVMEditorBase::GetRigVMAssetInterface

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 282 · prototype

```
UE_API FRigVMEditorAssetInterfacePtr FRigVMEditorBase::GetRigVMAssetInterface() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740005)

<a id="sym-742160"></a>

## FRigVMEditorBase::HandleJumpToHyperlink

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 284 · prototype

```
UE_API void FRigVMEditorBase::HandleJumpToHyperlink(const UObject * InSubject)
```

[Разбор связанной реализации](symbols-0741.md#sym-740107)

<a id="sym-742161"></a>

## FRigVMEditorBase::Compile

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 286 · prototype

```
UE_API void FRigVMEditorBase::Compile()
```

[Разбор связанной реализации](symbols-0741.md#sym-740050)

<a id="sym-742162"></a>

## FRigVMEditorBase::IsCompilingEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 287 · prototype

```
UE_API bool FRigVMEditorBase::IsCompilingEnabled() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740054)

<a id="sym-742163"></a>

## FRigVMEditorBase::DeleteSelectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 289 · prototype

```
UE_API void FRigVMEditorBase::DeleteSelectedNodes()
```

[Разбор связанной реализации](symbols-0741.md#sym-740022)

<a id="sym-742164"></a>

## FRigVMEditorBase::CanDeleteNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 290 · prototype

```
UE_API bool FRigVMEditorBase::CanDeleteNodes() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740023)

<a id="sym-742165"></a>

## FRigVMEditorBase::CopySelectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 291 · prototype

```
UE_API void FRigVMEditorBase::CopySelectedNodes()
```

[Разбор связанной реализации](symbols-0741.md#sym-740024)

<a id="sym-742166"></a>

## FRigVMEditorBase::CanCopyNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 292 · prototype

```
UE_API bool FRigVMEditorBase::CanCopyNodes() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740025)

<a id="sym-742167"></a>

## FRigVMEditorBase::PasteNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 293 · prototype

```
UE_API void FRigVMEditorBase::PasteNodes()
```

[Разбор связанной реализации](symbols-0741.md#sym-740042)

<a id="sym-742168"></a>

## FRigVMEditorBase::CanPasteNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 294 · prototype

```
UE_API bool FRigVMEditorBase::CanPasteNodes() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740026)

<a id="sym-742169"></a>

## FRigVMEditorBase::CutSelectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 295 · prototype

```
UE_API void FRigVMEditorBase::CutSelectedNodes()
```

[Разбор связанной реализации](symbols-0741.md#sym-740027)

<a id="sym-742170"></a>

## FRigVMEditorBase::CanCutNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 296 · prototype

```
UE_API bool FRigVMEditorBase::CanCutNodes() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740028)

<a id="sym-742171"></a>

## FRigVMEditorBase::DuplicateNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 297 · prototype

```
UE_API void FRigVMEditorBase::DuplicateNodes()
```

[Разбор связанной реализации](symbols-0741.md#sym-740029)

<a id="sym-742172"></a>

## FRigVMEditorBase::CanDuplicateNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 298 · prototype

```
UE_API bool FRigVMEditorBase::CanDuplicateNodes() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740030)

<a id="sym-742173"></a>

## FRigVMEditorBase::OnStartWatchingPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 300 · prototype

```
UE_API void FRigVMEditorBase::OnStartWatchingPin()
```

[Разбор связанной реализации](symbols-0741.md#sym-740037)

<a id="sym-742174"></a>

## FRigVMEditorBase::CanStartWatchingPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 301 · prototype

```
UE_API bool FRigVMEditorBase::CanStartWatchingPin() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740038)

<a id="sym-742175"></a>

## FRigVMEditorBase::OnStopWatchingPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 302 · prototype

```
UE_API void FRigVMEditorBase::OnStopWatchingPin()
```

[Разбор связанной реализации](symbols-0741.md#sym-740039)

<a id="sym-742176"></a>

## FRigVMEditorBase::CanStopWatchingPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 303 · prototype

```
UE_API bool FRigVMEditorBase::CanStopWatchingPin() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740040)

<a id="sym-742177"></a>

## FRigVMEditorBase::OnRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 305 · function

```
FOnRefreshEvent FRigVMEditorBase::OnRefresh()
```

AST · строки 305–305

```
305 Возвращает OnRefreshEvent
```

<a id="sym-742178"></a>

## FRigVMEditorBase::GetGraphDecorationString

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 307 · prototype

```
UE_API FText FRigVMEditorBase::GetGraphDecorationString(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740055)

<a id="sym-742179"></a>

## FRigVMEditorBase::IsEditable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 308 · prototype

```
UE_API bool FRigVMEditorBase::IsEditable(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740053)

<a id="sym-742180"></a>

## FRigVMEditorBase::OnGraphNodeDropToPerform

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 310 · prototype

```
UE_API void FRigVMEditorBase::OnGraphNodeDropToPerform(TSharedPtr<FDragDropOperation> InDragDropOp,UEdGraph * InGraph,const FVector2f & InNodePosition,const FVector2f & InScreenPosition)
```

[Разбор связанной реализации](symbols-0741.md#sym-740171)

<a id="sym-742181"></a>

## FRigVMEditorBase::GetVarIconAndColorFromProperty

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 321 · prototype

```
UE_API FSlateBrush const * FRigVMEditorBase::GetVarIconAndColorFromProperty(const FProperty * Property,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut)
```

[Разбор связанной реализации](symbols-0741.md#sym-740174)

Комментарий исходника

```
Util for finding a glyph and color for a variable.

@param Property       The variable's property
@param IconColorOut      The resulting color for the glyph
@param SecondaryBrushOut The resulting secondary glyph brush (used for Map types)
@param SecondaryColorOut The resulting secondary color for the glyph (used for Map types)
@return					The resulting glyph brush
```

<a id="sym-742182"></a>

## FRigVMEditorBase::GetVarIconAndColorFromPinType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 332 · prototype

```
UE_API FSlateBrush const * FRigVMEditorBase::GetVarIconAndColorFromPinType(const FEdGraphPinType & PinType,FSlateColor & IconColorOut,FSlateBrush const * & SecondaryBrushOut,FSlateColor & SecondaryColorOut)
```

[Разбор связанной реализации](symbols-0741.md#sym-740175)

Комментарий исходника

```
Util for finding a glyph and color for a variable.

@param PinType       The variable's pin type
@param IconColorOut      The resulting color for the glyph
@param SecondaryBrushOut The resulting secondary glyph brush (used for Map types)
@param SecondaryColorOut The resulting secondary color for the glyph (used for Map types)
@return					The resulting glyph brush
```

<a id="sym-742183"></a>

## FRigVMEditorBase::FRigVMEditorBase

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 336 · prototype

```
UE_API FRigVMEditorBase::FRigVMEditorBase()
```

[Разбор связанной реализации](symbols-0740.md#sym-739991)

<a id="sym-742184"></a>

## FRigVMEditorBase::~FRigVMEditorBase

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 337 · prototype

```
FRigVMEditorBase::~FRigVMEditorBase()
```

Явное объявление · строки 337–337

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-742185"></a>

## FRigVMEditorBase::UnbindEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 339 · prototype

```
UE_API void FRigVMEditorBase::UnbindEditor()
```

[Разбор связанной реализации](symbols-0740.md#sym-739992)

<a id="sym-742186"></a>

## FRigVMEditorBase::HandleAssetRequestedOpen

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 342 · prototype

```
UE_API void FRigVMEditorBase::HandleAssetRequestedOpen(UObject * InObject)
```

[Разбор связанной реализации](symbols-0740.md#sym-740000)

<a id="sym-742187"></a>

## FRigVMEditorBase::HandleAssetRequestClose

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 343 · prototype

```
UE_API void FRigVMEditorBase::HandleAssetRequestClose(UObject * InObject,EAssetEditorCloseReason InReason)
```

[Разбор связанной реализации](symbols-0741.md#sym-740002)

<a id="sym-742188"></a>

## FRigVMEditorBase::GetEditorModeName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 346 · prototype

```
UE_API const FName FRigVMEditorBase::GetEditorModeName() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740003)

<a id="sym-742189"></a>

## FRigVMEditorBase::InEditingMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 349 · prototype

```
UE_API bool FRigVMEditorBase::InEditingMode() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740007)

Комментарий исходника

```
FBlueprintEditor interface
```

<a id="sym-742190"></a>

## FRigVMEditorBase::GetDefaultSchemaClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 350 · prototype

```
UE_API TSubclassOf<UEdGraphSchema> FRigVMEditorBase::GetDefaultSchemaClass() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740006)

<a id="sym-742191"></a>

## FRigVMEditorBase::OnGraphEditorFocused

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 351 · prototype

```
UE_API void FRigVMEditorBase::OnGraphEditorFocused(const TSharedRef<SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-0741.md#sym-740008)

<a id="sym-742192"></a>

## FRigVMEditorBase::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 354 · prototype

```
UE_API void FRigVMEditorBase::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0741.md#sym-740009)

Комментарий исходника

```
FTickableEditorObject Interface
```

<a id="sym-742193"></a>

## FRigVMEditorBase::BringToolkitToFront

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 357 · prototype

```
UE_API void FRigVMEditorBase::BringToolkitToFront()
```

[Разбор связанной реализации](symbols-0741.md#sym-740010)

Комментарий исходника

```
IToolkit Interface
```

<a id="sym-742194"></a>

## FRigVMEditorBase::GetToolkitFName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 358 · prototype

```
UE_API FName FRigVMEditorBase::GetToolkitFName() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740011)

<a id="sym-742195"></a>

## FRigVMEditorBase::GetToolkitContextFName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 359 · prototype

```
UE_API FName FRigVMEditorBase::GetToolkitContextFName() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740012)

<a id="sym-742196"></a>

## FRigVMEditorBase::GetBaseToolkitName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 360 · prototype

```
UE_API FText FRigVMEditorBase::GetBaseToolkitName() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740013)

<a id="sym-742197"></a>

## FRigVMEditorBase::GetToolkitToolTipText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 361 · prototype

```
UE_API FText FRigVMEditorBase::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740014)

<a id="sym-742198"></a>

## FRigVMEditorBase::GetWorldCentricTabPrefix

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 362 · prototype

```
UE_API FString FRigVMEditorBase::GetWorldCentricTabPrefix() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740015)

<a id="sym-742199"></a>

## FRigVMEditorBase::GetWorldCentricTabColorScale

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 363 · prototype

```
UE_API FLinearColor FRigVMEditorBase::GetWorldCentricTabColorScale() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740016)

<a id="sym-742200"></a>

## FRigVMEditorBase::InitToolMenuContextImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 364 · prototype

```
UE_API void FRigVMEditorBase::InitToolMenuContextImpl(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0741.md#sym-740017)

<a id="sym-742201"></a>

## FRigVMEditorBase::TransactionObjectAffectsBlueprintImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 367 · prototype

```
UE_API bool FRigVMEditorBase::TransactionObjectAffectsBlueprintImpl(UObject * InTransactedObject)
```

[Разбор связанной реализации](symbols-0741.md#sym-740018)

Комментарий исходника

```
BlueprintEditor interface
```

<a id="sym-742202"></a>

## FRigVMEditorBase::CanAddNewLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 368 · prototype

```
UE_API bool FRigVMEditorBase::CanAddNewLocalVariable() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740019)

<a id="sym-742203"></a>

## FRigVMEditorBase::OnAddNewLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 369 · prototype

```
UE_API void FRigVMEditorBase::OnAddNewLocalVariable()
```

[Разбор связанной реализации](symbols-0741.md#sym-740020)

<a id="sym-742204"></a>

## FRigVMEditorBase::OnPasteNewLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 370 · prototype

```
UE_API void FRigVMEditorBase::OnPasteNewLocalVariable(const FBPVariableDescription & VariableDescription)
```

[Разбор связанной реализации](symbols-0741.md#sym-740021)

<a id="sym-742205"></a>

## FRigVMEditorBase::IsNativeParentClassCodeLinkEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 373 · function

```
bool FRigVMEditorBase::IsNativeParentClassCodeLinkEnabled() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 373–373

```
373 Возвращает false
```

<a id="sym-742206"></a>

## FRigVMEditorBase::ReparentBlueprint_IsVisible

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 374 · function

```
bool FRigVMEditorBase::ReparentBlueprint_IsVisible() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 374–374

```
374 Возвращает false
```

<a id="sym-742207"></a>

## FRigVMEditorBase::OnSpawnGraphNodeByShortcut

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 375 · prototype

```
UE_API FReply FRigVMEditorBase::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0741.md#sym-740031)

<a id="sym-742208"></a>

## FRigVMEditorBase::ShouldLoadBPLibrariesFromAssetRegistry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 376 · function

```
bool FRigVMEditorBase::ShouldLoadBPLibrariesFromAssetRegistry()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 376–376

```
376 Возвращает false
```

<a id="sym-742209"></a>

## FRigVMEditorBase::JumpToHyperlinkImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 377 · prototype

```
UE_API bool FRigVMEditorBase::JumpToHyperlinkImpl(const UObject * ObjectReference,bool bRequestRename=false)
```

[Разбор связанной реализации](symbols-0741.md#sym-740032)

<a id="sym-742210"></a>

## FRigVMEditorBase::ShouldOpenGraphByDefault

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 378 · function

```
bool FRigVMEditorBase::ShouldOpenGraphByDefault() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 378–378

```
378 Возвращает true
```

<a id="sym-742211"></a>

## FRigVMEditorBase::AddNewFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 379 · prototype

```
UE_API void FRigVMEditorBase::AddNewFunctionVariant(const UEdGraph * InOriginalFunction)
```

[Разбор связанной реализации](symbols-0741.md#sym-740033)

<a id="sym-742212"></a>

## FRigVMEditorBase::PostUndoImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 382 · prototype

```
UE_API void FRigVMEditorBase::PostUndoImpl(bool bSuccess)
```

[Разбор связанной реализации](symbols-0741.md#sym-740034)

Комментарий исходника

```
FEditorUndoClient Interface
```

<a id="sym-742213"></a>

## FRigVMEditorBase::PostRedoImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 383 · prototype

```
UE_API void FRigVMEditorBase::PostRedoImpl(bool bSuccess)
```

[Разбор связанной реализации](symbols-0741.md#sym-740035)

<a id="sym-742214"></a>

## FRigVMEditorBase::PostTransaction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 385 · prototype

```
UE_API void FRigVMEditorBase::PostTransaction(bool bSuccess,const FTransaction * Transaction,bool bIsRedo)
```

[Разбор связанной реализации](symbols-0741.md#sym-740036)

<a id="sym-742215"></a>

## FRigVMEditorBase::GetStatId

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 388 · prototype

```
UE_API TStatId FRigVMEditorBase::GetStatId() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740041)

Комментарий исходника

```
FTickableEditorObject Interface
```

<a id="sym-742216"></a>

## FRigVMEditorBase::GetRigVMHost

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 391 · prototype

```
UE_API URigVMHost * FRigVMEditorBase::GetRigVMHost() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740043)

Комментарий исходника

```
returns the currently debugged / viewed host
```

<a id="sym-742217"></a>

## FRigVMEditorBase::GetOuterForHost

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 393 · prototype

```
UE_API UObject * FRigVMEditorBase::GetOuterForHost() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740044)

<a id="sym-742218"></a>

## FRigVMEditorBase::GetDetailWrapperClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 396 · prototype

```
UE_API UClass * FRigVMEditorBase::GetDetailWrapperClass() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740045)

Комментарий исходника

```
returns the class to use for detail wrapper objects (UI shim layer)
```

<a id="sym-742219"></a>

## FRigVMEditorBase::CreateEmptyGraphContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 399 · function

```
void FRigVMEditorBase::CreateEmptyGraphContent(URigVMController * InController)
```

AST · строки 399–399

```
399 Пустое тело функции.
```

<a id="sym-742220"></a>

## FRigVMEditorBase::OnPreviewHostUpdated

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 401 · function

```
FPreviewHostUpdated & FRigVMEditorBase::OnPreviewHostUpdated()
```

Границы Ctags · строки 401–401

```
401 Возвращает PreviewHostUpdated
```

<a id="sym-742221"></a>

## FRigVMEditorBase::OnEditorClosed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 403 · function

```
FRigVMEditorClosed & FRigVMEditorBase::OnEditorClosed()
```

Границы Ctags · строки 403–403

```
403 Возвращает RigVMEditorClosedDelegate
```

<a id="sym-742222"></a>

## FRigVMEditorBase::GetKeyDownDelegate

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 404 · function

```
FRigVMEditorKeyDownDelegate & FRigVMEditorBase::GetKeyDownDelegate()
```

Границы Ctags · строки 404–404

```
404 Возвращает OnKeyDownDelegate
```

<a id="sym-742223"></a>

## FRigVMEditorBase::SelectLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 406 · prototype

```
UE_API bool FRigVMEditorBase::SelectLocalVariable(const UEdGraph * Graph,const FName & VariableName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740046)

<a id="sym-742224"></a>

## FRigVMEditorBase::SelectVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 407 · prototype

```
UE_API bool FRigVMEditorBase::SelectVariable(const FName & VariableName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740047)

<a id="sym-742225"></a>

## FRigVMEditorBase::CreateDefaultCommandsImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 410 · prototype

```
UE_API void FRigVMEditorBase::CreateDefaultCommandsImpl()
```

[Разбор связанной реализации](symbols-0741.md#sym-740048)

Комментарий исходника

```
FBlueprintEditor Interface
```

<a id="sym-742226"></a>

## FRigVMEditorBase::OnCreateGraphEditorCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 411 · prototype

```
UE_API void FRigVMEditorBase::OnCreateGraphEditorCommands(TSharedPtr<FUICommandList> GraphEditorCommandsList)
```

[Разбор связанной реализации](symbols-0741.md#sym-740049)

<a id="sym-742227"></a>

## FRigVMEditorBase::SaveAsset_Execute

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 413 · prototype

```
UE_API void FRigVMEditorBase::SaveAsset_Execute()
```

[Разбор связанной реализации](symbols-0741.md#sym-740051)

<a id="sym-742228"></a>

## FRigVMEditorBase::SaveAssetAs_Execute

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 414 · prototype

```
UE_API void FRigVMEditorBase::SaveAssetAs_Execute()
```

[Разбор связанной реализации](symbols-0741.md#sym-740052)

<a id="sym-742229"></a>

## FRigVMEditorBase::IsInAScriptingMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 415 · function

```
bool FRigVMEditorBase::IsInAScriptingMode() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 415–415

```
415 Возвращает true
```

<a id="sym-742230"></a>

## FRigVMEditorBase::OnNewDocumentClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 416 · prototype

```
UE_API void FRigVMEditorBase::OnNewDocumentClicked(ECreatedDocumentType GraphType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740085)

<a id="sym-742231"></a>

## FRigVMEditorBase::IsSectionVisibleImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 417 · prototype

```
UE_API bool FRigVMEditorBase::IsSectionVisibleImpl(RigVMNodeSectionID::Type InSectionID) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740086)

<a id="sym-742232"></a>

## FRigVMEditorBase::NewDocument_IsVisibleForTypeImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 418 · prototype

```
UE_API bool FRigVMEditorBase::NewDocument_IsVisibleForTypeImpl(ECreatedDocumentType GraphType) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740087)

<a id="sym-742233"></a>

## FRigVMEditorBase::GetGraphAppearance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 419 · prototype

```
UE_API FGraphAppearanceInfo FRigVMEditorBase::GetGraphAppearance(class UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740088)

<a id="sym-742234"></a>

## FRigVMEditorBase::OnActiveTabChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 420 · prototype

```
UE_API void FRigVMEditorBase::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

[Разбор связанной реализации](symbols-0741.md#sym-740082)

<a id="sym-742235"></a>

## FRigVMEditorBase::OnSelectedNodesChangedImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 421 · prototype

```
UE_API void FRigVMEditorBase::OnSelectedNodesChangedImpl(const TSet<class UObject * > & NewSelection)
```

[Разбор связанной реализации](symbols-0741.md#sym-740056)

<a id="sym-742236"></a>

## FRigVMEditorBase::OnBlueprintChangedImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 422 · prototype

```
UE_API void FRigVMEditorBase::OnBlueprintChangedImpl(IRigVMEditorAssetInterface * InBlueprint,bool bIsJustBeingCompiled)
```

[Разбор связанной реализации](symbols-0741.md#sym-740057)

<a id="sym-742237"></a>

## FRigVMEditorBase::ForceEditorRefresh

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 423 · prototype

```
UE_API void FRigVMEditorBase::ForceEditorRefresh(ERefreshRigVMEditorReason::Type Reason=ERefreshRigVMEditorReason::UnknownReason)
```

[Разбор связанной реализации](symbols-0741.md#sym-740058)

<a id="sym-742238"></a>

## FRigVMEditorBase::SetupGraphEditorEvents

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 424 · prototype

```
UE_API void FRigVMEditorBase::SetupGraphEditorEvents(UEdGraph * InGraph,SGraphEditor::FGraphEditorEvents & InEvents)
```

[Разбор связанной реализации](symbols-0741.md#sym-740059)

<a id="sym-742239"></a>

## FRigVMEditorBase::FocusInspectorOnGraphSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 425 · prototype

```
UE_API void FRigVMEditorBase::FocusInspectorOnGraphSelection(const TSet<class UObject * > & NewSelection,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-0741.md#sym-740062)

<a id="sym-742240"></a>

## FRigVMEditorBase::GetKismetInspector

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 427 · function

```
TSharedPtr<SKismetInspector> FRigVMEditorBase::GetKismetInspector() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 427–427

```
427 Возвращает nullptr
```

<a id="sym-742241"></a>

## FRigVMEditorBase::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 430 · prototype

```
UE_API void FRigVMEditorBase::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0741.md#sym-740089)

<a id="sym-742242"></a>

## FRigVMEditorBase::HandleVMCompiledEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 431 · prototype

```
UE_API void FRigVMEditorBase::HandleVMCompiledEvent(UObject * InCompiledObject,URigVM * InVM,FRigVMExtendedExecuteContext & InContext)
```

[Разбор связанной реализации](symbols-0741.md#sym-740091)

<a id="sym-742243"></a>

## FRigVMEditorBase::HandleVMExecutedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 432 · prototype

```
UE_API void FRigVMEditorBase::HandleVMExecutedEvent(URigVMHost * InHost,const FName & InEventName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740092)

<a id="sym-742244"></a>

## FRigVMEditorBase::NotifyPreChange

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 435 · prototype

```
UE_API void FRigVMEditorBase::NotifyPreChange(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0741.md#sym-740094)

Комментарий исходника

```
FNotifyHook Interface
```

<a id="sym-742245"></a>

## FRigVMEditorBase::NotifyPostChange

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 436 · prototype

```
UE_API void FRigVMEditorBase::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0741.md#sym-740095)

<a id="sym-742246"></a>

## FRigVMEditorBase::OnFinishedChangingProperties

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 438 · prototype

```
UE_API void FRigVMEditorBase::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0741.md#sym-740096)

Комментарий исходника

```
delegate for changing property
```

<a id="sym-742247"></a>

## FRigVMEditorBase::OnPropertyChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 439 · prototype

```
UE_API void FRigVMEditorBase::OnPropertyChanged(UObject * InObject,FPropertyChangedEvent & InEvent)
```

[Разбор связанной реализации](symbols-0741.md#sym-740097)

<a id="sym-742248"></a>

## FRigVMEditorBase::OnWrappedPropertyChangedChainEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 440 · prototype

```
UE_API void FRigVMEditorBase::OnWrappedPropertyChangedChainEvent(URigVMDetailsViewWrapperObject * InWrapperObject,const FString & InPropertyPath,FPropertyChangedChainEvent & InPropertyChangedChainEvent)
```

[Разбор связанной реализации](symbols-0741.md#sym-740098)

<a id="sym-742249"></a>

## FRigVMEditorBase::OnRequestLocalizeFunctionDialog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 441 · prototype

```
UE_API void FRigVMEditorBase::OnRequestLocalizeFunctionDialog(FRigVMGraphFunctionIdentifier & InFunction,URigVMController * InTargetController,IRigVMGraphFunctionHost * InTargetFunctionHost,bool bForce)
```

[Разбор связанной реализации](symbols-0741.md#sym-740099)

<a id="sym-742250"></a>

## FRigVMEditorBase::OnRequestBulkEditDialog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 442 · prototype

```
UE_API FRigVMController_BulkEditResult FRigVMEditorBase::OnRequestBulkEditDialog(FRigVMEditorAssetInterfacePtr InBlueprint,URigVMController * InController,URigVMLibraryNode * InFunction,ERigVMControllerBulkEditType InEditType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740100)

<a id="sym-742251"></a>

## FRigVMEditorBase::OnRequestBreakLinksDialog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 443 · prototype

```
UE_API bool FRigVMEditorBase::OnRequestBreakLinksDialog(TArray<URigVMLink * > InLinks)
```

[Разбор связанной реализации](symbols-0741.md#sym-740101)

<a id="sym-742252"></a>

## FRigVMEditorBase::OnRequestPinTypeSelectionDialog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 444 · prototype

```
UE_API TRigVMTypeIndex FRigVMEditorBase::OnRequestPinTypeSelectionDialog(const TArray<TRigVMTypeIndex> & InTypes)
```

[Разбор связанной реализации](symbols-0741.md#sym-740103)

<a id="sym-742253"></a>

## FRigVMEditorBase::UpdateDefaultValueForVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 446 · prototype

```
UE_API bool FRigVMEditorBase::UpdateDefaultValueForVariable(FRigVMGraphVariableDescription & InVariable,bool bUseDebuggedObject)
```

[Разбор связанной реализации](symbols-0741.md#sym-740108)

<a id="sym-742254"></a>

## FRigVMEditorBase::UpdateRigVMHost

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 451 · prototype

```
UE_API void FRigVMEditorBase::UpdateRigVMHost()
```

[Разбор связанной реализации](symbols-0741.md#sym-740109)

Комментарий исходника

```
Push a newly compiled/opened host to the editor
```

<a id="sym-742255"></a>

## FRigVMEditorBase::UpdateRigVMHost_PreClearOldHost

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 452 · function

```
void FRigVMEditorBase::UpdateRigVMHost_PreClearOldHost(URigVMHost * InPreviousHost)
```

Границы Ctags · строки 452–452

```
452 Пустое тело функции.
```

<a id="sym-742256"></a>

## FRigVMEditorBase::CacheNameLists

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 455 · prototype

```
UE_API void FRigVMEditorBase::CacheNameLists()
```

[Разбор связанной реализации](symbols-0741.md#sym-740110)

Комментарий исходника

```
Update the name lists for use in name combo boxes
```

<a id="sym-742257"></a>

## FRigVMEditorBase::AddReferencedObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 458 · prototype

```
UE_API void FRigVMEditorBase::AddReferencedObjects(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0741.md#sym-740063)

Комментарий исходника

```
FGCObject Interface
```

<a id="sym-742258"></a>

## FRigVMEditorBase::BindCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 460 · prototype

```
UE_API void FRigVMEditorBase::BindCommands()
```

[Разбор связанной реализации](symbols-0741.md#sym-740064)

<a id="sym-742259"></a>

## FRigVMEditorBase::UnbindCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 461 · prototype

```
UE_API void FRigVMEditorBase::UnbindCommands()
```

[Разбор связанной реализации](symbols-0741.md#sym-740068)

<a id="sym-742260"></a>

## FRigVMEditorBase::ToggleAutoCompileGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 463 · prototype

```
UE_API void FRigVMEditorBase::ToggleAutoCompileGraph()
```

[Разбор связанной реализации](symbols-0741.md#sym-740069)

<a id="sym-742261"></a>

## FRigVMEditorBase::IsAutoCompileGraphOn

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 464 · prototype

```
UE_API bool FRigVMEditorBase::IsAutoCompileGraphOn() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740070)

<a id="sym-742262"></a>

## FRigVMEditorBase::CanAutoCompileGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 465 · function

```
bool FRigVMEditorBase::CanAutoCompileGraph() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 465–465

```
465 Возвращает true
```

<a id="sym-742263"></a>

## FRigVMEditorBase::ToggleLockGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 466 · prototype

```
UE_API void FRigVMEditorBase::ToggleLockGraph()
```

[Разбор связанной реализации](symbols-0741.md#sym-740071)

<a id="sym-742264"></a>

## FRigVMEditorBase::IsLockGraphOn

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 467 · prototype

```
UE_API bool FRigVMEditorBase::IsLockGraphOn() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740072)

<a id="sym-742265"></a>

## FRigVMEditorBase::CanLockGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 468 · prototype

```
bool FRigVMEditorBase::CanLockGraph() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740073)

<a id="sym-742266"></a>

## FRigVMEditorBase::ToggleEventQueue

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 469 · prototype

```
UE_API void FRigVMEditorBase::ToggleEventQueue()
```

[Разбор связанной реализации](symbols-0741.md#sym-740074)

<a id="sym-742267"></a>

## FRigVMEditorBase::ToggleRunGraphOnce

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 470 · prototype

```
UE_API void FRigVMEditorBase::ToggleRunGraphOnce()
```

[Разбор связанной реализации](symbols-0741.md#sym-740075)

<a id="sym-742268"></a>

## FRigVMEditorBase::SetRunGraphOnce

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 471 · prototype

```
UE_API void FRigVMEditorBase::SetRunGraphOnce(bool InRunGraphOnceEnabled)
```

[Разбор связанной реализации](symbols-0741.md#sym-740076)

<a id="sym-742269"></a>

## FRigVMEditorBase::IsRunGraphOnceOn

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 472 · prototype

```
UE_API bool FRigVMEditorBase::IsRunGraphOnceOn() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740077)

<a id="sym-742270"></a>

## FRigVMEditorBase::CanRunGraphOnce

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 473 · function

```
bool FRigVMEditorBase::CanRunGraphOnce() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 473–473

```
473 Возвращает false
```

<a id="sym-742271"></a>

## FRigVMEditorBase::OnRunGraphOnceToggled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 474 · function

```
void FRigVMEditorBase::OnRunGraphOnceToggled(bool bRunGraphOnceEnabled)
```

AST · строки 474–474

```
474 Пустое тело функции.
```

<a id="sym-742272"></a>

## FRigVMEditorBase::GenerateEventQueueMenuContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 475 · prototype

```
UE_API TSharedRef<SWidget> FRigVMEditorBase::GenerateEventQueueMenuContent()
```

[Разбор связанной реализации](symbols-0741.md#sym-740078)

<a id="sym-742273"></a>

## FRigVMEditorBase::GenerateBulkEditMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 476 · prototype

```
UE_API FMenuBuilder FRigVMEditorBase::GenerateBulkEditMenu()
```

[Разбор связанной реализации](symbols-0741.md#sym-740080)

<a id="sym-742274"></a>

## FRigVMEditorBase::GenerateBulkEditMenuContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 477 · prototype

```
UE_API TSharedRef<SWidget> FRigVMEditorBase::GenerateBulkEditMenuContent()
```

[Разбор связанной реализации](symbols-0741.md#sym-740081)

<a id="sym-742275"></a>

## FRigVMEditorBase::GenerateEventQueueMenuContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 478 · prototype

```
UE_API void FRigVMEditorBase::GenerateEventQueueMenuContent(FMenuBuilder & MenuBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740079)

<a id="sym-742276"></a>

## FRigVMEditorBase::HandleCreateGraphActionMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 481 · prototype

```
UE_API FActionMenuContent FRigVMEditorBase::HandleCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-0741.md#sym-740060)

Комментарий исходника

```
Wraps the normal blueprint editor's action menu creation callback
```

<a id="sym-742277"></a>

## FRigVMEditorBase::OnNodeTitleCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 482 · prototype

```
UE_API void FRigVMEditorBase::OnNodeTitleCommitted(const FText & NewText,ETextCommit::Type CommitInfo,UEdGraphNode * NodeBeingChanged)
```

[Разбор связанной реализации](symbols-0741.md#sym-740061)

<a id="sym-742278"></a>

## FRigVMEditorBase::UndoAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 485 · prototype

```
UE_API void FRigVMEditorBase::UndoAction()
```

[Разбор связанной реализации](symbols-0741.md#sym-740083)

Комментарий исходника

```
Undo Action*
```

<a id="sym-742279"></a>

## FRigVMEditorBase::RedoAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 488 · prototype

```
UE_API void FRigVMEditorBase::RedoAction()
```

[Разбор связанной реализации](symbols-0741.md#sym-740084)

Комментарий исходника

```
Redo Action *
```

<a id="sym-742280"></a>

## FRigVMEditorBase::OnCreateComment

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 490 · prototype

```
UE_API void FRigVMEditorBase::OnCreateComment()
```

[Разбор связанной реализации](symbols-0741.md#sym-740111)

<a id="sym-742281"></a>

## FRigVMEditorBase::IsDetailsPanelRefreshSuspended

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 492 · function

```
bool FRigVMEditorBase::IsDetailsPanelRefreshSuspended() const
```

AST · строки 492–492

```
492 Возвращает bSuspendDetailsPanelRefresh
```

<a id="sym-742282"></a>

## FRigVMEditorBase::GetSuspendDetailsPanelRefreshFlag

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 493 · function

```
bool & FRigVMEditorBase::GetSuspendDetailsPanelRefreshFlag()
```

Границы Ctags · строки 493–493

```
493 Возвращает bSuspendDetailsPanelRefresh
```

<a id="sym-742283"></a>

## FRigVMEditorBase::GetSelectedObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 494 · prototype

```
UE_API TArray<TWeakObjectPtr<UObject>> FRigVMEditorBase::GetSelectedObjects() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740112)

<a id="sym-742284"></a>

## FRigVMEditorBase::SetDetailObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 495 · prototype

```
UE_API void FRigVMEditorBase::SetDetailObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0741.md#sym-740113)

<a id="sym-742285"></a>

## FRigVMEditorBase::SetDetailObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 496 · prototype

```
UE_API void FRigVMEditorBase::SetDetailObjects(const TArray<UObject * > & InObjects,bool bChangeUISelectionState)
```

[Разбор связанной реализации](symbols-0741.md#sym-740114)

<a id="sym-742286"></a>

## FRigVMEditorBase::SetDetailObjectFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 497 · prototype

```
UE_API void FRigVMEditorBase::SetDetailObjectFilter(TSharedPtr<FDetailsViewObjectFilter> InObjectFilter)
```

[Разбор связанной реализации](symbols-0741.md#sym-740129)

<a id="sym-742287"></a>

## FRigVMEditorBase::SetMemoryStorageDetails

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 498 · prototype

```
UE_API void FRigVMEditorBase::SetMemoryStorageDetails(const TArray<FRigVMMemoryStorageStruct * > & InStructs)
```

[Разбор связанной реализации](symbols-0741.md#sym-740130)

<a id="sym-742288"></a>

## FRigVMEditorBase::SetDetailViewForGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 499 · prototype

```
UE_API void FRigVMEditorBase::SetDetailViewForGraph(URigVMGraph * InGraph)
```

[Разбор связанной реализации](symbols-0741.md#sym-740131)

<a id="sym-742289"></a>

## FRigVMEditorBase::SetDetailViewForFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 500 · prototype

```
UE_API void FRigVMEditorBase::SetDetailViewForFocusedGraph()
```

[Разбор связанной реализации](symbols-0741.md#sym-740132)

<a id="sym-742290"></a>

## FRigVMEditorBase::SetDetailViewForLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 501 · prototype

```
UE_API void FRigVMEditorBase::SetDetailViewForLocalVariable()
```

[Разбор связанной реализации](symbols-0741.md#sym-740133)

<a id="sym-742291"></a>

## FRigVMEditorBase::SetDetailViewForVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 502 · prototype

```
UE_API void FRigVMEditorBase::SetDetailViewForVariable()
```

[Разбор связанной реализации](symbols-0741.md#sym-740134)

<a id="sym-742292"></a>

## FRigVMEditorBase::RefreshDetailView

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 503 · prototype

```
UE_API void FRigVMEditorBase::RefreshDetailView()
```

[Разбор связанной реализации](symbols-0741.md#sym-740135)

<a id="sym-742293"></a>

## FRigVMEditorBase::DetailViewShowsAnyRigUnit

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 504 · prototype

```
UE_API bool FRigVMEditorBase::DetailViewShowsAnyRigUnit() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740136)

<a id="sym-742294"></a>

## FRigVMEditorBase::DetailViewShowsLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 505 · prototype

```
UE_API bool FRigVMEditorBase::DetailViewShowsLocalVariable() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740137)

<a id="sym-742295"></a>

## FRigVMEditorBase::DetailViewShowsVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 506 · prototype

```
UE_API bool FRigVMEditorBase::DetailViewShowsVariable() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740138)

<a id="sym-742296"></a>

## FRigVMEditorBase::DetailViewShowsStruct

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 507 · prototype

```
UE_API bool FRigVMEditorBase::DetailViewShowsStruct(UScriptStruct * InStruct) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740139)

<a id="sym-742297"></a>

## FRigVMEditorBase::ClearDetailObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 508 · prototype

```
UE_API void FRigVMEditorBase::ClearDetailObject(bool bChangeUISelectionState=true)
```

[Разбор связанной реализации](symbols-0741.md#sym-740140)

<a id="sym-742298"></a>

## FRigVMEditorBase::ClearDetailsViewWrapperObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 509 · prototype

```
UE_API void FRigVMEditorBase::ClearDetailsViewWrapperObjects()
```

[Разбор связанной реализации](symbols-0741.md#sym-740141)

<a id="sym-742299"></a>

## FRigVMEditorBase::GetWrapperObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 510 · function

```
const TArray<TStrongObjectPtr<URigVMDetailsViewWrapperObject>> & FRigVMEditorBase::GetWrapperObjects() const
```

Границы Ctags · строки 510–510

```
510 Возвращает WrapperObjects
```

<a id="sym-742300"></a>

## FRigVMEditorBase::SetHost

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 512 · prototype

```
UE_API void FRigVMEditorBase::SetHost(URigVMHost * InHost)
```

[Разбор связанной реализации](symbols-0741.md#sym-740142)

<a id="sym-742301"></a>

## FRigVMEditorBase::GetFocusedModel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 514 · prototype

```
UE_API URigVMGraph * FRigVMEditorBase::GetFocusedModel() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740143)

<a id="sym-742302"></a>

## FRigVMEditorBase::GetFocusedController

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 515 · prototype

```
UE_API URigVMController * FRigVMEditorBase::GetFocusedController() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740144)

<a id="sym-742303"></a>

## FRigVMEditorBase::GetGraphEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 516 · prototype

```
UE_API TSharedPtr<SGraphEditor> FRigVMEditorBase::GetGraphEditor(UEdGraph * InEdGraph) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740145)

<a id="sym-742304"></a>

## FRigVMEditorBase::ExtendMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 519 · prototype

```
UE_API void FRigVMEditorBase::ExtendMenu()
```

[Разбор связанной реализации](symbols-0741.md#sym-740146)

Комментарий исходника

```
Extend menu
```

<a id="sym-742305"></a>

## FRigVMEditorBase::ExtendToolbar

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 522 · prototype

```
UE_API void FRigVMEditorBase::ExtendToolbar()
```

[Разбор связанной реализации](symbols-0741.md#sym-740147)

Комментарий исходника

```
Extend toolbar
```

<a id="sym-742306"></a>

## FRigVMEditorBase::FillToolbar

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 525 · prototype

```
UE_API void FRigVMEditorBase::FillToolbar(FToolBarBuilder & ToolbarBuilder,bool bEndSection=true)
```

[Разбор связанной реализации](symbols-0741.md#sym-740148)

Комментарий исходника

```
Fill the toolbar with content
```

<a id="sym-742307"></a>

## FRigVMEditorBase::AddLockEditingWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 526 · prototype

```
UE_API void FRigVMEditorBase::AddLockEditingWidget(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740149)

<a id="sym-742308"></a>

## FRigVMEditorBase::GetDefaultEventQueue

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 528 · prototype

```
UE_API TArray<FName> FRigVMEditorBase::GetDefaultEventQueue() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740178)

<a id="sym-742309"></a>

## FRigVMEditorBase::GetEventQueue

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 529 · prototype

```
UE_API TArray<FName> FRigVMEditorBase::GetEventQueue() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740179)

<a id="sym-742310"></a>

## FRigVMEditorBase::SetEventQueue

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 530 · prototype

```
UE_API void FRigVMEditorBase::SetEventQueue(TArray<FName> InEventQueue)
```

[Разбор связанной реализации](symbols-0741.md#sym-740180)

<a id="sym-742311"></a>

## FRigVMEditorBase::SetEventQueue

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 531 · prototype

```
UE_API void FRigVMEditorBase::SetEventQueue(TArray<FName> InEventQueue,bool bCompile)
```

[Разбор связанной реализации](symbols-0741.md#sym-740181)

<a id="sym-742312"></a>

## FRigVMEditorBase::GetEventQueueComboValue

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 532 · function

```
int32 FRigVMEditorBase::GetEventQueueComboValue() const
```

AST · строки 532–532

```
532 Возвращает INDEX_NONE
```

<a id="sym-742313"></a>

## FRigVMEditorBase::GetEventQueueLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 533 · function

```
FText FRigVMEditorBase::GetEventQueueLabel() const
```

Возвращает результат FText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 533–533

```
533 Возвращает FText()
```

<a id="sym-742314"></a>

## FRigVMEditorBase::GetEventQueueIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 534 · prototype

```
UE_API FSlateIcon FRigVMEditorBase::GetEventQueueIcon(const TArray<FName> & InEventQueue) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740182)

<a id="sym-742315"></a>

## FRigVMEditorBase::GetEventQueueIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 535 · prototype

```
UE_API FSlateIcon FRigVMEditorBase::GetEventQueueIcon() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740183)

<a id="sym-742316"></a>

## FRigVMEditorBase::GetDebugObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 537 · prototype

```
UE_API void FRigVMEditorBase::GetDebugObjects(TArray<FRigVMCustomDebugObject> & DebugList) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740184)

<a id="sym-742317"></a>

## FRigVMEditorBase::OnlyShowCustomDebugObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 538 · function

```
bool FRigVMEditorBase::OnlyShowCustomDebugObjects() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 538–538

```
538 Возвращает true
```

<a id="sym-742318"></a>

## FRigVMEditorBase::HandleSetObjectBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 539 · prototype

```
UE_API void FRigVMEditorBase::HandleSetObjectBeingDebugged(UObject * InObject)
```

[Разбор связанной реализации](symbols-0741.md#sym-740187)

<a id="sym-742319"></a>

## FRigVMEditorBase::GetCustomDebugObjectLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 540 · prototype

```
UE_API FString FRigVMEditorBase::GetCustomDebugObjectLabel(UObject * ObjectBeingDebugged) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740188)

<a id="sym-742320"></a>

## FRigVMEditorBase::UpdateStaleWatchedPins

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 543 · prototype

```
UE_API void FRigVMEditorBase::UpdateStaleWatchedPins()
```

[Разбор связанной реализации](symbols-0741.md#sym-740153)

Комментарий исходника

```
Update stale watch pins
```

<a id="sym-742321"></a>

## FRigVMEditorBase::HandleRefreshEditorFromBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 545 · prototype

```
UE_API void FRigVMEditorBase::HandleRefreshEditorFromBlueprint(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740155)

<a id="sym-742322"></a>

## FRigVMEditorBase::HandleVariableDroppedFromBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 546 · prototype

```
UE_API void FRigVMEditorBase::HandleVariableDroppedFromBlueprint(UObject * InSubject,FProperty * InVariableToDrop,const FVector2D & InDropPosition,const FVector2D & InScreenPosition)
```

[Разбор связанной реализации](symbols-0741.md#sym-740156)

<a id="sym-742323"></a>

## FRigVMEditorBase::OnGraphNodeClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 547 · prototype

```
UE_API void FRigVMEditorBase::OnGraphNodeClicked(URigVMEdGraphNode * InNode,const FGeometry & InNodeGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0741.md#sym-740159)

<a id="sym-742324"></a>

## FRigVMEditorBase::OnNodeDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 548 · prototype

```
UE_API void FRigVMEditorBase::OnNodeDoubleClicked(FRigVMEditorAssetInterfacePtr InBlueprint,URigVMNode * InNode)
```

[Разбор связанной реализации](symbols-0741.md#sym-740160)

<a id="sym-742325"></a>

## FRigVMEditorBase::OnGraphImported

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 549 · prototype

```
UE_API void FRigVMEditorBase::OnGraphImported(UEdGraph * InEdGraph)
```

[Разбор связанной реализации](symbols-0741.md#sym-740161)

<a id="sym-742326"></a>

## FRigVMEditorBase::OnActionMatchesName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 550 · prototype

```
UE_API bool FRigVMEditorBase::OnActionMatchesName(FEdGraphSchemaAction * InAction,const FName & InName) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740162)

<a id="sym-742327"></a>

## FRigVMEditorBase::FrameSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 551 · prototype

```
UE_API void FRigVMEditorBase::FrameSelection()
```

[Разбор связанной реализации](symbols-0741.md#sym-740163)

<a id="sym-742328"></a>

## FRigVMEditorBase::SwapFunctionWithinAsset

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 552 · prototype

```
UE_API void FRigVMEditorBase::SwapFunctionWithinAsset()
```

[Разбор связанной реализации](symbols-0741.md#sym-740164)

<a id="sym-742329"></a>

## FRigVMEditorBase::SwapFunctionAcrossProject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 553 · prototype

```
UE_API void FRigVMEditorBase::SwapFunctionAcrossProject()
```

[Разбор связанной реализации](symbols-0741.md#sym-740165)

<a id="sym-742330"></a>

## FRigVMEditorBase::SwapFunctionForAssets

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 554 · prototype

```
UE_API void FRigVMEditorBase::SwapFunctionForAssets(const TArray<FAssetData> & InAssets,bool bSetupUndo)
```

[Разбор связанной реализации](symbols-0741.md#sym-740166)

<a id="sym-742331"></a>

## FRigVMEditorBase::SwapAssetReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 555 · prototype

```
UE_API void FRigVMEditorBase::SwapAssetReferences()
```

[Разбор связанной реализации](symbols-0741.md#sym-740167)

<a id="sym-742332"></a>

## FRigVMEditorBase::ToggleProfiling

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 558 · prototype

```
UE_API void FRigVMEditorBase::ToggleProfiling()
```

[Разбор связанной реализации](symbols-0741.md#sym-740168)

Комментарий исходника

```
Enables or disables heat map profiling for the graph
```

<a id="sym-742333"></a>

## FRigVMEditorBase::OnOpenSelectedNodesInNewTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 560 · prototype

```
UE_API void FRigVMEditorBase::OnOpenSelectedNodesInNewTab()
```

[Разбор связанной реализации](symbols-0741.md#sym-740169)

<a id="sym-742334"></a>

## FRigVMEditorBase::CanOpenSelectedNodesInNewTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 561 · prototype

```
UE_API bool FRigVMEditorBase::CanOpenSelectedNodesInNewTab() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740170)

<a id="sym-742335"></a>

## FRigVMEditorBase::UpdateGraphCompilerErrors

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 564 · prototype

```
UE_API void FRigVMEditorBase::UpdateGraphCompilerErrors()
```

[Разбор связанной реализации](symbols-0741.md#sym-740176)

Комментарий исходника

```
Once the log is collected update the graph
```

<a id="sym-742336"></a>

## FRigVMEditorBase::IsPIERunning

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 567 · prototype

```
UE_API bool FRigVMEditorBase::IsPIERunning()
```

[Разбор связанной реализации](symbols-0741.md#sym-740177)

Комментарий исходника

```
Returns true if PIE is currently running
```

<a id="sym-742337"></a>

## FRigVMEditorBase::OnPIEStopped

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 569 · prototype

```
UE_API void FRigVMEditorBase::OnPIEStopped(bool bSimulation)
```

[Разбор связанной реализации](symbols-0741.md#sym-740189)

<a id="sym-742338"></a>

## FRigVMEditorBase::ToggleFadeOutUnrelateNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 571 · prototype

```
UE_API void FRigVMEditorBase::ToggleFadeOutUnrelateNodes()
```

[Разбор связанной реализации](symbols-0741.md#sym-740190)

<a id="sym-742339"></a>

## FRigVMEditorBase::IsToggleFadeOutUnrelatedNodesChecked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 572 · prototype

```
UE_API bool FRigVMEditorBase::IsToggleFadeOutUnrelatedNodesChecked() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740191)

<a id="sym-742340"></a>

## FRigVMEditorBase::AddRunOnceWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 574 · prototype

```
UE_API void FRigVMEditorBase::AddRunOnceWidget(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740192)

<a id="sym-742341"></a>

## FRigVMEditorBase::OnGraphEditorTick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 577 · prototype

```
UE_API void FRigVMEditorBase::OnGraphEditorTick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime,TSharedRef<SGraphEditor> InGraphEditor,URigVMEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0741.md#sym-740194)

<a id="sym-742342"></a>

## FRigVMEditorBase::SetGraphExplorerWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 591 · prototype

```
UE_API void FRigVMEditorBase::SetGraphExplorerWidget(TSharedPtr<SRigVMEditorGraphExplorer> InWidget)
```

[Разбор связанной реализации](symbols-0741.md#sym-740195)

<a id="sym-742343"></a>

## FRigVMEditorBase::GetGraphExplorerWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 592 · function

```
TSharedPtr<SRigVMEditorGraphExplorer> FRigVMEditorBase::GetGraphExplorerWidget()
```

AST · строки 592–592

```
592 Возвращает GraphExplorerWidget
```

<a id="sym-742344"></a>

## FRigVMEditorBase::IsEditingSingleBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 594 · prototype

```
UE_API bool FRigVMEditorBase::IsEditingSingleBlueprint() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740196)

<a id="sym-742345"></a>

## FRigVMEditorBase::OnRequestFindNodeReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 635 · prototype

```
void FRigVMEditorBase::OnRequestFindNodeReferences(const UE::RigVMEditor::FRigVMEditorFindNodeReferencesParams Params)
```

[Разбор связанной реализации](symbols-0741.md#sym-740197)

Комментарий исходника

```
Called when the editor module requests finding nodes
```

<a id="sym-742346"></a>

## FRigVMEditorZoomLevelsContainer::FRigVMEditorZoomLevelEntry::FRigVMEditorZoomLevelEntry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 643 · function

```
FRigVMEditorZoomLevelsContainer::FRigVMEditorZoomLevelEntry::FRigVMEditorZoomLevelEntry(float InZoomAmount,const FText & InDisplayText,EGraphRenderingLOD::Type InLOD)
```

AST · строки 643–648

```
644 Инициализирует — : DisplayText(FText::Format(NSLOCTEXT("GraphEditor", "Zoom", "Zoom {0}"), InDisplayText)) , ZoomAmount(InZoomAmount) , LOD(InLOD)
647 Пустое тело функции.
```

<a id="sym-742347"></a>

## FRigVMEditorZoomLevelsContainer::FRigVMEditorZoomLevelsContainer

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 656 · function

```
FRigVMEditorZoomLevelsContainer::FRigVMEditorZoomLevelsContainer()
```

AST · строки 656–681

```
658 Вызывает ZoomLevels.Reserve(22)
659 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.025f, FText::FromString(TEXT("-14")), EGraphRenderingLOD::LowestDetail))
660 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.070f, FText::FromString(TEXT("-13")), EGraphRenderingLOD::LowestDetail))
661 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.100f, FText::FromString(TEXT("-12")), EGraphRenderingLOD::LowestDetail))
662 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.125f, FText::FromString(TEXT("-11")), EGraphRenderingLOD::LowestDetail))
663 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.150f, FText::FromString(TEXT("-10")), EGraphRenderingLOD::LowestDetail))
664 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.175f, FText::FromString(TEXT("-9")), EGraphRenderingLOD::LowestDetail))
665 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.200f, FText::FromString(TEXT("-8")), EGraphRenderingLOD::LowestDetail))
666 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.225f, FText::FromString(TEXT("-7")), EGraphRenderingLOD::LowDetail))
667 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.250f, FText::FromString(TEXT("-6")), EGraphRenderingLOD::LowDetail))
668 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.375f, FText::FromString(TEXT("-5")), EGraphRenderingLOD::MediumDetail))
669 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.500f, FText::FromString(TEXT("-4")), EGraphRenderingLOD::MediumDetail))
670 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.675f, FText::FromString(TEXT("-3")), EGraphRenderingLOD::MediumDetail))
671 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.750f, FText::FromString(TEXT("-2")), EGraphRenderingLOD::DefaultDetail))
672 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(0.875f, FText::FromString(TEXT("-1")), EGraphRenderingLOD::DefaultDetail))
673 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(1.000f, FText::FromString(TEXT("1:1")), EGraphRenderingLOD::DefaultDetail))
674 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(1.250f, FText::FromString(TEXT("+1")), EGraphRenderingLOD::DefaultDetail))
675 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(1.375f, FText::FromString(TEXT("+2")), EGraphRenderingLOD::DefaultDetail))
676 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(1.500f, FText::FromString(TEXT("+3")), EGraphRenderingLOD::FullyZoomedIn))
677 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(1.675f, FText::FromString(TEXT("+4")), EGraphRenderingLOD::FullyZoomedIn))
678 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(1.750f, FText::FromString(TEXT("+5")), EGraphRenderingLOD::FullyZoomedIn))
679 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(1.875f, FText::FromString(TEXT("+6")), EGraphRenderingLOD::FullyZoomedIn))
680 Вызывает ZoomLevels.Add(FRigVMEditorZoomLevelEntry(2.000f, FText::FromString(TEXT("+7")), EGraphRenderingLOD::FullyZoomedIn))
```

<a id="sym-742348"></a>

## FRigVMEditorZoomLevelsContainer::GetZoomAmount

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 683 · function

```
float FRigVMEditorZoomLevelsContainer::GetZoomAmount(int32 InZoomLevel) const
```

AST · строки 683–687

```
685 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
686 Возвращает ZoomLevels[InZoomLevel].ZoomAmount
```

<a id="sym-742349"></a>

## FRigVMEditorZoomLevelsContainer::GetNearestZoomLevel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 689 · function

```
int32 FRigVMEditorZoomLevelsContainer::GetNearestZoomLevel(float InZoomAmount) const
```

AST · строки 689–700

```
691 Цикл — for (int32 ZoomLevelIndex=0; ZoomLevelIndex < GetNumZoomLevels(); ++ZoomLevelIndex)
693   Если (InZoomAmount <= GetZoomAmount(ZoomLevelIndex))
695     Возвращает ZoomLevelIndex
699 Возвращает GetDefaultZoomLevel()
```

<a id="sym-742350"></a>

## FRigVMEditorZoomLevelsContainer::GetZoomText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 702 · function

```
FText FRigVMEditorZoomLevelsContainer::GetZoomText(int32 InZoomLevel) const
```

AST · строки 702–706

```
704 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
705 Возвращает ZoomLevels[InZoomLevel].DisplayText
```

<a id="sym-742351"></a>

## FRigVMEditorZoomLevelsContainer::GetNumZoomLevels

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 708 · function

```
int32 FRigVMEditorZoomLevelsContainer::GetNumZoomLevels() const
```

Возвращает результат ZoomLevels.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 708–711

```
710 Возвращает ZoomLevels.Num()
```

<a id="sym-742352"></a>

## FRigVMEditorZoomLevelsContainer::GetDefaultZoomLevel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 713 · function

```
int32 FRigVMEditorZoomLevelsContainer::GetDefaultZoomLevel() const
```

AST · строки 713–716

```
715 Возвращает 14
```

<a id="sym-742353"></a>

## FRigVMEditorZoomLevelsContainer::GetLOD

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditor.h, строка 718 · function

```
EGraphRenderingLOD::Type FRigVMEditorZoomLevelsContainer::GetLOD(int32 InZoomLevel) const
```

AST · строки 718–722

```
720 Вызывает checkSlow(ZoomLevels.IsValidIndex(InZoomLevel))
721 Возвращает ZoomLevels[InZoomLevel].LOD
```

<a id="sym-742354"></a>

## FRigVMEditorGraphExplorerTabSummoner::TabID

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorGraphExplorerTabSummoner.h, строка 16 · function

```
const FName FRigVMEditorGraphExplorerTabSummoner::TabID()
```

AST · строки 16–16

```
16 Объявляет — static FName ID = TEXT("RigVM Graph Explorer");
16 Возвращает ID
```

<a id="sym-742355"></a>

## FRigVMEditorGraphExplorerTabSummoner::FRigVMEditorGraphExplorerTabSummoner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorGraphExplorerTabSummoner.h, строка 19 · prototype

```
UE_API FRigVMEditorGraphExplorerTabSummoner::FRigVMEditorGraphExplorerTabSummoner(const TSharedRef<IRigVMEditor> & InRigVMEditor)
```

[Разбор связанной реализации](symbols-0741.md#sym-740206)

<a id="sym-742356"></a>

## FRigVMEditorGraphExplorerTabSummoner::CreateTabBody

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorGraphExplorerTabSummoner.h, строка 21 · prototype

```
UE_API TSharedRef<SWidget> FRigVMEditorGraphExplorerTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740207)

<a id="sym-742357"></a>

## FRigVMEditorGraphMenuContext::FRigVMEditorGraphMenuContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorMenuContext.h, строка 24 · function

```
FRigVMEditorGraphMenuContext::FRigVMEditorGraphMenuContext()
```

AST · строки 24–29

```
25 Инициализирует — : Graph(nullptr) , Node(nullptr) , Pin(nullptr)
28 Пустое тело функции.
```

<a id="sym-742358"></a>

## FRigVMEditorGraphMenuContext::FRigVMEditorGraphMenuContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorMenuContext.h, строка 31 · function

```
FRigVMEditorGraphMenuContext::FRigVMEditorGraphMenuContext(TObjectPtr<const URigVMGraph> InGraph,TObjectPtr<const URigVMNode> InNode,TObjectPtr<const URigVMPin> InPin)
```

AST · строки 31–36

```
32 Инициализирует — : Graph(InGraph) , Node(InNode) , Pin(InPin)
35 Пустое тело функции.
```

<a id="sym-742359"></a>

## URigVMEditorMenuContext::Init

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorMenuContext.h, строка 62 · prototype

```
UE_API void URigVMEditorMenuContext::Init(TWeakPtr<IRigVMEditor> InRigVMEditor,const FRigVMEditorGraphMenuContext & InGraphMenuContext=FRigVMEditorGraphMenuContext ())
```

[Разбор связанной реализации](symbols-0741.md#sym-740208)

Комментарий исходника

```
Initialize the Context
@param InRigVMEditor 	    The RigVM Editor hosting the menus
@param InGraphMenuContext 	Additional context for specific menus
```

<a id="sym-742360"></a>

## URigVMEditorMenuContext::GetRigVMBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorMenuContext.h, строка 66 · prototype

```
UE_API URigVMBlueprint * URigVMEditorMenuContext::GetRigVMBlueprint() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740209)

Комментарий исходника

```
Get the rigvm blueprint that we are editing
```

<a id="sym-742361"></a>

## URigVMEditorMenuContext::GetRigVMAssetInterface

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorMenuContext.h, строка 69 · prototype

```
UE_API TScriptInterface<IRigVMEditorAssetInterface> URigVMEditorMenuContext::GetRigVMAssetInterface() const
```

Реализация для этой записи пока не установлена.

<a id="sym-742362"></a>

## URigVMEditorMenuContext::GetRigVMHost

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorMenuContext.h, строка 73 · prototype

```
UE_API URigVMHost * URigVMEditorMenuContext::GetRigVMHost() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740211)

Комментарий исходника

```
Get the active rigvm host instance in the viewport
```

<a id="sym-742363"></a>

## URigVMEditorMenuContext::IsAltDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorMenuContext.h, строка 77 · prototype

```
UE_API bool URigVMEditorMenuContext::IsAltDown() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740212)

Комментарий исходника

```
Returns true if either alt key is down
```

<a id="sym-742364"></a>

## URigVMEditorMenuContext::GetGraphMenuContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorMenuContext.h, строка 81 · prototype

```
UE_API FRigVMEditorGraphMenuContext URigVMEditorMenuContext::GetGraphMenuContext()
```

[Разбор связанной реализации](symbols-0741.md#sym-740213)

Комментарий исходника

```
Returns context for graph node context menu
```

<a id="sym-742365"></a>

## URigVMEditorMenuContext::GetRigVMEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorMenuContext.h, строка 83 · prototype

```
UE_API IRigVMEditor * URigVMEditorMenuContext::GetRigVMEditor() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740214)

<a id="sym-742366"></a>

## FRigVMEditorStyle::FContentRootBracket::FContentRootBracket

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorStyle.h, строка 19 · function

```
FRigVMEditorStyle::FContentRootBracket::FContentRootBracket(FRigVMEditorStyle * InStyle,const FString & NewContentRoot)
```

AST · строки 19–24

```
20 Инициализирует — : Style(InStyle) , PreviousContentRoot(InStyle->GetContentRootDir())
23 Вызывает Style->SetContentRoot(NewContentRoot)
```

<a id="sym-742367"></a>

## FRigVMEditorStyle::FContentRootBracket::~FContentRootBracket

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorStyle.h, строка 26 · function

```
FRigVMEditorStyle::FContentRootBracket::~FContentRootBracket()
```

Передаёт управление Style->SetContentRoot с аргументами PreviousContentRoot. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Style->SetContentRoot(PreviousContentRoot)
```

<a id="sym-742368"></a>

## FRigVMEditorStyle::FRigVMEditorStyle

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorStyle.h, строка 35 · function

```
FRigVMEditorStyle::FRigVMEditorStyle()
```

AST · строки 35–111

```
36 Инициализирует — : FSlateStyleSet("RigVMEditorStyle")
38 Объявляет — const FVector2D Icon10x10(10.0f, 10.0f);
39 Объявляет — const FVector2D Icon14x14(14.0f, 14.0f);
40 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
41 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
42 Объявляет — const FVector2D Icon24x24(24.0f, 24.0f);
43 Объявляет — const FVector2D Icon32x32(32.0f, 32.0f);
44 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
45 Объявляет — const FString RigVMPluginContentDir = FPaths::EnginePluginsDir() / TEXT("Runtime/RigVM/Content");
46 Объявляет — const FString EngineEditorSlateDir = FPaths::EngineContentDir() / TEXT("Editor/Slate");
47 Вызывает SetContentRoot(RigVMPluginContentDir)
48 Вызывает SetCoreContentRoot(EngineEditorSlateDir)
50 Объявляет — const FSlateColor DefaultForeground(FLinearColor(0.72f, 0.72f, 0.72f, 1.f));
53 Вызывает Set("RigVMEditMode", new IMAGE_BRUSH_SVG("Slate/RigVM_Release", Icon40x40))
54 Вызывает Set("RigVMEditMode.Small", new IMAGE_BRUSH_SVG("Slate/RigVM_Release", Icon20x20))
59 Вызывает Set("RigVM.TabIcon", new IMAGE_BRUSH("Slate/RigVM_Tab_16x", Icon16x16))
60 Вызывает Set("ExecutionStack.TabIcon", new IMAGE_BRUSH_SVG("Slate/RigVM_ExecutionStack", Icon16x16))
63 Вызывает Set("RigVM.Unit", new IMAGE_BRUSH("Slate/RigVM_Unit_16x", Icon16x16))
64 Вызывает Set("RigVM.Template", new IMAGE_BRUSH("Slate/RigVM_Template_16x", Icon16x16))
66 Вызывает Set("RigVM.AutoCompileGraph", new IMAGE_BRUSH("Slate/RigVM_AutoCompile", Icon20x20))
67 Вызывает Set("RigVM.AutoCompileGraph.Small", new IMAGE_BRUSH("Slate/RigVM_AutoCompile", Icon20x20))
69 Вызывает Set("RigVM.Bug.Dot", new IMAGE_BRUSH("Slate/RigVM_BugDot_32x", Icon16x16))
70 Вызывает Set("RigVM.Bug.Normal", new IMAGE_BRUSH("Slate/RigVM_Bug_28x", Icon14x14))
71 Вызывает Set("RigVM.Bug.Open", new IMAGE_BRUSH("Slate/RigVM_BugOpen_28x", Icon14x14))
72 Вызывает Set("RigVM.Bug.Solid", new IMAGE_BRUSH("Slate/RigVM_BugSolid_28x", Icon14x14))
74 Вызывает Set("RigVM.ResumeExecution", new IMAGE_BRUSH_SVG("Slate/RigVM_Resume", Icon40x40))
75 Вызывает Set("RigVM.ReleaseMode", new IMAGE_BRUSH_SVG("Slate/RigVM_Release", Icon40x40))
76 Вызывает Set("RigVM.DebugMode", new CORE_IMAGE_BRUSH_SVG("Starship/Common/Debug", Icon40x40))
81 Вызывает Set("RigVM.Node.PinTree.Arrow_Collapsed_Left", new IMAGE_BRUSH("Slate/RigVM_TreeArrow_Collapsed_Left", Icon10x10, DefaultForeground))
82 Вызывает Set("RigVM.Node.PinTree.Arrow_Collapsed_Hovered_Left", new IMAGE_BRUSH("Slate/RigVM_TreeArrow_Collapsed_Hovered_Left", Icon10x10, DefaultForeground))
84 Вызывает Set("RigVM.Node.PinTree.Arrow_Expanded_Left", new IMAGE_BRUSH("Slate/RigVM_TreeArrow_Expanded_Left", Icon10x10, DefaultForeground))
85 Вызывает Set("RigVM.Node.PinTree.Arrow_Expanded_Hovered_Left", new IMAGE_BRUSH("Slate/RigVM_TreeArrow_Expanded_Hovered_Left", Icon10x10, DefaultForeground))
87 Вызывает Set("RigVM.Node.PinTree.Arrow_Collapsed_Right", new IMAGE_BRUSH("Slate/RigVM_TreeArrow_Collapsed_Right", Icon10x10, DefaultForeground))
88 Вызывает Set("RigVM.Node.PinTree.Arrow_Collapsed_Hovered_Right", new IMAGE_BRUSH("Slate/RigVM_TreeArrow_Collapsed_Hovered_Right", Icon10x10, DefaultForeground))
90 Вызывает Set("RigVM.Node.PinTree.Arrow_Expanded_Right", new IMAGE_BRUSH("Slate/RigVM_TreeArrow_Expanded_Right", Icon10x10, DefaultForeground))
91 Вызывает Set("RigVM.Node.PinTree.Arrow_Expanded_Hovered_Right", new IMAGE_BRUSH("Slate/RigVM_TreeArrow_Expanded_Hovered_Right", Icon10x10, DefaultForeground))
96 Объявляет — FButtonStyle TagButton = FCoreStyle::Get().GetWidgetStyle<FButtonStyle>("Button");
99 Вызывает TagButton .SetNormalPadding(0) .SetPressedPadding(0)
103 Вызывает Set( "TagButton", TagButton )
108 Вызывает Set("RigVM.TagCapsule", new FSlateRoundedBoxBrush(FStyleColors::Secondary, 3.0f))
109 Вызывает Set("RigVM.TagCapsuleDark", new FSlateRoundedBoxBrush(FStyleColors::Header, 3.0f))
```

<a id="sym-742369"></a>

## FRigVMEditorStyle::Get

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorStyle.h, строка 114 · function

```
FRigVMEditorStyle & FRigVMEditorStyle::Get()
```

Границы Ctags · строки 114–118

```
116 Объявляет — static FRigVMEditorStyle Inst;
117 Возвращает Inst
```

<a id="sym-742370"></a>

## FRigVMEditorStyle::Register

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorStyle.h, строка 120 · function

```
void FRigVMEditorStyle::Register()
```

AST · строки 120–123

```
122 Вызывает FSlateStyleRegistry::RegisterSlateStyle(Get())
```

<a id="sym-742371"></a>

## FRigVMEditorStyle::Unregister

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorStyle.h, строка 125 · function

```
void FRigVMEditorStyle::Unregister()
```

AST · строки 125–128

```
127 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(Get())
```

<a id="sym-742372"></a>

## UE::RigVM::Editor::Tools::PasteNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorTools.h, строка 21 · prototype

```
bool UE::RigVM::Editor::Tools::PasteNodes(const FVector2D & PasteLocation,const FString & TextToImport,URigVMController * InFocusedController,URigVMGraph * InFocusedModel,URigVMFunctionLibrary * InLocalFunctionLibrary,IRigVMGraphFunctionHost * InGraphFunctionHost,bool bSetupUndoRedo=true,bool bPrintPythonCommands=false)
```

[Разбор связанной реализации](symbols-0741.md#sym-740215)

<a id="sym-742373"></a>

## UE::RigVM::Editor::Tools::ImportNodesFromText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorTools.h, строка 30 · prototype

```
TArray<FName> UE::RigVM::Editor::Tools::ImportNodesFromText(const FVector2D & PasteLocation,const FString & TextToImport,URigVMController * InFocusedController,URigVMGraph * InFocusedModel,URigVMFunctionLibrary * InLocalFunctionLibrary,IRigVMGraphFunctionHost * InGraphFunctionHost,bool bSetupUndoRedo=true,bool bPrintPythonCommands=false)
```

[Разбор связанной реализации](symbols-0741.md#sym-740216)

<a id="sym-742374"></a>

## UE::RigVM::Editor::Tools::OnRequestLocalizeFunctionDialog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorTools.h, строка 39 · prototype

```
void UE::RigVM::Editor::Tools::OnRequestLocalizeFunctionDialog(FRigVMGraphFunctionIdentifier & InFunction,URigVMController * InTargetController,IRigVMGraphFunctionHost * InTargetFunctionHost,bool bForce)
```

[Разбор связанной реализации](symbols-0741.md#sym-740218)

<a id="sym-742375"></a>

## UE::RigVM::Editor::Tools::FindAssetFromAnyPath

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorTools.h, строка 44 · prototype

```
FAssetData UE::RigVM::Editor::Tools::FindAssetFromAnyPath(const FString & InPartialOrFullPath,bool bConvertToRootPath)
```

[Разбор связанной реализации](symbols-0741.md#sym-740219)

<a id="sym-742376"></a>

## UE::RigVM::Editor::Tools::FFilterByAssetTag::FFilterByAssetTag

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorTools.h, строка 49 · prototype

```
UE_API UE::RigVM::Editor::Tools::FFilterByAssetTag::FFilterByAssetTag(TSharedPtr<FFrontendFilterCategory> InCategory,const FRigVMTag & InTag)
```

[Разбор связанной реализации](symbols-0741.md#sym-740220)

<a id="sym-742377"></a>

## UE::RigVM::Editor::Tools::FFilterByAssetTag::GetName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorTools.h, строка 51 · function

```
FString UE::RigVM::Editor::Tools::FFilterByAssetTag::GetName() const
```

AST · строки 51–51

```
51 Возвращает Tag.bMarksSubjectAsInvalid ? TEXT("Exclude ") + Tag.Name.ToString() : Tag.Name.ToString()
```

<a id="sym-742378"></a>

## UE::RigVM::Editor::Tools::FFilterByAssetTag::GetDisplayName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorTools.h, строка 52 · function

```
FText UE::RigVM::Editor::Tools::FFilterByAssetTag::GetDisplayName() const
```

AST · строки 52–52

```
52 Возвращает FText::FromString(Tag.bMarksSubjectAsInvalid ? TEXT("Exclude ") + Tag.GetLabel() : Tag.GetLabel())
```

<a id="sym-742379"></a>

## UE::RigVM::Editor::Tools::FFilterByAssetTag::GetToolTipText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorTools.h, строка 53 · function

```
FText UE::RigVM::Editor::Tools::FFilterByAssetTag::GetToolTipText() const
```

AST · строки 53–53

```
53 Возвращает Tag.ToolTip
```

<a id="sym-742380"></a>

## UE::RigVM::Editor::Tools::FFilterByAssetTag::GetColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorTools.h, строка 54 · function

```
FLinearColor UE::RigVM::Editor::Tools::FFilterByAssetTag::GetColor() const
```

AST · строки 54–54

```
54 Возвращает Tag.Color
```

<a id="sym-742381"></a>

## UE::RigVM::Editor::Tools::FFilterByAssetTag::PassesFilter

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorTools.h, строка 56 · prototype

```
UE_API bool UE::RigVM::Editor::Tools::FFilterByAssetTag::PassesFilter(const FContentBrowserItem & InItem) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740221)

<a id="sym-742382"></a>

## UE::RigVM::Editor::Tools::FFilterByAssetTag::ShouldBeMarkedAsInvalid

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMEditorTools.h, строка 57 · function

```
bool UE::RigVM::Editor::Tools::FFilterByAssetTag::ShouldBeMarkedAsInvalid() const
```

AST · строки 57–57

```
57 Возвращает Tag.bMarksSubjectAsInvalid
```

<a id="sym-742383"></a>

## FRigVMExecutionStackCommands::FRigVMExecutionStackCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMExecutionStackCommands.h, строка 11 · function

```
FRigVMExecutionStackCommands::FRigVMExecutionStackCommands()
```

AST · строки 11–18

```
11 Инициализирует — : TCommands<FRigVMExecutionStackCommands> ( "RigVMExecutionStack", NSLOCTEXT("Contexts", "RigStack", "Execution Stack"), NAME_None, // "MainFrame" // @todo Fix this crash "RigVMEditorStyle" // Icon Style Set )
18 Пустое тело функции.
```

<a id="sym-742384"></a>

## FRigVMExecutionStackCommands::RegisterCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMExecutionStackCommands.h, строка 38 · prototype

```
void FRigVMExecutionStackCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0741.md#sym-740223)

Комментарий исходника

```
Initialize commands
```

<a id="sym-742385"></a>

## FRigVMExecutionStackTabSummoner::FRigVMExecutionStackTabSummoner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMExecutionStackTabSummoner.h, строка 19 · prototype

```
UE_API FRigVMExecutionStackTabSummoner::FRigVMExecutionStackTabSummoner(const TSharedRef<IRigVMEditor> & InRigVMEditor)
```

[Разбор связанной реализации](symbols-0741.md#sym-740224)

<a id="sym-742386"></a>

## FRigVMExecutionStackTabSummoner::CreateTabBody

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMExecutionStackTabSummoner.h, строка 21 · prototype

```
UE_API TSharedRef<SWidget> FRigVMExecutionStackTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740225)

<a id="sym-742387"></a>

## FRigVMFindResult::FRigVMFindResult

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 26 · prototype

```
FRigVMFindResult::FRigVMFindResult()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-742388"></a>

## FRigVMFindResult::~FRigVMFindResult

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 27 · prototype

```
FRigVMFindResult::~FRigVMFindResult()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-742389"></a>

## FRigVMFindResult::FRigVMFindResult

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 31 · prototype

```
UE_API FRigVMFindResult::FRigVMFindResult(TWeakObjectPtr<URigVMBlueprint> InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740229)

Комментарий исходника

```
Create a root
```

<a id="sym-742390"></a>

## FRigVMFindResult::FRigVMFindResult

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 33 · prototype

```
UE_API FRigVMFindResult::FRigVMFindResult(TWeakObjectPtr<URigVMBlueprint> InBlueprint,const FText & InDisplayText)
```

[Разбор связанной реализации](symbols-0741.md#sym-740230)

<a id="sym-742391"></a>

## FRigVMFindResult::FRigVMFindResult

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 34 · prototype

```
UE_API FRigVMFindResult::FRigVMFindResult(TWeakInterfacePtr<IRigVMEditorAssetInterface> InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740231)

<a id="sym-742392"></a>

## FRigVMFindResult::FRigVMFindResult

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 35 · prototype

```
UE_API FRigVMFindResult::FRigVMFindResult(TWeakInterfacePtr<IRigVMEditorAssetInterface> InBlueprint,const FText & InDisplayText)
```

[Разбор связанной реализации](symbols-0741.md#sym-740232)

<a id="sym-742393"></a>

## FRigVMFindResult::OnClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 38 · prototype

```
UE_API FReply FRigVMFindResult::OnClick()
```

[Разбор связанной реализации](symbols-0741.md#sym-740233)

Комментарий исходника

```
Called when user clicks on the search item
```

<a id="sym-742394"></a>

## FRigVMFindResult::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 41 · prototype

```
UE_API FText FRigVMFindResult::GetCategory() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740235)

Комментарий исходника

```
Get Category for this search result
```

<a id="sym-742395"></a>

## FRigVMFindResult::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 44 · prototype

```
UE_API TSharedRef<SWidget> FRigVMFindResult::CreateIcon() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740236)

Комментарий исходника

```
Create an icon to represent the result
```

<a id="sym-742396"></a>

## FRigVMFindResult::FinalizeSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 47 · function

```
void FRigVMFindResult::FinalizeSearchData()
```

Границы Ctags · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-742397"></a>

## FRigVMFindResult::GetBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 51 · prototype

```
UE_API URigVMBlueprint * FRigVMFindResult::GetBlueprint() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740237)

Комментарий исходника

```
gets the blueprint housing all these search results
```

<a id="sym-742398"></a>

## FRigVMFindResult::GetRigVMAssetInterface

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 52 · prototype

```
UE_API FRigVMEditorAssetInterfacePtr FRigVMFindResult::GetRigVMAssetInterface()
```

[Разбор связанной реализации](symbols-0741.md#sym-740238)

<a id="sym-742399"></a>

## FRigVMFindResult::GetRigVMAssetInterface

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 53 · prototype

```
UE_API const FRigVMEditorAssetInterfacePtr FRigVMFindResult::GetRigVMAssetInterface() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740239)

<a id="sym-742400"></a>

## FRigVMFindResult::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 61 · function

```
void FRigVMFindResult::ParseSearchInfo(FText InKey,FText InValue)
```

Границы Ctags · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-742401"></a>

## FRigVMFindResult::GetObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 64 · prototype

```
UE_API UObject * FRigVMFindResult::GetObject(FRigVMEditorAssetInterfacePtr InBlueprint) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740234)

Комментарий исходника

```
Returns the Object represented by this search information give the Blueprint it can be found in
```

<a id="sym-742402"></a>

## FRigVMFindResult::GetDisplayString

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 67 · prototype

```
UE_API FText FRigVMFindResult::GetDisplayString() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740240)

Комментарий исходника

```
Returns the display string for the row
```

<a id="sym-742403"></a>

## RigVMFindReferencesHelpers::GetPinTypeAsString

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 96 · prototype

```
FString RigVMFindReferencesHelpers::GetPinTypeAsString(const FEdGraphPinType & InPinType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740226)

Комментарий исходника

```
Retrieves the pin type as a string value

@param InPinType		The pin type to look at

@return				The pin type as a string in format [category]'[sub-category object]'
```

<a id="sym-742404"></a>

## RigVMFindReferencesHelpers::ParsePinType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 106 · prototype

```
bool RigVMFindReferencesHelpers::ParsePinType(FText InKey,FText InValue,FEdGraphPinType & InOutPinType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740227)

Комментарий исходника

```
Parses a pin type from passed in key names and values

@param InKey					The key name for what the data should be translated as
@param InValue				Value to be be translated
@param InOutPinType			Modifies the PinType based on the passed parameters, building it up over multiple calls
@return						TRUE when the parsing is successful
```

<a id="sym-742405"></a>

## RigVMFindReferencesHelpers::ExpandAllChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 111 · prototype

```
void RigVMFindReferencesHelpers::ExpandAllChildren(FRigVMFindResultPtr InTreeNode,TSharedPtr<STreeView<FRigVMFindResultPtr>> InTreeView)
```

[Разбор связанной реализации](symbols-0741.md#sym-740228)

Комментарий исходника

```
Iterates through all the given tree node's children and tells the tree view to expand them
```

<a id="sym-742406"></a>

## FRigVMFindReferencesGraphNode::FRigVMFindReferencesGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 119 · prototype

```
FRigVMFindReferencesGraphNode::FRigVMFindReferencesGraphNode(TWeakObjectPtr<URigVMBlueprint> InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740241)

<a id="sym-742407"></a>

## FRigVMFindReferencesGraphNode::FRigVMFindReferencesGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 120 · prototype

```
FRigVMFindReferencesGraphNode::FRigVMFindReferencesGraphNode(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740242)

<a id="sym-742408"></a>

## FRigVMFindReferencesGraphNode::~FRigVMFindReferencesGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 121 · prototype

```
FRigVMFindReferencesGraphNode::~FRigVMFindReferencesGraphNode()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-742409"></a>

## FRigVMFindReferencesGraphNode::OnClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 124 · prototype

```
FReply FRigVMFindReferencesGraphNode::OnClick()
```

[Разбор связанной реализации](symbols-0741.md#sym-740243)

Комментарий исходника

```
FRigVMFindResult Interface
```

<a id="sym-742410"></a>

## FRigVMFindReferencesGraphNode::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 125 · prototype

```
TSharedRef<SWidget> FRigVMFindReferencesGraphNode::CreateIcon() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740244)

<a id="sym-742411"></a>

## FRigVMFindReferencesGraphNode::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 126 · prototype

```
void FRigVMFindReferencesGraphNode::ParseSearchInfo(FText InKey,FText InValue)
```

[Разбор связанной реализации](symbols-0741.md#sym-740245)

<a id="sym-742412"></a>

## FRigVMFindReferencesGraphNode::FinalizeSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 127 · prototype

```
void FRigVMFindReferencesGraphNode::FinalizeSearchData()
```

[Разбор связанной реализации](symbols-0741.md#sym-740246)

<a id="sym-742413"></a>

## FRigVMFindReferencesGraphNode::GetObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 128 · prototype

```
UObject * FRigVMFindReferencesGraphNode::GetObject(FRigVMEditorAssetInterfacePtr InBlueprint) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740247)

<a id="sym-742414"></a>

## FRigVMFindReferencesGraphNode::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 129 · prototype

```
FText FRigVMFindReferencesGraphNode::GetCategory() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740248)

<a id="sym-742415"></a>

## FRigVMFindReferencesPin::FRigVMFindReferencesPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 154 · prototype

```
FRigVMFindReferencesPin::FRigVMFindReferencesPin(TWeakObjectPtr<URigVMBlueprint> InBlueprint,FString InSchemaName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740249)

<a id="sym-742416"></a>

## FRigVMFindReferencesPin::FRigVMFindReferencesPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 155 · prototype

```
FRigVMFindReferencesPin::FRigVMFindReferencesPin(FRigVMEditorAssetInterfacePtr InBlueprint,FString InSchemaName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740250)

<a id="sym-742417"></a>

## FRigVMFindReferencesPin::~FRigVMFindReferencesPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 156 · prototype

```
FRigVMFindReferencesPin::~FRigVMFindReferencesPin()
```

Явное объявление · строки 156–156

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-742418"></a>

## FRigVMFindReferencesPin::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 159 · prototype

```
TSharedRef<SWidget> FRigVMFindReferencesPin::CreateIcon() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740251)

Комментарий исходника

```
FRigVMFindResult Interface
```

<a id="sym-742419"></a>

## FRigVMFindReferencesPin::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 160 · prototype

```
void FRigVMFindReferencesPin::ParseSearchInfo(FText InKey,FText InValue)
```

[Разбор связанной реализации](symbols-0741.md#sym-740252)

<a id="sym-742420"></a>

## FRigVMFindReferencesPin::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 161 · prototype

```
FText FRigVMFindReferencesPin::GetCategory() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740253)

<a id="sym-742421"></a>

## FRigVMFindReferencesPin::FinalizeSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 162 · prototype

```
void FRigVMFindReferencesPin::FinalizeSearchData()
```

[Разбор связанной реализации](symbols-0741.md#sym-740254)

<a id="sym-742422"></a>

## FRigVMFindReferencesVariable::FRigVMFindReferencesVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 181 · prototype

```
FRigVMFindReferencesVariable::FRigVMFindReferencesVariable(TWeakObjectPtr<URigVMBlueprint> InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740255)

<a id="sym-742423"></a>

## FRigVMFindReferencesVariable::FRigVMFindReferencesVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 182 · prototype

```
FRigVMFindReferencesVariable::FRigVMFindReferencesVariable(FRigVMEditorAssetInterfacePtr InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740256)

<a id="sym-742424"></a>

## FRigVMFindReferencesVariable::~FRigVMFindReferencesVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 183 · prototype

```
FRigVMFindReferencesVariable::~FRigVMFindReferencesVariable()
```

Явное объявление · строки 183–183

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-742425"></a>

## FRigVMFindReferencesVariable::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 186 · prototype

```
TSharedRef<SWidget> FRigVMFindReferencesVariable::CreateIcon() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740257)

Комментарий исходника

```
FRigVMFindResult Interface
```

<a id="sym-742426"></a>

## FRigVMFindReferencesVariable::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 187 · prototype

```
void FRigVMFindReferencesVariable::ParseSearchInfo(FText InKey,FText InValue)
```

[Разбор связанной реализации](symbols-0741.md#sym-740258)

<a id="sym-742427"></a>

## FRigVMFindReferencesVariable::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 188 · prototype

```
FText FRigVMFindReferencesVariable::GetCategory() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740259)

<a id="sym-742428"></a>

## FRigVMFindReferencesVariable::FinalizeSearchData

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 189 · prototype

```
void FRigVMFindReferencesVariable::FinalizeSearchData()
```

[Разбор связанной реализации](symbols-0741.md#sym-740260)

<a id="sym-742429"></a>

## FRigVMFindReferencesGraph::FRigVMFindReferencesGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 205 · prototype

```
FRigVMFindReferencesGraph::FRigVMFindReferencesGraph(TWeakObjectPtr<URigVMBlueprint> InBlueprint,EGraphType InGraphType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740261)

<a id="sym-742430"></a>

## FRigVMFindReferencesGraph::FRigVMFindReferencesGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 206 · prototype

```
FRigVMFindReferencesGraph::FRigVMFindReferencesGraph(FRigVMEditorAssetInterfacePtr InBlueprint,EGraphType InGraphType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740262)

<a id="sym-742431"></a>

## FRigVMFindReferencesGraph::~FRigVMFindReferencesGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 207 · prototype

```
FRigVMFindReferencesGraph::~FRigVMFindReferencesGraph()
```

Явное объявление · строки 207–207

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-742432"></a>

## FRigVMFindReferencesGraph::OnClick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 210 · prototype

```
FReply FRigVMFindReferencesGraph::OnClick()
```

[Разбор связанной реализации](symbols-0741.md#sym-740263)

Комментарий исходника

```
FRigVMFindResult Interface
```

<a id="sym-742433"></a>

## FRigVMFindReferencesGraph::CreateIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 211 · prototype

```
TSharedRef<SWidget> FRigVMFindReferencesGraph::CreateIcon() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740264)

<a id="sym-742434"></a>

## FRigVMFindReferencesGraph::ParseSearchInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 212 · prototype

```
void FRigVMFindReferencesGraph::ParseSearchInfo(FText InKey,FText InValue)
```

[Разбор связанной реализации](symbols-0741.md#sym-740265)

<a id="sym-742435"></a>

## FRigVMFindReferencesGraph::GetCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 213 · prototype

```
FText FRigVMFindReferencesGraph::GetCategory() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740266)

<a id="sym-742436"></a>

## SRigVMFindReferences::SLATE_BEGIN_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 225 · function

```
SRigVMFindReferences::SLATE_BEGIN_ARGS(SRigVMFindReferences)
```

AST · строки 225–226

```
226 Пустое тело функции.
```

<a id="sym-742437"></a>

## SRigVMFindReferences::SLATE_END_ARGS

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 227 · prototype

```
SRigVMFindReferences::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-742438"></a>

## SRigVMFindReferences::FocusForUse

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 232 · prototype

```
UE_API void SRigVMFindReferences::FocusForUse(bool bSetFindWithinBlueprint,FString NewSearchTerms=FString (),bool bSelectFirstResult=false)
```

[Разбор связанной реализации](symbols-0741.md#sym-740269)

Комментарий исходника

```
Focuses this widget's search box, and changes the mode as well, and optionally the search terms
```

<a id="sym-742439"></a>

## SRigVMFindReferences::OnKeyDown

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 235 · prototype

```
UE_API FReply SRigVMFindReferences::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0741.md#sym-740284)

Комментарий исходника

```
SWidget overrides
```

<a id="sym-742440"></a>

## SRigVMFindReferences::FindReferences

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 240 · prototype

```
UE_API void SRigVMFindReferences::FindReferences(const FString & SearchTerms)
```

[Разбор связанной реализации](symbols-0741.md#sym-740270)

Комментарий исходника

```
The main function that will find references and build the tree
```

<a id="sym-742441"></a>

## SRigVMFindReferences::RegisterCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 243 · prototype

```
UE_API void SRigVMFindReferences::RegisterCommands()
```

[Разбор связанной реализации](symbols-0741.md#sym-740268)

Комментарий исходника

```
Register any Find-in-Blueprint commands
```

<a id="sym-742442"></a>

## SRigVMFindReferences::OnSearchTextChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 246 · prototype

```
UE_API void SRigVMFindReferences::OnSearchTextChanged(const FText & Text)
```

[Разбор связанной реализации](symbols-0741.md#sym-740275)

Комментарий исходника

```
Called when user changes the text they are searching for
```

<a id="sym-742443"></a>

## SRigVMFindReferences::OnSearchTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 249 · prototype

```
UE_API void SRigVMFindReferences::OnSearchTextCommitted(const FText & Text,ETextCommit::Type CommitType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740276)

Комментарий исходника

```
Called when user changes commits text to the search box
```

<a id="sym-742444"></a>

## SRigVMFindReferences::OnGetChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 252 · prototype

```
UE_API void SRigVMFindReferences::OnGetChildren(FRigVMFindResultPtr InItem,TArray<FRigVMFindResultPtr> & OutChildren)
```

[Разбор связанной реализации](symbols-0741.md#sym-740278)

Комментарий исходника

```
Get the children of a row
```

<a id="sym-742445"></a>

## SRigVMFindReferences::OnTreeSelectionDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 255 · prototype

```
UE_API void SRigVMFindReferences::OnTreeSelectionDoubleClicked(FRigVMFindResultPtr Item)
```

[Разбор связанной реализации](symbols-0741.md#sym-740279)

Комментарий исходника

```
Called when user double clicks on a new result
```

<a id="sym-742446"></a>

## SRigVMFindReferences::OnGenerateRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 258 · prototype

```
UE_API TSharedRef<ITableRow> SRigVMFindReferences::OnGenerateRow(FRigVMFindResultPtr InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0741.md#sym-740277)

Комментарий исходника

```
Called when a new row is being generated
```

<a id="sym-742447"></a>

## SRigVMFindReferences::OnContextMenuOpening

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 261 · prototype

```
UE_API TSharedPtr<SWidget> SRigVMFindReferences::OnContextMenuOpening()
```

[Разбор связанной реализации](symbols-0741.md#sym-740280)

Комментарий исходника

```
Callback to build the context menu when right clicking in the tree
```

<a id="sym-742448"></a>

## SRigVMFindReferences::SelectAllItemsHelper

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 264 · prototype

```
UE_API void SRigVMFindReferences::SelectAllItemsHelper(FRigVMFindResultPtr InItemToSelect)
```

[Разбор связанной реализации](symbols-0741.md#sym-740281)

Комментарий исходника

```
Helper function to select all items
```

<a id="sym-742449"></a>

## SRigVMFindReferences::OnSelectAllAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 267 · prototype

```
UE_API void SRigVMFindReferences::OnSelectAllAction()
```

[Разбор связанной реализации](symbols-0741.md#sym-740282)

Комментарий исходника

```
Callback when user attempts to select all items in the search results
```

<a id="sym-742450"></a>

## SRigVMFindReferences::OnCopyAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferences.h, строка 270 · prototype

```
UE_API void SRigVMFindReferences::OnCopyAction()
```

[Разбор связанной реализации](symbols-0741.md#sym-740283)

Комментарий исходника

```
Callback when user attempts to copy their selection in the Find-in-Blueprints
```

<a id="sym-742451"></a>

## FRigVMFindReferencesTabSummoner::TabID

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferencesTabSummoner.h, строка 22 · function

```
const FName FRigVMFindReferencesTabSummoner::TabID()
```

AST · строки 22–22

```
22 Объявляет — static FName ID = TEXT("RigVM Find References");
22 Возвращает ID
```

<a id="sym-742452"></a>

## FRigVMFindReferencesTabSummoner::FRigVMFindReferencesTabSummoner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferencesTabSummoner.h, строка 24 · prototype

```
UE_API FRigVMFindReferencesTabSummoner::FRigVMFindReferencesTabSummoner(TSharedPtr<class FAssetEditorToolkit> InHostingApp)
```

[Разбор связанной реализации](symbols-0741.md#sym-740285)

<a id="sym-742453"></a>

## FRigVMFindReferencesTabSummoner::CreateTabBody

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferencesTabSummoner.h, строка 26 · prototype

```
UE_API TSharedRef<SWidget> FRigVMFindReferencesTabSummoner::CreateTabBody(const FWorkflowTabSpawnInfo & Info) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740286)

<a id="sym-742454"></a>

## FRigVMFindReferencesTabSummoner::GetTabToolTipText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMFindReferencesTabSummoner.h, строка 28 · function

```
FText FRigVMFindReferencesTabSummoner::GetTabToolTipText(const FWorkflowTabSpawnInfo & Info) const
```

AST · строки 28–31

```
30 Возвращает LOCTEXT("FindResultsTooltip", "The find results tab shows results of searching this Blueprint (or all Blueprints).")
```

<a id="sym-742455"></a>

## FRigVMFunctionArgumentReorderDragDropOp::DRAG_DROP_OPERATOR_TYPE

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 34 · prototype

```
FRigVMFunctionArgumentReorderDragDropOp::DRAG_DROP_OPERATOR_TYPE(FRigVMFunctionArgumentReorderDragDropOp,FDecoratedDragDropOp)
```

[Одноимённые определения макроса](macros.md#macro-470)

<a id="sym-742456"></a>

## FRigVMFunctionArgumentReorderDragDropOp::Init

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 39 · prototype

```
void FRigVMFunctionArgumentReorderDragDropOp::Init()
```

[Разбор связанной реализации](symbols-0741.md#sym-740288)

Комментарий исходника

```
Inits the tooltip, needs to be called after constructing
```

<a id="sym-742457"></a>

## FRigVMFunctionArgumentReorderDragDropOp::SetValidTarget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 42 · prototype

```
void FRigVMFunctionArgumentReorderDragDropOp::SetValidTarget(bool IsValidTarget)
```

[Разбор связанной реализации](symbols-0741.md#sym-740289)

Комментарий исходника

```
Update the drag tool tip indicating whether the current drop target is valid
```

<a id="sym-742458"></a>

## FRigVMFunctionArgumentReorderDragDropOp::GetPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 44 · prototype

```
const URigVMPin * FRigVMFunctionArgumentReorderDragDropOp::GetPin() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740290)

<a id="sym-742459"></a>

## FRigVMFunctionArgumentReorderDragDropHandler::FRigVMFunctionArgumentReorderDragDropHandler

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 53 · function

```
FRigVMFunctionArgumentReorderDragDropHandler::FRigVMFunctionArgumentReorderDragDropHandler(const TWeakObjectPtr<URigVMPin> & InPinPtr,const TWeakObjectPtr<URigVMGraph> & InGraphPtr,const TWeakInterfacePtr<IRigVMClientHost> & InWeakRigVMClientHost)
```

AST · строки 53–62

```
58 Инициализирует — : PinPtr(InPinPtr) , GraphPtr(InGraphPtr) , WeakRigVMClientHost(InWeakRigVMClientHost)
61 Пустое тело функции.
```

<a id="sym-742460"></a>

## FRigVMFunctionArgumentReorderDragDropHandler::~FRigVMFunctionArgumentReorderDragDropHandler

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 64 · prototype

```
FRigVMFunctionArgumentReorderDragDropHandler::~FRigVMFunctionArgumentReorderDragDropHandler()
```

Явное объявление · строки 64–64

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-742461"></a>

## FRigVMFunctionArgumentReorderDragDropHandler::CreateDragDropOperation

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 66 · prototype

```
TSharedPtr<FDragDropOperation> FRigVMFunctionArgumentReorderDragDropHandler::CreateDragDropOperation() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740291)

<a id="sym-742462"></a>

## FRigVMFunctionArgumentReorderDragDropHandler::AcceptDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 67 · prototype

```
bool FRigVMFunctionArgumentReorderDragDropHandler::AcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740292)

<a id="sym-742463"></a>

## FRigVMFunctionArgumentReorderDragDropHandler::CanAcceptDrop

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 68 · prototype

```
TOptional<EItemDropZone> FRigVMFunctionArgumentReorderDragDropHandler::CanAcceptDrop(const FDragDropEvent & DragDropEvent,EItemDropZone DropZone) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740293)

<a id="sym-742464"></a>

## FRigVMFunctionArgumentReorderDragDropHandler::GetPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 70 · prototype

```
const URigVMPin * FRigVMFunctionArgumentReorderDragDropHandler::GetPin() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740294)

<a id="sym-742465"></a>

## FRigVMFunctionArgumentGroupLayout::FRigVMFunctionArgumentGroupLayout

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 81 · prototype

```
UE_API FRigVMFunctionArgumentGroupLayout::FRigVMFunctionArgumentGroupLayout(const TWeakObjectPtr<URigVMGraph> & InGraph,const TWeakInterfacePtr<IRigVMClientHost> & InRigVMClientHost,const TWeakPtr<IRigVMEditor> & InEditor,bool bInputs)
```

[Разбор связанной реализации](symbols-0741.md#sym-740295)

<a id="sym-742466"></a>

## FRigVMFunctionArgumentGroupLayout::~FRigVMFunctionArgumentGroupLayout

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 86 · prototype

```
UE_API FRigVMFunctionArgumentGroupLayout::~FRigVMFunctionArgumentGroupLayout()
```

[Разбор связанной реализации](symbols-0741.md#sym-740296)

<a id="sym-742467"></a>

## FRigVMFunctionArgumentGroupLayout::SetOnRebuildChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 90 · function

```
void FRigVMFunctionArgumentGroupLayout::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 90–90

```
90 Записывает в OnRebuildChildren значение InOnRegenerateChildren
```

<a id="sym-742468"></a>

## FRigVMFunctionArgumentGroupLayout::GenerateHeaderRowContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 91 · function

```
void FRigVMFunctionArgumentGroupLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 91–91

```
91 Пустое тело функции.
```

<a id="sym-742469"></a>

## FRigVMFunctionArgumentGroupLayout::GenerateChildContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 92 · prototype

```
UE_API void FRigVMFunctionArgumentGroupLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740297)

<a id="sym-742470"></a>

## FRigVMFunctionArgumentGroupLayout::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 93 · function

```
void FRigVMFunctionArgumentGroupLayout::Tick(float DeltaTime)
```

AST · строки 93–93

```
93 Пустое тело функции.
```

<a id="sym-742471"></a>

## FRigVMFunctionArgumentGroupLayout::RequiresTick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 94 · function

```
bool FRigVMFunctionArgumentGroupLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 94–94

```
94 Возвращает false
```

<a id="sym-742472"></a>

## FRigVMFunctionArgumentGroupLayout::GetName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 95 · function

```
FName FRigVMFunctionArgumentGroupLayout::GetName() const
```

AST · строки 95–95

```
95 Возвращает NAME_None
```

<a id="sym-742473"></a>

## FRigVMFunctionArgumentGroupLayout::InitiallyCollapsed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 96 · function

```
bool FRigVMFunctionArgumentGroupLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 96–96

```
96 Возвращает false
```

<a id="sym-742474"></a>

## FRigVMFunctionArgumentGroupLayout::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 100 · prototype

```
UE_API void FRigVMFunctionArgumentGroupLayout::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0741.md#sym-740298)

<a id="sym-742475"></a>

## FRigVMFunctionArgumentLayout::FRigVMFunctionArgumentLayout

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 113 · function

```
FRigVMFunctionArgumentLayout::FRigVMFunctionArgumentLayout(const TWeakObjectPtr<URigVMPin> & InPin,const TWeakObjectPtr<URigVMGraph> & InGraph,const TWeakInterfacePtr<IRigVMClientHost> & InRigVMClientHost,const TWeakPtr<IRigVMEditor> & InEditor)
```

AST · строки 113–123

```
118 Инициализирует — : PinPtr(InPin) , GraphPtr(InGraph) , WeakRigVMClientHost(InRigVMClientHost) , RigVMEditorPtr(InEditor) , NameValidator((const FRigVMEditorAssetInterfacePtr)nullptr, InGraph.Get(), InPin->GetFName())
123 Пустое тело функции.
```

<a id="sym-742476"></a>

## FRigVMFunctionArgumentLayout::GenerateHeaderRowContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 128 · prototype

```
UE_API void FRigVMFunctionArgumentLayout::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

[Разбор связанной реализации](symbols-0741.md#sym-740301)

Комментарий исходника

```
IDetailCustomNodeBuilder Interface
```

<a id="sym-742477"></a>

## FRigVMFunctionArgumentLayout::GenerateChildContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 129 · prototype

```
UE_API void FRigVMFunctionArgumentLayout::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740303)

<a id="sym-742478"></a>

## FRigVMFunctionArgumentLayout::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 130 · function

```
void FRigVMFunctionArgumentLayout::Tick(float DeltaTime)
```

AST · строки 130–130

```
130 Пустое тело функции.
```

<a id="sym-742479"></a>

## FRigVMFunctionArgumentLayout::RequiresTick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 131 · function

```
bool FRigVMFunctionArgumentLayout::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 131–131

```
131 Возвращает false
```

<a id="sym-742480"></a>

## FRigVMFunctionArgumentLayout::GetName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 132 · function

```
FName FRigVMFunctionArgumentLayout::GetName() const
```

AST · строки 132–132

```
132 Возвращает PinPtr.Get()->GetFName()
```

<a id="sym-742481"></a>

## FRigVMFunctionArgumentLayout::InitiallyCollapsed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 133 · function

```
bool FRigVMFunctionArgumentLayout::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 133–133

```
133 Возвращает true
```

<a id="sym-742482"></a>

## FRigVMFunctionArgumentLayout::ShouldPinBeReadOnly

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 140 · prototype

```
UE_API bool FRigVMFunctionArgumentLayout::ShouldPinBeReadOnly(bool bIsEditingPinType=false) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740306)

Комментарий исходника

```
Determines if this pin should not be editable
```

<a id="sym-742483"></a>

## FRigVMFunctionArgumentLayout::IsPinEditingReadOnly

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 143 · prototype

```
UE_API bool FRigVMFunctionArgumentLayout::IsPinEditingReadOnly(bool bIsEditingPinType=false) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740307)

Комментарий исходника

```
Determines if editing the pins on the node should be read only
```

<a id="sym-742484"></a>

## FRigVMFunctionArgumentLayout::OnRemoveClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 146 · prototype

```
UE_API void FRigVMFunctionArgumentLayout::OnRemoveClicked()
```

[Разбор связанной реализации](symbols-0741.md#sym-740304)

Комментарий исходника

```
Callbacks for all the functionality for modifying arguments
```

<a id="sym-742485"></a>

## FRigVMFunctionArgumentLayout::OnGetArgumentIndex

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 148 · prototype

```
UE_API int32 FRigVMFunctionArgumentLayout::OnGetArgumentIndex() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740305)

<a id="sym-742486"></a>

## FRigVMFunctionArgumentLayout::OnGetArgNameText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 149 · prototype

```
UE_API FText FRigVMFunctionArgumentLayout::OnGetArgNameText() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740308)

<a id="sym-742487"></a>

## FRigVMFunctionArgumentLayout::OnGetArgToolTipText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 150 · prototype

```
UE_API FText FRigVMFunctionArgumentLayout::OnGetArgToolTipText() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740309)

<a id="sym-742488"></a>

## FRigVMFunctionArgumentLayout::OnArgNameTextCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 151 · prototype

```
UE_API void FRigVMFunctionArgumentLayout::OnArgNameTextCommitted(const FText & NewText,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0741.md#sym-740310)

<a id="sym-742489"></a>

## FRigVMFunctionArgumentLayout::OnGetPinInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 153 · prototype

```
UE_API FEdGraphPinType FRigVMFunctionArgumentLayout::OnGetPinInfo() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740311)

<a id="sym-742490"></a>

## FRigVMFunctionArgumentLayout::PinInfoChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 154 · prototype

```
UE_API void FRigVMFunctionArgumentLayout::PinInfoChanged(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740312)

<a id="sym-742491"></a>

## FRigVMFunctionArgumentLayout::OnPrePinInfoChange

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 155 · prototype

```
UE_API void FRigVMFunctionArgumentLayout::OnPrePinInfoChange(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740313)

<a id="sym-742492"></a>

## FRigVMFunctionArgumentLayout::GetContainerTypes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 157 · prototype

```
UE_API const TArray<TSharedPtr<TContainerType>> FRigVMFunctionArgumentLayout::GetContainerTypes() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 773](symbols-0741.md#sym-740317)

<a id="sym-742493"></a>

## FRigVMFunctionArgumentLayout::CanChangeContainerType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 158 · prototype

```
UE_API bool FRigVMFunctionArgumentLayout::CanChangeContainerType() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740315)

<a id="sym-742494"></a>

## FRigVMFunctionArgumentLayout::GetContainerTypeMenuContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 159 · prototype

```
UE_API TSharedRef<SWidget> FRigVMFunctionArgumentLayout::GetContainerTypeMenuContent()
```

[Разбор связанной реализации](symbols-0741.md#sym-740316)

<a id="sym-742495"></a>

## FRigVMFunctionArgumentLayout::GetContainerTypeIconImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 160 · prototype

```
UE_API const FSlateBrush * FRigVMFunctionArgumentLayout::GetContainerTypeIconImage() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740317)

<a id="sym-742496"></a>

## FRigVMFunctionArgumentLayout::GetContainerTypeIconColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 161 · prototype

```
UE_API FSlateColor FRigVMFunctionArgumentLayout::GetContainerTypeIconColor() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740318)

<a id="sym-742497"></a>

## FRigVMFunctionArgumentLayout::OnContainerTypeSelectionChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 162 · prototype

```
UE_API void FRigVMFunctionArgumentLayout::OnContainerTypeSelectionChanged(TSharedPtr<TContainerType> InContainerType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740319)

<a id="sym-742498"></a>

## FRigVMFunctionArgumentDefaultNode::FRigVMFunctionArgumentDefaultNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 194 · prototype

```
UE_API FRigVMFunctionArgumentDefaultNode::FRigVMFunctionArgumentDefaultNode(const TWeakObjectPtr<URigVMGraph> & InGraph,const TWeakInterfacePtr<IRigVMClientHost> & InClientHost)
```

[Разбор связанной реализации](symbols-0741.md#sym-740320)

<a id="sym-742499"></a>

## FRigVMFunctionArgumentDefaultNode::~FRigVMFunctionArgumentDefaultNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 198 · prototype

```
UE_API FRigVMFunctionArgumentDefaultNode::~FRigVMFunctionArgumentDefaultNode()
```

[Разбор связанной реализации](symbols-0741.md#sym-740321)

<a id="sym-742500"></a>

## FRigVMFunctionArgumentDefaultNode::SetOnRebuildChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 202 · function

```
void FRigVMFunctionArgumentDefaultNode::SetOnRebuildChildren(FSimpleDelegate InOnRegenerateChildren)
```

Выполняет присваивание OnRebuildChildren из InOnRegenerateChildren. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 202–202

```
202 Записывает в OnRebuildChildren значение InOnRegenerateChildren
```

<a id="sym-742501"></a>

## FRigVMFunctionArgumentDefaultNode::GenerateHeaderRowContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 203 · function

```
void FRigVMFunctionArgumentDefaultNode::GenerateHeaderRowContent(FDetailWidgetRow & NodeRow)
```

AST · строки 203–203

```
203 Пустое тело функции.
```

<a id="sym-742502"></a>

## FRigVMFunctionArgumentDefaultNode::GenerateChildContent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 204 · prototype

```
UE_API void FRigVMFunctionArgumentDefaultNode::GenerateChildContent(IDetailChildrenBuilder & ChildrenBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740322)

<a id="sym-742503"></a>

## FRigVMFunctionArgumentDefaultNode::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 205 · function

```
void FRigVMFunctionArgumentDefaultNode::Tick(float DeltaTime)
```

AST · строки 205–205

```
205 Пустое тело функции.
```

<a id="sym-742504"></a>

## FRigVMFunctionArgumentDefaultNode::RequiresTick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 206 · function

```
bool FRigVMFunctionArgumentDefaultNode::RequiresTick() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 206–206

```
206 Возвращает false
```

<a id="sym-742505"></a>

## FRigVMFunctionArgumentDefaultNode::GetName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 207 · function

```
FName FRigVMFunctionArgumentDefaultNode::GetName() const
```

AST · строки 207–207

```
207 Возвращает NAME_None
```

<a id="sym-742506"></a>

## FRigVMFunctionArgumentDefaultNode::InitiallyCollapsed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 208 · function

```
bool FRigVMFunctionArgumentDefaultNode::InitiallyCollapsed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 208–208

```
208 Возвращает false
```

<a id="sym-742507"></a>

## FRigVMFunctionArgumentDefaultNode::OnGraphChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 212 · prototype

```
UE_API void FRigVMFunctionArgumentDefaultNode::OnGraphChanged(const FEdGraphEditAction & InAction)
```

[Разбор связанной реализации](symbols-0741.md#sym-740323)

<a id="sym-742508"></a>

## FRigVMFunctionArgumentDefaultNode::HandleModifiedEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 213 · prototype

```
UE_API void FRigVMFunctionArgumentDefaultNode::HandleModifiedEvent(ERigVMGraphNotifType InNotifType,URigVMGraph * InGraph,UObject * InSubject,bool bFromTargetToSource)
```

[Разбор связанной реализации](symbols-0741.md#sym-740324)

<a id="sym-742509"></a>

## FRigVMGraphDetailCustomization::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 230 · prototype

```
UE_API TSharedRef<IDetailCustomization> FRigVMGraphDetailCustomization::MakeInstance(TSharedPtr<IRigVMEditor> InBlueprintEditor,const UClass * InExpectedBlueprintClass)
```

[Разбор связанной реализации](symbols-0741.md#sym-740325)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-742510"></a>

## FRigVMGraphDetailCustomization::FRigVMGraphDetailCustomization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 231 · prototype

```
UE_API FRigVMGraphDetailCustomization::FRigVMGraphDetailCustomization(TSharedPtr<IRigVMEditor> RigVMigEditor,FRigVMEditorAssetInterfacePtr RigVMBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740328)

<a id="sym-742511"></a>

## FRigVMGraphDetailCustomization::MakeLegacyInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 233 · prototype

```
UE_API TSharedPtr<IDetailCustomization> FRigVMGraphDetailCustomization::MakeLegacyInstance(TSharedPtr<IBlueprintEditor> InBlueprintEditor,const UClass * InExpectedBlueprintClass)
```

[Разбор связанной реализации](symbols-0741.md#sym-740326)

<a id="sym-742512"></a>

## FRigVMGraphDetailCustomization::FRigVMGraphDetailCustomization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 234 · prototype

```
UE_API FRigVMGraphDetailCustomization::FRigVMGraphDetailCustomization(TSharedPtr<IBlueprintEditor> RigVMigEditor,FRigVMEditorAssetInterfacePtr RigVMBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740327)

<a id="sym-742513"></a>

## FRigVMGraphDetailCustomization::CustomizeDetails

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 239 · prototype

```
UE_API void FRigVMGraphDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0741.md#sym-740329)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-742514"></a>

## FRigVMGraphDetailCustomizationImpl::CustomizeDetails

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 257 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::CustomizeDetails(IDetailLayoutBuilder & DetailLayout,URigVMGraph * Model,URigVMController * Controller,IRigVMClientHost * InRigVMClientHost,TWeakPtr<IRigVMEditor> InEditor)
```

[Разбор связанной реализации](symbols-0741.md#sym-740330)

<a id="sym-742515"></a>

## FRigVMGraphDetailCustomizationImpl::IsAddNewInputOutputEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 265 · prototype

```
UE_API bool FRigVMGraphDetailCustomizationImpl::IsAddNewInputOutputEnabled() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740334)

<a id="sym-742516"></a>

## FRigVMGraphDetailCustomizationImpl::GetAddNewInputOutputVisibility

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 266 · prototype

```
UE_API EVisibility FRigVMGraphDetailCustomizationImpl::GetAddNewInputOutputVisibility() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740335)

<a id="sym-742517"></a>

## FRigVMGraphDetailCustomizationImpl::OnAddNewInputClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 267 · prototype

```
UE_API FReply FRigVMGraphDetailCustomizationImpl::OnAddNewInputClicked()
```

[Разбор связанной реализации](symbols-0741.md#sym-740336)

<a id="sym-742518"></a>

## FRigVMGraphDetailCustomizationImpl::OnAddNewOutputClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 268 · prototype

```
UE_API FReply FRigVMGraphDetailCustomizationImpl::OnAddNewOutputClicked()
```

[Разбор связанной реализации](symbols-0741.md#sym-740337)

<a id="sym-742519"></a>

## FRigVMGraphDetailCustomizationImpl::GetNodeCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 269 · prototype

```
UE_API FText FRigVMGraphDetailCustomizationImpl::GetNodeCategory() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740338)

<a id="sym-742520"></a>

## FRigVMGraphDetailCustomizationImpl::SetNodeCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 270 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::SetNodeCategory(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740339)

<a id="sym-742521"></a>

## FRigVMGraphDetailCustomizationImpl::GetNodeKeywords

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 271 · prototype

```
UE_API FText FRigVMGraphDetailCustomizationImpl::GetNodeKeywords() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740340)

<a id="sym-742522"></a>

## FRigVMGraphDetailCustomizationImpl::SetNodeKeywords

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 272 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::SetNodeKeywords(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740341)

<a id="sym-742523"></a>

## FRigVMGraphDetailCustomizationImpl::GetNodeDescription

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 273 · prototype

```
UE_API FText FRigVMGraphDetailCustomizationImpl::GetNodeDescription() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740342)

<a id="sym-742524"></a>

## FRigVMGraphDetailCustomizationImpl::SetNodeDescription

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 274 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::SetNodeDescription(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740343)

<a id="sym-742525"></a>

## FRigVMGraphDetailCustomizationImpl::GetNodeColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 275 · prototype

```
UE_API FLinearColor FRigVMGraphDetailCustomizationImpl::GetNodeColor() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740344)

<a id="sym-742526"></a>

## FRigVMGraphDetailCustomizationImpl::SetNodeColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 276 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::SetNodeColor(FLinearColor InColor,bool bSetupUndoRedo)
```

[Разбор связанной реализации](symbols-0741.md#sym-740345)

<a id="sym-742527"></a>

## FRigVMGraphDetailCustomizationImpl::OnNodeColorBegin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 277 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::OnNodeColorBegin()
```

[Разбор связанной реализации](symbols-0741.md#sym-740346)

<a id="sym-742528"></a>

## FRigVMGraphDetailCustomizationImpl::OnNodeColorEnd

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 278 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::OnNodeColorEnd()
```

[Разбор связанной реализации](symbols-0741.md#sym-740347)

<a id="sym-742529"></a>

## FRigVMGraphDetailCustomizationImpl::OnNodeColorCancelled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 279 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::OnNodeColorCancelled(FLinearColor OriginalColor)
```

[Разбор связанной реализации](symbols-0741.md#sym-740348)

<a id="sym-742530"></a>

## FRigVMGraphDetailCustomizationImpl::OnNodeColorClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 280 · prototype

```
UE_API FReply FRigVMGraphDetailCustomizationImpl::OnNodeColorClicked()
```

[Разбор связанной реализации](symbols-0741.md#sym-740349)

<a id="sym-742531"></a>

## FRigVMGraphDetailCustomizationImpl::GetCurrentAccessSpecifierName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 281 · prototype

```
UE_API FText FRigVMGraphDetailCustomizationImpl::GetCurrentAccessSpecifierName() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740350)

<a id="sym-742532"></a>

## FRigVMGraphDetailCustomizationImpl::OnAccessSpecifierSelected

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 282 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::OnAccessSpecifierSelected(TSharedPtr<FRigVMStringWithTag> SpecifierName,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0741.md#sym-740351)

<a id="sym-742533"></a>

## FRigVMGraphDetailCustomizationImpl::HandleGenerateRowAccessSpecifier

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 283 · prototype

```
UE_API TSharedRef<ITableRow> FRigVMGraphDetailCustomizationImpl::HandleGenerateRowAccessSpecifier(TSharedPtr<FRigVMStringWithTag> SpecifierName,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0741.md#sym-740352)

<a id="sym-742534"></a>

## FRigVMGraphDetailCustomizationImpl::GetFunctionPureCheckState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 284 · prototype

```
UE_API ECheckBoxState FRigVMGraphDetailCustomizationImpl::GetFunctionPureCheckState() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740353)

<a id="sym-742535"></a>

## FRigVMGraphDetailCustomizationImpl::OnFunctionPureCheckStateChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 285 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::OnFunctionPureCheckStateChanged(ECheckBoxState NewState)
```

[Разбор связанной реализации](symbols-0741.md#sym-740354)

<a id="sym-742536"></a>

## FRigVMGraphDetailCustomizationImpl::IsValidFunction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 286 · prototype

```
UE_API bool FRigVMGraphDetailCustomizationImpl::IsValidFunction() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740355)

<a id="sym-742537"></a>

## FRigVMGraphDetailCustomizationImpl::GetVariant

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 287 · prototype

```
UE_API FRigVMVariant FRigVMGraphDetailCustomizationImpl::GetVariant() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740356)

<a id="sym-742538"></a>

## FRigVMGraphDetailCustomizationImpl::GetSubjectVariantRef

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 288 · prototype

```
UE_API FRigVMVariantRef FRigVMGraphDetailCustomizationImpl::GetSubjectVariantRef() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740357)

<a id="sym-742539"></a>

## FRigVMGraphDetailCustomizationImpl::GetVariantRefs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 289 · prototype

```
UE_API TArray<FRigVMVariantRef> FRigVMGraphDetailCustomizationImpl::GetVariantRefs() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740358)

<a id="sym-742540"></a>

## FRigVMGraphDetailCustomizationImpl::OnVariantChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 293 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::OnVariantChanged(const FRigVMVariant & InVariant)
```

[Разбор связанной реализации](symbols-0741.md#sym-740359)

<a id="sym-742541"></a>

## FRigVMGraphDetailCustomizationImpl::OnBrowseVariantRef

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 294 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::OnBrowseVariantRef(const FRigVMVariantRef & InVariantRef)
```

[Разбор связанной реализации](symbols-0741.md#sym-740360)

<a id="sym-742542"></a>

## FRigVMGraphDetailCustomizationImpl::OnGetAssignedTags

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 295 · prototype

```
UE_API TArray<FRigVMTag> FRigVMGraphDetailCustomizationImpl::OnGetAssignedTags() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740361)

<a id="sym-742543"></a>

## FRigVMGraphDetailCustomizationImpl::OnAddAssignedTag

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 296 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::OnAddAssignedTag(const FName & InTagName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740362)

<a id="sym-742544"></a>

## FRigVMGraphDetailCustomizationImpl::OnRemoveAssignedTag

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 297 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::OnRemoveAssignedTag(const FName & InTagName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740363)

<a id="sym-742545"></a>

## FRigVMGraphDetailCustomizationImpl::GetLibraryNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 299 · prototype

```
UE_API URigVMLibraryNode * FRigVMGraphDetailCustomizationImpl::GetLibraryNode() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740364)

<a id="sym-742546"></a>

## FRigVMGraphDetailCustomizationImpl::GetNodeForLayout

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 300 · prototype

```
UE_API URigVMNode * FRigVMGraphDetailCustomizationImpl::GetNodeForLayout() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740365)

<a id="sym-742547"></a>

## FRigVMGraphDetailCustomizationImpl::GetNodeLayout

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 301 · prototype

```
UE_API const FRigVMNodeLayout * FRigVMGraphDetailCustomizationImpl::GetNodeLayout() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740366)

<a id="sym-742548"></a>

## FRigVMGraphDetailCustomizationImpl::GetUncategorizedPins

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 302 · prototype

```
UE_API TArray<FString> FRigVMGraphDetailCustomizationImpl::GetUncategorizedPins() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740367)

<a id="sym-742549"></a>

## FRigVMGraphDetailCustomizationImpl::GetPinCategories

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 303 · prototype

```
UE_API TArray<FRigVMPinCategory> FRigVMGraphDetailCustomizationImpl::GetPinCategories() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740368)

<a id="sym-742550"></a>

## FRigVMGraphDetailCustomizationImpl::GetPinCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 304 · prototype

```
UE_API FString FRigVMGraphDetailCustomizationImpl::GetPinCategory(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740369)

<a id="sym-742551"></a>

## FRigVMGraphDetailCustomizationImpl::GetPinIndexInCategory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 305 · prototype

```
UE_API int32 FRigVMGraphDetailCustomizationImpl::GetPinIndexInCategory(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740370)

<a id="sym-742552"></a>

## FRigVMGraphDetailCustomizationImpl::GetPinLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 306 · prototype

```
UE_API FString FRigVMGraphDetailCustomizationImpl::GetPinLabel(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740371)

<a id="sym-742553"></a>

## FRigVMGraphDetailCustomizationImpl::GetPinColor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 307 · prototype

```
UE_API FLinearColor FRigVMGraphDetailCustomizationImpl::GetPinColor(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740372)

<a id="sym-742554"></a>

## FRigVMGraphDetailCustomizationImpl::GetPinIcon

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 308 · prototype

```
UE_API const FSlateBrush * FRigVMGraphDetailCustomizationImpl::GetPinIcon(FString InPinPath) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740373)

<a id="sym-742555"></a>

## FRigVMGraphDetailCustomizationImpl::HandleCategoryAdded

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 309 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::HandleCategoryAdded(FString InCategory)
```

[Разбор связанной реализации](symbols-0741.md#sym-740374)

<a id="sym-742556"></a>

## FRigVMGraphDetailCustomizationImpl::HandleCategoryRemoved

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 310 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::HandleCategoryRemoved(FString InCategory)
```

[Разбор связанной реализации](symbols-0741.md#sym-740375)

<a id="sym-742557"></a>

## FRigVMGraphDetailCustomizationImpl::HandleCategoryRenamed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 311 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::HandleCategoryRenamed(FString InOldCategory,FString InNewCategory)
```

[Разбор связанной реализации](symbols-0741.md#sym-740376)

<a id="sym-742558"></a>

## FRigVMGraphDetailCustomizationImpl::HandlePinCategoryChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 312 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::HandlePinCategoryChanged(FString InPinPath,FString InCategory)
```

[Разбор связанной реализации](symbols-0741.md#sym-740377)

<a id="sym-742559"></a>

## FRigVMGraphDetailCustomizationImpl::HandlePinLabelChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 313 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::HandlePinLabelChanged(FString InPinPath,FString InNewLabel)
```

[Разбор связанной реализации](symbols-0741.md#sym-740378)

<a id="sym-742560"></a>

## FRigVMGraphDetailCustomizationImpl::HandlePinIndexInCategoryChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 314 · prototype

```
UE_API void FRigVMGraphDetailCustomizationImpl::HandlePinIndexInCategoryChanged(FString InPinPath,int32 InIndexInCategory)
```

[Разбор связанной реализации](symbols-0741.md#sym-740379)

<a id="sym-742561"></a>

## FRigVMGraphDetailCustomizationImpl::ValidateName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 315 · prototype

```
UE_API bool FRigVMGraphDetailCustomizationImpl::ValidateName(FString InNewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0741.md#sym-740380)

<a id="sym-742562"></a>

## FRigVMGraphDetailCustomizationImpl::HandleValidateCategoryName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 316 · prototype

```
UE_API bool FRigVMGraphDetailCustomizationImpl::HandleValidateCategoryName(FString InCategoryPath,FString InNewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0741.md#sym-740381)

<a id="sym-742563"></a>

## FRigVMGraphDetailCustomizationImpl::HandleValidatePinDisplayName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 317 · prototype

```
UE_API bool FRigVMGraphDetailCustomizationImpl::HandleValidatePinDisplayName(FString InPinPath,FString InNewName,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0741.md#sym-740383)

<a id="sym-742564"></a>

## FRigVMGraphDetailCustomizationImpl::GetNodeLayoutHash

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 319 · prototype

```
UE_API uint32 FRigVMGraphDetailCustomizationImpl::GetNodeLayoutHash() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740386)

<a id="sym-742565"></a>

## FRigVMWrappedNodeDetailCustomization::FRigVMWrappedNodeDetailCustomization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 348 · prototype

```
UE_API FRigVMWrappedNodeDetailCustomization::FRigVMWrappedNodeDetailCustomization()
```

[Разбор связанной реализации](symbols-0741.md#sym-740387)

<a id="sym-742566"></a>

## FRigVMWrappedNodeDetailCustomization::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 351 · prototype

```
UE_API TSharedRef<IDetailCustomization> FRigVMWrappedNodeDetailCustomization::MakeInstance()
```

[Разбор связанной реализации](symbols-0741.md#sym-740388)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-742567"></a>

## FRigVMWrappedNodeDetailCustomization::CustomizeDetails

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 354 · prototype

```
UE_API void FRigVMWrappedNodeDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0741.md#sym-740389)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-742568"></a>

## FRigVMWrappedNodeDetailCustomization::MakeNameListItemWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 356 · prototype

```
UE_API TSharedRef<SWidget> FRigVMWrappedNodeDetailCustomization::MakeNameListItemWidget(TSharedPtr<FRigVMStringWithTag> InItem)
```

[Разбор связанной реализации](symbols-0741.md#sym-740395)

<a id="sym-742569"></a>

## FRigVMWrappedNodeDetailCustomization::GetNameListText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 357 · prototype

```
UE_API FText FRigVMWrappedNodeDetailCustomization::GetNameListText(const FNameProperty * InProperty) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740396)

<a id="sym-742570"></a>

## FRigVMWrappedNodeDetailCustomization::GetCurrentlySelectedItem

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 358 · prototype

```
UE_API TSharedPtr<FRigVMStringWithTag> FRigVMWrappedNodeDetailCustomization::GetCurrentlySelectedItem(const FNameProperty * InProperty,const TArray<TSharedPtr<FRigVMStringWithTag>> * InNameList) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740397)

<a id="sym-742571"></a>

## FRigVMWrappedNodeDetailCustomization::SetNameListText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 359 · prototype

```
UE_API void FRigVMWrappedNodeDetailCustomization::SetNameListText(const FText & NewTypeInValue,ETextCommit::Type,const FNameProperty * InProperty,TSharedRef<IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-0741.md#sym-740398)

<a id="sym-742572"></a>

## FRigVMWrappedNodeDetailCustomization::OnNameListChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 360 · prototype

```
UE_API void FRigVMWrappedNodeDetailCustomization::OnNameListChanged(TSharedPtr<FRigVMStringWithTag> NewSelection,ESelectInfo::Type SelectInfo,const FNameProperty * InProperty,TSharedRef<IPropertyUtilities> PropertyUtilities)
```

[Разбор связанной реализации](symbols-0741.md#sym-740399)

<a id="sym-742573"></a>

## FRigVMWrappedNodeDetailCustomization::OnNameListComboBox

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 361 · prototype

```
UE_API void FRigVMWrappedNodeDetailCustomization::OnNameListComboBox(const FNameProperty * InProperty,const TArray<TSharedPtr<FRigVMStringWithTag>> * InNameList)
```

[Разбор связанной реализации](symbols-0741.md#sym-740400)

<a id="sym-742574"></a>

## FRigVMWrappedNodeDetailCustomization::CustomizeLiveValues

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 362 · prototype

```
UE_API void FRigVMWrappedNodeDetailCustomization::CustomizeLiveValues(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0741.md#sym-740401)

<a id="sym-742575"></a>

## FRigVMGraphEnumDetailCustomization::FRigVMGraphEnumDetailCustomization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 375 · prototype

```
UE_API FRigVMGraphEnumDetailCustomization::FRigVMGraphEnumDetailCustomization()
```

[Разбор связанной реализации](symbols-0741.md#sym-740402)

<a id="sym-742576"></a>

## FRigVMGraphEnumDetailCustomization::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 377 · function

```
TSharedRef<IPropertyTypeCustomization> FRigVMGraphEnumDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FRigVMGraphEnumDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 377–380

```
379 Возвращает MakeShareable(new FRigVMGraphEnumDetailCustomization)
```

<a id="sym-742577"></a>

## FRigVMGraphEnumDetailCustomization::CustomizeHeader

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 383 · prototype

```
UE_API void FRigVMGraphEnumDetailCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0741.md#sym-740403)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-742578"></a>

## FRigVMGraphEnumDetailCustomization::CustomizeChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 384 · prototype

```
UE_API void FRigVMGraphEnumDetailCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0741.md#sym-740405)

<a id="sym-742579"></a>

## FRigVMGraphEnumDetailCustomization::GetMemoryBeingCustomized

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 388 · function

```
TArray<uint8 * > FRigVMGraphEnumDetailCustomization::GetMemoryBeingCustomized()
```

AST · строки 388–410

```
390 Объявляет — TArray<uint8*> MemoryPtr;
391 Вызывает MemoryPtr.Reserve(ObjectsBeingCustomized.Num() + StructsBeingCustomized.Num())
393 Перебор — for(const TWeakObjectPtr<UObject>& Object : ObjectsBeingCustomized)
395   Если (Object.IsValid())
397     Вызывает MemoryPtr.Add((uint8*)Object.Get())
401 Перебор — for(const TSharedPtr<FStructOnScope>& StructPtr: StructsBeingCustomized)
403   Если (StructPtr.IsValid())
405     Вызывает MemoryPtr.Add(StructPtr->GetStructMemory())
409 Возвращает MemoryPtr
```

<a id="sym-742580"></a>

## FRigVMGraphEnumDetailCustomization::GetPropertyChain

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 412 · function

```
bool FRigVMGraphEnumDetailCustomization::GetPropertyChain(TSharedRef<class IPropertyHandle> InPropertyHandle,FEditPropertyChain & OutPropertyChain,TArray<int32> & OutPropertyArrayIndices,bool & bOutEnabled)
```

AST · строки 412–444

```
414 Если (!InPropertyHandle->IsValidHandle())
416   Возвращает false
419 Вызывает OutPropertyChain.Empty()
420 Вызывает OutPropertyArrayIndices.Reset()
421 Записывает в bOutEnabled значение false
423 Объявляет — const bool bHasObject = !ObjectsBeingCustomized.IsEmpty() && ObjectsBeingCustomized[0].Get();
424 Объявляет — const bool bHasStruct = !StructsBeingCustomized.IsEmpty() && StructsBeingCustomized[0].Get();
426 Если (bHasStruct || bHasObject)
428   Объявляет — TSharedPtr<class IPropertyHandle> ChainHandle = InPropertyHandle;
429   Цикл с условием — while (ChainHandle.IsValid() && ChainHandle->GetProperty() != nullptr)
431     Вызывает OutPropertyChain.AddHead(ChainHandle->GetProperty())
432     Вызывает OutPropertyArrayIndices.Insert(ChainHandle->GetIndexInArray(), 0)
433     Записывает в ChainHandle значение ChainHandle->GetParentHandle()
436   Если (OutPropertyChain.GetHead() != nullptr)
438     Вызывает OutPropertyChain.SetActiveMemberPropertyNode(OutPropertyChain.GetTail()->GetValue())
439     Записывает в bOutEnabled значение !OutPropertyChain.GetHead()->GetValue()->HasAnyPropertyFlags(CPF_EditConst)
440     Возвращает true
443 Возвращает false
```

<a id="sym-742581"></a>

## FRigVMGraphEnumDetailCustomization::ContainerMemoryBlockToEnumPtr

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 447 · function

```
UEnum ** FRigVMGraphEnumDetailCustomization::ContainerMemoryBlockToEnumPtr(uint8 * InMemoryBlock,FEditPropertyChain & InPropertyChain,TArray<int32> & InPropertyArrayIndices)
```

AST · строки 447–489

```
449 Если (InPropertyChain.GetHead() == nullptr)
451   Возвращает nullptr
454 Объявляет — FEditPropertyChain::TDoubleLinkedListNode* PropertyNode = InPropertyChain.GetHead();
455 Объявляет — uint8* MemoryPtr = InMemoryBlock;
456 Объявляет — int32 ChainIndex = 0;
457 Тело цикла — do
459   Объявляет — const FProperty* Property = PropertyNode->GetValue();
460   Записывает в MemoryPtr значение Property->ContainerPtrToValuePtr<uint8>(MemoryPtr)
462   Записывает в PropertyNode значение PropertyNode->GetNextNode()
463   Операция — ChainIndex++
465   Если (InPropertyArrayIndices.IsValidIndex(ChainIndex))
467     Объявляет — const int32 ArrayIndex = InPropertyArrayIndices[ChainIndex];
468     Если (ArrayIndex != INDEX_NONE)
470       Объявляет — const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property->GetOwnerProperty());
471       Вызывает check(ArrayProperty)
473       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, MemoryPtr);
474       Если (!ArrayHelper.IsValidIndex(ArrayIndex))
476         Возвращает nullptr
478       Записывает в MemoryPtr значение ArrayHelper.GetRawPtr(ArrayIndex)
481       Записывает в PropertyNode значение PropertyNode->GetNextNode()
482       Операция — ChainIndex++
457 Условие продолжения — (PropertyNode)
488 Возвращает (UEnum**)MemoryPtr
```

<a id="sym-742582"></a>

## FRigVMGraphEnumDetailCustomization::HandleControlEnumChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 491 · prototype

```
UE_API void FRigVMGraphEnumDetailCustomization::HandleControlEnumChanged(TSharedPtr<FString> InEnumPath,ESelectInfo::Type InSelectType,TSharedRef<IPropertyHandle> InPropertyHandle)
```

[Разбор связанной реализации](symbols-0741.md#sym-740406)

<a id="sym-742583"></a>

## FRigVMGraphMathTypeDetailCustomization::FRigVMGraphMathTypeDetailCustomization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 504 · prototype

```
UE_API FRigVMGraphMathTypeDetailCustomization::FRigVMGraphMathTypeDetailCustomization()
```

[Разбор связанной реализации](symbols-0741.md#sym-740436)

<a id="sym-742584"></a>

## FRigVMGraphMathTypeDetailCustomization::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 506 · function

```
TSharedRef<IPropertyTypeCustomization> FRigVMGraphMathTypeDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FRigVMGraphMathTypeDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 506–509

```
508 Возвращает MakeShareable(new FRigVMGraphMathTypeDetailCustomization)
```

<a id="sym-742585"></a>

## FRigVMGraphMathTypeDetailCustomization::CustomizeHeader

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 512 · prototype

```
UE_API void FRigVMGraphMathTypeDetailCustomization::CustomizeHeader(TSharedRef<class IPropertyHandle> InPropertyHandle,class FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0741.md#sym-740437)

Комментарий исходника

```
IPropertyTypeCustomization interface
```

<a id="sym-742586"></a>

## FRigVMGraphMathTypeDetailCustomization::CustomizeChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 513 · prototype

```
UE_API void FRigVMGraphMathTypeDetailCustomization::CustomizeChildren(TSharedRef<class IPropertyHandle> InPropertyHandle,class IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0741.md#sym-740438)

<a id="sym-742587"></a>

## FRigVMGraphMathTypeDetailCustomization::GetPropertyChain

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 517 · function

```
bool FRigVMGraphMathTypeDetailCustomization::GetPropertyChain(TSharedRef<class IPropertyHandle> InPropertyHandle,FEditPropertyChain & OutPropertyChain,TArray<int32> & OutPropertyArrayIndices,bool & bOutEnabled)
```

AST · строки 517–546

```
519 Если (!InPropertyHandle->IsValidHandle())
521   Возвращает false
524 Вызывает OutPropertyChain.Empty()
525 Вызывает OutPropertyArrayIndices.Reset()
526 Записывает в bOutEnabled значение false
528 Если (InPropertyHandle->GetNumPerObjectValues() > 0)
530   Объявляет — TSharedPtr<class IPropertyHandle> ChainHandle = InPropertyHandle;
531   Цикл с условием — while (ChainHandle.IsValid() && ChainHandle->GetProperty() != nullptr)
533     Вызывает OutPropertyChain.AddHead(ChainHandle->GetProperty())
534     Вызывает OutPropertyArrayIndices.Insert(ChainHandle->GetIndexInArray(), 0)
535     Записывает в ChainHandle значение ChainHandle->GetParentHandle()
538   Если (OutPropertyChain.GetHead() != nullptr)
540     Вызывает OutPropertyChain.SetActiveMemberPropertyNode(OutPropertyChain.GetTail()->GetValue())
541     Записывает в bOutEnabled значение !OutPropertyChain.GetHead()->GetValue()->HasAnyPropertyFlags(CPF_EditConst)
542     Возвращает true
545 Возвращает false
```

<a id="sym-742588"></a>

## FRigVMGraphMathTypeDetailCustomization::ContainerMemoryBlockToValueRef

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 550 · function

```
ValueType & FRigVMGraphMathTypeDetailCustomization::ContainerMemoryBlockToValueRef(uint8 * InMemoryBlock,ValueType & InDefault,FEditPropertyChain & InPropertyChain,TArray<int32> & InPropertyArrayIndices)
```

Границы Ctags · строки 550–592

```
552 Если (InPropertyChain.GetHead() == nullptr)
554   Возвращает InDefault
557 Объявляет — FEditPropertyChain::TDoubleLinkedListNode* PropertyNode = InPropertyChain.GetHead();
558 Объявляет — uint8* MemoryPtr = InMemoryBlock;
559 Объявляет — int32 ChainIndex = 0;
560 Тело цикла — do
562   Объявляет — const FProperty* Property = PropertyNode->GetValue();
563   Записывает в MemoryPtr значение Property->ContainerPtrToValuePtr<uint8>(MemoryPtr)
565   Записывает в PropertyNode значение PropertyNode->GetNextNode()
566   Операция — ChainIndex++
568   Если (InPropertyArrayIndices.IsValidIndex(ChainIndex))
570     Объявляет — const int32 ArrayIndex = InPropertyArrayIndices[ChainIndex];
571     Если (ArrayIndex != INDEX_NONE)
573       Объявляет — const FArrayProperty* ArrayProperty = CastField<FArrayProperty>(Property->GetOwnerProperty());
574       Вызывает check(ArrayProperty)
576       Объявляет — FScriptArrayHelper ArrayHelper(ArrayProperty, MemoryPtr);
577       Если (!ArrayHelper.IsValidIndex(ArrayIndex))
579         Возвращает InDefault
581       Записывает в MemoryPtr значение ArrayHelper.GetRawPtr(ArrayIndex)
584       Записывает в PropertyNode значение PropertyNode->GetNextNode()
585       Операция — ChainIndex++
560 Условие продолжения — (PropertyNode)
591 Возвращает *(ValueType*)MemoryPtr
```

<a id="sym-742589"></a>

## FRigVMGraphMathTypeDetailCustomization::IsQuaternionBasedRotation

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 596 · function

```
bool FRigVMGraphMathTypeDetailCustomization::IsQuaternionBasedRotation()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 596–596

```
596 Возвращает true
```

<a id="sym-742590"></a>

## FRigVMGraphMathTypeDetailCustomization::GetVectorComponent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 600 · function

```
TOptional<NumericType> FRigVMGraphMathTypeDetailCustomization::GetVectorComponent(TSharedRef<class IPropertyHandle> InPropertyHandle,int32 InComponent)
```

AST · строки 600–624

```
602 Объявляет — TOptional<NumericType> Result;
603 Объявляет — FEditPropertyChain PropertyChain;
604 Объявляет — TArray<int32> PropertyArrayIndices;
605 Объявляет — bool bEnabled;
606 Если (!GetPropertyChain(InPropertyHandle, PropertyChain, PropertyArrayIndices, bEnabled))
608   Возвращает Result
611 Если (TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(InComponent))
613   Если (ChildHandle->IsValidHandle())
615     Объявляет — NumericType Value;
616     Если (ChildHandle->GetValue(Value) == FPropertyAccess::Success)
618       Записывает в Result значение Value
623 Возвращает Result
```

<a id="sym-742591"></a>

## FRigVMGraphMathTypeDetailCustomization::OnVectorComponentChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 628 · function

```
void FRigVMGraphMathTypeDetailCustomization::OnVectorComponentChanged(TSharedRef<class IPropertyHandle> InPropertyHandle,int32 InComponent,NumericType InValue,bool bIsCommit,ETextCommit::Type InCommitType=ETextCommit::Default)
```

AST · строки 628–652

```
630 Объявляет — URigVMController* Controller = nullptr;
631 Если (TStrongObjectPtr<UObject> Blueprint = BlueprintBeingCustomized.GetWeakObjectPtr().Pin(); GraphBeingCustomized.IsValid())
633   Записывает в Controller значение BlueprintBeingCustomized->GetController(GraphBeingCustomized.Get())
634   Если (bIsCommit)
636     Вызывает Controller->OpenUndoBracket(FString::Printf(TEXT("Set %s"), *InPropertyHandle->GetProperty()->GetName()))
640 Если (TSharedPtr<IPropertyHandle> ChildHandle = InPropertyHandle->GetChildHandle(InComponent))
642   Если (ChildHandle->IsValidHandle())
644     Вызывает ChildHandle->SetValue(InValue)
648 Если (Controller && bIsCommit)
650   Вызывает Controller->CloseUndoBracket()
```

<a id="sym-742592"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 656 · function

```
void FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs(TSharedRef<class IPropertyHandle> InPropertyHandle,void * ArgumentsPtr)
```

AST · строки 656–656

```
656 Пустое тело функции.
```

<a id="sym-742593"></a>

## FRigVMGraphMathTypeDetailCustomization::MakeVectorHeaderRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 659 · prototype

```
void FRigVMGraphMathTypeDetailCustomization::MakeVectorHeaderRow(TSharedRef<class IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0741.md#sym-740407)

<a id="sym-742594"></a>

## FRigVMGraphMathTypeDetailCustomization::MakeRotationHeaderRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 662 · prototype

```
void FRigVMGraphMathTypeDetailCustomization::MakeRotationHeaderRow(TSharedRef<class IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils)
```

[Разбор связанной реализации](symbols-0741.md#sym-740414)

<a id="sym-742595"></a>

## FRigVMGraphMathTypeDetailCustomization::ConfigureTransformWidgetArgs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 665 · prototype

```
void FRigVMGraphMathTypeDetailCustomization::ConfigureTransformWidgetArgs(TSharedRef<class IPropertyHandle> InPropertyHandle,typename SAdvancedTransformInputBox<TransformType>::FArguments & WidgetArgs,TConstArrayView<FName> ComponentNames)
```

[Разбор связанной реализации](symbols-0741.md#sym-740415)

<a id="sym-742596"></a>

## FRigVMGraphMathTypeDetailCustomization::MakeTransformHeaderRow

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 668 · prototype

```
void FRigVMGraphMathTypeDetailCustomization::MakeTransformHeaderRow(TSharedRef<class IPropertyHandle> InPropertyHandle,FDetailWidgetRow & HeaderRow,IPropertyTypeCustomizationUtils & StructCustomizationUtils,TConstArrayView<FName> ComponentNames)
```

[Разбор связанной реализации](symbols-0741.md#sym-740434)

<a id="sym-742597"></a>

## FRigVMGraphMathTypeDetailCustomization::MakeTransformChildren

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 671 · prototype

```
void FRigVMGraphMathTypeDetailCustomization::MakeTransformChildren(TSharedRef<class IPropertyHandle> InPropertyHandle,IDetailChildrenBuilder & StructBuilder,IPropertyTypeCustomizationUtils & StructCustomizationUtils,TConstArrayView<FName> ComponentNames)
```

[Разбор связанной реализации](symbols-0741.md#sym-740435)

<a id="sym-742598"></a>

## FRigVMGraphMathTypeDetailCustomization::GetRotation

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 675 · function

```
TOptional<RotationType> FRigVMGraphMathTypeDetailCustomization::GetRotation(TSharedRef<class IPropertyHandle> InPropertyHandle)
```

AST · строки 675–696

```
677 Объявляет — TOptional<RotationType> Result;
678 Объявляет — FEditPropertyChain PropertyChain;
679 Объявляет — TArray<int32> PropertyArrayIndices;
680 Объявляет — bool bEnabled;
681 Если (!GetPropertyChain(InPropertyHandle, PropertyChain, PropertyArrayIndices, bEnabled))
683   Возвращает Result
686 Если (InPropertyHandle->IsValidHandle())
688   Объявляет — RotationType Value;
689   Если (InPropertyHandle->GetValue(Value) == FPropertyAccess::Success)
691     Записывает в Result значение Value
695 Возвращает Result
```

<a id="sym-742599"></a>

## FRigVMGraphMathTypeDetailCustomization::OnRotationChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 700 · function

```
void FRigVMGraphMathTypeDetailCustomization::OnRotationChanged(TSharedRef<class IPropertyHandle> InPropertyHandle,RotationType InValue,bool bIsCommit,ETextCommit::Type InCommitType=ETextCommit::Default)
```

AST · строки 700–730

```
703 Объявляет — FEditPropertyChain PropertyChain;
704 Объявляет — TArray<int32> PropertyArrayIndices;
705 Объявляет — bool bEnabled;
706 Если (!GetPropertyChain(InPropertyHandle, PropertyChain, PropertyArrayIndices, bEnabled))
708   Завершает вызов без значения
711 Объявляет — URigVMController* Controller = nullptr;
712 Если (TStrongObjectPtr<UObject> Blueprint = BlueprintBeingCustomized.GetWeakObjectPtr().Pin(); GraphBeingCustomized.IsValid())
714   Записывает в Controller значение BlueprintBeingCustomized->GetController(GraphBeingCustomized.Get())
715   Если (bIsCommit)
717     Вызывает Controller->OpenUndoBracket(FString::Printf(TEXT("Set %s"), *InPropertyHandle->GetProperty()->GetName()))
721 Если (InPropertyHandle->IsValidHandle())
723   Вызывает InPropertyHandle->SetValue(InValue)
726 Если (Controller && bIsCommit)
728   Вызывает Controller->CloseUndoBracket()
```

<a id="sym-742600"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 734 · function

```
void FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs(TSharedRef<class IPropertyHandle> InPropertyHandle,void * ArgumentsPtr)
```

AST · строки 734–734

```
734 Пустое тело функции.
```

<a id="sym-742601"></a>

## FRigVMGraphMathTypeDetailCustomization::GetTranslationPropertyName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 737 · function

```
FName FRigVMGraphMathTypeDetailCustomization::GetTranslationPropertyName()
```

Возвращает результат TEXT с аргументами "Translation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 737–740

```
739 Возвращает TEXT("Translation")
```

<a id="sym-742602"></a>

## FRigVMGraphMathTypeDetailCustomization::GetRotationPropertyName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 743 · function

```
FName FRigVMGraphMathTypeDetailCustomization::GetRotationPropertyName()
```

Возвращает результат TEXT с аргументами "Rotation". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 743–746

```
745 Возвращает TEXT("Rotation")
```

<a id="sym-742603"></a>

## FRigVMGraphMathTypeDetailCustomization::GetScalePropertyName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 749 · function

```
FName FRigVMGraphMathTypeDetailCustomization::GetScalePropertyName()
```

Возвращает результат TEXT с аргументами "Scale3D". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 749–752

```
751 Возвращает TEXT("Scale3D")
```

<a id="sym-742604"></a>

## FRigVMGraphMathTypeDetailCustomization::IsQuaternionBasedRotation

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 759 · function

```
bool FRigVMGraphMathTypeDetailCustomization::IsQuaternionBasedRotation()
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 759–759

```
759 Возвращает false
```

<a id="sym-742605"></a>

## FRigVMGraphMathTypeDetailCustomization::IsQuaternionBasedRotation

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 762 · function

```
bool FRigVMGraphMathTypeDetailCustomization::IsQuaternionBasedRotation()
```

Каждый обычный вызов этой реализации возвращает false.

Границы Ctags · строки 762–762

```
762 Возвращает false
```

<a id="sym-742606"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 765 · function

```
void FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs(TSharedRef<class IPropertyHandle> InPropertyHandle,void * ArgumentsPtr)
```

Границы Ctags · строки 765–785

```
767 Операция — using VectorType = FVector;
768 Операция — typedef typename VectorType::FReal NumericType;
769 Операция — typedef SNumericVectorInputBox<NumericType, VectorType, 3> SLocalVectorInputBox;
771 Объявляет — typename SLocalVectorInputBox::FArguments& Args = *(typename SLocalVectorInputBox::FArguments*)ArgumentsPtr;
772 Вызывает Args .Z_Lambda([this, InPropertyHandle]() { return GetVectorComponent<VectorType, NumericType>(InPropertyHandle, 2); }) .OnZChanged_Lambda([this, InPropertyHandle](NumericType Value) { OnVectorComponentChanged<VectorType, NumericType>(InPropertyHandle, 2, Value, false); }) .OnZCommitted_Lambda([this, InPropertyHandle](NumericType Value, ETextCommit::Type CommitType) { OnVectorComponentChanged<VectorType, NumericType>(InPropertyHandle, 2, Value, true, CommitType); })
```

<a id="sym-742607"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550102

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 774 · function

```
FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550102()
```

Лямбда AST · строки 774–776

```
773 Захват лямбды — [this, InPropertyHandle]
775 Возвращает GetVectorComponent<VectorType, NumericType>(InPropertyHandle, 2)
```

<a id="sym-742608"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550202

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 778 · function

```
FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550202(NumericType Value)
```

Лямбда AST · строки 778–780

```
777 Захват лямбды — [this, InPropertyHandle]
779 Вызывает OnVectorComponentChanged<VectorType, NumericType>(InPropertyHandle, 2, Value, false)
```

<a id="sym-742609"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550302

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 782 · function

```
FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550302(NumericType Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 782–784

```
781 Захват лямбды — [this, InPropertyHandle]
783 Вызывает OnVectorComponentChanged<VectorType, NumericType>(InPropertyHandle, 2, Value, true, CommitType)
```

<a id="sym-742610"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 788 · function

```
void FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs(TSharedRef<class IPropertyHandle> InPropertyHandle,void * ArgumentsPtr)
```

Границы Ctags · строки 788–820

```
790 Операция — using VectorType = FVector4;
791 Операция — typedef typename VectorType::FReal NumericType;
792 Операция — typedef SNumericVectorInputBox<NumericType, VectorType, 4> SLocalVectorInputBox;
794 Объявляет — typename SLocalVectorInputBox::FArguments& Args = *(typename SLocalVectorInputBox::FArguments*)ArgumentsPtr;
795 Вызывает Args .Z_Lambda([this, InPropertyHandle]() { return GetVectorComponent<VectorType, NumericType>(InPropertyHandle, 2); }) .OnZChanged_Lambda([this, InPropertyHandle](NumericType Value) { OnVectorComponentChanged<VectorType, NumericType>(InPropertyHandle, 2, Value, false); }) .OnZCommitted_Lambda([this, InPropertyHandle](NumericType Value, ETextCommit::Type CommitType) { OnVectorComponentChanged<VectorType, NumericType>(InPropertyHandle, 2, Value, true, CommitType); }) .W_Lambda([this, InPropertyHandle]() { return GetVectorComponent<VectorType, NumericType>(InPropertyHandle, 3); }) .OnWChanged_Lambda([this, InPropertyHandle](NumericType Value) { OnVectorComponentChanged<VectorType, NumericType>(InPropertyHandle, 3, Value, false); }) .OnWCommitted_Lambda([this, InPropertyHandle](NumericType Value, ETextCommit::Type CommitType) { OnVectorComponentChanged<VectorType, NumericType>(InPropertyHandle, 3, Value, true, CommitType); })
```

<a id="sym-742611"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550402

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 797 · function

```
FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550402()
```

Лямбда AST · строки 797–799

```
796 Захват лямбды — [this, InPropertyHandle]
798 Возвращает GetVectorComponent<VectorType, NumericType>(InPropertyHandle, 2)
```

<a id="sym-742612"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550502

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 801 · function

```
FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550502(NumericType Value)
```

Лямбда AST · строки 801–803

```
800 Захват лямбды — [this, InPropertyHandle]
802 Вызывает OnVectorComponentChanged<VectorType, NumericType>(InPropertyHandle, 2, Value, false)
```

<a id="sym-742613"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550602

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 805 · function

```
FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550602(NumericType Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 805–807

```
804 Захват лямбды — [this, InPropertyHandle]
806 Вызывает OnVectorComponentChanged<VectorType, NumericType>(InPropertyHandle, 2, Value, true, CommitType)
```

<a id="sym-742614"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550702

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 809 · function

```
FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550702()
```

Лямбда AST · строки 809–811

```
808 Захват лямбды — [this, InPropertyHandle]
810 Возвращает GetVectorComponent<VectorType, NumericType>(InPropertyHandle, 3)
```

<a id="sym-742615"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550802

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 813 · function

```
FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550802(NumericType Value)
```

Лямбда AST · строки 813–815

```
812 Захват лямбды — [this, InPropertyHandle]
814 Вызывает OnVectorComponentChanged<VectorType, NumericType>(InPropertyHandle, 3, Value, false)
```

<a id="sym-742616"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550902

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 817 · function

```
FRigVMGraphMathTypeDetailCustomization::ExtendVectorArgs::__anon5a9d2f550902(NumericType Value, ETextCommit::Type CommitType)
```

Лямбда AST · строки 817–819

```
816 Захват лямбды — [this, InPropertyHandle]
818 Вызывает OnVectorComponentChanged<VectorType, NumericType>(InPropertyHandle, 3, Value, true, CommitType)
```

<a id="sym-742617"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 823 · function

```
void FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs(TSharedRef<class IPropertyHandle> InPropertyHandle,void * ArgumentsPtr)
```

Границы Ctags · строки 823–844

```
825 Операция — using RotationType = FQuat;
826 Операция — typedef typename RotationType::FReal NumericType;
827 Операция — typedef SAdvancedRotationInputBox<NumericType> SLocalRotationInputBox;
828 Объявляет — typename SLocalRotationInputBox::FArguments& Args = *(typename SLocalRotationInputBox::FArguments*)ArgumentsPtr;
830 Вызывает Args.Quaternion_Lambda([this, InPropertyHandle]() -> TOptional<RotationType> { return GetRotation<RotationType>(InPropertyHandle); })
835 Вызывает Args.OnQuaternionChanged_Lambda([this, InPropertyHandle](RotationType InValue) { OnRotationChanged<RotationType>(InPropertyHandle, InValue, false); })
840 Вызывает Args.OnQuaternionCommitted_Lambda([this, InPropertyHandle](RotationType InValue, ETextCommit::Type InCommitType) { OnRotationChanged<RotationType>(InPropertyHandle, InValue, true, InCommitType); })
```

<a id="sym-742618"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs::__anon5a9d2f550a02

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 831 · function

```
TOptional<RotationType> FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs::__anon5a9d2f550a02()
```

Лямбда AST · строки 831–833

```
830 Захват лямбды — [this, InPropertyHandle]
832 Возвращает GetRotation<RotationType>(InPropertyHandle)
```

<a id="sym-742619"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs::__anon5a9d2f550b02

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 836 · function

```
FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs::__anon5a9d2f550b02(RotationType InValue)
```

Лямбда AST · строки 836–838

```
835 Захват лямбды — [this, InPropertyHandle]
837 Вызывает OnRotationChanged<RotationType>(InPropertyHandle, InValue, false)
```

<a id="sym-742620"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs::__anon5a9d2f550c02

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 841 · function

```
FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs::__anon5a9d2f550c02(RotationType InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 841–843

```
840 Захват лямбды — [this, InPropertyHandle]
842 Вызывает OnRotationChanged<RotationType>(InPropertyHandle, InValue, true, InCommitType)
```

<a id="sym-742621"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 847 · function

```
void FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs(TSharedRef<class IPropertyHandle> InPropertyHandle,void * ArgumentsPtr)
```

Границы Ctags · строки 847–868

```
849 Операция — using RotationType = FRotator;
850 Операция — typedef typename RotationType::FReal NumericType;
851 Операция — typedef SAdvancedRotationInputBox<NumericType> SLocalRotationInputBox;
852 Объявляет — typename SLocalRotationInputBox::FArguments& Args = *(typename SLocalRotationInputBox::FArguments*)ArgumentsPtr;
854 Вызывает Args.Rotator_Lambda([this, InPropertyHandle]() -> TOptional<RotationType> { return GetRotation<RotationType>(InPropertyHandle); })
859 Вызывает Args.OnRotatorChanged_Lambda([this, InPropertyHandle](RotationType InValue) { OnRotationChanged<RotationType>(InPropertyHandle, InValue, false); })
864 Вызывает Args.OnRotatorCommitted_Lambda([this, InPropertyHandle](RotationType InValue, ETextCommit::Type InCommitType) { OnRotationChanged<RotationType>(InPropertyHandle, InValue, true, InCommitType); })
```

<a id="sym-742622"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs::__anon5a9d2f550d02

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 855 · function

```
TOptional<RotationType> FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs::__anon5a9d2f550d02()
```

Лямбда AST · строки 855–857

```
854 Захват лямбды — [this, InPropertyHandle]
856 Возвращает GetRotation<RotationType>(InPropertyHandle)
```

<a id="sym-742623"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs::__anon5a9d2f550e02

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 860 · function

```
FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs::__anon5a9d2f550e02(RotationType InValue)
```

Лямбда AST · строки 860–862

```
859 Захват лямбды — [this, InPropertyHandle]
861 Вызывает OnRotationChanged<RotationType>(InPropertyHandle, InValue, false)
```

<a id="sym-742624"></a>

## FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs::__anon5a9d2f550f02

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 865 · function

```
FRigVMGraphMathTypeDetailCustomization::ExtendRotationArgs::__anon5a9d2f550f02(RotationType InValue, ETextCommit::Type InCommitType)
```

Лямбда AST · строки 865–867

```
864 Захват лямбды — [this, InPropertyHandle]
866 Вызывает OnRotationChanged<RotationType>(InPropertyHandle, InValue, true, InCommitType)
```

<a id="sym-742625"></a>

## FRigVMGraphMathTypeDetailCustomization::GetTranslationPropertyName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 871 · function

```
FName FRigVMGraphMathTypeDetailCustomization::GetTranslationPropertyName()
```

Возвращает результат TEXT с аргументами "Location". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 871–874

```
873 Возвращает TEXT("Location")
```

<a id="sym-742626"></a>

## FRigVMGraphMathTypeDetailCustomization::GetScalePropertyName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphDetailCustomization.h, строка 877 · function

```
FName FRigVMGraphMathTypeDetailCustomization::GetScalePropertyName()
```

Возвращает результат TEXT с аргументами "Scale". Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 877–880

```
879 Возвращает TEXT("Scale")
```

<a id="sym-742627"></a>

## FRigVMLocalKismetCallbacks::GetGraphDisplayName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphEditorTabSummoner.h, строка 19 · prototype

```
FText FRigVMLocalKismetCallbacks::GetGraphDisplayName(const UEdGraph * Graph)
```

[Разбор связанной реализации](symbols-0741.md#sym-740439)

<a id="sym-742628"></a>

## FRigVMGraphEditorTabSummoner::TabID

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphEditorTabSummoner.h, строка 24 · function

```
const FName FRigVMGraphEditorTabSummoner::TabID()
```

AST · строки 24–24

```
24 Объявляет — static FName ID = TEXT("RigVM Graph Editor");
24 Возвращает ID
```

<a id="sym-742629"></a>

## FRigVMGraphEditorTabSummoner::DECLARE_DELEGATE_RetVal_TwoParams

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphEditorTabSummoner.h, строка 27 · prototype

```
FRigVMGraphEditorTabSummoner::DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,TSharedRef<FTabInfo>,UEdGraph *)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SGraphEditor>,FOnCreateGraphEditorWidget,TSharedRef<FTabInfo>,UEdGraph *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-742630"></a>

## FRigVMGraphEditorTabSummoner::FRigVMGraphEditorTabSummoner

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphEditorTabSummoner.h, строка 29 · prototype

```
UE_API FRigVMGraphEditorTabSummoner::FRigVMGraphEditorTabSummoner(const TSharedRef<FRigVMNewEditor> & InRigVMEditor,FOnCreateGraphEditorWidget CreateGraphEditorWidgetCallback)
```

[Разбор связанной реализации](symbols-0741.md#sym-740440)

<a id="sym-742631"></a>

## FRigVMGraphEditorTabSummoner::OnTabActivated

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphEditorTabSummoner.h, строка 31 · prototype

```
void FRigVMGraphEditorTabSummoner::OnTabActivated(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740441)

<a id="sym-742632"></a>

## FRigVMGraphEditorTabSummoner::OnTabBackgrounded

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphEditorTabSummoner.h, строка 33 · prototype

```
void FRigVMGraphEditorTabSummoner::OnTabBackgrounded(TSharedPtr<SDockTab> Tab) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740442)

<a id="sym-742633"></a>

## FRigVMGraphEditorTabSummoner::SaveState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphEditorTabSummoner.h, строка 35 · prototype

```
void FRigVMGraphEditorTabSummoner::SaveState(TSharedPtr<SDockTab> Tab,TSharedPtr<FTabPayload> Payload) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740443)

<a id="sym-742634"></a>

## FRigVMGraphEditorTabSummoner::ConstructTabNameForObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphEditorTabSummoner.h, строка 38 · function

```
TAttribute<FText> FRigVMGraphEditorTabSummoner::ConstructTabNameForObject(UEdGraph * DocumentID) const
```

AST · строки 38–41

```
40 Возвращает TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateStatic(&FRigVMLocalKismetCallbacks::GetGraphDisplayName, (const UEdGraph*)DocumentID))
```

<a id="sym-742635"></a>

## FRigVMGraphEditorTabSummoner::CreateTabBodyForObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphEditorTabSummoner.h, строка 43 · prototype

```
TSharedRef<SWidget> FRigVMGraphEditorTabSummoner::CreateTabBodyForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740444)

<a id="sym-742636"></a>

## FRigVMGraphEditorTabSummoner::GetTabIconForObject

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMGraphEditorTabSummoner.h, строка 45 · prototype

```
const FSlateBrush * FRigVMGraphEditorTabSummoner::GetTabIconForObject(const FWorkflowTabSpawnInfo & Info,UEdGraph * DocumentID) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740445)

<a id="sym-742637"></a>

## FRigVMLegacyEditor::FRigVMLegacyEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 25 · prototype

```
FRigVMLegacyEditor::FRigVMLegacyEditor()
```

[Разбор связанной реализации](symbols-0741.md#sym-740446)

<a id="sym-742638"></a>

## FRigVMLegacyEditor::SharedRef

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 27 · function

```
TSharedRef<IRigVMEditor> FRigVMLegacyEditor::SharedRef()
```

AST · строки 27–27

```
27 Возвращает StaticCastSharedRef<IRigVMEditor>(SharedThis(this))
```

<a id="sym-742639"></a>

## FRigVMLegacyEditor::SharedRef

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 28 · function

```
TSharedRef<const IRigVMEditor> FRigVMLegacyEditor::SharedRef() const
```

AST · строки 28–28

```
28 Возвращает StaticCastSharedRef<const IRigVMEditor>(SharedThis(this))
```

<a id="sym-742640"></a>

## FRigVMLegacyEditor::GetHostingApp

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 33 · function

```
TSharedPtr<FAssetEditorToolkit> FRigVMLegacyEditor::GetHostingApp()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 33–33

```
33 Возвращает AsShared()
```

<a id="sym-742641"></a>

## FRigVMLegacyEditor::GetHostingApp

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 34 · function

```
const TSharedPtr<FAssetEditorToolkit> FRigVMLegacyEditor::GetHostingApp() const
```

AST · строки 34–34

```
34 Возвращает ConstCastSharedRef<FAssetEditorToolkit>(AsShared())
```

<a id="sym-742642"></a>

## FRigVMLegacyEditor::InitAssetEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 35 · prototype

```
void FRigVMLegacyEditor::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const FName AppIdentifier,const TSharedRef<FTabManager::FLayout> & StandaloneDefaultLayout,const bool bCreateDefaultStandaloneMenu,const bool bCreateDefaultToolbar,const TArray<UObject * > & ObjectsToEdit,const bool bInIsToolbarFocusable,const bool bInUseSmallToolbarIcons,const TOptional<EAssetOpenMethod> & InOpenMethod)
```

[Разбор связанной реализации](symbols-0741.md#sym-740448)

<a id="sym-742643"></a>

## FRigVMLegacyEditor::CreateEditorToolbar

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 36 · prototype

```
void FRigVMLegacyEditor::CreateEditorToolbar()
```

[Разбор связанной реализации](symbols-0741.md#sym-740449)

<a id="sym-742644"></a>

## FRigVMLegacyEditor::CommonInitialization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 37 · prototype

```
void FRigVMLegacyEditor::CommonInitialization(const TArray<FRigVMEditorAssetInterfacePtr> & InitBlueprints,bool bShouldOpenInDefaultsMode)
```

[Разбор связанной реализации](symbols-0741.md#sym-740450)

<a id="sym-742645"></a>

## FRigVMLegacyEditor::GetDocumentManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 38 · function

```
TSharedPtr<FDocumentTracker> FRigVMLegacyEditor::GetDocumentManager() const
```

AST · строки 38–38

```
38 Возвращает DocumentManager
```

<a id="sym-742646"></a>

## FRigVMLegacyEditor::AddApplicationMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 39 · function

```
void FRigVMLegacyEditor::AddApplicationMode(FName ModeName,TSharedRef<FApplicationMode> Mode)
```

Передаёт управление FBlueprintEditor::AddApplicationMode с аргументами ModeName, Mode. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает FBlueprintEditor::AddApplicationMode(ModeName, Mode)
```

<a id="sym-742647"></a>

## FRigVMLegacyEditor::RegenerateMenusAndToolbars

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 40 · function

```
void FRigVMLegacyEditor::RegenerateMenusAndToolbars()
```

Передаёт управление FBlueprintEditor::RegenerateMenusAndToolbars без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает FBlueprintEditor::RegenerateMenusAndToolbars()
```

<a id="sym-742648"></a>

## FRigVMLegacyEditor::SetCurrentMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 41 · function

```
void FRigVMLegacyEditor::SetCurrentMode(FName NewMode)
```

Передаёт управление FBlueprintEditor::SetCurrentMode с аргументами NewMode. Сам вызов записан как отдельная инструкция.

AST · строки 41–41

```
41 Вызывает FBlueprintEditor::SetCurrentMode(NewMode)
```

<a id="sym-742649"></a>

## FRigVMLegacyEditor::GetToolkitEditorModeManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 42 · function

```
FEditorModeTools & FRigVMLegacyEditor::GetToolkitEditorModeManager() const
```

Возвращает результат FBlueprintEditor::GetEditorModeManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–42

```
42 Возвращает FBlueprintEditor::GetEditorModeManager()
```

<a id="sym-742650"></a>

## FRigVMLegacyEditor::PostLayoutBlueprintEditorInitialization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 43 · function

```
void FRigVMLegacyEditor::PostLayoutBlueprintEditorInitialization()
```

Передаёт управление FBlueprintEditor::PostLayoutBlueprintEditorInitialization без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 43–43

```
43 Вызывает FBlueprintEditor::PostLayoutBlueprintEditorInitialization()
```

<a id="sym-742651"></a>

## FRigVMLegacyEditor::OpenGraphAndBringToFront

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 44 · function

```
TSharedPtr<SGraphEditor> FRigVMLegacyEditor::OpenGraphAndBringToFront(UEdGraph * Graph,bool bSetFocus)
```

Возвращает результат FBlueprintEditor::OpenGraphAndBringToFront с аргументами Graph, bSetFocus. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–44

```
44 Возвращает FBlueprintEditor::OpenGraphAndBringToFront(Graph, bSetFocus)
```

<a id="sym-742652"></a>

## FRigVMLegacyEditor::FindOpenTabsContainingDocument

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 45 · function

```
bool FRigVMLegacyEditor::FindOpenTabsContainingDocument(const UObject * DocumentID,TArray<TSharedPtr<SDockTab>> & Results)
```

Возвращает результат FBlueprintEditor::FindOpenTabsContainingDocument с аргументами DocumentID, Results. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–45

```
45 Возвращает FBlueprintEditor::FindOpenTabsContainingDocument(DocumentID, Results)
```

<a id="sym-742653"></a>

## FRigVMLegacyEditor::OpenDocument

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 46 · function

```
TSharedPtr<SDockTab> FRigVMLegacyEditor::OpenDocument(const UObject * DocumentID,FDocumentTracker::EOpenDocumentCause Cause)
```

Возвращает результат FBlueprintEditor::OpenDocument с аргументами DocumentID, Cause. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 46–46

```
46 Возвращает FBlueprintEditor::OpenDocument(DocumentID, Cause)
```

<a id="sym-742654"></a>

## FRigVMLegacyEditor::CloseDocumentTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 47 · function

```
void FRigVMLegacyEditor::CloseDocumentTab(const UObject * DocumentID)
```

Передаёт управление FBlueprintEditor::CloseDocumentTab с аргументами DocumentID. Сам вызов записан как отдельная инструкция.

AST · строки 47–47

```
47 Вызывает FBlueprintEditor::CloseDocumentTab(DocumentID)
```

<a id="sym-742655"></a>

## FRigVMLegacyEditor::GetTabManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 48 · function

```
TSharedPtr<FTabManager> FRigVMLegacyEditor::GetTabManager()
```

Возвращает результат FBlueprintEditor::GetTabManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает FBlueprintEditor::GetTabManager()
```

<a id="sym-742656"></a>

## FRigVMLegacyEditor::GetKismetInspector

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 50 · function

```
TSharedPtr<SKismetInspector> FRigVMLegacyEditor::GetKismetInspector() const
```

AST · строки 50–50

```
50 Возвращает Inspector.IsValid() ? Inspector.ToSharedRef().ToSharedPtr() : nullptr
```

<a id="sym-742657"></a>

## FRigVMLegacyEditor::GetRigVMInspector

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 52 · function

```
TSharedPtr<SRigVMDetailsInspector> FRigVMLegacyEditor::GetRigVMInspector() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 52–52

```
52 Возвращает nullptr
```

<a id="sym-742658"></a>

## FRigVMLegacyEditor::CreateEditorMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 53 · prototype

```
TSharedPtr<FApplicationMode> FRigVMLegacyEditor::CreateEditorMode()
```

[Разбор связанной реализации](symbols-0741.md#sym-740452)

<a id="sym-742659"></a>

## FRigVMLegacyEditor::GetEditorAppName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 54 · prototype

```
const FName FRigVMLegacyEditor::GetEditorAppName() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740453)

<a id="sym-742660"></a>

## FRigVMLegacyEditor::GetEditingBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 55 · function

```
const TArray<UObject * > & FRigVMLegacyEditor::GetEditingBlueprints() const
```

Возвращает результат FBlueprintEditor::GetEditingObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 55–55

```
55 Возвращает FBlueprintEditor::GetEditingObjects()
```

<a id="sym-742661"></a>

## FRigVMLegacyEditor::OnGraphEditorFocused

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 56 · prototype

```
void FRigVMLegacyEditor::OnGraphEditorFocused(const TSharedRef<SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-0741.md#sym-740454)

<a id="sym-742662"></a>

## FRigVMLegacyEditor::GetToolkitHost

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 57 · function

```
const TSharedRef<IToolkitHost> FRigVMLegacyEditor::GetToolkitHost() const
```

Возвращает результат FBlueprintEditor::GetToolkitHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает FBlueprintEditor::GetToolkitHost()
```

<a id="sym-742663"></a>

## FRigVMLegacyEditor::IsHosted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 58 · function

```
bool FRigVMLegacyEditor::IsHosted() const
```

Возвращает результат FBlueprintEditor::IsHosted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает FBlueprintEditor::IsHosted()
```

<a id="sym-742664"></a>

## FRigVMLegacyEditor::BringToolkitToFrontImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 59 · function

```
void FRigVMLegacyEditor::BringToolkitToFrontImpl()
```

Передаёт управление FBlueprintEditor::BringToolkitToFront без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 59–59

```
59 Вызывает FBlueprintEditor::BringToolkitToFront()
```

<a id="sym-742665"></a>

## FRigVMLegacyEditor::InitToolMenuContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 60 · prototype

```
void FRigVMLegacyEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0741.md#sym-740460)

<a id="sym-742666"></a>

## FRigVMLegacyEditor::GetFocusedGraphEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 61 · function

```
TWeakPtr<SGraphEditor> FRigVMLegacyEditor::GetFocusedGraphEditor()
```

AST · строки 61–61

```
61 Возвращает FocusedGraphEdPtr
```

<a id="sym-742667"></a>

## FRigVMLegacyEditor::GetGraphEditorTabFactory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 62 · function

```
TWeakPtr<FDocumentTabFactory> FRigVMLegacyEditor::GetGraphEditorTabFactory() const
```

AST · строки 62–62

```
62 Возвращает GraphEditorTabFactoryPtr
```

<a id="sym-742668"></a>

## FRigVMLegacyEditor::TransactionObjectAffectsBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 63 · prototype

```
bool FRigVMLegacyEditor::TransactionObjectAffectsBlueprint(UObject * InTransactedObject)
```

[Разбор связанной реализации](symbols-0741.md#sym-740461)

<a id="sym-742669"></a>

## FRigVMLegacyEditor::GetLastPinTypeUsed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 64 · prototype

```
FEdGraphPinType FRigVMLegacyEditor::GetLastPinTypeUsed()
```

[Разбор связанной реализации](symbols-0741.md#sym-740462)

<a id="sym-742670"></a>

## FRigVMLegacyEditor::LogSimpleMessage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 65 · function

```
void FRigVMLegacyEditor::LogSimpleMessage(const FText & MessageText)
```

Передаёт управление FBlueprintEditor::LogSimpleMessage с аргументами MessageText. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает FBlueprintEditor::LogSimpleMessage(MessageText)
```

<a id="sym-742671"></a>

## FRigVMLegacyEditor::RenameNewlyAddedAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 66 · function

```
void FRigVMLegacyEditor::RenameNewlyAddedAction(FName InActionName)
```

Передаёт управление FBlueprintEditor::RenameNewlyAddedAction с аргументами InActionName. Сам вызов записан как отдельная инструкция.

AST · строки 66–66

```
66 Вызывает FBlueprintEditor::RenameNewlyAddedAction(InActionName)
```

<a id="sym-742672"></a>

## FRigVMLegacyEditor::GetSelectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 67 · function

```
FGraphPanelSelectionSet FRigVMLegacyEditor::GetSelectedNodes() const
```

Возвращает результат FBlueprintEditor::GetSelectedNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 67–67

```
67 Возвращает FBlueprintEditor::GetSelectedNodes()
```

<a id="sym-742673"></a>

## FRigVMLegacyEditor::SetUISelectionState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 68 · function

```
void FRigVMLegacyEditor::SetUISelectionState(FName SelectionOwner)
```

Передаёт управление FBlueprintEditor::SetUISelectionState с аргументами SelectionOwner. Сам вызов записан как отдельная инструкция.

AST · строки 68–68

```
68 Вызывает FBlueprintEditor::SetUISelectionState(SelectionOwner)
```

<a id="sym-742674"></a>

## FRigVMLegacyEditor::AnalyticsTrackNodeEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 69 · function

```
void FRigVMLegacyEditor::AnalyticsTrackNodeEvent(UBlueprint * Blueprint,UEdGraphNode * GraphNode,bool bNodeDelete) const
```

Передаёт управление FBlueprintEditor::AnalyticsTrackNodeEvent с аргументами Blueprint, GraphNode, bNodeDelete. Сам вызов записан как отдельная инструкция.

AST · строки 69–69

```
69 Вызывает FBlueprintEditor::AnalyticsTrackNodeEvent(Blueprint, GraphNode, bNodeDelete)
```

<a id="sym-742675"></a>

## FRigVMLegacyEditor::AnalyticsTrackNodeEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 70 · function

```
void FRigVMLegacyEditor::AnalyticsTrackNodeEvent(IRigVMEditorAssetInterface * Blueprint,UEdGraphNode * GraphNode,bool bNodeDelete) const
```

AST · строки 70–70

```
70 Вызывает FBlueprintEditor::AnalyticsTrackNodeEvent(Cast<UBlueprint>(Blueprint->GetObject()), GraphNode, bNodeDelete)
```

<a id="sym-742676"></a>

## FRigVMLegacyEditor::JumpToHyperlink

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 71 · prototype

```
void FRigVMLegacyEditor::JumpToHyperlink(const UObject * ObjectReference,bool bRequestRename)
```

[Разбор связанной реализации](symbols-0741.md#sym-740463)

<a id="sym-742677"></a>

## FRigVMLegacyEditor::PostUndo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 72 · prototype

```
void FRigVMLegacyEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0741.md#sym-740464)

<a id="sym-742678"></a>

## FRigVMLegacyEditor::PostRedo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 73 · prototype

```
void FRigVMLegacyEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0741.md#sym-740465)

<a id="sym-742679"></a>

## FRigVMLegacyEditor::GetCurrentlySelectedPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 74 · function

```
UEdGraphPin * FRigVMLegacyEditor::GetCurrentlySelectedPin() const
```

Возвращает результат FBlueprintEditor::GetCurrentlySelectedPin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 74–74

```
74 Возвращает FBlueprintEditor::GetCurrentlySelectedPin()
```

<a id="sym-742680"></a>

## FRigVMLegacyEditor::CreateDefaultCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 75 · prototype

```
void FRigVMLegacyEditor::CreateDefaultCommands()
```

[Разбор связанной реализации](symbols-0741.md#sym-740466)

<a id="sym-742681"></a>

## FRigVMLegacyEditor::CreateGraphEditorWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 76 · prototype

```
TSharedRef<SGraphEditor> FRigVMLegacyEditor::CreateGraphEditorWidget(TSharedRef<FTabInfo> InTabInfo,UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0741.md#sym-740467)

<a id="sym-742682"></a>

## FRigVMLegacyEditor::CompileImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 77 · function

```
void FRigVMLegacyEditor::CompileImpl()
```

Передаёт управление FBlueprintEditor::Compile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 77–77

```
77 Вызывает FBlueprintEditor::Compile()
```

<a id="sym-742683"></a>

## FRigVMLegacyEditor::SaveAsset_Execute_Impl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 78 · function

```
void FRigVMLegacyEditor::SaveAsset_Execute_Impl()
```

Передаёт управление FBlueprintEditor::SaveAsset_Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 78–78

```
78 Вызывает FBlueprintEditor::SaveAsset_Execute()
```

<a id="sym-742684"></a>

## FRigVMLegacyEditor::SaveAssetAs_Execute_Impl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 79 · function

```
void FRigVMLegacyEditor::SaveAssetAs_Execute_Impl()
```

Передаёт управление FBlueprintEditor::SaveAssetAs_Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 79–79

```
79 Вызывает FBlueprintEditor::SaveAssetAs_Execute()
```

<a id="sym-742685"></a>

## FRigVMLegacyEditor::IsGraphInCurrentBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 80 · function

```
bool FRigVMLegacyEditor::IsGraphInCurrentBlueprint(const UEdGraph * InGraph) const
```

Возвращает результат FBlueprintEditor::IsGraphInCurrentBlueprint с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 80–80

```
80 Возвращает FBlueprintEditor::IsGraphInCurrentBlueprint(InGraph)
```

<a id="sym-742686"></a>

## FRigVMLegacyEditor::IsEditableImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 81 · function

```
bool FRigVMLegacyEditor::IsEditableImpl(UEdGraph * InGraph) const
```

Возвращает результат FBlueprintEditor::IsEditable с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 81–81

```
81 Возвращает FBlueprintEditor::IsEditable(InGraph)
```

<a id="sym-742687"></a>

## FRigVMLegacyEditor::GetFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 82 · function

```
UEdGraph * FRigVMLegacyEditor::GetFocusedGraph() const
```

Возвращает результат FBlueprintEditor::GetFocusedGraph без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–82

```
82 Возвращает FBlueprintEditor::GetFocusedGraph()
```

<a id="sym-742688"></a>

## FRigVMLegacyEditor::JumpToNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 83 · function

```
void FRigVMLegacyEditor::JumpToNode(const UEdGraphNode * Node,bool bRequestRename)
```

Передаёт управление FBlueprintEditor::JumpToNode с аргументами Node, bRequestRename. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает FBlueprintEditor::JumpToNode(Node, bRequestRename)
```

<a id="sym-742689"></a>

## FRigVMLegacyEditor::JumpToPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 84 · function

```
void FRigVMLegacyEditor::JumpToPin(const UEdGraphPin * Pin)
```

Передаёт управление FBlueprintEditor::JumpToPin с аргументами Pin. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает FBlueprintEditor::JumpToPin(Pin)
```

<a id="sym-742690"></a>

## FRigVMLegacyEditor::AddToolbarExtender

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 85 · function

```
void FRigVMLegacyEditor::AddToolbarExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление FBlueprintEditor::AddToolbarExtender с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 85–85

```
85 Вызывает FBlueprintEditor::AddToolbarExtender(Extender)
```

<a id="sym-742691"></a>

## FRigVMLegacyEditor::RemoveToolbarExtender

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 86 · function

```
void FRigVMLegacyEditor::RemoveToolbarExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление FBlueprintEditor::RemoveToolbarExtender с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает FBlueprintEditor::RemoveToolbarExtender(Extender)
```

<a id="sym-742692"></a>

## FRigVMLegacyEditor::AddMenuExtender

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 87 · function

```
void FRigVMLegacyEditor::AddMenuExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление FBlueprintEditor::AddMenuExtender с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает FBlueprintEditor::AddMenuExtender(Extender)
```

<a id="sym-742693"></a>

## FRigVMLegacyEditor::RemoveMenuExtender

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 88 · function

```
void FRigVMLegacyEditor::RemoveMenuExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление FBlueprintEditor::RemoveMenuExtender с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 88–88

```
88 Вызывает FBlueprintEditor::RemoveMenuExtender(Extender)
```

<a id="sym-742694"></a>

## FRigVMLegacyEditor::GetCompilerResultsListing

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 89 · function

```
TSharedPtr<IMessageLogListing> FRigVMLegacyEditor::GetCompilerResultsListing()
```

AST · строки 89–89

```
89 Возвращает CompilerResultsListing
```

<a id="sym-742695"></a>

## FRigVMLegacyEditor::OnBlueprintChangedInnerImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 90 · function

```
void FRigVMLegacyEditor::OnBlueprintChangedInnerImpl(IRigVMEditorAssetInterface * InBlueprint,bool bIsJustBeingCompiled)
```

AST · строки 90–90

```
90 Вызывает FBlueprintEditor::OnBlueprintChangedImpl(Cast<UBlueprint>(InBlueprint->GetObject()), bIsJustBeingCompiled)
```

<a id="sym-742696"></a>

## FRigVMLegacyEditor::RefreshEditorsImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 91 · prototype

```
void FRigVMLegacyEditor::RefreshEditorsImpl(ERefreshRigVMEditorReason::Type Reason)
```

[Разбор связанной реализации](symbols-0741.md#sym-740469)

<a id="sym-742697"></a>

## FRigVMLegacyEditor::SetupGraphEditorEvents

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 92 · function

```
void FRigVMLegacyEditor::SetupGraphEditorEvents(UEdGraph * InGraph,SGraphEditor::FGraphEditorEvents & InEvents)
```

Передаёт управление FRigVMEditorBase::SetupGraphEditorEvents с аргументами InGraph, InEvents. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает FRigVMEditorBase::SetupGraphEditorEvents(InGraph, InEvents)
```

<a id="sym-742698"></a>

## FRigVMLegacyEditor::SetupGraphEditorEventsImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 93 · function

```
void FRigVMLegacyEditor::SetupGraphEditorEventsImpl(UEdGraph * InGraph,SGraphEditor::FGraphEditorEvents & InEvents)
```

Передаёт управление FBlueprintEditor::SetupGraphEditorEvents с аргументами InGraph, InEvents. Сам вызов записан как отдельная инструкция.

AST · строки 93–93

```
93 Вызывает FBlueprintEditor::SetupGraphEditorEvents(InGraph, InEvents)
```

<a id="sym-742699"></a>

## FRigVMLegacyEditor::OnCreateGraphActionMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 94 · function

```
FActionMenuContent FRigVMLegacyEditor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

Возвращает результат FBlueprintEditor::OnCreateGraphActionMenu с аргументами InGraph, InNodePosition, InDraggedPins, bAutoExpand, InOnMenuClosed. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–94

```
94 Возвращает FBlueprintEditor::OnCreateGraphActionMenu(InGraph, InNodePosition, InDraggedPins, bAutoExpand, InOnMenuClosed)
```

<a id="sym-742700"></a>

## FRigVMLegacyEditor::AddReferencedObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 95 · function

```
void FRigVMLegacyEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Передаёт управление FRigVMEditorBase::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 95–95

```
95 Вызывает FRigVMEditorBase::AddReferencedObjects(Collector)
```

<a id="sym-742701"></a>

## FRigVMLegacyEditor::AddReferencedObjectsImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 96 · function

```
void FRigVMLegacyEditor::AddReferencedObjectsImpl(FReferenceCollector & Collector)
```

Передаёт управление FBlueprintEditor::AddReferencedObjects с аргументами Collector. Сам вызов записан как отдельная инструкция.

AST · строки 96–96

```
96 Вызывает FBlueprintEditor::AddReferencedObjects(Collector)
```

<a id="sym-742702"></a>

## FRigVMLegacyEditor::NewDocument_IsVisibleForType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 97 · prototype

```
bool FRigVMLegacyEditor::NewDocument_IsVisibleForType(FBlueprintEditor::ECreatedDocumentType GraphType) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740470)

<a id="sym-742703"></a>

## FRigVMLegacyEditor::IsSectionVisible

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 98 · prototype

```
bool FRigVMLegacyEditor::IsSectionVisible(NodeSectionID::Type InSectionID) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740471)

<a id="sym-742704"></a>

## FRigVMLegacyEditor::GetGraphAppearanceImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 99 · function

```
FGraphAppearanceInfo FRigVMLegacyEditor::GetGraphAppearanceImpl(UEdGraph * InGraph) const
```

Возвращает результат FBlueprintEditor::GetGraphAppearance с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–99

```
99 Возвращает FBlueprintEditor::GetGraphAppearance(InGraph)
```

<a id="sym-742705"></a>

## FRigVMLegacyEditor::NotifyPreChangeImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 100 · function

```
void FRigVMLegacyEditor::NotifyPreChangeImpl(FProperty * PropertyAboutToChange)
```

Передаёт управление FBlueprintEditor::NotifyPreChange с аргументами PropertyAboutToChange. Сам вызов записан как отдельная инструкция.

AST · строки 100–100

```
100 Вызывает FBlueprintEditor::NotifyPreChange(PropertyAboutToChange)
```

<a id="sym-742706"></a>

## FRigVMLegacyEditor::NotifyPostChangeImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 101 · function

```
void FRigVMLegacyEditor::NotifyPostChangeImpl(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

Передаёт управление FBlueprintEditor::NotifyPostChange с аргументами PropertyChangedEvent, PropertyThatChanged. Сам вызов записан как отдельная инструкция.

AST · строки 101–101

```
101 Вызывает FBlueprintEditor::NotifyPostChange(PropertyChangedEvent, PropertyThatChanged)
```

<a id="sym-742707"></a>

## FRigVMLegacyEditor::GetSelectedVariableName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 102 · prototype

```
FName FRigVMLegacyEditor::GetSelectedVariableName()
```

[Разбор связанной реализации](symbols-0741.md#sym-740472)

<a id="sym-742708"></a>

## FRigVMLegacyEditor::IsNodeTitleVisible

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 103 · function

```
bool FRigVMLegacyEditor::IsNodeTitleVisible(const UEdGraphNode * Node,bool bRequestRename)
```

Возвращает результат FBlueprintEditor::IsNodeTitleVisible с аргументами Node, bRequestRename. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 103–103

```
103 Возвращает FBlueprintEditor::IsNodeTitleVisible(Node, bRequestRename)
```

<a id="sym-742709"></a>

## FRigVMLegacyEditor::EditClassDefaults_Clicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 104 · function

```
void FRigVMLegacyEditor::EditClassDefaults_Clicked()
```

Передаёт управление FBlueprintEditor::EditClassDefaults_Clicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 104–104

```
104 Вызывает FBlueprintEditor::EditClassDefaults_Clicked()
```

<a id="sym-742710"></a>

## FRigVMLegacyEditor::EditGlobalOptions_Clicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 105 · function

```
void FRigVMLegacyEditor::EditGlobalOptions_Clicked()
```

Передаёт управление FBlueprintEditor::EditGlobalOptions_Clicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 105–105

```
105 Вызывает FBlueprintEditor::EditGlobalOptions_Clicked()
```

<a id="sym-742711"></a>

## FRigVMLegacyEditor::IsDetailsPanelEditingClassDefaults

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 106 · function

```
bool FRigVMLegacyEditor::IsDetailsPanelEditingClassDefaults() const
```

Возвращает результат FBlueprintEditor::IsDetailsPanelEditingClassDefaults без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 106–106

```
106 Возвращает FBlueprintEditor::IsDetailsPanelEditingClassDefaults()
```

<a id="sym-742712"></a>

## FRigVMLegacyEditor::IsDetailsPanelEditingGlobalOptions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 107 · function

```
bool FRigVMLegacyEditor::IsDetailsPanelEditingGlobalOptions() const
```

Возвращает результат FBlueprintEditor::IsDetailsPanelEditingGlobalOptions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 107–107

```
107 Возвращает FBlueprintEditor::IsDetailsPanelEditingGlobalOptions()
```

<a id="sym-742713"></a>

## FRigVMLegacyEditor::TryInvokingDetailsTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 108 · function

```
void FRigVMLegacyEditor::TryInvokingDetailsTab(bool bFlash)
```

Передаёт управление FBlueprintEditor::TryInvokingDetailsTab с аргументами bFlash. Сам вызов записан как отдельная инструкция.

AST · строки 108–108

```
108 Вызывает FBlueprintEditor::TryInvokingDetailsTab(bFlash)
```

<a id="sym-742714"></a>

## FRigVMLegacyEditor::GetGraphExplorerWidgetID

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 109 · function

```
FName FRigVMLegacyEditor::GetGraphExplorerWidgetID()
```

AST · строки 109–109

```
109 Возвращает FBlueprintEditorTabs::MyBlueprintID
```

<a id="sym-742715"></a>

## FRigVMLegacyEditor::RefreshInspector

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 110 · function

```
void FRigVMLegacyEditor::RefreshInspector()
```

Передаёт управление FBlueprintEditor::RefreshInspector без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 110–110

```
110 Вызывает FBlueprintEditor::RefreshInspector()
```

<a id="sym-742716"></a>

## FRigVMLegacyEditor::RefreshStandAloneDefaultsEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 111 · function

```
void FRigVMLegacyEditor::RefreshStandAloneDefaultsEditor()
```

Передаёт управление FBlueprintEditor::RefreshStandAloneDefaultsEditor без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 111–111

```
111 Вызывает FBlueprintEditor::RefreshStandAloneDefaultsEditor()
```

<a id="sym-742717"></a>

## FRigVMLegacyEditor::GetPinTypeSelectorFilters

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 112 · function

```
void FRigVMLegacyEditor::GetPinTypeSelectorFilters(TArray<TSharedPtr<IPinTypeSelectorFilter>> & OutFilters) const
```

Передаёт управление FBlueprintEditor::GetPinTypeSelectorFilters с аргументами OutFilters. Сам вызов записан как отдельная инструкция.

AST · строки 112–112

```
112 Вызывает FBlueprintEditor::GetPinTypeSelectorFilters(OutFilters)
```

<a id="sym-742718"></a>

## FRigVMLegacyEditor::OnAddNewVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 113 · function

```
void FRigVMLegacyEditor::OnAddNewVariable()
```

Передаёт управление FBlueprintEditor::OnAddNewVariable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 113–113

```
113 Вызывает FBlueprintEditor::OnAddNewVariable()
```

<a id="sym-742719"></a>

## FRigVMLegacyEditor::ZoomToSelection_Clicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 114 · function

```
void FRigVMLegacyEditor::ZoomToSelection_Clicked()
```

Передаёт управление FBlueprintEditor::ZoomToSelection_Clicked без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 114–114

```
114 Вызывает FBlueprintEditor::ZoomToSelection_Clicked()
```

<a id="sym-742720"></a>

## FRigVMLegacyEditor::RestoreEditedObjectState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 115 · function

```
void FRigVMLegacyEditor::RestoreEditedObjectState()
```

Передаёт управление FBlueprintEditor::RestoreEditedObjectState без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 115–115

```
115 Вызывает FBlueprintEditor::RestoreEditedObjectState()
```

<a id="sym-742721"></a>

## FRigVMLegacyEditor::SetupViewForBlueprintEditingMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 116 · function

```
void FRigVMLegacyEditor::SetupViewForBlueprintEditingMode()
```

Передаёт управление FBlueprintEditor::SetupViewForBlueprintEditingMode без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 116–116

```
116 Вызывает FBlueprintEditor::SetupViewForBlueprintEditingMode()
```

<a id="sym-742722"></a>

## FRigVMLegacyEditor::GetIsContextSensitive

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 117 · function

```
bool FRigVMLegacyEditor::GetIsContextSensitive()
```

Возвращает результат FBlueprintEditor::GetIsContextSensitive без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 117–117

```
117 Возвращает FBlueprintEditor::GetIsContextSensitive()
```

<a id="sym-742723"></a>

## FRigVMLegacyEditor::SetIsContextSensitive

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 118 · function

```
void FRigVMLegacyEditor::SetIsContextSensitive(const bool bIsContextSensitive)
```

AST · строки 118–118

```
118 Записывает в FBlueprintEditor::GetIsContextSensitive() значение bIsContextSensitive
```

<a id="sym-742724"></a>

## FRigVMLegacyEditor::RegisterToolbarTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 119 · function

```
void FRigVMLegacyEditor::RegisterToolbarTab(const TSharedRef<FTabManager> & InTabManager)
```

Передаёт управление FBlueprintEditor::RegisterToolbarTab с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 119–119

```
119 Вызывает FBlueprintEditor::RegisterToolbarTab(InTabManager)
```

<a id="sym-742725"></a>

## FRigVMLegacyEditor::GetObjectsCurrentlyBeingEdited

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 120 · function

```
const TArray<UObject * > * FRigVMLegacyEditor::GetObjectsCurrentlyBeingEdited() const
```

Возвращает результат FBlueprintEditor::GetObjectsCurrentlyBeingEdited без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–120

```
120 Возвращает FBlueprintEditor::GetObjectsCurrentlyBeingEdited()
```

<a id="sym-742726"></a>

## FRigVMLegacyEditor::AddCompileWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 121 · prototype

```
void FRigVMLegacyEditor::AddCompileWidget(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740455)

<a id="sym-742727"></a>

## FRigVMLegacyEditor::AddSettingsAndDefaultWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 122 · function

```
void FRigVMLegacyEditor::AddSettingsAndDefaultWidget(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 122–122

```
122 Пустое тело функции.
```

<a id="sym-742728"></a>

## FRigVMLegacyEditor::AddFindWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 123 · function

```
void FRigVMLegacyEditor::AddFindWidget(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 123–123

```
123 Пустое тело функции.
```

<a id="sym-742729"></a>

## FRigVMLegacyEditor::AddSelectedDebugObjectWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 124 · prototype

```
void FRigVMLegacyEditor::AddSelectedDebugObjectWidget(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740456)

<a id="sym-742730"></a>

## FRigVMLegacyEditor::AddAutoCompileWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 125 · prototype

```
void FRigVMLegacyEditor::AddAutoCompileWidget(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740457)

<a id="sym-742731"></a>

## FRigVMLegacyEditor::GetCustomDebugObjectLabel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 126 · function

```
FString FRigVMLegacyEditor::GetCustomDebugObjectLabel(UObject * ObjectBeingDebugged) const
```

Возвращает результат FRigVMEditorBase::GetCustomDebugObjectLabel с аргументами ObjectBeingDebugged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–126

```
126 Возвращает FRigVMEditorBase::GetCustomDebugObjectLabel(ObjectBeingDebugged)
```

<a id="sym-742732"></a>

## FRigVMLegacyEditor::SummonSearchUI

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 128 · function

```
void FRigVMLegacyEditor::SummonSearchUI(bool bSetFindWithinBlueprint,FString NewSearchTerms,bool bSelectFirstResult)
```

Передаёт управление FBlueprintEditor::SummonSearchUI с аргументами bSetFindWithinBlueprint, NewSearchTerms, bSelectFirstResult. Сам вызов записан как отдельная инструкция.

AST · строки 128–128

```
128 Вызывает FBlueprintEditor::SummonSearchUI(bSetFindWithinBlueprint, NewSearchTerms, bSelectFirstResult)
```

<a id="sym-742733"></a>

## FRigVMLegacyEditor::GetToolkitCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 129 · function

```
TSharedRef<FUICommandList> FRigVMLegacyEditor::GetToolkitCommands()
```

AST · строки 129–129

```
129 Возвращает ToolkitCommands
```

<a id="sym-742734"></a>

## FRigVMLegacyEditor::OnClose

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 130 · prototype

```
void FRigVMLegacyEditor::OnClose()
```

[Разбор связанной реализации](symbols-0741.md#sym-740447)

<a id="sym-742735"></a>

## FRigVMLegacyEditor::GetPreviewScene

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 131 · function

```
FPreviewScene * FRigVMLegacyEditor::GetPreviewScene()
```

Применяет унарный оператор & к PreviewScene и возвращает результат.

AST · строки 131–131

```
131 Возвращает &PreviewScene
```

<a id="sym-742736"></a>

## FRigVMLegacyEditor::ToggleHideUnrelatedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 133 · function

```
void FRigVMLegacyEditor::ToggleHideUnrelatedNodes()
```

Передаёт управление ToggleFadeOutUnrelateNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 133–136

```
135 Вызывает ToggleFadeOutUnrelateNodes()
```

<a id="sym-742737"></a>

## FRigVMLegacyEditor::IsToggleHideUnrelatedNodesChecked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 138 · function

```
bool FRigVMLegacyEditor::IsToggleHideUnrelatedNodesChecked() const
```

Возвращает результат IsToggleFadeOutUnrelatedNodesChecked без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–141

```
140 Возвращает IsToggleFadeOutUnrelatedNodesChecked()
```

<a id="sym-742738"></a>

## FRigVMLegacyEditor::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 144 · prototype

```
void FRigVMLegacyEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0741.md#sym-740458)

<a id="sym-742739"></a>

## FRigVMLegacyEditor::GetBlueprintObj

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 149 · function

```
UBlueprint * FRigVMLegacyEditor::GetBlueprintObj() const
```

AST · строки 149–149

```
149 Возвращает Cast<UBlueprint>(FRigVMEditorBase::GetRigVMAssetInterface()->GetObject())
```

<a id="sym-742740"></a>

## FRigVMLegacyEditor::GetDefaultSchemaClass

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 150 · function

```
TSubclassOf<UEdGraphSchema> FRigVMLegacyEditor::GetDefaultSchemaClass() const
```

Возвращает результат FRigVMEditorBase::GetDefaultSchemaClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 150–150

```
150 Возвращает FRigVMEditorBase::GetDefaultSchemaClass()
```

<a id="sym-742741"></a>

## FRigVMLegacyEditor::InEditingMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 151 · function

```
bool FRigVMLegacyEditor::InEditingMode() const
```

Возвращает результат FRigVMEditorBase::InEditingMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 151–151

```
151 Возвращает FRigVMEditorBase::InEditingMode()
```

<a id="sym-742742"></a>

## FRigVMLegacyEditor::CanAddNewLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 152 · function

```
bool FRigVMLegacyEditor::CanAddNewLocalVariable() const
```

Возвращает результат FRigVMEditorBase::CanAddNewLocalVariable без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает FRigVMEditorBase::CanAddNewLocalVariable()
```

<a id="sym-742743"></a>

## FRigVMLegacyEditor::OnAddNewLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 153 · function

```
void FRigVMLegacyEditor::OnAddNewLocalVariable()
```

Передаёт управление FRigVMEditorBase::OnAddNewLocalVariable без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–153

```
153 Вызывает FRigVMEditorBase::OnAddNewLocalVariable()
```

<a id="sym-742744"></a>

## FRigVMLegacyEditor::OnPasteNewLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 154 · function

```
void FRigVMLegacyEditor::OnPasteNewLocalVariable(const FBPVariableDescription & VariableDescription)
```

Передаёт управление FRigVMEditorBase::OnPasteNewLocalVariable с аргументами VariableDescription. Сам вызов записан как отдельная инструкция.

AST · строки 154–154

```
154 Вызывает FRigVMEditorBase::OnPasteNewLocalVariable(VariableDescription)
```

<a id="sym-742745"></a>

## FRigVMLegacyEditor::DeleteSelectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 155 · function

```
void FRigVMLegacyEditor::DeleteSelectedNodes()
```

Передаёт управление FRigVMEditorBase::DeleteSelectedNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–155

```
155 Вызывает FRigVMEditorBase::DeleteSelectedNodes()
```

<a id="sym-742746"></a>

## FRigVMLegacyEditor::CanDeleteNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 156 · function

```
bool FRigVMLegacyEditor::CanDeleteNodes() const
```

Возвращает результат FRigVMEditorBase::CanDeleteNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 156–156

```
156 Возвращает FRigVMEditorBase::CanDeleteNodes()
```

<a id="sym-742747"></a>

## FRigVMLegacyEditor::CopySelectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 157 · function

```
void FRigVMLegacyEditor::CopySelectedNodes()
```

Передаёт управление FRigVMEditorBase::CopySelectedNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 157–157

```
157 Вызывает FRigVMEditorBase::CopySelectedNodes()
```

<a id="sym-742748"></a>

## FRigVMLegacyEditor::CanCopyNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 158 · function

```
bool FRigVMLegacyEditor::CanCopyNodes() const
```

Возвращает результат FRigVMEditorBase::CanCopyNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 158–158

```
158 Возвращает FRigVMEditorBase::CanCopyNodes()
```

<a id="sym-742749"></a>

## FRigVMLegacyEditor::PasteNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 159 · function

```
void FRigVMLegacyEditor::PasteNodes()
```

Передаёт управление FRigVMEditorBase::PasteNodes без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 159–159

```
159 Вызывает FRigVMEditorBase::PasteNodes()
```

<a id="sym-742750"></a>

## FRigVMLegacyEditor::CanPasteNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 160 · function

```
bool FRigVMLegacyEditor::CanPasteNodes() const
```

Возвращает результат FRigVMEditorBase::CanPasteNodes без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–160

```
160 Возвращает FRigVMEditorBase::CanPasteNodes()
```

<a id="sym-742751"></a>

## FRigVMLegacyEditor::IsNativeParentClassCodeLinkEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 161 · function

```
bool FRigVMLegacyEditor::IsNativeParentClassCodeLinkEnabled() const
```

Возвращает результат FRigVMEditorBase::IsNativeParentClassCodeLinkEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 161–161

```
161 Возвращает FRigVMEditorBase::IsNativeParentClassCodeLinkEnabled()
```

<a id="sym-742752"></a>

## FRigVMLegacyEditor::ReparentBlueprint_IsVisible

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 162 · function

```
bool FRigVMLegacyEditor::ReparentBlueprint_IsVisible() const
```

Возвращает результат FRigVMEditorBase::ReparentBlueprint_IsVisible без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 162–162

```
162 Возвращает FRigVMEditorBase::ReparentBlueprint_IsVisible()
```

<a id="sym-742753"></a>

## FRigVMLegacyEditor::OnSpawnGraphNodeByShortcut

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 163 · function

```
FReply FRigVMLegacyEditor::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

Возвращает результат FRigVMEditorBase::OnSpawnGraphNodeByShortcut с аргументами InChord, InPosition, InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 163–163

```
163 Возвращает FRigVMEditorBase::OnSpawnGraphNodeByShortcut(InChord, InPosition, InGraph)
```

<a id="sym-742754"></a>

## FRigVMLegacyEditor::ShouldLoadBPLibrariesFromAssetRegistry

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 164 · function

```
bool FRigVMLegacyEditor::ShouldLoadBPLibrariesFromAssetRegistry()
```

Возвращает результат FRigVMEditorBase::ShouldLoadBPLibrariesFromAssetRegistry без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 164–164

```
164 Возвращает FRigVMEditorBase::ShouldLoadBPLibrariesFromAssetRegistry()
```

<a id="sym-742755"></a>

## FRigVMLegacyEditor::ShouldOpenGraphByDefault

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 165 · function

```
bool FRigVMLegacyEditor::ShouldOpenGraphByDefault() const
```

Возвращает результат FRigVMEditorBase::ShouldOpenGraphByDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает FRigVMEditorBase::ShouldOpenGraphByDefault()
```

<a id="sym-742756"></a>

## FRigVMLegacyEditor::AddNewFunctionVariant

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 166 · function

```
void FRigVMLegacyEditor::AddNewFunctionVariant(const UEdGraph * InOriginalFunction)
```

Возвращает результат FRigVMEditorBase::AddNewFunctionVariant с аргументами InOriginalFunction. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–166

```
166 Возвращает FRigVMEditorBase::AddNewFunctionVariant(InOriginalFunction)
```

<a id="sym-742757"></a>

## FRigVMLegacyEditor::SelectLocalVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 167 · function

```
bool FRigVMLegacyEditor::SelectLocalVariable(const UEdGraph * Graph,const FName & VariableName)
```

Возвращает результат FRigVMEditorBase::SelectLocalVariable с аргументами Graph, VariableName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 167–167

```
167 Возвращает FRigVMEditorBase::SelectLocalVariable(Graph, VariableName)
```

<a id="sym-742758"></a>

## FRigVMLegacyEditor::OnCreateGraphEditorCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 168 · function

```
void FRigVMLegacyEditor::OnCreateGraphEditorCommands(TSharedPtr<FUICommandList> GraphEditorCommandsList)
```

Возвращает результат FRigVMEditorBase::OnCreateGraphEditorCommands с аргументами GraphEditorCommandsList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–168

```
168 Возвращает FRigVMEditorBase::OnCreateGraphEditorCommands(GraphEditorCommandsList)
```

<a id="sym-742759"></a>

## FRigVMLegacyEditor::Compile

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 169 · function

```
void FRigVMLegacyEditor::Compile()
```

Возвращает результат FRigVMEditorBase::Compile без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–169

```
169 Возвращает FRigVMEditorBase::Compile()
```

<a id="sym-742760"></a>

## FRigVMLegacyEditor::SaveAsset_Execute

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 170 · function

```
void FRigVMLegacyEditor::SaveAsset_Execute()
```

Возвращает результат FRigVMEditorBase::SaveAsset_Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 170–170

```
170 Возвращает FRigVMEditorBase::SaveAsset_Execute()
```

<a id="sym-742761"></a>

## FRigVMLegacyEditor::SaveAssetAs_Execute

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 171 · function

```
void FRigVMLegacyEditor::SaveAssetAs_Execute()
```

Возвращает результат FRigVMEditorBase::SaveAssetAs_Execute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 171–171

```
171 Возвращает FRigVMEditorBase::SaveAssetAs_Execute()
```

<a id="sym-742762"></a>

## FRigVMLegacyEditor::IsInAScriptingMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 172 · function

```
bool FRigVMLegacyEditor::IsInAScriptingMode() const
```

Возвращает результат FRigVMEditorBase::IsInAScriptingMode без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–172

```
172 Возвращает FRigVMEditorBase::IsInAScriptingMode()
```

<a id="sym-742763"></a>

## FRigVMLegacyEditor::NewDocument_OnClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 173 · function

```
void FRigVMLegacyEditor::NewDocument_OnClicked(FBlueprintEditor::ECreatedDocumentType GraphType)
```

AST · строки 173–173

```
173 Возвращает FRigVMEditorBase::OnNewDocumentClicked((FRigVMEditorBase::ECreatedDocumentType)GraphType)
```

<a id="sym-742764"></a>

## FRigVMLegacyEditor::AreEventGraphsAllowed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 174 · function

```
bool FRigVMLegacyEditor::AreEventGraphsAllowed() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 174–174

```
174 Возвращает true
```

<a id="sym-742765"></a>

## FRigVMLegacyEditor::AreMacrosAllowed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 175 · function

```
bool FRigVMLegacyEditor::AreMacrosAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 175–175

```
175 Возвращает false
```

<a id="sym-742766"></a>

## FRigVMLegacyEditor::AreDelegatesAllowed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 176 · function

```
bool FRigVMLegacyEditor::AreDelegatesAllowed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 176–176

```
176 Возвращает false
```

<a id="sym-742767"></a>

## FRigVMLegacyEditor::GetGraphAppearance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 177 · function

```
FGraphAppearanceInfo FRigVMLegacyEditor::GetGraphAppearance(class UEdGraph * InGraph) const
```

Возвращает результат FRigVMEditorBase::GetGraphAppearance с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 177–177

```
177 Возвращает FRigVMEditorBase::GetGraphAppearance(InGraph)
```

<a id="sym-742768"></a>

## FRigVMLegacyEditor::IsEditable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 178 · function

```
bool FRigVMLegacyEditor::IsEditable(UEdGraph * InGraph) const
```

Возвращает результат FRigVMEditorBase::IsEditable с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 178–178

```
178 Возвращает FRigVMEditorBase::IsEditable(InGraph)
```

<a id="sym-742769"></a>

## FRigVMLegacyEditor::IsCompilingEnabled

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 179 · function

```
bool FRigVMLegacyEditor::IsCompilingEnabled() const
```

Возвращает результат FRigVMEditorBase::IsCompilingEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 179–179

```
179 Возвращает FRigVMEditorBase::IsCompilingEnabled()
```

<a id="sym-742770"></a>

## FRigVMLegacyEditor::GetGraphDecorationString

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 180 · function

```
FText FRigVMLegacyEditor::GetGraphDecorationString(UEdGraph * InGraph) const
```

Возвращает результат FRigVMEditorBase::GetGraphDecorationString с аргументами InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 180–180

```
180 Возвращает FRigVMEditorBase::GetGraphDecorationString(InGraph)
```

<a id="sym-742771"></a>

## FRigVMLegacyEditor::OnActiveTabChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 181 · function

```
void FRigVMLegacyEditor::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

Возвращает результат FRigVMEditorBase::OnActiveTabChanged с аргументами PreviouslyActive, NewlyActivated. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 181–181

```
181 Возвращает FRigVMEditorBase::OnActiveTabChanged(PreviouslyActive, NewlyActivated)
```

<a id="sym-742772"></a>

## FRigVMLegacyEditor::OnSelectedNodesChangedImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 182 · function

```
void FRigVMLegacyEditor::OnSelectedNodesChangedImpl(const TSet<class UObject * > & NewSelection)
```

Передаёт управление FRigVMEditorBase::OnSelectedNodesChangedImpl с аргументами NewSelection. Сам вызов записан как отдельная инструкция.

AST · строки 182–182

```
182 Вызывает FRigVMEditorBase::OnSelectedNodesChangedImpl(NewSelection)
```

<a id="sym-742773"></a>

## FRigVMLegacyEditor::OnBlueprintChangedImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 183 · function

```
void FRigVMLegacyEditor::OnBlueprintChangedImpl(UBlueprint * InBlueprint,bool bIsJustBeingCompiled)
```

AST · строки 183–183

```
183 Возвращает FRigVMEditorBase::OnBlueprintChangedImpl(Cast<URigVMBlueprint>(InBlueprint), bIsJustBeingCompiled)
```

<a id="sym-742774"></a>

## FRigVMLegacyEditor::RefreshEditors

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 184 · function

```
void FRigVMLegacyEditor::RefreshEditors(ERefreshBlueprintEditorReason::Type Reason=ERefreshBlueprintEditorReason::UnknownReason)
```

AST · строки 184–184

```
184 Возвращает ForceEditorRefresh((ERefreshRigVMEditorReason::Type)Reason)
```

<a id="sym-742775"></a>

## FRigVMLegacyEditor::FocusInspectorOnGraphSelection

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 185 · function

```
void FRigVMLegacyEditor::FocusInspectorOnGraphSelection(const TSet<class UObject * > & NewSelection,bool bForceRefresh=false)
```

Возвращает результат FRigVMEditorBase::FocusInspectorOnGraphSelection с аргументами NewSelection, bForceRefresh. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–185

```
185 Возвращает FRigVMEditorBase::FocusInspectorOnGraphSelection(NewSelection, bForceRefresh)
```

<a id="sym-742776"></a>

## FRigVMLegacyEditor::NotifyPreChange

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 186 · function

```
void FRigVMLegacyEditor::NotifyPreChange(FProperty * PropertyAboutToChange)
```

Возвращает результат FRigVMEditorBase::NotifyPreChange с аргументами PropertyAboutToChange. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 186–186

```
186 Возвращает FRigVMEditorBase::NotifyPreChange(PropertyAboutToChange)
```

<a id="sym-742777"></a>

## FRigVMLegacyEditor::NotifyPostChange

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 187 · function

```
void FRigVMLegacyEditor::NotifyPostChange(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

Возвращает результат FRigVMEditorBase::NotifyPostChange с аргументами PropertyChangedEvent, PropertyThatChanged. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 187–187

```
187 Возвращает FRigVMEditorBase::NotifyPostChange(PropertyChangedEvent, PropertyThatChanged)
```

<a id="sym-742778"></a>

## FRigVMLegacyEditor::OnFinishedChangingProperties

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 188 · function

```
void FRigVMLegacyEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Возвращает результат FRigVMEditorBase::OnFinishedChangingProperties с аргументами PropertyChangedEvent. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 188–188

```
188 Возвращает FRigVMEditorBase::OnFinishedChangingProperties(PropertyChangedEvent)
```

<a id="sym-742779"></a>

## FRigVMLegacyEditor::GetStatId

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 189 · function

```
TStatId FRigVMLegacyEditor::GetStatId() const
```

Возвращает результат FRigVMEditorBase::GetStatId без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 189–189

```
189 Возвращает FRigVMEditorBase::GetStatId()
```

<a id="sym-742780"></a>

## FRigVMLegacyEditor::GetToolkitFName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 190 · function

```
FName FRigVMLegacyEditor::GetToolkitFName() const
```

Возвращает результат FRigVMEditorBase::GetToolkitFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 190–190

```
190 Возвращает FRigVMEditorBase::GetToolkitFName()
```

<a id="sym-742781"></a>

## FRigVMLegacyEditor::GetToolkitContextFName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 191 · function

```
FName FRigVMLegacyEditor::GetToolkitContextFName() const
```

Возвращает результат FRigVMEditorBase::GetToolkitContextFName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает FRigVMEditorBase::GetToolkitContextFName()
```

<a id="sym-742782"></a>

## FRigVMLegacyEditor::GetBaseToolkitName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 192 · function

```
FText FRigVMLegacyEditor::GetBaseToolkitName() const
```

Возвращает результат FRigVMEditorBase::GetBaseToolkitName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 192–192

```
192 Возвращает FRigVMEditorBase::GetBaseToolkitName()
```

<a id="sym-742783"></a>

## FRigVMLegacyEditor::GetToolkitToolTipText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 193 · function

```
FText FRigVMLegacyEditor::GetToolkitToolTipText() const
```

Возвращает результат FRigVMEditorBase::GetToolkitToolTipText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 193–193

```
193 Возвращает FRigVMEditorBase::GetToolkitToolTipText()
```

<a id="sym-742784"></a>

## FRigVMLegacyEditor::GetWorldCentricTabPrefix

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 194 · function

```
FString FRigVMLegacyEditor::GetWorldCentricTabPrefix() const
```

Возвращает результат FRigVMEditorBase::GetWorldCentricTabPrefix без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 194–194

```
194 Возвращает FRigVMEditorBase::GetWorldCentricTabPrefix()
```

<a id="sym-742785"></a>

## FRigVMLegacyEditor::GetWorldCentricTabColorScale

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 195 · function

```
FLinearColor FRigVMLegacyEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FRigVMEditorBase::GetWorldCentricTabColorScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 195–195

```
195 Возвращает FRigVMEditorBase::GetWorldCentricTabColorScale()
```

<a id="sym-742786"></a>

## FRigVMLegacyEditor::OnStartWatchingPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 196 · function

```
void FRigVMLegacyEditor::OnStartWatchingPin()
```

Передаёт управление FRigVMEditorBase::OnStartWatchingPin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–196

```
196 Вызывает FRigVMEditorBase::OnStartWatchingPin()
```

<a id="sym-742787"></a>

## FRigVMLegacyEditor::CanStartWatchingPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 197 · function

```
bool FRigVMLegacyEditor::CanStartWatchingPin() const
```

Возвращает результат FRigVMEditorBase::CanStartWatchingPin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 197–197

```
197 Возвращает FRigVMEditorBase::CanStartWatchingPin()
```

<a id="sym-742788"></a>

## FRigVMLegacyEditor::OnStopWatchingPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 198 · function

```
void FRigVMLegacyEditor::OnStopWatchingPin()
```

Передаёт управление FRigVMEditorBase::OnStopWatchingPin без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 198–198

```
198 Вызывает FRigVMEditorBase::OnStopWatchingPin()
```

<a id="sym-742789"></a>

## FRigVMLegacyEditor::CanStopWatchingPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 199 · function

```
bool FRigVMLegacyEditor::CanStopWatchingPin() const
```

Возвращает результат FRigVMEditorBase::CanStopWatchingPin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает FRigVMEditorBase::CanStopWatchingPin()
```

<a id="sym-742790"></a>

## FRigVMLegacyEditor::OnCreateComment

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 200 · function

```
void FRigVMLegacyEditor::OnCreateComment()
```

Передаёт управление FRigVMEditorBase::OnCreateComment без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 200–200

```
200 Вызывает FRigVMEditorBase::OnCreateComment()
```

<a id="sym-742791"></a>

## FRigVMLegacyEditor::GetCustomDebugObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 201 · prototype

```
void FRigVMLegacyEditor::GetCustomDebugObjects(TArray<FCustomDebugObject> & DebugList) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740459)

<a id="sym-742792"></a>

## FRigVMLegacyEditor::OnlyShowCustomDebugObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 202 · function

```
bool FRigVMLegacyEditor::OnlyShowCustomDebugObjects() const
```

Возвращает результат FRigVMEditorBase::OnlyShowCustomDebugObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает FRigVMEditorBase::OnlyShowCustomDebugObjects()
```

<a id="sym-742793"></a>

## FRigVMLegacyEditor::HandleSetObjectBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 203 · function

```
void FRigVMLegacyEditor::HandleSetObjectBeingDebugged(UObject * InObject)
```

Передаёт управление FRigVMEditorBase::HandleSetObjectBeingDebugged с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 203–203

```
203 Вызывает FRigVMEditorBase::HandleSetObjectBeingDebugged(InObject)
```

<a id="sym-742794"></a>

## FRigVMLegacyEditor::OnActionMatchesName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 204 · function

```
bool FRigVMLegacyEditor::OnActionMatchesName(FEdGraphSchemaAction * InAction,const FName & InName) const
```

Возвращает результат FRigVMEditorBase::OnActionMatchesName с аргументами InAction, InName. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 204–204

```
204 Возвращает FRigVMEditorBase::OnActionMatchesName(InAction, InName)
```

<a id="sym-742795"></a>

## FRigVMLegacyEditor::BringToolkitToFront

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 207 · function

```
void FRigVMLegacyEditor::BringToolkitToFront()
```

Передаёт управление FRigVMEditorBase::BringToolkitToFront без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 207–207

```
207 Вызывает FRigVMEditorBase::BringToolkitToFront()
```

<a id="sym-742796"></a>

## FRigVMLegacyEditor::GetNotifyHook

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditor.h, строка 209 · function

```
FNotifyHook * FRigVMLegacyEditor::GetNotifyHook()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 209–209

```
209 Возвращает this
```

<a id="sym-742797"></a>

## FRigVMLegacyEditorMode::FRigVMLegacyEditorMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditorMode.h, строка 18 · prototype

```
FRigVMLegacyEditorMode::FRigVMLegacyEditorMode(const TSharedRef<FRigVMLegacyEditor> & InRigVMEditor)
```

[Разбор связанной реализации](symbols-0741.md#sym-740473)

<a id="sym-742798"></a>

## FRigVMLegacyEditorMode::RegisterTabFactories

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLegacyEditorMode.h, строка 21 · prototype

```
void FRigVMLegacyEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0741.md#sym-740474)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-742799"></a>

## FRigVMLocalVariableDetailCustomization::FRigVMLocalVariableDetailCustomization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLocalVariableDetailCustomization.h, строка 24 · function

```
FRigVMLocalVariableDetailCustomization::FRigVMLocalVariableDetailCustomization()
```

AST · строки 24–28

```
25 Инициализирует — : GraphBeingCustomized(nullptr) , BlueprintBeingCustomized(nullptr) , NameValidator((const FRigVMEditorAssetInterfacePtr)nullptr, nullptr, NAME_None)
28 Пустое тело функции.
```

<a id="sym-742800"></a>

## FRigVMLocalVariableDetailCustomization::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLocalVariableDetailCustomization.h, строка 34 · function

```
TSharedRef<IDetailCustomization> FRigVMLocalVariableDetailCustomization::MakeInstance()
```

Возвращает результат MakeShareable с аргументами new FRigVMLocalVariableDetailCustomization. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–37

```
36 Возвращает MakeShareable(new FRigVMLocalVariableDetailCustomization)
```

<a id="sym-742801"></a>

## FRigVMLocalVariableDetailCustomization::CustomizeDetails

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLocalVariableDetailCustomization.h, строка 40 · prototype

```
UE_API void FRigVMLocalVariableDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740475)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-742802"></a>

## FRigVMLocalVariableDetailCustomization::GetName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLocalVariableDetailCustomization.h, строка 58 · prototype

```
UE_API FText FRigVMLocalVariableDetailCustomization::GetName() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740477)

<a id="sym-742803"></a>

## FRigVMLocalVariableDetailCustomization::SetName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLocalVariableDetailCustomization.h, строка 59 · prototype

```
UE_API void FRigVMLocalVariableDetailCustomization::SetName(const FText & InNewText,ETextCommit::Type InCommitType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740478)

<a id="sym-742804"></a>

## FRigVMLocalVariableDetailCustomization::OnVerifyNameChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLocalVariableDetailCustomization.h, строка 60 · prototype

```
UE_API bool FRigVMLocalVariableDetailCustomization::OnVerifyNameChanged(const FText & InText,FText & OutErrorMessage)
```

[Разбор связанной реализации](symbols-0741.md#sym-740479)

<a id="sym-742805"></a>

## FRigVMLocalVariableDetailCustomization::OnGetPinInfo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLocalVariableDetailCustomization.h, строка 62 · prototype

```
UE_API FEdGraphPinType FRigVMLocalVariableDetailCustomization::OnGetPinInfo() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740480)

<a id="sym-742806"></a>

## FRigVMLocalVariableDetailCustomization::HandlePinInfoChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLocalVariableDetailCustomization.h, строка 63 · prototype

```
UE_API void FRigVMLocalVariableDetailCustomization::HandlePinInfoChanged(const FEdGraphPinType & PinType)
```

[Разбор связанной реализации](symbols-0741.md#sym-740481)

<a id="sym-742807"></a>

## FRigVMLocalVariableDetailCustomization::HandleBoolDefaultValueIsChecked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLocalVariableDetailCustomization.h, строка 65 · prototype

```
UE_API ECheckBoxState FRigVMLocalVariableDetailCustomization::HandleBoolDefaultValueIsChecked() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740482)

<a id="sym-742808"></a>

## FRigVMLocalVariableDetailCustomization::OnBoolDefaultValueChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMLocalVariableDetailCustomization.h, строка 66 · prototype

```
UE_API void FRigVMLocalVariableDetailCustomization::OnBoolDefaultValueChanged(ECheckBoxState InCheckBoxState)
```

[Разбор связанной реализации](symbols-0741.md#sym-740483)

<a id="sym-742809"></a>

## FRigVMMinimalEnvironment::FRigVMMinimalEnvironment

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 18 · prototype

```
UE_API FRigVMMinimalEnvironment::FRigVMMinimalEnvironment(const IRigVMAssetInterface * InAssetInterface=nullptr)
```

[Разбор связанной реализации](symbols-0741.md#sym-740484)

<a id="sym-742810"></a>

## FRigVMMinimalEnvironment::FRigVMMinimalEnvironment

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 19 · prototype

```
UE_API FRigVMMinimalEnvironment::FRigVMMinimalEnvironment(IRigVMClientHost * InRigVMClientHost,UObject * InAssetObject)
```

[Разбор связанной реализации](symbols-0741.md#sym-740485)

<a id="sym-742811"></a>

## FRigVMMinimalEnvironment::GetModel

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 21 · prototype

```
UE_API URigVMGraph * FRigVMMinimalEnvironment::GetModel() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740487)

<a id="sym-742812"></a>

## FRigVMMinimalEnvironment::GetController

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 22 · prototype

```
UE_API URigVMController * FRigVMMinimalEnvironment::GetController() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740488)

<a id="sym-742813"></a>

## FRigVMMinimalEnvironment::GetNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 23 · prototype

```
UE_API URigVMNode * FRigVMMinimalEnvironment::GetNode() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740489)

<a id="sym-742814"></a>

## FRigVMMinimalEnvironment::GetEdGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 24 · prototype

```
UE_API URigVMEdGraph * FRigVMMinimalEnvironment::GetEdGraph() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740495)

<a id="sym-742815"></a>

## FRigVMMinimalEnvironment::GetEdGraphNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 25 · prototype

```
UE_API URigVMEdGraphNode * FRigVMMinimalEnvironment::GetEdGraphNode() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740496)

<a id="sym-742816"></a>

## FRigVMMinimalEnvironment::SetSchemata

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 27 · prototype

```
UE_API void FRigVMMinimalEnvironment::SetSchemata(const IRigVMAssetInterface * InAssetInterface)
```

[Разбор связанной реализации](symbols-0741.md#sym-740497)

<a id="sym-742817"></a>

## FRigVMMinimalEnvironment::SetSchemata

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 28 · prototype

```
UE_API void FRigVMMinimalEnvironment::SetSchemata(const IRigVMClientHost * InRigVMClientHost,const UObject * InAssetObject)
```

[Разбор связанной реализации](symbols-0741.md#sym-740498)

<a id="sym-742818"></a>

## FRigVMMinimalEnvironment::SetNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 29 · prototype

```
UE_API void FRigVMMinimalEnvironment::SetNode(URigVMNode * InModelNode)
```

[Разбор связанной реализации](symbols-0741.md#sym-740490)

<a id="sym-742819"></a>

## FRigVMMinimalEnvironment::SetFunctionReference

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 30 · prototype

```
UE_API URigVMNode * FRigVMMinimalEnvironment::SetFunctionReference(URigVMLibraryNode * InFunctionDefinition,const FString & InNodeName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740491)

<a id="sym-742820"></a>

## FRigVMMinimalEnvironment::SetEmptyCollapseNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 31 · prototype

```
UE_API URigVMNode * FRigVMMinimalEnvironment::SetEmptyCollapseNode(URigVMCollapseNode * InSourceCollapseNode,const FString & InNodeName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740492)

<a id="sym-742821"></a>

## FRigVMMinimalEnvironment::SetFunctionNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 32 · prototype

```
UE_API void FRigVMMinimalEnvironment::SetFunctionNode(const FRigVMGraphFunctionIdentifier & InIdentifier)
```

[Разбор связанной реализации](symbols-0741.md#sym-740494)

<a id="sym-742822"></a>

## FRigVMMinimalEnvironment::OnChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 34 · prototype

```
UE_API FSimpleDelegate & FRigVMMinimalEnvironment::OnChanged()
```

[Разбор связанной реализации](symbols-0741.md#sym-740499)

<a id="sym-742823"></a>

## FRigVMMinimalEnvironment::Tick_GameThead

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 35 · prototype

```
UE_API void FRigVMMinimalEnvironment::Tick_GameThead(float InDeltaTime)
```

[Разбор связанной реализации](symbols-0741.md#sym-740500)

<a id="sym-742824"></a>

## FRigVMMinimalEnvironment::SynchronizeCollapseNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 37 · prototype

```
UE_API void FRigVMMinimalEnvironment::SynchronizeCollapseNode(URigVMCollapseNode * InSource)
```

[Разбор связанной реализации](symbols-0741.md#sym-740493)

<a id="sym-742825"></a>

## FRigVMMinimalEnvironment::HandleModified

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 40 · prototype

```
UE_API void FRigVMMinimalEnvironment::HandleModified(ERigVMGraphNotifType InNotification,URigVMGraph * InGraph,UObject * InSubject)
```

[Разбор связанной реализации](symbols-0741.md#sym-740501)

<a id="sym-742826"></a>

## FRigVMMinimalEnvironment::InitGraphData

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMMinimalEnvironment.h, строка 41 · prototype

```
void FRigVMMinimalEnvironment::InitGraphData(UObject * InOuter)
```

[Разбор связанной реализации](symbols-0741.md#sym-740486)

<a id="sym-742827"></a>

## FRigVMNewEditorTabs::CompilerResultsID

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 18 · prototype

```
UE_API const FName FRigVMNewEditorTabs::CompilerResultsID()
```

Комментарий исходника

```
Tab identifiers
```

<a id="sym-742828"></a>

## FRigVMNewEditor::FRigVMNewEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 24 · prototype

```
UE_API FRigVMNewEditor::FRigVMNewEditor()
```

[Разбор связанной реализации](symbols-0741.md#sym-740514)

<a id="sym-742829"></a>

## FRigVMNewEditor::OnClose

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 25 · prototype

```
UE_API void FRigVMNewEditor::OnClose()
```

[Разбор связанной реализации](symbols-0741.md#sym-740515)

<a id="sym-742830"></a>

## FRigVMNewEditor::SharedRef

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 27 · function

```
TSharedRef<IRigVMEditor> FRigVMNewEditor::SharedRef()
```

AST · строки 27–27

```
27 Возвращает StaticCastSharedRef<IRigVMEditor>(SharedThis(this))
```

<a id="sym-742831"></a>

## FRigVMNewEditor::SharedRef

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 28 · function

```
TSharedRef<const IRigVMEditor> FRigVMNewEditor::SharedRef() const
```

AST · строки 28–28

```
28 Возвращает StaticCastSharedRef<const IRigVMEditor>(SharedThis(this))
```

<a id="sym-742832"></a>

## FRigVMNewEditor::GetHostingApp

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 30 · function

```
TSharedPtr<FAssetEditorToolkit> FRigVMNewEditor::GetHostingApp()
```

Возвращает результат AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–30

```
30 Возвращает AsShared()
```

<a id="sym-742833"></a>

## FRigVMNewEditor::GetHostingApp

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 31 · function

```
const TSharedPtr<FAssetEditorToolkit> FRigVMNewEditor::GetHostingApp() const
```

AST · строки 31–31

```
31 Возвращает ConstCastSharedRef<FAssetEditorToolkit>(AsShared())
```

<a id="sym-742834"></a>

## FRigVMNewEditor::InitAssetEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 34 · prototype

```
UE_API void FRigVMNewEditor::InitAssetEditor(const EToolkitMode::Type Mode,const TSharedPtr<IToolkitHost> & InitToolkitHost,const FName AppIdentifier,const TSharedRef<FTabManager::FLayout> & StandaloneDefaultLayout,const bool bCreateDefaultStandaloneMenu,const bool bCreateDefaultToolbar,const TArray<UObject * > & ObjectsToEdit,const bool bInIsToolbarFocusable,const bool bInUseSmallToolbarIcons,const TOptional<EAssetOpenMethod> & InOpenMethod)
```

[Разбор связанной реализации](symbols-0741.md#sym-740516)

<a id="sym-742835"></a>

## FRigVMNewEditor::CreateEditorToolbar

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 35 · function

```
void FRigVMNewEditor::CreateEditorToolbar()
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-742836"></a>

## FRigVMNewEditor::CommonInitialization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 36 · prototype

```
UE_API void FRigVMNewEditor::CommonInitialization(const TArray<FRigVMEditorAssetInterfacePtr> & InitBlueprints,bool bShouldOpenInDefaultsMode)
```

[Разбор связанной реализации](symbols-0741.md#sym-740519)

<a id="sym-742837"></a>

## FRigVMNewEditor::OnBlueprintChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 37 · prototype

```
UE_API void FRigVMNewEditor::OnBlueprintChanged(UObject * InBlueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740522)

<a id="sym-742838"></a>

## FRigVMNewEditor::GetDocumentManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 38 · function

```
TSharedPtr<FDocumentTracker> FRigVMNewEditor::GetDocumentManager() const
```

AST · строки 38–38

```
38 Возвращает DocumentManager
```

<a id="sym-742839"></a>

## FRigVMNewEditor::AddApplicationMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 39 · function

```
void FRigVMNewEditor::AddApplicationMode(FName ModeName,TSharedRef<FApplicationMode> Mode)
```

Передаёт управление FWorkflowCentricApplication::AddApplicationMode с аргументами ModeName, Mode. Сам вызов записан как отдельная инструкция.

AST · строки 39–39

```
39 Вызывает FWorkflowCentricApplication::AddApplicationMode(ModeName, Mode)
```

<a id="sym-742840"></a>

## FRigVMNewEditor::RegenerateMenusAndToolbars

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 40 · function

```
void FRigVMNewEditor::RegenerateMenusAndToolbars()
```

Передаёт управление FWorkflowCentricApplication::RegenerateMenusAndToolbars без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 40–40

```
40 Вызывает FWorkflowCentricApplication::RegenerateMenusAndToolbars()
```

<a id="sym-742841"></a>

## FRigVMNewEditor::SetCurrentMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 41 · prototype

```
UE_API void FRigVMNewEditor::SetCurrentMode(FName NewMode)
```

[Разбор связанной реализации](symbols-0741.md#sym-740524)

<a id="sym-742842"></a>

## FRigVMNewEditor::GetToolkitEditorModeManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 42 · function

```
FEditorModeTools & FRigVMNewEditor::GetToolkitEditorModeManager() const
```

Возвращает результат FWorkflowCentricApplication::GetEditorModeManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 42–42

```
42 Возвращает FWorkflowCentricApplication::GetEditorModeManager()
```

<a id="sym-742843"></a>

## FRigVMNewEditor::PostLayoutBlueprintEditorInitialization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 43 · prototype

```
UE_API void FRigVMNewEditor::PostLayoutBlueprintEditorInitialization()
```

[Разбор связанной реализации](symbols-0741.md#sym-740525)

<a id="sym-742844"></a>

## FRigVMNewEditor::OpenGraphAndBringToFront

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 44 · prototype

```
UE_API TSharedPtr<SGraphEditor> FRigVMNewEditor::OpenGraphAndBringToFront(UEdGraph * Graph,bool bSetFocus=true)
```

[Разбор связанной реализации](symbols-0741.md#sym-740526)

<a id="sym-742845"></a>

## FRigVMNewEditor::FindOpenTabsContainingDocument

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 45 · prototype

```
UE_API bool FRigVMNewEditor::FindOpenTabsContainingDocument(const UObject * DocumentID,TArray<TSharedPtr<SDockTab>> & Results)
```

[Разбор связанной реализации](symbols-0741.md#sym-740527)

<a id="sym-742846"></a>

## FRigVMNewEditor::OpenDocument

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 46 · prototype

```
UE_API TSharedPtr<SDockTab> FRigVMNewEditor::OpenDocument(const UObject * DocumentID,FDocumentTracker::EOpenDocumentCause Cause)
```

[Разбор связанной реализации](symbols-0741.md#sym-740528)

<a id="sym-742847"></a>

## FRigVMNewEditor::CloseDocumentTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 47 · prototype

```
UE_API void FRigVMNewEditor::CloseDocumentTab(const UObject * DocumentID)
```

[Разбор связанной реализации](symbols-0741.md#sym-740529)

<a id="sym-742848"></a>

## FRigVMNewEditor::GetTabManager

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 48 · function

```
TSharedPtr<FTabManager> FRigVMNewEditor::GetTabManager()
```

Возвращает результат FWorkflowCentricApplication::GetTabManager без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает FWorkflowCentricApplication::GetTabManager()
```

<a id="sym-742849"></a>

## FRigVMNewEditor::GetRigVMInspector

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 50 · function

```
TSharedPtr<SRigVMDetailsInspector> FRigVMNewEditor::GetRigVMInspector() const
```

AST · строки 50–50

```
50 Возвращает Inspector.IsValid() ? Inspector.ToSharedRef().ToSharedPtr() : nullptr
```

<a id="sym-742850"></a>

## FRigVMNewEditor::SetInspector

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 51 · function

```
void FRigVMNewEditor::SetInspector(TSharedPtr<SRigVMDetailsInspector> InWidget)
```

Выполняет присваивание Inspector из InWidget. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в Inspector значение InWidget
```

<a id="sym-742851"></a>

## FRigVMNewEditor::GetCompilerResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 53 · prototype

```
TSharedRef<SWidget> FRigVMNewEditor::GetCompilerResults() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740568)

<a id="sym-742852"></a>

## FRigVMNewEditor::GetFindResults

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 54 · function

```
TSharedRef<SRigVMFindReferences> FRigVMNewEditor::GetFindResults() const
```

Возвращает результат FindResults.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–54

```
54 Возвращает FindResults.ToSharedRef()
```

<a id="sym-742853"></a>

## FRigVMNewEditor::JumpToHyperlink

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 55 · prototype

```
UE_API void FRigVMNewEditor::JumpToHyperlink(const UObject * ObjectReference,bool bRequestRename)
```

[Разбор связанной реализации](symbols-0741.md#sym-740569)

<a id="sym-742854"></a>

## FRigVMNewEditor::GetCompilerResultsListing

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 57 · function

```
TSharedPtr<IMessageLogListing> FRigVMNewEditor::GetCompilerResultsListing()
```

AST · строки 57–57

```
57 Возвращает CompilerResultsListing
```

<a id="sym-742855"></a>

## FRigVMNewEditor::CreateEditorMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 58 · prototype

```
UE_API TSharedPtr<FApplicationMode> FRigVMNewEditor::CreateEditorMode()
```

[Разбор связанной реализации](symbols-0741.md#sym-740530)

<a id="sym-742856"></a>

## FRigVMNewEditor::GetEditorAppName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 59 · prototype

```
UE_API const FName FRigVMNewEditor::GetEditorAppName() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740531)

<a id="sym-742857"></a>

## FRigVMNewEditor::GetToolkitName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 60 · prototype

```
UE_API FText FRigVMNewEditor::GetToolkitName() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740532)

<a id="sym-742858"></a>

## FRigVMNewEditor::GetToolkitToolTipText

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 61 · prototype

```
UE_API FText FRigVMNewEditor::GetToolkitToolTipText() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740533)

<a id="sym-742859"></a>

## FRigVMNewEditor::GetEditingBlueprints

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 62 · function

```
const TArray<UObject * > & FRigVMNewEditor::GetEditingBlueprints() const
```

Возвращает результат FWorkflowCentricApplication::GetEditingObjects без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 62–62

```
62 Возвращает FWorkflowCentricApplication::GetEditingObjects()
```

<a id="sym-742860"></a>

## FRigVMNewEditor::GetToolkitHost

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 63 · function

```
const TSharedRef<IToolkitHost> FRigVMNewEditor::GetToolkitHost() const
```

Возвращает результат FWorkflowCentricApplication::GetToolkitHost без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–63

```
63 Возвращает FWorkflowCentricApplication::GetToolkitHost()
```

<a id="sym-742861"></a>

## FRigVMNewEditor::IsHosted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 64 · function

```
bool FRigVMNewEditor::IsHosted() const
```

Возвращает результат FWorkflowCentricApplication::IsHosted без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает FWorkflowCentricApplication::IsHosted()
```

<a id="sym-742862"></a>

## FRigVMNewEditor::BringToolkitToFrontImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 65 · function

```
void FRigVMNewEditor::BringToolkitToFrontImpl()
```

Передаёт управление FWorkflowCentricApplication::BringToolkitToFront без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 65–65

```
65 Вызывает FWorkflowCentricApplication::BringToolkitToFront()
```

<a id="sym-742863"></a>

## FRigVMNewEditor::InitToolMenuContext

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 66 · prototype

```
UE_API void FRigVMNewEditor::InitToolMenuContext(FToolMenuContext & MenuContext)
```

[Разбор связанной реализации](symbols-0741.md#sym-740560)

<a id="sym-742864"></a>

## FRigVMNewEditor::GetToolkitCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 67 · function

```
TSharedRef<FUICommandList> FRigVMNewEditor::GetToolkitCommands()
```

AST · строки 67–67

```
67 Возвращает ToolkitCommands
```

<a id="sym-742865"></a>

## FRigVMNewEditor::GetFocusedGraphEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 68 · function

```
TWeakPtr<SGraphEditor> FRigVMNewEditor::GetFocusedGraphEditor()
```

AST · строки 68–68

```
68 Возвращает FocusedGraphEdPtr
```

<a id="sym-742866"></a>

## FRigVMNewEditor::GetGraphEditorTabFactory

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 69 · function

```
TWeakPtr<FDocumentTabFactory> FRigVMNewEditor::GetGraphEditorTabFactory() const
```

AST · строки 69–69

```
69 Возвращает GraphEditorTabFactoryPtr
```

<a id="sym-742867"></a>

## FRigVMNewEditor::TransactionObjectAffectsBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 70 · prototype

```
UE_API bool FRigVMNewEditor::TransactionObjectAffectsBlueprint(UObject * InTransactedObject)
```

[Разбор связанной реализации](symbols-0741.md#sym-740561)

<a id="sym-742868"></a>

## FRigVMNewEditor::GetLastPinTypeUsed

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 71 · prototype

```
UE_API FEdGraphPinType FRigVMNewEditor::GetLastPinTypeUsed()
```

[Разбор связанной реализации](symbols-0741.md#sym-740562)

<a id="sym-742869"></a>

## FRigVMNewEditor::LogSimpleMessage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 72 · prototype

```
UE_API void FRigVMNewEditor::LogSimpleMessage(const FText & MessageText)
```

[Разбор связанной реализации](symbols-0741.md#sym-740563)

<a id="sym-742870"></a>

## FRigVMNewEditor::RenameNewlyAddedAction

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 73 · prototype

```
UE_API void FRigVMNewEditor::RenameNewlyAddedAction(FName InActionName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740564)

<a id="sym-742871"></a>

## FRigVMNewEditor::GetSelectedNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 74 · prototype

```
UE_API FGraphPanelSelectionSet FRigVMNewEditor::GetSelectedNodes() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740565)

<a id="sym-742872"></a>

## FRigVMNewEditor::SetUISelectionState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 75 · prototype

```
UE_API void FRigVMNewEditor::SetUISelectionState(FName SelectionOwner)
```

[Разбор связанной реализации](symbols-0741.md#sym-740566)

<a id="sym-742873"></a>

## FRigVMNewEditor::AnalyticsTrackNodeEvent

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 76 · prototype

```
UE_API void FRigVMNewEditor::AnalyticsTrackNodeEvent(IRigVMEditorAssetInterface * Blueprint,UEdGraphNode * GraphNode,bool bNodeDelete) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740567)

<a id="sym-742874"></a>

## FRigVMNewEditor::PostUndo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 77 · prototype

```
UE_API void FRigVMNewEditor::PostUndo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0741.md#sym-740570)

<a id="sym-742875"></a>

## FRigVMNewEditor::PostRedo

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 78 · prototype

```
UE_API void FRigVMNewEditor::PostRedo(bool bSuccess)
```

[Разбор связанной реализации](symbols-0741.md#sym-740571)

<a id="sym-742876"></a>

## FRigVMNewEditor::GetCurrentlySelectedPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 79 · prototype

```
UE_API UEdGraphPin * FRigVMNewEditor::GetCurrentlySelectedPin() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740572)

<a id="sym-742877"></a>

## FRigVMNewEditor::CreateDefaultCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 80 · prototype

```
UE_API void FRigVMNewEditor::CreateDefaultCommands()
```

[Разбор связанной реализации](symbols-0741.md#sym-740579)

<a id="sym-742878"></a>

## FRigVMNewEditor::CreateGraphEditorWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 81 · prototype

```
UE_API TSharedRef<SGraphEditor> FRigVMNewEditor::CreateGraphEditorWidget(TSharedRef<FTabInfo> InTabInfo,UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0741.md#sym-740580)

<a id="sym-742879"></a>

## FRigVMNewEditor::CompileImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 82 · prototype

```
UE_API void FRigVMNewEditor::CompileImpl()
```

[Разбор связанной реализации](symbols-0741.md#sym-740582)

<a id="sym-742880"></a>

## FRigVMNewEditor::SaveAsset_Execute_Impl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 83 · function

```
void FRigVMNewEditor::SaveAsset_Execute_Impl()
```

Передаёт управление FWorkflowCentricApplication::SaveAsset_Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 83–83

```
83 Вызывает FWorkflowCentricApplication::SaveAsset_Execute()
```

<a id="sym-742881"></a>

## FRigVMNewEditor::SaveAssetAs_Execute_Impl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 84 · function

```
void FRigVMNewEditor::SaveAssetAs_Execute_Impl()
```

Передаёт управление FWorkflowCentricApplication::SaveAssetAs_Execute без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает FWorkflowCentricApplication::SaveAssetAs_Execute()
```

<a id="sym-742882"></a>

## FRigVMNewEditor::IsGraphInCurrentBlueprint

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 85 · prototype

```
UE_API bool FRigVMNewEditor::IsGraphInCurrentBlueprint(const UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740583)

<a id="sym-742883"></a>

## FRigVMNewEditor::IsEditableImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 86 · prototype

```
UE_API bool FRigVMNewEditor::IsEditableImpl(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740584)

<a id="sym-742884"></a>

## FRigVMNewEditor::GetFocusedGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 87 · prototype

```
UE_API UEdGraph * FRigVMNewEditor::GetFocusedGraph() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740585)

<a id="sym-742885"></a>

## FRigVMNewEditor::JumpToNode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 88 · prototype

```
UE_API void FRigVMNewEditor::JumpToNode(const UEdGraphNode * Node,bool bRequestRename)
```

[Разбор связанной реализации](symbols-0741.md#sym-740586)

<a id="sym-742886"></a>

## FRigVMNewEditor::JumpToPin

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 89 · prototype

```
UE_API void FRigVMNewEditor::JumpToPin(const UEdGraphPin * Pin)
```

[Разбор связанной реализации](symbols-0741.md#sym-740587)

<a id="sym-742887"></a>

## FRigVMNewEditor::AddToolbarExtender

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 90 · function

```
void FRigVMNewEditor::AddToolbarExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление FWorkflowCentricApplication::AddToolbarExtender с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 90–90

```
90 Вызывает FWorkflowCentricApplication::AddToolbarExtender(Extender)
```

<a id="sym-742888"></a>

## FRigVMNewEditor::RemoveToolbarExtender

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 91 · function

```
void FRigVMNewEditor::RemoveToolbarExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление FWorkflowCentricApplication::RemoveToolbarExtender с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 91–91

```
91 Вызывает FWorkflowCentricApplication::RemoveToolbarExtender(Extender)
```

<a id="sym-742889"></a>

## FRigVMNewEditor::AddMenuExtender

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 92 · function

```
void FRigVMNewEditor::AddMenuExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление FWorkflowCentricApplication::AddMenuExtender с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает FWorkflowCentricApplication::AddMenuExtender(Extender)
```

<a id="sym-742890"></a>

## FRigVMNewEditor::RemoveMenuExtender

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 93 · function

```
void FRigVMNewEditor::RemoveMenuExtender(TSharedPtr<FExtender> Extender)
```

Передаёт управление FWorkflowCentricApplication::RemoveMenuExtender с аргументами Extender. Сам вызов записан как отдельная инструкция.

AST · строки 93–93

```
93 Вызывает FWorkflowCentricApplication::RemoveMenuExtender(Extender)
```

<a id="sym-742891"></a>

## FRigVMNewEditor::OnBlueprintChangedInnerImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 94 · prototype

```
UE_API void FRigVMNewEditor::OnBlueprintChangedInnerImpl(IRigVMEditorAssetInterface * InBlueprint,bool bIsJustBeingCompiled)
```

[Разбор связанной реализации](symbols-0741.md#sym-740588)

<a id="sym-742892"></a>

## FRigVMNewEditor::RefreshEditorsImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 95 · prototype

```
UE_API void FRigVMNewEditor::RefreshEditorsImpl(ERefreshRigVMEditorReason::Type Reason)
```

[Разбор связанной реализации](symbols-0741.md#sym-740589)

<a id="sym-742893"></a>

## FRigVMNewEditor::SetupGraphEditorEventsImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 96 · prototype

```
UE_API void FRigVMNewEditor::SetupGraphEditorEventsImpl(UEdGraph * InGraph,SGraphEditor::FGraphEditorEvents & InEvents)
```

[Разбор связанной реализации](symbols-0741.md#sym-740590)

<a id="sym-742894"></a>

## FRigVMNewEditor::HandleGraphCanvasDoubleClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 99 · prototype

```
UE_API void FRigVMNewEditor::HandleGraphCanvasDoubleClicked(UEdGraph * InGraph)
```

[Разбор связанной реализации](symbols-0741.md#sym-740591)

Комментарий исходника

```
Called when the graph canvas was double clicked
```

<a id="sym-742895"></a>

## FRigVMNewEditor::OnClosedActionMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 100 · prototype

```
UE_API void FRigVMNewEditor::OnClosedActionMenu(UEdGraph * InEdGraph) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740595)

<a id="sym-742896"></a>

## FRigVMNewEditor::OnCreateGraphActionMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 101 · prototype

```
UE_API FActionMenuContent FRigVMNewEditor::OnCreateGraphActionMenu(UEdGraph * InGraph,const FVector2f & InNodePosition,const TArray<UEdGraphPin * > & InDraggedPins,bool bAutoExpand,SGraphEditor::FActionMenuClosed InOnMenuClosed)
```

[Разбор связанной реализации](symbols-0741.md#sym-740596)

<a id="sym-742897"></a>

## FRigVMNewEditor::AddReferencedObjectsImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 102 · prototype

```
UE_API void FRigVMNewEditor::AddReferencedObjectsImpl(FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0741.md#sym-740597)

<a id="sym-742898"></a>

## FRigVMNewEditor::IsSectionVisible

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 103 · prototype

```
UE_API bool FRigVMNewEditor::IsSectionVisible(RigVMNodeSectionID::Type InSectionID) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740598)

<a id="sym-742899"></a>

## FRigVMNewEditor::NewDocument_IsVisibleForType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 104 · prototype

```
UE_API bool FRigVMNewEditor::NewDocument_IsVisibleForType(ECreatedDocumentType GraphType) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740599)

<a id="sym-742900"></a>

## FRigVMNewEditor::GetGraphAppearanceImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 105 · prototype

```
UE_API FGraphAppearanceInfo FRigVMNewEditor::GetGraphAppearanceImpl(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740600)

<a id="sym-742901"></a>

## FRigVMNewEditor::NotifyPreChangeImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 106 · prototype

```
UE_API void FRigVMNewEditor::NotifyPreChangeImpl(FProperty * PropertyAboutToChange)
```

[Разбор связанной реализации](symbols-0741.md#sym-740601)

<a id="sym-742902"></a>

## FRigVMNewEditor::NotifyPostChangeImpl

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 107 · prototype

```
UE_API void FRigVMNewEditor::NotifyPostChangeImpl(const FPropertyChangedEvent & PropertyChangedEvent,FProperty * PropertyThatChanged)
```

[Разбор связанной реализации](symbols-0741.md#sym-740602)

<a id="sym-742903"></a>

## FRigVMNewEditor::GetSelectedVariableName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 108 · prototype

```
UE_API FName FRigVMNewEditor::GetSelectedVariableName()
```

[Разбор связанной реализации](symbols-0741.md#sym-740603)

<a id="sym-742904"></a>

## FRigVMNewEditor::IsNodeTitleVisible

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 109 · prototype

```
UE_API bool FRigVMNewEditor::IsNodeTitleVisible(const UEdGraphNode * Node,bool bRequestRename)
```

[Разбор связанной реализации](symbols-0741.md#sym-740604)

<a id="sym-742905"></a>

## FRigVMNewEditor::EditClassDefaults_Clicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 110 · prototype

```
UE_API void FRigVMNewEditor::EditClassDefaults_Clicked()
```

[Разбор связанной реализации](symbols-0741.md#sym-740605)

<a id="sym-742906"></a>

## FRigVMNewEditor::EditGlobalOptions_Clicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 111 · prototype

```
UE_API void FRigVMNewEditor::EditGlobalOptions_Clicked()
```

[Разбор связанной реализации](symbols-0741.md#sym-740606)

<a id="sym-742907"></a>

## FRigVMNewEditor::IsDetailsPanelEditingGlobalOptions

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 112 · prototype

```
UE_API bool FRigVMNewEditor::IsDetailsPanelEditingGlobalOptions() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740607)

<a id="sym-742908"></a>

## FRigVMNewEditor::IsDetailsPanelEditingClassDefaults

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 113 · prototype

```
UE_API bool FRigVMNewEditor::IsDetailsPanelEditingClassDefaults() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740608)

<a id="sym-742909"></a>

## FRigVMNewEditor::TryInvokingDetailsTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 114 · prototype

```
UE_API void FRigVMNewEditor::TryInvokingDetailsTab(bool bFlash=true)
```

[Разбор связанной реализации](symbols-0741.md#sym-740609)

<a id="sym-742910"></a>

## FRigVMNewEditor::GetGraphExplorerWidgetID

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 115 · function

```
FName FRigVMNewEditor::GetGraphExplorerWidgetID()
```

Возвращает результат FRigVMEditorGraphExplorerTabSummoner::TabID без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 115–115

```
115 Возвращает FRigVMEditorGraphExplorerTabSummoner::TabID()
```

<a id="sym-742911"></a>

## FRigVMNewEditor::RefreshInspector

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 116 · prototype

```
UE_API void FRigVMNewEditor::RefreshInspector()
```

[Разбор связанной реализации](symbols-0741.md#sym-740610)

<a id="sym-742912"></a>

## FRigVMNewEditor::RefreshStandAloneDefaultsEditor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 117 · prototype

```
UE_API void FRigVMNewEditor::RefreshStandAloneDefaultsEditor()
```

[Разбор связанной реализации](symbols-0741.md#sym-740611)

<a id="sym-742913"></a>

## FRigVMNewEditor::Tick

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 118 · prototype

```
UE_API void FRigVMNewEditor::Tick(float DeltaTime)
```

[Разбор связанной реализации](symbols-0741.md#sym-740550)

<a id="sym-742914"></a>

## FRigVMNewEditor::GetPinTypeSelectorFilters

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 119 · prototype

```
UE_API void FRigVMNewEditor::GetPinTypeSelectorFilters(TArray<TSharedPtr<IPinTypeSelectorFilter>> & OutFilters) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740551)

<a id="sym-742915"></a>

## FRigVMNewEditor::OnAddNewVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 120 · prototype

```
UE_API void FRigVMNewEditor::OnAddNewVariable()
```

[Разбор связанной реализации](symbols-0741.md#sym-740552)

<a id="sym-742916"></a>

## FRigVMNewEditor::ZoomToSelection_Clicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 121 · prototype

```
UE_API void FRigVMNewEditor::ZoomToSelection_Clicked()
```

[Разбор связанной реализации](symbols-0741.md#sym-740554)

<a id="sym-742917"></a>

## FRigVMNewEditor::FindInBlueprint_Clicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 122 · prototype

```
UE_API void FRigVMNewEditor::FindInBlueprint_Clicked()
```

[Разбор связанной реализации](symbols-0741.md#sym-740555)

<a id="sym-742918"></a>

## FRigVMNewEditor::SummonSearchUI

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 124 · prototype

```
UE_API void FRigVMNewEditor::SummonSearchUI(bool bSetFindWithinBlueprint,FString NewSearchTerms,bool bSelectFirstResult)
```

[Разбор связанной реализации](symbols-0741.md#sym-740553)

<a id="sym-742919"></a>

## FRigVMNewEditor::SaveEditedObjectState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 125 · prototype

```
UE_API void FRigVMNewEditor::SaveEditedObjectState()
```

[Разбор связанной реализации](symbols-0741.md#sym-740523)

<a id="sym-742920"></a>

## FRigVMNewEditor::RestoreEditedObjectState

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 126 · prototype

```
UE_API void FRigVMNewEditor::RestoreEditedObjectState()
```

[Разбор связанной реализации](symbols-0741.md#sym-740556)

<a id="sym-742921"></a>

## FRigVMNewEditor::SetupViewForBlueprintEditingMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 127 · prototype

```
UE_API void FRigVMNewEditor::SetupViewForBlueprintEditingMode()
```

[Разбор связанной реализации](symbols-0741.md#sym-740559)

<a id="sym-742922"></a>

## FRigVMNewEditor::OnGraphEditorFocused

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 128 · prototype

```
UE_API void FRigVMNewEditor::OnGraphEditorFocused(const TSharedRef<SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-0741.md#sym-740534)

<a id="sym-742923"></a>

## FRigVMNewEditor::OnGraphEditorBackgrounded

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 129 · prototype

```
UE_API void FRigVMNewEditor::OnGraphEditorBackgrounded(const TSharedRef<SGraphEditor> & InGraphEditor)
```

[Разбор связанной реализации](symbols-0741.md#sym-740535)

<a id="sym-742924"></a>

## FRigVMNewEditor::GetIsContextSensitive

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 130 · function

```
bool FRigVMNewEditor::GetIsContextSensitive()
```

AST · строки 130–130

```
130 Возвращает bIsActionMenuContextSensitive
```

<a id="sym-742925"></a>

## FRigVMNewEditor::SetIsContextSensitive

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 131 · function

```
void FRigVMNewEditor::SetIsContextSensitive(const bool bIsContextSensitive)
```

Выполняет присваивание bIsActionMenuContextSensitive из bIsContextSensitive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 131–131

```
131 Записывает в bIsActionMenuContextSensitive значение bIsContextSensitive
```

<a id="sym-742926"></a>

## FRigVMNewEditor::RegisterToolbarTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 132 · function

```
void FRigVMNewEditor::RegisterToolbarTab(const TSharedRef<FTabManager> & InTabManager)
```

Передаёт управление FAssetEditorToolkit::RegisterTabSpawners с аргументами InTabManager. Сам вызов записан как отдельная инструкция.

AST · строки 132–132

```
132 Вызывает FAssetEditorToolkit::RegisterTabSpawners(InTabManager)
```

<a id="sym-742927"></a>

## FRigVMNewEditor::GetObjectsCurrentlyBeingEdited

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 133 · function

```
const TArray<UObject * > * FRigVMNewEditor::GetObjectsCurrentlyBeingEdited() const
```

Возвращает результат FAssetEditorToolkit::GetObjectsCurrentlyBeingEdited без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–133

```
133 Возвращает FAssetEditorToolkit::GetObjectsCurrentlyBeingEdited()
```

<a id="sym-742928"></a>

## FRigVMNewEditor::AddCompileWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 134 · prototype

```
UE_API void FRigVMNewEditor::AddCompileWidget(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740540)

<a id="sym-742929"></a>

## FRigVMNewEditor::AddSettingsAndDefaultWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 135 · prototype

```
UE_API void FRigVMNewEditor::AddSettingsAndDefaultWidget(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740543)

<a id="sym-742930"></a>

## FRigVMNewEditor::AddFindWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 136 · prototype

```
UE_API void FRigVMNewEditor::AddFindWidget(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740546)

<a id="sym-742931"></a>

## FRigVMNewEditor::AddSelectedDebugObjectWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 137 · prototype

```
UE_API void FRigVMNewEditor::AddSelectedDebugObjectWidget(FToolBarBuilder & ToolbarBuilder)
```

[Разбор связанной реализации](symbols-0741.md#sym-740548)

<a id="sym-742932"></a>

## FRigVMNewEditor::AddAutoCompileWidget

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 138 · function

```
void FRigVMNewEditor::AddAutoCompileWidget(FToolBarBuilder & ToolbarBuilder)
```

AST · строки 138–138

```
138 Пустое тело функции.
```

<a id="sym-742933"></a>

## FRigVMNewEditor::Compile

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 139 · function

```
void FRigVMNewEditor::Compile()
```

Передаёт управление FRigVMEditorBase::Compile без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 139–139

```
139 Вызывает FRigVMEditorBase::Compile()
```

<a id="sym-742934"></a>

## FRigVMNewEditor::OnCreateGraphEditorCommands

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 140 · function

```
void FRigVMNewEditor::OnCreateGraphEditorCommands(TSharedPtr<FUICommandList> GraphEditorCommandsList)
```

Передаёт управление FRigVMEditorBase::OnCreateGraphEditorCommands с аргументами GraphEditorCommandsList. Сам вызов записан как отдельная инструкция.

AST · строки 140–140

```
140 Вызывает FRigVMEditorBase::OnCreateGraphEditorCommands(GraphEditorCommandsList)
```

<a id="sym-742935"></a>

## FRigVMNewEditor::ShouldOpenGraphByDefault

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 141 · function

```
bool FRigVMNewEditor::ShouldOpenGraphByDefault() const
```

Возвращает результат FRigVMEditorBase::ShouldOpenGraphByDefault без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–141

```
141 Возвращает FRigVMEditorBase::ShouldOpenGraphByDefault()
```

<a id="sym-742936"></a>

## FRigVMNewEditor::OnFinishedChangingProperties

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 142 · function

```
void FRigVMNewEditor::OnFinishedChangingProperties(const FPropertyChangedEvent & PropertyChangedEvent)
```

Передаёт управление FRigVMEditorBase::OnFinishedChangingProperties с аргументами PropertyChangedEvent. Сам вызов записан как отдельная инструкция.

AST · строки 142–142

```
142 Вызывает FRigVMEditorBase::OnFinishedChangingProperties(PropertyChangedEvent)
```

<a id="sym-742937"></a>

## FRigVMNewEditor::HandleSetObjectBeingDebugged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 143 · function

```
void FRigVMNewEditor::HandleSetObjectBeingDebugged(UObject * InObject)
```

Передаёт управление FRigVMEditorBase::HandleSetObjectBeingDebugged с аргументами InObject. Сам вызов записан как отдельная инструкция.

AST · строки 143–143

```
143 Вызывает FRigVMEditorBase::HandleSetObjectBeingDebugged(InObject)
```

<a id="sym-742938"></a>

## FRigVMNewEditor::OnSpawnGraphNodeByShortcut

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 144 · function

```
FReply FRigVMNewEditor::OnSpawnGraphNodeByShortcut(FInputChord InChord,const FVector2f & InPosition,UEdGraph * InGraph)
```

Возвращает результат FRigVMEditorBase::OnSpawnGraphNodeByShortcut с аргументами InChord, InPosition, InGraph. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 144–144

```
144 Возвращает FRigVMEditorBase::OnSpawnGraphNodeByShortcut(InChord, InPosition, InGraph)
```

<a id="sym-742939"></a>

## FRigVMNewEditor::GetPreviewScene

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 145 · function

```
FPreviewScene * FRigVMNewEditor::GetPreviewScene()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 145–145

```
145 Возвращает nullptr
```

<a id="sym-742940"></a>

## FRigVMNewEditor::RegisterTabSpawners

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 148 · prototype

```
UE_API void FRigVMNewEditor::RegisterTabSpawners(const TSharedRef<class FTabManager> & InTabManager)
```

[Разбор связанной реализации](symbols-0741.md#sym-740549)

Комментарий исходника

```
~ Begin IToolkit Interface
```

<a id="sym-742941"></a>

## FRigVMNewEditor::GetWorldCentricTabColorScale

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 152 · function

```
FLinearColor FRigVMNewEditor::GetWorldCentricTabColorScale() const
```

Возвращает результат FRigVMEditorBase::GetWorldCentricTabColorScale без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает FRigVMEditorBase::GetWorldCentricTabColorScale()
```

<a id="sym-742942"></a>

## FRigVMNewEditor::AddReferencedObjects

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 153 · function

```
void FRigVMNewEditor::AddReferencedObjects(FReferenceCollector & Collector)
```

Возвращает результат FRigVMEditorBase::AddReferencedObjects с аргументами Collector. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 153–153

```
153 Возвращает FRigVMEditorBase::AddReferencedObjects(Collector)
```

<a id="sym-742943"></a>

## FRigVMNewEditor::GetReferencerName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 154 · function

```
FString FRigVMNewEditor::GetReferencerName() const
```

Возвращает результат TEXT с аргументами "FRigVMNewEditor". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 154–154

```
154 Возвращает TEXT("FRigVMNewEditor")
```

<a id="sym-742944"></a>

## FRigVMNewEditor::GetStatId

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 155 · function

```
TStatId FRigVMNewEditor::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FRigVMNewEditor, STATGROUP_Tickables. Сам вызов записан как отдельная инструкция.

AST · строки 155–155

```
155 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FRigVMNewEditor, STATGROUP_Tickables)
```

<a id="sym-742945"></a>

## FRigVMNewEditor::StartEditingDefaults

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 156 · prototype

```
UE_API void FRigVMNewEditor::StartEditingDefaults(bool bAutoFocus=true,bool bForceRefresh=false)
```

[Разбор связанной реализации](symbols-0741.md#sym-740612)

<a id="sym-742946"></a>

## FRigVMNewEditor::GetInstructionTextOpacity

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 158 · prototype

```
UE_API float FRigVMNewEditor::GetInstructionTextOpacity(UEdGraph * InGraph) const
```

[Разбор связанной реализации](symbols-0741.md#sym-740613)

<a id="sym-742947"></a>

## FRigVMNewEditor::ClearSelectionStateFor

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 159 · prototype

```
UE_API void FRigVMNewEditor::ClearSelectionStateFor(FName SelectionOwner)
```

[Разбор связанной реализации](symbols-0741.md#sym-740614)

<a id="sym-742948"></a>

## FRigVMNewEditor::OnLogTokenClicked

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 161 · prototype

```
UE_API void FRigVMNewEditor::OnLogTokenClicked(const TSharedRef<IMessageToken> & MessageToken)
```

[Разбор связанной реализации](symbols-0741.md#sym-740615)

<a id="sym-742949"></a>

## FRigVMNewEditor::DumpMessagesToCompilerLog

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 164 · prototype

```
UE_API void FRigVMNewEditor::DumpMessagesToCompilerLog(const TArray<TSharedRef<class FTokenizedMessage>> & Messages,bool bForceMessageDisplay)
```

[Разбор связанной реализации](symbols-0741.md#sym-740616)

Комментарий исходника

```
Dumps messages to the compiler log, with an option to force it to display/come to front
```

<a id="sym-742950"></a>

## FRigVMNewEditor::CreateDefaultTabContents

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 167 · function

```
void FRigVMNewEditor::CreateDefaultTabContents(const TArray<UBlueprint * > InBlueprints)
```

AST · строки 167–167

```
167 Пустое тело функции.
```

<a id="sym-742951"></a>

## FRigVMNewEditor::CreateDefaultTabContents

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 168 · prototype

```
UE_API void FRigVMNewEditor::CreateDefaultTabContents(const TArray<FRigVMEditorAssetInterfacePtr> InBlueprints)
```

[Разбор связанной реализации](symbols-0741.md#sym-740617)

<a id="sym-742952"></a>

## FRigVMNewEditor::GenerateCompileOptionsMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 170 · prototype

```
UE_API TSharedRef<SWidget> FRigVMNewEditor::GenerateCompileOptionsMenu()
```

[Разбор связанной реализации](symbols-0741.md#sym-740539)

<a id="sym-742953"></a>

## FRigVMNewEditor::MakeSaveOnCompileSubMenu

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 171 · prototype

```
UE_API void FRigVMNewEditor::MakeSaveOnCompileSubMenu(FMenuBuilder & InMenu)
```

[Разбор связанной реализации](symbols-0741.md#sym-740538)

<a id="sym-742954"></a>

## FRigVMNewEditor::SetSaveOnCompileSetting

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 172 · prototype

```
UE_API void FRigVMNewEditor::SetSaveOnCompileSetting(ERigVMSaveOnCompile NewSetting)
```

[Разбор связанной реализации](symbols-0741.md#sym-740573)

<a id="sym-742955"></a>

## FRigVMNewEditor::IsSaveOnCompileOptionSet

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 173 · prototype

```
UE_API bool FRigVMNewEditor::IsSaveOnCompileOptionSet(ERigVMSaveOnCompile Option)
```

[Разбор связанной реализации](symbols-0741.md#sym-740574)

<a id="sym-742956"></a>

## FRigVMNewEditor::ToggleJumpToErrorNodeSetting

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 174 · prototype

```
UE_API void FRigVMNewEditor::ToggleJumpToErrorNodeSetting()
```

[Разбор связанной реализации](symbols-0741.md#sym-740575)

<a id="sym-742957"></a>

## FRigVMNewEditor::IsJumpToErrorNodeOptionSet

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 175 · prototype

```
UE_API bool FRigVMNewEditor::IsJumpToErrorNodeOptionSet()
```

[Разбор связанной реализации](symbols-0741.md#sym-740576)

<a id="sym-742958"></a>

## FRigVMNewEditor::FindNodeWithError

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 176 · prototype

```
UE_API UEdGraphNode * FRigVMNewEditor::FindNodeWithError(UBlueprint * Blueprint,EMessageSeverity::Type Severity)
```

[Разбор связанной реализации](symbols-0741.md#sym-740577)

<a id="sym-742959"></a>

## FRigVMNewEditor::FindNodeWithError

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 177 · prototype

```
UE_API UEdGraphNode * FRigVMNewEditor::FindNodeWithError(FCompilerResultsLog const & ErrorLog,EMessageSeverity::Type Severity)
```

[Разбор связанной реализации](symbols-0741.md#sym-740578)

<a id="sym-742960"></a>

## FRigVMNewEditor::GetCompileStatusTooltip

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 178 · prototype

```
UE_API FText FRigVMNewEditor::GetCompileStatusTooltip() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740536)

<a id="sym-742961"></a>

## FRigVMNewEditor::GetCompileStatusImage

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 179 · prototype

```
UE_API FSlateIcon FRigVMNewEditor::GetCompileStatusImage() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740537)

<a id="sym-742962"></a>

## FRigVMNewEditor::GetGlyphForGraph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 182 · prototype

```
UE_API const FSlateBrush * FRigVMNewEditor::GetGlyphForGraph(const UEdGraph * Graph,bool bInLargeIcon)
```

[Разбор связанной реализации](symbols-0741.md#sym-740618)

<a id="sym-742963"></a>

## FRigVMNewEditor::SelectionState_GraphExplorer

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 184 · prototype

```
UE_API const FName FRigVMNewEditor::SelectionState_GraphExplorer()
```

[Разбор связанной реализации](symbols-0741.md#sym-740502)

<a id="sym-742964"></a>

## FRigVMNewEditor::SelectionState_Graph

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 185 · prototype

```
UE_API const FName FRigVMNewEditor::SelectionState_Graph()
```

[Разбор связанной реализации](symbols-0741.md#sym-740503)

<a id="sym-742965"></a>

## FRigVMNewEditor::SelectionState_ClassSettings

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 186 · prototype

```
UE_API const FName FRigVMNewEditor::SelectionState_ClassSettings()
```

[Разбор связанной реализации](symbols-0741.md#sym-740504)

<a id="sym-742966"></a>

## FRigVMNewEditor::SelectionState_ClassDefaults

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 187 · prototype

```
UE_API const FName FRigVMNewEditor::SelectionState_ClassDefaults()
```

[Разбор связанной реализации](symbols-0741.md#sym-740505)

<a id="sym-742967"></a>

## FRigVMNewEditor::GetNotifyHook

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 189 · function

```
FNotifyHook * FRigVMNewEditor::GetNotifyHook()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 189–189

```
189 Возвращает this
```

<a id="sym-742968"></a>

## FRigVMNewEditor::OnSelectedNodesChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 191 · prototype

```
UE_API void FRigVMNewEditor::OnSelectedNodesChanged(const FGraphPanelSelectionSet & NewSelection)
```

[Разбор связанной реализации](symbols-0741.md#sym-740619)

<a id="sym-742969"></a>

## FRigVMNewEditor::OnAlignTop

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 193 · prototype

```
UE_API void FRigVMNewEditor::OnAlignTop()
```

[Разбор связанной реализации](symbols-0741.md#sym-740620)

<a id="sym-742970"></a>

## FRigVMNewEditor::OnAlignMiddle

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 194 · prototype

```
UE_API void FRigVMNewEditor::OnAlignMiddle()
```

[Разбор связанной реализации](symbols-0741.md#sym-740621)

<a id="sym-742971"></a>

## FRigVMNewEditor::OnAlignBottom

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 195 · prototype

```
UE_API void FRigVMNewEditor::OnAlignBottom()
```

[Разбор связанной реализации](symbols-0741.md#sym-740622)

<a id="sym-742972"></a>

## FRigVMNewEditor::OnAlignLeft

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 196 · prototype

```
UE_API void FRigVMNewEditor::OnAlignLeft()
```

[Разбор связанной реализации](symbols-0741.md#sym-740623)

<a id="sym-742973"></a>

## FRigVMNewEditor::OnAlignCenter

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 197 · prototype

```
UE_API void FRigVMNewEditor::OnAlignCenter()
```

[Разбор связанной реализации](symbols-0741.md#sym-740624)

<a id="sym-742974"></a>

## FRigVMNewEditor::OnAlignRight

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 198 · prototype

```
UE_API void FRigVMNewEditor::OnAlignRight()
```

[Разбор связанной реализации](symbols-0741.md#sym-740625)

<a id="sym-742975"></a>

## FRigVMNewEditor::OnStraightenConnections

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 199 · prototype

```
UE_API void FRigVMNewEditor::OnStraightenConnections()
```

[Разбор связанной реализации](symbols-0741.md#sym-740626)

<a id="sym-742976"></a>

## FRigVMNewEditor::OnDistributeNodesH

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 200 · prototype

```
UE_API void FRigVMNewEditor::OnDistributeNodesH()
```

[Разбор связанной реализации](symbols-0741.md#sym-740627)

<a id="sym-742977"></a>

## FRigVMNewEditor::OnDistributeNodesV

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 201 · prototype

```
UE_API void FRigVMNewEditor::OnDistributeNodesV()
```

[Разбор связанной реализации](symbols-0741.md#sym-740628)

<a id="sym-742978"></a>

## FRigVMNewEditor::SelectAllNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 202 · prototype

```
UE_API void FRigVMNewEditor::SelectAllNodes()
```

[Разбор связанной реализации](symbols-0741.md#sym-740629)

<a id="sym-742979"></a>

## FRigVMNewEditor::CanSelectAllNodes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 203 · prototype

```
UE_API bool FRigVMNewEditor::CanSelectAllNodes() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740630)

<a id="sym-742980"></a>

## FRigVMNewEditor::HandlePreVariablesChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 254 · prototype

```
UE_API void FRigVMNewEditor::HandlePreVariablesChanged(FName InName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740517)

<a id="sym-742981"></a>

## FRigVMNewEditor::HandlePostVariablesChanged

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditor.h, строка 255 · prototype

```
UE_API void FRigVMNewEditor::HandlePostVariablesChanged(FName InName)
```

[Разбор связанной реализации](symbols-0741.md#sym-740518)

<a id="sym-742982"></a>

## FRigVMNewEditorApplicationModes::StandardRigVMEditorMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditorMode.h, строка 16 · prototype

```
UE_API const FName FRigVMNewEditorApplicationModes::StandardRigVMEditorMode()
```

[Разбор связанной реализации](symbols-0741.md#sym-740631)

Комментарий исходника

```
Mode identifiers
```

<a id="sym-742983"></a>

## FRigVMNewEditorApplicationModes::RigVMDefaultsMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditorMode.h, строка 17 · prototype

```
UE_API const FName FRigVMNewEditorApplicationModes::RigVMDefaultsMode()
```

[Разбор связанной реализации](symbols-0741.md#sym-740632)

<a id="sym-742984"></a>

## FRigVMNewEditorApplicationModes::FRigVMNewEditorApplicationModes

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditorMode.h, строка 20 · function

```
FRigVMNewEditorApplicationModes::FRigVMNewEditorApplicationModes()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-742985"></a>

## FRigVMNewEditorMode::FRigVMNewEditorMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditorMode.h, строка 26 · prototype

```
UE_API FRigVMNewEditorMode::FRigVMNewEditorMode(const TSharedRef<FRigVMNewEditor> & InRigVMEditor)
```

[Разбор связанной реализации](symbols-0741.md#sym-740633)

<a id="sym-742986"></a>

## FRigVMNewEditorMode::RegisterTabFactories

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditorMode.h, строка 29 · prototype

```
UE_API void FRigVMNewEditorMode::RegisterTabFactories(TSharedPtr<FTabManager> InTabManager)
```

[Разбор связанной реализации](symbols-0741.md#sym-740634)

Комментарий исходника

```
FApplicationMode interface
```

<a id="sym-742987"></a>

## FRigVMNewEditorMode::RegisterToolbarTab

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditorMode.h, строка 31 · prototype

```
UE_API void FRigVMNewEditorMode::RegisterToolbarTab(const TSharedRef<class FTabManager> & TabManager)
```

Реализация для этой записи пока не установлена.

<a id="sym-742988"></a>

## FRigVMNewEditorMode::PostActivateMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditorMode.h, строка 33 · prototype

```
UE_API void FRigVMNewEditorMode::PostActivateMode()
```

[Разбор связанной реализации](symbols-0741.md#sym-740635)

<a id="sym-742989"></a>

## FRigVMNewEditorMode::PreDeactivateMode

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMNewEditorMode.h, строка 34 · prototype

```
UE_API void FRigVMNewEditorMode::PreDeactivateMode()
```

[Разбор связанной реализации](symbols-0741.md#sym-740636)

<a id="sym-742990"></a>

## FRigVMVariableDetailCustomization::MakeInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 33 · prototype

```
UE_API TSharedRef<IDetailCustomization> FRigVMVariableDetailCustomization::MakeInstance(TSharedPtr<IRigVMEditor> InEditor)
```

[Разбор связанной реализации](symbols-0741.md#sym-740649)

Комментарий исходника

```
Makes a new instance of this detail layout class for a specific detail view requesting it
```

<a id="sym-742991"></a>

## FRigVMVariableDetailCustomization::FRigVMVariableDetailCustomization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 34 · prototype

```
UE_API FRigVMVariableDetailCustomization::FRigVMVariableDetailCustomization(TSharedPtr<IRigVMEditor> InEditor,FRigVMEditorAssetInterfacePtr Blueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740650)

<a id="sym-742992"></a>

## FRigVMVariableDetailCustomization::MakeLegacyInstance

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 37 · prototype

```
UE_API TSharedPtr<IDetailCustomization> FRigVMVariableDetailCustomization::MakeLegacyInstance(TSharedPtr<IBlueprintEditor> InBlueprintEditor)
```

[Разбор связанной реализации](symbols-0741.md#sym-740651)

<a id="sym-742993"></a>

## FRigVMVariableDetailCustomization::FRigVMVariableDetailCustomization

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 38 · prototype

```
UE_API FRigVMVariableDetailCustomization::FRigVMVariableDetailCustomization(TSharedPtr<IBlueprintEditor> RigVMigEditor,UBlueprint * Blueprint)
```

[Разбор связанной реализации](symbols-0741.md#sym-740652)

<a id="sym-742994"></a>

## FRigVMVariableDetailCustomization::CustomizeDetails

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 42 · prototype

```
void FRigVMVariableDetailCustomization::CustomizeDetails(IDetailLayoutBuilder & DetailLayout)
```

[Разбор связанной реализации](symbols-0741.md#sym-740653)

Комментарий исходника

```
IDetailCustomization interface
```

<a id="sym-742995"></a>

## FRigVMVariableDetailCustomization::PopulateCategories

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 45 · prototype

```
UE_API void FRigVMVariableDetailCustomization::PopulateCategories()
```

[Разбор связанной реализации](symbols-0741.md#sym-740656)

<a id="sym-742996"></a>

## FRigVMVariableDetailCustomization::OnFinishedChangingVariable

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 46 · prototype

```
UE_API void FRigVMVariableDetailCustomization::OnFinishedChangingVariable(const FPropertyChangedEvent & PropertyChangedEvent)
```

[Разбор связанной реализации](symbols-0741.md#sym-740660)

<a id="sym-742997"></a>

## FRigVMVariableDetailCustomization::GetVariableName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 50 · prototype

```
UE_API FName FRigVMVariableDetailCustomization::GetVariableName() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740662)

Комментарий исходника

```
Accessors passed to parent
```

<a id="sym-742998"></a>

## FRigVMVariableDetailCustomization::OnGetVariableName

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 51 · prototype

```
UE_API FText FRigVMVariableDetailCustomization::OnGetVariableName() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740663)

<a id="sym-742999"></a>

## FRigVMVariableDetailCustomization::OnVarNameCommitted

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 52 · prototype

```
UE_API void FRigVMVariableDetailCustomization::OnVarNameCommitted(const FText & InNewName,ETextCommit::Type InTextCommit)
```

[Разбор связанной реализации](symbols-0741.md#sym-740664)

<a id="sym-743000"></a>

## FRigVMVariableDetailCustomization::OnGetVarType

Plugins/Runtime/RigVM/Source/RigVMEditor/Public/Editor/RigVMVariableDetailCustomization.h, строка 55 · prototype

```
UE_API FEdGraphPinType FRigVMVariableDetailCustomization::OnGetVarType() const
```

[Разбор связанной реализации](symbols-0741.md#sym-740665)

Комментарий исходника

```
Callbacks for uproperty details customization
```

