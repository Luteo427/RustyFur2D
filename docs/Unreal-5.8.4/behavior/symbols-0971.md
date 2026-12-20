# Записи 970001–971000

[По модулям](README.md) · [Предыдущий том](symbols-0970.md) · [Следующий том](symbols-0972.md)

<a id="sym-970001"></a>

## FToolMenuContext::FindByClass

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 61 · prototype

```
UE_API UObject * FToolMenuContext::FindByClass(UClass * InClass) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969607)

<a id="sym-970002"></a>

## FToolMenuContext::AppendCommandList

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 63 · prototype

```
UE_API void FToolMenuContext::AppendCommandList(const TSharedRef<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0970.md#sym-969608)

<a id="sym-970003"></a>

## FToolMenuContext::AppendCommandList

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 64 · prototype

```
UE_API void FToolMenuContext::AppendCommandList(const TSharedPtr<FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0970.md#sym-969609)

<a id="sym-970004"></a>

## FToolMenuContext::GetActionForCommand

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 65 · prototype

```
UE_API const FUIAction * FToolMenuContext::GetActionForCommand(TSharedPtr<const FUICommandInfo> Command,TSharedPtr<const FUICommandList> & OutCommandList) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969610)

<a id="sym-970005"></a>

## FToolMenuContext::GetActionForCommand

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 66 · prototype

```
UE_API const FUIAction * FToolMenuContext::GetActionForCommand(TSharedPtr<const FUICommandInfo> Command) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969611)

<a id="sym-970006"></a>

## FToolMenuContext::AddExtender

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 68 · prototype

```
UE_API void FToolMenuContext::AddExtender(const TSharedPtr<FExtender> & InExtender)
```

[Разбор связанной реализации](symbols-0970.md#sym-969612)

<a id="sym-970007"></a>

## FToolMenuContext::GetAllExtenders

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 69 · prototype

```
UE_API TSharedPtr<FExtender> FToolMenuContext::GetAllExtenders() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969613)

<a id="sym-970008"></a>

## FToolMenuContext::ResetExtenders

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 70 · prototype

```
UE_API void FToolMenuContext::ResetExtenders()
```

[Разбор связанной реализации](symbols-0970.md#sym-969614)

<a id="sym-970009"></a>

## FToolMenuContext::AppendObjects

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 72 · prototype

```
UE_API void FToolMenuContext::AppendObjects(const TArray<UObject * > & InObjects)
```

[Разбор связанной реализации](symbols-0970.md#sym-969615)

<a id="sym-970010"></a>

## FToolMenuContext::AddObject

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 73 · prototype

```
UE_API void FToolMenuContext::AddObject(UObject * InObject)
```

[Разбор связанной реализации](symbols-0970.md#sym-969616)

<a id="sym-970011"></a>

## FToolMenuContext::AddObject

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 74 · prototype

```
UE_API void FToolMenuContext::AddObject(UObject * InObject,FContextObjectCleanup && InCleanup)
```

[Разбор связанной реализации](symbols-0970.md#sym-969617)

<a id="sym-970012"></a>

## FToolMenuContext::AddCleanup

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 76 · prototype

```
UE_API void FToolMenuContext::AddCleanup(FContextCleanup && InCleanup)
```

[Разбор связанной реализации](symbols-0970.md#sym-969618)

<a id="sym-970013"></a>

## FToolMenuContext::CleanupObjects

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 78 · prototype

```
UE_API void FToolMenuContext::CleanupObjects()
```

[Разбор связанной реализации](symbols-0970.md#sym-969619)

<a id="sym-970014"></a>

## FToolMenuContext::IsEditing

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 85 · function

```
bool FToolMenuContext::IsEditing() const
```

AST · строки 85–85

```
85 Возвращает bIsEditing
```

<a id="sym-970015"></a>

## FToolMenuContext::SetIsEditing

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 86 · function

```
void FToolMenuContext::SetIsEditing(bool InIsEditing)
```

Выполняет присваивание bIsEditing из InIsEditing. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 86–86

```
86 Записывает в bIsEditing значение InIsEditing
```

<a id="sym-970016"></a>

## FToolMenuContext::Empty

Source/Developer/ToolMenus/Public/ToolMenuContext.h, строка 90 · prototype

```
UE_API void FToolMenuContext::Empty()
```

[Разбор связанной реализации](symbols-0970.md#sym-969620)

<a id="sym-970017"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 23 · prototype

```
DECLARE_DELEGATE_OneParam(FNewToolMenuSectionDelegate,FToolMenuSection &)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FNewToolMenuSectionDelegate,FToolMenuSection &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-970018"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 24 · prototype

```
DECLARE_DELEGATE_OneParam(FNewToolMenuDelegate,UToolMenu *)
```

Явное объявление · строки 24–24

```
Объявляет одноадресный делегат. Аргументы объявления — (FNewToolMenuDelegate,UToolMenu *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-970019"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 25 · prototype

```
DECLARE_DELEGATE_TwoParams(FNewToolMenuDelegateLegacy,class FMenuBuilder &,UToolMenu *)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FNewToolMenuDelegateLegacy,class FMenuBuilder &,UToolMenu *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-970020"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 26 · prototype

```
DECLARE_DELEGATE_TwoParams(FNewToolBarDelegateLegacy,class FToolBarBuilder &,UToolMenu *)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FNewToolBarDelegateLegacy,class FToolBarBuilder &,UToolMenu *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-970021"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 27 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(TSharedRef<SWidget>,FNewToolMenuWidget,const FToolMenuContext &)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FNewToolMenuWidget,const FToolMenuContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-970022"></a>

## DECLARE_DELEGATE_RetVal_TwoParams

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 28 · prototype

```
DECLARE_DELEGATE_RetVal_TwoParams(TSharedRef<SWidget>,FNewToolMenuCustomWidget,const FToolMenuContext &,const FToolMenuCustomWidgetContext &)
```

Явное объявление · строки 28–28

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedRef<SWidget>,FNewToolMenuCustomWidget,const FToolMenuContext &,const FToolMenuCustomWidgetContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:63  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type))
```

<a id="sym-970023"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 30 · prototype

```
DECLARE_DELEGATE_OneParam(FToolMenuExecuteAction,const FToolMenuContext &)
```

Явное объявление · строки 30–30

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolMenuExecuteAction,const FToolMenuContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-970024"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 31 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FToolMenuCanExecuteAction,const FToolMenuContext &)
```

Явное объявление · строки 31–31

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FToolMenuCanExecuteAction,const FToolMenuContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-970025"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 32 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FToolMenuIsActionChecked,const FToolMenuContext &)
```

Явное объявление · строки 32–32

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FToolMenuIsActionChecked,const FToolMenuContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-970026"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 33 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(ECheckBoxState,FToolMenuGetActionCheckState,const FToolMenuContext &)
```

Явное объявление · строки 33–33

```
Объявляет одноадресный делегат. Аргументы объявления — (ECheckBoxState,FToolMenuGetActionCheckState,const FToolMenuContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-970027"></a>

## DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 34 · prototype

```
DECLARE_DELEGATE_RetVal_OneParam(bool,FToolMenuIsActionButtonVisible,const FToolMenuContext &)
```

Явное объявление · строки 34–34

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FToolMenuIsActionButtonVisible,const FToolMenuContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-970028"></a>

## DECLARE_DELEGATE_RetVal_ThreeParams

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 36 · prototype

```
DECLARE_DELEGATE_RetVal_ThreeParams(bool,FToolMenuSectionSorter,const FToolMenuEntry &,const FToolMenuEntry &,const FToolMenuContext &)
```

Явное объявление · строки 36–36

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FToolMenuSectionSorter,const FToolMenuEntry &,const FToolMenuEntry &,const FToolMenuContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:72  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type, Param2Type, Param3Type))
```

<a id="sym-970029"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 38 · prototype

```
DECLARE_DELEGATE_TwoParams(FToolMenuExecuteString,const FString &,const FToolMenuContext &)
```

Явное объявление · строки 38–38

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolMenuExecuteString,const FString &,const FToolMenuContext &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-970030"></a>

## DECLARE_DYNAMIC_DELEGATE_OneParam

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 40 · prototype

```
DECLARE_DYNAMIC_DELEGATE_OneParam(FToolMenuDynamicExecuteAction,const FToolMenuContext &,Context)
```

Явное объявление · строки 40–40

```
Объявляет одноадресный делегат. Аргументы объявления — (FToolMenuDynamicExecuteAction,const FToolMenuContext &,Context). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:52  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, void(Param1Type Param1Name))
```

<a id="sym-970031"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 41 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(bool,FToolMenuDynamicCanExecuteAction,const FToolMenuContext &,Context)
```

Явное объявление · строки 41–41

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FToolMenuDynamicCanExecuteAction,const FToolMenuContext &,Context). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-970032"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 42 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(bool,FToolMenuDynamicIsActionChecked,const FToolMenuContext &,Context)
```

Явное объявление · строки 42–42

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FToolMenuDynamicIsActionChecked,const FToolMenuContext &,Context). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-970033"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 43 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(ECheckBoxState,FToolMenuDynamicGetActionCheckState,const FToolMenuContext &,Context)
```

Явное объявление · строки 43–43

```
Объявляет одноадресный делегат. Аргументы объявления — (ECheckBoxState,FToolMenuDynamicGetActionCheckState,const FToolMenuContext &,Context). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-970034"></a>

## DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 44 · prototype

```
DECLARE_DYNAMIC_DELEGATE_RetVal_OneParam(bool,FToolMenuDynamicIsActionButtonVisible,const FToolMenuContext &,Context)
```

Явное объявление · строки 44–44

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FToolMenuDynamicIsActionButtonVisible,const FToolMenuContext &,Context). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:55  UE_PRIVATE_DECLARE_DYNAMIC_DELEGATE(DelegateName, ReturnValueType(Param1Type Param1Name))
```

<a id="sym-970035"></a>

## FToolUIAction::FToolUIAction

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 48 · function

```
FToolUIAction::FToolUIAction()
```

AST · строки 48–48

```
48 Пустое тело функции.
```

<a id="sym-970036"></a>

## FToolUIAction::FToolUIAction

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 49 · function

```
FToolUIAction::FToolUIAction(const FToolMenuExecuteAction & InExecuteAction)
```

AST · строки 49–49

```
49 Инициализирует — : ExecuteAction(InExecuteAction)
49 Пустое тело функции.
```

<a id="sym-970037"></a>

## FToolUIAction::FToolUIAction

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 50 · function

```
FToolUIAction::FToolUIAction(const FToolMenuExecuteAction & InExecuteAction,const FToolMenuCanExecuteAction & InCanExecuteAction,const FToolMenuGetActionCheckState & InGetActionCheckState)
```

AST · строки 50–54

```
51 Инициализирует — : ExecuteAction(InExecuteAction) , CanExecuteAction(InCanExecuteAction) , GetActionCheckState(InGetActionCheckState)
54 Пустое тело функции.
```

<a id="sym-970038"></a>

## FToolUIAction::FToolUIAction

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 56 · function

```
FToolUIAction::FToolUIAction(const FToolMenuExecuteAction & InExecuteAction,const FToolMenuGetActionCheckState & InGetActionCheckState)
```

AST · строки 56–59

```
57 Инициализирует — : ExecuteAction(InExecuteAction) , GetActionCheckState(InGetActionCheckState)
59 Пустое тело функции.
```

<a id="sym-970039"></a>

## FToolDynamicUIAction::FToolDynamicUIAction

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 72 · function

```
FToolDynamicUIAction::FToolDynamicUIAction()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-970040"></a>

## FNewToolMenuChoice::FNewToolMenuChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 89 · function

```
FNewToolMenuChoice::FNewToolMenuChoice()
```

AST · строки 89–89

```
89 Пустое тело функции.
```

<a id="sym-970041"></a>

## FNewToolMenuChoice::FNewToolMenuChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 90 · function

```
FNewToolMenuChoice::FNewToolMenuChoice(const FOnGetContent & InOnGetContent)
```

AST · строки 90–90

```
90 Инициализирует — : OnGetContent(InOnGetContent)
90 Пустое тело функции.
```

<a id="sym-970042"></a>

## FNewToolMenuChoice::FNewToolMenuChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 91 · function

```
FNewToolMenuChoice::FNewToolMenuChoice(const FNewToolMenuWidget & InNewToolMenuWidget)
```

AST · строки 91–91

```
91 Инициализирует — : NewToolMenuWidget(InNewToolMenuWidget)
91 Пустое тело функции.
```

<a id="sym-970043"></a>

## FNewToolMenuChoice::FNewToolMenuChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 92 · function

```
FNewToolMenuChoice::FNewToolMenuChoice(const FNewToolMenuDelegate & InNewToolMenu)
```

AST · строки 92–92

```
92 Инициализирует — : NewToolMenu(InNewToolMenu)
92 Пустое тело функции.
```

<a id="sym-970044"></a>

## FNewToolMenuChoice::FNewToolMenuChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 93 · function

```
FNewToolMenuChoice::FNewToolMenuChoice(const FNewMenuDelegate & InNewMenuLegacy)
```

AST · строки 93–93

```
93 Инициализирует — : NewMenuLegacy(InNewMenuLegacy)
93 Пустое тело функции.
```

<a id="sym-970045"></a>

## FToolUIActionChoice::FToolUIActionChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 104 · function

```
FToolUIActionChoice::FToolUIActionChoice()
```

AST · строки 104–104

```
104 Пустое тело функции.
```

<a id="sym-970046"></a>

## FToolUIActionChoice::FToolUIActionChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 105 · function

```
FToolUIActionChoice::FToolUIActionChoice(const FUIAction & InAction)
```

AST · строки 105–105

```
105 Инициализирует — : Action(InAction)
105 Пустое тело функции.
```

<a id="sym-970047"></a>

## FToolUIActionChoice::FToolUIActionChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 106 · function

```
FToolUIActionChoice::FToolUIActionChoice(const FExecuteAction & InExecuteAction)
```

AST · строки 106–106

```
106 Инициализирует — : Action(InExecuteAction)
106 Пустое тело функции.
```

<a id="sym-970048"></a>

## FToolUIActionChoice::FToolUIActionChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 107 · function

```
FToolUIActionChoice::FToolUIActionChoice(const FToolUIAction & InAction)
```

AST · строки 107–107

```
107 Инициализирует — : ToolAction(InAction)
107 Пустое тело функции.
```

<a id="sym-970049"></a>

## FToolUIActionChoice::FToolUIActionChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 108 · function

```
FToolUIActionChoice::FToolUIActionChoice(const FToolDynamicUIAction & InAction)
```

AST · строки 108–108

```
108 Инициализирует — : DynamicToolAction(InAction)
108 Пустое тело функции.
```

<a id="sym-970050"></a>

## FToolUIActionChoice::FToolUIActionChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 109 · function

```
FToolUIActionChoice::FToolUIActionChoice(const FToolMenuExecuteAction & InExecuteAction)
```

AST · строки 109–109

```
109 Инициализирует — : ToolAction(InExecuteAction)
109 Пустое тело функции.
```

<a id="sym-970051"></a>

## FToolUIActionChoice::FToolUIActionChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 110 · prototype

```
UE_API FToolUIActionChoice::FToolUIActionChoice(const TSharedPtr<const FUICommandInfo> & InCommand,const FUICommandList & InCommandList)
```

[Разбор связанной реализации](symbols-0970.md#sym-969735)

<a id="sym-970052"></a>

## FToolUIActionChoice::GetUIAction

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 112 · function

```
const FUIAction * FToolUIActionChoice::GetUIAction() const
```

AST · строки 112–115

```
114 Возвращает Action.IsSet() ? &Action.GetValue() : nullptr
```

<a id="sym-970053"></a>

## FToolUIActionChoice::GetToolUIAction

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 117 · function

```
const FToolUIAction * FToolUIActionChoice::GetToolUIAction() const
```

AST · строки 117–120

```
119 Возвращает ToolAction.IsSet() ? &ToolAction.GetValue() : nullptr
```

<a id="sym-970054"></a>

## FToolUIActionChoice::GetToolDynamicUIAction

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 122 · function

```
const FToolDynamicUIAction * FToolUIActionChoice::GetToolDynamicUIAction() const
```

AST · строки 122–125

```
124 Возвращает DynamicToolAction.IsSet() ? &DynamicToolAction.GetValue() : nullptr
```

<a id="sym-970055"></a>

## FNewSectionConstructChoice::FNewSectionConstructChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 135 · function

```
FNewSectionConstructChoice::FNewSectionConstructChoice()
```

AST · строки 135–135

```
135 Пустое тело функции.
```

<a id="sym-970056"></a>

## FNewSectionConstructChoice::FNewSectionConstructChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 136 · function

```
FNewSectionConstructChoice::FNewSectionConstructChoice(const FNewToolMenuDelegate & InNewToolMenuDelegate)
```

AST · строки 136–136

```
136 Инициализирует — : NewToolMenuDelegate(InNewToolMenuDelegate)
136 Пустое тело функции.
```

<a id="sym-970057"></a>

## FNewSectionConstructChoice::FNewSectionConstructChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 137 · function

```
FNewSectionConstructChoice::FNewSectionConstructChoice(const FNewToolMenuDelegateLegacy & InNewToolMenuDelegateLegacy)
```

AST · строки 137–137

```
137 Инициализирует — : NewToolMenuDelegateLegacy(InNewToolMenuDelegateLegacy)
137 Пустое тело функции.
```

<a id="sym-970058"></a>

## FNewSectionConstructChoice::FNewSectionConstructChoice

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 138 · function

```
FNewSectionConstructChoice::FNewSectionConstructChoice(const FNewToolBarDelegateLegacy & InNewToolBarDelegateLegacy)
```

AST · строки 138–138

```
138 Инициализирует — : NewToolBarDelegateLegacy(InNewToolBarDelegateLegacy)
138 Пустое тело функции.
```

<a id="sym-970059"></a>

## FNewSectionConstructChoice::IsBound

Source/Developer/ToolMenus/Public/ToolMenuDelegates.h, строка 144 · function

```
bool FNewSectionConstructChoice::IsBound() const
```

AST · строки 144–144

```
144 Возвращает NewToolMenuDelegate.IsBound() || NewToolMenuDelegateLegacy.IsBound() || NewToolBarDelegateLegacy.IsBound()
```

<a id="sym-970060"></a>

## FToolMenuEntrySubMenuData::FToolMenuEntrySubMenuData

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 35 · function

```
FToolMenuEntrySubMenuData::FToolMenuEntrySubMenuData()
```

AST · строки 35–40

```
35 Инициализирует — : bIsSubMenu(false), bOpenSubMenuOnClick(false), bAutoCollapse(false)
39 Пустое тело функции.
```

<a id="sym-970061"></a>

## FToolMenuEntryWidgetData::FToolMenuEntryWidgetData

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 101 · function

```
FToolMenuEntryWidgetData::FToolMenuEntryWidgetData()
```

AST · строки 101–106

```
101 Инициализирует — : bNoIndent(false), bSearchable(false), bNoPadding(false)
105 Пустое тело функции.
```

<a id="sym-970062"></a>

## FToolMenuVisibilityChoice::FToolMenuVisibilityChoice

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 140 · prototype

```
UE_API FToolMenuVisibilityChoice::FToolMenuVisibilityChoice()
```

[Разбор связанной реализации](symbols-0970.md#sym-969621)

<a id="sym-970063"></a>

## FToolMenuVisibilityChoice::FToolMenuVisibilityChoice

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 141 · prototype

```
UE_API FToolMenuVisibilityChoice::FToolMenuVisibilityChoice(const FToolMenuVisibilityChoice & Other)
```

[Разбор связанной реализации](symbols-0970.md#sym-969622)

<a id="sym-970064"></a>

## FToolMenuVisibilityChoice::FToolMenuVisibilityChoice

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 142 · prototype

```
UE_API FToolMenuVisibilityChoice::FToolMenuVisibilityChoice(const TAttribute<EVisibility> & InVisibility)
```

[Разбор связанной реализации](symbols-0970.md#sym-969623)

<a id="sym-970065"></a>

## FToolMenuVisibilityChoice::FToolMenuVisibilityChoice

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 143 · prototype

```
UE_API FToolMenuVisibilityChoice::FToolMenuVisibilityChoice(const TAttribute<bool> & InIsVisible)
```

[Разбор связанной реализации](symbols-0970.md#sym-969624)

<a id="sym-970066"></a>

## FToolMenuVisibilityChoice::FToolMenuVisibilityChoice

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 144 · prototype

```
UE_API FToolMenuVisibilityChoice::FToolMenuVisibilityChoice(const FIsActionButtonVisible & InIsActionButtonVisible)
```

[Разбор связанной реализации](symbols-0970.md#sym-969625)

<a id="sym-970067"></a>

## FToolMenuVisibilityChoice::ToVisibilityAttribute

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 146 · prototype

```
UE_API TAttribute<EVisibility> FToolMenuVisibilityChoice::ToVisibilityAttribute() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969628)

<a id="sym-970068"></a>

## FToolMenuVisibilityChoice::operator TAttribute<EVisibility>

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 147 · function

```
FToolMenuVisibilityChoice::operator TAttribute<EVisibility>() const
```

Возвращает результат ToVisibilityAttribute без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 147–147

```
147 Возвращает ToVisibilityAttribute()
```

<a id="sym-970069"></a>

## FToolMenuVisibilityChoice::operator =

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 149 · prototype

```
UE_API FToolMenuVisibilityChoice & FToolMenuVisibilityChoice::operator =(TFunction<EVisibility ()> VisibilityFunc)
```

[Разбор связанной реализации](symbols-0970.md#sym-969626)

<a id="sym-970070"></a>

## FToolMenuVisibilityChoice::operator =

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 150 · prototype

```
UE_API FToolMenuVisibilityChoice & FToolMenuVisibilityChoice::operator =(TFunction<bool ()> IsVisibleFunc)
```

[Разбор связанной реализации](symbols-0970.md#sym-969627)

<a id="sym-970071"></a>

## FToolMenuVisibilityChoice::IsSet

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 152 · prototype

```
UE_API bool FToolMenuVisibilityChoice::IsSet() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969631)

<a id="sym-970072"></a>

## FToolMenuVisibilityChoice::Get

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 153 · prototype

```
UE_API EVisibility FToolMenuVisibilityChoice::Get() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969632)

<a id="sym-970073"></a>

## FToolMenuEntry::FToolMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 169 · prototype

```
UE_API FToolMenuEntry::FToolMenuEntry()
```

[Разбор связанной реализации](symbols-0970.md#sym-969633)

<a id="sym-970074"></a>

## FToolMenuEntry::FToolMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 170 · prototype

```
UE_API FToolMenuEntry::FToolMenuEntry(const FToolMenuOwner InOwner,const FName InName,EMultiBlockType InType)
```

[Разбор связанной реализации](symbols-0970.md#sym-969634)

<a id="sym-970075"></a>

## FToolMenuEntry::FToolMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 172 · prototype

```
UE_API FToolMenuEntry::FToolMenuEntry(const FToolMenuEntry &)
```

[Разбор связанной реализации](symbols-0970.md#sym-969635)

<a id="sym-970076"></a>

## FToolMenuEntry::FToolMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 173 · prototype

```
UE_API FToolMenuEntry::FToolMenuEntry(FToolMenuEntry &&)
```

[Разбор связанной реализации](symbols-0970.md#sym-969636)

<a id="sym-970077"></a>

## FToolMenuEntry::operator =

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 175 · prototype

```
UE_API FToolMenuEntry & FToolMenuEntry::operator =(const FToolMenuEntry &)
```

[Разбор связанной реализации](symbols-0970.md#sym-969637)

<a id="sym-970078"></a>

## FToolMenuEntry::operator =

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 176 · prototype

```
UE_API FToolMenuEntry & FToolMenuEntry::operator =(FToolMenuEntry &&)
```

[Разбор связанной реализации](symbols-0970.md#sym-969638)

<a id="sym-970079"></a>

## FToolMenuEntry::InitMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 178 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitMenuEntry(const FName InName,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const TAttribute<FSlateIcon> & InIcon,const FToolUIActionChoice & InAction,const EUserInterfaceActionType UserInterfaceActionType=EUserInterfaceActionType::Button,const FName InTutorialHighlightName=NAME_None,const TOptional<FText> & InInputBindingOverride=TOptional<FText> ())
```

[Разбор связанной реализации](symbols-0970.md#sym-969644)

<a id="sym-970080"></a>

## FToolMenuEntry::InitMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 179 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitMenuEntry(const TSharedPtr<const FUICommandInfo> & InCommand,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIconOverride=TAttribute<FSlateIcon> (),const FName InTutorialHighlightName=NAME_None,const TOptional<FName> InNameOverride=TOptional<FName> ())
```

[Разбор связанной реализации](symbols-0970.md#sym-969645)

<a id="sym-970081"></a>

## FToolMenuEntry::InitMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 180 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitMenuEntry(const FName InNameOverride,const TSharedPtr<const FUICommandInfo> & InCommand,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIconOverride=TAttribute<FSlateIcon> (),const FName InTutorialHighlightName=NAME_None)
```

[Разбор связанной реализации](symbols-0970.md#sym-969646)

<a id="sym-970082"></a>

## FToolMenuEntry::InitMenuEntryWithCommandList

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 181 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitMenuEntryWithCommandList(const TSharedPtr<const FUICommandInfo> & InCommand,const TSharedPtr<const FUICommandList> & InCommandList,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIconOverride=TAttribute<FSlateIcon> (),const FName InTutorialHighlightName=NAME_None,const TOptional<FName> InNameOverride=TOptional<FName> ())
```

[Разбор связанной реализации](symbols-0970.md#sym-969647)

<a id="sym-970083"></a>

## FToolMenuEntry::InitMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 182 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitMenuEntry(const FName InName,const FToolUIActionChoice & InAction,const TSharedRef<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0970.md#sym-969648)

<a id="sym-970084"></a>

## FToolMenuEntry::InitDynamicEntry

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 183 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitDynamicEntry(const FName InName,const FNewToolMenuSectionDelegate & InConstruct)
```

[Разбор связанной реализации](symbols-0970.md#sym-969650)

<a id="sym-970085"></a>

## FToolMenuEntry::InitSubMenu

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 185 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitSubMenu(const FName InName,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FNewToolMenuChoice & InMakeMenu,const FToolUIActionChoice & InAction,const EUserInterfaceActionType InUserInterfaceActionType,bool bInOpenSubMenuOnClick=false,const TAttribute<FSlateIcon> & InIcon=TAttribute<FSlateIcon> (),const bool bShouldCloseWindowAfterMenuSelection=true)
```

[Разбор связанной реализации](symbols-0970.md#sym-969651)

<a id="sym-970086"></a>

## FToolMenuEntry::InitSubMenu

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 186 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitSubMenu(const FName InName,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FNewToolMenuChoice & InMakeMenu,bool bInOpenSubMenuOnClick=false,const TAttribute<FSlateIcon> & InIcon=TAttribute<FSlateIcon> (),const bool bShouldCloseWindowAfterMenuSelection=true,const FName InTutorialHighlightName=NAME_None)
```

[Разбор связанной реализации](symbols-0970.md#sym-969652)

<a id="sym-970087"></a>

## FToolMenuEntry::InitSubMenu

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 187 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitSubMenu(const FName InName,const FToolUIActionChoice & InAction,const TSharedRef<SWidget> & InWidget,const FNewToolMenuChoice & InMakeMenu,bool bShouldCloseWindowAfterMenuSelection=true)
```

[Разбор связанной реализации](symbols-0970.md#sym-969653)

<a id="sym-970088"></a>

## FToolMenuEntry::InitToolBarButton

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 189 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitToolBarButton(const FName InName,const FToolUIActionChoice & InAction,const TAttribute<FText> & InLabel=TAttribute<FText> (),const TAttribute<FText> & InToolTip=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIcon=TAttribute<FSlateIcon> (),const EUserInterfaceActionType UserInterfaceActionType=EUserInterfaceActionType::Button,FName InTutorialHighlightName=NAME_None)
```

[Разбор связанной реализации](symbols-0970.md#sym-969655)

<a id="sym-970089"></a>

## FToolMenuEntry::InitToolBarButton

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 190 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitToolBarButton(const TSharedPtr<const FUICommandInfo> & InCommand,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIconOverride=TAttribute<FSlateIcon> (),FName InTutorialHighlightName=NAME_None,const TOptional<FName> InNameOverride=TOptional<FName> ())
```

[Разбор связанной реализации](symbols-0970.md#sym-969656)

<a id="sym-970090"></a>

## FToolMenuEntry::InitComboButton

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 191 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitComboButton(const FName InName,const FToolUIActionChoice & InAction,const FNewToolMenuChoice & InMenuContentGenerator,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIconOverride=TAttribute<FSlateIcon> (),bool bInSimpleComboBox=false,FName InTutorialHighlightName=NAME_None)
```

[Разбор связанной реализации](symbols-0970.md#sym-969657)

<a id="sym-970091"></a>

## FToolMenuEntry::InitSeparator

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 193 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitSeparator(const FName InName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969658)

<a id="sym-970092"></a>

## FToolMenuEntry::InitWidget

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 195 · prototype

```
UE_API FToolMenuEntry FToolMenuEntry::InitWidget(const FName InName,const TSharedRef<SWidget> & InWidget,const FText & Label,bool bNoIndent=false,bool bSearchable=true,bool bNoPadding=false,const FText & InToolTipText=FText ())
```

[Разбор связанной реализации](symbols-0970.md#sym-969659)

<a id="sym-970093"></a>

## FToolMenuEntry::IsSubMenu

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 197 · function

```
bool FToolMenuEntry::IsSubMenu() const
```

AST · строки 197–197

```
197 Возвращает SubMenuData.bIsSubMenu
```

<a id="sym-970094"></a>

## FToolMenuEntry::IsConstructLegacy

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 199 · function

```
bool FToolMenuEntry::IsConstructLegacy() const
```

Возвращает результат ConstructLegacy.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 199–199

```
199 Возвращает ConstructLegacy.IsBound()
```

<a id="sym-970095"></a>

## FToolMenuEntry::GetCheckState

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 205 · prototype

```
UE_API ECheckBoxState FToolMenuEntry::GetCheckState(const FToolMenuContext & InContext) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969639)

Комментарий исходника

```
Get the checked state of this entry by calling underlying commands and delegates.

@return: the checked state of this entry.
```

<a id="sym-970096"></a>

## FToolMenuEntry::GetActionForCommand

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 207 · prototype

```
UE_API const FUIAction * FToolMenuEntry::GetActionForCommand(const FToolMenuContext & InContext,TSharedPtr<const FUICommandList> & OutCommandList) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969640)

<a id="sym-970097"></a>

## FToolMenuEntry::SetCommandList

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 209 · prototype

```
UE_API void FToolMenuEntry::SetCommandList(const TSharedPtr<const FUICommandList> & InCommandList)
```

[Разбор связанной реализации](symbols-0970.md#sym-969641)

<a id="sym-970098"></a>

## FToolMenuEntry::AddKeybindFromCommand

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 211 · prototype

```
UE_API void FToolMenuEntry::AddKeybindFromCommand(const TSharedPtr<const FUICommandInfo> & InCommand)
```

[Разбор связанной реализации](symbols-0970.md#sym-969642)

<a id="sym-970099"></a>

## FToolMenuEntry::IsCommandKeybindOnly

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 213 · prototype

```
UE_API bool FToolMenuEntry::IsCommandKeybindOnly() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969663)

<a id="sym-970100"></a>

## FToolMenuEntry::CommandAcceptsInput

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 214 · prototype

```
UE_API bool FToolMenuEntry::CommandAcceptsInput(const FKeyEvent & InKeyEvent) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969664)

<a id="sym-970101"></a>

## FToolMenuEntry::TryExecuteToolUIAction

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 215 · prototype

```
UE_API bool FToolMenuEntry::TryExecuteToolUIAction(const FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0970.md#sym-969665)

<a id="sym-970102"></a>

## FToolMenuEntry::SetShowInToolbarTopLevel

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 233 · prototype

```
UE_API void FToolMenuEntry::SetShowInToolbarTopLevel(TAttribute<bool> InTopLevel)
```

[Разбор связанной реализации](symbols-0970.md#sym-969666)

Комментарий исходника

```
Show this menu entry in the top-level toolbar section of a toolbar.

Entries of a toolbar submenu can be raised to the top-level of the toolbar. Such top-level entries appear in the
toolbar to the right of the submenu they belong to.

This flag only effects entries within submenus of toolbar-type ToolMenus.

THIS AFFECTS STYLING. When an entry is raised to the top level of a toolbar, the ".Raised" suffix is added to
the style name that would otherwise have been applied.

@param InTopLevel True shows the entry in the top-level next to its submenu, false (default) only displays it in
the submenu itself. Pass a delegate to drive the top-level state from code.
```

<a id="sym-970103"></a>

## FToolMenuEntry::SetCommand

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 237 · prototype

```
UE_API void FToolMenuEntry::SetCommand(const TSharedPtr<const FUICommandInfo> & InCommand,TOptional<FName> InName,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const TAttribute<FSlateIcon> & InIcon)
```

[Разбор связанной реализации](symbols-0970.md#sym-969643)

<a id="sym-970104"></a>

## FToolMenuEntry::ResetActions

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 239 · prototype

```
UE_API void FToolMenuEntry::ResetActions()
```

[Разбор связанной реализации](symbols-0970.md#sym-969661)

<a id="sym-970105"></a>

## FToolMenuEntry::IsScriptObjectDynamicConstruct

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 241 · prototype

```
UE_API bool FToolMenuEntry::IsScriptObjectDynamicConstruct() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969667)

<a id="sym-970106"></a>

## FToolMenuEntry::IsNonLegacyDynamicConstruct

Source/Developer/ToolMenus/Public/ToolMenuEntry.h, строка 243 · prototype

```
UE_API bool FToolMenuEntry::IsNonLegacyDynamicConstruct() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969662)

<a id="sym-970107"></a>

## FScriptSlateIcon::FScriptSlateIcon

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 32 · prototype

```
UE_API FScriptSlateIcon::FScriptSlateIcon()
```

[Разбор связанной реализации](symbols-0970.md#sym-969668)

<a id="sym-970108"></a>

## FScriptSlateIcon::FScriptSlateIcon

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 33 · prototype

```
UE_API FScriptSlateIcon::FScriptSlateIcon(const FName InStyleSetName,const FName InStyleName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969669)

<a id="sym-970109"></a>

## FScriptSlateIcon::FScriptSlateIcon

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 34 · prototype

```
UE_API FScriptSlateIcon::FScriptSlateIcon(const FName InStyleSetName,const FName InStyleName,const FName InSmallStyleName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969670)

<a id="sym-970110"></a>

## FScriptSlateIcon::operator FSlateIcon

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 45 · function

```
FScriptSlateIcon::operator FSlateIcon() const
```

Возвращает результат GetSlateIcon без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 45–45

```
45 Возвращает GetSlateIcon()
```

<a id="sym-970111"></a>

## FScriptSlateIcon::GetSlateIcon

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 47 · prototype

```
UE_API FSlateIcon FScriptSlateIcon::GetSlateIcon() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969671)

<a id="sym-970112"></a>

## FToolMenuEntryScriptDataAdvanced::FToolMenuEntryScriptDataAdvanced

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 57 · prototype

```
UE_API FToolMenuEntryScriptDataAdvanced::FToolMenuEntryScriptDataAdvanced()
```

[Разбор связанной реализации](symbols-0970.md#sym-969686)

<a id="sym-970113"></a>

## UToolMenuEntryScript::Execute

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 128 · prototype

```
UE_API void UToolMenuEntryScript::Execute(const FToolMenuContext & Context)
```

Явное объявление · строки 128–128

```
128 Объявляет событие UToolMenuEntryScript::Execute для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-970114"></a>

## UToolMenuEntryScript::CanExecute

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 131 · prototype

```
UE_API bool UToolMenuEntryScript::CanExecute(const FToolMenuContext & Context) const
```

Явное объявление · строки 131–131

```
131 Событие UToolMenuEntryScript::CanExecute допускает переопределение в Blueprint. Нативная точка реализации — CanExecute_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0971.md#sym-970115)

<a id="sym-970115"></a>

## UToolMenuEntryScript::CanExecute_Implementation

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 132 · function

```
bool UToolMenuEntryScript::CanExecute_Implementation(const FToolMenuContext & Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 132–132

```
132 Возвращает true
```

<a id="sym-970116"></a>

## UToolMenuEntryScript::GetCheckState

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 135 · prototype

```
UE_API ECheckBoxState UToolMenuEntryScript::GetCheckState(const FToolMenuContext & Context) const
```

Явное объявление · строки 135–135

```
135 Событие UToolMenuEntryScript::GetCheckState допускает переопределение в Blueprint. Нативная точка реализации — GetCheckState_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0971.md#sym-970117)

<a id="sym-970117"></a>

## UToolMenuEntryScript::GetCheckState_Implementation

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 136 · function

```
ECheckBoxState UToolMenuEntryScript::GetCheckState_Implementation(const FToolMenuContext & Context) const
```

AST · строки 136–136

```
136 Возвращает ECheckBoxState::Undetermined
```

<a id="sym-970118"></a>

## UToolMenuEntryScript::IsVisible

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 139 · prototype

```
UE_API bool UToolMenuEntryScript::IsVisible(const FToolMenuContext & Context) const
```

Явное объявление · строки 139–139

```
139 Событие UToolMenuEntryScript::IsVisible допускает переопределение в Blueprint. Нативная точка реализации — IsVisible_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0971.md#sym-970119)

<a id="sym-970119"></a>

## UToolMenuEntryScript::IsVisible_Implementation

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 140 · function

```
bool UToolMenuEntryScript::IsVisible_Implementation(const FToolMenuContext & Context) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 140–140

```
140 Возвращает true
```

<a id="sym-970120"></a>

## UToolMenuEntryScript::GetLabel

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 143 · prototype

```
UE_API FText UToolMenuEntryScript::GetLabel(const FToolMenuContext & Context) const
```

Явное объявление · строки 143–143

```
143 Событие UToolMenuEntryScript::GetLabel допускает переопределение в Blueprint. Нативная точка реализации — GetLabel_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0971.md#sym-970121)

<a id="sym-970121"></a>

## UToolMenuEntryScript::GetLabel_Implementation

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 144 · function

```
FText UToolMenuEntryScript::GetLabel_Implementation(const FToolMenuContext & Context) const
```

AST · строки 144–144

```
144 Возвращает Data.Label
```

<a id="sym-970122"></a>

## UToolMenuEntryScript::GetToolTip

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 147 · prototype

```
UE_API FText UToolMenuEntryScript::GetToolTip(const FToolMenuContext & Context) const
```

Явное объявление · строки 147–147

```
147 Событие UToolMenuEntryScript::GetToolTip допускает переопределение в Blueprint. Нативная точка реализации — GetToolTip_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0971.md#sym-970123)

<a id="sym-970123"></a>

## UToolMenuEntryScript::GetToolTip_Implementation

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 148 · function

```
FText UToolMenuEntryScript::GetToolTip_Implementation(const FToolMenuContext & Context) const
```

AST · строки 148–148

```
148 Возвращает Data.ToolTip
```

<a id="sym-970124"></a>

## UToolMenuEntryScript::GetIcon

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 151 · prototype

```
UE_API FScriptSlateIcon UToolMenuEntryScript::GetIcon(const FToolMenuContext & Context) const
```

Явное объявление · строки 151–151

```
151 Событие UToolMenuEntryScript::GetIcon допускает переопределение в Blueprint. Нативная точка реализации — GetIcon_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0971.md#sym-970125)

<a id="sym-970125"></a>

## UToolMenuEntryScript::GetIcon_Implementation

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 152 · function

```
FScriptSlateIcon UToolMenuEntryScript::GetIcon_Implementation(const FToolMenuContext & Context) const
```

AST · строки 152–152

```
152 Возвращает Data.Icon
```

<a id="sym-970126"></a>

## UToolMenuEntryScript::ConstructMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 155 · prototype

```
UE_API void UToolMenuEntryScript::ConstructMenuEntry(UToolMenu * Menu,const FName SectionName,const FToolMenuContext & Context)
```

Явное объявление · строки 155–155

```
155 Объявляет событие UToolMenuEntryScript::ConstructMenuEntry для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-970127"></a>

## UToolMenuEntryScript::RegisterMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 158 · prototype

```
UE_API void UToolMenuEntryScript::RegisterMenuEntry()
```

[Разбор связанной реализации](symbols-0970.md#sym-969682)

<a id="sym-970128"></a>

## UToolMenuEntryScript::UnregisterMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 161 · prototype

```
UE_API void UToolMenuEntryScript::UnregisterMenuEntry()
```

[Разбор связанной реализации](symbols-0970.md#sym-969683)

<a id="sym-970129"></a>

## UToolMenuEntryScript::InitEntry

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 164 · prototype

```
UE_API void UToolMenuEntryScript::InitEntry(const FName OwnerName,const FName Menu,const FName Section,const FName Name,const FText & Label=FText (),const FText & ToolTip=FText ())
```

[Разбор связанной реализации](symbols-0970.md#sym-969684)

<a id="sym-970130"></a>

## UToolMenuEntryScript::ShowInToolbarTopLevel

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 167 · prototype

```
UE_API bool UToolMenuEntryScript::ShowInToolbarTopLevel(const FToolMenuContext & Context) const
```

Явное объявление · строки 167–167

```
167 Событие UToolMenuEntryScript::ShowInToolbarTopLevel допускает переопределение в Blueprint. Нативная точка реализации — ShowInToolbarTopLevel_Implementation. Переопределение в графе может явно вызвать родительское поведение.
```

[Нативный обработчик](symbols-0971.md#sym-970131)

<a id="sym-970131"></a>

## UToolMenuEntryScript::ShowInToolbarTopLevel_Implementation

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 168 · function

```
bool UToolMenuEntryScript::ShowInToolbarTopLevel_Implementation(const FToolMenuContext & Context) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 168–171

```
170 Возвращает false
```

<a id="sym-970132"></a>

## UToolMenuEntryScript::CanSafelyRouteCall

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 173 · function

```
bool UToolMenuEntryScript::CanSafelyRouteCall()
```

AST · строки 173–173

```
173 Возвращает !(GIntraFrameDebuggingGameThread || IsUnreachable() || FUObjectThreadContext::Get().IsRoutingPostLoad)
```

<a id="sym-970133"></a>

## UToolMenuEntryScript::GetIfCanSafelyRouteCall

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 175 · prototype

```
UE_API UToolMenuEntryScript * UToolMenuEntryScript::GetIfCanSafelyRouteCall(const TWeakObjectPtr<UToolMenuEntryScript> & InWeak)
```

[Разбор связанной реализации](symbols-0970.md#sym-969672)

<a id="sym-970134"></a>

## UToolMenuEntryScript::CreateLabelAttribute

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 183 · prototype

```
UE_API TAttribute<FText> UToolMenuEntryScript::CreateLabelAttribute(FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-0970.md#sym-969673)

<a id="sym-970135"></a>

## UToolMenuEntryScript::CreateToolTipAttribute

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 185 · prototype

```
UE_API TAttribute<FText> UToolMenuEntryScript::CreateToolTipAttribute(FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-0970.md#sym-969675)

<a id="sym-970136"></a>

## UToolMenuEntryScript::CreateIconAttribute

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 187 · prototype

```
UE_API TAttribute<FSlateIcon> UToolMenuEntryScript::CreateIconAttribute(FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-0970.md#sym-969677)

<a id="sym-970137"></a>

## UToolMenuEntryScript::CreateShowInToolbarTopLevelAttribute

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 189 · prototype

```
UE_API TAttribute<bool> UToolMenuEntryScript::CreateShowInToolbarTopLevelAttribute(FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-0970.md#sym-969679)

<a id="sym-970138"></a>

## UToolMenuEntryScript::ToMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 191 · prototype

```
UE_API void UToolMenuEntryScript::ToMenuEntry(FToolMenuEntry & Output)
```

[Разбор связанной реализации](symbols-0970.md#sym-969685)

<a id="sym-970139"></a>

## UToolMenuEntryScript::IsDynamicConstruct

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 193 · prototype

```
UE_API bool UToolMenuEntryScript::IsDynamicConstruct() const
```

Реализация для этой записи пока не установлена.

<a id="sym-970140"></a>

## UToolMenuEntryScript::GetSlateIcon

Source/Developer/ToolMenus/Public/ToolMenuEntryScript.h, строка 195 · prototype

```
UE_API FSlateIcon UToolMenuEntryScript::GetSlateIcon(const FToolMenuContext & Context) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969681)

<a id="sym-970141"></a>

## UE::ToolMenus::FToolMenuIterationInfo::FToolMenuIterationInfo

Source/Developer/ToolMenus/Public/ToolMenuIteration.h, строка 18 · prototype

```
UE::ToolMenus::FToolMenuIterationInfo::FToolMenuIterationInfo(const UToolMenu & InMenu,const FToolMenuSection & InSection,const FToolMenuEntry & InEntry)
```

[Разбор связанной реализации](symbols-0970.md#sym-969690)

<a id="sym-970142"></a>

## UE::ToolMenus::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/ToolMenus/Public/ToolMenuIteration.h, строка 25 · prototype

```
UE::ToolMenus::DECLARE_DELEGATE_RetVal_OneParam(bool,FToolMenuVisitor,const FToolMenuIterationInfo & IterationInfo)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FToolMenuVisitor,const FToolMenuIterationInfo & IterationInfo). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-970143"></a>

## UE::ToolMenus::VisitMenuEntries

Source/Developer/ToolMenus/Public/ToolMenuIteration.h, строка 27 · prototype

```
void UE::ToolMenus::VisitMenuEntries(UToolMenus * InToolMenus,const FName InMenuName,const FToolMenuContext & InContext,const FToolMenuVisitor & InVisitor)
```

[Разбор связанной реализации](symbols-0970.md#sym-969691)

<a id="sym-970144"></a>

## FToolMenuStringCommand::FToolMenuStringCommand

Source/Developer/ToolMenus/Public/ToolMenuMisc.h, строка 27 · function

```
FToolMenuStringCommand::FToolMenuStringCommand()
```

AST · строки 27–27

```
27 Инициализирует — : Type(EToolMenuStringCommandType::Command)
27 Пустое тело функции.
```

<a id="sym-970145"></a>

## FToolMenuStringCommand::FToolMenuStringCommand

Source/Developer/ToolMenus/Public/ToolMenuMisc.h, строка 29 · function

```
FToolMenuStringCommand::FToolMenuStringCommand(EToolMenuStringCommandType InType,FName InCustomType,const FString & InString)
```

AST · строки 29–34

```
29 Инициализирует — : Type(InType), CustomType(InCustomType), String(InString)
33 Пустое тело функции.
```

<a id="sym-970146"></a>

## FToolMenuStringCommand::IsBound

Source/Developer/ToolMenus/Public/ToolMenuMisc.h, строка 52 · function

```
bool FToolMenuStringCommand::IsBound() const
```

AST · строки 52–52

```
52 Возвращает String.Len() > 0
```

<a id="sym-970147"></a>

## FToolMenuStringCommand::ToExecuteAction

Source/Developer/ToolMenus/Public/ToolMenuMisc.h, строка 54 · prototype

```
UE_API FExecuteAction FToolMenuStringCommand::ToExecuteAction(FName MenuName,const FToolMenuContext & Context) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969734)

<a id="sym-970148"></a>

## FToolMenuStringCommand::GetTypeName

Source/Developer/ToolMenus/Public/ToolMenuMisc.h, строка 56 · prototype

```
UE_API FName FToolMenuStringCommand::GetTypeName() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969733)

<a id="sym-970149"></a>

## ENUM_CLASS_FLAGS

Source/Developer/ToolMenus/Public/ToolMenuMisc.h, строка 78 · prototype

```
ENUM_CLASS_FLAGS(EToolMenuInsertFallback)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-970150"></a>

## FToolMenuInsert::FToolMenuInsert

Source/Developer/ToolMenus/Public/ToolMenuMisc.h, строка 85 · function

```
FToolMenuInsert::FToolMenuInsert()
```

AST · строки 85–85

```
85 Инициализирует — : Position(EToolMenuInsertType::Default)
85 Пустое тело функции.
```

<a id="sym-970151"></a>

## FToolMenuInsert::FToolMenuInsert

Source/Developer/ToolMenus/Public/ToolMenuMisc.h, строка 86 · function

```
FToolMenuInsert::FToolMenuInsert(FName InName,EToolMenuInsertType InPosition)
```

AST · строки 86–86

```
86 Инициализирует — : Name(InName), Position(InPosition)
86 Пустое тело функции.
```

<a id="sym-970152"></a>

## FToolMenuInsert::operator ==

Source/Developer/ToolMenus/Public/ToolMenuMisc.h, строка 100 · function

```
bool FToolMenuInsert::operator ==(const FToolMenuInsert & Other) const
```

AST · строки 100–103

```
102 Возвращает Other.Name == Name && Other.Position == Position
```

<a id="sym-970153"></a>

## FToolMenuInsert::operator !=

Source/Developer/ToolMenus/Public/ToolMenuMisc.h, строка 105 · function

```
bool FToolMenuInsert::operator !=(const FToolMenuInsert & Other) const
```

AST · строки 105–108

```
107 Возвращает Other.Name != Name || Other.Position != Position
```

<a id="sym-970154"></a>

## FToolMenuInsert::IsDefault

Source/Developer/ToolMenus/Public/ToolMenuMisc.h, строка 110 · function

```
bool FToolMenuInsert::IsDefault() const
```

Результат определяет оператор == для левого операнда Position и правого операнда EToolMenuInsertType::Default.

AST · строки 110–113

```
112 Возвращает Position == EToolMenuInsertType::Default
```

<a id="sym-970155"></a>

## FToolMenuInsert::IsBeforeOrAfter

Source/Developer/ToolMenus/Public/ToolMenuMisc.h, строка 115 · function

```
bool FToolMenuInsert::IsBeforeOrAfter() const
```

AST · строки 115–118

```
117 Возвращает Position == EToolMenuInsertType::Before || Position == EToolMenuInsertType::After
```

<a id="sym-970156"></a>

## FToolMenuOwner::FToolMenuOwner

Source/Developer/ToolMenus/Public/ToolMenuOwner.h, строка 35 · function

```
FToolMenuOwner::FToolMenuOwner()
```

Границы Ctags · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-970157"></a>

## FToolMenuOwner::FToolMenuOwner

Source/Developer/ToolMenus/Public/ToolMenuOwner.h, строка 36 · function

```
FToolMenuOwner::FToolMenuOwner(void * InPointer)
```

Границы Ctags · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-970158"></a>

## FToolMenuOwner::FToolMenuOwner

Source/Developer/ToolMenus/Public/ToolMenuOwner.h, строка 38 · function

```
FToolMenuOwner::FToolMenuOwner(const WIDECHAR * InValue)
```

AST · строки 38–38

```
38 Инициализирует — : FToolMenuOwner(FName(InValue))
38 Пустое тело функции.
```

<a id="sym-970159"></a>

## FToolMenuOwner::FToolMenuOwner

Source/Developer/ToolMenus/Public/ToolMenuOwner.h, строка 39 · function

```
FToolMenuOwner::FToolMenuOwner(const ANSICHAR * InValue)
```

AST · строки 39–39

```
39 Инициализирует — : FToolMenuOwner(FName(InValue))
39 Пустое тело функции.
```

<a id="sym-970160"></a>

## FToolMenuOwner::FToolMenuOwner

Source/Developer/ToolMenus/Public/ToolMenuOwner.h, строка 41 · function

```
FToolMenuOwner::FToolMenuOwner(const FName InValue)
```

AST · строки 41–54

```
43 Если (InValue == NAME_None)
45   Записывает в ValueInt64 значение 0
46   Записывает в ValueType значение EValueType::None
48 Иначе
50   Записывает в ValueName.Index значение InValue.GetComparisonIndex().ToUnstableInt()
51   Записывает в ValueName.Number значение InValue.GetNumber()
52   Записывает в ValueType значение EValueType::Name
```

<a id="sym-970161"></a>

## FToolMenuOwner::operator ==

Source/Developer/ToolMenus/Public/ToolMenuOwner.h, строка 56 · function

```
bool FToolMenuOwner::operator ==(const FToolMenuOwner & Other) const
```

AST · строки 56–59

```
58 Возвращает Other.ValueInt64 == ValueInt64 && Other.ValueType == ValueType
```

<a id="sym-970162"></a>

## FToolMenuOwner::operator !=

Source/Developer/ToolMenus/Public/ToolMenuOwner.h, строка 61 · function

```
bool FToolMenuOwner::operator !=(const FToolMenuOwner & Other) const
```

AST · строки 61–64

```
63 Возвращает Other.ValueInt64 != ValueInt64 || Other.ValueType != ValueType
```

<a id="sym-970163"></a>

## GetTypeHash

Source/Developer/ToolMenus/Public/ToolMenuOwner.h, строка 66 · function

```
uint32 GetTypeHash(const FToolMenuOwner & Key)
```

Возвращает результат GetTypeHash с аргументами Key.ValueInt64. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает GetTypeHash(Key.ValueInt64)
```

<a id="sym-970164"></a>

## FToolMenuOwner::IsSet

Source/Developer/ToolMenus/Public/ToolMenuOwner.h, строка 71 · function

```
bool FToolMenuOwner::IsSet() const
```

Результат определяет оператор != для левого операнда ValueInt64 и правого операнда 0.

AST · строки 71–71

```
71 Возвращает ValueInt64 != 0
```

<a id="sym-970165"></a>

## FToolMenuOwner::TryGetName

Source/Developer/ToolMenus/Public/ToolMenuOwner.h, строка 73 · function

```
FName FToolMenuOwner::TryGetName() const
```

AST · строки 73–82

```
75 Если (ValueType == EValueType::Name)
77   Объявляет — const FNameEntryId EntryId = FNameEntryId::FromUnstableInt(ValueName.Index);
78   Возвращает FName(EntryId, EntryId, ValueName.Number)
81 Возвращает NAME_None
```

<a id="sym-970166"></a>

## UToolMenuSectionDynamic::ConstructSections

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 23 · prototype

```
UE_API void UToolMenuSectionDynamic::ConstructSections(UToolMenu * Menu,const FToolMenuContext & Context)
```

Явное объявление · строки 23–23

```
23 Объявляет событие UToolMenuSectionDynamic::ConstructSections для реализации графом Blueprint. При вызове используется обработчик экземпляра, если он задан. Конкретные операции принадлежат графу соответствующего класса.
```

<a id="sym-970167"></a>

## FToolMenuSection::FToolMenuSection

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 42 · prototype

```
UE_API FToolMenuSection::FToolMenuSection()
```

[Разбор связанной реализации](symbols-0970.md#sym-969692)

<a id="sym-970168"></a>

## FToolMenuSection::InitSection

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 44 · prototype

```
UE_API void FToolMenuSection::InitSection(const FName InName,const TAttribute<FText> & InLabel,const FToolMenuInsert InPosition)
```

[Разбор связанной реализации](symbols-0970.md#sym-969693)

<a id="sym-970169"></a>

## FToolMenuSection::AddEntryObject

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 46 · prototype

```
UE_API FToolMenuEntry & FToolMenuSection::AddEntryObject(UToolMenuEntryScript * InObject)
```

[Разбор связанной реализации](symbols-0970.md#sym-969697)

<a id="sym-970170"></a>

## FToolMenuSection::AddEntry

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 47 · prototype

```
UE_API FToolMenuEntry & FToolMenuSection::AddEntry(const FToolMenuEntry & Args)
```

[Разбор связанной реализации](symbols-0970.md#sym-969696)

<a id="sym-970171"></a>

## FToolMenuSection::AddMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 62 · prototype

```
UE_API FToolMenuEntry & FToolMenuSection::AddMenuEntry(const FName InName,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const TAttribute<FSlateIcon> & InIcon,const FToolUIActionChoice & InAction,const EUserInterfaceActionType UserInterfaceActionType=EUserInterfaceActionType::Button,const FName InTutorialHighlightName=NAME_None,const TOptional<FText> & InInputBindingOverride=TOptional<FText> ())
```

[Разбор связанной реализации](symbols-0970.md#sym-969698)

Комментарий исходника

```
Add a menu entry to this section.

@param InName The FName of the added entry used to identify it.
@param InLabel The user-visible label of this entry.
@param InToolTip The user-visible tooltip of this entry.
@param InIcon The user-visible icon of this entry.
@param InAction The delegates to call to make this entry interactive. Supports more than just on-click delegates. See FToolUIActionChoice for more information.
@param UserInterfaceActionType The type of user interface element (such as a checkbox) to use for this entry. See EUserInterfaceActionType for more options.
@param InTutorialHighlightName The tutorial highlight key
@param InInputBindingOverride The key-binding reminder
@return A reference to the added menu entry.
```

<a id="sym-970172"></a>

## FToolMenuSection::AddMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 63 · prototype

```
UE_API FToolMenuEntry & FToolMenuSection::AddMenuEntry(const TSharedPtr<const FUICommandInfo> & InCommand,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIconOverride=TAttribute<FSlateIcon> (),const FName InTutorialHighlightName=NAME_None,const TOptional<FName> InNameOverride=TOptional<FName> ())
```

[Разбор связанной реализации](symbols-0970.md#sym-969699)

<a id="sym-970173"></a>

## FToolMenuSection::AddMenuEntry

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 64 · prototype

```
UE_API FToolMenuEntry & FToolMenuSection::AddMenuEntry(const FName InNameOverride,const TSharedPtr<const FUICommandInfo> & InCommand,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIconOverride=TAttribute<FSlateIcon> (),const FName InTutorialHighlightName=NAME_None)
```

[Разбор связанной реализации](symbols-0970.md#sym-969700)

<a id="sym-970174"></a>

## FToolMenuSection::AddMenuEntryWithCommandList

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 65 · prototype

```
UE_API FToolMenuEntry & FToolMenuSection::AddMenuEntryWithCommandList(const TSharedPtr<const FUICommandInfo> & InCommand,const TSharedPtr<const FUICommandList> & InCommandList,const TAttribute<FText> & InLabelOverride=TAttribute<FText> (),const TAttribute<FText> & InToolTipOverride=TAttribute<FText> (),const TAttribute<FSlateIcon> & InIconOverride=TAttribute<FSlateIcon> (),const FName InTutorialHighlightName=NAME_None,const TOptional<FName> InNameOverride=TOptional<FName> ())
```

[Разбор связанной реализации](symbols-0970.md#sym-969701)

<a id="sym-970175"></a>

## FToolMenuSection::AddDynamicEntry

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 67 · prototype

```
UE_API FToolMenuEntry & FToolMenuSection::AddDynamicEntry(const FName InName,const FNewToolMenuSectionDelegate & InConstruct)
```

[Разбор связанной реализации](symbols-0970.md#sym-969702)

<a id="sym-970176"></a>

## FToolMenuSection::AddDynamicEntry

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 68 · prototype

```
UE_API FToolMenuEntry & FToolMenuSection::AddDynamicEntry(const FName InName,const FNewToolMenuDelegateLegacy & InConstruct)
```

[Разбор связанной реализации](symbols-0970.md#sym-969703)

<a id="sym-970177"></a>

## FToolMenuSection::AddSeparator

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 70 · prototype

```
UE_API FToolMenuEntry & FToolMenuSection::AddSeparator(const FName InName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969704)

<a id="sym-970178"></a>

## FToolMenuSection::AddSubMenu

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 86 · prototype

```
UE_API FToolMenuEntry & FToolMenuSection::AddSubMenu(const FName InName,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FNewToolMenuChoice & InMakeMenu,const FToolUIActionChoice & InAction,const EUserInterfaceActionType InUserInterfaceActionType,bool bInOpenSubMenuOnClick=false,const TAttribute<FSlateIcon> & InIcon=TAttribute<FSlateIcon> (),const bool bShouldCloseWindowAfterMenuSelection=true)
```

[Разбор связанной реализации](symbols-0970.md#sym-969705)

Комментарий исходника

```
Add a sub-menu to this section.

@param InName The FName to use for identifying this sub-menu. Must be unique within the section.
@param InLabel The user-visible label to use for this sub-menu.
@param InToolTip The user-visible tooltip to use for this sub-menu.
@param InMakeMenu The delegate to call to construct the sub-menu. This delegate is called when the user clicks the sub-menu entry.
@param InAction The delegates to use to make this menu entry interactive.
@param InUserInterfaceActionType The type of user interface element (such as a checkbox) to use for this entry.
@param bInOpenSubMenuOnClick Whether or not the sub-menu entry opens when it is hovered or only when clicked.
@param InIcon The user-visible icon to use for this sub-menu.
@param bShouldCloseWindowAfterMenuSelection Whether or not the sub-menu should close after one of its entries is clicked.
@return A reference to the menu entry for the added sub-menu.
```

<a id="sym-970179"></a>

## FToolMenuSection::AddSubMenu

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 87 · prototype

```
UE_API FToolMenuEntry & FToolMenuSection::AddSubMenu(const FName InName,const TAttribute<FText> & InLabel,const TAttribute<FText> & InToolTip,const FNewToolMenuChoice & InMakeMenu,bool bInOpenSubMenuOnClick=false,const TAttribute<FSlateIcon> & InIcon=TAttribute<FSlateIcon> (),const bool bShouldCloseWindowAfterMenuSelection=true,const FName InTutorialHighlightName=NAME_None)
```

[Разбор связанной реализации](symbols-0970.md#sym-969706)

<a id="sym-970180"></a>

## FToolMenuSection::AddSubMenu

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 88 · prototype

```
UE_API FToolMenuEntry & FToolMenuSection::AddSubMenu(const FName InName,const FToolUIActionChoice & InAction,const TSharedRef<SWidget> & InWidget,const FNewToolMenuChoice & InMakeMenu,bool bShouldCloseWindowAfterMenuSelection=true)
```

[Разбор связанной реализации](symbols-0970.md#sym-969707)

<a id="sym-970181"></a>

## FToolMenuSection::FindContext

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 91 · function

```
TContextType * FToolMenuSection::FindContext() const
```

AST · строки 91–94

```
93 Возвращает Context.FindContext<TContextType>()
```

<a id="sym-970182"></a>

## FToolMenuSection::FindEntry

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 96 · prototype

```
UE_API FToolMenuEntry * FToolMenuSection::FindEntry(const FName InName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969708)

<a id="sym-970183"></a>

## FToolMenuSection::FindEntry

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 97 · prototype

```
UE_API const FToolMenuEntry * FToolMenuSection::FindEntry(const FName InName) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969709)

<a id="sym-970184"></a>

## FToolMenuSection::InitGeneratedSectionCopy

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 101 · prototype

```
UE_API void FToolMenuSection::InitGeneratedSectionCopy(const FToolMenuSection & Source,FToolMenuContext & InContext)
```

[Разбор связанной реализации](symbols-0970.md#sym-969694)

<a id="sym-970185"></a>

## FToolMenuSection::RemoveEntry

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 103 · prototype

```
UE_API int32 FToolMenuSection::RemoveEntry(const FName InName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969712)

<a id="sym-970186"></a>

## FToolMenuSection::RemoveEntryObject

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 104 · prototype

```
UE_API int32 FToolMenuSection::RemoveEntryObject(const UToolMenuEntryScript * InObject)
```

[Разбор связанной реализации](symbols-0970.md#sym-969714)

<a id="sym-970187"></a>

## FToolMenuSection::RemoveEntriesByOwner

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 105 · prototype

```
UE_API int32 FToolMenuSection::RemoveEntriesByOwner(const FToolMenuOwner InOwner)
```

[Разбор связанной реализации](symbols-0970.md#sym-969716)

<a id="sym-970188"></a>

## FToolMenuSection::IndexOfBlock

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 107 · prototype

```
UE_API int32 FToolMenuSection::IndexOfBlock(const FName InName) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969710)

<a id="sym-970189"></a>

## FToolMenuSection::FindBlockInsertIndex

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 108 · prototype

```
UE_API int32 FToolMenuSection::FindBlockInsertIndex(const FToolMenuEntry & InBlock) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969718)

<a id="sym-970190"></a>

## FToolMenuSection::IsNonLegacyDynamic

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 110 · prototype

```
UE_API bool FToolMenuSection::IsNonLegacyDynamic() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969711)

<a id="sym-970191"></a>

## FToolMenuSection::IsRegistering

Source/Developer/ToolMenus/Public/ToolMenuSection.h, строка 112 · prototype

```
UE_API bool FToolMenuSection::IsRegistering() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969695)

<a id="sym-970192"></a>

## UToolMenuWidgetCollectionContext::Get

Source/Developer/ToolMenus/Public/ToolMenuWidgetCollectionContext.h, строка 27 · prototype

```
UToolMenuWidgetCollectionContext * UToolMenuWidgetCollectionContext::Get(FToolMenuContext & Context,bool bCreateIfNeeded=true)
```

[Разбор связанной реализации](symbols-0970.md#sym-969719)

Комментарий исходника

```
Get the widget collection context object from the parameter context.
@param Context The tool menu context to retrieve the context object from.
@param bCreateIfNeeded If true (default) then the context object is created if one wasn't found.
@return The context object, or null if one wasn't found and bCreateIfNeeded was false.
```

<a id="sym-970193"></a>

## UToolMenuWidgetCollectionContext::AddWidget

Source/Developer/ToolMenus/Public/ToolMenuWidgetCollectionContext.h, строка 34 · prototype

```
void UToolMenuWidgetCollectionContext::AddWidget(const TSharedRef<SWidget> & Widget)
```

[Разбор связанной реализации](symbols-0970.md#sym-969720)

Комментарий исходника

```
Add a widget to this context for later retrieval.
@param Widget The widget to add to the context.
@see FindContextWidget
```

<a id="sym-970194"></a>

## UToolMenuWidgetCollectionContext::FindWidget

Source/Developer/ToolMenus/Public/ToolMenuWidgetCollectionContext.h, строка 45 · function

```
TSharedPtr<WidgetType> UToolMenuWidgetCollectionContext::FindWidget() const
```

AST · строки 45–49

```
47 Объявляет — const FName TypeToFind = WidgetType::StaticWidgetClass().GetWidgetType();
48 Возвращает StaticCastSharedPtr<WidgetType>(FindWidgetByClassType(TypeToFind))
```

<a id="sym-970195"></a>

## UToolMenuWidgetCollectionContext::EnumerateWidgets

Source/Developer/ToolMenus/Public/ToolMenuWidgetCollectionContext.h, строка 55 · prototype

```
void UToolMenuWidgetCollectionContext::EnumerateWidgets(const TFunctionRef<bool (const TSharedPtr<SWidget> & Widget)> & Callback) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969721)

Комментарий исходника

```
Enumerate all the previously added widgets.
@param InCallback Callback invoked for each wdget; return true to continue enumeration, or false to stop.
```

<a id="sym-970196"></a>

## UToolMenuWidgetCollectionContext::FindWidgetByClassType

Source/Developer/ToolMenus/Public/ToolMenuWidgetCollectionContext.h, строка 58 · prototype

```
TSharedPtr<SWidget> UToolMenuWidgetCollectionContext::FindWidgetByClassType(const FName & WidgetClassType) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969722)

<a id="sym-970197"></a>

## UE::ToolMenus::FSubBlockReference::FSubBlockReference

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 65 · prototype

```
UE::ToolMenus::FSubBlockReference::FSubBlockReference()
```

[Разбор связанной реализации](symbols-0970.md#sym-969729)

<a id="sym-970198"></a>

## UE::ToolMenus::FSubBlockReference::FSubBlockReference

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 66 · prototype

```
UE::ToolMenus::FSubBlockReference::FSubBlockReference(const FSubBlockReference & Other)
```

[Разбор связанной реализации](symbols-0970.md#sym-969730)

<a id="sym-970199"></a>

## UE::ToolMenus::FSubBlockReference::FSubBlockReference

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 67 · prototype

```
UE::ToolMenus::FSubBlockReference::FSubBlockReference(UToolMenu * InParent,FToolMenuSection * InSection,FToolMenuEntry * InEntry)
```

[Разбор связанной реализации](symbols-0970.md#sym-969731)

<a id="sym-970200"></a>

## UToolMenus::UToolMenus

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 106 · prototype

```
UE_API UToolMenus::UToolMenus()
```

[Разбор связанной реализации](symbols-0970.md#sym-969741)

<a id="sym-970201"></a>

## UToolMenus::Get

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 109 · prototype

```
UE_API UToolMenus * UToolMenus::Get()
```

[Разбор связанной реализации](symbols-0970.md#sym-969742)

<a id="sym-970202"></a>

## UToolMenus::TryGet

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 112 · function

```
UToolMenus * UToolMenus::TryGet()
```

AST · строки 112–120

```
114 Если (IToolMenusModule::IsAvailable())
116   Возвращает Get()
119 Возвращает nullptr
```

<a id="sym-970203"></a>

## UToolMenus::UnregisterOwner

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 123 · function

```
void UToolMenus::UnregisterOwner(FToolMenuOwner Owner)
```

AST · строки 123–129

```
125 Если (UToolMenus* ToolMenus = UToolMenus::TryGet())
127   Вызывает ToolMenus->UnregisterOwnerInternal(Owner)
```

<a id="sym-970204"></a>

## UToolMenus::IsToolMenuUIEnabled

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 137 · prototype

```
UE_API bool UToolMenus::IsToolMenuUIEnabled()
```

[Разбор связанной реализации](symbols-0970.md#sym-969744)

Комментарий исходника

```
Returns true if slate initialized and editor GUI is being used.
The application should have been initialized before this method is called.

@return	True if slate initialized and editor GUI is being used.
```

<a id="sym-970205"></a>

## UToolMenus::RegisterStartupCallback

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 145 · prototype

```
UE_API FDelegateHandle UToolMenus::RegisterStartupCallback(const FSimpleMulticastDelegate::FDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0970.md#sym-969861)

Комментарий исходника

```
Delays menu registration until safe and ready
Will not trigger if Slate does not end up being enabled after loading
Will not trigger when running commandlet, game, dedicated server or client only
```

<a id="sym-970206"></a>

## UToolMenus::UnRegisterStartupCallback

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 148 · prototype

```
UE_API void UToolMenus::UnRegisterStartupCallback(FDelegateUserObjectConst UserPointer)
```

[Разбор связанной реализации](symbols-0970.md#sym-969862)

Комментарий исходника

```
Unregister a startup callback delegate by pointer
```

<a id="sym-970207"></a>

## UToolMenus::UnRegisterStartupCallback

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 151 · prototype

```
UE_API void UToolMenus::UnRegisterStartupCallback(FDelegateHandle InHandle)
```

[Разбор связанной реализации](symbols-0970.md#sym-969863)

Комментарий исходника

```
Unregister a startup callback delegate by handle
```

<a id="sym-970208"></a>

## UToolMenus::RegisterMenu

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 161 · prototype

```
UE_API UToolMenu * UToolMenus::RegisterMenu(FName Name,const FName Parent=NAME_None,EMultiBoxType Type=EMultiBoxType::Menu,bool bWarnIfAlreadyRegistered=true)
```

[Разбор связанной реализации](symbols-0970.md#sym-969840)

Комментарий исходника

```
Registers a menu by name
@param	Parent	Optional name of a menu to layer on top of.
@param	Type	Type of menu that will be generated such as: ToolBar, VerticalToolBar, etc..
@param	bWarnIfAlreadyRegistered	Display warning if already registered
@return	ToolMenu	Menu object
```

<a id="sym-970209"></a>

## UToolMenus::ExtendMenu

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 169 · prototype

```
UE_API UToolMenu * UToolMenus::ExtendMenu(const FName Name)
```

[Разбор связанной реализации](symbols-0970.md#sym-969841)

Комментарий исходника

```
Extends a menu without registering the menu or claiming ownership of it. Ok to call even if menu does not exist yet.
@param	Name	Name of the menu to extend
@return	ToolMenu	Menu object
```

<a id="sym-970210"></a>

## UToolMenus::GenerateWidget

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 177 · prototype

```
UE_API TSharedRef<SWidget> UToolMenus::GenerateWidget(const FName Name,const FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-0970.md#sym-969827)

Комментарий исходника

```
Generate widget from a registered menu. Most common function used to generate new menu widgets.
@param	Name	Registered menu's name that widget will be generated from
@param	Context	Additional information specific to the menu being generated
@return	Widget to display
```

<a id="sym-970211"></a>

## UToolMenus::FindMenu

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 185 · prototype

```
UE_API UToolMenu * UToolMenus::FindMenu(const FName Name)
```

[Разбор связанной реализации](symbols-0970.md#sym-969748)

Комментарий исходника

```
Finds an existing menu that has been registered or extended.
@param	Name	Name of the menu to find.
@return	ToolMenu	Menu object. Returns null if not found.
```

<a id="sym-970212"></a>

## UToolMenus::IsMenuRegistered

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 193 · prototype

```
UE_API bool UToolMenus::IsMenuRegistered(const FName Name) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969749)

Комментарий исходника

```
Determines if a menu has already been registered.
@param	Name	Name of the menu to find.
@return	bool	True if menu has already been registered.
```

<a id="sym-970213"></a>

## UToolMenus::RefreshMenuWidget

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 197 · prototype

```
UE_API bool UToolMenus::RefreshMenuWidget(const FName Name)
```

[Разбор связанной реализации](symbols-0970.md#sym-969837)

Комментарий исходника

```
Rebuilds all widgets generated from a specific menu.
```

<a id="sym-970214"></a>

## UToolMenus::RefreshAllWidgets

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 201 · prototype

```
UE_API void UToolMenus::RefreshAllWidgets()
```

[Разбор связанной реализации](symbols-0970.md#sym-969834)

Комментарий исходника

```
Rebuilds all currently generated widgets next tick.
```

<a id="sym-970215"></a>

## UToolMenus::AddMenuEntryObject

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 205 · prototype

```
UE_API bool UToolMenus::AddMenuEntryObject(UToolMenuEntryScript * MenuEntryObject)
```

[Разбор связанной реализации](symbols-0970.md#sym-969844)

Комментарий исходника

```
Registers menu entry object from blueprint/script
```

<a id="sym-970216"></a>

## UToolMenus::RemoveMenuEntryObject

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 209 · prototype

```
UE_API bool UToolMenus::RemoveMenuEntryObject(UToolMenuEntryScript * MenuEntryObject)
```

[Разбор связанной реализации](symbols-0970.md#sym-969845)

Комментарий исходника

```
Unregisters menu entry object from blueprint/script
```

<a id="sym-970217"></a>

## UToolMenus::UnregisterOwnerByName

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 213 · prototype

```
UE_API void UToolMenus::UnregisterOwnerByName(FName InOwnerName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969858)

Комментарий исходника

```
Removes all entries that were registered under a specific owner name
```

<a id="sym-970218"></a>

## UToolMenus::SetSectionLabel

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 217 · prototype

```
UE_API void UToolMenus::SetSectionLabel(const FName MenuName,const FName SectionName,const FText Label)
```

[Разбор связанной реализации](symbols-0970.md#sym-969846)

Комментарий исходника

```
Sets a section's displayed label text.
```

<a id="sym-970219"></a>

## UToolMenus::SetSectionPosition

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 221 · prototype

```
UE_API void UToolMenus::SetSectionPosition(const FName MenuName,const FName SectionName,const FName OtherSectionName,const EToolMenuInsertType PositionType)
```

[Разбор связанной реализации](symbols-0970.md#sym-969847)

Комментарий исходника

```
Sets where to insert a section into a menu when generating relative to other section names.
```

<a id="sym-970220"></a>

## UToolMenus::AddSection

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 224 · prototype

```
UE_API void UToolMenus::AddSection(const FName MenuName,const FName SectionName,const TAttribute<FText> & InLabel,const FToolMenuInsert InPosition=FToolMenuInsert ())
```

[Разбор связанной реализации](symbols-0970.md#sym-969848)

Комментарий исходника

```
Registers a section for a menu
```

<a id="sym-970221"></a>

## UToolMenus::AddEntry

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 227 · prototype

```
UE_API void UToolMenus::AddEntry(const FName MenuName,const FName SectionName,const FToolMenuEntry & Entry)
```

[Разбор связанной реализации](symbols-0970.md#sym-969850)

Комментарий исходника

```
Registers an entry for a menu's section
```

<a id="sym-970222"></a>

## UToolMenus::RemoveEntry

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 231 · prototype

```
UE_API void UToolMenus::RemoveEntry(const FName MenuName,const FName Section,const FName Name)
```

[Разбор связанной реализации](symbols-0970.md#sym-969851)

Комментарий исходника

```
Removes a menu entry from a given menu and section
```

<a id="sym-970223"></a>

## UToolMenus::RemoveSection

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 235 · prototype

```
UE_API void UToolMenus::RemoveSection(const FName MenuName,const FName Section)
```

[Разбор связанной реализации](symbols-0970.md#sym-969849)

Комментарий исходника

```
Removes a section from a given menu
```

<a id="sym-970224"></a>

## UToolMenus::RemoveMenu

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 239 · prototype

```
UE_API void UToolMenus::RemoveMenu(const FName MenuName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969843)

Комментарий исходника

```
Unregisters a menu by name
```

<a id="sym-970225"></a>

## UToolMenus::FindContext

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 243 · prototype

```
UE_API UObject * UToolMenus::FindContext(const FToolMenuContext & InContext,UClass * InClass)
```

[Разбор связанной реализации](symbols-0970.md#sym-969819)

Комментарий исходника

```
Finds a context object of a given class if it exists
```

<a id="sym-970226"></a>

## UToolMenus::GenerateWidget

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 251 · prototype

```
UE_API TSharedRef<SWidget> UToolMenus::GenerateWidget(const TArray<UToolMenu * > & Hierarchy,const FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-0970.md#sym-969828)

Комментарий исходника

```
Generate widget from a hierarchy of menus. For advanced specialized use cases.
@param	Hierarchy	Array of menus to combine into a final widget
@param	Context	Additional information specific to the menu being generated
@return	Widget to display
```

<a id="sym-970227"></a>

## UToolMenus::GenerateWidget

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 258 · prototype

```
UE_API TSharedRef<SWidget> UToolMenus::GenerateWidget(UToolMenu * GeneratedMenu)
```

[Разбор связанной реализации](symbols-0970.md#sym-969829)

Комментарий исходника

```
Generate widget from a final collapsed menu. For advanced specialized use cases.
@param	GeneratedMenu	Combined final menu to generate final widget from
@return	Widget to display
```

<a id="sym-970228"></a>

## UToolMenus::GenerateMenu

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 261 · prototype

```
UE_API UToolMenu * UToolMenus::GenerateMenu(const FName Name,const FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-0970.md#sym-969825)

Комментарий исходника

```
Create a finalized menu that combines all parents used to generate a widget. Advanced special use cases only.
```

<a id="sym-970229"></a>

## UToolMenus::GenerateMenuAsBuilder

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 264 · prototype

```
UE_API UToolMenu * UToolMenus::GenerateMenuAsBuilder(const UToolMenu * InMenu,const FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-0970.md#sym-969839)

Комментарий исходника

```
Create a finalized menu based on a custom crafted menu. Advanced special use cases only.
```

<a id="sym-970230"></a>

## UToolMenus::GenerateMenuOrSubMenuForEdit

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 267 · prototype

```
UE_API UToolMenu * UToolMenus::GenerateMenuOrSubMenuForEdit(const UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0970.md#sym-969822)

Комментарий исходника

```
Generate either a menu or submenu ready for editing
```

<a id="sym-970231"></a>

## UToolMenus::AssembleMenuHierarchy

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 270 · prototype

```
UE_API void UToolMenus::AssembleMenuHierarchy(UToolMenu * GeneratedMenu,const TArray<UToolMenu * > & Hierarchy)
```

[Разбор связанной реализации](symbols-0970.md#sym-969772)

Комментарий исходника

```
Bake final menu including calls to construction delegates, sorting, and customization
```

<a id="sym-970232"></a>

## UToolMenus::CollectHierarchy

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 273 · prototype

```
UE_API TArray<UToolMenu * > UToolMenus::CollectHierarchy(const FName Name)
```

[Разбор связанной реализации](symbols-0970.md#sym-969752)

Комментарий исходника

```
Returns list of menus starting with root parent
```

<a id="sym-970233"></a>

## UToolMenus::CurrentOwner

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 276 · prototype

```
UE_API FToolMenuOwner UToolMenus::CurrentOwner() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969855)

Комментарий исходника

```
For advanced use cases
```

<a id="sym-970234"></a>

## UToolMenus::RegisterStringCommandHandler

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 279 · prototype

```
UE_API void UToolMenus::RegisterStringCommandHandler(const FName InName,const FToolMenuExecuteString & InDelegate)
```

[Разбор связанной реализации](symbols-0970.md#sym-969859)

Комментарий исходника

```
Registers a new type of string based command handler.
```

<a id="sym-970235"></a>

## UToolMenus::UnregisterStringCommandHandler

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 282 · prototype

```
UE_API void UToolMenus::UnregisterStringCommandHandler(const FName InName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969860)

Комментарий исходника

```
Removes a string based command handler.
```

<a id="sym-970236"></a>

## UToolMenus::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 284 · prototype

```
UToolMenus::DECLARE_MULTICAST_DELEGATE_TwoParams(FOnStringCommandExecuted,FName MenuName,FName TypeName)
```

Явное объявление · строки 284–284

```
Объявляет многоадресный делегат. Аргументы объявления — (FOnStringCommandExecuted,FName MenuName,FName TypeName). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-970237"></a>

## UToolMenus::AssignSetTimerForNextTickDelegate

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 289 · prototype

```
UE_API void UToolMenus::AssignSetTimerForNextTickDelegate(const FSimpleDelegate & InDelegate)
```

[Разбор связанной реализации](symbols-0970.md#sym-969831)

Комментарий исходника

```
Sets delegate to setup timer for deferred one off ticks
```

<a id="sym-970238"></a>

## UToolMenus::HandleNextTick

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 292 · prototype

```
UE_API void UToolMenus::HandleNextTick()
```

[Разбор связанной реализации](symbols-0970.md#sym-969835)

Комментарий исходника

```
Timer function used to consolidate multiple duplicate requests into a single frame.
```

<a id="sym-970239"></a>

## UToolMenus::RemoveCustomization

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 295 · prototype

```
UE_API void UToolMenus::RemoveCustomization(const FName InName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969758)

Комментарий исходника

```
Remove customization for a menu
```

<a id="sym-970240"></a>

## UToolMenus::RemoveAllCustomizations

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 298 · prototype

```
UE_API void UToolMenus::RemoveAllCustomizations()
```

[Разбор связанной реализации](symbols-0970.md#sym-969867)

Комментарий исходника

```
Remove all menu customizations for all menus
```

<a id="sym-970241"></a>

## UToolMenus::SaveCustomizations

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 301 · prototype

```
UE_API void UToolMenus::SaveCustomizations()
```

[Разбор связанной реализации](symbols-0970.md#sym-969866)

Комментарий исходника

```
Save menu customizations to ini files
```

<a id="sym-970242"></a>

## UToolMenus::FindMenuCustomization

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 304 · prototype

```
UE_API FCustomizedToolMenu * UToolMenus::FindMenuCustomization(const FName InName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969760)

Комментарий исходника

```
Find customization settings for a menu
```

<a id="sym-970243"></a>

## UToolMenus::AddMenuCustomization

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 307 · prototype

```
UE_API FCustomizedToolMenu * UToolMenus::AddMenuCustomization(const FName InName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969761)

Комментарий исходника

```
Find or add customization settings for a menu
```

<a id="sym-970244"></a>

## UToolMenus::FindMenuCustomizationIndex

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 310 · prototype

```
UE_API int32 UToolMenus::FindMenuCustomizationIndex(const FName InName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969759)

Комментарий исходника

```
Find index of customization settings for a menu
```

<a id="sym-970245"></a>

## UToolMenus::FindRuntimeMenuCustomization

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 313 · prototype

```
UE_API FCustomizedToolMenu * UToolMenus::FindRuntimeMenuCustomization(const FName InName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969762)

Комментарий исходника

```
Find runtime customization settings for a menu
```

<a id="sym-970246"></a>

## UToolMenus::AddRuntimeMenuCustomization

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 316 · prototype

```
UE_API FCustomizedToolMenu * UToolMenus::AddRuntimeMenuCustomization(const FName InName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969763)

Комментарий исходника

```
Find or add runtime customization settings for a menu
```

<a id="sym-970247"></a>

## UToolMenus::FindMenuProfile

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 319 · prototype

```
UE_API FToolMenuProfile * UToolMenus::FindMenuProfile(const FName InMenuName,const FName InProfileName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969764)

Комментарий исходника

```
Find a specific profile for a menu
```

<a id="sym-970248"></a>

## UToolMenus::AddMenuProfile

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 322 · prototype

```
UE_API FToolMenuProfile * UToolMenus::AddMenuProfile(const FName InMenuName,const FName InProfileName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969765)

Комментарий исходника

```
Find or add a specific profile for a menu
```

<a id="sym-970249"></a>

## UToolMenus::FindRuntimeMenuProfile

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 325 · prototype

```
UE_API FToolMenuProfile * UToolMenus::FindRuntimeMenuProfile(const FName InMenuName,const FName InProfileName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969766)

Комментарий исходника

```
Find a specific runtime only profile for a menu
```

<a id="sym-970250"></a>

## UToolMenus::AddRuntimeMenuProfile

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 328 · prototype

```
UE_API FToolMenuProfile * UToolMenus::AddRuntimeMenuProfile(const FName InMenuName,const FName InProfileName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969767)

Комментарий исходника

```
Find or add a specific runtime only profile for a menu
```

<a id="sym-970251"></a>

## UToolMenus::UnregisterRuntimeMenuCustomizationOwner

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 331 · prototype

```
UE_API void UToolMenus::UnregisterRuntimeMenuCustomizationOwner(const FName InOwnerName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969853)

Комментарий исходника

```
Unregister runtime customization settings for a specific owner name
```

<a id="sym-970252"></a>

## UToolMenus::UnregisterRuntimeMenuProfileOwner

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 334 · prototype

```
UE_API void UToolMenus::UnregisterRuntimeMenuProfileOwner(const FName InOwnerName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969854)

Комментарий исходника

```
Unregister runtime profile settings for a specific owner name
```

<a id="sym-970253"></a>

## UToolMenus::GenerateSubMenu

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 337 · prototype

```
UE_API UToolMenu * UToolMenus::GenerateSubMenu(const UToolMenu * InGeneratedParent,const FName InBlockName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969774)

Комментарий исходника

```
Generates sub menu by entry name in the given generated menu parent
```

<a id="sym-970254"></a>

## UToolMenus::GetEditMenusMode

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 340 · prototype

```
UE_API bool UToolMenus::GetEditMenusMode() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969756)

Комментарий исходника

```
When true, adds command to open edit menu dialog to each menu
```

<a id="sym-970255"></a>

## UToolMenus::SetEditMenusMode

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 343 · prototype

```
UE_API void UToolMenus::SetEditMenusMode(bool bEnable)
```

[Разбор связанной реализации](symbols-0970.md#sym-969757)

Комментарий исходника

```
Enables adding command to open edit menu dialog to each menu
```

<a id="sym-970256"></a>

## UToolMenus::AddMenuSubstitutionDuringGenerate

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 346 · prototype

```
UE_API void UToolMenus::AddMenuSubstitutionDuringGenerate(const FName OriginalMenu,const FName NewMenu)
```

[Разбор связанной реализации](symbols-0970.md#sym-969823)

Комментарий исходника

```
Substitute one menu for another during generate but not during find or extend
```

<a id="sym-970257"></a>

## UToolMenus::RemoveSubstitutionDuringGenerate

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 349 · prototype

```
UE_API void UToolMenus::RemoveSubstitutionDuringGenerate(const FName InMenu)
```

[Разбор связанной реализации](symbols-0970.md#sym-969824)

Комментарий исходника

```
Remove substitute one menu for another during generate
```

<a id="sym-970258"></a>

## UToolMenus::CleanupStaleWidgetsNextTick

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 352 · prototype

```
UE_API void UToolMenus::CleanupStaleWidgetsNextTick(bool bGarbageCollect=false)
```

[Разбор связанной реализации](symbols-0970.md#sym-969833)

Комментарий исходника

```
Release references to UObjects of widgets that have been deleted. Combines multiple requests in one frame together for improved performance.
```

<a id="sym-970259"></a>

## UToolMenus::DECLARE_DELEGATE_RetVal

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 355 · prototype

```
UToolMenus::DECLARE_DELEGATE_RetVal(bool,FShouldDisplayExtensionPoints)
```

Явное объявление · строки 355–355

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FShouldDisplayExtensionPoints). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-970260"></a>

## UToolMenus::DECLARE_DELEGATE_OneParam

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 359 · prototype

```
UToolMenus::DECLARE_DELEGATE_OneParam(FEditMenuDelegate,class UToolMenu *)
```

Явное объявление · строки 359–359

```
Объявляет одноадресный делегат. Аргументы объявления — (FEditMenuDelegate,class UToolMenu *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-970261"></a>

## UToolMenus::DECLARE_MULTICAST_DELEGATE_TwoParams

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 362 · prototype

```
UToolMenus::DECLARE_MULTICAST_DELEGATE_TwoParams(FGenerateWidgetEvent,const FName InName,const FToolMenuContext & InMenuContext)
```

Явное объявление · строки 362–362

```
Объявляет многоадресный делегат. Аргументы объявления — (FGenerateWidgetEvent,const FName InName,const FToolMenuContext & InMenuContext). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:58  UE_PRIVATE_DECLARE_MULTICAST_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-970262"></a>

## UToolMenus::JoinMenuPaths

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 375 · prototype

```
UE_API FName UToolMenus::JoinMenuPaths(const FName Base,const FName Child)
```

[Разбор связанной реализации](symbols-0970.md#sym-969745)

Комментарий исходника

```
Join two paths together
```

<a id="sym-970263"></a>

## UToolMenus::SplitMenuPath

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 378 · prototype

```
UE_API bool UToolMenus::SplitMenuPath(const FName MenuPath,FName & OutLeft,FName & OutRight)
```

[Разбор связанной реализации](symbols-0970.md#sym-969746)

Комментарий исходника

```
Break apart a menu path into components
```

<a id="sym-970264"></a>

## UToolMenus::CanSafelyRouteCall

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 381 · prototype

```
UE_API bool UToolMenus::CanSafelyRouteCall()
```

[Разбор связанной реализации](symbols-0970.md#sym-969804)

Комментарий исходника

```
Returns true if safe to call into script
```

<a id="sym-970265"></a>

## UToolMenus::AddReferencedObjects

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 387 · prototype

```
UE_API void UToolMenus::AddReferencedObjects(UObject * InThis,FReferenceCollector & Collector)
```

[Разбор связанной реализации](symbols-0970.md#sym-969821)

Комментарий исходника

```
~ Begin UObject Interface
```

<a id="sym-970266"></a>

## UToolMenus::BeginDestroy

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 388 · prototype

```
UE_API void UToolMenus::BeginDestroy()
```

[Разбор связанной реализации](symbols-0970.md#sym-969743)

<a id="sym-970267"></a>

## UToolMenus::GenerateMenuFromHierarchy

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 395 · prototype

```
UE_API UToolMenu * UToolMenus::GenerateMenuFromHierarchy(const TArray<UToolMenu * > & Hierarchy,const FToolMenuContext & InMenuContext)
```

[Разбор связанной реализации](symbols-0970.md#sym-969826)

Комментарий исходника

```
Create a finalized menu that combines given hierarchy array that will generate a widget. Advanced special use cases only.
```

<a id="sym-970268"></a>

## UToolMenus::SetNextTickTimer

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 398 · prototype

```
UE_API void UToolMenus::SetNextTickTimer()
```

[Разбор связанной реализации](symbols-0970.md#sym-969832)

Комментарий исходника

```
Sets a timer to be called next engine tick so that multiple repeated actions can be combined together.
```

<a id="sym-970269"></a>

## UToolMenus::CleanupStaleWidgets

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 401 · prototype

```
UE_API void UToolMenus::CleanupStaleWidgets()
```

[Разбор связанной реализации](symbols-0970.md#sym-969836)

Комментарий исходника

```
Release references to UObjects of widgets that have been deleted
```

<a id="sym-970270"></a>

## UToolMenus::RefreshMenuWidget

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 404 · prototype

```
UE_API bool UToolMenus::RefreshMenuWidget(const FName Name,FGeneratedToolMenuWidget & GeneratedMenuWidget)
```

[Разбор связанной реализации](symbols-0970.md#sym-969838)

Комментарий исходника

```
Re-creates widget that is active
```

<a id="sym-970271"></a>

## UToolMenus::PushOwner

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 407 · prototype

```
UE_API void UToolMenus::PushOwner(const FToolMenuOwner InOwner)
```

[Разбор связанной реализации](symbols-0970.md#sym-969856)

Комментарий исходника

```
Sets the current temporary menu owner to avoid needing to supply owner for each menu entry being registered. Used by FToolMenuEntryScoped
```

<a id="sym-970272"></a>

## UToolMenus::PopOwner

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 410 · prototype

```
UE_API void UToolMenus::PopOwner(const FToolMenuOwner InOwner)
```

[Разбор связанной реализации](symbols-0970.md#sym-969857)

Комментарий исходника

```
Sets the current temporary menu owner. Used by FToolMenuEntryScoped
```

<a id="sym-970273"></a>

## UToolMenus::PrivateStartupCallback

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 412 · prototype

```
UE_API void UToolMenus::PrivateStartupCallback()
```

[Разбор связанной реализации](symbols-0970.md#sym-969864)

<a id="sym-970274"></a>

## UToolMenus::UnregisterPrivateStartupCallback

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 413 · prototype

```
UE_API void UToolMenus::UnregisterPrivateStartupCallback()
```

[Разбор связанной реализации](symbols-0970.md#sym-969865)

<a id="sym-970275"></a>

## UToolMenus::FindSubMenuToGenerateWith

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 415 · prototype

```
UE_API UToolMenu * UToolMenus::FindSubMenuToGenerateWith(const FName InParentName,const FName InChildName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969818)

<a id="sym-970276"></a>

## UToolMenus::PopulateMenuBuilder

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 417 · prototype

```
UE_API void UToolMenus::PopulateMenuBuilder(FMenuBuilder & MenuBuilder,UToolMenu * MenuData)
```

[Разбор связанной реализации](symbols-0970.md#sym-969779)

<a id="sym-970277"></a>

## UToolMenus::PopulateMenuBarBuilder

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 418 · prototype

```
UE_API void UToolMenus::PopulateMenuBarBuilder(FMenuBarBuilder & MenuBarBuilder,UToolMenu * MenuData)
```

[Разбор связанной реализации](symbols-0970.md#sym-969791)

<a id="sym-970278"></a>

## UToolMenus::ExtractChildBlocksFromSubMenu

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 420 · prototype

```
UE_API void UToolMenus::ExtractChildBlocksFromSubMenu(UToolMenu * ParentMenu,FToolMenuEntry & InBlock,TArray<UE::ToolMenus::FSubBlockReference> & SubMenuBlocks)
```

[Разбор связанной реализации](symbols-0970.md#sym-969781)

<a id="sym-970279"></a>

## UToolMenus::PopulateToolBarBuilderWithTopLevelChildren

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 421 · prototype

```
UE_API void UToolMenus::PopulateToolBarBuilderWithTopLevelChildren(FToolBarBuilder & ToolBarBuilder,UToolMenu * ParentMenu,FToolMenuEntry & InBlock,bool bAddSpaceAfterRaisedChildren)
```

[Разбор связанной реализации](symbols-0970.md#sym-969782)

<a id="sym-970280"></a>

## UToolMenus::PopulateToolBarBuilderWithEntry

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 422 · prototype

```
UE_API void UToolMenus::PopulateToolBarBuilderWithEntry(FToolBarBuilder & ToolBarBuilder,UToolMenu * MenuData,FToolMenuSection & Section,FToolMenuEntry & Entry,bool bIsRaisingToTopLevel=false,bool bIsLastBlockOfLastSection=false)
```

[Разбор связанной реализации](symbols-0970.md#sym-969785)

<a id="sym-970281"></a>

## UToolMenus::PopulateToolBarBuilder

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 430 · prototype

```
UE_API void UToolMenus::PopulateToolBarBuilder(FToolBarBuilder & ToolBarBuilder,UToolMenu * MenuData)
```

[Разбор связанной реализации](symbols-0970.md#sym-969788)

<a id="sym-970282"></a>

## UToolMenus::GenerateToolbarComboButtonMenu

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 432 · prototype

```
UE_API TSharedRef<SWidget> UToolMenus::GenerateToolbarComboButtonMenu(TWeakObjectPtr<UToolMenu> InParent,const FName InBlockName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969778)

<a id="sym-970283"></a>

## UToolMenus::ConvertWidgetChoice

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 434 · prototype

```
UE_API FOnGetContent UToolMenus::ConvertWidgetChoice(const FNewToolMenuChoice & Choice,const FToolMenuContext & Context,const FToolMenuEntry & Block) const
```

[Разбор связанной реализации](symbols-0970.md#sym-969793)

<a id="sym-970284"></a>

## UToolMenus::ConvertUIAction

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 437 · prototype

```
UE_API FUIAction UToolMenus::ConvertUIAction(const FToolMenuEntry & Block,const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-0970.md#sym-969797)

Комментарий исходника

```
Converts a string command to a FUIAction
```

<a id="sym-970285"></a>

## UToolMenus::ConvertUIAction

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 438 · prototype

```
UE_API FUIAction UToolMenus::ConvertUIAction(const FToolUIActionChoice & Choice,const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-0970.md#sym-969798)

<a id="sym-970286"></a>

## UToolMenus::ConvertUIAction

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 439 · prototype

```
UE_API FUIAction UToolMenus::ConvertUIAction(const FToolUIAction & Actions,const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-0970.md#sym-969799)

<a id="sym-970287"></a>

## UToolMenus::ConvertUIAction

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 440 · prototype

```
UE_API FUIAction UToolMenus::ConvertUIAction(const FToolDynamicUIAction & Actions,const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-0970.md#sym-969805)

<a id="sym-970288"></a>

## UToolMenus::ConvertScriptObjectToUIAction

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 441 · prototype

```
UE_API FUIAction UToolMenus::ConvertScriptObjectToUIAction(UToolMenuEntryScript * ScriptObject,const FToolMenuContext & Context)
```

[Разбор связанной реализации](symbols-0970.md#sym-969810)

<a id="sym-970289"></a>

## UToolMenus::CalculateToolbarVisibility

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 443 · prototype

```
UE_API TAttribute<EVisibility> UToolMenus::CalculateToolbarVisibility(UToolMenu * Menu,FToolMenuSection & Section,FToolMenuEntry & Entry,bool bIsRaisingToTopLevel,bool bEmbedActionOrCommand)
```

[Разбор связанной реализации](symbols-0970.md#sym-969815)

<a id="sym-970290"></a>

## UToolMenus::ExecuteStringCommand

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 451 · prototype

```
UE_API void UToolMenus::ExecuteStringCommand(const FToolMenuStringCommand StringCommand,FName MenuName,const FToolMenuContext Context)
```

[Разбор связанной реализации](symbols-0970.md#sym-969814)

<a id="sym-970291"></a>

## UToolMenus::PopulateSubMenu

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 453 · prototype

```
UE_API void UToolMenus::PopulateSubMenu(FMenuBuilder & Builder,TWeakObjectPtr<UToolMenu> InParent,const FToolMenuEntry InEntry,const FName InBlockName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969776)

<a id="sym-970292"></a>

## UToolMenus::PopulateSubMenuWithoutName

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 454 · prototype

```
UE_API void UToolMenus::PopulateSubMenuWithoutName(FMenuBuilder & MenuBuilder,TWeakObjectPtr<UToolMenu> InParent,const FToolMenuEntry InEntry)
```

[Разбор связанной реализации](symbols-0970.md#sym-969777)

<a id="sym-970293"></a>

## UToolMenus::CollectHierarchy

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 455 · prototype

```
UE_API TArray<UToolMenu * > UToolMenus::CollectHierarchy(const FName Name,const TMap<FName,FName> & UnregisteredParentNames)
```

[Разбор связанной реализации](symbols-0970.md#sym-969750)

<a id="sym-970294"></a>

## UToolMenus::ApplyStyleToBuilder

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 458 · prototype

```
UE_API void UToolMenus::ApplyStyleToBuilder(FMenuBuilder & InBuilder,const FToolMenuEntryStyle & InStyle)
```

[Разбор связанной реализации](symbols-0970.md#sym-969751)

Комментарий исходника

```
Applies the style to the given Builder, as specified by the provided Style.
```

<a id="sym-970295"></a>

## UToolMenus::ListAllParents

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 460 · prototype

```
UE_API void UToolMenus::ListAllParents(const FName Name,TArray<FName> & AllParents)
```

[Разбор связанной реализации](symbols-0970.md#sym-969753)

<a id="sym-970296"></a>

## UToolMenus::AssembleMenu

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 462 · prototype

```
UE_API void UToolMenus::AssembleMenu(UToolMenu * GeneratedMenu,const UToolMenu * Other)
```

[Разбор связанной реализации](symbols-0970.md#sym-969755)

<a id="sym-970297"></a>

## UToolMenus::AssembleMenuSection

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 463 · prototype

```
UE_API void UToolMenus::AssembleMenuSection(UToolMenu * GeneratedMenu,const UToolMenu * Other,FToolMenuSection * DestSection,const FToolMenuSection & OtherSection)
```

[Разбор связанной реализации](symbols-0970.md#sym-969754)

<a id="sym-970298"></a>

## UToolMenus::CopyMenuSettings

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 465 · prototype

```
UE_API void UToolMenus::CopyMenuSettings(UToolMenu * GeneratedMenu,const UToolMenu * Other)
```

Реализация для этой записи пока не установлена.

<a id="sym-970299"></a>

## UToolMenus::AddReferencedContextObjects

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 467 · prototype

```
UE_API void UToolMenus::AddReferencedContextObjects(const TSharedRef<FMultiBox> & InMultiBox,const UToolMenu * InMenu)
```

[Разбор связанной реализации](symbols-0970.md#sym-969820)

<a id="sym-970300"></a>

## UToolMenus::ApplyCustomizationAndProfiles

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 469 · prototype

```
UE_API void UToolMenus::ApplyCustomizationAndProfiles(UToolMenu * GeneratedMenu)
```

[Разбор связанной реализации](symbols-0970.md#sym-969768)

<a id="sym-970301"></a>

## UToolMenus::ApplyProfile

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 470 · prototype

```
UE_API void UToolMenus::ApplyProfile(UToolMenu * GeneratedMenu,const FToolMenuProfile & Profile)
```

[Разбор связанной реализации](symbols-0970.md#sym-969769)

<a id="sym-970302"></a>

## UToolMenus::ApplyCustomization

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 471 · prototype

```
UE_API void UToolMenus::ApplyCustomization(UToolMenu * GeneratedMenu,const FCustomizedToolMenu & Profile)
```

[Разбор связанной реализации](symbols-0970.md#sym-969770)

<a id="sym-970303"></a>

## UToolMenus::UnregisterOwnerInternal

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 473 · prototype

```
UE_API void UToolMenus::UnregisterOwnerInternal(FToolMenuOwner Owner)
```

[Разбор связанной реализации](symbols-0970.md#sym-969852)

<a id="sym-970304"></a>

## UToolMenus::GetDisplayUIExtensionPoints

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 475 · prototype

```
UE_API bool UToolMenus::GetDisplayUIExtensionPoints() const
```

[Разбор связанной реализации](symbols-0970.md#sym-969747)

<a id="sym-970305"></a>

## UToolMenus::ModifyEntryForEditDialog

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 477 · prototype

```
UE_API void UToolMenus::ModifyEntryForEditDialog(FToolMenuEntry & Entry)
```

[Разбор связанной реализации](symbols-0970.md#sym-969830)

<a id="sym-970306"></a>

## UToolMenus::NewToolMenuObject

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 479 · prototype

```
UE_API UToolMenu * UToolMenus::NewToolMenuObject(const FName NewBaseName,const FName InMenuName)
```

[Разбор связанной реализации](symbols-0970.md#sym-969842)

<a id="sym-970307"></a>

## FToolMenuOwnerScoped::FToolMenuOwnerScoped

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 533 · function

```
FToolMenuOwnerScoped::FToolMenuOwnerScoped(const FToolMenuOwner InOwner)
```

AST · строки 533–536

```
533 Инициализирует — : Owner(InOwner)
535 Вызывает UToolMenus::Get()->PushOwner(InOwner)
```

<a id="sym-970308"></a>

## FToolMenuOwnerScoped::~FToolMenuOwnerScoped

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 538 · function

```
FToolMenuOwnerScoped::~FToolMenuOwnerScoped()
```

AST · строки 538–541

```
540 Вызывает UToolMenus::Get()->PopOwner(Owner)
```

<a id="sym-970309"></a>

## FToolMenuOwnerScoped::GetOwner

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 543 · function

```
FToolMenuOwner FToolMenuOwnerScoped::GetOwner() const
```

AST · строки 543–543

```
543 Возвращает Owner
```

<a id="sym-970310"></a>

## UE::ToolMenus::FToolMenuTestInstanceScoped::FToolMenuTestInstanceScoped

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 560 · prototype

```
UE::ToolMenus::FToolMenuTestInstanceScoped::FToolMenuTestInstanceScoped()
```

[Разбор связанной реализации](symbols-0970.md#sym-969868)

<a id="sym-970311"></a>

## UE::ToolMenus::FToolMenuTestInstanceScoped::~FToolMenuTestInstanceScoped

Source/Developer/ToolMenus/Public/ToolMenus.h, строка 561 · prototype

```
UE::ToolMenus::FToolMenuTestInstanceScoped::~FToolMenuTestInstanceScoped()
```

[Разбор связанной реализации](symbols-0970.md#sym-969869)

<a id="sym-970312"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Developer/ToolMenus/Public/ToolMenusLog.h, строка 7 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogToolMenus,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-970313"></a>

## UE_DEFINE_TCOMMANDS

Source/Developer/ToolWidgets/Private/Dialog/DialogCommands.cpp, строка 9 · function

```
UE_DEFINE_TCOMMANDS(FDialogCommands)
```

Границы Ctags · строки 9–20

```
19 Пустое тело функции.
```

<a id="sym-970314"></a>

## FDialogCommands::RegisterCommands

Source/Developer/ToolWidgets/Private/Dialog/DialogCommands.cpp, строка 22 · function

```
void FDialogCommands::RegisterCommands()
```

AST · строки 22–26

```
24 Вызывает UI_COMMAND(Cancel, "Cancel", "Cancel the current dialog", EUserInterfaceActionType::Button, FInputChord(EKeys::Escape))
25 Вызывает UI_COMMAND(Confirm, "Confirm", "Confirm the current dialog", EUserInterfaceActionType::Button, FInputChord(EKeys::Enter))
```

<a id="sym-970315"></a>

## FDialogButtonTexts::Get

Source/Developer/ToolWidgets/Private/Dialog/DialogUtils.cpp, строка 9 · function

```
const FDialogButtonTexts & FDialogButtonTexts::Get()
```

Границы Ctags · строки 9–13

```
11 Объявляет — static FDialogButtonTexts ButtonTexts;
12 Возвращает ButtonTexts
```

<a id="sym-970316"></a>

## FDialogButtonTexts::FDialogButtonTexts

Source/Developer/ToolWidgets/Private/Dialog/DialogUtils.cpp, строка 15 · function

```
FDialogButtonTexts::FDialogButtonTexts()
```

AST · строки 15–25

```
16 Инициализирует — : No(NSLOCTEXT("Dialogs", "EAppReturnTypeNo", "No")) , Yes(NSLOCTEXT("Dialogs", "EAppReturnTypeYes", "Yes")) , YesAll(NSLOCTEXT("Dialogs", "EAppReturnTypeYesAll", "Yes All")) , NoAll(NSLOCTEXT("Dialogs", "EAppReturnTypeNoAll", "No All")) , Cancel(NSLOCTEXT("Dialogs", "EAppReturnTypeCancel", "Cancel")) , Ok(NSLOCTEXT("Dialogs", "EAppReturnTypeOk", "OK")) , Retry(NSLOCTEXT("Dialogs", "EAppReturnTypeRetry", "Retry")) , Continue(NSLOCTEXT("Dialogs", "EAppReturnTypeContinue", "Continue"))
24 Пустое тело функции.
```

<a id="sym-970317"></a>

## FDialogUtils::GetMessageCategoryIcon

Source/Developer/ToolWidgets/Private/Dialog/DialogUtils.cpp, строка 27 · function

```
const FSlateBrush * FDialogUtils::GetMessageCategoryIcon(const EAppMsgCategory MessageCategory)
```

AST · строки 27–56

```
29 Объявляет — FName MessageCategoryBrushName;
31 Выбор ветви — switch (MessageCategory)
33   Ветка EAppMsgCategory::Info
35     Записывает в MessageCategoryBrushName значение "Icons.InfoWithColor.Large"
36     Выходит из ближайшего цикла или switch — break;
38   Ветка EAppMsgCategory::Warning
40     Записывает в MessageCategoryBrushName значение "Icons.WarningWithColor.Large"
41     Выходит из ближайшего цикла или switch — break;
43   Ветка EAppMsgCategory::Error
45     Записывает в MessageCategoryBrushName значение "Icons.ErrorWithColor.Large"
46     Выходит из ближайшего цикла или switch — break;
48   Ветка EAppMsgCategory::Success
50     Записывает в MessageCategoryBrushName значение "Icons.SuccessWithColor.Large"
51     Выходит из ближайшего цикла или switch — break;
55 Возвращает !MessageCategoryBrushName.IsNone() ? FAppStyle::Get().GetBrush(MessageCategoryBrushName) : nullptr
```

<a id="sym-970318"></a>

## SCustomDialog::FArguments::IconBrush

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 22 · function

```
SCustomDialog::FArguments & SCustomDialog::FArguments::IconBrush(FName InIconBrush)
```

Границы Ctags · строки 22–30

```
24 Объявляет — const FSlateBrush* ImageBrush = FAppStyle::Get().GetBrush(InIconBrush);
25 Если (ensureMsgf(ImageBrush != nullptr, TEXT("Brush %s is unknown"), *InIconBrush.ToString()))
27   Записывает в _Icon значение ImageBrush
29 Возвращает *this
```

<a id="sym-970319"></a>

## SCustomDialog::Construct

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 32 · function

```
void SCustomDialog::Construct(const FArguments & InArgs)
```

AST · строки 32–87

```
34 Записывает в OnClosed значение InArgs._OnClosed
35 Записывает в bAutoCloseOnButtonPress значение InArgs._AutoCloseOnButtonPress
36 Записывает в OnCancelHotkeyPressed значение InArgs._OnCancelHotkeyPressed
37 Записывает в OnConfirmHotkeyPressed значение InArgs._OnConfirmHotkeyPressed
38 Записывает в GetWidgetToFocusOnActivate значение InArgs._GetWidgetToFocusOnActivate
41 Записывает в CommandList значение MakeShareable(new FUICommandList)
42 Вызывает CommandList->MapAction(FDialogCommands::Get().Cancel, FUIAction( FSimpleDelegate::CreateSP(this, &SCustomDialog::ExecuteCancel), FCanExecuteAction::CreateSP(this, &SCustomDialog::CanExecuteCancel) ) )
48 Вызывает CommandList->MapAction(FDialogCommands::Get().Confirm, FUIAction( FSimpleDelegate::CreateSP(this, &SCustomDialog::ExecuteConfirm), FCanExecuteAction::CreateSP(this, &SCustomDialog::CanExecuteConfirm) ) )
55 Объявляет — TSharedPtr<SVerticalBox> VerticalBox;
56 Вызывает SWindow::Construct( SWindow::FArguments(InArgs._WindowArguments) .Title(InArgs._Title) .ClientSize(InArgs._ClientSize) // If the ClientSize is left at zero, use Autosized .SizingRule(InArgs._ClientSize.IsNearlyZero() ? ESizingRule::Autosized : ESizingRule::UserSized) .SupportsMaximize(false) .SupportsMinimize(false) [ SNew(SBorder) .Padding(InArgs._RootPadding) .BorderImage(FAppStyle::Get().GetBrush( "ToolPanel.GroupBorder" )) [ SAssignNew(VerticalBox, SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0f) [ CreateContentBox(InArgs) ] ] ] )
77 Если (InArgs._Buttons.Num() > 0)
79   Операция — VerticalBox->AddSlot() .HAlign(InArgs._HAlignButtonBox) .AutoHeight() .Padding(InArgs._ButtonAreaPadding) [ CreateButtonBox(InArgs) ]
```

<a id="sym-970320"></a>

## SCustomDialog::ShowModal

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 89 · function

```
int32 SCustomDialog::ShowModal(const int32 InDefaultReturnValue)
```

AST · строки 89–115

```
91 Объявляет — int32 Result = InDefaultReturnValue;
92 Если (!FApp::IsUnattended() && !GIsRunningUnattendedScript && FSlateApplication::IsInitialized())
94   Вызывает FSlateApplication::Get().AddModalWindow(StaticCastSharedRef<SWindow>(this->AsShared()), FGlobalTabmanager::Get()->GetRootWindow())
95   Если (LastPressedButton != INDEX_NONE)
97     Записывает в Result значение LastPressedButton
100 Иначе
102   Вызывает OnClosed.ExecuteIfBound()
103   Если (GWarn)
105     Вызывает GWarn->Logf(TEXT("Message dialog was triggered in unattended script mode, title: %s"), *Title.Get().ToString())
109 Если (GWarn)
111   Вызывает GWarn->Logf(TEXT("Message dialog closed, result: %d, title: %s"), Result, *Title.Get().ToString())
114 Возвращает Result
```

<a id="sym-970321"></a>

## SCustomDialog::SetOnCancelHotkeyPressed

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 117 · function

```
void SCustomDialog::SetOnCancelHotkeyPressed(const FSimpleDelegate & InOnCancelHotkeyPressed)
```

AST · строки 117–123

```
120 Вызывает ensureMsgf(!bGeneratedCancelButton, TEXT("Cannot use both a Cancel function and auto-generated button with the Cancel role"))
122 Записывает в OnCancelHotkeyPressed значение InOnCancelHotkeyPressed
```

<a id="sym-970322"></a>

## SCustomDialog::SetOnConfirmHotkeyPressed

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 125 · function

```
void SCustomDialog::SetOnConfirmHotkeyPressed(const FSimpleDelegate & InOnConfirmHotkeyPressed)
```

AST · строки 125–131

```
128 Вызывает ensureMsgf(!bGeneratedConfirmButton, TEXT("Cannot use both a Confirm function and auto-generated button with the Confirm role"))
130 Записывает в OnConfirmHotkeyPressed значение InOnConfirmHotkeyPressed
```

<a id="sym-970323"></a>

## SCustomDialog::SetGetWidgetToFocusOnActivate

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 133 · function

```
void SCustomDialog::SetGetWidgetToFocusOnActivate(const FGetFocusWidget & InGetWidgetToFocusOnActivate)
```

Выполняет присваивание GetWidgetToFocusOnActivate из InGetWidgetToFocusOnActivate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 133–136

```
135 Записывает в GetWidgetToFocusOnActivate значение InGetWidgetToFocusOnActivate
```

<a id="sym-970324"></a>

## SCustomDialog::OnKeyDown

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 138 · function

```
FReply SCustomDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 138–146

```
140 Если (CommandList->ProcessCommandBindings(InKeyEvent))
142   Возвращает FReply::Handled()
145 Возвращает SWindow::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-970325"></a>

## SCustomDialog::OnIsActiveChanged

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 148 · function

```
bool SCustomDialog::OnIsActiveChanged(const FWindowActivateEvent & ActivateEvent)
```

AST · строки 148–165

```
151 Если (GetWidgetToFocusOnActivate.IsBound())
153   Записывает в WidgetToFocusOnActivate значение GetWidgetToFocusOnActivate.Execute()
156 Объявляет — FWindowActivateEvent ModifiedActivateEvent{ ActivateEvent };
159 Если (ActivateEvent.GetActivationType() == FWindowActivateEvent::EA_ActivateByMouse)
161   Вызывает ModifiedActivateEvent.SetActivationType(FWindowActivateEvent::EA_Activate)
164 Возвращает SWindow::OnIsActiveChanged(ModifiedActivateEvent)
```

<a id="sym-970326"></a>

## SCustomDialog::Show

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 167 · function

```
void SCustomDialog::Show()
```

AST · строки 167–190

```
169 Если (!FApp::IsUnattended() && !GIsRunningUnattendedScript && FSlateApplication::IsInitialized())
171   Объявляет — const TSharedRef<SWindow> Window = FSlateApplication::Get().AddWindow(StaticCastSharedRef<SWindow>(this->AsShared()), true);
172   Если (OnClosed.IsBound())
174     Вызывает Window->GetOnWindowClosedEvent().AddSPLambda(this, [this](const TSharedRef<SWindow>&) { OnClosed.Execute(); })
177 Иначе
179   Вызывает OnClosed.ExecuteIfBound()
180   Если (GWarn)
182     Вызывает GWarn->Logf(TEXT("Message dialog was triggered in unattended script mode, title: %s"), *Title.Get().ToString())
186 Если (GWarn)
188   Вызывает GWarn->Logf(TEXT("Message dialog closed, title: %s"), *Title.Get().ToString())
```

<a id="sym-970327"></a>

## SCustomDialog::Show::__anonb7c6a0f60102

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 174 · function

```
SCustomDialog::Show::__anonb7c6a0f60102(const TSharedRef<SWindow>&)
```

Лямбда AST · строки 174–174

```
174 Захват лямбды — [this]
174 Вызывает OnClosed.Execute()
```

<a id="sym-970328"></a>

## SCustomDialog::CreateContentBox

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 192 · function

```
TSharedRef<SWidget> SCustomDialog::CreateContentBox(const FArguments & InArgs)
```

AST · строки 192–242

```
194 Объявляет — TSharedRef<SHorizontalBox> ContentBox = SNew(SHorizontalBox);
196 Операция — ContentBox->AddSlot() .AutoWidth() .VAlign(InArgs._VAlignIcon) .HAlign(InArgs._HAlignIcon) [ SNew(SBox) .Padding(0.f, 0.f, 8.f, 0.f) .Visibility_Lambda([IconAttr = InArgs._Icon]() { return IconAttr.Get(nullptr) ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SImage) .DesiredSizeOverride(InArgs._IconDesiredSizeOverride) .Image(InArgs._Icon) ] ]
211 Если (InArgs._UseScrollBox)
213   Операция — ContentBox->AddSlot() .VAlign(InArgs._VAlignContent) .HAlign(InArgs._HAlignContent) .Padding(InArgs._ContentAreaPadding) [ SNew(SBox) .MaxDesiredHeight(InArgs._ScrollBoxMaxHeight) [ SNew(SScrollBox) + SScrollBox::Slot() [ InArgs._Content.Widget ] ] ]
229 Иначе
231   Операция — ContentBox->AddSlot() .FillWidth(1.0f) .VAlign(InArgs._VAlignContent) .HAlign(InArgs._HAlignContent) .Padding(InArgs._ContentAreaPadding) [ InArgs._Content.Widget ]
241 Возвращает ContentBox
```

<a id="sym-970329"></a>

## SCustomDialog::CreateContentBox::__anonb7c6a0f60202

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 203 · function

```
SCustomDialog::CreateContentBox::__anonb7c6a0f60202()
```

Лямбда AST · строки 203–203

```
203 Захват лямбды — [IconAttr = InArgs._Icon]
203 Возвращает IconAttr.Get(nullptr) ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-970330"></a>

## SCustomDialog::CreateButtonBox

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 244 · function

```
TSharedRef<SWidget> SCustomDialog::CreateButtonBox(const FArguments & InArgs)
```

AST · строки 244–331

```
246 Объявляет — TSharedPtr<SHorizontalBox> ButtonPanel;
247 Объявляет — TSharedRef<SHorizontalBox> ButtonBox = SNew(SHorizontalBox) // Before buttons + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ InArgs._BeforeButtons.Widget ] // Buttons + SHorizontalBox::Slot() .FillWidth(1.0f) .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ SAssignNew(ButtonPanel, SHorizontalBox) ];
268 Объявляет — bool bCanFocusLastPrimary = true;
269 Объявляет — bool bFocusedAnyButtonYet = false;
270 Цикл — for (int32 ButtonIndex = 0; ButtonIndex < InArgs._Buttons.Num(); ++ButtonIndex)
272   Объявляет — const FButton& Button = InArgs._Buttons[ButtonIndex];
274   Объявляет — const FButtonStyle* ButtonStyle = Button.bIsPrimary ? &FAppStyle::Get().GetWidgetStyle< FButtonStyle >( "PrimaryButton" ) : &FAppStyle::Get().GetWidgetStyle< FButtonStyle >("Button");
278   Объявляет — TSharedRef<SButton> ButtonWidget = SNew(SButton) .IsEnabled(Button.ButtonIsEnabled) .ToolTipText(Button.ButtonToolTipText) .OnClicked(FOnClicked::CreateSP( this, &SCustomDialog::OnButtonClicked, Button.OnClicked, ButtonIndex)) .ButtonStyle(ButtonStyle) [ SNew(STextBlock) .Text(Button.ButtonText) ];
289   Операция — ButtonPanel->AddSlot() .Padding(FAppStyle::Get().GetMargin("StandardDialog.SlotPadding")) .AutoWidth() [ ButtonWidget ]
296   Если (Button.bShouldFocus)
298     Записывает в bCanFocusLastPrimary значение false
301   Объявляет — const bool bIsLastButton = ButtonIndex == InArgs._Buttons.Num() - 1;
302   Если (Button.bShouldFocus || (bCanFocusLastPrimary && (Button.bIsPrimary || Button.ButtonRole == EButtonRole::Confirm)) || (bIsLastButton && !bFocusedAnyButtonYet))
306     Записывает в bFocusedAnyButtonYet значение true
307     Вызывает SetWidgetToFocusOnActivate(ButtonWidget)
311   Если (Button.ButtonRole == EButtonRole::Cancel)
314     Вызывает ensureMsgf(!bGeneratedCancelButton && !OnCancelHotkeyPressed.IsBound(), TEXT("Only use one Cancel function or Cancel role button."))
316     Записывает в bGeneratedCancelButton значение true
317     Записывает в OnCancelHotkeyPressed значение FSimpleDelegate::CreateSP( this, &SCustomDialog::OnHotkeyPressed, Button.OnClicked, ButtonIndex)
320   Иначе
320     Если (Button.ButtonRole == EButtonRole::Confirm)
323       Вызывает ensureMsgf(!bGeneratedConfirmButton && !OnConfirmHotkeyPressed.IsBound(), TEXT("Only use one Confirm function or Confirm role button."))
325       Записывает в bGeneratedConfirmButton значение true
326       Записывает в OnConfirmHotkeyPressed значение FSimpleDelegate::CreateSP( this, &SCustomDialog::OnHotkeyPressed, Button.OnClicked, ButtonIndex)
330 Возвращает ButtonBox
```

<a id="sym-970331"></a>

## SCustomDialog::OnButtonClicked

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 334 · function

```
FReply SCustomDialog::OnButtonClicked(FSimpleDelegate OnClicked,int32 ButtonIndex)
```

AST · строки 334–338

```
336 Вызывает OnHotkeyPressed(OnClicked, ButtonIndex)
337 Возвращает FReply::Handled()
```

<a id="sym-970332"></a>

## SCustomDialog::OnHotkeyPressed

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 341 · function

```
void SCustomDialog::OnHotkeyPressed(FSimpleDelegate OnClicked,int32 ButtonIndex)
```

AST · строки 341–351

```
343 Записывает в LastPressedButton значение ButtonIndex
345 Если (bAutoCloseOnButtonPress)
347   Вызывает RequestDestroyWindow()
350 Вызывает OnClicked.ExecuteIfBound()
```

<a id="sym-970333"></a>

## SCustomDialog::CanExecuteCancel

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 353 · function

```
bool SCustomDialog::CanExecuteCancel() const
```

Возвращает результат OnCancelHotkeyPressed.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 353–357

```
356 Возвращает OnCancelHotkeyPressed.IsBound()
```

<a id="sym-970334"></a>

## SCustomDialog::ExecuteCancel

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 359 · function

```
void SCustomDialog::ExecuteCancel()
```

Передаёт управление OnCancelHotkeyPressed.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 359–363

```
362 Вызывает OnCancelHotkeyPressed.ExecuteIfBound()
```

<a id="sym-970335"></a>

## SCustomDialog::CanExecuteConfirm

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 365 · function

```
bool SCustomDialog::CanExecuteConfirm() const
```

Возвращает результат OnConfirmHotkeyPressed.IsBound без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 365–369

```
368 Возвращает OnConfirmHotkeyPressed.IsBound()
```

<a id="sym-970336"></a>

## SCustomDialog::ExecuteConfirm

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 371 · function

```
void SCustomDialog::ExecuteConfirm()
```

Передаёт управление OnConfirmHotkeyPressed.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 371–375

```
374 Вызывает OnConfirmHotkeyPressed.ExecuteIfBound()
```

<a id="sym-970337"></a>

## SCustomDialogShowModalTest::RunTest

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 382 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (SCustomDialogShowModalTest,"System.ToolWidgets.CustomDialog.ShowModalInvokesOnClosedWhenUnattended",EAutomationTestFlags::EditorContext|EAutomationTestFlags::CommandletContext|EAutomationTestFlags::EngineFilter)bool SCustomDialogShowModalTest::RunTest(const FString & Parameters)
```

AST · строки 382–392

```
384 Объявляет — bool bClosed = false;
385 Объявляет — const TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(FText::FromString("Test dialog.")) .OnClosed_Lambda([&bClosed] { bClosed = true; });
389 Вызывает Dialog->ShowModal()
391 Возвращает bClosed == true
```

<a id="sym-970338"></a>

## SCustomDialogShowModalTest::RunTest::__anonb7c6a0f60302

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 387 · function

```
SCustomDialogShowModalTest::RunTest::__anonb7c6a0f60302
```

Лямбда AST · строки 387–387

```
387 Захват лямбды — [&bClosed]
387 Записывает в bClosed значение true
```

<a id="sym-970339"></a>

## SCustomDialogShowTest::RunTest

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 397 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (SCustomDialogShowTest,"System.ToolWidgets.CustomDialog.ShowInvokesOnClosedWhenUnattended",EAutomationTestFlags::EditorContext|EAutomationTestFlags::CommandletContext|EAutomationTestFlags::EngineFilter)bool SCustomDialogShowTest::RunTest(const FString & Parameters)
```

AST · строки 397–407

```
399 Объявляет — bool bClosed = false;
400 Объявляет — const TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(FText::FromString("Test dialog.")) .OnClosed_Lambda([&bClosed] { bClosed = true; });
404 Вызывает Dialog->Show()
406 Возвращает bClosed == true
```

<a id="sym-970340"></a>

## SCustomDialogShowTest::RunTest::__anonb7c6a0f60402

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 402 · function

```
SCustomDialogShowTest::RunTest::__anonb7c6a0f60402
```

Лямбда AST · строки 402–402

```
402 Захват лямбды — [&bClosed]
402 Записывает в bClosed значение true
```

<a id="sym-970341"></a>

## SCustomDialogShowModalReturnTest::RunTest

Source/Developer/ToolWidgets/Private/Dialog/SCustomDialog.cpp, строка 412 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (SCustomDialogShowModalReturnTest,"System.ToolWidgets.CustomDialog.ShowModalReturnsDefaultValueInUnattendedMode",EAutomationTestFlags::EditorContext|EAutomationTestFlags::CommandletContext|EAutomationTestFlags::EngineFilter)bool SCustomDialogShowModalReturnTest::RunTest(const FString & Parameters)
```

AST · строки 412–419

```
414 Объявляет — const TSharedRef<SCustomDialog> Dialog = SNew(SCustomDialog) .Title(FText::FromString("Test dialog."));
417 Объявляет — const int32 DefaultValue = 5;
418 Возвращает Dialog->ShowModal(DefaultValue) == DefaultValue
```

<a id="sym-970342"></a>

## SMessageDialog::Construct

Source/Developer/ToolWidgets/Private/Dialog/SMessageDialog.cpp, строка 18 · function

```
void SMessageDialog::Construct(const FArguments & InArgs)
```

AST с фрагментами · строки 18–91

```
20 Записывает в Message значение InArgs._Message
22 Объявляет — TSharedPtr<SWidget> TextBlockWidget;
23 Если (InArgs._UseRichText)
25   Объявляет — TSharedRef<SRichTextBlock> RichTextBlock = SNew(SRichTextBlock) .Text(Message) .MinDesiredWidth(InArgs._ContentMinWidth) .WrapTextAt(InArgs._WrapMessageAt) .Decorators(InArgs._Decorators);
31   Если (InArgs._DecoratorStyleSet)
33     Вызывает RichTextBlock->SetDecoratorStyleSet(InArgs._DecoratorStyleSet)
36   Записывает в TextBlockWidget значение RichTextBlock
38 Иначе
40   Записывает в TextBlockWidget значение SNew(STextBlock) .Text(Message) .MinDesiredWidth(InArgs._ContentMinWidth) .WrapTextAt(InArgs._WrapMessageAt)
46 Объявляет — const FText CopyToolTipText = NSLOCTEXT("SChoiceDialog", "CopyMessageTooltip", "Copy the text in this message to the clipboard (CTRL+C)");
48 Вызывает SCustomDialog::Construct(SCustomDialog::FArguments() .Title(InArgs._Title) .Content() [ TextBlockWidget.ToSharedRef() ] .WindowArguments(InArgs._WindowArguments) .RootPadding(16.f) .Buttons(InArgs._Buttons) .AutoCloseOnButtonPress(InArgs._AutoCloseOnButtonPress) .Icon(InArgs._Icon) .HAlignContent(HAlign_Fill) .VAlignContent(VAlign_Fill) .IconDesiredSizeOverride(FVector2D(24.f, 24.f)) .HAlignIcon(HAlign_Left) .VAlignIcon(VAlign_Top) .ContentAreaPadding(FMargin(16.f, 0.f, 0.f, 0.f)) .UseScrollBox(InArgs._UseScrollBox) .ScrollBoxMaxHeight(InArgs._ScrollBoxMaxHeight) .ButtonAreaPadding(FMargin(0.f, 32.f, 0.f, 0.f)) .OnClosed(InArgs._OnClosed) .BeforeButtons() [ #if WITH_EDITOR SNew(SButton) .ButtonStyle(FAppStyle::Get(), "SimpleButton") .OnClicked(this, &SMessageDialog::OnCopyMessage) .ToolTipText(CopyToolTipText) .ContentPadding(2.f) .Content() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.Clipboard")) .ColorAndOpacity(FSlateColor::UseForeground()) ] #else SNew(SHyperlink) .OnNavigate_Lambda( [this]() { OnCopyMessage(); } ) // using a lambda here to avoid changing the signature of OnCopyMessage .Text( NSLOCTEXT("SChoiceDialog", "CopyMessageHyperlink", "Copy") ) .ToolTipText(CopyToolTipText) #endif ] )
```

<a id="sym-970343"></a>

## SMessageDialog::OnKeyDown

Source/Developer/ToolWidgets/Private/Dialog/SMessageDialog.cpp, строка 93 · function

```
FReply SMessageDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

AST · строки 93–102

```
95 Если (InKeyEvent.GetKey() == EKeys::C && InKeyEvent.IsControlDown())
97   Вызывает CopyMessageToClipboard()
98   Возвращает FReply::Handled()
101 Возвращает SCustomDialog::OnKeyDown(MyGeometry, InKeyEvent)
```

<a id="sym-970344"></a>

## SMessageDialog::OnCopyMessage

Source/Developer/ToolWidgets/Private/Dialog/SMessageDialog.cpp, строка 104 · function

```
FReply SMessageDialog::OnCopyMessage()
```

AST · строки 104–108

```
106 Вызывает CopyMessageToClipboard()
107 Возвращает FReply::Handled()
```

<a id="sym-970345"></a>

## SMessageDialog::CopyMessageToClipboard

Source/Developer/ToolWidgets/Private/Dialog/SMessageDialog.cpp, строка 110 · function

```
void SMessageDialog::CopyMessageToClipboard()
```

AST · строки 110–113

```
112 Вызывает FPlatformApplicationMisc::ClipboardCopy(*Message.ToString())
```

<a id="sym-970346"></a>

## SCustomTextFilterDialog::Construct

Source/Developer/ToolWidgets/Private/Filters/SCustomTextFilterDialog.cpp, строка 13 · function

```
void SCustomTextFilterDialog::Construct(const FArguments & InArgs)
```

AST · строки 13–209

```
15 Записывает в FilterData значение InArgs._FilterData
16 Записывает в InitialFilterData значение FilterData
17 Записывает в bInEditMode значение InArgs._InEditMode
18 Записывает в bEnableColorEditing значение InArgs._InEnableColorEditing
19 Записывает в OnCreateFilter значение InArgs._OnCreateFilter
20 Записывает в OnDeleteFilter значение InArgs._OnDeleteFilter
21 Записывает в OnCancelClicked значение InArgs._OnCancelClicked
22 Записывает в OnModifyFilter значение InArgs._OnModifyFilter
23 Записывает в OnGetFilterLabels значение InArgs._OnGetFilterLabels
25 Объявляет — TSharedPtr<SHorizontalBox> ButtonBox = SNew(SHorizontalBox);
28 Если (bInEditMode)
31   Операция — ButtonBox->AddSlot() .FillWidth(1.0f) .Padding(0.f, 0.f, 16.f, 0.f) .HAlign(HAlign_Right) [ SNew(SPrimaryButton) .Text(LOCTEXT("ModifyFilterButton", "Save")) .OnClicked(this, &SCustomTextFilterDialog::OnModifyButtonClicked) ]
42   Операция — ButtonBox->AddSlot() .AutoWidth() .Padding(0.f, 0.f, 16.f, 0.f) .HAlign(HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("DeleteButton", "Delete")) .OnClicked(this, &SCustomTextFilterDialog::OnDeleteButtonClicked) ]
52 Иначе
55   Операция — ButtonBox->AddSlot() .FillWidth(1.0f) .Padding(0.f, 0.f, 16.f, 0.f) .HAlign(HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("CreateAndApplyButton", "Create and Apply")) .OnClicked(this, &SCustomTextFilterDialog::OnCreateFilterButtonClicked, true) ]
66   Операция — ButtonBox->AddSlot() .AutoWidth() .Padding(0.f, 0.f, 16.f, 0.f) .HAlign(HAlign_Right) [ SNew(SPrimaryButton) .Text(LOCTEXT("CreateButton", "Create")) .OnClicked(this, &SCustomTextFilterDialog::OnCreateFilterButtonClicked, false) ]
79 Операция — ButtonBox->AddSlot() .AutoWidth() .Padding(0.f, 0.f, 16.f, 0.f) .HAlign(HAlign_Right) [ SNew(SButton) .Text(LOCTEXT("CancelButton", "Cancel")) .OnClicked(this, &SCustomTextFilterDialog::OnCancelButtonClicked) ]
89 Операция — ChildSlot [ SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Brushes.Panel")) [ SNew(SVerticalBox) // Filter Name and Color + SVerticalBox::Slot() .Padding(0.f, 38.f, 0.f, 0.f) .AutoHeight() [ SNew(SHorizontalBox) // Filter Name Text + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(34.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("FilterLabelText", "Filter Label")) .ToolTipText(LOCTEXT("FilterLabelTooltip", "Display name of the filter")) ] // Filter Name Input Box + SHorizontalBox::Slot() .AutoWidth() .Padding(21.f, 0.f, 0.f, 0.f) [ SNew(SBox) .WidthOverride(bEnableColorEditing ? 254.f : 556.f) [ SAssignNew(FilterLabelTextBox, SEditableTextBox) .Text_Lambda([this] () { return this->FilterData.FilterLabel; }) .OnTextChanged_Lambda([this] (const FText& InText) { this->FilterData.FilterLabel = InText; }) ] ] // Filter Color Text + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(21.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Visibility(bEnableColorEditing ? EVisibility::Visible : EVisibility::Collapsed) .Text(LOCTEXT("FilterColorText", "Color")) .ToolTipText(LOCTEXT("FilterColorTooltip", "Display color of the filter button")) ] // Filter Color + SHorizontalBox::Slot() .AutoWidth() .Padding(21.f, 0.f, 0.f, 0.f) [ SAssignNew(ColorBlock, SColorBlock ) .Visibility(bEnableColorEditing ? EVisibility::Visible : EVisibility::Collapsed) .Color_Lambda([this] () { return this->FilterData.FilterColor; }) .CornerRadius(FVector4(4.0f, 4.0f, 4.0f, 4.0f)) .Size(FVector2D(70.0f, 22.0f)) .AlphaDisplayMode(EColorBlockAlphaDisplayMode::Ignore) .OnMouseButtonDown( this, &SCustomTextFilterDialog::ColorBlock_OnMouseButtonDown ) ] ] // Filter String + SVerticalBox::Slot() .AutoHeight() .Padding(0.f, 21.f, 0.f, 0.f) [ SNew(SHorizontalBox) // Filter String Text + SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .Padding(31.f, 0.f, 0.f, 0.f) [ SNew(STextBlock) .Text(LOCTEXT("FilterStringText", "Filter String")) .ToolTipText(LOCTEXT("FilterStringTooltip", "String literal to query for")) ] // Filter Name Input Box + SHorizontalBox::Slot() .AutoWidth() .Padding(21.f, 0.f, 0.f, 0.f) [ SNew(SBox) .WidthOverride(556.f) [ SNew(SEditableTextBox) .Text_Lambda([this] () { return this->FilterData.FilterString; }) .OnTextChanged_Lambda([this] (const FText& InText) { this->FilterData.FilterString = InText; }) ] ] ] // Buttons + SVerticalBox::Slot() .VAlign(VAlign_Bottom) .Padding(0.f, 0.f, 0.f, 16.f) [ ButtonBox.ToSharedRef() ] ] ]
```

<a id="sym-970347"></a>

## SCustomTextFilterDialog::Construct::__anon224f32ca0102

Source/Developer/ToolWidgets/Private/Filters/SCustomTextFilterDialog.cpp, строка 123 · function

```
SCustomTextFilterDialog::Construct::__anon224f32ca0102()
```

Лямбда AST · строки 123–125

```
122 Захват лямбды — [this]
124 Возвращает this->FilterData.FilterLabel
```

<a id="sym-970348"></a>

## SCustomTextFilterDialog::Construct::__anon224f32ca0202

Source/Developer/ToolWidgets/Private/Filters/SCustomTextFilterDialog.cpp, строка 127 · function

```
SCustomTextFilterDialog::Construct::__anon224f32ca0202(const FText& InText)
```

Лямбда AST · строки 127–129

```
126 Захват лямбды — [this]
128 Записывает в this->FilterData.FilterLabel значение InText
```

<a id="sym-970349"></a>

## SCustomTextFilterDialog::Construct::__anon224f32ca0302

Source/Developer/ToolWidgets/Private/Filters/SCustomTextFilterDialog.cpp, строка 152 · function

```
SCustomTextFilterDialog::Construct::__anon224f32ca0302()
```

Лямбда AST · строки 152–154

```
151 Захват лямбды — [this]
153 Возвращает this->FilterData.FilterColor
```

<a id="sym-970350"></a>

## SCustomTextFilterDialog::Construct::__anon224f32ca0402

Source/Developer/ToolWidgets/Private/Filters/SCustomTextFilterDialog.cpp, строка 188 · function

```
SCustomTextFilterDialog::Construct::__anon224f32ca0402()
```

Лямбда AST · строки 188–190

```
187 Захват лямбды — [this]
189 Возвращает this->FilterData.FilterString
```

<a id="sym-970351"></a>

## SCustomTextFilterDialog::Construct::__anon224f32ca0502

Source/Developer/ToolWidgets/Private/Filters/SCustomTextFilterDialog.cpp, строка 192 · function

```
SCustomTextFilterDialog::Construct::__anon224f32ca0502(const FText& InText)
```

Лямбда AST · строки 192–194

```
191 Захват лямбды — [this]
193 Записывает в this->FilterData.FilterString значение InText
```

<a id="sym-970352"></a>

## SCustomTextFilterDialog::ColorBlock_OnMouseButtonDown

Source/Developer/ToolWidgets/Private/Filters/SCustomTextFilterDialog.cpp, строка 211 · function

```
FReply SCustomTextFilterDialog::ColorBlock_OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 211–226

```
213 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
215   Объявляет — FColorPickerArgs PickerArgs = FColorPickerArgs(FilterData.FilterColor, FOnLinearColorValueChanged::CreateSP(this, &SCustomTextFilterDialog::HandleColorValueChanged));
216   Записывает в PickerArgs.bIsModal значение true
217   Записывает в PickerArgs.ParentWidget значение ColorBlock
218   Вызывает OpenColorPicker(PickerArgs)
220   Возвращает FReply::Handled()
222 Иначе
224   Возвращает FReply::Unhandled()
```

<a id="sym-970353"></a>

## SCustomTextFilterDialog::HandleColorValueChanged

Source/Developer/ToolWidgets/Private/Filters/SCustomTextFilterDialog.cpp, строка 228 · function

```
void SCustomTextFilterDialog::HandleColorValueChanged(FLinearColor NewValue)
```

Выполняет присваивание FilterData.FilterColor из NewValue. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 228–231

```
230 Записывает в FilterData.FilterColor значение NewValue
```

<a id="sym-970354"></a>

## SCustomTextFilterDialog::CheckFilterValidity

Source/Developer/ToolWidgets/Private/Filters/SCustomTextFilterDialog.cpp, строка 233 · function

```
bool SCustomTextFilterDialog::CheckFilterValidity() const
```

AST · строки 233–261

```
235 Если (FilterData.FilterLabel.IsEmpty())
237   Вызывает FilterLabelTextBox->SetError(LOCTEXT("EmptyFilterLabelError", "Filter Label cannot be empty"))
238   Возвращает false
241 Если (OnGetFilterLabels.IsBound())
243   Объявляет — TArray<FText> ExistingFilterLabels;
244   Вызывает OnGetFilterLabels.Execute(ExistingFilterLabels)
247   Перебор — for(const FText& FilterLabel : ExistingFilterLabels)
252     Если (FilterLabel.EqualTo(FilterData.FilterLabel) && !(bInEditMode && FilterLabel.EqualTo(InitialFilterData.FilterLabel)))
254       Вызывает FilterLabelTextBox->SetError(LOCTEXT("DuplicateFilterLabelError", "A filter with this label already exists!"))
255       Возвращает false
260 Возвращает true
```

<a id="sym-970355"></a>

## SCustomTextFilterDialog::OnCreateFilterButtonClicked

Source/Developer/ToolWidgets/Private/Filters/SCustomTextFilterDialog.cpp, строка 263 · function

```
FReply SCustomTextFilterDialog::OnCreateFilterButtonClicked(bool bApplyFilter) const
```

AST · строки 263–273

```
265 Если (!CheckFilterValidity())
267   Возвращает FReply::Handled()
270 Вызывает OnCreateFilter.ExecuteIfBound(FilterData, bApplyFilter)
272 Возвращает FReply::Handled()
```

<a id="sym-970356"></a>

## SCustomTextFilterDialog::OnDeleteButtonClicked

Source/Developer/ToolWidgets/Private/Filters/SCustomTextFilterDialog.cpp, строка 275 · function

```
FReply SCustomTextFilterDialog::OnDeleteButtonClicked() const
```

AST · строки 275–280

```
277 Вызывает OnDeleteFilter.ExecuteIfBound()
279 Возвращает FReply::Handled()
```

<a id="sym-970357"></a>

## SCustomTextFilterDialog::OnCancelButtonClicked

Source/Developer/ToolWidgets/Private/Filters/SCustomTextFilterDialog.cpp, строка 282 · function

```
FReply SCustomTextFilterDialog::OnCancelButtonClicked() const
```

AST · строки 282–287

```
284 Вызывает OnCancelClicked.ExecuteIfBound()
286 Возвращает FReply::Handled()
```

<a id="sym-970358"></a>

## SCustomTextFilterDialog::OnModifyButtonClicked

Source/Developer/ToolWidgets/Private/Filters/SCustomTextFilterDialog.cpp, строка 289 · function

```
FReply SCustomTextFilterDialog::OnModifyButtonClicked() const
```

AST · строки 289–299

```
291 Если (!CheckFilterValidity())
293   Возвращает FReply::Handled()
296 Вызывает OnModifyFilter.ExecuteIfBound(FilterData)
298 Возвращает FReply::Handled()
```

<a id="sym-970359"></a>

## SFilterSearchBoxImpl::DECLARE_DELEGATE_RetVal

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 22 · function

```
SFilterSearchBoxImpl::DECLARE_DELEGATE_RetVal(EVisibility,FGetSearchHistoryVisibility)
```

Границы Ctags · строки 22–31

```
31 Пустое тело функции.
```

<a id="sym-970360"></a>

## SFilterSearchBoxImpl::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 34 · prototype

```
SFilterSearchBoxImpl::SLATE_ATTRIBUTE(FText,HintText)
```

[Одноимённые определения макроса](macros.md#macro-1805)

Комментарий исходника

```
The text displayed in the SearchBox when no text has been entered
```

<a id="sym-970361"></a>

## SFilterSearchBoxImpl::SetOnSaveSearchHandler

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 76 · prototype

```
void SFilterSearchBoxImpl::SetOnSaveSearchHandler(SFilterSearchBox::FOnSaveSearchClicked InOnSaveSearchHandler)
```

[Разбор связанной реализации](symbols-0971.md#sym-970366)

Комментарий исходника

```
Show a + button next to the current search, and set the handler for when that is clicked
```

<a id="sym-970362"></a>

## SFilterSearchBoxImpl::Construct

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 87 · function

```
void SFilterSearchBoxImpl::Construct(const FArguments & InArgs)
```

AST · строки 87–170

```
89 Вызывает SSearchBox::Construct( SSearchBox::FArguments() .Style(&FAppStyle::GetWidgetStyle<FSearchBoxStyle>("FilterBar.SearchBox")) .InitialText(InArgs._InitialText) .HintText(InArgs._HintText) .OnTextChanged(InArgs._OnTextChanged) .OnTextCommitted(InArgs._OnTextCommitted) .SelectAllTextWhenFocused( false ) .DelayChangeNotificationsWhileTyping( InArgs._DelayChangeNotificationsWhileTyping ) .DelayChangeNotificationsWhileTypingSeconds( InArgs._DelayChangeNotificationsWhileTypingSeconds ) .OnKeyDownHandler(InArgs._OnKeyDownHandler) )
101 Записывает в OnSaveSearchClicked значение InArgs._OnSaveSearchClicked
102 Записывает в GetSearchHistoryVisibility значение InArgs._GetSearchHistoryVisibility
105 Операция — Box->AddSlot() .VAlign(VAlign_Center) .HAlign(HAlign_Right) .AutoWidth() .Padding(-4.f, 0.f, 0.f, 0.f) // Negative padding intentional to have the same padding between all buttons [ // Button to save the currently occurring search SNew(SButton) .AddMetaData<FTagMetaData>(FTagMetaData(TEXT("CreateFilterFromCurrentSearchButton"))) .ContentPadding(0.f) .ToolTipText(LOCTEXT("SaveSearchButtonToolTipText", "Save current search as a filter or collection.")) .Visibility_Lambda([this]() { // Only visible if there is a search active currently and the OnSaveSearchClicked delegate is bound return this->GetText().IsEmpty() || !this->OnSaveSearchClicked.IsBound() ? EVisibility::Collapsed : EVisibility::Visible; }) .ButtonStyle(FAppStyle::Get(), "HoverOnlyButton") .OnClicked_Lambda([this]() { this->OnSaveSearchClicked.ExecuteIfBound(this->GetText()); return FReply::Handled(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.PlusCircle")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
135 Операция — Box->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ // Chevron to open the search history dropdown SNew(SButton) .ContentPadding(0.f) .ButtonStyle(FAppStyle::Get(), "HoverOnlyButton") .ClickMethod(EButtonClickMethod::MouseDown) .OnClicked(InArgs._OnSearchHistoryClicked) .ToolTipText(LOCTEXT("SearchHistoryToolTipText", "Show recent searches.")) .Visibility_Lambda([this]() { return this->GetSearchHistoryVisibility.Execute(); }) [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("Icons.ChevronDown")) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
159 Если (InArgs._ExtraWidget.IsValid())
161   Операция — Box->AddSlot() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .AutoWidth() .Padding(0.f, 0.f, 4.f, 0.f) [ InArgs._ExtraWidget.ToSharedRef() ]
```

<a id="sym-970363"></a>

## SFilterSearchBoxImpl::Construct::__anonc5ec59590102

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 117 · function

```
SFilterSearchBoxImpl::Construct::__anonc5ec59590102()
```

Лямбда AST · строки 117–120

```
116 Захват лямбды — [this]
119 Возвращает this->GetText().IsEmpty() || !this->OnSaveSearchClicked.IsBound() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-970364"></a>

## SFilterSearchBoxImpl::Construct::__anonc5ec59590202

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 123 · function

```
SFilterSearchBoxImpl::Construct::__anonc5ec59590202()
```

Лямбда AST · строки 123–126

```
122 Захват лямбды — [this]
124 Вызывает this->OnSaveSearchClicked.ExecuteIfBound(this->GetText())
125 Возвращает FReply::Handled()
```

<a id="sym-970365"></a>

## SFilterSearchBoxImpl::Construct::__anonc5ec59590302

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 149 · function

```
SFilterSearchBoxImpl::Construct::__anonc5ec59590302()
```

Лямбда AST · строки 149–151

```
148 Захват лямбды — [this]
150 Возвращает this->GetSearchHistoryVisibility.Execute()
```

<a id="sym-970366"></a>

## SFilterSearchBoxImpl::SetOnSaveSearchHandler

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 172 · function

```
void SFilterSearchBoxImpl::SetOnSaveSearchHandler(SFilterSearchBox::FOnSaveSearchClicked InOnSaveSearchHandler)
```

Выполняет присваивание OnSaveSearchClicked из InOnSaveSearchHandler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 172–175

```
174 Записывает в OnSaveSearchClicked значение InOnSaveSearchHandler
```

<a id="sym-970367"></a>

## SFilterSearchBox::Construct

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 177 · function

```
void SFilterSearchBox::Construct(const FArguments & InArgs)
```

AST · строки 177–233

```
179 Записывает в MaxSearchHistory значение InArgs._MaxSearchHistory
180 Записывает в OnTextChanged значение InArgs._OnTextChanged
181 Записывает в OnTextCommitted значение InArgs._OnTextCommitted
182 Записывает в bShowSearchHistory значение InArgs._ShowSearchHistory
184 Если (InArgs._SearchHistory.IsEmpty())
187   Записывает в EmptySearchHistoryText значение MakeShareable(new FText(LOCTEXT("EmptySearchHistoryText", "The Search History is Empty")))
188   Вызывает SearchHistory.Add(EmptySearchHistoryText)
190 Иначе
193   Вызывает SearchHistory.Reserve(InArgs._SearchHistory.Num())
194   Перебор — for (const FText& SearchText : InArgs._SearchHistory)
196     Вызывает SearchHistory.Add(MakeShared<FText>(SearchText))
200 Операция — ChildSlot [ SAssignNew(SearchHistoryBox, SMenuAnchor) .Placement(EMenuPlacement::MenuPlacement_ComboBoxRight) [ SAssignNew(SearchBox, SFilterSearchBoxImpl) .InitialText(InArgs._InitialText) .HintText(InArgs._HintText) .OnTextChanged(this, &SFilterSearchBox::HandleTextChanged) .OnTextCommitted(this, &SFilterSearchBox::HandleTextCommitted) .DelayChangeNotificationsWhileTyping( InArgs._DelayChangeNotificationsWhileTyping ) .DelayChangeNotificationsWhileTypingSeconds( InArgs._DelayChangeNotificationsWhileTypingSeconds ) .OnKeyDownHandler(InArgs._OnKeyDownHandler) .OnSearchHistoryClicked(this, &SFilterSearchBox::OnClickedSearchHistory) .GetSearchHistoryVisibility(this, &SFilterSearchBox::GetSearchHistoryVisibility) .OnSaveSearchClicked(InArgs._OnSaveSearchClicked) .ExtraWidget(InArgs._ExtraWidget) ] .MenuContent ( SNew(SBorder) .BorderImage(FAppStyle::GetBrush("Menu.Background")) .Padding( FMargin(2.f) ) [ SAssignNew(SearchHistoryListView, SListView< TSharedPtr<FText> >) .ListItemsSource(&SearchHistory) .SelectionMode( ESelectionMode::Single ) .OnGenerateRow(this, &SFilterSearchBox::MakeSearchHistoryRowWidget) .OnSelectionChanged( this, &SFilterSearchBox::OnSelectionChanged) .ScrollbarDragFocusCause(EFocusCause::SetDirectly) ] ) ]
```

<a id="sym-970368"></a>

## SFilterSearchBox::SupportsKeyboardFocus

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 235 · function

```
bool SFilterSearchBox::SupportsKeyboardFocus() const
```

Возвращает результат SearchBox->SupportsKeyboardFocus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 235–238

```
237 Возвращает SearchBox->SupportsKeyboardFocus()
```

<a id="sym-970369"></a>

## SFilterSearchBox::HasKeyboardFocus

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 240 · function

```
bool SFilterSearchBox::HasKeyboardFocus() const
```

Возвращает результат SearchBox->HasKeyboardFocus без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 240–244

```
243 Возвращает SearchBox->HasKeyboardFocus()
```

<a id="sym-970370"></a>

## SFilterSearchBox::OnFocusReceived

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 246 · function

```
FReply SFilterSearchBox::OnFocusReceived(const FGeometry & MyGeometry,const FFocusEvent & InFocusEvent)
```

AST · строки 246–250

```
249 Возвращает FReply::Handled().SetUserFocus(SearchBox.ToSharedRef(), InFocusEvent.GetCause())
```

<a id="sym-970371"></a>

## SFilterSearchBox::HandleTextChanged

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 253 · function

```
void SFilterSearchBox::HandleTextChanged(const FText & NewText)
```

Передаёт управление OnTextChanged.ExecuteIfBound с аргументами NewText. Сам вызов записан как отдельная инструкция.

AST · строки 253–256

```
255 Вызывает OnTextChanged.ExecuteIfBound(NewText)
```

<a id="sym-970372"></a>

## SFilterSearchBox::HandleTextCommitted

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 259 · function

```
void SFilterSearchBox::HandleTextCommitted(const FText & NewText,ETextCommit::Type CommitType)
```

AST · строки 259–266

```
262 Вызывает SetText(NewText)
263 Вызывает OnTextCommitted.ExecuteIfBound(NewText, CommitType)
265 Вызывает UpdateSearchHistory(NewText)
```

<a id="sym-970373"></a>

## SFilterSearchBox::SetText

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 268 · function

```
void SFilterSearchBox::SetText(const TAttribute<FText> & InNewText)
```

Передаёт управление SearchBox->SetText с аргументами InNewText. Сам вызов записан как отдельная инструкция.

AST · строки 268–271

```
270 Вызывает SearchBox->SetText(InNewText)
```

<a id="sym-970374"></a>

## SFilterSearchBox::GetText

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 273 · function

```
FText SFilterSearchBox::GetText() const
```

Возвращает результат SearchBox->GetText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 273–276

```
275 Возвращает SearchBox->GetText()
```

<a id="sym-970375"></a>

## SFilterSearchBox::GetSearchHistory

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 278 · function

```
TArray<FText> SFilterSearchBox::GetSearchHistory() const
```

AST · строки 278–294

```
280 Объявляет — TArray<FText> Results;
283 Если (SearchHistory.Num() == 1 && SearchHistory[0] == EmptySearchHistoryText)
285   Возвращает Results
288 Вызывает Results.Reserve(SearchHistory.Num())
289 Перебор — for (const TSharedPtr<FText>& SearchHistoryText : SearchHistory)
291   Вызывает Results.Add(*SearchHistoryText.Get())
293 Возвращает Results
```

<a id="sym-970376"></a>

## SFilterSearchBox::SetError

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 296 · function

```
void SFilterSearchBox::SetError(const FText & InError)
```

Передаёт управление SearchBox->SetError с аргументами InError. Сам вызов записан как отдельная инструкция.

AST · строки 296–299

```
298 Вызывает SearchBox->SetError(InError)
```

<a id="sym-970377"></a>

## SFilterSearchBox::SetError

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 301 · function

```
void SFilterSearchBox::SetError(const FString & InError)
```

Передаёт управление SearchBox->SetError с аргументами InError. Сам вызов записан как отдельная инструкция.

AST · строки 301–304

```
303 Вызывает SearchBox->SetError(InError)
```

<a id="sym-970378"></a>

## SFilterSearchBox::OnFocusLost

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 306 · function

```
void SFilterSearchBox::OnFocusLost(const FFocusEvent & InFocusEvent)
```

AST · строки 306–310

```
309 Вызывает UpdateSearchHistory(SearchBox->GetText())
```

<a id="sym-970379"></a>

## SFilterSearchBox::OnSelectionChanged

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 313 · function

```
void SFilterSearchBox::OnSelectionChanged(TSharedPtr<FText> NewValue,ESelectInfo::Type SelectInfo)
```

AST · строки 313–323

```
318 Если (SelectInfo != ESelectInfo::OnNavigation && NewValue && NewValue != EmptySearchHistoryText)
320   Вызывает SearchBox->SetText(*NewValue)
321   Вызывает SearchHistoryBox->SetIsOpen(false)
```

<a id="sym-970380"></a>

## SFilterSearchBox::MakeSearchHistoryRowWidget

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 325 · function

```
TSharedRef<ITableRow> SFilterSearchBox::MakeSearchHistoryRowWidget(TSharedPtr<FText> SearchText,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 325–349

```
327 Объявляет — bool bIsEmptySearchHistory = (SearchText == EmptySearchHistoryText);
328 Объявляет — EHorizontalAlignment TextAlignment = (bIsEmptySearchHistory) ? HAlign_Center : HAlign_Left;
330 Объявляет — TSharedPtr<SHorizontalBox> RowWidget = SNew(SHorizontalBox);
333 Операция — RowWidget->AddSlot() .HAlign(TextAlignment) .VAlign(VAlign_Center) .MaxWidth(500.0f) .FillWidth(1.0f) [ SNew(STextBlock) .Text(*SearchText.Get()) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) ]
344 Возвращает SNew(STableRow< TSharedPtr<FString> >, OwnerTable) .ShowSelection(!bIsEmptySearchHistory) [ RowWidget.ToSharedRef() ]
```

<a id="sym-970381"></a>

## SFilterSearchBox::UpdateSearchHistory

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 351 · function

```
void SFilterSearchBox::UpdateSearchHistory(const FText & NewText)
```

AST · строки 351–385

```
354 Если (NewText.IsEmpty())
356   Завершает вызов без значения
360 Если (SearchHistory.Num() == 1 && SearchHistory[0] == EmptySearchHistoryText)
362   Вызывает SearchHistory.Empty()
366 Вызывает SearchHistory.RemoveAll([&NewText](TSharedPtr<FText> SearchHistoryText) { if(SearchHistoryText->CompareTo(NewText) == 0) { return true; } return false; })
376 Вызывает SearchHistory.Insert(MakeShareable(new FText(NewText)), 0)
379 Цикл с условием — while( SearchHistory.Num() > MaxSearchHistory)
381   Вызывает SearchHistory.RemoveAt( SearchHistory.Num()-1 )
384 Вызывает SearchHistoryListView->RequestListRefresh()
```

<a id="sym-970382"></a>

## SFilterSearchBox::UpdateSearchHistory::__anonc5ec59590402

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 367 · function

```
SFilterSearchBox::UpdateSearchHistory::__anonc5ec59590402(TSharedPtr<FText> SearchHistoryText)
```

Лямбда AST · строки 367–373

```
366 Захват лямбды — [&NewText]
368 Если (SearchHistoryText->CompareTo(NewText) == 0)
370   Возвращает true
372 Возвращает false
```

<a id="sym-970383"></a>

## SFilterSearchBox::OnClickedSearchHistory

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 387 · function

```
FReply SFilterSearchBox::OnClickedSearchHistory()
```

AST · строки 387–400

```
389 Если (SearchHistoryBox->ShouldOpenDueToClick() && !SearchHistory.IsEmpty())
391   Вызывает SearchHistoryBox->SetIsOpen(true)
392   Вызывает SearchHistoryListView->ClearSelection()
394 Иначе
396   Вызывает SearchHistoryBox->SetIsOpen(false)
399 Возвращает FReply::Handled()
```

<a id="sym-970384"></a>

## SFilterSearchBox::SetOnSaveSearchHandler

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 402 · function

```
void SFilterSearchBox::SetOnSaveSearchHandler(FOnSaveSearchClicked InOnSaveSearchHandler)
```

Передаёт управление SearchBox->SetOnSaveSearchHandler с аргументами InOnSaveSearchHandler. Сам вызов записан как отдельная инструкция.

AST · строки 402–405

```
404 Вызывает SearchBox->SetOnSaveSearchHandler(InOnSaveSearchHandler)
```

<a id="sym-970385"></a>

## SFilterSearchBox::GetSearchHistoryVisibility

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 407 · function

```
EVisibility SFilterSearchBox::GetSearchHistoryVisibility() const
```

AST · строки 407–410

```
409 Возвращает bShowSearchHistory.Get() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-970386"></a>

## SFilterSearchBox::GetSelection

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 412 · function

```
FTextSelection SFilterSearchBox::GetSelection() const
```

Возвращает результат SearchBox->GetSelection без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 412–415

```
414 Возвращает SearchBox->GetSelection()
```

<a id="sym-970387"></a>

## SFilterSearchBox::SelectText

Source/Developer/ToolWidgets/Private/Filters/SFilterSearchBox.cpp, строка 417 · function

```
void SFilterSearchBox::SelectText(const FTextLocation & InSelectionStart,const FTextLocation & InCursorLocation)
```

Передаёт управление SearchBox->SelectText с аргументами InSelectionStart, InCursorLocation. Сам вызов записан как отдельная инструкция.

AST · строки 417–420

```
419 Вызывает SearchBox->SelectText(InSelectionStart, InCursorLocation)
```

<a id="sym-970388"></a>

## UE::ToolWidgets::DraggableBoxDetail::FDraggableBoxUIDragOperation::FDraggableBoxUIDragOperation

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 22 · function

```
UE::ToolWidgets::DraggableBoxDetail::FDraggableBoxUIDragOperation::FDraggableBoxUIDragOperation(const TSharedRef<SDraggableBox> InDraggableBox,const SDraggableBox::FDragInfo & InDragInfo)
```

AST · строки 22–27

```
24 Инициализирует — : DraggableBoxWeak(InDraggableBox) , DragInfo(InDragInfo)
26 Пустое тело функции.
```

<a id="sym-970389"></a>

## UE::ToolWidgets::DraggableBoxDetail::FDraggableBoxUIDragOperation::~FDraggableBoxUIDragOperation

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 29 · prototype

```
UE::ToolWidgets::DraggableBoxDetail::FDraggableBoxUIDragOperation::~FDraggableBoxUIDragOperation()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-970390"></a>

## UE::ToolWidgets::DraggableBoxDetail::FDraggableBoxUIDragOperation::OnDragged

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 32 · function

```
void UE::ToolWidgets::DraggableBoxDetail::FDraggableBoxUIDragOperation::OnDragged(const FDragDropEvent & InDragDropEvent)
```

AST · строки 32–38

```
34 Если (TSharedPtr<SDraggableBox> DraggableBox = DraggableBoxWeak.Pin())
36   Вызывает DraggableBox->OnDragUpdate(InDragDropEvent, DragInfo, /* Dropped */ false)
```

<a id="sym-970391"></a>

## UE::ToolWidgets::DraggableBoxDetail::FDraggableBoxUIDragOperation::OnDrop

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 40 · function

```
void UE::ToolWidgets::DraggableBoxDetail::FDraggableBoxUIDragOperation::OnDrop(bool bDropWasHandled,const FPointerEvent & InMouseEvent)
```

AST · строки 40–46

```
42 Если (TSharedPtr<SDraggableBox> DraggableBox = DraggableBoxWeak.Pin())
44   Вызывает DraggableBox->OnDragUpdate(InMouseEvent, DragInfo, /* Dropped */ true)
```

<a id="sym-970392"></a>

## UE::ToolWidgets::SDraggableBox::Construct

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 55 · function

```
void UE::ToolWidgets::SDraggableBox::Construct(const FArguments & InArgs,const TSharedRef<SDraggableBoxOverlay> & InDraggableOverlay)
```

AST · строки 55–78

```
57 Записывает в DraggableOverlayWeak значение InDraggableOverlay
58 Записывает в InnerWidget значение InArgs._Content.Widget
59 Записывает в DraggableAttr значение InArgs._Draggable
60 Записывает в DragOverridesCenterAlignmentAttr значение InArgs._DragOverridesCenterAlignment
61 Записывает в OnUserDraggedToNewPositionDelegate значение InArgs._OnUserDraggedToNewPosition
63 Записывает в ResizeEdges значение InArgs._Resizable
64 Записывает в ResizeHandleThickness значение InArgs._ResizeHandleThickness
65 Записывает в OnUserResizedDelegate значение InArgs._OnUserResized
67 Операция — ChildSlot [ // Wrap content in an SBox so we can impose explicit WidthOverride/HeightOverride during resize. // When no explicit size is set, the overrides return FOptionalSize() (unset) and the SBox is a pass-through. SAssignNew(ContentSizeBox, SBox) .WidthOverride(this, &SDraggableBox::GetWidthOverride) .HeightOverride(this, &SDraggableBox::GetHeightOverride) [ InArgs._Content.Widget ] ]
```

<a id="sym-970393"></a>

## UE::ToolWidgets::SDraggableBox::OnDragUpdate

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 80 · function

```
void UE::ToolWidgets::SDraggableBox::OnDragUpdate(const FPointerEvent & InMouseEvent,const FDragInfo & InDragInfo,bool bInDropped)
```

AST · строки 80–157

```
82 Объявляет — const TSharedPtr<SDraggableBoxOverlay> DraggableOverlay = DraggableOverlayWeak.Pin();
83 Если (!DraggableOverlay.IsValid() || !DraggableAttr.Get())
85   Завершает вызов без значения
88 Объявляет — const FGeometry& MyGeometry = DraggableOverlay->GetTickSpaceGeometry();
89 Объявляет — const FVector2f MouseOffset = (InMouseEvent.GetScreenSpacePosition() - InDragInfo.OriginalMousePosition) * (MyGeometry.GetLocalSize() / MyGeometry.GetAbsoluteSize());
92 Объявляет — FVector2f NewAlignmentOffset = InDragInfo.OriginalAlignmentOffset;
93 Объявляет — EHorizontalAlignment NewHorizontalAlignment = InDragInfo.OriginalHorizontalAlignment;
94 Объявляет — EVerticalAlignment NewVerticalAlignment = InDragInfo.OriginalVerticalAlignment;
97 Объявляет — FVector2f CenterOffset(0.f, 0.f);
98 Если (DragOverridesCenterAlignmentAttr.Get())
100   Записывает в CenterOffset значение GetCenterBoxAlignmentOffset()
103 Выбор ветви — switch (InDragInfo.OriginalHorizontalAlignment)
105   Ветка EHorizontalAlignment::HAlign_Left
106     Обновляет NewAlignmentOffset.X операцией += с MouseOffset.X
107     Выходит из ближайшего цикла или switch — break;
109   Ветка EHorizontalAlignment::HAlign_Right
110     Обновляет NewAlignmentOffset.X операцией -= с MouseOffset.X
111     Выходит из ближайшего цикла или switch — break;
113   Ветка EHorizontalAlignment::HAlign_Center
114     Если (DragOverridesCenterAlignmentAttr.Get())
116       Записывает в NewAlignmentOffset.X значение CenterOffset.X + MouseOffset.X
117       Записывает в NewHorizontalAlignment значение HAlign_Left
119     Выходит из ближайшего цикла или switch — break;
121   Ветка default
123     Выходит из ближайшего цикла или switch — break;
126 Выбор ветви — switch (InDragInfo.OriginalVerticalAlignment)
128   Ветка EVerticalAlignment::VAlign_Top
129     Обновляет NewAlignmentOffset.Y операцией += с MouseOffset.Y
130     Выходит из ближайшего цикла или switch — break;
132   Ветка EVerticalAlignment::VAlign_Bottom
133     Обновляет NewAlignmentOffset.Y операцией -= с MouseOffset.Y
134     Выходит из ближайшего цикла или switch — break;
136   Ветка EVerticalAlignment::VAlign_Center
137     Если (DragOverridesCenterAlignmentAttr.Get())
139       Записывает в NewAlignmentOffset.Y значение CenterOffset.Y + MouseOffset.Y
140       Записывает в NewVerticalAlignment значение VAlign_Top
142     Выходит из ближайшего цикла или switch — break;
144   Ветка default
146     Выходит из ближайшего цикла или switch — break;
149 Вызывает DraggableOverlay->SetBoxHorizontalAlignment(NewHorizontalAlignment)
150 Вызывает DraggableOverlay->SetBoxVerticalAlignment(NewVerticalAlignment)
151 Вызывает DraggableOverlay->SetBoxAlignmentOffset(NewAlignmentOffset)
153 Если (bInDropped)
155   Вызывает OnUserDraggedToNewPositionDelegate.ExecuteIfBound()
```

<a id="sym-970394"></a>

## UE::ToolWidgets::SDraggableBox::GetWidthOverride

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 159 · function

```
FOptionalSize UE::ToolWidgets::SDraggableBox::GetWidthOverride() const
```

AST · строки 159–170

```
161 Если (const TSharedPtr<SDraggableBoxOverlay> Overlay = DraggableOverlayWeak.Pin())
163   Объявляет — TOptional<float> Width = Overlay->GetWidthOverride();
164   Если (Width.IsSet())
166     Возвращает FOptionalSize(Width.GetValue())
169 Возвращает FOptionalSize()
```

<a id="sym-970395"></a>

## UE::ToolWidgets::SDraggableBox::GetHeightOverride

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 172 · function

```
FOptionalSize UE::ToolWidgets::SDraggableBox::GetHeightOverride() const
```

AST · строки 172–183

```
174 Если (const TSharedPtr<SDraggableBoxOverlay> Overlay = DraggableOverlayWeak.Pin())
176   Объявляет — TOptional<float> Height = Overlay->GetHeightOverride();
177   Если (Height.IsSet())
179     Возвращает FOptionalSize(Height.GetValue())
182 Возвращает FOptionalSize()
```

<a id="sym-970396"></a>

## UE::ToolWidgets::SDraggableBox::GetEdgeAtLocalPosition

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 185 · function

```
EResizeEdges UE::ToolWidgets::SDraggableBox::GetEdgeAtLocalPosition(FVector2f LocalPos,FVector2f WidgetSize) const
```

AST · строки 185–210

```
187 Если (ResizeEdges == EResizeEdges::None)
189   Возвращает EResizeEdges::None
192 Объявляет — EResizeEdges HitEdge = EResizeEdges::None;
193 Если (EnumHasAnyFlags(ResizeEdges, EResizeEdges::Left) && LocalPos.X <= ResizeHandleThickness)
195   Обновляет HitEdge операцией |= с EResizeEdges::Left
197 Если (EnumHasAnyFlags(ResizeEdges, EResizeEdges::Right) && LocalPos.X >= WidgetSize.X - ResizeHandleThickness)
199   Обновляет HitEdge операцией |= с EResizeEdges::Right
201 Если (EnumHasAnyFlags(ResizeEdges, EResizeEdges::Top) && LocalPos.Y <= ResizeHandleThickness)
203   Обновляет HitEdge операцией |= с EResizeEdges::Top
205 Если (EnumHasAnyFlags(ResizeEdges, EResizeEdges::Bottom) && LocalPos.Y >= WidgetSize.Y - ResizeHandleThickness)
207   Обновляет HitEdge операцией |= с EResizeEdges::Bottom
209 Возвращает HitEdge
```

<a id="sym-970397"></a>

## UE::ToolWidgets::SDraggableBox::GetCursorForEdge

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 212 · function

```
FCursorReply UE::ToolWidgets::SDraggableBox::GetCursorForEdge(EResizeEdges Edge) const
```

AST · строки 212–233

```
214 Объявляет — const bool bH = EnumHasAnyFlags(Edge, EResizeEdges::Left | EResizeEdges::Right);
215 Объявляет — const bool bV = EnumHasAnyFlags(Edge, EResizeEdges::Top | EResizeEdges::Bottom);
217 Если (bH && bV)
220   Объявляет — const bool bSE = (EnumHasAnyFlags(Edge, EResizeEdges::Top) && EnumHasAnyFlags(Edge, EResizeEdges::Left)) || (EnumHasAnyFlags(Edge, EResizeEdges::Bottom) && EnumHasAnyFlags(Edge, EResizeEdges::Right));
222   Возвращает FCursorReply::Cursor(bSE ? EMouseCursor::ResizeSouthEast : EMouseCursor::ResizeSouthWest)
224 Если (bH)
226   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
228 Если (bV)
230   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeUpDown)
232 Возвращает FCursorReply::Unhandled()
```

<a id="sym-970398"></a>

## UE::ToolWidgets::SDraggableBox::OnMouseButtonDown

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 235 · function

```
FReply UE::ToolWidgets::SDraggableBox::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 235–266

```
237 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && ResizeEdges != EResizeEdges::None)
239   Объявляет — const FVector2f LocalPos = InGeometry.AbsoluteToLocal(InMouseEvent.GetScreenSpacePosition());
240   Объявляет — const EResizeEdges Edge = GetEdgeAtLocalPosition(LocalPos, InGeometry.GetLocalSize());
241   Если (Edge != EResizeEdges::None)
243     Записывает в ActiveResizeEdge значение Edge
244     Записывает в ResizeStartMousePos значение InMouseEvent.GetScreenSpacePosition()
246     Если (const TSharedPtr<SDraggableBoxOverlay> Overlay = DraggableOverlayWeak.Pin())
249       Объявляет — const FVector2f CurrentGeomSize = FVector2f(GetTickSpaceGeometry().GetLocalSize());
250       Записывает в ResizeStartBoxSize.X значение Overlay->GetWidthOverride().Get(CurrentGeomSize.X)
251       Записывает в ResizeStartBoxSize.Y значение Overlay->GetHeightOverride().Get(CurrentGeomSize.Y)
252       Записывает в ResizeStartAlignmentOffset значение Overlay->GetBoxAlignmentOffset()
255     Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
259 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
262   Возвращает FReply::Handled().DetectDrag(SharedThis(this), EKeys::LeftMouseButton)
265 Возвращает FReply::Unhandled()
```

<a id="sym-970399"></a>

## UE::ToolWidgets::SDraggableBox::OnMouseButtonUp

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 268 · function

```
FReply UE::ToolWidgets::SDraggableBox::OnMouseButtonUp(const FGeometry &,const FPointerEvent & MouseEvent)
```

AST · строки 268–278

```
270 Если (HasMouseCapture() && ActiveResizeEdge != EResizeEdges::None && MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
273   Записывает в ActiveResizeEdge значение EResizeEdges::None
274   Вызывает OnUserResizedDelegate.ExecuteIfBound()
275   Возвращает FReply::Handled().ReleaseMouseCapture()
277 Возвращает FReply::Unhandled()
```

<a id="sym-970400"></a>

## UE::ToolWidgets::SDraggableBox::OnMouseMove

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 280 · function

```
FReply UE::ToolWidgets::SDraggableBox::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 280–375

```
282 Объявляет — const FVector2f LocalPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
284 Если (HasMouseCapture() && ActiveResizeEdge != EResizeEdges::None)
286   Если (const TSharedPtr<SDraggableBoxOverlay> Overlay = DraggableOverlayWeak.Pin())
289     Объявляет — const FGeometry& OverlayGeometry = Overlay->GetTickSpaceGeometry();
290     Объявляет — const FVector2f LocalScale = OverlayGeometry.GetLocalSize() / OverlayGeometry.GetAbsoluteSize();
291     Если (!LocalScale.ContainsNaN())
293       Объявляет — const FVector2f MouseDelta = (MouseEvent.GetScreenSpacePosition() - ResizeStartMousePos) * LocalScale;
295       Объявляет — FVector2f NewSize = ResizeStartBoxSize;
296       Объявляет — FVector2f NewOffset = ResizeStartAlignmentOffset;
299       Если (EnumHasAnyFlags(ActiveResizeEdge, EResizeEdges::Right))
302         Вызывает Overlay->SetWidthOverride(ResizeStartBoxSize.X + MouseDelta.X)
303         Записывает в NewSize.X значение Overlay->GetWidthOverride().GetValue()
307         Если (Overlay->GetBoxHorizontalAlignment() == HAlign_Right)
309           Объявляет — const float ActualDelta = NewSize.X - ResizeStartBoxSize.X;
310           Записывает в NewOffset.X значение ResizeStartAlignmentOffset.X - ActualDelta
314       Если (EnumHasAnyFlags(ActiveResizeEdge, EResizeEdges::Left))
318         Вызывает Overlay->SetWidthOverride(ResizeStartBoxSize.X - MouseDelta.X)
319         Записывает в NewSize.X значение Overlay->GetWidthOverride().GetValue()
323         Если (Overlay->GetBoxHorizontalAlignment() == HAlign_Left)
325           Объявляет — const float ActualDelta = NewSize.X - ResizeStartBoxSize.X;
326           Записывает в NewOffset.X значение ResizeStartAlignmentOffset.X - ActualDelta
332       Если (EnumHasAnyFlags(ActiveResizeEdge, EResizeEdges::Bottom))
335         Вызывает Overlay->SetHeightOverride(ResizeStartBoxSize.Y + MouseDelta.Y)
336         Записывает в NewSize.Y значение Overlay->GetHeightOverride().GetValue()
340         Если (Overlay->GetBoxVerticalAlignment() == VAlign_Bottom)
342           Объявляет — const float ActualDelta = NewSize.Y - ResizeStartBoxSize.Y;
343           Записывает в NewOffset.Y значение ResizeStartAlignmentOffset.Y - ActualDelta
347       Если (EnumHasAnyFlags(ActiveResizeEdge, EResizeEdges::Top))
351         Вызывает Overlay->SetHeightOverride(ResizeStartBoxSize.Y - MouseDelta.Y)
352         Записывает в NewSize.Y значение Overlay->GetHeightOverride().GetValue()
356         Если (Overlay->GetBoxVerticalAlignment() == VAlign_Top)
358           Объявляет — const float ActualDelta = NewSize.Y - ResizeStartBoxSize.Y;
359           Записывает в NewOffset.Y значение ResizeStartAlignmentOffset.Y - ActualDelta
366       Вызывает Overlay->SetBoxAlignmentOffset(NewOffset, /* bInRecomputeAnchorPoints = */ false)
369   Возвращает FReply::Handled()
373 Записывает в HoveredResizeEdge значение GetEdgeAtLocalPosition(LocalPos, MyGeometry.GetLocalSize())
374 Возвращает FReply::Unhandled()
```

<a id="sym-970401"></a>

## UE::ToolWidgets::SDraggableBox::OnMouseLeave

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 377 · function

```
void UE::ToolWidgets::SDraggableBox::OnMouseLeave(const FPointerEvent &)
```

AST · строки 377–384

```
380 Если (ActiveResizeEdge == EResizeEdges::None)
382   Записывает в HoveredResizeEdge значение EResizeEdges::None
```

<a id="sym-970402"></a>

## UE::ToolWidgets::SDraggableBox::OnCursorQuery

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 386 · function

```
FCursorReply UE::ToolWidgets::SDraggableBox::OnCursorQuery(const FGeometry &,const FPointerEvent &) const
```

AST · строки 386–391

```
389 Объявляет — const EResizeEdges EdgeForCursor = (ActiveResizeEdge != EResizeEdges::None) ? ActiveResizeEdge : HoveredResizeEdge;
390 Возвращает GetCursorForEdge(EdgeForCursor)
```

<a id="sym-970403"></a>

## UE::ToolWidgets::SDraggableBox::OnDragDetected

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 393 · function

```
FReply UE::ToolWidgets::SDraggableBox::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 393–412

```
395 Объявляет — const TSharedPtr<SDraggableBoxOverlay> DraggableOverlay = DraggableOverlayWeak.Pin();
396 Если (DraggableOverlay && DraggableAttr.Get())
398   Объявляет — const FDragInfo DragInfo { DraggableOverlay->GetBoxHorizontalAlignment(), DraggableOverlay->GetBoxVerticalAlignment(), DraggableOverlay->GetBoxAlignmentOffset(), InMouseEvent.GetScreenSpacePosition() };
405   Объявляет — using namespace DraggableBoxDetail;
406   Объявляет — const TSharedRef<FDraggableBoxUIDragOperation> DragDropOperation = MakeShared<FDraggableBoxUIDragOperation>( SharedThis(this), DragInfo );
409   Возвращает FReply::Handled().BeginDragDrop(DragDropOperation)
411 Возвращает FReply::Unhandled()
```

<a id="sym-970404"></a>

## UE::ToolWidgets::SDraggableBox::GetCenterBoxAlignmentOffset

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.cpp, строка 414 · function

```
FVector2f UE::ToolWidgets::SDraggableBox::GetCenterBoxAlignmentOffset() const
```

AST · строки 414–437

```
416 Объявляет — const TSharedPtr<SDraggableBoxOverlay> DraggableOverlay = DraggableOverlayWeak.Pin();
417 Если (!DraggableOverlay.IsValid() || !DraggableAttr.Get())
419   Возвращает FVector2f::ZeroVector
422 Объявляет — const FGeometry& MyGeometry = DraggableOverlay->GetTickSpaceGeometry();
423 Объявляет — const FVector2f MyGeometryScale = MyGeometry.GetLocalSize() / MyGeometry.GetAbsoluteSize();
425 Объявляет — const FVector2f BoxSize = GetTickSpaceGeometry().GetAbsoluteSize();
426 Объявляет — const FVector2f AvailableSpace = (MyGeometry.GetAbsoluteSize() - BoxSize);
427 Объявляет — const FVector2f MidPoint = AvailableSpace * 0.5f * MyGeometryScale;
428 Если (!ensure(!MidPoint.ContainsNaN()))
430   Возвращает FVector2f::ZeroVector
433 Объявляет — FVector2f CenterOffset;
434 Записывает в CenterOffset.X значение FMath::Max(MidPoint.X, 0.f)
435 Записывает в CenterOffset.Y значение FMath::Max(MidPoint.Y, 0.f)
436 Возвращает CenterOffset
```

<a id="sym-970405"></a>

## UE::ToolWidgets::SDraggableBox::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 27 · function

```
UE::ToolWidgets::SDraggableBox::SLATE_BEGIN_ARGS(SDraggableBox)
```

AST · строки 27–32

```
28 Инициализирует — : _Draggable(true) , _DragOverridesCenterAlignment(false) , _Resizable(EResizeEdges::None) , _ResizeHandleThickness(5.f)
32 Пустое тело функции.
```

<a id="sym-970406"></a>

## UE::ToolWidgets::SDraggableBox::SLATE_DEFAULT_SLOT

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 33 · prototype

```
UE::ToolWidgets::SDraggableBox::SLATE_DEFAULT_SLOT(FArguments,Content)
```

[Одноимённые определения макроса](macros.md#macro-1808)

<a id="sym-970407"></a>

## UE::ToolWidgets::SDraggableBox::OnDragUpdate

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 65 · prototype

```
void UE::ToolWidgets::SDraggableBox::OnDragUpdate(const FPointerEvent & InMouseEvent,const FDragInfo & InDragInfo,bool bInDropped)
```

[Разбор связанной реализации](symbols-0971.md#sym-970393)

<a id="sym-970408"></a>

## UE::ToolWidgets::SDraggableBox::OnMouseButtonDown

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 68 · prototype

```
FReply UE::ToolWidgets::SDraggableBox::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970398)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-970409"></a>

## UE::ToolWidgets::SDraggableBox::OnMouseButtonUp

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 69 · prototype

```
FReply UE::ToolWidgets::SDraggableBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970399)

<a id="sym-970410"></a>

## UE::ToolWidgets::SDraggableBox::OnMouseMove

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 70 · prototype

```
FReply UE::ToolWidgets::SDraggableBox::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970400)

<a id="sym-970411"></a>

## UE::ToolWidgets::SDraggableBox::OnMouseLeave

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 71 · prototype

```
void UE::ToolWidgets::SDraggableBox::OnMouseLeave(const FPointerEvent & MouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970401)

<a id="sym-970412"></a>

## UE::ToolWidgets::SDraggableBox::OnCursorQuery

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 72 · prototype

```
FCursorReply UE::ToolWidgets::SDraggableBox::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970402)

<a id="sym-970413"></a>

## UE::ToolWidgets::SDraggableBox::OnDragDetected

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 73 · prototype

```
FReply UE::ToolWidgets::SDraggableBox::OnDragDetected(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970403)

<a id="sym-970414"></a>

## UE::ToolWidgets::SDraggableBox::GetCenterBoxAlignmentOffset

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 92 · prototype

```
FVector2f UE::ToolWidgets::SDraggableBox::GetCenterBoxAlignmentOffset() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970404)

<a id="sym-970415"></a>

## UE::ToolWidgets::SDraggableBox::GetEdgeAtLocalPosition

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 116 · prototype

```
EResizeEdges UE::ToolWidgets::SDraggableBox::GetEdgeAtLocalPosition(FVector2f LocalPos,FVector2f WidgetSize) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970396)

Комментарий исходника

```
Returns which configured edge(s) the given local position falls within.
```

<a id="sym-970416"></a>

## UE::ToolWidgets::SDraggableBox::GetCursorForEdge

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 118 · prototype

```
FCursorReply UE::ToolWidgets::SDraggableBox::GetCursorForEdge(EResizeEdges Edge) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970397)

Комментарий исходника

```
Returns the appropriate resize cursor reply for the given edge flags.
```

<a id="sym-970417"></a>

## UE::ToolWidgets::SDraggableBox::GetWidthOverride

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 121 · prototype

```
FOptionalSize UE::ToolWidgets::SDraggableBox::GetWidthOverride() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970394)

Комментарий исходника

```
Bound to ContentSizeBox.WidthOverride - reads ExplicitBoxSize from the overlay.
```

<a id="sym-970418"></a>

## UE::ToolWidgets::SDraggableBox::GetHeightOverride

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBox.h, строка 123 · prototype

```
FOptionalSize UE::ToolWidgets::SDraggableBox::GetHeightOverride() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970395)

Комментарий исходника

```
Bound to ContentSizeBox.HeightOverride - reads ExplicitBoxSize from the overlay.
```

<a id="sym-970419"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::Construct

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 18 · function

```
void UE::ToolWidgets::SDraggableBoxOverlay::Construct(const FArguments & InArgs)
```

AST · строки 18–50

```
20 Записывает в HorizontalAlignment значение InArgs._HAlign
21 Записывает в VerticalAlignment значение InArgs._VAlign
22 Записывает в MinimumBoxWidth значение InArgs._MinimumBoxWidth
23 Записывает в MinimumBoxHeight значение InArgs._MinimumBoxHeight
24 Записывает в MaximumBoxWidth значение InArgs._MaximumBoxWidth
25 Записывает в MaximumBoxHeight значение InArgs._MaximumBoxHeight
27 Операция — ChildSlot [ SAssignNew(Container, SBox) .HAlign(HorizontalAlignment) .VAlign(VerticalAlignment) [ SAssignNew(DraggableBox, SDraggableBox, SharedThis(this)) .Draggable(InArgs._Draggable) .DragOverridesCenterAlignment(InArgs._DragOverridesCenterAlignment) .OnUserDraggedToNewPosition(InArgs._OnUserDraggedToNewPosition) .Resizable(InArgs._Resizable) .ResizeHandleThickness(InArgs._ResizeHandleThickness) .OnUserResized(InArgs._OnUserResized) .Clipping(EWidgetClipping::ClipToBounds) [ InArgs._Content.Widget ] ] ]
47 Вызывает SetBoxAlignmentOffset(InArgs._InitialAlignmentOffset, false)
48 Вызывает SetWidthOverride(InArgs._WidthOverride)
49 Вызывает SetHeightOverride(InArgs._HeightOverride)
```

<a id="sym-970420"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetBoxAlignmentOffset

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 52 · function

```
FVector2f UE::ToolWidgets::SDraggableBoxOverlay::GetBoxAlignmentOffset() const
```

AST · строки 52–82

```
54 Объявляет — FVector2f AlignmentOffset = FVector2f::ZeroVector;
56 Если (Container.IsValid())
58   Выбор ветви — switch (HorizontalAlignment)
60     Ветка EHorizontalAlignment::HAlign_Left
61       Записывает в AlignmentOffset.X значение Padding.Left
62       Выходит из ближайшего цикла или switch — break;
63     Ветка EHorizontalAlignment::HAlign_Right
64       Записывает в AlignmentOffset.X значение Padding.Right
65       Выходит из ближайшего цикла или switch — break;
66     Ветка default
66       Выходит из ближайшего цикла или switch — break;
69   Выбор ветви — switch (VerticalAlignment)
71     Ветка EVerticalAlignment::VAlign_Top
72       Записывает в AlignmentOffset.Y значение Padding.Top
73       Выходит из ближайшего цикла или switch — break;
74     Ветка EVerticalAlignment::VAlign_Bottom
75       Записывает в AlignmentOffset.Y значение Padding.Bottom
76       Выходит из ближайшего цикла или switch — break;
77     Ветка default
77       Выходит из ближайшего цикла или switch — break;
81 Возвращает AlignmentOffset
```

<a id="sym-970421"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SetBoxAlignmentOffset

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 84 · function

```
void UE::ToolWidgets::SDraggableBoxOverlay::SetBoxAlignmentOffset(const FVector2f & InOffset,bool bInRecomputeAnchorPoints)
```

AST · строки 84–148

```
86 Если (!Container.IsValid() || !DraggableBox.IsValid())
88   Завершает вызов без значения
91 Объявляет — FVector2f ConstrainedOffset = { FMath::Max(InOffset.X, DraggableBoxDetail::DraggableBorderArea), FMath::Max(InOffset.Y, DraggableBoxDetail::DraggableBorderArea) };
95 Если (bInRecomputeAnchorPoints)
97   Записывает в ConstrainedOffset значение RecomputeAnchorPoints(ConstrainedOffset)
100 Выбор ветви — switch (HorizontalAlignment)
102   Ветка EHorizontalAlignment::HAlign_Left
103     Записывает в Padding.Left значение ConstrainedOffset.X
104     Записывает в Padding.Right значение 0.f
105     Выходит из ближайшего цикла или switch — break;
107   Ветка EHorizontalAlignment::HAlign_Right
108     Записывает в Padding.Left значение 0.f
109     Записывает в Padding.Right значение ConstrainedOffset.X
110     Выходит из ближайшего цикла или switch — break;
112   Ветка EHorizontalAlignment::HAlign_Center
113   Ветка EHorizontalAlignment::HAlign_Fill
115     Записывает в Padding.Left значение 0.f
116     Записывает в Padding.Right значение 0.f
117     Выходит из ближайшего цикла или switch — break;
119   Ветка default
119     Выходит из ближайшего цикла или switch — break;
122 Выбор ветви — switch (VerticalAlignment)
124   Ветка EVerticalAlignment::VAlign_Top
125     Записывает в Padding.Top значение ConstrainedOffset.Y
126     Записывает в Padding.Bottom значение 0.f
127     Выходит из ближайшего цикла или switch — break;
129   Ветка EVerticalAlignment::VAlign_Bottom
130     Записывает в Padding.Top значение 0.f
131     Записывает в Padding.Bottom значение ConstrainedOffset.Y
132     Выходит из ближайшего цикла или switch — break;
134   Ветка EVerticalAlignment::VAlign_Center
135   Ветка EVerticalAlignment::VAlign_Fill
137     Записывает в Padding.Top значение 0.f
138     Записывает в Padding.Bottom значение 0.f
139     Выходит из ближайшего цикла или switch — break;
141   Ветка default
141     Выходит из ближайшего цикла или switch — break;
144 Если (Container.IsValid())
146   Вызывает Container->SetPadding(Padding)
```

<a id="sym-970422"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetBoxHorizontalAlignment

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 150 · function

```
EHorizontalAlignment UE::ToolWidgets::SDraggableBoxOverlay::GetBoxHorizontalAlignment() const
```

AST · строки 150–153

```
152 Возвращает HorizontalAlignment
```

<a id="sym-970423"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SetBoxHorizontalAlignment

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 155 · function

```
void UE::ToolWidgets::SDraggableBoxOverlay::SetBoxHorizontalAlignment(EHorizontalAlignment InAlignment)
```

AST · строки 155–163

```
157 Записывает в HorizontalAlignment значение InAlignment
159 Если (Container.IsValid())
161   Вызывает Container->SetHAlign(InAlignment)
```

<a id="sym-970424"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetBoxVerticalAlignment

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 165 · function

```
EVerticalAlignment UE::ToolWidgets::SDraggableBoxOverlay::GetBoxVerticalAlignment() const
```

AST · строки 165–168

```
167 Возвращает VerticalAlignment
```

<a id="sym-970425"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SetBoxVerticalAlignment

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 170 · function

```
void UE::ToolWidgets::SDraggableBoxOverlay::SetBoxVerticalAlignment(EVerticalAlignment InAlignment)
```

AST · строки 170–178

```
172 Записывает в VerticalAlignment значение InAlignment
174 Если (Container.IsValid())
176   Вызывает Container->SetVAlign(InAlignment)
```

<a id="sym-970426"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetPadding

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 180 · function

```
FMargin UE::ToolWidgets::SDraggableBoxOverlay::GetPadding() const
```

AST · строки 180–183

```
182 Возвращает Padding
```

<a id="sym-970427"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::RecomputeAnchorPoints

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 185 · function

```
FVector2f UE::ToolWidgets::SDraggableBoxOverlay::RecomputeAnchorPoints(const FVector2f & InOffset)
```

AST · строки 185–241

```
187 Объявляет — const FGeometry& MyGeometry = GetTickSpaceGeometry();
189 Объявляет — const FVector2f AvailableSpace = (MyGeometry.GetAbsoluteSize() - DraggableBox->GetTickSpaceGeometry().GetAbsoluteSize()) * (MyGeometry.GetLocalSize() / MyGeometry.GetAbsoluteSize());
191 Объявляет — const FVector2f MidPoint = AvailableSpace * 0.5f;
192 Если (!ensure(!MidPoint.ContainsNaN()))
194   Возвращает InOffset
197 Объявляет — FVector2f ConstrainedOffset = InOffset;
198 Записывает в ConstrainedOffset.X значение FMath::Min(ConstrainedOffset.X, AvailableSpace.X)
199 Записывает в ConstrainedOffset.Y значение FMath::Min(ConstrainedOffset.Y, AvailableSpace.Y)
200 Если (ConstrainedOffset.X > MidPoint.X)
202   Записывает в ConstrainedOffset.X значение FMath::Max(AvailableSpace.X - ConstrainedOffset.X, DraggableBoxDetail::DraggableBorderArea)
204   Выбор ветви — switch (HorizontalAlignment)
206     Ветка EHorizontalAlignment::HAlign_Left
207       Вызывает SetBoxHorizontalAlignment(EHorizontalAlignment::HAlign_Right)
208       Выходит из ближайшего цикла или switch — break;
210     Ветка EHorizontalAlignment::HAlign_Right
211       Вызывает SetBoxHorizontalAlignment(EHorizontalAlignment::HAlign_Left)
212       Выходит из ближайшего цикла или switch — break;
214     Ветка default
216       Выходит из ближайшего цикла или switch — break;
220 Если (ConstrainedOffset.Y > MidPoint.Y)
222   Записывает в ConstrainedOffset.Y значение FMath::Max(AvailableSpace.Y - ConstrainedOffset.Y, DraggableBoxDetail::DraggableBorderArea)
224   Выбор ветви — switch (VerticalAlignment)
226     Ветка EVerticalAlignment::VAlign_Top
227       Вызывает SetBoxVerticalAlignment(EVerticalAlignment::VAlign_Bottom)
228       Выходит из ближайшего цикла или switch — break;
230     Ветка EVerticalAlignment::VAlign_Bottom
231       Вызывает SetBoxVerticalAlignment(EVerticalAlignment::VAlign_Top)
232       Выходит из ближайшего цикла или switch — break;
234     Ветка default
236       Выходит из ближайшего цикла или switch — break;
240 Возвращает ConstrainedOffset
```

<a id="sym-970428"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetDragBoxPosition

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 243 · function

```
FToolWidget_DragBoxPosition UE::ToolWidgets::SDraggableBoxOverlay::GetDragBoxPosition() const
```

AST · строки 243–246

```
245 Возвращает FToolWidget_DragBoxPosition{ GetBoxAlignmentOffset(), HorizontalAlignment, VerticalAlignment }
```

<a id="sym-970429"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SetDragBoxPosition

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 248 · function

```
void UE::ToolWidgets::SDraggableBoxOverlay::SetDragBoxPosition(const FToolWidget_DragBoxPosition & InWidgetPosition)
```

AST · строки 248–257

```
250 Вызывает SetBoxHorizontalAlignment(InWidgetPosition.HAlign)
251 Вызывает SetBoxVerticalAlignment(InWidgetPosition.VAlign)
255 Объявляет — constexpr bool bRecomputeAnchors = false;
256 Вызывает SetBoxAlignmentOffset(InWidgetPosition.RelativeOffset, bRecomputeAnchors)
```

<a id="sym-970430"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::RestoreFromDragBoxPosition

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 259 · function

```
void UE::ToolWidgets::SDraggableBoxOverlay::RestoreFromDragBoxPosition(const FToolWidget_DragBoxPosition & InWidgetPosition)
```

Передаёт управление SetDragBoxPosition с аргументами InWidgetPosition. Сам вызов записан как отдельная инструкция.

AST · строки 259–262

```
261 Вызывает SetDragBoxPosition(InWidgetPosition)
```

<a id="sym-970431"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetWidthOverride

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 264 · function

```
TOptional<float> UE::ToolWidgets::SDraggableBoxOverlay::GetWidthOverride() const
```

AST · строки 264–267

```
266 Возвращает WidthOverride
```

<a id="sym-970432"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SetWidthOverride

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 269 · function

```
void UE::ToolWidgets::SDraggableBoxOverlay::SetWidthOverride(const TOptional<float> & NewWidth)
```

AST · строки 269–285

```
271 Записывает в WidthOverride значение NewWidth
272 Если (WidthOverride.IsSet())
274   Объявляет — TOptional<float> MinBoxWidth = MinimumBoxWidth.Get();
275   Если (MinBoxWidth.IsSet())
277     Записывает в WidthOverride значение FMath::Max(WidthOverride.GetValue(), MinBoxWidth.GetValue())
279   Объявляет — TOptional<float> MaxBoxWidth = MaximumBoxWidth.Get();
280   Если (MaxBoxWidth.IsSet())
282     Записывает в WidthOverride значение FMath::Min(WidthOverride.GetValue(), MaxBoxWidth.GetValue())
```

<a id="sym-970433"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetHeightOverride

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 287 · function

```
TOptional<float> UE::ToolWidgets::SDraggableBoxOverlay::GetHeightOverride() const
```

AST · строки 287–290

```
289 Возвращает HeightOverride
```

<a id="sym-970434"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::SetHeightOverride

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 292 · function

```
void UE::ToolWidgets::SDraggableBoxOverlay::SetHeightOverride(const TOptional<float> & NewHeight)
```

AST · строки 292–308

```
294 Записывает в HeightOverride значение NewHeight
295 Если (HeightOverride.IsSet())
297   Объявляет — TOptional<float> MinBoxHeight = MinimumBoxHeight.Get();
298   Если (MinBoxHeight.IsSet())
300     Записывает в HeightOverride значение FMath::Max(HeightOverride.GetValue(), MinBoxHeight.GetValue())
302   Объявляет — TOptional<float> MaxBoxHeight = MaximumBoxHeight.Get();
303   Если (MaxBoxHeight.IsSet())
305     Записывает в HeightOverride значение FMath::Min(HeightOverride.GetValue(), MaxBoxHeight.GetValue())
```

<a id="sym-970435"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetMinimumBoxWidth

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 310 · function

```
TOptional<float> UE::ToolWidgets::SDraggableBoxOverlay::GetMinimumBoxWidth() const
```

Возвращает результат MinimumBoxWidth.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 310–313

```
312 Возвращает MinimumBoxWidth.Get()
```

<a id="sym-970436"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetMaximumBoxWidth

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 315 · function

```
TOptional<float> UE::ToolWidgets::SDraggableBoxOverlay::GetMaximumBoxWidth() const
```

Возвращает результат MaximumBoxWidth.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 315–318

```
317 Возвращает MaximumBoxWidth.Get()
```

<a id="sym-970437"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetMinimumBoxHeight

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 320 · function

```
TOptional<float> UE::ToolWidgets::SDraggableBoxOverlay::GetMinimumBoxHeight() const
```

Возвращает результат MinimumBoxHeight.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 320–323

```
322 Возвращает MinimumBoxHeight.Get()
```

<a id="sym-970438"></a>

## UE::ToolWidgets::SDraggableBoxOverlay::GetMaximumBoxHeight

Source/Developer/ToolWidgets/Private/Overlay/SDraggableBoxOverlay.cpp, строка 325 · function

```
TOptional<float> UE::ToolWidgets::SDraggableBoxOverlay::GetMaximumBoxHeight() const
```

Возвращает результат MaximumBoxHeight.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 325–328

```
327 Возвращает MaximumBoxHeight.Get()
```

<a id="sym-970439"></a>

## UE::ToolWidgets::Private::ActionButtonTypeToStyleName

Source/Developer/ToolWidgets/Private/SActionButton.cpp, строка 14 · function

```
FName UE::ToolWidgets::Private::ActionButtonTypeToStyleName(const EActionButtonType ActionButtonType)
```

AST · строки 14–31

```
16 Объявляет — static TMap<EActionButtonType, const FName> Lookup = { { EActionButtonType::Default, TEXT("ActionButton") }, { EActionButtonType::Simple, TEXT("SimpleComboButton") }, { EActionButtonType::Primary, TEXT("PrimaryButton") }, { EActionButtonType::Positive, TEXT("PositiveActionButton") }, { EActionButtonType::Warning, TEXT("NegativeActionButton.Warning") }, { EActionButtonType::Error, TEXT("NegativeActionButton.Error") }, };
25 Если (const FName* FoundName = Lookup.Find(ActionButtonType))
27   Возвращает *FoundName
30 Возвращает NAME_None
```

<a id="sym-970440"></a>

## SActionButton::Construct

Source/Developer/ToolWidgets/Private/SActionButton.cpp, строка 34 · function

```
void SActionButton::Construct(const FArguments & InArgs)
```

AST · строки 34–157

```
37 Записывает в ActionButtonType значение InArgs._ActionButtonType.Get(EActionButtonType::Default)
40 Если (!InArgs._ActionButtonStyle)
42   Объявляет — const FName StyleName = UE::ToolWidgets::Private::ActionButtonTypeToStyleName(ActionButtonType.Get());
43   Вызывает check(StyleName != NAME_None)
45   Записывает в ActionButtonStyle значение &UE::ToolWidgets::FToolWidgetsStyle::Get().GetWidgetStyle<FActionButtonStyle>(StyleName)
47 Иначе
49   Записывает в ActionButtonStyle значение InArgs._ActionButtonStyle
52   Если (!InArgs._ActionButtonType.IsSet())
54     Записывает в ActionButtonType значение ActionButtonStyle->GetActionButtonType()
58 Записывает в ButtonStyle значение InArgs._ButtonStyle ? InArgs._ButtonStyle : &ActionButtonStyle->ButtonStyle
59 Записывает в IconButtonStyle значение InArgs._IconButtonStyle ? InArgs._IconButtonStyle : &ActionButtonStyle->GetIconButtonStyle()
60 Записывает в ComboButtonStyle значение InArgs._ComboButtonStyle ? InArgs._ComboButtonStyle : &ActionButtonStyle->ComboButtonStyle
61 Записывает в TextBlockStyle значение InArgs._TextBlockStyle ? InArgs._TextBlockStyle : &ActionButtonStyle->TextBlockStyle
63 Объявляет — const EHorizontalAlignment HorizontalContentAlignment = InArgs._HorizontalContentAlignment.IsSet() ? InArgs._HorizontalContentAlignment.Get(EHorizontalAlignment::HAlign_Center) : static_cast<EHorizontalAlignment>(ActionButtonStyle->HorizontalContentAlignment);
68 Объявляет — const bool bHasDownArrow = InArgs._HasDownArrow.IsSet() ? InArgs._HasDownArrow.Get(false) : ActionButtonStyle->bHasDownArrow;
71 Объявляет — const TAttribute<const FSlateBrush*> Icon = InArgs._Icon.IsSet() ? InArgs._Icon : ActionButtonStyle->IconBrush.IsSet() ? &ActionButtonStyle->IconBrush.GetValue() : TAttribute<const FSlateBrush*>();
78 Объявляет — const bool bCanEverHaveIcon = Icon.IsBound() || Icon.Get(nullptr) != nullptr;
80 Объявляет — const FButtonStyle* SelectedButtonStyle = bCanEverHaveIcon ? IconButtonStyle : ButtonStyle;
83 Объявляет — const TAttribute<FSlateColor> IconColorAndOpacity = InArgs._IconColorAndOpacity.IsSet() ? InArgs._IconColorAndOpacity.Get() : ActionButtonStyle->IconColorAndOpacity.IsSet() ? TAttribute<FSlateColor>(ActionButtonStyle->IconColorAndOpacity.GetValue()) : TAttribute<FSlateColor>::Create(TAttribute<FSlateColor>::FGetter::CreateSP(this, &SActionButton::GetIconColorAndOpacity));
90 Объявляет — TAttribute<FText> Text = InArgs._Text;
92 Объявляет — const TSharedRef<SWidget> ButtonContent = UE::ToolWidgets::Private::ActionButton::MakeButtonContent( Icon, IconColorAndOpacity, Text, TextBlockStyle);
100 Объявляет — const bool bIsComboButton = !InArgs._OnClicked.IsBound();
102 Если (bIsComboButton)
104   Объявляет — const TAttribute<FMargin> ComboButtonContentPadding = InArgs._ButtonContentPadding.IsSet() ? InArgs._ButtonContentPadding.Get() : ActionButtonStyle->GetComboButtonContentPadding();
109   Операция — ChildSlot [ SAssignNew(ComboButton, SComboButton) .HasDownArrow(bHasDownArrow) .ContentPadding(ComboButtonContentPadding) .ButtonStyle(SelectedButtonStyle) .ComboButtonStyle(ComboButtonStyle) .IsEnabled(InArgs._IsEnabled) .ToolTipText(InArgs._ToolTipText) .HAlign(HorizontalContentAlignment) .VAlign(VAlign_Center) .ButtonContent() [ ButtonContent ] .MenuContent() [ InArgs._MenuContent.Widget ] .OnGetMenuContent(InArgs._OnGetMenuContent) .OnMenuOpenChanged(InArgs._OnMenuOpenChanged) .OnComboBoxOpened(InArgs._OnComboBoxOpened) ]
133 Иначе
135   Объявляет — const TAttribute<FMargin> ButtonContentPadding = InArgs._ButtonContentPadding.IsSet() ? InArgs._ButtonContentPadding.Get() : ActionButtonStyle->GetButtonContentPadding();
140   Операция — ChildSlot [ SAssignNew(Button, SButton) .ContentPadding(ButtonContentPadding) .ButtonStyle(SelectedButtonStyle) .IsEnabled(InArgs._IsEnabled) .ToolTipText(InArgs._ToolTipText) .HAlign(HorizontalContentAlignment) .VAlign(VAlign_Center) .NormalPaddingOverride(UE::ToolWidgets::Private::ActionButton::MakeIconPaddingOverride(Icon, SelectedButtonStyle->NormalPadding, ActionButtonStyle->IconNormalPadding)) .PressedPaddingOverride(UE::ToolWidgets::Private::ActionButton::MakeIconPaddingOverride(Icon, SelectedButtonStyle->PressedPadding, ActionButtonStyle->IconPressedPadding)) .OnClicked(InArgs._OnClicked) [ ButtonContent ] ]
```

<a id="sym-970441"></a>

## SActionButton::SetMenuContentWidgetToFocus

Source/Developer/ToolWidgets/Private/SActionButton.cpp, строка 159 · function

```
void SActionButton::SetMenuContentWidgetToFocus(TWeakPtr<SWidget> InWidget)
```

AST · строки 159–163

```
161 Вызывает check(ComboButton.IsValid())
162 Вызывает ComboButton->SetMenuContentWidgetToFocus(InWidget)
```

<a id="sym-970442"></a>

## SActionButton::SetIsMenuOpen

Source/Developer/ToolWidgets/Private/SActionButton.cpp, строка 165 · function

```
void SActionButton::SetIsMenuOpen(bool bInIsOpen,bool bInIsFocused)
```

AST · строки 165–169

```
167 Вызывает check(ComboButton.IsValid())
168 Вызывает ComboButton->SetIsOpen(bInIsOpen, bInIsFocused)
```

<a id="sym-970443"></a>

## SActionButton::GetIconColorAndOpacity

Source/Developer/ToolWidgets/Private/SActionButton.cpp, строка 171 · function

```
FSlateColor SActionButton::GetIconColorAndOpacity() const
```

AST · строки 171–189

```
173 Выбор ветви — switch (ActionButtonType.Get(EActionButtonType::Default))
175   Ветка EActionButtonType::Default
176   Ветка EActionButtonType::Simple
177   Ветка default
178     Возвращает FSlateColor::UseForeground()
180   Ветка EActionButtonType::Positive
181     Возвращает FStyleColors::AccentGreen
183   Ветка EActionButtonType::Warning
184     Возвращает FStyleColors::Warning
186   Ветка EActionButtonType::Error
187     Возвращает FStyleColors::Error
```

<a id="sym-970444"></a>

## SAvatar::Construct

Source/Developer/ToolWidgets/Private/SAvatar.cpp, строка 11 · function

```
void SAvatar::Construct(const FArguments & InArgs)
```

AST · строки 11–28

```
13 Записывает в Identifier значение InArgs._Identifier
14 Записывает в Description значение InArgs._Description
16 Записывает в bShowInitial значение InArgs._ShowInitial
18 Записывает в BackgroundColor значение ComputeBackgroundColor()
19 Записывает в ForegroundColor значение FColor::White
21 Операция — ChildSlot [ SNew(SBox) .MinDesiredWidth(InArgs._WidthOverride) .MinDesiredHeight(InArgs._HeightOverride) .Padding(0.0f) ]
```

<a id="sym-970445"></a>

## SAvatar::OnPaint

Source/Developer/ToolWidgets/Private/SAvatar.cpp, строка 30 · function

```
int32 SAvatar::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 30–70

```
32 Объявляет — const float Radius = FMath::Max(AllottedGeometry.GetLocalSize().X, AllottedGeometry.GetLocalSize().Y) * 0.5f;
36 Объявляет — const FSlateBrush* CircleBrush = FCoreStyle::Get().GetBrush("Icons.FilledCircle");
38 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(), CircleBrush, bParentEnabled && IsEnabled() ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, BackgroundColor )
49 Если (Description.Len() > 0 && bShowInitial)
51   Объявляет — FSlateFontInfo FontInfo = FCoreStyle::GetDefaultFontStyle("Bold", Radius);
53   Объявляет — const FString Initial = Description.Left(1).ToUpper();
54   Объявляет — const FString Text = FChar::IsAlnum(Initial[0]) ? Initial : TEXT("?");
55   Объявляет — const FVector2D TextSize = FSlateApplication::Get().GetRenderer()->GetFontMeasureService()->Measure(Text, FontInfo);
56   Объявляет — const FVector2D TextOffset(Radius - TextSize.X / 2, Radius - TextSize.Y / 2);
58   Вызывает FSlateDrawElement::MakeText( OutDrawElements, LayerId++, AllottedGeometry.ToPaintGeometry(AllottedGeometry.GetLocalSize(), FSlateLayoutTransform(TextOffset)), Text, FontInfo, bParentEnabled && IsEnabled() ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect, ForegroundColor )
69 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled && IsEnabled())
```

<a id="sym-970446"></a>

## SAvatar::Hash

Source/Developer/ToolWidgets/Private/SAvatar.cpp, строка 72 · function

```
uint32 SAvatar::Hash() const
```

AST · строки 72–85

```
76 Объявляет — uint32 HashValue = 5381;
77 Операция — using FStringUtf8 = TStringConversion<TStringConvert<FString::ElementType, UTF8CHAR>>;
78 Объявляет — const FStringUtf8 IdentifierUtf8 = StringCast<UTF8CHAR>(*Identifier);
79 Объявляет — const FUtf8StringView IdentifierUtf8View(IdentifierUtf8.Get(), IdentifierUtf8.Length());
80 Перебор — for (const UTF8CHAR Byte : IdentifierUtf8View)
82   Записывает в HashValue значение ((HashValue << 5) + HashValue) + Byte
84 Возвращает HashValue
```

<a id="sym-970447"></a>

## SAvatar::ComputeBackgroundColor

Source/Developer/ToolWidgets/Private/SAvatar.cpp, строка 87 · function

```
FColor SAvatar::ComputeBackgroundColor() const
```

AST · строки 87–94

```
89 Объявляет — const uint64 Value = Hash();
90 Объявляет — const uint8 H = ((Value >> 0) & 0xFF) ^ ((Value >> 8) & 0xFF) ^ ((Value >> 16) & 0xFF) ^ ((Value >> 24) & 0xFF);
91 Объявляет — const uint8 S = 128 + ((Value >> 8) & 0x7F);
92 Объявляет — const uint8 V = 128 + ((Value >> 16) & 0x7F) / 2;
93 Возвращает FLinearColor::MakeFromHSV8(H, S, V).ToFColor(false)
```

<a id="sym-970448"></a>

## CheckBoxList::FItemPair::FItemPair

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 21 · function

```
CheckBoxList::FItemPair::FItemPair(TSharedRef<SWidget> InWidget,bool bInChecked)
```

AST · строки 21–23

```
22 Инициализирует — : Widget(InWidget), bIsChecked(bInChecked)
23 Пустое тело функции.
```

<a id="sym-970449"></a>

## CheckBoxList::SItemPair::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 29 · function

```
CheckBoxList::SItemPair::SLATE_BEGIN_ARGS(SItemPair)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-970450"></a>

## CheckBoxList::SItemPair::Construct

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 35 · function

```
void CheckBoxList::SItemPair::Construct(const FArguments & InArgs,const TSharedRef<STableViewBase> & InOwner,TSharedRef<FItemPair> InItem)
```

AST · строки 35–41

```
37 Записывает в CheckBoxStyle значение InArgs._CheckBoxStyle
38 Записывает в OnCheckUpdated значение InArgs._OnCheckUpdated
39 Записывает в Item значение InItem
40 Вызывает FSuperRowType::Construct(FTableRowArgs(), InOwner)
```

<a id="sym-970451"></a>

## CheckBoxList::SItemPair::GenerateWidgetForColumn

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 44 · function

```
TSharedRef<SWidget> CheckBoxList::SItemPair::GenerateWidgetForColumn(const FName & ColumnName)
```

AST · строки 44–59

```
46 Если (ColumnName == ColumnID_CheckBox)
48   Возвращает SNew(SCheckBox) .Style(CheckBoxStyle) .IsChecked(this, &SItemPair::GetToggleSelectedState) .OnCheckStateChanged(this, &SItemPair::OnToggleSelectedCheckBox)
53 Иначе
53   Если (ColumnName == ColumnID_Item)
55     Возвращает Item->Widget
57 Вызывает check(false)
58 Возвращает SNew(SCheckBox)
```

<a id="sym-970452"></a>

## CheckBoxList::SItemPair::GetToggleSelectedState

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 61 · function

```
ECheckBoxState CheckBoxList::SItemPair::GetToggleSelectedState() const
```

Выбирает возвращаемое выражение по условию Item->bIsChecked. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 61–64

```
63 Возвращает Item->bIsChecked ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-970453"></a>

## CheckBoxList::SItemPair::OnToggleSelectedCheckBox

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 66 · function

```
void CheckBoxList::SItemPair::OnToggleSelectedCheckBox(ECheckBoxState InNewState)
```

AST · строки 66–70

```
68 Записывает в Item->bIsChecked значение InNewState == ECheckBoxState::Checked
69 Вызывает OnCheckUpdated.ExecuteIfBound()
```

<a id="sym-970454"></a>

## SCheckBoxList::Construct

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 78 · function

```
void SCheckBoxList::Construct(const FArguments & InArgs)
```

AST · строки 78–81

```
80 Вызывает Construct(InArgs, TArray<TSharedRef<SWidget>>(), false)
```

<a id="sym-970455"></a>

## SCheckBoxList::Construct

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 83 · function

```
void SCheckBoxList::Construct(const FArguments & InArgs,const TArray<FText> & InItems,bool bIsChecked)
```

AST · строки 83–92

```
85 Объявляет — TArray<TSharedRef<SWidget>> Widgets;
86 Вызывает Widgets.Reserve(InItems.Num())
87 Перебор — for (const FText& Text : InItems)
89   Вызывает Widgets.Add(SNew(STextBlock).Text(Text))
91 Вызывает Construct(InArgs, Widgets, bIsChecked)
```

<a id="sym-970456"></a>

## SCheckBoxList::Construct

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 94 · function

```
void SCheckBoxList::Construct(const FArguments & InArgs,const TArray<TSharedRef<SWidget>> & InItems,bool bIsChecked)
```

AST · строки 94–132

```
96 Записывает в CheckBoxStyle значение InArgs._CheckBoxStyle
98 Вызывает Items.Reserve(InItems.Num())
99 Перебор — for (TSharedRef<SWidget> Widget : InItems)
101   Вызывает Items.Add(MakeShared<CheckBoxList::FItemPair>(Widget, bIsChecked))
104 Объявляет — bool bShowHeaderCheckbox = InArgs._IncludeGlobalCheckBoxInHeaderRow;
105 Записывает в OnItemCheckStateChanged значение InArgs._OnItemCheckStateChanged
107 Объявляет — TSharedRef<SHeaderRow> HeaderRowWidget = SNew(SHeaderRow) + SHeaderRow::Column(CheckBoxList::ColumnID_CheckBox) [ SNew(SCheckBox) .Style(InArgs._CheckBoxStyle) .IsChecked(this, &SCheckBoxList::GetToggleSelectedState) .OnCheckStateChanged(this, &SCheckBoxList::OnToggleSelectedCheckBox) .Visibility_Lambda([bShowHeaderCheckbox] { return bShowHeaderCheckbox ? EVisibility::Visible : EVisibility::Hidden; }) ] .FixedWidth(CheckBoxList::CheckBoxColumnWidth) + SHeaderRow::Column(CheckBoxList::ColumnID_Item) .DefaultLabel(InArgs._ItemHeaderLabel) .FillWidth(1.0f);
121 Операция — ChildSlot [ SAssignNew(ListView, SListView<TSharedRef<CheckBoxList::FItemPair>>) .ListItemsSource(&Items) .OnGenerateRow(this, &SCheckBoxList::HandleGenerateRow) .HeaderRow(HeaderRowWidget) .SelectionMode(ESelectionMode::None) ]
131 Вызывает UpdateAllChecked()
```

<a id="sym-970457"></a>

## SCheckBoxList::Construct::__anon45982caf0102

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 114 · function

```
SCheckBoxList::Construct::__anon45982caf0102
```

Лямбда AST · строки 114–114

```
114 Захват лямбды — [bShowHeaderCheckbox]
114 Возвращает bShowHeaderCheckbox ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-970458"></a>

## SCheckBoxList::AddItem

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 134 · function

```
int32 SCheckBoxList::AddItem(const FText & Text,bool bIsChecked)
```

AST · строки 134–140

```
136 Объявляет — int32 ReturnValue = Items.Add(MakeShared<CheckBoxList::FItemPair>(SNew(STextBlock).Text(Text), bIsChecked));
137 Вызывает UpdateAllChecked()
138 Вызывает ListView->RebuildList()
139 Возвращает ReturnValue
```

<a id="sym-970459"></a>

## SCheckBoxList::AddItem

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 142 · function

```
int32 SCheckBoxList::AddItem(TSharedRef<SWidget> Widget,bool bIsChecked)
```

AST · строки 142–148

```
144 Объявляет — int32 ReturnValue = Items.Add(MakeShared<CheckBoxList::FItemPair>(Widget, bIsChecked));
145 Вызывает UpdateAllChecked()
146 Вызывает ListView->RebuildList()
147 Возвращает ReturnValue
```

<a id="sym-970460"></a>

## SCheckBoxList::RemoveAll

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 150 · function

```
void SCheckBoxList::RemoveAll()
```

AST · строки 150–155

```
152 Вызывает Items.Reset()
153 Вызывает UpdateAllChecked()
154 Вызывает ListView->RebuildList()
```

<a id="sym-970461"></a>

## SCheckBoxList::RemoveItem

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 157 · function

```
void SCheckBoxList::RemoveItem(int32 Index)
```

AST · строки 157–165

```
159 Если (Items.IsValidIndex(Index))
161   Вызывает Items.RemoveAt(Index)
162   Вызывает UpdateAllChecked()
163   Вызывает ListView->RebuildList()
```

<a id="sym-970462"></a>

## SCheckBoxList::IsItemChecked

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 167 · function

```
bool SCheckBoxList::IsItemChecked(int32 Index) const
```

AST · строки 167–170

```
169 Возвращает Items.IsValidIndex(Index) ? Items[Index]->bIsChecked : false
```

<a id="sym-970463"></a>

## SCheckBoxList::GetValues

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 172 · function

```
TArray<bool> SCheckBoxList::GetValues() const
```

AST · строки 172–180

```
174 Объявляет — TArray<bool> Values;
175 Перебор — for (const TSharedRef<CheckBoxList::FItemPair>& Item : Items)
177   Вызывает Values.Add(Item->bIsChecked)
179 Возвращает Values
```

<a id="sym-970464"></a>

## SCheckBoxList::GetNumCheckboxes

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 182 · function

```
int32 SCheckBoxList::GetNumCheckboxes() const
```

Возвращает результат Items.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–185

```
184 Возвращает Items.Num()
```

<a id="sym-970465"></a>

## SCheckBoxList::UpdateAllChecked

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 187 · function

```
void SCheckBoxList::UpdateAllChecked()
```

AST · строки 187–192

```
189 Объявляет — bool bContainsTrue = Items.ContainsByPredicate([](const TSharedRef<CheckBoxList::FItemPair>& Item) { return Item->bIsChecked; });
190 Объявляет — bool bContainsFalse = Items.ContainsByPredicate([](const TSharedRef<CheckBoxList::FItemPair>& Item) { return !Item->bIsChecked; });
191 Записывает в bAllCheckedState значение bContainsTrue && bContainsFalse ? ECheckBoxState::Undetermined : (bContainsTrue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked)
```

<a id="sym-970466"></a>

## SCheckBoxList::UpdateAllChecked::__anon45982caf0202

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 189 · function

```
SCheckBoxList::UpdateAllChecked::__anon45982caf0202(const TSharedRef<CheckBoxList::FItemPair>& Item)
```

Лямбда AST · строки 189–189

```
189 Захват лямбды — []
189 Возвращает Item->bIsChecked
```

<a id="sym-970467"></a>

## SCheckBoxList::UpdateAllChecked::__anon45982caf0302

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 190 · function

```
SCheckBoxList::UpdateAllChecked::__anon45982caf0302(const TSharedRef<CheckBoxList::FItemPair>& Item)
```

Лямбда AST · строки 190–190

```
190 Захват лямбды — []
190 Возвращает !Item->bIsChecked
```

<a id="sym-970468"></a>

## SCheckBoxList::GetToggleSelectedState

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 194 · function

```
ECheckBoxState SCheckBoxList::GetToggleSelectedState() const
```

AST · строки 194–197

```
196 Возвращает bAllCheckedState
```

<a id="sym-970469"></a>

## SCheckBoxList::OnToggleSelectedCheckBox

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 199 · function

```
void SCheckBoxList::OnToggleSelectedCheckBox(ECheckBoxState InNewState)
```

AST · строки 199–209

```
201 Объявляет — bool bNewValue = InNewState == ECheckBoxState::Checked;
202 Перебор — for (TSharedRef<CheckBoxList::FItemPair>& Item : Items)
204   Записывает в Item->bIsChecked значение bNewValue
206 Записывает в bAllCheckedState значение bNewValue ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
208 Вызывает OnItemCheckStateChanged.ExecuteIfBound(-1)
```

<a id="sym-970470"></a>

## SCheckBoxList::OnItemCheckBox

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 211 · function

```
void SCheckBoxList::OnItemCheckBox(TSharedRef<CheckBoxList::FItemPair> InItem)
```

AST · строки 211–215

```
213 Вызывает UpdateAllChecked()
214 Вызывает OnItemCheckStateChanged.ExecuteIfBound(Items.IndexOfByKey(InItem))
```

<a id="sym-970471"></a>

## SCheckBoxList::HandleGenerateRow

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 217 · function

```
TSharedRef<ITableRow> SCheckBoxList::HandleGenerateRow(TSharedRef<CheckBoxList::FItemPair> InItem,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 217–222

```
219 Возвращает SNew(CheckBoxList::SItemPair, OwnerTable, InItem) .CheckBoxStyle(CheckBoxStyle) .OnCheckUpdated(FSimpleDelegate::CreateLambda([this, InItem]() { OnItemCheckBox(InItem); }))
```

<a id="sym-970472"></a>

## SCheckBoxList::HandleGenerateRow::__anon45982caf0402

Source/Developer/ToolWidgets/Private/SCheckBoxList.cpp, строка 221 · function

```
SCheckBoxList::HandleGenerateRow::__anon45982caf0402()
```

Лямбда AST · строки 221–221

```
221 Захват лямбды — [this, InItem]
221 Вызывает OnItemCheckBox(InItem)
```

<a id="sym-970473"></a>

## UE::ToolWidgets::Private::ActionButtonStyleToActionButtonType

Source/Developer/ToolWidgets/Private/SNegativeActionButton.cpp, строка 12 · function

```
EActionButtonType UE::ToolWidgets::Private::ActionButtonStyleToActionButtonType(const EActionButtonStyle InStyle)
```

AST · строки 12–25

```
14 Объявляет — static TMap<EActionButtonStyle, EActionButtonType> Lookup = { { EActionButtonStyle::Warning, EActionButtonType::Warning }, { EActionButtonStyle::Error, EActionButtonType::Error } };
19 Если (const EActionButtonType* FoundEnum = Lookup.Find(InStyle))
21   Возвращает *FoundEnum
24 Возвращает EActionButtonType::Default
```

<a id="sym-970474"></a>

## SNegativeActionButton::Construct

Source/Developer/ToolWidgets/Private/SNegativeActionButton.cpp, строка 28 · function

```
void SNegativeActionButton::Construct(const FArguments & InArgs)
```

AST · строки 28–55

```
31 Объявляет — const EActionButtonType ActionButtonType = UE::ToolWidgets::Private::ActionButtonStyleToActionButtonType(InArgs._ActionButtonStyle.Get(EActionButtonStyle::Warning));
33 Записывает в ActionButton значение SNew(SActionButton) .ActionButtonStyle( InArgs._ActionButtonStyle.Get(EActionButtonStyle::Warning) == EActionButtonStyle::Warning ? &UE::ToolWidgets::FToolWidgetsStyle::Get().GetWidgetStyle<FActionButtonStyle>("NegativeActionButton.Warning") : &UE::ToolWidgets::FToolWidgetsStyle::Get().GetWidgetStyle<FActionButtonStyle>("NegativeActionButton.Error")) .ActionButtonType(ActionButtonType) .Text(InArgs._Text) .Icon(InArgs._Icon) .OnClicked(InArgs._OnClicked) .OnGetMenuContent(InArgs._OnGetMenuContent) .OnComboBoxOpened(InArgs._OnComboBoxOpened) .OnMenuOpenChanged(InArgs._OnMenuOpenChanged) .MenuContent() [ InArgs._MenuContent.Widget ]
51 Операция — ChildSlot [ ActionButton.ToSharedRef() ]
```

<a id="sym-970475"></a>

## SNegativeActionButton::SetMenuContentWidgetToFocus

Source/Developer/ToolWidgets/Private/SNegativeActionButton.cpp, строка 57 · function

```
void SNegativeActionButton::SetMenuContentWidgetToFocus(TWeakPtr<SWidget> InWidget)
```

AST · строки 57–62

```
59 Вызывает check(ActionButton.IsValid())
61 Вызывает ActionButton->SetMenuContentWidgetToFocus(InWidget)
```

<a id="sym-970476"></a>

## SNegativeActionButton::SetIsMenuOpen

Source/Developer/ToolWidgets/Private/SNegativeActionButton.cpp, строка 64 · function

```
void SNegativeActionButton::SetIsMenuOpen(bool bInIsOpen,bool bInIsFocused)
```

AST · строки 64–69

```
66 Вызывает check(ActionButton.IsValid())
68 Вызывает ActionButton->SetIsMenuOpen(bInIsOpen, bInIsFocused)
```

<a id="sym-970477"></a>

## SPositiveActionButton::Construct

Source/Developer/ToolWidgets/Private/SPositiveActionButton.cpp, строка 10 · function

```
void SPositiveActionButton::Construct(const FArguments & InArgs)
```

AST · строки 10–32

```
12 Вызывает check(InArgs._Icon.IsSet())
14 Записывает в ActionButton значение SNew(SActionButton) .ActionButtonStyle(&UE::ToolWidgets::FToolWidgetsStyle::Get().GetWidgetStyle<FActionButtonStyle>("PositiveActionButton")) .Text(InArgs._Text) .Icon(InArgs._Icon) .OnClicked(InArgs._OnClicked) .OnGetMenuContent(InArgs._OnGetMenuContent) .OnComboBoxOpened(InArgs._OnComboBoxOpened) .OnMenuOpenChanged(InArgs._OnMenuOpenChanged) .MenuContent() [ InArgs._MenuContent.Widget ]
28 Операция — ChildSlot [ ActionButton.ToSharedRef() ]
```

<a id="sym-970478"></a>

## SPositiveActionButton::SetMenuContentWidgetToFocus

Source/Developer/ToolWidgets/Private/SPositiveActionButton.cpp, строка 34 · function

```
void SPositiveActionButton::SetMenuContentWidgetToFocus(TWeakPtr<SWidget> InWidget)
```

AST · строки 34–39

```
36 Вызывает check(ActionButton.IsValid())
38 Вызывает ActionButton->SetMenuContentWidgetToFocus(InWidget)
```

<a id="sym-970479"></a>

## SPositiveActionButton::SetIsMenuOpen

Source/Developer/ToolWidgets/Private/SPositiveActionButton.cpp, строка 41 · function

```
void SPositiveActionButton::SetIsMenuOpen(bool bInIsOpen,bool bInIsFocused)
```

AST · строки 41–46

```
43 Вызывает check(ActionButton.IsValid())
45 Вызывает ActionButton->SetIsMenuOpen(bInIsOpen, bInIsFocused)
```

<a id="sym-970480"></a>

## SPrimaryButton::Construct

Source/Developer/ToolWidgets/Private/SPrimaryButton.cpp, строка 12 · function

```
void SPrimaryButton::Construct(const FArguments & InArgs)
```

AST · строки 12–50

```
14 Объявляет — const FActionButtonStyle* ActionButtonStyle = &UE::ToolWidgets::FToolWidgetsStyle::Get().GetWidgetStyle<FActionButtonStyle>("PrimaryButton");
17 Объявляет — const TAttribute<const FSlateBrush*> Icon = InArgs._Icon.IsSet() ? InArgs._Icon : ActionButtonStyle->IconBrush.IsSet() ? &ActionButtonStyle->IconBrush.GetValue() : nullptr;
23 Объявляет — const bool bCanEverHaveIcon = Icon.IsBound() || Icon.Get(nullptr) != nullptr;
25 Объявляет — const FButtonStyle& SelectedButtonStyle = bCanEverHaveIcon ? ActionButtonStyle->GetIconButtonStyle() : ActionButtonStyle->ButtonStyle;
28 Объявляет — const TSharedRef<SWidget> ButtonContent = UE::ToolWidgets::Private::ActionButton::MakeButtonContent( ActionButtonStyle, Icon, {}, InArgs._Text, {});
36 Вызывает SButton::Construct( SButton::FArguments() .ContentPadding(ActionButtonStyle->GetButtonContentPadding()) .ButtonStyle(&SelectedButtonStyle) .IsEnabled(InArgs._IsEnabled) .ToolTipText(InArgs._ToolTipText) .HAlign(static_cast<EHorizontalAlignment>(ActionButtonStyle->HorizontalContentAlignment)) .VAlign(VAlign_Center) .NormalPaddingOverride(UE::ToolWidgets::Private::ActionButton::MakeIconPaddingOverride(Icon, SelectedButtonStyle.NormalPadding, ActionButtonStyle->IconNormalPadding)) .PressedPaddingOverride(UE::ToolWidgets::Private::ActionButton::MakeIconPaddingOverride(Icon, SelectedButtonStyle.PressedPadding, ActionButtonStyle->IconPressedPadding)) .OnClicked(InArgs._OnClicked) [ ButtonContent ])
```

<a id="sym-970481"></a>

## SVerticalResizeBox::Construct

Source/Developer/ToolWidgets/Private/SResizeBox.cpp, строка 7 · function

```
void SVerticalResizeBox::Construct(const FArguments & InArgs)
```

AST · строки 7–25

```
9 Записывает в ContentHeight значение InArgs._ContentHeight
10 Записывает в HandleHeight значение InArgs._HandleHeight
11 Записывает в HandleColor значение InArgs._HandleColor
12 Записывает в HandleHighlightColor значение InArgs._HandleHighlightColor
13 Записывает в HandleBrush значение FSlateColorBrush(FLinearColor::White)
14 Записывает в ContentHeightChanged значение InArgs._ContentHeightChanged
16 Операция — ChildSlot [ SNew(SBox) .HeightOverride(this, &SVerticalResizeBox::GetHeightOverride) .Padding(FMargin(0, 0, 0, HandleHeight)) [ InArgs._Content.Widget ] ]
```

<a id="sym-970482"></a>

## SVerticalResizeBox::OnMouseButtonDown

Source/Developer/ToolWidgets/Private/SResizeBox.cpp, строка 27 · function

```
FReply SVerticalResizeBox::OnMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 27–40

```
29 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
31   Объявляет — FVector2f MouseLocation = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
32   Если (MyGeometry.GetLocalSize().Y - MouseLocation.Y < HandleHeight)
34     Записывает в DragStartLocation значение MouseLocation.Y
35     Записывает в DragStartContentHeight значение ContentHeight.Get()
36     Возвращает FReply::Handled().CaptureMouse(SharedThis(this))
39 Возвращает FReply::Unhandled()
```

<a id="sym-970483"></a>

## SVerticalResizeBox::OnMouseButtonUp

Source/Developer/ToolWidgets/Private/SResizeBox.cpp, строка 42 · function

```
FReply SVerticalResizeBox::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 42–49

```
44 Если (this->HasMouseCapture())
46   Возвращает FReply::Handled().ReleaseMouseCapture()
48 Возвращает FReply::Unhandled()
```

<a id="sym-970484"></a>

## SVerticalResizeBox::OnMouseMove

Source/Developer/ToolWidgets/Private/SResizeBox.cpp, строка 51 · function

```
FReply SVerticalResizeBox::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 51–69

```
53 Объявляет — FVector2f MouseLocation = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
54 Записывает в LastMouseLocation значение MouseLocation.Y
55 Если (this->HasMouseCapture())
57   Объявляет — float NewContentHeight = DragStartContentHeight + (MouseLocation.Y - DragStartLocation);
58   Если (ContentHeight.IsBound() && ContentHeightChanged.IsBound())
60     Вызывает ContentHeightChanged.Execute(NewContentHeight)
62   Иначе
64     Записывает в ContentHeight значение NewContentHeight
66   Возвращает FReply::Handled()
68 Возвращает FReply::Unhandled()
```

<a id="sym-970485"></a>

## SVerticalResizeBox::OnCursorQuery

Source/Developer/ToolWidgets/Private/SResizeBox.cpp, строка 71 · function

```
FCursorReply SVerticalResizeBox::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 71–79

```
73 Объявляет — FVector2f CursorLocation = MyGeometry.AbsoluteToLocal(CursorEvent.GetScreenSpacePosition());
74 Если (MyGeometry.GetLocalSize().Y - CursorLocation.Y < HandleHeight)
76   Возвращает FCursorReply::Cursor(EMouseCursor::ResizeUpDown)
78 Возвращает FCursorReply::Unhandled()
```

<a id="sym-970486"></a>

## SVerticalResizeBox::OnPaint

Source/Developer/ToolWidgets/Private/SResizeBox.cpp, строка 81 · function

```
int32 SVerticalResizeBox::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyClippingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 81–108

```
83 Объявляет — FLinearColor HandleBoxColor;
84 Объявляет — int32 HandleLayerId = LayerId + 1;
85 Объявляет — FVector2f LocalSize = AllottedGeometry.GetLocalSize();
86 Если (IsHovered() && LastMouseLocation.IsSet() && LastMouseLocation.GetValue() >= LocalSize.Y - HandleHeight && LastMouseLocation.GetValue() <= LocalSize.Y)
88   Записывает в HandleBoxColor значение HandleHighlightColor.Get()
90 Иначе
92   Записывает в HandleBoxColor значение HandleColor.Get()
95 Объявляет — FVector2f HandleLocation(0, AllottedGeometry.GetLocalSize().Y - HandleHeight);
96 Объявляет — FVector2f HandleSize(AllottedGeometry.GetLocalSize().X, HandleHeight);
97 Вызывает FSlateDrawElement::MakeBox ( OutDrawElements, HandleLayerId, AllottedGeometry.ToPaintGeometry(HandleSize, FSlateLayoutTransform(HandleLocation)), &HandleBrush, ESlateDrawEffect::None, HandleBoxColor )
107 Возвращает SCompoundWidget::OnPaint(Args, AllottedGeometry, MyClippingRect, OutDrawElements, HandleLayerId, InWidgetStyle, bParentEnabled)
```

<a id="sym-970487"></a>

## SVerticalResizeBox::GetHeightOverride

Source/Developer/ToolWidgets/Private/SResizeBox.cpp, строка 110 · function

```
FOptionalSize SVerticalResizeBox::GetHeightOverride() const
```

AST · строки 110–113

```
112 Возвращает ContentHeight.Get() + HandleHeight
```

<a id="sym-970488"></a>

## SRichTextWarningOrErrorBox::Construct

Source/Developer/ToolWidgets/Private/SRichTextWarningOrErrorBox.cpp, строка 8 · function

```
void SRichTextWarningOrErrorBox::Construct(const FArguments & InArgs)
```

AST · строки 8–47

```
10 Записывает в MessageStyle значение InArgs._MessageStyle
12 Вызывает SBorder::Construct(SBorder::FArguments() .Padding(InArgs._Padding) .ForegroundColor(FAppStyle::Get().GetSlateColor("Colors.White")) .BorderImage_Lambda([this]() { return MessageStyle.Get() == EMessageStyle::Warning ? FAppStyle::Get().GetBrush("RoundedWarning") : FAppStyle::Get().GetBrush("RoundedError"); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Top) .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 16.0f, 0.0f)) [ SNew(SImage) .DesiredSizeOverride(InArgs._IconSize) .Image_Lambda([this]() { return MessageStyle.Get() == EMessageStyle::Warning ? FAppStyle::Get().GetBrush("Icons.WarningWithColor") : FAppStyle::Get().GetBrush("Icons.ErrorWithColor"); }) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(SRichTextBlock) .DecoratorStyleSet(&FAppStyle::Get()) .Text(InArgs._Message) .AutoWrapText(true) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(VAlign_Center) .HAlign(HAlign_Right) [ InArgs._Content.Widget ] ])
```

<a id="sym-970489"></a>

## SRichTextWarningOrErrorBox::Construct::__anon352e2a410102

Source/Developer/ToolWidgets/Private/SRichTextWarningOrErrorBox.cpp, строка 15 · function

```
SRichTextWarningOrErrorBox::Construct::__anon352e2a410102()
```

Лямбда AST · строки 15–15

```
15 Захват лямбды — [this]
15 Возвращает MessageStyle.Get() == EMessageStyle::Warning ? FAppStyle::Get().GetBrush("RoundedWarning") : FAppStyle::Get().GetBrush("RoundedError")
```

<a id="sym-970490"></a>

## SRichTextWarningOrErrorBox::Construct::__anon352e2a410202

Source/Developer/ToolWidgets/Private/SRichTextWarningOrErrorBox.cpp, строка 26 · function

```
SRichTextWarningOrErrorBox::Construct::__anon352e2a410202()
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — [this]
26 Возвращает MessageStyle.Get() == EMessageStyle::Warning ? FAppStyle::Get().GetBrush("Icons.WarningWithColor") : FAppStyle::Get().GetBrush("Icons.ErrorWithColor")
```

<a id="sym-970491"></a>

## SSearchToggleButton::Construct

Source/Developer/ToolWidgets/Private/SSearchToggleButton.cpp, строка 17 · function

```
void SSearchToggleButton::Construct(const FArguments & InArgs,TSharedRef<SSearchBox> SearchBox)
```

AST · строки 17–41

```
19 Записывает в bIsExpanded значение false
20 Записывает в OnSearchBoxShown значение InArgs._OnSearchBoxShown
22 Записывает в SearchStyle значение InArgs._Style
24 Вызывает SearchBox->SetVisibility(TAttribute<EVisibility>::CreateSP(this, &SSearchToggleButton::GetSearchBoxVisibility))
25 Записывает в SearchBoxPtr значение SearchBox
27 Операция — ChildSlot [ SNew(SCheckBox) .IsChecked(this, &SSearchToggleButton::GetToggleButtonState) .OnCheckStateChanged(this, &SSearchToggleButton::OnToggleButtonStateChanged) .Style(FAppStyle::Get(), "ToggleButtonCheckbox") .Padding(4.0f) .ToolTipText(NSLOCTEXT("ExpandableSearchArea", "ExpandCollapseSearchButton", "Expands or collapses the search text box")) [ SNew(SImage) .Image(&SearchStyle->GlassImage) .ColorAndOpacity(FSlateColor::UseForeground()) ] ]
```

<a id="sym-970492"></a>

## SSearchToggleButton::SetExpanded

Source/Developer/ToolWidgets/Private/SSearchToggleButton.cpp, строка 43 · function

```
void SSearchToggleButton::SetExpanded(bool bInExpanded)
```

AST · строки 43–62

```
45 Записывает в bIsExpanded значение bInExpanded
47 Если (TSharedPtr<SSearchBox> SearchBox = SearchBoxPtr.Pin())
49   Если (bIsExpanded)
51     Вызывает OnSearchBoxShown.ExecuteIfBound()
54     Вызывает FSlateApplication::Get().SetUserFocus(FSlateApplication::Get().GetUserIndexForKeyboard(), SearchBox, EFocusCause::SetDirectly)
56   Иначе
59     Вызывает SearchBox->SetText(FText::GetEmpty())
```

<a id="sym-970493"></a>

## SSearchToggleButton::OnToggleButtonStateChanged

Source/Developer/ToolWidgets/Private/SSearchToggleButton.cpp, строка 64 · function

```
void SSearchToggleButton::OnToggleButtonStateChanged(ECheckBoxState CheckBoxState)
```

Передаёт управление SetExpanded с аргументами CheckBoxState == ECheckBoxState::Checked. Сам вызов записан как отдельная инструкция.

AST · строки 64–67

```
66 Вызывает SetExpanded(CheckBoxState == ECheckBoxState::Checked)
```

<a id="sym-970494"></a>

## SSearchToggleButton::GetToggleButtonState

Source/Developer/ToolWidgets/Private/SSearchToggleButton.cpp, строка 69 · function

```
ECheckBoxState SSearchToggleButton::GetToggleButtonState() const
```

Выбирает возвращаемое выражение по условию bIsExpanded. При истинном условии вычисляется ECheckBoxState::Checked, при ложном — ECheckBoxState::Unchecked.

AST · строки 69–72

```
71 Возвращает bIsExpanded ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-970495"></a>

## SSearchToggleButton::GetSearchBoxVisibility

Source/Developer/ToolWidgets/Private/SSearchToggleButton.cpp, строка 74 · function

```
EVisibility SSearchToggleButton::GetSearchBoxVisibility() const
```

Выбирает возвращаемое выражение по условию bIsExpanded. При истинном условии вычисляется EVisibility::Visible, при ложном — EVisibility::Collapsed.

AST · строки 74–77

```
76 Возвращает bIsExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-970496"></a>

## SSegmentedProgressBar::InsertSlot

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 14 · function

```
SSegmentedProgressBar::FScopedWidgetSlotArguments SSegmentedProgressBar::InsertSlot(int32 Index,bool bRebuildChildren)
```

AST · строки 14–31

```
16 Если (bRebuildChildren)
18   Объявляет — TWeakPtr<SSegmentedProgressBar> AsWeak = SharedThis(this);
19   Возвращает FScopedWidgetSlotArguments { MakeUnique<FSlot>(), this->Children, Index, [AsWeak](const FSlot*, int32) { if (TSharedPtr<SSegmentedProgressBar> SharedThis = AsWeak.Pin()) { SharedThis->RebuildChildren(); } }}
27 Иначе
29   Возвращает FScopedWidgetSlotArguments(MakeUnique<FSlot>(), this->Children, Index)
```

<a id="sym-970497"></a>

## SSegmentedProgressBar::InsertSlot::__anon9bd230120102

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 20 · function

```
SSegmentedProgressBar::InsertSlot::__anon9bd230120102()
```

Лямбда AST · строки 20–25

```
19 Захват лямбды — [AsWeak]
21 Если (TSharedPtr<SSegmentedProgressBar> SharedThis = AsWeak.Pin())
23   Вызывает SharedThis->RebuildChildren()
```

<a id="sym-970498"></a>

## SSegmentedProgressBar::Construct

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 35 · function

```
void SSegmentedProgressBar::Construct(const FArguments & InArgs)
```

AST · строки 35–44

```
37 Записывает в Style значение InArgs._Style
38 Записывает в bAutoPromoteNextPending значение InArgs._bAutoPromoteNextPending
39 Записывает в ThrobberAnimation значение FCurveSequence(0.0f, 1.0f)
40 Вызывает ThrobberAnimation.Play(AsShared(), true)
42 Вызывает Children.AddSlots(MoveTemp(const_cast<TArray<typename FSlot::FSlotArguments>&>(InArgs._Slots)))
43 Вызывает RebuildChildren()
```

<a id="sym-970499"></a>

## SSegmentedProgressBar::Tick

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 48 · function

```
void SSegmentedProgressBar::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

AST · строки 48–52

```
50 Вызывает SCompoundWidget::Tick(AllottedGeometry, InCurrentTime, InDeltaTime)
51 Вызывает CacheChildStates()
```

<a id="sym-970500"></a>

## SSegmentedProgressBar::CacheChildStates

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 56 · function

```
void SSegmentedProgressBar::CacheChildStates()
```

AST · строки 56–80

```
58 Вызывает CachedChildStates.Reset()
59 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ChildIndex++)
61   Объявляет — EState ChildState = Children[ChildIndex].State.Get();
64   Если (bAutoPromoteNextPending && ChildState == EState::Pending && (ChildIndex == 0 || CachedChildStates[ChildIndex-1] == EState::Completed))
66     Записывает в ChildState значение EState::Busy
69   Вызывает CachedChildStates.Add( ChildState )
72 Если (CachedChildStates.Num() == 0 )
74   Записывает в CachedOverallState значение EState::None
76 Иначе
78   Записывает в CachedOverallState значение CachedChildStates.Last()
```

<a id="sym-970501"></a>

## SSegmentedProgressBar::GetChildState

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 84 · function

```
SSegmentedProgressBar::EState SSegmentedProgressBar::GetChildState(int32 ChildIndex) const
```

AST · строки 84–92

```
86 Если (CachedChildStates.IsValidIndex(ChildIndex))
88   Возвращает CachedChildStates[ChildIndex]
91 Возвращает EState::None
```

<a id="sym-970502"></a>

## SSegmentedProgressBar::RebuildChildren

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 96 · function

```
void SSegmentedProgressBar::RebuildChildren()
```

AST · строки 96–191

```
98 Вызывает CacheChildStates()
100 Объявляет — TSharedPtr<SHorizontalBox> CircleRow;
102 Объявляет — TSharedPtr<SVerticalBox> Container;
103 Операция — ChildSlot [ SAssignNew(Container, SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(CircleRow, SHorizontalBox) ] ]
114 Объявляет — TSharedPtr<SHorizontalBox> LabelRow;
116 Объявляет — bool bHasLabels = false;
117 Цикл — for (int32 i = 0; i < Children.Num(); ++i)
119   Если (Children[i].LabelContent.IsValid())
121     Записывает в bHasLabels значение true
122     Выходит из ближайшего цикла или switch — break;
125 Если (bHasLabels)
127   Операция — Container->AddSlot() .AutoHeight() .Padding(0.0f, 4.0f, 0.0f, 0.0f) [ SAssignNew(LabelRow, SHorizontalBox) ]
135 Объявляет — const int32 NumChildren = Children.Num();
136 Цикл — for ( int32 ChildIndex = 0; ChildIndex < NumChildren; ChildIndex++ )
138   Объявляет — TSharedRef<SWidget> Child = Children[ChildIndex].GetWidget();
139   Объявляет — FSlot* ChildSlotPtr = &Children[ChildIndex];
141   Если (Child == SNullWidget::NullWidget)
143     Записывает в Child значение ConstructChild(*ChildSlotPtr, ChildIndex)
147   Если (ChildIndex > 0)
149     Вызывает AddChildSeparatorBar(CircleRow, ChildIndex)
150     Если (LabelRow)
152       Операция — LabelRow->AddSlot() .FillWidth(1) [ SNullWidget::NullWidget ]
161   Операция — CircleRow->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Center) .AutoWidth() [ Child ]
169   Если (LabelRow)
171     Операция — LabelRow->AddSlot() .AutoWidth() [ SNew(SBox) .WidthOverride(36.0f) [ SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Fill) .Padding(-1000.0f, 0.0f) [ ChildSlotPtr->LabelContent.IsValid() ? ChildSlotPtr->LabelContent.ToSharedRef() : SNullWidget::NullWidget ] ] ]
```

<a id="sym-970503"></a>

## SSegmentedProgressBar::AddChildSeparatorBar

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 195 · function

```
void SSegmentedProgressBar::AddChildSeparatorBar(TSharedPtr<SHorizontalBox> SlotBox,int32 ChildIndex) const
```

AST · строки 195–207

```
197 Операция — SlotBox->AddSlot() .VAlign(VAlign_Top) .HAlign(HAlign_Fill) .FillWidth(1) .Padding(0.0f, (36.0f - LineSize) / 2.0f, 0.0f, 0.0f) [ SNew(SColorBlock) .Color( this, &SSegmentedProgressBar::GetSeparatorBarColor, ChildIndex ) .Size( FVector2D(32, LineSize) ) ]
```

<a id="sym-970504"></a>

## SSegmentedProgressBar::ConstructChild

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 211 · function

```
TSharedRef<SWidget> SSegmentedProgressBar::ConstructChild(const FSlot & Slot,int32 ChildIndex) const
```

AST · строки 211–283

```
213 Объявляет — TSharedRef<SOverlay> CircleOverlay = SNew(SOverlay) .ToolTipText(Slot.ToolTipText) // full circle (only shown when fully complete or cancelled) +SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image( Style.FullCircleBrush ) .ColorAndOpacity( this, &SSegmentedProgressBar::GetCircleColor, ChildIndex) .Visibility( this, &SSegmentedProgressBar::GetFullCircleVisibility, ChildIndex ) ] // outer circle +SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(36,36)) .Image( Style.OuterCircleBrush ) .ColorAndOpacity( this, &SSegmentedProgressBar::GetCircleColor, ChildIndex ) .Visibility( this, &SSegmentedProgressBar::GetOuterCircleVisibility, ChildIndex ) ] // outer busy circle +SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .DesiredSizeOverride(FVector2D(36,36)) .Image( Style.OuterCircleBusyBrush ) .ColorAndOpacity( Style.BusyColor ) .Visibility( this, &SSegmentedProgressBar::GetProgressCircleVisibility, ChildIndex ) .RenderTransform( this, &SSegmentedProgressBar::GetProgressCircleTransform, ChildIndex) .RenderTransformPivot(FVector2D(.5f,.5f)) ] // task icon +SOverlay::Slot() .VAlign(VAlign_Center) .HAlign(HAlign_Center) [ SNew(SImage) .Image(Slot.Image) .ColorAndOpacity(this, &SSegmentedProgressBar::GetIconColor, ChildIndex) .DesiredSizeOverride(FVector2D(16,16)) ] // task state overlay +SOverlay::Slot() .VAlign(VAlign_Bottom) .HAlign(HAlign_Right) [ SNew(SImage) .Image(this, &SSegmentedProgressBar::GetOverlayIcon, ChildIndex) .Visibility( this, &SSegmentedProgressBar::GetOverlayVisibility, ChildIndex) ] ;
276 Возвращает SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) [ CircleOverlay ]
```

<a id="sym-970505"></a>

## SSegmentedProgressBar::GetSeparatorBarColor

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 286 · function

```
FLinearColor SSegmentedProgressBar::GetSeparatorBarColor(int32 ChildIndex) const
```

AST · строки 286–305

```
288 Если (CachedOverallState == EState::Completed)
290   Возвращает Style.AllCompleteColor.GetSpecifiedColor()
293 Объявляет — EState State = GetChildState(ChildIndex);
294 Выбор ветви — switch (State)
296   Ветка EState::Busy
296     Возвращает Style.BusyColor.GetSpecifiedColor()
297   Ветка EState::Canceled
297     Возвращает Style.CanceledColor.GetSpecifiedColor()
298   Ветка EState::Skipped
298     Возвращает Style.SkippedColor.GetSpecifiedColor()
299   Ветка EState::Completed
299     Возвращает Style.CompleteColor.GetSpecifiedColor()
300   Ветка EState::Failed
300     Возвращает Style.CompleteColor.GetSpecifiedColor()
301   Ветка EState::Pending
301     Возвращает Style.PendingColor.GetSpecifiedColor()
304 Возвращает FSlateColor::UseForeground().GetSpecifiedColor()
```

<a id="sym-970506"></a>

## SSegmentedProgressBar::GetCircleColor

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 307 · function

```
FSlateColor SSegmentedProgressBar::GetCircleColor(int32 ChildIndex) const
```

AST · строки 307–333

```
309 Объявляет — EState State = GetChildState(ChildIndex);
313 Если (State == EState::Skipped)
315   Возвращает Style.SkippedColor
318 Если (CachedOverallState == EState::Completed)
320   Возвращает Style.AllCompleteColor
323 Выбор ветви — switch (State)
325   Ветка EState::Busy
325     Возвращает Style.PendingColor
326   Ветка EState::Canceled
326     Возвращает Style.CanceledColor
327   Ветка EState::Completed
327     Возвращает Style.CompleteColor
328   Ветка EState::Failed
328     Возвращает Style.ErrorColor
329   Ветка EState::Pending
329     Возвращает Style.PendingColor
332 Возвращает FSlateColor::UseForeground()
```

<a id="sym-970507"></a>

## SSegmentedProgressBar::GetIconColor

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 339 · function

```
FSlateColor SSegmentedProgressBar::GetIconColor(int32 ChildIndex) const
```

AST · строки 339–361

```
341 Объявляет — EState State = GetChildState(ChildIndex);
345 Если (State == EState::Skipped)
347   Возвращает FStyleColors::Hover2
350 Если (CachedOverallState == EState::Completed)
352   Возвращает FStyleColors::White
355 Если (State == EState::Canceled)
357   Возвращает FStyleColors::Hover2
360 Возвращает FStyleColors::Foreground
```

<a id="sym-970508"></a>

## SSegmentedProgressBar::GetFullCircleVisibility

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 364 · function

```
EVisibility SSegmentedProgressBar::GetFullCircleVisibility(int32 ChildIndex) const
```

AST · строки 364–373

```
366 Объявляет — EState ChildState = GetChildState(ChildIndex);
367 Если (CachedOverallState == EState::Completed || ChildState == EState::Canceled || ChildState == EState::Skipped)
369   Возвращает EVisibility::Visible
372 Возвращает EVisibility::Collapsed
```

<a id="sym-970509"></a>

## SSegmentedProgressBar::GetProgressCircleTransform

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 377 · function

```
TOptional<FSlateRenderTransform> SSegmentedProgressBar::GetProgressCircleTransform(int32 ChildIndex) const
```

AST · строки 377–387

```
379 Если (GetChildState(ChildIndex) == EState::Busy)
381   Объявляет — const float DeltaAngle = ThrobberAnimation.GetLerp()*2*PI;
382   Возвращает FSlateRenderTransform(FQuat2D(DeltaAngle))
385 Объявляет — FSlateRenderTransform Result;
386 Возвращает Result
```

<a id="sym-970510"></a>

## SSegmentedProgressBar::GetOuterCircleVisibility

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 391 · function

```
EVisibility SSegmentedProgressBar::GetOuterCircleVisibility(int32 ChildIndex) const
```

AST · строки 391–400

```
393 Объявляет — EState ChildState = GetChildState(ChildIndex);
394 Если (CachedOverallState != EState::Completed && ChildState != EState::Canceled && ChildState != EState::Skipped)
396   Возвращает EVisibility::Visible
399 Возвращает EVisibility::Collapsed
```

<a id="sym-970511"></a>

## SSegmentedProgressBar::GetProgressCircleVisibility

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 404 · function

```
EVisibility SSegmentedProgressBar::GetProgressCircleVisibility(int32 ChildIndex) const
```

AST · строки 404–412

```
406 Если (CachedOverallState != EState::Completed && GetChildState(ChildIndex) == EState::Busy)
408   Возвращает EVisibility::Visible
411 Возвращает EVisibility::Collapsed
```

<a id="sym-970512"></a>

## SSegmentedProgressBar::GetOverlayVisibility

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 417 · function

```
EVisibility SSegmentedProgressBar::GetOverlayVisibility(int32 ChildIndex) const
```

AST · строки 417–426

```
419 Объявляет — EState State = GetChildState(ChildIndex);
420 Если (State == EState::Completed || State == EState::Failed)
422   Возвращает EVisibility::Visible
425 Возвращает EVisibility::Collapsed
```

<a id="sym-970513"></a>

## SSegmentedProgressBar::GetOverlayIcon

Source/Developer/ToolWidgets/Private/SSegmentedProgressBar.cpp, строка 430 · function

```
const FSlateBrush * SSegmentedProgressBar::GetOverlayIcon(int32 ChildIndex) const
```

AST · строки 430–445

```
432 Если (CachedOverallState == EState::Completed)
434   Возвращает Style.BadgeAllCompleteBrush
437 Объявляет — EState State = GetChildState(ChildIndex);
438 Выбор ветви — switch (State)
440   Ветка EState::Completed
440     Возвращает Style.BadgeSuccessBrush
441   Ветка EState::Failed
441     Возвращает Style.BadgeErrorBrush
444 Возвращает FStyleDefaults::GetNoBrush()
```

<a id="sym-970514"></a>

## SSegmentedTimelineView::Construct

Source/Developer/ToolWidgets/Private/SSegmentedTimelineView.cpp, строка 9 · function

```
void SSegmentedTimelineView::Construct(const SSegmentedTimelineView::FArguments & InArgs)
```

AST · строки 9–15

```
11 Записывает в ViewRange значение InArgs._ViewRange
12 Записывает в FillColor значение InArgs._FillColor
13 Записывает в DesiredSize значение InArgs._DesiredSize
14 Записывает в SegmentData значение InArgs._SegmentData
```

<a id="sym-970515"></a>

## SSegmentedTimelineView::OnPaint

Source/Developer/ToolWidgets/Private/SSegmentedTimelineView.cpp, строка 17 · function

```
int32 SSegmentedTimelineView::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 17–22

```
19 Объявляет — int32 NewLayer = PaintBlock(AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
21 Возвращает FMath::Max(NewLayer, SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, NewLayer, InWidgetStyle, ShouldBeEnabled(bParentEnabled)))
```

<a id="sym-970516"></a>

## SSegmentedTimelineView::ComputeDesiredSize

Source/Developer/ToolWidgets/Private/SSegmentedTimelineView.cpp, строка 25 · function

```
FVector2D SSegmentedTimelineView::ComputeDesiredSize(float) const
```

AST · строки 25–28

```
27 Возвращает UE::Slate::FDeprecateVector2DResult(DesiredSize.Get())
```

<a id="sym-970517"></a>

## SSegmentedTimelineView::PaintBlock

Source/Developer/ToolWidgets/Private/SSegmentedTimelineView.cpp, строка 30 · function

```
int32 SSegmentedTimelineView::PaintBlock(const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 30–62

```
33 Объявляет — TRange<double> DebugTimeRange = ViewRange.Get();
34 Объявляет — FLinearColor Color = FillColor.Get();
36 Объявляет — SSimpleTimeSlider::FScrubRangeToScreen RangeToScreen(DebugTimeRange, AllottedGeometry.GetLocalSize());
37 Объявляет — FVector2f Size = AllottedGeometry.GetLocalSize();
39 Если (TSharedPtr<FSegmentData> SegmentDataPtr = SegmentData.Get())
41   Объявляет — uint32 Index = 0;
42   Объявляет — const TOptional<TArray<FLinearColor>>& OverrideColors = SegmentDataPtr->AlternatingSegmentsColors;
43   Объявляет — const bool bOverrideColorsProvided = OverrideColors.IsSet() && OverrideColors.GetValue().Num() > 0;
44   Перебор — for (const TRange<double>& SegmentRange : SegmentDataPtr->Segments)
46     Объявляет — double LowerBound = SegmentRange.HasLowerBound() ? SegmentRange.GetLowerBoundValue() : 0;
47     Объявляет — double UpperBound = SegmentRange.HasUpperBound() ? SegmentRange.GetUpperBoundValue() : Size.X;
48     Объявляет — float BoxMin = FMath::Max(0.f, RangeToScreen.InputToLocalX(LowerBound));
49     Объявляет — float BoxMax = FMath::Min(Size.X, RangeToScreen.InputToLocalX(UpperBound));
51     Объявляет — FPaintGeometry BoxGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(BoxMax - BoxMin, Size.Y - 2), FSlateLayoutTransform(FVector2f(BoxMin, 1.f)));
53     Объявляет — const FSlateBrush* Brush = FAppStyle::GetBrush("Sequencer.SectionArea.Background");
54     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, LayerId, BoxGeometry, Brush, ESlateDrawEffect::None, bOverrideColorsProvided ? OverrideColors.GetValue()[Index % OverrideColors->Num()] : Color)
55     Операция — ++Index
58   Операция — ++LayerId
61 Возвращает LayerId
```

<a id="sym-970518"></a>

## SSimpleButton::Construct

Source/Developer/ToolWidgets/Private/SSimpleButton.cpp, строка 11 · function

```
void SSimpleButton::Construct(const FArguments & InArgs)
```

AST · строки 11–43

```
13 Объявляет — const FActionButtonStyle* ActionButtonStyle = &UE::ToolWidgets::FToolWidgetsStyle::Get().GetWidgetStyle<FActionButtonStyle>("SimpleButton");
16 Объявляет — const TAttribute<const FSlateBrush*> Icon = InArgs._Icon.IsSet() ? InArgs._Icon : ActionButtonStyle->IconBrush.IsSet() ? &ActionButtonStyle->IconBrush.GetValue() : nullptr;
23 Объявляет — const TSharedRef<SWidget> ButtonContent = UE::ToolWidgets::Private::ActionButton::MakeButtonContent( ActionButtonStyle, Icon, {}, InArgs._Text, {});
31 Вызывает SButton::Construct( SButton::FArguments() .ContentPadding(ActionButtonStyle->GetButtonContentPadding()) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>(InArgs._Text.IsSet() ? "SimpleButtonLabelAndIcon" : "SimpleButton")) .IsEnabled(InArgs._IsEnabled) .ToolTipText(InArgs._ToolTipText) .HAlign(static_cast<EHorizontalAlignment>(ActionButtonStyle->HorizontalContentAlignment)) .VAlign(VAlign_Center) .OnClicked(InArgs._OnClicked) [ ButtonContent ])
```

<a id="sym-970519"></a>

## SSimpleComboButton::Construct

Source/Developer/ToolWidgets/Private/SSimpleComboButton.cpp, строка 12 · function

```
void SSimpleComboButton::Construct(const FArguments & InArgs)
```

AST · строки 12–59

```
14 Объявляет — const FActionButtonStyle* ActionButtonStyle = &UE::ToolWidgets::FToolWidgetsStyle::Get().GetWidgetStyle<FActionButtonStyle>("SimpleComboButton");
17 Объявляет — const TAttribute<const FSlateBrush*> Icon = InArgs._Icon.IsSet() ? InArgs._Icon : ActionButtonStyle->IconBrush.IsSet() ? &ActionButtonStyle->IconBrush.GetValue() : nullptr;
23 Объявляет — const bool bHasIcon = Icon.Get() || Icon.IsBound();
26 Объявляет — const TSharedRef<SWidget> ButtonContent = UE::ToolWidgets::Private::ActionButton::MakeButtonContent( ActionButtonStyle, Icon, {}, InArgs._Text, InArgs._UsesSmallText ? &FAppStyle::GetWidgetStyle<FTextBlockStyle>("SmallText") : &FAppStyle::GetWidgetStyle<FTextBlockStyle>("SmallButtonText"));
36 Объявляет — const TAttribute<FMargin> ComboButtonContentPadding = ActionButtonStyle->GetComboButtonContentPadding();
38 Вызывает SComboButton::Construct(SComboButton::FArguments() .HasDownArrow(InArgs._HasDownArrow) .ContentPadding(ComboButtonContentPadding) .ButtonStyle(bHasIcon ? &ActionButtonStyle->GetIconButtonStyle() : &ActionButtonStyle->ButtonStyle) .ComboButtonStyle(&ActionButtonStyle->ComboButtonStyle) .IsEnabled(InArgs._IsEnabled) .ToolTipText(InArgs._ToolTipText) .HAlign(static_cast<EHorizontalAlignment>(ActionButtonStyle->HorizontalContentAlignment)) .VAlign(VAlign_Center) .ButtonContent() [ ButtonContent ] .MenuContent() [ InArgs._MenuContent.Widget ] .OnGetMenuContent(InArgs._OnGetMenuContent) .OnMenuOpenChanged(InArgs._OnMenuOpenChanged) .OnComboBoxOpened(InArgs._OnComboBoxOpened) )
```

<a id="sym-970520"></a>

## SSimpleComboButton::SetMenuContentWidgetToFocus

Source/Developer/ToolWidgets/Private/SSimpleComboButton.cpp, строка 61 · function

```
void SSimpleComboButton::SetMenuContentWidgetToFocus(TWeakPtr<SWidget> InWidget)
```

Передаёт управление SComboButton::SetMenuContentWidgetToFocus с аргументами InWidget. Сам вызов записан как отдельная инструкция.

AST · строки 61–64

```
63 Вызывает SComboButton::SetMenuContentWidgetToFocus(InWidget)
```

<a id="sym-970521"></a>

## SSimpleComboButton::SetIsMenuOpen

Source/Developer/ToolWidgets/Private/SSimpleComboButton.cpp, строка 66 · function

```
void SSimpleComboButton::SetIsMenuOpen(bool bInIsOpen,bool bInIsFocused)
```

Передаёт управление SetIsOpen с аргументами bInIsOpen, bInIsFocused. Сам вызов записан как отдельная инструкция.

AST · строки 66–69

```
68 Вызывает SetIsOpen(bInIsOpen, bInIsFocused)
```

<a id="sym-970522"></a>

## SSimpleTimeSlider::Construct

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 20 · function

```
void SSimpleTimeSlider::Construct(const SSimpleTimeSlider::FArguments & InArgs)
```

AST · строки 20–49

```
22 Записывает в ScrubPosition значение InArgs._ScrubPosition
23 Записывает в ViewRange значение InArgs._ViewRange
24 Записывает в ClampRange значение InArgs._ClampRange
25 Записывает в AllowZoom значение InArgs._AllowZoom
26 Записывает в AllowPan значение InArgs._AllowPan
27 Записывает в CursorSize значение InArgs._CursorSize
28 Записывает в MirrorLabels значение InArgs._MirrorLabels
29 Записывает в OnScrubPositionChanged значение InArgs._OnScrubPositionChanged
30 Записывает в OnBeginScrubberMovement значение InArgs._OnBeginScrubberMovement
31 Записывает в OnEndScrubberMovement значение InArgs._OnEndScrubberMovement
32 Записывает в OnViewRangeChanged значение InArgs._OnViewRangeChanged
33 Записывает в OnFormatTickLabel значение InArgs._OnFormatTickLabel
34 Записывает в MinPixelsPerDisplayTick значение InArgs._MinPixelsPerDisplayTick.Get(ScrubConstants::MinPixelsPerDisplayTick)
35 Записывает в ClampRangeHighlightColor значение InArgs._ClampRangeHighlightColor
36 Записывает в ClampRangeHighlightSize значение InArgs._ClampRangeHighlightSize
37 Записывает в DesiredSize значение InArgs._DesiredSize
39 Записывает в DistanceDragged значение 0.0f
40 Записывает в bDraggingScrubber значение false
41 Записывает в bPanning значение false
44 Записывает в Clipping значение EWidgetClipping::ClipToBounds
46 Записывает в ScrubHandleUp значение FAppStyle::Get().GetBrush( TEXT( "Sequencer.Timeline.VanillaScrubHandleUp" ) )
47 Записывает в ScrubHandleDown значение FAppStyle::Get().GetBrush( TEXT( "Sequencer.Timeline.VanillaScrubHandleDown" ) )
48 Записывает в CursorBackground значение FAppStyle::Get().GetBrush("Sequencer.SectionArea.Background")
```

<a id="sym-970523"></a>

## SSimpleTimeSlider::OnPaint

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 51 · function

```
int32 SSimpleTimeSlider::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 51–56

```
53 Объявляет — int32 NewLayer = OnPaintTimeSlider( MirrorLabels.Get(), AllottedGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled );
55 Возвращает FMath::Max( NewLayer, SCompoundWidget::OnPaint(Args, AllottedGeometry, MyCullingRect, OutDrawElements, NewLayer, InWidgetStyle, ShouldBeEnabled( bParentEnabled ) ) )
```

<a id="sym-970524"></a>

## SSimpleTimeSlider::ComputeDesiredSize

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 58 · function

```
FVector2D SSimpleTimeSlider::ComputeDesiredSize(float) const
```

Возвращает результат UE::Slate::FDeprecateVector2DResult с аргументами DesiredSize. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает UE::Slate::FDeprecateVector2DResult(DesiredSize)
```

<a id="sym-970525"></a>

## GetNextSpacing

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 68 · function

```
float GetNextSpacing(uint32 CurrentStep)
```

AST · строки 68–80

```
70 Если (CurrentStep & 0x01)
73   Возвращает FMath::Pow( 10.f, 0.5f*((float)(CurrentStep-1)) + 1.f )
75 Иначе
78   Возвращает 0.5f * FMath::Pow( 10.f, 0.5f*((float)(CurrentStep)) + 1.f )
```

<a id="sym-970526"></a>

## DetermineOptimalSpacing

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 91 · function

```
float DetermineOptimalSpacing(float InPixelsPerInput,uint32 InMinTick,float InMinTickSpacing)
```

AST · строки 91–109

```
93 Если (InPixelsPerInput <= 0.0f)
94   Возвращает InMinTickSpacing
96 Объявляет — uint32 CurStep = 0;
99 Объявляет — float Spacing = InMinTickSpacing;
100 Объявляет — float MinTick = static_cast<float>(InMinTick);
102 Цикл с условием — while( Spacing * InPixelsPerInput < MinTick )
104   Записывает в Spacing значение InMinTickSpacing * GetNextSpacing( CurStep )
105   Операция — CurStep++
108 Возвращает Spacing
```

<a id="sym-970527"></a>

## SSimpleTimeSlider::DrawTicks

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 113 · function

```
void SSimpleTimeSlider::DrawTicks(FSlateWindowElementList & OutDrawElements,const struct FScrubRangeToScreen & RangeToScreen,FDrawTickArgs & InArgs) const
```

AST · строки 113–206

```
115 Объявляет — const float Spacing = DetermineOptimalSpacing( RangeToScreen.PixelsPerInput, MinPixelsPerDisplayTick, ScrubConstants::MinDisplayTickSpacing );
118 Объявляет — const int32 Divider = 10;
120 Объявляет — const int32 HalfDivider = Divider / 2;
122 Объявляет — int32 OffsetNum = FMath::FloorToInt32(RangeToScreen.ViewInput.GetLowerBoundValue() / Spacing);
124 Объявляет — FSlateFontInfo SmallLayoutFont = FCoreStyle::GetDefaultFontStyle("Regular", 8);
126 Объявляет — TArray<FVector2f> LinePoints;
127 Вызывает LinePoints.AddUninitialized(2)
129 Объявляет — double Seconds = 0;
130 Цикл с условием — while( (Seconds = static_cast<float>(OffsetNum)*Spacing) < RangeToScreen.ViewInput.GetUpperBoundValue() )
133   Объявляет — float XPos = RangeToScreen.InputToLocalX( Seconds );
134   Объявляет — uint32 AbsOffsetNum = FMath::Abs(OffsetNum);
136   Если ( AbsOffsetNum % Divider == 0 )
138     Объявляет — FVector2f Offset( XPos, InArgs.TickOffset );
139     Объявляет — FVector2f TickSize( 1.0f, InArgs.MajorTickHeight );
141     Записывает в LinePoints[0] значение FVector2f(1.0f,1.0f)
142     Записывает в LinePoints[1] значение FVector2f(TickSize)
145     Объявляет — const bool bAntiAliasLines = false;
148     Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry( TickSize, FSlateLayoutTransform(Offset) ), LinePoints, InArgs.DrawEffects, InArgs.TickColor, false )
158     Если ( !InArgs.bOnlyDrawMajorTicks )
160       Объявляет — FString FrameString = OnFormatTickLabel.IsBound() ? OnFormatTickLabel.Execute(Seconds) : (Spacing == ScrubConstants::MinDisplayTickSpacing ? FString::Printf(TEXT("%.3f"), Seconds) : FString::Printf(TEXT("%.2f"), Seconds));
165       Объявляет — const TSharedRef< FSlateFontMeasure > FontMeasureService = FSlateApplication::Get().GetRenderer()->GetFontMeasureService();
166       Объявляет — FVector2f TextSize = UE::Slate::CastToVector2f(FontMeasureService->Measure(FrameString, SmallLayoutFont));
167       Объявляет — FVector2f TextOffset( XPos-(TextSize.X*0.5f), InArgs.bMirrorLabels ? TextSize.Y : FMath::Abs( InArgs.AllottedGeometry.GetLocalSize().Y - (InArgs.MajorTickHeight+TextSize.Y) ) );
169       Вызывает FSlateDrawElement::MakeText( OutDrawElements, InArgs.StartLayer+1, InArgs.AllottedGeometry.ToPaintGeometry( TextSize, FSlateLayoutTransform(TextOffset) ), FrameString, SmallLayoutFont, InArgs.DrawEffects, InArgs.TickColor )
180   Иначе
180     Если ( !InArgs.bOnlyDrawMajorTicks )
183       Объявляет — const float MinorTickHeight = AbsOffsetNum % HalfDivider == 0 ? 7.0f : 4.0f;
185       Объявляет — FVector2f Offset(XPos, InArgs.bMirrorLabels ? 0.0f : FMath::Abs( InArgs.AllottedGeometry.GetLocalSize().Y - MinorTickHeight ) );
186       Объявляет — FVector2f TickSize(1.f, MinorTickHeight);
188       Записывает в LinePoints[0] значение FVector2f(1.0f,1.0f)
189       Записывает в LinePoints[1] значение FVector2f(TickSize)
191       Объявляет — const bool bAntiAlias = false;
193       Вызывает FSlateDrawElement::MakeLines( OutDrawElements, InArgs.StartLayer, InArgs.AllottedGeometry.ToPaintGeometry( TickSize, FSlateLayoutTransform(Offset) ), LinePoints, InArgs.DrawEffects, InArgs.TickColor, bAntiAlias )
204   Операция — ++OffsetNum
```

<a id="sym-970528"></a>

## SSimpleTimeSlider::OnPaintTimeSlider

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 208 · function

```
int32 SSimpleTimeSlider::OnPaintTimeSlider(bool bMirrorLabels,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 208–313

```
210 Объявляет — const bool bEnabled = bParentEnabled;
211 Объявляет — const ESlateDrawEffect DrawEffects = bEnabled ? ESlateDrawEffect::None : ESlateDrawEffect::DisabledEffect;
213 Объявляет — TRange<double> LocalViewRange = ViewRange.Get();
214 Объявляет — const double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
215 Объявляет — const double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
216 Объявляет — const double LocalSequenceLength = LocalViewRangeMax-LocalViewRangeMin;
218 Объявляет — FVector2f Scale = FVector2f(1.0f,1.0f);
219 Если ( LocalSequenceLength > 0.0)
221   Объявляет — FScrubRangeToScreen RangeToScreen( LocalViewRange, AllottedGeometry.GetLocalSize() );
225   Объявляет — float LeftClamp = RangeToScreen.InputToLocalX(ClampRange.Get().GetLowerBoundValue());
226   Объявляет — float RightClamp = RangeToScreen.InputToLocalX(ClampRange.Get().GetUpperBoundValue());
227   Объявляет — float Height = AllottedGeometry.GetLocalSize().Y * ClampRangeHighlightSize.Get();
229   Объявляет — FPaintGeometry RangeGeometry;
230   Если (bMirrorLabels)
232     Записывает в RangeGeometry значение AllottedGeometry.ToPaintGeometry(FVector2f(RightClamp-LeftClamp, Height), FSlateLayoutTransform(FVector2f(LeftClamp, 0)))
234   Иначе
236     Записывает в RangeGeometry значение AllottedGeometry.ToPaintGeometry(FVector2f(RightClamp-LeftClamp, AllottedGeometry.GetLocalSize().Y ), FSlateLayoutTransform(FVector2f(LeftClamp, AllottedGeometry.GetLocalSize().Y - Height)))
239   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ++LayerId, RangeGeometry, CursorBackground, DrawEffects, ClampRangeHighlightColor.Get() )
248   Объявляет — const float MajorTickHeight = 9.0f;
250   Объявляет — FDrawTickArgs Args;
251   Записывает в Args.AllottedGeometry значение AllottedGeometry
252   Записывает в Args.bMirrorLabels значение bMirrorLabels
253   Записывает в Args.bOnlyDrawMajorTicks значение false
254   Записывает в Args.TickColor значение FLinearColor::White
255   Записывает в Args.ClippingRect значение MyCullingRect
256   Записывает в Args.DrawEffects значение DrawEffects
257   Записывает в Args.StartLayer значение LayerId
258   Записывает в Args.TickOffset значение bMirrorLabels ? 0.0f : FMath::Abs( AllottedGeometry.GetLocalSize().Y - MajorTickHeight )
259   Записывает в Args.MajorTickHeight значение MajorTickHeight
261   Вызывает DrawTicks( OutDrawElements, RangeToScreen, Args )
263   Объявляет — const float HandleSize = 13.0f;
264   Объявляет — float HalfSize = FMath::TruncToFloat(HandleSize/2.0f);
267   Объявляет — const float XPos = RangeToScreen.InputToLocalX( ScrubPosition.Get() );
270   Объявляет — const float CursorHalfSize = CursorSize.Get() * 0.5f;
271   Объявляет — const int32 CursorLayer = LayerId + 2;
272   Объявляет — const float CursorHalfLength = AllottedGeometry.GetLocalSize().X * CursorHalfSize;
273   Объявляет — FPaintGeometry CursorGeometry = AllottedGeometry.ToPaintGeometry(FVector2f(2 * CursorHalfLength, AllottedGeometry.GetLocalSize().Y), FSlateLayoutTransform(FVector2f(XPos - CursorHalfLength, 0)));
275   Объявляет — FLinearColor CursorColor = InWidgetStyle.GetColorAndOpacityTint();
276   Записывает в CursorColor.A значение CursorColor.A*0.08f
277   Обновляет CursorColor.B операцией *= с 0.1f
278   Обновляет CursorColor.G операцией *= с 0.2f
279   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, CursorLayer, CursorGeometry, CursorBackground, DrawEffects, CursorColor )
291   Объявляет — const int32 ArrowLayer = LayerId + 3;
292   Объявляет — FPaintGeometry MyGeometry = AllottedGeometry.ToPaintGeometry( FVector2f( HandleSize, AllottedGeometry.GetLocalSize().Y ), FSlateLayoutTransform(FVector2f( XPos-HalfSize, 0 )) );
293   Объявляет — FLinearColor ScrubColor = InWidgetStyle.GetColorAndOpacityTint();
296   Записывает в ScrubColor.A значение ScrubColor.A*0.5f
297   Обновляет ScrubColor.B операцией *= с 0.1f
298   Обновляет ScrubColor.G операцией *= с 0.2f
299   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, ArrowLayer, MyGeometry, bMirrorLabels ? ScrubHandleUp : ScrubHandleDown, DrawEffects, ScrubColor )
309   Возвращает ArrowLayer
312 Возвращает LayerId
```

<a id="sym-970529"></a>

## SSimpleTimeSlider::OnPreviewMouseButtonDown

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 315 · function

```
FReply SSimpleTimeSlider::OnPreviewMouseButtonDown(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 315–335

```
317 Объявляет — bool bHandleLeftMouseButton = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton;
318 Объявляет — bool bHandleRightMouseButton = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && AllowPan.Get();
320 Записывает в DistanceDragged значение 0
322 Если ( bHandleLeftMouseButton )
325   Объявляет — const double NewValue = GetTimeAtCursorPosition(MyGeometry, MouseEvent);
326   Вызывает CommitScrubPosition(NewValue, /*bIsScrubbing=*/false)
327   Возвращает FReply::Handled().CaptureMouse(AsShared()).PreventThrottling()
329 Иначе
329   Если ( bHandleRightMouseButton )
331     Возвращает FReply::Handled().CaptureMouse(AsShared())
334 Возвращает FReply::Unhandled()
```

<a id="sym-970530"></a>

## SSimpleTimeSlider::OnMouseButtonUp

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 337 · function

```
FReply SSimpleTimeSlider::OnMouseButtonUp(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 337–368

```
339 Объявляет — bool bHandleLeftMouseButton = MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && HasMouseCapture();
340 Объявляет — bool bHandleRightMouseButton = MouseEvent.GetEffectingButton() == EKeys::RightMouseButton && HasMouseCapture() && AllowPan.Get();
342 Если ( bHandleRightMouseButton )
344   Если (!bPanning)
347     Возвращает FReply::Unhandled().ReleaseMouseCapture()
350   Записывает в bPanning значение false
351   Возвращает FReply::Handled().ReleaseMouseCapture()
353 Иначе
353   Если ( bHandleLeftMouseButton )
355     Если ( !bDraggingScrubber )
357       Объявляет — const double NewValue = GetTimeAtCursorPosition(MyGeometry, MouseEvent);
358       Вызывает CommitScrubPosition( NewValue, /*bIsScrubbing=*/false )
361     Записывает в bDraggingScrubber значение false
362     Вызывает OnEndScrubberMovement.ExecuteIfBound()
363     Возвращает FReply::Handled().ReleaseMouseCapture()
367 Возвращает FReply::Unhandled()
```

<a id="sym-970531"></a>

## SSimpleTimeSlider::GetTimeAtCursorPosition

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 370 · function

```
double SSimpleTimeSlider::GetTimeAtCursorPosition(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent) const
```

AST · строки 370–390

```
372 Объявляет — FScrubRangeToScreen RangeToScreen(ViewRange.Get(), MyGeometry.GetLocalSize());
373 Объявляет — FVector2f CursorPos = MyGeometry.AbsoluteToLocal(MouseEvent.GetLastScreenSpacePosition());
374 Объявляет — double NewValue = RangeToScreen.LocalXToInput(CursorPos.X);
376 Объявляет — double LocalClampMin = ClampRange.Get().GetLowerBoundValue();
377 Объявляет — double LocalClampMax = ClampRange.Get().GetUpperBoundValue();
379 Если (NewValue < LocalClampMin)
381   Записывает в NewValue значение LocalClampMin
384 Если (NewValue > LocalClampMax)
386   Записывает в NewValue значение LocalClampMax
389 Возвращает NewValue
```

<a id="sym-970532"></a>

## SSimpleTimeSlider::OnMouseMove

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 392 · function

```
FReply SSimpleTimeSlider::OnMouseMove(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 392–454

```
394 Если ( HasMouseCapture() )
396   Если (MouseEvent.IsMouseButtonDown(EKeys::RightMouseButton))
398     Если (!bPanning)
400       Обновляет DistanceDragged операцией += с FMath::Abs( MouseEvent.GetCursorDelta().X )
401       Если ( DistanceDragged > FSlateApplication::Get().GetDragTriggerDistance() )
403         Вызывает FReply::Handled().CaptureMouse(AsShared()).UseHighPrecisionMouseMovement(AsShared())
404         Записывает в SoftwareCursorPosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetLastScreenSpacePosition())
405         Записывает в bPanning значение true
408     Иначе
410       Записывает в SoftwareCursorPosition значение MyGeometry.AbsoluteToLocal(MouseEvent.GetLastScreenSpacePosition())
412       Объявляет — TRange<double> LocalViewRange = ViewRange.Get();
413       Объявляет — double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
414       Объявляет — double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
416       Объявляет — FScrubRangeToScreen ScaleInfo( LocalViewRange, MyGeometry.GetLocalSize() );
417       Объявляет — FVector2f ScreenDelta = MouseEvent.GetCursorDelta();
418       Объявляет — FVector2f InputDelta;
419       Записывает в InputDelta.X значение ScreenDelta.X/ScaleInfo.PixelsPerInput
421       Объявляет — const TRange<double> NewViewRange = TRange<double>(LocalViewRangeMin - static_cast<double>(InputDelta.X), LocalViewRangeMax - static_cast<double>(InputDelta.X));
422       Объявляет — TRange<double> LocalClampRange = ClampRange.Get();
424       Вызывает OnViewRangeChanged.ExecuteIfBound(NewViewRange)
426       Если (!ViewRange.IsBound())
429         Вызывает ViewRange.Set(NewViewRange)
433   Иначе
433     Если (MouseEvent.IsMouseButtonDown( EKeys::LeftMouseButton ))
435       Если ( !bDraggingScrubber )
437         Обновляет DistanceDragged операцией += с FMath::Abs( MouseEvent.GetCursorDelta().X )
438         Если ( DistanceDragged > 0/*FSlateApplication::Get().GetDragTriggerDistance()*/ )
440           Записывает в bDraggingScrubber значение true
441           Вызывает OnBeginScrubberMovement.ExecuteIfBound()
444       Иначе
446         Объявляет — const double NewValue = GetTimeAtCursorPosition(MyGeometry, MouseEvent);
447         Вызывает CommitScrubPosition(NewValue, /*bIsScrubbing=*/true)
450   Возвращает FReply::Handled()
453 Возвращает FReply::Unhandled()
```

<a id="sym-970533"></a>

## SSimpleTimeSlider::CommitScrubPosition

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 456 · function

```
void SSimpleTimeSlider::CommitScrubPosition(double NewValue,bool bIsScrubbing)
```

AST · строки 456–479

```
459 Если ( !ScrubPosition.IsBound() )
461   Вызывает ScrubPosition.Set( NewValue )
464 Если (!ViewRange.IsBound())
466   Объявляет — TRange<double> LocalViewRange = ViewRange.Get();
467   Объявляет — const double RangeSize = LocalViewRange.Size<double>();
468   Если (NewValue < LocalViewRange.GetLowerBoundValue())
470     Вызывает SetTimeRange(NewValue, NewValue + RangeSize)
472   Иначе
472     Если (NewValue > LocalViewRange.GetUpperBoundValue())
474       Вызывает SetTimeRange(NewValue - RangeSize, NewValue)
478 Вызывает OnScrubPositionChanged.ExecuteIfBound( NewValue, bIsScrubbing )
```

<a id="sym-970534"></a>

## SSimpleTimeSlider::SetTimeRange

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 481 · function

```
void SSimpleTimeSlider::SetTimeRange(double NewViewOutputMin,double NewViewOutputMax)
```

AST · строки 481–489

```
483 Если (!ViewRange.IsBound())
485   Вызывает ViewRange.Set(TRange<double>(NewViewOutputMin, NewViewOutputMax))
488 Вызывает OnViewRangeChanged.ExecuteIfBound(TRange<double>(NewViewOutputMin, NewViewOutputMax))
```

<a id="sym-970535"></a>

## SSimpleTimeSlider::SetClampRange

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 491 · function

```
void SSimpleTimeSlider::SetClampRange(double MinValue,double MaxValue)
```

AST · строки 491–497

```
493 Если (!ClampRange.IsBound())
495   Вызывает ClampRange.Set(TRange<double>(MinValue, MaxValue))
```

<a id="sym-970536"></a>

## SSimpleTimeSlider::OnMouseWheel

Source/Developer/ToolWidgets/Private/SSimpleTimeSlider.cpp, строка 499 · function

```
FReply SSimpleTimeSlider::OnMouseWheel(const FGeometry & MyGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 499–535

```
501 Объявляет — FReply ReturnValue = FReply::Unhandled();
503 Если ( AllowZoom.Get() && MouseEvent.GetModifierKeys().IsControlDown())
505   Объявляет — const float ZoomDelta = -0.1f * MouseEvent.GetWheelDelta();
507   Объявляет — float MouseFractionX = MyGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition()).X / MyGeometry.GetLocalSize().X;
509   Объявляет — TRange<double> LocalViewRange = ViewRange.Get();
510   Объявляет — double LocalViewRangeMax = LocalViewRange.GetUpperBoundValue();
511   Объявляет — double LocalViewRangeMin = LocalViewRange.GetLowerBoundValue();
512   Объявляет — const double OutputViewSize = LocalViewRangeMax - LocalViewRangeMin;
513   Объявляет — const double OutputChange = OutputViewSize * ZoomDelta;
515   Объявляет — double NewViewOutputMin = LocalViewRangeMin - (OutputChange * MouseFractionX);
516   Объявляет — double NewViewOutputMax = LocalViewRangeMax + (OutputChange * (1.0f - MouseFractionX));
518   Если (NewViewOutputMin < NewViewOutputMax)
520     Объявляет — double LocalClampMin = ClampRange.Get().GetLowerBoundValue();
521     Объявляет — double LocalClampMax = ClampRange.Get().GetUpperBoundValue();
523     Вызывает OnViewRangeChanged.ExecuteIfBound(TRange<double>(NewViewOutputMin, NewViewOutputMax))
524     Если ( !ViewRange.IsBound() )
527       Вызывает ViewRange.Set( TRange<double>( NewViewOutputMin, NewViewOutputMax ) )
531   Записывает в ReturnValue значение FReply::Handled()
534 Возвращает ReturnValue
```

<a id="sym-970537"></a>

## SWarningOrErrorBox::Construct

Source/Developer/ToolWidgets/Private/SWarningOrErrorBox.cpp, строка 8 · function

```
void SWarningOrErrorBox::Construct(const FArguments & InArgs)
```

AST · строки 8–47

```
10 Записывает в MessageStyle значение InArgs._MessageStyle
12 Вызывает SBorder::Construct(SBorder::FArguments() .Padding(InArgs._Padding) .ForegroundColor(FAppStyle::Get().GetSlateColor("Colors.White")) .BorderImage_Lambda([this]() { return MessageStyle.Get() == EMessageStyle::Warning ? FAppStyle::Get().GetBrush("RoundedWarning") : FAppStyle::Get().GetBrush("RoundedError"); }) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() .Padding(FMargin(0.0f, 0.0f, 16.0f, 0.0f)) [ SNew(SImage) .DesiredSizeOverride(InArgs._IconSize) .Image_Lambda([this]() { return MessageStyle.Get() == EMessageStyle::Warning ? FAppStyle::Get().GetBrush("Icons.WarningWithColor") : FAppStyle::Get().GetBrush("Icons.ErrorWithColor"); }) .ColorAndOpacity(FSlateColor::UseForeground()) ] +SHorizontalBox::Slot() .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(InArgs._Message) .ColorAndOpacity(FAppStyle::Get().GetSlateColor("Colors.White")) .AutoWrapText(InArgs._AutoWrapText) ] +SHorizontalBox::Slot() .AutoWidth() .VAlign(InArgs._ContentVAlign) .HAlign(InArgs._ContentHAlign) [ InArgs._Content.Widget ] ])
```

<a id="sym-970538"></a>

## SWarningOrErrorBox::Construct::__anon06df6f160102

Source/Developer/ToolWidgets/Private/SWarningOrErrorBox.cpp, строка 15 · function

```
SWarningOrErrorBox::Construct::__anon06df6f160102()
```

Лямбда AST · строки 15–15

```
15 Захват лямбды — [this]
15 Возвращает MessageStyle.Get() == EMessageStyle::Warning ? FAppStyle::Get().GetBrush("RoundedWarning") : FAppStyle::Get().GetBrush("RoundedError")
```

<a id="sym-970539"></a>

## SWarningOrErrorBox::Construct::__anon06df6f160202

Source/Developer/ToolWidgets/Private/SWarningOrErrorBox.cpp, строка 26 · function

```
SWarningOrErrorBox::Construct::__anon06df6f160202()
```

Лямбда AST · строки 26–26

```
26 Захват лямбды — [this]
26 Возвращает MessageStyle.Get() == EMessageStyle::Warning ? FAppStyle::Get().GetBrush("Icons.WarningWithColor") : FAppStyle::Get().GetBrush("Icons.ErrorWithColor")
```

<a id="sym-970540"></a>

## SDrawerOverlay::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 34 · function

```
SDrawerOverlay::SLATE_BEGIN_ARGS(SDrawerOverlay)
```

AST · строки 34–38

```
36 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
37 Записывает в _ShadowOffset значение FVector2f(10.0f, 20.0f)
```

<a id="sym-970541"></a>

## SDrawerOverlay::SLATE_DEFAULT_SLOT

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 39 · function

```
SDrawerOverlay::SLATE_DEFAULT_SLOT(FArguments,Content)
```

Границы Ctags · строки 39–51

```
50 Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(AnimationThrottle)
```

<a id="sym-970542"></a>

## SDrawerOverlay::Construct

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 53 · function

```
void SDrawerOverlay::Construct(const FArguments & InArgs)
```

AST · строки 53–85

```
55 Записывает в CurrentHeight значение 0
57 Записывает в ShadowOffset значение InArgs._ShadowOffset
58 Записывает в ExpanderSize значение 5.0f
60 Записывает в SplitterStyle значение &FAppStyle::Get().GetWidgetStyle<FSplitterStyle>("Splitter")
62 Записывает в MinHeight значение InArgs._MinDrawerHeight
64 Записывает в MaxHeight значение InArgs._MaxDrawerHeight
66 Записывает в TargetHeight значение FMath::Clamp(InArgs._TargetDrawerHeight, MinHeight, MaxHeight)
68 Записывает в OnTargetHeightChanged значение InArgs._OnTargetHeightChanged
70 Записывает в BackgroundBrush значение FAppStyle::Get().GetBrush("StatusBar.DrawerBackground")
71 Записывает в ShadowBrush значение FAppStyle::Get().GetBrush("StatusBar.DrawerShadow")
72 Записывает в BorderBrush значение FAppStyle::Get().GetBrush("Docking.Sidebar.Border")
74 Записывает в bIsResizeHandleHovered значение false
75 Записывает в bIsResizing значение false
77 Записывает в OnDismissComplete значение InArgs._OnDismissComplete
79 Записывает в DrawerEasingCurve значение FCurveSequence(0.0f, 0.15f, ECurveEaseFunction::QuadOut)
81 Операция — ChildSlot [ InArgs._Content.Widget ]
```

<a id="sym-970543"></a>

## SDrawerOverlay::UpdateHeightInterp

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 87 · function

```
void SDrawerOverlay::UpdateHeightInterp(float InAlpha)
```

AST · строки 87–92

```
89 Объявляет — float NewHeight = FMath::Lerp(0.0f, TargetHeight, InAlpha);
91 Вызывает SetHeight(NewHeight)
```

<a id="sym-970544"></a>

## SDrawerOverlay::SupportsKeyboardFocus

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 94 · function

```
bool SDrawerOverlay::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 94–97

```
96 Возвращает true
```

<a id="sym-970545"></a>

## SDrawerOverlay::ComputeDesiredSize

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 99 · function

```
FVector2D SDrawerOverlay::ComputeDesiredSize(float) const
```

Возвращает результат UE::Slate::FDeprecateVector2DResult с аргументами 1.0f, TargetHeight + ShadowOffset.Y. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает UE::Slate::FDeprecateVector2DResult(1.0f, TargetHeight + ShadowOffset.Y)
```

<a id="sym-970546"></a>

## SDrawerOverlay::OnArrangeChildren

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 104 · function

```
void SDrawerOverlay::OnArrangeChildren(const FGeometry & AllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 104–117

```
106 Объявляет — const EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
107 Если (ArrangedChildren.Accepts(ChildVisibility))
109   Вызывает ArrangedChildren.AddWidget( AllottedGeometry.MakeChild( ChildSlot.GetWidget(), ShadowOffset, FVector2f(AllottedGeometry.GetLocalSize().X - (ShadowOffset.X * 2), TargetHeight) ) )
```

<a id="sym-970547"></a>

## SDrawerOverlay::OnMouseButtonDown

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 119 · function

```
FReply SDrawerOverlay::OnMouseButtonDown(const FGeometry & AllottedGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 119–140

```
121 Объявляет — FReply Reply = FReply::Unhandled();
122 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
124   Объявляет — const FGeometry RenderTransformedChildGeometry = GetRenderTransformedGeometry(AllottedGeometry);
125   Объявляет — const FGeometry ResizeHandleGeometry = GetResizeHandleGeometry(AllottedGeometry);
127   Если (ResizeHandleGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition()))
129     Записывает в bIsResizing значение true
130     Записывает в InitialResizeGeometry значение ResizeHandleGeometry
131     Записывает в InitialHeightAtResize значение CurrentHeight
132     Записывает в ResizeThrottleHandle значение FSlateThrottleManager::Get().EnterResponsiveMode()
134     Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this))
138 Возвращает Reply
```

<a id="sym-970548"></a>

## SDrawerOverlay::OnMouseButtonUp

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 142 · function

```
FReply SDrawerOverlay::OnMouseButtonUp(const FGeometry & AllottedGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 142–153

```
144 Если (MouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && bIsResizing == true)
146   Записывает в bIsResizing значение false
147   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(ResizeThrottleHandle)
149   Вызывает OnTargetHeightChanged.ExecuteIfBound(TargetHeight)
150   Возвращает FReply::Handled().ReleaseMouseCapture()
152 Возвращает FReply::Unhandled()
```

<a id="sym-970549"></a>

## SDrawerOverlay::OnMouseMove

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 155 · function

```
FReply SDrawerOverlay::OnMouseMove(const FGeometry & AllottedGeometry,const FPointerEvent & MouseEvent)
```

AST · строки 155–176

```
157 Объявляет — const FGeometry ResizeHandleGeometry = GetResizeHandleGeometry(AllottedGeometry);
159 Записывает в bIsResizeHandleHovered значение ResizeHandleGeometry.IsUnderLocation(MouseEvent.GetScreenSpacePosition())
161 Если (bIsResizing && this->HasMouseCapture() && !MouseEvent.GetCursorDelta().IsZero())
163   Объявляет — const FVector2f LocalMousePos = InitialResizeGeometry.AbsoluteToLocal(MouseEvent.GetScreenSpacePosition());
164   Объявляет — const float DeltaHeight = (InitialResizeGeometry.GetLocalPositionAtCoordinates(FVector2f::ZeroVector) - LocalMousePos).Y;
166   Записывает в TargetHeight значение FMath::Clamp(InitialHeightAtResize + DeltaHeight, MinHeight, MaxHeight)
167   Вызывает SetHeight(InitialHeightAtResize + DeltaHeight)
170   Возвращает FReply::Handled()
172 Иначе
174   Возвращает FReply::Unhandled()
```

<a id="sym-970550"></a>

## SDrawerOverlay::OnMouseLeave

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 178 · function

```
void SDrawerOverlay::OnMouseLeave(const FPointerEvent & MouseEvent)
```

AST · строки 178–183

```
180 Вызывает SCompoundWidget::OnMouseLeave(MouseEvent)
182 Записывает в bIsResizeHandleHovered значение false
```

<a id="sym-970551"></a>

## SDrawerOverlay::OnCursorQuery

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 185 · function

```
FCursorReply SDrawerOverlay::OnCursorQuery(const FGeometry & MyGeometry,const FPointerEvent & CursorEvent) const
```

AST · строки 185–188

```
187 Возвращает bIsResizing || bIsResizeHandleHovered ? FCursorReply::Cursor(EMouseCursor::ResizeUpDown) : FCursorReply::Unhandled()
```

<a id="sym-970552"></a>

## SDrawerOverlay::OnPaint

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 190 · function

```
int32 SDrawerOverlay::OnPaint(const FPaintArgs & Args,const FGeometry & AllottedGeometry,const FSlateRect & MyCullingRect,FSlateWindowElementList & OutDrawElements,int32 LayerId,const FWidgetStyle & InWidgetStyle,bool bParentEnabled) const
```

AST · строки 190–250

```
192 Объявляет — static FSlateColor ShadowColor = FAppStyle::Get().GetSlateColor("Colors.Foldout");
194 Объявляет — const FGeometry RenderTransformedChildGeometry = GetRenderTransformedGeometry(AllottedGeometry);
195 Объявляет — const FGeometry ResizeHandleGeometry = GetResizeHandleGeometry(AllottedGeometry);
198 Если (bIsResizing || bIsResizeHandleHovered)
200   Объявляет — const FSlateBrush* SplitterBrush = &SplitterStyle->HandleHighlightBrush;
201   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, ResizeHandleGeometry.ToPaintGeometry(), SplitterBrush, ESlateDrawEffect::None, SplitterBrush->GetTint(InWidgetStyle))
211 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, RenderTransformedChildGeometry.ToPaintGeometry(), ShadowBrush, ESlateDrawEffect::None, ShadowBrush->GetTint(InWidgetStyle))
220 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, LayerId, RenderTransformedChildGeometry.ToPaintGeometry( FVector2f(AllottedGeometry.GetLocalSize().X - (ShadowOffset.X * 2), TargetHeight), FSlateLayoutTransform(ShadowOffset) ), BackgroundBrush, ESlateDrawEffect::None, BackgroundBrush->GetTint(InWidgetStyle))
228 Объявляет — int32 OutLayerId = SCompoundWidget::OnPaint(Args, RenderTransformedChildGeometry, MyCullingRect, OutDrawElements, LayerId, InWidgetStyle, bParentEnabled);
231 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, OutLayerId, AllottedGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.GetLocalSize().X, ShadowOffset.Y), FSlateLayoutTransform(FVector2f(0.0f, AllottedGeometry.GetLocalSize().Y - ShadowOffset.Y))), ShadowBrush, ESlateDrawEffect::None, ShadowBrush->GetTint(InWidgetStyle))
240 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, OutLayerId+1, RenderTransformedChildGeometry.ToPaintGeometry(FVector2f(AllottedGeometry.GetLocalSize().X - (ShadowOffset.X * 2), TargetHeight), FSlateLayoutTransform(ShadowOffset)), BorderBrush, ESlateDrawEffect::None, BorderBrush->GetTint(InWidgetStyle))
248 Возвращает OutLayerId+1
```

<a id="sym-970553"></a>

## SDrawerOverlay::Open

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 252 · function

```
void SDrawerOverlay::Open()
```

AST · строки 252–261

```
254 Вызывает DrawerEasingCurve.Play(AsShared(), false, DrawerEasingCurve.IsPlaying() ? DrawerEasingCurve.GetSequenceTime() : 0.0f, false)
256 Если (!DrawerOpenCloseTimer.IsValid())
258   Записывает в AnimationThrottle значение FSlateThrottleManager::Get().EnterResponsiveMode()
259   Записывает в DrawerOpenCloseTimer значение RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SDrawerOverlay::UpdateDrawerAnimation))
```

<a id="sym-970554"></a>

## SDrawerOverlay::Dismiss

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 263 · function

```
void SDrawerOverlay::Dismiss()
```

AST · строки 263–275

```
265 Если (DrawerEasingCurve.IsForward())
267   Вызывает DrawerEasingCurve.Reverse()
270 Если (!DrawerOpenCloseTimer.IsValid())
272   Записывает в AnimationThrottle значение FSlateThrottleManager::Get().EnterResponsiveMode()
273   Записывает в DrawerOpenCloseTimer значение RegisterActiveTimer(0.0f, FWidgetActiveTimerDelegate::CreateSP(this, &SDrawerOverlay::UpdateDrawerAnimation))
```

<a id="sym-970555"></a>

## SDrawerOverlay::GetRenderTransformedGeometry

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 277 · function

```
FGeometry SDrawerOverlay::GetRenderTransformedGeometry(const FGeometry & AllottedGeometry) const
```

AST · строки 277–280

```
279 Возвращает AllottedGeometry.MakeChild(FSlateRenderTransform(FVector2f(0.0f, TargetHeight - CurrentHeight)))
```

<a id="sym-970556"></a>

## SDrawerOverlay::GetResizeHandleGeometry

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 282 · function

```
FGeometry SDrawerOverlay::GetResizeHandleGeometry(const FGeometry & AllottedGeometry) const
```

AST · строки 282–288

```
284 Возвращает GetRenderTransformedGeometry(AllottedGeometry).MakeChild( FVector2f(AllottedGeometry.GetLocalSize().X-ShadowOffset.X*2.f, ExpanderSize), FSlateLayoutTransform(ShadowOffset - FVector2f(0.0f, ExpanderSize)) )
```

<a id="sym-970557"></a>

## SDrawerOverlay::SetHeight

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 290 · function

```
void SDrawerOverlay::SetHeight(float NewHeight)
```

AST · строки 290–293

```
292 Записывает в CurrentHeight значение FMath::Clamp(NewHeight, MinHeight, TargetHeight)
```

<a id="sym-970558"></a>

## SDrawerOverlay::UpdateDrawerAnimation

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 295 · function

```
EActiveTimerReturnType SDrawerOverlay::UpdateDrawerAnimation(double CurrentTime,float DeltaTime)
```

AST · строки 295–312

```
297 Вызывает UpdateHeightInterp(DrawerEasingCurve.GetLerp())
299 Если (!DrawerEasingCurve.IsPlaying())
301   Если (DrawerEasingCurve.IsAtStart())
303     Вызывает OnDismissComplete.ExecuteIfBound()
306   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(AnimationThrottle)
307   Вызывает DrawerOpenCloseTimer.Reset()
308   Возвращает EActiveTimerReturnType::Stop
311 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-970559"></a>

## SWidgetDrawer::~SWidgetDrawer

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 338 · function

```
SWidgetDrawer::~SWidgetDrawer()
```

Передаёт управление CloseDrawerImmediately без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 338–342

```
341 Вызывает CloseDrawerImmediately()
```

<a id="sym-970560"></a>

## SWidgetDrawer::Construct

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 344 · function

```
void SWidgetDrawer::Construct(const FArguments & InArgs,FName InStatusBarName)
```

AST · строки 344–356

```
346 Записывает в DrawerName значение InStatusBarName
348 Вызывает FSlateApplication::Get().OnFocusChanging().AddSP(this, &SWidgetDrawer::OnGlobalFocusChanging)
349 Вызывает FGlobalTabmanager::Get()->OnActiveTabChanged_Subscribe(FOnActiveTabChanged::FDelegate::CreateSP(this, &SWidgetDrawer::OnActiveTabChanged))
350 Вызывает FGlobalTabmanager::Get()->OnTabForegrounded_Subscribe(FOnActiveTabChanged::FDelegate::CreateSP(this, &SWidgetDrawer::OnActiveTabChanged))
352 Операция — ChildSlot [ SAssignNew(DrawerBox, SHorizontalBox) ]
```

<a id="sym-970561"></a>

## SWidgetDrawer::OnGlobalFocusChanging

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 358 · function

```
void SWidgetDrawer::OnGlobalFocusChanging(const FFocusEvent & FocusEvent,const FWeakWidgetPath & OldFocusedWidgetPath,const TSharedPtr<SWidget> & OldFocusedWidget,const FWidgetPath & NewFocusedWidgetPath,const TSharedPtr<SWidget> & NewFocusedWidget)
```

AST · строки 358–410

```
361 Объявляет — static bool bIsRentrant = false;
363 Если (!bIsRentrant)
365   Объявляет — TGuardValue<bool> RentrancyGuard(bIsRentrant, true);
367   Объявляет — TSharedRef<SWidget> ThisWidget = AsShared();
369   Объявляет — TSharedPtr<SWidget> ActiveDrawerOverlayContent;
370   Если (OpenedDrawer.IsValid())
372     Записывает в ActiveDrawerOverlayContent значение OpenedDrawer.DrawerOverlay
375   Объявляет — bool bShouldDismiss = false;
378   Объявляет — bool bDrawerInPath = NewFocusedWidgetPath.ContainsWidget(ActiveDrawerOverlayContent.Get()) || NewFocusedWidgetPath.ContainsWidget(this) || NewFocusedWidgetPath.Widgets.Num() == 0;
383   Если (!GIsSlowTask && !bDrawerInPath && !FSlateApplication::Get().GetActiveModalWindow().IsValid() && ActiveDrawerOverlayContent.IsValid())
385     Если (TSharedPtr<SWidget> MenuHost = FSlateApplication::Get().GetMenuHostWidget())
387       Объявляет — FWidgetPath MenuHostPath;
390       Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(MenuHost.ToSharedRef(), MenuHostPath, EVisibility::Visible)
391       Если (!MenuHostPath.ContainsWidget(ActiveDrawerOverlayContent.Get()))
393         Записывает в bShouldDismiss значение true
399     Иначе
399       Если (FocusEvent.GetCause() != EFocusCause::WindowActivate)
401         Записывает в bShouldDismiss значение true
405   Если (bShouldDismiss)
407     Вызывает DismissDrawer(NewFocusedWidget)
```

<a id="sym-970562"></a>

## SWidgetDrawer::OnActiveTabChanged

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 412 · function

```
void SWidgetDrawer::OnActiveTabChanged(TSharedPtr<SDockTab> PreviouslyActive,TSharedPtr<SDockTab> NewlyActivated)
```

AST · строки 412–433

```
414 Объявляет — bool bShouldRemoveDrawer = false;
415 Если (NewlyActivated)
417   Если (NewlyActivated->GetTabRole() == ETabRole::MajorTab)
420     Записывает в bShouldRemoveDrawer значение true
422   Иначе
422     Если (PreviouslyActive && PreviouslyActive->GetTabManagerPtr() != NewlyActivated->GetTabManagerPtr())
425       Записывает в bShouldRemoveDrawer значение true
429 Если (bShouldRemoveDrawer)
431   Вызывает CloseDrawerImmediately()
```

<a id="sym-970563"></a>

## SWidgetDrawer::MakeStatusBarDrawerButton

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 435 · function

```
TSharedRef<SWidget> SWidgetDrawer::MakeStatusBarDrawerButton(const FWidgetDrawerConfig & Drawer)
```

AST · строки 435–524

```
437 Объявляет — const FName DrawerId = Drawer.UniqueId;
439 Объявляет — const FSlateBrush* StatusBarBackground = FAppStyle::Get().GetBrush("Brushes.Panel");
441 Объявляет — TSharedRef<SWidget> DrawerButton = SNew(SBorder) .Padding(FMargin(2.0f, 0.0f)) .BorderImage(StatusBarBackground) .Visibility(EVisibility::SelfHitTestInvisible) .VAlign(VAlign_Center) [ SNew(SButton) .IsFocusable(false) .ButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>("StatusBar.StatusBarButton")) .OnClicked(this, &SWidgetDrawer::OnDrawerButtonClicked, DrawerId) .ToolTipText(Drawer.ToolTipText) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .Padding(2.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(Drawer.Icon) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(2.0f) [ SNew(STextBlock) .TextStyle(&FAppStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText")) .Text(Drawer.ButtonText) ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ Drawer.CustomButtonWidgets ] ] ];
484 Если (Drawer.CustomWidget)
486   Объявляет — auto IsCustomWidgetBorderVisible = [CustomWidgetWeak = Drawer.CustomWidget.ToWeakPtr()]() { if (TSharedPtr<SWidget> CustomWidget = CustomWidgetWeak.Pin()) { FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes(*CustomWidget, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidationIfConstructed); if (CustomWidget->GetVisibility() == EVisibility::Collapsed) { return EVisibility::Collapsed; } } return EVisibility::SelfHitTestInvisible; };
499   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() [ DrawerButton ] + SHorizontalBox::Slot() .Padding(2.0f, 0.0f, 0.0f, 0.0f) [ SNew(SBorder) .Padding(FMargin(2.0f, 0.0f)) .BorderImage(StatusBarBackground) .Visibility(MakeAttributeLambda(IsCustomWidgetBorderVisible)) .VAlign(VAlign_Center) [ Drawer.CustomWidget.ToSharedRef() ] ]
520 Иначе
522   Возвращает DrawerButton
```

<a id="sym-970564"></a>

## SWidgetDrawer::MakeStatusBarDrawerButton::__anond3420b750102

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 487 · function

```
SWidgetDrawer::MakeStatusBarDrawerButton::__anond3420b750102()
```

Лямбда AST · строки 487–497

```
486 Захват лямбды — [CustomWidgetWeak = Drawer.CustomWidget.ToWeakPtr()]
488 Если (TSharedPtr<SWidget> CustomWidget = CustomWidgetWeak.Pin())
490   Вызывает FSlateAttributeMetaData::UpdateOnlyVisibilityAttributes(*CustomWidget, FSlateAttributeMetaData::EInvalidationPermission::AllowInvalidationIfConstructed)
491   Если (CustomWidget->GetVisibility() == EVisibility::Collapsed)
493     Возвращает EVisibility::Collapsed
496 Возвращает EVisibility::SelfHitTestInvisible
```

<a id="sym-970565"></a>

## SWidgetDrawer::IsDrawerOpened

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 526 · function

```
bool SWidgetDrawer::IsDrawerOpened(const FName DrawerId) const
```

AST · строки 526–529

```
528 Возвращает OpenedDrawer == DrawerId ? true : false
```

<a id="sym-970566"></a>

## SWidgetDrawer::IsAnyOtherDrawerOpened

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 531 · function

```
bool SWidgetDrawer::IsAnyOtherDrawerOpened(const FName DrawerId) const
```

AST · строки 531–534

```
533 Возвращает OpenedDrawer.IsValid() && OpenedDrawer.DrawerId != DrawerId ? true : false
```

<a id="sym-970567"></a>

## SWidgetDrawer::GetSerializableName

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 536 · function

```
FString SWidgetDrawer::GetSerializableName() const
```

Возвращает результат DrawerName.GetPlainNameString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 536–539

```
538 Возвращает DrawerName.GetPlainNameString()
```

<a id="sym-970568"></a>

## SWidgetDrawer::OnDrawerButtonClicked

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 541 · function

```
FReply SWidgetDrawer::OnDrawerButtonClicked(const FName DrawerId)
```

AST · строки 541–553

```
543 Если (!IsDrawerOpened(DrawerId))
545   Вызывает OpenDrawer(DrawerId)
547 Иначе
549   Вызывает DismissDrawer(nullptr)
552 Возвращает FReply::Handled()
```

<a id="sym-970569"></a>

## SWidgetDrawer::OnDrawerHeightChanged

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 555 · function

```
void SWidgetDrawer::OnDrawerHeightChanged(float TargetHeight)
```

AST · строки 555–563

```
557 Если (TSharedPtr<SWindow> MyWindow = OpenedDrawer.WindowWithOverlayContent.Pin())
560   Объявляет — const float TargetDrawerHeightPct = TargetHeight / (MyWindow->GetSizeInScreen().Y / MyWindow->GetDPIScaleFactor());
561   Вызывает GConfig->SetFloat(TEXT("DrawerSizes"), *(GetSerializableName() + TEXT(".") + OpenedDrawer.DrawerId.ToString()), TargetDrawerHeightPct, GEditorSettingsIni)
```

<a id="sym-970570"></a>

## SWidgetDrawer::CloseDrawerImmediatelyInternal

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 565 · function

```
void SWidgetDrawer::CloseDrawerImmediatelyInternal(const FOpenDrawerData & Data)
```

AST · строки 565–577

```
567 Если (Data.IsValid())
569   Объявляет — TSharedRef<SWidget> DrawerOverlayContent = Data.DrawerOverlay.ToSharedRef();
572   Если (TSharedPtr<SWindow> Window = Data.WindowWithOverlayContent.Pin())
574     Вызывает Window->RemoveOverlaySlot(DrawerOverlayContent)
```

<a id="sym-970571"></a>

## SWidgetDrawer::RegisterDrawer

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 579 · function

```
void SWidgetDrawer::RegisterDrawer(FWidgetDrawerConfig && Drawer,int32 SlotIndex)
```

AST · строки 579–605

```
581 Объявляет — const int32 NumDrawers = RegisteredDrawers.Num();
582 Вызывает RegisteredDrawers.AddUnique(Drawer)
584 Если (RegisteredDrawers.Num() > NumDrawers)
586   Объявляет — TSharedRef<SWidget> Content = SNew(SBox) .Padding(1.0f, 0.0f) .Visibility_Lambda([Delegate = Drawer.GetDrawerButtonVisibilityDelegate, Name = Drawer.UniqueId]() { return Delegate.IsBound() ? Delegate.Execute(Name) : EVisibility::Visible; } ) [ MakeStatusBarDrawerButton(Drawer) ];
597   Вызывает DrawerIdToContentWidget.Add(Drawer.UniqueId, Content)
599   Операция — DrawerBox->InsertSlot(SlotIndex) .AutoWidth() [ Content ]
```

<a id="sym-970572"></a>

## SWidgetDrawer::RegisterDrawer::__anond3420b750202

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 589 · function

```
SWidgetDrawer::RegisterDrawer::__anond3420b750202()
```

Лямбда AST · строки 589–591

```
588 Захват лямбды — [Delegate = Drawer.GetDrawerButtonVisibilityDelegate, Name = Drawer.UniqueId]
590 Возвращает Delegate.IsBound() ? Delegate.Execute(Name) : EVisibility::Visible
```

<a id="sym-970573"></a>

## SWidgetDrawer::UnregisterDrawer

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 607 · function

```
void SWidgetDrawer::UnregisterDrawer(FName DrawerId)
```

AST · строки 607–623

```
609 Если (IsDrawerOpened(DrawerId))
611   Вызывает CloseDrawerImmediately(DrawerId)
614 Вызывает RegisteredDrawers.Remove(DrawerId)
616 Объявляет — TWeakPtr<SWidget> ContentWidgetWeak;
617 Вызывает DrawerIdToContentWidget.RemoveAndCopyValue(DrawerId, ContentWidgetWeak)
619 Если (TSharedPtr<SWidget> ContentWidget = ContentWidgetWeak.Pin())
621   Вызывает DrawerBox->RemoveSlot(ContentWidget.ToSharedRef())
```

<a id="sym-970574"></a>

## SWidgetDrawer::OpenDrawer

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 625 · function

```
void SWidgetDrawer::OpenDrawer(const FName DrawerId)
```

AST · строки 625–685

```
628 Если (OpenedDrawer.DrawerId != DrawerId && DismissingDrawers.IndexOfByKey(DrawerId) == INDEX_NONE)
630   Вызывает DismissDrawer(nullptr)
632   Объявляет — FWidgetDrawerConfig* DrawerData = RegisteredDrawers.FindByKey(DrawerId);
634   Если (DrawerData)
636     Объявляет — TSharedRef<SWidgetDrawer> ThisStatusBar = SharedThis(this);
638     Объявляет — TSharedPtr<SWindow> MyWindow = FSlateApplication::Get().FindWidgetWindow(AsShared());
641     Если (MyWindow == nullptr)
643       Завершает вызов без значения
646     Объявляет — const float MaxDrawerHeight = MyWindow->GetSizeInScreen().Y * 0.90f;
648     Объявляет — float TargetDrawerHeightPct = .33f;
649     Вызывает GConfig->GetFloat(TEXT("DrawerSizes"), *(GetSerializableName()+TEXT(".")+DrawerData->UniqueId.ToString()), TargetDrawerHeightPct, GEditorSettingsIni)
651     Объявляет — float TargetDrawerHeight = (MyWindow->GetSizeInScreen().Y * TargetDrawerHeightPct) / MyWindow->GetDPIScaleFactor();
653     Объявляет — const float MinDrawerHeight = GetTickSpaceGeometry().GetLocalSize().Y + MyWindow->GetWindowBorderSize().Bottom;
655     Объявляет — FOpenDrawerData NewlyOpenedDrawer;
657     Операция — MyWindow->AddOverlaySlot() .VAlign(VAlign_Bottom) .Padding(FMargin(10.0f, 20.0f, 10.0f, MinDrawerHeight)) [ SAssignNew(NewlyOpenedDrawer.DrawerOverlay, SDrawerOverlay) .MinDrawerHeight(MinDrawerHeight) .TargetDrawerHeight(TargetDrawerHeight) .MaxDrawerHeight(MaxDrawerHeight) .OnDismissComplete_Lambda( [DrawerId, this]() { CloseDrawerImmediately(DrawerId); }) .OnTargetHeightChanged(this, &SWidgetDrawer::OnDrawerHeightChanged) [ DrawerData->GetDrawerContentDelegate.Execute() ] ]
676     Записывает в NewlyOpenedDrawer.WindowWithOverlayContent значение MyWindow
677     Записывает в NewlyOpenedDrawer.DrawerId значение DrawerId
678     Вызывает NewlyOpenedDrawer.DrawerOverlay->Open()
680     Записывает в OpenedDrawer значение MoveTemp(NewlyOpenedDrawer)
682     Вызывает DrawerData->OnDrawerOpenedDelegate.ExecuteIfBound(ThisStatusBar->DrawerName)
```

<a id="sym-970575"></a>

## SWidgetDrawer::OpenDrawer::__anond3420b750302

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 667 · function

```
SWidgetDrawer::OpenDrawer::__anond3420b750302()
```

Лямбда AST · строки 667–669

```
666 Захват лямбды — [DrawerId, this]
668 Вызывает CloseDrawerImmediately(DrawerId)
```

<a id="sym-970576"></a>

## SWidgetDrawer::DismissDrawer

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 687 · function

```
bool SWidgetDrawer::DismissDrawer(const TSharedPtr<SWidget> & NewlyFocusedWidget)
```

AST · строки 687–704

```
689 Объявляет — bool bWasDismissed = false;
690 Если (OpenedDrawer.IsValid())
692   Объявляет — FWidgetDrawerConfig* Drawer = RegisteredDrawers.FindByKey(OpenedDrawer.DrawerId);
694   Вызывает OpenedDrawer.DrawerOverlay->Dismiss()
695   Вызывает DismissingDrawers.Add(MoveTemp(OpenedDrawer))
697   Записывает в OpenedDrawer значение FOpenDrawerData()
699   Вызывает Drawer->OnDrawerDismissedDelegate.ExecuteIfBound(NewlyFocusedWidget)
700   Записывает в bWasDismissed значение true
703 Возвращает bWasDismissed
```

<a id="sym-970577"></a>

## SWidgetDrawer::CloseDrawerImmediately

Source/Developer/ToolWidgets/Private/SWidgetDrawer.cpp, строка 706 · function

```
void SWidgetDrawer::CloseDrawerImmediately(FName DrawerId)
```

AST · строки 706–736

```
709 Если (DrawerId.IsNone())
711   Перебор — for (const FOpenDrawerData& Data : DismissingDrawers)
713     Вызывает CloseDrawerImmediatelyInternal(Data)
716   Вызывает DismissingDrawers.Empty()
718   Вызывает CloseDrawerImmediatelyInternal(OpenedDrawer)
720   Записывает в OpenedDrawer значение FOpenDrawerData()
722 Иначе
724   Объявляет — int32 Index = DismissingDrawers.IndexOfByKey(DrawerId);
725   Если (Index != INDEX_NONE)
727     Вызывает CloseDrawerImmediatelyInternal(DismissingDrawers[Index])
728     Вызывает DismissingDrawers.RemoveAtSwap(Index)
730   Иначе
730     Если (OpenedDrawer == DrawerId)
732       Вызывает CloseDrawerImmediatelyInternal(OpenedDrawer)
733       Записывает в OpenedDrawer значение FOpenDrawerData()
```

<a id="sym-970578"></a>

## SSidebar::~SSidebar

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 21 · function

```
SSidebar::~SSidebar()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-970579"></a>

## SSidebar::Construct

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 25 · function

```
void SSidebar::Construct(const FArguments & InArgs,const TSharedRef<SSidebarContainer> & InContainerWidget)
```

AST · строки 25–63

```
27 Записывает в ContainerWidgetWeak значение InContainerWidget
29 Записывает в TabLocation значение InArgs._TabLocation
30 Записывает в InContainerWidget->SidebarSizePercent значение InArgs._InitialDrawerSize
31 Записывает в OnGetContent значение InArgs._OnGetContent
32 Записывает в bHideWhenAllDocked значение InArgs._HideWhenAllDocked
33 Записывает в bAlwaysUseMaxButtonSize значение InArgs._AlwaysUseMaxButtonSize
34 Записывает в bDisablePin значение InArgs._DisablePin
35 Записывает в bDisableDock значение InArgs._DisableDock
36 Записывает в OnStateChanged значение InArgs._OnStateChanged
38 Вызывает check(OnGetContent.IsBound())
40 Вызывает SetVisibility(EVisibility::Visible)
42 Операция — ChildSlot [ SNew(SBox) .Padding(FMargin( TabLocation == ESidebarTabLocation::Right ? 2.f : 0.f, TabLocation == ESidebarTabLocation::Bottom ? 2.f : 0.f, TabLocation == ESidebarTabLocation::Left ? 2.f : 0.f, TabLocation == ESidebarTabLocation::Top ? 2.f : 0.f)) .Visibility(this, &SSidebar::GetSidebarVisibility) [ SNew(SBorder) .Padding(0.f) .BorderImage(FAppStyle::Get().GetBrush(TEXT("Docking.Sidebar.Background"))) [ SAssignNew(TabButtonContainer, SScrollBox) .Orientation(IsHorizontal() ? Orient_Horizontal : Orient_Vertical) .ScrollBarAlwaysVisible(false) .ScrollBarVisibility(EVisibility::Collapsed) ] ] ]
```

<a id="sym-970580"></a>

## SSidebar::RegisterDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 65 · function

```
bool SSidebar::RegisterDrawer(FSidebarDrawerConfig && InDrawerConfig)
```

AST · строки 65–117

```
67 Если (ContainsDrawer(InDrawerConfig.UniqueId))
69   Возвращает false
72 Объявляет — const TSharedRef<FSidebarDrawer> NewDrawer = MakeShared<FSidebarDrawer>(MoveTemp(InDrawerConfig));
73 Записывает в NewDrawer->State значение InDrawerConfig.InitialState
74 Записывает в NewDrawer->bDisablePin значение bDisablePin
75 Записывает в NewDrawer->bDisableDock значение bDisableDock
76 Записывает в NewDrawer->ContentWidget значение NewDrawer->Config.OverrideContentWidget.IsValid() ? NewDrawer->Config.OverrideContentWidget : SNew(SSidebarDrawerContent, NewDrawer)
79 Вызывает Drawers.Add(NewDrawer)
81 Вызывает Drawers.Sort([](const TSharedRef<FSidebarDrawer>& InA, const TSharedRef<FSidebarDrawer>& InB) -> bool { if (InA->Config.SortOrder == InB->Config.SortOrder) { return InA->Config.ButtonText.Get(FText()) .CompareTo(InB->Config.ButtonText.Get(FText())) < 0; } return InA->Config.SortOrder < InB->Config.SortOrder; })
91 Вызывает RecreateDrawerWidgets()
93 Объявляет — const FName DrawerId = NewDrawer->GetUniqueId();
95 Если (NewDrawer->State.bIsPinned)
97   Вызывает UndockAllDrawers()
98   Вызывает SetDrawerPinned(DrawerId, true)
100 Иначе
100   Если (NewDrawer->State.bIsDocked)
102     Вызывает SetDrawerDocked(DrawerId, true)
105 Объявляет — TSharedPtr<SSidebarContainer> ContainerWidget = ContainerWidgetWeak.Pin();
106 Если (ensure(ContainerWidget.IsValid()))
108   Вызывает ContainerWidget->UpdateDrawerTabAppearance()
111 Если (bHideWhenAllDocked && !AreAllDrawersDocked())
113   Вызывает SetVisibility(EVisibility::Visible)
116 Возвращает true
```

<a id="sym-970581"></a>

## SSidebar::RegisterDrawer::__anon7bd65d6f0102

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 82 · function

```
bool SSidebar::RegisterDrawer::__anon7bd65d6f0102(const TSharedRef<FSidebarDrawer>& InA, const TSharedRef<FSidebarDrawer>& InB)
```

Лямбда AST · строки 82–89

```
81 Захват лямбды — []
83 Если (InA->Config.SortOrder == InB->Config.SortOrder)
85   Возвращает InA->Config.ButtonText.Get(FText()) .CompareTo(InB->Config.ButtonText.Get(FText())) < 0
88 Возвращает InA->Config.SortOrder < InB->Config.SortOrder
```

<a id="sym-970582"></a>

## SSidebar::UnregisterDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 119 · function

```
bool SSidebar::UnregisterDrawer(const FName InDrawerId)
```

AST · строки 119–159

```
121 Объявляет — TSharedPtr<SSidebarContainer> ContainerWidget = ContainerWidgetWeak.Pin();
122 Если (ensure(ContainerWidget.IsValid()) && IsDrawerOpened(InDrawerId))
124   Вызывает ContainerWidget->CloseAllDrawerWidgets(false)
127 Объявляет — const int32 IndexToRemove = Drawers.IndexOfByPredicate( [InDrawerId](const TSharedRef<FSidebarDrawer>& InDrawer) { return InDrawerId == InDrawer->GetUniqueId(); });
132 Если (IndexToRemove == INDEX_NONE)
134   Возвращает false
137 Вызывает RemoveDrawer(Drawers[IndexToRemove])
139 Если (ContainerWidget.IsValid())
141   Вызывает ContainerWidget->SummonPinnedTabIfNothingOpened()
147 Вызывает SetDrawerPinned(InDrawerId, false)
149 Если (Drawers.Num() == 0)
151   Вызывает SetVisibility(EVisibility::Collapsed)
153 Иначе
153   Если (ContainerWidget.IsValid())
155     Вызывает ContainerWidget->UpdateDrawerTabAppearance()
158 Возвращает true
```

<a id="sym-970583"></a>

## SSidebar::UnregisterDrawer::__anon7bd65d6f0202

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 129 · function

```
SSidebar::UnregisterDrawer::__anon7bd65d6f0202(const TSharedRef<FSidebarDrawer>& InDrawer)
```

Лямбда AST · строки 129–131

```
128 Захват лямбды — [InDrawerId]
130 Возвращает InDrawerId == InDrawer->GetUniqueId()
```

<a id="sym-970584"></a>

## SSidebar::ContainsDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 161 · function

```
bool SSidebar::ContainsDrawer(const FName InDrawerId) const
```

AST · строки 161–164

```
163 Возвращает FindDrawer(InDrawerId).IsValid()
```

<a id="sym-970585"></a>

## SSidebar::GetDrawerCount

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 166 · function

```
int32 SSidebar::GetDrawerCount() const
```

Возвращает результат Drawers.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 166–169

```
168 Возвращает Drawers.Num()
```

<a id="sym-970586"></a>

## SSidebar::GetSidebarVisibility

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 171 · function

```
EVisibility SSidebar::GetSidebarVisibility() const
```

AST · строки 171–183

```
175 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : Drawers)
177   Если (Drawer->ContentSections.Num() > 0)
179     Возвращает EVisibility::Visible
182 Возвращает EVisibility::Collapsed
```

<a id="sym-970587"></a>

## SSidebar::RecreateDrawerWidgets

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 185 · function

```
void SSidebar::RecreateDrawerWidgets()
```

AST · строки 185–210

```
187 Вызывает TabButtonContainer->ClearChildren()
189 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : Drawers)
191   Объявляет — const TWeakPtr<FSidebarDrawer> WeakDrawer = Drawer;
193   Операция — TabButtonContainer->AddSlot() [ SAssignNew(Drawer->ButtonWidget, SSidebarButton, Drawer, GetTabLocation()) .Visibility_Lambda([WeakDrawer]() { return WeakDrawer.IsValid() && WeakDrawer.Pin()->ContentSections.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) .MinButtonSize(bAlwaysUseMaxButtonSize ? MaxTabButtonSize : MinTabButtonSize) .MaxButtonSize(MaxTabButtonSize) .ButtonThickness(TabButtonThickness) .OnPressed(this, &SSidebar::OnTabDrawerButtonPressed) .OnPinToggled(this, &SSidebar::OnDrawerTabPinToggled) .OnDockToggled(this, &SSidebar::OnDrawerTabDockToggled) .OnGetContextMenuContent(this, &SSidebar::OnGetTabDrawerContextMenuWidget, Drawer) ]
```

<a id="sym-970588"></a>

## SSidebar::RecreateDrawerWidgets::__anon7bd65d6f0302

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 197 · function

```
SSidebar::RecreateDrawerWidgets::__anon7bd65d6f0302()
```

Лямбда AST · строки 197–200

```
196 Захват лямбды — [WeakDrawer]
198 Возвращает WeakDrawer.IsValid() && WeakDrawer.Pin()->ContentSections.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-970589"></a>

## SSidebar::RegisterDrawerSection

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 212 · function

```
bool SSidebar::RegisterDrawerSection(const FName InDrawerId,const TSharedPtr<ISidebarDrawerContent> & InSection)
```

AST · строки 212–235

```
214 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = FindDrawer(InDrawerId);
215 Если (!Drawer.IsValid())
217   Возвращает false
220 Объявляет — const FName SectionUniqueId = InSection->GetUniqueId();
221 Если (Drawer->ContentSections.Contains(SectionUniqueId))
223   Возвращает false
226 Вызывает Drawer->ContentSections.Add(SectionUniqueId, InSection.ToSharedRef())
228 Объявляет — const TSharedPtr<SSidebarDrawerContent> DrawerSection = StaticCastSharedPtr<SSidebarDrawerContent>(Drawer->ContentWidget);
229 Если (DrawerSection.IsValid())
231   Вызывает DrawerSection->BuildContent()
234 Возвращает true
```

<a id="sym-970590"></a>

## SSidebar::UnregisterDrawerSection

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 237 · function

```
bool SSidebar::UnregisterDrawerSection(const FName InDrawerId,const FName InSectionId)
```

AST · строки 237–253

```
239 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = FindDrawer(InDrawerId);
240 Если (!Drawer.IsValid())
242   Возвращает false
245 Если (!Drawer->ContentSections.Contains(InSectionId))
247   Возвращает false
250 Вызывает Drawer->ContentSections.Remove(InSectionId)
252 Возвращает true
```

<a id="sym-970591"></a>

## SSidebar::TryOpenDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 255 · function

```
bool SSidebar::TryOpenDrawer(const FName InDrawerId)
```

AST · строки 255–275

```
257 Если (IsDrawerOpened(InDrawerId) || IsDrawerDocked(InDrawerId))
259   Возвращает false
262 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = FindDrawer(InDrawerId);
263 Если (!Drawer.IsValid())
265   Возвращает false
268 Объявляет — TSharedPtr<SSidebarContainer> ContainerWidget = ContainerWidgetWeak.Pin();
269 Если (ensure(ContainerWidget.IsValid()))
271   Вызывает ContainerWidget->OpenDrawerNextFrame(Drawer.ToSharedRef())
274 Возвращает true
```

<a id="sym-970592"></a>

## SSidebar::CloseAllDrawers

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 277 · function

```
void SSidebar::CloseAllDrawers(const bool bInAnimate)
```

AST · строки 277–284

```
279 Объявляет — TSharedPtr<SSidebarContainer> ContainerWidget = ContainerWidgetWeak.Pin();
280 Если (ensure(ContainerWidget.IsValid()))
282   Вызывает ContainerWidget->CloseAllDrawerWidgets(bInAnimate)
```

<a id="sym-970593"></a>

## SSidebar::OnTabDrawerButtonPressed

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 286 · function

```
void SSidebar::OnTabDrawerButtonPressed(const TSharedRef<FSidebarDrawer> & InDrawer)
```

AST · строки 286–310

```
288 Объявляет — TSharedPtr<SSidebarContainer> ContainerWidget = ContainerWidgetWeak.Pin();
290 Если (InDrawer->bIsOpen)
293   Если (!IsDrawerPinned(InDrawer->GetUniqueId()))
295     Если (ensure(ContainerWidget.IsValid()))
297       Вызывает ContainerWidget->CloseDrawer_Internal(InDrawer)
300   Иначе
300     Если (!InDrawer->DrawerWidget->HasKeyboardFocus())
302       Вызывает FSlateApplication::Get().SetKeyboardFocus(InDrawer->DrawerWidget)
305 Иначе
305   Если (!InDrawer->State.bIsDocked && ensure(ContainerWidget.IsValid()))
308     Вызывает ContainerWidget->OpenDrawer_Internal(InDrawer)
```

<a id="sym-970594"></a>

## SSidebar::OnDrawerTabPinToggled

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 312 · function

```
void SSidebar::OnDrawerTabPinToggled(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bIsPinned)
```

AST · строки 312–319

```
315 Перебор — for (const TSharedRef<FSidebarDrawer>& DrawerTab : Drawers)
317   Вызывает SetDrawerPinned(DrawerTab->GetUniqueId(), DrawerTab == InDrawer ? bIsPinned : false)
```

<a id="sym-970595"></a>

## SSidebar::OnDrawerTabDockToggled

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 321 · function

```
void SSidebar::OnDrawerTabDockToggled(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bIsDocked)
```

AST · строки 321–329

```
323 Вызывает SetDrawerDocked(InDrawer->GetUniqueId(), bIsDocked)
325 Если (!bIsDocked)
327   Вызывает SetWidgetDrawerSize(InDrawer)
```

<a id="sym-970596"></a>

## SSidebar::OnGetTabDrawerContextMenuWidget

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 331 · function

```
TSharedRef<SWidget> SSidebar::OnGetTabDrawerContextMenuWidget(TSharedRef<FSidebarDrawer> InDrawer)
```

AST · строки 331–354

```
333 Объявляет — UToolMenus* const ToolMenus = UToolMenus::Get();
334 Если (!IsValid(ToolMenus))
336   Возвращает SNullWidget::NullWidget
339 Объявляет — static constexpr const TCHAR* MenuName = TEXT("SidebarTabMenu");
341 Если (!ToolMenus->IsMenuRegistered(MenuName))
343   Объявляет — UToolMenu* const NewMenu = ToolMenus->RegisterMenu(MenuName, NAME_None, EMultiBoxType::Menu);
344   Вызывает check(IsValid(NewMenu))
346   Вызывает NewMenu->AddDynamicSection(TEXT("Options"), FNewToolMenuDelegate::CreateSP(this, &SSidebar::BuildOptionsMenu))
349 Объявляет — USidebarButtonMenuContext* const ContextObject = NewObject<USidebarButtonMenuContext>();
350 Вызывает ContextObject->Init(SharedThis(this), InDrawer)
352 Объявляет — const FToolMenuContext MenuContext(nullptr, nullptr, ContextObject);
353 Возвращает ToolMenus->GenerateWidget(MenuName, MenuContext)
```

<a id="sym-970597"></a>

## SSidebar::BuildOptionsMenu

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 356 · function

```
void SSidebar::BuildOptionsMenu(UToolMenu * const InMenu)
```

AST · строки 356–410

```
358 Если (!IsValid(InMenu))
360   Завершает вызов без значения
363 Объявляет — USidebarButtonMenuContext* const ContextMenu = InMenu->FindContext<USidebarButtonMenuContext>();
364 Если (!IsValid(ContextMenu))
366   Завершает вызов без значения
369 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = ContextMenu->GetDrawer();
370 Если (!Drawer.IsValid())
372   Завершает вызов без значения
375 Объявляет — FToolMenuSection& Section = InMenu->FindOrAddSection(TEXT("Options"), LOCTEXT("Options", "Options"));
377 Если (Drawer->State.bIsDocked)
379   Вызывает Section.AddMenuEntry(TEXT("Undock"), LOCTEXT("UndockLabel", "Undock"), LOCTEXT("UndockToolTip", "Undocks the drawer"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSidebar::SetDrawerDocked, Drawer->GetUniqueId(), false)))
385 Иначе
387   Вызывает Section.AddMenuEntry(TEXT("Dock"), LOCTEXT("DockLabel", "Dock"), LOCTEXT("DockToolTip", "Docks the drawer"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSidebar::SetDrawerDocked, Drawer->GetUniqueId(), true)))
394 Если (Drawer->State.bIsPinned)
396   Вызывает Section.AddMenuEntry(TEXT("Unpin"), LOCTEXT("UnpinLabel", "Unpin"), LOCTEXT("UnpinTooltip", "Unpins the drawer from always being displayed"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSidebar::SetDrawerPinned, Drawer->GetUniqueId(), false)))
402 Иначе
404   Вызывает Section.AddMenuEntry(TEXT("Pin"), LOCTEXT("PinLabel", "Pin"), LOCTEXT("PinTooltip", "Pins the drawer to always be displayed"), FSlateIcon(), FUIAction(FExecuteAction::CreateSP(this, &SSidebar::SetDrawerPinned, Drawer->GetUniqueId(), true)))
```

<a id="sym-970598"></a>

## SSidebar::RemoveDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 412 · function

```
void SSidebar::RemoveDrawer(const TSharedRef<FSidebarDrawer> & InDrawer)
```

AST · строки 412–441

```
414 Объявляет — const FName DrawerId = InDrawer->GetUniqueId();
416 Объявляет — const TSharedPtr<SSidebarContainer> ContainerWidget = ContainerWidgetWeak.Pin();
417 Если (ensure(ContainerWidget.IsValid()) && InDrawer->DrawerWidget.IsValid())
419   Вызывает ContainerWidget->RemoveDrawerOverlaySlot(InDrawer, false)
422 Если (InDrawer->ButtonWidget.IsValid())
424   Вызывает TabButtonContainer->RemoveSlot(InDrawer->ButtonWidget.ToSharedRef())
427 Объявляет — const int32 IndexToRemove = Drawers.IndexOfByPredicate( [DrawerId](const TSharedRef<FSidebarDrawer>& InDrawer) { return DrawerId == InDrawer->GetUniqueId(); });
432 Если (IndexToRemove != INDEX_NONE)
434   Вызывает Drawers.RemoveAt(IndexToRemove)
437 Если (ContainerWidget.IsValid())
439   Вызывает ContainerWidget->UpdateDrawerTabAppearance()
```

<a id="sym-970599"></a>

## SSidebar::RemoveDrawer::__anon7bd65d6f0402

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 429 · function

```
SSidebar::RemoveDrawer::__anon7bd65d6f0402(const TSharedRef<FSidebarDrawer>& InDrawer)
```

Лямбда AST · строки 429–431

```
428 Захват лямбды — [DrawerId]
430 Возвращает DrawerId == InDrawer->GetUniqueId()
```

<a id="sym-970600"></a>

## SSidebar::RemoveAllDrawers

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 443 · function

```
void SSidebar::RemoveAllDrawers()
```

AST · строки 443–453

```
446 Объявляет — const TArray<TSharedRef<FSidebarDrawer>> DrawersCopy = Drawers;
447 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : DrawersCopy)
449   Вызывает RemoveDrawer(Drawer)
452 Вызывает Drawers.Empty()
```

<a id="sym-970601"></a>

## SSidebar::FindDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 455 · function

```
TSharedPtr<FSidebarDrawer> SSidebar::FindDrawer(const FName InDrawerId) const
```

AST · строки 455–463

```
457 Объявляет — const TSharedRef<FSidebarDrawer>* const FoundDrawer = Drawers.FindByPredicate( [InDrawerId](const TSharedRef<FSidebarDrawer>& InDrawer) { return InDrawerId == InDrawer->GetUniqueId(); });
462 Возвращает FoundDrawer ? *FoundDrawer : TSharedPtr<FSidebarDrawer>()
```

<a id="sym-970602"></a>

## SSidebar::FindDrawer::__anon7bd65d6f0502

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 459 · function

```
SSidebar::FindDrawer::__anon7bd65d6f0502(const TSharedRef<FSidebarDrawer>& InDrawer)
```

Лямбда AST · строки 459–461

```
458 Захват лямбды — [InDrawerId]
460 Возвращает InDrawerId == InDrawer->GetUniqueId()
```

<a id="sym-970603"></a>

## SSidebar::HasDrawerOpened

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 465 · function

```
bool SSidebar::HasDrawerOpened() const
```

AST · строки 465–475

```
467 Перебор — for (const TSharedRef<FSidebarDrawer>& DrawerTab : Drawers)
469   Если (DrawerTab->bIsOpen)
471     Возвращает true
474 Возвращает false
```

<a id="sym-970604"></a>

## SSidebar::IsDrawerOpened

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 477 · function

```
bool SSidebar::IsDrawerOpened(const FName InDrawerId) const
```

AST · строки 477–487

```
479 Перебор — for (const TSharedRef<FSidebarDrawer>& DrawerTab : Drawers)
481   Если (DrawerTab->bIsOpen && DrawerTab->GetUniqueId() == InDrawerId)
483     Возвращает true
486 Возвращает false
```

<a id="sym-970605"></a>

## SSidebar::GetOpenedDrawerId

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 489 · function

```
FName SSidebar::GetOpenedDrawerId() const
```

AST · строки 489–497

```
491 Объявляет — TSharedPtr<SSidebarContainer> ContainerWidget = ContainerWidgetWeak.Pin();
492 Если (ensure(ContainerWidget.IsValid()))
494   Возвращает ContainerWidget->GetOpenedDrawerId()
496 Возвращает NAME_None
```

<a id="sym-970606"></a>

## SSidebar::HasDrawerPinned

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 499 · function

```
bool SSidebar::HasDrawerPinned() const
```

AST · строки 499–509

```
501 Перебор — for (const TSharedRef<FSidebarDrawer>& DrawerTab : Drawers)
503   Если (DrawerTab->State.bIsPinned)
505     Возвращает true
508 Возвращает false
```

<a id="sym-970607"></a>

## SSidebar::IsDrawerPinned

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 511 · function

```
bool SSidebar::IsDrawerPinned(const FName InDrawerId) const
```

AST · строки 511–519

```
513 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = FindDrawer(InDrawerId);
514 Если (!Drawer.IsValid())
516   Возвращает false
518 Возвращает Drawer->State.bIsPinned
```

<a id="sym-970608"></a>

## SSidebar::GetPinnedDrawerIds

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 521 · function

```
TSet<FName> SSidebar::GetPinnedDrawerIds() const
```

AST · строки 521–534

```
523 Объявляет — TSet<FName> OutDrawerIds;
525 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : Drawers)
527   Если (Drawer->State.bIsPinned)
529     Вызывает OutDrawerIds.Add(Drawer->GetUniqueId())
533 Возвращает OutDrawerIds
```

<a id="sym-970609"></a>

## SSidebar::SetDrawerPinned

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 536 · function

```
void SSidebar::SetDrawerPinned(const FName InDrawerId,const bool bInIsPinned)
```

AST · строки 536–576

```
538 Объявляет — const TSharedPtr<FSidebarDrawer> DrawerToPin = FindDrawer(InDrawerId);
539 Если (!DrawerToPin.IsValid())
541   Завершает вызов без значения
544 Если (bInIsPinned)
546   Вызывает UnpinAllDrawers()
548   Если (DrawerToPin->State.bIsDocked)
550     Вызывает SetDrawerDocked(InDrawerId, false)
553   Если (!DrawerToPin->bIsOpen)
555     Объявляет — TSharedPtr<SSidebarContainer> ContainerWidget = ContainerWidgetWeak.Pin();
556     Если (ensure(ContainerWidget.IsValid()))
558       Вызывает ContainerWidget->OpenDrawerNextFrame(DrawerToPin.ToSharedRef(), false)
563   Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : Drawers)
565     Записывает в Drawer->State.bIsPinned значение false
569 Записывает в DrawerToPin->State.bIsPinned значение bInIsPinned
570 Если (DrawerToPin->State.bIsPinned)
572   Записывает в DrawerToPin->bIsOpen значение true
575 Вызывает OnStateChanged.ExecuteIfBound(GetState())
```

<a id="sym-970610"></a>

## SSidebar::HasDrawerDocked

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 578 · function

```
bool SSidebar::HasDrawerDocked() const
```

AST · строки 578–588

```
580 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : Drawers)
582   Если (Drawer->State.bIsDocked)
584     Возвращает true
587 Возвращает false
```

<a id="sym-970611"></a>

## SSidebar::IsDrawerDocked

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 590 · function

```
bool SSidebar::IsDrawerDocked(const FName InDrawerId) const
```

AST · строки 590–598

```
592 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = FindDrawer(InDrawerId);
593 Если (!Drawer.IsValid())
595   Возвращает false
597 Возвращает Drawer->State.bIsDocked
```

<a id="sym-970612"></a>

## SSidebar::GetDockedDrawerIds

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 600 · function

```
TSet<FName> SSidebar::GetDockedDrawerIds() const
```

AST · строки 600–613

```
602 Объявляет — TSet<FName> OutDrawerIds;
604 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : Drawers)
606   Если (Drawer->State.bIsDocked)
608     Вызывает OutDrawerIds.Add(Drawer->GetUniqueId())
612 Возвращает OutDrawerIds
```

<a id="sym-970613"></a>

## SSidebar::SetDrawerDocked

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 615 · function

```
void SSidebar::SetDrawerDocked(const FName InDrawerId,const bool bInIsDocked)
```

AST · строки 615–673

```
617 Объявляет — const TSharedPtr<FSidebarDrawer> DrawerToDock = FindDrawer(InDrawerId);
618 Если (!DrawerToDock.IsValid())
620   Завершает вызов без значения
623 Объявляет — const TSharedPtr<SSidebarContainer> ContainerWidget = ContainerWidgetWeak.Pin();
624 Если (!ensure(ContainerWidget.IsValid()))
626   Завершает вызов без значения
630 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : Drawers)
632   Если (bInIsDocked)
634     Вызывает SetDrawerPinned(Drawer->GetUniqueId(), false)
637   Вызывает ContainerWidget->UndockDrawer_Internal(Drawer)
640 Если (bInIsDocked)
642   Если (DrawerToDock->State.bIsPinned)
644     Вызывает SetDrawerPinned(InDrawerId, false)
647   Вызывает ContainerWidget->DockDrawer_Internal(DrawerToDock.ToSharedRef())
649   Если (DrawerToDock->ContentWidget.IsValid())
651     Если (bHideWhenAllDocked && AreAllDrawersDocked())
653       Вызывает SetVisibility(EVisibility::Collapsed)
656   Иначе
658     Если (bHideWhenAllDocked && !AreAllDrawersDocked())
660       Вызывает SetVisibility(EVisibility::Visible)
664 Иначе
666   Если (bHideWhenAllDocked && !AreAllDrawersDocked())
668     Вызывает SetVisibility(EVisibility::Visible)
672 Вызывает OnStateChanged.ExecuteIfBound(GetState())
```

<a id="sym-970614"></a>

## SSidebar::UndockAllDrawers

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 675 · function

```
void SSidebar::UndockAllDrawers()
```

AST · строки 675–681

```
677 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : Drawers)
679   Вызывает SetDrawerDocked(Drawer->GetUniqueId(), false)
```

<a id="sym-970615"></a>

## SSidebar::UnpinAllDrawers

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 683 · function

```
void SSidebar::UnpinAllDrawers()
```

AST · строки 683–689

```
685 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : Drawers)
687   Вызывает SetDrawerPinned(Drawer->GetUniqueId(), false)
```

<a id="sym-970616"></a>

## SSidebar::ContainsDrawerSection

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 691 · function

```
bool SSidebar::ContainsDrawerSection(const FName InDrawerId,const FName InDrawerSectionId) const
```

AST · строки 691–708

```
693 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = FindDrawer(InDrawerId);
694 Если (!Drawer.IsValid())
696   Возвращает false
699 Перебор — for (const TPair<FName, TSharedRef<ISidebarDrawerContent>>& DrawerSection : Drawer->ContentSections)
701   Если (DrawerSection.Value->GetSectionId() == InDrawerSectionId)
703     Возвращает true
707 Возвращает false
```

<a id="sym-970617"></a>

## SSidebar::IsHorizontal

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 710 · function

```
bool SSidebar::IsHorizontal() const
```

AST · строки 710–713

```
712 Возвращает TabLocation == ESidebarTabLocation::Top || TabLocation == ESidebarTabLocation::Bottom
```

<a id="sym-970618"></a>

## SSidebar::IsVertical

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 715 · function

```
bool SSidebar::IsVertical() const
```

AST · строки 715–718

```
717 Возвращает TabLocation == ESidebarTabLocation::Left || TabLocation == ESidebarTabLocation::Right
```

<a id="sym-970619"></a>

## SSidebar::GetState

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 720 · function

```
FSidebarState SSidebar::GetState() const
```

AST · строки 720–739

```
722 Объявляет — FSidebarState OutState;
724 Вызывает OutState.SetHidden(false)
726 Объявляет — TSharedPtr<SSidebarContainer> ContainerWidget = ContainerWidgetWeak.Pin();
727 Если (ensure(ContainerWidget.IsValid()))
729   Объявляет — const float CurrentDrawerSize = ContainerWidget->GetCurrentDrawerSize();
730   Вызывает OutState.SetDrawerSizes(CurrentDrawerSize, 1.f - CurrentDrawerSize)
733 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : Drawers)
735   Вызывает OutState.FindOrAddDrawerState(Drawer->State)
738 Возвращает OutState
```

<a id="sym-970620"></a>

## SSidebar::GetTabLocation

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 741 · function

```
ESidebarTabLocation SSidebar::GetTabLocation() const
```

AST · строки 741–744

```
743 Возвращает TabLocation
```

<a id="sym-970621"></a>

## SSidebar::GetMainContent

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 746 · function

```
TSharedRef<SWidget> SSidebar::GetMainContent() const
```

AST · строки 746–749

```
748 Возвращает OnGetContent.IsBound() ? OnGetContent.Execute() : SNullWidget::NullWidget
```

<a id="sym-970622"></a>

## SSidebar::RebuildDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 751 · function

```
void SSidebar::RebuildDrawer(const FName InDrawerId,const bool bInOnlyIfOpen)
```

AST · строки 751–771

```
753 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = FindDrawer(InDrawerId);
754 Если (!Drawer.IsValid() || Drawer->Config.OverrideContentWidget.IsValid())
756   Завершает вызов без значения
759 Если (bInOnlyIfOpen && !IsDrawerOpened(InDrawerId))
761   Завершает вызов без значения
764 Объявляет — const TSharedPtr<SSidebarDrawerContent> DrawerContent = StaticCastSharedPtr<SSidebarDrawerContent>(Drawer->ContentWidget);
765 Если (!DrawerContent.IsValid())
767   Завершает вызов без значения
770 Вызывает DrawerContent->BuildContent()
```

<a id="sym-970623"></a>

## SSidebar::GetAllDrawers

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 773 · function

```
const TArray<TSharedRef<FSidebarDrawer>> & SSidebar::GetAllDrawers() const
```

Границы Ctags · строки 773–776

```
775 Возвращает Drawers
```

<a id="sym-970624"></a>

## SSidebar::SetWidgetDrawerSize

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 778 · function

```
void SSidebar::SetWidgetDrawerSize(const TSharedRef<FSidebarDrawer> & InDrawer)
```

AST · строки 778–795

```
780 Если (!InDrawer->DrawerWidget.IsValid())
782   Завершает вызов без значения
785 Объявляет — TSharedPtr<SSidebarContainer> ContainerWidget = ContainerWidgetWeak.Pin();
786 Если (!ensure(ContainerWidget.IsValid()))
788   Завершает вызов без значения
791 Объявляет — const float DrawerOverlayWidth = ContainerWidget->GetOverlaySize().X;
792 Объявляет — const float CurrentDrawerSize = ContainerWidget->GetCurrentDrawerSize();
793 Объявляет — const float PixelWidth = CurrentDrawerSize * DrawerOverlayWidth;
794 Вызывает InDrawer->DrawerWidget->SetCurrentSize(PixelWidth)
```

<a id="sym-970625"></a>

## SSidebar::AreAllDrawersDocked

Source/Developer/ToolWidgets/Private/Sidebar/SSidebar.cpp, строка 797 · function

```
bool SSidebar::AreAllDrawersDocked() const
```

AST · строки 797–807

```
799 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : Drawers)
801   Если (!Drawer->State.bIsDocked)
803     Возвращает false
806 Возвращает true
```

<a id="sym-970626"></a>

## SSidebarButton::Construct

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 20 · function

```
void SSidebarButton::Construct(const FArguments & InArgs,const TSharedRef<FSidebarDrawer> & InDrawer,const ESidebarTabLocation InTabLocation)
```

AST · строки 20–240

```
22 Записывает в DrawerWeak значение InDrawer
23 Записывает в TabLocation значение InTabLocation
25 Записывает в OnPressed значение InArgs._OnPressed
26 Записывает в OnPinToggled значение InArgs._OnPinToggled
27 Записывает в OnDockToggled значение InArgs._OnDockToggled
28 Записывает в OnGetContextMenuContent значение InArgs._OnGetContextMenuContent
30 Записывает в DockTabStyle значение &FAppStyle::Get().GetWidgetStyle<FDockTabStyle>(TEXT("Docking.Tab"))
32 Объявляет — static FLinearColor ActiveBorderColor = FAppStyle::Get().GetSlateColor(TEXT("Docking.Tab.ActiveTabIndicatorColor")).GetSpecifiedColor();
33 Объявляет — static FLinearColor ActiveBorderColorTransparent = FLinearColor(ActiveBorderColor.R, ActiveBorderColor.G, ActiveBorderColor.B, 0.0f);
34 Объявляет — static TArray<FLinearColor> GradientStops{ ActiveBorderColorTransparent, ActiveBorderColor, ActiveBorderColorTransparent };
36 Объявляет — const bool bIsHorizontal = TabLocation == ESidebarTabLocation::Top || TabLocation == ESidebarTabLocation::Bottom;
37 Объявляет — const float MinDesiredWidth = bIsHorizontal ? InArgs._MinButtonSize : InArgs._ButtonThickness;
38 Объявляет — const float MinDesiredHeight = bIsHorizontal ? InArgs._ButtonThickness : InArgs._MinButtonSize;
39 Объявляет — const float MaxDesiredWidth = bIsHorizontal ? InArgs._MaxButtonSize : InArgs._ButtonThickness;
40 Объявляет — const float MaxDesiredHeight = bIsHorizontal ? InArgs._ButtonThickness : InArgs._MaxButtonSize;
42 Объявляет — TSharedPtr<SImage> IconWidget;
43 Если (InDrawer->Config.Icon.IsSet() || InDrawer->Config.Icon.IsBound())
45   Записывает в IconWidget значение SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(InDrawer->Config.Icon) .DesiredSizeOverride(FVector2D(16, 16))
51 Вызывает Label.Reset()
52 Если (InDrawer->Config.ButtonText.IsSet() || InDrawer->Config.ButtonText.IsBound())
54   Вызывает SAssignNew(Label, SSidebarButtonText) .TextStyle(&DockTabStyle->TabTextStyle) .Text(InDrawer->Config.ButtonText) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Clipping(EWidgetClipping::ClipToBounds)
61 Операция — SAssignNew(PinCheckBox, SCheckBox) .Style(FAppStyle::Get(), TEXT("ToggleButtonCheckbox")) .Visibility(this, &SSidebarButton::GetPinVisibility) .ToolTipText(this, &SSidebarButton::GetPinToolTipText) .IsChecked(this, &SSidebarButton::IsPinChecked) .OnCheckStateChanged(this, &SSidebarButton::OnPinStateChanged) .Padding(2.0f) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SSidebarButton::GetPinImage) ]
75 Операция — SAssignNew(DockCheckBox, SCheckBox) .Style(FAppStyle::Get(), TEXT("ToggleButtonCheckbox")) .Visibility(this, &SSidebarButton::GetDockVisibility) .ToolTipText(this, &SSidebarButton::GetDockToolTipText) .IsChecked(this, &SSidebarButton::IsDockChecked) .OnCheckStateChanged(this, &SSidebarButton::OnDockStateChanged) .Padding(2.0f) .HAlign(HAlign_Center) [ SNew(SImage) .ColorAndOpacity(FSlateColor::UseForeground()) .Image(this, &SSidebarButton::GetDockImage) ]
89 Объявляет — TSharedPtr<SWidget> ButtonContent;
91 Объявляет — const bool bIsVertical = InTabLocation == ESidebarTabLocation::Left || InTabLocation == ESidebarTabLocation::Right;
92 Если (bIsVertical)
94   Объявляет — const TSharedRef<SVerticalBox> VerticalContent = SNew(SVerticalBox);
96   Если (IconWidget.IsValid())
98     Операция — VerticalContent->AddSlot() .AutoHeight() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(0.f, 2.f, 0.f, 3.f) [ IconWidget.ToSharedRef() ]
108   Если (Label.IsValid())
110     Операция — VerticalContent->AddSlot() .FillHeight(1.f) .HAlign(HAlign_Center) .Padding(0.f, 3.f, 0.f, 3.f) [ Label.ToSharedRef() ]
119   Если (!InDrawer->bDisablePin)
121     Операция — VerticalContent->AddSlot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.f, 3.f, 0.f, 1.f) [ PinCheckBox.ToSharedRef() ]
130   Если (!InDrawer->bDisableDock)
132     Операция — VerticalContent->AddSlot() .AutoHeight() .HAlign(HAlign_Center) .Padding(0.0f, 1.0f, 0.0f, 3.0f) [ DockCheckBox.ToSharedRef() ]
141   Записывает в ButtonContent значение VerticalContent
143 Иначе
145   Объявляет — const TSharedRef<SHorizontalBox> HorizontalContent = SNew(SHorizontalBox);
147   Если (IconWidget.IsValid())
149     Операция — HorizontalContent->AddSlot() .AutoWidth() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .Padding(2.f, 0.f, 3.f, 0.f) [ IconWidget.ToSharedRef() ]
159   Если (Label.IsValid())
161     Операция — HorizontalContent->AddSlot() .FillWidth(1.f) .VAlign(VAlign_Center) .Padding(3.f, 0.f, 3.f, 0.f) [ Label.ToSharedRef() ]
170   Если (!InDrawer->bDisablePin)
172     Операция — HorizontalContent->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(3.f, 0.f, 1.f, 0.f) [ PinCheckBox.ToSharedRef() ]
181   Если (!InDrawer->bDisableDock)
183     Операция — HorizontalContent->AddSlot() .AutoWidth() .VAlign(VAlign_Center) .Padding(1.f, 0.f, 3.f, 0.f) [ DockCheckBox.ToSharedRef() ]
192   Записывает в ButtonContent значение HorizontalContent
195 Операция — ChildSlot .Padding(0) [ SNew(SBox) .MinDesiredWidth(MinDesiredWidth) .MaxDesiredWidth(MaxDesiredWidth) .MinDesiredHeight(MinDesiredHeight) .MaxDesiredHeight(MaxDesiredHeight) .Clipping(EWidgetClipping::ClipToBounds) [ SNew(SOverlay) + SOverlay::Slot() [ SAssignNew(MainButton, SButton) .ToolTipText(InDrawer->Config.ToolTipText) .ContentPadding(FMargin(0.f, DockTabStyle->TabPadding.Top, 0.f, DockTabStyle->TabPadding.Bottom)) .OnPressed_Lambda([this]() { // Activate tab on mouse down (not mouse down-up) for consistency with non-sidebar tabs OnPressed.ExecuteIfBound(DrawerWeak.Pin().ToSharedRef()); }) .ForegroundColor(FSlateColor::UseForeground()) [ ButtonContent.ToSharedRef() ] ] + SOverlay::Slot() [ SAssignNew(OpenBorder, SBorder) .Visibility(EVisibility::HitTestInvisible) ] + SOverlay::Slot() .HAlign(GetHAlignFromTabLocation(TabLocation)) .VAlign(GetVAlignFromTabLocation(TabLocation)) [ SAssignNew(ActiveIndicator, SComplexGradient) .DesiredSizeOverride(FVector2D(1.f, 1.f)) .GradientColors(GradientStops) .Orientation(Orient_Horizontal) .Visibility(this, &SSidebarButton::GetActiveTabIndicatorVisibility) ] ] ]
239 Вызывает UpdateAppearance(nullptr)
```

<a id="sym-970627"></a>

## SSidebarButton::Construct::__anon3e3a168b0102

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 212 · function

```
SSidebarButton::Construct::__anon3e3a168b0102()
```

Лямбда AST · строки 212–215

```
211 Захват лямбды — [this]
214 Вызывает OnPressed.ExecuteIfBound(DrawerWeak.Pin().ToSharedRef())
```

<a id="sym-970628"></a>

## SSidebarButton::UpdateAppearance

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 242 · function

```
void SSidebarButton::UpdateAppearance(const TSharedPtr<FSidebarDrawer> & InLastDrawerOpen)
```

AST · строки 242–295

```
244 Объявляет — const TSharedPtr<FSidebarDrawer> ThisDrawer = DrawerWeak.Pin();
245 Если (!ThisDrawer.IsValid())
247   Завершает вызов без значения
250 Объявляет — float LabelRotation;
251 Объявляет — FName FocusBorderBrushName;
253 Выбор ветви — switch (TabLocation)
255   Ветка ESidebarTabLocation::Left
256     Записывает в LabelRotation значение -90.f
257     Записывает в FocusBorderBrushName значение TEXT("Docking.Sidebar.Border_SquareRight")
258     Выходит из ближайшего цикла или switch — break;
259   Ветка ESidebarTabLocation::Right
260     Записывает в LabelRotation значение 90.f
261     Записывает в FocusBorderBrushName значение TEXT("Docking.Sidebar.Border_SquareLeft")
262     Выходит из ближайшего цикла или switch — break;
263   Ветка default
264     Записывает в LabelRotation значение 0.f
265     Записывает в FocusBorderBrushName значение TEXT("None")
266     Выходит из ближайшего цикла или switch — break;
269 Если (Label.IsValid())
271   Вызывает Label->SetRotation(LabelRotation)
275 Если (InLastDrawerOpen == ThisDrawer && (!ThisDrawer->State.bIsDocked && ThisDrawer->bIsOpen))
277   Вызывает OpenBorder->SetVisibility(EVisibility::HitTestInvisible)
278   Вызывает OpenBorder->SetBorderImage(FAppStyle::Get().GetBrush(FocusBorderBrushName))
280 Иначе
282   Вызывает OpenBorder->SetVisibility(EVisibility::Collapsed)
286 Если (InLastDrawerOpen == ThisDrawer || ThisDrawer->State.bIsDocked)
289   Вызывает MainButton->SetButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>(TEXT("Docking.SidebarButton.Opened")))
291 Иначе
293   Вызывает MainButton->SetButtonStyle(&FAppStyle::Get().GetWidgetStyle<FButtonStyle>(TEXT("Docking.SidebarButton.Closed")))
```

<a id="sym-970629"></a>

## SSidebarButton::OnTabRenamed

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 297 · function

```
void SSidebarButton::OnTabRenamed(const TWeakPtr<FSidebarDrawer> & InDrawer)
```

AST · строки 297–311

```
299 Если (ensure(InDrawer == DrawerWeak) && InDrawer.IsValid())
301   Если (const TSharedPtr<FSidebarDrawer> DrawerConfig = InDrawer.Pin())
303     Если (Label.IsValid())
305       Вызывает Label->SetText(DrawerConfig->Config.ButtonText)
308     Вызывает MainButton->SetToolTipText(DrawerConfig->Config.ToolTipText)
```

<a id="sym-970630"></a>

## SSidebarButton::OnMouseButtonDown

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 313 · function

```
FReply SSidebarButton::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 313–322

```
315 Если (InMouseEvent.GetEffectingButton() == EKeys::RightMouseButton && OnGetContextMenuContent.IsBound())
317   Объявляет — FWidgetPath WidgetPath = InMouseEvent.GetEventPath() != nullptr ? *InMouseEvent.GetEventPath() : FWidgetPath();
318   Вызывает FSlateApplication::Get().PushMenu(AsShared(), WidgetPath, OnGetContextMenuContent.Execute(), FSlateApplication::Get().GetCursorPos(), FPopupTransitionEffect::ContextMenu)
319   Возвращает FReply::Handled()
321 Возвращает FReply::Unhandled()
```

<a id="sym-970631"></a>

## SSidebarButton::GetForegroundColor

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 324 · function

```
FSlateColor SSidebarButton::GetForegroundColor() const
```

AST · строки 324–335

```
326 Если (ActiveIndicator->GetVisibility() != EVisibility::Collapsed)
328   Возвращает DockTabStyle->ActiveForegroundColor
330 Иначе
330   Если (IsHovered())
332     Возвращает DockTabStyle->HoveredForegroundColor
334 Возвращает FSlateColor::UseStyle()
```

<a id="sym-970632"></a>

## SSidebarButton::GetActiveTabIndicatorVisibility

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 337 · function

```
EVisibility SSidebarButton::GetActiveTabIndicatorVisibility() const
```

AST · строки 337–348

```
339 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = DrawerWeak.Pin();
340 Если (Drawer.IsValid() && Drawer->bIsOpen && Drawer->DrawerWidget.IsValid() && Drawer->DrawerWidget->HasAnyUserFocusOrFocusedDescendants())
345   Возвращает EVisibility::HitTestInvisible
347 Возвращает EVisibility::Collapsed
```

<a id="sym-970633"></a>

## SSidebarButton::GetPinVisibility

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 350 · function

```
EVisibility SSidebarButton::GetPinVisibility() const
```

AST · строки 350–359

```
352 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = DrawerWeak.Pin();
353 Если (!Drawer.IsValid() || Drawer->bDisablePin)
355   Возвращает EVisibility::Collapsed
357 Возвращает (Drawer->State.bIsPinned || IsHovered() || Drawer->bIsOpen) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-970634"></a>

## SSidebarButton::GetPinToolTipText

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 361 · function

```
FText SSidebarButton::GetPinToolTipText() const
```

AST · строки 361–369

```
363 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = DrawerWeak.Pin();
364 Если (Drawer.IsValid() && Drawer->State.bIsPinned)
366   Возвращает LOCTEXT("UnpinTabToolTip", "Unpin Tab")
368 Возвращает LOCTEXT("PinTabToolTip", "Pin Tab")
```

<a id="sym-970635"></a>

## SSidebarButton::IsPinChecked

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 371 · function

```
ECheckBoxState SSidebarButton::IsPinChecked() const
```

AST · строки 371–379

```
373 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = DrawerWeak.Pin();
374 Если (Drawer.IsValid() && Drawer->State.bIsPinned)
376   Возвращает ECheckBoxState::Checked
378 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-970636"></a>

## SSidebarButton::GetPinImage

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 381 · function

```
const FSlateBrush * SSidebarButton::GetPinImage() const
```

AST · строки 381–389

```
383 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = DrawerWeak.Pin();
384 Если (Drawer.IsValid() && Drawer->State.bIsPinned)
386   Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.Pinned"))
388 Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.Unpinned"))
```

<a id="sym-970637"></a>

## SSidebarButton::OnPinStateChanged

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 391 · function

```
void SSidebarButton::OnPinStateChanged(const ECheckBoxState InNewState)
```

AST · строки 391–394

```
393 Вызывает OnPinToggled.ExecuteIfBound(DrawerWeak.Pin().ToSharedRef(), InNewState == ECheckBoxState::Checked)
```

<a id="sym-970638"></a>

## SSidebarButton::GetDockVisibility

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 396 · function

```
EVisibility SSidebarButton::GetDockVisibility() const
```

AST · строки 396–404

```
398 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = DrawerWeak.Pin();
399 Если (!Drawer.IsValid() || Drawer->bDisableDock)
401   Возвращает EVisibility::Collapsed
403 Возвращает (Drawer->State.bIsDocked || IsHovered() || Drawer->bIsOpen) ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-970639"></a>

## SSidebarButton::GetDockToolTipText

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 406 · function

```
FText SSidebarButton::GetDockToolTipText() const
```

AST · строки 406–414

```
408 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = DrawerWeak.Pin();
409 Если (Drawer.IsValid() && Drawer->State.bIsDocked)
411   Возвращает LOCTEXT("UndockTabToolTip", "Undock Tab")
413 Возвращает LOCTEXT("DockTabToolTip", "Dock Tab")
```

<a id="sym-970640"></a>

## SSidebarButton::IsDockChecked

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 416 · function

```
ECheckBoxState SSidebarButton::IsDockChecked() const
```

AST · строки 416–424

```
418 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = DrawerWeak.Pin();
419 Если (Drawer.IsValid() && Drawer->State.bIsDocked)
421   Возвращает ECheckBoxState::Checked
423 Возвращает ECheckBoxState::Unchecked
```

<a id="sym-970641"></a>

## SSidebarButton::GetDockImage

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 426 · function

```
const FSlateBrush * SSidebarButton::GetDockImage() const
```

AST · строки 426–434

```
428 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = DrawerWeak.Pin();
429 Если (Drawer.IsValid() && Drawer->State.bIsPinned)
431   Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.Layout"))
433 Возвращает FAppStyle::Get().GetBrush(TEXT("Icons.Layout"))
```

<a id="sym-970642"></a>

## SSidebarButton::OnDockStateChanged

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 436 · function

```
void SSidebarButton::OnDockStateChanged(const ECheckBoxState InNewState)
```

AST · строки 436–439

```
438 Вызывает OnDockToggled.ExecuteIfBound(DrawerWeak.Pin().ToSharedRef(), InNewState == ECheckBoxState::Checked)
```

<a id="sym-970643"></a>

## SSidebarButton::GetHAlignFromTabLocation

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 441 · function

```
EHorizontalAlignment SSidebarButton::GetHAlignFromTabLocation(const ESidebarTabLocation InTabLocation)
```

AST · строки 441–454

```
443 Выбор ветви — switch (InTabLocation)
445   Ветка ESidebarTabLocation::Left
446     Возвращает HAlign_Left
447   Ветка ESidebarTabLocation::Right
448     Возвращает HAlign_Right
449   Ветка ESidebarTabLocation::Top
450   Ветка ESidebarTabLocation::Bottom
451     Возвращает HAlign_Fill
453 Возвращает HAlign_Fill
```

<a id="sym-970644"></a>

## SSidebarButton::GetVAlignFromTabLocation

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.cpp, строка 456 · function

```
EVerticalAlignment SSidebarButton::GetVAlignFromTabLocation(const ESidebarTabLocation InTabLocation)
```

AST · строки 456–469

```
458 Выбор ветви — switch (InTabLocation)
460   Ветка ESidebarTabLocation::Left
461   Ветка ESidebarTabLocation::Right
462     Возвращает VAlign_Fill
463   Ветка ESidebarTabLocation::Top
464     Возвращает VAlign_Top
465   Ветка ESidebarTabLocation::Bottom
466     Возвращает VAlign_Bottom
468 Возвращает VAlign_Fill
```

<a id="sym-970645"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 25 · prototype

```
DECLARE_DELEGATE_OneParam(FOnSidebarButtonPressed,const TSharedRef<FSidebarDrawer> &)
```

Явное объявление · строки 25–25

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSidebarButtonPressed,const TSharedRef<FSidebarDrawer> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-970646"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 26 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSidebarPinToggled,const TSharedRef<FSidebarDrawer> &,const bool)
```

Явное объявление · строки 26–26

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSidebarPinToggled,const TSharedRef<FSidebarDrawer> &,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-970647"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 27 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSidebarDockToggled,const TSharedRef<FSidebarDrawer> &,const bool)
```

Явное объявление · строки 27–27

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSidebarDockToggled,const TSharedRef<FSidebarDrawer> &,const bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-970648"></a>

## SSidebarButton::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 32 · function

```
SSidebarButton::SLATE_BEGIN_ARGS(SSidebarButton)
```

AST · строки 32–33

```
33 Пустое тело функции.
```

<a id="sym-970649"></a>

## SSidebarButton::SLATE_ARGUMENT

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 34 · prototype

```
SSidebarButton::SLATE_ARGUMENT(float,MinButtonSize)
```

[Одноимённые определения макроса](macros.md#macro-1803)

<a id="sym-970650"></a>

## SSidebarButton::UpdateAppearance

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 45 · prototype

```
void SSidebarButton::UpdateAppearance(const TSharedPtr<FSidebarDrawer> & InLastDrawerOpen)
```

[Разбор связанной реализации](symbols-0971.md#sym-970628)

<a id="sym-970651"></a>

## SSidebarButton::OnTabRenamed

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 47 · prototype

```
void SSidebarButton::OnTabRenamed(const TWeakPtr<FSidebarDrawer> & InDrawer)
```

[Разбор связанной реализации](symbols-0971.md#sym-970629)

<a id="sym-970652"></a>

## SSidebarButton::GetHAlignFromTabLocation

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 49 · prototype

```
EHorizontalAlignment SSidebarButton::GetHAlignFromTabLocation(const ESidebarTabLocation InTabLocation)
```

[Разбор связанной реализации](symbols-0971.md#sym-970643)

<a id="sym-970653"></a>

## SSidebarButton::GetVAlignFromTabLocation

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 50 · prototype

```
EVerticalAlignment SSidebarButton::GetVAlignFromTabLocation(const ESidebarTabLocation InTabLocation)
```

[Разбор связанной реализации](symbols-0971.md#sym-970644)

<a id="sym-970654"></a>

## SSidebarButton::GetActiveTabIndicatorVisibility

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 53 · prototype

```
EVisibility SSidebarButton::GetActiveTabIndicatorVisibility() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970632)

<a id="sym-970655"></a>

## SSidebarButton::GetPinVisibility

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 55 · prototype

```
EVisibility SSidebarButton::GetPinVisibility() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970633)

<a id="sym-970656"></a>

## SSidebarButton::GetPinToolTipText

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 56 · prototype

```
FText SSidebarButton::GetPinToolTipText() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970634)

<a id="sym-970657"></a>

## SSidebarButton::IsPinChecked

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 57 · prototype

```
ECheckBoxState SSidebarButton::IsPinChecked() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970635)

<a id="sym-970658"></a>

## SSidebarButton::GetPinImage

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 58 · prototype

```
const FSlateBrush * SSidebarButton::GetPinImage() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970636)

<a id="sym-970659"></a>

## SSidebarButton::OnPinStateChanged

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 59 · prototype

```
void SSidebarButton::OnPinStateChanged(const ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0971.md#sym-970637)

<a id="sym-970660"></a>

## SSidebarButton::GetDockVisibility

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 61 · prototype

```
EVisibility SSidebarButton::GetDockVisibility() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970638)

<a id="sym-970661"></a>

## SSidebarButton::GetDockToolTipText

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 62 · prototype

```
FText SSidebarButton::GetDockToolTipText() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970639)

<a id="sym-970662"></a>

## SSidebarButton::IsDockChecked

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 63 · prototype

```
ECheckBoxState SSidebarButton::IsDockChecked() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970640)

<a id="sym-970663"></a>

## SSidebarButton::GetDockImage

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 64 · prototype

```
const FSlateBrush * SSidebarButton::GetDockImage() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970641)

<a id="sym-970664"></a>

## SSidebarButton::OnDockStateChanged

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 65 · prototype

```
void SSidebarButton::OnDockStateChanged(const ECheckBoxState InNewState)
```

[Разбор связанной реализации](symbols-0971.md#sym-970642)

<a id="sym-970665"></a>

## SSidebarButton::GetForegroundColor

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 68 · prototype

```
FSlateColor SSidebarButton::GetForegroundColor() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970631)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-970666"></a>

## SSidebarButton::OnMouseButtonDown

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButton.h, строка 69 · prototype

```
FReply SSidebarButton::OnMouseButtonDown(const FGeometry & InGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970630)

<a id="sym-970667"></a>

## SSidebarButtonText::Construct

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButtonText.cpp, строка 10 · function

```
void SSidebarButtonText::Construct(const FArguments & InArgs)
```

AST · строки 10–25

```
12 Записывает в Text значение InArgs._Text
13 Записывает в TextStyle значение *InArgs._TextStyle
14 Записывает в AngleDegrees значение InArgs._AngleDegrees
16 Записывает в TextLayoutCache значение MakeUnique<FSlateTextBlockLayout>(this , FTextBlockStyle::GetDefault() , TOptional<ETextShapingMethod>() , TOptional<ETextFlowDirection>() , FCreateSlateTextLayout() , FPlainTextLayoutMarshaller::Create() , nullptr)
24 Вызывает TextLayoutCache->SetTextOverflowPolicy(InArgs._OverflowPolicy.IsSet() ? InArgs._OverflowPolicy : TextStyle.OverflowPolicy)
```

<a id="sym-970668"></a>

## SSidebarButtonText::OnPaint

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButtonText.cpp, строка 27 · function

```
int32 SSidebarButtonText::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 27–56

```
31 Объявляет — const FVector2D LocalSize = InAllottedGeometry.GetLocalSize();
32 Объявляет — const FVector2D DesiredHorizontalTextSize = TextLayoutCache->GetDesiredSize();
33 Объявляет — const FVector2D ActualHorizontalTextSize(FMath::Min(DesiredHorizontalTextSize.X, LocalSize.Y), FMath::Min(DesiredHorizontalTextSize.Y, LocalSize.X));
37 Объявляет — const FVector2D VerticalTextSize(ActualHorizontalTextSize.Y, ActualHorizontalTextSize.X);
38 Объявляет — const FVector2D VerticalTextCenter = VerticalTextSize * 0.5f;
48 Объявляет — const FVector2D HorizontalTextPosition = VerticalTextCenter - (ActualHorizontalTextSize * 0.5f);
51 Объявляет — const FSlateRenderTransform RotationTransform(FSlateRenderTransform(FQuat2D(FMath::DegreesToRadians(AngleDegrees.Get(0.f)))));
52 Объявляет — const FGeometry TextGeometry = InAllottedGeometry.MakeChild(ActualHorizontalTextSize , FSlateLayoutTransform(HorizontalTextPosition), RotationTransform, FVector2D(0.5f, 0.5f));
55 Возвращает TextLayoutCache->OnPaint(InArgs, TextGeometry, InCullingRect, OutDrawElements, InLayerId, InWidgetStyle, ShouldBeEnabled(bInParentEnabled))
```

<a id="sym-970669"></a>

## SSidebarButtonText::ComputeDesiredSize

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButtonText.cpp, строка 58 · function

```
FVector2D SSidebarButtonText::ComputeDesiredSize(const float LayoutScaleMultiplier) const
```

AST · строки 58–76

```
62 Объявляет — const FVector2D DesiredHorizontalTextSize = TextLayoutCache->ComputeDesiredSize( FSlateTextBlockLayout::FWidgetDesiredSizeArgs( Text.Get(), FText(), 0.f, false, ETextWrappingPolicy::DefaultWrapping, ETextTransformPolicy::None, FMargin(), 1.f, true, ETextJustify::Left), LayoutScaleMultiplier, TextStyle);
75 Возвращает FVector2D(DesiredHorizontalTextSize.Y, DesiredHorizontalTextSize.X)
```

<a id="sym-970670"></a>

## SSidebarButtonText::SetText

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButtonText.cpp, строка 78 · function

```
void SSidebarButtonText::SetText(const TAttribute<FText> & InText)
```

Выполняет присваивание Text из InText. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 78–81

```
80 Записывает в Text значение InText
```

<a id="sym-970671"></a>

## SSidebarButtonText::SetRotation

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButtonText.cpp, строка 83 · function

```
void SSidebarButtonText::SetRotation(const TAttribute<float> & InAngleDegrees)
```

Выполняет присваивание AngleDegrees из InAngleDegrees. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 83–86

```
85 Записывает в AngleDegrees значение InAngleDegrees
```

<a id="sym-970672"></a>

## SSidebarButtonText::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButtonText.h, строка 26 · function

```
SSidebarButtonText::SLATE_BEGIN_ARGS(SSidebarButtonText)
```

AST · строки 26–31

```
27 Инициализирует — : _Text() , _TextStyle(&FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>(TEXT("NormalText"))) , _AngleDegrees(0) , _OverflowPolicy()
31 Пустое тело функции.
```

<a id="sym-970673"></a>

## SSidebarButtonText::SLATE_ATTRIBUTE

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButtonText.h, строка 32 · prototype

```
SSidebarButtonText::SLATE_ATTRIBUTE(FText,Text)
```

[Одноимённые определения макроса](macros.md#macro-1805)

<a id="sym-970674"></a>

## SSidebarButtonText::SetText

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButtonText.h, строка 40 · prototype

```
void SSidebarButtonText::SetText(const TAttribute<FText> & InText)
```

[Разбор связанной реализации](symbols-0971.md#sym-970670)

<a id="sym-970675"></a>

## SSidebarButtonText::SetRotation

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButtonText.h, строка 42 · prototype

```
void SSidebarButtonText::SetRotation(const TAttribute<float> & InAngleDegrees)
```

[Разбор связанной реализации](symbols-0971.md#sym-970671)

<a id="sym-970676"></a>

## SSidebarButtonText::OnPaint

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButtonText.h, строка 46 · prototype

```
int32 SSidebarButtonText::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970668)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-970677"></a>

## SSidebarButtonText::ComputeDesiredSize

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarButtonText.h, строка 48 · prototype

```
FVector2D SSidebarButtonText::ComputeDesiredSize(const float InLayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970669)

<a id="sym-970678"></a>

## SSidebarContainer::Construct

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 14 · function

```
void SSidebarContainer::Construct(const FArguments & InArgs)
```

AST · строки 14–16

```
15 Пустое тело функции.
```

<a id="sym-970679"></a>

## SSidebarContainer::RebuildSidebar

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 18 · function

```
void SSidebarContainer::RebuildSidebar(const TSharedRef<SSidebar> & InSidebarWidget,const FSidebarState & InState)
```

AST · строки 18–23

```
20 Записывает в SidebarWidget значение InSidebarWidget
22 Вызывает Reconstruct(InState)
```

<a id="sym-970680"></a>

## SSidebarContainer::Reconstruct

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 25 · function

```
void SSidebarContainer::Reconstruct(const FSidebarState & InState)
```

AST · строки 25–58

```
27 Объявляет — TSharedPtr<SWidget> OutWidget;
29 Если (InState.IsHidden())
31   Вызывает DrawersOverlay.Reset()
33   Записывает в OutWidget значение SidebarWidget->GetMainContent()
35 Иначе
35   Если (InState.IsVisible())
37     Записывает в OutWidget значение SNew(SOverlay) + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ ConstructBoxPanel(InState) ] + SOverlay::Slot() .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ SAssignNew(DrawersOverlay, SOverlay) ]
52 Операция — ChildSlot .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) [ OutWidget.ToSharedRef() ]
```

<a id="sym-970681"></a>

## SSidebarContainer::ConstructBoxPanel

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 60 · function

```
TSharedRef<SWidget> SSidebarContainer::ConstructBoxPanel(const FSidebarState & InState)
```

AST · строки 60–142

```
62 Вызывает ConstructSplitterPanel(InState)
65 Объявляет — const TSharedRef<SWidget> Content = MainSplitter.IsValid() ? MainSplitter.ToSharedRef() : SidebarWidget->GetMainContent();
69 Если (SidebarWidget->IsVertical())
71   Объявляет — const TSharedRef<SHorizontalBox> Box = SNew(SHorizontalBox);
73   Объявляет — auto BoxContentSlot = [this, &Content, &Box]() { Box->AddSlot() .FillWidth(1.f) [ Content ]; };
81   Объявляет — auto BoxSidebarSlot = [this, &Box]() { Box->AddSlot() .AutoWidth() [ SidebarWidget.ToSharedRef() ]; };
90   Объявляет — const ESidebarTabLocation TabLocation = SidebarWidget->GetTabLocation();
91   Если (TabLocation == ESidebarTabLocation::Left)
93     Вызывает BoxSidebarSlot()
94     Вызывает BoxContentSlot()
96   Иначе
96     Если (TabLocation == ESidebarTabLocation::Right)
98       Вызывает BoxContentSlot()
99       Вызывает BoxSidebarSlot()
102   Возвращает Box
105 Если (SidebarWidget->IsHorizontal())
107   Объявляет — const TSharedRef<SVerticalBox> Box = SNew(SVerticalBox);
109   Объявляет — auto BoxContentSlot = [this, &Content, &Box]() { Box->AddSlot() .FillHeight(1.f) [ Content ]; };
117   Объявляет — auto BoxSidebarSlot = [this, &Box]() { Box->AddSlot() .AutoHeight() [ SidebarWidget.ToSharedRef() ]; };
126   Объявляет — const ESidebarTabLocation TabLocation = SidebarWidget->GetTabLocation();
127   Если (TabLocation == ESidebarTabLocation::Top)
129     Вызывает BoxSidebarSlot()
130     Вызывает BoxContentSlot()
132   Иначе
132     Если (TabLocation == ESidebarTabLocation::Bottom)
134       Вызывает BoxContentSlot()
135       Вызывает BoxSidebarSlot()
138   Возвращает Box
141 Возвращает SNullWidget::NullWidget
```

<a id="sym-970682"></a>

## SSidebarContainer::ConstructBoxPanel::__anona8f907720102

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 74 · function

```
SSidebarContainer::ConstructBoxPanel::__anona8f907720102()
```

Лямбда AST · строки 74–80

```
73 Захват лямбды — [this, &Content, &Box]
75 Операция — Box->AddSlot() .FillWidth(1.f) [ Content ]
```

<a id="sym-970683"></a>

## SSidebarContainer::ConstructBoxPanel::__anona8f907720202

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 82 · function

```
SSidebarContainer::ConstructBoxPanel::__anona8f907720202()
```

Лямбда AST · строки 82–88

```
81 Захват лямбды — [this, &Box]
83 Операция — Box->AddSlot() .AutoWidth() [ SidebarWidget.ToSharedRef() ]
```

<a id="sym-970684"></a>

## SSidebarContainer::ConstructBoxPanel::__anona8f907720302

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 110 · function

```
SSidebarContainer::ConstructBoxPanel::__anona8f907720302()
```

Лямбда AST · строки 110–116

```
109 Захват лямбды — [this, &Content, &Box]
111 Операция — Box->AddSlot() .FillHeight(1.f) [ Content ]
```

<a id="sym-970685"></a>

## SSidebarContainer::ConstructBoxPanel::__anona8f907720402

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 118 · function

```
SSidebarContainer::ConstructBoxPanel::__anona8f907720402()
```

Лямбда AST · строки 118–124

```
117 Захват лямбды — [this, &Box]
119 Операция — Box->AddSlot() .AutoHeight() [ SidebarWidget.ToSharedRef() ]
```

<a id="sym-970686"></a>

## SSidebarContainer::ConstructSplitterPanel

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 144 · function

```
void SSidebarContainer::ConstructSplitterPanel(const FSidebarState & InState)
```

AST · строки 144–171

```
146 Если (InState.IsVisible() && SidebarWidget->HasDrawerDocked())
148   Объявляет — const TSet<FName> DockedDrawerIds = SidebarWidget->GetDockedDrawerIds();
149   Объявляет — const FName FirstFoundDrawerId = DockedDrawerIds.IsEmpty() ? NAME_None : DockedDrawerIds.Array()[0];
151   Записывает в MainSplitter значение SNew(SSplitter) .Orientation(GetSplitterOrientation()) .OnSplitterFinishedResizing(this, &SSidebarContainer::OnSplitterResized)
155   Объявляет — const ESidebarTabLocation TabLocation = SidebarWidget->GetTabLocation();
156   Если (TabLocation == ESidebarTabLocation::Left || TabLocation == ESidebarTabLocation::Top)
158     Вызывает AddSidebarDockSlot(FirstFoundDrawerId)
159     Вызывает AddContentDockSlot()
161   Иначе
161     Если (TabLocation == ESidebarTabLocation::Right || TabLocation == ESidebarTabLocation::Bottom)
163       Вызывает AddContentDockSlot()
164       Вызывает AddSidebarDockSlot(FirstFoundDrawerId)
167 Иначе
169   Вызывает MainSplitter.Reset()
```

<a id="sym-970687"></a>

## SSidebarContainer::AddContentDockSlot

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 173 · function

```
void SSidebarContainer::AddContentDockSlot()
```

AST · строки 173–196

```
175 Объявляет — const bool bDrawerDocked = SidebarWidget->HasDrawerDocked();
177 Если (bDrawerDocked)
179   Записывает в ContentSlotSize значение TAttribute<float>::Create([this]() { return ContentSizePercent; })
184 Иначе
186   Записывает в ContentSlotSize значение {}
189 Операция — MainSplitter->AddSlot() .SizeRule(bDrawerDocked ? SSplitter::FractionOfParent : SSplitter::SizeToContent) .Value(ContentSlotSize) .OnSlotResized(this, &SSidebarContainer::OnContentSlotResizing) [ SidebarWidget->GetMainContent() ]
```

<a id="sym-970688"></a>

## SSidebarContainer::AddContentDockSlot::__anona8f907720502

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 180 · function

```
SSidebarContainer::AddContentDockSlot::__anona8f907720502()
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [this]
181 Возвращает ContentSizePercent
```

<a id="sym-970689"></a>

## SSidebarContainer::RemoveContentDockSlot

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 198 · function

```
void SSidebarContainer::RemoveContentDockSlot()
```

AST · строки 198–202

```
200 Объявляет — const int32 SlotIndex = GetContentSlotIndex();
201 Вызывает MainSplitter->RemoveAt(SlotIndex)
```

<a id="sym-970690"></a>

## SSidebarContainer::GetSidebarDrawerContent

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 204 · function

```
TSharedRef<SWidget> SSidebarContainer::GetSidebarDrawerContent(const TSharedRef<FSidebarDrawer> & InDrawer) const
```

AST · строки 204–211

```
206 Если (InDrawer->Config.OverrideContentWidget.IsValid())
208   Возвращает InDrawer->Config.OverrideContentWidget.ToSharedRef()
210 Возвращает InDrawer->ContentWidget.IsValid() ? InDrawer->ContentWidget.ToSharedRef() : SNullWidget::NullWidget
```

<a id="sym-970691"></a>

## SSidebarContainer::AddSidebarDockSlot

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 213 · function

```
void SSidebarContainer::AddSidebarDockSlot(const FName InDockDrawerId)
```

AST · строки 213–242

```
215 Объявляет — const TSharedPtr<FSidebarDrawer> DrawerToDock = SidebarWidget->FindDrawer(InDockDrawerId);
216 Если (!DrawerToDock.IsValid())
218   Завершает вызов без значения
221 Объявляет — const bool bDrawerDocked = SidebarWidget->HasDrawerDocked();
223 Если (bDrawerDocked)
225   Записывает в SidebarSlotSize значение TAttribute<float>::Create([this]() { return SidebarSizePercent; })
230 Иначе
232   Записывает в SidebarSlotSize значение {}
235 Операция — MainSplitter->AddSlot() .SizeRule(bDrawerDocked ? SSplitter::FractionOfParent : SSplitter::SizeToContent) .Value(SidebarSlotSize) .OnSlotResized(this, &SSidebarContainer::OnSidebarSlotResizing) [ GetSidebarDrawerContent(DrawerToDock.ToSharedRef()) ]
```

<a id="sym-970692"></a>

## SSidebarContainer::AddSidebarDockSlot::__anona8f907720602

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 226 · function

```
SSidebarContainer::AddSidebarDockSlot::__anona8f907720602()
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [this]
227 Возвращает SidebarSizePercent
```

<a id="sym-970693"></a>

## SSidebarContainer::RemoveSidebarDockSlot

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 244 · function

```
void SSidebarContainer::RemoveSidebarDockSlot()
```

AST · строки 244–248

```
246 Объявляет — const int32 SlotIndex = GetSidebarSlotIndex();
247 Вызывает MainSplitter->RemoveAt(SlotIndex)
```

<a id="sym-970694"></a>

## SSidebarContainer::GetContentSlotSize

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 250 · function

```
float SSidebarContainer::GetContentSlotSize() const
```

AST · строки 250–253

```
252 Возвращает ContentSizePercent
```

<a id="sym-970695"></a>

## SSidebarContainer::GetSidebarSlotSize

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 255 · function

```
float SSidebarContainer::GetSidebarSlotSize() const
```

AST · строки 255–258

```
257 Возвращает SidebarSizePercent
```

<a id="sym-970696"></a>

## SSidebarContainer::GetContentSlotIndex

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 260 · function

```
int32 SSidebarContainer::GetContentSlotIndex() const
```

AST · строки 260–272

```
262 Выбор ветви — switch (SidebarWidget->GetTabLocation())
264   Ветка ESidebarTabLocation::Right
265   Ветка ESidebarTabLocation::Bottom
266     Возвращает 0
267   Ветка ESidebarTabLocation::Left
268   Ветка ESidebarTabLocation::Top
269     Возвращает 1
271 Возвращает 0
```

<a id="sym-970697"></a>

## SSidebarContainer::GetSidebarSlotIndex

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 274 · function

```
int32 SSidebarContainer::GetSidebarSlotIndex() const
```

AST · строки 274–286

```
276 Выбор ветви — switch (SidebarWidget->GetTabLocation())
278   Ветка ESidebarTabLocation::Left
279   Ветка ESidebarTabLocation::Top
280     Возвращает 0
281   Ветка ESidebarTabLocation::Right
282   Ветка ESidebarTabLocation::Bottom
283     Возвращает 1
285 Возвращает 1
```

<a id="sym-970698"></a>

## SSidebarContainer::GetSplitterOrientation

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 288 · function

```
EOrientation SSidebarContainer::GetSplitterOrientation() const
```

AST · строки 288–300

```
290 Выбор ветви — switch (SidebarWidget->GetTabLocation())
292   Ветка ESidebarTabLocation::Left
293   Ветка ESidebarTabLocation::Right
294     Возвращает Orient_Horizontal
295   Ветка ESidebarTabLocation::Top
296   Ветка ESidebarTabLocation::Bottom
297     Возвращает Orient_Vertical
299 Возвращает Orient_Horizontal
```

<a id="sym-970699"></a>

## SSidebarContainer::GetTabLocation

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 302 · function

```
ESidebarTabLocation SSidebarContainer::GetTabLocation() const
```

Возвращает результат SidebarWidget->GetTabLocation без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 302–305

```
304 Возвращает SidebarWidget->GetTabLocation()
```

<a id="sym-970700"></a>

## SSidebarContainer::GetCurrentDrawerSize

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 307 · function

```
float SSidebarContainer::GetCurrentDrawerSize() const
```

AST · строки 307–310

```
309 Возвращает SidebarSizePercent
```

<a id="sym-970701"></a>

## SSidebarContainer::GetOverlaySize

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 312 · function

```
UE::Slate::FDeprecateVector2DResult SSidebarContainer::GetOverlaySize() const
```

AST · строки 312–315

```
314 Возвращает DrawersOverlay->GetTickSpaceGeometry().GetLocalSize()
```

<a id="sym-970702"></a>

## SSidebarContainer::AddDrawerOverlaySlot

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 317 · function

```
bool SSidebarContainer::AddDrawerOverlaySlot(const TSharedRef<FSidebarDrawer> & InDrawer)
```

AST · строки 317–346

```
319 Если (!InDrawer->DrawerWidget)
321   Возвращает false
324 Объявляет — const TSharedRef<SSidebarDrawer> DrawerWidgetRef = InDrawer->DrawerWidget.ToSharedRef();
326 Если (ClosingDrawerWidgets.Contains(DrawerWidgetRef))
328   Вызывает ClosingDrawerWidgets.Remove(DrawerWidgetRef)
330 Иначе
332   Объявляет — const ESidebarTabLocation TabLocation = SidebarWidget->GetTabLocation();
334   Операция — DrawersOverlay->AddSlot() .Padding(CalculateSlotMargin()) .HAlign(SSidebarButton::GetHAlignFromTabLocation(TabLocation)) .VAlign(SSidebarButton::GetVAlignFromTabLocation(TabLocation)) [ DrawerWidgetRef ]
343 Вызывает OpenDrawerWidgets.Add(DrawerWidgetRef)
345 Возвращает true
```

<a id="sym-970703"></a>

## SSidebarContainer::RemoveDrawerOverlaySlot

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 348 · function

```
bool SSidebarContainer::RemoveDrawerOverlaySlot(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bInAnimate)
```

AST · строки 348–371

```
350 Если (!InDrawer->DrawerWidget)
352   Возвращает false
355 Объявляет — const TSharedRef<SSidebarDrawer> DrawerWidgetRef = InDrawer->DrawerWidget.ToSharedRef();
357 Если (bInAnimate)
359   Вызывает ClosingDrawerWidgets.Add(DrawerWidgetRef)
361 Иначе
363   Вызывает ClosingDrawerWidgets.Remove(DrawerWidgetRef)
365   Вызывает DrawersOverlay->RemoveSlot(DrawerWidgetRef)
368 Вызывает OpenDrawerWidgets.Remove(DrawerWidgetRef)
370 Возвращает true
```

<a id="sym-970704"></a>

## SSidebarContainer::CloseAllDrawerWidgets

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 373 · function

```
void SSidebarContainer::CloseAllDrawerWidgets(const bool bInAnimate)
```

AST · строки 373–379

```
375 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : SidebarWidget->GetAllDrawers())
377   Вызывает CloseDrawer_Internal(Drawer, bInAnimate)
```

<a id="sym-970705"></a>

## SSidebarContainer::OnOpenPendingDrawerTimer

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 381 · function

```
EActiveTimerReturnType SSidebarContainer::OnOpenPendingDrawerTimer(const double InCurrentTime,const float InDeltaTime)
```

AST · строки 381–400

```
383 Если (const TSharedPtr<FSidebarDrawer> DrawerToOpen = PendingTabToOpen.Pin())
387   Если (GetOverlaySize().IsZero())
389     Возвращает EActiveTimerReturnType::Continue
392   Вызывает OpenDrawer_Internal(DrawerToOpen.ToSharedRef(), bAnimatePendingTabOpen)
395 Вызывает PendingTabToOpen.Reset()
396 Записывает в bAnimatePendingTabOpen значение false
397 Вызывает OpenPendingDrawerTimerHandle.Reset()
399 Возвращает EActiveTimerReturnType::Stop
```

<a id="sym-970706"></a>

## SSidebarContainer::OpenDrawerNextFrame

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 402 · function

```
void SSidebarContainer::OpenDrawerNextFrame(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bInAnimate)
```

AST · строки 402–416

```
404 Если (InDrawer->DrawerWidget.IsValid() && OpenDrawerWidgets.Contains(InDrawer->DrawerWidget))
406   Завершает вызов без значения
409 Записывает в PendingTabToOpen значение InDrawer
410 Записывает в bAnimatePendingTabOpen значение bInAnimate
412 Если (!OpenPendingDrawerTimerHandle.IsValid())
414   Записывает в OpenPendingDrawerTimerHandle значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SSidebarContainer::OnOpenPendingDrawerTimer))
```

<a id="sym-970707"></a>

## SSidebarContainer::CalculateSlotMargin

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 418 · function

```
FMargin SSidebarContainer::CalculateSlotMargin() const
```

AST · строки 418–429

```
420 Объявляет — const FGeometry SidebarGeometry = SidebarWidget->GetTickSpaceGeometry();
421 Объявляет — const float MinDrawerSize = SidebarGeometry.GetLocalSize().X - 4.f;
422 Объявляет — const FVector2D ShadowOffset(8.f, 8.f);
423 Объявляет — const ESidebarTabLocation TabLocation = SidebarWidget->GetTabLocation();
424 Возвращает FMargin( TabLocation == ESidebarTabLocation::Left ? MinDrawerSize : 0.f, -ShadowOffset.Y, TabLocation == ESidebarTabLocation::Right ? MinDrawerSize : 0.f, -ShadowOffset.Y)
```

<a id="sym-970708"></a>

## SSidebarContainer::CreateDrawerWidget

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 431 · function

```
void SSidebarContainer::CreateDrawerWidget(const TSharedRef<FSidebarDrawer> & InDrawer)
```

AST · строки 431–450

```
434 Объявляет — const FGeometry SidebarGeometry = SidebarWidget->GetTickSpaceGeometry();
435 Объявляет — const float MinDrawerSize = SidebarGeometry.GetLocalSize().X - 4.f;
436 Объявляет — const FMargin SlotPadding = CalculateSlotMargin();
437 Объявляет — const float AvailableSize = GetOverlaySize().X - SlotPadding.GetTotalSpaceAlong<Orient_Horizontal>();
438 Объявляет — const float MaxDrawerSize = AvailableSize * 0.5f;
439 Объявляет — const float TargetDrawerSize = AvailableSize * SidebarSizePercent;
441 Записывает в InDrawer->DrawerWidget значение SNew(SSidebarDrawer, InDrawer, SidebarWidget->GetTabLocation()) .MinDrawerSize(MinDrawerSize) .MaxDrawerSize(MaxDrawerSize) .TargetDrawerSize(TargetDrawerSize) .OnDrawerFocusLost(this, &SSidebarContainer::OnTabDrawerFocusLost) .OnOpenAnimationFinish(this, &SSidebarContainer::OnOpenAnimationFinish) .OnCloseAnimationFinish(this, &SSidebarContainer::OnCloseAnimationFinish) .OnDrawerSizeChanged(this, &SSidebarContainer::OnDrawerSizeChanged)
```

<a id="sym-970709"></a>

## SSidebarContainer::OpenDrawer_Internal

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 452 · function

```
void SSidebarContainer::OpenDrawer_Internal(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bInAnimate)
```

AST · строки 452–484

```
454 Если (InDrawer->DrawerWidget.IsValid() && OpenDrawerWidgets.Contains(InDrawer->DrawerWidget))
456   Завершает вызов без значения
459 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : SidebarWidget->GetAllDrawers())
461   Вызывает CloseDrawer_Internal(Drawer, false, false)
464 Вызывает PendingTabToOpen.Reset()
465 Записывает в bAnimatePendingTabOpen значение false
468 Если (!InDrawer->DrawerWidget.IsValid() || !ClosingDrawerWidgets.Contains(InDrawer->DrawerWidget))
470   Вызывает CreateDrawerWidget(InDrawer)
472 Вызывает AddDrawerOverlaySlot(InDrawer)
474 Вызывает InDrawer->DrawerWidget->Open(bInAnimate)
475 Записывает в InDrawer->bIsOpen значение true
477 Вызывает UpdateDrawerTabAppearance()
481 Вызывает FSlateApplication::Get().SetKeyboardFocus(InDrawer->DrawerWidget)
483 Вызывает BroadcastDrawerOpenClose(InDrawer, /*bOpen=*/true)
```

<a id="sym-970710"></a>

## SSidebarContainer::CloseDrawer_Internal

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 486 · function

```
void SSidebarContainer::CloseDrawer_Internal(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bInAnimate,const bool bInSummonPinnedTabIfNothingOpened)
```

AST · строки 486–511

```
489 Объявляет — const TSharedPtr<SSidebarDrawer> FoundDrawerWidget = FindOpenDrawerWidget(InDrawer);
490 Если (!FoundDrawerWidget.IsValid() || !OpenDrawerWidgets.Contains(FoundDrawerWidget) || ClosingDrawerWidgets.Contains(InDrawer->DrawerWidget))
494   Завершает вызов без значения
497 Записывает в InDrawer->bIsOpen значение false
499 Вызывает RemoveDrawerOverlaySlot(InDrawer, bInAnimate)
501 Вызывает FoundDrawerWidget->Close(bInAnimate)
503 Вызывает UpdateDrawerTabAppearance()
505 Если (bInSummonPinnedTabIfNothingOpened)
507   Вызывает SummonPinnedTabIfNothingOpened()
510 Вызывает BroadcastDrawerOpenClose(InDrawer, /*bOpen=*/false)
```

<a id="sym-970711"></a>

## SSidebarContainer::SummonPinnedTabIfNothingOpened

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 513 · function

```
void SSidebarContainer::SummonPinnedTabIfNothingOpened()
```

AST · строки 513–530

```
516 Если (GetForegroundDrawer())
518   Завершает вызов без значения
526 Если (const TSharedPtr<FSidebarDrawer> PinnedTab = FindFirstPinnedTab())
528   Вызывает OpenDrawer_Internal(PinnedTab.ToSharedRef())
```

<a id="sym-970712"></a>

## SSidebarContainer::UpdateDrawerTabAppearance

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 532 · function

```
void SSidebarContainer::UpdateDrawerTabAppearance()
```

AST · строки 532–547

```
534 Объявляет — TSharedPtr<FSidebarDrawer> OpenedDrawer;
535 Если (OpenDrawerWidgets.Num() > 0)
537   Записывает в OpenedDrawer значение OpenDrawerWidgets.Last()->GetDrawer()
540 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : SidebarWidget->GetAllDrawers())
542   Если (const TSharedPtr<SSidebarButton> TabButton = StaticCastSharedPtr<SSidebarButton>(Drawer->ButtonWidget))
544     Вызывает TabButton->UpdateAppearance(OpenedDrawer)
```

<a id="sym-970713"></a>

## SSidebarContainer::DockDrawer_Internal

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 549 · function

```
void SSidebarContainer::DockDrawer_Internal(const TSharedRef<FSidebarDrawer> & InDrawer)
```

AST · строки 549–565

```
551 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : SidebarWidget->GetAllDrawers())
553   Вызывает CloseDrawer_Internal(Drawer, false)
556 Записывает в InDrawer->bIsOpen значение true
557 Записывает в InDrawer->State.bIsPinned значение false
558 Записывает в InDrawer->State.bIsDocked значение true
560 Вызывает Reconstruct()
562 Вызывает UpdateDrawerTabAppearance()
564 Вызывает BroadcastDrawerOpenClose(InDrawer, /*bOpen=*/true)
```

<a id="sym-970714"></a>

## SSidebarContainer::UndockDrawer_Internal

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 567 · function

```
void SSidebarContainer::UndockDrawer_Internal(const TSharedRef<FSidebarDrawer> & InDrawer)
```

AST · строки 567–577

```
569 Записывает в InDrawer->bIsOpen значение false
570 Записывает в InDrawer->State.bIsDocked значение false
572 Вызывает Reconstruct()
574 Вызывает UpdateDrawerTabAppearance()
576 Вызывает BroadcastDrawerOpenClose(InDrawer, /*bOpen=*/false)
```

<a id="sym-970715"></a>

## SSidebarContainer::FindOpenDrawerWidget

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 579 · function

```
TSharedPtr<SSidebarDrawer> SSidebarContainer::FindOpenDrawerWidget(const TSharedRef<FSidebarDrawer> & InDrawer) const
```

AST · строки 579–587

```
581 Объявляет — const TSharedRef<SSidebarDrawer>* const OpenDrawWidget = OpenDrawerWidgets.FindByPredicate( [&InDrawer](const TSharedRef<SSidebarDrawer>& Drawer) { return InDrawer == Drawer->GetDrawer(); });
586 Возвращает OpenDrawWidget ? OpenDrawWidget->ToSharedPtr(): nullptr
```

<a id="sym-970716"></a>

## SSidebarContainer::FindOpenDrawerWidget::__anona8f907720702

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 583 · function

```
SSidebarContainer::FindOpenDrawerWidget::__anona8f907720702(const TSharedRef<SSidebarDrawer>& Drawer)
```

Лямбда AST · строки 583–585

```
582 Захват лямбды — [&InDrawer]
584 Возвращает InDrawer == Drawer->GetDrawer()
```

<a id="sym-970717"></a>

## SSidebarContainer::GetOpenedDrawerId

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 589 · function

```
FName SSidebarContainer::GetOpenedDrawerId() const
```

AST · строки 589–598

```
591 Если (OpenDrawerWidgets.IsEmpty())
593   Возвращает NAME_None
596 Объявляет — const TSharedRef<SSidebarDrawer> LastOpenDrawerWidget = OpenDrawerWidgets.Last();
597 Возвращает LastOpenDrawerWidget->GetDrawer()->GetUniqueId()
```

<a id="sym-970718"></a>

## SSidebarContainer::GetForegroundDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 600 · function

```
TSharedPtr<FSidebarDrawer> SSidebarContainer::GetForegroundDrawer() const
```

AST · строки 600–608

```
602 Объявляет — const int32 Index = OpenDrawerWidgets.FindLastByPredicate( [](const TSharedRef<SSidebarDrawer>& InDrawerWidget) { return InDrawerWidget->IsOpen() && !InDrawerWidget->IsClosing(); });
607 Возвращает Index == INDEX_NONE ? nullptr : OpenDrawerWidgets[Index]->GetDrawer()
```

<a id="sym-970719"></a>

## SSidebarContainer::GetForegroundDrawer::__anona8f907720802

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 604 · function

```
SSidebarContainer::GetForegroundDrawer::__anona8f907720802(const TSharedRef<SSidebarDrawer>& InDrawerWidget)
```

Лямбда AST · строки 604–606

```
603 Захват лямбды — []
605 Возвращает InDrawerWidget->IsOpen() && !InDrawerWidget->IsClosing()
```

<a id="sym-970720"></a>

## SSidebarContainer::OnTabDrawerFocusLost

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 610 · function

```
void SSidebarContainer::OnTabDrawerFocusLost(const TSharedRef<SSidebarDrawer> & InDrawerWidget)
```

AST · строки 610–627

```
612 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = InDrawerWidget->GetDrawer();
613 Если (!Drawer.IsValid())
615   Завершает вызов без значения
619 Вызывает UpdateDrawerTabAppearance()
621 Если (Drawer->State.bIsPinned)
623   Завершает вызов без значения
626 Вызывает CloseDrawer_Internal(Drawer.ToSharedRef())
```

<a id="sym-970721"></a>

## SSidebarContainer::OnOpenAnimationFinish

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 629 · function

```
void SSidebarContainer::OnOpenAnimationFinish(const TSharedRef<SSidebarDrawer> & InDrawerWidget)
```

AST · строки 629–631

```
630 Пустое тело функции.
```

<a id="sym-970722"></a>

## SSidebarContainer::OnCloseAnimationFinish

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 633 · function

```
void SSidebarContainer::OnCloseAnimationFinish(const TSharedRef<SSidebarDrawer> & InDrawerWidget)
```

AST · строки 633–636

```
635 Вызывает RemoveDrawerOverlaySlot(InDrawerWidget->GetDrawer().ToSharedRef(), false)
```

<a id="sym-970723"></a>

## SSidebarContainer::OnDrawerSizeChanged

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 638 · function

```
void SSidebarContainer::OnDrawerSizeChanged(const TSharedRef<SSidebarDrawer> & InDrawerWidget,const float InNewPixelSize)
```

AST · строки 638–656

```
640 Если (!DrawersOverlay.IsValid())
642   Завершает вызов без значения
645 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = InDrawerWidget->GetDrawer();
646 Если (!Drawer.IsValid())
648   Завершает вызов без значения
651 Объявляет — const float DrawerOverlayWidth = GetOverlaySize().X;
652 Объявляет — const float FillPercent = InNewPixelSize / DrawerOverlayWidth;
653 Записывает в SidebarSizePercent значение FillPercent
655 Вызывает SidebarWidget->OnStateChanged.ExecuteIfBound(SidebarWidget->GetState())
```

<a id="sym-970724"></a>

## SSidebarContainer::FindDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 658 · function

```
TSharedPtr<FSidebarDrawer> SSidebarContainer::FindDrawer(const FName InDrawerId) const
```

AST · строки 658–666

```
660 Объявляет — const TSharedRef<FSidebarDrawer>* const FoundDrawer = SidebarWidget->GetAllDrawers().FindByPredicate( [InDrawerId](const TSharedRef<FSidebarDrawer>& InDrawer) { return InDrawerId == InDrawer->GetUniqueId(); });
665 Возвращает FoundDrawer ? *FoundDrawer : TSharedPtr<FSidebarDrawer>()
```

<a id="sym-970725"></a>

## SSidebarContainer::FindDrawer::__anona8f907720902

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 662 · function

```
SSidebarContainer::FindDrawer::__anona8f907720902(const TSharedRef<FSidebarDrawer>& InDrawer)
```

Лямбда AST · строки 662–664

```
661 Захват лямбды — [InDrawerId]
663 Возвращает InDrawerId == InDrawer->GetUniqueId()
```

<a id="sym-970726"></a>

## SSidebarContainer::FindFirstPinnedTab

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 668 · function

```
TSharedPtr<FSidebarDrawer> SSidebarContainer::FindFirstPinnedTab() const
```

AST · строки 668–678

```
670 Перебор — for (const TSharedRef<FSidebarDrawer>& Drawer : SidebarWidget->GetAllDrawers())
672   Если (Drawer->State.bIsPinned)
674     Возвращает Drawer
677 Возвращает nullptr
```

<a id="sym-970727"></a>

## SSidebarContainer::OnContentSlotResizing

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 680 · function

```
void SSidebarContainer::OnContentSlotResizing(const float InFillPercent)
```

Выполняет присваивание ContentSizePercent из InFillPercent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 680–683

```
682 Записывает в ContentSizePercent значение InFillPercent
```

<a id="sym-970728"></a>

## SSidebarContainer::OnSidebarSlotResizing

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 685 · function

```
void SSidebarContainer::OnSidebarSlotResizing(const float InFillPercent)
```

AST · строки 685–712

```
687 Если (SidebarSizePercent < FSidebarState::AutoDockThresholdSize)
689   Вызывает FSlateApplication::Get().ReleaseAllPointerCapture()
691   Вызывает SidebarWidget->UndockAllDrawers()
693   Записывает в bWantsToAutoDock значение true
694   Записывает в ContentSizePercent значение ContentSizeBeforeResize
695   Записывает в SidebarSizePercent значение SidebarSizeBeforeResize
697   Объявляет — FSidebarState NewState = SidebarWidget->GetState();
698   Вызывает NewState.SetDrawerSizes(SidebarSizePercent, ContentSizePercent)
699   Вызывает SidebarWidget->OnStateChanged.ExecuteIfBound(NewState)
701 Иначе
704   Если (SidebarSizeBeforeResize == 0.f)
706     Записывает в ContentSizeBeforeResize значение ContentSizePercent
707     Записывает в SidebarSizeBeforeResize значение SidebarSizePercent
710   Записывает в SidebarSizePercent значение InFillPercent
```

<a id="sym-970729"></a>

## SSidebarContainer::OnSplitterResized

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 714 · function

```
void SSidebarContainer::OnSplitterResized()
```

AST · строки 714–721

```
716 Записывает в bWantsToAutoDock значение false
717 Записывает в ContentSizeBeforeResize значение 0.f
718 Записывает в SidebarSizeBeforeResize значение 0.f
720 Вызывает SidebarWidget->OnStateChanged.ExecuteIfBound(SidebarWidget->GetState())
```

<a id="sym-970730"></a>

## SSidebarContainer::BroadcastDrawerOpenClose

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarContainer.cpp, строка 723 · function

```
void SSidebarContainer::BroadcastDrawerOpenClose(const TSharedRef<FSidebarDrawer> & InDrawer,const bool bOpen)
```

AST · строки 723–734

```
725 Вызывает InDrawer->OnDrawerOpenCloseDelegate.ExecuteIfBound(InDrawer->GetUniqueId(), bOpen)
727 Объявляет — TArray<TSharedRef<ISidebarDrawerContent>> ContentSections;
728 Вызывает InDrawer->ContentSections.GenerateValueArray(ContentSections)
730 Перебор — for (const TSharedRef<ISidebarDrawerContent>& DrawerSection : ContentSections)
732   Вызывает DrawerSection->OnDrawerOpenClose(bOpen)
```

<a id="sym-970731"></a>

## SSidebarDrawer::~SSidebarDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 10 · function

```
SSidebarDrawer::~SSidebarDrawer()
```

AST · строки 10–16

```
12 Вызывает FSlateApplication::Get().OnFocusChanging().RemoveAll(this)
14 Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(AnimationThrottle)
15 Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(ResizeThrottleHandle)
```

<a id="sym-970732"></a>

## SSidebarDrawer::Construct

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 18 · function

```
void SSidebarDrawer::Construct(const FArguments & InArgs,const TSharedRef<FSidebarDrawer> & InDrawer,const ESidebarTabLocation InTabLocation)
```

AST · строки 18–49

```
20 Вызывает check(InDrawer->ContentWidget.IsValid())
22 Записывает в DrawerWeak значение InDrawer
23 Записывает в TabLocation значение InTabLocation
25 Записывает в MinDrawerSize значение InArgs._MinDrawerSize
26 Записывает в MaxDrawerSize значение InArgs._MaxDrawerSize
27 Записывает в TargetDrawerSize значение FMath::Clamp(InArgs._TargetDrawerSize, MinDrawerSize, MaxDrawerSize)
28 Записывает в ShadowOffset значение InArgs._ShadowOffset
29 Записывает в ExpanderHandleSize значение InArgs._ExpanderHandleSize
31 Записывает в OnDrawerSizeChanged значение InArgs._OnDrawerSizeChanged
32 Записывает в OnDrawerFocused значение InArgs._OnDrawerFocused
33 Записывает в OnDrawerFocusLost значение InArgs._OnDrawerFocusLost
34 Записывает в OnCloseAnimationFinish значение InArgs._OnCloseAnimationFinish
35 Записывает в OnOpenAnimationFinish значение InArgs._OnOpenAnimationFinish
37 Записывает в OpenCloseAnimation значение FCurveSequence(0.f, AnimationLength, ECurveEaseFunction::QuadOut)
39 Вызывает FSlateApplication::Get().OnFocusChanging().AddSP(this, &SSidebarDrawer::OnGlobalFocusChanging)
41 Операция — ChildSlot [ SNew(SBox) .Clipping(EWidgetClipping::ClipToBounds) [ InDrawer->ContentWidget.ToSharedRef() ] ]
```

<a id="sym-970733"></a>

## SSidebarDrawer::SetCurrentSize

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 51 · function

```
void SSidebarDrawer::SetCurrentSize(const float InSize)
```

AST · строки 51–54

```
53 Записывает в CurrentSize значение FMath::Clamp(InSize, MinDrawerSize, TargetDrawerSize)
```

<a id="sym-970734"></a>

## SSidebarDrawer::Open

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 56 · function

```
void SSidebarDrawer::Open(const bool bInAnimateOpen)
```

AST · строки 56–77

```
58 Если (!bInAnimateOpen)
60   Вызывает SetCurrentSize(TargetDrawerSize)
61   Вызывает OpenCloseAnimation.JumpToEnd()
62   Завершает вызов без значения
65 Если (OpenCloseAnimation.IsInReverse())
67   Вызывает OpenCloseAnimation.Reverse()
70 Вызывает OpenCloseAnimation.Play(AsShared(), false, OpenCloseAnimation.GetSequenceTime(), false)
72 Если (!OpenCloseTimer.IsValid())
74   Записывает в AnimationThrottle значение FSlateThrottleManager::Get().EnterResponsiveMode()
75   Записывает в OpenCloseTimer значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SSidebarDrawer::UpdateAnimation))
```

<a id="sym-970735"></a>

## SSidebarDrawer::Close

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 79 · function

```
void SSidebarDrawer::Close(const bool bInAnimateOpen)
```

AST · строки 79–98

```
81 Если (!bInAnimateOpen)
83   Вызывает SetCurrentSize(0.f)
84   Вызывает OpenCloseAnimation.JumpToStart()
85   Завершает вызов без значения
88 Если (OpenCloseAnimation.IsForward())
90   Вызывает OpenCloseAnimation.Reverse()
93 Если (!OpenCloseTimer.IsValid())
95   Записывает в AnimationThrottle значение FSlateThrottleManager::Get().EnterResponsiveMode()
96   Записывает в OpenCloseTimer значение RegisterActiveTimer(0.f, FWidgetActiveTimerDelegate::CreateSP(this, &SSidebarDrawer::UpdateAnimation))
```

<a id="sym-970736"></a>

## SSidebarDrawer::IsOpen

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 100 · function

```
bool SSidebarDrawer::IsOpen() const
```

AST · строки 100–103

```
102 Возвращает !OpenCloseAnimation.IsAtStart()
```

<a id="sym-970737"></a>

## SSidebarDrawer::IsClosing

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 105 · function

```
bool SSidebarDrawer::IsClosing() const
```

AST · строки 105–108

```
107 Возвращает OpenCloseAnimation.IsPlaying() && OpenCloseAnimation.IsInReverse()
```

<a id="sym-970738"></a>

## SSidebarDrawer::GetDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 110 · function

```
TSharedPtr<FSidebarDrawer> SSidebarDrawer::GetDrawer() const
```

Возвращает результат DrawerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает DrawerWeak.Pin()
```

<a id="sym-970739"></a>

## SSidebarDrawer::SupportsKeyboardFocus

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 115 · function

```
bool SSidebarDrawer::SupportsKeyboardFocus() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–118

```
117 Возвращает true
```

<a id="sym-970740"></a>

## SSidebarDrawer::ComputeDesiredSize

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 120 · function

```
FVector2D SSidebarDrawer::ComputeDesiredSize(const float InLayoutScaleMultiplier) const
```

AST · строки 120–132

```
122 Выбор ветви — switch (TabLocation)
124   Ветка ESidebarTabLocation::Left
125   Ветка ESidebarTabLocation::Right
126     Возвращает FVector2D(TargetDrawerSize + ShadowOffset.X, 1.f)
127   Ветка ESidebarTabLocation::Top
128   Ветка ESidebarTabLocation::Bottom
129     Возвращает FVector2D(1.f, TargetDrawerSize + ShadowOffset.Y)
131 Возвращает FVector2D::One()
```

<a id="sym-970741"></a>

## SSidebarDrawer::OnArrangeChildren

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 134 · function

```
void SSidebarDrawer::OnArrangeChildren(const FGeometry & InAllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

AST · строки 134–166

```
136 Объявляет — const EVisibility ChildVisibility = ChildSlot.GetWidget()->GetVisibility();
137 Если (!ArrangedChildren.Accepts(ChildVisibility))
139   Завершает вызов без значения
142 Объявляет — FVector2f ChildOffset;
143 Объявляет — FVector2f LocalSize;
145 Выбор ветви — switch (TabLocation)
147   Ветка ESidebarTabLocation::Left
148     Записывает в ChildOffset значение FVector2f(0.f, ShadowOffset.Y)
149     Записывает в LocalSize значение FVector2f(TargetDrawerSize, InAllottedGeometry.GetLocalSize().Y - (ShadowOffset.Y * 2))
150     Выходит из ближайшего цикла или switch — break;
151   Ветка ESidebarTabLocation::Right
152     Записывает в ChildOffset значение ShadowOffset
153     Записывает в LocalSize значение FVector2f(TargetDrawerSize, InAllottedGeometry.GetLocalSize().Y - (ShadowOffset.Y * 2))
154     Выходит из ближайшего цикла или switch — break;
155   Ветка ESidebarTabLocation::Top
156     Записывает в ChildOffset значение FVector2f(ShadowOffset.X, 0.f)
157     Записывает в LocalSize значение FVector2f(InAllottedGeometry.GetLocalSize().X - (ShadowOffset.X * 2), TargetDrawerSize)
158     Выходит из ближайшего цикла или switch — break;
159   Ветка ESidebarTabLocation::Bottom
160     Записывает в ChildOffset значение ShadowOffset
161     Записывает в LocalSize значение FVector2f(InAllottedGeometry.GetLocalSize().X - (ShadowOffset.X * 2), TargetDrawerSize)
162     Выходит из ближайшего цикла или switch — break;
165 Вызывает ArrangedChildren.AddWidget(InAllottedGeometry.MakeChild(ChildSlot.GetWidget(), ChildOffset, LocalSize))
```

<a id="sym-970742"></a>

## SSidebarDrawer::OnMouseButtonDown

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 168 · function

```
FReply SSidebarDrawer::OnMouseButtonDown(const FGeometry & InAllottedGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 168–188

```
170 Объявляет — FReply Reply = FReply::Unhandled();
172 Если (InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
174   Объявляет — const FGeometry ResizeHandleGeometry = GetResizeHandleGeometry(InAllottedGeometry);
176   Если (ResizeHandleGeometry.IsUnderLocation(InMouseEvent.GetScreenSpacePosition()))
178     Записывает в bIsResizing значение true
179     Записывает в InitialResizeGeometry значение ResizeHandleGeometry
180     Записывает в InitialSizeAtResize значение CurrentSize
181     Записывает в ResizeThrottleHandle значение FSlateThrottleManager::Get().EnterResponsiveMode()
183     Записывает в Reply значение FReply::Handled().CaptureMouse(SharedThis(this))
187 Возвращает Reply
```

<a id="sym-970743"></a>

## SSidebarDrawer::OnMouseButtonUp

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 190 · function

```
FReply SSidebarDrawer::OnMouseButtonUp(const FGeometry & InAllottedGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 190–203

```
192 Если (bIsResizing && InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton)
194   Записывает в bIsResizing значение false
195   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(ResizeThrottleHandle)
197   Вызывает OnDrawerSizeChanged.ExecuteIfBound(SharedThis(this), TargetDrawerSize)
199   Возвращает FReply::Handled().ReleaseMouseCapture()
202 Возвращает FReply::Unhandled()
```

<a id="sym-970744"></a>

## SSidebarDrawer::OnMouseMove

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 205 · function

```
FReply SSidebarDrawer::OnMouseMove(const FGeometry & InAllottedGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 205–241

```
207 Объявляет — const FGeometry ResizeHandleGeometry = GetResizeHandleGeometry(InAllottedGeometry);
209 Записывает в bIsResizeHandleHovered значение ResizeHandleGeometry.IsUnderLocation(InMouseEvent.GetScreenSpacePosition())
211 Если (bIsResizing && this->HasMouseCapture() && !InMouseEvent.GetCursorDelta().IsZero())
213   Объявляет — const FVector2f MousePosition = InMouseEvent.GetScreenSpacePosition();
214   Объявляет — const FVector2f LocalMousePosition = InitialResizeGeometry.AbsoluteToLocal(MousePosition);
216   Объявляет — float DeltaSize = 0.f;
218   Выбор ветви — switch (TabLocation)
220     Ветка ESidebarTabLocation::Left
221       Записывает в DeltaSize значение LocalMousePosition.X
222       Выходит из ближайшего цикла или switch — break;
223     Ветка ESidebarTabLocation::Right
224       Записывает в DeltaSize значение -LocalMousePosition.X
225       Выходит из ближайшего цикла или switch — break;
226     Ветка ESidebarTabLocation::Top
227       Записывает в DeltaSize значение LocalMousePosition.Y
228       Выходит из ближайшего цикла или switch — break;
229     Ветка ESidebarTabLocation::Bottom
230       Записывает в DeltaSize значение -LocalMousePosition.Y
231       Выходит из ближайшего цикла или switch — break;
234   Записывает в TargetDrawerSize значение FMath::Clamp(InitialSizeAtResize + DeltaSize, MinDrawerSize, MaxDrawerSize)
235   Вызывает SetCurrentSize(InitialSizeAtResize + DeltaSize)
237   Возвращает FReply::Handled()
240 Возвращает FReply::Unhandled()
```

<a id="sym-970745"></a>

## SSidebarDrawer::OnMouseLeave

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 243 · function

```
void SSidebarDrawer::OnMouseLeave(const FPointerEvent & InMouseEvent)
```

AST · строки 243–248

```
245 Вызывает SCompoundWidget::OnMouseLeave(InMouseEvent)
247 Записывает в bIsResizeHandleHovered значение false
```

<a id="sym-970746"></a>

## SSidebarDrawer::OnCursorQuery

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 250 · function

```
FCursorReply SSidebarDrawer::OnCursorQuery(const FGeometry & InGeometry,const FPointerEvent & InCursorEvent) const
```

AST · строки 250–266

```
252 Если (bIsResizing || bIsResizeHandleHovered)
254   Выбор ветви — switch (TabLocation)
256     Ветка ESidebarTabLocation::Left
257     Ветка ESidebarTabLocation::Right
258       Возвращает FCursorReply::Cursor(EMouseCursor::ResizeLeftRight)
259     Ветка ESidebarTabLocation::Top
260     Ветка ESidebarTabLocation::Bottom
261       Возвращает FCursorReply::Cursor(EMouseCursor::ResizeUpDown)
265 Возвращает FCursorReply::Unhandled()
```

<a id="sym-970747"></a>

## SSidebarDrawer::OnPaint

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 268 · function

```
int32 SSidebarDrawer::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

AST · строки 268–452

```
271 Объявляет — static const FSlateBrush* BackgroundBrush = FAppStyle::Get().GetBrush(TEXT("Docking.Sidebar.DrawerBackground"));
272 Объявляет — static const FSlateBrush* ShadowBrush = FAppStyle::Get().GetBrush(TEXT("Docking.Sidebar.DrawerShadow"));
273 Объявляет — static const FSlateBrush* BorderBrush = FAppStyle::Get().GetBrush(TEXT("Docking.Sidebar.Border"));
274 Объявляет — static const FSlateBrush* BorderSquareEdgeBrush;
275 Выбор ветви — switch (TabLocation)
277   Ветка ESidebarTabLocation::Left
278     Записывает в BorderSquareEdgeBrush значение FAppStyle::Get().GetBrush(TEXT("Docking.Sidebar.Border_SquareLeft"))
279     Выходит из ближайшего цикла или switch — break;
280   Ветка ESidebarTabLocation::Right
281     Записывает в BorderSquareEdgeBrush значение FAppStyle::Get().GetBrush(TEXT("Docking.Sidebar.Border_SquareRight"))
282     Выходит из ближайшего цикла или switch — break;
283   Ветка ESidebarTabLocation::Top
284   Ветка ESidebarTabLocation::Bottom
286     Записывает в BorderSquareEdgeBrush значение BorderBrush
287     Выходит из ближайшего цикла или switch — break;
289 Объявляет — static const FSplitterStyle* SplitterStyle = &FAppStyle::Get().GetWidgetStyle<FSplitterStyle>(TEXT("Splitter"));
290 Объявляет — static const FSlateColor ShadowColor = FAppStyle::Get().GetSlateColor(TEXT("Colors.Foldout"));
292 Объявляет — const FGeometry RenderTransformedChildGeometry = GetRenderTransformedGeometry(InAllottedGeometry);
293 Объявляет — const FGeometry ResizeHandleGeometry = GetResizeHandleGeometry(InAllottedGeometry);
294 Объявляет — const FVector2f LocalSize = InAllottedGeometry.GetLocalSize();
296 Объявляет — FVector2f ContentsLocalOrigin;
297 Объявляет — FVector2f ContentsLocalSize;
299 Выбор ветви — switch (TabLocation)
301   Ветка ESidebarTabLocation::Left
302     Записывает в ContentsLocalOrigin значение FVector2f(0.f, ShadowOffset.Y)
303     Записывает в ContentsLocalSize значение FVector2f(TargetDrawerSize, LocalSize.Y - (ShadowOffset.Y * 2))
304     Выходит из ближайшего цикла или switch — break;
305   Ветка ESidebarTabLocation::Right
306     Записывает в ContentsLocalOrigin значение ShadowOffset
307     Записывает в ContentsLocalSize значение FVector2f(TargetDrawerSize, LocalSize.Y - (ShadowOffset.Y * 2))
308     Выходит из ближайшего цикла или switch — break;
309   Ветка ESidebarTabLocation::Top
310   Ветка ESidebarTabLocation::Bottom
311     Записывает в ContentsLocalOrigin значение ShadowOffset
312     Записывает в ContentsLocalSize значение FVector2f(LocalSize.X - (ShadowOffset.X * 2), TargetDrawerSize)
313     Выходит из ближайшего цикла или switch — break;
316 Объявляет — const FPaintGeometry OffsetPaintGeom = RenderTransformedChildGeometry.ToPaintGeometry(ContentsLocalSize, FSlateLayoutTransform(ContentsLocalOrigin));
319 Если (bIsResizing || bIsResizeHandleHovered)
321   Объявляет — const FSlateBrush* SplitterBrush = &SplitterStyle->HandleHighlightBrush;
322   Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InLayerId, ResizeHandleGeometry.ToPaintGeometry(), SplitterBrush, ESlateDrawEffect::None, SplitterBrush->GetTint(InWidgetStyle))
332 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InLayerId++, RenderTransformedChildGeometry.ToPaintGeometry(), ShadowBrush, ESlateDrawEffect::None, ShadowBrush->GetTint(InWidgetStyle))
341 Вызывает FSlateDrawElement::MakeBox( OutDrawElements, InLayerId++, OffsetPaintGeom, BackgroundBrush, ESlateDrawEffect::None, BackgroundBrush->GetTint(InWidgetStyle))
349 Объявляет — int32 OutLayerId = SCompoundWidget::OnPaint(InArgs, RenderTransformedChildGeometry, InCullingRect, OutDrawElements, InLayerId, InWidgetStyle, bInParentEnabled);
351 Объявляет — TSharedPtr<SWidget> TabButton;
352 Если (const TSharedPtr<FSidebarDrawer> Drawer = DrawerWeak.Pin())
354   Записывает в TabButton значение Drawer->ButtonWidget
356 Если (!TabButton.IsValid())
358   Возвращает ++OutLayerId
362 Выбор ветви — switch (TabLocation)
364   Ветка ESidebarTabLocation::Left
365   Ветка ESidebarTabLocation::Right
390     Объявляет — const FGeometry TabButtonGeometry = TabButton->GetPaintSpaceGeometry();
393     Объявляет — const float BorderWidth = BorderBrush->OutlineSettings.Width;
394     Объявляет — const float TabTopY = RenderTransformedChildGeometry.AbsoluteToLocal(TabButtonGeometry.GetAbsolutePositionAtCoordinates(FVector2f::ZeroVector)).Y + 0.5f * BorderWidth;
395     Объявляет — const float TabBottomY = RenderTransformedChildGeometry.AbsoluteToLocal(TabButtonGeometry.GetAbsolutePositionAtCoordinates(FVector2f::UnitVector)).Y - 0.5f * BorderWidth;
398     Объявляет — const FVector2f NotchOffsetSize(TabButtonGeometry.GetLocalSize().X, 0.f);
399     Объявляет — const FVector2f NotchOffsetTranslate = TabLocation == ESidebarTabLocation::Left ? -NotchOffsetSize : FVector2f::ZeroVector;
400     Объявляет — const FPaintGeometry NotchOffsetPaintGeom = RenderTransformedChildGeometry.ToPaintGeometry(ContentsLocalSize + NotchOffsetSize , FSlateLayoutTransform(ContentsLocalOrigin + NotchOffsetTranslate));
404     Объявляет — const FPaintGeometry ClipAboveTabButton = RenderTransformedChildGeometry.ToPaintGeometry(FVector2f(LocalSize.X, TabTopY) , FSlateLayoutTransform(FVector2f(0.f, 0.f)));
406     Объявляет — const FPaintGeometry ClipAtTabButton = RenderTransformedChildGeometry.ToPaintGeometry(FVector2f(LocalSize.X, TabBottomY - TabTopY) , FSlateLayoutTransform(FVector2f(0.f, TabTopY)));
408     Объявляет — const FPaintGeometry ClipBelowTabButton = RenderTransformedChildGeometry.ToPaintGeometry(FVector2f(LocalSize.X, LocalSize.Y - TabBottomY) , FSlateLayoutTransform(FVector2f(0.f, TabBottomY)));
414     Объявляет — const int32 UpperCornerIndex = TabLocation == ESidebarTabLocation::Left ? 0 : 1;
415     Объявляет — const int32 LowerCornerIndex = TabLocation == ESidebarTabLocation::Left ? 3 : 2;
416     Объявляет — const bool bTabTouchesUpperCorner = TabTopY < ShadowOffset.Y + BorderBrush->OutlineSettings.CornerRadii[UpperCornerIndex];
417     Объявляет — const bool bTabTouchesLowerCorner = TabBottomY > LocalSize.Y - ShadowOffset.Y - BorderBrush->OutlineSettings.CornerRadii[LowerCornerIndex];
418     Объявляет — const FSlateBrush* AboveTabBrush = bTabTouchesUpperCorner ? BorderSquareEdgeBrush : BorderBrush;
419     Объявляет — const FSlateBrush* BelowTabBrush = bTabTouchesLowerCorner ? BorderSquareEdgeBrush : BorderBrush;
422     Вызывает OutDrawElements.PushClip(FSlateClippingZone(ClipAboveTabButton))
423     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, OutLayerId, OffsetPaintGeom, AboveTabBrush , ESlateDrawEffect::None, AboveTabBrush->GetTint(InWidgetStyle))
425     Вызывает OutDrawElements.PopClip()
428     Вызывает OutDrawElements.PushClip(FSlateClippingZone(ClipAtTabButton))
429     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, OutLayerId, NotchOffsetPaintGeom, BorderSquareEdgeBrush , ESlateDrawEffect::None, BorderSquareEdgeBrush->GetTint(InWidgetStyle))
431     Вызывает OutDrawElements.PopClip()
434     Вызывает OutDrawElements.PushClip(FSlateClippingZone(ClipBelowTabButton))
435     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, OutLayerId, OffsetPaintGeom, BelowTabBrush , ESlateDrawEffect::None, BelowTabBrush->GetTint(InWidgetStyle))
437     Вызывает OutDrawElements.PopClip()
439     Выходит из ближайшего цикла или switch — break;
440   Ветка ESidebarTabLocation::Top
441   Ветка ESidebarTabLocation::Bottom
445     Вызывает FSlateDrawElement::MakeBox(OutDrawElements, OutLayerId, OffsetPaintGeom, BorderBrush , ESlateDrawEffect::None, BorderBrush->GetTint(InWidgetStyle))
448     Выходит из ближайшего цикла или switch — break;
451 Возвращает ++OutLayerId
```

<a id="sym-970748"></a>

## SSidebarDrawer::GetRenderTransformedGeometry

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 454 · function

```
FGeometry SSidebarDrawer::GetRenderTransformedGeometry(const FGeometry & InAllottedGeometry) const
```

AST · строки 454–468

```
456 Выбор ветви — switch (TabLocation)
458   Ветка ESidebarTabLocation::Left
459     Возвращает InAllottedGeometry.MakeChild(FSlateRenderTransform(FVector2f(CurrentSize - TargetDrawerSize, 0.f)))
460   Ветка ESidebarTabLocation::Right
461     Возвращает InAllottedGeometry.MakeChild(FSlateRenderTransform(FVector2f(TargetDrawerSize - CurrentSize, 0.f)))
462   Ветка ESidebarTabLocation::Top
463     Возвращает InAllottedGeometry.MakeChild(FSlateRenderTransform(FVector2f(0.f, CurrentSize - TargetDrawerSize)))
464   Ветка ESidebarTabLocation::Bottom
465     Возвращает InAllottedGeometry.MakeChild(FSlateRenderTransform(FVector2f(0.f, TargetDrawerSize - CurrentSize)))
467 Возвращает FGeometry()
```

<a id="sym-970749"></a>

## SSidebarDrawer::GetResizeHandleGeometry

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 470 · function

```
FGeometry SSidebarDrawer::GetResizeHandleGeometry(const FGeometry & InAllottedGeometry) const
```

AST · строки 470–498

```
472 Объявляет — const FGeometry RenderTransformedGeometry = GetRenderTransformedGeometry(InAllottedGeometry);
474 Объявляет — FVector2f LocalSize;
475 Объявляет — FVector2f Translation;
477 Выбор ветви — switch (TabLocation)
479   Ветка ESidebarTabLocation::Left
480     Записывает в LocalSize значение FVector2f(ExpanderHandleSize, InAllottedGeometry.GetLocalSize().Y - (ShadowOffset.Y * 2))
481     Записывает в Translation значение FVector2f(RenderTransformedGeometry.GetLocalSize().X - ShadowOffset.X, ShadowOffset.Y)
482     Выходит из ближайшего цикла или switch — break;
483   Ветка ESidebarTabLocation::Right
484     Записывает в LocalSize значение FVector2f(ExpanderHandleSize, InAllottedGeometry.GetLocalSize().Y - (ShadowOffset.Y * 2))
485     Записывает в Translation значение ShadowOffset - FVector2f(ExpanderHandleSize, 0.f)
486     Выходит из ближайшего цикла или switch — break;
487   Ветка ESidebarTabLocation::Top
488     Записывает в LocalSize значение FVector2f(InAllottedGeometry.GetLocalSize().X - (ShadowOffset.X * 2), ExpanderHandleSize)
489     Записывает в Translation значение FVector2f(ShadowOffset.X, RenderTransformedGeometry.GetLocalSize().Y - ShadowOffset.Y)
490     Выходит из ближайшего цикла или switch — break;
491   Ветка ESidebarTabLocation::Bottom
492     Записывает в LocalSize значение FVector2f(InAllottedGeometry.GetLocalSize().X - (ShadowOffset.X * 2), ExpanderHandleSize)
493     Записывает в Translation значение ShadowOffset - FVector2f(0.f, ExpanderHandleSize)
494     Выходит из ближайшего цикла или switch — break;
497 Возвращает RenderTransformedGeometry.MakeChild(LocalSize, FSlateLayoutTransform(Translation))
```

<a id="sym-970750"></a>

## SSidebarDrawer::UpdateAnimation

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 500 · function

```
EActiveTimerReturnType SSidebarDrawer::UpdateAnimation(const double InCurrentTime,const float InDeltaTime)
```

AST · строки 500–522

```
502 Вызывает SetCurrentSize(FMath::Lerp(0.f, TargetDrawerSize, OpenCloseAnimation.GetLerp()))
504 Если (!OpenCloseAnimation.IsPlaying())
506   Если (OpenCloseAnimation.IsAtStart())
508     Вызывает OnCloseAnimationFinish.ExecuteIfBound(SharedThis(this))
510   Иначе
510     Если (OpenCloseAnimation.IsAtEnd())
512       Вызывает OnOpenAnimationFinish.ExecuteIfBound(SharedThis(this))
515   Вызывает FSlateThrottleManager::Get().LeaveResponsiveMode(AnimationThrottle)
516   Вызывает OpenCloseTimer.Reset()
518   Возвращает EActiveTimerReturnType::Stop
521 Возвращает EActiveTimerReturnType::Continue
```

<a id="sym-970751"></a>

## IsLegalWidgetFocused

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 524 · function

```
bool IsLegalWidgetFocused(const FWidgetPath & InFocusPath,const TArrayView<TSharedRef<SWidget>> & InLegalFocusWidgets)
```

AST · строки 524–535

```
526 Перебор — for (const TSharedRef<SWidget>& Widget : InLegalFocusWidgets)
528   Если (InFocusPath.ContainsWidget(&Widget.Get()))
530     Возвращает true
534 Возвращает false
```

<a id="sym-970752"></a>

## SSidebarDrawer::OnGlobalFocusChanging

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.cpp, строка 537 · function

```
void SSidebarDrawer::OnGlobalFocusChanging(const FFocusEvent & InFocusEvent,const FWeakWidgetPath & InOldFocusedWidgetPath,const TSharedPtr<SWidget> & InOldFocusedWidget,const FWidgetPath & InNewFocusedWidgetPath,const TSharedPtr<SWidget> & InNewFocusedWidget)
```

AST · строки 537–616

```
542 Объявляет — static bool bIsReEntrant = false;
543 Если (bIsReEntrant)
545   Завершает вызов без значения
547 Объявляет — TGuardValue<bool> ReEntrancyGuard(bIsReEntrant, true);
549 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = DrawerWeak.Pin();
552 Если (!Drawer || Drawer->State.bIsDocked || Drawer->State.bIsPinned || !Drawer->bIsOpen)
554   Завершает вызов без значения
558 Если (GIsSlowTask || FSlateApplication::Get().GetActiveModalWindow().IsValid())
560   Завершает вызов без значения
563 Объявляет — const TSharedRef<SSidebarDrawer> ThisWidget = SharedThis(this);
565 Объявляет — TArray<TSharedRef<SWidget>, TInlineAllocator<4>> LegalFocusWidgets;
566 Вызывает LegalFocusWidgets.Add(ThisWidget)
567 Вызывает LegalFocusWidgets.Add(ChildSlot.GetWidget())
568 Вызывает LegalFocusWidgets.Add(Drawer->ButtonWidget.ToSharedRef())
570 Объявляет — bool bShouldLoseFocus = false;
572 Если (IsLegalWidgetFocused(InNewFocusedWidgetPath, MakeArrayView(LegalFocusWidgets)))
575   Если (!IsClosing())
577     Вызывает OnDrawerFocused.ExecuteIfBound(ThisWidget)
580 Иначе
580   Если (InNewFocusedWidgetPath.IsValid())
583     Объявляет — const TSharedRef<SWindow> NewWindow = InNewFocusedWidgetPath.GetWindow();
584     Объявляет — const TSharedPtr<SWindow> ThisWindow = FSlateApplication::Get().FindWidgetWindow(ThisWidget);
587     Если (!NewWindow->IsDescendantOf(ThisWindow))
589       Если (const TSharedPtr<SWidget> MenuHost = FSlateApplication::Get().GetMenuHostWidget())
591         Объявляет — FWidgetPath MenuHostPath;
594         Вызывает FSlateApplication::Get().GeneratePathToWidgetUnchecked(MenuHost.ToSharedRef(), MenuHostPath)
596         Если (!MenuHostPath.ContainsWidget(&ChildSlot.GetWidget().Get()))
598           Записывает в bShouldLoseFocus значение true
601       Иначе
603         Записывает в bShouldLoseFocus значение true
607   Иначе
609     Записывает в bShouldLoseFocus значение true
612 Если (bShouldLoseFocus)
614   Вызывает OnDrawerFocusLost.ExecuteIfBound(ThisWidget)
```

<a id="sym-970753"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 19 · prototype

```
DECLARE_DELEGATE_OneParam(FGenericSidebarDrawerWidgetDelegate,const TSharedRef<SSidebarDrawer> &)
```

Явное объявление · строки 19–19

```
Объявляет одноадресный делегат. Аргументы объявления — (FGenericSidebarDrawerWidgetDelegate,const TSharedRef<SSidebarDrawer> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-970754"></a>

## DECLARE_DELEGATE_TwoParams

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 20 · prototype

```
DECLARE_DELEGATE_TwoParams(FOnSidebarDrawerTargetSizeChanged,const TSharedRef<SSidebarDrawer> &,float)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnSidebarDrawerTargetSizeChanged,const TSharedRef<SSidebarDrawer> &,float). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:57  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type, Param2Type))
```

<a id="sym-970755"></a>

## SSidebarDrawer::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 26 · function

```
SSidebarDrawer::SLATE_BEGIN_ARGS(SSidebarDrawer)
```

AST · строки 26–31

```
27 Инициализирует — : _ShadowOffset(FVector2f(8.f, 8.f)) , _ExpanderHandleSize(5.f)
30 Записывает в _Clipping значение EWidgetClipping::ClipToBounds
```

<a id="sym-970756"></a>

## SSidebarDrawer::SLATE_ARGUMENT

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 33 · prototype

```
SSidebarDrawer::SLATE_ARGUMENT(float,MinDrawerSize)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
The minimum size a drawer can be when opened. This unit is in window space
```

<a id="sym-970757"></a>

## SSidebarDrawer::Construct

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 56 · prototype

```
void SSidebarDrawer::Construct(const FArguments & InArgs,const TSharedRef<FSidebarDrawer> & InDrawer,const ESidebarTabLocation InTabLocation)
```

[Разбор связанной реализации](symbols-0971.md#sym-970732)

<a id="sym-970758"></a>

## SSidebarDrawer::Open

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 63 · prototype

```
void SSidebarDrawer::Open(const bool bInAnimateOpen=true)
```

[Разбор связанной реализации](symbols-0971.md#sym-970734)

Комментарий исходника

```
Opens the drawer.

@param bInAnimateOpen Whether to play an animation when opening the drawer, defaults to true.
```

<a id="sym-970759"></a>

## SSidebarDrawer::Close

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 70 · prototype

```
void SSidebarDrawer::Close(const bool bInAnimateOpen=true)
```

[Разбор связанной реализации](symbols-0971.md#sym-970735)

Комментарий исходника

```
Closes the drawer.

@param bInAnimateOpen Whether to play an animation when closing the drawer, defaults to true.
```

<a id="sym-970760"></a>

## SSidebarDrawer::IsOpen

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 73 · prototype

```
bool SSidebarDrawer::IsOpen() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970736)

Комментарий исходника

```
@return True if the drawer is open.
```

<a id="sym-970761"></a>

## SSidebarDrawer::IsClosing

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 76 · prototype

```
bool SSidebarDrawer::IsClosing() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970737)

Комментарий исходника

```
@return True if the drawer is currently playing the close animation.
```

<a id="sym-970762"></a>

## SSidebarDrawer::SetCurrentSize

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 79 · prototype

```
void SSidebarDrawer::SetCurrentSize(const float InSize)
```

[Разбор связанной реализации](symbols-0971.md#sym-970733)

Комментарий исходника

```
Sets the current size of the drawer in pixels, ignoring any open/close animation.
```

<a id="sym-970763"></a>

## SSidebarDrawer::GetDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 82 · prototype

```
TSharedPtr<FSidebarDrawer> SSidebarDrawer::GetDrawer() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970738)

Комментарий исходника

```
@return The drawer associated with this drawer widget.
```

<a id="sym-970764"></a>

## SSidebarDrawer::SupportsKeyboardFocus

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 88 · prototype

```
bool SSidebarDrawer::SupportsKeyboardFocus() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970739)

Комментарий исходника

```
~ Begin SWidget
```

<a id="sym-970765"></a>

## SSidebarDrawer::ComputeDesiredSize

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 89 · prototype

```
FVector2D SSidebarDrawer::ComputeDesiredSize(const float InLayoutScaleMultiplier) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970740)

<a id="sym-970766"></a>

## SSidebarDrawer::OnArrangeChildren

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 90 · prototype

```
void SSidebarDrawer::OnArrangeChildren(const FGeometry & InAllottedGeometry,FArrangedChildren & ArrangedChildren) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970741)

<a id="sym-970767"></a>

## SSidebarDrawer::OnMouseButtonDown

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 91 · prototype

```
FReply SSidebarDrawer::OnMouseButtonDown(const FGeometry & InAllottedGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970742)

<a id="sym-970768"></a>

## SSidebarDrawer::OnMouseButtonUp

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 92 · prototype

```
FReply SSidebarDrawer::OnMouseButtonUp(const FGeometry & InAllottedGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970743)

<a id="sym-970769"></a>

## SSidebarDrawer::OnMouseMove

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 93 · prototype

```
FReply SSidebarDrawer::OnMouseMove(const FGeometry & InAllottedGeometry,const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970744)

<a id="sym-970770"></a>

## SSidebarDrawer::OnMouseLeave

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 94 · prototype

```
void SSidebarDrawer::OnMouseLeave(const FPointerEvent & InMouseEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970745)

<a id="sym-970771"></a>

## SSidebarDrawer::OnCursorQuery

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 95 · prototype

```
FCursorReply SSidebarDrawer::OnCursorQuery(const FGeometry & InGeometry,const FPointerEvent & InCursorEvent) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970746)

<a id="sym-970772"></a>

## SSidebarDrawer::OnPaint

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 96 · prototype

```
int32 SSidebarDrawer::OnPaint(const FPaintArgs & InArgs,const FGeometry & InAllottedGeometry,const FSlateRect & InCullingRect,FSlateWindowElementList & OutDrawElements,int32 InLayerId,const FWidgetStyle & InWidgetStyle,bool bInParentEnabled) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970747)

<a id="sym-970773"></a>

## SSidebarDrawer::GetRenderTransformedGeometry

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 100 · prototype

```
FGeometry SSidebarDrawer::GetRenderTransformedGeometry(const FGeometry & InAllottedGeometry) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970748)

<a id="sym-970774"></a>

## SSidebarDrawer::GetResizeHandleGeometry

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 102 · prototype

```
FGeometry SSidebarDrawer::GetResizeHandleGeometry(const FGeometry & InAllottedGeometry) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970749)

<a id="sym-970775"></a>

## SSidebarDrawer::UpdateAnimation

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 104 · prototype

```
EActiveTimerReturnType SSidebarDrawer::UpdateAnimation(const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0971.md#sym-970750)

<a id="sym-970776"></a>

## SSidebarDrawer::OnGlobalFocusChanging

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawer.h, строка 106 · prototype

```
void SSidebarDrawer::OnGlobalFocusChanging(const FFocusEvent & InFocusEvent,const FWeakWidgetPath & InOldFocusedWidgetPath,const TSharedPtr<SWidget> & InOldFocusedWidget,const FWidgetPath & InNewFocusedWidgetPath,const TSharedPtr<SWidget> & InNewFocusedWidget)
```

[Разбор связанной реализации](symbols-0971.md#sym-970752)

<a id="sym-970777"></a>

## SSidebarDrawerContent::Construct

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.cpp, строка 15 · function

```
void SSidebarDrawerContent::Construct(const FArguments & InArgs,const TWeakPtr<FSidebarDrawer> & InOwnerDrawerWeak)
```

AST · строки 15–51

```
17 Записывает в OwnerDrawerWeak значение InOwnerDrawerWeak
19 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Fill) [ SNew(SBox) .Visibility_Lambda([this]() { return GetOrderedSections().Num() > 1 ? EVisibility::Visible : EVisibility::Collapsed; }) [ SNew(SBox) .Padding(FMargin(0.f, 4.f)) [ SAssignNew(ButtonBox, SWrapBox) .HAlign(HAlign_Center) .UseAllottedSize(true) .InnerSlotPadding(FVector2D(4.f, 4.f)) ] ] ] + SVerticalBox::Slot() .FillHeight(1.f) .VAlign(VAlign_Fill) [ SAssignNew(ContentBox, SVerticalBox) ] ]
50 Вызывает BuildContent()
```

<a id="sym-970778"></a>

## SSidebarDrawerContent::Construct::__anon386a6f2f0102

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.cpp, строка 28 · function

```
SSidebarDrawerContent::Construct::__anon386a6f2f0102()
```

Лямбда AST · строки 28–30

```
27 Захват лямбды — [this]
29 Возвращает GetOrderedSections().Num() > 1 ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-970779"></a>

## SSidebarDrawerContent::BuildContent

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.cpp, строка 53 · function

```
void SSidebarDrawerContent::BuildContent()
```

AST · строки 53–153

```
55 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = OwnerDrawerWeak.Pin();
56 Если (!Drawer.IsValid())
58   Завершает вызов без значения
61 Объявляет — TMap<FName, TSharedRef<ISidebarDrawerContent>> SortedContentDrawers;
62 Вызывает SortedContentDrawers.Reserve(Drawer->ContentSections.Num())
64 Вызывает ButtonBox->ClearChildren()
65 Вызывает ContentBox->ClearChildren()
67 Если (Drawer->ContentSections.IsEmpty())
69   Завершает вызов без значения
72 Записывает в SortedContentDrawers значение Drawer->ContentSections
73 Вызывает SortedContentDrawers.ValueSort( [](const TSharedRef<ISidebarDrawerContent>& InA, const TSharedRef<ISidebarDrawerContent>& InB) { const int32 SortOrderA = InA->GetSortOrder(); const int32 SortOrderB = InB->GetSortOrder(); if (SortOrderA == SortOrderB) { static const FName General(TEXT("General")); static const FName All(TEXT("All")); const FName SectionNameA = InA->GetSectionId(); const FName SectionNameB = InB->GetSectionId(); // General first, All last, rest alphabetical if (SectionNameA.IsEqual(General) || SectionNameB.IsEqual(All)) { return true; } if (SectionNameA.IsEqual(All) || SectionNameB.IsEqual(General)) { return false; } return SectionNameA.LexicalLess(SectionNameB); } return SortOrderA < SortOrderB; })
103 Объявляет — const TArray<TSharedRef<ISidebarDrawerContent>> OriginalSectionNamesOrder = GetOrderedSections();
104 Перебор — for (const TSharedRef<ISidebarDrawerContent>& Section : OriginalSectionNamesOrder)
106   Объявляет — const FName SectionName = Section->GetSectionId();
108   Операция — ButtonBox->AddSlot() [ SNew(SBox) .Padding(FMargin(0)) .HAlign(HAlign_Fill) .VAlign(VAlign_Fill) .Visibility(this, &SSidebarDrawerContent::GetSectionButtonVisibility, Section->AsWeak()) [ SNew(SCheckBox) .Style(FAppStyle::Get(), TEXT("DetailsView.SectionButton")) .OnCheckStateChanged(this, &SSidebarDrawerContent::OnSectionSelected, SectionName) .IsChecked(this, &SSidebarDrawerContent::GetSectionCheckBoxState, SectionName) [ SNew(STextBlock) .TextStyle(FAppStyle::Get(), TEXT("SmallText")) .Text(Section->GetSectionDisplayText()) .Justification(ETextJustify::Center) ] ] ]
130 Перебор — for (const TPair<FName, TSharedRef<ISidebarDrawerContent>>& SectionPair : SortedContentDrawers)
132   Вызывает AddContentSlot(SectionPair.Value)
135 Если (Drawer->State.SelectedSections.IsEmpty())
138   Объявляет — FName FoundSectionName;
139   Перебор — for (const TPair<FName, TSharedRef<ISidebarDrawerContent>>& Section : Drawer->ContentSections)
141     Если (Section.Value->ShouldShowSection())
143       Записывает в FoundSectionName значение Section.Value->GetSectionId()
144       Выходит из ближайшего цикла или switch — break;
148   Если (FoundSectionName != NAME_None)
150     Вызывает Drawer->State.SelectedSections.Add(FoundSectionName)
```

<a id="sym-970780"></a>

## SSidebarDrawerContent::BuildContent::__anon386a6f2f0202

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.cpp, строка 75 · function

```
SSidebarDrawerContent::BuildContent::__anon386a6f2f0202(const TSharedRef<ISidebarDrawerContent>& InA, const TSharedRef<ISidebarDrawerContent>& InB)
```

Лямбда AST · строки 75–101

```
74 Захват лямбды — []
76 Объявляет — const int32 SortOrderA = InA->GetSortOrder();
77 Объявляет — const int32 SortOrderB = InB->GetSortOrder();
79 Если (SortOrderA == SortOrderB)
81   Объявляет — static const FName General(TEXT("General"));
82   Объявляет — static const FName All(TEXT("All"));
84   Объявляет — const FName SectionNameA = InA->GetSectionId();
85   Объявляет — const FName SectionNameB = InB->GetSectionId();
88   Если (SectionNameA.IsEqual(General) || SectionNameB.IsEqual(All))
90     Возвращает true
92   Если (SectionNameA.IsEqual(All) || SectionNameB.IsEqual(General))
94     Возвращает false
97   Возвращает SectionNameA.LexicalLess(SectionNameB)
100 Возвращает SortOrderA < SortOrderB
```

<a id="sym-970781"></a>

## SSidebarDrawerContent::OnSectionSelected

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.cpp, строка 155 · function

```
void SSidebarDrawerContent::OnSectionSelected(const ECheckBoxState InCheckBoxState,const FName InSectionName)
```

AST · строки 155–196

```
157 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = OwnerDrawerWeak.Pin();
158 Если (!Drawer.IsValid())
160   Завершает вызов без значения
163 Объявляет — const FModifierKeysState ModifierKeysState = FSlateApplication::Get().GetModifierKeys();
164 Объявляет — const bool bIsModifierDown = ModifierKeysState.IsControlDown() || ModifierKeysState.IsShiftDown();
166 Если (InCheckBoxState == ECheckBoxState::Checked)
168   Если (bIsModifierDown)
170     Вызывает Drawer->State.SelectedSections.Add(InSectionName)
172   Иначе
174     Вызывает Drawer->State.SelectedSections.Reset()
175     Вызывает Drawer->State.SelectedSections.Add(InSectionName)
178 Иначе
180   Если (bIsModifierDown)
182     Вызывает Drawer->State.SelectedSections.Remove(InSectionName)
185     Если (Drawer->State.SelectedSections.IsEmpty())
187       Вызывает Drawer->State.SelectedSections.Add(InSectionName)
190   Иначе
192     Вызывает Drawer->State.SelectedSections.Reset()
193     Вызывает Drawer->State.SelectedSections.Add(InSectionName)
```

<a id="sym-970782"></a>

## SSidebarDrawerContent::IsSectionSelected

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.cpp, строка 198 · function

```
bool SSidebarDrawerContent::IsSectionSelected(const FName InSectionName) const
```

AST · строки 198–202

```
200 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = OwnerDrawerWeak.Pin();
201 Возвращает Drawer.IsValid() && Drawer->State.SelectedSections.Contains(InSectionName)
```

<a id="sym-970783"></a>

## SSidebarDrawerContent::ShouldShowSection

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.cpp, строка 204 · function

```
bool SSidebarDrawerContent::ShouldShowSection(const TWeakPtr<ISidebarDrawerContent> & InSectionWeak) const
```

AST · строки 204–208

```
206 Объявляет — const TSharedPtr<ISidebarDrawerContent> Section = InSectionWeak.Pin();
207 Возвращает Section.IsValid() && Section->ShouldShowSection()
```

<a id="sym-970784"></a>

## SSidebarDrawerContent::GetSectionButtonVisibility

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.cpp, строка 210 · function

```
EVisibility SSidebarDrawerContent::GetSectionButtonVisibility(TWeakPtr<ISidebarDrawerContent> InSectionWeak) const
```

AST · строки 210–213

```
212 Возвращает ShouldShowSection(InSectionWeak) ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-970785"></a>

## SSidebarDrawerContent::GetSectionContentVisibility

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.cpp, строка 215 · function

```
EVisibility SSidebarDrawerContent::GetSectionContentVisibility(const FName InSectionName,TWeakPtr<ISidebarDrawerContent> InSectionWeak) const
```

AST · строки 215–220

```
217 Возвращает IsSectionSelected(InSectionName) && ShouldShowSection(InSectionWeak) ? EVisibility::SelfHitTestInvisible : EVisibility::Collapsed
```

<a id="sym-970786"></a>

## SSidebarDrawerContent::GetSectionCheckBoxState

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.cpp, строка 222 · function

```
ECheckBoxState SSidebarDrawerContent::GetSectionCheckBoxState(const FName InSectionName) const
```

AST · строки 222–225

```
224 Возвращает IsSectionSelected(InSectionName) ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-970787"></a>

## SSidebarDrawerContent::GetOrderedSections

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.cpp, строка 227 · function

```
TArray<TSharedRef<ISidebarDrawerContent>> SSidebarDrawerContent::GetOrderedSections() const
```

AST · строки 227–251

```
229 Объявляет — const TSharedPtr<FSidebarDrawer> Drawer = OwnerDrawerWeak.Pin();
230 Если (!Drawer.IsValid())
232   Возвращает {}
235 Объявляет — TArray<TSharedRef<ISidebarDrawerContent>> OrderedSections;
237 Перебор — for (const TPair<FName, TSharedRef<ISidebarDrawerContent>>& SectionPair : Drawer->ContentSections)
239   Объявляет — const bool bContains = OrderedSections.ContainsByPredicate( [&SectionPair](const TSharedRef<ISidebarDrawerContent>& InOther) { return SectionPair.Value->GetSectionId() == InOther->GetSectionId(); });
244   Если (!bContains)
246     Вызывает OrderedSections.Add(SectionPair.Value)
250 Возвращает MoveTemp(OrderedSections)
```

<a id="sym-970788"></a>

## SSidebarDrawerContent::GetOrderedSections::__anon386a6f2f0302

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.cpp, строка 241 · function

```
SSidebarDrawerContent::GetOrderedSections::__anon386a6f2f0302(const TSharedRef<ISidebarDrawerContent>& InOther)
```

Лямбда AST · строки 241–243

```
240 Захват лямбды — [&SectionPair]
242 Возвращает SectionPair.Value->GetSectionId() == InOther->GetSectionId()
```

<a id="sym-970789"></a>

## SSidebarDrawerContent::AddContentSlot

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.cpp, строка 253 · function

```
void SSidebarDrawerContent::AddContentSlot(const TSharedRef<ISidebarDrawerContent> & InDrawerContent)
```

AST · строки 253–275

```
255 Объявляет — SVerticalBox::FScopedWidgetSlotArguments Slot = ContentBox->AddSlot();
256 Операция — Slot.Padding(0.f, 0.f, 0.f, 2.f) [ SNew(SBox) .Visibility(this, &SSidebarDrawerContent::GetSectionContentVisibility , InDrawerContent->GetSectionId(), InDrawerContent->AsWeak()) [ InDrawerContent->CreateContentWidget() ] ]
266 Объявляет — const TOptional<float> FillHeight = InDrawerContent->GetSectionFillHeight();
267 Если (FillHeight.IsSet())
269   Вызывает Slot.FillHeight(FillHeight.GetValue())
271 Иначе
273   Вызывает Slot.AutoHeight()
```

<a id="sym-970790"></a>

## SSidebarDrawerContent::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.h, строка 20 · function

```
SSidebarDrawerContent::SLATE_BEGIN_ARGS(SSidebarDrawerContent)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-970791"></a>

## SSidebarDrawerContent::SLATE_END_ARGS

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.h, строка 21 · prototype

```
SSidebarDrawerContent::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-970792"></a>

## SSidebarDrawerContent::BuildContent

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.h, строка 25 · prototype

```
void SSidebarDrawerContent::BuildContent()
```

[Разбор связанной реализации](symbols-0971.md#sym-970779)

<a id="sym-970793"></a>

## SSidebarDrawerContent::OnSectionSelected

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.h, строка 28 · prototype

```
void SSidebarDrawerContent::OnSectionSelected(const ECheckBoxState InCheckBoxState,const FName InSectionName)
```

[Разбор связанной реализации](symbols-0971.md#sym-970781)

<a id="sym-970794"></a>

## SSidebarDrawerContent::IsSectionSelected

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.h, строка 30 · prototype

```
bool SSidebarDrawerContent::IsSectionSelected(const FName InSectionName) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970782)

<a id="sym-970795"></a>

## SSidebarDrawerContent::ShouldShowSection

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.h, строка 32 · prototype

```
bool SSidebarDrawerContent::ShouldShowSection(const TWeakPtr<ISidebarDrawerContent> & InSectionWeak) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970783)

<a id="sym-970796"></a>

## SSidebarDrawerContent::GetSectionButtonVisibility

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.h, строка 34 · prototype

```
EVisibility SSidebarDrawerContent::GetSectionButtonVisibility(TWeakPtr<ISidebarDrawerContent> InSectionWeak) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970784)

<a id="sym-970797"></a>

## SSidebarDrawerContent::GetSectionContentVisibility

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.h, строка 36 · prototype

```
EVisibility SSidebarDrawerContent::GetSectionContentVisibility(const FName InSectionName,TWeakPtr<ISidebarDrawerContent> InSectionWeak) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970785)

<a id="sym-970798"></a>

## SSidebarDrawerContent::GetSectionCheckBoxState

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.h, строка 38 · prototype

```
ECheckBoxState SSidebarDrawerContent::GetSectionCheckBoxState(const FName InSectionName) const
```

[Разбор связанной реализации](symbols-0971.md#sym-970786)

<a id="sym-970799"></a>

## SSidebarDrawerContent::GetOrderedSections

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.h, строка 40 · prototype

```
TArray<TSharedRef<ISidebarDrawerContent>> SSidebarDrawerContent::GetOrderedSections() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970787)

<a id="sym-970800"></a>

## SSidebarDrawerContent::AddContentSlot

Source/Developer/ToolWidgets/Private/Sidebar/SSidebarDrawerContent.h, строка 42 · prototype

```
void SSidebarDrawerContent::AddContentSlot(const TSharedRef<ISidebarDrawerContent> & InDrawerContent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970789)

<a id="sym-970801"></a>

## USidebarButtonMenuContext::Init

Source/Developer/ToolWidgets/Private/Sidebar/SidebarButtonMenuContext.h, строка 17 · function

```
void USidebarButtonMenuContext::Init(const TWeakPtr<SSidebar> & InSidebarWeak,const TWeakPtr<FSidebarDrawer> & InDrawerWeak)
```

AST · строки 17–21

```
19 Записывает в SidebarWeak значение InSidebarWeak
20 Записывает в DrawerWeak значение InDrawerWeak
```

<a id="sym-970802"></a>

## USidebarButtonMenuContext::GetSidebarWidget

Source/Developer/ToolWidgets/Private/Sidebar/SidebarButtonMenuContext.h, строка 23 · function

```
TSharedPtr<SSidebar> USidebarButtonMenuContext::GetSidebarWidget() const
```

Возвращает результат SidebarWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает SidebarWeak.Pin()
```

<a id="sym-970803"></a>

## USidebarButtonMenuContext::GetDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SidebarButtonMenuContext.h, строка 28 · function

```
TSharedPtr<FSidebarDrawer> USidebarButtonMenuContext::GetDrawer() const
```

Возвращает результат DrawerWeak.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает DrawerWeak.Pin()
```

<a id="sym-970804"></a>

## FSidebarDrawer::FSidebarDrawer

Source/Developer/ToolWidgets/Private/Sidebar/SidebarDrawer.h, строка 19 · function

```
FSidebarDrawer::FSidebarDrawer(FSidebarDrawerConfig && InDrawerConfig)
```

AST · строки 19–21

```
20 Инициализирует — : Config(MoveTemp(InDrawerConfig))
21 Пустое тело функции.
```

<a id="sym-970805"></a>

## FSidebarDrawer::operator ==

Source/Developer/ToolWidgets/Private/Sidebar/SidebarDrawer.h, строка 23 · function

```
bool FSidebarDrawer::operator ==(const FName InOtherId) const
```

Результат определяет оператор == для левого операнда Config.UniqueId и правого операнда InOtherId.

AST · строки 23–26

```
25 Возвращает Config.UniqueId == InOtherId
```

<a id="sym-970806"></a>

## FSidebarDrawer::operator !=

Source/Developer/ToolWidgets/Private/Sidebar/SidebarDrawer.h, строка 28 · function

```
bool FSidebarDrawer::operator !=(const FName InOtherId) const
```

Результат определяет оператор != для левого операнда Config.UniqueId и правого операнда InOtherId.

AST · строки 28–31

```
30 Возвращает Config.UniqueId != InOtherId
```

<a id="sym-970807"></a>

## FSidebarDrawer::operator ==

Source/Developer/ToolWidgets/Private/Sidebar/SidebarDrawer.h, строка 33 · function

```
bool FSidebarDrawer::operator ==(const FSidebarDrawer & InOther) const
```

Результат определяет оператор == для левого операнда Config и правого операнда InOther.Config.

AST · строки 33–36

```
35 Возвращает Config == InOther.Config
```

<a id="sym-970808"></a>

## FSidebarDrawer::operator !=

Source/Developer/ToolWidgets/Private/Sidebar/SidebarDrawer.h, строка 38 · function

```
bool FSidebarDrawer::operator !=(const FSidebarDrawer & InOther) const
```

Результат определяет оператор != для левого операнда Config и правого операнда InOther.Config.

AST · строки 38–41

```
40 Возвращает Config != InOther.Config
```

<a id="sym-970809"></a>

## FSidebarDrawer::GetUniqueId

Source/Developer/ToolWidgets/Private/Sidebar/SidebarDrawer.h, строка 43 · function

```
FName FSidebarDrawer::GetUniqueId() const
```

AST · строки 43–46

```
45 Возвращает Config.UniqueId
```

<a id="sym-970810"></a>

## FSidebarState::IsValid

Source/Developer/ToolWidgets/Private/Sidebar/SidebarState.cpp, строка 7 · function

```
bool FSidebarState::IsValid() const
```

AST · строки 7–10

```
9 Возвращает !(bHidden == false && DrawerSize == 0.f && DrawerStates.IsEmpty())
```

<a id="sym-970811"></a>

## FSidebarState::IsHidden

Source/Developer/ToolWidgets/Private/Sidebar/SidebarState.cpp, строка 12 · function

```
bool FSidebarState::IsHidden() const
```

AST · строки 12–15

```
14 Возвращает bHidden
```

<a id="sym-970812"></a>

## FSidebarState::IsVisible

Source/Developer/ToolWidgets/Private/Sidebar/SidebarState.cpp, строка 17 · function

```
bool FSidebarState::IsVisible() const
```

Возвращает результат применения оператора ! к bHidden.

AST · строки 17–20

```
19 Возвращает !bHidden
```

<a id="sym-970813"></a>

## FSidebarState::SetHidden

Source/Developer/ToolWidgets/Private/Sidebar/SidebarState.cpp, строка 22 · function

```
void FSidebarState::SetHidden(const bool bInHidden)
```

Выполняет присваивание bHidden из bInHidden. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 22–25

```
24 Записывает в bHidden значение bInHidden
```

<a id="sym-970814"></a>

## FSidebarState::SetVisible

Source/Developer/ToolWidgets/Private/Sidebar/SidebarState.cpp, строка 27 · function

```
void FSidebarState::SetVisible(const bool bInVisible)
```

AST · строки 27–30

```
29 Записывает в bHidden значение !bInVisible
```

<a id="sym-970815"></a>

## FSidebarState::GetDrawerSize

Source/Developer/ToolWidgets/Private/Sidebar/SidebarState.cpp, строка 32 · function

```
float FSidebarState::GetDrawerSize() const
```

AST · строки 32–35

```
34 Возвращает (DrawerSize <= MinSize) ? DefaultSize : DrawerSize
```

<a id="sym-970816"></a>

## FSidebarState::SetDrawerSize

Source/Developer/ToolWidgets/Private/Sidebar/SidebarState.cpp, строка 37 · function

```
void FSidebarState::SetDrawerSize(const float InSize)
```

Выполняет присваивание DrawerSize из InSize. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 37–40

```
39 Записывает в DrawerSize значение InSize
```

<a id="sym-970817"></a>

## FSidebarState::GetDrawerSizes

Source/Developer/ToolWidgets/Private/Sidebar/SidebarState.cpp, строка 42 · function

```
void FSidebarState::GetDrawerSizes(float & OutDrawerSize,float & OutContentSize) const
```

AST · строки 42–52

```
44 Записывает в OutDrawerSize значение (OutDrawerSize <= MinSize) ? DefaultSize : DrawerSize
45 Записывает в OutContentSize значение (OutContentSize <= MinSize) ? DefaultSize : ContentSize
47 Объявляет — const float TotalSize = OutDrawerSize + OutContentSize;
48 Если (TotalSize < 1.f)
50   Записывает в OutContentSize значение 1.f - OutDrawerSize
```

<a id="sym-970818"></a>

## FSidebarState::SetDrawerSizes

Source/Developer/ToolWidgets/Private/Sidebar/SidebarState.cpp, строка 54 · function

```
void FSidebarState::SetDrawerSizes(const float InDrawerSize,const float InContentSize)
```

AST · строки 54–58

```
56 Записывает в DrawerSize значение InDrawerSize
57 Записывает в ContentSize значение InContentSize
```

<a id="sym-970819"></a>

## FSidebarState::GetDrawerStates

Source/Developer/ToolWidgets/Private/Sidebar/SidebarState.cpp, строка 60 · function

```
const TArray<FSidebarDrawerState> & FSidebarState::GetDrawerStates() const
```

Границы Ctags · строки 60–63

```
62 Возвращает DrawerStates
```

<a id="sym-970820"></a>

## FSidebarState::FindOrAddDrawerState

Source/Developer/ToolWidgets/Private/Sidebar/SidebarState.cpp, строка 65 · function

```
FSidebarDrawerState & FSidebarState::FindOrAddDrawerState(const FSidebarDrawerState & InDrawerState)
```

Границы Ctags · строки 65–75

```
67 Перебор — for (FSidebarDrawerState& State : DrawerStates)
69   Если (State.DrawerId == InDrawerState.DrawerId)
71     Возвращает State
74 Возвращает DrawerStates.Add_GetRef(InDrawerState)
```

<a id="sym-970821"></a>

## FSidebarState::FindDrawerState

Source/Developer/ToolWidgets/Private/Sidebar/SidebarState.cpp, строка 77 · function

```
const FSidebarDrawerState * FSidebarState::FindDrawerState(const FSidebarDrawerState & InDrawerState)
```

AST · строки 77–87

```
79 Перебор — for (FSidebarDrawerState& State : DrawerStates)
81   Если (State.DrawerId == InDrawerState.DrawerId)
83     Возвращает &State
86 Возвращает nullptr
```

<a id="sym-970822"></a>

## FSidebarState::SaveDrawerState

Source/Developer/ToolWidgets/Private/Sidebar/SidebarState.cpp, строка 89 · function

```
void FSidebarState::SaveDrawerState(const FSidebarDrawerState & InState)
```

AST · строки 89–100

```
91 Перебор — for (FSidebarDrawerState& State : DrawerStates)
93   Если (State.DrawerId.IsEqual(InState.DrawerId))
95     Записывает в State значение InState
96     Завершает вызов без значения
99 Вызывает DrawerStates.Add(InState)
```

<a id="sym-970823"></a>

## FToolWidgetsModule::StartupModule

Source/Developer/ToolWidgets/Private/ToolWidgetsModule.cpp, строка 14 · function

```
void FToolWidgetsModule::StartupModule()
```

Передаёт управление FDialogCommands::Register без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–18

```
17 Вызывает FDialogCommands::Register()
```

<a id="sym-970824"></a>

## FToolWidgetsModule::ShutdownModule

Source/Developer/ToolWidgets/Private/ToolWidgetsModule.cpp, строка 19 · function

```
void FToolWidgetsModule::ShutdownModule()
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-970825"></a>

## IMPLEMENT_MODULE

Source/Developer/ToolWidgets/Private/ToolWidgetsModule.cpp, строка 23 · prototype

```
IMPLEMENT_MODULE(FToolWidgetsModule,ToolWidgets)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-970826"></a>

## UE::ToolWidgets::Private::LexToName

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 11 · function

```
FName UE::ToolWidgets::Private::LexToName(const EActionButtonType ActionButtonType)
```

AST · строки 11–28

```
13 Объявляет — static const TMap<EActionButtonType, const FName> Lookup = { { EActionButtonType::Default, TEXT("Default") }, { EActionButtonType::Simple, TEXT("Simple") }, { EActionButtonType::Primary, TEXT("Primary") }, { EActionButtonType::Positive, TEXT("Positive") }, { EActionButtonType::Warning, TEXT("Warning") }, { EActionButtonType::Error, TEXT("Error") }, };
22 Если (const FName* FoundName = Lookup.Find(ActionButtonType))
24   Возвращает *FoundName
27 Возвращает TEXT("Invalid")
```

<a id="sym-970827"></a>

## UE::ToolWidgets::Private::NameToEnum

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 30 · function

```
EActionButtonType UE::ToolWidgets::Private::NameToEnum(const FName ActionButtonTypeName)
```

AST · строки 30–47

```
32 Объявляет — static const TMap<const FName, EActionButtonType> Lookup = { { TEXT("Default"), EActionButtonType::Default }, { TEXT("Simple"), EActionButtonType::Simple }, { TEXT("Primary"), EActionButtonType::Primary }, { TEXT("Positive"), EActionButtonType::Positive }, { TEXT("Warning"), EActionButtonType::Warning }, { TEXT("Error"), EActionButtonType::Error }, };
41 Если (const EActionButtonType* FoundEnum = Lookup.Find(ActionButtonTypeName))
43   Возвращает *FoundEnum
46 Возвращает EActionButtonType::Default
```

<a id="sym-970828"></a>

## FActionButtonStyle::FActionButtonStyle

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 53 · function

```
FActionButtonStyle::FActionButtonStyle()
```

AST · строки 53–57

```
54 Инициализирует — : bHasDownArrow(false) , HorizontalContentAlignment(HAlign_Center)
56 Пустое тело функции.
```

<a id="sym-970829"></a>

## FActionButtonStyle::GetResources

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 59 · function

```
void FActionButtonStyle::GetResources(TArray<const FSlateBrush * > & OutBrushes) const
```

AST · строки 59–69

```
61 Если (IconBrush.IsSet())
63   Вызывает OutBrushes.Add(&IconBrush.GetValue())
66 Вызывает ButtonStyle.GetResources(OutBrushes)
67 Вызывает ComboButtonStyle.GetResources(OutBrushes)
68 Вызывает TextBlockStyle.GetResources(OutBrushes)
```

<a id="sym-970830"></a>

## FActionButtonStyle::GetDefault

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 71 · function

```
const FActionButtonStyle & FActionButtonStyle::GetDefault()
```

Границы Ctags · строки 71–75

```
73 Объявляет — static FActionButtonStyle Default;
74 Возвращает Default
```

<a id="sym-970831"></a>

## FActionButtonStyle::GetTypeName

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 77 · function

```
const FName FActionButtonStyle::GetTypeName() const
```

AST · строки 77–80

```
79 Возвращает TypeName
```

<a id="sym-970832"></a>

## FActionButtonStyle::GetActionButtonType

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 82 · function

```
EActionButtonType FActionButtonStyle::GetActionButtonType() const
```

Возвращает результат UE::ToolWidgets::Private::NameToEnum с аргументами ActionButtonType. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 82–85

```
84 Возвращает UE::ToolWidgets::Private::NameToEnum(ActionButtonType)
```

<a id="sym-970833"></a>

## FActionButtonStyle::SetActionButtonType

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 87 · function

```
FActionButtonStyle & FActionButtonStyle::SetActionButtonType(const EActionButtonType InActionButtonType)
```

Границы Ctags · строки 87–91

```
89 Записывает в ActionButtonType значение UE::ToolWidgets::Private::LexToName(InActionButtonType)
90 Возвращает *this
```

<a id="sym-970834"></a>

## FActionButtonStyle::SetButtonStyle

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 93 · function

```
FActionButtonStyle & FActionButtonStyle::SetButtonStyle(const FButtonStyle & InButtonStyle)
```

Границы Ctags · строки 93–97

```
95 Записывает в ButtonStyle значение InButtonStyle
96 Возвращает *this
```

<a id="sym-970835"></a>

## FActionButtonStyle::GetIconButtonStyle

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 99 · function

```
const FButtonStyle & FActionButtonStyle::GetIconButtonStyle() const
```

Возвращает результат IconButtonStyle.Get с аргументами ButtonStyle. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 99–102

```
101 Возвращает IconButtonStyle.Get(ButtonStyle)
```

<a id="sym-970836"></a>

## FActionButtonStyle::SetIconButtonStyle

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 104 · function

```
FActionButtonStyle & FActionButtonStyle::SetIconButtonStyle(const FButtonStyle & InButtonStyle)
```

Границы Ctags · строки 104–108

```
106 Записывает в IconButtonStyle значение InButtonStyle
107 Возвращает *this
```

<a id="sym-970837"></a>

## FActionButtonStyle::GetButtonContentPadding

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 110 · function

```
FMargin FActionButtonStyle::GetButtonContentPadding() const
```

AST · строки 110–119

```
112 Объявляет — static const FMargin DefaultButtonContentPadding = FMargin( UE::ToolWidgets::Private::FToolWidgetsStylePrivate::FActionButton::DefaultHorizontalPadding, UE::ToolWidgets::Private::FToolWidgetsStylePrivate::FActionButton::DefaultVerticalPadding);
116 Возвращает ButtonContentPadding.IsSet() ? ButtonContentPadding.GetValue() : DefaultButtonContentPadding
```

<a id="sym-970838"></a>

## FActionButtonStyle::GetComboButtonContentPadding

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 121 · function

```
FMargin FActionButtonStyle::GetComboButtonContentPadding() const
```

AST · строки 121–126

```
123 Возвращает ComboButtonContentPadding.IsSet() ? ComboButtonContentPadding.GetValue() : ComboButtonStyle.ContentPadding
```

<a id="sym-970839"></a>

## FActionButtonStyle::SetButtonContentPadding

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 128 · function

```
FActionButtonStyle & FActionButtonStyle::SetButtonContentPadding(const FMargin & InContentPadding)
```

Границы Ctags · строки 128–132

```
130 Записывает в ButtonContentPadding значение InContentPadding
131 Возвращает *this
```

<a id="sym-970840"></a>

## FActionButtonStyle::SetComboButtonStyle

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 134 · function

```
FActionButtonStyle & FActionButtonStyle::SetComboButtonStyle(const FComboButtonStyle & InComboButtonStyle)
```

Границы Ctags · строки 134–138

```
136 Записывает в ComboButtonStyle значение InComboButtonStyle
137 Возвращает *this
```

<a id="sym-970841"></a>

## FActionButtonStyle::SetHasDownArrow

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 140 · function

```
FActionButtonStyle & FActionButtonStyle::SetHasDownArrow(const bool & bInHasDownArrow)
```

Границы Ctags · строки 140–144

```
142 Записывает в bHasDownArrow значение bInHasDownArrow
143 Возвращает *this
```

<a id="sym-970842"></a>

## FActionButtonStyle::SetComboButtonContentPadding

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 146 · function

```
FActionButtonStyle & FActionButtonStyle::SetComboButtonContentPadding(const FMargin & InContentPadding)
```

Границы Ctags · строки 146–150

```
148 Записывает в ComboButtonContentPadding значение InContentPadding
149 Возвращает *this
```

<a id="sym-970843"></a>

## FActionButtonStyle::SetHorizontalContentAlignment

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 152 · function

```
FActionButtonStyle & FActionButtonStyle::SetHorizontalContentAlignment(const EHorizontalAlignment & InAlignment)
```

Границы Ctags · строки 152–156

```
154 Записывает в HorizontalContentAlignment значение InAlignment
155 Возвращает *this
```

<a id="sym-970844"></a>

## FActionButtonStyle::SetTextBlockStyle

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 158 · function

```
FActionButtonStyle & FActionButtonStyle::SetTextBlockStyle(const FTextBlockStyle & InTextBlockStyle)
```

Границы Ctags · строки 158–162

```
160 Записывает в TextBlockStyle значение InTextBlockStyle
161 Возвращает *this
```

<a id="sym-970845"></a>

## FActionButtonStyle::SetIconBrush

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 164 · function

```
FActionButtonStyle & FActionButtonStyle::SetIconBrush(const FSlateBrush & InIconBrush)
```

Границы Ctags · строки 164–168

```
166 Записывает в IconBrush значение InIconBrush
167 Возвращает *this
```

<a id="sym-970846"></a>

## FActionButtonStyle::SetIconColorAndOpacity

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 170 · function

```
FActionButtonStyle & FActionButtonStyle::SetIconColorAndOpacity(const FSlateColor & InIconColorAndOpacity)
```

Границы Ctags · строки 170–174

```
172 Записывает в IconColorAndOpacity значение InIconColorAndOpacity
173 Возвращает *this
```

<a id="sym-970847"></a>

## FActionButtonStyle::SetIconNormalPadding

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 176 · function

```
FActionButtonStyle & FActionButtonStyle::SetIconNormalPadding(const FMargin & InIconNormalPadding)
```

Границы Ctags · строки 176–180

```
178 Записывает в IconNormalPadding значение InIconNormalPadding
179 Возвращает *this
```

<a id="sym-970848"></a>

## FActionButtonStyle::SetIconPressedPadding

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 182 · function

```
FActionButtonStyle & FActionButtonStyle::SetIconPressedPadding(const FMargin & InIconPressedPadding)
```

Границы Ctags · строки 182–186

```
184 Записывает в IconPressedPadding значение InIconPressedPadding
185 Возвращает *this
```

<a id="sym-970849"></a>

## FActionButtonStyle::UnlinkColors

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 188 · function

```
void FActionButtonStyle::UnlinkColors()
```

AST · строки 188–193

```
190 Вызывает ButtonStyle.UnlinkColors()
191 Вызывает ComboButtonStyle.UnlinkColors()
192 Вызывает TextBlockStyle.UnlinkColors()
```

<a id="sym-970850"></a>

## UToolSlateWidgetTypesFunctionLibrary::GetActionButtonTypeNames

Source/Developer/ToolWidgets/Private/ToolWidgetsSlateTypes.cpp, строка 196 · function

```
const TArray<FName> & UToolSlateWidgetTypesFunctionLibrary::GetActionButtonTypeNames()
```

Границы Ctags · строки 196–208

```
198 Объявляет — static const TArray<FName> ActionButtonTypeNames = { TEXT("Default"), TEXT("Simple"), TEXT("Primary"), TEXT("Positive"), TEXT("Warning"), TEXT("Error"), };
207 Возвращает ActionButtonTypeNames
```

<a id="sym-970851"></a>

## UE::ToolWidgets::Private::ModifyContentPadding

Source/Developer/ToolWidgets/Private/ToolWidgetsStyle.cpp, строка 16 · function

```
FMargin UE::ToolWidgets::Private::ModifyContentPadding(const FButtonStyle & InButtonStyle,const FMargin & InContentPadding)
```

AST · строки 16–21

```
18 Объявляет — FMargin ContentPadding = InContentPadding;
19 Записывает в ContentPadding.Top значение ContentPadding.Bottom = InButtonStyle.NormalPadding.Top
20 Возвращает ContentPadding
```

<a id="sym-970852"></a>

## UE::ToolWidgets::Private::ModifyContentPadding

Source/Developer/ToolWidgets/Private/ToolWidgetsStyle.cpp, строка 23 · function

```
FMargin UE::ToolWidgets::Private::ModifyContentPadding(const FComboButtonStyle & InComboButtonStyle,const FMargin & InContentPadding)
```

Возвращает результат ModifyContentPadding с аргументами InComboButtonStyle.ButtonStyle, InContentPadding. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–26

```
25 Возвращает ModifyContentPadding(InComboButtonStyle.ButtonStyle, InContentPadding)
```

<a id="sym-970853"></a>

## UE::ToolWidgets::FToolWidgetsStyle::Get

Source/Developer/ToolWidgets/Private/ToolWidgetsStyle.cpp, строка 31 · function

```
FToolWidgetsStyle & UE::ToolWidgets::FToolWidgetsStyle::Get()
```

Границы Ctags · строки 31–35

```
33 Объявляет — static FToolWidgetsStyle Instance;
34 Возвращает Instance
```

<a id="sym-970854"></a>

## UE::ToolWidgets::FToolWidgetsStyle::FToolWidgetsStyle

Source/Developer/ToolWidgets/Private/ToolWidgetsStyle.cpp, строка 37 · function

```
UE::ToolWidgets::FToolWidgetsStyle::FToolWidgetsStyle()
```

AST · строки 37–150

```
38 Инициализирует — : FSlateStyleSet(StyleName)
40 Вызывает SetParentStyleName(FAppStyle::GetAppStyleSetName())
42 Вызывает SetContentRoot(FPaths::EngineContentDir() / TEXT("Editor/Slate"))
43 Вызывает SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
47 Объявляет — using namespace Private;
49 Объявляет — static const FMargin DefaultButtonContentPadding = FMargin( FToolWidgetsStylePrivate::FActionButton::DefaultHorizontalPadding, FToolWidgetsStylePrivate::FActionButton::DefaultVerticalPadding);
53 Объявляет — const FButtonStyle& DefaultButtonStyle = GetWidgetStyle<FButtonStyle>("Button");
54 Объявляет — const FComboButtonStyle& DefaultComboButtonStyle = GetWidgetStyle<FComboButtonStyle>("ComboButton");
56 Объявляет — FActionButtonStyle ActionButton = FActionButtonStyle();
58 Вызывает ActionButton .SetActionButtonType(EActionButtonType::Default) .SetButtonStyle(DefaultButtonStyle) .SetButtonContentPadding(ModifyContentPadding(DefaultButtonStyle, DefaultButtonContentPadding)) .SetComboButtonStyle(DefaultComboButtonStyle) .SetComboButtonContentPadding(ModifyContentPadding(DefaultButtonStyle, DefaultButtonContentPadding)) .SetHorizontalContentAlignment(HAlign_Center) .SetTextBlockStyle(GetWidgetStyle<FTextBlockStyle>("SmallButtonText")) .SetHasDownArrow(false)
68 Вызывает Set("ActionButton", ActionButton)
71 Объявляет — FActionButtonStyle PositiveActionButton = ActionButton;
73 Вызывает PositiveActionButton .SetActionButtonType(EActionButtonType::Positive) .SetIconBrush(*FAppStyle::Get().GetBrush("Icons.Plus")) .SetIconColorAndOpacity(FStyleColors::AccentGreen)
78 Вызывает Set("PositiveActionButton", PositiveActionButton)
81 Объявляет — FActionButtonStyle NegativeActionButton = ActionButton;
83 Объявляет — FActionButtonStyle NegativeActionButtonWarning = NegativeActionButton;
85 Вызывает NegativeActionButtonWarning .SetActionButtonType(EActionButtonType::Warning) .SetIconBrush(*FAppStyle::Get().GetBrush("Icons.Warning"))
89 Вызывает Set("NegativeActionButton.Warning", NegativeActionButtonWarning)
91 Объявляет — FActionButtonStyle NegativeActionButtonError = NegativeActionButton;
93 Вызывает NegativeActionButtonError .SetActionButtonType(EActionButtonType::Error) .SetIconBrush(*FAppStyle::Get().GetBrush("Icons.Error"))
97 Вызывает Set("NegativeActionButton.Error", NegativeActionButtonError)
100 Объявляет — FActionButtonStyle SimpleComboButton = ActionButton;
102 Объявляет — const FComboButtonStyle& ComboButtonStyle = GetWidgetStyle<FComboButtonStyle>("SimpleComboButton");
104 Вызывает SimpleComboButton .SetActionButtonType(EActionButtonType::Simple) .SetComboButtonStyle(ComboButtonStyle) .SetButtonStyle(ComboButtonStyle.ButtonStyle) .SetComboButtonContentPadding(ModifyContentPadding(ComboButtonStyle, DefaultButtonContentPadding)) .SetHorizontalContentAlignment(HAlign_Left) .SetTextBlockStyle(GetWidgetStyle<FTextBlockStyle>("SmallButtonText")) .SetIconColorAndOpacity(FSlateColor::UseForeground())
113 Вызывает Set("SimpleComboButton", SimpleComboButton)
116 Объявляет — FActionButtonStyle SimpleButton = ActionButton;
118 Объявляет — const FButtonStyle& ButtonStyle = GetWidgetStyle<FButtonStyle>("SimpleButtonLabelAndIcon");
120 Вызывает SimpleButton .SetActionButtonType(EActionButtonType::Simple) .SetButtonStyle(ButtonStyle) .SetButtonContentPadding(ModifyContentPadding(ButtonStyle, DefaultButtonContentPadding)) .SetHorizontalContentAlignment(HAlign_Left) .SetTextBlockStyle(GetWidgetStyle<FTextBlockStyle>("SmallButtonText")) .SetIconColorAndOpacity(FSlateColor::UseForeground())
128 Вызывает Set("SimpleButton", SimpleButton)
131 Объявляет — FActionButtonStyle PrimaryButton = ActionButton;
133 Объявляет — const FButtonStyle& ButtonStyle = GetWidgetStyle<FButtonStyle>("PrimaryButton");
135 Вызывает PrimaryButton .SetActionButtonType(EActionButtonType::Primary) .SetButtonStyle(ButtonStyle) .SetButtonContentPadding(ModifyContentPadding(ButtonStyle, DefaultButtonContentPadding)) .SetComboButtonContentPadding(ModifyContentPadding(ButtonStyle, DefaultButtonContentPadding)) .SetIconNormalPadding(GetMargin("PrimaryButtonLabelAndIconNormalPadding")) .SetIconPressedPadding(GetMargin("PrimaryButtonLabelAndIconPressedPadding")) .SetTextBlockStyle(GetWidgetStyle<FTextBlockStyle>("PrimaryButtonText")) .SetIconColorAndOpacity(FSlateColor::UseForeground())
145 Вызывает Set("PrimaryButton", PrimaryButton)
149 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*this)
```

<a id="sym-970855"></a>

## UE::ToolWidgets::FToolWidgetsStyle::~FToolWidgetsStyle

Source/Developer/ToolWidgets/Private/ToolWidgetsStyle.cpp, строка 152 · function

```
UE::ToolWidgets::FToolWidgetsStyle::~FToolWidgetsStyle()
```

Передаёт управление FSlateStyleRegistry::UnRegisterSlateStyle с аргументами *this. Сам вызов записан как отдельная инструкция.

AST · строки 152–155

```
154 Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*this)
```

<a id="sym-970856"></a>

## UE::ToolWidgets::Private::ActionButton::MakeButtonContent

Source/Developer/ToolWidgets/Private/ToolWidgetsUtilitiesPrivate.cpp, строка 20 · function

```
TSharedRef<SWidget> UE::ToolWidgets::Private::ActionButton::MakeButtonContent(const TAttribute<const FSlateBrush * > & InIcon,const TAttribute<FSlateColor> & InIconColorAndOpacity,const TAttribute<FText> & InText,const FTextBlockStyle * InTextBlockStyle)
```

AST · строки 20–88

```
26 Вызывает check(InIconColorAndOpacity.IsSet() || InIconColorAndOpacity.IsBound())
27 Вызывает check(InTextBlockStyle)
29 Объявляет — const bool bCanEverHaveIcon = InIcon.IsBound() || InIcon.Get(nullptr) != nullptr;
31 Объявляет — static constexpr float DefaultIconHeight = FToolWidgetsStylePrivate::FActionButton::DefaultIconHeight;
32 Объявляет — static constexpr float IconTextPadding = FToolWidgetsStylePrivate::FActionButton::DefaultIconLabelSpacing;
35 Объявляет — TAttribute<FMargin> PaddingAttribute = TAttribute<FMargin>::CreateLambda([InIcon, DefaultPadding = IconTextPadding]() { if (InIcon.Get(nullptr) != nullptr) { return FMargin(DefaultPadding, 0, 0, 0); } return FMargin(0); });
45 Объявляет — const TSharedRef<SHorizontalBox> ButtonContentContainer = SNew(SHorizontalBox) + SHorizontalBox::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .AutoWidth() .Padding(0) [ SNew(SWidgetSwitcher) .WidgetIndex(bCanEverHaveIcon ? 1 : 0) + SWidgetSwitcher::Slot() [ SNew(SSpacer) .Size(FVector2D{ 0, DefaultIconHeight }) ] + SWidgetSwitcher::Slot() [ SNew(SImage) .Image(InIcon) .ColorAndOpacity(InIconColorAndOpacity) .Visibility(bCanEverHaveIcon ? EVisibility::HitTestInvisible : EVisibility::Collapsed) ] ] + SHorizontalBox::Slot() .VAlign(VAlign_Center) .FillWidth(1.0f) .Padding(PaddingAttribute) [ SNew(STextBlock) .TextStyle(InTextBlockStyle) .Text(InText) .Visibility_Lambda([InText]() { return InText.Get( FText::GetEmpty()).IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible; }) ];
87 Возвращает ButtonContentContainer
```

<a id="sym-970857"></a>

## UE::ToolWidgets::Private::ActionButton::MakeButtonContent::__anon6094d2650102

Source/Developer/ToolWidgets/Private/ToolWidgetsUtilitiesPrivate.cpp, строка 36 · function

```
UE::ToolWidgets::Private::ActionButton::MakeButtonContent::__anon6094d2650102()
```

Лямбда AST · строки 36–43

```
35 Захват лямбды — [InIcon, DefaultPadding = IconTextPadding]
37 Если (InIcon.Get(nullptr) != nullptr)
39   Возвращает FMargin(DefaultPadding, 0, 0, 0)
42 Возвращает FMargin(0)
```

<a id="sym-970858"></a>

## UE::ToolWidgets::Private::ActionButton::MakeButtonContent::__anon6094d2650202

Source/Developer/ToolWidgets/Private/ToolWidgetsUtilitiesPrivate.cpp, строка 79 · function

```
UE::ToolWidgets::Private::ActionButton::MakeButtonContent::__anon6094d2650202()
```

Лямбда AST · строки 79–84

```
78 Захват лямбды — [InText]
80 Возвращает InText.Get( FText::GetEmpty()).IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-970859"></a>

## UE::ToolWidgets::Private::ActionButton::MakeButtonContent

Source/Developer/ToolWidgets/Private/ToolWidgetsUtilitiesPrivate.cpp, строка 90 · function

```
TSharedRef<SWidget> UE::ToolWidgets::Private::ActionButton::MakeButtonContent(const FActionButtonStyle * InActionButtonStyle,const TAttribute<const FSlateBrush * > & InIcon,const TAttribute<FSlateColor> & InIconColorAndOpacity,const TAttribute<FText> & InText,const FTextBlockStyle * InTextBlockStyle)
```

AST · строки 90–116

```
97 Вызывает check(InActionButtonStyle)
100 Объявляет — const TAttribute<const FSlateBrush*> Icon = InIcon.IsSet() ? InIcon : InActionButtonStyle->IconBrush.IsSet() ? &InActionButtonStyle->IconBrush.GetValue() : nullptr;
106 Объявляет — TAttribute<FSlateColor> IconColorAndOpacity = FSlateColor::UseForeground();
107 Если (ensureMsgf(InIconColorAndOpacity.IsSet() || InActionButtonStyle->IconColorAndOpacity.IsSet(), TEXT("The provided IconColorAndOpacity must either be set directly, or stored in the ActionButtonStyle.")))
110   Записывает в IconColorAndOpacity значение InIconColorAndOpacity.Get(InActionButtonStyle->IconColorAndOpacity.Get(IconColorAndOpacity.Get()))
113 Объявляет — const FTextBlockStyle* TextBlockStyle = InTextBlockStyle ? InTextBlockStyle : &InActionButtonStyle->TextBlockStyle;
115 Возвращает MakeButtonContent(Icon, IconColorAndOpacity, InText, TextBlockStyle)
```

<a id="sym-970860"></a>

## UE::ToolWidgets::Private::ActionButton::MakeIconPaddingOverride

Source/Developer/ToolWidgets/Private/ToolWidgetsUtilitiesPrivate.cpp, строка 118 · function

```
TAttribute<FMargin> UE::ToolWidgets::Private::ActionButton::MakeIconPaddingOverride(const TAttribute<const FSlateBrush * > & Icon,const FMargin & ButtonStylePadding,const TOptional<FMargin> & IconPadding)
```

AST · строки 118–140

```
120 Если (IconPadding.IsSet())
122   Если (Icon.IsBound())
124     Возвращает TAttribute<FMargin>::CreateLambda([Icon, ButtonStylePadding, IconPadding = IconPadding.GetValue()]() { if (Icon.Get(nullptr) != nullptr) { return IconPadding; } return ButtonStylePadding; })
134   Иначе
134     Если (Icon.Get(nullptr) != nullptr)
136       Возвращает IconPadding.GetValue()
139 Возвращает {}
```

<a id="sym-970861"></a>

## UE::ToolWidgets::Private::ActionButton::MakeIconPaddingOverride::__anon6094d2650302

Source/Developer/ToolWidgets/Private/ToolWidgetsUtilitiesPrivate.cpp, строка 125 · function

```
UE::ToolWidgets::Private::ActionButton::MakeIconPaddingOverride::__anon6094d2650302()
```

Лямбда AST · строки 125–132

```
124 Захват лямбды — [Icon, ButtonStylePadding, IconPadding = IconPadding.GetValue()]
126 Если (Icon.Get(nullptr) != nullptr)
128   Возвращает IconPadding
131 Возвращает ButtonStylePadding
```

<a id="sym-970862"></a>

## UE::ToolWidgets::Private::ActionButton::MakeButtonContent

Source/Developer/ToolWidgets/Private/ToolWidgetsUtilitiesPrivate.h, строка 14 · prototype

```
TSharedRef<SWidget> UE::ToolWidgets::Private::ActionButton::MakeButtonContent(const TAttribute<const FSlateBrush * > & InIcon,const TAttribute<FSlateColor> & InIconColorAndOpacity,const TAttribute<FText> & InText,const FTextBlockStyle * InTextBlockStyle)
```

[Разбор связанной реализации](symbols-0971.md#sym-970856)

<a id="sym-970863"></a>

## UE::ToolWidgets::Private::ActionButton::MakeButtonContent

Source/Developer/ToolWidgets/Private/ToolWidgetsUtilitiesPrivate.h, строка 20 · prototype

```
TSharedRef<SWidget> UE::ToolWidgets::Private::ActionButton::MakeButtonContent(const FActionButtonStyle * InActionButtonStyle,const TAttribute<const FSlateBrush * > & InIcon,const TAttribute<FSlateColor> & InIconColorAndOpacity,const TAttribute<FText> & InText,const FTextBlockStyle * InTextBlockStyle)
```

[Разбор связанной реализации](symbols-0971.md#sym-970859)

<a id="sym-970864"></a>

## UE::ToolWidgets::Private::ActionButton::MakeIconPaddingOverride

Source/Developer/ToolWidgets/Private/ToolWidgetsUtilitiesPrivate.h, строка 27 · prototype

```
TAttribute<FMargin> UE::ToolWidgets::Private::ActionButton::MakeIconPaddingOverride(const TAttribute<const FSlateBrush * > & Icon,const FMargin & ButtonStylePadding,const TOptional<FMargin> & IconPadding)
```

[Разбор связанной реализации](symbols-0971.md#sym-970860)

<a id="sym-970865"></a>

## FDialogCommands::FDialogCommands

Source/Developer/ToolWidgets/Public/Dialog/DialogCommands.h, строка 21 · prototype

```
UE_API FDialogCommands::FDialogCommands()
```

Реализация для этой записи пока не установлена.

<a id="sym-970866"></a>

## FDialogCommands::RegisterCommands

Source/Developer/ToolWidgets/Public/Dialog/DialogCommands.h, строка 30 · prototype

```
UE_API void FDialogCommands::RegisterCommands()
```

[Разбор связанной реализации](symbols-0971.md#sym-970314)

Комментарий исходника

```
Registers our commands with the binding system
```

<a id="sym-970867"></a>

## FDialogButtonTexts::Get

Source/Developer/ToolWidgets/Public/Dialog/DialogUtils.h, строка 14 · prototype

```
const FDialogButtonTexts & FDialogButtonTexts::Get()
```

[Разбор связанной реализации](symbols-0971.md#sym-970315)

<a id="sym-970868"></a>

## FDialogButtonTexts::FDialogButtonTexts

Source/Developer/ToolWidgets/Public/Dialog/DialogUtils.h, строка 27 · prototype

```
FDialogButtonTexts::FDialogButtonTexts(const FDialogButtonTexts &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-970869"></a>

## FDialogButtonTexts::operator =

Source/Developer/ToolWidgets/Public/Dialog/DialogUtils.h, строка 28 · prototype

```
FDialogButtonTexts & FDialogButtonTexts::operator =(const FDialogButtonTexts &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-970870"></a>

## FDialogButtonTexts::FDialogButtonTexts

Source/Developer/ToolWidgets/Public/Dialog/DialogUtils.h, строка 30 · prototype

```
FDialogButtonTexts::FDialogButtonTexts()
```

[Разбор связанной реализации](symbols-0971.md#sym-970316)

<a id="sym-970871"></a>

## FDialogUtils::GetMessageCategoryIcon

Source/Developer/ToolWidgets/Public/Dialog/DialogUtils.h, строка 37 · prototype

```
UE_API const FSlateBrush * FDialogUtils::GetMessageCategoryIcon(const EAppMsgCategory MessageCategory)
```

[Разбор связанной реализации](symbols-0971.md#sym-970317)

Комментарий исходника

```
Returns the Slate brush corresponding to the provided message category
```

<a id="sym-970872"></a>

## DECLARE_DELEGATE_RetVal

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 14 · prototype

```
DECLARE_DELEGATE_RetVal(TSharedPtr<SWidget>,FGetFocusWidget)
```

Явное объявление · строки 14–14

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<SWidget>,FGetFocusWidget). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-970873"></a>

## SCustomDialog::FButton::FButton

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 53 · function

```
SCustomDialog::FButton::FButton(TAttribute<FText> InButtonText,FSimpleDelegate InOnClicked=FSimpleDelegate (),const EButtonRole InButtonRole=EButtonRole::Custom)
```

AST · строки 53–58

```
54 Инициализирует — : ButtonText(MoveTemp(InButtonText)) , ButtonIsEnabled(true) , OnClicked(MoveTemp(InOnClicked)) , ButtonRole(InButtonRole)
58 Пустое тело функции.
```

<a id="sym-970874"></a>

## SCustomDialog::FButton::SetIsEnabled

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 61 · function

```
FButton & SCustomDialog::FButton::SetIsEnabled(TAttribute<bool> InButtonIsEnabled)
```

Границы Ctags · строки 61–61

```
61 Записывает в ButtonIsEnabled значение MoveTemp(InButtonIsEnabled)
61 Возвращает *this
```

<a id="sym-970875"></a>

## SCustomDialog::FButton::SetToolTipText

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 64 · function

```
FButton & SCustomDialog::FButton::SetToolTipText(TAttribute<FText> InButtonToolTipText)
```

Границы Ctags · строки 64–64

```
64 Записывает в ButtonToolTipText значение MoveTemp(InButtonToolTipText)
64 Возвращает *this
```

<a id="sym-970876"></a>

## SCustomDialog::FButton::SetPrimary

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 67 · function

```
FButton & SCustomDialog::FButton::SetPrimary(bool bValue)
```

Границы Ctags · строки 67–67

```
67 Записывает в bIsPrimary значение bValue
67 Возвращает *this
```

<a id="sym-970877"></a>

## SCustomDialog::FButton::SetOnClicked

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 70 · function

```
FButton & SCustomDialog::FButton::SetOnClicked(FSimpleDelegate InOnClicked)
```

Границы Ctags · строки 70–70

```
70 Записывает в OnClicked значение MoveTemp(InOnClicked)
70 Возвращает *this
```

<a id="sym-970878"></a>

## SCustomDialog::FButton::SetButtonRole

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 74 · function

```
FButton & SCustomDialog::FButton::SetButtonRole(const EButtonRole InButtonRole)
```

Границы Ctags · строки 74–74

```
74 Записывает в ButtonRole значение InButtonRole
74 Возвращает *this
```

<a id="sym-970879"></a>

## SCustomDialog::FButton::SetFocus

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 83 · function

```
FButton & SCustomDialog::FButton::SetFocus()
```

Границы Ctags · строки 83–83

```
83 Записывает в bShouldFocus значение true
83 Возвращает *this
```

<a id="sym-970880"></a>

## SCustomDialog::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 94 · function

```
SCustomDialog::SLATE_BEGIN_ARGS(SCustomDialog)
```

AST · строки 94–110

```
95 Инициализирует — : _AutoCloseOnButtonPress(true) , _Icon(nullptr) , _HAlignIcon(HAlign_Left) , _VAlignIcon(VAlign_Center) , _HAlignButtonBox(HAlign_Fill) , _VAlignButtonBox(VAlign_Fill) , _RootPadding(FMargin(4.f)) , _ButtonAreaPadding(FMargin(20.f, 16.f, 0.f, 0.f)) , _UseScrollBox(true) , _ScrollBoxMaxHeight(300.f) , _HAlignContent(HAlign_Left) , _VAlignContent(VAlign_Center) , _ClientSize(FVector2f::ZeroVector)
109 Записывает в _AccessibleParams значение FAccessibleWidgetData(EAccessibleBehavior::Auto)
```

<a id="sym-970881"></a>

## SCustomDialog::SLATE_ARGUMENT

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 115 · prototype

```
SCustomDialog::SLATE_ARGUMENT(FText,Title)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Title to display for the dialog.
```

<a id="sym-970882"></a>

## SCustomDialog::SLATE_END_ARGS

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 199 · prototype

```
TSharedPtr<SWidget>,DialogContent,5.1,"Use Content() instead." SCustomDialog::SLATE_END_ARGS()
```

[Одноимённые определения макроса](macros.md#macro-1809)

<a id="sym-970883"></a>

## SCustomDialog::Show

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 206 · prototype

```
UE_API void SCustomDialog::Show()
```

[Разбор связанной реализации](symbols-0971.md#sym-970326)

Комментарий исходника

```
Show the dialog.
This method will return immediately.
```

<a id="sym-970884"></a>

## SCustomDialog::ShowModal

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 211 · prototype

```
UE_API int32 SCustomDialog::ShowModal(const int32 InDefaultReturnValue=INDEX_NONE)
```

[Разбор связанной реализации](symbols-0971.md#sym-970320)

Комментарий исходника

```
Show a modal dialog. Will block until an input is received.
Returns the index of the button that was pressed or InDefaultReturnValue if in unattended mode.
```

<a id="sym-970885"></a>

## SCustomDialog::SetOnCancelHotkeyPressed

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 214 · prototype

```
UE_API void SCustomDialog::SetOnCancelHotkeyPressed(const FSimpleDelegate & InOnCancelHotkeyPressed)
```

[Разбор связанной реализации](symbols-0971.md#sym-970321)

Комментарий исходника

```
Assigns a function to the Cancel hotkey
```

<a id="sym-970886"></a>

## SCustomDialog::SetOnConfirmHotkeyPressed

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 217 · prototype

```
UE_API void SCustomDialog::SetOnConfirmHotkeyPressed(const FSimpleDelegate & InOnConfirmHotkeyPressed)
```

[Разбор связанной реализации](symbols-0971.md#sym-970322)

Комментарий исходника

```
Assigns a function to the Confirm hotkey
```

<a id="sym-970887"></a>

## SCustomDialog::SetGetWidgetToFocusOnActivate

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 220 · prototype

```
UE_API void SCustomDialog::SetGetWidgetToFocusOnActivate(const FGetFocusWidget & InGetWidgetToFocusOnActivate)
```

[Разбор связанной реализации](symbols-0971.md#sym-970323)

Комментарий исходника

```
Sets the function to call when activating to get the widget to focus
```

<a id="sym-970888"></a>

## SCustomDialog::OnKeyDown

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 222 · prototype

```
UE_API FReply SCustomDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970324)

<a id="sym-970889"></a>

## SCustomDialog::OnIsActiveChanged

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 224 · prototype

```
UE_API bool SCustomDialog::OnIsActiveChanged(const FWindowActivateEvent & ActivateEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970325)

<a id="sym-970890"></a>

## SCustomDialog::CreateContentBox

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 228 · prototype

```
TSharedRef<SWidget> SCustomDialog::CreateContentBox(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0971.md#sym-970328)

<a id="sym-970891"></a>

## SCustomDialog::CreateButtonBox

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 229 · prototype

```
TSharedRef<SWidget> SCustomDialog::CreateButtonBox(const FArguments & InArgs)
```

[Разбор связанной реализации](symbols-0971.md#sym-970330)

<a id="sym-970892"></a>

## SCustomDialog::OnButtonClicked

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 231 · prototype

```
FReply SCustomDialog::OnButtonClicked(FSimpleDelegate OnClicked,int32 ButtonIndex)
```

[Разбор связанной реализации](symbols-0971.md#sym-970331)

<a id="sym-970893"></a>

## SCustomDialog::OnHotkeyPressed

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 232 · prototype

```
void SCustomDialog::OnHotkeyPressed(FSimpleDelegate OnClicked,int32 ButtonIndex)
```

[Разбор связанной реализации](symbols-0971.md#sym-970332)

<a id="sym-970894"></a>

## SCustomDialog::CanExecuteCancel

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 234 · prototype

```
bool SCustomDialog::CanExecuteCancel() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970333)

<a id="sym-970895"></a>

## SCustomDialog::ExecuteCancel

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 235 · prototype

```
void SCustomDialog::ExecuteCancel()
```

[Разбор связанной реализации](symbols-0971.md#sym-970334)

<a id="sym-970896"></a>

## SCustomDialog::CanExecuteConfirm

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 237 · prototype

```
bool SCustomDialog::CanExecuteConfirm() const
```

[Разбор связанной реализации](symbols-0971.md#sym-970335)

<a id="sym-970897"></a>

## SCustomDialog::ExecuteConfirm

Source/Developer/ToolWidgets/Public/Dialog/SCustomDialog.h, строка 238 · prototype

```
void SCustomDialog::ExecuteConfirm()
```

[Разбор связанной реализации](symbols-0971.md#sym-970336)

<a id="sym-970898"></a>

## SMessageDialog::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/Dialog/SMessageDialog.h, строка 20 · function

```
SMessageDialog::SLATE_BEGIN_ARGS(SMessageDialog)
```

AST · строки 20–28

```
21 Инициализирует — : _AutoCloseOnButtonPress(true) , _UseRichText(true) , _DecoratorStyleSet(nullptr) , _Icon(nullptr) , _UseScrollBox(true) , _ScrollBoxMaxHeight(300.f) , _WrapMessageAt(512.f)
28 Пустое тело функции.
```

<a id="sym-970899"></a>

## SMessageDialog::SLATE_ARGUMENT

Source/Developer/ToolWidgets/Public/Dialog/SMessageDialog.h, строка 33 · prototype

```
SMessageDialog::SLATE_ARGUMENT(FText,Title)
```

[Одноимённые определения макроса](macros.md#macro-1803)

Комментарий исходника

```
Title to display for the dialog.
```

<a id="sym-970900"></a>

## SMessageDialog::OnKeyDown

Source/Developer/ToolWidgets/Public/Dialog/SMessageDialog.h, строка 80 · prototype

```
UE_API FReply SMessageDialog::OnKeyDown(const FGeometry & MyGeometry,const FKeyEvent & InKeyEvent)
```

[Разбор связанной реализации](symbols-0971.md#sym-970343)

<a id="sym-970901"></a>

## SMessageDialog::OnCopyMessage

Source/Developer/ToolWidgets/Public/Dialog/SMessageDialog.h, строка 82 · prototype

```
UE_API FReply SMessageDialog::OnCopyMessage()
```

[Разбор связанной реализации](symbols-0971.md#sym-970344)

<a id="sym-970902"></a>

## SMessageDialog::CopyMessageToClipboard

Source/Developer/ToolWidgets/Public/Dialog/SMessageDialog.h, строка 88 · prototype

```
void SMessageDialog::CopyMessageToClipboard()
```

[Разбор связанной реализации](symbols-0971.md#sym-970345)

<a id="sym-970903"></a>

## FCustomTextFilterData::FCustomTextFilterData

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 27 · function

```
FCustomTextFilterData::FCustomTextFilterData()
```

AST · строки 27–31

```
28 Инициализирует — : FilterColor(FLinearColor::White)
29 Пустое тело функции.
```

<a id="sym-970904"></a>

## ICustomTextFilter::~ICustomTextFilter

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 43 · prototype

```
ICustomTextFilter::~ICustomTextFilter()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-970905"></a>

## ICustomTextFilter::SetFromCustomTextFilterData

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 46 · prototype

```
void ICustomTextFilter::SetFromCustomTextFilterData(const FCustomTextFilterData & InFilterData)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-970906"></a>

## ICustomTextFilter::CreateCustomTextFilterData

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 49 · prototype

```
FCustomTextFilterData ICustomTextFilter::CreateCustomTextFilterData() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-970907"></a>

## ICustomTextFilter::GetFilter

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 52 · prototype

```
TSharedPtr<FFilterBase<FilterType>> ICustomTextFilter::GetFilter()
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-970908"></a>

## FCustomTextFilter::FCustomTextFilter

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 68 · function

```
FCustomTextFilter::FCustomTextFilter(TSharedPtr<TTextFilter<FilterType>> InTextFilter)
```

AST · строки 68–73

```
69 Инициализирует — : FFilterBase<FilterType>(nullptr) , TextFilter(InTextFilter)
71 Пустое тело функции.
```

<a id="sym-970909"></a>

## FCustomTextFilter::GetName

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 76 · function

```
FString FCustomTextFilter::GetName() const
```

AST · строки 76–79

```
78 Возвращает GetFilterTypeName().ToString()
```

<a id="sym-970910"></a>

## FCustomTextFilter::GetDisplayName

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 82 · function

```
FText FCustomTextFilter::GetDisplayName() const
```

AST · строки 82–85

```
84 Возвращает DisplayName
```

<a id="sym-970911"></a>

## FCustomTextFilter::SetDisplayName

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 88 · function

```
void FCustomTextFilter::SetDisplayName(const FText & InDisplayName)
```

Выполняет присваивание DisplayName из InDisplayName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 88–91

```
90 Записывает в DisplayName значение InDisplayName
```

<a id="sym-970912"></a>

## FCustomTextFilter::GetToolTipText

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 94 · function

```
FText FCustomTextFilter::GetToolTipText() const
```

AST · строки 94–97

```
96 Возвращает FText::Format(LOCTEXT("CustomTextFiltersTooltip", "Filter by string \"{0}\""), TextFilter->GetRawFilterText())
```

<a id="sym-970913"></a>

## FCustomTextFilter::GetColor

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 100 · function

```
FLinearColor FCustomTextFilter::GetColor() const
```

AST · строки 100–103

```
102 Возвращает Color
```

<a id="sym-970914"></a>

## FCustomTextFilter::SetColor

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 106 · function

```
void FCustomTextFilter::SetColor(const FLinearColor & InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 106–109

```
108 Записывает в Color значение InColor
```

<a id="sym-970915"></a>

## FCustomTextFilter::GetIconName

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 112 · function

```
FName FCustomTextFilter::GetIconName() const
```

AST · строки 112–115

```
114 Возвращает NAME_None
```

<a id="sym-970916"></a>

## FCustomTextFilter::IsInverseFilter

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 118 · function

```
bool FCustomTextFilter::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 118–121

```
120 Возвращает false
```

<a id="sym-970917"></a>

## FCustomTextFilter::PassesFilter

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 123 · function

```
bool FCustomTextFilter::PassesFilter(FilterType InItem) const
```

Возвращает результат TextFilter->PassesFilter с аргументами InItem. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 123–126

```
125 Возвращает TextFilter->PassesFilter(InItem)
```

<a id="sym-970918"></a>

## FCustomTextFilter::GetFilterString

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 129 · function

```
FText FCustomTextFilter::GetFilterString() const
```

Возвращает результат TextFilter->GetRawFilterText без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 129–132

```
131 Возвращает TextFilter->GetRawFilterText()
```

<a id="sym-970919"></a>

## FCustomTextFilter::SetFilterString

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 135 · function

```
void FCustomTextFilter::SetFilterString(const FText & InFilterString)
```

Передаёт управление TextFilter->SetRawFilterText с аргументами InFilterString. Сам вызов записан как отдельная инструкция.

AST · строки 135–138

```
137 Вызывает TextFilter->SetRawFilterText(InFilterString)
```

<a id="sym-970920"></a>

## FCustomTextFilter::GetFilterTypeName

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 141 · function

```
FName FCustomTextFilter::GetFilterTypeName()
```

Возвращает результат FName с аргументами "CustomTextFilter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–144

```
143 Возвращает FName("CustomTextFilter")
```

<a id="sym-970921"></a>

## FCustomTextFilter::SetFromCustomTextFilterData

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 149 · function

```
void FCustomTextFilter::SetFromCustomTextFilterData(const FCustomTextFilterData & InFilterData)
```

AST · строки 149–154

```
151 Вызывает SetDisplayName(InFilterData.FilterLabel)
152 Вызывает SetColor(InFilterData.FilterColor)
153 Вызывает SetFilterString(InFilterData.FilterString)
```

<a id="sym-970922"></a>

## FCustomTextFilter::CreateCustomTextFilterData

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 157 · function

```
FCustomTextFilterData FCustomTextFilter::CreateCustomTextFilterData() const
```

AST · строки 157–165

```
159 Объявляет — FCustomTextFilterData CustomTextFilterData;
160 Записывает в CustomTextFilterData.FilterLabel значение GetDisplayName()
161 Записывает в CustomTextFilterData.FilterColor значение GetColor()
162 Записывает в CustomTextFilterData.FilterString значение GetFilterString()
164 Возвращает CustomTextFilterData
```

<a id="sym-970923"></a>

## FCustomTextFilter::GetFilter

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 168 · function

```
TSharedPtr<FFilterBase<FilterType>> FCustomTextFilter::GetFilter()
```

Возвращает результат this->AsShared без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 168–171

```
170 Возвращает this->AsShared()
```

<a id="sym-970924"></a>

## FCustomTextFilter::ActiveStateChanged

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 176 · function

```
void FCustomTextFilter::ActiveStateChanged(bool bActive)
```

AST · строки 176–179

```
177 Пустое тело функции.
```

<a id="sym-970925"></a>

## FCustomTextFilter::ModifyContextMenu

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 182 · function

```
void FCustomTextFilter::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 182–185

```
183 Пустое тело функции.
```

<a id="sym-970926"></a>

## FCustomTextFilter::SaveSettings

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 188 · function

```
void FCustomTextFilter::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 188–191

```
189 Пустое тело функции.
```

<a id="sym-970927"></a>

## FCustomTextFilter::LoadSettings

Source/Developer/ToolWidgets/Public/Filters/CustomTextFilters.h, строка 194 · function

```
void FCustomTextFilter::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 194–197

```
195 Пустое тело функции.
```

<a id="sym-970928"></a>

## FFilterCategory::FFilterCategory

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 16 · function

```
FFilterCategory::FFilterCategory(const FText & InTitle,const FText & InTooltip)
```

AST · строки 16–16

```
16 Инициализирует — : Title(InTitle), Tooltip(InTooltip)
16 Пустое тело функции.
```

<a id="sym-970929"></a>

## FFilterBase::FFilterBase

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 36 · function

```
FFilterBase::FFilterBase(TSharedPtr<FFilterCategory> InCategory)
```

AST · строки 36–36

```
36 Инициализирует — : FilterCategory(MoveTemp(InCategory))
36 Пустое тело функции.
```

<a id="sym-970930"></a>

## FFilterBase::GetName

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 39 · prototype

```
FString FFilterBase::GetName() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-970931"></a>

## FFilterBase::GetDisplayName

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 42 · prototype

```
FText FFilterBase::GetDisplayName() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-970932"></a>

## FFilterBase::GetToolTipText

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 45 · prototype

```
FText FFilterBase::GetToolTipText() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-970933"></a>

## FFilterBase::GetColor

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 48 · prototype

```
FLinearColor FFilterBase::GetColor() const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-970934"></a>

## FFilterBase::GetIconName

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 51 · prototype

```
FName FFilterBase::GetIconName() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-970935"></a>

## FFilterBase::IsInverseFilter

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 56 · prototype

```
bool FFilterBase::IsInverseFilter() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-970936"></a>

## FFilterBase::ActiveStateChanged

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 59 · prototype

```
void FFilterBase::ActiveStateChanged(bool bActive)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-970937"></a>

## FFilterBase::ModifyContextMenu

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 62 · prototype

```
void FFilterBase::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-970938"></a>

## FFilterBase::SaveSettings

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 65 · prototype

```
void FFilterBase::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-970939"></a>

## FFilterBase::LoadSettings

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 68 · prototype

```
void FFilterBase::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-970940"></a>

## FFilterBase::SetActive

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 75 · function

```
void FFilterBase::SetActive(bool bActive)
```

Передаёт управление SetActiveEvent.Broadcast с аргументами bActive. Сам вызов записан как отдельная инструкция.

AST · строки 75–75

```
75 Вызывает SetActiveEvent.Broadcast(bActive)
```

<a id="sym-970941"></a>

## FFilterBase::IsActive

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 78 · function

```
bool FFilterBase::IsActive() const
```

AST · строки 78–86

```
80 Если (IsActiveEvent.IsBound())
82   Возвращает IsActiveEvent.Execute()
85 Возвращает false
```

<a id="sym-970942"></a>

## FFilterBase::SetActiveInCollection

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 92 · function

```
void FFilterBase::SetActiveInCollection(TSharedRef<FFilterBase<FilterType>> This,bool bActive,TFilterCollection<FilterType> & Collection)
```

AST · строки 92–109

```
94 Если (This->IsInverseFilter())
97   Записывает в bActive значение !bActive
99 Вызывает This->ActiveStateChanged(bActive)
101 Если (bActive)
103   Вызывает Collection.Add(This)
105 Иначе
107   Вызывает Collection.Remove(This)
```

<a id="sym-970943"></a>

## FFilterBase::DECLARE_DERIVED_EVENT

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 112 · prototype

```
FFilterBase::DECLARE_DERIVED_EVENT(FFilterBase,IFilter<FilterType>::FChangedEvent,FChangedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

Комментарий исходника

```
IFilter implementation
```

<a id="sym-970944"></a>

## FFilterBase::OnChanged

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 113 · function

```
FChangedEvent & FFilterBase::OnChanged()
```

Границы Ctags · строки 113–113

```
113 Возвращает ChangedEvent
```

<a id="sym-970945"></a>

## FFilterBase::GetCategory

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 115 · function

```
TSharedPtr<FFilterCategory> FFilterBase::GetCategory()
```

AST · строки 115–115

```
115 Возвращает FilterCategory
```

<a id="sym-970946"></a>

## FFilterBase::BroadcastChangedEvent

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 118 · function

```
void FFilterBase::BroadcastChangedEvent() const
```

Передаёт управление ChangedEvent.Broadcast без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–118

```
118 Вызывает ChangedEvent.Broadcast()
```

<a id="sym-970947"></a>

## FFilterBase::DECLARE_EVENT_OneParam

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 123 · prototype

```
FFilterBase::DECLARE_EVENT_OneParam(FFilterBase,FSetActiveEvent,bool)
```

Явное объявление · строки 123–123

```
Объявляет событие. Аргументы объявления — (FFilterBase,FSetActiveEvent,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-970948"></a>

## FFilterBase::DECLARE_DELEGATE_RetVal

Source/Developer/ToolWidgets/Public/Filters/FilterBase.h, строка 126 · prototype

```
FFilterBase::DECLARE_DELEGATE_RetVal(bool,FIsActiveEvent)
```

Явное объявление · строки 126–126

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FIsActiveEvent). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-970949"></a>

## FGenericFilter::DECLARE_DELEGATE_RetVal_OneParam

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 20 · prototype

```
FGenericFilter::DECLARE_DELEGATE_RetVal_OneParam(bool,FOnItemFiltered,FilterType)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (bool,FOnItemFiltered,FilterType). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:54  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType(Param1Type))
```

<a id="sym-970950"></a>

## FGenericFilter::FGenericFilter

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 22 · function

```
FGenericFilter::FGenericFilter(TSharedPtr<FFilterCategory> InCategory,const FString & InName,const FText & DisplayName,FOnItemFiltered InFilterDelegate)
```

AST · строки 22–26

```
22 Инициализирует — : FFilterBase<FilterType>(InCategory), Name(InName), DisplayName(DisplayName), FilterDelegate(InFilterDelegate), Color(FLinearColor(1.0f, 1.0f, 1.0f, 1.0f))
24 Пустое тело функции.
```

<a id="sym-970951"></a>

## FGenericFilter::GetName

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 29 · function

```
FString FGenericFilter::GetName() const
```

AST · строки 29–32

```
31 Возвращает Name
```

<a id="sym-970952"></a>

## FGenericFilter::GetDisplayName

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 35 · function

```
FText FGenericFilter::GetDisplayName() const
```

AST · строки 35–38

```
37 Возвращает DisplayName
```

<a id="sym-970953"></a>

## FGenericFilter::SetToolTipText

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 40 · function

```
void FGenericFilter::SetToolTipText(const FText & InToolTip)
```

Выполняет присваивание ToolTip из InToolTip. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 40–43

```
42 Записывает в ToolTip значение InToolTip
```

<a id="sym-970954"></a>

## FGenericFilter::GetToolTipText

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 46 · function

```
FText FGenericFilter::GetToolTipText() const
```

AST · строки 46–49

```
48 Возвращает ToolTip
```

<a id="sym-970955"></a>

## FGenericFilter::SetColor

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 51 · function

```
void FGenericFilter::SetColor(const FLinearColor & InColor)
```

Выполняет присваивание Color из InColor. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–54

```
53 Записывает в Color значение InColor
```

<a id="sym-970956"></a>

## FGenericFilter::GetColor

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 57 · function

```
FLinearColor FGenericFilter::GetColor() const
```

AST · строки 57–60

```
59 Возвращает Color
```

<a id="sym-970957"></a>

## FGenericFilter::SetIconName

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 62 · function

```
void FGenericFilter::SetIconName(const FName & InIconName)
```

Выполняет присваивание IconName из InIconName. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в IconName значение InIconName
```

<a id="sym-970958"></a>

## FGenericFilter::GetIconName

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 68 · function

```
FName FGenericFilter::GetIconName() const
```

AST · строки 68–71

```
70 Возвращает IconName
```

<a id="sym-970959"></a>

## FGenericFilter::IsInverseFilter

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 74 · function

```
bool FGenericFilter::IsInverseFilter() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 74–77

```
76 Возвращает false
```

<a id="sym-970960"></a>

## FGenericFilter::PassesFilter

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 79 · function

```
bool FGenericFilter::PassesFilter(FilterType InItem) const
```

AST · строки 79–87

```
81 Если (FilterDelegate.IsBound())
83   Возвращает FilterDelegate.Execute(InItem)
86 Возвращает false
```

<a id="sym-970961"></a>

## FGenericFilter::ActiveStateChanged

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 92 · function

```
void FGenericFilter::ActiveStateChanged(bool bActive)
```

AST · строки 92–95

```
93 Пустое тело функции.
```

<a id="sym-970962"></a>

## FGenericFilter::ModifyContextMenu

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 98 · function

```
void FGenericFilter::ModifyContextMenu(FMenuBuilder & MenuBuilder)
```

AST · строки 98–101

```
99 Пустое тело функции.
```

<a id="sym-970963"></a>

## FGenericFilter::SaveSettings

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 104 · function

```
void FGenericFilter::SaveSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString) const
```

AST · строки 104–107

```
105 Пустое тело функции.
```

<a id="sym-970964"></a>

## FGenericFilter::LoadSettings

Source/Developer/ToolWidgets/Public/Filters/GenericFilter.h, строка 110 · function

```
void FGenericFilter::LoadSettings(const FString & IniFilename,const FString & IniSection,const FString & SettingsString)
```

AST · строки 110–113

```
111 Пустое тело функции.
```

<a id="sym-970965"></a>

## DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 35 · prototype

```
DECLARE_DELEGATE_OneParam(FOnPopulateAddFilterMenu,UToolMenu *)
```

Явное объявление · строки 35–35

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPopulateAddFilterMenu,UToolMenu *). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-970966"></a>

## SBasicFilterBar::DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 88 · prototype

```
SBasicFilterBar::DECLARE_DELEGATE_OneParam(FOnFilterBarLayoutChanging,EFilterBarLayout)
```

Явное объявление · строки 88–88

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnFilterBarLayoutChanging,EFilterBarLayout). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-970967"></a>

## SBasicFilterBar::DECLARE_DELEGATE_RetVal

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 94 · prototype

```
SBasicFilterBar::DECLARE_DELEGATE_RetVal(TSharedPtr<ICustomTextFilter<FilterType>>,FCreateTextFilter)
```

Явное объявление · строки 94–94

```
Объявляет одноадресный делегат. Аргументы объявления — (TSharedPtr<ICustomTextFilter<FilterType>>,FCreateTextFilter). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:41  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, ReturnValueType())
```

<a id="sym-970968"></a>

## SBasicFilterBar::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 96 · function

```
SBasicFilterBar::SLATE_BEGIN_ARGS(SBasicFilterBar<FilterType>)
```

AST · строки 96–103

```
97 Инициализирует — : _FilterBarLayout(EFilterBarLayout::Horizontal) , _CanChangeOrientation(false) , _FilterPillStyle(EFilterPillStyle::Default) , _UseSectionsForCategories(false) , _bPinAllFrontendFilters(false) , _bSortFilters(true)
103 Пустое тело функции.
```

<a id="sym-970969"></a>

## SBasicFilterBar::SLATE_EVENT

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 106 · function

```
SBasicFilterBar::SLATE_EVENT(FOnFilterChanged,OnFilterChanged)
```

Границы Ctags · строки 106–203

```
151 Записывает в OnFilterChanged значение InArgs._OnFilterChanged
152 Записывает в OnExtendAddFilterMenu значение InArgs._OnExtendAddFilterMenu
153 Записывает в CreateTextFilter значение InArgs._CreateTextFilter
154 Записывает в OnFilterBarLayoutChanging значение InArgs._OnFilterBarLayoutChanging
155 Записывает в FilterBarLayout значение InArgs._FilterBarLayout
156 Записывает в bCanChangeOrientation значение InArgs._CanChangeOrientation
157 Записывает в FilterPillStyle значение InArgs._FilterPillStyle
158 Записывает в bUseSectionsForCategories значение InArgs._UseSectionsForCategories
159 Записывает в bPinAllFrontendFilters значение InArgs._bPinAllFrontendFilters
160 Записывает в bSortFiltersAlphabetically значение InArgs._bSortFilters
163 Операция — ChildSlot [ SAssignNew(FilterBox, SWidgetSwitcher) + SWidgetSwitcher::Slot() [ SAssignNew(HorizontalFilterBox, SWrapBox) .UseAllottedSize(true) ] + SWidgetSwitcher::Slot() [ SAssignNew(VerticalFilterBox, SScrollBox) .Visibility_Lambda([this]() { return HasAnyFilters() ? EVisibility::Visible : EVisibility::Collapsed; }) ] ]
181 Если (FilterBarLayout == EFilterBarLayout::Horizontal)
183   Вызывает FilterBox->SetActiveWidget(HorizontalFilterBox.ToSharedRef())
185 Иначе
187   Вызывает FilterBox->SetActiveWidget(VerticalFilterBox.ToSharedRef())
190 Вызывает AttachFilterSearchBox(InArgs._FilterSearchBox)
193 Если (!ActiveFilters)
195   Записывает в ActiveFilters значение MakeShareable(new TFilterCollection<FilterType>())
199 Перебор — for (TSharedRef<FFilterBase<FilterType>> Filter : InArgs._CustomFilters)
201   Вызывает AddFilter(Filter)
```

<a id="sym-970970"></a>

## SBasicFilterBar::SLATE_EVENT::__anona91df81a0102

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 175 · function

```
SBasicFilterBar::SLATE_EVENT::__anona91df81a0102()
```

Лямбда AST · строки 175–177

```
174 Захват лямбды — [this]
176 Возвращает HasAnyFilters() ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-970971"></a>

## SBasicFilterBar::AddFilter

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 208 · function

```
void SBasicFilterBar::AddFilter(TSharedRef<FFilterBase<FilterType>> InFilter)
```

AST · строки 208–228

```
210 Вызывает AllFrontendFilters.Add(InFilter)
213 Если (TSharedPtr<FFilterCategory> Category = InFilter->GetCategory())
215   Вызывает AllFilterCategories.AddUnique(Category)
219 Вызывает FFrontendFilterExternalActivationHelper<FilterType>::BindToFilter(SharedThis(this), InFilter)
222 Вызывает SetFrontendFilterActive(InFilter, false)
224 Если (bPinAllFrontendFilters)
226   Вызывает AddFilterToBar(InFilter)
```

<a id="sym-970972"></a>

## SBasicFilterBar::GetFilterLayout

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 230 · function

```
EFilterBarLayout SBasicFilterBar::GetFilterLayout()
```

AST · строки 230–233

```
232 Возвращает FilterBarLayout
```

<a id="sym-970973"></a>

## SBasicFilterBar::SetFilterLayout

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 235 · function

```
void SBasicFilterBar::SetFilterLayout(EFilterBarLayout InFilterBarLayout)
```

AST · строки 235–260

```
237 Если (!bCanChangeOrientation)
239   Завершает вызов без значения
242 Записывает в FilterBarLayout значение InFilterBarLayout
244 Вызывает HorizontalFilterBox->ClearChildren()
245 Вызывает VerticalFilterBox->ClearChildren()
247 Если (FilterBarLayout == EFilterBarLayout::Horizontal)
249   Вызывает FilterBox->SetActiveWidget(HorizontalFilterBox.ToSharedRef())
251 Иначе
253   Вызывает FilterBox->SetActiveWidget(VerticalFilterBox.ToSharedRef())
256 Вызывает OnFilterBarLayoutChanging.ExecuteIfBound(FilterBarLayout)
259 Вызывает RequestFiltersUpdate()
```

<a id="sym-970974"></a>

## SBasicFilterBar::MakeAddFilterButton

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 263 · function

```
TSharedRef<SWidget> SBasicFilterBar::MakeAddFilterButton(TSharedRef<SBasicFilterBar<FilterType>> InFilterBar)
```

AST · строки 263–284

```
265 Объявляет — TSharedPtr<SLayeredImage> FilterImage = SNew(SLayeredImage) .Image(FAppStyle::Get().GetBrush("Icons.Filter")) .ColorAndOpacity(FSlateColor::UseForeground());
270 Вызывает FilterImage->AddLayer(TAttribute<const FSlateBrush*>(InFilterBar, &SBasicFilterBar<FilterType>::GetFilterBadgeIcon))
272 Возвращает SNew(SComboButton) .ComboButtonStyle(&FAppStyle::Get().GetWidgetStyle<FComboButtonStyle>("SimpleComboButtonWithIcon")) .ForegroundColor(FSlateColor::UseStyle()) .ToolTipText(LOCTEXT("AddFilterToolTip", "Open the Add Filter Menu to add or manage filters.")) .OnGetMenuContent(InFilterBar, &SBasicFilterBar<FilterType>::MakeAddFilterMenu) .ContentPadding(FMargin(1, 0)) // If the filter bar is embedded in a parent menu, this allows the Add Filter Menu to close when clicking on an empty area in the parent menu .CollapseMenuOnParentFocus(true) .ButtonContent() [ FilterImage.ToSharedRef() ]
```

<a id="sym-970975"></a>

## SBasicFilterBar::AttachFilterSearchBox

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 289 · function

```
void SBasicFilterBar::AttachFilterSearchBox(TSharedPtr<SFilterSearchBox> InFilterSearchBox)
```

AST · строки 289–296

```
291 Если (InFilterSearchBox)
293   Вызывает InFilterSearchBox->SetOnSaveSearchHandler( SFilterSearchBox::FOnSaveSearchClicked::CreateSP(this, &SBasicFilterBar<FilterType>::CreateCustomTextFilterFromSearch))
```

<a id="sym-970976"></a>

## SBasicFilterBar::SFilterCheckBox::SetOnFilterCtrlClicked

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 305 · function

```
void SBasicFilterBar::SFilterCheckBox::SetOnFilterCtrlClicked(const FOnClicked & NewFilterCtrlClicked)
```

Выполняет присваивание OnFilterCtrlClicked из NewFilterCtrlClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 305–308

```
307 Записывает в OnFilterCtrlClicked значение NewFilterCtrlClicked
```

<a id="sym-970977"></a>

## SBasicFilterBar::SFilterCheckBox::SetOnFilterAltClicked

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 310 · function

```
void SBasicFilterBar::SFilterCheckBox::SetOnFilterAltClicked(const FOnClicked & NewFilterAltClicked)
```

Выполняет присваивание OnFilterAltClicked из NewFilterAltClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 310–313

```
312 Записывает в OnFilterAltClicked значение NewFilterAltClicked
```

<a id="sym-970978"></a>

## SBasicFilterBar::SFilterCheckBox::SetOnFilterDoubleClicked

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 315 · function

```
void SBasicFilterBar::SFilterCheckBox::SetOnFilterDoubleClicked(const FOnClicked & NewFilterDoubleClicked)
```

Выполняет присваивание OnFilterDoubleClicked из NewFilterDoubleClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 315–318

```
317 Записывает в OnFilterDoubleClicked значение NewFilterDoubleClicked
```

<a id="sym-970979"></a>

## SBasicFilterBar::SFilterCheckBox::SetOnFilterMiddleButtonClicked

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 320 · function

```
void SBasicFilterBar::SFilterCheckBox::SetOnFilterMiddleButtonClicked(const FOnClicked & NewFilterMiddleButtonClicked)
```

Выполняет присваивание OnFilterMiddleButtonClicked из NewFilterMiddleButtonClicked. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 320–323

```
322 Записывает в OnFilterMiddleButtonClicked значение NewFilterMiddleButtonClicked
```

<a id="sym-970980"></a>

## SBasicFilterBar::SFilterCheckBox::OnMouseButtonDoubleClick

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 325 · function

```
FReply SBasicFilterBar::SFilterCheckBox::OnMouseButtonDoubleClick(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 325–335

```
327 Если ( InMouseEvent.GetEffectingButton() == EKeys::LeftMouseButton && OnFilterDoubleClicked.IsBound() )
329   Возвращает OnFilterDoubleClicked.Execute()
331 Иначе
333   Возвращает SCheckBox::OnMouseButtonDoubleClick(InMyGeometry, InMouseEvent)
```

<a id="sym-970981"></a>

## SBasicFilterBar::SFilterCheckBox::OnMouseButtonUp

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 337 · function

```
FReply SBasicFilterBar::SFilterCheckBox::OnMouseButtonUp(const FGeometry & InMyGeometry,const FPointerEvent & InMouseEvent)
```

AST · строки 337–359

```
339 Объявляет — FReply EventReply = FReply::Handled();
340 Если (InMouseEvent.IsControlDown() && OnFilterCtrlClicked.IsBound())
342   Записывает в EventReply значение OnFilterCtrlClicked.Execute()
344 Иначе
344   Если (InMouseEvent.IsAltDown() && OnFilterAltClicked.IsBound())
346     Записывает в EventReply значение OnFilterAltClicked.Execute()
348   Иначе
348     Если ( InMouseEvent.GetEffectingButton() == EKeys::MiddleMouseButton && OnFilterMiddleButtonClicked.IsBound() )
350       Записывает в EventReply значение OnFilterMiddleButtonClicked.Execute()
352     Иначе
354       Вызывает SCheckBox::OnMouseButtonUp(InMyGeometry, InMouseEvent)
357 Записывает в bIsPressed значение false
358 Возвращает EventReply.ReleaseMouseCapture()
```

<a id="sym-970982"></a>

## SBasicFilterBar::SFilter::DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 376 · prototype

```
SBasicFilterBar::SFilter::DECLARE_DELEGATE_OneParam(FOnRequestRemove,const TSharedRef<SFilter> &)
```

Явное объявление · строки 376–376

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestRemove,const TSharedRef<SFilter> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-970983"></a>

## SBasicFilterBar::SFilter::DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 377 · prototype

```
SBasicFilterBar::SFilter::DECLARE_DELEGATE_OneParam(FOnRequestRemoveAllButThis,const TSharedRef<SFilter> &)
```

Явное объявление · строки 377–377

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestRemoveAllButThis,const TSharedRef<SFilter> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-970984"></a>

## SBasicFilterBar::SFilter::DECLARE_DELEGATE_OneParam

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 378 · prototype

```
SBasicFilterBar::SFilter::DECLARE_DELEGATE_OneParam(FOnRequestEnableOnly,const TSharedRef<SFilter> &)
```

Явное объявление · строки 378–378

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestEnableOnly,const TSharedRef<SFilter> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-970985"></a>

## SBasicFilterBar::SFilter::DECLARE_DELEGATE

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 379 · prototype

```
SBasicFilterBar::SFilter::DECLARE_DELEGATE(FOnRequestEnableAll)
```

Явное объявление · строки 379–379

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestEnableAll). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-970986"></a>

## SBasicFilterBar::SFilter::DECLARE_DELEGATE

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 380 · prototype

```
SBasicFilterBar::SFilter::DECLARE_DELEGATE(FOnRequestDisableAll)
```

Явное объявление · строки 380–380

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestDisableAll). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-970987"></a>

## SBasicFilterBar::SFilter::DECLARE_DELEGATE

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 381 · prototype

```
SBasicFilterBar::SFilter::DECLARE_DELEGATE(FOnRequestRemoveAll)
```

Явное объявление · строки 381–381

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnRequestRemoveAll). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-970988"></a>

## SBasicFilterBar::SFilter::SLATE_BEGIN_ARGS

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 383 · function

```
SBasicFilterBar::SFilter::SLATE_BEGIN_ARGS(SFilter)
```

AST · строки 383–383

```
383 Пустое тело функции.
```

<a id="sym-970989"></a>

## SBasicFilterBar::SFilter::SLATE_ARGUMENT

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 386 · function

```
SBasicFilterBar::SFilter::SLATE_ARGUMENT(TSharedPtr<FFilterBase<FilterType>>,FrontendFilter)
```

Границы Ctags · строки 386–436

```
417 Записывает в bEnabled значение false
418 Записывает в OnFilterChanged значение InArgs._OnFilterChanged
419 Записывает в OnRequestRemove значение InArgs._OnRequestRemove
420 Записывает в OnRequestEnableOnly значение InArgs._OnRequestEnableOnly
421 Записывает в OnRequestEnableAll значение InArgs._OnRequestEnableAll
422 Записывает в OnRequestDisableAll значение InArgs._OnRequestDisableAll
423 Записывает в OnRequestRemoveAll значение InArgs._OnRequestRemoveAll
424 Записывает в OnRequestRemoveAllButThis значение InArgs._OnRequestRemoveAllButThis
425 Записывает в FrontendFilter значение InArgs._FrontendFilter
428 Записывает в FilterColor значение FLinearColor::White
429 Если ( FrontendFilter.IsValid() )
431   Записывает в FilterColor значение FrontendFilter->GetColor()
432   Записывает в FilterToolTip значение TAttribute<FText>::Create(TAttribute<FText>::FGetter::CreateSP(FrontendFilter.ToSharedRef(), &FFilterBase<FilterType>::GetToolTipText))
435 Вызывает Construct_Internal(InArgs._FilterPillStyle)
```

<a id="sym-970990"></a>

## SBasicFilterBar::SFilter::SetEnabled

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 439 · function

```
void SBasicFilterBar::SFilter::SetEnabled(bool InEnabled,bool InExecuteOnFilterChanged=true)
```

AST · строки 439–449

```
441 Если ( InEnabled != bEnabled)
443   Записывает в bEnabled значение InEnabled
444   Если (InExecuteOnFilterChanged)
446     Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-970991"></a>

## SBasicFilterBar::SFilter::IsEnabled

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 452 · function

```
bool SBasicFilterBar::SFilter::IsEnabled() const
```

AST · строки 452–455

```
454 Возвращает bEnabled
```

<a id="sym-970992"></a>

## SBasicFilterBar::SFilter::GetFrontendFilter

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 459 · function

```
const TSharedPtr<FFilterBase<FilterType>> & SBasicFilterBar::SFilter::GetFrontendFilter() const
```

Границы Ctags · строки 459–462

```
461 Возвращает FrontendFilter
```

<a id="sym-970993"></a>

## SBasicFilterBar::SFilter::GetFilterDisplayName

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 465 · function

```
FText SBasicFilterBar::SFilter::GetFilterDisplayName() const
```

AST · строки 465–479

```
467 Объявляет — FText FilterName;
468 Если (FrontendFilter.IsValid())
470   Записывает в FilterName значение FrontendFilter->GetDisplayName()
473 Если (FilterName.IsEmpty())
475   Записывает в FilterName значение LOCTEXT("UnknownFilter", "???")
478 Возвращает FilterName
```

<a id="sym-970994"></a>

## SBasicFilterBar::SFilter::GetFilterName

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 481 · function

```
FString SBasicFilterBar::SFilter::GetFilterName() const
```

AST · строки 481–489

```
483 Объявляет — FString FilterName;
484 Если (FrontendFilter.IsValid())
486   Записывает в FilterName значение FrontendFilter->GetName()
488 Возвращает FilterName
```

<a id="sym-970995"></a>

## SBasicFilterBar::SFilter::Construct_Internal

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 494 · function

```
void SBasicFilterBar::SFilter::Construct_Internal(EFilterPillStyle InFilterPillStyle)
```

AST · строки 494–560

```
496 Объявляет — TSharedPtr<SWidget> ContentWidget;
498 Выбор ветви — switch(InFilterPillStyle)
500   Ветка EFilterPillStyle::Basic
501     Записывает в ContentWidget значение SAssignNew( ToggleButtonPtr, SFilterCheckBox ) .Style(FAppStyle::Get(), "FilterBar.BasicFilterButton") .ToolTipText(FilterToolTip) .IsChecked(this, &SFilter::IsChecked) .OnCheckStateChanged(this, &SFilter::FilterToggled) .CheckBoxContentUsesAutoWidth(false) .OnGetMenuContent(this, &SFilter::GetRightClickMenuContent) [ SNew(STextBlock) .Margin(FMargin(0.0f)) .TextStyle(FAppStyle::Get(), "SmallText") .Text(this, &SFilter::GetFilterDisplayName) ]
514     Выходит из ближайшего цикла или switch — break;
515   Ветка EFilterPillStyle::Default
516   Ветка default
517     Записывает в ContentWidget значение SAssignNew( ToggleButtonPtr, SFilterCheckBox ) .Style(FAppStyle::Get(), "FilterBar.FilterButton") .ToolTipText(FilterToolTip) .IsChecked(this, &SFilter::IsChecked) .OnCheckStateChanged(this, &SFilter::FilterToggled) .CheckBoxContentUsesAutoWidth(false) .OnGetMenuContent(this, &SFilter::GetRightClickMenuContent) [ SNew(SBorder) .Padding(1.0f) .BorderImage(FAppStyle::Get().GetBrush("FilterBar.FilterBackground")) [ SNew(SHorizontalBox) +SHorizontalBox::Slot() .VAlign(VAlign_Center) .AutoWidth() [ SNew(SImage) .Image(FAppStyle::Get().GetBrush("FilterBar.FilterImage")) .ColorAndOpacity(this, &SFilter::GetFilterImageColorAndOpacity) ] +SHorizontalBox::Slot() .Padding(TAttribute<FMargin>(this, &SFilter::GetFilterNamePadding)) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(this, &SFilter::GetFilterDisplayName) .IsEnabled_Lambda([this] {return bEnabled;}) ] ] ]
551 Операция — ChildSlot [ ContentWidget.ToSharedRef() ]
556 Вызывает ToggleButtonPtr->SetOnFilterCtrlClicked(FOnClicked::CreateSP(this, &SFilter::FilterCtrlClicked))
557 Вызывает ToggleButtonPtr->SetOnFilterAltClicked(FOnClicked::CreateSP(this, &SFilter::FilterAltClicked))
558 Вызывает ToggleButtonPtr->SetOnFilterDoubleClicked( FOnClicked::CreateSP(this, &SFilter::FilterDoubleClicked) )
559 Вызывает ToggleButtonPtr->SetOnFilterMiddleButtonClicked( FOnClicked::CreateSP(this, &SFilter::FilterMiddleButtonClicked) )
```

<a id="sym-970996"></a>

## SBasicFilterBar::SFilter::Construct_Internal::__anona91df81a0202

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 544 · function

```
SBasicFilterBar::SFilter::Construct_Internal::__anona91df81a0202
```

Лямбда AST · строки 544–544

```
544 Захват лямбды — [this]
544 Возвращает bEnabled
```

<a id="sym-970997"></a>

## SBasicFilterBar::SFilter::FilterToggled

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 563 · function

```
void SBasicFilterBar::SFilter::FilterToggled(ECheckBoxState NewState)
```

AST · строки 563–567

```
565 Записывает в bEnabled значение NewState == ECheckBoxState::Checked
566 Вызывает OnFilterChanged.ExecuteIfBound()
```

<a id="sym-970998"></a>

## SBasicFilterBar::SFilter::FilterCtrlClicked

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 570 · function

```
FReply SBasicFilterBar::SFilter::FilterCtrlClicked()
```

AST · строки 570–574

```
572 Вызывает OnRequestEnableAll.ExecuteIfBound()
573 Возвращает FReply::Handled()
```

<a id="sym-970999"></a>

## SBasicFilterBar::SFilter::FilterAltClicked

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 577 · function

```
FReply SBasicFilterBar::SFilter::FilterAltClicked()
```

AST · строки 577–581

```
579 Вызывает OnRequestDisableAll.ExecuteIfBound()
580 Возвращает FReply::Handled()
```

<a id="sym-971000"></a>

## SBasicFilterBar::SFilter::FilterDoubleClicked

Source/Developer/ToolWidgets/Public/Filters/SBasicFilterBar.h, строка 584 · function

```
FReply SBasicFilterBar::SFilter::FilterDoubleClicked()
```

AST · строки 584–592

```
587 Вызывает OnRequestDisableAll.ExecuteIfBound()
588 Записывает в bEnabled значение true
589 Вызывает OnFilterChanged.ExecuteIfBound()
591 Возвращает FReply::Handled()
```

